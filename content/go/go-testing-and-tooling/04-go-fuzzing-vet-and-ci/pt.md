+++
title = "Fuzzing, vet e CI"
npc = "Mestra Cacilda Semente"
hello = [
  "Você planta três sementes e eu colho dez mil. Algumas mordem.",
  "Antes de entrar no meu pomar, tudo passa pelo portão: formato, vet, corrida.",
]
after = "Colheita feita. Você faz fuzzing nos parsers, roda o vet de propósito e não deixa código sem checagem passar pelo portão do CI."

[techniques.fuzz-parsers-and-keep-the-failing-input]
name = "Fuzzing em parsers, guardando a falha"
desc = "Escreva um `FuzzXxx` com sementes reais e uma propriedade; versione a entrada que falhou em `testdata/fuzz` para ela virar teste."

[techniques.run-go-vet-beyond-what-go-test-runs]
name = "Rodar o go vet inteiro"
desc = "O `go test` roda poucos analisadores. Rode `go vet ./...` para o resto, como `copylocks` e `lostcancel`."

[techniques.gate-ci-on-gofmt-and-race]
name = "Barrar no CI com gofmt e race"
desc = "Derrube o pipeline quando `gofmt -l` imprimir um arquivo e rode os testes com `-race`."
+++

# Testes fuzz

- Semente é um exemplo.
- A propriedade vale sempre.
- Sementes rodam como testes.

## ideia.md

```md
# Testes fuzz
- Um teste fuzz é `FuzzXxx(f *testing.F)` num arquivo `_test.go`.
- `f.Add` dá as sementes: entradas que importam para você.
- `f.Fuzz` recebe uma função com `*testing.T` e as entradas. Ela checa uma propriedade que vale para toda entrada, não um valor esperado.
- Sem `-fuzz`, o `go test` roda a função uma vez por semente, como uma tabela.
- Compare com `.github/workflows/ci.yml` do Lambdaria.
- Um `f.Add` dá um valor para cada entrada da função de fuzz, na mesma ordem e com os mesmos tipos.
```

```panel
kind = "table"
title = "Propriedades que valem conferir"
header = [
  "Propriedade",
  "Exemplo",
]
rows = [
  ["ida e volta", "ler, formatar, ler de novo"],
  ["invariante", "a lista ordenada mantém os mesmos elementos"],
  ["nunca pior", "a saída não é maior que a entrada"],
  ["oráculo", "concorda com uma versão lenta e óbvia"],
  ["não quebra", "só o panic é pego"],
]
caption = "Sementes e entradas podem ser strings, fatias de bytes, booleanos e números."
```

## cortar_test.go

```go
package main

import (
	"testing"
	"unicode/utf8"
)

func Cortar(s string, n int) string {
	if len(s) <= n {
		return s
	}
	return s[:n]
}

func FuzzCortar(f *testing.F) {
	f.Add("roedor", 3)
	f.Add("ação", 2)
	f.Fuzz(func(t *testing.T, s string, n int) {
		if obtido := Cortar(s, n); !utf8.ValidString(obtido) {
			t.Errorf("Cortar(%q, %d) = %q", s, n, obtido)
		}
	})
}
```

```output
=== RUN   FuzzCortar
=== RUN   FuzzCortar/seed#0
=== RUN   FuzzCortar/seed#1
    cortar_test.go:20: Cortar("ação", 2) = "a\xc3"
--- FAIL: FuzzCortar (0.00s)
    --- PASS: FuzzCortar/seed#0 (0.00s)
    --- FAIL: FuzzCortar/seed#1 (0.00s)
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
17 = "Semente com acento: dois bytes por letra."
19 = "A propriedade: o resultado continua sendo texto válido."
```

## incidente_sementes.log

{{quiz:c1-incident-1}}

# Procurando entradas

- `-fuzz` muta sementes.
- A falha é salva.
- Versione o arquivo.

## ideia.md

```md
# Procurando entradas
- `go test -fuzz=FuzzPercentual` muta as sementes e guarda as entradas que alcançam código novo.
- Roda até falhar, Ctrl+C ou `-fuzztime`. Faz fuzzing de um alvo por vez.
- A entrada que falha é escrita em `testdata/fuzz/<nome>/`.
- Daí em diante um `go test` comum a roda: versione-a e o defeito não volta.
```

```panel
kind = "table"
title = "Flags para uma rodada de fuzz"
header = [
  "Flag",
  "Efeito",
]
rows = [
  ["-fuzz=padrão", "faz fuzz no alvo que casar"],
  ["-fuzztime=30s", "para depois desse tempo"],
  ["-run=^$", "pula os testes comuns"],
  ["-parallel=4", "quantas entradas rodam de uma vez"],
  ["-race", "também procura data races"],
]
```

## percentual_test.go

```go
package main

import (
	"strconv"
	"strings"
	"testing"
)

func Percentual(s string) (int, bool) {
	n, err := strconv.Atoi(strings.TrimSuffix(s, "%"))
	return n, err == nil && n <= 100
}

func FuzzPercentual(f *testing.F) {
	f.Add("50%")
	f.Fuzz(func(t *testing.T, s string) {
		if n, ok := Percentual(s); ok && (n < 0 || n > 100) {
			t.Errorf("Percentual(%q) = %d", s, n)
		}
	})
}
```

```output
=== RUN   FuzzPercentual
=== RUN   FuzzPercentual/seed#0
--- PASS: FuzzPercentual (0.00s)
    --- PASS: FuzzPercentual/seed#0 (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
15 = "A única semente passa."
```

## execucao_fuzz.txt

```text
$ go test -fuzz=FuzzPercentual -fuzztime=10s
...
fuzz: minimizing 30-byte failing input file
--- FAIL: FuzzPercentual (0.13s)
    --- FAIL: FuzzPercentual (0.00s)
        percentual_test.go:18: Percentual("-1") = -1
    
    Failing input written to testdata/fuzz/FuzzPercentual/0c250a816889e0a0
    To re-run:
    go test -run=FuzzPercentual/0c250a816889e0a0
...
```

```notes
6 = "Ninguém tinha pensado em negativos."
```

## entrada_salva.txt

```text
go test fuzz v1
string("-1")
```

```notes
2 = "A entrada salva, pronta para versionar."
```

## incidente_parser.log

{{quiz:c2-incident-1}}

# go vet

- Ele lê o código.
- O `go test` roda parte.
- Rode inteiro.

## ideia.md

```md
# go vet
- O `go vet` aponta código que compila mas parece errado.
- `printf` confere se os verbos do formato batem com os argumentos. `copylocks` aponta um `sync.Mutex` passado por valor. `lostcancel` aponta uma função de cancelamento descartada.
- `loopclosure` só importa em módulos anteriores ao Go 1.22.
- O `go test` roda antes apenas alguns deles, como `printf`, `atomic`, `bools` e `stdversion` (novo nessa lista no Go 1.27).
- Por isso o CI também roda `go vet ./...`.
```

```panel
kind = "table"
title = "Analisadores para conhecer"
header = [
  "Nome",
  "Aponta",
]
rows = [
  ["printf", "verbo e argumento que não combinam"],
  ["structtag", "tag de struct mal escrita"],
  ["copylocks", "um lock copiado por valor"],
  ["lostcancel", "função de cancel nunca chamada"],
  ["unreachable", "código depois de um return"],
  ["tests", "teste ou exemplo com nome errado"],
]
caption = "`go tool vet help` lista todos."
```

## medidor.go

```go
package main

import (
	"fmt"
	"sync"
)

type Medidor struct {
	mu    sync.Mutex
	nivel int
}

func mostrar(m Medidor) {
	fmt.Println(m.nivel)
}

func main() {
	m := Medidor{nivel: 3}
	mostrar(m)
}
```

```output
medidor.go:13:16: mostrar passes lock by value: command-line-arguments.Medidor contains sync.Mutex
medidor.go:19:10: call of mostrar copies lock value: command-line-arguments.Medidor contains sync.Mutex
```

```notes
13 = "O mutex é copiado junto com a struct."
```

## cancelar.go

```go
package main

import (
	"context"
	"fmt"
	"time"
)

func main() {
	ctx, _ := context.WithTimeout(context.Background(), time.Second)
	fmt.Println(ctx.Err())
}
```

```output
cancelar.go:10:7: the cancel function returned by context.WithTimeout should be called, not discarded, to avoid a context leak
```

```notes
10 = "Nada vai liberar o timer antes da hora."
```

## etiquetas.go

```go
package main

import (
	"encoding/json"
	"fmt"
)

type Barco struct {
	Nome string `json:nome`
	Vaga int    `json:"vaga"`
}

func main() {
	out, _ := json.Marshal(Barco{Nome: "Aurora", Vaga: 3})
	fmt.Println(string(out))
}
```

```output
etiquetas.go:9:2: struct field tag `json:nome` not compatible with reflect.StructTag.Get: bad syntax for struct tag value
```

```notes
9 = "Sem aspas no nome: a tag é ignorada."
15 = "Rodando, sai o nome do campo em Go, não o que você queria."
```

## vet_no_teste.txt

```text
$ go test
# example.com/loja
# [example.com/loja]
./tag_test.go:9:24: fmt.Sprintf format %d reads arg #2, but call has 1 arg
FAIL	example.com/loja [build failed]
```

```notes
5 = "Para o `go test`, um achado de `printf` derruba o build."
```

## armadilha_formato.go

{{quiz:c3-trap-1}}

# O portão do CI

- Formato, vet, testes.
- Some o `-race`.
- Varra as dependências.

## ideia.md

```md
# O portão do CI
- `gofmt -l .` lista arquivos sem formatação mas sai com 0: o CI precisa falhar quando a lista não está vazia.
- `go fix -diff ./...` mostra modernizações, como `for i := range v`, e sai com 1 quando há alguma.
- `go test -race ./...` acha corridas de dados, mas só no código que os testes rodam.
- Some `go vet ./...` e `govulncheck ./...`.
```

```panel
kind = "flow"
title = "Ordem do portão: o barato primeiro"
steps = [
  "gofmt",
  "go vet",
  "go test -race",
  "govulncheck",
]
```

## portao.sh

```bash
set -e
sem_formato=$(gofmt -l .)
test -z "$sem_formato" || { echo "$sem_formato"; exit 1; }
go vet ./...
go test -race ./...
govulncheck ./...
```

```notes
3 = "Transforma a lista num passo que falha."
```

## ci.yml

```yaml
steps:
  - uses: actions/checkout@v4
  - uses: actions/setup-go@v5
    with:
      go-version-file: go.mod
  - run: go install golang.org/x/vuln/cmd/govulncheck@v1.11.0
  - run: sh portao.sh
```

```notes
5 = "O CI compila com o Go que o `go.mod` pede."
```

## modernizar.txt

```text
$ go fix -diff ./...
 func Total(v []int) (t int) {
-	for i := 0; i < len(v); i++ {
+	for i := range v {
 		t += v[i]
 	}
```

```notes
4 = "Mesmo comportamento, forma mais nova."
```

## visitas_test.go

```go
package main

import (
	"sync"
	"testing"
)

func TestVisitas(t *testing.T) {
	var mu sync.Mutex
	var wg sync.WaitGroup
	visitas := 0
	for range 100 {
		wg.Go(func() {
			mu.Lock()
			defer mu.Unlock()
			visitas++
		})
	}
	wg.Wait()
	t.Log(visitas)
}
```

```output
=== RUN   TestVisitas
    visitas_test.go:20: 100
--- PASS: TestVisitas (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
14 = "Tire isto e o `-race` acusa a escrita."
```

## incidente_corrida.log

{{quiz:c4-incident-1}}

# Extra: mais verificadores

- O vet não é tudo.
- Há outros linters.
- Leia os exemplos.

## ideia.md

```md
# Extra: mais verificadores
- O `staticcheck` acrescenta muitas checagens, como código sem uso e chamadas obsoletas.
- O `golangci-lint` roda muitos linters com um só arquivo de configuração.
- Nenhum vem com o Go: fixe as versões, como em qualquer ferramenta.
- `go doc -ex` (Go 1.27) lista os exemplos executáveis de um símbolo, e o `go doc` imprime um deles.
```

## lint.sh

```bash
go install honnef.co/go/tools/cmd/staticcheck@latest
staticcheck ./...
golangci-lint run
```

```notes
1 = "Serve na sua máquina; no CI, fixe uma versão."
```

## doc.txt

```text
$ go doc -ex strings.Cut
func Cut(s, sep string) (before, after string, found bool)
    Cut slices s around the first instance of sep, returning the text before and
    after sep. The found result reports whether sep appears in s. If sep does
    not appear in s, cut returns s, "", false.

    func ExampleCut()
```

```notes
7 = "O nome do exemplo, para pedir em seguida."
```
