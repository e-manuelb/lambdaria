//! The menu of a chat line (M2 Task 17, redrawn in M4.6 Task 6): the "⋯"
//! button on each line from another player opens it. Beside the line on a
//! wide screen, at the bottom on a phone: Mute, Block and Report message; a
//! guest only mutes, for this visit, and is shown the way to sign in.
//!
//! It offers what the player's card offers ([`card_model`]), with the
//! report about the message.
//!
//! [`card_model`]: super::player_card::card_model

use leptos::html::Div;
use leptos::prelude::*;

pub use super::player_card::card_model as menu_model;
use super::player_card::{Action, CardModel, place_pop};
use crate::i18n::{Lang, t_text};
use crate::ui::MenuLine;
use crate::ui::parts::{Button, Panel};
use crate::ui::sanction::guest_text;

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
    let name = StoredValue::new(line.name);
    let with_name =
        move |key: &'static str| name.with_value(|n| t_text(lang.get(), key, &[("name", n)]));
    let body = move || {
        let m = model.get();
        // Book ch. 13 (iterators and closures): each action becomes a button;
        // the closure moved into it keeps its own copy of the action.
        let actions = m
            .actions
            .into_iter()
            .map(|action| {
                view! {
                    <Button label=Signal::derive(move || with_name(action.key(true)))
                        kind=action.kind() icon=action.icon()
                        on_press=Callback::new(move |()| on_action.run(action)) />
                }
            })
            .collect_view();
        let sign_in = m.sign_in.then(|| {
            view! {
                <p>{move || guest_text(lang.get(), "guest-card-note")}</p>
                <Button label=Signal::derive(move || guest_text(lang.get(), "chat-guest-sign-in"))
                    on_press=on_sign_in />
            }
        });
        view! { {actions} {sign_in} }
    };
    view! {
        <div class="msg-menu" class:sheet=!wide role="dialog"
            aria-label=move || with_name("chat-message-actions") node_ref=node
            style=wide.then_some("visibility:hidden")>
            <Panel>{body}</Panel>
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
