+++
title = "Genéricos"
npc = "Mestre Tobias Molde"
hello = [
  "Chegue. Aqui na oficina um molde só serve para muitos metais, desde que você diga quais metais ele aguenta.",
  "Vai aprender a escrever o molde, a escolher o que ele aceita e a saber quando nem precisa dele.",
]
after = "Bom trabalho. Deixe o compilador deduzir os tipos, diga na restrição só o que o corpo usa e prefira uma interface quando só o comportamento muda."

[techniques.constrain-with-tilde-for-named-types]
name = "Use ~ para tipos nomeados"
desc = "Escreva `~int64` na restrição quando tipos como `type ID int64` também devem passar. Sem o `~`, só o tipo exato entra."

[techniques.require-comparable-for-keys]
name = "Exija comparable nas chaves"
desc = "Restrinja a chave com `comparable` e um tipo concreto, para o compilador recusar slices antes de o programa rodar, em vez de usar `any`."

[techniques.interface-over-generic-for-behavior]
name = "Interface quando só o comportamento muda"
desc = "Se o corpo apenas chama métodos, receba uma interface. Guarde o parâmetro de tipo para quando o tipo precisa aparecer no resultado ou nos dados."
+++

# Parâmetros de tipo

- `[T any]` declara um parâmetro de tipo antes dos parâmetros comuns.
- O compilador costuma deduzir o tipo pelos argumentos.

## ideia.md

```md
# Parâmetros de tipo
- Uma função genérica declara tipos entre colchetes: `func Map[T, U any](s []T, f func(T) U) []U`.
- `any` é a restrição que aceita todo tipo.
- Na chamada, o tipo sai dos argumentos: isso é inferência.
- Sem argumento que o revele, escreva o tipo: `Zero[bool]()`.
- `var z T` é o valor zero do tipo, seja qual for.
- Veja o blog do Go, "An Introduction To Generics".
```

```notes
3 = "`any` é um apelido de `interface{}`."
5 = "Aqui o compilador não tem de onde deduzir."
```

## mapear.go

```go
package main

import (
	"fmt"
	"strings"
)

func Mapear[T, U any](s []T, f func(T) U) []U {
	saida := make([]U, 0, len(s))
	for _, v := range s {
		saida = append(saida, f(v))
	}
	return saida
}

func main() {
	palavras := []string{"go", "rust"}
	fmt.Println(Mapear(palavras, strings.ToUpper))
	fmt.Println(Mapear(palavras, func(p string) int { return len(p) }))
}
```

```output
[GO RUST]
[2 4]
```

```notes
8 = "Entrada `T`, saída `U`."
18 = "`T` e `U` são deduzidos como `string`."
19 = "Agora `U` é `int`."
```

## inferencia.go

```go
package main

import "fmt"

func Zero[T any]() T {
	var z T
	return z
}

func Primeiro[T any](s []T) T {
	if len(s) == 0 {
		return Zero[T]()
	}
	return s[0]
}

func main() {
	fmt.Println(Primeiro([]int{7, 8}))
	fmt.Printf("%q\n", Primeiro([]string{}))
	fmt.Println(Zero[float64](), Zero[bool]())
}
```

```output
7
""
0 false
```

```notes
5 = "Não há parâmetro comum, só o resultado."
12 = "O tipo é passado adiante."
```

# Restrições

- Uma restrição é uma interface: diz quais tipos entram.
- `comparable` permite `==`; `cmp.Ordered` permite `<`.
- `~int` aceita os tipos cujo tipo subjacente é `int`.

## ideia.md

```md
# Restrições
- O corpo só pode fazer o que todos os tipos da restrição permitem.
- `int | float64` é uma união: qualquer um dos dois.
- `~float64` inclui `type Celsius float64`; `float64` sozinho não.
- `comparable` serve para chaves de mapa e `==`.
- `cmp.Ordered` reúne inteiros, floats e strings.
- Veja o blog do Go, "All your comparable types".
```

```notes
4 = "O til fala do tipo subjacente."
5 = "Também vale para `!=`."
```

## restricoes.go

```go
package main

import (
	"cmp"
	"fmt"
)

type Numero interface {
	~int | ~float64
}

type Celsius float64

func Total[T Numero](s []T) (soma T) {
	for _, v := range s {
		soma += v
	}
	return soma
}

func Maior[T cmp.Ordered](a, b T) T {
	if a > b {
		return a
	}
	return b
}

func Igual[T comparable](a, b T) bool { return a == b }

func main() {
	fmt.Println(Total([]Celsius{1.5, 2}))
	fmt.Println(Maior("anta", "boi"), Igual(3, 4))
}
```

```output
3.5
boi false
```

```notes
8 = "Uma restrição pode ser declarada com nome."
9 = "Com til, tipos nomeados entram."
14 = "O resultado nomeado começa em zero."
28 = "Só `==` e `!=` aqui."
```

## sem_til.go

```go
package main

import "fmt"

type Celsius float64

func Metade[T float64](v T) T {
	return v / 2
}

func main() {
	var c Celsius = 30
	fmt.Println(Metade(c))
}
```

```output
# command-line-arguments
./sem_til.go:13:20: Celsius does not satisfy float64 (possibly missing ~ for float64 in float64)
```

```notes
7 = "A união não tem o til."
13 = "O erro aparece na chamada."
```

## armadilha_centavos.go

{{quiz:c2-trap-1}}

## incidente_chave.log

{{quiz:c2-incident-1}}

# Tipos e métodos genéricos

- Um tipo também pode ter parâmetros: `Stack[T]`.
- Desde o Go 1.27, um método pode declarar os seus.

## ideia.md

```md
# Tipos e métodos genéricos
- `type Stack[T any] struct` vale para qualquer elemento; `Stack[string]` é um tipo concreto.
- O método repete o nome do parâmetro no receptor: `func (s *Stack[T]) Push(v T)`.
- Go 1.27 trouxe métodos genéricos: `func (b Box[T]) Apply[U any](...)`.
- Uma interface não pode declarar método com parâmetros de tipo, e um método genérico não satisfaz método de interface.
- Veja as notas da versão Go 1.27.
```

```notes
3 = "O receptor usa `T` sem repetir a restrição."
4 = "Antes da 1.27 isso pedia uma função solta."
```

## pilha.go

```go
package main

import "fmt"

type Pilha[T any] struct {
	itens []T
}

func (p *Pilha[T]) Empilhar(v T) {
	p.itens = append(p.itens, v)
}

func (p *Pilha[T]) Tirar() (T, bool) {
	var zero T
	if len(p.itens) == 0 {
		return zero, false
	}
	v := p.itens[len(p.itens)-1]
	p.itens = p.itens[:len(p.itens)-1]
	return v, true
}

func main() {
	var p Pilha[string]
	p.Empilhar("a")
	p.Empilhar("b")
	v, ok := p.Tirar()
	fmt.Println(v, ok)
	fmt.Printf("%T\n", p)
}
```

```output
b true
main.Pilha[string]
```

```notes
5 = "O elemento é escolhido por quem usa."
13 = "Devolve também se havia algo."
24 = "Um tipo genérico precisa ser instanciado."
29 = "O nome inclui o argumento de tipo."
```

## metodo_generico.go

```go
package main

import (
	"fmt"
	"strconv"
)

type Caixa[T any] struct {
	valor T
}

func (c Caixa[T]) Aplicar[U any](f func(T) U) Caixa[U] {
	return Caixa[U]{f(c.valor)}
}

func main() {
	n := Caixa[int]{21}
	texto := n.Aplicar(strconv.Itoa)
	dobro := n.Aplicar(func(v int) int { return v * 2 })
	fmt.Printf("%q %d\n", texto.valor, dobro.valor)
}
```

```output
"21" 42
```

```notes
12 = "`U` pertence só ao método."
18 = "`U` é deduzido como `string`."
19 = "Outra chamada, outro `U`."
```

## incidente_interface.log

{{quiz:c3-incident-1}}

# Autorreferência e limites

- Desde o Go 1.26, a restrição pode citar o próprio tipo.
- Se só o comportamento muda, uma interface basta.

## ideia.md

```md
# Autorreferência e limites
- `type Ordered[T Ordered[T]] interface { Less(T) bool }` pede tipos que se comparam consigo mesmos.
- Uma função restrita a `Ordered[T]` devolve o mesmo tipo que recebeu, não uma interface.
- Se o corpo só chama métodos, receba a interface: valores de tipos diferentes cabem no mesmo slice.
- Se cada tipo precisa de um código diferente, duas funções simples são mais claras.
- Veja o blog do Go, "When To Use Generics".
```

```notes
2 = "Novo desde o Go 1.26."
4 = "Cada valor traz o seu método."
```

## auto_referencia.go

```go
package main

import "fmt"

type Ordenavel[T Ordenavel[T]] interface {
	Menor(T) bool
}

type Versao struct{ maior, menor int }

func (v Versao) Menor(o Versao) bool {
	if v.maior != o.maior {
		return v.maior < o.maior
	}
	return v.menor < o.menor
}

func MaisAntiga[T Ordenavel[T]](primeira T, resto ...T) T {
	for _, v := range resto {
		if v.Menor(primeira) {
			primeira = v
		}
	}
	return primeira
}

func main() {
	fmt.Println(MaisAntiga(Versao{1, 4}, Versao{1, 2}, Versao{2, 0}))
}
```

```output
{1 2}
```

```notes
5 = "A interface se refere a si mesma."
11 = "O argumento tem o mesmo tipo do receptor."
28 = "Sai uma versão, não uma interface."
```

## so_comportamento.go

```go
package main

import "fmt"

type Forma interface {
	Area() int
}

type Quadrado struct{ lado int }
type Retangulo struct{ l, a int }

func (q Quadrado) Area() int  { return q.lado * q.lado }
func (r Retangulo) Area() int { return r.l * r.a }

func Somar(formas []Forma) (total int) {
	for _, f := range formas {
		total += f.Area()
	}
	return total
}

func main() {
	fmt.Println(Somar([]Forma{Quadrado{2}, Retangulo{2, 3}}))
}
```

```output
10
```

```notes
15 = "Um slice pode misturar formas."
23 = "Nenhum parâmetro de tipo foi preciso."
```

## incidente_ajudante.log

{{quiz:c4-incident-1}}

# Extra: por dentro e apelidos

- O compilador reaproveita código entre tipos de mesmo formato.
- Um apelido de tipo também pode ser genérico.

## ideia.md

```md
# Extra: por dentro e apelidos
- Go compila genéricos por formato de GC: tipos parecidos na memória podem dividir o mesmo código, com um dicionário que diz qual é o tipo.
- É um detalhe de implementação: meça antes de supor que genérico é mais rápido ou mais lento.
- `type Set[T comparable] = map[T]struct{}` é um apelido genérico (Go 1.24).
- Um apelido não cria tipo novo: é o mesmo tipo com outro nome.
```

```notes
4 = "Com `=`, é apelido."
5 = "Por isso não se declaram métodos nele."
```

## apelido.go

```go
package main

import "fmt"

type Conjunto[T comparable] = map[T]struct{}

func Incluir[T comparable](c Conjunto[T], v T) {
	c[v] = struct{}{}
}

func main() {
	vistos := Conjunto[string]{}
	Incluir(vistos, "go")
	Incluir(vistos, "go")
	fmt.Println(len(vistos))
	fmt.Printf("%T\n", vistos)
}
```

```output
1
map[string]struct {}
```

```notes
5 = "Apelido com parâmetro de tipo."
16 = "`%T` mostra o tipo por trás do apelido."
```
