+++
title = "Escape analysis e alocações"
npc = "Mestre Damião Baú"
hello = [
  "Cada coisa que vai para o baú grande depois precisa ser varrida. Pergunte antes se ela precisa ir.",
  "Não adivinhe onde o valor mora: o compilador conta.",
]
after = "O baú está leve. Você lê o que o compilador diz, reserva o espaço certo e só usa um pool quando mediu."

[techniques.read-escape-analysis-before-guessing]
name = "Ler a escape analysis antes de supor"
desc = "Rode `go build -gcflags=-m` e veja o que de fato vai para o heap."

[techniques.return-small-structs-by-value]
name = "Devolver structs pequenas por valor"
desc = "Um ponteiro para uma struct pequena pode custar uma alocação que a cópia não custa."

[techniques.preallocate-in-hot-paths]
name = "Pré-alocar nos caminhos quentes"
desc = "Se o tamanho é conhecido, dê a capacidade a `make` e conte com `AllocsPerRun`."

[techniques.pool-only-what-profiling-shows]
name = "Só usar pool quando o perfil pedir"
desc = "`sync.Pool` reusa buffers curtos; não é cache e some nas coletas."
+++

# Pilha ou heap

- A pilha é barata.
- O heap pede coleta.
- O compilador decide.

## ideia.md

```md
# Pilha ou heap
- Um valor vive na pilha da goroutine ou no heap. Na pilha, ele some de graça quando a função volta.
- No heap, o coletor de lixo precisa achá-lo e liberá-lo.
- O compilador decide: se não consegue provar que o valor morre com a função, ele escapa.
- `go build -gcflags=-m` mostra a decisão. `new` ou `&` não escolhem o lugar; o destino do valor sim.
- Em Rust, `Box` põe o valor no heap porque você pediu (veja `rust-smart-pointers`); em Go, quem decide é o compilador.
```

```panel
kind = "table"
title = "Mensagens do -m"
header = [
  "Mensagem",
  "Significa",
]
rows = [
  ["moved to heap: x", "a variável foi para o heap"],
  ["x escapes to heap", "o valor ali vai para o heap"],
  ["does not escape", "pode ficar na pilha"],
  ["can inline", "a chamada pode ser embutida"],
]
```

## devolver.go

```go
package main

type Ponto struct{ X, Y int }

//go:noinline
func porValor() Ponto {
	p := Ponto{1, 2}
	return p
}

//go:noinline
func porPonteiro() *Ponto {
	p := Ponto{3, 4}
	return &p
}

func main() {
	a := porValor()
	b := porPonteiro()
	println(a.X + b.X)
}
```

```output
# command-line-arguments
./devolver.go:13:2: moved to heap: p
```

```notes
14 = "Só esta versão obriga p a sobreviver à função."
```

## armadilha_ponteiro.go

{{quiz:c1-trap-1}}

# O que escapa

- Ponteiro devolvido.
- Valor em interface.
- Closure que sobrevive.

## ideia.md

```md
# O que escapa
- Escapa o que sobrevive à função: um ponteiro devolvido ou guardado fora, uma variável que uma closure devolvida usa.
- Guardar um valor numa interface, como `any`, costuma alocar uma caixa para ele.
- Uma fatia de tamanho desconhecido pode aparecer como `does not escape` e ainda assim ir para o heap se for grande: só um espaço pequeno fica na pilha.
```

## escapa.go

```go
package main

var guardado any

//go:noinline
func guardar(n int) {
	guardado = n
}

//go:noinline
func contador() func() int {
	total := 0
	return func() int {
		total++
		return total
	}
}

//go:noinline
func tamanho(n int) int {
	v := make([]int, n)
	return len(v)
}

func main() {
	guardar(1000)
	println(contador()(), tamanho(10))
}
```

```output
# command-line-arguments
./escapa.go:13:9: can inline contador.func1
./escapa.go:7:13: n escapes to heap
./escapa.go:12:2: moved to heap: total
./escapa.go:13:9: func literal escapes to heap
./escapa.go:21:11: make([]int, n) does not escape
```

```notes
7 = "O int é posto numa caixa de interface."
12 = "A closure devolvida ainda usa total."
```

## incidente_interface.log

{{quiz:c2-incident-1}}

# Contando alocações

- Meça antes de mudar.
- `AllocsPerRun` conta.
- Capacidade evita cópias.

## ideia.md

```md
# Contando alocações
- `testing.AllocsPerRun` roda uma função várias vezes e devolve a média de alocações. É um número estável, ao contrário do tempo.
- `append` numa fatia cheia aloca um bloco maior e copia tudo.
- Com o tamanho conhecido, `make([]T, 0, n)` faz uma alocação só.
- O benchmark com `-benchmem` mostra o mesmo em `allocs/op`.
```

## contar_test.go

```go
package main

import "testing"

var lista []int

func TestAlocacoes(t *testing.T) {
	semCapacidade := testing.AllocsPerRun(100, func() {
		var v []int
		for i := range 1000 {
			v = append(v, i)
		}
		lista = v
	})
	comCapacidade := testing.AllocsPerRun(100, func() {
		v := make([]int, 0, 1000)
		for i := range 1000 {
			v = append(v, i)
		}
		lista = v
	})
	t.Log("sem capacidade:", semCapacidade)
	t.Log("com capacidade:", comCapacidade)
}
```

```output
=== RUN   TestAlocacoes
    contar_test.go:22: sem capacidade: 9
    contar_test.go:23: com capacidade: 1
--- PASS: TestAlocacoes (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
16 = "Uma alocação, sem crescer."
```

## incidente_json.log

{{quiz:c3-incident-1}}

# sync.Pool

- Reusa objetos curtos.
- A coleta o esvazia.
- Não é cache.

## ideia.md

```md
# sync.Pool
- `sync.Pool` guarda objetos temporários para reuso, como buffers: `Get` pega um, `Put` devolve.
- O coletor pode descartar o que está guardado, sem avisar. Após duas coletas, nada sobra.
- O objeto reusado vem com o conteúdo antigo: chame `Reset`.
- Só vale a pena quando um perfil mostra muitas alocações iguais; senão é código a mais.
```

## rotulos.go

```go
package main

import (
	"bytes"
	"fmt"
	"runtime"
	"sync"
)

var buffers sync.Pool

func rotulo(nome string) string {
	buf, _ := buffers.Get().(*bytes.Buffer)
	if buf == nil {
		buf = new(bytes.Buffer)
	}
	buf.Reset()
	defer buffers.Put(buf)
	buf.WriteString("para: ")
	buf.WriteString(nome)
	return buf.String()
}

func main() {
	fmt.Println(rotulo("Ana"))
	fmt.Println(rotulo("Bia"))
	runtime.GC()
	runtime.GC()
	fmt.Println("sobrou algo:", buffers.Get() != nil)
}
```

```output
para: Ana
para: Bia
sobrou algo: false
```

```notes
17 = "Apaga o texto do uso anterior."
29 = "Depois de duas coletas o pool está vazio."
```

## incidente_pool.log

{{quiz:c4-incident-1}}

# Extra: inlining e PGO

- Chamadas pequenas somem.
- O compilador escolhe.
- Perfil ajuda o compilador.

## ideia.md

```md
# Extra: inlining e PGO
- Inlining põe o corpo de uma função pequena no lugar da chamada; isso também pode evitar que um valor escape.
- O `-gcflags=-m` diz quais funções podem ser embutidas.
- O Go 1.27 usa alocadores especializados por tamanho, que deixam pequenas alocações mais rápidas; ainda assim, evitar alocar é melhor.
- PGO: um perfil de CPU salvo como `default.pgo` guia o compilador no próximo build.
```

## curta.go

```go
package main

func dobro(n int) int { return n * 2 }

func main() {
	println(dobro(21))
}
```

```output
# command-line-arguments
./curta.go:3:6: can inline dobro
./curta.go:5:6: can inline main
./curta.go:6:15: inlining call to dobro
```

```notes
6 = "A chamada foi embutida aqui."
```
