# Glossary (PT → EN)

The words that recur in Lambdaria's lessons and how each one is said in
English. Use it with the [translation guide](TRANSLATING.md): the same PT term
gets the same EN term in every master, so a player who learned a word in one
island meets the same word in the next.

- **Sources.** The recurring terms come from the 100 most frequent technical
  nouns in the PT lessons (`content/**/pt.md`, stopwords and code keywords
  left out) and from the 381 technique names, guided by their reviewed
  English ids in
  [`crates/content/data/atlas-ids.toml`](../crates/content/data/atlas-ids.toml).
  The island and track names come from
  [`crates/content/data/atlas-islands.toml`](../crates/content/data/atlas-islands.toml)
  and spec 7.1; the NPC names from the `npc` field of every lesson.
- **Order.** Each section is alphabetical by its PT column.
- **Checked by a script.** Every island and track name and every NPC
  honorific, epithet and qualifier used in `content/` must have a row here.
  QA runs `tools/content/glossary-coverage.sh` on every content PR; it fails
  and lists what is missing. A new NPC or island adds its row in the same PR.
- **Context wins.** Where a PT word has two meanings (`pedido`: request or
  order), the Notes column says which EN word goes where. Follow the meaning,
  not the word.
- **Changing a term** changes it everywhere it was already translated, in the
  same PR, so the content never mixes two EN words for one idea.

## Game terms

| PT | EN | Notes |
|---|---|---|
| armadilha | trap | a slot in the lesson; its code lives in `lambdaria-quiz` |
| ataque | attack | a boss attack |
| capítulo | chapter | |
| chefe | boss | |
| dica | hint | |
| duelo | duel | |
| fase 2 | phase 2 | |
| ilha | island | |
| incidente | incident | a slot in the lesson, like a trap |
| mais fundo | going deeper | the extra chapter's title: `Mais fundo: ...` becomes `Going deeper: ...` |
| mestre, mestra | master | the NPC who teaches a master's chapters |
| novato, novata | newcomer | how masters greet the player |
| núcleo comum | shared core | the track every player shares |
| pergunta | question | |
| ponto extra | extra point | the closing tail of a chapter text |
| resumo | summary | the bullet list under a chapter title |
| saída | output | the `output` block of an example |
| também cai | also comes up | a panel title |
| técnica | technique | a master's named lesson; see [Technique names](#technique-names) |
| trilha | track | a language track (`java`, `kotlin`, ...) |

## Islands and tracks

| PT | EN | Id |
|---|---|---|
| Algoritmos | Algorithms | `core/algorithms` |
| Arquitetura | Architecture | `core/architecture` |
| Carreira | Career | `core/career` |
| Dados | Data | `core/data` |
| Design de Sistemas | System Design | `core/system-design` |
| Entrega | Delivery | `core/delivery` |
| Escala e Observabilidade | Scale & Observability | `core/scale-observability` |
| Fintech | Fintech | `core/fintech` |
| HTTP e Segurança | HTTP & Security | `core/http-security` |
| IA | AI | `core/ai` |
| Java | Java | `java` (track) |
| JVM | JVM | `java/jvm` |
| Linux e o Terminal | Linux & the Terminal | `core/linux` |
| Núcleo comum | Shared core | `core` (track) |
| Backend: Node, Fastify e PostgreSQL | Backend: Node, Fastify & PostgreSQL | `js-ts/js-backend` |
| Coleções, Iteração e Genéricos | Collections, Iteration & Generics | `js-ts/js-collections` |
| Erros e Rejeições | Errors & Rejections | `js-ts/js-errors` |
| Event Loop, Promises e Workers | Event Loop, Promises & Workers | `js-ts/js-event-loop` |
| Fundamentos de JavaScript | JavaScript Fundamentals | `js-ts/js-fundamentals` |
| JavaScript · TypeScript | JavaScript · TypeScript | `js-ts` (track) |
| npm, Testes e Ferramentas | npm, Testing & Tooling | `js-ts/js-tooling` |
| TypeScript, Tipos e Memória | TypeScript, Types & Memory | `js-ts/js-typescript` |
| V8, Runtime e Desempenho | V8, Runtime & Performance | `js-ts/js-runtime` |
| Valores, Ponteiros e Interfaces | Values, Pointers & Interfaces | `go/go-types-and-memory` |
| Slices, Maps e Genéricos | Slices, Maps & Generics | `go/go-collections-and-generics` |
| Goroutines, Channels e Context | Goroutines, Channels & Context | `go/go-concurrency` |
| Backend: net/http, JSON e PostgreSQL | Backend: net/http, JSON & PostgreSQL | `go/go-backend` |
| Módulos, Testes e Ferramentas | Modules, Testing & Tooling | `go/go-testing-and-tooling` |
| Runtime, GC e Desempenho | Runtime, GC & Performance | `go/go-runtime` |
| Go | Go | `go` (track) |
| Backend: FastAPI, Pydantic e SQL | Backend: FastAPI, Pydantic & SQL | `python/python-backend` |
| Coleções, Iteradores e Genéricos | Collections, Iterators & Generics | `python/python-collections` |
| CPython, Desempenho e Dados | CPython, Performance & Data | `python/python-runtime` |
| Erros e Gerenciadores de Contexto | Errors & Context Managers | `python/python-errors` |
| Objetos, Memória e Tipos | Objects, Memory & Types | `python/python-objects-and-types` |
| Pacotes, Testes e Ferramentas | Packaging, Testing & Tooling | `python/python-tooling` |
| Python | Python | `python` (track) |
| Threads, asyncio e Processos | Threads, asyncio & Processes | `python/python-concurrency` |
| Backend: Ktor, Serialization e Exposed | Backend: Ktor, Serialization & Exposed | `kotlin/kotlin-backend` |
| Coleções, Lambdas e Genéricos | Collections, Lambdas & Generics | `kotlin/kotlin-collections` |
| Corrotinas e Flow | Coroutines & Flow | `kotlin/kotlin-coroutines` |
| Gradle, Testes e Ferramentas | Gradle, Testing & Tooling | `kotlin/kotlin-tooling` |
| JVM, Interop e Desempenho | JVM, Interop & Performance | `kotlin/kotlin-jvm-interop` |
| Kotlin | Kotlin | `kotlin` (track) |
| Null Safety e Tipos | Null Safety & Types | `kotlin/kotlin-null-safety` |
| Backend: Axum, Tokio e sqlx | Backend: Axum, Tokio & sqlx | `rust/backend` |
| Coleções, Genéricos e Traits | Collections, Generics & Traits | `rust/traits-collections` |
| Concorrência e Async | Concurrency & Async | `rust/concurrency` |
| Erros, Defer e Panic | Errors, Defer & Panic | `go/go-errors` |
| Erros | Errors | `rust/errors`, `kotlin/kotlin-errors` |
| Fundamentos | Fundamentals | `rust/fundamentals`, `kotlin/kotlin-fundamentals`, `go/go-fundamentals`, `python/python-fundamentals`, `csharp/csharp-fundamentals`, `php/php-fundamentals` |
| Posse e Empréstimo | Ownership & Borrowing | `rust/ownership` |
| Redes | Networking | `core/networking` |
| Runtime e Desempenho | Runtime & Performance | `rust/performance` |
| Rust | Rust | `rust` (track) |
| Testes e Ferramentas | Testing & Tooling | `rust/tooling` |
| Spring | Spring | `java/spring` |
| Tipos de Valor, Referências e Nulidade | Value Types, References & Nullability | `csharp/csharp-types-and-memory` |
| Coleções, Genéricos e LINQ | Collections, Generics & LINQ | `csharp/csharp-collections-and-linq` |
| Exceções, Descarte e Resultados | Exceptions, Disposal & Results | `csharp/csharp-errors` |
| Tasks, async/await e Channels | Tasks, async/await & Channels | `csharp/csharp-async` |
| Backend: ASP.NET Core, EF Core e PostgreSQL | Backend: ASP.NET Core, EF Core & PostgreSQL | `csharp/csharp-aspnet-core` |
| SDK, NuGet, Testes e Analisadores | SDK, NuGet, Testing & Analyzers | `csharp/csharp-testing-and-tooling` |
| CLR, GC e Desempenho | CLR, GC & Performance | `csharp/csharp-runtime` |
| C# | C# | `csharp` (track) |
| Tipos, Objetos e Memória | Types, Objects & Memory | `php/php-types-and-objects` |
| Arrays, Iteradores e Genéricos | Arrays, Iterators & Generics | `php/php-arrays-and-generics` |
| Exceções, Warnings e Erros | Exceptions, Warnings & Errors | `php/php-errors` |
| Ciclo da Requisição, Processos e Fibers | Request Lifecycle, Processes & Fibers | `php/php-requests-and-concurrency` |
| Backend: PSR, PDO, Segurança e Laravel | Backend: PSR, PDO, Security & Laravel | `php/php-backend` |
| Composer, Testes e Análise Estática | Composer, Testing & Static Analysis | `php/php-testing-and-tooling` |
| Engine, OPcache e Produção | Engine, OPcache & Production | `php/php-runtime` |
| PHP | PHP | `php` (track) |
| Fundamentos de C | C Fundamentals | `c-cpp/c-fundamentals` |
| Ponteiros, Memória e Comportamento Indefinido | Pointers, Memory & Undefined Behavior | `c-cpp/c-pointers-and-memory` |
| Erros, Limpeza e RAII | Errors, Cleanup & RAII | `c-cpp/cpp-resources-and-errors` |
| Valores, Moves e Smart Pointers | Values, Moves & Smart Pointers | `c-cpp/cpp-values-and-ownership` |
| Contêineres, Algoritmos e Templates | Containers, Algorithms & Templates | `c-cpp/cpp-stl-and-generics` |
| Threads, Locks e Atômicos | Threads, Locks & Atomics | `c-cpp/cpp-concurrency` |
| Backend: Sockets, HTTP, JSON e PostgreSQL | Backend: Sockets, HTTP, JSON & PostgreSQL | `c-cpp/cpp-backend` |
| Build, Ferramentas e Desempenho | Build, Tooling & Performance | `c-cpp/cpp-build-and-performance` |
| C · C++ | C · C++ | `c-cpp` (track) |
| Fundamentos: Tudo É Objeto | Fundamentals: Everything Is an Object | `ruby/ruby-fundamentals` |
| Classes, Mixins e Metaprogramação | Classes, Mixins & Metaprogramming | `ruby/ruby-object-model` |
| Blocos, Coleções e Enumerable | Blocks, Collections & Enumerable | `ruby/ruby-blocks-and-collections` |
| Exceções, Ensure e Retentativas | Exceptions, Ensure & Retries | `ruby/ruby-errors` |
| Threads, GVL, Fibers e Ractors | Threads, the GVL, Fibers & Ractors | `ruby/ruby-concurrency` |
| Backend: Rack, Rails e Active Record | Backend: Rack, Rails & Active Record | `ruby/ruby-backend` |
| Gems, Testes e RuboCop | Gems, Testing & RuboCop | `ruby/ruby-testing-and-tooling` |
| Runtime, GC, YJIT e Puma | Runtime, GC, YJIT & Puma | `ruby/ruby-runtime` |
| Ruby | Ruby | `ruby` (track) |

The EN names are those of spec 7.1 and 7.2. An island's `en.toml` uses
exactly the EN name in this table.

## NPC names

An NPC name is an honorific or trade, a personal name, and sometimes an
epithet: `Seu Bento Estiva`, `Engenheira Odília Antena`,
`Dona Receita, a Cozinheira`.

- **Personal names are kept as they are,** accents included: `Bento Estiva`,
  `Odília Antena`, `Akemi`. This includes the one-word nicknames that work as
  surnames (`Estiva`, `Balança`, `Válvula`): they are part of the name, so
  `Seu Joaquim Balança` becomes `Mr. Joaquim Balança`.
- **Honorifics and trades are translated** with the table below. In EN they
  are capitalized like a title: `Engineer Odília Antena`.
- **Epithets and qualifiers are translated:** the part after a comma
  (`, a Cozinheira`) and a closing `do`/`da`/`dos`/`das` phrase
  (`do Bonsai`).
- The PT name stays in the master's `pt.md`; the EN name goes in its `en.md`
  `npc` field. Career's NPCs already have English names in both languages.

### Honorifics and trades

| PT | EN | Notes |
|---|---|---|
| Agrimensora | Surveyor | |
| Almoxarife | Storekeeper | |
| Alquimista | Alchemist | |
| Apicultora | Beekeeper | |
| Arauto | Herald | |
| Árbitra | Referee | |
| Arqueira | Archer | |
| Arquiteta | Architect | |
| Arquivista | Archivist | |
| Astrônomo | Astronomer | |
| Calculista | Structural Engineer | the engineer who sizes beams and loads |
| Calibrador | Calibrator | |
| Capataz | Foreman | as `Mestre de Obras`: a work-site boss |
| Capitã | Captain | |
| Carpinteiro | Carpenter | |
| Carroceiro | Carter | |
| Cartógrafa | Cartographer |  |
| Cartógrafo | Cartographer | |
| Celeireiro | Granary Keeper | |
| Cesteira | Basket Weaver | |
| Chanceler | Chancellor | |
| Conselheira | Counselor | |
| Construtor de Pontes | Bridge Builder | |
| Copista | Copyist | |
| Coveiro | Gravedigger | |
| Cronometrista | Timekeeper | |
| Despachante | Dispatcher | |
| Despenseiro | Pantry Keeper | |
| Doceira | Confectioner | |
| Dona | Ms. | a respectful "Mrs." before a first name; used by 14 NPCs |
| Dra. | Dr. | |
| Embaixador | Ambassador | |
| Encanador | Plumber | |
| Engenheira | Engineer | |
| Enxertador | Grafter | |
| Escriba | Scribe | |
| Escrivão | Clerk | |
| Escrutinadora | Scrutineer | the one who counts the votes |
| Estafeta | Courier | |
| Fichária | Card Indexer | keeper of the index cards |
| Fiscal | Inspector | |
| Floricultora | Florist | |
| Frei | Friar | |
| Guardiã | Guardian | |
| Horteloa | Vegetable Gardener | not `Gardener`, which is `Jardineira` |
| Inspetor | Inspector | |
| Intérprete | Interpreter | |
| Jardineira | Gardener | |
| Lanterneiro | Lamplighter | |
| Leiturista | Meter Reader | |
| Lenhador | Woodcutter | |
| Mago | Mage | |
| Marceneira | Joiner | |
| Mestra | Master | as `Mestre`: the game's word for a teacher NPC |
| Mestra | Mistress | used where the EN name of a woman master reads better, as `Mistress Isolde Quillfeather` |
| Mestra de Armas | Master-at-Arms | |
| Mestre | Master | |
| Mestre de Obras | Foreman | |
| Mestre-de-Cais | Harbormaster | |
| Moleiro | Miller | |
| Notária | Notary | |
| Oleiro | Potter | |
| Ourives | Goldsmith | |
| Pescadora | Fisher | |
| Piloto | Pilot | a harbor pilot |
| Plantonista | Duty Officer | the one on call |
| Pregoeiro | Crier | a town crier |
| Relojoeira | Watchmaker | |
| Selador | Sealer | |
| Sensei | Sensei | already the term in both languages |
| Sentinela | Sentinel | |
| Seu | Mr. | an informal, respectful "Mister"; used by 17 NPCs |
| Sinaleiro | Signalman | |
| Síndico | Building Manager | |
| Sorveteira | Ice-Cream Maker | |
| Tecelã | Weaver | |
| Técnico | Technician | |
| Tesoureiro | Treasurer | |
| Urbanista | Urban Planner | |
| Vidente | Seer | |
| Vindimadora | Grape Picker | |
| Viveirista | Nursery Keeper | a plant nursery |
| Zelador | Caretaker | |

### Named NPCs of the Delivery island

Honorific plus a personal name or nickname-surname. Shown in full for
consistency across the nine masters; the honorifics are in the table above.

| PT | EN | Notes |
|---|---|---|
| Capitã Eclusa | Captain Eclusa | `Eclusa` is a canal lock; kept as her surname |
| Dona Grua | Ms. Grua | `Grua` is a crane; kept as her surname |
| Dona Prumo | Ms. Prumo | `Prumo` is a plumb line; kept as her surname |
| Dona Aurora Tinteiro | Ms. Aurora Tinteiro | `Tinteiro` is an inkwell; kept as her surname |
| Dona Quilha | Ms. Quilha | `Quilha` is a ship's keel; kept as her surname |
| Mestra Amarra | Master Amarra | `Mestra` → `Master`, as `Mestre` |
| Seu Abílio Conferente | Mr. Abílio Conferente | `Conferente` is a tally clerk; kept as part of the name |
| Seu Brasa | Mr. Brasa | `Brasa` is an ember; kept as his surname |
| Seu Correia | Mr. Correia | `Correia` is a belt; kept as his surname |
| Seu Nanquim | Mr. Nanquim | `Nanquim` is India ink; kept as his surname |

### Named NPCs of the Data island

Honorific plus a personal name or nickname-surname, shown in full as for
Delivery.

| PT | EN | Notes |
|---|---|---|
| Agrimensora Nívea Trilha | Surveyor Nívea Trilha | `Trilha` is a trail; kept as her surname |
| Dona Iolanda Réplica | Ms. Iolanda Réplica | `Réplica` is a replica; kept as her surname |
| Escrivão Tibúrcio | Clerk Tibúrcio | |
| Estafeta Lépido | Courier Lépido | |
| Fichária Rosalva | Card Indexer Rosalva | |
| Frei Anselmo Lacre | Friar Anselmo Lacre | `Lacre` is a seal; kept as his surname |
| Guardiã Clotilde das Lombadas | Guardian Clotilde of the Book Spines | the epithet is in the table below |
| Hospedeira Zulmira Chaves | Innkeeper Zulmira Chaves | `Chaves` is keys; kept as her surname |
| Mestre Bartolomeu Remissivo | Master Bartolomeu Remissivo | `Remissivo` comes from `índice remissivo`; kept as his surname |
| Copista Baltazar Rascunho | Copyist Baltazar Rascunho | `Rascunho` is a draft; kept as his surname |
| Recenseador Honório Colunata | Census Taker Honório Colunata | `Colunata` is a colonnade, rows of columns; kept as his surname |

### Named NPCs of the HTTP & Security island

Honorific plus a personal name, shown in full as for Delivery and Data. The
honorifics are in the table above.

| PT | EN | Notes |
|---|---|---|
| Arauto Clemente | Herald Clemente | |
| Chanceler Aurélia | Chancellor Aurélia | |
| Copista Hermengarda | Copyist Hermengarda | |
| Embaixador Fulgêncio | Ambassador Fulgêncio | |
| Mestra de Armas Rosália | Master-at-Arms Rosália | |
| Mestre Ferrabrás | Master Ferrabrás | |
| Notária Leocádia | Notary Leocádia | |
| Selador Teobaldo | Sealer Teobaldo | |
| Sentinela Bráulio | Sentinel Bráulio | |
| Tesoureiro Otávio | Treasurer Otávio | |

### Named NPCs of the Scale & Observability island

Honorific plus a personal name or nickname-surname, shown in full as for
Delivery. The honorifics are in the table above; `Odete Disjuntor` is in the
list below.

| PT | EN | Notes |
|---|---|---|
| Despachante Conceição Carga | Dispatcher Conceição Carga | `Carga` is load; kept as her surname |
| Dona Iracema Comando | Ms. Iracema Comando | `Comando` is command; kept as her surname |
| Leiturista Severino Ponteiro | Meter Reader Severino Ponteiro | `Ponteiro` is a pointer or needle; kept as his surname |
| Plantonista Jandira Pico | Duty Officer Jandira Pico | `Pico` is a peak; kept as her surname |
| Seu Ezequiel Fiação | Mr. Ezequiel Fiação | `Fiação` is wiring; kept as his surname |

### Named NPCs of the System Design island

Honorific plus a personal name or nickname-surname, shown in full as for
Delivery. The honorifics are in the table above; `Engenheira Odília Antena`
needs no row of its own (`Engineer Odília Antena`).

| PT | EN | Notes |
|---|---|---|
| Arquiteta Laudelina Prancheta | Architect Laudelina Prancheta | `Prancheta` is a clipboard; kept as her surname |
| Calculista Graciete Viga | Structural Engineer Graciete Viga | `Viga` is a beam; kept as her surname |
| Fiscal Marlene Catraca | Inspector Marlene Catraca | `Catraca` is a turnstile; kept as her surname |
| Mestre de Obras Cândido Cronograma | Foreman Cândido Cronograma | `Cronograma` is a schedule; kept as his surname |
| Síndico Wanderley Portaria | Building Manager Wanderley Portaria | `Portaria` is a front desk; kept as his surname |
| Urbanista Abigail Praça | Urban Planner Abigail Praça | `Praça` is a square; kept as her surname |
| Zelador Adamastor Interfone | Caretaker Adamastor Interfone | `Interfone` is an intercom; kept as his surname |

### Named NPCs of the Architecture island

Honorific plus a personal name or nickname-surname, shown in full as for
Delivery. The honorifics are in the table above.

| PT | EN | Notes |
|---|---|---|
| Almoxarife Sebastião Tomada | Storekeeper Sebastião Tomada | `Tomada` is a power socket; kept as his surname |
| Arquiteta Dionísia Planta | Architect Dionísia Planta | `Planta` is a blueprint; kept as her surname |
| Calculista Teodora Vão | Structural Engineer Teodora Vão | `Vão` is a span; kept as her surname |
| Conselheira Raimunda | Counselor Raimunda | |
| Construtor de Pontes Eleutério | Bridge Builder Eleutério | |
| Dona Hildegarda Canhoto | Ms. Hildegarda Canhoto | `Canhoto` is a receipt stub; kept as her surname |
| Escrutinadora Zuleica | Scrutineer Zuleica | |
| Intérprete Ondina | Interpreter Ondina | |
| Mestre-de-Cais Anacleto | Harbormaster Anacleto | |
| Ourives Galdino | Goldsmith Galdino | |
| Pescadora Benvinda | Fisher Benvinda | |
| Piloto Lauro Cabotagem | Pilot Lauro Cabotagem | `Cabotagem` is coastal shipping; kept as his surname |
| Pregoeiro Aristeu | Crier Aristeu | |
| Sinaleiro Eustáquio | Signalman Eustáquio | |
| Cartógrafa Cecília Divisa | Cartographer Cecília Divisa | `Divisa` is a border line; kept as her surname |
| Padeiro Olegário Fatia | Baker Olegário Fatia | `Fatia` is a slice; kept as his surname |
| Marceneira Olímpia Formão | Joiner Olímpia Formão | `Formão` is a chisel; kept as her surname |

### Named NPCs of the Rust track

Honorific plus a personal name or nickname-surname, shown in full as for
Delivery. The honorifics are in the table above.

| PT | EN | Notes |
|---|---|---|
| Mestra Cora Ferrugem | Master Cora Ferrugem | `Ferrugem` is rust; kept as her surname |
| Mestre Tadeu Bitola | Master Tadeu Bitola | `Bitola` is a gauge, the size of a thing; kept as his surname |
| Mestre Orestes Molde | Master Orestes Molde | `Molde` is a mold, the shape a thing takes; kept as his surname |
| Mestre Tobias Rota | Master Tobias Rota | `Rota` is a route; kept as his surname |
| Mestre Aurélio Malote | Master Aurélio Malote | `Malote` is a courier's mail pouch; kept as his surname |
| Mestra Helena Comporta | Master Helena Comporta | `Comporta` is a lock gate on a canal; kept as her surname |
| Mestre Ulisses Soquete | Master Ulisses Soquete | `Soquete` is a socket; kept as his surname |
| Mestra Gertrudes Prova | Master Gertrudes Prova | `Prova` is a test or trial; kept as her surname |
| Mestra Rosália Tranca | Master Rosália Tranca | `Tranca` is a bar that locks a door (the lockfile); kept as her surname |
| Mestra Vitória Régua | Master Vitória Régua | `Régua` is a ruler; kept as her surname |
| Mestra Leontina Cobaia | Master Leontina Cobaia | `Cobaia` is a guinea pig, a test subject; kept as her surname in both languages |
| Mestre Ambrósio Arrimo | Master Ambrósio Arrimo | `Arrimo` is the stowing of cargo in a hold; kept as his surname |
| Mestra Querubina Lupa | Master Querubina Lupa | `Lupa` is a magnifying glass; kept as her surname |
| Mestre Zacarias Alçapão | Master Zacarias Alçapão | `Alçapão` is a trapdoor; kept as his surname |
| Mestre Anselmo Enxuto | Master Anselmo Enxuto | `Enxuto` is lean, trimmed; kept as his surname |
| Mestra Jacira Pombal | Master Jacira Dovecote | `Pombal` is a dovecote, the home of carrier pigeons |
| Mestre Evaristo Sineta | Master Evaristo Chime | `Sineta` is a small bell |
| Mestra Quitéria Cadeado | Master Quiteria Padlock | `Cadeado` is a padlock |
| Mestre Honório Esteira | Master Honorio Belt | `Esteira` is a conveyor belt |
| Mestre Amadeu Torno | Master Amadeu Lathe | `Torno` is a lathe |
| Mestra Graça Vassoura | Master Graça Broom | `Vassoura` is a broom |
| Mestre Ramiro Biela | Master Ramiro Biela | `Biela` is a connecting rod, an engine part; kept as his surname |
| Mestra Clotilde Ralo | Master Clotilde Ralo | `Ralo` is a drain; kept as her surname |
| Mestra Quitéria Manivela | Master Quitéria Manivela | `Manivela` is a crank; kept as her surname |
| Mestre Teodoro Prumo | Master Teodoro Prumo | `Prumo` is a plumb line; kept as his surname |

### Epithets and qualifiers

| PT | EN | Used in |
|---|---|---|
| a Cozinheira | the Cook | Dona Receita, a Cozinheira |
| a Maga do Meio | the Mage of the Middle | Bissecta, a Maga do Meio |
| das Lombadas | of the Book Spines | Guardiã Clotilde das Lombadas |
| das Sacas | of the Sacks | Dona Firmina das Sacas |
| do Almoxarifado | of the Storeroom | Seu Tomé do Almoxarifado |
| do Bonsai | of the Bonsai | Kenji do Bonsai |
| do Novelo | of the Yarn | Midori do Novelo |
| do Placar | of the Scoreboard | Sensei Akemi do Placar |
| Guardião dos Tatames | Guardian of the Tatami | Haruki, Guardião dos Tatames |
| o Bibliotecário dos Tipos | the Librarian of Types | Tomás, o Bibliotecário dos Tipos |

### NPCs without an honorific

These names start with the personal name, so only their epithet or
qualifier (above) is translated.

| PT | EN | Notes |
|---|---|---|
| Amara Nwosu | Amara Nwosu | Career: English in the Atlas |
| Bissecta | Bissecta | |
| Camille Moreau | Camille Moreau | Career |
| Fiona MacLeod | Fiona MacLeod | Career |
| Haruki | Haruki | |
| Henrik Dahl | Henrik Dahl | Career |
| Inês | Inês | |
| Ingrid Halvorsen | Ingrid Halvorsen | Career |
| Kai | Kai | |
| Kenji do Bonsai | Kenji of the Bonsai | |
| Maggie Okafor | Maggie Okafor | Career |
| Marcus Adeyemi | Marcus Adeyemi | Career |
| Margot Lefèvre | Margot Lefèvre | Career |
| Midori do Novelo | Midori of the Yarn | |
| Nádia Barqueira | Nádia Barqueira | `Barqueira` is her nickname-surname |
| Odete Disjuntor | Odete Disjuntor | `Disjuntor` is her nickname-surname |
| Priya Raman | Priya Raman | Career |
| Rosa Iturbe | Rosa Iturbe | Career |
| Ruth Abernathy | Ruth Abernathy | Career |
| Tobias Lindqvist | Tobias Lindqvist | Career |
| Tomás | Tomás | |

## Recurring technical terms

The PT word as the lessons use it, its EN term, and when to pick which EN word
if the PT word has more than one meaning.

| PT | EN | Notes |
|---|---|---|
| acerto | hit | a cache hit; `taxa de acerto` is `hit rate`; `miss` stays `miss` |
| acesso | access | |
| active record | active record | kept in English in PT |
| adquirente | acquirer | card payments: the acquiring bank or processor |
| afirmação | assertion | Rust: `assert!`, `assert_eq!`, `assert_ne!`; the macro itself is `assert` in both languages |
| agregado | aggregate | DDD |
| ajudante (de teste) | test helper | a function that sets up what tests share |
| alinhamento | alignment | the multiple an address must have (`align_of`) |
| alocador global | global allocator | `#[global_allocator]` |
| alucinação | hallucination | an LLM making things up |
| alvo | target | |
| amarrar | bind | a `$1` placeholder gets a bound value; the PT noun `valor amarrado` is `bound value` |
| amortizado | amortized | cost averaged over many operations, as in `ArrayList.add` |
| amostragem (de um profiler) | sampling | a profiler that samples the call stack |
| amostragem na cauda, amostragem na cabeça | tail sampling, head sampling | traces |
| antifraude | anti-fraud | `antifraud` as a log tag or service name |
| aparelho | device | a user's phone or laptop |
| apelido | alias | a SQL `AS` name, not `nickname` |
| aplicação | application | `app` where the PT says `app` |
| aprendiz | apprentice | how some masters address the player, like `novato` (`newcomer`) |
| aprendiz preguiçoso | lazy learner | machine learning: a model that only works at query time, such as k-nearest neighbors |
| aquecimento | warm-up | the JIT warm-up before traffic |
| execução durável | durable execution | engines such as Temporal keep a history and replay the code |
| latência de cauda | tail latency | the slowest percentiles; not `tail call` |
| omissão coordenada | coordinated omission | a load test that stops sending while it waits |
| requisição de reserva | hedged request | a second copy of a slow read sent to another replica |
| árvore de decisão | decision tree |  |
| aviso | warning | |
| badalada | stroke | one strike of the clock |
| banco por teste | database per test | `#[sqlx::test]` or a never-committed transaction |
| biblioteca compartilhada | shared library |  |
| cache replicado | replicated cache |  |
| circunflexo | caret | `^1.4.2`, the default requirement |
| cliente-fornecedor | customer-supplier | context-map pattern |
| coluna replicada | replicated column |  |
| comentário de documentação / de doc | doc comment | `///` and `//!` |
| conformista | conformist | context-map pattern |
| consolidação de serviços | service consolidation |  |
| contrato dirigido pelo consumidor | consumer-driven contract |  |
| dar a volta (inteiro) | wrap around | integer overflow without a check |
| delegação | delegate | joint-ownership technique |
| desintegrador | disintegrator | a reason to split a service |
| desligamento gracioso | graceful shutdown | stop accepting, drain, then exit |
| divisão de tabela | table split |  |
| domínio de dados | data domain |  |
| biblioteca padrão | standard library |  |
| bloco `unsafe` | `unsafe` block | `unsafe` stays in English |
| camada fina | thin layer | the seam between shared rules and browser calls |
| casca (genérica) | shell | the thin generic wrapper around a plain function |
| circunflexo | caret | `^1.4.2`, the default requirement |
| cola (do wasm-bindgen) | glue | generated code on both sides of the Rust/JS border |
| comentário de documentação / de doc | doc comment | `///` and `//!` |
| comportamento indefinido | undefined behavior | abbreviated `UB` in both languages |
| corrida de dados | data race |  |
| dar a volta (inteiro) | wrap around | integer overflow without a check |
| desalinhado | misaligned |  |
| desligamento gracioso | graceful shutdown | stop accepting, drain, then exit |
| desreferenciar | dereference |  |
| drenar | drain | wait for open connections to finish without accepting new ones |
| etiqueta (de um enum) | tag | Rust: the discriminant of an enum; elsewhere `etiqueta` stays `label` |
| exemplo de doc | doc example | the code block in a doc comment |
| expectativa de lint | lint expectation | `unfulfilled_lint_expectations` stays as is |
| falhar cedo | fail fast | |
| falso (dublê de teste) | fake | a test double the test controls; glossary already has "dublê = double" |
| granularidade (de serviço) | service granularity |  |
| host | host | the machine you build on, as opposed to the target |
| ignorado | ignored | Rust: a test marked `#[ignore]`, counted but not run (`ignored` in the report) |
| informação de debug | debug info |  |
| injeção de SQL | SQL injection | |
| integrador | integrator | a reason to keep services together |
| inline (fazer inline) | inline (to inline) | stays in English as a verb and a noun |
| invólucro | wrapper | the safe function around a C call; the Rust type-level `transparent` wrapper also uses it |
| layout (do código) | layout | |
| leitor tolerante | tolerant reader |  |
| linguagem publicada | published language |  |
| lock / arquivo de lock | lockfile | `Cargo.lock` |
| malha de serviços | service mesh |  |
| manifesto | manifest | `Cargo.toml` |
| mapa de contextos | context map | DDD |
| membro (do workspace) | member | a crate listed in the workspace |
| metade de leitura, metade de escrita | read half, write half | the two parts of a socket after the split |
| modelo de domínio | domain model |  |
| modelo orientado a eventos | event-sourced model | `event sourcing` kept in English in parentheses |
| nível de lint | lint level | `allow`, `warn`, `deny`, `forbid`, `expect` stay in English |
| orçamento de defasagem | staleness budget | how old a copy may get |
| mediana | median |  |
| membro (do workspace) | member | a crate listed in the workspace |
| metade de leitura, metade de escrita | read half, write half | the two parts of a socket after the split |
| monomorfização | monomorphization | Rust: one compiled copy of a generic per concrete type |
| nicho | niche | Rust: a bit pattern a type never holds, reused for `None` |
| nível de lint | lint level | `allow`, `warn`, `deny`, `forbid`, `expect` stay in English |
| orçamento (de tamanho) | budget | `size budget`; `orçamento` alone is `budget` |
| perfil de tamanho | size profile | a Cargo profile tuned for small output |
| pilha dobrada | folded stack | one line per distinct stack, frames joined by `;`, then a count |
| ponteiro cru | raw pointer | `*const T`, `*mut T` |
| ponteiro gordo | fat pointer | Rust: a pointer plus extra data (a `dyn` reference has the address and the vtable) |
| ponteiro pendente | dangling pointer | `pendente` in adjective use |
| ponto quente | hot spot | the code where most time goes |
| Porão do Alçapão | Trapdoor Cellar | NPC hall of master 03 |
| portão (do pipeline) | gate | one step that must pass in CI |
| prazo de graça | grace deadline | the time allowed to drain before the rest is aborted; not `prazo` as a plain `deadline` |
| falácias da computação distribuída | fallacies of distributed computing | the eight false beliefs about networks |
| árbitro | arbiter | the member of a replica set that only votes |
| aresta | edge | graphs |
| Arquipélago | Architecture island | the Architecture region in prose (`the Architecture island`), as in the Fintech and Spring masters |
| Arquivo (a place) | Archive | the Notary's records room in the GDPR master; `arquivo` as a file stays `file` |
| ata (lacrada) | record (sealed record) | a migration file in Friar Anselmo Lacre's lines |
| Biblioteca | Library | the Data region, referenced from other masters; a software library stays `library` |
| cabeça (de chefe) | head | the Delivery boss's two heads: `Cabeça HEAD` → `HEAD head` |
| cache negativo | negative cache | remembering for a short time that an id does not exist |
| caderno | notebook | Terraform state metaphor: "list, notebook and bill" |
| caderno de fiado | tab notebook | the shopkeeper's notebook of credit sales, a cache metaphor |
| camada anticorrupção | anti-corruption layer | DDD |
| caminho crítico | critical path |  |
| capacidade de negócio | business capability | strangler fig; plain `capacidade` is `capacity` |
| cartório | registry office | flavor: `Cartório:` in an `ideia.md` |
| chamado | ticket | a support ticket |
| chave candidata | candidate key | |
| chave quente | hot key | a key that takes a disproportionate share of the load; `sal na chave` is `salt the key` |
| Cidadela | Citadel | the HTTP & Security island's setting |
| ciência | awareness | GDPR: `72 h from awareness` of a breach |
| Cobrança (contexto) | Collections | the debt-collection context in DDD; plain `cobrança` is `charge` |
| Cofre (a place) | Vault | the Treasurer's vault in the Password hashing master |
| colunar larga | wide-column | the NoSQL family |
| comandante, comunicador | commander, communicator | incident roles; `operador` in this sense is `operator` |
| compensação | compensation | saga; the verb is `compensate` |
| consistência eventual | eventual consistency |  |
| contexto delimitado | bounded context | DDD |
| controlador | data controller | GDPR; plain `controller` is a Spring controller |
| coreografia, orquestração | choreography, orchestration | saga and events |
| dependência funcional | functional dependency | |
| descarte de carga | load shedding | |
| dias úteis | business days | |
| discordar e se comprometer | disagree and commit |  |
| em dúvida | in doubt | a 2PC participant that voted yes and waits for the decision |
| endereço de resposta | reply address | tied to `replyTo` and request-reply; elsewhere `resposta` is `response` |
| enriquecedor | enricher | an enterprise integration pattern (EIP) |
| escrevente | scribe | a clerk's assistant; flavor in the transactions master |
| escrita confirmada | acknowledged write | |
| escrita dupla | dual write |  |
| estampida | stampede | cache stampede |
| esteira | pipeline | CI/CD; an NPC may say "line" in a voice line |
| etiqueta | label | a Git branch or ref pointer, as a lesson metaphor |
| fachada | facade | the strangler-fig facade |
| falha em cascata | cascading failure | |
| Faturamento (contexto) | Invoicing | a DDD context; `fatura` and `nota` are `invoice` |
| ficha | card | an index card, as a lesson metaphor; a token-bucket `ficha` is `token` |
| fichário | card file | the box of index cards |
| FN (1FN, 2FN, 3FN) | NF (1NF, 2NF, 3NF) | normal forms |
| fresca, velha | fresh, stale | a cache copy inside or past its lifetime |
| grau de entrada | in-degree | a graph node's incoming edges (Kahn); `grau zero` is `in-degree zero` |
| ida ao banco | trip to the database | |
| índice remissivo | back-of-book index | a pun on the NPC surname `Remissivo` |
| instável | flaky | a test that sometimes passes and sometimes fails |
| irmãs | siblings | Dynamo-style conflicting versions of one value |
| janela fixa, janela deslizante | fixed window, sliding window | rate limiting |
| líder, seguidor, candidato | leader, follower, candidate | Raft roles |
| linguagem ubíqua | ubiquitous language | DDD |
| lista de proibidos | deny list | not `blocklist` |
| livro de protocolo | logbook | the write-ahead log metaphor |
| livro-caixa | ledger | a cash book, a metaphor; `livro-razão` is also `ledger` |
| maioria | majority | quorum |
| manada | herd | `thundering herd` |
| mandato | term | a Raft term (an election round) |
| meio de pagamento | payment method | `Method` in code |
| Metrópole | Metropolis | the System Design region |
| modelo canônico | canonical model | EIP |
| modo degradado | degraded mode | |
| monólito | monolith | `monólito modular` is `modular monolith`; `monólito distribuído` is `distributed monolith` |
| não objetivos | non-goals | design doc |
| nota (fiscal) | invoice | the Brazilian tax invoice issued after an order |
| objeto de valor | value object | DDD |
| operador | processor | GDPR; `suboperador` is `sub-processor` |
| orçamento de erro | error budget | `orçamento` alone is `budget` |
| padrão de acesso | access pattern | |
| par (de um join) | pair | a pair of rows the join produces |
| placar | scoreboard | the shared counter in the rate-limiter master; `Sensei Akemi do Placar` is `of the Scoreboard` |
| ponto a ponto | point-to-point | a messaging channel |
| ponto sem volta | point of no return | saga |
| Porto | Harbor | the Networking region, referenced from other masters |
| pré-condição | precondition |  |
| preenchimento (de bytes) | padding | unused bytes between fields; plain `preenchimento` outside memory layout is not covered |
| prefeitura | city hall | the municipal system a consumer calls |
| presença | presence | chat: who is online |
| primário, secundário | primary, secondary | leader-follower roles |
| propriedade única, comum, conjunta | single, common, joint ownership | data ownership |
| purge por etiqueta | purge by tag | Surrogate-Key or Cache-Tag |
| Quartel | Barracks | the Master-at-Arms' post in the OWASP master |
| realocação | reallocation | a `Vec` moving to a bigger heap block |
| régua de cobrança | dunning schedule | the collections context |
| relé | relay | a panel title in the Scale & Observability boss |
| relógio falso | fake clock | clock read through a trait, controlled by the test |
| relógio vetorial | vector clock |  |
| réplica síncrona, réplica assíncrona | synchronous replica, asynchronous replica | |
| requisito de versão | version requirement | the range of versions a dependency accepts |
| rodada | run | one repetition of a benchmark |
| roteiro (mock) | script | Mockito stubbing: a mock follows a script |
| ruído | noise | in a measurement |
| salvo-conduto | safe-conduct | a pass that travels with the bearer; OAuth/JWT imagery |
| sem culpados | blameless | `postmortem sem culpados` is `blameless postmortem` |
| sem estado | stateless | |
| serviço aberto | open host service | PT adds `(open host)` once |
| serviço compartilhado | shared service |  |
| servir velho | serve stale | |
| sessão causal | causal session | MongoDB |
| sidecar | sidecar | kept in English |
| sigilo futuro | forward secrecy | TLS |
| silenciar (um lint) | silence (a lint) | |
| simulado | mock interview | the timed practice interview |
| árvore | tree | |
| assinatura | signature | a cryptographic or method signature; a plan subscription is `subscription`; a Reactor subscription is `subscription` |
| auditoria | audit |  |
| auto-invocação | self-invocation | a call through `this` that skips the proxy |
| autoconfiguração | auto-configuration | Spring Boot |
| baixa | settlement | a boleto or Pix marked as paid; `baixar como perda` is `write off` |
| balanceador de carga | load balancer | |
| balde | bucket | `token bucket` for `balde de fichas`; a partition-key bucket in the NoSQL lesson |
| banco, banco de dados | database | a bank is `bank` (Fintech) |
| busca | search | `lookup` for a key lookup; `busca binária` is `binary search`; Eureka's `busca do cliente` is the client `fetch` |
| cabeçalho | header | HTTP header |
| cadastro | sign-up | the flow or endpoint (`/signup`); a stored customer record is a `registration` |
| cadeia | chain | `certificate chain`; `cadeia de filtros` is a filter chain |
| caminho | path | |
| camada | layer | |
| campo | field | |
| capacidade | capacity | |
| característica | feature | machine learning: one measured attribute of a data point |
| característica de arquitetura | architecture characteristic | an "-ility" such as scalability; not the ML `feature` |
| carga | load | `teste de carga` is `load test` |
| caso recursivo | recursive case | recursion |
| caso-base | base case | recursion |
| centavo | cent | `amount in cents` for a value stored in cents |
| CEP | ZIP code | Brazil's postal code; `zip` in code |
| certificado | certificate | TLS |
| chamada | call | |
| chamada de cauda | tail call | recursion |
| chave | key | |
| chave de idempotência | idempotency key | |
| chute | guess | one probe of a binary search |
| ciclo | cycle | |
| classe | class | |
| cliente | client | the software side; a person who buys is `customer` |
| CNPJ | CNPJ | Brazil's company taxpayer ID; explain it once in EN where it first appears |
| cobrança | charge | Fintech: a charge to a customer; `billing` where it means the activity of billing customers (Algorithms, `12-algo-next-steps`) |
| código | code | |
| coleção | collection | |
| coleta | collection | garbage collection; `coleta mista` is `mixed collection` |
| coluna | column | |
| comando (SQL) | statement | `comandos em massa` are bulk statements |
| conciliação | reconciliation | Fintech: matching the ledger against the bank or acquirer statement |
| condição | condition | Spring Boot conditions; `relatório de condições` is the conditions report |
| conexão | connection | |
| consulta | query | |
| consumidor | consumer | |
| contador | counter | |
| contêiner | container | |
| contexto de persistência | persistence context | JPA |
| contraexemplo | counterexample |  |
| contrato | contract | |
| conversor | converter | |
| cópia | copy | |
| corrida | run | a sorted run of an external sort |
| cota | quota | |
| cotação | quote | a price or freight quote |
| CPF | CPF | Brazil's individual taxpayer ID; explain it once in EN where it first appears |
| custo | cost | |
| dados | data | |
| dependência | dependency | |
| depreciado | deprecated | `depreciação` is deprecation |
| desempate | tiebreaker | |
| despejo | eviction | a cache entry evicted; Eureka's `remoção` is also `eviction` |
| diário | journal | Fintech: the append-only list of entries the balance is computed from |
| dinheiro | money | |
| disco | disk | |
| disparar, disparo | launch | a Batch job launch; `fire` for a `@Scheduled` trigger |
| domínio | domain | |
| dublê | double | a test double (mock, stub, spy) |
| efeito | effect | `side effect` for `efeito colateral` |
| em massa | bulk | |
| embrulhar | wrap | an exception inside another, keeping the cause |
| emissor | issuer | a token issuer (OAuth2, JWT); the card issuer (the customer's bank) in Fintech |
| encadeamento | chaining | hash table collisions kept in a list per slot |
| endereço | address | |
| entidade | entity | |
| entrada | input | `entry` for an item in a log, map or ledger; `entrada velha` (Dijkstra queue) is `stale entry` |
| erro | error | |
| escala | scale | |
| escopo | scope | an OAuth2 scope or a bean scope |
| escrita | write | `writes` in the plural |
| espera | wait | |
| estado | state | |
| estável | stable | `ordenação estável` is a `stable sort` |
| estoque | inventory | the system or service (`InventoryService`); `stock` for the quantity on hand (`insufficient stock`) |
| estorno | reversal | Fintech: `reversal entry`; a card dispute is `chargeback` |
| estouro | overflow | |
| evento | event | |
| exceção | exception | |
| extrato | statement | a bank statement |
| faixa | bracket | a price or weight tier looked up by range; a numeric range is `range`; a karate belt is `belt`; `faixa herdada` (BST validation) is `inherited range` |
| falha | failure | `fault` only in `fault tolerance` |
| fatia | slice | a Spring test slice (`@WebMvcTest`, `@DataJpaTest`) |
| fator de carga | load factor | hash tables |
| fatura | invoice |  |
| fila | queue | |
| fila limitada, fila sem limite | bounded queue, unbounded queue | |
| filtro | filter | |
| fixar, prender | pin | a dependency version; a virtual thread pinned to its carrier |
| fluxo | flow | |
| folga | headroom | spare memory or capacity |
| fonte | source | |
| foto | snapshot | the copy JPA keeps for dirty checking |
| frete | shipping | the cost or the service |
| fronteira | boundary | |
| fuso, fuso horário | time zone |  |
| gargalo | bottleneck | |
| gaveta | slot | a hash table slot; literal `drawer` only in NPC lines |
| geração jovem, geração velha | young generation, old generation | GC |
| gerenciado, desanexado | managed, detached | JPA entity states |
| guloso | greedy | greedy algorithms |
| histórico | history | |
| homologação | staging | the pre-production environment |
| horário de verão | daylight saving time |  |
| ida e volta | round trip | |
| idempotência | idempotency | |
| índice | index | |
| inicialização preguiçosa | lazy initialization | |
| instância | instance | |
| intercalar | merge | merge sort's merge step |
| interpretador | interpreter |  |
| intervalo | range | a time interval is `interval` |
| invariante | invariant |  |
| janela | window | `janela de contexto` is an LLM's `context window` |
| juros | interest | |
| laço | loop | |
| lâmpada | lamp | the bit panel of a Bloom filter in the lessons: lit or unlit |
| lançamento | entry | an accounting entry (Batch, Fintech) |
| latência | latency | |
| leitura | read | `reads` in the plural |
| limite | limit | `threshold` for an alert or similarity limit |
| limite inferior | lower bound |  |
| linha | line | `row` for a table or database row |
| linha digitável | digitable line | the typed number of a boleto |
| liquidação | settlement | Fintech: the acquirer paying the merchant |
| lista | list | |
| lista de adjacência | adjacency list | graphs |
| lista negra | blocklist |  |
| livro-razão | ledger | |
| lojista | merchant | Fintech: the store that receives the payment |
| lote | batch | |
| mapa | map | |
| máquina | machine | `máquina de estados` is `state machine` |
| média | average | `mean` only next to `median` |
| memoização | memoization |  |
| memória | memory | |
| mensagem | message | |
| mensagem envenenada | poison message | a message that fails on every delivery |
| metadado | metadata | |
| método | method | |
| métrica | metric | |
| migração | migration | a schema or index migration |
| módulo | module | |
| mundo fechado | closed world | GraalVM native image |
| nível | level | |
| nó | node | a list, tree or graph node |
| norma | standard | a specification such as Jakarta EE |
| nosso número | nosso número | a boleto's reference number; explain it once in EN where it first appears |
| NP-difícil, NP-completo | NP-hard, NP-complete |  |
| objeto | object | |
| operação | operation | |
| ordem | order | sort order; `ordem de grandeza` is `order of magnitude` |
| ordenação topológica | topological sort |  |
| origem | origin | |
| pacote | package | a network packet is `packet` |
| padrão | default | a design pattern is `pattern` |
| padronização | standardization | rescaling a feature to mean 0 and standard deviation 1 |
| página | page | |
| pagamento | payment | |
| papel | role | Spring Security (`ROLE_...`) |
| parceiro | partner | an external partner system |
| parcela | installment | a payment in parts |
| partição | partition | |
| partidas dobradas | double-entry | `double-entry bookkeeping` |
| pedido | request | an HTTP or API request; a customer's purchase is `order` |
| perfil | profile | |
| pico | peak | |
| pilha | stack | |
| pior caso, caso médio | worst case, average case |  |
| piso | floor | the heap floor (`-Xms`) |
| pivô | pivot | quicksort |
| planejador | planner | the database query planner |
| plano | plan | |
| plantão | on call | incident titles `Plantão · ...` become `On Call · ...` |
| ponteiro | pointer | `dois ponteiros` is `two pointers` |
| porta | port | a network port; a building's door is `door`; in ports and adapters, `port` too (`porta` e `adaptador`) |
| prazo | deadline | `estimate` when it is a project estimate; `lifetime` when it is a validity span (certificate validity, cache TTL) |
| produtor | producer | |
| programação dinâmica | dynamic programming |  |
| projeção | projection | a balance or view computed from the journal |
| propriedade | property | |
| protocolo | protocol | |
| provedor | provider | |
| proxy reverso | reverse proxy | |
| rajada | burst | |
| rateio | split | Fintech: splitting an amount |
| raiz | root | |
| recuo | back-off | retry back-off, as Spring names it; an auto-configuration that steps aside for a user bean "backs off" |
| recurso | resource | |
| rede | network | |
| registro | record | `registry` for a service or publication registry |
| regra | rule | |
| relaxar | relax | Dijkstra: lowering a node's known cost |
| relógio | clock | |
| remoção | eviction | Eureka evicting an instance; see `despejo` |
| repasse | payout | Fintech: the money sent on to the merchant |
| réplica | replica | |
| requisição | request | |
| resolvedor | resolver | DNS; `resolvedor recursivo` is `recursive resolver` |
| resposta | response | an HTTP response; the answer to a question is `answer` |
| restrição | constraint | a database or Bean Validation constraint |
| retentativa, nova tentativa | retry | |
| rota | route | |
| saca | sack | a sack of coffee or grain (JVM island imagery) |
| saldo | balance | |
| segredo | secret | |
| segurança | security | |
| senha | password | |
| serialização, serializador | serialization, serializer | |
| servidor | server | |
| serviço | service | |
| sessão | session | |
| seta | arrow | the lessons' picture of a pointer; the technical term is `pointer` |
| sobra (de um join) | leftover | the row an outer join keeps without a match |
| sobreajuste | overfitting | machine learning |
| sobrecarga | overload | Java method overloading is `overloading` |
| sobrescrever, sobrescrita | override, overriding | Java method overriding; overloading is `sobrecarga` |
| subdomínio | subdomain | DDD |
| subdomínio central | core subdomain | PT keeps `core` in parentheses once; 10-ddd says `core domain` |
| subdomínio de suporte | supporting subdomain |  |
| subdomínio genérico | generic subdomain |  |
| soma de conferência | checksum |  |
| subida | startup | an application starting up |
| tabela | table | |
| tamanho | size | |
| tamanho em gzip | gzip size | what the player downloads |
| tarefa | task | |
| taxa | rate | a fee is `fee` |
| taxa de queima | burn rate | `alerta por taxa de queima` is `burn-rate alert` |
| tempo próprio | own time | samples whose last frame is the function; `tempo com filhos` is `time with callees` |
| terminador NUL | NUL terminator |  |
| teste | test | |
| teste de integração | integration test | Rust: a file in `tests/`, built as a crate of its own |
| teste unitário | unit test | Rust: a `#[test]` in a `mod tests` beside the code |
| teto | ceiling | `cap` for a limit set on purpose |
| tipo | type | |
| tique | tick | one step of a hand-driven clock |
| titular | data subject | GDPR; an account owner is `holder` |
| título (financeiro) | receivable | a debt a customer owes |
| token de cerca | fencing token |  |
| tópico | topic | |
| tráfego | traffic | |
| transação | transaction | |
| transação compartilhada | shared transaction |  |
| transação comum | regular transaction | a plain database transaction; a transaction two stores share is a `shared transaction` |
| transação pivô | pivot transaction | saga |
| transaction script | transaction script | kept in English in PT |
| transferência de estado | state transfer | an event that carries the state, not just a notification |
| trava | lock | |
| trecho | chunk | RAG: a piece of a document that is indexed and retrieved; a piece of code or text is a `snippet`; a contiguous part of an array is a `subarray` |
| triple de alvo | target triple | `triple` kept in PT |
| troca de primário | primary switch | |
| troco | change | money given back; the coin-change problem |
| tumba | tombstone | an LSM delete marker |
| upstream, downstream | upstream, downstream | kept in English in PT |
| unidade de codegen | codegen unit | `codegen-units` |
| Usina | Plant | the Scale & Observability region, referenced from other masters |
| usuário | user | |
| Vale | the Spring island | a reference to the Spring island from another master's text |
| valor | value | an amount of money is `amount` |
| variável de ambiente | environment variable | |
| varredor | sweeper | the job that returns expired leases to the queue |
| vazamento | leak | a memory or connection leak |
| vazamento de dados | data leakage | machine learning: test information leaking into training |
| vazão | throughput | |
| vencimento | due date |  |
| versão | version | |
| versões coexistentes | coexisting versions |  |
| virada | cutover | switching traffic to the new system |
| vitrine | storefront | a shop's display page; the cache key `vitrine:...` is `storefront:...` |
| vizinho | neighbor | graphs; `vizinho mais próximo` is `nearest neighbor` |
| volatilidade do código | code volatility |  |
| vtable | vtable | stays in English; the table of methods behind a `dyn` |

## Terms that stay in English

These already appear in English in the PT lessons, as the industry uses them
(spec 7.3). Keep them as they are in both languages; do not translate them
into PT when editing PT text either.

| Term | Notes |
|---|---|
| async | Rust: `async fn` and asynchronous code; JavaScript: `async`/`await`, kept in English in PT and EN; also C# |
| authorized_keys | SSH: the file of public keys allowed to log in |
| backend | |
| architecture quantum, quantum | the smallest independently deployed part with its own data and characteristics |
| backfill | a migration that fills a new column in batches |
| backoff | |
| black_box |  |
| connascence | two pieces are connascent when changing one forces a change in the other |
| fitness function | an automated check of an architecture characteristic |
| micro benchmark |  |
| pass-through coupling | passing data through a component that does not use it |
| profiler |  |
| trade-off | |
| batch | PT also uses `lote`; both are `batch` in EN |
| bean | Spring |
| benchmark | Go: a `Benchmark` function run by `go test -bench` |
| binding | Rust: a name tied to a value by `let` |
| borrow checker | Rust: the compiler stage that checks borrows |
| boleto | a Brazilian payment slip; explain it once in EN where it first appears |
| broker | |
| build | |
| bulkhead | |
| bytecode | |
| backpressure | the signal that makes a fast producer wait for a slow consumer |
| bundler | a tool that joins modules into fewer files for delivery; Ruby: Bundler, the tool that installs the gems a project declares |
| cache | |
| callback | JavaScript: a function passed to be called later |
| carrier | the platform thread that runs a virtual thread |
| channel | Go: a typed pipe between goroutines (`chan T`); C#: a queue between producers and consumers (`System.Threading.Channels`) |
| checkpoint | |
| circuit breaker | |
| closure | JavaScript: a function that keeps the variables of the scope where it was created; PT keeps `closure`; also PHP |
| cluster | |
| commit | |
| context | Go: the `context` package; carries cancellation and deadlines; not the DDD `contexto delimitado` |
| comprehension | Python: `[x for x in xs]` and its set, dict and generator forms |
| context manager | Python: an object used in `with` that sets up and cleans up (`__enter__`, `__exit__`) |
| cookie | |
| coroutine | Kotlin: used as a term in code (`launch`, `async`); PT prose says `corrotina` and the island name is `Corrotinas e Flow`. Python: an `async def` function's call result, used as a term in code (`await`); PT prose says `corrotina` |
| crate | Rust: a package or compilation unit |
| customizer | Spring Boot |
| data class | Kotlin: a class declared with `data` that gets equals, copy and toString |
| dataclass | Python: a class declared with `@dataclass` that gets `__init__`, `__repr__` and `__eq__` |
| deadline | |
| defer | Go: a call that runs when the surrounding function returns |
| decorator | Python: a function applied with `@` that wraps another function or class |
| deploy | |
| dispatcher | Kotlin: the coroutine context element that picks the threads (`Dispatchers.IO`) |
| doc test | Rust: a code block in a `///` comment, run by `cargo test`; kept in English in PT |
| endpoint | also C# |
| embedding | an LLM's vector for a text |
| event loop | JavaScript: the loop that runs callbacks and promise jobs one at a time; PT keeps `event loop` in prose and in the island name |
| escape analysis | Go: the compiler step that decides whether a value lives on the stack or the heap |
| event loop | Python: the `asyncio` loop that runs coroutines |
| exemplar | a metric sample linked to a trace id |
| extension function | Kotlin: a function declared outside a type and called as if it were a member |
| f-string | Python: a string literal with `{}` fields, written `f"..."` |
| fail-open | |
| fallback | |
| feature | Cargo: a named compile-time switch (the existing `característica` row is machine learning); kept in English |
| fencing token | |
| fixture | pytest: a function that prepares what a test needs; also C# |
| file descriptor | a number a process uses to refer to an open file or stream; also C/C++ |
| flag | |
| flame graph | |
| flapping | |
| Flow | Kotlin: the type for an asynchronous stream of values (`kotlinx.coroutines.flow`) |
| flush | |
| framework | |
| future | Rust: a value for work not finished yet (`Future`) |
| fuzzing | Go: `go test -fuzz`, tests with generated inputs |
| gateway | |
| generic | TypeScript: a type or function with a type parameter; PT prose says `genérico` and the island name is `Coleções, Iteração e Genéricos`; also C# |
| hash | |
| heap | the memory area and the data structure |
| heartbeat | |
| hidden class | V8: the internal shape of an object that makes property access fast |
| hoisting | JavaScript: declarations processed before the code runs |
| hook | Fastify: a function that runs at a point of the request life cycle |
| inline cache | V8: the cache at a property access that remembers the hidden class |
| goroutine | Go: a function running concurrently, scheduled by the Go runtime |
| interface | Go: a set of methods a type satisfies implicitly |
| generator | Python: a function with `yield` that produces values one at a time; also PHP |
| GIL | Python: the global interpreter lock of CPython |
| iterator | Python: an object that gives one value per `next()` call; C++: an object that points at an element and moves through a range, kept in English in PT |
| inode | the file-system record of a file, apart from its name |
| jitter | |
| journal | systemd: the log store read with `journalctl` |
| known_hosts | SSH: the file of server keys the client already trusts |
| lambda | Kotlin: an anonymous function written as `{ x -> ... }`; also C#, Ruby |
| lease | a time-limited claim on a resource that expires unless renewed; in PT and EN |
| lifetime | Rust: how long a reference stays valid (`'a`); not the cache sense of `fresca, velha` |
| lint | the check and its message; `um lint`, `os lints` |
| linter | kept in English |
| listener | |
| lock | PT also uses `trava`; both are `lock` in EN |
| lockfile | `package-lock.json`: the exact versions npm installed |
| log | |
| map | Go: the built-in hash table type (`map[K]V`); PT prose may say `mapa` only for the geographic sense |
| merge | |
| miss | a cache miss; the opposite of `hit` |
| module | Go: a tree of packages versioned together, defined by `go.mod`; Ruby: a namespace and mixin declared with `module` |
| mutex | Go: `sync.Mutex`, a lock for shared data; C++: `std::mutex` |
| null safety | Kotlin: the type-system rule that separates `String` from `String?` |
| offset | |
| OOM killer | the kernel mechanism that kills a process when memory runs out |
| outbox | |
| ownership | Rust: the rule that each value has one owner; PT lessons keep the term in English when it names the Rust rule, and say `posse` in the island name and in plain prose |
| panic | Go: the built-in that starts unwinding the stack; the island name is `Erros, Defer e Panic` |
| page cache | the memory the kernel uses to keep file contents |
| PID | a process id |
| pinning | virtual threads |
| pipe | the vertical-bar operator that connects the stdout of one command to the stdin of the next |
| Pix | Brazil's instant payment system; explain it once in EN where it first appears |
| plugin | Fastify: a unit of encapsulated routes, decorators and hooks (`app.register`) |
| pod | |
| polling | |
| pool | also PHP |
| posting list | the list of documents for a term in an inverted index |
| postmortem | |
| promise | JavaScript: used as a term in code (`Promise`); PT prose keeps `promise` and the island name is `Event Loop, Promises e Workers` |
| prompt | |
| proxy | |
| race detector | Go: `go test -race`, finds unsynchronized access to shared memory |
| rate limit | |
| readiness, liveness | Kubernetes probes |
| receiver | Go: the parameter before a method name that binds the method to a type |
| recover | Go: the built-in that stops a panic inside a deferred function |
| refresh token | |
| rollback | |
| rollout | |
| runtime | kept in English |
| scope | |
| scope function | Kotlin: `let`, `run`, `with`, `apply` and `also` |
| sealed class | Kotlin: a class whose subclasses are all known to the compiler |
| select | Go: the statement that waits on several channel operations |
| shadowing | Rust: a new `let` that reuses a name and hides the old binding |
| shell | the program that reads commands (`bash`); PT prose keeps it in English |
| signal | a message sent to a process; names stay as written (`SIGTERM`, `SIGKILL`, `SIGHUP`) |
| single-flight | |
| singleton | |
| slice | Go: a view over an array (pointer, length, capacity) |
| smart cast | Kotlin: the compiler narrows a type after a check (`is`, `!= null`) |
| span | C#: `Span<T>`, a view over contiguous memory; in tracing, one timed operation |
| spike | |
| starter | Spring Boot |
| stderr | the error output channel, as opposed to `stdout` |
| stdin | the standard input channel |
| stdout | the standard output channel |
| sticky session | |
| stream | JavaScript: Node and web streams; PT prose keeps `stream` |
| stream | |
| struct | Go: a type that groups named fields; C#: a value type declared with `struct` |
| suspend | Kotlin: the modifier of a function that can pause a coroutine |
| swap | disk space the kernel uses as extra memory |
| thread | also Ruby |
| timeout | |
| token | |
| toolchain | Go: the compiler and tools selected by the `go` command |
| trace | |
| traceback | Python: the report of the call stack printed for an uncaught exception |
| trait | Rust: a set of shared behavior types can implement; PHP: a set of methods reused inside classes with `use` |
| type guard | TypeScript: a check that narrows a type (`typeof`, `in`, a `x is T` function) |
| type stripping | Node and TypeScript: running `.ts` by erasing the types, with no type check |
| union type | TypeScript: a type that is one of several (`A` or `B`) |
| webhook | |
| worker | JavaScript: a `node:worker_threads` thread with its own event loop; PHP, Ruby: a process or thread that serves requests or jobs |
| type hint | Python: an annotation such as `x: int` read by tools like mypy |
| virtual environment | Python: an isolated folder of installed packages (`venv`) |
| wheel | Python: the built package format (`.whl`) |
| umask | the mask that removes permission bits from new files |
| unit | systemd: a service, timer or other object it manages |
| zombie | a process that ended but was not yet reaped by its parent |
| workspace | Cargo: a set of crates under one root manifest; kept in English |
| await | C#: kept in English in PT and EN |
| Task | C#: kept in English in PT and EN |
| record | C#: kept in English in PT and EN |
| nullable | C#: kept in English in PT and EN |
| LINQ | C#: kept in English in PT and EN |
| query | C#: kept in English in PT and EN |
| delegate | C#: kept in English in PT and EN |
| middleware | C#, PHP, Ruby: kept in English in PT and EN |
| DbContext | C#: kept in English in PT and EN |
| tracking | C#: kept in English in PT and EN |
| boxing | C#: kept in English in PT and EN |
| JIT | C#: kept in English in PT and EN |
| Native AOT | C#: kept in English in PT and EN |
| garbage collector | C#: kept in English in PT and EN |
| analyzer | C#: kept in English in PT and EN; only the island name says `Analisadores` |
| NuGet | C#: kept in English in PT and EN |
| SDK | C#: kept in English in PT and EN |
| array | PHP: kept in English in PT and EN |
| enum | PHP: kept in English in PT and EN |
| readonly | PHP: kept in English in PT and EN |
| fiber | PHP, Ruby: kept in English in PT and EN |
| handler | PHP: kept in English in PT and EN |
| autoload | PHP: kept in English in PT and EN |
| opcode | PHP: kept in English in PT and EN |
| OPcache | PHP: kept in English in PT and EN |
| prepared statement | PHP: kept in English in PT and EN |
| strict types | PHP: kept in English in PT and EN |
| copy-on-write | PHP: kept in English in PT and EN |
| refcount | PHP: kept in English in PT and EN |
| stub | PHP: kept in English in PT and EN |
| mock | PHP: kept in English in PT and EN |
| undefined behavior | C/C++: kept in English in PT and EN; PT gives `comportamento indefinido` once |
| RAII | C/C++: kept in English in PT and EN |
| move | C/C++: kept in English in PT and EN |
| smart pointer | C/C++: kept in English in PT and EN |
| template | C/C++: kept in English in PT and EN |
| concept | C/C++: kept in English in PT and EN |
| range | C/C++: kept in English in PT and EN |
| view | C/C++: kept in English in PT and EN |
| atomic | C/C++: kept in English in PT and EN; only the island name says `Atômicos` |
| data race | C/C++: kept in English in PT and EN |
| sanitizer | C/C++: kept in English in PT and EN |
| linker | C/C++: kept in English in PT and EN |
| header | C/C++: kept in English in PT and EN |
| socket | C/C++: kept in English in PT and EN |
| block | Ruby: kept in English in PT and EN; only the island name says `Blocos` |
| proc | Ruby: kept in English in PT and EN |
| mixin | Ruby: kept in English in PT and EN |
| gem | Ruby: kept in English in PT and EN |
| Gemfile | Ruby: kept in English in PT and EN |
| GVL | Ruby: kept in English in PT and EN |
| Ractor | Ruby: kept in English in PT and EN |
| Enumerable | Ruby: kept in English in PT and EN |
| enumerator | Ruby: kept in English in PT and EN |
| monkey patch | Ruby: kept in English in PT and EN |
| refinement | Ruby: kept in English in PT and EN |
| Active Record | Ruby: kept in English in PT and EN |
| N+1 | Ruby: kept in English in PT and EN |
| eager loading | Ruby: kept in English in PT and EN |
| spec | Ruby: kept in English in PT and EN |
| double | Ruby: kept in English in PT and EN |
| cop | Ruby: kept in English in PT and EN |
| YJIT | Ruby: kept in English in PT and EN |

Acronyms (`API`, `CDC`, `DNS`, `HTTP`, `JWT`, `RTT`, `SQL`, `TLS`, ...) stay
as they are. Where the PT expands one with a Portuguese gloss, as
`RTT (Round-Trip Time, Tempo de Ida e Volta)`, the EN keeps only the English
expansion: `RTT (Round-Trip Time)`.

## Technique names

A technique's EN name says what its reviewed EN id says, in the master's
voice: short, sentence case, no final period.

- Start from the id in
  [`atlas-ids.toml`](../crates/content/data/atlas-ids.toml):
  `count-round-trips` → "Count round trips", `bounded-queue` → "Bounded queue
  and 503", `percentile-not-average` → "Percentile, not average".
- Keep the PT name's shape: a contrast stays a contrast (`Refused não é
  timeout` → "Refused is not timeout"), a formula stays a formula
  (`Infinito = valor + 1` → "Infinity = value + 1").
- Code in a name (`x & (x - 1)`, `@Version`, `HALF_EVEN`) is kept as is.
- Recurring words in the 381 names map as in the tables above, plus:

| PT | EN | Example |
|---|---|---|
| antes | before, first | `Mitigar antes de entender` → "Mitigate first" |
| apagar | delete | `Apagar a chave na escrita` → "Delete on write" |
| conferir | check | `Conferir o aud` → "Check aud" |
| contar | count | `Contar passos, não segundos` → "Count steps" |
| dono | owner | `Dono no WHERE` → "Owner in WHERE" |
| fora | outside | `PSP fora da transação` → "PSP outside the transaction" |
| gravar | write | `Gravar o Instant` → "Store the Instant"; `store` for persisting a value |
| medir | measure | `Medir antes de mexer` → "Measure first" |
| pular | skip | `Pular entrada velha` → "Skip the stale entry" |
| remover | remove | `Remover pelo valor` → "Remove by value" |
| vence | wins | `Deny explícito vence` → "Explicit deny wins" |
