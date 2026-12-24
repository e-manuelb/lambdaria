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
desc = "Lê, tenta gravar só se o valor não mudou e, se outra thread gravou antes, relê e tenta de novo, sem bloquear ninguém (em Java, compareAndSet)."

[techniques.long-adder]
name = "Células por thread"
desc = "Contador muito disputado soma em células separadas e junta tudo só na leitura (em Java, LongAdder); para ID exato, um contador único (AtomicLong)."

[techniques.atomic-merge]
name = "Uma chamada só no mapa"
desc = "Verificar e gravar num mapa compartilhado vai num passo só, nunca conferir e depois gravar em separado (em Java, ConcurrentHashMap com merge ou computeIfAbsent)."

[track_titles]
rust = "Estruturas concorrentes em Rust"
python = "Estruturas concorrentes em Python"
go = "Estruturas concorrentes em Go"
kotlin = "Estruturas concorrentes em Kotlin"
js-ts = "Estruturas concorrentes em JavaScript/TypeScript"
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

```python name=placar.py
# count++ é ler, somar, escrever
placar = 42
t1 = placar  # t1 lê 42
t2 = placar  # t2 lê 42
placar = t1 + 1  # t1 escreve 43
placar = t2 + 1  # t2 escreve 43
print("sem proteção:", placar)
print("esperado:     44")
```

```output
sem proteção: 43
esperado:     44
```

```notes
6 = "Escrito por cima: o incremento de t1 sumiu. A simulação mostra a ordem em que as threads podem cair."
```

```go name=placar.go
package main

import (
	"fmt"
	"sync/atomic"
)

func main() {
	// count++ é ler, somar, gravar
	var placar atomic.Int64
	placar.Store(42)
	t1 := placar.Load()  // t1 lê 42
	t2 := placar.Load()  // t2 lê 42
	placar.Store(t1 + 1) // t1 grava 43
	placar.Store(t2 + 1) // t2 grava 43
	fmt.Println("sem proteção:", placar.Load())
	fmt.Println("esperado:     44")
}
```

```output
sem proteção: 43
esperado:     44
```

```notes
15 = "O incremento de t1 sumiu: cada chamada é atômica, o par não."
```

```typescript name=placar.ts
// count++ e ler, somar, gravar
let placar = 42;
const pausa = () => new Promise((fim) => setImmediate(fim));

async function ponto(): Promise<void> {
  const visto = placar; // as duas chamadas leem 42
  await pausa(); // a outra chamada roda aqui
  placar = visto + 1; // as duas gravam 43
}

await Promise.all([ponto(), ponto()]);
console.log("sem protecao:", placar);
console.log("esperado:     44");
```

```output
sem protecao: 43
esperado:     44
```

```notes
7 = "O await deixa a outra chamada entrar."
```

```kotlin name=placar.kt
import java.util.concurrent.atomic.AtomicLong

fun main() {
    // count++ é ler, somar, gravar
    val placar = AtomicLong(42)
    val t1 = placar.get() // t1 lê 42
    val t2 = placar.get() // t2 lê 42
    placar.set(t1 + 1) // t1 grava 43
    placar.set(t2 + 1) // t2 grava 43
    println("sem proteção: ${placar.get()}")
    println("esperado:     44")
}
```

```output
sem proteção: 43
esperado:     44
```

```notes
9 = "O incremento de t1 sumiu: cada chamada é atômica, o par não."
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
3 = "O Err devolve o valor que ganhou de você, então a nova tentativa não precisa de outra leitura."
4 = "No x86 é a LOCK CMPXCHG: comparar e trocar na memória num passo só."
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

# Trava, ou compara e troca {track=python}

- Uma Lock enfileira as threads: correto, mas quem espera fica parado.
- Compara e troca só grava se o valor ainda é o que eu li. A stdlib do Python não tem tipo atômico com isso: você monta um com uma trava pequena.
- Um compara e troca que falha não grava nada: o laço lê de novo e tenta outra vez. A parte demorada do trabalho fica fora da trava.

## ideia.md

```md
# Trava ou compara e troca
**Lock** (`threading.Lock`): só quem a segura segue. Correto, mas os outros ficam parados na fila.
O **GIL** (Global Interpreter Lock) não faz de `total += 1` um passo só: uma troca de thread pode cair no meio.
**CAS** (Compare-And-Swap): "era 42, vou pôr 43". Se mudou, recebo `False` e leio de novo.
Os processadores fazem isso numa instrução; em Python, um método `comparar_e_trocar` segura uma trava só durante a comparação e a gravação.
```

```notes
3 = "A versão free-threaded do CPython pode rodar com o GIL desligado: a trava também é necessária lá."
```

```panel
kind = "flow"
title = "O laço do comparar_e_trocar"
steps = [
  "lê o valor",
  "calcula o novo",
  "False: lê de novo",
  "True: pronto",
]
```

## laco_cas.py

```python
from threading import Lock, Thread


class Celula:
    def __init__(self, valor):
        self.valor = valor
        self._trava = Lock()  # faz o papel do CAS da CPU

    def comparar_e_trocar(self, esperado, novo):
        with self._trava:
            if self.valor != esperado:
                return False
            self.valor = novo
            return True


# CAS: só escreve se ainda for o que foi lido
at = Celula(42)
l1, l2 = at.valor, at.valor
print("t1:", at.comparar_e_trocar(l1, l1 + 1))
print("t2:", at.comparar_e_trocar(l2, l2 + 1))
l2 = at.valor  # lê de novo e tenta outra vez
print("t2:", at.comparar_e_trocar(l2, l2 + 1))
print("com CAS:", at.valor)

# 4 threads somam 1000 vezes cada com um laço de CAS
total = Celula(0)


def somar_muito():
    for _ in range(1000):
        visto = total.valor
        while not total.comparar_e_trocar(visto, visto + 1):
            visto = total.valor  # alguém escreveu antes


tarefas = [Thread(target=somar_muito) for _ in range(4)]
for t in tarefas:
    t.start()
for t in tarefas:
    t.join()
print(f"laço de CAS: {total.valor} de 4000")
```

```output
t1: True
t2: False
t2: True
com CAS: 44
laço de CAS: 4000 de 4000
```

```notes
21 = "False: o valor já é 43, não os 42 que t2 leu. Nada foi gravado."
34 = "Ler de novo depois da falha: a próxima tentativa espera o valor que está lá agora."
```

# Trava ou CompareAndSwap {track=go}

- Um sync.Mutex enfileira as goroutines: correto, mas quem espera fica estacionado.
- CompareAndSwap só grava se o valor ainda é o que eu li, e devolve um bool. Add faz uma soma simples num passo só.
- Um CompareAndSwap que falha não grava nada: o laço lê de novo e tenta outra vez. Ninguém bloqueia, mas com muita disputa as tentativas se acumulam.

## ideia.md

```md
# Trava ou CAS
**Trava** (`sync.Mutex`): só quem a segura segue. Correto, mas as outras goroutines esperam na fila.
**CAS** (Compare-And-Swap; em Go, `CompareAndSwap` num `atomic.Int64`): "era 42, vou pôr 43". Se mudou, você recebe `false`.
É uma instrução de **CPU** (Central Processing Unit): comparar e trocar de uma vez.
`Add` já é um passo atômico. O laço de CAS é para atualizações que não são soma, como "grave se for maior".
Um CAS que falha nunca estaciona a goroutine; com pouca disputa, custa menos que um lock.
```

```notes
3 = "O `false` não diz o que havia lá: chame `Load` de novo antes da próxima tentativa."
4 = "No x86 é o LOCK CMPXCHG: compara e troca na memória num passo só."
```

```panel
kind = "flow"
title = "O laço do CompareAndSwap"
steps = [
  "Load lê o valor",
  "CompareAndSwap(visto, visto + 1)",
  "false: Load de novo",
  "true: pronto",
]
```

## laco_cas.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

func main() {
	// CAS: grava só se ainda for o que foi lido
	var at atomic.Int64
	at.Store(42)
	l1, l2 := at.Load(), at.Load()
	fmt.Println("t1:", at.CompareAndSwap(l1, l1+1))
	fmt.Println("t2:", at.CompareAndSwap(l2, l2+1))
	l2 = at.Load() // lê de novo e tenta outra vez
	fmt.Println("t2:", at.CompareAndSwap(l2, l2+1))
	fmt.Println("com CAS:", at.Load())

	// 4 goroutines somam 1000 vezes: laço de CAS contra Mutex
	var total atomic.Int64
	var trava sync.Mutex
	travado := 0
	var grupo sync.WaitGroup
	for range 4 {
		grupo.Go(func() {
			for range 1000 {
				for {
					visto := total.Load()
					if total.CompareAndSwap(visto, visto+1) {
						break // false: alguém gravou antes, tenta de novo
					}
				}
				trava.Lock()
				travado++
				trava.Unlock()
			}
		})
	}
	grupo.Wait() // espera as 4 goroutines
	fmt.Println("laço de CAS:", total.Load(), "de 4000")
	fmt.Println("Mutex:", travado, "de 4000")
}
```

```output
t1: true
t2: false
t2: true
com CAS: 44
laço de CAS: 4000 de 4000
Mutex: 4000 de 4000
```

```notes
15 = "false: o valor já é 43, não o 42 que t2 leu. Nada foi gravado."
29 = "Lido a cada volta: depois de uma falha, a próxima tentativa espera o valor que está lá agora."
```

# Trava ou compara e troca {track=js-ts}

- Numa thread só, código sem await não precisa de trava; através de um await, uma fila de promises faz esse papel.
- Worker threads rodam em paralelo e só compartilham um SharedArrayBuffer, atualizado com Atomics.
- compareExchange só grava se o valor ainda é o que eu li, e devolve o que encontrou.

## ideia.md

```md
# Trava ou compara e troca
Um processo Node roda o seu JavaScript numa **thread** só: código sem `await` vai até o fim e não precisa de trava.
Através de um `await`, outro pedido pode rodar: ler, esperar e gravar é uma corrida.
A **trava** usual ali é uma fila de promises: cada tarefa começa depois da anterior.
**Worker threads** rodam mesmo em paralelo. Objetos comuns são copiados; só um `SharedArrayBuffer` é compartilhado.
**CAS** (Compare-And-Swap; aqui, `Atomics.compareExchange`): "se for 42, grave 43". Devolve o valor que encontrou.
`Atomics.add` já é um passo atômico. O laço de CAS é para outras atualizações.
```

```notes
4 = "A fila só ordena o que passa por ela: uma gravação feita por fora não espera."
6 = "A gravação aconteceu se o valor devolvido é igual ao esperado."
```

```panel
kind = "flow"
title = "O laço de compareExchange"
steps = [
  "Atomics.load do valor",
  "compareExchange(visto, visto + 1)",
  "achou outro: parte dele",
  "achou o visto: pronto",
]
```

## laco_cas.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, workerData } from "node:worker_threads";

function somar(celula: Int32Array): void {
  let visto = Atomics.load(celula, 0);
  for (;;) {
    const achado = Atomics.compareExchange(celula, 0, visto, visto + 1);
    if (achado === visto) return;
    visto = achado; // alguem gravou antes, tenta de novo
  }
}

if (isMainThread) {
  // uma thread so, mas o await deixa outros entrarem: lock
  let fim: Promise<unknown> = Promise.resolve();
  const travado = (tarefa: () => Promise<void>) => {
    const vez = fim.then(tarefa);
    fim = vez.catch(() => {});
    return vez;
  };
  let saldo = 42;
  const depositar = async () => {
    const visto = saldo;
    await new Promise((pronto) => setImmediate(pronto));
    saldo = visto + 1;
  };
  await Promise.all([travado(depositar), travado(depositar)]);
  console.log("com o lock:", saldo);

  // varias threads: workers e memoria compartilhada
  const total = new Int32Array(new SharedArrayBuffer(4));
  const workers = [1, 2, 3, 4].map(
    () => new Worker(new URL(import.meta.url), { workerData: total }),
  );
  await Promise.all(workers.map((w) => once(w, "exit")));
  console.log(`laco CAS: ${total[0]} de 4000`);
} else {
  const total = workerData as Int32Array;
  for (let i = 0; i < 1000; i++) somar(total);
}
```

```output
com o lock: 44
laco CAS: 4000 de 4000
```

```notes
9 = "O valor encontrado vira o próximo esperado: sem ler de novo."
17 = "Cada tarefa é encadeada depois da anterior, então a segunda lê 43."
```

# Trava ou CAS {track=kotlin}

- `synchronized` estaciona a thread que espera; um `Mutex` de corrotina suspende a corrotina e libera a thread.
- CAS só grava se o valor ainda é o que eu li; é uma instrução do processador, e `incrementAndGet` é um passo atômico.
- Um CAS que falha não grava nada: o laço lê de novo e tenta outra vez. Ninguém bloqueia, mas com muita disputa as tentativas se acumulam.

## ideia.md

```md
# Trava ou CAS
**Trava** (`synchronized`): só quem a segura avança. Correto, mas as outras threads ficam paradas na fila.
Um **Mutex** de corrotina (`withLock`) também deixa um por vez, mas quem espera devolve a thread.
**CAS** (Compare-And-Swap; num `AtomicLong`, `compareAndSet`): "era 42, vou pôr 43". Se mudou, você recebe `false`.
É uma instrução da **CPU** (Central Processing Unit): comparar e trocar de uma vez só.
O laço de CAS serve para atualizações que não são soma, como uma multiplicação; `updateAndGet { }` é esse laço pronto.
Um CAS que falha não estaciona ninguém; com pouca disputa sai mais barato que uma trava.
```

```notes
4 = "O `false` não diz o que foi achado: leia com `get` de novo antes da próxima tentativa."
5 = "No x86 é LOCK CMPXCHG: comparar e trocar na memória num passo só."
```

```panel
kind = "flow"
title = "O laço do compareAndSet"
steps = [
  "lê o valor",
  "compareAndSet(visto, visto + 1)",
  "false: lê de novo",
  "true: pronto",
]
```

## laco_cas.kt

```kotlin
import java.util.concurrent.atomic.AtomicLong
import kotlin.concurrent.thread
import kotlinx.coroutines.*
import kotlinx.coroutines.sync.*

fun main() = runBlocking {
    // CAS: grava só se ainda for o que foi lido
    val at = AtomicLong(42)
    val l1 = at.get()
    var l2 = at.get()
    println("t1: ${at.compareAndSet(l1, l1 + 1)}")
    println("t2: ${at.compareAndSet(l2, l2 + 1)}")
    l2 = at.get() // lê de novo e tenta outra vez
    println("t2: ${at.compareAndSet(l2, l2 + 1)}")
    println("com CAS: ${at.get()}")

    // 4 threads somam 1000 vezes com um laço de CAS
    val total = AtomicLong()
    List(4) {
        thread {
            repeat(1000) {
                while (true) {
                    val visto = total.get()
                    if (total.compareAndSet(visto, visto + 1)) break
                    // false: alguém gravou antes, tenta de novo
                }
            }
        }
    }.forEach { it.join() }
    println("laço de CAS: ${total.get()} de 4000")

    // 4 corrotinas somam 1000 vezes atrás de um Mutex
    val trava = Mutex()
    var travado = 0
    coroutineScope {
        repeat(4) {
            launch(Dispatchers.Default) {
                repeat(1000) { trava.withLock { travado++ } }
            }
        }
    }
    println("Mutex: $travado de 4000")
}
```

```output
t1: true
t2: false
t2: true
com CAS: 44
laço de CAS: 4000 de 4000
Mutex: 4000 de 4000
```

```notes
12 = "false: o valor já é 43, não o 42 que t2 leu. Nada foi gravado."
23 = "Lido a cada volta: depois de uma falha, a próxima tentativa espera o valor que está lá agora."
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

# Um contador, ou um por thread {track=python}

- Uma trava para um contador que toda thread escreve: todas fazem fila nela, e a fila custa mais que a soma.
- Uma célula por thread (threading.local mais uma lista das células): cada thread soma na sua e só a leitura percorre todas. A soma não é uma foto atômica.
- Métrica muito escrita e pouco lida: células. ID único: um contador sob trava, ou uma sequência do banco.

## ideia.md

```md
# Quando uma trava engasga
Todo `with trava:` no mesmo contador faz as threads se revezarem.
**Células**: cada thread ganha sua própria lista de um número, guardada em `threading.local`.
A lista das células é compartilhada, então registrar uma nova usa a trava. Somar depois, não.
`somar()` percorre as células: barato, mas não é uma foto atômica enquanto há escritas.
Para um número exato neste instante, fique com um contador só e leia sob a mesma trava que o escreve.
```

```notes
3 = "`threading.local` dá a cada thread os seus próprios atributos sob o mesmo nome de objeto."
```

```panel
kind = "table"
title = "Qual contador"
header = ["Preciso de", "Uso"]
rows = [
  ["métrica muito escrita, lida a cada coleta", "uma célula por thread, somadas na leitura"],
  ["próximo ID (Identifier) único", "um contador sob trava, ou uma sequência do banco"],
]
```

## contadores.py

```python
import threading


class ContadorEmCelulas:
    def __init__(self):
        self._local = threading.local()
        self._celulas = []
        self._trava = threading.Lock()  # para a lista de células

    def incrementar(self):
        celula = getattr(self._local, "celula", None)
        if celula is None:  # primeira vez nesta thread
            celula = self._local.celula = [0]
            with self._trava:
                self._celulas.append(celula)
        celula[0] += 1

    def somar(self):
        with self._trava:
            return sum(celula[0] for celula in self._celulas)


acessos = ContadorEmCelulas()  # métrica
proximo_id = 0  # gerador de ID
id_trava = threading.Lock()
ids = []


def trabalhar():
    global proximo_id
    for _ in range(1000):
        acessos.incrementar()
        with id_trava:
            proximo_id += 1
            meu = proximo_id
        ids.append(meu)


tarefas = [threading.Thread(target=trabalhar) for _ in range(4)]
for t in tarefas:
    t.start()
for t in tarefas:
    t.join()
print(f"Células: {acessos.somar()} de 4000")
print(f"IDs distintos: {len(set(ids))} de 4000")
```

```output
Células: 4000 de 4000
IDs distintos: 4000 de 4000
```

```notes
35 = "O ID é pego dentro da trava: os IDs nunca se repetem. Uma célula não consegue fazer isso."
44 = "Exato aqui porque as threads já terminaram. Durante as escritas, não seria."
```

## incidente-stats.log

{{quiz:c3-incident-3}}

# Um atomic.Int64, ou uma célula por trabalhador {track=go}

- Muitos núcleos no mesmo atomic.Int64 disputam a linha de cache: o custo é a coerência, não a soma.
- A biblioteca padrão não tem LongAdder: monte um com uma célula por trabalhador, somadas na leitura. A soma não é uma foto atômica.
- Muita escrita e pouca leitura: células. ID único ou valor exato na hora: um atomic.Int64 só, ou uma sequência do banco.

## ideia.md

```md
# Quando o atomic.Int64 engasga
O cache de cada núcleo guarda a memória em blocos de 64 bytes: a **linha de cache**.
Para gravar, o núcleo toma a linha e invalida a cópia dos outros.
Cada `Add` a pede, e ela pula entre os núcleos.
**Células**: um slice com um `atomic.Int64` por trabalhador, cada um seguido de 56 bytes de folga para ocupar 64.
Uma goroutine não tem ID para escolher a sua célula: passe o índice do trabalhador ao iniciá-la.
A leitura percorre as células: barata, não atômica.
```

```notes
5 = "Sem a folga, células vizinhas dividem uma linha: false sharing."
```

```panel
kind = "table"
title = "Qual contador"
header = ["Precisa", "Use"]
rows = [
  ["métrica que se escreve muito, lida a cada coleta", "células com folga, somadas na leitura"],
  ["próximo ID (Identifier) único", "`atomic.Int64` com `Add`, ou uma sequência do banco"],
]
```

## contadores.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

// cada célula na sua linha de cache: 8 bytes de conta, 56 de folga
type celula struct {
	n atomic.Int64
	_ [56]byte
}

func main() {
	celulas := make([]celula, 4) // métrica
	var seq atomic.Int64         // gerador de ID
	var trava sync.Mutex
	ids := map[int64]bool{}
	var grupo sync.WaitGroup
	for w := range 4 {
		grupo.Go(func() {
			for range 1000 {
				celulas[w].n.Add(1)
				id := seq.Add(1)
				trava.Lock()
				ids[id] = true
				trava.Unlock()
			}
		})
	}
	grupo.Wait() // espera as 4 goroutines
	total := int64(0)
	for i := range celulas {
		total += celulas[i].n.Load()
	}
	fmt.Println("Células:", total, "de 4000")
	fmt.Println("IDs distintos:", len(ids), "de 4000")
}
```

```output
Células: 4000 de 4000
IDs distintos: 4000 de 4000
```

```notes
25 = "O Add devolve o valor novo, único por chamada; uma célula não."
35 = "Exata aqui: as goroutines já terminaram."
```

## incidente-cota.log

{{quiz:c3-incident-4}}

# Uma posição compartilhada, ou uma por worker {track=js-ts}

- Muitos workers na mesma posição disputam a linha de cache: o custo é a coerência, não a soma.
- Para uma métrica com muita escrita e pouca leitura, dê a cada worker a sua posição e some na leitura.
- Um ID único pede uma posição só: o Atomics.add entrega um número diferente a cada chamada.

## ideia.md

```md
# Quando uma posição engasga
O cache de cada núcleo guarda a memória em blocos de 64 bytes: a **linha de cache**.
Para gravar, o núcleo precisa ser dono da linha, e isso invalida a cópia dos outros.
**Células**: uma posição por worker num `Int32Array`, a 16 posições uma da outra (64 bytes).
A leitura percorre as células: é barata, mas não é uma foto enquanto há gravações.
`Atomics.add` devolve o valor anterior à soma: cada chamada recebe um número diferente.
Um `Int32Array` guarda inteiros de 32 bits; um `BigInt64Array`, de 64 bits, como `bigint`.
```

```notes
4 = "Posições vizinhas na mesma linha voltariam a ser disputadas: é o false sharing."
```

```panel
kind = "table"
title = "Qual contador"
header = ["Precisa de", "Use"]
rows = [
  ["métrica muito escrita, lida a cada coleta", "uma posição por worker, somadas na leitura"],
  ["próximo ID (Identifier) único", "uma posição e `Atomics.add`, ou uma sequência do banco"],
]
```

## contadores.ts

```typescript
import { once } from "node:events";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

const PASSO = 16; // 16 x 4 bytes: uma linha de cache por celula

type Dados = { celulas: Int32Array; seq: Int32Array; eu: number };

if (isMainThread) {
  const celulas = new Int32Array(new SharedArrayBuffer(4 * PASSO * 4));
  const seq = new Int32Array(new SharedArrayBuffer(4)); // gerador de ID
  const tarefas = [0, 1, 2, 3].map(async (eu) => {
    const w = new Worker(new URL(import.meta.url), {
      workerData: { celulas, seq, eu },
    });
    const [ids] = await once(w, "message");
    return ids as number[];
  });
  const ids = new Set((await Promise.all(tarefas)).flat());
  let total = 0;
  for (let eu = 0; eu < 4; eu++) total += Atomics.load(celulas, eu * PASSO);
  console.log(`Celulas: ${total} de 4000`);
  console.log(`IDs distintos: ${ids.size} de 4000`);
} else {
  const { celulas, seq, eu } = workerData as Dados;
  const meus: number[] = [];
  for (let i = 0; i < 1000; i++) {
    Atomics.add(celulas, eu * PASSO, 1); // metrica
    meus.push(Atomics.add(seq, 0, 1) + 1);
  }
  parentPort!.postMessage(meus);
}
```

```output
Celulas: 4000 de 4000
IDs distintos: 4000 de 4000
```

```notes
28 = "O valor antigo mais um: nunca repete um ID. Uma célula não faz isso."
20 = "Exato aqui: todos os workers já tinham enviado o resultado."
```

## incidente-bytes.log

{{quiz:c3-incident-5}}

# AtomicLong ou LongAdder {track=kotlin}

- Muitos núcleos no mesmo AtomicLong disputam a linha de cache: o custo é a coerência de cache, não a soma.
- O LongAdder dá células separadas às threads em disputa e só as soma na leitura; `sum()` não é uma foto atômica.
- Métrica muito escrita e pouco lida: LongAdder. ID único ou valor exato na hora: AtomicLong ou uma sequência do banco.

## ideia.md

```md
# Quando o AtomicLong engasga
O cache de cada núcleo guarda a memória em blocos de 64 bytes: a **linha de cache**.
Para gravar, o núcleo precisa ser dono da linha, e invalida a cópia dos outros.
Todo CAS, mesmo o que falha, pede a linha. Com muitos núcleos, ela fica pulando entre eles.
**LongAdder**: começa com um campo `base`; sob disputa cria **células** e as threads somam em células diferentes.
`sum()` percorre as células: barato, mas não é foto atômica enquanto há gravações; `reset()` as zera.
Corrotinas em `Dispatchers.Default` rodam em várias threads, então disputam como threads.
```

```notes
5 = "Cada célula tem folga para não dividir a linha com a vizinha: é a defesa contra o falso compartilhamento."
```

```panel
kind = "table"
title = "Qual contador"
header = ["Precisa de", "Use"]
rows = [
  ["métrica muito escrita, lida a cada coleta", "`LongAdder`"],
  ["próximo ID (Identifier) único", "`AtomicLong.incrementAndGet()` ou sequência do banco"],
]
```

## contadores.kt

```kotlin
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.*
import kotlinx.coroutines.*

fun main() {
    val acessos = LongAdder() // métrica
    val seq = AtomicLong() // gerador de ID
    val ids = ConcurrentHashMap.newKeySet<Long>()
    runBlocking(Dispatchers.Default) {
        repeat(4) {
            launch {
                repeat(1000) {
                    acessos.increment()
                    ids.add(seq.incrementAndGet())
                }
            }
        }
    } // volta quando as 4 corrotinas terminam
    println("LongAdder: ${acessos.sum()} de 4000")
    println("IDs distintos: ${ids.size} de 4000")
}
```

```output
LongAdder: 4000 de 4000
IDs distintos: 4000 de 4000
```

```notes
13 = "`increment()` não devolve nada: o LongAdder não tem como entregar um número único a cada chamada."
18 = "O `runBlocking` espera as corrotinas filhas, então as duas leituras são exatas."
```

## incidente-ids.log

{{quiz:c3-incident-6}}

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
3 = "Um RwLock deixa os leitores entrarem juntos, mas um escritor ainda pega o mapa inteiro."
6 = "O guard segura o lock até ser descartado: mantenha-o só o tempo da checagem e da escrita."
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

# Um dict compartilhado entre threads {track=python}

- A stdlib não tem mapa concorrente: é um dict comum mais uma Lock que você segura em volta de cada passo composto.
- Uma chamada de método num dict pode ser segura sozinha; "olhar e depois gravar" são duas chamadas, e outra thread cabe entre elas.
- Conferir e gravar vão no mesmo `with`: soltar a trava entre os dois tem a mesma corrida do total += 1.

## ideia.md

```md
# Trave o passo inteiro
Um armário de aço com uma chave só. Quem procura uma pasta e arquiva uma nova precisa ficar com a chave nas duas coisas.
A stdlib não tem mapa concorrente: compartilhe um `dict` e uma `threading.Lock`.
`if chave not in cache:` e `cache[chave] = valor` são dois passos: precisam do **mesmo** bloco `with`.
`Counter` também é um dict: `contagem[chave] += 1` lê e grava, então vai sob a trava.
```

```notes
3 = "Pegar a trava num `with` e gravar em outro protege cada linha, não o par."
```

```panel
kind = "table"
title = "Passos compostos num dict compartilhado"
header = ["Passo", "Sob uma trava só"]
rows = [
  ["carregar se faltar", "conferir, carregar e gravar"],
  ["contar mais um", "ler, somar e gravar"],
]
```

## armadilha.py

{{quiz:c4-trap-3}}

## uma_busca.py

```python
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from threading import Lock

buscas = []


def buscar(moeda):
    buscas.append(moeda)
    time.sleep(0.05)  # API lenta
    return 545


cache = {}
trava_cache = Lock()


def cotacao(moeda):
    with trava_cache:  # conferir e gravar, um passo
        if moeda not in cache:
            cache[moeda] = buscar(moeda)
        return cache[moeda]


with ThreadPoolExecutor(max_workers=8) as pool:
    list(pool.map(cotacao, ["EUR"] * 8))
print(f"buscas na API: {len(buscas)} de 8 pedidos")

contagem = Counter()
trava_contagem = Lock()


def apurar(_):
    for i in range(10_000):
        with trava_contagem:
            contagem[i % 100] += 1


with ThreadPoolExecutor(max_workers=8) as pool:
    list(pool.map(apurar, range(8)))
print(f"apurado: {contagem.total()} de 80000")
```

```output
buscas na API: 1 de 8 pedidos
apurado: 80000 de 80000
```

```notes
20 = "As outras 7 threads esperam a 1ª carga e já encontram o valor."
36 = "8 threads × 10.000 sobre 100 chaves: nenhuma contagem se perde."
```

# Um map compartilhado entre goroutines {track=go}

- Um map comum não é seguro para gravações simultâneas: o runtime pode derrubar o programa com fatal error: concurrent map writes, e o recover não o captura.
- Um sync.Mutex ao lado do map trava o map inteiro; sync.Map é o que já vem pronto, e LoadOrStore confere e grava numa chamada só.
- Conferir e gravar vão num passo travado só: travar, conferir, soltar, travar de novo e gravar tem a mesma corrida do count++.

## ideia.md

```md
# Trave o passo inteiro
Um arquivo de aço com uma chave só. Quem procura uma pasta e arquiva uma nova precisa ficar com a chave nas duas.
Um **map** do Go não tem proteção: duas goroutines gravando ao mesmo tempo é bug, e o runtime pode matar o programa.
A resposta usual: o map e um `sync.Mutex` lado a lado, e todo acesso passa pela trava.
O **sync.Map** é seguro sem trava sua; o `LoadOrStore` dele confere e grava numa chamada só.
`if _, ok := cache[chave]; !ok` e `cache[chave] = valor` são dois passos: segure a **mesma** trava nos dois.
```

```notes
3 = "A mensagem é `fatal error: concurrent map writes`, e o `recover` não a captura."
```

```panel
kind = "table"
title = "Passos compostos num map compartilhado"
header = ["Passo", "Sob uma trava só"]
rows = [
  ["carregar se faltar", "conferir, carregar e guardar"],
  ["contar mais um", "ler, somar e guardar"],
]
```

## armadilha.go

{{quiz:c4-trap-4}}

## uma_busca.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

var buscas atomic.Int64

func buscar(moeda string) int {
	buscas.Add(1)
	time.Sleep(50 * time.Millisecond) // API lenta
	return 545
}

// 8 goroutines rodam o mesmo trabalho
func emParalelo(trabalho func()) {
	var grupo sync.WaitGroup
	for range 8 {
		grupo.Go(trabalho)
	}
	grupo.Wait()
}

func main() {
	var trava sync.Mutex
	cache := map[string]int{}
	emParalelo(func() {
		trava.Lock() // conferir e gravar, um passo
		defer trava.Unlock()
		if _, ok := cache["EUR"]; !ok {
			cache["EUR"] = buscar("EUR")
		}
	})
	fmt.Println("buscas na API:", buscas.Load(), "de 8 pedidos")

	contagem := map[int]int{}
	emParalelo(func() {
		for i := range 100_000 {
			trava.Lock()
			contagem[i%1_000]++
			trava.Unlock()
		}
	})
	total := 0
	for _, n := range contagem {
		total += n
	}
	fmt.Println("apurado:", total, "de 800000")
}
```

```output
buscas na API: 1 de 8 pedidos
apurado: 800000 de 800000
```

```notes
31 = "Segura durante a conferência e a busca: as outras 7 goroutines esperam e depois acham EUR."
43 = "8 goroutines x 100.000 sobre 1.000 chaves: nenhuma contagem se perde."
```

# Um Map entre tarefas e threads {track=js-ts}

- Um Map vive numa thread: cada get ou set termina antes de outro código rodar, e um worker recebe uma cópia.
- A brecha é um await entre olhar e gravar: outros pedidos também olham.
- Numa carga lenta, guarde a promise antes de qualquer await: quem chegar depois espera a mesma carga.

## ideia.md

```md
# Olhar e gravar sem brecha
Um arquivo de aço com uma só atendente. Ninguém a interrompe, a não ser que ela saia para buscar um papel.
Assim é um `Map` no Node: `get` e `set` são seguros sozinhos; um `await` entre eles, não.
Numa carga lenta, faça `set` da **promise** antes de qualquer `await`: quem chega depois a encontra e espera.
O Node não tem `Map` concorrente para workers: cada um recebe uma cópia.
Para compartilhar, uma única thread é a dona e as outras mandam mensagens.
```

```notes
5 = "`postMessage` e `workerData` copiam o valor: uma mudança de um lado não aparece no outro."
```

```panel
kind = "table"
title = "Passos compostos num Map compartilhado"
header = ["Passo", "Como"]
rows = [
  ["carregar se falta", "`get`, iniciar a carga e fazer `set` da promise, sem `await` no meio"],
  ["contar mais um", "`get` e `set` na mesma linha, sem `await` no meio"],
]
```

## armadilha.ts

{{quiz:c4-trap-5}}

## uma_busca.ts

```typescript
import { setTimeout as esperar } from "node:timers/promises";

let buscas = 0;

async function buscar(_moeda: string): Promise<number> {
  buscas++;
  await esperar(50); // API lenta
  return 545;
}

const cache = new Map<string, Promise<number>>();

function cotacao(moeda: string): Promise<number> {
  let pendente = cache.get(moeda);
  if (pendente === undefined) {
    pendente = buscar(moeda);
    cache.set(moeda, pendente); // nenhum await antes disto
  }
  return pendente;
}

await Promise.all(Array.from({ length: 8 }, () => cotacao("EUR")));
console.log(`buscas na API: ${buscas} em 8 pedidos`);

const contagem = new Map<number, number>();
async function contar(): Promise<void> {
  for (let i = 0; i < 1000; i++) {
    const chave = i % 10;
    await null; // outras tarefas rodam aqui
    contagem.set(chave, (contagem.get(chave) ?? 0) + 1);
  }
}
await Promise.all(Array.from({ length: 8 }, contar));
const total = [...contagem.values()].reduce((a, b) => a + b);
console.log(`contados: ${total} de 8000`);
```

```output
buscas na API: 1 em 8 pedidos
contados: 8000 de 8000
```

```notes
17 = "Guardada ainda pendente: as outras 7 chamadas recebem a mesma promise."
29 = "O await vem antes da leitura, não entre ler e gravar: nenhuma contagem se perde."
```

# ConcurrentHashMap: travar a gaveta {track=kotlin}

- `mutableMapOf` não é seguro entre threads; `Collections.synchronizedMap` trava o mapa inteiro. O ConcurrentHashMap trava só a gaveta sendo gravada e lê sem trava.
- Uma gaveta vazia recebe o 1º nó por CAS; uma ocupada faz `synchronized` só no 1º nó dela.
- Conferir e gravar vão numa chamada só (`merge`, `computeIfAbsent`, `putIfAbsent`): conferir e depois gravar tem a mesma corrida do count++.

## ideia.md

```md
# Travar a gaveta, não a sala
Um arquivo de aço com gavetas. O `synchronizedMap` tranca a sala: um funcionário por vez, mesmo em gavetas diferentes.
O `mutableMapOf` do Kotlin dá um `LinkedHashMap`: nenhuma proteção entre threads.
**ConcurrentHashMap** é um array de gavetas (bins). Gaveta vazia: o 1º nó entra por **CAS**, sem trava. Ocupada: `synchronized` só no 1º nó dela.
`get` não trava: os campos são voláteis e veem a última gravação publicada.
Conferir e gravar vão numa **chamada só**: `merge`, `computeIfAbsent`, `putIfAbsent`.
`size` é uma estimativa enquanto há gravações.
```

```notes
4 = "No redimensionamento, as threads que fazem put ajudam a transferir as gavetas."
6 = "A função do computeIfAbsent roda com a gaveta travada: seja breve e não mexa no próprio mapa."
```

```panel
kind = "table"
title = "Uma trava para tudo ou uma por gaveta"
header = ["", "synchronizedMap", "ConcurrentHashMap"]
rows = [
  ["gravar em gavetas diferentes", "um por vez", "em paralelo"],
  ["ler", "espera a trava", "sem trava"],
  ["gaveta vazia", "trava o mapa", "CAS, sem trava"],
]
```

## armadilha.kt

{{quiz:c4-trap-6}}

## uma_busca.kt

```kotlin
import java.util.concurrent.*
import java.util.concurrent.atomic.LongAdder
import kotlin.concurrent.thread

val buscas = LongAdder()

fun buscar(moeda: String): Long {
    buscas.increment()
    Thread.sleep(50) // API lenta
    return 545
}

// 8 threads começam juntas
fun emParalelo(trabalho: () -> Unit) {
    val largada = CountDownLatch(1)
    val threads = List(8) {
        thread {
            largada.await()
            trabalho()
        }
    }
    largada.countDown()
    threads.forEach { it.join() }
}

fun main() {
    val cache = ConcurrentHashMap<String, Long>()
    emParalelo { cache.computeIfAbsent("EUR", ::buscar) }
    println("buscas na API: ${buscas.sum()} de 8 pedidos")

    val contagem = ConcurrentHashMap<Int, Int>()
    emParalelo {
        for (i in 0 until 100_000)
            contagem.merge(i % 1_000, 1, Int::plus)
    }
    println("apurado: ${contagem.values.sum()} de 800000")
}
```

```output
buscas na API: 1 de 8 pedidos
apurado: 800000 de 800000
```

```notes
28 = "Atômico por chave: as outras 7 threads esperam a 1ª carga e recebem o mesmo valor."
34 = "8 threads x 100.000 sobre 1.000 chaves: nenhuma contagem se perde."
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

# A fundo: carga lenta, cache e versões {track=python}

- Uma carga lenta dentro da trava única faz todas as outras chaves esperarem. A saída: a trava só acha ou cria um Future para a chave, e a carga roda fora dela.
- Um dict usado como cache não remove nada: precisa de limite de tamanho e de validade. O `functools.lru_cache` limita o tamanho e não tem validade.
- Compara e troca confere o valor, não a história: no ABA o valor volta a ser A e passa; o conserto é um número de versão junto do valor.

## incidente-cotacao.log

{{quiz:c5-incident-3}}

## versoes.md

```md
# ABA: compara e troca confere o valor, não a história
T1 lê **A**. T2 troca A por B e depois B de volta para A. O `comparar_e_trocar` de T1 vê A e passa.
Num contador não faz mal: 5 é 5.
Numa lista de vagas reaproveitadas, "a cabeça ainda é a vaga 7" não diz para onde a vaga 7 aponta agora.
Conserto: guardar `(valor, versao)` juntos, somar um na versão a cada gravação e comparar os dois.
```

```notes
4 = "Um Future é uma caixa para um resultado que ainda não chegou: quem vier depois espera nele."
```

```panel
kind = "table"
title = "Escolha a ferramenta"
header = ["Preciso de", "Uso"]
rows = [
  ["mapa compartilhado", "`dict` e uma `Lock`"],
  ["valor carregado uma vez e esperado por muitos", "um `Future` por chave"],
  ["memória limitada de uma função pura", "`functools.lru_cache`"],
]
```

# A fundo: cargas lentas, caches e ABA {track=go}

- Uma carga lenta sob o mutex do cache faz todas as outras chaves esperarem. Uma saída: o singleflight (golang.org/x/sync), que roda uma carga por chave em andamento, fora desse mutex.
- Um map usado como cache não remove nada: precisa de limite de tamanho e validade, que ele não tem.
- O CAS confere o valor, não a história: no ABA o valor volta a ser A e o CAS passa; o conserto é um carimbo de versão junto do valor.

## incidente-cotacao.log

{{quiz:c5-incident-4}}

## aba.md

```md
# ABA: o CAS confere o valor, não a história
T1 lê **A**. T2 troca A por B e depois B de volta por A. O `CompareAndSwap` de T1 vê A e passa.
Num contador não faz mal: 5 é 5.
Numa lista livre que reaproveita posições, "o topo ainda é a posição 7" não diz para onde a 7 aponta agora.
Conserto: um **carimbo de versão** que só cresce, junto do valor num `atomic.Uint64` (digamos 32 bits cada) e comparados juntos.
A saída segura usual é não fazer lock-free à mão: um `sync.Mutex`, ou um pacote testado.
```

```notes
4 = "Posições são índices de um array: uma liberada pode ser entregue de novo com o mesmo número."
5 = "O carimbo muda a cada gravação, então A, B, A já não parece A."
```

```panel
kind = "table"
title = "Escolha a ferramenta"
header = ["Precisa", "Use"]
rows = [
  ["um map compartilhado", "um map e um `sync.Mutex`"],
  ["um valor calculado uma vez e lido por todos", "`sync.OnceValue`"],
  ["uma carga lenta que muitos pedem juntos", "`singleflight.Group`"],
]
```

# A fundo: cargas lentas, caches e versões {track=js-ts}

- Uma promise guardada que rejeita continua no Map: todo pedido seguinte recebe o mesmo erro até você apagá-la.
- Um Map usado como cache não remove nada: precisa de limite de tamanho e validade. Ele mantém as chaves na ordem de inserção.
- O compareExchange confere o valor, não a história: no ABA o valor volta a ser A e a troca passa.

## incidente-cotacao.log

{{quiz:c5-incident-5}}

## versoes.md

```md
# ABA: compara e troca confere o valor, não a história
T1 lê **A**. T2 troca A por B e depois de volta para A. O `compareExchange` de T1 vê A e passa.
Num contador não faz mal: 5 é 5.
Numa lista de vagas reaproveitadas, "a cabeça ainda é a vaga 7" não diz para onde a vaga 7 aponta agora.
Conserto: um **carimbo de versão** que só cresce, guardado com o valor numa posição de `BigInt64Array`; os dois são comparados juntos.
A saída segura usual é não fazer lock-free na mão: deixe uma thread ser dona da estrutura.
```

```notes
4 = "Vagas são posições do array: uma liberada pode sair de novo com o mesmo número."
5 = "O carimbo muda a cada gravação, então A, B, A já não parece A."
```

```panel
kind = "table"
title = "Qual ferramenta"
header = ["Precisa de", "Use"]
rows = [
  ["um mapa compartilhado", "um `Map` numa thread dona"],
  ["um valor carregado uma vez e esperado por muitos", "uma promise por chave"],
  ["dados ligados à vida de um objeto", "`WeakMap`"],
]
```

# A fundo: cargas lentas, caches e ABA {track=kotlin}

- A função do computeIfAbsent segura a gaveta: uma carga lenta bloqueia outras chaves; a saída é um `Deferred` por chave (ou um CompletableFuture, ou o AsyncCache do Caffeine).
- Um ConcurrentHashMap usado como cache não remove nada: precisa de limite de tamanho e validade, que ele não tem.
- O CAS confere o valor, não a história: no ABA o valor volta a ser A e o CAS passa; o conserto é um carimbo de versão (AtomicStampedReference).

## incidente-cotacao.log

{{quiz:c5-incident-6}}

## aba.md

```md
# ABA: o CAS confere o valor, não a história
T1 lê **A**. T2 troca A por B e depois B de volta por A. O CAS de T1 vê A e passa.
Num contador é inofensivo: 5 é 5.
Numa pilha sem trava com nós reaproveitados, "o topo ainda é X" não garante o mesmo próximo nó: o CAS corrompe a pilha.
Conserto: um **carimbo de versão** que só cresce. O `AtomicStampedReference` faz o CAS da referência e do int juntos.
Ele compara referências, não `equals`: cuidado com números em caixa (boxed).
```

```notes
5 = "Você lê os dois, `reference` e `stamp`, e a troca exige que os dois ainda estejam lá."
```

```panel
kind = "table"
title = "Escolha a estrutura"
header = ["Precisa de", "Use"]
rows = [
  ["um mapa ordenado compartilhado", "`ConcurrentSkipListMap`"],
  ["uma lista muito lida e pouco alterada", "`CopyOnWriteArrayList`"],
  ["um mapa compartilhado", "`ConcurrentHashMap`, nunca `Hashtable`"],
]
```
