//! A completed benchmark run result.

use crate::ids::RunId;
use crate::stats::Percentiles;
use crate::target::TargetKind;
use crate::workload::WorkloadKind;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// The outcome of running one workload against one target: a latency summary.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RunResult {
    /// Identifier of the run that produced this result.
    pub run_id: RunId,
    /// The target that was benchmarked.
    pub target: TargetKind,
    /// The workload that was exercised.
    pub workload: WorkloadKind,
    /// Number of iterations executed.
    pub iterations: u32,
    /// Per-operation nanosecond latency distribution.
    pub latency: Percentiles,
    /// When the run completed.
    pub completed_at: DateTime<Utc>,
}

impl RunResult {
    /// Construct a run result.
    #[must_use]
    pub fn new(
        run_id: RunId,
        target: TargetKind,
        workload: WorkloadKind,
        iterations: u32,
        latency: Percentiles,
        completed_at: DateTime<Utc>,
    ) -> Self {
        Self {
            run_id,
            target,
            workload,
            iterations,
            latency,
            completed_at,
        }
    }

    /// Median per-operation latency in nanoseconds.
    #[must_use]
    pub fn p50_ns(&self) -> f64 {
        self.latency.p50
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pct(p50: f64) -> Percentiles {
        Percentiles {
            count: 10,
            min: p50,
            p50,
            p90: p50,
            p99: p50,
            max: p50,
            mean: p50,
        }
    }

    #[test]
    fn exposes_p50() {
        let r = RunResult::new(
            RunId::new(1),
            TargetKind::Agave,
            WorkloadKind::TxExecution,
            100,
            pct(42.0),
            Utc::now(),
        );
        assert!((r.p50_ns() - 42.0).abs() < 1e-9);
        assert_eq!(r.target, TargetKind::Agave);
    }
}
