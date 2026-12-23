//! The project of a player (M4.5 Task 11, redrawn in M4.6): the section on
//! the account's own profile and the one on a player's card. Both have the
//! project XP, the count and the row of insignias, and the repository.
//! `crate::build_profile` decides what they hold; this only draws them.

use lambdaria_shared::build::BuildProfile;
use leptos::prelude::*;

use crate::build_profile::{
    RepoLine, Whose, card_title, insignia_label, own_line, repo_line, shows, xp_label,
};
use crate::i18n::{Arg, Lang, t, t_args};
use crate::render::insignia::{Picture, picture};
use crate::ui::icon::{Glyph, Icon};

/// The insignias, each with the name a screen reader says.
fn insignia_row(lang: Lang, profile: &BuildProfile) -> Vec<AnyView> {
    // Book ch. 13 (iterators): each insignia becomes its picture;
    // `collect` gathers the views.
    profile
        .insignias
        .iter()
        .map(|insignia| {
            let label = insignia_label(lang, insignia, profile.incident_title(insignia), true);
            let svg = picture(Picture::earned(insignia), 1);
            view! { <span class="ins" role="img" aria-label=label inner_html=svg></span> }
                .into_any()
        })
        .collect()
}

/// The repository's link, which opens on GitHub in another tab.
fn repo_link(lang: Lang, name: String, url: String) -> impl IntoView {
    let label = t_args(lang, "build-external", &[("label", Arg::Text(&name))]);
    view! {
        <a class="pcard-repo" href=url target="_blank" rel="noopener noreferrer"
            aria-label=label>
            <span>{name}</span>
            <Glyph icon=Icon::External />
        </a>
    }
}

/// The account's own section, on its profile, or nothing at all when
/// `profile` has no insignia yet.
pub fn build_section(lang: Lang, profile: Option<&BuildProfile>) -> Option<AnyView> {
    if !shows(profile) {
        return None;
    }
    let profile = profile?;
    let repo = match repo_line(profile, Whose::Own) {
        RepoLine::Link { name, url } => {
            Some(view! { <p>{repo_link(lang, name, url)}</p> }.into_any())
        }
        RepoLine::Hidden => {
            let hidden = t(lang, "profile-build-repo-hidden");
            Some(
                view! {
                    <p class="prof-note prof-line"><Glyph icon=Icon::Lock /><span>{hidden}</span></p>
                }
                .into_any(),
            )
        }
        RepoLine::Nothing => None,
    };
    let section = view! {
        <section class="prof-build" aria-labelledby="pb-t">
            <h3 id="pb-t"><Glyph icon=Icon::Hammer /> {t(lang, "hud-build")}</h3>
            <p>{own_line(lang, profile)}</p>
            {repo}
            <div class="pcard-ins" role="group" aria-label=t(lang, "profile-insignias")>
                {insignia_row(lang, profile)}
            </div>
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
        RepoLine::Link { name, url } => Some(view! { " · " {repo_link(lang, name, url)} }),
        RepoLine::Hidden | RepoLine::Nothing => None,
    };
    let section = view! {
        <section class="pcard-build" aria-labelledby="cb-t">
            <h3 id="cb-t">{card_title(lang, profile.insignias.len())}</h3>
            <div class="pcard-ins">{insignia_row(lang, profile)}</div>
            <p>{xp_label(lang, profile.project_xp)}{repo}</p>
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
        assert!(own.contains("100 project XP · 1 badge<"));
        assert!(own.contains(r#"role="group" aria-label="Badges""#));
        assert!(own.contains("The repository link is hidden."));
        assert!(own.contains(r#"aria-label="Stage 0 badge: Rust""#));
        // On a card: no hidden line, and the link only when shown.
        let card = html(Lang::En, Some(&profile), Whose::Other);
        assert!(!card.contains("link is hidden") && !card.contains("github.com"));
        assert!(card.contains("Project · 1 badge<"));
        assert!(card.contains("Project XP: 100<"));
        assert!(card.contains(r#"aria-label="Stage 0 badge: Rust""#));
        let shown = BuildProfile {
            repo: Some(RepoRef {
                owner: "enzo-rs".into(),
                name: "tickets-rust".into(),
            }),
            ..profile
        };
        let own = html(Lang::Pt, Some(&shown), Whose::Own);
        assert!(own.contains("https://github.com/enzo-rs/tickets-rust"));
        assert!(!own.contains("está escondido"));
        let card = html(Lang::Pt, Some(&shown), Whose::Other);
        assert!(card.contains("https://github.com/enzo-rs/tickets-rust"));
        assert!(card.contains("XP de projeto: 100"));
        assert!(card.contains("Projeto · 1 insígnia<"));
    }
}
