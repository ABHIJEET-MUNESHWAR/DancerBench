//! HTTP transport, engine assembly, and graceful shutdown.

use anyhow::{Context, Result};
use async_graphql::http::GraphiQLSource;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse, GraphQLSubscription};
use axum::{
    extract::State,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use dancerbench_ai::HeuristicResultAdvisor;
use dancerbench_api::{build_schema, ApiContext, DancerBenchSchema};
use dancerbench_core::{BenchConfig, BenchEngine, EventSink, EventStream, ResultAdvisor};
use dancerbench_infra::{default_targets, BroadcastEventSink, MemoryRunStore, SystemClock};
use metrics_exporter_prometheus::PrometheusHandle;
use std::sync::Arc;

use crate::config::ServeArgs;
use crate::telemetry::init_metrics;

/// Combined application state shared by all routes.
#[derive(Clone)]
struct AppState {
    schema: DancerBenchSchema,
    metrics: PrometheusHandle,
}

/// Select the result advisor: an LLM-backed one when configured, else heuristic.
#[must_use]
pub fn build_advisor() -> Arc<dyn ResultAdvisor> {
    #[cfg(feature = "llm")]
    {
        if let Ok(key) = std::env::var("OPENAI_API_KEY") {
            match dancerbench_ai::LlmResultAdvisor::new(dancerbench_ai::LlmConfig::new(key)) {
                Ok(advisor) => {
                    tracing::info!("using LLM result advisor");
                    return Arc::new(advisor);
                }
                Err(e) => tracing::warn!(error = %e, "falling back to heuristic advisor"),
            }
        }
    }
    Arc::new(HeuristicResultAdvisor::new())
}

/// Assemble the engine and its event bus.
#[must_use]
pub fn build_engine(
    history_capacity: usize,
    event_capacity: usize,
    advisor: Arc<dyn ResultAdvisor>,
    config: BenchConfig,
) -> (BenchEngine, Arc<BroadcastEventSink>) {
    let store = Arc::new(MemoryRunStore::new(history_capacity));
    let bus = Arc::new(BroadcastEventSink::new(event_capacity));
    let engine = BenchEngine::new(
        default_targets(),
        store,
        Arc::clone(&bus) as Arc<dyn EventSink>,
        Arc::new(SystemClock),
        advisor,
        config,
    );
    (engine, bus)
}

/// Build the GraphQL schema from an engine and its bus.
#[must_use]
pub fn build_schema_from_parts(
    engine: BenchEngine,
    bus: Arc<BroadcastEventSink>,
) -> DancerBenchSchema {
    let ctx = ApiContext {
        engine,
        events: bus as Arc<dyn EventStream>,
    };
    build_schema(ctx)
}

/// Build the axum router.
pub fn build_app(schema: DancerBenchSchema, metrics: PrometheusHandle) -> Router {
    let state = AppState { schema, metrics };
    Router::new()
        .route("/graphql", get(graphiql).post(graphql_handler))
        .route_service(
            "/graphql/ws",
            GraphQLSubscription::new(state.schema.clone()),
        )
        .route("/health/live", get(|| async { "ok" }))
        .route("/health/ready", get(|| async { "ready" }))
        .route("/metrics", post(metrics_handler).get(metrics_handler))
        .with_state(state)
}

async fn graphql_handler(State(state): State<AppState>, req: GraphQLRequest) -> GraphQLResponse {
    state.schema.execute(req.into_inner()).await.into()
}

async fn graphiql() -> impl IntoResponse {
    Html(
        GraphiQLSource::build()
            .endpoint("/graphql")
            .subscription_endpoint("/graphql/ws")
            .finish(),
    )
}

async fn metrics_handler(State(state): State<AppState>) -> impl IntoResponse {
    state.metrics.render()
}

/// Run the GraphQL server until a shutdown signal is received.
///
/// # Errors
/// Returns an error if metrics installation or binding fails.
pub async fn run_server(args: ServeArgs) -> Result<()> {
    let metrics = init_metrics().context("install prometheus recorder")?;
    let advisor = build_advisor();
    let (engine, bus) = build_engine(
        args.history_capacity,
        args.event_capacity,
        advisor,
        BenchConfig::default(),
    );
    let schema = build_schema_from_parts(engine, bus);
    let app = build_app(schema, metrics);

    let addr = format!("{}:{}", args.host, args.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("bind {addr}"))?;
    tracing::info!(%addr, "dancerbench listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server error")?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use metrics_exporter_prometheus::PrometheusBuilder;
    use tower::ServiceExt;

    fn test_app() -> Router {
        let advisor: Arc<dyn ResultAdvisor> = Arc::new(HeuristicResultAdvisor::new());
        let (engine, bus) = build_engine(256, 64, advisor, BenchConfig::default());
        let schema = build_schema_from_parts(engine, bus);
        let metrics = PrometheusBuilder::new().build_recorder().handle();
        build_app(schema, metrics)
    }

    #[tokio::test]
    async fn health_is_ok() {
        let res = test_app()
            .oneshot(
                Request::builder()
                    .uri("/health/live")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn metrics_renders() {
        let res = test_app()
            .oneshot(
                Request::builder()
                    .uri("/metrics")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn graphql_run_suite_works() {
        let body = r#"{"query":"mutation { runSuite(workload: TX_EXECUTION, iterations: 100) { target } }"}"#;
        let res = test_app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/graphql")
                    .header("content-type", "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }
}
