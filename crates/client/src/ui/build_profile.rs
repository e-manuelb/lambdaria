//! The build-mode section of a profile (M4.5 Task 11): the hammer, the
//! insignia count, the row of insignias, the project XP and the
//! repository line, as the reference `m4-5-build-mode` draws it in the
//! account menu; and the player card's own version of it, in the look of
//! M4.6. `crate::build_profile` decides what they hold; this only draws
//! them.

use lambdaria_shared::build::BuildProfile;
use leptos::prelude::*;

use crate::build_profile::{
    RepoLine, Whose, card_title, count_label, insignia_label, repo_line, shows, xp_label,
};
use crate::i18n::{Arg, Lang, t, t_args};
use crate::render::insignia::{Picture, picture};
use crate::ui::build::gh_link;
use crate::ui::catalog::LOCK_ICON;
use crate::ui::icon::{Glyph, Icon as Pixels};
use crate::ui::pixel;
use crate::ui::player_card::Icon;

/// The insignias, each with the name a screen reader says, drawn at
/// `scale`.
fn insignia_row(lang: Lang, profile: &BuildProfile, scale: u32) -> Vec<AnyView> {
    // Book ch. 13 (iterators): each insignia becomes its picture;
    // `collect` gathers the views.
    profile
        .insignias
        .iter()
        .map(|insignia| {
            let label = insignia_label(lang, insignia, profile.incident_title(insignia), true);
            let svg = picture(Picture::earned(insignia), scale);
            view! { <span class="ins" role="img" aria-label=label inner_html=svg></span> }
                .into_any()
        })
        .collect()
}

/// The account's own section, in its menu, or nothing at all when `profile`
/// has no insignia yet.
pub fn build_section(lang: Lang, profile: Option<&BuildProfile>) -> Option<AnyView> {
    if !shows(profile) {
        return None;
    }
    let profile = profile?;
    let repo = match repo_line(profile, Whose::Own) {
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
    // The menu sets the section apart with a rule, as its other groups.
    let section = view! {
        <hr class="sep" />
        <section class="bsec" aria-labelledby="pb-t">
            <h4 id="pb-t">
                <span class="bk" inner_html=pixel::hammer(1)></span>
                <span>{t(lang, "profile-build-title")}</span>
                <span class="cnt">{count_label(lang, profile.insignias.len())}</span>
            </h4>
            <div class="insr">{insignia_row(lang, profile, 2)}</div>
            <p class="bxp">{xp_label(lang, Whose::Own, profile.project_xp)}</p>
            {repo}
        </section>
    };
    Some(section.into_any())
}

/// Another player's section, on their card, or nothing at all when
/// `profile` has no insignia (none yet, or the card is still loading). The
/// repository's link stands only when its owner shows it.
pub fn card_build_section(lang: Lang, profile: Option<&BuildProfile>) -> Option<AnyView> {
    if !shows(profile) {
        return None;
    }
    let profile = profile?;
    let repo = match repo_line(profile, Whose::Other) {
        RepoLine::Link { name, url } => {
            let label = t_args(lang, "build-external", &[("label", Arg::Text(&name))]);
            Some(view! {
                " · "
                <a class="pcard-repo" href=url target="_blank" rel="noopener noreferrer"
                    aria-label=label>
                    <span>{name}</span>
                    <Glyph icon=Pixels::External />
                </a>
            })
        }
        RepoLine::Hidden | RepoLine::Nothing => None,
    };
    let section = view! {
        <section class="pcard-build" aria-labelledby="cb-t">
            <h3 id="cb-t">{card_title(lang, profile.insignias.len())}</h3>
            <div class="pcard-ins">{insignia_row(lang, profile, 1)}</div>
            <p>{xp_label(lang, Whose::Other, profile.project_xp)}{repo}</p>
        </section>
    };
    Some(section.into_any())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::build::{Insignia, RepoRef};
    use lambdaria_shared::content::Track;

    fn html(lang: Lang, profile: Option<&BuildProfile>, whose: Whose) -> String {
        let section = match whose {
            Whose::Own => build_section(lang, profile),
            Whose::Other => card_build_section(lang, profile),
        };
        section.map(|v| v.to_html()).unwrap_or_default()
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
        assert!(card.contains("Project · 1 badge<"));
        assert!(card.contains("Project XP: 100<"));
        assert!(card.contains(r#"aria-label="Stage 0 insignia: Rust""#));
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
        assert!(card.contains("Projeto · 1 insígnia<"));
    }
}
