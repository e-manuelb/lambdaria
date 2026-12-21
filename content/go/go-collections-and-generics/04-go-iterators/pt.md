+++
title = "Iteradores"
npc = "Mestra Lia Correnteza"
hello = [
  "Sente na beira do rio. Aqui a água vem um balde de cada vez, e só quando você pede.",
  "Vai aprender a escrever quem entrega os baldes, a parar quando mandam parar e a fechar o que abriu.",
]
after = "Muito bem. Pare quando o yield disser não, chame sempre o stop de um iterador de puxar e filtre antes de juntar tudo na memória."

[techniques.stop-when-yield-returns-false]
name = "Pare quando yield devolver false"
desc = "Cada chamada de `yield` é `if !yield(v) { return }`. Depois de um `false`, o iterador não pode entregar mais nada."

[techniques.stop-pull-iterators]
name = "Encerre iteradores de puxar"
desc = "Escreva `defer stop()` logo depois de `iter.Pull`, para o iterador terminar mesmo quando você sai antes do fim."

[techniques.filter-lazily-before-collecting]
name = "Filtre antes de coletar"
desc = "Componha iteradores que filtram e só então chame `slices.Collect`, para a memória guardar apenas o que interessa."
+++

# Range sobre função

- Um iterador é uma função que chama `yield` para cada valor.
- `for v := range it` funciona desde o Go 1.23.

## ideia.md

```md
# Range sobre função
- Desde o Go 1.23, `range` aceita uma função com a forma `func(yield func(V) bool)`.
- `iter.Seq[V]` é o nome dessa forma; `iter.Seq2[K, V]` entrega pares.
- O corpo do `for` vira o `yield`: cada chamada executa uma volta.
- A função que devolve o iterador costuma ser um closure, que guarda seus argumentos.
- Veja o blog do Go, "Range Over Function Types", e o pacote `iter`.
```

```notes
3 = "O número de variáveis do `range` segue o do `yield`."
4 = "O compilador faz a ligação por você."
```

## contagem.go

```go
package main

import (
	"fmt"
	"iter"
)

func Contagem(de int) iter.Seq[int] {
	return func(yield func(int) bool) {
		for n := de; n > 0; n-- {
			if !yield(n) {
				return
			}
		}
	}
}

func main() {
	for n := range Contagem(3) {
		fmt.Println(n)
	}
}
```

```output
3
2
1
```

```notes
9 = "Devolve a função; nada roda ainda."
11 = "Entrega um valor e pergunta se continua."
20 = "O corpo do laço recebe cada valor."
```

## pares.go

```go
package main

import (
	"fmt"
	"iter"
	"strings"
)

func Linhas(texto string) iter.Seq2[int, string] {
	return func(yield func(int, string) bool) {
		for i, linha := range strings.Split(texto, ";") {
			if !yield(i+1, linha) {
				return
			}
		}
	}
}

func main() {
	for n, linha := range Linhas("azul;verde;roxo") {
		fmt.Println(n, linha)
	}
}
```

```output
1 azul
2 verde
3 roxo
```

```notes
9 = "Dois valores por vez."
12 = "A numeração começa em 1."
20 = "Duas variáveis no `range`."
```

# Saindo cedo

- `break` faz `yield` devolver `false`.
- Quem continua depois disso provoca um panic.

## ideia.md

```md
# Saindo cedo
- Ao sair do `for` com `break` ou `return`, o `yield` devolve `false`.
- O iterador deve parar na hora: chamar `yield` de novo gera um panic em tempo de execução.
- A forma segura é `if !yield(v) { return }` em toda chamada.
- Limpeza pendente, como `defer`, roda quando o iterador retorna.
- Em laços aninhados, saia da função inteira, não só do laço de dentro.
```

```notes
3 = "O panic é do runtime, não do compilador."
4 = "Uma linha que evita o problema."
```

## saida_cedo.go

```go
package main

import "fmt"

func numeros(yield func(int) bool) {
	for n := 1; n <= 5; n++ {
		segue := yield(n)
		fmt.Println("yield", n, "devolveu", segue)
		if !segue {
			return
		}
	}
}

func main() {
	for n := range numeros {
		if n == 2 {
			break
		}
	}
	fmt.Println("depois do laco")
}
```

```output
yield 1 devolveu true
yield 2 devolveu false
depois do laco
```

```notes
7 = "O retorno de `yield` diz o que o laço quer."
18 = "Este `break` vira `false` lá dentro."
```

## ignora_yield.go

```go
package main

import "fmt"

func teimoso(yield func(string) bool) {
	yield("primeiro")
	yield("segundo")
}

func main() {
	for s := range teimoso {
		fmt.Println(s)
		break
	}
}
```

```output
primeiro
panic: runtime error: range function continued iteration after function for loop body returned false

goroutine N [running]:
main.main-range1(...)
	ignora_yield.go:11
main.teimoso(...)
	ignora_yield.go:7
main.main()
	ignora_yield.go:11 +0x0
exit status 2
```

```notes
6 = "O resultado é ignorado."
7 = "Segunda chamada depois do `break`."
```

## armadilha_grade.go

{{quiz:c2-trap-1}}

## incidente_panic.log

{{quiz:c2-incident-1}}

# Iteradores da biblioteca

- `slices`, `maps` e `strings` já trazem iteradores.
- `slices.Collect` e `slices.Sorted` juntam tudo num slice.

## ideia.md

```md
# Iteradores da biblioteca
- `slices.All` entrega índice e valor; `slices.Values` só valores.
- `maps.Keys` e `maps.Values` vêm em ordem aleatória: ordene se a ordem importa.
- `slices.Sorted(maps.Keys(m))` coleta e ordena numa linha.
- `strings.SplitSeq` entrega os pedaços um a um, sem criar o slice inteiro.
- Coletar tudo para depois filtrar gasta memória com o que será jogado fora.
```

```notes
3 = "Nunca imprima chaves de mapa sem ordenar."
5 = "Útil em linhas grandes."
```

## padrao.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

func main() {
	estoque := map[string]int{"pera": 4, "caju": 7, "figo": 1}
	nomes := slices.Sorted(maps.Keys(estoque))
	fmt.Println(nomes)
	for i, nome := range slices.All(nomes) {
		fmt.Println(i, nome, estoque[nome])
	}
	totais := slices.Collect(maps.Values(estoque))
	slices.Sort(totais)
	fmt.Println(totais)
}
```

```output
[caju figo pera]
0 caju 7
1 figo 1
2 pera 4
[1 4 7]
```

```notes
11 = "Chaves ordenadas num slice."
13 = "Índice e valor juntos."
16 = "`Values` também segue a ordem aleatória."
```

## dividir.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	linha := "ok,ok,falha,ok"
	for campo := range strings.SplitSeq(linha, ",") {
		fmt.Println(campo)
		if campo == "falha" {
			break
		}
	}
}
```

```output
ok
ok
falha
```

```notes
10 = "Nenhum slice é criado."
13 = "O `break` encerra a divisão."
```

## incidente_memoria.log

{{quiz:c3-incident-1}}

# Iteradores de puxar

- `iter.Pull` troca o `for` por `next` quando você quiser.
- Todo `iter.Pull` precisa de `stop`.

## ideia.md

```md
# Iteradores de puxar
- `next, stop := iter.Pull(seq)` transforma um iterador que empurra em um que puxa.
- `next` devolve o valor e `ok`; depois do fim, o zero do tipo e `false`.
- Serve para consumir duas sequências juntas ou ler um item de cada vez.
- O iterador fica suspenso entre chamadas, numa corrotina própria.
- `stop` o encerra: sem ele, um iterador não esgotado fica preso, com o que segura.
```

```notes
5 = "Ele não anda sozinho."
6 = "Ponha num `defer`."
```

## puxar.go

```go
package main

import (
	"fmt"
	"iter"
	"slices"
)

func main() {
	proximo, parar := iter.Pull(slices.Values([]int{10, 20}))
	defer parar()
	for range 3 {
		v, ok := proximo()
		fmt.Println(v, ok)
	}
}
```

```output
10 true
20 true
0 false
```

```notes
10 = "Duas funções: avançar e encerrar."
11 = "Encerra mesmo se sair cedo."
12 = "Na terceira volta, não há mais nada."
```

## parar.go

```go
package main

import (
	"fmt"
	"iter"
)

func linhas(yield func(int) bool) {
	defer fmt.Println("cursor fechado")
	for n := 1; yield(n); n++ {
	}
}

func main() {
	proximo, parar := iter.Pull(iter.Seq[int](linhas))
	v, _ := proximo()
	fmt.Println("veio", v)
	parar()
	fmt.Println("fim")
}
```

```output
veio 1
cursor fechado
fim
```

```notes
9 = "Roda quando o iterador retorna."
10 = "Um iterador sem fim próprio."
18 = "`stop` faz `yield` devolver `false`."
```

## incidente_goroutines.log

{{quiz:c4-incident-1}}

# Extra: árvores e preguiça

- Uma coleção própria pode expor `All()`.
- Iteradores só trabalham quando pedem.

## ideia.md

```md
# Extra: árvores e preguiça
- Por convenção, um método `All()` devolve o iterador de uma coleção própria.
- Numa árvore, o passeio recursivo devolve `false` para avisar os níveis de cima.
- Sem propagar o `false`, os ramos seguintes chamariam `yield` de novo.
- Um filtro que devolve outro iterador não faz nada até o `for` começar.
- Construir um slice faz todo o trabalho antes; o iterador o faz sob demanda.
```

```notes
3 = "O `bool` sobe pela recursão."
5 = "Preguiça no bom sentido."
```

## arvore.go

```go
package main

import (
	"fmt"
	"iter"
)

type Arvore struct {
	esq, dir *Arvore
	valor    int
}

func (a *Arvore) Todos() iter.Seq[int] {
	return func(yield func(int) bool) { a.andar(yield) }
}

func (a *Arvore) andar(yield func(int) bool) bool {
	if a == nil {
		return true
	}
	return a.esq.andar(yield) && yield(a.valor) && a.dir.andar(yield)
}

func main() {
	raiz := &Arvore{valor: 5, esq: &Arvore{valor: 3}, dir: &Arvore{valor: 8}}
	for v := range raiz.Todos() {
		fmt.Println(v)
		if v == 5 {
			break
		}
	}
}
```

```output
3
5
```

```notes
13 = "Só expõe o iterador."
21 = "`&&` interrompe no primeiro `false`."
29 = "Depois do 5, o 8 nem é visitado."
```

## preguica.go

```go
package main

import (
	"fmt"
	"iter"
	"slices"
)

func Filtrar[T any](s iter.Seq[T], fica func(T) bool) iter.Seq[T] {
	return func(yield func(T) bool) {
		for v := range s {
			if fica(v) && !yield(v) {
				return
			}
		}
	}
}

func main() {
	pares := Filtrar(slices.Values([]int{1, 2, 3, 4, 5, 6}), func(n int) bool {
		fmt.Println("testa", n)
		return n%2 == 0
	})
	fmt.Println("nada testado ainda")
	for n := range pares {
		fmt.Println("primeiro par:", n)
		break
	}
}
```

```output
nada testado ainda
testa 1
testa 2
primeiro par: 2
```

```notes
9 = "Um iterador que envolve outro."
12 = "Filtra e respeita o `yield`."
24 = "Nada foi testado ainda."
```
