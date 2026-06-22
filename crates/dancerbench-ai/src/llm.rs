//! An optional LLM-backed advisor that enriches heuristic output.
//!
//! The heuristic recommendations are always computed first and returned as the
//! guaranteed baseline. The LLM is consulted only to append a narrative summary;
//! any failure degrades gracefully back to the heuristic output.

use crate::heuristic::HeuristicResultAdvisor;
use async_trait::async_trait;
use dancerbench_core::{PortError, Recommendation, ResultAdvisor, Urgency};
use dancerbench_types::Comparison;
use std::time::Duration;

/// Configuration for the LLM advisor.
#[derive(Debug, Clone)]
pub struct LlmConfig {
    /// Chat-completions endpoint.
    pub endpoint: String,
    /// API key (bearer token).
    pub api_key: String,
    /// Model identifier.
    pub model: String,
    /// Per-request timeout.
    pub timeout: Duration,
}

impl LlmConfig {
    /// Build a config from an API key, using OpenAI defaults.
    #[must_use]
    pub fn new(api_key: impl Into<String>) -> Self {
        let endpoint = String::from("https://api.openai.com/v1/chat/completions");
        Self {
            endpoint,
            api_key: api_key.into(),
            model: String::from("gpt-4o-mini"),
            timeout: Duration::from_secs(20),
        }
    }
}

/// An advisor that augments the heuristic with an LLM narrative.
pub struct LlmResultAdvisor {
    client: reqwest::Client,
    config: LlmConfig,
    fallback: HeuristicResultAdvisor,
}

impl LlmResultAdvisor {
    /// Construct the advisor.
    ///
    /// # Errors
    /// Returns [`PortError::Internal`] if the HTTP client cannot be built.
    pub fn new(config: LlmConfig) -> Result<Self, PortError> {
        let client = reqwest::Client::builder()
            .timeout(config.timeout)
            .build()
            .map_err(|e| PortError::Internal(e.to_string()))?;
        Ok(Self {
            client,
            config,
            fallback: HeuristicResultAdvisor::new(),
        })
    }

    fn classify(err: &reqwest::Error) -> PortError {
        if err.is_timeout() {
            PortError::Timeout(err.to_string())
        } else {
            PortError::Unavailable(err.to_string())
        }
    }

    async fn narrative(&self, comparisons: &[Comparison]) -> Result<String, PortError> {
        let summary: String = comparisons
            .iter()
            .map(|c| {
                format!(
                    "{}: winner {} ({:.0}% faster)",
                    c.workload.as_str(),
                    c.winner.label(),
                    c.improvement_pct().abs()
                )
            })
            .collect::<Vec<_>>()
            .join("; ");

        let body = serde_json::json!({
            "model": self.config.model,
            "messages": [
                { "role": "system", "content": "You are a Solana validator performance analyst. Summarise the benchmark results in two sentences." },
                { "role": "user", "content": summary }
            ],
            "temperature": 0.2
        });

        let resp = self
            .client
            .post(&self.config.endpoint)
            .bearer_auth(&self.config.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| Self::classify(&e))?;

        let json: serde_json::Value = resp.json().await.map_err(|e| Self::classify(&e))?;
        let text = json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_owned();
        if text.is_empty() {
            return Err(PortError::Unavailable("empty completion".into()));
        }
        Ok(text)
    }
}

#[async_trait]
impl ResultAdvisor for LlmResultAdvisor {
    async fn advise(&self, comparisons: &[Comparison]) -> Result<Vec<Recommendation>, PortError> {
        let mut recs = self.fallback.advise(comparisons).await?;
        if comparisons.is_empty() {
            return Ok(recs);
        }
        match self.narrative(comparisons).await {
            Ok(text) => recs.push(Recommendation::new(
                "Review LLM analysis",
                Urgency::Low,
                text,
            )),
            Err(e) => tracing::warn!(error = %e, "LLM advisor unavailable; using heuristic only"),
        }
        Ok(recs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_defaults() {
        let c = LlmConfig::new("sk-test");
        assert!(c.endpoint.contains("openai"));
        assert_eq!(c.model, "gpt-4o-mini");
    }

    #[test]
    fn builds_client() {
        assert!(LlmResultAdvisor::new(LlmConfig::new("sk-test")).is_ok());
    }
}
