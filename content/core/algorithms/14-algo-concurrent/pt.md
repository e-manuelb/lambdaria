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

```rust name=placar.rs
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

fn main() {
    // count++ e ler, somar, gravar
    let placar = AtomicU64::new(42);
    let t1 = placar.load(SeqCst); // t1 le 42
    let t2 = placar.load(SeqCst); // t2 le 42
    placar.store(t1 + 1, SeqCst); // t1 grava 43
    placar.store(t2 + 1, SeqCst); // t2 grava 43
    println!("sem protecao: {}", placar.load(SeqCst));
    println!("esperado:     44");
}
```

```output
sem protecao: 43
esperado:     44
```

```notes
9 = "Gravou por cima: o incremento de t1 sumiu. Cada chamada é atômica; o par ler-e-gravar, não."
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

# Mutex ou atômico {track=rust}

- Um lock (Mutex) enfileira as threads: correto, mas quem espera fica parado. O dado mora dentro do Mutex, e você só chega a ele pelo guard.
- O CAS só grava se o valor ainda for o que li: compare_exchange devolve Ok(valor antigo) ou Err(valor encontrado). fetch_add faz uma soma simples num passo só.
- Um CAS que falha não grava nada: o laço pega o valor do Err e tenta de novo. Ninguém bloqueia, mas, com muita disputa, as tentativas se acumulam.

## ideia.md

```md
# Lock ou CAS
**Lock** (`Mutex`): só quem segura o guard grava. Correto, mas os outros ficam parados na fila.
**CAS** (Compare-And-Swap; em Rust, `compare_exchange`): "era 42, vou pôr 43". Se mudou, você recebe um `Err` com o valor encontrado.
É uma instrução da **CPU** (Central Processing Unit): comparar e trocar de uma vez.
`fetch_add` já é um passo atômico. O laço de CAS serve para atualizações que não são soma, como "troque se for maior".
Sem bloqueio e sem troca de contexto: com pouca disputa, bem mais rápido que um lock.
```

```notes
2 = "O Err devolve o valor que ganhou de você, então a nova tentativa não precisa de outra leitura."
3 = "No x86 é a LOCK CMPXCHG: comparar e trocar na memória num passo só."
```

```panel
kind = "flow"
title = "O laço do compare_exchange"
steps = [
  "ler o valor",
  "compare_exchange(lido, lido + 1)",
  "Err(achado): ler de novo a partir dele",
  "Ok: pronto",
]
```

## laco_cas.rs

```rust
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::thread;

fn main() {
    // CAS: grava so se ainda for o que foi lido
    let at = AtomicU64::new(42);
    let (l1, mut l2) = (at.load(SeqCst), at.load(SeqCst));
    println!("t1: {:?}", at.compare_exchange(l1, l1 + 1, SeqCst, SeqCst));
    println!("t2: {:?}", at.compare_exchange(l2, l2 + 1, SeqCst, SeqCst));
    l2 = at.load(SeqCst); // le de novo e tenta outra vez
    println!("t2: {:?}", at.compare_exchange(l2, l2 + 1, SeqCst, SeqCst));
    println!("com CAS: {}", at.load(SeqCst));

    // 4 threads somam 1000 vezes: laco de CAS contra Mutex
    let total = AtomicU64::new(0);
    let trava = Mutex::new(0u64);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1000 {
                    let mut visto = total.load(SeqCst);
                    while let Err(agora) =
                        total.compare_exchange_weak(visto, visto + 1, SeqCst, SeqCst)
                    {
                        visto = agora; // alguem gravou antes, tenta de novo
                    }
                    *trava.lock().unwrap() += 1;
                }
            });
        }
    }); // o scope espera as 4 threads
    println!("laco de CAS: {} de 4000", total.load(SeqCst));
    println!("Mutex: {} de 4000", trava.lock().unwrap());
}
```

```output
t1: Ok(42)
t2: Err(43)
t2: Ok(43)
com CAS: 44
laco de CAS: 4000 de 4000
Mutex: 4000 de 4000
```

```notes
10 = "Err(43): o valor já é 43, não o 42 que t2 leu. Nada foi gravado."
26 = "O Err traz o valor atual: não precisa de nova leitura. A versão weak pode falhar mesmo com valor igual; dentro de um laço isso é inofensivo."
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

# AtomicU64 ou células por thread {track=rust}

- Com muitos núcleos no mesmo AtomicU64, a linha de cache quica entre eles e a maioria das tentativas espera: o custo é a coerência de cache, não a soma.
- A std não tem LongAdder: você monta um, com um vetor de células alinhadas à linha de cache, uma por thread, somadas só na leitura. A soma não é um instantâneo atômico.
- Métrica muito escrita e pouco lida: células. ID único ou valor exato agora: um AtomicU64 só com fetch_add, ou uma sequence do banco.

## ideia.md

```md
# Quando o AtomicU64 engasga
O cache de cada núcleo guarda a memória em blocos de 64 bytes: a **linha de cache**.
Para escrever, o núcleo precisa ser dono exclusivo da linha, e isso invalida a cópia dos outros.
Todo `fetch_add` pede a linha. Com muitos núcleos, ela quica entre eles.
**Células**: um vetor com um `AtomicU64` por thread, cada um alinhado a 64 bytes com `#[repr(align(64))]`.
Cada thread soma na sua célula. A leitura percorre as células: barata, mas não é um instantâneo atômico enquanto há escrita.
```

```notes
5 = "Sem o alinhamento, células vizinhas dividiriam uma linha e as threads brigariam por ela de novo: falso compartilhamento."
```

```panel
kind = "table"
title = "Qual contador"
header = ["Necessidade", "Use"]
rows = [
  ["métrica muito escrita, lida a cada coleta", "células alinhadas por thread, somadas na leitura"],
  ["próximo ID (Identificador) único", "`AtomicU64::fetch_add` ou uma sequence do banco"],
]
```

## contadores.rs

```rust
use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::thread;

// cada celula na sua propria linha de cache
#[repr(align(64))]
struct Alinhada(AtomicU64);

fn main() {
    let celulas: Vec<Alinhada> = (0..4).map(|_| Alinhada(AtomicU64::new(0))).collect(); // metrica
    let seq = AtomicU64::new(0); // gerador de IDs
    let ids = Mutex::new(HashSet::new());
    thread::scope(|s| {
        for t in 0..4 {
            let (celulas, seq, ids) = (&celulas, &seq, &ids);
            s.spawn(move || {
                for _ in 0..1000 {
                    celulas[t].0.fetch_add(1, Relaxed);
                    let id = seq.fetch_add(1, Relaxed) + 1;
                    ids.lock().unwrap().insert(id);
                }
            });
        }
    }); // o scope espera as 4 threads
    let total: u64 = celulas.iter().map(|c| c.0.load(Relaxed)).sum();
    println!("Celulas: {total} de 4000");
    println!("IDs distintos: {} de 4000", ids.lock().unwrap().len());
}
```

```output
Celulas: 4000 de 4000
IDs distintos: 4000 de 4000
```

```notes
20 = "fetch_add devolve o valor de antes da soma: cada chamador recebe um número diferente. Uma célula não consegue entregar isso."
26 = "Exata aqui porque as threads já terminaram. Durante a escrita, não seria."
```

## incidente-ids.log

{{quiz:c3-incident-2}}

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

# Mapa compartilhado entre threads {track=rust}

- A std não tem mapa concorrente: a resposta simples é um Mutex<HashMap> (ou RwLock), um lock para o mapa todo.
- Fatias: um Vec de Mutex<HashMap>, e o hash da chave escolhe a fatia. Escritas em fatias diferentes correm em paralelo.
- Verificar e gravar vão num passo só, com o lock mantido (entry num guard que você segura): travar, checar, travar de novo e inserir tem a mesma corrida do count++.

## ideia.md

```md
# Um lock, ou um por fatia
Um arquivo de aço com gavetas. Um `Mutex<HashMap>` tranca a sala: um funcionário por vez, mesmo em gavetas diferentes.
A std não tem mapa concorrente: use um `Mutex<HashMap>`, ou um `RwLock` quando a leitura domina.
**Fatias**: um `Vec` de `Mutex<HashMap>`, e o hash da chave escolhe a gaveta. Gavetas diferentes, em paralelo.
A mesma chave precisa escolher sempre a mesma fatia, ou o dado dela se divide em dois.
Verificar e gravar vão num **passo travado só**: `entry` num guard que você mantém, nunca `contains_key` e depois `insert` em dois `lock()`.
```

```notes
2 = "Um RwLock deixa os leitores entrarem juntos, mas um escritor ainda pega o mapa inteiro."
5 = "O guard segura o lock até ser descartado: mantenha-o só o tempo da checagem e da escrita."
```

```panel
kind = "table"
title = "Um lock para tudo ou um por fatia"
header = ["", "Mutex<HashMap>", "Em fatias"]
rows = [
  ["escrita em chaves diferentes", "uma por vez", "em paralelo, se em fatias distintas"],
  ["leitura", "espera o lock", "espera só o lock da sua fatia"],
]
```

## armadilha.rs

{{quiz:c4-trap-2}}

## uma_busca.rs

```rust
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::thread;
use std::time::Duration;

static BUSCAS: AtomicU64 = AtomicU64::new(0);

fn buscar(_moeda: &str) -> u64 {
    BUSCAS.fetch_add(1, SeqCst);
    thread::sleep(Duration::from_millis(50)); // API lenta
    545
}

// 8 threads rodam o mesmo trabalho juntas
fn em_paralelo(trabalho: impl Fn() + Sync) {
    thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(&trabalho);
        }
    });
}

fn main() {
    let cache = Mutex::new(HashMap::new());
    em_paralelo(|| {
        let mut mapa = cache.lock().unwrap();
        mapa.entry("EUR").or_insert_with(|| buscar("EUR"));
    });
    println!("Buscas na API: {} de 8 pedidos", BUSCAS.load(SeqCst));

    // 8 fatias: a chave escolhe o lock
    let fatias: Vec<Mutex<HashMap<u32, u32>>> =
        (0..8).map(|_| Mutex::new(HashMap::new())).collect();
    em_paralelo(|| {
        for i in 0..100_000 {
            let chave = i % 1_000;
            let mut fatia = fatias[chave as usize % 8].lock().unwrap();
            *fatia.entry(chave).or_insert(0) += 1;
        }
    });
    let total: u32 = fatias
        .iter()
        .map(|f| f.lock().unwrap().values().sum::<u32>())
        .sum();
    println!("em fatias: {total} de 800000");
}
```

```output
Buscas na API: 1 de 8 pedidos
em fatias: 800000 de 800000
```

```notes
28 = "Atômico por chave: as outras 7 threads esperam o lock e encontram EUR já guardado."
46 = "8 threads x 100.000 sobre 1.000 chaves: nenhuma contagem se perde."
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

# Indo além: cargas lentas, caches e ABA {track=rust}

- Uma carga lenta dentro de entry().or_insert_with segura o lock do mapa: todas as outras chaves esperam. A saída é uma célula por chave (Arc<OnceLock<V>>) que carrega fora do lock do mapa.
- Um HashMap como cache não remove nada: precisa de limite de tamanho e de validade, que a std não tem (um crate como o moka traz os dois).
- O CAS confere o valor, não o histórico: no ABA o valor volta a A e o CAS passa; a saída é um carimbo de versão empacotado com o valor.

## incidente-cotacao.log

{{quiz:c5-incident-2}}

## aba.md

```md
# ABA: o CAS olha o valor, não o histórico
T1 lê **A**. T2 troca A por B e depois B de volta por A. O CAS de T1 vê A e passa.
Num contador é inofensivo: 5 é 5.
Numa pilha lock-free com nós reaproveitados, "o topo ainda é X" não garante o mesmo próximo nó: o CAS corrompe a pilha.
Saída: um **carimbo de versão** que só cresce, empacotado com o valor num `AtomicU64` (digamos 32 bits cada) e comparado junto. A std não tem referência com carimbo.
A saída segura de sempre é não fazer lock-free na mão: um `Mutex`, ou um crate testado.
```

```notes
4 = "O endereço de um nó liberado pode ser entregue a um nó novo: o CAS vê o mesmo endereço e passa."
5 = "O carimbo muda a cada escrita, então A, B, A deixa de parecer A."
```

```panel
kind = "table"
title = "Escolha a estrutura"
header = ["Necessidade", "Use"]
rows = [
  ["um mapa compartilhado", "`Mutex<HashMap>`, em fatias quando disputar"],
  ["um mapa ordenado compartilhado", "`Mutex<BTreeMap>`"],
  ["um valor calculado uma vez e lido por todos", "`OnceLock`"],
]
```
