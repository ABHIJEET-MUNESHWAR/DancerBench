//! Deterministic simulated targets.
//!
//! These model Agave and Firedancer with fixed per-workload cost profiles plus
//! reproducible jitter (a hash, never `rand`), so benchmarks and tests are
//! deterministic. The profiles are illustrative, not endorsements.

use async_trait::async_trait;
use dancerbench_core::{PortError, Target};
use dancerbench_types::{TargetKind, WorkloadKind};

/// Mix a counter into a uniform value in `[0, 1)` (MurmurHash3 finalizer).
fn unit(seed: u64) -> f64 {
    let mut h = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// `(base_ns, jitter_span_ns)` cost profile for a target/workload pair.
fn profile(target: TargetKind, workload: WorkloadKind) -> (f64, f64) {
    use TargetKind::{Agave, Firedancer};
    use WorkloadKind::{
        BankingStage, QuicIngest, ShredPropagation, SnapshotLoad, TxExecution, VoteSigning,
    };
    match (target, workload) {
        // Firedancer's C/tile pipeline excels at raw execution and ingest.
        (Agave, TxExecution) => (1_800.0, 400.0),
        (Firedancer, TxExecution) => (900.0, 250.0),
        (Agave, QuicIngest) => (520.0, 160.0),
        (Firedancer, QuicIngest) => (210.0, 70.0),
        (Agave, BankingStage) => (2_400.0, 600.0),
        (Firedancer, BankingStage) => (1_300.0, 350.0),
        // Vote signing and shred propagation are closer.
        (Agave, VoteSigning) => (640.0, 120.0),
        (Firedancer, VoteSigning) => (560.0, 110.0),
        (Agave, ShredPropagation) => (1_150.0, 300.0),
        (Firedancer, ShredPropagation) => (980.0, 260.0),
        // Agave's mature accounts-db loads snapshots a touch faster.
        (Agave, SnapshotLoad) => (8_200.0, 1_500.0),
        (Firedancer, SnapshotLoad) => (8_900.0, 1_600.0),
    }
}

/// A simulated validator target with a fixed cost profile.
pub struct SimTarget {
    kind: TargetKind,
}

impl SimTarget {
    /// Construct a simulated target for `kind`.
    #[must_use]
    pub const fn new(kind: TargetKind) -> Self {
        Self { kind }
    }

    /// A simulated Agave validator.
    #[must_use]
    pub const fn agave() -> Self {
        Self::new(TargetKind::Agave)
    }

    /// A simulated Firedancer validator.
    #[must_use]
    pub const fn firedancer() -> Self {
        Self::new(TargetKind::Firedancer)
    }
}

#[async_trait]
impl Target for SimTarget {
    fn kind(&self) -> TargetKind {
        self.kind
    }

    async fn execute(
        &self,
        workload: WorkloadKind,
        iterations: u32,
    ) -> Result<Vec<f64>, PortError> {
        let (base, span) = profile(self.kind, workload);
        let seed_base = ((self.kind as u64) << 32) | (workload as u64);
        let samples = (0..iterations)
            .map(|i| base + unit(seed_base ^ u64::from(i)) * span)
            .collect();
        Ok(samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn produces_requested_count() {
        let t = SimTarget::agave();
        let s = t.execute(WorkloadKind::TxExecution, 256).await.unwrap();
        assert_eq!(s.len(), 256);
        assert!(s.iter().all(|v| *v >= 1_800.0 && *v < 2_200.0));
    }

    #[tokio::test]
    async fn firedancer_faster_on_tx_execution() {
        let agave = SimTarget::agave()
            .execute(WorkloadKind::TxExecution, 1000)
            .await
            .unwrap();
        let fd = SimTarget::firedancer()
            .execute(WorkloadKind::TxExecution, 1000)
            .await
            .unwrap();
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        assert!(mean(&fd) < mean(&agave));
    }

    #[tokio::test]
    async fn deterministic() {
        let a = SimTarget::agave()
            .execute(WorkloadKind::QuicIngest, 64)
            .await
            .unwrap();
        let b = SimTarget::agave()
            .execute(WorkloadKind::QuicIngest, 64)
            .await
            .unwrap();
        assert_eq!(a, b);
    }
}
