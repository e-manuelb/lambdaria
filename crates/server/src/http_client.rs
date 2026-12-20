//! The server's outbound HTTPS client, shared by the GitHub login
//! (`auth::github`, ADR 023) and the build mode reader (`build::github`,
//! ADR 042).
//!
//! It adds what every call to GitHub needs: a timeout, a cap on the size of
//! the answer and a `User-Agent`. Callers build the request themselves, with
//! any extra headers, and get back the status, the headers and the body.

use std::time::Duration;

use axum::body::Bytes;
use axum::http::{HeaderMap, HeaderValue, Request, StatusCode, header};
use http_body_util::{BodyExt, Full, Limited};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;

/// How long one call may take, connection included, and again for reading
/// the body.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(10);
/// GitHub's API refuses requests without a `User-Agent`.
pub const USER_AGENT: &str = "lambdaria-server";

/// Why a call failed. No variant carries request data or text from the
/// answer, so printing one never leaks a code or a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpError {
    /// No answer within [`CALL_TIMEOUT`].
    Timeout,
    /// The connection or the TLS handshake failed.
    Network,
    /// The request could not be built, or the answer's body was too big or
    /// broken off.
    BadAnswer,
}

/// What came back: the status, the headers and the whole body.
#[derive(Debug, Clone)]
pub struct HttpAnswer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

/// The HTTPS client: TLS with the compiled-in Mozilla roots, HTTP/1.1.
/// Cloning it is cheap and shares the connection pool.
#[derive(Clone)]
pub struct HttpClient {
    client: Client<HttpsConnector<HttpConnector>, Full<Bytes>>,
    max_body_bytes: usize,
}

impl HttpClient {
    /// A client that reads at most `max_body_bytes` of any answer.
    pub fn new(max_body_bytes: usize) -> HttpClient {
        let connector = HttpsConnectorBuilder::new()
            .with_webpki_roots()
            // Plain `http://` stays possible for the tests' local mock; the
            // real endpoints are all `https://`.
            .https_or_http()
            .enable_http1()
            .build();
        HttpClient {
            client: Client::builder(TokioExecutor::new()).build(connector),
            max_body_bytes,
        }
    }

    /// Sends `request` (adding our `User-Agent` if it has none) and reads
    /// the whole answer, whatever its status.
    pub async fn send(&self, mut request: Request<Full<Bytes>>) -> Result<HttpAnswer, HttpError> {
        request
            .headers_mut()
            .entry(header::USER_AGENT)
            .or_insert(HeaderValue::from_static(USER_AGENT));
        // Book ch. 17 (async): `client.request` returns a future; awaiting
        // it inside `timeout` gives up after `CALL_TIMEOUT` while Tokio
        // serves other connections meanwhile.
        let response = tokio::time::timeout(CALL_TIMEOUT, self.client.request(request))
            .await
            .map_err(|_| HttpError::Timeout)?
            .map_err(|_| HttpError::Network)?;
        let (parts, body) = response.into_parts();
        // The body arrives in pieces; `collect` awaits them all, and
        // `Limited` stops a huge answer before it fills the memory.
        let body = tokio::time::timeout(
            CALL_TIMEOUT,
            Limited::new(body, self.max_body_bytes).collect(),
        )
        .await
        .map_err(|_| HttpError::Timeout)?
        .map_err(|_| HttpError::BadAnswer)?
        .to_bytes();
        Ok(HttpAnswer {
            status: parts.status,
            headers: parts.headers,
            body,
        })
    }
}

/// Writes `text` percent-encoded into `out`: every byte that is not a plain
/// letter, digit or one of `-._~` becomes `%XX`. Used for form bodies,
/// query strings and URL path segments.
pub fn percent_encode(text: &str, out: &mut String) {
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
