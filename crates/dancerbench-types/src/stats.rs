//! Latency distribution summary.

use serde::{Deserialize, Serialize};

/// A nearest-rank percentile summary over a set of nanosecond measurements.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Percentiles {
    /// Number of samples summarised.
    pub count: u64,
    /// Minimum observed value (ns).
    pub min: f64,
    /// 50th percentile / median (ns).
    pub p50: f64,
    /// 90th percentile (ns).
    pub p90: f64,
    /// 99th percentile (ns).
    pub p99: f64,
    /// Maximum observed value (ns).
    pub max: f64,
    /// Arithmetic mean (ns).
    pub mean: f64,
}

impl Percentiles {
    /// Build a summary from an already-ascending-sorted slice of values.
    ///
    /// Returns `None` when the slice is empty.
    #[must_use]
    pub fn from_sorted(sorted: &[f64]) -> Option<Self> {
        if sorted.is_empty() {
            return None;
        }
        let n = sorted.len();
        let nearest = |q: f64| -> f64 {
            let rank = (q * n as f64).ceil() as usize;
            let idx = rank.saturating_sub(1).min(n - 1);
            sorted[idx]
        };
        let sum: f64 = sorted.iter().sum();
        Some(Self {
            count: n as u64,
            min: sorted[0],
            p50: nearest(0.50),
            p90: nearest(0.90),
            p99: nearest(0.99),
            max: sorted[n - 1],
            mean: sum / n as f64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_is_none() {
        assert!(Percentiles::from_sorted(&[]).is_none());
    }

    #[test]
    fn summarises_a_ramp() {
        let v: Vec<f64> = (1..=100).map(f64::from).collect();
        let p = Percentiles::from_sorted(&v).unwrap();
        assert_eq!(p.count, 100);
        assert_eq!(p.min, 1.0);
        assert_eq!(p.max, 100.0);
        assert_eq!(p.p50, 50.0);
        assert_eq!(p.p90, 90.0);
        assert_eq!(p.p99, 99.0);
        assert!((p.mean - 50.5).abs() < 1e-9);
    }
}
