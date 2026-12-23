+++
title = "Do Java 21 ao 25 e Spring Boot 4"
npc = "Seu Vicente Caldeira"
hello = [
  "A fábrica troca de caldeira a cada seis meses, mas só a cada dois anos vem uma de frota.",
  "A 21 e a 25 são de frota. Vem ver o que a reforma mudou.",
]
after = "Primeiro o motor, depois a fiação: suba o Java, e o Boot 4 depois."

[techniques.jdk25-pinning]
name = "JDK 25 sem pinning"
desc = "Do JDK 24 em diante (JEP 491), virtual thread bloqueada em synchronized libera a carrier, salvo em código nativo."

[techniques.scoped-value]
name = "ScopedValue no contexto"
desc = "Contexto imutável que só vale dentro do run; sem set() e sem remove() para esquecer."

[techniques.resource-limit]
name = "Semáforo no recurso"
desc = "Não faça pool de virtual threads: limite o recurso com Semaphore e tryAcquire com timeout."
+++

# Qual Java em produção, e subir só ele

- Sai um JDK por semestre, e a cada dois anos um vira LTS (21 e 25). A não LTS some quando sai a próxima.
- Em produção: a LTS mais nova no último update. O 21 é defensável; 22, 23 e 24 não.
- Subo o Java antes do Boot 4: o 3.5 roda no 25. Antes de trocar a imagem, confiro Lombok, agentes e flags herdadas.

## ideia.md

```md
# Qual Java, e subir só ele
- Todo março e setembro sai um **JDK** (Java Development Kit, Kit de Desenvolvimento Java). A cada dois anos um é **LTS** (Long-Term Support, Suporte de Longo Prazo): 21 e 25.
- Não LTS é "substituída" quando sai a próxima: para de receber correção.
- Recurso em *preview* pede `--enable-preview` e pode mudar. Diga em qual JDK ficou final e a **JEP** (JDK Enhancement Proposal, Proposta de Melhoria do JDK).
- Regra: o 25 no último update; o 21, se uma dependência impedir.
- O Boot 3.5 roda no 25: são duas migrações, em passos separados.
```

```notes
2 = "Temurin, Corretto e Oracle publicam correções da LTS por anos, cada um com seu calendário."
6 = "Lombok só suporta o 25 da 1.18.40 em diante. Agentes de bytecode precisam entender a classe 69, a do 25."
```

```panel
kind = "table"
title = "Situação em nov/2026"
caption = "O 27 trouxe o G1 (Garbage-First, Primeiro o Lixo) como padrão, mas não é LTS."
header = ["Versão", "Situação"]
rows = [
  ["21 (LTS, 2023)", "Com suporte"],
  ["22, 23, 24, 26", "Substituídas"],
  ["25 (LTS, 2025)", "LTS atual"],
  ["27", "Não LTS atual"],
  ["29", "Próxima LTS (set/2027)"],
]
```

## incidente-deploy.log

{{quiz:c1-incident-1}}

# Virtual threads: o pinning acabou, o limite não

- No 21, virtual thread que bloqueia em synchronized prende a carrier. Do 24 em diante (JEP 491) ela desmonta; ainda prende em código nativo.
- Virtual thread não acelera a tarefa: aumenta quantas esperam ao mesmo tempo.
- O limite vai em volta do recurso: Semaphore com tryAcquire e prazo, nunca um pool fixo de virtual threads.

## ideia.md

```md
# Pinning e limite
- A **carrier** é a thread do sistema que carrega a virtual thread.
- No 21, bloquear dentro de `synchronized` prende a virtual na carrier: o serviço vira um pool do tamanho dos núcleos.
- No 24 (JEP 491) ela desmonta no `synchronized` e no `Object.wait`. Ainda prende em código nativo.
- A `jdk.tracePinnedThreads` saiu: use o evento `jdk.VirtualThreadPinned` do JFR.
- Virtual thread não acelera a tarefa: aumenta quantas esperam juntas.
- Ela é barata: crie uma por tarefa, não um pool delas (JEP 444). Para limitar chamadas, ponha um `Semaphore` em volta do recurso. `acquire()` espera sem prazo; `tryAcquire(prazo)` desiste e falha rápido.
```

```notes
3 = "Lembra do mestre de Concorrência? No 21, a saída é ReentrantLock. No 25 não precisa desfazer."
```

```panel
kind = "bars"
title = "Mesmo programa, 2 carriers, 100 tarefas de 100 ms"
caption = "50 rodadas de 2 no 21; as 100 esperas juntas no 25. Medido na VM da página."
unit = "s"
items = [
  { label = "JDK 21, synchronized", value = 5.0, color = "erro", text = "~5 s" },
  { label = "JDK 25, synchronized", value = 0.1, color = "ok", text = "~0,1 s" },
  { label = "Sem lock", value = 0.1, color = "num", text = "~0,1 s" },
]
```

## Pinning.java

```java
import java.time.*;
import java.util.concurrent.Executors;

public class Pinning {
    public static void main(String[] args)
            throws Exception {
        System.out.println("JDK "
            + Runtime.version().feature());
        medir("sem lock", false);
        medir("dentro de synchronized", true);
    }

    static void medir(String nome, boolean sync)
            throws Exception {
        var ini = Instant.now();
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 100; i++) {
                Object lock = new Object();
                ex.submit(() -> {
                    if (!sync) dormir();
                    else synchronized (lock) { dormir(); }
                });
            }
        } // close() espera as 100 tarefas
        long ms = Duration.between(ini, Instant.now())
            .toMillis();
        long s = Math.round(ms / 1000.0);
        System.out.println(nome + ": "
            + (ms < 1000 ? "~0,1" : "~" + s) + " s");
    }

    static void dormir() {
        try { Thread.sleep(100); }
        catch (InterruptedException e) {}
    }
}
```

```output
JDK 25
sem lock: ~0,1 s
dentro de synchronized: ~0,1 s
```

```notes
19 = "Um lock por tarefa: ninguém disputa o monitor. O atraso no 21 é só o pinning."
22 = "No 21, dormir aqui segura a carrier. No 25, a virtual thread desmonta e a carrier pega outra."
```

## armadilha.java

{{quiz:c2-trap-1}}

# ScopedValue e Gatherers: o que virou final

- ScopedValue (final no 25) passa contexto imutável que só vale dentro do run. ThreadLocal fica na thread até o remove() e vaza num pool.
- Gatherer (final no 24) é uma operação própria no meio do stream: windowFixed, windowSliding, scan, fold e mapConcurrent.
- Structured Concurrency segue em preview no 25: explico, mas não ponho em produção.

## ideia.md

```md
# O que virou final
- **ScopedValue** (final no 25, JEP 506) é o crachá da portaria: vale no prédio e é recolhido na saída. Não tem `set()`.
- **ThreadLocal** fica na thread até o `remove()`: num pool, vaza para a próxima tarefa.
- **Gatherer** (final no 24, JEP 485) é uma estação no meio da esteira, com mesinha própria. O `collect` é a caixa no fim.
- `mapConcurrent` roda em virtual threads, com limite, e mantém a ordem.
- Structured Concurrency segue em preview no 25: as subtarefas herdam o ScopedValue.
```

```notes
5 = "É o mesmo freio do capítulo anterior, para um lote dentro do stream: mapConcurrent(50, fn)."
```

```panel
kind = "table"
title = "Final em qual JDK"
caption = "Em entrevista, diga o JDK em que ficou final, não o da 1ª preview."
header = ["Recurso", "JDK"]
rows = [
  ["Variáveis sem nome (`_`)", "22"],
  ["Stream Gatherers", "24"],
  ["ScopedValue", "25"],
  ["Flexible Constructor Bodies (código antes do `super`)", "25"],
  ["Structured Concurrency", "preview no 25"],
]
```

## Contexto.java

```java
import java.util.concurrent.Executors;

// ScopedValue: final no JDK 25 (JEP 506)
public class Contexto {
    static final ScopedValue<String> USUARIO =
        ScopedValue.newInstance();
    static final ThreadLocal<String> USUARIO_TL =
        new ThreadLocal<>();

    static void listar() {
        // ninguém passou o usuário por parâmetro
        System.out.println("pedidos de " + USUARIO.get());
    }

    public static void main(String[] args)
            throws Exception {
        ScopedValue.where(USUARIO, "u-42")
            .run(Contexto::listar);
        System.out.println("fora do run, isBound = "
            + USUARIO.isBound());

        // o erro clássico: ThreadLocal num pool
        try (var pool = Executors.newFixedThreadPool(1)) {
            pool.submit(() -> USUARIO_TL.set("u-1")).get();
            // esqueceu o remove(): a próxima tarefa vê
            pool.submit(() -> System.out.println(
                "tarefa seguinte: " + USUARIO_TL.get()))
                .get();
        }
    }
}
```

```output
pedidos de u-42
fora do run, isBound = false
tarefa seguinte: u-1
```

```notes
17 = "O filtro da requisição faria isto: liga o usuário e chama o resto. Ninguém passa parâmetro."
24 = "Esqueceu o remove(): a thread do pool volta para a fila levando o u-1."
```

## GatherersPedidos.java

```java
import java.util.List;
import java.util.stream.Gatherers;
import java.util.stream.Stream;

// requer JDK 24+ (JEP 485)
public class GatherersPedidos {
    public static void main(String[] args) {
        var lat = List.of(120, 95, 410, 380, 101, 99, 640);

        // média de 3 pontos: janela deslizante
        System.out.println("média móvel(3):   " + lat
            .stream()
            .gather(Gatherers.windowSliding(3))
            .map(j -> j.stream()
                .mapToInt(Integer::intValue).sum()
                / j.size())
            .toList());

        // scan emite a cada passo; fold, só no fim
        System.out.println("scan (acumulado): " + lat
            .stream()
            .gather(Gatherers.scan(() -> 0, Integer::sum))
            .toList());
        System.out.println("fold (total):     " + lat
            .stream()
            .gather(Gatherers.fold(() -> 0, Integer::sum))
            .toList());

        // até 4 ao mesmo tempo, na ordem da entrada
        System.out.println("mapConcurrent(4): "
            + Stream.of("A-1", "B-2", "C-3", "D-4", "E-5")
            .gather(Gatherers.mapConcurrent(4,
                GatherersPedidos::consultarFrete))
            .toList());
    }

    static String consultarFrete(String pedido) {
        try { Thread.sleep(50); }
        catch (InterruptedException e) {}
        return pedido + ":R$"
            + (pedido.charAt(2) - '0') * 10;
    }
}
```

```output
média móvel(3):   [208, 295, 297, 193, 280]
scan (acumulado): [120, 215, 625, 1005, 1106, 1205, 1845]
fold (total):     [1845]
mapConcurrent(4): [A-1:R$10, B-2:R$20, C-3:R$30, D-4:R$40, E-5:R$50]
```

```notes
13 = "Cada janela anda um elemento e repete os outros. Já windowFixed(n) corta em lotes sem repetir, e o último lote sai incompleto."
22 = "Mesmo estado: o scan emite a cada passo, o fold só no fim."
32 = "Virtual threads, no máximo 4 por vez, saída na ordem da entrada."
```

```panel
kind = "flow"
title = "As 4 partes de um gatherer"
steps = [
  "inicializador",
  "integrador",
  "combinador",
  "finalizador",
]
```

# Spring Boot 4 em etapas

- Ordem: último 3.5, zerar os avisos de deprecation, Java à parte, e só então o Boot 4 com o properties-migrator.
- O maior risco é o Jackson 3: pacote novo, @Bean ObjectMapper que não vale mais e padrões que mudam o JSON.
- Começo com use-jackson2-defaults, comparo as respostas antes e depois e ligo os padrões novos um a um.

## ideia.md

```md
# O Java troca o motor; o Boot 4 troca o painel
- Roteiro: último 3.5, zerar as deprecations, Java à parte, e só então o Boot 4 com o `spring-boot-properties-migrator`.
- O maior risco é o **Jackson 3**: pacote `tools.jackson` e padrões novos que mudam o **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript).
- Starters renomeados: `spring-boot-starter-web` vira `spring-boot-starter-webmvc`.
- Testes: `@MockitoBean` no lugar de `@MockBean`; `@SpringBootTest` não cria `MockMvc` sozinho.
- Security 7: só a DSL (Domain-Specific Language, Linguagem Específica de Domínio) com lambdas.
```

```notes
2 = "Bloqueio antes de tudo: o Undertow não roda no Boot 4 (exige Servlet 6.1). Troque por Tomcat ainda no 3.5."
3 = "A web do Boot 4 usa o JsonMapper do Jackson 3. Customização do Jackson 2 é outra classe: precisa ser portada."
6 = "and() e authorizeRequests sumiram. O guia manda passar pelo Security 6.5 primeiro."
```

```panel
kind = "flow"
title = "Roteiro"
caption = "Primeiro o que bloqueia, depois o que quebra o build, por fim o que muda em produção. O suporte gratuito do 3.5 acabou em 30/06/2026."
steps = [
  "3.5 mais recente",
  "zerar deprecations",
  "Java 25",
  "Boot 4",
  "Jackson, testes, Security",
  "comparar o JSON",
  "tirar as muletas",
]
```

## Json3.java

```java
import tools.jackson.databind.json.JsonMapper;

public class Json3 {
    enum Status {
        PAGO;
        @Override public String toString() {
            return "Pago";
        }
    }

    public static class Pedido {
        public int valor = 1990;
        public Status status = Status.PAGO;
        public int id = 42;
    }

    record PedidoR(int valor, Status status, int id) {}

    public static void main(String[] args) {
        var novo = JsonMapper.builder().build();
        var velho = JsonMapper
            .builderWithJackson2Defaults().build();
        var p = new Pedido();
        var r = new PedidoR(1990, Status.PAGO, 42);

        System.out.println("jackson 3: "
            + novo.writeValueAsString(p));
        System.out.println("padrão 2:  "
            + velho.writeValueAsString(p));
        System.out.println("record 3:  "
            + novo.writeValueAsString(r));
    }
}
```

```output
jackson 3: {"id":42,"status":"Pago","valor":1990}
padrão 2:  {"valor":1990,"status":"PAGO","id":42}
record 3:  {"valor":1990,"status":"Pago","id":42}
```

```notes
22 = "É o que spring.jackson.use-jackson2-defaults=true faz no Boot."
24 = "Record mantém a ordem do construtor; a ordem alfabética pega classes comuns. O enum muda nos dois."
```

```panel
kind = "table"
title = "Padrões que mudaram"
header = ["Jackson 2", "Jackson 3"]
rows = [
  ["Ordem de declaração", "Ordem alfabética"],
  ["Enum por `name()`", "Enum por `toString()`"],
  ["`null` em int vira 0", "`null` em primitivo falha"],
  ["`com.fasterxml.jackson`", "`tools.jackson` (anotações ficam no pacote antigo)"],
]
```

## incidente-mapper.log

{{quiz:c4-incident-1}}

# Scoped values: até onde a ligação alcança

- A ligação dura o run ou o call. Um where aninhado religa; depois, o valor de fora volta.
- Uma thread nova ou uma tarefa de executor não herda a ligação.
- A ligação não muda; o objeto ligado pode: ligo imutáveis.

## ideia.md

```md
# Escopo, religação e threads
- `where(chave, valor)` sozinho não liga nada: a ligação começa no `run` ou no `call` e termina com ele.
- O `run` recebe um bloco sem resultado. O `call` devolve o que o bloco devolve e deixa passar a exceção verificada dele.
- Não há `set()`. Para mudar o valor em parte do trabalho, ligue de novo num escopo aninhado.
- Uma thread nova ou uma tarefa de executor não herda a ligação. Entre threads, só herdam as criadas por `fork` de um `StructuredTaskScope` (preview no 25).
- Um `record` só com `String`s é seguro para ligar; um mapa mutável é compartilhado com todo método que o lê.
- Valores que andam juntos cabem num record e num scoped value.
```

```notes
2 = "where(A, a).where(B, b) liga duas chaves no bloco."
4 = "O filtro liga uma vez; para outro valor, um auxiliar aninha."
```

```panel
kind = "table"
title = "Como ler um scoped value"
header = ["Chamada", "Sem ligação"]
rows = [
  ["`get()`", "`NoSuchElementException`"],
  ["`isBound()`", "`false`"],
  ["`orElse(x)`", "Devolve `x`, que não pode ser `null` no 25"],
  ["`orElseThrow(...)`", "Lança a sua exceção"],
]
```

## Escopos.java

```java
import java.util.NoSuchElementException;

public class Escopos {
    static final ScopedValue<String> MOEDA =
        ScopedValue.newInstance();

    static String preco() {
        return "10 " + MOEDA.orElse("BRL");
    }

    public static void main(String[] args) {
        System.out.println("ligado, valor: "
            + MOEDA.isBound() + ", " + preco());

        String total = ScopedValue
            .where(MOEDA, "EUR")
            .call(() -> {
                System.out.println("fora: " + preco());
                ScopedValue.where(MOEDA, "USD").run(() ->
                    System.out.println("aninhado: " + preco()));
                return preco();
            });
        System.out.println("devolvido: " + total);

        try {
            MOEDA.get();
        } catch (NoSuchElementException e) {
            System.out.println("get: "
                + e.getClass().getSimpleName());
        }
    }
}
```

```output
ligado, valor: false, 10 BRL
fora: 10 EUR
aninhado: 10 USD
devolvido: 10 EUR
get: NoSuchElementException
```

```notes
8 = "orElse serve a código que também roda fora de um pedido."
19 = "Aninhado só neste run; depois, preco() dá EUR."
```

## Threads.java

```java
import java.util.concurrent.Executors;

public class Threads {
    static final ScopedValue<String> LOJA =
        ScopedValue.newInstance();

    public static void main(String[] args) {
        ScopedValue.where(LOJA, "acme").run(() -> {
            System.out.println("chamadora: " + LOJA.get());

            try (var pool = Executors
                    .newVirtualThreadPerTaskExecutor()) {
                pool.submit(() -> System.out.println(
                    "tarefa tem ligação: " + LOJA.isBound()));
            }

            // lido aqui, na thread que tem a ligação
            var loja = LOJA.get();
            try (var pool = Executors
                    .newVirtualThreadPerTaskExecutor()) {
                pool.submit(() -> ScopedValue
                    .where(LOJA, loja)
                    .run(() -> System.out.println(
                        "religado na tarefa: " + LOJA.get())));
            }
        });
    }
}
```

```output
chamadora: acme
tarefa tem ligação: false
religado na tarefa: acme
```

```notes
13 = "Outra thread: a ligação da chamadora não está lá."
18 = "Copie o valor enquanto está ligado e ligue de novo dentro da tarefa."
```

## armadilha-escopo.java

{{quiz:c5-trap-1}}

## incidente-schema.log

{{quiz:c5-incident-3}}

# Mais fundo: o que o entrevistador cava

- Não ligo virtual threads em tudo: se o limite é o pool de conexões ou o parceiro, a fila só muda de lugar.
- Para observar: evento jdk.VirtualThreadPinned e dump em JSON do jcmd.
- O AOT cache só vale com a mesma JVM, o mesmo classpath em JAR e as mesmas flags.

## incidente-hikari.log

{{quiz:c5-incident-1}}

## subida.md

```md
# Subir mais rápido
- **AOT cache** (Ahead-Of-Time, Antes da Execução): no 25, um passo só (JEP 514) e com perfis de métodos para o **JIT** (Just-In-Time, Na Hora), o compilador (JEP 515).
- Vale com a mesma JVM, o classpath em **JAR** (Java ARchive, Arquivo Java) e as flags que mudam o layout iguais.
- Antes do 25: **AppCDS** (Class Data Sharing, Compartilhamento de Dados de Classes), que ganha menos.
- Se a subida precisa ser em milissegundos: native image do GraalVM, com build pesado e reflexão declarada.
```

```notes
2 = "PetClinic na JEP 483: 4,5 s -> 2,6 s. É número da JEP, não da sua aplicação."
```

```panel
kind = "table"
title = "Escolha"
caption = "Cabeçalhos compactos (`-XX:+UseCompactObjectHeaders`, produto no 25, desligado): 28 para 20 bytes por objeto de dois int, contando a referência no array, medido na página."
header = ["Opção", "Ganho", "Custo"]
rows = [
  ["AOT cache (25)", "Subida e aquecimento", "Mesma JVM, JAR e flags"],
  ["AppCDS (antes do 25)", "Subida, menos", "Arquivo por versão"],
  ["Native image", "Milissegundos", "Build pesado, reflexão declarada"],
]
```

## incidente-aot.log

{{quiz:c5-incident-2}}
