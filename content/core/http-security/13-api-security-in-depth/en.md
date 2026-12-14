+++
title = "API security in depth"
npc = "Guardian Zenaide"
hello = [
  "Inner wall. I don't ask who you are first; I ask what you carry and who cut it for you.",
  "A key opens the door it was made for, and nothing more. Every door I open goes in the ledger.",
]
after = "Narrow keys, short lives, hashes in the vault and every pass written down. That wall holds."

[techniques.narrow-before-sharing]
name = "Narrow before you share"
desc = "A capability given to someone else is narrowed first with caveats: one resource, one action, a short expiry. Narrowing needs no call to the issuer."

[techniques.hash-tokens-at-rest]
name = "Random token, hash at rest"
desc = "The token comes from the secure random source and only its hash is stored, so a copy of the database gives no usable token."

[techniques.service-and-user]
name = "Service and user, both checked"
desc = "A call made for a user carries the service (act) and the user (sub); the callee checks the service's scope and the user's rights."

[techniques.log-the-decision]
name = "Log the decision, not the secret"
desc = "The audit log records who, what, which resource and the decision, denials included, and never a token, a password or a whole payload."

[[further_reading]]
title = "API Security in Action"
author = "Neil Madden"
chapter = "chapters 3, 6, 8, 9 and 11"
+++

# Who may do what: roles, attributes, capabilities

- RBAC groups permissions into roles. It is easy to audit and breaks when the rule depends on the data: a role per customer or per limit is a role explosion.
- ABAC decides by a policy over attributes of the subject, the resource and the context. Rules are alternatives: one allow is enough. The default is deny.
- A capability carries the right with it. A macaroon is a token anyone can narrow by adding caveats and nobody can widen, so delegating needs no call to the issuer.
- Roles fit broad duties, attributes fit rules over data, capabilities fit sharing one thing.

## ideia.md

```md
# Three ways to answer "may they?"
**RBAC** (Role-Based Access Control): user, then roles, then permissions. Fixed duties such as `clerk` and `auditor`.
**ABAC** (Attribute-Based Access Control): a policy over attributes of subject, resource and context, such as the hour or the network.
**Capability**: whoever holds the token may do what it says, with no account lookup.
**Macaroon**: a capability with **caveats** (expiry, action, resource). Each caveat only narrows, and the holder adds one offline.
Check at the resource, on every request. Deny by default.
```

## politica.yaml

```yaml
roles:
  clerk: [invoice:read, invoice:create]
  auditor: [invoice:read, report:read]
rules:
  - action: invoice:approve
    allow_if:
      - subject.department == resource.department
      - resource.amount <= subject.approval_limit
      - subject.id != resource.created_by
default: deny
capability:
  grants: report:read on report/7
  caveats:
    - expires < 2026-12-20T00:00Z
    - action = report:read
```

```notes
2 = "RBAC: a role is the name of a set of permissions."
10 = "Nothing allowed it: deny."
14 = "Caveats only narrow the right, and adding one calls nobody."
```

## armadilha-regras.yaml

{{quiz:c1-trap-1}}

## incidente-link.log

{{quiz:c1-incident-1}}

# Tokens you can take back

- A self-contained token is signed and the API checks it alone: cheap, but revoking waits for exp unless you add state. With a token database the token is opaque: each request looks it up, and revoking is one update.
- Pick by the window you accept: how long may a stolen token live after you say stop? A hybrid is common: short self-contained access, revocable opaque refresh. This goes deeper than the session and token master.
- Store only the hash of each token. A random token of 128 bits or more needs only a fast hash, since there is nothing to guess; slow hashes are for passwords. Generate it from the secure random source, never from the time or the user id.
- Signed is not secret: anyone reads the claims. To hide them, encrypt the token, or keep the claims in the database and send an opaque token.

## ideia.md

```md
# Where the state lives
**Self-contained**: signature plus claims, the API calls nobody. Revoke by waiting for `exp`, with a deny list or with a version per user.
**Token database**: the token is a random handle; the row holds user, scopes, expiry and revocation.
**Hash at rest**: save sha256 of the token; the token itself exists only at the client.
**Random**: 128 bits or more from the secure random source.
**Encrypt the claims** when the payload must stay private.
```

## tokens.sql

```sql
CREATE TABLE api_token (
  token_hash CHAR(64) PRIMARY KEY, -- sha256 of the token
  user_id    BIGINT NOT NULL,
  scopes     TEXT NOT NULL,
  expires_at TIMESTAMP NOT NULL,
  revoked_at TIMESTAMP
);
-- per request: hash what arrived, then look it up
SELECT user_id, scopes FROM api_token
 WHERE token_hash = :hash_of_presented_token
   AND revoked_at IS NULL AND expires_at > now();
-- revoke every token of one user
UPDATE api_token SET revoked_at = now()
 WHERE user_id = :user;
```

```notes
2 = "Only the hash is stored: a copied table holds no usable token."
9 = "The cost of revoking at once: this lookup runs on the hot path, often cached for a few seconds."
```

## armadilha-emissao.txt

{{quiz:c2-trap-1}}

## incidente-copia.log

{{quiz:c2-incident-1}}

# Service to service: who calls, and for whom

- With no user, the service authenticates as itself (client credentials, as in OAuth). Three ways: a shared secret; the JWT bearer grant, where the service signs a short assertion with its private key and swaps it for an access token; or mTLS, where the certificate is the identity.
- mTLS proves which service calls, not for whom. The server must demand the certificate, and certificates should be short-lived and renewed by machine.
- Each service has its own credential and minimal scopes: a secret shared by all makes any leak total.
- When a user triggered the call, the callee needs both identities. Forwarding the user's token spreads it; using the service's own wide rights lets users borrow them (confused deputy). Exchange the token and authorize on the user's rights too.

## ideia.md

```md
# Two identities in one call
**Service credential**: who is calling. A secret, a signed assertion (**JWT bearer grant**) or **mTLS**.
**User context**: for whom. In the exchanged token, `sub` is the user, `act` is the service, `aud` is the callee.
**Confused deputy**: a service with wide rights is made to use them for a user who has none.
The callee checks the service's scope **and** the user's rights.
```

```notes
3 = "The user stays in sub; act says which service is acting."
```

## ledger.yaml

```yaml
tls:
  client_auth: require
  trusted_ca: internal-ca
  max_cert_lifetime: 24h
callers:
  billing: [ledger:write]
  reports: [ledger:read]
authorize:
  also_check: user
default: deny
```

```notes
2 = "require: a connection without a valid certificate is closed in the handshake."
6 = "Small scopes, one entry per service."
```

## troca.txt

```text
# illustrative transcript, not tool output
# 1. billing proves itself with a signed assertion
POST /token
  grant_type = urn:ietf:params:oauth:grant-type:jwt-bearer
  assertion  = {iss: billing, sub: billing, aud: auth, exp: +60s}
  scope      = ledger:write
200 {access_token: ..., expires_in: 300}
# 2. on behalf of a user: token exchange
POST /token
  grant_type    = urn:ietf:params:oauth:grant-type:token-exchange
  subject_token = <the user's token>
  audience      = ledger
200 {sub: user-42, act: {sub: billing}, aud: ledger}
```

```notes
5 = "Signed with billing's private key: the authorization server keeps only the public key."
```

## armadilha-mtls.yaml

{{quiz:c3-trap-1}}

## incidente-extrato.log

{{quiz:c3-incident-1}}

# Seeing and limiting: audit, rate limits, STRIDE

- An audit log answers who did what to which resource, when, from where, and whether it was allowed. Record denials too, the acting service next to the user, and a request id. Keep it append-only and apart from debug logs.
- It never holds tokens, passwords or whole payloads: the log is read by more people than the data is.
- Rate limiting is a security control, not only load protection: it makes password guessing, token guessing, enumeration and scraping slow. Limit per identity (account, API key) and per endpoint, tighter on login and reset, and answer 429 with Retry-After. Keyed only by address, it punishes everyone behind one proxy and lets a botnet through.
- STRIDE walks each part of a data-flow diagram, at each trust boundary, asking six questions. Each has a control from this island.

## stride.md

```md
# STRIDE: six questions per boundary
**S**poofing: can someone pretend to be another?
**T**ampering: can data change on the way or at rest?
**R**epudiation: can someone deny having done it?
**I**nformation disclosure: can someone read what they should not?
**D**enial of service: can someone exhaust it?
**E**levation of privilege: can someone gain rights?
Write each threat, its control and what stays accepted.
```

```panel
kind = "table"
title = "A control for each letter"
header = ["Letter", "Typical control"]
rows = [
  ["Spoofing", "login, mTLS, signed assertion"],
  ["Tampering", "TLS, signatures, hashes"],
  ["Repudiation", "audit log"],
  ["Information disclosure", "encrypted claims, least data, narrow tokens"],
  ["Denial of service", "rate limit, quotas"],
  ["Elevation of privilege", "deny by default, check at the resource"],
]
```

## evento-auditoria.json

```json
{
  "ts": "2026-12-13T10:14:07Z",
  "event": "invoice.approve",
  "decision": "deny",
  "reason": "amount_over_limit",
  "subject": "user-42",
  "acting_service": "billing",
  "resource": "invoice/981",
  "ip": "203.0.113.9",
  "request_id": "r-7f3a"
}
```

```notes
5 = "The reason of the decision: the investigation starts here."
8 = "The resource by id, never its contents."
10 = "The request id ties this line to the other services' logs."
```

## armadilha-auditoria.txt

{{quiz:c4-trap-1}}

## incidente-limite.log

{{quiz:c4-incident-1}}
