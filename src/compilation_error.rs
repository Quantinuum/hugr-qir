//! Expected program restrictions, distinct from unexpected compiler failures.

use std::collections::BTreeSet;
use std::fmt::{self, Write as _};

use unicode_width::UnicodeWidthStr;

use crate::guppy_source_locations::SourceLocationId;

/// Heading shared by the command-line and Python interfaces.
pub const COMPILATION_FAILURE_HEADING: &str = "HUGR-QIR compilation failed";
pub(crate) const DIAGNOSTIC_WIDTH: usize = 80;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DiagnosticKind {
    Restriction,
    Cycle,
    Panic,
    /// Every execution reaches the same abort.
    InevitablePanicSite,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum SiteLabel {
    LoopExitCondition,
    BranchCondition,
    RecursionCondition,
    RepeatedOperation,
    PanicMessage(Option<String>),
    Text(String),
}

impl SiteLabel {
    pub(crate) fn is_empty(&self) -> bool {
        matches!(self, Self::Text(text) if text.is_empty())
    }

    pub(crate) fn text(&self, excerpt: Option<DiagnosticKind>) -> String {
        match self {
            Self::LoopExitCondition => "Loop exit condition.".to_owned(),
            Self::BranchCondition => "Branch condition.".to_owned(),
            Self::RecursionCondition => "Recursion condition.".to_owned(),
            Self::RepeatedOperation => "Repeated operation.".to_owned(),
            Self::Text(text) => text.clone(),
            Self::PanicMessage(None) => "The panic message is unavailable.".to_owned(),
            Self::PanicMessage(Some(message)) => match excerpt {
                Some(DiagnosticKind::InevitablePanicSite) => {
                    format!("Panics with error: {message:?}")
                }
                Some(_) => format!("Can panic with message: {message:?}"),
                None => format!("Code can panic with message: {message:?}"),
            },
        }
    }
}

/// A user-facing compilation failure that does not need a compiler-bug hint.
/// Keep this typed inside `anyhow::Error` so callers can classify it even when
/// additional diagnostic context has been attached.
#[derive(Clone, Debug)]
pub struct CompilationError {
    pub(crate) summary: String,
    pub(crate) sites: Vec<(Option<SourceLocationId>, SiteLabel)>,
    notes: Vec<String>,
    /// The error refers to operations whose source locations can be tracked.
    pub(crate) has_source_site: bool,
    pub(crate) kind: DiagnosticKind,
}

impl CompilationError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            summary: message.into(),
            sites: Vec::new(),
            notes: Vec::new(),
            has_source_site: false,
            kind: DiagnosticKind::Restriction,
        }
    }

    pub(crate) fn cycle(
        max_loop_unroll: usize,
        sites: impl Iterator<Item = (SourceLocationId, SiteLabel)>,
    ) -> Self {
        let mut error = Self::new("The compiler could not unroll a loop or recursion cycle.")
            .note(format!(
                "The iteration count is unknown at compile time or exceeds the limit of {max_loop_unroll}."
            ));
        error.kind = DiagnosticKind::Cycle;
        error.has_source_site = true;
        error.sites = sites.map(|(id, label)| (Some(id), label)).collect();
        error
    }

    pub(crate) fn panic(
        always: bool,
        sites: impl ExactSizeIterator<Item = (Option<SourceLocationId>, Option<String>)>,
    ) -> Self {
        let mut error = if always {
            Self::new("The program will panic at runtime")
        } else {
            Self::new("The program may panic at runtime")
                .note("H2 does not support runtime panics.")
        };
        error.kind = if always && sites.len() == 1 {
            DiagnosticKind::InevitablePanicSite
        } else {
            DiagnosticKind::Panic
        };
        error.has_source_site = true;
        error.sites = sites
            .map(|(location, message)| (location, SiteLabel::PanicMessage(message)))
            .collect();
        error
    }

    pub(crate) fn is_panic(&self) -> bool {
        matches!(
            self.kind,
            DiagnosticKind::Panic | DiagnosticKind::InevitablePanicSite
        )
    }

    /// Keep the original classification and any reasons lost during diagnostic compilation.
    pub(crate) fn merge_panic_sites(&self, diagnostic: &Self) -> Self {
        let mut merged = self.clone();
        if self.kind == DiagnosticKind::InevitablePanicSite
            && self.kind == diagnostic.kind
            && let [(site, SiteLabel::PanicMessage(original))] = merged.sites.as_mut_slice()
            && let [(location, SiteLabel::PanicMessage(recovered))] = diagnostic.sites.as_slice()
            && (original.is_none() || recovered.is_none())
        {
            *site = location.or(*site);
            if original.is_none() {
                original.clone_from(recovered);
            }
            return merged;
        }
        let recovered: BTreeSet<_> = diagnostic.sites.iter().map(|(_, label)| label).collect();
        merged.sites = diagnostic.sites.clone();
        merged.sites.extend(
            self.sites
                .iter()
                .filter(|(_, label)| !recovered.contains(label))
                .cloned(),
        );
        if self.kind != diagnostic.kind || merged.sites.len() != 1 {
            merged.kind = DiagnosticKind::Panic;
        }
        merged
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

    fn labels(&self) -> BTreeSet<&SiteLabel> {
        self.sites
            .iter()
            .map(|(_, label)| label)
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
        self.sites.extend(
            labels
                .into_iter()
                .map(|(site, label)| (site, SiteLabel::Text(label))),
        );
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
                append_wrapped(&mut message, "  ", "  ", &label.text(None));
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
    fn one_known_reason_is_enough_for_a_single_inevitable_panic() {
        let unknown = CompilationError::panic(true, [(None, None)].into_iter());
        let known = CompilationError::panic(true, [(None, Some("reason".into()))].into_iter());
        for merged in [
            unknown.merge_panic_sites(&known),
            known.merge_panic_sites(&unknown),
        ] {
            assert_eq!(merged.kind, DiagnosticKind::InevitablePanicSite);
            assert_eq!(merged.sites, known.sites);
        }
    }

    #[test]
    fn conflicting_panic_reasons_preserve_both_without_claiming_an_inevitable_site() {
        let panic = |reason: &str| {
            CompilationError::panic(true, [(None, Some(reason.to_owned()))].into_iter())
        };
        let original = panic("original");
        let merged = original.merge_panic_sites(&panic("recovered"));
        assert_eq!(merged.kind, DiagnosticKind::Panic);
        assert_eq!(merged.sites.len(), 2);
        assert_eq!(
            original.merge_panic_sites(&original).kind,
            DiagnosticKind::InevitablePanicSite
        );
    }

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
