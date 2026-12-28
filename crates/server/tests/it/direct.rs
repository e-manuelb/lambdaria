//! Direct messages between friends (M5 Task 10, ADR 059), with real
//! connections and a real database.

use std::net::SocketAddr;
use std::time::Duration;

use lambdaria_server::Settings;
use lambdaria_server::retention::Rule;
use lambdaria_shared::chat::{ChatRefusal, MessageId};
use lambdaria_shared::direct::{DirectMessage, DirectRefusal, DirectUnread};
use lambdaria_shared::protocol::{ClientMsg, Lang, ReportCategory, ServerMsg};
use sqlx::PgPool;

use crate::support::chat::{
    Player, account, join, next_frame, say, say_and_read, send, settings, spawn_server,
};
use crate::support::moderation::purge;

/// An account and its cookie. `moderation/hiding.rs` uses this and the helpers
/// below that it can see.
pub(crate) struct Person {
    pub(crate) id: i64,
    pub(crate) cookie: String,
}

async fn person(pool: &PgPool, name: &str) -> Person {
    let (id, cookie) = account(pool, name, Lang::Pt, 0).await;
    Person { id, cookie }
}

/// Makes the two friends and gives the handle of the friendship.
pub(crate) async fn befriend(pool: &PgPool, a: &Person, b: &Person) -> String {
    sqlx::query_scalar(
        "INSERT INTO friendships (low_id, high_id) VALUES (LEAST($1, $2), GREATEST($1, $2))
         RETURNING handle::text",
    )
    .bind(a.id)
    .bind(b.id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Stores a line without a connection, `age` seconds old.
pub(crate) async fn stored(pool: &PgPool, from: &Person, to: &Person, text: &str, age: u64) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO direct_messages (sender_id, recipient_id, text, created_at)
         VALUES ($1, $2, $3, clock_timestamp() - make_interval(secs => $4))
         RETURNING id",
    )
    .bind(from.id)
    .bind(to.id)
    .bind(text)
    .bind(age as f64)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Sets the friendships a month and more back, so old lines are part of them.
async fn old_friendships(pool: &PgPool) {
    sqlx::query("UPDATE friendships SET since = now() - interval '90 days'")
        .execute(pool)
        .await
        .unwrap();
}

async fn count(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

const STORED: &str = "SELECT count(*) FROM direct_messages";

/// [`settings`] for a test that sends more requests in a second than the
/// movement limit lets through: one over it is dropped with no answer, so
/// the test would wait for a frame that never comes.
fn fast_requests() -> Settings {
    // Book ch. 5 (struct update): the other fields come from `settings()`.
    Settings {
        moves_per_second: 1_000,
        ..settings()
    }
}

async fn start(pool: &PgPool, settings: Settings) -> SocketAddr {
    spawn_server(settings, Some(pool.clone())).await
}

async fn enter(url: SocketAddr, who: &Person) -> Player {
    join(url, Some(&who.cookie), Lang::Pt).await
}

fn is_direct(msg: &ServerMsg) -> bool {
    matches!(
        msg,
        ServerMsg::DirectUnread { .. }
            | ServerMsg::DirectSent { .. }
            | ServerMsg::DirectPage { .. }
            | ServerMsg::DirectRefused { .. }
    )
}

/// The next direct message frame, skipping every other one.
async fn next_direct(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_frame(&mut player.client).await;
        if is_direct(&msg) {
            return msg;
        }
    }
}

/// The answer to what was just asked: the list of unread conversations may
/// come before it, at any time.
async fn next_answer(player: &mut Player) -> ServerMsg {
    loop {
        match next_direct(player).await {
            ServerMsg::DirectUnread { .. } => {}
            msg => return msg,
        }
    }
}

pub(crate) async fn next_unread(player: &mut Player) -> Vec<DirectUnread> {
    match next_direct(player).await {
        ServerMsg::DirectUnread { conversations } => conversations,
        other => panic!("{other:?}"),
    }
}

/// Sends `text` and gives the stored line.
async fn tell(player: &mut Player, handle: &str, text: &str) -> DirectMessage {
    send_text(player, handle, text).await;
    match next_answer(player).await {
        ServerMsg::DirectSent { message, .. } => message,
        other => panic!("{other:?}"),
    }
}

async fn send_text(player: &mut Player, handle: &str, text: &str) {
    let msg = ClientMsg::SendDirect {
        handle: handle.to_string(),
        text: text.to_string(),
    };
    send(player, msg).await;
}

/// Sends `msg` and gives the reason it is refused with.
async fn refused(player: &mut Player, msg: ClientMsg) -> DirectRefusal {
    send(player, msg).await;
    match next_answer(player).await {
        ServerMsg::DirectRefused { reason, .. } => reason,
        other => panic!("{other:?}"),
    }
}

pub(crate) async fn history(
    player: &mut Player,
    handle: &str,
    before: Option<MessageId>,
) -> (Vec<DirectMessage>, bool) {
    let msg = ClientMsg::DirectHistory {
        handle: handle.to_string(),
        before,
    };
    send(player, msg).await;
    match next_answer(player).await {
        ServerMsg::DirectPage { messages, more, .. } => (messages, more),
        other => panic!("{other:?}"),
    }
}

pub(crate) fn texts(messages: &[DirectMessage]) -> Vec<&str> {
    messages.iter().map(|m| m.text.as_str()).collect()
}

fn say_to(handle: &str) -> ClientMsg {
    ClientMsg::SendDirect {
        handle: handle.to_string(),
        text: "oi".to_string(),
    }
}

pub(crate) fn read_up_to(handle: &str, upto: MessageId) -> ClientMsg {
    ClientMsg::DirectRead {
        handle: handle.to_string(),
        upto,
    }
}

fn history_of(handle: &str) -> ClientMsg {
    ClientMsg::DirectHistory {
        handle: handle.to_string(),
        before: None,
    }
}

/// Fails if a direct message frame arrives in the next moments. It waits
/// longer than the pause between two lists of unread.
async fn assert_no_direct(player: &mut Player) {
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    send(player, ClientMsg::Ping { nonce: 7 }).await;
    loop {
        match next_frame(&mut player.client).await {
            ServerMsg::Pong { nonce: 7 } => return,
            msg if is_direct(&msg) => panic!("unexpected {msg:?}"),
            _ => {}
        }
    }
}

#[sqlx::test]
async fn a_friend_online_hears_of_it_and_reads_it(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let (mut first, mut second) = (enter(url, &ana).await, enter(url, &bia).await);

    let sent = tell(&mut first, &handle, "oi Bia").await;
    assert!(sent.mine);
    assert_eq!(sent.text, "oi Bia");
    let unread = next_unread(&mut second).await;
    let expected = DirectUnread {
        handle: handle.clone(),
        unread: 1,
        last: sent.id,
    };
    assert_eq!(unread, [expected]);
    // The sender has nothing unread.
    assert_no_direct(&mut first).await;

    let (page, more) = history(&mut second, &handle, None).await;
    assert_eq!(
        page,
        [DirectMessage {
            mine: false,
            ..sent
        }]
    );
    assert!(!more);
    send(&mut second, read_up_to(&handle, page[0].id)).await;
    assert_eq!(next_unread(&mut second).await, []);
}

#[sqlx::test]
async fn a_friend_offline_finds_it_and_it_stays_unread(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;
    tell(&mut first, &handle, "um").await;
    let last = tell(&mut first, &handle, "dois").await.id;

    // Unread after one connection and after the next.
    for _ in 0..2 {
        let mut second = enter(url, &bia).await;
        let unread = next_unread(&mut second).await;
        assert_eq!((unread[0].unread, unread[0].last), (2, last));
    }
    // Read up to the first line only, then to the end.
    let mut second = enter(url, &bia).await;
    next_unread(&mut second).await;
    send(&mut second, read_up_to(&handle, MessageId(last.0 - 1))).await;
    assert_eq!(next_unread(&mut second).await[0].unread, 1);
    send(&mut second, read_up_to(&handle, last)).await;
    assert_eq!(next_unread(&mut second).await, []);
    // Nothing unread is said after the next join.
    let mut again = enter(url, &bia).await;
    assert_no_direct(&mut again).await;
    // The sender cannot mark the other's lines read: none of hers are.
    send(&mut first, read_up_to(&handle, last)).await;
    assert_no_direct(&mut first).await;
}

#[sqlx::test]
async fn history_pages_fifty_at_a_time_for_thirty_days(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    old_friendships(&pool).await;
    let month = 30 * 24 * 60 * 60;
    stored(&pool, &ana, &bia, "too old", month + 60).await;
    stored(&pool, &ana, &bia, "almost", month - 60).await;
    for n in 0..119 {
        let (from, to) = if n % 2 == 0 {
            (&ana, &bia)
        } else {
            (&bia, &ana)
        };
        stored(&pool, from, to, &format!("line {n}"), 0).await;
    }
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;

    let (page, more) = history(&mut first, &handle, None).await;
    assert_eq!(page.len(), 50);
    assert!(more);
    assert_eq!((page[0].text.as_str(), page[0].mine), ("line 118", true));
    assert_eq!((page[1].text.as_str(), page[1].mine), ("line 117", false));
    assert!(page.windows(2).all(|p| p[0].id > p[1].id));
    let (second, more) = history(&mut first, &handle, Some(page[49].id)).await;
    assert_eq!(second.len(), 50);
    assert_eq!(second[0].text, "line 68");
    assert!(more);
    let (rest, more) = history(&mut first, &handle, Some(second[49].id)).await;
    assert_eq!(rest.len(), 20);
    assert_eq!(rest.last().unwrap().text, "almost");
    assert!(!more);
    // Exactly one page left says that none is.
    let (last_page, more) = history(&mut first, &handle, Some(page[20].id)).await;
    assert_eq!(last_page.len(), 50);
    assert!(more);

    // The purge takes what history no longer shows, and nothing else.
    assert_eq!(purge(&pool, Rule::DirectMessages).await, 1);
    assert_eq!(count(&pool, STORED).await, 120);
}

#[sqlx::test]
async fn a_removal_or_a_block_closes_the_conversation(pool: PgPool) {
    for block in [false, true] {
        let ana = person(&pool, if block { "Ana" } else { "Caio" }).await;
        let bia = person(&pool, if block { "Bia" } else { "Duda" }).await;
        let handle = befriend(&pool, &ana, &bia).await;
        let url = start(&pool, settings()).await;
        let (mut first, mut second) = (enter(url, &ana).await, enter(url, &bia).await);
        let sent = tell(&mut first, &handle, "antes").await;
        assert_eq!(next_unread(&mut second).await.len(), 1);
        let before = count(&pool, STORED).await;

        let msg = if block {
            ClientMsg::BlockFriend {
                handle: handle.clone(),
            }
        } else {
            ClientMsg::RemoveFriend {
                handle: handle.clone(),
            }
        };
        send(&mut second, msg).await;
        // The unread count goes with the friendship.
        assert_eq!(next_unread(&mut second).await, []);

        for player in [&mut first, &mut second] {
            for msg in [
                say_to(&handle),
                history_of(&handle),
                read_up_to(&handle, sent.id),
            ] {
                let reason = refused(player, msg).await;
                assert_eq!(reason, DirectRefusal::NotAvailable, "block: {block}");
            }
        }
        // The rows stay for the purge.
        assert_eq!(count(&pool, STORED).await, before);

        // Friends again (as after an unblock): the old lines stay hidden.
        sqlx::query("DELETE FROM blocks")
            .execute(&pool)
            .await
            .unwrap();
        let again = befriend(&pool, &ana, &bia).await;
        assert_eq!(history(&mut first, &again, None).await, (vec![], false));
        let mut back = enter(url, &bia).await;
        assert_no_direct(&mut back).await;
    }
}

/// The friendship ends while the insert waits for the lock of the pair: the
/// message is not stored.
#[sqlx::test]
async fn a_removal_under_way_wins_over_a_message(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;

    let mut removal = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts WHERE id IN ($1, $2) ORDER BY id FOR NO KEY UPDATE")
        .bind(ana.id)
        .bind(bia.id)
        .fetch_all(&mut *removal)
        .await
        .unwrap();
    send_text(&mut first, &handle, "tarde").await;
    let blocked = async {
        while count(
            &pool,
            "SELECT count(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .await
            == 0
        {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(5), blocked)
        .await
        .expect("the insert waits for the pair");
    // The connection goes on meanwhile.
    send(&mut first, ClientMsg::Ping { nonce: 1 }).await;
    while next_frame(&mut first.client).await != (ServerMsg::Pong { nonce: 1 }) {}
    sqlx::query("DELETE FROM friendships")
        .execute(&mut *removal)
        .await
        .unwrap();
    removal.commit().await.unwrap();

    match next_direct(&mut first).await {
        ServerMsg::DirectRefused { reason, .. } => {
            assert_eq!(reason, DirectRefusal::NotAvailable);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(count(&pool, STORED).await, 0);
}

#[sqlx::test]
async fn a_removal_under_way_wins_over_a_report(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let line = stored(&pool, &bia, &ana, "cedo", 0).await;
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;

    let mut removal = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts WHERE id IN ($1, $2) ORDER BY id FOR NO KEY UPDATE")
        .bind(ana.id)
        .bind(bia.id)
        .fetch_all(&mut *removal)
        .await
        .unwrap();
    send(&mut first, report_of(&handle, MessageId(line), false)).await;
    let blocked = async {
        while count(
            &pool,
            "SELECT count(*) FROM pg_stat_activity
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .await
            == 0
        {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(5), blocked)
        .await
        .expect("the report waits for the pair");
    // The connection goes on meanwhile.
    send(&mut first, ClientMsg::Ping { nonce: 1 }).await;
    while next_frame(&mut first.client).await != (ServerMsg::Pong { nonce: 1 }) {}
    sqlx::query("DELETE FROM friendships")
        .execute(&mut *removal)
        .await
        .unwrap();
    removal.commit().await.unwrap();

    assert_eq!(report_answer(&mut first).await, invalid());
    assert_eq!(count(&pool, "SELECT count(*) FROM reports").await, 0);
}

#[sqlx::test]
async fn another_persons_conversation_cannot_be_read_or_reported(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let caio = person(&pool, "Caio").await;
    let handle = befriend(&pool, &ana, &bia).await;
    let line = MessageId(stored(&pool, &ana, &bia, "segredo", 0).await);
    let url = start(&pool, fast_requests()).await;
    let mut third = enter(url, &caio).await;
    let mut guest = join(url, None, Lang::Pt).await;

    // Another pair's handle, one of nobody and text that is no handle.
    for forged in [
        handle.as_str(),
        "00000000-0000-0000-0000-000000000000",
        "nope",
        "",
    ] {
        for msg in [say_to(forged), history_of(forged), read_up_to(forged, line)] {
            let reason = refused(&mut third, msg).await;
            assert_eq!(reason, DirectRefusal::NotAvailable, "{forged:?}");
        }
        send(&mut third, report_of(forged, line, false)).await;
        assert_eq!(report_answer(&mut third).await, invalid());
    }
    let why = ChatRefusal::Guest;
    for msg in [say_to(&handle), history_of(&handle)] {
        assert_eq!(refused(&mut guest, msg).await, DirectRefusal::Chat { why });
    }
    send(&mut guest, report_of(&handle, line, false)).await;
    assert_eq!(
        report_answer(&mut guest).await,
        ServerMsg::ChatRefused { reason: why }
    );
    assert_eq!(count(&pool, "SELECT count(*) FROM reports").await, 0);
    assert_eq!(count(&pool, STORED).await, 1);
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM direct_messages WHERE read_at IS NULL"
        )
        .await,
        1
    );
}

#[sqlx::test]
async fn a_mute_hides_the_muted_friends_messages(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let (mut first, mut second) = (enter(url, &ana).await, enter(url, &bia).await);
    tell(&mut first, &handle, "antes").await;
    assert_eq!(next_unread(&mut second).await.len(), 1);

    let msg = ClientMsg::MuteFriend {
        handle: handle.clone(),
    };
    send(&mut second, msg).await;
    assert_eq!(next_unread(&mut second).await, []);
    // The muted friend is told nothing: it is stored and echoed.
    let hidden = tell(&mut first, &handle, "depois").await;
    // A read mark over a line that is not shown leaves it unread.
    send(&mut second, read_up_to(&handle, hidden.id)).await;
    assert_no_direct(&mut second).await;
    assert_eq!(history(&mut second, &handle, None).await.0, []);
    // The muter's own lines stay, and the muted one still reads all.
    tell(&mut second, &handle, "resposta").await;
    let (page, _) = history(&mut second, &handle, None).await;
    assert_eq!(texts(&page), ["resposta"]);
    // The muted friend has the reply unread and sees all three lines.
    assert_eq!(next_unread(&mut first).await.len(), 1);
    let (page, _) = history(&mut first, &handle, None).await;
    assert_eq!(texts(&page), ["resposta", "depois", "antes"]);

    sqlx::query("DELETE FROM mutes")
        .execute(&pool)
        .await
        .unwrap();
    let (page, _) = history(&mut second, &handle, None).await;
    assert_eq!(texts(&page), ["resposta", "depois", "antes"]);
    // Both of Ana's lines: the mark passed over them while they were hidden.
    let unread =
        "SELECT count(*) FROM direct_messages WHERE read_at IS NULL AND text <> 'resposta'";
    assert_eq!(count(&pool, unread).await, 2);
}

/// A report reaches only what the conversation shows: nothing from before
/// the friendship, and nothing older than 30 days.
#[sqlx::test]
async fn a_report_takes_nothing_the_conversation_does_not_show(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    sqlx::query("UPDATE friendships SET since = now() - interval '20 days'")
        .execute(&pool)
        .await
        .unwrap();
    let day = 24 * 60 * 60;
    let before_friends = stored(&pool, &bia, &ana, "antes", 25 * day).await;
    let shown = stored(&pool, &bia, &ana, "agora", 0).await;
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;
    send(
        &mut first,
        report_of(&handle, MessageId(before_friends), false),
    )
    .await;
    assert_eq!(report_answer(&mut first).await, invalid());
    send(&mut first, report_of(&handle, MessageId(shown), false)).await;
    assert_eq!(report_answer(&mut first).await, ServerMsg::Reported);
    let copied: Vec<String> = sqlx::query_scalar("SELECT text FROM report_messages")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(copied, ["agora"]);

    // Older than 30 days, in a friendship older than that.
    old_friendships(&pool).await;
    let expired = stored(&pool, &bia, &ana, "vencida", 31 * day).await;
    let after = stored(&pool, &bia, &ana, "depois", 0).await;
    send(&mut first, report_of(&handle, MessageId(expired), false)).await;
    assert_eq!(report_answer(&mut first).await, invalid());
    send(&mut first, report_of(&handle, MessageId(after), false)).await;
    assert_eq!(report_answer(&mut first).await, ServerMsg::Reported);
    let copied: i64 = count(
        &pool,
        "SELECT count(*) FROM report_messages WHERE text = 'vencida'",
    )
    .await;
    assert_eq!(copied, 0);
}

#[sqlx::test]
async fn the_word_filter_and_the_text_rules_are_those_of_the_chat(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;

    let sent = tell(&mut first, &handle, "oi idiota i\u{200B}diot").await;
    assert_eq!(sent.text, "oi •••••• •••••");
    let text: String = sqlx::query_scalar("SELECT text FROM direct_messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(text, sent.text);
    let why = ChatRefusal::Invalid;
    for bad in ["   ".to_string(), "a".repeat(201)] {
        let msg = ClientMsg::SendDirect {
            handle: handle.clone(),
            text: bad,
        };
        assert_eq!(refused(&mut first, msg).await, DirectRefusal::Chat { why });
    }
    assert_eq!(count(&pool, STORED).await, 1);
}

#[sqlx::test]
async fn both_chats_share_one_limit(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let two = Settings {
        chat_messages: 2,
        ..settings()
    };
    let url = start(&pool, two).await;
    let mut first = enter(url, &ana).await;

    // One in the room and one direct take the two tokens.
    say_and_read(&mut first, "na praça").await;
    tell(&mut first, &handle, "só nós").await;
    let reason = refused(&mut first, say_to(&handle)).await;
    let slow = |why| matches!(why, ChatRefusal::SlowDown { .. });
    assert!(
        matches!(reason, DirectRefusal::Chat { why } if slow(why)),
        "{reason:?}"
    );
    say(&mut first, "de novo").await;
    loop {
        match next_frame(&mut first.client).await {
            ServerMsg::ChatRefused { reason } => break assert!(slow(reason), "{reason:?}"),
            ServerMsg::Said { .. } => panic!("over the limit"),
            _ => {}
        }
    }
    assert_eq!(count(&pool, STORED).await, 1);
}

#[sqlx::test]
async fn a_new_account_waits_here_too(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let waiting = Settings {
        new_account_chat_wait: Duration::from_secs(3_600),
        ..settings()
    };
    let url = start(&pool, waiting).await;
    let mut first = enter(url, &ana).await;
    let reason = refused(&mut first, say_to(&handle)).await;
    assert!(
        matches!(
            reason,
            DirectRefusal::Chat {
                why: ChatRefusal::NewAccount { .. }
            }
        ),
        "{reason:?}"
    );
    assert_eq!(count(&pool, STORED).await, 0);
}

/// The mute is stored after the join, so only the insert can stop it.
#[sqlx::test]
async fn a_chat_mute_stops_direct_messages(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;
    tell(&mut first, &handle, "antes").await;
    sqlx::query(
        "INSERT INTO sanctions (account_id, kind, rule, message, starts_at, ends_at)
         VALUES ($1, 'chat_mute', 'spam', 'x', now(), now() + interval '1 hour')",
    )
    .bind(ana.id)
    .execute(&pool)
    .await
    .unwrap();

    let reason = refused(&mut first, say_to(&handle)).await;
    assert!(
        matches!(
            reason,
            DirectRefusal::Chat {
                why: ChatRefusal::Muted { .. }
            }
        ),
        "{reason:?}"
    );
    assert_eq!(count(&pool, STORED).await, 1);
}

fn report_of(handle: &str, msg: MessageId, also_mute: bool) -> ClientMsg {
    ClientMsg::ReportDirect {
        handle: handle.to_string(),
        msg,
        category: Some(ReportCategory::Harassment),
        details: Some("veja".to_string()),
        also_mute,
    }
}

async fn report_answer(player: &mut Player) -> ServerMsg {
    loop {
        let msg = next_frame(&mut player.client).await;
        if matches!(msg, ServerMsg::Reported | ServerMsg::ChatRefused { .. }) {
            return msg;
        }
    }
}

fn invalid() -> ServerMsg {
    ServerMsg::ChatRefused {
        reason: ChatRefusal::Invalid,
    }
}

#[sqlx::test]
async fn a_report_copies_the_line_and_twenty_before_it(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let caio = person(&pool, "Caio").await;
    let handle = befriend(&pool, &ana, &bia).await;
    befriend(&pool, &ana, &caio).await;
    let mut lines = Vec::new();
    for n in 0..30 {
        let (from, to) = if n % 2 == 0 {
            (&bia, &ana)
        } else {
            (&ana, &bia)
        };
        lines.push(stored(&pool, from, to, &format!("line {n}"), 0).await);
        // Another conversation in between, which must not be copied.
        stored(&pool, &caio, &ana, "outra", 0).await;
    }
    let other = stored(&pool, &caio, &ana, "outra", 0).await;
    let url = start(&pool, fast_requests()).await;
    let mut first = enter(url, &ana).await;

    // Her own line, a line of another conversation and no line at all.
    for msg in [lines[1], other, 9_999] {
        send(&mut first, report_of(&handle, MessageId(msg), false)).await;
        assert_eq!(report_answer(&mut first).await, invalid(), "{msg}");
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM reports").await, 0);

    send(&mut first, report_of(&handle, MessageId(lines[28]), true)).await;
    assert_eq!(report_answer(&mut first).await, ServerMsg::Reported);
    let (reported, room, message, details): (i64, String, i64, String) = sqlx::query_as(
        "SELECT reported_id, room, message_id, details FROM reports WHERE reporter_id = $1",
    )
    .bind(ana.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (reported, room.as_str(), message, details.as_str()),
        (bia.id, "direct", lines[28], "veja")
    );
    let copied: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT message_id, account_id, text FROM report_messages ORDER BY message_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let expected: Vec<(i64, i64, String)> = (8..=28)
        .map(|n| {
            let from = if n % 2 == 0 { bia.id } else { ana.id };
            (lines[n], from, format!("line {n}"))
        })
        .collect();
    assert_eq!(copied, expected);
    // With the mute asked for.
    let muted = async {
        while count(&pool, "SELECT count(*) FROM mutes").await == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(5), muted)
        .await
        .expect("the mute is stored");

    // Ten an hour, counted with the room's.
    for _ in 1..10 {
        send(&mut first, report_of(&handle, MessageId(lines[0]), false)).await;
        assert_eq!(report_answer(&mut first).await, ServerMsg::Reported);
    }
    send(&mut first, report_of(&handle, MessageId(lines[0]), false)).await;
    assert!(matches!(
        report_answer(&mut first).await,
        ServerMsg::ChatRefused {
            reason: ChatRefusal::SlowDown { .. }
        }
    ));
    assert_eq!(count(&pool, "SELECT count(*) FROM reports").await, 10);
}

/// A burst while the database is locked is answered and drops nobody.
#[sqlx::test]
async fn a_burst_on_a_slow_database_drops_nobody(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let mut first = enter(url, &ana).await;
    let mut held = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE direct_messages IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *held)
        .await
        .unwrap();

    for _ in 0..20 {
        send(&mut first, history_of(&handle)).await;
    }
    // Over the queue: refused at once, while the database is still locked.
    let why = ChatRefusal::SlowDown {
        retry_after_secs: 1,
    };
    match next_direct(&mut first).await {
        ServerMsg::DirectRefused { reason, .. } => {
            assert_eq!(reason, DirectRefusal::Chat { why });
        }
        other => panic!("{other:?}"),
    }
    send(&mut first, ClientMsg::Ping { nonce: 2 }).await;
    while next_frame(&mut first.client).await != (ServerMsg::Pong { nonce: 2 }) {}
}

/// An older client never sends the new messages and drops the ones it is
/// sent: its connection goes on working when a direct message arrives.
#[sqlx::test]
async fn an_older_client_keeps_working(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let handle = befriend(&pool, &ana, &bia).await;
    let url = start(&pool, settings()).await;
    let mut old = enter(url, &bia).await;
    let mut new = enter(url, &ana).await;
    tell(&mut new, &handle, "oi").await;
    // It is told, and skips that.
    assert_eq!(next_unread(&mut old).await.len(), 1);
    send(&mut old, ClientMsg::Ping { nonce: 3 }).await;
    loop {
        if next_frame(&mut old.client).await == (ServerMsg::Pong { nonce: 3 }) {
            break;
        }
    }
    say(&mut old, "oi").await;
    loop {
        if matches!(next_frame(&mut new.client).await, ServerMsg::Said { .. }) {
            break;
        }
    }
}
