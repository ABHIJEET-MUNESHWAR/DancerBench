//! Write-side GraphQL resolvers.

use crate::schema::{core_err, ApiContext};
use crate::types::{RunResultObject, TargetKindGql, WorkloadKindGql};
use async_graphql::{Context, Object, Result};

/// The mutation root.
pub struct MutationRoot;

#[Object]
impl MutationRoot {
    /// Run one workload against one target.
    async fn run(
        &self,
        ctx: &Context<'_>,
        target: TargetKindGql,
        workload: WorkloadKindGql,
        #[graphql(default = 0)] iterations: u32,
    ) -> Result<RunResultObject> {
        let r = ctx
            .data_unchecked::<ApiContext>()
            .engine
            .run(target.into(), workload.into(), iterations)
            .await
            .map_err(core_err)?;
        Ok(r.into())
    }

    /// Run one workload against every registered target.
    async fn run_suite(
        &self,
        ctx: &Context<'_>,
        workload: WorkloadKindGql,
        #[graphql(default = 0)] iterations: u32,
    ) -> Result<Vec<RunResultObject>> {
        let rows = ctx
            .data_unchecked::<ApiContext>()
            .engine
            .run_suite(workload.into(), iterations)
            .await
            .map_err(core_err)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }
}
