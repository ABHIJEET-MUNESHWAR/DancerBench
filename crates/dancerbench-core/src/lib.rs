//! Domain core for DancerBench.
//!
//! Defines the pluggable [`Target`] abstraction, the generic measurement
//! [`Harness`], outbound ports, and the [`BenchEngine`] that orchestrates runs
//! and comparisons. No web, database, or AI framework is referenced here.

#![forbid(unsafe_code)]

pub mod advice;
pub mod aggregate;
pub mod config;
pub mod engine;
pub mod error;
pub mod event;
pub mod harness;
pub mod ports;
pub mod target;

pub use advice::{Recommendation, Urgency};
pub use aggregate::summarize;
pub use config::BenchConfig;
pub use engine::BenchEngine;
pub use error::{CoreError, PortError};
pub use event::BenchEvent;
pub use harness::Harness;
pub use ports::{Clock, EventSink, EventStream, ResultAdvisor, RunStore};
pub use target::Target;

#[cfg(test)]
pub use ports::{MockClock, MockEventSink, MockResultAdvisor, MockRunStore};
