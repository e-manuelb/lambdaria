+++
title = "Pesquisa em largura e Dijkstra"
npc = "Cartógrafo Arestides"
hello = [
  "Cada sala da torre é uma bolinha, cada escada uma linha.",
  "Quer o caminho com menos escadas? Procure em ondas, como no lago.",
]
after = "Menos passos e menor custo são perguntas diferentes. Não confunda."

[techniques.bfs-queue]
name = "BFS com fila"
desc = "Para o caminho com menos passos, use fila: todos os vizinhos de 1º grau saem antes dos de 2º."

[techniques.mark-visited]
name = "Marcar visitados"
desc = "Marque quem já entrou na busca, senão o trabalho se repete e um ciclo vira loop infinito."

[techniques.bellman-ford]
name = "Bellman-Ford nos negativos"
desc = "Com aresta de peso negativo o Dijkstra erra; o Bellman-Ford relaxa todas as arestas e acerta."
+++

# O grafo é um Map, a BFS anda em ondas

- Em Java, o grafo é uma lista de adjacência: um Map de cada nó para os vizinhos, com O(V + E) de memória.
- A BFS tira da frente de um ArrayDeque e anda em ondas, então o 1º alcance é o caminho com menos arestas.
- Com pollLast vira DFS, sem garantir o mais próximo. Sem Set de vistos, um ciclo não termina.

## ideia.md

```md
# O grafo é um Map, a BFS anda em ondas
- Em Java, o grafo é um `Map<String, List<String>>`: cada nó aponta para os vizinhos. É a **lista de adjacência**.
- A **BFS** (Breadth-First Search, Busca em Largura) usa uma fila **FIFO** (First In, First Out, primeiro a entrar, primeiro a sair): `ArrayDeque` com `addLast` e `pollFirst`.
- Ela anda em ondas: distância 1, depois 2. O 1º alcance de um nó é o caminho com **menos arestas**.
- Tirar do fim (`pollLast`) vira pilha: a **DFS** (Depth-First Search, Busca em Profundidade), sem garantir o mais perto.
- Um `Set` de vistos evita trabalho em dobro e laço infinito. Custo **O(V + E)**: V nós, E arestas.
```

```notes
4 = "Map de pais: cada nó guarda quem o trouxe, e o caminho sai de trás para frente."
```

```panel
kind = "table"
title = "Lista ou matriz de adjacência"
caption = "Nós de 0 a n − 1: `List<List<Integer>>`."
header = ["", "Lista", "Matriz V × V"]
rows = [
  ["Memória", "O(V + E)", "O(V²), sempre"],
  ["Há aresta de u para v?", "percorre os vizinhos de u", "O(1)"],
  ["Listar vizinhos", "só os que existem", "varre V células"],
  ["Compensa", "quase sempre (grafo esparso)", "grafo pequeno ou denso"],
]
```

## Vendedor.java

```java
import java.util.*;

public class Vendedor {
    static Map<String, List<String>> grafo = Map.of(
        "voce", List.of("alice", "bob", "claire"),
        "alice", List.of("peggy"),
        "bob", List.of("anuj", "peggy"),
        "claire", List.of("thom", "jonny"),
        "anuj", List.of(), "peggy", List.of(),
        "thom", List.of(), "jonny", List.of());
    // alice é amiga direta; thom, de 2º grau
    static Set<String> vende = Set.of("alice", "thom");

    static String procura(boolean fila) {
        Deque<String> espera =
            new ArrayDeque<>(grafo.get("voce"));
        Set<String> vistos = new HashSet<>();
        while (!espera.isEmpty()) {
            String p = fila ? espera.pollFirst()
                            : espera.pollLast();
            if (!vistos.add(p)) continue; // já vi
            if (vende.contains(p)) return p;
            espera.addAll(grafo.get(p));
        }
        return "ninguém";
    }

    public static void main(String[] args) {
        System.out.println("fila (BFS):  "
            + procura(true));
        System.out.println("pilha (DFS): "
            + procura(false));
    }
}
```

```output
fila (BFS):  alice
pilha (DFS): thom
```

```notes
19 = "A única diferença entre BFS e DFS: tirar da frente (fila) ou do fim (pilha)."
21 = "Marca ao tirar: peggy, amiga de alice e de bob, entra duas vezes na fila. Marcar ao enfileirar evita."
```

```rust name=vendedor.rs
use std::collections::{HashMap, HashSet, VecDeque};

fn procura<'a>(
    grafo: &HashMap<&'a str, Vec<&'a str>>,
    vende: &HashSet<&str>,
    fila: bool,
) -> &'a str {
    let mut espera: VecDeque<&str> = grafo["voce"].iter().copied().collect();
    let mut vistos = HashSet::new();
    while let Some(p) = if fila { espera.pop_front() } else { espera.pop_back() } {
        if !vistos.insert(p) {
            continue; // ja vi
        }
        if vende.contains(p) {
            return p;
        }
        espera.extend(&grafo[p]);
    }
    "ninguem"
}

fn main() {
    let grafo = HashMap::from([
        ("voce", vec!["alice", "bob", "claire"]),
        ("alice", vec!["peggy"]),
        ("bob", vec!["anuj", "peggy"]),
        ("claire", vec!["thom", "jonny"]),
        ("anuj", vec![]),
        ("peggy", vec![]),
        ("thom", vec![]),
        ("jonny", vec![]),
    ]);
    // alice e amiga direta; thom, de 2o grau
    let vende = HashSet::from(["alice", "thom"]);

    println!("fila (BFS):  {}", procura(&grafo, &vende, true));
    println!("pilha (DFS): {}", procura(&grafo, &vende, false));
}
```

```output
fila (BFS):  alice
pilha (DFS): thom
```

```notes
10 = "A única diferença entre BFS e DFS: tirar da frente (fila) ou do fim (pilha)."
11 = "Marca ao tirar: peggy, amiga de alice e de bob, entra duas vezes na fila. Marcar ao enfileirar evita."
```

```python name=vendedor.py
from collections import deque

grafo = {
    "voce": ["alice", "bob", "claire"],
    "alice": ["peggy"],
    "bob": ["anuj", "peggy"],
    "claire": ["thom", "jonny"],
    "anuj": [], "peggy": [], "thom": [], "jonny": [],
}
# alice é amiga direta; thom, de 2º grau
vende = {"alice", "thom"}


def procura(fila):
    espera = deque(grafo["voce"])
    vistos = set()
    while espera:
        p = espera.popleft() if fila else espera.pop()
        if p in vistos:
            continue  # já visto
        vistos.add(p)
        if p in vende:
            return p
        espera.extend(grafo[p])
    return "ninguém"


print(f"fila (BFS):  {procura(True)}")
print(f"pilha (DFS): {procura(False)}")
```

```output
fila (BFS):  alice
pilha (DFS): thom
```

```notes
18 = "Da frente é BFS; do fim seria DFS."
21 = "Marca na saída: peggy entra duas vezes na fila."
```

```go name=vendedor.go
package main

import (
	"fmt"
	"slices"
)

var grafo = map[string][]string{
	"voce":  {"alice", "bob", "clara"},
	"alice": {"peggy"},
	"bob":   {"anuj", "peggy"},
	"clara": {"thom", "jonny"},
}

// alice e amiga direta; thom, de 2o grau
var vende = map[string]bool{"alice": true, "thom": true}

func procurar(fila bool) string {
	espera := slices.Clone(grafo["voce"])
	vistos := map[string]bool{}
	for len(espera) > 0 {
		var p string
		if fila {
			p, espera = espera[0], espera[1:]
		} else {
			fim := len(espera) - 1
			p, espera = espera[fim], espera[:fim]
		}
		if vistos[p] {
			continue // ja visto
		}
		vistos[p] = true
		if vende[p] {
			return p
		}
		espera = append(espera, grafo[p]...)
	}
	return "ninguem"
}

func main() {
	fmt.Println("fila (BFS):", procurar(true))
	fmt.Println("pilha (DFS):", procurar(false))
}
```

```output
fila (BFS): alice
pilha (DFS): thom
```

```notes
24 = "BFS tira da frente (fila); DFS, do fim (pilha)."
29 = "peggy entra duas vezes: marcar ao enfileirar evita."
```

```typescript name=vendedor.ts
const grafo = new Map<string, string[]>([
  ["voce", ["alice", "bob", "claire"]],
  ["alice", ["peggy"]],
  ["bob", ["anuj", "peggy"]],
  ["claire", ["thom", "jonny"]],
]);
// alice e amiga direta; thom, de 2o grau
const vende = new Set(["alice", "thom"]);

function procura(usaFila: boolean): string {
  const espera = [...grafo.get("voce")!];
  const vistos = new Set<string>();
  while (espera.length > 0) {
    const p = usaFila ? espera.shift()! : espera.pop()!;
    if (vistos.has(p)) continue; // ja vi
    vistos.add(p);
    if (vende.has(p)) return p;
    espera.push(...(grafo.get(p) ?? []));
  }
  return "ninguem";
}

console.log(`fila (BFS):  ${procura(true)}`);
console.log(`pilha (DFS): ${procura(false)}`);
```

```output
fila (BFS):  alice
pilha (DFS): thom
```

```notes
14 = "BFS tira da frente; DFS, do fim."
15 = "Marca ao tirar: peggy entra duas vezes."
```

```kotlin name=vendedor.kt
val grafo = mapOf(
    "voce" to listOf("alice", "bob", "claire"),
    "alice" to listOf("peggy"),
    "bob" to listOf("anuj", "peggy"),
    "claire" to listOf("thom", "jonny"),
    "anuj" to listOf(), "peggy" to listOf(),
    "thom" to listOf(), "jonny" to listOf(),
)
// alice é amiga direta; thom, de 2º grau
val vende = setOf("alice", "thom")

fun procura(fila: Boolean): String {
    val espera = ArrayDeque(grafo.getValue("voce"))
    val vistos = mutableSetOf<String>()
    while (espera.isNotEmpty()) {
        val p = if (fila) espera.removeFirst()
                else espera.removeLast()
        if (!vistos.add(p)) continue // já vi
        if (p in vende) return p
        espera.addAll(grafo.getValue(p))
    }
    return "ninguém"
}

fun main() {
    println("fila (BFS):  ${procura(true)}")
    println("pilha (DFS): ${procura(false)}")
}
```

```output
fila (BFS):  alice
pilha (DFS): thom
```

```notes
16 = "A única diferença entre BFS e DFS: tirar da frente (fila) ou do fim (pilha)."
18 = "Marca ao tirar: peggy, amiga de alice e de bob, entra duas vezes na fila. Marcar ao enfileirar evita."
```

```php name=vendedor.php
<?php

declare(strict_types=1);

const GRAFO = [
    "voce" => ["alice", "bob", "claire"],
    "alice" => ["peggy"],
    "bob" => ["anuj", "peggy"],
    "claire" => ["thom", "jonny"],
    "anuj" => [], "peggy" => [],
    "thom" => [], "jonny" => [],
];
// alice é amiga direta; thom, de 2º grau
const VENDE = ["alice" => true, "thom" => true];

function buscar(bool $usaFila): string
{
    $fila = new SplQueue();
    foreach (GRAFO["voce"] as $amigo) {
        $fila->push($amigo);
    }
    $vistos = [];
    while (!$fila->isEmpty()) {
        $p = $usaFila ? $fila->shift() : $fila->pop();
        if (isset($vistos[$p])) {
            continue; // já visto
        }
        $vistos[$p] = true;
        if (isset(VENDE[$p])) {
            return $p;
        }
        foreach (GRAFO[$p] as $amigo) {
            $fila->push($amigo);
        }
    }
    return "ninguém";
}

echo "fila (BFS):  ", buscar(true), "\n";
echo "pilha (DFS): ", buscar(false), "\n";
```

```output
fila (BFS):  alice
pilha (DFS): thom
```

```notes
24 = "Frente: BFS. Fim: DFS."
```

```cpp name=vendedor.cpp
#include <deque>
#include <map>
#include <print>
#include <string>
#include <unordered_set>
#include <vector>

const std::map<std::string, std::vector<std::string>> grafo = {
    {"voce", {"alice", "bob", "claire"}},
    {"alice", {"peggy"}},
    {"bob", {"anuj", "peggy"}},
    {"claire", {"thom", "jonny"}},
    {"anuj", {}},
    {"peggy", {}},
    {"thom", {}},
    {"jonny", {}},
};
// alice e amiga direta; thom, de 2o grau
const std::unordered_set<std::string> vende = {"alice", "thom"};

std::string procura(bool fila) {
    const auto& inicio = grafo.at("voce");
    std::deque<std::string> espera(inicio.begin(), inicio.end());
    std::unordered_set<std::string> vistos;
    while (!espera.empty()) {
        std::string p = fila ? espera.front() : espera.back();
        fila ? espera.pop_front() : espera.pop_back();
        if (!vistos.insert(p).second) {
            continue; // ja vi
        }
        if (vende.contains(p)) {
            return p;
        }
        espera.append_range(grafo.at(p));
    }
    return "ninguem";
}

int main() {
    std::println("fila (BFS):  {}", procura(true));
    std::println("pilha (DFS): {}", procura(false));
}
```

```output
fila (BFS):  alice
pilha (DFS): thom
```

```notes
26 = "A única diferença entre BFS e DFS: começo ou fim de `espera`."
28 = "Marca só ao tirar: `peggy`, citada por dois, pode entrar duas vezes."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-permissoes.log

{{quiz:c1-incident-1}}

# Menos passos ou menor custo: Dijkstra

- Com peso nas arestas, menos passos e menor custo são perguntas diferentes: BFS para a primeira, Dijkstra para a segunda.
- O Dijkstra tira o aberto mais barato de uma PriorityQueue, fecha esse nó e relaxa os vizinhos: O((V + E) log V).
- Ele só fecha o nó ao tirar da fila; fechar ao descobrir congela um preço errado.
- Peso negativo quebra o Dijkstra, porque nó fechado não volta: aí é Bellman-Ford, O(V·E).

## ideia.md

```md
# Menos passos ou menor custo
- Grafo com peso: `Map<String, Map<String, Integer>>`, de onde, para onde, quanto custa.
- **Dijkstra**: pegue sempre o nó aberto mais barato, feche esse nó e olhe os vizinhos.
- **Relaxar**: se `custo[u] + peso < custo[v]`, baixe `custo[v]` e anote u como pai de v.
- O "mais barato" sai de uma `PriorityQueue`: **O((V + E) log V)**.
- Pesos todos iguais? A BFS basta e é mais barata. Peso negativo? **Bellman-Ford**.
```

```notes
4 = "Custo até u mais o peso, não só o peso: é o erro clássico."
```

```panel
kind = "table"
title = "Mapa com lama, da seção 5 da página"
caption = "Com lama cara, o Dijkstra dá a volta. Quando a lama barateia, os dois concordam."
header = ["Lama", "Algoritmo", "Passos", "Custo"]
rows = [
  ["5", "BFS", "10", "18"],
  ["5", "Dijkstra", "16", "**16**"],
  ["2", "BFS", "10", "12"],
  ["2", "Dijkstra", "10", "12"],
]
```

## Dijkstra.java

```java
import java.util.*;

public class Dijkstra {
    record No(String id, int custo) {}

    static Map<String, Map<String, Integer>> g =
        Map.of("livro", Map.of("poster", 0, "lp", 5),
        "poster", Map.of("baixo", 30, "bateria", 35),
        "lp", Map.of("baixo", 15, "bateria", 20),
        "baixo", Map.of("piano", 20),
        "bateria", Map.of("piano", 10),
        "piano", Map.of());

    public static void main(String[] args) {
        var custos = new HashMap<String, Integer>();
        var pais = new HashMap<String, String>();
        var fechados = new HashSet<String>();
        var fila = new PriorityQueue<No>(
            Comparator.comparingInt(No::custo));
        custos.put("livro", 0);
        fila.add(new No("livro", 0));
        while (!fila.isEmpty()) {
            No u = fila.poll();
            if (!fechados.add(u.id())) continue;
            for (var e : g.get(u.id()).entrySet()) {
                String v = e.getKey();
                int novo = u.custo() + e.getValue();
                if (novo < custos.getOrDefault(v,
                        Integer.MAX_VALUE)) {
                    custos.put(v, novo);
                    pais.put(v, u.id());
                    fila.add(new No(v, novo));
                }
            }
        }
        var rota = new ArrayList<String>();
        for (String n = "piano"; n != null;
                n = pais.get(n)) rota.add(0, n);
        System.out.println("piano: "
            + custos.get("piano")
            + " via " + String.join(" → ", rota));
    }
}
```

```output
piano: 35 via livro → lp → bateria → piano
```

```notes
23 = "Só aqui o nó fecha: nenhum caminho futuro sai mais barato que o menor da fila."
24 = "Entrada velha: a fila não atualiza preço, então ponho de novo e ignoro o repetido."
```

```rust name=dijkstra.rs
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

fn main() {
    let g: HashMap<&str, Vec<(&str, u32)>> = HashMap::from([
        ("livro", vec![("poster", 0), ("lp", 5)]),
        ("poster", vec![("baixo", 30), ("bateria", 35)]),
        ("lp", vec![("baixo", 15), ("bateria", 20)]),
        ("baixo", vec![("piano", 20)]),
        ("bateria", vec![("piano", 10)]),
        ("piano", vec![]),
    ]);

    let mut custos: HashMap<&str, u32> = HashMap::from([("livro", 0)]);
    let mut pais: HashMap<&str, &str> = HashMap::new();
    let mut fechados = HashSet::new();
    let mut fila = BinaryHeap::new();
    fila.push(Reverse((0, "livro")));
    while let Some(Reverse((custo, u))) = fila.pop() {
        if !fechados.insert(u) {
            continue;
        }
        for &(v, peso) in &g[u] {
            let novo = custo + peso;
            if novo < *custos.get(v).unwrap_or(&u32::MAX) {
                custos.insert(v, novo);
                pais.insert(v, u);
                fila.push(Reverse((novo, v)));
            }
        }
    }
    let mut rota = vec!["piano"];
    while let Some(&p) = pais.get(rota[rota.len() - 1]) {
        rota.push(p);
    }
    rota.reverse();
    println!("piano: {} via {}", custos["piano"], rota.join(" -> "));
}
```

```output
piano: 35 via livro -> lp -> bateria -> piano
```

```notes
20 = "Só aqui o nó fecha: nenhum caminho futuro sai mais barato que o menor da fila."
28 = "Entrada velha: a fila não atualiza preço, então ponho de novo e ignoro o repetido."
```

```python name=dijkstra.py
import heapq
import math

g = {
    "livro": {"poster": 0, "lp": 5},
    "poster": {"baixo": 30, "bateria": 35},
    "lp": {"baixo": 15, "bateria": 20},
    "baixo": {"piano": 20},
    "bateria": {"piano": 10},
    "piano": {},
}

custos, pais, fechados = {"livro": 0}, {}, set()
fila = [(0, "livro")]
while fila:
    custo, u = heapq.heappop(fila)
    if u in fechados:
        continue
    fechados.add(u)
    for v, peso in g[u].items():
        novo = custo + peso
        if novo < custos.get(v, math.inf):
            custos[v] = novo
            pais[v] = u
            heapq.heappush(fila, (novo, v))

rota, n = [], "piano"
while n is not None:
    rota.insert(0, n)
    n = pais.get(n)
print(f"piano: {custos['piano']} via {' → '.join(rota)}")
```

```output
piano: 35 via livro → lp → bateria → piano
```

```notes
19 = "Só aqui o nó fecha: nenhum caminho futuro sai mais barato que o menor da fila."
17 = "Entrada velha: a fila não atualiza preço, então reponho e ignoro a repetida."
```

```go name=dijkstra.go
package main

import (
	"container/heap"
	"fmt"
	"slices"
	"strings"
)

type aresta struct {
	para string
	peso int
}

type no struct {
	id    string
	custo int
}

// fila e um heap minimo pelo custo
type fila []no

func (f fila) Len() int           { return len(f) }
func (f fila) Less(i, j int) bool { return f[i].custo < f[j].custo }
func (f fila) Swap(i, j int)      { f[i], f[j] = f[j], f[i] }
func (f *fila) Push(x any)        { *f = append(*f, x.(no)) }

func (f *fila) Pop() any {
	antiga := *f
	ultimo := antiga[len(antiga)-1]
	*f = antiga[:len(antiga)-1]
	return ultimo
}

var grafo = map[string][]aresta{
	"livro":   {{"poster", 0}, {"lp", 5}},
	"poster":  {{"baixo", 30}, {"bateria", 35}},
	"lp":      {{"baixo", 15}, {"bateria", 20}},
	"baixo":   {{"piano", 20}},
	"bateria": {{"piano", 10}},
}

func main() {
	custos := map[string]int{"livro": 0}
	pais := map[string]string{}
	fechados := map[string]bool{}
	f := &fila{{"livro", 0}}
	for f.Len() > 0 {
		u := heap.Pop(f).(no)
		if fechados[u.id] {
			continue
		}
		fechados[u.id] = true
		for _, a := range grafo[u.id] {
			custo := u.custo + a.peso
			if antigo, ok := custos[a.para]; !ok || custo < antigo {
				custos[a.para] = custo
				pais[a.para] = u.id
				heap.Push(f, no{a.para, custo})
			}
		}
	}
	rota := []string{"piano"}
	for p, ok := pais["piano"]; ok; p, ok = pais[p] {
		rota = append(rota, p)
	}
	slices.Reverse(rota)
	fmt.Println("piano:", custos["piano"], "via", strings.Join(rota, " -> "))
}
```

```output
piano: 35 via livro -> lp -> bateria -> piano
```

```notes
53 = "Só aqui o nó fecha: nenhum caminho futuro sai mais barato que o menor da fila."
59 = "Entrada velha: o container/heap não atualiza preços, então adiciono de novo e ignoro a repetida."
```

```typescript name=dijkstra.ts
type No = { id: string; custo: number };

const g = new Map<string, [string, number][]>([
  ["livro", [["poster", 0], ["lp", 5]]],
  ["poster", [["baixo", 30], ["bateria", 35]]],
  ["lp", [["baixo", 15], ["bateria", 20]]],
  ["baixo", [["piano", 20]]],
  ["bateria", [["piano", 10]]],
  ["piano", []],
]);

// JavaScript nao tem fila de prioridade: um heap binario pequeno
const monte: No[] = [];

function inserir(no: No): void {
  let i = monte.push(no) - 1;
  while (i > 0) {
    const pai = (i - 1) >> 1;
    if (monte[pai].custo <= monte[i].custo) break;
    [monte[pai], monte[i]] = [monte[i], monte[pai]];
    i = pai;
  }
}

function retirar(): No {
  const topo = monte[0];
  const ultimo = monte.pop()!;
  if (monte.length === 0) return topo;
  monte[0] = ultimo;
  let i = 0;
  while (true) {
    let menor = i;
    for (const f of [2 * i + 1, 2 * i + 2]) {
      if (f < monte.length && monte[f].custo < monte[menor].custo) menor = f;
    }
    if (menor === i) return topo;
    [monte[i], monte[menor]] = [monte[menor], monte[i]];
    i = menor;
  }
}

const custos = new Map([["livro", 0]]);
const pais = new Map<string, string>();
const fechados = new Set<string>();
inserir({ id: "livro", custo: 0 });
while (monte.length > 0) {
  const u = retirar();
  if (fechados.has(u.id)) continue;
  fechados.add(u.id);
  for (const [v, peso] of g.get(u.id)!) {
    const novo = u.custo + peso;
    if (novo < (custos.get(v) ?? Infinity)) {
      custos.set(v, novo);
      pais.set(v, u.id);
      inserir({ id: v, custo: novo });
    }
  }
}

const rota: string[] = [];
for (let n: string | undefined = "piano"; n; n = pais.get(n)) {
  rota.unshift(n);
}
console.log(`piano: ${custos.get("piano")} via ${rota.join(" → ")}`);
```

```output
piano: 35 via livro → lp → bateria → piano
```

```notes
48 = "Entrada velha: este heap não atualiza preços, então insiro o nó de novo e ignoro a repetida."
49 = "Só aqui o nó fecha: nenhum caminho futuro sai mais barato que o menor da fila."
```

```kotlin name=dijkstra.kt
import java.util.PriorityQueue

data class No(val id: String, val custo: Int)

val g = mapOf(
    "livro" to mapOf("poster" to 0, "lp" to 5),
    "poster" to mapOf("baixo" to 30, "bateria" to 35),
    "lp" to mapOf("baixo" to 15, "bateria" to 20),
    "baixo" to mapOf("piano" to 20),
    "bateria" to mapOf("piano" to 10),
    "piano" to mapOf(),
)

fun main() {
    val custos = mutableMapOf("livro" to 0)
    val pais = mutableMapOf<String, String>()
    val fechados = mutableSetOf<String>()
    val fila = PriorityQueue<No>(compareBy { it.custo })
    fila.add(No("livro", 0))
    while (fila.isNotEmpty()) {
        val u = fila.remove()
        if (!fechados.add(u.id)) continue
        for ((v, peso) in g.getValue(u.id)) {
            val novo = u.custo + peso
            if (novo < (custos[v] ?: Int.MAX_VALUE)) {
                custos[v] = novo
                pais[v] = u.id
                fila.add(No(v, novo))
            }
        }
    }
    val rota = generateSequence("piano") { pais[it] }
        .toList().asReversed()
    println("piano: ${custos["piano"]} via ${rota.joinToString(" → ")}")
}
```

```output
piano: 35 via livro → lp → bateria → piano
```

```notes
22 = "Só aqui o nó fecha: nenhum caminho futuro sai mais barato que o menor da fila."
28 = "Entrada velha: a fila não atualiza preço, então ponho de novo e ignoro o repetido."
```

```php name=dijkstra.php
<?php

declare(strict_types=1);

const GRAFO = [
    "livro" => ["poster" => 0, "lp" => 5],
    "poster" => ["baixo" => 30, "bateria" => 35],
    "lp" => ["baixo" => 15, "bateria" => 20],
    "baixo" => ["piano" => 20],
    "bateria" => ["piano" => 10],
    "piano" => [],
];

/** @var array<string, int> $custos */
$custos = ["livro" => 0];
$pais = [];
$fechados = [];
$fila = new SplMinHeap();
$fila->insert([0, "livro"]);
while (!$fila->isEmpty()) {
    [$custo, $u] = $fila->extract();
    if (isset($fechados[$u])) {
        continue;
    }
    $fechados[$u] = true;
    foreach (GRAFO[$u] as $v => $peso) {
        $novo = $custo + $peso;
        if ($novo < ($custos[$v] ?? PHP_INT_MAX)) {
            $custos[$v] = $novo;
            $pais[$v] = $u;
            $fila->insert([$novo, $v]);
        }
    }
}
$rota = [];
for ($n = "piano"; $n !== null; $n = $pais[$n] ?? null) {
    array_unshift($rota, $n);
}
echo "piano: {$custos["piano"]} via ", implode(" → ", $rota), "\n";
```

```output
piano: 35 via livro → lp → bateria → piano
```

```notes
18 = "Arrays são comparados item a item: o custo vai primeiro. A SplPriorityQueue recebe uma prioridade."
25 = "O nó só fecha aqui."
```

```cpp name=dijkstra.cpp
#include <map>
#include <print>
#include <queue>
#include <set>
#include <string>
#include <vector>

struct No {
    std::string id;
    int custo;
};

struct MaisCaro {
    bool operator()(const No& a, const No& b) const { return a.custo > b.custo; }
};

const std::map<std::string, std::map<std::string, int>> g = {
    {"livro", {{"poster", 0}, {"lp", 5}}},
    {"poster", {{"baixo", 30}, {"bateria", 35}}},
    {"lp", {{"baixo", 15}, {"bateria", 20}}},
    {"baixo", {{"piano", 20}}},
    {"bateria", {{"piano", 10}}},
    {"piano", {}},
};

int main() {
    std::map<std::string, int> custos{{"livro", 0}};
    std::map<std::string, std::string> pais;
    std::set<std::string> fechados;
    std::priority_queue<No, std::vector<No>, MaisCaro> fila;
    fila.push({"livro", 0});
    while (!fila.empty()) {
        No u = fila.top();
        fila.pop();
        if (!fechados.insert(u.id).second) {
            continue;
        }
        for (const auto& [v, peso] : g.at(u.id)) {
            int novo = u.custo + peso;
            if (!custos.contains(v) || novo < custos.at(v)) {
                custos[v] = novo;
                pais[v] = u.id;
                fila.push({v, novo});
            }
        }
    }
    std::string rota = "piano";
    for (std::string n = "piano"; pais.contains(n); n = pais.at(n)) {
        rota = pais.at(n) + " -> " + rota;
    }
    std::println("piano: {} via {}", custos.at("piano"), rota);
}
```

```output
piano: 35 via livro -> lp -> bateria -> piano
```

```notes
35 = "Só aqui o nó fecha; uma entrada repetida é pulada."
43 = "A fila não atualiza custo: o mais barato entra como item novo."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Ciclos e ordem: o grafo que trava o deploy

- Dependências são um grafo dirigido; uma ordem válida só existe se ele for um DAG, e ela é a ordenação topológica.
- Kahn: enfileiro quem tem zero pendências, tiro, desconto dos dependentes e enfileiro quem zerar. O(V + E).
- Se a ordem sai menor que o total, há ciclo: os que sobraram estão nele ou presos atrás dele.
- Maven, Spring e PostgreSQL acham ciclos assim. A correção é quebrar o ciclo, não esconder.

## ideia.md

```md
# Ciclos e ordem
- Dependências formam um grafo dirigido. Só há ordem se ele for um **DAG** (Directed Acyclic Graph, Grafo Acíclico Dirigido).
- Essa ordem é a **ordenação topológica**, e pode haver várias.
- **Kahn**: conte as pendências de cada nó e enfileire quem tem zero.
- Tire um, ponha na ordem e desconte dos dependentes; quem zerar entra na fila.
- **Sobrou nó, há ciclo.** Ninguém num ciclo chega a zero pendências.
```

```panel
kind = "table"
title = "Onde o backend ordena grafos"
caption = "Desde o Spring Boot 2.6, ciclo entre beans é proibido por padrão. Locks pegos sempre numa ordem fixa nunca fecham a volta."
header = ["Onde", "Grafo", "Com ciclo"]
rows = [
  ["Maven, Gradle", "módulos", "\"cyclic reference\": o build falha"],
  ["Spring", "beans", "a aplicação não sobe"],
  ["PostgreSQL", "quem espera o lock de quem", "\"deadlock detected\": aborta uma transação"],
]
```

## Kahn.java

```java
import java.util.*;

public class Kahn {
    static List<String> ordem(
            Map<String, List<String>> dep) {
        var pend = new HashMap<String, Integer>();
        var libera = new HashMap<String, List<String>>();
        for (var m : dep.keySet()) {
            pend.put(m, dep.get(m).size());
            libera.put(m, new ArrayList<>());
        }
        dep.forEach((m, ds) ->
            ds.forEach(d -> libera.get(d).add(m)));
        var prontos = new ArrayDeque<String>();
        for (var m : dep.keySet())
            if (pend.get(m) == 0) prontos.addLast(m);
        var ordem = new ArrayList<String>();
        while (!prontos.isEmpty()) {
            String m = prontos.pollFirst();
            ordem.add(m);
            for (var x : libera.get(m)) {
                pend.merge(x, -1, Integer::sum);
                if (pend.get(x) == 0) prontos.addLast(x);
            }
        }
        return ordem;
    }

    static void build(Map<String, List<String>> dep) {
        var o = ordem(dep);
        if (o.size() == dep.size()) {
            System.out.println("build: " + o);
        } else {
            var sobra = new ArrayList<>(dep.keySet());
            sobra.removeAll(o);
            System.out.println("ciclo: sobraram "
                + sobra);
        }
    }

    public static void main(String[] args) {
        // módulo -> de quem ele depende
        var dep = new LinkedHashMap<String,
            List<String>>();
        dep.put("app", List.of("api", "infra"));
        dep.put("api", List.of("dominio"));
        dep.put("infra", List.of("dominio"));
        dep.put("dominio", List.of());
        build(dep);
        dep.put("dominio", List.of("app"));
        build(dep);
    }
}
```

```output
build: [dominio, api, infra, app]
ciclo: sobraram [app, api, infra, dominio]
```

```notes
9 = "Pendências = setas de entrada: quantos módulos precisam vir antes."
31 = "A detecção de ciclo sai de graça: basta comparar os tamanhos."
50 = "Uma seta a mais fecha a volta dominio, app, api, dominio. Ninguém fica com zero."
51 = "Sair do ciclo é tirar uma seta: o que os dois usam vai para um terceiro."
```

```rust name=kahn.rs
use std::collections::{HashMap, VecDeque};

type Dep<'a> = Vec<(&'a str, Vec<&'a str>)>;

fn ordem<'a>(dep: &Dep<'a>) -> Vec<&'a str> {
    let mut pend: HashMap<&str, usize> = HashMap::new();
    let mut libera: HashMap<&str, Vec<&str>> = HashMap::new();
    for (m, ds) in dep {
        pend.insert(m, ds.len());
        libera.insert(m, Vec::new());
    }
    for (m, ds) in dep {
        for d in ds {
            libera.get_mut(d).unwrap().push(m);
        }
    }
    let mut prontos = VecDeque::new();
    for (m, _) in dep {
        if pend[m] == 0 {
            prontos.push_back(*m);
        }
    }
    let mut ordem = Vec::new();
    while let Some(m) = prontos.pop_front() {
        ordem.push(m);
        for x in &libera[m] {
            *pend.get_mut(x).unwrap() -= 1;
            if pend[x] == 0 {
                prontos.push_back(*x);
            }
        }
    }
    ordem
}

fn build(dep: &Dep) {
    let o = ordem(dep);
    if o.len() == dep.len() {
        println!("build: {o:?}");
    } else {
        let sobra: Vec<_> = dep.iter().map(|(m, _)| *m).filter(|m| !o.contains(m)).collect();
        println!("ciclo: sobraram {sobra:?}");
    }
}

fn main() {
    // modulo -> de quem ele depende
    let mut dep: Dep = vec![
        ("app", vec!["api", "infra"]),
        ("api", vec!["dominio"]),
        ("infra", vec!["dominio"]),
        ("dominio", vec![]),
    ];
    build(&dep);
    dep[3].1 = vec!["app"];
    build(&dep);
}
```

```output
build: ["dominio", "api", "infra", "app"]
ciclo: sobraram ["app", "api", "infra", "dominio"]
```

```notes
9 = "Pendências = setas de entrada: quantos módulos precisam vir antes."
38 = "A detecção de ciclo sai de graça: basta comparar os tamanhos."
55 = "Uma seta a mais fecha a volta dominio, app, api, dominio. Ninguém fica com zero."
56 = "Sair do ciclo é tirar uma seta: o que os dois usam vai para um terceiro."
```

```python name=kahn.py
from collections import deque


def ordem(deps):
    pendentes = {m: len(ds) for m, ds in deps.items()}
    libera = {m: [] for m in deps}
    for m, ds in deps.items():
        for d in ds:
            libera[d].append(m)
    prontos = deque(m for m in deps if pendentes[m] == 0)
    feitos = []
    while prontos:
        m = prontos.popleft()
        feitos.append(m)
        for x in libera[m]:
            pendentes[x] -= 1
            if pendentes[x] == 0:
                prontos.append(x)
    return feitos


def build(deps):
    o = ordem(deps)
    if len(o) == len(deps):
        print(f"build: [{', '.join(o)}]")
    else:
        resto = [m for m in deps if m not in o]
        print(f"ciclo: sobraram [{', '.join(resto)}]")


# módulo -> do que ele depende
deps = {
    "app": ["api", "infra"],
    "api": ["dominio"],
    "infra": ["dominio"],
    "dominio": [],
}
build(deps)
deps["dominio"] = ["app"]
build(deps)
```

```output
build: [dominio, api, infra, app]
ciclo: sobraram [app, api, infra, dominio]
```

```notes
5 = "Pendências = setas que chegam: quantos módulos precisam vir antes. A stdlib tem o `graphlib` para isso."
24 = "A detecção de ciclo sai de graça: basta comparar os tamanhos."
39 = "Uma seta a mais fecha a volta dominio, app, api, dominio. Ninguém fica com zero."
```

```go name=kahn.go
package main

import (
	"fmt"
	"slices"
)

type modulo struct {
	nome string
	deps []string
}

func ordenar(mods []modulo) []string {
	pendentes := map[string]int{}
	libera := map[string][]string{}
	var prontos, feitos []string
	for _, m := range mods {
		pendentes[m.nome] = len(m.deps)
		for _, d := range m.deps {
			libera[d] = append(libera[d], m.nome)
		}
		if len(m.deps) == 0 {
			prontos = append(prontos, m.nome)
		}
	}
	for len(prontos) > 0 {
		m := prontos[0]
		prontos = prontos[1:]
		feitos = append(feitos, m)
		for _, x := range libera[m] {
			pendentes[x]--
			if pendentes[x] == 0 {
				prontos = append(prontos, x)
			}
		}
	}
	return feitos
}

func construir(mods []modulo) {
	feitos := ordenar(mods)
	if len(feitos) == len(mods) {
		fmt.Println("build:", feitos)
		return
	}
	var sobra []string
	for _, m := range mods {
		if !slices.Contains(feitos, m.nome) {
			sobra = append(sobra, m.nome)
		}
	}
	fmt.Println("ciclo: sobraram", sobra)
}

func main() {
	// modulo -> do que ele depende
	mods := []modulo{
		{"app", []string{"api", "infra"}},
		{"api", []string{"dominio"}},
		{"infra", []string{"dominio"}},
		{"dominio", nil},
	}
	construir(mods)
	mods[3].deps = []string{"app"}
	construir(mods)
}
```

```output
build: [dominio api infra app]
ciclo: sobraram [app api infra dominio]
```

```notes
18 = "Pendências = setas que chegam: quantos módulos precisam vir antes."
42 = "A detecção de ciclo sai de graça: basta comparar os tamanhos."
64 = "Uma seta a mais fecha a volta dominio, app, api, dominio. Ninguém fica com zero."
65 = "Para sair do ciclo, tire uma seta: o que os dois usam vai para um terceiro."
```

```typescript name=kahn.ts
type Deps = Map<string, string[]>;

function ordem(deps: Deps): string[] {
  const pendentes = new Map<string, number>();
  const libera = new Map<string, string[]>();
  for (const [m, ds] of deps) {
    pendentes.set(m, ds.length);
    for (const d of ds) libera.set(d, [...(libera.get(d) ?? []), m]);
  }
  const prontos = [...deps.keys()].filter((m) => pendentes.get(m) === 0);
  // o laco tambem visita o que entra enquanto ele roda
  for (const m of prontos) {
    for (const x of libera.get(m) ?? []) {
      pendentes.set(x, pendentes.get(x)! - 1);
      if (pendentes.get(x) === 0) prontos.push(x);
    }
  }
  return prontos;
}

function montar(deps: Deps): void {
  const feitos = ordem(deps);
  if (feitos.length === deps.size) {
    console.log(`build: [${feitos.join(", ")}]`);
  } else {
    const resto = [...deps.keys()].filter((m) => !feitos.includes(m));
    console.log(`ciclo: sobraram [${resto.join(", ")}]`);
  }
}

// modulo -> do que ele depende
const deps: Deps = new Map([
  ["app", ["api", "infra"]],
  ["api", ["dominio"]],
  ["infra", ["dominio"]],
  ["dominio", []],
]);
montar(deps);
deps.set("dominio", ["app"]);
montar(deps);
```

```output
build: [dominio, api, infra, app]
ciclo: sobraram [app, api, infra, dominio]
```

```notes
7 = "Pendências = setas que chegam: quantos módulos precisam vir antes."
23 = "A detecção de ciclo sai de graça: basta comparar os tamanhos."
39 = "Uma seta a mais fecha a volta domínio, app, api, domínio. Ninguém fica com zero."
```

```kotlin name=kahn.kt
fun ordem(dep: Map<String, List<String>>): List<String> {
    val pend = dep.mapValues { it.value.size }.toMutableMap()
    val libera = dep.keys.associateWith { mutableListOf<String>() }
    for ((m, precisa) in dep)
        for (d in precisa) libera.getValue(d).add(m)
    val prontos = ArrayDeque(dep.keys.filter { pend[it] == 0 })
    val ordem = mutableListOf<String>()
    while (prontos.isNotEmpty()) {
        val m = prontos.removeFirst()
        ordem.add(m)
        for (x in libera.getValue(m)) {
            val resta = pend.getValue(x) - 1
            pend[x] = resta
            if (resta == 0) prontos.addLast(x)
        }
    }
    return ordem
}

fun build(dep: Map<String, List<String>>) {
    val o = ordem(dep)
    if (o.size == dep.size) println("build: $o")
    else println("ciclo: sobraram ${dep.keys - o.toSet()}")
}

fun main() {
    // módulo -> de quem ele depende
    val dep = mutableMapOf(
        "app" to listOf("api", "infra"),
        "api" to listOf("dominio"),
        "infra" to listOf("dominio"),
        "dominio" to listOf(),
    )
    build(dep)
    dep["dominio"] = listOf("app")
    build(dep)
}
```

```output
build: [dominio, api, infra, app]
ciclo: sobraram [app, api, infra, dominio]
```

```php name=kahn.php
<?php

declare(strict_types=1);

/**
 * @param array<string, list<string>> $deps
 * @return list<string>
 */
function ordenar(array $deps): array
{
    $pendentes = [];
    $libera = [];
    foreach ($deps as $modulo => $precisa) {
        $pendentes[$modulo] = count($precisa);
        foreach ($precisa as $dep) {
            $libera[$dep][] = $modulo;
        }
    }
    $prontos = new SplQueue();
    foreach ($pendentes as $modulo => $total) {
        if ($total === 0) {
            $prontos->enqueue($modulo);
        }
    }
    $ordem = [];
    while (!$prontos->isEmpty()) {
        $modulo = $prontos->dequeue();
        $ordem[] = $modulo;
        foreach ($libera[$modulo] ?? [] as $proximo) {
            if (--$pendentes[$proximo] === 0) {
                $prontos->enqueue($proximo);
            }
        }
    }
    return $ordem;
}

/** @param array<string, list<string>> $deps */
function build(array $deps): void
{
    $ordem = ordenar($deps);
    if (count($ordem) === count($deps)) {
        echo "build: [", implode(", ", $ordem), "]\n";
        return;
    }
    $sobra = array_diff(array_keys($deps), $ordem);
    echo "ciclo: sobraram [", implode(", ", $sobra), "]\n";
}

// módulo -> do que ele depende
$deps = [
    "app" => ["api", "infra"],
    "api" => ["dominio"],
    "infra" => ["dominio"],
    "dominio" => [],
];
build($deps);
$deps["dominio"] = ["app"];
build($deps);
```

```output
build: [dominio, api, infra, app]
ciclo: sobraram [app, api, infra, dominio]
```

```notes
14 = "Pendente = setas chegando."
42 = "Comparar os tamanhos detecta o ciclo."
58 = "Esta seta fecha um laço."
```

```cpp name=kahn.cpp
#include <algorithm>
#include <deque>
#include <map>
#include <print>
#include <string>
#include <utility>
#include <vector>

using Dependencias = std::vector<std::pair<std::string, std::vector<std::string>>>;

std::vector<std::string> ordem(const Dependencias& dep) {
    std::map<std::string, std::size_t> pend;
    std::map<std::string, std::vector<std::string>> libera;
    for (const auto& [m, ds] : dep) {
        pend[m] = ds.size();
        for (const auto& d : ds) {
            libera[d].push_back(m);
        }
    }
    std::deque<std::string> prontos;
    for (const auto& [m, ds] : dep) {
        if (pend[m] == 0) {
            prontos.push_back(m);
        }
    }
    std::vector<std::string> feitos;
    while (!prontos.empty()) {
        std::string m = prontos.front();
        prontos.pop_front();
        feitos.push_back(m);
        for (const auto& x : libera[m]) {
            if (--pend[x] == 0) {
                prontos.push_back(x);
            }
        }
    }
    return feitos;
}

std::string juntar(const std::vector<std::string>& nomes) {
    std::string s;
    for (const auto& n : nomes) {
        s += s.empty() ? n : ", " + n;
    }
    return s;
}

void build(const Dependencias& dep) {
    auto o = ordem(dep);
    if (o.size() == dep.size()) {
        std::println("build: {}", juntar(o));
        return;
    }
    std::vector<std::string> sobra;
    for (const auto& [m, ds] : dep) {
        if (!std::ranges::contains(o, m)) {
            sobra.push_back(m);
        }
    }
    std::println("ciclo: sobraram {}", juntar(sobra));
}

int main() {
    // modulo -> de quem ele depende
    Dependencias dep = {
        {"app", {"api", "infra"}},
        {"api", {"dominio"}},
        {"infra", {"dominio"}},
        {"dominio", {}},
    };
    build(dep);
    dep.back().second = {"app"};
    build(dep);
}
```

```output
build: dominio, api, infra, app
ciclo: sobraram app, api, infra, dominio
```

```notes
15 = "`pend` conta as setas que chegam: módulos que vêm antes."
50 = "Comparar os dois tamanhos acusa o ciclo de graça."
72 = "Mais uma seta fecha o ciclo: nenhum módulo fica com zero."
```

## incidente-startup.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Ciclo em grafo dirigido: DFS com três cores; seta para um cinza, que ainda está no caminho atual, é ciclo.
- Bellman-Ford relaxa tudo V − 1 vezes; se a rodada V ainda melhora, há ciclo negativo.
- Serviços que se chamam de forma síncrona na subida formam o mesmo ciclo, entre máquinas.
- BFS com um bilhão de usuários: profundidade 2, store particionado por id, lotes paralelos e teto de fan-out.

## Ciclo.java

```java
import java.util.*;

public class Ciclo {
    static List<List<Integer>> g;
    static int[] cor; // 0 branco, 1 cinza, 2 preto
    static Deque<Integer> trilha = new ArrayDeque<>();

    static boolean temCiclo(int u) {
        cor[u] = 1;
        trilha.addLast(u);
        for (int v : g.get(u)) {
            if (cor[v] == 1) {
                trilha.addLast(v);
                return true;
            }
            if (cor[v] == 0 && temCiclo(v))
                return true;
        }
        trilha.removeLast();
        cor[u] = 2;
        return false;
    }

    static void testar(String[] nome, int[][] setas) {
        g = new ArrayList<>();
        for (var n : nome) g.add(new ArrayList<>());
        for (var s : setas) g.get(s[0]).add(s[1]);
        cor = new int[nome.length];
        trilha.clear();
        for (int u = 0; u < nome.length; u++) {
            if (cor[u] == 0 && temCiclo(u)) {
                int fim = trilha.getLast();
                var c = new ArrayList<String>();
                for (int x : trilha)
                    if (x == fim || !c.isEmpty())
                        c.add(nome[x]);
                System.out.println(
                    String.join(" → ", c));
                return;
            }
        }
        System.out.println("sem ciclo");
    }

    public static void main(String[] args) {
        String[] beans =
            {"controller", "pedido", "pagamento"};
        // controller usa os dois; pedido usa pagamento
        testar(beans, new int[][] {{0, 1}, {0, 2},
            {1, 2}});
        // e agora pagamento usa pedido de volta
        testar(beans, new int[][] {{0, 1}, {1, 2},
            {2, 1}});
    }
}
```

```output
sem ciclo
pedido → pagamento → pedido
```

```notes
12 = "Cinza = ainda no caminho atual: back edge, e isso é ciclo. É o bean \"currently in creation\" do Spring."
20 = "Preto: chegar aqui de outro ramo não é volta. No 1º teste, pagamento já está preto."
```

```rust name=ciclo.rs
const BRANCO: u8 = 0;
const CINZA: u8 = 1;
const PRETO: u8 = 2;

fn tem_ciclo(u: usize, g: &[Vec<usize>], cor: &mut [u8], trilha: &mut Vec<usize>) -> bool {
    cor[u] = CINZA;
    trilha.push(u);
    for &v in &g[u] {
        if cor[v] == CINZA {
            trilha.push(v);
            return true;
        }
        if cor[v] == BRANCO && tem_ciclo(v, g, cor, trilha) {
            return true;
        }
    }
    trilha.pop();
    cor[u] = PRETO;
    false
}

fn testar(nome: &[&str], setas: &[(usize, usize)]) {
    let mut g = vec![Vec::new(); nome.len()];
    for &(de, para) in setas {
        g[de].push(para);
    }
    let mut cor = vec![BRANCO; nome.len()];
    let mut trilha = Vec::new();
    for u in 0..nome.len() {
        if cor[u] == BRANCO && tem_ciclo(u, &g, &mut cor, &mut trilha) {
            let fim = *trilha.last().unwrap();
            let inicio = trilha.iter().position(|&x| x == fim).unwrap();
            let c: Vec<&str> = trilha[inicio..].iter().map(|&x| nome[x]).collect();
            println!("{}", c.join(" -> "));
            return;
        }
    }
    println!("sem ciclo");
}

fn main() {
    let beans = ["controller", "pedido", "pagamento"];
    // controller usa os dois; pedido usa pagamento
    testar(&beans, &[(0, 1), (0, 2), (1, 2)]);
    // e agora pagamento usa pedido de volta
    testar(&beans, &[(0, 1), (1, 2), (2, 1)]);
}
```

```output
sem ciclo
pedido -> pagamento -> pedido
```

```notes
9 = "Cinza = ainda no caminho atual: back edge, e isso é ciclo. É o bean \"currently in creation\" do Spring."
18 = "Preto: chegar aqui de outro ramo não é volta. No 1º teste, pagamento já está preto."
```

```python name=ciclo.py
def tem_ciclo(u, g, cor, trilha):
    cor[u] = 1  # cinza: no caminho atual
    trilha.append(u)
    for v in g[u]:
        if cor[v] == 1:
            trilha.append(v)
            return True
        if cor[v] == 0 and tem_ciclo(v, g, cor, trilha):
            return True
    trilha.pop()
    cor[u] = 2  # preto: terminado
    return False


def testar(nomes, setas):
    g = [[] for _ in nomes]
    for a, b in setas:
        g[a].append(b)
    cor, trilha = [0] * len(nomes), []
    for u in range(len(nomes)):
        if cor[u] == 0 and tem_ciclo(u, g, cor, trilha):
            volta = trilha[trilha.index(trilha[-1]) :]
            print(" → ".join(nomes[x] for x in volta))
            return
    print("sem ciclo")


beans = ["controller", "pedido", "pagamento"]
# o controller usa os dois; o pedido usa o pagamento
testar(beans, [(0, 1), (0, 2), (1, 2)])
# e agora o pagamento usa o pedido de volta
testar(beans, [(0, 1), (1, 2), (2, 1)])
```

```output
sem ciclo
pedido → pagamento → pedido
```

```notes
2 = "Cinza = ainda no caminho atual: uma aresta de volta até ele é ciclo."
11 = "Preto: chegar nele por outro ramo não é volta. No 1º teste, o pagamento já está preto."
```

```go name=ciclo.go
package main

import (
	"fmt"
	"slices"
	"strings"
)

const (
	branco = iota
	cinza
	preto
)

type busca struct {
	grafo  [][]int
	cor    []int
	trilha []int
}

func (b *busca) temCiclo(u int) bool {
	b.cor[u] = cinza
	b.trilha = append(b.trilha, u)
	for _, v := range b.grafo[u] {
		if b.cor[v] == cinza {
			b.trilha = append(b.trilha, v)
			return true
		}
		if b.cor[v] == branco && b.temCiclo(v) {
			return true
		}
	}
	b.trilha = b.trilha[:len(b.trilha)-1]
	b.cor[u] = preto
	return false
}

func testar(nomes []string, setas [][2]int) {
	b := &busca{grafo: make([][]int, len(nomes)), cor: make([]int, len(nomes))}
	for _, s := range setas {
		b.grafo[s[0]] = append(b.grafo[s[0]], s[1])
	}
	for u := range nomes {
		if b.cor[u] == branco && b.temCiclo(u) {
			fim := b.trilha[len(b.trilha)-1]
			var caminho []string
			for _, x := range b.trilha[slices.Index(b.trilha, fim):] {
				caminho = append(caminho, nomes[x])
			}
			fmt.Println(strings.Join(caminho, " -> "))
			return
		}
	}
	fmt.Println("sem ciclo")
}

func main() {
	beans := []string{"controller", "pedido", "pagamento"}
	// controller usa os dois; pedido usa pagamento
	testar(beans, [][2]int{{0, 1}, {0, 2}, {1, 2}})
	// e agora pagamento usa pedido de volta
	testar(beans, [][2]int{{0, 1}, {1, 2}, {2, 1}})
}
```

```output
sem ciclo
pedido -> pagamento -> pedido
```

```notes
25 = "Cinza = ainda no caminho atual: uma seta de volta, e isso é um ciclo."
34 = "Preto: chegar nele por outro ramo não é volta. No 1º teste, pagamento já está preto."
```

```typescript name=ciclo.ts
type Cor = "branco" | "cinza" | "preto";

function acharCiclo(nomes: string[], setas: [number, number][]): string {
  const grafo: number[][] = nomes.map(() => []);
  for (const [de, para] of setas) grafo[de].push(para);
  const cor: Cor[] = nomes.map(() => "branco");
  const trilha: number[] = [];

  function visitar(u: number): boolean {
    cor[u] = "cinza";
    trilha.push(u);
    for (const v of grafo[u]) {
      if (cor[v] === "cinza") {
        trilha.push(v);
        return true;
      }
      if (cor[v] === "branco" && visitar(v)) return true;
    }
    trilha.pop();
    cor[u] = "preto";
    return false;
  }

  for (let u = 0; u < nomes.length; u++) {
    if (cor[u] === "branco" && visitar(u)) {
      const volta = trilha.slice(trilha.indexOf(trilha.at(-1)!));
      return volta.map((x) => nomes[x]).join(" → ");
    }
  }
  return "sem ciclo";
}

const beans = ["controller", "pedido", "pagamento"];
// o controller usa os dois; o pedido usa o pagamento
console.log(acharCiclo(beans, [[0, 1], [0, 2], [1, 2]]));
// e agora o pagamento usa o pedido de volta
console.log(acharCiclo(beans, [[0, 1], [1, 2], [2, 1]]));
```

```output
sem ciclo
pedido → pagamento → pedido
```

```notes
13 = "Cinza = ainda no caminho atual: é uma aresta de volta, ou seja, um ciclo."
20 = "Preto: chegar nele por outro ramo não é laço. No 1º teste, o pagamento já está preto."
```

```kotlin name=ciclo.kt
enum class Cor { BRANCO, CINZA, PRETO }

fun acharCiclo(
    nomes: List<String>,
    setas: List<Pair<Int, Int>>,
): List<String>? {
    val prox = List(nomes.size) { mutableListOf<Int>() }
    for ((de, para) in setas) prox[de].add(para)
    val cor = MutableList(nomes.size) { Cor.BRANCO }
    val trilha = mutableListOf<Int>()

    fun visitar(u: Int): Boolean {
        cor[u] = Cor.CINZA
        trilha.add(u)
        for (v in prox[u]) {
            if (cor[v] == Cor.CINZA) {
                trilha.add(v)
                return true
            }
            if (cor[v] == Cor.BRANCO && visitar(v)) return true
        }
        trilha.removeLast()
        cor[u] = Cor.PRETO
        return false
    }

    for (u in nomes.indices)
        if (cor[u] == Cor.BRANCO && visitar(u))
            return trilha.dropWhile { it != trilha.last() }
                .map { nomes[it] }
    return null
}

fun main() {
    val beans = listOf("controller", "pedido", "pagamento")
    // controller usa os dois; pedido usa pagamento
    val antes = listOf(0 to 1, 0 to 2, 1 to 2)
    // e agora pagamento usa pedido de volta
    val depois = listOf(0 to 1, 1 to 2, 2 to 1)
    for (setas in listOf(antes, depois)) {
        val ciclo = acharCiclo(beans, setas)
        println(ciclo?.joinToString(" → ") ?: "sem ciclo")
    }
}
```

```output
sem ciclo
pedido → pagamento → pedido
```

```notes
16 = "Cinza = ainda no caminho atual: back edge, e isso é ciclo. É o bean \"currently in creation\" do Spring."
23 = "Preto: chegar aqui de outro ramo não é volta. No 1º teste, pagamento já está preto."
```

```php name=ciclo.php
<?php

declare(strict_types=1);

const BRANCO = 0;
const CINZA = 1; // ainda no caminho atual
const PRETO = 2;

/**
 * @param array<int, list<int>> $grafo
 * @param array<int, int> $cor
 * @param list<int> $trilha
 */
function temCiclo(array $grafo, int $u, array &$cor,
    array &$trilha): bool
{
    $cor[$u] = CINZA;
    $trilha[] = $u;
    foreach ($grafo[$u] as $v) {
        if ($cor[$v] === CINZA) {
            $trilha[] = $v;
            return true;
        }
        if ($cor[$v] === BRANCO
            && temCiclo($grafo, $v, $cor, $trilha)) {
            return true;
        }
    }
    array_pop($trilha);
    $cor[$u] = PRETO;
    return false;
}

/**
 * @param list<string> $nomes
 * @param list<array{int, int}> $setas
 */
function testar(array $nomes, array $setas): void
{
    $grafo = array_fill(0, count($nomes), []);
    foreach ($setas as [$de, $para]) {
        $grafo[$de][] = $para;
    }
    $cor = array_fill(0, count($nomes), BRANCO);
    foreach (array_keys($nomes) as $u) {
        $trilha = [];
        if ($cor[$u] === BRANCO
            && temCiclo($grafo, $u, $cor, $trilha)) {
            $inicio = (int) array_search(end($trilha), $trilha, true);
            $ciclo = array_slice($trilha, $inicio);
            echo implode(" → ",
                array_map(fn (int $x) => $nomes[$x], $ciclo)), "\n";
            return;
        }
    }
    echo "sem ciclo\n";
}

$servicos = ["controller", "pedido", "pagamento"];
// o controller usa os dois; o pedido usa o pagamento
testar($servicos, [[0, 1], [0, 2], [1, 2]]);
// e agora o pagamento usa o pedido de volta
testar($servicos, [[0, 1], [1, 2], [2, 1]]);
```

```output
sem ciclo
pedido → pagamento → pedido
```

```notes
20 = "Cinza = no caminho atual: ciclo."
30 = "Preto = terminado."
```

```cpp name=ciclo.cpp
#include <print>
#include <string>
#include <utility>
#include <vector>

std::vector<std::vector<int>> g;
std::vector<int> cor; // 0 branco, 1 cinza, 2 preto
std::vector<int> trilha;

bool tem_ciclo(int u) {
    cor[u] = 1;
    trilha.push_back(u);
    for (int v : g[u]) {
        if (cor[v] == 1) {
            trilha.push_back(v);
            return true;
        }
        if (cor[v] == 0 && tem_ciclo(v)) {
            return true;
        }
    }
    trilha.pop_back();
    cor[u] = 2;
    return false;
}

using Setas = std::vector<std::pair<int, int>>;

void testar(const std::vector<std::string>& nomes, const Setas& setas) {
    g.assign(nomes.size(), {});
    for (auto [de, para] : setas) {
        g[de].push_back(para);
    }
    cor.assign(nomes.size(), 0);
    trilha.clear();
    for (int u = 0; u < std::ssize(nomes); ++u) {
        if (cor[u] == 0 && tem_ciclo(u)) {
            int fim = trilha.back();
            std::string caminho;
            for (int x : trilha) {
                if (x == fim || !caminho.empty()) {
                    caminho += (caminho.empty() ? "" : " -> ") + nomes[x];
                }
            }
            std::println("{}", caminho);
            return;
        }
    }
    std::println("sem ciclo");
}

int main() {
    std::vector<std::string> beans = {"controller", "pedido", "pagamento"};
    // controller usa os dois; pedido usa pagamento
    testar(beans, {{0, 1}, {0, 2}, {1, 2}});
    // e agora pagamento usa pedido de volta
    testar(beans, {{0, 1}, {1, 2}, {2, 1}});
}
```

```output
sem ciclo
pedido -> pagamento -> pedido
```

```notes
14 = "Cinza ainda está no caminho atual: uma seta de volta é ciclo."
18 = "Preto já terminou: chegar nele por outro ramo não é ciclo."
```

```panel
kind = "table"
title = "Aresta negativa, exemplo da página"
caption = "Cada rodada acerta caminhos com uma aresta a mais. Sem repetir ponto, um caminho usa no máximo V − 1 arestas. Se uma rodada a mais ainda baixa um custo, há um ciclo que barateia a cada volta: ciclo negativo."
header = ["", "Dijkstra", "Bellman-Ford"]
rows = [
  ["Bateria", "R$ 35, errado", "R$ 33, certo"],
  ["Como", "fecha o nó e não volta", "relaxa todas as arestas, rodada após rodada"],
  ["Custo", "O((V + E) log V)", "O(V·E)"],
]
```

```panel
kind = "list"
title = "Grafo em produção"
items = [
  "DFS recursiva num grafo de milhões de nós estoura a pilha da thread.",
  "A versão com `ArrayDeque` explícito não estoura.",
  "Um bilhão de usuários não cabe numa máquina: as listas de amigos ficam num store particionado pelo id.",
  "Dois saltos: busque os amigos dos amigos em lotes paralelos e ponha teto de fan-out. Quem tem milhões de conexões explode o 2º nível.",
]
```

## incidente-subida.log

{{quiz:c4-incident-1}}
