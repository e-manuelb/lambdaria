# R0 · Public Repository Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates tasks to the Dev bot, and the QA bot validates them.

**Goal:** The public repository reads well to an outside visitor and is ready for contributors. A README presents the game and links to the live staging build. Every architecture decision taken so far has a short ADR. The usual community files exist. The small staging issues found while reviewing M0 are fixed.

**Architecture:** Documentation only, except Task 4, which touches the deploy files and the client's static assets. There is no change to the protocol, the server logic or the database.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md` (sections 1, 4, 11, 12 and 15). **Roadmap:** row 1b, and the "repository is public" notes in `2026-12-03-roadmap.md`.

## Global Constraints

- **Everything in English**, like the rest of the repository.
- **Nothing personal or secret** in files, commits or CI output:
  - no e-mail addresses (commits use the owner's GitHub `noreply` address);
  - no IP addresses, account IDs or secret values.
- **No third-party game art, names or assets.** Every image is drawn by code or comes from `docs/superpowers/specs/assets/`, which is the owner's own reference material (spec section 11).
- **Say only what is true today.** The game is pre-alpha: the README must not promise features as if they exist. Future features are described as planned, with a link to the spec.
- **Short and skimmable.** Each ADR fits on one screen. The README stays under about 150 lines.
- **Done means all of these pass:**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`, and `ci` green;
  - every relative link in the changed Markdown files resolves to an existing file or heading.
- **Commit style:** Conventional Commits (`docs: ...`, `chore: ...`, `fix(deploy): ...`), as in M0. Keep the `Co-Authored-By` trailer.

## Review Focus

1. **Truthfulness.** Every claim in the README and the ADRs matches the code on `main` or the spec. Anything not built yet is marked as planned.
2. **No leaks.** There is no e-mail, IP, account ID or secret anywhere in the diff or in the published staging files.
3. **Links.** Every ADR linked from the README exists. The ADR index lists every ADR file, and every file appears in the index.
4. **Staging still works after Task 4.**
   - `https://api-staging.lambdaria.dev/health` returns 200.
   - `https://staging.lambdaria.dev` shows "Conectado (protocolo 1)".

---

### Task 1: ADRs for the decisions already taken

**Files:**
- Create `docs/adr/README.md`. It holds:
  - what an ADR is, in two sentences;
  - the format;
  - the index table: number, title, status, date.
- Create `docs/adr/000-template.md`. Its sections are Status, Date, Context, Decision, Consequences and Links.
- Create the backfilled ADRs, all with status `Accepted` and date `2026-12-03`:
  - `001-cargo-workspace-three-crates.md`: the `shared` / `server` / `client` split, and the purity rule enforced by CI (spec 12.1).
  - `002-json-envelope-protocol.md`: the `{ "v", "msg" }` envelope, the tagged enums, `PROTOCOL_VERSION` and close code 4001 (spec 12.2).
  - `003-content-in-git-imported-to-postgres.md`: lessons as files in `content/` under CC BY-SA 4.0, imported on deploy (spec 7.3).
  - `004-assessment-in-private-repo.md`: questions, answers and bosses live in the private `lambdaria-quiz` repository, and answers never reach the client (spec 7.3).
  - `005-oci-arm64-server.md`: the OCI Always Free Ampere A1 VM, `linux/arm64` images built on native ARM runners, and the budget (spec 4 and 12.5).
  - `006-cloudflare-only-ingress.md`:
    - ports 80 and 443 accept only Cloudflare;
    - TLS is Full (strict) with a Cloudflare Origin CA certificate;
    - the SSH host key is pinned in `STAGING_SSH_KNOWN_HOSTS`.
  - `007-static-assets-worker-client.md`: the client is a static-assets Worker, not Pages, with `workers_dev` and `preview_urls` off.
  - `008-web-first-leptos-client.md`: the client is Leptos CSR on a canvas, built with Trunk, and desktop with Tauri comes later (spec 5 and 12.4).
- Add a line to `docs/superpowers/plans/2026-12-03-roadmap.md`: from now on, every plan that takes a decision adds its ADR in the same PR.

- [ ] **Step 1:** Write the template and the index.
- [ ] **Step 2:** Write ADRs 001–008. Each one cites the spec section or PR it comes from and states at least one consequence a contributor must respect.
- [ ] **Step 3: Verify.**
  - The index lists exactly the ADR files on disk (`ls docs/adr/0*.md`).
  - Every relative link resolves.
  - There is no Portuguese text.
- [ ] **Step 4: Commit.** `git commit -m "docs: ADRs for the decisions taken in the spec and M0"`

### Task 2: README that presents the game

**Files:**
- Modify `README.md`.
- Create `docs/images/` (optional) to hold:
  - `concept-scene.png` and `concept-world-map.png`, copied from `docs/superpowers/specs/assets/`;
  - `staging.png`, a screenshot of `https://staging.lambdaria.dev` taken by the Dev at desktop size.

**Content, in order:**
1. **Title and one-line pitch.** Then badges: the `ci` workflow status and the licenses.
2. **What it is** (3–4 lines): a multiplayer browser RPG for learning programming, written in Rust end to end.
3. **Status:**
   - pre-alpha;
   - what works today: a client and server talking over WebSocket, deployed to staging;
   - a link to the live staging build.
4. **Concept images:** the two concept images, labeled as concept art from the design spec, not in-game screenshots.
5. **Planned features:** a short list from spec sections 6–8, marked "planned", linking to the spec.
6. **Run it locally:** the server, the client with Trunk, and the tests.
7. **Architecture table:** one row per crate or piece (shared, server, client, content, deploy), each linking to its ADR.
8. **Contributing, security and licenses:** links to `CONTRIBUTING.md` and `SECURITY.md`, MIT OR Apache-2.0 for the code, and CC BY-SA 4.0 for the lessons.

- [ ] **Step 1:** Write the README following Review Focus 1.
- [ ] **Step 2: Verify.**
  - Every link resolves.
  - The images render on GitHub. Check them in the PR's rich diff.
  - The README is under about 150 lines.
  - The local run commands work on a clean clone.
- [ ] **Step 3: Commit.** `git commit -m "docs: README for public visitors"`

### Task 3: Community files

**Files:**
- Create `CONTRIBUTING.md`. It covers:
  - setup (rustup and Trunk);
  - the exact checks CI runs, copied from `.github/workflows/ci.yml`;
  - the branch and Conventional Commits style;
  - the signature style;
  - how lessons are contributed under CC BY-SA 4.0, and that assessment content is not accepted here because it lives in a private repository;
  - the rule that there is no third-party art.
- Create `SECURITY.md`:
  - report vulnerabilities privately through GitHub Security Advisories, never in public issues;
  - the supported version is `main` and staging.
- Create `CHANGELOG.md` in the Keep a Changelog format:
  - an `Unreleased` section;
  - an `M0 · Foundation` entry summarizing PRs #1–#10.
- Create `.github/pull_request_template.md`. It has:
  - what and why;
  - how it was tested;
  - a checklist: CI checks, ADR added if a decision was taken, no secrets or personal data, all English.
- Create `AGENTS.md` for AI coding agents:
  - the crate layout and the purity rule;
  - the checks to run before a PR;
  - the teaching-comment format (`// Book ch. N (topic): ...`);
  - the no-hardcoded-text and Fluent-key-parity rules;
  - the no-secrets and no-personal-data rules;
  - links to the ADRs and the spec.
- Enable private vulnerability reporting in the repository settings. This is a setting, not a file. If the Dev's token can't change it, the Tech Lead asks the owner.

- [ ] **Step 1:** Write the files.
- [ ] **Step 2: Verify.**
  - Every link resolves.
  - The CI commands in `CONTRIBUTING.md` match `ci.yml` exactly.
  - GitHub's Community Standards page (`/community`) shows these files as present.
- [ ] **Step 3: Commit.** `git commit -m "docs: contributing, security, changelog, PR template and AGENTS.md"`

### Task 4: Staging hygiene from the M0 review

The non-blocking findings from QA on PR #10, fixed in one small PR.

**Files:**
- Modify `docs/deploy.md`. The GHCR package `lambdaria-server` is public, and the docs must say so, matching ADR 005 and 006.
- Create `crates/client/.assetsignore` to stop publishing `.trunk-lock`. Wire it into the Trunk `dist` or `wrangler.toml` as Wrangler expects.
- Create a favicon drawn by code. A `favicon.svg` of the grass tile in the Atlas palette is enough.
- Create `crates/client/_headers`, which gives the hashed `.wasm` and `.js` files `Cache-Control: public, max-age=31536000, immutable`, and `index.html` `no-cache`.
- Modify `deploy/staging/Caddyfile` to remove the `Via` response header.
- Modify `crates/server/Dockerfile` to pin the base images by digest, with a comment naming the tag each digest came from.

- [ ] **Step 1:** Make the changes.
- [ ] **Step 2: Verify locally.**
  - `trunk build --release`: `.trunk-lock` is not published, and `dist/` does have the favicon and `_headers`.
  - `docker build --platform linux/arm64 -f crates/server/Dockerfile .` works.
- [ ] **Step 3: Verify after merge and deploy.**
  - `curl -sI https://staging.lambdaria.dev/.trunk-lock` returns 404.
  - `/favicon.svg` returns 200.
  - The hashed `.wasm` has the immutable `Cache-Control`.
  - `curl -sI https://api-staging.lambdaria.dev/health` has no `via: ... Caddy` header.
  - The status still shows "Conectado (protocolo 1)".
- [ ] **Step 4: Commit.** `git commit -m "fix(deploy): staging hygiene from the M0 review"`

---

**Rust Book chapters:** R0 has almost no Rust, so its study note will point to the ADRs instead. Each ADR names where its decision shows up in the code that the owner already has notes for.

**Owner actions:**
- Merge PR #9, which adds R0 to the roadmap, before or with this plan.
- Only if the Dev can't change it: turn on private vulnerability reporting (Settings → Code security).
