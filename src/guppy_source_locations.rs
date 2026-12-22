mod call_sites;
mod recursion;
mod render;

use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::iter::successors;
use std::path::{Path, PathBuf};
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
use itertools::Itertools;

use crate::compilation_error::{CompilationError, SiteLabel};
use crate::inkwell::values::InstructionValue;

const SOURCE_LOCATION_COLUMN: u32 = 1;
const GUPPY_MINIMAL_OPT_KEY: &str = "hugr-qir.guppy_minimal_opt";

pub(crate) const GUPPY_DEBUG_HINT: &str = "For source locations, regenerate the HUGR from Guppy with `entrypoint.with_minimal_opt().compile(debug_mode=True)`, or pass `debug_mode=True` to `guppy_to_qir_str` or `guppy_to_qir_bytes`.";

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
    directory: Option<PathBuf>,
    warn_about_inlining: bool,
}

#[derive(Clone)]
struct SourceLocation {
    file: String,
    line: usize,
    /// Guppy records the zero-based UTF-8 byte offset within the line.
    column: usize,
    is_guppy_standard_library: bool,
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
    pub(crate) fn refine_cycle(hugr: &Hugr, error: &mut CompilationError, sources: Option<&Self>) {
        match recursion::classify_cycle(hugr, error) {
            Some(recursion::Cycle::Loop) => {
                error.summary = "The compiler could not unroll a loop.".to_owned();
            }
            Some(recursion::Cycle::Recursion(chain)) => {
                if let Some(sources) = sources {
                    sources.annotate_recursion(error, chain);
                }
                return;
            }
            None => {}
        }
        if let Some(sources) = sources {
            sources.retain_loop_lines(error);
        }
    }

    fn user_site(&self, site: SourceLocationId) -> Option<SourceLocationId> {
        let location = self.locations.get(site.0)?;
        if location.is_guppy_standard_library {
            location.call_site
        } else {
            Some(site)
        }
    }

    fn retain_loop_lines(&self, error: &mut CompilationError) {
        // Show where an inlined condition is called before unrelated body operations.
        if let Some(&(Some(site), SiteLabel::LoopExitCondition)) = error.sites.first()
            && let Some(condition) = self.locations.get(site.0)
            && !condition.is_guppy_standard_library
            && let Some(caller) = condition.call_site
            && !matches!(error.sites.get(1), Some((_, SiteLabel::LoopExitCondition)))
        {
            error.sites.insert(
                1,
                (Some(caller), SiteLabel::Text("Called here.".to_owned())),
            );
        }
        let mut lines = BTreeSet::new();
        error.sites.retain_mut(|(site, _)| {
            let Some(id) = site.and_then(|id| self.user_site(id)) else {
                return false;
            };
            *site = Some(id);
            let location = &self.locations[id.0];
            lines.len() < 2 && lines.insert((&location.file, location.line))
        });
    }

    pub(crate) fn capture(hugr: &Hugr) -> Option<(Hugr, Self)> {
        let root = hugr.module_root();
        let unit = hugr.get_metadata::<CompileUnitRecord>(root)?;
        unit.check_kind().ok()?;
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
                .entry((file, location.line_no, location.column))
                .or_insert_with(|| {
                    locations.push(SourceLocation {
                        file: unit.file_table[file].clone(),
                        line: location.line_no,
                        column: location.column,
                        is_guppy_standard_library: is_guppy_standard_library(Path::new(
                            &unit.file_table[file],
                        )),
                        call_site: None,
                    });
                    locations.len()
                });
            location.column = SOURCE_LOCATION_COLUMN as usize;
            diagnostic_hugr.set_metadata::<LocationRecord>(node, location);
        }
        // Guppy records the script invoking compile() as the unit filename.
        // Count it only when it also supplies source locations. Keep the other
        // files because inlining may have removed their function records.
        let mut source_files = unit
            .file_table
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != unit.filename)
            .map(|(_, file)| file)
            .chain(locations.iter().map(|location| &location.file));
        let warn_about_inlining = hugr
            .get_metadata_any(root, GUPPY_MINIMAL_OPT_KEY)
            .and_then(|value| value.as_bool())
            != Some(true)
            && !source_files.all_equal();
        (!locations.is_empty()).then_some((
            diagnostic_hugr,
            Self {
                locations,
                directory: compilation_directory(&unit.directory),
                warn_about_inlining,
            },
        ))
    }
}

fn compilation_directory(directory: &str) -> Option<PathBuf> {
    let path = Path::new(directory);
    if path.is_absolute() {
        return Some(path.to_owned());
    }
    let uri = url::Url::parse(directory).ok()?;
    if uri.scheme() != "file" || uri.host_str().is_some() {
        return None;
    }
    uri.to_file_path().ok()
}

fn is_guppy_standard_library(file: &Path) -> bool {
    file.iter()
        .tuple_windows()
        .any(|(package, module)| package == "guppylang" && module == "std")
}
