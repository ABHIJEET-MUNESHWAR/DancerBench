//! The generic measurement harness.
//!
//! [`Harness<T>`] is monomorphised over the concrete [`Target`] type, giving
//! zero-cost static dispatch for the hot measurement loop while remaining fully
//! reusable: any `T: Target` plugs in unchanged.

use crate::aggregate::summarize;
use crate::error::CoreError;
use crate::target::Target;
use dancerbench_types::{Percentiles, TargetKind, WorkloadKind};

/// A reusable harness that measures one target across workloads.
pub struct Harness<T: Target> {
    target: T,
    parallel_threshold: usize,
}

impl<T: Target> Harness<T> {
    /// Wrap a target in a harness.
    pub fn new(target: T, parallel_threshold: usize) -> Self {
        Self {
            target,
            parallel_threshold,
        }
    }

    /// The kind of target under test.
    pub fn target_kind(&self) -> TargetKind {
        self.target.kind()
    }

    /// Run a workload and summarise the per-operation latencies.
    ///
    /// # Errors
    /// Returns [`CoreError::Port`] if the target fails, or [`CoreError::EmptyRun`]
    /// if it produces no samples.
    pub async fn measure(
        &self,
        workload: WorkloadKind,
        iterations: u32,
    ) -> Result<Percentiles, CoreError> {
        let samples = self.target.execute(workload, iterations).await?;
        summarize(samples, self.parallel_threshold).ok_or(CoreError::EmptyRun)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::PortError;
    use async_trait::async_trait;

    struct Ramp(TargetKind);

    #[async_trait]
    impl Target for Ramp {
        fn kind(&self) -> TargetKind {
            self.0
        }
        async fn execute(&self, _w: WorkloadKind, iterations: u32) -> Result<Vec<f64>, PortError> {
            Ok((1..=iterations).map(f64::from).collect())
        }
    }

    #[tokio::test]
    async fn measures_distribution() {
        let h = Harness::new(Ramp(TargetKind::Firedancer), 50_000);
        assert_eq!(h.target_kind(), TargetKind::Firedancer);
        let p = h.measure(WorkloadKind::TxExecution, 100).await.unwrap();
        assert_eq!(p.count, 100);
        assert_eq!(p.p50, 50.0);
    }

    struct Empty;

    #[async_trait]
    impl Target for Empty {
        fn kind(&self) -> TargetKind {
            TargetKind::Agave
        }
        async fn execute(&self, _w: WorkloadKind, _i: u32) -> Result<Vec<f64>, PortError> {
            Ok(vec![])
        }
    }

    #[tokio::test]
    async fn empty_run_errors() {
        let h = Harness::new(Empty, 10);
        let err = h.measure(WorkloadKind::VoteSigning, 0).await.unwrap_err();
        assert_eq!(err.code(), "empty_run");
    }
}
