+++
title = "Erros como valores"
npc = "Mestre Tobias Retorno"
hello = [
  "Sente. Aqui uma falha não pula por cima da sua cabeça: ela volta na sua mão, ao lado do resultado.",
  "Olhe para ela antes de olhar o resto, diga onde aconteceu e conte uma vez só.",
]
after = "Muito bem. Confira primeiro, acrescente contexto e deixe um só lugar escrever o log."

[techniques.never-discard-an-error]
name = "Nunca jogue um erro fora"
desc = "Todo erro devolvido é conferido, inclusive o de uma escrita ou conversão. Não o jogue fora com `_` nem o deixe atribuído sem ser lido."

[techniques.add-context-to-a-returned-error]
name = "Acrescente contexto ao erro devolvido"
desc = "Ao passar um erro para cima, diga o que você estava fazendo e com qual valor, como em `ler config app.toml: ...`."

[techniques.log-or-return-never-both]
name = "Registre ou devolva, nunca os dois"
desc = "Um erro é tratado uma vez. As camadas do meio o devolvem, e a que decide o que fazer escreve o log."
+++

# A interface error

- `error` é uma interface de um método só.
- A função devolve o resultado e o erro.
- Confira `err != nil` logo após a chamada.

## ideia.md

```md
# A interface error
- `error` é uma interface embutida com um único método, `Error() string`.
- `errors.New("...")` cria um valor de erro simples a partir de uma mensagem.
- Uma função que pode falhar devolve `(T, error)`: o resultado antes, o erro por último.
- Na falha ela costuma devolver o valor zero de `T`. No sucesso o erro é `nil`.
- Escreva `if err != nil` logo após a chamada e use o resultado só depois desse ponto.
- Não há exceções para capturar: uma falha é um valor comum.
- Veja a documentação do Go, "Error handling and Go".
```

```notes
3 = "Um método: qualquer tipo que o tenha é um erro."
5 = "O valor zero é convenção, não um convite a usá-lo."
6 = "Primeiro o caminho do erro, depois o normal."
```

## dividir_conta.go

```go
package main

import (
	"errors"
	"fmt"
)

func dividir(total, pessoas int) (int, error) {
	if pessoas == 0 {
		return 0, errors.New("mesa sem ninguem")
	}
	return total / pessoas, nil
}

func main() {
	for _, pessoas := range []int{4, 0} {
		parte, err := dividir(120, pessoas)
		if err != nil {
			fmt.Println("erro:", err)
			continue
		}
		fmt.Println("parte:", parte)
	}
}
```

```output
parte: 30
erro: mesa sem ninguem
```

```notes
10 = "Valor zero mais o erro."
18 = "Conferido antes de usar `parte`."
```

## erro_proprio.go

```go
package main

import "fmt"

type Fechada struct{ Loja string }

func (f Fechada) Error() string {
	return f.Loja + " esta fechada"
}

func comprar(loja string) error {
	return Fechada{Loja: loja}
}

func main() {
	err := comprar("padaria")
	fmt.Println(err)
	fmt.Println(err.Error())
}
```

```output
padaria esta fechada
padaria esta fechada
```

```notes
7 = "Este método faz do tipo um `error`."
18 = "Imprimir chama o mesmo método."
```

# Contexto na mensagem

- `fmt.Errorf` cria um erro com detalhes.
- Minúscula, sem pontuação no fim.
- Diga o que você estava fazendo.

## ideia.md

```md
# Contexto na mensagem
- `fmt.Errorf` funciona como `Sprintf` e devolve um `error`.
- Um `invalid syntax` sozinho não diz qual arquivo, campo ou valor falhou.
- Acrescente a operação e o valor: `ler porta "80a": ...`. Ponha a causa no fim, com `%v`.
- As mensagens são unidas com `: `, então comece em minúscula e termine sem ponto.
- Não escreva "falha ao" em toda camada: a cadeia já se lê como falha.
- Nunca ponha senha ou token na mensagem: erros acabam nos logs.
- O próximo mestre mostra `%w`, que também guarda a própria causa.
```

```notes
4 = "`%v` copia o texto da causa."
5 = "A mensagem costuma ser um pedaço de outra maior."
7 = "Trate toda mensagem como visível para quem opera."
```

## ler_porta.go

```go
package main

import (
	"fmt"
	"strconv"
)

func lerPorta(texto string) (int, error) {
	porta, err := strconv.Atoi(texto)
	if err != nil {
		return 0, fmt.Errorf("ler porta %q: %v", texto, err)
	}
	return porta, nil
}

func iniciar(texto string) error {
	if _, err := lerPorta(texto); err != nil {
		return fmt.Errorf("iniciar servidor: %v", err)
	}
	return nil
}

func main() {
	fmt.Println(iniciar("80a"))
}
```

```output
iniciar servidor: ler porta "80a": strconv.Atoi: parsing "80a": invalid syntax
```

```notes
11 = "A operação, o valor e depois a causa."
18 = "Cada camada acrescenta só o que sabe."
```

## estilo_de_mensagem.go

```go
package main

import (
	"errors"
	"fmt"
)

func main() {
	gritado := errors.New("Disco cheio.")
	discreto := errors.New("disco cheio")
	fmt.Println(fmt.Errorf("salvar foto: %v", gritado))
	fmt.Println(fmt.Errorf("salvar foto: %v", discreto))
}
```

```output
salvar foto: Disco cheio.
salvar foto: disco cheio
```

```notes
9 = "Fica estranho no meio de uma frase."
```

## incidente_noturno.log

{{quiz:c2-incident-1}}

# Erros sentinela

- Um sentinela é um valor de erro com nome.
- `io.EOF` marca o fim da entrada.
- Quem chama compara com o nome.

## ideia.md

```md
# Erros sentinela
- Um sentinela é um erro guardado numa variável de pacote, como `var ErrNotFound = errors.New("not found")`.
- Por hábito o nome começa com `Err`. O `E` maiúsculo deixa outros pacotes usarem.
- Cada chamada de `errors.New` cria um valor distinto, mesmo com o mesmo texto.
- `io.EOF` é o sentinela que um leitor devolve quando não há mais nada: um fim esperado, não um defeito.
- Nunca compare o texto da mensagem: ele pode mudar sem aviso.
- `==` funciona enquanto o valor chega intacto. `errors.Is`, no próximo mestre, também funciona depois de embrulhado.
- Veja a documentação dos pacotes `io` e `errors`.
```

```notes
4 = "Declare o sentinela uma vez e reutilize."
6 = "Pergunte pelo fim pelo nome."
7 = "Texto é para pessoas, valores são para código."
```

## achar_item.go

```go
package main

import (
	"errors"
	"fmt"
)

var ErrNaoAchado = errors.New("item nao achado")

func preco(nome string) (int, error) {
	precos := map[string]int{"corda": 7}
	p, ok := precos[nome]
	if !ok {
		return 0, ErrNaoAchado
	}
	return p, nil
}

func main() {
	_, err := preco("lampiao")
	fmt.Println(err == ErrNaoAchado)
	fmt.Println(err == errors.New("item nao achado"))
}
```

```output
true
false
```

```notes
8 = "Um valor, dividido por todos."
22 = "Mesmo texto, outro valor."
```

## ler_ate_o_fim.go

```go
package main

import (
	"fmt"
	"io"
	"strings"
)

func main() {
	r := strings.NewReader("lampiao")
	buf := make([]byte, 3)
	for {
		n, err := r.Read(buf)
		if err == io.EOF {
			break
		}
		if err != nil {
			fmt.Println("ler:", err)
			return
		}
		fmt.Printf("%q\n", buf[:n])
	}
}
```

```output
"lam"
"pia"
"o"
```

```notes
14 = "O fim é esperado: saia do laço."
17 = "Qualquer outra coisa é falha de verdade."
```

# Trate uma vez

- Registre ou devolva, não os dois.
- `_` esconde uma falha.
- O compilador não vai impedir você.

## ideia.md

```md
# Trate uma vez
- Tratar um erro é decidir: tentar de novo, usar um padrão, desistir ou passar para cima.
- A camada que passa para cima acrescenta contexto e devolve. Ela não registra também.
- A camada de cima registra uma vez, com a história toda numa linha.
- `v, _ := f()` joga o erro fora, e `v` é usado como se tudo tivesse dado certo.
- Uma chamada cujo resultado você ignora por inteiro, como `file.Close()`, também descarta o erro.
- Uma variável sem uso não compila, mas um segundo `err` que ninguém lê pode passar.
- O `go vet` não caça erros ignorados. Linters como o `errcheck` fazem isso.
```

```notes
3 = "Devolva com contexto ou registre: escolha um."
5 = "O identificador em branco é uma decisão calada."
8 = "Não conte com o `vet` para isso."
```

## tratar_uma_vez.go

```go
package main

import (
	"errors"
	"fmt"
)

func discar() error {
	return errors.New("conexao recusada")
}

func carregarUsuarios() error {
	if err := discar(); err != nil {
		return fmt.Errorf("carregar usuarios: %v", err)
	}
	return nil
}

func main() {
	if err := carregarUsuarios(); err != nil {
		fmt.Println("ERROR", err)
	}
}
```

```output
ERROR carregar usuarios: conexao recusada
```

```notes
14 = "A camada do meio só devolve."
21 = "Uma linha no log, no topo."
```

## erro_descartado.go

```go
package main

import (
	"fmt"
	"strconv"
)

func main() {
	limite, _ := strconv.Atoi("5O")
	fmt.Println("limite:", limite)
	conferido, err := strconv.Atoi("5O")
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println("limite:", conferido)
}
```

```output
limite: 0
strconv.Atoi: parsing "5O": invalid syntax
```

```notes
9 = "Uma letra O, e a falha é jogada fora."
12 = "Aqui o problema aparece."
```

## armadilha_soma.go

{{quiz:c4-trap-1}}

## incidente_repetido.log

{{quiz:c4-incident-1}}

## incidente_exportacao.log

{{quiz:c4-incident-2}}

# Extra: erros são valores

- Como erros são valores, o código pode guardá-los.
- Confira uma vez depois de várias escritas.
- O `bufio.Scanner` funciona assim.

## ideia.md

```md
# Extra: erros são valores
- Dez escritas seguidas pediriam dez blocos `if err != nil` iguais.
- Um tipo pequeno pode guardar o primeiro erro e pular o trabalho restante.
- Quem chama confere esse campo uma vez, no fim.
- O `bufio.Scanner` faz isso: `Scan` devolve `false` no fim ou na falha, e `Err` diz qual foi.
- O `bufio.Writer` também lembra o primeiro erro de escrita e o relata no `Flush`.
- Use quando os passos são parecidos. A conferência ainda precisa acontecer.
- Veja a documentação do Go, "Errors are values".
```

```notes
3 = "A primeira falha vence."
5 = "Um `false` sozinho não diz o motivo."
7 = "Menos conferências, não zero."
```

## escritor_teimoso.go

```go
package main

import (
	"errors"
	"fmt"
)

type relatorio struct {
	espaco int
	err    error
}

func (r *relatorio) linha(texto string) {
	if r.err != nil {
		return
	}
	if r.espaco == 0 {
		r.err = errors.New("pagina cheia em " + texto)
		return
	}
	r.espaco--
	fmt.Println(texto)
}

func main() {
	r := &relatorio{espaco: 2}
	r.linha("titulo")
	r.linha("corpo")
	r.linha("total")
	r.linha("assinatura")
	fmt.Println(r.err)
}
```

```output
titulo
corpo
pagina cheia em total
```

```notes
14 = "Depois de uma falha, não faça nada."
31 = "Uma conferência cobre todas as linhas."
```

## erro_do_scanner.go

```go
package main

import (
	"bufio"
	"fmt"
	"strings"
)

func main() {
	entrada := "ok\n" + strings.Repeat("x", 70000) + "\nfim"
	sc := bufio.NewScanner(strings.NewReader(entrada))
	for sc.Scan() {
		fmt.Println(sc.Text())
	}
	if err := sc.Err(); err != nil {
		fmt.Println("ler:", err)
	}
}
```

```output
ok
ler: bufio.Scanner: token too long
```

```notes
12 = "O laço termina calado também na falha."
15 = "Sem isto, as linhas perdidas passam sem aviso."
```
