use broken_app::{algo, average_positive, normalize, sum_even};
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::time::Duration;

fn bench_sum_even(c: &mut Criterion) {
    let data: Vec<i64> = (0..50_000).collect();
    c.bench_function("sum_even_broken", |b| b.iter(|| sum_even(&data)));
}

fn bench_normalize(c: &mut Criterion) {
    let data = " Hello\tWorld   Rust  1 Hello\tWorld   Rust  2  Hello\tWorld   Rust   3";
    c.bench_function("normalize_broken", |b| b.iter(|| normalize(data)));
}

fn bench_average_positive(c: &mut Criterion) {
    let data: Vec<i64> = (-50000..50000).collect();
    c.bench_function("average_positive_broken", |b| {
        b.iter(|| average_positive(&data))
    });
}

fn bench_fib(c: &mut Criterion) {
    c.bench_function("slow_fib_broken", |b| b.iter(|| algo::slow_fib(32)));
}
fn bench_fib_35(c: &mut Criterion) {
    let mut group = c.benchmark_group("slow_fib");
    group.measurement_time(Duration::from_secs(10));
    group.bench_function("slow_fib_35_broken", |b| b.iter(|| algo::slow_fib(35)));
}
fn bench_fib_38(c: &mut Criterion) {
    let mut group = c.benchmark_group("slow_fib");
    group.measurement_time(Duration::from_secs(15));
    group.bench_function("slow_fib_38_broken", |b| b.iter(|| algo::slow_fib(38)));
}

fn bench_dedup(c: &mut Criterion) {
    let data: Vec<u64> = (0..5_000).flat_map(|n| [n, n]).collect();
    c.bench_function("slow_dedup_broken", |b| {
        b.iter_batched(
            || data.clone(),
            |v| {
                let _ = algo::slow_dedup(&v);
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_dedup_10k(c: &mut Criterion) {
    let data: Vec<u64> = (0..10_000).flat_map(|n| [n, n]).collect();
    c.bench_function("slow_dedup_10k_broken", |b| {
        b.iter_batched(
            || data.clone(),
            |v| {
                let _ = algo::slow_dedup(&v);
            },
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(
    benches,
    bench_sum_even,
    bench_normalize,
    bench_average_positive,
    bench_fib,
    bench_fib_35,
    bench_fib_38,
    bench_dedup,
    bench_dedup_10k
);
criterion_main!(benches);
