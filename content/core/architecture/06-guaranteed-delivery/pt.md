+++
title = "Entrega garantida: idempotência e outbox"
npc = "Dona Hildegarda Canhoto"
hello = [
  "Todo barril que eu levo de ilha em ilha volta com o canhoto assinado.",
  "Se o canhoto não volta, eu levo de novo. Quem recebe que saiba lidar com barril repetido.",
]
after = "Repetir pode. Estragar, não. Leve isso no bolso junto com o canhoto."

[techniques.absolute-value-effect]
name = "Gravar o valor, não o delta"
desc = "Para a mesma mensagem entregue duas vezes: grave o resultado (SET status = 'PAGO') em vez do delta (saldo = saldo - 120), e reaplicar não muda nada. Não protege contra valor velho gravado por cima do novo."

[techniques.kafka-exactly-once-boundary]
name = "Exactly-once só dentro do Kafka"
desc = "Transação Kafka com read_committed cobre tópicos e offsets; gravação no banco, API ou e-mail continua at-least-once e precisa de idempotência."

[techniques.pending-by-state]
name = "Relay busca por estado"
desc = "O relay da outbox lê WHERE publicado_em IS NULL, não id > último: a ordem de commit não é a ordem dos ids, e o cursor pula evento."
+++

# Confirmar antes ou depois

- Todo consumidor faz o efeito e confirma ao broker. São dois sistemas, então as duas coisas não são atômicas.
- Ack antes é at-most-once e perde. Ack depois é at-least-once e repete. Em evento de negócio, repetir é o mal menor.
- A duplicata vem de queda, rebalance, timeout de ack, retry do produtor e replay manual: o efeito precisa aguentar.
- Quando der, gravo o valor final (status = 'PAGO'), nunca o delta (saldo - 120). Reaplicar fica inofensivo.

## ideia.md

```md
# Confirmar antes ou depois
- O consumidor faz o **efeito** (grava a cobrança) e **confirma**: ack no RabbitMQ, commit do offset no Kafka.
- São dois sistemas: não dá para fazer os dois de forma atômica.
- **Ack antes** é **at-most-once**: caiu no meio, a mensagem se perde.
- **Ack depois** é **at-least-once**: caiu entre o efeito e o ack, ela volta.
- Perder é pior que repetir: em evento de negócio, o padrão é at-least-once.
**Repetir pode, estragar não.** Como o porteiro que confere o número do boleto: "esse já chegou".
```

```notes
2 = "O auto commit roda dentro do `poll()` e confirma o que o poll anterior entregou: num loop síncrono, lote já processado."
5 = "A duplicata não vem só de queda: rebalance do Kafka, timeout de ack, retry do produtor e replay manual também reentregam."
```

```python name=ideia.md
# Confirmar antes ou depois
- O consumidor faz o **efeito** (grava a cobrança) e **confirma**: ack no RabbitMQ, commit do offset no Kafka.
- São dois sistemas: não dá para fazer os dois de forma atômica.
- **Ack antes** é **at-most-once**: caiu no meio, a mensagem se perde.
- **Ack depois** é **at-least-once**: caiu entre o efeito e o ack, ela volta.
- Perder é pior que repetir: em evento de negócio, o padrão é at-least-once.
**Repetir pode, estragar não.**
```

```notes
2 = "No aiokafka o auto commit roda em segundo plano, não no `poll()`. Desligue-o e faça `commit()` depois do efeito."
5 = "Rebalance, timeout de ack, retry ou replay também reentregam."
```

```panel
kind = "flow"
title = "Onde a queda dói"
steps = [
  "recebe",
  "efeito",
  "COMMIT",
  "ack",
]
```

## Reentrega.java

```java
import java.util.*;

public class Reentrega {
    record Msg(String id, String pedido) {}

    public static void main(String[] args) {
        // caiu antes do ack: a mesma mensagem
        // chega duas vezes (at-least-once)
        var m = new Msg("msg-7f3a", "1001");
        var entregas = List.of(m, m);

        int saldo = 500;        // efeito em delta
        String status = "NOVO"; // valor absoluto
        Set<String> feitas = new HashSet<>();
        int cobrancas = 0;      // com id marcado

        for (Msg e : entregas) {
            saldo = saldo - 120;
            status = "PAGO";
            if (feitas.add(e.id())) cobrancas++;
        }
        System.out.println("entregas: "
            + entregas.size());
        System.out.println("saldo - 120: " + saldo
            + " (esperado 380)");
        System.out.println("status = PAGO: " + status);
        System.out.println("cobranças com id: "
            + cobrancas);
    }
}
```

```output
entregas: 2
saldo - 120: 260 (esperado 380)
status = PAGO: PAGO
cobranças com id: 1
```

```notes
18 = "Delta: cada entrega subtrai de novo."
19 = "Valor final: a 2ª escrita não muda nada."
```

```kotlin name=reentrega.kt
data class Msg(val id: String, val pedido: String)

fun main() {
    // caiu antes do ack: a mesma mensagem
    // chega duas vezes (at-least-once)
    val msg = Msg("msg-7f3a", "1001")
    val entregas = listOf(msg, msg)

    var saldo = 500    // efeito como delta
    var status = "NOVO" // valor absoluto
    val feitas = mutableSetOf<String>()
    var cobrancas = 0  // com o id marcado

    for (m in entregas) {
        saldo -= 120
        status = "PAGO"
        if (feitas.add(m.id)) cobrancas++
    }
    println("entregas: ${entregas.size}")
    println("saldo - 120: $saldo (esperado 380)")
    println("status = PAGO: $status")
    println("cobranças com id: $cobrancas")
}
```

```output
entregas: 2
saldo - 120: 260 (esperado 380)
status = PAGO: PAGO
cobranças com id: 1
```

```notes
15 = "Delta: cada entrega subtrai de novo."
16 = "Valor final: a 2ª escrita não muda nada."
```

```python name=reentrega.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Msg:
    id: str
    pedido: str


# caiu antes do ack: a mesma mensagem
# chega duas vezes (at-least-once)
msg = Msg("msg-7f3a", "1001")
entregas = [msg, msg]

saldo = 500       # efeito como delta
status = "NOVO"   # valor absoluto
feitas: set[str] = set()
cobrancas = 0     # com o id marcado

for e in entregas:
    saldo -= 120
    status = "PAGO"
    if e.id not in feitas:
        feitas.add(e.id)
        cobrancas += 1

print(f"entregas: {len(entregas)}")
print(f"saldo - 120: {saldo} (esperado 380)")
print(f"status = PAGO: {status}")
print(f"cobranças com id: {cobrancas}")
```

```output
entregas: 2
saldo - 120: 260 (esperado 380)
status = PAGO: PAGO
cobranças com id: 1
```

```notes
21 = "Delta: cada entrega desconta de novo."
22 = "Valor final: a 2ª escrita não muda nada."
```

```go name=reentrega.go
package main

import "fmt"

type msg struct{ id, pedido string }

func main() {
	// caiu antes do ack: a mesma mensagem
	// chega duas vezes (at-least-once)
	m := msg{"msg-7f3a", "1001"}
	entregas := []msg{m, m}

	saldo := 500     // efeito como delta
	status := "NOVO" // valor absoluto
	feitas := map[string]bool{}
	cobrancas := 0 // com o id marcado

	for _, e := range entregas {
		saldo -= 120
		status = "PAGO"
		if !feitas[e.id] {
			feitas[e.id] = true
			cobrancas++
		}
	}
	fmt.Println("entregas:", len(entregas))
	fmt.Println("saldo - 120:", saldo,
		"(esperado 380)")
	fmt.Println("status = PAGO:", status)
	fmt.Println("cobranças com id:", cobrancas)
}
```

```output
entregas: 2
saldo - 120: 260 (esperado 380)
status = PAGO: PAGO
cobranças com id: 1
```

```notes
19 = "Delta: cada entrega subtrai de novo."
20 = "Valor final: a 2ª escrita não muda nada."
```

```typescript name=reentrega.ts
type Msg = { id: string; pedido: string };

// caiu antes do ack: a mesma mensagem
// chega duas vezes (at-least-once)
const m: Msg = { id: "msg-7f3a", pedido: "1001" };
const entregas = [m, m];

let saldo = 500;        // efeito em delta
let status = "NOVO";    // valor absoluto
const feitas = new Set<string>();
let cobrancas = 0;      // com id marcado

for (const e of entregas) {
  saldo = saldo - 120;
  status = "PAGO";
  if (!feitas.has(e.id)) {
    feitas.add(e.id);
    cobrancas++;
  }
}
console.log(`entregas: ${entregas.length}`);
console.log(`saldo - 120: ${saldo} (esperado 380)`);
console.log(`status = PAGO: ${status}`);
console.log(`cobranças com id: ${cobrancas}`);
```

```output
entregas: 2
saldo - 120: 260 (esperado 380)
status = PAGO: PAGO
cobranças com id: 1
```

```notes
14 = "Delta: cada entrega subtrai de novo."
15 = "Valor final: a 2ª escrita não muda nada."
```

## incidente-rebalance.log

{{quiz:c1-incident-1}}

# A chave que diz "já chegou"

- O consumidor grava o id da mensagem numa tabela com PK, na mesma transação do efeito, com INSERT ... ON CONFLICT DO NOTHING.
- Se o INSERT não grava nada, a mensagem já foi aplicada: pulo o efeito e confirmo normalmente.
- O id vem do produtor e é estável. Um UUID gerado no consumidor nunca bate na chave.
- SELECT antes e INSERT depois tem corrida; um Set em memória some no restart. Só a constraint na transação fecha as duas janelas.
- Se o efeito é chamar o PSP, mando uma idempotency key derivada do id e gravo a intenção como pendente antes.

## ideia.md

```md
# A chave que diz "já chegou"
- A mensagem traz um **id estável**, criado pelo produtor: o mesmo em toda reentrega.
- O consumidor grava esse id numa tabela com **PK** (Primary Key, Chave Primária), **na mesma transação do efeito**.
- `INSERT ... ON CONFLICT DO NOTHING` gravou 0 linhas? Já foi aplicada: pula o efeito e confirma.
- Um **UUID** (Universally Unique Identifier, Identificador Universalmente Único) gerado no consumidor nunca bate na chave.
- Quando o efeito já é idempotente (`status = 'PAGO'`, upsert pela chave natural), a tabela sobra.
- Efeito fora do banco, como cobrar no **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento): o rollback não desfaz a chamada. O id da mensagem vai como **chave de idempotência**, e o provedor reconhece a repetição.
```

```notes
3 = "Guarde os ids por mais tempo que a retenção do tópico somada à janela de replay. Depois, apague em lotes ou dê DROP na partição do dia."
4 = "Perguntar antes (\"já existe?\") e inserir depois deixa uma janela: duas instâncias perguntam juntas e as duas cobram. A PK decide numa operação só."
```

```panel
kind = "table"
title = "mensagens_processadas"
header = ["Coluna", "Tipo"]
rows = [
  ["`consumidor`", "text"],
  ["`mensagem_id`", "uuid"],
  ["PRIMARY KEY", "(consumidor, mensagem_id)"],
]
```

```panel
kind = "list"
track = "java"
title = "No Spring"
items = [
  "`@KafkaListener` + `@Transactional` no mesmo método.",
  "`INSERT ... ON CONFLICT DO NOTHING` devolveu 0? `return`.",
  "Senão, grava a cobrança: as duas fazem COMMIT juntas.",
  "O container confirma o offset depois que o método retorna, ou seja, depois do COMMIT.",
]
```

## ConsumidorIdempotente.java

```java
import java.util.*;

public class ConsumidorIdempotente {
    record Msg(String id, String pedido) {}

    // banco: a transação só aparece no COMMIT
    static List<String> cobrancas;
    static Set<String> processadas;
    // broker: só tira da fila no ack
    static Deque<Msg> fila;

    static void consumir(boolean idem,
                         boolean cair) {
        Msg m = fila.peekFirst();
        var cob = new ArrayList<>(cobrancas);
        var proc = new HashSet<>(processadas);
        if (idem && !proc.add(m.id()))
            System.out.println("  " + m.id()
                + " já processada:"
                + " ignora e só confirma");
        else cob.add(m.pedido() + " R$ 120");
        cobrancas = cob;
        processadas = proc;   // COMMIT
        if (cair) {
            System.out.println("  caiu antes do ack");
            return;
        }
        fila.pollFirst();     // ack
    }

    static void cenario(String t, boolean idem) {
        System.out.println(t);
        cobrancas = new ArrayList<>();
        processadas = new HashSet<>();
        fila = new ArrayDeque<>(List.of(
            new Msg("msg-7f3a", "pedido 1001")));
        consumir(idem, true);   // cobra e cai
        consumir(idem, false);  // volta e relê
        System.out.println("  cobranças: "
            + cobrancas);
    }

    public static void main(String[] a) {
        cenario("1. ack depois, sem idempotência:",
            false);
        cenario("2. ack depois, idempotente:", true);
    }
}
```

```output
1. ack depois, sem idempotência:
  caiu antes do ack
  cobranças: [pedido 1001 R$ 120, pedido 1001 R$ 120]
2. ack depois, idempotente:
  caiu antes do ack
  msg-7f3a já processada: ignora e só confirma
  cobranças: [pedido 1001 R$ 120]
```

```notes
17 = "Equivale a `INSERT ... ON CONFLICT DO NOTHING`: devolve false se o id já existe."
23 = "Cobrança e marca entram juntas, ou nenhuma."
24 = "A janela do at-least-once: o efeito já está gravado, o ack ainda não saiu."
```

```kotlin name=consumidor_idempotente.kt
data class Msg(val id: String, val pedido: String)

// banco: a transação só aparece no COMMIT
data class Banco(
    val cobrancas: List<String> = emptyList(),
    val processadas: Set<String> = emptySet())

class Consumidor(private val idempotente: Boolean) {
    var banco = Banco()
        private set
    // broker: só sai da fila com o ack
    private val fila = ArrayDeque(
        listOf(Msg("msg-7f3a", "pedido 1001")))

    fun consumir(cair: Boolean) {
        val m = fila.first()
        if (idempotente && m.id in banco.processadas) {
            println("  ${m.id} já processada:" +
                " ignora e só confirma")
        } else {
            banco = Banco(banco.cobrancas + "${m.pedido} R$ 120",
                banco.processadas + m.id) // COMMIT
        }
        if (cair) {
            println("  caiu antes do ack")
            return
        }
        fila.removeFirst() // ack
    }
}

fun cenario(titulo: String, idempotente: Boolean) {
    println(titulo)
    val consumidor = Consumidor(idempotente)
    consumidor.consumir(cair = true)  // cobra, cai
    consumidor.consumir(cair = false) // volta
    println("  cobranças: ${consumidor.banco.cobrancas}")
}

fun main() {
    cenario("1. ack depois, sem idempotência:", false)
    cenario("2. ack depois, idempotente:", true)
}
```

```output
1. ack depois, sem idempotência:
  caiu antes do ack
  cobranças: [pedido 1001 R$ 120, pedido 1001 R$ 120]
2. ack depois, idempotente:
  caiu antes do ack
  msg-7f3a já processada: ignora e só confirma
  cobranças: [pedido 1001 R$ 120]
```

```notes
17 = "Esta checagem faz o papel do `INSERT ... ON CONFLICT DO NOTHING`. Num banco real, quem faz isso é a chave única, dentro da transação."
22 = "O `Banco` novo leva a cobrança e a marca juntas: entram as duas, ou nenhuma."
24 = "A janela do at-least-once: o efeito já está gravado, o ack ainda não saiu."
```

```python name=consumidor_idempotente.py
import sqlite3
from collections import deque

ESQUEMA = """
CREATE TABLE processada (id TEXT PRIMARY KEY);
CREATE TABLE cobranca (pedido INTEGER, centavos INTEGER);
"""


def consumir(db, fila, idempotente: bool, cai: bool) -> None:
    msg_id, pedido = fila[0]  # fica na fila até o ack
    with db:  # uma transação: COMMIT na saída
        nova = not idempotente or db.execute(
            "INSERT INTO processada VALUES (?)"
            " ON CONFLICT DO NOTHING", (msg_id,)).rowcount == 1
        if nova:
            db.execute("INSERT INTO cobranca VALUES (?, 12000)",
                       (pedido,))
        else:
            print(f"  {msg_id} já processada: só dá o ack")
    if cai:
        print("  caiu antes do ack")
        return
    fila.popleft()  # ack


def cenario(titulo: str, idempotente: bool) -> None:
    print(titulo)
    db = sqlite3.connect(":memory:")
    db.executescript(ESQUEMA)
    fila = deque([("msg-7f3a", 1001)])
    consumir(db, fila, idempotente, cai=True)
    consumir(db, fila, idempotente, cai=False)  # volta
    [(total,)] = db.execute("SELECT count(*) FROM cobranca")
    print(f"  cobranças: {total}")


cenario("1. ack depois, sem idempotência:", False)
cenario("2. ack depois, idempotente:", True)
```

```output
1. ack depois, sem idempotência:
  caiu antes do ack
  cobranças: 2
2. ack depois, idempotente:
  caiu antes do ack
  msg-7f3a já processada: só dá o ack
  cobranças: 1
```

```notes
15 = "O sqlite3 aceita a mesma cláusula ON CONFLICT: o rowcount é 0 quando o id já existe."
12 = "A cobrança e a marca entram juntas, ou nenhuma. Sair do bloco faz commit; uma exceção faz rollback."
21 = "A janela do at-least-once: o efeito já está gravado, o ack ainda não saiu."
```

```go name=consumidor_idempotente.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type msg struct{ id, pedido string }

var (
	// banco: a transação só aparece no COMMIT
	cobrancas   []string
	processadas map[string]bool
	// broker: só sai da fila no ack
	fila []msg
)

func consumir(idem, cair bool) {
	m := fila[0]
	cob := slices.Clone(cobrancas)
	proc := maps.Clone(processadas)
	if idem && proc[m.id] {
		fmt.Println("  " + m.id +
			" já processada: pula e só confirma")
	} else {
		proc[m.id] = true
		cob = append(cob, m.pedido+" R$ 120")
	}
	cobrancas, processadas = cob, proc // COMMIT
	if cair {
		fmt.Println("  caiu antes do ack")
		return
	}
	fila = fila[1:] // ack
}

func cenario(titulo string, idem bool) {
	fmt.Println(titulo)
	cobrancas, processadas = nil, map[string]bool{}
	fila = []msg{{"msg-7f3a", "pedido 1001"}}
	consumir(idem, true)  // cobra e cai
	consumir(idem, false) // volta e relê
	fmt.Println("  cobranças:", cobrancas)
}

func main() {
	cenario("1. ack depois, sem idempotência:", false)
	cenario("2. ack depois, idempotente:", true)
}
```

```output
1. ack depois, sem idempotência:
  caiu antes do ack
  cobranças: [pedido 1001 R$ 120 pedido 1001 R$ 120]
2. ack depois, idempotente:
  caiu antes do ack
  msg-7f3a já processada: pula e só confirma
  cobranças: [pedido 1001 R$ 120]
```

```notes
23 = "No banco, essa conferência e a marca são um `INSERT ... ON CONFLICT DO NOTHING`: zero linhas quer dizer que o id já existe."
30 = "Cobrança e marca entram juntas, ou nenhuma."
31 = "A janela do at-least-once: o efeito já está gravado, o ack ainda não saiu."
```

```typescript name=consumidor-idempotente.ts
type Msg = { id: string; pedido: string };

// banco: a transação só aparece no COMMIT
let cobrancas: string[] = [];
let processadas = new Set<string>();
// broker: só tira da fila no ack
let fila: Msg[] = [];

function consumir(idem: boolean, cair: boolean) {
  const m = fila[0];
  const cob = [...cobrancas];
  const proc = new Set(processadas);
  const repetida = idem && proc.has(m.id);
  if (idem) proc.add(m.id);
  if (repetida)
    console.log(`  ${m.id} já processada:`
      + " ignora e só confirma");
  else cob.push(`${m.pedido} R$ 120`);
  cobrancas = cob;
  processadas = proc;   // COMMIT
  if (cair) {
    console.log("  caiu antes do ack");
    return;
  }
  fila.shift();         // ack
}

function cenario(titulo: string, idem: boolean) {
  console.log(titulo);
  cobrancas = [];
  processadas = new Set();
  fila = [{ id: "msg-7f3a", pedido: "pedido 1001" }];
  consumir(idem, true);   // cobra e cai
  consumir(idem, false);  // volta e relê
  console.log(`  cobranças: [${cobrancas.join(", ")}]`);
}

cenario("1. ack depois, sem idempotência:", false);
cenario("2. ack depois, idempotente:", true);
```

```output
1. ack depois, sem idempotência:
  caiu antes do ack
  cobranças: [pedido 1001 R$ 120, pedido 1001 R$ 120]
2. ack depois, idempotente:
  caiu antes do ack
  msg-7f3a já processada: ignora e só confirma
  cobranças: [pedido 1001 R$ 120]
```

```notes
13 = "`has` mais `add` é seguro aqui: nada espera no meio. No banco, `INSERT ... ON CONFLICT DO NOTHING` faz isso num passo só."
20 = "Cobrança e marca entram juntas, ou nenhuma."
21 = "A janela do at-least-once: o efeito já está gravado, o ack ainda não saiu."
```

```panel
kind = "list"
track = "python"
title = "Com SQLAlchemy e aiokafka"
items = [
  "`with session.begin():` segura a marca e a cobrança: as duas fazem commit juntas.",
  "`insert(...).on_conflict_do_nothing()`, de `sqlalchemy.dialects.postgresql`.",
  "Com `.returning(Processed.id)`, `session.scalar(stmt)` é `None` se já estava lá: pule a cobrança.",
  "Com `enable_auto_commit=False`, chame `await consumer.commit()` só depois do bloco.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Gravar e avisar: dual write e outbox

- Salvar no banco e publicar no broker são duas escritas sem transação comum: o @Transactional cobre o banco, não o Kafka.
- O dual write falha nos dois sentidos: pedido sem evento ou evento fantasma de um pedido que levou rollback.
- Na outbox, o evento entra numa tabela na mesma transação do pedido, e um relay publica, espera o ack e marca.
- O relay lê por estado (publicado_em IS NULL, nunca id > último) ou por CDC, que lê o WAL.
- O relay também cai entre publicar e marcar: a outbox garante que nada se perde, a idempotência garante que repetir não estraga.

## ideia.md

```md
# Gravar e avisar: dual write e outbox
- Salvar o pedido e publicar o evento são **duas escritas** sem transação comum. O `@Transactional` cobre o banco, não o Kafka.
- **Dual write** falha nos dois sentidos: pedido sem evento ou evento fantasma de pedido desfeito.
- **Outbox**: o evento entra numa tabela `outbox` **na mesma transação** do pedido.
- Um **relay** separado lê as pendentes, publica, espera o ack e marca.
- O relay lê por polling ou por **CDC** (Change Data Capture, Captura de Mudanças de Dados), que lê o **WAL** (Write-Ahead Log, Log de Escrita Antecipada).
- O relay também cai entre publicar e marcar: é **at-least-once até o broker**. O consumidor do cap. 2 continua obrigatório.
```

```notes
2 = "Por que não 2PC (two-phase commit, commit em duas fases)? O Kafka não participa dele, e o 2PC é lento e põe um coordenador como ponto único."
3 = "O AFTER_COMMIT ainda perde o evento se o processo cair logo depois do COMMIT. O registro de publicações do Modulith é a mesma ideia da outbox."
4 = "O `aggregate_id` vira a chave Kafka: os eventos do mesmo pedido ficam em ordem na partição."
```

```kotlin name=ideia.md
# Gravar e avisar: dual write e outbox
- Salvar o pedido e publicar o evento são **duas escritas** sem transação comum. O `transaction { }` do Exposed cobre o banco, não o Kafka.
- **Dual write** falha nos dois sentidos: pedido sem evento ou evento fantasma de pedido desfeito.
- **Outbox**: o evento entra numa tabela `outbox` **na mesma transação** do pedido.
- Um **relay** separado lê as pendentes, publica, espera o ack e marca.
- O relay lê por polling ou por **CDC** (Change Data Capture, Captura de Mudanças de Dados), que lê o **WAL** (Write-Ahead Log, Log de Escrita Antecipada).
- O relay também cai entre publicar e marcar: é **at-least-once até o broker**. O consumidor do cap. 2 continua obrigatório.
```

```notes
2 = "Por que não 2PC (two-phase commit, commit em duas fases)? O Kafka não participa dele, e o 2PC é lento e põe um coordenador como ponto único."
3 = "Publicar depois do bloco `transaction` ainda perde o evento se o processo cair logo depois do COMMIT."
4 = "O `aggregate_id` vira a chave Kafka: os eventos do mesmo pedido ficam em ordem na partição."
```

```python name=ideia.md
# Gravar e avisar: dual write e outbox
- Salvar o pedido e publicar o evento são **duas escritas** sem transação comum. `with session.begin():` cobre o banco, não o Kafka.
- **Dual write** falha nos dois sentidos: pedido sem evento ou evento fantasma de pedido desfeito.
- **Outbox**: o evento entra numa tabela `outbox` **na mesma transação** do pedido.
- Um **relay** separado lê as pendentes, publica, espera o ack e marca.
- O relay lê por polling ou por **CDC** (Change Data Capture, Captura de Mudanças de Dados), que lê o **WAL** (Write-Ahead Log, Log de Escrita Antecipada).
- O relay também cai entre publicar e marcar: é **at-least-once até o broker**. O consumidor do cap. 2 continua obrigatório.
```

```panel
kind = "flow"
title = "Uma escrita, depois o relay"
steps = [
  "BEGIN",
  "INSERT pedidos",
  "INSERT outbox",
  "COMMIT",
  "relay lê pendentes",
  "send + espera o ack",
  "UPDATE publicado",
]
```

```panel
kind = "table"
title = "Como o relay lê"
header = ["Relay", "Custo"]
rows = [
  ["polling", "latência do intervalo e consultas no banco"],
  ["CDC (Debezium)", "operar Kafka Connect e o slot de replicação"],
]
```

## OutboxRelay.java

```java
import java.util.*;

public class OutboxRelay {
    static class Linha {
        final String ev; boolean publicado;
        Linha(String ev) { this.ev = ev; }
    }
    static List<String> pedidos = new ArrayList<>();
    static List<Linha> outbox = new ArrayList<>();
    static List<String> topico = new ArrayList<>();

    static void dualWrite(String p, boolean noAr) {
        pedidos.add(p);              // COMMIT
        if (!noAr) throw new
            IllegalStateException("broker fora");
        topico.add("ev-00");         // send
    }

    static void criarComOutbox(String p, String ev) {
        pedidos.add(p);
        outbox.add(new Linha(ev));
    }

    // lê por estado, publica e só então marca
    static void relay(boolean cairAntesDeMarcar) {
        for (Linha l : outbox) {
            if (l.publicado) continue;
            topico.add(l.ev);        // send + ack
            if (cairAntesDeMarcar) return;
            l.publicado = true;
        }
    }

    public static void main(String[] a) {
        try { dualWrite("pedido 1001", false); }
        catch (IllegalStateException e) {}
        System.out.println("1. dual write: banco "
            + pedidos + " | tópico " + topico);
        System.out.println(
            "   → pedido existe, evento perdido");

        criarComOutbox("pedido 1002", "ev-02");
        relay(true);   // publica e cai
        relay(false);  // a linha segue pendente
        System.out.println("2. outbox: tópico "
            + topico);
        var vistos = new HashSet<String>();
        long n = topico.stream()
            .filter(vistos::add).count();
        System.out.println(
            "   → consumidor aplicou " + n + " vez");
    }
}
```

```output
1. dual write: banco [pedido 1001] | tópico []
   → pedido existe, evento perdido
2. outbox: tópico [ev-02, ev-02]
   → consumidor aplicou 1 vez
```

```notes
19 = "BEGIN; INSERT pedidos; INSERT outbox; COMMIT: tudo ou nada."
27 = "Pelo estado, não por cursor de id: o COMMIT não sai na ordem dos ids, e o cursor pularia a linha atrasada."
29 = "Caiu aqui: a linha segue pendente e sai de novo na próxima rodada."
```

```kotlin name=outbox_relay.kt
class Linha(val evento: String, var publicada: Boolean = false)

val pedidos = mutableListOf<String>()
val outbox = mutableListOf<Linha>()
val topico = mutableListOf<String>()

fun dualWrite(pedido: String, brokerNoAr: Boolean) {
    pedidos += pedido               // COMMIT
    check(brokerNoAr) { "broker fora" }
    topico += "ev-00"               // envio
}

fun criarComOutbox(pedido: String, evento: String) {
    pedidos += pedido
    outbox += Linha(evento)
}

// lê pelo estado, publica e só depois marca
fun relay(cairAntesDeMarcar: Boolean) {
    for (linha in outbox.filterNot { it.publicada }) {
        topico += linha.evento      // envio + ack
        if (cairAntesDeMarcar) return
        linha.publicada = true
    }
}

fun main() {
    runCatching {
        dualWrite("pedido 1001", brokerNoAr = false)
    }
    println("1. dual write: banco $pedidos " +
        "| tópico $topico")
    println("   → pedido existe, evento perdido")

    criarComOutbox("pedido 1002", "ev-02")
    relay(cairAntesDeMarcar = true)
    relay(cairAntesDeMarcar = false) // ainda pendente
    println("2. outbox: tópico $topico")
    println("   → consumidor aplicou " +
        "${topico.distinct().size} vez")
}
```

```output
1. dual write: banco [pedido 1001] | tópico []
   → pedido existe, evento perdido
2. outbox: tópico [ev-02, ev-02]
   → consumidor aplicou 1 vez
```

```notes
14 = "BEGIN; INSERT pedidos; INSERT outbox; COMMIT: tudo ou nada."
20 = "Pelo estado, não por cursor de id: o COMMIT não sai na ordem dos ids, e o cursor pularia a linha atrasada."
22 = "Caiu aqui: a linha segue pendente e sai de novo na próxima rodada."
```

```python name=relay_outbox.py
import sqlite3

db = sqlite3.connect(":memory:")
db.executescript("""
CREATE TABLE pedidos (id INTEGER PRIMARY KEY);
CREATE TABLE outbox (ev TEXT, publicado INTEGER DEFAULT 0);
""")
topico: list[str] = []


def escrita_dupla(pedido: int, broker_no_ar: bool) -> None:
    with db:  # COMMIT só do pedido
        db.execute("INSERT INTO pedidos VALUES (?)", (pedido,))
    if not broker_no_ar:
        raise ConnectionError("broker fora")
    topico.append("ev-00")  # send


def criar_com_outbox(pedido: int, ev: str) -> None:
    with db:  # pedido e evento: tudo ou nada
        db.execute("INSERT INTO pedidos VALUES (?)", (pedido,))
        db.execute("INSERT INTO outbox (ev) VALUES (?)", (ev,))


# lê por estado, publica e só então marca
def relay(cai_antes_de_marcar: bool) -> None:
    pendentes = db.execute("SELECT rowid, ev FROM outbox"
                           " WHERE publicado = 0").fetchall()
    for linha, ev in pendentes:
        topico.append(ev)  # send + ack
        if cai_antes_de_marcar:
            return
        with db:
            db.execute("UPDATE outbox SET publicado = 1"
                       " WHERE rowid = ?", (linha,))


try:
    escrita_dupla(1001, broker_no_ar=False)
except ConnectionError:
    pass
pedidos = [i for (i,) in db.execute("SELECT id FROM pedidos")]
print(f"1. dual write: banco {pedidos} | tópico {topico}")
print("   → pedido existe, evento perdido")

criar_com_outbox(1002, "ev-02")
relay(cai_antes_de_marcar=True)
relay(cai_antes_de_marcar=False)  # ainda pendente
print(f"2. outbox: tópico {topico}")
print(f"   → consumidor aplicou {len(set(topico))} vez")
```

```output
1. dual write: banco [1001] | tópico []
   → pedido existe, evento perdido
2. outbox: tópico ['ev-02', 'ev-02']
   → consumidor aplicou 1 vez
```

```notes
20 = "BEGIN; INSERT pedidos; INSERT outbox; COMMIT: tudo ou nada."
28 = "Por estado, não por cursor de id: o COMMIT não sai na ordem do id, e o cursor pularia a linha atrasada."
31 = "Caiu aqui: a linha continua pendente e sai de novo na próxima rodada."
```

```go name=relay_outbox.go
package main

import (
	"errors"
	"fmt"
)

type linha struct {
	ev        string
	publicada bool
}

var (
	pedidos []string
	outbox  []*linha
	topico  []string
)

func dualWrite(p string, noAr bool) error {
	pedidos = append(pedidos, p) // COMMIT
	if !noAr {
		return errors.New("broker fora do ar")
	}
	topico = append(topico, "ev-00") // send
	return nil
}

func criarComOutbox(p, ev string) {
	pedidos = append(pedidos, p)
	outbox = append(outbox, &linha{ev: ev})
}

// lê por estado, publica e só então marca
func relay(cairAntesDeMarcar bool) {
	for _, l := range outbox {
		if l.publicada {
			continue
		}
		topico = append(topico, l.ev) // send + ack
		if cairAntesDeMarcar {
			return
		}
		l.publicada = true
	}
}

func main() {
	_ = dualWrite("pedido 1001", false)
	fmt.Println("1. dual write: banco", pedidos,
		"| tópico", topico)
	fmt.Println("   → pedido existe, evento perdido")

	criarComOutbox("pedido 1002", "ev-02")
	relay(true)  // publica e cai
	relay(false) // a linha segue pendente
	fmt.Println("2. outbox: tópico", topico)
	vistos := map[string]bool{}
	for _, e := range topico {
		vistos[e] = true
	}
	fmt.Println("   → consumidor aplicou",
		len(vistos), "vez")
}
```

```output
1. dual write: banco [pedido 1001] | tópico []
   → pedido existe, evento perdido
2. outbox: tópico [ev-02 ev-02]
   → consumidor aplicou 1 vez
```

```notes
29 = "BEGIN; INSERT pedidos; INSERT outbox; COMMIT: tudo ou nada."
36 = "Pelo estado, não por cursor de id: o COMMIT não sai na ordem dos ids, e o cursor pularia a linha atrasada."
40 = "Caiu aqui: a linha segue pendente e sai de novo na próxima rodada."
```

```typescript name=outbox-relay.ts
type Linha = { ev: string; publicado: boolean };

const pedidos: string[] = [];
const outbox: Linha[] = [];
const topico: string[] = [];

function dualWrite(p: string, noAr: boolean) {
  pedidos.push(p);             // COMMIT
  if (!noAr) throw new Error("broker fora");
  topico.push("ev-00");        // send
}

function criarComOutbox(p: string, ev: string) {
  pedidos.push(p);
  outbox.push({ ev, publicado: false });
}

// lê por estado, publica e só então marca
function relay(cairAntesDeMarcar: boolean) {
  for (const l of outbox) {
    if (l.publicado) continue;
    topico.push(l.ev);        // send + ack
    if (cairAntesDeMarcar) return;
    l.publicado = true;
  }
}

try { dualWrite("pedido 1001", false); }
catch {}
console.log(`1. dual write: banco [${pedidos.join(", ")}]`
  + ` | tópico [${topico.join(", ")}]`);
console.log("   → pedido existe, evento perdido");

criarComOutbox("pedido 1002", "ev-02");
relay(true);   // publica e cai
relay(false);  // a linha segue pendente
console.log(`2. outbox: tópico [${topico.join(", ")}]`);
const vezes = new Set(topico).size;
console.log(`   → consumidor aplicou ${vezes} vez`);
```

```output
1. dual write: banco [pedido 1001] | tópico []
   → pedido existe, evento perdido
2. outbox: tópico [ev-02, ev-02]
   → consumidor aplicou 1 vez
```

```notes
13 = "BEGIN; INSERT pedidos; INSERT outbox; COMMIT: tudo ou nada."
21 = "Pelo estado, não por cursor de id: o COMMIT não sai na ordem dos ids, e o cursor pularia a linha atrasada."
23 = "Caiu aqui: a linha segue pendente e sai de novo na próxima rodada."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Exactly-once: até onde o Kafka vai

- O produtor idempotente, padrão desde o Kafka 3.0, só tira as duplicatas dos retries dele mesmo, na mesma sessão.
- Transação Kafka com read_committed torna atômicos escrever nos tópicos e avançar o offset: exactly-once só de Kafka para Kafka.
- Banco, provedor e e-mail ficam fora: para eles, at-least-once + idempotência, ou o offset salvo no banco na transação do efeito.
- Com Kafka e JPA no mesmo listener, o banco faz commit primeiro e o Kafka depois: best-effort one-phase commit, então a escrita segue idempotente.

## ideia.md

```md
# Exactly-once: até onde o Kafka vai
- **Produtor idempotente** (padrão desde o 3.0): o broker descarta a repetição dos retries dele mesmo.
- **Transação** + `read_committed`: escrever nos tópicos e avançar o offset viram um commit só.
- Isso é exactly-once **de Kafka para Kafka**, como no Kafka Streams com `exactly_once_v2`.
- Banco, provedor e e-mail ficam fora. Para eles: at-least-once + idempotência (**effectively once**).
```

```notes
3 = "No `application.yml`: `transaction-id-prefix: faturamento-tx-`, `isolation-level: read_committed` e `enable-auto-commit: false`."
```

```kotlin name=ideia.md
# Exactly-once: até onde o Kafka vai
- **Produtor idempotente** (padrão desde o 3.0): o broker descarta a repetição dos retries dele mesmo.
- **Transação** + `read_committed`: `beginTransaction`, `send` e `sendOffsetsToTransaction` terminam num commit só.
- Isso é exactly-once **de Kafka para Kafka**, como no Kafka Streams com `exactly_once_v2`.
- Banco, provedor e e-mail ficam fora. Para eles: at-least-once + idempotência (**effectively once**).
```

```notes
3 = "No cliente: `transactional.id` no produtor; `isolation.level=read_committed` e `enable.auto.commit=false` no consumidor."
```

```python name=ideia.md
# Exactly-once: até onde o Kafka vai
- **Produtor idempotente** (`enable_idempotence=True`; desligado por padrão no aiokafka): o broker descarta a repetição dos próprios retries.
- **Transação** + `read_committed`: escrever nos tópicos e avançar o offset viram um commit só.
- Isso é exactly-once **de Kafka para Kafka**: `async with producer.transaction():` mais `send_offsets_to_transaction`.
- Banco, provedor e e-mail ficam fora. Para eles: at-least-once + idempotência (**effectively once**).
```

```notes
3 = "No aiokafka: um `transactional_id` no produtor; `isolation_level=\"read_committed\"` e `enable_auto_commit=False` no consumidor. `exactly_once_v2` é o nome no Kafka Streams, uma biblioteca Java."
```

```panel
kind = "table"
title = "As quatro semânticas"
header = ["Semântica", "Como", "Risco", "Quando"]
rows = [
  ["at-most-once", "ack antes", "perda silenciosa", "telemetria"],
  ["at-least-once", "ack depois", "duplicata", "evento de negócio"],
  ["exactly-once do Kafka", "transação + `read_committed`", "efeito de fora repete", "Kafka para Kafka"],
  ["effectively once", "at-least-once + idempotência", "chave errada", "banco, provedor, e-mail"],
]
```

## Fronteira.java

```java
import java.util.*;

public class Fronteira {
    static List<String> topicoB = new ArrayList<>();
    static List<String> banco = new ArrayList<>();
    static int offsetA = 0;

    // lê de A, cobra no banco, escreve em B
    static void ciclo(String msg, boolean cair) {
        // transação Kafka: B e o offset de A
        var tx = new ArrayList<String>();
        tx.add("nota-" + msg);
        banco.add("cobrança " + msg); // fora dela
        if (cair) {
            System.out.println("caiu antes do commit");
            return;        // a transação aborta
        }
        topicoB.addAll(tx);  // commit: os dois
        offsetA++;           // juntos ou nenhum
    }

    public static void main(String[] a) {
        String[] topicoA = { "1001" };
        ciclo(topicoA[offsetA], true);
        ciclo(topicoA[offsetA], false); // volta
        System.out.println("tópico B: " + topicoB
            + " → uma vez");
        System.out.println("banco: " + banco
            + " → repetiu");
    }
}
```

```output
caiu antes do commit
tópico B: [nota-1001] → uma vez
banco: [cobrança 1001, cobrança 1001] → repetiu
```

```notes
13 = "O banco não entra na transação do Kafka: quando ela aborta, a cobrança fica."
```

```kotlin name=fronteira.kt
val topicoB = mutableListOf<String>()
val banco = mutableListOf<String>()
var offsetA = 0

// lê de A, cobra no banco, escreve em B
fun ciclo(msg: String, cair: Boolean) {
    // transação Kafka: B e o offset de A
    val pendentes = listOf("nota-$msg")
    banco += "cobrança $msg" // fora dela
    if (cair) {
        println("caiu antes do commit")
        return                // a transação aborta
    }
    topicoB += pendentes      // commit: os dois
    offsetA++                 // juntos ou nenhum
}

fun main() {
    val topicoA = listOf("1001")
    ciclo(topicoA[offsetA], cair = true)
    ciclo(topicoA[offsetA], cair = false) // volta
    println("tópico B: $topicoB → uma vez")
    println("banco: $banco → repetiu")
}
```

```output
caiu antes do commit
tópico B: [nota-1001] → uma vez
banco: [cobrança 1001, cobrança 1001] → repetiu
```

```notes
9 = "O banco não entra na transação do Kafka: quando ela aborta, a cobrança fica."
```

```python name=fronteira.py
topico_b: list[str] = []
banco: list[str] = []
offset_a = 0


# lê de A, cobra no banco, grava em B
def ciclo(msg: str, cai: bool) -> None:
    global offset_a
    # transação do Kafka: B e o offset de A
    tx = [f"nota-{msg}"]
    banco.append(f"cobrança {msg}")  # fora dela
    if cai:
        print("caiu antes do commit")
        return  # a transação aborta
    topico_b.extend(tx)  # commit: os dois
    offset_a += 1        # juntos ou nenhum


topico_a = ["1001"]
ciclo(topico_a[offset_a], cai=True)
ciclo(topico_a[offset_a], cai=False)  # volta
print(f"tópico B: {topico_b} → uma vez")
print(f"banco: {banco} → repetido")
```

```output
caiu antes do commit
tópico B: ['nota-1001'] → uma vez
banco: ['cobrança 1001', 'cobrança 1001'] → repetido
```

```notes
11 = "`async with produtor.transaction()` não cobre o banco: se abortar, a cobrança fica."
```

```go name=fronteira.go
package main

import "fmt"

var (
	topicoB []string
	banco   []string
	offsetA int
)

// lê de A, cobra no banco, escreve em B
func ciclo(msg string, cair bool) {
	// transação Kafka: B e o offset de A
	tx := []string{"nota-" + msg}
	banco = append(banco, "cobranca "+msg) // fora dela
	if cair {
		fmt.Println("caiu antes do commit")
		return // a transação aborta
	}
	topicoB = append(topicoB, tx...) // commit: os dois
	offsetA++                        // juntos ou nenhum
}

func main() {
	topicoA := []string{"1001"}
	ciclo(topicoA[offsetA], true)
	ciclo(topicoA[offsetA], false) // volta
	fmt.Println("tópico B:", topicoB, "→ uma vez")
	fmt.Println("banco:", banco, "→ repetido")
}
```

```output
caiu antes do commit
tópico B: [nota-1001] → uma vez
banco: [cobranca 1001 cobranca 1001] → repetido
```

```notes
15 = "O banco não entra na transação do Kafka: quando ela aborta, a cobrança fica."
```

```typescript name=fronteira.ts
const topicoB: string[] = [];
const banco: string[] = [];
let offsetA = 0;

// lê de A, cobra no banco, escreve em B
function ciclo(msg: string, cair: boolean) {
  // transação Kafka: B e o offset de A
  const tx: string[] = [];
  tx.push(`nota-${msg}`);
  banco.push(`cobrança ${msg}`); // fora dela
  if (cair) {
    console.log("caiu antes do commit");
    return;        // a transação aborta
  }
  topicoB.push(...tx); // commit: os dois
  offsetA++;           // juntos ou nenhum
}

const topicoA = ["1001"];
ciclo(topicoA[offsetA], true);
ciclo(topicoA[offsetA], false); // volta
console.log(`tópico B: [${topicoB.join(", ")}] → uma vez`);
console.log(`banco: [${banco.join(", ")}] → repetiu`);
```

```output
caiu antes do commit
tópico B: [nota-1001] → uma vez
banco: [cobrança 1001, cobrança 1001] → repetiu
```

```notes
10 = "O banco não entra na transação do Kafka: quando ela aborta, a cobrança fica."
```

## incidente-email.txt

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- O read_committed só lê até o LSO: uma transação aberta trava a partição sem erro até o transaction.timeout.ms, 60 s.
- Cada transactional.id tem um coordenador e um epoch. O zumbi com epoch velho leva ProducerFencedException, então o prefixo é estável e único por instância.
- Relay com FOR UPDATE SKIP LOCKED troca a ordem por agregado: um relay ativo, hash do aggregate_id ou CDC.
- Connector Debezium parado segura o WAL no slot e enche o disco: alerta em pg_replication_slots, max_slot_wal_keep_size e heartbeat.

## incidente-lso.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# A transação Kafka por dentro
- O `transactional.id` aponta para um **coordenador**: o líder de uma partição do `__transaction_state`.
- `initTransactions()` recebe um producer id e um **epoch**, a geração do produtor.
- Cada partição escrita é registrada; `sendOffsetsToTransaction` junta os offsets.
- No commit: prepara, grava **marcadores** em cada partição e conclui.
```

```notes
3 = "Zombie fencing: a instância nova sobe o epoch, e a velha leva ProducerFencedException. Um id aleatório a cada subida desliga a cerca."
```

```python name=ideia.md
# A transação Kafka por dentro
- O `transactional.id` aponta para um **coordenador**: o líder de uma partição do `__transaction_state`.
- `await producer.start()` recebe um producer id e um **epoch**, a geração do produtor.
- Cada partição escrita é registrada; `send_offsets_to_transaction` junta os offsets.
- No commit: prepara, grava **marcadores** em cada partição e conclui.
```

```notes
3 = "Zombie fencing: a instância nova sobe o epoch, e a velha leva ProducerFenced. Um id aleatório a cada subida desliga a cerca."
```

```panel
kind = "flow"
title = "Do início ao commit"
caption = "É um commit em duas fases, mas todo dentro do Kafka."
steps = [
  "transactional.id",
  "coordenador",
  "producer id + epoch",
  "partições registradas",
  "prepare-commit",
  "marcadores",
  "concluída",
]
```

## incidente-slot.log

{{quiz:c5-incident-2}}
