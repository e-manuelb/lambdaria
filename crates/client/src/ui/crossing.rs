//! The bands of a boat crossing (M4 Task 12, reference `m4-world-islands`,
//! `?screen=crossing` and `?screen=arrival`): at sea, "Heading to …" with
//! the route from where you left to where you go; on landing on an island,
//! its name and its track. Their texts come from `crossing.rs`; the scene
//! says how far the boat got (`Hud::crossing`).

use leptos::prelude::*;

use crate::ui::dock::SAIL_ICON;
use crate::ui::pixel;
use crate::ui::player_card::Icon;

/// The crossing band: a progress bar (`role="progressbar"`) whose label
/// says the percentage, the title, the route with the small boat at
/// `percent`, and the two ends' names.
#[component]
pub fn CrossingBand(
    /// "Heading to JVM Island".
    title: Signal<String>,
    /// Where you left and where you go.
    ends: Signal<(String, String)>,
    /// How far the boat got, from 0 to 100.
    percent: Signal<u8>,
    /// "Crossing: 55 %", for screen readers.
    aria: Signal<String>,
) -> impl IntoView {
    let boat = pixel::route_boat();
    let at = move || format!("{}%", percent.get());
    view! {
        <div id="cross" role="progressbar" aria-valuemin="0" aria-valuemax="100"
            aria-valuenow=move || percent.get().to_string() aria-label=move || aria.get()>
            <p><Icon paths=SAIL_ICON /><span>{move || title.get()}</span></p>
            <div class="rt">
                <span class="dt"></span>
                <span class="bar">
                    <i style:width=at></i>
                    <b style:left=at inner_html=boat></b>
                </span>
                <span class="dt b"></span>
            </div>
            <div class="rt-l">
                <span>{move || ends.get().0}</span>
                <span>{move || ends.get().1}</span>
            </div>
        </div>
    }
}

/// The arrival band: "JVM Island · Java track", read out once.
#[component]
pub fn ArrivalBand(place: String, track: String) -> impl IntoView {
    view! {
        <div class="placebn" role="status">
            <span>{place}</span>
            <i aria-hidden="true">"·"</i>
            <small>{track}</small>
        </div>
    }
}
