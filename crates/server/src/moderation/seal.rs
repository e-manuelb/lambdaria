//! Encryption of a held report's content (M9 Task 7B, ADR 054).
//!
//! [`seal`] turns bytes into a [`Sealed`], which the database may keep, and
//! [`open`] turns it back, only with the same key, for the same report and
//! if no bit of it changed. The keys come from `LAMBDARIA_HOLD_KEYS`
//! ([`HoldKeys`]) and are never stored, logged or sent.

use std::fmt;

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use sha2::{Digest, Sha256};

use crate::receipt::{KEY_LEN, from_hex, to_hex};

/// What the associated data starts with. It is authenticated with the
/// content, so nothing sealed for another use, or in another format, opens
/// here.
const DOMAIN: &str = "lambdaria-held-report-v1";

/// What is hashed before a key to make its id, so that the id is not a plain
/// hash of the key.
const KEY_ID_DOMAIN: &str = "lambdaria-hold-key-id-v1";

/// How many bytes of that hash the id keeps: plenty to tell a few keys apart.
const KEY_ID_LEN: usize = 8;

/// One key, 256 bits.
#[derive(Clone, PartialEq, Eq)]
struct HoldKey([u8; KEY_LEN]);

impl HoldKey {
    fn parse(text: &str) -> Option<HoldKey> {
        // Book ch. 9 (`?` on an `Option`): text that is not hex, or is the
        // wrong length, ends in the same `None`.
        from_hex(text)?.try_into().ok().map(HoldKey)
    }

    /// The name of the key, stored next to what it sealed.
    fn id(&self) -> String {
        let mut hash = Sha256::new();
        hash.update(KEY_ID_DOMAIN);
        hash.update(self.0);
        to_hex(&hash.finalize()[..KEY_ID_LEN])
    }

    /// The key in the form `ring` works with. "Less safe" because the caller
    /// picks the nonces; [`seal`] never uses one twice.
    fn cipher(&self) -> Result<LessSafeKey, SealError> {
        let key = UnboundKey::new(&AES_256_GCM, &self.0).map_err(|_| SealError::Failed)?;
        Ok(LessSafeKey::new(key))
    }
}

/// The keys of held reports: the first one seals, and all of them open what
/// they sealed. None at all is allowed: then nothing can be held.
// Book ch. 5 (the newtype pattern): the bytes are private to this module, so
// no other code can print or store them.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct HoldKeys(Vec<HoldKey>);

impl HoldKeys {
    /// Parses keys of 64 hex digits, separated by commas (spaces around them
    /// are allowed). Empty means no key. `None` if any of them is anything
    /// else: which one, and what it held, is not said.
    pub fn parse(value: &str) -> Option<HoldKeys> {
        let value = value.trim();
        if value.is_empty() {
            return Some(HoldKeys::default());
        }
        // Book ch. 13 (iterators): `collect` into an `Option` stops at the
        // first key that does not read.
        let keys: Option<Vec<HoldKey>> = value
            .split(',')
            .map(|key| HoldKey::parse(key.trim()))
            .collect();
        keys.map(HoldKeys)
    }
}

// By hand, so printing a `Config` or a `Settings` never shows a key, only
// how many there are.
impl fmt::Debug for HoldKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HoldKeys(<{} redacted>)", self.0.len())
    }
}

/// Encrypted content, as `held_reports` keeps it.
#[derive(sqlx::FromRow)]
pub(super) struct Sealed {
    pub key_id: String,
    pub nonce: Vec<u8>,
    pub sealed: Vec<u8>,
}

/// Why something was not sealed or opened. It says nothing about the content
/// or the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SealError {
    /// No key is configured, or not the one this was sealed with.
    NoKey,
    /// It could not be encrypted: no random numbers, in practice.
    Failed,
    /// The content is damaged, or belongs to another report.
    CannotOpen,
}

/// What is authenticated but not stored: which report this belongs to.
fn associated_data(report: i64) -> Aad<Vec<u8>> {
    Aad::from(format!("{DOMAIN}\n{report}").into_bytes())
}

/// Encrypts `content` for `report` with the first key.
pub(super) fn seal(
    keys: &HoldKeys,
    report: i64,
    mut content: Vec<u8>,
) -> Result<Sealed, SealError> {
    let key = keys.0.first().ok_or(SealError::NoKey)?;
    // AES-GCM breaks if one key ever seals twice with one nonce, so each
    // seal gets a random one. It is not a secret.
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce).map_err(|_| SealError::Failed)?;
    // Book ch. 4 (ownership): `content` was moved in and is encrypted where
    // it is, so no plain copy of it is left behind here.
    key.cipher()?
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            associated_data(report),
            &mut content,
        )
        .map_err(|_| SealError::Failed)?;
    Ok(Sealed {
        key_id: key.id(),
        nonce: nonce.to_vec(),
        sealed: content,
    })
}

/// Decrypts what [`seal`] made for `report`.
pub(super) fn open(keys: &HoldKeys, report: i64, stored: Sealed) -> Result<Vec<u8>, SealError> {
    let key = keys.0.iter().find(|key| key.id() == stored.key_id);
    let key = key.ok_or(SealError::NoKey)?;
    let nonce =
        Nonce::try_assume_unique_for_key(&stored.nonce).map_err(|_| SealError::CannotOpen)?;
    let mut content = stored.sealed;
    // The tag at the end is checked first: nothing comes out of content that
    // was changed. What is left is shorter by the tag.
    let len = key
        .cipher()?
        .open_in_place(nonce, associated_data(report), &mut content)
        .map_err(|_| SealError::CannotOpen)?
        .len();
    content.truncate(len);
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fixed keys, for tests only.
    const A: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
    const B: &str = "B2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";
    const TEXT: &[u8] = b"walrus-teapot-9031";

    fn keys(value: &str) -> HoldKeys {
        HoldKeys::parse(value).unwrap()
    }

    fn sealed(value: &str, report: i64) -> Sealed {
        seal(&keys(value), report, TEXT.to_vec()).unwrap()
    }

    #[test]
    fn opens_what_it_sealed() {
        let stored = sealed(A, 7);
        // Longer than the text by the tag, and without the text in it.
        assert_eq!(stored.sealed.len(), TEXT.len() + AES_256_GCM.tag_len());
        assert!(!stored.sealed.windows(6).any(|part| part == &TEXT[..6]));
        assert!(!A.contains(&stored.key_id));
        assert_eq!(open(&keys(A), 7, stored).unwrap(), TEXT);
        // Nothing at all is content too.
        let empty = seal(&keys(A), 7, Vec::new()).unwrap();
        assert_eq!(open(&keys(A), 7, empty), Ok(Vec::new()));
    }

    #[test]
    fn every_seal_has_its_own_nonce() {
        let (first, second) = (sealed(A, 7), sealed(A, 7));
        assert_ne!(first.nonce, second.nonce);
        assert_ne!(first.sealed, second.sealed);
    }

    #[test]
    fn a_changed_key_still_opens_the_old_ones() {
        let old = sealed(A, 7);
        let both = keys(&format!("{B},{A}"));
        // The first one seals from now on.
        let new = seal(&both, 7, TEXT.to_vec()).unwrap();
        assert_eq!(new.key_id, sealed(B, 7).key_id);
        assert_ne!(new.key_id, old.key_id);
        assert_eq!(open(&both, 7, old).unwrap(), TEXT);
        assert_eq!(open(&keys(B), 7, new).unwrap(), TEXT);
    }

    #[test]
    fn no_key_or_another_one_does_not_open() {
        assert_eq!(open(&keys(B), 7, sealed(A, 7)), Err(SealError::NoKey));
        assert_eq!(open(&keys(""), 7, sealed(A, 7)), Err(SealError::NoKey));
        let refused = seal(&keys(""), 7, TEXT.to_vec()).err();
        assert_eq!(refused, Some(SealError::NoKey));
        // Not even if it claims to be the right one.
        let mut stored = sealed(A, 7);
        stored.key_id = keys(B).0[0].id();
        assert_eq!(open(&keys(B), 7, stored), Err(SealError::CannotOpen));
    }

    #[test]
    fn any_change_is_refused() {
        // Another report's.
        let moved = open(&keys(A), 8, sealed(A, 7));
        assert_eq!(moved, Err(SealError::CannotOpen));
        // One bit, anywhere.
        for at in 0..sealed(A, 7).sealed.len() {
            let mut stored = sealed(A, 7);
            stored.sealed[at] ^= 1;
            assert_eq!(open(&keys(A), 7, stored), Err(SealError::CannotOpen));
        }
        let mut stored = sealed(A, 7);
        stored.nonce[0] ^= 1;
        assert_eq!(open(&keys(A), 7, stored), Err(SealError::CannotOpen));
        // Cut short, down to nothing.
        for len in [0, 1, 16, TEXT.len()] {
            let mut stored = sealed(A, 7);
            stored.sealed.truncate(len);
            assert_eq!(open(&keys(A), 7, stored), Err(SealError::CannotOpen));
        }
        let mut stored = sealed(A, 7);
        stored.nonce.pop();
        assert_eq!(open(&keys(A), 7, stored), Err(SealError::CannotOpen));
    }

    #[test]
    fn keys_parse_or_are_refused() {
        for none in ["", "  "] {
            assert!(keys(none).0.is_empty());
        }
        assert_eq!(keys(&format!(" {A} , {B} ")).0.len(), 2);
        let short = &A[2..];
        for bad in [
            short.to_string(),
            format!("{A}00"),
            format!("{A},"),
            format!(",{A}"),
            format!("{A};{B}"),
            format!("{short}zz"),
            "*".to_string(),
        ] {
            assert!(HoldKeys::parse(&bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn debug_shows_no_key() {
        assert_eq!(format!("{:?}", keys(A)), "HoldKeys(<1 redacted>)");
    }
}
