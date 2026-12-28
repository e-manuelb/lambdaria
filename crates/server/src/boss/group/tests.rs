//! The boss of `boss/fixtures.rs` against groups. Everything is invented.

use lambdaria_shared::group::HELPS;
use lambdaria_shared::progress::{Missing, Progress};
use lambdaria_shared::study::QuestionView;

use super::super::fixtures::{
    assessment as boss_only, boss, choices, done, id_of, m, outline, question, right_pick,
};
use super::*;

/// Chapter 1 or 2 is required; chapter 3 is the extra one.
fn chapter(index: u8) -> ChapterView {
    ChapterView {
        index,
        title: String::new(),
        summary: Vec::new(),
        extra: index == 3,
        files: Vec::new(),
        track: None,
        variants: Vec::new(),
    }
}

fn lesson(master: &MasterId) -> Option<LessonView> {
    Some(LessonView {
        master: master.clone(),
        title: String::new(),
        track_titles: Default::default(),
        npc: String::new(),
        npc_look: None,
        hello: Vec::new(),
        after: String::new(),
        atlas_url: None,
        further_reading: Vec::new(),
        techniques: Vec::new(),
        chapters: (1..=3).map(chapter).collect(),
    })
}

/// Three questions in each of the three chapters: `<master>-c1-q1`...
fn nine(master: &str) -> MasterAssessment {
    let mut questions = Vec::new();
    for chapter in 1..=3 {
        for n in 1..=3 {
            let id = format!("{master}-c{chapter}-q{n}");
            questions.push(question(&id, Some(chapter)));
        }
    }
    MasterAssessment {
        master: m(master),
        questions,
        traps: Vec::new(),
        incidents: Vec::new(),
    }
}

/// The boss, and 12 questions to draw from: `alpha` and `beta` have 6 each
/// in required chapters. `gamma` is not required by the boss.
fn assessment() -> Assessment {
    Assessment {
        masters: vec![nine("alpha"), nine("beta"), nine("gamma")],
        ..boss_only()
    }
}

fn account(progress: &Progress, track: Option<Track>) -> Player<'_> {
    Player::Account { progress, track }
}

fn try_start(
    assessment: &Assessment,
    players: &[Player<'_>],
    seed: u64,
) -> Result<GroupFight, GroupStartRefused> {
    GroupFight::start(
        &outline(),
        Some(assessment),
        lesson,
        &boss(),
        players,
        Lang::En,
        Rng::new(seed),
    )
}

/// A fight of `size` players who know the same four techniques.
fn fight_of(size: usize, assessment: &Assessment) -> GroupFight {
    let progress = done(&["alpha", "beta"]);
    try_start(assessment, &vec![account(&progress, None); size], 1).unwrap()
}

/// Answers the current turn right and starts the next one, if any. Returns
/// the turn it answered.
fn play(fight: &mut GroupFight) -> Option<GroupAsked> {
    let asked = fight.turn()?;
    let pick = right_pick(&asked.view);
    let answered = fight.answer(asked.seat, asked.turn, &pick).unwrap();
    assert!(answered.verdict.right);
    if answered.outcome != Outcome::Won {
        fight.next_turn(asked.turn).unwrap();
    }
    Some(asked)
}

/// Every turn from now to the victory.
fn play_all(fight: &mut GroupFight) -> Vec<GroupAsked> {
    std::iter::from_fn(|| play(fight)).collect()
}

fn ids(turns: &[GroupAsked]) -> BTreeSet<&str> {
    turns.iter().map(|asked| id_of(&asked.view)).collect()
}

/// A seat that is not the one asked now.
fn helper(asked: &GroupAsked) -> usize {
    usize::from(asked.seat == 0)
}

#[test]
fn each_player_after_the_first_brings_three_questions() {
    for (size, total) in [(2, 15), (3, 18), (4, 21)] {
        let mut fight = fight_of(size, &assessment());
        assert_eq!(fight.battle().state().total, total);
        let turns = play_all(&mut fight);
        assert_eq!(turns.len(), total as usize);
        assert_eq!(ids(&turns).len(), turns.len(), "no id twice");

        let extras = &turns[12..];
        for asked in extras {
            let id = id_of(&asked.view);
            assert!(id.starts_with("alpha-") || id.starts_with("beta-"), "{id}");
            assert!(!id.contains("-c3-"), "{id} is of an extra chapter");
        }
        assert_eq!(fight.battle().winners().len(), size);
    }
}

#[test]
fn turns_count_the_items_of_their_phase() {
    let turns = play_all(&mut fight_of(2, &assessment()));
    let counts: Vec<(u8, u8, u8)> = turns
        .iter()
        .map(|asked| (asked.phase, asked.n, asked.of))
        .collect();
    let mut expected: Vec<(u8, u8, u8)> = (1..=8).map(|n| (1, n, 8)).collect();
    expected.extend((1..=7).map(|n| (2, n, 7)));
    assert_eq!(counts, expected);
    let numbers: Vec<u32> = turns.iter().map(|asked| asked.turn).collect();
    assert_eq!(numbers, (1..=15).collect::<Vec<u32>>());
}

/// Like a review: a chapter gives a second question only after every other
/// one gave its first.
#[test]
fn extras_come_one_chapter_at_a_time() {
    // Three extras, and four required chapters in the two masters.
    let turns = play_all(&mut fight_of(2, &assessment()));
    let chapters: BTreeSet<&str> = turns[12..]
        .iter()
        .filter_map(|asked| id_of(&asked.view).rsplit_once("-q"))
        .map(|(chapter, _)| chapter)
        .collect();
    assert_eq!(chapters.len(), 3, "{chapters:?}");
}

#[test]
fn a_small_reserve_gives_what_it_has() {
    let mut assessment = assessment();
    assessment.masters.truncate(1);
    assessment.masters[0].questions.truncate(2);
    let turns = play_all(&mut fight_of(4, &assessment));
    assert_eq!(turns.len(), 12 + 2);

    // No quiz of a required master at all: the boss's own items.
    let turns = play_all(&mut fight_of(4, &boss_only()));
    assert_eq!(turns.len(), 12);
}

/// Real masters all name their questions `c1-q1`, `c1-q2` and so on, so
/// the same id in two masters is two questions, and both can be drawn.
#[test]
fn masters_that_share_ids_lend_all_their_questions() {
    let mut assessment = assessment();
    for (master, name) in assessment.masters.iter_mut().zip(["alpha-", "beta-"]) {
        for item in &mut master.questions {
            let id = item.id.as_str().trim_start_matches(name).to_string();
            item.id = QuestionId::new(id).unwrap();
        }
        // This one has an id of the boss's.
        master.questions[0].id = QuestionId::new("p2-2").unwrap();
    }
    let drawn = extras(
        &assessment,
        &assessment.bosses[0],
        lesson,
        &[None; 5],
        &mut Rng::new(1),
    );
    // Five players would want 12. Each master has six in its required
    // chapters, less the boss's id.
    assert_eq!(drawn.len(), 10);
    // The text still names the master, so it tells the questions apart.
    let texts: BTreeSet<&str> = drawn
        .iter()
        .filter_map(|(_, item)| item.texts[&Lang::Pt].q.as_deref())
        .collect();
    assert_eq!(texts.len(), 10, "no question twice");
    let ids: BTreeSet<&str> = drawn.iter().map(|(_, item)| item.id.as_str()).collect();
    assert_eq!(ids.len(), 5);
    assert!(!ids.contains("p2-2"));

    // Each comes with the master whose question it is.
    for (master, item) in &drawn {
        let text = item.texts[&Lang::Pt].q.as_deref().unwrap();
        assert!(text.contains(&format!("{master}-")), "{master}: {text}");
    }

    // The biggest group gets all it wants.
    let turns = play_all(&mut fight_of(4, &assessment));
    assert_eq!(turns.len(), 12 + 9);
}

/// What a report about each answered question would name (ADR 050).
#[test]
fn an_answer_says_which_question_it_was() {
    let mut assessment = assessment();
    // Two masters that share every id, as real ones do.
    for (master, name) in assessment.masters.iter_mut().zip(["alpha-", "beta-"]) {
        for item in &mut master.questions {
            let id = item.id.as_str().trim_start_matches(name).to_string();
            item.id = QuestionId::new(id).unwrap();
        }
    }
    let progress = done(&["alpha", "beta"]);
    let players = [
        account(&progress, None),
        account(&progress, Some(Track::Rust)),
    ];
    let mut fight = try_start(&assessment, &players, 1).unwrap();
    let mut lenders = BTreeSet::new();
    while let Some(asked) = fight.turn() {
        let pick = right_pick(&asked.view);
        let answered = fight.answer(asked.seat, asked.turn, &pick).unwrap();
        match &asked.view {
            BossView::Question { id, view } => {
                let served = answered.question.unwrap();
                assert_eq!(&served.question, id);
                if id.as_str().starts_with("p2-") {
                    assert_eq!(served.place, QuestionPlace::Boss);
                    assert_eq!(served.source, boss().as_str());
                } else {
                    assert_eq!(served.place, QuestionPlace::Chapter);
                    let QuestionView::Choice { q: Some(q), .. } = view else {
                        panic!("an extra is a choice: {view:?}");
                    };
                    assert!(q.contains(&format!("{}-", served.source)), "{q}");
                    lenders.insert(served.source);
                    // The version the target saw, not the one of the group.
                    // The Rust one has only a Portuguese text.
                    let shown = match asked.seat {
                        1 => (Some(Track::Rust), Lang::Pt),
                        _ => (None, Lang::En),
                    };
                    assert_eq!((served.variant, served.lang), shown);
                }
            }
            _ => assert_eq!(answered.question, None),
        }
        if answered.outcome != Outcome::Won {
            fight.next_turn(asked.turn).unwrap();
        }
    }
    assert_eq!(lenders, BTreeSet::from(["alpha".into(), "beta".into()]));
}

/// A report names what the turn told the player, so that must be the
/// question the server remembers.
#[test]
fn a_turn_names_the_lender_that_a_report_needs() {
    let fought = boss();
    let mut fight = fight_of(3, &assessment());
    let (mut own, mut lent) = (0, 0);
    while let Some(asked) = fight.turn() {
        let pick = right_pick(&asked.view);
        let answered = fight.answer(asked.seat, asked.turn, &pick).unwrap();
        if let BossView::Question { id, .. } = &asked.view {
            let told = match &asked.lender {
                Some(master) => {
                    assert!(id.as_str().starts_with(master.as_str()), "{master}: {id}");
                    lent += 1;
                    (QuestionPlace::Chapter, master.as_str())
                }
                None => {
                    own += 1;
                    (QuestionPlace::Boss, fought.as_str())
                }
            };
            let served = answered.question.unwrap();
            assert_eq!((served.place, served.source.as_str()), told, "{id}");
        } else {
            assert_eq!(asked.lender, None, "nobody lends an attack");
            assert_eq!(answered.question, None);
        }
        if answered.outcome != Outcome::Won {
            fight.next_turn(asked.turn).unwrap();
        }
    }
    assert_eq!((own, lent), (4, 6));
}

/// The button of a help is for who can press it: not the player asked, not
/// who already helped, and nobody between two turns.
#[test]
fn only_who_may_help_now_is_told_so() {
    let mut fight = fight_of(3, &assessment());
    let asked = fight.turn().unwrap();
    let others: Vec<usize> = (0..3).filter(|seat| *seat != asked.seat).collect();
    let told = |fight: &GroupFight| [0, 1, 2].map(|seat| fight.can_help_from(seat));
    assert_eq!(told(&fight), [0, 1, 2].map(|seat| seat != asked.seat));
    fight.help(others[0], asked.turn).unwrap();
    assert_eq!(told(&fight), [0, 1, 2].map(|seat| seat == others[1]));
    assert_eq!(fight.battle().members()[others[1]].helps, HELPS, "a try");
    fight.pass(asked.turn).unwrap();
    assert_eq!(told(&fight), [false; 3]);
}

/// A question that only one player's version of a chapter asks is not for
/// the group.
#[test]
fn extras_are_questions_every_track_is_asked() {
    let mut assessment = assessment();
    assessment.masters.truncate(1);
    // Chapter 1 has a Rust version: its questions tagged "rust" are asked
    // only there.
    assessment.masters[0].questions[0].tag = "rust".to_string();
    let with_version = |master: &MasterId| {
        let mut lesson = lesson(master)?;
        lesson.chapters[0].variants = vec![ChapterView {
            track: Some(Track::Rust),
            ..chapter(1)
        }];
        Some(lesson)
    };
    let id = |(_, item): &(&MasterId, &QuestionItem)| item.id.as_str().to_string();
    let drawn = |tracks: &[Option<Track>]| -> BTreeSet<String> {
        extras(
            &assessment,
            &assessment.bosses[0],
            with_version,
            tracks,
            &mut Rng::new(1),
        )
        .iter()
        .map(id)
        .collect()
    };
    // Three players want six. A Rust player is asked one question in
    // chapter 1 and three in chapter 2.
    let rust = drawn(&[Some(Track::Rust); 3]);
    assert_eq!(rust.len(), 4);
    assert!(rust.contains("alpha-c1-q1"));
    // No question of chapter 1 is asked in both its versions.
    let mixed = drawn(&[None, Some(Track::Rust), None]);
    assert_eq!(mixed.len(), 3);
    assert!(!mixed.contains("alpha-c1-q1"));
}

#[test]
fn only_groups_of_two_to_four_start() {
    let progress = done(&["alpha", "beta"]);
    for size in [0, 1, 5] {
        let players = vec![account(&progress, None); size];
        let refused = try_start(&assessment(), &players, 1).unwrap_err();
        assert_eq!(refused, GroupStartRefused::Group(StartRefused::Players));
    }
}

#[test]
fn a_player_who_may_not_fight_is_named() {
    let (ready, new) = (done(&["alpha", "beta"]), done(&["alpha"]));
    let players = [account(&ready, None), account(&new, None)];
    let refused = try_start(&assessment(), &players, 1).unwrap_err();
    let reason = BossRefusal::Locked {
        missing: Missing::Masters(vec![m("beta")]),
    };
    assert_eq!(refused, GroupStartRefused::Player { seat: 1, reason });
    assert!(refused.to_string().contains("seat 1"));
}

#[test]
fn a_boss_without_a_quiz_starts_no_fight() {
    let mut empty = assessment();
    empty.bosses[0].attacks.clear();
    empty.bosses[0].phase2.clear();
    let mut unknown = assessment();
    unknown.bosses.clear();
    let progress = done(&["alpha", "beta"]);
    let players = [account(&progress, None); 2];
    for assessment in [empty, unknown] {
        assert_eq!(
            try_start(&assessment, &players, 1).unwrap_err(),
            GroupStartRefused::Boss(BossRefusal::AssessmentUnavailable)
        );
    }
}

/// Seat 1 also finished `gamma` and is on the Rust track: only they see its
/// technique and the Rust variants.
#[test]
fn each_target_gets_their_own_techniques_and_variants() {
    let (few, more) = (done(&["alpha", "beta"]), done(&["alpha", "beta", "gamma"]));
    let players = [account(&few, None), account(&more, Some(Track::Rust))];
    let mut fight = try_start(&assessment(), &players, 1).unwrap();
    for asked in play_all(&mut fight) {
        let choices = choices(&asked.view);
        let second = asked.seat == 1;
        if asked.phase == 1 {
            assert_eq!(choices.len(), if second { 5 } else { 4 });
            assert_eq!(choices.contains(&"trace".to_string()), second);
        } else if id_of(&asked.view) != "p2-3" {
            // `p2-3` has no Rust variant and no options.
            assert_eq!(choices.len(), 4);
            assert_eq!(choices[0].starts_with("rust"), second);
        }
    }
}

#[test]
fn a_guest_without_techniques_still_gets_the_right_button() {
    let mut outline = outline();
    for master in &mut outline.tracks[0].islands[0].masters {
        master.techniques.clear();
    }
    let progress = done(&["alpha", "beta"]);
    let mut fight = GroupFight::start(
        &outline,
        Some(&assessment()),
        lesson,
        &boss(),
        &[Player::Guest(&progress); 2],
        Lang::En,
        Rng::new(1),
    )
    .unwrap();
    let asked = fight.turn().unwrap();
    assert_eq!(choices(&asked.view).len(), 1);
    assert!(!asked.can_help);
    assert_eq!(
        fight.help(helper(&asked), asked.turn),
        Err(GroupRefused::TooFewOptions)
    );
    for asked in play_all(&mut fight) {
        let choices = choices(&asked.view);
        assert!(!choices.iter().any(|option| option.starts_with("rust")));
    }
}

/// All read the room's language, with Portuguese where a text has no other.
#[test]
fn everyone_reads_the_language_of_the_room() {
    let progress = done(&["alpha", "beta"]);
    for (lang, word) in [(Lang::En, "question"), (Lang::Pt, "pergunta")] {
        let mut fight = GroupFight::start(
            &outline(),
            Some(&assessment()),
            lesson,
            &boss(),
            &[account(&progress, None); 2],
            lang,
            Rng::new(1),
        )
        .unwrap();
        for asked in play_all(&mut fight) {
            if let BossView::Question {
                id,
                view: QuestionView::Choice { q, .. },
            } = &asked.view
            {
                assert_eq!(q.as_deref(), Some(format!("{word} {id}").as_str()));
            }
        }
    }
}

#[test]
fn a_help_never_removes_the_right_option() {
    let mut fight = fight_of(2, &assessment());
    // One attack, then one question with options.
    for _ in 0..2 {
        let asked = fight.turn().unwrap();
        for seed in 0..1_000 {
            fight.rng = Rng::new(seed);
            fight.shuffle_turn();
            let right = right_pick(&fight.turn().unwrap().view);
            let first = fight.remove_wrong(asked.turn).unwrap();
            let second = fight.remove_wrong(asked.turn).unwrap();
            assert!(first != right && second != right && first != second);
            // Two of the four are left.
            assert_eq!(
                fight.remove_wrong(asked.turn),
                Err(GroupRefused::TooFewOptions)
            );
        }
        while fight.turn().unwrap().phase == 1 {
            play(&mut fight);
        }
    }
}

/// The places of the removed options vary, so they say nothing.
#[test]
fn a_help_removes_any_wrong_option() {
    let mut fight = fight_of(2, &assessment());
    let asked = fight.turn().unwrap();
    let removed: BTreeSet<String> = (0..50)
        .map(|seed| {
            fight.rng = Rng::new(seed);
            fight.shown.removed.clear();
            format!("{:?}", fight.remove_wrong(asked.turn).unwrap())
        })
        .collect();
    assert_eq!(removed.len(), 3);
}

#[test]
fn two_helps_leave_two_options_and_a_third_is_refused() {
    let mut fight = fight_of(4, &assessment());
    let asked = fight.turn().unwrap();
    let others: Vec<usize> = (0..4).filter(|seat| *seat != asked.seat).collect();

    let first = fight.help(others[0], asked.turn).unwrap();
    assert_eq!((first.helps, first.can_help), (HELPS - 1, true));
    let second = fight.help(others[1], asked.turn).unwrap();
    assert_eq!((second.helps, second.can_help), (HELPS - 1, false));
    assert_eq!(
        fight.help(others[2], asked.turn),
        Err(GroupRefused::TooFewOptions)
    );
    assert_eq!(fight.battle().members()[others[2]].helps, HELPS);

    // The buttons keep their places; a removed one costs nothing.
    let now = fight.turn().unwrap();
    assert_eq!(now.view, asked.view);
    assert!(!now.can_help);
    let before = fight.battle().state();
    for removed in [first.removed, second.removed] {
        assert_eq!(
            fight.answer(asked.seat, asked.turn, &removed).unwrap_err(),
            AnswerRefused::InvalidPick
        );
    }
    assert_eq!(fight.battle().state(), before);
    assert!(play(&mut fight).is_some());
}

#[test]
fn a_removed_option_of_a_question_is_an_invalid_pick() {
    let mut assessment = assessment();
    assessment.bosses[0].attacks.clear();
    let mut fight = fight_of(2, &assessment);
    let asked = fight.turn().unwrap();
    let helped = fight.help(helper(&asked), asked.turn).unwrap();
    assert!(matches!(
        helped.removed,
        BossPick::Answer(Pick::Option(0..=3))
    ));
    assert_eq!(
        fight
            .answer(asked.seat, asked.turn, &helped.removed)
            .unwrap_err(),
        AnswerRefused::InvalidPick
    );
    assert!(play(&mut fight).is_some());
}

#[test]
fn a_line_question_has_nothing_to_remove() {
    let mut assessment = boss_only();
    assessment.bosses[0].attacks.clear();
    assessment.bosses[0]
        .phase2
        .retain(|item| item.id.as_str() == "p2-3");
    let mut fight = fight_of(2, &assessment);
    let asked = fight.turn().unwrap();
    assert!(!asked.can_help);
    assert_eq!(
        fight.remove_wrong(asked.turn),
        Err(GroupRefused::TooFewOptions)
    );
    assert_eq!(
        fight.help(helper(&asked), asked.turn),
        Err(GroupRefused::TooFewOptions)
    );
    assert_eq!(fight.battle().members()[helper(&asked)].helps, HELPS);
    for pick in [Pick::Option(0), Pick::Line(0), Pick::Line(4)] {
        assert_eq!(
            fight
                .answer(asked.seat, asked.turn, &BossPick::Answer(pick))
                .unwrap_err(),
            AnswerRefused::InvalidPick
        );
    }
    assert!(play(&mut fight).is_some());
    assert!(fight.battle().is_over());
}

/// With 3 players, attack 1 of 8 comes back in turn 9, for another seat.
#[test]
fn an_item_that_comes_back_is_asked_anew() {
    let mut fight = fight_of(3, &assessment());
    let first = fight.turn().unwrap();
    let helped = fight.help(helper(&first), first.turn).unwrap();
    let wrong = choices(&first.view)
        .iter()
        .map(|id| BossPick::Technique(TechniqueId::new(id.as_str()).unwrap()))
        .find(|pick| *pick != right_pick(&first.view) && *pick != helped.removed)
        .unwrap();
    let answered = fight.answer(first.seat, first.turn, &wrong).unwrap();
    assert!(!answered.verdict.right);
    assert_eq!(answered.verdict.reveal, right_pick(&first.view));
    assert_eq!(answered.verdict.why, "because");
    assert_eq!(answered.outcome, Outcome::Hurt);
    fight.next_turn(first.turn).unwrap();
    for _ in 0..7 {
        play(&mut fight);
    }

    let again = fight.turn().unwrap();
    assert_eq!(id_of(&again.view), id_of(&first.view));
    assert_ne!(again.seat, first.seat);
    assert!(again.can_help);
    // What was removed for the other player can be picked again.
    let answered = fight
        .answer(again.seat, again.turn, &helped.removed)
        .unwrap();
    assert!(!answered.verdict.right);
}

#[test]
fn late_or_foreign_actions_change_nothing() {
    let mut fight = fight_of(2, &assessment());
    let old = play(&mut fight).unwrap();
    let now = fight.turn().unwrap();
    let state = fight.battle().state();
    // Not even one of the options: the turn is what is wrong.
    let pick = BossPick::Answer(Pick::Line(99));

    assert_eq!(
        fight.answer(now.seat, old.turn, &pick).unwrap_err(),
        AnswerRefused::Fight(GroupRefused::WrongTurn)
    );
    assert_eq!(
        fight.answer(old.seat, now.turn, &pick).unwrap_err(),
        AnswerRefused::Fight(GroupRefused::NotYourTurn)
    );
    assert_eq!(fight.help(old.seat, old.turn), Err(GroupRefused::WrongTurn));
    assert_eq!(fight.remove_wrong(old.turn), Err(GroupRefused::WrongTurn));
    assert_eq!(fight.help(now.seat, now.turn), Err(GroupRefused::OwnTurn));
    assert_eq!(fight.next_turn(old.turn), Err(GroupRefused::WrongTurn));
    assert_eq!(fight.turn(), Some(now));
    assert_eq!(fight.battle().state(), state);
}

#[test]
fn between_two_turns_nothing_is_asked() {
    let mut fight = fight_of(2, &assessment());
    let asked = fight.turn().unwrap();
    assert_eq!(fight.pass(asked.turn), Ok(Passed::Stays));
    assert_eq!(fight.turn(), None);
    assert_eq!(fight.remove_wrong(asked.turn), Err(GroupRefused::WrongTurn));
    fight.next_turn(asked.turn).unwrap();
    assert_ne!(fight.turn().unwrap().seat, asked.seat);
}

#[test]
fn a_player_who_leaves_takes_three_questions() {
    let mut fight = fight_of(2, &assessment());
    let asked = fight.turn().unwrap();
    let left = fight.leave(helper(&asked)).unwrap();
    assert_eq!((left.dropped, left.players), (3, 1));
    let turns = play_all(&mut fight);
    assert_eq!(turns.len(), 12);
    assert!(turns.iter().all(|turn| turn.seat == asked.seat));
    assert_eq!((turns[11].n, turns[11].of), (4, 4));
}

#[test]
fn a_coffee_heals_the_group() {
    let mut fight = fight_of(2, &assessment());
    let asked = fight.turn().unwrap();
    assert_eq!(fight.coffee(0), Err(GroupRefused::FullHealth));
    let right = right_pick(&asked.view);
    let wrong = picks(&fight.shown)
        .into_iter()
        .find(|pick| *pick != right)
        .unwrap();
    fight.answer(asked.seat, asked.turn, &wrong).unwrap();
    assert_eq!(fight.coffee(0), Ok(25));
}

#[test]
fn the_fight_has_the_boss_and_its_lines() {
    let fight = fight_of(2, &assessment());
    assert_eq!(fight.boss(), &boss());
    let start = fight.lines().map(|lines| lines.start.as_str());
    assert_eq!(start, Some("start"));
}

/// Printing a fight shows the options of the turn, as the players see them,
/// and never which one is right or why.
#[test]
fn debug_shows_no_answer() {
    let mut assessment = assessment();
    for (i, attack) in assessment.bosses[0].attacks.iter_mut().enumerate() {
        attack.right = TechniqueId::new(format!("secret-{i}")).unwrap();
    }
    let fight = fight_of(2, &assessment);
    let printed = format!("{fight:?}");
    assert!(printed.contains("attack-1") && printed.contains("p2-1"));
    // The turn's own, among its buttons.
    assert_eq!(printed.matches("secret-").count(), 1);
    for secret in ["because", "answer", "wrong a"] {
        assert!(!printed.contains(secret), "{secret} in {printed}");
    }
}
