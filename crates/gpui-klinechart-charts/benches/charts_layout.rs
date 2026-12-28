//! Criterion benchmarks for kept `gpui-klinechart-charts` pure layout and analytics APIs.
#![allow(missing_docs)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use gpui_klinechart_charts::{
    DepthLevel, DepthValueMode, PayoffEvalParams, compute_depth_curve, compute_payoff_summary,
    iron_condor, sample_monotone_cubic,
};

fn bench_depth(c: &mut Criterion) {
    // 1,000 bid levels + 1,000 ask levels = 2,000 total levels.
    let bids: Vec<DepthLevel> = (0..1_000)
        .map(|i| {
            let price = 100.0 - (i as f64) * 0.01;
            let qty = 5.0 + ((i * 19) % 40) as f64 * 0.75;
            DepthLevel::new(price, qty)
        })
        .collect();
    let asks: Vec<DepthLevel> = (0..1_000)
        .map(|i| {
            let price = 100.02 + (i as f64) * 0.01;
            let qty = 5.0 + ((i * 23) % 40) as f64 * 0.75;
            DepthLevel::new(price, qty)
        })
        .collect();

    let mut group = c.benchmark_group("depth_2k_levels");
    group.bench_function("quantity", |b| {
        b.iter(|| {
            black_box(compute_depth_curve(
                black_box(&bids),
                black_box(&asks),
                DepthValueMode::Quantity,
            ))
        });
    });
    group.bench_function("notional", |b| {
        b.iter(|| {
            black_box(compute_depth_curve(
                black_box(&bids),
                black_box(&asks),
                DepthValueMode::Notional,
            ))
        });
    });
    group.finish();
}

fn bench_term_structure(c: &mut Criterion) {
    let curves: Vec<(Vec<f64>, Vec<f64>)> = (0..5)
        .map(|curve| {
            let xs: Vec<f64> = (0..32).map(|i| 0.25 + i as f64 * 0.75).collect();
            let ys: Vec<f64> = xs
                .iter()
                .map(|x| 3.2 + (x * 0.22 + curve as f64 * 0.3).sin() * 0.9 + curve as f64 * 0.15)
                .collect();
            (xs, ys)
        })
        .collect();

    c.bench_function("term_structure_monotone_cubic_5x32_sub16", |b| {
        b.iter(|| {
            let mut total_pts = 0usize;
            for (xs, ys) in black_box(&curves) {
                total_pts += sample_monotone_cubic(xs, ys, 16).len();
            }
            black_box(total_pts)
        });
    });
}

fn bench_payoff(c: &mut Criterion) {
    let legs = iron_condor(85.0, 0.55, 92.0, 1.85, 108.0, 1.75, 115.0, 0.50, 100.0);
    let params = PayoffEvalParams::new(100.0)
        .with_default_iv(0.28)
        .with_default_days_to_expiry(30.0)
        .with_sample_count(160);

    c.bench_function("payoff_iron_condor_bsm_160", |b| {
        b.iter(|| {
            black_box(
                compute_payoff_summary(black_box(&legs), black_box(&params))
                    .expect("valid payoff summary"),
            )
        });
    });
}

criterion_group!(benches, bench_depth, bench_term_structure, bench_payoff);
criterion_main!(benches);
