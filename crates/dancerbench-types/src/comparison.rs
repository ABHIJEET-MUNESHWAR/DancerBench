//! Head-to-head comparison between two targets on a workload.

use crate::target::TargetKind;
use crate::workload::WorkloadKind;
use serde::{Deserialize, Serialize};

/// Outcome of comparing a candidate target against a baseline target.
///
/// All workloads measure per-operation latency, so a *lower* p50 is better.
/// `speedup` is `baseline_p50 / candidate_p50`: values above one mean the
/// candidate is faster.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Comparison {
    /// The workload compared.
    pub workload: WorkloadKind,
    /// The reference target.
    pub baseline: TargetKind,
    /// The target measured against the baseline.
    pub candidate: TargetKind,
    /// Baseline median latency (ns).
    pub baseline_p50: f64,
    /// Candidate median latency (ns).
    pub candidate_p50: f64,
    /// `baseline_p50 / candidate_p50` (>1 means candidate is faster).
    pub speedup: f64,
    /// The faster target.
    pub winner: TargetKind,
}

impl Comparison {
    /// Compute a comparison from the two medians.
    ///
    /// Zero or non-finite candidate medians yield a `speedup` of `1.0` and a
    /// baseline winner, so the result is always well-formed.
    #[must_use]
    pub fn evaluate(
        workload: WorkloadKind,
        baseline: TargetKind,
        candidate: TargetKind,
        baseline_p50: f64,
        candidate_p50: f64,
    ) -> Self {
        let speedup = if candidate_p50 > 0.0 && baseline_p50.is_finite() {
            baseline_p50 / candidate_p50
        } else {
            1.0
        };
        let winner = if candidate_p50 > 0.0 && candidate_p50 < baseline_p50 {
            candidate
        } else {
            baseline
        };
        Self {
            workload,
            baseline,
            candidate,
            baseline_p50,
            candidate_p50,
            speedup,
            winner,
        }
    }

    /// Percentage improvement of the candidate over the baseline.
    ///
    /// Positive means the candidate is faster.
    #[must_use]
    pub fn improvement_pct(&self) -> f64 {
        if self.baseline_p50 <= 0.0 {
            return 0.0;
        }
        (self.baseline_p50 - self.candidate_p50) / self.baseline_p50 * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_faster_wins() {
        let c = Comparison::evaluate(
            WorkloadKind::TxExecution,
            TargetKind::Agave,
            TargetKind::Firedancer,
            200.0,
            100.0,
        );
        assert_eq!(c.winner, TargetKind::Firedancer);
        assert!((c.speedup - 2.0).abs() < 1e-9);
        assert!((c.improvement_pct() - 50.0).abs() < 1e-9);
    }

    #[test]
    fn baseline_faster_wins() {
        let c = Comparison::evaluate(
            WorkloadKind::VoteSigning,
            TargetKind::Agave,
            TargetKind::Firedancer,
            100.0,
            200.0,
        );
        assert_eq!(c.winner, TargetKind::Agave);
        assert!(c.speedup < 1.0);
        assert!(c.improvement_pct() < 0.0);
    }

    #[test]
    fn zero_candidate_is_safe() {
        let c = Comparison::evaluate(
            WorkloadKind::QuicIngest,
            TargetKind::Agave,
            TargetKind::Firedancer,
            100.0,
            0.0,
        );
        assert_eq!(c.speedup, 1.0);
        assert_eq!(c.winner, TargetKind::Agave);
    }
}
