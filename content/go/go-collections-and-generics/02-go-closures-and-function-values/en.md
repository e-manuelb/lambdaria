+++
title = "Closures and function values"
npc = "Master Casimir Holdfast"
hello = [
  "Sit down. A function is a value here: you can store it, pass it on and hand it back.",
  "The ones written inline remember what surrounds them. Learn what they hold, and they will serve you well.",
]
after = "Good work. Say how to order with cmp.Compare, know which variable each closure holds, and offer settings as options."

[techniques.compare-with-cmp-in-sortfunc]
name = "Sort with a comparison function"
desc = "Give `slices.SortFunc` a function that returns a negative number, zero or a positive number. `cmp.Compare` builds that answer from two values."

[techniques.capture-a-per-iteration-copy]
name = "Capture a variable of its own"
desc = "A closure holds the variable, not the value it had. Give each closure its own variable: a new one per iteration, or a copy made just before."

[techniques.use-functional-options]
name = "Functional options for optional settings"
desc = "Pass required arguments plainly and the rest as `...Option`, each option being a function that changes the configuration. Defaults stay in one place."
+++

# Functions are values

- A function has a type and can be stored or passed.
- A function literal has no name.
- `slices.SortFunc` takes a function that compares.

## ideia.md

```md
# Functions are values
- A function type lists parameters and results. `type Price func(int) int` gives it a name.
- A function literal, written without a name, can be assigned to a variable or passed straight into a call.
- `slices.SortFunc(s, f)` sorts with your comparison: `f(a, b)` is negative when `a` goes first, positive when `b` does, and zero when they tie.
- `cmp.Compare(x, y)` returns exactly that for numbers and strings. Swap `x` and `y` for descending order.
- The older `sort.Slice` takes a `less` function over two positions, and returns `bool`.
- See the Go spec, "Function types" and "Function literals", and the packages `cmp` and `slices`.
```

```notes
3 = "A literal is a value like any other."
4 = "Three answers, not a yes or no."
6 = "Positions, not elements."
```

## price_rules.go

```go
package main

import "fmt"

type Price func(int) int

func apply(p int, rules []Price) int {
	for _, rule := range rules {
		p = rule(p)
	}
	return p
}

func main() {
	half := func(p int) int { return p / 2 }
	fee := func(p int) int { return p + 3 }
	fmt.Println(apply(100, []Price{half, fee}))
	fmt.Println(apply(100, []Price{fee, half}))
}
```

```output
53
51
```

```notes
5 = "A named function type."
15 = "A function literal stored in a variable."
17 = "The order of the rules matters."
```

## sort_players.go

```go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type Player struct {
	Name  string
	Score int
}

func main() {
	team := []Player{{"ana", 7}, {"bia", 9}, {"caio", 8}}
	slices.SortFunc(team, func(a, b Player) int {
		return cmp.Compare(b.Score, a.Score)
	})
	fmt.Println(team)
}
```

```output
[{bia 9} {caio 8} {ana 7}]
```

```notes
17 = "A literal passed straight to the call."
18 = "`b` before `a`: highest score first."
```

# Closures

- A literal can use variables around it.
- It captures the variable, not a copy of its value.
- The variable lives as long as the closure does.

## ideia.md

```md
# Closures
- A function literal that uses a variable from outside is a closure.
- It holds the variable itself. A later change is seen by the closure, and a change made inside it is seen outside.
- The variable stays alive while some closure can still reach it, even after the function that declared it returned.
- Each call of the outer function makes a new variable, so two closures from two calls do not interfere.
- See the Go spec, "Function literals".
```

```notes
3 = "Read at call time, not at creation time."
4 = "A counter can live on like this."
5 = "Separate calls, separate state."
```

## counter.go

```go
package main

import "fmt"

func newCounter() func() int {
	n := 0
	return func() int {
		n++
		return n
	}
}

func main() {
	a, b := newCounter(), newCounter()
	fmt.Println(a(), a(), a())
	fmt.Println(b())
}
```

```output
1 2 3
1
```

```notes
6 = "`n` outlives `newCounter`."
14 = "Two calls, two variables."
```

## captures_variable.go

```go
package main

import "fmt"

func main() {
	greeting := "hello"
	say := func() { fmt.Println(greeting) }
	say()
	greeting = "bye"
	say()
}
```

```output
hello
bye
```

```notes
7 = "Nothing is copied here."
9 = "The closure sees the new value."
```

## trap_late_change.go

{{quiz:c2-trap-1}}

# Loop variables

- Since Go 1.22 each iteration has a new variable.
- A variable declared before the loop is one for all.
- The `go` line in `go.mod` decides which rule applies.

## ideia.md

```md
# Loop variables
- Since Go 1.22, a variable declared by a `for` loop is new on every iteration, so each closure keeps its own.
- Before that, one variable served the whole loop, and closures that ran later all saw its last value.
- The old fix was `v := v` inside the loop: a copy that belongs to that iteration.
- The rule follows the `go` line in `go.mod`, not the toolchain you installed: a module that says `go 1.21` keeps the old behaviour.
- A variable declared before the loop is still one variable.
- See the Go docs, "Fixing For Loops in Go 1.22".
```

```notes
2 = "The default in current modules."
4 = "You will still meet it in old code."
5 = "Check the module before you trust the loop."
6 = "The new rule covers only the loop's own variables."
```

## per_iteration.go

```go
package main

import "fmt"

func main() {
	var jobs []func()
	for i := range 3 {
		jobs = append(jobs, func() { fmt.Print(i, " ") })
	}
	for _, job := range jobs {
		job()
	}
	fmt.Println()
}
```

```output
0 1 2 
```

```notes
7 = "A new `i` each time round."
11 = "Run after the loop ended."
```

## shared_variable.go

```go
package main

import "fmt"

func main() {
	var jobs []func()
	var i int
	for i = 0; i < 3; i++ {
		jobs = append(jobs, func() { fmt.Print(i, " ") })
	}
	for _, job := range jobs {
		job()
	}
	fmt.Println()
}
```

```output
3 3 3 
```

```notes
7 = "Declared outside, so there is only one."
12 = "All three read the final value."
```

## incident_workers.log

{{quiz:c3-incident-1}}

# Options and method values

- Optional settings can be functions.
- The constructor applies them over the defaults.
- `obj.Method` is a function value.

## ideia.md

```md
# Options and method values
- With many settings, a long list of parameters is hard to read and easy to swap.
- Functional options: a type such as `type Option func(*Server)`, one constructor per setting (`WithPort`), and a last parameter `opts ...Option`.
- The constructor fills the defaults first and then runs each option on the value.
- `obj.Method` without the call is a method value: a function already bound to `obj`.
- With a value receiver the object is copied when the method value is made. With a pointer receiver it holds the pointer.
- See the Go docs, "Effective Go".
```

```notes
3 = "A new setting adds no parameter to old calls."
5 = "The receiver is bound now, the call happens later."
6 = "This decides whether later changes show."
```

## options.go

```go
package main

import "fmt"

type Server struct {
	Addr    string
	Timeout int
	Retries int
}

type Option func(*Server)

func WithTimeout(s int) Option {
	return func(srv *Server) { srv.Timeout = s }
}

func NewServer(addr string, opts ...Option) Server {
	srv := Server{Addr: addr, Timeout: 30, Retries: 3}
	for _, opt := range opts {
		opt(&srv)
	}
	return srv
}

func main() {
	fmt.Println(NewServer("a:80"))
	fmt.Println(NewServer("b:80", WithTimeout(5)))
}
```

```output
{a:80 30 3}
{b:80 5 3}
```

```notes
14 = "The option is a closure over `s`."
18 = "Defaults in one place."
20 = "Each option changes what it names."
```

## method_value.go

```go
package main

import "fmt"

type Tally struct{ n int }

func (t Tally) Read() int   { return t.n }
func (t *Tally) Total() int { return t.n }

func main() {
	t := Tally{n: 1}
	read, total := t.Read, t.Total
	t.n = 5
	fmt.Println(read(), total())
}
```

```output
1 5
```

```notes
12 = "`read` copies `t` now, `total` keeps `&t`."
14 = "Only `total` sees the change."
```

## incident_constructor.log

{{quiz:c4-incident-1}}

# Extra: once, and what stays alive

- `sync.OnceFunc` runs a function a single time.
- A closure keeps everything it captures.
- Capture the small thing you need.

## ideia.md

```md
# Once, and what stays alive
- `sync.OnceFunc(f)` returns a function that calls `f` the first time and does nothing after that.
- A closure keeps what it captures for as long as the closure itself is reachable.
- Capturing one element through a big slice keeps the whole backing array alive.
- Copy what you need into a small variable first, and capture that.
- See the package `sync`.
```

```notes
2 = "Safe even when several callers race."
4 = "One index is enough to hold everything."
5 = "Then the big array can be collected."
```

## once_func.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	load := sync.OnceFunc(func() {
		fmt.Println("loading config")
	})
	load()
	load()
	fmt.Println("done")
}
```

```output
loading config
done
```

```notes
9 = "Wraps the literal."
13 = "The second call does nothing."
```

## kept_alive.go

```go
package main

import (
	"fmt"
	"runtime"
)

func bigHeap() bool {
	runtime.GC()
	var st runtime.MemStats
	runtime.ReadMemStats(&st)
	return st.HeapAlloc > 32<<20
}

func holdAll() func() byte {
	data := make([]byte, 64<<20)
	return func() byte { return data[0] }
}

func holdOne() func() byte {
	data := make([]byte, 64<<20)
	first := data[0]
	return func() byte { return first }
}

func main() {
	f := holdAll()
	fmt.Println("holdAll keeps it:", bigHeap())
	runtime.KeepAlive(f)
	f = holdOne()
	fmt.Println("holdOne keeps it:", bigHeap())
	runtime.KeepAlive(f)
}
```

```output
holdAll keeps it: true
holdOne keeps it: false
```

```notes
17 = "Reads one byte, holds 64 MB."
22 = "Copy the byte out first."
```

## incident_memory.log

{{quiz:c5-incident-1}}
