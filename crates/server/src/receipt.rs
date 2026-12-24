//! Guest receipts (M3 Task 11, ADR 031): what a guest did, signed by the
//! server, kept in the browser and sent back.
//!
//! A guest has no account to store progress in. When a guest finishes a
//! chapter, the server signs a [`Receipt`] with a key only it knows
//! (HMAC-SHA256, RFC 2104), and the browser keeps it. On each new
//! connection the guest sends its receipts back (`ClientMsg::GuestProgress`),
//! and on login it claims them (`POST /me/progress/claim`). The server is
//! the judge: it trusts a receipt only when its own key signed it, it is
//! at most 30 days old, and it names a master or boss guests may play.
//! Anything else is ignored and counted, never refused, so one bad receipt
//! does not lose the others.
//!
//! The key (`server_keys`, migration 0012) is made on first use from the
//! operating system's random source and never leaves the server: no
//! `Debug`, log line, error or message carries it.

use std::fmt;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use lambdaria_shared::content::MasterId;
use lambdaria_shared::lesson::{MasterOutline, Outline};
use lambdaria_shared::progress::{self, Progress};
use lambdaria_shared::study::{MAX_RECEIPTS, Receipt, ReceiptKind};
use sha2::Sha256;
use sqlx::{PgConnection, PgPool};
use tokio::sync::OnceCell;

use crate::db;
use crate::study::{self, Finished};

/// The oldest receipt that still counts: 30 days (the plan's choice 11).
pub const MAX_AGE_SECS: u64 = 30 * 24 * 60 * 60;

/// How far in the future a receipt's time may be and still count: five
/// minutes, for a server whose clock was moved back a little (an NTP fix,
/// a restart on another machine). Every receipt is dated by this server's
/// own clock, so anything later is not one it signed as it stands.
pub const FUTURE_SKEW_SECS: u64 = 5 * 60;

/// The row of `server_keys` that holds the receipts' key.
const KEY_NAME: &str = "receipts";

/// The length of a server key, in bytes: as long as SHA-256's output, as
/// RFC 2104 recommends.
pub(crate) const KEY_LEN: usize = 32;

/// What the receipt text starts with, so a MAC made for something else
/// with the same key can never pass as a receipt, and a new format can
/// change it.
const DOMAIN: &str = "lambdaria-receipt-v1";

/// Where a MAC key comes from.
// Book ch. 10 (traits): the signing and checking code below only needs
// "some bytes to key the MAC with". The trait names that need, and any
// type can meet it: the server's key loaded from the database
// ([`ReceiptKey`]) in production, and a fixed key in the unit tests, so
// they run without a database. Functions take `&impl KeySource`, and the
// compiler makes a copy of each one for the type it is called with.
pub trait KeySource {
    /// The bytes that key the MAC. Never to be logged or sent.
    fn mac_key(&self) -> &[u8];
}

/// The server's receipts key, as read from `server_keys`.
///
/// No `Clone`, no `Serialize`, and a `Debug` that prints no byte of it.
pub struct ReceiptKey([u8; KEY_LEN]);

// Written by hand instead of `#[derive(Debug)]`, which would print the
// bytes: the key may end up inside a `{:?}` of a bigger value (the app's
// state is `Debug`), and must not reach a log that way.
impl fmt::Debug for ReceiptKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReceiptKey(..)")
    }
}

impl KeySource for ReceiptKey {
    fn mac_key(&self) -> &[u8] {
        &self.0
    }
}

impl ReceiptKey {
    /// The receipts key from `pool`, made now if there is none yet. It has
    /// the time limit of [`db::limited`].
    pub async fn load_or_create(pool: &PgPool) -> Result<ReceiptKey, KeyError> {
        db::limited(pool, async |tx| load_or_create_key(tx, KEY_NAME).await)
            .await
            .map(ReceiptKey)
    }
}

/// The key called `name` in `server_keys`, made now if there is none yet.
/// Each use of a key has a name, and so a key, of its own.
///
/// Race-safe: two servers (or two connections) making it at once both
/// try to insert their own random key, the database keeps the first
/// (`ON CONFLICT DO NOTHING`), and both read back that one.
pub(crate) async fn load_or_create_key(
    conn: &mut PgConnection,
    name: &str,
) -> Result<[u8; KEY_LEN], KeyError> {
    let mut fresh = [0u8; KEY_LEN];
    getrandom::fill(&mut fresh).map_err(|_| KeyError::Random)?;
    sqlx::query(
        "INSERT INTO server_keys (name, key) VALUES ($1, $2)
         ON CONFLICT (name) DO NOTHING",
    )
    .bind(name)
    .bind(&fresh[..])
    .execute(&mut *conn)
    .await?;
    // Book ch. 6 (Option): the row is there now; if not, that is an error.
    load_key(conn, name).await?.ok_or(KeyError::Missing)
}

/// The key called `name` in `server_keys`, or `None` if it was never made.
pub(crate) async fn load_key(
    conn: &mut PgConnection,
    name: &str,
) -> Result<Option<[u8; KEY_LEN]>, KeyError> {
    let stored: Option<Vec<u8>> = sqlx::query_scalar("SELECT key FROM server_keys WHERE name = $1")
        .bind(name)
        .fetch_optional(conn)
        .await?;
    let Some(stored) = stored else {
        return Ok(None);
    };
    // Book ch. 8 (slices and arrays): the column is a `Vec<u8>` of any
    // length; `try_from` turns it into a `[u8; 32]` only when it is
    // exactly 32 bytes long.
    let key = <[u8; KEY_LEN]>::try_from(stored.as_slice()).map_err(|_| KeyError::BadLength)?;
    Ok(Some(key))
}

/// Why a server key could not be had. No variant carries a byte of it.
// Book ch. 9 (own error type): one enum for the ways loading can
// fail; `From<sqlx::Error>` lets `?` turn a query error into it.
#[derive(Debug)]
pub enum KeyError {
    Database(sqlx::Error),
    /// The operating system's random source failed.
    Random,
    /// The stored key is not 32 bytes long.
    BadLength,
    /// The key is not stored, and something made with it is.
    Missing,
    /// The lookup took too long.
    TimedOut,
}

impl From<sqlx::Error> for KeyError {
    fn from(error: sqlx::Error) -> Self {
        KeyError::Database(error)
    }
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::Database(error) => write!(f, "server key query failed: {error}"),
            KeyError::Random => f.write_str("no random bytes for a server key"),
            KeyError::BadLength => f.write_str("a stored server key has the wrong length"),
            KeyError::Missing => f.write_str("a server key that is in use is missing"),
            KeyError::TimedOut => f.write_str("a server key lookup took too long"),
        }
    }
}

impl std::error::Error for KeyError {}

/// How long [`KeyStore::get`] waits for the loads of others and still starts
/// one of its own.
const LOAD_PATIENCE: Duration = Duration::from_secs(1);

/// The receipts key, loaded once and then kept in memory: shared by every
/// connection and the claim route through the app's state.
#[derive(Debug, Default)]
pub struct KeyStore {
    /// `None` without a database: then there are no receipts.
    pool: Option<PgPool>,
    key: OnceCell<ReceiptKey>,
}

impl KeyStore {
    pub fn new(pool: Option<PgPool>) -> KeyStore {
        KeyStore {
            pool,
            key: OnceCell::new(),
        }
    }

    /// The key, loading (or making) it the first time. `None` without a
    /// database, or when loading failed (logged; the next call tries
    /// again).
    ///
    /// Calls that come during a load wait for it. When it fails, the cell
    /// lets the next of them load, one at a time, so without a limit the last
    /// of many would wait for all those loads. Whoever has waited longer than
    /// [`LOAD_PATIENCE`] fails instead. So a call ends after that and one
    /// load of 11 seconds at most ([`db::limited`]).
    pub async fn get(&self) -> Option<&ReceiptKey> {
        let pool = self.pool.as_ref()?;
        let asked = Instant::now();
        // Book ch. 13 (closures): it runs only if the key is still missing
        // when this call's turn comes, and borrows `asked` from outside.
        let load = async || {
            if asked.elapsed() > LOAD_PATIENCE {
                return Err(KeyError::TimedOut);
            }
            ReceiptKey::load_or_create(pool).await
        };
        match self.key.get_or_try_init(load).await {
            Ok(key) => Some(key),
            Err(error) => {
                tracing::error!("{error}");
                None
            }
        }
    }
}

/// HMAC-SHA256 of `message` under `key` (RFC 2104), from the `hmac` crate.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = new_mac(key);
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

/// Whether `tag` is the HMAC-SHA256 of `message` under `key`.
///
/// Constant time: `verify_slice` compares every byte of the tag with
/// `subtle`'s constant-time equality, whatever byte differs first, so the
/// time an answer takes tells an attacker nothing about how much of a
/// forged tag was right. A plain `==` on the bytes would stop at the first
/// difference.
pub fn verify_mac(key: &[u8], message: &[u8], tag: &[u8]) -> bool {
    let mut mac = new_mac(key);
    mac.update(message);
    mac.verify_slice(tag).is_ok()
}

fn new_mac(key: &[u8]) -> Hmac<Sha256> {
    // HMAC takes a key of any length (a long one is hashed first), so
    // this never fails; the `Result` comes from the generic `KeyInit`.
    Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length")
}

/// The bytes a receipt's MAC is made over: one field per line, after the
/// domain. Ids are kebab-case, so no field can hold a line break and two
/// different receipts never give the same text.
fn signed_text(kind: &ReceiptKind, issued_at: u64) -> Vec<u8> {
    let text = match kind {
        ReceiptKind::Chapter {
            master,
            chapter,
            extra,
        } => format!(
            "{DOMAIN}\nchapter\n{}\n{chapter}\n{}\n{issued_at}",
            master.as_str(),
            u8::from(*extra)
        ),
        ReceiptKind::Boss { boss } => format!("{DOMAIN}\nboss\n{}\n{issued_at}", boss.as_str()),
    };
    // Book ch. 8 (strings are UTF-8 bytes): `into_bytes` hands over the
    // `String`'s buffer as a `Vec<u8>`, with no copy.
    text.into_bytes()
}

/// `bytes` in lowercase hex, two digits per byte.
pub fn to_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    // Book ch. 8 (bytes): a byte is two 4-bit halves; `>> 4` keeps the
    // high one and `& 0x0f` the low one, each an index into `DIGITS`.
    for &byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

/// The bytes of a hex string (either case), or `None` if it is not hex.
pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    // Book ch. 8 (strings as bytes): hex digits are ASCII, so the text is
    // read byte by byte, two at a time, with no `char` decoding.
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    // Book ch. 13 (iterators): `collect` into an `Option` stops at the
    // first pair that is not hex and gives `None`.
    bytes
        .chunks(2)
        .map(|pair| Some((hex_digit(pair[0])? << 4) | hex_digit(pair[1])?))
        .collect()
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Seconds since the Unix epoch, by the server's clock.
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// A receipt for `kind`, dated `issued_at`, signed with `key`.
pub fn issue(key: &impl KeySource, kind: ReceiptKind, issued_at: u64) -> Receipt {
    let mac = hmac_sha256(key.mac_key(), &signed_text(&kind, issued_at));
    Receipt {
        kind,
        issued_at,
        mac: to_hex(&mac),
    }
}

/// Why a receipt was ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ignored {
    /// The MAC is not hex, or not this server's for this receipt: forged,
    /// changed, or signed with another key.
    Forged,
    /// Older than [`MAX_AGE_SECS`], or dated more than
    /// [`FUTURE_SKEW_SECS`] ahead of the server's clock.
    Expired,
    /// The master or boss is not on an island guests may play, or not in
    /// the content (or the chapter is not one of the master's).
    NotForGuests,
    /// Past the first [`MAX_RECEIPTS`] of one request.
    OverCap,
}

/// Whether `receipt` counts at time `now`: signed with `key`, not
/// expired, and on a guest's island of `outline`.
pub fn check(
    key: &impl KeySource,
    outline: &Outline,
    receipt: &Receipt,
    now: u64,
) -> Result<(), Ignored> {
    let tag = from_hex(&receipt.mac).ok_or(Ignored::Forged)?;
    if !verify_mac(
        key.mac_key(),
        &signed_text(&receipt.kind, receipt.issued_at),
        &tag,
    ) {
        return Err(Ignored::Forged);
    }
    let too_old = now.saturating_sub(receipt.issued_at) > MAX_AGE_SECS;
    let too_new = receipt.issued_at > now.saturating_add(FUTURE_SKEW_SECS);
    if too_old || too_new {
        return Err(Ignored::Expired);
    }
    if !for_guests(outline, &receipt.kind) {
        return Err(Ignored::NotForGuests);
    }
    Ok(())
}

/// Whether `kind` names a chapter or a boss that guests may play now.
fn for_guests(outline: &Outline, kind: &ReceiptKind) -> bool {
    let (island, chapter_ok) = match kind {
        ReceiptKind::Chapter {
            master,
            chapter,
            extra,
        } => match study::find_master(outline, master) {
            Some((island, outline_master)) => {
                (island, chapter_in(outline_master, *chapter, *extra))
            }
            None => return false,
        },
        ReceiptKind::Boss { boss } => {
            let island = outline
                .tracks
                .iter()
                .flat_map(|track| &track.islands)
                .find(|island| island.bosses.iter().any(|b| &b.id == boss));
            match island {
                Some(island) => (&island.island, true),
                None => return false,
            }
        }
    };
    chapter_ok && progress::guest_may_play(outline, island)
}

/// Whether `chapter` is one of `master`'s: a required one (1 to its count),
/// or its extra chapter, if it has one.
fn chapter_in(master: &MasterOutline, chapter: u8, extra: bool) -> bool {
    if extra {
        master.has_extra
    } else {
        (1..=master.required_chapters).contains(&chapter)
    }
}

/// What [`merge`] did with a list of receipts, by outcome: counts only,
/// for the logs and the claim's answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Merged {
    /// Valid receipts, merged into the progress (one that changes
    /// nothing, such as a chapter already done, still counts here).
    pub valid: u32,
    pub forged: u32,
    pub expired: u32,
    pub not_for_guests: u32,
    pub over_cap: u32,
}

impl Merged {
    /// Every receipt that was not merged.
    pub fn ignored(&self) -> u32 {
        self.forged + self.expired + self.not_for_guests + self.over_cap
    }

    fn count(&mut self, outcome: Result<(), Ignored>) {
        let counter = match outcome {
            Ok(()) => &mut self.valid,
            Err(Ignored::Forged) => &mut self.forged,
            Err(Ignored::Expired) => &mut self.expired,
            Err(Ignored::NotForGuests) => &mut self.not_for_guests,
            Err(Ignored::OverCap) => &mut self.over_cap,
        };
        *counter += 1;
    }

    /// Logs the counts, never a receipt, an id or a MAC.
    pub fn log(&self, what: &'static str) {
        let Merged {
            valid,
            forged,
            expired,
            not_for_guests,
            over_cap,
        } = *self;
        tracing::info!(
            what,
            valid,
            forged,
            expired,
            not_for_guests,
            over_cap,
            "receipts read"
        );
    }
}

/// `before` with every valid receipt of `receipts` added, and the counts.
///
/// Progress only grows: a receipt for a chapter already done changes
/// nothing, so merging the same receipts twice gives the same progress.
/// Only the first [`MAX_RECEIPTS`] are read; the rest are counted as
/// [`Ignored::OverCap`].
pub fn merge(
    key: &impl KeySource,
    outline: &Outline,
    before: &Progress,
    receipts: &[Receipt],
    now: u64,
) -> (Progress, Merged) {
    let mut progress = before.clone();
    let mut merged = Merged::default();
    for (i, receipt) in receipts.iter().enumerate() {
        // Book ch. 9 (ignoring and counting bad input): `check` returns a
        // `Result`, but a bad receipt must not stop the others, so there
        // is no `?` here. Each `Err` is counted and the loop goes on.
        let outcome = if i < MAX_RECEIPTS {
            check(key, outline, receipt, now)
        } else {
            Err(Ignored::OverCap)
        };
        merged.count(outcome);
        if outcome.is_ok() {
            progress = add(outline, &progress, &receipt.kind);
        }
    }
    (progress, merged)
}

/// `progress` with what `kind` says was done.
fn add(outline: &Outline, progress: &Progress, kind: &ReceiptKind) -> Progress {
    match kind {
        // The same rule as a chapter finished on this connection, so a
        // receipt can never give more than playing gave.
        ReceiptKind::Chapter {
            master,
            chapter,
            extra,
        } => {
            let finished = Finished {
                master: master.clone(),
                chapter: *chapter,
                extra: *extra,
            };
            study::record(outline, progress, &finished).progress
        }
        ReceiptKind::Boss { boss } => {
            let mut progress = progress.clone();
            progress.bosses.insert(boss.clone());
            progress
        }
    }
}

/// The masters whose chapters differ between `before` and `after`: what a
/// claim must save.
pub fn changed_masters<'a>(before: &Progress, after: &'a Progress) -> Vec<&'a MasterId> {
    after
        .chapters
        .iter()
        .filter(|(master, done)| before.chapters.get(*master) != Some(*done))
        .map(|(master, _)| master)
        .collect()
}

// Book ch. 11 (tests): unit tests live next to the code, in a module
// compiled only for `cargo test`. They use a fixed key (`FakeKey`, through
// the `KeySource` trait) and a hand-made outline, so they need no database.
#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::content::{BossId, IslandRef, TechniqueId, Track};
    use lambdaria_shared::lesson::{BossOutline, IslandOutline, TrackOutline};
    use lambdaria_shared::progress::ChapterProgress;

    /// A key the tests choose.
    struct FakeKey(Vec<u8>);

    impl KeySource for FakeKey {
        fn mac_key(&self) -> &[u8] {
            &self.0
        }
    }

    fn key() -> FakeKey {
        FakeKey(vec![7; 32])
    }

    const NOW: u64 = 1_800_000_000;

    fn m(id: &str) -> MasterId {
        MasterId::new(id).unwrap()
    }

    fn master(id: &str, required: u8) -> MasterOutline {
        MasterOutline {
            id: m(id),
            title: id.to_string(),
            track_titles: Default::default(),
            npc: "Ada".to_string(),
            npc_look: None,
            required_chapters: required,
            has_extra: true,
            techniques: vec![TechniqueId::new(format!("{id}-t")).unwrap()],
        }
    }

    /// Two core islands: Networking (a guest's, with `rtt` and the boss
    /// `lag`) and Algorithms (not a guest's, with `sorting` and `sorter`).
    fn outline() -> Outline {
        let island = |name: &str, order: u16, masters, boss: &str| IslandOutline {
            island: IslandRef::try_from(format!("core/{name}")).unwrap(),
            order,
            name: name.to_string(),
            intro: String::new(),
            masters,
            bosses: vec![BossOutline {
                id: BossId::new(boss).unwrap(),
                name: boss.to_string(),
                requires: Vec::new(),
                requires_bosses: Vec::new(),
            }],
        };
        Outline {
            version: 1,
            tracks: vec![TrackOutline {
                track: Track::Core,
                name: "Core".to_string(),
                islands: vec![
                    island("networking", 1, vec![master("rtt", 2)], "lag"),
                    island("algorithms", 2, vec![master("sorting", 1)], "sorter"),
                ],
            }],
        }
    }

    fn chapter(master: &str, chapter: u8) -> ReceiptKind {
        ReceiptKind::Chapter {
            master: m(master),
            chapter,
            extra: false,
        }
    }

    fn hex(text: &str) -> Vec<u8> {
        from_hex(text).unwrap()
    }

    /// RFC 4231, section 4: test cases 1, 2, 3, 4, 6 and 7 for
    /// HMAC-SHA-256 (case 5 checks a truncated output, which receipts do
    /// not use). A guard on how the crate is called: the key and the
    /// message in the right places, the full 32-byte output.
    #[test]
    fn hmac_matches_rfc4231_vectors() {
        let cases: [(Vec<u8>, Vec<u8>, &str); 6] = [
            (
                vec![0x0b; 20],
                b"Hi There".to_vec(),
                "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
            ),
            (
                b"Jefe".to_vec(),
                b"what do ya want for nothing?".to_vec(),
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
            ),
            (
                vec![0xaa; 20],
                vec![0xdd; 50],
                "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe",
            ),
            (
                (1..=25).collect(),
                vec![0xcd; 50],
                "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b",
            ),
            (
                vec![0xaa; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First".to_vec(),
                "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
            ),
            (
                vec![0xaa; 131],
                b"This is a test using a larger than block-size key and a larger than \
                  block-size data. The key needs to be hashed before being used by the \
                  HMAC algorithm."
                    .to_vec(),
                "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
            ),
        ];
        for (n, (key, data, expected)) in cases.iter().enumerate() {
            assert_eq!(to_hex(&hmac_sha256(key, data)), *expected, "case {n}");
            assert!(verify_mac(key, data, &hex(expected)), "case {n}");
        }
    }

    /// The comparison goes through the crate's `verify_slice`, which is
    /// constant time (`subtle`): it compares the whole tag, so a tag wrong
    /// in its first byte and one wrong only in its last are both refused,
    /// as are a tag cut short, one too long, and an empty one.
    #[test]
    fn mac_compare_is_constant_time() {
        let key = b"key";
        let message = b"message";
        let right = hmac_sha256(key, message);
        assert_eq!(right.len(), 32);
        assert!(verify_mac(key, message, &right));

        let mut first = right.clone();
        first[0] ^= 1;
        assert!(!verify_mac(key, message, &first));
        let mut last = right.clone();
        last[31] ^= 1;
        assert!(!verify_mac(key, message, &last));

        assert!(!verify_mac(key, message, &right[..31]));
        let mut longer = right.clone();
        longer.push(0);
        assert!(!verify_mac(key, message, &longer));
        assert!(!verify_mac(key, message, &[]));
    }

    #[test]
    fn hex_round_trip() {
        assert_eq!(to_hex(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
        assert_eq!(from_hex("000fA5ff"), Some(vec![0x00, 0x0f, 0xa5, 0xff]));
        assert_eq!(from_hex(""), Some(Vec::new()));
        assert_eq!(from_hex("abc"), None);
        assert_eq!(from_hex("zz"), None);
        assert_eq!(from_hex("é1"), None);
    }

    #[test]
    fn receipt_round_trip() {
        let outline = outline();
        let receipt = issue(&key(), chapter("rtt", 1), NOW);
        assert_eq!(receipt.mac.len(), 64);
        assert_eq!(check(&key(), &outline, &receipt, NOW), Ok(()));
        // Through JSON, as the browser keeps it.
        let json = serde_json::to_string(&receipt).unwrap();
        let back: Receipt = serde_json::from_str(&json).unwrap();
        assert_eq!(check(&key(), &outline, &back, NOW + 60), Ok(()));

        let (progress, merged) = merge(&key(), &outline, &Progress::default(), &[back], NOW);
        assert_eq!(
            progress.chapters[&m("rtt")],
            ChapterProgress {
                required_done: 1,
                extra_done: false,
            }
        );
        assert_eq!(merged.valid, 1);
        assert_eq!(merged.ignored(), 0);
        // A boss receipt adds the victory.
        let boss = issue(
            &key(),
            ReceiptKind::Boss {
                boss: BossId::new("lag").unwrap(),
            },
            NOW,
        );
        let (progress, _) = merge(&key(), &outline, &progress, &[boss], NOW);
        assert!(progress.bosses.contains(&BossId::new("lag").unwrap()));
    }

    #[test]
    fn merge_only_grows_and_is_idempotent() {
        let outline = outline();
        let receipts = [
            issue(&key(), chapter("rtt", 2), NOW),
            issue(&key(), chapter("rtt", 1), NOW),
        ];
        let (once, _) = merge(&key(), &outline, &Progress::default(), &receipts, NOW);
        assert_eq!(once.chapters[&m("rtt")].required_done, 2);
        let (twice, merged) = merge(&key(), &outline, &once, &receipts, NOW);
        assert_eq!(twice, once);
        assert_eq!(merged.valid, 2);
        assert!(changed_masters(&once, &twice).is_empty());
        assert_eq!(
            changed_masters(&Progress::default(), &once),
            vec![&m("rtt")]
        );
    }

    #[test]
    fn forged_receipt_is_ignored() {
        let outline = outline();
        let good = issue(&key(), chapter("rtt", 1), NOW);

        // One hex digit of the MAC changed.
        let mut changed_mac = good.clone();
        let flipped = if changed_mac.mac.starts_with('0') {
            "1"
        } else {
            "0"
        };
        changed_mac.mac.replace_range(0..1, flipped);
        // The chapter changed, the MAC kept.
        let mut changed_kind = good.clone();
        changed_kind.kind = chapter("rtt", 2);
        // The time changed, the MAC kept.
        let mut changed_time = good.clone();
        changed_time.issued_at += 1;
        // Not hex, or no MAC at all.
        let mut not_hex = good.clone();
        not_hex.mac = "zz".repeat(32);
        let mut empty = good.clone();
        empty.mac.clear();
        // Signed with another key.
        let other_key = issue(&FakeKey(vec![8; 32]), chapter("rtt", 1), NOW);

        for receipt in [
            &changed_mac,
            &changed_kind,
            &changed_time,
            &not_hex,
            &empty,
            &other_key,
        ] {
            assert_eq!(
                check(&key(), &outline, receipt, NOW),
                Err(Ignored::Forged),
                "{receipt:?}"
            );
        }
        // One forged receipt does not lose the good one next to it.
        let (progress, merged) = merge(
            &key(),
            &outline,
            &Progress::default(),
            &[changed_kind, good],
            NOW,
        );
        assert_eq!(progress.chapters[&m("rtt")].required_done, 1);
        assert_eq!((merged.valid, merged.forged), (1, 1));
    }

    #[test]
    fn old_receipt_is_ignored() {
        let outline = outline();
        let at = |issued_at| {
            check(
                &key(),
                &outline,
                &issue(&key(), chapter("rtt", 1), issued_at),
                NOW,
            )
        };
        assert_eq!(at(NOW - MAX_AGE_SECS), Ok(()));
        assert_eq!(at(NOW - MAX_AGE_SECS - 1), Err(Ignored::Expired));
        assert_eq!(at(0), Err(Ignored::Expired));
        // A little ahead of the clock is fine; further is not.
        assert_eq!(at(NOW + FUTURE_SKEW_SECS), Ok(()));
        assert_eq!(at(NOW + FUTURE_SKEW_SECS + 1), Err(Ignored::Expired));
        assert_eq!(at(u64::MAX), Err(Ignored::Expired));
    }

    #[test]
    fn receipt_beyond_guest_islands_is_ignored() {
        let outline = outline();
        let ignored = |kind| check(&key(), &outline, &issue(&key(), kind, NOW), NOW);
        // Algorithms is the core's second island.
        assert_eq!(ignored(chapter("sorting", 1)), Err(Ignored::NotForGuests));
        assert_eq!(
            ignored(ReceiptKind::Boss {
                boss: BossId::new("sorter").unwrap()
            }),
            Err(Ignored::NotForGuests)
        );
        // Not in the content, or not one of the master's chapters.
        assert_eq!(ignored(chapter("gone", 1)), Err(Ignored::NotForGuests));
        assert_eq!(ignored(chapter("rtt", 0)), Err(Ignored::NotForGuests));
        assert_eq!(ignored(chapter("rtt", 3)), Err(Ignored::NotForGuests));
        assert_eq!(
            ignored(ReceiptKind::Boss {
                boss: BossId::new("nobody").unwrap()
            }),
            Err(Ignored::NotForGuests)
        );
        // The extra chapter of a guest's master counts.
        assert_eq!(
            ignored(ReceiptKind::Chapter {
                master: m("rtt"),
                chapter: 3,
                extra: true,
            }),
            Ok(())
        );
    }

    #[test]
    fn receipts_over_the_cap_are_ignored() {
        let outline = outline();
        let receipt = issue(&key(), chapter("rtt", 1), NOW);
        let many = vec![receipt; MAX_RECEIPTS + 44];
        let (_, merged) = merge(&key(), &outline, &Progress::default(), &many, NOW);
        assert_eq!(merged.valid, 256);
        assert_eq!(merged.over_cap, 44);
        assert_eq!(merged.ignored(), 44);
    }

    /// The key's `Debug` (which a `{:?}` of the app's state would reach)
    /// prints none of its bytes. The integration test `key_is_never_logged`
    /// checks the logs of a whole guest-to-claim flow.
    #[test]
    fn key_debug_prints_no_bytes() {
        let key = ReceiptKey([0xab; KEY_LEN]);
        let printed = format!("{key:?} {:?}", KeyStore::default());
        assert!(!printed.contains("ab"), "{printed}");
        assert!(!printed.contains("171"), "{printed}");
    }
}
