# Core curriculum gaps: new masters (plan)

**Status:** Approved by the Tech Lead on 2026-12-13, at the owner's request (topic-level review of what a backend engineer is expected to know, compared with `content/` on `origin/main`).
**Owner actions:** none.

## Rules

- Every lesson is original, with our own explanations, examples and really-run outputs (content rules in `docs/content-format.md`). Nothing in the repository says a lesson is taken, based on or adapted from another work. Industry terms (saga, outbox, bounded context, strangler fig, fitness function) are fine.
- A master may end with **Further reading**: title, author and chapter only, optionally a link to the publisher's page. Never a download site. Never more than that.
- Before writing a master, re-check `content/` on `origin/main`: if the topic already appears with substance, extend nothing and report it.
- Questions, answers, traps and bosses stay in the private quiz repo, never in the public repo or the client.

## Delivery

New masters go into **existing core islands**. Each batch below is one PR pair (quiz PR first, then public), validated by QA Conteúdo on both heads. A batch holds 3–5 masters, grouped by island where possible. Neutral masters (no code) need only text and neutral questions; masters with code follow the usual core rule (Java examples run by the Java runner; track variants for active tracks come later, in the tracks' core-variant batches, per ADR 035).

Masters are appended after the island's last master (next `NN`), and the island's boss `requires` is not changed unless the new master teaches a technique the boss needs.

## Batches (in order)

| Batch | Island(s) | Masters | P |
|---|---|---|---|
| B1 | `architecture` | `architecture-characteristics`, `architecture-styles`, `clean-hexagonal`, `strategic-ddd`, `service-granularity-data` | 1 |
| B2 | `http-security`, `delivery`, `data` | `api-design-patterns`, `api-collections-safety`, `api-security-in-depth`, `unit-testing-principles`, `cdc-stream-processing` | 1 |
| B3 | `ai` | `ai-engineering`, `llm-internals`, `ai-agents` | 1 |
| B4 | `networking`, `scale-observability` | `transport-performance`, `production-readiness` | 2 |
| B5 | `architecture`, `career` | `monolith-migration`, `architecture-diagrams`, `staff-engineer` | 2 |
| B6 | `career` | `negotiation` (may ride with B11 if B11 opens first) | 3 |
| B7 | Java track, `spring` | `spring-ai` | 3 |
| B8 | deepen existing masters | `distributed-transactions`, `resilience`, `event-driven-architecture`, `ci-cd`, `ddd`, `design-patterns` (see the second pass) | 1–2 |
| B12 | `architecture` | `code-design` (new master); new chapters in `design-patterns` and `clean-hexagonal` (see the second pass) | 2 |
| B9 | `architecture`, `scale-observability`, `data` | `durable-execution`, `tail-latency`, `multitenancy`, `analytics-storage` | 2 |
| B10 | deepen existing masters | `reliability`, `technical-leadership`, `delivery/testing` (see the second pass) | 2 |
| B11 | `career`, `data`, Java `jvm` | `team-topologies` (or a chapter of `staff-engineer` if B6 is open), `local-first-sync`, scoped values in `java-21-to-25` | 3 |

The Linux and terminal island has its own plan (`core-linux-terminal.md`); its OS-concepts angle (processes, scheduling, virtual memory, file systems, concurrency primitives as the OS sees them) is part of that plan.

### What each master teaches

- **architecture-characteristics:** architecture characteristics ("-ilities") and choosing the few that matter; trade-off analysis; fitness functions; architecture quantum.
- **architecture-styles:** layered, modular monolith, microkernel, service-based, event-driven, space-based, microservices; a comparison table of when each fits.
- **clean-hexagonal:** the dependency rule; ports and adapters; use cases at the center; component cohesion and coupling; a small runnable example that swaps an adapter.
- **strategic-ddd:** core, supporting and generic subdomains; bounded contexts; context-map patterns (customer–supplier, conformist, anti-corruption layer, open host, published language); contexts to services.
- **service-granularity-data:** granularity disintegrators and integrators; data ownership; distributed data access patterns; contracts between services.
- **api-design-patterns:** cursor pagination; filtering and sorting; partial updates (PATCH, field masks); long-running operations; idempotent requests; versioning; standard errors.
- **unit-testing-principles:** the four properties of a good test; classical vs London school; stubs vs mocks and mocking only unmanaged dependencies; functional core, imperative shell; output, state and communication testing.
- **cdc-stream-processing:** log-based messaging; change data capture; stream–table duality; windowing; exactly-once in practice; the outbox through CDC.
- **ai-engineering:** prompting vs RAG vs fine-tuning; evaluation (offline sets, LLM-as-judge); guardrails; latency and cost; caching.
- **llm-internals:** tokenization, embeddings, attention and the transformer at backend-developer depth; why context windows and token costs behave as they do.
- **ai-agents:** tool use, planning loops, memory, multi-agent patterns, failure modes and how to bound them in a backend service.
- **transport-performance:** TCP handshake and slow start; head-of-line blocking; HTTP/2 and HTTP/3 (QUIC); TLS cost; latency vs bandwidth.
- **api-security-in-depth:** rate limiting as security; audit logging; service-to-service auth (mTLS, token exchange); capability-style tokens.
- **production-readiness:** a production-readiness review (stability, scalability, fault tolerance, catastrophe preparedness, monitoring, documentation); stability anti-patterns (cascading failures, chain reactions, unbounded result sets).
- **monolith-migration:** branch by abstraction; parallel run; decorating collaborator; splitting the database (shared DB, views, sync, moving data ownership). Extends the existing strangler-fig content.
- **architecture-diagrams:** C4 levels; diagrams as code; when a diagram earns its place next to ADRs.
- **staff-engineer:** technical vision and strategy; driving cross-team work; influence without authority. Complements `technical-leadership`.
- **negotiation:** offer negotiation and leveling for EU/US hiring.
- **spring-ai:** chat clients, RAG with vector stores, tool calling, testing.

## Second pass (owner, 2026-12-13)

More curriculum gaps found in a second pass. Concepts only; our own explanation and examples. Re-check `content/` before writing.

**Folded into B1** (same PR pair, already in progress):
- `architecture-characteristics`: an opening chapter on the fallacies of distributed computing, each tied to a pattern we already teach (retry, timeout, idempotency, TLS).
- `clean-hexagonal`: coupling vocabulary: domain, pass-through, common and content coupling; information hiding; connascence; afferent/efferent coupling and instability.
- `strategic-ddd`: business-logic patterns chosen by subdomain (transaction script, active record, domain model, event-sourced model) and a decision tree driven by core/supporting/generic.
- `service-granularity-data`: reuse trade-offs (copy, shared library, shared service, sidecar/mesh) and data ownership techniques (single/common/joint ownership; table split, delegate, consolidation; replicated column, replicated cache, data domain).

**Folded into B2:** `api-design-patterns` adds contracts and schema evolution (structural vs semantic breaking changes, expansion changes, tolerant reader, coexisting versions, Protobuf/Avro compatibility rules, stamp coupling).

**B8, deepen existing masters** (new chapters or an extra chapter; no new master unless the master is already full):
- `architecture/distributed-transactions`: the saga design space in three dimensions (sync/async communication, atomic/eventual consistency, orchestration/choreography) and what each combination costs. Our own words and our own names for the combinations.
- `scale-observability/resilience`: metastable failures and overload: retry storms, thundering herd, cache stampede, self-inflicted load, blocked threads, unbalanced capacities, unbounded result sets; governor; fail fast.
- `architecture/event-driven-architecture`: event notification vs event-carried state transfer; commands, events and queries; the single-writer principle.
- `delivery/ci-cd`: progressive delivery: deploy vs release, dark launch, parallel run with comparison, zero-downtime deploys, monorepo vs multirepo.
- `architecture/ddd` (tactical DDD gaps): a chapter on **domain services** (a rule that belongs to no single aggregate root, e.g. the credit-limit case already in the master, now solved with a stateless domain service; domain vs application service); a chapter on **repositories per aggregate** (one repository per root, never per table; load and save the whole aggregate; what this means with JPA cascades and lazy loading); and a chapter on **factories** for aggregates (creating a valid aggregate in one step so invariants hold from birth; factory method on the root vs a separate factory; reconstitution from storage vs creation).
- `architecture/design-patterns` (creational patterns): the master already has factory and builder in "Montar e receber objetos"; add a chapter that completes the creational family: **factory method** vs **static factory method** (`of`, `from`, `valueOf`), **abstract factory** (families of related objects, e.g. one per payment provider), **singleton** and why DI containers replace it (Spring beans as managed singletons; the global-state and testing trap), and **prototype** (copying a configured object; shallow vs deep copy trap). Each with a when-not-to-use.

**B12, code design and the rest of the patterns** (runs right after B8):
- New master `code-design` (PT "Design de código: smells e como evitá-los", EN "Code design: smells and how to avoid them"). Aimed at someone writing new code, not only fixing old code: each smell is taught as "how to notice it while you write and what to do instead", then how to fix it in existing code. Chapters: (1) what a smell is and why it costs (change cost, not taste); (2) bloaters: long method, large/god class, long parameter list, data clumps, primitive obsession (link to value objects in `ddd`); (3) change preventers and couplers: shotgun surgery, divergent change, feature envy, message chains, inappropriate intimacy; (4) dispensables: duplicate code, dead code, speculative generality, comments that explain bad code; (5) refactoring existing code safely: tests first, small steps, extract method, replace conditional with polymorphism, introduce parameter object, replace primitive with value object, IDE refactorings; (6) when not to refactor (deadline, code about to be deleted, no tests and no way to add them). Placement: `architecture` island, appended after its last master (next `NN`). Boss: a second boss for the island that requires only `code-design`: a messy service the player has to read, naming the smells and the fix. The existing boss `archipelago-split-brain` does not change.
- `architecture/design-patterns`, new chapter **behavioral patterns for backend**: Chain of Responsibility (Spring Security filters, interceptors, middleware), State (order/payment state machine, invalid transitions), Command (jobs, queues, the command side of CQRS). Brief mentions: Mediator, Visitor vs `switch` over sealed types (Java 21+).
- `architecture/design-patterns`, new chapter **structural patterns**: Facade (service facade, BFF) and Composite (composed rules, specification). Brief mentions: Bridge, Flyweight.
- `architecture/clean-hexagonal`, new chapter **SOLID without dogma**: each principle with the bug it prevents and how overdoing it hurts.
- Out on purpose: Memento, Iterator (built into the languages).
- New chapters go inside the existing masters; the only new master is `code-design`.

**B9, new masters:** `durable-execution` (workflows with activities, retries and replay, vs sagas), `tail-latency` (percentiles, why the mean lies, tail amplification under fan-out), `multitenancy` (per-tenant sharding, noisy neighbours, shared DB vs schema vs DB per tenant), `analytics-storage` (column-oriented storage, warehouse vs lake vs data mesh, systems of record vs derived data).

**B10, deepen:** `scale-observability/reliability` (chaos engineering, capacity planning); `architecture/technical-leadership` (architecture risk storming, ADR anti-patterns); `delivery/testing` (consumer-driven contract tests).

**B11 (P3):** `team-topologies` (Conway's law, inverse Conway maneuver), `local-first-sync` (sync engines, CRDTs beyond the two existing mentions), and scoped values in `java/jvm/java-21-to-25`.

## Third pass (owner, 2026-12-13)

A third pass deepened the syllabus of the API design, API security, unit testing, AI and staff engineer masters. Changes:
- `api-design-patterns` splits into two masters, both in `http-security`, both in B2:
  - **`api-design-patterns`:** resource hierarchy and naming, stable identifiers, null vs missing vs zero; standard vs custom methods; singleton sub-resources, association, cross-reference and polymorphic resources; partial updates (PATCH semantics, field masks); long-running operations (operation resources, polling vs callbacks, cancellation, rerunnable jobs).
  - **`api-collections-safety`:** cursor pagination with opaque tokens and their consistency, filtering syntax, batch operations (all-or-nothing vs partial success), criteria-based delete, import/export; versioning and compatibility plus the second-pass schema-evolution topics; soft delete; request deduplication (link to the idempotency-key lesson in `fintech`, do not repeat it); `validate_only`; resource revisions; retries with `Retry-After`; optimistic concurrency with ETag/If-Match.
- `api-security-in-depth` moves up to **P1 and B2**: RBAC, ABAC and capability-based security (macaroons) and when each fits; token lifecycle (revocation, storing tokens hashed, self-contained tokens vs a token database, encrypting claims); service-to-service (client credentials, JWT bearer grant, mTLS, service credentials, propagating user identity); audit logging, rate limiting as a control, STRIDE. Do not repeat CSRF, CORS, OAuth2/OIDC basics, JWT basics or injection.
- `unit-testing-principles` adds: observable behavior vs implementation details and test fragility; humble object and the four quadrants of code; integration tests against a real database (what to cover, staying fast, migration-based schema); anti-patterns (testing private methods, leaking domain knowledge, code pollution, mocking concrete classes).
- AI masters (B3) add: planning an AI feature and success metrics; evaluation pipelines, AI as a judge and its biases, comparative ranking; defensive prompting against prompt injection (`ai-engineering`). Training and post-training, sampling (temperature, top-p), hallucination causes, KV cache, quantization, batching, latency vs throughput, cost per token (`llm-internals`). RAG (chunking, hybrid retrieval, reranking), reflection, memory, model gateway, semantic cache, guardrails, feedback loops (`ai-agents`).
- `staff-engineer` moves up to **P2 and B5**: the role and archetypes; orienting in the organization (where you are, the terrain, where you are going); technical vision vs strategy; choosing projects; leading a big project and diagnosing a stalled one; influence at scale and being a role model.
- **Further reading:** each of these masters may end with one Further reading line (title, author, chapter only). The Tech Lead gives the entries in each batch's task message.

## Game mechanics: group exercises, puzzles and bosses

Original scenarios only.

The group exercises and puzzles are not part of M6 (duels), M7 (studying together) or M8 (group battle). They get a plan of their own, written after M7 and M8. Decided by the Tech Lead under the owner's delegation of 2026-12-22, open to the owner's review.

**For the plan of their own:**
- **Saga puzzle** (duel or chapter question): a business flow plus constraints; the player picks the communication/consistency/coordination mix; the server judges the trade-offs.
- **Architecture kata** (group battle / studying together): short brief; the group votes the top 3 characteristics, then the style; the server scores against expected trade-offs.
- **Event storming room** (studying together): a shared timeline; events, then commands, policies, aggregates and bounded contexts.
- **Risk storming** (group): each player rates risk on parts of a diagram; the group converges.
- **Authorization puzzle** (duel or chapter question): users, resources and rules; the player picks RBAC, ABAC or capabilities and the server checks the fit.
- **Evaluation room** (studying together): the group builds a small evaluation set for an AI feature and compares judges.

**Bosses and chapter questions, unchanged:**
- **Stability incident boss** (`resilience` or `production-readiness`): attacks are production failures (retry storm, slow dependency, unbounded query, stampede after a cache flush); answers are patterns (timeout, circuit breaker, bulkhead, load shedding, pagination, jittered backoff). Uses the existing incident format.
- **Production-readiness review** (boss of the island holding `production-readiness`): a service card with hidden defects found against a clock.
- **API review boss** (`http-security`, after B2): the boss shows a flawed API design (offset pagination on a changing list, a PATCH that wipes fields, a synchronous call for a ten-minute job, payment creation with no deduplication); each answer is the right pattern.
- **Test triage** (chapter question type): a test is shown; the player classifies it as valuable, fragile or useless and picks why (behavior vs implementation).

## Format change: `further_reading` (decided: adopt)

Dev task, after the language runners (Kotlin, Python, JS/TS, Go) and before the shell runner:
- an optional `further_reading` list in the master format (`title`, `author`, `chapter`, optional `publisher_url`), shown at the end of the lesson;
- `content check` rejects any `publisher_url` whose domain is not in an allowlist in the repo (publisher domains only);
- migrate any "Further reading" text lines already merged into the field in the same PR;
- docs: `docs/content-format.md`.
Done when: `check content` passes on main; a fixture with a non-allowlisted URL fails `check`; the lesson view shows the list (QA Lambdaria; Designer for the look).

Landed: masters list their books in `[[further_reading]]` in the front matter of `pt.md` and `en.md`, and `publisher_url` domains come from `content/publisher-allowlist.txt` ([docs/content-format.md](../../content-format.md)). `chapter` is optional: an entry that names the whole book leaves it out.
