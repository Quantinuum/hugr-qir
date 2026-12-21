use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::iter::successors;
use std::rc::Rc;

use anyhow::Context as _;
use hugr::llvm::{CodegenExtsBuilder, custom::CodegenExtsMap};
use hugr::ops::OpName;
use hugr::{Hugr, HugrView, Node};
use hugr_core::hugr::hugrmut::HugrMut;
use hugr_core::metadata::{
    CompileUnitRecord, DEBUGINFO_META_KEY, DebugRecordKind, HugrGenerator, LocationRecord,
    SubprogramRecord,
};
use tket::TketOp;
use tket_qsystem::extension::qsystem::helios::HeliosOp;

use crate::inkwell::values::InstructionValue;

const SOURCE_LOCATION_COLUMN: u32 = 1;

pub(crate) const GUPPY_DEBUG_HINT: &str = "Hint: Recompile from Guppy with `debug_mode=True` using `guppy_to_qir_str` or `guppy_to_qir_bytes` to get source locations.";

pub(crate) fn is_guppy_without_debug_info(hugr: &Hugr) -> bool {
    let root = hugr.module_root();
    hugr.get_metadata_any(root, DEBUGINFO_META_KEY).is_none()
        && hugr
            .get_metadata::<HugrGenerator>(root)
            .is_some_and(|generator| {
                let name = generator.to_string();
                name == "guppylang"
                    || name.starts_with("guppylang-v")
                    || name.starts_with("guppylang (")
            })
}

pub(crate) struct GuppySourceLocations {
    locations: Vec<SourceLocation>,
}

#[derive(Clone)]
struct SourceLocation {
    file: String,
    line: usize,
    call_site: Option<SourceLocationId>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct SourceLocationId(usize);

impl SourceLocationId {
    pub(crate) fn from_instruction(instruction: InstructionValue<'_>) -> Option<Self> {
        let location = instruction.get_debug_location()?;
        if location.get_column() != SOURCE_LOCATION_COLUMN {
            return None;
        }
        Some(Self(location.get_line().checked_sub(1)? as usize))
    }

    pub(crate) fn from_node(hugr: &impl HugrView<Node = Node>, node: Node) -> Option<Self> {
        let location = hugr.get_metadata::<LocationRecord>(node)?;
        if location.column != SOURCE_LOCATION_COLUMN as usize || location.check_kind().is_err() {
            return None;
        }
        Some(Self(location.line_no.checked_sub(1)?))
    }
}

impl fmt::Display for SourceLocationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "source location record {}", self.0 + 1)
    }
}

/// Attach the operation's source record to errors returned by LLVM extension handlers.
pub(crate) fn track_extension_sources(
    hugr: &Hugr,
    mut extensions: CodegenExtsMap<'static, Hugr>,
) -> CodegenExtsMap<'static, Hugr> {
    let original = &extensions.extension_op_handlers;
    let mut builder = CodegenExtsBuilder::default();
    let mut operations = BTreeSet::new();
    for node in hugr.nodes() {
        let Some(op) = hugr.get_optype(node).as_extension_op() else {
            continue;
        };
        let extension = op.def().extension_id().clone();
        let name: OpName = op.unqualified_id().into();
        if operations.insert((extension.clone(), name.clone())) {
            let original = Rc::clone(original);
            builder = builder.extension_op(extension, name, move |ctx, args| {
                let node = args.node();
                let location = SourceLocationId::from_node(node.hugr(), node.node());
                let result = original.emit_extension_op(ctx, args);
                match location {
                    Some(location) => result.context(location),
                    None => result,
                }
            });
        }
    }
    extensions.extension_op_handlers = builder.finish().extension_op_handlers;
    extensions
}

impl GuppySourceLocations {
    pub(crate) fn capture(hugr: &Hugr, source_scopes_preserved: bool) -> Option<(Hugr, Self)> {
        let unit = hugr.get_metadata::<CompileUnitRecord>(hugr.module_root())?;
        unit.check_kind().ok()?;
        // A location inherits its filename from its enclosing function. HUGR
        // inlining can change that function when the input spans multiple files.
        if !source_scopes_preserved && unit.file_table.len() != 1 {
            return None;
        }

        let mut diagnostic_hugr = hugr.clone();
        let mut locations = Vec::new();
        let mut location_ids = HashMap::new();
        for node in hugr.nodes() {
            let Some(mut location) = hugr.get_metadata::<LocationRecord>(node) else {
                continue;
            };
            let function = successors(hugr.get_parent(node), |&parent| hugr.get_parent(parent))
                .find(|&parent| hugr.get_optype(parent).is_func_defn());
            let file = function
                .and_then(|function| hugr.get_metadata::<SubprogramRecord>(function))
                .filter(|record| record.check_kind().is_ok())
                .map(|record| record.file);
            let Some(file) = file.filter(|&file| file < unit.file_table.len()) else {
                diagnostic_hugr.remove_metadata::<LocationRecord>(node);
                continue;
            };
            if location.line_no == 0 || location.check_kind().is_err() {
                diagnostic_hugr.remove_metadata::<LocationRecord>(node);
                continue;
            }

            // HUGR inlining copies location records into the caller's scope. Use the
            // LLVM line field as an index in diagnostic IR so the original file can
            // still be recovered. The column distinguishes these records from
            // compiler-generated locations, which use column zero.
            location.line_no = *location_ids
                .entry((file, location.line_no))
                .or_insert_with(|| {
                    locations.push(SourceLocation {
                        file: unit.file_table[file].clone(),
                        line: location.line_no,
                        call_site: None,
                    });
                    locations.len()
                });
            location.column = SOURCE_LOCATION_COLUMN as usize;
            diagnostic_hugr.set_metadata::<LocationRecord>(node, location);
        }
        (!locations.is_empty()).then_some((diagnostic_hugr, Self { locations }))
    }

    pub(crate) fn record_call_sites(&mut self, hugr: &mut Hugr) {
        // Inlining turns Call nodes into DFGs and retains their location records.
        // Save cross-file call sites and recover unannotated allocations before
        // HUGR normalization flattens those DFGs.
        let mut remapped = HashMap::new();
        let mut updates = Vec::new();
        for node in hugr.nodes() {
            let origin = SourceLocationId::from_node(hugr, node);
            let op = hugr.get_optype(node);
            let inherit_allocation_site = origin.is_none()
                && (op.cast() == Some(HeliosOp::TryQAlloc) || op.cast() == Some(TketOp::QAlloc));
            if origin.is_none() && !inherit_allocation_site {
                continue;
            }
            let mut call_sites =
                successors(hugr.get_parent(node), |&parent| hugr.get_parent(parent))
                    .filter(|&parent| hugr.get_optype(parent).is_dfg())
                    .filter_map(|parent| SourceLocationId::from_node(hugr, parent));
            let Some(nearest_call) = call_sites.next() else {
                continue;
            };
            let origin = origin.unwrap_or(nearest_call);
            let call_site = call_sites.last().unwrap_or(nearest_call);
            let (Some(origin_location), Some(caller_location)) = (
                self.locations.get(origin.0),
                self.locations.get(call_site.0),
            ) else {
                continue;
            };
            if origin_location.file == caller_location.file {
                if inherit_allocation_site {
                    updates.push((node, origin.0 + 1));
                }
                continue;
            }
            let location = *remapped.entry((origin, call_site)).or_insert_with(|| {
                let mut location = self.locations[origin.0].clone();
                location.call_site = Some(call_site);
                self.locations.push(location);
                self.locations.len()
            });
            updates.push((node, location));
        }
        for (node, line_no) in updates {
            hugr.set_metadata::<LocationRecord>(
                node,
                LocationRecord {
                    kind: "location".to_owned(),
                    line_no,
                    column: SOURCE_LOCATION_COLUMN as usize,
                },
            );
        }
    }

    pub(crate) fn format_location(&self, instruction: InstructionValue<'_>) -> Option<String> {
        let location = self
            .locations
            .get(SourceLocationId::from_instruction(instruction)?.0)?;
        Some(format!("{}:{}", location.file, location.line))
    }

    pub(crate) fn format_locations(
        &self,
        ids: impl IntoIterator<Item = SourceLocationId>,
    ) -> String {
        ids.into_iter()
            .filter_map(|id| self.locations.get(id.0))
            .flat_map(|location| {
                std::iter::once(location)
                    .chain(location.call_site.and_then(|id| self.locations.get(id.0)))
            })
            .map(|location| (&location.file, location.line))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|(file, line)| format!("{file}:{line}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
