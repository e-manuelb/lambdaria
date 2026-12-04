//! Translations. Every text the player sees comes from a Fluent key that
//! exists in both `locales/pt/main.ftl` and `locales/en/main.ftl`.
//!
//! Nothing here touches browser APIs, so the tests run on the host with
//! `cargo test -p lambdaria-client`.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

/// The `.ftl` files are compiled into the binary, so no extra download.
const PT_SOURCE: &str = include_str!("../locales/pt/main.ftl");
const EN_SOURCE: &str = include_str!("../locales/en/main.ftl");

/// Every key the client uses. A test checks each one exists in both files.
#[cfg(test)]
const KEYS: &[&str] = &[
    "app-title",
    "status-connecting",
    "status-connected",
    "status-disconnected",
    "status-must-reload",
    "minimap-plaza",
    "minimap-study-room",
    "minimap-show",
    "minimap-hide",
    "gesture-group",
    "gesture-wave",
    "gesture-dance",
    "door-entering",
    "door-rejected",
];

/// Languages the game is translated into. The same type names a plaza's
/// language on the wire, so the client asks for a plaza in the language it
/// shows (ADR 021).
pub use lambdaria_shared::Lang;

/// Picks the language from a browser tag such as `pt-BR` or `es-AR`. Any
/// Portuguese variant gives `Pt`; everything else falls back to `En`.
pub fn lang_from_tag(tag: &str) -> Lang {
    // Only the primary subtag matters: `pt-BR` and `pt_PT` both start with
    // `pt`. `split` returns an iterator; `next()` takes its first item.
    let primary = tag.split(['-', '_']).next().unwrap_or_default();
    if primary.eq_ignore_ascii_case("pt") {
        Lang::Pt
    } else {
        Lang::En
    }
}

/// Translates `key` with no arguments.
pub fn t(lang: Lang, key: &str) -> String {
    t_with(lang, key, &[])
}

/// Translates `key`, filling in numeric arguments such as `$protocol`.
/// A missing key returns the key itself, so a gap shows up on screen instead
/// of crashing the page.
pub fn t_with(lang: Lang, key: &str, args: &[(&str, i64)]) -> String {
    // Book ch. 16 (`Send` and `Sync`): a Fluent bundle is not `Sync`, so
    // each thread (in the browser there is only one) builds its own, once,
    // the first time a text is needed.
    thread_local! {
        static PT: FluentBundle<FluentResource> = bundle(Lang::Pt, PT_SOURCE);
        static EN: FluentBundle<FluentResource> = bundle(Lang::En, EN_SOURCE);
    }
    let local = match lang {
        Lang::Pt => &PT,
        Lang::En => &EN,
    };
    // Book ch. 13 (closures): `with` lends the bundle to the closure for as
    // long as it runs.
    local.with(|bundle| format(bundle, key, args))
}

fn bundle(lang: Lang, source: &'static str) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = lang.tag().parse().expect("valid language tag");
    let mut bundle = FluentBundle::new(vec![id]);
    // Fluent wraps arguments in invisible Unicode isolation marks by default;
    // they are not needed for numbers and would break exact text checks.
    bundle.set_use_isolating(false);
    let resource =
        FluentResource::try_new(source.to_string()).expect("locale files are checked by the tests");
    bundle
        .add_resource(resource)
        .expect("no duplicate keys in a locale file");
    bundle
}

fn format(bundle: &FluentBundle<FluentResource>, key: &str, args: &[(&str, i64)]) -> String {
    // Book ch. 6 (`let ... else`): take the message's text, or return early
    // with the key when the message or its value is missing.
    let Some(pattern) = bundle.get_message(key).and_then(|message| message.value()) else {
        return key.to_string();
    };
    let mut fluent_args = FluentArgs::new();
    for &(name, value) in args {
        fluent_args.set(name, FluentValue::from(value));
    }
    let mut errors = Vec::new();
    bundle
        .format_pattern(pattern, Some(&fluent_args), &mut errors)
        .into_owned()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use fluent_syntax::ast::Entry;

    use super::*;

    #[test]
    fn lang_from_tag() {
        assert_eq!(super::lang_from_tag("pt-BR"), Lang::Pt);
        assert_eq!(super::lang_from_tag("pt-PT"), Lang::Pt);
        assert_eq!(super::lang_from_tag("pt"), Lang::Pt);
        assert_eq!(super::lang_from_tag("PT-br"), Lang::Pt);
        assert_eq!(super::lang_from_tag("en-US"), Lang::En);
        assert_eq!(super::lang_from_tag("es-AR"), Lang::En);
        assert_eq!(super::lang_from_tag(""), Lang::En);
        // A tag that only starts with the letters "pt" is another language.
        assert_eq!(super::lang_from_tag("ptx"), Lang::En);
    }

    #[test]
    fn t_interpolates() {
        let text = t_with(Lang::Pt, "status-connected", &[("protocol", 1)]);
        assert_eq!(text, "Conectado (protocolo 1)");
        let text = t_with(Lang::En, "status-connected", &[("protocol", 1)]);
        assert_eq!(text, "Connected (protocol 1)");
    }

    /// The server names rooms with a key and a number (`RoomName` in the
    /// protocol); the text is built here.
    #[test]
    fn room_names() {
        assert_eq!(t_with(Lang::Pt, "room-plaza", &[("n", 2)]), "Praça 2");
        assert_eq!(t_with(Lang::En, "room-plaza", &[("n", 2)]), "Plaza 2");
        assert_eq!(
            t_with(Lang::Pt, "room-study", &[("n", 1)]),
            "Sala de estudo 1"
        );
        assert_eq!(t_with(Lang::En, "room-study", &[("n", 1)]), "Study room 1");
    }

    #[test]
    fn t_without_args() {
        assert_eq!(t(Lang::En, "status-connecting"), "Connecting…");
    }

    #[test]
    fn missing_key_falls_back_to_the_key() {
        assert_eq!(t(Lang::Pt, "no-such-key"), "no-such-key");
    }

    fn keys(source: &str) -> HashSet<String> {
        let resource = fluent_syntax::parser::parse(source).expect("valid .ftl");
        resource
            .body
            .iter()
            .filter_map(|entry| match entry {
                Entry::Message(message) => Some(message.id.name.to_string()),
                _ => None,
            })
            .collect()
    }

    /// The server names rooms by `RoomKind`; each one needs its text in
    /// every language, or the raw key would show.
    #[test]
    fn every_room_kind_has_a_name() {
        for kind in lambdaria_shared::protocol::RoomKind::ALL {
            assert!(
                keys(PT_SOURCE).contains(kind.key()),
                "{kind:?} missing in pt"
            );
            assert!(
                keys(EN_SOURCE).contains(kind.key()),
                "{kind:?} missing in en"
            );
        }
    }

    /// The first-login screen names each track by its key; every track
    /// needs its text in both languages.
    #[test]
    fn every_track_has_pt_and_en_key() {
        for track in lambdaria_shared::account::Track::ALL {
            assert!(
                keys(PT_SOURCE).contains(track.key()),
                "{track:?} missing in pt"
            );
            assert!(
                keys(EN_SOURCE).contains(track.key()),
                "{track:?} missing in en"
            );
        }
    }

    #[test]
    fn locales_have_same_keys() {
        assert_eq!(keys(PT_SOURCE), keys(EN_SOURCE));
    }

    #[test]
    fn every_used_key_exists() {
        for lang in [Lang::Pt, Lang::En] {
            for key in KEYS {
                assert_ne!(t(lang, key), *key, "{key} missing for {lang:?}");
            }
        }
    }
}
