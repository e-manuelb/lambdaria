+++
title = "Unit, integration and functional tests"
npc = "Mr. Brasa"
hello = [
  "A good weld I test on the bench before it goes on the ship.",
  "But some defects only show up with the hull in the water.",
]
after = "Bench for the weld, dock for the fit. Each test in its place."

[techniques.real-database]
name = "Real database in the test"
desc = "Native SQL and migrations tested on the production PostgreSQL, not on an in-memory stand-in (H2, SQLite)."

[techniques.flush-in-test]
name = "Flush before the assert"
desc = "In a transactional test, call flush so the INSERT reaches the database; without it, the constraint is never exercised."

[techniques.await-condition]
name = "Wait for the condition, don't sleep"
desc = "For anything asynchronous, wait for the condition with a timeout (Awaitility in Java) instead of a fixed sleep (Thread.sleep, time.sleep)."
+++

# The cheapest test that catches the bug

- Unit proves the rule, integration the fit with the framework and the database, end to end the flow from outside.
- Higher up, a test catches more kinds of bugs but is slower and only points at the symptom.
- I ask what the cheapest test is that would catch this bug.
- No test catches production configuration; the smoke test after the deploy and the alert do.

## ideia.md

```md
# Brake on the bench, car on the track
- **Unit**: one class, no framework, doubles at the edges.
- **Slice** (in Spring, `@WebMvcTest` or `@DataJpaTest`): one layer.
- **Integration** (real database; in Spring, `@SpringBootTest`): the fit of everything.
- **End to end**: app running, called over **HTTP** (Hypertext Transfer Protocol).
Ask: **what is the cheapest test that would catch this bug?**
```

```notes
5 = "When it fails, it tells the symptom (got 15.0, expected 42.0), not the line."
6 = "A proportion, not a law: a service with little logic and much integration may have more tests in the middle."
```

```panel
kind = "table"
title = "Who catches each bug first"
caption = "Measured on the page, in Java: unit ~0.01 s; whole app (context, in Spring) ~1 s + container ~0.7 s."
header = ["Bug", "Cheapest layer", "Why"]
rows = [
  ["North shipping with the South table", "unit", "it's a pure rule"],
  ["The `totalAmount` field became `total` in the **JSON** (JavaScript Object Notation)", "web layer test", "only whoever goes through the serializer (Jackson, Pydantic) sees the JSON"],
  ["Refund accepts a call without a token", "web layer test, security on", "the filter belongs to the web layer"],
  ["Native `ON CONFLICT` query without a unique index", "integration with PostgreSQL", "the real engine refuses it"],
  ["Spring: `REQUIRES_NEW` audit lost to self-invocation", "integration", "with a mock there is no proxy"],
  ["Wrong gateway URL only in production config (`application-prod.yml`, `.env`)", "none", "smoke test after the deploy"],
]
```

## incidente-sexta.log

{{quiz:c1-incident-1}}

# Unit: double at the edge, assert on the result

- Unit is arrange, act, assert, without starting the framework; each test in a class gets a new instance.
- A stub returns a ready answer, a mock also records the calls, a fake is a lightweight implementation that works.
- A double without a script returns an unagreed default (null, 0 or false in Mockito; another Mock in Python), and the error shows far from the cause.
- I mock at the edges and check result and state; verifying an internal call breaks on every refactoring.

## ideia.md

```md
# The double falls the agreed way
- Unit test: arrange (set up), act (execute), assert (check).
- JUnit 5 (order not guaranteed) and pytest: new instance per method.
- Mockito: `when/thenReturn`, `verify`. `unittest.mock`: `return_value`, `assert_called_once_with`. No script, default value.
- Mock at the edges (gateway, queue, e-mail); assert on result and state.
- Don't mock what isn't yours: wrap the library in your own interface and prove the adapter with integration.
```

```notes
3 = "So an ordinary field never leaks between tests; what belongs to the class does (`static` in Java), as do module globals in Python, and then order matters."
```

```panel
kind = "table"
title = "Three doubles"
caption = "State against behavior: Fowler, \"Mocks Aren't Stubs\"."
header = ["Double", "What it does", "The test checks"]
rows = [
  ["Stub", "returns a ready answer", "the result"],
  ["Mock", "returns an answer and records the calls", "the calls made (`verify`, `assert_called_…`)"],
  ["Fake", "lightweight implementation that works (an in-memory repository: a `HashMap`, a `dict`)", "the final state"],
]
```

## Bench.java

```java
import java.util.*;

public class Bench {
    interface Gateway { String authorize(long c); }

    record Charge(Gateway g) {
        String charge(long c) {
            if (c <= 0) throw new
                IllegalArgumentException("amount <= 0");
            return g.authorize(c);
        }
    }
    // double: returns what was agreed; otherwise, null
    static Gateway stubbed(Map<Long, String> m) {
        return c -> m.get(c);
    }
    static void same(Object expected, Object v) {
        if (!Objects.equals(expected, v))
            throw new AssertionError("expected "
                + expected + ", got " + v);
    }
    static void test(String name, Runnable r) {
        try {
            r.run();
            System.out.println("ok    " + name);
        } catch (AssertionError e) {
            System.out.println("FAIL  " + name
                + ": " + e.getMessage());
        }
    }

    public static void main(String[] a) {
        // arrange, act, assert; own scenario
        test("authorizes 1990", () -> {
            var g = stubbed(Map.of(1990L, "AUT-7"));
            var s = new Charge(g);
            same("AUT-7", s.charge(1990));
        });
        test("forgotten script", () -> {
            var s = new Charge(stubbed(Map.of()));
            same("AUT-1", s.charge(500));
        });
    }
}
```

```output
ok    authorizes 1990
FAIL  forgotten script: expected AUT-1, got null
```

```notes
15 = "It's what Mockito does without when(...): it returns null, 0, false or an empty collection."
39 = "The double returned null and the service passed it on: the error shows only in the assert. With MockitoExtension (strict), an unused stub fails the test: UnnecessaryStubbingException."
```

```kotlin name=BenchTest.kt
import kotlin.test.Test
import kotlin.test.assertEquals

fun interface Gateway {
    fun authorize(c: Long): String?
}

class Charge(private val g: Gateway) {
    fun charge(c: Long): String? {
        require(c > 0) { "amount <= 0" }
        return g.authorize(c)
    }
}

// double: returns what was agreed; otherwise, null
fun stubbed(m: Map<Long, String>) = Gateway { c -> m[c] }

class BenchTest {
    // arrange, act, assert; own scenario
    @Test
    fun `authorizes 1990`() {
        val g = stubbed(mapOf(1990L to "AUT-7"))
        val s = Charge(g)
        assertEquals("AUT-7", s.charge(1990))
    }

    @Test
    fun `forgotten script`() {
        val s = Charge(stubbed(emptyMap()))
        assertEquals("AUT-1", s.charge(500))
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ BenchTest ✔
│     ├─ authorizes 1990() ✔
│     └─ forgotten script() ✘ expected: <AUT-1> but was: <null>
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:BenchTest:forgotten script()
    MethodSource [className = 'BenchTest', methodName = 'forgotten script', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: expected: <AUT-1> but was: <null>
       org.junit.jupiter.api.AssertionFailureBuilder.build(AssertionFailureBuilder.java:151)
       org.junit.jupiter.api.AssertionFailureBuilder.buildAndThrow(AssertionFailureBuilder.java:132)
       org.junit.jupiter.api.AssertEquals.failNotEqual(AssertEquals.java:197)
       org.junit.jupiter.api.AssertEquals.assertEquals(AssertEquals.java:182)
       org.junit.jupiter.api.Assertions.assertEquals(Assertions.java:1156)
       kotlin.test.junit5.JUnit5Asserter.assertEquals(JUnitSupport.kt:32)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals(Assertions.kt:83)
       kotlin.test.AssertionsKt.assertEquals(Unknown Source)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals$default(Assertions.kt:82)
       kotlin.test.AssertionsKt.assertEquals$default(Unknown Source)
       [...]

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         1 tests successful      ]
[         1 tests failed          ]
```

```notes
16 = "It's what Mockito does without when(...): it returns null, 0, false or an empty collection."
28 = "The double returned null and the service passed it on: the error shows only in the assert. With MockitoExtension (strict), an unused stub fails the test: UnnecessaryStubbingException."
```

```python name=test_bench.py
from collections.abc import Callable

Authorize = Callable[[int], str | None]


def charge(authorize: Authorize, cents: int) -> str | None:
    if cents <= 0:
        raise ValueError("amount <= 0")
    return authorize(cents)


def test_authorizes_1990():
    stub = {1990: "AUT-7"}.get  # answers only what was agreed
    assert charge(stub, 1990) == "AUT-7"


def test_forgotten_script():
    stub = {}.get
    receipt = charge(stub, 500)
    assert receipt == "AUT-1"
```

```output
.F                                                                       [100%]
=================================== FAILURES ===================================
____________________________ test_forgotten_script _____________________________

    def test_forgotten_script():
        stub = {}.get
        receipt = charge(stub, 500)
>       assert receipt == "AUT-1"
E       AssertionError: assert None == 'AUT-1'

test_bench.py:20: AssertionError
=========================== short test summary info ============================
FAILED test_bench.py::test_forgotten_script - AssertionError: assert None == ...
1 failed, 1 passed in 0.00s
```

```notes
13 = "A missing key gives `None`. `Mock()` would give another `Mock`; `create_autospec` refuses methods that don't exist."
20 = "The charge passed `None` on: the error shows only in the assert."
```

```go name=bench_test.go
package bench

import (
	"errors"
	"testing"
)

type gateway interface{ Authorize(cents int64) string }

// double: returns what was agreed; otherwise, ""
type stub map[int64]string

func (s stub) Authorize(cents int64) string { return s[cents] }

func charge(g gateway, cents int64) (string, error) {
	if cents <= 0 {
		return "", errors.New("amount <= 0")
	}
	return g.Authorize(cents), nil
}

func TestCharge(t *testing.T) {
	cases := []struct {
		name  string
		g     stub
		cents int64
		want  string
	}{
		// each row arranges its own scenario
		{"authorizes 1990", stub{1990: "AUT-7"}, 1990, "AUT-7"},
		{"forgotten script", stub{}, 500, "AUT-1"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			got, err := charge(c.g, c.cents) // act
			if err != nil || got != c.want { // assert
				t.Errorf("want %q, got %q", c.want, got)
			}
		})
	}
}
```

```output
=== RUN   TestCharge
=== RUN   TestCharge/authorizes_1990
=== RUN   TestCharge/forgotten_script
    bench_test.go:37: want "AUT-1", got ""
--- FAIL: TestCharge (0.00s)
    --- PASS: TestCharge/authorizes_1990 (0.00s)
    --- FAIL: TestCharge/forgotten_script (0.00s)
FAIL
FAIL	command-line-arguments	0.214s
FAIL
```

```notes
1 = "`go test` builds one test binary per package."
13 = "A missing key gives the zero value: the double answers \"\", with no error."
22 = "With `TestMain(m)`, this test runs only if it calls `m.Run()`."
31 = "charge passed the \"\" on: the error shows only at the assert, far from the empty map."
```

```typescript name=bench.test.ts
import { test } from "node:test";
import assert from "node:assert/strict";

type Authorize = (cents: number) => string | undefined;

function charge(authorize: Authorize, cents: number) {
  if (cents <= 0) throw new RangeError("amount <= 0");
  return authorize(cents);
}

// double: answers only what was agreed; otherwise, undefined
const stubbed = (agreed: Map<number, string>): Authorize =>
  (cents) => agreed.get(cents);

test("authorizes 1990", () => {
  const stub = stubbed(new Map([[1990, "AUT-7"]]));
  assert.equal(charge(stub, 1990), "AUT-7");
});

test("forgotten script", () => {
  const receipt = charge(stubbed(new Map()), 500);
  assert.equal(receipt, "AUT-1");
});
```

```output
✔ authorizes 1990 (0ms)
✖ forgotten script (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 1
ℹ fail 1
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0

✖ failing tests:

test at bench.test.ts:20:1
✖ forgotten script (0ms)
  AssertionError [ERR_ASSERTION]: Expected values to be strictly equal:
  + actual - expected

  + undefined
  - 'AUT-1'

      at TestContext.<anonymous> (bench.test.ts:22:10)
      at Test.runInAsyncScope (node:internal/test_runner/test:897:14)
      at Test.run (node:internal/test_runner/test:1447:25)
      at Test.processPendingSubtests (node:internal/test_runner/test:1019:18)
      at Test.postRun (node:internal/test_runner/test:1587:19)
      at Test.run (node:internal/test_runner/test:1512:12)
      at async startSubtestAfterBootstrap (node:internal/test_runner/harness:358:3) {
    generatedMessage: true,
    code: 'ERR_ASSERTION',
    actual: undefined,
    expected: 'AUT-1',
    operator: 'strictEqual',
    diff: 'simple'
  }
```

```notes
13 = "A missing key gives `undefined`. A `t.mock.fn()` with no implementation returns `undefined` too."
22 = "The charge passed `undefined` on: the error shows only in the assert."
```

```cpp name=bench_test.cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

#include <functional>
#include <map>
#include <stdexcept>
#include <string>

using Gateway = std::function<std::string(long)>;

struct Charge {
    Gateway gateway;

    std::string charge(long c) const {
        if (c <= 0)
            throw std::invalid_argument("amount <= 0");
        return gateway(c);
    }
};

// double: returns what was agreed; otherwise, empty
Gateway stubbed(std::map<long, std::string> m) {
    return [m](long c) mutable { return m[c]; };
}

// arrange, act, assert; own scenario
TEST_CASE("authorizes 1990") {
    Charge s{stubbed({{1990, "AUT-7"}})};
    CHECK(s.charge(1990) == "AUT-7");
}

TEST_CASE("forgotten script") {
    Charge s{stubbed({})};
    CHECK(s.charge(500) == "AUT-1");
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
bench_test.cpp:32:
TEST CASE:  forgotten script

bench_test.cpp:34: ERROR: CHECK( s.charge(500) == "AUT-1" ) is NOT correct!
  values: CHECK(  == AUT-1 )

===============================================================================
[doctest] test cases: 2 | 1 passed | 1 failed | 0 skipped
[doctest] assertions: 2 | 1 passed | 1 failed |
[doctest] Status: FAILURE!
```

```notes
23 = "Unscripted key: the map's `operator[]` creates and returns an empty string, with no complaint."
34 = "The double returned empty and the service passed it on: the error shows only at the `CHECK`, far from the missing script."
```

## incidente-refatoracao.log

{{quiz:c2-incident-1}}

# Integration: a real database, a real transaction

- A slice starts only one layer: @WebMvcTest proves controller, JSON and security; @DataJpaTest proves repository and migration.
- H2 is not PostgreSQL: ON CONFLICT, JSONB, lock and constraint errors are proven only on the production database, with Testcontainers.
- Hibernate sends the SQL only on flush or commit; I call flush before the assert.
- The test's @Transactional keeps the session open all method long: lazy loading passes in the test, breaks in production.

## ideia.md

```md
# Dress rehearsal on the real stage
- `@WebMvcTest` with MockMvc: the controller, no port opened.
- `@DataJpaTest` with rollback at the end: **JPA** (Jakarta Persistence API).
- `@MockitoBean` swaps a bean for a mock in the context (Boot 3.4+, replaces `@MockBean`).
- Testcontainers starts the same PostgreSQL as production; `@ServiceConnection` wires the datasource.
H2 is rehearsing in a classroom.
```

```notes
4 = "Each different combination of mocks starts another context: standardize."
```

```panel
kind = "table"
title = "What H2 doesn't prove"
caption = "Testcontainers costs seconds per class; reuse the container (static)."
header = ["Feature", "In H2", "In PostgreSQL"]
rows = [
  ["`ON CONFLICT (key)`", "refuses the syntax even in MODE=PostgreSQL", "requires the unique index from the migration"],
  ["JSONB and operators", "has none", "has them"],
  ["Lock (`FOR UPDATE SKIP LOCKED`)", "different behavior", "the production one"],
  ["Constraint error message and code", "different ones", "the ones the code handles"],
]
```

## DelayedWrite.java

```java
import java.util.*;

public class DelayedWrite {
    static Set<String> db = new HashSet<>();
    static List<String> queue = new ArrayList<>();

    static void save(String k) { queue.add(k); }

    static void flush() {
        for (var k : queue) {
            if (!db.add(k)) throw new
                IllegalStateException("duplicate key "
                + "value violates unique constraint");
        }
        queue.clear();
    }
    static void rollback() { queue.clear(); }

    public static void main(String[] a) {
        save("ana@example.com");
        save("ana@example.com");
        rollback();
        System.out.println(
            "green: passed (false positive)");

        save("ana@example.com");
        save("ana@example.com");
        try {
            flush();
        } catch (IllegalStateException e) {
            System.out.println(
                "red: " + e.getMessage());
        }
    }
}
```

```output
green: passed (false positive)
red: duplicate key value violates unique constraint
```

```notes
7 = "With a sequence id Hibernate postpones the INSERT; with IDENTITY it inserts at once to learn the id."
22 = "A @DataJpaTest ends like this: the INSERT never goes out, so constraint, trigger and default never run."
29 = "em.flush() in the test: Spring's docs call the case without it a false positive."
```

## incidente-lazy.log

{{quiz:c3-incident-1}}

# Integration: a real database, a real transaction {track=python}

- A slice tests one layer: `TestClient` proves route and JSON; the repository test, query and migration.
- SQLite is not PostgreSQL: types, locks and constraint errors are proven only on the real one.
- SQLAlchemy holds the SQL until a flush, which a commit or a query triggers; I call flush before the assert.
- A repository test runs the real query and mapping, not a double.

## ideia.md

```md
# Dress rehearsal on the real stage
- `TestClient`: the route, in the same process, no port opened.
- `app.dependency_overrides` swaps dependencies for doubles.
- Repository: a `Session` rolled back at the end.
- **Testcontainers** starts production's PostgreSQL.
- A fixture's `scope` sets how long what it builds lives; the default is `function`.
SQLite is rehearsing in a classroom.
```

```notes
4 = "Bind the Session to a connection in an open transaction; if the code commits, add `join_transaction_mode=\"create_savepoint\"`."
```

```panel
kind = "table"
title = "What SQLite doesn't prove"
header = ["Feature", "In SQLite", "In PostgreSQL"]
rows = [
  ["Non-numeric text in an integer column", "accepted (table without `STRICT`)", "refused"],
  ["`FOR UPDATE SKIP LOCKED`", "SQLAlchemy drops the clause", "locks the rows"],
]
```

## delayed_write.py

```python
import os

from sqlalchemy import create_engine
from sqlalchemy.exc import DBAPIError
from sqlalchemy.orm import DeclarativeBase, Mapped, Session
from sqlalchemy.orm import mapped_column


class Base(DeclarativeBase):
    pass


class PixKey(Base):
    __tablename__ = "pix_key"
    id: Mapped[int] = mapped_column(primary_key=True)
    value: Mapped[str] = mapped_column(unique=True)


def add_twice(session: Session) -> None:
    session.add(PixKey(value="ana@example.com"))
    session.add(PixKey(value="ana@example.com"))


engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)

with Session(engine) as session:
    add_twice(session)
    session.rollback()  # how a rolled-back test ends
    print("green: passed (false positive)")

with Session(engine) as session:
    add_twice(session)
    try:
        session.flush()
    except DBAPIError as error:
        print("red:", error.orig.args[0]["M"])
```

```output
green: passed (false positive)
red: duplicate key value violates unique constraint "pix_key_value_key"
```

```notes
16 = "Only an `INSERT` in the database exercises unique."
29 = "Rollback before the `INSERT`: the constraint never runs."
35 = "Flush sends the `INSERT`; rollback still cleans up."
```

## incidente-lazy.log

{{quiz:c3-incident-2}}

# Integration: a real database, a real transaction {track=go}

- A handler gets httptest and a fake store; a repository gets a real database.
- SQLite is not PostgreSQL: locks and constraint errors need the real one, in a container.
- A rolled-back test never runs what waits for COMMIT: I force it before the assert.
- A failing database test should print the SQL error code, not just `false`.

## ideia.md

```md
# Dress rehearsal on the real stage
- Handler: `httptest.NewRecorder`, no port opened.
- Repository: a real PostgreSQL, URL from the environment.
- The test rolls its transaction back at the end.
- Migrations run there too.
- Each package is a binary; several run at once.
- `SET CONSTRAINTS` picks when PostgreSQL checks a deferrable one.
SQLite is rehearsing in a classroom.
```

```notes
4 = "What waited for COMMIT is thrown away."
```

```panel
kind = "table"
title = "What SQLite doesn't prove"
header = ["Feature", "In SQLite", "In PostgreSQL"]
rows = [
  ["`FOR UPDATE SKIP LOCKED`", "syntax error", "locks the rows"],
  ["`@>` on JSONB", "unknown token", "tests containment"],
  ["Text in an integer column", "stored as text", "refused"],
  ["Duplicate key error", "its own message", "SQLSTATE `23505`"],
]
```

## delayed_write.go

```go
package main

import (
	"errors"
	"fmt"
)

var (
	db    = map[string]bool{}
	queue []string
)

func save(k string) { queue = append(queue, k) }

func flush() error {
	for _, k := range queue {
		if db[k] {
			return errors.New("duplicate key " +
				"value violates unique constraint")
		}
		db[k] = true
	}
	queue = nil
	return nil
}

func rollback() { queue = nil }

func main() {
	save("ana@example.com")
	save("ana@example.com")
	rollback()
	fmt.Println("green: passed (false positive)")

	save("ana@example.com")
	save("ana@example.com")
	if err := flush(); err != nil {
		fmt.Println("red:", err)
	}
}
```

```output
green: passed (false positive)
red: duplicate key value violates unique constraint
```

```notes
13 = "A pgx Batch also sends queued statements later."
32 = "The write never goes out, so no constraint sees it."
37 = "Forcing it out lets the check run."
```

## incidente-pedidos.log

{{quiz:c3-incident-3}}

# Integration: a real database, a real transaction {track=js-ts}

- A slice tests one layer: `app.inject()` proves route and JSON; the repository test, query and migration.
- SQLite is not PostgreSQL: types, locks and constraint errors are proven only on the real one.
- A write still held in memory is not in the database; I call flush before the assert.
- The repository test runs the real query against a real table, not a double.

## ideia.md

```md
# Dress rehearsal on the real stage
- `app.inject()` (Fastify): the route, in the same process, no port opened.
- `buildApp(deps)` receives its dependencies, so a test can pass doubles.
- Repository: one client, `BEGIN` before the test, `ROLLBACK` at the end.
- **Testcontainers** starts production's PostgreSQL.
- A `client.query` sends at once; an ORM (object-relational mapper) such as MikroORM holds writes until `flush()`.
SQLite is rehearsing in a classroom.
```

```notes
4 = "Take one client with `pool.connect()` for the whole test: `pool.query` may run on another connection, outside your `BEGIN`."
```

```panel
kind = "table"
title = "What SQLite doesn't prove"
header = ["Feature", "In SQLite", "In PostgreSQL"]
rows = [
  ["Non-numeric text in an integer column", "accepted (table without `STRICT`)", "refused"],
  ["`FOR UPDATE SKIP LOCKED`", "syntax error", "locks the rows"],
]
```

## delayed-write.ts

```typescript
import pg from "pg";

class UnitOfWork {
  #pending: string[] = [];

  add(value: string) {
    this.#pending.push(value); // memory only
  }

  async flush(client: pg.PoolClient) {
    for (const value of this.#pending.splice(0)) {
      const sql = "INSERT INTO pix_key (value) VALUES ($1)";
      await client.query(sql, [value]);
    }
  }
}

function addTwice(work: UnitOfWork) {
  work.add("ana@example.com");
  work.add("ana@example.com");
}

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE pix_key (value text UNIQUE)");
const client = await pool.connect();

await client.query("BEGIN");
addTwice(new UnitOfWork());
await client.query("ROLLBACK"); // how a rolled-back test ends
console.log("green: passed (false positive)");

await client.query("BEGIN");
const work = new UnitOfWork();
addTwice(work);
try {
  await work.flush(client);
} catch (error) {
  console.log("red:", (error as Error).message);
}
await client.query("ROLLBACK");
client.release();
await pool.end();
```

```output
green: passed (false positive)
red: duplicate key value violates unique constraint "pix_key_value_key"
```

```notes
7 = "Nothing reaches the database here: the write waits in an array."
29 = "Rollback with the writes still queued: the constraint never runs."
36 = "Flush sends the `INSERT`; the rollback still cleans up."
```

## incidente-total.log

{{quiz:c3-incident-4}}

# Integration: a real database, a real transaction {track=kotlin}

- A slice tests one layer: `testApplication` (Ktor) proves route and JSON; the repository test, query and migration.
- H2 is not PostgreSQL: ON CONFLICT, JSONB, locks and constraint errors are only proven on the production database, with Testcontainers.
- A write still held in memory is not in the database; I flush before the assert.
- An Exposed `Query` is lazy: it reaches the database only when iterated, and iterating it needs an open transaction.

## ideia.md

```md
# A full rehearsal on the real stage
- `testApplication { }` (Ktor): the route in the same process, with no port opened.
- Repository: inside a `transaction { }`, with `rollback()` at the end.
- **Testcontainers** starts the same PostgreSQL as production; it is the Java library, used from Kotlin.
- In **Exposed** (a Kotlin SQL library), the **DSL** `insert` (queries written in Kotlin) reaches the database at once; an ORM (object-relational mapper) such as Hibernate holds writes until `flush()`.
- `selectAll()` returns a `Query`: nothing runs until you iterate it (`map`, `toList`).
H2 is rehearsing in the living room.
```

```notes
2 = "`testApplication` builds the application with only the modules the test installs."
```

```panel
kind = "table"
title = "What H2 does not prove"
caption = "Testcontainers costs seconds per class; start a single container and reuse it."
header = ["Feature", "In H2", "In PostgreSQL"]
rows = [
  ["`ON CONFLICT (key)`", "rejects the syntax even in MODE=PostgreSQL", "needs the migration's unique index"],
  ["JSONB and operators", "not there", "there"],
  ["Lock (`FOR UPDATE SKIP LOCKED`)", "different behavior", "production's"],
  ["Constraint error message and code", "different", "what the code handles"],
]
```

## delayed_write.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.exceptions.ExposedSQLException
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object PixKey : Table("pix_key") {
    val value = text("value").uniqueIndex()
}

class UnitOfWork {
    private val pending = mutableListOf<String>()

    fun add(value: String) {
        pending.add(value) // in memory only
    }

    fun flush() {
        for (next in pending) {
            PixKey.insert { it[value] = next }
        }
        pending.clear()
    }
}

fun addTwo(unit: UnitOfWork) {
    unit.add("ana@example.com")
    unit.add("ana@example.com")
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction { SchemaUtils.create(PixKey) }

    transaction {
        addTwo(UnitOfWork())
        rollback() // how a test with rollback ends
    }
    println("green: passed (false positive)")

    try {
        transaction {
            maxAttempts = 1
            val unit = UnitOfWork()
            addTwo(unit)
            unit.flush()
        }
    } catch (e: ExposedSQLException) {
        val reason = e.cause?.message?.lineSequence()?.first()
        println("red: $reason")
    }
}
```

```output
green: passed (false positive)
red: ERROR: duplicate key value violates unique constraint "pix_key_value_unique"
```

```notes
16 = "Nothing reaches the database here: the write waits in a list."
38 = "Rollback with the writes still queued: the constraint never runs."
47 = "The flush sends both `insert`s; the constraint rejects the second."
```

## incidente-consulta.log

{{quiz:c3-incident-5}}

# Integration: a real database, a real transaction {track=c-cpp}

- A handler gets a fake store; the code that talks SQL runs against a real PostgreSQL, through libpq.
- `PQexec` throws no exception: I check the status of every result, in the code and in the test.
- A rolled-back test never runs what waits for COMMIT: I force it before the assert.
- A guard object rolls the test's transaction back in its destructor, even when a `REQUIRE` fails.

## ideia.md

```md
# Dress rehearsal on the real stage
- Handler: a fake store, no database at all.
- Repository: a real PostgreSQL, URL in `DATABASE_URL`.
- `PQexec` returns a `PGresult` even when the command fails.
- `std::unique_ptr` with `PQclear` frees each result.
- A guard sends `BEGIN` when built and `ROLLBACK` in its destructor.
- After an error, the transaction refuses commands until it ends.
- `SET CONSTRAINTS` picks when PostgreSQL checks a deferrable one.
```

```notes
6 = "It runs on every way out of the test: the end, an early `return` or an exception."
```

```panel
kind = "table"
title = "What libpq answers"
header = ["What happened", "Where to look", "Value"]
rows = [
  ["INSERT or DDL worked", "`PQresultStatus`", "`PGRES_COMMAND_OK`"],
  ["SELECT worked", "`PQresultStatus`", "`PGRES_TUPLES_OK`"],
  ["The command failed", "`PQresultStatus`", "`PGRES_FATAL_ERROR`"],
  ["Duplicate key", "`PG_DIAG_SQLSTATE`", "`23505`"],
]
```

## delayed_write.cpp

```cpp
#include <print>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>

std::set<std::string> db;

struct Tx {
    std::vector<std::string> queue;

    void save(const std::string& k) { queue.push_back(k); }

    void flush() {
        for (const auto& k : queue)
            if (!db.insert(k).second)
                throw std::runtime_error("duplicate key "
                                         "value violates unique constraint");
        queue.clear();
    }
};

int main() {
    {
        Tx tx;
        tx.save("ana@example.com");
        tx.save("ana@example.com");
    }
    std::println("green: passed (false positive)");

    Tx tx;
    tx.save("ana@example.com");
    tx.save("ana@example.com");
    try {
        tx.flush();
    } catch (const std::runtime_error& e) {
        std::println("red: {}", e.what());
    }
}
```

```output
green: passed (false positive)
red: duplicate key value violates unique constraint
```

```notes
12 = "In libpq's pipeline mode too: a queued command only reports its error when you read the result."
29 = "`tx` went out of scope and the queue died with it: no constraint ever saw the write."
35 = "Forcing it out lets the check run."
```

## incidente-migracao.log

{{quiz:c3-incident-6}}

# End to end without a flaky test

- End to end is @SpringBootTest with RANDOM_PORT and REST Assured: real HTTP, one test per critical flow.
- Without RANDOM_PORT the default is MOCK: there is no server and no port.
- For anything asynchronous, I wait for the condition with a deadline, never Thread.sleep.
- A flaky test is a bug: quarantine, a ticket with an owner, and a hunt for the usual causes.

## ideia.md

```md
# The mystery shopper
- `@SpringBootTest(webEnvironment = RANDOM_PORT)` starts the app on a free port; `@LocalServerPort` injects it.
- REST Assured: given/when/then with status, `Location` and body.
- The default MOCK starts no server: MockMvc is the tool for it.
- Few, only critical flows. The cousin is the smoke test, in the real environment, after the deploy.
- An asynchronous effect (queue, Kafka) has no exact time: a fixed wait is sometimes too short, sometimes too long. Wait for the condition, with a ceiling (Awaitility).
- A flaky test is a bug, not bad luck: rerun teaches the team to ignore red. Take it out of the blocking pipeline (quarantine), give it an owner and find the cause: shared state, real clock, sleep.
```

```notes
4 = "Calling localhost:8080 there gives Connection refused: nobody is listening."
```

```panel
kind = "flow"
title = "The OrderApiTest"
steps = [
  "POST /orders",
  "201",
  "GET /orders/{id}",
  "200",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-intermitente.log

{{quiz:c4-incident-1}}

# End to end without a flaky test {track=python}

- End to end is the app served by uvicorn on a real port, called with httpx: real HTTP, one test per critical flow.
- `TestClient` calls the app in the same process: there is no server and no port.
- For anything asynchronous, I wait for the condition with a deadline, never a fixed `time.sleep`.
- A flaky test is a bug: quarantine, a ticket with an owner, and a hunt for the usual causes.

## ideia.md

```md
# The mystery shopper
- A fixture starts uvicorn on a free port, in another process or thread, and hands the tests the base URL.
- httpx: send the request and check status, the `Location` header and the body.
- `TestClient` starts no server. The app's startup and shutdown (lifespan) run only inside `with TestClient(app)`.
- Few, only critical flows. The cousin is the smoke test, in the real environment, after the deploy.
- An asynchronous effect (queue, Kafka) has no exact time: a fixed wait is sometimes too short, sometimes too long. Wait for the condition, with a ceiling.
- A flaky test is a bug, not bad luck: rerun teaches the team to ignore red. Take it out of the blocking pipeline (quarantine), give it an owner and find the cause: shared state, real clock, sleep.
```

```notes
4 = "In a test that only uses `TestClient`, calling localhost:8000 with httpx gives `ConnectError`: nobody is listening."
```

```panel
kind = "flow"
title = "The flow in test_orders_api.py"
steps = [
  "POST /orders",
  "201",
  "GET /orders/{id}",
  "200",
]
```

## armadilha.py

{{quiz:c4-trap-2}}

## incidente-relogio.log

{{quiz:c4-incident-2}}

# End to end without a flaky test {track=go}

- End to end builds the whole router, serves it with httptest.NewServer and calls it with a real client: one test per critical flow.
- NewRecorder stays in memory: there is no server and no port.
- For anything asynchronous, I wait for the condition with a deadline, never a fixed sleep.
- A flaky test is a bug: quarantine, a ticket with an owner, and a hunt for the usual causes.

## ideia.md

```md
# The mystery shopper
- `t.Cleanup(f)` runs f after the test and its subtests end.
- A `t.Parallel` subtest pauses until its parent function returns.
- `go test` may answer with a stored result, marked `(cached)`, without running.
- `httptest.NewServer(router)` listens on a free port; `srv.URL` is its address.
- A real client calls it: check the status, `Location` and body.
- `NewRecorder` starts no server: it is the tool for a single handler.
- Few, only critical flows. The cousin is the smoke test, in the real environment, after the deploy.
- An asynchronous effect (queue, Kafka) has no exact time: a fixed wait is sometimes too short, sometimes too long. Poll the condition, with a ceiling.
- A flaky test is a bug, not bad luck: rerun teaches the team to ignore red. Take it out of the blocking pipeline (`t.Skip` with the ticket), give it an owner and find the cause: shared state, real clock, sleep.
```

```notes
7 = "Its response never crosses the network: there is no address to call."
```

```panel
kind = "flow"
title = "The order API test"
steps = [
  "POST /orders",
  "201",
  "GET /orders/{id}",
  "200",
]
```

## armadilha.go

{{quiz:c4-trap-3}}

## incidente-fretes.log

{{quiz:c4-incident-3}}

# End to end without a flaky test {track=js-ts}

- End to end is the app listening on a real port, called with `fetch`: real HTTP, one test per critical flow.
- `app.inject()` calls the app in the same process: the request never crosses the network.
- For anything asynchronous, I wait for the condition with a deadline, never a fixed sleep.
- A flaky test is a bug: quarantine, a ticket with an owner, and a hunt for the usual causes.

## ideia.md

```md
# The mystery shopper
- `await app.listen({ port: 0 })` starts the app on a free port and resolves to its address.
- `fetch`: send the request and check `status`, the `location` header and the body.
- `app.inject()` opens no port: it feeds the request to the app directly. `app.close()` stops a listening server.
- Few, only critical flows. The cousin is the smoke test, in the real environment, after the deploy.
- An asynchronous effect (queue, Kafka) has no exact time: a fixed wait is sometimes too short, sometimes too long. Wait for the condition, with a ceiling.
- A flaky test is a bug, not bad luck: rerun teaches the team to ignore red. Take it out of the blocking pipeline (`{ skip: "ticket 42" }`), give it an owner and find the cause: shared state, real clock, sleep.
```

```notes
4 = "In a test that only uses `app.inject()`, a `fetch` to localhost finds no server: nobody is listening."
```

```panel
kind = "flow"
title = "The flow in orders.test.ts"
steps = [
  "POST /orders",
  "201",
  "GET /orders/{id}",
  "200",
]
```

## armadilha.ts

{{quiz:c4-trap-4}}

## incidente-seed.log

{{quiz:c4-incident-4}}

# End to end without a flaky test {track=kotlin}

- End to end is the Ktor server on a real port, called by an HTTP client: one test per critical flow.
- `testApplication` calls the app in the same process: there is no server and no port.
- For something asynchronous, I wait for the condition with a deadline, never a fixed `Thread.sleep`.
- A flaky test is a bug: quarantine, a ticket with an owner and a hunt for the usual causes.

## ideia.md

```md
# The mystery customer
- `embeddedServer(Netty, port = 0) { ... }.start()` starts the app on a free port; `server.engine.resolvedConnectors()` says which.
- An HTTP client makes the request: check status, the `Location` header and the body.
- `testApplication` opens no port: its client hands the request straight to the app.
- Few of them, only critical flows. The cousin is the smoke test, in the real environment, after the deploy.
- An asynchronous effect (queue, Kafka) has no set time: a fixed wait is sometimes short, sometimes wasteful. Wait for the condition, with a ceiling.
- `runBlocking` runs a coroutine on the real clock, and `withTimeout` gives it a deadline.
- `runTest` (kotlinx-coroutines-test) uses virtual time: a `delay` there does not wait for the clock.
- A flaky test is a bug, not bad luck: rerun teaches the team to ignore red. Take it out of the blocking pipeline (`@Disabled("ticket 42")`), give it an owner and find the cause: shared state, real clock, sleep.
```

```notes
4 = "In a test that only uses `testApplication`, an ordinary HTTP client on localhost:8080 finds no server: nobody is listening."
```

```panel
kind = "flow"
title = "The OrdersApiTest flow"
steps = [
  "POST /orders",
  "201",
  "GET /orders/{id}",
  "200",
]
```

## armadilha.kt

{{quiz:c4-trap-5}}

## incidente-lista.log

{{quiz:c4-incident-5}}

# End to end without a flaky test {track=c-cpp}

- End to end starts the real server on a free port and calls it with a real client: one test per critical flow.
- Calling the handler function directly starts no server.
- For anything asynchronous, I wait for the condition with a deadline, never a fixed sleep.
- A flaky test is a bug: quarantine, a ticket with an owner, and a hunt for the usual causes.

## ideia.md

```md
# The mystery shopper
- `bind_to_any_port` takes a free port and returns it (cpp-httplib).
- `listen_after_bind` blocks: the test runs it on a `std::jthread`.
- `wait_until_ready` holds the test until the server accepts.
- `server.stop()` is what makes `listen_after_bind` return.
- `std::chrono::steady_clock` never goes back: use it for deadlines.
- What two threads touch needs a `std::atomic` or a mutex.
- Few, only critical flows. The cousin is the smoke test, in the real environment, after the deploy.
- An asynchronous effect (queue, Kafka) has no exact time: poll the condition, with a ceiling.
- A flaky test is not bad luck: rerun teaches the team to ignore red. Take it out of the blocking pipeline (`doctest::skip()` with the ticket), give it an owner and find the cause: shared state, real clock, sleep.
```

```notes
8 = "Each one is expensive: it starts the whole server and goes through the network."
```

```panel
kind = "flow"
title = "The order API test"
steps = [
  "POST /orders",
  "201",
  "GET /orders/{id}",
  "200",
]
```

## armadilha.cpp

{{quiz:c4-trap-6}}

## incidente-servidor.log

{{quiz:c4-incident-6}}

# The consumer writes the contract

- The consumer's test runs against a stand-in for the provider; the request it expects and the response it declares it needs go into a file: that is the contract.
- The provider's build replays each recorded request against its real code and compares the answers.
- A matcher says how strict the comparison is: the exact value, or only the type.

## ideia.md

```md
# What goes into the file
- **Interaction**: one request and the response the consumer needs.
- List only the fields your code reads: whatever else the provider sends is accepted.
- **Matcher**: "any number" or "exactly 3", field by field.
- **Provider state** ("given a quote exists"): names the data the provider sets up before replaying that request.
- The contract checks what the consumer relies on. Whether the price is calculated right is for the provider's own tests.
```

## Matchers.java

```java
import java.util.*;

public class Matchers {
    static List<String> broken(Map<String, Object> want,
            Map<String, Object> got, boolean byType) {
        var out = new ArrayList<String>();
        for (var e : want.entrySet()) {
            Object g = got.get(e.getKey());
            boolean ok = byType
                ? g != null && g.getClass()
                    == e.getValue().getClass()
                : e.getValue().equals(g);
            if (!ok) out.add(e.getKey());
        }
        return out;
    }

    public static void main(String[] args) {
        var want = new LinkedHashMap<String, Object>();
        want.put("price", 12.5);
        want.put("days", 3);
        Map<String, Object> dearer = Map.of(
            "price", 19.9, "days", 3, "carrier", "Sul");
        Map<String, Object> renamed = Map.of(
            "price", 12.5, "eta", 3);
        for (boolean byType : new boolean[] {false, true}) {
            System.out.println("byType=" + byType);
            System.out.println("  dearer: "
                + broken(want, dearer, byType));
            System.out.println("  renamed: "
                + broken(want, renamed, byType));
        }
    }
}
```

```output
byType=false
  dearer: [price]
  renamed: [days]
byType=true
  dearer: []
  renamed: [days]
```

```notes
7 = "The loop walks the consumer's fields: `carrier`, which it never reads, is not looked at."
12 = "Exact comparison turns a normal price change into a red build."
```

```kotlin name=matchers.kt
fun broken(want: Map<String, Any>,
        got: Map<String, Any>, byType: Boolean): List<String> =
    want.entries.filter { (field, expected) ->
        val g = got[field]
        val ok = if (byType)
            g != null && g::class == expected::class
        else expected == g
        !ok
    }.map { it.key }

fun main() {
    val want = mapOf<String, Any>("price" to 12.5, "days" to 3)
    val dearer = mapOf<String, Any>(
        "price" to 19.9, "days" to 3, "carrier" to "Sul")
    val renamed = mapOf<String, Any>(
        "price" to 12.5, "eta" to 3)
    for (byType in listOf(false, true)) {
        println("byType=$byType")
        println("  dearer: ${broken(want, dearer, byType)}")
        println("  renamed: ${broken(want, renamed, byType)}")
    }
}
```

```output
byType=false
  dearer: [price]
  renamed: [days]
byType=true
  dearer: []
  renamed: [days]
```

```notes
3 = "The filter walks the consumer's fields: `carrier`, which it never reads, is not looked at."
7 = "Exact comparison turns a normal price change into a red build."
```

```python name=matchers.py
def broken(want: dict, got: dict, by_type: bool) -> list[str]:
    out = []
    for field, example in want.items():
        value = got.get(field)
        ok = (type(value) is type(example) if by_type
              else value == example)
        if not ok:
            out.append(field)
    return out


want = {"price": 12.5, "days": 3}
dearer = {"price": 19.9, "days": 3, "carrier": "Sul"}
renamed = {"price": 12.5, "eta": 3}
for by_type in (False, True):
    print(f"by_type={by_type}")
    print("  dearer:", broken(want, dearer, by_type))
    print("  renamed:", broken(want, renamed, by_type))
```

```output
by_type=False
  dearer: ['price']
  renamed: ['days']
by_type=True
  dearer: []
  renamed: ['days']
```

```notes
3 = "The loop walks the consumer's fields: `carrier`, which it never reads, is not looked at."
6 = "Exact comparison turns a normal price change into a red build."
```

```go name=matchers.go
package main

import (
	"fmt"
	"reflect"
)

type field struct {
	name  string
	value any
}

func broken(want []field, got map[string]any, byType bool) []string {
	var out []string
	for _, f := range want {
		g := got[f.name]
		ok := g == f.value
		if byType {
			ok = reflect.TypeOf(g) == reflect.TypeOf(f.value)
		}
		if !ok {
			out = append(out, f.name)
		}
	}
	return out
}

func main() {
	want := []field{{"price", 12.5}, {"days", 3}}
	dearer := map[string]any{
		"price": 19.9, "days": 3, "carrier": "Sul"}
	renamed := map[string]any{"price": 12.5, "eta": 3}
	for _, byType := range []bool{false, true} {
		fmt.Printf("byType=%t\n", byType)
		fmt.Println("  dearer:", broken(want, dearer, byType))
		fmt.Println("  renamed:", broken(want, renamed, byType))
	}
}
```

```output
byType=false
  dearer: [price]
  renamed: [days]
byType=true
  dearer: []
  renamed: [days]
```

```notes
15 = "The loop walks the consumer's fields: `carrier`, which it never reads, is not looked at."
17 = "Exact comparison turns a normal price change into a red build."
```

```typescript name=matchers.ts
type Fields = Record<string, unknown>;

function broken(want: Fields, got: Fields, byType: boolean) {
  const out: string[] = [];
  for (const [field, example] of Object.entries(want)) {
    const value = got[field];
    const ok = byType
      ? typeof value === typeof example
      : value === example;
    if (!ok) out.push(field);
  }
  return out;
}

const want = { price: 12.5, days: 3 };
const dearer = { price: 19.9, days: 3, carrier: "Sul" };
const renamed = { price: 12.5, eta: 3 };
for (const byType of [false, true]) {
  console.log(`byType=${byType}`);
  console.log("  dearer:", broken(want, dearer, byType));
  console.log("  renamed:", broken(want, renamed, byType));
}
```

```output
byType=false
  dearer: [ 'price' ]
  renamed: [ 'days' ]
byType=true
  dearer: []
  renamed: [ 'days' ]
```

```notes
5 = "The loop walks the consumer's fields: `carrier`, which it never reads, is not looked at."
9 = "Exact comparison turns a normal price change into a red build."
```

```cpp name=matchers.cpp
#include <map>
#include <print>
#include <string>
#include <utility>
#include <variant>
#include <vector>

using Value = std::variant<int, double, std::string>;
using Fields = std::map<std::string, Value>;

std::vector<std::string> broken(const Fields& want, const Fields& got, bool by_type) {
    std::vector<std::string> out;
    for (const auto& [key, expected] : want) {
        auto it = got.find(key);
        bool ok = it != got.end() &&
                  (by_type ? it->second.index() == expected.index() : it->second == expected);
        if (!ok)
            out.push_back(key);
    }
    return out;
}

int main() {
    Fields want{{"price", 12.5}, {"days", 3}};
    Fields dearer{{"price", 19.9}, {"days", 3}, {"carrier", "Sul"}};
    Fields renamed{{"price", 12.5}, {"eta", 3}};
    for (bool by_type : {false, true}) {
        std::println("by_type={}", by_type);
        std::println("  dearer: {::}", broken(want, dearer, by_type));
        std::println("  renamed: {::}", broken(want, renamed, by_type));
    }
}
```

```output
by_type=false
  dearer: [price]
  renamed: [days]
by_type=true
  dearer: []
  renamed: [days]
```

```notes
13 = "The loop walks the consumer's fields: `carrier`, which it never reads, is not looked at."
16 = "Exact comparison turns a normal price change into a red build."
```

## incidente-contrato.log

{{quiz:c5-incident-2}}

# Verified before it ships

- A broker (the Pact Broker, for Pact) keeps every contract and verification result under the app version that produced it.
- Before a deploy I ask it whether this version was verified with the versions running in that environment.
- After the deploy I record it, so the next answer is about what is really there.

## ideia.md

```md
# The matrix of versions
- The consumer's build **publishes** the contract; the provider's build **verifies** it and publishes the result.
- The broker's **matrix**: consumer version × provider version, passed or failed.
- **can-i-deploy**: looks up the partners' versions recorded in the target environment and answers yes or no.
- **record-deployment**: tells the broker what now runs there.
- Messages work the same way: the consumer lists the event fields it reads, and the provider verifies the code that builds the event, with no Kafka running.
```

```panel
kind = "flow"
title = "One change, two pipelines"
steps = [
  "publish the contract",
  "provider verifies",
  "can-i-deploy",
  "deploy",
  "record the deployment",
]
```

## armadilha-pipeline.yaml

{{quiz:c6-trap-1}}

# Going deeper: what the interviewer digs into

- Slow suite: I count how often the app starts for the tests (in Spring, each combination of @MockitoBean, property or profile is a new context).
- A real server (in Spring, RANDOM_PORT) writes in another thread and transaction: the test's rollback doesn't reach it, so I clean up separately.
- Between two teams, a contract test catches the API break before the merge.

## incidente-suite.log

{{quiz:c5-incident-1}}

## contratos.md

```md
# Contract between services
End to end between services catches the break late, slowly and noisily.
A contract test splits it into two halves that run alone in seconds.
- **Pact**: the consumer runs against a simulated server and records what it uses; the provider's build replays it against the real code.
- **Spring Cloud Contract**: the contract lives in the provider's repository (proposed by the consumer in a **PR**, Pull Request); it generates the provider's tests and publishes stubs.
```

```panel
kind = "table"
header = ["", "Pact", "Spring Cloud Contract"]
rows = [
  ["Where the contract lives", "generated by the consumer", "in the provider's repository"],
  ["Who writes it", "the consumer, from what it uses", "the provider, at the consumer's request"],
  ["What the other side receives", "the provider replays the requests", "provider tests and stubs for the consumer"],
]
```
