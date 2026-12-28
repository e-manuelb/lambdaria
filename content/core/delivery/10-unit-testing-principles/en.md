+++
title = "Principles of unit testing"
npc = "Master Zuleica Aferição"
hello = [
  "A scale that lies, I seal. A scale that breaks whenever somebody changes the box, I seal that one too.",
  "A test is the code's scale: it must flag the wrong weight and never complain about the box.",
]
after = "Behavior on the scale, details left out. Doubles at the frontier, the real thing everywhere else."

[techniques.resist-refactoring]
name = "Resistance to refactoring is not traded"
desc = "Protection and speed are balanced against each other, test by test. Resistance to refactoring is not: a test either raises false alarms or it does not, and it should not."

[techniques.assert-observable-behavior]
name = "Assert what the client sees"
desc = "A test checks the result or the state a client of the code can observe, through the door the client uses, never the steps the code takes inside."

[techniques.mock-the-unmanaged-edge]
name = "Mock only the unmanaged edge"
desc = "A mock stands in for a dependency whose effects other systems see, at the edge of the application. A database only the application uses stays real."

[techniques.functional-core]
name = "Functional core, thin shell"
desc = "Decisions live in pure code tested by its output; a thin shell reads, calls the core and writes. The shell gets a few integration tests and no rule."

[techniques.schema-from-migrations]
name = "Test schema from the migrations"
desc = "The integration test builds its database by running the same migrations as production, never from the model or a hand-made script."

[[further_reading]]
title = "Unit Testing Principles, Practices, and Patterns"
author = "Vladimir Khorikov"
chapter = "chapters 4-7 and 11"
+++

# Four marks on the scale

- A good test has four properties: protection against regressions, resistance to refactoring, fast feedback and maintainability.
- Think of them as a product: a test that scores zero on one is worth nothing, however good the others are.
- Protection and speed are balanced test by test. Resistance to refactoring is never given up.
- This goes deeper than the testing master, which sorted tests by layer.

## idea.md

```md
# Four marks on the scale
- **Protection against regressions**: how much code the test runs, and how much that code matters. A bug it would catch.
- **Resistance to refactoring**: the test stays green when the behavior is the same and only the shape of the code changed. A red there is a **false positive**.
- **Fast feedback**: how soon the answer comes.
- **Maintainability**: how easy the test is to read, and to run: few lines, few outside processes to start.
- A **false negative** is a green with a bug in it (protection). A false positive is a red with no bug (resistance).
- Protection and speed pull against each other: an end to end test protects the most and answers last.
- Resistance is a matter of what the test is tied to, not of how big it is. Every false alarm teaches the team to distrust red, so it is never traded.
```

```panel
kind = "table"
title = "Which mark is missing"
header = ["Kind of test", "Protection", "Resistance", "Feedback"]
rows = [
  ["End to end", "high", "high", "slow"],
  ["Test of a getter", "low", "high", "fast"],
  ["Test tied to internals", "high", "low", "fast"],
]
```

## incident-pipeline.log

{{quiz:c1-incident-1}}

# What the client sees

- Observable behavior is a public operation or state that helps a client reach one of its goals. Everything else is an implementation detail.
- A test tied to a detail is brittle: it goes red after a refactoring that changed no behavior.
- I test through the door a client uses.
- A private method is covered through the public behavior that needs it.

## idea.md

```md
# What the client sees
- **Observable behavior**: a public operation, or a state, that helps a client reach one of its goals. Everything else is an **implementation detail**.
- A test tied to a detail is **brittle**: it turns red when the code is rewritten and the behavior is not.
- Test through the same door a client uses. Do not read private fields, do not call private methods, do not count how many times an inner helper ran.
- A **leaky** API makes the client run the steps in order, such as `setDiscount` and then `recalculate`. Make one operation that keeps the rule inside, and the test calls what the client calls.
- A private method is covered through the public behavior that uses it. If it seems to need tests of its own, it holds a rule worth its own class with a public API.
```

## Fragile.java

```java
import java.util.*;

public class Fragile {
    interface Cart {
        void add(String sku, int cents);
        int total();
        int recalcs();
    }

    // version 1: keeps the list and counts its own recalculations
    static class CartV1 implements Cart {
        List<Integer> prices = new ArrayList<>();
        int recalcs = 0;
        public void add(String sku, int cents) {
            prices.add(cents);
            recalcs++;
        }
        public int total() {
            int t = 0;
            for (int p : prices) t += p;
            return t;
        }
        public int recalcs() { return recalcs; }
    }

    // version 2: refactored to a running sum; same behavior
    static class CartV2 implements Cart {
        int sum = 0;
        public void add(String sku, int cents) { sum += cents; }
        public int total() { return sum; }
        public int recalcs() { return 0; }
    }

    static void same(Object expected, Object v) {
        if (!Objects.equals(expected, v))
            throw new AssertionError("expected "
                + expected + ", got " + v);
    }
    static String run(Runnable r) {
        try {
            r.run();
            return "ok";
        } catch (AssertionError e) {
            return "FAIL: " + e.getMessage();
        }
    }
    static void check(String label, Cart c) {
        c.add("tea", 300);
        c.add("jam", 200);
        // observable: what the client of the cart sees
        String behavior = run(() -> same(500, c.total()));
        // internal: how many times the code recalculated
        String internals = run(() -> same(2, c.recalcs()));
        System.out.println(label + " behavior: " + behavior);
        System.out.println(label + " internals: " + internals);
    }

    public static void main(String[] a) {
        check("v1", new CartV1());
        check("v2", new CartV2());
    }
}
```

```output
v1 behavior: ok
v1 internals: ok
v2 behavior: ok
v2 internals: FAIL: expected 2, got 0
```

```notes
51 = "Both versions give 500: the client sees the same thing."
53 = "Version 2 never recalculates, and nobody outside could tell. The test could."
```

```python name=fragile.py
from collections.abc import Callable
from typing import Protocol


class Cart(Protocol):
    def add(self, sku: str, cents: int) -> None: ...
    def total(self) -> int: ...
    def recalcs(self) -> int: ...


# version 1: keeps the list and counts its own recalculations
class CartV1:
    def __init__(self) -> None:
        self.prices: list[int] = []
        self.count = 0

    def add(self, sku: str, cents: int) -> None:
        self.prices.append(cents)
        self.count += 1

    def total(self) -> int:
        return sum(self.prices)

    def recalcs(self) -> int:
        return self.count


# version 2: refactored to a running sum; same behavior
class CartV2:
    def __init__(self) -> None:
        self.running = 0

    def add(self, sku: str, cents: int) -> None:
        self.running += cents

    def total(self) -> int:
        return self.running

    def recalcs(self) -> int:
        return 0


def same(expected: object, actual: object) -> None:
    assert actual == expected, f"expected {expected}, got {actual}"


def run(test: Callable[[], None]) -> str:
    try:
        test()
        return "ok"
    except AssertionError as error:
        return f"FAIL: {error}"


def check(label: str, cart: Cart) -> None:
    cart.add("tea", 300)
    cart.add("jam", 200)
    # observable: what the client of the cart sees
    behavior = run(lambda: same(500, cart.total()))
    # internal: how many times the code recalculated
    internals = run(lambda: same(2, cart.recalcs()))
    print(f"{label} behavior: {behavior}")
    print(f"{label} internals: {internals}")


check("v1", CartV1())
check("v2", CartV2())
```

```output
v1 behavior: ok
v1 internals: ok
v2 behavior: ok
v2 internals: FAIL: expected 2, got 0
```

```notes
59 = "Both versions give 500: the client sees the same thing."
61 = "Version 2 never recalculates, and nobody outside could tell. The test could."
```

```go name=fragile_test.go
package cart

import "testing"

type cart interface {
	Add(cents int)
	Total() int
	Recalcs() int
}

// version 1: keeps the list and counts its own recalculations
type listCart struct {
	prices  []int
	recalcs int
}

func (c *listCart) Add(cents int) {
	c.prices = append(c.prices, cents)
	c.recalcs++
}

func (c *listCart) Total() int {
	total := 0
	for _, p := range c.prices {
		total += p
	}
	return total
}

func (c *listCart) Recalcs() int { return c.recalcs }

// version 2: refactored to a running sum; same behavior
type sumCart struct{ sum int }

func (c *sumCart) Add(cents int) { c.sum += cents }
func (c *sumCart) Total() int    { return c.sum }
func (c *sumCart) Recalcs() int  { return 0 }

func check(t *testing.T, c cart) {
	c.Add(300) // tea
	c.Add(200) // jam
	// observable: what the client of the cart sees
	t.Run("behavior", func(t *testing.T) {
		if got := c.Total(); got != 500 {
			t.Errorf("total = %d, want 500", got)
		}
	})
	// internal: how many times the code recalculated
	t.Run("internals", func(t *testing.T) {
		if got := c.Recalcs(); got != 2 {
			t.Errorf("recalcs = %d, want 2", got)
		}
	})
}

func TestV1(t *testing.T) { check(t, &listCart{}) }
func TestV2(t *testing.T) { check(t, &sumCart{}) }
```

```output
=== RUN   TestV1
=== RUN   TestV1/behavior
=== RUN   TestV1/internals
--- PASS: TestV1 (0.00s)
    --- PASS: TestV1/behavior (0.00s)
    --- PASS: TestV1/internals (0.00s)
=== RUN   TestV2
=== RUN   TestV2/behavior
=== RUN   TestV2/internals
    fragile_test.go:51: recalcs = 0, want 2
--- FAIL: TestV2 (0.00s)
    --- PASS: TestV2/behavior (0.00s)
    --- FAIL: TestV2/internals (0.00s)
FAIL
FAIL	command-line-arguments	0.112s
FAIL
```

```notes
44 = "Both versions give 500: the client sees the same thing."
50 = "Version 2 never recalculates, and nobody outside could tell. The test could."
```

```typescript name=fragile.ts
import assert, { AssertionError } from "node:assert/strict";

type Cart = {
  add(sku: string, cents: number): void;
  total(): number;
  recalcs(): number;
};

// version 1: keeps the list and counts its own recalculations
function listCart(): Cart {
  const prices: number[] = [];
  let count = 0;
  return {
    add(sku, cents) {
      prices.push(cents);
      count++;
    },
    total: () => prices.reduce((sum, price) => sum + price, 0),
    recalcs: () => count,
  };
}

// version 2: refactored to a running sum; same behavior
function sumCart(): Cart {
  let running = 0;
  return {
    add(sku, cents) {
      running += cents;
    },
    total: () => running,
    recalcs: () => 0,
  };
}

function same(expected: number, actual: number): void {
  assert.ok(actual === expected,
    `expected ${expected}, got ${actual}`);
}

function run(test: () => void): string {
  try {
    test();
    return "ok";
  } catch (error) {
    if (!(error instanceof AssertionError)) throw error;
    return `FAIL: ${error.message}`;
  }
}

function check(label: string, cart: Cart): void {
  cart.add("tea", 300);
  cart.add("jam", 200);
  // observable: what the client of the cart sees
  const behavior = run(() => same(500, cart.total()));
  // internal: how many times the code recalculated
  const internals = run(() => same(2, cart.recalcs()));
  console.log(`${label} behavior: ${behavior}`);
  console.log(`${label} internals: ${internals}`);
}

check("v1", listCart());
check("v2", sumCart());
```

```output
v1 behavior: ok
v1 internals: ok
v2 behavior: ok
v2 internals: FAIL: expected 2, got 0
```

```notes
54 = "Both versions give 500: the client sees the same thing."
56 = "Version 2 never recalculates, and nobody outside could tell. The test could."
```

```kotlin name=fragile.kt
interface Cart {
    fun add(sku: String, cents: Int)
    val total: Int
    val recalcs: Int
}

// version 1: keeps the list and counts its own recalculations
class CartV1 : Cart {
    private val prices = mutableListOf<Int>()

    override var recalcs = 0
        private set

    override fun add(sku: String, cents: Int) {
        prices += cents
        recalcs++
    }

    override val total get() = prices.sum()
}

// version 2: refactored to a running sum; same behavior
class CartV2 : Cart {
    override var total = 0
        private set

    override val recalcs = 0

    override fun add(sku: String, cents: Int) {
        total += cents
    }
}

fun same(expected: Int, actual: Int) {
    if (actual != expected) {
        throw AssertionError("expected $expected, got $actual")
    }
}

fun attempt(test: () -> Unit): String = try {
    test()
    "ok"
} catch (e: AssertionError) {
    "FAIL: ${e.message}"
}

fun check(label: String, cart: Cart) {
    cart.add("tea", 300)
    cart.add("jam", 200)
    // observable: what the client of the cart sees
    val behavior = attempt { same(500, cart.total) }
    // internal: how many times the code recalculated
    val internals = attempt { same(2, cart.recalcs) }
    println("$label behavior: $behavior")
    println("$label internals: $internals")
}

fun main() {
    check("v1", CartV1())
    check("v2", CartV2())
}
```

```output
v1 behavior: ok
v1 internals: ok
v2 behavior: ok
v2 internals: FAIL: expected 2, got 0
```

```notes
51 = "Both versions give 500: the client sees the same thing."
53 = "Version 2 never recalculates, and nobody outside could tell. The test could."
```

```csharp name=FragileTests.cs
#:package xunit.v3
using Xunit;

public class CartTests
{
    // observable: what the client of the cart sees
    static void Behaves(ICart cart) =>
        Assert.Equal(500, Filled(cart).Total);

    // internal: how many times the code recalculated
    static void Recalculates(ICart cart) =>
        Assert.Equal(2, Filled(cart).Recalcs);

    static ICart Filled(ICart cart)
    {
        cart.Add("tea", 300);
        cart.Add("jam", 200);
        return cart;
    }

    [Fact]
    public void V1Behavior() => Behaves(new CartV1());

    [Fact]
    public void V1Internals() => Recalculates(new CartV1());

    [Fact]
    public void V2Behavior() => Behaves(new CartV2());

    [Fact]
    public void V2Internals() => Recalculates(new CartV2());
}

interface ICart
{
    void Add(string sku, int cents);
    int Total { get; }
    int Recalcs { get; }
}

// version 1: keeps the list, counts its own recalculations
class CartV1 : ICart
{
    private readonly List<int> prices = [];
    public int Recalcs { get; private set; }
    public int Total => prices.Sum();

    public void Add(string sku, int cents)
    {
        prices.Add(cents);
        Recalcs++;
    }
}

// version 2: refactored to a running sum; same behavior
class CartV2 : ICart
{
    public int Total { get; private set; }
    public int Recalcs => 0;
    public void Add(string sku, int cents) =>
        Total += cents;
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: FragileTests
  Discovered:  FragileTests
  Starting:    FragileTests
    CartTests.V2Internals [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 2
      Actual:   0
      Stack Trace:
        FragileTests.cs(12,0): at CartTests.Recalculates(ICart cart)
        FragileTests.cs(31,0): at CartTests.V2Internals()
  Finished:    FragileTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   FragileTests  Total: 4, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
8 = "Both versions give 500: the client sees the same thing."
59 = "Version 2 never recalculates, and nobody outside could tell. The test could."
```


## trap-internals.java

{{quiz:c2-trap-1}}

## incident-rename.log

{{quiz:c2-incident-1}}

# Doubles and where to put them

- The classical school isolates tests from each other; the London school isolates each class with mocks.
- A stub feeds the code and is never verified. A mock records an outgoing command, and checking it is the test.
- A managed dependency stays real. An unmanaged one is mocked, at the edge.

## idea.md

```md
# Two schools, two kinds of double
- **Classical**: a unit is a unit of behavior. Tests are isolated from each other, so only dependencies shared between tests (a database, a file) are replaced.
- **London**: a unit is a class. Every collaborator except plain values becomes a mock.
- London tests know who calls whom and break when classes are reshaped. Classical tests know the result.
- **Stub**: gives the code its input, an incoming query. Never verified. **Mock**: records an outgoing command, such as a message sent; checking it is the assertion.
- **Managed dependency**: out of process, but only my application sees it, like its own database. Keep it real.
- **Unmanaged dependency**: other systems see the effect, like an SMTP server or a bus. Mock it, only at the edge, checking the exact message: it is a contract others read.
```

## Boundary.java

```java
import java.util.*;

public class Boundary {
    interface Mailer { void send(String to, String body); }
    interface Prices { int of(String sku); }

    // the application's own database: managed, used only by us
    static class Store { List<String> orders = new ArrayList<>(); }

    // the outside world sees these messages: unmanaged
    static class SpyMailer implements Mailer {
        List<String> sent = new ArrayList<>();
        public void send(String to, String body) {
            sent.add(to + "|" + body);
        }
    }

    // a query: the test only feeds it, and must never count it
    static class CountingPrices implements Prices {
        int calls = 0;
        public int of(String sku) { calls++; return 300; }
    }

    static class Checkout {
        Store store; Mailer mailer; Prices prices;
        Checkout(Store s, Mailer m, Prices p) {
            store = s; mailer = m; prices = p;
        }
        int place(String who, String sku, int qty) {
            int total = 0;
            for (int i = 0; i < qty; i++) total += prices.of(sku);
            store.orders.add(who + ":" + total);
            mailer.send(who, "total " + total);
            return total;
        }
    }

    // refactored: asks the price once, however many units
    static class CheckoutV2 extends Checkout {
        CheckoutV2(Store s, Mailer m, Prices p) { super(s, m, p); }
        int place(String who, String sku, int qty) {
            int total = prices.of(sku) * qty;
            store.orders.add(who + ":" + total);
            mailer.send(who, "total " + total);
            return total;
        }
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

    static void suite(String label, boolean refactored) {
        var store = new Store();
        var mail = new SpyMailer();
        var prices = new CountingPrices();
        Checkout c = refactored
            ? new CheckoutV2(store, mail, prices)
            : new Checkout(store, mail, prices);
        c.place("ana", "tea", 2);
        System.out.println(label);
        test("stores the order", () ->
            same(List.of("ana:600"), store.orders));
        test("one e-mail left the system", () ->
            same(List.of("ana|total 600"), mail.sent));
        test("asked the price table 2 times", () ->
            same(2, prices.calls));
    }

    public static void main(String[] a) {
        suite("before the refactoring", false);
        suite("after the refactoring", true);
    }
}
```

```output
before the refactoring
ok    stores the order
ok    one e-mail left the system
ok    asked the price table 2 times
after the refactoring
ok    stores the order
ok    one e-mail left the system
FAIL  asked the price table 2 times: expected 2, got 1
```

```notes
77 = "A refactoring changed how often the table is asked, not what the client gets."
```

```python name=boundary.py
from collections.abc import Callable


# the application's own database: managed, used only by us
class Store:
    def __init__(self) -> None:
        self.orders: list[str] = []


# the outside world sees these messages: unmanaged
class SpyMailer:
    def __init__(self) -> None:
        self.sent: list[tuple[str, str]] = []

    def send(self, to: str, body: str) -> None:
        self.sent.append((to, body))


# a query: the test only feeds it, and must never count it
class CountingPrices:
    def __init__(self) -> None:
        self.calls = 0

    def of(self, sku: str) -> int:
        self.calls += 1
        return 300


class Checkout:
    def __init__(self, store: Store, mailer: SpyMailer,
                 prices: CountingPrices) -> None:
        self.store, self.mailer, self.prices = store, mailer, prices

    def place(self, who: str, sku: str, qty: int) -> int:
        total = 0
        for _ in range(qty):
            total += self.prices.of(sku)
        return self.close(who, total)

    def close(self, who: str, total: int) -> int:
        self.store.orders.append(f"{who}:{total}")
        self.mailer.send(who, f"total {total}")
        return total


# refactored: asks the price once, however many units
class CheckoutV2(Checkout):
    def place(self, who: str, sku: str, qty: int) -> int:
        return self.close(who, self.prices.of(sku) * qty)


def same(expected: object, actual: object) -> None:
    assert actual == expected, f"expected {expected}, got {actual}"


def test(name: str, check: Callable[[], None]) -> None:
    try:
        check()
        print(f"ok    {name}")
    except AssertionError as error:
        print(f"FAIL  {name}: {error}")


def suite(label: str, kind: type[Checkout]) -> None:
    store, mail, prices = Store(), SpyMailer(), CountingPrices()
    kind(store, mail, prices).place("ana", "tea", 2)
    print(label)
    test("stores the order", lambda: same(["ana:600"], store.orders))
    test("one e-mail left the system",
         lambda: same([("ana", "total 600")], mail.sent))
    test("asked the price table 2 times",
         lambda: same(2, prices.calls))


suite("before the refactoring", Checkout)
suite("after the refactoring", CheckoutV2)
```

```output
before the refactoring
ok    stores the order
ok    one e-mail left the system
ok    asked the price table 2 times
after the refactoring
ok    stores the order
ok    one e-mail left the system
FAIL  asked the price table 2 times: expected 2, got 1
```

```notes
71 = "A refactoring changed how often the table is asked, not what the client gets."
```

```go name=boundary_test.go
package shop

import (
	"fmt"
	"slices"
	"testing"
)

// the application's own database: managed, used only by us
type store struct{ orders []string }

// the outside world sees these messages: unmanaged
type spyMailer struct{ sent []string }

func (m *spyMailer) Send(to, body string) {
	m.sent = append(m.sent, to+"|"+body)
}

// a query: the test only feeds it, and must never count it
type countingPrices struct{ calls int }

func (p *countingPrices) Of(sku string) int {
	p.calls++
	return 300
}

type checkout struct {
	store  *store
	mailer *spyMailer
	prices *countingPrices
}

func (c checkout) place(who, sku string, qty int) {
	total := 0
	for range qty {
		total += c.prices.Of(sku)
	}
	c.close(who, total)
}

// refactored: asks the price once, however many units
func (c checkout) placeOnce(who, sku string, qty int) {
	c.close(who, c.prices.Of(sku)*qty)
}

func (c checkout) close(who string, total int) {
	c.store.orders = append(c.store.orders, fmt.Sprintf("%s:%d", who, total))
	c.mailer.Send(who, fmt.Sprintf("total %d", total))
}

func suite(t *testing.T, place func(checkout, string, string, int)) {
	db, mail, prices := &store{}, &spyMailer{}, &countingPrices{}
	place(checkout{db, mail, prices}, "ana", "tea", 2)
	t.Run("stores the order", func(t *testing.T) {
		if !slices.Equal(db.orders, []string{"ana:600"}) {
			t.Errorf("orders = %q", db.orders)
		}
	})
	t.Run("one e-mail left the system", func(t *testing.T) {
		if !slices.Equal(mail.sent, []string{"ana|total 600"}) {
			t.Errorf("sent = %q", mail.sent)
		}
	})
	t.Run("asked the price table 2 times", func(t *testing.T) {
		if prices.calls != 2 {
			t.Errorf("calls = %d, want 2", prices.calls)
		}
	})
}

func TestBefore(t *testing.T) { suite(t, checkout.place) }
func TestAfter(t *testing.T)  { suite(t, checkout.placeOnce) }
```

```output
=== RUN   TestBefore
=== RUN   TestBefore/stores_the_order
=== RUN   TestBefore/one_e-mail_left_the_system
=== RUN   TestBefore/asked_the_price_table_2_times
--- PASS: TestBefore (0.00s)
    --- PASS: TestBefore/stores_the_order (0.00s)
    --- PASS: TestBefore/one_e-mail_left_the_system (0.00s)
    --- PASS: TestBefore/asked_the_price_table_2_times (0.00s)
=== RUN   TestAfter
=== RUN   TestAfter/stores_the_order
=== RUN   TestAfter/one_e-mail_left_the_system
=== RUN   TestAfter/asked_the_price_table_2_times
    boundary_test.go:66: calls = 1, want 2
--- FAIL: TestAfter (0.00s)
    --- PASS: TestAfter/stores_the_order (0.00s)
    --- PASS: TestAfter/one_e-mail_left_the_system (0.00s)
    --- FAIL: TestAfter/asked_the_price_table_2_times (0.00s)
FAIL
FAIL	command-line-arguments	0.066s
FAIL
```

```notes
65 = "A refactoring changed how often the table is asked, not what the client gets."
```

```typescript name=boundary.ts
import assert, { AssertionError } from "node:assert/strict";

// the application's own database: managed, used only by us
type Store = { orders: string[] };

// the outside world sees these messages: unmanaged
function spyMailer() {
  const sent: string[] = [];
  return {
    sent,
    send(to: string, body: string) {
      sent.push(`${to}|${body}`);
    },
  };
}

// a query: the test only feeds it, and must never count it
function countingPrices() {
  const prices = {
    calls: 0,
    of(sku: string) {
      prices.calls++;
      return 300;
    },
  };
  return prices;
}

type Shop = {
  store: Store;
  mailer: ReturnType<typeof spyMailer>;
  prices: ReturnType<typeof countingPrices>;
};

function close(shop: Shop, who: string, total: number): void {
  shop.store.orders.push(`${who}:${total}`);
  shop.mailer.send(who, `total ${total}`);
}

function place(shop: Shop, who: string, sku: string, qty: number) {
  let total = 0;
  for (let i = 0; i < qty; i++) total += shop.prices.of(sku);
  close(shop, who, total);
}

// refactored: asks the price once, however many units
function placeOnce(shop: Shop, who: string, sku: string, qty: number) {
  close(shop, who, shop.prices.of(sku) * qty);
}

function test(name: string, check: () => void): void {
  try {
    check();
    console.log(`ok    ${name}`);
  } catch (error) {
    if (!(error instanceof AssertionError)) throw error;
    console.log(`FAIL  ${name}: ${error.message}`);
  }
}

function suite(label: string, order: typeof place): void {
  const store: Store = { orders: [] };
  const mailer = spyMailer();
  const prices = countingPrices();
  order({ store, mailer, prices }, "ana", "tea", 2);
  console.log(label);
  test("stores the order", () =>
    assert.deepEqual(store.orders, ["ana:600"]));
  test("one e-mail left the system", () =>
    assert.deepEqual(mailer.sent, ["ana|total 600"]));
  test("asked the price table 2 times", () =>
    assert.ok(prices.calls === 2,
      `expected 2, got ${prices.calls}`));
}

suite("before the refactoring", place);
suite("after the refactoring", placeOnce);
```

```output
before the refactoring
ok    stores the order
ok    one e-mail left the system
ok    asked the price table 2 times
after the refactoring
ok    stores the order
ok    one e-mail left the system
FAIL  asked the price table 2 times: expected 2, got 1
```

```notes
71 = "A refactoring changed how often the table is asked, not what the client gets."
```

```kotlin name=boundary.kt
fun interface Mailer {
    fun send(to: String, body: String)
}

// the application's own database: managed, used only by us
class Store {
    val orders = mutableListOf<String>()
}

// the outside world sees these messages: unmanaged
class SpyMailer : Mailer {
    val sent = mutableListOf<Pair<String, String>>()

    override fun send(to: String, body: String) {
        sent += to to body
    }
}

// a query: the test only feeds it, and must never count it
class CountingPrices {
    var calls = 0
        private set

    fun of(sku: String): Int {
        calls++
        return 300
    }
}

open class Checkout(
    private val store: Store,
    private val mailer: Mailer,
    protected val prices: CountingPrices,
) {
    open fun place(who: String, sku: String, qty: Int): Int =
        close(who, (1..qty).sumOf { prices.of(sku) })

    protected fun close(who: String, total: Int): Int {
        store.orders += "$who:$total"
        mailer.send(who, "total $total")
        return total
    }
}

// refactored: asks the price once, however many units
class CheckoutV2(store: Store, mailer: Mailer, prices: CountingPrices) :
    Checkout(store, mailer, prices) {
    override fun place(who: String, sku: String, qty: Int): Int =
        close(who, prices.of(sku) * qty)
}

fun same(expected: Any, actual: Any) {
    if (actual != expected) {
        throw AssertionError("expected $expected, got $actual")
    }
}

fun test(name: String, check: () -> Unit) {
    try {
        check()
        println("ok    $name")
    } catch (e: AssertionError) {
        println("FAIL  $name: ${e.message}")
    }
}

fun suite(label: String, refactored: Boolean) {
    val store = Store()
    val mail = SpyMailer()
    val prices = CountingPrices()
    val checkout =
        if (refactored) CheckoutV2(store, mail, prices)
        else Checkout(store, mail, prices)
    checkout.place("ana", "tea", 2)
    println(label)
    test("stores the order") {
        same(listOf("ana:600"), store.orders)
    }
    test("one e-mail left the system") {
        same(listOf("ana" to "total 600"), mail.sent)
    }
    test("asked the price table 2 times") {
        same(2, prices.calls)
    }
}

fun main() {
    suite("before the refactoring", false)
    suite("after the refactoring", true)
}
```

```output
before the refactoring
ok    stores the order
ok    one e-mail left the system
ok    asked the price table 2 times
after the refactoring
ok    stores the order
ok    one e-mail left the system
FAIL  asked the price table 2 times: expected 2, got 1
```

```notes
49 = "A refactoring changed how often the table is asked, not what the client gets."
```

```csharp name=BoundaryTests.cs
#:package xunit.v3
using Xunit;

public abstract class CheckoutTests
{
    private readonly Store store = new();
    private readonly SpyMailer mailer = new();
    private readonly CountingPrices prices = new();

    protected CheckoutTests(bool refactored)
    {
        Checkout checkout = refactored
            ? new CheckoutV2(store, mailer, prices)
            : new Checkout(store, mailer, prices);
        checkout.Place("ana", "tea", 2);
    }

    [Fact]
    public void StoresTheOrder() =>
        Assert.Equal(["ana:600"], store.Orders);

    [Fact]
    public void OneEmailLeftTheSystem() =>
        Assert.Equal([("ana", "total 600")], mailer.Sent);

    [Fact]
    public void AskedThePriceTableTwice() =>
        Assert.Equal(2, prices.Calls);
}

public class BeforeTheRefactoring() : CheckoutTests(false);

public class AfterTheRefactoring() : CheckoutTests(true);

interface IMailer { void Send(string to, string body); }

// the application's own database: managed, used only by us
class Store { public List<string> Orders { get; } = []; }

// the outside world sees these messages: unmanaged
class SpyMailer : IMailer
{
    public List<(string, string)> Sent { get; } = [];
    public void Send(string to, string body) =>
        Sent.Add((to, body));
}

// a query: the test only feeds it, and must never count it
class CountingPrices
{
    public int Calls { get; private set; }
    public int Of(string sku) { Calls++; return 300; }
}

class Checkout(Store store, IMailer mailer,
    CountingPrices prices)
{
    protected CountingPrices Prices => prices;

    public virtual int Place(string who, string sku, int qty) =>
        Close(who, Enumerable.Range(0, qty)
            .Sum(_ => prices.Of(sku)));

    protected int Close(string who, int total)
    {
        store.Orders.Add($"{who}:{total}");
        mailer.Send(who, $"total {total}");
        return total;
    }
}

// refactored: asks the price once, however many units
class CheckoutV2(Store store, IMailer mailer,
    CountingPrices prices)
    : Checkout(store, mailer, prices)
{
    public override int Place(string who, string sku, int qty) =>
        Close(who, Prices.Of(sku) * qty);
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: BoundaryTests
  Discovered:  BoundaryTests
  Starting:    BoundaryTests
    AfterTheRefactoring.AskedThePriceTableTwice [FAIL]
      Assert.Equal() Failure: Values differ
      Expected: 2
      Actual:   1
      Stack Trace:
        BoundaryTests.cs(28,0): at CheckoutTests.AskedThePriceTableTwice()
  Finished:    BoundaryTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   BoundaryTests  Total: 6, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
28 = "The client gets the same as before."
```


## trap-mock-store.java

{{quiz:c3-trap-1}}

## incident-mail.log

{{quiz:c3-incident-1}}

# Output, state, communication, and a core without effects

- Output-based tests check a returned value, state-based ones check the state afterwards, communication-based ones check calls to mocks. I prefer them in that order.
- Output-based tests need pure code: no hidden input or output, no clock, no database.
- Functional core, imperative shell: decisions in a pure core, a thin shell that reads, calls the core and writes.

## idea.md

```md
# Three styles of test
- **Output-based**: input in, value out. Nothing to set up, nothing to look inside.
- **State-based**: act, then check the state of the code or of a real collaborator.
- **Communication-based**: check the calls made to mocks.
- Prefer them in this order. Output-based is the most resistant and the easiest to maintain; communication-based is tied to who calls whom and is kept for the unmanaged edge.
- Output-based tests need **pure** code: the same input always gives the same output, with no hidden input (a clock, a file) and no hidden output (a write).
- **Functional core, imperative shell**: the core decides and returns the decision; the shell reads the data, calls the core and carries the decision out.
- The core gets many unit tests by output. The shell has no rule, so it gets a few integration tests.
- Cost: the shell must hand the core all the data it may need before the decision.
```

```panel
kind = "table"
title = "The three styles"
header = ["Style", "Resistance", "Maintenance", "Needs"]
rows = [
  ["Output", "best", "easiest", "pure code"],
  ["State", "good", "medium", "state others can read"],
  ["Communication", "weakest", "hardest", "a mock"],
]
```

## Shell.java

```java
import java.util.*;

public class Shell {
    // core: pure decision, no database, no clock, no doubles
    static String decide(int stock, int qty, int cap) {
        if (qty > cap) return "reject: over the cap";
        if (qty > stock) return "backorder";
        return "ship";
    }

    // shell: reads, calls the core, writes. No rule lives here.
    static String handle(Map<String, Integer> stock,
                         String sku, int qty) {
        int have = stock.getOrDefault(sku, 0);
        String d = decide(have, qty, 10);
        if (d.equals("ship")) stock.put(sku, have - qty);
        return d;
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
        // output-based: input in, value out, nothing to set up
        test("ships when there is stock", () ->
            same("ship", decide(5, 3, 10)));
        test("backorder past the stock", () ->
            same("backorder", decide(5, 6, 10)));
        test("exactly the stock ships", () ->
            same("ship", decide(5, 5, 10)));
        test("the cap wins over the stock", () ->
            same("reject: over the cap", decide(50, 11, 10)));
        // state-based: one test for the shell, on a real map
        test("shell writes the new stock", () -> {
            var stock = new HashMap<>(Map.of("tea", 5));
            handle(stock, "tea", 3);
            same(2, stock.get("tea"));
        });
    }
}
```

```output
ok    ships when there is stock
ok    backorder past the stock
ok    exactly the stock ships
ok    the cap wins over the stock
ok    shell writes the new stock
```

```notes
6 = "The cap is checked first: with 50 in stock, 11 units still go no further."
```

```python name=shell.py
from collections.abc import Callable


# core: pure decision, no database, no clock, no doubles
def decide(stock: int, qty: int, cap: int) -> str:
    if qty > cap:
        return "reject: over the cap"
    if qty > stock:
        return "backorder"
    return "ship"


# shell: reads, calls the core, writes. No rule lives here.
def handle(stock: dict[str, int], sku: str, qty: int) -> str:
    have = stock.get(sku, 0)
    decision = decide(have, qty, cap=10)
    if decision == "ship":
        stock[sku] = have - qty
    return decision


def same(expected: object, actual: object) -> None:
    assert actual == expected, f"expected {expected}, got {actual}"


def test(name: str, check: Callable[[], None]) -> None:
    try:
        check()
        print(f"ok    {name}")
    except AssertionError as error:
        print(f"FAIL  {name}: {error}")


def shell_writes() -> None:
    stock = {"tea": 5}
    handle(stock, "tea", 3)
    same(2, stock["tea"])


# output-based: input in, value out, nothing to set up
test("ships when there is stock",
     lambda: same("ship", decide(5, 3, 10)))
test("backorder past the stock",
     lambda: same("backorder", decide(5, 6, 10)))
test("exactly the stock ships",
     lambda: same("ship", decide(5, 5, 10)))
test("the cap wins over the stock",
     lambda: same("reject: over the cap", decide(50, 11, 10)))
# state-based: one test for the shell, on a real dict
test("shell writes the new stock", shell_writes)
```

```output
ok    ships when there is stock
ok    backorder past the stock
ok    exactly the stock ships
ok    the cap wins over the stock
ok    shell writes the new stock
```

```notes
6 = "The cap is checked first: with 50 in stock, 11 units still go no further."
```

```go name=shell_test.go
package shell

import "testing"

// core: pure decision, no database, no clock, no doubles
func decide(stock, qty, limit int) string {
	switch {
	case qty > limit:
		return "reject: over the cap"
	case qty > stock:
		return "backorder"
	}
	return "ship"
}

// shell: reads, calls the core, writes. No rule lives here.
func handle(stock map[string]int, sku string, qty int) string {
	have := stock[sku]
	decision := decide(have, qty, 10)
	if decision == "ship" {
		stock[sku] = have - qty
	}
	return decision
}

// output-based: input in, value out, nothing to set up
func TestDecide(t *testing.T) {
	cases := []struct {
		name       string
		stock, qty int
		want       string
	}{
		{"ships when there is stock", 5, 3, "ship"},
		{"backorder past the stock", 5, 6, "backorder"},
		{"exactly the stock ships", 5, 5, "ship"},
		{"the cap wins over the stock", 50, 11, "reject: over the cap"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if got := decide(c.stock, c.qty, 10); got != c.want {
				t.Errorf("got %q, want %q", got, c.want)
			}
		})
	}
}

// state-based: one test for the shell, on a real map
func TestShellWritesStock(t *testing.T) {
	stock := map[string]int{"tea": 5}
	handle(stock, "tea", 3)
	if stock["tea"] != 2 {
		t.Errorf("stock = %d, want 2", stock["tea"])
	}
}
```

```output
=== RUN   TestDecide
=== RUN   TestDecide/ships_when_there_is_stock
=== RUN   TestDecide/backorder_past_the_stock
=== RUN   TestDecide/exactly_the_stock_ships
=== RUN   TestDecide/the_cap_wins_over_the_stock
--- PASS: TestDecide (0.00s)
    --- PASS: TestDecide/ships_when_there_is_stock (0.00s)
    --- PASS: TestDecide/backorder_past_the_stock (0.00s)
    --- PASS: TestDecide/exactly_the_stock_ships (0.00s)
    --- PASS: TestDecide/the_cap_wins_over_the_stock (0.00s)
=== RUN   TestShellWritesStock
--- PASS: TestShellWritesStock (0.00s)
PASS
ok  	command-line-arguments	0.066s
```

```notes
8 = "The cap is checked first: with 50 in stock, 11 units still go no further."
```

```typescript name=shell.ts
import assert, { AssertionError } from "node:assert/strict";

// core: pure decision, no database, no clock, no doubles
function decide(stock: number, qty: number, cap: number): string {
  if (qty > cap) return "reject: over the cap";
  if (qty > stock) return "backorder";
  return "ship";
}

// shell: reads, calls the core, writes. No rule lives here.
function handle(stock: Map<string, number>,
                sku: string, qty: number): string {
  const have = stock.get(sku) ?? 0;
  const decision = decide(have, qty, 10);
  if (decision === "ship") stock.set(sku, have - qty);
  return decision;
}

function test(name: string, check: () => void): void {
  try {
    check();
    console.log(`ok    ${name}`);
  } catch (error) {
    if (!(error instanceof AssertionError)) throw error;
    console.log(`FAIL  ${name}: ${error.message}`);
  }
}

// output-based: input in, value out, nothing to set up
test("ships when there is stock", () =>
  assert.equal(decide(5, 3, 10), "ship"));
test("backorder past the stock", () =>
  assert.equal(decide(5, 6, 10), "backorder"));
test("exactly the stock ships", () =>
  assert.equal(decide(5, 5, 10), "ship"));
test("the cap wins over the stock", () =>
  assert.equal(decide(50, 11, 10), "reject: over the cap"));
// state-based: one test for the shell, on a real map
test("shell writes the new stock", () => {
  const stock = new Map([["tea", 5]]);
  handle(stock, "tea", 3);
  assert.equal(stock.get("tea"), 2);
});
```

```output
ok    ships when there is stock
ok    backorder past the stock
ok    exactly the stock ships
ok    the cap wins over the stock
ok    shell writes the new stock
```

```notes
5 = "The cap is checked first: with 50 in stock, 11 units still go no further."
```

```kotlin name=shell.kt
// core: pure decision, no database, no clock, no doubles
fun decide(stock: Int, qty: Int, cap: Int): String = when {
    qty > cap -> "reject: over the cap"
    qty > stock -> "backorder"
    else -> "ship"
}

// shell: reads, calls the core, writes. No rule lives here.
fun handle(stock: MutableMap<String, Int>, sku: String, qty: Int): String {
    val have = stock.getOrDefault(sku, 0)
    val decision = decide(have, qty, cap = 10)
    if (decision == "ship") stock[sku] = have - qty
    return decision
}

fun same(expected: Any?, actual: Any?) {
    if (actual != expected) {
        throw AssertionError("expected $expected, got $actual")
    }
}

fun test(name: String, check: () -> Unit) {
    try {
        check()
        println("ok    $name")
    } catch (e: AssertionError) {
        println("FAIL  $name: ${e.message}")
    }
}

fun main() {
    // output-based: input in, value out, nothing to set up
    test("ships when there is stock") {
        same("ship", decide(5, 3, 10))
    }
    test("backorder past the stock") {
        same("backorder", decide(5, 6, 10))
    }
    test("exactly the stock ships") {
        same("ship", decide(5, 5, 10))
    }
    test("the cap wins over the stock") {
        same("reject: over the cap", decide(50, 11, 10))
    }
    // state-based: one test for the shell, on a real map
    test("shell writes the new stock") {
        val stock = mutableMapOf("tea" to 5)
        handle(stock, "tea", 3)
        same(2, stock["tea"])
    }
}
```

```output
ok    ships when there is stock
ok    backorder past the stock
ok    exactly the stock ships
ok    the cap wins over the stock
ok    shell writes the new stock
```

```notes
3 = "The cap is checked first: with 50 in stock, 11 units still go no further."
```

```csharp name=ShellTests.cs
#:package xunit.v3
using Xunit;

public class OrderTests
{
    // output-based: input in, value out, nothing to set up
    [Theory]
    [InlineData(5, 3, "ship")]
    [InlineData(5, 6, "backorder")]
    [InlineData(5, 5, "ship")]
    [InlineData(50, 11, "reject: over the cap")]
    public void Decides(int stock, int qty, string expected) =>
        Assert.Equal(expected, Core.Decide(stock, qty, cap: 10));

    // state-based: one test for the shell, on a real dictionary
    [Fact]
    public void ShellWritesTheNewStock()
    {
        var stock = new Dictionary<string, int> { ["tea"] = 5 };
        OrderShell.Handle(stock, "tea", 3);
        Assert.Equal(2, stock["tea"]);
    }
}

// core: pure decision, no database, no clock, no doubles
static class Core
{
    public static string Decide(int stock, int qty, int cap) =>
        qty switch
        {
            _ when qty > cap => "reject: over the cap",
            _ when qty > stock => "backorder",
            _ => "ship",
        };
}

// shell: reads, calls the core, writes. No rule lives here.
static class OrderShell
{
    public static string Handle(
        Dictionary<string, int> stock, string sku, int qty)
    {
        var have = stock.GetValueOrDefault(sku);
        var decision = Core.Decide(have, qty, cap: 10);
        if (decision == "ship") stock[sku] = have - qty;
        return decision;
    }
}
```

```output
xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)
  Discovering: ShellTests
  Discovered:  ShellTests
  Starting:    ShellTests
  Finished:    ShellTests (ID = 'id')
=== TEST EXECUTION SUMMARY ===
   ShellTests  Total: 5, Errors: 0, Failed: 0, Skipped: 0, Not Run: 0, Time: 0.000s
```

```notes
1 = "The game pins this version. On your machine, write `#:package xunit.v3@4.0.4`."
31 = "The cap comes first: 11 go no further."
```


## incident-mocks.log

{{quiz:c4-incident-1}}

# Humble objects and four quadrants

- Code is measured by its complexity and by its number of collaborators. The two measures give four quadrants.
- Complex code with few collaborators is where unit tests go. Trivial code gets none. Code with many collaborators and little logic gets a few integration tests.
- Code that is both complex and full of collaborators is split: the rule goes to the domain, and what remains is a humble object.

## idea.md

```md
# Four quadrants of code
- Two measures: **complexity** (how much domain logic) and **collaborators** (how many out of process or changing dependencies).
- Complex, few collaborators: the **domain model** and algorithms. Many unit tests, output or state.
- Simple, few collaborators: trivial code. No test.
- Simple, many collaborators: **controllers**. A few integration tests.
- Complex and many collaborators: **overcomplicated** code. It cannot be tested well and cannot be left alone. Split it.
- A **humble object** is what the split leaves behind: a thin layer so simple that no test adds anything. It wraps what is hard to test (screen, database, clock) and hands the data to the part that can be tested.
- The functional core is this idea applied to a whole use case.
- Never add a rule to a humble object: it stops being humble and sits in the worst quadrant again.
```

```panel
kind = "table"
title = "Where each test goes"
header = ["", "Few collaborators", "Many collaborators"]
rows = [
  ["Complex", "many unit tests", "split it"],
  ["Simple", "no test", "a few integration tests"],
]
```

## trap-humble.java

{{quiz:c5-trap-1}}

## incident-grown.log

{{quiz:c5-incident-1}}

# One real database, a few honest tests

- This goes deeper than the testing master, which showed why a real database beats an imitation: here I decide what to cover and how.
- Integration tests cover the longest happy path of each outside call, plus what unit tests cannot see: a constraint, a unique index, a rollback. Not the rules unit tests already prove.
- The container starts once per run and each test cleans its own data. The schema comes from the migrations.

## idea.md

```md
# One real database, a few honest tests
- Cover the **longest happy path** through each controller and outside call, with the managed database real and only the unmanaged edge mocked.
- Add the cases a unit test cannot reach: a constraint that refuses a row, a unique index, a rollback.
- Do not repeat the business rules. The unit tests of the core already prove them in milliseconds.
- **Staying fast**: few tests, one container started once per run and reused, a clean state before each test (delete at the start, so a crashed test leaves nothing behind) and no sleeping.
- **Schema from migrations**: build the test database by running the same migration scripts as production, in order, on an empty database. A schema generated from the model hides a missing index or a wrong default, and nobody ever tests the migration.
- Do not wrap the test in a transaction that rolls back: production commits, and some errors show only at commit.
```

## schema.sql

```sql
-- V1__orders.sql
CREATE TABLE orders (
  id    BIGINT PRIMARY KEY,
  email TEXT NOT NULL,
  total INT  NOT NULL
);
-- V2__orders_email_unique.sql
CREATE UNIQUE INDEX orders_email_key ON orders (email);
-- V3__orders_status.sql
ALTER TABLE orders ADD COLUMN status TEXT NOT NULL DEFAULT 'new';
-- test setup: empty database, then V1, V2, V3 in order
```

```notes
8 = "A unique index lives in a migration. The test only sees it if the test database ran the migration."
```

## trap-schema.yaml

{{quiz:c6-trap-1}}

## incident-prod.log

{{quiz:c6-incident-1}}

# Going deeper: four ways to hurt a suite

- Testing a private method ties the test to a detail; the rule inside it belongs in a class of its own.
- A test that recomputes the answer with the code's own formula leaks domain knowledge and fails with the code.
- Production code that exists only for tests pollutes it; mocking a concrete class to test the same class means it does two jobs.

## idea.md

```md
# Four ways to hurt a suite
- **Testing a private method**: the method is a detail, and a test of it breaks at the first refactoring. Test the public behavior. If the rule is too big to reach that way, move it to its own class with a public method: now it is observable behavior.
- **Leaking domain knowledge**: the test repeats the code's formula to compute the expected value. If the formula is wrong, code and test are wrong together and stay green. Write the expected value as a fixed number worked out by hand.
- **Code pollution**: production code that exists only so tests can run, such as an `isTest` flag or a method no client calls. It mixes test concerns into the code and lets a bug hide in the branch tests alone take. Replace it with an interface the test can fill.
- **Mocking a concrete class**: stubbing part of the class under test to keep the rest. The class does two jobs. Split it into two classes, and give one to the other.
```

## trap-concrete.java

{{quiz:c7-trap-1}}

## incident-flag.log

{{quiz:c7-incident-1}}
