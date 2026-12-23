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
desc = "SQL nativo e migration testados no PostgreSQL de produção, não H2."

[techniques.flush-in-test]
name = "Flush antes do assert"
desc = "Em teste transacional, chame flush para o INSERT chegar ao banco; sem isso, a constraint nunca é exercitada."

[techniques.await-condition]
name = "Esperar a condição, não dormir"
desc = "Para algo assíncrono, espere a condição com timeout (Awaitility) no lugar de Thread.sleep."
+++

# O teste mais barato que pega o bug

- Unidade prova a regra, integração prova o encaixe com Spring e banco, ponta a ponta prova o fluxo visto de fora.
- Subindo a pirâmide o teste pega mais tipos de bug, mas fica mais lento e só aponta o sintoma.
- Pergunto qual o teste mais barato que pegaria este bug.
- Configuração de produção nenhum teste pega: quem pega é o smoke test depois do deploy e o alerta.

## ideia.md

```md
# Freio na bancada, carro na pista
- **Unidade**: uma classe, sem Spring, dublês nas bordas.
- **Fatia** (`@WebMvcTest`, `@DataJpaTest`): uma camada do Spring.
- **Integração** (`@SpringBootTest` + banco real): o encaixe de tudo.
- **Ponta a ponta**: app no ar, chamada por **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto).
Quanto mais alto, mais bug pega, mais lento e menos preciso o diagnóstico. Pergunte: **qual o teste mais barato que pegaria este bug?**
```

```notes
5 = "Quando falha, diz o sintoma (veio 15.0, esperado 42.0), não a linha."
6 = "É proporção, não lei: serviço com pouca regra e muita integração pode ter mais testes no meio."
```

```panel
kind = "table"
title = "Quem pega cada bug primeiro"
caption = "Medido na página: unidade ~0,01 s; contexto inteiro ~1 s + contêiner ~0,7 s."
header = ["Bug", "Camada mais barata", "Por quê"]
rows = [
  ["Frete do Norte com a tabela do Sul", "unidade", "é regra pura"],
  ["Campo `valorTotal` virou `total` no **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript)", "fatia web", "só quem passa pelo Jackson vê o JSON"],
  ["Estorno aceita chamada sem token", "fatia web com a segurança importada", "o filtro é da camada web"],
  ["Query nativa `ON CONFLICT` sem índice único", "integração com PostgreSQL", "o motor real recusa"],
  ["Auditoria `REQUIRES_NEW` por self-invocation", "integração", "com mock não há proxy"],
  ["URL do gateway errada só no `application-prod.yml`", "nenhuma", "smoke test depois do deploy"],
]
```

## incidente-sexta.log

{{quiz:c1-incident-1}}

# Unidade: dublê na borda, assert no resultado

- Unidade é arrange, act, assert, sem Spring; o JUnit 5 cria uma instância nova da classe por teste.
- Stub devolve resposta pronta, mock também grava as chamadas, fake é uma implementação leve que funciona.
- Mock sem roteiro devolve null, 0 ou false, e o erro aparece longe da causa.
- Mocko nas bordas e confiro resultado e estado; verify de chamada interna quebra em toda refatoração.

## ideia.md

```md
# O dublê cai do jeito combinado
- Teste de unidade: arrange (monta), act (executa), assert (confere).
- JUnit 5: instância nova por método, ordem não garantida.
- Mockito: `when/thenReturn` e `verify`; sem roteiro, valor padrão.
- Mock nas bordas (gateway, fila, e-mail); assert em resultado e estado.
- Não mocke o que não é seu: envolva a biblioteca numa interface sua e prove o adaptador com integração.
```

```notes
3 = "Por isso um campo comum nunca vaza entre testes; só static vaza, e aí o resultado depende da ordem."
```

```panel
kind = "table"
title = "Três dublês"
caption = "Estado contra comportamento: Fowler, \"Mocks Aren't Stubs\"."
header = ["Dublê", "O que faz", "O teste confere"]
rows = [
  ["Stub", "devolve resposta pronta", "o resultado"],
  ["Mock", "devolve resposta e grava as chamadas", "as chamadas, com `verify`"],
  ["Fake", "implementação leve que funciona (repositório num `HashMap`)", "o estado final"],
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

```go name=bancada_test.go
package bancada

import (
	"errors"
	"testing"
)

type gateway interface{ Autorizar(centavos int64) string }

// duble: devolve o combinado; senao, ""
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
		// cada linha monta o proprio cenario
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
1 = "`go test` gera um binário por pacote; `-count=n` roda cada teste n vezes."
13 = "Chave ausente dá o valor zero: o dublê responde \"\", sem erro."
22 = "Com `TestMain(m)`, este teste só roda se ele chamar `m.Run()`."
31 = "A cobrança repassou o \"\": o erro só aparece no assert, longe do mapa vazio."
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
- `go test -p n` define quantos binários de pacote rodam ao mesmo tempo.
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

- Suíte lenta: conto quantos contextos sobem; cada combinação de @MockitoBean, propriedade ou perfil é um contexto novo.
- Com RANDOM_PORT o servidor grava em outra thread e transação: o rollback do teste não alcança, então limpo à parte.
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
