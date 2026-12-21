//! Expected program restrictions, distinct from unexpected compiler failures.

use std::fmt;

use crate::guppy_source_locations::SourceLocationId;

/// A user-facing compilation failure that does not need a compiler-bug hint.
/// Keep this typed inside `anyhow::Error` so callers can classify it even when
/// additional diagnostic context has been attached.
#[derive(Debug)]
pub struct CompilationError {
    message: String,
    pub(crate) locations: Vec<SourceLocationId>,
    pub(crate) is_panic: bool,
}

impl CompilationError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            locations: Vec::new(),
            is_panic: false,
        }
    }

    pub(crate) fn panic(message: impl Into<String>) -> Self {
        Self {
            is_panic: true,
            ..Self::new(message)
        }
    }

    pub(crate) fn at(mut self, locations: impl IntoIterator<Item = SourceLocationId>) -> Self {
        self.locations.extend(locations);
        self
    }
}

impl fmt::Display for CompilationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.message.fmt(f)
    }
}

impl std::error::Error for CompilationError {}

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
