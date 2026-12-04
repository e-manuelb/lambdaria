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

```panel
kind = "table"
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
- Ele viaja no traceparent e mora num ThreadLocal: troca de thread ou cliente criado com new partem o trace.
- Cliente HTTP sempre pelo builder injetado. No Kafka, ligo observation-enabled no template e no listener.

## ideia.md

```md
# O trace id viaja no cabeçalho
- O 1º serviço cria o **trace id**. Cada operação vira um **span**, com o id do span pai.
- Ao chamar o próximo, a instrumentação injeta o cabeçalho `traceparent`: `00-<trace id>-<span pai>-<flags>`. É o padrão W3C (World Wide Web Consortium, Consórcio da Web Mundial).
- Como o rastreio da encomenda: se um centro troca a etiqueta, o rastreio para ali.
- Dentro do serviço o contexto mora num **ThreadLocal**: uma thread nova nasce sem ele.
- No **Kafka** o traceparent vai nos headers da mensagem. No Spring Kafka, a observação que grava e lê esses headers vem desligada no template e no listener.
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
19 = "O papel do MDC. Uma thread de executor nasce sem ele: veja o mestre de logs da JVM."
38 = "O bug clássico: pedidos chama sem o cabeçalho, por ex. com um cliente criado com new."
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
- traceId e spanId entram no MDC sozinhos. Com `logging.structured.format.console=ecs` (Boot 3.4+), o log sai em JSON (JavaScript Object Notation, Notação de Objetos JavaScript) no formato ECS (Elastic Common Schema), e o trace id vira campo.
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
