+++
title = "Tempo real"
npc = "Sinaleiro Eustáquio"
hello = [
  "Daqui da torre eu aviso as ilhas assim que o barco aparece no horizonte.",
  "Ninguém precisa remar até aqui de hora em hora para perguntar. E quem perdeu um sinal me diz o último número que viu.",
]
after = "Quem só escuta, ganha alto-falante. Quem conversa, ganha rádio. E todo mundo ganha um ping."

[techniques.sse-last-event-id]
name = "SSE com Last-Event-ID"
desc = "Quando só o servidor fala, use SSE com id em cada evento: o EventSource reconecta sozinho e manda o Last-Event-ID para retomar dali."

[techniques.cross-instance-pubsub]
name = "Pub/sub entre instâncias"
desc = "Com várias instâncias, o evento vai para um canal que todas assinam (Redis Pub/Sub, fanout, grupo por instância) e cada uma entrega às conexões locais."

[techniques.heartbeat-below-timeout]
name = "Heartbeat abaixo do timeout"
desc = "Conexão longa troca ping (: ping no SSE, ping/pong no WebSocket) em intervalo menor que o idle timeout do balanceador, senão cai sozinha."
+++

# Quem fala, e com que frequência

- A direção escolhe o canal: o cliente só escuta, SSE; os dois falam o tempo todo, WebSocket; muda pouco e pode atrasar, polling.
- Short polling espera em média meio intervalo e custa N clientes ÷ intervalo em req/s, quase todas vazias.
- Long polling segura a pergunta até ter evento: latência de uma ida pela rede, com uma requisição pendurada por cliente.
- SSE e WebSocket têm a mesma latência. A diferença é operar: SSE é HTTP, reconecta sozinho e retoma com Last-Event-ID.

## ideia.md

```md
# Quatro jeitos de saber da encomenda
- **Short polling**: descer na portaria a cada meia hora. Em HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) comum.
- **Long polling**: sentar na portaria até a encomenda chegar, e descer de novo.
- **SSE** (Server-Sent Events, Eventos Enviados pelo Servidor): o interfone ligado; só o porteiro fala.
- **WebSocket**: rádio de duas vias; os dois falam quando quiserem.
**Regra prática**: o cliente só escuta, SSE. Os dois conversam o tempo todo, WebSocket. Muda pouco e pode atrasar, polling.
```

```notes
2 = "Espera média de metade do intervalo: o evento cai em qualquer ponto entre duas perguntas. O intervalo inteiro é o pior caso."
3 = "No Spring é um `DeferredResult`: libera a thread do servlet até alguém chamar `setResult`."
```

```kotlin name=ideia.md
# Quatro jeitos de saber da encomenda
- **Short polling**: descer na portaria a cada meia hora. Em HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) comum.
- **Long polling**: sentar na portaria até a encomenda chegar, e descer de novo.
- **SSE** (Server-Sent Events, Eventos Enviados pelo Servidor): o interfone ligado; só o porteiro fala.
- **WebSocket**: rádio de duas vias; os dois falam quando quiserem.
**Regra prática**: o cliente só escuta, SSE. Os dois conversam o tempo todo, WebSocket. Muda pouco e pode atrasar, polling.
```

```notes
2 = "Espera média de metade do intervalo: o evento cai em qualquer ponto entre duas perguntas. O intervalo inteiro é o pior caso."
3 = "No Ktor o handler `suspend` espera o evento sem segurar uma thread."
```

```python name=ideia.md
# Quatro jeitos de saber da encomenda
- **Short polling**: descer na portaria a cada meia hora. Em HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) comum.
- **Long polling**: sentar na portaria até a encomenda chegar, e descer de novo.
- **SSE** (Server-Sent Events, Eventos Enviados pelo Servidor): o interfone ligado; só o porteiro fala.
- **WebSocket**: rádio de duas vias; os dois falam quando quiserem.
**Regra prática**: o cliente só escuta, SSE. Os dois conversam o tempo todo, WebSocket. Muda pouco e pode atrasar, polling.
```

```notes
2 = "Espera média de metade do intervalo: o evento cai em qualquer ponto entre duas perguntas. O intervalo inteiro é o pior caso."
3 = "No FastAPI: `async def` com `asyncio.wait_for`; não segura thread."
```

```panel
kind = "table"
title = "As quatro lado a lado"
caption = "SSE é HTTP com `text/event-stream` e reconecta sozinho, informando o último id recebido (`Last-Event-ID`). WebSocket faz Upgrade (`101 Switching Protocols`), aceita binário, e reconectar é com você."
header = ["Técnica", "Latência", "Bom para"]
rows = [
  ["Short polling", "meio intervalo", "status que muda pouco"],
  ["Long polling", "uma ida", "rede que bloqueia conexão longa"],
  ["SSE", "uma ida", "painel, rastreio, tokens de LLM (Large Language Model, Modelo de Linguagem Grande)"],
  ["WebSocket", "uma ida", "chat, colaboração, jogo"],
]
```

## Canais.java

```java
public class Canais {
    // os cinco eventos do laboratório, em ms
    static int[] EV = {2300, 7100, 7400,
                       15800, 24000};
    static int D = 100;     // uma ida pela rede
    static int N = 100_000; // clientes

    public static void main(String[] a) {
        // short polling: pergunta a cada 5 s
        int reqs = 0, soma = 0, i = 0;
        for (int t = 0; t < 30_000; t += 5_000) {
            reqs++;
            while (i < EV.length && EV[i] <= t + D)
                soma += t + 2 * D - EV[i++];
        }
        mostrar("polling 5 s", soma, reqs);

        // long polling: segura até o evento
        reqs = 0; soma = 0; i = 0;
        for (int t = 0; t < 30_000; ) {
            reqs++;
            int resp = t + D + 20_000; // timeout
            if (i < EV.length) resp = Math.min(
                resp, Math.max(t + D, EV[i]));
            while (i < EV.length && EV[i] <= resp)
                soma += resp + D - EV[i++];
            t = resp + D; // pede de novo na hora
        }
        mostrar("long polling", soma, reqs);

        // SSE e WebSocket: conexão já aberta
        System.out.println("SSE/WebSocket   "
            + D + " ms  só a conexão inicial");
    }

    static void mostrar(String s, int soma, int r) {
        int rps = r * N / 30; // = N / intervalo
        System.out.printf("%-13s %5d ms  %d req  %d/s%n",
            s, soma / EV.length, r, rps);
    }
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  só a conexão inicial
```

```notes
14 = "O evento espera a próxima pergunta, mais a volta: 2,3 s espera até 5,2 s."
27 = "Uma requisição por evento ou por timeout, não por intervalo. Com eventos raros, sobra só a do timeout."
37 = "6 perguntas em 30 s é uma a cada 5 s: 100 mil ÷ 5 = 20 mil req/s, quase todas vazias."
```

```kotlin name=canais.kt
// os cinco eventos do laboratório, em ms
val EV = listOf(2300, 7100, 7400, 15800, 24000)
const val D = 100           // uma viagem pela rede
const val N = 100_000

fun mostrar(nome: String, total: Int, pedidos: Int) {
    val rps = pedidos * N / 30 // = N / intervalo
    println("%-13s %5d ms  %d req  %d/s".format(
        nome, total / EV.size, pedidos, rps))
}

// short polling: pergunta a cada 5 s
fun shortPolling() {
    val pendentes = ArrayDeque(EV)
    var total = 0
    val consultas = (0..<30_000 step 5_000).toList()
    for (t in consultas)
        while (pendentes.isNotEmpty()
                && pendentes.first() <= t + D)
            total += t + 2 * D -
                pendentes.removeFirst()
    mostrar("polling 5 s", total, consultas.size)
}

// long polling: segura até o evento
fun longPolling() {
    val pendentes = ArrayDeque(EV)
    var total = 0
    var pedidos = 0
    var t = 0
    while (t < 30_000) {
        pedidos++
        val limite = t + D + 20_000
        val resposta = pendentes.firstOrNull()
            ?.coerceIn(t + D, limite) ?: limite
        while (pendentes.isNotEmpty()
                && pendentes.first() <= resposta)
            total += resposta + D - pendentes.removeFirst()
        t = resposta + D
    }
    mostrar("long polling", total, pedidos)
}

fun main() {
    shortPolling()
    longPolling()
    // SSE e WebSocket: conexão já aberta
    println("SSE/WebSocket   " +
        "$D ms  só a conexão inicial")
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  só a conexão inicial
```

```notes
7 = "6 perguntas em 30 s é uma a cada 5 s: 100 mil ÷ 5 = 20 mil req/s, quase todas vazias."
20 = "O evento espera a próxima pergunta, mais a volta: 2,3 s espera até 5,2 s."
35 = "O `coerceIn` mantém a resposta entre a chegada do pedido e o timeout. É uma requisição por evento ou por timeout, não por intervalo."
```

```python name=canais.py
EVENTOS = [2300, 7100, 7400, 15800, 24000]  # ms
VIAGEM = 100  # uma viagem pela rede
CLIENTES = 100_000


def mostrar(nome: str, soma: int, pedidos: int) -> None:
    por_segundo = pedidos * CLIENTES // 30  # = N / intervalo
    print(f"{nome:<13} {soma // len(EVENTOS):5} ms"
          f"  {pedidos} req  {por_segundo}/s")


# short polling: pergunta a cada 5 s
fila, soma, pedidos = list(EVENTOS), 0, 0
for perguntou in range(0, 30_000, 5_000):
    pedidos += 1
    while fila and fila[0] <= perguntou + VIAGEM:
        soma += perguntou + 2 * VIAGEM - fila.pop(0)
mostrar("polling 5 s", soma, pedidos)

# long polling: segura até o evento
fila, soma, pedidos, perguntou = list(EVENTOS), 0, 0, 0
while perguntou < 30_000:
    pedidos += 1
    resposta = perguntou + VIAGEM + 20_000  # timeout
    if fila:
        resposta = min(resposta, max(perguntou + VIAGEM, fila[0]))
    while fila and fila[0] <= resposta:
        soma += resposta + VIAGEM - fila.pop(0)
    perguntou = resposta + VIAGEM  # pergunta de novo na hora
mostrar("long polling", soma, pedidos)

# SSE e WebSocket: conexão já aberta
print(f"SSE/WebSocket   {VIAGEM} ms  só a conexão inicial")
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  só a conexão inicial
```

```notes
17 = "O evento espera a próxima pergunta mais a volta: 2,3 s espera até 5,2 s."
26 = "Um pedido por evento ou timeout, não por intervalo. Com eventos raros, sobra só o do timeout."
7 = "6 perguntas em 30 s são uma a cada 5 s: 100 mil ÷ 5 = 20 mil req/s, quase tudo vazio."
```

```go name=canais.go
package main

import "fmt"

// os cinco eventos do lab, em ms
var eventos = []int{2300, 7100, 7400,
	15800, 24000}

const (
	ida      = 100 // uma ida pela rede
	clientes = 100_000
)

func main() {
	// short polling: pergunta a cada 5 s
	reqs, soma, i := 0, 0, 0
	for t := 0; t < 30_000; t += 5_000 {
		reqs++
		for i < len(eventos) && eventos[i] <= t+ida {
			soma += t + 2*ida - eventos[i]
			i++
		}
	}
	mostrar("polling 5 s", soma, reqs)

	// long polling: segura até o evento
	reqs, soma, i = 0, 0, 0
	for t := 0; t < 30_000; {
		reqs++
		resp := t + ida + 20_000 // timeout
		if i < len(eventos) {
			resp = min(resp, max(t+ida, eventos[i]))
		}
		for i < len(eventos) && eventos[i] <= resp {
			soma += resp + ida - eventos[i]
			i++
		}
		t = resp + ida // já pergunta de novo
	}
	mostrar("long polling", soma, reqs)

	// SSE e WebSocket: conexão já aberta
	fmt.Printf("SSE/WebSocket   %d ms  "+
		"só a conexão inicial\n", ida)
}

func mostrar(nome string, soma, r int) {
	rps := r * clientes / 30 // = N / intervalo
	fmt.Printf("%-13s %5d ms  %d req  %d/s\n",
		nome, soma/len(eventos), r, rps)
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  só a conexão inicial
```

```notes
20 = "O evento espera a próxima pergunta, mais a volta: 2,3 s espera até 5,2 s."
38 = "Uma requisição por evento ou por timeout, não por intervalo. Com eventos raros, sobra só a do timeout."
48 = "6 perguntas em 30 s é uma a cada 5 s: 100 mil ÷ 5 = 20 mil req/s, quase todas vazias."
```

```typescript name=canais.ts
// os cinco eventos do laboratório, em ms
const EV = [2300, 7100, 7400, 15800, 24000];
const D = 100;     // uma ida pela rede
const N = 100_000; // clientes

// short polling: pergunta a cada 5 s
let reqs = 0, soma = 0, i = 0;
for (let t = 0; t < 30_000; t += 5_000) {
  reqs++;
  while (i < EV.length && EV[i] <= t + D)
    soma += t + 2 * D - EV[i++];
}
mostrar("polling 5 s", soma, reqs);

// long polling: segura até o evento
reqs = 0; soma = 0; i = 0;
for (let t = 0; t < 30_000; ) {
  reqs++;
  let resp = t + D + 20_000; // timeout
  if (i < EV.length) resp = Math.min(
    resp, Math.max(t + D, EV[i]));
  while (i < EV.length && EV[i] <= resp)
    soma += resp + D - EV[i++];
  t = resp + D; // pede de novo na hora
}
mostrar("long polling", soma, reqs);

// SSE e WebSocket: conexão já aberta
console.log(`SSE/WebSocket   ${D} ms  só a conexão inicial`);

function mostrar(s: string, total: number, r: number) {
  const rps = Math.trunc((r * N) / 30); // = N / intervalo
  const ms = Math.trunc(total / EV.length);
  console.log(`${s.padEnd(13)} ${String(ms).padStart(5)} ms`
    + `  ${r} req  ${rps}/s`);
}
```

```output
polling 5 s    2880 ms  6 req  20000/s
long polling    100 ms  6 req  20000/s
SSE/WebSocket   100 ms  só a conexão inicial
```

```notes
11 = "O evento espera a próxima pergunta, mais a volta: 2,3 s espera até 5,2 s."
24 = "Uma requisição por evento ou por timeout, não por intervalo. Com eventos raros, sobra só a do timeout."
32 = "6 perguntas em 30 s é uma a cada 5 s: 100 mil ÷ 5 = 20 mil req/s, quase todas vazias."
```

## incidente-decisao.txt

{{quiz:c1-incident-1}}

# SSE no Spring: retomar de onde parou

- SSE é texto: blocos id, event e data, separados por linha em branco, numa resposta que não termina.
- Ao reconectar, o EventSource manda Last-Event-ID, e o servidor reenvia o que veio depois, se guardou histórico.
- No Spring MVC o endpoint devolve um SseEmitter com timeout explícito, guardado por pedido e removido em onCompletion, onTimeout e onError.
- Conexão ociosa não segura thread, mas segura conexão, buffer e descritor de arquivo.

## ideia.md

```md
# SSE no Spring
- No Spring MVC (Model-View-Controller, Modelo-Visão-Controlador), o endpoint produz `text/event-stream` e devolve um **SseEmitter**.
- O controller guarda o emitter por pedido e chama `send(event().id(v).name("status").data(s))`.
- `IOException` no send: o cliente foi embora. Chame `completeWithError`.
- Ao reconectar, o EventSource manda **Last-Event-ID**; o servidor relê o que veio depois.
- **Timeout explícito** e remoção em `onCompletion`, `onTimeout` e `onError`, senão o emitter vaza.
```

```notes
3 = "Use a versão do agregado ou o offset como id: é o que permite reler."
6 = "Sem timeout, vale o do Tomcat: 30 s, e o navegador reconecta sem parar. Ocioso, não segura thread. No WebFlux: `Flux<ServerSentEvent<T>>`."
```

```panel
kind = "text"
title = "Como sai no fio"
caption = "Linha que começa com `:` é comentário e serve de heartbeat. Sem flush, o evento fica no buffer."
lines = [
  "`id: 7`",
  "`event: status`",
  "`data: {\"pedido\":1001,\"status\":\"SAIU_PARA_ENTREGA\"}`",
  "(linha em branco fecha o evento)",
  "`: ping`",
]
```

## Retomar.java

```java
import java.util.*;

public class Retomar {
    record Evento(int id, String dado) {}
    static List<Evento> log = new ArrayList<>();

    // um evento no formato text/event-stream
    static String sse(Evento e) {
        return "id: " + e.id() + "\ndata: "
            + e.dado() + "\n";
    }

    // o servidor relê do log o que veio depois
    static void conectar(int lastEventId) {
        System.out.println("> GET /eventos"
            + " Last-Event-ID: " + lastEventId);
        for (Evento e : log)
            if (e.id() > lastEventId)
                System.out.println(sse(e));
    }

    static void publicar(String dado) {
        log.add(new Evento(log.size() + 1, dado));
    }

    public static void main(String[] args) {
        publicar("saiu para entrega");
        publicar("na sua rua");
        conectar(0);
        // a conexão cai; chegam dois eventos
        publicar("chegando");
        publicar("entregue");
        // EventSource reconecta com o último id
        conectar(2);
    }
}
```

```output
> GET /eventos Last-Event-ID: 0
id: 1
data: saiu para entrega

id: 2
data: na sua rua

> GET /eventos Last-Event-ID: 2
id: 3
data: chegando

id: 4
data: entregue
```

```notes
5 = "Sem histórico guardado, não há o que reler: o servidor só manda o novo."
18 = "O id é o último que o cliente JÁ tem: maior estrito."
```

## armadilha.java

{{quiz:c2-trap-1}}

# SSE no Ktor: retomar de onde parou {track=kotlin}

- SSE é texto: blocos de id, event e data, separados por linha em branco, numa resposta que não termina.
- Ao reconectar, o EventSource manda Last-Event-ID, e o servidor reenvia o que veio depois, se guardou histórico.
- No Ktor, o `respondTextWriter` com o content type `text/event-stream` mantém a resposta aberta, e o código escreve cada evento.
- Enquanto espera suspensa, a conexão não prende thread, mas ocupa uma corrotina, um socket e um descritor de arquivo.

## ideia.md

```md
# SSE no Ktor
- `call.respondTextWriter(ContentType.Text.EventStream)` mantém a resposta aberta enquanto o bloco roda.
- `flush()` envia o que foi escrito; sem ele, o evento pode ficar no buffer.
- Ao reconectar, o EventSource manda **Last-Event-ID**, lido de `call.request.headers`.
- Eventos ao vivo: um `Channel` por conexão; o produtor publica em cada um.
- Espere com uma chamada de suspensão: a corrotina libera a thread. Uma chamada bloqueante a segura.
```

```notes
2 = "O bloco é uma função `suspend`: dá para esperar o próximo evento dentro dele."
3 = "Dentro do bloco, `try`/`finally` funciona como em qualquer função."
5 = "O produtor acha os canais no mapa `inscritos` e usa `trySend`, que nunca espera. Escolha o tamanho do buffer de cada canal."
```

```panel
kind = "text"
title = "O que passa no fio"
caption = "Uma linha que começa com `:` é comentário e serve de heartbeat. Sem flush, o evento fica no buffer."
lines = [
  "`id: 7`",
  "`event: status`",
  "`data: {\"pedido\":1001,\"status\":\"SAIU_PARA_ENTREGA\"}`",
  "(uma linha em branco fecha o evento)",
  "`: ping`",
]
```

## retomar.kt

```kotlin
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.statement.bodyAsText
import io.ktor.http.ContentType
import io.ktor.server.response.respondTextWriter
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import io.ktor.server.testing.testApplication

data class Evento(val id: Int, val dado: String) {
    // um evento no formato text/event-stream
    fun sse() = "id: $id\ndata: $dado\n\n"
}

val historico = mutableListOf<Evento>()

fun publicar(dado: String) {
    historico += Evento(historico.size + 1, dado)
}

fun main() = testApplication {
    routing {
        get("/eventos") {
            val ultimoId = call.request
                .headers["Last-Event-ID"]?.toInt() ?: 0
            call.respondTextWriter(
                    ContentType.Text.EventStream) {
                // relê o que veio depois desse id
                historico.filter { it.id > ultimoId }
                    .forEach { write(it.sse()) }
                flush()
            }
        }
    }

    suspend fun conectar(ultimoId: Int) {
        println("> GET /eventos Last-Event-ID: $ultimoId")
        val resposta = client.get("/eventos") {
            header("Last-Event-ID", ultimoId)
        }
        print(resposta.bodyAsText())
    }

    publicar("saiu para entrega")
    publicar("na sua rua")
    conectar(0)
    // a conexão cai; chegam dois eventos
    publicar("chegando")
    publicar("entregue")
    // o EventSource reconecta com o último id
    conectar(2)
}
```

```output
> GET /eventos Last-Event-ID: 0
id: 1
data: saiu para entrega

id: 2
data: na sua rua

> GET /eventos Last-Event-ID: 2
id: 3
data: chegando

id: 4
data: entregue
```

```notes
15 = "Sem histórico guardado, não há o que reler: o servidor só manda o novo."
29 = "O id é o último que o cliente JÁ tem: maior estrito."
```

## armadilha.kt

{{quiz:c2-trap-5}}

# SSE no FastAPI: retomar de onde parou {track=python}

- SSE é texto: blocos de id, event e data, separados por linha em branco, numa resposta que não termina.
- Na reconexão, o EventSource manda Last-Event-ID, e o servidor reenvia o que veio depois, se guardou histórico.
- No FastAPI o endpoint declara `response_class=EventSourceResponse` e dá `yield` de um `ServerSentEvent` a cada novidade.
- Uma conexão `async def` parada não segura thread, mas segura uma corrotina, um buffer e um descritor de arquivo.

## ideia.md

```md
# SSE no FastAPI
- O `EventSourceResponse` (de `fastapi.sse`) transforma um **gerador assíncrono** em `text/event-stream`: um `yield`, um evento.
- `ServerSentEvent(data=obj)` manda JSON; `raw_data` manda a string exatamente como está.
- Na reconexão, o EventSource manda **Last-Event-ID**, que chega como parâmetro `Header()`.
- Eventos ao vivo: uma `asyncio.Queue` por conexão, registrada no começo e retirada quando a conexão termina.
- Espere com `await`: uma chamada bloqueante para o **event loop**, e todas as conexões juntas.
```

```notes
2 = "Dentro de um gerador, `try`/`finally` funciona como em qualquer função."
3 = "Sem `raw_data`, a string sai entre aspas: `data` é sempre serializado em JSON."
6 = "Parado por 15 s, o FastAPI manda sozinho um comentário `: ping`."
```

```panel
kind = "text"
title = "O que passa no fio"
caption = "Linha que começa com `:` é comentário e serve de heartbeat. O FastAPI escreve `data` antes de `id`; a ordem dos campos não importa."
lines = [
  "`data: saiu para entrega`",
  "`id: 1`",
  "(linha em branco fecha o evento)",
  "`: ping`",
]
```

## retomar.py

```python
from typing import Annotated

from fastapi import FastAPI, Header
from fastapi.sse import EventSourceResponse, ServerSentEvent
from fastapi.testclient import TestClient

app = FastAPI()
historico: list[str] = ["saiu para entrega", "na sua rua"]


# o servidor relê do log o que veio depois
@app.get("/eventos", response_class=EventSourceResponse)
async def eventos(last_event_id: Annotated[int, Header()] = 0):
    for n, status in enumerate(historico, start=1):
        if n > last_event_id:
            yield ServerSentEvent(raw_data=status, id=str(n))


cliente = TestClient(app)


def conectar(ultimo: int) -> None:
    print(f"> GET /eventos Last-Event-ID: {ultimo}")
    cabecalhos = {"Last-Event-ID": str(ultimo)}
    print(cliente.get("/eventos", headers=cabecalhos).text, end="")


conectar(0)
# a conexão cai; chegam dois eventos
historico += ["chegando", "entregue"]
# o EventSource reconecta com o último id
conectar(2)
```

```output
> GET /eventos Last-Event-ID: 0
data: saiu para entrega
id: 1

data: na sua rua
id: 2

> GET /eventos Last-Event-ID: 2
data: chegando
id: 3

data: entregue
id: 4
```

```notes
8 = "Sem histórico guardado não há o que reler: o servidor só manda o novo."
15 = "O id é o do último que o cliente JÁ tem: estritamente maior."
```

## armadilha.py

{{quiz:c2-trap-3}}

# SSE em Go: retomar de onde parou {track=go}

- SSE é texto: blocos id, event e data, separados por linha em branco, numa resposta que não termina.
- Ao reconectar, o EventSource manda Last-Event-ID, e o servidor reenvia o que veio depois, se guardou histórico.
- No net/http o handler escreve cada evento e envia com Flush; o stream vive enquanto o handler não retorna.
- Quando o cliente vai embora, r.Context() é cancelado: o handler retorna e remove o seu canal.

## ideia.md

```md
# SSE em Go
- O handler define `Content-Type: text/event-stream`, escreve cada evento e chama Flush.
- `http.NewResponseController(w).Flush()` envia na hora o que está no buffer.
- Cada cliente tem um channel; o handler espera nele e em `r.Context().Done()`.
- Ao reconectar, o EventSource manda **Last-Event-ID**; o servidor relê o que veio depois.
- O **WriteTimeout** do servidor vale para a resposta inteira: tire-o do stream com `SetWriteDeadline(time.Time{})`.
```

```notes
5 = "Use a versão do pedido ou o offset como id: é o que permite reler."
6 = "O `WriteTimeout` é zero, sem limite, se você não definir. Um stream ocioso ainda segura uma goroutine, uma conexão e um descritor de arquivo."
```

## retomar.go

```go
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"strconv"
)

var historico = []string{"saiu para entrega", "na sua rua"}

func eventos(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/event-stream")
	// cabeçalho ausente vale 0
	ultimo, _ := strconv.Atoi(r.Header.Get("Last-Event-ID"))
	rc := http.NewResponseController(w)
	for i := max(ultimo, 0); i < len(historico); i++ {
		fmt.Fprintf(w, "id: %d\ndata: %s\n\n",
			i+1, historico[i])
		rc.Flush() // envia já
	}
}

func conectar(url, ultimoID string) {
	fmt.Println("> GET /eventos Last-Event-ID:", ultimoID)
	req, _ := http.NewRequest("GET", url, nil)
	req.Header.Set("Last-Event-ID", ultimoID)
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		fmt.Println(err)
		return
	}
	defer resp.Body.Close()
	corpo, _ := io.ReadAll(resp.Body)
	fmt.Print(string(corpo))
}

func main() {
	srv := httptest.NewServer(http.HandlerFunc(eventos))
	defer srv.Close()
	conectar(srv.URL, "0")
	// a conexão cai; chegam dois eventos
	historico = append(historico, "chegando", "entregue")
	// EventSource reconecta com o último id
	conectar(srv.URL, "2")
}
```

```output
> GET /eventos Last-Event-ID: 0
id: 1
data: saiu para entrega

id: 2
data: na sua rua

> GET /eventos Last-Event-ID: 2
id: 3
data: chegando

id: 4
data: entregue
```

```notes
11 = "Sem histórico guardado, não há o que reler: o servidor só manda o novo."
18 = "Os ids começam em 1, então o índice `ultimo` é o primeiro evento que o cliente não viu."
```

## armadilha.go

{{quiz:c2-trap-2}}

# SSE no Node.js: retomar de onde parou {track=js-ts}

- SSE é texto: blocos id, event e data, separados por linha em branco, numa resposta que não termina.
- Ao reconectar, o EventSource manda Last-Event-ID, e o servidor reenvia o que veio depois, se guardou histórico.
- Com node:http o handler deixa a resposta aberta, guarda por pedido e remove quando ela fecha.
- Conexão ociosa não segura thread, mas segura conexão, buffer e descritor de arquivo.

## ideia.md

```md
# SSE no Node.js
- Com **node:http**, o handler manda `content-type: text/event-stream` e deixa a resposta aberta: cada `res.write` envia um pedaço.
- O servidor guarda as respostas abertas por pedido, num `Map` de `Set`s, e escreve em cada uma.
- O cliente foi embora: a resposta emite `close`. É ali que ela sai do `Set`.
- Ao reconectar, o EventSource manda **Last-Event-ID**, lido em `req.headers["last-event-id"]`.
- O servidor relê do histórico o que veio depois desse id.
```

```notes
2 = "Por padrão o Node não corta uma resposta ociosa; quem costuma cortar é o balanceador na frente."
6 = "Use a versão do agregado ou o offset como id: é o que permite reler."
```

```panel
kind = "text"
title = "Como sai no fio"
caption = "Linha que começa com `:` é comentário e serve de heartbeat. Uma camada de compressão pode segurar o evento: dê flush."
lines = [
  "`id: 7`",
  "`event: status`",
  "`data: {\"pedido\":1001,\"status\":\"SAIU_PARA_ENTREGA\"}`",
  "(linha em branco fecha o evento)",
  "`: ping`",
]
```

```panel
kind = "table"
title = "WebSocket no Node.js: a biblioteca `ws`"
caption = "O `ws` não tem broker: o fan-out entre instâncias é você quem monta."
header = ["Peça", "Faz"]
rows = [
  ["`new WebSocketServer({ server })`", "liga o suporte"],
  ["`socket.on(\"message\", ...)`", "recebe de um cliente"],
  ["`socket.send(data)`", "envia a uma conexão"],
  ["um `Set` de sockets por tópico", "em memória: só esta instância"],
  ["Redis Pub/Sub", "alcança todas as instâncias"],
]
```

## retomar.ts

```typescript
type Evento = { id: number; dado: string };
const log: Evento[] = [];

// um evento no formato text/event-stream
function sse(e: Evento): string {
  return `id: ${e.id}\ndata: ${e.dado}\n`;
}

// o servidor relê do log o que veio depois
function conectar(lastEventId: number) {
  console.log(`> GET /eventos Last-Event-ID: ${lastEventId}`);
  for (const e of log)
    if (e.id > lastEventId)
      console.log(sse(e));
}

function publicar(dado: string) {
  log.push({ id: log.length + 1, dado });
}

publicar("saiu para entrega");
publicar("na sua rua");
conectar(0);
// a conexão cai; chegam dois eventos
publicar("chegando");
publicar("entregue");
// EventSource reconecta com o último id
conectar(2);
```

```output
> GET /eventos Last-Event-ID: 0
id: 1
data: saiu para entrega

id: 2
data: na sua rua

> GET /eventos Last-Event-ID: 2
id: 3
data: chegando

id: 4
data: entregue
```

```notes
2 = "Sem histórico guardado, não há o que reler: o servidor só manda o novo."
13 = "O id é o último que o cliente JÁ tem: maior estrito."
```

## armadilha.ts

{{quiz:c2-trap-4}}

# O evento chegou na instância errada

- Emitters e sessões WebSocket vivem na memória de uma instância; o evento pode cair noutra.
- No mesmo consumer group, cada registro vai para uma instância só: em homologação funciona, em produção só parte recebe.
- Correção: fan-out pub/sub entre instâncias, e cada uma entrega às suas conexões locais.
- Sticky session não resolve: prende o cliente numa instância, não leva o evento até ela.
- Com STOMP, enableSimpleBroker só enxerga a própria instância; enableStompBrokerRelay no RabbitMQ faz o fan-out.

## ideia.md

```md
# O aviso caiu na mesa errada
Central com dez atendentes: o aviso da dona Maria caiu no 3, e ela está na linha do 7.
- Emitters e sessões WebSocket ficam na memória de **uma** instância. O evento cai numa; o cliente pode estar noutra.
- **Correção**: quem recebe publica num canal que todas assinam (Redis Pub/Sub, fanout exchange do RabbitMQ). Cada uma entrega às conexões locais.
- **Sticky session não resolve**: prende o cliente numa instância, não leva o evento até ela.
```

```panel
kind = "table"
track = "java"
title = "WebSocket no Spring vem com STOMP (Simple Text Oriented Messaging Protocol, Protocolo de Mensagens Simples Orientado a Texto)"
caption = "O broker relay é o fan-out pronto: o RabbitMQ entrega a quem está inscrito em qualquer instância."
header = ["Peça", "Faz"]
rows = [
  ["`@EnableWebSocketMessageBroker`", "liga o suporte"],
  ["`@MessageMapping`", "recebe do cliente"],
  ["`SimpMessagingTemplate`", "envia de qualquer lugar"],
  ["`enableSimpleBroker(\"/topic\")`", "broker em memória: só esta instância"],
  ["`enableStompBrokerRelay(\"/topic\")`", "RabbitMQ na porta 61613: todas as instâncias"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Fanout.java

```java
import java.util.*;

public class Fanout {
    // conexões na memória de cada instância
    static Map<String, List<String>> conexoes =
        Map.of("A", List.of("Ana", "Davi"),
               "B", List.of("Bruno", "Eva"),
               "C", List.of("Carla"));
    // instâncias que assinam o canal
    static List<String> canal = List.of("A", "B", "C");

    static List<String> entregarLocal(String inst) {
        return conexoes.get(inst);
    }

    // o registro do Kafka caiu numa instância só
    static void receber(String inst, boolean canalOn) {
        var quem = new ArrayList<String>();
        if (canalOn) // publica; todas entregam
            for (String i : canal)
                quem.addAll(entregarLocal(i));
        else
            quem.addAll(entregarLocal(inst));
        System.out.println((canalOn ? "com" : "sem")
            + " canal: " + quem.size()
            + " de 5 receberam " + quem);
    }

    public static void main(String[] a) {
        receber("A", false);
        receber("A", true);
    }
}
```

```output
sem canal: 2 de 5 receberam [Ana, Davi]
com canal: 5 de 5 receberam [Ana, Davi, Bruno, Eva, Carla]
```

```notes
10 = "Num group id por instância, cada uma lê todos os registros. O custo é cada instância processar 100% do tópico."
```

```kotlin name=fanout.kt
// conexões na memória de cada instância
val CONEXOES = mapOf(
    "A" to listOf("Ana", "Davi"),
    "B" to listOf("Bruno", "Eva"),
    "C" to listOf("Carla"))

// registro caiu numa instância
fun receber(instancia: String, canalLigado: Boolean) {
    // todas ouvem
    val alvos =
        if (canalLigado) CONEXOES.keys
        else setOf(instancia)
    val receberam = alvos.flatMap(CONEXOES::getValue)
    val como = if (canalLigado) "com" else "sem"
    println("$como canal: ${receberam.size} de 5 " +
        "receberam $receberam")
}

fun main() {
    receber("A", canalLigado = false)
    receber("A", canalLigado = true)
}
```

```output
sem canal: 2 de 5 receberam [Ana, Davi]
com canal: 5 de 5 receberam [Ana, Davi, Bruno, Eva, Carla]
```

```notes
9 = "Com o canal, o registro chega a todas as instâncias. Com um group id por instância, cada uma lê todos os registros e processa 100% do tópico."
```

```python name=fanout.py
# conexões na memória de cada instância
CONEXOES = {"A": ["Ana", "Davi"],
            "B": ["Bruno", "Eva"],
            "C": ["Carla"]}
# instâncias inscritas no canal
CANAL = ["A", "B", "C"]


def entregar_local(instancia: str) -> list[str]:
    return CONEXOES[instancia]


# o registro do Kafka caiu numa instância só
def receber(instancia: str, canal_ligado: bool) -> None:
    destinos = CANAL if canal_ligado else [instancia]
    quem = [nome for i in destinos for nome in entregar_local(i)]
    como = "com" if canal_ligado else "sem"
    print(f"{como} canal: {len(quem)} de 5 receberam {quem}")


receber("A", canal_ligado=False)
receber("A", canal_ligado=True)
```

```output
sem canal: 2 de 5 receberam ['Ana', 'Davi']
com canal: 5 de 5 receberam ['Ana', 'Davi', 'Bruno', 'Eva', 'Carla']
```

```notes
15 = "Com um group id por instância, cada uma lê todos os registros. O custo é toda instância processar 100% do tópico."
```

```go name=fanout.go
package main

import "fmt"

var (
	// conexões na memória de cada instância
	conexoes = map[string][]string{
		"A": {"Ana", "Davi"},
		"B": {"Bruno", "Eva"},
		"C": {"Carla"},
	}
	// instâncias inscritas no canal
	canal = []string{"A", "B", "C"}
)

func entregarLocal(inst string) []string {
	return conexoes[inst]
}

// o registro do Kafka caiu numa instância só
func receber(inst string, comCanal bool) {
	var quem []string
	rotulo := "sem"
	if comCanal { // publica; todas entregam
		rotulo = "com"
		for _, i := range canal {
			quem = append(quem, entregarLocal(i)...)
		}
	} else {
		quem = append(quem, entregarLocal(inst)...)
	}
	fmt.Printf("%s canal: %d de 5 receberam %v\n",
		rotulo, len(quem), quem)
}

func main() {
	receber("A", false)
	receber("A", true)
}
```

```output
sem canal: 2 de 5 receberam [Ana Davi]
com canal: 5 de 5 receberam [Ana Davi Bruno Eva Carla]
```

```notes
13 = "Num group id por instância, cada uma lê todos os registros. O custo é cada instância processar 100% do tópico."
```

```typescript name=fanout.ts
// conexões na memória de cada instância
const conexoes = new Map([
  ["A", ["Ana", "Davi"]],
  ["B", ["Bruno", "Eva"]],
  ["C", ["Carla"]],
]);
// instâncias que assinam o canal
const canal = ["A", "B", "C"];

const entregarLocal = (inst: string) =>
  conexoes.get(inst) ?? [];

// o registro do Kafka caiu numa instância só
function receber(inst: string, canalOn: boolean) {
  const quem = canalOn // publica; todas entregam
    ? canal.flatMap(entregarLocal)
    : entregarLocal(inst);
  console.log(`${canalOn ? "com" : "sem"} canal: `
    + `${quem.length} de 5 receberam [${quem.join(", ")}]`);
}

receber("A", false);
receber("A", true);
```

```output
sem canal: 2 de 5 receberam [Ana, Davi]
com canal: 5 de 5 receberam [Ana, Davi, Bruno, Eva, Carla]
```

```notes
8 = "Num group id por instância, cada uma lê todos os registros. O custo é cada instância processar 100% do tópico."
```

# Conexão longa também se opera

- Proxy e balanceador cortam conexão ociosa, em geral aos 60 s: heartbeat abaixo disso.
- Deploy derruba todos juntos: backoff exponencial com jitter, deploy gradual e limite de conexões novas por segundo.
- Dimensiona-se por conexões simultâneas: com SseEmitter o limite é memória, ulimit -n e max-connections, não as threads do Tomcat.
- No HTTP/1.1 o navegador abre só 6 conexões por domínio; o HTTP/2 multiplexa.

## ideia.md

```md
# Cada conexão custa
- Socket, memória e descritor de arquivo: dimensione por **conexões simultâneas**, não por req/s.
- Com SseEmitter o limite não são as 200 threads do Tomcat: é memória, `ulimit -n` e `server.tomcat.max-connections` (8192 no Boot).
- Proxy corta o ocioso: heartbeat abaixo dele. `: ping` no SSE, ping/pong no WebSocket.
- Deploy derruba todos juntos: backoff exponencial com jitter, deploy gradual e limite de conexões novas por segundo.
- HTTP/1.1: no máximo 6 conexões por domínio, e seis abas com SSE travam o site. O HTTP/2 multiplexa.
```

```notes
3 = "Virtual threads barateiam a escrita bloqueante, mas não tiram memória nem descritor."
4 = "Atrás de Nginx: `proxy_buffering off` ou o header `X-Accel-Buffering: no`, senão os eventos ficam presos."
```

```kotlin name=ideia.md
# Cada conexão custa
- Socket, memória e descritor de arquivo: dimensione por **conexões simultâneas**, não por req/s.
- Com handler `suspend`, o limite é memória e `ulimit -n`, não threads.
- Proxy corta o ocioso: heartbeat abaixo dele (`pingPeriod` em `WebSockets`). `: ping` no SSE.
- Deploy derruba todos juntos: backoff exponencial com jitter, deploy gradual e limite de conexões novas por segundo.
- HTTP/1.1: no máximo 6 conexões por domínio, e seis abas com SSE travam o site. O HTTP/2 multiplexa.
```

```notes
3 = "Uma chamada bloqueante segura a thread: leve para `Dispatchers.IO`."
4 = "Atrás de Nginx: `proxy_buffering off` ou o header `X-Accel-Buffering: no`, senão os eventos ficam presos."
```

```python name=ideia.md
# Cada conexão custa
- Socket, memória e descritor de arquivo: dimensione por **conexões simultâneas**, não por req/s.
- Com `async def`, o limite é memória e `ulimit -n`, não threads.
- Proxy corta o ocioso: heartbeat abaixo dele. `: ping` no SSE, ping/pong no WebSocket.
- Deploy derruba todos juntos: backoff exponencial com jitter, deploy gradual e limite de conexões novas por segundo.
- HTTP/1.1: no máximo 6 conexões por domínio, e seis abas com SSE travam o site. O HTTP/2 multiplexa.
```

```notes
3 = "Chamada bloqueante para o event loop: use `asyncio.to_thread`."
4 = "Atrás de Nginx: `proxy_buffering off` ou o header `X-Accel-Buffering: no`, senão os eventos ficam presos."
```

```panel
kind = "bars"
title = "Quem corta a conexão ociosa"
caption = "ALB (Application Load Balancer, Balanceador de Carga de Aplicação), da AWS (Amazon Web Services, Serviços Web da Amazon). Um terço do timeout dá folga."
unit = "s"
items = [
  { label = "ALB", value = 60.0, color = "erro" },
  { label = "Nginx proxy_read_timeout", value = 60.0, color = "erro" },
  { label = "heartbeat", value = 20.0, color = "ok" },
]
```

## incidente-60s.log

{{quiz:c4-incident-1}}

## incidente-manada.log

{{quiz:c4-incident-2}}

# Mais fundo: o que o entrevistador cava

- Redis Pub/Sub não guarda nada: para replay, o fan-out passa por um log (Redis Streams ou Kafka) e o id do SSE vira o id da entrada.
- O navegador não manda Authorization no WebSocket: cookie com Origin conferido, ticket curto na query ou token no CONNECT do STOMP.
- A conexão vive mais que o token: guardo a expiração por sessão e fecho, ou peço token renovado.
- Cliente lento enche o buffer do servidor: limites de tempo e de buffer fecham a sessão.
- Deploy com 100 mil conexões: drenar, não cortar. Readiness falha, fecho aos poucos e troco poucos pods por vez.

## incidente-pubsub.log

{{quiz:c5-incident-1}}

## seguranca.md

```md
# Autenticar e vigiar a conexão
- O WebSocket do navegador não deixa mandar `Authorization` no handshake.
- Caminhos: cookie de sessão, ticket curto de uso único na query, ou token no quadro CONNECT do STOMP, validado num `ChannelInterceptor`.
- Com cookie, confira `Origin`: WebSocket não segue CORS (Cross-Origin Resource Sharing, Compartilhamento de Recursos entre Origens). O ataque é o cross-site WebSocket hijacking.
- Token longo na query string acaba no log de acesso.
- A conexão vive mais que o token: guarde a expiração por sessão e feche, ou peça token renovado. O mesmo registro fecha tudo no logout.
```

```notes
3 = "O ticket vem de uma chamada autenticada e vale poucos segundos."
4 = "O Spring aceita só a mesma origem por padrão; `setAllowedOriginPatterns` amplia."
```

```kotlin name=seguranca.md
# Autenticar e vigiar a conexão
- O WebSocket do navegador não deixa mandar `Authorization` no handshake.
- Caminhos: cookie de sessão, ticket curto de uso único na query, ou um token na primeira mensagem (no STOMP, o frame CONNECT), validado antes de qualquer outra coisa.
- Com cookie, confira `Origin`: WebSocket não segue CORS (Cross-Origin Resource Sharing, Compartilhamento de Recursos entre Origens). O ataque é o cross-site WebSocket hijacking.
- Token longo na query string acaba no log de acesso.
- A conexão vive mais que o token: guarde a expiração por sessão e feche, ou peça token renovado. O mesmo registro fecha tudo no logout.
```

```notes
3 = "O ticket vem de uma chamada autenticada e vale poucos segundos."
4 = "A rota `webSocket` não confere o `Origin`: compare `call.request.headers[\"Origin\"]` e feche antes de ler qualquer coisa."
```

```python name=seguranca.md
# Autenticar e vigiar a conexão
- O WebSocket do navegador não deixa mandar `Authorization` no handshake.
- Caminhos: cookie de sessão, ticket curto de uso único na query, ou token na primeira mensagem (com STOMP, o quadro CONNECT), validado antes de qualquer outra coisa.
- Com cookie, confira `Origin`: WebSocket não segue CORS (Cross-Origin Resource Sharing, Compartilhamento de Recursos entre Origens). O ataque é o cross-site WebSocket hijacking.
- Token longo na query string acaba no log de acesso.
- A conexão vive mais que o token: guarde a expiração por sessão e feche, ou peça token renovado. O mesmo registro fecha tudo no logout.
```

```notes
3 = "O ticket vem de uma chamada autenticada e vale poucos segundos."
4 = "O FastAPI não confere `Origin` no WebSocket, e o `CORSMiddleware` só cobre HTTP: compare `websocket.headers[\"origin\"]` antes do `accept()`."
```

```panel
kind = "list"
track = "java"
title = "Cliente lento"
items = [
  "O buffer que cresce é o do servidor, não o do cliente.",
  "`WebSocketSession` crua não aceita envio concorrente.",
  "`ConcurrentWebSocketSessionDecorator` enfileira e, ao estourar tempo ou buffer, fecha a sessão ou descarta.",
  "Com STOMP: `setSendTimeLimit` e `setSendBufferSizeLimit`, padrão 10 s e 512 KB.",
]
```
