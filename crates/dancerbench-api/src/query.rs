//! Read-side GraphQL resolvers.

use crate::schema::{core_err, ApiContext};
use crate::types::{
    ComparisonObject, RecommendationObject, RunResultObject, TargetKindGql, WorkloadKindGql,
};
use async_graphql::{Context, Object, Result};

/// The query root.
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// API semantic version.
    async fn api_version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }

    /// The registered targets.
    async fn targets(&self, ctx: &Context<'_>) -> Vec<TargetKindGql> {
        ctx.data_unchecked::<ApiContext>()
            .engine
            .registered_targets()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    /// Total number of stored run results.
    async fn result_count(&self, ctx: &Context<'_>) -> Result<u64> {
        let n = ctx
            .data_unchecked::<ApiContext>()
            .engine
            .result_count()
            .await
            .map_err(core_err)?;
        Ok(n as u64)
    }

    /// The latest result for a target/workload pair.
    async fn latest(
        &self,
        ctx: &Context<'_>,
        target: TargetKindGql,
        workload: WorkloadKindGql,
    ) -> Result<Option<RunResultObject>> {
        let r = ctx
            .data_unchecked::<ApiContext>()
            .engine
            .latest(target.into(), workload.into())
            .await
            .map_err(core_err)?;
        Ok(r.map(Into::into))
    }

    /// The most recent results, newest first.
    async fn recent(
        &self,
        ctx: &Context<'_>,
        #[graphql(default = 20)] limit: u32,
    ) -> Result<Vec<RunResultObject>> {
        let rows = ctx
            .data_unchecked::<ApiContext>()
            .engine
            .recent(limit as usize)
            .await
            .map_err(core_err)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    /// Compare two targets on a workload using their latest results.
    async fn compare(
        &self,
        ctx: &Context<'_>,
        workload: WorkloadKindGql,
        baseline: TargetKindGql,
        candidate: TargetKindGql,
    ) -> Result<ComparisonObject> {
        let cmp = ctx
            .data_unchecked::<ApiContext>()
            .engine
            .compare(workload.into(), baseline.into(), candidate.into())
            .await
            .map_err(core_err)?;
        Ok(cmp.into())
    }

    /// Recommendations across all workloads with data for both targets.
    async fn recommendations(
        &self,
        ctx: &Context<'_>,
        baseline: TargetKindGql,
        candidate: TargetKindGql,
    ) -> Result<Vec<RecommendationObject>> {
        let recs = ctx
            .data_unchecked::<ApiContext>()
            .engine
            .recommend(baseline.into(), candidate.into())
            .await
            .map_err(core_err)?;
        Ok(recs.into_iter().map(Into::into).collect())
    }
}
