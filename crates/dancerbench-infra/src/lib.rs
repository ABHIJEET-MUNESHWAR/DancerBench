//! In-memory adapters and deterministic simulated targets for DancerBench.

#![forbid(unsafe_code)]

pub mod clock;
pub mod events;
pub mod generator;
pub mod store;
pub mod targets;

pub use clock::SystemClock;
pub use events::BroadcastEventSink;
pub use generator::default_targets;
pub use store::MemoryRunStore;
pub use targets::SimTarget;
