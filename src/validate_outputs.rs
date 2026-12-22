//! Validate output tags and execution paths before output calls are moved.

use std::collections::{HashMap, HashSet};

use anyhow::Result;
use hugr::extension::simple_op::MakeExtensionOp;
use hugr::{Hugr, HugrView, Node};
use tket_qsystem::extension::result::ResultOp;

use crate::compilation_error::CompilationError;
use crate::guppy_source_locations::SourceLocationId;
use crate::inkwell::{
    module::Module,
    values::{
        BasicValueEnum, CallSiteValue, InstructionOpcode, InstructionValue, Operand, PointerValue,
    },
};
use crate::llvm_unroll::ensure_no_loops;

pub(super) fn hugr_output_tags(
    hugr: &impl HugrView<Node = Node>,
) -> impl Iterator<Item = (Node, String)> {
    hugr.nodes().filter_map(|node| {
        let op = hugr.get_optype(node).as_extension_op()?;
        Some((node, ResultOp::from_extension_op(op).ok()?.tag))
    })
}

pub(super) struct RequiredOperationsCheck {
    has_output: bool,
    has_measurement: bool,
}

impl RequiredOperationsCheck {
    /// Require recorded values and a quantum measurement in the optimized program.
    pub(super) fn validate_required(self) -> Result<()> {
        if !self.has_output {
            return Err(
                CompilationError::new("The program records no output values.")
                    .note("Call output with a scalar or a nonempty array to record a result.")
                    .into(),
            );
        }
        if !self.has_measurement {
            return Err(CompilationError::new(
                "The program has no quantum measurements.",
            )
            .note("Add a quantum measurement. Programs with only classical computation are unsupported.")
            .into());
        }
        Ok(())
    }
}

/// Decode one compiler-added suffix, retaining an array element's index.
fn output_tag(tag: &str) -> (&str, Option<u64>) {
    let Some((name, suffix)) = tag.rsplit_once("___") else {
        return (tag, None);
    };
    if matches!(suffix, "BOOL" | "INT" | "UINT" | "FLOAT") {
        return (name, None);
    }
    let Some((array_type, index)) = suffix.rsplit_once('_') else {
        return (tag, None);
    };
    if !matches!(array_type, "ARRBOOL" | "ARRINT" | "ARRUINT" | "ARRFLOAT") {
        return (tag, None);
    }
    if !index.is_empty()
        && index.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(index) = index.parse()
    {
        return (name, Some(index));
    }
    (tag, None)
}

fn conditionally_selected_tag_error<'ctx>(
    pointer: Option<PointerValue<'ctx>>,
    strings: &HashMap<PointerValue<'ctx>, String>,
    record_output: InstructionValue<'ctx>,
    source_hugr: Option<&Hugr>,
) -> CompilationError {
    let mut pending = pointer.into_iter().collect::<Vec<_>>();
    let mut visited = HashSet::new();
    let mut tags = Vec::new();
    while let Some(pointer) = pending.pop() {
        if !visited.insert(pointer) {
            continue;
        }
        if let Some(tag) = strings.get(&pointer) {
            tags.push(output_tag(tag).0);
            continue;
        }
        let Some(inst) = pointer.as_instruction() else {
            continue;
        };
        let start = match inst.get_opcode() {
            InstructionOpcode::Select => 1,
            InstructionOpcode::Phi => 0,
            _ => continue,
        };
        for index in start..inst.get_num_operands() {
            if let Some(Operand::Value(BasicValueEnum::PointerValue(pointer))) =
                inst.get_operand(index)
            {
                pending.push(pointer);
            }
        }
    }
    tags.sort_unstable();
    tags.dedup();
    // LLVM can merge the recording calls and discard their distinct locations.
    // The tags still identify the original HUGR output operations.
    let locations = source_hugr
        .into_iter()
        .flat_map(|hugr| {
            let tags = &tags;
            hugr_output_tags(hugr).filter_map(move |(node, tag)| {
                tags.binary_search(&tag.as_str()).ok()?;
                Some((tag, SourceLocationId::from_node(hugr, node)?))
            })
        })
        .collect::<Vec<_>>();
    let record_location = SourceLocationId::from_instruction(record_output);
    if tags.is_empty() {
        return conditional_output_error()
            .label(record_location, "The output tag is selected at runtime.");
    }
    let mut error = conditional_output_error();
    for tag in tags {
        let label = conditional_tag_label(tag);
        let mut sites = locations
            .iter()
            .filter(|(candidate, _)| candidate == tag)
            .map(|(_, id)| (Some(*id), label.clone()))
            .peekable();
        if sites.peek().is_some() {
            error = error.with_labels(sites);
        } else {
            error = error.label(record_location, label);
        }
    }
    error
}

fn conditional_output_error() -> CompilationError {
    CompilationError::new("Some outputs depend on a branch.")
        .note("Record each tag exactly once on every run. Choose the value in the branch and call output after it.")
}

fn conditional_tag_label(tag: &str) -> String {
    format!("Output tag {tag:?} is recorded only on some paths.")
}

/// Require a single call site per scalar output or array element, executed on
/// every returning path. A user tag cannot be shared by scalar and array outputs.
/// Remove unreachable recording calls so output sinking cannot make them live.
/// Reject reachable loops. This must run before output-call sinking.
pub(super) fn validate_outputs(
    module: &Module,
    max_loop_unroll: usize,
    source_hugr: Option<&Hugr>,
) -> Result<RequiredOperationsCheck> {
    let graphs = ensure_no_loops(module, max_loop_unroll)?;
    let strings = module
        .get_globals()
        .filter_map(|global| {
            let BasicValueEnum::ArrayValue(value) = global.get_initializer()? else {
                return None;
            };
            let bytes = value.as_const_string()?;
            let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);
            Some((
                global.as_pointer_value(),
                String::from_utf8_lossy(bytes).into_owned(),
            ))
        })
        .collect::<HashMap<_, _>>();

    let mut has_output = false;
    let mut has_measurement = false;
    let mut unreachable_outputs = Vec::new();
    for graph in graphs {
        let required = graph.required_on_return_paths();
        let mut tags = HashMap::<&str, HashMap<Option<u64>, _>>::new();
        for (i, block) in graph.blocks.iter().enumerate() {
            for inst in block.get_instructions() {
                let Ok(call) = CallSiteValue::try_from(inst) else {
                    continue;
                };
                let Some(callee) = call.get_called_fn_value() else {
                    continue;
                };
                let name = callee.get_name().to_bytes();
                let is_output =
                    name.starts_with(b"__quantum__rt__") && name.ends_with(b"_record_output");
                if !graph.reachable[i] {
                    if is_output {
                        unreachable_outputs.push(inst);
                    }
                    continue;
                }
                has_measurement |= name == b"__quantum__qis__mz__body";
                if !is_output {
                    continue;
                }
                has_output = true;
                let tag_pointer = match inst.get_operand(1) {
                    Some(Operand::Value(BasicValueEnum::PointerValue(ptr))) => Some(ptr),
                    _ => None,
                };
                let tag = tag_pointer
                    .and_then(|pointer| strings.get(&pointer))
                    .ok_or_else(|| {
                        conditionally_selected_tag_error(tag_pointer, &strings, inst, source_hugr)
                    })?;
                let (user_tag, array_index) = output_tag(tag);
                let indices = tags.entry(user_tag).or_default();
                let duplicate = indices.contains_key(&None)
                    || (array_index.is_none() && !indices.is_empty())
                    || indices.contains_key(&array_index);
                if duplicate {
                    let labels = indices
                        .iter()
                        .filter(|(index, _)| {
                            index.is_none() || array_index.is_none() || **index == array_index
                        })
                        .map(|(_, previous)| *previous)
                        .chain([inst])
                        .map(|call| {
                            (
                                SourceLocationId::from_instruction(call),
                                format!("Output tag {user_tag:?} is repeated after optimization."),
                            )
                        });
                    return Err(CompilationError::new("Output tags must be unique.")
                        .with_labels(labels)
                        .note("Move output calls outside loops so each tag has a single call site.")
                        .into());
                }
                indices.insert(array_index, inst);
                if !required[i] {
                    return Err(conditional_output_error()
                        .label(
                            SourceLocationId::from_instruction(inst),
                            conditional_tag_label(user_tag),
                        )
                        .into());
                }
            }
        }
    }
    for inst in unreachable_outputs {
        inst.erase_from_basic_block();
    }
    Ok(RequiredOperationsCheck {
        has_output,
        has_measurement,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inkwell::{context::Context, memory_buffer::MemoryBuffer};

    #[test]
    fn output_tags_decode_only_the_compiler_suffix() {
        for (label, name, index) in [
            ("out___BOOL", "out", None),
            ("out___INT", "out", None),
            ("out___UINT", "out", None),
            ("out___FLOAT", "out", None),
            ("out___ARRBOOL_0", "out", Some(0)),
            ("out___ARRINT_12", "out", Some(12)),
            ("out___ARRUINT_3", "out", Some(3)),
            ("out___ARRFLOAT_4", "out", Some(4)),
            ("out___INT___BOOL", "out___INT", None),
            ("out___ARRINT_0___INT", "out___ARRINT_0", None),
            ("out___UNKNOWN", "out___UNKNOWN", None),
            ("out___ARRINT_x", "out___ARRINT_x", None),
            ("out___ARRINT_", "out___ARRINT_", None),
            ("out___ARRINT_+1", "out___ARRINT_+1", None),
        ] {
            assert_eq!(output_tag(label), (name, index), "{label}");
        }
    }

    fn validate(body: &str) -> Result<()> {
        let body = body.replacen(
            "entry:",
            "entry: call void @__quantum__qis__mz__body(ptr null, ptr null)",
            1,
        );
        validate_ir(&body)
    }

    fn validate_ir(body: &str) -> Result<()> {
        let _guard = crate::test::LLVM_TEST_LOCK.lock().unwrap();
        let context = Context::create();
        let ir = format!(
            r#"
            @tag = private constant [4 x i8] c"out\00"
            @int_tag = private constant [10 x i8] c"out___INT\00"
            @bool_tag = private constant [11 x i8] c"out___BOOL\00"
            @element0 = private constant [15 x i8] c"out___ARRINT_0\00"
            @element1 = private constant [15 x i8] c"out___ARRINT_1\00"
            @bool_element0 = private constant [16 x i8] c"out___ARRBOOL_0\00"
            @left_tag = private constant [5 x i8] c"left\00"
            @right_tag = private constant [6 x i8] c"right\00"
            @literal_suffix = private constant [21 x i8] c"literal___INT___BOOL\00"
            declare void @__quantum__rt__int_record_output(i64, ptr)
            declare void @__quantum__rt__bool_record_output(i1, ptr)
            declare void @__quantum__qis__mz__body(ptr, ptr)
            define void @main(i1 %condition) {{ {body} }}
        "#
        );
        let module = context
            .create_module_from_ir(MemoryBuffer::create_from_memory_range_copy(
                format!("{ir}\0").as_bytes(),
                "outputs",
            ))
            .unwrap();
        module.verify().unwrap();
        validate_outputs(&module, crate::DEFAULT_MAX_LOOP_UNROLL, None)?.validate_required()
    }

    #[test]
    fn duplicate_tags_ignore_type_suffixes() {
        let error = validate(
            "entry:
             call void @__quantum__rt__int_record_output(i64 1, ptr @int_tag)
             call void @__quantum__rt__bool_record_output(i1 false, ptr @bool_tag)
             ret void",
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Output tag \"out\" is repeated after optimization.")
        );
    }

    #[test]
    fn distinct_array_elements_are_allowed() {
        validate(
            "entry:
             call void @__quantum__rt__int_record_output(i64 1, ptr @element0)
             call void @__quantum__rt__int_record_output(i64 2, ptr @element1)
             ret void",
        )
        .unwrap();
    }

    #[test]
    fn duplicate_array_elements_ignore_type_suffixes() {
        let error = validate(
            "entry:
             call void @__quantum__rt__int_record_output(i64 1, ptr @element0)
             call void @__quantum__rt__bool_record_output(i1 false, ptr @bool_element0)
             ret void",
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Output tag \"out\" is repeated after optimization.")
        );
    }

    #[test]
    fn scalar_and_array_cannot_share_a_tag() {
        for labels in [["int_tag", "element0"], ["element0", "int_tag"]] {
            let error = validate(&format!(
                "entry:
                 call void @__quantum__rt__int_record_output(i64 1, ptr @{})
                 call void @__quantum__rt__int_record_output(i64 2, ptr @{})
                 ret void",
                labels[0], labels[1]
            ))
            .unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("Output tag \"out\" is repeated after optimization.")
            );
        }
    }

    #[test]
    fn output_after_merge_is_unconditional() {
        validate(
            "entry: br i1 %condition, label %left, label %right
            left: br label %merge
            right: br label %merge
            merge: call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
            ret void",
        )
        .unwrap();
    }

    #[test]
    fn conditional_output_is_rejected() {
        let error = validate(
            "entry: br i1 %condition, label %left, label %exit
            left: call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
            br label %exit
            exit: ret void",
        )
        .unwrap_err();
        assert!(error.downcast_ref::<CompilationError>().is_some());
        assert!(
            error
                .to_string()
                .contains("Output tag \"out\" is recorded only on some paths.")
        );
    }

    #[test]
    fn conditionally_selected_output_tag_is_rejected() {
        let error = validate(
            "entry:
             %tag = select i1 %condition, ptr @int_tag, ptr @tag
             call void @__quantum__rt__int_record_output(i64 1, ptr %tag)
             ret void",
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            concat!(
                "Some outputs depend on a branch.\n\n",
                "  Output tag \"out\" is recorded only on some paths.\n\n",
                "  Record each tag exactly once on every run. Choose the value in the branch and\n",
                "  call output after it."
            )
        );
    }

    #[test]
    fn conditional_tags_follow_phi_incomings() {
        let error = validate(
            "entry: br i1 %condition, label %left, label %right
             left: br label %merge
             right: br label %merge
             merge: %tag = phi ptr [@right_tag, %left], [@left_tag, %right]
             call void @__quantum__rt__int_record_output(i64 1, ptr %tag)
             ret void",
        )
        .unwrap_err();
        for tag in ["left", "right"] {
            assert!(error.to_string().contains(&conditional_tag_label(tag)));
        }
    }

    #[test]
    fn nested_conditional_tags_strip_suffixes_and_deduplicate_names() {
        let error = validate(
            "entry:
             %selected = select i1 %condition, ptr @literal_suffix, ptr @element0
             %other = select i1 %condition, ptr %selected, ptr @element1
             br i1 %condition, label %left, label %right
             left: br label %merge
             right: br label %merge
             merge: %tag = phi ptr [%other, %left], [@right_tag, %right]
             call void @__quantum__rt__int_record_output(i64 1, ptr %tag)
             ret void",
        )
        .unwrap_err();
        for tag in ["literal___INT", "out", "right"] {
            assert_eq!(
                error
                    .to_string()
                    .matches(&conditional_tag_label(tag))
                    .count(),
                1
            );
        }
    }

    #[test]
    fn unknown_tag_arms_do_not_hide_known_tags() {
        let error = validate(
            "entry:
             %tag = select i1 %condition, ptr @left_tag, ptr null
             call void @__quantum__rt__int_record_output(i64 1, ptr %tag)
             ret void",
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Output tag \"left\" is recorded only on some paths.")
        );
    }

    #[test]
    fn conditional_tags_without_resolved_names_keep_the_generic_diagnostic() {
        let error = validate(
            "entry:
             %tag = select i1 %condition, ptr null, ptr inttoptr (i64 1 to ptr)
             call void @__quantum__rt__int_record_output(i64 1, ptr %tag)
             ret void",
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            concat!(
                "Some outputs depend on a branch.\n\n",
                "  The output tag is selected at runtime.\n\n",
                "  Record each tag exactly once on every run. Choose the value in the branch and\n",
                "  call output after it."
            )
        );
    }

    #[test]
    fn early_return_skips_output() {
        assert!(
            validate(
                "entry: br i1 %condition, label %left, label %right
            left: ret void
            right: call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
            ret void"
            )
            .is_err()
        );
    }

    #[test]
    fn output_before_multiple_returns_is_allowed() {
        validate(
            "entry: call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
            br i1 %condition, label %left, label %right
            left: ret void
            right: ret void",
        )
        .unwrap();
    }

    #[test]
    fn duplicated_output_is_rejected() {
        let error = validate(
            "entry:
            call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
            call void @__quantum__rt__int_record_output(i64 2, ptr @tag)
            ret void",
        )
        .unwrap_err();
        assert!(error.to_string().contains("Output tags must be unique."));
    }

    #[test]
    fn dead_outputs_do_not_satisfy_output_requirement() {
        let error = validate(
            "entry: ret void
            dead: call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
            ret void",
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("The program records no output values")
        );
    }

    #[test]
    fn measurement_without_recording_is_rejected() {
        let error = validate("entry: ret void").unwrap_err();
        assert!(
            error
                .to_string()
                .contains("The program records no output values")
        );
    }

    #[test]
    fn measurement_declaration_or_dead_call_is_insufficient() {
        for dead in [
            "",
            "dead: call void @__quantum__qis__mz__body(ptr null, ptr null) ret void",
        ] {
            let error = validate_ir(&format!(
                "entry: call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
                 ret void
                 {dead}"
            ))
            .unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("The program has no quantum measurements")
            );
        }
    }

    #[test]
    fn duplicate_edges_are_allowed() {
        validate(
            "entry: br i1 %condition, label %exit, label %exit
            exit: call void @__quantum__rt__int_record_output(i64 1, ptr @tag)
            ret void",
        )
        .unwrap();
    }
}
