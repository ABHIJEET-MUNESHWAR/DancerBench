//! Outbound ports (hexagonal boundaries) the engine depends on.

use crate::advice::Recommendation;
use crate::error::PortError;
use crate::event::BenchEvent;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use dancerbench_types::{Comparison, RunResult, TargetKind, WorkloadKind};
use futures::stream::BoxStream;

/// A source of wall-clock time (injectable for tests).
#[cfg_attr(test, mockall::automock)]
pub trait Clock: Send + Sync {
    /// The current instant.
    fn now(&self) -> DateTime<Utc>;
}

/// Bounded persistence of completed run results.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait RunStore: Send + Sync {
    /// Persist a completed run result.
    async fn save(&self, result: RunResult) -> Result<(), PortError>;

    /// The most recent result for a target/workload pair, if any.
    async fn latest(
        &self,
        target: TargetKind,
        workload: WorkloadKind,
    ) -> Result<Option<RunResult>, PortError>;

    /// The most recent results across all targets/workloads, newest first.
    async fn recent(&self, limit: usize) -> Result<Vec<RunResult>, PortError>;

    /// Total number of stored results.
    async fn count(&self) -> Result<usize, PortError>;
}

/// A sink for domain events.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait EventSink: Send + Sync {
    /// Publish a single event (best-effort).
    async fn publish(&self, event: BenchEvent);
}

/// A subscribable stream of domain events.
pub trait EventStream: Send + Sync {
    /// Subscribe to future events.
    fn subscribe(&self) -> BoxStream<'static, BenchEvent>;
}

/// Turns comparisons into prioritised recommendations (heuristic or LLM-backed).
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait ResultAdvisor: Send + Sync {
    /// Advise on a set of comparisons.
    async fn advise(&self, comparisons: &[Comparison]) -> Result<Vec<Recommendation>, PortError>;
}
