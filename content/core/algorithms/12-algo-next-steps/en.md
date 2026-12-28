+++
title = "Trees, indexes and secrets"
npc = "Astronomer Ramagem"
hello = [
  "From up here you can already see a good part of the tower, apprentice.",
  "Trees, indexes, passwords and secrets: each door leads to a bigger subject.",
]
after = "Password with salt and slowness, tree always balanced. Now you see far."

[techniques.balanced-bst]
name = "Self-balancing tree"
desc = "Keys inserted in order bend the plain tree into O(n); AVL or red-black rotates nodes and keeps the height at O(log n)."

[techniques.inverted-index]
name = "Inverted index"
desc = "Word to set of pages in a hash table; searching for several words is the intersection."

[techniques.slow-password-hash]
name = "Slow hash with salt"
desc = "A password is stored with bcrypt or Argon2, slow on purpose and salted; SHA-256 is for integrity."
+++

# Height is the cost

- In a BST, search and insert cost the height: O(log n) if balanced, O(n) if the keys arrive in order.
- TreeMap and TreeSet are red-black trees: they rotate nodes on insert and guarantee O(log n). They also give next, previous and ranges, which HashMap does not.
- A database uses a B-tree because the cost is a page read: hundreds of keys per node, 3 or 4 levels for billions of rows, and the upper levels stay in the cache.

## ideia.md

```md
# Height is the cost
- **BST** (Binary Search Tree): smaller to the left, larger to the right.
- Search and insert go down one level per question: **O(height)**.
- Balanced, the height is ~log₂ n. Keys in order always go to the same side: the tree becomes a list, **O(n)**.
- **AVL** (Adelson-Velsky and Landis, the authors) and **red-black** rotate nodes on insert and keep O(log n).
- `TreeMap` and `TreeSet` are ready-made red-black trees.
- **B-tree**: a wide node, the size of a disk page, with hundreds of keys.
```

```notes
4 = "When the amount doubles, the balanced tree gains only 1 level."
6 = "Use TreeMap for the next one after x, or a range. The rest is HashMap's."
```

```panel
kind = "table"
title = "Height with 1 billion keys"
caption = "On disk, each level can cost one page read."
header = ["Tree", "Levels"]
rows = [
  ["bent BST (keys in order)", "10⁹"],
  ["perfect BST", "~30"],
  ["red-black", "up to ~60"],
  ["B-tree, 500 keys per node", "4"],
]
```

## Tree.java

```java
import java.util.List;
import java.util.TreeSet;

public class Tree {
    static class Node {
        int key;
        Node left, right; // smaller, larger
        Node(int k) { key = k; }
    }

    // "larger or smaller?" until an empty branch
    static Node insert(Node node, int k) {
        if (node == null) return new Node(k);
        if (k < node.key) node.left = insert(node.left, k);
        else if (k > node.key)
            node.right = insert(node.right, k);
        return node;
    }

    // height = most questions in one search
    static int height(Node node) {
        if (node == null) return 0;
        return 1 + Math.max(height(node.left),
                            height(node.right));
    }

    public static void main(String[] args) {
        var orders = List.of(
            List.of(1, 2, 3, 4, 5, 6, 7),
            List.of(4, 2, 6, 1, 3, 5, 7));
        for (List<Integer> order : orders) {
            Node root = null;
            for (int k : order)
                root = insert(root, k);
            System.out.println(order + " -> height "
                + height(root));
        }
        // TreeSet: red-black, balances itself
        var set = new TreeSet<>(orders.get(0));
        System.out.println("TreeSet, first > 5: "
            + set.higher(5));
    }
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> height 7
[4, 2, 6, 1, 3, 5, 7] -> height 3
TreeSet, first > 5: 6
```

```notes
30 = "The same 7 numbers, only the order changes."
39 = "Red-black: it got 1..7 in order and stays shallow."
```

```rust name=tree.rs
use std::collections::BTreeSet;

struct Node {
    key: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

// "larger or smaller?" until an empty branch
fn insert(node: Option<Box<Node>>, k: i32) -> Option<Box<Node>> {
    let Some(mut node) = node else {
        return Some(Box::new(Node { key: k, left: None, right: None }));
    };
    if k < node.key {
        node.left = insert(node.left.take(), k);
    } else if k > node.key {
        node.right = insert(node.right.take(), k);
    }
    Some(node)
}

// height = most questions in one search
fn height(node: &Option<Box<Node>>) -> usize {
    match node {
        None => 0,
        Some(n) => 1 + height(&n.left).max(height(&n.right)),
    }
}

fn main() {
    let orders = [[1, 2, 3, 4, 5, 6, 7], [4, 2, 6, 1, 3, 5, 7]];
    for order in orders {
        let mut root = None;
        for k in order {
            root = insert(root, k);
        }
        println!("{:?} -> height {}", order, height(&root));
    }
    // BTreeSet: B-tree, balances itself
    let set: BTreeSet<i32> = orders[0].into_iter().collect();
    println!("BTreeSet, first > 5: {:?}", set.range(6..).next());
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> height 7
[4, 2, 6, 1, 3, 5, 7] -> height 3
BTreeSet, first > 5: Some(6)
```

```notes
31 = "Same 7 numbers, only the order changes."
40 = "The std B-tree balances itself, and range(6..) finds the next larger one without scanning."
```

```python name=tree.py
from bisect import bisect_right
from dataclasses import dataclass


@dataclass
class Node:
    key: int
    left: "Node | None" = None  # smaller
    right: "Node | None" = None  # larger


# "larger or smaller?" until an empty branch
def insert(node, key):
    if node is None:
        return Node(key)
    if key < node.key:
        node.left = insert(node.left, key)
    elif key > node.key:
        node.right = insert(node.right, key)
    return node


# height = most questions in one search
def height(node):
    if node is None:
        return 0
    return 1 + max(height(node.left), height(node.right))


orders = [[1, 2, 3, 4, 5, 6, 7], [4, 2, 6, 1, 3, 5, 7]]
for order in orders:
    root = None
    for key in order:
        root = insert(root, key)
    print(f"{order} -> height {height(root)}")

# no balanced tree in the stdlib: a sorted list + bisect
keys = sorted(orders[0])
print("sorted list, first > 5:", keys[bisect_right(keys, 5)])
```

```output
[1, 2, 3, 4, 5, 6, 7] -> height 7
[4, 2, 6, 1, 3, 5, 7] -> height 3
sorted list, first > 5: 6
```

```notes
31 = "The same 7 numbers, only the order changes."
38 = "`bisect` searches fast; inserting is O(n)."
```

```go name=tree.go
package main

import (
	"fmt"
	"slices"
)

type node struct {
	key         int
	left, right *node // smaller, larger
}

// "larger or smaller?" until an empty branch
func insert(n *node, k int) *node {
	if n == nil {
		return &node{key: k}
	}
	if k < n.key {
		n.left = insert(n.left, k)
	} else if k > n.key {
		n.right = insert(n.right, k)
	}
	return n
}

// height = most questions in one search
func height(n *node) int {
	if n == nil {
		return 0
	}
	return 1 + max(height(n.left), height(n.right))
}

func main() {
	orders := [][]int{
		{1, 2, 3, 4, 5, 6, 7},
		{4, 2, 6, 1, 3, 5, 7},
	}
	for _, order := range orders {
		var root *node
		for _, k := range order {
			root = insert(root, k)
		}
		fmt.Println(order, "-> height", height(root))
	}
	// no balanced tree in the stdlib: sorted slice + search
	keys := slices.Sorted(slices.Values(orders[0]))
	i, _ := slices.BinarySearch(keys, 6)
	fmt.Println("sorted slice, first > 5:", keys[i])
}
```

```output
[1 2 3 4 5 6 7] -> height 7
[4 2 6 1 3 5 7] -> height 3
sorted slice, first > 5: 6
```

```notes
35 = "Same 7 numbers, new order."
48 = "Fast search; insert is O(n)."
```

```typescript name=tree.ts
type Branch = { key: number; left?: Branch; right?: Branch };

// "larger or smaller?" until an empty branch
function insert(node: Branch | undefined, key: number): Branch {
  if (!node) return { key }; // left: smaller, right: larger
  if (key < node.key) node.left = insert(node.left, key);
  else if (key > node.key) node.right = insert(node.right, key);
  return node;
}

// height = most questions in one search
function height(node?: Branch): number {
  if (!node) return 0;
  return 1 + Math.max(height(node.left), height(node.right));
}

const orders = [
  [1, 2, 3, 4, 5, 6, 7],
  [4, 2, 6, 1, 3, 5, 7],
];
for (const order of orders) {
  let root: Branch | undefined;
  for (const key of order) root = insert(root, key);
  console.log(`${order.join(" ")} -> height ${height(root)}`);
}

// no balanced tree built into JS: sorted array + halving
const keys = orders[1]!.toSorted((a, b) => a - b);
let low = 0;
let high = keys.length;
while (low < high) {
  const mid = (low + high) >>> 1;
  if (keys[mid]! <= 5) low = mid + 1;
  else high = mid;
}
console.log(`sorted array, first > 5: ${keys[low]}`);
```

```output
1 2 3 4 5 6 7 -> height 7
4 2 6 1 3 5 7 -> height 3
sorted array, first > 5: 6
```

```notes
21 = "The same 7 numbers, only the order changes."
28 = "A sorted array is searched by halves, but inserting in the middle is O(n)."
```

```kotlin name=tree.kt
import java.util.TreeSet

class Node(val key: Int) {
    var left: Node? = null // smaller
    var right: Node? = null // larger
}

// "larger or smaller?" until an empty branch
fun insert(node: Node?, key: Int): Node {
    if (node == null) return Node(key)
    if (key < node.key) node.left = insert(node.left, key)
    else if (key > node.key) node.right = insert(node.right, key)
    return node
}

// height = most questions in one search
fun height(node: Node?): Int =
    if (node == null) 0
    else 1 + maxOf(height(node.left), height(node.right))

fun main() {
    val orders = listOf(
        listOf(1, 2, 3, 4, 5, 6, 7),
        listOf(4, 2, 6, 1, 3, 5, 7),
    )
    for (order in orders) {
        val root = order.fold(null, ::insert)
        println("$order -> height ${height(root)}")
    }
    // TreeSet: red-black, balances itself
    val set = TreeSet(orders[0])
    println("TreeSet, first > 5: ${set.higher(5)}")
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> height 7
[4, 2, 6, 1, 3, 5, 7] -> height 3
TreeSet, first > 5: 6
```

```notes
24 = "The same 7 numbers, only the order changes."
31 = "sortedSetOf() and sortedMapOf() use these trees."
```

```ruby name=tree.rb
Node = Struct.new(:key, :low, :high)

def insert(root, key)
  return Node.new(key) if root.nil?

  if key < root.key
    root.low = insert(root.low, key)
  elsif key > root.key
    root.high = insert(root.high, key)
  end
  root # repeated key: nothing changes
end

def height(node)
  return 0 if node.nil?

  1 + [height(node.low), height(node.high)].max
end

[[1, 2, 3, 4, 5, 6, 7], [4, 2, 6, 1, 3, 5, 7]].each do |order|
  root = order.reduce(nil) { |r, key| insert(r, key) }
  puts "inserted #{order} -> height #{height(root)}"
end

# Ruby ships no balanced tree: sorted array and binary search
sorted = [4, 2, 6, 1, 3, 5, 7].sort
puts "first above 5: #{sorted.bsearch { it > 5 }}"
```

```output
inserted [1, 2, 3, 4, 5, 6, 7] -> height 7
inserted [4, 2, 6, 1, 3, 5, 7] -> height 3
first above 5: 6
```

```notes
22 = "The same 7 numbers, only the order changes."
```

```cpp name=tree.cpp
#include <algorithm>
#include <memory>
#include <print>
#include <set>
#include <vector>

struct Node {
    int key;
    std::unique_ptr<Node> left, right; // smaller, larger
};

// "larger or smaller?" until an empty branch
void insert(std::unique_ptr<Node>& node, int k) {
    if (!node) {
        node = std::make_unique<Node>(k);
    } else if (k < node->key) {
        insert(node->left, k);
    } else if (k > node->key) {
        insert(node->right, k);
    }
}

// height = most questions in one search
int height(const Node* node) {
    if (!node)
        return 0;
    return 1 + std::max(height(node->left.get()), height(node->right.get()));
}

int main() {
    const std::vector<std::vector<int>> orders = {
        {1, 2, 3, 4, 5, 6, 7},
        {4, 2, 6, 1, 3, 5, 7},
    };
    for (const auto& order : orders) {
        std::unique_ptr<Node> root;
        for (int k : order)
            insert(root, k);
        std::println("{} -> height {}", order, height(root.get()));
    }
    // std::set: a balanced tree, ready to use
    const std::set<int> set(orders[0].begin(), orders[0].end());
    std::println("std::set, first > 5: {}", *set.upper_bound(5));
}
```

```output
[1, 2, 3, 4, 5, 6, 7] -> height 7
[4, 2, 6, 1, 3, 5, 7] -> height 3
std::set, first > 5: 6
```

```notes
33 = "The same 7 numbers, only the order changes."
42 = "libc++ builds std::set as a red-black tree: it got 1..7 in order and stays shallow."
```

## incidente-pilha.log

{{quiz:c1-incident-1}}

# Inverted index: from LIKE to the search engine

- An inverted index is word → documents in a hash table. An AND search is the intersection of the sets (retainAll); an OR search is the union.
- The B-tree only helps at the start of the text: LIKE '%x%' scans the table. Free text calls for an inverted index: GIN in PostgreSQL, Lucene, Elasticsearch.
- MapReduce has map, group and reduce. Grouping uses the key's hash, so the same word always goes to the same reducer, like a Kafka partition.

## ideia.md

```md
# Word → pages
- The **B-tree** sorts text by its beginning, like a dictionary: it goes down to "drill…", but does not find "…drill…" in the middle.
- It is the index at the back of a book. In Java, a `Map<String, Set<String>>`.
- Building costs O(total words). Each word costs one O(1) lookup.
- **AND** search: intersection of the sets. **OR** search: union.
- It is what lives inside Lucene, Elasticsearch and GIN.
- To build it with many machines: **MapReduce**, in three phases.
```

```notes
6 = "GIN (Generalized Inverted Index) is PostgreSQL's. With the pg_trgm extension, it indexes 3-letter pieces and speeds up LIKE with %."
```

```panel
kind = "table"
title = "The three-page index"
caption = "A: \"hi, all well over there\". B: \"hi, this is adit\". C: \"there we go\"."
header = ["Word", "Pages"]
rows = [
  ["hi", "A, B"],
  ["there", "A, C"],
  ["adit", "B"],
]
```

```panel
kind = "flow"
title = "MapReduce in 3 phases"
caption = "Same key, same destination: it is how Kafka picks the partition and guarantees order per key."
steps = [
  "Map",
  "Group",
  "Reduce",
]
```

## incidente-like.log

{{quiz:c2-incident-1}}

## Index.java

```java
import java.util.*;

public class Index {
    // word → pages where it appears
    static Map<String, Set<String>> index =
        new HashMap<>();

    static void addPage(String page, String text) {
        for (String w : text.split(" "))
            index.computeIfAbsent(w,
                k -> new TreeSet<>()).add(page);
    }

    // AND search: only pages with all the words
    static Set<String> search(String query) {
        Set<String> result = null;
        for (String w : query.split(" ")) {
            var pages = index.getOrDefault(
                w, Set.of());
            if (result == null) result = new TreeSet<>(pages);
            else result.retainAll(pages);
        }
        return result;
    }

    public static void main(String[] args) {
        addPage("A", "hi all well over there");
        addPage("B", "hi this is adit");
        addPage("C", "there we go");
        var queries = List.of("hi", "hi adit", "hi go");
        for (String q : queries) {
            var r = search(q);
            System.out.println(q + ": "
                + (r.isEmpty() ? "none" : r));
        }
    }
}
```

```output
hi: [A, B]
hi adit: [B]
hi go: none
```

```notes
11 = "Only so the output comes out in order. HashSet works too."
21 = "Keeps only what is in both sets: it is the AND of the search."
```

```rust name=index.rs
use std::collections::{BTreeSet, HashMap};

// word -> pages where it appears
type Index = HashMap<String, BTreeSet<String>>;

fn add_page(index: &mut Index, page: &str, text: &str) {
    for w in text.split(' ') {
        index.entry(w.to_string()).or_default().insert(page.to_string());
    }
}

// AND search: only pages with all the words
fn search(index: &Index, query: &str) -> BTreeSet<String> {
    let mut res: Option<BTreeSet<String>> = None;
    let empty = BTreeSet::new();
    for w in query.split(' ') {
        let pages = index.get(w).unwrap_or(&empty);
        res = Some(match res {
            None => pages.clone(),
            Some(r) => r.intersection(pages).cloned().collect(),
        });
    }
    res.unwrap_or_default()
}

fn main() {
    let mut index = Index::new();
    add_page(&mut index, "A", "hi all well over there");
    add_page(&mut index, "B", "hi this is adit");
    add_page(&mut index, "C", "there we go");
    for q in ["hi", "hi adit", "hi go"] {
        let r = search(&index, q);
        if r.is_empty() {
            println!("{q}: none");
        } else {
            println!("{q}: {r:?}");
        }
    }
}
```

```output
hi: {"A", "B"}
hi adit: {"B"}
hi go: none
```

```notes
4 = "Only so the output comes out in order. HashSet works too."
20 = "Keeps only what is in both sets: it is the AND of the search."
```

```python name=index.py
from collections import defaultdict

# word → pages where it appears
index = defaultdict(set)


def add_page(page, text):
    for word in text.split():
        index[word].add(page)


# AND search: only pages with all the words
def search(query):
    first, *rest = (index.get(word, set()) for word in query.split())
    return first.intersection(*rest)


add_page("A", "hi all well over there")
add_page("B", "hi this is adit")
add_page("C", "there we go")
for query in ("hi", "hi adit", "hi go"):
    pages = search(query)
    # sorted only so the output comes out in order
    print(f"{query}: {sorted(pages) if pages else 'none'}")
```

```output
hi: ['A', 'B']
hi adit: ['B']
hi go: none
```

```notes
15 = "Keeps only what is in every set: it is the AND of the search."
24 = "A set has no order: `sorted` only so the output repeats."
```

```go name=index.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
)

// word -> set of pages where it appears
var index = map[string]map[string]bool{}

func addPage(page, text string) {
	for _, w := range strings.Fields(text) {
		if index[w] == nil {
			index[w] = map[string]bool{}
		}
		index[w][page] = true
	}
}

// AND search: only pages with all the words
func search(query string) map[string]bool {
	words := strings.Fields(query)
	result := maps.Clone(index[words[0]])
	for _, w := range words[1:] {
		maps.DeleteFunc(result, func(page string, _ bool) bool {
			return !index[w][page]
		})
	}
	return result
}

func main() {
	addPage("A", "hi all well over there")
	addPage("B", "hi this is adit")
	addPage("C", "there we go")
	for _, q := range []string{"hi", "hi adit", "hi go"} {
		result := search(q)
		if len(result) == 0 {
			fmt.Println(q + ": none")
			continue
		}
		fmt.Println(q+":", slices.Sorted(maps.Keys(result)))
	}
}
```

```output
hi: [A B]
hi adit: [B]
hi go: none
```

```notes
27 = "Keeps only what is in both sets: it is the AND of the search."
44 = "Sorted only so the output comes out in order: ranging over a map has a random order."
```

```typescript name=index.ts
// word → pages where it appears
const index = new Map<string, Set<string>>();

function addPage(page: string, text: string): void {
  for (const word of text.split(" ")) {
    const pages = index.get(word) ?? new Set<string>();
    index.set(word, pages.add(page));
  }
}

// AND search: only pages with all the words
function search(query: string): Set<string> {
  return query
    .split(" ")
    .map((word) => index.get(word) ?? new Set<string>())
    .reduce((found, pages) => found.intersection(pages));
}

addPage("A", "hi all well over there");
addPage("B", "hi this is adit");
addPage("C", "there we go");
for (const query of ["hi", "hi adit", "hi go"]) {
  const pages = search(query);
  const found = [...pages].join(", ");
  console.log(`${query}: ${found || "none"}`);
}
```

```output
hi: A, B
hi adit: B
hi go: none
```

```notes
7 = "A Set keeps insertion order, so the pages come out as they were indexed."
16 = "Keeps only what is in both sets: it is the AND of the search."
```

```kotlin name=index.kt
// word -> pages where it appears
val index = mutableMapOf<String, MutableSet<String>>()

fun addPage(page: String, text: String) {
    for (word in text.split(" "))
        index.getOrPut(word) { sortedSetOf() }.add(page)
}

// AND search: only pages with all the words
fun search(query: String): Set<String> {
    val sets = query.split(" ").map { index[it].orEmpty() }
    val result = sets.first().toSortedSet()
    for (pages in sets.drop(1)) result.retainAll(pages)
    return result
}

fun main() {
    addPage("A", "hi all well over there")
    addPage("B", "hi this is adit")
    addPage("C", "there we go")
    for (query in listOf("hi", "hi adit", "hi go")) {
        val found = search(query)
        println("$query: ${if (found.isEmpty()) "none" else found}")
    }
}
```

```output
hi: [A, B]
hi adit: [B]
hi go: none
```

```notes
6 = "Each word is found by its hashCode(). sortedSetOf() keeps the output in order."
13 = "Keeps only what is in both sets: it is the AND of the search."
```

```ruby name=index.rb
# word -> set of pages where it appears
def build_index(pages)
  index = Hash.new { |h, word| h[word] = Set.new }
  pages.each do |page, text|
    text.split.each { |word| index[word] << page }
  end
  index
end

def search(index, query)
  sets = query.split.map { index.fetch(it, Set.new) }
  sets.reduce(:&).to_a
end

pages = {
  "A" => "hi all well over there",
  "B" => "hi this is adit",
  "C" => "there we go"
}
index = build_index(pages)
["hi", "hi adit", "hi go"].each do |query|
  found = search(index, query)
  list = found.empty? ? "none" : "[#{found.join(", ")}]"
  puts "#{query}: #{list}"
end
```

```output
hi: [A, B]
hi adit: [B]
hi go: none
```

```notes
3 = "Each word is found by hashing. The block creates a new `Set` for each unseen word."
12 = "Only what is in both sets remains: that is the AND of the search."
```

```cpp name=index.cpp
#include <algorithm>
#include <iterator>
#include <print>
#include <ranges>
#include <set>
#include <string>
#include <unordered_map>
#include <vector>

using Pages = std::set<std::string>;

// word -> pages where it appears
std::unordered_map<std::string, Pages> index_of;

auto words(const std::string& text) {
    return text | std::views::split(' ') | std::ranges::to<std::vector<std::string>>();
}

void add_page(const std::string& page, const std::string& text) {
    for (const std::string& w : words(text))
        index_of[w].insert(page);
}

// AND search: only pages with all the words
Pages search(const std::string& query) {
    Pages result;
    bool first = true;
    for (const std::string& w : words(query)) {
        const auto it = index_of.find(w);
        const Pages pages = it == index_of.end() ? Pages{} : it->second;
        if (first) {
            result = pages;
        } else {
            Pages both;
            std::ranges::set_intersection(result, pages, std::inserter(both, both.end()));
            result = both;
        }
        first = false;
    }
    return result;
}

int main() {
    add_page("A", "hi all well over there");
    add_page("B", "hi this is adit");
    add_page("C", "there we go");
    for (const std::string q : {"hi", "hi adit", "hi go"}) {
        const Pages r = search(q);
        if (r.empty()) {
            std::println("{}: none", q);
        } else {
            std::println("{}: {::s}", q, r);
        }
    }
}
```

```output
hi: {A, B}
hi adit: {B}
hi go: none
```

```notes
10 = "std::set keeps the pages sorted, which set_intersection requires."
35 = "Keeps only what is in both sets: it is the AND of the search."
```

# Certainty or memory: Bloom filter

- Bloom lights k bits with k hash functions. One unlit: definitely not. All lit: probably yes. A false negative never happens.
- I use it to skip an expensive lookup for an item that is almost always absent, like Cassandra before opening each file. The false positive costs only the lookup I would have done anyway.
- Memory is fixed, ~10 bits per item for 1% error. Removing is not possible: zeroing shared bits creates a false negative.
- Before an approximate structure, I ask "does it need to be exact?". HyperLogLog is fine for a dashboard; for billing, I count the distinct ones for real.

## ideia.md

```md
# Have I seen this before?
- A panel of m unlit lamps: in Java, a `BitSet`.
- Store: k hash functions point to k lamps, and you light them. The item itself is not stored.
- Ask: any of the k unlit, **definitely not**. All lit, **probably yes**.
- Use: skip the expensive lookup for an item that is almost always absent. Cassandra and RocksDB check the filter before opening each file.
- Fixed memory: ~10 bits per item for 1% error, against the whole item in a `HashSet`.
- Its cousin, **HyperLogLog**, answers "how many distinct?" with a few KB and a small error.
```

```notes
4 = "The alarm that rings with no thief is the false positive. The thief who gets in with no alarm never happens."
```

```panel
kind = "bars"
title = "Storing 1 billion addresses"
caption = "Addresses of ~60 letters. Bloom spends 9.6 bits per address, whether it has 10 or 100 letters."
unit = "GB"
items = [
  { label = "HashSet", value = 92.0, color = "erro", text = "~92 GB" },
  { label = "Bloom at 1%", value = 1.2, color = "ok", text = "~1.2 GB" },
]
```

## Bloom.java

```java
import java.util.*;

public class Bloom {
    static final int M = 128; // lamps (bits)
    static final int K = 3;   // hash functions
    static BitSet lamps = new BitSet(M);

    static int hash(String s, int h) { // FNV-1a
        for (char c : s.toCharArray()) {
            h ^= c;
            h *= 0x01000193;
        }
        h ^= h >>> 16; h *= 0x85ebca6b; // mixing
        h ^= h >>> 13; h *= 0xc2b2ae35;
        return h ^ (h >>> 16);
    }

    static int[] positions(String s) {
        int h1 = hash(s, 0x811c9dc5);
        int h2 = hash(s, 0x9747b28c) | 1;
        int[] p = new int[K];
        for (int i = 0; i < K; i++)
            p[i] = Integer.remainderUnsigned(
                h1 + i * h2, M);
        return p;
    }

    static void store(String s) {
        for (int p : positions(s)) lamps.set(p);
    }

    static boolean mightContain(String s) {
        for (int p : positions(s))
            if (!lamps.get(p)) return false;
        return true; // probably yes
    }

    public static void main(String[] a) {
        var w = "example.org";
        System.out.println("lamps "
            + Arrays.toString(positions(w)));
        store(w);
        boolean n = mightContain("example.com");
        System.out.println("example.com: " + (n
            ? "probably yes" : "definitely not"));
        for (int i = 1; i <= 49; i++)
            store("site" + i + ".example");
        int falses = 0;
        for (int i = 0; i < 1000; i++)
            if (mightContain("test" + i + ".example"))
                falses++;
        double formula = Math.pow(
            1 - Math.exp(-K * 50.0 / M), K);
        var us = Locale.US;
        System.out.printf(us,
            "false alarm measured: %.1f%%%n",
            falses / 10.0);
        System.out.printf(us,
            "false alarm by formula: %.1f%%%n",
            formula * 100);
        System.out.println("memory: " + M / 8
            + " bytes, for 1 or 1 million");
    }
}
```

```output
lamps [35, 26, 17]
example.com: definitely not
false alarm measured: 33.6%
false alarm by formula: 32.9%
memory: 16 bytes, for 1 or 1 million
```

```notes
24 = "Two hashes generate the k: h1 + i·h2."
34 = "One unlit is enough to be sure."
53 = "With 50 items, 90 of the 128 lamps are lit: the k of a new item were already lit by others. That is the false alarm."
```

```rust name=bloom.rs
const M: u32 = 128; // lamps (bits)
const K: u32 = 3; // hash functions

fn hash(s: &str, mut h: u32) -> u32 {
    // FNV-1a
    for c in s.bytes() {
        h ^= c as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b); // mixing
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}

fn positions(s: &str) -> [u32; K as usize] {
    let h1 = hash(s, 0x811c9dc5);
    let h2 = hash(s, 0x9747b28c) | 1;
    let mut p = [0; K as usize];
    for i in 0..K {
        p[i as usize] = h1.wrapping_add(i.wrapping_mul(h2)) % M;
    }
    p
}

fn store(lamps: &mut u128, s: &str) {
    for p in positions(s) {
        *lamps |= 1 << p;
    }
}

fn might_contain(lamps: u128, s: &str) -> bool {
    for p in positions(s) {
        if lamps >> p & 1 == 0 {
            return false;
        }
    }
    true // probably yes
}

fn main() {
    let mut lamps: u128 = 0; // 128 bits, one per lamp
    let w = "example.org";
    println!("lamps {:?}", positions(w));
    store(&mut lamps, w);
    let n = might_contain(lamps, "example.com");
    println!(
        "example.com: {}",
        if n { "probably yes" } else { "definitely not" }
    );
    for i in 1..=49 {
        store(&mut lamps, &format!("site{i}.example"));
    }
    let mut falses = 0;
    for i in 0..1000 {
        if might_contain(lamps, &format!("test{i}.example")) {
            falses += 1;
        }
    }
    let formula = (1.0 - (-(K as f64) * 50.0 / M as f64).exp()).powi(K as i32);
    println!("false alarm measured: {:.1}%", falses as f64 / 10.0);
    println!("false alarm by formula: {:.1}%", formula * 100.0);
    println!(
        "memory: {} bytes, for 1 or 1 million",
        std::mem::size_of::<u128>()
    );
}
```

```output
lamps [35, 26, 17]
example.com: definitely not
false alarm measured: 33.6%
false alarm by formula: 32.9%
memory: 16 bytes, for 1 or 1 million
```

```notes
22 = "Two hashes generate the k: h1 + i·h2."
35 = "One unlit is enough to be sure."
43 = "A u128 plays the BitSet: 128 bits, one per lamp."
58 = "With 50 items, 90 of the 128 lamps are lit: the k of a new item were already lit by others. That is the false alarm."
```

```python name=bloom.py
from hashlib import blake2b
from math import exp

M = 128  # lamps (bits)
K = 3  # hash functions


def positions(text):
    digest = blake2b(text.encode(), digest_size=16).digest()
    h1 = int.from_bytes(digest[:8])
    h2 = int.from_bytes(digest[8:]) | 1
    return [(h1 + i * h2) % M for i in range(K)]


def store(lamps, text):
    for p in positions(text):
        lamps |= 1 << p
    return lamps


def might_contain(lamps, text):
    # one unlit is enough; all lit: probably yes
    return all(lamps >> p & 1 for p in positions(text))


word = "example.org"
print("lamps", positions(word))
lamps = store(0, word)  # a 128-bit integer is the panel
found = might_contain(lamps, "example.com")
print("example.com:", "probably yes" if found else "definitely not")
for i in range(1, 50):
    lamps = store(lamps, f"site{i}.example")
false_alarms = sum(might_contain(lamps, f"test{i}.example")
                   for i in range(1000))
formula = (1 - exp(-K * 50 / M)) ** K
print(f"lamps lit: {lamps.bit_count()} of {M}")
print(f"false alarm measured: {false_alarms / 1000:.1%}")
print(f"false alarm by formula: {formula:.1%}")
print(f"memory: {M // 8} bytes, for 1 or 1 million")
```

```output
lamps [107, 12, 45]
example.com: definitely not
lamps lit: 91 of 128
false alarm measured: 35.2%
false alarm by formula: 32.9%
memory: 16 bytes, for 1 or 1 million
```

```notes
12 = "Two hashes generate the k: h1 + i·h2."
23 = "One unlit is enough to be sure."
37 = "With 50 items, 91 of the 128 lamps are lit: the k of a new item were already lit by others. That is the false alarm."
```

```go name=bloom.go
package main

import (
	"fmt"
	"math"
)

const (
	m = 128 // lamps (bits)
	k = 3   // hash functions
)

var lamps [m / 64]uint64

func hash(s string, h uint32) uint32 { // FNV-1a
	for i := range len(s) {
		h ^= uint32(s[i])
		h *= 0x01000193
	}
	h ^= h >> 16
	h *= 0x85ebca6b // mixing
	h ^= h >> 13
	h *= 0xc2b2ae35
	return h ^ (h >> 16)
}

func positions(s string) [k]uint32 {
	h1 := hash(s, 0x811c9dc5)
	h2 := hash(s, 0x9747b28c) | 1
	var p [k]uint32
	for i := range p {
		p[i] = (h1 + uint32(i)*h2) % m
	}
	return p
}

func store(s string) {
	for _, p := range positions(s) {
		lamps[p/64] |= 1 << (p % 64)
	}
}

func mightContain(s string) bool {
	for _, p := range positions(s) {
		if lamps[p/64]&(1<<(p%64)) == 0 {
			return false
		}
	}
	return true // probably yes
}

func main() {
	store("example.org")
	fmt.Println("lamps", positions("example.org"))
	answer := "definitely not"
	if mightContain("example.com") {
		answer = "probably yes"
	}
	fmt.Println("example.com:", answer)
	for i := range 49 {
		store(fmt.Sprintf("site%d.example", i+1))
	}
	falses := 0
	for i := range 1000 {
		if mightContain(fmt.Sprintf("test%d.example", i)) {
			falses++
		}
	}
	formula := math.Pow(1-math.Exp(-k*50.0/m), k)
	t := int(math.Round(formula * 1000))
	fmt.Printf("false alarm measured: %d.%d%%\n", falses/10, falses%10)
	fmt.Printf("false alarm by formula: %d.%d%%\n", t/10, t%10)
	fmt.Println("memory:", len(lamps)*8, "bytes, for 1 or 1 million")
}
```

```output
lamps [35 26 17]
example.com: definitely not
false alarm measured: 33.6%
false alarm by formula: 32.9%
memory: 16 bytes, for 1 or 1 million
```

```notes
13 = "Two uint64 words play the BitSet: 128 bits, one per lamp."
32 = "Two hashes generate the k: h1 + i·h2."
46 = "One unlit is enough to be sure."
61 = "With 50 items, 90 of the 128 lamps are lit: the k of a new item were already lit by others. That is the false alarm."
```

```typescript name=bloom.ts
const M = 128; // lamps (bits)
const K = 3; // hash functions
const lamps = new Uint32Array(M / 32); // 32 lamps per slot

function hash(s: string, h: number): number { // FNV-1a
  for (let i = 0; i < s.length; i++)
    h = Math.imul(h ^ s.charCodeAt(i), 0x01000193);
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b); // mixing
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return (h ^ (h >>> 16)) >>> 0;
}

function positions(s: string): number[] {
  const h1 = hash(s, 0x811c9dc5);
  const h2 = (hash(s, 0x9747b28c) | 1) >>> 0;
  return Array.from(
    { length: K },
    (_, i) => ((h1 + Math.imul(i, h2)) >>> 0) % M,
  );
}

function store(s: string): void {
  for (const p of positions(s)) lamps[p >>> 5]! |= 1 << (p & 31);
}

function mightContain(s: string): boolean {
  // one unlit lamp stops every(): definitely not
  return positions(s).every((p) => lamps[p >>> 5]! & (1 << (p & 31)));
}

const word = "example.org";
console.log(`lamps [${positions(word).join(", ")}]`);
store(word);
const found = mightContain("example.com");
console.log(`example.com: ${found ? "probably yes" : "definitely not"}`);
for (let i = 1; i <= 49; i++) store(`site${i}.example`);
let falses = 0;
for (let i = 0; i < 1000; i++)
  if (mightContain(`test${i}.example`)) falses++;
const formula = (1 - Math.exp((-K * 50) / M)) ** K;
console.log(`false alarm measured: ${(falses / 10).toFixed(1)}%`);
console.log(`false alarm by formula: ${(formula * 100).toFixed(1)}%`);
console.log(`memory: ${lamps.byteLength} bytes, for 1 or 1 million`);
```

```output
lamps [35, 26, 17]
example.com: definitely not
false alarm measured: 33.6%
false alarm by formula: 32.9%
memory: 16 bytes, for 1 or 1 million
```

```notes
15 = "Two hashes generate the k: h1 + i·h2."
28 = "One unlit is enough to be sure."
40 = "With 50 items, 90 of the 128 lamps are lit: the k of a new item were already lit by others. That is the false alarm."
```

```kotlin name=bloom.kt
import java.util.BitSet
import java.util.Locale
import kotlin.math.exp
import kotlin.math.pow

const val M = 128 // lamps (bits)
const val K = 3 // hash functions
val lamps = BitSet(M)

fun hash(s: String, seed: Int): Int { // FNV-1a
    var h = seed
    for (c in s) {
        h = h xor c.code
        h *= 0x01000193
    }
    h = h xor (h ushr 16)
    h *= 0x85ebca6b.toInt() // mixing
    h = h xor (h ushr 13)
    h *= 0xc2b2ae35.toInt()
    return h xor (h ushr 16)
}

fun positions(s: String): List<Int> {
    val h1 = hash(s, 0x811c9dc5.toInt())
    val h2 = hash(s, 0x9747b28c.toInt()) or 1
    return List(K) { Integer.remainderUnsigned(h1 + it * h2, M) }
}

fun store(s: String) = positions(s).forEach { lamps.set(it) }

// true = probably yes
fun mightContain(s: String) = positions(s).all { lamps[it] }

fun main() {
    val site = "example.org"
    println("lamps ${positions(site)}")
    store(site)
    val seen = mightContain("example.com")
    println("example.com: ${if (seen) "probably yes" else "definitely not"}")
    for (i in 1..49) store("site$i.example")
    val falses = (0..<1000).count { mightContain("test$it.example") }
    val formula = (1 - exp(-K * 50.0 / M)).pow(K)
    println("false alarm measured: %.1f%%".format(Locale.US, falses / 10.0))
    println("false alarm by formula: %.1f%%".format(Locale.US, formula * 100))
    println("memory: ${M / 8} bytes, for 1 or 1 million")
}
```

```output
lamps [35, 26, 17]
example.com: definitely not
false alarm measured: 33.6%
false alarm by formula: 32.9%
memory: 16 bytes, for 1 or 1 million
```

```notes
26 = "Two hashes generate the k: h1 + i·h2."
32 = "One unlit is enough to be sure."
41 = "With 50 items, 90 of the 128 lamps are lit: the k of a new item were already lit by others. That is the false alarm."
```

```ruby name=bloom.rb
require "openssl"

class Bloom
  def initialize(size, hashes)
    @m = size
    @k = hashes
    @bits = Array.new(size, false)
  end

  # two base hashes from one SHA-256; the i-th one is a + i*b
  def positions(key)
    a, b = OpenSSL::Digest::SHA256.digest(key).unpack("L>L>")
    Array.new(@k) { (a + (it * b)) % @m }
  end

  def add(key) = positions(key).each { @bits[it] = true }

  def maybe_include?(key) = positions(key).all? { @bits[it] }

  def bytes = (@m + 7) / 8
end

filter = Bloom.new(128, 3)
filter.add("phish.example")
puts "phish.example: #{filter.maybe_include?("phish.example")}"
puts "bank.example: #{filter.maybe_include?("bank.example")}"
(1..49).each { filter.add("site-#{it}.example") }
false_hits = (1..1000).count { filter.maybe_include?("test-#{it}.test") }
formula = (1 - Math.exp(-3.0 * 50 / 128))**3
measured = format("%.1f", false_hits / 10.0)
expected = format("%.1f", formula * 100)
puts "false positives: #{measured}%"
puts "formula (1-e^(-kn/m))^k: #{expected}%"
puts "filter memory: #{filter.bytes} bytes"
```

```output
phish.example: true
bank.example: false
false positives: 37.0%
formula (1-e^(-kn/m))^k: 32.9%
filter memory: 16 bytes
```

```notes
12 = "Two hashes produce the k positions: a + i·b."
18 = "A single unlit one is enough to be sure."
28 = "With 50 items, much of the 128 bulbs is already lit: a new item's k may all have been lit by others. That is the false alarm."
```

```cpp name=bloom.cpp
#include <array>
#include <bitset>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <format>
#include <print>
#include <string>
#include <string_view>

constexpr char mark = '.';       // decimal mark
constexpr std::uint32_t M = 128; // lamps (bits)
constexpr std::uint32_t K = 3;   // hash functions
std::bitset<M> lamps;

std::uint32_t hash(std::string_view s, std::uint32_t h) { // FNV-1a
    for (unsigned char c : s) {
        h ^= c;
        h *= 0x01000193u; // unsigned: wraps around
    }
    h ^= h >> 16;
    h *= 0x85ebca6bu; // mixing
    h ^= h >> 13;
    h *= 0xc2b2ae35u;
    return h ^ (h >> 16);
}

std::array<std::size_t, K> positions(std::string_view s) {
    const std::uint32_t h1 = hash(s, 0x811c9dc5u);
    const std::uint32_t h2 = hash(s, 0x9747b28cu) | 1u;
    std::array<std::size_t, K> p{};
    for (std::uint32_t i = 0; i < K; ++i)
        p[i] = (h1 + i * h2) % M;
    return p;
}

void store(std::string_view s) {
    for (std::size_t p : positions(s))
        lamps.set(p);
}

bool might_contain(std::string_view s) {
    for (std::size_t p : positions(s)) {
        if (!lamps.test(p))
            return false;
    }
    return true; // probably yes
}

std::string decimal(double x) {
    std::string s = std::format("{:.1f}", x);
    s[s.find('.')] = mark;
    return s;
}

int main() {
    const std::string w = "example.org";
    std::println("lamps {}", positions(w));
    store(w);
    const bool n = might_contain("example.com");
    std::println("example.com: {}", n ? "probably yes" : "definitely not");
    for (int i = 1; i <= 49; ++i)
        store("site" + std::to_string(i) + ".example");
    int falses = 0;
    for (int i = 0; i < 1000; ++i) {
        if (might_contain("test" + std::to_string(i) + ".example"))
            ++falses;
    }
    const double formula = std::pow(1 - std::exp(-static_cast<double>(K) * 50.0 / M), K);
    std::println("false alarm measured: {}%", decimal(falses / 10.0));
    std::println("false alarm by formula: {}%", decimal(formula * 100));
    std::println("memory: {} bytes, for 1 or 1 million", M / 8);
}
```

```output
lamps [35, 26, 17]
example.com: definitely not
false alarm measured: 33.6%
false alarm by formula: 32.9%
memory: 16 bytes, for 1 or 1 million
```

```notes
33 = "Two hashes generate the k: h1 + i·h2."
44 = "One unlit is enough to be sure."
69 = "With 50 items, 90 of the 128 lamps are lit: the k of a new item were already lit by others. That is the false alarm."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Fast hash, slow hash

- SHA-256 is a fingerprint: same text, same hash; one letter changes everything; there is no way back.
- Fast is good for integrity (checksum, ETag, deduplication) and bad for passwords: a GPU tests billions of guesses per second.
- A password goes with bcrypt or Argon2, slow on purpose and with a salt per user, so equal passwords become different hashes. In Spring, it is a PasswordEncoder as a @Bean.

## ideia.md

```md
# Fast hash, slow hash
- **SHA-256** (Secure Hash Algorithm) is a fixed-size fingerprint.
- Same text, same hash. One letter changes everything. There is no way back.
- Because it is fast, it suits **integrity**: file checksum, ETag, deduplication.
- For passwords, fast is the problem: with the database leaked, a **GPU** (Graphics Processing Unit) tests billions of guesses per second.
- The **salt** is random and different per user: equal passwords become different hashes.
- Diffie-Hellman agrees on the connection key in public: it is what TLS (Transport Layer Security) does. Deeper in the Citadel.
```

```notes
6 = "The salt goes into the password before the hash. That way each user becomes a separate attack, and a ready-made table of hash → common password stops working."
```

```panel
kind = "table"
title = "Which hash for what"
header = ["For", "Use"]
rows = [
  ["checksum, ETag", "SHA-256"],
  ["HashMap, Bloom", "non-cryptographic hash (`hashCode`, Murmur): spreads, does not protect"],
  ["password", "bcrypt or Argon2, with salt"],
  ["compare token", "`MessageDigest.isEqual`, no timing shortcut"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Passwords.java

```java
import java.security.MessageDigest;
import java.util.HexFormat;
import org.springframework.security.crypto.bcrypt.*;

public class Passwords {
    static String sha256(String s) throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(s.getBytes());
        return HexFormat.of().formatHex(h, 0, 8);
    }

    public static void main(String[] a)
            throws Exception {
        String password = "orange123"; // ana and bia
        System.out.println("SHA ana: " + sha256(password));
        System.out.println("SHA bia: " + sha256(password));

        // in Spring Boot: a @Bean PasswordEncoder
        var bcrypt = new BCryptPasswordEncoder(10);
        String ana = bcrypt.encode(password);
        String bia = bcrypt.encode(password);
        System.out.println("bcrypt: "
            + ana.substring(0, 7) + "...");
        System.out.println("ana equals bia? "
            + ana.equals(bia));
        System.out.println("ana's login: "
            + bcrypt.matches(password, ana));
    }
}
```

```output
SHA ana: b3c1dff0ef0e8461
SHA bia: b3c1dff0ef0e8461
bcrypt: $2a$10$...
ana equals bia? false
ana's login: true
```

```notes
9 = "Only the first 8 bytes, in hexadecimal, to fit on screen."
19 = "Cost 2^10 rounds: raising it by 1 doubles the time for the attacker, and for you."
20 = "The random salt goes inside the hash itself."
```

```rust name=passwords.rs
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

// SHA-256 written by hand, so the lesson needs no crate
fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend((data.len() as u64 * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// toy: salt up front and 2^cost rounds. In production, the argon2 or bcrypt crate
fn slow(password: &str, salt: &str, cost: u32) -> String {
    let mut h = sha256(format!("{salt}{password}").as_bytes());
    for _ in 0..1 << cost {
        h = sha256(&h);
    }
    format!("{salt}${}", hex(&h))
}

fn main() {
    let password = "orange123"; // ana and bia
    println!("SHA ana: {}", hex(&sha256(password.as_bytes())[..8]));
    println!("SHA bia: {}", hex(&sha256(password.as_bytes())[..8]));

    // a different salt per user (fixed here, so the output repeats)
    let ana = slow(password, "k3x9", 10);
    let bia = slow(password, "q7m2", 10);
    println!("slow: {}...", &ana[..5]);
    println!("ana equals bia? {}", ana == bia);
    println!("ana's login: {}", slow(password, "k3x9", 10) == ana);
}
```

```output
SHA ana: b3c1dff0ef0e8461
SHA bia: b3c1dff0ef0e8461
slow: k3x9$...
ana equals bia? false
ana's login: true
```

```notes
62 = "Cost 2^10 rounds: raising it by 1 doubles the attacker's time, and yours."
65 = "The salt goes inside the result, before the hash. It is fixed here so the output repeats; in a real system, random."
70 = "Only the first 8 bytes, in hexadecimal, to fit on screen."
```

```python name=passwords.py
import hashlib
import hmac
import secrets


def sha256(text):
    return hashlib.sha256(text.encode()).hexdigest()[:16]


# slow on purpose; the random salt is kept next to the hash
def slow_hash(password, salt=None):
    salt = salt or secrets.token_bytes(16)
    key = hashlib.scrypt(password.encode(), salt=salt, n=2**14, r=8, p=1)
    return f"scrypt$14${salt.hex()}${key.hex()}"


def check(password, stored):
    salt = bytes.fromhex(stored.split("$")[2])
    return hmac.compare_digest(slow_hash(password, salt), stored)


password = "orange123"  # ana and bia
print("SHA ana:", sha256(password))
print("SHA bia:", sha256(password))

ana, bia = slow_hash(password), slow_hash(password)
print(f"slow: {ana[:10]}...")
print("ana equals bia?", ana == bia)
print("ana's login:", check(password, ana))
```

```output
SHA ana: b3c1dff0ef0e8461
SHA bia: b3c1dff0ef0e8461
slow: scrypt$14$...
ana equals bia? False
ana's login: True
```

```notes
7 = "Only the first 16 hex characters, to fit on screen."
12 = "The random salt is stored with the hash, so `check` can redo the math."
13 = "n=2^14 sets the CPU and memory cost: doubling it doubles the attacker's time, and yours."
```

```go name=passwords.go
package main

import (
	"bytes"
	"crypto/pbkdf2"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"fmt"
	"log"
)

// slow on purpose: 600,000 rounds of HMAC-SHA-256
const rounds = 600_000

type record struct{ salt, key []byte }

func fingerprint(s string) string {
	h := sha256.Sum256([]byte(s))
	return fmt.Sprintf("%x", h[:8])
}

func slowHash(password string, salt []byte) []byte {
	key, err := pbkdf2.Key(sha256.New, password, salt, rounds, 32)
	if err != nil {
		log.Fatal(err)
	}
	return key
}

func register(password string) record {
	salt := make([]byte, 16)
	rand.Read(salt) // never returns an error
	return record{salt, slowHash(password, salt)}
}

func check(password string, r record) bool {
	key := slowHash(password, r.salt)
	return subtle.ConstantTimeCompare(key, r.key) == 1
}

func main() {
	password := "orange123" // ana and bia
	fmt.Println("SHA ana:", fingerprint(password))
	fmt.Println("SHA bia:", fingerprint(password))

	ana, bia := register(password), register(password)
	fmt.Printf("slow: pbkdf2$%d$...\n", rounds)
	fmt.Println("ana equals bia?", bytes.Equal(ana.key, bia.key))
	fmt.Println("ana's login:", check(password, ana))
}
```

```output
SHA ana: b3c1dff0ef0e8461
SHA bia: b3c1dff0ef0e8461
slow: pbkdf2$600000$...
ana equals bia? false
ana's login: true
```

```notes
14 = "Each guess costs the attacker 600,000 rounds too: doubling it doubles their time, and yours. bcrypt and Argon2 live outside the standard library, in golang.org/x/crypto."
20 = "Only the first 8 bytes, in hexadecimal, to fit on screen."
33 = "The random salt is stored next to the hash, so check can redo the math."
39 = "The comparison takes the same time wherever the first difference is."
```

```typescript name=passwords.ts
import {
  createHash,
  randomBytes,
  scryptSync,
  timingSafeEqual,
} from "node:crypto";

function sha256(text: string): string {
  return createHash("sha256").update(text).digest("hex").slice(0, 16);
}

// slow on purpose; the random salt is kept next to the hash
function register(password: string) {
  const salt = randomBytes(16);
  return { salt, key: scryptSync(password, salt, 32, { N: 2 ** 14 }) };
}

type Account = ReturnType<typeof register>;

function check(password: string, { salt, key }: Account): boolean {
  const typed = scryptSync(password, salt, 32, { N: 2 ** 14 });
  return timingSafeEqual(typed, key);
}

const password = "orange123"; // ana and bia
console.log(`SHA ana: ${sha256(password)}`);
console.log(`SHA bia: ${sha256(password)}`);

const ana = register(password);
const bia = register(password);
console.log("slow: scrypt, N=2^14...");
console.log(`ana equals bia? ${ana.key.equals(bia.key)}`);
console.log(`ana's login: ${check(password, ana)}`);
```

```output
SHA ana: b3c1dff0ef0e8461
SHA bia: b3c1dff0ef0e8461
slow: scrypt, N=2^14...
ana equals bia? false
ana's login: true
```

```notes
9 = "Only the first 8 bytes, in hexadecimal, to fit on screen."
14 = "The random salt is stored next to the key, so check can redo the math."
15 = "N sets the CPU and memory cost: doubling it doubles the attacker's time, and yours."
```

```kotlin name=passwords.kt
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec

const val ITERATIONS = 600_000

fun sha256(s: String): String =
    MessageDigest.getInstance("SHA-256")
        .digest(s.toByteArray())
        .toHexString()
        .take(16)

class Stored(val salt: ByteArray, val key: ByteArray)

fun slowHash(password: String, salt: ByteArray): ByteArray {
    val spec = PBEKeySpec(password.toCharArray(), salt, ITERATIONS, 256)
    return SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256")
        .generateSecret(spec)
        .encoded
}

fun protect(password: String): Stored {
    val salt = ByteArray(16).also { SecureRandom().nextBytes(it) }
    return Stored(salt, slowHash(password, salt))
}

fun matches(password: String, stored: Stored): Boolean =
    MessageDigest.isEqual(slowHash(password, stored.salt), stored.key)

fun main() {
    val password = "orange123" // ana and bia
    println("SHA ana: ${sha256(password)}")
    println("SHA bia: ${sha256(password)}")

    val ana = protect(password)
    val bia = protect(password)
    println("PBKDF2, $ITERATIONS iterations")
    println("ana equals bia? ${ana.key.contentEquals(bia.key)}")
    println("ana's login: ${matches(password, ana)}")
}
```

```output
SHA ana: b3c1dff0ef0e8461
SHA bia: b3c1dff0ef0e8461
PBKDF2, 600000 iterations
ana equals bia? false
ana's login: true
```

```notes
12 = "Only the first 8 bytes, in hexadecimal, to fit on screen."
17 = "PBKDF2 ships with the JDK: each attempt costs 600,000 rounds, for the attacker and for you. bcrypt and Argon2 come from libraries."
25 = "The random salt is stored next to the key, so the check can redo the math."
```

```ruby name=passwords.rb
require "openssl"
require "securerandom"

# fast digest, no salt
def fast(password) = OpenSSL::Digest::SHA256.hexdigest(password)

# scrypt: slow and memory-hungry, with each user's salt
def slow(password, salt)
  OpenSSL::KDF.scrypt(password, salt: salt, N: 2**14, r: 8, p: 1, length: 32)
end

def verify?(attempt, salt, stored)
  OpenSSL.fixed_length_secure_compare(slow(attempt, salt), stored)
end

password = "orange123"
%w[ana bia].each do |user|
  puts "fast #{user}: #{fast(password)[0, 16]}..."
end

salt_ana = SecureRandom.random_bytes(16)
salt_bia = SecureRandom.random_bytes(16)
hash_ana = slow(password, salt_ana)
hash_bia = slow(password, salt_bia)
puts "scrypt, ana equals bia? #{hash_ana == hash_bia}"
puts "ana's login: #{verify?(password, salt_ana, hash_ana)}"
```

```output
fast ana: b3c1dff0ef0e8461...
fast bia: b3c1dff0ef0e8461...
scrypt, ana equals bia? false
ana's login: true
```

```notes
9 = "scrypt ships with `openssl`: each try costs time and about 16 MB, for the attacker and for you. bcrypt and Argon2 come from gems."
18 = "Only the first 8 bytes, in hex, to fit the screen."
21 = "The random salt is stored next to the hash, so verification can redo the math."
```

# Deeper: what the interviewer digs into

- The red-black tree guarantees the longest path is at most double the shortest: height up to ~2 log n, still O(log n).
- Since Java 8, a HashMap bucket with 8 collisions, in a table of 64 or more slots, becomes a red-black tree: the search in it drops from O(n) to O(log n).
- In a B+tree the data lives only in the leaves, linked together: a range scan goes down once and follows leaf to leaf.
- Bloom at 1% costs ~9.6 bits per item and 7 hashes; dividing the error by 10 costs ~4.8 more bits. If it filled up, rebuild bigger from the source, or use a scalable Bloom.

## arvores.md

```md
# Trees on the inside
- The **red-black tree** is not perfect: the longest path is at most double the shortest. Height up to ~2 log n.
- Since Java 8, a `HashMap` bucket with 8 collisions, in a table of 64 or more slots, becomes a red-black tree: from O(n) to O(log n).
- **B-tree** with 500 keys per node: 500³ = 125 million entries in 3 levels.
- **B+tree**: the data lives only in the leaves, and each leaf points to the next.
- `WHERE date BETWEEN ...` goes down once to the 1st leaf and follows leaf to leaf.
```

```notes
3 = "TREEIFY_THRESHOLD = 8 and MIN_TREEIFY_CAPACITY = 64. With 6 or fewer, the bucket goes back to being a list."
4 = "The upper levels are few and heavily used, so they stay in the cache: in practice, one or two real reads."
```

```panel
kind = "table"
title = "Red-black × B+tree"
header = ["", "Red-black", "B-tree / B+tree"]
rows = [
  ["Keys per node", "1", "hundreds (fits in a page)"],
  ["Height with 1 billion", "~30 to 60", "3 or 4"],
  ["Made for", "memory", "disk (page reads)"],
]
```

## Sizing.java

```java
import java.util.Locale;

public class Sizing {
    static final Locale US = Locale.US;
    static final double LN2 = Math.log(2);
    static final String ROW =
        "%4.1f%%: %4.1f bits/item, k=%2d, %3.0f MB%n";

    static double bits(double n, double error) {
        return -n * Math.log(error) / (LN2 * LN2);
    }

    public static void main(String[] a) {
        double n = 100_000_000; // expected items
        double[] errors = {0.1, 0.01, 0.001};
        for (double p : errors) {
            double m = bits(n, p);
            long k = Math.round(m / n * LN2);
            System.out.printf(US, ROW,
                p * 100, m / n, k, m / 8 / 1e6);
        }
        // planned for 1%, but triple arrived
        double m = bits(n, 0.01);
        int k = 7;
        double error = Math.pow(
            1 - Math.exp(-k * 3 * n / m), k);
        System.out.printf(US,
            "with triple the items: %.0f%%%n",
            error * 100);
    }
}
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
10 = "In practice, Guava's BloomFilter.create(funnel, expected, 0.01) does this math."
18 = "The ideal k is ~0.7 × bits per item."
26 = "The page's formula: (1 − e^(−k·n/m))^k, with the panel computed for n, receiving 3n."
```

```rust name=sizing.rs
const LN2: f64 = std::f64::consts::LN_2;

fn bits(n: f64, error: f64) -> f64 {
    -n * error.ln() / (LN2 * LN2)
}

fn main() {
    let n = 100_000_000.0; // expected items
    for p in [0.1, 0.01, 0.001] {
        let m = bits(n, p);
        let k = (m / n * LN2).round() as u32;
        println!(
            "{:4.1}%: {:4.1} bits/item, k={:2}, {:3.0} MB",
            p * 100.0,
            m / n,
            k,
            m / 8.0 / 1e6
        );
    }
    // planned for 1%, but triple arrived
    let m = bits(n, 0.01);
    let k = 7.0;
    let error = (1.0 - (-k * 3.0 * n / m).exp()).powf(k);
    println!("with triple the items: {:.0}%", error * 100.0);
}
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
3 = "In practice, a ready-made Bloom filter crate does this math."
11 = "The ideal k is ~0.7 × bits per item."
23 = "The page's formula: (1 − e^(−k·n/m))^k, with the panel computed for n, receiving 3n."
```

```python name=sizing.py
from math import exp, log


def bits(items, error):
    return -items * log(error) / log(2) ** 2


items = 100_000_000  # expected
for error in (0.1, 0.01, 0.001):
    m = bits(items, error)
    k = round(m / items * log(2))
    print(f"{error:5.1%}: {m / items:4.1f} bits/item, k={k:2}, "
          f"{m / 8 / 1e6:3.0f} MB")

# planned for 1%, but triple arrived
m, k = bits(items, 0.01), 7
error = (1 - exp(-k * 3 * items / m)) ** k
print(f"with triple the items: {error:.0%}")
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
4 = "In practice, a ready-made Bloom filter library does this math."
11 = "The ideal k is ~0.7 × bits per item."
17 = "The page's formula: (1 − e^(−k·n/m))^k, with the panel computed for n, receiving 3n."
```

```go name=sizing.go
package main

import (
	"fmt"
	"math"
)

func bits(n, p float64) float64 {
	return -n * math.Log(p) / (math.Ln2 * math.Ln2)
}

// one decimal place
func oneDecimal(v float64) string {
	t := int(math.Round(v * 10))
	return fmt.Sprintf("%d.%d", t/10, t%10)
}

func main() {
	n := 100_000_000.0 // expected items
	for _, p := range []float64{0.1, 0.01, 0.001} {
		m := bits(n, p)
		k := math.Round(m / n * math.Ln2)
		fmt.Printf("%4s%%: %4s bits/item, k=%2.0f, %3.0f MB\n",
			oneDecimal(p*100), oneDecimal(m/n), k, m/8/1e6)
	}
	// planned for 1%, but triple arrived
	m, k := bits(n, 0.01), 7.0
	rate := math.Pow(1-math.Exp(-k*3*n/m), k)
	fmt.Printf("with triple the items: %.0f%%\n", rate*100)
}
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
9 = "In practice, a ready-made Bloom filter module does this math."
22 = "The ideal k is ~0.7 × bits per item."
28 = "The page's formula: (1 − e^(−k·n/m))^k, with the panel computed for n, receiving 3n."
```

```typescript name=sizing.ts
function bits(items: number, error: number): number {
  return (-items * Math.log(error)) / Math.LN2 ** 2;
}

// right-aligned number with fixed decimals
function column(value: number, width: number, places: number): string {
  return value.toFixed(places).padStart(width);
}

const items = 100_000_000; // expected
for (const error of [0.1, 0.01, 0.001]) {
  const m = bits(items, error);
  const k = Math.round((m / items) * Math.LN2);
  console.log(
    `${column(error * 100, 4, 1)}%: ${column(m / items, 4, 1)} bits/item, ` +
      `k=${column(k, 2, 0)}, ${column(m / 8 / 1e6, 3, 0)} MB`,
  );
}

// planned for 1%, but triple arrived
const m = bits(items, 0.01);
const k = 7;
const rate = (1 - Math.exp((-k * 3 * items) / m)) ** k;
console.log(`with triple the items: ${(rate * 100).toFixed(0)}%`);
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
1 = "In practice, a ready-made Bloom filter package does this math."
13 = "The ideal k is ~0.7 × bits per item."
23 = "The page's formula: (1 − e^(−k·n/m))^k, with the panel computed for n, receiving 3n."
```

```kotlin name=sizing.kt
import java.util.Locale
import kotlin.math.exp
import kotlin.math.ln
import kotlin.math.pow
import kotlin.math.roundToInt

val LN2 = ln(2.0)

fun bits(n: Double, error: Double) = -n * ln(error) / (LN2 * LN2)

fun main() {
    val n = 100_000_000.0 // expected items
    for (p in listOf(0.1, 0.01, 0.001)) {
        val m = bits(n, p)
        val k = (m / n * LN2).roundToInt()
        println(
            "%4.1f%%: %4.1f bits/item, k=%2d, %3.0f MB"
                .format(Locale.US, p * 100, m / n, k, m / 8 / 1e6),
        )
    }
    // planned for 1%, but triple arrived
    val m = bits(n, 0.01)
    val k = 7
    val error = (1 - exp(-k * 3 * n / m)).pow(k)
    println("with triple the items: %.0f%%".format(Locale.US, error * 100))
}
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
13 = "In practice, Guava's BloomFilter.create(funnel, expected, 0.01) does this math."
15 = "The ideal k is ~0.7 × bits per item."
24 = "The page's formula: (1 − e^(−k·n/m))^k, with the panel computed for n, receiving 3n."
```

```ruby name=sizing.rb
# ideal bits per item and k for the wanted error rate
def size_for(error)
  bits = -Math.log(error) / (Math.log(2)**2)
  [bits, (bits * Math.log(2)).round]
end

items = 100_000_000
[0.1, 0.01, 0.001].each do |error|
  bits, k = size_for(error)
  mb = (bits * items / 8 / 1_000_000).round
  rate = format("%4.1f", error * 100)
  per_item = format("%4.1f", bits)
  hashes = k.to_s.rjust(2)
  puts "#{rate}%: #{per_item} bits/item, k=#{hashes}, #{mb} MB"
end

# the same filter, with three times the planned items
bits, k = size_for(0.01)
error = (1 - Math.exp(-k * 3 / bits))**k
puts "with triple the items: #{(error * 100).round}%"
```

```output
10.0%:  4.8 bits/item, k= 3, 60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
3 = "Bits per item depend only on the error rate. The ideal k is ~0.7 × bits per item."
19 = "The page's formula: (1 − e^(−k·n/m))^k, with the filter sized for n, receiving 3n."
```

```cpp name=sizing.cpp
#include <algorithm>
#include <cmath>
#include <format>
#include <numbers>
#include <print>
#include <string>

constexpr char mark = '.'; // decimal mark
constexpr double LN2 = std::numbers::ln2;

double bits(double n, double error) { return -n * std::log(error) / (LN2 * LN2); }

void row(double percent, double per_item, long k, double mb) {
    std::string line = std::format("{:4.1f}%: {:4.1f} bits/item, ", percent, per_item);
    std::ranges::replace(line, '.', mark);
    std::println("{}k={:2}, {:3.0f} MB", line, k, mb);
}

int main() {
    const double n = 100'000'000; // expected items
    for (double p : {0.1, 0.01, 0.001}) {
        const double m = bits(n, p);
        const long k = std::lround(m / n * LN2);
        row(p * 100, m / n, k, m / 8 / 1e6);
    }
    // planned for 1%, but triple arrived
    const double m = bits(n, 0.01);
    const int k = 7;
    const double error = std::pow(1 - std::exp(-k * 3 * n / m), k);
    std::println("with triple the items: {:.0f}%", error * 100);
}
```

```output
10.0%:  4.8 bits/item, k= 3,  60 MB
 1.0%:  9.6 bits/item, k= 7, 120 MB
 0.1%: 14.4 bits/item, k=10, 180 MB
with triple the items: 44%
```

```notes
11 = "In practice, a ready-made Bloom filter library does this math."
23 = "The ideal k is ~0.7 × bits per item."
29 = "The page's formula: (1 − e^(−k·n/m))^k, with the panel computed for n, receiving 3n."
```

## incidente-bloom.log

{{quiz:c5-incident-1}}
