//! DancerBench binary entry point.

#![forbid(unsafe_code)]

use anyhow::Result;
use clap::Parser;
use dancerbench_node::{config::Cli, run};

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let cli = Cli::parse();
    run(cli).await
}
