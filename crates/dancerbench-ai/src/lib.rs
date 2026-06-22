//! Result advisors for DancerBench.

#![forbid(unsafe_code)]

pub mod heuristic;

pub use heuristic::HeuristicResultAdvisor;

#[cfg(feature = "llm")]
pub mod llm;

#[cfg(feature = "llm")]
pub use llm::{LlmConfig, LlmResultAdvisor};
