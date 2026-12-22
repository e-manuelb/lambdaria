+++
title = "Embrulhar e inspecionar erros"
npc = "Mestra Odete Corrente"
hello = [
  "Uma mensagem conta a uma pessoa o que houve. Uma cadeia deixa o programa perguntar o que houve, elo por elo.",
  "Guarde os elos de que quem chama precisa e corte os que um estranho nunca deveria ver.",
]
after = "Muito bem. Embrulhe para dar contexto, pergunte com `Is` e `As` e decida de propósito o que sai dos seus muros."

[techniques.match-wrapped-errors-with-is]
name = "Compare erros embrulhados com Is"
desc = "Pergunte com `errors.Is(err, ErrX)` em vez de `err == ErrX`. Ele percorre a cadeia toda, então acrescentar contexto com `%w` não quebra o teste."

[techniques.extract-typed-errors-with-as]
name = "Extraia erros tipados com As"
desc = "Quando precisar dos campos de um erro, use `errors.AsType` ou `errors.As`, que acham o tipo em qualquer ponto da cadeia. Não interprete a mensagem."

[techniques.hide-internal-causes-at-the-boundary]
name = "Esconda as causas internas na fronteira"
desc = "O que sai para um cliente é uma mensagem que você escolheu. Registre a causa interna e não a envie nem a embrulhe para quem é de fora."
+++

# Embrulhar com %w

- `%w` guarda a causa dentro do novo erro.
- O resultado é uma cadeia de erros.
- `%v` guarda só o texto.

## ideia.md

```md
# Embrulhar com %w
- `fmt.Errorf("carregar: %w", err)` cria um erro cuja mensagem inclui a causa e que também a guarda.
- Cada embrulho acrescenta um elo: a cadeia vai do seu contexto até a primeira falha.
- `errors.Unwrap(err)` devolve o próximo elo, ou `nil` quando não há. Você raramente o chama direto.
- Com `%v` o texto fica igual, mas a cadeia termina ali.
- Embrulhar é uma promessa: quem chama pode testar a causa, e trocá-la pode quebrá-lo.
- Use `%v` quando a causa é um detalhe privado, como qual banco de dados você usa.
- Uma causa enviada a um cliente pode revelar tabelas, servidores e caminhos. Registre-a e responda com as suas palavras.
- Veja a documentação do Go, "Working with Errors in Go 1.13".
```

```notes
3 = "O contexto antes, a causa no fim."
6 = "`%v` corta a cadeia de propósito."
9 = "O log é privado, a resposta não."
```

## cadeia.go

```go
package main

import (
	"errors"
	"fmt"
)

func main() {
	raiz := errors.New("cartao vencido")
	cobranca := fmt.Errorf("cobrar: %w", raiz)
	pedido := fmt.Errorf("pedido 7: %w", cobranca)
	fmt.Println(pedido)
	for e := pedido; e != nil; e = errors.Unwrap(e) {
		fmt.Println("-", e)
	}
}
```

```output
pedido 7: cobrar: cartao vencido
- pedido 7: cobrar: cartao vencido
- cobrar: cartao vencido
- cartao vencido
```

```notes
11 = "Um segundo elo sobre o primeiro."
13 = "Percorre a cadeia até o fim."
```

## embrulhar_ou_nao.go

```go
package main

import (
	"errors"
	"fmt"
)

var ErrBloqueada = errors.New("conta bloqueada")

func main() {
	comCausa := fmt.Errorf("entrar: %w", ErrBloqueada)
	semCausa := fmt.Errorf("entrar: %v", ErrBloqueada)
	fmt.Println(comCausa)
	fmt.Println(semCausa)
	fmt.Println(errors.Unwrap(comCausa))
	fmt.Println(errors.Unwrap(semCausa))
}
```

```output
entrar: conta bloqueada
entrar: conta bloqueada
conta bloqueada
<nil>
```

```notes
12 = "Mesmo texto de cima, sem elo."
16 = "Nada por baixo."
```

## incidente_resposta_api.log

{{quiz:c1-incident-1}}

# Is, As e AsType

- `errors.Is` procura um valor.
- `errors.AsType` procura um tipo.
- Os dois percorrem a cadeia toda.

## ideia.md

```md
# Is, As e AsType
- `errors.Is(err, ErrNotFound)` é verdadeiro se algum elo da cadeia for aquele valor.
- `==` olha só o erro de fora, então um embrulho o torna falso.
- Um tipo de erro próprio carrega dados. `errors.As(err, &alvo)` acha um elo do tipo do alvo e o guarda.
- O alvo precisa ser um ponteiro não nil para uma variável, senão o `As` entra em panic.
- Desde o Go 1.26, `errors.AsType[T](err)` devolve o valor e um `bool`, sem declarar variável antes.
- Uma asserção de tipo como `err.(*T)` também olha só o erro de fora.
- Veja a documentação de `errors` e as "Go 1.26 Release Notes".
```

```notes
3 = "Teste de valor: use com sentinelas."
5 = "Teste de tipo: use quando precisar dos campos."
7 = "O tipo vai entre os colchetes."
```

## comparar_is.go

```go
package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
)

func lerRegras() error {
	_, err := os.ReadFile("regras.txt")
	if err != nil {
		return fmt.Errorf("ler regras: %w", err)
	}
	return nil
}

func main() {
	err := lerRegras()
	fmt.Println(err == fs.ErrNotExist)
	fmt.Println(errors.Is(err, fs.ErrNotExist))
}
```

```output
false
true
```

```notes
13 = "Um embrulho em volta do erro do sistema."
21 = "Achado mais fundo na cadeia."
```

## extrair_tipo.go

```go
package main

import (
	"errors"
	"fmt"
)

type ErroEstoque struct {
	Item  string
	Resta int
}

func (e *ErroEstoque) Error() string {
	return "falta " + e.Item
}

func main() {
	err := fmt.Errorf("vender: %w", &ErroEstoque{Item: "corda", Resta: 2})
	if ee, ok := errors.AsType[*ErroEstoque](err); ok {
		fmt.Println(ee.Item, ee.Resta)
	}
	var alvo *ErroEstoque
	if errors.As(err, &alvo) {
		fmt.Println(alvo)
	}
}
```

```output
corda 2
falta corda
```

```notes
19 = "Go 1.26: valor e `ok` numa chamada."
23 = "A forma antiga, por um ponteiro."
```

## incidente_retentativa.log

{{quiz:c2-incident-1}}

# Tipos de erro próprios

- Um struct pode levar os fatos da falha.
- Devolva `nil` puro no sucesso.
- O `go vet` pega um engano de `%w`.

## ideia.md

```md
# Tipos de erro próprios
- Um tipo de erro próprio é qualquer tipo com `Error() string`, em geral um struct com campos como linha ou status.
- Com receptor de ponteiro, só `*T` é `error`. Com receptor de valor, `T` e `*T` são.
- Dê ao tipo um método `Unwrap() error` e ele entra na cadeia.
- Uma função que devolve `error` precisa devolver o literal `nil` no sucesso: um `*T` nil dentro da interface não é `nil`.
- Com receptor de valor, `%w` recebendo `&e` embrulha o ponteiro, e o `errors.Is` contra o valor falha.
- Desde o Go 1.27, o `go vet` aponta esse caso.
- Veja as "Go 1.27 Release Notes".
```

```notes
4 = "O receptor decide qual tipo é o erro."
6 = "O nil tipado do mestre de interfaces."
8 = "O vet pega antes de rodar."
```

## erro_de_linha.go

```go
package main

import (
	"errors"
	"fmt"
	"strconv"
)

type ErroDeLinha struct {
	Linha int
	Causa error
}

func (e *ErroDeLinha) Error() string {
	return fmt.Sprintf("linha %d: %v", e.Linha, e.Causa)
}

func (e *ErroDeLinha) Unwrap() error { return e.Causa }

func ler(linha int, texto string) error {
	if _, err := strconv.Atoi(texto); err != nil {
		return &ErroDeLinha{Linha: linha, Causa: err}
	}
	return nil
}

func main() {
	err := ler(3, "dez")
	fmt.Println(err)
	fmt.Println(errors.Is(err, strconv.ErrSyntax))
	fmt.Println(ler(4, "10") == nil)
}
```

```output
linha 3: strconv.Atoi: parsing "dez": invalid syntax
true
true
```

```notes
18 = "Torna a causa alcançável."
24 = "Um `nil` literal, não um ponteiro nil."
```

## embrulhar_ponteiro.go

```go
package main

import (
	"errors"
	"fmt"
)

type Vencido struct{ Dias int }

func (v Vencido) Error() string {
	return fmt.Sprintf("venceu faz %d dias", v.Dias)
}

func main() {
	causa := Vencido{Dias: 3}
	err := fmt.Errorf("renovar: %w", &causa)
	fmt.Println(errors.Is(err, causa))
}
```

```output
embrulhar_ponteiro.go:16:30: %w wants operand of error type Vencido, not pointer type *Vencido (defeats errors.Is)
```

```notes
10 = "Um receptor de valor."
16 = "O vet rejeita o `&` aqui."
```

## armadilha_validar.go

{{quiz:c3-trap-1}}

# Vários erros de uma vez

- `errors.Join` agrupa vários erros.
- `%w` pode aparecer mais de uma vez.
- `Is` procura em todos os ramos.

## ideia.md

```md
# Vários erros de uma vez
- `errors.Join(a, b)` devolve um erro que guarda os dois. A mensagem tem uma linha por erro.
- O `Join` ignora argumentos `nil` e devolve `nil` se todos forem `nil`.
- Assim dá para juntar falhas num slice e devolver `errors.Join(errs...)` no fim.
- O `fmt.Errorf` também aceita dois `%w`, e o novo erro guarda as duas causas.
- A cadeia vira uma árvore. `errors.Is` e `errors.As` procuram nela toda.
- `errors.Unwrap` devolve `nil` para um erro assim, então use `Is` ou `As`.
- Veja a documentação de `errors`, função `Join`.
```

```notes
4 = "Tudo `nil` significa sucesso."
6 = "Duas causas sob um contexto."
8 = "O `Unwrap` segue um elo só."
```

## juntar_todos.go

```go
package main

import (
	"errors"
	"fmt"
)

var (
	ErrSemNome  = errors.New("nome vazio")
	ErrSemLugar = errors.New("lugar nao escolhido")
)

func conferir(nome string, lugar int) error {
	var errs []error
	if nome == "" {
		errs = append(errs, ErrSemNome)
	}
	if lugar == 0 {
		errs = append(errs, ErrSemLugar)
	}
	return errors.Join(errs...)
}

func main() {
	err := conferir("", 0)
	fmt.Println(err)
	fmt.Println(errors.Is(err, ErrSemLugar))
	fmt.Println(conferir("Bia", 4))
}
```

```output
nome vazio
lugar nao escolhido
true
<nil>
```

```notes
21 = "Um erro, ou `nil` se o slice estiver vazio."
27 = "Procura em todos os ramos."
```

## duas_causas.go

```go
package main

import (
	"errors"
	"fmt"
)

func main() {
	principal := errors.New("principal fora")
	reserva := errors.New("reserva fora")
	err := fmt.Errorf("salvar: %w; %w", principal, reserva)
	fmt.Println(err)
	fmt.Println(errors.Is(err, principal), errors.Is(err, reserva))
	fmt.Println(errors.Unwrap(err))
}
```

```output
salvar: principal fora; reserva fora
true true
<nil>
```

```notes
11 = "As duas causas são guardadas."
14 = "Imprime `<nil>` aqui."
```

## incidente_cadastro.log

{{quiz:c4-incident-1}}

# Extra: erros numa biblioteca

- Erros exportados fazem parte da API.
- Ofereça um valor, um tipo ou um comportamento.
- Exporte só o que quem chama precisa.

## ideia.md

```md
# Extra: erros numa biblioteca
- Um sentinela como `ErrNotFound` responde "qual caso?" e não leva dados.
- Um tipo exportado responde "o quê exatamente?": quem chama lê os campos.
- Uma interface de comportamento responde "posso tentar de novo?" sem citar tipo concreto.
- Declare como `interface { error; Temporary() bool }` e procure com `errors.AsType`.
- Tudo o que você exporta vira dependência de quem chama, e mudar quebra o código deles.
- Embrulhe o erro de outra biblioteca com `%w` só se quiser prometê-lo.
- Veja a documentação do Go, "Working with Errors in Go 1.13".
```

```notes
3 = "A coisa mais barata de oferecer."
5 = "Quem chama depende de um método, não de um tipo."
8 = "Exportar é prometer."
```

## comportamento.go

```go
package main

import (
	"errors"
	"fmt"
)

type ocupado struct{}

func (ocupado) Error() string   { return "servidor ocupado" }
func (ocupado) Temporary() bool { return true }

type temporario interface {
	error
	Temporary() bool
}

func valeRepetir(err error) bool {
	t, ok := errors.AsType[temporario](err)
	return ok && t.Temporary()
}

func main() {
	fmt.Println(valeRepetir(fmt.Errorf("enviar: %w", ocupado{})))
	fmt.Println(valeRepetir(errors.New("senha errada")))
}
```

```output
true
false
```

```notes
13 = "O comportamento que interessa a quem chama."
19 = "Uma interface serve de tipo alvo."
```

## face_publica.go

```go
package main

import (
	"errors"
	"fmt"
)

var ErrIndisponivel = errors.New("catalogo indisponivel")

func buscar() error {
	causa := errors.New("dial db.internal:5432: refused")
	fmt.Println("log:", causa)
	return ErrIndisponivel
}

func main() {
	err := buscar()
	fmt.Println("resposta:", err)
}
```

```output
log: dial db.internal:5432: refused
resposta: catalogo indisponivel
```

```notes
12 = "Os detalhes ficam do seu lado."
13 = "Quem chama recebe um valor estável e seguro."
```
