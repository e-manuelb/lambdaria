+++
title = "Closures e valores de função"
npc = "Mestre Cassiano Guardatudo"
hello = [
  "Sente-se. Aqui uma função é um valor: dá para guardar, passar adiante e devolver.",
  "As escritas no meio do código lembram o que está em volta. Saiba o que elas seguram, e elas servirão bem.",
]
after = "Bom trabalho. Diga a ordem com cmp.Compare, saiba qual variável cada closure segura e ofereça ajustes como opções."

[techniques.compare-with-cmp-in-sortfunc]
name = "Ordenar com uma função de comparação"
desc = "Entregue a `slices.SortFunc` uma função que devolve um número negativo, zero ou positivo. O `cmp.Compare` monta essa resposta a partir de dois valores."

[techniques.capture-a-per-iteration-copy]
name = "Capturar uma variável própria"
desc = "Uma closure segura a variável, não o valor que ela tinha. Dê a cada closure a sua variável: uma nova por volta, ou uma cópia feita logo antes."

[techniques.use-functional-options]
name = "Opções funcionais para ajustes opcionais"
desc = "Passe os argumentos obrigatórios direto e o resto como `...Opcao`, cada opção sendo uma função que muda a configuração. Os padrões ficam num lugar só."
+++

# Funções são valores

- Uma função tem um tipo e pode ser guardada ou passada.
- Um literal de função não tem nome.
- `slices.SortFunc` recebe uma função que compara.

## ideia.md

```md
# Funções são valores
- Um tipo de função lista parâmetros e resultados. `type Preco func(int) int` dá um nome a ele.
- Um literal de função, escrito sem nome, pode ser atribuído a uma variável ou passado direto numa chamada.
- `slices.SortFunc(s, f)` ordena com a sua comparação: `f(a, b)` é negativo quando `a` vem antes, positivo quando `b` vem antes e zero no empate.
- `cmp.Compare(x, y)` devolve exatamente isso para números e strings. Troque `x` e `y` para ordem decrescente.
- O `sort.Slice`, mais antigo, recebe uma função `less` sobre duas posições, que devolve `bool`.
- Veja a especificação do Go, "Function types" e "Function literals", e os pacotes `cmp` e `slices`.
```

```notes
3 = "Um literal é um valor como outro qualquer."
4 = "Três respostas, não um sim ou não."
6 = "Posições, não elementos."
```

## regras_de_preco.go

```go
package main

import "fmt"

type Preco func(int) int

func aplicar(p int, regras []Preco) int {
	for _, regra := range regras {
		p = regra(p)
	}
	return p
}

func main() {
	metade := func(p int) int { return p / 2 }
	taxa := func(p int) int { return p + 3 }
	fmt.Println(aplicar(100, []Preco{metade, taxa}))
	fmt.Println(aplicar(100, []Preco{taxa, metade}))
}
```

```output
53
51
```

```notes
5 = "Um tipo de função com nome."
15 = "Um literal de função guardado numa variável."
17 = "A ordem das regras importa."
```

## ordenar_jogadores.go

```go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type Jogador struct {
	Nome   string
	Pontos int
}

func main() {
	time := []Jogador{{"ana", 7}, {"bia", 9}, {"caio", 8}}
	slices.SortFunc(time, func(a, b Jogador) int {
		return cmp.Compare(b.Pontos, a.Pontos)
	})
	fmt.Println(time)
}
```

```output
[{bia 9} {caio 8} {ana 7}]
```

```notes
17 = "Um literal passado direto na chamada."
18 = "`b` antes de `a`: maior pontuação primeiro."
```

# Closures

- Um literal pode usar variáveis em volta.
- Ele captura a variável, não uma cópia do valor.
- A variável vive enquanto a closure viver.

## ideia.md

```md
# Closures
- Um literal de função que usa uma variável de fora é uma closure.
- Ela segura a própria variável. Uma mudança posterior é vista pela closure, e uma mudança feita dentro dela é vista fora.
- A variável continua viva enquanto alguma closure puder alcançá-la, mesmo depois de a função que a declarou retornar.
- Cada chamada da função de fora cria uma variável nova, então duas closures de duas chamadas não interferem.
- Veja a especificação do Go, "Function literals".
```

```notes
3 = "Lida na hora da chamada, não na criação."
4 = "É assim que um contador continua vivo."
5 = "Chamadas separadas, estado separado."
```

## contador.go

```go
package main

import "fmt"

func novoContador() func() int {
	n := 0
	return func() int {
		n++
		return n
	}
}

func main() {
	a, b := novoContador(), novoContador()
	fmt.Println(a(), a(), a())
	fmt.Println(b())
}
```

```output
1 2 3
1
```

```notes
6 = "`n` sobrevive a `novoContador`."
14 = "Duas chamadas, duas variáveis."
```

## captura_variavel.go

```go
package main

import "fmt"

func main() {
	saudacao := "ola"
	dizer := func() { fmt.Println(saudacao) }
	dizer()
	saudacao = "tchau"
	dizer()
}
```

```output
ola
tchau
```

```notes
7 = "Nada é copiado aqui."
9 = "A closure vê o valor novo."
```

## armadilha_mudanca_tardia.go

{{quiz:c2-trap-1}}

# Variáveis de laço

- Desde o Go 1.22 cada volta tem uma variável nova.
- Uma variável declarada antes do laço é uma só.
- A linha `go` do `go.mod` decide qual regra vale.

## ideia.md

```md
# Variáveis de laço
- Desde o Go 1.22, uma variável declarada por um laço `for` é nova a cada volta, então cada closure fica com a sua.
- Antes disso, uma variável servia o laço inteiro, e closures que rodavam depois viam todas o último valor.
- A correção antiga era `v := v` dentro do laço: uma cópia que pertence àquela volta.
- A regra segue a linha `go` do `go.mod`, não a ferramenta instalada: um módulo que diz `go 1.21` mantém o comportamento antigo.
- Uma variável declarada antes do laço continua sendo uma só.
- Veja a documentação do Go, "Fixing For Loops in Go 1.22".
```

```notes
2 = "O padrão nos módulos atuais."
4 = "Você ainda vai encontrar isso em código antigo."
5 = "Confira o módulo antes de confiar no laço."
6 = "A regra nova só cobre as variáveis do próprio laço."
```

## uma_por_volta.go

```go
package main

import "fmt"

func main() {
	var tarefas []func()
	for i := range 3 {
		tarefas = append(tarefas, func() { fmt.Print(i, " ") })
	}
	for _, tarefa := range tarefas {
		tarefa()
	}
	fmt.Println()
}
```

```output
0 1 2 
```

```notes
7 = "Um `i` novo a cada volta."
11 = "Roda depois que o laço acabou."
```

## variavel_compartilhada.go

```go
package main

import "fmt"

func main() {
	var tarefas []func()
	var i int
	for i = 0; i < 3; i++ {
		tarefas = append(tarefas, func() { fmt.Print(i, " ") })
	}
	for _, tarefa := range tarefas {
		tarefa()
	}
	fmt.Println()
}
```

```output
3 3 3 
```

```notes
7 = "Declarada fora, então só existe uma."
12 = "As três leem o valor final."
```

## incidente_trabalhadores.log

{{quiz:c3-incident-1}}

# Opções e valores de método

- Ajustes opcionais podem ser funções.
- O construtor aplica cada uma sobre os padrões.
- `obj.Metodo` é um valor de função.

## ideia.md

```md
# Opções e valores de método
- Com muitos ajustes, uma lista longa de parâmetros é difícil de ler e fácil de trocar.
- Opções funcionais: um tipo como `type Opcao func(*Servidor)`, um construtor por ajuste (`ComPorta`) e um último parâmetro `opcoes ...Opcao`.
- O construtor preenche os padrões primeiro e depois roda cada opção sobre o valor.
- `obj.Metodo` sem a chamada é um valor de método: uma função já ligada a `obj`.
- Com receptor de valor, o objeto é copiado quando o valor de método é criado. Com receptor de ponteiro, ele guarda o ponteiro.
- Veja a documentação do Go, "Effective Go".
```

```notes
3 = "Um ajuste novo não muda as chamadas antigas."
5 = "O receptor é ligado agora, a chamada vem depois."
6 = "Isto decide se mudanças posteriores aparecem."
```

## opcoes.go

```go
package main

import "fmt"

type Servidor struct {
	Endereco   string
	Espera     int
	Tentativas int
}

type Opcao func(*Servidor)

func ComEspera(s int) Opcao {
	return func(srv *Servidor) { srv.Espera = s }
}

func NovoServidor(end string, opcoes ...Opcao) Servidor {
	srv := Servidor{Endereco: end, Espera: 30, Tentativas: 3}
	for _, opcao := range opcoes {
		opcao(&srv)
	}
	return srv
}

func main() {
	fmt.Println(NovoServidor("a:80"))
	fmt.Println(NovoServidor("b:80", ComEspera(5)))
}
```

```output
{a:80 30 3}
{b:80 5 3}
```

```notes
14 = "A opção é uma closure sobre `s`."
18 = "Padrões num lugar só."
20 = "Cada opção muda o que ela nomeia."
```

## valor_de_metodo.go

```go
package main

import "fmt"

type Placar struct{ n int }

func (p Placar) Ler() int    { return p.n }
func (p *Placar) Total() int { return p.n }

func main() {
	p := Placar{n: 1}
	ler, total := p.Ler, p.Total
	p.n = 5
	fmt.Println(ler(), total())
}
```

```output
1 5
```

```notes
12 = "`ler` copia `p` agora, `total` guarda `&p`."
14 = "Só `total` vê a mudança."
```

## incidente_construtor.log

{{quiz:c4-incident-1}}

# Extra: uma vez só, e o que fica vivo

- `sync.OnceFunc` roda uma função uma única vez.
- Uma closure guarda tudo o que captura.
- Capture só o pouco que precisa.

## ideia.md

```md
# Uma vez só, e o que fica vivo
- `sync.OnceFunc(f)` devolve uma função que chama `f` na primeira vez e não faz nada depois.
- Uma closure mantém o que captura enquanto a própria closure for alcançável.
- Capturar um elemento através de um slice grande mantém vivo o array de fundo inteiro.
- Copie antes o que precisa para uma variável pequena e capture essa.
- Veja o pacote `sync`.
```

```notes
2 = "Seguro mesmo com várias chamadas ao mesmo tempo."
4 = "Um índice basta para segurar tudo."
5 = "Aí o array grande pode ser coletado."
```

## uma_vez.go

```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	carregar := sync.OnceFunc(func() {
		fmt.Println("lendo config")
	})
	carregar()
	carregar()
	fmt.Println("pronto")
}
```

```output
lendo config
pronto
```

```notes
9 = "Envolve o literal."
13 = "A segunda chamada não faz nada."
```

## fica_vivo.go

```go
package main

import (
	"fmt"
	"runtime"
)

func heapGrande() bool {
	runtime.GC()
	var st runtime.MemStats
	runtime.ReadMemStats(&st)
	return st.HeapAlloc > 32<<20
}

func seguraTudo() func() byte {
	dados := make([]byte, 64<<20)
	return func() byte { return dados[0] }
}

func seguraUm() func() byte {
	dados := make([]byte, 64<<20)
	primeiro := dados[0]
	return func() byte { return primeiro }
}

func main() {
	f := seguraTudo()
	fmt.Println("seguraTudo retem:", heapGrande())
	runtime.KeepAlive(f)
	f = seguraUm()
	fmt.Println("seguraUm retem:", heapGrande())
	runtime.KeepAlive(f)
}
```

```output
seguraTudo retem: true
seguraUm retem: false
```

```notes
17 = "Lê um byte, segura 64 MB."
22 = "Copie o byte antes."
```

## incidente_memoria.log

{{quiz:c5-incident-1}}
