//! Schema assembly and shared context.

use crate::mutation::MutationRoot;
use crate::query::QueryRoot;
use crate::subscription::SubscriptionRoot;
use async_graphql::{ErrorExtensions, Schema};
use dancerbench_core::{BenchEngine, CoreError, EventStream};
use std::sync::Arc;

/// Shared GraphQL context.
#[derive(Clone)]
pub struct ApiContext {
    /// The benchmark engine.
    pub engine: BenchEngine,
    /// The event stream for subscriptions.
    pub events: Arc<dyn EventStream>,
}

/// The assembled schema type.
pub type DancerBenchSchema = Schema<QueryRoot, MutationRoot, SubscriptionRoot>;

/// Build the schema with depth and complexity guards.
#[must_use]
pub fn build_schema(ctx: ApiContext) -> DancerBenchSchema {
    Schema::build(QueryRoot, MutationRoot, SubscriptionRoot)
        .limit_depth(12)
        .limit_complexity(256)
        .data(ctx)
        .finish()
}

/// Convert a [`CoreError`] into a GraphQL error carrying a stable `code`.
pub(crate) fn core_err(e: CoreError) -> async_graphql::Error {
    let code = e.code();
    async_graphql::Error::new(e.to_string()).extend_with(|_, ext| ext.set("code", code))
}
