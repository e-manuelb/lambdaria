+++
title = "Verificações"
npc = "Mestre Gofredo"
hello = ["Vamos rodar Go."]
after = "Agora você roda Go."
+++

# Programas em Go

- Cada exemplo roda no Go fixado.

## verbo.go

```go
package main

import "fmt"

func main() {
	nome := "Ana"
	fmt.Printf("%d moedas\n", nome)
}
```

```output
verbo.go:7:14: fmt.Printf format %d has arg nome of wrong type string
```

## escapa.go

```go
package main

import "fmt"

type ponto struct{ x, y int }

func novo() *ponto {
	p := ponto{1, 2}
	return &p
}

func main() {
	fmt.Println(novo().x)
}
```

```output
# command-line-arguments
./escapa.go:7:6: can inline novo
./escapa.go:13:18: inlining call to novo
./escapa.go:13:13: inlining call to fmt.Println
./escapa.go:8:2: moved to heap: p
./escapa.go:13:13: ... argument does not escape
./escapa.go:13:20: (~r0).x escapes to heap
```

## preco_test.go

```go
package preco

import "testing"

func dobro(n int) int { return n * 2 }

func TestDobro(t *testing.T) {
	casos := []struct {
		nome     string
		n, quero int
	}{
		{"dois", 2, 4},
		{"tres", 3, 7},
	}
	for _, c := range casos {
		t.Run(c.nome, func(t *testing.T) {
			if got := dobro(c.n); got != c.quero {
				t.Errorf("dobro(%d) = %d, quero %d", c.n, got, c.quero)
			}
		})
	}
}
```

```output
=== RUN   TestDobro
=== RUN   TestDobro/dois
=== RUN   TestDobro/tres
    preco_test.go:18: dobro(3) = 6, quero 7
--- FAIL: TestDobro (0.00s)
    --- PASS: TestDobro/dois (0.00s)
    --- FAIL: TestDobro/tres (0.00s)
FAIL
FAIL	command-line-arguments	0.194s
FAIL
```

## nome_test.go

```go
package nome

import (
	"strings"
	"testing"
)

func FuzzMaiusculas(f *testing.F) {
	f.Add("ana")
	f.Add("Lambdaria")
	f.Fuzz(func(t *testing.T, s string) {
		m := strings.ToUpper(s)
		if strings.ToUpper(m) != m {
			t.Errorf("ToUpper não é estável para %q", s)
		}
	})
}
```

```output
=== RUN   FuzzMaiusculas
=== RUN   FuzzMaiusculas/seed#0
=== RUN   FuzzMaiusculas/seed#1
--- PASS: FuzzMaiusculas (0.00s)
    --- PASS: FuzzMaiusculas/seed#0 (0.00s)
    --- PASS: FuzzMaiusculas/seed#1 (0.00s)
PASS
ok  	command-line-arguments	0.059s
```

## prazo_test.go

```go
package prazo

import (
	"context"
	"testing"
	"testing/synctest"
	"time"
)

func TestPrazo(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		inicio := time.Now()
		ctx, cancelar := context.WithTimeout(t.Context(), 5*time.Second)
		defer cancelar()
		<-ctx.Done()
		t.Log("passou:", time.Since(inicio), ctx.Err())
	})
}
```

```output
=== RUN   TestPrazo
    prazo_test.go:16: passou: 5s context deadline exceeded
--- PASS: TestPrazo (0.00s)
PASS
ok  	command-line-arguments	0.172s
```
