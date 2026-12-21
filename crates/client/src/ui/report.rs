//! The report dialog (M2 Task 17), as in the approved reference
//! `chat-ui.html` (`?report=message` and `?report=player`): a window in the
//! middle on a wide screen, a sheet at the bottom on a phone, over a dark
//! veil. It quotes the message (or says who is reported), has an optional
//! details field (up to 300 characters), "Also mute" ticked by default and
//! the note that moderators see the message and the ones before it.
//!
//! [`ReportForm`] holds what the player filled in, as plain Rust tested on
//! the host. The server checks the report again (ADR 027).

use lambdaria_shared::chat::MessageId;
use lambdaria_shared::protocol::{ClientMsg, PlayerId};
use lambdaria_shared::report::{MAX_REPORT_DETAILS_CHARS, ReportDetails};
use leptos::prelude::*;

use crate::i18n::{Lang, t, t_text, t_with};
use crate::ui::CheckIcon;
use crate::ui::player_card::{CLOSE_ICON, Icon};

/// A message quoted in the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quoted {
    pub msg: MessageId,
    pub text: String,
    /// When it was said (unix seconds), for "2 min ago".
    pub at: u64,
}

/// Who is reported, and maybe which of their messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportTarget {
    pub id: PlayerId,
    pub name: String,
    /// `None` when the report is about the player (from their card).
    pub msg: Option<Quoted>,
    /// The repository link their card shows (M4.5 Task 11), so the report
    /// covers it too: it goes first in the details the moderators read.
    pub repo: Option<String>,
}

/// The dialog's fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportForm {
    pub target: ReportTarget,
    details: String,
    /// "Also mute": ticked when the dialog opens.
    pub also_mute: bool,
}

impl ReportForm {
    pub fn new(target: ReportTarget) -> ReportForm {
        ReportForm {
            target,
            details: String::new(),
            also_mute: true,
        }
    }

    /// The player typed `raw` in the details field. Kept to the first
    /// [`MAX_REPORT_DETAILS_CHARS`] characters, the server's own limit.
    pub fn set_details(&mut self, raw: &str) {
        // Book ch. 8 (strings): `chars` walks characters, not bytes, so
        // the cut never splits a multi-byte character.
        self.details = raw.chars().take(MAX_REPORT_DETAILS_CHARS).collect();
    }

    /// The details as kept (what the field shows).
    pub fn details(&self) -> &str {
        &self.details
    }

    /// The report to send: the details cleaned as the server will clean
    /// them, or none when blank.
    pub fn message(&self) -> ClientMsg {
        // Book ch. 6 (match on `Option`): with a repository, its link
        // leads the details; the whole stays within the server's limit,
        // so what the player typed is cut first, never the link.
        let raw = match &self.target.repo {
            Some(url) => format!("{url} {}", self.details),
            None => self.details.clone(),
        };
        let raw: String = raw.chars().take(MAX_REPORT_DETAILS_CHARS).collect();
        let details = ReportDetails::parse(&raw)
            .ok()
            .flatten()
            .map(|d| d.as_str().to_string());
        ClientMsg::Report {
            id: self.target.id,
            msg: self.target.msg.as_ref().map(|q| q.msg),
            details,
            also_mute: self.also_mute,
        }
    }
}

/// Whole minutes since `at`, for the quote's "2 min ago", or `None` under
/// a minute (a line just said needs no age).
pub fn minutes_ago(at: u64, now: u64) -> Option<u64> {
    let minutes = now.saturating_sub(at) / 60;
    (minutes > 0).then_some(minutes)
}

/// The report dialog, over a dark veil, while `form` holds a report.
/// `now` is the unix time, for the quote's age.
#[component]
pub fn ReportDialog(
    lang: RwSignal<Lang>,
    form: RwSignal<Option<ReportForm>>,
    wide: bool,
    now: u64,
    on_send: Callback<ReportForm>,
) -> impl IntoView {
    let close = move || form.set(None);
    // Read once: who and what is reported does not change while it is open.
    let Some(target) = form.with_untracked(|f| f.as_ref().map(|f| f.target.clone())) else {
        return ().into_any();
    };
    let name = target.name.clone();
    let title = {
        let name = name.clone();
        let is_message = target.msg.is_some();
        move || {
            if is_message {
                t(lang.get(), "report-title-message")
            } else {
                t_text(lang.get(), "report-title-player", &[("name", &name)])
            }
        }
    };
    // Book ch. 6 (`Option` and `match`): a quote for a message, the lead
    // sentence for a player.
    let lead = match target.msg {
        Some(quote) => {
            let ago = minutes_ago(quote.at, now).map(|minutes| {
                let count = i64::try_from(minutes).unwrap_or(i64::MAX);
                view! {
                    " "
                    <span class="ago">
                        {move || t_with(lang.get(), "time-minutes-ago", &[("count", count)])}
                    </span>
                }
            });
            view! {
                <blockquote class="quote">
                    <b>{name.clone()}</b>
                    {ago}
                    <span class="qt">{quote.text}</span>
                </blockquote>
            }
            .into_any()
        }
        None => {
            let name = name.clone();
            view! {
                <p class="sub">
                    {move || t_text(lang.get(), "report-player-lead", &[("name", &name)])}
                </p>
            }
            .into_any()
        }
    };
    let details = move || {
        form.with(|f| {
            f.as_ref()
                .map(|f| f.details().to_string())
                .unwrap_or_default()
        })
    };
    let also_mute = move || form.with(|f| f.as_ref().is_some_and(|f| f.also_mute));
    let send = move |_| {
        if let Some(f) = form.get_untracked() {
            on_send.run(f);
        }
    };
    let mute_name = name.clone();
    view! {
        <div class="scrim" on:click=move |_| close()></div>
        <div class="dlg pop-dlg" class:sheetpop=!wide role="dialog" aria-modal="true"
            aria-labelledby="dlg-title">
            <div class="dh">
                <h3 id="dlg-title">{title}</h3>
                <button class="icon-btn" type="button"
                    aria-label=move || t(lang.get(), "dialog-close") on:click=move |_| close()>
                    <Icon paths=CLOSE_ICON />
                </button>
            </div>
            {lead}
            <label class="fl" for="rep-note">{move || t(lang.get(), "report-details")}</label>
            <textarea id="rep-note" rows="3"
                // The browser counts UTF-16 units; `set_details` keeps the
                // 300 characters the server counts.
                maxlength=MAX_REPORT_DETAILS_CHARS * 2
                placeholder=move || t(lang.get(), "report-details-hint")
                prop:value=details
                on:input=move |e| {
                    let text = event_target_value(&e);
                    // Book ch. 13 (closures): `update` hands the closure a
                    // mutable borrow of the form inside the signal.
                    form.update(|f| {
                        if let Some(f) = f {
                            f.set_details(&text);
                        }
                    });
                }>
            </textarea>
            <label class="chk">
                <input type="checkbox" id="rep-mute" prop:checked=also_mute
                    on:change=move |e| {
                        let on = event_target_checked(&e);
                        form.update(|f| {
                            if let Some(f) = f {
                                f.also_mute = on;
                            }
                        });
                    } />
                <span class="box"><CheckIcon /></span>
                <span>{move || t_text(lang.get(), "report-also-mute", &[("name", &mute_name)])}</span>
            </label>
            <p class="fine">{move || t(lang.get(), "report-context-note")}</p>
            <div class="row-btns">
                <button type="button" class="btn ghost" on:click=move |_| close()>
                    {move || t(lang.get(), "dialog-cancel")}
                </button>
                <button type="button" class="btn danger" on:click=send>
                    {move || t(lang.get(), "report-send")}
                </button>
            </div>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> ReportTarget {
        ReportTarget {
            id: PlayerId(4),
            name: "Duda".to_string(),
            msg: Some(Quoted {
                msg: MessageId(12),
                text: "dica: leiam o porquê".to_string(),
                at: 1_000,
            }),
            repo: None,
        }
    }

    #[test]
    fn report_details_capped_at_300() {
        let mut form = ReportForm::new(target());
        // Multi-byte characters count as one each, as on the server.
        let long = "é".repeat(MAX_REPORT_DETAILS_CHARS + 20);
        form.set_details(&long);
        assert_eq!(form.details().chars().count(), MAX_REPORT_DETAILS_CHARS);
        let ClientMsg::Report { details, msg, .. } = form.message() else {
            panic!("a report");
        };
        let details = details.expect("details");
        assert_eq!(details.chars().count(), MAX_REPORT_DETAILS_CHARS);
        assert!(
            ReportDetails::parse(&details).is_ok(),
            "the server takes it"
        );
        assert_eq!(msg, Some(MessageId(12)));
        // Blank details are no details.
        form.set_details("  \n ");
        let ClientMsg::Report { details, .. } = form.message() else {
            panic!("a report");
        };
        assert_eq!(details, None);
    }

    #[test]
    fn also_mute_default_on() {
        let mut form = ReportForm::new(target());
        assert!(form.also_mute, "ticked when the dialog opens");
        assert!(matches!(
            form.message(),
            ClientMsg::Report {
                also_mute: true,
                ..
            }
        ));
        form.also_mute = false;
        assert!(matches!(
            form.message(),
            ClientMsg::Report {
                also_mute: false,
                ..
            }
        ));
    }

    #[test]
    fn a_player_report_has_no_message() {
        let form = ReportForm::new(ReportTarget {
            msg: None,
            ..target()
        });
        assert!(matches!(
            form.message(),
            ClientMsg::Report { msg: None, .. }
        ));
    }

    #[test]
    fn a_report_covers_the_repo_link() {
        let mut form = ReportForm::new(ReportTarget {
            msg: None,
            repo: Some("https://github.com/enzo-rs/tickets-rust".into()),
            ..target()
        });
        let details = |form: &ReportForm| match form.message() {
            ClientMsg::Report { details, .. } => details,
            _ => None,
        };
        // Nothing typed: the link alone.
        assert_eq!(
            details(&form).as_deref(),
            Some("https://github.com/enzo-rs/tickets-rust")
        );
        form.set_details("rude words in the README");
        assert_eq!(
            details(&form).as_deref(),
            Some("https://github.com/enzo-rs/tickets-rust rude words in the README")
        );
        // A full field is cut to fit, and the link stays whole.
        form.set_details(&"é".repeat(MAX_REPORT_DETAILS_CHARS));
        let full = details(&form).expect("details");
        assert_eq!(full.chars().count(), MAX_REPORT_DETAILS_CHARS);
        assert!(full.starts_with("https://github.com/enzo-rs/tickets-rust é"));
    }

    #[test]
    fn quote_age_in_minutes() {
        assert_eq!(minutes_ago(1_000, 1_059), None);
        assert_eq!(minutes_ago(1_000, 1_000 + 120), Some(2));
        // A clock behind the server's says nothing rather than panicking.
        assert_eq!(minutes_ago(1_000, 10), None);
    }
}
