//! Strongly-typed identifiers.

use serde::{Deserialize, Serialize};

/// Maximum length of a run label.
pub const MAX_RUN_LABEL_LEN: usize = 64;

/// A monotonic benchmark-run identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RunId(u64);

impl RunId {
    /// Construct a run id from a raw counter value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// The underlying counter value.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for RunId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "run-{:08}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_is_zero_padded() {
        assert_eq!(RunId::new(7).to_string(), "run-00000007");
        assert_eq!(RunId::new(7).value(), 7);
    }

    #[test]
    fn ordering_is_numeric() {
        assert!(RunId::new(1) < RunId::new(2));
    }
}
