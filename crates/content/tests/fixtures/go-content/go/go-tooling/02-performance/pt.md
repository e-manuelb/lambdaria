+++
title = "Desempenho"
npc = "Mestre Gofredo"
hello = ["Vamos rodar Go."]
after = "Agora você roda Go."
+++

# Programas em Go

- Cada exemplo roda no Go fixado.

## corrida.go

```go
package main

import (
	"fmt"
	"sync"
	"time"
)

func main() {
	var wg sync.WaitGroup
	contador := 0
	wg.Go(func() {
		contador++
	})
	time.Sleep(100 * time.Millisecond)
	contador++
	wg.Wait()
	fmt.Println("contador:", contador)
}
```

```output
contador: 2
==================
WARNING: DATA RACE
Read at 0x00c0000121a8 by main goroutine:
  main.main()
      /private/tmp/gofix/pt-corrida/corrida.go:16 +0xd4

Previous write at 0x00c0000121a8 by goroutine 7:
  main.main.func1()
      /private/tmp/gofix/pt-corrida/corrida.go:13 +0x3c

Goroutine 7 (finished) created at:
  sync.(*WaitGroup).Go()
      /usr/local/go/src/sync/waitgroup.go:238 +0x6c
==================
Found 1 data race(s)
exit status 66
```

## soma_test.go

```go
package soma

import "testing"

var guardado []byte

func BenchmarkSoma(b *testing.B) {
	for b.Loop() {
		guardado = make([]byte, 0, 64)
	}
}
```

```output
goos: darwin
goarch: arm64
cpu: Apple M4 Pro
BenchmarkSoma-14    	    1000	        14.33 ns/op	      64 B/op	       1 allocs/op
PASS
ok  	command-line-arguments	0.064s
```
