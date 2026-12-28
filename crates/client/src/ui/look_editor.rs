//! The appearance editor (M5 Task 2): a preview that turns and walks, and a
//! row of options for each part of the look. The first sign-in shows it in
//! its card and the profile in a tab; what it knows is `look_edit.rs`, and
//! the scene draws every character in it.

use std::rc::Rc;
use std::time::Duration;

use lambdaria_shared::protocol::Look;
use leptos::html;
use leptos::prelude::*;
use web_sys::HtmlCanvasElement;

use crate::i18n::{Lang, t, t_with};
use crate::look_edit::{Extra, FACINGS, LookEdit, Part, may_wear_dress, random_look};
use crate::render::palette::CHARACTERS;
use crate::render::topdown::sprite::Heading;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, IconButton};
use crate::world::FRAME_MS;

/// One picture of a character, in character pixels. Its canvas is as wide as
/// the character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shot {
    pub look: Look,
    pub heading: Heading,
    /// The frame of the walk; `None` standing.
    pub step: Option<u8>,
    /// How many rows are left out at the top.
    pub top: i32,
    pub height: i32,
}

impl Shot {
    /// The whole character, from the front, standing.
    pub fn front(look: Look) -> Shot {
        Shot {
            look,
            heading: Heading::Front,
            step: None,
            top: 0,
            height: 48,
        }
    }
}

/// Draws a shot into a canvas: the scene does, which has the characters.
// Book ch. 15 (`Rc<T>`) and 18 (trait objects): one closure, shared by all
// the pictures.
pub type ShotPen = Rc<dyn Fn(&HtmlCanvasElement, &Shot)>;

/// A `Copy` handle to the [`ShotPen`], for the views.
pub type DrawShot = StoredValue<ShotPen, LocalStorage>;

/// An effect of the page. The host tests build the views with no page and
/// nothing that could run an effect, so there it does not start.
pub(crate) fn on_page(run: impl Fn() + 'static) {
    if !cfg!(test) {
        Effect::new(move |_| run());
    }
}

/// `shot`, told on only when it is another one: a picture is drawn again for
/// its own part of the look, and not for each choice.
fn new_shots(shot: Signal<Shot>) -> Memo<Shot> {
    Memo::new(move |_| shot.get())
}

/// The timer of the walk, for an effect that runs again when `walking`
/// changes. `start` sets it going and returns what stops it.
// Book ch. 13 (closures): only a browser has the timer, so it comes in as a
// closure, and a test passes its own.
fn walk_timer<S>(walking: bool, start: impl FnOnce() -> Option<S>)
where
    S: FnOnce() + Send + Sync + 'static,
{
    if walking && let Some(stop) = start() {
        // Runs before the effect does again, and when the editor goes.
        on_cleanup(stop);
    }
}

/// A canvas that shows `shot`, drawn again only when that is another one.
/// `class` gives it its size on the page (`styles/look.css`).
#[component]
pub fn Picture(
    draw: DrawShot,
    class: &'static str,
    #[prop(into)] shot: Signal<Shot>,
) -> impl IntoView {
    let canvas = NodeRef::<html::Canvas>::new();
    let shot = new_shots(shot);
    on_page(move || {
        if let Some(canvas) = canvas.get() {
            draw.with_value(|draw| draw(&canvas, &shot.get()));
        }
    });
    view! { <canvas node_ref=canvas class=class aria-hidden="true"></canvas> }
}

/// Another look, by the browser's chance.
pub fn roll_look() -> Look {
    random_look(|n| (web_sys::js_sys::Math::random() * f64::from(n)) as u8)
}

/// "Randomize", here and on the first sign-in.
#[component]
pub fn RandomButton(
    lang: RwSignal<Lang>,
    edit: RwSignal<LookEdit>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <Button label=Signal::derive(move || t(lang.get(), "look-random")) icon=Icon::Dice
            disabled=disabled
            on_press=Callback::new(move |()| edit.update(|e| e.choose(|look| *look = roll_look()))) />
    }
}

/// One option: a real radio button or checkbox, unseen, over its drawn card.
/// The browser gives it the arrows, one stop for Tab per group, and its name;
/// `styles/look.css` marks the chosen one with more than a colour.
fn option(
    kind: &'static str,
    name: &'static str,
    class: &'static str,
    on: Signal<bool>,
    pick: impl Fn() + 'static,
    picture: AnyView,
    label: Signal<String>,
) -> AnyView {
    view! {
        <label class=class>
            <input type=kind name=name prop:checked=on on:change=move |_| pick() />
            <span class="look-card">
                // The glyph has no box of its own (`.ui-glyph`), so the mark
                // is drawn on this one.
                <span class="look-mark"><Glyph icon=Icon::Check /></span>
                {picture}
                <span>{label}</span>
            </span>
        </label>
    }
    .into_any()
}

/// The editor of `edit`. `children` goes under its options (the theme, in the
/// profile). While `waiting` for the look to start from there is only a line
/// in place of the options: what is chosen over another look would be lost.
#[component]
pub fn LookEditor(
    lang: RwSignal<Lang>,
    edit: RwSignal<LookEdit>,
    draw: DrawShot,
    #[prop(optional, into)] waiting: Signal<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let text = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    // Book ch. 13 (closures): each option asks for its own part of the state,
    // and a memo wakes the page only when that part is another one.
    let look = Memo::new(move |_| edit.with(LookEdit::draft));
    let facing = Memo::new(move |_| edit.with(LookEdit::facing));
    let walking = Memo::new(move |_| edit.with(LookEdit::walking));

    // The walk, at the pace of the game. The timer runs only while the
    // preview walks: standing or closing the editor stops it.
    let frame = RwSignal::new(0_u8);
    on_page(move || {
        walk_timer(walking.get(), || {
            let tick = move || {
                let _ = frame.try_update(|frame| *frame = (*frame + 1) % 4);
            };
            let pace = Duration::from_millis(FRAME_MS as u64);
            let timer = set_interval_with_handle(tick, pace).ok()?;
            Some(move || timer.clear())
        });
    });
    let step = Signal::derive(move || walking.get().then(|| frame.get()));

    let part_row = move |part: Part| {
        let choice = move |n: u8| {
            let on = Signal::derive(move || part.in_look(look.get()) == n);
            let label = Signal::derive(move || {
                let number = [("n", i64::from(n) + 1)];
                t_with(lang.get(), &part.option_key(n), &number)
            });
            // The look with this option, on its small picture.
            let with = move || {
                let mut look = look.get();
                *part.of(&mut look) = n;
                look
            };
            let picture = match part {
                Part::Hair => {
                    let shot = Signal::derive(move || Shot {
                        height: 36,
                        // Without the cap, which hides the hair.
                        ..Shot::front(Look {
                            cap: false,
                            ..with()
                        })
                    });
                    view! { <Picture draw=draw class="look-head" shot=shot /> }.into_any()
                }
                Part::Shirt => {
                    let shot = Signal::derive(move || Shot {
                        top: 24,
                        height: 22,
                        ..Shot::front(with())
                    });
                    view! { <Picture draw=draw class="look-body" shot=shot /> }.into_any()
                }
                Part::HairColor => chip(CHARACTERS.hairs[usize::from(n)].css_hex().as_str()),
                Part::Skin => chip(CHARACTERS.skins[usize::from(n)].css_hex().as_str()),
            };
            let pick = move || edit.update(|e| e.choose(|look| *part.of(look) = n));
            option(
                "radio",
                part.key(),
                "look-opt look-pick",
                on,
                pick,
                picture,
                label,
            )
        };
        view! {
            <h3>{text(part.key())}</h3>
            <div class=format!("look-row look-of-{}", part.count()) role="radiogroup"
                aria-label=text(part.key())>
                {(0..part.count()).map(choice).collect_view()}
            </div>
        }
    };
    let extra = move |extra: Extra| {
        let on = Signal::derive(move || extra.in_look(look.get()));
        let pick = move || {
            edit.update(|e| {
                e.choose(|look| {
                    let worn = extra.of(look);
                    *worn = !*worn;
                })
            });
        };
        let label = text(extra.key());
        option(
            "checkbox",
            extra.key(),
            "look-opt look-check",
            on,
            pick,
            ().into_any(),
            label,
        )
    };
    let pace = move |walk: bool, key: &'static str| {
        let on = Signal::derive(move || walking.get() == walk);
        let pick = move || edit.update(|e| e.walk(walk));
        option(
            "radio",
            "look-pace",
            "look-opt look-pace",
            on,
            pick,
            ().into_any(),
            text(key),
        )
    };
    let turn = move |left: bool, icon: Icon, key: &'static str| {
        view! {
            <IconButton icon=icon label=text(key)
                on_press=Callback::new(move |()| edit.update(|e| e.turn(left))) />
        }
    };
    let face = move |n: usize| {
        let shot = Signal::derive(move || Shot {
            heading: Heading::ALL[n],
            step: step.get(),
            top: 4,
            height: 42,
            ..Shot::front(look.get())
        });
        view! {
            <button type="button" class="look-face" aria-label=text(FACINGS[n]) title=text(FACINGS[n])
                aria-pressed=move || (facing.get() == n).to_string()
                on:click=move |_| edit.update(|e| e.face(n))>
                <Picture draw=draw class="look-small" shot=shot />
            </button>
        }
    };
    let big = Signal::derive(move || Shot {
        heading: Heading::ALL[facing.get()],
        step: step.get(),
        ..Shot::front(look.get())
    });
    let dress = Memo::new(move |_| look.with(may_wear_dress));
    let options = move || {
        view! {
            <div class="look-left">
                <div class="look-preview" role="group" aria-label=text("look-preview")>
                    <div class="look-turn">
                        {turn(true, Icon::Left, "look-turn-left")}
                        <div class="look-floor"><Picture draw=draw class="look-big" shot=big /></div>
                        {turn(false, Icon::Right, "look-turn-right")}
                    </div>
                    <div class="look-side">
                        <p class="look-name" aria-live="polite">
                            {move || t(lang.get(), FACINGS[facing.get()])}
                        </p>
                        <div class="look-paces" role="radiogroup" aria-label=text("look-preview")>
                            {pace(false, "look-stand")}
                            {pace(true, "look-walk")}
                        </div>
                        <RandomButton lang=lang edit=edit />
                    </div>
                </div>
                <div class="look-all">
                    <p id="look-all" class="look-hint">{text("look-all-facings")}</p>
                    <div class="look-faces" role="group" aria-labelledby="look-all">
                        {(0..FACINGS.len()).map(face).collect_view()}
                    </div>
                </div>
            </div>
            <div class="look-right">
                {Part::ALL.map(part_row).collect_view()}
                {move || dress.get().then(|| view! {
                    <p class="look-hint">
                        <Glyph icon=Icon::Info />
                        <span>{text("look-dress-hint")}</span>
                    </p>
                })}
                <h3>{text("look-extras")}</h3>
                <div class="look-row look-of-3" role="group" aria-label=text("look-extras")>
                    {Extra::ALL.map(extra).collect_view()}
                </div>
            </div>
        }
    };
    // The children stay as the look comes: the focus may be on one of them.
    view! {
        <div class="look-ed">
            {move || if waiting.get() {
                view! {
                    <p class="look-hint look-wait" role="status">
                        {text("account-hidden-loading")}
                    </p>
                }
                .into_any()
            } else {
                options().into_any()
            }}
            {children.map(|children| view! { <div class="look-more">{children()}</div> })}
        </div>
    }
}

/// A square of the game's own colour.
fn chip(color: &str) -> AnyView {
    view! { <i class="look-chip" style:background=color.to_string()></i> }.into_any()
}

/// A drawer that draws nothing, for the tests: they have no canvas.
#[cfg(test)]
pub fn no_drawing() -> DrawShot {
    let nothing: ShotPen = Rc::new(|_, _| ());
    StoredValue::new_local(nothing)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;
    use crate::css;

    const LOOK: Look = Look {
        hair: 0,
        hair_color: 2,
        skin: 2,
        shirt: 1,
        cap: false,
        glasses: false,
        beard: false,
    };

    fn html(lang: Lang, look: Look) -> String {
        let owner = Owner::new();
        owner.set();
        let lang = RwSignal::new(lang);
        let edit = RwSignal::new(LookEdit::new(look, false));
        view! { <LookEditor lang=lang edit=edit draw=no_drawing() /> }.to_html()
    }

    /// The seven parts of a look and nothing else, each option with its text.
    #[test]
    fn every_option_is_there_with_its_name() {
        for lang in [Lang::Pt, Lang::En] {
            let page = html(lang, LOOK);
            for part in Part::ALL {
                let radios = format!(r#"type="radio" name="{}""#, part.key());
                assert_eq!(page.matches(&radios).count(), usize::from(part.count()));
                for n in 0..part.count() {
                    let number = [("n", i64::from(n) + 1)];
                    let label = t_with(lang, &part.option_key(n), &number);
                    assert!(page.contains(&format!(">{label}")), "{part:?} {label}");
                }
            }
            assert_eq!(page.matches(r#"type="checkbox""#).count(), Extra::ALL.len());
            for key in Extra::ALL.map(Extra::key).iter().chain(&FACINGS) {
                assert!(page.contains(&t(lang, key)), "{key}");
            }
            // The four rows, and standing or walking.
            assert_eq!(page.matches(r#"role="radiogroup""#).count(), 5);
            assert_eq!(page.matches("look-face\"").count(), 8);
        }
    }

    /// The colours to choose from are the ones the characters are drawn with.
    #[test]
    fn the_chips_have_the_colours_of_the_game() {
        let page = html(Lang::En, LOOK);
        let palette = &CHARACTERS;
        for color in palette.hairs.iter().chain(palette.skins.iter()) {
            let hex = color.css_hex();
            assert!(page.contains(hex.as_str()), "{}", hex.as_str());
        }
        assert_eq!(page.matches("look-chip").count(), 14);
    }

    #[test]
    fn the_dress_is_told_of_only_when_there_may_be_one() {
        let hint = t(Lang::En, "look-dress-hint");
        assert!(!html(Lang::En, LOOK).contains(&hint));
        let long = Look { hair: 1, ..LOOK };
        assert!(html(Lang::En, long).contains(&hint));
        let beard = Look {
            beard: true,
            ..long
        };
        assert!(!html(Lang::En, beard).contains(&hint));
    }

    #[test]
    fn the_walk_has_a_timer_only_while_it_walks() {
        let root = Owner::new();
        root.set();
        // Book ch. 16 (`Arc` and atomics): what is cleaned up may be sent to
        // another thread, so the counts are of the kind that can.
        let (started, stopped) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicU32::new(0)));
        let counts = || {
            (
                started.load(Ordering::Relaxed),
                stopped.load(Ordering::Relaxed),
            )
        };
        let editor = Owner::new();
        let run = |walking| {
            editor.with(|| {
                walk_timer(walking, || {
                    started.fetch_add(1, Ordering::Relaxed);
                    let stopped = Arc::clone(&stopped);
                    Some(move || {
                        stopped.fetch_add(1, Ordering::Relaxed);
                    })
                });
            });
        };
        run(false);
        assert_eq!(counts(), (0, 0));
        run(true);
        assert_eq!(counts(), (1, 0));
        // The effect runs again, or the editor closes.
        editor.cleanup();
        assert_eq!(counts(), (1, 1));
        let code = css::code("src/ui/look_editor.rs");
        for line in [
            "walk_timer(walking.get(), ||",
            "Some(move || timer.clear())",
        ] {
            assert!(code.contains(line), "{line}");
        }
    }

    #[test]
    fn a_picture_is_drawn_again_only_for_another_one() {
        let owner = Owner::new();
        owner.set();
        let source = RwSignal::new(Shot::front(LOOK));
        let shot = new_shots(source.into());
        // It stands for the drawing: an effect does not run here, and a memo
        // reads the shot and runs again by the same rule.
        let draws = Arc::new(AtomicU32::new(0));
        let drawing = {
            let draws = Arc::clone(&draws);
            Memo::new(move |_| {
                let _ = shot.get();
                draws.fetch_add(1, Ordering::Relaxed)
            })
        };
        let drawn = || {
            let _ = drawing.get_untracked();
            draws.load(Ordering::Relaxed)
        };
        assert_eq!(drawn(), 1);
        source.set(Shot::front(LOOK));
        assert_eq!(drawn(), 1, "the same picture");
        source.set(Shot::front(Look { shirt: 5, ..LOOK }));
        assert_eq!(drawn(), 2);
        let code = css::code("src/ui/look_editor.rs");
        let (_, picture) = code.split_once("pub fn Picture(").expect("the picture");
        let (picture, _) = picture.split_once("\n}\n").expect("its end");
        assert!(picture.contains("let shot = new_shots(shot);"), "{picture}");
    }

    /// The marks tell the chosen option without its colour: a diamond, a box
    /// or a tick in the corner. The box is there also when it is empty.
    #[test]
    fn each_option_has_its_mark() {
        let page = html(Lang::En, LOOK);
        let options = page.matches("look-opt").count();
        let mark = r#"class="look-mark"><span aria-hidden="true" class="ui-glyph"><svg"#;
        assert_eq!(page.matches(mark).count(), options, "{page}");

        let rules = css::rules(&css::read("styles/look.css"));
        let value = |selector, property| css::value(&rules, "", selector, property);
        let edge = Some("2px solid var(--field-edge)");
        for kind in [".look-check .look-mark", ".look-pace .look-mark"] {
            assert_eq!(value(kind, "border"), edge, "{kind}");
            assert_eq!(value(kind, "box-sizing"), Some("border-box"), "{kind}");
        }
        assert_eq!(value(".look-check .look-mark", "width"), Some("20px"));
        assert_eq!(value(".look-pace .look-mark", "width"), Some("12px"));
        assert_eq!(
            value(".look-pace .look-mark", "transform"),
            Some("rotate(45deg)")
        );
        let chosen = ".look-pace input:checked + .look-card .look-mark";
        assert_eq!(value(chosen, "background"), Some("var(--title)"));
        let corner = ".look-pick .look-mark";
        assert_eq!(value(corner, "position"), Some("absolute"));
        assert_eq!(value(corner, "top"), Some("1px"));
        assert_eq!(value(corner, "right"), Some("1px"));
        let off = ".look-opt input:not(:checked) + .look-card svg";
        assert_eq!(value(off, "visibility"), Some("hidden"));
    }
}
