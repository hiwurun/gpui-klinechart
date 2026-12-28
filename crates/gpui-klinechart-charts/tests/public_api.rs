//! External public-API integration tests for `gpui-klinechart-charts`.
//!
//! Exercises the crate solely through its public surface across every feature
//! combination (`--no-default-features`, each chart feature standalone,
//! `serde`, and `--all-features`).

use std::error::Error;
use std::fmt::Debug;

use gpui_klinechart::LineStyle;
use gpui_klinechart_charts::ChartsError;

fn assert_error_traits<T: Error + Clone + PartialEq + Debug + Send + Sync + 'static>() {}

fn describe_charts_error(err: &ChartsError) -> &'static str {
    match err {
        ChartsError::InvalidPositiveValue { .. } => "positive",
        ChartsError::InvalidNonNegativeValue { .. } => "non_negative",
        ChartsError::InvalidFiniteValue { .. } => "finite",
        ChartsError::InvalidPaddingFraction { .. } => "padding",
        ChartsError::InvalidValueRange { .. } => "range",
        ChartsError::InvalidCount { .. } => "count",
        ChartsError::Style(_) => "style",
        _ => "other",
    }
}

#[test]
fn charts_error_public_surface_and_style_conversion() {
    assert_error_traits::<ChartsError>();

    let mut bad_line = LineStyle::default();
    bad_line.width = 0.0;
    let style_err: ChartsError = bad_line
        .validate()
        .expect_err("zero line width must fail style validation")
        .into();
    assert!(matches!(style_err, ChartsError::Style(_)));
    assert_eq!(describe_charts_error(&style_err), "style");
    let style_msg = style_err.to_string();
    assert!(!style_msg.is_empty());
    assert!(!style_msg.ends_with('.'));

    let cases = [
        (
            ChartsError::InvalidPositiveValue {
                field: "downsample_min_spacing_px",
                value: -1.0,
            },
            "positive",
        ),
        (
            ChartsError::InvalidNonNegativeValue {
                field: "cell_gap",
                value: -0.5,
            },
            "non_negative",
        ),
        (
            ChartsError::InvalidFiniteValue {
                field: "reference_line_value",
                value: f64::NAN,
            },
            "finite",
        ),
        (
            ChartsError::InvalidPaddingFraction { value: 0.5 },
            "padding",
        ),
        (
            ChartsError::InvalidValueRange {
                min: 10.0,
                max: 5.0,
            },
            "range",
        ),
        (
            ChartsError::InvalidCount {
                field: "sample_count",
                min: 2,
                value: 1,
            },
            "count",
        ),
    ];

    for (err, expected_kind) in cases {
        assert_eq!(describe_charts_error(&err), expected_kind);
        let msg = err.to_string();
        assert!(!msg.is_empty());
        assert!(!msg.ends_with('.'));
        assert!(msg.chars().next().is_some_and(|c| c.is_ascii_lowercase()));
    }
}

#[cfg(feature = "depth")]
mod depth_public_api {
    use gpui_kit::{AppContext as _, TestAppContext, px, size};
    use gpui_klinechart_charts::{
        DepthChart, DepthLevel, DepthStyle, DepthValueMode, compute_depth_curve,
    };

    #[gpui_kit::test]
    fn depth_curve_and_entity_smoke(cx: &mut TestAppContext) {
        let bids = vec![
            DepthLevel::new(99.5, 10.0),
            DepthLevel::new(99.0, 20.0),
            DepthLevel::new(98.5, 30.0),
        ];
        let asks = vec![
            DepthLevel::new(100.5, 12.0),
            DepthLevel::new(101.0, 18.0),
            DepthLevel::new(101.5, 25.0),
        ];
        let curve = compute_depth_curve(&bids, &asks, DepthValueMode::Quantity);
        assert_eq!(curve.mid_price, Some(100.0));
        assert!(curve.max_cumulative > 0.0);

        let style = DepthStyle::dark().with_value_mode(DepthValueMode::Quantity);
        assert!(style.validate().is_ok());

        let window = cx.open_window(size(px(720.0), px(420.0)), |_w, cx| {
            DepthChart::new(bids, asks, style, cx)
        });
        cx.update_window(window.into(), |_, window, cx| {
            let _ = window.draw(cx);
        })
        .expect("draw depth window");
    }

    #[gpui_kit::test]
    fn depth_invalid_style_construction_paints_no_background(cx: &mut TestAppContext) {
        let bids = vec![DepthLevel::new(99.5, 10.0)];
        let asks = vec![DepthLevel::new(100.5, 10.0)];
        let bad_style = DepthStyle::dark().with_line_width(0.0);
        assert!(bad_style.validate().is_err());

        let window = cx.open_window(size(px(320.0), px(200.0)), |_w, cx| {
            DepthChart::new(bids, asks, bad_style, cx)
        });
        cx.update_window(window.into(), |_, window, cx| {
            let _ = window.draw(cx);
            assert!(window.painted_quads().is_empty());
        })
        .expect("draw invalid depth window");
    }
}

#[cfg(feature = "term-structure")]
mod term_structure_public_api {
    use gpui_kit::{AppContext as _, TestAppContext, px, size};
    use gpui_klinechart::{Color, LineStyle};
    use gpui_klinechart_charts::{
        CurveInterpolation, TermBandFill, TermPoint, TermReferenceX, TermSeries,
        TermStructureChart, TermStructureStyle, TermXAxisMode, sample_monotone_cubic,
    };

    #[gpui_kit::test]
    fn term_structure_spline_and_entity_smoke(cx: &mut TestAppContext) {
        let samples = sample_monotone_cubic(&[0.0, 1.0, 2.0, 3.0], &[4.0, 4.5, 4.2, 4.8], 8);
        assert!(samples.len() > 4);

        let series = vec![
            TermSeries::new(
                "today",
                "Today",
                vec![
                    TermPoint::new(1.0, "1Y", 4.4),
                    TermPoint::new(2.0, "2Y", 4.2),
                    TermPoint::new(10.0, "10Y", 4.5),
                ],
                LineStyle::default(),
            ),
            TermSeries::new(
                "prev",
                "1Y Ago",
                vec![
                    TermPoint::new(1.0, "1Y", 4.9),
                    TermPoint::new(2.0, "2Y", 4.7),
                    TermPoint::new(10.0, "10Y", 4.3),
                ],
                LineStyle::default(),
            ),
        ];
        let style = TermStructureStyle::dark()
            .with_x_axis_mode(TermXAxisMode::Proportional)
            .with_interpolation(CurveInterpolation::MonotoneCubic)
            .with_spread_fill(0, 1)
            .with_band_fills(vec![TermBandFill::new(
                0,
                1,
                Color::from_rgb_hex(0x58a6ff).with_alpha(32),
                "52W Range",
            )])
            .with_reference_x(Some(TermReferenceX::new(2.0, "2Y", LineStyle::default())));
        assert!(style.validate().is_ok());

        let window = cx.open_window(size(px(720.0), px(420.0)), |_w, cx| {
            TermStructureChart::new(series, style, cx)
        });
        cx.update_window(window.into(), |_, window, cx| {
            let _ = window.draw(cx);
        })
        .expect("draw term structure window");
    }

    #[gpui_kit::test]
    fn term_structure_invalid_style_construction_paints_no_background(cx: &mut TestAppContext) {
        let series = vec![TermSeries::new(
            "a",
            "A",
            vec![TermPoint::new(1.0, "1Y", 4.0)],
            LineStyle::default(),
        )];
        let bad_style = TermStructureStyle::dark().with_padding(0.8);
        assert!(bad_style.validate().is_err());

        let window = cx.open_window(size(px(320.0), px(200.0)), |_w, cx| {
            TermStructureChart::new(series, bad_style, cx)
        });
        cx.update_window(window.into(), |_, window, cx| {
            let _ = window.draw(cx);
            assert!(window.painted_quads().is_empty());
        })
        .expect("draw invalid term structure window");
    }
}

#[cfg(feature = "payoff")]
mod payoff_public_api {
    use gpui_kit::{AppContext as _, TestAppContext, px, size};
    use gpui_klinechart::{LineStyle, TrendPalette};
    use gpui_klinechart_charts::{
        OptionPayoffChart, OptionPayoffStyle, OptionRight, PayoffCurve, PayoffEvalParams,
        PayoffLeg, PayoffLimit, PayoffPlotMetric, PayoffReferenceLine, PayoffScenarioPoint,
        bear_put_spread, bsm_price_and_greeks, bull_call_spread, compute_payoff_summary,
        covered_call, default_price_range, evaluate_payoff_scenarios, expiration_pnl_at,
        iron_condor, long_butterfly, long_call, long_straddle, long_strangle, paint_option_payoff,
        protective_put, sample_payoff_curve, short_put,
    };

    #[gpui_kit::test]
    fn payoff_math_strategies_and_entity_smoke(cx: &mut TestAppContext) {
        let params = PayoffEvalParams::new(100.0)
            .with_risk_free_rate(0.04)
            .with_dividend_yield(0.01)
            .with_default_iv(0.25)
            .with_iv_shock(0.02)
            .with_default_days_to_expiry(30.0)
            .with_eval_days_elapsed(0.0)
            .with_fee_offset(-2.0)
            .with_sample_count(80);
        assert!(params.validate().is_ok());

        let legs = iron_condor(85.0, 0.55, 92.0, 1.85, 108.0, 1.75, 115.0, 0.50, 100.0);
        let summary = compute_payoff_summary(&legs, &params).expect("iron condor");
        assert_eq!(summary.breakevens.len(), 2);
        assert!(matches!(summary.max_profit, PayoffLimit::Finite(_)));
        assert!(matches!(summary.max_loss, PayoffLimit::Finite(_)));
        let (lo, hi) = default_price_range(&legs, &params, &summary);
        assert!(lo >= 0.0 && hi > lo);
        assert!(expiration_pnl_at(&legs, 100.0, -2.0).is_finite());

        // All thin strategy constructors produce valid summaries.
        for strat in [
            long_call(100.0, 5.0, 100.0),
            short_put(95.0, 3.0, 100.0),
            bull_call_spread(95.0, 7.0, 108.0, 2.0, 100.0),
            bear_put_spread(105.0, 6.0, 92.0, 1.5, 100.0),
            long_straddle(100.0, 4.0, 4.0, 100.0),
            long_strangle(90.0, 2.0, 110.0, 2.5, 100.0),
            long_butterfly(90.0, 3.0, 100.0, 5.0, 110.0, 2.0, 100.0),
            covered_call(100.0, 110.0, 2.0, 100.0),
            protective_put(100.0, 90.0, 2.0, 100.0),
        ] {
            let s = compute_payoff_summary(&strat, &params).expect("valid strategy");
            assert!(s.spot_expiration_pnl.is_finite());
        }
        let (call_p, call_g) =
            bsm_price_and_greeks(OptionRight::Call, 100.0, 100.0, 0.25, 0.04, 0.01, 0.25);
        assert!(call_p > 0.0 && call_g.rho > 0.0);
        let scenarios: Vec<PayoffScenarioPoint> =
            evaluate_payoff_scenarios(&legs, &params, &[-0.05, 0.0, 0.05]).expect("scenarios");
        assert_eq!(scenarios.len(), 3);
        let curve = sample_payoff_curve(&legs, &params, "T+0", 0.0, LineStyle::default())
            .expect("sampled curve");
        assert_eq!(curve.points.len(), 80);

        let custom = vec![PayoffCurve::new(
            "Custom",
            vec![(90.0, -50.0), (100.0, 10.0), (110.0, 70.0)],
            LineStyle::default(),
        )];
        let refs = vec![PayoffReferenceLine::new(
            105.0,
            "Target",
            LineStyle::default(),
        )];
        let style = OptionPayoffStyle::dark()
            .with_plot_metric(PayoffPlotMetric::Delta)
            .with_trend_palette(TrendPalette::red_up_dark())
            .with_padding_fraction(0.1);
        assert!(style.validate().is_ok());

        let window = cx.open_window(size(px(760.0), px(460.0)), |_w, cx| {
            OptionPayoffChart::new(legs, params, style, cx)
        });
        cx.update_window(window.into(), |_, window, cx| {
            let _ = window.draw(cx);
            let _ = (custom, refs, PayoffLeg::call(100.0, 5.0, 1.0, 100.0));
        })
        .expect("draw payoff entity");
    }

    #[gpui_kit::test]
    fn payoff_invalid_style_paints_no_quads(cx: &mut TestAppContext) {
        let legs = long_call(100.0, 5.0, 100.0);
        let params = PayoffEvalParams::new(100.0);
        let bad = OptionPayoffStyle::dark().with_padding_fraction(0.8);
        assert!(bad.validate().is_err());
        let window = cx.open_window(size(px(320.0), px(200.0)), |_w, cx| {
            OptionPayoffChart::new(legs.clone(), params.clone(), bad.clone(), cx)
        });
        cx.update_window(window.into(), |_, window, cx| {
            let _ = window.draw(cx);
            assert!(window.painted_quads().is_empty());
            let bounds = gpui_kit::Bounds::new(
                gpui_kit::point(px(0.0), px(0.0)),
                size(px(240.0), px(160.0)),
            );
            paint_option_payoff(&legs, &params, &[], &[], &bad, bounds, window, cx);
        })
        .expect("draw invalid payoff");
    }
}

#[cfg(all(feature = "payoff", feature = "serde"))]
mod payoff_serde_public_api {
    use gpui_klinechart::LineStyle;
    use gpui_klinechart_charts::{
        OptionPayoffStyle, OptionRight, PayoffCurve, PayoffEvalParams, PayoffLeg,
        PayoffReferenceLine,
    };

    #[test]
    fn payoff_style_params_legs_and_curves_json_round_trip() {
        let style = OptionPayoffStyle::dark().with_padding_fraction(0.12);
        let encoded = serde_json::to_string(&style).expect("serialize style");
        let decoded: OptionPayoffStyle = serde_json::from_str(&encoded).expect("deserialize style");
        assert_eq!(decoded, style);

        let params = PayoffEvalParams::new(100.0)
            .with_default_iv(0.3)
            .with_default_days_to_expiry(45.0);
        let encoded = serde_json::to_string(&params).expect("serialize params");
        let decoded: PayoffEvalParams = serde_json::from_str(&encoded).expect("deserialize params");
        assert_eq!(decoded, params);

        let legs = vec![
            PayoffLeg::call(100.0, 5.0, 1.0, 100.0)
                .with_iv(0.28)
                .with_days_to_expiry(30.0),
            PayoffLeg::underlying(100.0, 1.0, 1.0),
        ];
        let encoded = serde_json::to_string(&legs).expect("serialize legs");
        let decoded: Vec<PayoffLeg> = serde_json::from_str(&encoded).expect("deserialize legs");
        assert_eq!(decoded, legs);

        let curve = PayoffCurve::new(
            "T+0",
            vec![(90.0, -100.0), (110.0, 120.0)],
            LineStyle::default(),
        );
        let ref_line = PayoffReferenceLine::new(105.0, "Target", LineStyle::default());
        let encoded =
            serde_json::to_string(&(curve, ref_line, OptionRight::Call)).expect("serialize");
        let decoded: (PayoffCurve, PayoffReferenceLine, OptionRight) =
            serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.0.label, "T+0");
        assert_eq!(decoded.1.price, 105.0);
        assert_eq!(decoded.2, OptionRight::Call);
    }
}

#[cfg(all(feature = "depth", feature = "term-structure", feature = "payoff"))]
mod companion_charts_ergonomics_and_events {
    use gpui_kit::{AppContext as _, TestAppContext};
    use gpui_klinechart::LineStyle;
    use gpui_klinechart_charts::{
        DepthChart, DepthLevel, DepthStyle, OptionPayoffChart, OptionPayoffStyle, PayoffEvalParams,
        PayoffLeg, TermPoint, TermReferenceY, TermSeries, TermStructureChart, TermStructureStyle,
    };

    #[gpui_kit::test]
    fn try_new_validates_styles_and_event_emitters_work(cx: &mut TestAppContext) {
        let mut bad_depth = DepthStyle::dark().with_font_family("Inter");
        bad_depth.line_width = 0.0;
        cx.update(|cx| {
            cx.new(|cx| {
                assert!(DepthChart::try_new(vec![], vec![], bad_depth.clone(), cx).is_err());
                DepthChart::try_new(
                    vec![DepthLevel::new(99.0, 10.0)],
                    vec![DepthLevel::new(101.0, 10.0)],
                    DepthStyle::dark().with_font_family("Inter"),
                    cx,
                )
                .expect("valid depth")
            });
        });

        let mut bad_term = TermStructureStyle::dark().with_font_family("Inter");
        bad_term.reference_y = vec![TermReferenceY::new(f64::NAN, "HV", LineStyle::default())];
        assert!(bad_term.validate().is_err());
        let good_term = TermStructureStyle::dark()
            .with_font_family("Inter")
            .with_reference_y(vec![TermReferenceY::new(
                0.20,
                "20D HV",
                LineStyle::default(),
            )]);
        assert!(good_term.validate().is_ok());
        cx.update(|cx| {
            cx.new(|cx| {
                assert!(TermStructureChart::try_new(vec![], bad_term.clone(), cx).is_err());
                TermStructureChart::try_new(
                    vec![TermSeries::new(
                        "iv",
                        "IV",
                        vec![TermPoint::new(100.0, "100", 0.22)],
                        LineStyle::default(),
                    )],
                    good_term.clone(),
                    cx,
                )
                .expect("valid term")
            });
        });

        let mut bad_payoff = OptionPayoffStyle::dark().with_font_family("Inter");
        bad_payoff.font_size = 0.0;
        cx.update(|cx| {
            cx.new(|cx| {
                assert!(
                    OptionPayoffChart::try_new(
                        vec![PayoffLeg::call(100.0, 2.0, 1.0, 100.0)],
                        PayoffEvalParams::new(100.0),
                        bad_payoff.clone(),
                        cx
                    )
                    .is_err()
                );
                OptionPayoffChart::try_new(
                    vec![PayoffLeg::call(100.0, 2.0, 1.0, 100.0)],
                    PayoffEvalParams::new(100.0),
                    OptionPayoffStyle::dark().with_font_family("Inter"),
                    cx,
                )
                .expect("valid payoff")
            });
        });
    }
}
