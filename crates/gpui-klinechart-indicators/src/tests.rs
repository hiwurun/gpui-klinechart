use std::time::Instant;

use gpui_klinechart_core::{Bar, BarStore, ValueConstraint, ValueSeries};

use crate::{
    Boll, Ema, Indicator, IndicatorError, IndicatorManager, IndicatorPlotKind, IndicatorUpdate,
    Kdj, Macd, ParabolicSar, Rsi, Sma, Volume, try_sync_plot_to_value_series,
};

fn bar(ts: i64, close: f64) -> Bar {
    Bar::new(
        ts,
        close,
        close + 1.0,
        close - 1.0,
        close,
        100.0 + ts as f64,
    )
    .unwrap()
}

fn store_from_closes(closes: &[f64]) -> BarStore {
    let mut store = BarStore::new();
    for (i, &c) in closes.iter().enumerate() {
        store.try_append(bar(i as i64 * 60, c)).unwrap();
    }
    store
}

fn assert_opt_slices_close(a: &[Option<f64>], b: &[Option<f64>], eps: f64) {
    assert_eq!(a.len(), b.len());
    for (idx, (lhs, rhs)) in a.iter().zip(b.iter()).enumerate() {
        match (lhs, rhs) {
            (None, None) => {}
            (Some(l), Some(r)) => assert!(
                (l - r).abs() <= eps,
                "mismatch at index {idx}: left={l}, right={r}"
            ),
            _ => panic!("mismatch at index {idx}: left={lhs:?}, right={rhs:?}"),
        }
    }
}

#[test]
fn indicators_and_manager_are_send() {
    fn assert_send<T: Send>() {}
    assert_send::<Sma>();
    assert_send::<Ema>();
    assert_send::<Rsi>();
    assert_send::<Boll>();
    assert_send::<Volume>();
    assert_send::<Macd>();
    assert_send::<Kdj>();
    assert_send::<Box<dyn Indicator>>();
    assert_send::<IndicatorManager>();
}

#[test]
fn constructor_validation_rejects_invalid_parameters() {
    assert_eq!(
        Sma::new(0).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert_eq!(
        Ema::new(0).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert_eq!(
        Rsi::new(0).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert_eq!(
        Boll::new(0, 2.0).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert!(matches!(
        Boll::new(5, 0.0),
        Err(IndicatorError::InvalidParameter {
            field: "multiplier",
            ..
        })
    ));
    assert!(matches!(
        Boll::new(5, f64::NAN),
        Err(IndicatorError::InvalidParameter {
            field: "multiplier",
            ..
        })
    ));
    assert_eq!(
        Macd::new(0, 26, 9).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert_eq!(
        Macd::new(12, 0, 9).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert_eq!(
        Macd::new(12, 26, 0).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert!(matches!(
        Macd::new(12, 12, 9),
        Err(IndicatorError::InvalidParameter {
            field: "fast_period",
            ..
        })
    ));
    assert!(matches!(
        Macd::new(20, 12, 9),
        Err(IndicatorError::InvalidParameter {
            field: "fast_period",
            ..
        })
    ));
    assert_eq!(
        Kdj::new(0, 3, 3).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert_eq!(
        Kdj::new(9, 0, 3).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
    assert_eq!(
        Kdj::new(9, 3, 0).unwrap_err(),
        IndicatorError::InvalidPeriod { period: 0 }
    );
}

#[test]
fn all_six_indicators_incremental_tail_and_append_match_full_rebuild() {
    let mut store = store_from_closes(&[10.0, 11.0, 10.5, 12.0, 13.0, 12.5, 14.0, 13.5, 15.0]);
    let mut sma = Sma::new(3).unwrap();
    let mut ema = Ema::new(3).unwrap();
    let mut rsi = Rsi::new(3).unwrap();
    let mut boll = Boll::new(4, 2.0).unwrap();
    let mut vol = Volume::new();

    assert_eq!(sma.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(ema.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(rsi.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(boll.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(vol.sync(&store), IndicatorUpdate::Rebuilt);

    assert_eq!(sma.plots()[0].title(), "SMA(3)");
    assert_eq!(ema.plots()[0].title(), "EMA(3)");
    assert_eq!(rsi.plots()[0].title(), "RSI(3)");
    assert_eq!(boll.plots()[0].title(), "BOLL(4) Basis");
    assert_eq!(boll.plots()[1].title(), "BOLL(4) Upper");
    assert_eq!(boll.plots()[2].title(), "BOLL(4) Lower");
    assert_eq!(vol.plots()[0].title(), "Volume");
    assert_eq!(vol.plots()[0].kind(), IndicatorPlotKind::Histogram);
    assert_eq!(
        vol.plots()[0].value_constraint(),
        ValueConstraint::NonNegative
    );

    // Unchanged when store didn't mutate.
    assert_eq!(sma.sync(&store), IndicatorUpdate::Unchanged);

    // Live updates + appends across 10 steps.
    for step in 0..10 {
        let ts = (9 + step as i64) * 60;
        let close = 15.0 + (step as f64) * 0.7 - ((step % 3) as f64);
        store.try_append(bar(ts, close)).unwrap();
        assert_eq!(sma.sync(&store), IndicatorUpdate::Appended);
        assert_eq!(ema.sync(&store), IndicatorUpdate::Appended);
        assert_eq!(rsi.sync(&store), IndicatorUpdate::Appended);
        assert_eq!(boll.sync(&store), IndicatorUpdate::Appended);
        assert_eq!(vol.sync(&store), IndicatorUpdate::Appended);

        let updated = bar(ts, close + 1.25);
        store.try_upsert_last(updated).unwrap();
        assert_eq!(sma.sync(&store), IndicatorUpdate::UpdatedLast);
        assert_eq!(ema.sync(&store), IndicatorUpdate::UpdatedLast);
        assert_eq!(rsi.sync(&store), IndicatorUpdate::UpdatedLast);
        assert_eq!(boll.sync(&store), IndicatorUpdate::UpdatedLast);
        assert_eq!(vol.sync(&store), IndicatorUpdate::UpdatedLast);
    }

    // Compare against fresh full rebuilds.
    let mut fresh_sma = Sma::new(3).unwrap();
    fresh_sma.sync(&store);
    assert_opt_slices_close(sma.values(), fresh_sma.values(), 1e-10);

    let mut fresh_ema = Ema::new(3).unwrap();
    fresh_ema.sync(&store);
    assert_opt_slices_close(ema.values(), fresh_ema.values(), 1e-10);

    let mut fresh_rsi = Rsi::new(3).unwrap();
    fresh_rsi.sync(&store);
    assert_opt_slices_close(rsi.values(), fresh_rsi.values(), 1e-10);

    let mut fresh_boll = Boll::new(4, 2.0).unwrap();
    fresh_boll.sync(&store);
    for idx in 0..3 {
        assert_opt_slices_close(
            boll.plots()[idx].values(),
            fresh_boll.plots()[idx].values(),
            1e-10,
        );
    }

    let mut fresh_vol = Volume::new();
    fresh_vol.sync(&store);
    assert_opt_slices_close(vol.values(), fresh_vol.values(), 1e-10);
}

#[test]
fn indicator_manager_sync_all_into_reuses_scratch_and_preserves_ids() {
    let mut store = store_from_closes(&[1.0, 2.0, 3.0, 4.0, 5.0]);
    let mut manager = IndicatorManager::new();
    let id1 = manager.add(Box::new(Sma::new(2).unwrap()));
    let id2 = manager.add(Box::new(Ema::new(3).unwrap()));
    assert_eq!(manager.len(), 2);

    let mut scratch = Vec::with_capacity(4);
    manager.sync_all_into(&store, &mut scratch);
    assert_eq!(
        scratch,
        vec![
            (id1, IndicatorUpdate::Rebuilt),
            (id2, IndicatorUpdate::Rebuilt)
        ]
    );
    let ptr = scratch.as_ptr();
    store.try_append(bar(5 * 60, 6.0)).unwrap();
    manager.sync_all_into(&store, &mut scratch);
    assert_eq!(scratch.as_ptr(), ptr);
    assert_eq!(
        scratch,
        vec![
            (id1, IndicatorUpdate::Appended),
            (id2, IndicatorUpdate::Appended)
        ]
    );

    assert!(manager.remove(id1).is_some());
    assert!(manager.get_by_id(id1).is_none());
    assert!(manager.get_by_id(id2).is_some());
    manager.clear();
    assert!(manager.is_empty());
}

#[test]
fn try_sync_plot_to_value_series_self_heals_on_unchanged_and_out_of_order_mismatch() {
    let mut store = store_from_closes(&[10.0, 20.0, 30.0, 40.0]);
    let mut sma = Sma::new(2).unwrap();
    let u0 = sma.sync(&store);
    let mut series = ValueSeries::new();
    assert!(try_sync_plot_to_value_series(&sma.plots()[0], &store, u0, &mut series).unwrap());
    assert_eq!(series.len(), 4);

    // Aligned Unchanged is a no-op.
    let u1 = sma.sync(&store);
    assert_eq!(u1, IndicatorUpdate::Unchanged);
    assert!(!try_sync_plot_to_value_series(&sma.plots()[0], &store, u1, &mut series).unwrap());

    // Tamper with target series -> Unchanged must detect mismatch and self-heal!
    series.try_replace_all(&[(0, Some(999.0))]).unwrap();
    assert!(
        try_sync_plot_to_value_series(
            &sma.plots()[0],
            &store,
            IndicatorUpdate::Unchanged,
            &mut series
        )
        .unwrap()
    );
    assert_eq!(series.len(), 4);
    assert_eq!(series.values()[3], Some(35.0));

    // Tamper target with newer timestamp -> Appended triggers OutOfOrder fallback -> heals!
    series.try_replace_all(&[(999_999, Some(1.0))]).unwrap();
    store.try_append(bar(4 * 60, 50.0)).unwrap();
    let u2 = sma.sync(&store);
    assert_eq!(u2, IndicatorUpdate::Appended);
    assert!(try_sync_plot_to_value_series(&sma.plots()[0], &store, u2, &mut series).unwrap());
    assert_eq!(series.len(), 5);
    assert_eq!(series.values()[4], Some(45.0));
}

#[test]
#[ignore = "performance smoke test; run in release with --ignored --nocapture"]
fn indicator_tail_and_rebuild_hot_path_performance() {
    let bars: Vec<Bar> = (0..10_000)
        .map(|i| {
            let close = 100.0 + (i as f64 * 0.01).sin() * 10.0;
            bar(i as i64 * 60, close)
        })
        .collect();
    let mut store = BarStore::new();
    store.try_replace_all(&bars).unwrap();

    let mut manager = IndicatorManager::new();
    manager.add(Box::new(Sma::new(20).unwrap()));
    manager.add(Box::new(Ema::new(20).unwrap()));
    manager.add(Box::new(Rsi::new(14).unwrap()));
    manager.add(Box::new(Boll::new(20, 2.0).unwrap()));
    manager.add(Box::new(Volume::new()));
    manager.add(Box::new(Macd::new(12, 26, 9).unwrap()));
    manager.add(Box::new(Kdj::new(9, 3, 3).unwrap()));

    let mut scratch = Vec::with_capacity(8);
    let t_rebuild = Instant::now();
    manager.sync_all_into(&store, &mut scratch);
    let rebuild_ms = t_rebuild.elapsed().as_secs_f64() * 1_000.0;

    let t_tail = Instant::now();
    for step in 0..5_000 {
        let last_ts = store.timestamps().last().copied().unwrap();
        let next = bar(last_ts, 105.0 + (step as f64) * 0.001);
        store.try_upsert_last(next).unwrap();
        manager.sync_all_into(&store, &mut scratch);
    }
    let tail_ms = t_tail.elapsed().as_secs_f64() * 1_000.0;
    println!(
        "indicator_tail_and_rebuild_hot_path_performance (8 indicators): 10k rebuild={rebuild_ms:.2}ms, 5k tail updates={tail_ms:.2}ms"
    );
    assert!(
        rebuild_ms < 100.0,
        "10k rebuild too slow: {rebuild_ms:.2}ms"
    );
    assert!(tail_ms < 100.0, "5k tail updates too slow: {tail_ms:.2}ms");
}

#[test]
fn all_six_indicators_upsert_then_append_before_sync_match_full_rebuild() {
    let mut store = store_from_closes(&[10.0, 11.0, 10.5, 12.0, 13.0, 12.5, 14.0, 13.5, 15.0]);
    let mut sma = Sma::new(3).unwrap();
    let mut ema = Ema::new(3).unwrap();
    let mut rsi = Rsi::new(3).unwrap();
    let mut boll = Boll::new(4, 2.0).unwrap();
    let mut vol = Volume::new();

    sma.sync(&store);
    ema.sync(&store);
    rsi.sync(&store);
    boll.sync(&store);
    vol.sync(&store);

    // Mutate the tail AND append a new bar before calling sync() once.
    // len increases by 1 while revision increases by 2 -> must rebuild!
    let last_ts = store.timestamps()[store.len() - 1];
    store.try_upsert_last(bar(last_ts, 22.0)).unwrap();
    store.try_append(bar(last_ts + 60, 18.0)).unwrap();

    assert_eq!(sma.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(ema.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(rsi.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(boll.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(vol.sync(&store), IndicatorUpdate::Rebuilt);

    // Multiple tail updates + append before one sync().
    let next_ts = last_ts + 60;
    store.try_upsert_last(bar(next_ts, 19.5)).unwrap();
    store.try_upsert_last(bar(next_ts, 14.0)).unwrap();
    store.try_append(bar(next_ts + 60, 16.0)).unwrap();

    assert_eq!(sma.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(ema.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(rsi.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(boll.sync(&store), IndicatorUpdate::Rebuilt);
    assert_eq!(vol.sync(&store), IndicatorUpdate::Rebuilt);

    let mut fresh_sma = Sma::new(3).unwrap();
    fresh_sma.sync(&store);
    assert_opt_slices_close(sma.values(), fresh_sma.values(), 1e-10);

    let mut fresh_ema = Ema::new(3).unwrap();
    fresh_ema.sync(&store);
    assert_opt_slices_close(ema.values(), fresh_ema.values(), 1e-10);

    let mut fresh_rsi = Rsi::new(3).unwrap();
    fresh_rsi.sync(&store);
    assert_opt_slices_close(rsi.values(), fresh_rsi.values(), 1e-10);

    let mut fresh_boll = Boll::new(4, 2.0).unwrap();
    fresh_boll.sync(&store);
    for idx in 0..3 {
        assert_opt_slices_close(
            boll.plots()[idx].values(),
            fresh_boll.plots()[idx].values(),
            1e-10,
        );
    }

    let mut fresh_vol = Volume::new();
    fresh_vol.sync(&store);
    assert_opt_slices_close(vol.values(), fresh_vol.values(), 1e-10);
}

#[test]
fn indicator_rebuilds_when_switched_to_distinct_bar_store_with_same_counters() {
    let mut store_a = BarStore::new();
    let bars_a: Vec<Bar> = [10.0, 20.0, 30.0, 40.0]
        .iter()
        .enumerate()
        .map(|(i, &c)| bar(i as i64 * 60, c))
        .collect();
    store_a.try_replace_all(&bars_a).unwrap();

    let mut store_b = BarStore::new();
    let bars_b: Vec<Bar> = [100.0, 200.0, 300.0, 400.0]
        .iter()
        .enumerate()
        .map(|(i, &c)| bar(i as i64 * 60, c))
        .collect();
    store_b.try_replace_all(&bars_b).unwrap();

    assert_ne!(store_a.id(), store_b.id());
    assert_eq!(store_a.generation(), store_b.generation());
    assert_eq!(store_a.revision(), store_b.revision());
    assert_eq!(store_a.len(), store_b.len());

    let mut sma = Sma::new(2).unwrap();
    assert_eq!(sma.sync(&store_a), IndicatorUpdate::Rebuilt);
    assert_eq!(sma.values()[3], Some(35.0));

    // Distinct BarStore with identical (generation, revision, len) must rebuild, not return Unchanged.
    assert_eq!(sma.sync(&store_b), IndicatorUpdate::Rebuilt);
    assert_eq!(sma.values()[3], Some(350.0));
}

#[test]
fn macd_incremental_seed_edge_cases_and_prepend_match_full_rebuild() {
    for (fast, slow, signal) in [(3, 6, 3), (1, 2, 1), (2, 5, 1)] {
        let mut store = BarStore::new();
        let mut inc = Macd::new(fast, slow, signal).unwrap();
        assert_eq!(inc.name(), "MACD");
        assert_eq!(inc.plots()[0].id(), "histogram");
        assert_eq!(inc.plots()[0].kind(), IndicatorPlotKind::Histogram);
        assert_eq!(inc.plots()[0].value_constraint(), ValueConstraint::Any);
        assert_eq!(inc.plots()[1].id(), "macd");
        assert_eq!(inc.plots()[2].id(), "signal");

        let prices = [
            100.0, 102.0, 101.0, 103.5, 102.2, 105.0, 104.1, 106.3, 103.0, 102.5, 104.8, 107.2,
            106.0, 108.5,
        ];
        for (i, &c) in prices.iter().enumerate() {
            let ts = (i as i64 + 10) * 60;
            store.try_append(bar(ts, c)).unwrap();
            let upd = inc.sync(&store);
            if i == 0 {
                assert_eq!(upd, IndicatorUpdate::Rebuilt);
            } else {
                assert_eq!(upd, IndicatorUpdate::Appended);
            }
            // Repeated live tail upserts on every bar (including warm-up and seed bars).
            for delta in [0.9, -1.4, 0.35] {
                store.try_upsert_last(bar(ts, c + delta)).unwrap();
                assert_eq!(inc.sync(&store), IndicatorUpdate::UpdatedLast);
                let mut fresh = Macd::new(fast, slow, signal).unwrap();
                assert_eq!(fresh.sync(&store), IndicatorUpdate::Rebuilt);
                for p in 0..3 {
                    assert_opt_slices_close(
                        inc.plots()[p].values(),
                        fresh.plots()[p].values(),
                        1e-11,
                    );
                }
            }
        }

        // Prepend forces full rebuild matching a fresh instance.
        store
            .try_prepend_bars(&[bar(0, 99.0), bar(60, 99.5), bar(120, 100.2)])
            .unwrap();
        assert_eq!(inc.sync(&store), IndicatorUpdate::Rebuilt);
        let mut fresh = Macd::new(fast, slow, signal).unwrap();
        fresh.sync(&store);
        for p in 0..3 {
            assert_opt_slices_close(inc.plots()[p].values(), fresh.plots()[p].values(), 1e-11);
        }
    }
}

#[test]
fn kdj_flat_window_incremental_upserts_and_prepend_match_full_rebuild() {
    let mut store = BarStore::new();
    let mut inc = Kdj::new(3, 3, 3).unwrap();
    assert_eq!(inc.name(), "KDJ");
    assert_eq!(inc.plots()[0].id(), "k");
    assert_eq!(inc.plots()[1].id(), "d");
    assert_eq!(inc.plots()[2].id(), "j");

    // First 4 bars are completely flat (high == low == close) -> RSV must be 50.0.
    for i in 0..4 {
        store
            .try_append(Bar::new((i + 10) * 60, 100.0, 100.0, 100.0, 100.0, 50.0).unwrap())
            .unwrap();
        let _ = inc.sync(&store);
    }
    assert_eq!(inc.plot("k").unwrap().values()[0], None);
    assert_eq!(inc.plot("k").unwrap().values()[1], None);
    assert_eq!(inc.plot("k").unwrap().values()[2], Some(50.0));
    assert_eq!(inc.plot("d").unwrap().values()[2], Some(50.0));
    assert_eq!(inc.plot("j").unwrap().values()[2], Some(50.0));

    // Varying bars with repeated tail upserts.
    let closes = [101.0, 104.0, 99.5, 103.0, 106.5, 102.0, 100.0];
    for (offset, &c) in closes.iter().enumerate() {
        let ts = (14 + offset as i64) * 60;
        store
            .try_append(Bar::new(ts, c, c + 1.5, c - 1.2, c, 80.0).unwrap())
            .unwrap();
        assert_eq!(inc.sync(&store), IndicatorUpdate::Appended);
        for delta in [1.1, -2.0, 0.4] {
            let next_c = c + delta;
            store
                .try_upsert_last(
                    Bar::new(
                        ts,
                        c,
                        next_c.max(c) + 2.0,
                        next_c.min(c) - 1.5,
                        next_c,
                        95.0,
                    )
                    .unwrap(),
                )
                .unwrap();
            assert_eq!(inc.sync(&store), IndicatorUpdate::UpdatedLast);
            let mut fresh = Kdj::new(3, 3, 3).unwrap();
            fresh.sync(&store);
            for p in 0..3 {
                assert_opt_slices_close(inc.plots()[p].values(), fresh.plots()[p].values(), 1e-11);
            }
        }
    }

    store
        .try_prepend_bars(&[bar(0, 98.0), bar(60, 99.0)])
        .unwrap();
    assert_eq!(inc.sync(&store), IndicatorUpdate::Rebuilt);
    let mut fresh = Kdj::new(3, 3, 3).unwrap();
    fresh.sync(&store);
    for p in 0..3 {
        assert_opt_slices_close(inc.plots()[p].values(), fresh.plots()[p].values(), 1e-11);
    }
}

fn assert_opt_slices_bits_eq(a: &[Option<f64>], b: &[Option<f64>], label: &str) {
    assert_eq!(a.len(), b.len(), "{label}: length mismatch");
    for (idx, (lhs, rhs)) in a.iter().zip(b.iter()).enumerate() {
        match (lhs, rhs) {
            (None, None) => {}
            (Some(l), Some(r)) => assert_eq!(
                l.to_bits(),
                r.to_bits(),
                "{label}: bit mismatch at index {idx}: left={l} ({:#x}), right={r} ({:#x})",
                l.to_bits(),
                r.to_bits(),
            ),
            _ => panic!("{label}: mismatch at index {idx}: left={lhs:?}, right={rhs:?}"),
        }
    }
}

fn assert_indicator_bits_match_fresh(
    store: &BarStore,
    actual: &dyn Indicator,
    fresh: &mut dyn Indicator,
) {
    fresh.sync(store);
    assert_eq!(
        actual.plots().len(),
        fresh.plots().len(),
        "{}: plot count mismatch",
        actual.name()
    );
    for (act, exp) in actual.plots().iter().zip(fresh.plots().iter()) {
        assert_eq!(act.id(), exp.id());
        assert_opt_slices_bits_eq(
            act.values(),
            exp.values(),
            &format!("{}.{}", actual.name(), act.id()),
        );
    }
}

#[test]
fn parabolic_sar_is_send() {
    fn assert_send<T: Send>() {}
    assert_send::<ParabolicSar>();
}

#[test]
fn parabolic_sar_constructor_validation() {
    for (step, max_step, expected_field) in [
        (0.0, 0.2, "step"),
        (-0.02, 0.2, "step"),
        (f64::NAN, 0.2, "step"),
        (f64::INFINITY, 0.2, "step"),
        (0.02, 0.0, "max_step"),
        (0.02, -0.2, "max_step"),
        (0.02, f64::NAN, "max_step"),
        (0.02, f64::INFINITY, "max_step"),
        (0.3, 0.2, "step"),
    ] {
        match ParabolicSar::try_new(step, max_step).unwrap_err() {
            IndicatorError::InvalidParameter { field, .. } => {
                assert_eq!(field, expected_field, "step={step}, max_step={max_step}");
            }
            other => panic!("unexpected error for ({step}, {max_step}): {other:?}"),
        }
    }
    let psar = ParabolicSar::try_new(0.02, 0.2).unwrap();
    assert_eq!((psar.step(), psar.max_step()), (0.02, 0.2));
    // step == max_step is allowed.
    let psar_eq = ParabolicSar::try_new(0.2, 0.2).unwrap();
    assert_eq!((psar_eq.step(), psar_eq.max_step()), (0.2, 0.2));
}

#[test]
fn parabolic_sar_reference_and_af_cap() {
    let bars = [
        Bar::new(0, 10.0, 12.0, 9.0, 10.0, 1.0).unwrap(),
        Bar::new(1, 10.0, 14.0, 10.0, 13.0, 1.0).unwrap(),
        Bar::new(2, 13.0, 16.0, 12.0, 15.0, 1.0).unwrap(),
        Bar::new(3, 15.0, 18.0, 14.0, 17.0, 1.0).unwrap(),
        Bar::new(4, 17.0, 17.5, 8.0, 8.5, 1.0).unwrap(),
        Bar::new(5, 8.5, 9.0, 7.0, 7.5, 1.0).unwrap(),
    ];
    let mut store = BarStore::new();
    store.try_replace_all(&bars).unwrap();
    let mut psar = ParabolicSar::try_new(0.02, 0.2).unwrap();
    psar.sync(&store);
    assert_opt_slices_close(
        psar.values(),
        &[
            None,
            Some(9.0),
            Some(9.0),
            Some(9.28),
            Some(18.0),
            Some(18.0),
        ],
        1e-12,
    );

    // Initial downtrend (close[1] < close[0]) and reversal to uptrend.
    let down_bars = [
        Bar::new(0, 20.0, 22.0, 19.0, 20.0, 1.0).unwrap(),
        Bar::new(1, 20.0, 20.5, 17.0, 18.0, 1.0).unwrap(),
        Bar::new(2, 18.0, 19.0, 15.0, 16.0, 1.0).unwrap(),
        Bar::new(3, 16.0, 25.0, 14.0, 24.0, 1.0).unwrap(), // outside reversal up (new low 14.0 clamped!)
    ];
    store.try_replace_all(&down_bars).unwrap();
    let mut psar_cap_eq = ParabolicSar::try_new(0.1, 0.1).unwrap();
    psar_cap_eq.sync(&store);
    assert_opt_slices_close(
        psar_cap_eq.values(),
        &[None, Some(22.0), Some(22.0), Some(14.0)],
        1e-12,
    );

    // step < max_step: verify AF increments from 0.05 -> 0.10 -> 0.12 (capped, not 0.15) -> 0.12.
    let rally_bars = [
        Bar::new(0, 10.0, 11.0, 9.0, 10.0, 1.0).unwrap(),
        Bar::new(1, 10.0, 15.0, 10.0, 14.0, 1.0).unwrap(),
        Bar::new(2, 14.0, 20.0, 13.0, 19.0, 1.0).unwrap(),
        Bar::new(3, 19.0, 30.0, 18.0, 29.0, 1.0).unwrap(),
        Bar::new(4, 29.0, 40.0, 28.0, 39.0, 1.0).unwrap(),
        Bar::new(5, 39.0, 50.0, 38.0, 49.0, 1.0).unwrap(),
    ];
    store.try_replace_all(&rally_bars).unwrap();
    let mut psar_cap = ParabolicSar::try_new(0.05, 0.12).unwrap();
    psar_cap.sync(&store);
    assert_opt_slices_close(
        psar_cap.values(),
        &[
            None,
            Some(9.0),
            Some(9.0),
            Some(10.0),
            Some(12.4),
            Some(15.712),
        ],
        1e-12,
    );
}

#[test]
fn parabolic_sar_incremental_vs_rebuild_bit_parity() {
    let mut store = BarStore::new();
    let mut psar = ParabolicSar::try_new(0.04, 0.2).unwrap();
    for (i, &c) in [100.0, 104.0, 104.0, 98.0, 105.0, 103.0, 110.0, 108.0]
        .iter()
        .enumerate()
    {
        let ts = i as i64 * 1000;
        store
            .try_append(Bar::new(ts, c, c + 2.0, c - 1.5, c + 0.5, 50.0).unwrap())
            .unwrap();
        let expected = if i == 0 {
            IndicatorUpdate::Rebuilt
        } else {
            IndicatorUpdate::Appended
        };
        assert_eq!(psar.sync(&store), expected, "psar append at i={i}");
        let mut fresh = ParabolicSar::try_new(0.04, 0.2).unwrap();
        assert_indicator_bits_match_fresh(&store, &psar, &mut fresh);

        store
            .try_upsert_last(Bar::new(ts, c, c + 3.0, c - 2.0, c + 1.0, 60.0).unwrap())
            .unwrap();
        assert_eq!(
            psar.sync(&store),
            IndicatorUpdate::UpdatedLast,
            "psar upsert at i={i}"
        );
        let mut fresh = ParabolicSar::try_new(0.04, 0.2).unwrap();
        assert_indicator_bits_match_fresh(&store, &psar, &mut fresh);
    }
}

#[test]
fn period_one_incremental_parity() {
    type Builder = fn() -> Box<dyn Indicator>;
    let specs: [(&str, Builder); 4] = [
        ("sma_1", || Box::new(Sma::new(1).unwrap())),
        ("ema_1", || Box::new(Ema::new(1).unwrap())),
        ("rsi_1", || Box::new(Rsi::new(1).unwrap())),
        ("boll_1", || Box::new(Boll::new(1, 2.0).unwrap())),
    ];
    let mut instances: Vec<Box<dyn Indicator>> = specs.iter().map(|(_, b)| b()).collect();
    let mut store = BarStore::new();

    for (i, &c) in [100.0, 104.0, 104.0, 98.0, 105.0, 103.0].iter().enumerate() {
        let ts = i as i64 * 1000;
        store
            .try_append(Bar::new(ts, c, c + 2.0, c - 1.5, c + 0.5, 50.0).unwrap())
            .unwrap();
        for (ind, (label, build)) in instances.iter_mut().zip(specs.iter()) {
            let expected = if i == 0 {
                IndicatorUpdate::Rebuilt
            } else {
                IndicatorUpdate::Appended
            };
            assert_eq!(ind.sync(&store), expected, "{label} append at i={i}");
            let mut fresh = build();
            assert_indicator_bits_match_fresh(&store, ind.as_ref(), fresh.as_mut());
        }

        for (h, l, close) in [
            (c, c, c),
            (c + 5.0, c - 0.5, c + 4.5),
            (c + 0.5, c - 4.0, c - 3.5),
        ] {
            store
                .try_upsert_last(Bar::new(ts, c, h.max(close), l.min(close), close, 60.0).unwrap())
                .unwrap();
            for (ind, (label, build)) in instances.iter_mut().zip(specs.iter()) {
                assert_eq!(
                    ind.sync(&store),
                    IndicatorUpdate::UpdatedLast,
                    "{label} upsert at i={i}"
                );
                let mut fresh = build();
                assert_indicator_bits_match_fresh(&store, ind.as_ref(), fresh.as_mut());
            }
        }
    }
}
