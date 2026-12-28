+++
title = "Coding prático em Java"
npc = "Árbitra Valquíria"
hello = [
  "Aqui no tatame não basta acertar o golpe. Eu olho a postura.",
  "Teste, borda e duas threads ao mesmo tempo: é isso que eu apito.",
]
after = "Golpe certo com a guarda aberta não conta ponto. Proteja o invariante."

[techniques.await-in-while]
name = "wait dentro do while"
desc = "Confira a condição de novo ao acordar: outra thread pode ter chegado antes (e em Java o despertar espúrio é permitido)."

[techniques.injectable-clock]
name = "Relógio injetado no construtor"
desc = "O tempo entra como uma função (um LongSupplier em Java); o teste avança um relógio falso e confere o comportamento exato, sem depender do relógio real."

[techniques.cancel-on-timeout]
name = "Timeout que cancela a tarefa"
desc = "Prazo no resultado de uma thread não para o trabalho: dê timeout à própria chamada bloqueante. Em Java, guarde também o Future e chame cancel(true)."

[track_titles]
python = "Coding prático em Python"
go = "Coding prático em Go"
js-ts = "Coding prático em JavaScript/TypeScript"
+++

# LRU: o índice e a ordem de uso

- LRU é mapa hash mais lista duplamente ligada: o mapa acha, a lista ordena por uso.
- A lista é dupla porque, para tirar um nó do meio, eu preciso do anterior.
- Nenhuma versão é thread-safe, porque até o get mexe na lista; em produção Java uso Caffeine.

## ideia.md

```md
# O índice e a ordem de uso
Um **LRU** é uma pilha de pastas: a que você usou volta ao topo, e a de baixo sai quando falta espaço.
- Um **mapa hash** é o índice: acha o nó em O(1).
- A **lista duplamente ligada** guarda a ordem de uso e tira e põe nós em O(1).
- **Sentinelas** na cabeça e na cauda eliminam os `if` de lista vazia e de primeiro nó.
- Versão curta: em Java, `LinkedHashMap(16, 0.75f, true)` mais `removeEldestEntry`; em Python, `collections.OrderedDict`.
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
  "**API** (Application Programming Interface, Interface de Programação de Aplicações): ausência clara no get (`Optional` em Java), capacidade validada, estrutura escondida.",
  "Perguntas de esclarecimento: capacidade, thread-safe, nulos.",
  "Teste de borda: capacidade 1.",
  "Produção: uma biblioteca, não LRU caseiro (em Java, Caffeine).",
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

```python name=lru.py
class No:
    def __init__(self, chave=None, valor=None):
        self.chave, self.valor = chave, valor
        self.ant = self.prox = None


class Lru:
    def __init__(self, cap):
        if cap <= 0:
            raise ValueError("cap > 0")
        self.cap = cap
        self.indice = {}
        # sentinelas: nunca guardam dado
        self.cabeca, self.cauda = No(), No()
        self.cabeca.prox, self.cauda.ant = self.cauda, self.cabeca

    def _desliga(self, no):
        no.ant.prox = no.prox
        no.prox.ant = no.ant

    def _no_fim(self, no):
        no.ant, no.prox = self.cauda.ant, self.cauda
        self.cauda.ant.prox = no
        self.cauda.ant = no

    def get(self, chave):
        no = self.indice.get(chave)
        if no is None:
            return None
        self._desliga(no)
        self._no_fim(no)
        return no.valor

    def put(self, chave, valor):
        no = self.indice.get(chave)
        if no is not None:
            no.valor = valor
            self._desliga(no)
            self._no_fim(no)
            return
        if len(self.indice) == self.cap:
            velho = self.cabeca.prox
            self._desliga(velho)
            del self.indice[velho.chave]
        no = self.indice[chave] = No(chave, valor)
        self._no_fim(no)

    def chaves(self):
        no = self.cabeca.prox
        while no is not self.cauda:
            yield no.chave
            no = no.prox


cache = Lru(2)
cache.put(1, 1)
cache.put(2, 2)
print("get(1) =", cache.get(1))
cache.put(3, 3)  # despeja o 2
print("get(2) =", cache.get(2))
cache.put(4, 4)  # despeja o 1
print("get(1) =", cache.get(1))
print("ordem:", list(cache.chaves()))
```

```output
get(1) = 1
get(2) = None
get(1) = None
ordem: [3, 4]
```

```notes
15 = "Depois da cabeça fica o menos recente; antes da cauda, o mais recente."
18 = "Por isso a lista é dupla: sem `ant` eu teria de percorrer a lista para achar o anterior."
26 = "O get também escreve: move o nó. Por isso não é thread-safe."
42 = "Cheio: sai o nó logo depois da cabeça, o menos recente."
```

```go name=lru.go
package main

import "fmt"

type No struct {
	chave, valor int
	ant, prox    *No
}

type Lru struct {
	capacidade int
	indice     map[int]*No
	// sentinelas: nunca guardam dado
	inicio, fim *No
}

func NovoLru(capacidade int) *Lru {
	if capacidade <= 0 {
		panic("capacidade > 0")
	}
	inicio, fim := &No{}, &No{}
	inicio.prox, fim.ant = fim, inicio
	return &Lru{capacidade, map[int]*No{}, inicio, fim}
}

func soltar(n *No) {
	n.ant.prox = n.prox
	n.prox.ant = n.ant
}

func (l *Lru) porNoFim(n *No) {
	n.ant, n.prox = l.fim.ant, l.fim
	l.fim.ant.prox = n
	l.fim.ant = n
}

func (l *Lru) Get(chave int) (int, bool) {
	n, ok := l.indice[chave]
	if !ok {
		return 0, false
	}
	soltar(n)
	l.porNoFim(n)
	return n.valor, true
}

func (l *Lru) Put(chave, valor int) {
	if n, ok := l.indice[chave]; ok {
		n.valor = valor
		soltar(n)
		l.porNoFim(n)
		return
	}
	if len(l.indice) == l.capacidade {
		velho := l.inicio.prox
		soltar(velho)
		delete(l.indice, velho.chave)
	}
	n := &No{chave: chave, valor: valor}
	l.indice[chave] = n
	l.porNoFim(n)
}

func (l *Lru) Chaves() []int {
	var chaves []int
	for n := l.inicio.prox; n != l.fim; n = n.prox {
		chaves = append(chaves, n.chave)
	}
	return chaves
}

func main() {
	cache := NovoLru(2)
	cache.Put(1, 1)
	cache.Put(2, 2)
	fmt.Println(cache.Get(1))
	cache.Put(3, 3) // descarta a 2
	fmt.Println(cache.Get(2))
	cache.Put(4, 4) // descarta a 1
	fmt.Println(cache.Get(1))
	fmt.Println("ordem:", cache.Chaves())
}
```

```output
1 true
0 false
0 false
ordem: [3 4]
```

```notes
21 = "No início, o menos recente; no fim, o mais recente."
26 = "`ant` é o motivo de a lista ser dupla."
37 = "Get também escreve: não é thread-safe."
10 = "`container/list` tem `PushFront`, `MoveToFront`, `MoveToBack` e `Back`."
55 = "Cheio: sai o menos recente."
```

```typescript name=lru.ts
class No<K, V> {
  chave: K;
  valor: V;
  // sozinho, o no aponta para si mesmo
  antes: No<K, V> = this;
  depois: No<K, V> = this;
  constructor(chave: K, valor: V) {
    this.chave = chave;
    this.valor = valor;
  }
}

class Lru<K, V> {
  readonly #capacidade: number;
  readonly #indice = new Map<K, No<K, V>>();
  // uma sentinela fecha o anel: nunca guarda dado
  readonly #anel = new No(undefined as K, undefined as V);

  constructor(capacidade: number) {
    if (capacidade <= 0) throw new RangeError("capacidade > 0");
    this.#capacidade = capacidade;
  }

  #soltar(no: No<K, V>): void {
    no.antes.depois = no.depois;
    no.depois.antes = no.antes;
  }

  #porNoFim(no: No<K, V>): void {
    no.antes = this.#anel.antes;
    no.depois = this.#anel;
    this.#anel.antes.depois = no;
    this.#anel.antes = no;
  }

  get(chave: K): V | undefined {
    const no = this.#indice.get(chave);
    if (!no) return undefined;
    this.#soltar(no);
    this.#porNoFim(no);
    return no.valor;
  }

  put(chave: K, valor: V): void {
    let no = this.#indice.get(chave);
    if (no) {
      no.valor = valor;
      this.#soltar(no);
    } else {
      if (this.#indice.size === this.#capacidade) {
        const antigo = this.#anel.depois;
        this.#soltar(antigo);
        this.#indice.delete(antigo.chave);
      }
      no = new No(chave, valor);
      this.#indice.set(chave, no);
    }
    this.#porNoFim(no);
  }

  chaves(): K[] {
    const chaves: K[] = [];
    for (let n = this.#anel.depois; n !== this.#anel; n = n.depois) {
      chaves.push(n.chave);
    }
    return chaves;
  }
}

const cache = new Lru<number, number>(2);
cache.put(1, 1);
cache.put(2, 2);
console.log("get(1) =", cache.get(1));
cache.put(3, 3); // tira o 2
console.log("get(2) =", cache.get(2));
cache.put(4, 4); // tira o 1
console.log("get(1) =", cache.get(1));
console.log("ordem:", cache.chaves());
```

```output
get(1) = 1
get(2) = undefined
get(1) = undefined
ordem: [ 3, 4 ]
```

```notes
17 = "Uma sentinela fecha o anel: nenhum `if` para lista vazia ou primeira entrada."
25 = "Por que duplamente ligada: sem `antes`, eu percorreria o anel atrás do anterior."
40 = "`get` também escreve: ele move a entrada."
51 = "Cheio: sai a entrada depois da sentinela, a menos recente."
```

```kotlin name=lru.kt
class Lru<K, V>(private val cap: Int) {
    private class No<K, V>(val k: K?, var v: V?) {
        lateinit var ant: No<K, V>
        lateinit var prox: No<K, V>
    }

    private val indice = HashMap<K, No<K, V>>()
    // sentinelas: nunca guardam dado
    private val cabeca = No<K, V>(null, null)
    private val cauda = No<K, V>(null, null)

    init {
        require(cap > 0) { "cap > 0" }
        cabeca.prox = cauda
        cauda.ant = cabeca
    }

    private fun desliga(n: No<K, V>) {
        n.ant.prox = n.prox
        n.prox.ant = n.ant
    }

    private fun noFim(n: No<K, V>) {
        n.ant = cauda.ant
        n.prox = cauda
        cauda.ant.prox = n
        cauda.ant = n
    }

    fun get(k: K): V? {
        val n = indice[k] ?: return null
        desliga(n)
        noFim(n)
        return n.v
    }

    fun put(k: K, v: V) {
        val atual = indice[k]
        if (atual != null) {
            atual.v = v
            desliga(atual)
            noFim(atual)
            return
        }
        if (indice.size == cap) {
            val velho = cabeca.prox
            desliga(velho)
            indice.remove(velho.k)
        }
        val n = No(k, v)
        indice[k] = n
        noFim(n)
    }

    override fun toString(): String =
        generateSequence(cabeca.prox) { it.prox }
            .takeWhile { it !== cauda }
            .map { it.k }.toList().toString()
}

fun main() {
    val c = Lru<Int, Int>(2)
    c.put(1, 1)
    c.put(2, 2)
    println("get(1) = ${c.get(1)}")
    c.put(3, 3) // despeja o 2
    println("get(2) = ${c.get(2)}")
    c.put(4, 4) // despeja o 1
    println("get(1) = ${c.get(1)}")
    println("ordem: $c")
}
```

```output
get(1) = 1
get(2) = null
get(1) = null
ordem: [3, 4]
```

```notes
3 = "O nó guarda os vizinhos; as sentinelas não têm chave nem valor."
57 = "Percorre da cabeça até a cauda, sem incluir as sentinelas."
```

```panel
kind = "table"
title = "Na mão x biblioteca"
caption = "Ofereça as duas e pergunte qual o entrevistador quer ver."
header = ["", "Na mão", "Pronta"]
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

# O += que perde contas {track=python}

- `n += 1` é ler, somar e gravar, e o GIL (Global Interpreter Lock, Trava Global do Interpretador) não junta os três.
- Protejo o valor compartilhado com `with lock:`, ou cada trabalhador faz a própria conta e eu somo no fim.
- Teste que passou não prova nada: forço a sobreposição e digo qual invariante o lock protege.

## ideia.md

```md
# O GIL não é o seu lock
No CPython padrão, uma thread por vez executa código Python. O GIL protege o interpretador, não o seu invariante.
- A thread pode ser trocada entre a leitura e a gravação.
- "Olhar e depois gravar" num dict compartilhado é a mesma corrida: um `with` em volta dos dois.
- Chave ausente num dict lança `KeyError`.
- Threads dividem memória. Processos não: cada um tem a própria cópia, e o resultado volta como retorno.
```

```panel
kind = "table"
title = "Qual contador"
header = ["Contador", "Quando usar", "Custo"]
rows = [
  ["`with lock:`", "Simples e correto", "Threads fazem fila no lock"],
  ["Conta própria por trabalhador", "O total só importa no fim", "Sem compartilhar, sem lock"],
]
```

## contadores.py

```python
import threading
from concurrent.futures import ThreadPoolExecutor

N, CADA = 8, 1000
largada = threading.Barrier(N)


class SemLock:
    valor = 0

    def soma(self):
        visto = self.valor      # lê
        largada.wait()          # todas leem antes de gravar
        self.valor = visto + 1  # grava


class ComLock:
    valor = 0
    lock = threading.Lock()

    def soma(self):
        with self.lock:
            self.valor += 1


def rodar(contador):
    def trabalhar():
        for _ in range(CADA):
            contador.soma()

    with ThreadPoolExecutor(N) as pool:
        for futuro in [pool.submit(trabalhar) for _ in range(N)]:
            futuro.result()
    return contador.valor


def conta_propria(_):
    total = 0
    for _ in range(CADA):
        total += 1  # local: nenhuma outra thread vê
    return total


print("sem lock:", rodar(SemLock()))
print("com lock:", rodar(ComLock()))
with ThreadPoolExecutor(N) as pool:
    print("contas próprias:", sum(pool.map(conta_propria, range(N))))
```

```output
sem lock: 1000
com lock: 8000
contas próprias: 8000
```

```notes
5 = "Uma Barrier só libera as threads quando as `N` chegaram."
13 = "Força a intercalação ruim, e a falha aparece em toda execução."
33 = "Espera cada trabalhador antes de o total ser lido."
```

## incidente-metricas.log

{{quiz:c2-incident-2}}

# O ++ que perde contas {track=go}

- `n++` é ler, somar e gravar; goroutines que o dividem perdem somas sem erro nenhum.
- Protejo o valor com `sync.Mutex`, uso `atomic.Int64` ou dou a cada goroutine a sua parcial.
- Teste que passou não prova nada: rodo com `-race` e digo qual é a invariante.

## ideia.md

```md
# Três passos que parecem um
`n++` é ler, somar e gravar.
Duas goroutines leem o mesmo valor e uma soma some, **sem panic**.
- `go run -race` e `go test -race` acusam acesso sem sincronização que aconteceu de fato naquela execução.
- Um `Load` atômico seguido de um `Store` atômico continua sendo duas operações.
- `Add` faz os três passos como um só.
```

## contadores.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

const operarios, cada = 8, 1000

func rodar(somar func()) {
	var wg sync.WaitGroup
	for range operarios {
		wg.Go(func() {
			for range cada {
				somar()
			}
		})
	}
	wg.Wait()
}

func semTrava() int64 {
	var total atomic.Int64
	var leram, fim sync.WaitGroup
	leram.Add(operarios)
	for range operarios {
		fim.Go(func() {
			visto := total.Load() // le
			leram.Done()
			leram.Wait()           // todas leem antes de escrever
			total.Store(visto + 1) // escreve
		})
	}
	fim.Wait()
	return total.Load()
}

func main() {
	fmt.Println("ler e depois gravar:", semTrava())

	var mu sync.Mutex
	comum := 0
	rodar(func() {
		mu.Lock()
		defer mu.Unlock()
		comum++
	})
	fmt.Println("mutex:", comum)

	var total atomic.Int64
	rodar(func() { total.Add(1) })
	fmt.Println("Add atomico:", total.Load())

	parciais := make([]int, operarios)
	var wg sync.WaitGroup
	for w := range operarios {
		wg.Go(func() {
			for range cada {
				parciais[w]++ // so w mexe nesta posicao
			}
		})
	}
	wg.Wait()
	soma := 0
	for _, t := range parciais {
		soma += t
	}
	fmt.Println("parciais:", soma)
}
```

```output
ler e depois gravar: 1
mutex: 8000
Add atomico: 8000
parciais: 8000
```

```notes
29 = "Cada chamada é atômica; o par não é."
31 = "Força a intercalação ruim, então a perda aparece em toda execução."
14 = "`wg.Go` inicia a goroutine e a conta: Go 1.25+."
60 = "Nada é dividido enquanto rodam; a soma vem depois do `Wait`."
```

## incidente-metricas.log

{{quiz:c2-incident-3}}

# O ++ que perde contagens {track=js-ts}

- Uma cópia de um valor compartilhado que atravessa um await envelhece, e gravá-la apaga outras somas.
- Worker threads rodam em paralelo: num SharedArrayBuffer, `n[0]++` é ler, somar e gravar, então uso `Atomics.add`.
- Teste que passou não prova nada: eu forço a sobreposição e digo a invariante.

## ideia.md

```md
# Onde a corrida mora no JavaScript
Um processo Node roda o seu código em uma **thread**: sem `await` no meio, nada separa uma leitura de uma escrita.
- Cada `await` deixa outras chamadas rodarem. O que você leu antes pode estar velho depois.
- **Worker threads** rodam ao mesmo tempo. Objetos comuns são copiados para eles; só um `SharedArrayBuffer` é compartilhado.
- Nele, `n[0]++` são três passos. `Atomics.add` é um só.
- **Conferir e depois agir** num `Map` com um `await` no meio é a mesma corrida.
```


```panel
kind = "table"
title = "Qual conserto"
header = ["Onde", "Conserto"]
rows = [
  ["Uma thread, valor na memória", "Ler e gravar depois do `await`, não em volta dele"],
  ["Uma thread, valor no banco", "Deixar o banco somar: `set n = n + 1`"],
  ["Worker threads", "`Atomics`, ou uma contagem por worker"],
]
```


## contadores.ts

```typescript
import { once } from "node:events";
import { setImmediate as ceder } from "node:timers/promises";
import { isMainThread, Worker, workerData } from "node:worker_threads";

const WORKERS = 4;
const CADA = 10_000;
type Tarefa = { celulas: Int32Array; atomico: boolean };

function somarNoWorker({ celulas, atomico }: Tarefa): void {
  if (atomico) {
    for (let i = 0; i < CADA; i++) Atomics.add(celulas, 0, 1);
    return;
  }
  const visto = Atomics.load(celulas, 0); // le
  // celulas[1] conta quem chegou: todos leem antes de escrever
  let chegaram = Atomics.add(celulas, 1, 1) + 1;
  if (chegaram === WORKERS) Atomics.notify(celulas, 1);
  while (chegaram < WORKERS) {
    Atomics.wait(celulas, 1, chegaram);
    chegaram = Atomics.load(celulas, 1);
  }
  Atomics.store(celulas, 0, visto + 1); // escreve
}

async function emWorkers(atomico: boolean): Promise<number> {
  const celulas = new Int32Array(new SharedArrayBuffer(8));
  const workerData: Tarefa = { celulas, atomico };
  const saidas = Array.from({ length: WORKERS }, () =>
    once(new Worker(new URL(import.meta.url), { workerData }),
      "exit"));
  await Promise.all(saidas);
  return Atomics.load(celulas, 0);
}

async function emUmaThread(guardaCopia: boolean): Promise<number> {
  let total = 0;
  async function somar(): Promise<void> {
    if (guardaCopia) {
      const visto = total;
      await ceder(); // as outras chamadas rodam aqui
      total = visto + 1;
    } else {
      await ceder();
      total += 1; // lê e escreve sem await no meio
    }
  }
  await Promise.all(Array.from({ length: 1000 }, somar));
  return total;
}

if (isMainThread) {
  console.log("copia atravessa o await:", await emUmaThread(true));
  console.log("sem await no meio:", await emUmaThread(false));
  console.log("le e depois grava:", await emWorkers(false));
  console.log("Atomics.add:", await emWorkers(true));
} else {
  somarNoWorker(workerData as Tarefa);
}
```

```output
copia atravessa o await: 1
sem await no meio: 1000
le e depois grava: 1
Atomics.add: 40000
```

```notes
14 = "Ler, esperar, gravar: a espera é o que deixa todo worker ler o mesmo valor."
39 = "Esta cópia já está velha quando a chamada volta."
```


## incidente-metricas.log

{{quiz:c2-incident-4}}

# O ++ que perde contagens {track=kotlin}

- `v++` é ler, somar e gravar; duas threads leem o mesmo valor e uma soma some, sem exceção.
- `@Volatile` dá visibilidade, não atomicidade: uso `@Synchronized`, `AtomicLong` ou `LongAdder`.
- Teste que passou não prova: forço a disputa e digo qual invariante o lock protege.

## ideia.md

```md
# Três passos que parecem um
`total++` são três passos: ler, somar e gravar.
- Um `@Volatile var` é visto por todas as threads, mas o `++` continua em três passos.
- `AtomicLong`: cada chamada é atômica por si.
- `LongAdder`: muita escrita; `sum()` não é retrato atômico.
- Checar e agir num mapa é a mesma corrida: `computeIfAbsent`, `merge`, `putIfAbsent`.
```

## contadores.kt

```kotlin
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicLong
import java.util.concurrent.atomic.LongAdder
import kotlin.concurrent.thread

interface Contador {
    fun soma()
    fun valor(): Long
}

class Ingenuo : Contador {
    @Volatile var v = 0L
    override fun soma() { v++ }
    override fun valor() = v
}

class Sincronizado : Contador {
    private var v = 0L
    @Synchronized override fun soma() { v++ }
    @Synchronized override fun valor() = v
}

class Atomico : Contador {
    private val v = AtomicLong()
    override fun soma() { v.incrementAndGet() }
    override fun valor() = v.get()
}

class Somador : Contador {
    private val v = LongAdder()
    override fun soma() = v.increment()
    override fun valor() = v.sum()
}

fun rodar(c: Contador, n: Int, por: Int): Long {
    val largada = CountDownLatch(1)
    val ts = List(n) {
        thread {
            largada.await()
            repeat(por) { c.soma() }
        }
    }
    largada.countDown()
    ts.forEach { it.join() }
    return c.valor()
}

fun testa(nome: String, c: Contador) {
    val esperado = 8_000_000L
    val v = rodar(c, 8, 1_000_000)
    println("$nome: " + if (v == esperado) "$v ok"
        else "perdeu incrementos")
}

fun main() {
    testa("volatile long++", Ingenuo())
    testa("synchronized", Sincronizado())
    testa("AtomicLong", Atomico())
    testa("LongAdder", Somador())
}
```

```output
volatile long++: perdeu incrementos
synchronized: 8000000 ok
AtomicLong: 8000000 ok
LongAdder: 8000000 ok
```

```notes
12 = "O ingênuo: visível para todas as threads, e ainda assim perde somas."
19 = "Um thread por vez no monitor do objeto."
39 = "Todas começam juntas: máxima disputa."
44 = "Só leio o total depois que todas terminam."
```

## incidente-metricas.log

{{quiz:c2-incident-5}}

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

# Um relógio que o teste move {track=python}

- Token bucket repõe na hora do pedido, tempo decorrido vezes taxa com teto na capacidade, e repor e gastar ficam no mesmo lock.
- Meço intervalos com `time.monotonic`, nunca com o relógio de parede, e injeto o relógio para o teste não precisar de sleep.
- O TTL (Time To Live, Tempo de Vida) guarda o prazo junto do valor, confere ao ler e varre de tempos em tempos.

## ideia.md

```md
# Um balde que se enche com o tempo
Ou há ficha, ou você espera.
- **Capacidade** é a maior rajada; **taxa** é o ritmo médio.
- Reposição preguiçosa: no pedido, soma tempo × taxa, com teto na capacidade. Nenhuma thread enche o balde.
- O relógio é uma função passada ao construtor.
- Uma chave que nunca mais é lida fica na memória se nada a varrer.
```

## balde.py

```python
import threading
import time


class Balde:
    def __init__(self, cap, por_seg, relogio=time.monotonic):
        self.cap, self.por_seg = cap, por_seg
        self.relogio = relogio  # injetado
        self.fichas, self.ultima = cap, relogio()
        self.lock = threading.Lock()

    def tenta(self):  # repõe e gasta
        with self.lock:
            agora = self.relogio()
            ganho = (agora - self.ultima) * self.por_seg
            self.fichas = min(self.cap, self.fichas + ganho)
            self.ultima = agora
            if self.fichas < 1:
                return False
            self.fichas -= 1
            return True


agora = 0.0  # relógio falso
balde = Balde(5, 2.0, relogio=lambda: agora)


def pedidos(n):  # P = passou, x = 429
    return "".join("P" if balde.tenta() else "x" for _ in range(n))


print("t=0s   ", pedidos(7))
agora += 0.5
print("t=0,5s ", pedidos(2))
agora += 60
print("t=60,5s", pedidos(7))
```

```output
t=0s    PPPPPxx
t=0,5s  Px
t=60,5s PPPPPxx
```

```notes
8 = "O programa real usa o padrão, um relógio monotônico; o teste passa o dele."
13 = "Repor e gastar juntos: senão duas threads gastam a mesma ficha."
16 = "A capacidade é o teto: 60 s parado não vale mais que 5."
```

## incidente-relogio.log

{{quiz:c3-incident-2}}

# O tempo que o teste controla {track=go}

- Um token bucket repõe na hora do pedido, tempo passado vezes a taxa, limitado à capacidade; repor e gastar usam o mesmo mutex.
- `time.Now` traz uma leitura monotônica, então `Sub` é seguro quando o relógio de parede é ajustado.
- Injeto o relógio como `func() time.Time`, para o teste avançar o tempo sem dormir.

## ideia.md

```md
# Um balde que enche com o tempo
Há ficha, ou você espera.
- **Capacidade** é a maior rajada; **taxa** é o ritmo médio.
- Reposição preguiçosa: no pedido, some tempo × taxa, limitado à capacidade. Nenhuma goroutine enche o balde.
- O relógio é uma função passada ao construtor.
- Um TTL (Time To Live) guarda o prazo junto do valor e o confere na leitura.
```

## balde.go

```go
package main

import (
	"fmt"
	"strings"
	"sync"
	"time"
)

type Balde struct {
	mu               sync.Mutex
	capacidade, taxa float64
	fichas           float64
	ultimo           time.Time
	agora            func() time.Time // injetado
}

func NovoBalde(capacidade, taxa float64,
	agora func() time.Time) *Balde {
	return &Balde{capacidade: capacidade, taxa: taxa,
		fichas: capacidade, ultimo: agora(), agora: agora}
}

func (b *Balde) Pegar() bool { // repoe e gasta
	b.mu.Lock()
	defer b.mu.Unlock()
	t := b.agora()
	ganho := t.Sub(b.ultimo).Seconds() * b.taxa
	b.fichas = min(b.capacidade, b.fichas+ganho)
	b.ultimo = t
	if b.fichas < 1 {
		return false
	}
	b.fichas--
	return true
}

func (b *Balde) Pedidos(n int) string { // P, x = 429
	var saida strings.Builder
	for range n {
		if b.Pegar() {
			saida.WriteByte('P')
		} else {
			saida.WriteByte('x')
		}
	}
	return saida.String()
}

func main() {
	relogio := time.Unix(0, 0) // relogio falso
	b := NovoBalde(5, 2, func() time.Time { return relogio })
	fmt.Println("t=0s   ", b.Pedidos(7))
	relogio = relogio.Add(500 * time.Millisecond)
	fmt.Println("t=0.5s ", b.Pedidos(2))
	relogio = relogio.Add(60 * time.Second)
	fmt.Println("t=60.5s", b.Pedidos(7))
}
```

```output
t=0s    PPPPPxx
t=0.5s  Px
t=60.5s PPPPPxx
```

```notes
15 = "O programa real passa `time.Now`; o teste passa o dele."
24 = "Repor e gastar acontecem sob o mesmo lock."
29 = "A capacidade é o teto: 60 s parado não vale mais que 5."
```

## incidente-relogio.log

{{quiz:c3-incident-3}}

# O relógio que o teste entrega {track=js-ts}

- O token bucket repõe na hora do pedido, tempo passado vezes taxa, até a capacidade; repor e gastar sem await no meio.
- `performance.now()` é monotônico; `Date.now()` segue o relógio de parede, que pode pular.
- Injeto o relógio como função, para o teste avançar o tempo sem esperar.

## ideia.md

```md
# Um balde que enche com o tempo
Tem ficha, ou você espera.
- **Capacidade** é a maior rajada; **taxa** é o ritmo médio.
- Reposição preguiçosa: no pedido, soma tempo × taxa, até a capacidade. Nenhum timer enche o balde.
- O relógio é uma função passada ao construtor, com um padrão para produção.
- Um **TTL** (Time To Live) guarda o prazo junto do valor e o confere na leitura.
```


## balde.ts

```typescript
type Relogio = () => number; // milissegundos

class Balde {
  readonly #capacidade: number;
  readonly #porMs: number;
  readonly #relogio: Relogio; // injetado
  #fichas: number;
  #ultimo: number;

  constructor(capacidade: number, porSegundo: number,
    relogio: Relogio = () => performance.now()) {
    this.#capacidade = capacidade;
    this.#porMs = porSegundo / 1000;
    this.#relogio = relogio;
    this.#fichas = capacidade;
    this.#ultimo = relogio();
  }

  tentar(): boolean { // repõe e gasta, sem await
    const agora = this.#relogio();
    const ganho = (agora - this.#ultimo) * this.#porMs;
    this.#fichas = Math.min(this.#capacidade, this.#fichas + ganho);
    this.#ultimo = agora;
    if (this.#fichas < 1) return false;
    this.#fichas -= 1;
    return true;
  }
}

let agora = 0; // relógio falso
const balde = new Balde(5, 2, () => agora);

// P = passou, x = 429
const pedidos = (n: number): string =>
  Array.from({ length: n }, () => (balde.tentar() ? "P" : "x"))
    .join("");

console.log("t=0s   ", pedidos(7));
agora += 500;
console.log("t=0.5s ", pedidos(2));
agora += 60_000;
console.log("t=60.5s", pedidos(7));
```

```output
t=0s    PPPPPxx
t=0.5s  Px
t=60.5s PPPPPxx
```

```notes
11 = "O padrão é um relógio monotônico; o teste passa o seu."
19 = "Sem `await` daqui até o fim: dois pedidos não gastam a mesma ficha."
22 = "A capacidade é o teto: 60 s parado não valem mais que 5."
```


## incidente-relogio.log

{{quiz:c3-incident-4}}

# O relógio que o teste segura {track=kotlin}

- Token bucket repõe no pedido, tempo × taxa com teto na capacidade; repor e gastar ficam no mesmo `@Synchronized`.
- O relógio é um `() -> Long` no construtor, com `System::nanoTime` por padrão, e o teste o avança sem sleep.
- Todo o código lê o tempo pelo mesmo relógio injetado.

## ideia.md

```md
# Um balde que se enche com o tempo
- **Capacidade** é a maior rajada; **taxa** é o ritmo médio.
- A reposição é calculada no pedido; nenhuma thread enche o balde.
- `nanoTime` é monotônico e serve para medir intervalos.
- Sem relógio injetado, o teste depende do relógio real.
```

## balde.kt

```kotlin
import java.util.concurrent.atomic.AtomicLong

class Balde(
    private val cap: Long,
    porSeg: Double,
    private val relogio: () -> Long = System::nanoTime,
) {
    private val porNano = porSeg / 1e9
    private var fichas = cap.toDouble()
    private var ultima = relogio()

    @Synchronized
    fun tenta(): Boolean { // repõe e gasta
        val agora = relogio()
        fichas = minOf(cap.toDouble(),
            fichas + (agora - ultima) * porNano)
        ultima = agora
        if (fichas < 1) return false
        fichas--
        return true
    }

    fun pedidos(n: Int): String = // P = passou, x = 429
        (1..n).joinToString("") {
            if (tenta()) "P" else "x"
        }
}

fun main() {
    val t = AtomicLong(0) // relógio falso
    val b = Balde(5, 2.0, t::get)
    println("t=0s    " + b.pedidos(7))
    t.addAndGet(500_000_000)       // +0,5 s
    println("t=0,5s  " + b.pedidos(2))
    t.addAndGet(60_000_000_000)    // +60 s
    println("t=60,5s " + b.pedidos(7))
}
```

```output
t=0s    PPPPPxx
t=0,5s  Px
t=60,5s PPPPPxx
```

```notes
6 = "Relógio injetado; o padrão é o real."
12 = "Repor e gastar juntos: senão duas threads gastam a mesma ficha."
15 = "O teto é a capacidade: 60 s parado não vale mais que 5."
31 = "Relógio falso: avançar é somar nanos."
```

## incidente-relogio.log

{{quiz:c3-incident-5}}

# Esperar sem gastar CPU: a fila bloqueante

- Um lock e duas condições: quem põe espera em naoCheia, quem tira espera em naoVazia, e o await solta o lock enquanto dorme.
- A condição vai num while, porque acordar não garante a condição: outra thread pode chegar antes (e em Java há despertar espúrio).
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

# Uma fila que faz esperar {track=python}

- Um lock e duas condições: quem põe espera vaga, quem tira espera item, e o `wait` solta o lock enquanto dorme.
- A checagem vai num `while`, porque acordar não a garante.
- Em produção uso `queue.Queue(maxsize=...)`; thread de requisição dá prazo ao `put` em vez de bloquear para sempre.

## ideia.md

```md
# Um lock, duas salas de espera
Um balcão de 2 bandejas: a porta é o lock, e cada banco é uma Condition.
- `with condicao:` pega o lock e o solta na saída, mesmo com exceção.
- `wait()` solta o lock enquanto a thread dorme e o retoma antes de voltar.
- Python não tem interrupção de thread: para parar um consumidor, mande um valor sentinela (`queue.Queue` também tem `shutdown()`, 3.13+).
```

```panel
kind = "flow"
title = "Outra thread fura a fila"
caption = "Com if, C1 tiraria de um deque vazio."
steps = [
  "C1: espera um item",
  "P1: põe A e dá notify",
  "C2: pega o lock primeiro e tira A",
  "C1: retoma o lock e confere no while",
]
```

## fila_limitada.py

```python
import threading
from collections import deque


class FilaLimitada:
    def __init__(self, cap):
        self.itens, self.cap = deque(), cap
        lock = threading.Lock()
        self.nao_cheia = threading.Condition(lock)
        self.nao_vazia = threading.Condition(lock)

    def put(self, item):
        with self.nao_cheia:
            while len(self.itens) == self.cap:
                self.nao_cheia.wait()
            self.itens.append(item)
            self.nao_vazia.notify()

    def get(self):
        with self.nao_vazia:
            while not self.itens:
                self.nao_vazia.wait()
            item = self.itens.popleft()
            self.nao_cheia.notify()
            return item


fila = FilaLimitada(3)
fila.put(1)
fila.put(2)
fila.get()
fila.put(3)
fila.put(4)
print("fifo:", [fila.get() for _ in range(3)])

cheia = FilaLimitada(1)
cheia.put("a")
produtor = threading.Thread(target=cheia.put, args=("b",))
produtor.start()
produtor.join(0.2)  # espera um pouco e olha
print("produtor bloqueado:", produtor.is_alive())
cheia.get()
produtor.join()

tarefas, feitas = FilaLimitada(8), []


def consumir():
    while (numero := tarefas.get()) is not None:
        feitas.append(numero)


consumidor = threading.Thread(target=consumir)
consumidor.start()
for numero in range(1, 101):
    tarefas.put(numero)
tarefas.put(None)  # sentinela: acabou o trabalho
consumidor.join()
print("soma:", sum(feitas))
```

```output
fifo: [2, 3, 4]
produtor bloqueado: True
soma: 5050
```

```notes
9 = "Duas salas de espera, uma porta: as duas condições usam o mesmo lock."
14 = "Acordar não garante vaga: outra thread pode ter furado a fila."
17 = "Um item novo: basta acordar UM consumidor."
40 = "Com prazo, o `join` volta mesmo que a thread ainda esteja rodando."
```

## armadilha.py

{{quiz:c4-trap-2}}

# Uma fila que faz esperar {track=go}

- Um mutex e dois `sync.Cond`: quem coloca espera vaga, quem tira espera item.
- `Wait` solta o lock enquanto dorme, e eu o chamo dentro de um `for`, nunca de um `if`.
- Um channel com buffer já é uma fila bloqueante; uma requisição usa `select` para não travar para sempre.

## ideia.md

```md
# Um lock, duas salas de espera
Um balcão que cabe 2 bandejas: a porta é o mutex, e cada banco é um Cond.
- `Wait` solta o lock e o pega de volta antes de retornar.
- Ao acordar, confira a condição de novo: outra goroutine pode ter chegado antes.
- `defer q.mu.Unlock()` solta o lock mesmo com panic.
- `select` com um caso `default` recusa na hora em vez de esperar.
```

## fila_limitada.go

```go
package main

import (
	"fmt"
	"sync"
	"time"
)

type Fila struct {
	mu               sync.Mutex
	temVaga, temItem *sync.Cond
	itens            []int
	capacidade       int
}

func NovaFila(capacidade int) *Fila {
	q := &Fila{capacidade: capacidade}
	q.temVaga = sync.NewCond(&q.mu)
	q.temItem = sync.NewCond(&q.mu)
	return q
}

func (q *Fila) Colocar(item int) {
	q.mu.Lock()
	defer q.mu.Unlock()
	for len(q.itens) == q.capacidade {
		q.temVaga.Wait()
	}
	q.itens = append(q.itens, item)
	q.temItem.Signal()
}

func (q *Fila) Tirar() int {
	q.mu.Lock()
	defer q.mu.Unlock()
	for len(q.itens) == 0 {
		q.temItem.Wait()
	}
	item := q.itens[0]
	q.itens = q.itens[1:]
	q.temVaga.Signal()
	return item
}

func main() {
	q := NovaFila(3)
	q.Colocar(1)
	q.Colocar(2)
	q.Tirar()
	q.Colocar(3)
	q.Colocar(4)
	fmt.Println("fifo:", q.Tirar(), q.Tirar(), q.Tirar())

	ch := make(chan string, 1) // a versao pronta
	ch <- "a"
	enviado := make(chan struct{})
	go func() {
		ch <- "b"
		close(enviado)
	}()
	select {
	case <-enviado:
		fmt.Println("produtor: terminou")
	case <-time.After(200 * time.Millisecond):
		fmt.Println("produtor: ainda bloqueado")
	}
	fmt.Println("tirou:", <-ch)
	<-enviado

	select {
	case ch <- "c":
		fmt.Println("aceito")
	default:
		fmt.Println("cheia: recusar com 429")
	}
}
```

```output
fifo: 2 3 4
produtor: ainda bloqueado
tirou: a
cheia: recusar com 429
```

```notes
19 = "Duas salas de espera, uma porta: as duas usam o mesmo mutex."
26 = "Acordar não garante vaga: outra goroutine pode ter furado a fila."
30 = "Um item novo: acordar UM consumidor basta."
71 = "Channel cheio: roda o caso `default` em vez de bloquear."
```

## armadilha.go

{{quiz:c4-trap-3}}

# Uma fila que faz esperar {track=js-ts}

- Quem põe espera vaga e quem tira espera item: cada um dorme numa promise que o outro lado resolve.
- A condição vai num `while`: entre acordar e voltar a rodar, outra chamada pode chegar antes.
- Um pedido não espera para sempre: com a fila cheia, recuso com 429.

## ideia.md

```md
# Esperar sem travar a thread
Um balcão com 2 bandejas e dois bancos: um para esperar vaga, outro para esperar bandeja.
- `await` suspende a função, não a thread: o resto continua rodando.
- Para dormir, a chamada deixa sua função `resolve` num banco; quem muda a fila chama uma.
- Resolver não roda o dorminhoco na hora. Ele volta depois que o código atual termina.
- Por isso ele confere de novo, num `while`.
```


```panel
kind = "flow"
title = "Outra chamada fura a fila"
caption = "Com if, o dorminhoco tiraria de uma fila vazia e receberia undefined."
steps = [
  "dorminhoco: espera um item",
  "produtor: põe A e o acorda",
  "furão: tira A antes de ele voltar",
  "dorminhoco: volta, confere, dorme de novo",
]
```


## fila_limitada.ts

```typescript
type Acordar = () => void;

class FilaLimitada<T> {
  readonly #itens: T[] = [];
  readonly #capacidade: number;
  // duas salas de espera: cada uma guarda quem está dormindo
  readonly #produtores: Acordar[] = [];
  readonly #consumidores: Acordar[] = [];

  constructor(capacidade: number) {
    this.#capacidade = capacidade;
  }

  async colocar(item: T): Promise<void> {
    while (this.#itens.length === this.#capacidade) {
      await new Promise<void>((ok) => this.#produtores.push(ok));
    }
    this.#itens.push(item);
    this.#consumidores.shift()?.();
  }

  async tirar(): Promise<T> {
    while (this.#itens.length === 0) {
      await new Promise<void>((ok) => this.#consumidores.push(ok));
    }
    const item = this.#itens.shift() as T;
    this.#produtores.shift()?.();
    return item;
  }

  oferecer(item: T): boolean { // nunca espera
    if (this.#itens.length === this.#capacidade) return false;
    void this.colocar(item);
    return true;
  }
}

const fila = new FilaLimitada<string>(1);
const dorminhoco = fila.tirar(); // fila vazia: ele dorme
void fila.colocar("A"); // acorda, mas ele ainda não rodou
const furao = fila.tirar(); // fura a fila e leva o A
void fila.colocar("B");
console.log("furao:", await furao, "| dorminhoco:", await dorminhoco);

await fila.colocar("C");
let entrou = false;
const produtor = fila.colocar("D").then(() => (entrou = true));
await new Promise(setImmediate);
console.log("produtor terminou:", entrou);
console.log("oferta:", fila.oferecer("E") ? "aceita" : "429");
console.log("saiu:", await fila.tirar());
await produtor;
console.log("produtor terminou:", entrou);
```

```output
furao: A | dorminhoco: B
produtor terminou: false
oferta: 429
saiu: C
produtor terminou: true
```

```notes
15 = "Acordar não garante vaga: confira de novo."
19 = "Um item novo: acordar UM consumidor basta."
32 = "Recusar cedo impede o acúmulo de crescer."
```


## armadilha.ts

{{quiz:c4-trap-4}}

# A fila que sabe esperar {track=kotlin}

- Um lock e duas condições: quem põe espera em naoCheia, quem tira em naoVazia, e o `await` solta o lock enquanto dorme.
- A condição vai num `while`, porque acordar não a garante: outra thread pode chegar antes e há despertar espúrio.
- Libero o lock no `finally` (o `withLock` já faz isso).

## ideia.md

```md
# Um lock, duas salas de espera
- `await()` solta o lock e dorme; ao acordar, a thread readquire o lock antes de seguir.
- `signal()` acorda uma thread que espera naquela condição; `signalAll()`, todas.
- Depois de mudar o estado, avise o lado que passou a poder andar.
- Confira a condição num **while**, nunca num `if`.
```

## fila_limitada.kt

```kotlin
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread
import kotlin.concurrent.withLock

class FilaLimitada<E : Any>(private val cap: Int) {
    private val itens = ArrayDeque<E>(cap)
    private val lock = ReentrantLock()
    private val naoCheia = lock.newCondition()
    private val naoVazia = lock.newCondition()

    fun put(e: E) {
        lock.lockInterruptibly()
        try {
            while (itens.size == cap) naoCheia.await()
            itens.addLast(e)
            naoVazia.signal()
        } finally {
            lock.unlock()
        }
    }

    fun take(): E {
        lock.lockInterruptibly()
        try {
            while (itens.isEmpty()) naoVazia.await()
            val e = itens.removeFirst()
            naoCheia.signal()
            return e
        } finally {
            lock.unlock()
        }
    }

    fun size(): Int = lock.withLock { itens.size }
}

fun esperandoAte(t: Thread) {
    while (t.state != Thread.State.WAITING) {
        Thread.onSpinWait()
    }
}

fun main() {
    val f = FilaLimitada<Int>(3)
    f.put(1); f.put(2); f.take()
    f.put(3); f.put(4)
    println("fifo: " + listOf(f.take(), f.take(), f.take()))

    val cheia = FilaLimitada<String>(1)
    cheia.put("a")
    val prod = thread { cheia.put("b") }
    esperandoAte(prod)
    println("produtor: ${prod.state}")
    cheia.take()
    prod.join()

    val q = FilaLimitada<Int>(8)
    val soma = AtomicLong()
    val maior = AtomicInteger()
    val postos = List(4) {
        thread {
            for (i in 1..10_000) {
                q.put(i)
                maior.accumulateAndGet(q.size(), ::maxOf)
            }
        }
    }
    val tirados = List(4) {
        thread {
            repeat(10_000) { soma.addAndGet(q.take().toLong()) }
        }
    }
    (postos + tirados).forEach { it.join() }
    val esperado = 4L * 10_000 * 10_001 / 2
    println("soma confere = ${soma.get() == esperado}," +
        " maior tamanho visto <= 8: ${maior.get() <= 8}")

    val vazia = FilaLimitada<Int>(1)
    var saiu = "pegou"
    val cons = thread {
        try {
            vazia.take()
        } catch (e: InterruptedException) {
            saiu = "interrompido"
        }
    }
    esperandoAte(cons)
    cons.interrupt()
    cons.join()
    println("take: $saiu")
}
```

```output
fifo: [2, 3, 4]
produtor: WAITING
soma confere = true, maior tamanho visto <= 8: true
take: interrompido
```

```notes
16 = "Acordar não garante vaga: confiro de novo."
18 = "Um item novo: basta acordar um consumidor."
19 = "Sem o finally, uma exceção deixaria o lock preso."
36 = "Lê o tamanho com o lock."
```

## armadilha.kt

{{quiz:c4-trap-5}}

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

# O prazo e o trabalho {track=python}

- Prazo no resultado de uma thread só encerra a espera: `future.cancel()` não para uma tarefa que já roda.
- No asyncio, o cancelamento chega à corrotina no próximo `await`, e ela para de verdade.
- Nos dois casos, o cliente do serviço lento ganha o próprio timeout.

## ideia.md

```md
# Dois tipos de prazo
- Threads: `future.result(timeout=...)` lança `TimeoutError`, e a tarefa segue rodando.
- asyncio: `asyncio.timeout(...)` cancela o que está sendo aguardado dentro do bloco.
- Fan-out ("chame três serviços e junte") precisa de uma reserva por chamada, para um fornecedor lento não derrubar a resposta.
- Chamada bloqueante sem timeout pode segurar uma thread pelo tempo que o outro lado quiser.
```

```panel
kind = "table"
title = "Quem para o quê"
header = ["Mecanismo", "O que para"]
rows = [
  ["`result(timeout=...)`", "Só a espera"],
  ["`Future.cancel()` (threads)", "Uma tarefa que não começou"],
  ["`asyncio.timeout`", "A corrotina, num `await`"],
  ["Read timeout do cliente", "A chamada de rede"],
]
```

## incidente-cotacao.log

{{quiz:c5-incident-2}}

## cotacao.py

```python
import asyncio


async def fornecedor(nome, centavos, atraso, falha=False):
    try:
        await asyncio.sleep(atraso)
        if falha:
            raise ConnectionError("503")
        return centavos, nome
    finally:
        print("saiu:", nome)


async def protegida(chamada):
    try:
        async with asyncio.timeout(0.3):
            return await chamada
    except (TimeoutError, ConnectionError):
        return None  # reserva


async def main():
    ofertas = await asyncio.gather(
        protegida(fornecedor("Rapidex", 2590, 0.08)),
        protegida(fornecedor("Barateiro", 1990, 5)),
        protegida(fornecedor("Instável", 1500, 0.05, falha=True)))
    print("melhor:", min(o for o in ofertas if o)[1])


asyncio.run(main())
```

```output
saiu: Instável
saiu: Rapidex
saiu: Barateiro
melhor: Rapidex
```

```notes
16 = "Passou de 300 ms, a chamada aguardada é cancelada e sai `TimeoutError`."
19 = "Fornecedor lento ou quebrado vira oferta vazia."
23 = "As três chamadas rodam ao mesmo tempo."
```

# O prazo viaja no contexto {track=go}

- Um `context.WithTimeout` dividido pelo fan-out dá a todas as chamadas o mesmo prazo.
- O prazo só avisa: cada chamada precisa olhar `ctx.Done()` ou repassar o `ctx`.
- A chamada que falha ou estoura vira oferta vazia, então uma loja lenta não derruba a resposta.

## ideia.md

```md
# Cancelar é cooperativo
- O contexto não mata goroutine: ele fecha o channel `Done`.
- `http.NewRequestWithContext` e `db.QueryContext` olham esse aviso por você.
- Um laço ou um `time.Sleep` seu não olha.
- `defer cancel()` libera o timer assim que você sai.
- Fan-out ("chamar três serviços e juntar") precisa de um fallback por chamada.
```

## incidente-cotacao.log

{{quiz:c5-incident-3}}

## cotacao.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"sync"
	"time"
)

type Preco struct {
	Loja     string
	Centavos int
}

func loja(ctx context.Context, nome string, centavos int,
	espera time.Duration, falha bool) (Preco, error) {
	select {
	case <-time.After(espera):
	case <-ctx.Done():
		fmt.Println(nome, "desistiu:", ctx.Err())
		return Preco{}, ctx.Err()
	}
	if falha {
		return Preco{}, errors.New("503")
	}
	return Preco{nome, centavos}, nil
}

func main() {
	chamadas := []struct {
		nome     string
		centavos int
		espera   time.Duration
		falha    bool
	}{
		{"Rapidex", 2590, 80 * time.Millisecond, false},
		{"Cheapo", 1990, 5 * time.Second, false},
		{"Flaky", 1500, 50 * time.Millisecond, true},
	}
	ctx, cancel := context.WithTimeout(
		context.Background(), 300*time.Millisecond)
	defer cancel()

	ofertas := make([]*Preco, len(chamadas))
	var wg sync.WaitGroup
	for i, c := range chamadas {
		wg.Go(func() {
			p, err := loja(ctx, c.nome, c.centavos,
				c.espera, c.falha)
			if err == nil {
				ofertas[i] = &p
			} // senao, o fallback: nenhuma oferta
		})
	}
	wg.Wait()

	var melhor *Preco
	for _, p := range ofertas {
		if p != nil && (melhor == nil || p.Centavos < melhor.Centavos) {
			melhor = p
		}
	}
	fmt.Println("melhor:", melhor.Loja)
}
```

```output
Cheapo desistiu: context deadline exceeded
melhor: Rapidex
```

```notes
20 = "É isto que faz a chamada parar: ela mesma olha o prazo."
43 = "Libera o timer mesmo quando todos respondem cedo."
52 = "Cada goroutine grava só a sua posição."
56 = "Volta por volta de 300 ms: a chamada lenta desistiu."
```

# O sinal que para a chamada {track=js-ts}

- Uma corrida contra um timer só encerra a espera: a chamada lenta continua.
- `AbortSignal.timeout(ms)` dá um prazo que a própria chamada observa.
- Cada chamada tem seu fallback, e um fornecedor lento não derruba a resposta.

## ideia.md

```md
# Cancelar é cooperativo
- Nada mata uma promise de fora: quem faz o trabalho precisa escutar.
- `fetch` e os timers de `node:timers/promises` aceitam a opção `signal` e param com ela.
- Um laço seu precisa olhar `signal.aborted` ou chamar `signal.throwIfAborted()`.
- Fan-out ("chame três serviços e junte"): `Promise.all` rejeita na primeira falha, então trate o erro dentro de cada chamada.
```


```panel
kind = "table"
title = "O que para o quê"
header = ["Mecanismo", "O que ele para"]
rows = [
  ["`Promise.race` com timer", "Só a espera"],
  ["`signal` passado à chamada", "A chamada, se ela escutar"],
  ["Timeout do servidor ou do banco", "O trabalho do outro lado"],
]
```


## incidente-cotacao.log

{{quiz:c5-incident-4}}

## cotacao.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

type Oferta = { loja: string; centavos: number };

async function cotar(loja: string, centavos: number, ms: number,
  signal: AbortSignal, falha = false): Promise<Oferta> {
  // o sinal chega na própria espera, e a espera para
  await dormir(ms, undefined, { signal });
  if (falha) throw new Error("503");
  return { loja, centavos };
}

async function protegida(loja: string,
  chamada: (sinal: AbortSignal) => Promise<Oferta>) {
  try {
    return await chamada(AbortSignal.timeout(300));
  } catch (erro) {
    console.log(loja, "desistiu:", (erro as Error).name);
    return undefined; // fallback
  }
}

const ofertas = await Promise.all([
  protegida("Rapidex", (s) => cotar("Rapidex", 2590, 80, s)),
  protegida("Barateza", (s) => cotar("Barateza", 1990, 5000, s)),
  protegida("Instavel", (s) => cotar("Instavel", 1500, 50, s, true)),
]);
const melhor = ofertas
  .filter((oferta) => oferta !== undefined)
  .toSorted((a, b) => a.centavos - b.centavos)[0];
console.log("melhor:", melhor?.loja);

// uma corrida só encerra a espera: quem perdeu continua
const atrasada = dormir(200, "tarde").then((valor) => {
  console.log("rodou mesmo assim:", valor);
});
console.log("corrida:", await Promise.race([atrasada, dormir(50, "fora")]));
```

```output
Instavel desistiu: Error
Barateza desistiu: AbortError
melhor: Rapidex
corrida: fora
rodou mesmo assim: tarde
```

```notes
8 = "A espera rejeita com `AbortError` assim que o sinal dispara."
16 = "Passados 300 ms o sinal dispara e a espera desiste."
30 = "`toSorted` devolve um array novo, do mais barato ao mais caro."
```

# O prazo e a thread {track=kotlin}

- Fan-out vai num executor próprio, com prazo por chamada e no total, e `null` como reserva.
- O prazo completa o futuro, mas a thread continua presa na chamada lenta.
- Para soltá-la, cancelo a tarefa com `cancel(true)` e configuro o read timeout do cliente HTTP.

## ideia.md

```md
# O prazo do futuro não é o prazo da thread
- `completeOnTimeout` dá o valor de reserva ao futuro; a tarefa segue rodando.
- `get` com prazo lança `TimeoutException` para quem espera, sem tocar na tarefa.
- `cancel(true)` pede a interrupção; `cancel(false)` não interrompe quem já roda.
- A interrupção é um pedido: o `sleep` a percebe; o resto do código pode perguntar com `Thread.interrupted()`.
```

## incidente-cotacao.log

{{quiz:c5-incident-5}}

## cotacao.kt

```kotlin
import java.util.concurrent.*
import java.util.concurrent.atomic.AtomicInteger

data class Preco(val quem: String, val centavos: Int)
typealias Fornecedor = () -> Preco

val interrompidas = AtomicInteger()

fun sim(q: String, c: Int, ms: Long,
    falha: Boolean): Fornecedor = {
    try {
        Thread.sleep(ms)
    } catch (e: InterruptedException) {
        interrompidas.incrementAndGet()
        throw e
    }
    check(!falha) { "503" }
    Preco(q, c)
}

fun chamar(io: ExecutorService, f: Fornecedor):
    CompletableFuture<Preco?> {
    val r = CompletableFuture<Preco?>()
    val tarefa = io.submit {
        try {
            r.complete(f())
        } catch (e: Exception) {
            r.complete(null)
        }
    }
    r.completeOnTimeout(null, 300, TimeUnit.MILLISECONDS)
    r.whenComplete { _, _ -> tarefa.cancel(true) }
    return r
}

fun melhor(io: ExecutorService,
    fs: List<Fornecedor>): Preco? {
    val futuros = fs.map { chamar(io, it) }
    CompletableFuture.allOf(*futuros.toTypedArray())
        .completeOnTimeout(null, 2, TimeUnit.SECONDS)
        .join()
    return futuros.mapNotNull { it.join() }
        .minByOrNull { it.centavos }
}

fun main() {
    var antes = 0L
    Executors.newFixedThreadPool(8).use { io ->
        val r = melhor(io, listOf(
            sim("Rapidex", 2590, 80, false),
            sim("Barateiro", 1990, 5_000, false),
            sim("Instavel", 1500, 50, true),
        ))
        println("melhor: ${r?.quem}")
        while (interrompidas.get() < 1) Thread.sleep(10)
        val n = interrompidas.get()
        println("lentas interrompidas: $n")
        antes = System.nanoTime()
    }
    val ms = (System.nanoTime() - antes) / 1_000_000
    println("close() sem esperar" +
        " a lenta: ${ms < 1000}")
}
```

```output
melhor: Rapidex
lentas interrompidas: 1
close() sem esperar a lenta: true
```

```notes
31 = "Passou de 300 ms: o futuro vira vazio."
32 = "Já terminou: nada. Ainda rodando: interrompe."
42 = "Nunca lança: cada futuro completou com um valor."
48 = "Executor próprio e limitado; o `use` fecha e espera as tarefas."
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

# Mais fundo: caches, stampedes e instâncias {track=python}

- Num LRU até o `get` escreve, então a leitura pega o mesmo lock; striping troca a ordem exata por menos disputa.
- Contra stampede, o primeiro a chegar guarda um Future para a chave e os outros esperam por ele.
- Com vários processos ou instâncias, um limite em memória é um limite por cópia: ele vai para o Redis ou o gateway.

## variantes.md

```md
# Deixar o LRU thread-safe
- **Um lock**: correto, e toda thread faz fila nele.
- **Striping** (um LRU por fatia do hash) reduz a disputa, mas só aproxima a ordem global.
- **asyncio**: a mesma ideia de single flight guarda uma `Task` por chave num dict.
```

```panel
kind = "list"
title = "Regra de bolso"
items = [
  "Lei de Little, L = λ × W: fila de 1.000 itens com consumidor de 200 itens/s faz o último esperar cerca de 5 s.",
]
```

## single_flight.py

```python
import threading
import time
from concurrent.futures import Future, ThreadPoolExecutor

idas = 0
lock = threading.Lock()
em_voo = {}  # chave -> Future da carga


def carregar(chave):  # banco lento
    global idas
    idas += 1
    time.sleep(0.3)
    return f"cliente-{chave}"


def buscar(chave):
    with lock:
        futuro = em_voo.get(chave)
        primeira = futuro is None
        if primeira:
            futuro = em_voo[chave] = Future()
    if primeira:  # a carga roda fora do lock
        try:
            futuro.set_result(carregar(chave))
        except Exception as erro:
            futuro.set_exception(erro)
        finally:
            with lock:
                del em_voo[chave]
    return futuro.result()


largada = threading.Barrier(50)


def pedido(_):
    largada.wait()
    return buscar("42")


with ThreadPoolExecutor(50) as pool:
    respostas = set(pool.map(pedido, range(50)))
print("pedidos: 50, idas ao banco:", idas)
print("respostas:", respostas)
```

```output
pedidos: 50, idas ao banco: 1
respostas: {'cliente-42'}
```

```notes
19 = "Olhar e registrar acontecem sob um lock só."
21 = "Só a primeira carrega; as outras esperam o mesmo Future."
38 = "As 50 threads pedem no mesmo instante."
```

## incidente-replicas.log

{{quiz:c6-incident-2}}

# A fundo: caches, estouros de manada e instâncias {track=go}

- Num LRU até o `Get` escreve, então um `sync.RWMutex` não ajuda; dividir em partes troca a ordem exata por menos contenção.
- Contra o estouro de manada, o primeiro a chegar registra a carga da chave e os outros esperam num channel.
- Com várias instâncias, um limite em memória é um limite por cópia: ele vai para o Redis ou o gateway.

## variantes.md

```md
# Tornando o LRU thread-safe
- **Um mutex**: correto, e toda goroutine entra na fila dele.
- **Sharding** (vários LRUs menores) reduz a contenção, mas só aproxima a ordem global.
- **Single flight**: uma carga em andamento por chave; fechar um channel acorda todos os que esperam nele.
- Lei de Little, L = λ × W: uma fila de 1.000 itens com consumidor a 200 itens/s faz o último esperar cerca de 5 s.
```

## incidente-replicas.log

{{quiz:c6-incident-3}}

## single_flight.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
	"time"
)

type chamada struct {
	pronto chan struct{}
	valor  string
}

var (
	mu    sync.Mutex
	emVoo = map[string]*chamada{}
	idas  atomic.Int64
)

func carregar(chave string) string { // banco lento
	idas.Add(1)
	time.Sleep(300 * time.Millisecond)
	return "cliente-" + chave
}

func buscar(chave string) string {
	mu.Lock()
	c, esperando := emVoo[chave]
	if !esperando {
		c = &chamada{pronto: make(chan struct{})}
		emVoo[chave] = c
	}
	mu.Unlock()
	if esperando {
		<-c.pronto
		return c.valor
	}
	defer func() {
		mu.Lock()
		delete(emVoo, chave)
		mu.Unlock()
		close(c.pronto)
	}()
	c.valor = carregar(chave)
	return c.valor
}

func main() {
	largada := make(chan struct{})
	respostas := make([]string, 50)
	var wg sync.WaitGroup
	for i := range respostas {
		wg.Go(func() {
			<-largada
			respostas[i] = buscar("42")
		})
	}
	close(largada)
	wg.Wait()
	fmt.Println("pedidos: 50, idas ao banco:", idas.Load())
	fmt.Println("primeiro e ultimo:", respostas[0], respostas[49])
}
```

```output
pedidos: 50, idas ao banco: 1
primeiro e ultimo: cliente-42 cliente-42
```

```notes
29 = "Procurar e registrar acontecem sob um só lock."
36 = "Receber de um channel fechado retorna na hora, para qualquer número de esperadores."
45 = "Só o primeiro carrega, fora do lock."
```

# Aprofundando: cache, estouro e processos {track=js-ts}

- Em uma thread, um `get` que só mexe na memória dispensa trava; um await no meio dele traz a corrida de volta.
- Contra o estouro, guardo a promise da carga antes de qualquer await, e quem chega depois espera por ela.
- Com vários processos ou instâncias, um limite em memória é um limite por cópia: ele vai para o Redis ou o gateway.

## variantes.md

```md
# Deixando o LRU seguro
- **Uma thread**: um `get` ou `put` síncrono roda inteiro. Sem trava.
- **Worker threads**: cada um tem os próprios objetos, logo o próprio cache. Para dividir um só, uma thread é a dona e responde mensagens.
- **Single flight**: o `Map` guarda promises, e a entrada sai quando a carga termina.
- Lei de Little, L = λ × W: fila de 1.000 itens com consumidor a 200 itens/s faz o último esperar uns 5 s.
```


## incidente-replicas.log

{{quiz:c6-incident-4}}

## single_flight.ts

```typescript
import { setTimeout as dormir } from "node:timers/promises";

let viagens = 0;
const emVoo = new Map<string, Promise<string>>();

async function carregar(id: string): Promise<string> { // banco lento
  viagens += 1;
  await dormir(100);
  return `cliente-${id}`;
}

function buscarUmaVez(id: string): Promise<string> {
  let pendente = emVoo.get(id);
  if (!pendente) {
    // guardada antes que outro rode: nenhum await acima
    pendente = carregar(id).finally(() => emVoo.delete(id));
    emVoo.set(id, pendente);
  }
  return pendente;
}

async function ingenua(id: string): Promise<string> {
  const pendente = emVoo.get(id); // confere...
  await dormir(10); // um log, digamos: os outros conferem também
  if (pendente) return pendente;
  const nova = carregar(id); // ...e age depois
  emVoo.set(id, nova);
  return nova;
}

async function rodar(busca: (id: string) => Promise<string>) {
  viagens = 0;
  emVoo.clear();
  await Promise.all(Array.from({ length: 50 }, () => busca("42")));
  return viagens;
}

console.log("pedidos: 50, idas ao banco:", await rodar(buscarUmaVez));
console.log("confere, await, grava:", await rodar(ingenua));
```

```output
pedidos: 50, idas ao banco: 1
confere, await, grava: 50
```

```notes
16 = "O `finally` tira a entrada tanto no sucesso quanto na falha."
24 = "Enquanto esta chamada dorme, as outras 49 também acham o mapa vazio."
```

# Mais fundo: cache, estouro e várias instâncias {track=kotlin}

- Num LRU o read-write lock não ajuda, porque o get também escreve; striping vira um LRU aproximado.
- Contra stampede, guardo o futuro da carga com `computeIfAbsent`: uma ida ao banco por chave.
- Com várias instâncias, o balde vai para o Redis ou o gateway, senão o limite se multiplica pelos pods.

## variantes.md

```md
# Deixar o LRU thread-safe
- **Lock único**: correto, mas serializa tudo.
- **Striping**: um LRU por fatia do hash, cada um com sua fração da capacidade e seu lock.
- O **single-flight** guarda o futuro em voo, e os outros pedidos esperam o mesmo resultado.
- Um futuro que falhou continua falhado para quem o pegar.
- **Jitter**: some um valor aleatório ao TTL para espalhar os vencimentos.
```

## incidente-replicas.log

{{quiz:c6-incident-5}}

## single_flight.kt

```kotlin
import java.util.concurrent.*
import java.util.concurrent.atomic.AtomicInteger
import kotlin.concurrent.thread

val idas = AtomicInteger()
val io: ExecutorService = Executors.newFixedThreadPool(4)
val emVoo =
    ConcurrentHashMap<String, CompletableFuture<String>>()

fun carregar(id: String): String { // banco lento
    idas.incrementAndGet()
    Thread.sleep(100)
    return "cliente-$id"
}

fun iniciar(id: String): CompletableFuture<String> =
    CompletableFuture.supplyAsync({ carregar(id) }, io)

fun buscar(id: String): CompletableFuture<String> =
    emVoo.computeIfAbsent(id) { iniciar(it) }

val todasChecaram = CyclicBarrier(50)

fun ingenuo(id: String): CompletableFuture<String> {
    val f = emVoo[id] // checa...
    todasChecaram.await() // força a sobreposição
    // ...e age depois
    return f ?: iniciar(id).also { emVoo[id] = it }
}

fun rodar(
    busca: (String) -> CompletableFuture<String>,
): Int {
    idas.set(0)
    emVoo.clear()
    val largada = CountDownLatch(1)
    val ts = List(50) {
        thread {
            largada.await()
            busca("42").join()
        }
    }
    largada.countDown()
    ts.forEach { it.join() }
    return idas.get()
}

fun main() {
    val idasAoBanco = rodar(::buscar)
    println("pedidos: 50, idas ao banco: $idasAoBanco")
    val n = rodar(::ingenuo)
    println("get-depois-put, idas: " +
        if (n > 1) "mais de 1" else "1")
    io.shutdown()
}
```

```output
pedidos: 50, idas ao banco: 1
get-depois-put, idas: mais de 1
```

```notes
20 = "Atômico por chave: só a 1ª thread cria o futuro."
40 = "Todas esperam o futuro e recebem o mesmo valor."
```
