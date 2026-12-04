//! The menu of a chat line (M2 Task 17): the "⋯" button on each line from
//! another player opens it, as in the approved reference `chat-ui.html`
//! (`?menu=`) and, for a guest, `accounts-extra.html`
//! (`?chatState=guest&menu=`). Beside the line on a wide screen, a sheet at
//! the bottom on a phone: Mute, Block and Report message; a guest only
//! mutes, for this visit, and is shown the way to sign in.
//!
//! It offers what the player's card offers ([`card_model`]), with the
//! report about the message.

use leptos::html::Div;
use leptos::prelude::*;

pub use super::player_card::card_model as menu_model;
use super::player_card::{Action, Actions, CardModel, GuestNote, place_pop};
use crate::i18n::{Lang, t_text};
use crate::ui::MenuLine;

/// The menu of one chat line.
#[component]
pub fn MessageMenu(
    lang: RwSignal<Lang>,
    line: MenuLine,
    model: Signal<CardModel>,
    wide: bool,
    on_action: Callback<Action>,
    on_sign_in: Callback<()>,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    place_pop(node, line.anchor, wide);
    let name = line.name;
    let label = {
        let name = name.clone();
        move || t_text(lang.get(), "chat-message-actions", &[("name", &name)])
    };
    let body = move || {
        let m = model.get();
        view! {
            <Actions lang=lang name=name.clone() actions=m.actions menu=true on_action=on_action />
            {m.sign_in.then(|| view! { <GuestNote lang=lang on_sign_in=on_sign_in /> })}
        }
    };
    view! {
        <div class="pop menu" class:sheetpop=!wide role="dialog" aria-label=label node_ref=node
            style=wide.then_some("visibility:hidden")>
            {body}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety::Standing;
    use crate::ui::player_card::Action;

    #[test]
    fn menu_offers_mute_block_and_report_message() {
        let menu = menu_model(false, Standing::Heard);
        let keys: Vec<_> = menu.actions.iter().map(|a| a.key(true)).collect();
        assert_eq!(
            keys,
            vec!["action-mute", "action-block", "action-report-message"]
        );
        let guest = menu_model(true, Standing::Heard);
        assert_eq!(guest.actions, vec![Action::MuteVisit]);
        assert!(guest.sign_in);
    }
}
