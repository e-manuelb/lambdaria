+++
title = "Tipos e controle de fluxo"
npc = "Mestre Tavares Lindoso"
hello = [
  "Sente-se. O Go deixa um número dar a volta no limite do seu tipo sem dizer nada, e conta um laço a partir do zero.",
  "Vamos ver os tipos básicos, as constantes, os inteiros que dão a volta e as poucas curvas que um programa Go pode fazer.",
]
after = "Bom. Em Go, escolha o tipo que cabe o maior valor e diga com uma conversão o que você quer."

[techniques.int-wide-enough-or-big]
name = "Largo o bastante, ou `math/big`"
desc = "Um inteiro além do seu intervalo dá a volta sem erro, e um `a - b` sem sinal dá a volta no 0. Escolha um tipo que caiba o maior valor, confira antes de somar, ou use `math/big`."

[techniques.multiply-before-integer-division]
name = "Multiplique antes, ou converta, antes de dividir"
desc = "`/` entre dois inteiros descarta a fração, então `3 / 8` é 0. Multiplique antes de dividir, ou converta para `float64` primeiro."

[techniques.append-only-iota-enums]
name = "Enums com `iota`: desconhecido no 0, nomes novos no fim"
desc = "`iota` numera os nomes em ordem. Guarde o 0 para \"desconhecido\" e acrescente um nome novo só no fim, para que um número guardado mantenha o significado."
+++

# Tipos básicos e valores zero

- O Go tem `int`, `float64`, `string` e `bool`, e uma variável nunca começa vazia.
- `/` entre dois inteiros descarta a fração.

## ideia.md

```md
# Tipos básicos e valores zero
- Os tipos básicos do dia a dia são `int`, `float64`, `string` e `bool`. `int` é o padrão para inteiros e `float64` para frações.
- Uma variável declarada nunca fica sem valor. Ela começa no seu valor zero: `0`, `0.0`, `""` ou `false`.
- `var contagem int` declara com um tipo. `var contagem = 3` pega o tipo do valor. `contagem := 3` faz o mesmo, e só vale dentro de uma função.
- `:=` precisa de pelo menos um nome novo à esquerda. `a, b := 7, 2` declara dois.
- `/` entre dois inteiros é uma divisão inteira: descarta a fração em direção ao zero, então `-7 / 2` é `-3`. `%` dá o resto.
- O Go nunca converte entre tipos numéricos por você. Escreva `float64(feitos)` para dividir com fração.
- Veja a especificação do Go, "Variables" e "Arithmetic operators".
```

```notes
3 = "Sem valor aleatório: uma variável não atribuída tem valor conhecido."
6 = "Dois inteiros dão um inteiro, sempre."
7 = "A conversão é escrita às claras."
```

## valores_zero.go

```go
package main

import "fmt"

func main() {
	var contagem int
	var preco float64
	var nome string
	var pronto bool
	fmt.Println(contagem, preco, pronto)
	fmt.Printf("%q %T\n", nome, nome)
}
```

```output
0 0 false
"" string
```

```notes
6 = "`contagem` nunca é atribuída, então vale 0."
10 = "Os valores zero de um número e de um bool."
11 = "`%q` mostra a string vazia entre aspas. `%T` mostra o tipo."
```

## declarar.go

```go
package main

import "fmt"

func main() {
	var feitos int = 3
	total := 8
	percentual := feitos * 100 / total
	errado := feitos / total * 100
	razao := float64(feitos) / float64(total)
	fmt.Println(percentual, errado)
	fmt.Printf("%.3f %T\n", razao, razao)
	a, b := 7, 2
	fmt.Println(a/b, a%b, -a/b)
}
```

```output
37 0
0.375 float64
3 1 -3
```

```notes
6 = "`var` com o tipo escrito."
8 = "Multiplique antes: 300 / 8 dá 37."
9 = "Divida antes: 3 / 8 dá 0, e 0 vezes 100 dá 0."
10 = "Converta antes de dividir para manter a fração."
14 = "`7 / 2` dá 3 e resto 1. `-7 / 2` dá -3."
```

## incidente-percentual.log

{{quiz:c1-incident-1}}

# Constantes e iota

- Uma constante é fixada na compilação, e o compilador confere o tamanho.
- `iota` numera os nomes de uma enumeração.

## ideia.md

```md
# Constantes e `iota`
- `const` dá nome a um valor fixado na compilação. Uma constante nunca muda, e não pode guardar um valor que só se conhece na execução.
- Uma constante sem tipo, como `const Limite = 1 << 40`, ainda não tem tipo. Ela assume o tipo do lugar que a usa, desde que o valor caiba.
- Uma constante com tipo, como `const Passo int32 = 7`, guarda o tipo, então não se mistura com um `int64`.
- A aritmética de constantes é exata e conferida pelo compilador. Uma constante que não cabe no tipo de destino não compila.
- `iota` conta as linhas de um bloco `const ( ... )` a partir de 0. Uma linha sem expressão repete a de cima.
- `_ = iota` descarta um valor. `1 << (10 * iota)` monta potências de 1024.
- Ponha um nome "desconhecido" no 0, para que um valor não atribuído signifique "nada escolhido". Acrescente nomes novos no fim: um nome inserido no meio desloca todos os valores seguintes.
- Veja o blog do Go, "Constants".
```

```notes
3 = "Ainda sem tipo: pode virar um `int64` ou um `float64`."
4 = "O tipo faz parte da constante com tipo."
6 = "Um nome sozinho repete `iota` com a nova contagem."
8 = "Um 2 guardado precisa continuar significando a mesma coisa."
```

## constantes.go

```go
package main

import "fmt"

type Nivel int

const (
	NivelDesconhecido Nivel = iota
	NivelInfo
	NivelAviso
	NivelErro
)

const (
	_  = iota
	KB = 1 << (10 * iota)
	MB
)

const Limite = 1 << 40

func main() {
	var razao float64 = Limite
	var tamanho int64 = Limite
	fmt.Println(NivelDesconhecido, NivelAviso, NivelErro)
	fmt.Println(KB, MB)
	fmt.Println(razao, tamanho)
	const tipada int32 = 7
	fmt.Printf("%T %T\n", tipada, Limite)
}
```

```output
0 2 3
1024 1048576
1.099511627776e+12 1099511627776
int32 int
```

```notes
8 = "`iota` vale 0 na primeira linha: o desconhecido vem primeiro."
15 = "`_` descarta o 0."
16 = "`1 << 10` é 1024."
20 = "Sem tipo: cabe num `int`, num `int64` ou num `float64`."
23 = "Usada como `float64`."
24 = "Usada como `int64`. A mesma constante, dois tipos."
29 = "A constante com tipo guarda `int32`. A sem tipo vira `int`."
```

## estouro.go

```go
package main

import "fmt"

const Limite = 1 << 40

func main() {
	var pequeno int32 = Limite
	fmt.Println(pequeno)
}
```

```output
# command-line-arguments
./estouro.go:8:22: cannot use Limite (untyped int constant 1099511627776) as int32 value in variable declaration (overflows)
```

```notes
5 = "Uma constante sem tipo, grande demais para 32 bits."
8 = "O compilador recusa esta linha: o valor estoura."
```

## incidente-status.log

{{quiz:c2-incident-1}}

# Inteiros de tamanho fixo e conversões

- Os inteiros dão a volta no limite do tipo, sem erro.
- Tipos numéricos nunca se convertem sozinhos.

## ideia.md

```md
# Inteiros de tamanho fixo e conversões
- O Go tem `int8` a `int64`, os sem sinal `uint8` a `uint64`, e `int` e `uint`, tão largos quanto a palavra da máquina (64 bits numa máquina de 64 bits).
- Um inteiro que passa do seu intervalo dá a volta, em silêncio: `int8` 127 mais 1 é -128. Sem pânico nem aviso. Só uma constante é conferida, na compilação.
- Um valor sem sinal dá a volta no 0: `uint8` 0 menos 1 é 255. Então `a - b` sem sinal é perigoso quando `b` pode ser maior.
- Não há ampliação implícita. `int32 + int64` não compila: escreva `int64(itens) + extra`.
- Converter para um inteiro menor guarda os bits baixos. De float para inteiro, descarta a fração em direção ao zero: `int(f)` é -3 para `f = -3.9`.
- `math.MaxInt64` e `math.MinInt64` nomeiam os limites. Dividir uma variável inteira por zero causa pânico; um float dá `+Inf`.
- Um `float64` é um float binário: `0.1 + 0.2` é `0.30000000000000004`. A constante `0.1 + 0.2` é exata, então é `0.3`. Guarde dinheiro em centavos inteiros.
- Veja a especificação do Go, "Numeric types" e "Conversions".
```

```notes
3 = "O tamanho do tipo é a única proteção."
5 = "Converta de propósito, no lugar que precisa."
8 = "Duas variáveis escorregam. Duas constantes não."
```

## volta.go

```go
package main

import (
	"fmt"
	"math"
)

func main() {
	var pequeno int8 = 127
	pequeno++
	var estoque uint8 = 0
	estoque--
	grande := int64(math.MaxInt64)
	grande++
	fmt.Println(pequeno, estoque, grande)
	a, b := 0.1, 0.2
	fmt.Println(a+b, 0.1+0.2)
	f := 3.9
	n := 300
	fmt.Println(int(f), int(-f), int8(n), uint8(n))
}
```

```output
-128 255 -9223372036854775808
0.30000000000000004 0.3
3 -3 44 44
```

```notes
10 = "127 mais 1 dá a volta até o menor valor."
12 = "0 menos 1 dá a volta até o maior valor."
14 = "O mesmo com 64 bits, sem pânico."
17 = "Variáveis escorregam. Constantes somam exato."
20 = "A fração cai em direção ao zero. 300 não cabe em 8 bits: ficam os bits baixos."
```

## tipos_mistos.go

```go
package main

import "fmt"

func main() {
	var itens int32 = 5
	var extra int64 = 2
	fmt.Println(itens + extra)
}
```

```output
# command-line-arguments
./tipos_mistos.go:8:14: invalid operation: itens + extra (mismatched types int32 and int64)
```

```notes
8 = "Dois tipos inteiros diferentes não somam."
```

## incidente-saldo.log

{{quiz:c3-incident-1}}

## armadilha-contador.go

{{quiz:c3-trap-1}}

# Controle de fluxo

- `for` é a única palavra de laço, e `switch` para no primeiro acerto.
- `break` sai do `switch` ou do laço mais próximo, ou de um com rótulo.

## ideia.md

```md
# Controle de fluxo
- `if` não leva parênteses, e as chaves são obrigatórias. Um comando curto pode vir antes: `if sobra := orcamento - gasto; sobra < 0 {`. Então `sobra` vive só no `if` e no seu `else`.
- `for` é a única palavra de laço. Tem três formas: `for i := 0; i < n; i++`, `for cond {` e `for {`, que roda até um `break` ou um `return`.
- Desde o Go 1.22, `for i := range n` conta de 0 a n-1. `for range n` só repete n vezes.
- `switch` roda o primeiro caso que casa e para. Não precisa de `break`, e nenhum caso cai no seguinte, a menos que termine com `fallthrough`. Um caso pode listar valores: `case 6, 7:`.
- `switch {` sem expressão é o mesmo que `switch true {`: cada caso é uma condição.
- `break` dentro de um `switch` sai só do switch. Para sair de um laço externo, ponha um rótulo antes dele e escreva `break externo`.
- Veja a especificação do Go, "For statements" e "Switch statements", e as notas de versão do Go 1.22.
```

```notes
2 = "O escopo de `sobra` é o `if` e o seu `else`."
4 = "A contagem para um antes de n."
5 = "O contrário do C: parar é o padrão."
7 = "O rótulo nomeia o laço a sair."
```

## lacos.go

```go
package main

import "fmt"

func main() {
	soma := 0
	for i := 0; i < 4; i++ {
		soma += i
	}
	n := 1
	for n < 50 {
		n *= 3
	}
	contagem := 0
	for range 5 {
		contagem++
	}
	for i := range 3 {
		soma += i * 10
	}
	for {
		n--
		if n%10 == 0 {
			break
		}
	}
	fmt.Println(soma, n, contagem)
	if restante := n - 5; restante > 0 {
		fmt.Println("restante", restante)
	} else {
		fmt.Println("nenhum", restante)
	}
}
```

```output
36 80 5
restante 75
```

```notes
7 = "A forma clássica: início, condição, passo."
11 = "Só uma condição: o `while` de outras linguagens."
15 = "Go 1.22: `range 5` repete cinco vezes."
18 = "`i` vale 0, 1 e 2."
21 = "Sem condição: roda até o `break`."
28 = "`restante` existe só no `if` e no seu `else`."
```

## escolhas.go

```go
package main

import "fmt"

func main() {
	for temp := 5; temp <= 35; temp += 15 {
		switch {
		case temp < 10:
			fmt.Println(temp, "frio")
		case temp < 30:
			fmt.Println(temp, "ameno")
		default:
			fmt.Println(temp, "quente")
		}
	}
	for passo := range 3 {
		switch passo {
		case 0:
			fmt.Println("passo 0")
		case 1:
			fmt.Println("passo 1")
			fallthrough
		case 2:
			fmt.Println("corpo do passo 2")
		}
	}
externo:
	for linha := 1; linha <= 3; linha++ {
		for coluna := 1; coluna <= 3; coluna++ {
			if linha*coluna == 4 {
				fmt.Println("achou", linha, coluna)
				break externo
			}
		}
	}
}
```

```output
5 frio
20 ameno
35 quente
passo 0
passo 1
corpo do passo 2
corpo do passo 2
achou 2 2
```

```notes
7 = "Sem expressão: cada caso é uma condição."
10 = "Só o primeiro caso verdadeiro roda."
22 = "`fallthrough` é escrito às claras. Sem ele, o caso 1 para aqui."
32 = "Sai do laço externo, não só do interno."
```

## armadilha-semana.go

{{quiz:c4-trap-1}}

# Extra: um laço só, e math/big

- O Go não tem `while`, só `for`.
- Quando um número não pode dar a volta, confira antes ou use `math/big`.

## ideia.md

```md
# Extra: um laço só, e `math/big`
- O Go não tem `while` nem `do...while`. O `for` faz todo o trabalho de laço, então há uma palavra para ler e uma forma de escrever cada laço.
- Quando um inteiro nunca pode dar a volta, há duas ferramentas: conferir antes da operação, ou usar `math/big`.
- A conferência: `saldo > math.MaxInt64-deposito` é verdadeira quando a soma não caberia. A subtração não dá a volta enquanto `deposito` não for negativo.
- `math/big` tem `big.Int`, um inteiro de qualquer tamanho. Não tem operadores: `total.Mul(total, x)` multiplica e guarda o produto em `total`. É mais lento que `int64`, então use onde a exatidão importa.
- `fmt.Println` imprime um `*big.Int` com os seus dígitos.
- Veja pkg.go.dev, `math/big`.
```

```notes
4 = "A subtração é o lado seguro do teste."
5 = "Métodos no lugar de operadores."
```

## conferido.go

```go
package main

import (
	"fmt"
	"math"
)

func main() {
	saldo := int64(math.MaxInt64 - 5)
	deposito := int64(10)
	if saldo > math.MaxInt64-deposito {
		fmt.Println("estouraria")
	} else {
		saldo += deposito
	}
	fmt.Println(saldo)
}
```

```output
estouraria
9223372036854775802
```

```notes
9 = "Cinco abaixo do maior `int64`."
11 = "Verdadeiro quando a soma não caberia."
12 = "O depósito é recusado e o saldo fica."
```

## numeros_grandes.go

```go
package main

import (
	"fmt"
	"math/big"
)

func main() {
	total := big.NewInt(1)
	var voltou int64 = 1
	for i := int64(1); i <= 25; i++ {
		total.Mul(total, big.NewInt(i))
		voltou *= i
	}
	fmt.Println(total)
	fmt.Println(voltou)
}
```

```output
15511210043330985984000000
7034535277573963776
```

```notes
9 = "Um `big.Int` que começa em 1."
12 = "`Mul` guarda o produto em `total`."
13 = "O mesmo produto num `int64` dá a volta."
16 = "Um número errado, e nenhum erro."
```
