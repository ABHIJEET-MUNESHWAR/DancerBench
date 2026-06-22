//! Domain events emitted by the engine.

use chrono::{DateTime, Utc};
use dancerbench_types::{TargetKind, WorkloadKind};
use serde::{Deserialize, Serialize};

/// Events published as benchmarks run and comparisons are produced.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum BenchEvent {
    /// A single target/workload run finished.
    RunCompleted {
        /// The benchmarked target.
        target: TargetKind,
        /// The exercised workload.
        workload: WorkloadKind,
        /// Median latency in nanoseconds.
        p50_ns: f64,
        /// When it completed.
        at: DateTime<Utc>,
    },
    /// A head-to-head comparison was computed.
    ComparisonReady {
        /// The compared workload.
        workload: WorkloadKind,
        /// The faster target.
        winner: TargetKind,
        /// Candidate-over-baseline speedup.
        speedup: f64,
        /// When it completed.
        at: DateTime<Utc>,
    },
}

impl BenchEvent {
    /// Discriminant string for logging/metrics.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::RunCompleted { .. } => "run_completed",
            Self::ComparisonReady { .. } => "comparison_ready",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        let e = BenchEvent::RunCompleted {
            target: TargetKind::Agave,
            workload: WorkloadKind::TxExecution,
            p50_ns: 1.0,
            at: Utc::now(),
        };
        assert_eq!(e.kind(), "run_completed");
    }
}
