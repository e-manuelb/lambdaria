+++
title = "Testes: o básico"
npc = "Mestra Benta Prova"
hello = [
  "Na minha oficina nada está pronto antes de ser provado, e provado de novo amanhã.",
  "Teste que não pode falhar é enfeite. Me mostre um que pode.",
]
after = "Prova aceita. Você escreve um teste, o faz crescer em tabela, mantém o relatório honesto e transforma documentação em verificação."

[techniques.compare-got-with-an-independent-want]
name = "Comparar com um `esperado` independente"
desc = "Escreva o valor esperado à mão. Um `esperado` calculado pelo código testado concorda com todo bug dele."

[techniques.run-every-case-as-a-subtest]
name = "Um subteste por caso"
desc = "Envolva cada linha da tabela em `t.Run` com um nome, e a falha diz qual caso quebrou e `-run` o repete."

[techniques.mark-helpers-with-t-helper]
name = "Marcar auxiliares com `t.Helper`"
desc = "Chame `t.Helper` no começo de uma função de checagem: a falha aponta a linha do teste que a chamou."
+++

# O primeiro teste

- Arquivos terminam em `_test.go`.
- `Errorf` avisa e segue.
- `Fatalf` encerra o teste.

## ideia.md

```md
# O primeiro teste
- Um teste fica num arquivo terminado em `_test.go`, numa função `TestXxx(t *testing.T)`.
- `go test` os encontra e executa; `-v` lista um a um.
- `t.Errorf` registra uma falha e o teste continua.
- `t.Fatalf` registra e para esse teste: use quando o resto não faz sentido.
- Diga o que veio e o que você esperava.
- Veja a documentação do Go, "Add a test".
- Compare os testes Rust do Lambdaria em `crates/content/tests/`, com `#[test]` e `assert_eq!`.
```

```panel
kind = "table"
title = "O que cada chamada faz"
header = [
  "Chamada",
  "Marca falha",
  "Para o teste",
]
rows = [
  ["t.Log", "não", "não"],
  ["t.Error, t.Errorf", "sim", "não"],
  ["t.Fatal, t.Fatalf", "sim", "sim"],
  ["t.Skip, t.Skipf", "não, marca como pulado", "sim"],
]
caption = "Chame `Fatal` e `Skip` só da goroutine que roda o teste."
```

## preco_test.go

```go
package main

import "testing"

func total(centavos, qtd int) int {
	return centavos * qtd
}

func TestTotal(t *testing.T) {
	obtido := total(250, 3)
	esperado := 750
	if obtido != esperado {
		t.Errorf("total = %d, esperava %d", obtido, esperado)
	}
}
```

```output
=== RUN   TestTotal
--- PASS: TestTotal (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
11 = "Calculado à mão, não por `total`."
```

## relatorio_test.go

```go
package main

import "testing"

func TestRelatorio(t *testing.T) {
	linhas := []string{"a"}
	t.Errorf("falta o título")
	if len(linhas) < 2 {
		t.Fatalf("veio %d linha", len(linhas))
	}
	t.Log("conferindo a linha 2:", linhas[1])
}
```

```output
=== RUN   TestRelatorio
    relatorio_test.go:7: falta o título
    relatorio_test.go:9: veio 1 linha
--- FAIL: TestRelatorio (0.00s)
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
7 = "Registrada, e a execução continua."
9 = "Nada abaixo roda, e `linhas[1]` nunca é lido."
```

## incidente_verde.log

{{quiz:c1-incident-1}}

# Tabelas e subtestes

- Um slice guarda os casos.
- `t.Run` nomeia cada um.
- `-run` escolhe pelo nome.

## ideia.md

```md
# Tabelas e subtestes
- Um teste orientado a tabela é um slice de casos e um laço com a checagem.
- `t.Run(nome, func(t *testing.T) {...})` faz de cada caso um subteste com resultado próprio.
- Um caso que falha não para os outros.
- `-run` recebe um padrão, e `/` separa teste de subteste; espaços nos nomes viram `_`.
- Veja o post "Using Subtests and Sub-benchmarks".
- Nomes dentro de um teste devem ser únicos; o `go test` numera o repetido.
```

```panel
kind = "flow"
title = "Como um teste vira tabela"
steps = [
  "uma conferência, escrita à mão",
  "um segundo caso a copia",
  "os valores vão para um slice",
  "laço, e cada linha ganha nome com `t.Run`",
  "um defeito novo vira mais uma linha",
]
```

## frete_test.go

```go
package main

import "testing"

func frete(total int) int {
	if total >= 100 {
		return 0
	}
	return 15
}

func TestFrete(t *testing.T) {
	casos := []struct {
		nome            string
		total, esperado int
	}{
		{"pedido pequeno", 20, 15},
		{"grátis no limite", 100, 0},
		{"grátis acima", 500, 0},
	}
	for _, c := range casos {
		t.Run(c.nome, func(t *testing.T) {
			if obtido := frete(c.total); obtido != c.esperado {
				t.Errorf("frete(%d) = %d", c.total, obtido)
			}
		})
	}
}
```

```output
=== RUN   TestFrete
=== RUN   TestFrete/grátis_no_limite
--- PASS: TestFrete (0.00s)
    --- PASS: TestFrete/grátis_no_limite (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
22 = "O nome aparece no relatório."
18 = "O valor de fronteira merece uma linha só dele."
```

# Auxiliares e limpeza

- `t.Helper` muda a linha apontada.
- `t.Cleanup` roda no fim.
- `t.Parallel` pausa subtestes.

## ideia.md

```md
# Auxiliares e limpeza
- Uma função que checa por você deve chamar `t.Helper()` no começo: o relatório mostra a linha de quem chamou.
- `t.Cleanup(f)` roda `f` quando o teste e todos os subtestes terminam, a última registrada primeiro.
- `t.TempDir()` dá uma pasta que é apagada depois.
- `t.Parallel()` pausa o subteste até a função pai retornar, então um `defer` no pai roda cedo demais para ele.
- Desde o Go 1.22 cada volta do laço tem sua variável; uma linha `go` abaixo disso no `go.mod` mantém o compartilhamento antigo.
- `t.Setenv` define uma variável e a restaura depois; não pode ser usado em teste paralelo.
```

## auxiliar_test.go

```go
package main

import "testing"

func igual(t *testing.T, obtido, esperado int) {
	t.Helper()
	if obtido != esperado {
		t.Errorf("veio %d, esperava %d", obtido, esperado)
	}
}

func TestDobro(t *testing.T) {
	igual(t, 2*2, 4)
	igual(t, 2*3, 7)
}
```

```output
--- FAIL: TestDobro (0.00s)
    auxiliar_test.go:14: veio 6, esperava 7
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
6 = "Sem esta chamada, a linha do `t.Errorf` levaria a culpa."
14 = "A linha do relatório."
```

## limpeza_test.go

```go
package main

import (
	"fmt"
	"testing"
)

func TestEstoque(t *testing.T) {
	defer fmt.Println("defer: pai retorna")
	t.Cleanup(func() { fmt.Println("cleanup: tudo feito") })

	t.Run("ler", func(t *testing.T) {
		t.Parallel()
		fmt.Println("ler: rodando")
	})
}
```

```output
=== RUN   TestEstoque
=== RUN   TestEstoque/ler
=== PAUSE TestEstoque/ler
defer: pai retorna
=== CONT  TestEstoque/ler
ler: rodando
cleanup: tudo feito
--- PASS: TestEstoque (0.00s)
    --- PASS: TestEstoque/ler (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
9 = "Roda antes do subteste paralelo."
10 = "Roda depois dele."
```

## ambiente_test.go

```go
package main

import (
	"os"
	"path/filepath"
	"testing"
)

func caminhoDaConfig() string {
	return filepath.Join(os.Getenv("LOJA_HOME"), "loja.conf")
}

func TestCaminhoDaConfig(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("LOJA_HOME", dir)

	if err := os.WriteFile(caminhoDaConfig(), []byte("aberta=true"), 0o600); err != nil {
		t.Fatal(err)
	}
	dados, err := os.ReadFile(filepath.Join(dir, "loja.conf"))
	if err != nil {
		t.Fatal(err)
	}
	t.Log(string(dados))
}
```

```output
=== RUN   TestCaminhoDaConfig
    ambiente_test.go:24: aberta=true
--- PASS: TestCaminhoDaConfig (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
14 = "Uma pasta nova e vazia, removida depois do teste."
15 = "O valor antigo volta depois."
```

## armadilha_auxiliar_test.go

{{quiz:c3-trap-1}}

## incidente_laco.log

{{quiz:c3-incident-1}}

# Exemplos testáveis

- `ExampleXxx` é documentação.
- `// Output:` é conferido.
- Sem comentário, não roda.

## ideia.md

```md
# Exemplos testáveis
- Uma função `ExampleXxx` num arquivo de teste mostra como usar algo, e aparece na documentação.
- Um comentário `// Output:` no fim é comparado com o que ela imprime: se o código muda, o exemplo falha.
- `// Unordered output:` ignora a ordem das linhas.
- Sem um desses comentários ela é compilada e nunca executada.
- Veja o post "Testable Examples in Go".
```

```panel
kind = "table"
title = "O que o nome documenta"
header = [
  "Nome da função",
  "Aparece em",
]
rows = [
  ["Example", "o pacote"],
  ["ExampleF", "a função F"],
  ["ExampleT", "o tipo T"],
  ["ExampleT_M", "o método M de T"],
  ["ExampleF_segundo", "F, um segundo exemplo"],
]
caption = "O sufixo de um segundo exemplo começa com letra minúscula."
```

## iniciais_test.go

```go
package main

import (
	"fmt"
	"strings"
	"testing"
)

func iniciais(nome string) string {
	var b strings.Builder
	for _, p := range strings.Fields(nome) {
		b.WriteString(p[:1])
	}
	return b.String()
}

func TestVazio(t *testing.T) {
	if obtido := iniciais(""); obtido != "" {
		t.Errorf("veio %q", obtido)
	}
}

func Example() {
	fmt.Println(iniciais("Ana Maria Luz"))
	// Output: AML
}
```

```output
=== RUN   TestVazio
--- PASS: TestVazio (0.00s)
=== RUN   Example
--- PASS: Example (0.00s)
PASS
ok	command-line-arguments	0.000s
```

```notes
25 = "A impressão esperada."
```

## defasado_test.go

```go
package main

import (
	"fmt"
	"strings"
)

func Example() {
	fmt.Println(strings.ToUpper("go"))
	// Output: Go
}
```

```output
--- FAIL: Example (0.00s)
got:
GO
want:
Go
FAIL
FAIL	command-line-arguments	0.000s
FAIL
```

```notes
10 = "Defasado de propósito: o relatório mostra os dois."
```

## incidente_exemplo.log

{{quiz:c4-incident-1}}

# Extra: cobertura e TestMain

- `-cover` conta o que rodou.
- Coberto não é conferido.
- `TestMain` envolve a execução.

## ideia.md

```md
# Extra: cobertura e TestMain
- `go test -cover` mostra a fração das instruções que os testes executaram.
- Uma linha pode rodar sem nenhuma checagem olhar o resultado: leia a cobertura como mapa do que nunca foi tentado.
- Uma função `TestMain(m *testing.M)` assume o comando: preparar, chamar `m.Run()`, desmontar.
- A maioria dos pacotes não precisa: prefira `t.Cleanup`.
- Veja o post "The cover story".
```

## cobertura.sh

```bash
go test -cover ./...
go test -coverprofile=c.out ./...
go tool cover -html=c.out
```

```notes
3 = "Abre uma página com as linhas nunca executadas."
```

## cobertura_saida.txt

```text
$ go test -coverprofile=c.out ./...
ok  	example.com/loja	0.181s	coverage: 66.7% of statements
$ go tool cover -func=c.out
example.com/loja/taxa.go:3:	Taxa		66.7%
total:				(statements)	66.7%
```

```notes
5 = "Um dos caminhos de `Taxa` nunca rodou."
```

## principal_test.go

```go
package main

import (
	"fmt"
	"testing"
)

func TestMain(m *testing.M) {
	fmt.Println("sobe o banco falso")
	m.Run()
	fmt.Println("derruba o banco falso")
}

func TestSaldo(t *testing.T) {
	t.Log("um teste no meio")
}
```

```output
sobe o banco falso
=== RUN   TestSaldo
    principal_test.go:15: um teste no meio
--- PASS: TestSaldo (0.00s)
PASS
derruba o banco falso
ok	command-line-arguments	0.000s
```

```notes
10 = "Todos os testes acontecem dentro desta chamada."
```
