+++
title = "Pacotes e módulos"
npc = "Mestre Quirino Fenn"
hello = [
  "Bem-vindo às estantes. Cada prateleira aqui é um pacote, e o arquivo inteiro é um módulo.",
  "Hoje você aprende o que as portas significam: quem pode entrar numa prateleira, o que roda antes da primeira página, e por que as prateleiras nunca devem se apoiar umas nas outras em círculo.",
]
after = "Bem arquivado. Uma letra maiúscula abre a porta, um init pequeno mantém o arquivo quieto, e as setas entre as prateleiras apontam todas para um lado só."

[techniques.export-with-a-capital]
name = "Exportar com maiúscula e conferir o que lê por nome"
desc = "Só o nome que começa com letra maiúscula pode ser usado por outros pacotes. Ferramentas que leem campos por nome, como `encoding/json`, pulam os campos minúsculos sem avisar, então um campo feito para elas precisa de maiúscula."

[techniques.keep-init-small]
name = "Manter o `init` pequeno"
desc = "O `init` roda antes do `main` em todo programa e teste que importa o pacote, e não devolve erro. Monte tabelas e constantes ali. Abra conexões e leia arquivos numa função que o `main` chama e que devolve um `error`."

[techniques.depend-one-way]
name = "Fazer as dependências apontarem para um lado só"
desc = "Pacotes não podem se importar em círculo. Leve o que os dois precisam para um terceiro pacote que não importa nenhum deles, e ponha o que deve ficar privado sob `internal`, para o compilador cuidar da fronteira."
+++

# Uma pasta, um pacote

- Uma pasta é um pacote. Seus arquivos dividem uma linha `package`.
- `package main` é um programa. Qualquer outro nome é uma biblioteca.
- Uma letra maiúscula exporta o nome. Minúscula o guarda dentro.

## ideia.md

```md
# Uma pasta, um pacote
- Uma pasta é um pacote. Todo arquivo `.go` dela começa com a mesma linha `package`, e dois nomes diferentes numa pasta param o build.
- `package main` com um `func main` é um programa, o único tipo que o `go run` inicia. Qualquer outro nome é uma biblioteca.
- Um caminho de importação diz onde o pacote mora, como `strings` ou `math/rand/v2`. No código você escreve o nome do pacote: a última palavra do caminho, ou a anterior a um sufixo como `v2`.
- Um nome que começa com letra maiúscula é exportado: outros pacotes podem usá-lo. Um nome minúsculo fica dentro. Não existe palavra `public`.
- Uma biblioteca que lê campos por nome, como `encoding/json`, também é outro pacote, então só vê campos exportados. Um campo minúsculo é pulado sem erro.
- Veja a documentação do Go, "How to Write Go Code".
```

```notes
2 = "A linha `package` é a primeira linha de código de cada arquivo."
3 = "Uma biblioteca é importada, nunca iniciada sozinha."
4 = "O caminho e o nome são duas coisas que costumam coincidir."
5 = "A primeira letra é a regra inteira."
6 = "O `encoding/json` não alcança um campo minúsculo, então o deixa de fora."
```

## importacoes.go

```go
package main

import (
	"fmt"
	"math/rand/v2"
)

func main() {
	sorteio := rand.New(rand.NewPCG(1, 2))
	fmt.Println(sorteio.IntN(10) < 10)
}
```

```output
true
```

```notes
5 = "O caminho termina em `v2`, mas o pacote se chama `rand`."
10 = "`IntN` também é exportado. A semente fixa mantém a saída igual a cada execução."
```

## exportado.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Jogador struct {
	Nome   string
	Vidas  int
	pontos int
}

func main() {
	j := Jogador{Nome: "Ada", Vidas: 3, pontos: 40}
	dados, err := json.Marshal(j)
	fmt.Println(string(dados), err)
	fmt.Println(j.pontos)
}
```

```output
{"Nome":"Ada","Vidas":3} <nil>
40
```

```notes
11 = "Um campo minúsculo: só o código deste pacote consegue lê-lo."
17 = "O `json` escreve os dois campos exportados. O terceiro fica de fora, e o erro é `nil`."
18 = "Dentro do pacote, `pontos` continua legível."
```

## privado.go

```go
package main

import (
	"fmt"
	"strings"
)

func main() {
	fmt.Println(strings.toUpper("mapa"))
}
```

```output
# command-line-arguments
./privado.go:9:22: undefined: strings.toUpper (but have ToUpper)
```

```notes
9 = "De fora do `strings`, o nome minúsculo não existe. O compilador sugere o exportado."
```

## armadilha-json.go

{{quiz:c1-trap-1}}

# go.mod e o módulo

- Um módulo é uma árvore de pacotes com um `go.mod` na raiz.
- A linha `module` dá o caminho que começa toda importação.
- A biblioteca padrão não precisa de `require`.

## ideia.md

```md
# go.mod e o módulo
- Um módulo é uma árvore de pacotes com um arquivo `go.mod` na raiz. A linha `module` guarda o caminho do módulo, como `example.com/loja`, e toda importação de pacote do próprio módulo começa com ele.
- `go mod init example.com/loja` escreve o arquivo, com a linha `go`: a versão da linguagem que o módulo pede. Os exemplos são mostrados, não rodados.
- A biblioteca padrão vem com o toolchain. Importar `fmt` ou `strings` não pede linha `require`.
- Módulos de terceiros entram em linhas `require`, cada um numa versão, e o `go get` acrescenta uma. Uma ilha mais adiante cobre isso.
- Uma linha `go` mais nova que o seu toolchain faz o Go baixar o toolchain novo. Com `GOTOOLCHAIN=local` o build para, e a mensagem nomeia as duas versões.
- Veja a documentação do Go, "Go Modules Reference".
```

```notes
2 = "O caminho é primeiro um nome. Não precisa ser um site de verdade, mas um domínio seu evita choques."
3 = "O comando cria o arquivo. Mais nada muda."
4 = "Sem download, sem linha: a biblioteca padrão está sempre lá."
6 = "O Go baixa o toolchain novo sozinho. Só com `GOTOOLCHAIN=local` o build se recusa a começar."
```

## iniciar_modulo.sh

```bash
mkdir loja
cd loja
go mod init example.com/loja
```

```notes
3 = "Isto escreve o `go.mod` na pasta atual, com o caminho que você deu."
```

## go.mod

```text
module example.com/loja

go 1.27.5
```

```notes
1 = "Um pacote `pagar` neste módulo é importado como `example.com/loja/pagar`."
3 = "A versão do toolchain que criou o arquivo."
```

## incidente-toolchain.log

{{quiz:c2-incident-1}}

# Inicialização de pacotes e init

- Os pacotes importados começam primeiro, uma vez cada.
- Variáveis de topo começam em ordem de dependência.
- O `init` não recebe nada e não devolve nada.

## ideia.md

```md
# Inicialização de pacotes e init
- Antes de o `main` rodar, o Go inicializa todos os pacotes, os importados primeiro, cada um uma vez, por mais pacotes que o importem. Uma execução de teste começa assim também.
- Dentro de um pacote, as variáveis de topo começam em ordem de dependência: uma variável que precisa de outra espera por ela, mesmo declarada antes no arquivo.
- Depois rodam as funções `init`, uma após a outra. Um pacote pode ter várias, e os arquivos vão em ordem de nome. O `init` não recebe nada, não devolve nada e não pode ser chamado pelo nome.
- Como o `init` não devolve erro, uma falha ali só pode dar panic ou sair. Mantenha-o pequeno: preencha tabelas ali. Abra conexões numa função que o `main` chama e que devolve um `error`.
- Veja a especificação do Go, "Package initialization".
```

```notes
2 = "Um pacote que dez outros importam começa uma vez só."
3 = "O compilador ordena as variáveis pelo que cada uma usa, não pela linha."
4 = "Quem as roda é o runtime. Você nunca as chama."
5 = "Um `init` que falha não consegue devolver erro, então o programa morre."
```

## ordem_init.go

```go
package main

import "fmt"

var soma = base() + 1

var extra = 10

func base() int {
	fmt.Println("base roda, extra =", extra)
	return extra * 2
}

func init() {
	fmt.Println("init um, soma =", soma)
}

func init() {
	fmt.Println("init dois")
}

func main() {
	fmt.Println("main", soma)
}
```

```output
base roda, extra = 10
init um, soma = 21
init dois
main 21
```

```notes
5 = "`soma` precisa de `base`, e `base` lê `extra`. Então `extra` começa primeiro, embora venha depois."
14 = "Os dois `init` rodam depois das variáveis."
```

## armadilha-init.go

{{quiz:c3-trap-1}}

## incidente-init-banco.log

{{quiz:c3-incident-1}}

# Layout: internal, cmd e ciclos

- `cmd/<nome>` guarda os programas.
- `internal` esconde pacotes de quem está fora.
- Importações não podem formar um círculo.

## ideia.md

```md
# Layout: internal, cmd e ciclos
- Um módulo pode ter vários programas. Cada um mora em `cmd/<nome>/main.go` como `package main`, e o código importável fica em pastas ao lado de `cmd`.
- Uma pasta chamada `internal` esconde o que há nela. Só o código enraizado na pasta que contém `internal` pode importá-la, e o compilador impõe a regra. Outro módulo também não pode importá-la.
- Pacotes não podem se importar em círculo, nem por um terceiro. O build para com `import cycle not allowed` e lista a cadeia.
- Para quebrar um ciclo, leve o que os dois precisam para um terceiro pacote que não importa nenhum.
- Veja a documentação do Go, "Organizing a Go module".
```

```notes
2 = "`go run ./cmd/caixa` inicia o programa dessa pasta."
3 = "É sobre quem pode importar, não quem pode ler."
4 = "A mensagem nomeia cada pacote do laço."
5 = "A peça compartilhada não depende de nenhum lado: o círculo some."
```

## layout.txt

```text
caixa/
├── go.mod
├── caixa.go               package caixa
├── cmd/
│   └── caixa/
│       └── main.go        package main
└── internal/
    └── regras/
        └── regras.go      package regras
```

```notes
1 = "A raiz do módulo. Sua pasta é o pacote `caixa`."
4 = "Um programa em `cmd`, separado da biblioteca."
7 = "Só o código enraizado em `caixa/` pode importar `regras`."
```

## ciclo.txt

```text
$ go build ./lancamentos
package example.com/caixa/lancamentos
	imports example.com/caixa/relatorios from l.go
	imports example.com/caixa/lancamentos from r.go: import cycle not allowed

$ go build .
package example.org/outro
	m.go:2:8: use of internal package example.com/caixa/internal/regras not allowed
```

```notes
3 = "`lancamentos` importa `relatorios`..."
4 = "...e `relatorios` importa `lancamentos` de volta. A linha diz o que está errado."
8 = "Um pacote de outro módulo tentou importar `internal`."
```

## incidente-ciclo.log

{{quiz:c4-incident-1}}

# Extra: nomes e comentários de documentação

- Nomes de pacote são curtos e minúsculos.
- Evite `util` e `common`.
- Um comentário acima de um nome o documenta.

## ideia.md

```md
# Nomes e comentários de documentação
- O nome de um pacote é curto, minúsculo, uma palavra. Quem chama o escreve antes de cada nome, então não o repita: `strings.Builder`, não `strings.StringBuilder`.
- Não chame um pacote de `util` nem de `common`. O nome não diz nada, e o pacote cresce sem limite. Dê o nome pelo que ele oferece, como `retry` ou `slug`.
- Um comentário logo acima de um nome exportado, sem linha em branco, é a sua documentação. Por convenção começa com o nome: `// Somar devolve a soma`. Um comentário acima da linha `package` documenta o pacote.
- O `go doc` lê esses comentários e os imprime. O segundo exemplo mostra a saída e não é rodado.
- Veja a documentação do Go, "Package names" e "Godoc: documenting Go code".
```

```notes
2 = "`pedido.Item` lê melhor que `pedido.PedidoItem`."
3 = "Um nome feito do trabalho vence um nome feito da forma."
4 = "A primeira palavra é o nome, então uma busca e um leitor o encontram."
```

## documentado.go

```go
// Comando conta soma dois numeros e diz o resultado.
package main

import "fmt"

// Somar devolve a soma de a e b.
func Somar(a, b int) int {
	return a + b
}

func main() {
	fmt.Println(Somar(2, 3))
}
```

```output
5
```

```notes
1 = "Este comentário, acima de `package`, documenta o pacote inteiro."
6 = "Sem linha em branco entre o comentário e `Somar`. Ele começa com o nome."
```

## godoc.txt

```text
$ go doc .
package caixa // import "example.com/caixa"

Pacote caixa guarda um saldo corrente.

func Somar(saldo, valor int) int

$ go doc . Somar
package caixa // import "example.com/caixa"

func Somar(saldo, valor int) int
    Somar devolve o saldo depois de um deposito.
```

```notes
1 = "O ponto significa o pacote da pasta atual."
4 = "O comentário do pacote, da linha acima de `package caixa`."
6 = "Só os nomes exportados são listados."
12 = "O comentário de documentação de `Somar`, indentado sob a assinatura."
```
