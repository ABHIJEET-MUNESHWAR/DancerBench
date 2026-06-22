//! Subscription resolvers.

use crate::schema::ApiContext;
use crate::types::BenchEventObject;
use async_graphql::{Context, Subscription};
use futures::{Stream, StreamExt};

/// The subscription root.
pub struct SubscriptionRoot;

#[Subscription]
impl SubscriptionRoot {
    /// Stream benchmark and comparison events as they occur.
    async fn bench_events(&self, ctx: &Context<'_>) -> impl Stream<Item = BenchEventObject> {
        ctx.data_unchecked::<ApiContext>()
            .events
            .subscribe()
            .map(BenchEventObject::from)
    }
}
