//! Engine configuration knobs.

/// Tunable parameters for the benchmark engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BenchConfig {
    /// Default number of iterations when a caller does not specify one.
    pub default_iterations: u32,
    /// Hard ceiling on iterations per run (guards against abuse).
    pub max_iterations: u32,
    /// Input length above which percentile sorting is parallelised.
    pub parallel_threshold: usize,
    /// Maximum number of stored run results (bounded history).
    pub history_capacity: usize,
    /// Speedup above which a candidate is reported as a clear winner.
    pub significant_speedup: f64,
}

impl Default for BenchConfig {
    fn default() -> Self {
        Self {
            default_iterations: 10_000,
            max_iterations: 5_000_000,
            parallel_threshold: 50_000,
            history_capacity: 4_096,
            significant_speedup: 1.10,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let c = BenchConfig::default();
        assert!(c.default_iterations <= c.max_iterations);
        assert!(c.significant_speedup > 1.0);
    }
}
