+++
title = "Estruturas concorrentes por dentro"
npc = "Relojoeira Cássia Compara"
hello = [
  "Neste andar, oito aprendizes escrevem no mesmo placar ao mesmo tempo.",
  "Sem regra, um feitiço apaga o outro. Venha ver como isso acontece.",
]
after = "Compare antes de gravar. E, quando a fila apertar, dê uma folha a cada aprendiz."

[techniques.cas-loop]
name = "Laço de CAS"
desc = "Lê, tenta compareAndSet e, se outra thread gravou antes, relê e tenta de novo, sem bloquear ninguém."

[techniques.long-adder]
name = "Células do LongAdder"
desc = "Contador muito disputado soma em células por thread e junta tudo só na leitura; para ID exato, AtomicLong."

[techniques.atomic-merge]
name = "Uma chamada só no mapa"
desc = "Verificar e gravar no ConcurrentHashMap vai numa chamada atômica (merge, computeIfAbsent), nunca containsKey e depois put."
+++

# count++ perde atualizações

- count++ são três passos, ler, somar e gravar: duas threads leem o mesmo valor e uma gravação apaga a outra.
- Controller e service do Spring são singletons: todo campo mutável é disputado por todas as threads de requisição.
- Atomicidade e visibilidade são dois problemas; volatile resolve só a visibilidade, então não salva o count++.

## ideia.md

```md
# count++ perde atualizações
Um placar com três porteiros. Dois olham juntos: "42". Cada um anota "43". Uma pessoa some da conta.
`count++` é isso: **ler, somar, gravar**. Três passos, e outra thread cabe entre eles.
Controller e service do Spring são **singletons**: um campo mutável é disputado por todas as threads de requisição.
São dois problemas: **atomicidade** (os três passos como um só) e **visibilidade** (enxergar o que a outra thread gravou).
`volatile` resolve só a visibilidade. O count++ continua perdendo incrementos.
```

```notes
5 = "Para a atomicidade, o Java tem `AtomicLong` e `LongAdder`: o incremento vira uma operação só. Os próximos capítulos mostram como."
6 = "Toda leitura vê a última escrita, mas ler-somar-gravar segue em três passos."
```

```panel
kind = "list"
title = "Estado perigoso em singleton"
caption = "O sintoma é um dado que some. Só aparece com carga, nunca no teste local com uma thread."
items = [
  "`private long contador` com `contador++`",
  "`HashMap` num campo",
  "`SimpleDateFormat` num campo",
]
```

## Placar.java

```java
public class Placar {
    public static void main(String[] a) {
        // count++ é ler, somar, gravar
        long placar = 42;
        long t1 = placar; // t1 lê 42
        long t2 = placar; // t2 lê 42
        placar = t1 + 1;  // t1 grava 43
        placar = t2 + 1;  // t2 grava 43
        System.out.println("sem proteção: " + placar);
        System.out.println("esperado:     44");
    }
}
```

```output
sem proteção: 43
esperado:     44
```

```notes
8 = "Gravou por cima: o incremento de t1 sumiu."
```

## incidente-contador.log

{{quiz:c1-incident-1}}

# Lock ou CAS

- Lock (synchronized) põe as threads em fila: correto, mas quem espera fica parado.
- CAS grava só se o valor ainda for o que eu li; é uma instrução do processador, e o incrementAndGet é um laço de CAS.
- CAS que falha não grava nada: a thread relê e tenta de novo. Ninguém bloqueia, mas sob muita disputa as tentativas se repetem.

## ideia.md

```md
# Lock ou CAS
**Lock** (`synchronized`): só quem segura a caneta escreve. Correto, mas os outros ficam parados na fila.
**CAS** (Compare-And-Swap, Comparar e Trocar; em Java, `compareAndSet`): "estava 42, vou pôr 43". Se mudou, releio.
É uma instrução da **CPU** (Central Processing Unit, Unidade Central de Processamento): compara e troca de uma vez.
`AtomicLong.incrementAndGet()` é um laço de CAS: lê, tenta gravar valor + 1, repete se falhar.
Sem bloqueio nem troca de contexto: com pouca disputa, bem mais rápido que um lock.
```

```notes
4 = "No x86 é LOCK CMPXCHG: compara e troca na memória num passo só."
```

```panel
kind = "flow"
title = "O laço do incrementAndGet"
steps = [
  "ler o valor",
  "CAS(lido, lido + 1)",
  "falhou",
  "deu certo",
]
```

## Cas.java

```java
import java.util.concurrent.atomic.AtomicLong;

public class Cas {
    static void p(Object o) { System.out.println(o); }

    public static void main(String[] a) {
        // CAS: grava só se ainda for o lido
        var at = new AtomicLong(42);
        long l1 = at.get(), l2 = at.get();
        p("t1: " + at.compareAndSet(l1, l1 + 1));
        p("t2: " + at.compareAndSet(l2, l2 + 1));
        l2 = at.get(); // relê e tenta de novo
        p("t2: " + at.compareAndSet(l2, l2 + 1));
        p("com CAS: " + at.get());
    }
}
```

```output
t1: true
t2: false
t2: true
com CAS: 44
```

```notes
11 = "false: o valor já é 43, não o 42 que t2 leu. Nada foi gravado."
12 = "É exatamente o que o incrementAndGet faz por dentro, em laço."
```

# AtomicLong ou LongAdder

- Com muitos núcleos no mesmo AtomicLong, a linha de cache quica entre eles e a maioria dos CAS falha: o custo é a coerência de cache, não a soma.
- LongAdder dá uma célula para cada thread em disputa e soma só na leitura; sum() não é um retrato atômico.
- Métrica muito escrita e pouco lida: LongAdder. ID único ou valor exato agora: AtomicLong ou sequência do banco.

## ideia.md

```md
# Quando o AtomicLong engasga
O cache de cada núcleo guarda a memória em blocos de 64 bytes: a **linha de cache**.
Para escrever, o núcleo precisa ser dono exclusivo da linha, e invalida a cópia dos outros.
Todo CAS, mesmo o que falha, pede a linha. Com muitos núcleos, ela quica entre eles e a maioria dos CAS falha.
**LongAdder**: começa num campo `base`; ao detectar disputa, cria **células** e cada thread soma na sua.
`sum()` percorre as células: barato, mas não é um retrato atômico enquanto há escritas.
```

```notes
5 = "Cada célula tem padding para não dividir linha com a vizinha: é a defesa contra o false sharing."
```

```panel
kind = "bars"
title = "8 threads × 1 milhão, máquina de 2 núcleos"
caption = "Sem proteção levou 78 ms e perdeu 3,8 milhões. Com 64 núcleos, a distância AtomicLong x LongAdder cresce muito. O Micrometer usa adders."
unit = "ms"
items = [
  { label = "synchronized", value = 478.0, color = "erro" },
  { label = "AtomicLong", value = 101.0, color = "num" },
  { label = "LongAdder", value = 92.0, color = "ok" },
]
```

## Contagem.java

```java
import java.util.Set;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

public class Contagem {
    static void p(Object o) { System.out.println(o); }

    public static void main(String[] a) {
        var soma = new LongAdder();  // métrica
        var seq = new AtomicLong();  // gerador de ID
        Set<Long> ids = ConcurrentHashMap.newKeySet();
        try (var ex = Executors
                .newFixedThreadPool(4)) {
            for (int i = 0; i < 4; i++)
                ex.submit(() -> {
                    for (int j = 0; j < 1000; j++) {
                        soma.increment();
                        ids.add(seq.incrementAndGet());
                    }
                });
        } // close() espera as 4 threads
        p("LongAdder: " + soma.sum() + " de 4000");
        p("IDs distintos: " + ids.size() + " de 4000");
    }
}
```

```output
LongAdder: 4000 de 4000
IDs distintos: 4000 de 4000
```

```notes
17 = "increment() devolve void: o LongAdder não tem como entregar um número único para cada chamada."
```

```panel
kind = "table"
title = "Qual contador"
header = ["Precisa de", "Use"]
rows = [
  ["métrica muito escrita, lida a cada coleta", "`LongAdder`"],
  ["próximo ID (Identifier, Identificador) único", "`AtomicLong.incrementAndGet()` ou sequência do banco"],
]
```

## incidente-ids.log

{{quiz:c3-incident-1}}

# ConcurrentHashMap: travar a gaveta

- Hashtable e synchronizedMap travam o mapa inteiro; o ConcurrentHashMap trava só a gaveta mexida e lê sem lock.
- Gaveta vazia recebe o 1º nó por CAS; gaveta ocupada faz synchronized só no 1º nó dela.
- Verificar e gravar vai numa chamada só (merge, computeIfAbsent, putIfAbsent): containsKey e depois put tem a mesma corrida do count++.

## ideia.md

```md
# Travar a gaveta, não a sala
Um arquivo de aço com gavetas. O `Hashtable` tranca a sala: um funcionário por vez, mesmo em gavetas diferentes.
O **ConcurrentHashMap** (Java 8 em diante) é um array de gavetas (bins), como o HashMap.
Gaveta vazia: o 1º nó entra por **CAS**, sem lock. Gaveta ocupada: `synchronized` só no 1º nó dela.
`get` não trava: os campos são `volatile` e enxergam a última escrita publicada.
Verificar e gravar vai **numa chamada só**: `merge`, `computeIfAbsent`, `putIfAbsent`.
`size()` é uma estimativa enquanto há escritas.
```

```notes
3 = "No redimensionamento, as threads que fazem put ajudam a transferir as gavetas."
6 = "A função do computeIfAbsent roda com a gaveta travada: curta, e sem mexer no próprio mapa."
```

```panel
kind = "table"
title = "Um lock para tudo ou um por gaveta"
header = ["", "Hashtable, synchronizedMap", "ConcurrentHashMap"]
rows = [
  ["escrita em gavetas diferentes", "uma por vez", "em paralelo"],
  ["leitura", "espera o lock", "sem lock"],
  ["gaveta vazia", "trava o mapa", "CAS, sem lock"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## UmaBusca.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.LongAdder;

public class UmaBusca {
    static final LongAdder buscas = new LongAdder();

    static long buscar(String moeda) {
        buscas.increment();
        dormir(50); // API lenta
        return 545;
    }

    public static void main(String[] a)
            throws Exception {
        var cache =
            new ConcurrentHashMap<String, Long>();
        emParalelo(() -> cache
            .computeIfAbsent("EUR", UmaBusca::buscar));
        System.out.println("buscas na API: "
            + buscas.sum() + " de 8 pedidos");

        var cont =
            new ConcurrentHashMap<Integer, Integer>();
        emParalelo(() -> {
            for (int i = 0; i < 100_000; i++)
                cont.merge(i % 1_000, 1, Integer::sum);
        });
        int total = cont.values().stream()
            .mapToInt(Integer::intValue).sum();
        System.out.printf(Locale.of("pt", "BR"),
            "merge: %,d de 800.000%n", total);
    }

    // 8 threads largam juntas, como na página
    static void emParalelo(Runnable r)
            throws InterruptedException {
        var largada = new CountDownLatch(1);
        var ts = new ArrayList<Thread>();
        for (int i = 0; i < 8; i++) {
            ts.add(Thread.ofPlatform().start(() -> {
                try { largada.await(); }
                catch (InterruptedException e) {}
                r.run();
            }));
        }
        largada.countDown();
        for (Thread t : ts) t.join();
    }

    static void dormir(int ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) {}
    }
}
```

```output
buscas na API: 1 de 8 pedidos
merge: 800.000 de 800.000
```

```notes
19 = "Atômico por chave: as outras 7 threads esperam a 1ª carga e recebem o mesmo valor."
27 = "8 threads × 100.000 em 1.000 chaves: nenhuma contagem se perde."
```

# Mais fundo: o que o entrevistador cava

- A função do computeIfAbsent segura a gaveta: carga lenta trava outras chaves; a saída é um CompletableFuture por chave ou o AsyncCache do Caffeine.
- ConcurrentHashMap como cache não remove nada: precisa de limite de tamanho e expiração, que ele não tem.
- CAS confere o valor, não a história: no ABA o valor volta a ser A e o CAS passa; a correção é um carimbo de versão (AtomicStampedReference).

## incidente-cotacao.log

{{quiz:c5-incident-1}}

## aba.md

```md
# ABA: o CAS confere o valor, não a história
T1 lê **A**. T2 troca A por B e depois B por A. O CAS de T1 vê A e passa.
Num contador é inofensivo: 5 é 5.
Numa pilha lock-free com nós reaproveitados, "o topo ainda é X" não garante o mesmo próximo: o CAS corrompe a pilha.
Correção: um **carimbo de versão** que só cresce. `AtomicStampedReference` faz o CAS na referência e no int juntos.
História que soa sênior: o ConcurrentHashMap nem sempre foi por gaveta.
```

```notes
6 = "No Java 7 tinha 16 segmentos fixos com ReentrantLock (concurrencyLevel); o Java 8 trocou por CAS e lock por gaveta."
```

```panel
kind = "table"
title = "Escolha a estrutura"
header = ["Precisa de", "Use"]
rows = [
  ["mapa ordenado compartilhado", "`ConcurrentSkipListMap`"],
  ["lista muito lida, pouco mudada", "`CopyOnWriteArrayList`"],
  ["mapa compartilhado", "`ConcurrentHashMap`, nunca `Hashtable`"],
]
```
