+++
title = "Goroutines and sync"
npc = "Master Ione Loomwright"
hello = [
  "Starting work at the same time is one word in Go. Knowing when it ended is the real craft.",
  "Whatever two hands touch, decide who holds it.",
]
after = "Well done. Every goroutine now has someone waiting for it, and every shared value has a guard."

[techniques.wait-for-every-goroutine-you-start]
name = "Wait for every goroutine you start"
desc = "A goroutine nobody waits for may never finish. Count it with a `WaitGroup`, or receive its result, before you leave."

[techniques.run-tests-with-race-detector]
name = "Run tests with the race detector"
desc = "Run `go test -race` in CI. It reports unsynchronized access while the code runs, even when the result looks right."

[techniques.guard-shared-data-with-a-mutex]
name = "A mutex guards the data, not the code"
desc = "Decide which data the lock protects, and take it on every path that reads or writes that data."
+++

# Starting and waiting

- `go f()` starts a goroutine.
- `main` does not wait for it.
- `sync.WaitGroup` does the waiting.

## ideia.md

```md
# Starting and waiting
- `go f()` runs `f` in a new goroutine and returns at once.
- When `main` returns, the program ends, and goroutines still running are dropped.
- `sync.WaitGroup` counts work: `Add` before `go`, `Done` when it ends, `Wait` to block until zero.
- Since Go 1.25, `wg.Go(f)` does the `Add` and the `Done` for you.
- The order in which goroutines run is not fixed.
- Give each goroutine its own slot of a slice, then print after `Wait`.
- See the docs of `sync` and the "Go 1.25 Release Notes".
```

```notes
3 = "Returning from `main` ends everything."
5 = "One call instead of three."
7 = "No two goroutines write the same slot."
```

## no_wait.go

```go
package main

import (
	"fmt"
	"time"
)

func main() {
	go func() {
		time.Sleep(time.Second)
		fmt.Println("report sent")
	}()
	fmt.Println("main is done")
}
```

```output
main is done
```

```notes
9 = "Started and forgotten."
13 = "The program ends here."
```

## wait_group.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	words := []string{"oak", "ash", "elm"}
	sizes := make([]int, len(words))
	var wg sync.WaitGroup
	for i, w := range words {
		wg.Go(func() {
			sizes[i] = len(w)
		})
	}
	wg.Wait()
	fmt.Println(sizes)
}
```

```output
[3 3 3]
```

```notes
13 = "Go 1.25: starts and counts."
14 = "Each one has its own slot."
17 = "Nothing is read before this."
```

## trap_add.go

{{quiz:c1-trap-1}}

# Data races

- Two goroutines, one variable.
- At least one of them writes.
- The race detector finds it.

## ideia.md

```md
# Data races
- A data race: two goroutines touch the same memory with no synchronization, and one writes.
- `n++` is three steps: read, add, write. Two goroutines can read the same old value.
- Then one update is lost. It does not happen every time, so a lesson cannot print it.
- A racy program can also do worse than lose a count.
- `go test -race` and `go run -race` watch memory accesses while the code runs.
- The detector sees only the code that actually ran, so tests must reach it.
- A map written by two goroutines can stop the whole process with a fatal error.
- See the Go docs, "Data Race Detector".
```

```notes
3 = "Read, add, write: three steps."
6 = "Run it in CI, not only on your machine."
7 = "No execution, no report."
```

## racy_count.go

```go
package main

import (
	"fmt"
	"sync"
	"time"
)

func main() {
	var wg sync.WaitGroup
	hits := 0
	wg.Go(func() {
		hits++
	})
	wg.Go(func() {
		time.Sleep(100 * time.Millisecond)
		hits++
	})
	wg.Wait()
	fmt.Println("done", hits > 0)
}
```

```output
done true
==================
WARNING: DATA RACE
Read at 0x0 by goroutine N:
  main.main.func2()
      racy_count.go:17 +0x0

Previous write at 0x0 by goroutine N:
  main.main.func1()
      racy_count.go:13 +0x0

Goroutine 8 (running) created at:
  sync.(*WaitGroup).Go()
      $GOROOT/src/sync/waitgroup.go:238 +0x0

Goroutine 7 (finished) created at:
  sync.(*WaitGroup).Go()
      $GOROOT/src/sync/waitgroup.go:238 +0x0
==================
Found 1 data race(s)
exit status 66
```

```notes
16 = "A pause is not synchronization."
19 = "Waiting does not remove the race between them."
```

## own_slots.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var wg sync.WaitGroup
	counts := make([]int, 2)
	for i := range 2 {
		wg.Go(func() {
			for range 1000 {
				counts[i]++
			}
		})
	}
	wg.Wait()
	fmt.Println(counts[0] + counts[1])
}
```

```output
2000
```

```notes
14 = "Private slot, no sharing."
19 = "Summed only after `Wait`."
```

## incident_visits.log

{{quiz:c2-incident-1}}

# Mutexes and atomics

- `sync.Mutex` lets one goroutine in.
- `sync.RWMutex` lets many readers in.
- Atomic types fit single values.

## ideia.md

```md
# Mutexes and atomics
- A `sync.Mutex` has `Lock` and `Unlock`, plus `TryLock` that does not wait. While one holds it, others wait.
- Write `defer mu.Unlock()` right after `Lock`, so every return releases it.
- A mutex protects data: keep them side by side in one struct.
- Reads need the lock too.
- Go mutexes are not reentrant: locking twice in one goroutine blocks forever.
- `sync.RWMutex` allows many `RLock` holders, or one writer.
- `atomic.Int64` gives safe `Add` and `Load` for one number, with no lock.
- See the docs of `sync` and `sync/atomic`.
```

```notes
4 = "The lock and its data travel together."
6 = "A method that locks must not call another that locks."
```

## safe_tally.go

```go
package main

import (
	"fmt"
	"sync"
)

type Tally struct {
	mu     sync.Mutex
	counts map[string]int
}

func (t *Tally) Add(k string) {
	t.mu.Lock()
	defer t.mu.Unlock()
	t.counts[k]++
}

func main() {
	t := &Tally{counts: map[string]int{}}
	var wg sync.WaitGroup
	for range 100 {
		wg.Go(func() { t.Add("vote") })
	}
	wg.Wait()
	fmt.Println(t.counts["vote"])
}
```

```output
100
```

```notes
9 = "It guards the map below."
13 = "Pointer receiver: the mutex is never copied."
15 = "Released on every path."
```

## atomic_hits.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	var hits atomic.Int64
	var wg sync.WaitGroup
	for range 500 {
		wg.Go(func() { hits.Add(1) })
	}
	wg.Wait()
	fmt.Println(hits.Load())
}
```

```output
500
```

```notes
10 = "A type whose zero value is ready."
16 = "Read through the same type."
```

## incident_lock.log

{{quiz:c3-incident-1}}

# Run it only once

- `sync.Once` runs a function once.
- `sync.OnceValue` keeps its result.
- A mutex and a map are often clearest.

## ideia.md

```md
# Run it only once
- `once.Do(f)` runs `f` on the first call. Later calls wait for it and do nothing.
- This gives safe lazy setup without your own flag and lock.
- `sync.OnceValue(f)` returns a function that computes once and then repeats the value.
- `sync.Map` suits keys written once and read often, or goroutines on separate keys.
- Its values are `any`, so you lose the types of a normal map.
- For most code, a plain map next to a mutex is easier to read.
- See the docs of `sync`.
```

```notes
2 = "The first caller does the work."
7 = "Start with the simple one."
```

## load_once.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	rates := sync.OnceValue(func() int {
		fmt.Println("loading rates")
		return 7
	})
	var wg sync.WaitGroup
	for range 3 {
		wg.Go(func() { rates() })
	}
	wg.Wait()
	fmt.Println(rates())
}
```

```output
loading rates
7
```

```notes
9 = "Nothing runs yet."
10 = "Printed a single time."
18 = "The stored value."
```

## seen_map.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var seen sync.Map
	_, loaded := seen.LoadOrStore("ana", 1)
	fmt.Println(loaded)
	_, loaded = seen.LoadOrStore("ana", 2)
	fmt.Println(loaded)
	v, ok := seen.Load("ana")
	fmt.Println(v, ok)
}
```

```output
false
true
1 true
```

```notes
10 = "Stored now: `false`."
12 = "Already there: the old value stays."
```

## incident_setup.log

{{quiz:c4-incident-1}}

# Extra: the memory model

- A write is not visible by luck.
- Synchronization orders events.
- Passing data can replace sharing it.

## ideia.md

```md
# Extra: the memory model
- The Go memory model says when one goroutine is sure to see the writes of another.
- The key idea is "happens before": a synchronization event orders what came before and after it.
- A send on a channel happens before the matching receive completes.
- `Unlock` happens before the next `Lock` returns, and `Done` before `Wait` returns.
- A flag in a plain variable promises nothing: looping on it may never end.
- Go also suggests passing data through channels instead of sharing variables.
- See the Go docs, "The Go Memory Model" and "Share Memory By Communicating".
- In Lambdaria, one task owns each room: `crates/server/src/room.rs`. Compare `rust-threads-send-sync`.
```

```notes
6 = "No synchronization, no promise."
7 = "Hand over the value and the ownership."
```

## publish_then_read.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var wg sync.WaitGroup
	var price int
	wg.Go(func() {
		price = 42
	})
	wg.Wait()
	fmt.Println(price)
}
```

```output
42
```

```notes
12 = "Written by the goroutine."
14 = "The write is visible from here on."
```

## hand_over.go

```go
package main

import "fmt"

func main() {
	results := make(chan []string)
	go func() {
		list := []string{"nail", "rope"}
		results <- list
	}()
	fmt.Println(<-results)
}
```

```output
[nail rope]
```

```notes
9 = "The goroutine stops using it here."
11 = "The receiver now owns it."
```
