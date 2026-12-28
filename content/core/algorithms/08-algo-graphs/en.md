+++
title = "Breadth-first search and Dijkstra"
npc = "Cartographer Arestides"
hello = [
  "Every room in the tower is a dot, every staircase a line.",
  "Want the path with the fewest stairs? Search in waves, like ripples on the lake.",
]
after = "Fewest steps and lowest cost are different questions. Don't mix them up."

[techniques.bfs-queue]
name = "BFS with a queue"
desc = "For the path with the fewest steps, use a queue: all 1st-degree neighbors come out before the 2nd-degree ones."

[techniques.mark-visited]
name = "Mark visited"
desc = "Mark whoever already entered the search, or the work repeats and a cycle becomes an infinite loop."

[techniques.bellman-ford]
name = "Bellman-Ford for negatives"
desc = "With a negative-weight edge Dijkstra gets it wrong; Bellman-Ford relaxes every edge and gets it right."
+++

# The graph is a Map, BFS moves in waves

- In Java, the graph is an adjacency list: a Map from each node to its neighbors, with O(V + E) memory.
- BFS takes from the front of an ArrayDeque and moves in waves, so the 1st reach is the path with the fewest edges.
- With pollLast it becomes DFS, with no guarantee of the nearest. Without a Set of seen nodes, a cycle never ends.

## ideia.md

```md
# The graph is a Map, BFS moves in waves
- In Java, the graph is a `Map<String, List<String>>`: each node points to its neighbors. That's the **adjacency list**.
- **BFS** (Breadth-First Search) uses a **FIFO** queue (First In, First Out): `ArrayDeque` with `addLast` and `pollFirst`.
- It moves in waves: distance 1, then 2. The 1st reach of a node is the path with the **fewest edges**.
- Taking from the end (`pollLast`) makes it a stack: **DFS** (Depth-First Search), with no guarantee of the nearest.
- A `Set` of seen nodes avoids double work and an infinite loop. Cost **O(V + E)**: V nodes, E edges.
```

```notes
4 = "Map of parents: each node stores who brought it, and the path comes out backwards."
```

```panel
kind = "table"
title = "Adjacency list or matrix"
caption = "Nodes from 0 to n − 1: `List<List<Integer>>`."
header = ["", "List", "V × V matrix"]
rows = [
  ["Memory", "O(V + E)", "O(V²), always"],
  ["Is there an edge from u to v?", "walks u's neighbors", "O(1)"],
  ["List neighbors", "only the ones that exist", "scans V cells"],
  ["Worth it", "almost always (sparse graph)", "small or dense graph"],
]
```

## Seller.java

```java
import java.util.*;

public class Seller {
    static Map<String, List<String>> graph = Map.of(
        "you", List.of("alice", "bob", "claire"),
        "alice", List.of("peggy"),
        "bob", List.of("anuj", "peggy"),
        "claire", List.of("thom", "jonny"),
        "anuj", List.of(), "peggy", List.of(),
        "thom", List.of(), "jonny", List.of());
    // alice is a direct friend; thom, 2nd degree
    static Set<String> sells = Set.of("alice", "thom");

    static String search(boolean queue) {
        Deque<String> waiting =
            new ArrayDeque<>(graph.get("you"));
        Set<String> seen = new HashSet<>();
        while (!waiting.isEmpty()) {
            String p = queue ? waiting.pollFirst()
                             : waiting.pollLast();
            if (!seen.add(p)) continue; // already seen
            if (sells.contains(p)) return p;
            waiting.addAll(graph.get(p));
        }
        return "nobody";
    }

    public static void main(String[] args) {
        System.out.println("queue (BFS): "
            + search(true));
        System.out.println("stack (DFS): "
            + search(false));
    }
}
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
19 = "The only difference between BFS and DFS: take from the front (queue) or from the end (stack)."
21 = "Marks on removal: peggy, friend of alice and of bob, enters the queue twice. Marking on enqueue avoids it."
```

```rust name=seller.rs
use std::collections::{HashMap, HashSet, VecDeque};

fn search<'a>(
    graph: &HashMap<&'a str, Vec<&'a str>>,
    sells: &HashSet<&str>,
    queue: bool,
) -> &'a str {
    let mut waiting: VecDeque<&str> = graph["you"].iter().copied().collect();
    let mut seen = HashSet::new();
    while let Some(p) = if queue { waiting.pop_front() } else { waiting.pop_back() } {
        if !seen.insert(p) {
            continue; // already seen
        }
        if sells.contains(p) {
            return p;
        }
        waiting.extend(&graph[p]);
    }
    "nobody"
}

fn main() {
    let graph = HashMap::from([
        ("you", vec!["alice", "bob", "claire"]),
        ("alice", vec!["peggy"]),
        ("bob", vec!["anuj", "peggy"]),
        ("claire", vec!["thom", "jonny"]),
        ("anuj", vec![]),
        ("peggy", vec![]),
        ("thom", vec![]),
        ("jonny", vec![]),
    ]);
    // alice is a direct friend; thom, 2nd degree
    let sells = HashSet::from(["alice", "thom"]);

    println!("queue (BFS): {}", search(&graph, &sells, true));
    println!("stack (DFS): {}", search(&graph, &sells, false));
}
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
10 = "The only difference between BFS and DFS: take from the front (queue) or from the end (stack)."
11 = "Marks on removal: peggy, friend of alice and of bob, enters the queue twice. Marking on enqueue avoids it."
```

```python name=seller.py
from collections import deque

graph = {
    "you": ["alice", "bob", "claire"],
    "alice": ["peggy"],
    "bob": ["anuj", "peggy"],
    "claire": ["thom", "jonny"],
    "anuj": [], "peggy": [], "thom": [], "jonny": [],
}
# alice is a direct friend; thom, 2nd degree
sells = {"alice", "thom"}


def search(queue):
    waiting = deque(graph["you"])
    seen = set()
    while waiting:
        p = waiting.popleft() if queue else waiting.pop()
        if p in seen:
            continue  # already seen
        seen.add(p)
        if p in sells:
            return p
        waiting.extend(graph[p])
    return "nobody"


print(f"queue (BFS): {search(True)}")
print(f"stack (DFS): {search(False)}")
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
18 = "Front is BFS; end would be DFS."
21 = "Marks on removal: peggy enters the queue twice."
```

```go name=seller.go
package main

import (
	"fmt"
	"slices"
)

var graph = map[string][]string{
	"you":    {"alice", "bob", "claire"},
	"alice":  {"peggy"},
	"bob":    {"anuj", "peggy"},
	"claire": {"thom", "jonny"},
}

// alice is a direct friend; thom, 2nd degree
var sells = map[string]bool{"alice": true, "thom": true}

func search(queue bool) string {
	waiting := slices.Clone(graph["you"])
	seen := map[string]bool{}
	for len(waiting) > 0 {
		var p string
		if queue {
			p, waiting = waiting[0], waiting[1:]
		} else {
			last := len(waiting) - 1
			p, waiting = waiting[last], waiting[:last]
		}
		if seen[p] {
			continue // already seen
		}
		seen[p] = true
		if sells[p] {
			return p
		}
		waiting = append(waiting, graph[p]...)
	}
	return "nobody"
}

func main() {
	fmt.Println("queue (BFS):", search(true))
	fmt.Println("stack (DFS):", search(false))
}
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
24 = "BFS takes from the front (queue); DFS, from the end (stack)."
29 = "peggy enters twice: marking on enqueue avoids it."
```

```typescript name=seller.ts
const graph = new Map<string, string[]>([
  ["you", ["alice", "bob", "claire"]],
  ["alice", ["peggy"]],
  ["bob", ["anuj", "peggy"]],
  ["claire", ["thom", "jonny"]],
]);
// alice is a direct friend; thom, 2nd degree
const sells = new Set(["alice", "thom"]);

function search(useQueue: boolean): string {
  const waiting = [...graph.get("you")!];
  const seen = new Set<string>();
  while (waiting.length > 0) {
    const p = useQueue ? waiting.shift()! : waiting.pop()!;
    if (seen.has(p)) continue; // already seen
    seen.add(p);
    if (sells.has(p)) return p;
    waiting.push(...(graph.get(p) ?? []));
  }
  return "nobody";
}

console.log(`queue (BFS): ${search(true)}`);
console.log(`stack (DFS): ${search(false)}`);
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
14 = "BFS takes from the front; DFS, from the end."
15 = "Marks on removal: peggy enters the queue twice."
```

```kotlin name=seller.kt
val graph = mapOf(
    "you" to listOf("alice", "bob", "claire"),
    "alice" to listOf("peggy"),
    "bob" to listOf("anuj", "peggy"),
    "claire" to listOf("thom", "jonny"),
    "anuj" to listOf(), "peggy" to listOf(),
    "thom" to listOf(), "jonny" to listOf(),
)
// alice is a direct friend; thom, 2nd degree
val sells = setOf("alice", "thom")

fun search(queue: Boolean): String {
    val waiting = ArrayDeque(graph.getValue("you"))
    val seen = mutableSetOf<String>()
    while (waiting.isNotEmpty()) {
        val p = if (queue) waiting.removeFirst()
                else waiting.removeLast()
        if (!seen.add(p)) continue // already seen
        if (p in sells) return p
        waiting.addAll(graph.getValue(p))
    }
    return "nobody"
}

fun main() {
    println("queue (BFS): ${search(true)}")
    println("stack (DFS): ${search(false)}")
}
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
16 = "The only difference between BFS and DFS: take from the front (queue) or from the end (stack)."
18 = "Marks on removal: peggy, friend of alice and bob, is queued twice. Marking on enqueue avoids it."
```

```php name=seller.php
<?php

declare(strict_types=1);

const GRAPH = [
    "you" => ["alice", "bob", "claire"],
    "alice" => ["peggy"],
    "bob" => ["anuj", "peggy"],
    "claire" => ["thom", "jonny"],
    "anuj" => [], "peggy" => [],
    "thom" => [], "jonny" => [],
];
// alice is a direct friend; thom, 2nd degree
const SELLS = ["alice" => true, "thom" => true];

function search(bool $queue): string
{
    $waiting = new SplQueue();
    foreach (GRAPH["you"] as $friend) {
        $waiting->push($friend);
    }
    $seen = [];
    while (!$waiting->isEmpty()) {
        $p = $queue ? $waiting->shift() : $waiting->pop();
        if (isset($seen[$p])) {
            continue; // already seen
        }
        $seen[$p] = true;
        if (isset(SELLS[$p])) {
            return $p;
        }
        foreach (GRAPH[$p] as $friend) {
            $waiting->push($friend);
        }
    }
    return "nobody";
}

echo "queue (BFS): ", search(true), "\n";
echo "stack (DFS): ", search(false), "\n";
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
24 = "Front: BFS. End: DFS."
```

```cpp name=seller.cpp
#include <deque>
#include <map>
#include <print>
#include <string>
#include <unordered_set>
#include <vector>

const std::map<std::string, std::vector<std::string>> graph = {
    {"you", {"alice", "bob", "claire"}},
    {"alice", {"peggy"}},
    {"bob", {"anuj", "peggy"}},
    {"claire", {"thom", "jonny"}},
    {"anuj", {}},
    {"peggy", {}},
    {"thom", {}},
    {"jonny", {}},
};
// alice is a direct friend; thom, 2nd degree
const std::unordered_set<std::string> sells = {"alice", "thom"};

std::string search(bool queue) {
    const auto& start = graph.at("you");
    std::deque<std::string> waiting(start.begin(), start.end());
    std::unordered_set<std::string> seen;
    while (!waiting.empty()) {
        std::string p = queue ? waiting.front() : waiting.back();
        queue ? waiting.pop_front() : waiting.pop_back();
        if (!seen.insert(p).second) {
            continue; // already seen
        }
        if (sells.contains(p)) {
            return p;
        }
        waiting.append_range(graph.at(p));
    }
    return "nobody";
}

int main() {
    std::println("queue (BFS): {}", search(true));
    std::println("stack (DFS): {}", search(false));
}
```

```output
queue (BFS): alice
stack (DFS): thom
```

```notes
26 = "The only difference between BFS and DFS: front or back of `waiting`."
28 = "Marks only on removal: `peggy`, listed by two people, can be queued twice."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-permissoes.log

{{quiz:c1-incident-1}}

# Fewest steps or lowest cost: Dijkstra

- With weights on the edges, fewest steps and lowest cost are different questions: BFS for the first, Dijkstra for the second.
- Dijkstra takes the cheapest open node from a PriorityQueue, closes it and relaxes its neighbors: O((V + E) log V).
- It only closes the node when taking it from the queue; closing on discovery freezes a wrong price.
- A negative weight breaks Dijkstra, because a closed node never comes back: then it's Bellman-Ford, O(V·E).

## ideia.md

```md
# Fewest steps or lowest cost
- Weighted graph: `Map<String, Map<String, Integer>>`, from where, to where, how much it costs.
- **Dijkstra**: always take the cheapest open node, close it and look at its neighbors.
- **Relax**: if `cost[u] + weight < cost[v]`, lower `cost[v]` and record u as v's parent.
- The "cheapest" comes out of a `PriorityQueue`: **O((V + E) log V)**.
- All weights equal? BFS is enough and cheaper. Negative weight? **Bellman-Ford**.
```

```notes
4 = "Cost to u plus the weight, not just the weight: that's the classic mistake."
```

```panel
kind = "table"
title = "Map with mud, from section 5 of the page"
caption = "With expensive mud, Dijkstra goes around. When the mud gets cheaper, the two agree."
header = ["Mud", "Algorithm", "Steps", "Cost"]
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
    record Node(String id, int cost) {}

    static Map<String, Map<String, Integer>> g =
        Map.of("book", Map.of("poster", 0, "lp", 5),
        "poster", Map.of("bass", 30, "drums", 35),
        "lp", Map.of("bass", 15, "drums", 20),
        "bass", Map.of("piano", 20),
        "drums", Map.of("piano", 10),
        "piano", Map.of());

    public static void main(String[] args) {
        var costs = new HashMap<String, Integer>();
        var parents = new HashMap<String, String>();
        var closed = new HashSet<String>();
        var queue = new PriorityQueue<Node>(
            Comparator.comparingInt(Node::cost));
        costs.put("book", 0);
        queue.add(new Node("book", 0));
        while (!queue.isEmpty()) {
            Node u = queue.poll();
            if (!closed.add(u.id())) continue;
            for (var e : g.get(u.id()).entrySet()) {
                String v = e.getKey();
                int newCost = u.cost() + e.getValue();
                if (newCost < costs.getOrDefault(v,
                        Integer.MAX_VALUE)) {
                    costs.put(v, newCost);
                    parents.put(v, u.id());
                    queue.add(new Node(v, newCost));
                }
            }
        }
        var route = new ArrayList<String>();
        for (String n = "piano"; n != null;
                n = parents.get(n)) route.add(0, n);
        System.out.println("piano: "
            + costs.get("piano")
            + " via " + String.join(" → ", route));
    }
}
```

```output
piano: 35 via book → lp → drums → piano
```

```notes
23 = "Only here does the node close: no future path comes out cheaper than the smallest in the queue."
24 = "Stale entry: the queue doesn't update prices, so I add it again and ignore the repeat."
```

```rust name=dijkstra.rs
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

fn main() {
    let g: HashMap<&str, Vec<(&str, u32)>> = HashMap::from([
        ("book", vec![("poster", 0), ("lp", 5)]),
        ("poster", vec![("bass", 30), ("drums", 35)]),
        ("lp", vec![("bass", 15), ("drums", 20)]),
        ("bass", vec![("piano", 20)]),
        ("drums", vec![("piano", 10)]),
        ("piano", vec![]),
    ]);

    let mut costs: HashMap<&str, u32> = HashMap::from([("book", 0)]);
    let mut parents: HashMap<&str, &str> = HashMap::new();
    let mut closed = HashSet::new();
    let mut queue = BinaryHeap::new();
    queue.push(Reverse((0, "book")));
    while let Some(Reverse((cost, u))) = queue.pop() {
        if !closed.insert(u) {
            continue;
        }
        for &(v, weight) in &g[u] {
            let new = cost + weight;
            if new < *costs.get(v).unwrap_or(&u32::MAX) {
                costs.insert(v, new);
                parents.insert(v, u);
                queue.push(Reverse((new, v)));
            }
        }
    }
    let mut route = vec!["piano"];
    while let Some(&p) = parents.get(route[route.len() - 1]) {
        route.push(p);
    }
    route.reverse();
    println!("piano: {} via {}", costs["piano"], route.join(" -> "));
}
```

```output
piano: 35 via book -> lp -> drums -> piano
```

```notes
20 = "Only here does the node close: no future path comes out cheaper than the smallest in the queue."
28 = "Stale entry: the queue doesn't update prices, so I add it again and ignore the repeat."
```

```python name=dijkstra.py
import heapq
import math

g = {
    "book": {"poster": 0, "lp": 5},
    "poster": {"bass": 30, "drums": 35},
    "lp": {"bass": 15, "drums": 20},
    "bass": {"piano": 20},
    "drums": {"piano": 10},
    "piano": {},
}

costs, parents, closed = {"book": 0}, {}, set()
queue = [(0, "book")]
while queue:
    cost, u = heapq.heappop(queue)
    if u in closed:
        continue
    closed.add(u)
    for v, weight in g[u].items():
        new_cost = cost + weight
        if new_cost < costs.get(v, math.inf):
            costs[v] = new_cost
            parents[v] = u
            heapq.heappush(queue, (new_cost, v))

route, n = [], "piano"
while n is not None:
    route.insert(0, n)
    n = parents.get(n)
print(f"piano: {costs['piano']} via {' → '.join(route)}")
```

```output
piano: 35 via book → lp → drums → piano
```

```notes
19 = "Only here does the node close: no future path comes out cheaper than the smallest in the queue."
17 = "Stale entry: the queue doesn't update prices, so I add it again and ignore the repeat."
```

```go name=dijkstra.go
package main

import (
	"container/heap"
	"fmt"
	"slices"
	"strings"
)

type edge struct {
	to     string
	weight int
}

type node struct {
	id   string
	cost int
}

// queue is a min-heap by cost
type queue []node

func (q queue) Len() int           { return len(q) }
func (q queue) Less(i, j int) bool { return q[i].cost < q[j].cost }
func (q queue) Swap(i, j int)      { q[i], q[j] = q[j], q[i] }
func (q *queue) Push(x any)        { *q = append(*q, x.(node)) }

func (q *queue) Pop() any {
	old := *q
	last := old[len(old)-1]
	*q = old[:len(old)-1]
	return last
}

var graph = map[string][]edge{
	"book":   {{"poster", 0}, {"lp", 5}},
	"poster": {{"bass", 30}, {"drums", 35}},
	"lp":     {{"bass", 15}, {"drums", 20}},
	"bass":   {{"piano", 20}},
	"drums":  {{"piano", 10}},
}

func main() {
	costs := map[string]int{"book": 0}
	parents := map[string]string{}
	closed := map[string]bool{}
	q := &queue{{"book", 0}}
	for q.Len() > 0 {
		u := heap.Pop(q).(node)
		if closed[u.id] {
			continue
		}
		closed[u.id] = true
		for _, e := range graph[u.id] {
			cost := u.cost + e.weight
			if old, ok := costs[e.to]; !ok || cost < old {
				costs[e.to] = cost
				parents[e.to] = u.id
				heap.Push(q, node{e.to, cost})
			}
		}
	}
	route := []string{"piano"}
	for p, ok := parents["piano"]; ok; p, ok = parents[p] {
		route = append(route, p)
	}
	slices.Reverse(route)
	fmt.Println("piano:", costs["piano"], "via", strings.Join(route, " -> "))
}
```

```output
piano: 35 via book -> lp -> drums -> piano
```

```notes
53 = "Only here does the node close: no future path comes out cheaper than the smallest in the queue."
59 = "Stale entry: container/heap does not update prices, so I add it again and ignore the repeat."
```

```typescript name=dijkstra.ts
type Node = { id: string; cost: number };

const g = new Map<string, [string, number][]>([
  ["book", [["poster", 0], ["lp", 5]]],
  ["poster", [["bass", 30], ["drums", 35]]],
  ["lp", [["bass", 15], ["drums", 20]]],
  ["bass", [["piano", 20]]],
  ["drums", [["piano", 10]]],
  ["piano", []],
]);

// JavaScript has no priority queue: a small binary heap
const heap: Node[] = [];

function push(node: Node): void {
  let i = heap.push(node) - 1;
  while (i > 0) {
    const up = (i - 1) >> 1;
    if (heap[up].cost <= heap[i].cost) break;
    [heap[up], heap[i]] = [heap[i], heap[up]];
    i = up;
  }
}

function pop(): Node {
  const top = heap[0];
  const last = heap.pop()!;
  if (heap.length === 0) return top;
  heap[0] = last;
  let i = 0;
  while (true) {
    let min = i;
    for (const c of [2 * i + 1, 2 * i + 2]) {
      if (c < heap.length && heap[c].cost < heap[min].cost) min = c;
    }
    if (min === i) return top;
    [heap[i], heap[min]] = [heap[min], heap[i]];
    i = min;
  }
}

const costs = new Map([["book", 0]]);
const parents = new Map<string, string>();
const closed = new Set<string>();
push({ id: "book", cost: 0 });
while (heap.length > 0) {
  const u = pop();
  if (closed.has(u.id)) continue;
  closed.add(u.id);
  for (const [v, weight] of g.get(u.id)!) {
    const total = u.cost + weight;
    if (total < (costs.get(v) ?? Infinity)) {
      costs.set(v, total);
      parents.set(v, u.id);
      push({ id: v, cost: total });
    }
  }
}

const route: string[] = [];
for (let n: string | undefined = "piano"; n; n = parents.get(n)) {
  route.unshift(n);
}
console.log(`piano: ${costs.get("piano")} via ${route.join(" → ")}`);
```

```output
piano: 35 via book → lp → drums → piano
```

```notes
48 = "Stale entry: this heap does not update prices, so I add the node again and ignore the repeat."
49 = "Only here does the node close: no future path comes out cheaper than the smallest in the queue."
```

```kotlin name=dijkstra.kt
import java.util.PriorityQueue

data class Node(val id: String, val cost: Int)

val g = mapOf(
    "book" to mapOf("poster" to 0, "lp" to 5),
    "poster" to mapOf("bass" to 30, "drums" to 35),
    "lp" to mapOf("bass" to 15, "drums" to 20),
    "bass" to mapOf("piano" to 20),
    "drums" to mapOf("piano" to 10),
    "piano" to mapOf(),
)

fun main() {
    val costs = mutableMapOf("book" to 0)
    val parents = mutableMapOf<String, String>()
    val closed = mutableSetOf<String>()
    val queue = PriorityQueue<Node>(compareBy { it.cost })
    queue.add(Node("book", 0))
    while (queue.isNotEmpty()) {
        val u = queue.remove()
        if (!closed.add(u.id)) continue
        for ((v, weight) in g.getValue(u.id)) {
            val newCost = u.cost + weight
            if (newCost < (costs[v] ?: Int.MAX_VALUE)) {
                costs[v] = newCost
                parents[v] = u.id
                queue.add(Node(v, newCost))
            }
        }
    }
    val route = generateSequence("piano") { parents[it] }
        .toList().asReversed()
    println("piano: ${costs["piano"]} via ${route.joinToString(" → ")}")
}
```

```output
piano: 35 via book → lp → drums → piano
```

```notes
22 = "Only here does the node close: no future path comes out cheaper than the smallest in the queue."
28 = "Stale entry: the queue doesn't update prices, so I add it again and ignore the repeat."
```

```php name=dijkstra.php
<?php

declare(strict_types=1);

const GRAPH = [
    "book" => ["poster" => 0, "lp" => 5],
    "poster" => ["bass" => 30, "drums" => 35],
    "lp" => ["bass" => 15, "drums" => 20],
    "bass" => ["piano" => 20],
    "drums" => ["piano" => 10],
    "piano" => [],
];

/** @var array<string, int> $costs */
$costs = ["book" => 0];
$parents = [];
$closed = [];
$queue = new SplMinHeap();
$queue->insert([0, "book"]);
while (!$queue->isEmpty()) {
    [$cost, $u] = $queue->extract();
    if (isset($closed[$u])) {
        continue;
    }
    $closed[$u] = true;
    foreach (GRAPH[$u] as $v => $weight) {
        $newCost = $cost + $weight;
        if ($newCost < ($costs[$v] ?? PHP_INT_MAX)) {
            $costs[$v] = $newCost;
            $parents[$v] = $u;
            $queue->insert([$newCost, $v]);
        }
    }
}
$route = [];
for ($n = "piano"; $n !== null; $n = $parents[$n] ?? null) {
    array_unshift($route, $n);
}
echo "piano: {$costs["piano"]} via ", implode(" → ", $route), "\n";
```

```output
piano: 35 via book → lp → drums → piano
```

```notes
18 = "Arrays compare item by item: the cost goes first. SplPriorityQueue takes a priority instead."
25 = "The node only closes here."
```

```cpp name=dijkstra.cpp
#include <map>
#include <print>
#include <queue>
#include <set>
#include <string>
#include <vector>

struct Node {
    std::string id;
    int cost;
};

struct Costlier {
    bool operator()(const Node& a, const Node& b) const { return a.cost > b.cost; }
};

const std::map<std::string, std::map<std::string, int>> g = {
    {"book", {{"poster", 0}, {"lp", 5}}},
    {"poster", {{"bass", 30}, {"drums", 35}}},
    {"lp", {{"bass", 15}, {"drums", 20}}},
    {"bass", {{"piano", 20}}},
    {"drums", {{"piano", 10}}},
    {"piano", {}},
};

int main() {
    std::map<std::string, int> costs{{"book", 0}};
    std::map<std::string, std::string> parents;
    std::set<std::string> closed;
    std::priority_queue<Node, std::vector<Node>, Costlier> queue;
    queue.push({"book", 0});
    while (!queue.empty()) {
        Node u = queue.top();
        queue.pop();
        if (!closed.insert(u.id).second) {
            continue;
        }
        for (const auto& [v, weight] : g.at(u.id)) {
            int new_cost = u.cost + weight;
            if (!costs.contains(v) || new_cost < costs.at(v)) {
                costs[v] = new_cost;
                parents[v] = u.id;
                queue.push({v, new_cost});
            }
        }
    }
    std::string route = "piano";
    for (std::string n = "piano"; parents.contains(n); n = parents.at(n)) {
        route = parents.at(n) + " -> " + route;
    }
    std::println("piano: {} via {}", costs.at("piano"), route);
}
```

```output
piano: 35 via book -> lp -> drums -> piano
```

```notes
35 = "Only here does the node close; a repeated entry is skipped."
43 = "The queue doesn't update costs: a cheaper one goes in as a new entry."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Cycles and order: the graph that blocks the deploy

- Dependencies are a directed graph; a valid order exists only for a DAG, and it's the topological sort.
- Kahn: enqueue those with zero pending, take one, decrement its dependents, enqueue whoever hits zero. O(V + E).
- If the order is shorter than the total, there's a cycle: the leftovers are in it or stuck behind it.
- Maven, Spring and PostgreSQL find cycles this way. The fix is to break the cycle, not hide it.

## ideia.md

```md
# Cycles and order
- Dependencies form a directed graph. There's only an order if it's a **DAG** (Directed Acyclic Graph).
- That order is the **topological sort**, and there can be several.
- **Kahn**: count each node's pending dependencies and enqueue those with zero.
- Take one, add it to the order and decrement its dependents; whoever hits zero is enqueued.
- **A node left over means a cycle.** Nobody in a cycle reaches zero pending.
```

```panel
kind = "table"
title = "Where the backend sorts graphs"
caption = "Since Spring Boot 2.6, bean cycles are prohibited by default. Locks always taken in one fixed order never close the loop."
header = ["Where", "Graph", "With a cycle"]
rows = [
  ["Maven, Gradle", "modules", "\"cyclic reference\": the build fails"],
  ["Spring", "beans", "the application doesn't start"],
  ["PostgreSQL", "who waits for whose lock", "\"deadlock detected\": aborts one transaction"],
]
```

## Kahn.java

```java
import java.util.*;

public class Kahn {
    static List<String> order(
            Map<String, List<String>> deps) {
        var pending = new HashMap<String, Integer>();
        var unlocks = new HashMap<String, List<String>>();
        for (var m : deps.keySet()) {
            pending.put(m, deps.get(m).size());
            unlocks.put(m, new ArrayList<>());
        }
        deps.forEach((m, ds) ->
            ds.forEach(d -> unlocks.get(d).add(m)));
        var ready = new ArrayDeque<String>();
        for (var m : deps.keySet())
            if (pending.get(m) == 0) ready.addLast(m);
        var order = new ArrayList<String>();
        while (!ready.isEmpty()) {
            String m = ready.pollFirst();
            order.add(m);
            for (var x : unlocks.get(m)) {
                pending.merge(x, -1, Integer::sum);
                if (pending.get(x) == 0) ready.addLast(x);
            }
        }
        return order;
    }

    static void build(Map<String, List<String>> deps) {
        var o = order(deps);
        if (o.size() == deps.size()) {
            System.out.println("build: " + o);
        } else {
            var left = new ArrayList<>(deps.keySet());
            left.removeAll(o);
            System.out.println("cycle: left over "
                + left);
        }
    }

    public static void main(String[] args) {
        // module -> what it depends on
        var deps = new LinkedHashMap<String,
            List<String>>();
        deps.put("app", List.of("api", "infra"));
        deps.put("api", List.of("domain"));
        deps.put("infra", List.of("domain"));
        deps.put("domain", List.of());
        build(deps);
        deps.put("domain", List.of("app"));
        build(deps);
    }
}
```

```output
build: [domain, api, infra, app]
cycle: left over [app, api, infra, domain]
```

```notes
9 = "Pending = incoming arrows: how many modules must come first."
31 = "Cycle detection comes for free: just compare the sizes."
50 = "One more arrow closes the loop domain, app, api, domain. Nobody is left with zero."
51 = "To leave the cycle, remove an arrow: what both use moves to a third."
```

```rust name=kahn.rs
use std::collections::{HashMap, VecDeque};

type Deps<'a> = Vec<(&'a str, Vec<&'a str>)>;

fn order<'a>(deps: &Deps<'a>) -> Vec<&'a str> {
    let mut pending: HashMap<&str, usize> = HashMap::new();
    let mut unlocks: HashMap<&str, Vec<&str>> = HashMap::new();
    for (m, ds) in deps {
        pending.insert(m, ds.len());
        unlocks.insert(m, Vec::new());
    }
    for (m, ds) in deps {
        for d in ds {
            unlocks.get_mut(d).unwrap().push(m);
        }
    }
    let mut ready = VecDeque::new();
    for (m, _) in deps {
        if pending[m] == 0 {
            ready.push_back(*m);
        }
    }
    let mut order = Vec::new();
    while let Some(m) = ready.pop_front() {
        order.push(m);
        for x in &unlocks[m] {
            *pending.get_mut(x).unwrap() -= 1;
            if pending[x] == 0 {
                ready.push_back(*x);
            }
        }
    }
    order
}

fn build(deps: &Deps) {
    let o = order(deps);
    if o.len() == deps.len() {
        println!("build: {o:?}");
    } else {
        let left: Vec<_> = deps.iter().map(|(m, _)| *m).filter(|m| !o.contains(m)).collect();
        println!("cycle: left over {left:?}");
    }
}

fn main() {
    // module -> what it depends on
    let mut deps: Deps = vec![
        ("app", vec!["api", "infra"]),
        ("api", vec!["domain"]),
        ("infra", vec!["domain"]),
        ("domain", vec![]),
    ];
    build(&deps);
    deps[3].1 = vec!["app"];
    build(&deps);
}
```

```output
build: ["domain", "api", "infra", "app"]
cycle: left over ["app", "api", "infra", "domain"]
```

```notes
9 = "Pending = incoming arrows: how many modules must come first."
38 = "Cycle detection comes for free: just compare the sizes."
55 = "One more arrow closes the loop domain, app, api, domain. Nobody is left with zero."
56 = "To leave the cycle, remove an arrow: what both use moves to a third."
```

```python name=kahn.py
from collections import deque


def order(deps):
    pending = {m: len(ds) for m, ds in deps.items()}
    unlocks = {m: [] for m in deps}
    for m, ds in deps.items():
        for d in ds:
            unlocks[d].append(m)
    ready = deque(m for m in deps if pending[m] == 0)
    done = []
    while ready:
        m = ready.popleft()
        done.append(m)
        for x in unlocks[m]:
            pending[x] -= 1
            if pending[x] == 0:
                ready.append(x)
    return done


def build(deps):
    o = order(deps)
    if len(o) == len(deps):
        print(f"build: [{', '.join(o)}]")
    else:
        left = [m for m in deps if m not in o]
        print(f"cycle: left over [{', '.join(left)}]")


# module -> what it depends on
deps = {
    "app": ["api", "infra"],
    "api": ["domain"],
    "infra": ["domain"],
    "domain": [],
}
build(deps)
deps["domain"] = ["app"]
build(deps)
```

```output
build: [domain, api, infra, app]
cycle: left over [app, api, infra, domain]
```

```notes
5 = "Pending = incoming arrows: how many modules must come first. The stdlib has `graphlib` for this."
24 = "Cycle detection comes for free: just compare the sizes."
39 = "One more arrow closes the loop domain, app, api, domain. Nobody is left with zero."
```

```go name=kahn.go
package main

import (
	"fmt"
	"slices"
)

type module struct {
	name string
	deps []string
}

func order(mods []module) []string {
	pending := map[string]int{}
	unlocks := map[string][]string{}
	var ready, done []string
	for _, m := range mods {
		pending[m.name] = len(m.deps)
		for _, d := range m.deps {
			unlocks[d] = append(unlocks[d], m.name)
		}
		if len(m.deps) == 0 {
			ready = append(ready, m.name)
		}
	}
	for len(ready) > 0 {
		m := ready[0]
		ready = ready[1:]
		done = append(done, m)
		for _, x := range unlocks[m] {
			pending[x]--
			if pending[x] == 0 {
				ready = append(ready, x)
			}
		}
	}
	return done
}

func build(mods []module) {
	done := order(mods)
	if len(done) == len(mods) {
		fmt.Println("build:", done)
		return
	}
	var left []string
	for _, m := range mods {
		if !slices.Contains(done, m.name) {
			left = append(left, m.name)
		}
	}
	fmt.Println("cycle: left over", left)
}

func main() {
	// module -> what it depends on
	mods := []module{
		{"app", []string{"api", "infra"}},
		{"api", []string{"domain"}},
		{"infra", []string{"domain"}},
		{"domain", nil},
	}
	build(mods)
	mods[3].deps = []string{"app"}
	build(mods)
}
```

```output
build: [domain api infra app]
cycle: left over [app api infra domain]
```

```notes
18 = "Pending = incoming arrows: how many modules must come first."
42 = "Cycle detection comes for free: just compare the sizes."
64 = "One more arrow closes the loop domain, app, api, domain. Nobody is left with zero."
65 = "To leave the cycle, remove an arrow: what both use moves to a third."
```

```typescript name=kahn.ts
type Deps = Map<string, string[]>;

function order(deps: Deps): string[] {
  const pending = new Map<string, number>();
  const unlocks = new Map<string, string[]>();
  for (const [m, ds] of deps) {
    pending.set(m, ds.length);
    for (const d of ds) unlocks.set(d, [...(unlocks.get(d) ?? []), m]);
  }
  const ready = [...deps.keys()].filter((m) => pending.get(m) === 0);
  // the loop also visits what is pushed while it runs
  for (const m of ready) {
    for (const x of unlocks.get(m) ?? []) {
      pending.set(x, pending.get(x)! - 1);
      if (pending.get(x) === 0) ready.push(x);
    }
  }
  return ready;
}

function build(deps: Deps): void {
  const done = order(deps);
  if (done.length === deps.size) {
    console.log(`build: [${done.join(", ")}]`);
  } else {
    const left = [...deps.keys()].filter((m) => !done.includes(m));
    console.log(`cycle: left over [${left.join(", ")}]`);
  }
}

// module -> what it depends on
const deps: Deps = new Map([
  ["app", ["api", "infra"]],
  ["api", ["domain"]],
  ["infra", ["domain"]],
  ["domain", []],
]);
build(deps);
deps.set("domain", ["app"]);
build(deps);
```

```output
build: [domain, api, infra, app]
cycle: left over [app, api, infra, domain]
```

```notes
7 = "Pending = incoming arrows: how many modules must come first."
23 = "Cycle detection comes for free: just compare the sizes."
39 = "One more arrow closes the loop domain, app, api, domain. Nobody is left with zero."
```

```kotlin name=kahn.kt
fun order(deps: Map<String, List<String>>): List<String> {
    val pending = deps.mapValues { it.value.size }.toMutableMap()
    val unlocks = deps.keys.associateWith { mutableListOf<String>() }
    for ((m, needs) in deps)
        for (d in needs) unlocks.getValue(d).add(m)
    val ready = ArrayDeque(deps.keys.filter { pending[it] == 0 })
    val order = mutableListOf<String>()
    while (ready.isNotEmpty()) {
        val m = ready.removeFirst()
        order.add(m)
        for (x in unlocks.getValue(m)) {
            val left = pending.getValue(x) - 1
            pending[x] = left
            if (left == 0) ready.addLast(x)
        }
    }
    return order
}

fun build(deps: Map<String, List<String>>) {
    val o = order(deps)
    if (o.size == deps.size) println("build: $o")
    else println("cycle: left over ${deps.keys - o.toSet()}")
}

fun main() {
    // module -> what it depends on
    val deps = mutableMapOf(
        "app" to listOf("api", "infra"),
        "api" to listOf("domain"),
        "infra" to listOf("domain"),
        "domain" to listOf(),
    )
    build(deps)
    deps["domain"] = listOf("app")
    build(deps)
}
```

```output
build: [domain, api, infra, app]
cycle: left over [app, api, infra, domain]
```

```php name=kahn.php
<?php

declare(strict_types=1);

/**
 * @param array<string, list<string>> $deps
 * @return list<string>
 */
function order(array $deps): array
{
    $pending = [];
    $unlocks = [];
    foreach ($deps as $module => $needs) {
        $pending[$module] = count($needs);
        foreach ($needs as $need) {
            $unlocks[$need][] = $module;
        }
    }
    $ready = new SplQueue();
    foreach ($pending as $module => $count) {
        if ($count === 0) {
            $ready->enqueue($module);
        }
    }
    $order = [];
    while (!$ready->isEmpty()) {
        $module = $ready->dequeue();
        $order[] = $module;
        foreach ($unlocks[$module] ?? [] as $next) {
            if (--$pending[$next] === 0) {
                $ready->enqueue($next);
            }
        }
    }
    return $order;
}

/** @param array<string, list<string>> $deps */
function build(array $deps): void
{
    $order = order($deps);
    if (count($order) === count($deps)) {
        echo "build: [", implode(", ", $order), "]\n";
        return;
    }
    $left = array_diff(array_keys($deps), $order);
    echo "cycle: left over [", implode(", ", $left), "]\n";
}

// module -> what it depends on
$deps = [
    "app" => ["api", "infra"],
    "api" => ["domain"],
    "infra" => ["domain"],
    "domain" => [],
];
build($deps);
$deps["domain"] = ["app"];
build($deps);
```

```output
build: [domain, api, infra, app]
cycle: left over [app, api, infra, domain]
```

```notes
14 = "Pending = incoming arrows."
42 = "Comparing sizes detects the cycle."
58 = "This arrow closes a loop."
```

```cpp name=kahn.cpp
#include <algorithm>
#include <deque>
#include <map>
#include <print>
#include <string>
#include <utility>
#include <vector>

using Deps = std::vector<std::pair<std::string, std::vector<std::string>>>;

std::vector<std::string> topo_order(const Deps& deps) {
    std::map<std::string, std::size_t> pending;
    std::map<std::string, std::vector<std::string>> unlocks;
    for (const auto& [m, ds] : deps) {
        pending[m] = ds.size();
        for (const auto& d : ds) {
            unlocks[d].push_back(m);
        }
    }
    std::deque<std::string> ready;
    for (const auto& [m, ds] : deps) {
        if (pending[m] == 0) {
            ready.push_back(m);
        }
    }
    std::vector<std::string> done;
    while (!ready.empty()) {
        std::string m = ready.front();
        ready.pop_front();
        done.push_back(m);
        for (const auto& x : unlocks[m]) {
            if (--pending[x] == 0) {
                ready.push_back(x);
            }
        }
    }
    return done;
}

std::string join(const std::vector<std::string>& names) {
    std::string s;
    for (const auto& n : names) {
        s += s.empty() ? n : ", " + n;
    }
    return s;
}

void build(const Deps& deps) {
    auto o = topo_order(deps);
    if (o.size() == deps.size()) {
        std::println("build: {}", join(o));
        return;
    }
    std::vector<std::string> left_over;
    for (const auto& [m, ds] : deps) {
        if (!std::ranges::contains(o, m)) {
            left_over.push_back(m);
        }
    }
    std::println("cycle: left over {}", join(left_over));
}

int main() {
    // module -> what it depends on
    Deps deps = {
        {"app", {"api", "infra"}},
        {"api", {"domain"}},
        {"infra", {"domain"}},
        {"domain", {}},
    };
    build(deps);
    deps.back().second = {"app"};
    build(deps);
}
```

```output
build: domain, api, infra, app
cycle: left over app, api, infra, domain
```

```notes
15 = "`pending` counts incoming arrows: modules that must come first."
50 = "Comparing the two sizes detects the cycle for free."
72 = "One more arrow closes the loop: no module is left with zero."
```

## incidente-startup.log

{{quiz:c3-incident-1}}

# Deeper: what the interviewer digs into

- Cycle in a directed graph: DFS with three colors; an arrow to a gray node, still on the current path, is a cycle.
- Bellman-Ford relaxes everything V − 1 times; if round V still improves, there's a negative cycle.
- Services that call each other synchronously on startup form the same cycle, across machines.
- BFS with a billion users: depth 2, store partitioned by id, parallel batches and a fan-out cap.

## Cycle.java

```java
import java.util.*;

public class Cycle {
    static List<List<Integer>> g;
    static int[] color; // 0 white, 1 gray, 2 black
    static Deque<Integer> trail = new ArrayDeque<>();

    static boolean hasCycle(int u) {
        color[u] = 1;
        trail.addLast(u);
        for (int v : g.get(u)) {
            if (color[v] == 1) {
                trail.addLast(v);
                return true;
            }
            if (color[v] == 0 && hasCycle(v))
                return true;
        }
        trail.removeLast();
        color[u] = 2;
        return false;
    }

    static void test(String[] names, int[][] arrows) {
        g = new ArrayList<>();
        for (var n : names) g.add(new ArrayList<>());
        for (var a : arrows) g.get(a[0]).add(a[1]);
        color = new int[names.length];
        trail.clear();
        for (int u = 0; u < names.length; u++) {
            if (color[u] == 0 && hasCycle(u)) {
                int end = trail.getLast();
                var c = new ArrayList<String>();
                for (int x : trail)
                    if (x == end || !c.isEmpty())
                        c.add(names[x]);
                System.out.println(
                    String.join(" → ", c));
                return;
            }
        }
        System.out.println("no cycle");
    }

    public static void main(String[] args) {
        String[] beans =
            {"controller", "order", "payment"};
        // controller uses both; order uses payment
        test(beans, new int[][] {{0, 1}, {0, 2},
            {1, 2}});
        // and now payment uses order back
        test(beans, new int[][] {{0, 1}, {1, 2},
            {2, 1}});
    }
}
```

```output
no cycle
order → payment → order
```

```notes
12 = "Gray = still on the current path: a back edge, and that's a cycle. It's Spring's bean \"currently in creation\"."
20 = "Black: reaching it from another branch isn't a loop. In the 1st test, payment is already black."
```

```rust name=cycle.rs
const WHITE: u8 = 0;
const GRAY: u8 = 1;
const BLACK: u8 = 2;

fn has_cycle(u: usize, g: &[Vec<usize>], color: &mut [u8], trail: &mut Vec<usize>) -> bool {
    color[u] = GRAY;
    trail.push(u);
    for &v in &g[u] {
        if color[v] == GRAY {
            trail.push(v);
            return true;
        }
        if color[v] == WHITE && has_cycle(v, g, color, trail) {
            return true;
        }
    }
    trail.pop();
    color[u] = BLACK;
    false
}

fn test(names: &[&str], arrows: &[(usize, usize)]) {
    let mut g = vec![Vec::new(); names.len()];
    for &(from, to) in arrows {
        g[from].push(to);
    }
    let mut color = vec![WHITE; names.len()];
    let mut trail = Vec::new();
    for u in 0..names.len() {
        if color[u] == WHITE && has_cycle(u, &g, &mut color, &mut trail) {
            let end = *trail.last().unwrap();
            let start = trail.iter().position(|&x| x == end).unwrap();
            let c: Vec<&str> = trail[start..].iter().map(|&x| names[x]).collect();
            println!("{}", c.join(" -> "));
            return;
        }
    }
    println!("no cycle");
}

fn main() {
    let beans = ["controller", "order", "payment"];
    // controller uses both; order uses payment
    test(&beans, &[(0, 1), (0, 2), (1, 2)]);
    // and now payment uses order back
    test(&beans, &[(0, 1), (1, 2), (2, 1)]);
}
```

```output
no cycle
order -> payment -> order
```

```notes
9 = "Gray = still on the current path: a back edge, and that's a cycle. It's Spring's bean \"currently in creation\"."
18 = "Black: reaching it from another branch isn't a loop. In the 1st test, payment is already black."
```

```python name=cycle.py
def has_cycle(u, g, color, trail):
    color[u] = 1  # gray: on the current path
    trail.append(u)
    for v in g[u]:
        if color[v] == 1:
            trail.append(v)
            return True
        if color[v] == 0 and has_cycle(v, g, color, trail):
            return True
    trail.pop()
    color[u] = 2  # black: finished
    return False


def test(names, arrows):
    g = [[] for _ in names]
    for a, b in arrows:
        g[a].append(b)
    color, trail = [0] * len(names), []
    for u in range(len(names)):
        if color[u] == 0 and has_cycle(u, g, color, trail):
            loop = trail[trail.index(trail[-1]) :]
            print(" → ".join(names[x] for x in loop))
            return
    print("no cycle")


beans = ["controller", "order", "payment"]
# controller uses both; order uses payment
test(beans, [(0, 1), (0, 2), (1, 2)])
# and now payment uses order back
test(beans, [(0, 1), (1, 2), (2, 1)])
```

```output
no cycle
order → payment → order
```

```notes
2 = "Gray = still on the current path: a back edge to it is a cycle."
11 = "Black: reaching it from another branch isn't a loop. In the 1st test, payment is already black."
```

```go name=cycle.go
package main

import (
	"fmt"
	"slices"
	"strings"
)

const (
	white = iota
	gray
	black
)

type search struct {
	graph [][]int
	color []int
	trail []int
}

func (s *search) hasCycle(u int) bool {
	s.color[u] = gray
	s.trail = append(s.trail, u)
	for _, v := range s.graph[u] {
		if s.color[v] == gray {
			s.trail = append(s.trail, v)
			return true
		}
		if s.color[v] == white && s.hasCycle(v) {
			return true
		}
	}
	s.trail = s.trail[:len(s.trail)-1]
	s.color[u] = black
	return false
}

func test(names []string, arrows [][2]int) {
	s := &search{graph: make([][]int, len(names)), color: make([]int, len(names))}
	for _, a := range arrows {
		s.graph[a[0]] = append(s.graph[a[0]], a[1])
	}
	for u := range names {
		if s.color[u] == white && s.hasCycle(u) {
			end := s.trail[len(s.trail)-1]
			var path []string
			for _, x := range s.trail[slices.Index(s.trail, end):] {
				path = append(path, names[x])
			}
			fmt.Println(strings.Join(path, " -> "))
			return
		}
	}
	fmt.Println("no cycle")
}

func main() {
	beans := []string{"controller", "order", "payment"}
	// controller uses both; order uses payment
	test(beans, [][2]int{{0, 1}, {0, 2}, {1, 2}})
	// and now payment uses order back
	test(beans, [][2]int{{0, 1}, {1, 2}, {2, 1}})
}
```

```output
no cycle
order -> payment -> order
```

```notes
25 = "Gray = still on the current path: a back edge, and that's a cycle."
34 = "Black: reaching it from another branch isn't a loop. In the 1st test, payment is already black."
```

```typescript name=cycle.ts
type Color = "white" | "gray" | "black";

function findCycle(names: string[], arrows: [number, number][]): string {
  const graph: number[][] = names.map(() => []);
  for (const [from, to] of arrows) graph[from].push(to);
  const color: Color[] = names.map(() => "white");
  const trail: number[] = [];

  function visit(u: number): boolean {
    color[u] = "gray";
    trail.push(u);
    for (const v of graph[u]) {
      if (color[v] === "gray") {
        trail.push(v);
        return true;
      }
      if (color[v] === "white" && visit(v)) return true;
    }
    trail.pop();
    color[u] = "black";
    return false;
  }

  for (let u = 0; u < names.length; u++) {
    if (color[u] === "white" && visit(u)) {
      const loop = trail.slice(trail.indexOf(trail.at(-1)!));
      return loop.map((x) => names[x]).join(" → ");
    }
  }
  return "no cycle";
}

const beans = ["controller", "order", "payment"];
// controller uses both; order uses payment
console.log(findCycle(beans, [[0, 1], [0, 2], [1, 2]]));
// and now payment uses order back
console.log(findCycle(beans, [[0, 1], [1, 2], [2, 1]]));
```

```output
no cycle
order → payment → order
```

```notes
13 = "Gray = still on the current path: a back edge, and that's a cycle."
20 = "Black: reaching it from another branch isn't a loop. In the 1st test, payment is already black."
```

```kotlin name=cycle.kt
enum class Color { WHITE, GRAY, BLACK }

fun findCycle(
    names: List<String>,
    arrows: List<Pair<Int, Int>>,
): List<String>? {
    val next = List(names.size) { mutableListOf<Int>() }
    for ((from, to) in arrows) next[from].add(to)
    val color = MutableList(names.size) { Color.WHITE }
    val trail = mutableListOf<Int>()

    fun visit(u: Int): Boolean {
        color[u] = Color.GRAY
        trail.add(u)
        for (v in next[u]) {
            if (color[v] == Color.GRAY) {
                trail.add(v)
                return true
            }
            if (color[v] == Color.WHITE && visit(v)) return true
        }
        trail.removeLast()
        color[u] = Color.BLACK
        return false
    }

    for (u in names.indices)
        if (color[u] == Color.WHITE && visit(u))
            return trail.dropWhile { it != trail.last() }
                .map { names[it] }
    return null
}

fun main() {
    val beans = listOf("controller", "order", "payment")
    // controller uses both; order uses payment
    val before = listOf(0 to 1, 0 to 2, 1 to 2)
    // and now payment uses order back
    val after = listOf(0 to 1, 1 to 2, 2 to 1)
    for (arrows in listOf(before, after)) {
        val cycle = findCycle(beans, arrows)
        println(cycle?.joinToString(" → ") ?: "no cycle")
    }
}
```

```output
no cycle
order → payment → order
```

```notes
16 = "Gray = still on the current path: a back edge, and that's a cycle. It's Spring's bean \"currently in creation\"."
23 = "Black: reaching it from another branch isn't a loop. In the 1st test, payment is already black."
```

```php name=cycle.php
<?php

declare(strict_types=1);

const WHITE = 0;
const GRAY = 1; // still on the current path
const BLACK = 2;

/**
 * @param array<int, list<int>> $graph
 * @param array<int, int> $color
 * @param list<int> $trail
 */
function hasCycle(array $graph, int $u, array &$color,
    array &$trail): bool
{
    $color[$u] = GRAY;
    $trail[] = $u;
    foreach ($graph[$u] as $v) {
        if ($color[$v] === GRAY) {
            $trail[] = $v;
            return true;
        }
        if ($color[$v] === WHITE
            && hasCycle($graph, $v, $color, $trail)) {
            return true;
        }
    }
    array_pop($trail);
    $color[$u] = BLACK;
    return false;
}

/**
 * @param list<string> $names
 * @param list<array{int, int}> $arrows
 */
function check(array $names, array $arrows): void
{
    $graph = array_fill(0, count($names), []);
    foreach ($arrows as [$from, $to]) {
        $graph[$from][] = $to;
    }
    $color = array_fill(0, count($names), WHITE);
    foreach (array_keys($names) as $u) {
        $trail = [];
        if ($color[$u] === WHITE
            && hasCycle($graph, $u, $color, $trail)) {
            $start = (int) array_search(end($trail), $trail, true);
            $cycle = array_slice($trail, $start);
            echo implode(" → ",
                array_map(fn (int $x) => $names[$x], $cycle)), "\n";
            return;
        }
    }
    echo "no cycle\n";
}

$services = ["controller", "order", "payment"];
// controller uses both; order uses payment
check($services, [[0, 1], [0, 2], [1, 2]]);
// and now payment uses order back
check($services, [[0, 1], [1, 2], [2, 1]]);
```

```output
no cycle
order → payment → order
```

```notes
20 = "Gray = on the current path: a cycle."
30 = "Black = done."
```

```cpp name=cycle.cpp
#include <print>
#include <string>
#include <utility>
#include <vector>

std::vector<std::vector<int>> g;
std::vector<int> color; // 0 white, 1 gray, 2 black
std::vector<int> trail;

bool has_cycle(int u) {
    color[u] = 1;
    trail.push_back(u);
    for (int v : g[u]) {
        if (color[v] == 1) {
            trail.push_back(v);
            return true;
        }
        if (color[v] == 0 && has_cycle(v)) {
            return true;
        }
    }
    trail.pop_back();
    color[u] = 2;
    return false;
}

using Arrows = std::vector<std::pair<int, int>>;

void test(const std::vector<std::string>& names, const Arrows& arrows) {
    g.assign(names.size(), {});
    for (auto [from, to] : arrows) {
        g[from].push_back(to);
    }
    color.assign(names.size(), 0);
    trail.clear();
    for (int u = 0; u < std::ssize(names); ++u) {
        if (color[u] == 0 && has_cycle(u)) {
            int end = trail.back();
            std::string path;
            for (int x : trail) {
                if (x == end || !path.empty()) {
                    path += (path.empty() ? "" : " -> ") + names[x];
                }
            }
            std::println("{}", path);
            return;
        }
    }
    std::println("no cycle");
}

int main() {
    std::vector<std::string> beans = {"controller", "order", "payment"};
    // controller uses both; order uses payment
    test(beans, {{0, 1}, {0, 2}, {1, 2}});
    // and now payment uses order back
    test(beans, {{0, 1}, {1, 2}, {2, 1}});
}
```

```output
no cycle
order -> payment -> order
```

```notes
14 = "Gray is still on the current path: an arrow back to it is a cycle."
18 = "Black is finished: reaching it from another branch isn't a loop."
```

```panel
kind = "table"
title = "Negative edge, the page's example"
caption = "Each round gets right the paths with one more edge. Without repeating a point, a path uses at most V − 1 edges. If one more round still lowers a cost, there's a cycle that gets cheaper on every lap: a negative cycle."
header = ["", "Dijkstra", "Bellman-Ford"]
rows = [
  ["Drums", "R$ 35, wrong", "R$ 33, right"],
  ["How", "closes the node and never comes back", "relaxes every edge, round after round"],
  ["Cost", "O((V + E) log V)", "O(V·E)"],
]
```

```panel
kind = "list"
title = "Graphs in production"
items = [
  "A recursive DFS on a graph with millions of nodes overflows the thread's stack.",
  "The version with an explicit `ArrayDeque` doesn't overflow.",
  "A billion users don't fit on one machine: the friend lists live in a store partitioned by id.",
  "Two hops: fetch the friends of friends in parallel batches and put a cap on fan-out. Whoever has millions of connections blows up the 2nd level.",
]
```

## incidente-subida.log

{{quiz:c4-incident-1}}
