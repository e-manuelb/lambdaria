//! The boat crossing and the arrival (M4 Task 12), as the player sees
//! them (reference `m4-world-islands`, `?screen=crossing` and
//! `?screen=arrival`): "Set sail" puts the boat at sea at once, the sea
//! runs under it for `CROSSING_MS`, a band at the top says where it is
//! heading and how far it got, and on an island a band names the island
//! and its track for a few seconds.
//!
//! The server is the judge (ADR 040): the client only asks (`Sail`) and
//! shows the sea. You land only through the server's `Welcome`, which is
//! held back until the crossing is over, so a fast server never cuts it
//! short and a slow one keeps the boat at sea a little longer. A
//! `SailRefused` ends the crossing where you were; a dropped connection
//! ends it too, and the reconnect lands in the plaza as always (ADR 020).
//!
//! Pure logic, no browser APIs (like `door.rs`): time comes in as
//! `now_ms`, so the tests need no clock.

use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::lesson::Outline;
use lambdaria_shared::protocol::{RoomKind, ServerMsg};
use lambdaria_shared::world::Place;

use crate::i18n::{Arg, Lang, t, t_args};

/// How long a crossing lasts (M4 open question 6: about 4 s, with no way
/// to skip it). The dock's footer says the same in seconds.
pub const CROSSING_MS: f64 = 4000.0;
/// How long the band with the island's name shows after landing.
pub const ARRIVAL_MS: f64 = 3000.0;
/// No `Welcome` long after the crossing should have ended (the server
/// never answered): give up and show where you are again.
pub const GIVE_UP_MS: f64 = 15_000.0;
/// The boat bobs one step every this many milliseconds (the island's
/// boat at the dock bobs at the same pace, `life::top::BOAT_STEP_MS`).
pub const BOB_STEP_MS: f64 = 300.0;
/// The sea runs one pixel (of the scene, before the zoom) every this many
/// milliseconds.
pub const SEA_PX_MS: f64 = 40.0;
/// The hull's offset in each bobbing step, in pixels: up one, down one.
const BOB: [i32; 4] = [0, -1, 0, 1];

/// One crossing at sea: where from, where to, since when, and the
/// server's messages held back from its `Welcome` on.
#[derive(Debug, Clone, PartialEq)]
pub struct Voyage {
    pub from: Place,
    pub to: Place,
    start_ms: f64,
    /// `prefers-reduced-motion`: a still boat on a still sea.
    reduced: bool,
    /// The `Welcome` of the new place and everything after it, in order.
    held: Vec<ServerMsg>,
}

impl Voyage {
    fn over(&self, now_ms: f64) -> bool {
        now_ms >= self.start_ms + CROSSING_MS
    }

    fn welcomed(&self) -> bool {
        !self.held.is_empty()
    }

    fn elapsed(&self, now_ms: f64) -> f64 {
        (now_ms - self.start_ms).max(0.0)
    }
}

/// Where the player is, as far as the crossing is concerned.
// Book ch. 6 (enums): each state carries only the data it needs; a
// `match` on it must handle all three, so no state is forgotten.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Crossing {
    /// On land: the server's messages go straight through.
    #[default]
    Ashore,
    /// At sea: the boat on the water and the band with the progress.
    AtSea(Voyage),
    /// Just landed on an island: its band shows until `until_ms`.
    Arrived { island: IslandRef, until_ms: f64 },
}

impl Crossing {
    /// "Set sail" sent `Sail { to }` at `now_ms`, from `from`: the
    /// crossing starts at once.
    pub fn set_sail(&mut self, from: Place, to: Place, now_ms: f64, reduced: bool) {
        *self = Crossing::AtSea(Voyage {
            from,
            to,
            start_ms: now_ms,
            reduced,
            held: Vec::new(),
        });
    }

    /// A message from the server at `now_ms`. Returns the messages the game
    /// takes now, in order: this one, none (held), or the held ones with
    /// it once the crossing may end.
    pub fn offer(&mut self, msg: ServerMsg, now_ms: f64) -> Vec<ServerMsg> {
        match self {
            Crossing::AtSea(voyage) => {
                if let ServerMsg::SailRefused { .. } = msg {
                    // The sail was refused: the crossing ends where you
                    // were, and the app reopens the dock panel with the
                    // reason (`app.rs`, the `SailRefused` arm).
                    let mut out = std::mem::take(&mut voyage.held);
                    out.push(msg);
                    *self = Crossing::Ashore;
                    return out;
                }
                // Before the new place's `Welcome`, messages still belong to
                // the place you left: they go through (the sea hides them).
                if !voyage.welcomed() && !matches!(msg, ServerMsg::Welcome { .. }) {
                    return vec![msg];
                }
                voyage.held.push(msg);
                if voyage.over(now_ms) {
                    self.land(now_ms)
                } else {
                    Vec::new()
                }
            }
            Crossing::Arrived { .. } => {
                // Another place (a door, a reconnect): the band goes.
                if matches!(msg, ServerMsg::Welcome { .. }) {
                    *self = Crossing::Ashore;
                }
                vec![msg]
            }
            Crossing::Ashore => vec![msg],
        }
    }

    /// Moves the crossing along at `now_ms`: lands once the time is up and
    /// the `Welcome` is here, gives up on a server that never answered, and
    /// takes the arrival band down. Returns the messages to take now.
    pub fn tick(&mut self, now_ms: f64) -> Vec<ServerMsg> {
        match self {
            Crossing::AtSea(voyage) if voyage.over(now_ms) && voyage.welcomed() => {
                self.land(now_ms)
            }
            Crossing::AtSea(voyage) if voyage.elapsed(now_ms) >= GIVE_UP_MS => {
                *self = Crossing::Ashore;
                Vec::new()
            }
            Crossing::Arrived { until_ms, .. } if now_ms >= *until_ms => {
                *self = Crossing::Ashore;
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// The crossing is over and the `Welcome` held: hands the held messages
    /// over, and on an island starts the arrival band.
    fn land(&mut self, now_ms: f64) -> Vec<ServerMsg> {
        let Crossing::AtSea(voyage) = self else {
            return Vec::new();
        };
        let held = std::mem::take(&mut voyage.held);
        // Book ch. 18 (patterns): one `if let` takes the `Welcome` apart and
        // checks that it is an island's room with its island named.
        let island = match held.first() {
            Some(ServerMsg::Welcome { room, .. }) if room.key == RoomKind::Island => {
                room.place.clone()
            }
            _ => None,
        };
        *self = match island {
            Some(island) => Crossing::Arrived {
                island,
                until_ms: now_ms + ARRIVAL_MS,
            },
            None => Crossing::Ashore,
        };
        held
    }

    /// The connection dropped: the crossing is forgotten, with whatever it
    /// held. The reconnect's `Welcome` lands in the plaza, as always.
    pub fn disconnected(&mut self) {
        *self = Crossing::Ashore;
    }

    /// The crossing going on, if the boat is at sea.
    pub fn voyage(&self) -> Option<&Voyage> {
        match self {
            Crossing::AtSea(voyage) => Some(voyage),
            _ => None,
        }
    }

    /// Whether the boat is at sea (the sea is drawn instead of the world,
    /// and the world's input waits).
    pub fn at_sea(&self) -> bool {
        self.voyage().is_some()
    }

    /// How far the crossing got at `now_ms`, from 0 to 100.
    pub fn percent(&self, now_ms: f64) -> Option<u8> {
        self.voyage().map(|v| {
            let done = (v.elapsed(now_ms) / CROSSING_MS).clamp(0.0, 1.0);
            (done * 100.0).floor() as u8
        })
    }

    /// Which of the boat's 4 bobbing pictures shows at `now_ms`; always the
    /// first with reduced motion.
    pub fn boat_frame(&self, now_ms: f64) -> usize {
        match self.voyage() {
            Some(v) if !v.reduced => (v.elapsed(now_ms) / BOB_STEP_MS) as usize % BOB.len(),
            _ => 0,
        }
    }

    /// How far the hull is moved up or down at `now_ms`, in pixels.
    pub fn bob(&self, now_ms: f64) -> i32 {
        BOB[self.boat_frame(now_ms)]
    }

    /// How far the sea has run west under the boat at `now_ms`, in pixels;
    /// 0 with reduced motion.
    pub fn sea_shift(&self, now_ms: f64) -> i32 {
        match self.voyage() {
            Some(v) if !v.reduced => (v.elapsed(now_ms) / SEA_PX_MS).floor() as i32,
            _ => 0,
        }
    }

    /// The clock the sea's glints drift by at `now_ms`: the time at sea,
    /// in milliseconds; 0 with reduced motion, so they stay still.
    pub fn glint_clock(&self, now_ms: f64) -> f64 {
        match self.voyage() {
            Some(v) if !v.reduced => v.elapsed(now_ms),
            _ => 0.0,
        }
    }

    /// The island whose band shows at `now_ms`, if one does.
    pub fn arrival(&self, now_ms: f64) -> Option<&IslandRef> {
        match self {
            Crossing::Arrived { island, until_ms } if now_ms < *until_ms => Some(island),
            _ => None,
        }
    }
}

// --- The texts ---

/// An island's name from the outline ("JVM"), if the outline has it.
fn island_name<'a>(outline: Option<&'a Outline>, island: &IslandRef) -> Option<&'a str> {
    outline?
        .tracks
        .iter()
        .flat_map(|t| &t.islands)
        .find(|i| &i.island == island)
        .map(|i| i.name.as_str())
}

/// A place's name in `lang`: "Lambda Plaza" or "JVM Island" (one sails
/// only to these; an arena is named after its island). Names come from
/// the content; an island the outline does not have yet (it is still
/// loading) shows its id until it comes.
pub fn place_name(lang: Lang, outline: Option<&Outline>, place: &Place) -> String {
    match place {
        Place::Plaza => t(lang, "minimap-plaza"),
        Place::Island(island) | Place::Arena(island) => {
            let name = island_name(outline, island).unwrap_or(island.id());
            t_args(lang, "place-island", &[("island", Arg::Text(name))])
        }
    }
}

/// The crossing band's title: "Heading to JVM Island".
pub fn heading_to(lang: Lang, outline: Option<&Outline>, to: &Place) -> String {
    let place = place_name(lang, outline, to);
    t_args(lang, "crossing-to", &[("place", Arg::Text(&place))])
}

/// The progress bar's label for screen readers: "Crossing: 55 %".
pub fn route_aria(lang: Lang, percent: u8) -> String {
    t_args(
        lang,
        "crossing-route-aria",
        &[("pct", Arg::Num(percent.into()))],
    )
}

/// The arrival band's two parts: the island ("JVM Island") and its track
/// ("Java track", or the core's own name). `None` while the outline does
/// not know the island.
pub fn arrival_band(lang: Lang, outline: &Outline, island: &IslandRef) -> Option<(String, String)> {
    let track = outline.tracks.iter().find(|t| t.track == island.track())?;
    let name = track.islands.iter().find(|i| &i.island == island)?;
    let place = t_args(lang, "place-island", &[("island", Arg::Text(&name.name))]);
    let line = if track.track == Track::Core {
        track.name.clone()
    } else {
        t_args(lang, "place-track", &[("track", Arg::Text(&track.name))])
    };
    Some((place, line))
}

/// Every key the crossing adds, for the test that each one is in both
/// languages.
#[cfg(test)]
pub const NEW_KEYS: &[&str] = &["crossing-to", "crossing-route-aria"];

#[cfg(test)]
mod tests;
