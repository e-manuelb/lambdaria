+++
title = "OAuth 2 and OpenID Connect"
npc = "Chancellor Aurélia"
hello = [
  "So you want to act on someone else's behalf? They come to me, not to you.",
  "I check who they are and draw up a safe-conduct that opens only what they allowed.",
]
after = "A safe-conduct names its recipient. A gate that accepts one meant for another castle is no gate."

[techniques.pkce]
name = "PKCE with S256"
desc = "The challenge is the SHA-256 of the verifier; an intercepted code is useless without the verifier, which only appears at the exchange."

[techniques.check-aud]
name = "Check aud"
desc = "The API accepts only a token whose aud is itself; a valid signature says who issued it, not who it is for."

[techniques.client-credentials]
name = "Client credentials in the job"
desc = "A service with no user authenticates as itself, with minimal scopes, and never with a person's password."
+++

# Delegate without handing over the password

- The user types the password only on the authorization server; the app receives a single-use code and swaps it for tokens in a direct call.
- Front channel is the redirect through the browser, where everything leaks. Back channel is POST /token: only through it do code_verifier and client_secret travel.
- With PKCE the app sends only the challenge, the hash of the verifier. An intercepted code is useless without the verifier.
- The secret proves which app swaps the code, not which session started the flow. PKCE ties the code to the session and stops code injection.

## ideia.md

```md
# Delegate without handing over the password
Four roles: **user**, **client** (the app), **authorization server** and **resource server** (the API).
The password is typed **only on the authorization server**. The app never sees it.
**Front channel**: redirect through the browser, visible. **Back channel**: direct POST /token, server to server.
The app receives a short, single-use **code** and swaps it for tokens on the back channel.
**PKCE** (Proof Key for Code Exchange): the app keeps the **verifier** and sends only the **challenge** = BASE64URL(SHA-256(verifier)).
```

```notes
4 = "state: a random value for the session that comes back on the callback; it's the redirect's CSRF (Cross-Site Request Forgery) protection."
5 = "The verifier is born at every login; the client_secret is the same for all and only proves which app swaps the code."
6 = "S256 only: the plain method puts the verifier itself in the URL."
```

```panel
kind = "flow"
title = "The authorization code flow with PKCE"
caption = "Only the last hop skips the browser: that's where the verifier appears."
steps = [
  "App: generates verifier, challenge and state",
  "Browser → GET /authorize",
  "User logs in and consents on the authorization server",
  "Redirect → /callback",
  "App → POST /token",
  "access_token, id_token, refresh_token",
]
```

## Pkce.java

```java
import static java.nio.charset.StandardCharsets.US_ASCII;

import java.security.MessageDigest;
import java.util.*;

public class Pkce {
    static String s256(String verifier)
            throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(verifier.getBytes(US_ASCII));
        return Base64.getUrlEncoder()
            .withoutPadding().encodeToString(h);
    }

    // the server keeps each code's challenge
    static Map<String, String> codes =
        new HashMap<>();

    static String exchange(String code, String ver)
            throws Exception {
        String ch = codes.remove(code); // single use
        if (ch == null) return "400 code already used";
        if (ver == null || !s256(ver).equals(ch))
            return "400 invalid_grant";
        return "200 tokens";
    }

    public static void main(String[] args)
            throws Exception {
        // verifier from RFC 7636, appendix B
        String v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r"
            + "_wW1gFWFOEjXk";
        String ch = s256(v);
        System.out.println("challenge: " + ch);
        codes.put("c1", ch);
        System.out.println("attacker:   "
            + exchange("c1", null));
        codes.put("c2", ch);
        System.out.println("legitimate: "
            + exchange("c2", v));
        System.out.println("replay:     "
            + exchange("c2", v));
    }
}
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
attacker:   400 invalid_grant
legitimate: 200 tokens
replay:     400 code already used
```

```notes
21 = "Single use: the code vanishes on the 1st exchange, right or wrong."
36 = "The code arrived through the redirect; the verifier never went through there."
```

```python name=pkce.py
from base64 import urlsafe_b64encode
from hashlib import sha256


def s256(verifier: str) -> str:
    h = sha256(verifier.encode("ascii")).digest()
    return urlsafe_b64encode(h).decode().rstrip("=")


# the server keeps each code's challenge
codes: dict[str, str] = {}


def exchange(code: str, ver: str | None) -> str:
    ch = codes.pop(code, None)  # single use
    if ch is None:
        return "400 code already used"
    if ver is None or s256(ver) != ch:
        return "400 invalid_grant"
    return "200 tokens"


# verifier from RFC 7636, appendix B
v = ("dBjftJeZ4CVP-mB92K27uhbUJU1p1r"
     "_wW1gFWFOEjXk")
ch = s256(v)
print("challenge:", ch)
codes["c1"] = ch
print("attacker:  ", exchange("c1", None))
codes["c2"] = ch
print("legitimate:", exchange("c2", v))
print("replay:    ", exchange("c2", v))
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
attacker:   400 invalid_grant
legitimate: 200 tokens
replay:     400 code already used
```

```notes
15 = "Single use: the code vanishes on the 1st exchange, right or wrong."
28 = "The code arrived through the redirect; the verifier never went through there."
```

```go name=pkce.go
package main

import (
	"crypto/sha256"
	"encoding/base64"
	"fmt"
)

func s256(verifier string) string {
	h := sha256.Sum256([]byte(verifier))
	return base64.RawURLEncoding.EncodeToString(h[:])
}

// the server keeps each code's challenge
var codes = map[string]string{}

func exchange(code, ver string) string {
	ch, ok := codes[code]
	delete(codes, code) // single use
	if !ok {
		return "400 code already used"
	}
	if ver == "" || s256(ver) != ch {
		return "400 invalid_grant"
	}
	return "200 tokens"
}

func main() {
	// verifier from RFC 7636, appendix B
	v := "dBjftJeZ4CVP-mB92K27uhbUJU1p1r" +
		"_wW1gFWFOEjXk"
	ch := s256(v)
	fmt.Println("challenge: " + ch)
	codes["c1"] = ch
	fmt.Println("attacker:   " + exchange("c1", ""))
	codes["c2"] = ch
	fmt.Println("legitimate: " + exchange("c2", v))
	fmt.Println("replay:     " + exchange("c2", v))
}
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
attacker:   400 invalid_grant
legitimate: 200 tokens
replay:     400 code already used
```

```notes
19 = "Single use: the code vanishes on the 1st exchange, right or wrong."
38 = "The code arrived through the redirect; the verifier never went through there."
```

```typescript name=pkce.ts
import { createHash } from "node:crypto";

const s256 = (verifier: string): string =>
  createHash("sha256")
    .update(verifier, "ascii")
    .digest("base64url");

// the server keeps each code's challenge
const codes = new Map<string, string>();

function exchange(code: string,
    verifier?: string): string {
  const challenge = codes.get(code);
  codes.delete(code); // single use
  if (challenge === undefined)
    return "400 code already used";
  if (!verifier || s256(verifier) !== challenge)
    return "400 invalid_grant";
  return "200 tokens";
}

// verifier from appendix B of RFC 7636
const v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r"
  + "_wW1gFWFOEjXk";
const ch = s256(v);
console.log(`challenge: ${ch}`);
codes.set("c1", ch);
console.log(`attacker:   ${exchange("c1")}`);
codes.set("c2", ch);
console.log(`legitimate: ${exchange("c2", v)}`);
console.log(`replay:     ${exchange("c2", v)}`);
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
attacker:   400 invalid_grant
legitimate: 200 tokens
replay:     400 code already used
```

```notes
14 = "Single use: the code vanishes on the 1st exchange, right or wrong."
30 = "The code arrived through the redirect; the verifier never went through it."
```

```kotlin name=pkce.kt
import java.security.MessageDigest
import kotlin.io.encoding.Base64

val B64URL = Base64.UrlSafe
    .withPadding(Base64.PaddingOption.ABSENT)

fun s256(verifier: String): String {
    val h = MessageDigest.getInstance("SHA-256")
        .digest(verifier.toByteArray(Charsets.US_ASCII))
    return B64URL.encode(h)
}

// the server keeps each code's challenge
val codes = mutableMapOf<String, String>()

fun exchange(code: String, ver: String?): String {
    val ch = codes.remove(code) // single use
        ?: return "400 code already used"
    if (ver == null || s256(ver) != ch)
        return "400 invalid_grant"
    return "200 tokens"
}

fun main() {
    // verifier from RFC 7636, appendix B
    val v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r" +
        "_wW1gFWFOEjXk"
    val ch = s256(v)
    println("challenge: $ch")
    codes["c1"] = ch
    println("attacker:   ${exchange("c1", null)}")
    codes["c2"] = ch
    println("legitimate: ${exchange("c2", v)}")
    println("replay:     ${exchange("c2", v)}")
}
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
attacker:   400 invalid_grant
legitimate: 200 tokens
replay:     400 code already used
```

```notes
17 = "Single use: the code vanishes on the 1st exchange, right or wrong."
31 = "The code arrived through the redirect; the verifier never went through there."
```

```ruby name=pkce.rb
require "digest"

def s256(verifier)
  Digest::SHA256.base64digest(verifier)
                .tr("+/", "-_").delete("=")
end

# the server keeps each code's challenge
def exchange(codes, code, verifier)
  challenge = codes.delete(code) # single use
  return "400 code already used" unless challenge
  return "400 invalid_grant" unless verifier && s256(verifier) == challenge

  "200 tokens"
end

# verifier from RFC 7636, appendix B
v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r" \
    "_wW1gFWFOEjXk"
challenge = s256(v)
puts "challenge: #{challenge}"
codes = { "c1" => challenge, "c2" => challenge }
puts "attacker:   #{exchange(codes, "c1", nil)}"
puts "legitimate: #{exchange(codes, "c2", v)}"
puts "replay:     #{exchange(codes, "c2", v)}"
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
attacker:   400 invalid_grant
legitimate: 200 tokens
replay:     400 code already used
```

```notes
12 = "Single use: the code vanishes on the 1st exchange, right or wrong."
23 = "The code arrived through the redirect; the verifier never went through there."
```

```panel
kind = "table"
title = "What travels where"
header = ["Value", "Channel", "If it leaks"]
rows = [
  ["`code`", "front (URL)", "useless without the verifier"],
  ["`code_challenge`", "front", "one-way hash, doesn't reveal the verifier"],
  ["`code_verifier`", "back (POST /token)", "never in the URL"],
  ["`client_secret`", "back", "only the confidential client has it"],
]
```

# The right token for the right place

- OAuth 2 authorizes and doesn't say who the user is. OIDC adds the id_token, which tells the app who logged in. The API never accepts an id_token.
- In Spring, the decoder with issuer-uri checks signature, iss and exp. I add the aud myself, or the API accepts a token from any of the provider's apps.

## ideia.md

```md
# Who logged in and who the token is for
OAuth alone delivers **access**, not **identity**.
**OIDC**: the `openid` scope brings the **id_token**, a signed **JWT** (JSON Web Token), with `aud` = client_id.
The id_token also carries the login's **nonce**.
The **access token** belongs to the API; the client treats it as opaque. **The API never accepts an id_token.**
The **discovery** document, at `/.well-known/openid-configuration`, gives the /token and the `jwks_uri`.
```

```notes
4 = "The app generates it, keeps it in the session and sends it on /authorize; the provider copies it into the id_token. Another login brings another nonce."
6 = "JWKS (JSON Web Key Set): the provider's public keys, each with a kid."
```

```panel
kind = "table"
title = "Two tokens, two destinations"
caption = "Check-in form and room key card: the form says who you are, but opens no door."
header = ["", "id_token", "access_token"]
rows = [
  ["For whom", "the app (client)", "the API"],
  ["`aud`", "store-web (client_id)", "orders-api"],
  ["Answers", "who logged in", "what they can do"],
  ["Who validates", "the app, at login", "the resource server, on every request"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-jwks.log

{{quiz:c2-incident-1}}

# Choose the flow and take it to production

- With a user, code with PKCE. Without one, client credentials, minimal scopes, reused token.
- Implicit fell because the token came back in the URL; password is forbidden because the app sees it. For a SPA, a BFF.
- The redirect URI is compared by exact equality. Behind the load balancer, the application needs to read the X-Forwarded-*.

## ideia.md

```md
# Which flow, and when
With a user: **authorization code + PKCE**, on a web backend, a SPA (Single-Page Application) or mobile.
Without a user: **client credentials**, the service authenticates as itself.
TV and command line: device authorization, approved on another device.
**Implicit** retired: a token in the URL leaks through history, Referer and logs. **Password** is forbidden.
SPA: **BFF** (Backend For Frontend), a backend of the front itself that keeps the tokens. The browser keeps only the session cookie.
```

```notes
3 = "OAuth2AuthorizedClientManager stores the token and renews it near exp: no token per call."
5 = "It existed because, in 2012, JavaScript couldn't call another domain's /token. CORS and Web Crypto changed that."
```

```panel
kind = "table"
title = "Which grant, according to the BCP"
header = ["Grant", "When", "RFC 9700"]
rows = [
  ["code + PKCE", "user present", "recommended"],
  ["client credentials", "service, no user", "ok"],
  ["refresh token", "renew without a new login", "ok, with rotation or sender-constrained"],
  ["implicit", "token straight in the URL", "SHOULD NOT"],
  ["password", "app receives the password", "MUST NOT"],
]
```

## application.yml

```yaml
spring:
  security:
    oauth2:
      client:
        registration:
          company:
            client-id: store-web
            client-secret: ${OAUTH_CLIENT_SECRET}
            authorization-grant-type: authorization_code
            scope: openid, profile, email, orders:read
        provider:
          company:
            issuer-uri: https://login.example.com/realms/store
# A public client uses PKCE on its own.
# Confidential: withPkce() on the resolver.
```

```notes
8 = "Confidential client: the secret comes from the environment, not the repository."
10 = "Without openid there's no id_token: it's just OAuth."
13 = "Discovery finds /authorize, /token and jwks_uri by itself."
15 = "PKCE is automatic only for a public client. For a confidential one, use OAuth2AuthorizationRequestCustomizers.withPkce()."
```

## incidente-redirect.log

{{quiz:c3-incident-1}}

# Going deeper: what the interviewer digs into

- OAuth 2.1 is still a draft. What is already an RFC is the BCP (RFC 9700): PKCE on every code, no implicit or password, exact redirect URI and bearer out of the query string.
- Bearer is cash. To make a stolen token useless, I bind the token to the sender: mTLS between servers, DPoP in SPA and mobile.
- Passing the same token between services requires a shared aud, and a token stolen from one works in all. Token Exchange gives each destination its own token.
- For SSO with a B2B customer's SAML, I put in a broker that speaks SAML with the customer's IdP and OIDC with my services.

## regras.md

```md
# What the BCP fixed and how to bind the token
**OAuth 2.1** is an IETF (Internet Engineering Task Force) draft that gathers OAuth 2.0 (RFC 6749 and 6750), PKCE and the rules of RFC 9700 (Jan 2025).
The rules: PKCE on every code, no implicit or password, bearer out of the query string.
The **redirect URI** is compared by exact equality.
**Bearer is cash**: whoever has the token, uses it. **mTLS** (mutual TLS, RFC 8705): the token's `cnf` holds the hash of the client's certificate.
**DPoP** (Demonstrating Proof of Possession, RFC 9449): a signed JWT proof on every request, covering method, URL, time and token hash.
**FAPI** (Financial-grade API) is a profile, not a protocol: Open Finance Brasil runs on FAPI 1.0 Advanced. FAPI 2.0 requires PAR, PKCE S256 and sender-constrained tokens.
```

```notes
4 = "With a wildcard, an open redirect on your domain hands the code to the attacker. The only slack: the loopback port in a native app (RFC 8252)."
7 = "PAR (Pushed Authorization Requests, RFC 9126): the parameters go through the back channel, and the browser carries only a request_uri."
```

```panel
kind = "table"
title = "mTLS or DPoP"
header = ["", "mTLS", "DPoP"]
rows = [
  ["Layer", "transport (TLS)", "application (JWT per request)"],
  ["Fits", "service to service", "SPA and mobile"],
  ["Weak spot", "a load balancer that terminates TLS: the certificate becomes a fragile header", "one signature per request and replay protection for the proof"],
]
```

```panel
kind = "list"
title = "Corporate SSO"
items = [
  "A B2B customer wants **SSO** (Single Sign-On) with their own **IdP** (Identity Provider), through **SAML** (Security Assertion Markup Language).",
  "A broker, like Keycloak or Okta, speaks SAML with the customer's IdP and OIDC with your applications.",
]
```

## incidente-relay.log

{{quiz:c4-incident-1}}
