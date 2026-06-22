//! GraphQL DTOs (anti-corruption layer) mirroring the domain types.

use async_graphql::{Enum, SimpleObject};
use chrono::{DateTime, Utc};
use dancerbench_core::{BenchEvent, Recommendation, Urgency};
use dancerbench_types::{Comparison, Percentiles, RunResult, TargetKind, WorkloadKind};

/// GraphQL mirror of [`TargetKind`].
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum TargetKindGql {
    /// The Agave validator.
    Agave,
    /// The Firedancer validator.
    Firedancer,
}

impl From<TargetKind> for TargetKindGql {
    fn from(k: TargetKind) -> Self {
        match k {
            TargetKind::Agave => Self::Agave,
            TargetKind::Firedancer => Self::Firedancer,
        }
    }
}

impl From<TargetKindGql> for TargetKind {
    fn from(k: TargetKindGql) -> Self {
        match k {
            TargetKindGql::Agave => Self::Agave,
            TargetKindGql::Firedancer => Self::Firedancer,
        }
    }
}

/// GraphQL mirror of [`WorkloadKind`].
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum WorkloadKindGql {
    /// Transaction execution.
    TxExecution,
    /// Vote signing.
    VoteSigning,
    /// Shred propagation.
    ShredPropagation,
    /// Banking stage.
    BankingStage,
    /// Snapshot load.
    SnapshotLoad,
    /// QUIC ingest.
    QuicIngest,
}

impl From<WorkloadKind> for WorkloadKindGql {
    fn from(k: WorkloadKind) -> Self {
        match k {
            WorkloadKind::TxExecution => Self::TxExecution,
            WorkloadKind::VoteSigning => Self::VoteSigning,
            WorkloadKind::ShredPropagation => Self::ShredPropagation,
            WorkloadKind::BankingStage => Self::BankingStage,
            WorkloadKind::SnapshotLoad => Self::SnapshotLoad,
            WorkloadKind::QuicIngest => Self::QuicIngest,
        }
    }
}

impl From<WorkloadKindGql> for WorkloadKind {
    fn from(k: WorkloadKindGql) -> Self {
        match k {
            WorkloadKindGql::TxExecution => Self::TxExecution,
            WorkloadKindGql::VoteSigning => Self::VoteSigning,
            WorkloadKindGql::ShredPropagation => Self::ShredPropagation,
            WorkloadKindGql::BankingStage => Self::BankingStage,
            WorkloadKindGql::SnapshotLoad => Self::SnapshotLoad,
            WorkloadKindGql::QuicIngest => Self::QuicIngest,
        }
    }
}

/// GraphQL mirror of [`Urgency`].
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum UrgencyGql {
    /// Low urgency.
    Low,
    /// Medium urgency.
    Medium,
    /// High urgency.
    High,
}

impl From<Urgency> for UrgencyGql {
    fn from(u: Urgency) -> Self {
        match u {
            Urgency::Low => Self::Low,
            Urgency::Medium => Self::Medium,
            Urgency::High => Self::High,
        }
    }
}

/// A latency distribution.
#[derive(SimpleObject)]
pub struct PercentilesObject {
    /// Sample count.
    pub count: u64,
    /// Minimum (ns).
    pub min: f64,
    /// Median (ns).
    pub p50: f64,
    /// 90th percentile (ns).
    pub p90: f64,
    /// 99th percentile (ns).
    pub p99: f64,
    /// Maximum (ns).
    pub max: f64,
    /// Mean (ns).
    pub mean: f64,
}

impl From<Percentiles> for PercentilesObject {
    fn from(p: Percentiles) -> Self {
        Self {
            count: p.count,
            min: p.min,
            p50: p.p50,
            p90: p.p90,
            p99: p.p99,
            max: p.max,
            mean: p.mean,
        }
    }
}

/// A completed benchmark run.
#[derive(SimpleObject)]
pub struct RunResultObject {
    /// Run identifier.
    pub run_id: u64,
    /// Benchmarked target.
    pub target: TargetKindGql,
    /// Exercised workload.
    pub workload: WorkloadKindGql,
    /// Iterations executed.
    pub iterations: u32,
    /// Latency distribution.
    pub latency: PercentilesObject,
    /// Completion timestamp.
    pub completed_at: DateTime<Utc>,
}

impl From<RunResult> for RunResultObject {
    fn from(r: RunResult) -> Self {
        Self {
            run_id: r.run_id.value(),
            target: r.target.into(),
            workload: r.workload.into(),
            iterations: r.iterations,
            latency: r.latency.into(),
            completed_at: r.completed_at,
        }
    }
}

/// A head-to-head comparison.
#[derive(SimpleObject)]
pub struct ComparisonObject {
    /// Compared workload.
    pub workload: WorkloadKindGql,
    /// Baseline target.
    pub baseline: TargetKindGql,
    /// Candidate target.
    pub candidate: TargetKindGql,
    /// Baseline median (ns).
    pub baseline_p50: f64,
    /// Candidate median (ns).
    pub candidate_p50: f64,
    /// Candidate-over-baseline speedup.
    pub speedup: f64,
    /// Candidate improvement percentage.
    pub improvement_pct: f64,
    /// Faster target.
    pub winner: TargetKindGql,
}

impl From<Comparison> for ComparisonObject {
    fn from(c: Comparison) -> Self {
        Self {
            workload: c.workload.into(),
            baseline: c.baseline.into(),
            candidate: c.candidate.into(),
            baseline_p50: c.baseline_p50,
            candidate_p50: c.candidate_p50,
            speedup: c.speedup,
            improvement_pct: c.improvement_pct(),
            winner: c.winner.into(),
        }
    }
}

/// A prioritised recommendation.
#[derive(SimpleObject)]
pub struct RecommendationObject {
    /// Suggested action.
    pub action: String,
    /// Urgency.
    pub urgency: UrgencyGql,
    /// Rationale.
    pub rationale: String,
}

impl From<Recommendation> for RecommendationObject {
    fn from(r: Recommendation) -> Self {
        Self {
            action: r.action,
            urgency: r.urgency.into(),
            rationale: r.rationale,
        }
    }
}

/// A flattened domain event for subscriptions.
#[derive(SimpleObject)]
pub struct BenchEventObject {
    /// Event discriminant.
    pub event: String,
    /// Target (run events).
    pub target: Option<TargetKindGql>,
    /// Workload.
    pub workload: Option<WorkloadKindGql>,
    /// Median latency, ns (run events).
    pub p50_ns: Option<f64>,
    /// Winner (comparison events).
    pub winner: Option<TargetKindGql>,
    /// Speedup (comparison events).
    pub speedup: Option<f64>,
    /// Event timestamp.
    pub at: DateTime<Utc>,
}

impl From<BenchEvent> for BenchEventObject {
    fn from(e: BenchEvent) -> Self {
        match e {
            BenchEvent::RunCompleted {
                target,
                workload,
                p50_ns,
                at,
            } => Self {
                event: "run_completed".into(),
                target: Some(target.into()),
                workload: Some(workload.into()),
                p50_ns: Some(p50_ns),
                winner: None,
                speedup: None,
                at,
            },
            BenchEvent::ComparisonReady {
                workload,
                winner,
                speedup,
                at,
            } => Self {
                event: "comparison_ready".into(),
                target: None,
                workload: Some(workload.into()),
                p50_ns: None,
                winner: Some(winner.into()),
                speedup: Some(speedup),
                at,
            },
        }
    }
}
