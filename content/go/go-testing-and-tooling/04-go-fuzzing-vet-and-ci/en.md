+++
title = "Fuzzing, vet and CI"
npc = "Master Cacilda Seedwell"
hello = [
  "You plant three seeds, I grow ten thousand. Some of them bite.",
  "Before anything gets in my garden, it passes the gate: format, vet, race.",
]
after = "Harvest done. You fuzz your parsers, run vet on purpose and keep the gate of CI shut to unchecked code."

[techniques.fuzz-parsers-and-keep-the-failing-input]
name = "Fuzz parsers, keep the failure"
desc = "Write a `FuzzXxx` with real seeds and a property; commit the failing input under `testdata/fuzz` so it stays a test."

[techniques.run-go-vet-beyond-what-go-test-runs]
name = "Run all of go vet"
desc = "`go test` runs only a few analyzers. Run `go vet ./...` for the rest, such as `copylocks` and `lostcancel`."

[techniques.gate-ci-on-gofmt-and-race]
name = "Gate CI on gofmt and race"
desc = "Fail the pipeline when `gofmt -l` prints a file, and run the tests with `-race`."
+++

# Fuzz tests

- A seed is an example.
- A property always holds.
- Seeds run as tests.

## ideia.md

```md
# Fuzz tests
- A fuzz test is `FuzzXxx(f *testing.F)` in a `_test.go` file.
- `f.Add` gives seeds: inputs you care about.
- `f.Fuzz` takes a function with `*testing.T` and the inputs. It checks a property that holds for every input, not one expected value.
- Without `-fuzz`, `go test` runs the function once per seed, like a table.
- Compare Lambdaria's `.github/workflows/ci.yml`.
- One `f.Add` gives one value for each input of the fuzz function, in the same order and types.
```

```panel
kind = "table"
title = "Properties worth checking"
header = [
  "Property",
  "Example",
]
rows = [
  ["round trip", "parse, format, parse again"],
  ["invariant", "a sorted list keeps the same elements"],
  ["never worse", "the output is not longer than the input"],
  ["oracle", "agrees with a slower, obvious version"],
  ["no crash", "only the panic is caught"],
]
caption = "Seeds and inputs may be strings, byte slices, booleans and numbers."
```

## truncate_test.go

```go
package main

import (
	"testing"
	"unicode/utf8"
)

func Truncate(s string, n int) string {
	if len(s) <= n {
		return s
	}
	return s[:n]
}

func FuzzTruncate(f *testing.F) {
	f.Add("gopher", 3)
	f.Add("ação", 2)
	f.Fuzz(func(t *testing.T, s string, n int) {
		if got := Truncate(s, n); !utf8.ValidString(got) {
			t.Errorf("Truncate(%q, %d) = %q", s, n, got)
		}
	})
}
```

```output
=== RUN   FuzzTruncate
=== RUN   FuzzTruncate/seed#0
=== RUN   FuzzTruncate/seed#1
    truncate_test.go:20: Truncate("ação", 2) = "a\xc3"
--- FAIL: FuzzTruncate (0.00s)
    --- PASS: FuzzTruncate/seed#0 (0.00s)
    --- FAIL: FuzzTruncate/seed#1 (0.00s)
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
17 = "A seed with accents: two bytes per letter."
19 = "The property: the result is still valid text."
```

## incident_seeds.log

{{quiz:c1-incident-1}}

# Searching for inputs

- `-fuzz` mutates seeds.
- A failure is saved.
- Commit the file.

## ideia.md

```md
# Searching for inputs
- `go test -fuzz=FuzzPercent` mutates the seeds and keeps inputs that reach new code.
- It runs until a failure, Ctrl+C or `-fuzztime`. It fuzzes one target at a time.
- A failing input is written to `testdata/fuzz/<name>/`.
- From then on a plain `go test` runs it: commit it, and the bug cannot come back.
```

```panel
kind = "table"
title = "Flags for a fuzz run"
header = [
  "Flag",
  "Effect",
]
rows = [
  ["-fuzz=pattern", "fuzz the matching target"],
  ["-fuzztime=30s", "stop after that long"],
  ["-run=^$", "skip the ordinary tests"],
  ["-parallel=4", "how many inputs run at once"],
  ["-race", "also look for data races"],
]
```

## percent_test.go

```go
package main

import (
	"strconv"
	"strings"
	"testing"
)

func Percent(s string) (int, bool) {
	n, err := strconv.Atoi(strings.TrimSuffix(s, "%"))
	return n, err == nil && n <= 100
}

func FuzzPercent(f *testing.F) {
	f.Add("50%")
	f.Fuzz(func(t *testing.T, s string) {
		if n, ok := Percent(s); ok && (n < 0 || n > 100) {
			t.Errorf("Percent(%q) = %d", s, n)
		}
	})
}
```

```output
=== RUN   FuzzPercent
=== RUN   FuzzPercent/seed#0
--- PASS: FuzzPercent (0.00s)
    --- PASS: FuzzPercent/seed#0 (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
15 = "The only seed passes."
```

## fuzz_run.txt

```text
$ go test -fuzz=FuzzPercent -fuzztime=10s
...
fuzz: minimizing 29-byte failing input file
--- FAIL: FuzzPercent (0.12s)
    --- FAIL: FuzzPercent (0.00s)
        percent_test.go:18: Percent("-1") = -1
    
    Failing input written to testdata/fuzz/FuzzPercent/0c250a816889e0a0
    To re-run:
    go test -run=FuzzPercent/0c250a816889e0a0
...
```

```notes
6 = "Negative numbers were never considered."
```

## corpus.txt

```text
go test fuzz v1
string("-1")
```

```notes
2 = "The saved input, ready to commit."
```

## incident_parser.log

{{quiz:c2-incident-1}}

# go vet

- It reads the code.
- `go test` runs some.
- Run all of it.

## ideia.md

```md
# go vet
- `go vet` reports code that compiles but looks wrong.
- `printf` checks that format verbs match the arguments. `copylocks` flags a `sync.Mutex` passed by value. `lostcancel` flags a dropped cancel function.
- `loopclosure` matters only in modules older than Go 1.22.
- `go test` runs only a few of them first, such as `printf`, `atomic`, `bools` and `stdversion` (new in that list in Go 1.27).
- So CI also runs `go vet ./...`.
```

```panel
kind = "table"
title = "Analyzers to know"
header = [
  "Name",
  "Flags",
]
rows = [
  ["printf", "verb and argument that disagree"],
  ["structtag", "a struct tag written wrong"],
  ["copylocks", "a lock copied by value"],
  ["lostcancel", "a cancel function never called"],
  ["unreachable", "code after a return"],
  ["tests", "a test or example with a wrong name"],
]
caption = "`go tool vet help` lists them all."
```

## gauge.go

```go
package main

import (
	"fmt"
	"sync"
)

type Gauge struct {
	mu    sync.Mutex
	level int
}

func show(g Gauge) {
	fmt.Println(g.level)
}

func main() {
	g := Gauge{level: 3}
	show(g)
}
```

```output
gauge.go:13:13: show passes lock by value: command-line-arguments.Gauge contains sync.Mutex
gauge.go:19:7: call of show copies lock value: command-line-arguments.Gauge contains sync.Mutex
```

```notes
13 = "The mutex is copied with the struct."
```

## cancel.go

```go
package main

import (
	"context"
	"fmt"
	"time"
)

func main() {
	ctx, _ := context.WithTimeout(context.Background(), time.Second)
	fmt.Println(ctx.Err())
}
```

```output
cancel.go:10:7: the cancel function returned by context.WithTimeout should be called, not discarded, to avoid a context leak
```

```notes
10 = "Nothing will ever release the timer early."
```

## tags.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Boat struct {
	Name  string `json:name`
	Berth int    `json:"berth"`
}

func main() {
	out, _ := json.Marshal(Boat{Name: "Aurora", Berth: 3})
	fmt.Println(string(out))
}
```

```output
tags.go:9:2: struct field tag `json:name` not compatible with reflect.StructTag.Get: bad syntax for struct tag value
```

```notes
9 = "No quotes around the name: the tag is ignored."
15 = "Running it prints the field name of Go, not the one you meant."
```

## test_vet.txt

```text
$ go test
# example.com/shop
# [example.com/shop]
./tag_test.go:9:24: fmt.Sprintf format %d reads arg #2, but call has 1 arg
FAIL	example.com/shop [build failed]
```

```notes
5 = "For `go test`, a `printf` finding fails the build."
```

## format_trap.go

{{quiz:c3-trap-1}}

# The CI gate

- Format, vet, test.
- Add `-race`.
- Scan the dependencies.

## ideia.md

```md
# The CI gate
- `gofmt -l .` lists unformatted files but exits with 0: CI must fail when the list is not empty.
- `go fix -diff ./...` shows modernizations, such as `for i := range v`, and exits with 1 when there are any.
- `go test -race ./...` finds data races, but only in code the tests run.
- Add `go vet ./...` and `govulncheck ./...`.
```

```panel
kind = "flow"
title = "Order of the gate: cheap first"
steps = [
  "gofmt",
  "go vet",
  "go test -race",
  "govulncheck",
]
```

## gate.sh

```bash
set -e
unformatted=$(gofmt -l .)
test -z "$unformatted" || { echo "$unformatted"; exit 1; }
go vet ./...
go test -race ./...
govulncheck ./...
```

```notes
3 = "Turns the list into a failing step."
```

## ci.yml

```yaml
steps:
  - uses: actions/checkout@v4
  - uses: actions/setup-go@v5
    with:
      go-version-file: go.mod
  - run: go install golang.org/x/vuln/cmd/govulncheck@v1.11.0
  - run: sh gate.sh
```

```notes
5 = "CI builds with the Go that `go.mod` asks for."
```

## fix.txt

```text
$ go fix -diff ./...
 func Total(v []int) (t int) {
-	for i := 0; i < len(v); i++ {
+	for i := range v {
 		t += v[i]
 	}
```

```notes
4 = "Same behavior, newer form."
```

## hits_test.go

```go
package main

import (
	"sync"
	"testing"
)

func TestHits(t *testing.T) {
	var mu sync.Mutex
	var wg sync.WaitGroup
	hits := 0
	for range 100 {
		wg.Go(func() {
			mu.Lock()
			defer mu.Unlock()
			hits++
		})
	}
	wg.Wait()
	t.Log(hits)
}
```

```output
=== RUN   TestHits
    hits_test.go:20: 100
--- PASS: TestHits (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
14 = "Remove this and `-race` reports the write."
```

## incident_race.log

{{quiz:c4-incident-1}}

# Extra: more checkers

- Vet is not all.
- Other linters exist.
- Read the examples.

## ideia.md

```md
# Extra: more checkers
- `staticcheck` adds many checks, such as unused code and deprecated calls.
- `golangci-lint` runs many linters with one configuration file.
- Neither ships with Go: pin their versions, as with any tool.
- `go doc -ex` (Go 1.27) lists a symbol's runnable examples, and `go doc` can print one.
```

## lint.sh

```bash
go install honnef.co/go/tools/cmd/staticcheck@latest
staticcheck ./...
golangci-lint run
```

```notes
1 = "Fine at your desk; in CI, pin a version."
```

## doc.txt

```text
$ go doc -ex strings.Cut
func Cut(s, sep string) (before, after string, found bool)
    Cut slices s around the first instance of sep, returning the text before and
    after sep. The found result reports whether sep appears in s. If sep does
    not appear in s, cut returns s, "", false.

    func ExampleCut()
```

```notes
7 = "The example's name, to ask for next."
```
