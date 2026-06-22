//! Percentile aggregation with an optional rayon parallel sort.

use dancerbench_types::Percentiles;
use rayon::prelude::*;

/// Summarise a vector of nanosecond latencies into [`Percentiles`].
///
/// The sort dominates the cost. For inputs at or above `parallel_threshold` the
/// sort is parallelised across the rayon pool; smaller inputs use a serial sort
/// to avoid thread-spawn overhead. `f64::total_cmp` gives a total order
/// (NaN-safe) without an `unwrap`.
#[must_use]
pub fn summarize(mut values: Vec<f64>, parallel_threshold: usize) -> Option<Percentiles> {
    if values.is_empty() {
        return None;
    }
    if values.len() >= parallel_threshold {
        values.par_sort_unstable_by(f64::total_cmp);
    } else {
        values.sort_unstable_by(f64::total_cmp);
    }
    Percentiles::from_sorted(&values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_is_none() {
        assert!(summarize(vec![], 10).is_none());
    }

    #[test]
    fn serial_and_parallel_agree() {
        let v: Vec<f64> = (1..=1000).rev().map(f64::from).collect();
        let serial = summarize(v.clone(), usize::MAX).unwrap();
        let parallel = summarize(v, 1).unwrap();
        assert_eq!(serial, parallel);
        assert_eq!(serial.p50, 500.0);
        assert_eq!(serial.min, 1.0);
        assert_eq!(serial.max, 1000.0);
    }
}
