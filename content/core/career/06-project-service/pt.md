+++
title = "Projeto: o serviço de cobranças"
npc = "Margot Lefèvre"
hello = [
  "Bem-vindo aos andares do projeto. Aqui em cima a gente constrói, não só lê.",
  "A primeira pergunta de aprofundamento vai ser sobre retry. Vamos merecer essa resposta.",
]
after = "Um commit por critério, diário em dia. Próximo andar: eventos."

[techniques.canonical-body-hash]
name = "Hash do corpo canônico"
desc = "Guarde junto da chave um SHA-256 do corpo com os campos em ordem; mesma chave com outro corpo recebe 422."

[techniques.count-rows-not-409s]
name = "Contar linhas, não 409"
desc = "Não afirme contagens que dependem do tempo: 409 ou replay depende de quando cada requisição chega. Afirme a contagem de linhas."

[techniques.build-diary]
name = "Diário de bordo"
desc = "Anote em docs/diario.md o que quebrou, quanto tempo levou e cada medição; a história de entrevista sai dali."
+++

# Uma intenção, uma cobrança

- O cliente manda uma Idempotency-Key por intenção do usuário; o servidor guarda status, resposta e o hash do corpo junto dela.
- Mesma chave: concluída dá replay, em andamento dá 409, corpo diferente dá 422, sem chave dá 400.
- As chaves valem por cliente e expiram em cerca de um dia.

## ideia.md

```md
# Uma intenção, uma cobrança
Como o protocolo do cartório: mesmo número, mesmo recibo.
O cliente da **API** (Application Programming Interface, Interface de Programação de Aplicações) manda um **UUID** (Universally Unique Identifier, Identificador Único Universal) por intenção do usuário, no cabeçalho `Idempotency-Key` da requisição **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). É um rascunho da **IETF** (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet), ainda não é padrão.
Junto da chave guardo o estado, o status e a resposta, e o **SHA**-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo em **JSON** (JavaScript Object Notation, Notação de Objeto JavaScript) com campos em ordem.
Mesma chave, quatro respostas possíveis: veja a tabela.
As chaves valem por cliente e expiram em cerca de 24 h; um job apaga as vencidas.
```

```notes
4 = "Campos em ordem e sem espaços. String.hashCode() do Java (32 bits) colide."
6 = "Dois clientes podem gerar a mesma chave por acaso. A validade limita o tamanho da tabela."
```

```go name=ideia.go
// Uma intenção, uma cobrança
package main

// Como o número de protocolo no cartório: mesmo
// número, mesmo recibo.
// O cliente da API (Application Programming Interface,
// Interface de Programação de Aplicações) manda um UUID
// (Universally Unique Identifier, Identificador Único
// Universal) por intenção do usuário, no header
// Idempotency-Key da requisição HTTP (Hypertext
// Transfer Protocol). É um draft da IETF (Internet
// Engineering Task Force), ainda não é padrão.
// Ao lado da chave: estado, status, resposta e o
// SHA-256 (Secure Hash Algorithm) do corpo em JSON
// (JavaScript Object Notation, Notação de Objetos
// JavaScript) com os campos em ordem.
// Mesma chave, quatro respostas possíveis: veja a tabela.
// As chaves são por cliente e expiram em cerca de 24 h;
// um job apaga.
```

```notes
16 = "json.Marshal ordena as chaves do map; struct segue a declaração. maps.Keys dá um iterador, slices.Collect um slice."
```

```python name=ideia.md
# Uma intenção, uma cobrança
Como o protocolo do cartório: mesmo número, mesmo recibo.
O cliente da **API** (Application Programming Interface, Interface de Programação de Aplicações) manda um **UUID** (Universally Unique Identifier, Identificador Único Universal) por intenção do usuário, no cabeçalho `Idempotency-Key` da requisição **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). É um rascunho da **IETF** (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet), ainda não é padrão.
Junto da chave guardo o estado, o status e a resposta, e o **SHA**-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo em **JSON** (JavaScript Object Notation, Notação de Objeto JavaScript) com campos em ordem.
Mesma chave, quatro respostas possíveis: veja a tabela.
As chaves valem por cliente e expiram em cerca de 24 h; um job apaga as vencidas.
```

```notes
4 = "Campos em ordem e sem espaços. O `hash()` de uma `str` no Python muda de um processo para outro, então nunca o grave."
6 = "Dois clientes podem gerar a mesma chave por acaso. A validade limita o tamanho da tabela."
```

```typescript name=ideia.md
# Uma intenção, uma cobrança
Como o protocolo do cartório: mesmo número, mesmo recibo.
O cliente da **API** (Application Programming Interface, Interface de Programação de Aplicações) manda um **UUID** (Universally Unique Identifier, Identificador Único Universal) por intenção do usuário, no cabeçalho `Idempotency-Key` da requisição **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). É um rascunho da **IETF** (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet), ainda não é padrão.
Junto da chave guardo o estado, o status e a resposta, e o **SHA**-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo em **JSON** (JavaScript Object Notation, Notação de Objeto JavaScript) com campos em ordem.
Mesma chave, quatro respostas possíveis: veja a tabela.
As chaves valem por cliente e expiram em cerca de 24 h; um job apaga as vencidas.
```

```notes
4 = "O `JSON.stringify` usa a ordem do objeto, não a alfabética. Centavos inteiros; confira o tipo de cada coluna."
6 = "Dois clientes podem gerar a mesma chave por acaso. A validade limita o tamanho da tabela."
```

```kotlin name=ideia.md
# Uma intenção, uma cobrança
Como o protocolo do cartório: mesmo número, mesmo recibo.
O cliente da **API** (Application Programming Interface, Interface de Programação de Aplicações) manda um **UUID** (Universally Unique Identifier, Identificador Único Universal) por intenção do usuário, no cabeçalho `Idempotency-Key` da requisição **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). É um rascunho da **IETF** (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet), ainda não é padrão.
Junto da chave guardo o estado, o status e a resposta, e o **SHA**-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo em **JSON** (JavaScript Object Notation, Notação de Objeto JavaScript) com campos em ordem.
Mesma chave, quatro respostas possíveis: veja a tabela.
As chaves valem por cliente e expiram em cerca de 24 h; um job apaga as vencidas.
```

```notes
4 = "Campos em ordem e sem espaços. `String.hashCode()` do Kotlin (32 bits) colide."
6 = "Dois clientes podem gerar a mesma chave por acaso. A validade limita o tamanho da tabela."
```

```panel
kind = "table"
title = "Same key, which answer?"
caption = "Os erros saem em application/problem+json, **RFC** (Request for Comments, Pedido de Comentários) 9457."
header = ["Situação", "Status"]
rows = [
  ["Sem chave", "400"],
  ["Concluída, mesmo corpo: replay", "201, mesmo id"],
  ["A primeira ainda em andamento", "409"],
  ["Corpo diferente", "422"],
]
```

## incidente-boleto.log

{{quiz:c1-incident-1}}

## Charges.java

```java
import java.security.MessageDigest;
import java.util.*;

public class Charges {
    record Key(String hash, String resp) {}
    static Map<String, Key> keys = new HashMap<>();
    static int rows = 0;

    // SHA-256 of the body with sorted fields
    static String hash(Map<?, ?> b) throws Exception {
        var md = MessageDigest.getInstance("SHA-256");
        String canon = new TreeMap<>(b).toString();
        return HexFormat.of().formatHex(
            md.digest(canon.getBytes()));
    }

    // phase 1: short commit, key IN_PROGRESS
    static String phase1(Map<?, ?> b) throws Exception {
        String h = hash(b);
        Key old = keys.putIfAbsent("k1", new Key(h, null));
        if (old == null) return "owner";
        if (!old.hash().equals(h)) return "422";
        if (old.resp() == null) return "409";
        return "replay " + old.resp();
    }

    // phase 2: charge + outbox + key DONE, one commit
    static String phase2() {
        String r = "201 id=" + (++rows);
        keys.put("k1", new Key(keys.get("k1").hash(), r));
        return r;
    }

    public static void main(String[] a) throws Exception {
        var body = Map.of("debtor", "d-42", "cents", 159);
        var swap = Map.of("cents", 159, "debtor", "d-42");
        var other = Map.of("debtor", "d-42", "cents", 999);
        System.out.println("first:  " + phase1(body));
        System.out.println("click2: " + phase1(body));
        System.out.println("commit: " + phase2());
        System.out.println("retry:  " + phase1(swap));
        System.out.println("other:  " + phase1(other));
        System.out.println("charges in DB: " + rows);
    }
}
```

```output
first:  owner
click2: 409
commit: 201 id=1
retry:  replay 201 id=1
other:  422
charges in DB: 1
```

```notes
20 = "Aqui o mapa faz o papel da chave única do banco. No capítulo 2 isso vira INSERT ... ON CONFLICT."
28 = "O porquê das duas fases é o capítulo 3."
35 = "Dinheiro em centavos num long: double não guarda 0,10 exato e erra no arredondamento. BigDecimal também serve, mas nunca criado a partir de um double."
36 = "Campos em outra ordem, mesmo hash: replay e não 422."
```

```go name=cobrancas.go
package main

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"sync"
)

type chave struct{ hash, resp string }

var (
	chaves sync.Map
	linhas int
)

// SHA-256 do corpo com os campos em ordem
func hashDoCorpo(cru string) string {
	var corpo map[string]any
	json.Unmarshal([]byte(cru), &corpo)
	canon, _ := json.Marshal(corpo)
	return fmt.Sprintf("%x", sha256.Sum256(canon))
}

// fase 1: commit curto, chave IN_PROGRESS
func fase1(cru string) string {
	h := hashDoCorpo(cru)
	v, achou := chaves.LoadOrStore("k1", chave{hash: h})
	if !achou {
		return "dono"
	}
	antiga := v.(chave)
	if antiga.hash != h {
		return "422"
	}
	if antiga.resp == "" {
		return "409"
	}
	return "replay " + antiga.resp
}

// fase 2: cobrança + outbox + chave DONE, um commit
func fase2() string {
	linhas++
	r := fmt.Sprintf("201 id=%d", linhas)
	v, _ := chaves.Load("k1")
	chaves.Store("k1", chave{v.(chave).hash, r})
	return r
}

func main() {
	corpo := `{"debtor":"d-42","cents":159}`
	trocado := `{"cents":159,"debtor":"d-42"}`
	outro := `{"debtor":"d-42","cents":999}`
	fmt.Println("1ª:      ", fase1(corpo))
	fmt.Println("clique 2:", fase1(corpo))
	fmt.Println("commit:  ", fase2())
	fmt.Println("retry:   ", fase1(trocado))
	fmt.Println("outro:   ", fase1(outro))
	fmt.Println("cobranças no banco:", linhas)
}
```

```output
1ª:       dono
clique 2: 409
commit:   201 id=1
retry:    replay 201 id=1
outro:    422
cobranças no banco: 1
```

```notes
28 = "sync.Map faz o papel da chave única do banco (capítulo 2)."
52 = "Centavos inteiros: float64 não guarda 0,10."
53 = "Campos reordenados, mesmo hash: replay."
```

```python name=cobrancas.py
import hashlib
import json

chaves: dict[str, tuple[str, str | None]] = {}
linhas = 0


# SHA-256 do corpo com os campos em ordem
def hash_corpo(corpo: dict) -> str:
    canon = json.dumps(corpo, sort_keys=True,
                       separators=(",", ":"))
    return hashlib.sha256(canon.encode()).hexdigest()


# fase 1: commit curto, chave IN_PROGRESS
def fase1(corpo: dict) -> str:
    resumo = hash_corpo(corpo)
    minha = (resumo, None)
    gravada = chaves.setdefault("k1", minha)
    if gravada is minha:
        return "dono"
    resumo_antigo, resposta = gravada
    if resumo_antigo != resumo:
        return "422"
    return "409" if resposta is None else f"replay {resposta}"


# fase 2: cobrança + outbox + chave DONE, um commit
def fase2() -> str:
    global linhas
    linhas += 1
    resposta = f"201 id={linhas}"
    chaves["k1"] = (chaves["k1"][0], resposta)
    return resposta


corpo = {"devedor": "d-42", "centavos": 159}
trocado = {"centavos": 159, "devedor": "d-42"}
outro = {"devedor": "d-42", "centavos": 999}
print("primeiro:", fase1(corpo))
print("clique2: ", fase1(corpo))
print("commit:  ", fase2())
print("retry:   ", fase1(trocado))
print("outro:   ", fase1(outro))
print("cobranças no banco:", linhas)
```

```output
primeiro: dono
clique2:  409
commit:   201 id=1
retry:    replay 201 id=1
outro:    422
cobranças no banco: 1
```

```notes
10 = "`sort_keys` ordena também os objetos aninhados."
19 = "O dicionário faz o papel da chave única do banco. No capítulo 2 isso vira INSERT ... ON CONFLICT."
39 = "Dinheiro em centavos inteiros: um `float` não guarda 0,10 exato."
```

```typescript name=cobrancas.ts
import { createHash } from "node:crypto";

type Chave = { hash: string; resp?: string };
type Corpo = Record<string, unknown>;

const chaves = new Map<string, Chave>();
let linhas = 0;

// SHA-256 do corpo com os campos em ordem
function hashDoCorpo(cru: string): string {
  const corpo = JSON.parse(cru) as Corpo;
  const nomes = Object.keys(corpo).sort();
  const canon = nomes.map((n) => [n, corpo[n]]);
  return createHash("sha256")
    .update(JSON.stringify(canon))
    .digest("hex");
}

// fase 1: commit curto, chave IN_PROGRESS
function fase1(cru: string): string {
  const hash = hashDoCorpo(cru);
  const antiga = chaves.get("k1");
  if (!antiga) {
    chaves.set("k1", { hash });
    return "dono";
  }
  if (antiga.hash !== hash) return "422";
  if (!antiga.resp) return "409";
  return `replay ${antiga.resp}`;
}

// fase 2: cobrança + outbox + chave DONE, um commit
function fase2(): string {
  linhas++;
  const resp = `201 id=${linhas}`;
  chaves.get("k1")!.resp = resp;
  return resp;
}

const corpo = `{"debtor":"d-42","cents":159}`;
const trocado = `{"cents":159,"debtor":"d-42"}`;
const outro = `{"debtor":"d-42","cents":999}`;
console.log("1ª:      ", fase1(corpo));
console.log("clique 2:", fase1(corpo));
console.log("commit:  ", fase2());
console.log("retry:   ", fase1(trocado));
console.log("outro:   ", fase1(outro));
console.log("cobranças no banco:", linhas);
```

```output
1ª:       dono
clique 2: 409
commit:   201 id=1
retry:    replay 201 id=1
outro:    422
cobranças no banco: 1
```

```notes
12 = "Pares ordenados. Este corpo é plano."
36 = "O `!` cala o compilador."
```

```kotlin name=cobrancas.kt
import java.security.MessageDigest

data class Chave(val hash: String, val resp: String? = null)

val chaves = HashMap<String, Chave>()
var linhas = 0

// SHA-256 do corpo com os campos em ordem
fun hashCorpo(corpo: Map<String, Any>): String {
    val md = MessageDigest.getInstance("SHA-256")
    val canonico = corpo.toSortedMap().toString()
    return md.digest(canonico.toByteArray())
        .joinToString("") { "%02x".format(it) }
}

// fase 1: commit curto, chave EM ANDAMENTO
fun fase1(corpo: Map<String, Any>): String {
    val hash = hashCorpo(corpo)
    val antiga = chaves.putIfAbsent("k1", Chave(hash))
        ?: return "dono"
    if (antiga.hash != hash) return "422"
    return antiga.resp?.let { "replay $it" } ?: "409"
}

// fase 2: cobranca + outbox + chave CONCLUIDA, um commit
fun fase2(): String {
    val resp = "201 id=${++linhas}"
    chaves["k1"] = chaves.getValue("k1").copy(resp = resp)
    return resp
}

fun main() {
    val corpo = mapOf("devedor" to "d-42", "centavos" to 159)
    val trocado = mapOf("centavos" to 159, "devedor" to "d-42")
    val outro = mapOf("devedor" to "d-42", "centavos" to 999)
    println("primeira:  ${fase1(corpo)}")
    println("clique 2:  ${fase1(corpo)}")
    println("commit:    ${fase2()}")
    println("reenvio:   ${fase1(trocado)}")
    println("outro:     ${fase1(outro)}")
    println("cobrancas no banco: $linhas")
}
```

```output
primeira:  dono
clique 2:  409
commit:    201 id=1
reenvio:   replay 201 id=1
outro:     422
cobrancas no banco: 1
```

```notes
19 = "Aqui o mapa faz o papel da chave única do banco. No capítulo 2 isso vira INSERT ... ON CONFLICT."
16 = "O porquê das duas fases é o capítulo 3."
33 = "Centavos inteiros: `Double` não guarda 0,10 exato."
34 = "Mesmo hash: replay."
```

# Quem desempata é o banco

- Checar e depois inserir tem janela de corrida; a chave única e o INSERT ... ON CONFLICT DO NOTHING fecham a janela.
- Uma linha afetada significa que a chave é minha; zero, que eu leio a linha e respondo 409, 422 ou replay.
- Um lock ou um mapa em memória só protege um processo, não três réplicas.

## ideia.md

```md
# Quem desempata é o banco
Entre o SELECT e o INSERT em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) há uma janela: duas requisições passam juntas. Teste sequencial passa; o duplo clique falha.
A chave primária é (client_id, key). O `INSERT ... ON CONFLICT DO NOTHING` informa as linhas afetadas.
1 linha: a chave é minha e eu processo. 0 linhas: leio a linha existente e respondo 409, 422 ou replay.
Gravar a chave só depois de processar também duplica: as duas processam, e a segunda só falha no fim.
Um lock ou mapa na aplicação protege um processo; só o banco enxerga todas as réplicas.
```

```notes
3 = "No Spring, JdbcClient.sql(...).update() devolve as linhas afetadas: 1 ou 0."
```

```go name=ideia.go
// Quem desempata é o banco
package main

// Entre o SELECT e o INSERT em SQL (Structured Query
// Language, Linguagem de Consulta Estruturada) há uma
// janela: duas requisições passam juntas. Teste
// sequencial passa; o duplo clique falha.
// A chave primária é (client_id, key).
// O INSERT ... ON CONFLICT DO NOTHING informa as
// linhas afetadas.
// 1 linha: a chave é minha e eu processo.
// 0 linhas: leio a linha e respondo 409, 422 ou replay.
// Gravar a chave depois de processar duplica:
// as duas processam antes da falha.
// Um lock na aplicação protege um processo;
// o banco vê todas as réplicas.
```

```notes
10 = "No pgx, RowsAffected() do Exec diz 1 ou 0."
```

```python name=ideia.md
# Quem desempata é o banco
Entre o SELECT e o INSERT em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) há uma janela: duas requisições passam juntas. Teste sequencial passa; o duplo clique falha.
A chave primária é (client_id, key). O `INSERT ... ON CONFLICT DO NOTHING` informa as linhas afetadas.
1 linha: a chave é minha e eu processo. 0 linhas: leio a linha existente e respondo 409, 422 ou replay.
Gravar a chave só depois de processar também duplica: as duas processam, e a segunda só falha no fim.
Um lock ou mapa na aplicação protege um processo; só o banco enxerga todas as réplicas.
```

```notes
3 = "No SQLAlchemy, o `insert()` de `sqlalchemy.dialects.postgresql` tem `on_conflict_do_nothing()`, e o `rowcount` do resultado é 1 ou 0."
```

```typescript name=ideia.md
# Quem desempata é o banco
Entre o SELECT e o INSERT em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) há uma janela: duas requisições passam juntas. Teste sequencial passa; o duplo clique falha.
A chave primária é (client_id, key). O `INSERT ... ON CONFLICT DO NOTHING` informa as linhas afetadas.
1 linha: a chave é minha e eu processo. 0 linhas: leio a linha existente e respondo 409, 422 ou replay.
Gravar a chave só depois de processar também duplica: as duas processam, e a segunda só falha no fim.
Um lock ou mapa na aplicação protege um processo; só o banco enxerga todas as réplicas.
```

```notes
3 = "No `pg`, `result.rowCount` traz 1 ou 0."
```

```kotlin name=ideia.md
# Quem desempata é o banco
Entre o SELECT e o INSERT em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) há uma janela: duas requisições passam juntas. Teste sequencial passa; o duplo clique falha.
A chave primária é (client_id, key). O `INSERT ... ON CONFLICT DO NOTHING` informa as linhas afetadas.
1 linha: a chave é minha e eu processo. 0 linhas: leio a linha existente e respondo 409, 422 ou replay.
Gravar a chave só depois de processar também duplica: as duas processam, e a segunda só falha no fim.
Um lock ou mapa na aplicação protege um processo; só o banco enxerga todas as réplicas.
```

```notes
3 = "No JDBC, `executeUpdate()` devolve as linhas afetadas: 1 ou 0."
```

```panel
kind = "flow"
title = "Duas requisições, no mesmo milissegundo"
steps = [
  "A: INSERT da chave → 1 linha",
  "B: INSERT da chave → 0 linhas",
  ["B: SELECT da chave", "IN_PROGRESS → 409"],
  "A: processa e conclui",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-replicas.log

{{quiz:c2-incident-1}}

# Duas fases e a chave presa

- Uma transação só evita duplicata, mas o segundo insert bloqueia no índice único e prende uma conexão do pool.
- A fase 1 confirma a chave como em andamento; a fase 2 grava cobrança, outbox e concluída num commit só; a chamada ao provedor fica entre as duas.
- Uma chave presa é liberada no finally, ou retomada por um update que só uma requisição consegue ganhar.

## ideia.md

```md
# Duas fases, uma chave presa
Uma transação só não duplica, mas o segundo insert espera no índice único: sem 409 rápido, e uma conexão do pool fica presa.
Fase 1: insere a chave IN_PROGRESS e faz COMMIT. Quem chega depois vê na hora: 409.
Fase 2: cobrança + outbox + chave DONE num COMMIT só, então nunca existe cobrança com a chave em andamento. A chamada ao **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento) fica entre as duas, fora de transação.
O preço é a chave presa. Exceção: libere no `finally`. Processo morto: retome com um UPDATE que só uma requisição ganha.
```

```notes
5 = "Quem retoma renova o updated_at; o teste de \"presa há N segundos\" lê esse campo, então um segundo que tente logo depois não casa."
```

```go name=ideia.go
// Duas fases, uma chave presa
package main

// Uma tx só não duplica, mas o segundo insert
// espera no índice único, prendendo uma
// conexão.
// Fase 1: insere a chave IN_PROGRESS e faz COMMIT.
// Quem chega depois vê na hora: 409.
// Fase 2: cobrança, outbox e chave DONE
// num COMMIT só.
// O PSP (Payment Service Provider, Provedor
// de Serviços de Pagamento) é chamado entre elas, fora de
// transação.
// O preço é a chave presa.
// Erro: libere com defer.
// Processo morto: um UPDATE retoma, e só uma
// requisição ganha.
```

```notes
17 = "Retomar renova o updated_at; um segundo não casa mais."
```

```panel
kind = "flow"
title = "Onde cabe a chamada ao provedor"
steps = [
  "Fase 1: INSERT da chave IN_PROGRESS → COMMIT",
  ["chama o PSP", "sem transação aberta"],
  "Fase 2: cobrança + outbox + chave DONE → COMMIT",
]
```

## incidente-pool.log

{{quiz:c3-incident-1}}

## DuasFases.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class DuasFases {
    record Row(boolean done) {}
    static Map<String, Row> keys =
        new ConcurrentHashMap<>();
    static AtomicInteger charges =
        new AtomicInteger();

    static int create(String key, boolean fail)
            throws Exception {
        var mine = new Row(false);
        var old = keys.putIfAbsent(key, mine);
        if (old != null) return old.done() ? 201 : 409;
        try {
            Thread.sleep(50); // PSP call, no transaction
            if (fail) throw new IllegalStateException();
            charges.incrementAndGet();
            keys.put(key, new Row(true));
            return 201;
        } catch (IllegalStateException e) {
            return 503;
        } finally {
            keys.remove(key, mine);
        }
    }

    public static void main(String[] a) throws Exception {
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            var fs = new ArrayList<Future<Integer>>();
            for (int i = 0; i < 20; i++)
                fs.add(ex.submit(
                    () -> create("k1", false)));
            var by = new TreeMap<Integer, Integer>();
            for (var f : fs)
                by.merge(f.get(), 1, Integer::sum);
            System.out.println(by);
        }
        System.out.println("charges: " + charges);
        System.out.println("phase 2 fails: "
            + create("k2", true));
        System.out.println("retry, same key: "
            + create("k2", false));
        System.out.println("charges: " + charges);
    }
}
```

```output
{201=1, 409=19}
charges: 1
phase 2 fails: 503
retry, same key: 201
charges: 2
```

```notes
15 = "Fase 1: transação curta, já confirmada."
26 = "Remove só se ainda for a minha linha. Sem isso, o cliente recebe 409 para sempre."
```

```go name=duas_fases.go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

type linha struct{ pronta bool }

var (
	chaves    sync.Map
	cobrancas atomic.Int64
)

func criar(chave string, falha bool) int {
	minha := &linha{}
	antiga, existe := chaves.LoadOrStore(chave, minha)
	if existe {
		if antiga.(*linha).pronta {
			return 201
		}
		return 409
	}
	defer chaves.CompareAndDelete(chave, minha)
	time.Sleep(50 * time.Millisecond) // PSP, sem transação
	if falha {
		return 503
	}
	cobrancas.Add(1)
	chaves.Store(chave, &linha{pronta: true})
	return 201
}

func main() {
	codigos := make(chan int, 20)
	var wg sync.WaitGroup
	for range 20 {
		wg.Go(func() { codigos <- criar("k1", false) })
	}
	wg.Wait()
	close(codigos)
	por := map[int]int{}
	for c := range codigos {
		por[c]++
	}
	fmt.Println(por)
	fmt.Println("cobranças:", cobrancas.Load())
	fmt.Println("fase 2 falha:", criar("k2", true))
	fmt.Println("retry, mesma chave:", criar("k2", false))
	fmt.Println("cobranças:", cobrancas.Load())
}
```

```output
map[201:1 409:19]
cobranças: 1
fase 2 falha: 503
retry, mesma chave: 201
cobranças: 2
```

```notes
19 = "Fase 1: curta, já com commit."
26 = "Remove só a minha linha, em todo return; senão, 409 eterno."
```

```python name=duas_fases.py
import asyncio
from collections import Counter
from dataclasses import dataclass


@dataclass(frozen=True)
class Linha:
    concluida: bool


chaves: dict[str, Linha] = {}
cobrancas = 0


async def criar(chave: str, falhar: bool) -> int:
    global cobrancas
    minha = Linha(concluida=False)
    antiga = chaves.setdefault(chave, minha)
    if antiga is not minha:
        return 201 if antiga.concluida else 409
    try:
        await asyncio.sleep(0.05)  # PSP, sem transação
        if falhar:
            raise ConnectionError("PSP fora")
        cobrancas += 1
        chaves[chave] = Linha(concluida=True)
        return 201
    except ConnectionError:
        return 503
    finally:
        if chaves.get(chave) is minha:
            del chaves[chave]


async def principal() -> None:
    codigos = await asyncio.gather(
        *(criar("k1", False) for _ in range(20)))
    print(dict(sorted(Counter(codigos).items())))
    print("cobranças:", cobrancas)
    print("fase 2 falha:", await criar("k2", True))
    print("retry, mesma chave:", await criar("k2", False))
    print("cobranças:", cobrancas)


asyncio.run(principal())
```

```output
{201: 1, 409: 19}
cobranças: 1
fase 2 falha: 503
retry, mesma chave: 201
cobranças: 2
```

```notes
18 = "Fase 1: transação curta, já confirmada. Sem `await` antes, ninguém entra no meio."
30 = "Apaga só a minha linha não terminada; sem isso, 409 para sempre."
```

```typescript name=duas-fases.ts
import { setTimeout as esperar } from "node:timers/promises";

const chaves = new Map<string, "IN_PROGRESS" | "DONE">();
let cobrancas = 0;
let pspFora = false;

async function chamarPsp(): Promise<boolean> {
  await esperar(5);
  return !pspFora;
}

async function criar(chave: string): Promise<number> {
  // fase 1: atômica numa thread só, sem await dentro
  if (chaves.has(chave)) {
    return chaves.get(chave) === "DONE" ? 201 : 409;
  }
  chaves.set(chave, "IN_PROGRESS");
  // no meio: a chamada ao provedor, sem transação aberta
  if (!(await chamarPsp())) {
    chaves.delete(chave); // libera a chave para o retry
    return 503;
  }
  // fase 2: cobrança + outbox + DONE, um commit
  cobrancas++;
  chaves.set(chave, "DONE");
  return 201;
}

const cliques = Array.from({ length: 20 }, () => criar("k1"));
const contagem: Record<number, number> = {};
for (const status of await Promise.all(cliques)) {
  contagem[status] = (contagem[status] ?? 0) + 1;
}
console.log(contagem);
console.log("cobranças:", cobrancas);

pspFora = true;
console.log("fase 2 falha:", await criar("k2"));
pspFora = false;
console.log("retry, mesma chave:", await criar("k2"));
console.log("cobranças:", cobrancas);
```

```output
{ '201': 1, '409': 19 }
cobranças: 1
fase 2 falha: 503
retry, mesma chave: 201
cobranças: 2
```

```notes
14 = "Sem `await` no meio, nada entra. Só num processo."
20 = "Falhou: libere a chave."
```

```kotlin name=duas_fases.kt
import java.io.IOException
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.*

class Linha(val concluida: Boolean)

val chaves = ConcurrentHashMap<String, Linha>()
var cobrancas = 0

suspend fun criar(chave: String, falhar: Boolean): Int {
    val minha = Linha(concluida = false)
    val antiga = chaves.putIfAbsent(chave, minha)
    if (antiga != null) return if (antiga.concluida) 201 else 409
    return try {
        delay(50) // chamada ao PSP, sem transacao
        if (falhar) throw IOException("PSP fora")
        cobrancas++
        chaves[chave] = Linha(concluida = true)
        201
    } catch (e: IOException) {
        503
    } finally {
        chaves.remove(chave, minha)
    }
}

fun main() = runBlocking {
    val codigos = List(20) { async { criar("k1", false) } }
        .awaitAll()
    println(codigos.groupingBy { it }.eachCount().toSortedMap())
    println("cobrancas: $cobrancas")
    println("fase 2 falha: ${criar("k2", true)}")
    println("reenvio, mesma chave: ${criar("k2", false)}")
    println("cobrancas: $cobrancas")
}
```

```output
{201=1, 409=19}
cobrancas: 1
fase 2 falha: 503
reenvio, mesma chave: 201
cobrancas: 2
```

```notes
12 = "Fase 1: já commitada."
23 = "Remove só a minha linha."
```

# Prove no PostgreSQL de verdade

- Testo no PostgreSQL com Testcontainers porque ON CONFLICT e locks são comportamento do banco; o H2 pode passar enquanto a produção falha.
- Vinte tarefas com uma chave, soltas por um latch; afirmo uma linha, não quantos 409.
- Vi o teste falhar contra o check-then-insert ingênuo antes de confiar nele.

## ideia.md

```md
# Prove no banco de verdade
Testo com PostgreSQL no Testcontainers, não H2: ON CONFLICT, chave única sob concorrência e as migrations são comportamento do PostgreSQL.
No Spring Boot, `@ServiceConnection` liga o container ao DataSource com uma anotação.
O teste: 20 threads concorrentes, uma chave, soltas por um latch; depois contar as linhas no banco.
Afirmo o invariante (uma linha, um id de cobrança), não quantos 409: isso depende do tempo.
Depois faço o teste falhar na versão ingênua. Um teste que nunca vi falhar não prova nada.
O que quebrou, com os números, vai no docs/diario.md: é a história de entrevista.
```

```notes
3 = "URL, usuário e senha do container viram o DataSource. O container é reaproveitado entre classes."
5 = "Quem chega depois da 1ª terminar recebe replay, não 409."
```

```go name=ideia.go
// Prove no banco de verdade
package main

// Testo com PostgreSQL no Testcontainers, não um fake:
// ON CONFLICT, chave única sob concorrência e as
// migrations são comportamento do PostgreSQL.
// No testcontainers-go, postgres.Run sobe o contêiner e
// ConnectionString entrega o endereço ao pgx.
// O teste: 20 goroutines, uma chave, soltas ao fechar um
// channel; depois contar as linhas no banco.
// Afirmo o invariante (uma linha, um id de cobrança),
// não quantos 409: isso depende do tempo.
// Depois faço o teste falhar na versão ingênua.
// Um teste que nunca vi falhar não prova nada.
// O que quebrou, com os números, vai no docs/diario.md:
// é a história
// de entrevista.
```

```notes
7 = "Suba uma vez, no TestMain."
12 = "Quem chega tarde recebe replay."
```

```python name=ideia.md
# Prove no banco de verdade
Testo com PostgreSQL no Testcontainers, não SQLite: ON CONFLICT, chave única sob concorrência e as migrations são comportamento do PostgreSQL.
No pytest, uma fixture de escopo de sessão sobe o container, e a aplicação recebe dela a URL.
O teste: 20 threads concorrentes, uma chave, soltas juntas por uma barreira; depois contar as linhas no banco.
Afirmo o invariante (uma linha, um id de cobrança), não quantos 409: isso depende do tempo.
Depois faço o teste falhar na versão ingênua. Um teste que nunca vi falhar não prova nada.
O que quebrou, com os números, vai no docs/diario.md: é a história de entrevista.
```

```notes
3 = "O `PostgresContainer` vem do pacote `testcontainers`; sobrescreva a dependência do FastAPI que abre a sessão."
5 = "Quem chega depois da 1ª terminar recebe replay, não 409."
```

```typescript name=ideia.md
# Prove no banco de verdade
Testo com PostgreSQL no Testcontainers, não com um substituto em memória: ON CONFLICT, chave única sob concorrência e as migrations são comportamento do PostgreSQL.
O `PostgreSqlContainer` sobe o banco, e a aplicação recebe a URL de conexão dele.
O teste: 20 requisições concorrentes, uma chave, disparadas juntas; depois contar as linhas no banco.
Afirmo o invariante (uma linha, um id de cobrança), não quantos 409: isso depende do tempo.
Depois faço o teste falhar na versão ingênua. Um teste que nunca vi falhar não prova nada.
O que quebrou, com os números, vai no docs/diario.md: é a história de entrevista.
```

```notes
3 = "Vem de `@testcontainers/postgresql`; o `getConnectionUri()` vai para o `new pg.Pool`."
5 = "Quem chega depois da 1ª terminar recebe replay, não 409."
```

```kotlin name=ideia.md
# Prove no banco de verdade
Testo com PostgreSQL no Testcontainers, não H2: ON CONFLICT, chave única sob concorrência e as migrations são comportamento do PostgreSQL.
O Exposed conecta na URL do container.
O teste: 20 threads concorrentes, uma chave, soltas por um latch; depois contar as linhas no banco.
Afirmo o invariante (uma linha, um id de cobrança), não quantos 409: isso depende do tempo.
Depois faço o teste falhar na versão ingênua. Um teste que nunca vi falhar não prova nada.
O que quebrou, com os números, vai no docs/diario.md: é a história de entrevista.
```

```notes
3 = "`PostgreSQLContainer` é Java, chamado do Kotlin."
```

```panel
kind = "list"
title = "Interleaving varies, the invariant does not"
items = [
  "Pode afirmar: 1 linha, 1 id de cobrança.",
  "Não pode afirmar: o número exato de 409.",
]
```

## VerFalhar.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.Consumer;

public class VerFalhar {
    static int run(Consumer<AtomicInteger> op)
            throws Exception {
        var rows = new AtomicInteger();
        var go = new CountDownLatch(1);
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 20; i++)
                ex.submit(() -> {
                    go.await(); // all leave together
                    op.accept(rows);
                    return null;
                });
            go.countDown();
        }
        return rows.get();
    }

    public static void main(String[] a) throws Exception {
        var m1 = new ConcurrentHashMap<String, Boolean>();
        int n = run(rows -> {
            if (!m1.containsKey("k")) { // check...
                pause(); // the race window
                m1.put("k", true); // ...then insert
                rows.incrementAndGet();
            }
        });
        System.out.println(n > 1
            ? "naive: duplicates found"
            : "naive: no duplicate");

        var m2 = new ConcurrentHashMap<String, Boolean>();
        int r = run(rows -> {
            if (m2.putIfAbsent("k", true) == null)
                rows.incrementAndGet();
        });
        System.out.println("atomic: rows=" + r);
    }

    static void pause() {
        try { Thread.sleep(20); }
        catch (InterruptedException e) { }
    }
}
```

```output
naive: duplicates found
atomic: rows=1
```

```notes
15 = "Todas esperam aqui e saem juntas. Sem ele, as primeiras terminam antes das últimas começarem."
27 = "É o existsByKey + save do capítulo 2."
```

```go name=ver_falhar.go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

func rodar(op func(linhas *atomic.Int64)) int64 {
	var linhas atomic.Int64
	largada := make(chan struct{})
	var wg sync.WaitGroup
	for range 20 {
		wg.Go(func() {
			<-largada // todas saem juntas
			op(&linhas)
		})
	}
	close(largada)
	wg.Wait()
	return linhas.Load()
}

func main() {
	var ingenuo, seguro sync.Map
	n := rodar(func(linhas *atomic.Int64) {
		if _, ok := ingenuo.Load("k"); !ok { // checa...
			time.Sleep(20 * time.Millisecond) // a janela
			ingenuo.Store("k", true)          // ...e insere
			linhas.Add(1)
		}
	})
	if n > 1 {
		fmt.Println("ingênuo: achou duplicata")
	} else {
		fmt.Println("ingênuo: sem duplicata")
	}

	r := rodar(func(linhas *atomic.Int64) {
		if _, ok := seguro.LoadOrStore("k", true); !ok {
			linhas.Add(1)
		}
	})
	fmt.Println("atômico: linhas =", r)
}
```

```output
ingênuo: achou duplicata
atômico: linhas = 1
```

```notes
16 = "Todas esperam aqui e saem juntas."
28 = "SELECT e INSERT do capítulo 2: o par não é seguro."
```

```python name=ver_falhar.py
import threading
import time
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor


def rodar(operacao: Callable[[list[int]], None]) -> int:
    linhas: list[int] = []
    largada = threading.Barrier(20)

    def trabalho() -> None:
        largada.wait()  # todas saem juntas
        operacao(linhas)

    with ThreadPoolExecutor(max_workers=20) as grupo:
        for _ in range(20):
            grupo.submit(trabalho)
    return len(linhas)


chaves_ingenuas: dict[str, object] = {}


def ingenua(linhas: list[int]) -> None:
    if "k" not in chaves_ingenuas:  # checa...
        time.sleep(0.02)  # a janela da corrida
        chaves_ingenuas["k"] = True  # ...depois insere
        linhas.append(1)


chaves_seguras: dict[str, object] = {}


def atomica(linhas: list[int]) -> None:
    minha = object()
    if chaves_seguras.setdefault("k", minha) is minha:
        linhas.append(1)


print("ingenua: achou duplicata" if rodar(ingenua) > 1
      else "ingenua: sem duplicata")
print(f"atomica: linhas={rodar(atomica)}")
```

```output
ingenua: achou duplicata
atomica: linhas=1
```

```notes
12 = "Todas esperam aqui e saem juntas. Sem ela, as primeiras terminam antes das últimas começarem."
25 = "É a consulta seguida do insert do capítulo 2."
```

```typescript name=ver-falhar.ts
import { setTimeout as esperar } from "node:timers/promises";

// cada requisição confere a chave e depois grava
async function ingenuo(vistas: Set<string>): Promise<number> {
  if (vistas.has("k1")) return 0;
  await esperar(1); // a ida e volta ao banco
  vistas.add("k1");
  return 1; // uma linha gravada
}

// conferir e gravar num passo só, como ON CONFLICT
async function atomico(vistas: Set<string>): Promise<number> {
  const antes = vistas.size;
  vistas.add("k1");
  const gravou = vistas.size - antes;
  await esperar(1);
  return gravou;
}

type Criar = (vistas: Set<string>) => Promise<number>;

async function disparar(criar: Criar): Promise<number> {
  const vistas = new Set<string>();
  const envios = Array.from({ length: 20 }, () => criar(vistas));
  const linhas = await Promise.all(envios);
  return linhas.reduce((soma, n) => soma + n, 0);
}

const sujo = (await disparar(ingenuo)) > 1;
console.log(sujo
  ? "ingênuo: achou duplicata" : "ingênuo: ok");
const unicas = await disparar(atomico);
console.log(`atômico: linhas=${unicas}`);
```

```output
ingênuo: achou duplicata
atômico: linhas=1
```

```notes
6 = "Toda requisição confere antes de qualquer uma gravar."
13 = "Nenhum `await` até a gravação terminar: um passo só, do ponto de vista das outras requisições."
```

```kotlin name=ver_falhar.kt
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicInteger
import kotlin.concurrent.thread

fun corrida(op: (AtomicInteger) -> Unit): Int {
    val linhas = AtomicInteger()
    val largada = CountDownLatch(1)
    val todas = List(20) {
        thread {
            largada.await() // todas saem juntas
            op(linhas)
        }
    }
    largada.countDown()
    todas.forEach { it.join() }
    return linhas.get()
}

fun main() {
    val m1 = ConcurrentHashMap<String, Boolean>()
    val n = corrida { linhas ->
        if (!m1.containsKey("k")) { // verifica...
            Thread.sleep(20) // a janela da corrida
            m1["k"] = true // ...e depois insere
            linhas.incrementAndGet()
        }
    }
    println(
        if (n > 1) "ingenuo: achou duplicata"
        else "ingenuo: sem duplicata")

    val m2 = ConcurrentHashMap<String, Boolean>()
    val r = corrida { linhas ->
        if (m2.putIfAbsent("k", true) == null)
            linhas.incrementAndGet()
    }
    println("atomico: linhas=$r")
}
```

```output
ingenuo: achou duplicata
atomico: linhas=1
```

```notes
11 = "Todas saem juntas."
23 = "Consulta e insert do capítulo 2."
```

## incidente-ci.log

{{quiz:c4-incident-1}}

# Mais fundo: Spring Boot 4 e o que o entrevistador cava

- O Boot 4 separou a autoconfiguração em módulos: sem o spring-boot-starter-flyway, a biblioteca está no classpath mas nada a executa.
- O Flyway é dono do esquema; o Hibernate só valida.
- Respondo o que mudou no Boot 4 com o que me mordeu, não com uma lista.

## incidente-flyway.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# O que mudou no Boot 4, com uma história
A autoconfiguração agora é modular: um módulo e um starter por tecnologia.
O Flyway pede `spring-boot-starter-flyway`, mais `flyway-database-postgresql`. O `flyway-core` sozinho é só um jar.
Por baixo: Spring Framework 7, Jakarta EE 11, Jackson 3. Novos: `RestTestClient`, `@Retryable` e `@ConcurrencyLimit` no core.
O Flyway é dono do esquema; o Hibernate só valida (`ddl-auto: validate`).
`problemdetails.enabled=true` muda só os erros que o **MVC** (Model-View-Controller, Modelo-Visão-Controlador) trata sozinho; o `@RestControllerAdvice` segue com as exceções de domínio.
Em entrevista, responda com o que mordeu você, não com uma lista.
```

```panel
kind = "table"
title = "Boot 3 → Boot 4"
header = ["Boot 3", "Boot 4"]
rows = [
  ["flyway-core", "spring-boot-starter-flyway"],
  ["TestRestTemplate / WebTestClient", "RestTestClient"],
  ["Resilience4j para retry simples", "@Retryable no core"],
]
```

# Mais fundo: upgrades, migrations e o que o entrevistador cava {track=go}

- A linha go do go.mod escolhe a versão da linguagem e os padrões do runtime: um toolchain mais novo sozinho não os liga.
- Arquivos SQL embutidos com go:embed são só bytes: o código precisa aplicá-los antes de o servidor escutar.
- Respondo o que mudou num upgrade com o que me mordeu, não com uma lista.

## incidente-lembretes.log

{{quiz:c5-incident-3}}

## ideia.md

```md
# O que mudou num upgrade, com uma história
A linha `go` do go.mod decide a versão da linguagem e os padrões do runtime do módulo. Um toolchain ou uma imagem mais nova sozinha mantém os antigos.
Desde o Go 1.22, cada volta de um `for` tem a própria variável. Com uma linha `go` mais antiga, as closures criadas no laço ainda dividem uma só.
`//go:embed migrations/*.sql` põe os arquivos SQL dentro do binário, num `embed.FS`. Nada os executa sozinho: na subida, aplique em ordem os que ainda não constam numa tabela de versões.
Com várias réplicas, pegue um advisory lock do PostgreSQL (`pg_advisory_lock`) antes de migrar.
Em entrevista, responda com o que mordeu você, não com uma lista.
```

```panel
kind = "table"
title = "O que um upgrade não muda sozinho"
header = ["Você mudou", "Segue igual"]
rows = [
  ["a imagem para golang:1.27", "a linha go do go.mod"],
  ["a linha go do go.mod", "as versões no require"],
  ["um arquivo em migrations/", "o banco, até o código aplicar"],
]
```

# Mais fundo: atualizações, Alembic e o que o entrevistador cava {track=python}

- O Pydantic 2 é uma reescrita: nomes e regras de validação mudaram, então payloads antigos precisam de teste.
- O Alembic guarda o histórico do esquema em scripts versionados; os modelos do SQLAlchemy sozinhos não mudam um banco que já existe.
- Respondo o que mudou numa atualização com o que me mordeu, não com uma lista.

## incidente-alembic.log

{{quiz:c5-incident-2}}

## ideia.md

```md
# Atualizações que mordem, com uma história
O Pydantic 2 muda regras e nomes: `.dict()` virou `model_dump()`.
No FastAPI, o `lifespan` substitui o `on_event`, que está obsoleto.
O **Alembic** guarda um script por mudança de esquema; `alembic upgrade head` aplica os pendentes.
`alembic revision --autogenerate` compara modelos e banco e escreve um rascunho: leia antes de usar.
Em entrevista, responda com o que mordeu você, não com uma lista.
```

```panel
kind = "table"
title = "Pydantic 1 → 2"
header = ["Pydantic 1", "Pydantic 2"]
rows = [
  [".dict()", "model_dump()"],
  ["@validator", "@field_validator"],
  ["orm_mode", "from_attributes"],
  ["BaseSettings no pydantic", "o pacote pydantic-settings"],
]
```

# Mais fundo: tipos na execução e o que o entrevistador cava {track=js-ts}

- O Node 26 roda um arquivo .ts apagando os tipos: nada é conferido ali, então a checagem de tipos é um passo separado do CI.
- O Node só apaga: sintaxe de TypeScript que exigiria JavaScript novo faz ele recusar o arquivo.
- Na execução, o corpo é o que o cliente mandou: dê um JSON Schema a cada rota.
- O validador tem opções próprias: mande um corpo errado e veja o que o handler recebe.

## incidente-ts.log

{{quiz:c5-incident-4}}

## ideia.md

```md
# Os tipos somem, os dados não
O Node 26 roda um arquivo `.ts` tirando os tipos: nenhum deles é conferido durante a execução.
O `tsc` e o Node respondem perguntas diferentes, então o **CI** (Continuous Integration, Integração Contínua) roda também o `tsc --noEmit`.
Um tipo no corpo da requisição é uma promessa que ninguém confere. Um JSON Schema na rota é conferido em toda requisição.
Por padrão o validador do Fastify edita o que valida. Mande valores errados num teste e leia o que o handler recebe de verdade.
Em entrevista, responda com o que mordeu você, não com uma lista.
```

```panel
kind = "table"
title = "Quem olha os tipos"
header = ["Etapa", "O que faz com os tipos"]
rows = [
  ["o editor e o `tsc`", "confere"],
  ["o Node rodando um .ts", "apaga"],
  ["um JSON Schema na rota", "confere os dados, na execução"],
]
```

# Mais fundo: troca de biblioteca e o que o entrevistador cava {track=kotlin}

- Trocar de biblioteca também é upgrade: a nova tem os próprios padrões, então compare corpos reais antes e depois.
- O Ktor não roda migrations por você: chame o Flyway você mesmo, antes de o servidor subir.
- Respondo o que mudou num upgrade com o que me mordeu, não com uma lista.

## incidente-json.log

{{quiz:c5-incident-5}}

## ideia.md

```md
# O que mudou numa troca, com uma história
Sair do Jackson para o kotlinx.serialization pode manter as classes e ainda mudar as regras.
O que o `Json` escreve e o que ele aceita são configurações, como `encodeDefaults`, `ignoreUnknownKeys` e `explicitNulls`.
O `json()` do Ktor e um `Json { }` seu não partem das mesmas configurações.
O Exposed 1.0 mudou os pacotes para `org.jetbrains.exposed.v1`.
O **Flyway** é dono do esquema, e o `embeddedServer` do Ktor não o chama por você.
Em entrevista, responda com o que mordeu você, não com uma lista.
```

```panel
kind = "table"
title = "O que conferir antes e depois da troca"
header = ["O quê", "Como"]
rows = [
  ["corpos de resposta", "guarde reais e compare"],
  ["requisições de clientes antigos", "repita no código novo"],
  ["o esquema do banco", "migre uma cópia primeiro"],
]
```
