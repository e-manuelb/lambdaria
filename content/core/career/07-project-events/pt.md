+++
title = "Projeto: eventos com Kafka e observabilidade"
npc = "Tobias Lindqvist"
hello = [
  "Toda tela deste andar é um painel do Grafana. Eu gosto delas sem graça.",
  "Evento que some não faz barulho. É isso que me tira o sono.",
]
after = "O Kafka caiu e nenhuma notificação se perdeu. Essa história vale contar."

[techniques.polling-before-cdc]
name = "Polling antes do CDC"
desc = "Neste tamanho o relay por polling é mais simples; o Debezium compensa com volume alto, ao custo de Kafka Connect e de um slot de replicação para vigiar."

[techniques.in-memory-gauge]
name = "Gauge num contador em memória"
desc = "O gauge da outbox lê um número em memória que o relay atualiza a cada rodada, e a exportação nunca roda um count(*)."

[techniques.failure-criteria]
name = "Falha como critério"
desc = "Pronto é quando os casos de falha passam: Kafka fora, evento repetido, evento inválido. Não só o caminho feliz."
+++

# O evento que sumiu

- O COMMIT e o send ao Kafka não dividem transação: em qualquer ordem, um pode acontecer sem o outro.
- Outbox: o evento é uma linha no mesmo COMMIT; um relay publica, espera o ack e só então marca como publicado.
- Kafka fora só atrasa os eventos, não perde.

## ideia.md

```md
# O evento que sumiu
Dual write: o COMMIT no banco e o send ao Kafka não dividem transação.
Send antes do COMMIT: evento de uma cobrança que não existe. Depois: pod morto ou broker fora perde o evento.
Outbox: o evento é uma linha no mesmo COMMIT da cobrança.
Relay: trava um lote de linhas pendentes (FOR UPDATE SKIP LOCKED), envia, espera o ack com timeout e só então faz UPDATE publicado_em.
Falha deixa a linha pendente: Kafka fora atrasa, não perde.
Relay por polling: simples neste tamanho. O CDC (Change Data Capture, Captura de Mudanças de Dados) lê o WAL (Write-Ahead Log, Log de Escrita Antecipada) e compensa com volume alto.
```

```notes
5 = "SKIP LOCKED: duas réplicas não pegam a mesma linha. Cada uma pula o que a outra travou."
6 = "Outbox sem limpeza cresce. Crie um índice parcial WHERE publicado_em IS NULL e um job que apague as publicadas antigas."
7 = "O WAL é o log que o banco grava antes de mudar as tabelas. Ferramentas de CDC, como o Debezium, o leem em vez de consultar."
```

```panel
kind = "flow"
title = "Uma cobrança, de ponta a ponta"
steps = [
  "POST /charges",
  "COMMIT",
  "relay",
  "Kafka",
  "UPDATE published_at",
]
```

```panel
kind = "table"
title = "Colunas da outbox"
caption = "id volta no cap. 2, traceparent no cap. 4."
header = ["Coluna", "Guarda"]
rows = [
  ["id", "o eventId"],
  ["agregado_id", "a chave da mensagem"],
  ["tipo", "tipo do evento"],
  ["payload", "corpo do evento"],
  ["traceparent", "contexto do trace"],
]
```

## incidente-aviso.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# Duas vezes pode, se contar uma

- Exactly-once do banco ao Kafka pede transação comum: escolha at-least-once e consumidor idempotente.
- Relay que morre entre o ack e o UPDATE publica duas vezes; o acks=all não impede.
- Inbox: INSERT ... ON CONFLICT DO NOTHING na transação do efeito; 0 linhas = repetição.
- Chave = id da cobrança: o Kafka ordena por partição.

## ideia.md

```md
# Duas vezes pode, se contar uma
A duplicata nasce em dois lugares: o relay morre entre o ack e o UPDATE, ou o consumidor cai antes de confirmar o offset.
Exactly-once do banco ao Kafka exige transação comum. Então: relay at-least-once, consumidor idempotente.
O acks=all e o produtor idempotente só deduplicam os retries do próprio produtor, não a segunda publicação do relay.
Inbox: INSERT do eventId com ON CONFLICT DO NOTHING, na transação do efeito. 1 linha = novo; 0 = repetido, só confirmo o offset.
O e-mail externo fica fora desse COMMIT: leva o eventId como chave de idempotência.
Chave da mensagem = id da cobrança: a ordem do Kafka é por partição, e chave nula espalha os eventos da mesma cobrança.
```

```notes
3 = "A transação do Kafka fica dentro do Kafka: deixa de fora o COMMIT do Postgres."
4 = "O produtor idempotente é padrão desde o Kafka 3.0. Cobre só o produtor reenviando o mesmo lote."
```

```go name=ideia.go
// Duas vezes pode, se contar uma
package main

// Há duplicata se o relay morre
// entre o ack e o UPDATE, ou o consumidor cai antes de
// confirmar o offset.
// Banco e Kafka não dividem tx.
// Então: relay at-least-once, consumidor idempotente.
// O produtor idempotente só deduplica os
// próprios retries, não a segunda publicação
// do relay.
// Inbox: INSERT do eventId com ON CONFLICT DO NOTHING,
// na transação do efeito. 1 linha = novo; 0 = repetido,
// só confirmo o offset.
// O e-mail fica fora do COMMIT, com o eventId
// como chave de idempotência.
// Chave da mensagem = id da cobrança: a ordem
// é por partição.
```

```notes
6 = "Transações do Kafka não incluem o COMMIT do Postgres."
10 = "Só cobre o reenvio do mesmo lote."
```

```panel
kind = "table"
title = "Quem repete e quem segura"
header = ["Onde", "Repete?", "Quem segura"]
rows = [
  ["retry do produtor", "sim", "produtor idempotente"],
  ["relay morre após o ack", "sim", "inbox"],
  ["consumidor cai antes do offset", "sim", "inbox"],
]
```

## incidente-inbox.log

{{quiz:c2-incident-1}}

## Outbox.java

```java
import java.util.*;
import java.util.concurrent.atomic.AtomicLong;

public class Outbox {
    static List<String> outbox = new ArrayList<>();
    static List<String> topic = new ArrayList<>();
    static Set<String> inbox = new HashSet<>();
    static AtomicLong pending = new AtomicLong();
    static boolean kafkaUp = false;

    // polling relay: one round
    static void relay(boolean dieAfterAck) {
        for (String ev : List.copyOf(outbox)) {
            if (!kafkaUp) break;
            topic.add(ev);             // broker ack
            if (dieAfterAck) break;    // row not marked
            outbox.remove(ev);
        }
        pending.set(outbox.size());    // the gauge
    }

    public static void main(String[] args) {
        // same commit as the two charges
        outbox.add("ev-1");
        outbox.add("ev-2");
        relay(false);
        System.out.println("kafka down: pending="
            + pending);
        kafkaUp = true;
        relay(true);
        relay(false);
        System.out.println("topic=" + topic
            + " pending=" + pending);
        int sent = 0;
        for (String ev : topic) {
            if (inbox.add(ev)) sent++; // dedupe by id
        }
        System.out.println("notifications sent=" + sent);
    }
}
```

```output
kafka down: pending=2
topic=[ev-1, ev-1, ev-2] pending=0
notifications sent=2
```

```notes
15 = "Broker ack: o evento está salvo no Kafka. Mas a linha ainda não foi marcada."
16 = "Row not marked: aqui nasce a duplicata. A próxima rodada publica o ev-1 de novo."
36 = "No banco é INSERT ... ON CONFLICT DO NOTHING, no mesmo COMMIT da notificação."
```

```go name=outbox.go
package main

import (
	"fmt"
	"slices"
	"sync/atomic"
)

var (
	outbox, topico []string
	inbox          = map[string]bool{}
	pendentes      atomic.Int64
	kafkaNoAr      bool
)

// relay por polling: uma rodada
func relay(morreAposAck bool) {
	for _, ev := range slices.Clone(outbox) {
		if !kafkaNoAr {
			break
		}
		topico = append(topico, ev) // ack do broker
		if morreAposAck {           // linha sem marca
			break
		}
		outbox = slices.DeleteFunc(outbox,
			func(o string) bool { return o == ev })
	}
	pendentes.Store(int64(len(outbox))) // o gauge
}

func main() {
	// mesmo commit das duas cobranças
	outbox = []string{"ev-1", "ev-2"}
	relay(false)
	fmt.Println("kafka fora: pendentes =", pendentes.Load())
	kafkaNoAr = true
	relay(true)
	relay(false)
	fmt.Println("tópico =", topico,
		"pendentes =", pendentes.Load())
	enviadas := 0
	for _, ev := range topico {
		if !inbox[ev] { // deduplica pelo id
			inbox[ev] = true
			enviadas++
		}
	}
	fmt.Println("notificações enviadas =", enviadas)
}
```

```output
kafka fora: pendentes = 2
tópico = [ev-1 ev-1 ev-2] pendentes = 0
notificações enviadas = 2
```

```notes
22 = "Com ack, sem marca."
23 = "Nasce a duplicata."
44 = "A inbox, no mesmo COMMIT."
```

```python name=outbox.py
outbox: list[str] = []
topico: list[str] = []
inbox: set[str] = set()
pendentes = 0  # o gauge
kafka_no_ar = False


# relay por polling: uma rodada
def relay(morrer_apos_ack: bool) -> None:
    global pendentes
    for ev in list(outbox):
        if not kafka_no_ar:
            break
        topico.append(ev)  # ack do broker
        if morrer_apos_ack:
            break  # linha não marcada
        outbox.remove(ev)
    pendentes = len(outbox)


# mesmo commit das duas cobranças
outbox.append("ev-1")
outbox.append("ev-2")
relay(False)
print(f"kafka fora: pendentes={pendentes}")
kafka_no_ar = True
relay(True)
relay(False)
print(f"topico={topico} pendentes={pendentes}")
enviadas = 0
for ev in topico:
    if ev not in inbox:  # dedupe por id
        inbox.add(ev)
        enviadas += 1
print(f"notificações enviadas={enviadas}")
```

```output
kafka fora: pendentes=2
topico=['ev-1', 'ev-1', 'ev-2'] pendentes=0
notificações enviadas=2
```

```notes
14 = "Ack: salvo no Kafka, ainda não marcado."
16 = "Nasce a duplicata: o ev-1 sai de novo."
33 = "No banco: ON CONFLICT DO NOTHING, mesmo COMMIT."
```

```typescript name=outbox.ts
let outbox: string[] = [];
const topico: string[] = [];
const inbox = new Set<string>();
let pendentes = 0; // o gauge
let kafkaNoAr = false;

// relay por polling: uma rodada
function relay(morreAposAck: boolean): void {
  for (const ev of [...outbox]) {
    if (!kafkaNoAr) break;
    topico.push(ev); // ack do broker
    if (morreAposAck) break; // linha sem marca
    outbox = outbox.filter((o) => o !== ev);
  }
  pendentes = outbox.length;
}

// mesmo commit das duas cobranças
outbox = ["ev-1", "ev-2"];
relay(false);
console.log(`kafka fora: pendentes=${pendentes}`);
kafkaNoAr = true;
relay(true);
relay(false);
console.log(`tópico=[${topico.join(", ")}]`,
  `pendentes=${pendentes}`);

let enviadas = 0;
for (const ev of topico) {
  if (inbox.has(ev)) continue; // deduplica pelo id
  inbox.add(ev);
  enviadas++;
}
console.log(`notificações enviadas=${enviadas}`);
```

```output
kafka fora: pendentes=2
tópico=[ev-1, ev-1, ev-2] pendentes=0
notificações enviadas=2
```

```notes
11 = "Com ack, ainda sem marca."
12 = "Nasce a duplicata."
31 = "A linha da inbox, no mesmo COMMIT do efeito."
```

```kotlin name=outbox.kt
import java.util.concurrent.atomic.AtomicLong

val outbox = mutableListOf<String>()
val topico = mutableListOf<String>()
val pendentes = AtomicLong() // o gauge
var kafkaNoAr = false

// relay por polling: uma rodada
fun relay(morreAposAck: Boolean = false) {
    for (evento in outbox.toList()) {
        if (!kafkaNoAr) break
        topico += evento
        if (morreAposAck) break
        outbox -= evento
    }
    pendentes.set(outbox.size.toLong())
}

fun main() {
    // um só commit
    outbox += listOf("ev-1", "ev-2")
    relay()
    println("kafka fora: pendentes=$pendentes")
    kafkaNoAr = true
    relay(morreAposAck = true)
    relay()
    println("topico=$topico pendentes=$pendentes")
    val inbox = mutableSetOf<String>()
    val enviadas = topico.count { inbox.add(it) }
    println("notificações enviadas=$enviadas")
}
```

```output
kafka fora: pendentes=2
topico=[ev-1, ev-1, ev-2] pendentes=0
notificações enviadas=2
```

```notes
12 = "Sem marca."
13 = "Duplicata."
29 = "ON CONFLICT."
```

# A mensagem que não melhora

- Erro transitório (banco fora) melhora com retry e backoff. Erro permanente (JSON inválido, versão de evento desconhecida) vai direto para a DLT.
- Sem configurar, o DefaultErrorHandler do Spring Kafka tenta 10 vezes sem intervalo, loga e segue: a mensagem some em silêncio.
- Retry infinito à mão é o oposto: a partição para.
- Pronto é quando as falhas passam: Kafka parado, evento repetido, evento inválido.

## ideia.md

```md
# A mensagem que não melhora
Erros transitórios melhoram esperando. Os permanentes não.
O padrão do DefaultErrorHandler do Spring Kafka é tentar 10 vezes sem intervalo, logar e seguir. A mensagem some.
Configure backoff e um DeadLetterPublishingRecoverer: a DLT (Dead Letter Topic, Tópico de Mensagens Mortas) guarda headers e exceção, para inspecionar e reprocessar. Alerte sobre a DLT e sobre o lag.
addNotRetryableExceptions manda direto para a DLT o erro que nunca vai passar.
A desserialização falha antes do listener: coloque o ErrorHandlingDeserializer em volta do real.
```

```notes
3 = "FixedBackOff(0, 9) são 10 tentativas: a primeira e 9 retentativas, sem intervalo."
4 = "A DLT usa a mesma partição do registro original, então crie com pelo menos as mesmas partições."
5 = "O contrato do evento tem eventId e versao. Versão desconhecida é erro permanente."
```

```go name=ideia.go
// A mensagem que não melhora
package main

// Erro transitório melhora esperando.
// Permanente não.
// Um consumidor em Go é um laço que você escreve.
// Logou o erro e
// confirmou o offset, a mensagem sumiu.
// Repita o transitório com backoff. Depois publique
// registro e erro na DLT (Dead Letter
// Topic, Tópico de Mensagens Mortas)
// e confirme o offset.
// Alerte DLT e lag.
// O erro sem conserto vai direto à DLT,
// sem retry.
// JSON inválido falha no json.Unmarshal:
// permanente.
```

```notes
9 = "Limite tentativas."
12 = "Copiando o número da partição? A DLT precisa de tantas partições."
14 = "versao desconhecida: permanente."
```

```python name=ideia.md
# A mensagem que não melhora
Erros transitórios melhoram esperando. Os permanentes não.
Em Python, o laço do consumidor Kafka é seu: nada repete nem manda para a DLT (Dead Letter Topic, Tópico de Mensagens Mortas) se você não escrever.
Confirme o offset só depois do sucesso ou depois do envio à DLT.
Erro permanente vai direto para a DLT, com os headers e a exceção, para inspecionar e reprocessar. Alerte sobre a DLT e sobre o lag.
Erro transitório: retry com limite e backoff.
A desserialização também falha: trate registro por registro, para um dado ruim não derrubar o laço.
```

```notes
3 = "O kafka-python e o confluent-kafka só entregam os registros. A política de erro fica com você."
5 = "Versão desconhecida no contrato do evento também é erro permanente."
```

```typescript name=ideia.md
# A mensagem que não melhora
Erros transitórios melhoram esperando. Os permanentes não.
No Node, a política de retry costuma ser código seu: conte as tentativas e espere mais a cada uma.
Quando elas acabam, mande a mensagem para uma **DLT** (Dead Letter Topic, Tópico de Mensagens Mortas) com os headers e o erro, para inspecionar e reprocessar. Alerte sobre a DLT e sobre o lag.
O erro que nunca vai passar vai direto para a DLT, sem retry.
Interprete e valide o payload dentro do tratamento de erro do handler, não antes dele.
```

```notes
4 = "A DLT é um tópico como outro qualquer: escolha as partições dela de propósito."
5 = "O contrato do evento tem eventId e versao. Versão desconhecida é erro permanente."
```

```panel
kind = "table"
title = "Erro → destino"
header = ["Erro", "Melhora esperando?", "Destino"]
rows = [
  ["timeout do banco", "sim", "backoff 0,5-1-2-4 s, depois DLT"],
  ["JSON (JavaScript Object Notation, Notação de Objetos JavaScript) inválido", "não", "DLT direto"],
  ["versão desconhecida", "não", "DLT direto"],
  ["bug no código", "não", "DLT, corrigir e reprocessar"],
]
```

## incidente-particao.log

{{quiz:c3-incident-1}}

## armadilha.java

{{quiz:c3-trap-1}}

# Um trace de ponta a ponta

- O trace atravessa o Kafka no header traceparent; no Spring Kafka a observation vem desligada no template e no listener.
- Com outbox, guardo o traceparent na linha e restauro no relay antes do send.
- Três métricas contam a história: pendentes na outbox, eventos na DLT e lag do consumidor. Id vai no trace e no log, nunca em tag de métrica.
- Log em JSON com traceId e sem dados pessoais.

## ideia.md

```md
# Um trace de ponta a ponta
O trace viaja no header traceparent (W3C Trace Context).
No Spring Kafka, observation-enabled vem desligado nos dois lados. Sem ela, o consumidor começa um trace novo.
A outbox traz um salto a mais: guarde o traceparent na linha e restaure no relay antes do send. Senão o trace quebra no @Scheduled.
A amostragem padrão é 10% (local: 1.0).
Métricas: pendentes na outbox (gauge num número em memória, nunca count(*)), eventos na DLT e lag do consumidor. Id nunca vai em tag.
Log em JSON com traceId e spanId, sem dados pessoais: logo o id do devedor, não o CPF nem o e-mail (LGPD, Lei Geral de Proteção de Dados).
```

```notes
3 = "KafkaTemplate ou RestClient criado à mão (RestClient.create()) não propaga. Use o injetado."
5 = "10% explica \"só alguns traces aparecem\", não um trace partido em dois."
```

```go name=ideia.go
// Um trace de ponta a ponta
package main

// O trace viaja no header traceparent
// (W3C Trace Context).
// Em Go, o propagador global do OpenTelemetry não faz
// nada até você definir: otel.SetTextMapPropagator com
// propagation.TraceContext{}. Com Kafka, injete nos
// headers do registro e extraia no consumidor.
// A outbox traz um salto a mais: guarde o traceparent
// na linha e restaure no relay antes do send.
// Senão ele começa outro trace.
// O SDK de Go amostra tudo;
// veja TraceIDRatioBased.
// Métricas: outbox pendente (gauge em
// memória, nunca count(*)), DLT e lag do
// consumidor. Id fora
// das tags.
// Log em JSON (log/slog) com traceId e spanId, sem
// dados pessoais: id do devedor, nunca CPF ou
// e-mail (LGPD, Lei Geral de Proteção
// de Dados).
```

```notes
9 = "Sem instrumentação, sem header."
14 = "A amostragem descarta traces; não parte um em dois."
```

```python name=ideia.md
# Um trace de ponta a ponta
O trace viaja no header traceparent (W3C Trace Context).
O OpenTelemetry instrumenta por biblioteca. Sem a do seu cliente Kafka, você chama propagate.inject ao enviar e propagate.extract ao consumir.
A outbox traz um salto a mais: guarde o traceparent na linha e restaure no relay antes do send. Um ContextVar da requisição não chega ao relay.
O SDK amostra tudo por padrão: em produção, escolha a razão.
Métricas: pendentes na outbox (gauge num número em memória, nunca count(*)), eventos na DLT e lag do consumidor. Id nunca vai em label.
Log em JSON com trace_id e span_id, sem dados pessoais: logo o id do devedor, não o CPF nem o e-mail (LGPD, Lei Geral de Proteção de Dados).
Em Python:
- `propagate.inject(headers)` ao gravar a linha da outbox.
- No relay, `propagate.extract(...)` e o span do envio com esse contexto.
- `ContextVar` vale dentro do contexto atual, não em outro processo.
```

```notes
3 = "Um header montado à mão ou um cliente sem instrumentação não propaga nada."
5 = "OTEL_TRACES_SAMPLER=parentbased_traceidratio com OTEL_TRACES_SAMPLER_ARG=0.1 amostra 10%."
```

```typescript name=ideia.md
# Um trace de ponta a ponta
O trace viaja no header traceparent (W3C Trace Context).
Uma mensagem só ganha esse header se o seu código ou a sua instrumentação o colocar.
A outbox traz um salto a mais: guarde o traceparent na linha e restaure no relay antes do send, senão o trace quebra ali.
A amostragem é a que você configurar: confira antes de culpar um trace sumido.
Métricas: pendentes na outbox (gauge sobre um número em memória, nunca count(*)), eventos na DLT e lag do consumidor. Id nunca vai em tag.
Log em JSON com traceId e spanId, sem dados pessoais: logo o id do devedor, não o CPF nem o e-mail (LGPD, Lei Geral de Proteção de Dados).
```

```notes
3 = "O `AsyncLocalStorage` guarda um contexto por cadeia de chamadas assíncronas; um relay com timer próprio é outra cadeia."
```

```panel
kind = "flow"
title = "Onde o trace pode quebrar"
caption = "Quebra em dois lugares se você esquecer: observation e relay."
steps = [
  "HTTP span",
  "outbox row",
  "relay span",
  "Kafka header",
  "consumer span",
]
```

## Traceparent.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Traceparent {
    // plays the outbox row
    static Map<String, String> row = new HashMap<>();

    static String traceId(String tp) {
        return tp.split("-")[1];
    }

    static void show(String label, String a, String b) {
        System.out.println(label + ": same trace = "
            + traceId(a).equals(traceId(b)));
    }

    public static void main(String[] x) throws Exception {
        // request thread: current span, then save it
        String tp = "00-4bf92f3577b34da6"
            + "a3ce929d0e0e4736-00f067aa0ba902b7-01";
        row.put("traceparent", tp);

        var relay = Executors.newSingleThreadExecutor();
        // other thread: nothing here knows the request
        String fresh = relay.submit(() -> "00-"
            + "0af7651916cd43dd8448eb211c80319c"
            + "-b7ad6b7169203331-01").get();
        show("without restore", tp, fresh);

        String kept = relay.submit(
            () -> row.get("traceparent")).get();
        show("restored", tp, kept);
        System.out.println(kept); // the header
        relay.shutdown();
    }
}
```

```output
without restore: same trace = false
restored: same trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
19 = "Quatro campos: versão, trace-id, parent-id, flags. A flag 01 = amostrado."
24 = "O span atual do relay não tem nada a ver com a requisição."
```

```go name=traceparent.go
package main

import (
	"context"
	"fmt"
	"strings"
)

type chaveSpan struct{}

// faz o papel da linha do outbox
var linha = map[string]string{}

// span do ctx; sem um, começa um trace novo
func atual(ctx context.Context) string {
	if tp, ok := ctx.Value(chaveSpan{}).(string); ok {
		return tp
	}
	return "00-0af7651916cd43dd8448eb211c80319c" +
		"-b7ad6b7169203331-01"
}

// roda f na goroutine do relay
func noRelay(f func() string) string {
	saida := make(chan string)
	go func() { saida <- f() }()
	return <-saida
}

func mostrar(rotulo, a, b string) {
	igual := strings.Split(a, "-")[1] ==
		strings.Split(b, "-")[1]
	fmt.Println(rotulo+": mesmo trace =", igual)
}

func main() {
	// requisição: o span atual, depois guardado
	tp := "00-4bf92f3577b34da6" +
		"a3ce929d0e0e4736-00f067aa0ba902b7-01"
	req := context.WithValue(context.Background(),
		chaveSpan{}, tp)
	linha["traceparent"] = atual(req)

	novo := noRelay(func() string {
		return atual(context.Background())
	})
	mostrar("sem restaurar", tp, novo)

	mantido := noRelay(func() string {
		return linha["traceparent"]
	})
	mostrar("restaurado", tp, mantido)
	fmt.Println(mantido) // o cabeçalho
}
```

```output
sem restaurar: mesmo trace = false
restaurado: mesmo trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
38 = "Versão, trace-id, parent-id, flags; 01 é amostrado."
44 = "O context do relay é outro."
```

```python name=traceparent.py
from concurrent.futures import ThreadPoolExecutor
from contextvars import ContextVar
from uuid import uuid4

linha: dict[str, str] = {}  # faz o papel da linha da outbox
atual: ContextVar[str] = ContextVar("atual", default="")


def trace_id(tp: str) -> str:
    return tp.split("-")[1]


def atual_ou_novo() -> str:
    return atual.get() or f"00-{uuid4().hex}-b7ad6b7169203331-01"


def mostrar(rotulo: str, a: str, b: str) -> None:
    mesmo = trace_id(a) == trace_id(b)
    print(f"{rotulo}: mesmo trace = {mesmo}")


# thread da requisição: span atual, e depois salvo
tp = ("00-4bf92f3577b34da6"
      "a3ce929d0e0e4736-00f067aa0ba902b7-01")
atual.set(tp)
linha["traceparent"] = tp

with ThreadPoolExecutor(max_workers=1) as relay:
    # outra thread: o contexto da requisição não vai junto
    novo = relay.submit(atual_ou_novo).result()
    mostrar("sem restaurar", tp, novo)

    guardado = relay.submit(linha.get, "traceparent").result()
    mostrar("restaurado", tp, guardado)
    print(guardado)  # o header
```

```output
sem restaurar: mesmo trace = False
restaurado: mesmo trace = True
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
23 = "Quatro campos: versão, trace-id, parent-id, flags. A flag 01 = amostrado."
30 = "A thread do relay não herda o ContextVar de quem fez o submit."
```

```typescript name=traceparent.ts
import { AsyncLocalStorage } from "node:async_hooks";

const contexto = new AsyncLocalStorage<string>();
// faz o papel da linha do outbox
const linha = new Map<string, string>();

// span do contexto; sem um, um trace novo
function atual(): string {
  return contexto.getStore() ??
    "00-0af7651916cd43dd8448eb211c80319c" +
      "-b7ad6b7169203331-01";
}

// o timer do relay nasce fora de qualquer requisição
function noRelay(ler: () => string): Promise<string> {
  return new Promise((pronto) => {
    setTimeout(() => pronto(ler()), 10);
  });
}

function mostrar(rotulo: string, a: string, b: string): void {
  const igual = a.split("-")[1] === b.split("-")[1];
  console.log(`${rotulo}: mesmo trace = ${igual}`);
}

// requisição: o span atual, depois guardado
const tp = "00-4bf92f3577b34da6" +
  "a3ce929d0e0e4736-00f067aa0ba902b7-01";
contexto.run(tp, () => linha.set("traceparent", atual()));

const novo = await noRelay(atual);
mostrar("sem restaurar", tp, novo);

const mantido = await noRelay(() => linha.get("traceparent")!);
mostrar("restaurado", tp, mantido);
console.log(mantido); // o cabeçalho
```

```output
sem restaurar: mesmo trace = false
restaurado: mesmo trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
29 = "Versão, trace-id, parent-id, flags; 01 é amostrado."
31 = "O contexto do relay é outro."
```

```kotlin name=traceparent.kt
import kotlin.coroutines.AbstractCoroutineContextElement
import kotlin.coroutines.CoroutineContext
import kotlinx.coroutines.*

class Trace(val pai: String) :
    AbstractCoroutineContextElement(Key) {
    companion object Key : CoroutineContext.Key<Trace>
}

// o span desta coroutine; sem um, um trace novo
suspend fun spanAtual(): String =
    currentCoroutineContext()[Trace]?.pai
        ?: ("00-0af7651916cd43dd8448eb211c80319c" +
            "-b7ad6b7169203331-01")

fun mostrar(rotulo: String, a: String, b: String) {
    val igual = a.split("-")[1] == b.split("-")[1]
    println("$rotulo: mesmo trace = $igual")
}

fun main() = runBlocking {
    // o relay tem escopo próprio, fora de qualquer requisição
    val relay = CoroutineScope(Dispatchers.Default)
    val linha = mutableMapOf<String, String>() // linha da outbox
    val tp = "00-4bf92f3577b34da6" +
        "a3ce929d0e0e4736-00f067aa0ba902b7-01"

    withContext(Trace(tp)) { // a requisição
        linha["traceparent"] = spanAtual()
        val novo = relay.async { spanAtual() }.await()
        mostrar("sem restaurar", tp, novo)
    }

    val salvo = Trace(linha.getValue("traceparent"))
    val mantido = relay.async(salvo) { spanAtual() }.await()
    mostrar("restaurado", tp, mantido)
    println(mantido) // o cabeçalho
}
```

```output
sem restaurar: mesmo trace = false
restaurado: mesmo trace = true
00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01
```

```notes
25 = "Quatro campos: versão, trace-id, parent-id, flags. A flag 01 significa amostrado."
30 = "`relay.async` usa o escopo do relay: o contexto da requisição não vai junto."
```

```panel
kind = "list"
track = "java"
title = "No Spring"
items = [
  "`spring.kafka.template.observation-enabled: true`",
  "`spring.kafka.listener.observation-enabled: true`",
  "Propagator.inject ao gravar; extract + tracer.withSpan no relay.",
]
```

```panel
kind = "list"
track = "go"
title = "Em Go"
items = [
  "Subida: defina o propagador.",
  "Ao salvar: Inject na linha da outbox.",
  "Relay: Extract, abra um span, Inject nos headers.",
]
```

## incidente-lento.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Com várias réplicas, o SKIP LOCKED pode publicar eventos da mesma cobrança fora de ordem: um relay ativo por vez, ou outbox dividida por hash.
- Debezium: latência quase zero e ordem do commit, mas Kafka Connect e um slot que pode encher o disco.
- Lag tem formato, e amostragem tem trade-off.

## incidente-rebalance.log

{{quiz:c5-incident-1}}

## ordem-e-cdc.md

```md
# Ordem e CDC
A réplica A pega CobrancaCriada e a B pega CobrancaPaga: qualquer uma pode publicar primeiro.
Correção: um relay ativo (pg_try_advisory_lock) ou outbox dividida por hash do id. Registre num ADR (Architecture Decision Record, Registro de Decisão de Arquitetura).
O CDC lê o log e segue a ordem do commit, sem SELECT.
O custo: Kafka Connect e um slot de replicação. Com o conector parado, o slot segura WAL até encher o disco.
Polling neste tamanho; CDC com volume alto.
```

```notes
3 = "pg_try_advisory_lock não bloqueia: quem não pega só pula a rodada."
5 = "Monitore o WAL retido por slot."
```

```panel
kind = "table"
title = "Polling x CDC"
header = ["", "Polling", "CDC (Debezium)"]
rows = [
  ["Latência", "até um intervalo de polling", "quase imediata"],
  ["Carga no banco", "um SELECT por rodada", "nenhuma consulta; lê o log"],
  ["Ordem", "depende de como as réplicas dividem as linhas", "ordem de commit"],
  ["Operação", "um job agendado no serviço", "Kafka Connect, conector, slot"],
]
```

```panel
kind = "list"
title = "Amostragem em produção"
items = [
  "**Head-based** decide no início do trace: barata, mas perde os lentos raros.",
  "**Tail-based** decide depois que o trace termina: o OpenTelemetry Collector segura os spans e guarda os com erro, os lentos e uma fração pequena do resto. Custa memória no Collector.",
]
```
