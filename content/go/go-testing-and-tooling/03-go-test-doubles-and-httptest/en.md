+++
title = "Test doubles and httptest"
npc = "Master Anselmo Understudy"
hello = [
  "The real actor is expensive, slow and sometimes does not show up. So in rehearsal, I go on stage.",
  "Give me a small role and I play it well. Give me forty methods and I quit.",
]
after = "Rehearsal over. You swap dependencies for fakes, test HTTP on both sides and make time move as fast as you like."

[techniques.fake-the-dependency-behind-a-small-interface]
name = "Fake behind a small interface"
desc = "Ask for an interface with only the methods you call, and write a struct that records the calls and fails on demand."

[techniques.test-timeouts-on-synctest-fake-time]
name = "Test timeouts on fake time"
desc = "Inside `synctest.Test` the clock jumps when every goroutine is blocked: a 30 second timeout takes no real time."

[techniques.shuffle-and-repeat-to-catch-flaky-tests]
name = "Shuffle and repeat to catch flaky tests"
desc = "Run `go test -count=100 -shuffle=on`: order dependence and timing luck show up before CI finds them."
+++

# Seams and fakes

- Ask for a small interface.
- The fake is plain Go.
- It records and fails.

## ideia.md

```md
# Seams and fakes
- A seam is a place where a test can swap a real dependency. In Go it is usually an interface.
- Declare it where it is used, with only the methods you call.
- A hand-written fake is a struct with those methods: it records what it got and returns what the test chose.
- No mocking library is needed.
- Test the failure too: a fake can return an error on demand.
- Compare Lambdaria's `crates/server/src/clock.rs` and `receipt.rs`.
```

```panel
kind = "table"
title = "Kinds of test double"
header = [
  "Name",
  "What it does",
]
rows = [
  ["stub", "returns a fixed answer"],
  ["spy", "also records how it was called"],
  ["fake", "a small working version, such as a map as database"],
  ["mock", "is told in advance which calls to expect"],
]
caption = "In Go, a short struct usually covers the first three."
```

## welcome_test.go

```go
package main

import (
	"errors"
	"testing"
)

type Mailer interface {
	Send(to string) error
}

func Welcome(m Mailer, user string) bool {
	return m.Send(user) == nil
}

type fakeMailer struct {
	sent []string
	err  error
}

func (f *fakeMailer) Send(to string) error {
	f.sent = append(f.sent, to)
	return f.err
}

func TestWelcome(t *testing.T) {
	ok := &fakeMailer{}
	down := &fakeMailer{err: errors.New("smtp down")}
	if !Welcome(ok, "ana") || Welcome(down, "bia") {
		t.Fatal("wrong result")
	}
	t.Log(ok.sent, down.sent)
}
```

```output
=== RUN   TestWelcome
    welcome_test.go:32: [ana] [bia]
--- PASS: TestWelcome (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
8 = "One method: all that `Welcome` needs."
18 = "The test decides what goes wrong."
```

## incident_fake.log

{{quiz:c1-incident-1}}

# HTTP on both sides

- A recorder tests handlers.
- A test server tests clients.
- Close it at the end.

## ideia.md

```md
# HTTP on both sides
- To test a handler, call it with `httptest.NewRecorder` and `httptest.NewRequest`.
- To test a client, start `httptest.NewServer(handler)` and give the client its `URL`.
- It listens on a free port of this machine: no real service, no network.
- `defer srv.Close()` shuts it down.
- The handler plays the other side: check what arrived, then answer what the case needs.
```

```panel
kind = "flow"
title = "Testing a handler"
steps = [
  "build the request",
  "create a recorder",
  "call the handler like any function",
  "read `rec.Code` and `rec.Body`",
]
```

## stock_test.go

```go
package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
)

func stock(base, sku string) (string, int, error) {
	res, err := http.Get(base + "/stock/" + sku)
	if err != nil {
		return "", 0, err
	}
	defer res.Body.Close()
	b, err := io.ReadAll(res.Body)
	return string(b), res.StatusCode, err
}

func TestStock(t *testing.T) {
	h := func(w http.ResponseWriter, r *http.Request) {
		t.Log("received", r.Method, r.URL.Path)
		http.Error(w, "unknown sku", http.StatusNotFound)
	}
	srv := httptest.NewServer(http.HandlerFunc(h))
	defer srv.Close()

	body, code, err := stock(srv.URL, "x1")
	t.Logf("%d %q %v", code, body, err)
}
```

```output
=== RUN   TestStock
    stock_test.go:22: received GET /stock/x1
    stock_test.go:29: 404 "unknown sku\n" <nil>
--- PASS: TestStock (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
10 = "The base address is a parameter, so a test can point it elsewhere."
22 = "Proof of what the client really sent."
```

## handler_test.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
	"testing"
)

func greet(w http.ResponseWriter, r *http.Request) {
	name := r.URL.Query().Get("name")
	if name == "" {
		http.Error(w, "missing name", http.StatusBadRequest)
		return
	}
	fmt.Fprintf(w, "hello, %s", name)
}

func TestGreet(t *testing.T) {
	for _, target := range []string{"/?name=ana", "/"} {
		rec := httptest.NewRecorder()
		greet(rec, httptest.NewRequest("GET", target, nil))
		t.Logf("%s -> %d %q", target, rec.Code, rec.Body.String())
	}
}
```

```output
=== RUN   TestGreet
    handler_test.go:23: /?name=ana -> 200 "hello, ana"
    handler_test.go:23: / -> 400 "missing name\n"
--- PASS: TestGreet (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
21 = "Keeps the answer in memory."
22 = "No server and no port."
```

# Fake time

- A bubble has a clock.
- It jumps when all block.
- Sleeps cost nothing.

## ideia.md

```md
# Fake time
- `synctest.Test(t, f)` runs `f` in a bubble with a fake clock that starts at 2000-01-01.
- The clock jumps only when every goroutine in the bubble is blocked, so a long wait is instant.
- `synctest.Wait` returns once the other goroutines are blocked: now it is safe to check.
- `synctest.Sleep` (Go 1.27) sleeps and then waits.
- Real network reads do not count as blocked. `httptest.NewTestServer` (Go 1.27) uses an in-memory network that works in a bubble.
```

```panel
kind = "table"
title = "Waiting in a test"
header = [
  "Way",
  "Cost",
]
rows = [
  ["real time.Sleep", "slow, and still a guess"],
  ["poll until a deadline", "works outside a bubble, takes real time"],
  ["wait on a channel", "exact, needs the code to signal"],
  ["synctest bubble", "exact and instant for in-process waits"],
]
```

## lease_test.go

```go
package main

import (
	"context"
	"testing"
	"testing/synctest"
	"time"
)

func TestLease(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		start := time.Now()
		ctx, cancel := context.WithTimeout(t.Context(), 30*time.Second)
		defer cancel()

		synctest.Sleep(29 * time.Second)
		t.Log(time.Since(start), ctx.Err())

		<-ctx.Done()
		t.Log(time.Since(start), ctx.Err())
	})
}
```

```output
=== RUN   TestLease
    lease_test.go:17: 29s <nil>
    lease_test.go:20: 30s context deadline exceeded
--- PASS: TestLease (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
16 = "Just before the deadline: still alive."
19 = "The clock jumps the last second."
```

## ping_test.go

```go
package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
	"testing/synctest"
	"time"
)

func TestSlowPing(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		h := func(w http.ResponseWriter, r *http.Request) {
			time.Sleep(time.Hour)
			io.WriteString(w, "pong")
		}
		srv := httptest.NewTestServer(t, http.HandlerFunc(h))

		start := time.Now()
		res, err := srv.Client().Get("http://ping.test/")
		if err != nil {
			t.Fatal(err)
		}
		defer res.Body.Close()
		t.Log(res.StatusCode, time.Since(start))
	})
}
```

```output
=== RUN   TestSlowPing
    ping_test.go:26: 200 1h0m0s
--- PASS: TestSlowPing (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
18 = "In memory, and closed when the test ends."
15 = "An hour of fake time."
```

## sleep_trap_test.go

{{quiz:c3-trap-1}}

## incident_slow.log

{{quiz:c3-incident-1}}

# Golden files and clocks

- Expected text in a file.
- Write it on purpose.
- Pass the clock in.

## ideia.md

```md
# Golden files and clocks
- A golden file holds a large expected output. The test compares the real one with it.
- It is rewritten only on purpose, often with a flag, and the diff is reviewed like code.
- In a test, write temporary files under `t.TempDir()`.
- Where a bubble does not fit, pass the clock in: a `now func() time.Time` field or parameter.
- Then a test fixes the date and the result never changes.
```

## golden_test.go

```go
package main

import (
	"os"
	"path/filepath"
	"testing"
)

func receipt(item string) string {
	return "== shop ==\n" + item + "\nthank you\n"
}

func TestReceipt(t *testing.T) {
	golden := filepath.Join(t.TempDir(), "receipt.golden")
	if err := os.WriteFile(golden, []byte("== shop ==\ntea\nthank you\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	want, err := os.ReadFile(golden)
	if err != nil {
		t.Fatal(err)
	}
	if got := receipt("cake"); got != string(want) {
		t.Errorf("got:\n%swant:\n%s", got, want)
	}
}
```

```output
=== RUN   TestReceipt
    golden_test.go:23: got:
        == shop ==
        cake
        thank you
        want:
        == shop ==
        tea
        thank you
--- FAIL: TestReceipt (0.00s)
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
14 = "In a real project the file sits in `testdata/`."
22 = "Differs on purpose, to show the report."
```

## due_test.go

```go
package main

import (
	"testing"
	"time"
)

type Library struct {
	now func() time.Time
}

func (l Library) Due() string {
	return l.now().AddDate(0, 0, 14).Format(time.DateOnly)
}

func TestDue(t *testing.T) {
	l := Library{now: func() time.Time {
		return time.Date(2027, 2, 20, 9, 0, 0, 0, time.UTC)
	}}
	t.Log(l.Due())
}
```

```output
=== RUN   TestDue
    due_test.go:20: 2027-03-06
--- PASS: TestDue (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
9 = "Production sets it to `time.Now`."
```

# Extra: flaky tests

- Flaky means sometimes red.
- Repeat and shuffle.
- Remove the luck.

## ideia.md

```md
# Extra: flaky tests
- A flaky test passes and fails with the same code.
- Usual causes: real sleeps, state shared between tests and map iteration order.
- `-count=100` repeats the tests and skips the cache; `-shuffle=on` runs them in a random order and prints the seed.
- Pass that seed back, as in `-shuffle=1234`, to repeat the failing order.
- Fix the cause: sort before comparing, give each test its own state.
```

```panel
kind = "table"
title = "Where flakiness comes from"
header = [
  "Cause",
  "Remedy",
]
rows = [
  ["real clock", "inject it, or use a bubble"],
  ["fixed port", "let httptest pick one"],
  ["shared folder", "one folder per test"],
  ["random values", "fix the seed or print it"],
  ["unordered results", "sort before comparing"],
]
```

## keys_test.go

```go
package main

import (
	"maps"
	"slices"
	"testing"
)

func TestKeys(t *testing.T) {
	prices := map[string]int{"tea": 4, "cake": 9, "jam": 6}
	got := slices.Sorted(maps.Keys(prices))
	want := []string{"cake", "jam", "tea"}
	if !slices.Equal(got, want) {
		t.Fatalf("got %v", got)
	}
	t.Log(got)
}
```

```output
=== RUN   TestKeys
    keys_test.go:16: [cake jam tea]
--- PASS: TestKeys (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
11 = "Without sorting, the order changes between runs."
```

## shuffle.txt

```text
$ go test -shuffle=on -count=1
-test.shuffle 1797924239211495000
PASS
ok  	example.com/shop	0.268s
```

```notes
2 = "The seed: keep it when a run fails."
```

## incident_order.log

{{quiz:c5-incident-1}}
