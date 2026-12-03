# 002. JSON envelope protocol

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

Client and server talk over a WebSocket. An old client must notice when the
server has moved on, and the messages should be easy to read while studying
the code.

## Decision

- Every frame is a JSON envelope: `{"v": <version>, "msg": {"type": "...", ...}}`.
- Messages are two enums in `shared`, `ClientMsg` and `ServerMsg`, serialized
  with `serde` as internally tagged enums (`#[serde(tag = "type")]`,
  snake_case variant names).
- `PROTOCOL_VERSION` is bumped on any incompatible change. It was `1` in M0
  and is `2` from M1 (movement, ADR 011).
- On a version mismatch the server sends an error and closes the socket with
  code `4001`; the client stops reconnecting and asks the player to reload.
  How the client treats frames from older and newer versions is in ADR 011.
- The server rejects frames larger than `MAX_FRAME_BYTES` (64 KiB).

A binary format (`postcard`) was left for later, if measurements call for it.

## Consequences

- **Rule:** change `ClientMsg` or `ServerMsg` only in `crates/shared`, and bump
  `PROTOCOL_VERSION` when an old peer could no longer understand the new
  messages.
- **Rule:** the server is the judge. It decodes every client frame with
  `protocol::decode` and never trusts a message it cannot parse.
- Code: `crates/shared/src/protocol.rs` (envelope, enums, `decode`),
  `crates/server/src/ws.rs` (`CLOSE_PROTOCOL_MISMATCH`) and
  `crates/client/src/net.rs`.

## Links

- Spec, section 12.2.
- PR #2 (protocol), PR #3 (server) and PR #4 (client).
