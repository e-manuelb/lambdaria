+++
title = "Checks"
npc = "Master Gofredo"
hello = ["Let's run Go."]
after = "Now you run Go."
+++

# Go programs

- Each example runs on the pinned Go.

## verb.go

```go
package main

import "fmt"

func main() {
	name := "Ana"
	fmt.Printf("%d coins\n", name)
}
```

```output
verb.go:7:14: fmt.Printf format %d has arg name of wrong type string
```

## escape.go

```go
package main

import "fmt"

type point struct{ x, y int }

func newPoint() *point {
	p := point{1, 2}
	return &p
}

func main() {
	fmt.Println(newPoint().x)
}
```

```output
# command-line-arguments
./escape.go:7:6: can inline newPoint
./escape.go:13:22: inlining call to newPoint
./escape.go:13:13: inlining call to fmt.Println
./escape.go:8:2: moved to heap: p
./escape.go:13:13: ... argument does not escape
./escape.go:13:24: (~r0).x escapes to heap
```

## price_test.go

```go
package price

import "testing"

func double(n int) int { return n * 2 }

func TestDouble(t *testing.T) {
	cases := []struct {
		name    string
		n, want int
	}{
		{"two", 2, 4},
		{"three", 3, 7},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			if got := double(c.n); got != c.want {
				t.Errorf("double(%d) = %d, want %d", c.n, got, c.want)
			}
		})
	}
}
```

```output
=== RUN   TestDouble
=== RUN   TestDouble/two
=== RUN   TestDouble/three
    price_test.go:18: double(3) = 6, want 7
--- FAIL: TestDouble (0.00s)
    --- PASS: TestDouble/two (0.00s)
    --- FAIL: TestDouble/three (0.00s)
FAIL
FAIL	command-line-arguments	0.268s
FAIL
```

## name_test.go

```go
package name

import (
	"strings"
	"testing"
)

func FuzzUpper(f *testing.F) {
	f.Add("ana")
	f.Add("Lambdaria")
	f.Fuzz(func(t *testing.T, s string) {
		u := strings.ToUpper(s)
		if strings.ToUpper(u) != u {
			t.Errorf("ToUpper is not stable for %q", s)
		}
	})
}
```

```output
=== RUN   FuzzUpper
=== RUN   FuzzUpper/seed#0
=== RUN   FuzzUpper/seed#1
--- PASS: FuzzUpper (0.00s)
    --- PASS: FuzzUpper/seed#0 (0.00s)
    --- PASS: FuzzUpper/seed#1 (0.00s)
PASS
ok  	command-line-arguments	0.081s
```

## deadline_test.go

```go
package deadline

import (
	"context"
	"testing"
	"testing/synctest"
	"time"
)

func TestDeadline(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		start := time.Now()
		ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
		defer cancel()
		<-ctx.Done()
		t.Log("elapsed:", time.Since(start), ctx.Err())
	})
}
```

```output
=== RUN   TestDeadline
    deadline_test.go:16: elapsed: 5s context deadline exceeded
--- PASS: TestDeadline (0.00s)
PASS
ok  	command-line-arguments	0.201s
```
