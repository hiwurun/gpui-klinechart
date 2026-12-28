//! `gpui-klinechart-overlays` — official [`gpui_klinechart::Primitive`]
//! overlays built exclusively on the public chart extension surface.
//!
//! Each overlay group is gated behind a default-enabled Cargo feature:
//! - `legend`: `LegendPrimitive`, `LegendLayout`, `LegendAnchor`, `LegendStyle`, & `LegendHit`
//! - `price-line`: `PriceLinePrimitive` & `PriceLineLabelAlign`
//! - `marks`: `MarksPrimitive`
//! - `shapes`: `ShapesPrimitive`, `ShapesInteractionHelper`, `ShapeInteractionOutcome`, `DrawingTool`, `MagnetMode`, `snap_anchor_to_store`, & `snap_anchor_to_store_weak`
//! - `trading`: `TradingPrimitive`, `TradingInteractionHelper`, `TradingAction`, `TradingStyle`, `TradingCardStyle`, & `TradingCardAlign`
//! - `crosshair-action`: `CrosshairActionPrimitive`, `CrosshairActionStyle`, & `CrosshairActionHit`
//!
//! An optional default-off `serde` feature enables serialization for overlay
//! data and style structs (enabling `gpui-klinechart/serde`).

#![forbid(unsafe_op_in_unsafe_fn)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod color;
mod error;
mod stroke;

#[cfg(feature = "crosshair-action")]
pub mod crosshair_action;
#[cfg(feature = "legend")]
pub mod legend;
#[cfg(feature = "marks")]
pub mod marks;
#[cfg(feature = "price-line")]
pub mod price_line;
#[cfg(feature = "shapes")]
pub mod shapes;
#[cfg(feature = "trading")]
pub mod trading;

pub use color::{contrasting_text_color, contrasting_text_color_over};
pub use error::{OverlayError, PriceLineId, ShapeId};

#[cfg(feature = "crosshair-action")]
pub use crosshair_action::{CrosshairActionHit, CrosshairActionPrimitive, CrosshairActionStyle};
#[cfg(feature = "legend")]
pub use legend::{LegendAnchor, LegendHit, LegendLayout, LegendPrimitive, LegendStyle};
#[cfg(feature = "marks")]
pub use marks::{BarMark, MarkHit, MarkPosition, MarkShape, MarksPrimitive, TimescaleMark};
#[cfg(feature = "price-line")]
pub use price_line::{PriceLineHit, PriceLineLabelAlign, PriceLinePrimitive, PriceLineSpec};
#[cfg(feature = "shapes")]
pub use shapes::{
    AnchoredVwapPoint, DrawingTool, MagnetMode, MarqueeSelection, MeasureOverlay, ShapeAnchor,
    ShapeEntity, ShapeHit, ShapeInteractionOutcome, ShapeKind, ShapeStyle, ShapesInteractionHelper,
    ShapesPrimitive, VwapPriceSource, compute_anchored_vwap, snap_anchor_to_store,
    snap_anchor_to_store_weak,
};
#[cfg(feature = "trading")]
pub use trading::{
    ExecutionMark, OrderLine, PositionLine, TradeSide, TradingAction, TradingCardAlign,
    TradingCardStyle, TradingHit, TradingInteractionHelper, TradingPrimitive, TradingStyle,
};
