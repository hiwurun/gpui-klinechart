//! `gpui-klinechart-charts` — standalone companion financial charts built
//! alongside `gpui-klinechart`.
//!
//! These widgets are intentionally separate from the interactive `KLineChart`
//! entity so hosts can embed purpose-built financial visualizations directly in
//! dashboards and order-book panels without spinning up a K-line model or
//! overlay runtime.
//!
//! # Features
//!
//! - `depth` (default): order-book depth curve aggregation,
//!   [`paint_depth_chart`], and interactive [`DepthChart`].
//! - `term-structure` (default): yield curve, futures term structure, and IV
//!   smile chart with Fritsch–Carlson [`sample_monotone_cubic`],
//!   [`paint_term_structure`], and interactive [`TermStructureChart`].
//! - `payoff` (default): multi-leg option payoff/P&L chart with custom legs,
//!   strategy constructors, zero-dep BSM, Greeks, expected-move bands,
//!   [`compute_payoff_summary`], [`paint_option_payoff`], and interactive
//!   [`OptionPayoffChart`].
//! - `serde` (disabled by default): enables serialization for style and data
//!   structs (forwarding `gpui-klinechart/serde`).
//!
//! # Example
//!
//! ```
//! # #[cfg(feature = "payoff")]
//! # {
//! use gpui_klinechart_charts::{PayoffEvalParams, PayoffLeg, compute_payoff_summary};
//!
//! let legs = [PayoffLeg::call(100.0, 5.0, 1.0, 100.0)];
//! let summary = compute_payoff_summary(&legs, &PayoffEvalParams::new(100.0))
//!     .expect("valid payoff summary");
//! assert!(summary.spot_expiration_pnl.is_finite());
//! # }
//! ```

#![forbid(unsafe_op_in_unsafe_fn)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod error;
#[cfg(any(feature = "depth", feature = "term-structure", feature = "payoff"))]
mod render_util;

#[cfg(feature = "depth")]
pub mod depth;
#[cfg(feature = "payoff")]
pub mod payoff;
#[cfg(feature = "term-structure")]
pub mod term_structure;

pub use error::ChartsError;

#[cfg(feature = "depth")]
pub use depth::{
    DepthChart, DepthChartEvent, DepthCumulativePoint, DepthCurve, DepthHoverInfo, DepthLevel,
    DepthSide, DepthStyle, DepthValueMode, compute_depth_curve, paint_depth_chart,
};
#[cfg(feature = "payoff")]
pub use payoff::{
    OptionGreeks, OptionPayoffChart, OptionPayoffEvent, OptionPayoffStyle, OptionRight,
    PayoffCurve, PayoffEvalParams, PayoffHoverInfo, PayoffLeg, PayoffLimit, PayoffPlotMetric,
    PayoffReferenceLine, PayoffScenarioPoint, PayoffSummary, bear_put_spread, bsm_price_and_greeks,
    bull_call_spread, compute_payoff_summary, covered_call, default_price_range,
    evaluate_payoff_scenarios, expiration_pnl_at, iron_condor, long_butterfly, long_call,
    long_straddle, long_strangle, paint_option_payoff, paint_option_payoff_with_cache,
    protective_put, sample_payoff_curve, short_put,
};
#[cfg(feature = "term-structure")]
pub use term_structure::{
    CurveInterpolation, TermBandFill, TermHoverInfo, TermPoint, TermReferenceX, TermReferenceY,
    TermSeries, TermStructureChart, TermStructureEvent, TermStructureStyle, TermXAxisMode,
    paint_term_structure, sample_monotone_cubic,
};
