+++
title = "The garbage collector"
npc = "Master Zelma Clothesline"
hello = [
  "The sweep does not ask what you still want. It only asks what it can still reach.",
  "Tell the collector how big the house is, and it works within it.",
]
after = "You know what keeps a value alive, how to tell the runtime its limit and when to drop a reference."

[techniques.set-gomemlimit-in-containers]
name = "Set GOMEMLIMIT in containers"
desc = "Tell the runtime how much memory it may use, with headroom below the container limit."

[techniques.cache-with-weak-pointers]
name = "Cache with weak pointers"
desc = "`weak.Pointer` remembers a value without preventing its collection."

[techniques.prefer-addcleanup-over-finalizers]
name = "Prefer AddCleanup over finalizers"
desc = "The cleanup gets a separate argument and does not bring the object back."
+++

# Mark and sweep

- The collector starts at the roots.
- It marks what it reaches.
- It sweeps the rest.

## ideia.md

```md
# Mark and sweep
- The roots are the global variables and the goroutine stacks.
- The collector follows pointers from them and marks every object it reaches.
- In the sweep, whatever has no mark becomes free space again.
- Almost all the work runs alongside the program; there are only short pauses.
- `runtime.GC` forces a collection; `runtime.MemStats` counts collections.
- The JVM collector is generational (see `jvm-gc`); Go does not separate objects by age.
```

```panel
kind = "flow"
title = "Collection cycle"
steps = [
  "Start at the roots",
  "Mark what is reachable",
  "Sweep what is left",
]
```

## cycle.go

```go
package main

import (
	"fmt"
	"runtime"
	"runtime/debug"
)

func main() {
	debug.SetGCPercent(-1)
	var before, after runtime.MemStats
	runtime.ReadMemStats(&before)
	for range 3 {
		runtime.GC()
	}
	runtime.ReadMemStats(&after)
	fmt.Println("forced collections:", after.NumForcedGC-before.NumForcedGC)
}
```

```output
forced collections: 3
```

```notes
10 = "No automatic collections during the test."
```

# Green Tea and the pacer

- Green Tea is the default.
- GOGC sets the pace.
- More headroom, fewer collections.

## ideia.md

```md
# Green Tea and the pacer
- Since Go 1.26 the Green Tea collector is the default: it scans small objects in neighbouring blocks, making better use of the cache.
- The pacer decides when to collect. With `GOGC=100`, the heap target is about twice what survived the last collection.
- Target = live + live × GOGC / 100 (roots count too, but weigh little).
- With 10 MiB live and `GOGC=50`, the next collection comes near 15 MiB.
- `GOGC=off` turns the pacer off; `debug.SetGCPercent` changes the value and returns the old one.
```

```panel
kind = "table"
title = "Effect of GOGC"
header = [
  "GOGC",
  "Collections",
  "Memory",
]
rows = [
  ["50", "more", "less"],
  ["100", "default", "default"],
  ["200", "fewer", "more"],
]
```

## target.go

```go
package main

import (
	"fmt"
	"runtime/debug"
)

func main() {
	previous := debug.SetGCPercent(50)
	fmt.Println("target at start:", previous)
	fmt.Println("before restoring:", debug.SetGCPercent(previous))
}
```

```output
target at start: 200
before restoring: 50
```

```notes
9 = "The value that came from the environment."
```

# GOMEMLIMIT

- A ceiling for the runtime.
- The limit is soft.
- Leave headroom.

## ideia.md

```md
# GOMEMLIMIT
- `GOGC` looks only at the ratio; it does not know the machine size. In a container, twice the live heap may pass the limit, and the system kills the process (exit 137).
- `GOMEMLIMIT` says how much memory the runtime may use. Near it, the collector runs sooner.
- The limit is soft: if the live data does not fit, the runtime goes past it instead of failing, and the collector may burn a lot of CPU.
- Leave 5 to 10% headroom below the container limit; memory outside Go counts too.
- In code: `debug.SetMemoryLimit`; a negative value only reads it.
```

## limit.go

```go
package main

import (
	"fmt"
	"runtime/debug"
)

func main() {
	fmt.Println("limit in bytes:", debug.SetMemoryLimit(-1))
}
```

```output
limit in bytes: 67108864
```

```notes
9 = "Negative: reads without changing."
```

## incident_oom.log

{{quiz:c3-incident-1}}

# Weak references and cleanup

- `weak.Pointer` does not hold.
- `AddCleanup` cleans up later.
- `unique` joins equals.

## ideia.md

```md
# Weak references and cleanup
- A map holding ordinary pointers keeps every value alive. `weak.Make` creates a weak pointer: `Value` returns the pointer, or `nil` after the value was collected.
- In such a cache, `nil` means load it again.
- `runtime.AddCleanup` schedules a function for after the object dies. It gets a separate argument, never the object itself, and runs on a runtime goroutine.
- The older `runtime.SetFinalizer` hands you the object, which may come back to life; prefer `AddCleanup`. Neither promises a time: close resources with `defer`.
- `unique.Make` returns the same handle for equal values, and lets go of what nobody uses.
- In Rust, `Rc` counts owners and `Weak` watches without owning; `weak.Pointer` plays the part of `Weak`.
```

## weak.go

```go
package main

import (
	"fmt"
	"runtime"
	"weak"
)

type Card struct {
	name string
	data [64]byte
}

func main() {
	c := &Card{name: "Ana"}
	soft := weak.Make(c)
	fmt.Println("before:", soft.Value() != nil)
	runtime.KeepAlive(c)
	runtime.GC()
	fmt.Println("after:", soft.Value() != nil)
}
```

```output
before: true
after: false
```

```notes
18 = "From here on nothing uses the card."
```

## cleanup.go

```go
package main

import (
	"fmt"
	"runtime"
	"time"
)

type File struct {
	name string
	data [64]byte
}

func main() {
	done := make(chan string, 1)
	open := func() {
		f := &File{name: "journal"}
		runtime.AddCleanup(f, func(n string) { done <- n }, f.name)
	}
	open()
	runtime.GC()
	select {
	case n := <-done:
		fmt.Println("cleaned:", n)
	case <-time.After(5 * time.Second):
		fmt.Println("nothing was cleaned")
	}
}
```

```output
cleaned: journal
```

```notes
18 = "The argument is only the name, not the file."
```

## incident_cache.log

{{quiz:c4-incident-1}}

# Extra: leaks

- A leak is holding by accident.
- A global map that only grows.
- A stuck goroutine.

## ideia.md

```md
# Extra: leaks
- The collector frees only what nobody reaches. A leak in Go is still reaching something you no longer use.
- A global map with no removal grows forever.
- A small slice of a big array keeps the whole array, and a piece of a string keeps the whole text; `slices.Clone` and `strings.Clone` copy only the part.
- A goroutine stuck on a channel keeps everything its stack points to.
- If an `AddCleanup` function reaches the object, it never dies. Capturing the pointer itself panics in Go 1.27; through another struct, it stays silent.
```

## slice.go

```go
package main

import (
	"fmt"
	"slices"
)

var kept = map[string][]byte{}

func main() {
	file := make([]byte, 1<<20)
	kept["view"] = file[:16]
	kept["copy"] = slices.Clone(file[:16])
	for _, k := range []string{"view", "copy"} {
		fmt.Println(k, len(kept[k]), cap(kept[k]))
	}
}
```

```output
view 16 1048576
copy 16 16
```

```notes
12 = "The view has 16 bytes but holds the 1 MiB array."
13 = "The copy has only what it needs."
```

## trap_title.go

{{quiz:c5-trap-1}}

## incident_cleanup.log

{{quiz:c5-incident-1}}
