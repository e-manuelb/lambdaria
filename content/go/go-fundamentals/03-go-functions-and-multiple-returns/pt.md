+++
title = "Funções e resultados"
npc = "Mestre Nilo Retorno"
hello = [
  "Entre. Uma função é um guichê: você entrega uma ficha e recebe algo de volta.",
  "Em Go pode voltar mais de uma coisa, e os nomes que você escolhe decidem o que o próximo leitor entende.",
]
after = "Muito bem. Confira o ok de uma busca, devolva valores que dê para ver e use = quando quiser mexer no nome de fora."

[techniques.check-ok-on-lookup]
name = "Conferir o ok na busca"
desc = "Uma chave ausente no mapa dá o valor zero, igual a um zero guardado. Use `valor, ok := m[chave]` e teste o `ok`, para nunca confundir ausência com valor."

[techniques.explicit-return-over-naked]
name = "Return explícito, não nu"
desc = "Dê nome aos resultados para documentá-los, mas em funções com mais de poucas linhas escreva `return a, b` com os valores à vista, e ninguém precisa rolar a tela para saber o que volta."

[techniques.assign-not-redeclare-in-inner-block]
name = "Atribuir, não redeclarar, no bloco interno"
desc = "Dentro de um `if` ou de um laço, `:=` cria uma variável nova que esconde a de fora. Declare o nome de fora antes com `var` e atualize-o com `=`."
+++

# Funções e vários resultados

- `func` declara uma função, com parâmetros tipados e um tipo de resultado.
- Uma função pode devolver vários valores, e quem chama recebe todos.
- `_` descarta um deles de propósito.

## ideia.md

```md
# Funções e vários resultados
- `func nome(params) resultado` declara uma função: `func area(largura, altura int) int`. Parâmetros seguidos do mesmo tipo dividem o tipo.
- Uma função pode devolver vários valores: escreva os tipos entre parênteses, `(int, int)`, e envie-os com `return a, b`.
- Quem chama recebe todos: `q, r := divresto(17, 5)`.
- O identificador em branco `_` recebe um valor que você não precisa: `_, sobra := divresto(40, 7)`.
- Uma variável declarada e nunca usada não compila, então `_` diz "ignorado de propósito".
- Os argumentos casam com os parâmetros pela posição, nunca pelo nome: dois parâmetros `string` trocados numa chamada compilam do mesmo jeito.
- Veja a especificação do Go, "Function declarations", e a documentação do Go, "Effective Go", sobre múltiplos valores de retorno.
```

```notes
3 = "Dois resultados vão entre parênteses."
5 = "`_` não é uma variável: nada é guardado."
7 = "O compilador confere os tipos e a quantidade, mais nada."
```

## dividir.go

```go
package main

import "fmt"

func divresto(a, b int) (int, int) {
	return a / b, a % b
}

func area(largura, altura int) int {
	return largura * altura
}

func main() {
	q, r := divresto(17, 5)
	fmt.Println(q, r)
	_, sobra := divresto(40, 7)
	fmt.Println(sobra)
	fmt.Println(area(3, 4))
}
```

```output
3 2
5
12
```

```notes
5 = "Uma função que devolve dois valores `int`."
14 = "Os dois resultados são recebidos de uma vez."
16 = "Só o resto é guardado."
```

## parte_solta.go

```go
package main

import "fmt"

func divresto(a, b int) (int, int) {
	return a / b, a % b
}

func main() {
	q, r := divresto(17, 5)
	fmt.Println(q)
}
```

```output
# command-line-arguments
./parte_solta.go:10:5: declared and not used: r
```

```notes
10 = "`r` é recebido aqui e nunca lido: o compilador recusa o programa."
```

## incidente_troca.log

{{quiz:c1-incident-1}}

# value, ok e (T, error)

- `valor, ok := m[chave]` separa chave ausente de zero guardado.
- Uma função que pode falhar devolve `(T, error)`.
- `nil` no lugar do erro quer dizer sucesso.

## ideia.md

```md
# value, ok e (T, error)
- Um mapa como `map[string]int` é uma tabela de busca (ilha 3). `m[chave]` lê o valor guardado sob `chave`.
- Uma chave ausente dá o valor zero do tipo, então `0` pode querer dizer "zero guardado" ou "não está lá".
- `valor, ok := m[chave]` traz um segundo resultado: `ok` é `true` quando a chave existe. Teste o `ok`, não o valor.
- Uma função que pode falhar devolve `(T, error)`. `error` é um tipo embutido, e `nil` quer dizer sem erro.
- Na falha, devolva o valor zero de `T` e um erro de verdade: `return 0, errors.New("numero impar")`.
- Quem chama testa `err != nil` antes de usar o valor. 
- Veja a especificação do Go, "Index expressions", e a documentação do Go, "Effective Go", sobre erros.
```

```notes
3 = "Um zero guardado e uma chave ausente dão o mesmo valor: só o `ok` separa os dois."
4 = "`ok` é o nome por hábito, e o segundo resultado é um `bool`."
7 = "Não use o primeiro resultado antes de conferir o erro."
```

## busca.go

```go
package main

import "fmt"

func main() {
	precos := map[string]int{"espada": 120, "escudo": 80}
	preco, ok := precos["espada"]
	fmt.Println(preco, ok)
	preco, ok = precos["arco"]
	fmt.Println(preco, ok)
	fmt.Println(precos["machado"])
}
```

```output
120 true
0 false
0
```

```notes
7 = "`ok` é `true`: a chave está no mapa."
10 = "Chave ausente: o valor zero e `false`."
11 = "Sem `ok`, uma chave ausente parece um `0` guardado."
```

## metade.go

```go
package main

import (
	"errors"
	"fmt"
)

func metade(n int) (int, error) {
	if n%2 != 0 {
		return 0, errors.New("numero impar")
	}
	return n / 2, nil
}

func main() {
	m, err := metade(8)
	fmt.Println(m, err)
	m, err = metade(7)
	fmt.Println(m, err)
}
```

```output
4 <nil>
0 numero impar
```

```notes
8 = "Dois resultados: o valor e um `error`."
10 = "Falha: um valor zero e um erro novo."
12 = "Sucesso: o valor e `nil`."
17 = "Um erro `nil` aparece como `<nil>`."
```

## incidente_desconto_zero.log

{{quiz:c2-incident-1}}

# Resultados nomeados e variádicas

- Resultados podem ter nome, e um `return` sozinho os devolve.
- Prefira o `return` explícito, a não ser que a função seja minúscula.
- `nums ...int` aceita qualquer quantidade de valores, e `lista...` espalha um slice.

## ideia.md

```md
# Resultados nomeados e variádicas
- Resultados podem ter nome, como em `(soma, dif int)`. Eles começam com o valor zero e funcionam como variáveis locais.
- Um `return` sozinho devolve os valores atuais deles. É o return nu.
- Os nomes documentam os resultados, como em `(q int, ok bool)`. Um return nu sem nada atribuído devolve valores zero.
- Numa função com mais de poucas linhas, escreva `return a, b`: o leitor vê o que volta sem rolar a tela.
- Um resultado nomeado escondido por `:=` num bloco interno faz o `return` sozinho não compilar.
- O último parâmetro pode ser variádico: `nums ...int`. Lá dentro, `nums` é um slice, e `range` o percorre.
- Uma chamada pode passar nenhum ou vários valores, como em `soma()` e `soma(1, 2, 3)`.
- Para passar um slice que você já tem, ponha três pontos: `soma(lista...)`. Sem eles o slice não é um `int` e a chamada não compila.
- Veja a especificação do Go, "Return statements" e "Passing arguments to ... parameters".
```

```notes
2 = "Resultados nomeados são declarados pela assinatura, já com valor zero."
3 = "O return nu serve quando a função cabe numa tela."
7 = "Um slice é uma lista que cresce, de um só tipo, vista na ilha 3."
9 = "Os pontos vão depois do nome na chamada e antes do tipo na assinatura."
```

## nomeados.go

```go
package main

import "fmt"

func estatisticas(a, b int) (soma, dif int) {
	soma = a + b
	dif = a - b
	return
}

func razao(a, b int) (q int, ok bool) {
	if b == 0 {
		return
	}
	return a / b, true
}

func main() {
	s, d := estatisticas(9, 4)
	fmt.Println(s, d)
	fmt.Println(razao(20, 4))
	fmt.Println(razao(20, 0))
}
```

```output
13 5
5 true
0 false
```

```notes
5 = "`soma` e `dif` existem desde a primeira linha, ambos `0`."
8 = "Um return nu devolve `soma` e `dif`."
13 = "Nada foi atribuído: voltam os valores zero."
15 = "Um return explícito põe os valores à vista."
21 = "Uma chamada com vários resultados pode alimentar outra chamada."
```

## variadica.go

```go
package main

import "fmt"

func soma(nums ...int) int {
	total := 0
	for _, n := range nums {
		total += n
	}
	return total
}

func main() {
	fmt.Println(soma())
	fmt.Println(soma(1, 2, 3))
	lista := []int{4, 5, 6}
	fmt.Println(soma(lista...))
}
```

```output
0
6
15
```

```notes
5 = "Lá dentro, `nums` é um slice de `int`."
14 = "Sem nenhum argumento: `nums` está vazio."
17 = "Os três pontos espalham o slice em argumentos separados."
```

# Escopo e sombreamento

- Um nome vive da sua declaração até o fim do bloco.
- `:=` num bloco interno cria uma variável nova, mesmo com nome antigo.
- Para atualizar a de fora, use `=`.

## ideia.md

```md
# Escopo e sombreamento
- Cada par de chaves é um bloco, e um nome vive da sua declaração até o fim do bloco.
- `:=` sempre declara. Num bloco interno cria uma variável nova, mesmo que uma de fora tenha esse nome: a nova a sombreia.
- Dentro do bloco vale o nome interno. Depois do bloco a de fora volta, intacta.
- `=` atribui a uma variável que já existe. Para atualizar a de fora, use `=`.
- O bug clássico: `var err error` fora, depois `_, err := carregar()` dentro de um `if`. O `err` interno é testado, e o de fora continua `nil`.
- O compilador aceita quando todos os nomes são usados, então o programa roda e dá errado sem aviso.
- A correção: declare o nome antes com `var` e atribua com `=` dentro do bloco.
- Veja a especificação do Go, "Declarations and scope" e "Short variable declarations".
```

```notes
3 = "Mesmo nome, variável nova: a de fora fica escondida, não muda."
5 = "Regra prática: `:=` quer dizer novo, `=` quer dizer existente."
6 = "Um erro perdido é a vítima mais comum."
7 = "Go válido, então o compilador não diz nada."
```

## sombra.go

```go
package main

import "fmt"

func main() {
	nivel := 1
	if nivel > 0 {
		nivel := 5
		fmt.Println("dentro:", nivel)
	}
	fmt.Println("fora:", nivel)
}
```

```output
dentro: 5
fora: 1
```

```notes
6 = "O `nivel` de fora."
8 = "Um segundo `nivel`, só dentro deste `if`."
11 = "O `nivel` de fora nunca foi tocado."
```

## sombra_erro.go

```go
package main

import (
	"errors"
	"fmt"
)

func carregar(falha bool) (string, error) {
	if falha {
		return "", errors.New("disco fora do ar")
	}
	return "ok", nil
}

func conferir(falha bool) error {
	var err error
	if falha {
		_, err := carregar(falha)
		if err != nil {
			fmt.Println("registrando:", err)
		}
	}
	return err
}

func main() {
	fmt.Println(conferir(true))
}
```

```output
registrando: disco fora do ar
<nil>
```

```notes
16 = "O `err` de fora: é ele que `conferir` devolve."
18 = "Aqui o `:=` cria um `err` novo, porque o bloco é novo."
19 = "Este teste lê o `err` interno."
23 = "O `err` de fora continua `nil`: a falha se perdeu."
```

## armadilha_sombra.go

{{quiz:c4-trap-1}}

## incidente_sombra.log

{{quiz:c4-incident-1}}

# Extra: funções são valores

- Uma função tem tipo, e um nome sem parênteses é um valor desse tipo.
- Funções podem ser passadas, devolvidas e guardadas num mapa.
- O `go vet` não aponta sombreamento por padrão.

## ideia.md

```md
# Funções são valores
- Uma função tem tipo, como `func(int) int`: entra um `int`, sai um `int`.
- O nome de uma função sem parênteses é um valor: `f := dobro`, e então `f(4)` a chama.
- Uma função pode ser parâmetro, como em `aplicar(quadrado, 5)`, e resultado, como em `somador(3)`.
- Uma função escrita no próprio lugar, sem nome, é um literal de função. Ela guarda as variáveis ao redor, como `passo`: isso é um closure.
- Funções podem ser valores de um mapa, e a busca usa `valor, ok` como antes. Chamar uma função `nil` causa panic.
- Sombreamento é Go válido, então o `go vet` padrão fica quieto. Existe um analisador `shadow` separado para quem quiser, e ler com cuidado cada `:=` interno não custa nada.
- Veja a especificação do Go, "Function types" e "Function literals".
```

```notes
2 = "O tipo lista os tipos dos parâmetros e depois o do resultado."
3 = "Sem parênteses não há chamada: é o próprio valor."
5 = "Closures terão a lição completa mais adiante."
6 = "Uma função `nil` não tem nada para executar."
```

## funcao_valor.go

```go
package main

import "fmt"

func dobro(n int) int {
	return n * 2
}

func quadrado(n int) int {
	return n * n
}

func aplicar(f func(int) int, n int) int {
	return f(n)
}

func somador(passo int) func(int) int {
	return func(n int) int {
		return n + passo
	}
}

func main() {
	f := dobro
	fmt.Println(f(4))
	fmt.Println(aplicar(quadrado, 5))
	soma3 := somador(3)
	fmt.Println(soma3(10))
}
```

```output
8
25
13
```

```notes
13 = "Um parâmetro cujo tipo é uma função."
17 = "O resultado também é uma função."
18 = "Um literal de função, que guarda o `passo` da chamada de `somador`."
24 = "Sem parênteses: `f` guarda a função."
```

## tabela_ops.go

```go
package main

import "fmt"

func main() {
	ops := map[string]func(int, int) int{
		"soma": func(a, b int) int { return a + b },
		"mult": func(a, b int) int { return a * b },
	}
	op, ok := ops["mult"]
	fmt.Println(ok, op(3, 4))
	_, ok = ops["pot"]
	fmt.Println(ok)
}
```

```output
true 12
false
```

```notes
6 = "Um mapa de nome para uma função de dois valores `int`."
10 = "`ok` diz se o nome está na tabela."
12 = "Um nome ausente dá `false`, e a função é `nil`."
```
