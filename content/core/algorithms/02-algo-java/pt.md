+++
title = "Java: tipos e estruturas"
npc = "Tomás, o Bibliotecário dos Tipos"
hello = [
  "Toda ideia tem prateleira aqui, com etiqueta e tudo.",
  "Me diga o problema que eu digo a prateleira: fila, pilha, tabela hash. Cada uma tem a sua.",
]
after = "Esqueceu um tipo? Volte à minha prateleira. Eu não confundo o mesmo objeto com o mesmo conteúdo."

[techniques.string-equals]
name = "Texto pelo conteúdo"
desc = "Texto se compara pelo conteúdo, não por ser o mesmo objeto: saiba o que o operador da linguagem compara (em Java, equals, não ==)."

[techniques.arraydeque-queue]
name = "Pontas da fila e da pilha"
desc = "Na fila, entra por uma ponta e sai pela outra; na pilha, entra e sai pela mesma (em Java, ArrayDeque: addLast e pollFirst na fila, push e pop na pilha)."

[techniques.list-of-integer]
name = "O que a coleção guarda"
desc = "Saiba se a coleção guarda o próprio número ou um objeto (em Java, só objetos: List<Integer>, nunca List<int>, e o int é embrulhado sozinho)."

[track_titles]
rust = "Rust para algoritmos"
python = "Python para algoritmos"
go = "Go para algoritmos"
js-ts = "JavaScript/TypeScript para algoritmos"
kotlin = "Kotlin para algoritmos"
c-cpp = "C++ para algoritmos"
php = "PHP para algoritmos"
+++

# Cada ideia tem uma classe

- O algoritmo dá a ideia e o Java dá a classe: tabela hash é HashMap, conjunto é HashSet, fila e pilha são ArrayDeque, menor primeiro é PriorityQueue.
- Na dúvida, ArrayList, HashMap e ArrayDeque. LinkedList, Stack e Hashtable existem por motivo histórico.
- Declaro a interface à esquerda e a classe à direita: troco a implementação mudando uma palavra, e o service devolve List.
- Coleção só guarda objeto: List<Integer>, nunca List<int>. O Java embrulha e desembrulha o int sozinho.
- Fila é addLast + pollFirst; pilha é push + pop, e o push põe na frente. Não misturo os dois na mesma estrutura.

## ideia.md

```md
# Cada ideia tem uma classe
- O algoritmo dá a ideia; o Java já traz a classe pronta.
- **Na dúvida:** `ArrayList`, `HashMap` e `ArrayDeque`. `LinkedList`, `Stack` e `Hashtable` são históricas.
- **Interface à esquerda:** `List<Pedido> x = new ArrayList<>();`. Trocar a classe é mudar uma palavra.
- O service devolve `List`, não `ArrayList`: quem chama não depende da implementação.
- `<Integer>` é a etiqueta da caixa. Coleção só guarda objeto: `List<Integer>`, nunca `List<int>`.
```

```notes
3 = "A documentação da `Stack` recomenda `ArrayDeque` no lugar dela."
```

```panel
kind = "table"
title = "Ideia → Java"
header = ["Ideia", "Classe"]
rows = [
  ["array", "`int[]`"],
  ["array que cresce", "`ArrayList`"],
  ["tabela hash", "`HashMap`"],
  ["conjunto", "`HashSet`"],
  ["fila", "`ArrayDeque`: `addLast` / `pollFirst`"],
  ["pilha", "`ArrayDeque`: `push` / `pop`"],
  ["fila de prioridade", "`PriorityQueue`: sai o menor"],
  ["grafo", "`Map<String, List<String>>`"],
]
```

## Tipos.java

```java
import java.util.*;

public class Tipos {
    public static void main(String[] args) {
        // fila: entra no fim, sai da frente
        Deque<String> fila = new ArrayDeque<>();
        fila.addLast("Alice");
        fila.addLast("Bob");
        System.out.println("fila sai: "
            + fila.pollFirst());

        // pilha: push e pop na mesma ponta
        Deque<String> pilha = new ArrayDeque<>();
        pilha.push("prato 1");
        pilha.push("prato 2");
        System.out.println("pilha sai: "
            + pilha.pop());

        // tabela hash: nome -> preço
        Map<String, Double> precos = new HashMap<>();
        precos.put("maçã", 0.67);
        System.out.println("ovo: "
            + precos.getOrDefault("ovo", 0.0));

        // coleção guarda objeto: Integer
        List<Integer> notas = new ArrayList<>();
        notas.add(42);
        int primeiro = notas.get(0);
        System.out.println("nota: " + primeiro);
    }
}
```

```output
fila sai: Alice
pilha sai: prato 2
ovo: 0.0
nota: 42
```

```notes
15 = "`push` põe na frente, igual a `addFirst`."
23 = "Chave ausente: devolve o padrão em vez de null."
27 = "Autoboxing: o `int` vira `Integer` sozinho."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Cada ideia tem um tipo {track=rust}

- O algoritmo dá a ideia e o Rust dá o tipo: tabela hash é HashMap, conjunto é HashSet, array que cresce é Vec, fila é VecDeque, menor primeiro é BinaryHeap com Reverse.
- Na dúvida, Vec, HashMap e VecDeque. LinkedList existe, mas quase nada precisa dela.
- Um int é guardado como está: um Vec<i32> guarda os próprios números, sem caixa e sem embrulho.
- Fila é push_back + pop_front; pilha é push + pop num Vec. Não uso um Vec como fila.
- A chave de um HashMap ou HashSet precisa ser Hash + Eq, e um BinaryHeap precisa de Ord: um f64 não é nenhum dos três.

## ideia.md

```md
# Cada ideia tem um tipo
- O algoritmo dá a ideia; a `std` já traz o tipo pronto.
- **Na dúvida:** `Vec`, `HashMap` e `VecDeque`. `LinkedList` existe, mas quase nada precisa dela.
- **Slice na assinatura:** `fn total(xs: &[i32])` aceita um `Vec` ou um array: quem chama não depende do contêiner.
- Um `i32` entra no `Vec<i32>` como está: sem caixa, sem embrulho, sem `null`.
- `BinaryHeap` tira o **maior**. Para o menor, empurre `Reverse(n)`.
- Chaves de `HashMap` e `HashSet` pedem `Hash` + `Eq`; `BinaryHeap` pede `Ord`. Um `f64` não tem nenhum deles: `NaN != NaN`.
```

```notes
3 = "`LinkedList` é uma lista duplamente encadeada; os cursores que inserem no meio dela ainda são instáveis."
```

```panel
kind = "table"
title = "Ideia → Rust"
header = ["Ideia", "Tipo"]
rows = [
  ["array", "`[i32; 3]`"],
  ["array que cresce", "`Vec`"],
  ["tabela hash", "`HashMap`"],
  ["conjunto", "`HashSet`"],
  ["fila", "`VecDeque`: `push_back` / `pop_front`"],
  ["pilha", "`Vec`: `push` / `pop`"],
  ["fila de prioridade", "`BinaryHeap` + `Reverse`: sai o menor"],
  ["grafo", "`HashMap<String, Vec<String>>`"],
]
```

## tipos.rs

```rust
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

fn main() {
    // fila: entra no fim, sai da frente
    let mut fila = VecDeque::new();
    fila.push_back("Alice");
    fila.push_back("Bob");
    println!("fila sai: {:?}", fila.pop_front());

    // pilha: push e pop na mesma ponta de um Vec
    let mut pilha = Vec::new();
    pilha.push("prato 1");
    pilha.push("prato 2");
    println!("pilha sai: {:?}", pilha.pop());

    // menor primeiro: Reverse vira o max-heap do avesso
    let mut heap = BinaryHeap::new();
    for n in [5, 1, 3] {
        heap.push(Reverse(n));
    }
    println!("menor: {:?}", heap.pop().map(|r| r.0));

    // tabela hash: nome -> preco
    let mut precos: HashMap<&str, f64> = HashMap::new();
    precos.insert("maca", 0.67);
    println!("ovo: {}", precos.get("ovo").copied().unwrap_or(0.0));

    // um int e guardado como esta: sem caixa, sem embrulho
    let mut notas: Vec<i32> = Vec::new();
    notas.push(42);
    let primeiro = notas[0];
    println!("nota: {primeiro}");
}
```

```output
fila sai: Some("Alice")
pilha sai: Some("prato 2")
menor: Some(1)
ovo: 0
nota: 42
```

```notes
13 = "`push` põe no fim e `pop` tira do fim: o último a entrar é o primeiro a sair."
20 = "`Reverse` inverte a ordem: o maior `Reverse` guarda o menor `n`."
27 = "Chave ausente é `None`, nunca null; aqui vira um padrão."
31 = "O próprio `i32` entra: sem autoboxing, sem `Integer`."
```

## armadilha.rs

{{quiz:c1-trap-2}}

# Cada ideia tem um tipo {track=python}

- O algoritmo dá a ideia e o Python dá o tipo: tabela hash é dict, conjunto é set, array que cresce é list, fila é deque, menor primeiro é uma list cuidada pelo heapq.
- Na dúvida, list, dict e deque.
- Tudo é objeto: a list guarda referências, então um int entra como é, sem embrulho.
- Fila é append + popleft num deque; pilha é append + pop numa list. Nunca uso list como fila.
- Chave de dict ou item de set precisa ser hashable: tupla serve, list não.

## ideia.md

```md
# Cada ideia tem um tipo
- O algoritmo dá a ideia; os tipos embutidos e a biblioteca padrão já trazem o tipo.
- **Na dúvida:** `list`, `dict` e `deque`. Para menor primeiro, uma `list` cuidada pelo `heapq`.
- **Ler sem falhar:** `d.get(k, padrão)`. `d.setdefault(k, valor)` também guarda o valor quando a chave falta.
- `deque` é fila: `append` à direita, `popleft` à esquerda.
- A `list` é pilha: `append` e `pop` no fim.
- Chaves de `dict` e itens de `set` precisam ser **hashable**: `str`, `int` e `tuple` servem; uma `list` dá TypeError.
```

```notes
3 = "O heapq trabalha numa list comum: heappush e heappop mantêm o menor na posição 0."
```

```panel
kind = "table"
title = "Ideia → Python"
header = ["Ideia", "Tipo"]
rows = [
  ["array", "`list`"],
  ["tabela hash", "`dict`"],
  ["conjunto", "`set`"],
  ["fila", "`deque`: `append` / `popleft`"],
  ["pilha", "`list`: `append` / `pop`"],
  ["fila de prioridade", "`heapq`: sai o menor"],
  ["grafo", "`dict[str, list[str]]`"],
]
```

## tipos.py

```python
import heapq
from collections import deque

# fila: entra pela direita, sai pela esquerda
fila = deque()
fila.append("Alice")
fila.append("Bob")
print("fila sai:", fila.popleft())

# pilha: append e pop na mesma ponta de uma list
pilha = []
pilha.append("prato 1")
pilha.append("prato 2")
print("pilha sai:", pilha.pop())

# menor primeiro: heapq mantém o menor na posição 0
heap = []
for n in (5, 1, 3):
    heapq.heappush(heap, n)
print("menor:", heapq.heappop(heap))

# dict: nome -> preço
precos = {"maçã": 0.67}
print("ovo:", precos.get("ovo", 0.0))

# um int entra como é: tudo já é objeto
notas = [42]
print("nota:", notas[0])
```

```output
fila sai: Alice
pilha sai: prato 2
menor: 1
ovo: 0.0
nota: 42
```

```notes
14 = "`pop` tira o último que entrou: pilha."
19 = "A própria list é o heap: só a posição 0 é garantidamente a menor."
24 = "Chave ausente devolve o padrão, e não KeyError."
27 = "O int já é um objeto: não há embrulho para escrever."
```

## armadilha.py

{{quiz:c1-trap-3}}

# Cada ideia tem um tipo {track=go}

- O algoritmo dá a ideia e o Go dá o tipo: tabela hash é map, conjunto é map[T]struct{}, array que cresce é slice, o menor primeiro é container/heap.
- Na dúvida, slice e map. container/list é uma lista encadeada que quase nunca é necessária.
- Um slice de int guarda os próprios números, sem caixa e sem embrulho.
- Fila é append + q[1:]; pilha é append + s[:len(s)-1].
- Chave de map precisa ser comparável: struct de strings serve, slice não compila.

## ideia.md

```md
# Cada ideia tem um tipo
- O algoritmo dá a ideia; a linguagem e a biblioteca padrão dão o tipo.
- **Na dúvida:** slice e `map`. `container/list` é lista encadeada, raramente necessária.
- **Conjunto** é `map[T]struct{}`: a struct vazia não ocupa espaço. `map[T]bool` é mais fácil de ler.
- `v, ok := m[k]` separa chave ausente de um zero guardado.
- `container/heap` opera sobre o seu tipo com `Len`, `Less`, `Swap`, `Push` e `Pop`; o `Less` decide quem sai primeiro.
- Chave de `map` precisa ser comparável: slice, map ou função como chave não compila.
```

```panel
kind = "table"
title = "Ideia → Go"
header = ["Ideia", "Tipo"]
rows = [
  ["array", "`[3]int`"],
  ["array que cresce", "slice: `[]int`"],
  ["tabela hash", "`map[K]V`"],
  ["conjunto", "`map[T]struct{}`"],
  ["fila", "slice: `append` / `q[1:]`"],
  ["pilha", "slice: `append` / `s[:len(s)-1]`"],
  ["fila de prioridade", "`container/heap`"],
  ["grafo", "`map[string][]string`"],
]
```

## tipos.go

```go
package main

import (
	"container/heap"
	"fmt"
)

// minHeap diz ao container/heap como ordenar os ints
type minHeap []int

func (h minHeap) Len() int           { return len(h) }
func (h minHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h minHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *minHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *minHeap) Pop() any {
	antigo := *h
	ultimo := antigo[len(antigo)-1]
	*h = antigo[:len(antigo)-1]
	return ultimo
}

func main() {
	// fila: entra no fim, sai pela frente
	fila := []string{"Alice", "Bob"}
	fmt.Println("fila sai:", fila[0])
	fila = fila[1:]

	// pilha: entra e sai pelo fim
	pilha := []string{"prato 1", "prato 2"}
	fmt.Println("pilha sai:", pilha[len(pilha)-1])
	pilha = pilha[:len(pilha)-1]

	// menor primeiro: um heap sobre um slice
	h := &minHeap{}
	for _, n := range []int{5, 1, 3} {
		heap.Push(h, n)
	}
	fmt.Println("menor:", heap.Pop(h))

	// tabela hash: nome -> preço
	precos := map[string]float64{"maçã": 0.67}
	preco, ok := precos["ovo"]
	fmt.Println("ovo:", preco, ok)

	// um slice de int guarda os próprios números
	notas := []int{42}
	fmt.Println("nota:", notas[0])
	fmt.Println("sobrou:", fila, pilha)
}
```

```output
fila sai: Alice
pilha sai: prato 2
menor: 1
ovo: 0 false
nota: 42
sobrou: [Bob] [prato 1]
```

```notes
26 = "Fatiar a partir do 1 deixa o primeiro de fora, sem empurrar ninguém."
36 = "`heap.Push` acrescenta e depois sobe o item até o lugar dele."
42 = "Chave ausente devolve o valor zero, e o ok avisa que não estava lá."
```

## armadilha.go

{{quiz:c1-trap-4}}

# Cada ideia tem uma estrutura {track=js-ts}

- O algoritmo dá a ideia e o JavaScript dá a estrutura: tabela hash é Map, conjunto é Set, lista, fila ou pilha é Array.
- Na dúvida, Array, Map e Set. Não há heap nem deque prontos.
- Pilha é push + pop. Fila é push no fim e um índice de início para ler.
- Map.get com chave ausente dá undefined: eu dou um padrão com ??.
- sort sem comparador ordena como texto, mesmo com números.

## ideia.md

```md
# Cada ideia tem uma estrutura
- O algoritmo dá a ideia; a linguagem traz `Array`, `Map` e `Set`.
- **Pilha:** `push` e `pop`, os dois no fim.
- **Fila:** `push` no fim, leitura com um índice de início. `shift` desloca todos os itens que sobram.
- **Map:** `set`, `get`, `has`, `size`. Colchetes num Map criam propriedades comuns, não entradas.
- **Sem heap, sem deque:** ordene quando precisar da ordem, ou escreva o seu.
- `sort` compara como texto, a não ser que você passe `(a, b) => a - b`. `slice` copia um pedaço do array.
```

```notes
3 = "`push`, `pop` e o índice de início nunca deslocam os itens que já estão lá."
4 = "Pelas regras da linguagem o `shift` renumera o resto: não conte com ele barato."
```

```panel
kind = "table"
title = "Ideia → JavaScript"
header = ["Ideia", "Estrutura"]
rows = [
  ["array que cresce", "`Array`"],
  ["tabela hash", "`Map`"],
  ["conjunto", "`Set`"],
  ["pilha", "`Array`: `push` / `pop`"],
  ["fila", "`Array` + índice de início"],
  ["fila de prioridade", "não vem pronta: ordene ou escreva um heap"],
  ["grafo", "`Map<string, string[]>`"],
]
```

## tipos.ts

```typescript
// fila: um array e um índice de início, nada se desloca
const fila = ["Alice", "Bob"];
let inicio = 0;
console.log("saiu da fila:", fila[inicio++]);

// pilha: push e pop na mesma ponta
const pilha: string[] = [];
pilha.push("prato 1");
pilha.push("prato 2");
console.log("saiu da pilha:", pilha.pop());

// tabela hash: nome -> preço
const precos = new Map([["maca", 0.67]]);
console.log("ovo:", precos.get("ovo") ?? 0);

// conjunto: item repetido entra uma vez
console.log("cores:", new Set(["azul", "rosa", "azul"]).size);

// sem heap pronto: ordene, com um comparador
const tempos = [10, 5, 1];
console.log("sort padrão:", tempos.toSorted().join(" "));
console.log("por número:", tempos.toSorted((a, b) => a - b).join(" "));
```

```output
saiu da fila: Alice
saiu da pilha: prato 2
ovo: 0
cores: 2
sort padrão: 1 10 5
por número: 1 5 10
```

```notes
4 = "O índice anda; nada no array se move."
14 = "Chave ausente dá `undefined`, e `??` o troca por um padrão."
21 = "`toSorted` devolve uma cópia ordenada; sem comparador, 10 vem antes de 5."
```

## armadilha.ts

{{quiz:c1-trap-5}}

# Cada ideia tem um tipo {track=kotlin}

- O algoritmo dá a ideia e o Kotlin dá o tipo: tabela hash é mutableMapOf, conjunto é mutableSetOf, array que cresce é mutableListOf, fila e pilha são ArrayDeque, menor primeiro é a PriorityQueue da JVM.
- Na JVM, mutableListOf dá um java.util.ArrayList; mutableMapOf e mutableSetOf dão LinkedHashMap e LinkedHashSet, que guardam a ordem de inserção.
- Na dúvida: lista mutável, mapa mutável e ArrayDeque.
- List, Set e Map são tipos que só leem; MutableList, MutableSet e MutableMap podem mudar. O que sai do service é o tipo de leitura.
- Fila é addLast + removeFirst; pilha é addLast + removeLast. IntArray é o int[] da JVM; uma List<Int> guarda objetos Integer.

## ideia.md

```md
# Cada ideia tem um tipo
- O algoritmo dá a ideia; a stdlib e a JVM já trazem o tipo.
- **Na dúvida:** `mutableListOf`, `mutableMapOf` e `ArrayDeque`.
- **Tipo de leitura para fora:** `fun total(xs: List<Int>)` aceita qualquer lista, e a função não acrescenta nada por `xs`.
- `IntArray` é `int[]`, sem embrulho. `List<Int>` guarda objetos `Integer`.
- `java.util.PriorityQueue` entrega o **menor** primeiro.
```

```notes
5 = "`List` não promete que ninguém muda a lista: quem a guarda como `MutableList` ainda pode."
```

```panel
kind = "table"
title = "Ideia → Kotlin"
header = ["Ideia", "Tipo"]
rows = [
  ["array", "`IntArray`, `Array<T>`"],
  ["array que cresce", "`mutableListOf` (`ArrayList`)"],
  ["tabela hash", "`mutableMapOf` (`LinkedHashMap`)"],
  ["conjunto", "`mutableSetOf` (`LinkedHashSet`)"],
  ["fila", "`ArrayDeque`: `addLast` / `removeFirst`"],
  ["pilha", "`ArrayDeque`: `addLast` / `removeLast`"],
  ["fila de prioridade", "`PriorityQueue`: sai o menor"],
  ["grafo", "`Map<String, List<String>>`"],
]
```

## tipos.kt

```kotlin
import java.util.PriorityQueue

fun main() {
    // fila: entra no fim, sai da frente
    val fila = ArrayDeque<String>()
    fila.addLast("Alice")
    fila.addLast("Bob")
    println("fila sai: ${fila.removeFirst()}")

    // pilha: entra e sai pela mesma ponta
    val pilha = ArrayDeque<String>()
    pilha.addLast("prato 1")
    pilha.addLast("prato 2")
    println("pilha sai: ${pilha.removeLast()}")

    // menor primeiro
    val pendentes = PriorityQueue<Int>()
    pendentes.add(5)
    pendentes.add(1)
    println("menor: ${pendentes.poll()}")

    // tabela hash: nome -> preço
    val precos = mutableMapOf("maçã" to 0.67)
    println("ovo: ${precos["ovo"] ?: 0.0}")

    // o tipo diz que pode mudar
    val notas: MutableList<Int> = mutableListOf()
    notas.add(42)
    println("nota: ${notas[0]}")
}
```

```output
fila sai: Alice
pilha sai: prato 2
menor: 1
ovo: 0.0
nota: 42
```

```notes
20 = "`poll` tira o menor; `peek` só olha."
24 = "Chave ausente: `[]` dá null, e `?:` entrega o padrão."
```

## armadilha.kt

{{quiz:c1-trap-6}}

# Cada ideia tem um tipo {track=c-cpp}

- O algoritmo dá a ideia e a std já tem o tipo: `std::unordered_map`, `std::unordered_set`, `std::vector`, `std::deque` e `std::priority_queue`.
- Na dúvida: `vector` para sequência, `unordered_map` para busca por chave, `deque` para fila.
- O container guarda valores: `push_back` copia (ou move) o objeto para dentro.
- `std::span<const int>` recebe vector ou array sem copiar os itens.
- `pop` e `pop_front` não devolvem nada: leio `top()` ou `front()` antes de tirar.
- A `priority_queue` entrega o maior primeiro; com `std::greater<>`, o menor.

## ideia.md

```md
# Da ideia ao tipo
- Busca por chave: `std::unordered_map`.
- "Já vi isso?": `std::unordered_set`.
- Sequência que cresce: `std::vector`.
- Fila: `std::deque`. O `std::queue` embrulha um deque e só mostra entrada e saída.
- Pilha: um `std::vector` com `push_back` e `pop_back`.
- "Sempre o próximo mais urgente": `std::priority_queue`.
- Para só ler uma lista, o parâmetro é `std::span<const int>`.
```

```panel
kind = "table"
title = "Ideia → C++"
header = ["Ideia", "Tipo"]
rows = [
  ["array", "`std::array<int, 3>`"],
  ["array que cresce", "`std::vector`"],
  ["tabela hash", "`std::unordered_map`"],
  ["conjunto", "`std::unordered_set`"],
  ["fila", "`std::deque`: `push_back` / `pop_front`"],
  ["pilha", "`std::vector`: `push_back` / `pop_back`"],
  ["fila de prioridade", "`std::priority_queue` + `std::greater<>`: sai o menor"],
  ["grafo", "`unordered_map<string, vector<string>>`"],
]
```

## tipos.cpp

```cpp
#include <deque>
#include <functional>
#include <print>
#include <queue>
#include <string>
#include <unordered_map>
#include <vector>

int main() {
    // fila: entra no fim, sai da frente
    std::deque<std::string> fila;
    fila.push_back("Alice");
    fila.push_back("Bob");
    std::println("fila sai: {}", fila.front());
    fila.pop_front();

    // pilha: entra e sai no fim de um vector
    std::vector<std::string> pilha;
    pilha.push_back("prato 1");
    pilha.push_back("prato 2");
    std::println("pilha sai: {}", pilha.back());
    pilha.pop_back();

    // menor primeiro: greater<> inverte a priority_queue
    std::priority_queue<int, std::vector<int>, std::greater<>> heap;
    for (int n : {5, 1, 3}) {
        heap.push(n);
    }
    std::println("menor: {}", heap.top());

    // tabela hash: nome -> preco
    std::unordered_map<std::string, double> precos;
    precos["maca"] = 0.67;
    std::println("tem ovo: {}", precos.contains("ovo"));

    // o vector guarda uma copia do valor
    std::string nome = "Ana";
    std::vector<std::string> nomes{nome};
    nome = "Bia";
    std::println("no vector: {}", nomes[0]);
}
```

```output
fila sai: Alice
pilha sai: prato 2
menor: 1
tem ovo: false
no vector: Ana
```

```notes
25 = "Sem o `greater<>`, o topo seria o maior."
38 = "O vector copia o texto: mudar `nome` depois não muda o item."
```

## armadilha.cpp

{{quiz:c1-trap-7}}

# Toda ideia tem uma estrutura {track=php}

- O algoritmo dá a ideia e o PHP já traz a estrutura: o array é um hash map ordenado, SplQueue é uma fila, SplMinHeap entrega o menor primeiro.
- Fila é enqueue + dequeue; pilha é $a[] = e array_pop, a mesma ponta.
- Uma chave que falta dá um aviso e null: ?? dá um valor padrão no lugar.
- Um array guarda qualquer valor, mas as chaves são só int ou string: '7' é guardado como o int 7.
- O PHP não tem tipo conjunto na linguagem: uso os valores como chaves e pergunto com isset.

## ideia.md

```md
# Toda ideia tem uma estrutura
- **Array:** lista e hash map em um só, com as chaves na ordem de inserção.
- **Busca por chave:** `$preco['maca']`, O(1) em média. "Já vi isso?": `isset($vistos[$id])`.
- **Fila:** `SplQueue`: `enqueue` no fim, `dequeue` no começo.
- **Pilha:** um array comum: `$a[] = $x` e `array_pop($a)`.
- **Menor primeiro:** `SplMinHeap`: `insert`, depois `extract`.
- **Chaves** são int ou string. Um array como chave lança um `TypeError`.
```

```notes
6 = "`SplMaxHeap` entrega o maior primeiro."
```

```panel
kind = "table"
title = "Ideia → PHP"
header = ["Ideia", "Estrutura"]
rows = [
  ["lista que cresce", "array (chaves 0, 1, 2…)"],
  ["hash map", "array com chaves"],
  ["conjunto", "chaves de array + `isset`"],
  ["fila", "`SplQueue`: `enqueue` / `dequeue`"],
  ["pilha", "array: `[]` / `array_pop`"],
  ["fila de prioridade", "`SplMinHeap` / `SplMaxHeap`"],
  ["grafo", "array de arrays"],
]
```

## colecoes.php

```php
<?php
declare(strict_types=1);

// fila: entra por uma ponta, sai pela outra
$fila = new SplQueue();
$fila->enqueue('Ana');
$fila->enqueue('Bia');
echo "fila: ", $fila->dequeue(), "\n";

// pilha: entra e sai pela mesma ponta
$pilha = ['rascunho', 'revisão'];
$pilha[] = 'publicar';
echo "pilha: ", array_pop($pilha), "\n";

// hash map: ?? dá 0 para uma chave que falta
$estoque = [];
foreach (['caneca', 'caneta', 'caneca'] as $sku) {
    $estoque[$sku] = ($estoque[$sku] ?? 0) + 1;
}
echo "caneca: ", $estoque['caneca'], "\n";

// o menor sai primeiro
$prazos = new SplMinHeap();
foreach ([30, 5, 12] as $minutos) {
    $prazos->insert($minutos);
}
echo "próximo prazo: ", $prazos->extract(), "\n";

// uma chave como '7' é guardada como o int 7
$lugares = ['7' => 'Ana'];
echo "chave: ", gettype(array_key_first($lugares)), "\n";
```

```output
fila: Ana
pilha: publicar
caneca: 2
próximo prazo: 5
chave: integer
```

```notes
5 = "`SplQueue` é uma lista ligada: as duas pontas são O(1)."
18 = "Uma chave que ainda não existe conta como 0, sem aviso."
31 = "`array_key_first` devolve a primeira chave: aqui um int, não o texto escrito."
```

## armadilha.php

{{quiz:c1-trap-8}}

# Mesmo objeto ou mesmo valor

- Num objeto, == pergunta "é o mesmo objeto?" e equals pergunta "tem o mesmo valor?". Só num primitivo o == compara valor.
- Uma String que vem de fora (request, Scanner, banco) é um objeto novo: == dá false com o mesmo texto.
- Integer e Long têm cache de -128 a 127: o == passa com id 42 no teste e quebra com 128 em produção. Uso equals ou Objects.equals.
- Um record ganha equals e hashCode por valor e serve de chave. Uma class sem eles entra duplicada no HashSet.

## ideia.md

```md
# Mesmo objeto ou mesmo valor
- Num objeto, `==` pergunta **"é o mesmo objeto?"**. `equals` pergunta **"tem o mesmo valor?"**.
- Só num primitivo (`int`, `long`) o `==` compara valor.
- String que vem de fora (request, Scanner, banco) é objeto novo: `==` dá false com o mesmo texto.
- `Integer` e `Long` têm cache de -128 a 127: o `==` passa no teste e quebra com id 128.
- `record` ganha `equals` e `hashCode` por valor: serve de chave em `HashMap` e `HashSet`.
```

```notes
4 = "Literais iguais podem dar true por acaso, e isso esconde o bug nos testes."
5 = "Cache do `Integer.valueOf`; o autoboxing passa por ele. Fora da faixa, cada valor vira um objeto novo."
```

```panel
kind = "table"
title = "O que o == compara"
caption = "`Objects.equals(a, b)` também aceita null."
header = ["Tipo", "==", "Use"]
rows = [
  ["`int`, `long`", "valor", "`==`"],
  ["`String`", "objeto", "`equals`"],
  ["`Integer`, `Long`", "objeto (cache até 127)", "`equals` ou `Objects.equals`"],
  ["`record`", "objeto", "`equals` vem pronto"],
  ["class sem `equals`", "objeto", "só identidade"],
]
```

## Igualdade.java

```java
import java.util.*;

public class Igualdade {
    record Item(String sku) {}

    static class ItemVelho {
        String sku;
        ItemVelho(String sku) { this.sku = sku; }
    }

    public static void main(String[] args) {
        Integer a = 127, b = 127;
        System.out.println("127 == 127: " + (a == b));
        Integer c = 128, d = 128;
        System.out.println("128 == 128: " + (c == d));
        System.out.println("equals: " + c.equals(d));
        Long id = 128L, dono = 128L;
        System.out.println("Objects.equals: "
            + Objects.equals(id, dono));

        Set<Item> novos = new HashSet<>();
        novos.add(new Item("A1"));
        novos.add(new Item("A1"));
        System.out.println("record: " + novos.size());

        Set<ItemVelho> velhos = new HashSet<>();
        velhos.add(new ItemVelho("A1"));
        velhos.add(new ItemVelho("A1"));
        System.out.println("class: " + velhos.size());
    }
}
```

```output
127 == 127: true
128 == 128: false
equals: true
Objects.equals: true
record: 1
class: 2
```

```notes
15 = "Dois objetos: o cache só vai até 127."
26 = "Sem `equals` e `hashCode`, o `HashSet` compara endereço."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-dono.log

{{quiz:c2-incident-1}}

# Mesmo valor ou mesma identidade {track=rust}

- Em Rust, == é igualdade de valor: ele chama PartialEq. Identidade é outra pergunta: std::ptr::eq ou Rc::ptr_eq.
- Uma String e um &str com o mesmo texto são iguais. Não há cache de Integer: 128 == 128 é sempre true.
- derive(PartialEq, Eq, Hash) deixa uma struct comparável por valor e usável como chave. Sem Hash, o HashSet não compila.
- Um f64 só tem PartialEq: NaN != NaN, sem Eq nem Hash.

## ideia.md

```md
# Mesmo valor ou mesma identidade
- `==` chama `PartialEq` e compara **valores**: `String` com `String`, `String` com `&str`, `i32` com `i32`.
- **Identidade** é outra pergunta: `std::ptr::eq(&a, &b)` ou `Rc::ptr_eq`.
- Sem cache de `Integer`: `128 == 128` é sempre `true`.
- `#[derive(PartialEq, Eq, Hash)]` dá a uma struct igualdade por valor e a torna chave. Sem `Hash`, o compilador recusa o `HashSet`.
- `f64` é só `PartialEq`: `NaN != NaN`, então nada de `Eq` nem de `Hash`. E `0.0 == -0.0`, embora o `to_bits` deles difira.
```

```notes
6 = "Uma chave vinda de um `f64` passa por centavos inteiros."
```

```panel
kind = "table"
title = "O que o == compara"
header = ["Tipo", "==", "Identidade"]
rows = [
  ["`i32`, `u64`", "valor", "nenhuma"],
  ["`String`, `&str`", "conteúdo", "`ptr::eq`"],
  ["`Rc<T>`", "o valor de dentro", "`Rc::ptr_eq`"],
  ["struct com `derive(PartialEq)`", "campo a campo", "`ptr::eq`"],
  ["`f64`", "valor, `NaN` nunca é igual", "nenhuma"],
]
```

## igualdade.rs

```rust
use std::collections::HashSet;
use std::rc::Rc;

#[derive(PartialEq, Eq, Hash)]
struct Item {
    sku: String,
}

fn main() {
    let a = String::from("Maggie");
    let b = String::from("Maggie");
    println!("String == String: {}", a == b);
    println!("String == &str: {}", a == "Maggie");
    println!("mesmo endereco: {}", std::ptr::eq(&a, &b));

    let (c, d) = (128, 128);
    println!("128 == 128: {}", c == d);

    let x = Rc::new(Item { sku: "A1".to_string() });
    let y = Rc::clone(&x);
    let z = Rc::new(Item { sku: "A1".to_string() });
    println!("x == z: {}", x == z);
    println!("ptr_eq x, y: {}", Rc::ptr_eq(&x, &y));
    println!("ptr_eq x, z: {}", Rc::ptr_eq(&x, &z));

    let mut itens = HashSet::new();
    itens.insert(Item { sku: "A1".to_string() });
    itens.insert(Item { sku: "A1".to_string() });
    println!("conjunto: {}", itens.len());

    let nan = f64::NAN;
    println!("NaN == NaN: {}", nan == nan);
    println!("0.0 == -0.0: {}", 0.0 == -0.0);
}
```

```output
String == String: true
String == &str: true
mesmo endereco: false
128 == 128: true
x == z: true
ptr_eq x, y: true
ptr_eq x, z: false
conjunto: 1
NaN == NaN: false
0.0 == -0.0: true
```

```notes
14 = "Dois endereços no heap: iguais no valor, diferentes na identidade."
22 = "`Rc` compara o valor de dentro: `Item` tem `PartialEq`."
33 = "Iguais pelo `==`, mas com bits diferentes: um hash sobre os bits quebraria."
```

## armadilha.rs

{{quiz:c2-trap-2}}

## incidente-dono.log

{{quiz:c2-incident-2}}

# Mesmo objeto ou mesmo valor {track=python}

- == pergunta se o valor é o mesmo (chama __eq__); is pergunta se é o mesmo objeto.
- Um valor vindo de fora (request, arquivo, banco) costuma ser um objeto novo: is pode dar False para valores iguais.
- O CPython 3.15 reaproveita os ints de -5 a 1024, então is passa com ids pequenos no teste e falha com os grandes em produção. Uso ==, e is só para None.
- Uma dataclass frozen ganha __eq__ e __hash__ por valor e funciona num set. Uma classe comum compara por identidade.
- nan == nan é False, mas nan in [nan] é True: o contêiner confere a identidade primeiro.

## ideia.md

```md
# Mesmo objeto ou mesmo valor
- `==` pergunta **"tem o mesmo valor?"**: chama `__eq__`.
- `is` pergunta **"é o mesmo objeto?"**. Deixe-o para `None`.
- O CPython 3.15 reaproveita os ints pequenos, de -5 a 1024; outros valores iguais podem ser objetos separados.
- Classe sem `__eq__` compara por identidade: dois SKUs iguais ficam como dois itens num `set`.
- `@dataclass(frozen=True)` escreve `__eq__` e `__hash__` a partir dos campos.
- `float("nan") == float("nan")` é `False`.
```

```notes
4 = "Detalhe de implementação: antes do 3.15 a faixa parava em 256. Nunca conte com isso."
6 = "Objetos iguais precisam ter hashes iguais: os dois métodos andam juntos."
```

```panel
kind = "table"
title = "O que cada comparação pergunta"
header = ["Expressão", "Pergunta", "Use"]
rows = [
  ["`a == b`", "mesmo valor", "dados"],
  ["`a is b`", "mesmo objeto", "`None`"],
  ["`x in itens`", "identidade, depois `==`", "pertinência"],
  ["classe sem `__eq__`", "mesmo objeto", "só identidade"],
]
```

## igualdade.py

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Item:
    sku: str


class ItemVelho:
    def __init__(self, sku):
        self.sku = sku


# int() monta o número na execução, como uma entrada de fora
a, b = int("1024"), int("1024")
print("1024 is 1024:", a is b)
c, d = int("1025"), int("1025")
print("1025 is 1025:", c is d)
print("1025 == 1025:", c == d)

nome = "".join(["Mag", "gie"])
literal = "Maggie"
print("texto ==:", nome == literal, "| is:", nome is literal)

novos = {Item("A1"), Item("A1")}
print("dataclass:", len(novos))
velhos = {ItemVelho("A1"), ItemVelho("A1")}
print("classe comum:", len(velhos))

nan = float("nan")
print("nan == nan:", nan == nan, "| numa lista:", nan in [nan])
```

```output
1024 is 1024: True
1025 is 1025: False
1025 == 1025: True
texto ==: True | is: False
dataclass: 1
classe comum: 2
nan == nan: False | numa lista: True
```

```notes
17 = "Dois objetos: o cache para em 1024 no CPython 3.15."
27 = "Sem `__eq__`, o set compara identidade: ficam os dois."
31 = "`in` confere a identidade antes do ==, então o mesmo nan é achado."
```

## armadilha.py

{{quiz:c2-trap-3}}

## incidente-dono.log

{{quiz:c2-incident-3}}

# Mesmo valor ou mesmo endereço {track=go}

- == compara valores: números, strings, arrays e structs de campos comparáveis. Em ponteiros, compara endereços.
- Slice, map e função só se comparam com nil: use slices.Equal e maps.Equal.
- Dois valores any só são iguais com o mesmo tipo dinâmico e o mesmo valor.
- A chave do map segue o mesmo ==: chave ponteiro é o endereço.
- NaN != NaN: dá para guardar uma chave NaN, mas nunca achar.

## ideia.md

```md
# Mesmo valor ou mesmo endereço
- `==` compara `string` pelo texto e struct **campo a campo**.
- Em ponteiros, `==` pergunta **"é a mesma variável?"**; compare `*p == *q` para os valores.
- Slice ou `map` só se compara com `nil`: use `slices.Equal` ou `maps.Equal`.
- Um `any` é igual a outro só se tipo **e** valor baterem: `float64(7)` não é `7`.
- Comparar dois `any` que guardam slices compila e entra em panic na execução.
```

```panel
kind = "table"
title = "O que o == compara"
header = ["Tipo", "=="]
rows = [
  ["`int`, `string`, `bool`", "valor"],
  ["struct, array", "campo a campo ou item a item"],
  ["ponteiro", "endereço"],
  ["slice, map, função", "só contra `nil`"],
  ["`any`", "tipo dinâmico e valor"],
]
```

## igualdade.go

```go
package main

import "fmt"

type item struct {
	sku string
}

func main() {
	a, b := "Maggie", string([]byte("Maggie"))
	fmt.Println("string == string:", a == b)

	x, y := 128, 128
	fmt.Println("128 == 128:", x == y)

	p, q := &item{"A1"}, &item{"A1"}
	fmt.Println("ponteiros:", p == q)
	fmt.Println("valores:", *p == *q)

	var doJSON any = float64(7)
	var doBanco any = 7
	fmt.Println("any float64 == any int:", doJSON == doBanco)

	porValor := map[item]bool{{"A1"}: true, {"A1"}: true}
	fmt.Println("chave struct:", len(porValor))
	porPonteiro := map[*item]bool{p: true, q: true}
	fmt.Println("chave ponteiro:", len(porPonteiro))
}
```

```output
string == string: true
128 == 128: true
ponteiros: false
valores: true
any float64 == any int: false
chave struct: 1
chave ponteiro: 2
```

```notes
17 = "Dois `&item{...}` criam duas variáveis: mesmo conteúdo, endereços diferentes."
22 = "Os dois aparecem como 7, mas os tipos diferem, então não são iguais."
26 = "Dois ponteiros de conteúdo igual são duas chaves."
```

## armadilha.go

{{quiz:c2-trap-4}}

## incidente-dono.log

{{quiz:c2-incident-4}}

# Mesma referência ou mesmo valor {track=js-ts}

- === compara strings, números e booleanos por valor.
- Em objetos e arrays, === pergunta se é o mesmo objeto, não se o conteúdo bate.
- Set e Map usam essa identidade para chaves objeto: dois objetos de mesma cara são duas entradas.
- Para chave por valor, monto uma string com os campos.
- NaN não é === a si mesmo, mas Set e Map o acham. == converte tipos: uso ===.

## ideia.md

```md
# Mesma referência ou mesmo valor
- `===` compara `string` ou `number` por valor: texto vindo de uma requisição é igual a um literal.
- Em objeto ou array, `===` pergunta **"é o mesmo objeto?"**. `includes`, `Set` e chaves de `Map` também.
- Para comparar por valor, compare os campos, ou use como chave uma string como o `sku`. `some` recebe um teste.
- `NaN === NaN` é false; `Set` e `Map` tratam `NaN` como igual a ele mesmo.
- `==` converte antes de comparar: `"7" == 7` é true. Use `===`.
```

```notes
3 = "Um literal `{ sku: \"A1\" }` cria um objeto novo cada vez que roda."
```

```panel
kind = "table"
title = "O que === compara"
header = ["Tipo", "===", "Use"]
rows = [
  ["`number`, `string`, `boolean`", "valor", "`===`"],
  ["objeto, array", "mesmo objeto", "compare os campos"],
  ["chave de `Set` / `Map`", "mesmo objeto", "chave em string"],
  ["`NaN`", "nunca igual", "`Number.isNaN`"],
]
```

## igualdade.ts

```typescript
// vindo de um JSON, como um dado de fora chegaria
const corpo: { nome: string } = JSON.parse('{"nome":"Maggie"}');
console.log("string === string:", corpo.nome === "Maggie");

const primeiro = { sku: "A1" };
const segundo = { sku: "A1" };
console.log("objeto === objeto:", primeiro === segundo);
console.log("mesmo campo:", primeiro.sku === segundo.sku);
console.log("Set de objetos:", new Set([primeiro, segundo]).size);
console.log("Set de skus:", new Set([primeiro.sku, segundo.sku]).size);

const ausente = Number("abc");
console.log("NaN === NaN:", ausente === ausente);
console.log("Set acha NaN:", new Set([ausente]).has(NaN));

const codigo: unknown = "7";
console.log("== frouxo:", codigo == 7);
console.log("=== estrito:", codigo === 7);
```

```output
string === string: true
objeto === objeto: false
mesmo campo: true
Set de objetos: 2
Set de skus: 1
NaN === NaN: false
Set acha NaN: true
== frouxo: true
=== estrito: false
```

```notes
9 = "Mesmo conteúdo, dois objetos: o Set guarda os dois."
14 = "O `===` diz false, mas o Set o acha."
17 = "O `==` converte a string em número antes."
```

## armadilha.ts

{{quiz:c2-trap-5}}

## incidente-dono.log

{{quiz:c2-incident-5}}

# Mesmo valor ou mesmo objeto {track=kotlin}

- No Kotlin, == chama equals: "mesmo valor?". === pergunta "é o mesmo objeto?".
- A String é comparada pelo conteúdo com ==, então texto que vem da requisição ou do banco funciona.
- Uma data class ganha equals e hashCode pelas propriedades do construtor primário, e serve de chave. Uma classe que não sobrescreve nenhum dos dois compara identidade.
- Int? é um Integer embrulhado na JVM: === nele passa com 127 e falha com 128. Para comparar valor, uso ==.
- Num array, == compara identidade: contentEquals compara os elementos. Uma List compara item a item.

## ideia.md

```md
# Mesmo valor ou mesmo objeto
- `==` chama `equals` e pergunta **"mesmo valor?"**. `===` pergunta **"mesmo objeto?"**.
- Uma `String` de fora (requisição, banco) é igual ao literal com `==`.
- `data class`: `equals` e `hashCode` pelo construtor primário, então serve de chave.
- `Int?` e `Long?` são embrulhados: o `===` depende do cache da JVM, de -128 a 127.
- Arrays comparam identidade com `==`; use `contentEquals`.
```

```notes
4 = "Uma propriedade declarada no corpo da classe fica fora de `equals` e `hashCode`."
5 = "Fora da faixa do cache, não espere o mesmo objeto para o mesmo número."
```

```panel
kind = "table"
title = "O que o == compara"
header = ["Tipo", "==", "==="]
rows = [
  ["`Int`, `Long`", "valor", "não use"],
  ["`String`", "conteúdo", "objeto"],
  ["`data class`", "propriedades do construtor", "objeto"],
  ["classe sem sobrescrever", "identidade", "objeto"],
  ["array", "identidade", "objeto"],
  ["`List`", "item a item", "objeto"],
]
```

## igualdade.kt

```kotlin
data class Item(val sku: String)

class ItemVelho(val sku: String)

fun main() {
    val a = "Maggie"
    val b = listOf("Mag", "gie").joinToString("")
    println("a == b: ${a == b}")
    println("a === b: ${a === b}")

    val c: Int? = 127
    val d: Int? = 127
    println("127 === 127: ${c === d}")
    val e: Int? = 128
    val f: Int? = 128
    println("128 === 128: ${e === f}")
    println("128 == 128: ${e == f}")

    println("data class: ${setOf(Item("A1"), Item("A1")).size}")
    println("class: ${setOf(ItemVelho("A1"), ItemVelho("A1")).size}")

    val x = intArrayOf(1, 2)
    val y = intArrayOf(1, 2)
    println("arrays ==: ${x == y}")
    println("contentEquals: ${x.contentEquals(y)}")
    println("listas ==: ${listOf(1, 2) == listOf(1, 2)}")
}
```

```output
a == b: true
a === b: false
127 === 127: true
128 === 128: false
128 == 128: true
data class: 1
class: 2
arrays ==: false
contentEquals: true
listas ==: true
```

```notes
7 = "Montada em tempo de execução: outro objeto com o mesmo texto."
16 = "Dois objetos: o cache para em 127."
20 = "`ItemVelho` não sobrescreve `equals` nem `hashCode`: o set guarda os dois."
```

## armadilha.kt

{{quiz:c2-trap-6}}

## incidente-dono.log

{{quiz:c2-incident-6}}

# Mesmo valor ou mesmo objeto {track=c-cpp}

- `==` compara o valor quando o tipo define isso: em `std::string`, compara os caracteres.
- O ponteiro, cru ou `shared_ptr`, é uma coisa e o objeto apontado é outra: antes do `==`, pergunto qual das duas estou comparando.
- Struct minha não ganha `==` sozinha: eu escrevo ou peço com `= default`.
- `std::set` compara com `<`; `std::unordered_set` pede `==` e uma especialização de `std::hash`.

## ideia.md

```md
# Valor ou endereço
- `a == b` chama o operador do tipo.
- `&a == &b` pergunta se são o mesmo objeto.
- Um ponteiro guarda um endereço: `p` é a seta, `*p` é o que ela aponta.
- Copiar um `std::shared_ptr` não copia o objeto: os dois apontam para ele.
- `auto operator<=>(const Item&) const = default;` gera a ordem e também o `==`.
- `NaN` não é igual a nada, nem a ele mesmo; `0.0` e `-0.0` são iguais.
```

```panel
kind = "table"
title = "Três perguntas"
header = ["Pergunta", "Como"]
rows = [
  ["mesmo valor?", "`a == b`"],
  ["mesmo objeto?", "`&a == &b`"],
  ["mesmo valor apontado?", "`*p == *q`"],
]
```

## igualdade.cpp

```cpp
#include <limits>
#include <memory>
#include <print>
#include <set>
#include <string>

struct Item {
    std::string sku;
    auto operator<=>(const Item&) const = default;
};

int main() {
    std::string a = "Maggie";
    std::string b = "Maggie";
    std::println("string == string: {}", a == b);
    std::println("mesmo endereco: {}", &a == &b);

    auto x = std::make_shared<Item>("A1");
    auto y = x;
    auto z = std::make_shared<Item>("A1");
    std::println("x == y: {}", x == y);
    std::println("x == z: {}", x == z);
    std::println("*x == *z: {}", *x == *z);

    std::set<Item> itens;
    itens.insert({"A1"});
    itens.insert({"A1"});
    std::println("conjunto: {}", itens.size());

    double nan = std::numeric_limits<double>::quiet_NaN();
    std::println("NaN == NaN: {}", nan == nan);
    std::println("0.0 == -0.0: {}", 0.0 == -0.0);
}
```

```output
string == string: true
mesmo endereco: false
x == y: true
x == z: false
*x == *z: true
conjunto: 1
NaN == NaN: false
0.0 == -0.0: true
```

```notes
19 = "`y` é outro ponteiro para o mesmo `Item`."
23 = "Com `*`, compara os dois `Item`, pelo `==` gerado."
```

## armadilha.cpp

{{quiz:c2-trap-7}}

## incidente-dono.log

{{quiz:c2-incident-7}}

# Mesmo valor ou mesmo objeto {track=php}

- == compara valores depois de converter tipos; === exige também o mesmo tipo e, em objetos, a mesma instância.
- Duas strings numéricas são comparadas como números pelo ==: '007' == '7' é true. Para texto, ===.
- in_array e array_search usam == a menos que eu passe true no terceiro argumento.
- Objetos com == comparam as propriedades; com ===, se são o mesmo objeto.

## ideia.md

```md
# Mesmo valor ou mesmo objeto
- `==` converte e depois compara. `===` compara **tipo e valor** sem converter.
- Duas strings numéricas são comparadas como números: `'1e3' == '1000'` é true.
- Objetos: `==` compara as propriedades; `===` pergunta **"é o mesmo objeto?"**.
- Arrays: `===` exige também a mesma ordem das chaves; `==` só os mesmos pares.
- `spl_object_id` dá um número que identifica um objeto enquanto ele vive.
- Segredos (tokens, hashes): `hash_equals`, nunca `==`.
```

```notes
2 = "Desde o PHP 8, `0 == 'abc'` é false: uma string não numérica é comparada como texto."
```

```panel
kind = "table"
title = "O que == e === comparam"
header = ["Valores", "==", "==="]
rows = [
  ["int e int", "valor", "valor e tipo"],
  ["duas strings numéricas", "como números", "texto"],
  ["objetos", "propriedades", "mesma instância"],
  ["arrays", "mesmos pares", "mesmos pares, ordem e tipos"],
]
```

## igualdade.php

```php
<?php
declare(strict_types=1);

class Dinheiro
{
    public function __construct(public int $centavos) {}
}

// vindo de um form ou arquivo, o código só sabe que é uma string
function recebido(string $texto): string
{
    return $texto;
}

$a = new Dinheiro(500);
$b = new Dinheiro(500);
$c = [$a][0];
echo "a == b: ", var_export($a == $b, true), "\n";
echo "a === b: ", var_export($a === $b, true), "\n";
echo "a === c: ", var_export($a === $c, true), "\n";

// duas strings numéricas viram números no ==
$longo = recebido('007');
$curto = recebido('7');
echo "'007' == '7': ", var_export($longo == $curto, true), "\n";
echo "'007' === '7': ", var_export($longo === $curto, true), "\n";

$codigos = [$longo, recebido('010')];
echo "solto: ",
    var_export(in_array('10', $codigos), true), "\n";
echo "estrito: ",
    var_export(in_array('10', $codigos, true), true), "\n";
```

```output
a == b: true
a === b: false
a === c: true
'007' == '7': true
'007' === '7': false
solto: true
estrito: false
```

```notes
17 = "`$c` e `$a` são o mesmo objeto: guardar num array não o copia."
25 = "Os dois lados parecem números: 7 e 7."
32 = "Estrito: mesmo tipo e mesmo texto, então '10' não é '010'."
```

## armadilha.php

{{quiz:c2-trap-8}}

## incidente-dono.log

{{quiz:c2-incident-8}}

# O que o compilador deixa passar

- map.get de uma chave ausente devolve null, e desembrulhar null num int dá NullPointerException. Uso getOrDefault.
- Um int vai até ~2,1 bilhões e dá a volta sem aviso. Soma e contagem em long, e Math.addExact falha em vez de mentir.
- 7 / 2 entre ints dá 3, e o double erra 0.1 + 0.2. Dinheiro é long de centavos ou BigDecimal.
- List.of e stream().toList() são imutáveis; para mexer, copio com new ArrayList<>(...).
- Remover dentro do for-each lança ConcurrentModificationException. O jeito seguro é removeIf.

## ideia.md

```md
# O que o compilador deixa passar
- `map.get` sem a chave devolve null; num `int`, vira NullPointerException. Vale para campo `Integer` de DTO (Data Transfer Object, Objeto de Transferência de Dados).
- `int` vai até 2.147.483.647 e dá a volta sem aviso: em centavos, uns R$ 21 milhões.
- `7 / 2` entre ints dá 3, e o `double` erra `0.1 + 0.2`. Dinheiro é `long` de centavos ou `BigDecimal`.
- `List.of(...)` e `stream().toList()` são imutáveis: o `add` lança UnsupportedOperationException.
- Remover dentro do for-each lança ConcurrentModificationException.
```

```notes
4 = "`0.1 + 0.2` dá 0.30000000000000004: o `double` guarda em base 2."
```

```panel
kind = "table"
title = "Erro em produção → causa → conserto"
header = ["Erro", "Causa", "Conserto"]
rows = [
  ["NullPointerException", "null desembrulhado", "`getOrDefault`"],
  ["total negativo", "`int` estourou", "`long` / `Math.addExact`"],
  ["UnsupportedOperationException", "lista imutável", "`new ArrayList<>(...)`"],
  ["ConcurrentModificationException", "remove no for-each", "`removeIf`"],
]
```

## Estouro.java

```java
public class Estouro {
    public static void main(String[] args) {
        int venda = 1_100_000_000; // centavos
        int total = venda + venda;
        System.out.println("int:  " + total);
        long certo = (long) venda + venda;
        System.out.println("long: " + certo);
        try {
            Math.addExact(venda, venda);
        } catch (ArithmeticException e) {
            System.out.println("addExact: "
                + e.getClass().getSimpleName()
                + ": " + e.getMessage());
        }
        System.out.println("7 / 2   = " + 7 / 2);
        System.out.println("7 / 2.0 = " + 7 / 2.0);
        System.out.println("0.1 + 0.2 = "
            + (0.1 + 0.2));
    }
}
```

```output
int:  -2094967296
long: 2200000000
addExact: ArithmeticException: integer overflow
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
```

```notes
4 = "Passou de 2.147.483.647, volta pelo negativo."
6 = "O cast vem antes da soma: a conta inteira roda em `long`."
9 = "Explode na hora em vez de gravar um número errado."
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-relatorio.log

{{quiz:c3-incident-1}}

# O que o compilador barra e o que deixa passar {track=rust}

- HashMap::get devolve Option<&V>: não existe null, e unwrap num None dá panic.
- Um i32 vai até ~2,1 bilhões. Passou disso, o build debug dá panic e o build release dá a volta sem avisar. Somas vão em i64.
- 7 / 2 entre ints dá 3, e o f64 erra 0.1 + 0.2. Dinheiro é um número de centavos.
- Um binding é imutável, a não ser que seja let mut.
- Remover dentro de um for sobre o mesmo Vec não compila: o laço segura um empréstimo. O caminho é retain.

## ideia.md

```md
# O que o compilador barra e o que deixa passar
- `map.get` devolve `Option<&V>`: sem `null`. Você ainda escolhe o que a chave ausente significa. `unwrap` num `None` dá panic.
- `i32` vai até 2.147.483.647. Passou disso, o **debug** dá panic e o **release** dá a volta: em centavos, uns R$ 21 milhões.
- De propósito: `checked_add` (`None`), `saturating_add` (para no máximo), `wrapping_add` (dá a volta).
- `7 / 2` entre ints dá 3, e o `f64` erra `0.1 + 0.2`. Dinheiro é inteiro de centavos.
- `let` sem `mut` é imutável: `push` nele não compila.
- Remover num `for` sobre o mesmo `Vec` não compila: o laço segura um empréstimo. Use `retain`.
```

```notes
3 = "O build debug (`cargo run`) confere o estouro; o build `--release` não."
```

```panel
kind = "table"
title = "Erro → causa → correção"
header = ["Erro", "Causa", "Correção"]
rows = [
  ["`unwrap()` num `None`", "chave ausente com unwrap", "`get` + `unwrap_or`"],
  ["attempt to add with overflow", "`i32` estourou no debug", "`i64` / `checked_add`"],
  ["E0502", "remover dentro do `for`", "`retain`"],
]
```

## estouro.rs

```rust
use std::collections::HashMap;
use std::hint::black_box;
use std::panic::catch_unwind;

fn main() {
    let venda: i32 = black_box(1_100_000_000); // centavos
    println!("wrapping_add:   {}", venda.wrapping_add(venda));
    println!("saturating_add: {}", venda.saturating_add(venda));
    println!("checked_add:    {:?}", venda.checked_add(venda));
    println!("i64:            {}", i64::from(venda) + i64::from(venda));
    let simples = catch_unwind(|| venda + venda);
    println!("venda + venda da panic (debug): {}", simples.is_err());

    let mut estoque = HashMap::new();
    estoque.insert("A1", 5);
    println!("Z9: {:?}", estoque.get("Z9"));
    println!("Z9 ou 0: {}", estoque.get("Z9").copied().unwrap_or(0));

    println!("7 / 2   = {}", 7 / 2);
    println!("7 / 2.0 = {}", f64::from(7) / 2.0);
    println!("0.1 + 0.2 = {}", 0.1 + 0.2);

    let mut pedidos = vec![("A", true), ("B", false), ("C", true)];
    pedidos.retain(|p| !p.1);
    println!("ficaram: {:?}", pedidos);
}
```

```output
wrapping_add:   -2094967296
saturating_add: 2147483647
checked_add:    None
i64:            2200000000
venda + venda da panic (debug): true
Z9: None
Z9 ou 0: 0
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
ficaram: [("B", false)]
```

```notes
7 = "Passou de 2.147.483.647, dá a volta pelos negativos, agora de propósito."
11 = "No debug, `venda + venda` dá panic; o `catch_unwind` captura e o programa segue."
20 = "`7 / 2.0` não compila com um int: antes, `f64::from`."
```

## armadilha.rs

{{quiz:c3-trap-2}}

## incidente-relatorio.log

{{quiz:c3-incident-2}}

# Sem compilador: o que o Python deixa passar {track=python}

- Nada confere tipos antes de rodar: a anotação de tipo é documentação, nada a obriga.
- int cresce sem estourar; inteiro de tamanho fixo (coluna do banco, NumPy) não.
- / dá float e // arredonda para baixo: -7 // 2 é -4. Dinheiro é int de centavos ou Decimal.
- get numa chave ausente dá None sem avisar; d[k] levanta KeyError.
- Remover de uma list enquanto a percorro pula itens, sem erro. Monto uma list nova.
- Um padrão [] é criado uma vez, no def, e todas as chamadas compartilham.

## ideia.md

```md
# Sem compilador: o que o Python deixa passar
- **Anotações de tipo não são conferidas** na execução.
- `int` nunca estoura; uma coluna inteira do banco estoura.
- `7 / 2` dá 3.5; `//` arredonda para baixo. `float` erra `0.1 + 0.2`: dinheiro é `int` de centavos ou `Decimal`.
- `d.get(k)` dá `None` quando a chave falta; `d[k]` levanta KeyError.
- Remover de uma `list` dentro do próprio `for` pula itens sem avisar. Monte uma list nova.
- `def f(itens=[])`: o `[]` é criado **uma vez** e compartilhado por todas as chamadas. Use `None` e crie dentro.
```

```notes
2 = "Ferramentas como mypy ou pyright conferem as anotações antes de rodar, fora do interpretador."
6 = "O laço anda por posição: depois de uma remoção, o próximo item escorrega para uma posição já visitada."
```

```panel
kind = "table"
title = "Problema → causa → correção"
header = ["Problema", "Causa", "Correção"]
rows = [
  ["KeyError", "chave ausente", "`get` com padrão"],
  ["itens que sobram", "remover dentro do `for`", "montar uma list nova"],
  ["list que lembra chamadas", "padrão `[]`", "padrão `None`"],
]
```

## limites.py

```python
venda = 1_100_000_000  # centavos
total = venda + venda
print(f"soma:    {total}")
print(f"2**64:   {2**64}")
print(f"7 / 2  = {7 / 2}")
print(f"7 // 2 = {7 // 2}")
print(f"-7 // 2 = {-7 // 2}")
print(f"0.1 + 0.2 = {0.1 + 0.2}")

estoque = {"A1": 5}
print("get Z9:", estoque.get("Z9"))

# remover durante a iteração: sem erro, um item escapa
pedidos = ["cancelar", "cancelar", "manter"]
for pedido in pedidos:
    if pedido == "cancelar":
        pedidos.remove(pedido)
print("depois do laço:", pedidos)
```

```output
soma:    2200000000
2**64:   18446744073709551616
7 / 2  = 3.5
7 // 2 = 3
-7 // 2 = -4
0.1 + 0.2 = 0.30000000000000004
get Z9: None
depois do laço: ['cancelar', 'manter']
```

```notes
4 = "Sem estouro: o int usa quantos dígitos precisar."
7 = "`//` arredonda para baixo, não em direção ao zero."
17 = "O segundo \"cancelar\" escorregou para a posição 0 e nunca foi visitado."
```

## armadilha.py

{{quiz:c3-trap-3}}

## incidente-relatorio.log

{{quiz:c3-incident-3}}

# O que o compilador deixa passar {track=go}

- Inteiro de tamanho fixo dá a volta no estouro em execução, sem panic. int32 acaba perto de 2,1 bilhões.
- Chave ausente no map é lida como valor zero; escrever num map nil entra em panic.
- 7 / 2 entre ints dá 3, e variáveis float64 erram 0.1 + 0.2. Dinheiro é um número de centavos.
- A variável do range é uma cópia: atribuir nela não muda nada no slice.
- Remover do slice dentro do próprio range compila e pula itens: use slices.DeleteFunc.

## ideia.md

```md
# O que o compilador deixa passar
- Estouro de variável é silencioso: dá a volta. `int` tem 64 bits em máquina de 64 bits; `int32`, não.
- `m[k]` de chave ausente é o valor zero; pergunte com `v, ok := m[k]`.
- `7 / 2` dá 3; em variáveis `float64`, `0.1 + 0.2` não dá 0.3: dinheiro é inteiro de centavos.
- `for _, x := range s`: `x` é uma cópia. Altere `s[i]`.
- Remover dentro do laço desloca itens: `slices.DeleteFunc` faz isso numa passada.
- Um `error` ignorado compila: confira.
```

```panel
kind = "table"
title = "Problema → causa → correção"
header = ["Problema", "Causa", "Correção"]
rows = [
  ["total negativo", "`int32` deu a volta", "`int64`"],
  ["panic ao escrever", "map `nil`", "`make`"],
  ["item não muda", "cópia do `range`", "`s[i]`"],
]
```

## estouro.go

```go
package main

import (
	"fmt"
	"slices"
)

type pedido struct {
	id        string
	cancelado bool
}

func main() {
	var venda int32 = 1_100_000_000 // centavos
	fmt.Println("int32:", venda+venda)
	fmt.Println("int64:", int64(venda)+int64(venda))

	estoque := map[string]int{"A1": 5}
	qtd, ok := estoque["Z9"]
	fmt.Println("Z9:", qtd, ok)

	a, b := 0.1, 0.2
	fmt.Println("7 / 2   =", 7/2)
	fmt.Println("7 / 2.0 =", 7/2.0)
	fmt.Println("0.1 + 0.2 =", a+b)

	pedidos := []pedido{{"A", true}, {"B", false}}
	for _, p := range pedidos {
		p.cancelado = false // muda só a cópia
	}
	fmt.Println("depois do laço:", pedidos)

	pedidos = slices.DeleteFunc(pedidos, func(p pedido) bool {
		return p.cancelado
	})
	fmt.Println("sobraram:", pedidos)
}
```

```output
int32: -2094967296
int64: 2200000000
Z9: 0 false
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
depois do laço: [{A true} {B false}]
sobraram: [{B false}]
```

```notes
15 = "A soma passa do limite do int32 e sai negativa, sem aviso."
24 = "O `2.0` torna a divisão de constantes em ponto flutuante."
29 = "Só a cópia muda: o slice continua com `true`."
```

## armadilha.go

{{quiz:c3-trap-4}}

## incidente-relatorio.log

{{quiz:c3-incident-4}}

# O que os tipos deixam passar {track=js-ts}

- Chave de Map ou índice ausente dá undefined, e conta com isso dá NaN, sem erro.
- Um array de números tipa todo índice como number, mesmo depois do fim.
- Um number é um double: inteiros são exatos só até 2^53. Acima disso, mande ids como string ou use bigint.
- 7 / 2 dá 3.5; Math.trunc corta. Dinheiro é um número de centavos.
- 0.1 + 0.2 não é 0.3.

## ideia.md

```md
# O que os tipos deixam passar
- `get` de chave ausente dá `undefined`; `undefined + 1` é `NaN`, e nada é lançado.
- O compilador tipa `tamanhos[0]` como `number`, mesmo num array vazio.
- `valor!` só cala o compilador: não confere nada ao rodar.
- Um `number` é exato em inteiros até `Number.MAX_SAFE_INTEGER`; `bigint` (`2n`) passa disso.
- `/` nunca trunca: use `Math.trunc` ou `Math.ceil`.
- `Number("")` é `0`, não um erro.
```

```notes
4 = "`JSON.parse` transforma um inteiro longo em `number` e pode arredondá-lo."
```

```panel
kind = "table"
title = "Problema → causa → correção"
header = ["Problema", "Causa", "Correção"]
rows = [
  ["`NaN` num total", "`undefined` na soma", "`?? 0`"],
  ["id errado", "acima de 2^53", "mandar como string"],
  ["meia página", "`/` guarda a fração", "`Math.ceil`"],
]
```

## limites.ts

```typescript
const estoque = new Map([["A1", 5]]);
console.log("chave ausente:", estoque.get("Z9"));

const tamanhos: number[] = [];
const tamanho: number = tamanhos[0]; // o tipo diz number
console.log("array vazio:", tamanho, "mais 1:", tamanho + 1);

const grande = Number.MAX_SAFE_INTEGER; // 2^53 - 1
console.log("último seguro:", grande);
console.log("mais 2:", grande + 2);
console.log("como bigint:", BigInt(grande) + 2n);

console.log("7 / 2 =", 7 / 2);
console.log("trunc =", Math.trunc(7 / 2));
console.log("0.1 + 0.2 =", 0.1 + 0.2);
```

```output
chave ausente: undefined
array vazio: undefined mais 1: NaN
último seguro: 9007199254740991
mais 2: 9007199254740992
como bigint: 9007199254740993n
7 / 2 = 3.5
trunc = 3
0.1 + 0.2 = 0.30000000000000004
```

```notes
5 = "O tipo diz `number`; o valor é `undefined`."
10 = "Acima do limite seguro, somar 2 dá o vizinho errado."
14 = "`Math.trunc` joga a fração fora."
```

## armadilha.ts

{{quiz:c3-trap-5}}

## incidente-relatorio.log

{{quiz:c3-incident-5}}

# O que o compilador barra e o que não barra {track=kotlin}

- Um tipo sem ? não aceita null, e o compilador me obriga a tratar um ?. Com !! eu desligo isso, e um null lança NullPointerException.
- Int vai até ~2,1 bilhões e dá a volta sem avisar. Somas grandes vão em Long, convertidas antes da conta, e Math.addExact falha em vez de mentir.
- 7 / 2 entre Int dá 3, e Double erra 0.1 + 0.2. Dinheiro é Long em centavos ou BigDecimal.
- Uma List não tem add. Para mudar uma cópia, chamo toMutableList().
- Remover dentro de um for sobre a mesma lista quebra o laço, em geral com ConcurrentModificationException. O caminho seguro é removeAll { }.

## ideia.md

```md
# O que o compilador barra e o que não barra
- `String?` pode ser null; `String` não. `!!` lança NullPointerException se for null.
- `Int` vai até 2.147.483.647 e dá a volta sem avisar: em centavos, uns R$ 21 milhões.
- `7 / 2` entre `Int` dá 3, e `Double` erra `0.1 + 0.2`. Dinheiro é `Long` em centavos ou `BigDecimal`.
- `listOf(...)` dá uma `List`: esse tipo não tem `add`.
- Remover dentro de um `for` sobre a mesma lista costuma lançar ConcurrentModificationException.
```

```notes
4 = "`0.1 + 0.2` dá 0.30000000000000004: o `Double` guarda em base 2."
```

```panel
kind = "table"
title = "Erro → causa → correção"
header = ["Erro", "Causa", "Correção"]
rows = [
  ["NullPointerException", "`!!` num null", "`?:` ou `?.`"],
  ["total negativo", "o `Int` estourou", "`toLong()` / `Math.addExact`"],
  ["`add` não compila", "o tipo é `List`", "`toMutableList()`"],
  ["ConcurrentModificationException", "remover dentro do `for`", "`removeAll { }`"],
]
```

## estouro.kt

```kotlin
fun main() {
    val venda = 1_100_000_000 // centavos
    val total = venda + venda
    println("Int:  $total")
    val certo = venda.toLong() + venda
    println("Long: $certo")
    try {
        Math.addExact(venda, venda)
    } catch (e: ArithmeticException) {
        println("addExact: ${e.javaClass.simpleName}: ${e.message}")
    }
    println("7 / 2   = ${7 / 2}")
    println("7 / 2.0 = ${7 / 2.0}")
    println("0.1 + 0.2 = ${0.1 + 0.2}")
}
```

```output
Int:  -2094967296
Long: 2200000000
addExact: ArithmeticException: integer overflow
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
```

```notes
3 = "Passou de 2.147.483.647, volta pelo negativo."
5 = "A conversão vem antes da soma: a conta inteira roda em `Long`."
8 = "Explode na hora em vez de gravar um número errado."
```

## armadilha.kt

{{quiz:c3-trap-6}}

## incidente-relatorio.log

{{quiz:c3-incident-6}}

# O que o compilador deixa passar {track=c-cpp}

- Estourar um `int` com sinal é comportamento indefinido: somo em `std::int64_t`, convertendo antes da soma.
- Sem sinal, a conta dá a volta por definição: `0 - 1` vira um número enorme.
- `map[chave]` cria a chave com zero se ela faltar; `contains` e `find` só consultam.
- `v[i]` não confere o índice; `v.at(i)` lança `std::out_of_range`.
- `7 / 2` entre `int` dá 3, e `double` tem erro em `0.1 + 0.2`: dinheiro vai em centavos inteiros.
- Mudar o tamanho de um `vector` pode invalidar referências e iteradores; para apagar por condição, `std::erase_if`.

## ideia.md

```md
# Antes de confiar no número
- `int` tem 32 bits nas plataformas comuns: passou de 2.147.483.647, o comportamento é indefinido. Não conte com a volta.
- `std::numeric_limits<int>::max()` diz o teto: dá para conferir antes de somar.
- Em `std::size_t` e `unsigned`, a conta é módulo 2^N: não há erro, há um número errado.
- `-fsanitize=address,undefined` reporta vários desses erros enquanto os testes rodam.
```

```panel
kind = "table"
title = "Sintoma e conserto"
header = ["Sintoma", "Causa", "Conserto"]
rows = [
  ["total absurdo", "`int` estourou", "`std::int64_t` antes de somar"],
  ["número gigante", "sem sinal abaixo de zero", "conferir antes de subtrair"],
  ["chave que aparece sozinha", "`map[key]`", "`contains` / `find`"],
  ["leitura fora do vector", "`v[i]` não confere", "`at(i)` ou conferir o índice"],
]
```

## estouro.cpp

```cpp
#include <cstddef>
#include <cstdint>
#include <limits>
#include <map>
#include <print>
#include <string>
#include <vector>

int main() {
    int venda = 1'100'000'000; // centavos
    std::int64_t certo = std::int64_t{venda} + venda;
    std::println("int64: {}", certo);
    int folga = std::numeric_limits<int>::max() - venda;
    std::println("soma cabe em int: {}", venda <= folga);

    std::size_t vazio = 0;
    std::println("0 - 1 em size_t: {}", vazio - 1);

    std::map<std::string, int> estoque{{"A1", 5}};
    std::println("tem Z9: {}", estoque.contains("Z9"));
    std::println("[] Z9: {}", estoque["Z9"]);
    std::println("chaves agora: {}", estoque.size());

    std::println("7 / 2   = {}", 7 / 2);
    std::println("7 / 2.0 = {}", 7 / 2.0);
    std::println("0.1 + 0.2 = {}", 0.1 + 0.2);

    std::vector<int> pedidos{1, 2, 3, 4};
    std::erase_if(pedidos, [](int id) { return id % 2 == 0; });
    std::println("ficaram: {} {}", pedidos.size(), pedidos.back());
}
```

```output
int64: 2200000000
soma cabe em int: false
0 - 1 em size_t: 18446744073709551615
tem Z9: false
[] Z9: 0
chaves agora: 2
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
ficaram: 2 3
```

```notes
11 = "Converte um lado antes: a soma já é feita em 64 bits."
21 = "O `[]` acabou de criar a chave `Z9`."
```

## armadilha.cpp

{{quiz:c3-trap-7}}

## incidente-reajuste.log

{{quiz:c3-incident-7}}

# O que o runtime deixa passar {track=php}

- Um int que passa de PHP_INT_MAX vira float, sem erro, e perde precisão.
- Uma chave que falta dá aviso e null, e o script segue. ?? e isset dizem o padrão.
- / dá float quando o resultado não é exato; intdiv fica int. Dinheiro é int em centavos, com round antes do (int).
- Arrays são copiados na escrita; uma referência que sobra de um foreach segue mudando o último item: faça unset.
- array_search devolve a chave ou false, e a chave 0 é falsa: compare com ===.

## ideia.md

```md
# O que o runtime deixa passar
- **Estouro:** passando de `PHP_INT_MAX` o int vira float.
- **Chave que falta:** aviso e `null`. Use `$a[$k] ?? 0`.
- **Divisão:** `/` pode dar float, e um float é recusado onde se declara `int` (`strict_types`).
- **Dinheiro em float:** `(int)` corta as casas, então `round` antes.
- **Referência no foreach:** depois de `foreach ($a as &$x)`, `$x` ainda aponta o último item.
- **array_search** devolve a chave ou `false`. A chave `0` conta como falso num `if`.
```

```notes
4 = "`declare(strict_types=1)` faz o PHP recusar um float num parâmetro `int` com um `TypeError`."
```

```panel
kind = "table"
title = "Surpresa em produção → causa → correção"
header = ["Surpresa", "Causa", "Correção"]
rows = [
  ["total errado por um centavo", "`(int)` de um float", "`round` antes, ou centavos em int"],
  ["total com casas decimais", "`/` ou int além do limite", "`intdiv`, conferir o limite"],
  ["o primeiro item é ignorado", "chave 0 lida como falso", "`=== false`"],
  ["o último item duplica", "referência que sobrou", "`unset($x)`"],
]
```

## execucao.php

```php
<?php
declare(strict_types=1);

// passando do maior int, o resultado vira float
$grande = PHP_INT_MAX;
echo gettype($grande + 1), "\n";

// intdiv fica int; / dá float quando não é exato
echo intdiv(7, 2), " e ", 7 / 2, "\n";

// dinheiro em float perde um centavo; arredonde antes
echo (int) (0.57 * 100), " vs ",
    (int) round(0.57 * 100), "\n";

// o array é copiado na primeira escrita
$original = [10, 20];
$copia = $original;
$copia[] = 30;
echo count($original), " e ", count($copia), "\n";

// a variável por referência sobrevive ao laço: unset
$precos = [100, 200];
foreach ($precos as &$preco) {
    $preco *= 2;
}
unset($preco);
echo implode(' ', $precos), "\n";
```

```output
double
3 e 3.5
56 vs 57
2 e 3
200 400
```

```notes
5 = "Em 64 bits, `PHP_INT_MAX` é cerca de 9,2 × 10¹⁸."
12 = "0.57 * 100 é 56.99999999999999 em binário, e `(int)` corta para 56."
26 = "Sem isso, a variável continuaria ligada ao último item."
```

## armadilha.php

{{quiz:c3-trap-8}}

## incidente-relatorio.log

{{quiz:c3-incident-8}}

# Mais fundo: o que o entrevistador cava

- A LinkedList só ganha inserindo ou removendo pelo ListIterator já parado na posição; chegar à posição i custa O(n).
- Mesmo aí costuma perder: nós espalhados saem do cache da CPU, e cada item é um objeto a mais para o coletor de lixo.
- O add do ArrayList é O(1) amortizado: o array cresce ~1,5× e as cópias ficam raras. Fila e pilha: ArrayDeque.
- TreeMap e TreeSet são árvore rubro-negra: floorKey, ceilingKey, headMap e subMap respondem faixa em O(log n). O HashMap só faz busca exata.

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, a `LinkedList` insere no meio em O(1). Mas chegar à posição i custa O(n).
- Ela só ganha inserindo pelo `ListIterator` que já está parado ali.
- Mesmo assim costuma perder: cada nó é um salto na memória, fora do cache da CPU (Central Processing Unit, Unidade Central de Processamento).
- E cada item é um objeto a mais para o GC (Garbage Collector, Coletor de Lixo) recolher.
- O `add` do `ArrayList` é O(1) amortizado: o array cresce ~1,5× e as cópias ficam raras.
```

```notes
4 = "O nome técnico é pointer chasing: seguir ponteiro por ponteiro, cada um num lugar da memória."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila ou pilha, `ArrayDeque`: O(1) nas pontas, com a mesma memória contígua."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memória", "contígua", "nós espalhados"],
  ["por item", "1 referência no array", "1 nó com valor, próximo e anterior"],
  ["ler o próximo", "já veio no cache", "salto na memória"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Faixas.java

```java
import java.util.*;

public class Faixas {
    public static void main(String[] args) {
        // peso mínimo (kg) -> preço do frete
        NavigableMap<Integer, Double> frete =
            new TreeMap<>();
        frete.put(0, 10.0);
        frete.put(5, 18.0);
        frete.put(10, 25.0);

        int faixa = frete.floorKey(7);
        System.out.println("7 kg: faixa " + faixa
            + ", R$ " + frete.get(faixa));
        System.out.println("próxima: "
            + frete.ceilingKey(7));
        System.out.println("antes de 10: "
            + frete.headMap(10));
        System.out.println("de 0 a 10: "
            + frete.subMap(0, 10));
    }
}
```

```output
7 kg: faixa 5, R$ 18.0
próxima: 10
antes de 10: {0=10.0, 5=18.0}
de 0 a 10: {0=10.0, 5=18.0}
```

```notes
12 = "A maior chave ≤ 7: a faixa que vale para 7 kg."
20 = "Inclui o início e exclui o fim."
```

```panel
kind = "table"
title = "Perguntas de faixa, O(log n)"
caption = "O `TreeMap` é uma árvore rubro-negra, sempre ordenada. O `HashMap` só responde a chave exata."
header = ["Método", "Pergunta"]
rows = [
  ["`floorKey(x)`", "a maior chave ≤ x"],
  ["`ceilingKey(x)`", "a menor chave ≥ x"],
  ["`headMap(x)`", "tudo antes de x"],
  ["`subMap(a, b)`", "de a (incluso) até b (excluso)"],
]
```

# Mais fundo: Vec, VecDeque e o mapa ordenado {track=rust}

- Uma LinkedList raramente é a resposta: não tem índice, chegar ao item i custa O(n) e os nós ficam espalhados na memória. A fila é VecDeque; a lista é Vec.
- Vec::push é O(1) amortizado: quando a capacidade acaba, ela cresce geometricamente (aqui, dobra) e as cópias ficam raras.
- BTreeMap é um mapa ordenado: range responde "a maior chave até x" em O(log n). HashMap só faz busca exata.
- binary_search funciona num slice ordenado e devolve Ok(índice) ou Err(o lugar onde entraria).
- Mover um Vec entrega três palavras; clone copia cada item.

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, a lista encadeada insere no meio em O(1). Mas chegar à posição i custa O(n).
- A `LinkedList` da `std` nem oferece isso: os cursores que inserem no meio ainda são instáveis.
- Além disso, cada nó é um salto na memória, fora do cache da CPU (Central Processing Unit).
- `Vec::push` é O(1) amortizado: a capacidade dobra e as cópias ficam raras. `Vec::insert(0, x)` desloca todos os itens: para fila, `VecDeque`.
- Mover um `Vec` entrega ponteiro, capacidade e tamanho. `clone` copia cada item.
```

```notes
4 = "O nome técnico é pointer chasing: seguir ponteiro atrás de ponteiro, cada um num lugar diferente da memória."
5 = "A capacidade dobrar é o comportamento desta toolchain, não uma promessa: veja o exemplo."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila, `VecDeque`: O(1) nas duas pontas, com memória contígua."
header = ["", "Vec", "VecDeque", "LinkedList"]
rows = [
  ["memória", "contígua", "anel contíguo", "nós espalhados"],
  ["item i", "O(1)", "O(1)", "sem índice: percorre O(n)"],
  ["push na frente", "O(n)", "O(1) amortizado", "O(1)"],
]
```

## armadilha.rs

{{quiz:c4-trap-2}}

## faixas.rs

```rust
use std::collections::BTreeMap;

fn main() {
    // peso minimo (kg) -> preco do frete
    let mut frete = BTreeMap::new();
    frete.insert(0, 10.0);
    frete.insert(5, 18.0);
    frete.insert(10, 25.0);

    let (faixa, preco) = frete.range(..=7).next_back().unwrap();
    println!("7 kg: faixa {faixa}, R$ {preco}");
    println!("proxima: {:?}", frete.range(7..).next().map(|e| e.0));
    println!("antes de 10: {:?}", frete.range(..10));
    println!("0 a 10: {:?}", frete.range(0..10));

    // push e O(1) amortizado: a capacidade da saltos, nao anda aos poucos
    let mut v = Vec::new();
    let mut saltos = Vec::new();
    for i in 0..40 {
        v.push(i);
        if saltos.last() != Some(&v.capacity()) {
            saltos.push(v.capacity());
        }
    }
    println!("saltos de capacidade: {saltos:?}");
}
```

```output
7 kg: faixa 5, R$ 18
proxima: Some(10)
antes de 10: [(0, 10.0), (5, 18.0)]
0 a 10: [(0, 10.0), (5, 18.0)]
saltos de capacidade: [4, 8, 16, 32, 64]
```

```notes
10 = "A maior chave até 7: a faixa que vale para 7 kg."
14 = "Inclui o começo e exclui o fim."
25 = "Poucos saltos em 40 pushes: cada um copia tudo, e os pushes depois dele saem de graça."
```

```panel
kind = "table"
title = "Perguntas de faixa, O(log n)"
caption = "`BTreeMap` é sempre ordenado. `HashMap` só responde a chave exata."
header = ["Chamada", "Pergunta"]
rows = [
  ["`range(..=x).next_back()`", "a maior chave ≤ x"],
  ["`range(x..).next()`", "a menor chave ≥ x"],
  ["`range(..x)`", "tudo antes de x"],
  ["`range(a..b)`", "de a (inclusive) até b (exclusive)"],
]
```

# Mais fundo: list, deque e bisect {track=python}

- A list é um array de referências: ler a posição i é O(1), mas insert(0, x) e pop(0) empurram todos, O(n).
- deque trabalha nas duas pontas em O(1), mas chegar ao meio por índice custa O(n): é uma fila, não uma list.
- append é O(1) amortizado: a list cresce em proporção ao tamanho, e as mudanças de bloco ficam raras.
- Numa list ordenada, o bisect acha uma posição em O(log n). bisect_left para antes dos iguais, bisect_right depois.
- insort mantém a list ordenada, mas ainda empurra itens: O(n). Um dict só faz busca exata.

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, uma lista ligada insere no meio em O(1). Mas chegar à posição i custa O(n).
- A biblioteca padrão não tem lista ligada comum: o `deque` liga **blocos** de itens.
- `deque`: O(1) nas duas pontas; um índice perto do meio percorre os blocos, O(n).
- `list`: referências contíguas, boas para o cache da CPU (Central Processing Unit).
- `list.insert(0, x)` e `pop(0)` empurram todos.
- `bisect.bisect_left(a, x)`: a primeira posição com `a[i] >= x`. `bisect_right`: depois dos iguais.
- `bisect.insort(a, x)` insere mantendo a ordem: O(log n) para achar, O(n) para empurrar.
```

```notes
4 = "Blocos de 64 itens no CPython: detalhe de implementação."
7 = "A list precisa já estar ordenada, como em toda busca binária."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila, `deque`; para ler por posição, `list`."
header = ["", "list", "deque"]
rows = [
  ["memória", "um bloco de referências", "blocos ligados"],
  ["ler a posição i", "O(1)", "O(n) perto do meio"],
  ["inserir ou remover na frente", "O(n)", "O(1)"],
  ["inserir ou remover no fim", "O(1) amortizado", "O(1)"],
]
```

## armadilha.py

{{quiz:c4-trap-3}}

## faixas.py

```python
import bisect

# peso mínimo (kg) -> preço do frete
limites = [0, 5, 10]
precos = [10.0, 18.0, 25.0]

i = bisect.bisect_right(limites, 7) - 1
print(f"7 kg: faixa {limites[i]}, R$ {precos[i]}")
print("próxima:", limites[bisect.bisect_left(limites, 7)])
print("antes de 10:", limites[: bisect.bisect_left(limites, 10)])
print("de 0 a 10:", limites[bisect.bisect_left(limites, 0) : bisect.bisect_left(limites, 10)])

# insort mantém a lista ordenada, mas ainda empurra os itens depois do ponto
bisect.insort(limites, 8)
print("depois do insort:", limites)
```

```output
7 kg: faixa 5, R$ 18.0
próxima: 10
antes de 10: [0, 5]
de 0 a 10: [0, 5]
depois do insort: [0, 5, 8, 10]
```

```notes
7 = "O último limite ≤ 7: `bisect_right` e um passo para trás."
11 = "Inclui o começo e exclui o fim, como toda fatia."
14 = "Achar o ponto é O(log n); empurrar o resto é O(n)."
```

```panel
kind = "table"
title = "Perguntas de faixa numa list ordenada"
header = ["Chamada", "Pergunta"]
rows = [
  ["`bisect_right(a, x) - 1`", "a posição do último item ≤ x"],
  ["`bisect_left(a, x)`", "a posição do primeiro item ≥ x"],
  ["`a[:bisect_left(a, x)]`", "tudo antes de x"],
  ["`insort(a, x)`", "inserir x em ordem"],
]
```

# Mais fundo: slices, listas e busca ordenada {track=go}

- container/list quase nunca é a resposta: não tem índice, chegar ao item i custa O(n) e os nós ficam espalhados na memória.
- append é O(1) amortizado: a capacidade cresce em proporção ao tamanho, e as mudanças ficam raras.
- Num slice ordenado, slices.BinarySearch responde "onde x entraria" em O(log n).
- slices.Insert mantém a ordem, mas desloca itens: O(n). Map só faz busca exata.
- Atribuir um slice copia ponteiro, tamanho e capacidade; slices.Clone copia os itens.

## ideia.md

```md
# Onde a tabela de Big O engana
- Pela tabela, a lista encadeada insere no meio em O(1). Mas chegar à posição i custa O(n).
- `container/list` aloca um nó por item, longe um do outro: ruim para o cache da CPU (Central Processing Unit).
- `append` é O(1) amortizado; inserir na posição 0 desloca todos os itens.
- `slices.BinarySearch(s, x)` devolve o índice do primeiro item `>= x` e se ele é `x`.
- `b := a` compartilha o array; `slices.Clone` dá um independente.
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
header = ["", "slice", "container/list"]
rows = [
  ["memória", "um array contíguo", "nós espalhados"],
  ["item i", "O(1)", "percorrer, O(n)"],
  ["inserir na frente", "O(n)", "O(1)"],
]
```

## armadilha.go

{{quiz:c4-trap-4}}

## faixas.go

```go
package main

import (
	"fmt"
	"slices"
)

func main() {
	// peso mínimo (kg) de cada faixa, sempre ordenado
	pesos := []int{0, 5, 10}
	precos := []float64{10, 18, 25}

	i, achou := slices.BinarySearch(pesos, 7)
	fmt.Println("7 kg:", i, achou)
	// não achou: a faixa é a que vem logo antes de i
	fmt.Printf("faixa %d, R$ %.0f\n", pesos[i-1], precos[i-1])
	fmt.Println("próxima:", pesos[i])

	fim, _ := slices.BinarySearch(pesos, 10)
	fmt.Println("antes de 10:", pesos[:fim])
}
```

```output
7 kg: 2 false
faixa 5, R$ 18
próxima: 10
antes de 10: [0 5]
```

```notes
13 = "7 não está lá: o índice é onde ele entraria, logo depois da faixa que vale."
19 = "Buscar 10 dá o começo da faixa dele; o slice para antes."
```

```panel
kind = "table"
title = "Perguntas num slice ordenado"
header = ["Expressão", "Pergunta"]
rows = [
  ["`i, ok := slices.BinarySearch(s, x)`", "primeiro item `>= x`"],
  ["`s[:i]`", "tudo antes de x"],
  ["`s[i-1]`", "o último item `< x`, se `i > 0`"],
]
```

# Mais fundo: o custo dos arrays no V8 {track=js-ts}

- Um array é um bloco compacto enquanto não tem buracos; com buracos, o V8 muda o formato dele.
- unshift, shift e splice no começo deslocam os itens: O(n) cada.
- Não há mapa ordenado: mantenho um array ordenado e busco pela metade.
- Um Map mantém a ordem de inserção; um objeto comum lista primeiro as chaves com cara de inteiro.
- push é O(1) amortizado: o motor reserva espaço adiante.

## ideia.md

```md
# Mais fundo: o custo dos arrays no V8
- O V8 guarda um array sem buracos num formato compacto.
- `delete a[i]` deixa um buraco: o comprimento fica e a leitura dá `undefined`.
- Escrever muito além do fim muda o array para um formato mais lento, como uma tabela hash.
- `unshift` e `splice` no começo movem todos os itens seguintes: O(n).
- Sem mapa ordenado: busque num array ordenado pela metade, com `>>> 1` para o meio.
- `push` é O(1) amortizado.
```

```notes
3 = "Esses formatos são detalhes de implementação do V8, não uma promessa da linguagem."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
header = ["Operação", "Custo"]
rows = [
  ["`push` / `pop`", "O(1) amortizado"],
  ["`unshift` / `splice` no começo", "O(n)"],
  ["`includes`", "O(n)"],
  ["busca binária, ordenado", "O(log n)"],
]
```

## armadilha.ts

{{quiz:c4-trap-5}}

## faixas.ts

```typescript
// peso mínimo (kg) -> preço do frete, ordenado por peso
const limites = [0, 5, 10];
const precos = [10, 18, 25];

// posição do primeiro limite maior que x
function acimaDe(ordenado: number[], x: number) {
  let baixo = 0;
  let alto = ordenado.length;
  while (baixo < alto) {
    const meio = (baixo + alto) >>> 1;
    if (ordenado[meio] <= x) baixo = meio + 1;
    else alto = meio;
  }
  return baixo;
}

const i = acimaDe(limites, 7) - 1;
console.log(`7 kg: faixa ${limites[i]}, R$ ${precos[i]}`);
console.log("próxima:", limites[i + 1]);

// splice mantém a ordem, mas move os itens depois do ponto
limites.splice(acimaDe(limites, 8), 0, 8);
console.log("depois do splice:", limites.join(" "));

// objeto lista chaves inteiras primeiro; Map mantém a ordem de inserção
const pares: [string, number][] = [["b", 1], ["10", 2], ["2", 3]];
console.log("objeto:", Object.keys(Object.fromEntries(pares)).join(" "));
console.log("Map:", [...new Map(pares).keys()].join(" "));
```

```output
7 kg: faixa 5, R$ 18
próxima: 10
depois do splice: 0 5 8 10
objeto: 2 10 b
Map: b 10 2
```

```notes
10 = "`>>> 1` divide por dois e joga fora a fração."
22 = "Achar o ponto é O(log n); mover o resto é O(n)."
27 = "Chaves com cara de inteiro vêm primeiro, em ordem numérica."
```

```panel
kind = "table"
title = "Perguntas de faixa num array ordenado"
header = ["Chamada", "Pergunta"]
rows = [
  ["`acimaDe(a, x) - 1`", "a posição do último item ≤ x"],
  ["`acimaDe(a, x)`", "a posição do primeiro item > x"],
  ["`splice(i, 0, x)`", "inserir x em ordem"],
]
```

# Mais fundo: listas, deques e o mapa ordenado {track=kotlin}

- java.util.LinkedList só ganha ao inserir por um iterador já parado na posição; chegar à posição i custa O(n).
- Mesmo assim costuma perder: nós espalhados saem do cache da CPU, e cada item é mais um objeto para o coletor de lixo.
- add no fim de um ArrayList é O(1) amortizado, e add(0, x) empurra tudo. O ArrayDeque do Kotlin é O(1) nas duas pontas.
- sortedMapOf devolve um SortedMap: tem headMap e subMap, mas não floorKey. Para floorKey e ceilingKey eu declaro um TreeMap.

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, `LinkedList` insere no meio em O(1). Mas chegar à posição i custa O(n).
- Só ganha ao inserir pelo `ListIterator` já parado ali.
- Mesmo assim costuma perder: cada nó é um salto na memória, fora do cache da CPU (Central Processing Unit).
- E cada item é mais um objeto para o GC (Garbage Collector) coletar.
- O `add` do `ArrayList` é O(1) amortizado: o array cresce ~1,5× e as cópias ficam raras.
```

```notes
4 = "O nome técnico é pointer chasing: seguir ponteiro por ponteiro, cada um num lugar da memória."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila ou pilha, `ArrayDeque`: O(1) nas duas pontas, sobre um array circular."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memória", "contígua", "nós espalhados"],
  ["por item", "1 referência no array", "1 nó com valor, próximo e anterior"],
  ["ler o próximo", "já veio no cache", "salto na memória"],
]
```

## armadilha.kt

{{quiz:c4-trap-6}}

## faixas.kt

```kotlin
import java.util.TreeMap

fun main() {
    // peso mínimo (kg) -> preço do frete
    val frete = TreeMap<Int, Double>()
    frete[0] = 10.0
    frete[5] = 18.0
    frete[10] = 25.0

    val faixa = frete.floorKey(7)
    println("7 kg: faixa $faixa, R$ ${frete[faixa]}")
    println("próxima: ${frete.ceilingKey(7)}")
    println("antes de 10: ${frete.headMap(10)}")
    println("de 0 a 10: ${frete.subMap(0, 10)}")
}
```

```output
7 kg: faixa 5, R$ 18.0
próxima: 10
antes de 10: {0=10.0, 5=18.0}
de 0 a 10: {0=10.0, 5=18.0}
```

```notes
10 = "A maior chave ≤ 7: a faixa que vale para 7 kg."
14 = "Inclui o início e exclui o fim."
```

```panel
kind = "table"
title = "Perguntas de faixa, O(log n)"
caption = "`TreeMap` é uma árvore rubro-negra, sempre ordenada. O `HashMap` só responde à chave exata."
header = ["Método", "Pergunta"]
rows = [
  ["`floorKey(x)`", "a maior chave ≤ x"],
  ["`ceilingKey(x)`", "a menor chave ≥ x"],
  ["`headMap(x)`", "tudo antes de x"],
  ["`subMap(a, b)`", "de a (inclusive) até b (exclusive)"],
]
```

# Onde a tabela de Big O mente {track=c-cpp}

- `std::list` insere em O(1) só com o iterador já no lugar; chegar à posição i custa O(n), e não existe `operator[]`.
- Mesmo assim ela costuma perder: cada nó é uma alocação separada, e o cache sofre.
- `vector::push_back` é O(1) amortizado: a capacidade cresce em proporção.
- Inserir na frente de um `vector` empurra todos; para fila, `std::deque`.
- `std::map` é uma árvore balanceada e ordenada: `lower_bound` e `upper_bound` respondem faixas em O(log n); `unordered_map` só acha a chave exata.

## ideia.md

```md
# O que a tabela não diz
- O(1) "para inserir na lista" não conta o caminho até o lugar.
- Um `vector` é um bloco só; uma `std::list`, nós espalhados.
- `std::deque` guarda os itens em vários blocos e um índice deles.
- Faixa ("qual o preço para 7 kg?") pede uma estrutura ordenada: `std::map`.
- Se `upper_bound` devolver `begin()`, não há chave menor ou igual: confira antes de voltar um passo.
```

```panel
kind = "table"
title = "Três sequências"
header = ["", "`vector`", "`deque`", "`list`"]
rows = [
  ["memória", "contígua", "blocos", "nós soltos"],
  ["item i", "O(1)", "O(1)", "O(n), andando"],
  ["inserir na frente", "O(n)", "O(1)", "O(1)"],
]
```

## armadilha.cpp

{{quiz:c4-trap-7}}

## faixas.cpp

```cpp
#include <iterator>
#include <map>
#include <print>
#include <vector>

int main() {
    // peso minimo (kg) -> preco do frete
    std::map<int, int> frete{{0, 10}, {5, 18}, {10, 25}};

    auto it = std::prev(frete.upper_bound(7));
    std::println("7 kg: faixa {}, R$ {}", it->first, it->second);
    std::println("proxima: {}", frete.lower_bound(7)->first);
    for (auto i = frete.begin(); i != frete.lower_bound(10); ++i) {
        std::println("antes de 10: {} -> {}", i->first, i->second);
    }

    // push_back e O(1) amortizado: a capacidade anda aos saltos
    std::vector<int> v;
    std::vector<std::size_t> saltos;
    for (int i = 0; i < 40; ++i) {
        v.push_back(i);
        if (saltos.empty() || saltos.back() != v.capacity()) {
            saltos.push_back(v.capacity());
        }
    }
    std::println("capacidades: {}", saltos);
}
```

```output
7 kg: faixa 5, R$ 18
proxima: 10
antes de 10: 0 -> 10
antes de 10: 5 -> 18
capacidades: [1, 2, 4, 8, 16, 32, 64]
```

```notes
10 = "Primeira chave maior que 7; um passo atrás é a faixa dela."
21 = "A capacidade só muda em alguns desses 40."
```

```panel
kind = "table"
title = "Perguntas de faixa no map"
header = ["Quero", "Como"]
rows = [
  ["maior chave ≤ x", "`upper_bound(x)` e um passo atrás"],
  ["menor chave ≥ x", "`lower_bound(x)`"],
  ["menor chave > x", "`upper_bound(x)`"],
]
```

# Mais fundo: o que o entrevistador cava {track=php}

- SplDoublyLinkedList só ganha quando mexo nas pontas; chegar à posição i custa O(i).
- Mesmo no meio ela costuma perder: nós espalhados saem do cache da CPU, e cada item custa um nó a mais.
- Acrescentar com [] é O(1) amortizado: o array dobra, e as cópias ficam raras.
- O PHP não traz um mapa ordenado: mantenho as chaves em ordem com ksort e procuro nelas; a busca binária responde a uma faixa em O(log n).

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, uma lista ligada insere no meio em O(1). Mas chegar à posição i custa O(n).
- O array guarda uma lista compacta lado a lado: o próximo item já está no cache.
- Cada nó de uma lista ligada é um salto na memória, fora do cache da CPU (Central Processing Unit).
- `array_merge` monta um array **novo** com todos os itens a cada vez.
- Dados ordenados e pergunta de faixa: `ksort`, depois busca binária.
```

```notes
4 = "O nome técnico é pointer chasing: seguir ponteiro após ponteiro, cada um num canto da memória."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila ou pilha, SplQueue ou array_pop: O(1) nas pontas."
header = ["", "array (lista)", "SplDoublyLinkedList"]
rows = [
  ["memória", "contígua", "nós espalhados"],
  ["por item", "o valor", "um nó com valor e duas setas"],
  ["ler o próximo", "já veio no cache", "salto na memória"],
]
```

## armadilha.php

{{quiz:c4-trap-8}}

## faixas.php

```php
<?php
declare(strict_types=1);

// a maior chave <= x, com busca binária nas chaves ordenadas
/** @param list<int> $chaves */
function chaveAbaixo(array $chaves, int $x): ?int
{
    $lo = 0;
    $hi = count($chaves) - 1;
    $achada = null;
    while ($lo <= $hi) {
        $mid = $lo + intdiv($hi - $lo, 2);
        if ($chaves[$mid] <= $x) {
            $achada = $chaves[$mid];
            $lo = $mid + 1;
        } else {
            $hi = $mid - 1;
        }
    }
    return $achada;
}

// peso mínimo (kg) -> preço do frete
/** @var array<int, int> $frete */
$frete = [10 => 25, 0 => 10, 5 => 18];
ksort($frete); // ordena pela chave
$minimos = array_keys($frete);

$faixa = chaveAbaixo($minimos, 7) ?? 0;
echo "7 kg: faixa $faixa, preço $frete[$faixa]\n";

$abaixo = array_filter($minimos, fn($kg) => $kg < 10);
echo "abaixo de 10: ", implode(' ', $abaixo), "\n";
echo "última abaixo de 10: ", end($abaixo), "\n";
```

```output
7 kg: faixa 5, preço 18
abaixo de 10: 0 5
última abaixo de 10: 5
```

```notes
10 = "Guarda o melhor candidato até agora."
26 = "Ordena pela chave; `sort` jogaria as chaves fora."
32 = "`array_filter` olha todos os itens, O(n); a busca acima é O(log n). `end` devolve o último valor."
```

```panel
kind = "table"
title = "Perguntas de faixa em chaves ordenadas"
caption = "Busca binária é O(log n); filtrar é O(n)."
header = ["Pergunta", "Como"]
rows = [
  ["a maior chave ≤ x", "busca binária, guarda o candidato"],
  ["a menor chave ≥ x", "busca binária, o outro lado"],
  ["tudo antes de x", "`array_filter` ou `array_slice`"],
]
```
