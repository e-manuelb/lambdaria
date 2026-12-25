//! "My reports" (M9 Task 14), in the place of the profile: what the player
//! reported and what came of it. It never says which sanction somebody got
//! nor who decided. The rules are in `my_reports.rs`.

use lambdaria_shared::content::IslandRef;
use lambdaria_shared::moderation::{DISMISSED_REPORT_DAYS, OwnReport, ReportOutcome};
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::{self, api_base};
use crate::chat_wait::LocalTime;
use crate::i18n::{Lang, t, t_text, t_with};
use crate::moderation::{ModError, day_text, place_text};
use crate::my_reports::{MyReports, Rows};
use crate::net::SERVER_URL;
use crate::ui::chat::{local_time, unix_now};
use crate::ui::entry::Notice;
use crate::ui::icon::{Glyph, Icon};
use crate::ui::parts::{Button, Chip, EmptyState, Mark, Panel, TitleBar, Tone};
use crate::ui::report::category_key;

/// The player's reports. The app keeps them, for the mark on the account
/// button and for the answers that come after the window is gone.
#[derive(Clone, Copy)]
pub struct ReportsState {
    pub reports: RwSignal<MyReports>,
}

impl ReportsState {
    pub fn new() -> ReportsState {
        ReportsState {
            reports: RwSignal::new(MyReports::default()),
        }
    }

    /// The number of the mark.
    pub fn news(self) -> u32 {
        self.reports.with(MyReports::news)
    }

    /// Goes back to the profile. Says whether the list was open.
    pub fn close(self) -> bool {
        let open = self
            .reports
            .try_with_untracked(MyReports::is_open)
            .unwrap_or(false);
        if open {
            self.reports.update(MyReports::close);
        }
        open
    }

    /// Opens the list and asks for it; once it shows, tells the server which
    /// answers were read. `on_news` then reads `/me` again. Both callbacks
    /// belong to the app, which outlives this window.
    pub fn load(self, on_leave: Callback<Notice>, on_news: Callback<()>) {
        let Some(n) = self.reports.try_update(MyReports::open) else {
            return;
        };
        spawn_local(async move {
            let base = api_base(SERVER_URL);
            let answer = api::get_own_reports(&base).await;
            if answer == Err(ModError::SignedOut) {
                return on_leave.run(Notice::Expired);
            }
            let shown = self.reports.try_update(|mine| mine.came(n, answer));
            let Some(ids) = shown.flatten() else {
                return;
            };
            let done = api::mark_reports_seen(&base, ids).await.is_ok();
            if self.reports.try_update(|mine| mine.seen(n, done)) == Some(true) {
                on_news.run(());
            }
        });
    }
}

/// The entry in the "You" tab, with how many answers are new.
pub fn reports_entry(
    lang: RwSignal<Lang>,
    news: Signal<u32>,
    on_open: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="mod-entry prof-reports-entry">
            <Button label=Signal::derive(move || t(lang.get(), "my-reports-open"))
                icon=Icon::Flag on_press=on_open />
            {move || {
                let n = news.get();
                (n > 0).then(|| {
                    let text = t_with(lang.get(), "my-reports-new", &[("n", i64::from(n))]);
                    view! { <Chip><Glyph icon=Icon::Info /> {text}</Chip> }
                })
            }}
        </div>
    }
}

/// The screen.
#[component]
pub fn Reports(
    lang: RwSignal<Lang>,
    state: ReportsState,
    /// An island's name, once the outline is here.
    island_name: Callback<IslandRef, Option<String>>,
    on_leave: Callback<Notice>,
    on_news: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    // However this goes away (its buttons, Escape, the whole profile), an
    // answer that comes later was not read here.
    on_cleanup(move || {
        state.close();
    });
    let label = move |key: &'static str| Signal::derive(move || t(lang.get(), key));
    // Book ch. 13 (closures): the memo tells its readers only when the rows
    // changed, so a new count on the mark does not draw the list again.
    let rows = Memo::new(move |_| state.reports.with(|mine| mine.rows().clone()));
    let region = NodeRef::<html::Div>::new();
    let retry = Callback::new(move |()| {
        // The button goes away with the failure: the focus stays here.
        if let Some(region) = region.get_untracked() {
            let _ = region.focus();
        }
        state.load(on_leave, on_news);
    });
    let list = move || {
        let Rows::Loaded(rows) = rows.get() else {
            return None;
        };
        let cards: Vec<_> = rows
            .into_iter()
            .map(|row| {
                let name = |island: &IslandRef| island_name.run(island.clone());
                report_card(lang.get(), row, unix_now(), local_time, name)
            })
            .collect();
        Some(view! { <ul class="mod-rows">{cards}</ul> })
    };
    view! {
        <TitleBar title=label("my-reports-title") icon=Icon::Flag id="prof-title"
            close_label=label("dialog-close") on_close=on_close />
        // It scrolls, so the keyboard has to reach it.
        <div class="prof-reports" role="region" aria-labelledby="prof-title" tabindex="0"
            node_ref=region>
            <p class="prof-note">{move || days_text(lang.get(), "my-reports-intro")}</p>
            // The region stays, so what replaces "Loading" is read aloud.
            <div role="status">{move || rows.with(|rows| note(lang, rows, retry))}</div>
            {list}
        </div>
        <div class="prof-ask-row">
            <Button label=label("my-reports-back") icon=Icon::Back
                on_press=Callback::new(move |()| {
                    state.close();
                }) />
        </div>
    }
}

/// A text that says how long the server keeps an answered report.
fn days_text(lang: Lang, key: &str) -> String {
    t_with(lang, key, &[("days", i64::from(DISMISSED_REPORT_DAYS))])
}

/// What stands in the place of the list, when there is none.
fn note(lang: RwSignal<Lang>, rows: &Rows, retry: Callback<()>) -> Option<AnyView> {
    let text = move |key: &'static str| move || t(lang.get(), key);
    let view = match rows {
        Rows::Loading => view! {
            <EmptyState mark=Mark::Loading><p>{text("account-hidden-loading")}</p></EmptyState>
        }
        .into_any(),
        Rows::Loaded(rows) if rows.is_empty() => view! {
            <EmptyState mark=Mark::Icon(Icon::Flag)>
                <p>{move || days_text(lang.get(), "my-reports-empty")}</p>
            </EmptyState>
        }
        .into_any(),
        Rows::Loaded(_) => return None,
        // Another try would not open it.
        Rows::Failed(ModError::Banned) => view! {
            <EmptyState mark=Mark::Icon(Icon::Lock)>
                <p>{text("my-reports-banned")}</p>
            </EmptyState>
        }
        .into_any(),
        Rows::Failed(_) => view! {
            <EmptyState mark=Mark::Icon(Icon::Offline)>
                <p>{text("my-reports-failed")}</p>
            </EmptyState>
            <div class="mod-again">
                <Button label=Signal::derive(move || t(lang.get(), "lessons-retry"))
                    icon=Icon::Again on_press=retry />
            </div>
        }
        .into_any(),
    };
    Some(view)
}

/// How a report ended, or that it did not yet: a mark, an icon and words.
fn outcome_look(outcome: ReportOutcome) -> (Tone, Icon, &'static str) {
    match outcome {
        ReportOutcome::Open => (Tone::Plain, Icon::Hourglass, "my-reports-state-open"),
        ReportOutcome::Acted => (Tone::Good, Icon::Check, "my-reports-state-acted"),
        ReportOutcome::NotActed => (Tone::Plain, Icon::Info, "my-reports-state-not-acted"),
    }
}

fn report_card(
    lang: Lang,
    report: OwnReport,
    now: u64,
    clock: impl Fn(u64) -> LocalTime,
    island_name: impl Fn(&IslandRef) -> Option<String>,
) -> AnyView {
    // Without a category, where it was made tells one report from another.
    let what = match report.category {
        Some(category) => t(lang, category_key(category)),
        None => place_text(lang, &report.place, island_name),
    };
    let day = day_text(lang, report.reported_at, now, clock);
    let (tone, icon, key) = outcome_look(report.outcome);
    let title = t_text(
        lang,
        "my-reports-item",
        &[("category", &what), ("date", &day)],
    );
    let new = report.new.then(|| {
        view! { <Chip>{t(lang, "my-reports-new-mark")}</Chip> }
    });
    let details = report.details.filter(|text| !text.trim().is_empty());
    view! {
        <li class="mod-item">
            <Panel>
                <div class="mod-about">
                    <p><b>{title}</b></p>
                    {details.map(|text| view! { <p class="mod-words">{text}</p> })}
                </div>
                <div class="mod-acts">
                    {new}
                    <Chip tone=tone><Glyph icon=icon /> {t(lang, key)}</Chip>
                </div>
            </Panel>
        </li>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::moderation::ReportCategory;

    use super::*;
    use crate::chat_wait::tests::clock_from;
    use crate::my_reports::tests::report;

    #[test]
    fn a_report_says_what_came_of_it_and_no_more() {
        let html = |outcome| {
            let clock = clock_from((2026, 12, 20));
            report_card(Lang::En, report(9, outcome), 0, clock, |_| None).to_html()
        };
        for (outcome, text) in [
            (ReportOutcome::Open, "being reviewed"),
            (ReportOutcome::Acted, "we took action"),
            (ReportOutcome::NotActed, "no broken rule"),
        ] {
            let html = html(outcome);
            assert!(html.contains(text) && html.contains("<svg"), "{html}");
            assert!(html.contains("Dec\u{a0}20"), "{html}");
            assert!(html.contains("Ele insiste."), "{html}");
        }
        // What the player wrote is text, never a part of the page.
        let odd = OwnReport {
            details: Some("<b>x".to_string()),
            ..report(9, ReportOutcome::Open)
        };
        let clock = clock_from((2026, 12, 20));
        let html = report_card(Lang::En, odd, 0, clock, |_| None).to_html();
        assert!(!html.contains("<b>x"), "{html}");
    }

    #[test]
    fn a_report_says_its_category_and_whether_its_answer_is_new() {
        let html = |lang, row: OwnReport| {
            report_card(lang, row, 0, clock_from((2026, 12, 20)), |_| None).to_html()
        };
        for (lang, title, new) in [
            (Lang::Pt, "Spam ou propaganda\u{a0}· 20/12", ">novo<"),
            (Lang::En, "Spam or advertising\u{a0}· Dec\u{a0}20", ">new<"),
        ] {
            let row = |new| OwnReport {
                category: Some(ReportCategory::Spam),
                new,
                ..report(9, ReportOutcome::Acted)
            };
            let page = html(lang, row(true));
            assert!(page.contains(title), "{page}");
            assert!(page.contains(new), "{page}");
            let page = html(lang, row(false));
            assert!(page.contains(title), "{page}");
            assert!(!page.contains(new), "{page}");
        }
        // From before there were categories: where it was made.
        let old = report(9, ReportOutcome::NotActed);
        let place = place_text(Lang::En, &old.place, |_| None);
        let page = html(Lang::En, old);
        assert!(
            page.contains(&format!("{place}\u{a0}· Dec\u{a0}20")),
            "{page}"
        );
    }

    #[test]
    fn the_reports_say_why_there_are_none() {
        let owner = Owner::new();
        owner.set();
        let html = |lang, rows: Rows| {
            note(RwSignal::new(lang), &rows, Callback::new(|()| ()))
                .map(|view| view.to_html())
                .unwrap_or_default()
        };
        for (rows, pt, en, again) in [
            (Rows::Loading, "Carregando", "Loading", false),
            (
                Rows::Loaded(Vec::new()),
                "nos últimos 30 dias",
                "in the last 30 days",
                false,
            ),
            (
                Rows::Failed(ModError::Offline),
                "Não deu para carregar",
                "Could not load your reports.",
                true,
            ),
            (Rows::Failed(ModError::Banned), "banida", "is banned", false),
        ] {
            let pt_html = html(Lang::Pt, rows.clone());
            assert!(pt_html.contains(pt), "{pt}: {pt_html}");
            let en_html = html(Lang::En, rows);
            assert!(en_html.contains(en), "{en}: {en_html}");
            assert_eq!(en_html.contains("<button"), again, "{en}");
        }
        let one = Rows::Loaded(vec![report(9, ReportOutcome::Open)]);
        assert_eq!(html(Lang::En, one), "", "the list speaks for itself");
    }

    #[test]
    fn the_entry_says_how_many_answers_are_new() {
        let owner = Owner::new();
        owner.set();
        let html = |news: u32| {
            let lang = RwSignal::new(Lang::En);
            let news = Signal::derive(move || news);
            reports_entry(lang, news, Callback::new(|()| ())).to_html()
        };
        assert!(html(0).contains("My reports"), "{}", html(0));
        assert!(!html(0).contains("new answer"), "{}", html(0));
        assert!(html(2).contains("2 with a new answer"), "{}", html(2));
    }
}
