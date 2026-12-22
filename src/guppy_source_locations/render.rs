use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};

use cap_std::ambient_authority;
#[cfg(unix)]
use cap_std::fs::OpenOptionsExt;
use cap_std::fs::{Dir, OpenOptions};
use itertools::Itertools;
use unicode_width::UnicodeWidthStr;

use super::{GuppySourceLocations, SourceLocation};
use crate::compilation_error::{
    CompilationError, DIAGNOSTIC_WIDTH, DiagnosticKind, SiteLabel, append_wrapped,
};

const MAX_SOURCE_BYTES: u64 = 4 * 1024 * 1024;
const SOURCE_CONTEXT_LINES: usize = 1;
const GUPPY_SOURCE_WARNING: &str = "Guppy source locations may be inaccurate if the HUGR was compiled without `with_minimal_opt()`.";

type SourceReference<'a> = (&'a str, usize);
type LineHighlights<'a> = BTreeMap<usize, BTreeSet<Annotation<'a>>>;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Annotation<'a> {
    label: &'a SiteLabel,
    origin: Option<SourceReference<'a>>,
}

impl SourceLocation {
    fn reference(&self) -> SourceReference<'_> {
        (&self.file, self.line)
    }
}

impl Annotation<'_> {
    fn text(
        self,
        origins: &BTreeMap<SourceReference<'_>, usize>,
        error: &CompilationError,
        excerpt: bool,
    ) -> String {
        let label = self.label.text(excerpt.then_some(error.kind));
        let Some(origin) = self.origin else {
            return label;
        };
        let kind = if error.is_panic() { "Panic" } else { "Error" };
        let separator = if label.is_empty() { "" } else { "\n" };
        format!(
            "{}{separator}{kind} from the Guppy standard library [{}]",
            label, origins[&origin]
        )
    }
}

impl GuppySourceLocations {
    /// Render source excerpts with numbered references to Guppy standard library locations.
    pub(crate) fn render(&self, error: &CompilationError, source_roots: &[PathBuf]) -> String {
        let mut message = error.summary.clone();
        let mut excerpts = BTreeMap::<SourceReference<'_>, LineHighlights<'_>>::new();
        let mut fallback = BTreeMap::<Option<SourceReference<'_>>, BTreeSet<Annotation<'_>>>::new();
        let mut origins = BTreeSet::new();
        let caller_label = SiteLabel::Text("Call leading to the reported panic.".to_owned());
        for (id, label) in &error.sites {
            let location = id.and_then(|id| self.locations.get(id.0));
            let origin = location
                .filter(|location| location.is_guppy_standard_library)
                .map(SourceLocation::reference);
            origins.extend(origin);
            let annotation = Annotation { label, origin };
            let caller = location
                .filter(|_| error.kind != DiagnosticKind::Cycle)
                .and_then(|location| location.call_site)
                .and_then(|id| self.locations.get(id.0))
                .and_then(|caller| {
                    if location.is_some_and(|location| location.file == caller.file) {
                        error.is_panic().then_some((
                            caller,
                            Annotation {
                                label: &caller_label,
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
        let roots = source_roots
            .iter()
            .filter_map(|root| {
                let path = std::path::absolute(root).ok()?;
                let dir = Dir::open_ambient_dir(&path, ambient_authority()).ok()?;
                Some((path, dir))
            })
            .collect_vec();
        for (file, positions) in &excerpts.into_iter().chunk_by(|&((file, _), _)| file) {
            let mut positions: BTreeMap<_, _> = positions
                .map(|((_, line), columns)| (line, columns))
                .collect();
            if let Some(source) = read_source(Path::new(file), self.directory.as_deref(), &roots) {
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
                write!(message, "\n\n  At {}:{line}", display_line(file)).unwrap();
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
                    &annotation.text(&origins, error, false),
                );
            }
        }
        if !origins.is_empty() {
            message.push_str("\n\n  Guppy standard library origins");
            for ((file, line), index) in origins {
                write!(message, "\n    [{index}] {}:{line}", display_line(file)).unwrap();
            }
        }
        error.append_notes(&mut message);
        message
    }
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
            write!(
                message,
                "\n\n  --> {}:{line}:{}",
                display_line(file),
                first_column + 1
            )
            .unwrap();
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
                let label = annotation.text(origins, error, true);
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

fn read_source(path: &Path, directory: Option<&Path>, roots: &[(PathBuf, Dir)]) -> Option<String> {
    // Filenames in serialized HUGR are supplied by the producer.
    if roots.is_empty() {
        return None;
    }
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        directory?.join(path)
    };
    let mut options = OpenOptions::new();
    options.read(true);
    // Opening a FIFO must not block before we can check the file type.
    #[cfg(unix)]
    options.custom_flags(libc::O_NONBLOCK);
    // Only the directory handle authorizes lookup. The prefix selects the
    // relative name, and cap-std confines resolution to that directory.
    let file = roots.iter().find_map(|(root, dir)| {
        let relative = path.strip_prefix(root).ok().or_else(|| {
            // A trusted root may be an alias or contain parent components.
            path.strip_prefix(root.canonicalize().ok()?).ok()
        })?;
        dir.open_with(relative, &options).ok()
    })?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > MAX_SOURCE_BYTES {
        return None;
    }
    let mut source = String::new();
    file.take(MAX_SOURCE_BYTES + 1)
        .read_to_string(&mut source)
        .ok()?;
    (source.len() as u64 <= MAX_SOURCE_BYTES).then_some(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guppy_source_locations::{SourceLocationId, is_guppy_standard_library};

    #[test]
    fn excerpt_aligns_highlights_after_tabs_and_unicode() {
        let mut message = String::new();
        let source = "# Context\n\t界(); a(); b()\n";
        let empty = SiteLabel::Text(String::new());
        let example = SiteLabel::Text("example error".to_owned());
        let mut positions = BTreeMap::from([(
            2,
            BTreeMap::from([
                (
                    8,
                    BTreeSet::from([Annotation {
                        label: &empty,
                        origin: None,
                    }]),
                ),
                (
                    13,
                    BTreeSet::from([Annotation {
                        label: &example,
                        origin: None,
                    }]),
                ),
            ]),
        )]);
        append_source_excerpt(
            &mut message,
            "test\nfile.py",
            source,
            &mut positions,
            &BTreeMap::new(),
            &CompilationError::new("example error"),
        );
        assert_eq!(
            message,
            concat!(
                "\n\n  --> test\\nfile.py:2:11",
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
        let file = "guppylang/std/collections/queue\r.py";
        let location = SourceLocation {
            file: file.to_owned(),
            line: 124,
            column: 12,
            is_guppy_standard_library: is_guppy_standard_library(Path::new(file)),
            call_site: None,
        };
        let sources = GuppySourceLocations {
            locations: vec![location],
            directory: None,
            warn_about_inlining: false,
        };
        let error = CompilationError::panic(
            false,
            [(Some(SourceLocationId(0)), Some("test".to_owned()))].into_iter(),
        );
        assert_eq!(
            sources.render(&error, &[]),
            "The program may panic at runtime\n\n  Code can panic with message: \"test\"\n  Panic from the Guppy standard library [1]\n\n  Guppy standard library origins\n    [1] guppylang/std/collections/queue\\r.py:124\n\n  H2 does not support runtime panics."
        );
    }
}
