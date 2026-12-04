+++
title = "Concorrência"
npc = "Seu Joaquim Balança"
hello = [
  "Dois moinhos, uma balança só. Já viu a confusão?",
  "Os dois leem 10 sacas, os dois escrevem 11. Uma saca sumiu do caderno.",
]
after = "Uma caneta por vez, e todo mundo olhando o mesmo quadro. Assim fecha a conta."

[techniques.atomic-counter]
name = "Incremento atômico"
desc = "count++ são três passos; AtomicInteger, synchronized ou ConcurrentHashMap.merge viram um só."

[techniques.volatile-flag]
name = "Flag volatile"
desc = "Sem happens-before a outra thread pode nunca ver a escrita; volatile dá visibilidade, não atomicidade."

[techniques.no-pinning]
name = "ReentrantLock contra pinning"
desc = "No JDK 21, bloquear dentro de synchronized prende a carrier; troque por ReentrantLock."
+++

# Três passos que parecem um

- Threads têm stack própria e dividem o heap. Um @Service é singleton: o campo dele é de todas as requisições.
- `count++` é ler, somar e gravar. Se duas threads leem o mesmo valor, uma escrita apaga a outra, sem erro.
- A correção junta os três passos em um: trava, `AtomicInteger` ou, num mapa, `merge`. Nunca get seguido de put.

## ideia.md

```md
# Várias threads, o mesmo lugar
- Cada thread tem a sua **stack**. O **heap** da **JVM** (Java Virtual Machine, Máquina Virtual Java) é de todas.
- Um `@Service` é singleton: o campo dele é de todas as requisições do Tomcat.
- `count++` são três passos: ler, somar, gravar. A **CPU** (Central Processing Unit, Unidade Central de Processamento) pode trocar de thread no meio.
- A lê 10, B lê 10, as duas gravam 11: uma escrita apaga a outra.
- É o estoque com duas pessoas e um quadro: precisa haver uma caneta só, passada de mão em mão.
- A correção vira três passos em um: trava ou operação atômica, o **CAS** (compare-and-set, comparar e trocar).
```

```notes
3 = "Singleton: um objeto para toda requisição. `final` fixa só a referência: o `SimpleDateFormat` grava cada parse num Calendar interno, e duas requisições trocam datas."
```

```panel
kind = "flow"
title = "A intercalação que perde"
caption = "Duas threads, dois incrementos, count = 1."
steps = [
  "A lê 0",
  "B lê 0",
  "A grava 1",
  "B grava 1",
]
```

```panel
kind = "table"
title = "Ferramentas"
header = ["Ferramenta", "Quando", "Armadilha"]
rows = [
  ["`synchronized`", "poucas linhas de estado compartilhado", "a leitura também precisa da trava"],
  ["`AtomicInteger`", "um contador isolado", "duas atômicas juntas não são atômicas"],
  ["`ConcurrentHashMap`", "cache ou contagem por chave", "get e put separados; use `merge`"],
  ["`LongAdder`", "métrica escrita muito, lida pouco", "`sum()` não é retrato exato"],
]
```

## Torrefacao.java

```java
import java.util.concurrent.atomic.AtomicInteger;

public class Torrefacao {
    static final int SACAS = 100_000;
    static int comTrava = 0;
    static final Object balanca = new Object();
    static final AtomicInteger atomico =
        new AtomicInteger();

    public static void main(String[] args)
            throws InterruptedException {
        duasThreads(() -> {
            synchronized (balanca) { comTrava++; }
        });
        duasThreads(atomico::incrementAndGet);
        System.out.println("esperado:  " + 2 * SACAS);
        System.out.println("com trava: " + comTrava);
        System.out.println("atômico:   " + atomico.get());
    }

    static void duasThreads(Runnable pesar)
            throws InterruptedException {
        Runnable laco = () -> {
            for (int i = 0; i < SACAS; i++) pesar.run();
        };
        Thread a = new Thread(laco), b = new Thread(laco);
        a.start(); b.start();
        a.join(); b.join();  // join: main vê o total
    }
}
```

```output
esperado:  200000
com trava: 200000
atômico:   200000
```

```notes
28 = "`join` cria happens-before: por isso a main vê o total. Gancho do próximo capítulo."
```

```panel
kind = "bars"
title = "Medido na página: 2 threads × 1 milhão"
caption = "Sem proteção o número muda a cada execução, por isso não está na saída."
unit = "incrementos"
items = [
  { label = "sem trava", value = 1019863.0, color = "erro", text = "1.019.863" },
  { label = "só volatile", value = 1011092.0, color = "erro", text = "1.011.092" },
  { label = "synchronized", value = 2000000.0, color = "ok", text = "2.000.000" },
  { label = "AtomicInteger", value = 2000000.0, color = "ok", text = "2.000.000" },
]
```

## incidente-pix.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# Ver o que a outra thread escreveu

- Atomicidade não é visibilidade: o JIT e a CPU guardam valores e reordenam, e uma thread pode nunca ver a escrita da outra.
- Só o happens-before garante a visibilidade: soltar e pegar a mesma trava, escrever e ler o mesmo volatile, start, join, final no construtor.
- `volatile` serve para flag de parada e para publicar imutável; não junta ler, somar e gravar. Se a escrita usa trava, a leitura também.

## ideia.md

```md
# Caderno e quadro
- Cada thread olha o próprio caderno (registrador, cache), não o quadro.
- O **JIT** (Just-In-Time, compilação na hora) e a CPU reordenam o que não muda o resultado de uma thread só.
- O Java Memory Model (Modelo de Memória do Java) promete visibilidade só com **happens-before**: o ritual de publicar no quadro e olhar o quadro.
- Sem ele é **data race**, e não há garantia nenhuma.
```

```notes
4 = "`BlockingQueue.put` e `Future.get` também publicam."
```

```panel
kind = "table"
title = "De onde vem o happens-before"
header = ["Regra", "Exemplo de backend"]
rows = [
  ["Soltar e pegar o mesmo lock", "dois métodos `synchronized` do mesmo objeto"],
  ["Escrever e ler o mesmo `volatile`", "flag de parada do consumidor"],
  ["`Thread.start`", "config montada antes do start"],
  ["`Thread.join`", "resultado visível depois do join"],
  ["`final` no construtor", "imutável compartilha sem trava"],
]
```

## Moinho.java

```java
public class Moinho {
    static boolean parar = false;
    static volatile boolean pararV = false;

    public static void main(String[] args)
            throws InterruptedException {
        Thread sem = new Thread(() -> {
            while (!parar) { /* mói café */ }
        });
        sem.setDaemon(true);
        sem.start();
        Thread.sleep(500);
        parar = true;
        sem.join(1000);
        System.out.println("sem volatile, girando? "
            + sem.isAlive());

        Thread com = new Thread(() -> {
            while (!pararV) { /* mói café */ }
        });
        com.start();
        Thread.sleep(500);
        pararV = true;
        com.join(1000);
        System.out.println("com volatile, girando? "
            + com.isAlive());
    }
}
```

```output
sem volatile, girando? true
com volatile, girando? false
```

```notes
8 = "Nada obriga a reler `parar`: o JIT lê uma vez e reaproveita."
12 = "Dá tempo de o JIT compilar o laço."
```

```panel
kind = "text"
title = "Só raramente aparece"
lines = [
  "O modelo permite esse resultado, não o exige: outra JVM ou CPU pode parar. Por isso o bug é raro e só aparece em produção.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Virtual threads: mais gente esperando

- Virtual thread (Java 21) monta numa carrier e desmonta ao esperar. O código segue bloqueante, e mais tarefas esperam juntas.
- Não fica mais rápido: trabalho de CPU continua limitado pelos núcleos.
- No JDK 21 a 23, bloquear dentro de `synchronized` prende a carrier (pinning): `ReentrantLock`, biblioteca nova ou JDK 24.

## ideia.md

```md
# Garçons que não ficam na porta da cozinha
- Thread de plataforma é uma thread do sistema operacional: cara, e o Tomcat usa até 200.
- **Virtual thread** roda montada numa **carrier**. Ao esperar entrada e saída, desmonta e solta a carrier.
- Não é mais rápido: mais tarefas esperam juntas.
- **Pinning**: no **JDK** (Java Development Kit, Kit de Desenvolvimento Java) 21 a 23, `synchronized` prende a carrier. A **JEP** (JDK Enhancement Proposal, Proposta de Melhoria do JDK) 491 resolveu no 24. Código nativo ainda prende.
- No Spring Boot 3.2+: `spring.threads.virtual.enabled=true`.
```

```notes
6 = "Leva o Tomcat, o `@Async` e os listeners para virtual threads."
```

```panel
kind = "bars"
title = "Medido na página: tarefas de 100 ms de espera, 4 carriers"
caption = "Com pinning, o desenho volta a ser o do pool de 4."
unit = "ms"
items = [
  { label = "pool fixo de 4 × 100", value = 2601.0, color = "erro", text = "2.601" },
  { label = "virtual × 10.000", value = 135.0, color = "ok", text = "135" },
  { label = "virtual + synchronized × 100", value = 2601.0, color = "erro", text = "2.601" },
  { label = "virtual + ReentrantLock × 100", value = 104.0, color = "ok", text = "104" },
]
```

## Espera.java

```java
import java.util.concurrent.*;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.Supplier;

public class Espera {
    static void dorme() {
        try { Thread.sleep(100); }
        catch (InterruptedException e) { }
    }

    static Runnable simples() { return Espera::dorme; }

    static Runnable comLock() {
        var lock = new ReentrantLock();
        return () -> {
            lock.lock();
            try { dorme(); } finally { lock.unlock(); }
        };
    }

    static void medir(String nome, ExecutorService ex,
            int n, Supplier<Runnable> tarefa) {
        long ini = System.nanoTime();
        try (ex) {
            for (int i = 0; i < n; i++)
                ex.submit(tarefa.get());
        }
        long ms = (System.nanoTime() - ini) / 1_000_000;
        System.out.printf("%-20s ~%d ms%n", nome,
            Math.round(ms / 100.0) * 100);
    }

    public static void main(String[] args) {
        System.setProperty("jdk.virtualThreadScheduler"
            + ".parallelism", "4");
        medir("pool de 4",
            Executors.newFixedThreadPool(4),
            100, Espera::simples);
        medir("virtual",
            Executors.newVirtualThreadPerTaskExecutor(),
            10_000, Espera::simples);
        medir("virtual + lock",
            Executors.newVirtualThreadPerTaskExecutor(),
            100, Espera::comLock);
    }
}
```

```output
pool de 4            ~2600 ms
virtual              ~100 ms
virtual + lock       ~100 ms
```

```notes
17 = "A virtual thread desmonta durante a espera."
24 = "O `close()` do try espera todas as tarefas (Java 19+)."
34 = "O padrão é uma carrier por núcleo. Aqui fixo 4 para a conta bater com o pool de 4."
```

```panel
kind = "text"
title = "Veja o pinning"
lines = [
  "No JDK 21, troque o `ReentrantLock` por `synchronized` em volta do `dorme()`: volta a ~2600 ms. No JDK 24 ou mais novo, não.",
]
```

## incidente-pinning.log

{{quiz:c3-incident-1}}

# O limite muda de lugar

- O pool fazia dois trabalhos: reaproveitar threads e limitar concorrência. Virtual threads aposentam o primeiro; o segundo continua.
- Virtual threads não criam conexões: 2.000 pedidos chegam juntos ao HikariCP de 10, que vira a fila.
- `Semaphore` com `tryAcquire` e prazo transforma sobrecarga em erro rápido. Fila sem limite esconde a sobrecarga até faltar memória.

## ideia.md

```md
# O pool fazia dois trabalhos
- **Reaproveitar** threads e **limitar** a concorrência. Virtual threads tornam o 1º inútil; o 2º continua preciso.
- Fila sem limite esconde a sobrecarga até o **OOM** (OutOfMemoryError, Erro de Falta de Memória).
- O `newFixedThreadPool` e o `@Async` do Boot (8 threads, fila infinita) caem nisso.
- Com virtual threads, nem fila: uma por tarefa. Limite o recurso com `Semaphore`, como pede a JEP 444.
- Tamanho: CPU pura, perto dos núcleos; com espera, núcleos × (1 + espera / CPU). O teto real é o recurso de trás.
```

```notes
4 = "Limite com `spring.task.execution.pool.queue-capacity`."
5 = "Com `spring.threads.virtual.enabled`, o `@Async` vira `SimpleAsyncTaskExecutor`: limite em `spring.task.execution.simple.concurrency-limit`."
```

```panel
kind = "flow"
title = "Onde mora o limite"
steps = [
  "Tomcat 200 threads",
  "virtual threads: sem teto",
  "Semaphore(10)",
  "HikariCP 10",
]
```

## incidente-hikari.log

{{quiz:c4-incident-1}}

## Vagas.java

```java
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class Vagas {
    public static void main(String[] args) {
        var vagas = new Semaphore(10);
        var atendidas = new AtomicInteger();
        var recusadas = new AtomicInteger();

        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 50; i++) {
                ex.submit(() -> {
                    if (!vagas.tryAcquire(50,
                            TimeUnit.MILLISECONDS)) {
                        recusadas.incrementAndGet();
                        return null;
                    }
                    try {
                        Thread.sleep(300); // a consulta
                        atendidas.incrementAndGet();
                    } finally {
                        vagas.release();
                    }
                    return null;
                });
            }
        }
        System.out.println("atendidas: " + atendidas);
        System.out.println("recusadas: " + recusadas);
    }
}
```

```output
atendidas: 10
recusadas: 40
```

```notes
14 = "Sem prazo, `acquire()` espera para sempre: a fila só mudou de nome. Recusadas viram 503."
23 = "Sempre no finally, como o `unlock`."
```

# Mais fundo: o que o entrevistador cava

- O pool decide em ordem: core, fila, max, rejeição. Com fila sem limite, o max nunca é usado e nada é rejeitado.
- Deadlock pede as quatro condições de Coffman; quebro a espera circular travando sempre na mesma ordem.
- Nem todo travamento é ciclo de locks: thread que segura uma conexão e pede outra esgota o Hikari.
- `supplyAsync` sem executor usa o commonPool. `orTimeout` só desiste de esperar. O MDC é ThreadLocal, então o traceId some.

## incidente-deadlock.log

{{quiz:c5-incident-1}}

## pool.md

```md
# ThreadPoolExecutor sob carga
- A ordem é core, fila, max, rejeição. Só passa do core quando a fila enche.
- O `newCachedThreadPool` erra para o outro lado: max ilimitado, e um pico cria milhares de threads.
- Com fila limitada, a política de rejeição importa.
```

```notes
2 = "Fila ÷ vazão = espera extra. Dimensione a fila pelo orçamento de latência."
```

```panel
kind = "table"
title = "Política de rejeição"
header = ["Política", "Custo"]
rows = [
  ["`AbortPolicy`", "quem submete trata: vira 503"],
  ["`CallerRunsPolicy`", "freia o produtor, mas atrasa a thread do Tomcat ou o poll do Kafka"],
  ["`Discard`, `DiscardOldest`", "perda silenciosa"],
]
```

## incidente-traceid.log

{{quiz:c5-incident-2}}
