use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::{self, Write as _};
use std::fs::File;
use std::io::Read;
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
use tket::TketOp;
use tket_qsystem::extension::qsystem::helios::HeliosOp;
use unicode_width::UnicodeWidthStr;

use crate::compilation_error::{
    CompilationError, DIAGNOSTIC_WIDTH, PANIC_MESSAGE_PREFIX, append_wrapped,
};
use crate::inkwell::values::InstructionValue;

const SOURCE_LOCATION_COLUMN: u32 = 1;
const MAX_SOURCE_BYTES: u64 = 4 * 1024 * 1024;
const SOURCE_CONTEXT_LINES: usize = 1;
const GUPPY_MINIMAL_OPT_KEY: &str = "hugr-qir.guppy_minimal_opt";
const GUPPY_SOURCE_WARNING: &str = "Guppy source locations may be inaccurate if the HUGR was compiled without `with_minimal_opt()`.";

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

type SourceReference<'a> = (&'a str, usize);
type LineHighlights<'a> = BTreeMap<usize, BTreeSet<Annotation<'a>>>;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Annotation<'a> {
    label: &'a str,
    origin: Option<SourceReference<'a>>,
}

impl SourceLocation {
    fn reference(&self) -> SourceReference<'_> {
        (&self.file, self.line)
    }
}

impl Annotation<'_> {
    fn text(self, origins: &BTreeMap<SourceReference<'_>, usize>, is_panic: bool) -> String {
        let Some(origin) = self.origin else {
            return self.label.to_owned();
        };
        let kind = if is_panic { "Panic" } else { "Error" };
        let separator = if self.label.is_empty() { "" } else { "\n" };
        format!(
            "{}{separator}{kind} from the Guppy standard library [{}]",
            self.label, origins[&origin]
        )
    }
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
    pub(crate) fn capture(hugr: &Hugr) -> Option<(Hugr, Self)> {
        let root = hugr.module_root();
        let unit = hugr.get_metadata::<CompileUnitRecord>(root)?;
        unit.check_kind().ok()?;
        // A location inherits its filename from its enclosing function. HUGR
        // inlining can change that function when the input spans multiple files.
        let warn_about_inlining = unit.file_table.len() > 1
            && hugr
                .get_metadata_any(root, GUPPY_MINIMAL_OPT_KEY)
                .and_then(|value| value.as_bool())
                != Some(true);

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
        (!locations.is_empty()).then_some((
            diagnostic_hugr,
            Self {
                locations,
                warn_about_inlining,
            },
        ))
    }

    pub(crate) fn record_call_sites(&mut self, hugr: &mut Hugr, inlined_calls: &HashSet<Node>) {
        // Inlining turns Call nodes into DFGs and retains their location records.
        // Save call sites and recover unannotated allocations before
        // HUGR normalization flattens those DFGs.
        let mut remapped = HashMap::new();
        let mut updates = Vec::new();
        let mut unique_callers = HashMap::<SourceLocationId, Option<SourceLocationId>>::new();
        for node in hugr.nodes() {
            let origin = SourceLocationId::from_node(hugr, node);
            let op = hugr.get_optype(node);
            let inherit_allocation_site = origin.is_none()
                && (op.cast() == Some(HeliosOp::TryQAlloc) || op.cast() == Some(TketOp::QAlloc));
            if origin.is_none() && !inherit_allocation_site {
                continue;
            }
            let parents = successors(hugr.get_parent(node), |&parent| hugr.get_parent(parent));
            if let Some(origin) = origin
                && self
                    .locations
                    .get(origin.0)
                    .is_some_and(|location| !location.is_guppy_standard_library)
            {
                let caller = parents
                    .clone()
                    .filter(|parent| inlined_calls.contains(parent))
                    .last()
                    .and_then(|parent| SourceLocationId::from_node(hugr, parent));
                unique_callers
                    .entry(origin)
                    .and_modify(|previous| {
                        if *previous != caller {
                            *previous = None;
                        }
                    })
                    .or_insert(caller);
            }
            let mut call_sites = parents
                .filter(|&parent| hugr.get_optype(parent).is_dfg())
                .filter_map(|parent| SourceLocationId::from_node(hugr, parent));
            let Some(nearest_call) = call_sites.next() else {
                continue;
            };
            let origin = origin.unwrap_or(nearest_call);
            let Some(origin_location) = self.locations.get(origin.0) else {
                continue;
            };
            // A library implementation can span several frames. Attribute it to
            // the expression that called the library, even inside a user helper.
            let call_site = if origin_location.is_guppy_standard_library {
                std::iter::once(nearest_call).chain(call_sites).find(|id| {
                    self.locations
                        .get(id.0)
                        .is_some_and(|loc| !loc.is_guppy_standard_library)
                })
            } else {
                Some(call_sites.last().unwrap_or(nearest_call))
            };
            let Some(call_site) = call_site else {
                continue;
            };
            let Some(caller_location) = self.locations.get(call_site.0) else {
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
        // LLVM can merge panic paths from different invocations into one abort.
        // Report a same-file caller only when the origin has one call site.
        for (origin, caller) in unique_callers {
            if let Some(caller) = caller
                && caller != origin
                && self
                    .locations
                    .get(caller.0)
                    .is_some_and(|location| self.locations[origin.0].file == location.file)
            {
                self.locations[origin.0].call_site = Some(caller);
            }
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

    /// Render source excerpts with numbered references to Guppy standard library locations.
    pub(crate) fn render(&self, error: &CompilationError, source_roots: &[PathBuf]) -> String {
        let mut message = error.summary.clone();
        let mut excerpts = BTreeMap::<SourceReference<'_>, LineHighlights<'_>>::new();
        let mut fallback = BTreeMap::<Option<SourceReference<'_>>, BTreeSet<Annotation<'_>>>::new();
        let mut origins = BTreeSet::new();
        for (id, label) in &error.sites {
            let location = id.and_then(|id| self.locations.get(id.0));
            let origin = location
                .filter(|location| location.is_guppy_standard_library)
                .map(SourceLocation::reference);
            origins.extend(origin);
            let annotation = Annotation { label, origin };
            let caller = location
                .and_then(|location| location.call_site)
                .and_then(|id| self.locations.get(id.0))
                .and_then(|caller| {
                    if location.is_some_and(|location| location.file == caller.file) {
                        error.is_panic.then_some((
                            caller,
                            Annotation {
                                label: "Call leading to the reported panic.",
                                origin: None,
                            },
                        ))
                    } else {
                        Some((caller, annotation))
                    }
                });
            let locations = location
                .into_iter()
                .map(|location| (location, annotation))
                .chain(caller)
                .filter(|(location, _)| !location.is_guppy_standard_library);
            let mut locations = locations.peekable();
            if locations.peek().is_none() {
                fallback.entry(None).or_default().insert(annotation);
            }
            for (location, annotation) in locations {
                excerpts
                    .entry(location.reference())
                    .or_default()
                    .entry(location.column)
                    .or_default()
                    .insert(annotation);
            }
        }
        let origins: BTreeMap<_, _> = origins
            .into_iter()
            .enumerate()
            .map(|(index, source)| (source, index + 1))
            .collect();
        if self.warn_about_inlining && (!excerpts.is_empty() || !origins.is_empty()) {
            message.push('\n');
            append_wrapped(
                &mut message,
                "  Warning: ",
                "           ",
                GUPPY_SOURCE_WARNING,
            );
        }
        for (file, positions) in &excerpts.into_iter().chunk_by(|&((file, _), _)| file) {
            let mut positions: BTreeMap<_, _> = positions
                .map(|((_, line), columns)| (line, columns))
                .collect();
            if let Some(source) = read_source(Path::new(file), source_roots) {
                append_source_excerpt(&mut message, file, &source, &mut positions, &origins, error);
            }
            for (line, columns) in positions {
                fallback
                    .entry(Some((file, line)))
                    .or_default()
                    .extend(columns.into_values().flatten());
            }
        }
        for (location, annotations) in fallback {
            if let Some((file, line)) = location {
                write!(message, "\n\n  At {file}:{line}").unwrap();
            } else if annotations
                .iter()
                .any(|annotation| !annotation.label.is_empty() || annotation.origin.is_some())
            {
                message.push('\n');
            }
            let indent = if location.is_some() { "    " } else { "  " };
            for annotation in annotations {
                append_wrapped(
                    &mut message,
                    indent,
                    indent,
                    &annotation.text(&origins, error.is_panic),
                );
            }
        }
        if !origins.is_empty() {
            message.push_str("\n\n  Guppy standard library origins");
            for ((file, line), index) in origins {
                write!(message, "\n    [{index}] {file}:{line}").unwrap();
            }
        }
        error.append_notes(&mut message);
        message
    }
}

fn is_guppy_standard_library(file: &Path) -> bool {
    file.iter()
        .tuple_windows()
        .any(|(package, module)| package == "guppylang" && module == "std")
}

fn append_source_excerpt<'a>(
    message: &mut String,
    file: &str,
    source: &str,
    positions: &mut BTreeMap<usize, LineHighlights<'a>>,
    origins: &BTreeMap<SourceReference<'a>, usize>,
    error: &CompilationError,
) {
    let width = source.lines().count().to_string().len();
    let mut lines = source.lines();
    let mut next_line = 1;
    let mut previous_excerpt_line = None;
    for (&line, columns) in positions.iter_mut() {
        let first = line.saturating_sub(SOURCE_CONTEXT_LINES).max(next_line);
        let excerpt = lines
            .by_ref()
            .skip(first - next_line)
            .take(line - first + 1)
            .collect_vec();
        let Some(text) = excerpt.last().filter(|_| excerpt.len() == line - first + 1) else {
            break;
        };
        next_line = line + 1;
        let Some(first_column) = columns
            .keys()
            .find_map(|&column| display_column(text, column))
        else {
            continue;
        };
        if previous_excerpt_line.is_none() {
            write!(message, "\n\n  --> {file}:{line}:{}", first_column + 1).unwrap();
            write!(message, "\n{:width$} |", "").unwrap();
        } else if previous_excerpt_line.is_some_and(|previous| first > previous + 1) {
            write!(message, "\n{:width$} | ...", "").unwrap();
        }
        for (offset, text) in excerpt.iter().enumerate() {
            let number = first + offset;
            write!(message, "\n{number:>width$} |").unwrap();
            let text = text.trim_end();
            if !text.is_empty() {
                write!(message, " {}", display_line(text)).unwrap();
            }
        }
        columns.retain(|&column, annotations| {
            let Some(indent) = display_column(text, column) else {
                return true;
            };
            let marker = format!("{:width$} | {:indent$}^", "", "");
            let continuation = format!("{:width$} | {:indent$}  ", "", "");
            for annotation in annotations.iter().copied() {
                let label = annotation.text(origins, error.is_panic);
                let label = if let Some(message) = label.strip_prefix(PANIC_MESSAGE_PREFIX) {
                    if error.panic_site_is_inevitable {
                        format!("Panics with error: {message}")
                    } else {
                        format!("Can panic with message: {message}")
                    }
                } else {
                    label
                };
                if label.is_empty() {
                    write!(message, "\n{marker}").unwrap();
                } else if continuation.width() + 20 > DIAGNOSTIC_WIDTH {
                    write!(message, "\n{marker}").unwrap();
                    let indent = format!("{:width$} |   ", "");
                    append_wrapped(message, &indent, &indent, &label);
                } else {
                    append_wrapped(message, &format!("{marker} "), &continuation, &label);
                }
            }
            false
        });
        previous_excerpt_line = Some(line);
    }
    positions.retain(|_, columns| !columns.is_empty());
}

fn display_column(text: &str, column: usize) -> Option<usize> {
    Some(display_line(text.get(..column)?).width())
}

fn display_line(text: &str) -> String {
    let mut display = String::new();
    for character in text.chars() {
        match character {
            '\t' => display.push_str("    "),
            character if character.is_control() => display.extend(character.escape_default()),
            character => display.push(character),
        }
    }
    display
}

fn read_source(path: &Path, roots: &[PathBuf]) -> Option<String> {
    // Filenames in serialized HUGR are supplied by the producer.
    if roots.is_empty() {
        return None;
    }
    let path = path.canonicalize().ok()?;
    if !roots
        .iter()
        .filter_map(|root| root.canonicalize().ok())
        .any(|root| path.starts_with(root))
    {
        return None;
    }
    let metadata = path.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > MAX_SOURCE_BYTES {
        return None;
    }
    let mut source = String::new();
    File::open(path)
        .ok()?
        .take(MAX_SOURCE_BYTES + 1)
        .read_to_string(&mut source)
        .ok()?;
    (source.len() as u64 <= MAX_SOURCE_BYTES).then_some(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excerpt_aligns_highlights_after_tabs_and_unicode() {
        let mut message = String::new();
        let source = "# Context\n\t界(); a(); b()\n";
        let mut positions = BTreeMap::from([(
            2,
            BTreeMap::from([
                (
                    8,
                    BTreeSet::from([Annotation {
                        label: "",
                        origin: None,
                    }]),
                ),
                (
                    13,
                    BTreeSet::from([Annotation {
                        label: "example error",
                        origin: None,
                    }]),
                ),
            ]),
        )]);
        append_source_excerpt(
            &mut message,
            "test.py",
            source,
            &mut positions,
            &BTreeMap::new(),
            &CompilationError::new("example error"),
        );
        assert_eq!(
            message,
            concat!(
                "\n\n  --> test.py:2:11",
                "\n  |",
                "\n1 | # Context",
                "\n2 |     界(); a(); b()",
                "\n  |           ^",
                "\n  |                ^ example error",
            )
        );
    }

    #[test]
    fn excerpt_omits_highlight_when_column_is_outside_the_line() {
        let mut message = String::new();
        let mut positions = BTreeMap::from([(1, BTreeMap::from([(100, BTreeSet::new())]))]);
        append_source_excerpt(
            &mut message,
            "test.py",
            "panics()",
            &mut positions,
            &BTreeMap::new(),
            &CompilationError::new("example error"),
        );
        assert!(message.is_empty());
        assert!(positions[&1].contains_key(&100));
    }

    #[test]
    fn guppy_library_location_is_reported_without_an_excerpt() {
        let file = "guppylang/std/collections/queue.py";
        let location = SourceLocation {
            file: file.to_owned(),
            line: 124,
            column: 12,
            is_guppy_standard_library: is_guppy_standard_library(Path::new(file)),
            call_site: None,
        };
        let sources = GuppySourceLocations {
            locations: vec![location],
            warn_about_inlining: false,
        };
        let error = CompilationError::panic(false, true).label(
            Some(SourceLocationId(0)),
            "Code can panic with message: \"test\"",
        );
        assert_eq!(
            sources.render(&error, &[]),
            format!(
                "The program may panic at runtime\n\n  Code can panic with message: \"test\"\n  Panic from the Guppy standard library [1]\n\n  Guppy standard library origins\n    [1] {file}:124\n\n  H2 does not support runtime panics."
            )
        );
    }
}
