//! GraphQL API surface for DancerBench.

#![forbid(unsafe_code)]

pub mod mutation;
pub mod query;
pub mod schema;
pub mod subscription;
pub mod types;

pub use mutation::MutationRoot;
pub use query::QueryRoot;
pub use schema::{build_schema, ApiContext, DancerBenchSchema};
pub use subscription::SubscriptionRoot;

#[cfg(test)]
mod tests {
    use super::*;
    use dancerbench_ai::HeuristicResultAdvisor;
    use dancerbench_core::{BenchConfig, BenchEngine, EventSink, EventStream};
    use dancerbench_infra::{default_targets, BroadcastEventSink, MemoryRunStore, SystemClock};
    use std::sync::Arc;

    fn test_schema() -> DancerBenchSchema {
        let store = Arc::new(MemoryRunStore::new(256));
        let bus = Arc::new(BroadcastEventSink::new(64));
        let engine = BenchEngine::new(
            default_targets(),
            store,
            Arc::clone(&bus) as Arc<dyn EventSink>,
            Arc::new(SystemClock),
            Arc::new(HeuristicResultAdvisor::new()),
            BenchConfig::default(),
        );
        let ctx = ApiContext {
            engine,
            events: Arc::clone(&bus) as Arc<dyn EventStream>,
        };
        build_schema(ctx)
    }

    #[tokio::test]
    async fn api_version_resolves() {
        let schema = test_schema();
        let res = schema.execute("{ apiVersion }").await;
        assert!(res.errors.is_empty(), "{:?}", res.errors);
    }

    #[tokio::test]
    async fn run_then_compare() {
        let schema = test_schema();
        let run = schema
            .execute(
                "mutation { runSuite(workload: TX_EXECUTION, iterations: 200) { runId target } }",
            )
            .await;
        assert!(run.errors.is_empty(), "{:?}", run.errors);

        let cmp = schema
            .execute(
                "{ compare(workload: TX_EXECUTION, baseline: AGAVE, candidate: FIREDANCER) { winner speedup improvementPct } }",
            )
            .await;
        assert!(cmp.errors.is_empty(), "{:?}", cmp.errors);
        let data = cmp.data.into_json().unwrap();
        assert_eq!(data["compare"]["winner"], "FIREDANCER");
    }

    #[tokio::test]
    async fn compare_without_data_errors() {
        let schema = test_schema();
        let res = schema
            .execute("{ compare(workload: SNAPSHOT_LOAD, baseline: AGAVE, candidate: FIREDANCER) { winner } }")
            .await;
        assert!(!res.errors.is_empty());
    }

    #[tokio::test]
    async fn lists_targets() {
        let schema = test_schema();
        let res = schema.execute("{ targets }").await;
        assert!(res.errors.is_empty(), "{:?}", res.errors);
        let data = res.data.into_json().unwrap();
        assert_eq!(data["targets"].as_array().unwrap().len(), 2);
    }
}
