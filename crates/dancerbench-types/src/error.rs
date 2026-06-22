//! Domain error type and stable error codes.

use thiserror::Error;

/// Stable, machine-readable error codes for the domain layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// A required identifier was empty.
    EmptyId,
    /// An identifier exceeded its maximum length.
    IdTooLong,
    /// A numeric value was outside its valid range.
    OutOfRange,
    /// An unknown discriminant string was supplied.
    UnknownVariant,
}

impl ErrorCode {
    /// The stable wire string for this code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EmptyId => "empty_id",
            Self::IdTooLong => "id_too_long",
            Self::OutOfRange => "out_of_range",
            Self::UnknownVariant => "unknown_variant",
        }
    }
}

/// Errors raised when constructing or validating domain values.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum DomainError {
    /// A required identifier was empty.
    #[error("identifier `{field}` must not be empty")]
    EmptyId {
        /// The offending field name.
        field: &'static str,
    },
    /// An identifier exceeded its maximum length.
    #[error("identifier `{field}` exceeds maximum length {max}")]
    IdTooLong {
        /// The offending field name.
        field: &'static str,
        /// The maximum permitted length.
        max: usize,
    },
    /// A numeric value was outside its valid range.
    #[error("value `{value}` for `{field}` is out of range")]
    OutOfRange {
        /// The offending field name.
        field: &'static str,
        /// The offending value.
        value: f64,
    },
    /// An unknown discriminant string was supplied.
    #[error("`{value}` is not a valid {kind}")]
    UnknownVariant {
        /// The category being parsed.
        kind: &'static str,
        /// The unrecognised input.
        value: String,
    },
}

impl DomainError {
    /// The stable error code for this error.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::EmptyId { .. } => ErrorCode::EmptyId,
            Self::IdTooLong { .. } => ErrorCode::IdTooLong,
            Self::OutOfRange { .. } => ErrorCode::OutOfRange,
            Self::UnknownVariant { .. } => ErrorCode::UnknownVariant,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_stable() {
        assert_eq!(ErrorCode::EmptyId.as_str(), "empty_id");
        assert_eq!(ErrorCode::OutOfRange.as_str(), "out_of_range");
    }

    #[test]
    fn error_maps_to_code() {
        let e = DomainError::OutOfRange {
            field: "value",
            value: -1.0,
        };
        assert_eq!(e.code(), ErrorCode::OutOfRange);
        assert!(e.to_string().contains("out of range"));
    }
}
