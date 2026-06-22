//! A broadcast-backed event bus implementing both sink and stream ports.

use async_trait::async_trait;
use dancerbench_core::{BenchEvent, EventSink, EventStream};
use futures::stream::{BoxStream, StreamExt};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;

/// An in-process fan-out bus for [`BenchEvent`]s.
#[derive(Clone)]
pub struct BroadcastEventSink {
    tx: broadcast::Sender<BenchEvent>,
}

impl BroadcastEventSink {
    /// Create a bus buffering up to `capacity` events per subscriber.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let (tx, _rx) = broadcast::channel(capacity.max(1));
        Self { tx }
    }

    /// Number of active subscribers.
    #[must_use]
    pub fn subscriber_count(&self) -> usize {
        self.tx.receiver_count()
    }
}

impl Default for BroadcastEventSink {
    fn default() -> Self {
        Self::new(1024)
    }
}

#[async_trait]
impl EventSink for BroadcastEventSink {
    async fn publish(&self, event: BenchEvent) {
        let _ = self.tx.send(event);
    }
}

impl EventStream for BroadcastEventSink {
    fn subscribe(&self) -> BoxStream<'static, BenchEvent> {
        BroadcastStream::new(self.tx.subscribe())
            .filter_map(|r| async move { r.ok() })
            .boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use dancerbench_types::{TargetKind, WorkloadKind};

    #[tokio::test]
    async fn delivers_to_subscriber() {
        let bus = BroadcastEventSink::new(8);
        let mut sub = bus.subscribe();
        bus.publish(BenchEvent::RunCompleted {
            target: TargetKind::Agave,
            workload: WorkloadKind::TxExecution,
            p50_ns: 1.0,
            at: Utc::now(),
        })
        .await;
        let got = sub.next().await.unwrap();
        assert_eq!(got.kind(), "run_completed");
    }
}
