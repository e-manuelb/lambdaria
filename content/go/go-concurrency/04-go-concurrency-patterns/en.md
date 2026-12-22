+++
title = "Concurrency patterns"
npc = "Master Ottoline Gristwheel"
hello = [
  "One goroutine is easy. A mill has many, and each must know its work and its stop.",
  "Today we shape them: pools, lines, groups and gates.",
]
after = "Well ground. Your work is bounded, errors are heard, and no stage is left holding a value."

[techniques.bound-how-much-runs-at-once]
name = "Bound how much runs at once"
desc = "Use a fixed pool, `SetLimit` or a semaphore. A goroutine is cheap, but the thing it uses is not."

[techniques.use-errgroup-for-goroutines-that-fail]
name = "errgroup for goroutines that can fail"
desc = "`errgroup` waits for all, returns the first error and, with `WithContext`, tells the others to stop."

[techniques.drain-or-cancel-every-pipeline-stage]
name = "Drain or cancel every pipeline stage"
desc = "A stage that stops reading leaves the one before it stuck. Consume the rest, or cancel the context they all watch."
+++

# Worker pools

- A fixed number of workers.
- Jobs arrive on a channel.
- Close it to end the pool.

## ideia.md

```md
# Worker pools
- A worker pool is `n` goroutines that each `range` over the same channel of jobs.
- Each job goes to exactly one worker.
- The producer closes the jobs channel, and the loops end.
- A second goroutine waits for the workers and then closes the results.
- Results arrive in any order: sort them, or give each job its own slot.
- Starting one goroutine per item has no limit at all.
- See the Go docs, "Go Concurrency Patterns: Pipelines and cancellation".
```

```notes
2 = "The workers, not the jobs, set the limit."
5 = "Closing before they finish would panic."
```

## worker_pool.go

```go
package main

import (
	"fmt"
	"slices"
	"sync"
)

func main() {
	jobs := make(chan int)
	out := make(chan int)
	var wg sync.WaitGroup
	for range 3 {
		wg.Go(func() {
			for j := range jobs {
				out <- j * j
			}
		})
	}
	go func() {
		for i := 1; i <= 6; i++ {
			jobs <- i
		}
		close(jobs)
	}()
	go func() {
		wg.Wait()
		close(out)
	}()
	var squares []int
	for v := range out {
		squares = append(squares, v)
	}
	slices.Sort(squares)
	fmt.Println(squares)
}
```

```output
[1 4 9 16 25 36]
```

```notes
13 = "Three workers, no matter how many jobs."
24 = "Ends the workers."
34 = "The arrival order is not fixed."
```

## pool_slots.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	words := []string{"salt", "oil", "bread", "fig"}
	sizes := make([]int, len(words))
	next := make(chan int)
	var wg sync.WaitGroup
	for range 2 {
		wg.Go(func() {
			for i := range next {
				sizes[i] = len(words[i])
			}
		})
	}
	for i := range words {
		next <- i
	}
	close(next)
	wg.Wait()
	fmt.Println(sizes)
}
```

```output
[4 3 5 3]
```

```notes
11 = "Send indexes, not values."
16 = "Each index is used once."
```

## trap_unbounded.go

{{quiz:c1-trap-1}}

# Pipelines

- Stages joined by channels.
- Each stage closes its output.
- Cancel stops the whole line.

## ideia.md

```md
# Pipelines
- A pipeline is a chain of stages: each reads a channel, does its work and writes another.
- A stage owns its output channel, so it closes it when its input ends.
- Several stages reading one channel is fan-out; merging their outputs is fan-in.
- If a reader stops early, the writer before it blocks on its next send.
- Give every stage a context, and put each send in a `select` with `ctx.Done()`.
- Canceling then releases them all. Draining the channel also works when it ends.
- See the Go docs, "Advanced Go Concurrency Patterns".
```

```notes
3 = "The writer closes, never the reader."
5 = "This is the usual pipeline leak."
```

## pipeline.go

```go
package main

import "fmt"

func source(nums ...int) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for _, n := range nums {
			out <- n
		}
	}()
	return out
}

func double(in <-chan int) <-chan int {
	out := make(chan int)
	go func() {
		defer close(out)
		for n := range in {
			out <- n * 2
		}
	}()
	return out
}

func main() {
	total := 0
	for v := range double(source(1, 2, 3)) {
		total += v
	}
	fmt.Println(total)
}
```

```output
12
```

```notes
8 = "Each stage closes its own output."
29 = "Stages compose like functions."
```

## stop_early.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
)

func count(ctx context.Context, wg *sync.WaitGroup) <-chan int {
	out := make(chan int)
	wg.Go(func() {
		defer close(out)
		for i := 1; ; i++ {
			select {
			case out <- i:
			case <-ctx.Done():
				return
			}
		}
	})
	return out
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	var wg sync.WaitGroup
	nums := count(ctx, &wg)
	for range 3 {
		fmt.Println(<-nums)
	}
	cancel()
	wg.Wait()
	fmt.Println("stage ended")
}
```

```output
1
2
3
stage ended
```

```notes
16 = "The exit for an abandoned send."
31 = "Tells the producer to stop."
```

## incident_import.log

{{quiz:c2-incident-1}}

# errgroup

- Run goroutines that can fail.
- `Wait` returns the first error.
- `SetLimit` bounds the work.

## ideia.md

```md
# errgroup
- `golang.org/x/sync/errgroup` is a `WaitGroup` for functions that return `error`.
- `g.Go(f)` starts `f`, and `g.Wait()` returns the first non-nil error.
- `g, ctx := errgroup.WithContext(parent)` cancels `ctx` when one function fails.
- The others must watch `ctx`, or they run to the end anyway.
- `g.SetLimit(n)` lets at most `n` functions run; `g.Go` waits for a slot.
- A zero `errgroup.Group` works when no context is needed.
- See the docs of `golang.org/x/sync/errgroup`.
```

```notes
3 = "Later errors are not reported."
6 = "The limit is on goroutines alive."
```

## first_error.go

```go
package main

import (
	"context"
	"errors"
	"fmt"

	"golang.org/x/sync/errgroup"
)

func main() {
	g, ctx := errgroup.WithContext(context.Background())
	stopped := false
	g.Go(func() error {
		return errors.New("mirror is down")
	})
	g.Go(func() error {
		<-ctx.Done()
		stopped = true
		return ctx.Err()
	})
	fmt.Println(g.Wait())
	fmt.Println(stopped)
}
```

```output
mirror is down
true
```

```notes
12 = "One failure cancels `ctx`."
18 = "This one stops because of the other."
22 = "The first error, not the cancellation."
```

## set_limit.go

```go
package main

import (
	"fmt"
	"sync/atomic"
	"time"

	"golang.org/x/sync/errgroup"
)

func main() {
	var g errgroup.Group
	g.SetLimit(2)
	var now, peak atomic.Int64
	for range 6 {
		g.Go(func() error {
			n := now.Add(1)
			for old := peak.Load(); n > old; old = peak.Load() {
				peak.CompareAndSwap(old, n)
			}
			time.Sleep(50 * time.Millisecond)
			now.Add(-1)
			return nil
		})
	}
	fmt.Println(g.Wait(), peak.Load())
}
```

```output
<nil> 2
```

```notes
13 = "Never more than two at once."
26 = "The highest number seen running."
```

## incident_report.log

{{quiz:c3-incident-1}}

# Semaphores and backpressure

- A semaphore counts free slots.
- A buffered channel can be one.
- Full means the producer waits.

## ideia.md

```md
# Semaphores and backpressure
- A semaphore lets up to `n` goroutines pass at once.
- With a channel: `slots := make(chan struct{}, n)`, send to take a slot, receive to give it back.
- `golang.org/x/sync/semaphore` adds weights: a heavy task may take more than one unit.
- `Acquire(ctx, n)` waits and can be canceled; `TryAcquire` returns at once.
- Backpressure: when the queue is bounded and full, the sender slows down instead of piling up.
- Size the limit by what it protects, such as the database connections.
- See the docs of `golang.org/x/sync/semaphore`.
```

```notes
3 = "The buffer size is the limit."
6 = "Waiting is better than running out of memory."
```

## channel_gate.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

func main() {
	slots := make(chan struct{}, 3)
	var now, peak atomic.Int64
	var wg sync.WaitGroup
	for range 8 {
		slots <- struct{}{}
		wg.Go(func() {
			defer func() { <-slots }()
			n := now.Add(1)
			for old := peak.Load(); n > old; old = peak.Load() {
				peak.CompareAndSwap(old, n)
			}
			time.Sleep(50 * time.Millisecond)
			now.Add(-1)
		})
	}
	wg.Wait()
	fmt.Println(peak.Load())
}
```

```output
3
```

```notes
15 = "Takes a slot; waits when all are taken."
17 = "Gives it back on every path."
```

## weighted.go

```go
package main

import (
	"context"
	"fmt"

	"golang.org/x/sync/semaphore"
)

func main() {
	memory := semaphore.NewWeighted(10)
	ctx := context.Background()
	if err := memory.Acquire(ctx, 7); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(memory.TryAcquire(4))
	fmt.Println(memory.TryAcquire(3))
	memory.Release(7)
	fmt.Println(memory.TryAcquire(4))
}
```

```output
false
true
true
```

```notes
13 = "Blocks until there is room."
17 = "Only 3 units are free."
```

## incident_batch.log

{{quiz:c4-incident-1}}

# Extra: graceful shutdown

- Stop accepting, then finish.
- Close the jobs, wait the pool.
- Give shutdown a limit.

## ideia.md

```md
# Extra: graceful shutdown
- A graceful shutdown stops new work first and lets the running work finish.
- For a pool: the producer stops and closes the jobs channel, and the workers drain it.
- Then `wg.Wait()` returns when the last job ended.
- Do not wait forever: put a time limit on the wait with a context.
- The idea of `singleflight` (also in `x/sync`) is to share one call among callers who ask for the same key at once.
- See the Go docs, "Advanced Go Concurrency Patterns".
- Compare Tokio tasks and `JoinSet` in Rust.
```

```notes
3 = "Closing the input is the stop signal."
5 = "A stuck job must not block the exit."
```

## shutdown.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	jobs := make(chan int, 10)
	var wg sync.WaitGroup
	var mu sync.Mutex
	finished := 0
	wg.Go(func() {
		for range jobs {
			mu.Lock()
			finished++
			mu.Unlock()
		}
	})
	for i := range 4 {
		jobs <- i
	}
	close(jobs)
	wg.Wait()
	fmt.Println("finished", finished)
}
```

```output
finished 4
```

```notes
23 = "No new work after this."
24 = "Everything queued still runs."
```

## wait_with_limit.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
	"time"
)

func main() {
	var wg sync.WaitGroup
	wg.Go(func() { time.Sleep(2 * time.Second) })
	done := make(chan struct{})
	go func() {
		wg.Wait()
		close(done)
	}()
	ctx, cancel := context.WithTimeout(context.Background(), 50*time.Millisecond)
	defer cancel()
	select {
	case <-done:
		fmt.Println("clean exit")
	case <-ctx.Done():
		fmt.Println("gave up:", ctx.Err())
	}
}
```

```output
gave up: context deadline exceeded
```

```notes
15 = "Turns the wait into a channel."
23 = "The limit for shutting down."
```
