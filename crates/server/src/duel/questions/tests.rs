//! Everything here is invented test data.

use super::*;
use lambdaria_content::bundle::{AnswerKey, QuestionItemText, QuestionVariantItem};
use lambdaria_shared::content::{IslandRef, QuestionId};
use lambdaria_shared::duel::{MAX_WORDS, ROUNDS};
use lambdaria_shared::lesson::{IslandOutline, MasterOutline, TrackOutline};
use lambdaria_shared::progress::ChapterProgress;

fn m(id: &str) -> MasterId {
    MasterId::new(id).unwrap()
}

/// A master with two required chapters and the extra one (3).
fn master(id: &str) -> MasterOutline {
    MasterOutline {
        id: m(id),
        title: id.to_string(),
        track_titles: Default::default(),
        npc: "Ada".to_string(),
        npc_look: None,
        required_chapters: 2,
        has_extra: true,
        techniques: Vec::new(),
    }
}

fn track(track: Track, masters: &[&str]) -> TrackOutline {
    TrackOutline {
        track,
        name: track.id().to_string(),
        islands: vec![IslandOutline {
            island: IslandRef::try_from(format!("{}/one", track.id())).unwrap(),
            order: 1,
            name: "One".to_string(),
            intro: String::new(),
            masters: masters.iter().map(|id| master(id)).collect(),
            bosses: Vec::new(),
        }],
    }
}

fn outline() -> Outline {
    Outline {
        version: 1,
        tracks: vec![
            track(Track::Core, &["c1", "c2", "c3", "c4", "c5", "c6"]),
            track(Track::Java, &["java-a", "java-b"]),
        ],
    }
}

fn text(q: &str, options: &[&str]) -> QuestionItemText {
    QuestionItemText {
        q: Some(q.to_string()),
        options: options.iter().map(|o| o.to_string()).collect(),
        code: None,
        why: format!("why of {q}"),
    }
}

/// A neutral choice of chapter 1 in both languages; the right option is
/// the content's first, "yes".
fn question(id: &str) -> QuestionItem {
    let options = ["yes", "no", "maybe", "never"];
    QuestionItem {
        id: QuestionId::new(id).unwrap(),
        chapter: Some(1),
        key: AnswerKey::Choice { answer: 0 },
        tag: "neutral".to_string(),
        lang: None,
        nature: None,
        texts: [
            (Lang::Pt, text(&format!("pergunta {id}"), &options)),
            (Lang::En, text(&format!("question {id}"), &options)),
        ]
        .into(),
        variants: Vec::new(),
    }
}

fn three(master: &str) -> MasterAssessment {
    assessed(
        master,
        (1..=3)
            .map(|i| question(&format!("{master}-q{i}")))
            .collect(),
    )
}

fn assessed(master: &str, questions: Vec<QuestionItem>) -> MasterAssessment {
    MasterAssessment {
        master: m(master),
        questions,
        traps: Vec::new(),
        incidents: Vec::new(),
    }
}

fn bank(masters: Vec<MasterAssessment>) -> Bank {
    Bank::new(&Assessment {
        masters,
        bosses: Vec::new(),
    })
}

fn finished(masters: &[&str]) -> Progress {
    let done = ChapterProgress {
        required_done: 2,
        ..ChapterProgress::default()
    };
    let mut progress = Progress::default();
    progress
        .chapters
        .extend(masters.iter().map(|id| (m(id), done)));
    progress
}

fn player(progress: &Progress, track: Option<Track>) -> Duelist<'_> {
    Duelist { progress, track }
}

/// The topics of two players who finished the same masters, without tracks.
fn both(bank: &Bank, masters: &[&str]) -> Vec<Topic> {
    let progress = finished(masters);
    let who = player(&progress, None);
    topics(&outline(), bank, who, who)
}

fn ids(topic: &Topic) -> Vec<&str> {
    topic.questions.iter().map(|q| q.id.as_str()).collect()
}

/// The questions of `c1`, which has the three of [`three`] and `extra`.
fn with_fourth(extra: QuestionItem) -> Vec<Topic> {
    let mut c1 = three("c1");
    c1.questions.push(extra);
    both(&bank(vec![c1]), &["c1"])
}

const THREE: [&str; 3] = ["c1-q1", "c1-q2", "c1-q3"];
const FOUR: [&str; 4] = ["c1-q1", "c1-q2", "c1-q3", "extra"];

#[test]
fn only_masters_both_finished_are_topics() {
    let bank = bank(vec![three("c1"), three("c2"), three("c3")]);
    let a = finished(&["c1", "c2"]);
    let mut b = finished(&["c1", "c3"]);
    // Half done is not finished.
    b.chapters.insert(
        m("c2"),
        ChapterProgress {
            required_done: 1,
            ..ChapterProgress::default()
        },
    );
    let (a, b) = (player(&a, None), player(&b, None));
    for found in [
        topics(&outline(), &bank, a, b),
        topics(&outline(), &bank, b, a),
    ] {
        let masters: Vec<&MasterId> = found.iter().map(|t| &t.master).collect();
        assert_eq!(masters, [&m("c1")]);
    }
}

#[test]
fn a_master_needs_three_questions() {
    let mut two = three("c1");
    two.questions.pop();
    assert!(both(&bank(vec![two]), &["c1"]).is_empty());
    assert_eq!(ids(&both(&bank(vec![three("c1")]), &["c1"])[0]), THREE);
}

#[test]
fn only_required_chapters_count() {
    for (chapter, expected) in [
        (Some(2), &FOUR[..]),
        (Some(3), &THREE[..]),
        (None, &THREE[..]),
    ] {
        let extra = QuestionItem {
            chapter,
            ..question("extra")
        };
        assert_eq!(ids(&with_fourth(extra)[0]), expected, "{chapter:?}");
    }
}

#[test]
fn click_the_line_is_left_out_and_complete_is_not() {
    for (key, expected) in [
        (AnswerKey::Bug { line: 1 }, &THREE[..]),
        (AnswerKey::Complete { answer: 0 }, &FOUR[..]),
    ] {
        let extra = QuestionItem {
            key,
            ..question("extra")
        };
        assert_eq!(ids(&with_fourth(extra)[0]), expected, "{key:?}");
    }
}

#[test]
fn a_question_longer_than_max_words_in_either_language_is_left_out() {
    // One word of question, two of options, two of code, and the rest in
    // the question: all three count, the `why` does not.
    let long = |words: usize| QuestionItemText {
        q: Some("w ".repeat(words - 4)),
        options: vec!["one".to_string(), "two".to_string()],
        code: Some("x\ny".to_string()),
        why: "w ".repeat(200),
    };
    for lang in Lang::ALL {
        for (words, expected) in [(MAX_WORDS, &FOUR[..]), (MAX_WORDS + 1, &THREE[..])] {
            let mut extra = question("extra");
            extra.texts.insert(lang, long(words));
            assert_eq!(ids(&with_fourth(extra)[0]), expected, "{lang} {words}");
        }
    }
}

#[test]
fn a_track_tag_needs_a_finished_master_of_that_track_from_both() {
    let mut c1 = three("c1");
    c1.questions.push(QuestionItem {
        tag: "java".to_string(),
        ..question("extra")
    });
    let bank = bank(vec![c1]);
    let none = finished(&["c1"]);
    let java_a = finished(&["c1", "java-a"]);
    // A different java master than `java_a`'s is enough.
    let java_b = finished(&["c1", "java-b"]);
    for (a, b, expected) in [
        (&java_a, &java_b, &FOUR[..]),
        (&java_a, &none, &THREE[..]),
        (&none, &java_b, &THREE[..]),
        (&none, &none, &THREE[..]),
    ] {
        // The chosen track alone says nothing about what was studied.
        let found = topics(
            &outline(),
            &bank,
            player(a, Some(Track::Java)),
            player(b, Some(Track::Java)),
        );
        assert_eq!(ids(&found[0]), expected);
    }
}

/// `c1` with three questions, the first with a Go variant.
fn variant_bank(variant_key: AnswerKey) -> Bank {
    let mut c1 = three("c1");
    c1.questions[0].variants.push(QuestionVariantItem {
        track: Track::Go,
        key: variant_key,
        tag: "neutral".to_string(),
        lang: None,
        texts: [(Lang::Pt, text("variante go", &["go", "stop"]))].into(),
    });
    bank(vec![c1])
}

#[test]
fn a_variant_is_asked_only_when_both_are_on_its_track() {
    let bank = variant_bank(AnswerKey::Choice { answer: 0 });
    let progress = finished(&["c1"]);
    let go = Some(Track::Go);
    for (a, b, variant) in [
        (go, go, true),
        (go, Some(Track::Java), false),
        (Some(Track::Java), go, false),
        (go, None, false),
        (None, None, false),
    ] {
        let found = topics(
            &outline(),
            &bank,
            player(&progress, a),
            player(&progress, b),
        );
        let asked = found[0].questions[0].texts[&Lang::Pt].q.as_deref();
        let expected = if variant {
            "variante go"
        } else {
            "pergunta c1-q1"
        };
        assert_eq!(asked, Some(expected), "{a:?} {b:?}");
    }
}

#[test]
fn a_variant_that_does_not_fit_is_not_replaced_by_the_original() {
    let bank = variant_bank(AnswerKey::Bug { line: 1 });
    let progress = finished(&["c1"]);
    let go = player(&progress, Some(Track::Go));
    // Two questions are left for Go players: not a topic.
    assert!(topics(&outline(), &bank, go, go).is_empty());
    assert_eq!(both(&bank, &["c1"]).len(), 1);
}

/// `n` topics of three questions each.
fn some_topics(n: usize) -> Vec<Topic> {
    let masters = &["c1", "c2", "c3", "c4", "c5", "c6"][..n];
    both(&bank(masters.iter().map(|id| three(id)).collect()), masters)
}

fn asked(round: &Round, side: Side) -> (String, Vec<String>) {
    match round.view(side) {
        QuestionView::Choice { q, options, .. } => (q.unwrap(), options),
        other => panic!("expected a choice, got {other:?}"),
    }
}

#[test]
fn seven_questions_go_round_the_topics_without_repeats() {
    for n in 3..=5 {
        let topics = some_topics(n);
        for seed in 0..50 {
            let rounds = draw(&topics, [Lang::En; 2], &mut Rng::new(seed)).unwrap();
            assert_eq!(rounds.len(), usize::from(ROUNDS));
            let masters: Vec<&MasterId> = rounds.iter().map(|r| &r.master).collect();
            // The first `n` rounds are `n` topics, and that order repeats.
            assert_eq!(BTreeSet::from_iter(masters[..n].iter()).len(), n);
            for (i, master) in masters.iter().enumerate() {
                assert_eq!(*master, masters[i % n], "{n} topics, seed {seed}");
            }
            let questions: BTreeSet<String> = rounds.iter().map(|r| asked(r, Side::A).0).collect();
            assert_eq!(questions.len(), rounds.len(), "a question repeated");
        }
    }
}

#[test]
fn the_topics_and_their_questions_are_shuffled() {
    let topics = some_topics(4);
    let firsts: BTreeSet<String> = (0..50)
        .map(|seed| {
            let rounds = draw(&topics, [Lang::En; 2], &mut Rng::new(seed)).unwrap();
            asked(&rounds[0], Side::A).0
        })
        .collect();
    assert_eq!(firsts.len(), 12, "every question can open the duel");
}

#[test]
fn draw_refuses_too_few_topics_or_questions() {
    let error = |topics: &[Topic]| draw(topics, [Lang::En; 2], &mut Rng::new(1)).unwrap_err();
    assert_eq!(error(&some_topics(2)), DrawError::TooFewTopics);
    let mut short = some_topics(3);
    for topic in &mut short {
        topic.questions.truncate(2);
    }
    assert_eq!(error(&short), DrawError::TooFewQuestions);
}

#[test]
fn a_question_without_text_is_an_error() {
    let mut topics = some_topics(3);
    for topic in &mut topics {
        for question in &mut topic.questions {
            Arc::make_mut(question).texts.clear();
        }
    }
    let error = draw(&topics, [Lang::En; 2], &mut Rng::new(1)).unwrap_err();
    assert_eq!(error, DrawError::MissingText);
}

#[test]
fn both_get_the_same_question_in_their_language_and_own_order() {
    let topics = some_topics(3);
    let rounds = draw(&topics, [Lang::Pt, Lang::En], &mut Rng::new(7)).unwrap();
    let mut differ = false;
    for round in &rounds {
        let (pt, a) = asked(round, Side::A);
        let (en, b) = asked(round, Side::B);
        assert_eq!(
            pt.strip_prefix("pergunta "),
            en.strip_prefix("question "),
            "the same question"
        );
        assert!(pt.starts_with("pergunta "));
        assert_eq!(round.why(Side::A), format!("why of {pt}"));
        assert_eq!(round.why(Side::B), format!("why of {en}"));
        differ |= a != b;
        // Each side is judged by its own order.
        for (side, options) in [(Side::A, a), (Side::B, b)] {
            for (shown, option) in (0u8..).zip(&options) {
                let pick = Pick::Option(shown);
                assert!(round.offers(side, pick));
                assert_eq!(round.judge(side, pick), option == "yes");
            }
            assert!(!round.offers(side, Pick::Option(4)));
            assert!(!round.offers(side, Pick::Line(1)));
        }
    }
    assert!(differ, "the two orders never differed");
}

/// The code of question `id` in `lang`: not the same text in the two, and
/// with an indent and a last line break that must arrive too.
fn code_of(id: &str, lang: Lang) -> String {
    let said = match lang {
        Lang::Pt => "patas",
        Lang::En => "legs",
    };
    format!("    int {said} = 4; // {id}\n    print({said});\n")
}

#[test]
fn a_choice_brings_its_code_to_both_sides_and_a_plain_one_has_none() {
    // The third question of each master names a language but has no code.
    let plain = |id: &str| id.ends_with("-q3");
    let masters = ["c1", "c2", "c3"];
    let assessments = masters
        .iter()
        .map(|id| {
            let mut master = three(id);
            for question in &mut master.questions {
                question.lang = Some("java".to_string());
                if plain(question.id.as_str()) {
                    continue;
                }
                // Book ch. 8 (maps): `iter_mut` lends each value to be
                // changed in place; the keys stay as they are.
                for (lang, text) in question.texts.iter_mut() {
                    text.code = Some(code_of(question.id.as_str(), *lang));
                }
            }
            master
        })
        .collect();
    let topics = both(&bank(assessments), &masters);

    // Each side reads each language once.
    for langs in [[Lang::Pt, Lang::En], [Lang::En, Lang::Pt]] {
        let rounds = draw(&topics, langs, &mut Rng::new(3)).unwrap();
        // Seven of the nine questions: some of the six with code and some
        // of the three without are always among them.
        let (mut with_code, mut without) = (0, 0);
        for round in &rounds {
            for (side, lang) in [(Side::A, langs[0]), (Side::B, langs[1])] {
                let view = round.view(side);
                let json = serde_json::to_string(&view).unwrap();
                let QuestionView::Choice {
                    q: Some(q),
                    snippet,
                    lang: code_lang,
                    ..
                } = view
                else {
                    panic!("expected a choice, got {json}");
                };
                let id = q.rsplit(' ').next().unwrap();
                if plain(id) {
                    assert_eq!((snippet, code_lang), (None, None), "{json}");
                    for key in ["\"snippet\"", "\"lang\""] {
                        assert!(!json.contains(key), "{key} in {json}");
                    }
                    without += 1;
                } else {
                    assert_eq!(snippet, Some(code_of(id, lang)), "{json}");
                    assert_eq!(code_lang.as_deref(), Some("java"), "{json}");
                    with_code += 1;
                }
            }
        }
        assert!(with_code > 0 && without > 0, "{with_code} {without}");
    }
}

#[test]
fn debug_texts_hold_no_question_answer_or_option() {
    let bank = bank(vec![three("c1"), three("c2"), three("c3")]);
    let topics = both(&bank, &["c1", "c2", "c3"]);
    let rounds = draw(&topics, [Lang::Pt, Lang::En], &mut Rng::new(1)).unwrap();
    let printed = format!("{bank:?} {topics:?} {rounds:?}");
    for secret in ["pergunta", "question c", "yes", "why of", "answer", "order"] {
        assert!(!printed.contains(secret), "{secret} in {printed}");
    }
}
