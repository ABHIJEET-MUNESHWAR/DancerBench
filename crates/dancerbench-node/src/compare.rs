//! One-shot comparison: run every workload against every target and report.

use anyhow::Result;
use dancerbench_ai::HeuristicResultAdvisor;
use dancerbench_core::{BenchConfig, ResultAdvisor};
use dancerbench_types::{TargetKind, WorkloadKind};
use std::sync::Arc;

use crate::config::CompareArgs;
use crate::startup::build_engine;

/// Execute the comparison and print a report to stdout.
///
/// # Errors
/// Propagates engine failures.
pub async fn run_compare(args: CompareArgs) -> Result<()> {
    let workloads = WorkloadKind::all();
    let advisor: Arc<dyn ResultAdvisor> = Arc::new(HeuristicResultAdvisor::new());
    let config = BenchConfig {
        default_iterations: args.iterations,
        ..BenchConfig::default()
    };
    let (engine, _bus) = build_engine(workloads.len() * 4, 1024, advisor, config);

    println!(
        "Benchmarking {} workloads x {} targets at {} iterations each...\n",
        workloads.len(),
        TargetKind::all().len(),
        args.iterations
    );
    for workload in workloads {
        engine.run_suite(workload, args.iterations).await?;
    }

    let comparisons = engine
        .compare_all(TargetKind::Agave, TargetKind::Firedancer)
        .await?;

    println!("== Agave vs Firedancer (p50 per-op latency, ns) ==");
    println!(
        "  {:<20} {:>12} {:>12} {:>10}  winner",
        "workload", "agave", "firedancer", "speedup"
    );
    for c in &comparisons {
        println!(
            "  {:<20} {:>12.0} {:>12.0} {:>9.2}x  {}",
            c.workload.as_str(),
            c.baseline_p50,
            c.candidate_p50,
            c.speedup,
            c.winner.label()
        );
    }

    let recs = engine
        .recommend(TargetKind::Agave, TargetKind::Firedancer)
        .await?;
    println!("\n== Recommendations ==");
    for r in &recs {
        println!("  [{:>6}] {}", r.urgency.as_str(), r.action);
        println!("           {}", r.rationale);
    }
    Ok(())
}
