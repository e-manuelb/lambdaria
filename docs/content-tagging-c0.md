# C0 core tagging

Task 8 of the [C0 plan](superpowers/plans/c0-atlas-conversion.md)
classifies every chapter of the core track (spec 7.1):

- **neutral:** the topic does not depend on the language. The text is
  written once; only the code blocks, and the questions that show code,
  vary per track.
- **language-bound:** the chapter is about one language's API, runtime or
  framework. In `meta.toml` it has `bound = "java"`
  ([format](content-format.md#master-metatoml)). Later tracks add their own
  chapter for the same topic.

Following open question 5, no master moves into the Java track in C0: the
language-bound chapters stay in the core, tagged `java`.

"Its Java or Spring notes become per-track notes" marks a neutral chapter
whose text has a short aside about Java or Spring next to the neutral point;
a track writing its variant adapts that aside, not the chapter.

**Totals:** 457 core chapters, 50 language-bound, 407 neutral.

## Question tags

Each core question in `lambdaria-quiz` is tagged by these rules
([format](content-format.md#master-metatoml-private)):

- a question with Java or Kotlin code is tagged with that code's track
  (`java`; SQL, YAML and shell code also count as `java`, as the converter
  does);
- a question whose code is not program source (plain text, HTTP, JSON,
  properties, Dockerfile, Terraform, Nginx or DNS zone snippets) is tagged by
  its content: `neutral`, unless answering needs Java, JVM or Spring
  knowledge (a Spring property, for example), then `java`;
- a question that needs a Java, JVM or Spring API, behavior or syntax to
  answer is tagged `java`, even without code;
- every question of a language-bound chapter is tagged `java`;
- every other question is `neutral`. A question that only sets the scene in
  a Spring service, but whose answer needs no Java knowledge, stays
  `neutral`.

`lambdaria-content stats --quiz <quiz> --by-tag` prints the counts per tag
and per chapter.

**Question totals:** 1,115 core questions, 362 `java`, 753 `neutral`. This table names chapters only; no question text is
quoted here (ADR 004).

## Chapters

| Master | Chapter | Class | Why |
|---|---|---|---|
| `ai/01-llms-rag` | 1 | neutral | neutral topic |
| `ai/01-llms-rag` | 2 | neutral | neutral topic |
| `ai/01-llms-rag` | 3 | neutral | neutral topic |
| `ai/01-llms-rag` | 4 | neutral | neutral topic |
| `ai/01-llms-rag` | 5 (extra) | neutral | neutral topic |
| `ai/02-ai-day-to-day` | 1 | neutral | neutral topic |
| `ai/02-ai-day-to-day` | 2 | neutral | neutral topic |
| `ai/02-ai-day-to-day` | 3 | neutral | neutral topic |
| `ai/02-ai-day-to-day` | 4 (extra) | neutral | neutral topic |
| `algorithms/01-algo-start-here` | 1 | neutral | neutral topic |
| `algorithms/01-algo-start-here` | 2 | neutral | neutral topic |
| `algorithms/01-algo-start-here` | 3 | neutral | neutral topic |
| `algorithms/01-algo-start-here` | 4 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/02-algo-java` | 1 | language-bound (`java`) | maps each data structure to its Java collection class |
| `algorithms/02-algo-java` | 2 | language-bound (`java`) | Java `==` vs `equals`, String identity and the Integer cache |
| `algorithms/02-algo-java` | 3 | language-bound (`java`) | Java compiler gaps: unboxing null, int overflow, integer division |
| `algorithms/02-algo-java` | 4 (extra) | language-bound (`java`) | Java collection internals (LinkedList, ArrayList, TreeMap) |
| `algorithms/03-algo-binary-search` | 1 | neutral | neutral topic |
| `algorithms/03-algo-binary-search` | 2 | neutral | neutral topic |
| `algorithms/03-algo-binary-search` | 3 | language-bound (`java`) | the JDK `binarySearch` contract and its int overflow bug |
| `algorithms/03-algo-binary-search` | 4 (extra) | neutral | neutral topic |
| `algorithms/04-algo-memory` | 1 | neutral | neutral topic |
| `algorithms/04-algo-memory` | 2 | language-bound (`java`) | how `ArrayList` grows and copies |
| `algorithms/04-algo-memory` | 3 | neutral | neutral topic |
| `algorithms/04-algo-memory` | 4 (extra) | language-bound (`java`) | ArrayList vs LinkedList costs on the JVM |
| `algorithms/05-algo-recursion` | 1 | neutral | neutral topic |
| `algorithms/05-algo-recursion` | 2 | language-bound (`java`) | JVM thread stack size, `StackOverflowError`, no tail calls in Java |
| `algorithms/05-algo-recursion` | 3 | neutral | neutral topic |
| `algorithms/05-algo-recursion` | 4 (extra) | neutral | neutral topic |
| `algorithms/06-algo-sorting` | 1 | neutral | neutral topic |
| `algorithms/06-algo-sorting` | 2 | neutral | neutral topic |
| `algorithms/06-algo-sorting` | 3 | neutral | neutral topic |
| `algorithms/06-algo-sorting` | 4 | language-bound (`java`) | the sorts of the Java standard library and `Comparator` |
| `algorithms/06-algo-sorting` | 5 (extra) | neutral | neutral topic |
| `algorithms/07-algo-hash` | 1 | neutral | neutral topic |
| `algorithms/07-algo-hash` | 2 | language-bound (`java`) | `HashMap` capacity, load factor and resize rules |
| `algorithms/07-algo-hash` | 3 | language-bound (`java`) | the Java `hashCode`/`equals` contract |
| `algorithms/07-algo-hash` | 4 | neutral | neutral topic |
| `algorithms/07-algo-hash` | 5 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/08-algo-graphs` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/08-algo-graphs` | 2 | neutral | neutral topic |
| `algorithms/08-algo-graphs` | 3 | neutral | neutral topic |
| `algorithms/08-algo-graphs` | 4 (extra) | neutral | neutral topic |
| `algorithms/09-algo-greedy` | 1 | neutral | neutral topic |
| `algorithms/09-algo-greedy` | 2 | neutral | neutral topic |
| `algorithms/09-algo-greedy` | 3 | neutral | neutral topic |
| `algorithms/09-algo-greedy` | 4 (extra) | neutral | neutral topic |
| `algorithms/10-algo-dynamic-programming` | 1 | neutral | neutral topic |
| `algorithms/10-algo-dynamic-programming` | 2 | neutral | neutral topic |
| `algorithms/10-algo-dynamic-programming` | 3 | neutral | neutral topic |
| `algorithms/10-algo-dynamic-programming` | 4 | neutral | neutral topic |
| `algorithms/10-algo-dynamic-programming` | 5 (extra) | neutral | neutral topic |
| `algorithms/11-algo-knn` | 1 | neutral | neutral topic |
| `algorithms/11-algo-knn` | 2 | neutral | neutral topic |
| `algorithms/11-algo-knn` | 3 | neutral | neutral topic |
| `algorithms/11-algo-knn` | 4 | neutral | neutral topic |
| `algorithms/11-algo-knn` | 5 (extra) | neutral | neutral topic |
| `algorithms/12-algo-next-steps` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/12-algo-next-steps` | 2 | neutral | neutral topic |
| `algorithms/12-algo-next-steps` | 3 | neutral | neutral topic |
| `algorithms/12-algo-next-steps` | 4 | neutral | neutral topic |
| `algorithms/12-algo-next-steps` | 5 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/13-algo-storage` | 1 | neutral | neutral topic |
| `algorithms/13-algo-storage` | 2 | neutral | neutral topic |
| `algorithms/13-algo-storage` | 3 | neutral | neutral topic |
| `algorithms/13-algo-storage` | 4 | neutral | neutral topic |
| `algorithms/13-algo-storage` | 5 (extra) | neutral | neutral topic |
| `algorithms/14-algo-concurrent` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/14-algo-concurrent` | 2 | language-bound (`java`) | `synchronized` vs the `Atomic*` CAS loop in Java |
| `algorithms/14-algo-concurrent` | 3 | language-bound (`java`) | `AtomicLong` vs `LongAdder` |
| `algorithms/14-algo-concurrent` | 4 | language-bound (`java`) | `ConcurrentHashMap` internals and its API |
| `algorithms/14-algo-concurrent` | 5 (extra) | language-bound (`java`) | `computeIfAbsent`, Caffeine and other Java specifics |
| `algorithms/15-algo-probabilistic` | 1 | neutral | neutral topic |
| `algorithms/15-algo-probabilistic` | 2 | neutral | neutral topic |
| `algorithms/15-algo-probabilistic` | 3 | neutral | neutral topic |
| `algorithms/15-algo-probabilistic` | 4 | neutral | neutral topic |
| `algorithms/15-algo-probabilistic` | 5 (extra) | neutral | neutral topic |
| `algorithms/16-algo-rolling-hash` | 1 | language-bound (`java`) | Java's `String.hashCode` |
| `algorithms/16-algo-rolling-hash` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/16-algo-rolling-hash` | 3 | neutral | neutral topic |
| `algorithms/16-algo-rolling-hash` | 4 (extra) | neutral | neutral topic |
| `algorithms/17-algo-collections` | 1 | language-bound (`java`) | choosing among the Java collection classes |
| `algorithms/17-algo-collections` | 2 | language-bound (`java`) | `HashMap`, `LinkedHashMap`, `TreeMap` and `PriorityQueue` |
| `algorithms/17-algo-collections` | 3 | language-bound (`java`) | pitfalls of the Java collections API |
| `algorithms/17-algo-collections` | 4 | language-bound (`java`) | thread-safe Java collections in Spring singletons |
| `algorithms/17-algo-collections` | 5 (extra) | language-bound (`java`) | ArrayList vs LinkedList and primitive arrays on the JVM |
| `algorithms/18-coding-arrays-hash` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/18-coding-arrays-hash` | 2 | neutral | neutral topic |
| `algorithms/18-coding-arrays-hash` | 3 | neutral | neutral topic |
| `algorithms/18-coding-arrays-hash` | 4 | neutral | neutral topic |
| `algorithms/18-coding-arrays-hash` | 5 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/19-coding-stack-intervals` | 1 | neutral | neutral topic |
| `algorithms/19-coding-stack-intervals` | 2 | neutral | neutral topic |
| `algorithms/19-coding-stack-intervals` | 3 | neutral | neutral topic |
| `algorithms/19-coding-stack-intervals` | 4 | neutral | neutral topic |
| `algorithms/19-coding-stack-intervals` | 5 (extra) | neutral | neutral topic |
| `algorithms/20-coding-trees-graphs` | 1 | neutral | neutral topic |
| `algorithms/20-coding-trees-graphs` | 2 | neutral | neutral topic |
| `algorithms/20-coding-trees-graphs` | 3 | neutral | neutral topic |
| `algorithms/20-coding-trees-graphs` | 4 | neutral | neutral topic |
| `algorithms/20-coding-trees-graphs` | 5 (extra) | neutral | neutral topic |
| `algorithms/21-coding-heap-search-dp` | 1 | neutral | neutral topic |
| `algorithms/21-coding-heap-search-dp` | 2 | neutral | neutral topic |
| `algorithms/21-coding-heap-search-dp` | 3 | neutral | neutral topic |
| `algorithms/21-coding-heap-search-dp` | 4 | neutral | neutral topic |
| `algorithms/21-coding-heap-search-dp` | 5 (extra) | neutral | neutral topic |
| `algorithms/22-coding-backtracking` | 1 | neutral | neutral topic |
| `algorithms/22-coding-backtracking` | 2 | neutral | neutral topic |
| `algorithms/22-coding-backtracking` | 3 | neutral | neutral topic |
| `algorithms/22-coding-backtracking` | 4 (extra) | neutral | neutral topic |
| `algorithms/23-coding-bits` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/23-coding-bits` | 2 | neutral | neutral topic |
| `algorithms/23-coding-bits` | 3 | language-bound (`java`) | Java signed bytes, `HexFormat`, `EnumSet`, `floorMod` |
| `algorithms/23-coding-bits` | 4 (extra) | neutral | neutral topic |
| `algorithms/24-coding-practical-java` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `algorithms/24-coding-practical-java` | 2 | language-bound (`java`) | `volatile`, `synchronized`, `AtomicLong`, `CountDownLatch` |
| `algorithms/24-coding-practical-java` | 3 | language-bound (`java`) | `synchronized` and `nanoTime` in a Java token bucket |
| `algorithms/24-coding-practical-java` | 4 | language-bound (`java`) | a blocking queue with Java `Lock` and `Condition` |
| `algorithms/24-coding-practical-java` | 5 | language-bound (`java`) | executors and `CompletableFuture` timeouts |
| `algorithms/24-coding-practical-java` | 6 (extra) | language-bound (`java`) | Caffeine and `computeIfAbsent` in Java caches |
| `algorithms/25-coding-plan` | 1 | neutral | neutral topic |
| `algorithms/25-coding-plan` | 2 | neutral | neutral topic |
| `algorithms/25-coding-plan` | 3 | neutral | neutral topic |
| `algorithms/25-coding-plan` | 4 | neutral | neutral topic |
| `algorithms/25-coding-plan` | 5 (extra) | neutral | neutral topic |
| `architecture/01-monolith-microservices` | 1 | neutral | neutral topic |
| `architecture/01-monolith-microservices` | 2 | neutral | neutral topic |
| `architecture/01-monolith-microservices` | 3 | neutral | neutral topic |
| `architecture/01-monolith-microservices` | 4 (extra) | neutral | neutral topic |
| `architecture/02-integration-patterns` | 1 | neutral | neutral topic |
| `architecture/02-integration-patterns` | 2 | neutral | neutral topic |
| `architecture/02-integration-patterns` | 3 | neutral | neutral topic |
| `architecture/02-integration-patterns` | 4 (extra) | neutral | neutral topic |
| `architecture/03-design-patterns` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `architecture/03-design-patterns` | 2 | neutral | neutral topic |
| `architecture/03-design-patterns` | 3 | neutral | neutral topic |
| `architecture/03-design-patterns` | 4 | neutral | neutral topic |
| `architecture/03-design-patterns` | 5 (extra) | neutral | neutral topic |
| `architecture/04-technical-leadership` | 1 | neutral | neutral topic |
| `architecture/04-technical-leadership` | 2 | neutral | neutral topic |
| `architecture/04-technical-leadership` | 3 | neutral | neutral topic |
| `architecture/04-technical-leadership` | 4 (extra) | neutral | neutral topic |
| `architecture/05-rabbitmq-kafka` | 1 | neutral | neutral topic |
| `architecture/05-rabbitmq-kafka` | 2 | neutral | neutral topic |
| `architecture/05-rabbitmq-kafka` | 3 | neutral | neutral topic |
| `architecture/05-rabbitmq-kafka` | 4 | neutral | neutral topic |
| `architecture/05-rabbitmq-kafka` | 5 (extra) | neutral | neutral topic |
| `architecture/06-guaranteed-delivery` | 1 | neutral | neutral topic |
| `architecture/06-guaranteed-delivery` | 2 | neutral | neutral topic |
| `architecture/06-guaranteed-delivery` | 3 | neutral | neutral topic |
| `architecture/06-guaranteed-delivery` | 4 | neutral | neutral topic |
| `architecture/06-guaranteed-delivery` | 5 (extra) | neutral | neutral topic |
| `architecture/07-real-time` | 1 | neutral | neutral topic |
| `architecture/07-real-time` | 2 | language-bound (`java`) | SSE with Spring's `SseEmitter` |
| `architecture/07-real-time` | 3 | neutral | neutral topic |
| `architecture/07-real-time` | 4 | neutral | neutral topic |
| `architecture/07-real-time` | 5 (extra) | neutral | neutral topic |
| `architecture/08-consistency-consensus` | 1 | neutral | neutral topic |
| `architecture/08-consistency-consensus` | 2 | neutral | neutral topic |
| `architecture/08-consistency-consensus` | 3 | neutral | neutral topic |
| `architecture/08-consistency-consensus` | 4 | neutral | neutral topic |
| `architecture/08-consistency-consensus` | 5 (extra) | neutral | neutral topic |
| `architecture/09-distributed-transactions` | 1 | neutral | neutral topic |
| `architecture/09-distributed-transactions` | 2 | neutral | neutral topic |
| `architecture/09-distributed-transactions` | 3 | neutral | neutral topic |
| `architecture/09-distributed-transactions` | 4 | neutral | neutral topic |
| `architecture/09-distributed-transactions` | 5 | neutral | neutral topic |
| `architecture/09-distributed-transactions` | 6 (extra) | neutral | neutral topic |
| `architecture/10-ddd` | 1 | neutral | neutral topic |
| `architecture/10-ddd` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `architecture/10-ddd` | 3 | neutral | neutral topic |
| `architecture/10-ddd` | 4 | neutral | neutral topic |
| `architecture/10-ddd` | 5 (extra) | neutral | neutral topic |
| `architecture/11-event-driven-architecture` | 1 | neutral | neutral topic |
| `architecture/11-event-driven-architecture` | 2 | neutral | neutral topic |
| `architecture/11-event-driven-architecture` | 3 | neutral | neutral topic |
| `architecture/11-event-driven-architecture` | 4 | neutral | neutral topic |
| `architecture/11-event-driven-architecture` | 5 (extra) | neutral | neutral topic |
| `career/01-coding-interview` | 1 | neutral | neutral topic |
| `career/01-coding-interview` | 2 | neutral | neutral topic |
| `career/01-coding-interview` | 3 | neutral | neutral topic |
| `career/01-coding-interview` | 4 (extra) | neutral | neutral topic |
| `career/02-behavioral` | 1 | neutral | neutral topic |
| `career/02-behavioral` | 2 | neutral | neutral topic |
| `career/02-behavioral` | 3 | neutral | neutral topic |
| `career/02-behavioral` | 4 | neutral | neutral topic |
| `career/02-behavioral` | 5 (extra) | neutral | neutral topic |
| `career/03-deep-dive` | 1 | neutral | neutral topic |
| `career/03-deep-dive` | 2 | neutral | neutral topic |
| `career/03-deep-dive` | 3 | neutral | neutral topic |
| `career/03-deep-dive` | 4 | neutral | neutral topic |
| `career/03-deep-dive` | 5 (extra) | neutral | neutral topic |
| `career/04-technical-english` | 1 | neutral | neutral topic |
| `career/04-technical-english` | 2 | neutral | neutral topic |
| `career/04-technical-english` | 3 | neutral | neutral topic |
| `career/04-technical-english` | 4 | neutral | neutral topic |
| `career/04-technical-english` | 5 (extra) | neutral | neutral topic |
| `career/05-hiring-eu-us` | 1 | neutral | neutral topic |
| `career/05-hiring-eu-us` | 2 | neutral | neutral topic |
| `career/05-hiring-eu-us` | 3 | neutral | neutral topic |
| `career/05-hiring-eu-us` | 4 | neutral | neutral topic |
| `career/05-hiring-eu-us` | 5 (extra) | neutral | neutral topic |
| `career/06-project-service` | 1 | neutral | neutral topic |
| `career/06-project-service` | 2 | neutral | neutral topic |
| `career/06-project-service` | 3 | neutral | neutral topic |
| `career/06-project-service` | 4 | neutral | neutral topic |
| `career/06-project-service` | 5 (extra) | language-bound (`java`) | Spring Boot 4 changes |
| `career/07-project-events` | 1 | neutral | neutral topic |
| `career/07-project-events` | 2 | neutral | neutral topic |
| `career/07-project-events` | 3 | neutral | neutral topic |
| `career/07-project-events` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `career/07-project-events` | 5 (extra) | neutral | neutral topic |
| `career/08-project-platform` | 1 | language-bound (`java`) | JVM heap and GC settings inside a container |
| `career/08-project-platform` | 2 | neutral | neutral topic |
| `career/08-project-platform` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `career/08-project-platform` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `career/08-project-platform` | 5 (extra) | neutral | neutral topic |
| `career/09-project-interview` | 1 | neutral | neutral topic |
| `career/09-project-interview` | 2 | neutral | neutral topic |
| `career/09-project-interview` | 3 | neutral | neutral topic |
| `career/09-project-interview` | 4 | neutral | neutral topic |
| `career/09-project-interview` | 5 | neutral | neutral topic |
| `career/09-project-interview` | 6 (extra) | neutral | neutral topic |
| `data/01-relational-sql` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `data/01-relational-sql` | 2 | neutral | neutral topic |
| `data/01-relational-sql` | 3 | neutral | neutral topic |
| `data/01-relational-sql` | 4 | neutral | neutral topic |
| `data/01-relational-sql` | 5 (extra) | neutral | neutral topic |
| `data/02-transactions-acid` | 1 | neutral | neutral topic |
| `data/02-transactions-acid` | 2 | neutral | neutral topic |
| `data/02-transactions-acid` | 3 | neutral | neutral topic |
| `data/02-transactions-acid` | 4 | language-bound (`java`) | Spring's `@Transactional` proxy, rollback and propagation rules |
| `data/02-transactions-acid` | 5 (extra) | neutral | neutral topic |
| `data/03-indexes` | 1 | neutral | neutral topic |
| `data/03-indexes` | 2 | neutral | neutral topic |
| `data/03-indexes` | 3 | neutral | neutral topic |
| `data/03-indexes` | 4 | neutral | neutral topic |
| `data/03-indexes` | 5 (extra) | neutral | neutral topic |
| `data/04-orm-jpa-n1` | 1 | language-bound (`java`) | N+1 through Spring Data, JPA and Hibernate lazy loading |
| `data/04-orm-jpa-n1` | 2 | language-bound (`java`) | JPA fetch joins, `@EntityGraph` and batch fetching |
| `data/04-orm-jpa-n1` | 3 | language-bound (`java`) | the JPA persistence context and dirty checking |
| `data/04-orm-jpa-n1` | 4 | language-bound (`java`) | `LazyInitializationException` and open-in-view |
| `data/04-orm-jpa-n1` | 5 (extra) | language-bound (`java`) | JPA bulk updates and Hibernate read-only mode |
| `data/05-migrations` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `data/05-migrations` | 2 | neutral | neutral topic |
| `data/05-migrations` | 3 | neutral | neutral topic |
| `data/05-migrations` | 4 | neutral | neutral topic |
| `data/05-migrations` | 5 (extra) | neutral | neutral topic |
| `data/06-replication-sharding-cap` | 1 | neutral | neutral topic |
| `data/06-replication-sharding-cap` | 2 | language-bound (`java`) | Spring's routing data source and `readOnly` |
| `data/06-replication-sharding-cap` | 3 | neutral | neutral topic |
| `data/06-replication-sharding-cap` | 4 | neutral | neutral topic |
| `data/06-replication-sharding-cap` | 5 | neutral | neutral topic |
| `data/06-replication-sharding-cap` | 6 (extra) | neutral | neutral topic |
| `data/07-nosql-families` | 1 | neutral | neutral topic |
| `data/07-nosql-families` | 2 | neutral | neutral topic |
| `data/07-nosql-families` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `data/07-nosql-families` | 4 | neutral | neutral topic |
| `data/07-nosql-families` | 5 (extra) | neutral | neutral topic |
| `data/08-search-inverted-index` | 1 | neutral | neutral topic |
| `data/08-search-inverted-index` | 2 | neutral | neutral topic |
| `data/08-search-inverted-index` | 3 | neutral | neutral topic |
| `data/08-search-inverted-index` | 4 | neutral | neutral topic |
| `data/08-search-inverted-index` | 5 (extra) | neutral | neutral topic |
| `delivery/01-git-internals` | 1 | neutral | neutral topic |
| `delivery/01-git-internals` | 2 | neutral | neutral topic |
| `delivery/01-git-internals` | 3 | neutral | neutral topic |
| `delivery/01-git-internals` | 4 | neutral | neutral topic |
| `delivery/01-git-internals` | 5 (extra) | neutral | neutral topic |
| `delivery/02-testing` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/02-testing` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/02-testing` | 3 | language-bound (`java`) | Spring test slices (`@WebMvcTest`, `@DataJpaTest`) |
| `delivery/02-testing` | 4 | language-bound (`java`) | `@SpringBootTest` with `RANDOM_PORT` |
| `delivery/02-testing` | 5 (extra) | neutral | neutral topic |
| `delivery/03-advanced-testing` | 1 | neutral | neutral topic |
| `delivery/03-advanced-testing` | 2 | neutral | neutral topic |
| `delivery/03-advanced-testing` | 3 | neutral | neutral topic |
| `delivery/03-advanced-testing` | 4 | neutral | neutral topic |
| `delivery/03-advanced-testing` | 5 (extra) | neutral | neutral topic |
| `delivery/04-ci-cd` | 1 | neutral | neutral topic |
| `delivery/04-ci-cd` | 2 | neutral | neutral topic |
| `delivery/04-ci-cd` | 3 | neutral | neutral topic |
| `delivery/04-ci-cd` | 4 | neutral | neutral topic |
| `delivery/04-ci-cd` | 5 (extra) | neutral | neutral topic |
| `delivery/05-containers-12-factor` | 1 | neutral | neutral topic |
| `delivery/05-containers-12-factor` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/05-containers-12-factor` | 3 | language-bound (`java`) | JVM memory inside a cgroup limit |
| `delivery/05-containers-12-factor` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/05-containers-12-factor` | 5 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/06-aws-backend` | 1 | neutral | neutral topic |
| `delivery/06-aws-backend` | 2 | neutral | neutral topic |
| `delivery/06-aws-backend` | 3 | neutral | neutral topic |
| `delivery/06-aws-backend` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/06-aws-backend` | 5 (extra) | neutral | neutral topic |
| `delivery/07-aws-in-practice` | 1 | neutral | neutral topic |
| `delivery/07-aws-in-practice` | 2 | neutral | neutral topic |
| `delivery/07-aws-in-practice` | 3 | neutral | neutral topic |
| `delivery/07-aws-in-practice` | 4 | neutral | neutral topic |
| `delivery/07-aws-in-practice` | 5 (extra) | neutral | neutral topic |
| `delivery/08-advanced-kubernetes` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/08-advanced-kubernetes` | 2 | neutral | neutral topic |
| `delivery/08-advanced-kubernetes` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `delivery/08-advanced-kubernetes` | 4 | neutral | neutral topic |
| `delivery/08-advanced-kubernetes` | 5 (extra) | neutral | neutral topic |
| `delivery/09-terraform-iac` | 1 | neutral | neutral topic |
| `delivery/09-terraform-iac` | 2 | neutral | neutral topic |
| `delivery/09-terraform-iac` | 3 | neutral | neutral topic |
| `delivery/09-terraform-iac` | 4 (extra) | neutral | neutral topic |
| `fintech/01-fin-money` | 1 | language-bound (`java`) | `double` vs `BigDecimal` in Java (open question 5) |
| `fintech/01-fin-money` | 2 | language-bound (`java`) | `BigDecimal` scale and rounding modes (open question 5) |
| `fintech/01-fin-money` | 3 | neutral | neutral topic |
| `fintech/01-fin-money` | 4 | language-bound (`java`) | a Java `record` for money and `Currency` digits (open question 5) |
| `fintech/01-fin-money` | 5 (extra) | language-bound (`java`) | `setScale` and `MathContext` (open question 5) |
| `fintech/02-fin-ledger` | 1 | neutral | neutral topic |
| `fintech/02-fin-ledger` | 2 | neutral | neutral topic |
| `fintech/02-fin-ledger` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `fintech/02-fin-ledger` | 4 | neutral | neutral topic |
| `fintech/02-fin-ledger` | 5 (extra) | neutral | neutral topic |
| `fintech/03-fin-idempotency` | 1 | neutral | neutral topic |
| `fintech/03-fin-idempotency` | 2 | neutral | neutral topic |
| `fintech/03-fin-idempotency` | 3 | neutral | neutral topic |
| `fintech/03-fin-idempotency` | 4 (extra) | neutral | neutral topic |
| `fintech/04-fin-regulation` | 1 | neutral | neutral topic |
| `fintech/04-fin-regulation` | 2 | neutral | neutral topic |
| `fintech/04-fin-regulation` | 3 | neutral | neutral topic |
| `fintech/04-fin-regulation` | 4 | neutral | neutral topic |
| `fintech/04-fin-regulation` | 5 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/01-http-rest` | 1 | neutral | neutral topic |
| `http-security/01-http-rest` | 2 | neutral | neutral topic |
| `http-security/01-http-rest` | 3 | neutral | neutral topic |
| `http-security/01-http-rest` | 4 | neutral | neutral topic |
| `http-security/01-http-rest` | 5 (extra) | neutral | neutral topic |
| `http-security/02-api-design-openapi` | 1 | neutral | neutral topic |
| `http-security/02-api-design-openapi` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/02-api-design-openapi` | 3 | neutral | neutral topic |
| `http-security/02-api-design-openapi` | 4 | neutral | neutral topic |
| `http-security/02-api-design-openapi` | 5 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/03-soap-grpc-graphql` | 1 | neutral | neutral topic |
| `http-security/03-soap-grpc-graphql` | 2 | neutral | neutral topic |
| `http-security/03-soap-grpc-graphql` | 3 | neutral | neutral topic |
| `http-security/03-soap-grpc-graphql` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/03-soap-grpc-graphql` | 5 (extra) | neutral | neutral topic |
| `http-security/04-session-token-jwt` | 1 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/04-session-token-jwt` | 2 | neutral | neutral topic |
| `http-security/04-session-token-jwt` | 3 | neutral | neutral topic |
| `http-security/04-session-token-jwt` | 4 | neutral | neutral topic |
| `http-security/04-session-token-jwt` | 5 (extra) | neutral | neutral topic |
| `http-security/05-oauth-oidc` | 1 | neutral | neutral topic |
| `http-security/05-oauth-oidc` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/05-oauth-oidc` | 3 | neutral | neutral topic |
| `http-security/05-oauth-oidc` | 4 (extra) | neutral | neutral topic |
| `http-security/06-https-tls` | 1 | neutral | neutral topic |
| `http-security/06-https-tls` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/06-https-tls` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/06-https-tls` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/06-https-tls` | 5 (extra) | neutral | neutral topic |
| `http-security/07-password-hashing` | 1 | neutral | neutral topic |
| `http-security/07-password-hashing` | 2 | neutral | neutral topic |
| `http-security/07-password-hashing` | 3 | neutral | neutral topic |
| `http-security/07-password-hashing` | 4 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/08-owasp` | 1 | neutral | neutral topic |
| `http-security/08-owasp` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/08-owasp` | 3 | neutral | neutral topic |
| `http-security/08-owasp` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/08-owasp` | 5 (extra) | neutral | neutral topic |
| `http-security/09-cors-csp` | 1 | neutral | neutral topic |
| `http-security/09-cors-csp` | 2 | language-bound (`java`) | preflight handling in Spring's CORS processor |
| `http-security/09-cors-csp` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `http-security/09-cors-csp` | 4 | neutral | neutral topic |
| `http-security/09-cors-csp` | 5 (extra) | neutral | neutral topic |
| `http-security/10-gdpr` | 1 | neutral | neutral topic |
| `http-security/10-gdpr` | 2 | neutral | neutral topic |
| `http-security/10-gdpr` | 3 | neutral | neutral topic |
| `http-security/10-gdpr` | 4 | neutral | neutral topic |
| `http-security/10-gdpr` | 5 (extra) | neutral | neutral topic |
| `networking/01-how-the-internet-works` | 1 | neutral | neutral topic |
| `networking/01-how-the-internet-works` | 2 | neutral | neutral topic |
| `networking/01-how-the-internet-works` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `networking/01-how-the-internet-works` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `networking/01-how-the-internet-works` | 5 (extra) | neutral | neutral topic |
| `networking/02-dns-and-hosting` | 1 | neutral | neutral topic |
| `networking/02-dns-and-hosting` | 2 | language-bound (`java`) | JVM DNS cache TTLs |
| `networking/02-dns-and-hosting` | 3 | neutral | neutral topic |
| `networking/02-dns-and-hosting` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `networking/02-dns-and-hosting` | 5 (extra) | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `networking/03-proxy-and-load-balancing` | 1 | language-bound (`java`) | forwarded headers in Spring and Tomcat |
| `networking/03-proxy-and-load-balancing` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `networking/03-proxy-and-load-balancing` | 3 | neutral | neutral topic |
| `networking/03-proxy-and-load-balancing` | 4 | neutral | neutral topic |
| `networking/03-proxy-and-load-balancing` | 5 (extra) | neutral | neutral topic |
| `scale-observability/01-caching-strategies` | 1 | neutral | neutral topic |
| `scale-observability/01-caching-strategies` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `scale-observability/01-caching-strategies` | 3 | neutral | neutral topic |
| `scale-observability/01-caching-strategies` | 4 | language-bound (`java`) | Spring's `@Cacheable` proxy |
| `scale-observability/01-caching-strategies` | 5 | neutral | neutral topic |
| `scale-observability/01-caching-strategies` | 6 (extra) | neutral | neutral topic |
| `scale-observability/02-http-caching` | 1 | neutral | neutral topic |
| `scale-observability/02-http-caching` | 2 | neutral | neutral topic |
| `scale-observability/02-http-caching` | 3 | language-bound (`java`) | ETags in Spring |
| `scale-observability/02-http-caching` | 4 (extra) | neutral | neutral topic |
| `scale-observability/03-scaling` | 1 | neutral | neutral topic |
| `scale-observability/03-scaling` | 2 | neutral | neutral topic |
| `scale-observability/03-scaling` | 3 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `scale-observability/03-scaling` | 4 | neutral | neutral topic |
| `scale-observability/03-scaling` | 5 (extra) | neutral | neutral topic |
| `scale-observability/04-resilience` | 1 | neutral | neutral topic |
| `scale-observability/04-resilience` | 2 | neutral | neutral topic |
| `scale-observability/04-resilience` | 3 | neutral | neutral topic |
| `scale-observability/04-resilience` | 4 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `scale-observability/04-resilience` | 5 (extra) | neutral | neutral topic |
| `scale-observability/05-logs-metrics-traces` | 1 | neutral | neutral topic |
| `scale-observability/05-logs-metrics-traces` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `scale-observability/05-logs-metrics-traces` | 3 | neutral | neutral topic |
| `scale-observability/05-logs-metrics-traces` | 4 | language-bound (`java`) | tracing setup in Spring Boot |
| `scale-observability/05-logs-metrics-traces` | 5 (extra) | neutral | neutral topic |
| `scale-observability/06-reliability` | 1 | neutral | neutral topic |
| `scale-observability/06-reliability` | 2 | neutral | neutral topic |
| `scale-observability/06-reliability` | 3 | neutral | neutral topic |
| `scale-observability/06-reliability` | 4 (extra) | neutral | neutral topic |
| `system-design/01-sd-how-to-lead` | 1 | neutral | neutral topic |
| `system-design/01-sd-how-to-lead` | 2 | neutral | neutral topic |
| `system-design/01-sd-how-to-lead` | 3 | neutral | neutral topic |
| `system-design/01-sd-how-to-lead` | 4 | neutral | neutral topic |
| `system-design/01-sd-how-to-lead` | 5 (extra) | neutral | neutral topic |
| `system-design/02-sd-url-shortener` | 1 | neutral | neutral topic |
| `system-design/02-sd-url-shortener` | 2 | neutral | neutral topic |
| `system-design/02-sd-url-shortener` | 3 | neutral | neutral topic |
| `system-design/02-sd-url-shortener` | 4 (extra) | neutral | neutral topic |
| `system-design/03-sd-rate-limiter` | 1 | neutral | neutral topic |
| `system-design/03-sd-rate-limiter` | 2 | neutral | neutral topic |
| `system-design/03-sd-rate-limiter` | 3 | neutral | neutral topic |
| `system-design/03-sd-rate-limiter` | 4 (extra) | neutral | neutral topic |
| `system-design/04-sd-notifications` | 1 | neutral | neutral topic |
| `system-design/04-sd-notifications` | 2 | neutral | neutral topic |
| `system-design/04-sd-notifications` | 3 | neutral | neutral topic |
| `system-design/04-sd-notifications` | 4 (extra) | neutral | neutral topic |
| `system-design/05-sd-payments` | 1 | neutral | neutral topic |
| `system-design/05-sd-payments` | 2 | neutral | neutral topic |
| `system-design/05-sd-payments` | 3 | neutral | neutral topic |
| `system-design/05-sd-payments` | 4 | neutral | neutral topic |
| `system-design/05-sd-payments` | 5 | neutral | neutral topic |
| `system-design/05-sd-payments` | 6 (extra) | neutral | neutral topic |
| `system-design/06-sd-feed` | 1 | neutral | neutral topic |
| `system-design/06-sd-feed` | 2 | neutral | neutral topic |
| `system-design/06-sd-feed` | 3 | neutral | neutral topic |
| `system-design/06-sd-feed` | 4 | neutral | neutral topic |
| `system-design/06-sd-feed` | 5 (extra) | neutral | neutral topic |
| `system-design/07-sd-chat` | 1 | neutral | neutral topic |
| `system-design/07-sd-chat` | 2 | neutral | neutral topic; its Java or Spring notes become per-track notes |
| `system-design/07-sd-chat` | 3 | neutral | neutral topic |
| `system-design/07-sd-chat` | 4 | neutral | neutral topic |
| `system-design/07-sd-chat` | 5 (extra) | neutral | neutral topic |
| `system-design/08-sd-job-scheduler` | 1 | neutral | neutral topic |
| `system-design/08-sd-job-scheduler` | 2 | neutral | neutral topic |
| `system-design/08-sd-job-scheduler` | 3 | neutral | neutral topic |
| `system-design/08-sd-job-scheduler` | 4 | neutral | neutral topic |
| `system-design/08-sd-job-scheduler` | 5 (extra) | neutral | neutral topic |
