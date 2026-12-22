+++
title = "Context, cancellation and leaks"
npc = "Master Sefa Hourglass"
hello = [
  "Work that nobody wants any more should stop. A `Context` is how you tell it.",
  "Pass it down, listen for it, and nothing lingers after you leave.",
]
after = "Well timed. Every call has a limit, every goroutine has a way out, and every cancel gets called."

[techniques.always-call-cancel]
name = "Always call cancel"
desc = "Write `defer cancel()` right after creating a context. It releases the timer and the children even when the work ends early."

[techniques.stop-goroutines-on-ctx-done]
name = "Watch ctx.Done wherever you block"
desc = "A goroutine that may wait needs a way out: a `select` with `ctx.Done()` next to each send or receive."

[techniques.set-a-timeout-on-every-remote-call]
name = "A timeout on every remote call"
desc = "A dependency may never answer. Derive a context with `WithTimeout` for each call, from the context of the request."
+++

# Passing a context

- `ctx` is the first parameter.
- `WithCancel` creates a stop signal.
- `defer cancel()` releases it.

## ideia.md

```md
# Passing a context
- A `context.Context` carries a cancellation signal, a deadline and request values.
- By convention it is the first parameter, named `ctx`, and it is not stored in a struct.
- `context.Background()` is the root, used in `main`, tests and startup.
- `ctx, cancel := context.WithCancel(parent)` makes a child you can stop.
- Canceling a parent cancels every child. Canceling a child leaves the parent alone.
- `ctx.Done()` is a channel closed on cancellation, and `ctx.Err()` says why.
- Calling `cancel` is safe more than once, and `go vet` warns when it is never called.
- See the Go docs, "Go Concurrency Patterns: Context".
```

```notes
3 = "Readers expect it there."
6 = "The tree runs one way."
```

## stop_worker.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
)

func work(ctx context.Context) {
	<-ctx.Done()
	fmt.Println("worker:", ctx.Err())
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	var wg sync.WaitGroup
	wg.Go(func() { work(ctx) })
	cancel()
	wg.Wait()
}
```

```output
worker: context canceled
```

```notes
10 = "Blocks until someone cancels."
18 = "This is the stop signal."
```

## greet_guest.go

```go
package main

import (
	"context"
	"fmt"
)

func greet(ctx context.Context, name string) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	fmt.Println("hello", name)
	return nil
}

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	fmt.Println(greet(ctx, "Rui"))
	cancel()
	fmt.Println(greet(ctx, "Lia"))
}
```

```output
hello Rui
<nil>
context canceled
```

```notes
8 = "The context comes first."
18 = "Release it on every path."
```

## incident_abandoned.log

{{quiz:c1-incident-1}}

# Deadlines and causes

- `WithTimeout` limits how long.
- `ctx.Err` says why it ended.
- A cause can say more.

## ideia.md

```md
# Deadlines and causes
- `context.WithTimeout(ctx, d)` cancels by itself after `d`. `WithDeadline` takes a moment in time.
- A child cannot live longer than its parent: the earlier limit wins.
- After the limit, `ctx.Err()` is `context.DeadlineExceeded`; after `cancel`, `context.Canceled`.
- `WithCancelCause` lets the caller of `cancel` give an error, read with `context.Cause(ctx)`.
- `ctx.Err()` still says `context.Canceled` in that case.
- A limit only works if the code being called watches the context.
- Still call `cancel` when the work ends before the limit: it frees the timer.
- See the docs of `context`.
```

```notes
4 = "Two errors, two reasons."
7 = "Nothing is stopped by force."
```

## slow_call.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"time"
)

func fetch(ctx context.Context) error {
	select {
	case <-time.After(2 * time.Second):
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

func main() {
	ctx, cancel := context.WithTimeout(context.Background(), 50*time.Millisecond)
	defer cancel()
	err := fetch(ctx)
	fmt.Println(err)
	fmt.Println(errors.Is(err, context.DeadlineExceeded))
}
```

```output
context deadline exceeded
true
```

```notes
14 = "The limit wins over the 2 s of work."
20 = "Far below the work, so the result is stable."
```

## give_reason.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
)

var errQuota = errors.New("quota used up")

func main() {
	ctx, cancel := context.WithCancelCause(context.Background())
	cancel(errQuota)
	fmt.Println(ctx.Err())
	fmt.Println(context.Cause(ctx))
}
```

```output
context canceled
quota used up
```

```notes
13 = "The reason travels with the cancel."
14 = "Still the generic one."
```

## trap_cancel.go

{{quiz:c2-trap-1}}

## incident_payment.log

{{quiz:c2-incident-1}}

# Goroutine leaks

- A blocked goroutine stays forever.
- `runtime.NumGoroutine` counts them.
- `ctx.Done` gives a way out.

## ideia.md

```md
# Goroutine leaks
- A goroutine leak: a goroutine that will never finish, because nothing will wake it.
- The usual case is a send with no receiver left, after the caller gave up.
- Each one keeps its stack and whatever it references, so memory grows.
- `runtime.NumGoroutine()` counts the live ones: a count that only rises is a warning.
- Wherever it may wait, add `case <-ctx.Done():` to a `select`.
- A buffer of one also lets a single answer be sent without a receiver.
- See the Go docs, "Go Concurrency Patterns: Pipelines and cancellation".
- In Lambdaria, `crates/server/src/limit.rs` holds the server limits.
```

```notes
3 = "The receiver left, the sender stays."
6 = "Every blocking point needs an exit."
```

## leaky_send.go

```go
package main

import (
	"fmt"
	"runtime"
)

func ask() {
	answer := make(chan int)
	go func() {
		answer <- 1
	}()
}

func main() {
	before := runtime.NumGoroutine()
	ask()
	fmt.Println(runtime.NumGoroutine() - before)
}
```

```output
1
```

```notes
8 = "The function returned; its goroutine did not."
11 = "No one will ever receive this."
```

## send_or_leave.go

```go
package main

import (
	"context"
	"fmt"
	"sync"
)

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	results := make(chan int)
	var wg sync.WaitGroup
	wg.Go(func() {
		select {
		case results <- 1:
			fmt.Println("sent")
		case <-ctx.Done():
			fmt.Println("gave up:", ctx.Err())
		}
	})
	cancel()
	wg.Wait()
}
```

```output
gave up: context canceled
```

```notes
15 = "Nobody receives, so this stays blocked."
17 = "The way out."
```

## incident_goroutines.log

{{quiz:c3-incident-1}}

# Finding leaks and AfterFunc

- Go 1.27 adds a leak profile.
- It lists stuck goroutines.
- `AfterFunc` reacts to cancel.

## ideia.md

```md
# Finding leaks and AfterFunc
- Since Go 1.27, `runtime/pprof` has a profile named `goroutineleak`.
- It reports goroutines blocked on channels or locks that nothing can reach any more.
- `Lookup("goroutineleak").WriteTo(w, 1)` runs the detection and writes the stacks.
- Read `Count()` after that call: before it, there is nothing detected yet.
- It cannot see a leak when something still references the channel.
- `context.AfterFunc(ctx, f)` runs `f` in its own goroutine once `ctx` is done.
- Its `stop` function returns `true` only if it prevented `f` from running.
- See the "Go 1.27 Release Notes".
```

```notes
5 = "Detection happens when the profile is written."
8 = "Use it to undo the registration."
```

## leak_profile.go

```go
package main

import (
	"fmt"
	"io"
	"runtime/pprof"
	"time"
)

func start() {
	ch := make(chan int)
	go func() { ch <- 1 }()
}

func main() {
	start()
	time.Sleep(100 * time.Millisecond)
	p := pprof.Lookup("goroutineleak")
	p.WriteTo(io.Discard, 0)
	fmt.Println(p.Count())
}
```

```output
1
```

```notes
12 = "Blocked with no way to be reached."
19 = "Runs the detection."
20 = "One leaked goroutine."
```

## after_func.go

```go
package main

import (
	"context"
	"fmt"
)

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan struct{})
	stop := context.AfterFunc(ctx, func() {
		fmt.Println("closing the gate")
		close(done)
	})
	cancel()
	<-done
	fmt.Println(stop())
}
```

```output
closing the gate
false
```

```notes
11 = "Nothing runs yet."
17 = "`false`: the function already ran."
```

## leak_report.txt

```text
goroutineleak profile: total 1
1 @ 0x0 0x0 0x0 0x0 0x0
#	0x0	main.start.func1+0x0	leak_profile.go:12
```

# Extra: values in a context

- Values are for request data.
- They are not parameters.
- `WithoutCancel` detaches work.

## ideia.md

```md
# Extra: values in a context
- `context.WithValue(ctx, key, v)` returns a child that carries `v`.
- Use it for data that crosses layers, like a request id, not for the inputs of a function.
- `Value` returns `any`, so you assert the type, and a missing key gives `nil`.
- Declare your own key type, so that other packages cannot collide with yours.
- `context.WithoutCancel(ctx)` keeps the values but is never canceled.
- Use it for work that must finish after the request, such as an audit record, and give it its own limit.
- See the docs of `context`.
```

```notes
3 = "Hidden inputs make code hard to follow."
5 = "The type is part of the key."
```

## request_id.go

```go
package main

import (
	"context"
	"fmt"
)

type keyID struct{}

func main() {
	ctx := context.WithValue(context.Background(), keyID{}, "r-81")
	id, ok := ctx.Value(keyID{}).(string)
	fmt.Println(id, ok)
	id, ok = ctx.Value("keyID").(string)
	fmt.Printf("%q %v\n", id, ok)
}
```

```output
r-81 true
"" false
```

```notes
8 = "A private type: no collisions."
14 = "A string is a different key."
```

## detached.go

```go
package main

import (
	"context"
	"fmt"
)

func main() {
	ctx, cancel := context.WithCancel(context.Background())
	audit := context.WithoutCancel(ctx)
	cancel()
	fmt.Println(ctx.Err())
	fmt.Println(audit.Err())
}
```

```output
context canceled
<nil>
```

```notes
10 = "Keeps values, drops the signal."
13 = "Never canceled."
```
