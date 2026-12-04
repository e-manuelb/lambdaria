//! Who someone is, according to an identity provider (ADR 023). GitHub is
//! the only real one (Task 7); a fake one stands in for it in the tests and
//! in local `dev-login` builds.

use super::AuthError;

/// Which sign-in service an identity comes from: the `provider` column of
/// `auth_identities` (ADR 026). GitHub is the only one for now.
// Book ch. 6 (enums): the set of providers is closed, so it is an enum and
// not a string. Every `match` on it must handle every variant, so adding
// one later makes the compiler point at each place that needs a decision
// (the allowlist in `sign_in`, for example).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Github,
}

impl Provider {
    /// The value stored in `auth_identities.provider`.
    pub fn as_str(self) -> &'static str {
        match self {
            Provider::Github => "github",
        }
    }

    /// The provider stored as `text`, or `None` for a value this server
    /// does not know.
    // Book ch. 6 (Option): an unknown name is not an error to panic on;
    // the caller decides what `None` means.
    pub fn parse(text: &str) -> Option<Provider> {
        match text {
            "github" => Some(Provider::Github),
            _ => None,
        }
    }
}

/// What the server keeps from the provider: the numeric id, which never
/// changes, and the login, which can be renamed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderUser {
    pub id: i64,
    pub login: String,
}

impl ProviderUser {
    /// The id as stored in `auth_identities.provider_user_id`.
    pub fn provider_user_id(&self) -> String {
        self.id.to_string()
    }
}

/// A sign-in service in the OAuth style: send the browser to
/// [`IdentityProvider::authorize_url`], get a `code` back, and exchange it
/// for the user.
// Book ch. 10 (traits): the login flow is written against this trait, not
// against GitHub, so the tests can plug in a fake that needs no network.
//
// Book ch. 17 (async fn in traits): `exchange` waits on the network, so it
// is an `async fn`, written directly in the trait (no `async_trait` crate).
// The compiler's `async_fn_in_trait` lint warns that callers of a public
// trait can't require the returned future to be `Send`. Here every caller
// uses a concrete provider type, so the compiler sees the real future and
// checks `Send` itself; the warning does not apply.
#[allow(
    async_fn_in_trait,
    reason = "callers use concrete provider types, so Send is checked on the real future"
)]
pub trait IdentityProvider {
    /// Which provider this is, as recorded in `auth_identities`.
    fn provider(&self) -> Provider;

    /// Where to send the browser to sign in, carrying `state` back.
    fn authorize_url(&self, state: &str) -> String;

    /// Exchanges the code the provider sent back for the user it signed in.
    async fn exchange(&self, code: &str) -> Result<ProviderUser, AuthError>;
}

/// A provider with no network: the "code" is the login itself, and the same
/// login always gives the same user. For the tests and for local builds
/// with the `dev-login` feature only; the release build does not contain it.
#[cfg(any(test, feature = "dev-login"))]
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeProvider;

#[cfg(any(test, feature = "dev-login"))]
impl FakeProvider {
    /// The fake user's id: a negative number derived from the login.
    /// GitHub ids are positive, so a fake user can never take a real
    /// user's account.
    pub fn id_of(login: &str) -> i64 {
        use sha2::{Digest, Sha256};
        let hash = Sha256::digest(login.as_bytes());
        let mut first = [0u8; 8];
        first.copy_from_slice(&hash[..8]);
        // `& i64::MAX` clears the sign bit (0 or more), so `-1 - n` is
        // always negative and never overflows.
        -1 - (i64::from_be_bytes(first) & i64::MAX)
    }
}

// Book ch. 10 (implementing a trait): the fake fills in the same two
// methods as the real provider, so the code that uses the trait can't tell
// them apart.
#[cfg(any(test, feature = "dev-login"))]
impl IdentityProvider for FakeProvider {
    /// The fake users are GitHub identities with a negative id: the account
    /// code has one path for both, and a fake id can never match a real
    /// GitHub user (ids there are positive).
    fn provider(&self) -> Provider {
        Provider::Github
    }

    fn authorize_url(&self, state: &str) -> String {
        format!("/auth/dev?state={state}")
    }

    async fn exchange(&self, code: &str) -> Result<ProviderUser, AuthError> {
        // Shaped like a GitHub login: 1 to 39 ASCII letters, digits or `-`.
        let valid = (1..=39).contains(&code.len())
            && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if !valid {
            return Err(AuthError::InvalidCode);
        }
        Ok(ProviderUser {
            id: FakeProvider::id_of(code),
            login: code.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_names_round_trip() {
        assert_eq!(Provider::Github.as_str(), "github");
        assert_eq!(Provider::parse("github"), Some(Provider::Github));
        assert_eq!(Provider::parse("gitlab"), None);
        assert_eq!(Provider::parse("GitHub"), None);
    }

    #[tokio::test]
    async fn fake_maps_a_code_to_a_fixed_user() {
        let alice = FakeProvider.exchange("alice").await.unwrap();
        assert_eq!(alice.login, "alice");
        assert!(alice.id < 0, "{}", alice.id);
        assert_eq!(FakeProvider.exchange("alice").await.unwrap(), alice);
        assert_ne!(FakeProvider.exchange("bob").await.unwrap().id, alice.id);
    }

    #[tokio::test]
    async fn fake_refuses_codes_that_are_not_logins() {
        for code in ["", "a b", "<script>", &"x".repeat(40)] {
            assert!(
                matches!(
                    FakeProvider.exchange(code).await,
                    Err(AuthError::InvalidCode)
                ),
                "{code}"
            );
        }
    }
}
