//! A bounded in-memory [`RunStore`].

use async_trait::async_trait;
use dancerbench_core::{PortError, RunStore};
use dancerbench_types::{RunResult, TargetKind, WorkloadKind};
use parking_lot::Mutex;
use std::collections::VecDeque;

/// A fixed-capacity store that evicts the oldest result when full.
pub struct MemoryRunStore {
    rows: Mutex<VecDeque<RunResult>>,
    capacity: usize,
}

impl MemoryRunStore {
    /// Create a store holding at most `capacity` results.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            rows: Mutex::new(VecDeque::with_capacity(capacity.min(1024))),
            capacity: capacity.max(1),
        }
    }
}

#[async_trait]
impl RunStore for MemoryRunStore {
    async fn save(&self, result: RunResult) -> Result<(), PortError> {
        let mut rows = self.rows.lock();
        rows.push_back(result);
        while rows.len() > self.capacity {
            rows.pop_front();
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use dancerbench_types::{Percentiles, RunId};

    fn result(id: u64, target: TargetKind, p50: f64) -> RunResult {
        let pct = Percentiles {
            count: 1,
            min: p50,
            p50,
            p90: p50,
            p99: p50,
            max: p50,
            mean: p50,
        };
        RunResult::new(
            RunId::new(id),
            target,
            WorkloadKind::TxExecution,
            1,
            pct,
            Utc::now(),
        )
    }

    #[tokio::test]
    async fn evicts_oldest_past_capacity() {
        let s = MemoryRunStore::new(2);
        s.save(result(1, TargetKind::Agave, 1.0)).await.unwrap();
        s.save(result(2, TargetKind::Agave, 2.0)).await.unwrap();
        s.save(result(3, TargetKind::Agave, 3.0)).await.unwrap();
        assert_eq!(s.count().await.unwrap(), 2);
        let latest = s
            .latest(TargetKind::Agave, WorkloadKind::TxExecution)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(latest.run_id.value(), 3);
    }

    #[tokio::test]
    async fn latest_is_per_target() {
        let s = MemoryRunStore::new(8);
        s.save(result(1, TargetKind::Agave, 1.0)).await.unwrap();
        s.save(result(2, TargetKind::Firedancer, 2.0))
            .await
            .unwrap();
        let a = s
            .latest(TargetKind::Agave, WorkloadKind::TxExecution)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(a.run_id.value(), 1);
    }
}
