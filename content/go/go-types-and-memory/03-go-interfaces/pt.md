+++
title = "Interfaces"
npc = "Mestra Iris Contrato"
hello = [
  "Sente. Uma interface é uma descrição de cargo: lista o que você precisa saber fazer e não diz nada sobre quem você é.",
  "Peça a menor descrição de cargo que faz o serviço, e aprenda a ver o que de fato há dentro da caixa que lhe entregaram.",
]
after = "Muito bem. Aceite interfaces, devolva tipos concretos, confira toda asserção de tipo e nunca devolva um nil tipado como erro."

[techniques.accept-interface-return-struct]
name = "Aceite interfaces, devolva structs"
desc = "Deixe a função receber a pequena interface de que precisa e devolver um tipo concreto. Quem chama pode passar um falso nos testes, e ninguém fica preso à sua interface."

[techniques.comma-ok-type-assertion]
name = "A asserção de tipo com vírgula-ok"
desc = "Escreva `v, ok := x.(T)` em vez de `x.(T)`. A forma curta dá pânico quando o tipo dinâmico é outro, e a de dois valores entrega o `ok` para testar."

[techniques.return-plain-nil-not-typed-nil]
name = "Devolva nil puro, não um nil tipado"
desc = "Uma interface que guarda um ponteiro nil não é `nil`. Devolva o literal `nil` no caminho de sucesso, para que `err != nil` diga o que parece dizer."
+++

# Interfaces implícitas

- Uma interface é uma lista de métodos.
- Um tipo a satisfaz só por ter esses métodos, sem declarar nada.
- `fmt.Stringer` e `io.Writer` são as pequenas que você encontra primeiro.

## ideia.md

```md
# Interfaces implícitas
- `type Stringer interface { String() string }` lista um método. Qualquer tipo com `String() string` a satisfaz, e nada na declaração dele diz isso.
- O `fmt` procura `String` ao imprimir um valor, então acrescentar esse método muda como `Println` e `%v` mostram o seu tipo.
- `io.Writer` pede `Write([]byte) (int, error)`. Tudo que tem esse método pode receber `fmt.Fprintf` e `io.Copy`.
- Como a satisfação é implícita, um pacote pode definir uma interface para um tipo que nunca viu.
- Um valor de interface guarda duas coisas: um tipo dinâmico e um valor desse tipo.
- Veja a especificação do Go, "Interface types", e a documentação de `fmt` e `io`.
```

```notes
2 = "Nenhuma palavra `implements` em lugar algum."
4 = "O método é reconhecido por nome e assinatura."
6 = "Duas partes, o que volta a importar no capítulo 4."
```

## stringer.go

```go
package main

import "fmt"

type Moeda int

func (m Moeda) String() string {
	return fmt.Sprintf("%d de ouro", int(m))
}

func main() {
	var m Moeda = 3
	fmt.Println(m)
	fmt.Printf("%v e %s\n", m, m)
}
```

```output
3 de ouro
3 de ouro e 3 de ouro
```

```notes
7 = "Este método faz de `Moeda` um `fmt.Stringer`."
13 = "O `Println` acha o `String` sozinho."
```

## escritor.go

```go
package main

import (
	"fmt"
	"io"
	"strings"
)

type Contador struct {
	Total int
}

func (c *Contador) Write(p []byte) (int, error) {
	c.Total += len(p)
	return len(p), nil
}

func main() {
	var c Contador
	var w io.Writer = &c
	fmt.Fprintf(w, "ola %d", 42)
	n, _ := io.Copy(w, strings.NewReader("abc"))
	fmt.Println(c.Total, n)
}
```

```output
9 3
```

```notes
13 = "O único método de `io.Writer`."
20 = "O ponteiro satisfaz a interface, pois o método tem receptor ponteiro."
21 = "`Fprintf` escreve em qualquer `io.Writer`."
22 = "`io.Copy` lê de um `Reader` e escreve num `Writer`."
```

# Interfaces pequenas

- Defina a interface onde ela é usada, não onde é implementada.
- Deixe só os métodos que o código de fato chama.
- Receba uma interface, devolva um tipo concreto.

## ideia.md

```md
# Interfaces pequenas
- Quem consome é dono da interface: uma função que só precisa de `Enviar` declara uma interface com `Enviar`, seja o que for que o tipo real saiba fazer.
- Uma interface pequena é fácil de satisfazer, então um teste passa um falso minúsculo no lugar do verdadeiro.
- Aceite interfaces, devolva structs: parâmetros são interfaces, resultados são tipos concretos. Quem chama vê todos os campos e métodos, e não fica preso a uma lista que você escolheu.
- `var _ Avisador = (*Correio)(nil)` pede ao compilador que confira, na compilação, que `*Correio` tem os métodos.
- Quando falta um método, o erro o nomeia.
- Prefira um ou dois métodos por interface, como `io.Reader`, que tem um.
- Veja os provérbios do Go e a documentação de `io`, cheia de interfaces de um método.
```

```notes
2 = "A interface mora ao lado do código que a chama."
4 = "Devolva o tipo concreto no construtor."
5 = "Uma variável em branco que existe só para a conferência."
```

## consumidor.go

```go
package main

import "fmt"

type Avisador interface {
	Enviar(msg string) error
}

type Correio struct {
	Enviados int
}

var _ Avisador = (*Correio)(nil)

func (c *Correio) Enviar(msg string) error {
	c.Enviados++
	fmt.Println("correio:", msg)
	return nil
}

type Falso struct {
	Ultima string
}

func (f *Falso) Enviar(msg string) error {
	f.Ultima = msg
	return nil
}

func Alertar(a Avisador, nivel int) error {
	return a.Enviar(fmt.Sprint("nivel ", nivel))
}

func NovoCorreio() *Correio {
	return &Correio{}
}

func main() {
	c := NovoCorreio()
	Alertar(c, 2)
	f := &Falso{}
	Alertar(f, 3)
	fmt.Println(c.Enviados, f.Ultima)
}
```

```output
correio: nivel 2
1 nivel 3
```

```notes
5 = "Um método é tudo de que `Alertar` precisa."
13 = "Uma conferência na compilação de que `*Correio` é um `Avisador`."
21 = "Um falso de teste com um método."
30 = "O parâmetro é a pequena interface."
34 = "O construtor devolve o tipo concreto."
```

## metodo_faltando.go

```go
package main

import "fmt"

type Avisador interface {
	Enviar(msg string) error
	Fechar() error
}

type Correio struct{}

func (c *Correio) Enviar(msg string) error {
	return nil
}

func main() {
	var a Avisador = &Correio{}
	fmt.Println(a)
}
```

```output
# command-line-arguments
./metodo_faltando.go:17:19: cannot use &Correio{} (value of type *Correio) as Avisador value in variable declaration: *Correio does not implement Avisador (missing method Fechar)
```

```notes
7 = "Um segundo método que ninguém implementou."
17 = "O erro nomeia o método que falta."
```

## incidente_interface_grande.log

{{quiz:c2-incident-1}}

# Asserções e type switches

- Uma asserção de tipo lê o tipo dinâmico de dentro de uma interface.
- A forma de dois valores diz se deu certo.
- Um type switch tenta vários tipos em sequência.

## ideia.md

```md
# Asserções e type switches
- `any` é a interface sem métodos, então todo valor cabe nela.
- `x.(T)` afirma que o tipo dinâmico de `x` é `T`. Se não for, o programa dá pânico.
- `v, ok := x.(T)` nunca dá pânico: `ok` é falso e `v` é o valor zero de `T` quando o tipo é outro.
- `x.(Interface)` pergunta se o tipo dinâmico tem certos métodos, um jeito de sondar uma habilidade opcional.
- Um `switch t := v.(type)` tenta vários casos em ordem, e `t` tem o tipo do caso dentro de cada ramo. Um `case nil` pega uma interface que não guarda nada.
- Acrescente um `default` para que um tipo inesperado não passe batido.
- Veja a especificação do Go, "Type assertions" e "Type switches".
```

```notes
4 = "Use esta forma quando o tipo não é certo."
6 = "Vale o primeiro caso que casar."
7 = "Perdas silenciosas começam sem um default."
```

## asserir.go

```go
package main

import "fmt"

func main() {
	var x any = "gopher"
	s, ok := x.(string)
	n, ok2 := x.(int)
	fmt.Println(s, ok)
	fmt.Println(n, ok2)
	if r, ok := x.(fmt.Stringer); ok {
		fmt.Println("stringer", r)
	} else {
		fmt.Println("nao e stringer")
	}
}
```

```output
gopher true
0 false
nao e stringer
```

```notes
6 = "Uma string guardada num `any`."
7 = "O tipo certo: `ok` é verdadeiro."
8 = "O tipo errado: valor zero e falso."
11 = "Sondando um método em vez de um tipo."
```

## trocar_tipo.go

```go
package main

import (
	"fmt"
	"time"
)

func descrever(v any) string {
	switch t := v.(type) {
	case nil:
		return "nada"
	case int:
		return fmt.Sprint("inteiro ", t+1)
	case string, []byte:
		return fmt.Sprintf("texto %v", t)
	case time.Duration:
		return "espera " + t.String()
	case error:
		return "erro " + t.Error()
	default:
		return fmt.Sprintf("outro %T", t)
	}
}

func main() {
	for _, v := range []any{nil, 41, "go", 1500 * time.Millisecond, fmt.Errorf("estouro"), 2.5} {
		fmt.Println(descrever(v))
	}
}
```

```output
nada
inteiro 42
texto go
espera 1.5s
erro estouro
outro float64
```

```notes
9 = "Aqui `t` é o tipo dinâmico em cada caso."
10 = "Um caso `nil` pega uma interface vazia."
14 = "Dois tipos num caso mantêm `t` como `any`."
20 = "O default nomeia o que mais chegou."
```

## armadilha_asserir.go

{{quiz:c3-trap-1}}

## incidente_troca.log

{{quiz:c3-incident-1}}

# A armadilha do nil tipado

- Uma interface só é nil quando o tipo e o valor são nil.
- Um ponteiro nil dentro de uma interface faz uma interface não nil.
- Devolva o literal `nil` quando não há erro.

## ideia.md

```md
# A armadilha do nil tipado
- Um valor de interface é `nil` só quando não tem tipo dinâmico nem valor.
- Atribuir um `*ErroLeitura` nil a um `error` dá uma interface com tipo `*ErroLeitura` e valor nil. Compará-la com `nil` dá falso.
- A causa usual: a função declara `var perro *ErroLeitura`, preenche só na falha e termina com `return perro`.
- A correção é devolver o literal `nil` no caminho de sucesso, e o ponteiro só numa falha de verdade.
- `%T` imprime o tipo dinâmico, o que deixa a armadilha visível.
- Declare o resultado como `error` e nunca guarde um ponteiro concreto numa variável que depois será devolvida como um.
- Veja a entrada do FAQ do Go "Why is my nil error value not equal to nil?".
```

```notes
2 = "Uma metade não basta: as duas precisam estar vazias."
5 = "O caminho de sucesso deveria dizer `return nil`."
6 = "`%T` mostra o tipo escondido."
```

## nil_tipado.go

```go
package main

import "fmt"

type ErroLeitura struct {
	Linha int
}

func (e *ErroLeitura) Error() string {
	return fmt.Sprint("erro na linha ", e.Linha)
}

func ler(texto string) error {
	var perro *ErroLeitura
	if texto == "ruim" {
		perro = &ErroLeitura{Linha: 3}
	}
	return perro
}

func main() {
	err := ler("bom")
	fmt.Println(err == nil)
	fmt.Printf("%T\n", err)
	if err != nil {
		fmt.Println("tratado como falha")
	}
}
```

```output
false
*main.ErroLeitura
tratado como falha
```

```notes
14 = "Uma variável de ponteiro tipado, nil se nada falhar."
18 = "Devolve o nil tipado também no sucesso."
23 = "Parece que deveria ser verdadeiro."
24 = "O tipo está lá mesmo com o ponteiro nil."
```

## nil_puro.go

```go
package main

import "fmt"

type ErroLeitura struct {
	Linha int
}

func (e *ErroLeitura) Error() string {
	return fmt.Sprint("erro na linha ", e.Linha)
}

func ler(texto string) error {
	if texto == "ruim" {
		return &ErroLeitura{Linha: 3}
	}
	return nil
}

func main() {
	for _, t := range []string{"bom", "ruim"} {
		err := ler(t)
		fmt.Println(err == nil)
		if err != nil {
			fmt.Println(err)
		}
	}
}
```

```output
true
false
erro na linha 3
```

```notes
15 = "Uma falha de verdade devolve o ponteiro."
17 = "O sucesso devolve o literal `nil`."
```

## incidente_nil_tipado.log

{{quiz:c4-incident-1}}

# Extra: embutir e any

- Uma interface pode listar outras interfaces, o que junta os métodos delas.
- Valores `any` podem ser comparados, e os tipos dinâmicos contam.
- Use `any` com parcimônia: o compilador não ajuda quando o tipo some.

## ideia.md

```md
# Embutir e any
- Uma interface pode embutir outras: `type Deposito interface { Gravador; Carregador }` pede todos os métodos das duas. `io.ReadWriter` é feita assim.
- Um valor de uma interface maior pode ser usado onde se pede uma menor, pois tem todos os métodos da menor.
- Dois valores de interface são iguais quando os tipos dinâmicos são iguais e os valores são iguais. `1` e `1.0` são tipos diferentes, então diferem.
- Comparar dois valores de interface cujo tipo dinâmico não é comparável, como um slice, dá pânico na execução.
- `any` tira as conferências do compilador: use para contêineres e formatação, não para parâmetros comuns.
- Interfaces maiores são mais difíceis de falsear: prefira combinar pequenas quando quem chama precisa de várias habilidades.
```

```notes
2 = "A interface combinada pede todos os métodos."
4 = "O tipo faz parte do que é comparado."
6 = "Uma regra prática, não uma lei."
```

## embutir_interface.go

```go
package main

import (
	"bytes"
	"fmt"
	"io"
)

type Gravador interface {
	Gravar(s string)
}

type Carregador interface {
	Carregar() string
}

type Deposito interface {
	Gravador
	Carregador
}

type Memoria struct {
	dados string
}

func (m *Memoria) Gravar(s string)  { m.dados = s }
func (m *Memoria) Carregar() string { return m.dados }

func main() {
	var d Deposito = &Memoria{}
	d.Gravar("guardado")
	var c Carregador = d
	fmt.Println(d.Carregar(), c.Carregar())
	var rw io.ReadWriter = &bytes.Buffer{}
	fmt.Fprint(rw, "oi")
	dados, _ := io.ReadAll(rw)
	fmt.Println(string(dados))
}
```

```output
guardado guardado
oi
```

```notes
17 = "`Deposito` é a união de duas interfaces pequenas."
32 = "Um `Deposito` serve onde se pede um `Carregador`."
34 = "`io.ReadWriter` é feita do mesmo jeito."
```

## valores_any.go

```go
package main

import "fmt"

func main() {
	var a any = 1
	var b any = 1.0
	var c any = 1
	fmt.Println(a == b, a == c)
	fmt.Printf("%T %T\n", a, b)
}
```

```output
false true
int float64
```

```notes
7 = "Um `int` e um `float64` em dois valores `any`."
9 = "Tipos diferentes nunca são iguais."
10 = "`%T` mostra o que há dentro."
```
