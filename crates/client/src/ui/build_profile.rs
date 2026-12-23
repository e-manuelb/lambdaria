//! The build-mode section of a profile (M4.5 Task 11): the hammer, the
//! insignia count, the row of insignias, the project XP and the
//! repository line, as the reference `m4-5-build-mode` draws it in the
//! account menu and on a player card. `crate::build_profile` decides what
//! it holds; this only draws it.

use lambdaria_shared::build::BuildProfile;
use leptos::prelude::*;

use crate::build_profile::{
    RepoLine, Whose, count_label, insignia_label, repo_line, shows, xp_label,
};
use crate::i18n::{Lang, t};
use crate::render::insignia::{Picture, picture};
use crate::ui::build::gh_link;
use crate::ui::catalog::LOCK_ICON;
use crate::ui::pixel;
use crate::ui::player_card::Icon;

/// The section, or nothing at all when `profile` has no insignia (a
/// guest, an account with none yet, or a card still loading).
pub fn build_section(lang: Lang, profile: Option<&BuildProfile>, whose: Whose) -> Option<AnyView> {
    if !shows(profile) {
        return None;
    }
    let profile = profile?;
    let n = profile.insignias.len();
    // Each section gets its own heading id: the menu and a card are never
    // open together, but the ids still stay apart.
    let head_id = match whose {
        Whose::Own => "pb-t",
        Whose::Other => "cb-t",
    };
    // Book ch. 13 (iterators): each insignia becomes its picture with the
    // name a screen reader says; `collect` gathers the views.
    let row = profile
        .insignias
        .iter()
        .map(|insignia| {
            let label = insignia_label(lang, insignia, profile.incident_title(insignia), true);
            let svg = picture(Picture::earned(insignia), 2);
            view! { <span class="ins" role="img" aria-label=label inner_html=svg></span> }
        })
        .collect::<Vec<_>>();
    let repo = match repo_line(profile, whose) {
        RepoLine::Link { name, url } => {
            view! { <div class="acts">{gh_link(lang, name, url, "xlink repo")}</div> }.into_any()
        }
        RepoLine::Hidden => view! {
            <p class="bhid">
                <Icon paths=LOCK_ICON />
                <span>{t(lang, "profile-build-repo-hidden")}</span>
            </p>
        }
        .into_any(),
        RepoLine::Nothing => ().into_any(),
    };
    let section = view! {
        <section class="bsec" aria-labelledby=head_id>
            <h4 id=head_id>
                <span class="bk" inner_html=pixel::hammer(1)></span>
                <span>{t(lang, "profile-build-title")}</span>
                <span class="cnt">{count_label(lang, n)}</span>
            </h4>
            <div class="insr">{row}</div>
            <p class="bxp">{xp_label(lang, whose, profile.project_xp)}</p>
            {repo}
        </section>
    };
    // The menu sets the section apart with a rule, as its other groups;
    // on a card it follows the card's head directly.
    Some(match whose {
        Whose::Own => view! { <hr class="sep" />{section} }.into_any(),
        Whose::Other => section.into_any(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::build::{Insignia, RepoRef};
    use lambdaria_shared::content::Track;

    fn html(lang: Lang, profile: Option<&BuildProfile>, whose: Whose) -> String {
        build_section(lang, profile, whose)
            .map(|v| v.to_html())
            .unwrap_or_default()
    }

    #[test]
    fn section_shows_only_with_insignias() {
        assert_eq!(html(Lang::En, None, Whose::Other), "");
        assert_eq!(
            html(Lang::En, Some(&BuildProfile::default()), Whose::Own),
            ""
        );
        let profile = BuildProfile {
            insignias: vec![Insignia::Stage {
                track: Track::Rust,
                n: 0,
            }],
            project_xp: 100,
            repo: None,
            ..BuildProfile::default()
        };
        let own = html(Lang::En, Some(&profile), Whose::Own);
        assert!(own.contains("1 insignia"));
        assert!(own.contains("Project XP: 100 (separate from lesson XP)"));
        assert!(own.contains("The repository link is hidden."));
        assert!(own.contains(r#"aria-label="Stage 0 insignia: Rust""#));
        // On a card: no hidden line, and the link only when shown.
        let card = html(Lang::En, Some(&profile), Whose::Other);
        assert!(!card.contains("link is hidden") && !card.contains("github.com"));
        let shown = BuildProfile {
            repo: Some(RepoRef {
                owner: "enzo-rs".into(),
                name: "tickets-rust".into(),
            }),
            ..profile
        };
        let card = html(Lang::Pt, Some(&shown), Whose::Other);
        assert!(card.contains("https://github.com/enzo-rs/tickets-rust"));
        assert!(card.contains("XP de projeto: 100"));
    }
}
