# M0 · Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev bot, and the QA bot validates them.

**Goal:** A Cargo workspace with `shared`, `server` and `client` crates. The browser client connects to the server over WebSocket and shows that it is connected, in PT or EN. CI enforces the project rules. Staging deploys automatically.

**Architecture:**
- `shared` holds the versioned protocol: the `ClientMsg`/`ServerMsg` enums in a JSON envelope. It is a pure crate with no async, database or browser dependencies.
- `server` is Axum on Tokio, with `GET /health` and `GET /ws`.
- `client` is Leptos in client-side rendering, built to WASM with Trunk. It draws one placeholder 32×32 tile on a canvas and shows the connection status from Fluent message files.

**Tech Stack:**
- Rust (edition 2024, stable) and serde/serde_json.
- Server: axum (with `ws`), tokio, tracing.
- Client: leptos (CSR), web-sys/gloo for WebSocket and canvas, fluent-bundle, trunk.
- Tooling: GitHub Actions, Docker, Caddy, Cloudflare Workers (static assets) via `wrangler`.
- Pin the latest stable version of each crate in `Cargo.toml` at implementation time.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` (sections 4, 10, 12, 13 and 15)

## Global Constraints

- **Workspace:** `edition = "2024"`, `resolver = "3"`, a workspace-level `[workspace.package]` with `license = "MIT OR Apache-2.0"`.
- **`lambdaria-shared` is pure.** It must not depend, even transitively through normal deps, on `tokio`, `sqlx`, `axum`, `web-sys`, `js-sys` or `leptos`. CI enforces this.
- **Language:** everything in the repository is in English: code, comments, identifiers, docs, commits and PRs.
- **Teaching comments:** short, in English, only where a Rust Book concept appears, in the format `// Book ch. N (topic): ...`.
- **No visible text hardcoded in the client.** Every string comes from a Fluent key that exists in both `pt` and `en`.
- **No secrets** in code, commits or logs. Config comes from environment variables.
- **Done means all of these pass:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, and `trunk build --release` for the client.
- **Personal signature style** for long signatures: break after `(`, one parameter per line, `)` on its own line.
- **Licenses:**
  - code: `LICENSE-MIT` and `LICENSE-APACHE`;
  - lessons: `content/LICENSE`, CC BY-SA 4.0.

## Review Focus

1. **Malformed or non-JSON WebSocket frame.** The server answers `ServerMsg::Error { code: ErrorCode::BadMessage }`, keeps the connection open and does not panic. Test in Task 3.
2. **Client with an older or newer protocol version.** The server sends `Error { code: ErrorCode::ProtocolMismatch }` and closes. The client shows the "update the page" message. Tests in Tasks 3 and 4.
3. **Oversized frame (over 64 KiB).** The connection is closed without reading it into memory. Test in Task 3.
4. **Server down or restarting.** The client shows "disconnected" and retries with backoff (1 s, 2 s, 4 s, capped at 30 s), and does not spin in a busy loop. Test for the backoff function in Task 4.
5. **Browser language not PT or EN** (for example `es-AR`). The client falls back to EN. `pt-BR` and `pt-PT` both map to PT. Test in Task 4.

---

### Task 1: Workspace skeleton, licenses and README

**Files:**
- Create: `Cargo.toml` (workspace), `rust-toolchain.toml` (channel `stable`, targets `["wasm32-unknown-unknown"]`, components `rustfmt`, `clippy`), `.gitignore` (`/target`, `/crates/client/dist`, `.env`, `.superpowers/`)
- Create: `crates/shared/Cargo.toml`, `crates/shared/src/lib.rs`
- Create: `crates/server/Cargo.toml`, `crates/server/src/main.rs`
- Create: `crates/client/Cargo.toml`, `crates/client/src/main.rs`, `crates/client/index.html`
- Create: `LICENSE-MIT` (copyright holder: Emanuel Barros), `LICENSE-APACHE`, `content/LICENSE` (CC BY-SA 4.0 text), `content/README.md` (one paragraph: lessons live here, assessment lives in the private quiz repo)
- Create: `README.md` (EN: what Lambdaria is, status "pre-alpha", how to run the server and client locally, licenses)

**Interfaces:**
- Produces:
  - crate names `lambdaria-shared`, `lambdaria-server` (bin `lambdaria-server`) and `lambdaria-client`;
  - `pub const fn crate_version() -> &'static str` in `shared`, returning `env!("CARGO_PKG_VERSION")`.

- [ ] **Step 1: Write the failing test.** In `crates/shared/src/lib.rs`, add `#[test] fn crate_version_is_semver()`. It asserts that `crate_version().split('.').count() == 3`.
- [ ] **Step 2: Run** `cargo test -p lambdaria-shared`. Expected: FAIL, `crate_version` not defined.
- [ ] **Step 3: Implement** `crate_version()`. Give `server/main.rs` and `client/main.rs` a minimal `fn main() {}` that compiles.
- [ ] **Step 4: Verify.** Run `cargo test --workspace && cargo fmt --check && cargo clippy --all-targets -- -D warnings`. Expected: all pass.
- [ ] **Step 5: Commit.** `git commit -m "chore: workspace skeleton, licenses and README"`

### Task 2: Shared protocol

**Files:**
- Create: `crates/shared/src/protocol.rs`. Modify `crates/shared/src/lib.rs` (`pub mod protocol;`).

**Interfaces:**
- Produces, all `#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]`:
  - `pub const PROTOCOL_VERSION: u16 = 1;`
  - `pub const MAX_FRAME_BYTES: usize = 64 * 1024;`
  - `pub struct Envelope<T> { pub v: u16, pub msg: T }`, with `Envelope::new(msg: T) -> Self` (sets `v = PROTOCOL_VERSION`).
  - `#[serde(tag = "type", rename_all = "snake_case")] pub enum ClientMsg { Ping { nonce: u32 } }`
  - `#[serde(tag = "type", rename_all = "snake_case")] pub enum ServerMsg { Hello { protocol: u16, server_version: String }, Pong { nonce: u32 }, Error { code: ErrorCode } }`
  - `#[serde(rename_all = "snake_case")] pub enum ErrorCode { BadMessage, ProtocolMismatch }`
  - `pub fn encode<T: Serialize>(msg: &T) -> String`, which wraps the message in an `Envelope`.
  - `pub fn decode<T: DeserializeOwned>(text: &str) -> Result<T, DecodeError>`
  - `pub enum DecodeError { Malformed, Version { got: u16 } }`, implementing `std::fmt::Display` and `std::error::Error`.

- [ ] **Step 1: Write the failing tests** in `protocol.rs` `#[cfg(test)]`:
  - `ping_round_trip`: `decode::<ClientMsg>(&encode(&ClientMsg::Ping { nonce: 7 })) == Ok(ClientMsg::Ping { nonce: 7 })`.
  - `wire_format_is_stable`: `encode(&ClientMsg::Ping { nonce: 7 }) == r#"{"v":1,"msg":{"type":"ping","nonce":7}}"#`.
  - `wrong_version_is_rejected`: decoding `{"v":2,"msg":{"type":"ping","nonce":1}}` gives `Err(DecodeError::Version { got: 2 })`.
  - `garbage_is_malformed`: decoding `"not json"` and `{"v":1,"msg":{"type":"nope"}}` both give `Err(DecodeError::Malformed)`.
- [ ] **Step 2: Run** `cargo test -p lambdaria-shared`. Expected: FAIL to compile.
- [ ] **Step 3: Implement.** Decode as `Envelope<serde_json::Value>`, check `v`, then deserialize `msg`. Add the teaching comment on the enum: `// Book ch. 6 (enums): each message kind is a variant; match forces handling all of them.`
- [ ] **Step 4: Run** the tests. Expected: PASS. Then run `cargo tree -p lambdaria-shared -e normal | grep -E "tokio|sqlx|axum|web-sys|js-sys|leptos"`. Expected: no output.
- [ ] **Step 5: Commit.** `git commit -m "feat(shared): versioned JSON protocol with ping/pong"`

### Task 3: Server with health and WebSocket

**Files:**
- Create: `crates/server/src/lib.rs` (`pub fn app() -> axum::Router`), `crates/server/src/ws.rs`, `crates/server/src/config.rs`
- Modify: `crates/server/src/main.rs` (reads config, starts tracing, serves `app()`, graceful shutdown on SIGTERM and Ctrl-C)
- Test: `crates/server/tests/it/ws.rs` (integration; binds `127.0.0.1:0` and connects with `tokio-tungstenite`)

**Interfaces:**
- Consumes: the `protocol` module from Task 2.
- Produces:
  - `pub struct Config { pub bind: SocketAddr }` with `Config::from_env() -> Result<Config, ConfigError>`. It reads `LAMBDARIA_BIND` and defaults to `0.0.0.0:8080`.
  - `GET /health` returns 200 with JSON `{"status":"ok","version":"<crate_version>","protocol":1}`.
  - `GET /ws` upgrades to WebSocket, with the maximum message size set to `MAX_FRAME_BYTES`.
  - Messages:
    - on connect, the server sends `ServerMsg::Hello`;
    - on `Ping{nonce}`, it sends `Pong{nonce}`;
    - on `Malformed`, it sends `Error{BadMessage}` and keeps the connection open;
    - on `Version`, it sends `Error{ProtocolMismatch}` and closes with close code `4001`.

- [ ] **Step 1: Write the failing tests** in `tests/it/ws.rs` (`#[tokio::test]`):
  - `health_reports_version_and_protocol`: GET `/health` returns status 200 and the body contains `"protocol":1`.
  - `hello_then_pong`: after connecting, the first frame decodes to `Hello { protocol: 1, .. }`. After sending `Ping{nonce:42}`, the next frame is `Pong{nonce:42}`.
  - `garbage_keeps_connection`: send `"{{{"`, receive `Error{BadMessage}`, then `Ping{nonce:1}` still gets `Pong{nonce:1}`.
  - `old_protocol_is_closed`: send `{"v":0,"msg":{"type":"ping","nonce":1}}`, receive `Error{ProtocolMismatch}`, then a close frame with code 4001.
  - `oversized_frame_closes`: send a text frame of `MAX_FRAME_BYTES + 1` bytes. The connection closes, and a new connection still gets `Hello`, so the server survived.
- [ ] **Step 2: Run** `cargo test -p lambdaria-server`. Expected: FAIL.
- [ ] **Step 3: Implement** `app()`, the WebSocket handler and `Config::from_env`. Use `tracing` for connect and disconnect logs, and never log message contents. Add a teaching comment where `Result` and `?` are used: `// Book ch. 9 (Result and ?)`.
- [ ] **Step 4: Run** `cargo test -p lambdaria-server` plus fmt and clippy. Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(server): health endpoint and WebSocket ping/pong"`

### Task 4: Client with canvas, connection status and i18n

**Files:**
- Create:
  - `crates/client/src/app.rs` (root component);
  - `crates/client/src/net.rs` (WebSocket and reconnect);
  - `crates/client/src/i18n.rs`;
  - `crates/client/src/scene.rs` (canvas);
  - `crates/client/locales/pt/main.ftl` and `crates/client/locales/en/main.ftl`;
  - `crates/client/Trunk.toml`.
- Modify: `crates/client/src/main.rs` (mounts `App`), `crates/client/index.html`.
- Test: unit tests in `i18n.rs` and `net.rs`, which run on the host with `cargo test -p lambdaria-client` and keep the logic free of `web-sys`.

**Interfaces:**
- Consumes: the `protocol` module from Task 2.
- Produces:
  - `pub enum Lang { Pt, En }` and `pub fn lang_from_tag(tag: &str) -> Lang`.
  - `pub fn t(lang: Lang, key: &str) -> String`. It falls back to the key itself if the key is missing; CI's key-parity check prevents that from happening.
  - `pub fn backoff_ms(attempt: u32) -> u32`
  - `pub enum ConnStatus { Connecting, Connected { protocol: u16 }, Disconnected, MustReload }`
  - The server URL comes from compile-time env `LAMBDARIA_WS_URL`, default `ws://127.0.0.1:8080/ws`.
- Fluent keys, the same in both files:
  - `status-connecting`
  - `status-connected` (with `{ $protocol }`)
  - `status-disconnected`
  - `status-must-reload`
  - `app-title`
- PT copy:
  - `app-title = Lambdaria`
  - `status-connecting = Conectando…`
  - `status-connected = Conectado (protocolo { $protocol })`
  - `status-disconnected = Sem conexão. Tentando de novo…`
  - `status-must-reload = O jogo foi atualizado. Recarregue a página.`
- EN copy:
  - `status-connecting = Connecting…`
  - `status-connected = Connected (protocol { $protocol })`
  - `status-disconnected = Offline. Retrying…`
  - `status-must-reload = The game was updated. Please reload the page.`

- [ ] **Step 1: Write the failing tests:**
  - `lang_from_tag`: `"pt-BR"` and `"pt-PT"` give `Pt`; `"en-US"`, `"es-AR"` and `""` give `En`.
  - `backoff_ms`: attempts 0, 1, 2 and 3 give 1000, 2000, 4000 and 8000; attempts 5 and 20 give 30000.
  - `t_interpolates`: the connected status in PT, with protocol 1, gives `"Conectado (protocolo 1)"`. Add an optional `args` parameter, or a separate `t_with(lang, key, args: &[(&str, i64)])`, and pick one.
  - `locales_have_same_keys`: parse both `.ftl` files with `include_str!` and assert that their key sets are equal.
- [ ] **Step 2: Run** `cargo test -p lambdaria-client`. Expected: FAIL.
- [ ] **Step 3: Implement** the pure functions first, then the Leptos `App`:
  - the title;
  - the status line from `ConnStatus`;
  - a `<canvas>` of 320×192 CSS px.
  
  `scene.rs` draws one grass tile at 32×32 in the Atlas palette (`#5f9a4f` base with tufts), scaled 3× with `image-rendering: pixelated`. It is only a placeholder; the real tile engine comes in M1.
  
  `net.rs` behavior:
  - on `Hello`, set the status to `Connected`;
  - send a `Ping` every 20 s;
  - on close, set `Disconnected` and reconnect after `backoff_ms(attempt)`;
  - on `ProtocolMismatch`, set `MustReload` and stop reconnecting.
- [ ] **Step 4: Verify.**
  - Run `cargo test -p lambdaria-client` and `trunk build --release` (from `crates/client`). Expected: both pass. Note the `.wasm` size in the PR.
  - Manual check: run the server and `trunk serve`, then open the page. The status says "Conectado (protocolo 1)". Stop the server and the status switches to the retry message; restart it and it reconnects.
- [ ] **Step 5: Commit.** `git commit -m "feat(client): canvas placeholder, live connection status, PT/EN"`

### Task 5: CI

**Files:**
- Create: `.github/workflows/ci.yml`

**Interfaces:**
- Produces: the required check `ci`, which runs on pushes and pull requests.

- [ ] **Step 1: Write the workflow.** One job on `ubuntu-latest` with cache (`Swatinem/rust-cache`). Steps, in order:
  1. `cargo fmt --check`
  2. `cargo clippy --all-targets -- -D warnings`
  3. `cargo test --workspace`
  4. The purity check from Task 2, Step 4. It fails the job if the grep prints anything.
  5. Install trunk, then `trunk build --release` in `crates/client`.
  6. Print the `.wasm` size to the job summary (`ls -l dist/*.wasm >> $GITHUB_STEP_SUMMARY`).
- [ ] **Step 2: Verify.** Push a branch, open a draft PR, and confirm the `ci` check is green. Then temporarily add a `tokio` dependency to `shared` on a scratch branch, confirm the purity step fails, and drop that branch.
- [ ] **Step 3: Commit.** `git commit -m "ci: fmt, clippy, tests, shared purity and wasm build"`

### Task 6: Staging deploy (needs the owner's accounts: domain, Cloudflare; the server VM is ready)

**Files:**
- Create:
  - `crates/server/Dockerfile` (multi-stage: build with `rust:<stable>` and run on `debian:stable-slim` as a non-root user). The target is **`linux/arm64`**: the staging server is an OCI Ampere A1 VM (spec 12.5);
  - `deploy/staging/compose.yml` (services `server` and `caddy`);
  - `deploy/staging/Caddyfile` (`api-staging.lambdaria.dev` reverse-proxies `server:8080`);
  - `crates/client/wrangler.toml` (the static-assets Worker `lambdaria-staging`);
  - `.github/workflows/deploy-staging.yml`.
- Create: `docs/deploy.md`. It covers:
  - the secret names the owner must create;
  - the DNS records:
    - `staging.lambdaria.dev` → the Worker `lambdaria-staging` (custom domain, already attached);
    - `api-staging.lambdaria.dev` → the server VM (`STAGING_SSH_HOST`), proxied;
  - how to roll back by redeploying the previous image tag.

**Interfaces:**
- Consumes:
  - GitHub secrets, by name only: `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`, `STAGING_SSH_HOST`, `STAGING_SSH_USER`, `STAGING_SSH_KEY`, `STAGING_SSH_KNOWN_HOSTS` (the VM's host key, for `StrictHostKeyChecking=yes`), `STAGING_ORIGIN_CERT` and `STAGING_ORIGIN_KEY` (a Cloudflare Origin CA certificate for `api-staging.lambdaria.dev`, which Caddy serves for SSL mode Full (strict); no ACME, since the VM is reachable only through Cloudflare's proxy).
  - Build env `LAMBDARIA_WS_URL=wss://api-staging.lambdaria.dev/ws` for the client.
- Produces: on every merge to `main`, two things deploy:
  - the client to the existing static-assets Worker `lambdaria-staging`, with `wrangler deploy` and a `crates/client/wrangler.toml` (`name = "lambdaria-staging"`, `[assets] directory` = the Trunk `dist`, `workers_dev = false`, `preview_urls = false`). The token has Workers Scripts Edit for this;
  - the server image, `linux/arm64`, built on a `ubuntu-24.04-arm` runner and tagged with the commit SHA, to the server VM: SSH as `deploy` into `/opt/lambdaria` and run `docker compose pull && docker compose up -d`.

- [ ] **Step 1: Verify the image locally.** Run `docker build --platform linux/arm64 -f crates/server/Dockerfile .` and then run it. Expected: `curl localhost:8080/health` returns `"status":"ok"`.
- [ ] **Step 2: Write** the deploy workflow and the compose/Caddy files. The workflow runs only after `ci` passes on `main`.
- [ ] **Step 3: Verify after the owner sets up the secrets and DNS.**
  - `curl https://api-staging.lambdaria.dev/health` returns 200.
  - Opening `https://staging.lambdaria.dev` shows "Conectado (protocolo 1)".
- [ ] **Step 4: Commit.** `git commit -m "ci: staging deploy to Cloudflare Workers and the OCI server"`
