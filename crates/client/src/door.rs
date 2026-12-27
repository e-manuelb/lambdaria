//! Going through a door, as the player sees it (HUD sheet, M1.5 Task 3):
//! the screen fades out while the server moves you, a panel with the
//! room's name shows if the server takes a while, and the new room fades
//! in from its snapshot. A refused door fades back in where you are.
//!
//! The server is the judge (ADR 020): the client only asks (`UseDoor`) and
//! waits. You are drawn in the new room only from the server's `Welcome`;
//! nothing here moves you.
//!
//! Pure logic, no browser APIs: time comes in as `now_ms`, so the tests
//! need no clock.

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::map::{Map, TilePos};
use lambdaria_shared::protocol::{RoomKind, ServerMsg};
use lambdaria_shared::world::{self, Place};

/// The fade to dark before the door request is answered.
pub const FADE_OUT_MS: f64 = 180.0;
/// The fade back in, on the new room or, if refused, on the same one.
pub const FADE_IN_MS: f64 = 220.0;
/// With reduced motion there are no fades: the screen cuts to dark and
/// stays dark at least this long, then cuts back.
pub const CUT_MS: f64 = 100.0;
/// The panel with the room's name shows once the server has taken this
/// long to answer.
pub const PANEL_AFTER_MS: f64 = 400.0;
/// No answer after this long (the connection dropped, say): give up and
/// show the room you are in again. A reconnect brings a fresh `Welcome`.
pub const GIVE_UP_MS: f64 = 5000.0;
/// How long after a door refused mid-walk the client asks once more. The
/// server refuses while the walk it knows of has over 100 ms left
/// (`STEP_EARLY_SLACK_MS`), because the network delivered the walk late.
/// One tile's walk (250 ms) on top of that slack covers a walk up to 350 ms
/// late, and is short enough to pass for a slow door.
pub const RETRY_AFTER_MS: f64 = 250.0;
/// How long the "the door didn't open" notice shows.
pub const TOAST_MS: f64 = 2500.0;
/// How long a `ServerMsg::DoorRefused`'s reason stays the notice's text
/// (M4 Task 14). The server sends it just before the `Corrected` that
/// ends the trip, so the notice right after shows it; a reason older than
/// this was another door's.
pub const REASON_FRESH_MS: f64 = GIVE_UP_MS + TOAST_MS;

/// The text of the door notice at `now`: the last refusal's reason, given
/// with when it came, while it is fresh; `None` for the generic "the door
/// didn't open".
// Book ch. 6 (`Option`): `filter` keeps the reason only when the closure
// says it is fresh, and `map` lends out its text.
pub fn notice_reason(reason: Option<&(String, f64)>, now: f64) -> Option<&str> {
    reason
        .filter(|(_, at)| now - at < REASON_FRESH_MS)
        .map(|(text, _)| text.as_str())
}

/// The refused doors: how many so far, and until when the last one's
/// notice shows.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Refusals {
    count: u32,
    until_ms: f64,
}

impl Refusals {
    /// A door was refused at `now_ms`: its notice shows from now on.
    pub fn add(&mut self, now_ms: f64) {
        self.count += 1;
        self.until_ms = now_ms + TOAST_MS;
    }

    /// The number of the refusal whose notice shows at `now_ms`.
    pub fn showing(&self, now_ms: f64) -> Option<u32> {
        (now_ms < self.until_ms).then_some(self.count)
    }
}

/// The room the door on tile `at` leads to, or `None` when `at` is no
/// door or its door leads nowhere. `island` is the island you are on (or
/// in the arena of): there the island's own maps lead to its own rooms,
/// the arena door to its arena and the arena's way out back to the
/// island, as the server's `door_destination` reads them (M4 Task 14).
pub fn door_to(map: &Map, at: TilePos, island: Option<&IslandRef>) -> Option<RoomKind> {
    // Book ch. 13 (closures): each `and_then` runs only if the step before
    // found something, so a door without a link, or a link to a map no
    // room is made for, gives `None`.
    let link = map.door_at(at).and_then(|door| door.link.as_ref())?;
    // Book ch. 6 (match on `Option`): off the islands a link
    // names its room by map; on one, only its island's maps count.
    match island {
        None => RoomKind::of_map(&link.map),
        Some(island) => {
            let leads_to = |place: Place| world::map_of(&place) == Some(link.map.as_str());
            if leads_to(Place::Arena(island.clone())) {
                Some(RoomKind::Arena)
            } else if leads_to(Place::Island(island.clone())) {
                Some(RoomKind::Island)
            } else {
                None
            }
        }
    }
}

/// The room to ask for when a tap lands on `tapped` while you stand on
/// `dest`, your walk `over`: only a tap on the door under your feet (one
/// already tried, refused, or where the server put you) asks again, as
/// stepping off it and back on would. A tap on a door you are not on is a
/// plain walk there, and the walk's end asks for it (QA, PR #256).
pub fn door_on_tap(
    map: &Map,
    tapped: Option<TilePos>,
    dest: TilePos,
    over: bool,
    island: Option<&IslandRef>,
) -> Option<RoomKind> {
    if tapped != Some(dest) || !over {
        return None;
    }
    door_to(map, dest, island)
}

/// How the server answered the door request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// A `Welcome` in the new room.
    Entered,
    /// Refused, given up or dropped: you stay where you are.
    Refused,
}

/// What to do about a refused request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    /// The server still had you walking to the door: ask once more.
    AskAgain,
    /// Anything else, or the second refusal: the door stays shut.
    GiveUp,
}

/// What to draw over the scene at a moment: a dark veil and, maybe, the
/// notice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Veil {
    /// 0 is clear, 1 is fully dark.
    pub alpha: f64,
    /// Whether the "Entering…" notice shows (`ui/hud.rs`).
    pub panel: bool,
}

/// One trip through a door, from the request to the end of the fade in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorTrip {
    /// Where the door leads, for the panel.
    pub to: RoomKind,
    /// The door tile you ask from.
    from: Option<TilePos>,
    start_ms: f64,
    /// When the next request goes out, while one is due. It lives in the
    /// trip, so none can outlast it.
    send_at: Option<f64>,
    /// The one retry is scheduled or sent.
    retried: bool,
    /// The server said why the door is shut (`DoorRefused`).
    barred: bool,
    /// The answer and when it came.
    answer: Option<(Answer, f64)>,
    /// `prefers-reduced-motion`: cuts instead of fades.
    reduced: bool,
}

impl DoorTrip {
    /// A trip to `to` through the door on `from` starts at `now_ms`; its
    /// request is due at `send_at`.
    pub fn start(
        to: RoomKind,
        from: Option<TilePos>,
        now_ms: f64,
        send_at: f64,
        reduced: bool,
    ) -> DoorTrip {
        DoorTrip {
            to,
            from,
            start_ms: now_ms,
            send_at: Some(send_at),
            retried: false,
            barred: false,
            answer: None,
            reduced,
        }
    }

    fn fade_out_ms(&self) -> f64 {
        if self.reduced { 0.0 } else { FADE_OUT_MS }
    }

    fn fade_in_ms(&self) -> f64 {
        if self.reduced { 0.0 } else { FADE_IN_MS }
    }

    /// Whether to send `UseDoor` at `now_ms`; says yes once per request.
    /// A retry is dropped, and the trip ends with no notice, if your walk
    /// no longer ends (`dest`) on the door.
    pub fn take_request(&mut self, dest: Option<TilePos>, now_ms: f64) -> bool {
        if !self.send_at.is_some_and(|at| now_ms >= at) {
            return false;
        }
        self.send_at = None;
        if self.retried && dest != self.from {
            self.answer(Answer::Refused, now_ms);
            return false;
        }
        true
    }

    /// Follows a message from the server. Returns whether it shuts the
    /// door for good, so the notice must show.
    pub fn on_server(&mut self, msg: &ServerMsg, now_ms: f64) -> bool {
        match msg {
            ServerMsg::Welcome { .. } => self.answer(Answer::Entered, now_ms),
            ServerMsg::DoorRefused { .. } => self.barred = true,
            // Book ch. 19 (match guards): with a request still to go out,
            // a `Corrected` answers something else, such as a step.
            ServerMsg::Corrected { pos, .. } if self.waiting() && self.send_at.is_none() => {
                // Book ch. 6 (enums/match): each meaning is one arm.
                match self.refusal(*pos) {
                    Refusal::AskAgain => {
                        self.retried = true;
                        self.send_at = Some(now_ms + RETRY_AFTER_MS);
                    }
                    Refusal::GiveUp => {
                        self.answer(Answer::Refused, now_ms);
                        return true;
                    }
                }
            }
            _ => {}
        }
        false
    }

    /// What a refusal that puts you on `pos` means. The server gives no
    /// reason for "still walking", but it is the one left: a barred door
    /// says so first, and "not on a door" puts you on another tile.
    fn refusal(&self, pos: TilePos) -> Refusal {
        if !self.retried && !self.barred && self.from == Some(pos) {
            Refusal::AskAgain
        } else {
            Refusal::GiveUp
        }
    }

    /// The trip is answered at `now_ms`: nothing more is sent. Only the
    /// first answer counts.
    pub fn answer(&mut self, answer: Answer, now_ms: f64) {
        self.send_at = None;
        if self.answer.is_none() {
            self.answer = Some((answer, now_ms));
        }
    }

    /// Whether the request still waits for its answer.
    pub fn waiting(&self) -> bool {
        self.answer.is_none()
    }

    /// Whether messages from the server should wait before reaching the
    /// world: while the screen is still fading out, so a fast answer never
    /// shows the new room through a half-dark veil.
    pub fn holds_messages(&self, now_ms: f64) -> bool {
        now_ms < self.start_ms + self.fade_out_ms()
    }

    /// No answer for too long at `now_ms`: time to give up.
    pub fn timed_out(&self, now_ms: f64) -> bool {
        self.waiting() && now_ms >= self.start_ms + GIVE_UP_MS
    }

    /// When the fade in starts: once answered, and never before the fade
    /// out (or the cut) is over.
    fn fade_in_from(&self) -> Option<f64> {
        let shortest = if self.reduced { CUT_MS } else { FADE_OUT_MS };
        self.answer.map(|(_, at)| at.max(self.start_ms + shortest))
    }

    /// The veil at `now_ms`, or `None` once the trip is over.
    pub fn veil(&self, now_ms: f64) -> Option<Veil> {
        // Book ch. 19 (match guards): the fade in, if it has begun, decides;
        // otherwise the fade out (or the cut) does.
        match self.fade_in_from() {
            Some(from) if now_ms >= from => {
                let t = (now_ms - from) / self.fade_in_ms();
                // With no fade (`0 / 0` is NaN, `x / 0` infinite), the
                // `t < 1` test fails and the trip ends at once.
                (t < 1.0).then_some(Veil {
                    alpha: 1.0 - t,
                    panel: false,
                })
            }
            _ => {
                let out = self.fade_out_ms();
                let alpha = if out > 0.0 {
                    ((now_ms - self.start_ms) / out).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                Some(Veil {
                    alpha,
                    panel: self.waiting() && now_ms - self.start_ms >= PANEL_AFTER_MS,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::Lang;
    use lambdaria_shared::content::Track;
    use lambdaria_shared::map::{ARENA_JVM, ISLAND_JVM, STUDY_ROOM, maps, plaza};
    use lambdaria_shared::protocol::{PlayerId, RoomName};
    use lambdaria_shared::world::Barred;

    use super::*;

    fn tile(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    const DOOR: TilePos = TilePos { x: 10, y: 12 };

    /// A trip from `DOOR` whose request is due at once.
    fn start(to: RoomKind, now: f64, reduced: bool) -> DoorTrip {
        DoorTrip::start(to, Some(DOOR), now, now, reduced)
    }

    /// A trip started at 0 whose first request is out.
    fn asked() -> DoorTrip {
        let mut trip = start(RoomKind::StudyRoom, 0.0, false);
        assert!(trip.take_request(Some(DOOR), 0.0));
        trip
    }

    /// The same trip, refused at 200 because you were still walking.
    fn refused_mid_walk() -> DoorTrip {
        let mut trip = asked();
        assert!(!trip.on_server(&corrected(DOOR), 200.0), "no notice");
        trip
    }

    const RETRY_AT: f64 = 200.0 + RETRY_AFTER_MS;

    fn corrected(pos: TilePos) -> ServerMsg {
        ServerMsg::Corrected { pos, seq: 0 }
    }

    fn welcome() -> ServerMsg {
        ServerMsg::Welcome {
            you: PlayerId(1),
            room: RoomName {
                key: RoomKind::StudyRoom,
                n: 1,
                lang: Lang::En,
                place: None,
            },
            players: Vec::new(),
        }
    }

    #[test]
    fn a_door_refused_mid_walk_is_asked_again_and_opens() {
        let mut trip = refused_mid_walk();
        // Dark all through the wait.
        assert_eq!(trip.veil(RETRY_AT).unwrap().alpha, 1.0);
        assert!(!trip.take_request(Some(DOOR), RETRY_AT - 1.0), "too soon");
        assert!(trip.take_request(Some(DOOR), RETRY_AT));
        assert!(!trip.take_request(Some(DOOR), RETRY_AT + 1.0), "once");
        assert!(!trip.on_server(&welcome(), 500.0), "no notice");
        assert_eq!(trip.answer, Some((Answer::Entered, 500.0)));
        assert_eq!(trip.veil(500.0 + FADE_IN_MS), None);
    }

    #[test]
    fn a_second_refusal_gives_one_notice_and_no_third_request() {
        let mut trip = refused_mid_walk();
        assert!(trip.take_request(Some(DOOR), RETRY_AT));
        assert!(trip.on_server(&corrected(DOOR), 500.0), "the notice");
        assert!(!trip.on_server(&corrected(DOOR), 510.0), "only one");
        assert!(!trip.take_request(Some(DOOR), 4000.0));
        // A new trip has its own retry.
        let mut again = refused_mid_walk();
        assert!(again.take_request(Some(DOOR), RETRY_AT));
    }

    #[test]
    fn a_barred_door_gives_the_notice_at_once() {
        let mut trip = asked();
        let barred = ServerMsg::DoorRefused {
            reason: Barred::SignInToPlay,
        };
        assert!(!trip.on_server(&barred, 200.0));
        assert!(trip.on_server(&corrected(DOOR), 200.0));
        assert!(!trip.take_request(Some(DOOR), 4000.0), "no retry");
    }

    #[test]
    fn a_refusal_that_puts_you_elsewhere_gives_the_notice_at_once() {
        let mut trip = asked();
        assert!(trip.on_server(&corrected(tile(10, 13)), 200.0));
        assert!(!trip.take_request(Some(DOOR), 4000.0), "no retry");
    }

    #[test]
    fn a_retry_is_dropped_when_you_are_headed_elsewhere() {
        let mut trip = refused_mid_walk();
        // A correction during the wait moves you; it is no refusal.
        assert!(!trip.on_server(&corrected(tile(10, 13)), 300.0));
        assert!(!trip.take_request(Some(tile(10, 13)), RETRY_AT));
        assert!(!trip.take_request(Some(DOOR), 4000.0), "nor later");
        assert_eq!(trip.veil(RETRY_AT + FADE_IN_MS), None, "clear again");
    }

    #[test]
    fn a_welcome_or_giving_up_cancels_the_retry() {
        let mut trip = refused_mid_walk();
        assert!(!trip.on_server(&welcome(), 300.0));
        assert!(!trip.take_request(Some(DOOR), RETRY_AT));

        let mut trip = refused_mid_walk();
        assert!(trip.timed_out(GIVE_UP_MS));
        trip.answer(Answer::Refused, GIVE_UP_MS);
        assert!(!trip.take_request(Some(DOOR), GIVE_UP_MS));
    }

    #[test]
    fn refused_reason_is_the_notice_while_fresh() {
        let reason = ("2 masters to go".to_string(), 1_000.0);
        assert_eq!(
            notice_reason(Some(&reason), 1_200.0),
            Some("2 masters to go")
        );
        assert_eq!(
            notice_reason(Some(&reason), 1_000.0 + REASON_FRESH_MS),
            None
        );
        assert_eq!(notice_reason(None, 1_200.0), None);
    }

    #[test]
    fn only_linked_doors_lead_somewhere() {
        let plaza = plaza();
        assert_eq!(
            door_to(plaza, tile(10, 12), None),
            Some(RoomKind::StudyRoom)
        );
        assert_eq!(
            door_to(plaza, tile(29, 13), None),
            None,
            "the café is closed"
        );
        assert_eq!(
            door_to(plaza, tile(10, 13), None),
            None,
            "in front of the door"
        );
        let room = maps().get(STUDY_ROOM).unwrap();
        assert_eq!(door_to(room, tile(2, 7), None), Some(RoomKind::Plaza));
    }

    #[test]
    fn island_doors_lead_to_its_arena_and_back() {
        let jvm = IslandRef::new(Track::Java, "jvm").unwrap();
        let island = maps().get(ISLAND_JVM).unwrap();
        let arena = maps().get(ARENA_JVM).unwrap();
        assert_eq!(
            door_to(island, tile(23, 8), Some(&jvm)),
            Some(RoomKind::Arena)
        );
        assert_eq!(
            door_to(arena, tile(5, 8), Some(&jvm)),
            Some(RoomKind::Island)
        );
        // Without its island, an island's door leads nowhere.
        assert_eq!(door_to(island, tile(23, 8), None), None);
    }

    #[test]
    fn a_door_refused_again_is_a_new_notice() {
        let mut refusals = Refusals::default();
        assert_eq!(refusals.showing(0.0), None);
        refusals.add(1000.0);
        let first = refusals.showing(1000.0);
        assert!(first.is_some());
        assert_eq!(refusals.showing(999.0 + TOAST_MS), first);
        assert_eq!(refusals.showing(1000.0 + TOAST_MS), None);
        // After the notice is gone, and while the second one still shows.
        refusals.add(9000.0);
        let second = refusals.showing(9000.0);
        assert_ne!(second, first);
        refusals.add(9500.0);
        let third = refusals.showing(9500.0);
        assert!(third != second && third != first);
        // The last one's time counts from its own start.
        assert_eq!(refusals.showing(9400.0 + TOAST_MS), third);
    }

    #[test]
    fn a_tap_on_the_door_you_stand_on_asks_again() {
        let jvm = IslandRef::new(Track::Java, "jvm").unwrap();
        let island = maps().get(ISLAND_JVM).unwrap();
        let door = tile(23, 8);
        // Standing on the arena door after a refused try: the walk plan has
        // nothing to do there (`Click::Stay`), so the tap asks for the door.
        assert_eq!(
            crate::input::plan_tap(island, door, door, Some(door), &[], None),
            crate::input::Click::Stay
        );
        assert_eq!(
            door_on_tap(island, Some(door), door, true, Some(&jvm)),
            Some(RoomKind::Arena)
        );
        // Still walking there: the walk's end asks for it, not the tap.
        assert_eq!(
            door_on_tap(island, Some(door), door, false, Some(&jvm)),
            None
        );
        // A tap on the door from elsewhere is a plain walk there.
        assert_eq!(
            door_on_tap(island, Some(door), tile(23, 9), true, Some(&jvm)),
            None
        );
        // Standing on a tile with no door, or tapping off the map.
        assert_eq!(
            door_on_tap(island, Some(tile(23, 9)), tile(23, 9), true, Some(&jvm)),
            None
        );
        assert_eq!(door_on_tap(island, None, door, true, Some(&jvm)), None);
    }

    #[test]
    fn fades_out_waits_then_fades_in() {
        let mut trip = start(RoomKind::StudyRoom, 1000.0, false);
        let veil = |trip: &DoorTrip, now: f64| trip.veil(now).unwrap();
        assert_eq!(veil(&trip, 1000.0).alpha, 0.0);
        assert!((veil(&trip, 1090.0).alpha - 0.5).abs() < 1e-9);
        assert_eq!(veil(&trip, 1180.0).alpha, 1.0);
        assert!(trip.holds_messages(1100.0) && !trip.holds_messages(1180.0));
        // No panel for a quick answer, then the panel while it waits.
        assert!(!veil(&trip, 1399.0).panel);
        assert!(veil(&trip, 1400.0).panel);
        trip.answer(Answer::Entered, 1500.0);
        let v = veil(&trip, 1500.0);
        assert_eq!((v.alpha, v.panel), (1.0, false));
        assert!((veil(&trip, 1610.0).alpha - 0.5).abs() < 1e-9);
        assert_eq!(trip.veil(1720.0), None, "over");
        // A later answer changes nothing.
        trip.answer(Answer::Refused, 1600.0);
        assert_eq!(trip.veil(1720.0), None);
    }

    #[test]
    fn a_fast_answer_still_waits_for_the_dark() {
        let mut trip = start(RoomKind::StudyRoom, 0.0, false);
        trip.answer(Answer::Entered, 50.0);
        assert!(trip.holds_messages(50.0), "the new room waits");
        assert!((trip.veil(90.0).unwrap().alpha - 0.5).abs() < 1e-9);
        assert_eq!(trip.veil(FADE_OUT_MS).unwrap().alpha, 1.0);
        assert_eq!(trip.veil(FADE_OUT_MS + FADE_IN_MS), None);
    }

    #[test]
    fn reduced_motion_cuts() {
        let mut trip = start(RoomKind::Plaza, 0.0, true);
        assert_eq!(trip.veil(0.0).unwrap().alpha, 1.0, "dark at once");
        assert!(!trip.holds_messages(0.0));
        trip.answer(Answer::Entered, 10.0);
        assert_eq!(trip.veil(CUT_MS - 1.0).unwrap().alpha, 1.0, "dark a while");
        assert_eq!(trip.veil(CUT_MS), None, "then clear at once");
    }

    #[test]
    fn gives_up_without_an_answer() {
        let trip = start(RoomKind::StudyRoom, 0.0, false);
        assert!(!trip.timed_out(GIVE_UP_MS - 1.0));
        assert!(trip.timed_out(GIVE_UP_MS));
    }
}
