//! The whole map (M4.6 Task 9): the place you are in, all of it, over a veil,
//! with a legend of the marks on it. The minimap's "expand" opens it. It only
//! shows: a tap on it does not walk. Where each thing stands is in
//! styles/minimap.css.

// Book ch. 7 (modules): one drawing, two views. How a place looks lives in
// `render::topdown::minimap`; the minimap and this dialog are two screens
// that `use` it through its `pub` items, so a new roof or mark shows up in
// both. This module holds only what is about the dialog.
use std::fmt::Write;

use leptos::html::{Canvas, Div};
use leptos::prelude::*;

use crate::app::SceneSlot;
use crate::i18n::{Lang, t, t_text};
use crate::render::color::Rgba;
use crate::render::paint::Paint;
use crate::render::palette::Palette;
use crate::render::topdown::minimap::Mark;
use crate::ui::focus::{hold_focus, wrap_focus};
use crate::ui::icon::Icon;
use crate::ui::parts::{Panel, TitleBar};
use crate::ui::player_card::SizeWatch;
use crate::ui::px_length;

/// What stands beside the map inside the dialog: the panel's padding
/// (`--s4`) and the map's frame (`--bw`), on both sides.
const SIDES: f64 = 36.0;

/// The least height the map gets. On a screen too low even for that, the
/// dialog scrolls, instead of showing a map too small to read.
const MIN_H: f64 = 200.0;

/// The room for the map, in whole pixels: what the `frame` around the dialog
/// leaves inside its `pads` (both sides added up), beside [`SIDES`] and the
/// `rest` of the dialog's height (title, legend, padding).
fn room(frame: (f64, f64), pads: (f64, f64), rest: f64) -> (i32, i32) {
    let w = frame.0 - pads.0 - SIDES;
    let h = (frame.1 - pads.1 - rest).max(MIN_H);
    // Rounded down: a map one pixel too large would bring a scroll bar.
    (w.floor() as i32, h.floor() as i32)
}

/// The dialog's title: the place's own name, or only "Map" while the page
/// does not know it.
fn title(lang: Lang, place: &str) -> String {
    if place.is_empty() {
        t(lang, "place-map-unnamed")
    } else {
        t_text(lang, "place-map-title", &[("place", place)])
    }
}

/// The text of a mark in the legend.
fn mark_key(mark: Mark) -> &'static str {
    // Book ch. 6 (match): with no `_`, a new mark does not compile until it
    // has a name here.
    match mark {
        Mark::You => "map-you",
        Mark::Others => "map-others",
        Mark::Lesson => "map-lesson",
        Mark::Done => "map-lesson-done",
        Mark::Door => "map-doors",
        Mark::Boss => "map-boss",
        Mark::Fight => "map-fight",
        Mark::Boat => "map-boat",
    }
}

/// The rectangles of a mark, kept to become an SVG.
// Book ch. 10 (traits): with `Paint` written for it, the legend's pictures
// come from the very code that draws the marks on the map.
#[derive(Default)]
struct Strokes(Vec<(i32, i32, i32, i32, Rgba)>);

impl Paint for Strokes {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        self.0.push((x, y, w, h, color));
    }
}

/// The picture of `mark` for the legend, as an SVG of crisp rectangles. It
/// is for the eye: the text beside it says the same.
fn swatch(mark: Mark, night: bool) -> String {
    let mut strokes = Strokes::default();
    mark.draw(&mut strokes, &Palette::plaza(), night);
    let strokes = strokes.0;
    // Book ch. 13 (iterators): `min` and `max` of nothing are `None`; a mark
    // always draws something, and `unwrap_or` keeps this free of panics.
    let left = strokes.iter().map(|s| s.0).min().unwrap_or(0);
    let top = strokes.iter().map(|s| s.1).min().unwrap_or(0);
    let w = strokes.iter().map(|s| s.0 + s.2).max().unwrap_or(0) - left;
    let h = strokes.iter().map(|s| s.1 + s.3).max().unwrap_or(0) - top;
    // The marks one tile large are too small to tell apart at their size.
    let scale = if w.max(h) < 8 { 2 } else { 1 };
    let mut svg = format!(
        r#"<svg width="{}" height="{}" viewBox="{left} {top} {w} {h}" shape-rendering="crispEdges" aria-hidden="true">"#,
        w * scale,
        h * scale,
    );
    for (x, y, w, h, color) in strokes {
        let fill = color.css_hex();
        // Writing to a `String` never fails, so there is no error to handle.
        let _ = write!(
            svg,
            r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{}"/>"#,
            fill.as_str(),
        );
    }
    svg.push_str("</svg>");
    svg
}

/// The dialog, while it is open. Here is what needs a browser: the focus,
/// the keys, the room on the page and the scene that paints; [`MapPanel`] is
/// the rest.
#[component]
pub fn PlaceMap(
    lang: RwSignal<Lang>,
    #[prop(into)] place: Signal<String>,
    #[prop(into)] night: Signal<bool>,
    scene: SceneSlot,
    on_close: Callback<()>,
) -> impl IntoView {
    let frame = NodeRef::<Div>::new();
    let dialog = NodeRef::<Div>::new();
    let canvas = NodeRef::<Canvas>::new();
    let (marks, set_marks) = signal(Vec::new());
    // The dialog takes the focus when it opens, so the keyboard and the
    // screen reader start inside it.
    dialog.on_load(|el| {
        let _ = el.focus();
    });
    // The notices stay above the veil: a click on one takes the focus out.
    hold_focus(dialog);
    let measure = move || {
        // The browser may still call this while the dialog goes away.
        let parts = (
            frame.try_get_untracked().flatten(),
            dialog.try_get_untracked().flatten(),
            canvas.try_get_untracked().flatten(),
        );
        let (Some(frame), Some(dialog), Some(canvas)) = parts else {
            return;
        };
        let style = window().get_computed_style(&frame).ok().flatten();
        let pad = |side: &str| {
            let name = format!("padding-{side}");
            let value = style
                .as_ref()
                .and_then(|s| s.get_property_value(&name).ok());
            px_length(&value.unwrap_or_default())
        };
        let pads = (pad("left") + pad("right"), pad("top") + pad("bottom"));
        let whole = (
            f64::from(frame.client_width()),
            f64::from(frame.client_height()),
        );
        let rest = dialog.get_bounding_client_rect().height() - f64::from(canvas.client_height());
        let room = room(whole, pads, rest);
        scene.try_with_value(|scene| {
            if let Some(scene) = scene {
                scene.set_place_room(room);
            }
        });
    };
    // A turned phone changes the frame; another language, a longer name or
    // another place's legend changes the dialog. Both end in `measure`.
    // Book ch. 15 (Drop): dropped with the dialog, they stop watching.
    let watches = StoredValue::new_local(None::<[Option<SizeWatch>; 2]>);
    Effect::new(move |_| {
        // `try_`: this runs a moment after the dialog opens, and it may be
        // closed by then.
        let parts = (
            frame.try_get().flatten(),
            dialog.try_get().flatten(),
            canvas.try_get().flatten(),
        );
        let (Some(frame), Some(dialog), Some(canvas)) = parts else {
            return;
        };
        scene.try_with_value(|scene| {
            if let Some(scene) = scene {
                scene.show_place_map(canvas, set_marks);
            }
        });
        measure();
        watches.try_set_value(Some([
            SizeWatch::new(&frame, measure),
            SizeWatch::new(&dialog, measure),
        ]));
    });
    on_cleanup(move || {
        scene.try_with_value(|scene| {
            if let Some(scene) = scene {
                scene.hide_place_map();
            }
        });
    });
    view! {
        <div class="pmap-veil" on:click=move |_| on_close.run(())></div>
        <div class="pmap" node_ref=frame>
            <div class="pmap-box" role="dialog" aria-modal="true"
                aria-labelledby=TITLE_ID aria-describedby=MAP_ID tabindex="-1" node_ref=dialog
                on:keydown=move |e| {
                    // The arrows and the letters belong to the dialog, not to
                    // the world behind it. Escape closes it from the page
                    // (`app.rs`).
                    if e.key() != "Escape" {
                        e.stop_propagation();
                    }
                    if e.key() == "Tab"
                        && let Some(dialog) = dialog.try_get_untracked().flatten()
                        && wrap_focus(&dialog, e.shift_key())
                    {
                        e.prevent_default();
                    }
                }>
                <MapPanel lang place night marks canvas on_close />
            </div>
        </div>
    }
}

/// The ids the dialog's name and description point at.
const TITLE_ID: &str = "place-map-title";
const MAP_ID: &str = "place-map-canvas";

/// The title, the map and its legend. It asks nothing of the browser, so the
/// tests can read its HTML.
#[component]
fn MapPanel(
    lang: RwSignal<Lang>,
    place: Signal<String>,
    night: Signal<bool>,
    /// The marks on the map just now: the legend names only these.
    marks: ReadSignal<Vec<Mark>>,
    canvas: NodeRef<Canvas>,
    on_close: Callback<()>,
) -> impl IntoView {
    let legend = move || {
        let items = marks.get().into_iter().map(|mark| {
            view! {
                <li>
                    <span inner_html=move || swatch(mark, night.get())></span>
                    <span>{move || t(lang.get(), mark_key(mark))}</span>
                </li>
            }
        });
        items.collect_view()
    };
    view! {
        <Panel>
            <TitleBar title=Signal::derive(move || place.with(|p| title(lang.get(), p)))
                icon=Icon::Map id=TITLE_ID
                close_label=Signal::derive(move || t(lang.get(), "dialog-close"))
                on_close />
            // No size yet: the scene gives it one with the first drawing.
            <canvas id=MAP_ID width="0" height="0" node_ref=canvas role="img"
                aria-label=move || t(lang.get(), "place-map-about")></canvas>
            // Safari forgets that a list without bullets is a list.
            <ul class="pmap-legend" role="list">{legend}</ul>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::css;
    use crate::masters::Marker;
    use crate::render::topdown::minimap::tests::every_map;
    use crate::render::topdown::minimap::{self, View};
    use lambdaria_shared::map::Map;

    /// The dialog's frame keeps 6px on each side (styles/minimap.css).
    const PADS: (f64, f64) = (12.0, 12.0);

    /// The title and the legend on one line, on a few, and a long name on
    /// many lines over a full legend.
    const RESTS: [f64; 3] = [112.0, 170.0, 420.0];

    const SCREENS: [(f64, f64); 5] = [
        (1000.0, 800.0),
        (390.0, 844.0),
        (360.0, 800.0),
        (844.0, 390.0),
        (320.0, 568.0),
    ];

    #[test]
    fn whole_map_fits_each_screen() {
        for (name, map) in every_map() {
            for screen in SCREENS {
                for rest in RESTS {
                    let at = format!("{name} on {screen:?} beside {rest}");
                    let room = room(screen, PADS, rest);
                    let px = minimap::fit(&map, room);
                    let (w, h) = View::whole(&map, px).size();
                    // The whole dialog, to the sides: never a scroll bar.
                    assert!(f64::from(w) + SIDES + PADS.0 <= screen.0, "{at}: {w}");
                    // And downwards, or the map has its least height.
                    let fits = f64::from(h) + rest + PADS.1 <= screen.1;
                    assert!(fits || f64::from(h) <= MIN_H, "{at}: {h}");
                    // One more pixel per tile would not fit.
                    let (w, h) = View::whole(&map, px + 1).size();
                    assert!(w > room.0 || h > room.1, "{at}: {px}");
                    assert!(px >= 1, "{at}");
                }
            }
        }
    }

    /// A map larger than the screen even at one pixel per tile keeps that
    /// one, and the dialog scrolls (`min-width` in styles/minimap.css).
    #[test]
    fn map_larger_than_the_screen_keeps_one_pixel_per_tile() {
        let row = format!("@{}\n", ".".repeat(499));
        let more = format!("{}\n", ".".repeat(500)).repeat(499);
        let text = format!("legend\n. grass\n@ grass spawn\nmap\n{row}{more}");
        let map = Map::parse(&text).expect("a large field");
        let room = room((320.0, 568.0), PADS, 112.0);
        assert_eq!(minimap::fit(&map, room), 1);
        assert_eq!(View::whole(&map, 1).size(), (500, 500));
    }

    #[test]
    fn map_keeps_a_height_to_read() {
        // A phone on its side with a long name: the dialog scrolls.
        assert_eq!(room((844.0, 390.0), PADS, 300.0), (796, 200));
        // With room to spare, all of it; never a part of a pixel.
        assert_eq!(room((844.0, 390.0), PADS, 100.5), (796, 277));
    }

    /// Every mark some map or master shows, on the maps of the repository.
    fn marks_drawn() -> BTreeSet<Mark> {
        let masters = [Marker::New, Marker::Review, Marker::Done, Marker::None];
        every_map()
            .iter()
            .flat_map(|(_, map)| minimap::marks(map, masters))
            .collect()
    }

    #[test]
    fn legend_names_every_mark() {
        let drawn = marks_drawn();
        // All of them, so none goes past this test: `Boat` is the last one.
        assert_eq!(drawn.len(), Mark::Boat as usize + 1, "{drawn:?}");
        for lang in [Lang::Pt, Lang::En] {
            let mut names = BTreeSet::new();
            for &mark in &drawn {
                let name = t(lang, mark_key(mark));
                // A key without a text comes back as the key.
                assert_ne!(name, mark_key(mark), "{lang:?}");
                assert!(names.insert(name), "{mark:?} has another's name");
            }
        }
    }

    #[test]
    fn legend_draws_each_mark_its_own_way() {
        for night in [false, true] {
            let mut pictures = BTreeSet::new();
            for mark in marks_drawn() {
                let svg = swatch(mark, night);
                assert!(svg.contains("<rect"), "{mark:?}: {svg}");
                assert!(svg.contains(r#"aria-hidden="true""#), "{svg}");
                // Without the colours they still differ: never by colour
                // alone.
                let shape: String = svg.split("fill=\"").map(|s| &s[s.len().min(8)..]).collect();
                assert!(pictures.insert(shape), "{mark:?} looks like another");
            }
        }
    }

    #[test]
    fn title_has_the_whole_name() {
        let long = "Arena · Ilha dos Fundamentos de Concorrência e Paralelismo";
        assert_eq!(title(Lang::Pt, long), format!("Mapa: {long}"));
        assert_eq!(title(Lang::En, "Lambda Plaza"), "Map: Lambda Plaza");
        // No name yet: no colon with nothing after it.
        assert_eq!(title(Lang::Pt, ""), "Mapa");
    }

    #[test]
    fn panel_names_the_map_and_its_marks() {
        let (marks, _) = signal(vec![Mark::You, Mark::Others, Mark::Door]);
        let html = view! {
            <MapPanel
                lang=RwSignal::new(Lang::En)
                place=Signal::stored("Lambda Plaza".to_string())
                night=Signal::stored(false)
                marks
                canvas=NodeRef::new()
                on_close=Callback::new(|()| {})
            />
        }
        .to_html();
        for part in [
            "Map: Lambda Plaza",
            "id=\"place-map-title\"",
            "id=\"place-map-canvas\"",
            "role=\"img\"",
            "aria-label=\"The whole place, seen from above. Its marks are named below.\"",
            "aria-label=\"Close\"",
            "Other people",
            "Entrances",
        ] {
            assert!(html.contains(part), "{part}: {html}");
        }
        // Only what is on this map.
        assert_eq!(html.matches("<li").count(), 3, "{html}");
        assert!(!html.contains("Boat"), "{html}");
        // The only stop for Tab.
        assert_eq!(html.matches("<button").count(), 1, "{html}");
    }

    #[test]
    fn dialog_fits_the_map_and_scrolls_when_it_cannot() {
        let tokens = css::rules(&css::read("styles/tokens.css"));
        let token = |name| css::value(&tokens, "", ":root", name).map(px_length);
        let sides = token("--s4").zip(token("--bw")).map(|(p, b)| 2.0 * (p + b));
        assert_eq!(sides, Some(SIDES));

        let css = css::rules(&css::read("styles/minimap.css"));
        let rule = |selector, property| css::value(&css, "", selector, property);
        assert_eq!(rule(".pmap", "overflow"), Some("auto"));
        // As wide as what is inside, up to the screen; past it only for a
        // map that has no smaller size.
        assert_eq!(rule(".pmap-box", "max-width"), Some("100%"));
        assert_eq!(rule(".pmap-box", "min-width"), Some("min-content"));
        assert_eq!(rule(".pmap canvas", "image-rendering"), Some("pixelated"));
        // The title is never cut: the shared one breaks its lines anywhere.
        let parts = css::rules(&css::read("styles/parts.css"));
        let title = |property| css::value(&parts, "", ".ui-title", property);
        assert_eq!(title("overflow-wrap"), Some("anywhere"));
        assert_eq!(title("overflow"), None);
        assert_eq!(rule(".pmap .ui-title", "overflow"), None);
    }
}
