//! The battle's stage on the page: the canvas, and the HTML hung on it where
//! the stage says there is room (ADR 053).
//!
//! One animation frame is asked for at a time. It paints the stage, and asks
//! for the next one only while the picture still moves: nothing runs once
//! the moment has settled, while the tab is hidden, or after the battle
//! closes.

use lambdaria_shared::content::BossId;
use leptos::html::{Canvas, Div};
use leptos::leptos_dom::helpers::{
    AnimationFrameRequestHandle, request_animation_frame_with_handle,
};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::Closure;
use web_sys::{Element, HtmlCanvasElement};

use super::{now_ms, still_now};
use crate::render::battle_stage::layout::{Area, Layout, is_low, is_phone};
use crate::render::battle_stage::moments::Moment;
use crate::render::battle_stage::painter::BattleStage;
use crate::render::battle_stage::{Far, Near, Scene, View};
use crate::render::boss::BossLook;
use crate::study::battle::{BattlePlay, Screen};
use lambdaria_shared::study::BossView;

/// Who fights, and when: what the stage is given, but for its size and the
/// time.
// Book ch. 5 (structs): the parts of one fight travel together under names,
// so the caller cannot swap two of them by mistake.
pub(super) struct Fight {
    pub boss: BossId,
    pub look: BossLook,
    pub near: Near,
    pub night: ReadSignal<bool>,
}

/// What the stage shows of the fight now.
pub(super) fn moment_of(play: &BattlePlay) -> Moment {
    match (play.screen(), play.result()) {
        (Screen::Ended { won: true }, _) => Moment::Defeated,
        (Screen::Ended { won: false }, _) => Moment::Victorious,
        (Screen::Turn, Some(result)) if result.right => Moment::Right,
        (Screen::Turn, Some(_)) => Moment::Wrong,
        // An attack opens with its blow; a question is only asked.
        (Screen::Turn, None) if matches!(play.turn(), Some(BossView::Attack { .. })) => {
            Moment::Attack
        }
        _ => Moment::Idle,
    }
}

struct Parts {
    fight: Fight,
    painter: BattleStage,
    moment: Moment,
    since: f64,
    /// The size and moment the HTML was hung for.
    hung: Option<(View, Moment)>,
    /// The frame asked for and not run yet.
    asked: Option<AnimationFrameRequestHandle>,
}

/// The stage of one open battle.
#[derive(Clone, Copy)]
pub(super) struct Stage {
    root: NodeRef<Div>,
    canvas: NodeRef<Canvas>,
    parts: StoredValue<Parts, LocalStorage>,
}

impl Stage {
    pub fn new(root: NodeRef<Div>, canvas: NodeRef<Canvas>, fight: Fight) -> Stage {
        let parts = StoredValue::new_local(Parts {
            fight,
            painter: BattleStage::default(),
            moment: Moment::Idle,
            since: 0.0,
            hung: None,
            asked: None,
        });
        on_cleanup(move || {
            let asked = parts.try_update_value(|p| p.asked.take()).flatten();
            if let Some(frame) = asked {
                frame.cancel();
            }
        });
        Stage {
            root,
            canvas,
            parts,
        }
    }

    /// Asks for a frame when reduced motion goes on or off, or the page moves
    /// to a screen with another pixel ratio: neither is always a resize.
    pub fn watch_page(self) {
        on_media("(prefers-reduced-motion: reduce)", move || self.ask());
        // The query names the ratio of now, so each new one needs its own.
        let ratio = RwSignal::new(window().device_pixel_ratio());
        Effect::new(move |_| {
            let query = format!("(resolution: {}dppx)", ratio.get());
            on_media(&query, move || {
                ratio.try_set(window().device_pixel_ratio());
                self.ask();
            });
        });
    }

    /// Plays `moment` from its start, unless it is on already. Answers
    /// whether it is a new one.
    pub fn play(self, moment: Moment) -> bool {
        self.parts
            .try_update_value(|p| {
                let new = p.moment != moment;
                if new {
                    p.moment = moment;
                    p.since = now_ms();
                }
                new
            })
            .unwrap_or(false)
    }

    /// Asks for one frame, if none is on its way.
    pub fn ask(self) {
        // `try_`: the size watch may still call this as the battle closes.
        self.parts.try_update_value(|p| {
            if p.asked.is_none() && !document().hidden() {
                p.asked = request_animation_frame_with_handle(move || self.draw()).ok();
            }
        });
    }

    fn draw(self) {
        let (Some(root), Some(canvas)) = (
            self.root.try_get_untracked().flatten(),
            self.canvas.try_get_untracked().flatten(),
        ) else {
            return;
        };
        let moves = self.parts.try_update_value(|p| {
            p.asked = None;
            p.paint(&root, &canvas)
        });
        if moves == Some(true) {
            self.ask();
        }
    }
}

/// Runs `change` when the media `query` starts or stops matching, until the
/// component or effect that called this goes away.
fn on_media(query: &str, change: impl Fn() + 'static) {
    let Some(list) = window().match_media(query).ok().flatten() else {
        return;
    };
    // Book ch. 15 (Drop): the browser may call the closure only while it is
    // alive, so it is kept here and taken off the list before it goes.
    let change = Closure::<dyn Fn()>::new(change);
    let _ = list.add_event_listener_with_callback("change", change.as_ref().unchecked_ref());
    let kept = StoredValue::new_local((list, change));
    on_cleanup(move || {
        kept.try_with_value(|(list, change)| {
            let _ =
                list.remove_event_listener_with_callback("change", change.as_ref().unchecked_ref());
        });
    });
}

impl Parts {
    /// Paints the stage at its size now, and answers whether it still moves.
    fn paint(&mut self, root: &Element, canvas: &HtmlCanvasElement) -> bool {
        let view = View {
            w: canvas.client_width().into(),
            h: canvas.client_height().into(),
            dpr: window().device_pixel_ratio(),
        };
        let scene = Scene {
            view,
            night: self.fight.night.try_get_untracked().unwrap_or(false),
            far: Far::Boss {
                id: &self.fight.boss,
                look: &self.fight.look,
            },
            near: &self.fight.near,
            target: 0,
            moment: self.moment,
            since: self.since,
            now: now_ms(),
            still: still_now(),
        };
        if self.hung != Some((view, self.moment)) {
            self.hung = Some((view, self.moment));
            let at = self.painter.layout(&scene);
            hang(root, view, self.moment, &at);
        }
        more_below(root);
        self.painter.paint(canvas, &scene)
    }
}

/// Puts the plates, the balloon and the lost health where `at` says, and
/// notes on the screen what has no place: the panel says it then.
fn hang(root: &Element, view: View, moment: Moment, at: &Layout) {
    let places = &at.places;
    let far = places.far_damage.filter(|_| moment == Moment::Right);
    let near = places.near_damage.filter(|_| moment == Moment::Wrong);
    place(root, ".bt-far", Some(places.far_plate));
    place(root, ".bt-near", Some(places.near_plate));
    place(root, ".bt-close", Some(places.close));
    place(root, ".bt-bub", places.balloon);
    place(root, ".bt-hit", far);
    place(root, ".bt-hurt", near);
    // Book ch. 8 (vectors): `get` answers `None` past the end, where an
    // index would panic; `flatten` joins it with "no room for the tag".
    let tag = places.tags.first().copied().flatten();
    for (class, on) in [
        ("phone", is_phone(view)),
        ("low", is_low(view)),
        ("no-bub", places.balloon.is_none()),
        ("no-tag", tag.is_none()),
    ] {
        let _ = root.class_list().toggle_with_force(class, on);
    }
}

/// Hangs one piece in its area, or takes it off the stage.
fn place(root: &Element, piece: &str, area: Option<Area>) {
    let Some(el) = root.query_selector(piece).ok().flatten() else {
        return;
    };
    let style = match area {
        Some(a) => {
            let mut style = String::new();
            for (name, value) in [("--x", a.x), ("--y", a.y), ("--w", a.w), ("--h", a.h)] {
                style.push_str(name);
                style.push(':');
                style.push_str(&(value.round() as i32).to_string());
                style.push_str("px;");
            }
            style
        }
        None => String::from("display:none"),
    };
    let _ = el.set_attribute("style", &style);
}

/// Shows the arrow over the panel's last line while there is more under it.
fn more_below(root: &Element) {
    if let Some(mid) = root.query_selector(".bt-mid").ok().flatten() {
        let left = mid.scroll_height() - mid.client_height() - mid.scroll_top();
        let _ = root.class_list().toggle_with_force("has-more", left > 4);
    }
}
