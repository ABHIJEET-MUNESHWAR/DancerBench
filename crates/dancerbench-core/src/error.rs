//! Core error and port-error types.

use dancerbench_types::DomainError;
use thiserror::Error;

/// Failures returned by outbound ports (adapters).
#[derive(Debug, Error, Clone, PartialEq)]
pub enum PortError {
    /// The dependency is currently unavailable.
    #[error("dependency unavailable: {0}")]
    Unavailable(String),
    /// The operation exceeded its deadline.
    #[error("operation timed out: {0}")]
    Timeout(String),
    /// An unexpected internal failure occurred.
    #[error("internal port error: {0}")]
    Internal(String),
}

impl PortError {
    /// Whether retrying the operation may succeed.
    #[must_use]
    pub const fn is_retryable(&self) -> bool {
        matches!(self, Self::Unavailable(_) | Self::Timeout(_))
    }

    /// Stable wire code.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Unavailable(_) => "unavailable",
            Self::Timeout(_) => "timeout",
            Self::Internal(_) => "internal",
        }
    }
}

/// Errors surfaced by the core engine.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum CoreError {
    /// A domain invariant was violated.
    #[error(transparent)]
    Domain(#[from] DomainError),
    /// An outbound port failed.
    #[error(transparent)]
    Port(#[from] PortError),
    /// A run produced no samples to summarise.
    #[error("benchmark produced no samples")]
    EmptyRun,
    /// The requested iteration count exceeded the configured maximum.
    #[error("iterations {requested} exceed maximum {max}")]
    TooManyIterations {
        /// The requested count.
        requested: u32,
        /// The configured ceiling.
        max: u32,
    },
    /// A requested entity was not found.
    #[error("not found: {0}")]
    NotFound(String),
}

impl CoreError {
    /// Stable wire code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Domain(e) => e.code().as_str(),
            Self::Port(e) => e.code(),
            Self::EmptyRun => "empty_run",
            Self::TooManyIterations { .. } => "too_many_iterations",
            Self::NotFound(_) => "not_found",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_retryable_classification() {
        assert!(PortError::Timeout("x".into()).is_retryable());
        assert!(!PortError::Internal("x".into()).is_retryable());
    }

    #[test]
    fn core_codes() {
        assert_eq!(CoreError::EmptyRun.code(), "empty_run");
        let e: CoreError = PortError::Unavailable("down".into()).into();
        assert_eq!(e.code(), "unavailable");
    }
}
