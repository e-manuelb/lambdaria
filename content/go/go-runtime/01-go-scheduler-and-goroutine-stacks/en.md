+++
title = "The scheduler and the stacks"
npc = "Master Iracema Spindle"
hello = [
  "A hundred thousand tasks and a dozen looms: who decides which thread runs now?",
  "Before you blame the loom, read what each thread is waiting for.",
]
after = "Every thread is in place. You let the runtime pick how many looms, bound your recursion and read a dump by its states."

[techniques.read-the-goroutine-dump-by-state]
name = "Read a dump by its states"
desc = "In a goroutine dump, read the state in brackets first, then the top frame of each goroutine."

[techniques.leave-gomaxprocs-to-the-runtime]
name = "Leave GOMAXPROCS to the runtime"
desc = "Do not set `GOMAXPROCS` by hand: since Go 1.25 the default follows the container's CPU limit."

[techniques.bound-recursion-depth]
name = "Bound the recursion depth"
desc = "The stack grows but has a ceiling: limit the depth or detect cycles."
+++

# G, M and P

- G is a goroutine.
- M is an OS thread.
- P is a slot to run Go.

## ideia.md

```md
# G, M and P
- A goroutine (G) runs on an operating system thread (M), and the thread needs a P to execute Go code.
- `GOMAXPROCS` is the number of Ps: how many goroutines run Go at the same time. There can be far more goroutines than that.
- Since Go 1.25 the default respects the CPU limit of the cgroup (the container) and updates if it changes.
- Setting the environment variable or calling `runtime.GOMAXPROCS(n)` with `n` above zero turns that off. `runtime.GOMAXPROCS(0)` only asks; `runtime.SetDefaultGOMAXPROCS` goes back to the default.
- `runtime.NumGoroutine` counts the goroutines that exist now. See the Go docs, "Container-aware GOMAXPROCS".
- Compare Lambdaria's `crates/server/src/main.rs`: `#[tokio::main]` starts worker threads.
```

```panel
kind = "table"
title = "Who is who"
header = [
  "Letter",
  "What it is",
]
rows = [
  ["G", "the goroutine: code and stack"],
  ["M", "an operating system thread"],
  ["P", "the slot with a queue of ready goroutines"],
]
```

## share_out.go

```go
package main

import (
	"fmt"
	"runtime"
	"sync"
)

func main() {
	fmt.Println(runtime.NumGoroutine())
	release := make(chan struct{})
	var wg sync.WaitGroup
	for range 1000 {
		wg.Go(func() { <-release })
	}
	fmt.Println(runtime.NumGoroutine())
	close(release)
	wg.Wait()
}
```

```output
1
1001
```

```notes
10 = "Only the main goroutine."
```

## incident_throttled.log

{{quiz:c1-incident-1}}

## trap_procs.go

{{quiz:c1-trap-1}}

# Stacks that grow

- A stack starts small.
- It grows when needed.
- It has a ceiling.

## ideia.md

```md
# Stacks that grow
- Every goroutine is born with a small stack of a few KB.
- When a call does not fit, the runtime copies the stack to a larger block. So deep recursion works.
- The ceiling is 1 GB on 64-bit systems and `debug.SetMaxStack` changes it.
- Going over it is a fatal error, `stack overflow`: it takes the whole process down and `recover` cannot catch it.
```

```panel
kind = "table"
title = "Recursion"
header = [
  "Case",
  "Result",
]
rows = [
  ["deep but finite", "the stack grows"],
  ["no base case, or a cycle", "fatal error"],
]
```

## deep.go

```go
package main

import "fmt"

func sum(n int) int {
	if n == 0 {
		return 0
	}
	return n + sum(n-1)
}

func main() {
	fmt.Println(sum(1_000_000))
}
```

```output
500000500000
```

```notes
13 = "A million frames, no trouble."
```

## stack_limit.go

```go
package main

import (
	"fmt"
	"os"
	"os/exec"
	"runtime/debug"
	"strings"
)

func dive(n int) int {
	return dive(n+1) + 1
}

func main() {
	if os.Getenv("CHILD") == "1" {
		debug.SetMaxStack(64 << 10)
		fmt.Println(dive(0))
		return
	}
	cmd := exec.Command(os.Args[0])
	cmd.Env = append(os.Environ(), "CHILD=1")
	out, err := cmd.CombinedOutput()
	for line := range strings.SplitSeq(string(out), "\n") {
		if strings.Contains(line, "stack exceeds") || line == "fatal error: stack overflow" {
			fmt.Println("child:", line)
		}
	}
	fmt.Println("parent:", err)
}
```

```output
child: runtime: goroutine stack exceeds 65536-byte limit
child: fatal error: stack overflow
parent: exit status 2
```

```notes
17 = "A 64 KB ceiling, just to see the error early."
21 = "The fatal error kills the process, so a child runs it."
```

## incident_stack.log

{{quiz:c2-incident-1}}

# Reading a dump

- The state is in brackets.
- The top frame is where it is.
- `created by` names the parent.

## ideia.md

```md
# Reading a dump
- When a program crashes, the runtime prints the goroutines. On a panic, without `GOTRACEBACK=all` only the failing goroutine is shown.
- Each block starts with the number, the state and, in Go 1.27, the labels set with `pprof.Do`.
- The state says what it waits for: `chan receive`, `chan send`, `sync.Mutex.Lock`, `sync.WaitGroup.Wait`.
- If nothing can move any more, the runtime stops with a deadlock.
```

```panel
kind = "table"
title = "Common states"
header = [
  "State",
  "Waiting for",
]
rows = [
  ["chan receive", "a value on the channel"],
  ["chan send", "someone to receive"],
  ["sync.Mutex.Lock", "the lock to be released"],
  ["select", "one of the cases"],
]
```

## stuck.go

```go
package main

import (
	"context"
	"runtime/pprof"
	"sync"
)

func main() {
	var lock sync.Mutex
	lock.Lock()
	orders := make(chan int)
	var wg sync.WaitGroup
	labels := pprof.Labels("task", "import")
	pprof.Do(context.Background(), labels, func(context.Context) {
		wg.Go(func() { lock.Lock() })
		wg.Go(func() { <-orders })
	})
	wg.Wait()
}
```

```output
fatal error: all goroutines are asleep - deadlock!

goroutine N [sync.WaitGroup.Wait]:
sync.runtime_SemacquireWaitGroup(...)
	$GOROOT/src/runtime/sema.go:114 +0x0
sync.(*WaitGroup).Wait(...)
	$GOROOT/src/sync/waitgroup.go:206 +0x0
main.main()
	stuck.go:19 +0x0

goroutine N [sync.Mutex.Lock] {task: import}:
internal/sync.runtime_SemacquireMutex(...)
	$GOROOT/src/runtime/sema.go:95 +0x0
internal/sync.(*Mutex).lockSlow(...)
	$GOROOT/src/internal/sync/mutex.go:149 +0x0
internal/sync.(*Mutex).Lock(...)
	$GOROOT/src/internal/sync/mutex.go:70
sync.(*Mutex).Lock(...)
	$GOROOT/src/sync/mutex.go:46
main.main.func1.1()
	stuck.go:16 +0x0
sync.(*WaitGroup).Go.func1()
	$GOROOT/src/sync/waitgroup.go:258 +0x0
created by sync.(*WaitGroup).Go in goroutine N
	$GOROOT/src/sync/waitgroup.go:238 +0x0

goroutine N [chan receive] {task: import}:
main.main.func1.2()
	stuck.go:17 +0x0
sync.(*WaitGroup).Go.func1()
	$GOROOT/src/sync/waitgroup.go:258 +0x0
created by sync.(*WaitGroup).Go in goroutine N
	$GOROOT/src/sync/waitgroup.go:238 +0x0
exit status 2
```

```notes
14 = "Labels apply to goroutines started inside Do."
19 = "Main waits for two that never finish."
```

## incident_send.log

{{quiz:c3-incident-1}}

# Preemption and many goroutines

- The runtime interrupts loops.
- Blocking calls free the P.
- A parked goroutine is cheap.

## ideia.md

```md
# Preemption and many goroutines
- Go preempts: even a loop with no calls does not hold a P forever.
- In a blocking system call, or a cgo call, the thread is stuck, but the P moves to another thread.
- On the network the goroutine just parks: no thread waits for it.
- So hundreds of thousands of goroutines fit. Each still holds its stack and whatever it references.
```

## turn.go

```go
package main

import (
	"fmt"
	"sync/atomic"
	"time"
)

func main() {
	var stop atomic.Bool
	done := make(chan struct{})
	go func() {
		for !stop.Load() {
		}
		close(done)
	}()
	time.Sleep(10 * time.Millisecond)
	stop.Store(true)
	<-done
	fmt.Println("the loop stopped")
}
```

```output
the loop stopped
```

```notes
13 = "A loop that never yields on its own."
```

## many.go

```go
package main

import (
	"fmt"
	"runtime"
)

func main() {
	gate := make(chan struct{})
	for range 100_000 {
		go func() { <-gate }()
	}
	fmt.Println("goroutines:", runtime.NumGoroutine())
	close(gate)
}
```

```output
goroutines: 100001
```

```notes
10 = "A hundred thousand parked goroutines."
```

# Extra: the execution trace

- A trace shows time.
- The recorder keeps the past.
- Use it when you need it.

## ideia.md

```md
# Extra: the execution trace
- The execution trace records when each goroutine ran, blocked and woke. `go test -trace` writes it and `go tool trace` opens it.
- Go 1.25 added the flight recorder (`trace.FlightRecorder`): it keeps the last moments in memory and you save them when something goes wrong.
- It helps with latency that CPU profiles do not explain, such as goroutines waiting for their turn.
```

## recorder.go

```go
package main

import (
	"bytes"
	"fmt"
	"runtime/trace"
)

func main() {
	recorder := trace.NewFlightRecorder(trace.FlightRecorderConfig{})
	if err := recorder.Start(); err != nil {
		fmt.Println(err)
		return
	}
	defer recorder.Stop()

	var window bytes.Buffer
	if _, err := recorder.WriteTo(&window); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("recorded:", window.Len() > 0)
}
```

```output
recorded: true
```

```notes
18 = "Saves the window whenever you like."
```
