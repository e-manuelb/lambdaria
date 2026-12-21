+++
title = "Structs e métodos"
npc = "Mestra Estela Campo"
hello = [
  "Entre. Uma struct é uma caixa com compartimentos etiquetados, e um método é um verbo que a caixa sabe.",
  "Dê nome aos compartimentos quando os preencher, e decida cedo se o verbo age sobre uma cópia ou sobre a própria caixa.",
]
after = "Muito bem. Nomeie os campos num literal, dê receptor ponteiro aos métodos que alteram e nunca copie uma struct que guarda um lock."

[techniques.keyed-literal-over-positional]
name = "Literais com chave, não posicionais"
desc = "Escreva `Taxa{Limite: 100, Rajada: 5}` em vez de `Taxa{100, 5}`. Um literal com chave sobrevive a uma struct reordenada, e um campo ausente é um zero visível."

[techniques.pointer-receiver-when-mutating]
name = "Receptor ponteiro quando o método altera"
desc = "Um receptor por valor trabalha numa cópia, então as mudanças somem. Dê `*T` como receptor ao método que muda a struct, e mantenha todos os métodos de um tipo do mesmo tipo de receptor."

[techniques.never-copy-a-struct-with-a-lock]
name = "Nunca copiar uma struct com lock"
desc = "Um `sync.Mutex` copiado é um segundo lock que não protege nada. Passe essa struct por ponteiro, dê receptor ponteiro aos métodos e deixe o `go vet` pegar o resto."
+++

# Structs

- Uma struct agrupa campos nomeados de qualquer tipo.
- Um literal com chave nomeia os campos, e o resto começa em zero.
- `==` compara structs quando todos os campos podem ser comparados.

## ideia.md

```md
# Structs
- `type Ponto struct { X, Y int }` agrupa campos nomeados. Uma struct é um valor: copiá-la copia cada campo.
- Um literal pode nomear os campos, `Ponto{X: 1, Y: 2}`, ou listá-los por posição, `Ponto{1, 2}`. A forma posicional precisa dar todos os campos, em ordem.
- Um literal com chave pode deixar campos de fora, e eles começam no valor zero. Se alguém reordenar a struct, um literal com chave continua querendo dizer a mesma coisa.
- Uma struct aninhada é um campo como outro qualquer: `Retangulo{Max: Ponto{X: 4, Y: 5}}`.
- `==` em structs compara campo a campo, e funciona quando todos os tipos de campo podem ser comparados. Uma struct com um campo slice não pode ser comparada, e o compilador avisa.
- `%+v` imprime uma struct com os nomes dos campos, o que ajuda a depurar.
- Veja a especificação do Go, "Struct types" e "Composite literals".
```

```notes
3 = "Literais posicionais quebram em silêncio quando os campos mudam de lugar."
4 = "Campos omitidos são zero, nunca lixo."
6 = "Slices, maps e funções não podem ser comparados com `==`."
7 = "A flag de mais acrescenta os nomes."
```

## literais.go

```go
package main

import "fmt"

type Ponto struct {
	X, Y int
}

type Retangulo struct {
	Min, Max Ponto
	Nome     string
}

func main() {
	a := Ponto{X: 1, Y: 2}
	b := Ponto{1, 2}
	r := Retangulo{Max: Ponto{X: 4, Y: 5}, Nome: "caixa"}
	fmt.Println(a == b, a == Ponto{Y: 2})
	fmt.Printf("%+v\n", r)
}
```

```output
true false
{Min:{X:0 Y:0} Max:{X:4 Y:5} Nome:caixa}
```

```notes
15 = "Um literal com chave."
16 = "Um literal posicional: os dois campos, em ordem."
17 = "`Min` ficou de fora, então é o `Ponto` zero."
18 = "Mesmos valores, então iguais. O segundo tem `X` em zero."
```

## nao_comparavel.go

```go
package main

import "fmt"

type Etiquetas struct {
	Nomes []string
}

func main() {
	a := Etiquetas{Nomes: []string{"x"}}
	b := Etiquetas{Nomes: []string{"x"}}
	fmt.Println(a == b)
}
```

```output
# command-line-arguments
./nao_comparavel.go:12:14: invalid operation: a == b (struct containing []string cannot be compared)
```

```notes
12 = "Um slice dentro da struct torna o `==` ilegal."
```

## incidente_posicional.log

{{quiz:c1-incident-1}}

# Métodos e receptores

- Um método é uma função com um receptor antes do nome.
- Um receptor por valor trabalha numa cópia.
- Um receptor ponteiro pode alterar a struct.

## ideia.md

```md
# Métodos e receptores
- `func (c Carteira) Mostrar() string` declara um método em `Carteira`. A parte antes do nome é o receptor.
- Um receptor por valor recebe uma cópia da struct, como qualquer outro argumento, então uma mudança lá dentro se perde.
- Um receptor ponteiro, `func (c *Carteira) Somar(n int)`, recebe o endereço, então o método pode mudar a struct de quem chama.
- Numa variável você pode chamar os dois tipos: `c.Somar(10)` quer dizer `(&c).Somar(10)` quando `c` pode ter o endereço tomado.
- O conjunto de métodos de `Carteira` tem só os métodos de receptor por valor. O de `*Carteira` tem os dois. Isso importa para interfaces: um valor `Carteira` não satisfaz uma interface que pede um método de receptor ponteiro.
- Mantenha um tipo só por tipo: se algum método precisa de receptor ponteiro, dê um a todos.
- Veja a especificação do Go, "Method declarations" e "Method sets".
```

```notes
3 = "A mudança acontece numa cópia."
5 = "O Go toma o endereço por você quando pode."
6 = "Uma interface é uma lista de métodos (próximo mestre)."
7 = "Misturar os tipos deixa o tipo difícil de entender."
```

## receptores.go

```go
package main

import "fmt"

type Carteira struct {
	Moedas int
}

func (c Carteira) Mostrar() string {
	return fmt.Sprint(c.Moedas, " moedas")
}

func (c *Carteira) Somar(n int) {
	c.Moedas += n
}

func main() {
	c := Carteira{Moedas: 5}
	c.Somar(10)
	fmt.Println(c.Mostrar())
	p := &c
	p.Somar(1)
	fmt.Println(p.Mostrar())
}
```

```output
15 moedas
16 moedas
```

```notes
9 = "Um receptor por valor: lê uma cópia."
13 = "Um receptor ponteiro: muda a struct de verdade."
19 = "`c` tem endereço, então isto é `(&c).Somar(10)`."
22 = "Um ponteiro também pode chamar um método por valor."
```

## conjunto_de_metodos.go

```go
package main

import "fmt"

type Somador interface {
	Somar(n int)
}

type Carteira struct {
	Moedas int
}

func (c *Carteira) Somar(n int) {
	c.Moedas += n
}

func main() {
	var s Somador = Carteira{}
	s.Somar(1)
	fmt.Println("pronto")
}
```

```output
# command-line-arguments
./conjunto_de_metodos.go:18:18: cannot use Carteira{} (value of struct type Carteira) as Somador value in variable declaration: Carteira does not implement Somador (method Somar has pointer receiver)
```

```notes
5 = "A interface pede um método `Somar`."
13 = "`Somar` pertence a `*Carteira`, não a `Carteira`."
18 = "Um valor `Carteira` não basta: use `&Carteira{}`."
```

## armadilha_receptores.go

{{quiz:c2-trap-1}}

# Embutimento

- Uma struct pode guardar outra struct sem nome de campo.
- Os campos e métodos dela são promovidos ao tipo de fora.
- Isso é composição, não herança.

## ideia.md

```md
# Embutimento
- Um campo só com o tipo, como em `type Cachorro struct { Animal; Raca string }`, embute `Animal`. O campo se chama `Animal`.
- Os campos e métodos de `Animal` são promovidos: `d.Nome` quer dizer `d.Animal.Nome`, e `d.Descrever()` chama o método de `Animal`.
- Desde o Go 1.27 um literal pode usar um campo promovido como chave: `Cachorro{Nome: "Rex"}`. Antes, o literal precisava escrever `Cachorro{Animal: Animal{Nome: "Rex"}}`.
- Isso é composição: `Cachorro` tem um `Animal`, não é um tipo de `Animal`, e um `Cachorro` não é aceito onde se pede um `Animal`.
- Se o tipo de fora declara um método com o mesmo nome, o de fora vence. O de dentro continua acessível pelo caminho completo, `d.Animal.Descrever()`.
- Dois tipos embutidos com o mesmo nome de campo tornam `d.Nome` ambíguo, e o compilador recusa.
- Veja a especificação do Go, "Struct types" e "Selectors", e a documentação do Go, "Effective Go", sobre embutimento.
```

```notes
4 = "Chaves promovidas pedem o Go 1.27."
5 = "Sem herança: sem substituição."
6 = "Uma mudança silenciosa se o nome de fora é novo."
```

## embutir.go

```go
package main

import "fmt"

type Animal struct {
	Nome  string
	Patas int
}

func (a Animal) Descrever() string {
	return fmt.Sprint(a.Nome, " tem ", a.Patas, " patas")
}

type Cachorro struct {
	Animal
	Raca string
}

func main() {
	d := Cachorro{Nome: "Rex", Patas: 4, Raca: "collie"}
	fmt.Println(d.Nome, d.Animal.Nome)
	fmt.Println(d.Descrever())
}
```

```output
Rex Rex
Rex tem 4 patas
```

```notes
15 = "Sem nome de campo: `Cachorro` embute `Animal`."
20 = "Chaves promovidas num literal: Go 1.27."
21 = "Os dois caminhos chegam ao mesmo campo."
22 = "O método de `Animal`, chamado no cachorro."
```

## choque.go

```go
package main

import "fmt"

type Animal struct {
	Nome string
}

func (a Animal) Descrever() string {
	return "animal " + a.Nome
}

type Cachorro struct {
	Animal
	Raca string
}

func (d Cachorro) Descrever() string {
	return "cachorro " + d.Raca
}

func main() {
	d := Cachorro{Animal: Animal{Nome: "Rex"}, Raca: "collie"}
	fmt.Println(d.Descrever())
	fmt.Println(d.Animal.Descrever())
}
```

```output
cachorro collie
animal Rex
```

```notes
18 = "`Cachorro` declara o seu próprio `Descrever`."
24 = "O método de fora vence."
25 = "O caminho completo chega ao de dentro."
```

## incidente_metodo_escondido.log

{{quiz:c3-incident-1}}

# Construtores e o valor zero

- Um construtor é uma função comum, por hábito `NovoX`.
- Um bom valor zero já está pronto para usar, sem construtor.
- Uma struct com lock precisa viajar por ponteiro.

## ideia.md

```md
# Construtores e o valor zero
- O Go não tem construtores. Por hábito uma função chamada `NovoContador` cria o valor, confere e devolve, muitas vezes como ponteiro.
- Procure um valor zero útil: `var buf bytes.Buffer` e `var mu sync.Mutex` funcionam de imediato, sem preparo.
- Uma struct que guarda um `sync.Mutex` não pode ser copiada: a cópia é um segundo lock que não protege nada. Passe-a por ponteiro e dê receptor ponteiro aos métodos.
- O `go vet` tem uma checagem, `copylocks`, que avisa de um lock passado ou recebido por valor.
- Um construtor é necessário quando o valor zero não é válido, como um campo que não pode ficar vazio ou um map que precisa existir.
- Veja a documentação do Go, "Effective Go", sobre construtores, e a saída de `go vet help copylocks`.
```

```notes
3 = "O valor zero faz parte do projeto."
4 = "A causa usual: um receptor por valor numa struct assim."
5 = "A checagem vem ligada no `go vet`."
```

## zero_pronto.go

```go
package main

import (
	"bytes"
	"fmt"
	"sync"
)

type Contador struct {
	mu sync.Mutex
	n  int
}

func (c *Contador) Inc() {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.n++
}

func NovoContador(inicio int) *Contador {
	return &Contador{n: inicio}
}

func main() {
	var registro bytes.Buffer
	registro.WriteString("inicio;")
	c := NovoContador(10)
	c.Inc()
	var z Contador
	z.Inc()
	fmt.Fprintf(&registro, "c=%d z=%d", c.n, z.n)
	fmt.Println(registro.String())
}
```

```output
inicio;c=11 z=1
```

```notes
14 = "Receptor ponteiro: o lock fica num lugar só."
20 = "O construtor, por hábito."
25 = "Um `Buffer` zero já está pronto para escrever."
29 = "Um `Contador` zero, com lock livre, também funciona."
```

## lock_copiado.go

```go
package main

import (
	"fmt"
	"sync"
)

type Contador struct {
	mu sync.Mutex
	n  int
}

func (c Contador) Valor() int {
	return c.n
}

func main() {
	c := &Contador{n: 3}
	fmt.Println(c.Valor())
}
```

```output
lock_copiado.go:13:9: Valor passes lock by value: command-line-arguments.Contador contains sync.Mutex
```

```notes
13 = "Um receptor por valor copia a struct, e o lock junto."
```

## incidente_lock_copiado.log

{{quiz:c4-incident-1}}

# Extra: tags e layout

- Uma tag é uma string depois do campo, lida por pacotes como `encoding/json`.
- A ordem dos campos muda o tamanho de uma struct.
- Os dois são detalhes para conhecer, não para ajustar cedo.

## ideia.md

```md
# Tags e layout
- Uma tag de struct é uma string crua depois do tipo do campo, escrita entre crases, como em `json:"nome"`. O compilador a ignora, e pacotes como `encoding/json` a leem.
- `json:"nota,omitempty"` deixa o campo fora da saída quando ele guarda o valor zero.
- A CPU quer cada campo num endereço que combine com o seu tamanho, então o compilador insere preenchimento. Um `bool` antes de um `int64` deixa sete bytes sem uso.
- Pôr os campos grandes primeiro costuma encolher uma struct. Num sistema de 64 bits, `unsafe.Sizeof` mostra o tamanho em bytes.
- Faça isso só para um tipo com muitíssimos valores; para o resto, ordene os campos para ler bem.
- Veja a documentação do Go, "Effective Go", sobre tags de struct, e pkg.go.dev `encoding/json` e `unsafe`.
```

```notes
2 = "As crases formam uma string crua."
4 = "Preenchimento é espaço perdido entre campos."
5 = "Clareza primeiro, bytes depois."
```

## tags.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Jogador struct {
	Nome string `json:"nome"`
	Vida int    `json:"vida"`
	Nota string `json:"nota,omitempty"`
}

func main() {
	dados, err := json.Marshal(Jogador{Nome: "Mira", Vida: 30})
	fmt.Println(string(dados), err)
}
```

```output
{"nome":"Mira","vida":30} <nil>
```

```notes
9 = "A chave no JSON vem da tag."
11 = "Uma `Nota` vazia é descartada."
```

## preenchimento.go

```go
package main

import (
	"fmt"
	"unsafe"
)

type Solta struct {
	A bool
	B int64
	C bool
}

type Compacta struct {
	B int64
	A bool
	C bool
}

func main() {
	fmt.Println(unsafe.Sizeof(Solta{}), unsafe.Sizeof(Compacta{}))
}
```

```output
24 16
```

```notes
9 = "Um campo pequeno, depois um grande: preenchimento depois de `A`."
15 = "O campo grande primeiro, os pequenos juntos."
21 = "Bytes num sistema de 64 bits."
```
