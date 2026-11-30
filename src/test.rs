use hugr::{
    Hugr,
    builder::{Dataflow, DataflowSubContainer, HugrBuilder, ModuleBuilder},
    core::Visibility,
    ops::{OpTrait, OpType},
    types::PolyFuncType,
};

use std::sync::Mutex;

/// Global mutex to serialize LLVM/inkwell usage in tests.
///
/// LLVM's IR parsing / printing and some transformations are not reliably safe
/// to run concurrently across threads in this environment, and can manifest as
/// flaky verifier errors, snapshot diffs, or SIGSEGV.
pub(crate) static LLVM_TEST_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn compiled_qir_preserves_private_generator_globals() {
    use crate::inkwell::{context::Context, module::Linkage};
    use crate::{CompileArgs, GENERATOR_NAME_KEY, GENERATOR_VERSION_KEY};

    let _guard = LLVM_TEST_LOCK.lock().unwrap();
    let fixture =
        include_bytes!("../python/tests/resources/guppy_example_hugrs/quantum-simple-1.hugr");
    let mut hugr = Hugr::load(fixture.as_slice(), None).unwrap();
    let context = Context::create();
    let module = CompileArgs::default().compile(&mut hugr, &context).unwrap();
    module.verify().unwrap();

    for name in [GENERATOR_NAME_KEY, GENERATOR_VERSION_KEY] {
        let global = module
            .get_global(name)
            .unwrap_or_else(|| panic!("compiled QIR is missing {name}"));
        assert_eq!(global.get_linkage(), Linkage::Private, "{name}");
    }
}

#[test]
fn final_cleanup_removes_dead_instructions_globals_and_declarations() {
    use crate::inkwell::{context::Context, memory_buffer::MemoryBuffer};
    use crate::{cli::CliOptimizationLevel, target::CompileTarget};

    let _guard = LLVM_TEST_LOCK.lock().unwrap();
    let context = Context::create();
    let ir = r#"
        declare double @llvm.fabs.f64(double)
        declare double @llvm.sqrt.f64(double)
        declare double @llvm.sin.f64(double)
        declare void @side_effect()
        declare void @referenced_by_global()
        declare void @referenced_only_by_dead_global()
        @callback = global ptr @referenced_by_global
        @dead_callback = private constant ptr @referenced_only_by_dead_global
        @dead_array = private constant [3 x i64] [i64 3, i64 5, i64 8]
        @exported_array = constant [3 x i64] [i64 3, i64 5, i64 8]

        define double @main(double %x) {
            %dead = call double @llvm.sin.f64(double %x)
            %dead_add = fadd double %dead, 1.0
            call void @side_effect()
            %result = call double @llvm.sqrt.f64(double %x)
            ret double %result
        }

        define void @unused_definition() {
            ret void
        }
    "#;
    let ir = std::ffi::CString::new(ir).unwrap();
    let module = context
        .create_module_from_ir(MemoryBuffer::create_from_memory_range_copy(
            ir.as_bytes_with_nul(),
            "final_cleanup",
        ))
        .unwrap();
    module.verify().unwrap();
    let target = CompileTarget::QuantinuumHardware;
    target.initialise();
    let machine = target.machine(CliOptimizationLevel::Default.into());

    crate::cleanup_module_llvm(&module, &machine).unwrap();

    module.verify().unwrap();
    assert!(module.get_function("llvm.fabs.f64").is_none());
    assert!(module.get_function("llvm.sin.f64").is_none());
    assert!(module.get_function("llvm.sqrt.f64").is_some());
    assert!(module.get_function("side_effect").is_some());
    assert!(module.get_function("referenced_by_global").is_some());
    assert!(
        module
            .get_function("referenced_only_by_dead_global")
            .is_none()
    );
    assert!(module.get_global("dead_callback").is_none());
    assert!(module.get_global("dead_array").is_none());
    assert!(module.get_global("exported_array").is_some());
    assert!(module.get_function("unused_definition").is_some());
    assert_eq!(
        module
            .get_function("main")
            .unwrap()
            .get_first_basic_block()
            .unwrap()
            .get_instructions()
            .count(),
        3
    );
}

pub fn single_op_hugr(op: OpType) -> Hugr {
    let Some(sig) = op.dataflow_signature() else {
        panic!("not a dataflow op")
    };
    let sig = sig.into_owned();

    let mut module_builder = ModuleBuilder::new();
    {
        let mut func_builder = module_builder
            .define_function_vis("main", PolyFuncType::from(sig), Visibility::Public)
            .unwrap();
        let op = func_builder
            .add_dataflow_op(op, func_builder.input_wires())
            .unwrap();
        func_builder.finish_with_outputs(op.outputs()).unwrap()
    };
    module_builder.finish_hugr().unwrap()
}
