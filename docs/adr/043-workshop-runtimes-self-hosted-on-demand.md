# 043. Workshop runtimes are self-hosted and loaded on demand, outside the client wasm

- **Status:** Accepted (approved provisionally by the Tech Lead 2026-12-14; the owner may change it)
- **Date:** 2026-12-14

## Context

The workshop runs short exercises in the browser using official WebAssembly runtimes (for example Python, Ruby, PHP). They are large, and the client `.wasm` has a ceiling (ADR 037).

## Decision

- The runtimes are never linked into the client `.wasm`; ADR 037 is untouched and the client adds only a small loader.
- Each runtime is a separate static file on the existing static-assets Worker, downloaded the first time the player opens a workshop of that language and then kept by the browser cache. The screen shows the size first and asks, and warns on phones.
- The code runs in a Web Worker, stopped after 5 seconds, on a page with a strict Content Security Policy and no network beyond our static assets.
- If a file exceeds the Worker's per-file limit, use a smaller build of that runtime. Never a paid or third-party CDN.

Rejected: a third-party CDN (new cost, and player IPs sent to a third party).

## Consequences

- Players who never open a workshop download nothing extra.
- Real runtime sizes are measured in the plan and shown in the prompt.
- Each runtime must fit the Worker's per-file limit, or use a smaller build.

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), section 8.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 037](037-client-wasm-size-ceiling.md), [ADR 041](041-build-mode-never-runs-player-code.md).
