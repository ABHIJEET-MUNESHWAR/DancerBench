//! Recommendation value types produced by the advisor port.

use serde::{Deserialize, Serialize};

/// How strongly a recommendation should be acted upon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Urgency {
    /// Informational; no action required.
    Low,
    /// Worth scheduling.
    Medium,
    /// Act soon.
    High,
}

impl Urgency {
    /// Stable wire string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

/// A concrete, prioritised recommendation derived from comparisons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Recommendation {
    /// The suggested action.
    pub action: String,
    /// How urgent the action is.
    pub urgency: Urgency,
    /// Why the action is recommended.
    pub rationale: String,
}

impl Recommendation {
    /// Build a recommendation.
    #[must_use]
    pub fn new(action: impl Into<String>, urgency: Urgency, rationale: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            urgency,
            rationale: rationale.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds() {
        let r = Recommendation::new("switch", Urgency::High, "faster");
        assert_eq!(r.urgency.as_str(), "high");
        assert_eq!(r.action, "switch");
    }
}
