+++
title = "Testing basics"
npc = "Master Benta Proof"
hello = [
  "In my workshop nothing is finished until it has been proven, and proven again tomorrow.",
  "A test that cannot fail is a decoration. Show me one that can.",
]
after = "Proof accepted. You can write a test, grow it into a table, keep its report honest and turn documentation into a check."

[techniques.compare-got-with-an-independent-want]
name = "Compare with an independent `want`"
desc = "Write the expected value by hand. A `want` computed by the code under test agrees with every bug in it."

[techniques.run-every-case-as-a-subtest]
name = "One subtest per case"
desc = "Wrap each row of the table in `t.Run` with a name, so a failure says which case broke and `-run` can repeat it."

[techniques.mark-helpers-with-t-helper]
name = "Mark helpers with `t.Helper`"
desc = "Call `t.Helper` first in a checking function: the failure then points at the line of the test that called it."
+++

# The first test

- Test files end in `_test.go`.
- `Errorf` reports and goes on.
- `Fatalf` ends the test.

## ideia.md

```md
# The first test
- A test lives in a file ending in `_test.go`, in a function `TestXxx(t *testing.T)`.
- `go test` finds and runs them; `-v` lists each one.
- `t.Errorf` records a failure and the test keeps going.
- `t.Fatalf` records it and stops that test: use it when the rest makes no sense.
- Say what you got and what you wanted.
- See the Go docs, "Add a test".
- Compare Lambdaria's Rust tests in `crates/content/tests/`, with `#[test]` and `assert_eq!`.
```

```panel
kind = "table"
title = "What each call does"
header = [
  "Call",
  "Marks failed",
  "Stops the test",
]
rows = [
  ["t.Log", "no", "no"],
  ["t.Error, t.Errorf", "yes", "no"],
  ["t.Fatal, t.Fatalf", "yes", "yes"],
  ["t.Skip, t.Skipf", "no, marks skipped", "yes"],
]
caption = "Call `Fatal` and `Skip` only from the goroutine that runs the test."
```

## price_test.go

```go
package main

import "testing"

func total(cents, qty int) int {
	return cents * qty
}

func TestTotal(t *testing.T) {
	got := total(250, 3)
	want := 750
	if got != want {
		t.Errorf("total = %d, want %d", got, want)
	}
}
```

```output
=== RUN   TestTotal
--- PASS: TestTotal (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
11 = "Worked out by hand, not by `total`."
```

## report_test.go

```go
package main

import "testing"

func TestReport(t *testing.T) {
	lines := []string{"a"}
	t.Errorf("title is missing")
	if len(lines) < 2 {
		t.Fatalf("got %d line", len(lines))
	}
	t.Log("checking line 2:", lines[1])
}
```

```output
=== RUN   TestReport
    report_test.go:7: title is missing
    report_test.go:9: got 1 line
--- FAIL: TestReport (0.00s)
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
7 = "Reported, and execution continues."
9 = "Nothing below runs, so `lines[1]` is never read."
```

## incident_green.log

{{quiz:c1-incident-1}}

# Tables and subtests

- One slice holds the cases.
- `t.Run` names each one.
- `-run` picks by name.

## ideia.md

```md
# Tables and subtests
- A table-driven test is a slice of cases and one loop with the check.
- `t.Run(name, func(t *testing.T) {...})` turns each case into a subtest with its own result.
- A failing case does not stop the others.
- `-run` takes a pattern, and `/` separates test from subtest; spaces in names become `_`.
- See the post "Using Subtests and Sub-benchmarks".
- Names in one test must be unique; `go test` adds a number to a repeated one.
```

```panel
kind = "flow"
title = "Growing a test into a table"
steps = [
  "one check, written by hand",
  "a second case copies it",
  "move the values into a slice",
  "loop, and name each row with `t.Run`",
  "a new bug adds one row",
]
```

## shipping_test.go

```go
package main

import "testing"

func shipping(total int) int {
	if total >= 100 {
		return 0
	}
	return 15
}

func TestShipping(t *testing.T) {
	cases := []struct {
		name        string
		total, want int
	}{
		{"small order", 20, 15},
		{"free at the limit", 100, 0},
		{"free above", 500, 0},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if got := shipping(c.total); got != c.want {
				t.Errorf("shipping(%d) = %d", c.total, got)
			}
		})
	}
}
```

```output
=== RUN   TestShipping
=== RUN   TestShipping/free_at_the_limit
--- PASS: TestShipping (0.00s)
    --- PASS: TestShipping/free_at_the_limit (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
22 = "The name shows up in the report."
18 = "The boundary value deserves its own row."
```

# Helpers and cleanup

- `t.Helper` moves the blame.
- `t.Cleanup` runs at the end.
- `t.Parallel` pauses subtests.

## ideia.md

```md
# Helpers and cleanup
- A function that checks for you should call `t.Helper()` first, so the report shows the caller's line.
- `t.Cleanup(f)` runs `f` when the test and all its subtests finish, last registered first.
- `t.TempDir()` gives a folder that is removed afterwards.
- `t.Parallel()` pauses a subtest until its parent function returns, so a `defer` in the parent runs too early for it.
- Since Go 1.22 each loop turn has its own variable; a `go` line below that in `go.mod` keeps the old sharing.
- `t.Setenv` sets a variable and restores it afterwards; it cannot be used in a parallel test.
```

## helper_test.go

```go
package main

import "testing"

func equal(t *testing.T, got, want int) {
	t.Helper()
	if got != want {
		t.Errorf("got %d, want %d", got, want)
	}
}

func TestDouble(t *testing.T) {
	equal(t, 2*2, 4)
	equal(t, 2*3, 7)
}
```

```output
--- FAIL: TestDouble (0.00s)
    helper_test.go:14: got 6, want 7
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
6 = "Without this call, the `t.Errorf` line would be blamed."
14 = "The line in the report."
```

## cleanup_test.go

```go
package main

import (
	"fmt"
	"testing"
)

func TestStore(t *testing.T) {
	defer fmt.Println("defer: parent returns")
	t.Cleanup(func() { fmt.Println("cleanup: all done") })

	t.Run("read", func(t *testing.T) {
		t.Parallel()
		fmt.Println("read: running")
	})
}
```

```output
=== RUN   TestStore
=== RUN   TestStore/read
=== PAUSE TestStore/read
defer: parent returns
=== CONT  TestStore/read
read: running
cleanup: all done
--- PASS: TestStore (0.00s)
    --- PASS: TestStore/read (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
9 = "Runs before the parallel subtest does."
10 = "Runs after it."
```

## env_test.go

```go
package main

import (
	"os"
	"path/filepath"
	"testing"
)

func configPath() string {
	return filepath.Join(os.Getenv("SHOP_HOME"), "shop.conf")
}

func TestConfigPath(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("SHOP_HOME", dir)

	if err := os.WriteFile(configPath(), []byte("open=true"), 0o600); err != nil {
		t.Fatal(err)
	}
	data, err := os.ReadFile(filepath.Join(dir, "shop.conf"))
	if err != nil {
		t.Fatal(err)
	}
	t.Log(string(data))
}
```

```output
=== RUN   TestConfigPath
    env_test.go:24: open=true
--- PASS: TestConfigPath (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
14 = "A new empty folder, removed after the test."
15 = "The old value comes back afterwards."
```

## helper_trap_test.go

{{quiz:c3-trap-1}}

## incident_loop.log

{{quiz:c3-incident-1}}

# Testable examples

- `ExampleXxx` is documentation.
- `// Output:` is checked.
- No comment, no run.

## ideia.md

```md
# Testable examples
- A function `ExampleXxx` in a test file shows how to use something, and appears in the documentation.
- A final `// Output:` comment is compared with what it prints: if the code changes, the example fails.
- `// Unordered output:` ignores the order of the lines.
- Without either comment it is compiled and never run.
- See the post "Testable Examples in Go".
```

```panel
kind = "table"
title = "What the name documents"
header = [
  "Function name",
  "Shown under",
]
rows = [
  ["Example", "the package"],
  ["ExampleF", "the function F"],
  ["ExampleT", "the type T"],
  ["ExampleT_M", "the method M of T"],
  ["ExampleF_second", "F, a second example"],
]
caption = "The suffix of a second example starts with a lowercase letter."
```

## initials_test.go

```go
package main

import (
	"fmt"
	"strings"
	"testing"
)

func initials(name string) string {
	var b strings.Builder
	for _, w := range strings.Fields(name) {
		b.WriteString(w[:1])
	}
	return b.String()
}

func TestEmpty(t *testing.T) {
	if got := initials(""); got != "" {
		t.Errorf("got %q", got)
	}
}

func Example() {
	fmt.Println(initials("Ana Maria Luz"))
	// Output: AML
}
```

```output
=== RUN   TestEmpty
--- PASS: TestEmpty (0.00s)
=== RUN   Example
--- PASS: Example (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
25 = "The expected print."
```

## stale_test.go

```go
package main

import (
	"fmt"
	"strings"
)

func Example() {
	fmt.Println(strings.ToUpper("go"))
	// Output: Go
}
```

```output
--- FAIL: Example (0.00s)
got:
GO
want:
Go
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
10 = "Out of date on purpose: the report shows both."
```

## incident_example.log

{{quiz:c4-incident-1}}

# Extra: coverage and TestMain

- `-cover` counts lines run.
- Covered is not checked.
- `TestMain` wraps the run.

## ideia.md

```md
# Extra: coverage and TestMain
- `go test -cover` prints the share of statements that the tests executed.
- A line can run without any check looking at its result, so read coverage as a map of what was never tried.
- A function `TestMain(m *testing.M)` takes over: set up, call `m.Run()`, tear down.
- Most packages need none: prefer `t.Cleanup`.
- See the post "The cover story".
```

## coverage.sh

```bash
go test -cover ./...
go test -coverprofile=c.out ./...
go tool cover -html=c.out
```

```notes
3 = "Opens a page with the lines never executed."
```

## coverage.txt

```text
$ go test -coverprofile=c.out ./...
ok  	example.com/shop	0.181s	coverage: 66.7% of statements
$ go tool cover -func=c.out
example.com/shop/fee.go:3:	Fee		66.7%
total:				(statements)	66.7%
```

```notes
5 = "One branch of `Fee` never ran."
```

## main_test.go

```go
package main

import (
	"fmt"
	"testing"
)

func TestMain(m *testing.M) {
	fmt.Println("start the fake bank")
	m.Run()
	fmt.Println("stop the fake bank")
}

func TestBalance(t *testing.T) {
	t.Log("one test in between")
}
```

```output
start the fake bank
=== RUN   TestBalance
    main_test.go:15: one test in between
--- PASS: TestBalance (0.00s)
PASS
stop the fake bank
ok	command-line-arguments	0.000s
```

```notes
10 = "All the tests happen inside this call."
```
