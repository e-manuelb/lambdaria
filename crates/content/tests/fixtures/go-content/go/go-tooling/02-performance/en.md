+++
title = "Performance"
npc = "Master Gofredo"
hello = ["Let's run Go."]
after = "Now you run Go."
+++

# Go programs

- Each example runs on the pinned Go.

## race.go

```go
package main

import (
	"fmt"
	"sync"
	"time"
)

func main() {
	var wg sync.WaitGroup
	counter := 0
	wg.Go(func() {
		counter++
	})
	time.Sleep(100 * time.Millisecond)
	counter++
	wg.Wait()
	fmt.Println("counter:", counter)
}
```

```output
counter: 2
==================
WARNING: DATA RACE
Read at 0x00c0000b6058 by main goroutine:
  main.main()
      /private/tmp/gofix/en-race/race.go:16 +0xd4

Previous write at 0x00c0000b6058 by goroutine 7:
  main.main.func1()
      /private/tmp/gofix/en-race/race.go:13 +0x3c

Goroutine 7 (finished) created at:
  sync.(*WaitGroup).Go()
      /usr/local/go/src/sync/waitgroup.go:238 +0x6c
==================
Found 1 data race(s)
exit status 66
```

## sum_test.go

```go
package sum

import "testing"

var sink []byte

func BenchmarkSum(b *testing.B) {
	for b.Loop() {
		sink = make([]byte, 0, 64)
	}
}
```

```output
goos: darwin
goarch: arm64
cpu: Apple M4 Pro
BenchmarkSum-14    	    1000	        11.88 ns/op	      64 B/op	       1 allocs/op
PASS
ok  	command-line-arguments	0.115s
```
