//! Serial vs rayon-parallel percentile aggregation.

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use dancerbench_core::summarize;

/// Deterministic pseudo-random latencies (no `rand` dependency).
fn values(n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let mut h = (i as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
            h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h ^= h >> 27;
            900.0 + (h % 1000) as f64
        })
        .collect()
}

fn bench_summarize(c: &mut Criterion) {
    let mut group = c.benchmark_group("summarize");
    for &n in &[10_000usize, 100_000, 1_000_000] {
        let data = values(n);
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(BenchmarkId::new("serial", n), &data, |b, d| {
            b.iter(|| summarize(black_box(d.clone()), usize::MAX));
        });
        group.bench_with_input(BenchmarkId::new("parallel", n), &data, |b, d| {
            b.iter(|| summarize(black_box(d.clone()), 1));
        });
    }
    group.finish();
}

criterion_group!(benches, bench_summarize);
criterion_main!(benches);
