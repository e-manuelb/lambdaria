# Core · Linux & the Terminal Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking. In this project, the Tech Lead bot delegates code and tooling tasks to the Dev bot and content tasks to the Conteúdo bot (the content author). The QA Lambdaria bot validates the code tasks (Tasks 1 and 2). The **QA Conteúdo** bot validates the content tasks (Tasks 3, 4 and 5). Task 2 is the only visual task, so the Designer bot reviews only that one (and draws its reference first).

> **Status:** Approved by the Tech Lead on 2026-12-13 (owner delegated the island's design to the Tech Lead).

**Goal:** the core gains a 12th island, **Linux & the Terminal** (PT "Linux e o Terminal"), playable on staging in PT and EN by every track. It teaches the shell, files and streams, permissions, processes and signals, the operating-system concepts under them (scheduling, virtual memory, file systems, the OS view of locks and threads), systemd and logs, SSH, and how to diagnose a sick server. It has 8 masters and one boss themed on a production server incident. Every shell output a lesson shows either comes from really running it in CI (a new shell runner) or is clearly marked as a transcript.

**Architecture:**
- **`crates/content` (`lambdaria-content`):**
  - `run-examples` gains a shell runner behind the ADR 034 `Runner` trait: `crates/content/src/run/shell.rs` plus one line in `run::runners()` (Task 1). Because the trait and `Example` are keyed by a language `Track` today, and `bash` is a neutral info string with no track, Task 1 widens that key to a **runner kind** (`Track(Track)` or `Shell`). The Java, Rust and other language runners do not change behavior.
  - One new optional `meta.toml` key on example files: `transcript = true` (Task 1). A transcript is shown with its output but is never executed. It is how lessons show `systemctl`, `journalctl`, `ssh`, `sudo`, `df`, `free` and anything else that cannot run safely or deterministically in CI.
  - Nothing else in the format changes. The island is ordinary core content: `content/core/linux/island.toml`, masters with no `topic` key, as the other 95 core masters.
- **`shared` and `server`:** no change. Progression (`crates/shared/src/progress.rs`) already reads island order and bosses from the content; `world::map_of` is generic for every island after M4 Task 17 (ADR 040).
- **`client`:** one visual change, Task 2. The world map's Santorini caldera rim has exactly 11 core pieces today (`crates/client/src/render/worldmap_outlines.rs`, baked by `tools/worldmap/bake.mjs` from the Designer reference `~/OpenBot/Shared/lambdaria-design/briefs/m4-world-islands`), and `island_count(Track::Core)` is hardcoded to 11 in `crates/client/src/render/worldmap.rs`. A 12th core island needs a 12th rim piece, a re-bake and the index arithmetic moved by one.
- **`content/core/linux/` (public, CC BY-SA 4.0)** and **`lambdaria-quiz/core/linux/` plus `bosses/server-oom-killer/` (private):** the island.
- **No new service and no cost.** The shell examples run in a new job, `shell-examples`, of the existing `content` workflow, on a free GitHub-hosted standard runner.

**Spec:** `docs/superpowers/specs/2026-12-03-lambdaria-design.md`, sections:
- 3 (anti-goals "unfair" and "hard to study");
- 6.1 (the core's islands around the plaza; no official logos or mascots: no Tux);
- 6.5 (techniques and backpack; no "Open in Atlas" link for new masters);
- 6.6 (declared order, one boss opens the next island, guests on the first island);
- 7.1 (the core island table; neutral chapters; real outputs);
- 7.3 (two repositories, CI rules, length limits, translation, answers never reach the client);
- 11 (bosses; the owner's M3 decision: a generic figure for all bosses but three);
- 12.5 (the budget: US$ 5–10 a month);
- 13 (content plan).

ADRs 004, 017, 029, 031, 033, 034, 035 and 040.

**Roadmap and spec text:** the exact edits that put this island into spec 7.1 and 13 and into the roadmap are in `~/OpenBot/Shared/lambdaria-plans/spec-edits-2026-12-13.md`, applied by one docs-only Dev PR that also copies this plan to `docs/superpowers/plans/core-linux-terminal.md`. The spec text this island needs, for reference:
- 7.1 table row: `| Linux & the Terminal | — (new, owner 2026-12-13) | shell, files and streams, permissions, processes and signals, OS concepts (scheduling, virtual memory, file systems), systemd and logs, SSH, server diagnosis |`.
- 7.1 "Real outputs": shell examples run in CI in a throwaway directory as an unprivileged user; commands that cannot run safely or deterministically in CI are shown as transcripts, marked as such.
- 13: "Core: Linux & the Terminal" with a link to this plan.

**Owner decisions this plan applies:**
- **2026-12-13:** a new core island "Linux and the terminal", language-neutral; its design is delegated to the Tech Lead.
- **2026-12-13:** yes to a shell runner, so shell outputs are real.
- **2026-12-13:** one island per PR pair (quiz PR first), validated by QA Conteúdo; PT and EN written together.
- **2026-12-13 (`core-curriculum-gaps.md`):** lessons are original; a master may end with "Further reading" (title, author, chapter, optional publisher link; never a download site). Until the Dev's `further_reading` field lands, it is a plain paragraph in that form; after, it is the field.
- **From C0/C1, unchanged:** content tasks go to Conteúdo, code to the Dev; quiz content lives only in `lambdaria-quiz`; core masters have 5 chapters (4 + extra) and 3 techniques; bosses use the generic figure.

## Global Constraints

- **No quiz content in public.** Questions, answers, traps, incidents, boss attacks and phase 2 items go only to `lambdaria-quiz`. This plan names traps and incidents by topic only.
- **Language-neutral.** Every code block is `bash` (or `text`/`log`/`ini` for files and logs). No track variants: a shell lesson is the same for a Java and a Swift player. Questions are tagged `neutral` (the C0 rule that tagged bash-code questions `java` does not apply here; see Task 1, Step 4).
- **Real or marked.** Every shown output is either produced by `run-examples --track shell` or belongs to an example with `transcript = true`, whose first line is a comment `# Transcript: <why it is not run>` (PT `# Transcrição: <motivo>`). Hand-typed output that pretends to be real is a review failure.
- **Authoring rules that keep outputs stable** (so normalization stays small):
  - never print raw PIDs, inode numbers, timestamps, sizes of things the runner does not create, or `ls -l` dates; print relationships instead (`[ "$child" -ne "$$" ] && echo "different process"`), or set dates with `touch -d '2026-01-01 00:00 UTC'`, or count bytes the example wrote (`wc -c`);
  - no network, no `sudo`, no `sleep` longer than 2 s, no job that depends on scheduling order unless it waits explicitly (`wait`, a FIFO, `flock`);
  - examples that start background processes kill them before they end.
- **Original content.** Every paragraph and example is our own. Man pages are cited by name and section (`signal(7)`, `proc(5)`), never pasted. Further reading per master: at most two entries, title, author, chapter. Allowed Further reading entries: "Operating Systems: Three Easy Pieces" (Remzi H. Arpaci-Dusseau and Andrea C. Arpaci-Dusseau; free, author-published), "The Linux Command Line" (William Shotts; free, author-published), "How Linux Works" (Brian Ward), "The Linux Programming Interface" (Michael Kerrisk), "Systems Performance" (Brendan Gregg). No download links except the authors' own sites.
- **No overlap with existing core masters:** `delivery/05-containers-12-factor` owns PID 1 in containers, `exec` in entrypoints and cgroups as Docker uses them; `scale-observability` owns structured logs and metrics; `delivery/01-git-internals` owns git. Linux masters link to them as prerequisites or "see also", they do not reteach them.
- **Sizes:** the core sizes of `check` and `check-quiz` (chapter and question length limits, 10–14 questions per master, 1–2 traps, 3–4 incidents). About 3k words of lesson text per master per language.
- **Trademarks:** "Linux" is named as a fact; no Tux, no distribution logos (spec 6.1).

## Review Focus

- **QA Lambdaria (Tasks 1, 2):** the runner cannot touch anything outside its temp dir, cannot reach the network, does not run as root; outputs are stable over 20 runs; other runners report identical numbers; the map draws 12 core pieces in order with no index collision with language tracks.
- **Designer (Task 2):** the 12th rim piece fits the caldera and the bridges, per the m4-world-islands reference and ADR 024.
- **QA Conteúdo (Tasks 3–5):** every output is real or a marked transcript; every transcript is plausible for the pinned distribution (Ubuntu 24.04, systemd 255, OpenSSH 9.6, bash 5.2); questions are tagged `neutral`; the boss's attacks are each answered by a technique a required master teaches; nothing duplicates the containers or observability masters; originality spot-check.

## Curriculum

**Island:** id `linux`, folder `content/core/linux/` (unique across the tree: no other island, master or boss id is `linux`), `atlas_regions = []` (new, not from the Atlas), final `order = 2`, `bosses = ["server-oom-killer"]`.

**Topic:** core masters have no `topic` key. For duels and the catalog, the island id `linux` is the topic, as with every core island.

**Position: right after Networking, before Algorithms.** Networking (ports, DNS, proxies) is the only core island a newcomer needs before a terminal, and every island after it (delivery's git and containers, data's `psql`, scale's logs, system design's servers) assumes the terminal. Guests still start on Networking (order 1), so the guest path is unchanged.

| NN | Master id | Title (EN) | PT title | Scope |
|---|---|---|---|---|
| 01 | `shell-and-pipes` | The shell and pipes | O shell e os pipes | What a shell is (a program that reads a line, expands it, runs programs); `PATH` and `type`/`command -v`; quoting and word splitting; globbing; exit status and `$?`, `&&`/`\|\|`; pipes connect stdout to stdin; `grep`, `sort`, `uniq -c`, `cut`, `wc`, `xargs`; `set -euo pipefail` and why `pipefail` matters. Extra: writing a small safe script (`shellcheck` as advice, `trap ... EXIT` cleanup). |
| 02 | `files-and-streams` | Files, directories and streams | Arquivos, diretórios e fluxos | The tree from `/`; `/etc`, `/var/log`, `/tmp`, `/proc`; "everything is a file" and its limits; file descriptors 0/1/2; `>`, `>>`, `2>&1` order, `/dev/null`; here-docs; `tee`; `find`, `stat`; hard links vs symlinks; a deleted file still open still uses disk. Extra: `tail -f`, `less +F` and log rotation by rename. |
| 03 | `permissions-and-users` | Users, groups and permissions | Usuários, grupos e permissões | Users and groups, `id`; `rwx` for files vs directories; octal modes; `chmod`/`chown`; `umask`; why `chmod 777` is wrong; setuid as a concept; `sudo` and least privilege (transcripts); service users with no shell. Extra: ACLs and `x` on directories as "may traverse". |
| 04 | `processes-and-signals` | Processes and signals | Processos e sinais | A process: PID, parent, environment, cwd, fds; `fork` + `exec` as the shell does it; `ps -o`, `pstree`; foreground, background, `jobs`, `wait`; exit codes 128+N; signals `TERM`, `INT`, `KILL`, `HUP`, `CHLD`; `trap`; why `kill -9` first is wrong; zombies and orphans; `nohup`. Extra: process groups and why Ctrl-C reaches the whole pipeline. |
| 05 | `os-under-the-shell` | What the kernel does under the shell | O que o kernel faz por baixo do shell | The OS-concepts master: system calls as the only door (`strace` as a transcript); scheduling (time slices, runnable vs sleeping, load average, `nice`); virtual memory (address spaces, pages, RSS vs VSZ, page cache, swap, the OOM killer); file systems (inodes, directories as name→inode maps, the page cache and `fsync`); concurrency as the OS sees it (threads are tasks sharing memory, `/proc/<pid>/task`, locks that sleep in the kernel as futexes, `flock` between processes, context switches). Extra: reading `/proc/self/status` and `/proc/meminfo`. Further reading: "Operating Systems: Three Easy Pieces", Arpaci-Dusseau and Arpaci-Dusseau, ch. 4–7 (processes and scheduling), 13–15 (address spaces), 39–40 (files and directories). |
| 06 | `systemd-and-logs` | systemd, services and logs | systemd, serviços e logs | Init and PID 1 on a host (containers stay in delivery/05); units, `systemctl status/start/enable`, `Restart=` and restart loops, `journalctl -u -f --since`, exit codes in unit status; writing a minimal unit file (`ini` block, not executed); environment and `EnvironmentFile=`; log levels and where stdout of a service goes; `logrotate` as a concept. All `systemctl` and `journalctl` output is transcript. Extra: timers instead of cron. |
| 07 | `ssh-and-keys` | SSH and keys | SSH e chaves | Public-key login; `ssh-keygen -t ed25519` (runnable in the temp dir: fingerprint printed as a relationship, not a value); `authorized_keys` and its permissions (why `0600`/`0700` matter, sshd refuses otherwise); `known_hosts` and host key verification; `~/.ssh/config`; agent and forwarding risks; `scp`/`rsync`; port forwarding; disabling password login. Connections to hosts are transcripts. Extra: hardening checklist (no root login, fail2ban as a concept). |
| 08 | `diagnosing-a-server` | Diagnosing a sick server | Diagnosticando um servidor doente | A method, not a tool list: what changed, then USE (utilization, saturation, errors) per resource. CPU (`top`, `uptime`, load vs cores), memory (`free`, OOM lines in `dmesg`), disk (`df -h`, `df -i`, `du`, deleted-but-open files with `lsof +L1`), network (`ss -ltnp`, port already in use), processes (`ps` sorted, zombies), logs (`journalctl -p err`). Mostly transcripts; the runnable parts work on files the example creates in its temp dir (`du`, `find -size`, a held-open deleted file shown with `ls -l /proc/$$/fd`, normalized). Extra: writing the incident note (timeline, cause, fix, follow-up). Further reading: "Systems Performance", Brendan Gregg, ch. 2 (methodologies). |

Prerequisites: 02 on 01; 03 on 02; 04 on 01; 05 on 04; 06 on 04; 07 on 03; 08 on 05, 06 and 07. Later core masters may declare a `linux` master as prerequisite (for example `delivery/05-containers-12-factor` on `processes-and-signals`); that is optional and not part of this plan.

Each master has 5 chapters (4 required + 1 extra) and 3 techniques. Technique **names** in play for the boss (ids chosen in Task 4):
- Quote every expansion;
- `set -euo pipefail` in scripts;
- Redirect stderr explicitly;
- A deleted open file still holds disk;
- Least privilege, never `777`;
- Key files `0600`, `.ssh` `0700`;
- `TERM` before `KILL`;
- Reap children or they become zombies;
- RSS, not VSZ, is what the OOM killer counts;
- Read the unit's status and journal before restarting;
- `Restart=` with a limit, not forever;
- Verify host keys, never skip them;
- Check `df -i` when `df -h` says there is space;
- Find who holds the port before changing it;
- Start from what changed.

**Boss `server-oom-killer`, "The OOM Killer" (PT "O Assassino OOM").** The theme is one bad night on a production server: the disk fills with logs, a service crash-loops under systemd, a runaway process eats memory until the kernel kills the wrong one, a deploy key has the wrong permissions, a restart fails because the port is held. `requires` all 8 `linux` masters. 8 phase 1 attacks in the formats `stack`, `log` and `ticket` (at least two of each), each answered by one technique above; 4 phase 2 items (`choice`, `bug` or `complete`, tagged `neutral`, code in `bash`). Generic figure, no Designer work.

## Tasks

### Task 1: Shell runner for real outputs (Dev; QA Lambdaria)

**Queue position:** in the Dev queue **after the language runners** (C2 Kotlin, C3 Python, C4 JS/TS, C5 Go) **and after the `further_reading` format task of `core-curriculum-gaps.md`**. Masters (Task 4) start only after this task is on `main`.

**Files:**
- Create `crates/content/src/run/shell.rs` (`ShellRunner`).
- Modify `crates/content/src/run/mod.rs`: the runner kind, one line in `runners()`, collection of `bash` example files.
- Modify `crates/content/src/meta.rs` (or wherever file entries are parsed) and `crates/content/src/check.rs`: the `transcript` key and its rule.
- Modify `crates/content/src/main.rs`: `--track shell` accepted.
- Modify `.github/workflows/content.yml`: job `shell-examples`; the other jobs gain `--skip shell_`.
- Modify the 4 existing bash examples with outputs in `content/core/delivery/01-git-internals/` (`historico.sh`, `resgate.sh`, `bisect.sh`) and `content/core/delivery/05-containers-12-factor/` (`cgroup.sh`): `transcript = true` in `meta.toml` plus the PT/EN line-1 note. Their text and outputs do not change otherwise.
- Docs: `docs/adr/034-*.md` gains a dated section "Shell (core Linux Task 1)"; `docs/content-format.md` documents `transcript` and shell examples; `content/TRANSLATING.md` says transcripts keep the command and output identical in PT and EN, only the note line is translated.
- Tests and fixtures under `crates/content/tests/fixtures/shell-content/`.

**Behavior:**
- **Runner kind.** `Runner::track()` becomes `Runner::kind() -> RunnerKind` with `RunnerKind::{Track(Track), Shell}`. `Example` carries the kind instead of a bare `Track`. Collection takes an example file when its block's language maps to a language track that has a runner (unchanged) **or** its `lang` is `bash`/`sh`, it has an output, and it is not `transcript = true` (kind `Shell`). The ADR section records why: `bash` is neutral, it is not a track, and the next neutral runner (if any) adds a variant, not a fake track.
- **What runs.** Command `bash <file>` only (the file's `command`, if set, must start with `bash `). Files of the same example are written into the work dir first, as the other runners do.
- **Sandbox, in CI** (job `shell-examples`, `runs-on: ubuntu-24.04`):
  - a step creates an unprivileged user `dev` (uid 1000 if free, else whatever `useradd` gives; output normalizes it) with no sudo rights;
  - each example runs in a fresh `mktemp -d` owned by `dev`, as `dev`, with `env -i HOME=<dir> USER=dev LOGNAME=dev LC_ALL=C.UTF-8 TZ=UTC PATH=/usr/local/bin:/usr/bin:/bin`, `umask 022`, `bash --noprofile --norc`;
  - no network: the run is wrapped in `unshare --net` (started as root, then privileges dropped with `setpriv --reuid dev --regid dev --init-groups`), so only loopback exists;
  - the child runs in its own process group, and the whole group is killed after the run or at the 30 s timeout;
  - the temp dir is removed after the run.
- **Locally,** the runner refuses to run as root, and without `unshare` permissions it runs without the network namespace but prints a warning that the run is not sandboxed. It never runs outside a temp dir.
- **Normalization** (applied to the run's output before comparing, and documented in the ADR section): the work dir's absolute path → `/home/dev/lab`; the user and group names → `dev`; the numeric uid/gid → `1000`; the hostname → `server`. Nothing else is normalized: PIDs, timestamps and sizes are kept out of outputs by the authoring rules (Global Constraints). A recorded output that needs more normalization is a content bug, not a runner feature.
- **`transcript = true`:** `check` requires the file's first line to be a comment starting with `# Transcript` (EN) or `# Transcrição` (PT) in the matching language file, requires an output, and `run-examples` never executes it. It is legal on any example file in any track, so the existing delivery examples use it too.
- **Versions step.** The job prints `bash --version | head -1`, `ls --version | head -1` (coreutils), `ssh -V`, `systemctl --version | head -1` (for authors writing transcripts) and fails if bash's major.minor is not the pinned `5.2`.
- **`strace`:** not executed. `strace` output is always a transcript (its syscall list changes with libc and kernel).

- [ ] **Step 1: Tests first.** Unit tests in `run/shell.rs` and `run/mod.rs`:
  - `bash_example_is_collected_as_shell`;
  - `transcript_example_is_not_collected`;
  - `transcript_needs_note_line_and_output` (in `check`);
  - `shell_command_must_start_with_bash`;
  - `work_dir_and_user_are_normalized`;
  - `java_and_rust_collection_unchanged`.

  Integration tests in `tests/run.rs`, `#[ignore]` unless `bash` 5.2 and `unshare` are available; `shell-examples` runs them with `--ignored shell_`:
  - `shell_example_runs_and_matches` (a pipe with `sort | uniq -c`);
  - `shell_exit_status_matches` (`false; echo $?`);
  - `shell_stderr_redirection_matches` (`2>&1` order);
  - `shell_permissions_example_matches` (`umask`, `chmod 600`, `stat -c '%a %U'` normalized);
  - `shell_signal_trap_matches` (a child that traps `TERM` and prints, killed and `wait`ed);
  - `shell_cannot_reach_network` (`bash -c 'exec 3<>/dev/tcp/1.1.1.1/80'` fails);
  - `shell_cannot_write_outside_dir` (`touch /etc/x` fails with permission denied);
  - `shell_background_process_is_killed` (an example that leaves `sleep 300 &` running; after the run no `sleep 300` remains);
  - `shell_timeout_reports_timed_out`;
  - `shell_output_is_stable` (every fixture 20 times, identical).
- [ ] **Step 2: Implement.** Teaching comments go at:
  - `RunnerKind` and its `match` (Rust Book ch. 6);
  - `ShellRunner` as one more `Box<dyn Runner>` (ch. 18);
  - the environment map and command building (ch. 8);
  - the normalization iterator chain (ch. 13);
  - the child process, its process group and timeout (ch. 16);
  - the `Result` chains (ch. 9).
- [ ] **Step 3:** Run `run-examples content --track java` and `--track rust` (and every language runner already merged), PT and EN. Same counts and warnings as `main`; paste the summaries into the PR. Run `check content`: the 4 delivery examples pass as transcripts.
- [ ] **Step 4:** Confirm `check-quiz` accepts a core question tagged `neutral` whose code block is `bash`. If it rejects it (or forces a track tag), fix the rule in the same PR, with a test `neutral_bash_question_in_core_is_accepted`, and record it in the ADR section.
- [ ] **Step 5:** Paste into the PR one real mismatch captured from `shell-examples` (a throwaway commit with a wrong recorded output, reverted before review), and the job's run time.
- [ ] **Step 6: Commit.** `feat(content): shell example runner`

**Done when:**
- Every test passes, including the ignored ones in `shell-examples`; all `content.yml` jobs and `ci` are green.
- **Commands QA Lambdaria runs from a clean checkout** (Linux with bash 5.2, as a normal user):
  - `cargo test -p lambdaria-content --locked`;
  - `cargo test -p lambdaria-content --locked --test run -- --ignored shell_`;
  - `cargo run -p lambdaria-content --release --locked -- run-examples crates/content/tests/fixtures/shell-content --track shell --lang en`, every fixture matching;
  - the same command run 3 times gives identical output;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track shell`, which reports 0 run examples and 4 transcripts skipped, and passes;
  - `cargo run -p lambdaria-content --release --locked -- run-examples content --track java --lang pt`, same summary as `main`;
  - `cargo run -p lambdaria-content --release --locked -- check content`, passing;
  - `sudo cargo run ... run-examples ... --track shell` refuses to run.
- **A sample example passes:** QA adds to a scratch copy of the fixture tree a 4-line example (`printf 'b\na\nb\n' | sort | uniq -c`), records its output, and it matches; changing one character gives a mismatch.
- **Sandbox holds:** the network and write-outside tests pass in CI, and QA reads the job definition to confirm the run is not as root.
- **Time and cost:** the job runs on a free standard runner and finishes the fixtures in under 2 minutes.
- The ADR 034 shell section, `docs/content-format.md` and `content/TRANSLATING.md` are updated.
- Not visual.
- After merge, `deploy-staging` for the merge commit is green.

**Rust Book:** ch. 6, 8, 9, 13, 16, 18.

### Task 2: A 12th core island on the world map (Designer, then Dev; visual: QA Lambdaria + Designer)

**Needed:** yes. Placement is not pure content data: the core's rim shapes are baked and the core count is hardcoded to 11.

**Map place (decision):** the walkable island uses M4 Task 17's generic island, tinted with the core biome; no new walkable map. On the world map, Linux & the Terminal is a **12th piece of the Santorini caldera rim**, the **2nd piece clockwise** from the plaza (its order), between Networking and Algorithms, joined to both by the rim's wooden bridges. The rim stays one ring; the 11 existing pieces are re-cut into 12, so every core island after Networking moves one piece along. Maps hold no content ids (ADR 040): pieces are bound to islands by order, as today.

**Step A (Designer):** amend the reference in `~/OpenBot/Shared/lambdaria-design/briefs/m4-world-islands/` so `santorini()` in `m4-art.js` cuts the rim into 12 pieces (clockwise from the piece nearest the plaza, bridges k→k+1), and add the Linux island to `m4-content.js`. Same style, ADR 024 and the existing reference; the defect list passed. The Tech Lead approves it under the delegation.

**Step B (Dev), gate: Step A approved, M4 Task 17 on `main`, and Task 3 on `main` (so the 12th piece has an island to show):**
- Re-bake `crates/client/src/render/worldmap_outlines.rs` with `tools/worldmap/bake.mjs` from the amended reference; the header comment says "the core's 12".
- `crates/client/src/render/worldmap.rs`: `island_count(Track::Core)` returns 12 (preferably from a constant shared with the bake's output, so the next change is one number); `island_index` for language tracks uses `1 + core_count + 8 * (t - 1) + i` instead of the literal `12`.
- Tests: `core_has_twelve_rim_pieces`, `island_indexes_do_not_collide` (every track × island index unique and within the baked outlines), `linux_is_second_core_piece` (by order).
- Captures: the world map before and after, at the zoom levels the M4 checklist uses.
- Commit `feat(client): a 12th core island on the world map`.

**Done when:**
- `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and the wasm size check pass; `ci` green.
- QA Lambdaria, from a clean checkout: `node tools/worldmap/bake.mjs` (as the README of the bake says) reproduces the committed `worldmap_outlines.rs` byte for byte; the tests above pass.
- On staging: the world map shows 12 core pieces with bridges; the Linux piece is labelled and sits between Networking and Algorithms (after Task 4; before it, at the end of the ring); the Kotlin, Rust and other track islands keep their shapes; sailing to Linux lands on the generic island.
- Designer approved the PR head; QA Lambdaria approved the same SHA.
- After merge, `deploy-staging` is green.

**Rust Book:** ch. 3 (constants), 8 (vectors), 11 (tests).

### Task 3: Linux island skeleton (Conteúdo; QA Conteúdo)

**May run any time** (no examples, no outputs), even before Task 1.

**Files (public):**
- `content/core/linux/island.toml`: `id = "linux"`, `order = 12` (temporarily last; see choice 2), `atlas_regions = []`, `bosses = []`.
- `content/core/linux/pt.toml` and `en.toml`: `name` ("Linux e o Terminal" / "Linux & the Terminal") and a one-sentence `intro`.
- `content/i18n.toml`: the `core/linux` entry.
- `content/GLOSSARY.md`: the island name in PT and EN and the terms that stay in English in both (`shell`, `pipe`, `stdin`, `stdout`, `stderr`, `file descriptor`, `inode`, `umask`, `PID`, `signal` names, `zombie` as a term, `page cache`, `swap`, `OOM killer`, `unit`, `journal`, `known_hosts`, `authorized_keys`). `tools/content/glossary-coverage.sh` passes.
- `content/README.md`: "12 islands" and the islands count row.

**Files (quiz):** `core/linux/.gitkeep`; `README.md` tree.

**Behavior:** an empty island at the end of the core locks nothing after it (progress opens the next island only past a boss). Players who beat Career see it with no masters, as other skeletons were accepted.

- [ ] **Step 1:** Write the files; run `check content`, quiz `check`, `tools/content/glossary-coverage.sh`.
- [ ] **Step 2: Commits.** `feat(content): Linux island skeleton` (public) and `chore: Linux island folder` (quiz). Quiz PR merged first.

**Done when:**
- Both CIs green; `cargo run -p lambdaria-content --release --locked -- check content` passes and `cargo run -p lambdaria-content --release --locked -- stats content` lists 12 core islands.
- On staging, the core catalog lists Linux & the Terminal last, with no masters; Networking through Career open exactly as before for a test account.
- Not visual.

### Task 4: The Linux island: 8 masters and the boss, one PR pair (Conteúdo; QA Conteúdo)

**Gate:** Task 1 on `main` (outputs come from the merged runner) **and** Task 2 on `main` (so moving the island to order 2 draws all 12 pieces in order).

**Board row:** `[Conteúdo] Core Linux Task 4: island linux`.

**Size:** 8 masters × about 3k words ≈ 24k words per language plus the quiz: one PR pair. If the draft goes over 35k words per language, the Tech Lead splits it into two pairs before delegating (masters 01–04, then 05–08 plus the boss), the boss always in the last pair.

**Checklist for every master** (in `NN` order):
- [ ] **Step 1:** Write `content/core/linux/<NN>-<master-id>/`: `meta.toml` (`id`, `order`, `techniques`, `npc_look`, chapters, files with `lang = "bash"`, `transcript = true` where needed, `prerequisites`; no `topic`, no `atlas_id`, no `atlas_page`), `pt.md`, `en.md`. Same master in `lambdaria-quiz/core/linux/<NN>-<master-id>/`. PT and EN together.
- [ ] **Step 2: Shape.** 4 required chapters plus 1 extra; each with an idea file, one or two examples (runnable where the Global Constraints allow, transcript otherwise), 2–3 questions. 1–2 traps (find the line; `nature` `practice` or `security` where it fits: permissions and SSH traps are `security`), 3–4 incidents (a log or a terminal session plus a question). 10–14 questions, at least 2 `bug` and 2 `complete`, all tagged `neutral`. "See it in": `deploy/staging/install.sh`, `deploy/staging/backup.sh` and `docs/deploy.md` are real Lambdaria shell and ops files and may be pointed at by path. Man pages cited by name and section. The master ends with its "Further reading" (plain paragraph until the `further_reading` field lands, the field after), where the curriculum table gives one; others may add one from the approved sources.
- [ ] **Step 3: Commit** `feat(content): core linux <master-id>` in each repository.

**Boss:**
- [ ] **Step 4:** Write `lambdaria-quiz/bosses/server-oom-killer/`: `meta.toml` (`id`, `island = "core/linux"`, `requires` = all 8 masters, 8 `[[attacks]]` in `stack`/`log`/`ticket` with their right technique, 4 phase 2 items tagged `neutral`), `pt.toml`, `en.toml`.
- [ ] **Step 5:** `content/core/linux/island.toml`: `bosses = ["server-oom-killer"]`, `order = 2`; renumber `algorithms` through `career` from 2–11 to 3–12 in their `island.toml`. `content/README.md` table reflects the new order. Commit `feat(content): core linux boss and island order`.

**Then:**
- [ ] **Step 6:** Run from both checkouts side by side: `run-examples content --track shell --only core/linux --lang pt`, then `--lang en`; `run-examples content --track java --only core --lang pt` (unchanged); `check content`; `check-quiz` (no baseline writes); `pair --n 10 --seed <PR number>`.
- [ ] **Step 7:** Open both PRs (`feat(content): core island linux`), linked; paste `pair` and `run-examples` summaries into the quiz PR body. Send both to QA Conteúdo.

**Done when:**
- `ci`, `content.yml` (all jobs, including `shell-examples`) and the quiz `check` green.
- `check content` with no length warning and equal PT/EN structure; `check-quiz` with no finding and no baseline change; the boss passes it.
- Every non-transcript output was produced by `run-examples --track shell`; QA Conteúdo reruns one example per master from a clean checkout (`cargo run -p lambdaria-content --release --locked -- run-examples content --track shell --only core/linux/<NN>-<id> --lang pt`).
- Every transcript has its note line and is plausible for Ubuntu 24.04; QA Conteúdo spot-checks one transcript per master on a real or virtual Ubuntu 24.04 machine where safe.
- QA Conteúdo approves both heads after the `pair` review and the originality spot-check (3 paragraphs per master).
- Merged quiz first, then public; `deploy-staging` green.
- On staging: a test account that had beaten the Networking boss sees Linux open and Algorithms locked; after beating `server-oom-killer`, Algorithms opens. A fresh account and a guest still start on Networking. QA Conteúdo plays one chapter of each master; the world map shows Linux as the 2nd rim piece.
- The boss shows the generic figure. Not visual: no Designer review.

**Reference:** man pages by name and section; "Operating Systems: Three Easy Pieces" (Arpaci-Dusseau and Arpaci-Dusseau), "The Linux Command Line" (Shotts), "How Linux Works" (Ward), "The Linux Programming Interface" (Kerrisk), "Systems Performance" (Gregg) as background and Further reading only; lessons are original.

### Task 5: Close the Linux island (Conteúdo for the docs PR; QA Conteúdo runs the checklist)

**Files:**
- `docs/manual-tests/core-linux.md`: the staging checklist below, with results.
- `content/README.md`: islands and masters counts (12 core islands, 103 core masters plus whatever `core-curriculum-gaps.md` batches have merged), and "shell" in the outputs row.
- Roadmap row "Core · Linux & the Terminal": status "done" with the merge SHAs.

**Staging checklist:**
- the catalog and dock list 12 core islands in order, Linux 2nd;
- the world map draws it between Networking and Algorithms, with bridges;
- progression: Networking boss → Linux open; `server-oom-killer` → Algorithms open; guest path unchanged;
- one master per track tab (Java, Rust, Kotlin) shows the same bash lesson;
- transcripts show their note line in PT and EN;
- the boss fight's 8 attacks and 4 phase 2 items work in PT and EN.

- [ ] **Step 1:** Run the checklist on staging; write the file. **Step 2:** PR `docs: close core Linux island`.

**Done when:** `docs/manual-tests/core-linux.md` is on `main` with every item passing; `ci` green; the roadmap row says done.

## Order and parallel work

- **Dev queue:** language runners (C2 Kotlin, C3 Python, C4 JS/TS, C5 Go) → `further_reading` field (`core-curriculum-gaps.md`) → **Task 1** (shell runner) → **Task 2** (map), Task 2 also gated on M4 Task 17 and on Task 3.
- **Designer:** Task 2 Step A can be drawn any time the Designer is waiting.
- **Conteúdo:** Task 3 any time (it does not count against the three active tracks; it is one small core PR). Task 4 after Tasks 1 and 2. Task 5 after Task 4's deploy.
- The island does not occupy a track slot of "three active tracks"; it is delegated as core work when its gates open.

## Choices made where the spec is silent

1. **Id `linux`,** short and unique, equal to its folder; master ids are plain kebab-case with no prefix, as the other core masters.
2. **Skeleton at order 12, final order 2 in Task 4.** An empty island in the middle would lock every island after it (`open_islands` needs a beaten boss), so the skeleton waits at the end and moves when its boss lands. Cost: on staging, accounts that had already passed Networking must beat the Linux boss before Algorithms reopens. Accepted before launch; no production players exist. Reversible: put `linux` back at 12.
3. **8 masters:** one per owner topic (7) plus the OS-concepts master the coordinator asked for, within the core's range (2–25 masters per island, average about 9).
4. **Ubuntu 24.04 as the reference system** for transcripts: it is the CI runner and the most common server distribution; lessons say so once, in master 01.
5. **Transcripts over fakes:** anything needing root, systemd, a remote host or real hardware state is a transcript, never simulated with mocks.
6. **Questions tagged `neutral`,** not `java` as C0 did for bash: this island has no language, and `neutral` keeps it in every track's study session.
7. **No overlap:** containers, observability and git stay in their islands; Linux links to them.

## Decisions

- Island `linux`, order 2, 8 masters, boss `server-oom-killer`.
- Shell runner `run/shell.rs`, runner kind `Shell`, CI job `shell-examples`, `transcript = true` meta key.
- Map: 12th caldera rim piece, 2nd clockwise; Task 2 needed (Designer reference + Dev re-bake).

## ADRs changed

- **ADR 034:** dated section "Shell (core Linux Task 1)": the runner kind, the sandbox, the normalization list, `transcript`.
- **ADR 040:** no change (maps stay content-free; the world map's rim count is client art, recorded in the Task 2 PR).

## Owner actions

None.
