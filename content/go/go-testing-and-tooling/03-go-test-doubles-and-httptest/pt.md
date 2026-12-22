+++
title = "Dublês de teste e httptest"
npc = "Mestre Anselmo Dublê"
hello = [
  "O ator de verdade é caro, lento e às vezes não aparece. No ensaio, quem sobe ao palco sou eu.",
  "Me dê um papel pequeno e eu faço bem. Me dê quarenta métodos e eu peço demissão.",
]
after = "Ensaio encerrado. Você troca dependências por dublês, testa HTTP dos dois lados e faz o tempo correr como quiser."

[techniques.fake-the-dependency-behind-a-small-interface]
name = "Dublê atrás de uma interface pequena"
desc = "Peça uma interface só com os métodos que você chama e escreva uma struct que registra as chamadas e falha quando mandada."

[techniques.test-timeouts-on-synctest-fake-time]
name = "Testar prazos em tempo falso"
desc = "Dentro de `synctest.Test` o relógio salta quando toda goroutine está bloqueada: um prazo de 30 segundos não custa tempo real."

[techniques.shuffle-and-repeat-to-catch-flaky-tests]
name = "Embaralhar e repetir contra testes instáveis"
desc = "Rode `go test -count=100 -shuffle=on`: dependência de ordem e sorte de tempo aparecem antes de o CI achar."
+++

# Costuras e dublês

- Peça uma interface pequena.
- O dublê é Go comum.
- Ele registra e falha.

## ideia.md

```md
# Costuras e dublês
- Uma costura é um ponto onde o teste troca uma dependência real. Em Go costuma ser uma interface.
- Declare-a onde ela é usada, só com os métodos que você chama.
- Um dublê escrito à mão é uma struct com esses métodos: registra o que recebeu e devolve o que o teste escolheu.
- Não é preciso biblioteca de mocks.
- Teste também a falha: o dublê pode devolver um erro quando mandado.
- Compare `crates/server/src/clock.rs` e `receipt.rs` do Lambdaria.
```

```panel
kind = "table"
title = "Tipos de dublê"
header = [
  "Nome",
  "O que faz",
]
rows = [
  ["stub", "devolve uma resposta fixa"],
  ["spy", "também grava como foi chamado"],
  ["fake", "uma versão pequena que funciona, como um map no lugar do banco"],
  ["mock", "recebe de antemão as chamadas que deve esperar"],
]
caption = "Em Go, uma struct curta costuma cobrir os três primeiros."
```

## boasvindas_test.go

```go
package main

import (
	"errors"
	"testing"
)

type Correio interface {
	Enviar(para string) error
}

func BoasVindas(c Correio, pessoa string) bool {
	return c.Enviar(pessoa) == nil
}

type correioFalso struct {
	enviados []string
	err      error
}

func (f *correioFalso) Enviar(para string) error {
	f.enviados = append(f.enviados, para)
	return f.err
}

func TestBoasVindas(t *testing.T) {
	ok := &correioFalso{}
	fora := &correioFalso{err: errors.New("smtp fora do ar")}
	if !BoasVindas(ok, "ana") || BoasVindas(fora, "bia") {
		t.Fatal("resultado errado")
	}
	t.Log(ok.enviados, fora.enviados)
}
```

```output
=== RUN   TestBoasVindas
    boasvindas_test.go:32: [ana] [bia]
--- PASS: TestBoasVindas (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
8 = "Um método: é tudo que `BoasVindas` precisa."
18 = "O teste decide o que dá errado."
```

## incidente_duble.log

{{quiz:c1-incident-1}}

# HTTP dos dois lados

- O recorder testa handlers.
- O servidor de teste, clientes.
- Feche no final.

## ideia.md

```md
# HTTP dos dois lados
- Para testar um handler, chame-o com `httptest.NewRecorder` e `httptest.NewRequest`.
- Para testar um cliente, suba `httptest.NewServer(handler)` e dê ao cliente a `URL` dele.
- Ele escuta numa porta livre desta máquina: sem serviço real, sem rede.
- `defer srv.Close()` o desliga.
- O handler faz o outro lado: confira o que chegou e responda o que o caso pede.
```

```panel
kind = "flow"
title = "Testando um handler"
steps = [
  "monte a requisição",
  "crie um recorder",
  "chame o handler como qualquer função",
  "leia `rec.Code` e `rec.Body`",
]
```

## estoque_test.go

```go
package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
)

func estoque(base, sku string) (string, int, error) {
	res, err := http.Get(base + "/estoque/" + sku)
	if err != nil {
		return "", 0, err
	}
	defer res.Body.Close()
	b, err := io.ReadAll(res.Body)
	return string(b), res.StatusCode, err
}

func TestEstoque(t *testing.T) {
	h := func(w http.ResponseWriter, r *http.Request) {
		t.Log("recebi", r.Method, r.URL.Path)
		http.Error(w, "sku desconhecido", http.StatusNotFound)
	}
	srv := httptest.NewServer(http.HandlerFunc(h))
	defer srv.Close()

	corpo, codigo, err := estoque(srv.URL, "x1")
	t.Logf("%d %q %v", codigo, corpo, err)
}
```

```output
=== RUN   TestEstoque
    estoque_test.go:22: recebi GET /estoque/x1
    estoque_test.go:29: 404 "sku desconhecido\n" <nil>
--- PASS: TestEstoque (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
10 = "O endereço base é parâmetro, e o teste aponta para outro lugar."
22 = "Prova do que o cliente enviou de fato."
```

## saudacao_test.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
	"testing"
)

func saudar(w http.ResponseWriter, r *http.Request) {
	nome := r.URL.Query().Get("nome")
	if nome == "" {
		http.Error(w, "falta o nome", http.StatusBadRequest)
		return
	}
	fmt.Fprintf(w, "olá, %s", nome)
}

func TestSaudar(t *testing.T) {
	for _, alvo := range []string{"/?nome=ana", "/"} {
		rec := httptest.NewRecorder()
		saudar(rec, httptest.NewRequest("GET", alvo, nil))
		t.Logf("%s -> %d %q", alvo, rec.Code, rec.Body.String())
	}
}
```

```output
=== RUN   TestSaudar
    saudacao_test.go:23: /?nome=ana -> 200 "olá, ana"
    saudacao_test.go:23: / -> 400 "falta o nome\n"
--- PASS: TestSaudar (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
21 = "Guarda a resposta na memória."
22 = "Sem servidor e sem porta."
```

# Tempo falso

- A bolha tem relógio.
- Ele salta quando tudo bloqueia.
- Esperar não custa.

## ideia.md

```md
# Tempo falso
- `synctest.Test(t, f)` roda `f` numa bolha com relógio falso que começa em 2000-01-01.
- O relógio só salta quando toda goroutine da bolha está bloqueada: uma espera longa é instantânea.
- `synctest.Wait` retorna quando as outras goroutines estão bloqueadas: aí é seguro checar.
- `synctest.Sleep` (Go 1.27) dorme e depois espera.
- Leituras de rede real não contam como bloqueio. `httptest.NewTestServer` (Go 1.27) usa uma rede em memória que funciona na bolha.
```

```panel
kind = "table"
title = "Esperar em um teste"
header = [
  "Jeito",
  "Custo",
]
rows = [
  ["time.Sleep real", "lento, e ainda é um chute"],
  ["consultar até um prazo", "funciona fora da bolha, gasta tempo real"],
  ["esperar num canal", "exato, exige que o código avise"],
  ["bolha do synctest", "exato e instantâneo para esperas no processo"],
]
```

## reserva_test.go

```go
package main

import (
	"context"
	"testing"
	"testing/synctest"
	"time"
)

func TestReserva(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		inicio := time.Now()
		ctx, cancel := context.WithTimeout(t.Context(), 30*time.Second)
		defer cancel()

		synctest.Sleep(29 * time.Second)
		t.Log(time.Since(inicio), ctx.Err())

		<-ctx.Done()
		t.Log(time.Since(inicio), ctx.Err())
	})
}
```

```output
=== RUN   TestReserva
    reserva_test.go:17: 29s <nil>
    reserva_test.go:20: 30s context deadline exceeded
--- PASS: TestReserva (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
16 = "Um pouco antes do prazo: ainda vivo."
19 = "O relógio salta o último segundo."
```

## eco_test.go

```go
package main

import (
	"io"
	"net/http"
	"net/http/httptest"
	"testing"
	"testing/synctest"
	"time"
)

func TestEcoLento(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		h := func(w http.ResponseWriter, r *http.Request) {
			time.Sleep(time.Hour)
			io.WriteString(w, "eco")
		}
		srv := httptest.NewTestServer(t, http.HandlerFunc(h))

		inicio := time.Now()
		res, err := srv.Client().Get("http://eco.test/")
		if err != nil {
			t.Fatal(err)
		}
		defer res.Body.Close()
		t.Log(res.StatusCode, time.Since(inicio))
	})
}
```

```output
=== RUN   TestEcoLento
    eco_test.go:26: 200 1h0m0s
--- PASS: TestEcoLento (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
18 = "Em memória, e fechado quando o teste termina."
15 = "Uma hora de tempo falso."
```

## armadilha_espera_test.go

{{quiz:c3-trap-1}}

## incidente_lento.log

{{quiz:c3-incident-1}}

# Golden files e relógios

- O esperado num arquivo.
- Reescreva de propósito.
- Passe o relógio.

## ideia.md

```md
# Golden files e relógios
- Um golden file guarda uma saída esperada grande. O teste compara a real com ela.
- Ele só é reescrito de propósito, muitas vezes com uma flag, e o diff é revisado como código.
- No teste, escreva arquivos temporários em `t.TempDir()`.
- Onde a bolha não serve, passe o relógio: um campo ou parâmetro `agora func() time.Time`.
- Aí o teste fixa a data e o resultado nunca muda.
```

## golden_test.go

```go
package main

import (
	"os"
	"path/filepath"
	"testing"
)

func recibo(item string) string {
	return "== loja ==\n" + item + "\nvolte sempre\n"
}

func TestRecibo(t *testing.T) {
	golden := filepath.Join(t.TempDir(), "recibo.golden")
	if err := os.WriteFile(golden, []byte("== loja ==\nchá\nvolte sempre\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	esperado, err := os.ReadFile(golden)
	if err != nil {
		t.Fatal(err)
	}
	if obtido := recibo("bolo"); obtido != string(esperado) {
		t.Errorf("veio:\n%sesperava:\n%s", obtido, esperado)
	}
}
```

```output
=== RUN   TestRecibo
    golden_test.go:23: veio:
        == loja ==
        bolo
        volte sempre
        esperava:
        == loja ==
        chá
        volte sempre
--- FAIL: TestRecibo (0.00s)
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
14 = "Num projeto real o arquivo fica em `testdata/`."
22 = "Difere de propósito, para mostrar o relatório."
```

## prazo_test.go

```go
package main

import (
	"testing"
	"time"
)

type Acervo struct {
	agora func() time.Time
}

func (a Acervo) Prazo() string {
	return a.agora().AddDate(0, 0, 14).Format(time.DateOnly)
}

func TestPrazo(t *testing.T) {
	a := Acervo{agora: func() time.Time {
		return time.Date(2027, 2, 20, 9, 0, 0, 0, time.UTC)
	}}
	t.Log(a.Prazo())
}
```

```output
=== RUN   TestPrazo
    prazo_test.go:20: 2027-03-06
--- PASS: TestPrazo (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
9 = "Em produção recebe `time.Now`."
```

# Extra: testes instáveis

- Instável: às vezes falha.
- Repita e embaralhe.
- Tire a sorte do caminho.

## ideia.md

```md
# Extra: testes instáveis
- Um teste instável (flaky) passa e falha com o mesmo código.
- Causas comuns: sleeps reais, estado compartilhado entre testes e ordem de iteração de map.
- `-count=100` repete os testes e ignora o cache; `-shuffle=on` os roda em ordem aleatória e imprime a semente.
- Devolva a semente, como em `-shuffle=1234`, para repetir a ordem que falhou.
- Trate a causa: ordene antes de comparar, dê a cada teste o seu estado.
```

```panel
kind = "table"
title = "De onde vem o teste instável"
header = [
  "Causa",
  "Remédio",
]
rows = [
  ["relógio real", "injete, ou use uma bolha"],
  ["porta fixa", "deixe o httptest escolher"],
  ["pasta compartilhada", "uma pasta por teste"],
  ["valores aleatórios", "fixe a semente ou imprima"],
  ["resultados sem ordem", "ordene antes de comparar"],
]
```

## chaves_test.go

```go
package main

import (
	"maps"
	"slices"
	"testing"
)

func TestChaves(t *testing.T) {
	precos := map[string]int{"café": 4, "bolo": 9, "doce": 6}
	obtido := slices.Sorted(maps.Keys(precos))
	esperado := []string{"bolo", "café", "doce"}
	if !slices.Equal(obtido, esperado) {
		t.Fatalf("veio %v", obtido)
	}
	t.Log(obtido)
}
```

```output
=== RUN   TestChaves
    chaves_test.go:16: [bolo café doce]
--- PASS: TestChaves (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
11 = "Sem ordenar, a ordem muda entre execuções."
```

## shuffle.txt

```text
$ go test -shuffle=on -count=1
-test.shuffle 1797924239211495000
PASS
ok  	example.com/loja	0.268s
```

```notes
2 = "A semente: guarde quando falhar."
```

## incidente_ordem.log

{{quiz:c5-incident-1}}
