//! Expected program restrictions, distinct from unexpected compiler failures.

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};

use unicode_width::UnicodeWidthStr;

use crate::guppy_source_locations::SourceLocationId;

/// Heading shared by the command-line and Python interfaces.
pub const COMPILATION_FAILURE_HEADING: &str = "HUGR-QIR compilation failed";
pub(crate) const DIAGNOSTIC_WIDTH: usize = 80;
pub(crate) const PANIC_MESSAGE_PREFIX: &str = "Code can panic with message: ";

/// A user-facing compilation failure that does not need a compiler-bug hint.
/// Keep this typed inside `anyhow::Error` so callers can classify it even when
/// additional diagnostic context has been attached.
#[derive(Clone, Debug)]
pub struct CompilationError {
    pub(crate) summary: String,
    pub(crate) sites: Vec<(Option<SourceLocationId>, String)>,
    notes: Vec<String>,
    /// The error refers to operations whose source locations can be tracked.
    pub(crate) has_source_site: bool,
    pub(crate) is_panic: bool,
    pub(crate) panic_site_is_inevitable: bool,
}

impl CompilationError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            summary: message.into(),
            sites: Vec::new(),
            notes: Vec::new(),
            has_source_site: false,
            is_panic: false,
            panic_site_is_inevitable: false,
        }
    }

    pub(crate) fn panic(always: bool, single_site: bool) -> Self {
        let mut error = if always {
            Self::new("The program will panic at runtime")
        } else {
            Self::new("The program may panic at runtime")
                .note("H2 does not support runtime panics.")
        };
        error.is_panic = true;
        error.panic_site_is_inevitable = always && single_site;
        error
    }

    pub(crate) fn note(mut self, note: impl Into<String>) -> Self {
        self.add_note(note);
        self
    }

    pub(crate) fn add_note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    pub(crate) fn append_notes(&self, message: &mut String) {
        for note in &self.notes {
            message.push('\n');
            append_wrapped(message, "  ", "  ", note);
        }
    }

    pub(crate) fn matches(&self, other: &Self) -> bool {
        self.summary == other.summary && self.notes == other.notes && {
            let ours = self.labels();
            let theirs = other.labels();
            ours.is_empty() || theirs.is_empty() || ours == theirs
        }
    }

    fn labels(&self) -> BTreeSet<&str> {
        self.sites
            .iter()
            .map(|(_, label)| label.as_str())
            .filter(|label| !label.is_empty())
            .collect()
    }

    pub(crate) fn at(self, locations: impl IntoIterator<Item = SourceLocationId>) -> Self {
        self.with_labels(locations.into_iter().map(|id| (Some(id), String::new())))
    }

    pub(crate) fn label(
        self,
        location: Option<SourceLocationId>,
        label: impl Into<String>,
    ) -> Self {
        self.with_labels([(location, label.into())])
    }

    pub(crate) fn with_labels(
        mut self,
        labels: impl IntoIterator<Item = (Option<SourceLocationId>, String)>,
    ) -> Self {
        self.has_source_site = true;
        self.sites.extend(labels);
        self
    }
}

impl fmt::Display for CompilationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut message = self.summary.clone();
        let labels = self.labels();
        if !labels.is_empty() {
            message.push('\n');
            for label in labels {
                append_wrapped(&mut message, "  ", "  ", label);
            }
        }
        self.append_notes(&mut message);
        f.write_str(&message)
    }
}

impl std::error::Error for CompilationError {}

/// Wrap prose at spaces while keeping surrounding source and paths intact.
pub(crate) fn append_wrapped(output: &mut String, prefix: &str, continuation: &str, text: &str) {
    let mut prefix = prefix;
    for mut line in text.lines() {
        while !line.is_empty() {
            let available = DIAGNOSTIC_WIDTH.saturating_sub(prefix.width());
            let end = line
                .match_indices(' ')
                .map(|(index, _)| index)
                .chain([line.len()])
                .take_while(|&index| line[..index].width() <= available)
                .last()
                .filter(|&index| index > 0)
                .unwrap_or_else(|| line.find(' ').unwrap_or(line.len()));
            write!(output, "\n{prefix}{}", line[..end].trim_end()).unwrap();
            line = line[end..].trim_start();
            prefix = continuation;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remains_classifiable_through_context() {
        let error = anyhow::Error::new(CompilationError::new("unsupported operation"))
            .context("emitting function main");
        let expected = error.downcast_ref::<CompilationError>().unwrap();
        assert_eq!(expected.to_string(), "unsupported operation");
        assert_eq!(
            format!("{error:#}"),
            "emitting function main: unsupported operation"
        );
    }
}
