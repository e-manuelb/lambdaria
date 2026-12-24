+++
title = "Custo das coleções Java"
npc = "Almoxarife Custódia"
hello = [
  "No topo da torre fica o almoxarifado: o preço de cada estante e de cada gaveta.",
  "Antes de guardar um tomo, pergunte quanto custa achá-lo de novo.",
]
after = "Big O é o preço na etiqueta. O cache da máquina é o pedágio que ela não mostra."

[techniques.treemap-ceiling]
name = "O próximo na ordem"
desc = "Para \"o próximo a partir de x\", busque numa estrutura ordenada em O(log n), sem varrer todas as chaves (em Java, TreeMap com ceilingEntry)."

[techniques.poll-in-order]
name = "Só retirando sai em ordem"
desc = "Um heap garante só o topo: percorrê-lo mostra a ordem do heap; retirar um a um devolve do menor ao maior (em Java, PriorityQueue e poll)."

[techniques.remove-by-value]
name = "Remover pelo valor"
desc = "Posição não é valor: em Java, numa List<Integer>, remove(1) tira o índice 1; para tirar o valor 1, remove(Integer.valueOf(1))."
[track_titles]
rust = "Rust para coleções"
python = "Custo das coleções do Python"
go = "Custo das coleções do Go"
js-ts = "Custo das coleções do JavaScript"
kotlin = "Custo das coleções do Kotlin"
+++

# Escolher pela operação que se repete

- Escolho a coleção pela operação que mais repito: ArrayList por índice, ArrayDeque nas pontas, HashMap e HashSet por chave, PriorityQueue para o menor, TreeMap para vizinhos em ordem.
- O(1) amortizado: o ArrayList cresce 50% quando enche; essa inserção custa O(n), mas a média segue O(1).
- HashMap.get é O(1) em média. Com hash ruim, as chaves caem na mesma gaveta; desde o Java 8, a gaveta com 8 ou mais vira árvore: pior caso O(log n).
- Fila não é ArrayList nem LinkedList: é ArrayDeque, um array circular, O(1) nas duas pontas.

## ideia.md

```md
# Escolha pela operação que repete
- **ArrayList**: acesso por índice e `add` no fim.
- **ArrayDeque**: fila e pilha, entra e sai pelas pontas.
- **HashMap / HashSet**: busca por chave, "já vi este?".
- **PriorityQueue**: o menor primeiro.
- **TreeMap**: chaves em ordem e "o próximo depois de X".
Pergunte qual operação roda mil vezes. Ela escolhe a coleção.
```

```notes
2 = "O `add` é O(1) **amortizado**: quando enche, o array cresce 50% e copia tudo. Uma inserção cara, muitas baratas."
3 = "Array circular: cabeça e cauda dão a volta no fim do array. Nada se desloca, nem há um nó por item como na LinkedList, espalhado pelo heap."
```

```panel
kind = "table"
title = "Onde é rápido, onde engana"
header = ["Coleção", "Rápido", "Engana"]
rows = [
  ["ArrayList", "`get(i)` O(1)", "`add(0)`, `remove(0)`, `contains` O(n)"],
  ["ArrayDeque", "pontas O(1)", "meio O(n)"],
  ["HashMap", "`get` O(1) médio", "`containsValue` O(n)"],
  ["PriorityQueue", "`peek` O(1), `poll` O(log n)", "`remove(o)` O(n)"],
  ["TreeMap", "`get`, `ceilingKey` O(log n)", "nada é O(1)"],
]
```

## Contagem.java

```java
import java.util.*;

public class Contagem {
    static long passos; // equals + compareTo

    record Id(long v, boolean ruim)
            implements Comparable<Id> {
        public int hashCode() {
            return ruim ? 42 : Long.hashCode(v);
        }
        public boolean equals(Object o) {
            passos++;
            return o instanceof Id i && i.v == v;
        }
        public int compareTo(Id o) {
            passos++;
            return Long.compare(v, o.v);
        }
    }

    static long achar(Collection<Id> c, Id x) {
        passos = 0;
        c.contains(x);
        return passos;
    }

    public static void main(String[] a) {
        for (int n : new int[] {1_000, 4_000}) {
            var lista = new ArrayList<Id>();
            var bom = new HashSet<Id>();
            var ruim = new HashSet<Id>();
            for (long i = 0; i < n; i++) {
                lista.add(new Id(i, false));
                bom.add(new Id(i, false));
                ruim.add(new Id(i, true));
            }
            var x = new Id(n - 1, false);
            var y = new Id(n - 1, true);
            System.out.println("n=" + n
                + " lista=" + achar(lista, x)
                + " set=" + achar(bom, x)
                + " set ruim=" + achar(ruim, y));
        }
    }
}
```

```output
n=1000 lista=1000 set=1 set ruim=33
n=4000 lista=4000 set=1 set ruim=41
```

```notes
4 = "Big O conta passos, não tempo. Sem cronômetro, a saída é a mesma em qualquer máquina."
9 = "Com 42 fixo, todas caem na mesma gaveta. Sem a árvore do Java 8, achar a última custaria n comparações."
40 = "O `contains` da lista compara um por um até achar: o último custa n. Com 4x itens, 4x passos."
```

## incidente-fila.log

{{quiz:c1-incident-1}}

# Escolha o tipo pela operação que se repete {track=rust}

- Escolho pela operação que mais repito: Vec por índice, VecDeque nas pontas, HashMap/HashSet por chave, BinaryHeap para o maior, BTreeMap para vizinhos em ordem.
- O(1) amortizado: um Vec cheio dobra a capacidade; esse push custa O(n), mas a média continua O(1).
- A busca no HashMap é O(1) em média; com um hash ruim, as chaves dividem uma casa sem árvore: O(n).
- Fila é VecDeque, não um Vec com remove(0): O(1) nas duas pontas.

## ideia.md

```md
# Escolha pela operação que se repete
- **Vec**: acesso por índice e `push` no fim.
- **VecDeque**: fila e pilha, entra e sai nas pontas.
- **HashMap / HashSet**: busca por chave, "já vi isto?".
- **BinaryHeap**: o maior primeiro; `Reverse` para o menor.
- **BTreeMap**: chaves em ordem e "o próximo depois de X".
Pergunte qual operação roda mil vezes. Ela escolhe o tipo.
```

```notes
2 = "`push` é O(1) **amortizado**: quando enche, o Vec dobra a capacidade e move tudo. Um push caro, muitos baratos."
```

```panel
kind = "table"
title = "Pontos rápidos e lentos"
header = ["Tipo", "Rápido", "Pegadinha"]
rows = [
  ["Vec", "`v[i]`, `push` O(1)", "`remove(0)`, `contains` O(n)"],
  ["VecDeque", "pontas O(1)", "meio O(n)"],
  ["HashMap", "`get` O(1) em média", "valores O(n)"],
  ["BinaryHeap", "`peek` O(1)", "busca O(n)"],
  ["BTreeMap", "`get`, `range` O(log n)", "nada é O(1)"],
]
```

## contagem.rs

```rust
use std::cell::Cell;
use std::collections::HashSet;
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

thread_local! {
    static PASSOS: Cell<u64> = const { Cell::new(0) };
}

#[derive(Eq)]
struct Id {
    v: u64,
    ruim: bool,
}

impl PartialEq for Id {
    fn eq(&self, outro: &Self) -> bool {
        PASSOS.with(|p| p.set(p.get() + 1));
        self.v == outro.v
    }
}

impl Hash for Id {
    fn hash<H: Hasher>(&self, estado: &mut H) {
        let chave = if self.ruim { 42 } else { self.v };
        chave.hash(estado);
    }
}

type Fixo = BuildHasherDefault<DefaultHasher>;

fn passos(busca: impl FnOnce() -> bool) -> u64 {
    PASSOS.with(|p| p.set(0));
    busca();
    PASSOS.with(|p| p.get())
}

fn main() {
    for n in [1_000u64, 4_000] {
        let lista: Vec<Id> = (0..n).map(|v| Id { v, ruim: false }).collect();
        let mut bom: HashSet<Id, Fixo> = HashSet::default();
        let mut ruim: HashSet<Id, Fixo> = HashSet::default();
        for v in 0..n {
            bom.insert(Id { v, ruim: false });
            ruim.insert(Id { v, ruim: true });
        }
        let x = Id { v: n - 1, ruim: false };
        let y = Id { v: n - 1, ruim: true };
        println!(
            "n={n} vec={} conjunto={} conjunto ruim={}",
            passos(|| lista.contains(&x)),
            passos(|| bom.contains(&x)),
            passos(|| ruim.contains(&y)),
        );
    }
}
```

```output
n=1000 vec=1000 conjunto=1 conjunto ruim=1000
n=4000 vec=4000 conjunto=1 conjunto ruim=4000
```

```notes
17 = "Big O conta passos, não tempo: qualquer máquina imprime o mesmo."
24 = "Com um 42 fixo, todas as chaves dividem uma casa, e a casa não tem árvore: a última custa n."
50 = "`contains` num Vec compara um a um: a última custa n."
```

## incidente-fila.log

{{quiz:c1-incident-2}}

# Escolha a estrutura pela operação que se repete {track=python}

- Eu escolho pela operação que mais repito: list por índice, deque nas pontas, dict/set por chave, heapq para o menor, lista ordenada com bisect para vizinhos em ordem.
- O(1) amortizado: a list cheia reserva espaço extra proporcional ao tamanho; esse append custa O(n), mas a média fica O(1).
- A busca no dict é O(1) em média; chaves com o mesmo hash se amontoam e são comparadas uma a uma, sem árvore: O(n).
- Fila é collections.deque, não list com pop(0): O(1) nas duas pontas.

## ideia.md

```md
# Escolha pela operação que se repete
- **list**: acesso por índice e `append` no fim.
- **deque**: fila e pilha, entra e sai pelas pontas.
- **dict / set**: busca por chave, "já vi isto?".
- **heapq**: o menor primeiro, em cima de uma list.
- **bisect**: lista ordenada, para achar "o próximo depois de X".
Pergunte qual operação roda mil vezes. Ela escolhe a estrutura.
```

```notes
2 = "O `append` é O(1) **amortizado**: a list cresce em saltos, não uma vaga por vez."
6 = "O `bisect` acha o lugar em O(log n); inserir ali com `insort` ainda desloca itens, O(n)."
```

```panel
kind = "table"
title = "Onde é rápido e onde é lento"
header = ["Estrutura", "Rápido", "Pegadinha"]
rows = [
  ["list", "`a[i]`, `append` O(1)", "`pop(0)`, `in` O(n)"],
  ["deque", "pontas O(1)", "meio O(n)"],
  ["dict / set", "busca O(1) em média", "busca por valor O(n)"],
  ["heapq", "`h[0]` O(1), `heappop` O(log n)", "busca O(n)"],
  ["lista ordenada", "`bisect` O(log n)", "inserir O(n)"],
]
```

## contagem.py

```python
passos = 0  # quantas vezes o __eq__ rodou


class Id:
    def __init__(self, v, ruim=False):
        self.v = v
        self.ruim = ruim

    def __hash__(self):
        return 42 if self.ruim else hash(self.v)

    def __eq__(self, outro):
        global passos
        passos += 1
        return self.v == outro.v


def buscar(colecao, x):
    global passos
    passos = 0
    assert x in colecao
    return passos


for n in (1_000, 4_000):
    lista = [Id(i) for i in range(n)]
    bom = {Id(i) for i in range(n)}
    ruim = {Id(i, ruim=True) for i in range(n)}
    x, y = Id(n - 1), Id(n - 1, ruim=True)
    print(f"n={n} lista={buscar(lista, x)}"
          f" set={buscar(bom, x)} set ruim={buscar(ruim, y)}")
```

```output
n=1000 lista=1000 set=1 set ruim=1361
n=4000 lista=4000 set=1 set ruim=5157
```

```notes
10 = "Com 42 fixo, toda chave tem o mesmo hash e é o `__eq__` que precisa distinguir."
25 = "Big O conta passos, não tempo: aqui não há cronômetro."
```

## incidente-fila.log

{{quiz:c1-incident-3}}

# Escolha o tipo pela operação que se repete {track=go}

- Escolho pela operação que mais repito: slice por índice, map por chave, container/heap para o menor, slice ordenada para vizinhos.
- O(1) amortizado: numa slice cheia, o append muda para um array maior; esse append custa O(n), a média segue O(1).
- A busca num map é O(1) em média.
- Fila pode ser q = q[1:], O(1); slices.Delete(q, 0, 1) desloca tudo.

## ideia.md

```md
# Escolha pela operação que se repete
- **slice**: acesso por índice e `append` no fim.
- **map**: busca por chave, "já vi este?". Um conjunto é `map[K]bool`.
- **Fila**: entra com `append`, sai com `q = q[1:]`. O Go não tem tipo deque.
- **container/heap**: o menor primeiro, em cima de uma slice.
- **Slice ordenada** com `slices.BinarySearch`: "o próximo depois de X".
Pergunte qual operação roda mil vezes. Ela escolhe a estrutura.
```

```notes
2 = "O `append` é O(1) **amortizado**: a capacidade cresce aos saltos, e quase todo append não copia nada."
4 = "`q = q[1:]` só move o começo: nenhum item é copiado, por maior que seja a fila."
```

```panel
kind = "table"
title = "Onde é rápido, onde engana"
header = ["Estrutura", "Rápido", "Engana"]
rows = [
  ["slice", "`s[i]`, `append` O(1)", "`slices.Delete` no 0 O(n)"],
  ["map", "busca O(1) média", "busca por valor O(n)"],
  ["heap", "`h[0]` O(1), `heap.Pop` O(log n)", "busca O(n)"],
  ["slice ordenada", "`BinarySearch` O(log n)", "inserir O(n)"],
]
```

## contagem.go

```go
package main

import (
	"fmt"
	"slices"
	"strconv"
)

// comparacoes de uma busca linear e de uma busca binaria
func passos(ids []int, x int) (linear, binaria int) {
	_ = slices.IndexFunc(ids, func(id int) bool {
		linear++
		return id == x
	})
	_, _ = slices.BinarySearchFunc(ids, x, func(id, x int) int {
		binaria++
		return id - x
	})
	return linear, binaria
}

// quantas vezes o append mudou para um array maior
func mudancas(n int) (vezes int) {
	var s []string
	for i := range n {
		antes := cap(s)
		s = append(s, strconv.Itoa(i))
		if cap(s) != antes {
			vezes++
		}
	}
	return vezes
}

func main() {
	for _, n := range []int{1_000, 4_000} {
		ids := make([]int, n)
		for i := range ids {
			ids[i] = i
		}
		linear, binaria := passos(ids, n-1)
		fmt.Printf("n=%d linear=%d binaria=%d mudancas=%d\n",
			n, linear, binaria, mudancas(n))
	}
}
```

```output
n=1000 linear=1000 binaria=11 mudancas=10
n=4000 linear=4000 binaria=13 mudancas=14
```

```notes
11 = "Big O conta passos, não tempo: qualquer máquina imprime o mesmo."
28 = "Mudou a capacidade, o `append` mudou de array: 10 vezes em 1.000 appends."
```

## incidente-fila.log

{{quiz:c1-incident-4}}

# Escolha a estrutura pela operação que se repete {track=js-ts}

- Escolho pela operação que mais repito: array por índice e fim, Map e Set por chave.
- JavaScript não traz deque, heap nem mapa ordenado: escrevo o pequeno de que preciso.
- `push` é O(1) amortizado: o array cresce em saltos.
- `shift` renumera todos os itens; o V8 só atalha em arrays pequenos.

## ideia.md

```md
# Escolha pela operação que repete
- **Array**: `a[i]`, `push` e `pop` são baratos; `includes` lê item por item.
- **Set / Map**: busca por chave, "já vi este?".
- **Fila**: um array e um índice de início, sem mover nada.
- **Heap**: o menor primeiro. Você o escreve sobre um array.
- **Array ordenado** e busca binária: "o próximo depois de X".
Pergunte qual operação roda mil vezes. Ela escolhe a estrutura.
```

```notes
4 = "O índice de início deixa no array o que já saiu: corte de vez em quando."
```

```panel
kind = "table"
title = "Onde é rápido, onde engana"
header = ["Estrutura", "Rápido", "Engana"]
rows = [
  ["array", "`a[i]`, `push` O(1)", "`unshift`, `includes` O(n)"],
  ["Set / Map", "busca sublinear, O(1) no V8", "busca por valor O(n)"],
  ["heap", "topo O(1), retirada O(log n)", "busca O(n)"],
  ["array ordenado", "busca O(log n)", "inserção O(n)"],
]
```

## contagem.ts

```typescript
// escritas de um shift(), contadas por meio de um Proxy
function escritasDoShift(n: number): number {
  let escritas = 0;
  const fila = new Proxy(Array.from({ length: n }, (_, i) => i), {
    set(alvo, chave, valor) {
      escritas++;
      return Reflect.set(alvo, chave, valor);
    },
  });
  fila.shift();
  return escritas;
}

// quantos itens uma busca linear lê até chegar ao último
function olhadas(ids: number[], x: number): number {
  let total = 0;
  ids.find((id) => {
    total++;
    return id === x;
  });
  return total;
}

for (const n of [1_000, 4_000]) {
  const ids = Array.from({ length: n }, (_, i) => i);
  console.log(`n=${n} shift=${escritasDoShift(n)} find=${olhadas(ids, n - 1)}`);
}
```

```output
n=1000 shift=1000 find=1000
n=4000 shift=4000 find=4000
```

```notes
4 = "Um `Proxy` roda nosso código a cada escrita, e assim contamos todas."
10 = "Grava cada outro item uma posição abaixo e depois o `length`: n escritas. Big O conta isso, não o tempo."
```

## incidente-fila.log

{{quiz:c1-incident-5}}

# Escolha a coleção pela operação que repete {track=kotlin}

- Escolho pela operação que mais repito: ArrayList por índice, ArrayDeque nas pontas, set ou map por chave, PriorityQueue para o menor, TreeMap para vizinhos em ordem.
- O(1) amortizado: o ArrayList cresce 50% quando enche; essa inserção custa O(n), mas a média segue O(1).
- O get de um map é O(1) em média. Com hash ruim, as chaves caem na mesma gaveta; na JVM, a gaveta com 8 ou mais vira árvore: pior caso O(log n) para chaves Comparable.
- Fila é ArrayDeque, não lista: um array circular, O(1) nas duas pontas.

## ideia.md

```md
# Escolha pela operação que repete
- `mutableListOf`: um ArrayList, acesso por índice e `add` no fim.
- `ArrayDeque` (de `kotlin.collections`): fila e pilha, entra e sai pelas pontas.
- `mutableMapOf` / `mutableSetOf`: busca por chave, na ordem de inserção.
- `PriorityQueue` (de `java.util`): o menor primeiro.
- `TreeMap` (de `java.util`): chaves em ordem e "o próximo depois de X".
`associateBy` com chave repetida fica com o último.
A **Sequence** é preguiçosa: não guarda nada e roda a cada travessia.
```

```notes
2 = "O `add` é O(1) **amortizado**: quando enche, o array cresce 50% e copia tudo."
3 = "Array circular: cabeça e cauda dão a volta, então nada se desloca quando o primeiro sai."
```

```panel
kind = "table"
title = "Onde é rápido, onde engana"
header = ["Coleção", "Rápido", "Engana"]
rows = [
  ["ArrayList", "`list[i]` O(1)", "`add(0, x)`, `removeAt(0)`, `in` O(n)"],
  ["ArrayDeque", "pontas O(1)", "meio O(n)"],
  ["HashMap, HashSet", "`get` O(1) médio", "`containsValue` O(n)"],
  ["PriorityQueue", "`peek` O(1), `poll` O(log n)", "`remove(o)` O(n)"],
  ["TreeMap", "`get`, `ceilingKey` O(log n)", "nada é O(1)"],
]
```

## contagem.kt

```kotlin
var passos = 0L // equals + compareTo

data class Id(val v: Long, val bad: Boolean) : Comparable<Id> {
    override fun hashCode() = if (bad) 42 else v.hashCode()

    override fun equals(other: Any?): Boolean {
        passos++
        return other is Id && other.v == v
    }

    override fun compareTo(other: Id): Int {
        passos++
        return v.compareTo(other.v)
    }
}

fun procurar(c: Collection<Id>, x: Id): Long {
    passos = 0
    c.contains(x)
    return passos
}

fun main() {
    for (n in listOf(1_000, 4_000)) {
        val lista = mutableListOf<Id>()
        val bom = mutableSetOf<Id>()
        val ruim = mutableSetOf<Id>()
        for (i in 0L until n) {
            lista.add(Id(i, false))
            bom.add(Id(i, false))
            ruim.add(Id(i, true))
        }
        val x = Id(n - 1L, false)
        val y = Id(n - 1L, true)
        println("n=$n lista=${procurar(lista, x)}" +
            " set=${procurar(bom, x)}" +
            " set ruim=${procurar(ruim, y)}")
    }
}
```

```output
n=1000 lista=1000 set=1 set ruim=33
n=4000 lista=4000 set=1 set ruim=41
```

```notes
1 = "Big O conta passos, não tempo. Sem cronômetro, qualquer máquina imprime o mesmo."
4 = "Com 42 fixo, todas caem na mesma gaveta. Sem a árvore, achar a última custaria n comparações."
19 = "A lista compara um a um: o último custa n. Com 4x os itens, 4x os passos."
```

## incidente-filtro.log

{{quiz:c1-incident-6}}

# Ordem tem preço

- HashMap não promete ordem; LinkedHashMap lembra a ordem de inserção; TreeMap mantém as chaves ordenadas e paga O(log n) por operação.
- O TreeMap responde vizinhança em O(log n): floor, lower, ceiling e higher. Num HashMap, seria varrer todas as chaves.
- PriorityQueue é um heap: só garante o menor no topo. Em ordem, só com poll em sequência.
- O TreeMap usa o Comparator como igualdade: dois itens que comparam 0 viram um só.

## ideia.md

```md
# Cada ordem tem um preço
- **Nenhuma**: `HashMap`, `HashSet`. O(1) médio.
- **De inserção**: `LinkedHashMap`, `LinkedHashSet`. Tira duplicata e mantém a ordem.
- **Ordenada**: `TreeMap`, `TreeSet`. O(log n) e navegação.
- **Prioridade**: `PriorityQueue`. Só o topo está em ordem.
```

```notes
2 = "`Map.of` também não promete ordem de iteração."
3 = "Com `accessOrder = true`, o LinkedHashMap vira o cache LRU (Least Recently Used, Menos Usado Recentemente) do mestre das tabelas hash."
4 = "TreeMap e TreeSet decidem \"igual\" pelo comparador: se ele devolve 0, é a mesma chave, diga o `equals` o que disser."
```

```panel
kind = "table"
title = "Navegar no TreeMap"
caption = "Todos devolvem null se não houver. O ConcurrentSkipListMap tem os mesmos métodos, para várias threads."
header = ["Método", "Devolve a"]
rows = [
  ["`floorKey(x)`", "maior chave ≤ x"],
  ["`lowerKey(x)`", "maior chave < x"],
  ["`ceilingKey(x)`", "menor chave ≥ x"],
  ["`higherKey(x)`", "menor chave > x"],
]
```

## Agenda.java

```java
import java.util.*;

public class Agenda {
    public static void main(String[] a) {
        // TreeMap: vizinhos em ordem, O(log n)
        var agenda = new TreeMap<Integer, String>();
        agenda.put(9, "backup");
        agenda.put(13, "relatório");
        agenda.put(18, "limpeza");
        System.out.println("depois das 10: "
            + agenda.ceilingEntry(10));
        System.out.println("antes das 10: "
            + agenda.floorEntry(10));
        System.out.println("depois das 13: "
            + agenda.higherEntry(13));

        // PriorityQueue: iterar não é ordenar
        var pq = new PriorityQueue<Integer>(
            List.of(5, 1, 4, 2, 3));
        System.out.println("for-each: " + pq);
        var ordem = new ArrayList<Integer>();
        while (!pq.isEmpty()) ordem.add(pq.poll());
        System.out.println("poll: " + ordem);
    }
}
```

```output
depois das 10: 13=relatório
antes das 10: 9=backup
depois das 13: 18=limpeza
for-each: [1, 2, 4, 5, 3]
poll: [1, 2, 3, 4, 5]
```

```notes
15 = "O 13 existe, mas `higher` quer estritamente maior. `ceilingEntry(13)` devolveria o próprio 13."
20 = "O heap só garante pai ≤ filhos; irmãos ficam em qualquer ordem. O `toString` mostra o array do heap."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Toda ordem tem um preço {track=rust}

- O HashMap não promete ordem, e a ordem muda de uma execução para outra; a std não tem LinkedHashMap; o BTreeMap mantém as chaves ordenadas e paga O(log n) por operação.
- O BTreeMap responde perguntas de vizinhança em O(log n) com range: o primeiro de range(x..) é o ceiling, o último de range(..=x) é o floor. No HashMap, seria varrer todas as chaves.
- O BinaryHeap é um max-heap: só garante o maior no topo. Em ordem, só com pop em sequência.
- BTreeMap e BTreeSet usam o Ord como igualdade: dois itens que comparam Equal viram um só.

## ideia.md

```md
# Toda ordem tem um preço
- **Nenhuma**: `HashMap`, `HashSet`. O(1) em média, e a ordem muda entre execuções.
- **Inserção**: não vem na `std`. Um `Vec` de chaves ao lado do mapa, ou a crate `indexmap`.
- **Ordenada**: `BTreeMap`, `BTreeSet`. O(log n) e `range`.
- **Prioridade**: `BinaryHeap`. Só o topo está em ordem.
```

```notes
2 = "A ordem vem de uma semente aleatória, sorteada para cada mapa. Ela também protege a tabela de colisões forjadas."
3 = "`indexmap` é uma crate, não faz parte da `std`: um mapa hash que guarda a ordem de inserção."
4 = "`BTreeMap` e `BTreeSet` decidem \"igual\" pelo `Ord`: se `cmp` der `Equal`, é a mesma chave, seja qual for o `==`."
```

```panel
kind = "table"
title = "Navegando no BTreeMap"
caption = "Todas dão None se não houver. `first_key_value` e `last_key_value` dão as pontas."
header = ["Chamada", "Dá"]
rows = [
  ["`range(..=x).next_back()`", "maior chave ≤ x"],
  ["`range(..x).next_back()`", "maior chave < x"],
  ["`range(x..).next()`", "menor chave ≥ x"],
  ["`range((Excluded(x), Unbounded)).next()`", "menor chave > x"],
]
```

## agenda.rs

```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::ops::Bound::{Excluded, Unbounded};

fn main() {
    // BTreeMap: vizinhos em ordem, O(log n)
    let mut agenda = BTreeMap::new();
    agenda.insert(9, "backup");
    agenda.insert(13, "relatorio");
    agenda.insert(18, "limpeza");
    println!("depois de 10: {:?}", agenda.range(10..).next());
    println!("antes de 10: {:?}", agenda.range(..=10).next_back());
    println!("depois de 13: {:?}", agenda.range((Excluded(13), Unbounded)).next());

    // BinaryHeap: percorrer nao e ordenar
    let mut heap = BinaryHeap::from([5, 1, 4, 2, 3]);
    println!("iter: {:?}", heap.iter().collect::<Vec<_>>());
    let mut ordem = Vec::new();
    while let Some(n) = heap.pop() {
        ordem.push(n);
    }
    println!("pop: {:?}", ordem);
    let mut menor_heap = BinaryHeap::from([Reverse(5), Reverse(1), Reverse(3)]);
    println!("menor: {:?}", menor_heap.pop().map(|r| r.0));
}
```

```output
depois de 10: Some((13, "relatorio"))
antes de 10: Some((9, "backup"))
depois de 13: Some((18, "limpeza"))
iter: [5, 3, 4, 2, 1]
pop: [5, 4, 3, 2, 1]
menor: Some(1)
```

```notes
13 = "O 13 existe, mas `Excluded` quer estritamente maior. `range(13..)` devolveria o próprio 13."
17 = "O heap só garante pai ≥ filhos; irmãos vêm em qualquer ordem. O `iter` percorre o array do heap."
```

## armadilha.rs

{{quiz:c2-trap-2}}

# Toda ordem tem um preço {track=python}

- O dict mantém a ordem de inserção, o set não promete ordem, e a stdlib não tem mapa ordenado: eu mantenho uma lista ordenada e busco nela com bisect.
- O bisect responde perguntas de vizinhança em O(log n): bisect_left é o teto, bisect_right - 1 é o piso. Inserir na lista ainda custa O(n).
- O heapq mantém uma list como min-heap: só h[0] é com certeza o menor. Em ordem, só com heappop em sequência.
- O bisect e o heapq comparam os itens com <, então os itens precisam ter uma ordem.

## ideia.md

```md
# Toda ordem tem um preço
- **Nenhuma**: `set`. O(1) em média.
- **Inserção**: `dict`. Tira chaves repetidas e mantém a ordem.
- **Ordenada**: uma `list` mantida com `insort`, buscada com `bisect`.
- **Prioridade**: `heapq`. Só o primeiro item está no lugar.
```

```notes
3 = "`list(dict.fromkeys(itens))` tira repetidos e mantém a primeira aparição."
4 = "O `bisect` confia que a lista está ordenada e nunca confere."
```

```panel
kind = "table"
title = "Vizinhos numa lista ordenada"
caption = "Índice -1 ou len(a) quer dizer que não há: confira antes de ler."
header = ["Índice", "Dá"]
rows = [
  ["`bisect_right(a, x) - 1`", "maior item ≤ x"],
  ["`bisect_left(a, x) - 1`", "maior item < x"],
  ["`bisect_left(a, x)`", "menor item ≥ x"],
  ["`bisect_right(a, x)`", "menor item > x"],
]
```

## agenda.py

```python
import heapq
from bisect import bisect_left, bisect_right

# uma lista ordenada de horas ao lado do dict de tarefas
tarefas = {9: "backup", 13: "relatorio", 18: "limpeza"}
horas = sorted(tarefas)


def mostrar(rotulo, i):
    print(f"{rotulo}: {horas[i]}={tarefas[horas[i]]}")


mostrar("depois das 10", bisect_left(horas, 10))
mostrar("antes das 10", bisect_right(horas, 10) - 1)
mostrar("depois das 13", bisect_right(horas, 13))

# heapq: percorrer não é ordenar
heap = []
for n in [5, 1, 4, 2, 3]:
    heapq.heappush(heap, n)
print("percurso:", heap)
ordem = [heapq.heappop(heap) for _ in range(len(heap))]
print("heappop:", ordem)
```

```output
depois das 10: 13=relatorio
antes das 10: 9=backup
depois das 13: 18=limpeza
percurso: [1, 2, 4, 5, 3]
heappop: [1, 2, 3, 4, 5]
```

```notes
15 = "13 está na lista, e o `bisect_right` passa dele: estritamente maior."
21 = "O heap só garante pai ≤ filhos; irmãos vêm em qualquer ordem."
```

## armadilha.py

{{quiz:c2-trap-3}}

# Toda ordem tem um preço {track=go}

- O map não promete ordem, e o for range muda entre execuções; ordem de inserção exige uma slice de chaves ao lado.
- Uma slice ordenada responde vizinhança em O(log n) com slices.BinarySearch; inserir ainda custa O(n).
- slices.Sorted(maps.Keys(m)) dá as chaves de um map em ordem.
- O container/heap mantém uma slice como heap: só h[0] é com certeza o menor. Em ordem, só com heap.Pop em sequência.

## ideia.md

```md
# Toda ordem tem um preço
- **Nenhuma**: `map`. O(1) em média, e a ordem do `for range` muda entre execuções.
- **Inserção**: não vem na `std`. Uma slice de chaves ao lado do map.
- **Ordenada**: uma slice mantida em ordem, consultada com `slices.BinarySearch`.
- **Prioridade**: `container/heap`. Só o primeiro item está no lugar.
```

```notes
4 = "`BinarySearch` diz onde `x` está ou entraria, e se está lá. Ele nunca confere se a slice está ordenada."
5 = "Você escreve `Len`, `Less`, `Swap`, `Push` e `Pop`; `Less` decide o que sai primeiro."
```

```panel
kind = "table"
title = "Vizinhos com BinarySearch"
caption = "`i, achou := slices.BinarySearch(s, x)`. Índice igual a `len(s)` quer dizer que não há."
header = ["Você quer", "Índice"]
rows = [
  ["menor item ≥ x", "`i`"],
  ["menor item > x", "`i+1` se `achou`, senão `i`"],
]
```

## agenda.go

```go
package main

import (
	"container/heap"
	"fmt"
	"maps"
	"slices"
)

// HeapMin: os metodos que container/heap pede
type HeapMin []int

func (h HeapMin) Len() int           { return len(h) }
func (h HeapMin) Less(i, j int) bool { return h[i] < h[j] }
func (h HeapMin) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *HeapMin) Push(x any)        { *h = append(*h, x.(int)) }
func (h *HeapMin) Pop() any {
	ultimo := (*h)[len(*h)-1]
	*h = (*h)[:len(*h)-1]
	return ultimo
}

func main() {
	// uma slice ordenada das chaves do map
	tarefas := map[int]string{18: "limpeza", 9: "backup", 13: "relatorio"}
	horas := slices.Sorted(maps.Keys(tarefas))
	i, _ := slices.BinarySearch(horas, 10)
	fmt.Println("depois de 10:", horas[i], tarefas[horas[i]])
	i, achou := slices.BinarySearch(horas, 13)
	if achou {
		i++ // estritamente depois
	}
	fmt.Println("depois de 13:", horas[i], tarefas[horas[i]])

	// um heap: percorrer a slice nao e ordenar
	h := &HeapMin{}
	for _, n := range []int{5, 1, 4, 2, 3} {
		heap.Push(h, n)
	}
	fmt.Println("slice:", *h)
	var ordem []int
	for h.Len() > 0 {
		ordem = append(ordem, heap.Pop(h).(int))
	}
	fmt.Println("heap.Pop:", ordem)
}
```

```output
depois de 10: 13 relatorio
depois de 13: 18 limpeza
slice: [1 2 4 5 3]
heap.Pop: [1 2 3 4 5]
```

```notes
31 = "13 está na slice: pule-o para pegar o estritamente depois."
40 = "O heap só garante pai ≤ filhos; os irmãos vêm em qualquer ordem."
```

## armadilha.go

{{quiz:c2-trap-4}}

# Toda ordem tem um preço {track=js-ts}

- Map e Set lembram a ordem de chegada; a linguagem não tem mapa nem conjunto ordenado.
- Para vizinhos: array ordenado e busca binária, O(log n) para achar, O(n) para inserir.
- Para o menor primeiro: heap. Só o topo é garantido; em ordem só retirando.

## ideia.md

```md
# Toda ordem tem um preço
- **Chegada**: `Map`, `Set`. Percorrem como os itens entraram.
- **Ordenado**: um array que você mantém em ordem, buscado pela metade.
  `localeCompare` diz qual de dois textos vem antes.
- **Prioridade**: um heap. Só `heap[0]` está com certeza no lugar.
```

```notes
5 = "Pai ≤ filhos não diz nada sobre dois irmãos."
```

```panel
kind = "table"
title = "Vizinhos com limiteInferior"
header = ["Você quer", "Leia"]
rows = [
  ["menor item ≥ x", "`a[i]`, com `i = limiteInferior(a, x)`"],
  ["nenhum item ≥ x", "`i === a.length`: nada a ler"],
]
```

## agenda.ts

```typescript
// primeiro índice cujo item é >= x, ou a.length se não houver
function limiteInferior(a: number[], x: number): number {
  let [ini, fim] = [0, a.length];
  while (ini < fim) {
    const meio = (ini + fim) >>> 1;
    if (a[meio]! < x) ini = meio + 1;
    else fim = meio;
  }
  return ini;
}

// um min-heap num array: cada pai é <= os filhos
function inserir(heap: number[], x: number): void {
  let i = heap.length;
  while (i > 0 && heap[(i - 1) >> 1]! > x) {
    heap[i] = heap[(i - 1) >> 1]!;
    i = (i - 1) >> 1;
  }
  heap[i] = x;
}

function retirar(heap: number[]): number {
  const topo = heap[0]!;
  const ultimo = heap.pop()!;
  let i = 0;
  for (let f = 1; f < heap.length; f = 2 * i + 1) {
    if (f + 1 < heap.length && heap[f + 1]! < heap[f]!) f++;
    if (heap[f]! >= ultimo) break;
    heap[i] = heap[f]!;
    i = f;
  }
  if (heap.length > 0) heap[i] = ultimo;
  return topo;
}

const horas = [9, 13, 18];
console.log("a partir das 10:", horas[limiteInferior(horas, 10)]);

const heap: number[] = [];
for (const n of [5, 1, 4, 2, 3]) inserir(heap, n);
console.log("array:", heap);
console.log("retirados:", Array.from({ length: 5 }, () => retirar(heap)));
```

```output
a partir das 10: 13
array: [ 1, 2, 4, 5, 3 ]
retirados: [ 1, 2, 3, 4, 5 ]
```

```notes
2 = "Divide a faixa ao meio até sobrar um índice."
22 = "Sobe o menor filho até o antigo último item caber."
41 = "O array é um heap, não uma lista ordenada: o 5 vem antes do 3."
```

## armadilha.ts

{{quiz:c2-trap-5}}

# Toda ordem tem um preço {track=kotlin}

- hashMapOf não promete ordem; mutableMapOf lembra a ordem de inserção; TreeMap mantém as chaves ordenadas e paga O(log n) por operação.
- Um TreeMap responde vizinhança em O(log n): floor, lower, ceiling e higher. Num HashMap, seria varrer todas as chaves.
- PriorityQueue é um heap: só garante o menor no topo. Em ordem, só com poll em sequência.
- TreeMap usa o Comparator como igualdade: duas chaves que comparam 0 viram uma só.

## ideia.md

```md
# Toda ordem tem um preço
- **Nenhuma**: `hashMapOf`, `hashSetOf`. O(1) em média.
- **Inserção**: `mutableMapOf`, `mutableSetOf`, `linkedMapOf`.
- **Ordenada**: `TreeMap`, `TreeSet`, de `java.util`. O(log n) e navegação.
- **Prioridade**: `PriorityQueue`. Só o topo está em ordem.
- **Comparator**: `compareBy`, `compareByDescending`, `thenBy`.
`toSortedMap()` devolve um mapa novo com as entradas daquele momento, não uma visão do original.
```

```notes
3 = "O `mutableMapOf` padrão é um LinkedHashMap: a ordem custa um elo a mais por entrada."
4 = "Set ou map ordenado trata \"compara 0\" como a mesma chave, diga o `equals` o que disser."
```

```panel
kind = "table"
title = "Navegando no TreeMap"
caption = "Todos devolvem null se não houver."
header = ["Método", "Devolve"]
rows = [
  ["`floorKey(x)`", "maior chave ≤ x"],
  ["`lowerKey(x)`", "maior chave < x"],
  ["`ceilingKey(x)`", "menor chave ≥ x"],
  ["`higherKey(x)`", "menor chave > x"],
]
```

## agenda.kt

```kotlin
import java.util.PriorityQueue
import java.util.TreeMap

fun main() {
    // TreeMap: vizinhos em ordem, O(log n)
    // sortedMapOf devolve SortedMap: lá não há ceiling
    val agenda = TreeMap<Int, String>()
    agenda[9] = "backup"
    agenda[13] = "relatorio"
    agenda[18] = "limpeza"
    println("depois de 10: ${agenda.ceilingEntry(10)}")
    println("antes de 10: ${agenda.floorEntry(10)}")
    println("depois de 13: ${agenda.higherEntry(13)}")

    // PriorityQueue: percorrer não é ordenar
    val pq = PriorityQueue(listOf(5, 1, 4, 2, 3))
    println("for: $pq")
    val ordem = mutableListOf<Int>()
    while (pq.isNotEmpty()) ordem.add(pq.poll())
    println("poll: $ordem")
}
```

```output
depois de 10: 13=relatorio
antes de 10: 9=backup
depois de 13: 18=limpeza
for: [1, 2, 4, 5, 3]
poll: [1, 2, 3, 4, 5]
```

```notes
15 = "13 existe, mas `higher` quer estritamente maior. `ceilingEntry(13)` devolveria o próprio 13."
19 = "O heap só garante pai ≤ filhos; irmãos ficam em qualquer ordem. O `toString` mostra o array do heap."
```

## armadilha.kt

{{quiz:c2-trap-6}}

# A API que morde

- Numa List<Integer>, remove(1) tira o índice 1; para tirar o valor, remove(Integer.valueOf(1)).
- List.of, List.copyOf e stream().toList() são imutáveis, e Arrays.asList tem tamanho fixo: add neles lança UnsupportedOperationException.
- Remover dentro do for-each lança ConcurrentModificationException; uso removeIf ou Iterator.remove.
- new HashMap<>(n) ainda redimensiona: n é capacidade e o limite é 75% dela. Para n itens, HashMap.newHashMap(n), do Java 19.

## ideia.md

```md
# Cinco mordidas da API (Application Programming Interface, Interface de Programação de Aplicações)
- `remove(1)` numa `List<Integer>` tira o **índice** 1, não o valor.
- `List.of`, `List.copyOf` e `toList()` são **imutáveis**: `add` lança exceção.
- Remover no **for-each** lança `ConcurrentModificationException`: use `removeIf`.
- `new HashMap<>(1000)` redimensiona antes dos 1.000 itens: o limite é 75% da capacidade.
- **Chave mutável**: mudou um campo do `hashCode` depois do `put`, a entrada some.
```

```notes
6 = "Ela fica na gaveta do hash antigo, e o `get` procura na nova. Chave é record ou objeto imutável."
```

```panel
kind = "table"
title = "Dá para fazer add?"
header = ["Lista", "add?"]
rows = [
  ["`List.of`, `List.copyOf`", "não"],
  ["`stream().toList()`", "não (Java 16)"],
  ["`Collectors.toList()`", "sim na prática, sem promessa"],
  ["`Arrays.asList`", "`set` sim, `add` não"],
  ["`Collections.unmodifiableList`", "não, mas é visão: mudar a original aparece nela"],
]
```

## Mordidas.java

```java
import java.util.*;
import java.util.stream.*;

public class Mordidas {
    public static void main(String[] a) {
        // remove(int) tira o índice
        var ids = new ArrayList<>(List.of(1, 2, 3));
        ids.remove(1);
        System.out.println("remove(1): " + ids);
        // remove(Object) tira o valor
        ids = new ArrayList<>(List.of(1, 2, 3));
        ids.remove(Integer.valueOf(1));
        System.out.println("remove(valueOf(1)): "
            + ids);

        var visao = Arrays.asList(1, 2, 3);
        visao.set(0, 9);
        try { visao.add(4); }
        catch (UnsupportedOperationException e) {
            System.out.println("asList: set ok "
                + visao + ", add não");
        }
        var nomes = Stream.of("ana", "bia")
            .toList();
        try { nomes.add("caio"); }
        catch (UnsupportedOperationException e) {
            System.out.println("toList: add não");
        }

        var nums = new ArrayList<>(List.of(1, 2, 3));
        try {
            for (Integer n : nums)
                if (n == 1) nums.remove(n);
        } catch (ConcurrentModificationException e) {
            System.out.println("for-each: "
                + e.getClass().getSimpleName());
        }
        nums.removeIf(n -> n == 2);
        System.out.println("removeIf: " + nums);
    }
}
```

```output
remove(1): [1, 3]
remove(valueOf(1)): [2, 3]
asList: set ok [9, 2, 3], add não
toList: add não
for-each: ConcurrentModificationException
removeIf: [3]
```

```notes
24 = "`Collectors.toList()` devolve ArrayList na prática; `Stream.toList()` é imutável."
33 = "O 1 saiu, mas o iterador percebe a mudança no próximo passo e lança a exceção."
```

## incidente-tolist.log

{{quiz:c3-incident-1}}

# O que o compilador deixa passar {track=rust}

- Num Vec, remove(i) recebe um índice, sem sobrecarga: para remover por valor, retain.
- Chave ausente é None, não null: map[&k] e unwrap() dão panic nela.
- Uma variável é imutável até o mut, e remover dentro de um for sobre o mesmo Vec não compila (E0502): retain.
- with_capacity(n) reserva espaço, mas o len fica em 0. Uma chave é &K, nunca &mut K.

## ideia.md

```md
# Seis mordidas da API (Application Programming Interface)
- `remove(1)` num `Vec` remove o **índice** 1, não o valor. Para um valor, `retain`.
- Sem `null`: `get` devolve um `Option`; `map[&k]` e `unwrap()` dão **panic** se a chave faltar.
- Uma variável é **imutável** até o `mut`: `push` não compila.
- Um **for** sobre um `Vec` que remove dele não compila (E0502): `retain`.
- `with_capacity(1000)` reserva espaço, com o `len` ainda em 0.
- Uma chave é **só de leitura**: `iter_mut` dá `&K` e `&mut V`.
```

```notes
7 = "Mudar um campo usado pelo `hash` debaixo da tabela faria a entrada sumir. Mutabilidade interior (`Cell`) ainda permite, e é um bug."
```

```panel
kind = "table"
title = "Dá para dar push?"
header = ["Valor", "push?"]
rows = [
  ["`let v = vec![1]`", "não: E0596"],
  ["`let mut v = vec![1]`", "sim"],
  ["`&v` ou `&[i32]`", "não: visão só de leitura"],
  ["`&mut v`", "sim, enquanto nenhum outro empréstimo estiver vivo"],
  ["`let mut a = [1, 2]`", "não: o array tem tamanho fixo"],
]
```

## mordidas.rs

```rust
use std::collections::HashMap;

fn main() {
    // remove(i) recebe um indice, nao um valor
    let mut ids = vec![1, 2, 3];
    ids.remove(1);
    println!("remove(1): {:?}", ids);
    // retain fica com o que o teste aceita: remove por valor
    let mut ids = vec![1, 2, 3];
    ids.retain(|&n| n != 1);
    println!("retain: {:?}", ids);

    // chave ausente e None, nao null
    let estoque = HashMap::from([("A1", 5), ("B2", 0)]);
    println!("get Z9: {:?}", estoque.get("Z9"));

    // with_capacity(n) reserva espaco para n itens sem redimensionar
    let mut mapa = HashMap::with_capacity(1000);
    let antes = mapa.capacity();
    println!("tamanho: {}", mapa.len());
    for i in 0..1000 {
        mapa.insert(i, i);
    }
    println!("mesma capacidade: {}", mapa.capacity() == antes);
    println!("cabe 1000: {}", antes >= 1000);

    // retain tambem existe no HashMap, sem iterador no caminho
    mapa.retain(|k, _| k % 2 == 0);
    println!("ficaram: {}", mapa.len());
}
```

```output
remove(1): [1, 3]
retain: [2, 3]
get Z9: None
tamanho: 0
mesma capacidade: true
cabe 1000: true
ficaram: 500
```

```notes
6 = "Não há sobrecarga: `remove` só recebe um índice. Para um valor, `retain`."
15 = "Chave ausente é `None`; `estoque[\"Z9\"]` daria panic."
18 = "`with_capacity` reserva espaço e não põe itens: o `len` fica em 0."
28 = "`retain` remove durante a varredura, e o borrow checker concorda: o laço mora dentro da std."
```

## recusa.rs

```rust
fn main() {
    let mut nums = vec![1, 2, 3];
    for n in &nums {
        if *n == 1 {
            nums.remove(0);
        }
    }
}
```

```output
error[E0502]: cannot borrow `nums` as mutable because it is also borrowed as immutable
 --> recusa.rs:5:13
  |
3 |       for n in &nums {
  |       -        -----
  |       |        |
  |       |        immutable borrow occurs here
  |  _____|        immutable borrow later used here
  | |
4 | |         if *n == 1 {
5 | |             nums.remove(0);
  | |             ^^^^^^^^^^^^^^ mutable borrow occurs here
6 | |         }
7 | |     }
  | |_____- this for loop borrows `nums` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection

For more information about this error, try `rustc --explain E0502`.
error: could not compile `recusa` (bin "recusa") due to 1 previous error
```

```notes
5 = "O `for` segura um empréstimo compartilhado de `nums` até o fim; `remove` precisa de um mutável."
```

## incidente-tolist.log

{{quiz:c3-incident-2}}

# O que o Python deixa passar {track=python}

- remove(x) apaga o primeiro valor igual; pop(i) e del a[i] recebem uma posição.
- Remover de uma list dentro de um for sobre ela não lança nada e pula itens; um dict ou set que muda de tamanho durante o próprio for lança RuntimeError.
- Chave ausente: d[k] lança KeyError, get devolve None, e o defaultdict cria a chave só de ser lido.
- [[0] * 3] * 2 repete uma referência: as duas linhas são uma lista só.

## ideia.md

```md
# Cinco mordidas das coleções
- `pop(1)` remove a **posição** 1, não o valor 1. Para um valor, `remove`.
- Um **for** sobre uma list que remove dela **pula** itens: monte uma lista nova.
- Um `dict` que muda de tamanho dentro do próprio `for`: **RuntimeError**.
- `defaultdict`: `d[k]` numa chave ausente **insere** a chave. O `get` não.
- `[linha] * n` coloca a **mesma** lista n vezes: use `[[0] * 3 for _ in range(2)]`.
```

```notes
4 = "Para apagar enquanto percorre, faça o laço sobre uma cópia: `for k in list(d):`."
```

```panel
kind = "table"
title = "Chave ausente"
header = ["Chamada", "O que acontece"]
rows = [
  ["`d[k]` num `dict`", "`KeyError`"],
  ["`d.get(k)`", "`None`, nada é inserido"],
  ["`d[k]` num `defaultdict`", "o padrão é inserido e devolvido"],
  ["`k in d`", "`False`, nada é inserido"],
]
```

## mordidas.py

```python
from collections import defaultdict

# pop(i) recebe uma posição, remove(x) recebe um valor
ids = [3, 2, 1]
ids.pop(1)
print("pop(1):", ids)
ids = [3, 2, 1]
ids.remove(1)
print("remove(1):", ids)

# remover dentro do for pula o item seguinte
nums = [1, 1, 2, 3]
for n in nums:
    if n == 1:
        nums.remove(n)
print("for + remove:", nums)
nums = [n for n in [1, 1, 2, 3] if n != 1]
print("lista nova:", nums)

# ler uma chave ausente de um defaultdict cria a chave
estoque = defaultdict(int, {"A1": 5})
print("Z9:", estoque["Z9"], "Z9" in estoque)

# * repete a referência, não a linha
grade = [[0] * 3] * 2
grade[0][0] = 7
print("grade:", grade)
```

```output
pop(1): [3, 1]
remove(1): [3, 2]
for + remove: [1, 2, 3]
lista nova: [2, 3]
Z9: 0 True
grade: [[7, 0, 0], [7, 0, 0]]
```

```notes
15 = "O primeiro 1 sai, tudo desliza para a esquerda, e o laço passa do segundo 1."
22 = "Ler `Z9` criou a chave, com 0."
```

## recusa.py

```python
estoque = {"A1": 5, "B2": 0}
for sku in estoque:
    if estoque[sku] == 0:
        del estoque[sku]
```

```output
Traceback (most recent call last):
  File "recusa.py", line 2, in <module>
    for sku in estoque:
               ^^^^^^^
RuntimeError: dictionary changed size during iteration
```

```notes
2 = "O erro aparece no passo seguinte do laço, não no `del`."
```

## incidente-tolist.log

{{quiz:c3-incident-3}}

# O que o compilador deixa passar {track=go}

- Uma sub-slice divide o array: escrever por ela, ou um append com capacidade sobrando, muda a original.
- slices.Delete desloca no lugar: fico com a slice que ele devolve.
- Chave ausente devolve o valor zero: v, ok diferencia. Escrever num map nil dá panic.
- O valor do for range é uma cópia: para mudar um item, uso s[i].

## ideia.md

```md
# Cinco mordidas de slices e maps
- `s[:2]` é uma visão do **mesmo array**, com espaço para o `append` escrever sobre `s[2]`.
- `slices.Delete` desloca **no lugar** e devolve a slice menor: use o retorno.
- Chave ausente é lida como o **valor zero**; `v, ok` diferencia.
- Um **map nil** pode ser lido, mas escrever nele dá **panic**.
- Em `for _, v := range s`, `v` é uma **cópia**.
```

```notes
2 = "`s[:2:2]` ou `slices.Clone` impedem o `append` de alcançar `s`."
```

```panel
kind = "table"
title = "Muda a original?"
header = ["Código", "Muda `s`?"]
rows = [
  ["`t := s[:2]; t[0] = 9`", "sim"],
  ["`t := slices.Clone(s)` e escrever", "não"],
  ["`append(s[:2], x)`", "sim, o `s[2]`"],
  ["`append(s[:2:2], x)`", "não: array novo"],
]
```

## mordidas.go

```go
package main

import (
	"fmt"
	"slices"
)

type Item struct{ Qtd int }

func main() {
	// uma sub-slice divide o array
	nums := []int{1, 2, 3}
	inicio := nums[:2]
	inicio[0] = 9
	fmt.Println("nums:", nums)
	// o append escreve no espaco que sobra
	inicio = append(inicio, 7)
	fmt.Println("depois do append:", nums)

	// slices.Delete desloca no lugar e zera o fim
	ids := []int{1, 2, 3}
	menor := slices.Delete(ids, 0, 1)
	fmt.Println("Delete:", menor, "antiga:", ids)

	// chave ausente devolve o valor zero
	estoque := map[string]int{"A1": 5, "B2": 0}
	qtd, ok := estoque["Z9"]
	fmt.Println("Z9:", qtd, ok)

	// o valor do range e uma copia
	itens := []Item{{1}, {2}}
	for _, it := range itens {
		it.Qtd += 10
	}
	fmt.Println("copia:", itens)
	for i := range itens {
		itens[i].Qtd += 10
	}
	fmt.Println("indice:", itens)
}
```

```output
nums: [9 2 3]
depois do append: [9 2 7]
Delete: [2 3] antiga: [2 3 0]
Z9: 0 false
copia: [{1} {2}]
indice: [{11} {12}]
```

```notes
17 = "Tamanho 2 e capacidade 3: o 7 cai sobre o antigo terceiro item."
22 = "A slice antiga mantém o tamanho e enxerga o deslocamento, com um zero no fim."
32 = "`it` é uma cópia: os itens ficam como estavam."
```

## incidente-tolist.log

{{quiz:c3-incident-4}}

# O que os tipos deixam passar {track=js-ts}

- `splice` recebe uma posição; para remover pelo valor, `filter`, ou ache a posição antes.
- `delete a[i]` deixa um buraco e mantém o `length`.
- Map e Set comparam objetos e arrays por identidade: conteúdo igual é outra chave.
- A cópia com spread é rasa: o que é aninhado segue compartilhado.

## ideia.md

```md
# Mordidas das coleções
- `splice(1, 1)` tira a **posição** 1, não o valor 1.
- Chave ausente é lida como `undefined`; `??` só dá o padrão nesse caso ou em `null`.
- `[...lista]` e `{ ...obj }` copiam um nível.
- Um `for` num `Set` ou array percorre o original, **sem foto**.
```

```notes
3 = "`0 || 10` dá 10, `0 ?? 10` dá 0."
```

```panel
kind = "table"
title = "Tirar um item"
header = ["Chamada", "Efeito"]
rows = [
  ["`splice(i, 1)`", "tira a posição `i`, desloca o resto"],
  ["`filter(teste)`", "um array novo com o que passa"],
  ["`delete a[i]`", "deixa um buraco, mesmo `length`"],
  ["`map.delete(chave)`", "tira a chave"],
]
```

## mordidas.ts

```typescript
// splice recebe uma posição, filter testa cada valor
const ids = [3, 2, 1];
ids.splice(1, 1);
console.log("splice(1, 1):", ids);
console.log("filter:", [3, 2, 1].filter((n) => n !== 1));

// delete deixa um buraco e mantém o length
const lugares = ["a", "b", "c"];
delete lugares[1];
console.log("delete:", lugares.length, lugares);

// uma chave array é achada por identidade, não pelo conteúdo
const donos = new Map<number[], string>();
const chave = [2, 3];
donos.set(chave, "ana");
console.log("mesmo array:", donos.get(chave));
console.log("array igual:", donos.get([2, 3]));

// a cópia com spread é rasa
const pedido = { linhas: ["leite"] };
const copia = { ...pedido };
copia.linhas.push("pão");
console.log("original:", pedido.linhas);
```

```output
splice(1, 1): [ 3, 1 ]
filter: [ 3, 2 ]
delete: 3 [ 'a', <1 empty item>, 'c' ]
mesmo array: ana
array igual: undefined
original: [ 'leite', 'pão' ]
```

```notes
3 = "A posição 1 tinha o 2: o valor 1 fica."
9 = "O `length` segue 3, sem nada no meio."
17 = "Outro array com 2 e 3 é outra chave."
23 = "Os dois pedidos têm o mesmo array `linhas`."
```

## incidente-relatorio.log

{{quiz:c3-incident-5}}

# O que os tipos deixam passar {track=kotlin}

- Numa MutableList<Int>, remove(1) tira o valor e removeAt(1) tira a posição.
- List é só leitura, não imutável: quem tem a MutableList ainda a altera. toList() tira uma cópia.
- Remover dentro de um for na mesma lista lança ConcurrentModificationException; uso removeAll com uma lambda.
- HashMap(n) ainda redimensiona: n é a capacidade e o limite é 75% dela.

## ideia.md

```md
# Cinco mordidas da API (Application Programming Interface)
- `remove(1)` tira o **valor** 1; `removeAt(1)` tira a **posição** 1.
- Uma `List` é uma **visão só de leitura** do que aponta, não a promessa de que nunca muda.
- `listOf` não tem `add` no tipo, e um cast não faz a lista crescer.
- Remover num **for** lança `ConcurrentModificationException`: use `removeAll { }`.
- **Chave mutável**: mude um campo usado no `hashCode` depois do `put`, e a entrada some.
```

```notes
6 = "Ela fica na gaveta do hash antigo, e o `get` procura na nova. Chave é objeto imutável."
```

```panel
kind = "table"
title = "Pode adicionar?"
header = ["Como nasceu", "add?"]
rows = [
  ["`listOf`", "não"],
  ["`toList()`", "não no tipo; é cópia"],
  ["`mutableListOf`, `toMutableList()`", "sim"],
  ["uma `MutableList` vista como `List`", "só quem tem a `MutableList`"],
]
```

## mordidas.kt

```kotlin
fun main() {
    // removeAt tira a posição, remove tira o valor
    val ids = mutableListOf(1, 2, 3)
    ids.removeAt(1)
    println("removeAt(1): $ids")
    val outros = mutableListOf(1, 2, 3)
    outros.remove(1)
    println("remove(1): $outros")

    // só leitura não é imutável
    val carrinho = mutableListOf("ana")
    val visao: List<String> = carrinho
    val copia = carrinho.toList()
    carrinho.add("bia")
    println("visão: $visao, cópia: $copia")

    val nomes = listOf("ana", "bia")
    try {
        (nomes as MutableList<String>).add("caio")
    } catch (e: UnsupportedOperationException) {
        println("listOf: add não")
    }

    val nums = mutableListOf(1, 2, 3)
    try {
        for (n in nums) if (n == 1) nums.remove(n)
    } catch (e: ConcurrentModificationException) {
        println("for: ${e.javaClass.simpleName}")
    }
    nums.removeAll { it == 2 }
    println("removeAll: $nums")
}
```

```output
removeAt(1): [1, 3]
remove(1): [2, 3]
visão: [ana, bia], cópia: [ana]
listOf: add não
for: ConcurrentModificationException
removeAll: [3]
```

```notes
12 = "O mesmo objeto, visto por um tipo mais estreito: o `add` posterior aparece nela."
28 = "O 1 saiu, mas o iterador percebe a mudança no passo seguinte e lança a exceção."
```

## incidente-indice.log

{{quiz:c3-incident-6}}

# Coleção dividida entre threads

- Bean do Spring é singleton: uma coleção num campo é dividida por todas as threads de requisição.
- HashMap, ArrayList, ArrayDeque e LinkedHashMap corrompem sem aviso. Troco por ConcurrentHashMap, CopyOnWriteArrayList (lida muito, mudada pouco) ou fila bloqueante com limite.
- Crio sob demanda com computeIfAbsent, numa chamada atômica, e travo o menor pedaço: por usuário, não o serviço inteiro.
- Antes de escolher, faço a conta de memória: usuários × itens × bytes por item.

## ideia.md

```md
# Compartilhou? Troque a coleção
- Bean singleton: o campo é **um só** para todas as threads.
- Várias threads? **Troque a coleção**, não ponha `synchronized` em tudo.
- `ConcurrentHashMap` recusa `null` na chave e no valor.
- `Collections.synchronizedList` protege cada chamada; para iterar, `synchronized (lista)` à mão.
```

```notes
2 = "HashMap, ArrayList e TreeMap não têm proteção: escritas ao mesmo tempo corrompem a estrutura sem aviso, e uma thread pode ficar presa girando nela."
4 = "Migrou um HashMap que fazia `put(k, null)`? Agora é NPE (NullPointerException, Exceção de Ponteiro Nulo)."
```

```panel
kind = "table"
title = "Compartilhado? Troque por"
caption = "LinkedBlockingQueue sem capacidade aceita até Integer.MAX_VALUE: a fila cresce até estourar a memória."
header = ["Hoje", "Troque por"]
rows = [
  ["`HashMap`", "`ConcurrentHashMap`"],
  ["lista de listeners", "`CopyOnWriteArrayList`"],
  ["fila entre produtor e consumidor", "`ArrayBlockingQueue`: o limite segura o produtor"],
  ["`TreeMap`", "`ConcurrentSkipListMap`"],
  ["cache com limite e expiração", "Caffeine"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-1}}

## EventosRecentes.java

```java
import java.util.*;
import java.util.concurrent.*;

public class EventosRecentes {
    record Evento(long usuario, int n) {}

    static final Map<Long, ArrayDeque<Evento>>
        porUsuario = new ConcurrentHashMap<>();

    static void registrar(long id, Evento e) {
        var d = porUsuario.computeIfAbsent(
            id, k -> new ArrayDeque<>());
        synchronized (d) { // lock por usuário
            d.addFirst(e);
            if (d.size() > 1_000) d.pollLast();
        }
    }

    public static void main(String[] a) {
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 10_000; i++) {
                long u = i % 3;
                int n = i;
                ex.submit(() ->
                    registrar(u, new Evento(u, n)));
            }
        } // o close espera todas as tarefas
        porUsuario.forEach((u, d) ->
            System.out.println("usuário " + u
                + ": " + d.size()));
        System.out.println("deques: "
            + porUsuario.size());
    }
}
```

```output
usuário 0: 1000
usuário 1: 1000
usuário 2: 1000
deques: 3
```

```notes
11 = "Atômico: duas threads não criam dois deques para o mesmo usuário."
13 = "A disputa fica entre requisições do mesmo usuário, não do serviço inteiro."
```

# Coleção compartilhada, vigiada pelo compilador {track=rust}

- Uma coleção alcançada por várias threads de requisição é compartilhada. O Rust recusa, na compilação, um HashMap que duas threads poderiam mudar sem cadeado.
- Eu a compartilho com Arc<Mutex<..>>, Arc<RwLock<..>> quando se lê muito, ou um canal limitado.
- Travo o menor pedaço: um Mutex por usuário, não o serviço inteiro.
- Um panic segurando o cadeado o envenena. Antes de escolher, conta de memória: usuários × itens × bytes.

## ideia.md

```md
# Compartilhou? Embrulhe a coleção
- `Arc<T>` compartilha o dono; `Mutex<T>` ou `RwLock<T>` decide quem muda. Um `RefCell` não é `Sync`: sem cadeado, não compila.
- Não trave tudo: pegue o **menor pedaço**.
- `lock()` devolve um `Result`: uma thread que deu panic segurando o guard **envenena** o cadeado.
- `RwLock` deixa entrar vários leitores, ou um escritor.
- A `std` não tem mapa hash concorrente: `Mutex<HashMap>`, ou a crate `dashmap`.
```

```notes
4 = "O próximo `lock()` devolve `Err`. O `unwrap()` transforma isso em outro panic; `into_inner()` no erro recupera os dados."
```

```panel
kind = "table"
title = "Compartilhou? Embrulhe em"
caption = "mpsc::channel não tem limite: a fila pode crescer até a memória estourar."
header = ["Hoje", "Embrulhe em"]
rows = [
  ["`HashMap`", "`Mutex<HashMap>`, ou `RwLock`"],
  ["lista de ouvintes", "`RwLock<Vec<..>>`"],
  ["fila produtor-consumidor", "`mpsc::sync_channel(n)`"],
  ["cache com expiração", "uma crate como a moka"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-2}}

## mapa_compartilhado.rs

```rust
use std::collections::HashMap;
use std::thread;

fn main() {
    let mut por_usuario: HashMap<u64, u32> = HashMap::new();
    thread::scope(|s| {
        s.spawn(|| por_usuario.insert(1, 10));
        s.spawn(|| por_usuario.insert(2, 20));
    });
}
```

```output
error[E0499]: cannot borrow `por_usuario` as mutable more than once at a time
 --> mapa_compartilhado.rs:8:17
  |
6 |     thread::scope(|s| {
  |                    - has type `&'1 Scope<'1, '_>`
7 |         s.spawn(|| por_usuario.insert(1, 10));
  |         -------------------------------------
  |         |       |  |
  |         |       |  first borrow occurs due to use of `por_usuario` in closure
  |         |       first mutable borrow occurs here
  |         argument requires that `por_usuario` is borrowed for `'1`
8 |         s.spawn(|| por_usuario.insert(2, 20));
  |                 ^^ ----------- second borrow occurs due to use of `por_usuario` in closure
  |                 |
  |                 second mutable borrow occurs here
  |
note: requirement that the value outlives `'1` introduced here
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/scoped.rs:203:34

For more information about this error, try `rustc --explain E0499`.
error: could not compile `mapa_compartilhado` (bin "mapa_compartilhado") due to 1 previous error
```

```notes
8 = "Duas threads mudariam o mesmo mapa: o compilador recusa antes de o programa rodar."
```

## eventos_recentes.rs

```rust
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::thread;

struct Evento {
    usuario: u64,
    n: u32,
}

type Fila = Arc<Mutex<VecDeque<Evento>>>;

fn registrar(por_usuario: &Mutex<HashMap<u64, Fila>>, id: u64, e: Evento) {
    // o cadeado do mapa dura so para achar ou criar a fila
    let fila = por_usuario.lock().unwrap().entry(id).or_default().clone();
    let mut fila = fila.lock().unwrap(); // cadeado por usuario
    fila.push_front(e);
    if fila.len() > 1_000 {
        fila.pop_back();
    }
}

fn main() {
    let por_usuario = Mutex::new(HashMap::new());
    thread::scope(|s| {
        for t in 0..4u32 {
            let por_usuario = &por_usuario;
            s.spawn(move || {
                for i in (t..10_000).step_by(4) {
                    let usuario = u64::from(i % 3);
                    registrar(por_usuario, usuario, Evento { usuario, n: i });
                }
            });
        }
    });
    let mapa = por_usuario.lock().unwrap();
    let mut usuarios: Vec<_> = mapa.keys().copied().collect();
    usuarios.sort();
    for u in usuarios {
        let f = mapa[&u].lock().unwrap();
        println!("usuario {u}: {}", f.len());
    }
    println!("filas: {}", mapa.len());
}
```

```output
usuario 0: 1000
usuario 1: 1000
usuario 2: 1000
filas: 3
```

```notes
14 = "Sob o cadeado do mapa: duas threads não criam duas filas para um usuário."
15 = "A disputa é entre requisições do mesmo usuário, não do serviço inteiro."
```

# Compartilhada por toda requisição {track=python}

- Uma coleção no nível do módulo é uma só para o processo inteiro: toda thread de requisição lê e escreve o mesmo objeto.
- Entre produtor e consumidor, queue.Queue(maxsize=n) faz o put esperar quando está cheia; deque(maxlen=n) joga fora a outra ponta.
- Um passo composto, olhar e depois gravar, fica sob uma Lock; eu seguro a trava só enquanto esse passo dura.
- Antes de escolher, faço a conta de memória: usuários × itens × bytes por item.

## ideia.md

```md
# Compartilhada? Escolha quem segura o limite
- Um `dict` no topo do módulo vive enquanto o processo viver e é **compartilhado**.
- **Guardar só os últimos N** de cada usuário: `deque(maxlen=N)`.
- **Não perder nada** e segurar o produtor: `queue.Queue(maxsize=N)`.
- Crie a entrada de um usuário novo dentro de uma `Lock`, num bloco só.
- Cada processo worker tem a sua **própria** memória: estado que todos enxergam vai para fora, no Redis ou no banco.
```

```notes
3 = "`append` e `appendleft` num deque são thread-safe; uma decisão baseada no que você leu não é."
```

```panel
kind = "table"
title = "Qual usar"
header = ["Preciso de", "Uso"]
rows = [
  ["últimos N eventos por usuário", "`dict` de `deque(maxlen=N)`"],
  ["trabalho esperando consumidor, sem perder nada", "`queue.Queue(maxsize=N)`"],
  ["cache com limite e expiração", "`cachetools.TTLCache` com trava, ou Redis"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-3}}

## eventos_recentes.py

```python
from collections import deque
from concurrent.futures import ThreadPoolExecutor
from threading import Lock

por_usuario = {}  # um só para o processo inteiro
trava_mapa = Lock()  # só para achar ou criar a fila


def registrar(usuario, n):
    with trava_mapa:
        fila = por_usuario.get(usuario)
        if fila is None:
            fila = por_usuario[usuario] = deque(maxlen=1_000)
    fila.appendleft(n)  # o maxlen descarta o mais antigo


with ThreadPoolExecutor(max_workers=8) as pool:
    for n in range(10_000):
        pool.submit(registrar, n % 3, n)

for usuario in sorted(por_usuario):
    print(f"usuário {usuario}: {len(por_usuario[usuario])}")
print("filas:", len(por_usuario))
```

```output
usuário 0: 1000
usuário 1: 1000
usuário 2: 1000
filas: 3
```

```notes
13 = "Sob a trava do mapa: duas threads não criam duas filas para um usuário."
14 = "A trava já foi solta: o append no deque não precisa de nenhuma."
```

# Compartilhada por toda requisição {track=go}

- O net/http roda cada requisição numa goroutine: um map em variável de pacote ou no struct do handler é de todas.
- O map não é seguro para isso: uma escrita ao lado de outro acesso pode derrubar o processo. Protejo com sync.Mutex ou RWMutex.
- Travo o menor pedaço: um Mutex por usuário, não o serviço inteiro.
- Antes de escolher, a conta de memória: usuários × itens × bytes por item.

## ideia.md

```md
# Compartilhou? Proteja a coleção
- O map de um handler é **dividido** por todas as goroutines de requisição.
- `sync.Mutex`, ou `sync.RWMutex` quando há muito mais leitura que escrita.
- **Guardar os últimos N** de cada usuário: uma slice por usuário, aparada sob o lock dela.
- **Segurar o produtor**: um canal com buffer, `make(chan T, n)`, bloqueia quem envia quando enche.
- `go test -race` aponta os acessos sem proteção que acontecem durante os testes.
```

```notes
3 = "`sync.Map` é para casos especiais: chave escrita uma vez e lida muitas, ou goroutines em chaves separadas."
```

```panel
kind = "table"
title = "Compartilhou? Proteja com"
header = ["Hoje", "Use"]
rows = [
  ["`map`", "`sync.RWMutex` ao lado"],
  ["fila entre produtor e consumidor", "canal com buffer"],
  ["contador", "`atomic.Int64`"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-4}}

## eventos_recentes.go

```go
package main

import (
	"fmt"
	"maps"
	"slices"
	"sync"
)

type Fila struct {
	mu      sync.Mutex
	eventos []int
}

var (
	mu         sync.Mutex // so para achar ou criar a fila
	porUsuario = map[int]*Fila{}
)

func registrar(usuario, evento int) {
	mu.Lock()
	f := porUsuario[usuario]
	if f == nil {
		f = &Fila{}
		porUsuario[usuario] = f
	}
	mu.Unlock()

	f.mu.Lock() // lock por usuario
	defer f.mu.Unlock()
	f.eventos = append(f.eventos, evento)
	if len(f.eventos) > 1_000 {
		f.eventos = f.eventos[1:] // descarta o mais antigo
	}
}

func main() {
	var wg sync.WaitGroup
	for t := range 4 {
		wg.Go(func() {
			for i := t; i < 10_000; i += 4 {
				registrar(i%3, i)
			}
		})
	}
	wg.Wait()
	for _, u := range slices.Sorted(maps.Keys(porUsuario)) {
		fmt.Printf("usuario %d: %d\n", u, len(porUsuario[u].eventos))
	}
	fmt.Println("filas:", len(porUsuario))
}
```

```output
usuario 0: 1000
usuario 1: 1000
usuario 2: 1000
filas: 3
```

```notes
21 = "Sob o lock do map: duas goroutines não criam duas filas para o mesmo usuário."
29 = "O append segura só o lock deste usuário: os outros esperam apenas o lock curto do map."
```

# Compartilhado por todo pedido {track=js-ts}

- Um Map no topo do módulo é um só para o processo: todo pedido o vê.
- Uma thread roda o código: entre dois awaits nada mais roda; em cada await, outros pedidos podem entrar.
- Um valor lido antes de um await pode estar velho depois: leia e grave do mesmo lado.
- Cada processo e worker tem sua memória. Faça a conta: usuários × itens × bytes.

## ideia.md

```md
# Compartilhado? Olhe os awaits
- Um `Map` no topo do módulo vive tanto quanto o processo.
- **Guardar os últimos N** por usuário: insira e apare.
- **Não perder nada**: fila num broker ou banco, fora da memória.
- Estado que todo processo precisa ver vai para **Redis** ou banco.
```

```notes
2 = "O que você nunca remove fica até o processo acabar."
```

```panel
kind = "table"
title = "Onde fica"
header = ["Precisa de", "Use"]
rows = [
  ["últimos N por usuário", "`Map` de arrays, aparados"],
  ["trabalho que não se perde", "fila num broker ou banco"],
  ["uma contagem para todos", "Redis ou o banco"],
]
```

## incidente-avisos.log

{{quiz:c4-incident-5}}

## eventos_recentes.ts

```typescript
// um Map para o processo todo, visto por todos os pedidos
const contagens = new Map<string, number>();
// no lugar de qualquer I/O: outros pedidos rodam enquanto espera
const salvar = () => new Promise<void>((fim) => setImmediate(fim));

async function lerDepoisEsperar(usuario: string): Promise<void> {
  const vistos = contagens.get(usuario) ?? 0;
  await salvar();
  contagens.set(usuario, vistos + 1);
}

async function esperarDepoisLer(usuario: string): Promise<void> {
  await salvar();
  contagens.set(usuario, (contagens.get(usuario) ?? 0) + 1);
}

const rodar = async (registrar: (usuario: string) => Promise<void>) => {
  contagens.clear();
  await Promise.all(Array.from({ length: 100 }, () => registrar("ana")));
  return contagens.get("ana");
};

console.log("ler, esperar, gravar:", await rodar(lerDepoisEsperar));
console.log("esperar, ler, gravar:", await rodar(esperarDepoisLer));
```

```output
ler, esperar, gravar: 1
esperar, ler, gravar: 100
```

```notes
9 = "As 100 chamadas leem 0 antes de qualquer uma gravar."
14 = "Ler e gravar ficam juntos: nenhuma outra chamada entra no meio."
```

# Coleção compartilhada entre corrotinas {track=kotlin}

- Um bean do Spring ou um object é singleton: a coleção num campo é de todos os pedidos, e corrotinas em Dispatchers.Default rodam em várias threads.
- HashMap, ArrayList e ArrayDeque corrompem calados. Troco por ConcurrentHashMap ou CopyOnWriteArrayList (muita leitura, pouca mudança).
- Crio sob demanda com computeIfAbsent, numa chamada atômica, e tranco o menor pedaço: por usuário, não o serviço inteiro.
- Antes de escolher, faço a conta da memória: usuários × itens × bytes por item.

## ideia.md

```md
# Compartilhou? Troque a coleção
- O campo de um singleton é **um só** para todas as corrotinas.
- Várias threads? **Troque a coleção**, não tranque tudo.
- `ConcurrentHashMap` recusa `null` como chave e como valor.
- Para percorrer uma `Collections.synchronizedList`, é preciso `synchronized(lista) { }`.
- Entre corrotinas, um `Mutex` protege um trecho: `mutex.withLock { }`.
```

```notes
2 = "HashMap, ArrayList e TreeMap não têm proteção: escritas simultâneas corrompem a estrutura caladas."
```

```panel
kind = "table"
title = "Compartilhou? Troque por"
header = ["Hoje", "Troque por"]
rows = [
  ["`HashMap`", "`ConcurrentHashMap`"],
  ["lista de ouvintes", "`CopyOnWriteArrayList`"],
  ["fila entre corrotinas", "um `Channel` com capacidade"],
  ["`TreeMap`", "`ConcurrentSkipListMap`"],
  ["cache com limite e validade", "Caffeine"],
]
```

## incidente-contagem.log

{{quiz:c4-incident-6}}

## eventos_recentes.kt

```kotlin
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.*

data class Evento(val usuario: Long, val n: Int)

val porUsuario = ConcurrentHashMap<Long, ArrayDeque<Evento>>()

fun registrar(id: Long, e: Evento) {
    val d = porUsuario.computeIfAbsent(id) { ArrayDeque() }
    synchronized(d) { // trava por usuário
        d.addFirst(e)
        if (d.size > 1_000) d.removeLast()
    }
}

fun main() = runBlocking {
    coroutineScope {
        repeat(10_000) { i ->
            launch(Dispatchers.Default) {
                val u = (i % 3).toLong()
                registrar(u, Evento(u, i))
            }
        }
    } // o escopo espera todas as filhas
    for ((u, d) in porUsuario) println("usuário $u: ${d.size}")
    println("deques: ${porUsuario.size}")
}
```

```output
usuário 0: 1000
usuário 1: 1000
usuário 2: 1000
deques: 3
```

```notes
9 = "Atômico: duas corrotinas não criam duas deques para o mesmo usuário."
10 = "A disputa é entre pedidos do mesmo usuário, não do serviço inteiro."
```

# Mais fundo: Big O contra a máquina

- Big O conta passos, não o preço de cada acesso: o ArrayList anda em memória contígua e a CPU busca adiantado; a LinkedList salta de nó em nó.
- Com o mesmo O(1), um HashSet grande fica mais lento que um pequeno: sai do cache. Medição séria é com JMH, não nanoTime num laço.
- Boxing custa: 50 milhões de int num int[] são ~200 MB; num List<Integer>, várias vezes mais e milhões de objetos para o GC.
- A árvore da gaveta só corta em O(log n) se a chave for Comparable, como String.

## ideia.md

```md
# O(1) não quer dizer tempo fixo
- A CPU lê a memória em **linhas de cache** de 64 bytes.
- Viu acesso em sequência? Busca as próximas antes (**prefetch**).
- **ArrayList**: array contíguo, o próximo já está no cache.
- **LinkedList**: cada nó em outro lugar; cada salto, uma falta de cache.
- **HashSet** que cresce: os mesmos passos, mas a tabela sai do cache.
- **Boxing**: o `int[]` guarda o valor, 4 bytes lado a lado. A `List<Integer>` guarda uma referência para um objeto `Integer`, com cabeçalho.
```

```notes
5 = "Uma falta de cache custa centenas de vezes um acerto."
6 = "Meça com JMH (Java Microbenchmark Harness, Arcabouço de Microbenchmark Java): aquece o JIT (Just-In-Time, Bem na Hora) e impede que ele apague código morto."
```

```panel
kind = "bars"
title = "Tempo por consulta, 20 mil e 80 mil itens"
caption = "Medido pelo programa da página, sem JMH. Os números mudam a cada execução; a forma não."
unit = "ns"
items = [
  { label = "ArrayList.get 20 mil", value = 32.0, color = "ok", text = "32,0 ns" },
  { label = "ArrayList.get 80 mil", value = 36.9, color = "ok", text = "36,9 ns" },
  { label = "HashSet 20 mil", value = 33.1, color = "acento", text = "33,1 ns" },
  { label = "HashSet 80 mil", value = 120.0, color = "acento", text = "120,0 ns" },
  { label = "TreeSet 20 mil", value = 197.0, color = "erro", text = "197,0 ns" },
  { label = "TreeSet 80 mil", value = 469.3, color = "erro", text = "469,3 ns" },
]
```

## incidente-benchmark.log

{{quiz:c5-incident-1}}

## Colisao.java

```java
import java.util.*;

public class Colisao {
    static long comps; // vezes que equals rodou

    // as duas com o mesmo hashCode: uma gaveta
    record Solta(int v) {
        public int hashCode() { return 7; }
        public boolean equals(Object o) {
            comps++;
            return o instanceof Solta s
                && s.v == v;
        }
    }

    record Ordenavel(int v)
            implements Comparable<Ordenavel> {
        public int hashCode() { return 7; }
        public boolean equals(Object o) {
            comps++;
            return o instanceof Ordenavel s
                && s.v == v;
        }
        public int compareTo(Ordenavel o) {
            return Integer.compare(v, o.v);
        }
    }

    public static void main(String[] a) {
        int n = 4_096;
        var solta = new HashSet<Solta>();
        var ord = new HashSet<Ordenavel>();
        for (int i = 0; i < n; i++) {
            solta.add(new Solta(i));
            ord.add(new Ordenavel(i));
        }
        comps = 0;
        solta.contains(new Solta(n - 1));
        System.out.println("sem compareTo: "
            + comps + " equals");
        comps = 0;
        ord.contains(new Ordenavel(n - 1));
        System.out.println("com compareTo: "
            + comps + " equals");
    }
}
```

```output
sem compareTo: 1298 equals
com compareTo: 23 equals
```

```notes
24 = "Por isso o Java 8 fez a árvore: String é Comparable, e colisões fabricadas em parâmetros de requisição custam O(log n)."
38 = "Sem compareTo, a árvore não sabe para que lado ir e procura nos dois."
```

```panel
kind = "list"
title = "Quando nem o HashMap é o melhor"
items = [
  "`EnumMap`, `EnumSet`: array e bits pela ordem do enum.",
  "`BitSet`: um bit por id possível, para ids densos.",
  "fastutil, Eclipse Collections: mapas de primitivos, sem boxing.",
]
```

# Mais fundo: Big O contra a máquina, em Rust {track=rust}

- Big O conta passos, não o preço de cada acesso: o Vec percorre memória contígua e a CPU antecipa; a LinkedList salta de nó em nó.
- Com o mesmo O(1), um HashSet grande é mais lento que um pequeno: sai do cache. Medição séria usa um arcabouço como o criterion, em build release.
- Não há boxing: 50 milhões de u32 num Vec<u32> são 200 MB, sem cabeçalho por valor. Um Vec<Box<u32>> paga uma alocação por item.
- A casa não tem árvore: um hash ruim custa O(n), enquanto um BTreeSet só precisa de Ord para ficar em O(log n).

## ideia.md

```md
# O(1) não quer dizer tempo fixo
- A CPU lê a memória em **linhas de cache** de 64 bytes.
- Viu acesso sequencial? Busca os próximos antes (**prefetch**).
- **Vec**: array contíguo, o próximo já está no cache.
- **LinkedList**: cada nó em um lugar; cada salto, um cache miss.
- Um **HashSet** que cresce: os mesmos passos, mas a tabela sai do cache.
- **Sem boxing**: o `Vec<u32>` guarda os 4 bytes lado a lado; um `Vec<Box<u32>>` guarda um ponteiro para cada um.
```

```notes
2 = "Um cache miss custa centenas de vezes um acerto."
7 = "Meça com o `criterion` em build release, e passe a entrada por `std::hint::black_box` para o otimizador não apagar o trabalho."
```

```panel
kind = "list"
title = "Quando nem o HashMap é o melhor"
items = [
  "Um array indexado por `enum as usize`: nenhum hash.",
  "Um `Vec<u64>` como bitset: um bit por id possível, para ids densos.",
  "`rustc-hash` ou `ahash`: hashers mais rápidos, quando as chaves não são escolhidas por um atacante.",
]
```

## incidente-benchmark.log

{{quiz:c5-incident-2}}

## colisao.rs

```rust
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};

thread_local! {
    static COMPS: Cell<u64> = const { Cell::new(0) };
}

fn contar() {
    COMPS.with(|c| c.set(c.get() + 1));
}

// todo valor tem hash 7: uma unica casa
#[derive(Eq)]
struct Solto(u32);

impl PartialEq for Solto {
    fn eq(&self, outro: &Self) -> bool {
        contar();
        self.0 == outro.0
    }
}

impl Hash for Solto {
    fn hash<H: Hasher>(&self, estado: &mut H) {
        7u32.hash(estado);
    }
}

#[derive(Eq, PartialEq)]
struct Ordenavel(u32);

impl Ord for Ordenavel {
    fn cmp(&self, outro: &Self) -> Ordering {
        contar();
        self.0.cmp(&outro.0)
    }
}

impl PartialOrd for Ordenavel {
    fn partial_cmp(&self, outro: &Self) -> Option<Ordering> {
        Some(self.cmp(outro))
    }
}

fn main() {
    for n in [1_024u32, 4_096] {
        let mut solto: HashSet<Solto, BuildHasherDefault<DefaultHasher>> =
            HashSet::default();
        let mut ordenado = BTreeSet::new();
        for i in 0..n {
            solto.insert(Solto(i));
            ordenado.insert(Ordenavel(i));
        }
        COMPS.with(|c| c.set(0));
        solto.contains(&Solto(n - 1));
        let hash = COMPS.with(|c| c.replace(0));
        ordenado.contains(&Ordenavel(n - 1));
        let arvore = COMPS.with(|c| c.get());
        println!("n={n} casa do hash: {hash} eq, arvore: {arvore} cmp");
    }
}
```

```output
n=1024 casa do hash: 1024 eq, arvore: 22 cmp
n=4096 casa do hash: 4096 eq, arvore: 34 cmp
```

```notes
27 = "Todas as chaves têm o mesmo hash, então a busca compara a casa inteira: sem árvore como a do Java 8."
59 = "A árvore só precisa de `Ord`: compara cerca de log n chaves, indo para a esquerda ou a direita."
```

# Mais fundo: Big O contra a máquina, em Python {track=python}

- Big O conta passos, não o preço de cada um: um passo que roda em bytecode Python custa muito mais que o mesmo passo dentro de um laço em C.
- Uma list guarda referências, de 8 bytes cada, para objetos em outro lugar da memória; o array guarda os valores crus lado a lado.
- Todo int é um objeto com cabeçalho: 28 bytes para um pequeno, fora a referência.
- Meça antes de trocar a estrutura, com timeit, em dados do tamanho real.

## ideia.md

```md
# O(1) não quer dizer tempo fixo
- A CPU lê a memória em **linhas de cache** de 64 bytes.
- Uma **list** guarda ponteiros lado a lado; cada objeto apontado pode estar em qualquer lugar.
- Um **array** do módulo `array` guarda os próprios números, contíguos.
- Um `dict` ou `set` grande sai do cache: mesmos passos, passos mais lentos.
- Funções embutidas como `sum` e o `in` percorrem em C, sem rodar bytecode por item.
```

```notes
3 = "O CPython mantém um objeto só para cada int de -5 a 256, então valores pequenos não se repetem."
```

```panel
kind = "table"
title = "Um milhão de ints"
caption = "Tamanhos impressos pelo programa da página, no CPython de 64 bits."
header = ["Contêiner", "Guarda", "Tamanho"]
rows = [
  ["list", "ponteiros e objetos int", "36 MB"],
  ["array('i')", "valores de 4 bytes", "4 MB"],
]
```

## incidente-benchmark.log

{{quiz:c5-incident-3}}

## memoria.py

```python
import sys
from array import array

n = 1_000_000
valores = range(1_000, 1_000 + n)

numeros = list(valores)
ponteiros = sys.getsizeof(numeros)
objetos = sum(sys.getsizeof(v) for v in numeros)
print(f"um int: {sys.getsizeof(1_000)} bytes")
print(f"list: {ponteiros // n} por ponteiro"
      f" + {objetos // n} por objeto")

compacto = array("i", valores)
print(f"array('i'): {compacto.itemsize} bytes por valor")
print(f"list: {(ponteiros + objetos) / 1e6:.0f} MB")
print(f"array: {sys.getsizeof(compacto) / 1e6:.0f} MB")
```

```output
um int: 28 bytes
list: 8 por ponteiro + 28 por objeto
array('i'): 4 bytes por valor
list: 36 MB
array: 4 MB
```

```notes
8 = "O `getsizeof` de uma list conta os ponteiros dela, não os objetos apontados."
14 = "`'i'` é um `int` C com sinal: um valor maior lança `OverflowError`."
```

```panel
kind = "list"
title = "Quando uma list de objetos é demais"
items = [
  "`array` ou `bytearray`: números crus, um tipo por contêiner.",
  "`__slots__`: objetos menores, sem um `__dict__` por instância.",
  "NumPy: números contíguos e operações no array inteiro, em C.",
]
```

# Mais fundo: Big O contra a máquina, em Go {track=go}

- Big O conta passos, não o preço de cada acesso: a slice é contígua e a CPU busca adiantado; o container/list pula de nó em nó.
- Com o mesmo O(1), um map grande é mais lento que um pequeno: não cabe no cache. Meça com testing.B.
- []T guarda os valores lado a lado; []*T guarda ponteiros, e cada valor é mais uma coisa para o GC.

## ideia.md

```md
# O(1) não quer dizer tempo fixo
- A CPU lê a memória em **linhas de cache** de 64 bytes.
- Viu um acesso em sequência? Ela busca as próximas antes (**prefetch**).
- **Slice**: array contíguo, o próximo item já está no cache.
- **container/list**: cada nó num lugar; cada salto pode ser um cache miss.
- Um **map** que cresce: os mesmos passos, mas a tabela não cabe no cache.
- `[]int` guarda os valores; `[]*int` guarda ponteiros para valores que ficam em outro lugar.
```

```notes
5 = "Um cache miss custa centenas de vezes um acerto."
```

```panel
kind = "list"
title = "Quando o map não é o melhor"
items = [
  "Uma slice indexada por um id pequeno e denso: sem hash.",
  "Um `[]uint64` usado como bitset: um bit por id.",
  "Uma slice ordenada com `slices.BinarySearch`, para dados que mudam pouco.",
]
```

## incidente-benchmark.log

{{quiz:c5-incident-4}}

## memoria.go

```go
package main

import (
	"fmt"
	"runtime/debug"
	"testing"
	"unsafe"
)

const n = 100_000

var (
	valores   []int
	ponteiros []*int
)

func main() {
	// sem coleta no meio da contagem
	debug.SetGCPercent(-1)

	a := testing.AllocsPerRun(5, func() {
		valores = make([]int, n)
		for i := range valores {
			valores[i] = i
		}
	})
	fmt.Println("[]int alocacoes:", a)

	b := testing.AllocsPerRun(5, func() {
		ponteiros = make([]*int, n)
		for i := range ponteiros {
			v := i
			ponteiros[i] = &v
		}
	})
	fmt.Println("[]*int alocacoes:", b)

	var x int
	fmt.Println("int:", unsafe.Sizeof(x), "bytes")
	fmt.Println("posicao *int:", unsafe.Sizeof(&x), "bytes, mais o int")
}
```

```output
[]int alocacoes: 1
[]*int alocacoes: 100001
int: 8 bytes
posicao *int: 8 bytes, mais o int
```

```notes
22 = "Uma única alocação guarda os 100.000 valores."
33 = "Cada `v` escapa para o heap: uma alocação por item, e mais um objeto para o GC seguir."
```

# Aprofundando: Big O contra a máquina, em JavaScript {track=js-ts}

- Big O conta passos, não o preço de cada acesso.
- Um typed array guarda números lado a lado; um array de objetos guarda referências para objetos espalhados.
- `new Float64Array(n)` fixa o tipo e o tamanho dele.
- Meça com dados do tamanho real antes de trocar a estrutura.

## ideia.md

```md
# O(1) não é tempo fixo
- A CPU lê a memória em **linhas de cache** de 64 bytes.
- Um **typed array** guarda os próprios valores, um após o outro.
- Um **array de objetos** guarda referências; cada objeto pode estar longe.
- Um `Map` ou `Set` grande sai do cache: mesmos passos, mais lentos.
```

```notes
2 = "Uma falha de cache custa centenas de vezes um acerto."
```

## incidente-benchmark.log

{{quiz:c5-incident-5}}

## memoria.ts

```typescript
const n = 1_000_000;

// um typed array guarda os próprios números, lado a lado
const duplos = new Float64Array(n);
const inteiros = new Int32Array(n);
console.log("Float64Array:", duplos.byteLength / n, "bytes por valor");
console.log("Int32Array:", inteiros.byteLength / n, "bytes por valor");

// o tipo do elemento é fixo: o que não cabe muda, sem erro
inteiros[0] = 2_147_483_647 + 1;
console.log("Int32Array guardou:", inteiros[0]);
const simples = new Float32Array([16_777_217]);
console.log("Float32Array guardou:", simples[0]);
```

```output
Float64Array: 8 bytes por valor
Int32Array: 4 bytes por valor
Int32Array guardou: -2147483648
Float32Array guardou: 16777216
```

```notes
10 = "Um além do maior inteiro de 32 bits vira o menor."
12 = "Um float de 32 bits tem 24 bits de precisão: o +1 se perde."
```

```panel
kind = "list"
title = "Quando um array de objetos pesa demais"
items = [
  "Um typed array por campo, para números.",
  "Um array indexado por um id pequeno e denso, em vez de `Map`.",
  "Array ordenado e busca binária, para dados que quase não mudam.",
]
```

# Mais fundo: Big O contra a máquina, em Kotlin {track=kotlin}

- Big O conta passos, não o preço de cada acesso: o ArrayList anda em memória contígua e a CPU adianta; a LinkedList pula de nó em nó.
- Com o mesmo O(1), um HashSet grande é mais lento que um pequeno: cai fora do cache. Medida séria usa JMH, não measureNanoTime num laço.
- Boxing custa: o IntArray guarda os valores lado a lado; a List<Int> guarda referências para objetos Integer.
- A árvore da gaveta só corta para O(log n) se a chave for Comparable, como String.

## ideia.md

```md
# O(1) não quer dizer tempo fixo
- A CPU lê a memória em **linhas de cache** de 64 bytes.
- Viu acesso em sequência? Ela busca as próximas antes (**prefetch**).
- **ArrayList**: array contíguo, o próximo já está no cache.
- **LinkedList**: cada nó num canto; cada passo, uma falta no cache.
- Um **HashSet** que cresce: os mesmos passos, mas a tabela cai fora do cache.
- **Boxing**: o `IntArray` guarda 4 bytes por valor; a `List<Int>` guarda referências a objetos.
- O `map` de uma lista monta uma lista nova inteira; a Sequence (`asSequence`) leva um elemento por vez.
```

```notes
5 = "Uma falta no cache custa centenas de vezes um acerto."
6 = "Meça com JMH (Java Microbenchmark Harness): ele aquece o JIT (Just-In-Time) e impede que apague código morto."
```

## incidente-benchmark.log

{{quiz:c5-incident-6}}

## colisao.kt

```kotlin
var comparacoes = 0L // quantas vezes equals rodou

// as duas com o mesmo hashCode: uma gaveta só
data class Solta(val v: Int) {
    override fun hashCode() = 7
    override fun equals(other: Any?): Boolean {
        comparacoes++
        return other is Solta && other.v == v
    }
}

data class Ordenavel(val v: Int) : Comparable<Ordenavel> {
    override fun hashCode() = 7
    override fun equals(other: Any?): Boolean {
        comparacoes++
        return other is Ordenavel && other.v == v
    }
    override fun compareTo(other: Ordenavel) = v.compareTo(other.v)
}

fun main() {
    val n = 4_096
    val soltas = HashSet<Solta>()
    val ordenadas = HashSet<Ordenavel>()
    for (i in 0 until n) {
        soltas.add(Solta(i))
        ordenadas.add(Ordenavel(i))
    }
    comparacoes = 0
    soltas.contains(Solta(n)) // uma chave que não está lá
    println("sem compareTo: $comparacoes equals")
    comparacoes = 0
    ordenadas.contains(Ordenavel(n))
    println("com compareTo: $comparacoes equals")
}
```

```output
sem compareTo: 4097 equals
com compareTo: 23 equals
```

```notes
5 = "É por isso que a JVM monta a árvore: String é Comparable, então colisões fabricadas custam O(log n)."
19 = "Sem compareTo, a árvore não sabe para que lado ir e procura nos dois."
```

```panel
kind = "list"
title = "Quando nem o HashMap é o melhor"
items = [
  "`EnumMap`, `EnumSet`: array e bits pela ordem do enum.",
  "`BitSet`: um bit por id possível, para ids densos.",
  "`IntArray` indexado por um id denso: sem hash, sem boxing.",
]
```
