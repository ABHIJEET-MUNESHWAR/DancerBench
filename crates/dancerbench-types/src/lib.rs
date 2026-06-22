//! Pure domain types for DancerBench.
//!
//! This crate contains only value types and their invariants; it performs no
//! I/O and depends on no runtime, web, or database framework.

#![forbid(unsafe_code)]

pub mod comparison;
pub mod error;
pub mod ids;
pub mod measurement;
pub mod stats;
pub mod target;
pub mod workload;

pub use comparison::Comparison;
pub use error::{DomainError, ErrorCode};
pub use ids::{RunId, MAX_RUN_LABEL_LEN};
pub use measurement::RunResult;
pub use stats::Percentiles;
pub use target::TargetKind;
pub use workload::WorkloadKind;
