//! A list of the panel, with what stands in its place while it loads, when
//! it failed and when it is empty: the same for the queue, the held reports,
//! the history and the team.

use leptos::prelude::*;

use super::{ModState, News};
use crate::i18n::Lang;
use crate::i18n::panel::t;
use crate::mod_common::ModError;
use crate::moderation::{Desk, Pages, Row, Shown};
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, EmptyState, Mark};

/// The Fluent keys of what one list says of itself.
#[derive(Clone, Copy)]
pub struct Texts {
    pub empty: &'static str,
    pub empty_icon: Icon,
    pub failed: &'static str,
    pub failed_icon: Icon,
    /// A refresh failed, and the rows shown may be old.
    pub stale: &'static str,
}

/// The part that scrolls, and under it the line that says that the list may
/// be old. `children` draws the rows, when there are any.
// Book ch. 10 (generics): `T` is a report, an entry of the history or a
// moderator. Book ch. 20 (function pointers): `pages` only says which list of
// the desk this is, and a plain function is enough for that.
#[component]
pub fn Listing<T>(
    lang: RwSignal<Lang>,
    state: ModState,
    pages: fn(&Desk) -> &Pages<T>,
    texts: Texts,
    refresh: Callback<()>,
    /// "Show 30 more", for a list that has pages.
    #[prop(optional)]
    more: Option<Callback<()>>,
    /// Offers "Try again" beside the old rows, where no "Refresh" does.
    #[prop(optional)]
    again: bool,
    /// Says under the rows that the next ones did not come, and offers "Try
    /// again" there.
    #[prop(optional)]
    more_again: bool,
    /// What stands over the list, whatever it shows.
    #[prop(optional)]
    top: Option<AnyView>,
    children: ChildrenFn,
) -> impl IntoView
where
    T: Row + 'static,
{
    let desk = state.desk;
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    // Book ch. 13 (closures): a memo runs its closure again when the desk
    // changes, but tells its readers only when the result is another one. A
    // refresh with the same rows draws nothing, and the page keeps its place.
    let shown = Memo::new(move |_| desk.with(|desk| pages(desk).shown()));
    let has_more = Memo::new(move |_| desk.with(|desk| pages(desk).has_more()));
    let more_failed = Memo::new(move |_| more_again && desk.with(|desk| pages(desk).more_failed()));
    // The rows are not old when only the next ones are missing.
    let stale = Memo::new(move |_| desk.with(|desk| pages(desk).stale()) && !more_failed.get());
    let why = Memo::new(move |_| desk.with(|desk| pages(desk).why()));
    let refreshing = Signal::derive(move || desk.with(|desk| pages(desk).refreshing()));
    let loading_more = Signal::derive(move || desk.with(|desk| pages(desk).loading_more()));
    let more_label = Signal::derive(move || {
        let key = if more_failed.get() {
            "lessons-retry"
        } else {
            "mod-queue-more"
        };
        t(lang.get(), key)
    });
    // Not a failure that another try could mend.
    let refused = move || why.get() == Some(ModError::OwnerOnly);

    let instead = move || {
        let (mark, key) = match shown.get() {
            Shown::Loading => (Mark::Loading, "account-hidden-loading"),
            Shown::Failed if refused() => (Mark::Icon(Icon::Warn), ModError::OwnerOnly.key()),
            Shown::Failed => (Mark::Icon(texts.failed_icon), texts.failed),
            Shown::Empty => (Mark::Icon(texts.empty_icon), texts.empty),
            Shown::Rows => return None,
        };
        Some(view! { <EmptyState mark=mark>{t(lang.get(), key)}</EmptyState> })
    };
    let content = move || match shown.get() {
        Shown::Loading => ().into_any(),
        Shown::Failed => (!refused())
            .then(|| {
                view! {
                    <div class="mod-again">
                        <Button label=label("lessons-retry") icon=Icon::Again on_press=refresh />
                    </div>
                }
            })
            .into_any(),
        Shown::Empty => view! {
            <div class="mod-again">
                <Button label=label("mod-refresh") icon=Icon::Again busy=refreshing
                    on_press=refresh />
            </div>
        }
        .into_any(),
        Shown::Rows => view! {
            {children()}
            <div role="status">
                {move || more_failed.get().then(|| view! {
                    <News icon=Icon::Offline bad=true id=None text=t(lang.get(), texts.failed) />
                })}
            </div>
            {move || more.filter(|_| has_more.get()).map(|more| view! {
                <div class="mod-more">
                    // One button for both, so it keeps the focus when a try
                    // fails.
                    <Button label=more_label busy=loading_more on_press=more>
                        {move || more_failed.get().then(|| view! { <Glyph icon=Icon::Again /> })}
                    </Button>
                </div>
            })}
        }
        .into_any(),
    };
    view! {
        <div class="ui-scroll report-body">
            {top}
            // Always on the page: a screen reader reads a change inside a
            // status, not a status that has just come.
            <div role="status">{instead}</div>
            {content}
        </div>
        <p class="mod-stale" role="status">
            {move || stale.get().then(|| view! {
                <Glyph icon=Icon::Warn />
                <span>{t(lang.get(), texts.stale)}</span>
            })}
        </p>
        // The empty list has its "Refresh".
        {move || (again && stale.get() && shown.get() == Shown::Rows).then(|| view! {
            <div class="mod-again">
                <Button label=label("lessons-retry") icon=Icon::Again busy=refreshing
                    on_press=refresh />
            </div>
        })}
    }
}
