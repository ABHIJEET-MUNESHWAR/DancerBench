//! DancerBench composition root library.

#![forbid(unsafe_code)]

pub mod compare;
pub mod config;
pub mod startup;
pub mod telemetry;

use anyhow::Result;
use config::{Cli, Command};

/// Dispatch a parsed CLI to the appropriate command.
///
/// # Errors
/// Propagates failures from the chosen subcommand.
pub async fn run(cli: Cli) -> Result<()> {
    telemetry::init_tracing(cli.log_json);
    match cli.command {
        Command::Serve(args) => startup::run_server(args).await,
        Command::Compare(args) => compare::run_compare(args).await,
    }
}
