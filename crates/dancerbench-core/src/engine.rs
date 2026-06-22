//! The benchmark engine: registers targets, runs workloads, compares results.

use crate::advice::Recommendation;
use crate::config::BenchConfig;
use crate::error::CoreError;
use crate::event::BenchEvent;
use crate::harness::Harness;
use crate::ports::{Clock, EventSink, ResultAdvisor, RunStore};
use crate::target::Target;
use dancerbench_types::{Comparison, RunId, RunResult, TargetKind, WorkloadKind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Orchestrates benchmark runs over a registry of pluggable targets.
#[derive(Clone)]
pub struct BenchEngine {
    targets: Arc<Vec<Arc<dyn Target>>>,
    store: Arc<dyn RunStore>,
    events: Arc<dyn EventSink>,
    clock: Arc<dyn Clock>,
    advisor: Arc<dyn ResultAdvisor>,
    next_run: Arc<AtomicU64>,
    config: BenchConfig,
}

impl BenchEngine {
    /// Assemble an engine from its ports and a target registry.
    pub fn new(
        targets: Vec<Arc<dyn Target>>,
        store: Arc<dyn RunStore>,
        events: Arc<dyn EventSink>,
        clock: Arc<dyn Clock>,
        advisor: Arc<dyn ResultAdvisor>,
        config: BenchConfig,
    ) -> Self {
        Self {
            targets: Arc::new(targets),
            store,
            events,
            clock,
            advisor,
            next_run: Arc::new(AtomicU64::new(1)),
            config,
        }
    }

    /// The kinds of target currently registered.
    #[must_use]
    pub fn registered_targets(&self) -> Vec<TargetKind> {
        self.targets.iter().map(|t| t.kind()).collect()
    }

    fn find(&self, kind: TargetKind) -> Result<Arc<dyn Target>, CoreError> {
        self.targets
            .iter()
            .find(|t| t.kind() == kind)
            .cloned()
            .ok_or_else(|| CoreError::NotFound(format!("target {}", kind.as_str())))
    }

    fn resolve_iterations(&self, requested: u32) -> Result<u32, CoreError> {
        let n = if requested == 0 {
            self.config.default_iterations
        } else {
            requested
        };
        if n > self.config.max_iterations {
            return Err(CoreError::TooManyIterations {
                requested: n,
                max: self.config.max_iterations,
            });
        }
        Ok(n)
    }

    /// Run a single workload against a single target and store the result.
    ///
    /// # Errors
    /// Returns an error if the target is unknown, the iteration count is too
    /// large, or the target/aggregation fails.
    pub async fn run(
        &self,
        target: TargetKind,
        workload: WorkloadKind,
        iterations: u32,
    ) -> Result<RunResult, CoreError> {
        let iterations = self.resolve_iterations(iterations)?;
        let handle = self.find(target)?;
        let harness = Harness::new(handle, self.config.parallel_threshold);
        let latency = harness.measure(workload, iterations).await?;

        let run_id = RunId::new(self.next_run.fetch_add(1, Ordering::Relaxed));
        let now = self.clock.now();
        let result = RunResult::new(run_id, target, workload, iterations, latency, now);
        self.store.save(result).await?;

        metrics::counter!("dancerbench_runs_total", "target" => target.as_str(), "workload" => workload.as_str())
            .increment(1);
        self.events
            .publish(BenchEvent::RunCompleted {
                target,
                workload,
                p50_ns: latency.p50,
                at: now,
            })
            .await;
        Ok(result)
    }

    /// Run one workload against every registered target.
    ///
    /// # Errors
    /// Propagates the first failure encountered.
    pub async fn run_suite(
        &self,
        workload: WorkloadKind,
        iterations: u32,
    ) -> Result<Vec<RunResult>, CoreError> {
        let mut out = Vec::with_capacity(self.targets.len());
        for kind in self.registered_targets() {
            out.push(self.run(kind, workload, iterations).await?);
        }
        Ok(out)
    }

    /// Compare two targets on a workload using their latest stored results.
    ///
    /// # Errors
    /// Returns [`CoreError::NotFound`] if either target lacks a stored result.
    pub async fn compare(
        &self,
        workload: WorkloadKind,
        baseline: TargetKind,
        candidate: TargetKind,
    ) -> Result<Comparison, CoreError> {
        let b = self
            .store
            .latest(baseline, workload)
            .await?
            .ok_or_else(|| CoreError::NotFound(format!("result for {}", baseline.as_str())))?;
        let c = self
            .store
            .latest(candidate, workload)
            .await?
            .ok_or_else(|| CoreError::NotFound(format!("result for {}", candidate.as_str())))?;
        let cmp = Comparison::evaluate(workload, baseline, candidate, b.p50_ns(), c.p50_ns());
        self.events
            .publish(BenchEvent::ComparisonReady {
                workload,
                winner: cmp.winner,
                speedup: cmp.speedup,
                at: self.clock.now(),
            })
            .await;
        Ok(cmp)
    }

    /// Compare baseline against candidate across every workload that has data
    /// for both targets.
    ///
    /// # Errors
    /// Propagates store failures.
    pub async fn compare_all(
        &self,
        baseline: TargetKind,
        candidate: TargetKind,
    ) -> Result<Vec<Comparison>, CoreError> {
        let mut out = Vec::new();
        for workload in WorkloadKind::all() {
            let b = self.store.latest(baseline, workload).await?;
            let c = self.store.latest(candidate, workload).await?;
            if let (Some(b), Some(c)) = (b, c) {
                out.push(Comparison::evaluate(
                    workload,
                    baseline,
                    candidate,
                    b.p50_ns(),
                    c.p50_ns(),
                ));
            }
        }
        Ok(out)
    }

    /// Produce tuning recommendations from the full cross-workload comparison.
    ///
    /// # Errors
    /// Propagates store or advisor failures.
    pub async fn recommend(
        &self,
        baseline: TargetKind,
        candidate: TargetKind,
    ) -> Result<Vec<Recommendation>, CoreError> {
        let comparisons = self.compare_all(baseline, candidate).await?;
        let recs = self.advisor.advise(&comparisons).await?;
        Ok(recs)
    }

    /// The latest stored result for a target/workload pair.
    ///
    /// # Errors
    /// Propagates store failures.
    pub async fn latest(
        &self,
        target: TargetKind,
        workload: WorkloadKind,
    ) -> Result<Option<RunResult>, CoreError> {
        Ok(self.store.latest(target, workload).await?)
    }

    /// The most recent results, newest first.
    ///
    /// # Errors
    /// Propagates store failures.
    pub async fn recent(&self, limit: usize) -> Result<Vec<RunResult>, CoreError> {
        Ok(self.store.recent(limit).await?)
    }

    /// Total number of stored results.
    ///
    /// # Errors
    /// Propagates store failures.
    pub async fn result_count(&self) -> Result<usize, CoreError> {
        Ok(self.store.count().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::advice::{Recommendation, Urgency};
    use crate::error::PortError;
    use crate::ports::{Clock, EventSink, ResultAdvisor};
    use async_trait::async_trait;
    use chrono::{DateTime, TimeZone, Utc};
    use dancerbench_types::Comparison;
    use parking_lot::Mutex;

    /// A target whose latency is a fixed constant per call.
    struct ConstTarget {
        kind: TargetKind,
        ns: f64,
    }

    #[async_trait]
    impl Target for ConstTarget {
        fn kind(&self) -> TargetKind {
            self.kind
        }
        async fn execute(&self, _w: WorkloadKind, iterations: u32) -> Result<Vec<f64>, PortError> {
            Ok((0..iterations)
                .map(|i| self.ns + f64::from(i % 4))
                .collect())
        }
    }

    #[derive(Default)]
    struct VecStore {
        rows: Mutex<Vec<RunResult>>,
    }

    #[async_trait]
    impl RunStore for VecStore {
        async fn save(&self, result: RunResult) -> Result<(), PortError> {
            self.rows.lock().push(result);
            Ok(())
        }
        async fn latest(
            &self,
            target: TargetKind,
            workload: WorkloadKind,
        ) -> Result<Option<RunResult>, PortError> {
            Ok(self
                .rows
                .lock()
                .iter()
                .rev()
                .find(|r| r.target == target && r.workload == workload)
                .copied())
        }
        async fn recent(&self, limit: usize) -> Result<Vec<RunResult>, PortError> {
            Ok(self.rows.lock().iter().rev().take(limit).copied().collect())
        }
        async fn count(&self) -> Result<usize, PortError> {
            Ok(self.rows.lock().len())
        }
    }

    struct NoopSink;
    #[async_trait]
    impl EventSink for NoopSink {
        async fn publish(&self, _event: BenchEvent) {}
    }

    struct FixedClock;
    impl Clock for FixedClock {
        fn now(&self) -> DateTime<Utc> {
            Utc.timestamp_opt(1_700_000_000, 0).unwrap()
        }
    }

    struct PickWinner;
    #[async_trait]
    impl ResultAdvisor for PickWinner {
        async fn advise(
            &self,
            comparisons: &[Comparison],
        ) -> Result<Vec<Recommendation>, PortError> {
            Ok(comparisons
                .iter()
                .map(|c| {
                    Recommendation::new(
                        format!("prefer {}", c.winner.label()),
                        Urgency::Medium,
                        format!("{:.2}x", c.speedup),
                    )
                })
                .collect())
        }
    }

    fn engine() -> BenchEngine {
        let targets: Vec<Arc<dyn Target>> = vec![
            Arc::new(ConstTarget {
                kind: TargetKind::Agave,
                ns: 200.0,
            }),
            Arc::new(ConstTarget {
                kind: TargetKind::Firedancer,
                ns: 100.0,
            }),
        ];
        BenchEngine::new(
            targets,
            Arc::new(VecStore::default()),
            Arc::new(NoopSink),
            Arc::new(FixedClock),
            Arc::new(PickWinner),
            BenchConfig::default(),
        )
    }

    #[tokio::test]
    async fn registers_both_targets() {
        let e = engine();
        assert_eq!(e.registered_targets().len(), 2);
    }

    #[tokio::test]
    async fn run_unknown_target_is_not_found() {
        let targets: Vec<Arc<dyn Target>> = vec![Arc::new(ConstTarget {
            kind: TargetKind::Agave,
            ns: 1.0,
        })];
        let e = BenchEngine::new(
            targets,
            Arc::new(VecStore::default()),
            Arc::new(NoopSink),
            Arc::new(FixedClock),
            Arc::new(PickWinner),
            BenchConfig::default(),
        );
        let err = e
            .run(TargetKind::Firedancer, WorkloadKind::TxExecution, 10)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "not_found");
    }

    #[tokio::test]
    async fn too_many_iterations_rejected() {
        let e = engine();
        let err = e
            .run(TargetKind::Agave, WorkloadKind::TxExecution, 10_000_000)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "too_many_iterations");
    }

    #[tokio::test]
    async fn zero_iterations_uses_default() {
        let e = engine();
        let r = e
            .run(TargetKind::Agave, WorkloadKind::TxExecution, 0)
            .await
            .unwrap();
        assert_eq!(r.iterations, BenchConfig::default().default_iterations);
    }

    #[tokio::test]
    async fn suite_then_compare_picks_faster() {
        let e = engine();
        e.run_suite(WorkloadKind::TxExecution, 100).await.unwrap();
        let cmp = e
            .compare(
                WorkloadKind::TxExecution,
                TargetKind::Agave,
                TargetKind::Firedancer,
            )
            .await
            .unwrap();
        assert_eq!(cmp.winner, TargetKind::Firedancer);
        assert!(cmp.speedup > 1.5);
    }

    #[tokio::test]
    async fn compare_without_data_is_not_found() {
        let e = engine();
        let err = e
            .compare(
                WorkloadKind::SnapshotLoad,
                TargetKind::Agave,
                TargetKind::Firedancer,
            )
            .await
            .unwrap_err();
        assert_eq!(err.code(), "not_found");
    }

    #[tokio::test]
    async fn recommend_covers_run_workloads() {
        let e = engine();
        e.run_suite(WorkloadKind::TxExecution, 50).await.unwrap();
        e.run_suite(WorkloadKind::VoteSigning, 50).await.unwrap();
        let recs = e
            .recommend(TargetKind::Agave, TargetKind::Firedancer)
            .await
            .unwrap();
        assert_eq!(recs.len(), 2);
        assert!(recs[0].action.contains("Firedancer"));
    }

    #[tokio::test]
    async fn count_and_recent_track_runs() {
        let e = engine();
        e.run_suite(WorkloadKind::TxExecution, 10).await.unwrap();
        assert_eq!(e.result_count().await.unwrap(), 2);
        assert_eq!(e.recent(10).await.unwrap().len(), 2);
        assert!(e
            .latest(TargetKind::Agave, WorkloadKind::TxExecution)
            .await
            .unwrap()
            .is_some());
    }
}
