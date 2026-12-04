//! The GitHub identity provider (ADR 023, M2 Task 7).
//!
//! GitHub's OAuth web flow in three steps:
//! 1. the browser goes to [`GitHubSettings::authorize_url`] with our
//!    `client_id` and a random `state`, and asks for no scopes (public
//!    profile only, no e-mail);
//! 2. GitHub sends it back to `/auth/github/callback` with a `code`;
//! 3. the server exchanges the code for an access token at `token_url`,
//!    then reads the user's numeric id and login at `user_url`.
//!
//! The access token is used once, for step 3, and then dropped: it is never
//! stored or logged, and neither is the client secret or the code.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::http::{Request, header};
use http_body_util::{BodyExt, Full, Limited};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::{AuthError, IdentityProvider, Provider, ProviderUser};

/// GitHub's real endpoints, the defaults of [`GitHubSettings::new`].
pub const AUTHORIZE_URL: &str = "https://github.com/login/oauth/authorize";
pub const TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
pub const USER_URL: &str = "https://api.github.com/user";

/// How long one call to GitHub may take, connection included.
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
/// The largest answer read from GitHub; both answers are a few hundred bytes.
const MAX_ANSWER_BYTES: usize = 64 * 1024;
/// GitHub's API refuses requests without a `User-Agent`.
const USER_AGENT: &str = "lambdaria-server";

/// The OAuth app's credentials and GitHub's endpoints.
///
/// The URLs are settings, not constants, so the tests point them at a mock
/// server on `127.0.0.1` and never reach the network.
#[derive(Clone, PartialEq, Eq)]
pub struct GitHubSettings {
    pub client_id: String,
    /// From `LAMBDARIA_GITHUB_CLIENT_SECRET`; never printed (see `Debug`).
    pub client_secret: String,
    pub authorize_url: String,
    pub token_url: String,
    pub user_url: String,
}

impl GitHubSettings {
    /// Settings for GitHub itself, with these credentials.
    pub fn new(client_id: String, client_secret: String) -> GitHubSettings {
        GitHubSettings {
            client_id,
            client_secret,
            authorize_url: AUTHORIZE_URL.to_string(),
            token_url: TOKEN_URL.to_string(),
            user_url: USER_URL.to_string(),
        }
    }
}

// Book ch. 10 (traits): `Debug` by hand, so a `{:?}` of the settings (in a
// log line or a failed test) shows that a secret is set but never shows it.
impl fmt::Debug for GitHubSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GitHubSettings")
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .field("authorize_url", &self.authorize_url)
            .field("token_url", &self.token_url)
            .field("user_url", &self.user_url)
            .finish()
    }
}

/// Why a call to GitHub failed. The variants carry no text from GitHub and
/// no request data, so printing one can never leak a code or a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderError {
    /// No answer within [`CALL_TIMEOUT`].
    Timeout,
    /// The connection or the TLS handshake failed.
    Network,
    /// GitHub answered with this HTTP status instead of 2xx.
    Status(u16),
    /// The answer was too big, not JSON, or missing the expected fields.
    BadAnswer,
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProviderError::Timeout => write!(f, "GitHub did not answer in time"),
            ProviderError::Network => write!(f, "could not reach GitHub"),
            ProviderError::Status(status) => write!(f, "GitHub answered HTTP {status}"),
            ProviderError::BadAnswer => write!(f, "GitHub's answer was not understood"),
        }
    }
}

impl std::error::Error for ProviderError {}

/// The HTTPS client: TLS with the compiled-in Mozilla roots, HTTP/1.1.
type HttpsClient = Client<HttpsConnector<HttpConnector>, Full<Bytes>>;

/// GitHub as an [`IdentityProvider`].
// Book ch. 16 (Arc): the settings are shared, not copied, by every clone
// of the provider; the client already shares its connection pool.
#[derive(Clone)]
pub struct GitHubProvider {
    settings: Arc<GitHubSettings>,
    client: HttpsClient,
}

impl fmt::Debug for GitHubProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The settings' own `Debug` hides the secret.
        f.debug_struct("GitHubProvider")
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

/// GitHub's answer to the code exchange. On success it holds
/// `access_token`; a refused code gets HTTP 200 with `error` instead.
// No `Debug`, on purpose: it holds the access token.
#[derive(Deserialize)]
struct TokenAnswer {
    access_token: Option<String>,
}

/// The two fields of `GET /user` the server keeps (serde ignores the rest).
#[derive(Deserialize)]
struct UserAnswer {
    id: i64,
    login: String,
}

impl GitHubProvider {
    pub fn new(settings: GitHubSettings) -> GitHubProvider {
        let connector = HttpsConnectorBuilder::new()
            .with_webpki_roots()
            // Plain `http://` stays possible for the tests' local mock; the
            // real endpoints above are all `https://`.
            .https_or_http()
            .enable_http1()
            .build();
        GitHubProvider {
            settings: Arc::new(settings),
            client: Client::builder(TokioExecutor::new()).build(connector),
        }
    }

    /// Sends `request` and reads a JSON answer of type `T`.
    // Book ch. 10 (generics): one function for both GitHub calls; `T` is
    // whichever answer type the caller asks for.
    async fn call<T: DeserializeOwned>(
        &self,
        request: Request<Full<Bytes>>,
    ) -> Result<T, ProviderError> {
        // Book ch. 17 (async): `client.request` returns a future; awaiting
        // it inside `timeout` gives up after `CALL_TIMEOUT` while Tokio
        // serves other connections meanwhile.
        let response = tokio::time::timeout(CALL_TIMEOUT, self.client.request(request))
            .await
            .map_err(|_| ProviderError::Timeout)?
            .map_err(|_| ProviderError::Network)?;
        if !response.status().is_success() {
            return Err(ProviderError::Status(response.status().as_u16()));
        }
        // The body arrives in pieces; `collect` awaits them all, and
        // `Limited` stops a huge answer before it fills the memory.
        let body = tokio::time::timeout(
            CALL_TIMEOUT,
            Limited::new(response.into_body(), MAX_ANSWER_BYTES).collect(),
        )
        .await
        .map_err(|_| ProviderError::Timeout)?
        .map_err(|_| ProviderError::BadAnswer)?
        .to_bytes();
        serde_json::from_slice(&body).map_err(|_| ProviderError::BadAnswer)
    }

    /// Exchanges the code for an access token. `Ok(None)`: GitHub refused
    /// the code (expired, already used or made up).
    async fn access_token(&self, code: &str) -> Result<Option<String>, ProviderError> {
        let body = form_body(&[
            ("client_id", &self.settings.client_id),
            ("client_secret", &self.settings.client_secret),
            ("code", code),
        ]);
        let request = Request::post(&self.settings.token_url)
            .header(header::ACCEPT, "application/json")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header(header::USER_AGENT, USER_AGENT)
            .body(Full::new(Bytes::from(body)))
            .map_err(|_| ProviderError::BadAnswer)?;
        let answer: TokenAnswer = self.call(request).await?;
        Ok(answer.access_token.filter(|token| !token.is_empty()))
    }

    /// Reads the signed-in user's numeric id and login.
    async fn user(&self, access_token: &str) -> Result<ProviderUser, ProviderError> {
        let request = Request::get(&self.settings.user_url)
            .header(header::ACCEPT, "application/vnd.github+json")
            .header(header::AUTHORIZATION, format!("Bearer {access_token}"))
            .header(header::USER_AGENT, USER_AGENT)
            .body(Full::new(Bytes::new()))
            .map_err(|_| ProviderError::BadAnswer)?;
        let user: UserAnswer = self.call(request).await?;
        // GitHub ids are positive (fake users are negative, ADR 023), and a
        // login is 1 to 39 letters, digits or `-`. Anything else is not a
        // GitHub answer we trust.
        let login_ok = (1..=39).contains(&user.login.len())
            && user
                .login
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if user.id <= 0 || !login_ok {
            return Err(ProviderError::BadAnswer);
        }
        Ok(ProviderUser {
            id: user.id,
            login: user.login,
        })
    }
}

impl IdentityProvider for GitHubProvider {
    fn provider(&self) -> Provider {
        Provider::Github
    }

    /// GitHub's sign-in page for our app. No `scope` parameter: GitHub then
    /// grants only the public profile (spec 9: no e-mail). No
    /// `redirect_uri` either: GitHub uses the app's registered callback.
    fn authorize_url(&self, state: &str) -> String {
        format!(
            "{}?{}",
            self.settings.authorize_url,
            form_body(&[("client_id", &self.settings.client_id), ("state", state)])
        )
    }

    async fn exchange(&self, code: &str) -> Result<ProviderUser, AuthError> {
        // Book ch. 9 (the ? operator): each `?` returns early with the
        // error converted into `AuthError` by `From<ProviderError>`.
        let token = self
            .access_token(code)
            .await?
            .ok_or(AuthError::InvalidCode)?;
        // Book ch. 17 (async): two awaits in a row, one HTTP call each; the
        // second starts only once the first has its answer.
        Ok(self.user(&token).await?)
    }
}

/// Encodes `name=value` pairs as `application/x-www-form-urlencoded` (also
/// the format of a URL's query string).
// Book ch. 8 (strings): a `String` grows as we push to it; every byte that
// is not a plain letter, digit or one of `-._~` is written as `%XX`.
fn form_body(pairs: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (i, (name, value)) in pairs.iter().enumerate() {
        if i > 0 {
            out.push('&');
        }
        percent_encode(name, &mut out);
        out.push('=');
        percent_encode(value, &mut out);
    }
    out
}

fn percent_encode(text: &str, out: &mut String) {
    // Book ch. 8 (bytes of a string): `bytes()` walks the UTF-8 bytes, so a
    // character such as `é` becomes two `%XX` groups, as the format asks.
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_body_escapes_everything_but_unreserved() {
        assert_eq!(form_body(&[("a", "b-c_d.e~f")]), "a=b-c_d.e~f");
        assert_eq!(
            form_body(&[("x", "a b&c=d/é"), ("y", "")]),
            "x=a%20b%26c%3Dd%2F%C3%A9&y="
        );
    }

    #[test]
    fn authorize_url_asks_for_no_scopes() {
        let github = GitHubProvider::new(GitHubSettings::new(
            "Iv1.abc".to_string(),
            "not-a-real-secret".to_string(),
        ));
        let url = github.authorize_url("f00d");
        assert_eq!(
            url,
            "https://github.com/login/oauth/authorize?client_id=Iv1.abc&state=f00d"
        );
        assert!(!url.contains("scope"));
        assert!(!url.contains("not-a-real-secret"));
    }

    #[test]
    fn debug_hides_the_secret() {
        let settings = GitHubSettings::new("id".to_string(), "not-a-real-secret".to_string());
        let printed = format!("{:?}", GitHubProvider::new(settings));
        assert!(!printed.contains("not-a-real-secret"), "{printed}");
        assert!(printed.contains("<redacted>"), "{printed}");
    }
}
