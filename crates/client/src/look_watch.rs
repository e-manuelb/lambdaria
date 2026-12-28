//! Who hears how a player looks (M5 Task 2): the room says it in `Welcome` and
//! in `LookChanged`, the scene draws the character, and here the editor of the
//! profile and the open player card follow.

use lambdaria_shared::protocol::{Look, PlayerId, ServerMsg};
use leptos::prelude::*;

use crate::look_edit::LookEdit;

/// The editor and the card, as the room's messages reach them.
// Book ch. 4 (ownership): each field is a `Copy` handle to a value kept
// elsewhere, so every closure of the app can have its own `LookWatch`.
#[derive(Debug, Clone, Copy)]
pub struct LookWatch {
    /// Who the server says this player is.
    me: StoredValue<Option<PlayerId>>,
    editor: RwSignal<LookEdit>,
    /// Whose card was opened last, and the look it shows.
    card: StoredValue<Option<(PlayerId, RwSignal<Look>)>>,
}

impl LookWatch {
    /// For the editor of the profile.
    pub fn new(editor: RwSignal<LookEdit>) -> LookWatch {
        LookWatch {
            me: StoredValue::new(None),
            editor,
            card: StoredValue::new(None),
        }
    }

    /// The card of `id` opens: the look it shows, and goes on showing.
    pub fn open_card(self, id: PlayerId, look: Look) -> RwSignal<Look> {
        let shown = RwSignal::new(look);
        self.card.set_value(Some((id, shown)));
        shown
    }

    /// A message of the room, which may say how somebody looks.
    pub fn on_room(self, msg: &ServerMsg) {
        match msg {
            // The look the server has is where the editor starts.
            ServerMsg::Welcome { you, players, .. } => {
                self.me.set_value(Some(*you));
                if let Some(me) = players.iter().find(|player| player.id == *you) {
                    self.editor.update(|edit| edit.follow(me.look));
                }
            }
            ServerMsg::LookChanged { id, look } => {
                if self.me.get_value() == Some(*id) {
                    self.editor.update(|edit| edit.follow(*look));
                }
                if let Some((_, shown)) = self.card.get_value().filter(|(who, _)| who == id) {
                    // `try_`: the card may be closed, and its signal gone.
                    shown.try_set(*look);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{PlayerView, RoomKind, RoomName, TilePos};

    use super::*;
    use crate::css;

    const ANA: PlayerId = PlayerId(1);
    const BIA: PlayerId = PlayerId(2);

    /// A look told by its shirt.
    fn look(shirt: u8) -> Look {
        Look {
            hair: 0,
            hair_color: 0,
            skin: 0,
            shirt,
            cap: false,
            glasses: false,
            beard: false,
        }
    }

    /// Ana comes into a room where Bia is, whose shirt is number 7.
    fn welcome(shirt: u8) -> ServerMsg {
        let player = |id: PlayerId, shirt| PlayerView {
            id,
            name: "Lia".to_string(),
            look: look(shirt),
            pos: TilePos { x: 1, y: 1 },
            seat: None,
            studying: None,
        };
        ServerMsg::Welcome {
            you: ANA,
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: lambdaria_shared::Lang::En,
                place: None,
            },
            players: vec![player(BIA, 7), player(ANA, shirt)],
        }
    }

    fn changed(id: PlayerId, shirt: u8) -> ServerMsg {
        ServerMsg::LookChanged {
            id,
            look: look(shirt),
        }
    }

    fn watch() -> (LookWatch, RwSignal<LookEdit>) {
        let editor = RwSignal::new(LookEdit::new(look(0), false));
        (LookWatch::new(editor), editor)
    }

    #[test]
    fn the_editor_follows_the_look_of_the_account() {
        let owner = Owner::new();
        owner.set();
        let (looks, editor) = watch();
        let draft = || editor.with_untracked(LookEdit::draft);
        // Nobody knows who this player is yet.
        looks.on_room(&changed(ANA, 3));
        assert_eq!(draft(), look(0));
        looks.on_room(&welcome(4));
        assert_eq!(draft(), look(4));
        // It is the saved one: a choice after it can be saved or taken back.
        editor.update(|edit| edit.choose(|look| look.cap = true));
        assert!(editor.with_untracked(LookEdit::dirty));
        editor.update(LookEdit::cancel);
        assert_eq!(draft(), look(4));
        looks.on_room(&changed(ANA, 5));
        assert_eq!(draft(), look(5));
        looks.on_room(&changed(BIA, 6));
        assert_eq!(draft(), look(5), "that is somebody else");
    }

    #[test]
    fn the_open_card_follows_its_player() {
        let owner = Owner::new();
        owner.set();
        let (looks, editor) = watch();
        looks.on_room(&welcome(4));
        // Book ch. 15 (`Drop`): what a card made goes away with its owner.
        let window = Owner::new();
        let shown = window.with(|| looks.open_card(BIA, look(7)));
        assert_eq!(shown.get_untracked(), look(7));
        looks.on_room(&changed(ANA, 5));
        assert_eq!(shown.get_untracked(), look(7), "that is somebody else");
        looks.on_room(&changed(BIA, 2));
        assert_eq!(shown.get_untracked(), look(2));
        assert_eq!(editor.with_untracked(LookEdit::draft), look(5));
        // The card closed: nothing to change, and nothing goes wrong.
        window.cleanup();
        looks.on_room(&changed(BIA, 3));
        assert_eq!(shown.try_get_untracked(), None);
    }

    /// The app hands every message of the room over, and the card its look.
    #[test]
    fn the_app_and_the_card_use_it() {
        let app = css::code("src/app.rs");
        for line in [
            "let look_watch = LookWatch::new(profile_state.look);",
            "let on_room = move |msg: ServerMsg| {\n        look_watch.on_room(&msg);\n",
            "let look = look_watch.open_card(id, picked.look);",
            "portrait=portrait look=look ",
        ] {
            assert!(app.contains(line), "{line}");
        }
        // The portrait is drawn in an effect, which reads the look each time.
        let card = css::code("src/ui/player_card.rs");
        let (_, card) = card.split_once("fn PlayerCard(").expect("the card");
        let (_, effect) = card
            .split_once("Effect::new(move |_| {")
            .expect("an effect");
        let (effect, _) = effect.split_once("\n    });").expect("its end");
        assert!(
            effect.contains("portrait(") && effect.contains("&look.get(),"),
            "{effect}"
        );
    }
}
