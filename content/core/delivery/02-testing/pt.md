+++
title = "Unidade, integração e funcionais"
npc = "Seu Brasa"
hello = [
  "Solda boa eu testo na bancada antes de ir para o navio.",
  "Mas tem defeito que só aparece com o casco na água.",
]
after = "Bancada para a solda, doca para o encaixe. Cada teste no seu lugar."

[techniques.real-database]
name = "Banco real no teste"
desc = "SQL nativo e migration testados no PostgreSQL de produção, não num substituto em memória (H2, SQLite)."

[techniques.flush-in-test]
name = "Flush antes do assert"
desc = "Em teste transacional, chame flush para o INSERT chegar ao banco; sem isso, a constraint nunca é exercitada."

[techniques.await-condition]
name = "Esperar a condição, não dormir"
desc = "Para algo assíncrono, espere a condição com timeout (Awaitility no Java) no lugar de uma pausa fixa (Thread.sleep, time.sleep)."
+++

# O teste mais barato que pega o bug

- Unidade prova a regra, integração prova o encaixe com framework e banco, ponta a ponta prova o fluxo de fora.
- Subindo a pirâmide o teste pega mais tipos de bug, mas fica mais lento e só aponta o sintoma.
- Pergunto qual o teste mais barato que pegaria este bug.
- Configuração de produção nenhum teste pega: quem pega é o smoke test depois do deploy e o alerta.

## ideia.md

```md
# Freio na bancada, carro na pista
- **Unidade**: uma classe, sem framework, dublês nas bordas.
- **Fatia** (no Spring, `@WebMvcTest` ou `@DataJpaTest`): uma camada.
- **Integração** (banco real; no Spring, `@SpringBootTest`): o encaixe de tudo.
- **Ponta a ponta**: app no ar, chamada por **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto).
Pergunte: **qual o teste mais barato que pegaria este bug?**
```

```notes
5 = "Quando falha, diz o sintoma (veio 15.0, esperado 42.0), não a linha."
6 = "É proporção, não lei: serviço com pouca regra e muita integração pode ter mais testes no meio."
```

```panel
kind = "table"
title = "Quem pega cada bug primeiro"
caption = "Medido na página, em Java: unidade ~0,01 s; app inteira (contexto, no Spring) ~1 s + contêiner ~0,7 s."
header = ["Bug", "Camada mais barata", "Por quê"]
rows = [
  ["Frete do Norte com a tabela do Sul", "unidade", "é regra pura"],
  ["Campo `valorTotal` virou `total` no **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript)", "teste da camada web", "só quem passa pelo serializador (Jackson, Pydantic) vê o JSON"],
  ["Estorno aceita chamada sem token", "teste da camada web com segurança", "o filtro é da camada web"],
  ["Query nativa `ON CONFLICT` sem índice único", "integração com PostgreSQL", "o motor real recusa"],
  ["Spring: auditoria `REQUIRES_NEW` perdida por self-invocation", "integração", "com mock não há proxy"],
  ["URL do gateway errada só na config de produção (`application-prod.yml`, `.env`)", "nenhuma", "smoke test depois do deploy"],
]
```

## incidente-sexta.log

{{quiz:c1-incident-1}}

# Unidade: dublê na borda, assert no resultado

- Unidade é arrange, act, assert, sem subir o framework; cada teste de uma classe ganha instância nova.
- Stub devolve resposta pronta, mock também grava as chamadas, fake é uma implementação leve que funciona.
- Dublê sem roteiro devolve um padrão não combinado (null, 0 ou false no Mockito; outro Mock no Python), e o erro aparece longe da causa.
- Mocko nas bordas e confiro resultado e estado; conferir chamada interna quebra em toda refatoração.

## ideia.md

```md
# O dublê cai do jeito combinado
- Teste de unidade: arrange (monta), act (executa), assert (confere).
- JUnit 5 (ordem não garantida) e pytest: instância nova por método.
- Mockito: `when/thenReturn`, `verify`. `unittest.mock`: `return_value`, `assert_called_once_with`. Sem roteiro, valor padrão.
- Mock nas bordas (gateway, fila, e-mail); assert em resultado e estado.
- Não mocke o que não é seu: envolva a biblioteca numa interface sua e prove o adaptador com integração.
```

```notes
3 = "Por isso um campo comum nunca vaza entre testes; o que é da classe vaza (`static` no Java), e globais de módulo no Python também: aí a ordem importa."
```

```panel
kind = "table"
title = "Três dublês"
caption = "Estado contra comportamento: Fowler, \"Mocks Aren't Stubs\"."
header = ["Dublê", "O que faz", "O teste confere"]
rows = [
  ["Stub", "devolve resposta pronta", "o resultado"],
  ["Mock", "devolve resposta e grava as chamadas", "as chamadas feitas (`verify`, `assert_called_…`)"],
  ["Fake", "implementação leve que funciona (repositório em memória: um `HashMap`, um `dict`)", "o estado final"],
]
```

## Bancada.java

```java
import java.util.*;

public class Bancada {
    interface Gateway { String autorizar(long c); }

    record Cobranca(Gateway g) {
        String cobrar(long c) {
            if (c <= 0) throw new
                IllegalArgumentException("valor <= 0");
            return g.autorizar(c);
        }
    }
    // dublê: devolve o combinado; senão, null
    static Gateway dubla(Map<Long, String> m) {
        return c -> m.get(c);
    }
    static void igual(Object esperado, Object v) {
        if (!Objects.equals(esperado, v))
            throw new AssertionError("esperado "
                + esperado + ", veio " + v);
    }
    static void teste(String nome, Runnable r) {
        try {
            r.run();
            System.out.println("ok    " + nome);
        } catch (AssertionError e) {
            System.out.println("FALHA " + nome
                + ": " + e.getMessage());
        }
    }

    public static void main(String[] a) {
        // arrange, act, assert; cenário próprio
        teste("autoriza 1990", () -> {
            var g = dubla(Map.of(1990L, "AUT-7"));
            var s = new Cobranca(g);
            igual("AUT-7", s.cobrar(1990));
        });
        teste("roteiro esquecido", () -> {
            var s = new Cobranca(dubla(Map.of()));
            igual("AUT-1", s.cobrar(500));
        });
    }
}
```

```output
ok    autoriza 1990
FALHA roteiro esquecido: esperado AUT-1, veio null
```

```notes
15 = "É o que o Mockito faz sem when(...): devolve null, 0, false ou coleção vazia."
39 = "O dublê devolveu null e o service repassou: o erro só aparece no assert. Com MockitoExtension (modo estrito), stub nunca usado reprova o teste: UnnecessaryStubbingException."
```

```kotlin name=BancadaTest.kt
import kotlin.test.Test
import kotlin.test.assertEquals

fun interface Gateway {
    fun autorizar(c: Long): String?
}

class Cobranca(private val g: Gateway) {
    fun cobrar(c: Long): String? {
        require(c > 0) { "valor <= 0" }
        return g.autorizar(c)
    }
}

// dublê: devolve o combinado; senão, null
fun dubla(m: Map<Long, String>) = Gateway { c -> m[c] }

class BancadaTest {
    // arrange, act, assert; cenário próprio
    @Test
    fun `autoriza 1990`() {
        val g = dubla(mapOf(1990L to "AUT-7"))
        val s = Cobranca(g)
        assertEquals("AUT-7", s.cobrar(1990))
    }

    @Test
    fun `roteiro esquecido`() {
        val s = Cobranca(dubla(emptyMap()))
        assertEquals("AUT-1", s.cobrar(500))
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ BancadaTest ✔
│     ├─ autoriza 1990() ✔
│     └─ roteiro esquecido() ✘ expected: <AUT-1> but was: <null>
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:BancadaTest:roteiro esquecido()
    MethodSource [className = 'BancadaTest', methodName = 'roteiro esquecido', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: expected: <AUT-1> but was: <null>
       org.junit.jupiter.api.AssertionFailureBuilder.build(AssertionFailureBuilder.java:151)
       org.junit.jupiter.api.AssertionFailureBuilder.buildAndThrow(AssertionFailureBuilder.java:132)
       org.junit.jupiter.api.AssertEquals.failNotEqual(AssertEquals.java:197)
       org.junit.jupiter.api.AssertEquals.assertEquals(AssertEquals.java:182)
       org.junit.jupiter.api.Assertions.assertEquals(Assertions.java:1156)
       kotlin.test.junit5.JUnit5Asserter.assertEquals(JUnitSupport.kt:32)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals(Assertions.kt:83)
       kotlin.test.AssertionsKt.assertEquals(Unknown Source)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals$default(Assertions.kt:82)
       kotlin.test.AssertionsKt.assertEquals$default(Unknown Source)
       [...]

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         1 tests successful      ]
[         1 tests failed          ]
```

```notes
16 = "É o que o Mockito faz sem when(...): devolve null, 0, false ou coleção vazia."
28 = "O dublê devolveu null e o service repassou: o erro só aparece no assert. Com MockitoExtension (modo estrito), stub nunca usado reprova o teste: UnnecessaryStubbingException."
```

```python name=test_bancada.py
from collections.abc import Callable

Autorizar = Callable[[int], str | None]


def cobrar(autorizar: Autorizar, centavos: int) -> str | None:
    if centavos <= 0:
        raise ValueError("valor <= 0")
    return autorizar(centavos)


def test_autoriza_1990():
    stub = {1990: "AUT-7"}.get  # responde só o que foi combinado
    assert cobrar(stub, 1990) == "AUT-7"


def test_roteiro_esquecido():
    stub = {}.get
    recibo = cobrar(stub, 500)
    assert recibo == "AUT-1"
```

```output
.F                                                                       [100%]
=================================== FAILURES ===================================
____________________________ test_roteiro_esquecido ____________________________

    def test_roteiro_esquecido():
        stub = {}.get
        recibo = cobrar(stub, 500)
>       assert recibo == "AUT-1"
E       AssertionError: assert None == 'AUT-1'

test_bancada.py:20: AssertionError
=========================== short test summary info ============================
FAILED test_bancada.py::test_roteiro_esquecido - AssertionError: assert None ...
1 failed, 1 passed in 0.00s
```

```notes
13 = "Chave que falta dá `None`. `Mock()` daria outro `Mock`; `create_autospec` recusa métodos inexistentes."
20 = "A cobrança repassou o `None`: o erro só aparece no assert."
```

```go name=bancada_test.go
package bancada

import (
	"errors"
	"testing"
)

type gateway interface{ Autorizar(centavos int64) string }

// dublê: devolve o combinado; senão, ""
type duble map[int64]string

func (d duble) Autorizar(centavos int64) string { return d[centavos] }

func cobrar(g gateway, centavos int64) (string, error) {
	if centavos <= 0 {
		return "", errors.New("valor <= 0")
	}
	return g.Autorizar(centavos), nil
}

func TestCobrar(t *testing.T) {
	casos := []struct {
		nome     string
		g        duble
		centavos int64
		quer     string
	}{
		// cada linha monta o próprio cenário
		{"autoriza 1990", duble{1990: "AUT-7"}, 1990, "AUT-7"},
		{"roteiro esquecido", duble{}, 500, "AUT-1"},
	}
	for _, c := range casos {
		t.Run(c.nome, func(t *testing.T) {
			veio, err := cobrar(c.g, c.centavos) // act
			if err != nil || veio != c.quer {    // assert
				t.Errorf("esperado %q, veio %q", c.quer, veio)
			}
		})
	}
}
```

```output
=== RUN   TestCobrar
=== RUN   TestCobrar/autoriza_1990
=== RUN   TestCobrar/roteiro_esquecido
    bancada_test.go:37: esperado "AUT-1", veio ""
--- FAIL: TestCobrar (0.00s)
    --- PASS: TestCobrar/autoriza_1990 (0.00s)
    --- FAIL: TestCobrar/roteiro_esquecido (0.00s)
FAIL
FAIL	command-line-arguments	0.189s
FAIL
```

```notes
1 = "`go test` gera um binário de teste por pacote."
13 = "Chave ausente dá o valor zero: o dublê responde \"\", sem erro."
22 = "Com `TestMain(m)`, este teste só roda se ele chamar `m.Run()`."
31 = "A cobrança repassou o \"\": o erro só aparece no assert, longe do mapa vazio."
```

```typescript name=bancada.test.ts
import { test } from "node:test";
import assert from "node:assert/strict";

type Autorizar = (centavos: number) => string | undefined;

function cobrar(autorizar: Autorizar, centavos: number) {
  if (centavos <= 0) throw new RangeError("valor <= 0");
  return autorizar(centavos);
}

// dublê: responde só o combinado; senão, undefined
const dublado = (combinado: Map<number, string>): Autorizar =>
  (centavos) => combinado.get(centavos);

test("autoriza 1990", () => {
  const duble = dublado(new Map([[1990, "AUT-7"]]));
  assert.equal(cobrar(duble, 1990), "AUT-7");
});

test("roteiro esquecido", () => {
  const recibo = cobrar(dublado(new Map()), 500);
  assert.equal(recibo, "AUT-1");
});
```

```output
✔ autoriza 1990 (0ms)
✖ roteiro esquecido (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 1
ℹ fail 1
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0

✖ failing tests:

test at bancada.test.ts:20:1
✖ roteiro esquecido (0ms)
  AssertionError [ERR_ASSERTION]: Expected values to be strictly equal:
  + actual - expected

  + undefined
  - 'AUT-1'

      at TestContext.<anonymous> (bancada.test.ts:22:10)
      at Test.runInAsyncScope (node:internal/test_runner/test:897:14)
      at Test.run (node:internal/test_runner/test:1447:25)
      at Test.processPendingSubtests (node:internal/test_runner/test:1019:18)
      at Test.postRun (node:internal/test_runner/test:1587:19)
      at Test.run (node:internal/test_runner/test:1512:12)
      at async startSubtestAfterBootstrap (node:internal/test_runner/harness:358:3) {
    generatedMessage: true,
    code: 'ERR_ASSERTION',
    actual: undefined,
    expected: 'AUT-1',
    operator: 'strictEqual',
    diff: 'simple'
  }
```

```notes
13 = "Chave que falta dá `undefined`. Um `t.mock.fn()` sem implementação também devolve `undefined`."
22 = "A cobrança repassou o `undefined`: o erro só aparece no assert."
```

```cpp name=teste_bancada.cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

#include <functional>
#include <map>
#include <stdexcept>
#include <string>

using Gateway = std::function<std::string(long)>;

struct Cobranca {
    Gateway gateway;

    std::string cobrar(long c) const {
        if (c <= 0)
            throw std::invalid_argument("valor <= 0");
        return gateway(c);
    }
};

// duble: devolve o combinado; senao, vazio
Gateway dubla(std::map<long, std::string> m) {
    return [m](long c) mutable { return m[c]; };
}

// arrange, act, assert; cenario proprio
TEST_CASE("autoriza 1990") {
    Cobranca s{dubla({{1990, "AUT-7"}})};
    CHECK(s.cobrar(1990) == "AUT-7");
}

TEST_CASE("roteiro esquecido") {
    Cobranca s{dubla({})};
    CHECK(s.cobrar(500) == "AUT-1");
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
teste_bancada.cpp:32:
TEST CASE:  roteiro esquecido

teste_bancada.cpp:34: ERROR: CHECK( s.cobrar(500) == "AUT-1" ) is NOT correct!
  values: CHECK(  == AUT-1 )

===============================================================================
[doctest] test cases: 2 | 1 passed | 1 failed | 0 skipped
[doctest] assertions: 2 | 1 passed | 1 failed |
[doctest] Status: FAILURE!
```

```notes
23 = "Chave sem roteiro: o `operator[]` do mapa cria e devolve uma string vazia, sem reclamar."
34 = "O dublê devolveu vazio e o service repassou: o erro só aparece no `CHECK`, longe do roteiro que faltou."
```

## incidente-refatoracao.log

{{quiz:c2-incident-1}}

# Integração: banco de verdade, transação de verdade

- Fatia sobe só uma camada: @WebMvcTest prova controller, JSON e segurança; @DataJpaTest prova repositório e migration.
- H2 não é PostgreSQL: ON CONFLICT, JSONB, lock e erro de constraint só se provam no banco de produção, com Testcontainers.
- O Hibernate só manda o SQL no flush ou no commit; chamo flush antes do assert.
- O @Transactional do teste deixa a sessão aberta o método inteiro: o lazy passa no teste e quebra em produção.

## ideia.md

```md
# Ensaio geral no palco de verdade
- `@WebMvcTest` com MockMvc: controller sem abrir porta.
- `@DataJpaTest` com rollback no fim: **JPA** (Jakarta Persistence API, API de Persistência Jakarta).
- `@MockitoBean` troca um bean por mock no contexto (Boot 3.4+, substitui `@MockBean`).
- Testcontainers sobe o mesmo PostgreSQL de produção; `@ServiceConnection` liga o datasource.
H2 é ensaiar na sala.
```

```notes
4 = "Cada combinação diferente de mocks sobe outro contexto: padronize."
```

```panel
kind = "table"
title = "O que o H2 não prova"
caption = "Testcontainers custa segundos por classe; reaproveite o contêiner (static)."
header = ["Recurso", "No H2", "No PostgreSQL"]
rows = [
  ["`ON CONFLICT (chave)`", "recusa a sintaxe mesmo em MODE=PostgreSQL", "exige o índice único da migration"],
  ["JSONB e operadores", "não tem", "tem"],
  ["Lock (`FOR UPDATE SKIP LOCKED`)", "outro comportamento", "o de produção"],
  ["Mensagem e código do erro de constraint", "outros", "os que o código trata"],
]
```

## EscritaAtrasada.java

```java
import java.util.*;

public class EscritaAtrasada {
    static Set<String> banco = new HashSet<>();
    static List<String> fila = new ArrayList<>();

    static void save(String k) { fila.add(k); }

    static void flush() {
        for (var k : fila) {
            if (!banco.add(k)) throw new
                IllegalStateException("duplicate key "
                + "value violates unique constraint");
        }
        fila.clear();
    }
    static void rollback() { fila.clear(); }

    public static void main(String[] a) {
        save("ana@x.com");
        save("ana@x.com");
        rollback();
        System.out.println(
            "verde: passou (falso positivo)");

        save("ana@x.com");
        save("ana@x.com");
        try {
            flush();
        } catch (IllegalStateException e) {
            System.out.println(
                "vermelho: " + e.getMessage());
        }
    }
}
```

```output
verde: passou (falso positivo)
vermelho: duplicate key value violates unique constraint
```

```notes
7 = "Com id por sequence o Hibernate adia o INSERT; com IDENTITY ele precisa inserir na hora para saber o id."
22 = "O @DataJpaTest termina assim: o INSERT nunca sai, e constraint, trigger e default do banco nunca rodam."
29 = "em.flush() no teste: a doc do Spring chama o caso sem ele de falso positivo."
```

## incidente-lazy.log

{{quiz:c3-incident-1}}

# Integração: banco de verdade, transação de verdade {track=python}

- Fatia testa uma camada: `TestClient` prova rota e JSON; o repositório, query e migration.
- SQLite não é PostgreSQL: tipos, locks e erros de constraint só se provam no real.
- O SQLAlchemy segura o SQL até um flush, que um commit ou uma query disparam; chamo flush antes do assert.
- O teste de repositório roda a query e o mapeamento de verdade, não um dublê.

## ideia.md

```md
# Ensaio geral no palco de verdade
- `TestClient`: a rota, no mesmo processo, sem abrir porta.
- `app.dependency_overrides` troca dependências por dublês.
- Repositório: `Session` com rollback no fim.
- **Testcontainers** sobe o PostgreSQL de produção.
- O `scope` da fixture define quanto vive o que ela monta; o padrão é `function`.
SQLite é ensaiar na sala.
```

```notes
4 = "Ligue a Session a uma conexão com transação aberta; se o código faz commit, some `join_transaction_mode=\"create_savepoint\"`."
```

```panel
kind = "table"
title = "O que o SQLite não prova"
header = ["Recurso", "No SQLite", "No PostgreSQL"]
rows = [
  ["Texto não numérico numa coluna inteira", "aceita (tabela sem `STRICT`)", "recusa"],
  ["`FOR UPDATE SKIP LOCKED`", "o SQLAlchemy omite a cláusula", "trava as linhas"],
]
```

## escrita_atrasada.py

```python
import os

from sqlalchemy import create_engine
from sqlalchemy.exc import DBAPIError
from sqlalchemy.orm import DeclarativeBase, Mapped, Session
from sqlalchemy.orm import mapped_column


class Base(DeclarativeBase):
    pass


class ChavePix(Base):
    __tablename__ = "chave_pix"
    id: Mapped[int] = mapped_column(primary_key=True)
    valor: Mapped[str] = mapped_column(unique=True)


def grava_duas(session: Session) -> None:
    session.add(ChavePix(valor="ana@x.com"))
    session.add(ChavePix(valor="ana@x.com"))


engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)

with Session(engine) as session:
    grava_duas(session)
    session.rollback()  # como termina um teste com rollback
    print("verde: passou (falso positivo)")

with Session(engine) as session:
    grava_duas(session)
    try:
        session.flush()
    except DBAPIError as erro:
        print("vermelho:", erro.orig.args[0]["M"])
```

```output
verde: passou (falso positivo)
vermelho: duplicate key value violates unique constraint "chave_pix_valor_key"
```

```notes
16 = "Só um `INSERT` no banco exercita o unique."
29 = "Rollback antes do `INSERT`: a constraint nunca roda."
35 = "O flush manda o `INSERT`; o rollback ainda limpa."
```

## incidente-lazy.log

{{quiz:c3-incident-2}}

# Integração: banco de verdade, transação de verdade {track=go}

- O handler ganha httptest e um store falso; o repositório, um banco de verdade.
- SQLite não é PostgreSQL: lock e erro de constraint pedem o real, num contêiner.
- Com rollback, o que espera o COMMIT nunca roda: forço antes do assert.
- Um teste de banco que falha deve mostrar o código de erro SQL, não só `false`.

## ideia.md

```md
# Ensaio geral no palco de verdade
- Handler: `httptest.NewRecorder`, sem abrir porta.
- Repositório: um PostgreSQL real, URL vinda do ambiente.
- O teste faz rollback da transação no fim.
- As migrations rodam lá também.
- Cada pacote é um binário; vários rodam juntos.
- `SET CONSTRAINTS` escolhe quando o PostgreSQL confere uma adiável.
SQLite é ensaiar na sala.
```

```notes
4 = "O que esperava o COMMIT é descartado."
```

```panel
kind = "table"
title = "O que o SQLite não prova"
header = ["Recurso", "No SQLite", "No PostgreSQL"]
rows = [
  ["`FOR UPDATE SKIP LOCKED`", "erro de sintaxe", "trava as linhas"],
  ["`@>` em JSONB", "símbolo desconhecido", "testa se contém"],
  ["Texto numa coluna inteira", "gravado como texto", "recusado"],
  ["Erro de chave duplicada", "mensagem própria", "SQLSTATE `23505`"],
]
```

## escrita_atrasada.go

```go
package main

import (
	"errors"
	"fmt"
)

var (
	banco = map[string]bool{}
	fila  []string
)

func salvar(k string) { fila = append(fila, k) }

func flush() error {
	for _, k := range fila {
		if banco[k] {
			return errors.New("duplicate key " +
				"value violates unique constraint")
		}
		banco[k] = true
	}
	fila = nil
	return nil
}

func rollback() { fila = nil }

func main() {
	salvar("ana@x.com")
	salvar("ana@x.com")
	rollback()
	fmt.Println("verde: passou (falso positivo)")

	salvar("ana@x.com")
	salvar("ana@x.com")
	if err := flush(); err != nil {
		fmt.Println("vermelho:", err)
	}
}
```

```output
verde: passou (falso positivo)
vermelho: duplicate key value violates unique constraint
```

```notes
13 = "Um Batch do pgx também envia a instrução depois."
32 = "A escrita nunca sai, e nenhuma constraint a vê."
37 = "Forçar a saída faz a conferência rodar."
```

## incidente-pedidos.log

{{quiz:c3-incident-3}}

# Integração: banco de verdade, transação de verdade {track=js-ts}

- Fatia testa uma camada: `app.inject()` prova rota e JSON; o repositório, query e migration.
- SQLite não é PostgreSQL: tipos, locks e erros de constraint só se provam no real.
- Escrita ainda presa na memória não está no banco; chamo flush antes do assert.
- O teste de repositório roda a query de verdade numa tabela de verdade, não num dublê.

## ideia.md

```md
# Ensaio geral no palco de verdade
- `app.inject()` (Fastify): a rota, no mesmo processo, sem abrir porta.
- `buildApp(deps)` recebe as dependências, então o teste pode passar dublês.
- Repositório: um cliente, `BEGIN` antes do teste, `ROLLBACK` no fim.
- **Testcontainers** sobe o PostgreSQL de produção.
- Um `client.query` envia na hora; um ORM (mapeador objeto-relacional) como o MikroORM segura as escritas até o `flush()`.
SQLite é ensaiar na sala.
```

```notes
4 = "Pegue um cliente com `pool.connect()` para o teste inteiro: `pool.query` pode rodar em outra conexão, fora do seu `BEGIN`."
```

```panel
kind = "table"
title = "O que o SQLite não prova"
header = ["Recurso", "No SQLite", "No PostgreSQL"]
rows = [
  ["Texto não numérico numa coluna inteira", "aceita (tabela sem `STRICT`)", "recusa"],
  ["`FOR UPDATE SKIP LOCKED`", "erro de sintaxe", "trava as linhas"],
]
```

## escrita-atrasada.ts

```typescript
import pg from "pg";

class UnidadeDeTrabalho {
  #pendentes: string[] = [];

  incluir(valor: string) {
    this.#pendentes.push(valor); // só na memória
  }

  async flush(client: pg.PoolClient) {
    for (const valor of this.#pendentes.splice(0)) {
      const sql = "INSERT INTO chave_pix (valor) VALUES ($1)";
      await client.query(sql, [valor]);
    }
  }
}

function incluirDuas(unidade: UnidadeDeTrabalho) {
  unidade.incluir("ana@exemplo.com.br");
  unidade.incluir("ana@exemplo.com.br");
}

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE chave_pix (valor text UNIQUE)");
const client = await pool.connect();

await client.query("BEGIN");
incluirDuas(new UnidadeDeTrabalho());
await client.query("ROLLBACK"); // como acaba um teste com rollback
console.log("verde: passou (falso positivo)");

await client.query("BEGIN");
const unidade = new UnidadeDeTrabalho();
incluirDuas(unidade);
try {
  await unidade.flush(client);
} catch (error) {
  console.log("vermelho:", (error as Error).message);
}
await client.query("ROLLBACK");
client.release();
await pool.end();
```

```output
verde: passou (falso positivo)
vermelho: duplicate key value violates unique constraint "chave_pix_valor_key"
```

```notes
7 = "Nada chega ao banco aqui: a escrita espera num array."
29 = "Rollback com as escritas ainda na fila: a constraint nunca roda."
36 = "O flush envia o `INSERT`; o rollback ainda limpa."
```

## incidente-total.log

{{quiz:c3-incident-4}}

# Integração: banco de verdade, transação de verdade {track=kotlin}

- Fatia testa uma camada: `testApplication` (Ktor) prova rota e JSON; o teste de repositório, query e migration.
- H2 não é PostgreSQL: ON CONFLICT, JSONB, lock e erro de constraint só se provam no banco de produção, com Testcontainers.
- Escrita ainda presa na memória não está no banco; chamo flush antes do assert.
- A `Query` do Exposed é preguiçosa: só vai ao banco quando percorrida, e percorrê-la exige uma transação aberta.

## ideia.md

```md
# Ensaio geral no palco de verdade
- `testApplication { }` (Ktor): a rota no mesmo processo, sem abrir porta.
- Repositório: dentro de um `transaction { }`, com `rollback()` no fim.
- **Testcontainers** sobe o mesmo PostgreSQL de produção; é a biblioteca Java, usada do Kotlin.
- No **Exposed** (biblioteca SQL do Kotlin), o `insert` da **DSL** (linguagem de consulta escrita em Kotlin) vai ao banco na hora; um ORM (mapeador objeto-relacional) como o Hibernate segura escritas até o `flush()`.
- `selectAll()` devolve uma `Query`: nada roda até percorrer (`map`, `toList`).
H2 é ensaiar na sala.
```

```notes
2 = "`testApplication` monta a aplicação só com os módulos que o teste instalar."
```

```panel
kind = "table"
title = "O que o H2 não prova"
caption = "Testcontainers custa segundos por classe; suba um contêiner só e reaproveite."
header = ["Recurso", "No H2", "No PostgreSQL"]
rows = [
  ["`ON CONFLICT (chave)`", "recusa a sintaxe mesmo em MODE=PostgreSQL", "exige o índice único da migration"],
  ["JSONB e operadores", "não tem", "tem"],
  ["Lock (`FOR UPDATE SKIP LOCKED`)", "outro comportamento", "o de produção"],
  ["Mensagem e código do erro de constraint", "outros", "os que o código trata"],
]
```

## escrita_atrasada.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.exceptions.ExposedSQLException
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object ChavePix : Table("chave_pix") {
    val valor = text("valor").uniqueIndex()
}

class UnidadeDeTrabalho {
    private val pendentes = mutableListOf<String>()

    fun incluir(valor: String) {
        pendentes.add(valor) // só na memória
    }

    fun flush() {
        for (novo in pendentes) {
            ChavePix.insert { it[valor] = novo }
        }
        pendentes.clear()
    }
}

fun incluirDuas(unidade: UnidadeDeTrabalho) {
    unidade.incluir("ana@exemplo.com.br")
    unidade.incluir("ana@exemplo.com.br")
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction { SchemaUtils.create(ChavePix) }

    transaction {
        incluirDuas(UnidadeDeTrabalho())
        rollback() // como acaba um teste com rollback
    }
    println("verde: passou (falso positivo)")

    try {
        transaction {
            maxAttempts = 1
            val unidade = UnidadeDeTrabalho()
            incluirDuas(unidade)
            unidade.flush()
        }
    } catch (e: ExposedSQLException) {
        val motivo = e.cause?.message?.lineSequence()?.first()
        println("vermelho: $motivo")
    }
}
```

```output
verde: passou (falso positivo)
vermelho: ERROR: duplicate key value violates unique constraint "chave_pix_valor_unique"
```

```notes
16 = "Nada chega ao banco aqui: a escrita espera numa lista."
38 = "Rollback com as escritas ainda na fila: a constraint nunca roda."
47 = "O flush envia os dois `insert`; a constraint recusa o segundo."
```

## incidente-consulta.log

{{quiz:c3-incident-5}}

# Integração: banco de verdade, transação de verdade {track=c-cpp}

- O handler ganha um store falso; o código que fala SQL roda num PostgreSQL de verdade, pela libpq.
- `PQexec` não lança exceção: confiro o status de cada resultado, no código e no teste.
- Com rollback, o que espera o COMMIT nunca roda: forço antes do assert.
- Um objeto guarda desfaz a transação do teste no destrutor, mesmo quando um `REQUIRE` falha.

## ideia.md

```md
# Ensaio geral no palco de verdade
- Handler: um store falso, sem banco nenhum.
- Repositório: um PostgreSQL real, URL em `DATABASE_URL`.
- `PQexec` devolve um `PGresult` mesmo quando o comando falha.
- `std::unique_ptr` com `PQclear` libera cada resultado.
- Um guarda manda `BEGIN` ao nascer e `ROLLBACK` no destrutor.
- Depois de um erro, a transação recusa comandos até acabar.
- `SET CONSTRAINTS` escolhe quando o PostgreSQL confere uma adiável.
```

```notes
6 = "Ele roda em qualquer saída do teste: no fim, num `return` antecipado ou numa exceção."
```

```panel
kind = "table"
title = "O que a libpq responde"
header = ["O que aconteceu", "Onde olhar", "Valor"]
rows = [
  ["INSERT ou DDL deu certo", "`PQresultStatus`", "`PGRES_COMMAND_OK`"],
  ["SELECT deu certo", "`PQresultStatus`", "`PGRES_TUPLES_OK`"],
  ["O comando falhou", "`PQresultStatus`", "`PGRES_FATAL_ERROR`"],
  ["Chave duplicada", "`PG_DIAG_SQLSTATE`", "`23505`"],
]
```

## escrita_atrasada.cpp

```cpp
#include <print>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>

std::set<std::string> banco;

struct Tx {
    std::vector<std::string> fila;

    void save(const std::string& k) { fila.push_back(k); }

    void flush() {
        for (const auto& k : fila)
            if (!banco.insert(k).second)
                throw std::runtime_error("duplicate key "
                                         "value violates unique constraint");
        fila.clear();
    }
};

int main() {
    {
        Tx tx;
        tx.save("ana@x.com");
        tx.save("ana@x.com");
    }
    std::println("verde: passou (falso positivo)");

    Tx tx;
    tx.save("ana@x.com");
    tx.save("ana@x.com");
    try {
        tx.flush();
    } catch (const std::runtime_error& e) {
        std::println("vermelho: {}", e.what());
    }
}
```

```output
verde: passou (falso positivo)
vermelho: duplicate key value violates unique constraint
```

```notes
12 = "No pipeline mode do libpq também: o erro de um comando enfileirado só aparece quando você lê o resultado."
29 = "O `tx` saiu de escopo e a fila morreu junto: nenhuma constraint viu a escrita."
35 = "Forçar o envio deixa a checagem rodar."
```

## incidente-migracao.log

{{quiz:c3-incident-6}}

# Ponta a ponta sem teste instável

- Ponta a ponta é @SpringBootTest com RANDOM_PORT e REST Assured: HTTP de verdade, um teste por fluxo crítico.
- Sem RANDOM_PORT o padrão é MOCK: não há servidor nem porta.
- Para algo assíncrono, espero a condição com prazo, nunca Thread.sleep.
- Teste instável é bug: quarentena, ticket com dono e caça às causas de sempre.

## ideia.md

```md
# O cliente oculto
- `@SpringBootTest(webEnvironment = RANDOM_PORT)` sobe a app numa porta livre; `@LocalServerPort` injeta.
- REST Assured: given/when/then com status, `Location` e corpo.
- O padrão MOCK não sobe servidor: para ele serve o MockMvc.
- Poucos, só fluxos críticos. O primo é o smoke test, no ambiente real, depois do deploy.
- Efeito assíncrono (fila, Kafka) não tem hora certa: tempo fixo às vezes falta, às vezes sobra. Espere a condição, com teto (Awaitility).
- Teste instável é bug, não azar: rerun ensina o time a ignorar vermelho. Tire-o do pipeline que bloqueia (quarentena), dê um dono e ache a causa: estado compartilhado, relógio real, sleep.
```

```notes
4 = "Chamar localhost:8080 aí dá Connection refused: ninguém escuta."
```

```panel
kind = "flow"
title = "O PedidoApiTest"
steps = [
  "POST /pedidos",
  "201",
  "GET /pedidos/{id}",
  "200",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-intermitente.log

{{quiz:c4-incident-1}}

# Ponta a ponta sem teste instável {track=python}

- Ponta a ponta é a app servida pelo uvicorn numa porta de verdade, chamada com httpx: HTTP real, um teste por fluxo crítico.
- O `TestClient` chama a app no mesmo processo: não há servidor nem porta.
- Para algo assíncrono, espero a condição com prazo, nunca `time.sleep` fixo.
- Teste instável é bug: quarentena, ticket com dono e caça às causas de sempre.

## ideia.md

```md
# O cliente oculto
- Uma fixture sobe o uvicorn numa porta livre, em outro processo ou thread, e entrega a URL base aos testes.
- httpx: faça o pedido e confira status, o cabeçalho `Location` e o corpo.
- O `TestClient` não sobe servidor. A inicialização e o encerramento da app (lifespan) só rodam dentro de `with TestClient(app)`.
- Poucos, só fluxos críticos. O primo é o smoke test, no ambiente real, depois do deploy.
- Efeito assíncrono (fila, Kafka) não tem hora certa: tempo fixo às vezes falta, às vezes sobra. Espere a condição, com teto.
- Teste instável é bug, não azar: rerun ensina o time a ignorar vermelho. Tire-o do pipeline que bloqueia (quarentena), dê um dono e ache a causa: estado compartilhado, relógio real, sleep.
```

```notes
4 = "Num teste que só usa `TestClient`, chamar localhost:8000 com o httpx dá `ConnectError`: ninguém escuta."
```

```panel
kind = "flow"
title = "O fluxo do test_pedidos_api.py"
steps = [
  "POST /pedidos",
  "201",
  "GET /pedidos/{id}",
  "200",
]
```

## armadilha.py

{{quiz:c4-trap-2}}

## incidente-relogio.log

{{quiz:c4-incident-2}}

# Ponta a ponta sem teste instável {track=go}

- Ponta a ponta monta o router inteiro, serve com httptest.NewServer e chama com um cliente de verdade: um teste por fluxo crítico.
- O NewRecorder fica em memória: não há servidor nem porta.
- Para algo assíncrono, espero a condição com prazo, nunca um sleep fixo.
- Teste instável é bug: quarentena, ticket com dono e caça às causas de sempre.

## ideia.md

```md
# O cliente oculto
- `t.Cleanup(f)` roda f depois que o teste e seus subtestes terminam.
- Um subteste com `t.Parallel` pausa até a função do pai retornar.
- O `go test` pode responder com um resultado guardado, marcado `(cached)`, sem rodar.
- `httptest.NewServer(router)` escuta numa porta livre; `srv.URL` é o endereço dele.
- Um cliente de verdade chama: confira o status, o `Location` e o corpo.
- O `NewRecorder` não sobe servidor: é a ferramenta para um handler só.
- Poucos, só fluxos críticos. O primo é o smoke test, no ambiente real, depois do deploy.
- Efeito assíncrono (fila, Kafka) não tem hora certa: tempo fixo às vezes falta, às vezes sobra. Consulte a condição, com teto.
- Teste instável é bug, não azar: rerun ensina o time a ignorar vermelho. Tire-o do pipeline que bloqueia (`t.Skip` com o ticket), dê um dono e ache a causa: estado compartilhado, relógio real, sleep.
```

```notes
7 = "A resposta dele nunca passa pela rede: não há endereço para chamar."
```

```panel
kind = "flow"
title = "O teste da API de pedidos"
steps = [
  "POST /pedidos",
  "201",
  "GET /pedidos/{id}",
  "200",
]
```

## armadilha.go

{{quiz:c4-trap-3}}

## incidente-fretes.log

{{quiz:c4-incident-3}}

# Ponta a ponta sem teste instável {track=js-ts}

- Ponta a ponta é a app escutando numa porta de verdade, chamada com `fetch`: HTTP real, um teste por fluxo crítico.
- O `app.inject()` chama a app no mesmo processo: o pedido nunca passa pela rede.
- Para algo assíncrono, espero a condição com prazo, nunca um sleep fixo.
- Teste instável é bug: quarentena, ticket com dono e caça às causas de sempre.

## ideia.md

```md
# O cliente oculto
- `await app.listen({ port: 0 })` sobe a app numa porta livre e resolve com o endereço dela.
- `fetch`: faça o pedido e confira `status`, o cabeçalho `location` e o corpo.
- O `app.inject()` não abre porta: entrega o pedido direto à app. `app.close()` para um servidor que está escutando.
- Poucos, só fluxos críticos. O primo é o smoke test, no ambiente real, depois do deploy.
- Efeito assíncrono (fila, Kafka) não tem hora certa: tempo fixo às vezes falta, às vezes sobra. Espere a condição, com teto.
- Teste instável é bug, não azar: rerun ensina o time a ignorar vermelho. Tire-o do pipeline que bloqueia (`{ skip: "ticket 42" }`), dê um dono e ache a causa: estado compartilhado, relógio real, sleep.
```

```notes
4 = "Num teste que só usa `app.inject()`, um `fetch` para localhost não acha servidor: ninguém escuta."
```

```panel
kind = "flow"
title = "O fluxo do pedidos.test.ts"
steps = [
  "POST /pedidos",
  "201",
  "GET /pedidos/{id}",
  "200",
]
```

## armadilha.ts

{{quiz:c4-trap-4}}

## incidente-seed.log

{{quiz:c4-incident-4}}

# Ponta a ponta sem teste instável {track=kotlin}

- Ponta a ponta é o servidor Ktor numa porta de verdade, chamado por um cliente HTTP: um teste por fluxo crítico.
- O `testApplication` chama a app no mesmo processo: não há servidor nem porta.
- Para algo assíncrono, espero a condição com prazo, nunca um `Thread.sleep` fixo.
- Teste instável é bug: quarentena, ticket com dono e caça às causas de sempre.

## ideia.md

```md
# O cliente oculto
- `embeddedServer(Netty, port = 0) { ... }.start()` sobe a app numa porta livre; `server.engine.resolvedConnectors()` diz qual.
- Um cliente HTTP faz o pedido: confira status, o cabeçalho `Location` e o corpo.
- `testApplication` não abre porta: o cliente dele entrega o pedido direto à app.
- Poucos, só fluxos críticos. O primo é o smoke test, no ambiente real, depois do deploy.
- Efeito assíncrono (fila, Kafka) não tem hora certa: tempo fixo às vezes falta, às vezes sobra. Espere a condição, com teto.
- `runBlocking` roda uma corrotina no relógio real, e `withTimeout` põe um prazo nela.
- O `runTest` (kotlinx-coroutines-test) usa tempo virtual: o `delay` ali não espera o relógio.
- Teste instável é bug, não azar: rerun ensina o time a ignorar vermelho. Tire-o do pipeline que bloqueia (`@Disabled("ticket 42")`), dê um dono e ache a causa: estado compartilhado, relógio real, sleep.
```

```notes
4 = "Num teste que só usa `testApplication`, um cliente HTTP comum em localhost:8080 não acha servidor: ninguém escuta."
```

```panel
kind = "flow"
title = "O fluxo do PedidosApiTest"
steps = [
  "POST /pedidos",
  "201",
  "GET /pedidos/{id}",
  "200",
]
```

## armadilha.kt

{{quiz:c4-trap-5}}

## incidente-lista.log

{{quiz:c4-incident-5}}

# Ponta a ponta sem teste instável {track=c-cpp}

- Ponta a ponta sobe o servidor de verdade numa porta livre e o chama com um cliente de verdade: um teste por fluxo crítico.
- Chamar a função do handler direto não sobe servidor nenhum.
- Para algo assíncrono, espero a condição com um prazo, nunca um sleep fixo.
- Teste instável é bug: quarentena, um ticket com dono e caça às causas de sempre.

## ideia.md

```md
# O cliente oculto
- `bind_to_any_port` pega uma porta livre e devolve o número (cpp-httplib).
- `listen_after_bind` bloqueia: o teste roda numa `std::jthread`.
- `wait_until_ready` segura o teste até o servidor aceitar.
- `server.stop()` é o que faz `listen_after_bind` retornar.
- `std::chrono::steady_clock` não volta no tempo: serve para prazos.
- O que duas threads tocam pede `std::atomic` ou mutex.
- Poucos, só fluxos críticos. O primo é o smoke test, no ambiente real, depois do deploy.
- Um efeito assíncrono (fila, Kafka) não tem hora certa: consulte a condição, com um teto.
- Teste instável não é azar: rerun ensina o time a ignorar o vermelho. Tire do pipeline que bloqueia (`doctest::skip()` com o ticket), dê um dono e ache a causa: estado compartilhado, relógio real, sleep.
```

```notes
8 = "Cada um é caro: sobe o servidor inteiro e passa pela rede."
```

```panel
kind = "flow"
title = "O teste da API de pedidos"
steps = [
  "POST /orders",
  "201",
  "GET /orders/{id}",
  "200",
]
```

## armadilha.cpp

{{quiz:c4-trap-6}}

## incidente-servidor.log

{{quiz:c4-incident-6}}

# O consumidor escreve o contrato

- O teste do consumidor roda contra um substituto do provedor; o pedido esperado e a resposta que ele declara precisar vão para um arquivo: esse é o contrato.
- O build do provedor reproduz cada pedido gravado contra o código real e compara as respostas.
- Um matcher diz quão rígida é a comparação: o valor exato ou só o tipo.

## ideia.md

```md
# O que vai no arquivo
- **Interação**: um pedido e a resposta de que o consumidor precisa.
- Liste só os campos que o seu código lê: o que mais o provedor mandar é aceito.
- **Matcher**: "qualquer número" ou "exatamente 3", campo por campo.
- **Estado do provedor** ("dado que existe uma cotação"): dá nome aos dados que o provedor prepara antes de reproduzir aquele pedido.
- O contrato confere aquilo de que o consumidor depende. Se o preço é calculado certo, isso é com os testes do provedor.
```

## Comparadores.java

```java
import java.util.*;

public class Comparadores {
    static List<String> quebrou(Map<String, Object> quer,
            Map<String, Object> veio, boolean porTipo) {
        var fora = new ArrayList<String>();
        for (var e : quer.entrySet()) {
            Object v = veio.get(e.getKey());
            boolean ok = porTipo
                ? v != null && v.getClass()
                    == e.getValue().getClass()
                : e.getValue().equals(v);
            if (!ok) fora.add(e.getKey());
        }
        return fora;
    }

    public static void main(String[] args) {
        var quer = new LinkedHashMap<String, Object>();
        quer.put("preco", 12.5);
        quer.put("dias", 3);
        Map<String, Object> maisCaro = Map.of(
            "preco", 19.9, "dias", 3, "transportadora", "Sul");
        Map<String, Object> renomeado = Map.of(
            "preco", 12.5, "prazo", 3);
        for (boolean porTipo : new boolean[] {false, true}) {
            System.out.println("porTipo=" + porTipo);
            System.out.println("  mais caro: "
                + quebrou(quer, maisCaro, porTipo));
            System.out.println("  renomeado: "
                + quebrou(quer, renomeado, porTipo));
        }
    }
}
```

```output
porTipo=false
  mais caro: [preco]
  renomeado: [dias]
porTipo=true
  mais caro: []
  renomeado: [dias]
```

```notes
7 = "O laço percorre os campos do consumidor: `transportadora`, que ele nunca lê, não é olhado."
12 = "A comparação exata transforma uma mudança normal de preço em build vermelho."
```

```kotlin name=comparadores.kt
fun quebrou(quer: Map<String, Any>,
        veio: Map<String, Any>, porTipo: Boolean): List<String> =
    quer.entries.filter { (campo, esperado) ->
        val v = veio[campo]
        val ok = if (porTipo)
            v != null && v::class == esperado::class
        else esperado == v
        !ok
    }.map { it.key }

fun main() {
    val quer = mapOf<String, Any>("preco" to 12.5, "dias" to 3)
    val maisCaro = mapOf<String, Any>(
        "preco" to 19.9, "dias" to 3, "transportadora" to "Sul")
    val renomeado = mapOf<String, Any>(
        "preco" to 12.5, "prazo" to 3)
    for (porTipo in listOf(false, true)) {
        println("porTipo=$porTipo")
        println("  mais caro: ${quebrou(quer, maisCaro, porTipo)}")
        println("  renomeado: ${quebrou(quer, renomeado, porTipo)}")
    }
}
```

```output
porTipo=false
  mais caro: [preco]
  renomeado: [dias]
porTipo=true
  mais caro: []
  renomeado: [dias]
```

```notes
3 = "O filtro percorre os campos do consumidor: `transportadora`, que ele nunca lê, não é olhado."
7 = "A comparação exata transforma uma mudança normal de preço em build vermelho."
```

```python name=comparadores.py
def quebrou(quer: dict, veio: dict, por_tipo: bool) -> list[str]:
    fora = []
    for campo, exemplo in quer.items():
        valor = veio.get(campo)
        ok = (type(valor) is type(exemplo) if por_tipo
              else valor == exemplo)
        if not ok:
            fora.append(campo)
    return fora


quer = {"preco": 12.5, "dias": 3}
mais_caro = {"preco": 19.9, "dias": 3, "transportadora": "Sul"}
renomeado = {"preco": 12.5, "prazo": 3}
for por_tipo in (False, True):
    print(f"por_tipo={por_tipo}")
    print("  mais caro:", quebrou(quer, mais_caro, por_tipo))
    print("  renomeado:", quebrou(quer, renomeado, por_tipo))
```

```output
por_tipo=False
  mais caro: ['preco']
  renomeado: ['dias']
por_tipo=True
  mais caro: []
  renomeado: ['dias']
```

```notes
3 = "O laço percorre os campos do consumidor: `transportadora`, que ele nunca lê, não é olhado."
6 = "A comparação exata transforma uma mudança normal de preço em build vermelho."
```

```go name=comparadores.go
package main

import (
	"fmt"
	"reflect"
)

type campo struct {
	nome  string
	valor any
}

func quebrou(quer []campo, veio map[string]any, porTipo bool) []string {
	var fora []string
	for _, c := range quer {
		v := veio[c.nome]
		ok := v == c.valor
		if porTipo {
			ok = reflect.TypeOf(v) == reflect.TypeOf(c.valor)
		}
		if !ok {
			fora = append(fora, c.nome)
		}
	}
	return fora
}

func main() {
	quer := []campo{{"preco", 12.5}, {"dias", 3}}
	maisCaro := map[string]any{
		"preco": 19.9, "dias": 3, "transportadora": "Sul"}
	renomeado := map[string]any{"preco": 12.5, "prazo": 3}
	for _, porTipo := range []bool{false, true} {
		fmt.Printf("porTipo=%t\n", porTipo)
		fmt.Println("  mais caro:", quebrou(quer, maisCaro, porTipo))
		fmt.Println("  renomeado:", quebrou(quer, renomeado, porTipo))
	}
}
```

```output
porTipo=false
  mais caro: [preco]
  renomeado: [dias]
porTipo=true
  mais caro: []
  renomeado: [dias]
```

```notes
15 = "O laço percorre os campos do consumidor: `transportadora`, que ele nunca lê, não é olhado."
17 = "A comparação exata transforma uma mudança normal de preço em build vermelho."
```

```typescript name=comparadores.ts
type Campos = Record<string, unknown>;

function quebrou(quer: Campos, veio: Campos, porTipo: boolean) {
  const fora: string[] = [];
  for (const [campo, exemplo] of Object.entries(quer)) {
    const valor = veio[campo];
    const ok = porTipo
      ? typeof valor === typeof exemplo
      : valor === exemplo;
    if (!ok) fora.push(campo);
  }
  return fora;
}

const quer = { preco: 12.5, dias: 3 };
const maisCaro = { preco: 19.9, dias: 3, transportadora: "Sul" };
const renomeado = { preco: 12.5, prazo: 3 };
for (const porTipo of [false, true]) {
  console.log(`porTipo=${porTipo}`);
  console.log("  mais caro:", quebrou(quer, maisCaro, porTipo));
  console.log("  renomeado:", quebrou(quer, renomeado, porTipo));
}
```

```output
porTipo=false
  mais caro: [ 'preco' ]
  renomeado: [ 'dias' ]
porTipo=true
  mais caro: []
  renomeado: [ 'dias' ]
```

```notes
5 = "O laço percorre os campos do consumidor: `transportadora`, que ele nunca lê, não é olhada."
9 = "Comparação exata transforma uma mudança normal de preço em build vermelho."
```

```cpp name=comparadores.cpp
#include <map>
#include <print>
#include <string>
#include <utility>
#include <variant>
#include <vector>

using Valor = std::variant<int, double, std::string>;
using Campos = std::map<std::string, Valor>;

std::vector<std::string> quebrou(const Campos& quer, const Campos& veio, bool por_tipo) {
    std::vector<std::string> fora;
    for (const auto& [chave, esperado] : quer) {
        auto it = veio.find(chave);
        bool ok = it != veio.end() &&
                  (por_tipo ? it->second.index() == esperado.index() : it->second == esperado);
        if (!ok)
            fora.push_back(chave);
    }
    return fora;
}

int main() {
    Campos quer{{"preco", 12.5}, {"dias", 3}};
    Campos mais_caro{{"preco", 19.9}, {"dias", 3}, {"transportadora", "Sul"}};
    Campos renomeado{{"preco", 12.5}, {"prazo", 3}};
    for (bool por_tipo : {false, true}) {
        std::println("por_tipo={}", por_tipo);
        std::println("  mais caro: {::}", quebrou(quer, mais_caro, por_tipo));
        std::println("  renomeado: {::}", quebrou(quer, renomeado, por_tipo));
    }
}
```

```output
por_tipo=false
  mais caro: [preco]
  renomeado: [dias]
por_tipo=true
  mais caro: []
  renomeado: [dias]
```

```notes
13 = "O laço percorre os campos do consumidor: `transportadora`, que ele nunca lê, não é olhado."
16 = "A comparação exata transforma uma mudança normal de preço em build vermelho."
```

## incidente-contrato.log

{{quiz:c5-incident-2}}

# Verificado antes de subir

- Um broker (o Pact Broker, no Pact) guarda cada contrato e cada resultado de verificação na versão da aplicação que o produziu.
- Antes de um deploy, pergunto a ele se esta versão foi verificada com as versões que rodam naquele ambiente.
- Depois do deploy, registro, para a próxima resposta ser sobre o que está lá de verdade.

## ideia.md

```md
# A matriz de versões
- O build do consumidor **publica** o contrato; o do provedor o **verifica** e publica o resultado.
- A **matriz** do broker: versão do consumidor × versão do provedor, passou ou falhou.
- **can-i-deploy**: consulta as versões dos parceiros registradas no ambiente de destino e responde sim ou não.
- **record-deployment**: conta ao broker o que passou a rodar lá.
- Com mensagens é igual: o consumidor lista os campos do evento que lê, e o provedor verifica o código que monta o evento, sem Kafka rodando.
```

```panel
kind = "flow"
title = "Uma mudança, dois pipelines"
steps = [
  "publica o contrato",
  "provedor verifica",
  "can-i-deploy",
  "deploy",
  "registra o deploy",
]
```

## armadilha-pipeline.yaml

{{quiz:c6-trap-1}}

# Mais fundo: o que o entrevistador cava

- Suíte lenta: conto quantas vezes a app sobe para os testes (no Spring, cada combinação de @MockitoBean, propriedade ou perfil é um contexto novo).
- Um servidor de verdade (no Spring, RANDOM_PORT) grava em outra thread e transação: o rollback do teste não alcança, então limpo à parte.
- Entre dois times, teste de contrato pega a quebra de API antes do merge.

## incidente-suite.log

{{quiz:c5-incident-1}}

## contratos.md

```md
# Contrato entre serviços
Ponta a ponta entre serviços pega a quebra tarde, devagar e com ruído.
Teste de contrato divide em duas metades que rodam sozinhas em segundos.
- **Pact**: o consumidor roda contra servidor simulado e grava o que usa; o build do provedor reproduz contra o código real.
- **Spring Cloud Contract**: contrato no repositório do provedor (proposto pelo consumidor num **PR**, Pull Request, Pedido de Integração); gera testes do provedor e publica stubs.
```

```panel
kind = "table"
header = ["", "Pact", "Spring Cloud Contract"]
rows = [
  ["Onde mora o contrato", "gerado pelo consumidor", "no repositório do provedor"],
  ["Quem escreve", "o consumidor, a partir do que usa", "o provedor, a pedido do consumidor"],
  ["O que o outro lado recebe", "o provedor reproduz os pedidos", "testes do provedor e stubs para o consumidor"],
]
```
