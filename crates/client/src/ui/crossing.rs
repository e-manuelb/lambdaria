//! The bands of a boat crossing (M4 Task 12, in M4.6's look): at sea,
//! "Heading to …" with how far the boat got; on landing on an island, its
//! name and its track. Their texts come from `crossing.rs`; the scene says
//! how far the boat got (`Hud::crossing`).

use leptos::prelude::*;

use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Panel, ProgressBar};

/// The crossing band: where the boat is heading, and a bar that fills as it
/// goes.
#[component]
pub fn CrossingBand(
    /// "Heading to JVM Island".
    title: Signal<String>,
    /// How far the boat got, from 0 to 100.
    percent: Signal<u8>,
    /// "Crossing: 55 %", for screen readers.
    aria: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="cross">
            <Panel>
                <p><Glyph icon=Icon::Boat /><span>{move || title.get()}</span></p>
                <ProgressBar label=aria value=Signal::derive(move || u32::from(percent.get()))
                    max=100_u32 />
            </Panel>
        </div>
    }
}

/// The arrival band: "JVM Island · Java track", read out once.
#[component]
pub fn ArrivalBand(place: String, track: String) -> impl IntoView {
    view! {
        <div class="placebn" role="status">
            <Panel>
                <Glyph icon=Icon::Anchor />
                <p><b>{place}</b>" "<i aria-hidden="true">"·"</i>" "<small>{track}</small></p>
            </Panel>
        </div>
    }
}
