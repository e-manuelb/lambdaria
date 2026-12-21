+++
title = "Defer, panic and recover"
npc = "Master Balthazar Lastcall"
hello = [
  "Whatever you open, say at once how it will be closed. I will run it when you leave, by any door.",
  "And when the floor gives way, know which of you can still catch the fall.",
]
after = "Well done. Defer the cleanup, keep panic for bugs, and put a `recover` in every goroutine that must not take the house down."

[techniques.close-each-resource-in-its-own-function]
name = "Close each resource in its own function"
desc = "A deferred call waits for the function to return, not for the loop to turn. Move the body of the loop into a function, so each item is closed before the next one opens."

[techniques.check-the-close-error-of-a-written-file]
name = "Check the Close error after writing"
desc = "A write may only fail when the file is closed. Return that error, for example by setting a named result in the deferred function."

[techniques.recover-in-every-goroutine]
name = "Recover inside each goroutine"
desc = "A `recover` only catches a panic of its own goroutine. Defer it at the top of every goroutine that must not bring the program down."
+++

# Defer

- `defer` runs a call when the function returns.
- The last deferred runs first.
- Arguments are evaluated right away.

## ideia.md

```md
# Defer
- `defer f()` schedules the call to run when the surrounding function returns.
- It runs on every way out: a `return` in the middle, the last line, or a panic.
- Deferred calls run in reverse order: the last one deferred runs first.
- The arguments are evaluated when the `defer` line runs, not when the call finally happens.
- To read the final values, defer a function literal and use the variables inside it.
- A deferred function literal can also read and change named results.
- See the Go spec, "Defer statements".
```

```notes
4 = "Cleanup written next to the setup."
6 = "Arguments now, call later."
7 = "A closure looks at the variable itself."
```

## defer_order.go

```go
package main

import "fmt"

func visit() {
	fmt.Println("enter the hall")
	defer fmt.Println("leave the hall")
	fmt.Println("enter the vault")
	defer fmt.Println("leave the vault")
	fmt.Println("count the coins")
}

func main() {
	visit()
}
```

```output
enter the hall
enter the vault
count the coins
leave the vault
leave the hall
```

```notes
7 = "Deferred first, runs last."
9 = "Deferred last, runs first."
```

## defer_values.go

```go
package main

import "fmt"

func main() {
	visitors := 1
	defer fmt.Println("argument:", visitors)
	defer func() {
		fmt.Println("closure:", visitors)
	}()
	visitors = 30
	fmt.Println("now:", visitors)
}
```

```output
now: 30
closure: 30
argument: 1
```

```notes
7 = "The value is copied here."
8 = "The variable is read at the end."
```

## incident_latency.log

{{quiz:c1-incident-1}}

# Closing what you open

- `defer f.Close()` right after opening.
- Check the error of closing a written file.
- A loop does not run defers.

## ideia.md

```md
# Closing what you open
- Open, check the error, and only then write `defer f.Close()`. On failure there is nothing to close.
- For a file you only read, ignoring the error of `Close` is usually fine.
- For a file you wrote, the last failure may show up only at `Close`, so return it.
- With a named result `(err error)`, the deferred function can set it, without hiding an earlier error.
- `defer` waits for the function, not for the block. In a loop, every file stays open until the end.
- Put the body of the loop in its own function, and each turn closes what it opened.
- See the Go docs, "Defer, Panic, and Recover".
```

```notes
3 = "Check first, defer second."
6 = "Keep the first error if there is one."
8 = "One function per resource."
```

## close_result.go

```go
package main

import (
	"errors"
	"fmt"
)

type drive struct{}

func (drive) Write(line string) error { return nil }
func (drive) Close() error            { return errors.New("flush failed") }

func save() (err error) {
	d := drive{}
	defer func() {
		if cerr := d.Close(); err == nil {
			err = cerr
		}
	}()
	return d.Write("total: 90")
}

func main() {
	fmt.Println(save())
}
```

```output
flush failed
```

```notes
13 = "A named result."
16 = "Only fills an empty result."
```

## loop_defer.go

```go
package main

import "fmt"

func open(name string) func() {
	fmt.Println("open", name)
	return func() { fmt.Println("close", name) }
}

func keepAll() {
	for _, name := range []string{"a", "b"} {
		done := open(name)
		defer done()
	}
}

func oneByOne() {
	for _, name := range []string{"a", "b"} {
		func() {
			done := open(name)
			defer done()
		}()
	}
}

func main() {
	keepAll()
	fmt.Println("---")
	oneByOne()
}
```

```output
open a
open b
close b
close a
---
open a
close a
open b
close b
```

```notes
10 = "Closes only when the function ends."
22 = "The inner function returns on each turn."
```

## incident_files.log

{{quiz:c2-incident-1}}

# Panic and recover

- `panic` is for bugs, not expected failures.
- `recover` works in a deferred function.
- A boundary can turn it into an error.

## ideia.md

```md
# Panic and recover
- A `panic` means the program reached a state that should be impossible, such as a missing case.
- Bad input or a missing file are expected: return an `error` for them.
- When it is not caught, the program prints the message and the call stack and exits with status 2.
- The deferred calls of each function still run while the panic travels up.
- `recover()` stops it, but only when called by a deferred function. Elsewhere it returns `nil`.
- At the edge of a package or a request, set a named result to an `error`, so the caller sees an ordinary failure.
- See the Go spec, "Handling panics".
```

```notes
3 = "Panic is not the Go way to report failures."
6 = "Outside a defer it does nothing."
7 = "One boundary, one `recover`."
```

## uncaught_panic.go

```go
package main

import "fmt"

func seat(table int) string {
	defer fmt.Println("leaving seat")
	if table > 3 {
		panic("no such table")
	}
	return "seated"
}

func main() {
	fmt.Println(seat(2))
	fmt.Println(seat(9))
}
```

```output
leaving seat
seated
leaving seat
panic: no such table

goroutine N [running]:
main.seat(...)
	uncaught_panic.go:8 +0x0
main.main()
	uncaught_panic.go:15 +0x0
exit status 2
```

```notes
8 = "Unwinds, running deferred calls."
15 = "Nothing catches it here."
```

## recover_boundary.go

```go
package main

import "fmt"

func pick(list []string, i int) (item string, err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("pick %d: %v", i, r)
		}
	}()
	return list[i], nil
}

func main() {
	bag := []string{"rope", "map"}
	fmt.Println(pick(bag, 1))
	fmt.Println(pick(bag, 5))
}
```

```output
map <nil>
 pick 5: runtime error: index out of range [5] with length 2
```

```notes
7 = "Catches the panic of this function."
8 = "The panic becomes a returned error."
```

## trap_guard.go

{{quiz:c3-trap-1}}

# Goroutines and logs

- A panic in any goroutine ends the program.
- `recover` stays in its own goroutine.
- Log errors with `log/slog`.

## ideia.md

```md
# Goroutines and logs
- `go f()` runs `f` in a new goroutine. Island 5 is about them.
- A panic that nobody recovers in that goroutine kills the whole program.
- A `recover` in `main` cannot help: it only sees panics of its own goroutine.
- Defer the `recover` as the first thing inside each goroutine that must not crash the program.
- `net/http` recovers panics in the goroutine that serves a request, not in goroutines your handler starts.
- `log/slog` writes a message plus pairs of name and value, such as `"err", err`.
- See the docs of `log/slog`.
```

```notes
4 = "Each goroutine needs its own net."
6 = "The server protects only its own goroutine."
7 = "Names make the log searchable."
```

## worker_recover.go

```go
package main

import (
	"fmt"
	"sync"
)

func deliver(box int, wg *sync.WaitGroup) {
	defer wg.Done()
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("box", box, "failed:", r)
		}
	}()
	if box == 2 {
		panic("torn label")
	}
	fmt.Println("box", box, "delivered")
}

func main() {
	var wg sync.WaitGroup
	for box := range 3 {
		wg.Add(1)
		go deliver(box+1, &wg)
		wg.Wait()
	}
}
```

```output
box 1 delivered
box 2 failed: torn label
box 3 delivered
```

```notes
11 = "Inside the goroutine that may panic."
26 = "Waits for this one before the next."
```

## log_error.go

```go
package main

import (
	"errors"
	"log/slog"
	"os"
)

func main() {
	opts := &slog.HandlerOptions{
		ReplaceAttr: func(groups []string, a slog.Attr) slog.Attr {
			if a.Key == slog.TimeKey {
				return slog.Attr{}
			}
			return a
		},
	}
	logger := slog.New(slog.NewTextHandler(os.Stdout, opts))
	err := errors.New("disk full")
	logger.Error("save failed", "user", 7, "err", err)
}
```

```output
level=ERROR msg="save failed" user=7 err="disk full"
```

```notes
12 = "Drops the time so the line is stable."
20 = "A message, then name and value pairs."
```

## incident_down.log

{{quiz:c4-incident-1}}

# Extra: other ways out

- `os.Exit` ends at once.
- `runtime.Goexit` runs the defers.
- `errgroup` collects goroutine errors.

## ideia.md

```md
# Extra: other ways out
- `os.Exit` stops the process immediately: deferred calls do not run.
- `log.Fatal` prints and then calls `os.Exit(1)`, so it skips them too.
- So keep these calls in `main`, with the real work in a function that returns an `error`.
- `runtime.Goexit` ends only the current goroutine, and runs its deferred calls first.
- `t.FailNow` in tests is built on it.
- For several goroutines that can fail, the module `golang.org/x/sync` offers `errgroup`.
- It waits for all of them and returns the first error. Island 5 shows it.
```

```notes
3 = "No cleanup happens after it."
5 = "Cleanup first, then `main` decides."
6 = "It leaves, but politely."
```

## exit_skips.go

```go
package main

import (
	"fmt"
	"os"
)

func run() (code int) {
	defer fmt.Println("lamp off")
	fmt.Println("work")
	return 1
}

func main() {
	code := run()
	defer fmt.Println("never printed")
	os.Exit(code)
}
```

```output
work
lamp off
exit status 1
```

```notes
11 = "The deferred call runs on return."
17 = "The defer above never runs."
```

## goexit.go

```go
package main

import (
	"fmt"
	"runtime"
)

func stop() {
	runtime.Goexit()
}

func main() {
	done := make(chan struct{})
	go func() {
		defer close(done)
		defer fmt.Println("cleanup ran")
		stop()
		fmt.Println("not reached")
	}()
	<-done
	fmt.Println("main goes on")
}
```

```output
cleanup ran
main goes on
```

```notes
9 = "Ends this goroutine only."
20 = "Waits for it to finish."
```
