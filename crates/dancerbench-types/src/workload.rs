//! Benchmark workloads (the operations being timed).

use crate::error::DomainError;
use serde::{Deserialize, Serialize};

/// A unit of work whose per-operation cost is measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadKind {
    /// Transaction execution throughput path.
    TxExecution,
    /// Vote-transaction signing and submission latency.
    VoteSigning,
    /// Turbine shred propagation/assembly latency.
    ShredPropagation,
    /// Banking-stage pipeline latency.
    BankingStage,
    /// Snapshot load / accounts-db hydration.
    SnapshotLoad,
    /// QUIC ingest round-trip latency.
    QuicIngest,
}

impl WorkloadKind {
    /// All known workloads.
    #[must_use]
    pub const fn all() -> [WorkloadKind; 6] {
        [
            WorkloadKind::TxExecution,
            WorkloadKind::VoteSigning,
            WorkloadKind::ShredPropagation,
            WorkloadKind::BankingStage,
            WorkloadKind::SnapshotLoad,
            WorkloadKind::QuicIngest,
        ]
    }

    /// The stable wire string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TxExecution => "tx_execution",
            Self::VoteSigning => "vote_signing",
            Self::ShredPropagation => "shred_propagation",
            Self::BankingStage => "banking_stage",
            Self::SnapshotLoad => "snapshot_load",
            Self::QuicIngest => "quic_ingest",
        }
    }
}

impl std::str::FromStr for WorkloadKind {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "tx_execution" => Ok(Self::TxExecution),
            "vote_signing" => Ok(Self::VoteSigning),
            "shred_propagation" => Ok(Self::ShredPropagation),
            "banking_stage" => Ok(Self::BankingStage),
            "snapshot_load" => Ok(Self::SnapshotLoad),
            "quic_ingest" => Ok(Self::QuicIngest),
            other => Err(DomainError::UnknownVariant {
                kind: "workload",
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
    fn round_trips_all() {
        for w in WorkloadKind::all() {
            assert_eq!(WorkloadKind::from_str(w.as_str()).unwrap(), w);
        }
    }

    #[test]
    fn rejects_unknown() {
        assert!(WorkloadKind::from_str("gossip").is_err());
    }
}
