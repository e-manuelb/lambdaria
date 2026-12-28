+++
title = "Logs, métricas e traces"
npc = "Seu Ezequiel Fiação"
hello = [
  "Tá vendo esse cabo? Eu sei de onde ele vem e para onde vai.",
  "Etiqueta em cada ponta. Sem etiqueta, é só fio no escuro.",
]
after = "Mesmo número do começo ao fim. Aí todo defeito tem endereço."

[techniques.percentile-not-average]
name = "Percentil, não média"
desc = "Latência se lê no p99 de um histograma somado entre instâncias; a média esconde as chamadas lentas."

[techniques.propagate-traceparent]
name = "Propagar o traceparent"
desc = "Cliente HTTP criado pelo builder injeta o traceparent, e o serviço seguinte continua o mesmo trace."

[techniques.low-cardinality-tags]
name = "Tag de poucos valores"
desc = "Tag de métrica só com poucos valores (método, status, rota); id de pedido vai no span ou no log."
+++

# Três sinais, um id

- Métrica avisa, trace mostra onde, log explica por quê, e o trace id liga os três.
- Numa cadeia síncrona quem chama herda a lentidão: procuro o span que gasta o tempo sozinho.
- Tempo dentro do serviço, sem chamada externa: abro o profiler.

## ideia.md

```md
# Métrica avisa, trace mostra, log explica
- **Métrica**: piorou? Quanto? Barata e agregada, boa para alertar.
- **Trace**: onde, entre os serviços, foi o tempo.
- **Log**: por quê. Detalhe caro, que cresce com o tráfego.
- O que liga os três é o mesmo **trace id** em cada span e em cada linha de log.
- **Instrumentação** automática: o Spring mede HTTP e JDBC (Java Database Connectivity, Conectividade Java com Bancos de Dados). Manual: a operação de negócio.
```

```notes
3 = "Os spans formam uma árvore: o tempo de quem chama inclui o dos filhos. A causa é o span que gasta o tempo sozinho."
5 = "Monitoramento responde o que você previu (\"a CPU passou de 80%?\"). Observabilidade responde o que não previu, cruzando os sinais."
```

```typescript name=ideia.md
# Métrica avisa, trace mostra, log explica
- **Métrica**: piorou? Quanto? Barata e agregada, boa para alertar.
- **Trace**: onde, entre os serviços, foi o tempo.
- **Log**: por quê. Detalhe caro, que cresce com o tráfego.
- O que liga os três é o mesmo **trace id** em cada span e em cada linha de log.
- **Instrumentação**: o OpenTelemetry tem pacotes que medem sozinhos chamadas HTTP e ao banco. Manual: a operação de negócio.
```

```notes
3 = "Os spans formam uma árvore: o tempo de quem chama inclui o dos filhos. A causa é o span que gasta o tempo sozinho."
5 = "Monitoramento responde o que você previu (\"a CPU passou de 80%?\"). Observabilidade responde o que não previu, cruzando os sinais."
```

```php name=ideia.md
# Métrica avisa, trace mostra, log explica
- **Métrica**: piorou? Quanto? Barata e agregada, boa para alertar.
- **Trace**: onde, entre os serviços, foi o tempo.
- **Log**: por quê. Detalhe caro, que cresce com o tráfego.
- O que liga os três é o mesmo **trace id** em cada span e em cada linha de log.
- **Instrumentação** automática no PHP: a extensão `opentelemetry` e pacotes que medem HTTP e banco. Manual: a operação de negócio.
```

```notes
3 = "Os spans formam uma árvore: o tempo de quem chama inclui o dos filhos. A causa é o span que gasta o tempo sozinho."
5 = "Monitoramento responde o que você previu (\"a CPU passou de 80%?\"). Observabilidade responde o que não previu, cruzando os sinais."
```

```panel
kind = "table"
track = "java"
title = "Os sinais no Spring Boot 3"
header = ["Sinal", "Responde", "Custo", "Ferramenta"]
rows = [
  ["Métrica", "piorou? quanto?", "baixo e fixo", "Micrometer + Actuator"],
  ["Trace", "onde foi o tempo?", "médio, com amostragem", "Micrometer Tracing + OpenTelemetry"],
  ["Log", "o que aconteceu?", "alto, cresce com o tráfego", "SLF4J + Logback, traceId no MDC (Mapped Diagnostic Context, Contexto de Diagnóstico Mapeado)"],
  ["Perfil", "em que linha foi a CPU?", "baixo, com amostragem", "JFR (Java Flight Recorder, Gravador de Voo do Java)"],
]
```

## incidente-checkout.log

{{quiz:c1-incident-1}}

# O trace id viaja no cabeçalho

- O trace id é o mesmo em todos os saltos; só o span pai muda.
- Ele viaja no traceparent. Em Java, mora num ThreadLocal: troca de thread ou cliente criado com new partem o trace.
- No Spring, cliente HTTP sempre pelo builder injetado. No Kafka, ligo observation-enabled no template e no listener.

## ideia.md

```md
# O trace id viaja no cabeçalho
- O 1º serviço cria o **trace id**. Cada operação vira um **span**, com o id do span pai.
- Ao chamar o próximo, a instrumentação injeta o cabeçalho `traceparent`: `00-<trace id>-<span pai>-<flags>`. É o padrão W3C (World Wide Web Consortium, Consórcio da Web Mundial).
- Como o rastreio da encomenda: se um centro troca a etiqueta, o rastreio para ali.
- Dentro de um serviço Java o contexto mora num **ThreadLocal**: uma thread nova nasce sem ele.
- No **Kafka** o traceparent vai nos headers da mensagem. No Spring Kafka, a observação que grava e lê esses headers vem desligada no template e no listener.
```

```typescript name=ideia.md
# O trace id viaja no cabeçalho
- O 1º serviço cria o **trace id**. Cada operação vira um **span**, com o id do span pai.
- Ao chamar o próximo, a instrumentação injeta o cabeçalho `traceparent`: `00-<trace id>-<span pai>-<flags>`. É o padrão W3C (World Wide Web Consortium, Consórcio da Web Mundial).
- Como o rastreio da encomenda: se um centro troca a etiqueta, o rastreio para ali.
- Dentro de um serviço Node o contexto mora no **AsyncLocalStorage** (`node:async_hooks`): ele acompanha `await`, timers e callbacks da mesma cadeia.
- Numa **fila de mensagens** o traceparent vai nos headers da mensagem, que a instrumentação de HTTP não toca.
```

```php name=ideia.md
# O trace id viaja no cabeçalho
- O 1º serviço cria o **trace id**. Cada operação vira um **span**, com o id do span pai.
- Ao chamar o próximo, o serviço manda o cabeçalho `traceparent`: `00-<trace id>-<span pai>-<flags>`. É o padrão W3C (World Wide Web Consortium, Consórcio da Web Mundial).
- Como o rastreio da encomenda: se um centro troca a etiqueta, o rastreio para ali.
- Uma variável do PHP não atravessa a rede: o contexto só chega ao outro serviço se for enviado.
- Numa **fila de mensagens** o traceparent vai junto da mensagem, que a instrumentação de HTTP não toca.
```

```panel
kind = "flow"
title = "O mesmo trace, três saltos"
steps = [
  "gateway cria o trace",
  "pedidos",
  "pagamentos",
]
```

## Traceparent.java

```java
import java.util.*;

public class Traceparent {
    record Ctx(String trace, String span) {
        String header() {
            return "00-" + trace + "-" + span + "-01";
        }
        static Ctx ler(Map<String, String> h) {
            var tp = h.get("traceparent");
            if (tp == null) return null;
            var p = tp.split("-");
            return new Ctx(p[1], p[2]);
        }
    }

    static final String[] CADEIA =
        {"gateway", "pedidos", "pagamentos"};
    static final Random rnd = new Random(7);
    static final ThreadLocal<Ctx> mdc =
        new ThreadLocal<>();

    static String hex(int n) {
        var sb = new StringBuilder();
        for (int i = 0; i < n; i++)
            sb.append("%02x".formatted(rnd.nextInt(256)));
        return sb.toString();
    }

    static void salto(int i, Map<String, String> h,
                      boolean propaga) {
        var pai = Ctx.ler(h);
        var trace = pai != null ? pai.trace() : hex(16);
        mdc.set(new Ctx(trace, hex(8)));
        System.out.println("[" + CADEIA[i] + "] trace="
            + trace.substring(0, 8) + " recebido");
        if (i == CADEIA.length - 1) return;
        var saida = new HashMap<String, String>();
        if (propaga || i != 1)
            saida.put("traceparent", mdc.get().header());
        salto(i + 1, saida, propaga);
    }

    public static void main(String[] args) {
        System.out.println("com cabeçalho:");
        salto(0, Map.of(), true);
        System.out.println("pedidos sem cabeçalho:");
        salto(0, Map.of(), false);
    }
}
```

```output
com cabeçalho:
[gateway] trace=bba3bf02 recebido
[pedidos] trace=bba3bf02 recebido
[pagamentos] trace=bba3bf02 recebido
pedidos sem cabeçalho:
[gateway] trace=1af97047 recebido
[pedidos] trace=1af97047 recebido
[pagamentos] trace=c7020afc recebido
```

```notes
6 = "Versão 00, trace id de 32 hex, span pai de 16 hex, 01 = amostrado."
19 = "O papel do MDC (Mapped Diagnostic Context). Uma thread de executor nasce sem ele: veja o mestre de logs da JVM."
38 = "O bug clássico: pedidos chama sem o cabeçalho, por ex. com um cliente criado com new."
```

```kotlin name=traceparent.kt
import kotlin.random.Random

data class Contexto(val trace: String, val span: String) {
    fun cabecalho() = "00-$trace-$span-01"

    companion object {
        fun ler(headers: Map<String, String>): Contexto? =
            headers["traceparent"]?.split("-")?.let { (_, t, s) ->
                Contexto(t, s)
            }
    }
}

val cadeia = listOf("gateway", "pedidos", "pagamentos")
val sorteio = Random(7)
val atual = ThreadLocal<Contexto>()

fun hex(bytes: Int) =
    sorteio.nextBytes(bytes).joinToString("") { "%02x".format(it) }

fun salto(i: Int, headers: Map<String, String>, propaga: Boolean) {
    val pai = Contexto.ler(headers)
    val trace = pai?.trace ?: hex(16)
    atual.set(Contexto(trace, hex(8)))
    println("[${cadeia[i]}] trace=${trace.take(8)} recebido")
    if (i == cadeia.lastIndex) return
    val saida = buildMap {
        if (propaga || i != 1) {
            put("traceparent", atual.get().cabecalho())
        }
    }
    salto(i + 1, saida, propaga)
}

fun main() {
    println("com cabeçalho:")
    salto(0, emptyMap(), propaga = true)
    println("pedidos sem cabeçalho:")
    salto(0, emptyMap(), propaga = false)
}
```

```output
com cabeçalho:
[gateway] trace=442322f5 recebido
[pedidos] trace=442322f5 recebido
[pagamentos] trace=442322f5 recebido
pedidos sem cabeçalho:
[gateway] trace=ca41ff33 recebido
[pedidos] trace=ca41ff33 recebido
[pagamentos] trace=cb382437 recebido
```

```notes
4 = "Versão 00, trace id de 32 hex, span pai de 16 hex, 01 = amostrado."
16 = "O papel do MDC (Mapped Diagnostic Context). Uma thread de executor nasce sem ele: veja o mestre de logs da JVM."
28 = "O bug clássico: pedidos chama sem o cabeçalho, por ex. com um cliente criado na mão."
```

```python name=traceparent.py
import random
from contextvars import ContextVar
from dataclasses import dataclass


@dataclass(frozen=True)
class Ctx:
    trace_id: str
    span_id: str

    def cabecalho(self) -> str:
        return f"00-{self.trace_id}-{self.span_id}-01"

    @classmethod
    def ler(cls, cabecalhos: dict[str, str]) -> "Ctx | None":
        if valor := cabecalhos.get("traceparent"):
            _, trace_id, span_id, _ = valor.split("-")
            return cls(trace_id, span_id)
        return None


CADEIA = ["gateway", "pedidos", "pagamentos"]
sorteio = random.Random(7)
atual: ContextVar[Ctx] = ContextVar("atual")


def salto(i: int, cabecalhos: dict[str, str], propaga: bool) -> None:
    pai = Ctx.ler(cabecalhos)
    trace_id = pai.trace_id if pai else sorteio.randbytes(16).hex()
    atual.set(Ctx(trace_id, sorteio.randbytes(8).hex()))
    print(f"[{CADEIA[i]}] trace={trace_id[:8]} recebido")
    if i == len(CADEIA) - 1:
        return
    saida = {}
    if propaga or CADEIA[i] != "pedidos":
        saida["traceparent"] = atual.get().cabecalho()
    salto(i + 1, saida, propaga)


print("com cabeçalho:")
salto(0, {}, propaga=True)
print("pedidos sem cabeçalho:")
salto(0, {}, propaga=False)
```

```output
com cabeçalho:
[gateway] trace=38b4e652 recebido
[pedidos] trace=38b4e652 recebido
[pagamentos] trace=38b4e652 recebido
pedidos sem cabeçalho:
[gateway] trace=f8c99d5d recebido
[pedidos] trace=f8c99d5d recebido
[pagamentos] trace=5a67036f recebido
```

```notes
12 = "Versão 00, trace id de 32 hex, span pai de 16 hex, 01 = amostrado."
24 = "O papel do ThreadLocal, em Python: um valor por thread e por task do asyncio."
35 = "O bug clássico: pedidos chama sem o cabeçalho."
```

```go name=traceparent.go
package main

import (
	"context"
	"fmt"
	"math/rand/v2"
	"net/http"
	"strings"
)

type Span struct{ TraceID, SpanID string }

func (s Span) Cabecalho() string {
	return "00-" + s.TraceID + "-" + s.SpanID + "-01"
}

func ler(h http.Header) (Span, bool) {
	p := strings.Split(h.Get("traceparent"), "-")
	if len(p) != 4 {
		return Span{}, false
	}
	return Span{p[1], p[2]}, true
}

type chaveSpan struct{}

var (
	cadeia  = []string{"gateway", "pedidos", "pagamentos"}
	sorteio = rand.New(rand.NewPCG(7, 7))
)

func salto(i int, h http.Header, propaga bool) {
	pai, ok := ler(h)
	id := pai.TraceID
	if !ok {
		id = fmt.Sprintf("%016x%016x", sorteio.Uint64(), sorteio.Uint64())
	}
	span := Span{id, fmt.Sprintf("%016x", sorteio.Uint64())}
	ctx := context.WithValue(context.Background(), chaveSpan{}, span)
	fmt.Printf("[%s] trace=%s recebido\n", cadeia[i], id[:8])
	if i == len(cadeia)-1 {
		return
	}
	saida := http.Header{}
	if propaga || cadeia[i] != "pedidos" {
		injetar(ctx, saida)
	}
	salto(i+1, saida, propaga)
}

func injetar(ctx context.Context, h http.Header) {
	span := ctx.Value(chaveSpan{}).(Span)
	h.Set("traceparent", span.Cabecalho())
}

func main() {
	fmt.Println("com cabeçalho:")
	salto(0, http.Header{}, true)
	fmt.Println("pedidos sem cabeçalho:")
	salto(0, http.Header{}, false)
}
```

```output
com cabeçalho:
[gateway] trace=f5c5ce19 recebido
[pedidos] trace=f5c5ce19 recebido
[pagamentos] trace=f5c5ce19 recebido
pedidos sem cabeçalho:
[gateway] trace=4d444a0d recebido
[pedidos] trace=4d444a0d recebido
[pagamentos] trace=90460516 recebido
```

```notes
14 = "Versão 00, trace id de 32 hex, span pai de 16 hex, 01 = amostrado."
39 = "Go não tem armazenamento por goroutine: o que é da requisição viaja num `context.Context`, passado como parâmetro; um `*http.Request` leva um (`Context`, `WithContext`)."
45 = "O bug clássico: pedidos chama sem o cabeçalho."
```

```typescript name=traceparent.ts
import { AsyncLocalStorage } from "node:async_hooks";
import { createHash } from "node:crypto";

type Ctx = { traceId: string; spanId: string };

const CADEIA = ["gateway", "pedidos", "pagamentos"];
const atual = new AsyncLocalStorage<Ctx>();
let sorteios = 0;

// ids de um contador: toda execução imprime igual
function novoId(bytes: number): string {
  const hash = createHash("sha256").update(`id ${sorteios++}`);
  return hash.digest("hex").slice(0, bytes * 2);
}

function cabecalho({ traceId, spanId }: Ctx): string {
  return `00-${traceId}-${spanId}-01`;
}

function ler(cabecalhos: Headers): Ctx | undefined {
  const valor = cabecalhos.get("traceparent");
  if (!valor) return undefined;
  const [, traceId, spanId] = valor.split("-");
  return { traceId, spanId };
}

function salto(i: number, entrada: Headers, propaga: boolean): void {
  const traceId = ler(entrada)?.traceId ?? novoId(16);
  atual.run({ traceId, spanId: novoId(8) }, () => {
    console.log(`[${CADEIA[i]}] trace=${traceId.slice(0, 8)} recebido`);
    if (i === CADEIA.length - 1) return;
    const saida = new Headers();
    if (propaga || CADEIA[i] !== "pedidos") {
      saida.set("traceparent", cabecalho(atual.getStore()!));
    }
    salto(i + 1, saida, propaga);
  });
}

console.log("com cabeçalho:");
salto(0, new Headers(), true);
console.log("pedidos sem cabeçalho:");
salto(0, new Headers(), false);
```

```output
com cabeçalho:
[gateway] trace=327fbcaf recebido
[pedidos] trace=327fbcaf recebido
[pagamentos] trace=327fbcaf recebido
pedidos sem cabeçalho:
[gateway] trace=b09b50f3 recebido
[pedidos] trace=b09b50f3 recebido
[pagamentos] trace=444ea325 recebido
```

```notes
17 = "Versão 00, trace id de 32 hex, span pai de 16 hex, 01 = amostrado."
7 = "O papel do ThreadLocal do Java, em Node: um valor por cadeia de chamadas assíncronas, mantido depois do `await`."
33 = "O bug clássico: pedidos chama sem o cabeçalho."
```

```php name=traceparent.php
<?php

declare(strict_types=1);

use Random\Engine\Mt19937;
use Random\Randomizer;

final readonly class Ctx
{
    public function __construct(
        public string $trace,
        public string $span,
    ) {}

    public function header(): string
    {
        return "00-{$this->trace}-{$this->span}-01";
    }

    /** @param array<string, string> $headers */
    public static function ler(array $headers): ?self
    {
        $tp = $headers['traceparent'] ?? null;
        if ($tp === null) {
            return null;
        }
        [, $trace, $span] = explode('-', $tp);
        return new self($trace, $span);
    }
}

const CADEIA = ['gateway', 'pedidos', 'pagamentos'];

/** @param array<string, string> $headers */
function salto(
    int $i,
    array $headers,
    bool $propaga,
    Randomizer $rnd,
): void {
    $pai = Ctx::ler($headers);
    $trace = $pai === null
        ? bin2hex($rnd->getBytes(16))
        : $pai->trace;
    $meu = new Ctx($trace, bin2hex($rnd->getBytes(8)));
    echo '[', CADEIA[$i], '] trace=',
        substr($trace, 0, 8), " recebido\n";
    if ($i === count(CADEIA) - 1) {
        return;
    }
    $saida = $propaga || $i !== 1
        ? ['traceparent' => $meu->header()]
        : [];
    salto($i + 1, $saida, $propaga, $rnd);
}

$rnd = new Randomizer(new Mt19937(7));
echo "com cabeçalho:\n";
salto(0, [], true, $rnd);
echo "pedidos sem cabeçalho:\n";
salto(0, [], false, $rnd);
```

```output
com cabeçalho:
[gateway] trace=aff08813 recebido
[pedidos] trace=aff08813 recebido
[pagamentos] trace=aff08813 recebido
pedidos sem cabeçalho:
[gateway] trace=8eddda89 recebido
[pedidos] trace=8eddda89 recebido
[pagamentos] trace=a74cf87f recebido
```

```notes
15 = "Versão 00, trace id de 32 hex, span pai de 16 hex, 01 = amostrado."
45 = "O contexto é um objeto desta operação. Quem vem depois só o conhece pelo cabeçalho."
51 = "O bug clássico: pedidos chama sem o cabeçalho, por ex. com um `curl_init()` sem ele."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Métrica: percentil e cardinalidade

- Latência eu leio no p99: a média esconde a cauda.
- Para somar instâncias, publico o histograma e calculo o percentil no servidor.
- Tag de métrica só com poucos valores; id vai no span ou no log.

## ideia.md

```md
# Média mente, tag demais derruba
- **Micrometer** é a fachada de métricas do Spring, como o SLF4J é dos logs. Tem **counter** (só sobe), **gauge** (sobe e desce) e **timer**.
- O timer publica só contagem, soma e máximo. Os buckets só vêm com `percentiles-histogram`. O registry exporta para Prometheus, Datadog ou OTLP (OpenTelemetry Protocol, Protocolo do OpenTelemetry).
- **Percentil não se soma**: a média dos p99 não é o p99. Publique os buckets e o servidor calcula.
- Cada combinação de **tags** é uma série. Tag boa tem poucos valores. Id vai no span ou no log.
```

```notes
5 = "Painel padrão por serviço: RED, ou seja, taxa, erros e duração de http.server.requests."
```

```typescript name=ideia.md
# Média mente, tag demais derruba
- **prom-client** é uma biblioteca comum de métricas no Node (o npm a marca como substituída por `@prometheus-io/client`): **Counter** (só sobe), **Gauge** (sobe e desce), **Histogram** e **Summary**.
- O Histogram publica uma contagem por bucket, mais a soma e o total. O Summary calcula percentis dentro do processo.
- **Percentil não se soma**: a média dos p99 não é o p99. Publique os buckets e o servidor calcula.
- Cada combinação de **tags** (labels, no Prometheus) é uma série. Tag boa tem poucos valores. Id vai no span ou no log.
```

```notes
5 = "Painel padrão por serviço: RED, ou seja, taxa, erros e duração das requisições."
```

```php name=ideia.md
# Média mente, tag demais derruba
- **promphp/prometheus_client_php** é uma biblioteca comum de métricas: **Counter** (só sobe), **Gauge** (sobe e desce), **Histogram** e **Summary**.
- O Histogram publica uma contagem por bucket, mais a soma e o total.
- **Percentil não se soma**: a média dos p99 não é o p99. Publique os buckets e o servidor calcula.
- Cada combinação de **tags** (labels, no Prometheus) é uma série. Tag boa tem poucos valores. Id vai no span ou no log.
```

```notes
5 = "Painel padrão por serviço: RED, ou seja, taxa, erros e duração das requisições."
```

```panel
kind = "table"
title = "Séries de http.server.requests"
caption = "Cada série com seus buckets de histograma."
header = ["Tag", "Séries"]
rows = [
  ["`uri=/pedidos/{id}/pagar`", "3"],
  ["`uri=/pedidos/88123/pagar`", "7.323"],
]
```

## Medidor.java

```java
import java.util.Arrays;

public class Medidor {
    static long pct(long[] ord, double p) {
        int i = (int) Math.ceil(p * ord.length) - 1;
        return ord[i];
    }

    public static void main(String[] args) {
        // 100 leituras: 97 rápidas, 3 lentas
        long[] ms = new long[100];
        for (int i = 0; i < 100; i++)
            ms[i] = i < 97 ? 180 + i % 10 : 1500;

        long[] ord = ms.clone();
        Arrays.sort(ord);
        double media = Arrays.stream(ms)
            .average().orElse(0);

        System.out.printf("média %.0f ms%n", media);
        for (int p : new int[] {50, 95, 99})
            System.out.println("p" + p + "   "
                + pct(ord, p / 100.0) + " ms");
    }
}
```

```output
média 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
6 = "É o percentil exato porque temos todas as leituras. O Prometheus só tem buckets e estima."
20 = "3 lentas em 100 sobem a média só 40 ms. O p99 mostra 1,5 s."
```

```kotlin name=medidor.kt
import kotlin.math.ceil

fun List<Long>.percentil(p: Int): Long =
    this[ceil(p / 100.0 * size).toInt() - 1]

fun main() {
    // 100 leituras: 97 rápidas, 3 lentas
    val ms = List(100) { if (it < 97) 180L + it % 10 else 1500L }
    val ordenadas = ms.sorted()

    println("média %.0f ms".format(ms.average()))
    for (p in listOf(50, 95, 99)) {
        println("p$p   ${ordenadas.percentil(p)} ms")
    }
}
```

```output
média 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
4 = "É o percentil exato porque temos todas as leituras. O Prometheus só tem buckets e estima."
11 = "3 lentas em 100 sobem a média só 40 ms. O p99 mostra 1,5 s."
```

```python name=medidor.py
from math import ceil
from statistics import fmean


def percentil(ordenado: list[int], p: int) -> int:
    return ordenado[ceil(p * len(ordenado) / 100) - 1]


# 100 leituras: 97 rápidas, 3 lentas
ms = [180 + i % 10 for i in range(97)] + [1500] * 3
ordenado = sorted(ms)

print(f"média {fmean(ms):.0f} ms")
for p in (50, 95, 99):
    print(f"p{p}   {percentil(ordenado, p)} ms")
```

```output
média 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
6 = "É o percentil exato porque temos todas as leituras. De um histograma do Prometheus, só sai uma estimativa."
13 = "3 lentas em 100 sobem a média só 40 ms. O p99 mostra 1,5 s."
```

```go name=medidor.go
package main

import (
	"fmt"
	"slices"
)

func percentil(ordenado []int, p int) int {
	posicao := (p*len(ordenado) + 99) / 100 // arredonda para cima
	return ordenado[posicao-1]
}

func main() {
	// 100 leituras: 97 rápidas, 3 lentas
	ms := make([]int, 100)
	total := 0
	for i := range ms {
		ms[i] = 1500
		if i < 97 {
			ms[i] = 180 + i%10
		}
		total += ms[i]
	}
	ordenado := slices.Clone(ms)
	slices.Sort(ordenado)

	media := float64(total) / float64(len(ms))
	fmt.Printf("média %.0f ms\n", media)
	for _, p := range []int{50, 95, 99} {
		fmt.Printf("p%d   %d ms\n", p, percentil(ordenado, p))
	}
}
```

```output
média 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
9 = "É o percentil exato porque temos todas as leituras. A partir de um histograma do Prometheus, é só uma estimativa."
27 = "3 lentas em 100 sobem a média em só 40 ms. O p99 mostra 1,5 s."
```

```typescript name=medidor.ts
function percentil(ordenado: number[], p: number): number {
  return ordenado[Math.ceil((p * ordenado.length) / 100) - 1];
}

// 100 leituras: 97 rápidas, 3 lentas
const ms = Array.from({ length: 100 }, (_, i) =>
  i < 97 ? 180 + (i % 10) : 1500,
);
const ordenado = ms.toSorted((a, b) => a - b);
const media = ms.reduce((soma, n) => soma + n, 0) / ms.length;

console.log(`média ${media.toFixed(0)} ms`);
for (const p of [50, 95, 99]) {
  console.log(`p${p}   ${percentil(ordenado, p)} ms`);
}
```

```output
média 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
2 = "É o percentil exato porque temos todas as leituras. De um histograma do Prometheus, só sai uma estimativa."
9 = "Sem o `(a, b) => a - b`, os números são ordenados como texto: 1500 viria antes de 180."
10 = "3 lentas em 100 sobem a média só 40 ms. O p99 mostra 1,5 s."
```

```php name=medidor.php
<?php

declare(strict_types=1);

/** @param list<int> $ordenado */
function percentil(array $ordenado, int $p): int
{
    $posicao = intdiv($p * count($ordenado) + 99, 100); // arredonda para cima
    return $ordenado[$posicao - 1];
}

// 100 leituras: 97 rápidas, 3 lentas
$ms = [];
for ($i = 0; $i < 100; $i++) {
    $ms[] = $i < 97 ? 180 + $i % 10 : 1500;
}
$ordenado = $ms;
sort($ordenado);

printf("média %.0f ms\n", array_sum($ms) / count($ms));
foreach ([50, 95, 99] as $p) {
    printf("p%d   %d ms\n", $p, percentil($ordenado, $p));
}
```

```output
média 224 ms
p50   184 ms
p95   189 ms
p99   1500 ms
```

```notes
8 = "É o percentil exato porque temos todas as leituras. De um histograma do Prometheus, só sai uma estimativa."
20 = "3 lentas em 100 sobem a média só 40 ms. O p99 mostra 1,5 s."
```

## incidente-prometheus.log

{{quiz:c3-incident-1}}

# Ligar no Spring Boot sem perder o trace

- Uma Observation me dá timer e span de uma vez; o que tem muitos valores vai como highCardinality, só no span.
- O padrão do Boot guarda 10% dos traces, decidido na cabeça: erro pode ficar de fora.
- Para guardar todo erro, envio 100% ao Collector e faço amostragem na cauda.

## ideia.md

```md
# Observation: timer e span de uma vez
- No Spring Boot 3, uma **Observation** vira um timer e um span. `lowCardinality` vira tag da métrica e do span. `highCardinality` vai só para o span.
- O Micrometer Tracing faz a ponte para o **OpenTelemetry**, que exporta por OTLP para um **Collector**. Trocar Jaeger, Tempo ou Datadog não mexe no código.
- traceId e spanId entram no MDC (Mapped Diagnostic Context) sozinhos. Com `logging.structured.format.console=ecs` (Boot 3.4+), o log sai em JSON (JavaScript Object Notation, Notação de Objetos JavaScript) no formato ECS (Elastic Common Schema), e o trace id vira campo.
- O Boot guarda **10%** dos traces, decidido no início, sem saber se vai dar erro.
```

```notes
3 = "Dependências: micrometer-tracing-bridge-otel e opentelemetry-exporter-otlp."
5 = "A alternativa é a amostragem na cauda: o serviço manda tudo e o Collector decide depois de ver o trace inteiro."
```

```panel
kind = "table"
title = "Propriedades que importam"
header = ["Propriedade", "Para quê"]
rows = [
  ["`management.endpoints.web.exposure.include`", "expõe `/actuator/prometheus`"],
  ["`management.tracing.sampling.probability`", "fração guardada (padrão 0.1)"],
  ["`management.otlp.tracing.endpoint`", "para onde vai o OTLP (o Collector)"],
  ["`logging.structured.format.console`", "log em JSON (Boot 3.4+)"],
]
```

## incidente-sem-trace.log

{{quiz:c4-incident-1}}

## armadilha.java

{{quiz:c4-trap-1}}

# Instrumentando um serviço Python sem perder o trace {track=python}

- O que tem poucos valores vai na métrica e no span; o que tem muitos, só no span.
- O OpenTelemetry é configurado uma vez, na subida: provider, processador em lote e exporter OTLP.
- Para guardar todo erro, envio 100% ao Collector e faço tail sampling.

## ideia.md

```md
# Uma configuração, métricas e traces
- **OpenTelemetry** é a camada comum: o serviço registra, o **Collector** recebe por OTLP (OpenTelemetry Protocol) e repassa. Trocar por Jaeger, Tempo ou Datadog não mexe no código.
- Na subida: um TracerProvider com BatchSpanProcessor e exporter OTLP; para métricas, um MeterProvider.
- `span.set_attribute` serve para um valor que muda a cada chamada, como o id do pedido. Atributo de métrica deve ter poucos valores.
- O `logging` comum não mostra o trace id: um filtro de log o acrescenta.
- Uma métrica fica na memória do processo que a registra.
- **Head sampling** decide antes de saber o resultado. O **tail sampling** no Collector decide depois de ver o trace inteiro.
```

```notes
3 = "Pacotes: opentelemetry-sdk e opentelemetry-exporter-otlp."
```

```panel
kind = "table"
title = "Variáveis de ambiente do SDK"
header = ["Variável", "Para quê"]
rows = [
  ["`OTEL_SERVICE_NAME`", "nome do serviço nos sinais"],
  ["`OTEL_EXPORTER_OTLP_ENDPOINT`", "para onde vai o OTLP (o Collector)"],
  ["`OTEL_TRACES_SAMPLER`", "qual sampler decide na entrada"],
  ["`OTEL_TRACES_SAMPLER_ARG`", "o parâmetro dele, ex. a fração"],
]
```

## observacao.py

```python
import logging
import sys
from collections import Counter
from contextlib import contextmanager
from contextvars import ContextVar

trace_id = ContextVar("trace_id", default="-")
series: Counter[tuple[str, ...]] = Counter()
spans: list[dict[str, str]] = []


def por_trace_id(registro: logging.LogRecord) -> bool:
    registro.trace_id = trace_id.get()
    return True


saida = logging.StreamHandler(sys.stdout)
saida.addFilter(por_trace_id)
saida.setFormatter(logging.Formatter("%(trace_id)s %(message)s"))
log = logging.getLogger("pagamentos")
log.addHandler(saida)
log.setLevel(logging.INFO)


@contextmanager
def medir(nome: str, poucos: dict, muitos: dict):
    try:
        yield
    finally:
        series[(nome, *poucos.values())] += 1
        spans.append(poucos | muitos)


for n, metodo in enumerate(["pix", "card", "pix", "pix"], 1):
    trace_id.set(f"trace-{n}")
    pedido = {"order.id": f"A{n}"}
    with medir("pagamento.cobrar", {"method": metodo}, pedido):
        log.info("cobrando o pedido A%d", n)

print(f"séries de métrica: {len(series)}")
print(f"spans: {len(spans)}, último: {spans[-1]}")
```

```output
trace-1 cobrando o pedido A1
trace-2 cobrando o pedido A2
trace-3 cobrando o pedido A3
trace-4 cobrando o pedido A4
séries de métrica: 2
spans: 4, último: {'method': 'pix', 'order.id': 'A4'}
```

```notes
13 = "O filtro carimba o trace id atual em todo registro: ninguém precisa passá-lo à mão."
30 = "Só os rótulos de poucos valores formam as séries da métrica."
31 = "O span leva tudo, inclusive o id do pedido."
```

## armadilha.py

{{quiz:c4-trap-2}}

## incidente-sem-span.log

{{quiz:c4-incident-2}}

# Instrumentando um serviço Go sem perder o trace {track=go}

- O que tem poucos valores vai na métrica e no span; o que tem muitos, só no span.
- Em Go, o trace viaja no `context.Context`: quem não o repassa começa outro trace.
- Para guardar todo erro, envio 100% ao Collector e faço tail sampling.

## ideia.md

```md
# O contexto carrega o trace
- **OpenTelemetry** é a camada comum: o serviço registra, o **Collector** recebe por OTLP (OpenTelemetry Protocol) e repassa a Jaeger, Tempo ou Datadog.
- Na subida, uma vez: `TracerProvider` com envio em lote, `MeterProvider`, o propagador (`otel.SetTextMapPropagator`) e, na saída, `Shutdown`.
- `tracer.Start(ctx, nome)` devolve um novo `ctx`, com o span: é esse que desce para as próximas chamadas. O span só é exportado depois do `End`.
- O `slog` não conhece o trace: um handler tira o id do `ctx`, e só o recebe nos métodos que pedem `ctx`.
- **Head sampling** decide antes de saber o resultado; o padrão do SDK de Go guarda tudo. O **tail sampling** no Collector decide depois de ver o trace inteiro.
```

```notes
3 = "Pacotes: go.opentelemetry.io/otel, o SDK em otel/sdk e um exporter OTLP."
```

```panel
kind = "table"
title = "Peças prontas do ecossistema"
header = ["Peça", "O que faz"]
rows = [
  ["`otelhttp.NewHandler`", "um span por requisição recebida"],
  ["`otelhttp.NewTransport`", "um span por chamada HTTP feita"],
  ["`sdktrace.TraceIDRatioBased`", "guarda uma fração, decidida no início"],
  ["`otelslog.NewHandler`", "manda o log do `slog` pelo OpenTelemetry"],
]
```

## observacao.go

```go
package main

import (
	"context"
	"fmt"
	"log/slog"
	"os"
)

type chaveTrace struct{}

type comTrace struct{ slog.Handler }

func (h comTrace) Handle(ctx context.Context, r slog.Record) error {
	if id, ok := ctx.Value(chaveTrace{}).(string); ok {
		r.AddAttrs(slog.String("trace_id", id))
	}
	return h.Handler.Handle(ctx, r)
}

func semHora(_ []string, a slog.Attr) slog.Attr {
	if a.Key == slog.TimeKey {
		return slog.Attr{}
	}
	return a
}

var (
	series = map[string]int{}
	spans  []string
	logger *slog.Logger
)

func emitir(ctx context.Context, frete, pacote string) {
	logger.InfoContext(ctx, "etiqueta emitida", "pacote", pacote)
	series["etiqueta.emitir carrier="+frete]++
	spans = append(spans, "carrier="+frete+" parcel.id="+pacote)
}

func main() {
	opcoes := &slog.HandlerOptions{ReplaceAttr: semHora}
	base := slog.NewTextHandler(os.Stdout, opcoes)
	logger = slog.New(comTrace{base})

	for i, frete := range []string{"road", "air", "road"} {
		id := fmt.Sprintf("t-%d", i+1)
		ctx := context.WithValue(context.Background(), chaveTrace{}, id)
		emitir(ctx, frete, fmt.Sprintf("P%d", 10+i))
	}

	fmt.Println("séries de métrica:", len(series))
	fmt.Println("spans:", len(spans))
	fmt.Println("último span:", spans[len(spans)-1])
}
```

```output
level=INFO msg="etiqueta emitida" pacote=P10 trace_id=t-1
level=INFO msg="etiqueta emitida" pacote=P11 trace_id=t-2
level=INFO msg="etiqueta emitida" pacote=P12 trace_id=t-3
séries de métrica: 2
spans: 3
último span: carrier=road parcel.id=P12
```

```notes
14 = "O handler recebe o `ctx` de quem logou e acrescenta o trace id ao registro."
35 = "`InfoContext` entrega o `ctx` ao handler."
36 = "Só o rótulo de poucos valores (carrier) forma a série da métrica."
37 = "O span leva tudo, inclusive o id do pacote."
```

## armadilha.go

{{quiz:c4-trap-3}}

## incidente-trace-partido.log

{{quiz:c4-incident-3}}

# Instrumentando um serviço Node sem perder o trace {track=js-ts}

- O que tem poucos valores vai na métrica e no span; o que tem muitos, só no span.
- Em Node, o contexto do trace acompanha as chamadas assíncronas que a requisição inicia, pelo AsyncLocalStorage.
- Para guardar todo erro, envio 100% ao Collector e faço tail sampling.

## ideia.md

```md
# Uma configuração, o contexto segue as chamadas
- **OpenTelemetry** é a camada comum: o serviço registra, o **Collector** recebe por OTLP (OpenTelemetry Protocol) e repassa a Jaeger, Tempo ou Datadog.
- Na subida, uma vez: `NodeSDK` com um exporter e as instrumentações, num arquivo carregado antes das bibliotecas que ele mede (`node --import`).
- `tracer.startActiveSpan(nome, fn)` cria o span e o deixa ativo dentro de `fn`. O que ele registra, e quando termina, é código seu.
- O contexto acompanha `await`, timers e callbacks, cada cadeia com o seu, pelo **AsyncLocalStorage**.
- O `console.log` não sabe nada de trace: sua função de log lê o id do contexto.
- **Head sampling** decide antes de saber o resultado. O **tail sampling** no Collector decide depois de ver o trace inteiro.
```

```notes
3 = "Pacotes: @opentelemetry/sdk-node e um exporter OTLP."
```

```panel
kind = "table"
title = "Peças prontas do ecossistema"
header = ["Peça", "O que faz"]
rows = [
  ["`@opentelemetry/sdk-node`", "configura o SDK na subida"],
  ["`@opentelemetry/auto-instrumentations-node`", "spans de chamadas HTTP e ao banco"],
  ["`TraceIdRatioBasedSampler`", "guarda uma fração, decidida no início"],
]
```

## observacao.ts

```typescript
import { AsyncLocalStorage } from "node:async_hooks";
import { setImmediate as proximaVolta } from "node:timers/promises";

type Atributos = Record<string, string>;

const traceId = new AsyncLocalStorage<string>();
const series = new Set<string>();
const spans: Atributos[] = [];

function log(mensagem: string): void {
  console.log(`${traceId.getStore() ?? "-"} ${mensagem}`);
}

function registrar(nome: string, poucos: Atributos, muitos: Atributos): void {
  series.add([nome, ...Object.values(poucos)].join(" "));
  spans.push({ ...poucos, ...muitos });
}

async function cobrar(pedido: string, metodo: string): Promise<void> {
  log(`cobrando o pedido ${pedido}`);
  await proximaVolta(); // a chamada ao PSP
  log(`pedido ${pedido} cobrado`);
  registrar("pagamento.cobrar", { method: metodo }, { "order.id": pedido });
}

await Promise.all(
  ["pix", "card", "pix"].map((metodo, i) =>
    traceId.run(`trace-${i + 1}`, () => cobrar(`A${i + 1}`, metodo)),
  ),
);

console.log(`séries de métrica: ${series.size}`);
console.log(`spans: ${spans.length}, último:`, spans.at(-1));
```

```output
trace-1 cobrando o pedido A1
trace-2 cobrando o pedido A2
trace-3 cobrando o pedido A3
trace-1 pedido A1 cobrado
trace-2 pedido A2 cobrado
trace-3 pedido A3 cobrado
séries de métrica: 2
spans: 3, último: { method: 'pix', 'order.id': 'A3' }
```

```notes
11 = "O valor da cadeia que está logando: ninguém passa o id à mão."
15 = "Só os rótulos de poucos valores formam as séries da métrica."
16 = "O span leva tudo, inclusive o id do pedido."
28 = "Cada cobrança ganha o seu id, que continua lá depois do `await`, mesmo com as três se sobrepondo."
```

## armadilha.ts

{{quiz:c4-trap-4}}

## incidente-banco-sumido.log

{{quiz:c4-incident-4}}

# Instrumentando um serviço Kotlin sem perder o trace {track=kotlin}

- O que tem poucos valores vai na métrica e no span; o que tem muitos, só no span.
- Em corrotinas, um ThreadLocal sozinho não acompanha o trabalho: o valor vai no contexto da corrotina.
- Para guardar todo erro, envio 100% ao Collector e faço tail sampling.

## ideia.md

```md
# A corrotina muda de thread, o trace tem de ir junto
- **OpenTelemetry** é a camada comum: o serviço registra, o **Collector** recebe por OTLP (OpenTelemetry Protocol) e repassa a Jaeger, Tempo ou Datadog.
- Na JVM, o agente Java do OpenTelemetry instrumenta HTTP e JDBC (Java Database Connectivity) sem mudar o código. A operação de negócio você marca à mão.
- Uma corrotina suspensa pode voltar em outra thread. `asContextElement` põe o valor de um ThreadLocal no contexto da corrotina e o restaura em cada retomada.
- `withTimeout` põe um prazo num bloco.
- Métrica agrega: cada combinação de tags é uma série. O span aceita um valor diferente a cada chamada.
- **Head sampling** decide antes de saber o resultado. O **tail sampling** no Collector decide depois de ver o trace inteiro.
```

```notes
3 = "Para o contexto do OpenTelemetry há o opentelemetry-extension-kotlin, que o leva pelas corrotinas."
```

```panel
kind = "table"
title = "Peças prontas do ecossistema"
header = ["Peça", "O que faz"]
rows = [
  ["`opentelemetry-javaagent`", "spans de HTTP e banco sem mudar código"],
  ["`opentelemetry-extension-kotlin`", "o contexto do OpenTelemetry nas corrotinas"],
  ["`micrometer-registry-prometheus`", "expõe as métricas para o Prometheus"],
]
```

## observacao.kt

```kotlin
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.*

val traceAtual = ThreadLocal<String?>()
val estornos = ConcurrentHashMap<String, Int>()

suspend fun estornar(pedido: Int, reais: Int): String {
    delay(10) // suspende: pode voltar em outra thread
    val destino = if (reais <= 100) "na hora" else "em revisão"
    // poucos valores: serve de tag da métrica
    estornos.merge(destino, 1, Int::plus)
    // um valor por pedido: atributo do span, não tag
    return "span estorno pedido=$pedido trace=${traceAtual.get()}"
}

fun main() = runBlocking {
    val pedidos = mapOf(501 to 40, 502 to 900, 503 to 75)
    val spans = pedidos.map { (pedido, reais) ->
        val contexto = traceAtual.asContextElement("t-$pedido")
        async(Dispatchers.Default + contexto) {
            estornar(pedido, reais)
        }
    }
    spans.awaitAll().forEach(::println)

    // só o ThreadLocal, sem o elemento de contexto
    traceAtual.set("t-504")
    println(withContext(Dispatchers.IO) { estornar(504, 60) })
    println("métrica estornos: ${estornos.toSortedMap()}")
}
```

```output
span estorno pedido=501 trace=t-501
span estorno pedido=502 trace=t-502
span estorno pedido=503 trace=t-503
span estorno pedido=504 trace=null
métrica estornos: {em revisão=1, na hora=3}
```

```notes
8 = "O delay suspende: a retomada pode cair em qualquer thread do dispatcher."
11 = "Poucos valores possíveis: duas séries, por mais pedidos que cheguem."
19 = "O elemento instala t-501, t-502 ou t-503 na thread a cada retomada."
27 = "Sem o elemento, o valor fica na thread de quem chamou set: a do IO não o tem."
```

## armadilha.kt

{{quiz:c4-trap-5}}

## incidente-trace-trocado.log

{{quiz:c4-incident-5}}

# Instrumentando um serviço PHP sem perder o trace {track=php}

- Métricas e traces saem pelo OpenTelemetry até um Collector.
- O trace id entra no contexto do log.

## ideia.md

```md
# Uma configuração, métricas e traces
- **OpenTelemetry** é a camada comum: o serviço registra, o **Collector** recebe por OTLP (OpenTelemetry Protocol, Protocolo do OpenTelemetry) e repassa a Jaeger, Tempo ou Datadog.
- Com `OTEL_PHP_AUTOLOAD_ENABLED=true`, o autoload do Composer monta o SDK a partir das variáveis de ambiente.
- Sem thread de fundo, o `BatchSpanProcessor` envia no próprio processo: deixe o Collector perto.
- `Psr\Log\LoggerInterface` recebe mensagem e contexto, e não sabe de traces: um logger em volta acrescenta o id.
- **Amostragem na cabeça** decide antes de saber o resultado. A **na cauda**, no Collector, decide depois de ver o trace inteiro.
```

```notes
3 = "Pacotes do Composer: open-telemetry/sdk e exporter-otlp."
```

```panel
kind = "table"
title = "Variáveis de ambiente do SDK"
header = ["Variável", "Para quê"]
rows = [
  ["`OTEL_SERVICE_NAME`", "o nome do serviço nos sinais"],
  ["`OTEL_EXPORTER_OTLP_ENDPOINT`", "para onde vai o OTLP (o Collector)"],
  ["`OTEL_TRACES_SAMPLER`", "qual sampler decide no início"],
]
```

## observacao.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Psr\Log\AbstractLogger;
use Psr\Log\LoggerInterface;

final class SaidaJson extends AbstractLogger
{
    public function log(
        $level,
        string|Stringable $message,
        array $context = [],
    ): void {
        $linha = ['level' => $level, 'msg' => (string) $message];
        echo json_encode(
            $linha + $context,
            JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR,
        ), PHP_EOL;
    }
}

final class ComTrace extends AbstractLogger
{
    public function __construct(
        private readonly LoggerInterface $proximo,
        private readonly string $traceId,
    ) {}

    public function log(
        $level,
        string|Stringable $message,
        array $context = [],
    ): void {
        $context = ['trace_id' => $this->traceId] + $context;
        $this->proximo->log($level, $message, $context);
    }
}

$log = new ComTrace(new SaidaJson(), '4bf92f35');
$series = [];
$pedidos = [['pix', 'A-101'], ['pix', 'A-102'], ['cartao', 'A-103']];

foreach ($pedidos as [$metodo, $pedido]) {
    $chave = "metodo=$metodo";
    $series[$chave] = ($series[$chave] ?? 0) + 1;
    $log->info('cobrança feita', ['pedido' => $pedido]);
}

foreach ($series as $serie => $total) {
    echo "série $serie: $total\n";
}
```

```output
{"level":"info","msg":"cobrança feita","trace_id":"4bf92f35","pedido":"A-101"}
{"level":"info","msg":"cobrança feita","trace_id":"4bf92f35","pedido":"A-102"}
{"level":"info","msg":"cobrança feita","trace_id":"4bf92f35","pedido":"A-103"}
série metodo=pix: 2
série metodo=cartao: 1
```

```notes
10 = "PSR-3 (PHP Standard Recommendation, Recomendação de Padrão PHP): o logger recebe mensagem e um array de contexto, que aqui viram campos do JSON."
37 = "Este logger embrulha outro e acrescenta o trace id. Quem loga não precisa lembrar dele."
48 = "A série leva só o método, que tem poucos valores. O pedido vai no log."
```

## armadilha.php

{{quiz:c4-trap-6}}

## incidente-p99.log

{{quiz:c4-incident-6}}

# Mais fundo: o que o entrevistador cava

- O p99 do Prometheus é estimado dentro do bucket: alerto na fração acima de um limite de SLO.
- Sem rate o quantil olha desde o boot; sem sum by le não soma instâncias.
- Amostragem na cauda exige o trace inteiro num Collector: roteio por trace id antes.

## incidente-painel.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Do alerta à requisição, e guardar todo erro
- O p99 do Prometheus é **estimado**: interpola dentro do bucket. Ponha limites de SLO (Service Level Objective, Objetivo de Nível de Serviço) em 300ms e 2s e alerte na fração acima do limite: é contagem exata.
- **Exemplars**: o bucket guarda o trace id de uma requisição que caiu nele, e o Grafana mostra pontos que abrem o trace. Exigem feature flag e coleta em OpenMetrics.
- **Tail sampling**: os serviços seguem o traceparent (sampler parent-based) e o Collector decide depois de ver o trace inteiro: erro, mais de 1 s, 5% do resto.
- Todos os spans de um trace têm de chegar ao mesmo Collector: a 1ª camada roteia por trace id, a 2ª amostra.
```

```notes
5 = "Round robin espalharia os spans de um trace, e cada réplica decidiria sobre pedaços."
```

```panel
kind = "flow"
title = "Amostragem na cauda"
steps = [
  "serviços (parent-based, 100%)",
  "Collector, camada 1",
  "Collector, camada 2",
  "Tempo ou Jaeger",
]
```
