//! The side panels next to an IDE file (M3 Task 16), one look per kind:
//! `text`, `list`, `flow` (with parallel steps side by side), `table` and
//! `bars` (scaled to the largest value, in one colour; stacked bars
//! keep one colour per part, with a legend). Reference: `m3-lessons-ide`,
//! `panelHTML`.
//!
//! The layout of a flow, the bar widths and the HTML are plain Rust, tested
//! on the host.

use super::html;
use lambdaria_shared::lesson::{BarView, FlowStepView, PanelKindView, PanelView};

/// One row of a `flow` panel as drawn: a step, steps side by side, or the
/// arrow between two rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowRow<'a> {
    Step(&'a str),
    Parallel(&'a [String]),
    Arrow,
}

/// A flow's rows, with an arrow between each two.
pub fn flow_rows(steps: &[FlowStepView]) -> Vec<FlowRow<'_>> {
    let mut rows = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        if i > 0 {
            rows.push(FlowRow::Arrow);
        }
        // Book ch. 6 (`match` with bindings): `text` and `group` borrow the
        // step's data, so nothing is copied.
        rows.push(match step {
            FlowStepView::One(text) => FlowRow::Step(text),
            FlowStepView::Parallel(group) => FlowRow::Parallel(group),
        });
    }
    rows
}

/// The narrowest bar, in percent, so a small value still shows.
const MIN_BAR: f64 = 4.0;

/// Each simple bar's width in percent of the largest value.
pub fn bar_widths(items: &[BarView]) -> Vec<f64> {
    // Book ch. 13 (iterators): `fold` walks the values once to find the
    // largest; `f64` has no `max` for iterators, since NaN has no order.
    let max = items.iter().map(|b| b.value).fold(0.0, f64::max);
    items
        .iter()
        .map(|b| {
            let share = if max > 0.0 {
                b.value / max * 100.0
            } else {
                0.0
            };
            share.clamp(MIN_BAR, 100.0)
        })
        .collect()
}

/// Each part's share in percent of a stacked bar.
pub fn stack_widths(items: &[BarView]) -> Vec<f64> {
    let total: f64 = items.iter().map(|b| b.value.max(0.0)).sum();
    items
        .iter()
        .map(|b| {
            if total > 0.0 {
                b.value.max(0.0) / total * 100.0
            } else {
                0.0
            }
        })
        .collect()
}

/// The text by a bar: the lesson's own, or the value with its unit.
pub fn bar_text(bar: &BarView, unit: Option<&str>) -> String {
    match (&bar.text, unit) {
        (Some(text), _) => text.clone(),
        (None, Some(unit)) => format!("{} {unit}", bar.value),
        (None, None) => bar.value.to_string(),
    }
}

/// The class of a stacked part's colour. Only the names the lessons use
/// map to a colour (so no lesson text ever becomes a class); any other
/// is the accent of the panels.
pub fn color_class(color: Option<&str>) -> &'static str {
    match color {
        Some("ok") => "bc-ok",
        Some("erro") => "bc-erro",
        Some("num") => "bc-num",
        Some("tipo") => "bc-tipo",
        Some("fn") => "bc-fn",
        _ => "bc-acento",
    }
}

/// The kind's name, as the lesson file writes it; shown small in the
/// panel's corner, as the reference does.
fn kind_name(kind: &PanelKindView) -> &'static str {
    match kind {
        PanelKindView::Text { .. } => "text",
        PanelKindView::List { .. } => "list",
        PanelKindView::Flow { .. } => "flow",
        PanelKindView::Table { .. } => "table",
        PanelKindView::Bars { .. } => "bars",
    }
}

/// `<i class="class" style="width:N%"></i>`: a bar's filled part.
fn fill(out: &mut String, class: &str, width: f64) {
    out.push_str("<i class=\"");
    out.push_str(class);
    out.push_str("\" style=\"width:");
    out.push_str(&width.to_string());
    out.push_str("%\"></i>");
}

/// Writes one panel's HTML.
pub fn panel_html(out: &mut String, panel: &PanelView) {
    out.push_str("<div class=\"pn\"><h5>");
    if let Some(title) = &panel.title {
        html::rich(out, title);
    }
    out.push_str("<span class=\"pk\" aria-hidden=\"true\">");
    out.push_str(kind_name(&panel.content));
    out.push_str("</span>");
    out.push_str("</h5>");
    match &panel.content {
        PanelKindView::Text { lines } => {
            for line in lines {
                html::rich_in(out, "p", "", line);
            }
        }
        PanelKindView::List { items } => {
            out.push_str("<ul>");
            for item in items {
                html::rich_in(out, "li", "", item);
            }
            out.push_str("</ul>");
        }
        PanelKindView::Flow { steps } => {
            // A step, steps side by side, or the arrow between rows (drawn
            // by the CSS): each row is a `<div>` of steps.
            out.push_str("<div class=\"flow\">");
            for row in flow_rows(steps) {
                match row {
                    FlowRow::Step(text) => {
                        html::open(out, "div", "frow");
                        html::rich_in(out, "div", "fstep", text);
                    }
                    FlowRow::Parallel(group) => {
                        html::open(out, "div", "fpar");
                        for text in group {
                            html::rich_in(out, "div", "fstep", text);
                        }
                    }
                    FlowRow::Arrow => html::open(out, "div", "farr"),
                }
                out.push_str("</div>");
            }
            out.push_str("</div>");
        }
        PanelKindView::Table { header, rows } => {
            out.push_str("<table class=\"ptab\"><thead><tr>");
            for cell in header {
                html::rich_in(out, "th", "", cell);
            }
            out.push_str("</tr></thead><tbody>");
            for row in rows {
                out.push_str("<tr>");
                for cell in row {
                    html::rich_in(out, "td", "", cell);
                }
                out.push_str("</tr>");
            }
            out.push_str("</tbody></table>");
        }
        PanelKindView::Bars {
            unit,
            stacked: true,
            items,
        } => {
            // Book ch. 13 (iterators): `zip` pairs each part with its width.
            out.push_str("<div class=\"stack\">");
            for (bar, width) in items.iter().zip(stack_widths(items)) {
                fill(out, color_class(bar.color.as_deref()), width);
            }
            out.push_str("</div><div class=\"legend\">");
            for bar in items {
                out.push_str("<span><i class=\"");
                out.push_str(color_class(bar.color.as_deref()));
                out.push_str("\"></i>");
                html::text(out, &bar.label);
                out.push(' ');
                html::text(out, &bar_text(bar, unit.as_deref()));
                out.push_str("</span>");
            }
            out.push_str("</div>");
        }
        PanelKindView::Bars { unit, items, .. } => {
            out.push_str("<div class=\"bars\">");
            for (bar, width) in items.iter().zip(bar_widths(items)) {
                out.push_str("<div class=\"bar\">");
                html::span(out, "", &bar.label);
                out.push_str("<span class=\"bt\">");
                fill(out, "", width);
                out.push_str("</span>");
                html::span(out, "bv", &bar_text(bar, unit.as_deref()));
                out.push_str("</div>");
            }
            out.push_str("</div>");
        }
    }
    if let Some(caption) = &panel.caption {
        html::rich_in(out, "p", "cap", caption);
    }
    out.push_str("</div>");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(value: f64) -> BarView {
        BarView {
            label: format!("{value}"),
            value,
            color: None,
            text: None,
        }
    }

    #[test]
    fn flow_panel_with_parallel_steps() {
        let steps = vec![
            FlowStepView::One("request fails".into()),
            FlowStepView::Parallel(vec!["wait 1 s".into(), "log the failure".into()]),
            FlowStepView::One("try again".into()),
        ];
        let parallel = ["wait 1 s".to_string(), "log the failure".to_string()];
        assert_eq!(
            flow_rows(&steps),
            [
                FlowRow::Step("request fails"),
                FlowRow::Arrow,
                FlowRow::Parallel(&parallel),
                FlowRow::Arrow,
                FlowRow::Step("try again"),
            ]
        );
        assert_eq!(flow_rows(&[]), []);

        // The lesson JSON writes a parallel step as a list inside the list.
        let json = r#"{"kind":"flow","title":"Retry","caption":null,
            "steps":["fail",["wait","log"],"retry"]}"#;
        let panel: PanelView = serde_json::from_str(json).unwrap();
        let PanelKindView::Flow { steps } = panel.content else {
            panic!("a flow panel");
        };
        assert!(matches!(flow_rows(&steps)[2], FlowRow::Parallel(group) if group.len() == 2));

        // The HTML: a row per step, the parallel steps in one row.
        let mut out = String::new();
        panel_html(
            &mut out,
            &PanelView {
                track: None,
                content: PanelKindView::Flow { steps },
                ..panel
            },
        );
        assert!(out.contains(
            "<div class=\"fpar\"><div class=\"fstep\"><span class=\"\">wait</span></div>\
             <div class=\"fstep\"><span class=\"\">log</span></div></div><div class=\"farr\"></div>"
        ));
    }

    #[test]
    fn bars_panel_scales_values() {
        let widths = bar_widths(&[bar(1.0), bar(2.0), bar(4.0), bar(8.0)]);
        assert_eq!(widths, [12.5, 25.0, 50.0, 100.0]);
        // A tiny or zero value still shows a sliver; no NaN without values.
        assert_eq!(bar_widths(&[bar(0.0), bar(1000.0)]), [MIN_BAR, 100.0]);
        assert_eq!(bar_widths(&[bar(0.0)]), [MIN_BAR]);
        assert_eq!(bar_widths(&[]), Vec::<f64>::new());

        // Stacked parts share the whole bar.
        let shares = stack_widths(&[bar(15.0), bar(45.0)]);
        assert_eq!(shares, [25.0, 75.0]);

        // The text: the lesson's own, else the value and the unit.
        let mut labelled = bar(33.8);
        assert_eq!(bar_text(&labelled, Some("ms")), "33.8 ms");
        assert_eq!(bar_text(&labelled, None), "33.8");
        labelled.text = Some("~34 ms".into());
        assert_eq!(bar_text(&labelled, Some("ms")), "~34 ms");

        // Colours only from the known names.
        assert_eq!(color_class(Some("tipo")), "bc-tipo");
        assert_eq!(color_class(Some("x\" onclick=\"y")), "bc-acento");
        assert_eq!(color_class(None), "bc-acento");
    }
}
