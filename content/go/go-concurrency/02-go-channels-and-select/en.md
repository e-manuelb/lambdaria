+++
title = "Channels and select"
npc = "Master Bastian Ferrywright"
hello = [
  "A channel is a ferry between goroutines: one side loads, the other unloads.",
  "Learn who waits on each bank, and you will never strand a boat.",
]
after = "Well crossed. Send, receive, close and select: you know which side waits, and for how long."

[techniques.only-the-sender-closes-a-channel]
name = "Only the sender closes a channel"
desc = "Closing says \"no more values\", so only whoever sends can know it. With several senders, one owner closes after all finish."

[techniques.know-who-drains-a-buffer]
name = "A buffer is not a queue you can forget"
desc = "A buffer only delays blocking. Make sure someone keeps receiving, or decide what happens when it fills."

[techniques.block-in-select-without-a-busy-default]
name = "Block in select instead of spinning"
desc = "A `default` case makes `select` return at once. In a loop, leave it out so the goroutine sleeps until something happens."
+++

# Unbuffered channels

- `make(chan int)` creates a channel.
- `ch <- v` sends, `<-ch` receives.
- Each side waits for the other.

## ideia.md

```md
# Unbuffered channels
- A channel carries values of one type from one goroutine to another.
- `ch := make(chan string)` creates an unbuffered channel: it holds nothing.
- A send `ch <- v` blocks until another goroutine is ready to receive.
- A receive `<-ch` blocks until another goroutine sends.
- So a handoff also synchronizes: the two goroutines meet at that point.
- A send and a receive in the same goroutine, one after the other, can never meet.
- See the Go spec, "Channel types" and "Send statements".
```

```notes
4 = "No receiver, no progress."
6 = "A meeting, not a mailbox."
```

## handoff.go

```go
package main

import "fmt"

func main() {
	parcels := make(chan string)
	go func() {
		parcels <- "map"
	}()
	got := <-parcels
	fmt.Println("received", got)
}
```

```output
received map
```

```notes
8 = "Waits until `main` receives."
10 = "Waits until the value arrives."
```

## done_signal.go

```go
package main

import "fmt"

func main() {
	done := make(chan struct{})
	var total int
	go func() {
		for i := range 4 {
			total += i
		}
		close(done)
	}()
	<-done
	fmt.Println(total)
}
```

```output
6
```

```notes
6 = "A channel that carries no data, only a signal."
14 = "The write to `total` is visible from here."
```

# Buffers, close and range

- A buffer lets sends run ahead.
- `close` says no more values come.
- `range` reads until closed.

## ideia.md

```md
# Buffers, close and range
- `make(chan int, 3)` holds up to three values: a send blocks only when it is full.
- `close(ch)` is a promise that nothing else will be sent.
- `for v := range ch` receives until the channel is closed and empty.
- `v, ok := <-ch` gives `ok == false` once the channel is closed and drained.
- A receive on a closed channel never blocks: it gives the zero value.
- `chan<- T` allows only sends, `<-chan T` only receives, and the compiler enforces it.
- Closing is for the sender: a receive-only channel cannot be closed.
- See the docs of the built-in `close`.
```

```notes
3 = "A signal, not a cleanup: unused channels need no close."
7 = "The direction shows who may do what."
```

## drain.go

```go
package main

import "fmt"

func produce(out chan<- int) {
	defer close(out)
	for i := range 4 {
		out <- i * i
	}
}

func main() {
	ch := make(chan int, 2)
	go produce(ch)
	for v := range ch {
		fmt.Println(v)
	}
}
```

```output
0
1
4
9
```

```notes
5 = "This function can only send."
6 = "Closed by the sender, once."
15 = "Ends when the channel closes."
```

## closed_receive.go

```go
package main

import "fmt"

func main() {
	ch := make(chan string, 2)
	ch <- "wheat"
	close(ch)
	for range 3 {
		v, ok := <-ch
		fmt.Printf("%q %v\n", v, ok)
	}
}
```

```output
"wheat" true
"" false
"" false
```

```notes
8 = "The buffered value is still there."
10 = "`false` only after the buffer is empty."
```

## incident_logs.log

{{quiz:c2-incident-1}}

# select

- `select` waits on several channels.
- `default` means do not wait.
- A nil channel is never ready.

## ideia.md

```md
# select
- `select` blocks until one of its cases can proceed, then runs that one.
- If several are ready, it picks one at random.
- A `default` case runs when nothing is ready, so the `select` never waits.
- `default` inside a loop can keep a processor core busy doing nothing.
- Send and receive on a nil channel block forever, so setting a case to nil switches it off.
- `time.After(d)` returns a channel that delivers once after `d`; `time.NewTicker` repeats instead.
- Since Go 1.23 timer channels are unbuffered, and Go 1.27 has no other mode.
- See the Go spec, "Select statements".
```

```notes
4 = "Use it to try without waiting."
6 = "A switch you can flip in code."
```

## try_receive.go

```go
package main

import (
	"fmt"
	"time"
)

func main() {
	ch := make(chan string)
	select {
	case v := <-ch:
		fmt.Println(v)
	default:
		fmt.Println("nothing ready")
	}
	select {
	case v := <-ch:
		fmt.Println(v)
	case <-time.After(50 * time.Millisecond):
		fmt.Println("gave up waiting")
	}
}
```

```output
nothing ready
gave up waiting
```

```notes
13 = "No one is sending, so this runs at once."
19 = "A case that becomes ready later."
```

## two_sources.go

```go
package main

import "fmt"

func emit(n int) <-chan int {
	ch := make(chan int)
	go func() {
		defer close(ch)
		for i := range n {
			ch <- i + 1
		}
	}()
	return ch
}

func main() {
	a, b := emit(3), emit(4)
	total := 0
	for a != nil || b != nil {
		select {
		case v, ok := <-a:
			if !ok {
				a = nil
				continue
			}
			total += v
		case v, ok := <-b:
			if !ok {
				b = nil
				continue
			}
			total += v
		}
	}
	fmt.Println(total)
}
```

```output
16
```

```notes
23 = "A closed source would win every time, so switch it off."
35 = "A sum, because the arrival order varies."
```

## incident_cpu.log

{{quiz:c3-incident-1}}

# Deadlocks and closed channels

- All asleep: the runtime stops.
- Sending on a closed channel panics.
- Closing twice panics too.

## ideia.md

```md
# Deadlocks and closed channels
- If every goroutine is blocked on channels or locks, the runtime stops the program with `fatal error: all goroutines are asleep - deadlock!`.
- It does not catch a partial deadlock: other goroutines still running hide it.
- A send on a closed channel panics, and so does closing a closed or nil channel.
- Because of this, only the side that sends should close, and only once.
- With several senders, wait for all of them, then close from one place.
- See the docs of the built-in `close` and the Go spec, "Send statements".
```

```notes
3 = "A server with a ticking timer never reports it."
5 = "Receivers cannot know if more will come."
```

## stuck.go

```go
package main

func main() {
	ch := make(chan int)
	ch <- 1
}
```

```output
fatal error: all goroutines are asleep - deadlock!

goroutine N [chan send]:
main.main()
	stuck.go:5 +0x0
exit status 2
```

```notes
5 = "No other goroutine exists to receive."
```

## send_closed.go

```go
package main

import "fmt"

func main() {
	ch := make(chan int, 1)
	close(ch)
	fmt.Println("closed")
	ch <- 1
}
```

```output
closed
panic: send on closed channel

goroutine N [running]:
main.main()
	send_closed.go:9 +0x0
exit status 2
```

```notes
7 = "After this, no send is allowed."
9 = "Panics, even with room in the buffer."
```

## trap_close.go

{{quiz:c4-trap-1}}

## incident_shutdown.log

{{quiz:c4-incident-1}}

# Extra: channel or mutex?

- Channels move data and signals.
- Mutexes guard state.
- Pick the simpler one.

## ideia.md

```md
# Extra: channel or mutex?
- Use a channel to hand a value to another goroutine, or to announce that something happened.
- Use a mutex when goroutines only read and update the same state.
- A channel used as a lock hides the intent and is easy to get wrong.
- Concurrency is about structure; parallelism is about running at the same instant.
- One goroutine can own a value and answer requests over a channel.
- See the Go docs, "Effective Go" and "Concurrency is not parallelism".
- In Lambdaria, `crates/server/src/ws.rs` uses Tokio channels and `tokio::select!`. Compare `rust-channels`.
```

```notes
3 = "Plain state, plain lock."
6 = "No lock, because only the owner touches the value."
```

## owner_goroutine.go

```go
package main

import "fmt"

type ask struct {
	add   int
	reply chan int
}

func main() {
	asks := make(chan ask)
	go func() {
		stock := 0
		for a := range asks {
			stock += a.add
			a.reply <- stock
		}
	}()
	r := make(chan int)
	asks <- ask{add: 5, reply: r}
	fmt.Println(<-r)
	asks <- ask{add: -2, reply: r}
	fmt.Println(<-r)
	close(asks)
}
```

```output
5
3
```

```notes
13 = "Only this goroutine ever touches it."
16 = "The answer goes back on the request."
```

## turnstile.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var mu sync.Mutex
	var wg sync.WaitGroup
	visitors := 0
	for range 50 {
		wg.Go(func() {
			mu.Lock()
			defer mu.Unlock()
			visitors++
		})
	}
	wg.Wait()
	fmt.Println(visitors)
}
```

```output
50
```

```notes
14 = "A few lines, one lock: clearer than a channel here."
```
