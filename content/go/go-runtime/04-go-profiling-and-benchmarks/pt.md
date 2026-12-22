+++
title = "Perfis e benchmarks"
npc = "Mestre Onofre Ampulheta"
hello = [
  "Uma medida só é um palpite com casas decimais.",
  "Antes de afiar o machado, veja qual árvore está no caminho.",
]
after = "Você mede com `b.Loop`, compara o que não varia e lê o perfil antes de mexer no código."

[techniques.read-the-pprof-before-rewriting]
name = "Perfilar antes de otimizar"
desc = "Deixe o pprof mostrar o que pesa antes de reescrever."

[techniques.measure-with-b-loop]
name = "Medir com b.Loop"
desc = "`for b.Loop()` cuida do cronômetro e impede que o compilador apague a conta."

[techniques.compare-allocations-not-one-timing]
name = "Comparar alocações, não um tempo só"
desc = "Uma rodada de tempo engana; repita e olhe o que é estável."

[techniques.keep-pprof-off-the-public-port]
name = "Tirar o pprof da porta pública"
desc = "Os perfis revelam o serviço por dentro; sirva-os em porta só para a equipe."
+++

# Benchmarks com b.Loop

- `BenchmarkXxx` mede.
- `for b.Loop()` é o laço.
- `-benchmem` conta alocações.

## ideia.md

```md
# Benchmarks com b.Loop
- Um benchmark é uma função `BenchmarkXxx(b *testing.B)` num arquivo `_test.go`, rodada com `go test -bench`.
- Desde o Go 1.24, o laço é `for b.Loop()`: ele decide quantas voltas dar, ignora o preparo fora do laço e mantém vivos os resultados.
- No laço antigo, `b.N`, o compilador podia apagar uma conta cujo resultado ninguém usava.
- `-benchtime 1000x` fixa o número de voltas; `-benchmem` mostra `B/op` e `allocs/op`.
- `allocs/op` é estável entre máquinas; `ns/op` não.
```

## junta_test.go

```go
package x

import (
	"fmt"
	"testing"
)

var codigos = []int{101, 202, 303, 404, 505, 606, 707, 808}

var saida string

func BenchmarkJuntar(b *testing.B) {
	for b.Loop() {
		s := ""
		for _, c := range codigos {
			s += fmt.Sprint(c) + ";"
		}
		saida = s
	}
}
```

```output
goos: linux
goarch: amd64
cpu: N
BenchmarkJuntar	1000	N ns/op	N B/op	22 allocs/op
PASS
ok	command-line-arguments	0.000s
```

```notes
13 = "O laço do Go 1.24."
```

## armadilha_laco_test.go

{{quiz:c1-trap-1}}

# Comparando com benchstat

- Uma rodada não prova nada.
- `-count` repete.
- `benchstat` diz se é ruído.

## ideia.md

```md
# Comparando com benchstat
- O mesmo código dá tempos diferentes a cada rodada: a máquina faz outras coisas.
- Rode várias vezes com `-count 10`, antes e depois da mudança, e compare com `benchstat`.
- Ele mostra a mediana, a variação e um `p`. Um `~` com `p` alto quer dizer que a diferença pode ser ruído.
- As contagens de alocação costumam vir com variação zero.
- O CI do Lambdaria faz algo parecido com o tamanho do `.wasm`: mede e publica a cada mudança.
```

## junta2_test.go

```go
package x

import (
	"strconv"
	"testing"
)

var codigos = []int{101, 202, 303, 404, 505, 606, 707, 808}

var saida string

func BenchmarkJuntar(b *testing.B) {
	for b.Loop() {
		buf := make([]byte, 0, 64)
		for _, c := range codigos {
			buf = strconv.AppendInt(buf, int64(c), 10)
			buf = append(buf, ';')
		}
		saida = string(buf)
	}
}
```

```output
goos: linux
goarch: amd64
cpu: N
BenchmarkJuntar	1000	N ns/op	N B/op	1 allocs/op
PASS
ok	command-line-arguments	0.000s
```

```notes
16 = "Escreve o número direto no buffer."
```

## comparar.sh

```bash
# Transcrição: usa o benchstat, instalado aqui
set -e
go install golang.org/x/perf/cmd/benchstat@latest
go test -run '^$' -bench . -benchmem -count 10 junta_test.go >antes.txt
go test -run '^$' -bench . -benchmem -count 10 junta2_test.go >depois.txt
"$(go env GOPATH)/bin/benchstat" -filter ".unit:allocs/op" antes.txt depois.txt
```

```output
goos: linux
goarch: arm64
          │  antes.txt  │             depois.txt             │
          │  allocs/op  │ allocs/op   vs base                │
Juntar-14   22.000 ± 0%   1.000 ± 0%  -95.45% (p=0.000 n=10)
```

## incidente_uma_rodada.log

{{quiz:c2-incident-1}}

# Lendo o pprof

- O perfil diz onde.
- `flat` e `cum`.
- Não exponha em público.

## ideia.md

```md
# Lendo o pprof
- `go test` grava perfis com `-cpuprofile` e `-memprofile`; `go tool pprof -top` os lista.
- `flat` é o custo da própria função; `cum` inclui o que ela chama.
- Num serviço, o import `_ "net/http/pprof"` registra `/debug/pprof/` no mux padrão.
- Os perfis mostram nomes internos, caminhos de arquivos, a linha de comando e como o programa aloca: use um mux próprio na porta pública e sirva o pprof em outra, só para a equipe.
```

## perfil_test.go

```go
package x

import (
	"strings"
	"testing"
)

var linhas []string

//go:noinline
func cabecalho(n int) string {
	return strings.Repeat("ab", n)
}

//go:noinline
func corpo(n int) string {
	return strings.Repeat("cd", n)
}

func TestRelatorio(t *testing.T) {
	linhas = make([]string, 0, 100)
	for range 10 {
		linhas = append(linhas, cabecalho(40))
	}
	for range 90 {
		linhas = append(linhas, corpo(40))
	}
}
```

```output
=== RUN   TestRelatorio
--- PASS: TestRelatorio (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
25 = "Nove de cada dez linhas vêm de corpo."
```

## perfil.sh

```bash
# Transcrição: grava um perfil de memória e lê com o pprof
set -eo pipefail
go test -o perfil.test -memprofile memoria.prof -memprofilerate=1 perfil_test.go >/dev/null
go tool pprof -sample_index=alloc_objects -top -show='corpo|cabecalho' perfil.test memoria.prof |
	awk '/command-line-arguments/ {print $1, $NF}'
```

```output
90 command-line-arguments.corpo
10 command-line-arguments.cabecalho
```

## rotas.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
	_ "net/http/pprof"
)

func estado(h http.Handler) int {
	w := httptest.NewRecorder()
	h.ServeHTTP(w, httptest.NewRequest("GET", "/debug/pprof/", nil))
	return w.Code
}

func main() {
	proprio := http.NewServeMux()
	fmt.Println("mux padrao:", estado(http.DefaultServeMux))
	fmt.Println("mux proprio:", estado(proprio))
}
```

```output
mux padrao: 200
mux proprio: 404
```

```notes
19 = "O mux vazio não conhece o pprof."
```

## incidente_acesso.log

{{quiz:c3-incident-1}}

# Ganhos de complexidade

- Conte o trabalho.
- Mapa em vez de busca.
- `Builder` em vez de `+=`.

## ideia.md

```md
# Ganhos de complexidade
- Os maiores ganhos vêm de fazer menos trabalho, não de ajustes pequenos.
- `s += x` num laço cria uma string nova a cada volta. `strings.Builder` com `Grow` escreve num buffer só.
- Procurar numa fatia a cada item faz o total crescer com o quadrado: dobre os dados e o trabalho quadruplica.
- Um mapa acha a chave sem percorrer o resto.
```

## juncao_test.go

```go
package x

import (
	"strings"
	"testing"
)

var saida string

func TestJuncao(t *testing.T) {
	nomes := strings.Fields("ana bia caio duda eva fabio gil hugo iris joao")
	somando := testing.AllocsPerRun(100, func() {
		s := ""
		for _, n := range nomes {
			s += n
		}
		saida = s
	})
	comBuilder := testing.AllocsPerRun(100, func() {
		var b strings.Builder
		b.Grow(64)
		for _, n := range nomes {
			b.WriteString(n)
		}
		saida = b.String()
	})
	t.Log("com +=:", somando)
	t.Log("com Builder:", comBuilder)
}
```

```output
=== RUN   TestJuncao
    juncao_test.go:27: com +=: 9
    juncao_test.go:28: com Builder: 1
--- PASS: TestJuncao (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
21 = "Um buffer do tamanho certo."
```

## busca.go

```go
package main

import "fmt"

func main() {
	ids := make([]int, 1000)
	indice := map[int]bool{}
	for i := range ids {
		ids[i] = i
		indice[i] = true
	}
	comparacoes, consultas := 0, 0
	for alvo := range 1000 {
		for _, v := range ids {
			comparacoes++
			if v == alvo {
				break
			}
		}
		if indice[alvo] {
			consultas++
		}
	}
	fmt.Println("comparacoes na fatia:", comparacoes)
	fmt.Println("consultas ao mapa:", consultas)
}
```

```output
comparacoes na fatia: 500500
consultas ao mapa: 1000
```

```notes
15 = "Cada comparação é contada."
```

## incidente_quadratico.log

{{quiz:c4-incident-1}}

# Extra: mais perfis

- Goroutine e bloqueio.
- PGO usa o perfil.
- Cada pergunta, um perfil.

## ideia.md

```md
# Extra: mais perfis
- O perfil `goroutine` mostra quantas goroutines existem e onde estão paradas.
- O perfil `block` mostra esperas em canais e travas; ligue-o com `runtime.SetBlockProfileRate`.
- Na PGO, um perfil de CPU de produção vira `default.pgo` no pacote principal, e o `go build` o usa.
```

## perfis.go

```go
package main

import (
	"fmt"
	"runtime/pprof"
	"sync"
)

func main() {
	parar := make(chan struct{})
	var prontas sync.WaitGroup
	for range 5 {
		prontas.Add(1)
		go func() {
			prontas.Done()
			<-parar
		}()
	}
	prontas.Wait()
	fmt.Println("goroutines no perfil:", pprof.Lookup("goroutine").Count())
}
```

```output
goroutines no perfil: 6
```

```notes
20 = "Cinco paradas e a principal."
```
