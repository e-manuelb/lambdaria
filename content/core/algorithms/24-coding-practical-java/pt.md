+++
title = "Coding prático em Java"
npc = "Árbitra Valquíria"
hello = [
  "Aqui no tatame não basta acertar o golpe. Eu olho a postura.",
  "Teste, borda e duas threads ao mesmo tempo: é isso que eu apito.",
]
after = "Golpe certo com a guarda aberta não conta ponto. Proteja o invariante."

[techniques.await-in-while]
name = "await dentro do while"
desc = "Confira a condição de novo ao acordar: outra thread pode ter chegado antes, e o despertar espúrio é permitido."

[techniques.injectable-clock]
name = "Relógio injetado no construtor"
desc = "O tempo entra como LongSupplier; o teste avança um relógio falso e confere o comportamento exato, sem depender do relógio real."

[techniques.cancel-on-timeout]
name = "Timeout que cancela a tarefa"
desc = "completeOnTimeout só completa o futuro; guarde o Future, chame cancel(true) e dê timeout ao próprio cliente HTTP."
+++

# LRU: o índice e a ordem de uso

- LRU é HashMap mais lista duplamente ligada: o mapa acha, a lista ordena por uso.
- A lista é dupla porque, para tirar um nó do meio, eu preciso do anterior.
- Nenhuma versão é thread-safe, porque até o get mexe na lista; em produção uso Caffeine.

## ideia.md

```md
# O índice e a ordem de uso
Um **LRU** é uma pilha de pastas: a que você usou volta ao topo, e a de baixo sai quando falta espaço.
- O **HashMap** é o índice: acha o nó em O(1).
- A **lista duplamente ligada** guarda a ordem de uso e tira e põe nós em O(1).
- **Sentinelas** na cabeça e na cauda eliminam os `if` de lista vazia e de primeiro nó.
- Versão curta: `LinkedHashMap(16, 0.75f, true)` mais `removeEldestEntry`.
```

```notes
2 = "LRU (Least Recently Used, Menos Usado Recentemente): quando enche, sai quem está há mais tempo sem uso."
```

```panel
kind = "flow"
title = "LeetCode 146, capacidade 2"
steps = [
  "put 1, put 2: ordem [1, 2]",
  "get 1",
  "put 3",
  "put 4",
]
```

```panel
kind = "list"
title = "O que o entrevistador confere"
items = [
  "**API** (Application Programming Interface, Interface de Programação de Aplicações): `Optional` no get, capacidade validada, estrutura escondida.",
  "Perguntas de esclarecimento: capacidade, thread-safe, nulos.",
  "Teste de borda: capacidade 1.",
  "Produção: Caffeine, não LRU caseiro.",
]
```

## Lru.java

```java
import java.util.*;

public class Lru<K, V> {
    static class No<K, V> {
        K k; V v; No<K, V> ant, prox;
        No(K k, V v) { this.k = k; this.v = v; }
    }

    final int cap;
    final Map<K, No<K, V>> indice = new HashMap<>();
    // sentinelas: nunca guardam dado
    final No<K, V> cabeca = new No<>(null, null);
    final No<K, V> cauda = new No<>(null, null);

    Lru(int cap) {
        if (cap <= 0)
            throw new IllegalArgumentException("cap > 0");
        this.cap = cap;
        cabeca.prox = cauda;
        cauda.ant = cabeca;
    }

    void desliga(No<K, V> n) {
        n.ant.prox = n.prox;
        n.prox.ant = n.ant;
    }

    void noFim(No<K, V> n) {
        n.ant = cauda.ant;
        n.prox = cauda;
        cauda.ant.prox = n;
        cauda.ant = n;
    }

    Optional<V> get(K k) {
        var n = indice.get(k);
        if (n == null) return Optional.empty();
        desliga(n);
        noFim(n);
        return Optional.of(n.v);
    }

    void put(K k, V v) {
        var n = indice.get(k);
        if (n != null) {
            n.v = v;
            desliga(n);
            noFim(n);
            return;
        }
        if (indice.size() == cap) {
            var velho = cabeca.prox;
            desliga(velho);
            indice.remove(velho.k);
        }
        n = new No<>(k, v);
        indice.put(k, n);
        noFim(n);
    }

    @Override public String toString() {
        var ks = new ArrayList<K>();
        for (var n = cabeca.prox; n != cauda; n = n.prox)
            ks.add(n.k);
        return ks.toString();
    }

    public static void main(String[] args) {
        var c = new Lru<Integer, Integer>(2);
        c.put(1, 1);
        c.put(2, 2);
        System.out.println("get(1) = " + c.get(1));
        c.put(3, 3); // despeja o 2
        System.out.println("get(2) = " + c.get(2));
        c.put(4, 4); // despeja o 1
        System.out.println("get(1) = " + c.get(1));
        System.out.println("ordem: " + c);
    }
}
```

```output
get(1) = Optional[1]
get(2) = Optional.empty
get(1) = Optional.empty
ordem: [3, 4]
```

```notes
12 = "Depois da cabeça fica o menos recente; antes da cauda, o mais recente."
24 = "Por isso a lista é dupla: sem n.ant eu teria de percorrer a lista para achar o anterior."
38 = "O get também escreve: move o nó. Por isso não é thread-safe."
52 = "Cheio: sai o nó logo depois da cabeça, o menos recente."
```

```panel
kind = "table"
title = "Na mão x LinkedHashMap"
caption = "Ofereça as duas e pergunte qual o entrevistador quer ver."
header = ["", "Na mão", "LinkedHashMap"]
rows = [
  ["Entrevista", "Pedem \"do zero\": ponteiros e sentinelas", "Mostra que você conhece a biblioteca"],
  ["Teste rápido", "Mais código para errar", "Dez linhas e pronto"],
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# O ++ que perde contas

- valor++ é ler, somar e gravar; duas threads leem o mesmo valor e uma soma some, sem exceção.
- volatile garante visibilidade, não atomicidade: uso synchronized, AtomicLong ou LongAdder.
- Testo com largada no CountDownLatch e uma conta que precisa fechar, mas passar não prova: digo qual invariante o lock protege.

## ideia.md

```md
# Três passos que parecem um
`valor++` são três passos: ler, somar e gravar.
Duas threads leem o mesmo valor e uma soma some, **sem exceção**.
- `volatile` dá visibilidade, não atomicidade.
- Correções: `synchronized`, `AtomicLong`, `LongAdder`.
- Checar e agir separados num mapa é a mesma corrida. A saída: `computeIfAbsent`, `merge`, `putIfAbsent`.
```

```notes
4 = "Sem volatile, o JIT (Just-In-Time, Bem na Hora) pode guardar o campo num registrador, e o erro fica errático."
```

```panel
kind = "table"
title = "Qual contador"
caption = "Teoria mais funda: Algoritmos (lacoCas, longAdder) e JVM (contadorAtomico, flagVolatile)."
header = ["Contador", "Quando usar", "Custo"]
rows = [
  ["synchronized", "Simples, pouca disputa", "Threads fazem fila no monitor"],
  ["AtomicLong", "Um valor, disputa média", "CAS (Compare-And-Swap, Comparar e Trocar): sem lock, refaz se outro mudou"],
  ["LongAdder", "Muita escrita, pouca leitura", "`sum()` não é retrato atômico"],
]
```

## Contadores.java

```java
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.function.*;

public class Contadores {
    interface Contador { void soma(); long valor(); }

    static class Ingenuo implements Contador {
        volatile long v;
        public void soma() { v++; }
        public long valor() { return v; }
    }

    static class Sincronizado implements Contador {
        long v;
        public synchronized void soma() { v++; }
        public synchronized long valor() { return v; }
    }

    static class Atomico implements Contador {
        final AtomicLong v = new AtomicLong();
        public void soma() { v.incrementAndGet(); }
        public long valor() { return v.get(); }
    }

    static class Somador implements Contador {
        final LongAdder v = new LongAdder();
        public void soma() { v.increment(); }
        public long valor() { return v.sum(); }
    }

    static long rodar(Contador c, int n, int por)
            throws Exception {
        var largada = new CountDownLatch(1);
        try (var pool = Executors.newFixedThreadPool(n)) {
            for (int t = 0; t < n; t++)
                pool.submit(() -> {
                    largada.await();
                    for (int i = 0; i < por; i++)
                        c.soma();
                    return null;
                });
            largada.countDown();
        }
        return c.valor();
    }

    static void testa(String nome,
            Supplier<Contador> s) throws Exception {
        long esperado = 8_000_000L;
        long v = rodar(s.get(), 8, 1_000_000);
        System.out.println(nome + ": " + (v == esperado
            ? v + " ok" : "perdeu incrementos"));
    }

    public static void main(String[] a) throws Exception {
        testa("volatile long++", Ingenuo::new);
        testa("synchronized", Sincronizado::new);
        testa("AtomicLong", Atomico::new);
        testa("LongAdder", Somador::new);
    }
}
```

```output
volatile long++: perdeu incrementos
synchronized: 8000000 ok
AtomicLong: 8000000 ok
LongAdder: 8000000 ok
```

```notes
10 = "O ingênuo: ler, somar e gravar. Duas threads leem o mesmo valor."
29 = "sum() soma as células: não é retrato atômico se há escrita no meio."
35 = "close() espera as tarefas: Java 19+."
38 = "Todas começam juntas: maximiza a disputa."
```

```panel
kind = "list"
title = "Sem o número perdido"
items = [
  "O valor perdido muda a cada execução. A saída só diz que perdeu.",
]
```

## incidente-metricas.log

{{quiz:c2-incident-1}}

# O tempo que o teste controla

- Token bucket repõe na hora do pedido, tempo vezes taxa com teto na capacidade, e repor e gastar ficam no mesmo synchronized.
- Uso nanoTime, que é monotônico, e injeto o relógio para o teste avançar o tempo sem sleep.
- No TTL confiro o prazo ao ler, varro de tempos em tempos e removo com remove(chave, entrada) para não apagar um put novo.

## ideia.md

```md
# Um balde que se enche com o tempo
Como a máquina de senhas da repartição: ou há ficha, ou você espera.
- **Capacidade** é a maior rajada; **taxa** é o ritmo médio.
- Reposição preguiçosa: no pedido, soma tempo × taxa, com teto na capacidade. Nenhuma thread enche o balde.
- O método inteiro é `synchronized`: repor e gastar são uma operação só.
- O relógio entra pelo construtor: o teste manda no tempo.
- O **TTL** guarda o vencimento junto do valor e confere no `get`.
```

```notes
6 = "Use nanoTime: é monotônico. currentTimeMillis pula quando o NTP (Network Time Protocol, Protocolo de Tempo de Rede) ajusta o relógio."
7 = "TTL (Time To Live, Tempo de Vida). Varra de vez em quando: chave nunca lida ocuparia memória para sempre."
```

```panel
kind = "flow"
title = "Um pedido no balde"
steps = [
  "Pedido chega",
  "Repor: tempo × taxa, teto na capacidade",
  "Tem ficha?",
  "Sim: gasta uma",
  "Não",
]
```

## Balde.java

```java
import java.util.concurrent.atomic.AtomicLong;
import java.util.function.LongSupplier;

public class Balde {
    final long cap; final double porNano;
    final LongSupplier relogio; // injetado
    double fichas; long ultima;

    Balde(long cap, double porSeg, LongSupplier r) {
        this.cap = cap; porNano = porSeg / 1e9;
        relogio = r; fichas = cap;
        ultima = r.getAsLong();
    }

    synchronized boolean tenta() { // repõe e gasta
        long agora = relogio.getAsLong();
        fichas = Math.min(cap,
            fichas + (agora - ultima) * porNano);
        ultima = agora;
        if (fichas < 1) return false;
        fichas--;
        return true;
    }

    String pedidos(int n) { // P = passou, x = 429
        var sb = new StringBuilder();
        for (int i = 0; i < n; i++)
            sb.append(tenta() ? 'P' : 'x');
        return sb.toString();
    }

    public static void main(String[] args) {
        var t = new AtomicLong(0); // relógio falso
        var b = new Balde(5, 2.0, t::get);
        System.out.println("t=0s    " + b.pedidos(7));
        t.addAndGet(500_000_000L);       // +0,5 s
        System.out.println("t=0,5s  " + b.pedidos(2));
        t.addAndGet(60_000_000_000L);    // +60 s
        System.out.println("t=60,5s " + b.pedidos(7));
    }
}
```

```output
t=0s    PPPPPxx
t=0,5s  Px
t=60,5s PPPPPxx
```

```notes
15 = "Repor e gastar juntos: senão duas threads gastam a mesma ficha."
17 = "A capacidade é o teto: 60 s parado não vale mais que 5."
33 = "Relógio falso: avançar é somar nanos."
```

```panel
kind = "table"
title = "Em produção use"
header = ["Caso", "Use"]
rows = [
  ["1 processo", "Resilience4j RateLimiter"],
  ["Vários processos", "Gateway ou Redis"],
  ["Por cliente", "Um balde por chave em mapa concorrente, expirando ociosos"],
  ["TTL", "Caffeine `expireAfterWrite` ou Redis `EX`"],
]
```

## incidente-relogio.log

{{quiz:c3-incident-1}}

# Esperar sem gastar CPU: a fila bloqueante

- Um lock e duas condições: quem põe espera em naoCheia, quem tira espera em naoVazia, e o await solta o lock enquanto dorme.
- A condição vai num while, porque acordar não garante a condição: outra thread pode chegar antes e há despertar espúrio.
- unlock no finally; e se quem põe é uma requisição web, offer com prazo e 429 em vez de bloquear.

## ideia.md

```md
# Um lock, duas salas de espera
Padaria com balcão de 2 bandejas: a porta é o lock, e o banco "esperando vaga" é a Condition.
- `await()` solta o lock e dorme sem gastar **CPU** (Central Processing Unit, Unidade Central de Processamento).
- Ao acordar, a thread readquire o lock antes de seguir.
- Confira a condição num **while**, nunca num `if`.
- `unlock` sempre no `finally`.
- Duas condições: o `signal` acorda só o lado que pode andar.
```

```panel
kind = "flow"
title = "Outra thread fura a fila"
caption = "Com if, C1 tiraria de uma fila vazia: tamanho −1."
steps = [
  "C1: await em naoVazia",
  "P1: põe A e dá signal",
  "C2: pega o lock primeiro e tira A",
  "C1: readquire e confere no while",
]
```

## FilaLimitada.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.concurrent.locks.*;

public class FilaLimitada<E> {
    final Object[] itens;
    int cabeca, cauda, tamanho; // buffer circular
    final ReentrantLock lock = new ReentrantLock();
    final Condition naoCheia = lock.newCondition();
    final Condition naoVazia = lock.newCondition();

    FilaLimitada(int cap) { itens = new Object[cap]; }

    void put(E e) throws InterruptedException {
        lock.lockInterruptibly();
        try {
            while (tamanho == itens.length)
                naoCheia.await();
            itens[cauda] = e;
            cauda = (cauda + 1) % itens.length;
            tamanho++;
            naoVazia.signal();
        } finally {
            lock.unlock();
        }
    }

    @SuppressWarnings("unchecked")
    E take() throws InterruptedException {
        lock.lockInterruptibly();
        try {
            while (tamanho == 0)
                naoVazia.await();
            E e = (E) itens[cabeca];
            itens[cabeca] = null;
            cabeca = (cabeca + 1) % itens.length;
            tamanho--;
            naoCheia.signal();
            return e;
        } finally {
            lock.unlock();
        }
    }

    int size() {
        lock.lock();
        try { return tamanho; }
        finally { lock.unlock(); }
    }

    public static void main(String[] a) throws Exception {
        var f = new FilaLimitada<Integer>(3);
        f.put(1); f.put(2); f.take();
        f.put(3); f.put(4);
        System.out.println("fifo: "
            + List.of(f.take(), f.take(), f.take()));

        var cheia = new FilaLimitada<String>(1);
        cheia.put("a");
        var prod = Thread.ofPlatform().start(() -> {
            try { cheia.put("b"); }
            catch (InterruptedException e) { }
        });
        while (prod.getState() != Thread.State.WAITING)
            Thread.onSpinWait();
        System.out.println(
            "produtor: " + prod.getState());
        cheia.take();
        prod.join();

        var q = new FilaLimitada<Integer>(8);
        var soma = new AtomicLong();
        var maior = new AtomicInteger();
        try (var pool = Executors.newFixedThreadPool(8)) {
            for (int p = 0; p < 4; p++)
                pool.submit(() -> {
                    for (int i = 1; i <= 10_000; i++) {
                        q.put(i);
                        maior.accumulateAndGet(
                            q.size(), Math::max);
                    }
                    return null;
                });
            for (int c = 0; c < 4; c++)
                pool.submit(() -> {
                    for (int i = 0; i < 10_000; i++)
                        soma.addAndGet(q.take());
                    return null;
                });
        }
        long esperado = 4L * 10_000 * 10_001 / 2;
        System.out.println("soma confere = "
            + (soma.get() == esperado)
            + ", maior tamanho visto <= 8: "
            + (maior.get() <= 8));

        var vazia = new FilaLimitada<Integer>(1);
        var saiu = new AtomicReference<String>("pegou");
        var cons = Thread.ofPlatform().start(() -> {
            try { vazia.take(); }
            catch (InterruptedException e) {
                saiu.set("interrompido");
            }
        });
        while (cons.getState() != Thread.State.WAITING)
            Thread.onSpinWait();
        cons.interrupt();
        cons.join();
        System.out.println("take: " + saiu.get());
    }
}
```

```output
fifo: [2, 3, 4]
produtor: WAITING
soma confere = true, maior tamanho visto <= 8: true
take: interrompido
```

```notes
18 = "Acordar não garante vaga: outra thread pode ter furado a fila."
19 = "O offer com prazo usa awaitNanos, que devolve o tempo restante."
23 = "Um item novo: basta acordar UM consumidor."
24 = "Sem o finally, uma exceção deixaria o lock preso."
36 = "Não segura referência: deixa o GC (Garbage Collector, Coletor de Lixo) coletar."
```

```panel
kind = "list"
title = "Em produção"
items = [
  "Isto é o ArrayBlockingQueue do Java: use o dele.",
  "Fila ilimitada só adia o OutOfMemoryError.",
  "Quem põe é thread de requisição? Bloquear prende o pool do servidor: recuse cedo.",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

# Prazo que solta a thread

- Fan-out vai num executor próprio, nunca no commonPool, com completeOnTimeout por chamada e no total, e Optional.empty() como reserva.
- O timeout completa o futuro, mas a thread continua presa na chamada lenta.
- Para soltá-la, cancelo a tarefa com cancel(true) e configuro o read timeout do cliente HTTP.

## ideia.md

```md
# O prazo do futuro não é o prazo da thread
- Fan-out ("chame três serviços e junte") vai num executor **próprio e limitado**, não no commonPool.
- `completeOnTimeout` com `Optional.empty()` de reserva: um fornecedor lento não derruba a resposta.
- O timeout completa o **futuro**, não a **thread**: ela segue presa na chamada lenta.
- Solte com `cancel(true)` e dê ao cliente HTTP o próprio read timeout.
```

```notes
2 = "supplyAsync sem executor roda no commonPool, dividido pela aplicação inteira: chamada bloqueante ali prende todos."
```

```panel
kind = "table"
title = "Quem para o quê"
header = ["Mecanismo", "O que para"]
rows = [
  ["completeOnTimeout", "O futuro"],
  ["Future.cancel(true)", "Interrompe a thread, se a chamada responde a interrupção"],
  ["Read timeout do cliente", "A chamada de rede"],
]
```

## incidente-cotacao.log

{{quiz:c5-incident-1}}

## Cotacao.java

```java
import java.time.Duration;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

public class Cotacao {
    record Preco(String quem, int centavos) {}
    interface Fornecedor {
        Preco cotar() throws Exception;
    }

    static final AtomicInteger interrompidas =
        new AtomicInteger();

    static Fornecedor sim(String q, int c, long ms,
            boolean falha) {
        return () -> {
            try { Thread.sleep(ms); }
            catch (InterruptedException e) {
                interrompidas.incrementAndGet();
                throw e;
            }
            if (falha) throw new Exception("503");
            return new Preco(q, c);
        };
    }

    static CompletableFuture<Optional<Preco>> chamar(
            ExecutorService io, Fornecedor f) {
        var r = new CompletableFuture<Optional<Preco>>();
        Future<?> tarefa = io.submit(() -> {
            try { r.complete(Optional.of(f.cotar())); }
            catch (Exception e) {
                r.complete(Optional.empty());
            }
        });
        r.completeOnTimeout(Optional.empty(), 300,
            TimeUnit.MILLISECONDS);
        r.whenComplete((v, e) -> tarefa.cancel(true));
        return r;
    }

    static Optional<Preco> melhor(ExecutorService io,
            List<Fornecedor> fs) {
        var futuros = fs.stream()
            .map(f -> chamar(io, f)).toList();
        return CompletableFuture
            .allOf(futuros
                .toArray(CompletableFuture[]::new))
            .completeOnTimeout(null, 2, TimeUnit.SECONDS)
            .thenApply(v -> futuros.stream()
                .map(CompletableFuture::join)
                .flatMap(Optional::stream)
                .min(Comparator
                    .comparingInt(Preco::centavos)))
            .join();
    }

    public static void main(String[] a) throws Exception {
        long antes;
        try (var io = Executors.newFixedThreadPool(8)) {
            var r = melhor(io, List.of(
                sim("Rapidex", 2590, 80, false),
                sim("Barateiro", 1990, 5_000, false),
                sim("Instavel", 1500, 50, true)));
            System.out.println("melhor: "
                + r.get().quem());
            while (interrompidas.get() < 1)
                Thread.sleep(10);
            System.out.println("lentas interrompidas: "
                + interrompidas.get());
            antes = System.nanoTime();
        }
        long ms = (System.nanoTime() - antes) / 1_000_000;
        System.out.println("close() sem esperar a"
            + " lenta: " + (ms < 1000));
    }
}
```

```output
melhor: Rapidex
lentas interrompidas: 1
close() sem esperar a lenta: true
```

```notes
37 = "Passou de 300 ms: o futuro vira vazio."
39 = "Já terminou: nada. Ainda rodando: interrompe."
56 = "Nunca lança: tudo foi completado com valor."
61 = "Executor próprio e limitado: a chamada lenta não prende o resto da aplicação."
```

# Mais fundo: o que o entrevistador cava

- Num LRU o read-write lock não ajuda, porque o get também escreve; striping vira LRU aproximado e o Caffeine adia a ordem com buffers.
- Contra stampede, guardo o futuro da carga com computeIfAbsent: uma ida ao banco por chave.
- Com várias instâncias, o balde vai para o Redis com script Lua ou para o gateway, senão o limite se multiplica pelos pods.

## lru-concorrente.md

```md
# Deixar o LRU thread-safe
- **Lock único**: correto, mas serializa tudo.
- **ReadWriteLock** não ajuda: o `get` escreve, então vira lock de escrita sempre.
- **Striping** (um LRU por fatia do hash) reduz a disputa, mas só aproxima o LRU global.
- **Caffeine** registra as leituras num buffer concorrente e aplica a ordem depois, em lote (W-TinyLFU, não LRU puro).
```

```notes
3 = "A documentação do LinkedHashMap chama o get em ordem de acesso de modificação estrutural."
```

```panel
kind = "table"
title = "Opção x Custo"
header = ["Opção", "Custo"]
rows = [
  ["Lock único", "Simples; todas as threads esperam"],
  ["Read-write lock", "Sem ganho: o get também escreve"],
  ["Striping", "Menos disputa; LRU aproximado por fatia"],
  ["Caffeine", "Mais complexo; é o que se usa em produção"],
]
```

## incidente-replicas.log

{{quiz:c6-incident-1}}

## SingleFlight.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.function.*;

public class SingleFlight {
    static final AtomicInteger idas = new AtomicInteger();
    static final ExecutorService io =
        Executors.newFixedThreadPool(4);
    static final Map<String, CompletableFuture<String>>
        emVoo = new ConcurrentHashMap<>();

    static String carregar(String id) { // banco lento
        idas.incrementAndGet();
        try { Thread.sleep(100); }
        catch (InterruptedException e) { }
        return "cliente-" + id;
    }

    static CompletableFuture<String> buscar(String id) {
        return emVoo.computeIfAbsent(id, k ->
            CompletableFuture.supplyAsync(
                () -> carregar(k), io));
    }

    static final CyclicBarrier checked =
        new CyclicBarrier(50);

    static CompletableFuture<String> ingenuo(String id) {
        var f = emVoo.get(id); // checa...
        try { checked.await(); } // todas checam antes de qualquer uma agir (força a sobreposição)
        catch (Exception e) { throw new RuntimeException(e); }
        if (f == null) {
            f = CompletableFuture.supplyAsync(
                () -> carregar(id), io);
            emVoo.put(id, f); // ...e age depois
        }
        return f;
    }

    static int rodar(Function<String,
            CompletableFuture<String>> busca)
            throws Exception {
        idas.set(0);
        emVoo.clear();
        var largada = new CountDownLatch(1);
        var ts = new ArrayList<Thread>();
        for (int i = 0; i < 50; i++)
            ts.add(Thread.ofPlatform().start(() -> {
                try { largada.await(); }
                catch (InterruptedException e) { }
                busca.apply("42").join();
            }));
        largada.countDown();
        for (var t : ts) t.join();
        return idas.get();
    }

    public static void main(String[] a) throws Exception {
        System.out.println("pedidos: 50, idas ao banco: "
            + rodar(SingleFlight::buscar));
        System.out.println("get-depois-put, idas: "
            + (rodar(SingleFlight::ingenuo) > 1
                ? "mais de 1" : "1"));
        io.shutdown();
    }
}
```

```output
pedidos: 50, idas ao banco: 1
get-depois-put, idas: mais de 1
```

```notes
21 = "Atômico por chave: só a 1ª thread cria o futuro."
52 = "Todas esperam o mesmo futuro: join devolve o mesmo valor."
```

```panel
kind = "list"
title = "Regras de bolso"
items = [
  "Jitter: some um valor aleatório ao TTL para espalhar vencimentos.",
  "nanoTime pode ser negativo: compare a - b > 0, nunca a > b.",
  "Lei de Little, L = λ × W: fila de 1.000 com consumidor de 200 itens/s faz o último esperar ~5 s.",
]
```
