+++
title = "Coding interview"
npc = "Priya Raman"
hello = [
  "Primeiro andar, sala de coding. Caneta nova, o quadro é seu.",
  "Regra um na minha sala: nada de código antes da sua primeira pergunta.",
]
after = "Viu? Você travou e eu ainda tive muito para anotar. Próxima sala."

[techniques.clarify-before-coding]
name = "Esclarecer antes de codar"
desc = "Pergunte sobre o tamanho da entrada, a ordenação, as duplicatas e o caso vazio antes de codar."

[techniques.brute-force-baseline]
name = "Força bruta como base"
desc = "Diga a solução óbvia e o Big-O dela, e otimize a partir daí."

[techniques.say-the-invariant]
name = "Dizer o invariante"
desc = "Uma frase verdadeira a cada volta do laço é a prova de correção."
+++

# O roteiro de 45 minutos

- O entrevistador preenche uma ficha de sinais: entendeu, comunicou, foi eficiente, código limpo, testou. Silêncio não deixa nada para pontuar.
- A ordem: esclarecer, exemplo pequeno, força bruta com Big-O, gargalo e padrão, pedir para codar, narrar, rodar à mão, dizer tempo e espaço.
- Cada esclarecimento pode mudar o algoritmo.

## ideia.md

```md
# Pergunte antes de receitar
Um bom médico pergunta antes de receitar.
Ordem: esclarecer, exemplo pequeno, força bruta com Big-O, gargalo e padrão, "Can I go ahead and code this?", codar em voz alta, rodar à mão, tempo e espaço.
Cada resposta muda o algoritmo: não ordenado pede o HashMap do Java, O(n) de tempo e espaço; ordenado pede dois ponteiros, O(n) de tempo, O(1) de espaço.
Travou aos 12 minutos? Diga que codará bem a força bruta e aponte onde otimizaria.
Silêncio não deixa nada para anotar.
```

```notes
3 = "O guia oficial da Meta (2022) fala em dois problemas em 35 minutos de código: cerca de metade do tempo para cada."
```

```typescript name=ideia.md
# Pergunte antes de receitar
Antes de codar, pergunte: "Can I go ahead and code this?"
Cada resposta muda o algoritmo: não ordenado pede um Map do JavaScript, O(n) de tempo e espaço; ordenado pede dois ponteiros, O(n) de tempo, O(1) de espaço.
Travou aos 12 minutos? Code bem a força bruta e mostre onde otimizaria.
```

```notes
4 = "Guia da Meta (2022): dois problemas em 35 minutos de código."
```

```go name=ideia.go
// Pergunte antes de receitar
package main

// Um bom médico pergunta antes de receitar.
// Ordem: esclarecer, exemplo pequeno, força bruta com Big-O,
// gargalo e padrão, "Can I go ahead and code this?",
// codar em voz alta, rodar à mão, tempo e espaço.
// Entrada sem ordem: um map do Go. Ordenada: dois ponteiros.
// Travou aos 12 minutos? Code bem a força bruta.
```

```notes
5 = "O guia oficial da Meta (2022) fala em dois problemas em 35 minutos de código: cerca de metade do tempo para cada."
```

```kotlin name=ideia.md
# Pergunte antes de receitar
Um bom médico pergunta antes.
Esclarecer, exemplo pequeno, força bruta com Big-O, padrão, "Can I go ahead and code this?", codar em voz alta, rodar à mão, tempo e espaço.
Não ordenado pede HashMap (mutableMapOf), O(n) de tempo e espaço; ordenado pede dois ponteiros, O(1) de espaço.
Travou aos 12 minutos? Faça bem a força bruta e diga onde otimizar.
Silêncio não deixa nada para anotar.
```

```cpp name=ideia.md
# Pergunte antes de receitar
Um bom médico pergunta antes de receitar.
Esclareça, exemplo pequeno, força bruta com Big-O, padrão, "Can I go ahead and code this?", código em voz alta, rodar à mão, tempo e espaço.
Não ordenado pede std::unordered_map: O(n) de tempo médio, O(n) de espaço; ordenado, dois ponteiros, O(1) de espaço.
Travou aos 12 minutos? Codifique bem a força bruta e diga onde otimizaria.
Silêncio não deixa nada para anotar.
```

```panel
kind = "table"
title = "Para onde vão os minutos"
caption = "Minutos ilustrativos: pergunte ao recrutador quantos problemas cabem."
header = ["Etapa", "1 problema (45 min)", "2 problemas (35 min)"]
rows = [
  ["Esclarecer", "4", "2"],
  ["Exemplo + força bruta", "5", "2"],
  ["Otimizar", "6", "junto"],
  ["Codar", "15", "9"],
  ["Testar + complexidade", "5", "3"],
]
```

## incidente-silencio.txt

{{quiz:c1-incident-1}}

## TwoSum.java

```java
import java.util.*;

public class TwoSum {
    // brute force: every pair, O(n^2)
    static long pairs(long n) {
        return n * (n - 1) / 2;
    }

    // one pass, O(n): look up the complement
    // BEFORE storing the current value
    static int[] twoSum(int[] nums, int target) {
        Map<Integer, Integer> seen = new HashMap<>();
        for (int i = 0; i < nums.length; i++) {
            Integer j = seen.get(target - nums[i]);
            if (j != null) return new int[] {j, i};
            seen.put(nums[i], i);
        }
        return new int[0]; // no pair
    }

    public static void main(String[] args) {
        int[] nums = {5, 9, 3, 7};
        System.out.println("example: " + Arrays
            .toString(twoSum(nums, 10)));
        // edge case: 5 must not pair with itself
        System.out.println("edge case: " + Arrays
            .toString(twoSum(new int[] {5, 1}, 10)));
        int n = 100_000;
        System.out.println("n=" + n + " brute force: "
            + pairs(n) + " pairs");
        System.out.println("n=" + n + " hash map: "
            + n + " lookups");
    }
}
```

```output
example: [2, 3]
edge case: []
n=100000 brute force: 4999950000 pairs
n=100000 hash map: 100000 lookups
```

```notes
5 = "Diga este número em voz alta: é a sua base de comparação."
14 = "Consulte antes de guardar, ou o 5 forma par com ele mesmo."
```

```python name=soma_dois.py
# força bruta: todos os pares, O(n^2)
def total_pares(n):
    return n * (n - 1) // 2


# uma passada, O(n): procure o complemento
# ANTES de guardar o valor atual
def soma_dois(nums, alvo):
    vistos = {}
    for i, x in enumerate(nums):
        j = vistos.get(alvo - x)
        if j is not None:
            return [j, i]
        vistos[x] = i
    return []  # nenhum par


nums = [5, 9, 3, 7]
print("exemplo:", soma_dois(nums, 10))
# caso de borda: o 5 não pode fazer par consigo mesmo
print("borda:", soma_dois([5, 1], 10))
n = 100_000
print(f"n={n} força bruta: {total_pares(n)} pares")
print(f"n={n} dicionário: {n} buscas")
```

```output
exemplo: [2, 3]
borda: []
n=100000 força bruta: 4999950000 pares
n=100000 dicionário: 100000 buscas
```

```notes
3 = "Sua baseline."
11 = "Busque antes de guardar."
```

```typescript name=soma-dois.ts
// força bruta: todos os pares, O(n^2)
function totalDePares(n: number): number {
  return (n * (n - 1)) / 2;
}

// uma passada, O(n): procure o complemento
// ANTES de guardar o valor atual
function somaDois(nums: number[], alvo: number): number[] {
  const vistos = new Map<number, number>();
  for (const [i, x] of nums.entries()) {
    const j = vistos.get(alvo - x);
    if (j !== undefined) return [j, i];
    vistos.set(x, i);
  }
  return []; // nenhum par
}

const nums = [5, 9, 3, 7];
console.log("exemplo:", somaDois(nums, 10));
// caso de borda: o 5 não pode fazer par consigo mesmo
console.log("borda:", somaDois([5, 1], 10));
const n = 100_000;
console.log(`n=${n} força bruta: ${totalDePares(n)} pares`);
console.log(`n=${n} Map: ${n} buscas`);
```

```output
exemplo: [ 2, 3 ]
borda: []
n=100000 força bruta: 4999950000 pares
n=100000 Map: 100000 buscas
```

```notes
3 = "Sua linha de base: diga."
12 = "Teste contra `undefined`: o índice 0 é uma posição válida, e é falso num `if`."
13 = "Guarde antes, e o 5 forma par consigo."
```

```go name=soma_dois.go
package main

import "fmt"

// força bruta: todos os pares, O(n^2)
func totalPares(n int) int {
	return n * (n - 1) / 2
}

// uma passada, O(n): procure o complemento
// ANTES de guardar o valor atual
func somaDois(nums []int, alvo int) []int {
	vistos := map[int]int{}
	for i, x := range nums {
		if j, ok := vistos[alvo-x]; ok {
			return []int{j, i}
		}
		vistos[x] = i
	}
	return nil // nenhum par
}

func main() {
	nums := []int{5, 9, 3, 7}
	fmt.Println("exemplo:", somaDois(nums, 10))
	// caso de borda: o 5 não pode fazer par consigo mesmo
	fmt.Println("borda:", somaDois([]int{5, 1}, 10))
	n := 100_000
	fmt.Println("n =", n, "força bruta:", totalPares(n), "pares")
	fmt.Println("n =", n, "mapa:", n, "buscas")
}
```

```output
exemplo: [2 3]
borda: []
n = 100000 força bruta: 4999950000 pares
n = 100000 mapa: 100000 buscas
```

```notes
7 = "Diga este número em voz alta: é a sua base de comparação."
15 = "Consulte antes de guardar, ou o 5 forma par com ele mesmo."
```

```kotlin name=soma_dois.kt
// força bruta: todos os pares, O(n^2)
fun pares(n: Long) = n * (n - 1) / 2

// uma passada, O(n): procure o complemento
// ANTES de guardar o valor atual
fun somaDois(nums: IntArray, alvo: Int): IntArray {
    val vistos = mutableMapOf<Int, Int>()
    for ((i, x) in nums.withIndex()) {
        val j = vistos[alvo - x]
        if (j != null) return intArrayOf(j, i)
        vistos[x] = i
    }
    return intArrayOf() // sem par
}

fun main() {
    val nums = intArrayOf(5, 9, 3, 7)
    println("exemplo: " + somaDois(nums, 10).contentToString())
    // borda: o 5 não pode formar par com ele mesmo
    println("borda: "
        + somaDois(intArrayOf(5, 1), 10).contentToString())
    val n = 100_000
    println("n=$n força bruta: ${pares(n.toLong())} pares")
    println("n=$n hash map: $n buscas")
}
```

```output
exemplo: [2, 3]
borda: []
n=100000 força bruta: 4999950000 pares
n=100000 hash map: 100000 buscas
```

```notes
2 = "Diga este número em voz alta: é a sua base de comparação."
9 = "A consulta ao map dá `Int?`: só `null` quer dizer não visto, então o índice 0 é uma resposta válida."
11 = "Consulte antes de guardar, ou o 5 forma par com ele mesmo."
```

```cpp name=soma_dois.cpp
#include <print>
#include <span>
#include <unordered_map>
#include <vector>

// força bruta: todo par, O(n^2)
constexpr long long pares(long long n) { return n * (n - 1) / 2; }

// uma passada, O(n): procure o complemento
// ANTES de guardar o valor atual
std::vector<int> dois_somam(std::span<const int> nums, int alvo) {
    std::unordered_map<int, int> vistos;
    for (int i = 0; i < std::ssize(nums); ++i) {
        auto it = vistos.find(alvo - nums[i]);
        if (it != vistos.end()) {
            return {it->second, i};
        }
        vistos.emplace(nums[i], i);
    }
    return {}; // nenhum par
}

int main() {
    const std::vector<int> nums{5, 9, 3, 7};
    std::println("exemplo: {}", dois_somam(nums, 10));
    // caso de borda: o 5 não pode formar par consigo mesmo
    std::println("caso de borda: {}", dois_somam(std::vector{5, 1}, 10));
    const int n = 100'000;
    std::println("n={} força bruta: {} pares", n, pares(n));
    std::println("n={} hash map: {} consultas", n, n);
}
```

```output
exemplo: [2, 3]
caso de borda: []
n=100000 força bruta: 4999950000 pares
n=100000 hash map: 100000 consultas
```

```notes
7 = "Diga este número em voz alta: é a sua base de comparação."
14 = "`find` devolve um iterador; `vistos[x]` insere a chave ausente com 0, o mesmo valor de um achado real no índice 0."
18 = "Consulte antes de guardar, ou o 5 forma par com ele mesmo."
```

```panel
kind = "list"
title = "Perguntas que mudam o algoritmo"
items = [
  "A entrada é ordenada? (dois ponteiros, O(1) de espaço)",
  "Duplicatas ou negativos?",
  "Entrada vazia ou sem resposta: o que devolvo?",
  "Qual o tamanho de n? (já é Big-O)",
  "Posso modificar a entrada?",
]
```

# Ouvir o padrão no enunciado

- Uma palavra do enunciado nomeia o padrão: trecho contíguo, par ordenado, menos passos, k maiores, "a menor capacidade que...".
- Top k é um heap de mínimo limitado a k: O(m log k), e o topo é o pior dos melhores.
- Busca binária na resposta exige condição monotônica, não entrada ordenada.
- Um comparator nunca devolve a - b: pode estourar.

## TopK.java

```java
import java.util.*;

public class TopK {
    static List<String> topK(List<String> sales, int k) {
        Map<String, Integer> counts = new HashMap<>();
        for (String p : sales)
            counts.merge(p, 1, Integer::sum);
        // min-heap: ties broken by name, stable output
        Comparator<Map.Entry<String, Integer>> worst =
            Map.Entry.<String, Integer>comparingByValue()
                .thenComparing(Map.Entry
                    .<String, Integer>comparingByKey()
                    .reversed());
        var heap = new PriorityQueue<>(worst);
        for (var e : counts.entrySet()) {
            heap.offer(e);
            if (heap.size() > k) heap.poll();
        }
        LinkedList<String> top = new LinkedList<>();
        while (!heap.isEmpty())
            top.addFirst(heap.poll().getKey());
        return top;
    }

    public static void main(String[] args) {
        var sales = List.of("pao", "cafe", "pao", "leite",
            "cafe", "pao", "cafe", "suco");
        System.out.println(topK(sales, 2));
    }
}
```

```output
[cafe, pao]
```

```notes
7 = "Conta em uma linha, sem containsKey."
9 = "Comparador pronto, não a - b: a subtração estoura perto dos limites do int e inverte a ordem."
10 = "Heap de mínimo por padrão; empate resolvido pelo nome, para a saída ser estável."
17 = "O heap nunca passa de k: O(m log k)."
```

```python name=top_k.py
import heapq
from collections import Counter


def mais_vendidos(vendas, k):
    contagens = Counter(vendas)
    # mais vendido primeiro, empate pelo nome: saída estável
    melhores = heapq.nsmallest(
        k,
        contagens.items(),
        key=lambda item: (-item[1], item[0]))
    return [nome for nome, _ in melhores]


vendas = ["pao", "cafe", "pao", "leite",
          "cafe", "pao", "cafe", "suco"]
print(mais_vendidos(vendas, 2))

# o heapq é um min-heap: menor[0] é sempre o menor
menor = [30, 10, 20]
heapq.heapify(menor)
print("topo:", menor[0])
```

```output
['cafe', 'pao']
topo: 10
```

```notes
6 = "Conta em uma linha, sem testar se a chave existe."
8 = "`nsmallest` guarda só k itens num heap: O(m log k)."
11 = "`key` diz pelo que ordenar. Não há subtração de comparador, e `int` não estoura."
```

```typescript name=mais-vendidos.ts
type Entrada = [nome: string, total: number];

// negativo: a vende pior que b
function comparar(a: Entrada, b: Entrada): number {
  if (a[1] !== b[1]) return a[1] < b[1] ? -1 : 1;
  return a[0] < b[0] ? 1 : -1; // empate pelo nome, saída estável
}

// sem heap na biblioteca padrão: um pequeno
function inserir(heap: Entrada[], entrada: Entrada): void {
  let i = heap.push(entrada) - 1;
  while (i > 0) {
    const pai = (i - 1) >> 1;
    if (comparar(heap[i], heap[pai]) > 0) break;
    [heap[i], heap[pai]] = [heap[pai], heap[i]];
    i = pai;
  }
}

function remover(heap: Entrada[]): Entrada {
  const raiz = heap[0];
  const ultima = heap.pop()!;
  if (heap.length === 0) return raiz;
  heap[0] = ultima;
  let i = 0;
  for (;;) {
    let menor = i;
    for (const filho of [2 * i + 1, 2 * i + 2]) {
      if (filho < heap.length &&
          comparar(heap[filho], heap[menor]) < 0) menor = filho;
    }
    if (menor === i) return raiz;
    [heap[i], heap[menor]] = [heap[menor], heap[i]];
    i = menor;
  }
}

function maisVendidos(vendas: string[], k: number): string[] {
  const contagens = new Map<string, number>();
  for (const p of vendas)
    contagens.set(p, (contagens.get(p) ?? 0) + 1);
  const heap: Entrada[] = [];
  for (const entrada of contagens) {
    inserir(heap, entrada);
    if (heap.length > k) remover(heap);
  }
  const topo: string[] = [];
  while (heap.length > 0) topo.unshift(remover(heap)[0]);
  return topo;
}

const vendas = ["pao", "cafe", "pao", "leite",
  "cafe", "pao", "cafe", "suco"];
console.log(maisVendidos(vendas, 2));
```

```output
[ 'cafe', 'pao' ]
```

```notes
5 = "Um number do JS não dá a volta como um int; comparar ainda segue a regra acima."
10 = "O menor segundo `comparar` fica no índice 0: o pior dos melhores."
41 = "Uma chave ausente é lida como `undefined`, e o `?? 0` começa a contagem."
45 = "O heap nunca passa de k: O(m log k)."
```

```go name=mais_vendidos.go
package main

import (
	"cmp"
	"container/heap"
	"fmt"
)

type item struct {
	nome  string
	total int
}

// a raiz do heap é o pior dos melhores
type piorPrimeiro []item

func (h piorPrimeiro) Len() int      { return len(h) }
func (h piorPrimeiro) Swap(i, j int) { h[i], h[j] = h[j], h[i] }
func (h piorPrimeiro) Less(i, j int) bool {
	// empate pelo nome, saída estável
	return cmp.Or(cmp.Compare(h[i].total, h[j].total),
		cmp.Compare(h[j].nome, h[i].nome)) < 0
}
func (h *piorPrimeiro) Push(x any) { *h = append(*h, x.(item)) }
func (h *piorPrimeiro) Pop() any {
	antigo := *h
	ultimo := antigo[len(antigo)-1]
	*h = antigo[:len(antigo)-1]
	return ultimo
}

func maisVendidos(vendas []string, k int) []string {
	contagens := map[string]int{}
	for _, p := range vendas {
		contagens[p]++
	}
	h := &piorPrimeiro{}
	for nome, total := range contagens {
		heap.Push(h, item{nome, total})
		if h.Len() > k {
			heap.Pop(h)
		}
	}
	topo := make([]string, h.Len())
	for i := len(topo) - 1; i >= 0; i-- {
		topo[i] = heap.Pop(h).(item).nome
	}
	return topo
}

func main() {
	vendas := []string{"pao", "cafe", "pao", "leite",
		"cafe", "pao", "cafe", "suco"}
	fmt.Println(maisVendidos(vendas, 2))
}
```

```output
[cafe pao]
```

```notes
15 = "O `container/heap` mantém no índice 0 o item que o `Less` põe primeiro."
21 = "`cmp.Compare`, não a - b: a subtração pode estourar e inverter a ordem."
35 = "Uma chave ausente é lida como 0, então uma linha conta."
40 = "O heap nunca passa de k: O(m log k)."
```

```kotlin name=mais_vendidos.kt
import java.util.PriorityQueue

fun maisVendidos(vendas: List<String>, k: Int): List<String> {
    val contagem = vendas.groupingBy { it }.eachCount()
    // heap de mínimo: empate pelo nome, saída estável
    val pior = compareBy<Map.Entry<String, Int>> { it.value }
        .thenByDescending { it.key }
    val heap = PriorityQueue(pior)
    for (entrada in contagem.entries) {
        heap.add(entrada)
        if (heap.size > k) heap.poll()
    }
    val topo = ArrayDeque<String>()
    while (heap.isNotEmpty()) topo.addFirst(heap.poll().key)
    return topo
}

fun main() {
    val vendas = listOf("pao", "cafe", "pao", "leite",
        "cafe", "pao", "cafe", "suco")
    println(maisVendidos(vendas, 2))
}
```

```output
[cafe, pao]
```

```notes
4 = "Conta em uma linha, sem testar se a chave existe."
6 = "Comparador pronto, não a - b: a subtração estoura perto dos limites do Int e inverte a ordem."
8 = "`java.util.PriorityQueue` é um heap de mínimo por padrão; o empate é resolvido pelo nome, para a saída ser estável."
11 = "O heap nunca passa de k: O(m log k)."
```

```cpp name=mais_vendidos.cpp
#include <print>
#include <queue>
#include <span>
#include <string>
#include <tuple>
#include <unordered_map>
#include <utility>
#include <vector>

using Item = std::pair<std::string, int>;

std::vector<std::string> mais_vendidos(std::span<const std::string> vendas, std::size_t k) {
    std::unordered_map<std::string, int> contagem;
    for (const auto& produto : vendas) {
        ++contagem[produto];
    }
    // quem é melhor vem "antes": o topo do heap é o pior
    auto melhor = [](const Item& a, const Item& b) {
        return std::tie(b.second, a.first) < std::tie(a.second, b.first);
    };
    std::priority_queue<Item, std::vector<Item>, decltype(melhor)> heap;
    for (const auto& item : contagem) {
        heap.emplace(item);
        if (heap.size() > k) {
            heap.pop();
        }
    }
    std::vector<std::string> topo;
    while (!heap.empty()) {
        topo.insert(topo.begin(), heap.top().first);
        heap.pop();
    }
    return topo;
}

int main() {
    const std::vector<std::string> vendas{"pao",  "cafe", "pao",  "leite",
                                          "cafe", "pao",  "cafe", "suco"};
    std::println("{}", mais_vendidos(vendas, 2));
}
```

```output
["cafe", "pao"]
```

```notes
15 = "`operator[]` cria a chave com 0 se ela não existe, então contar é uma linha."
19 = "`std::tie` compara par a par, sem `a - b`: a subtração estoura perto dos limites do `int`."
21 = "`std::priority_queue` é um heap de máximo: o comparador decide o que fica no topo."
24 = "O heap nunca passa de k: O(m log k)."
```

```panel
kind = "table"
title = "Sinal no enunciado, padrão"
caption = "O mecanismo de cada padrão está no Dojo; aqui é reconhecer sob pressão."
header = ["Sinal no enunciado", "Padrão"]
rows = [
  ["trecho contíguo, janela de k", "janela deslizante"],
  ["ordenado, par que soma", "dois ponteiros"],
  ["menos passos · explorar todos os caminhos", "BFS (Breadth-First Search, Busca em Largura) · DFS (Depth-First Search, Busca em Profundidade)"],
  ["os k maiores, os k mais frequentes", "heap"],
  ["\"a menor capacidade que...\"", "busca binária na resposta (o teste \"serve?\" vira de não para sim uma vez só)"],
  ["\"de quantas formas\", mínimo com subproblemas repetidos", "DP (Dynamic Programming, Programação Dinâmica)"],
  ["grupos que se juntam", "union-find"],
  ["\"liste todas\"", "backtracking"],
]
```

```panel
kind = "list"
title = "A estrutura vem junto"
items = [
  "\"Já vi isso?\": hash map",
  "Fila da BFS: ArrayDeque do Java",
  "\"O menor agora\": heap",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Provar: Big-O, invariante e testes

- Janela deslizante é O(n): cada índice entra e sai uma vez, então o while dentro do for soma O(2n).
- "Can you do better?" Não, se todo elemento precisa ser lido.
- A pilha de chamadas é espaço: DFS recursiva custa O(h), O(n) numa árvore degenerada.
- Rodar à mão prova um exemplo; o invariante prova toda entrada; o teste aleatório contra a força bruta acha o que ninguém pensou.

## Window.java

```java
import java.util.*;

public class Window {
    public static void main(String[] args) {
        int[] ids = {7, 3, 7, 2, 5, 3, 8};
        Map<Integer, Integer> last = new HashMap<>();
        int start = 0, best = 0, moved = 0;
        for (int end = 0; end < ids.length; end++) {
            Integer seen = last.get(ids[end]);
            if (seen != null && seen >= start) {
                moved += seen + 1 - start;
                start = seen + 1;
            }
            last.put(ids[end], end);
            best = Math.max(best, end - start + 1);
        }
        System.out.println("longest: " + best);
        System.out.println("start advanced " + moved
            + " positions in total (<= n = "
            + ids.length + ")");
    }
}
```

```output
longest: 5
start advanced 2 positions in total (<= n = 7)
```

```notes
9 = "seen é um objeto Integer: >= desembrulha para int, mas == entre dois Integer compara referências, e o cache só vai de -128 a 127."
10 = "O invariante: [start, end] nunca tem repetição. A segunda checagem impede o start de voltar."
11 = "O início só anda para frente: no máximo n na execução toda, então O(n), não O(n²)."
```

```python name=janela.py
ids = [7, 3, 7, 2, 5, 3, 8]
ultima = {}
inicio = melhor = andou = 0
for fim, item in enumerate(ids):
    vista = ultima.get(item)
    if vista is not None and vista >= inicio:
        andou += vista + 1 - inicio
        inicio = vista + 1
    ultima[item] = fim
    melhor = max(melhor, fim - inicio + 1)
print("mais longa:", melhor)
print(f"inicio avançou {andou} posições no total"
      f" (<= n = {len(ids)})")
```

```output
mais longa: 5
inicio avançou 2 posições no total (<= n = 7)
```

```notes
6 = "`get` devolve `None` para um id novo. Teste `is not None`: a posição 0 é válida e também é falsa."
8 = "O invariante: [inicio, fim] nunca tem repetido. A segunda condição impede o inicio de voltar."
7 = "O inicio só avança: no máximo n na execução inteira, por isso O(n), não O(n²)."
```

```typescript name=janela.ts
const ids = [7, 3, 7, 2, 5, 3, 8];
const ultima = new Map<number, number>();
let inicio = 0, melhor = 0, andou = 0;
for (const [fim, id] of ids.entries()) {
  const vista = ultima.get(id);
  if (vista !== undefined && vista >= inicio) {
    andou += vista + 1 - inicio;
    inicio = vista + 1;
  }
  ultima.set(id, fim);
  melhor = Math.max(melhor, fim - inicio + 1);
}
console.log("mais longa:", melhor);
console.log(`inicio avançou ${andou} posições no total`
  + ` (<= n = ${ids.length})`);
```

```output
mais longa: 5
inicio avançou 2 posições no total (<= n = 7)
```

```notes
6 = "A posição 0 é válida e é falsa num `if`, então compare com `undefined`. A segunda checagem impede o inicio de voltar."
8 = "O inicio só avança: no máximo n na execução inteira, por isso O(n), não O(n²)."
11 = "O invariante: [inicio, fim] nunca tem repetido."
```

```go name=janela.go
package main

import "fmt"

func main() {
	ids := []int{7, 3, 7, 2, 5, 3, 8}
	ultima := map[int]int{}
	inicio, melhor, andou := 0, 0, 0
	for fim, id := range ids {
		if vista, ok := ultima[id]; ok && vista >= inicio {
			andou += vista + 1 - inicio
			inicio = vista + 1
		}
		ultima[id] = fim
		melhor = max(melhor, fim-inicio+1)
	}
	fmt.Println("mais longa:", melhor)
	fmt.Printf("inicio avançou %d posições no total (<= n = %d)\n",
		andou, len(ids))
}
```

```output
mais longa: 5
inicio avançou 2 posições no total (<= n = 7)
```

```notes
10 = "Uma chave ausente dá 0, uma posição válida: teste o `ok`. A segunda checagem impede o início de voltar."
12 = "O início só anda para frente: no máximo n na execução toda, então O(n), não O(n²)."
15 = "O invariante: [inicio, fim] nunca tem repetição."
```

```kotlin name=janela.kt
fun main() {
    val ids = intArrayOf(7, 3, 7, 2, 5, 3, 8)
    val ultimo = mutableMapOf<Int, Int>()
    var inicio = 0
    var melhor = 0
    var andou = 0
    for ((fim, id) in ids.withIndex()) {
        val visto = ultimo[id]
        if (visto != null && visto >= inicio) {
            andou += visto + 1 - inicio
            inicio = visto + 1
        }
        ultimo[id] = fim
        melhor = maxOf(melhor, fim - inicio + 1)
    }
    println("mais longa: $melhor")
    println("inicio avançou $andou posições no total"
        + " (<= n = ${ids.size})")
}
```

```output
mais longa: 5
inicio avançou 2 posições no total (<= n = 7)
```

```notes
8 = "`ultimo[id]` é `null` para um id novo; depois do teste `!= null`, o Kotlin faz smart cast de `visto` para `Int`."
9 = "O invariante: a janela [inicio, fim] nunca tem repetição. A segunda checagem impede o inicio de voltar."
11 = "O inicio só avança: no máximo n na execução inteira, por isso O(n), não O(n²)."
```

```cpp name=janela.cpp
#include <algorithm>
#include <print>
#include <unordered_map>
#include <vector>

int main() {
    const std::vector<int> ids{7, 3, 7, 2, 5, 3, 8};
    std::unordered_map<int, int> ultimo;
    int inicio = 0;
    int maior = 0;
    int andou = 0;
    for (int fim = 0; fim < std::ssize(ids); ++fim) {
        auto visto = ultimo.find(ids[fim]);
        if (visto != ultimo.end() && visto->second >= inicio) {
            andou += visto->second + 1 - inicio;
            inicio = visto->second + 1;
        }
        ultimo[ids[fim]] = fim;
        maior = std::max(maior, fim - inicio + 1);
    }
    std::println("mais longa: {}", maior);
    std::println("o início avançou {} posições ao todo (<= n = {})", andou, ids.size());
}
```

```output
mais longa: 5
o início avançou 2 posições ao todo (<= n = 7)
```

```notes
13 = "O `find` não insere nada: id novo volta como `end()`."
14 = "O invariante: [início, fim] nunca tem repetição. A segunda checagem impede o início de voltar."
15 = "O início só anda para frente: no máximo n na execução toda, então O(n), não O(n²)."
```

```panel
kind = "list"
title = "Diga em voz alta"
items = [
  "Each index enters and leaves the window once, so it's O(n).",
  "We can't beat O(n): we must read every element.",
  "The invariant is: the window never has a repeat.",
  "Recursão também gasta espaço: um quadro na pilha de chamadas por nível.",
]
```

## incidente-oraculo.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- A cadeia do two sum: hash map, depois dois ponteiros, depois partição por faixa para 200 GB, depois pré-processamento para muitas consultas.
- Top k com 1 TB: particionar pelo hash do produto, contar, heap de mínimo local, juntar os tops.
- Um hash map é O(1) esperado, não pior caso; no Java, ArrayDeque vence Stack e LinkedList.

## ideia.md

```md
# A cadeia do two sum
Não ordenado: hash map, O(n) de tempo, O(n) de espaço.
Ordenado: dois ponteiros, O(n) de tempo, O(1) de espaço.
200 GB: particionar por FAIXA de valor, ou ordenação externa mais dois ponteiros.
Milhões de consultas: pré-processe uma vez. Pergunte n e o volume antes de escolher.
```

```notes
4 = "Partição por hash serve para top k (mesma chave, mesmo bucket), aqui não: x e o complemento precisam se encontrar."
```

```panel
kind = "flow"
title = "Cadeia de follow-ups"
steps = [
  "não ordenado: hash map O(n)",
  "ordenado: dois ponteiros, O(1) de espaço",
  ["200 GB: partição por faixa", "x e alvo − x se encontram em 1 ou 2 buckets conhecidos"],
  ["milhões de consultas", "ordene uma vez, responda muitas"],
]
```

## incidente-1tb.txt

{{quiz:c4-incident-1}}

## java-que-repara.md

```md
# Detalhes de Java que reparam
HashMap é O(1) esperado, não pior caso. Desde o Java 8, um bucket com 8 entradas vira árvore se a tabela tem 64+ posições: O(log n) por operação com chaves comparáveis.
ArrayDeque no lugar de Stack (legada, sincronizada) e LinkedList (um nó por item): array circular, boa localidade. Não aceita null.
Formatos mudam: pergunte ao recrutador. Em rodadas com assistente de IA (relatos não oficiais da Meta): leia o código pelos testes, decomponha antes de pedir, revise em voz alta o que a IA gera, prove com teste.
```

```python name=detalhes_python.py
# Detalhes de Python que reparam
from collections import deque

# dict e set: O(1) em média, não é promessa.
# O hash só escolhe onde começar a procurar;
# é o __eq__ que decide qual chave guardada é a certa.
vistos = {}

# list: append() e pop() no FIM são O(1).
# Mexer no começo desloca todos os outros itens.
# deque: O(1) nas duas pontas.
fila = deque()

# Formatos mudam: pergunte ao recrutador. Em rodadas com
# assistente de IA (relatos não oficiais da Meta):
# leia o código pelos testes, decomponha antes de pedir,
# revise em voz alta o que a IA gera, prove com teste.
```

```typescript name=detalhes-ts.ts
// Detalhes de TypeScript que reparam

// Map e Set: a spec só pede acesso melhor que linear em
// média; no V8 são tabelas hash, O(1) em média.
// Uma chave que é objeto casa por referência.
const vistos = new Map<number, number>();

// array: push() e pop() no FIM são O(1) amortizado.
// shift() pode mover todos os outros itens, e não há
// deque embutido: a fila da BFS guarda um índice de início.
const fila: number[] = [];

// number é float de 64 bits: inteiros exatos até 2^53.

// Formatos mudam: pergunte ao recrutador. Em rodadas com
// assistente de IA (relatos não oficiais da Meta):
// leia o código pelos testes, decomponha antes de pedir,
// revise em voz alta o que a IA gera, prove com teste.
```

```go name=detalhes_go.go
// Detalhes de Go que reparam
package main

// map: O(1) em média, não é promessa. Cada map faz o hash
// com a própria semente aleatória, e desde o Go 1.24 é uma
// Swiss Table. A ordem de iteração é aleatória de propósito.
var vistos map[int]int // nil: ler funciona, escrever dá panic

// slice: append e corte no FIM são O(1) amortizado.
// Os itens ficam lado a lado na memória: boa localidade.
var pilha []int

// container/list aloca um nó por item.

// Formatos mudam: pergunte ao recrutador. Em rodadas com
// assistente de IA (relatos não oficiais da Meta):
// leia o código pelos testes, decomponha antes de pedir,
// revise em voz alta o que a IA gera, prove com teste.
```

```kotlin name=detalhes_kotlin.kt
// Detalhes de Kotlin que eles notam

// mutableMapOf() é um LinkedHashMap na JVM: O(1)
// esperado, não no pior caso, e itera na ordem em que
// as chaves foram inseridas.
val vistos = mutableMapOf<Int, Int>()

// ArrayDeque (kotlin.collections) no lugar de
// java.util.Stack (legado, sincronizado) e LinkedList
// (um nó por item): array circular com boa localidade.
val fila = ArrayDeque<Int>()

// Formatos mudam: pergunte ao recrutador. Em rodadas com
// IA (relatos não oficiais da Meta):
// leia o código pelos testes, decomponha antes do prompt,
// revise em voz alta o que a IA escreve, prove com um teste.
```

```cpp name=detalhes_cpp.cpp
// Detalhes de C++ que reparam

// std::unordered_map é O(1) em média, não no pior caso:
// um hash ruim põe todas as chaves num bucket, O(n).
// Um rehash invalida iteradores, não referências.
std::unordered_map<int, int> vistos;

// std::vector e std::deque guardam itens em blocos:
// boa localidade. std::list aloca um nó por item.
// std::stack é um adaptador sobre std::deque.
std::deque<int> fila;

// Formatos mudam: pergunte ao recrutador. Em rodadas com
// assistente de IA (relatos não oficiais da Meta): leia o
// código pelos testes, decomponha antes de pedir, revise
// em voz alta o que a IA gera, prove com teste.
```

```panel
kind = "table"
title = "Formato, como se preparar"
header = ["Formato", "Como se preparar"]
rows = [
  ["Live coding", "este roteiro, em voz alta"],
  ["Teste online", "treine contra o relógio; casos de borda primeiro"],
  ["Take-home", "testes, README curto, trade-offs"],
  ["Rodada com IA", "decompor, revisar, provar"],
]
```
