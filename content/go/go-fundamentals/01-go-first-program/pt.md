+++
title = "De um arquivo a um programa rodando"
npc = "Mestre Ilari Voss"
hello = [
  "Bem-vindo. Em Go, um programa é um arquivo, um pacote e uma função chamada main.",
  "Vamos rodar, imprimir e deixar o compilador nos dar bronca. Ele é um bom professor.",
]
after = "Muito bem. Leia a primeira linha do compilador, mande os erros para o stderr e deixe o gofmt decidir o estilo."

[techniques.read-compiler-errors-top-down]
name = "Ler os erros do compilador de cima para baixo"
desc = "Uma mensagem tem a forma `arquivo:linha:coluna: texto`. Corrija a primeira, compile de novo e leia a nova lista: erros seguintes costumam vir do primeiro, e nenhuma linha de um programa que não compila chega a rodar."

[techniques.errors-on-stderr-exit-nonzero]
name = "Erros no stderr e um código de saída que avisa"
desc = "Escreva a falha com `fmt.Fprintln(os.Stderr, ...)` e termine com `os.Exit(1)`. Assim `>` e `|` levam só os dados, e quem roda o programa percebe que ele falhou. Lembre que `os.Exit` pula as chamadas adiadas."

[techniques.format-with-gofmt]
name = "Formatar sempre com o gofmt"
desc = "Rode `gofmt -l .` para listar os arquivos diferentes e `gofmt -w` para corrigir. Um só formato para todos faz o diff mostrar só mudanças de verdade, e ninguém discute tabulação."
+++

# Um primeiro programa

- Um programa é o pacote `main` com uma função `main`.
- `go run ola.go` compila o arquivo e o executa.
- Quando `main` retorna, o programa termina.

## ideia.md

```md
# Um primeiro programa
- Um arquivo Go começa com `package main`. Um programa é o pacote `main`, e precisa de uma função chamada `main`.
- `import "fmt"` traz o `fmt`, o pacote padrão que formata e imprime texto.
- `func main()` é por onde o programa começa. Quando `main` retorna, o programa termina.
- `go run ola.go` compila o arquivo e o executa.
- `fmt.Println` escreve seus argumentos separados por um espaço, depois uma quebra de linha.
- Uma função que ninguém chama não dá problema. Variáveis e imports sem uso, sim (capítulo 3).
- Veja a documentação do Go, "How to Write Go Code".
- Veja no Lambdaria: não há código Go. Compare o primeiro arquivo do servidor, `crates/server/src/main.rs`, onde o Rust também começa numa função chamada `main`.
```

```notes
2 = "A primeira linha de todo arquivo dá o nome do pacote."
4 = "A execução começa aqui e termina quando esta função retorna."
7 = "Uma função sem chamadas compila. Só variáveis e imports precisam ser usados."
```

## ola.go

```go
package main

import "fmt"

func main() {
	fmt.Println("lampiao aceso")
	fmt.Println("2 + 3 =", 2+3)
}
```

```output
lampiao aceso
2 + 3 = 5
```

```notes
1 = "Um programa é o pacote `main`."
3 = "Sem este import, `fmt` seria um nome desconhecido."
5 = "O programa começa aqui."
7 = "Dois argumentos, unidos por um espaço. `2+3` é calculado antes."
```

## ordem.go

```go
package main

import "fmt"

func anunciar(passo string) {
	fmt.Println("passo:", passo)
}

func nuncaChamada() {
	fmt.Println("ninguem me chama")
}

func main() {
	anunciar("abrir")
	anunciar("fechar")
	fmt.Println("main termina agora")
}
```

```output
passo: abrir
passo: fechar
main termina agora
```

```notes
9 = "Esta função existe, mas ninguém a chama, então nunca imprime."
14 = "Os comandos rodam em ordem, um depois do outro."
16 = "Depois desta linha `main` retorna e o programa acabou."
```

# Imprimindo com fmt

- `Println` põe uma quebra de linha. `Printf` usa verbos e não põe nada.
- `%v`, `%+v`, `%q`, `%T`, `%d` e `%.2f` mostram um valor de formas diferentes.
- `os.Stderr` é uma segunda saída, para erros.

## ideia.md

```md
# Imprimindo com fmt
- `Println` separa os argumentos com espaços e termina com uma quebra de linha. `Print` não põe quebra de linha.
- `Printf` recebe um texto de formato com verbos e não acrescenta nada sozinho: termine-o com `\n`.
- `%v` é o valor na forma padrão, `%+v` uma struct com os nomes dos campos, `%q` um texto entre aspas, `%T` o tipo e `%s` um texto simples.
- `%d` é um número inteiro, e `%.2f` um número decimal com dois dígitos depois da vírgula.
- Um verbo que não combina com o valor imprime uma marca, como `%!d(string=12)`. O `Println` nunca lê verbos: um `%d` ali sai como foi escrito.
- `fmt.Fprintln(os.Stderr, "...")` escreve no stderr, o canal de erros. O `>` o deixa de fora e o terminal ainda o mostra.
- Existe também o `%w`, só para embrulhar erros: a ilha 4 volta a ele.
- Veja pkg.go.dev, `fmt` e `os`.
```

```notes
2 = "O `Print` deixa a quebra de linha por sua conta."
6 = "Um verbo errado não para o programa. Deixa uma marca na saída."
7 = "`os.Stderr` é um nome do pacote `os`."
```

## verbos.go

```go
package main

import "fmt"

type Pedido struct {
	Nome       string
	Quantidade int
}

func main() {
	pedido := Pedido{"mapa", 2}
	preco := 9.5
	fmt.Printf("%v\n", pedido)
	fmt.Printf("%+v\n", pedido)
	fmt.Printf("%q\n", pedido.Nome)
	fmt.Printf("%T %T %T\n", pedido, pedido.Quantidade, preco)
	fmt.Printf("%d itens a %.2f\n", pedido.Quantidade, preco)
	fmt.Printf("%5d|%-5d|\n", pedido.Quantidade, pedido.Quantidade)
}
```

```output
{mapa 2}
{Nome:mapa Quantidade:2}
"mapa"
main.Pedido int float64
2 itens a 9.50
    2|2    |
```

```notes
13 = "`%v` mostra só os valores."
14 = "`%+v` acrescenta os nomes dos campos."
16 = "`%T` dá o tipo de cada valor."
17 = "`%.2f` arredonda para duas casas, até para 9.5."
18 = "Um número depois do `%` é a largura. O sinal de menos alinha à esquerda."
```

## imprimir.go

```go
package main

import (
	"fmt"
	"os"
)

func main() {
	fmt.Println("a", "b", 3)
	fmt.Print("a", "b", 3, "\n")
	fmt.Printf("%s-%s\n", "a", "b")
	fmt.Fprintln(os.Stderr, "aviso: pouca luz")
	fmt.Println("pronto")
}
```

```output
a b 3
ab3
a-b
pronto
```

```notes
9 = "Espaços entre os argumentos, depois uma quebra de linha."
10 = "O Print junta os textos sem espaço, e aqui pusemos a quebra de linha à mão."
12 = "Isto vai para o stderr, então não aparece na saída acima."
```

## incidente-verbo.log

{{quiz:c2-incident-1}}

# O compilador como professor

- Go compila tudo antes de rodar qualquer coisa.
- Uma variável ou um import sem uso não compila.
- Um tipo trocado por outro também não compila.

## ideia.md

```md
# O compilador como professor
- Go compila o programa inteiro antes de rodar. Se uma linha está errada, nada roda, nem o primeiro `Println`.
- Uma variável declarada e nunca lida é um erro: `declared and not used: contagem`.
- Um import que ninguém usa também é um erro: `"os" imported and not used`.
- Um valor de um tipo não vira outro sozinho. `5 + "2"` mistura número com texto e é recusado.
- Cada mensagem tem a forma `arquivo:linha:coluna: texto`, sob uma linha de cabeçalho `# command-line-arguments`.
- `go build arquivo.go` só compila. O `go run` para nos mesmos erros.
- Veja a documentação do Go, "Effective Go", e a especificação, seção "Declarations and scope".
```

```notes
2 = "Os erros de compilação vêm antes de qualquer saída do programa."
4 = "Edições rápidas deixam isto para trás. A saída é apagar o import ou usá-lo."
6 = "Os números dizem onde olhar: a linha, depois a coluna."
```

## sobras.go

```go
package main

import (
	"fmt"
	"os"
)

func main() {
	contagem := 3
	fmt.Println("ola")
}
```

```output
# command-line-arguments
./sobras.go:5:2: "os" imported and not used
./sobras.go:9:2: declared and not used: contagem
```

```notes
5 = "Não é usado mais abaixo, então o compilador o recusa."
9 = "Recebe um valor, mas nunca é lida."
```

## tipos.go

```go
package main

import "fmt"

func main() {
	var vidas int = "tres"
	total := 5 + "2"
	fmt.Println(vidas, total)
}
```

```output
# command-line-arguments
./tipos.go:6:18: cannot use "tres" (untyped string constant) as int value in variable declaration
./tipos.go:7:11: invalid operation: 5 + "2" (mismatched types untyped int and untyped string)
```

```notes
6 = "A variável é um `int`, e o valor é um texto."
7 = "Um número mais um texto. Go não adivinha qual dos dois você quis."
```

## incidente-import.log

{{quiz:c3-incident-1}}

# Um formato, um código de saída

- O `gofmt` dá a todo arquivo Go o mesmo formato.
- `os.Exit(1)` avisa uma falha e pula as chamadas adiadas.
- Erros vão para o stderr.

## ideia.md

```md
# Um formato, um código de saída
- O `gofmt` reescreve um arquivo no formato único do Go: tabulação para indentar, espaços em volta dos operadores.
- Não há estilo para discutir: todo projeto Go tem a mesma cara.
- `gofmt -l .` lista os arquivos diferentes, `gofmt -w arquivo.go` reescreve um, e `go fmt ./...` formata um módulo.
- Quando `main` retorna, o código de saída é 0. `os.Exit(1)` termina o programa na hora com o código 1.
- `os.Exit` pula as chamadas adiadas: um `defer` é um código que espera o fim da função.
- Uma falha vai para o stderr e termina com código diferente de zero. Scripts e CI leem o código.
- Veja a documentação do Go, "go fmt your code", e "Effective Go", seção "Formatting".
- Veja no Lambdaria: não há código Go. Compare `.github/workflows/ci.yml`: `cargo fmt --check` é o `gofmt` do Rust.
```

```notes
2 = "A tabulação faz parte do formato."
4 = "O `-l` só lista. Não muda nada."
6 = "A chamada adiada é pulada."
```

## formatado.go

```go
package main

import "fmt"

func main() {
	total := 0
	for i := 1; i <= 3; i++ {
		total += i
		fmt.Println("depois de", i, "o total e", total)
	}
}
```

```output
depois de 1 o total e 1
depois de 2 o total e 3
depois de 3 o total e 6
```

```notes
6 = "A indentação é uma tabulação, e o `gofmt` a coloca."
```

## falha.go

```go
package main

import (
	"fmt"
	"os"
)

func main() {
	defer fmt.Println("limpeza roda")
	fmt.Println("verificando configuracao")
	problema := "caminho da configuracao vazio"
	if problema != "" {
		fmt.Fprintln(os.Stderr, "erro:", problema)
		os.Exit(1)
	}
	fmt.Println("nunca impresso")
}
```

```output
verificando configuracao
erro: caminho da configuracao vazio
exit status 1
```

```notes
9 = "Uma chamada adiada espera o fim de `main`."
13 = "O erro vai para o stderr."
14 = "Termina aqui, com o código 1. A linha adiada nunca imprime."
```

## armadilha-saida.go

{{quiz:c4-trap-1}}

## incidente-ci.log

{{quiz:c4-incident-1}}

# Extra: o que o go run faz

- `go run` compila um binário temporário e o executa.
- `go build` guarda o binário: um só arquivo.
- `GOOS` e `GOARCH` escolhem o destino.

## ideia.md

```md
# O que o go run faz
- `go run ola.go` compila o arquivo num binário temporário, o executa e o descarta.
- `go build -o ola ola.go` guarda o binário. Um programa Go puro é um arquivo com tudo dentro: sem interpretador para instalar.
- `GOOS` e `GOARCH` escolhem o sistema e o processador de destino. `GOOS=linux GOARCH=arm64 go build` gera um binário Linux ARM em qualquer máquina.
- Um binário feito para outro sistema não inicia. O sistema responde com uma mensagem sobre o formato do arquivo.
- `runtime.Version()` devolve a versão do Go que compilou o programa. As lições usam o Go 1.27.5.
- Comandos que mudam um módulo, como `go mod init`, aparecem aqui mas não são executados.
- Veja a documentação do Go, "How to Write Go Code".
```

```notes
4 = "Compilar para outro destino não pede ferramenta extra, só essas duas variáveis."
6 = "A versão importa: a lição diz com qual rodou."
```

```panel
kind = "flow"
title = "Do código ao programa rodando"
steps = ["arquivo `.go`", "`go build` compila", "arquivo binário", "o sistema o executa"]
```

## versao.go

```go
package main

import (
	"fmt"
	"runtime"
)

func main() {
	fmt.Println(runtime.Version())
}
```

```output
go1.27.5
```

```notes
9 = "A versão da ferramenta que compilou este programa."
```

## construir.sh

```bash
go run ola.go
go build -o ola ola.go
./ola
GOOS=linux GOARCH=arm64 go build -o ola-arm ola.go
```

```notes
1 = "Compila num lugar temporário, roda e limpa."
2 = "Deixa um arquivo chamado `ola` na pasta."
4 = "Compila para Linux em ARM, mesmo a partir de outro sistema."
```

## incidente-binario.log

{{quiz:c5-incident-1}}
