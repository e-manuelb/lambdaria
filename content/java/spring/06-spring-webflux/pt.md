+++
title = "WebFlux e Reactor"
npc = "Apicultora Zenaide Favo"
hello = [
  "Quatro abelhas cuidam de mil flores. Nenhuma fica parada esperando o néctar pingar.",
  "Se uma abelha dorme numa flor, todas as flores dela murcham. Vamos ver por quê.",
]
after = "A colmeia zune de novo. Lembre: no loop, ninguém espera parado."

[techniques.from-callable-defers]
name = "Mono.just roda já; fromCallable adia"
desc = "Mono.just(x()) chama x() na montagem, na thread de quem montou, e nenhum subscribeOn volta atrás; Mono.fromCallable(() -> x()) só chama na assinatura."

[techniques.bounded-flat-map]
name = "flatMap com teto"
desc = "flatMap dispara até 256 chamadas ao mesmo tempo; passe a concorrência, como flatMap(f, 8)."

[techniques.empty-becomes-error]
name = "switchIfEmpty no zip"
desc = "Fonte que pode faltar ganha switchIfEmpty(Mono.error(...)); senão o zip termina vazio e responde 200 sem corpo."
+++

# A receita só roda na assinatura

- Montar não executa; assinar executa, e cada assinatura executa tudo de novo.
- Mono.just(chamarApi()) faz a chamada na montagem; Mono.fromCallable adia até a assinatura.
- O retry assina de novo, então só repete o que está dentro da receita.

## ideia.md

```md
# A receita só roda na assinatura
- **Mono** emite 0 ou 1 valor; **Flux**, de 0 a muitos.
- Encadear operadores só **monta a receita**. Nada roda até o `subscribe`.
- No WebFlux, quem assina é o framework, na hora de escrever a resposta.
- **Cada assinatura roda a receita de novo.** O retry funciona assim: assina outra vez.
- `Mono.just(api())` chama `api()` já: o argumento roda antes de o Mono existir.
- `Mono.fromCallable(...)` e `Mono.defer(...)` adiam a chamada até a assinatura.
```

```notes
2 = "Os dois são `Publisher`: o `Subscriber` pede itens com `request(n)`. Isso é o backpressure, o consumidor dizendo quanto aguenta."
```

```panel
kind = "flow"
title = "Montar, assinar, receber"
caption = "Como uma assinatura de revista: a editora só imprime quando alguém assina, e cada assinante recebe a sua."
steps = [
  "Monta: `fromCallable(api).map(...)`",
  "subscribe",
  "dados",
]
```

## Receita.java

```java
import reactor.core.publisher.Mono;
import reactor.core.scheduler.*;

public class Receita {
    static int chamadas = 0;

    static String api() {
        var t = Thread.currentThread().getName();
        System.out.println("  api() #" + ++chamadas
            + " em " + t.split("-")[0]);
        return "saldo 42";
    }

    public static void main(String[] args) {
        System.out.println("montando com just:");
        var cedo = Mono.just(api());
        System.out.println("montando fromCallable:");
        var adiado = Mono.fromCallable(Receita::api)
            .subscribeOn(Schedulers.boundedElastic());
        System.out.println("assinando 2 vezes cada:");
        cedo.block();
        cedo.block();
        adiado.block();
        adiado.block();
    }
}
```

```output
montando com just:
  api() #1 em main
montando fromCallable:
assinando 2 vezes cada:
  api() #2 em boundedElastic
  api() #3 em boundedElastic
```

```notes
16 = "`api()` roda aqui, em `main`, antes de o Mono existir: é o #1 da saída, ainda na montagem."
18 = "O `fromCallable` só guarda a receita. Nada roda ainda."
19 = "`subscribeOn` manda a assinatura para o `boundedElastic`, o pool do Reactor para código bloqueante."
22 = "O valor já foi calculado: assinar de novo não chama `api()`."
24 = "Assinou de novo, rodou tudo de novo: #3. É assim que o retry repete."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Ninguém espera parado no event loop

- Poucas threads de event loop atendem todas as conexões; cada conexão fica presa a um loop.
- Bloquear no loop trava as conexões vizinhas, sem erro nenhum, só latência.
- Se não dá para trocar por driver reativo: Mono.fromCallable(...).subscribeOn(Schedulers.boundedElastic()).

## ideia.md

```md
# Quem espera no loop trava as vizinhas
- O Reactor Netty atende as conexões com poucas threads de **event loop**: `max(núcleos, 4)`.
- Cada conexão fica presa a um loop, e o loop faz uma tarefa por vez.
- Bloquear no loop (JDBC (Java Database Connectivity, Conectividade Java com Banco de Dados), `RestTemplate`, `Thread.sleep`) trava todas as conexões dele.
- `.block()` o Reactor recusa com `IllegalStateException`. O JDBC passa calado.
- Correção: `fromCallable` + `subscribeOn(boundedElastic)`.
```

```notes
2 = "No thread dump, os loops aparecem como `reactor-http-epoll-N` no Linux, ou `reactor-http-nio-N` no macOS e no Windows."
5 = "Falhar alto é o melhor caso. O perigo é o bloqueio que ninguém detecta: só a latência sobe."
```

```panel
kind = "bars"
title = "Latência das requisições do loop-0 (1 s bloqueando)"
caption = "Dois garçons, trinta mesas: se um para na cozinha, só as mesas dele esperam. Uma requisição de 1 s no loop-0 segura as vizinhas dele (#2 e #4); as do loop-1 nem percebem."
unit = "ms"
items = [
  { label = "Nada bloqueia", value = 100.0, color = "ok", text = "100 ms" },
  { label = "Só a lenta bloqueia, no loop", value = 1110.0, color = "erro", text = "1.110 ms" },
  { label = "Bloqueio no boundedElastic", value = 130.0, color = "acento", text = "130 ms" },
  { label = "Virtual threads, sem loop", value = 120.0, color = "tipo", text = "120 ms" },
]
```

## Loops.java

```java
import java.util.concurrent.*;

public class Loops {
    static long t0;
    static CountDownLatch fim;
    static long[] lat = new long[6];

    static void pronta(int id) {
        long ms = (System.nanoTime() - t0) / 1_000_000;
        lat[id] = Math.round(ms / 100.0) * 100;
        fim.countDown();
    }

    static void lenta() {
        try { Thread.sleep(1000); }
        catch (Exception e) { }
        pronta(0);
    }

    static void rodar(boolean fora) throws Exception {
        var loop = new ExecutorService[] {
            Executors.newSingleThreadExecutor(),
            Executors.newSingleThreadExecutor() };
        var pool = Executors.newCachedThreadPool();
        fim = new CountDownLatch(6);
        t0 = System.nanoTime();
        for (int i = 0; i < 6; i++) {
            int id = i;
            loop[id % 2].execute(() -> {
                if (id > 0) pronta(id);
                else if (fora) pool.execute(Loops::lenta);
                else lenta();
            });
        }
        fim.await();
        for (var l : loop) l.shutdown();
        pool.shutdown();
        var nome = fora ? "em outro pool" : "no loop";
        System.out.println("bloqueio " + nome + ":");
        for (int l = 0; l < 2; l++) {
            var s = "  loop-" + l + ":";
            for (int i = l; i < 6; i += 2)
                s += " #" + i + "=" + lat[i];
            System.out.println(s);
        }
    }

    public static void main(String[] a)
            throws Exception {
        rodar(false);
        rodar(true);
    }
}
```

```output
bloqueio no loop:
  loop-0: #0=1000 #2=1000 #4=1000
  loop-1: #1=0 #3=0 #5=0
bloqueio em outro pool:
  loop-0: #0=1000 #2=0 #4=0
  loop-1: #1=0 #3=0 #5=0
```

```notes
21 = "Dois loops de verdade: cada `newSingleThreadExecutor` faz uma tarefa por vez, como o Netty. A requisição #0 chama algo lento (1 s)."
31 = "O bloqueio vai para outro pool, como `subscribeOn(boundedElastic)` faz: o loop-0 fica livre."
32 = "A #0 dorme dentro do loop-0: as #2 e #4 esperam atrás dela. As do loop-1 passam direto."
```

## incidente-jdbc.log

{{quiz:c2-incident-1}}

## armadilha.java

{{quiz:c2-trap-1}}

# flatMap é concorrência; zip some no vazio

- flatMap assina um Publisher interno por item, até 256 ao mesmo tempo; contra serviço vizinho, ponho o teto: flatMap(f, 8).
- concatMap faz um por vez e soma o tempo; flatMapSequential é concorrente e entrega em ordem.
- Mono.zip termina vazio se uma fonte termina vazia, e o WebFlux responde 200 sem corpo: switchIfEmpty(Mono.error(...)).

## ideia.md

```md
# flatMap é um ponto de concorrência
- `map` transforma na hora. `flatMap` assina um Publisher interno por item: roda até **256** ao mesmo tempo e entrega na ordem de chegada.
- Contra serviço vizinho, ponha o teto: `flatMap(f, 8)`.
- `concatMap` faz um por vez, em ordem: o tempo vira a soma.
- `Mono.zip` termina **vazio** se uma fonte termina vazia. Sem erro, só sem corpo.
```

```notes
5 = "Um repositório reativo que não acha o registro devolve `Mono.empty()`, não erro. Mono vazio no controller vira 200 sem corpo."
```

```panel
kind = "table"
title = "Operadores do dia a dia"
header = ["Operador", "O que faz", "Cuidado"]
rows = [
  ["`map`", "transforma síncrono", "não pode bloquear"],
  ["`flatMap`", "um Publisher interno por item", "até 256 juntos; ordem de chegada"],
  ["`concatMap`", "um interno por vez", "ordem mantida; tempo é a soma"],
  ["`flatMapSequential`", "concorrente, entrega em ordem", "ponha o teto também"],
  ["`Mono.zip`", "espera vários e combina", "um vazio esvazia tudo"],
  ["`onErrorResume`", "troca o erro por outro Publisher", "Throwable sem filtro esconde bug"],
]
```

## FlatVsConcat.java

```java
import java.time.Duration;
import java.util.List;
import reactor.core.publisher.*;

public class FlatVsConcat {
    static Mono<Integer> loja(int ms) {
        return Mono.delay(Duration.ofMillis(ms))
            .thenReturn(ms);
    }

    static void medir(String nome, Flux<Integer> f) {
        long t0 = System.nanoTime();
        List<Integer> r = f.collectList().block();
        long ms = (System.nanoTime() - t0) / 1_000_000;
        System.out.println(nome + r + " em ~"
            + Math.round(ms / 100.0) * 100 + " ms");
    }

    public static void main(String[] args) {
        loja(1).block(); // aquece o Reactor
        var lojas = Flux.just(300, 100, 200);
        medir("flatMap:   ",
            lojas.flatMap(FlatVsConcat::loja));
        medir("concatMap: ",
            lojas.concatMap(FlatVsConcat::loja));
        var zip = Mono.zip(Mono.just(1),
            Mono.<Integer>empty(), Integer::sum);
        System.out.println("zip com vazio: "
            + zip.blockOptional());
    }
}
```

```output
flatMap:   [100, 200, 300] em ~300 ms
concatMap: [300, 100, 200] em ~600 ms
zip com vazio: Optional.empty
```

```notes
22 = "Assina as três de uma vez: termina com a mais lenta (300 ms) e entrega na ordem de chegada."
24 = "Uma por vez: 300 + 100 + 200 = 600 ms, na ordem original."
26 = "Uma fonte vazia: o zip termina vazio, sem erro e sem valor."
```

## incidente-vazio.log

{{quiz:c3-incident-1}}

# Sem ThreadLocal, e quando o WebFlux compensa

- ThreadLocal não atravessa a troca de thread; o Reactor Context viaja com a assinatura.
- Para cadastro com banco relacional, a escolha padrão é MVC (Model-View-Controller, Modelo-Visão-Controlador) com virtual threads.
- WebFlux compensa em streaming com backpressure, conexões longas e gateway que só repassa tráfego.

## ideia.md

```md
# O contexto viaja com a assinatura
- No servidor tradicional, o usuário, a transação e o MDC (Mapped Diagnostic Context, Contexto de Diagnóstico Mapeado) vivem em `ThreadLocal`: a requisição fica numa thread.
- A cadeia reativa troca de thread, e o `ThreadLocal` some ou é de outra requisição.
- O **Reactor Context** é um mapa imutável que viaja com a assinatura: `contextWrite` escreve, `Mono.deferContextual` lê.
- Spring Security reativo e transações reativas já usam. Para o MDC: `spring.reactor.context-propagation=auto`, medindo o custo.
```

```notes
4 = "O Context sobe de baixo para cima. Por isso a posição do `contextWrite` importa (veja o extra)."
```

```panel
kind = "text"
lines = [
  "Como a etiqueta presa na mala: viaja com ela por todos os aviões.",
]
```

## SemThreadLocal.java

```java
import reactor.core.publisher.Mono;
import reactor.core.scheduler.Schedulers;
import reactor.util.context.Context;

public class SemThreadLocal {
    static ThreadLocal<String> TL = new ThreadLocal<>();

    public static void main(String[] args) {
        TL.set("loja-7"); // só na thread main
        String r = Mono.deferContextual(ctx ->
            Mono.just("Context: " + ctx.get("tenant")))
            .publishOn(Schedulers.parallel())
            .map(s -> s + " | ThreadLocal: " + TL.get())
            .contextWrite(Context.of("tenant", "loja-7"))
            .block();
        System.out.println(r);
    }
}
```

```output
Context: loja-7 | ThreadLocal: null
```

```notes
11 = "`deferContextual` lê o Context da assinatura. O valor chegou."
12 = "Daqui para baixo roda em outra thread, do scheduler `parallel`."
13 = "O `ThreadLocal` ficou na `main`: aqui vem `null`."
14 = "O `contextWrite` fica no fim: só é visto pelo que está acima dele."
```

## incidente-traceid.log

{{quiz:c4-incident-1}}

## decisao.md

```md
# Quando o WebFlux compensa
- Virtual threads mudaram a resposta padrão: o `MVC` escala a espera sem trocar o modelo de programação.
- O WebFlux ganha onde a conexão longa ou o fluxo contínuo é o produto.
- O custo é depurar (stack trace sem a sua linha), bloquear o loop sem querer e trocar a pilha de dados.
```

```notes
4 = "R2DBC (Reactive Relational Database Connectivity, Conectividade Reativa com Banco Relacional) não tem lazy loading nem o cache do JPA (Jakarta Persistence API, API de Persistência Jakarta)."
```

```panel
kind = "table"
title = "Situação e escolha"
header = ["Situação", "Melhor escolha"]
rows = [
  ["Cadastro com JPA", "MVC + virtual threads"],
  ["Conexões longas: SSE (Server-Sent Events, Eventos Enviados pelo Servidor), WebSocket", "WebFlux"],
  ["Gateway que só repassa tráfego", "WebFlux"],
  ["Streaming com backpressure", "WebFlux"],
  ["Time sem experiência em Reactor", "MVC + virtual threads"],
]
```

# Mais fundo: o que o entrevistador cava

- A assinatura sobe e os dados descem: subscribeOn vale para a fonte, publishOn só para o que vem abaixo.
- timeout antes do retryWhen é prazo por tentativa; depois, é prazo total.
- O boundedElastic tira a espera do loop, mas não escala o código bloqueante: o pool de conexões é o teto.

## ordem.md

```md
# A posição do operador muda o significado
- A cadeia é montada de cima para baixo. A **assinatura sobe**; os **dados descem**.
- `subscribeOn` vale para a fonte, onde quer que esteja. `publishOn` só troca a thread do que vem abaixo.
- `timeout` **antes** do `retryWhen`: prazo por tentativa. **Depois**: prazo total.
- `contextWrite` só é visto por quem está **acima** dele: ponha no fim da cadeia ou num `WebFilter`.
```

```panel
kind = "table"
title = "Posição e significado"
caption = "Muitas vezes você quer os dois prazos. E retry de POST exige chave de idempotência."
header = ["Posição", "Significado"]
rows = [
  ["`timeout` antes do `retryWhen`", "prazo por tentativa"],
  ["`timeout` depois do `retryWhen`", "prazo total, retries incluídos"],
  ["`contextWrite` no início", "o leitor abaixo não vê"],
  ["`contextWrite` no fim ou no `WebFilter`", "cobre tudo"],
]
```

## Saldo.java

```java
import java.time.Duration;
import reactor.core.publisher.Mono;
import reactor.test.StepVerifier;
import reactor.util.retry.Retry;

public class Saldo {
    static Mono<Integer> saldo(Mono<Integer> chamada) {
        return chamada.timeout(Duration.ofMillis(500))
            .retryWhen(Retry.backoff(2,
                Duration.ofMillis(100)))
            .onErrorResume(e -> Mono.just(-1));
    }

    public static void main(String[] args) {
        Duration real = StepVerifier
            .withVirtualTime(() -> saldo(Mono.never()))
            .thenAwait(Duration.ofSeconds(5))
            .expectNext(-1)
            .verifyComplete();
        System.out.println("fonte muda: fallback -1");
        System.out.println("sem esperar de verdade: "
            + (real.toMillis() < 1000));

        StepVerifier.create(saldo(Mono.just(42)))
            .expectNext(42)
            .verifyComplete();
        System.out.println("rápida: passou direto");
    }
}
```

```output
fonte muda: fallback -1
sem esperar de verdade: true
rápida: passou direto
```

```notes
8 = "O timeout vem antes do retry: cada tentativa tem 500 ms."
16 = "Tempo virtual: o relógio é do teste, então ninguém espera segundos de verdade."
17 = "`thenAwait` avança o relógio virtual em 5 s."
19 = "`verifyComplete` assina e confere. Sem o `StepVerifier` assinando, o teste passaria sem rodar nada."
```

## incidente-elastic.log

{{quiz:c5-incident-1}}
