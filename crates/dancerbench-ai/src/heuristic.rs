//! A deterministic, rule-based result advisor.

use async_trait::async_trait;
use dancerbench_core::{PortError, Recommendation, ResultAdvisor, Urgency};
use dancerbench_types::{Comparison, WorkloadKind};

/// Maps head-to-head comparisons to prioritised, actionable recommendations
/// using fixed rules (no external calls, fully reproducible).
#[derive(Debug, Clone, Copy, Default)]
pub struct HeuristicResultAdvisor;

impl HeuristicResultAdvisor {
    /// Construct the advisor.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    fn workload_hint(workload: WorkloadKind) -> &'static str {
        match workload {
            WorkloadKind::TxExecution => "transaction execution throughput",
            WorkloadKind::VoteSigning => "vote-signing latency",
            WorkloadKind::ShredPropagation => "shred propagation/assembly",
            WorkloadKind::BankingStage => "banking-stage pipeline latency",
            WorkloadKind::SnapshotLoad => "snapshot load / accounts hydration",
            WorkloadKind::QuicIngest => "QUIC ingest round-trip",
        }
    }

    /// Turn a single comparison into a recommendation.
    #[must_use]
    pub fn recommend_for(c: &Comparison) -> Recommendation {
        let improvement = c.improvement_pct().abs();
        let urgency = if improvement >= 25.0 {
            Urgency::High
        } else if improvement >= 8.0 {
            Urgency::Medium
        } else {
            Urgency::Low
        };
        let hint = Self::workload_hint(c.workload);
        let action = format!("Run {} for {}", c.winner.label(), hint);
        let rationale = format!(
            "{} is {:.0}% faster on {} (p50 {:.0}ns vs {:.0}ns)",
            c.winner.label(),
            improvement,
            hint,
            c.candidate_p50.min(c.baseline_p50),
            c.candidate_p50.max(c.baseline_p50),
        );
        Recommendation::new(action, urgency, rationale)
    }
}

#[async_trait]
impl ResultAdvisor for HeuristicResultAdvisor {
    async fn advise(&self, comparisons: &[Comparison]) -> Result<Vec<Recommendation>, PortError> {
        if comparisons.is_empty() {
            return Ok(vec![Recommendation::new(
                "Collect benchmark data",
                Urgency::Low,
                "No comparisons are available yet; run a suite first",
            )]);
        }
        Ok(comparisons.iter().map(Self::recommend_for).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dancerbench_types::TargetKind;

    fn cmp(b: f64, c: f64) -> Comparison {
        Comparison::evaluate(
            WorkloadKind::TxExecution,
            TargetKind::Agave,
            TargetKind::Firedancer,
            b,
            c,
        )
    }

    #[tokio::test]
    async fn empty_yields_collect_advice() {
        let recs = HeuristicResultAdvisor::new().advise(&[]).await.unwrap();
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].urgency, Urgency::Low);
    }

    #[tokio::test]
    async fn large_gap_is_high_urgency() {
        let recs = HeuristicResultAdvisor::new()
            .advise(&[cmp(200.0, 100.0)])
            .await
            .unwrap();
        assert_eq!(recs[0].urgency, Urgency::High);
        assert!(recs[0].action.contains("Firedancer"));
    }

    #[tokio::test]
    async fn small_gap_is_low_urgency() {
        let recs = HeuristicResultAdvisor::new()
            .advise(&[cmp(102.0, 100.0)])
            .await
            .unwrap();
        assert_eq!(recs[0].urgency, Urgency::Low);
    }
}
