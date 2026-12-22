+++
title = "Escape analysis and allocations"
npc = "Master Damian Trunk"
hello = [
  "Everything that goes into the big trunk has to be swept later. Ask first whether it must go.",
  "Do not guess where a value lives: the compiler tells you.",
]
after = "The trunk is light. You read what the compiler says, reserve the right space and use a pool only after measuring."

[techniques.read-escape-analysis-before-guessing]
name = "Read escape analysis before guessing"
desc = "Run `go build -gcflags=-m` and see what really goes to the heap."

[techniques.return-small-structs-by-value]
name = "Return small structs by value"
desc = "A pointer to a small struct can cost an allocation that a copy does not."

[techniques.preallocate-in-hot-paths]
name = "Preallocate in hot paths"
desc = "If the size is known, give `make` a capacity and count with `AllocsPerRun`."

[techniques.pool-only-what-profiling-shows]
name = "Pool only what profiling shows"
desc = "`sync.Pool` reuses short-lived buffers; it is not a cache and the collector empties it."
+++

# Stack or heap

- The stack is cheap.
- The heap needs collecting.
- The compiler decides.

## ideia.md

```md
# Stack or heap
- A value lives on the goroutine stack or on the heap. On the stack it vanishes for free when the function returns.
- On the heap the garbage collector has to find it and free it.
- The compiler decides: if it cannot prove the value dies with the function, it escapes.
- `go build -gcflags=-m` shows the decision. `new` or `&` do not choose the place; what happens to the value does.
- In Rust, `Box` puts a value on the heap because you asked (see `rust-smart-pointers`); in Go the compiler decides.
```

```panel
kind = "table"
title = "Messages from -m"
header = [
  "Message",
  "Meaning",
]
rows = [
  ["moved to heap: x", "the variable went to the heap"],
  ["x escapes to heap", "the value there goes to the heap"],
  ["does not escape", "it may stay on the stack"],
  ["can inline", "the call may be inlined"],
]
```

## give_back.go

```go
package main

type Point struct{ X, Y int }

//go:noinline
func byValue() Point {
	p := Point{1, 2}
	return p
}

//go:noinline
func byPointer() *Point {
	p := Point{3, 4}
	return &p
}

func main() {
	a := byValue()
	b := byPointer()
	println(a.X + b.X)
}
```

```output
# command-line-arguments
./give_back.go:13:2: moved to heap: p
```

```notes
14 = "Only this version forces p to outlive the function."
```

## trap_pointer.go

{{quiz:c1-trap-1}}

# What escapes

- A returned pointer.
- A value in an interface.
- A closure that lives on.

## ideia.md

```md
# What escapes
- What outlives the function escapes: a returned or stored pointer, a variable that a returned closure uses.
- Storing a value in an interface, such as `any`, usually allocates a box for it.
- A slice of unknown size may show as `does not escape` and still go to the heap when it is large: only a small space stays on the stack.
```

## escapes.go

```go
package main

var kept any

//go:noinline
func keep(n int) {
	kept = n
}

//go:noinline
func counter() func() int {
	total := 0
	return func() int {
		total++
		return total
	}
}

//go:noinline
func size(n int) int {
	v := make([]int, n)
	return len(v)
}

func main() {
	keep(1000)
	println(counter()(), size(10))
}
```

```output
# command-line-arguments
./escapes.go:13:9: can inline counter.func1
./escapes.go:7:9: n escapes to heap
./escapes.go:12:2: moved to heap: total
./escapes.go:13:9: func literal escapes to heap
./escapes.go:21:11: make([]int, n) does not escape
```

```notes
7 = "The int is boxed into the interface."
12 = "The returned closure still uses total."
```

## incident_interface.log

{{quiz:c2-incident-1}}

# Counting allocations

- Measure before changing.
- `AllocsPerRun` counts.
- Capacity avoids copies.

## ideia.md

```md
# Counting allocations
- `testing.AllocsPerRun` runs a function many times and returns the average number of allocations. It is stable, unlike time.
- `append` on a full slice allocates a bigger block and copies everything.
- When the size is known, `make([]T, 0, n)` allocates once.
- A benchmark with `-benchmem` shows the same in `allocs/op`.
```

## count_test.go

```go
package main

import "testing"

var list []int

func TestAllocations(t *testing.T) {
	noCapacity := testing.AllocsPerRun(100, func() {
		var v []int
		for i := range 1000 {
			v = append(v, i)
		}
		list = v
	})
	withCapacity := testing.AllocsPerRun(100, func() {
		v := make([]int, 0, 1000)
		for i := range 1000 {
			v = append(v, i)
		}
		list = v
	})
	t.Log("without capacity:", noCapacity)
	t.Log("with capacity:", withCapacity)
}
```

```output
=== RUN   TestAllocations
    count_test.go:22: without capacity: 9
    count_test.go:23: with capacity: 1
--- PASS: TestAllocations (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
16 = "One allocation, no growth."
```

## incident_json.log

{{quiz:c3-incident-1}}

# sync.Pool

- Reuses short-lived objects.
- Collections empty it.
- It is not a cache.

## ideia.md

```md
# sync.Pool
- `sync.Pool` keeps temporary objects for reuse, such as buffers: `Get` takes one, `Put` returns it.
- The collector may drop what is stored, without telling you. After two collections nothing is left.
- A reused object comes with its old content: call `Reset`.
- It pays off only when a profile shows many equal allocations; otherwise it is extra code.
```

## labels.go

```go
package main

import (
	"bytes"
	"fmt"
	"runtime"
	"sync"
)

var buffers sync.Pool

func label(name string) string {
	buf, _ := buffers.Get().(*bytes.Buffer)
	if buf == nil {
		buf = new(bytes.Buffer)
	}
	buf.Reset()
	defer buffers.Put(buf)
	buf.WriteString("to: ")
	buf.WriteString(name)
	return buf.String()
}

func main() {
	fmt.Println(label("Ana"))
	fmt.Println(label("Bia"))
	runtime.GC()
	runtime.GC()
	fmt.Println("anything left:", buffers.Get() != nil)
}
```

```output
to: Ana
to: Bia
anything left: false
```

```notes
17 = "Clears the text from the last use."
29 = "After two collections the pool is empty."
```

## incident_pool.log

{{quiz:c4-incident-1}}

# Extra: inlining and PGO

- Small calls vanish.
- The compiler chooses.
- A profile helps the compiler.

## ideia.md

```md
# Extra: inlining and PGO
- Inlining puts the body of a small function where it is called; that can also keep a value from escaping.
- `-gcflags=-m` says which functions can be inlined.
- Go 1.27 uses size-specialized allocators that make small allocations faster; still, not allocating is better.
- PGO: a CPU profile saved as `default.pgo` guides the compiler on the next build.
```

## short.go

```go
package main

func double(n int) int { return n * 2 }

func main() {
	println(double(21))
}
```

```output
# command-line-arguments
./short.go:3:6: can inline double
./short.go:5:6: can inline main
./short.go:6:16: inlining call to double
```

```notes
6 = "The call was inlined here."
```
