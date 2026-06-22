//! Command-line interface definition.

use clap::{Args, Parser, Subcommand};

/// DancerBench: a generic Agave-vs-Firedancer benchmark harness.
#[derive(Debug, Parser)]
#[command(name = "dancerbench", version, about)]
pub struct Cli {
    /// Emit logs as JSON.
    #[arg(long, global = true)]
    pub log_json: bool,

    /// The subcommand to run.
    #[command(subcommand)]
    pub command: Command,
}

/// Top-level subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run the GraphQL server.
    Serve(ServeArgs),
    /// Run a one-shot comparison across all workloads and print a report.
    Compare(CompareArgs),
}

/// Arguments for the `serve` subcommand.
#[derive(Debug, Args)]
pub struct ServeArgs {
    /// Bind host.
    #[arg(long, env = "DB_HOST", default_value = "0.0.0.0")]
    pub host: String,
    /// Bind port.
    #[arg(long, env = "DB_PORT", default_value_t = 8080)]
    pub port: u16,
    /// Bounded result-history capacity.
    #[arg(long, env = "DB_HISTORY_CAPACITY", default_value_t = 4096)]
    pub history_capacity: usize,
    /// Per-subscriber event buffer.
    #[arg(long, env = "DB_EVENT_CAPACITY", default_value_t = 1024)]
    pub event_capacity: usize,
}

/// Arguments for the `compare` subcommand.
#[derive(Debug, Args)]
pub struct CompareArgs {
    /// Iterations per workload per target.
    #[arg(long, default_value_t = 100_000)]
    pub iterations: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_compare() {
        let cli = Cli::parse_from(["dancerbench", "compare", "--iterations", "5000"]);
        match cli.command {
            Command::Compare(a) => assert_eq!(a.iterations, 5000),
            Command::Serve(_) => panic!("expected compare"),
        }
    }
}
