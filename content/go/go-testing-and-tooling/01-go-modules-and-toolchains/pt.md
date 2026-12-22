+++
title = "Módulos e toolchains"
npc = "Mestre Tobias Manifesto"
hello = [
  "Todo projeto que sai deste porto leva um manifesto. Eu leio antes de qualquer coisa zarpar.",
  "O que você não anota, outra pessoa escolhe por você.",
]
after = "Manifesto carimbado. Você sabe o que `go.mod` e `go.sum` prometem, como uma versão é escolhida e qual Go compila o seu código."

[techniques.commit-go-sum-with-go-mod]
name = "Versionar `go.sum` junto de `go.mod`"
desc = "Os dois arquivos vão para o repositório, e toda máquina confere os mesmos hashes no que baixa."

[techniques.import-a-new-major-by-its-new-path]
name = "Major nova, caminho novo"
desc = "Da versão 2 em diante o caminho do módulo ganha `/v2`: mude os imports de propósito ou fique onde está."

[techniques.scan-dependencies-with-govulncheck]
name = "Varrer dependências com `govulncheck`"
desc = "Rode `govulncheck ./...` com frequência: ele aponta as vulnerabilidades conhecidas que o seu código alcança."
+++

# go.mod, linha a linha

- O módulo diz seu nome e seu Go.
- `require` lista versões exatas.
- Comandos editam o arquivo.

## ideia.md

```md
# go.mod, linha a linha
- `module` é o caminho com que começam os imports dos seus pacotes.
- `go` é o Go mais antigo que pode compilar o módulo.
- `require` dá cada módulo e sua versão; `// indirect` marca um que nenhum pacote seu importa.
- `tool` registra um programa que o projeto usa, como um gerador de código. `go tool` o executa.
- `go get` adiciona ou troca uma versão; `go mod tidy` acrescenta o que falta e tira o que sobra.
- Veja a documentação do Go, "Go Modules Reference".
- Compare o `Cargo.toml` e o `Cargo.lock` do Lambdaria, e `crates/content/data/go-examples/`.
- `replace` troca um módulo por uma pasta ou outra versão; só o módulo principal obedece.
- `exclude` proíbe uma versão, e `retract` deixa o autor retirar um lançamento já publicado.
```

```panel
kind = "table"
title = "Diretivas do go.mod"
header = [
  "Linha",
  "O que diz",
]
rows = [
  ["module", "o caminho deste módulo"],
  ["go", "o Go mais antigo que compila"],
  ["toolchain", "o lançamento preferido"],
  ["require", "um módulo e a versão mínima"],
  ["tool", "um programa que o projeto roda"],
  ["replace", "usar outra coisa no lugar de um módulo"],
  ["exclude", "nunca escolher esta versão"],
  ["retract", "um lançamento retirado pelo autor"],
]
```

## go.mod

```text
module example.com/loja

go 1.27.0

require golang.org/x/sync v0.25.0

tool golang.org/x/tools/cmd/stringer

require (
	golang.org/x/mod v0.44.0 // indirect
	golang.org/x/tools v0.54.0 // indirect
)
```

```notes
1 = "Todo pacote seu começa com este caminho."
7 = "Execute com `go tool stringer`."
10 = "Nenhum pacote da loja o importa."
```

## editar_deps.sh

```bash
go get golang.org/x/sync@v0.25.0
go get -tool golang.org/x/tools/cmd/stringer
go mod tidy
```

```notes
1 = "O `@` escolhe a versão."
```

## substituir.txt

```text
// go.mod, enquanto você depura uma dependência
require example.test/mare v1.6.0

replace example.test/mare => ../mare
```

```notes
4 = "O build usa a sua pasta. Tire antes do commit."
```

# go.sum e build info

- `go.sum` guarda hashes.
- Hash errado para o build.
- O binário conhece seus módulos.

## ideia.md

```md
# go.sum e build info
- `go.sum` registra um hash dos arquivos de cada versão de módulo e do `go.mod` dela.
- Um download diferente do hash registrado é recusado com `SECURITY ERROR`.
- Um hash novo para você é conferido no banco público de checksums, `sum.golang.org`.
- Sem a linha necessária, o build falha com `missing go.sum entry`.
- `go mod verify` confere se os arquivos baixados não foram editados depois.
- `runtime/debug.ReadBuildInfo` diz a um programa em execução com quais versões de módulo ele foi compilado.
```

```panel
kind = "table"
title = "Duas linhas por versão no go.sum"
header = [
  "A linha termina em",
  "Hash de",
]
rows = [
  ["v1.6.0 h1:...", "todos os arquivos do módulo"],
  ["v1.6.0/go.mod h1:...", "só o go.mod dele"],
]
caption = "O go.mod basta para escolher versões, por isso alguns módulos só têm essa linha."
```

## info_build.go

```go
package main

import (
	"fmt"
	"runtime/debug"

	"golang.org/x/sync/errgroup"
)

func main() {
	var g errgroup.Group
	g.Go(func() error { return nil })
	fmt.Println("grupo:", g.Wait())

	info, ok := debug.ReadBuildInfo()
	if !ok {
		return
	}
	for _, dep := range info.Deps {
		fmt.Println(dep.Path, dep.Version)
	}
}
```

```output
grupo: <nil>
golang.org/x/sync v0.25.0
```

```notes
15 = "Lido do próprio binário."
19 = "Só os módulos ligados ao programa."
```

## hash_modulo.go

```go
package main

import (
	"crypto/sha256"
	"encoding/base64"
	"fmt"
	"maps"
	"slices"
)

func hashDaArvore(arquivos map[string]string) string {
	lista := sha256.New()
	for _, nome := range slices.Sorted(maps.Keys(arquivos)) {
		soma := sha256.Sum256([]byte(arquivos[nome]))
		fmt.Fprintf(lista, "%x  %s\n", soma, nome)
	}
	return "h1:" + base64.StdEncoding.EncodeToString(lista.Sum(nil))
}

func main() {
	arquivos := map[string]string{
		"mare@v1.0.0/go.mod":  "module mare\n",
		"mare@v1.0.0/mare.go": "package mare\n",
	}
	fmt.Println(hashDaArvore(arquivos))

	arquivos["mare@v1.0.0/mare.go"] = "package mare \n"
	fmt.Println(hashDaArvore(arquivos))
}
```

```output
h1:8K1DBqfD7OUleAxptAiqN0hhDJN7r6yaKy26PgvPRI8=
h1:80JBSCirL2v32QH73L93WQbiHJ7pgh0M1mjauEAM/ew=
```

```notes
15 = "Um hash por arquivo, depois um hash da lista."
27 = "Um espaço a mais muda tudo."
```

## divergencia.txt

```text
verifying example.test/imposto@v1.0.0: checksum mismatch
	downloaded: h1:c3B1IWBOecrmuJmuEFfSFb2f+K91znvvS34+zdj9KBg=
	go.sum:     h1:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=

SECURITY ERROR
This download does NOT match an earlier download recorded in go.sum.
```

```notes
3 = "O que já era confiável."
```

## lista_ignorados.txt

{{quiz:c2-trap-1}}

# Escolhendo a versão

- Vence o maior mínimo.
- Upgrade é pedido.
- Major nova é caminho novo.

## ideia.md

```md
# Escolhendo a versão
- Seleção mínima de versões: o build usa, para cada módulo, a maior versão que algum `go.mod` do grafo exige.
- Um lançamento novo não muda nada até alguém pedir com `go get`.
- `go list -m -u all` mostra o que pode subir; `go mod why -m` mostra por que um módulo está ali.
- Da v2 em diante o caminho termina em `/v2`, como em `example.test/moeda/v2`. É outro módulo, e os dois cabem no mesmo build.
```

```panel
kind = "table"
title = "Como ler uma versão"
header = [
  "Versão",
  "Significado",
]
rows = [
  ["v1.4.2", "major 1, minor 4, patch 2"],
  ["v0.9.0", "v0: a API ainda pode mudar"],
  ["v1.5.0-rc.1", "pré-lançamento, antes da v1.5.0"],
  ["v0.0.0-20260101120000-abcdef123456", "um commit sem tag"],
  ["v2.0.0+incompatible", "tag antiga sem suporte a /v2"],
]
```

## escolher_versoes.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type pedido struct {
	modulo string
	menor  int
}

func main() {
	pedidos := []pedido{{"moeda", 2}, {"moeda", 3}, {"log", 1}}
	recente := map[string]int{"moeda": 4, "log": 1}

	escolhida := map[string]int{}
	for _, p := range pedidos {
		escolhida[p.modulo] = max(escolhida[p.modulo], p.menor)
	}
	for _, m := range slices.Sorted(maps.Keys(escolhida)) {
		fmt.Printf("%s: usa v1.%d (mais nova v1.%d)\n", m, escolhida[m], recente[m])
	}
}
```

```output
log: usa v1.1 (mais nova v1.1)
moeda: usa v1.3 (mais nova v1.4)
```

```notes
20 = "O maior entre os mínimos."
23 = "A versão mais nova é só informada."
```

## upgrades.txt

```text
$ go list -m -u all
example.com/loja
example.test/carrinho v1.0.0
example.test/moeda v1.3.0 [v1.4.0]
example.test/imposto v1.0.0
```

```notes
4 = "Existe, mas não é usada."
```

## porque.txt

```text
$ go mod why -m example.test/mare
# example.test/mare
example.com/loja
example.test/mare
```

```notes
3 = "A cadeia de imports: primeiro o seu pacote, por último o módulo perguntado."
```

## incidente_major.log

{{quiz:c3-incident-1}}

# Qual Go compila

- `go` é uma exigência.
- `toolchain` é uma sugestão.
- `GOTOOLCHAIN` decide.

## ideia.md

```md
# Qual Go compila
- A linha `go` é um mínimo obrigatório: um Go mais antigo não compila o módulo. Ela também escolhe as regras da linguagem.
- A linha `toolchain` indica uma versão preferida, usada quando é mais nova que a instalada.
- Com `GOTOOLCHAIN=auto`, o padrão, o comando `go` baixa a versão necessária e a executa.
- Com `GOTOOLCHAIN=local` ele só usa a instalada, e para se ela for antiga demais.
- Uma dependência que pede um Go mais novo eleva a exigência para você também.
```

```panel
kind = "table"
title = "GOTOOLCHAIN"
header = [
  "Valor",
  "Qual Go roda",
]
rows = [
  ["auto", "o instalado, ou um mais novo que ele baixa"],
  ["local", "só o instalado"],
  ["go1.28.0", "exatamente esse lançamento"],
  ["go1.28.0+auto", "esse, ou mais novo se o módulo pedir"],
]
caption = "`go env GOTOOLCHAIN` mostra o valor em vigor."
```

## go.mod

```text
module example.com/loja

go 1.27.0

toolchain go1.27.5
```

```notes
5 = "Uma máquina com 1.27.2 baixaria a 1.27.5."
```

## linguagem.go

```go
package main

import (
	"fmt"
	"go/version"
)

func main() {
	for _, tenho := range []string{"go1.26.9", "go1.27.0", "go1.27.5"} {
		basta := version.Compare(tenho, "go1.27.0") >= 0
		fmt.Println(tenho, version.Lang(tenho), basta)
	}
}
```

```output
go1.26.9 go1.26 false
go1.27.0 go1.27 true
go1.27.5 go1.27 true
```

```notes
10 = "Esta versão atende a linha `go`?"
11 = "A versão da linguagem, sem o patch."
```

## antigo_demais.txt

```text
$ GOTOOLCHAIN=local go run .
go: go.mod requires go >= 1.28 (running go 1.27.5; GOTOOLCHAIN=local)
```

```notes
2 = "Um módulo que pede uma versão futura."
```

## incidente_toolchain.log

{{quiz:c4-incident-1}}

# Extra: workspaces e cadeia de suprimentos

- `go.work` junta módulos locais.
- `govulncheck` acha falhas conhecidas.
- Dependência é código que você roda.

## ideia.md

```md
# Extra: workspaces e cadeia de suprimentos
- `go work init ./app ./lib` cria um `go.work`: mudanças locais em `lib` chegam a `app` sem publicar.
- `govulncheck ./...` aponta vulnerabilidades conhecidas em código que o seu programa de fato chama.
- Um caminho parecido é uma armadilha clássica, o typosquatting: leia o caminho antes do `go get`.
- Os módulos vêm pelo proxy `proxy.golang.org`; `GOPRIVATE` mantém seus caminhos privados longe dele e do banco de checksums.
- Veja a documentação do Go, "Go Vulnerability Management".
```

```panel
kind = "flow"
title = "Antes de adicionar uma dependência"
steps = [
  "já está na biblioteca padrão?",
  "leia o caminho letra por letra",
  "veja quem mantém e desde quando",
  "`go get` e leia o diff do go.mod",
  "`govulncheck ./...`",
]
```

## go.work

```text
go 1.27.5

use (
	./app
	./lib
)
```

```notes
5 = "A pasta de um módulo no seu disco."
```

## varredura.sh

```bash
go install golang.org/x/vuln/cmd/govulncheck@latest
govulncheck ./...
```

```notes
2 = "Rode no CI e também de tempos em tempos."
```

## incidente_falha.log

{{quiz:c5-incident-1}}
