//! Integration tests verifying visibility parity across remaining overlay primitives.

mod rfc_common;

#[cfg(all(
    feature = "legend",
    feature = "price-line",
    feature = "marks",
    feature = "shapes",
    feature = "trading",
    feature = "crosshair-action"
))]
mod visibility_parity_tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::test::{TestEventExt as _, TestWindowExt as _};
    use gpui_kit::{AppContext as _, TestAppContext, point, px, size};
    use gpui_klinechart::core::ChartModel;
    use gpui_klinechart::{ChartStyle, KLineChart, PaneId, Primitive};
    use gpui_klinechart_overlays::{
        BarMark, CrosshairActionPrimitive, LegendPrimitive, MarkPosition, MarkShape,
        MarksPrimitive, OrderLine, PriceLinePrimitive, PriceLineSpec, ShapeEntity, ShapeKind,
        ShapesPrimitive, TimescaleMark, TradeSide, TradingPrimitive,
    };

    use super::rfc_common::{Host, sample_bars};

    #[gpui_kit::test]
    fn remaining_overlays_support_is_visible_and_set_visible_parity(cx: &mut TestAppContext) {
        let bars = sample_bars();
        let mut model = ChartModel::default();
        model.store_mut().try_replace_all(&bars).unwrap();
        let style = ChartStyle::dark();

        let legend = Rc::new(RefCell::new(
            LegendPrimitive::try_new(PaneId::Main).unwrap(),
        ));

        let pl = Rc::new(RefCell::new(
            PriceLinePrimitive::try_new(PaneId::Main).unwrap(),
        ));
        pl.borrow_mut()
            .try_add(
                PriceLineSpec::new(110.0)
                    .with_label("Level")
                    .with_include_in_autoscale(true),
            )
            .unwrap();

        let marks = Rc::new(RefCell::new(MarksPrimitive::try_new(PaneId::Main).unwrap()));
        marks
            .borrow_mut()
            .try_set_bar_marks(vec![BarMark {
                id: "b1".to_owned(),
                timestamp: bars[10].timestamp,
                position: MarkPosition::AboveBar,
                shape: MarkShape::Circle,
                color: None,
                size: 8.0,
                text: Some("A".to_owned()),
                tooltip: None,
            }])
            .unwrap();
        marks
            .borrow_mut()
            .try_set_timescale_marks(vec![TimescaleMark {
                id: "t1".to_owned(),
                timestamp: bars[12].timestamp,
                label: "E".to_owned(),
                color: None,
                tooltip: None,
                priority: 1,
            }])
            .unwrap();

        let shapes = Rc::new(RefCell::new(
            ShapesPrimitive::try_new(PaneId::Main).unwrap(),
        ));
        shapes.borrow_mut().set_show_axis_labels(true);
        shapes
            .borrow_mut()
            .try_add(
                ShapeEntity::new(ShapeKind::HorizontalLine { price: 112.0 })
                    .with_include_in_autoscale(true),
            )
            .unwrap();

        let trading = Rc::new(RefCell::new(TradingPrimitive::new()));
        trading.borrow_mut().set_include_in_autoscale(true);
        trading
            .borrow_mut()
            .try_upsert_order(
                OrderLine::new("o1", TradeSide::Buy, 108.0)
                    .with_label("LMT")
                    .with_quantity_text("1"),
            )
            .unwrap();

        let xhair_action = Rc::new(RefCell::new(CrosshairActionPrimitive::new()));

        assert!(legend.borrow().is_visible());
        assert!(pl.borrow().is_visible());
        assert!(marks.borrow().is_visible());
        assert!(shapes.borrow().is_visible());
        assert!(trading.borrow().is_visible());
        assert!(xhair_action.borrow().is_visible());

        assert!(pl.borrow().autoscale_info(&model, 0..30).is_some());
        assert_ne!(
            pl.borrow().autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );
        assert_ne!(
            marks
                .borrow()
                .autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );
        assert!(shapes.borrow().autoscale_info(&model, 0..30).is_some());
        assert_ne!(
            shapes
                .borrow()
                .autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );
        assert!(trading.borrow().autoscale_info(&model, 0..30).is_some());
        assert_ne!(
            trading
                .borrow()
                .autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );

        legend.borrow_mut().set_visible(false);
        pl.borrow_mut().set_visible(false);
        marks.borrow_mut().set_visible(false);
        shapes.borrow_mut().set_visible(false);
        trading.borrow_mut().set_visible(false);
        xhair_action.borrow_mut().set_visible(false);

        assert!(!legend.borrow().is_visible());
        assert!(!pl.borrow().is_visible());
        assert!(!marks.borrow().is_visible());
        assert!(!shapes.borrow().is_visible());
        assert!(!trading.borrow().is_visible());
        assert!(!xhair_action.borrow().is_visible());

        assert_eq!(pl.borrow().autoscale_info(&model, 0..30), None);
        assert_eq!(
            pl.borrow().autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );
        assert_eq!(
            marks
                .borrow()
                .autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );
        assert_eq!(shapes.borrow().autoscale_info(&model, 0..30), None);
        assert_eq!(
            shapes
                .borrow()
                .autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );
        assert_eq!(trading.borrow().autoscale_info(&model, 0..30), None);
        assert_eq!(
            trading
                .borrow()
                .autoscale_margins(&model, 0..30, &style, false),
            (0.0, 0.0)
        );

        let saw_hit = Rc::new(RefCell::new(false));
        let saw_hit_cb = saw_hit.clone();
        let chart = cx.update(|cx| {
            let chart = cx.new(|_| KLineChart::new());
            chart.update(cx, |chart, cx| {
                chart.try_set_bars(&bars, 0.08, cx).unwrap();
                for p in [
                    Box::new(legend.clone()) as Box<dyn Primitive>,
                    Box::new(pl.clone()),
                    Box::new(marks.clone()),
                    Box::new(shapes.clone()),
                    Box::new(trading.clone()),
                    Box::new(xhair_action.clone()),
                ] {
                    chart.try_add_primitive(p, cx).unwrap();
                }
                chart.set_on_pointer_event(Some(Rc::new(move |ev| {
                    if ev.hit.is_some() {
                        *saw_hit_cb.borrow_mut() = true;
                    }
                    gpui_klinechart::PointerAction::Propagate
                })));
            });
            chart
        });

        let w_chart = chart.clone();
        let window = cx.open_window(size(px(900.0), px(540.0)), move |_, _| Host {
            chart: w_chart,
        });
        let win: gpui_kit::AnyWindowHandle = window.into();

        win.update(cx, |_, window, cx| {
            window.render_frame(cx);
            for y in (40..500).step_by(20) {
                window.pointer_move(point(px(300.0), px(y as f32)), None, cx);
                window.pointer_move(point(px(860.0), px(y as f32)), None, cx);
            }
            window.render_frame(cx);
        })
        .unwrap();
        assert!(!*saw_hit.borrow(), "hidden primitives must emit zero hits");

        legend.borrow_mut().set_visible(true);
        pl.borrow_mut().set_visible(true);
        marks.borrow_mut().set_visible(true);
        shapes.borrow_mut().set_visible(true);
        trading.borrow_mut().set_visible(true);
        xhair_action.borrow_mut().set_visible(true);

        assert!(pl.borrow().autoscale_info(&model, 0..30).is_some());
        assert!(shapes.borrow().autoscale_info(&model, 0..30).is_some());
        assert!(trading.borrow().autoscale_info(&model, 0..30).is_some());

        win.update(cx, |_, window, cx| {
            window.render_frame(cx);
            let y_order = chart.read(cx).value_to_y(&PaneId::Main, 108.0).unwrap() as f32;
            window.pointer_move(point(px(300.0), px(y_order)), None, cx);
        })
        .unwrap();
        assert!(*saw_hit.borrow(), "visible primitives must be hit-testable");
    }
}
