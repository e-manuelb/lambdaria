+++
title = "Heap, busca binária e DP"
npc = "Arqueira Noriko"
hello = [
  "Qual o arco mais leve que alcança o alvo? Não testo um por um.",
  "Se o de 15 kg alcança, qualquer arco mais forte também alcança. Então corto ao meio.",
]
after = "Monotonia, dois heaps e um infinito que não estoura. Bom tiro."

[techniques.binary-search-on-answer]
name = "Busca binária na resposta"
desc = "Se serve(x) vale para x e todo valor maior, ache o menor x cortando ao meio o intervalo de respostas."

[techniques.two-heaps]
name = "Dois heaps na mediana"
desc = "Heap de máximo com a metade de baixo e de mínimo com a de cima, equilibrados: a mediana fica nos topos."

[techniques.infinity-plus-one]
name = "Infinito = valor + 1"
desc = "No Coin Change, marque o impossível com valor + 1: nenhuma resposta real chega lá, e somar 1 a ele é seguro."
+++

# Heap de tamanho k: o pior dos melhores

- Para os k maiores, um heap de mínimo com no máximo k itens: o topo é o pior dos melhores e sai quando chega alguém maior.
- Custa O(n log k) de tempo e O(k) de memória, contra O(n log n) e O(n) de ordenar tudo; por isso serve para fluxo.
- Heap só sai em ordem tirando o topo. A `PriorityQueue` do Java não é thread-safe.

## ideia.md

```md
# Heap: o pior dos melhores
Heap é uma árvore guardada num array: o pai é menor que os filhos, então o menor fica no topo.
Olhar o topo custa O(1). Inserir e tirar o topo custam O(log n): só um caminho da árvore muda.
**Para os k maiores: heap de MÍNIMO com no máximo k itens.** O topo é o pior dos melhores e é quem sai quando chega alguém maior.
Custo: O(n log k) de tempo e O(k) de memória.
Sempre o heap do tipo oposto ao pedido: k maiores ou mais frequentes, mínimo; k menores ou mais próximos, máximo.
```

```notes
2 = "Em array, os filhos de i ficam em 2i + 1 e 2i + 2, e o pai em (i - 1) / 2. Sem ponteiros."
5 = "Ordenar tudo custa O(n log n). Para só o k-ésimo, o quickselect dá O(n) em média."
```

```panel
kind = "table"
title = "O enunciado diz → pense em"
caption = "Este é o mapa do mestre inteiro."
header = ["O enunciado diz", "Pense em"]
rows = [
  ["k maiores, mais frequentes", "heap de tamanho k"],
  ["mediana de um fluxo", "dois heaps"],
  ["mescle k listas ordenadas", "heap com a cabeça de cada lista"],
  ["menor capacidade que...", "busca binária na resposta"],
  ["de quantas formas, mínimo de...", "DP (Dynamic Programming, Programação Dinâmica)"],
]
```

## TopLentos.java

```java
import java.util.*;

public class TopLentos {
    record Chamada(String rota, int ms) {}

    public static void main(String[] args) {
        Chamada[] fluxo = {
            new Chamada("/extrato", 120),
            new Chamada("/login", 45),
            new Chamada("/pix", 310),
            new Chamada("/saldo", 30),
            new Chamada("/boleto", 210),
            new Chamada("/perfil", 60),
            new Chamada("/pix", 95),
            new Chamada("/extrato", 180),
        };
        int k = 3;
        PriorityQueue<Chamada> top = new PriorityQueue<>(
            Comparator.comparingInt(Chamada::ms));
        for (Chamada c : fluxo) {
            top.offer(c);
            if (top.size() > k) top.poll();
        }
        List<Chamada> lentas = new ArrayList<>();
        while (!top.isEmpty()) lentas.add(top.poll());
        Collections.reverse(lentas);
        for (Chamada c : lentas)
            System.out.println(c.rota() + " " + c.ms());
    }
}
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
19 = "Sem comparador ao contrário, a PriorityQueue é de mínimo. Comparator.reverseOrder() a vira de máximo."
22 = "Sai o mais rápido dos lentos: o topo do heap de mínimo."
25 = "Só poll() sai em ordem. println(top) mostraria a ordem do array interno."
```

```rust name=toplentos.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let fluxo = [
        ("/extrato", 120),
        ("/login", 45),
        ("/pix", 310),
        ("/saldo", 30),
        ("/boleto", 210),
        ("/perfil", 60),
        ("/pix", 95),
        ("/extrato", 180),
    ];
    let k = 3;
    let mut top = BinaryHeap::new();
    for (rota, ms) in fluxo {
        top.push(Reverse((ms, rota)));
        if top.len() > k {
            top.pop();
        }
    }
    for Reverse((ms, rota)) in top.into_sorted_vec() {
        println!("{rota} {ms}");
    }
}
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
18 = "`Reverse` inverte o heap de máximo: o topo vira o menor."
20 = "Sai o mais rápido dos lentos: o topo do heap de mínimo."
23 = "`into_sorted_vec` põe o mais lento primeiro. Iterar o heap mostra a ordem do array interno."
```

```python name=toplentos.py
import heapq

fluxo = [
    ("/extrato", 120),
    ("/login", 45),
    ("/pix", 310),
    ("/saldo", 30),
    ("/boleto", 210),
    ("/perfil", 60),
    ("/pix", 95),
    ("/extrato", 180),
]
k = 3
topo = []
for rota, ms in fluxo:
    heapq.heappush(topo, (ms, rota))
    if len(topo) > k:
        heapq.heappop(topo)
for ms, rota in sorted(topo, reverse=True):
    print(rota, ms)
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
16 = "O `heapq` mantém um heap de mínimo: a menor tupla fica no índice 0, e `ms` é comparado primeiro."
18 = "Sai o mais rápido dos lentos: o topo do heap de mínimo."
19 = "O `sorted` devolve uma cópia ordenada, do mais lento para o mais rápido. Percorrer a própria lista mostra a ordem interna do heap."
```

```typescript name=top-lentos.ts
class Heap<T> {
  readonly itens: T[] = [];
  readonly antes: (a: T, b: T) => boolean;

  constructor(antes: (a: T, b: T) => boolean) {
    this.antes = antes;
  }

  push(item: T): void {
    let i = this.itens.length;
    while (i > 0 && this.antes(item, this.itens[(i - 1) >> 1])) {
      this.itens[i] = this.itens[(i - 1) >> 1];
      i = (i - 1) >> 1;
    }
    this.itens[i] = item;
  }

  pop(): T {
    const topo = this.itens[0];
    const ultimo = this.itens.pop()!;
    if (this.itens.length === 0) return topo;
    let i = 0;
    while (2 * i + 1 < this.itens.length) {
      let filho = 2 * i + 1;
      const direito = filho + 1;
      if (direito < this.itens.length && this.antes(this.itens[direito], this.itens[filho])) filho = direito;
      if (!this.antes(this.itens[filho], ultimo)) break;
      this.itens[i] = this.itens[filho];
      i = filho;
    }
    this.itens[i] = ultimo;
    return topo;
  }
}

type Chamada = { rota: string; ms: number };

const fluxo: Chamada[] = [
  { rota: "/extrato", ms: 120 },
  { rota: "/login", ms: 45 },
  { rota: "/pix", ms: 310 },
  { rota: "/saldo", ms: 30 },
  { rota: "/boleto", ms: 210 },
  { rota: "/perfil", ms: 60 },
  { rota: "/pix", ms: 95 },
  { rota: "/extrato", ms: 180 },
];
const k = 3;
const top = new Heap<Chamada>((a, b) => a.ms < b.ms);
for (const chamada of fluxo) {
  top.push(chamada);
  if (top.itens.length > k) top.pop();
}
const lentas: Chamada[] = [];
while (top.itens.length > 0) lentas.unshift(top.pop());
for (const { rota, ms } of lentas) console.log(`${rota} ${ms}`);
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
1 = "O JavaScript não traz heap pronto. A função recebida decide quem sobe ao topo."
52 = "O mais rápido dos lentos sai: é o topo do heap de mínimo."
55 = "Só o `pop()` sai em ordem. Imprimir `top.itens` mostraria a ordem interna do array."
```

```go name=top_lentos.go
package main

import (
	"container/heap"
	"fmt"
	"slices"
)

type Chamada struct {
	rota string
	ms   int
}

type heapMin []Chamada

func (h heapMin) Len() int           { return len(h) }
func (h heapMin) Less(i, j int) bool { return h[i].ms < h[j].ms }
func (h heapMin) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *heapMin) Push(x any)        { *h = append(*h, x.(Chamada)) }

func (h *heapMin) Pop() any {
	old := *h
	x := old[len(old)-1]
	*h = old[:len(old)-1]
	return x
}

func main() {
	fluxo := []Chamada{
		{"/extrato", 120},
		{"/login", 45},
		{"/pix", 310},
		{"/saldo", 30},
		{"/boleto", 210},
		{"/perfil", 60},
		{"/pix", 95},
		{"/extrato", 180},
	}
	const k = 3
	top := &heapMin{}
	for _, c := range fluxo {
		heap.Push(top, c)
		if top.Len() > k {
			heap.Pop(top)
		}
	}
	var lentas []Chamada
	for top.Len() > 0 {
		lentas = append(lentas, heap.Pop(top).(Chamada))
	}
	for _, c := range slices.Backward(lentas) {
		fmt.Println(c.rota, c.ms)
	}
}
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
17 = "`container/heap` deixa no topo o menor segundo `Less`. Com `>`, vira heap de máximo."
44 = "Sai o mais rápido dos lentos: o topo do heap de mínimo."
51 = "Só `heap.Pop` sai em ordem. Imprimir `*top` mostraria a ordem interna do slice."
```

```kotlin name=toplentos.kt
import java.util.PriorityQueue

data class Chamada(val rota: String, val ms: Int)

fun main() {
    val fluxo = listOf(
        Chamada("/extrato", 120),
        Chamada("/login", 45),
        Chamada("/pix", 310),
        Chamada("/saldo", 30),
        Chamada("/boleto", 210),
        Chamada("/perfil", 60),
        Chamada("/pix", 95),
        Chamada("/extrato", 180),
    )
    val k = 3
    val top = PriorityQueue<Chamada>(compareBy { it.ms })
    for (c in fluxo) {
        top.offer(c)
        if (top.size > k) top.poll()
    }
    val lentas = List(top.size) { top.poll() }.asReversed()
    for (c in lentas) println("${c.rota} ${c.ms}")
}
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
17 = "A PriorityQueue é de mínimo: compareBy ordena pelo tempo. compareByDescending a viraria de máximo."
20 = "Sai o mais rápido dos lentos: o topo do heap de mínimo."
22 = "Só poll() sai em ordem. println(top) mostraria a ordem do array interno."
```

```ruby name=top_lentos.rb
class HeapMinimo
  def initialize(&criterio)
    @criterio = criterio
    @itens = []
  end

  def size = @itens.size
  def peek = @itens.first

  def push(elemento)
    @itens << elemento
    subir(size - 1)
    self
  end

  def pop
    return if @itens.empty?

    trocar(0, size - 1)
    topo = @itens.pop
    descer(0)
    topo
  end

  private

  def subir(pos)
    pai = (pos - 1) / 2
    return unless pos.positive? && menor?(pos, pai)

    trocar(pos, pai)
    subir(pai)
  end

  def descer(pos)
    filho = [(2 * pos) + 1, (2 * pos) + 2].select { it < size }
                                          .min_by { @criterio.call(@itens[it]) }
    return unless filho && menor?(filho, pos)

    trocar(pos, filho)
    descer(filho)
  end

  def menor?(este, outro)
    @criterio.call(@itens[este]) < @criterio.call(@itens[outro])
  end

  def trocar(este, outro)
    @itens[este], @itens[outro] = @itens[outro], @itens[este]
  end
end

Chamada = Data.define(:rota, :ms)

fluxo = [
  ["/extrato", 120], ["/login", 45], ["/pix", 310], ["/saldo", 30],
  ["/boleto", 210], ["/perfil", 60], ["/pix", 95], ["/extrato", 180]
].map { Chamada.new(*it) }

k = 3
topo = HeapMinimo.new(&:ms)
fluxo.each do |c|
  topo.push(c)
  topo.pop if topo.size > k
end
lentas = Array.new(topo.size) { topo.pop }.reverse
lentas.each { puts "#{it.rota} #{it.ms}" }
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
61 = "O bloco diz o que comparar: com ms é um min-heap. Com -ms seria um max-heap."
64 = "Sai a mais rápida das lentas: o topo do min-heap."
66 = "Só o pop sai em ordem. O array interno é ordenado só em parte."
```

```csharp name=TopLentos.cs
Chamada[] fluxo =
[
    new("/extrato", 120),
    new("/login", 45),
    new("/pix", 310),
    new("/saldo", 30),
    new("/boleto", 210),
    new("/perfil", 60),
    new("/pix", 95),
    new("/extrato", 180),
];
var k = 3;
var top = new PriorityQueue<Chamada, int>();
foreach (var c in fluxo)
{
    top.Enqueue(c, c.Ms);
    if (top.Count > k) top.Dequeue();
}
var lentas = new List<Chamada>();
while (top.Count > 0) lentas.Add(top.Dequeue());
lentas.Reverse();
foreach (var c in lentas)
    Console.WriteLine($"{c.Rota} {c.Ms}");

record Chamada(string Rota, int Ms);
```

```output
/pix 310
/boleto 210
/extrato 180
```

```notes
13 = "A prioridade vai separada do item: com ms é um min-heap. Para max-heap, passe um comparador invertido."
17 = "Sai o mais rápido dos lentos: o topo do min-heap."
20 = "Só o Dequeue sai em ordem. UnorderedItems não garante ordem nenhuma."
```

```panel
kind = "list"
track = "java"
title = "Na vida real"
items = [
  "No Java, o `ScheduledThreadPoolExecutor` guarda as tarefas num heap pelo instante de execução: o próximo job é o topo.",
  "Top 10 endpoints mais lentos por janela de tempo: este mesmo código, com k = 10.",
  "A `PriorityQueue` do Java não é thread-safe: use `PriorityBlockingQueue`.",
]
```

```panel
kind = "list"
track = "kotlin"
title = "Na vida real"
items = [
  "Na JVM, o `ScheduledThreadPoolExecutor` guarda as tarefas num heap pelo instante de execução: o próximo job é o topo.",
  "Top 10 endpoints mais lentos por janela de tempo: este mesmo código, com k = 10.",
  "A `java.util.PriorityQueue`, usada no Kotlin, não é thread-safe: use `PriorityBlockingQueue`.",
]
```

```panel
kind = "list"
track = "csharp"
title = "Na vida real"
items = [
  "No .NET, a `PriorityQueue<TElement, TPriority>` é um min-heap pela prioridade, guardado num array com 4 filhos por nó.",
  "Top 10 endpoints mais lentos por janela de tempo: este mesmo código, com k = 10.",
  "A `PriorityQueue` do .NET não é thread-safe: proteja com `lock`, ou use `Channel.CreateUnboundedPrioritized`.",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# Dois heaps: a mediana que anda

- Mediana de um fluxo: heap de máximo com a metade de baixo, heap de mínimo com a de cima; o baixo tem o mesmo tamanho ou 1 a mais.
- Cada add passa pelo baixo, manda o maior para o alto e reequilibra: O(log n) por inserção, mediana em O(1) olhando os topos.
- A média dos topos é convertida antes de somar: dois inteiros enormes somados podem estourar.
- Em produção, percentil de latência usa histograma aproximado de memória fixa, não dois heaps que guardam tudo.

## MedianFinder.java

```java
import java.util.*;

public class MedianFinder {
    private final PriorityQueue<Integer> baixo =
        new PriorityQueue<>(Comparator.reverseOrder());
    private final PriorityQueue<Integer> alto =
        new PriorityQueue<>();

    void addNum(int x) {
        baixo.offer(x);
        alto.offer(baixo.poll());
        if (alto.size() > baixo.size())
            baixo.offer(alto.poll());
    }

    double findMedian() {
        if (baixo.size() > alto.size())
            return baixo.peek();
        return (baixo.peek() + (long) alto.peek()) / 2.0;
    }

    public static void main(String[] args) {
        MedianFinder mf = new MedianFinder();
        StringBuilder sb = new StringBuilder("medianas:");
        for (int x : new int[] {5, 15, 1, 3}) {
            mf.addNum(x);
            sb.append(' ').append(mf.findMedian());
        }
        System.out.println(sb);
    }
}
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
11 = "Garante que tudo de baixo é menor ou igual a tudo de cima."
19 = "Dois MAX_VALUE somados em int dão a volta e viram negativo."
```

```rust name=medianfinder.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct MedianFinder {
    baixo: BinaryHeap<i32>,
    alto: BinaryHeap<Reverse<i32>>,
}

impl MedianFinder {
    fn adicionar(&mut self, x: i32) {
        self.baixo.push(x);
        let top = self.baixo.pop().unwrap();
        self.alto.push(Reverse(top));
        if self.alto.len() > self.baixo.len() {
            let Reverse(v) = self.alto.pop().unwrap();
            self.baixo.push(v);
        }
    }

    fn mediana(&self) -> f64 {
        let l = *self.baixo.peek().unwrap();
        if self.baixo.len() > self.alto.len() {
            return l as f64;
        }
        let Reverse(h) = *self.alto.peek().unwrap();
        (l as i64 + h as i64) as f64 / 2.0
    }
}

fn main() {
    let mut mf = MedianFinder { baixo: BinaryHeap::new(), alto: BinaryHeap::new() };
    let mut linha = String::from("medianas:");
    for x in [5, 15, 1, 3] {
        mf.adicionar(x);
        linha += &format!(" {:?}", mf.mediana());
    }
    println!("{linha}");
}
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
13 = "Garante que tudo de baixo é menor ou igual a tudo de cima."
26 = "Dois `i32::MAX` somados em `i32` estouram: alargue para `i64` antes."
```

```python name=medianfinder.py
import heapq


class MedianFinder:
    def __init__(self):
        self.baixo = []  # metade de baixo, negada: age como heap de maximo
        self.alto = []  # metade de cima, um heap de minimo

    def adicionar(self, x):
        heapq.heappush(self.baixo, -x)
        heapq.heappush(self.alto, -heapq.heappop(self.baixo))
        if len(self.alto) > len(self.baixo):
            heapq.heappush(self.baixo, -heapq.heappop(self.alto))

    def mediana(self):
        if len(self.baixo) > len(self.alto):
            return float(-self.baixo[0])
        return (-self.baixo[0] + self.alto[0]) / 2


mf = MedianFinder()
linha = "medianas:"
for x in [5, 15, 1, 3]:
    mf.adicionar(x)
    linha += f" {mf.mediana()}"
print(linha)
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
11 = "Garante que tudo em baixo é menor ou igual a tudo em alto. Os sinais de menos fazem um heap de mínimo agir como de máximo."
18 = "O `int` do Python não estoura, então os dois topos podem ser somados como estão. `/` sempre dá float."
```

```typescript name=mediana.ts
class Heap<T> {
  readonly itens: T[] = [];
  readonly antes: (a: T, b: T) => boolean;

  constructor(antes: (a: T, b: T) => boolean) {
    this.antes = antes;
  }

  push(item: T): void {
    let i = this.itens.length;
    while (i > 0 && this.antes(item, this.itens[(i - 1) >> 1])) {
      this.itens[i] = this.itens[(i - 1) >> 1];
      i = (i - 1) >> 1;
    }
    this.itens[i] = item;
  }

  pop(): T {
    const topo = this.itens[0];
    const ultimo = this.itens.pop()!;
    if (this.itens.length === 0) return topo;
    let i = 0;
    while (2 * i + 1 < this.itens.length) {
      let filho = 2 * i + 1;
      const direito = filho + 1;
      if (direito < this.itens.length && this.antes(this.itens[direito], this.itens[filho])) filho = direito;
      if (!this.antes(this.itens[filho], ultimo)) break;
      this.itens[i] = this.itens[filho];
      i = filho;
    }
    this.itens[i] = ultimo;
    return topo;
  }
}

const baixo = new Heap<number>((a, b) => a > b); // máximo
const alto = new Heap<number>((a, b) => a < b); // mínimo

function adicionar(x: number): void {
  baixo.push(x);
  alto.push(baixo.pop());
  if (alto.itens.length > baixo.itens.length) baixo.push(alto.pop());
}

function mediana(): number {
  if (baixo.itens.length > alto.itens.length) return baixo.itens[0];
  return (baixo.itens[0] + alto.itens[0]) / 2;
}

const medianas = [5, 15, 1, 3].map((x) => {
  adicionar(x);
  return mediana().toFixed(1);
});
console.log(`medianas: ${medianas.join(" ")}`);
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
41 = "Garante que tudo no baixo é menor ou igual a tudo no alto."
47 = "`number` é um float de 64 bits: somar dois topos grandes não dá a volta para negativo."
```

```go name=mediana.go
package main

import (
	"container/heap"
	"fmt"
	"sort"
)

type heapMin struct{ sort.IntSlice }

func (h *heapMin) Push(x any) { h.IntSlice = append(h.IntSlice, x.(int)) }

func (h *heapMin) Pop() any {
	n := len(h.IntSlice) - 1
	x := h.IntSlice[n]
	h.IntSlice = h.IntSlice[:n]
	return x
}

type heapMax struct{ heapMin }

func (h *heapMax) Less(i, j int) bool {
	return h.IntSlice[i] > h.IntSlice[j]
}

type Mediana struct {
	baixo heapMax
	alto  heapMin
}

func (m *Mediana) adicionar(x int) {
	heap.Push(&m.baixo, x)
	heap.Push(&m.alto, heap.Pop(&m.baixo))
	if m.alto.Len() > m.baixo.Len() {
		heap.Push(&m.baixo, heap.Pop(&m.alto))
	}
}

func (m *Mediana) mediana() float64 {
	l := float64(m.baixo.IntSlice[0])
	if m.baixo.Len() > m.alto.Len() {
		return l
	}
	return (l + float64(m.alto.IntSlice[0])) / 2
}

func main() {
	m := &Mediana{}
	linha := "medianas:"
	for _, x := range []int{5, 15, 1, 3} {
		m.adicionar(x)
		linha += fmt.Sprintf(" %.1f", m.mediana())
	}
	fmt.Println(linha)
}
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
33 = "Garante que tudo de baixo é menor ou igual a tudo de cima."
44 = "Convertidos antes de somar: em `int`, dois `math.MaxInt` dão a volta e viram -2."
```

```kotlin name=medianfinder.kt
import java.util.PriorityQueue

class MedianFinder {
    private val baixo = PriorityQueue<Int>(reverseOrder())
    private val alto = PriorityQueue<Int>()

    fun addNum(x: Int) {
        baixo.offer(x)
        alto.offer(baixo.poll())
        if (alto.size > baixo.size) baixo.offer(alto.poll())
    }

    fun findMedian(): Double {
        if (baixo.size > alto.size) return baixo.peek().toDouble()
        return (baixo.peek().toLong() + alto.peek()) / 2.0
    }
}

fun main() {
    val mf = MedianFinder()
    val medianas = intArrayOf(5, 15, 1, 3).map {
        mf.addNum(it)
        mf.findMedian()
    }
    println("medianas: ${medianas.joinToString(" ")}")
}
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
9 = "Garante que tudo de baixo é menor ou igual a tudo de cima."
15 = "Dois Int.MAX_VALUE somados em Int dão a volta e viram negativo: converta para Long antes."
```

```ruby name=median_finder.rb
class HeapMinimo
  def initialize(&criterio)
    @criterio = criterio
    @itens = []
  end

  def size = @itens.size
  def peek = @itens.first

  def push(elemento)
    @itens << elemento
    subir(size - 1)
    self
  end

  def pop
    return if @itens.empty?

    trocar(0, size - 1)
    topo = @itens.pop
    descer(0)
    topo
  end

  private

  def subir(pos)
    pai = (pos - 1) / 2
    return unless pos.positive? && menor?(pos, pai)

    trocar(pos, pai)
    subir(pai)
  end

  def descer(pos)
    filho = [(2 * pos) + 1, (2 * pos) + 2].select { it < size }
                                          .min_by { @criterio.call(@itens[it]) }
    return unless filho && menor?(filho, pos)

    trocar(pos, filho)
    descer(filho)
  end

  def menor?(este, outro)
    @criterio.call(@itens[este]) < @criterio.call(@itens[outro])
  end

  def trocar(este, outro)
    @itens[este], @itens[outro] = @itens[outro], @itens[este]
  end
end

class Mediana
  def initialize
    @baixo = HeapMinimo.new(&:-@) # metade menor
    @alto = HeapMinimo.new { it } # metade maior
  end

  def adicionar(valor)
    @baixo.push(valor)
    @alto.push(@baixo.pop)
    @baixo.push(@alto.pop) if @alto.size > @baixo.size
  end

  def mediana
    return @baixo.peek.to_f if @baixo.size > @alto.size

    (@baixo.peek + @alto.peek).fdiv(2)
  end
end

med = Mediana.new
medianas = [5, 15, 1, 3].map do |x|
  med.adicionar(x)
  med.mediana
end
puts "medianas: #{medianas.join(" ")}"
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
61 = "Garante que tudo em baixo é menor ou igual a tudo em alto."
68 = "fdiv divide como Float; / entre dois Integer jogaria as casas fora."
```

```csharp name=MedianFinder.cs
using System.Globalization;

var mf = new MedianFinder();
var saida = "medianas:";
foreach (var x in new[] { 5, 15, 1, 3 })
{
    mf.AddNum(x);
    var m = mf.FindMedian();
    saida += " "
        + m.ToString("F1", CultureInfo.InvariantCulture);
}
Console.WriteLine(saida);

class MedianFinder
{
    private readonly PriorityQueue<int, int> baixo =
        new(Comparer<int>.Create((a, b) => b.CompareTo(a)));
    private readonly PriorityQueue<int, int> alto = new();

    public void AddNum(int x)
    {
        baixo.Enqueue(x, x);
        var maior = baixo.Dequeue();
        alto.Enqueue(maior, maior);
        if (alto.Count > baixo.Count)
        {
            var menor = alto.Dequeue();
            baixo.Enqueue(menor, menor);
        }
    }

    public double FindMedian()
    {
        if (baixo.Count > alto.Count)
            return baixo.Peek();
        return (baixo.Peek() + (long)alto.Peek()) / 2.0;
    }
}
```

```output
medianas: 5.0 10.0 5.0 4.0
```

```notes
24 = "Garante que tudo em baixo é menor ou igual a tudo em alto."
36 = "Dois int.MaxValue somados em int dão a volta e ficam negativos."
```

```panel
kind = "flow"
title = "Entram 5, 15, 1, 3"
caption = "Mediana = topos: 5, 10, 5 e (3 + 5) / 2 = 4."
steps = [
  "5",
  "15",
  "1",
  "3",
]
```

```panel
kind = "list"
title = "A memória"
items = [
  "Os dois heaps guardam todo valor do fluxo: memória O(n), crescendo sem parar.",
  "Em escala, percentis saem de estruturas aproximadas, como histogramas, de memória fixa.",
]
```

## incidente-percentil.log

{{quiz:c2-incident-1}}

# Busca binária na resposta

- Se "dá com X" vale para X e para todo valor maior, procuro o menor X cortando o intervalo de respostas ao meio. Nem precisa existir array.
- Cada palpite roda uma simulação serve(x) de O(n), e são O(log intervalo) palpites. No Koko: O(n log maior pilha).
- Os limites saem do problema: Koko vai de 1 à maior pilha; Ship Within D Days vai do maior pacote à soma.
- Um modelo só: [lo, hi) com mid = lo + (hi - lo) / 2. Serve, hi = mid. Não serve, lo = mid + 1. Termina porque o intervalo perde 1 a cada volta.
- Produção: o menor número de réplicas que cumpre o SLA (Service Level Agreement, Acordo de Nível de Serviço) é a mesma forma, com o teste de carga como serve(x).

## ideia.md

```md
# Busca binária na resposta
Se "dá com X" vale para X e para todo valor maior, procure o menor X.
Como o forno: assou a 200 graus? Tente 150. Não assou? Tente 175.
Cada palpite roda `serve(x)`, uma simulação, e corta os candidatos ao meio.
Modelo único: intervalo `[lo, hi)` e `mid = lo + (hi - lo) / 2`.
Serve: `hi = mid`. Não serve: `lo = mid + 1`.
Termina porque mid nunca é hi e o intervalo perde pelo menos 1 por volta.
```

```notes
5 = "(lo + hi) / 2 estoura com índices grandes. A ideia meioSemOverflow, de Algoritmos, explica."
6 = "lo = mid, com mid arredondado para baixo, é o laço infinito clássico."
```

```panel
kind = "table"
title = "Limites saem do problema"
header = ["Problema", "lo", "hi"]
rows = [
  ["Koko (bananas)", "1", "maior pilha"],
  ["Ship Within D Days", "maior pacote", "soma dos pacotes"],
]
```

## Bananas.java

```java
import java.util.*;

public class Bananas {
    static long horas(int[] pilhas, int v) {
        long t = 0;
        for (int p : pilhas) t += (p - 1) / v + 1;
        return t;
    }

    static int menorV(int[] pilhas, int h) {
        int lo = 1;
        int hi = Arrays.stream(pilhas).max().getAsInt();
        while (lo < hi) {
            int mid = lo + (hi - lo) / 2;
            long t = horas(pilhas, mid);
            System.out.println("[" + lo + ", " + hi
                + "] v=" + mid + ": " + t + " h");
            if (t <= h) hi = mid;   // serve: tenta menor
            else lo = mid + 1;      // não serve: sobe
        }
        return lo;
    }

    public static void main(String[] args) {
        int[] pilhas = {3, 6, 7, 11};
        System.out.println("menor v = "
            + menorV(pilhas, 8));
    }
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
```

```notes
6 = "Teto sem double. É long porque 1e5 pilhas de 1e9 com v = 1 estouram int."
18 = "mid serve e pode ser a resposta: não descarte."
```

```rust name=bananas.rs
fn horas(pilhas: &[i32], v: i32) -> i64 {
    pilhas.iter().map(|&p| ((p - 1) / v + 1) as i64).sum()
}

fn menor_v(pilhas: &[i32], h: i64) -> i32 {
    let mut lo = 1;
    let mut hi = *pilhas.iter().max().unwrap();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let t = horas(pilhas, mid);
        println!("[{lo}, {hi}] v={mid}: {t} h");
        if t <= h {
            hi = mid; // serve: tenta menor
        } else {
            lo = mid + 1; // nao serve: sobe
        }
    }
    lo
}

fn main() {
    let pilhas = [3, 6, 7, 11];
    println!("menor v = {}", menor_v(&pilhas, 8));
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
```

```notes
2 = "Teto sem float. A soma é `i64` porque 1e5 pilhas de 1e9 com v = 1 estouram `i32`."
13 = "mid serve e pode ser a resposta: não descarte."
```

```python name=bananas.py
def horas(pilhas, v):
    return sum((p - 1) // v + 1 for p in pilhas)


def menor_v(pilhas, h):
    lo, hi = 1, max(pilhas)
    while lo < hi:
        mid = lo + (hi - lo) // 2
        t = horas(pilhas, mid)
        print(f"[{lo}, {hi}] v={mid}: {t} h")
        if t <= h:
            hi = mid  # serve: tente menor
        else:
            lo = mid + 1  # nao serve: suba
    return lo


print(f"menor v = {menor_v([3, 6, 7, 11], 8)}")
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
```

```notes
2 = "Teto só com inteiros, e o `int` do Python não estoura com um total grande."
12 = "mid serve e pode ser a resposta: não o descarte."
```

```typescript name=bananas.ts
const horas = (pilhas: number[], v: number): number =>
  pilhas.reduce((total, pilha) => total + Math.ceil(pilha / v), 0);

function menorV(pilhas: number[], limite: number): number {
  let lo = 1;
  let hi = Math.max(...pilhas);
  while (lo < hi) {
    const mid = lo + Math.floor((hi - lo) / 2);
    const gasto = horas(pilhas, mid);
    console.log(`[${lo}, ${hi}] v=${mid}: ${gasto} h`);
    if (gasto <= limite) hi = mid; // serve: tenta menor
    else lo = mid + 1; // não serve: sobe
  }
  return lo;
}

console.log(`menor v = ${menorV([3, 6, 7, 11], 8)}`);
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
```

```notes
2 = "`/` dá fração, então arredonde cada pilha para cima. O total fica exato: 1e5 pilhas de 1e9 estão bem abaixo de 2^53."
11 = "mid serve e pode ser a resposta: não o descarte."
```

```go name=bananas.go
package main

import (
	"fmt"
	"slices"
)

func horas(pilhas []int, v int) int {
	t := 0
	for _, p := range pilhas {
		t += (p-1)/v + 1
	}
	return t
}

func menorV(pilhas []int, h int) int {
	lo, hi := 1, slices.Max(pilhas)
	for lo < hi {
		mid := lo + (hi-lo)/2
		t := horas(pilhas, mid)
		fmt.Printf("[%d, %d] v=%d: %d h\n", lo, hi, mid, t)
		if t <= h {
			hi = mid // serve: tenta menor
		} else {
			lo = mid + 1 // não serve: sobe
		}
	}
	return lo
}

func main() {
	pilhas := []int{3, 6, 7, 11}
	fmt.Println("menor v =", menorV(pilhas, 8))
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
```

```notes
11 = "Teto sem float. Um `int` de 64 bits guarda 1e5 pilhas de 1e9; de 32 bits, dá a volta."
23 = "mid serve e pode ser a resposta: não descarte."
```

```kotlin name=bananas.kt
fun horas(pilhas: IntArray, v: Int): Long =
    pilhas.sumOf { (it - 1L) / v + 1 }

fun minV(pilhas: IntArray, h: Int): Int {
    var lo = 1
    var hi = pilhas.max()
    while (lo < hi) {
        val mid = lo + (hi - lo) / 2
        val t = horas(pilhas, mid)
        println("[$lo, $hi] v=$mid: $t h")
        if (t <= h) hi = mid // dá: tente menor
        else lo = mid + 1    // não dá: suba
    }
    return lo
}

fun main() {
    val pilhas = intArrayOf(3, 6, 7, 11)
    println("menor v = ${minV(pilhas, 8)}")
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
```

```notes
2 = "Teto sem Double. É Long porque 1e5 pilhas de 1e9 com v = 1 estouram Int."
11 = "mid serve e pode ser a resposta: não descarte."
```

```ruby name=bananas.rb
def horas(pilhas, vel) = pilhas.sum { (it + vel - 1) / vel }

def menor_v(pilhas, limite)
  lo = 1
  hi = pilhas.max
  while lo < hi
    meio = lo + ((hi - lo) / 2)
    tempo = horas(pilhas, meio)
    puts "[#{lo}, #{hi}] v=#{meio}: #{tempo} h"
    tempo <= limite ? hi = meio : lo = meio + 1
  end
  lo
end

pilhas = [3, 6, 7, 11]
puts "menor v = #{menor_v(pilhas, 8)}"
puts "bsearch: #{(1..pilhas.max).bsearch { horas(pilhas, it) <= 8 }}"
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
bsearch: 4
```

```notes
1 = "Teto só com inteiros; Integer não estoura."
10 = "mid pode ser a resposta: fica."
17 = "bsearch com um bloco acha a mesma fronteira."
```

```csharp name=Bananas.cs
int[] pilhas = [3, 6, 7, 11];
Console.WriteLine($"menor v = {MenorV(pilhas, 8)}");

static long Horas(int[] pilhas, int v)
{
    long t = 0;
    foreach (var p in pilhas) t += (p - 1) / v + 1;
    return t;
}

static int MenorV(int[] pilhas, int h)
{
    var lo = 1;
    var hi = pilhas.Max();
    while (lo < hi)
    {
        var mid = lo + (hi - lo) / 2;
        var t = Horas(pilhas, mid);
        Console.WriteLine($"[{lo}, {hi}] v={mid}: {t} h");
        if (t <= h) hi = mid;   // serve: tenta menor
        else lo = mid + 1;      // não serve: sobe
    }
    return lo;
}
```

```output
[1, 11] v=6: 6 h
[1, 6] v=3: 10 h
[4, 6] v=5: 8 h
[4, 5] v=4: 8 h
menor v = 4
```

```notes
7 = "Teto sem double. É long porque 1e5 pilhas de 1e9 com v = 1 estouram o int."
20 = "mid serve e pode ser a resposta: não o descarte."
```

## armadilha.java

{{quiz:c3-trap-1}}

# DP: estado, transição, base e ordem

- Numa DP nunca vista: recursão ingênua em voz alta, aponto os subproblemas repetidos, guardo (memo) e, se ajudar, viro tabela de baixo para cima.
- Quatro perguntas montam a tabela: o que dp[i] significa numa frase, de onde ele sai, qual é a base e em que ordem preencher. Custo = estados × transição.
- Guloso não serve no troco: moedas 1, 3, 4 e valor 6, o guloso dá 4 + 1 + 1, a DP acha 3 + 3, porque tenta cada moeda como a última.
- "Impossível" é valor + 1: nenhuma resposta real chega lá, e somar 1 é seguro, ao contrário do maior inteiro de tamanho fixo.
- Se cada valor depende só dos dois anteriores, duas variáveis bastam: O(1) de memória.

## ideia.md

```md
# As quatro perguntas da DP
Monte a tabela respondendo quatro perguntas. Exemplo, o troco mínimo (Coin Change):
- **Estado:** `dp[v]` = menor número de moedas para formar `v`.
- **Transição:** `dp[v] = 1 + min(dp[v - moeda])`, com cada moeda como a última.
- **Base:** `dp[0] = 0`.
- **Ordem:** de 0 até o valor, para o que se precisa já estar pronto.
LCS (Longest Common Subsequence, Maior Subsequência Comum) em uma linha: estado = prefixos `i` e `j`. Letras iguais: diagonal + 1. Senão: o maior entre cima e esquerda.
```

```notes
2 = "Memo e tabela têm a mesma complexidade. A tabela evita pilha funda de recursão."
```

```panel
kind = "flow"
title = "Do jeito natural ao enxuto"
steps = [
  "Recursão",
  "Subproblemas repetidos",
  "Memo",
  "Tabela",
  "Só a linha anterior",
]
```

## Troco.java

```java
import java.util.*;

public class Troco {
    static String guloso(int[] moedas, int valor) {
        List<Integer> usadas = new ArrayList<>();
        for (int i = moedas.length - 1; i >= 0; i--)
            while (moedas[i] <= valor) {
                valor -= moedas[i];
                usadas.add(moedas[i]);
            }
        return usadas.size() + " " + juntar(usadas);
    }

    static String juntar(List<Integer> l) {
        var s = new StringJoiner(" + ", "(", ")");
        for (int c : l) s.add("" + c);
        return s.toString();
    }

    public static void main(String[] args) {
        int[] moedas = {1, 3, 4};
        int valor = 6;
        int inf = valor + 1;
        int[] dp = new int[valor + 1];
        Arrays.fill(dp, inf);
        dp[0] = 0;
        for (int v = 1; v <= valor; v++)
            for (int c : moedas)
                if (c <= v && dp[v - c] + 1 < dp[v])
                    dp[v] = dp[v - c] + 1;

        System.out.println("guloso: "
            + guloso(moedas, valor));
        System.out.println("dp: " + Arrays.toString(dp)
            .replaceAll("[\\[\\],]", ""));
        List<Integer> usadas = new ArrayList<>();
        for (int v = valor; v > 0; ) {
            for (int c : moedas)
                if (c <= v && dp[v - c] + 1 == dp[v]) {
                    usadas.add(c);
                    v -= c;
                    break;
                }
        }
        System.out.println("ótimo: " + dp[valor]
            + " " + juntar(usadas));
    }
}
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
ótimo: 2 (3 + 3)
```

```notes
23 = "valor + 1 nunca é resposta real e somar 1 não dá a volta, ao contrário de MAX_VALUE."
30 = "Cada moeda é testada como a última: é isso que o guloso não faz."
```

```rust name=troco.rs
fn juntar(l: &[usize]) -> String {
    let partes: Vec<String> = l.iter().map(|c| c.to_string()).collect();
    format!("({})", partes.join(" + "))
}

fn guloso(moedas: &[usize], mut valor: usize) -> String {
    let mut usadas = Vec::new();
    for &c in moedas.iter().rev() {
        while c <= valor {
            valor -= c;
            usadas.push(c);
        }
    }
    format!("{} {}", usadas.len(), juntar(&usadas))
}

fn main() {
    let moedas = [1, 3, 4];
    let valor = 6;
    let inf = valor + 1;
    let mut dp = vec![inf; valor + 1];
    dp[0] = 0;
    for v in 1..=valor {
        for &c in &moedas {
            if c <= v && dp[v - c] + 1 < dp[v] {
                dp[v] = dp[v - c] + 1;
            }
        }
    }

    println!("guloso: {}", guloso(&moedas, valor));
    let celulas: Vec<String> = dp.iter().map(|x| x.to_string()).collect();
    println!("dp: {}", celulas.join(" "));
    let mut usadas = Vec::new();
    let mut v = valor;
    while v > 0 {
        for &c in &moedas {
            if c <= v && dp[v - c] + 1 == dp[v] {
                usadas.push(c);
                v -= c;
                break;
            }
        }
    }
    println!("otimo: {} {}", dp[valor], juntar(&usadas));
}
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
otimo: 2 (3 + 3)
```

```notes
20 = "valor + 1 nunca é resposta real e somar 1 não estoura, ao contrário de `usize::MAX`."
25 = "Cada moeda é testada como a última: é isso que o guloso não faz."
```

```python name=troco.py
def juntar(escolhidas):
    return "(" + " + ".join(map(str, escolhidas)) + ")"


def guloso(moedas, valor):
    usadas = []
    for c in reversed(moedas):
        while c <= valor:
            valor -= c
            usadas.append(c)
    return f"{len(usadas)} {juntar(usadas)}"


moedas = [1, 3, 4]
valor = 6
inf = valor + 1
dp = [inf] * (valor + 1)
dp[0] = 0
for v in range(1, valor + 1):
    for c in moedas:
        if c <= v and dp[v - c] + 1 < dp[v]:
            dp[v] = dp[v - c] + 1

print(f"guloso: {guloso(moedas, valor)}")
print("dp:", *dp)
usadas = []
v = valor
while v > 0:
    for c in moedas:
        if c <= v and dp[v - c] + 1 == dp[v]:
            usadas.append(c)
            v -= c
            break
print(f"otimo: {dp[valor]} {juntar(usadas)}")
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
otimo: 2 (3 + 3)
```

```notes
16 = "valor + 1 nunca é uma resposta de verdade, então pode significar \"impossível\" e continua um `int`."
20 = "Cada moeda é testada como a última: é isso que o guloso não faz."
```

```typescript name=troco.ts
function guloso(moedas: number[], valor: number): number[] {
  const usadas: number[] = [];
  for (const moeda of moedas.toSorted((a, b) => b - a)) {
    while (moeda <= valor) {
      valor -= moeda;
      usadas.push(moeda);
    }
  }
  return usadas;
}

const moedas = [1, 3, 4];
const valor = 6;
const dp = new Array<number>(valor + 1).fill(valor + 1);
dp[0] = 0;
for (let v = 1; v <= valor; v++) {
  for (const m of moedas) {
    if (m <= v) dp[v] = Math.min(dp[v], dp[v - m] + 1);
  }
}

const usadas: number[] = [];
for (let v = valor; v > 0; v -= usadas.at(-1)!) {
  usadas.push(moedas.find((m) => m <= v && dp[v - m] + 1 === dp[v])!);
}

const mostrar = (lista: number[]) => `${lista.length} (${lista.join(" + ")})`;
console.log(`guloso: ${mostrar(guloso(moedas, valor))}`);
console.log(`dp: ${dp.join(" ")}`);
console.log(`otimo: ${mostrar(usadas)}`);
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
otimo: 2 (3 + 3)
```

```notes
14 = "valor + 1 nunca é resposta de verdade, então pode significar \"impossível\". Um `number` do JS não dá a volta: acima de `Number.MAX_SAFE_INTEGER` perde precisão."
18 = "Cada moeda é testada como a última: é o que o guloso não faz."
```

```go name=troco.go
package main

import (
	"fmt"
	"slices"
	"strconv"
	"strings"
)

func juntar(l []int) string {
	var partes []string
	for _, c := range l {
		partes = append(partes, strconv.Itoa(c))
	}
	return "(" + strings.Join(partes, " + ") + ")"
}

func guloso(moedas []int, valor int) string {
	var usadas []int
	for _, c := range slices.Backward(moedas) {
		for c <= valor {
			valor -= c
			usadas = append(usadas, c)
		}
	}
	return fmt.Sprint(len(usadas), " ", juntar(usadas))
}

func main() {
	moedas := []int{1, 3, 4}
	valor := 6
	inf := valor + 1
	dp := slices.Repeat([]int{inf}, valor+1)
	dp[0] = 0
	for v := 1; v <= valor; v++ {
		for _, c := range moedas {
			if c <= v && dp[v-c]+1 < dp[v] {
				dp[v] = dp[v-c] + 1
			}
		}
	}

	fmt.Println("guloso:", guloso(moedas, valor))
	fmt.Println("dp:", strings.Trim(fmt.Sprint(dp), "[]"))
	var usadas []int
	for v := valor; v > 0; {
		for _, c := range moedas {
			if c <= v && dp[v-c]+1 == dp[v] {
				usadas = append(usadas, c)
				v -= c
				break
			}
		}
	}
	fmt.Println("ótimo:", dp[valor], juntar(usadas))
}
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
ótimo: 2 (3 + 3)
```

```notes
32 = "valor + 1 nunca é resposta real e somar 1 não dá a volta, ao contrário de `math.MaxInt`."
38 = "Cada moeda é testada como a última: é isso que o guloso não faz."
```

```kotlin name=troco.kt
fun juntar(usadas: List<Int>) =
    usadas.joinToString(" + ", "(", ")")

fun guloso(moedas: IntArray, valor: Int): String {
    var resto = valor
    val usadas = mutableListOf<Int>()
    for (c in moedas.reversed())
        while (c <= resto) {
            resto -= c
            usadas.add(c)
        }
    return "${usadas.size} ${juntar(usadas)}"
}

fun main() {
    val moedas = intArrayOf(1, 3, 4)
    val valor = 6
    val inf = valor + 1
    val dp = IntArray(valor + 1) { inf }
    dp[0] = 0
    for (v in 1..valor)
        for (c in moedas)
            if (c <= v) dp[v] = minOf(dp[v], dp[v - c] + 1)

    println("guloso: ${guloso(moedas, valor)}")
    println("dp: ${dp.joinToString(" ")}")
    val usadas = mutableListOf<Int>()
    var v = valor
    while (v > 0) {
        val moeda = moedas.first { it <= v && dp[v - it] + 1 == dp[v] }
        usadas.add(moeda)
        v -= moeda
    }
    println("ótimo: ${dp[valor]} ${juntar(usadas)}")
}
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
ótimo: 2 (3 + 3)
```

```notes
18 = "valor + 1 nunca é resposta real e soma sem dar a volta."
23 = "Cada moeda é testada como a última."
30 = "first acha uma moeda que explica dp[v]."
```

```ruby name=troco.rb
def guloso(moedas, valor)
  moedas.reverse.flat_map do |moeda|
    qtd, valor = valor.divmod(moeda)
    [moeda] * qtd
  end
end

def juntar(usadas) = "(#{usadas.join(" + ")})"

moedas = [1, 3, 4]
valor = 6
inf = valor + 1
dp = Array.new(valor + 1, inf)
dp[0] = 0
1.upto(valor) do |v|
  moedas.each do |c|
    dp[v] = [dp[v], dp[v - c] + 1].min if c <= v
  end
end

usadas = guloso(moedas, valor)
puts "guloso: #{usadas.size} #{juntar(usadas)}"
puts "dp: #{dp.join(" ")}"
usadas = []
v = valor
while v.positive?
  c = moedas.find { it <= v && dp[v - it] + 1 == dp[v] }
  usadas << c
  v -= c
end
puts "ótimo: #{dp[valor]} #{juntar(usadas)}"
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
ótimo: 2 (3 + 3)
```

```notes
12 = "valor + 1 nunca é uma resposta real: quer dizer \"ainda sem jeito\"."
16 = "Cada moeda é testada como a última: é o que o guloso não faz."
```

```csharp name=Troco.cs
int[] moedas = [1, 3, 4];
var valor = 6;
var inf = valor + 1;
var dp = new int[valor + 1];
Array.Fill(dp, inf);
dp[0] = 0;
for (var v = 1; v <= valor; v++)
    foreach (var c in moedas)
        if (c <= v && dp[v - c] + 1 < dp[v])
            dp[v] = dp[v - c] + 1;

Console.WriteLine($"guloso: {Guloso(moedas, valor)}");
Console.WriteLine($"dp: {string.Join(" ", dp)}");
var usadas = new List<int>();
for (var v = valor; v > 0;)
{
    foreach (var c in moedas)
        if (c <= v && dp[v - c] + 1 == dp[v])
        {
            usadas.Add(c);
            v -= c;
            break;
        }
}
Console.WriteLine($"ótimo: {dp[valor]} {Juntar(usadas)}");

static string Guloso(int[] moedas, int valor)
{
    var usadas = new List<int>();
    for (var i = moedas.Length - 1; i >= 0; i--)
        while (moedas[i] <= valor)
        {
            valor -= moedas[i];
            usadas.Add(moedas[i]);
        }
    return $"{usadas.Count} {Juntar(usadas)}";
}

static string Juntar(List<int> l) =>
    $"({string.Join(" + ", l)})";
```

```output
guloso: 3 (4 + 1 + 1)
dp: 0 1 2 1 1 2 2
ótimo: 2 (3 + 3)
```

```notes
3 = "valor + 1 nunca é resposta de verdade, e somar 1 não dá a volta, ao contrário de int.MaxValue."
9 = "Cada moeda é testada como a última: é isso que o guloso não faz."
```

```panel
kind = "text"
title = "E o guloso?"
lines = [
  "O guloso acerta em sistemas canônicos, como o das moedas reais. Num conjunto qualquer, teste um contraexemplo pequeno antes de confiar.",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

# Mais fundo: o que o entrevistador cava

- Quickselect acha o k-ésimo em O(n) médio, mas altera o array, serve uma consulta só e tem pior caso O(n²). O heap não mexe na entrada e serve para fluxo.
- Top k frequentes sem heap: bucket sort pela contagem, que nunca passa de n: O(n).
- Top k exato num fluxo sem fim guarda uma contagem por chave e cresce sem limite: janela de tempo com expiração ou estrutura aproximada.
- Casas em círculo viram dois casos lineares (sem a primeira, sem a última). Saber QUAIS casas entraram exige a tabela inteira, O(n).

## alem-do-heap.md

```md
# Além do heap
- **Quickselect** é o quicksort que desce por um lado só: escolhe um pivô, particiona e segue onde o k-ésimo está.
- Custo n + n/2 + n/4... ≈ 2n: O(n) em média. Pivô sempre ruim dá O(n²); pivô aleatório afasta o pior caso.
- **Bucket sort por frequência:** a contagem nunca passa de n. Cada elemento vai no balde da sua contagem; varra do maior para o menor.
- **Fluxo sem fim:** top k exato guarda uma contagem por chave distinta, e a cauda longa só cresce. Memória fixa pede janela de tempo com contagens que expiram, ou um **sketch**: matriz pequena de contadores com hashes, estimativa aproximada.
- **Por que heap de mínimo:** no heap limitado, o topo é quem sai. O de máximo só vale sem limite: o heapify o monta a partir de m itens em O(m), e k remoções somam O(m + k log m).
```

```panel
kind = "table"
title = "Alternativas"
header = ["Problema", "Da página", "Alternativa", "Quando"]
rows = [
  ["k-ésimo", "heap de tamanho k", "quickselect, O(n) em média", "array todo na memória, uma consulta"],
  ["top k frequentes", "contagem + heap", "bucket sort, O(n)", "frequência limitada por n"],
  ["DP", "tabela", "recursão + memo", "nem todos os estados são alcançados"],
]
```

## incidente-trending.log

{{quiz:c5-incident-1}}

## Circulo.java

```java
import java.util.*;

public class Circulo {
    static int rob(int[] casas) {
        int sem = 0, com = 0;
        for (int c : casas) {
            int novo = Math.max(com, sem + c);
            sem = com;
            com = novo;
        }
        return com;
    }

    static int robCirculo(int[] c) {
        if (c.length == 1) return c[0];
        return Math.max(
            rob(Arrays.copyOfRange(c, 0, c.length - 1)),
            rob(Arrays.copyOfRange(c, 1, c.length)));
    }

    public static void main(String[] args) {
        int[] a = {2, 3, 2};     // A
        int[] b = {1, 2, 3, 1};  // B
        System.out.println("linear: " + rob(a));
        System.out.println("A: " + robCirculo(a));
        System.out.println("B: " + robCirculo(b));
    }
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
8 = "A troca apaga o passado: as variáveis guardam o total, não as escolhas. Para dizer quais casas entraram, mantenha o dp[] inteiro e ande de trás para frente: memória O(n)."
16 = "No máximo uma das pontas entra: reduza ao problema que você já sabe."
```

```rust name=circulo.rs
fn rob(casas: &[i32]) -> i32 {
    let (mut sem, mut com) = (0, 0);
    for &c in casas {
        let prox = com.max(sem + c);
        sem = com;
        com = prox;
    }
    com
}

fn rob_circulo(c: &[i32]) -> i32 {
    if c.len() == 1 {
        return c[0];
    }
    rob(&c[..c.len() - 1]).max(rob(&c[1..]))
}

fn main() {
    let a = [2, 3, 2]; // A
    let b = [1, 2, 3, 1]; // B
    println!("linear: {}", rob(&a));
    println!("A: {}", rob_circulo(&a));
    println!("B: {}", rob_circulo(&b));
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
5 = "A troca apaga o passado: as variáveis guardam o total, não as escolhas. Para dizer quais casas entraram, mantenha o vetor dp e ande de trás para frente: memória O(n)."
15 = "No máximo uma das pontas entra: reduza ao problema que você já sabe."
```

```python name=circulo.py
def rob(casas):
    antes, melhor = 0, 0
    for c in casas:
        antes, melhor = melhor, max(melhor, antes + c)
    return melhor


def rob_circulo(c):
    if len(c) == 1:
        return c[0]
    return max(rob(c[:-1]), rob(c[1:]))


a = [2, 3, 2]  # A
b = [1, 2, 3, 1]  # B
print(f"linear: {rob(a)}")
print(f"A: {rob_circulo(a)}")
print(f"B: {rob_circulo(b)}")
```

```output
linear: 4
A: 3
B: 4
```

```notes
4 = "O lado direito é avaliado antes de qualquer nome mudar. As duas variáveis guardam totais, não escolhas: para listar as casas escolhidas, guarde a lista dp e volte nela: O(n)."
11 = "No máximo uma das pontas entra: reduza ao problema que você já conhece."
```

```typescript name=circulo.ts
function roubar(casas: number[]): number {
  let [semEsta, melhor] = [0, 0];
  for (const dinheiro of casas) {
    [semEsta, melhor] = [melhor, Math.max(melhor, semEsta + dinheiro)];
  }
  return melhor;
}

function roubarCirculo(casas: number[]): number {
  if (casas.length === 1) return casas[0];
  return Math.max(roubar(casas.slice(0, -1)), roubar(casas.slice(1)));
}

const a = [2, 3, 2]; // A
const b = [1, 2, 3, 1]; // B
console.log(`linear: ${roubar(a)}`);
console.log(`A: ${roubarCirculo(a)}`);
console.log(`B: ${roubarCirculo(b)}`);
```

```output
linear: 4
A: 3
B: 4
```

```notes
4 = "O lado direito é montado antes de os nomes mudarem. As duas variáveis guardam totais, não escolhas: para listar as casas, guarde o dp inteiro e volte: O(n) de memória."
11 = "No máximo uma das pontas entra: reduza ao problema que você já conhece."
```

```go name=circulo.go
package main

import "fmt"

func rob(casas []int) int {
	sem, com := 0, 0
	for _, c := range casas {
		sem, com = com, max(com, sem+c)
	}
	return com
}

func robCirculo(c []int) int {
	if len(c) == 1 {
		return c[0]
	}
	return max(rob(c[:len(c)-1]), rob(c[1:]))
}

func main() {
	a := []int{2, 3, 2}    // A
	b := []int{1, 2, 3, 1} // B
	fmt.Println("linear:", rob(a))
	fmt.Println("A:", robCirculo(a))
	fmt.Println("B:", robCirculo(b))
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
8 = "A troca apaga o passado: as variáveis guardam totais, não escolhas. Para dizer quais casas entraram, mantenha o slice dp inteiro e ande de trás para frente: memória O(n)."
17 = "No máximo uma das pontas entra: reduza ao problema que você já sabe."
```

```kotlin name=circulo.kt
fun roubar(casas: IntArray): Int {
    var sem = 0
    var com = 0
    for (c in casas) {
        val prox = maxOf(com, sem + c)
        sem = com
        com = prox
    }
    return com
}

fun roubarCirculo(c: IntArray): Int {
    if (c.size == 1) return c[0]
    return maxOf(
        roubar(c.copyOfRange(0, c.size - 1)),
        roubar(c.copyOfRange(1, c.size)))
}

fun main() {
    val a = intArrayOf(2, 3, 2)    // A
    val b = intArrayOf(1, 2, 3, 1) // B
    println("linear: ${roubar(a)}")
    println("A: ${roubarCirculo(a)}")
    println("B: ${roubarCirculo(b)}")
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
5 = "A troca apaga o passado: as variáveis guardam o total, não as escolhas. Para dizer quais casas entraram, mantenha o dp[] inteiro e ande de trás para frente: memória O(n)."
14 = "No máximo uma das pontas entra: reduza ao problema que você já sabe."
```

```ruby name=circulo.rb
def roubar(casas)
  sem = com = 0
  casas.each do |c|
    sem, com = com, [com, sem + c].max
  end
  com
end

def roubar_circulo(casas)
  return casas[0] if casas.size == 1

  [roubar(casas[...-1]), roubar(casas[1..])].max
end

a = [2, 3, 2]    # A
b = [1, 2, 3, 1] # B
puts "linear: #{roubar(a)}"
puts "A: #{roubar_circulo(a)}"
puts "B: #{roubar_circulo(b)}"
```

```output
linear: 4
A: 3
B: 4
```

```notes
4 = "A troca apaga o passado: as variáveis guardam o total, não as escolhas. Para saber as casas, guarde o total de cada uma num Array e volte: O(n) de memória."
12 = "No máximo uma das pontas entra: reduza ao problema que você já sabe."
```

```csharp name=Circulo.cs
int[] a = [2, 3, 2];     // A
int[] b = [1, 2, 3, 1];  // B
Console.WriteLine($"linear: {Rob(a)}");
Console.WriteLine($"A: {RobCirculo(a)}");
Console.WriteLine($"B: {RobCirculo(b)}");

static int Rob(int[] casas)
{
    int sem = 0, com = 0;
    foreach (var c in casas)
    {
        var novo = Math.Max(com, sem + c);
        sem = com;
        com = novo;
    }
    return com;
}

static int RobCirculo(int[] c)
{
    if (c.Length == 1) return c[0];
    return Math.Max(Rob(c[..^1]), Rob(c[1..]));
}
```

```output
linear: 4
A: 3
B: 4
```

```notes
14 = "A troca apaga o passado: as variáveis guardam o total, não as escolhas. Para dizer quais casas, guarde o dp[] e volte: memória O(n)."
22 = "No máximo uma das pontas entra: reduza ao problema que você já conhece."
```
