//! Who someone is, according to an identity provider (ADR 023). GitHub is
//! the only real one (Task 7); a fake one stands in for it in the tests and
//! in local `dev-login` builds.

use super::AuthError;

/// What the server keeps from the provider: the numeric id, which never
/// changes, and the login, which can be renamed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderUser {
    pub id: i64,
    pub login: String,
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
