+++
title = "Profiles and benchmarks"
npc = "Master Humphrey Hourglass"
hello = [
  "One measurement is a guess with decimal places.",
  "Before sharpening the axe, see which tree is in the way.",
]
after = "You measure with `b.Loop`, compare what does not vary and read the profile before touching the code."

[techniques.read-the-pprof-before-rewriting]
name = "Profile before optimizing"
desc = "Let pprof show what weighs before rewriting."

[techniques.measure-with-b-loop]
name = "Measure with b.Loop"
desc = "`for b.Loop()` handles the timer and keeps the compiler from dropping the work."

[techniques.compare-allocations-not-one-timing]
name = "Compare allocations, not one timing"
desc = "A single timing misleads; repeat and look at what is stable."

[techniques.keep-pprof-off-the-public-port]
name = "Keep pprof off the public port"
desc = "Profiles reveal the inside of the service; serve them on a port only the team reaches."
+++

# Benchmarks with b.Loop

- `BenchmarkXxx` measures.
- `for b.Loop()` is the loop.
- `-benchmem` counts allocations.

## ideia.md

```md
# Benchmarks with b.Loop
- A benchmark is a `BenchmarkXxx(b *testing.B)` function in a `_test.go` file, run with `go test -bench`.
- Since Go 1.24 the loop is `for b.Loop()`: it decides how many turns to take, ignores setup outside the loop and keeps results alive.
- In the old `b.N` loop, the compiler could drop a calculation nobody used.
- `-benchtime 1000x` fixes the number of turns; `-benchmem` shows `B/op` and `allocs/op`.
- `allocs/op` is stable across machines; `ns/op` is not.
```

## join_test.go

```go
package x

import (
	"fmt"
	"testing"
)

var codes = []int{101, 202, 303, 404, 505, 606, 707, 808}

var output string

func BenchmarkJoin(b *testing.B) {
	for b.Loop() {
		s := ""
		for _, c := range codes {
			s += fmt.Sprint(c) + ";"
		}
		output = s
	}
}
```

```output
goos: linux
goarch: amd64
cpu: N
BenchmarkJoin	1000	N ns/op	N B/op	22 allocs/op
PASS
ok	command-line-arguments	0.000s
```

```notes
13 = "The Go 1.24 loop."
```

## trap_loop_test.go

{{quiz:c1-trap-1}}

# Comparing with benchstat

- One run proves nothing.
- `-count` repeats.
- `benchstat` says if it is noise.

## ideia.md

```md
# Comparing with benchstat
- The same code gives different times on every run: the machine does other things.
- Run it several times with `-count 10`, before and after the change, and compare with `benchstat`.
- It shows the median, the variation and a `p`. A `~` with a high `p` means the difference may be noise.
- Allocation counts usually come with zero variation.
- Lambdaria's CI does something like this with the `.wasm` size: it measures and reports on every change.
```

## join2_test.go

```go
package x

import (
	"strconv"
	"testing"
)

var codes = []int{101, 202, 303, 404, 505, 606, 707, 808}

var output string

func BenchmarkJoin(b *testing.B) {
	for b.Loop() {
		buf := make([]byte, 0, 64)
		for _, c := range codes {
			buf = strconv.AppendInt(buf, int64(c), 10)
			buf = append(buf, ';')
		}
		output = string(buf)
	}
}
```

```output
goos: linux
goarch: amd64
cpu: N
BenchmarkJoin	1000	N ns/op	N B/op	1 allocs/op
PASS
ok	command-line-arguments	0.000s
```

```notes
16 = "Writes the number straight into the buffer."
```

## compare.sh

```bash
# Transcript: uses benchstat, installed here
set -e
go install golang.org/x/perf/cmd/benchstat@latest
go test -run '^$' -bench . -benchmem -count 10 join_test.go >before.txt
go test -run '^$' -bench . -benchmem -count 10 join2_test.go >after.txt
"$(go env GOPATH)/bin/benchstat" -filter ".unit:allocs/op" before.txt after.txt
```

```output
goos: linux
goarch: arm64
        │ before.txt  │             after.txt              │
        │  allocs/op  │ allocs/op   vs base                │
Join-14   22.000 ± 0%   1.000 ± 0%  -95.45% (p=0.000 n=10)
```

## incident_single_run.log

{{quiz:c2-incident-1}}

# Reading pprof

- The profile says where.
- `flat` and `cum`.
- Do not expose it publicly.

## ideia.md

```md
# Reading pprof
- `go test` writes profiles with `-cpuprofile` and `-memprofile`; `go tool pprof -top` lists them.
- `flat` is the cost of the function itself; `cum` includes what it calls.
- In a service, the import `_ "net/http/pprof"` registers `/debug/pprof/` on the default mux.
- Profiles show internal names, file paths, the command line and how the program allocates: use your own mux on the public port and serve pprof on another, only for the team.
```

## profile_test.go

```go
package x

import (
	"strings"
	"testing"
)

var lines []string

//go:noinline
func header(n int) string {
	return strings.Repeat("ab", n)
}

//go:noinline
func body(n int) string {
	return strings.Repeat("cd", n)
}

func TestReport(t *testing.T) {
	lines = make([]string, 0, 100)
	for range 10 {
		lines = append(lines, header(40))
	}
	for range 90 {
		lines = append(lines, body(40))
	}
}
```

```output
=== RUN   TestReport
--- PASS: TestReport (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
25 = "Nine of every ten lines come from body."
```

## profile.sh

```bash
# Transcript: writes a memory profile and reads it with pprof
set -eo pipefail
go test -o profile.test -memprofile memory.prof -memprofilerate=1 profile_test.go >/dev/null
go tool pprof -sample_index=alloc_objects -top -show='body|header' profile.test memory.prof |
	awk '/command-line-arguments/ {print $1, $NF}'
```

```output
90 command-line-arguments.body
10 command-line-arguments.header
```

## routes.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
	_ "net/http/pprof"
)

func status(h http.Handler) int {
	w := httptest.NewRecorder()
	h.ServeHTTP(w, httptest.NewRequest("GET", "/debug/pprof/", nil))
	return w.Code
}

func main() {
	own := http.NewServeMux()
	fmt.Println("default mux:", status(http.DefaultServeMux))
	fmt.Println("own mux:", status(own))
}
```

```output
default mux: 200
own mux: 404
```

```notes
19 = "The empty mux does not know pprof."
```

## incident_access.log

{{quiz:c3-incident-1}}

# Complexity wins

- Count the work.
- A map instead of a scan.
- `Builder` instead of `+=`.

## ideia.md

```md
# Complexity wins
- The biggest wins come from doing less work, not from small tweaks.
- `s += x` in a loop creates a new string on each turn. `strings.Builder` with `Grow` writes into one buffer.
- Searching a slice for every item makes the total grow with the square: double the data and the work quadruples.
- A map finds the key without walking the rest.
```

## concat_test.go

```go
package x

import (
	"strings"
	"testing"
)

var output string

func TestConcat(t *testing.T) {
	names := strings.Fields("ana bia caio duda eva fabio gil hugo iris joao")
	adding := testing.AllocsPerRun(100, func() {
		s := ""
		for _, n := range names {
			s += n
		}
		output = s
	})
	withBuilder := testing.AllocsPerRun(100, func() {
		var b strings.Builder
		b.Grow(64)
		for _, n := range names {
			b.WriteString(n)
		}
		output = b.String()
	})
	t.Log("with +=:", adding)
	t.Log("with Builder:", withBuilder)
}
```

```output
=== RUN   TestConcat
    concat_test.go:27: with +=: 9
    concat_test.go:28: with Builder: 1
--- PASS: TestConcat (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
21 = "A buffer of the right size."
```

## search.go

```go
package main

import "fmt"

func main() {
	ids := make([]int, 1000)
	index := map[int]bool{}
	for i := range ids {
		ids[i] = i
		index[i] = true
	}
	comparisons, lookups := 0, 0
	for target := range 1000 {
		for _, v := range ids {
			comparisons++
			if v == target {
				break
			}
		}
		if index[target] {
			lookups++
		}
	}
	fmt.Println("slice comparisons:", comparisons)
	fmt.Println("map lookups:", lookups)
}
```

```output
slice comparisons: 500500
map lookups: 1000
```

```notes
15 = "Every comparison is counted."
```

## incident_quadratic.log

{{quiz:c4-incident-1}}

# Extra: more profiles

- Goroutine and block.
- PGO uses the profile.
- Each question, one profile.

## ideia.md

```md
# Extra: more profiles
- The `goroutine` profile shows how many goroutines exist and where they are stopped.
- The `block` profile shows waits on channels and locks; turn it on with `runtime.SetBlockProfileRate`.
- In PGO, a production CPU profile becomes `default.pgo` in the main package, and `go build` uses it.
```

## profiles.go

```go
package main

import (
	"fmt"
	"runtime/pprof"
	"sync"
)

func main() {
	stop := make(chan struct{})
	var ready sync.WaitGroup
	for range 5 {
		ready.Add(1)
		go func() {
			ready.Done()
			<-stop
		}()
	}
	ready.Wait()
	fmt.Println("goroutines in the profile:", pprof.Lookup("goroutine").Count())
}
```

```output
goroutines in the profile: 6
```

```notes
20 = "Five stopped and the main one."
```
