+++
title = "Iterators"
npc = "Master Lia Stream"
hello = [
  "Sit by the river. Here the water comes one bucket at a time, and only when you ask.",
  "You will learn to write whoever hands out the buckets, to stop when told and to close what you opened.",
]
after = "Well done. Stop when yield says no, always call the stop of a pull iterator, and filter before gathering everything in memory."

[techniques.stop-when-yield-returns-false]
name = "Stop when yield returns false"
desc = "Every call is `if !yield(v) { return }`. After a `false`, the iterator must hand out nothing more."

[techniques.stop-pull-iterators]
name = "Stop pull iterators"
desc = "Write `defer stop()` right after `iter.Pull`, so the iterator finishes even when you leave before the end."

[techniques.filter-lazily-before-collecting]
name = "Filter before collecting"
desc = "Compose iterators that filter and only then call `slices.Collect`, so memory holds only what matters."
+++

# Range over a function

- An iterator is a function that calls `yield` for each value.
- `for v := range it` works since Go 1.23.

## ideia.md

```md
# Range over a function
- Since Go 1.23, `range` accepts a function shaped like `func(yield func(V) bool)`.
- `iter.Seq[V]` names that shape; `iter.Seq2[K, V]` hands out pairs.
- The `for` body becomes `yield`: each call runs one turn.
- The function returning the iterator is usually a closure, which keeps its arguments.
- See the Go blog, "Range Over Function Types", and package `iter`.
```

```notes
3 = "The number of `range` variables follows `yield`."
4 = "The compiler wires it up for you."
```

## countdown.go

```go
package main

import (
	"fmt"
	"iter"
)

func Countdown(from int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for n := from; n > 0; n-- {
			if !yield(n) {
				return
			}
		}
	}
}

func main() {
	for n := range Countdown(3) {
		fmt.Println(n)
	}
}
```

```output
3
2
1
```

```notes
9 = "Returns the function; nothing runs yet."
11 = "Hands out a value and asks whether to go on."
20 = "The loop body receives each value."
```

## pairs.go

```go
package main

import (
	"fmt"
	"iter"
	"strings"
)

func Lines(text string) iter.Seq2[int, string] {
	return func(yield func(int, string) bool) {
		for i, line := range strings.Split(text, ";") {
			if !yield(i+1, line) {
				return
			}
		}
	}
}

func main() {
	for n, line := range Lines("red;green;blue") {
		fmt.Println(n, line)
	}
}
```

```output
1 red
2 green
3 blue
```

```notes
9 = "Two values at a time."
12 = "Numbering starts at 1."
20 = "Two variables in the `range`."
```

# Leaving early

- `break` makes `yield` return `false`.
- One that goes on after that causes a panic.

## ideia.md

```md
# Leaving early
- When the `for` is left by `break` or `return`, `yield` returns `false`.
- The iterator must stop at once: calling `yield` again causes a runtime panic.
- The safe form is `if !yield(v) { return }` at every call.
- Pending cleanup, such as `defer`, runs when the iterator returns.
- In nested loops, leave the whole function, not just the inner loop.
```

```notes
3 = "The panic comes from the runtime, not the compiler."
4 = "One line that avoids the problem."
```

## early_exit.go

```go
package main

import "fmt"

func numbers(yield func(int) bool) {
	for n := 1; n <= 5; n++ {
		more := yield(n)
		fmt.Println("yield", n, "returned", more)
		if !more {
			return
		}
	}
}

func main() {
	for n := range numbers {
		if n == 2 {
			break
		}
	}
	fmt.Println("after the loop")
}
```

```output
yield 1 returned true
yield 2 returned false
after the loop
```

```notes
7 = "The result of `yield` says what the loop wants."
18 = "This `break` becomes `false` in there."
```

## ignores_yield.go

```go
package main

import "fmt"

func stubborn(yield func(string) bool) {
	yield("first")
	yield("second")
}

func main() {
	for s := range stubborn {
		fmt.Println(s)
		break
	}
}
```

```output
first
panic: runtime error: range function continued iteration after function for loop body returned false

goroutine N [running]:
main.main-range1(...)
	ignores_yield.go:11
main.stubborn(...)
	ignores_yield.go:7
main.main()
	ignores_yield.go:11 +0x0
exit status 2
```

```notes
6 = "The result is ignored."
7 = "A second call after the `break`."
```

## trap_grid.go

{{quiz:c2-trap-1}}

## incident_panic.log

{{quiz:c2-incident-1}}

# Library iterators

- `slices`, `maps` and `strings` already ship iterators.
- `slices.Collect` and `slices.Sorted` gather everything into a slice.

## ideia.md

```md
# Library iterators
- `slices.All` hands out index and value; `slices.Values` only values.
- `maps.Keys` and `maps.Values` come in random order: sort when order matters.
- `slices.Sorted(maps.Keys(m))` collects and sorts in one line.
- `strings.SplitSeq` hands out the pieces one by one, without building the whole slice.
- Collecting everything to filter afterwards spends memory on what will be thrown away.
```

```notes
3 = "Never print map keys unsorted."
5 = "Handy for big lines."
```

## standard.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	stock := map[string]int{"pear": 4, "apple": 7, "fig": 1}
	names := slices.Sorted(maps.Keys(stock))
	fmt.Println(names)
	for i, name := range slices.All(names) {
		fmt.Println(i, name, stock[name])
	}
	counts := slices.Collect(maps.Values(stock))
	slices.Sort(counts)
	fmt.Println(counts)
}
```

```output
[apple fig pear]
0 apple 7
1 fig 1
2 pear 4
[1 4 7]
```

```notes
11 = "Sorted keys in a slice."
13 = "Index and value together."
16 = "`Values` also follows random order."
```

## split.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	line := "ok,ok,fail,ok"
	for field := range strings.SplitSeq(line, ",") {
		fmt.Println(field)
		if field == "fail" {
			break
		}
	}
}
```

```output
ok
ok
fail
```

```notes
10 = "No slice is built."
13 = "The `break` ends the splitting."
```

## incident_memory.log

{{quiz:c3-incident-1}}

# Pull iterators

- `iter.Pull` trades the `for` for `next` whenever you like.
- Every `iter.Pull` needs its `stop`.

## ideia.md

```md
# Pull iterators
- `next, stop := iter.Pull(seq)` turns a push iterator into a pull one.
- `next` returns the value and `ok`; past the end, the zero value and `false`.
- It serves to consume two sequences together or read one item at a time.
- The iterator stays suspended between calls, in a coroutine of its own.
- `stop` finishes it: without it, an unexhausted iterator stays stuck, holding whatever it holds.
```

```notes
5 = "It does not run by itself."
6 = "Put it in a `defer`."
```

## pull.go

```go
package main

import (
	"fmt"
	"iter"
	"slices"
)

func main() {
	next, stop := iter.Pull(slices.Values([]int{10, 20}))
	defer stop()
	for range 3 {
		v, ok := next()
		fmt.Println(v, ok)
	}
}
```

```output
10 true
20 true
0 false
```

```notes
10 = "Two functions: advance and finish."
11 = "Finishes even on early exit."
12 = "On the third turn, nothing is left."
```

## stop.go

```go
package main

import (
	"fmt"
	"iter"
)

func rows(yield func(int) bool) {
	defer fmt.Println("cursor closed")
	for n := 1; yield(n); n++ {
	}
}

func main() {
	next, stop := iter.Pull(iter.Seq[int](rows))
	v, _ := next()
	fmt.Println("got", v)
	stop()
	fmt.Println("done")
}
```

```output
got 1
cursor closed
done
```

```notes
9 = "Runs when the iterator returns."
10 = "An iterator with no end of its own."
18 = "`stop` makes `yield` return `false`."
```

## incident_goroutines.log

{{quiz:c4-incident-1}}

# Extra: trees and laziness

- Your own collection can expose `All()`.
- Iterators work only when asked.

## ideia.md

```md
# Extra: trees and laziness
- By convention, an `All()` method returns the iterator of your own collection.
- In a tree, the recursive walk returns `false` to tell the upper levels.
- Without passing the `false` up, later branches would call `yield` again.
- A filter returning another iterator does nothing until the `for` starts.
- Building a slice does all the work up front; the iterator does it on demand.
```

```notes
3 = "The `bool` climbs up the recursion."
5 = "Laziness in the good sense."
```

## tree.go

```go
package main

import (
	"fmt"
	"iter"
)

type Tree struct {
	left, right *Tree
	value       int
}

func (t *Tree) All() iter.Seq[int] {
	return func(yield func(int) bool) { t.walk(yield) }
}

func (t *Tree) walk(yield func(int) bool) bool {
	if t == nil {
		return true
	}
	return t.left.walk(yield) && yield(t.value) && t.right.walk(yield)
}

func main() {
	root := &Tree{value: 5, left: &Tree{value: 3}, right: &Tree{value: 8}}
	for v := range root.All() {
		fmt.Println(v)
		if v == 5 {
			break
		}
	}
}
```

```output
3
5
```

```notes
13 = "It only exposes the iterator."
21 = "`&&` halts at the first `false`."
29 = "After 5, the 8 is not even visited."
```

## lazy.go

```go
package main

import (
	"fmt"
	"iter"
	"slices"
)

func Filter[T any](s iter.Seq[T], keep func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		for v := range s {
			if keep(v) && !yield(v) {
				return
			}
		}
	}
}

func main() {
	even := Filter(slices.Values([]int{1, 2, 3, 4, 5, 6}), func(n int) bool {
		fmt.Println("check", n)
		return n%2 == 0
	})
	fmt.Println("nothing checked yet")
	for n := range even {
		fmt.Println("first even:", n)
		break
	}
}
```

```output
nothing checked yet
check 1
check 2
first even: 2
```

```notes
9 = "An iterator wrapping another."
12 = "Filters and honors `yield`."
24 = "Nothing has been tested yet."
```
