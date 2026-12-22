use std::collections::HashSet;
use std::num::NonZero;
use std::path::PathBuf;
use std::rc::Rc;

use anyhow::anyhow;
use anyhow::{Result, bail};
use clap_verbosity_flag::log::Level;
use hugr::HugrView;
use hugr::core::Visibility;
use hugr::llvm::CodegenExtsBuilder;
use hugr::llvm::custom::CodegenExtsMap;
use hugr::llvm::emit::{EmitHugr, Namer};
use hugr::llvm::utils::fat::FatExt;
use hugr::ops::OpType;
use hugr::{Hugr, Node};
use hugr_core::hugr::internal::HugrMutInternals;
use hugr_llvm::emit::EmitDebugInfo;
pub(crate) use hugr_llvm::inkwell;
use inkwell::attributes::AttributeLoc;
use inkwell::context::Context;
use inkwell::module::{Linkage, Module};
use inkwell::passes::PassBuilderOptions;
use inkwell::targets::TargetMachine;
use inkwell::values::UnnamedAddress;
use inkwell::values::{CallSiteValue, FunctionValue, InstructionValue, PointerValue};
use qir::{QUBIT_ALLOCATE, QirCodegenExtension, QirPreludeCodegen};
use rotation::RotationCodegenExtension;
use tket::passes::{
    BorrowSquashPass, ComposablePass, ConstantFoldPass, DeadCodeElimPass, NormalizeCFGPass,
    PassScope, RemoveDeadFuncsPass, WithScope, composable::Preserve,
};
mod cli;
mod compilation_error;
mod control_flow;
mod devirtualize;
mod guppy_source_locations;
mod known_nonnegative;
mod llvm_unroll;
mod lower_integer_division;
mod lower_ssa_vars;
mod qir;
mod target;
mod validate_outputs;
mod validate_panic;

use crate::compilation_error::DiagnosticKind;
use crate::devirtualize::DevirtualizeDirectCallsPass;
use crate::guppy_source_locations::{
    GUPPY_DEBUG_HINT, GuppySourceLocations, SourceLocationId, is_guppy_without_debug_info,
    track_extension_sources,
};
use crate::known_nonnegative::RemoveKnownNonNegativeChecksPass;
use crate::llvm_unroll::{configure_forced_unrolling, ensure_no_loops};
use crate::lower_integer_division::{
    lower_integer_division, validate_integer_division, validate_no_zero_divisors,
};
use crate::lower_ssa_vars::{
    ensure_static_resource_operands, lower_float_selects_and_phis, lower_resource_selects_and_phis,
    normalize_block_names,
};
use crate::qir::array_codegen::{QirArrayCodegen, QirBorrowArrayCodegen, QirStaticArrayCodegen};
use crate::qir::int_ext::IntPowCodegenExtension;
use crate::qir::random_ext::RandomCodegenExtension;
use crate::qir::utils_ext::UtilsCodegenExtension;
use crate::qir::wasm_ext::WasmCodegen;
use crate::validate_outputs::{hugr_output_tags, validate_outputs};
use crate::validate_panic::{validate_no_panic, validate_no_panic_with_source};
use itertools::Itertools;
use tket::passes::inline_funcs::inline_acyclic_scoped;
use tket_qsystem::QSystemPlatform;

pub use cli::{Cli, CliOptimizationLevel, OutputFormat};
pub use compilation_error::{COMPILATION_FAILURE_HEADING, CompilationError};
pub use target::CompileTarget;

#[cfg(feature = "py")]
mod py;

const GENERATOR_SECTION: &str = ",qir_generator";
const GENERATOR_NAME_KEY: &str = "gen_name";
const GENERATOR_VERSION_KEY: &str = "gen_version";
const VERSION_TEST_OVERRIDE_ENV_VAR: &str = "HUGR_QIR_VERSION_TEST_OVERRIDE";
const VERSION_TEST_OVERRIDE_VALUE: &str = "X.Y.Z";
pub const DEFAULT_MAX_LOOP_UNROLL: usize = 800;

// TODO this was copy pasted, ideally it would live in tket-qsystem
mod rotation;

#[non_exhaustive]
pub struct CompileArgs {
    pub debug: u8,

    /// None means no output
    pub verbosity: Option<Level>,
    pub validate: bool,
    pub qsystem_pass: bool,
    pub target: CompileTarget,
    pub opt_level: CliOptimizationLevel,
    /// Maximum statically-known trip count accepted by the forced full-loop
    /// unroll pass. All loops must be eliminated before QIR emission.
    pub max_loop_unroll: usize,
    pub wasm_file: Option<String>,
    /// Trusted directories for diagnostic excerpts. Empty disables source reads.
    pub source_roots: Vec<PathBuf>,
}

impl Default for CompileArgs {
    fn default() -> Self {
        Self {
            debug: 0,
            verbosity: None,
            validate: false,
            qsystem_pass: true,
            target: CompileTarget::QuantinuumHardware,
            opt_level: CliOptimizationLevel::Aggressive,
            max_loop_unroll: DEFAULT_MAX_LOOP_UNROLL,
            wasm_file: None,
            source_roots: Vec::new(),
        }
    }
}

enum CompilationMode<'a> {
    Normal,
    Diagnostic {
        sources: &'a mut GuppySourceLocations,
        ptr_bits: u32,
    },
}

impl CompileArgs {
    pub fn codegen_extensions(&self) -> CodegenExtsMap<'static, Hugr> {
        let pcg = QirPreludeCodegen;
        let wasm_cg = WasmCodegen::new(&self.wasm_file);

        CodegenExtsBuilder::default()
            .add_prelude_extensions(pcg.clone())
            .add_default_int_extensions()
            // Register after the defaults to override hugr-llvm's loop-based ipow lowering.
            .add_extension(IntPowCodegenExtension)
            .add_float_extensions()
            .add_conversion_extensions()
            .add_logic_extensions()
            .add_static_array_extensions(QirStaticArrayCodegen)
            .add_array_extensions(QirArrayCodegen)
            .add_borrow_array_extensions(QirBorrowArrayCodegen)
            .add_extension(RotationCodegenExtension::new(QirPreludeCodegen))
            .add_extension(QirCodegenExtension)
            .add_extension(RandomCodegenExtension)
            .add_extension(UtilsCodegenExtension)
            .add_extension(wasm_cg)
            .finish()
    }

    pub fn module_name(&self) -> impl AsRef<str> {
        // TODO get this from args
        "hugr-qir"
    }

    /// TODO: Change to "hugr: &mut impl HugrMut" once QSeriesPass works on &mut impl HugrMut
    /// TODO: Set platform to H2 once supported in tket-qsystem. Make configurable from args if/when we move to supporting the NG systems
    pub fn hugr_to_hugr(&self, hugr: &mut Hugr) -> Result<()> {
        self.prepare_hugr(hugr, None)
    }

    fn prepare_hugr(
        &self,
        hugr: &mut Hugr,
        sources: Option<&mut GuppySourceLocations>,
    ) -> Result<()> {
        if self.validate {
            hugr.validate()?;
        }
        let qsystem_platform = QSystemPlatform::Helios;
        if self.qsystem_pass {
            let qsystem_pass = tket_qsystem::QSystemRebasePass::defaults(qsystem_platform);
            qsystem_pass.run(hugr)?;
            let qsystem_llvm_pass = tket_qsystem::QSystemLLVMPass::default();
            qsystem_llvm_pass.run(hugr)?;
            if self.validate {
                hugr.validate()?;
            }
        }
        DevirtualizeDirectCallsPass::default().run(hugr)?;
        if self.validate {
            hugr.validate()?;
        }
        // Drop unreachable functions before inlining to avoid doing adversarial
        // expansion work in code that will be removed anyway.
        self.remove_dead_functions(hugr)?;
        let mut inlined_calls = HashSet::new();
        if sources.is_some() {
            self.inline_calls_with(hugr, |node| {
                inlined_calls.insert(node);
            })?;
        } else {
            self.inline_calls(hugr)?;
        }
        self.remove_dead_functions(hugr)?;
        if let Some(sources) = sources {
            sources.record_call_sites(hugr, &inlined_calls);
        }
        self.normalize_hugr(hugr)?;
        RemoveKnownNonNegativeChecksPass::default().run(hugr)?;
        if self.validate {
            hugr.validate()?;
        }
        Ok(())
    }

    /// Normalize the inlined HUGR so that statically-known array accesses are
    /// exposed before LLVM emission.
    pub fn normalize_hugr(&self, hugr: &mut Hugr) -> Result<()> {
        let scope = PassScope::Global(Preserve::Entrypoint);

        NormalizeCFGPass::default()
            .with_scope(scope.clone())
            .run(hugr)?;
        ConstantFoldPass::default()
            .with_scope(scope.clone())
            .run(hugr)?;
        BorrowSquashPass::default()
            .with_scope(scope.clone())
            .run(hugr)?;
        DeadCodeElimPass::<Hugr>::default()
            .with_scope(scope)
            .run(hugr)?;

        if self.validate {
            hugr.validate()?;
        }
        Ok(())
    }

    pub fn inline_calls(&self, hugr: &mut Hugr) -> Result<()> {
        self.inline_calls_with(hugr, |_| {})
    }

    fn inline_calls_with(&self, hugr: &mut Hugr, mut record_call: impl FnMut(Node)) -> Result<()> {
        inline_acyclic_scoped(hugr, PassScope::Global(Preserve::Entrypoint), |_, node| {
            record_call(node);
            true
        })?;
        if self.validate {
            hugr.validate()?;
        }
        Ok(())
    }
    pub fn remove_dead_functions(&self, hugr: &mut Hugr) -> Result<()> {
        let entry_point_node = find_hugr_entry_point(hugr)?;
        // ensure that the entry point will be preserved by marking it public.
        let OpType::FuncDefn(func_defn) = hugr.optype_mut(entry_point_node) else {
            bail!("entry point node must be a FuncDefn");
        };
        *func_defn.visibility_mut() = Visibility::Public;
        let dead_func_pass =
            RemoveDeadFuncsPass::default_with_scope(PassScope::Global(Preserve::Public));
        dead_func_pass.run(hugr)?;
        if self.validate {
            hugr.validate()?;
        }
        Ok(())
    }

    /// Optimize the module using LLVM passes
    fn optimize_module_llvm(&self, module: &Module) -> Result<TargetMachine> {
        validate_no_zero_divisors(module)?;
        if self.max_loop_unroll == 0 {
            bail!("max_loop_unroll must be greater than zero");
        }
        if self.max_loop_unroll > u32::MAX as usize {
            bail!("max_loop_unroll must not exceed {}", u32::MAX);
        }
        self.target.initialise();

        let ctm = self.target.machine(self.opt_level.into());

        module.set_triple(&ctm.get_triple());
        module.set_data_layout(&ctm.get_target_data().get_data_layout());

        // Lookup tables introduce runtime memory accesses, which are not supported by
        // the H2 QIR profile. In particular, SimplifyCFG can otherwise turn
        // branch-selected constant gate parameters into a global table and dynamic GEP.
        let no_jump_tables = module
            .get_context()
            .create_string_attribute("no-jump-tables", "true");
        for function in module
            .get_functions()
            .filter(|function| function.count_basic_blocks() > 0)
        {
            function.add_attribute(AttributeLoc::Function, no_jump_tables);
        }

        let opt_str = match self.opt_level {
            CliOptimizationLevel::Default => "default<O2>",
            CliOptimizationLevel::Aggressive => "default<O3>",
        };
        let default_pass_options = PassBuilderOptions::create();
        default_pass_options.set_loop_unrolling(false);
        module
            .run_passes(opt_str, &ctm, default_pass_options)
            .map_err(|e| anyhow!("Failed to run LLVM passes: {e}"))?;

        configure_forced_unrolling();
        let loop_cleanup = format!(
            "function(loop-unroll<O3;no-runtime;no-partial;full-unroll-max={}>,sroa<modify-cfg>,instcombine,simplifycfg)",
            self.max_loop_unroll
        );
        module
            .run_passes(&loop_cleanup, &ctm, PassBuilderOptions::create())
            .map_err(|e| anyhow!("Failed to fully unroll static loops: {e}"))?;
        module
            .run_passes("lower-switch", &ctm, PassBuilderOptions::create())
            .map_err(|e| anyhow!("Failed to run LLVM passes: {e}"))?;
        // The later SSA-lowering cleanup runs standalone `simplifycfg`, where
        // switch-to-lookup conversion is disabled by default. `lower-switch` above
        // has also removed the switch instructions that could feed that conversion.
        for function in module
            .get_functions()
            .filter(|function| function.count_basic_blocks() > 0)
        {
            function.remove_string_attribute(AttributeLoc::Function, "no-jump-tables");
        }
        Ok(ctm)
    }

    pub fn hugr_to_llvm<'c>(&self, hugr: &Hugr, context: &'c Context) -> Result<Module<'c>> {
        self.hugr_to_llvm_with_debug_info(hugr, context, EmitDebugInfo::Exclude)
    }

    fn hugr_to_llvm_with_debug_info<'c>(
        &self,
        hugr: &Hugr,
        context: &'c Context,
        debug_info: EmitDebugInfo,
    ) -> Result<Module<'c>> {
        let extensions = self.codegen_extensions();
        let extensions = match debug_info {
            EmitDebugInfo::Include { .. } => track_extension_sources(hugr, extensions),
            EmitDebugInfo::Exclude => extensions,
        };
        let namer = Rc::new(Namer::new("__hugr__.", true));
        let module = context.create_module(self.module_name().as_ref());
        let emit = EmitHugr::new(context, module, namer.clone(), extensions.into());

        let module = emit
            .emit_module(hugr.fat_root().unwrap(), debug_info)?
            .finish()
            .0;

        validate_unique_result_tags(hugr)?;

        // This is a workaround to an issue in hugr-llvm: https://github.com/Quantinuum/hugr/issues/2615
        // Can be removed when that issue is resolved
        set_explicit_entrypoint_linkage(&namer, hugr, &module)?;

        // We optimize before `replace_int_opaque_pointer`ing, because that will fail if there are indirect function  calls, which must be removed in the end qir anyway.
        self.optimize_module_llvm(&module)?;

        // Reject loops before assigning resource IDs: subsequent unrolling
        // would duplicate those IDs across distinct allocations.
        ensure_no_loops(&module, self.max_loop_unroll)?;
        check_only_one_non_trivial_function(&module);

        let track_allocations = matches!(debug_info, EmitDebugInfo::Include { .. });
        let mut allocation_sites = HashSet::new();
        let qubit_count = replace_pointer_calls(&module, QUBIT_ALLOCATE, |instruction| {
            if track_allocations {
                allocation_sites.extend(SourceLocationId::from_instruction(instruction));
            }
        })?;
        let result_count: u64 = replace_int_opque_pointer(&module, "__QIR__CONV_Qubit_TO_Result")?;

        if let CompileTarget::QuantinuumHardware = self.target
            && qubit_count > 56
        {
            return Err(
                CompilationError::new("The program exceeds H2's qubit limit.")
                    .with_labels(allocation_sites.into_iter().map(|location| {
                        (
                            Some(location),
                            "This allocation contributes to the total.".to_owned(),
                        )
                    }))
                    .note(format!(
                        "The program needs {qubit_count} qubits. H2 supports 56."
                    ))
                    .into(),
            );
        }

        add_module_metadata(&namer, hugr, &module, qubit_count, result_count)?;
        add_qir_runtime_contracts(&namer, hugr, &module)?;

        Ok(module)
    }

    pub fn compile<'c>(&self, hugr: &mut Hugr, context: &'c Context) -> Result<Module<'c>> {
        let guppy_sources = GuppySourceLocations::capture(hugr);
        let suggest_debug_mode = is_guppy_without_debug_info(hugr);
        let mut error = match self.compile_module(hugr, context, CompilationMode::Normal) {
            Ok(module) => return Ok(module),
            Err(error) => error,
        };
        if let Some((mut diagnostic_hugr, mut sources)) = guppy_sources
            && let Some(diagnostic) = self.diagnose(&mut diagnostic_hugr, &mut sources, &error)
        {
            // Keep the original error chain available to --debug and Python.
            return Err(match error.downcast_ref::<CompilationError>() {
                Some(original) if original.to_string() == diagnostic => error,
                Some(_) => error.context(CompilationError::new(diagnostic)),
                None => error.context(diagnostic),
            });
        }
        if let Some(diagnostic) = error.downcast_mut::<CompilationError>() {
            if diagnostic.kind == DiagnosticKind::Cycle {
                GuppySourceLocations::refine_cycle(hugr, diagnostic, None);
            }
            if suggest_debug_mode && diagnostic.has_source_site {
                diagnostic.add_note(GUPPY_DEBUG_HINT);
            }
        }
        Err(error)
    }

    fn compile_module<'c>(
        &self,
        hugr: &mut Hugr,
        context: &'c Context,
        mode: CompilationMode<'_>,
    ) -> Result<Module<'c>> {
        let (debug_info, sources) = match mode {
            CompilationMode::Normal => (EmitDebugInfo::Exclude, None),
            CompilationMode::Diagnostic { sources, ptr_bits } => {
                (EmitDebugInfo::Include { ptr_bits }, Some(sources))
            }
        };
        let track_sources = sources.is_some();
        self.prepare_hugr(hugr, sources)?;
        let module = self.hugr_to_llvm_with_debug_info(hugr, context, debug_info)?;

        let target = self.optimize_module_llvm(&module)?;
        validate_integer_division(&module)?;
        if track_sources {
            validate_no_panic_with_source(&module, SourceLocationId::from_instruction)?;
        } else {
            validate_no_panic(&module)?;
        }
        let operations = validate_outputs(
            &module,
            self.max_loop_unroll,
            track_sources.then_some(&*hugr),
        )?;
        lower_resource_selects_and_phis(&module, &target, self.max_loop_unroll)?;
        lower_float_selects_and_phis(&module, &target)?;
        lower_integer_division(&module)?;
        ensure_no_loops(&module, self.max_loop_unroll)?;
        ensure_static_resource_operands(&module)?;
        operations.validate_required()?;
        normalize_block_names(&module);
        cleanup_module_llvm(&module, &target)?;
        // Add generator metadata after DCE so its unreferenced globals survive.
        add_generator_metadata(&module, GENERATOR_NAME_KEY, env!("CARGO_PKG_NAME"));
        add_generator_metadata(&module, GENERATOR_VERSION_KEY, &generator_version());
        Ok(module)
    }

    fn diagnose(
        &self,
        hugr: &mut Hugr,
        sources: &mut GuppySourceLocations,
        original: &anyhow::Error,
    ) -> Option<String> {
        // Keep the diagnostic IR separate from the module returned to the caller.
        let context = Context::create();
        self.target.initialise();
        let target = self.target.machine(self.opt_level.into());
        let ptr_bits = target.get_target_data().get_pointer_byte_size(None) * 8;
        let diagnostic = self
            .compile_module(
                hugr,
                &context,
                CompilationMode::Diagnostic { sources, ptr_bits },
            )
            .err()?;
        let expected = diagnostic.downcast_ref::<CompilationError>();
        let original_expected = original.downcast_ref::<CompilationError>();
        if let Some(panic) = expected.filter(|error| error.is_panic())
            && let Some(original_panic) = original_expected.filter(|error| error.is_panic())
        {
            let enriched = original_panic.merge_panic_sites(panic);
            return Some(sources.render(&enriched, &self.source_roots));
        }
        let same_failure = match (expected, original_expected) {
            (Some(expected), Some(original)) => expected.matches(original),
            _ => diagnostic.root_cause().to_string() == original.root_cause().to_string(),
        };
        if !same_failure {
            return None;
        }
        let location = diagnostic.downcast_ref::<SourceLocationId>().copied();
        if let (Some(expected), Some(_)) = (expected, original_expected) {
            let mut enriched = expected.clone();
            if enriched.kind == DiagnosticKind::Cycle {
                GuppySourceLocations::refine_cycle(hugr, &mut enriched, Some(sources));
            }
            if let Some(location) = location {
                if enriched.sites.is_empty() {
                    enriched = enriched.at([location]);
                } else {
                    for (site, _) in &mut enriched.sites {
                        *site = site.or(Some(location));
                    }
                }
            }
            Some(sources.render(&enriched, &self.source_roots))
        } else {
            let error = CompilationError::new(original.to_string()).at(location);
            location.map(|_| sources.render(&error, &self.source_roots))
        }
    }
}

fn cleanup_module_llvm(module: &Module, target: &TargetMachine) -> Result<()> {
    module
        .run_passes(
            "function(dce),globaldce,strip-dead-prototypes",
            target,
            PassBuilderOptions::create(),
        )
        .map_err(|e| anyhow!("Failed to run final LLVM cleanup: {e}"))
}

/// Require at least one logical result and a unique user tag for each result.
fn validate_unique_result_tags(hugr: &impl HugrView<Node = Node>) -> Result<()> {
    let mut tags = HashSet::new();
    for (_, tag) in hugr_output_tags(hugr) {
        if !tags.insert(tag.clone()) {
            let labels = hugr_output_tags(hugr)
                .filter(|(_, other)| *other == tag)
                .map(|(node, _)| {
                    (
                        SourceLocationId::from_node(hugr, node),
                        format!("Uses the duplicate output tag {tag:?}."),
                    )
                });
            return Err(CompilationError::new("Output tags must be unique.")
                .with_labels(labels)
                .note("Give each output a different tag.")
                .into());
        }
    }
    if tags.is_empty() {
        return Err(CompilationError::new("The program has no outputs.")
            .note("Call output to record a result.")
            .into());
    }
    Ok(())
}

/// Allow overriding the version to a static string for snapshot test purposes
/// The default case is to use the package version
fn generator_version() -> String {
    match std::env::var(VERSION_TEST_OVERRIDE_ENV_VAR).as_deref() {
        Ok("true") => VERSION_TEST_OVERRIDE_VALUE.to_string(),
        _ => env!("CARGO_PKG_VERSION").to_string(),
    }
}

pub fn find_entry_point_name(hugr: &impl HugrView<Node = Node>) -> Result<(Node, String)> {
    const HUGR_MAIN: &str = "main";

    let (name, entry_point_node) = if hugr.entrypoint_optype().is_module() {
        // backwards compatibility with old Guppy versions: assume entrypoint is "main"
        // function in module.

        let node = hugr
            .children(hugr.module_root())
            .filter(|&n| {
                hugr.get_optype(n)
                    .as_func_defn()
                    .is_some_and(|f| f.func_name() == HUGR_MAIN)
            })
            .exactly_one()
            .map_err(|_| {
                anyhow!("Module entrypoint must have a single function named {HUGR_MAIN} as child")
            })?;

        (HUGR_MAIN, node)
    } else {
        let name = {
            hugr.entrypoint_optype()
                .as_func_defn()
                .ok_or_else(|| anyhow!("Entry point node is not a function definition"))?
                .func_name()
        };

        (name.as_ref(), hugr.entrypoint())
    };
    Ok((entry_point_node, name.to_string()))
}

pub fn find_hugr_entry_point(hugr: &impl HugrView<Node = Node>) -> Result<Node> {
    let (entry_point_node, _) = find_entry_point_name(hugr)?;
    Ok(entry_point_node)
}

pub fn replace_int_opque_pointer(module: &Module, funcname: &str) -> Result<u64> {
    replace_pointer_calls(module, funcname, |_| {})
}

fn replace_pointer_calls<'c>(
    module: &Module<'c>,
    funcname: &str,
    mut before_replace: impl FnMut(InstructionValue<'c>),
) -> Result<u64> {
    let mut pointer_counter: u64 = 0;

    for function in module.get_functions() {
        for block in function.get_basic_blocks() {
            for ins in block.get_instructions() {
                let Ok(call) = CallSiteValue::try_from(ins) else {
                    continue;
                };
                let Some(func) = call.get_called_fn_value() else {
                    bail!("Indirect call {:?}", call);
                };
                let global = func.as_global_value();

                if global.get_name().to_bytes() == funcname.as_bytes() {
                    before_replace(ins);
                    let ptr = PointerValue::try_from(ins).unwrap();

                    // TODO: it would be more accurate to use Context::ptr_sized_int_type
                    let ptr_width = ptr
                        .get_type()
                        .size_of()
                        .get_zero_extended_constant()
                        .unwrap_or(64);

                    let ptr_width_nz =
                        NonZero::new(ptr_width as u32).expect("pointers should have nonzero width");
                    let ptr_int_type = module
                        .get_context()
                        .custom_width_int_type(ptr_width_nz)
                        .expect("an int type with pointer width should be valid");

                    let r = ptr_int_type
                        .const_int(pointer_counter, false)
                        .const_to_pointer(ptr.get_type());

                    pointer_counter += 1;

                    ptr.replace_all_uses_with(r);

                    ins.erase_from_basic_block();
                }
            }
        }
    }

    Ok(pointer_counter)
}

pub fn add_module_metadata(
    namer: &Namer,
    hugr: &impl HugrView<Node = Node>,
    module: &Module,
    qubit_count: u64,
    results_count: u64,
) -> Result<()> {
    let attributes = [
        module
            .get_context()
            .create_string_attribute("entry_point", ""),
        module
            .get_context()
            .create_string_attribute("output_labeling_schema", ""),
        module
            .get_context()
            .create_string_attribute("qir_profiles", "adaptive_profile"),
        module
            .get_context()
            .create_string_attribute("required_num_qubits", &qubit_count.to_string()),
        module
            .get_context()
            .create_string_attribute("required_num_results", &results_count.to_string()),
    ];
    let entrypoint_name = find_entry_point_name(hugr)?;
    let entry_func_name = namer.name_func(entrypoint_name.1, entrypoint_name.0);
    let fn_value = module.get_function(&entry_func_name);
    if Option::is_none(&fn_value) {
        return Err(anyhow!(
            "entrypoint function \"{}\" not found in generated LLVM module",
            entry_func_name
        ));
    }
    for attribute in attributes {
        fn_value
            .unwrap()
            .add_attribute(AttributeLoc::Function, attribute);
    }

    let int_type = module.get_context().i32_type();
    let bool_type = module.get_context().bool_type();

    // !0 = !{i32 1, !"qir_major_version", i32 1}
    let val_0_0 = int_type.const_int(1, false);
    let val_0_1 = module.get_context().metadata_string("qir_major_version");
    let val_0_2 = int_type.const_int(1, false);

    // !1 = !{i32 7, !"qir_minor_version", i32 0}
    let val_1_0 = int_type.const_int(7, false);
    let val_1_1 = module.get_context().metadata_string("qir_minor_version");
    let val_1_2 = int_type.const_int(0, false);

    // !2 = !{i32 1, !"dynamic_qubit_management", i1 false}
    let val_2_0 = int_type.const_int(1, false);
    let val_2_1 = module
        .get_context()
        .metadata_string("dynamic_qubit_management");
    let val_2_2 = bool_type.const_int(0, false);

    // !3 = !{i32 1, !"dynamic_result_management", i1 false}
    let val_3_0 = int_type.const_int(1, false);
    let val_3_1 = module
        .get_context()
        .metadata_string("dynamic_result_management");
    let val_3_2 = bool_type.const_int(0, false);

    let md_node_0 =
        module
            .get_context()
            .metadata_node(&[val_0_0.into(), val_0_1.into(), val_0_2.into()]);
    let md_node_1 =
        module
            .get_context()
            .metadata_node(&[val_1_0.into(), val_1_1.into(), val_1_2.into()]);
    let md_node_2 =
        module
            .get_context()
            .metadata_node(&[val_2_0.into(), val_2_1.into(), val_2_2.into()]);
    let md_node_3 =
        module
            .get_context()
            .metadata_node(&[val_3_0.into(), val_3_1.into(), val_3_2.into()]);

    module.add_global_metadata("llvm.module.flags", &md_node_0)?;
    module.add_global_metadata("llvm.module.flags", &md_node_1)?;
    module.add_global_metadata("llvm.module.flags", &md_node_2)?;
    module.add_global_metadata("llvm.module.flags", &md_node_3)?;

    Ok(())
}

fn add_generator_metadata(module: &Module, key: &str, value: &str) {
    let context = module.get_context();
    let value_type = context
        .i8_type()
        .array_type(u32::try_from(value.len()).expect("generator metadata length must fit in u32"));
    let global = module.add_global(value_type, None, key);
    global.set_initializer(&context.const_string(value.as_bytes(), false));
    global.set_linkage(Linkage::Private);
    global.set_constant(true);
    global.set_unnamed_address(UnnamedAddress::Global);
    global.set_section(Some(GENERATOR_SECTION));
}

fn add_qir_runtime_contracts(
    namer: &Namer,
    hugr: &impl HugrView<Node = Node>,
    module: &Module,
) -> Result<()> {
    let (entrypoint_node, entrypoint_name) = find_entry_point_name(hugr)?;
    let entry_func_name = namer.name_func(entrypoint_name, entrypoint_node);
    let entry_func = module.get_function(&entry_func_name).ok_or_else(|| {
        anyhow!(
            "entrypoint function \"{}\" not found in generated LLVM module",
            entry_func_name
        )
    })?;
    add_qir_initialize_call(module, entry_func)
}

fn add_qir_initialize_call(module: &Module, entry_func: FunctionValue) -> Result<()> {
    if function_calls(entry_func, "__quantum__rt__initialize")? {
        return Ok(());
    }

    let context = module.get_context();
    let ptr_ty = context.ptr_type(Default::default());
    let init_ty = context.void_type().fn_type(&[ptr_ty.into()], false);
    let init_func = module
        .get_function("__quantum__rt__initialize")
        .unwrap_or_else(|| module.add_function("__quantum__rt__initialize", init_ty, None));

    let entry_block = entry_func
        .get_first_basic_block()
        .ok_or_else(|| anyhow!("QIR entry point has no entry block"))?;
    let builder = context.create_builder();
    if let Some(first_inst) = entry_block.get_first_instruction() {
        builder.position_before(&first_inst);
    } else {
        builder.position_at_end(entry_block);
    }
    builder.build_call(init_func, &[ptr_ty.const_null().into()], "")?;
    Ok(())
}

fn function_calls(func: FunctionValue, callee_name: &str) -> Result<bool> {
    for block in func.get_basic_blocks() {
        let mut inst_opt = block.get_first_instruction();
        while let Some(inst) = inst_opt {
            inst_opt = inst.get_next_instruction();
            let Ok(call) = CallSiteValue::try_from(inst) else {
                continue;
            };
            let Some(callee) = call.get_called_fn_value() else {
                bail!("Indirect call {:?}", call);
            };
            if callee.as_global_value().get_name().to_bytes() == callee_name.as_bytes() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn check_only_one_non_trivial_function(module: &Module) {
    assert_eq!(
        1,
        module
            .get_functions()
            .filter(|f| f.get_first_basic_block().is_some())
            .count()
    );
}

pub fn set_explicit_entrypoint_linkage(
    namer: &Namer,
    hugr: &impl HugrView<Node = Node>,
    module: &Module,
) -> Result<()> {
    let entrypoint_name = find_entry_point_name(hugr)?;
    let entry_func_name = namer.name_func(entrypoint_name.1, entrypoint_name.0);
    let fn_value = module.get_function(&entry_func_name);
    if Option::is_none(&fn_value) {
        return Err(anyhow!(
            "entrypoint function \"{}\" not found in generated LLVM module",
            entry_func_name
        ));
    }
    fn_value.unwrap().set_linkage(Linkage::External);
    Ok(())
}

#[cfg(test)]
pub(crate) mod test;
