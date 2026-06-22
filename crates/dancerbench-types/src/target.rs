//! The systems under test.

use crate::error::DomainError;
use serde::{Deserialize, Serialize};

/// A validator implementation being benchmarked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    /// The Agave (Solana Labs) validator.
    Agave,
    /// The Firedancer (Jump Crypto) validator.
    Firedancer,
}

impl TargetKind {
    /// All known targets.
    #[must_use]
    pub const fn all() -> [TargetKind; 2] {
        [TargetKind::Agave, TargetKind::Firedancer]
    }

    /// The stable wire string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agave => "agave",
            Self::Firedancer => "firedancer",
        }
    }

    /// A human-friendly display name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Agave => "Agave",
            Self::Firedancer => "Firedancer",
        }
    }
}

impl std::str::FromStr for TargetKind {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "agave" => Ok(Self::Agave),
            "firedancer" => Ok(Self::Firedancer),
            other => Err(DomainError::UnknownVariant {
                kind: "target",
                value: other.to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn round_trips() {
        for t in TargetKind::all() {
            assert_eq!(TargetKind::from_str(t.as_str()).unwrap(), t);
        }
    }

    #[test]
    fn rejects_unknown() {
        assert!(TargetKind::from_str("geyser").is_err());
    }

    #[test]
    fn labels_are_capitalised() {
        assert_eq!(TargetKind::Firedancer.label(), "Firedancer");
    }
}
