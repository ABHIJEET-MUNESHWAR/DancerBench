//! The pluggable system-under-test abstraction.
//!
//! A [`Target`] is any validator implementation that can execute a workload and
//! report the per-operation nanosecond costs. The harness is written *generically*
//! over this trait, so adding a new validator requires only a new `impl Target`
//! — no change to the measurement or comparison code.

use crate::error::PortError;
use async_trait::async_trait;
use dancerbench_types::{TargetKind, WorkloadKind};
use std::sync::Arc;

/// A benchmarkable validator implementation.
#[async_trait]
pub trait Target: Send + Sync {
    /// Which validator this target represents.
    fn kind(&self) -> TargetKind;

    /// Execute `iterations` of `workload`, returning per-operation latencies
    /// in nanoseconds.
    async fn execute(&self, workload: WorkloadKind, iterations: u32)
        -> Result<Vec<f64>, PortError>;
}

/// Blanket impl so a trait object can be driven by the generic harness, letting
/// the dynamic (registry) path and the static (monomorphised) path share code.
#[async_trait]
impl Target for Arc<dyn Target> {
    fn kind(&self) -> TargetKind {
        (**self).kind()
    }

    async fn execute(
        &self,
        workload: WorkloadKind,
        iterations: u32,
    ) -> Result<Vec<f64>, PortError> {
        (**self).execute(workload, iterations).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(TargetKind, f64);

    #[async_trait]
    impl Target for Fixed {
        fn kind(&self) -> TargetKind {
            self.0
        }
        async fn execute(
            &self,
            _workload: WorkloadKind,
            iterations: u32,
        ) -> Result<Vec<f64>, PortError> {
            Ok(vec![self.1; iterations as usize])
        }
    }

    #[tokio::test]
    async fn arc_dyn_delegates() {
        let t: Arc<dyn Target> = Arc::new(Fixed(TargetKind::Agave, 5.0));
        assert_eq!(t.kind(), TargetKind::Agave);
        let s = t.execute(WorkloadKind::TxExecution, 3).await.unwrap();
        assert_eq!(s, vec![5.0, 5.0, 5.0]);
    }
}
