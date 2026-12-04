+++
title = "AOP, eventos, @Async e @Scheduled"
npc = "Enxertador Olegário"
hello = [
  "Enxerto bom pega no galho sem a raiz perceber. Assim o Spring pendura comportamento nos seus beans.",
  "Mas o enxerto só vale para quem passa pelo galho. E o sino do pomar toca antes ou depois da colheita?",
]
after = "Agora você sabe quem chama e quando roda. Pode podar sem medo."

[techniques.after-commit]
name = "Efeito externo pós-commit"
desc = "E-mail e mensagem saem num @TransactionalEventListener (AFTER_COMMIT), não num @EventListener que roda antes do rollback."

[techniques.async-completable-future]
name = "CompletableFuture no @Async"
desc = "@Async void só deixa a exceção num log; devolva CompletableFuture para quem chamou ver a falha."

[techniques.scheduled-shedlock]
name = "ShedLock no @Scheduled"
desc = "Cada pod roda o seu @Scheduled; um lock com prazo no banco faz a tarefa rodar uma vez no cluster."
+++

# Quem passa pelo proxy

- O pointcut escolhe os métodos, o advice é o código que roda ali, e no Spring o join point é a execução de um método de bean.
- O @Around decide com proceed(). Se não devolve o resultado dele, quem chamou recebe null.
- O Spring aplica o aspecto com um proxy: this.metodo(), private e final passam direto. O menor @Order fica por fora.

## ideia.md

```md
# Quem passa pelo proxy
- **AOP** (Aspect-Oriented Programming, Programação Orientada a Aspectos): tempo, log e auditoria fora da regra de negócio.
- O **pointcut** escolhe os métodos: `execution(* br.com.loja.pedido..*Service.*(..))` ou `@annotation(Medido)`.
- O **advice** é o código que roda ali: `@Before`, `@AfterReturning`, `@AfterThrowing`, `@After` (como finally) e `@Around`.
- O **join point** é sempre a execução de um método de bean.
- O Spring põe um **proxy** na frente do bean.
```

```notes
6 = "O CGLIB (Code Generation Library, Biblioteca de Geração de Código) gera uma subclasse. O proxy do JDK (Java Development Kit, Kit de Desenvolvimento Java), só por interface, vem com proxy-target-class=false."
```

```panel
kind = "flow"
title = "Ida e volta pelos aspectos"
steps = [
  "chamador",
  "proxy",
  "EntradaAspect",
  "MedicaoAspect",
  "fechar()",
  "volta",
]
```

## Aspectos.java

```java
import java.lang.reflect.*;
import java.util.*;

public class Aspectos {
    interface Fechamento {
        void fechar(int id);
        void fecharLote();
    }

    static class Real implements Fechamento {
        public void fechar(int id) {
            System.out.println("fechar(" + id + ")");
        }
        public void fecharLote() {
            this.fechar(0); // this: o objeto real
        }
    }

    record Aspecto(String nome, int ordem) {}

    static Object cadeia(List<Aspecto> as, int i,
            Method m, Object alvo, Object[] args)
            throws Exception {
        if (i == as.size()) return m.invoke(alvo, args);
        var a = as.get(i);
        System.out.println("→ " + a.nome());
        var r = cadeia(as, i + 1,
            m, alvo, args); // proceed
        System.out.println("← " + a.nome());
        return r;
    }

    static Fechamento proxy(Fechamento alvo,
            List<Aspecto> aspectos) {
        var lista = new ArrayList<>(aspectos);
        lista.sort((x, y) -> x.ordem() - y.ordem());
        return (Fechamento) Proxy.newProxyInstance(
            Fechamento.class.getClassLoader(),
            new Class<?>[] {Fechamento.class},
            (p, m, a) -> cadeia(lista, 0, m, alvo, a));
    }

    public static void main(String[] args) {
        var f = proxy(new Real(), List.of(
            new Aspecto("medição", 10),
            new Aspecto("entrada", 1)));
        System.out.println("-- fechar(7), de fora");
        f.fechar(7);
        System.out.println("-- fecharLote(), com this");
        f.fecharLote();
    }
}
```

```output
-- fechar(7), de fora
→ entrada
→ medição
fechar(7)
← medição
← entrada
-- fecharLote(), com this
→ entrada
→ medição
fechar(0)
← medição
← entrada
```

```notes
15 = "O objeto real: nenhum aspecto vê esta chamada."
27 = "Sem esta chamada o método nunca roda: é o proceed()."
30 = "O que o advice devolve é o que o chamador recebe. Devolver outra coisa troca o resultado do método."
36 = "Menor ordem é o mais externo: roda primeiro na ida e por último na volta."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Quando o listener roda

- publishEvent chama cada @EventListener na hora, na mesma thread e dentro da mesma transação.
- Efeito fora do banco vai num @TransactionalEventListener, fase padrão AFTER_COMMIT. No AFTER_COMMIT a exceção vira só um log.
- Os listeners pendentes vivem na memória: se o processo cai depois do commit, o evento some. Para garantir a entrega, outbox.

## ideia.md

```md
# Evento é um aviso interno
- O `PedidoService` deixa de conhecer e-mail, estoque e Kafka: `publisher.publishEvent(new PedidoCriado(id))`.
- **A entrega é síncrona.**
- O `@TransactionalEventListener` se registra na transação e espera a fase.
- A fila de pendentes está **só na memória**: o pod cai depois do commit e o evento some.
- Para não perder, a **outbox** grava o evento numa tabela, na mesma transação do pedido, e outro processo publica.
```

```notes
3 = "Se o publicador está numa transação, o listener está dentro dela."
```

```panel
kind = "table"
title = "As fases"
caption = "AFTER_ROLLBACK serve para métrica de falha ou compensação."
header = ["Fase", "Quando roda", "Se lançar exceção"]
rows = [
  ["`BEFORE_COMMIT`", "antes do commit", "rollback, e o chamador recebe"],
  ["`AFTER_COMMIT` (padrão)", "depois do commit", "só log"],
  ["`AFTER_ROLLBACK`", "depois do rollback", "só log"],
  ["`AFTER_COMPLETION`", "depois de qualquer fim", "só log"],
]
```

## Fases.java

```java
import java.util.ArrayList;
import java.util.List;

public class Fases {
    static List<Runnable> aposCommit =
        new ArrayList<>();
    static List<String> saiu = new ArrayList<>();

    static void criarPedido(boolean naHora,
                            boolean falha) {
        Runnable email = () -> saiu.add("e-mail");
        if (naHora) email.run();      // @EventListener
        else aposCommit.add(email);   // AFTER_COMMIT
        if (falha) throw new IllegalStateException();
    }

    static void tx(boolean naHora, boolean falha) {
        saiu.clear();
        aposCommit.clear();
        String fim = "COMMIT  ";
        try {
            criarPedido(naHora, falha);
            aposCommit.forEach(Runnable::run);
        } catch (IllegalStateException e) {
            fim = "ROLLBACK";
        }
        System.out.println((naHora ? "na hora   "
            : "pós-commit") + " " + fim + " " + saiu);
    }

    public static void main(String[] args) {
        tx(true, false);
        tx(true, true);
        tx(false, false);
        tx(false, true);
    }
}
```

```output
na hora    COMMIT   [e-mail]
na hora    ROLLBACK [e-mail]
pós-commit COMMIT   [e-mail]
pós-commit ROLLBACK []
```

```notes
12 = "@EventListener: roda agora, dentro da transação."
13 = "Vira uma sincronização na memória, esperando a fase."
23 = "Só chega aqui se não houve exceção: é o AFTER_COMMIT."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-kafka.log

{{quiz:c2-incident-1}}

# @Async: outra thread, outro destino para o erro

- Com @EnableAsync, o proxy entrega o método @Async a um executor e volta na hora. Chamada por this roda síncrona, sem aviso.
- O retorno decide o destino da exceção: void vai para o AsyncUncaughtExceptionHandler, que só loga. CompletableFuture devolve a falha a quem consulta.
- O applicationTaskExecutor do Boot tem 8 threads e fila sem limite: um pico vira fila na memória.

## ideia.md

```md
# Outra thread, outro destino
- `@EnableAsync` mais `@Async`: o proxy entrega ao executor e volta na hora.
- Auto-invocação roda na thread de quem chamou.
- O retorno decide quem vê a exceção.
- Sem executor próprio, vale o `applicationTaskExecutor` do Boot: 8 threads e fila sem limite, que nunca rejeita.
- Para trabalho pesado, um executor próprio com fila limitada, usado com `@Async("nome")`.
```

```notes
2 = "Transação, SecurityContext e MDC (Mapped Diagnostic Context, Contexto de Diagnóstico Mapeado) ficam na thread de origem."
6 = "Declarar um Executor qualquer faz o do Boot recuar: use @Bean(defaultCandidate = false)."
```

```panel
kind = "table"
title = "Quem vê a exceção"
header = ["Retorno", "Quem vê"]
rows = [
  ["`void`", "`AsyncUncaughtExceptionHandler`: só log"],
  ["`CompletableFuture<T>`", "quem chama `join()` ou `get()`"],
  ["outro tipo", "`IllegalArgumentException` na chamada"],
]
```

## incidente-thread.log

{{quiz:c3-incident-1}}

## FilaSemLimite.java

```java
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;

public class FilaSemLimite {
    static void dormir() {
        try { Thread.sleep(1000); }
        catch (InterruptedException e) { }
    }

    static ThreadPoolExecutor pool(
            BlockingQueue<Runnable> fila,
            RejectedExecutionHandler rejeitar) {
        return new ThreadPoolExecutor(8, 50, 60,
            TimeUnit.SECONDS, fila, rejeitar);
    }

    static void encher(ThreadPoolExecutor ex) {
        for (int i = 0; i < 200; i++)
            ex.execute(FilaSemLimite::dormir);
    }

    public static void main(String[] args) {
        var a = pool(new LinkedBlockingQueue<>(),
            new ThreadPoolExecutor.AbortPolicy());
        encher(a);
        System.out.println("fila sem limite: "
            + a.getPoolSize() + " threads, "
            + a.getQueue().size() + " na fila");
        a.shutdownNow();

        var rejeitadas = new AtomicInteger();
        var b = pool(new ArrayBlockingQueue<>(100),
            (r, ex) -> rejeitadas.incrementAndGet());
        encher(b);
        System.out.println("fila de 100: "
            + b.getPoolSize() + " threads, "
            + b.getQueue().size() + " na fila, "
            + rejeitadas + " rejeitadas");
        b.shutdownNow();
    }
}
```

```output
fila sem limite: 8 threads, 192 na fila
fila de 100: 50 threads, 100 na fila, 50 rejeitadas
```

```notes
13 = "Acima do core, thread nova só nasce com a fila cheia."
23 = "É o padrão do Boot: queue-capacity = Integer.MAX_VALUE. O max-size nunca entra em jogo."
33 = "Rejeitar é visível. Acumular na memória, não."
```

# @Scheduled: o relógio de cada pod

- fixedRate conta do início de cada execução, fixedDelay do fim da anterior. O cron, sem zone, usa o fuso do servidor, em contêiner em geral UTC.
- O agendador do Boot tem uma thread só: uma tarefa lenta atrasa todas.
- O @Scheduled não conhece o cluster: cada pod roda tudo. Lock ajuda, mas a tarefa precisa ser idempotente.

## ideia.md

```md
# Cada pod tem o seu relógio
- `@EnableScheduling`: `fixedRate`, `fixedDelay` ou `cron` com `zone`.
- O cron usa o fuso do servidor, em contêiner em geral **UTC** (Coordinated Universal Time, Tempo Universal Coordenado).
- Uma thread só: `spring.task.scheduling.pool.size=1`.
- **Cada instância roda tudo.**
```

```notes
3 = "Seis campos: segundo, minuto, hora, dia, mês, dia da semana. 0 0 3 * * * é 3h."
```

```panel
kind = "table"
title = "Tarefa de 4 s, intervalo de 10 s"
header = ["Modo", "Começa em"]
rows = [
  ["`fixedRate`", "0, 10, 20 s"],
  ["`fixedDelay`", "0, 14, 28 s"],
]
```

```panel
kind = "table"
title = "Rodar uma vez no cluster"
header = ["Saída", "Custo"]
rows = [
  ["ShedLock", "leve: uma tabela"],
  ["Quartz em cluster", "persistência e disparo perdido, mais peças"],
  ["CronJob do Kubernetes", "o serviço nem sabe de agenda"],
]
```

## Plaquinha.java

```java
import java.util.concurrent.ConcurrentHashMap;

public class Plaquinha {
    // tabela shedlock: nome -> lock_until (em minutos)
    static final ConcurrentHashMap<String, Long> TABELA =
        new ConcurrentHashMap<>();
    static long agora = 180; // 03:00, relógio do banco

    static boolean tentarLock(String nome, long prazo) {
        boolean[] ganhou = {false};
        TABELA.compute(nome, (k, ate) -> {
            if (ate == null || ate <= agora) {
                ganhou[0] = true;
                return agora + prazo;
            }
            return ate;
        });
        return ganhou[0];
    }

    static void rodar(String pod) {
        var ok = tentarLock("faturas", 30);
        System.out.printf("%02d:%02d %s %s%n", agora / 60,
            agora % 60, pod, ok ? "rodou" : "pulou");
    }

    public static void main(String[] args) {
        rodar("pod-a");
        rodar("pod-b");
        rodar("pod-c");
        // pod-a morre sem liberar; o relógio anda 31 min
        agora += 31;
        rodar("pod-b");
    }
}
```

```output
03:00 pod-a rodou
03:00 pod-b pulou
03:00 pod-c pulou
03:31 pod-b rodou
```

```notes
7 = "O relógio é o do banco, não o de cada pod: no ShedLock, usingDbTime()."
11 = "É o UPDATE condicional: só um ganha."
32 = "Se o pod-a estivesse vivo e lento, agora seriam dois rodando. Por isso a tarefa precisa ser idempotente: uma restrição única no banco recusa a repetida."
```

## incidente-faturas.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Sem transação ativa, o @TransactionalEventListener descarta o evento em silêncio, a menos de fallbackExecution = true.
- Gravar no banco num AFTER_COMMIT exige @Transactional(propagation = REQUIRES_NEW).
- Com threads virtuais, o @Async cria uma virtual por tarefa e o @Scheduled fixedRate ou cron pode se sobrepor.

## incidente-pontos.log

{{quiz:c5-incident-1}}

## virtuais.md

```md
# Threads virtuais trocam os dois padrões
- `spring.threads.virtual.enabled=true` muda o @Async e o @Scheduled.
- O limite que importa passa a ser o do sistema que a tarefa chama.
- Com só tarefas agendadas, a **JVM** (Java Virtual Machine, Máquina Virtual Java) pode encerrar: `spring.main.keep-alive=true`.
```

```panel
kind = "table"
title = "Sem e com threads virtuais"
header = ["", "Sem", "Com"]
rows = [
  ["`@Async`", "pool de 8 e fila sem limite", "uma virtual por tarefa; limite em `concurrency-limit`"],
  ["`@Scheduled`", "1 thread, fixedRate não se sobrepõe", "fixedRate e cron podem se sobrepor; fixedDelay segue sequencial"],
]
```
