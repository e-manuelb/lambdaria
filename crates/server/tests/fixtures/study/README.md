Synthetic study fixtures (M3 Task 10). `tests/support/study.rs` copies the
content crate's fixtures (`crates/content/tests/fixtures`) into a temporary
directory and adds this tree on top: a second core island, Algorithms
(order 2), so a test can start a chapter on an island that is still locked.
Every text here is invented; nothing comes from `lambdaria-quiz` (ADR 004).
