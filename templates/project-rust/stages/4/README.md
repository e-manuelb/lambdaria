# Stage 4: who is asking

Anyone could read and change any ticket so far. This stage adds users with
bearer tokens, makes each ticket belong to the user who created it, and
puts limits on what a client may send.

Island: [HTTP & Security](https://github.com/e-manuelb/lambdaria/tree/main/content/core/http-security)
(lessons "Session, token and JWT", "OWASP Top 10" and "API security in
depth").

## What the service must do

The contract is [`stages/openapi.yaml`](../openapi.yaml). In short:

**Users and tokens.**

- `POST /users` with `{"name": "ana"}` needs no token. It answers `201`
  with `{"id", "name", "token"}`. The name has 1 to 50 characters
  (`A-Z a-z 0-9 - _`); another name is `422`, a name already taken is
  `409` with code `name_taken`.
- Every `/tickets` route needs `Authorization: Bearer <token>`. No token,
  an unknown one or another scheme is `401` with code `unauthorized` and
  the header `WWW-Authenticate: Bearer`. `GET /health` stays open.
- Tokens are long and random, and the database never keeps them as plain
  text: store a hash (SHA-256 is fine for random tokens) and compare
  hashes.
- **The seed user.** When the `AUTH_SEED_TOKEN` variable is set, the
  service accepts its value as the token of a user named `seed`. The
  stage helpers set it and send it with every request, so the suites of
  stages 0 to 3 keep passing without knowing about users. Leave it unset
  in production.

**Each user sees only their own tickets.**

- Lists show only the caller's tickets. A ticket of another user is `404`
  with code `not_found` for `GET`, `PATCH` and `DELETE`, and stays as it
  was. `404` rather than `403`: the answer does not even tell that the id
  exists.
- Idempotency keys belong to their user: two users may use the same key
  without seeing each other's answer.

**Limits on input.**

- A body over 64 KiB (65 536 bytes) is `413` with code
  `payload_too_large`, on every route.
- Fields keep their limits with a valid token (title up to 200
  characters, description up to 5 000): `422`.
- Text that looks like SQL is just text: it is stored and returned as it
  came. Bind values in your queries; never paste them into the SQL.

## Run the stage suite

Postgres as in stage 3:

```sh
docker compose up -d postgres
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_4
```

## Done when

`lambdaria / stage-4` is green on the latest commit of your default branch.
Then press "Check my CI" on the project screen in Lambdaria.
