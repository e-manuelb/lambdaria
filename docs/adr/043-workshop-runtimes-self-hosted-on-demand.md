# 043. Workshop runtimes are self-hosted and loaded on demand, outside the client wasm

- **Status:** Accepted (approved by the Tech Lead 2026-12-14; confirmed by the owner on 2026-12-14)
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

## Note (2026-12-21): Pyodide self-hosted, measured

M4.5 Task 13 put the Python runtime on the static-assets Worker.

- **Version:** Pyodide **314.0.8**, the latest stable release on 2026-12-21 (the 315.0.0 releases are still pre-releases). `tools/runtimes/fetch-pyodide.sh` downloads the official `pyodide-core-314.0.8.tar.bz2` from Pyodide's GitHub release at build time, checks the SHA-256 of the tarball and of each kept file, and keeps only the core files in `crates/client/runtimes/pyodide/314.0.8/` (git-ignored). Trunk copies them to `/runtimes/pyodide/314.0.8/`. A checksum mismatch, a missing file or an extra file fails the build. In this release the Emscripten glue is `pyodide.asm.mjs` (older releases named it `pyodide.asm.js`).
- **Sizes.** Raw bytes, then `gzip -9` and `brotli` (quality 11) bytes. Cloudflare compresses `text/javascript`, `application/wasm` and `application/json` responses but not `application/zip`, so the zip is served raw. Cloudflare's own on-the-fly level may compress a little less than these numbers.

  | File | Raw | gzip -9 | brotli |
  |---|---:|---:|---:|
  | `pyodide.mjs` | 17,758 | 7,090 | 6,389 |
  | `pyodide.asm.mjs` | 1,250,259 | 259,969 | 207,278 |
  | `pyodide.asm.wasm` | 9,597,892 | 3,528,889 | 2,769,608 |
  | `python_stdlib.zip` | 2,545,550 | served raw (2,545,550) | served raw (2,545,550) |
  | `pyodide-lock.json` | 119,077 | 26,353 | 21,690 |
  | **Total** | **13,530,536** (12.9 MiB) | **6,367,851** (6.1 MiB) | **5,550,515** (5.3 MiB) |

  A player who opens a Python workshop downloads about **5.3 MiB** with brotli (6.1 MiB with gzip), once. After that the browser cache keeps the files (`Cache-Control: public, max-age=31536000, immutable`; the version is in the path).
- **Per-file limit:** Workers Static Assets allow at most **25 MiB (26,214,400 bytes) per file** on the Free and Paid plans ([Workers limits](https://developers.cloudflare.com/workers/platform/limits/), checked 2026-12-21). The largest Pyodide file, `pyodide.asm.wasm`, is 9.2 MiB, so no file is over the limit and no smaller build is needed. `tools/runtimes/check-sizes.sh` checks every file in `dist/` in CI and before each deploy.
- **Content Security Policy:** `/runtimes/*` is served with `default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'`. `'unsafe-eval'` is **not** needed. The Emscripten glue does contain `eval`, but only in paths the standard-library exercises do not reach: loading side modules that carry `EM_ASM` code, and `emscripten_run_script`. A local test loaded Pyodide in a module Web Worker served with this policy (Chrome, headless) and ran `json`, `math` and `re` code with no policy violation. With `'wasm-unsafe-eval'` removed, Pyodide did not start. No other `_headers` rule matches `/runtimes/*`, so no header is joined with another rule's header. Task 14 gives the worker script the same policy.
- **Client `.wasm`:** unchanged. Pyodide is never linked into it.

## Links

- [build mode spec](../superpowers/specs/2026-12-13-build-mode-design.md), section 8.
- [M4.5 plan](../superpowers/plans/m4-5-build-mode.md).
- [ADR 037](037-client-wasm-size-ceiling.md), [ADR 041](041-build-mode-never-runs-player-code.md).
