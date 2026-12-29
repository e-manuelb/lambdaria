+++
title = "Trees and graphs"
npc = "Kenji of the Bonsai"
hello = [
  "Every branch of this bonsai respects the trunk, not just the branch above it.",
  "And every kata on the board comes only after the katas it requires.",
]
after = "Range inherited in the tree, in-degree zero in the graph. Pruning done."

[techniques.inherited-range]
name = "Inherited range in a BST"
desc = "Validate a BST by passing (min, max) down: the left side inherits the node as its ceiling, the right side as its floor."

[techniques.kahn-zero-in-degree]
name = "Kahn by in-degree zero"
desc = "Queue the ones with in-degree 0; if the final order doesn't have every vertex, there is a cycle."

[techniques.skip-stale-entry]
name = "Skip the stale entry"
desc = "In Dijkstra with a priority queue, reinsert on improvement and ignore whatever leaves the heap with a distance greater than dist[u]."
+++

# Tree: solve the children, combine at the node

- DFS solves the left, solves the right and combines at the node: height = 1 + max(left, right), O(n) time and O(h) stack.
- In a BST each node respects all its ancestors: I pass the (min, max) range down, with unreachable bounds.
- In level-order BFS I read the queue's size once, at the start of the round: the level size.
- A degenerate tree makes recursion very deep: I use an explicit stack or BFS (in Java, not -Xss).

## ideia.md

```md
# Solve the children, combine at the node
Org chart: the payroll goes up from the bottom. That is **DFS** (Depth-First Search).
Calling it level by level is **BFS** (Breadth-First Search).
DFS on a tree: solve the left, solve the right, combine at the node. It costs O(n) time and O(h) stack.
In a **BST** (Binary Search Tree), each node respects all its ancestors, not just its parent.
The validation goes down with a range (min, max): the left side inherits the node as its ceiling.
```

```notes
4 = "Diameter is the same recursion: keep left + right in a global maximum."
```

```panel
kind = "table"
title = "The statement says → think of"
header = ["The statement says", "Think of", "Cost"]
rows = [
  ["\"Depth\", \"diameter\", \"is it balanced?\"", "Post-order DFS: solve the children, combine", "O(n), stack O(h)"],
  ["\"Level by level\", \"right-side view\"", "BFS with the queue size per level", "O(n)"],
  ["\"BST\", \"validate\", \"k-th smallest\"", "In-order; range (min, max) to validate", "O(h) to O(n)"],
  ["\"Lowest common ancestor\"", "DFS: each child reports whether it found p or q", "O(n)"],
]
```

## Tree.java

```java
import java.util.*;

public class Tree {
    record Node(int val, Node left, Node right) {}

    static Node leaf(int v) { return new Node(v, null, null); }

    static int maxDepth(Node r) {
        if (r == null) return 0;
        return 1 + Math.max(maxDepth(r.left()),
                            maxDepth(r.right()));
    }

    static List<List<Integer>> levelOrder(Node root) {
        List<List<Integer>> out = new ArrayList<>();
        Deque<Node> queue = new ArrayDeque<>();
        if (root != null) queue.add(root);
        while (!queue.isEmpty()) {
            List<Integer> level = new ArrayList<>();
            for (int n = queue.size(); n > 0; n--) {
                Node x = queue.poll();
                level.add(x.val());
                if (x.left() != null) queue.add(x.left());
                if (x.right() != null) queue.add(x.right());
            }
            out.add(level);
        }
        return out;
    }

    static boolean valid(Node r, long min, long max) {
        if (r == null) return true;
        if (r.val() <= min || r.val() >= max)
            return false;
        return valid(r.left(), min, r.val())
            && valid(r.right(), r.val(), max);
    }

    public static void main(String[] args) {
        Node t = new Node(3,
            new Node(5, leaf(6), new Node(2, leaf(7), leaf(4))),
            new Node(1, leaf(0), leaf(8)));
        System.out.println(levelOrder(t));
        System.out.println("height: " + maxDepth(t));
        Node bst = new Node(5, new Node(3, null, leaf(6)), null);
        boolean ok = valid(bst,
            Long.MIN_VALUE, Long.MAX_VALUE);
        System.out.println("valid BST: " + ok);
    }
}
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
height: 4
valid BST: false
```

```notes
10 = "Each call uses the thread's fixed stack. A chain-shaped tree overflows it; -Xss only postpones that. An explicit stack (ArrayDeque) puts the frontier on the heap."
20 = "Read once: this number is the size of the level. Inside the loop the queue changes."
35 = "The left side inherits the node as its ceiling: everything below it must be smaller."
```

```rust name=tree.rs
use std::collections::VecDeque;

type Link = Option<Box<Node>>;

struct Node {
    val: i32,
    left: Link,
    right: Link,
}

fn node(val: i32, left: Link, right: Link) -> Link {
    Some(Box::new(Node { val, left, right }))
}

fn leaf(v: i32) -> Link {
    node(v, None, None)
}

fn max_depth(r: &Link) -> usize {
    match r {
        None => 0,
        Some(n) => 1 + max_depth(&n.left).max(max_depth(&n.right)),
    }
}

fn level_order(root: &Link) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    let mut queue: VecDeque<&Node> = VecDeque::new();
    if let Some(r) = root {
        queue.push_back(r);
    }
    while !queue.is_empty() {
        let mut level = Vec::new();
        for _ in 0..queue.len() {
            let x = queue.pop_front().unwrap();
            level.push(x.val);
            if let Some(l) = &x.left {
                queue.push_back(l);
            }
            if let Some(r) = &x.right {
                queue.push_back(r);
            }
        }
        out.push(level);
    }
    out
}

fn valid(r: &Link, min: i64, max: i64) -> bool {
    let Some(n) = r else { return true };
    let v = n.val as i64;
    if v <= min || v >= max {
        return false;
    }
    valid(&n.left, min, v) && valid(&n.right, v, max)
}

fn main() {
    let t = node(
        3,
        node(5, leaf(6), node(2, leaf(7), leaf(4))),
        node(1, leaf(0), leaf(8)),
    );
    println!("{:?}", level_order(&t));
    println!("height: {}", max_depth(&t));
    let bst = node(5, node(3, None, leaf(6)), None);
    let ok = valid(&bst, i64::MIN, i64::MAX);
    println!("valid BST: {ok}");
}
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
height: 4
valid BST: false
```

```notes
22 = "Each call uses the thread's fixed stack. A chain-shaped tree overflows it. An explicit stack (`Vec`) puts the frontier on the heap."
34 = "Read once: `queue.len()` is evaluated before the loop, so it is the size of the level."
55 = "The left side inherits the node as its ceiling: everything below it must be smaller."
```

```python name=tree.py
from collections import deque


class Node:
    def __init__(self, val, left=None, right=None):
        self.val, self.left, self.right = val, left, right


def max_depth(r):
    if r is None:
        return 0
    return 1 + max(max_depth(r.left), max_depth(r.right))


def level_order(root):
    out = []
    queue = deque([root] if root else [])
    while queue:
        level = []
        for _ in range(len(queue)):
            x = queue.popleft()
            level.append(x.val)
            if x.left:
                queue.append(x.left)
            if x.right:
                queue.append(x.right)
        out.append(level)
    return out


def valid(r, low=float("-inf"), high=float("inf")):
    if r is None:
        return True
    if not low < r.val < high:
        return False
    return valid(r.left, low, r.val) and valid(r.right, r.val, high)


t = Node(3,
         Node(5, Node(6), Node(2, Node(7), Node(4))),
         Node(1, Node(0), Node(8)))
print(level_order(t))
print(f"height: {max_depth(t)}")
bst = Node(5, Node(3, None, Node(6)))
print(f"valid BST: {valid(bst)}")
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
height: 4
valid BST: False
```

```notes
9 = "CPython stops at 1,000 nested calls by default: walking a chain-shaped tree deeper than that raises `RecursionError`. An explicit stack (a list) keeps the frontier on the heap."
20 = "Read once: `range(len(queue))` is built before the loop starts, so it is the size of the level."
36 = "The left side inherits the node as its ceiling: everything below it must be smaller."
```

```typescript name=tree.ts
type Tree = { val: number; left?: Tree; right?: Tree };

const node = (val: number, left?: Tree, right?: Tree): Tree => ({ val, left, right });

function maxDepth(t?: Tree): number {
  if (!t) return 0;
  return 1 + Math.max(maxDepth(t.left), maxDepth(t.right));
}

function levelOrder(root: Tree): number[][] {
  const queue = [root];
  const levels: number[][] = [];
  let head = 0;
  while (head < queue.length) {
    const level: number[] = [];
    for (let left = queue.length - head; left > 0; left--) {
      const t = queue[head++];
      level.push(t.val);
      if (t.left) queue.push(t.left);
      if (t.right) queue.push(t.right);
    }
    levels.push(level);
  }
  return levels;
}

function isBst(t?: Tree, min = -Infinity, max = Infinity): boolean {
  if (!t) return true;
  if (t.val <= min || t.val >= max) return false;
  return isBst(t.left, min, t.val) && isBst(t.right, t.val, max);
}

const tree = node(3,
  node(5, node(6), node(2, node(7), node(4))),
  node(1, node(0), node(8)));
console.log(JSON.stringify(levelOrder(tree)));
console.log(`height: ${maxDepth(tree)}`);
console.log(`valid BST: ${isBst(node(5, node(3, undefined, node(6))))}`);
```

```output
[[3],[5,1],[6,2,0,8],[7,4]]
height: 4
valid BST: false
```

```notes
7 = "Each call uses the engine's limited call stack. A deep enough chain throws `RangeError`. An explicit stack (an array) keeps the frontier on the heap."
16 = "Read once, before the loop starts: it is the size of the level. A head index also avoids `shift()`, which moves the items left behind."
30 = "The left side inherits the node as its ceiling: everything below it must be smaller."
```

```go name=tree.go
package main

import (
	"fmt"
	"math"
)

type node struct {
	val         int
	left, right *node
}

func leaf(v int) *node {
	return &node{val: v}
}

func maxDepth(r *node) int {
	if r == nil {
		return 0
	}
	return 1 + max(maxDepth(r.left),
		maxDepth(r.right))
}

func levelOrder(root *node) [][]int {
	var out [][]int
	var queue []*node
	if root != nil {
		queue = append(queue, root)
	}
	for len(queue) > 0 {
		var level []int
		for range len(queue) {
			x := queue[0]
			queue = queue[1:]
			level = append(level, x.val)
			if x.left != nil {
				queue = append(queue, x.left)
			}
			if x.right != nil {
				queue = append(queue, x.right)
			}
		}
		out = append(out, level)
	}
	return out
}

func valid(r *node, low, high int) bool {
	if r == nil {
		return true
	}
	if r.val <= low || r.val >= high {
		return false
	}
	return valid(r.left, low, r.val) &&
		valid(r.right, r.val, high)
}

func main() {
	t := &node{3,
		&node{5, leaf(6), &node{2, leaf(7), leaf(4)}},
		&node{1, leaf(0), leaf(8)}}
	fmt.Println(levelOrder(t))
	fmt.Println("height:", maxDepth(t))
	bst := &node{5, &node{3, nil, leaf(6)}, nil}
	ok := valid(bst, math.MinInt, math.MaxInt)
	fmt.Println("valid BST:", ok)
}
```

```output
[[3] [5 1] [6 2 0 8] [7 4]]
height: 4
valid BST: false
```

```notes
17 = "Goroutine stacks grow to 1 GB (64-bit default), then the program dies; `recover` cannot help."
33 = "`len(queue)` is read only once."
56 = "The left side inherits the node as its ceiling."
```

```kotlin name=tree.kt
data class Node(
    val v: Int, val left: Node? = null, val right: Node? = null,
)

fun maxDepth(r: Node?): Int =
    if (r == null) 0
    else 1 + maxOf(maxDepth(r.left), maxDepth(r.right))

fun levelOrder(root: Node?): List<List<Int>> {
    val out = mutableListOf<List<Int>>()
    val queue = ArrayDeque<Node>()
    root?.let { queue.add(it) }
    while (queue.isNotEmpty()) {
        out.add(List(queue.size) {
            val x = queue.removeFirst()
            x.left?.let { queue.add(it) }
            x.right?.let { queue.add(it) }
            x.v
        })
    }
    return out
}

fun valid(r: Node?, min: Long, max: Long): Boolean {
    if (r == null) return true
    if (r.v <= min || r.v >= max) return false
    return valid(r.left, min, r.v.toLong()) &&
        valid(r.right, r.v.toLong(), max)
}

fun main() {
    val t = Node(3,
        Node(5, Node(6), Node(2, Node(7), Node(4))),
        Node(1, Node(0), Node(8)))
    println(levelOrder(t))
    println("height: ${maxDepth(t)}")
    val bst = Node(5, Node(3, right = Node(6)))
    val ok = valid(bst, Long.MIN_VALUE, Long.MAX_VALUE)
    println("valid BST: $ok")
}
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
height: 4
valid BST: false
```

```notes
7 = "A chain-shaped tree overflows the fixed thread stack; -Xss only postpones it."
14 = "Read once: the size of the level."
27 = "The left side inherits the node as its ceiling: everything below it must be smaller."
```

```ruby name=tree.rb
Node = Data.define(:val, :left, :right) do
  def initialize(val:, left: nil, right: nil) = super
end

def leaf(val) = Node.new(val)

def max_depth(node)
  return 0 unless node

  1 + [max_depth(node.left), max_depth(node.right)].max
end

def level_order(root)
  out = []
  queue = [root].compact
  until queue.empty?
    out << Array.new(queue.size) do
      x = queue.shift
      queue.push(*[x.left, x.right].compact)
      x.val
    end
  end
  out
end

def valid?(node, min = -Float::INFINITY, max = Float::INFINITY)
  return true unless node
  return false unless node.val > min && node.val < max

  valid?(node.left, min, node.val) &&
    valid?(node.right, node.val, max)
end

t = Node.new(
  3,
  Node.new(5, leaf(6), Node.new(2, leaf(7), leaf(4))),
  Node.new(1, leaf(0), leaf(8))
)
p level_order(t)
puts "height: #{max_depth(t)}"
bst = Node.new(5, Node.new(3, nil, leaf(6)), nil)
puts "valid BST: #{valid?(bst)}"
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
height: 4
valid BST: false
```

```notes
8 = "Each call uses a stack frame: a chain-shaped tree can overflow (SystemStackError). An explicit stack avoids it."
17 = "Read once: this number is the size of the level. Inside the block the queue changes."
30 = "The left side takes the node as ceiling: all below is smaller."
```

```csharp name=Tree.cs
var t = new Node(3,
    new Node(5, F(6), new Node(2, F(7), F(4))),
    new Node(1, F(0), F(8)));
var levels = LevelOrder(t)
    .Select(n => $"[{string.Join(", ", n)}]");
Console.WriteLine($"[{string.Join(", ", levels)}]");
Console.WriteLine($"height: {MaxDepth(t)}");
var bst = new Node(5, new Node(3, null, F(6)), null);
var ok = Valid(bst, long.MinValue, long.MaxValue);
Console.WriteLine($"valid BST: {ok}");

static Node F(int v) => new(v, null, null);

static int MaxDepth(Node? r)
{
    if (r is null) return 0;
    return 1 + Math.Max(MaxDepth(r.Left),
        MaxDepth(r.Right));
}

static List<List<int>> LevelOrder(Node? root)
{
    var result = new List<List<int>>();
    var queue = new Queue<Node>();
    if (root is not null) queue.Enqueue(root);
    while (queue.Count > 0)
    {
        var level = new List<int>();
        for (var n = queue.Count; n > 0; n--)
        {
            var x = queue.Dequeue();
            level.Add(x.Val);
            if (x.Left is not null) queue.Enqueue(x.Left);
            if (x.Right is not null) queue.Enqueue(x.Right);
        }
        result.Add(level);
    }
    return result;
}

static bool Valid(Node? r, long min, long max)
{
    if (r is null) return true;
    if (r.Val <= min || r.Val >= max) return false;
    return Valid(r.Left, min, r.Val)
        && Valid(r.Right, r.Val, max);
}

record Node(int Val, Node? Left, Node? Right);
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
height: 4
valid BST: False
```

```notes
17 = "A chain-shaped tree can overflow the call stack. Stack<T> keeps the pending nodes on the heap."
29 = "Read once: the size of the level."
45 = "On the left, the node becomes the ceiling."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-categorias.log

{{quiz:c1-incident-1}}

# Shortest path: the wave and the heap

- With no weights, BFS gives the shortest path: it visits by layers of distance, so the 1st arrival is the shortest. DFS may arrive earlier by a long path.
- I mark visited on enqueue, not on dequeue. A grid is an implicit graph: neighbors come from a vector of directions.
- With non-negative weights I swap the queue for a heap: Dijkstra. Rather than lower a priority in place, I reinsert and skip the stale entry.
- With a negative weight Dijkstra is wrong, because a closed node is never revisited: I use Bellman-Ford, O(V · E).

## ideia.md

```md
# The wave and the heap
A stone in the lake: the wave travels in rings. BFS visits by layers of distance, so the 1st arrival is the shortest.
A grid is an implicit graph: neighbors come from a vector of directions, with bounds checked first.
**Mark on enqueue**, not on dequeue: otherwise the same cell goes in several times.
Weights ≥ 0: swap the queue for a heap. That is Dijkstra.
Don't lower priorities in place: reinsert and skip the stale entry (`d > dist[u]`).
```

```notes
2 = "Multi-source (rotting oranges): put all the sources in the queue before starting."
3 = "Want the path, not just the distance? Keep each cell's parent."
5 = "Why ≥ 0: the node leaving the heap is closed, because adding weights ≥ 0 never makes a path cheaper. Dijkstra doesn't go back to it."
```

```panel
kind = "table"
title = "Weights → algorithm"
header = ["Weights", "Algorithm", "Cost"]
rows = [
  ["all equal", "BFS", "O(V + E)"],
  ["≥ 0", "Dijkstra", "O((V + E) log V)"],
  ["negative", "Bellman-Ford", "O(V · E)"],
]
```

## Grid.java

```java
import java.util.*;

public class Grid {
    static int adds;

    static int steps(char[][] g, boolean early) {
        int R = g.length, C = g[0].length;
        int[][] dist = new int[R][C];
        for (int[] r : dist) Arrays.fill(r, -1);
        Deque<int[]> queue = new ArrayDeque<>();
        queue.add(new int[] {0, 0, 0});
        adds = 1;
        if (early) dist[0][0] = 0;
        int[][] dirs = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};
        while (!queue.isEmpty()) {
            int[] c = queue.poll();
            if (!early) {
                if (dist[c[0]][c[1]] >= 0) continue;
                dist[c[0]][c[1]] = c[2];
            }
            if (c[0] == R - 1 && c[1] == C - 1)
                return c[2];
            for (int[] d : dirs) {
                int r = c[0] + d[0], k = c[1] + d[1];
                if (r < 0 || r >= R || k < 0 || k >= C
                    || g[r][k] == '#' || dist[r][k] >= 0)
                    continue;
                if (early) dist[r][k] = c[2] + 1;
                queue.add(new int[] {r, k, c[2] + 1});
                adds++;
            }
        }
        return -1;
    }

    static char[][] open(int n) {
        char[][] g = new char[n][n];
        for (char[] r : g) Arrays.fill(r, '.');
        return g;
    }

    public static void main(String[] args) {
        String[] m = {"..#.", ".##.", "....", "#.#."};
        char[][] p = new char[4][];
        for (int i = 0; i < 4; i++)
            p[i] = m[i].toCharArray();
        System.out.println("4x4: " + steps(p, true));
        for (boolean early : List.of(true, false)) {
            int d = steps(open(30), early);
            System.out.println((early ? "on enqueue"
                : "on dequeue") + ": dist " + d
                + ", add " + adds);
        }
    }
}
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
28 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
```

```rust name=grid.rs
use std::collections::VecDeque;

fn steps(g: &[Vec<u8>], early: bool) -> (i32, usize) {
    let (rows, cols) = (g.len(), g[0].len());
    let mut dist = vec![vec![-1; cols]; rows];
    let mut queue = VecDeque::new();
    queue.push_back((0usize, 0usize, 0));
    let mut adds = 1;
    if early {
        dist[0][0] = 0;
    }
    while let Some((r0, c0, d0)) = queue.pop_front() {
        if !early {
            if dist[r0][c0] >= 0 {
                continue;
            }
            dist[r0][c0] = d0;
        }
        if r0 == rows - 1 && c0 == cols - 1 {
            return (d0, adds);
        }
        for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (r, c) = (r0 as isize + dr, c0 as isize + dc);
            if r < 0 || r >= rows as isize || c < 0 || c >= cols as isize {
                continue;
            }
            let (r, c) = (r as usize, c as usize);
            if g[r][c] == b'#' || dist[r][c] >= 0 {
                continue;
            }
            if early {
                dist[r][c] = d0 + 1;
            }
            queue.push_back((r, c, d0 + 1));
            adds += 1;
        }
    }
    (-1, adds)
}

fn open(n: usize) -> Vec<Vec<u8>> {
    vec![vec![b'.'; n]; n]
}

fn main() {
    let m = ["..#.", ".##.", "....", "#.#."];
    let p: Vec<Vec<u8>> = m.iter().map(|s| s.bytes().collect()).collect();
    println!("4x4: {}", steps(&p, true).0);
    for early in [true, false] {
        let (d, adds) = steps(&open(30), early);
        let when = if early { "on enqueue" } else { "on dequeue" };
        println!("{when}: dist {d}, add {adds}");
    }
}
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
32 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
```

```python name=grid.py
from collections import deque


def steps(g, early):
    rows, cols = len(g), len(g[0])
    dist = [[-1] * cols for _ in range(rows)]
    queue = deque([(0, 0, 0)])
    adds = 1
    if early:
        dist[0][0] = 0
    while queue:
        r0, c0, d0 = queue.popleft()
        if not early:
            if dist[r0][c0] >= 0:
                continue
            dist[r0][c0] = d0
        if (r0, c0) == (rows - 1, cols - 1):
            return d0, adds
        for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            r, c = r0 + dr, c0 + dc
            if not (0 <= r < rows and 0 <= c < cols):
                continue
            if g[r][c] == "#" or dist[r][c] >= 0:
                continue
            if early:
                dist[r][c] = d0 + 1
            queue.append((r, c, d0 + 1))
            adds += 1
    return -1, adds


def open_grid(n):
    return ["." * n] * n


small = ["..#.", ".##.", "....", "#.#."]
print(f"4x4: {steps(small, True)[0]}")
for early in (True, False):
    d, adds = steps(open_grid(30), early)
    when = "on enqueue" if early else "on dequeue"
    print(f"{when}: dist {d}, add {adds}")
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
21 = "Test both ends: in Python a negative index does not fail, it reads from the other side of the list."
26 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
```

```typescript name=grid.ts
type Visit = [row: number, col: number, dist: number];

const moves = [[1, 0], [-1, 0], [0, 1], [0, -1]];

function steps(grid: string[], early: boolean): { dist: number; adds: number } {
  const rows = grid.length;
  const cols = grid[0].length;
  const dist = grid.map(() => new Array<number>(cols).fill(-1));
  const queue: Visit[] = [[0, 0, 0]];
  if (early) dist[0][0] = 0;
  for (const [row, col, d] of queue) {
    if (!early) {
      if (dist[row][col] >= 0) continue;
      dist[row][col] = d;
    }
    if (row === rows - 1 && col === cols - 1) return { dist: d, adds: queue.length };
    for (const [dr, dc] of moves) {
      const r = row + dr;
      const c = col + dc;
      if (r < 0 || r >= rows || c < 0 || c >= cols) continue;
      if (grid[r][c] === "#" || dist[r][c] >= 0) continue;
      if (early) dist[r][c] = d + 1;
      queue.push([r, c, d + 1]);
    }
  }
  return { dist: -1, adds: queue.length };
}

const open = (n: number) => new Array<string>(n).fill(".".repeat(n));

console.log(`4x4: ${steps(["..#.", ".##.", "....", "#.#."], true).dist}`);
for (const early of [true, false]) {
  const { dist, adds } = steps(open(30), early);
  const when = early ? "on enqueue" : "on dequeue";
  console.log(`${when}: dist ${dist}, add ${adds}`);
}
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
11 = "`for...of` also visits what is pushed during the loop, so the array works as the queue, with no `shift()`."
22 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
```

```go name=grid.go
package main

import (
	"bytes"
	"fmt"
)

type visit struct{ r, c, d int }

func steps(g [][]byte, early bool) (int, int) {
	rows, cols := len(g), len(g[0])
	dist := make([][]int, rows)
	for i := range dist {
		dist[i] = make([]int, cols)
		for j := range dist[i] {
			dist[i][j] = -1
		}
	}
	queue := []visit{{0, 0, 0}}
	adds := 1
	if early {
		dist[0][0] = 0
	}
	dirs := [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
	for len(queue) > 0 {
		v := queue[0]
		queue = queue[1:]
		if !early {
			if dist[v.r][v.c] >= 0 {
				continue
			}
			dist[v.r][v.c] = v.d
		}
		if v.r == rows-1 && v.c == cols-1 {
			return v.d, adds
		}
		for _, d := range dirs {
			r, c := v.r+d[0], v.c+d[1]
			if r < 0 || r >= rows || c < 0 || c >= cols ||
				g[r][c] == '#' || dist[r][c] >= 0 {
				continue
			}
			if early {
				dist[r][c] = v.d + 1
			}
			queue = append(queue, visit{r, c, v.d + 1})
			adds++
		}
	}
	return -1, adds
}

func open(n int) [][]byte {
	g := make([][]byte, n)
	for i := range g {
		g[i] = bytes.Repeat([]byte("."), n)
	}
	return g
}

func main() {
	var p [][]byte
	for _, row := range []string{"..#.", ".##.", "....", "#.#."} {
		p = append(p, []byte(row))
	}
	d, _ := steps(p, true)
	fmt.Println("4x4:", d)
	for _, early := range []bool{true, false} {
		d, adds := steps(open(30), early)
		when := "on dequeue"
		if early {
			when = "on enqueue"
		}
		fmt.Printf("%s: dist %d, add %d\n", when, d, adds)
	}
}
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
44 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
```

```kotlin name=grid.kt
var adds = 0

data class Cell(val r: Int, val c: Int, val d: Int)

fun steps(g: List<String>, early: Boolean): Int {
    val rows = g.size
    val cols = g[0].length
    val dist = Array(rows) { IntArray(cols) { -1 } }
    val queue = ArrayDeque<Cell>()
    queue.add(Cell(0, 0, 0))
    adds = 1
    if (early) dist[0][0] = 0
    val dirs = listOf(1 to 0, -1 to 0, 0 to 1, 0 to -1)
    while (queue.isNotEmpty()) {
        val (r, c, d) = queue.removeFirst()
        if (!early) {
            if (dist[r][c] >= 0) continue
            dist[r][c] = d
        }
        if (r == rows - 1 && c == cols - 1) return d
        for ((dr, dc) in dirs) {
            val y = r + dr
            val x = c + dc
            if (y !in 0 until rows || x !in 0 until cols ||
                g[y][x] == '#' || dist[y][x] >= 0) continue
            if (early) dist[y][x] = d + 1
            queue.add(Cell(y, x, d + 1))
            adds++
        }
    }
    return -1
}

fun open(n: Int) = List(n) { ".".repeat(n) }

fun main() {
    val small = listOf("..#.", ".##.", "....", "#.#.")
    println("4x4: ${steps(small, true)}")
    for (early in listOf(true, false)) {
        val d = steps(open(30), early)
        val name = if (early) "on enqueue" else "on dequeue"
        println("$name: dist $d, add $adds")
    }
}
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
26 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
```

```ruby name=grid.rb
DIRS = [[1, 0], [-1, 0], [0, 1], [0, -1]].freeze

def neighbors(grid, row, col)
  cells = DIRS.map { |down, right| [row + down, col + right] }
  cells.select do |y, x|
    y.between?(0, grid.size - 1) && x.between?(0, grid[0].size - 1) && grid[y][x] != "#"
  end
end

def enqueueable(cells, seen, early)
  return cells.select { seen.add?(it) } if early

  cells.reject { seen.include?(it) }
end

def goal(grid) = [grid.size - 1, grid[0].size - 1]

def steps(grid, early)
  seen = Set.new(early ? [[0, 0]] : [])
  queue = [[0, 0, 0]] # no shift: each also visits what is appended
  queue.each do |row, col, dist|
    next unless early || seen.add?([row, col])
    return [dist, queue.size] if [row, col] == goal(grid)

    fresh = enqueueable(neighbors(grid, row, col), seen, early)
    queue.concat(fresh.map { [*it, dist + 1] })
  end
  [-1, queue.size]
end

small = ["..#.", ".##.", "....", "#.#."]
puts "4x4: #{steps(small, true).first}"
[true, false].each do |early|
  d, adds = steps(Array.new(30, "." * 30), early)
  name = early ? "on enqueue" : "on dequeue"
  puts "#{name}: dist #{d}, add #{adds}"
end
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
11 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
20 = "The queue only grows: each also visits what concat appends. At the end, its size is the number of adds."
```

```csharp name=Grid.cs
string[] m = ["..#.", ".##.", "....", "#.#."];
char[][] p = [.. m.Select(l => l.ToCharArray())];
Console.WriteLine($"4x4: {Steps(p, true).Dist}");
foreach (var early in new[] { true, false })
{
    var (d, adds) = Steps(Open(30), early);
    var when = early
        ? "on enqueue"
        : "on dequeue";
    Console.WriteLine($"{when}: dist {d}, add {adds}");
}

static char[][] Open(int n) =>
    [.. Enumerable.Range(0, n)
        .Select(_ => new string('.', n).ToCharArray())];

static (int Dist, int Adds) Steps(char[][] g, bool early)
{
    int L = g.Length, C = g[0].Length;
    var dist = new int[L, C];
    for (var i = 0; i < L; i++)
        for (var j = 0; j < C; j++)
            dist[i, j] = -1;
    var queue = new Queue<(int L, int C, int D)>();
    queue.Enqueue((0, 0, 0));
    var adds = 1;
    if (early) dist[0, 0] = 0;
    (int, int)[] dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    while (queue.Count > 0)
    {
        var (r, c, d) = queue.Dequeue();
        if (!early)
        {
            if (dist[r, c] >= 0) continue;
            dist[r, c] = d;
        }
        if (r == L - 1 && c == C - 1) return (d, adds);
        foreach (var (dr, dc) in dirs)
        {
            int l = r + dr, k = c + dc;
            if (l < 0 || l >= L || k < 0 || k >= C
                || g[l][k] == '#' || dist[l, k] >= 0)
                continue;
            if (early) dist[l, k] = d + 1;
            queue.Enqueue((l, k, d + 1));
            adds++;
        }
    }
    return (-1, adds);
}
```

```output
4x4: 6
on enqueue: dist 58, add 900
on dequeue: dist 58, add 1741
```

```notes
44 = "Mark here, on enqueue: the cell doesn't go in again. The answer is the same, but the queue stays almost half the size."
```

## Network.java

```java
import java.util.*;

public class Network {
    // t[i] = {from, to, weight}
    static int time(int[][] t, int n, int k) {
        List<List<int[]>> adj = new ArrayList<>();
        for (int i = 0; i <= n; i++)
            adj.add(new ArrayList<>());
        for (int[] e : t)
            adj.get(e[0]).add(new int[] {e[1], e[2]});
        int[] dist = new int[n + 1];
        Arrays.fill(dist, Integer.MAX_VALUE);
        dist[k] = 0;
        PriorityQueue<int[]> pq = new PriorityQueue<>(
            Comparator.comparingInt(x -> x[1]));
        pq.add(new int[] {k, 0});
        while (!pq.isEmpty()) {
            int[] cur = pq.poll();
            int u = cur[0];
            if (cur[1] > dist[u]) {
                System.out.println("skipped (" + u + ", "
                    + cur[1] + "): dist[" + u + "] is already "
                    + dist[u]);
                continue;
            }
            for (int[] e : adj.get(u)) {
                int nd = dist[u] + e[1];
                if (nd < dist[e[0]]) {
                    dist[e[0]] = nd;
                    pq.add(new int[] {e[0], nd});
                }
            }
        }
        int max = 0;
        for (int i = 1; i <= n; i++) {
            if (dist[i] == Integer.MAX_VALUE) return -1;
            max = Math.max(max, dist[i]);
        }
        return max;
    }

    public static void main(String[] args) {
        int[][] network = {{1, 2, 7}, {1, 3, 2}, {3, 2, 1}};
        System.out.println("time to reach all: "
            + time(network, 3, 1));
    }
}
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
24 = "Removing the stale one from the queue with remove(Object) is O(n): don't. Skipping is O(1)."
```

```rust name=network.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// t[i] = (from, to, weight)
fn time(t: &[(usize, usize, i32)], n: usize, k: usize) -> i32 {
    let mut adj = vec![Vec::new(); n + 1];
    for &(a, b, w) in t {
        adj[a].push((b, w));
    }
    let mut dist = vec![i32::MAX; n + 1];
    dist[k] = 0;
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0, k)));
    while let Some(Reverse((d, u))) = pq.pop() {
        if d > dist[u] {
            println!("skipped ({u}, {d}): dist[{u}] is already {}", dist[u]);
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = dist[u] + w;
            if nd < dist[v] {
                dist[v] = nd;
                pq.push(Reverse((nd, v)));
            }
        }
    }
    let mut max = 0;
    for i in 1..=n {
        if dist[i] == i32::MAX {
            return -1;
        }
        max = max.max(dist[i]);
    }
    max
}

fn main() {
    let network = [(1, 2, 7), (1, 3, 2), (3, 2, 1)];
    println!("time to reach all: {}", time(&network, 3, 1));
}
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
15 = "Removing the stale one from the heap with `retain` is O(n): don't. Skipping is O(1)."
```

```python name=network.py
import heapq


# t[i] = (from, to, weight)
def time_to_all(t, n, k):
    adj = [[] for _ in range(n + 1)]
    for a, b, w in t:
        adj[a].append((b, w))
    dist = [float("inf")] * (n + 1)
    dist[k] = 0
    pq = [(0, k)]
    while pq:
        d, u = heapq.heappop(pq)
        if d > dist[u]:
            print(f"skipped ({u}, {d}): dist[{u}] is already {dist[u]}")
            continue
        for v, w in adj[u]:
            nd = dist[u] + w
            if nd < dist[v]:
                dist[v] = nd
                heapq.heappush(pq, (nd, v))
    far = max(dist[1:])
    return -1 if far == float("inf") else far


network = [(1, 2, 7), (1, 3, 2), (3, 2, 1)]
print(f"time to reach all: {time_to_all(network, 3, 1)}")
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
14 = "`heapq` has no decrease-key: skip the old entry when it comes out."
21 = "Distance first in the tuple: `heapq` compares tuples from the first element."
```

```typescript name=network.ts
class MinHeap {
  readonly items: [dist: number, node: number][] = [];

  push(dist: number, node: number): void {
    let i = this.items.length;
    while (i > 0) {
      const up = (i - 1) >> 1;
      if (this.items[up][0] <= dist) break;
      this.items[i] = this.items[up];
      i = up;
    }
    this.items[i] = [dist, node];
  }

  pop(): [dist: number, node: number] {
    const top = this.items[0];
    const last = this.items.pop()!;
    let i = 0;
    while (2 * i + 1 < this.items.length) {
      let child = 2 * i + 1;
      if (this.items[child + 1]?.[0] < this.items[child][0]) child++;
      if (this.items[child][0] >= last[0]) break;
      this.items[i] = this.items[child];
      i = child;
    }
    if (this.items.length > 0) this.items[i] = last;
    return top;
  }
}

// each edge is [from, to, weight]
function timeToAll(edges: number[][], n: number, source: number): number {
  const adj = Array.from({ length: n + 1 }, (): [number, number][] => []);
  for (const [from, to, weight] of edges) adj[from].push([to, weight]);
  const dist = new Array<number>(n + 1).fill(Infinity);
  dist[source] = 0;
  const heap = new MinHeap();
  heap.push(0, source);
  while (heap.items.length > 0) {
    const [d, u] = heap.pop();
    if (d > dist[u]) {
      console.log(`skipped (${u}, ${d}): dist[${u}] is already ${dist[u]}`);
      continue;
    }
    for (const [v, weight] of adj[u]) {
      const nd = dist[u] + weight;
      if (nd < dist[v]) {
        dist[v] = nd;
        heap.push(nd, v);
      }
    }
  }
  const far = Math.max(...dist.slice(1));
  return far === Infinity ? -1 : far;
}

console.log(`time to reach all: ${timeToAll([[1, 2, 7], [1, 3, 2], [3, 2, 1]], 3, 1)}`);
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
1 = "JavaScript has no built-in heap: an array where a parent is never larger than its children is enough."
41 = "Finding the old entry to remove it would scan the heap, O(n). Skipping it on the way out is O(1)."
```

```go name=network.go
package main

import (
	"container/heap"
	"fmt"
	"math"
	"slices"
)

type entry struct{ node, dist int }

type minHeap []entry

func (h minHeap) Len() int           { return len(h) }
func (h minHeap) Less(i, j int) bool { return h[i].dist < h[j].dist }
func (h minHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *minHeap) Push(x any)        { *h = append(*h, x.(entry)) }
func (h *minHeap) Pop() any {
	last := (*h)[len(*h)-1]
	*h = (*h)[:len(*h)-1]
	return last
}

// t[i] = {from, to, weight}
func timeToAll(t [][3]int, n, k int) int {
	adj := make([][]entry, n+1)
	for _, e := range t {
		adj[e[0]] = append(adj[e[0]], entry{e[1], e[2]})
	}
	dist := slices.Repeat([]int{math.MaxInt}, n+1)
	dist[k] = 0
	pq := &minHeap{{k, 0}}
	for pq.Len() > 0 {
		cur := heap.Pop(pq).(entry)
		u := cur.node
		if cur.dist > dist[u] {
			fmt.Printf("skipped (%d, %d): dist[%d] is already %d\n",
				u, cur.dist, u, dist[u])
			continue
		}
		for _, e := range adj[u] {
			nd := dist[u] + e.dist
			if nd < dist[e.node] {
				dist[e.node] = nd
				heap.Push(pq, entry{e.node, nd})
			}
		}
	}
	far := slices.Max(dist[1:])
	if far == math.MaxInt {
		return -1
	}
	return far
}

func main() {
	network := [][3]int{{1, 2, 7}, {1, 3, 2}, {3, 2, 1}}
	fmt.Println("time to reach all:", timeToAll(network, 3, 1))
}
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
36 = "Finding the old entry to remove it is O(n); skipping is O(1). `heap.Fix` can reorder an updated entry, but only if you track its index."
```

```kotlin name=network.kt
import java.util.PriorityQueue

// t: from, to, weight
fun time(t: List<Triple<Int, Int, Int>>, n: Int, k: Int): Int {
    val adj = List(n + 1) { mutableListOf<Pair<Int, Int>>() }
    for ((from, to, w) in t) adj[from].add(to to w)
    val dist = IntArray(n + 1) { Int.MAX_VALUE }
    dist[k] = 0
    // pairs of node and distance, shortest distance first
    val pq = PriorityQueue<Pair<Int, Int>>(compareBy { it.second })
    pq.add(k to 0)
    while (pq.isNotEmpty()) {
        val (u, d) = pq.poll()
        if (d > dist[u]) {
            println("skipped ($u, $d): " +
                "dist[$u] is already ${dist[u]}")
            continue
        }
        for ((v, w) in adj[u]) {
            val nd = dist[u] + w
            if (nd < dist[v]) {
                dist[v] = nd
                pq.add(v to nd)
            }
        }
    }
    val max = dist.drop(1).max()
    return if (max == Int.MAX_VALUE) -1 else max
}

fun main() {
    val network = listOf(
        Triple(1, 2, 7), Triple(1, 3, 2), Triple(3, 2, 1))
    println("time to reach all: ${time(network, 3, 1)}")
}
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
14 = "Removing the stale one from the queue with remove(element) is O(n): don't. Skipping is O(1)."
```

```ruby name=network.rb
class MinHeap
  def initialize(&rank)
    @rank = rank
    @items = []
  end

  def size = @items.size
  def peek = @items.first

  def push(item)
    @items << item
    rise(size - 1)
    self
  end

  def pop
    return if @items.empty?

    swap(0, size - 1)
    top = @items.pop
    sink(0)
    top
  end

  private

  def rise(pos)
    parent = (pos - 1) / 2
    return unless pos.positive? && less?(pos, parent)

    swap(pos, parent)
    rise(parent)
  end

  def sink(pos)
    child = [(2 * pos) + 1, (2 * pos) + 2].select { it < size }
                                          .min_by { @rank.call(@items[it]) }
    return unless child && less?(child, pos)

    swap(pos, child)
    sink(child)
  end

  def less?(one, other)
    @rank.call(@items[one]) < @rank.call(@items[other])
  end

  def swap(one, other)
    @items[one], @items[other] = @items[other], @items[one]
  end
end

# times: [from, to, weight]
def adjacency(times)
  adj = Hash.new { |hash, key| hash[key] = [] }
  times.each { |from, to, weight| adj[from] << [to, weight] }
  adj
end

def relax(edges, node, dist, heap)
  edges.each do |to, weight|
    best = dist[node] + weight
    next unless best < dist[to]

    dist[to] = best
    heap.push([to, best])
  end
end

def skip(node, cost, known)
  puts "skipped (#{node}, #{cost}): dist[#{node}] is already #{known}"
end

def farthest(dist)
  max = dist.drop(1).max
  max.infinite? ? -1 : max
end

def delay(times, nodes, source)
  adj = adjacency(times)
  dist = Array.new(nodes + 1, Float::INFINITY)
  dist[source] = 0
  heap = MinHeap.new(&:last).push([source, 0]) # [node, distance]
  while (node, cost = heap.pop)
    next skip(node, cost, dist[node]) if cost > dist[node]

    relax(adj[node], node, dist, heap)
  end
  farthest(dist)
end

network = [[1, 2, 7], [1, 3, 2], [3, 2, 1]]
puts "time to reach all: #{delay(network, 3, 1)}"
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
66 = "A better distance goes in as a new entry. Ruby has no built-in heap, so the class above is ours."
85 = "The stale entry stays in the queue: skipping it on the way out costs one comparison."
```

```csharp name=Network.cs
int[][] network = [[1, 2, 7], [1, 3, 2], [3, 2, 1]];
Console.WriteLine("time to reach all: "
    + Time(network, 3, 1));

// t[i] = {from, to, weight}
static int Time(int[][] t, int n, int k)
{
    var adj = new List<(int V, int W)>[n + 1];
    for (var i = 0; i <= n; i++)
        adj[i] = [];
    foreach (var e in t)
        adj[e[0]].Add((e[1], e[2]));
    var dist = new int[n + 1];
    Array.Fill(dist, int.MaxValue);
    dist[k] = 0;
    var pq = new PriorityQueue<int, int>();
    pq.Enqueue(k, 0);
    while (pq.TryDequeue(out var u, out var d))
    {
        if (d > dist[u])
        {
            Console.WriteLine($"skipped ({u}, {d}): "
                + $"dist[{u}] is already {dist[u]}");
            continue;
        }
        foreach (var (v, w) in adj[u])
        {
            var nd = dist[u] + w;
            if (nd < dist[v])
            {
                dist[v] = nd;
                pq.Enqueue(v, nd);
            }
        }
    }
    var max = 0;
    for (var i = 1; i <= n; i++)
    {
        if (dist[i] == int.MaxValue) return -1;
        max = Math.Max(max, dist[i]);
    }
    return max;
}
```

```output
skipped (2, 7): dist[2] is already 3
time to reach all: 3
```

```notes
20 = "Removing the stale entry with Remove is an O(n) search: don't. Skipping is O(1)."
```

# Dependencies: in-degree zero and cycles

- Kahn queues whatever has in-degree 0; each removal lowers the in-degree of its neighbors, and whoever reaches 0 goes in. O(V + E).
- If fewer than V vertices come out, a cycle is left: no order exists. A disconnected graph doesn't matter.
- I read the direction before coding: [a, b] in "prerequisites" is b before a, edge b → a.
- A cycle between modules (in Java, also between Spring beans) is the same problem. The fix is to break the cycle, not to hide it.

## ideia.md

```md
# In-degree zero first
Building a computer: the motherboard comes before the processor. A dependency is an edge; whatever depends on nothing goes first.
Kahn: the **in-degree** is how many dependencies are still missing. Queue the ones with in-degree 0; each removal lowers the in-degree of its neighbors; whoever reaches 0 goes in.
A vertex left out of the order? There is a cycle, and no order exists.
Read the direction before coding: `[a, b]` in "prerequisites" is b before a, edge b → a.
The same problem: a cycle between modules breaks the build. In Java, Maven rejects it, and since Boot 2.6 Spring rejects bean cycles at startup.
```

```notes
4 = "Alternative: DFS with three colors (white, gray, black). In Java, Spring does it this way: the bean \"in creation\" is the gray node seen again."
6 = "In Java, Spring's flag allows the circular reference and @Lazy injects a proxy: both only postpone the creation. The edges are still there."
```

## Katas.java

```java
import java.util.*;

public class Katas {
    // pre[i] = {a, b}: to train a, you need b
    static List<Integer> order(int n, int[][] pre) {
        List<List<Integer>> adj = new ArrayList<>();
        for (int i = 0; i < n; i++)
            adj.add(new ArrayList<>());
        int[] degree = new int[n];
        for (int[] p : pre) {
            adj.get(p[1]).add(p[0]);
            degree[p[0]]++;
        }
        Deque<Integer> queue = new ArrayDeque<>();
        for (int i = 0; i < n; i++)
            if (degree[i] == 0) queue.add(i);
        List<Integer> out = new ArrayList<>();
        while (!queue.isEmpty()) {
            int u = queue.poll();
            out.add(u);
            for (int v : adj.get(u))
                if (--degree[v] == 0) queue.add(v);
        }
        return out; // fewer than n: there is a cycle
    }

    public static void main(String[] args) {
        int[][] katas = {{1, 0}, {2, 0}, {3, 1}, {3, 2}};
        System.out.println("order: " + order(4, katas));
        int[][] cycle = {{1, 0}, {2, 1}, {1, 2}, {3, 0}};
        List<Integer> o = order(4, cycle);
        System.out.println("with cycle: " + o + ", "
            + o.size() + " of 4");
    }
}
```

```output
order: [0, 1, 2, 3]
with cycle: [0, 3], 2 of 4
```

```notes
11 = "Edge b → a: b comes first. Swapping p[0] and p[1] flips the whole order."
24 = "Fewer than n elements: a cycle is left."
```

```rust name=katas.rs
use std::collections::VecDeque;

// pre[i] = (a, b): to train a, you need b
fn order(n: usize, pre: &[(usize, usize)]) -> Vec<usize> {
    let mut adj = vec![Vec::new(); n];
    let mut degree = vec![0; n];
    for &(a, b) in pre {
        adj[b].push(a);
        degree[a] += 1;
    }
    let mut queue: VecDeque<usize> = (0..n).filter(|&i| degree[i] == 0).collect();
    let mut out = Vec::new();
    while let Some(u) = queue.pop_front() {
        out.push(u);
        for &v in &adj[u] {
            degree[v] -= 1;
            if degree[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    out // fewer than n: there is a cycle
}

fn main() {
    let katas = [(1, 0), (2, 0), (3, 1), (3, 2)];
    println!("order: {:?}", order(4, &katas));
    let cycle = [(1, 0), (2, 1), (1, 2), (3, 0)];
    let o = order(4, &cycle);
    println!("with cycle: {:?}, {} of 4", o, o.len());
}
```

```output
order: [0, 1, 2, 3]
with cycle: [0, 3], 2 of 4
```

```notes
8 = "Edge b → a: b comes first. Swapping `a` and `b` flips the whole order."
22 = "Fewer than n elements: a cycle is left."
```

```python name=katas.py
from collections import deque


# pre[i] = (a, b): to train a, you need b
def order(n, pre):
    adj = [[] for _ in range(n)]
    degree = [0] * n
    for a, b in pre:
        adj[b].append(a)
        degree[a] += 1
    queue = deque(i for i in range(n) if degree[i] == 0)
    out = []
    while queue:
        u = queue.popleft()
        out.append(u)
        for v in adj[u]:
            degree[v] -= 1
            if degree[v] == 0:
                queue.append(v)
    return out  # fewer than n: there is a cycle


katas = [(1, 0), (2, 0), (3, 1), (3, 2)]
print(f"order: {order(4, katas)}")
cycle = [(1, 0), (2, 1), (1, 2), (3, 0)]
o = order(4, cycle)
print(f"with cycle: {o}, {len(o)} of 4")
```

```output
order: [0, 1, 2, 3]
with cycle: [0, 3], 2 of 4
```

```notes
9 = "Edge b → a: b comes first. Swapping `a` and `b` flips the whole order."
20 = "Fewer than n elements: a cycle is left. `graphlib.TopologicalSorter` raises `CycleError`."
```

```typescript name=katas.ts
// each pair is [kata, required]: to train a kata, you need the other
function order(n: number, pairs: number[][]): number[] {
  const unlocks = Array.from({ length: n }, (): number[] => []);
  const missing = new Array<number>(n).fill(0);
  for (const [kata, required] of pairs) {
    unlocks[required].push(kata);
    missing[kata]++;
  }
  const queue = [...missing.keys()].filter((i) => missing[i] === 0);
  for (const done of queue) {
    for (const next of unlocks[done]) {
      if (--missing[next] === 0) queue.push(next);
    }
  }
  return queue; // fewer than n: there is a cycle
}

console.log(`order: ${JSON.stringify(order(4, [[1, 0], [2, 0], [3, 1], [3, 2]]))}`);
const stuck = order(4, [[1, 0], [2, 1], [1, 2], [3, 0]]);
console.log(`with cycle: ${JSON.stringify(stuck)}, ${stuck.length} of 4`);
```

```output
order: [0,1,2,3]
with cycle: [0,3], 2 of 4
```

```notes
6 = "Edge required → kata: the required one comes first. Swapping the two names flips the whole order."
10 = "The loop also reaches what is pushed while it runs: when it ends, the queue is the order."
15 = "Fewer than n elements: a cycle is left."
```

```go name=katas.go
package main

import "fmt"

// pre[i] = {a, b}: to train a, you need b
func order(n int, pre [][2]int) []int {
	adj := make([][]int, n)
	degree := make([]int, n)
	for _, p := range pre {
		adj[p[1]] = append(adj[p[1]], p[0])
		degree[p[0]]++
	}
	var queue, out []int
	for i := range n {
		if degree[i] == 0 {
			queue = append(queue, i)
		}
	}
	for len(queue) > 0 {
		u := queue[0]
		queue = queue[1:]
		out = append(out, u)
		for _, v := range adj[u] {
			degree[v]--
			if degree[v] == 0 {
				queue = append(queue, v)
			}
		}
	}
	return out // fewer than n: there is a cycle
}

func main() {
	katas := [][2]int{{1, 0}, {2, 0}, {3, 1}, {3, 2}}
	fmt.Println("order:", order(4, katas))
	cycle := [][2]int{{1, 0}, {2, 1}, {1, 2}, {3, 0}}
	o := order(4, cycle)
	fmt.Printf("with cycle: %v, %d of 4\n", o, len(o))
}
```

```output
order: [0 1 2 3]
with cycle: [0 3], 2 of 4
```

```notes
10 = "Edge b → a: b comes first. Swapping `p[0]` and `p[1]` flips the whole order."
30 = "Fewer than n elements: a cycle is left."
```

```kotlin name=katas.kt
// pre: (a, b) means that to train a, you need b
fun order(n: Int, pre: List<Pair<Int, Int>>): List<Int> {
    val adj = List(n) { mutableListOf<Int>() }
    val degree = IntArray(n)
    for ((a, b) in pre) {
        adj[b].add(a)
        degree[a]++
    }
    val queue = ArrayDeque((0 until n).filter { degree[it] == 0 })
    val out = mutableListOf<Int>()
    while (queue.isNotEmpty()) {
        val u = queue.removeFirst()
        out.add(u)
        for (v in adj[u])
            if (--degree[v] == 0) queue.add(v)
    }
    return out // fewer than n: there is a cycle
}

fun main() {
    val katas = listOf(1 to 0, 2 to 0, 3 to 1, 3 to 2)
    println("order: ${order(4, katas)}")
    val cycle = listOf(1 to 0, 2 to 1, 1 to 2, 3 to 0)
    val o = order(4, cycle)
    println("with cycle: $o, ${o.size} of 4")
}
```

```output
order: [0, 1, 2, 3]
with cycle: [0, 3], 2 of 4
```

```notes
6 = "Edge b → a: b comes first."
```

```ruby name=katas.rb
# pre: [kata, needed] means that, to train kata, you need needed
def graph(total, pre)
  adj = Array.new(total) { [] }
  degree = Array.new(total, 0)
  pre.each do |kata, needed|
    adj[needed] << kata
    degree[kata] += 1
  end
  [adj, degree]
end

def order(total, pre)
  adj, degree = graph(total, pre)
  queue = (0...total).select { degree[it].zero? }
  queue.each do |done|
    adj[done].each do |unlocked|
      degree[unlocked] -= 1
      queue << unlocked if degree[unlocked].zero?
    end
  end
  queue # fewer than total: there is a cycle
end

katas = [[1, 0], [2, 0], [3, 1], [3, 2]]
puts "order: #{order(4, katas)}"
o = order(4, [[1, 0], [2, 1], [1, 2], [3, 0]])
puts "with cycle: #{o}, #{o.size} of 4"
```

```output
order: [0, 1, 2, 3]
with cycle: [0, 3], 2 of 4
```

```notes
6 = "Edge needed → kata: what is needed comes first. Swapping the two flips the whole order."
21 = "Fewer than total elements: a cycle is left."
```

```csharp name=Katas.cs
int[][] katas = [[1, 0], [2, 0], [3, 1], [3, 2]];
Console.WriteLine($"order: [{string.Join(", ",
    Order(4, katas))}]");
int[][] cycle = [[1, 0], [2, 1], [1, 2], [3, 0]];
var o = Order(4, cycle);
Console.WriteLine($"with cycle: [{string.Join(", ", o)}], "
    + $"{o.Count} of 4");

// pre[i] = {a, b}: to train a, you need b
static List<int> Order(int n, int[][] pre)
{
    var adj = new List<int>[n];
    for (var i = 0; i < n; i++)
        adj[i] = [];
    var degree = new int[n];
    foreach (var p in pre)
    {
        adj[p[1]].Add(p[0]);
        degree[p[0]]++;
    }
    var queue = new Queue<int>();
    for (var i = 0; i < n; i++)
        if (degree[i] == 0) queue.Enqueue(i);
    var result = new List<int>();
    while (queue.TryDequeue(out var u))
    {
        result.Add(u);
        foreach (var v in adj[u])
            if (--degree[v] == 0) queue.Enqueue(v);
    }
    return result; // fewer than n: there is a cycle
}
```

```output
order: [0, 1, 2, 3]
with cycle: [0, 3], 2 of 4
```

```notes
18 = "Edge b → a: b comes first. Swapping p[0] and p[1] flips the whole order."
31 = "Fewer than n elements: a cycle is left."
```

## incidente-ciclo.log

{{quiz:c3-incident-1}}

# Groups that merge: union-find

- Union-find keeps one parent per element; the root represents the group. find climbs to the root; union links one root to the other.
- Path compression and union by size, together, give amortized O(α(n)). Each one alone gives O(log n).
- A union that finds the same root returns false: in a graph, that edge closes a cycle.
- With the whole graph given, BFS or DFS per component is enough. Union-find wins when the links arrive little by little.

## ideia.md

```md
# Classes with a representative
Each element keeps a parent; the **root** is the class representative. `find` climbs to the root; `union` links one root to the other.
Two optimizations: **path compression** (`find` flattens) and **union by size** (the smaller hangs from the larger).
Together they give amortized O(α(n)): less than 5 for any real n. Each one alone gives only O(log n).
A `union` that finds the same root returns `false`: in a graph, that edge closes a cycle.
In production, merging duplicate customer records by CPF (Cadastro de Pessoas Físicas, Brazil's individual taxpayer ID), email or phone is transitive. It is LeetCode's Accounts Merge.
```

```panel
kind = "table"
title = "BFS per component × union-find"
header = ["Situation", "Choice"]
rows = [
  ["Graph given all at once", "BFS or DFS per component: O(V + E), simpler"],
  ["Links arriving little by little", "union-find: almost constant per link"],
  ["Counting groups", "+1 per new element, −1 per effective union"],
]
```

## Accounts.java

```java
import java.util.*;

public class Accounts {
    static class UnionFind {
        final int[] parent, size;
        int groups;

        UnionFind(int n) {
            parent = new int[n];
            size = new int[n];
            groups = n;
            for (int i = 0; i < n; i++) {
                parent[i] = i;
                size[i] = 1;
            }
        }

        int find(int x) {
            while (parent[x] != x) {
                parent[x] = parent[parent[x]];
                x = parent[x];
            }
            return x;
        }

        boolean union(int a, int b) {
            int ra = find(a), rb = find(b);
            if (ra == rb) return false;
            if (size[ra] < size[rb]) {
                int t = ra; ra = rb; rb = t;
            }
            parent[rb] = ra;
            size[ra] += size[rb];
            groups--;
            return true;
        }
    }

    record Pair(int a, int b, String by) {}

    public static void main(String[] args) {
        var uf = new UnionFind(6);
        var pairs = List.of(
            new Pair(0, 1, "CPF"),
            new Pair(1, 2, "email"),
            new Pair(3, 4, "phone"),
            new Pair(4, 5, "CPF"),
            new Pair(5, 3, "email"));
        for (Pair p : pairs) {
            if (uf.union(p.a(), p.b()))
                System.out.println(p.a() + " and " + p.b()
                    + " (" + p.by() + "): " + uf.groups
                    + " groups");
            else
                System.out.println("pair (" + p.a() + ", "
                    + p.b() + "): already the same");
        }
        var g = new LinkedHashMap<Integer,
            List<Integer>>();
        for (int i = 0; i < 6; i++)
            g.computeIfAbsent(uf.find(i),
                r -> new ArrayList<>()).add(i);
        System.out.println(g.values());
    }
}
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0, 1, 2], [3, 4, 5]]
```

```notes
20 = "Compression: each step skips a level, and the path gets shorter for next time."
30 = "The smaller hangs from the larger: the tree grows slowly and find stays short."
```

```rust name=accounts.rs
struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    groups: usize,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind { parent: (0..n).collect(), size: vec![1; n], groups: n }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.groups -= 1;
        true
    }
}

fn main() {
    let mut uf = UnionFind::new(6);
    let pairs = [
        (0, 1, "CPF"),
        (1, 2, "email"),
        (3, 4, "phone"),
        (4, 5, "CPF"),
        (5, 3, "email"),
    ];
    for (a, b, by) in pairs {
        if uf.union(a, b) {
            println!("{a} and {b} ({by}): {} groups", uf.groups);
        } else {
            println!("pair ({a}, {b}): already the same");
        }
    }
    let mut g: Vec<(usize, Vec<usize>)> = Vec::new();
    for i in 0..6 {
        let root = uf.find(i);
        match g.iter_mut().find(|(r, _)| *r == root) {
            Some((_, members)) => members.push(i),
            None => g.push((root, vec![i])),
        }
    }
    let values: Vec<&Vec<usize>> = g.iter().map(|(_, m)| m).collect();
    println!("{:?}", values);
}
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0, 1, 2], [3, 4, 5]]
```

```notes
14 = "Compression: each step skips a level, and the path gets shorter for next time."
25 = "The smaller hangs from the larger: the tree grows slowly and `find` stays short."
```

```python name=accounts.py
class UnionFind:
    def __init__(self, n):
        self.parent = list(range(n))
        self.size = [1] * n
        self.groups = n

    def find(self, x):
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]
            x = self.parent[x]
        return x

    def union(self, a, b):
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        if self.size[ra] < self.size[rb]:
            ra, rb = rb, ra
        self.parent[rb] = ra
        self.size[ra] += self.size[rb]
        self.groups -= 1
        return True


uf = UnionFind(6)
pairs = [(0, 1, "CPF"), (1, 2, "email"), (3, 4, "phone"),
         (4, 5, "CPF"), (5, 3, "email")]
for a, b, by in pairs:
    if uf.union(a, b):
        print(f"{a} and {b} ({by}): {uf.groups} groups")
    else:
        print(f"pair ({a}, {b}): already the same")
g = {}
for i in range(6):
    g.setdefault(uf.find(i), []).append(i)
print(list(g.values()))
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0, 1, 2], [3, 4, 5]]
```

```notes
9 = "Compression: each step skips a level, and the path gets shorter for next time."
19 = "The smaller hangs from the larger: the tree grows slowly and `find` stays short."
```

```typescript name=accounts.ts
class UnionFind {
  readonly parent: number[];
  readonly size: number[];
  groups: number;

  constructor(n: number) {
    this.parent = Array.from({ length: n }, (_, i) => i);
    this.size = new Array<number>(n).fill(1);
    this.groups = n;
  }

  find(x: number): number {
    while (this.parent[x] !== x) {
      this.parent[x] = this.parent[this.parent[x]];
      x = this.parent[x];
    }
    return x;
  }

  union(a: number, b: number): boolean {
    let big = this.find(a);
    let small = this.find(b);
    if (big === small) return false;
    if (this.size[big] < this.size[small]) [big, small] = [small, big];
    this.parent[small] = big;
    this.size[big] += this.size[small];
    this.groups--;
    return true;
  }
}

const accounts = new UnionFind(6);
const matches: [number, number, string][] = [
  [0, 1, "CPF"], [1, 2, "email"], [3, 4, "phone"], [4, 5, "CPF"], [5, 3, "email"],
];
for (const [a, b, by] of matches) {
  console.log(accounts.union(a, b)
    ? `${a} and ${b} (${by}): ${accounts.groups} groups`
    : `pair (${a}, ${b}): already the same`);
}
const byRoot = Map.groupBy([0, 1, 2, 3, 4, 5], (i) => accounts.find(i));
console.log(JSON.stringify([...byRoot.values()]));
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0,1,2],[3,4,5]]
```

```notes
14 = "Compression: each step skips a level, and the path gets shorter for next time."
25 = "The smaller hangs from the larger: the tree grows slowly and `find` stays short."
```

```go name=accounts.go
package main

import "fmt"

type unionFind struct {
	parent, size []int
	groups       int
}

func newUnionFind(n int) *unionFind {
	uf := &unionFind{make([]int, n), make([]int, n), n}
	for i := range n {
		uf.parent[i] = i
		uf.size[i] = 1
	}
	return uf
}

func (uf *unionFind) find(x int) int {
	for uf.parent[x] != x {
		uf.parent[x] = uf.parent[uf.parent[x]]
		x = uf.parent[x]
	}
	return x
}

func (uf *unionFind) union(a, b int) bool {
	ra, rb := uf.find(a), uf.find(b)
	if ra == rb {
		return false
	}
	if uf.size[ra] < uf.size[rb] {
		ra, rb = rb, ra
	}
	uf.parent[rb] = ra
	uf.size[ra] += uf.size[rb]
	uf.groups--
	return true
}

type pair struct {
	a, b int
	by   string
}

func main() {
	uf := newUnionFind(6)
	pairs := []pair{{0, 1, "CPF"}, {1, 2, "email"}, {3, 4, "phone"},
		{4, 5, "CPF"}, {5, 3, "email"}}
	for _, p := range pairs {
		if uf.union(p.a, p.b) {
			fmt.Printf("%d and %d (%s): %d groups\n",
				p.a, p.b, p.by, uf.groups)
		} else {
			fmt.Printf("pair (%d, %d): already the same\n", p.a, p.b)
		}
	}
	index := map[int]int{}
	var groups [][]int
	for i := range 6 {
		root := uf.find(i)
		at, seen := index[root]
		if !seen {
			at = len(groups)
			index[root] = at
			groups = append(groups, nil)
		}
		groups[at] = append(groups[at], i)
	}
	fmt.Println(groups)
}
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0 1 2] [3 4 5]]
```

```notes
21 = "Compression: each step skips a level, and the path gets shorter for next time."
35 = "The smaller hangs from the larger: the tree grows slowly and `find` stays short."
```

```kotlin name=accounts.kt
class UnionFind(n: Int) {
    private val parent = IntArray(n) { it }
    private val size = IntArray(n) { 1 }
    var groups = n
        private set

    fun find(start: Int): Int {
        var x = start
        while (parent[x] != x) {
            parent[x] = parent[parent[x]]
            x = parent[x]
        }
        return x
    }

    fun union(a: Int, b: Int): Boolean {
        var ra = find(a)
        var rb = find(b)
        if (ra == rb) return false
        if (size[ra] < size[rb]) ra = rb.also { rb = ra }
        parent[rb] = ra
        size[ra] += size[rb]
        groups--
        return true
    }
}

fun main() {
    val uf = UnionFind(6)
    val pairs = listOf(
        Triple(0, 1, "CPF"),
        Triple(1, 2, "email"),
        Triple(3, 4, "phone"),
        Triple(4, 5, "CPF"),
        Triple(5, 3, "email"),
    )
    for ((a, b, by) in pairs) {
        if (uf.union(a, b))
            println("$a and $b ($by): ${uf.groups} groups")
        else
            println("pair ($a, $b): already the same")
    }
    println((0 until 6).groupBy { uf.find(it) }.values)
}
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0, 1, 2], [3, 4, 5]]
```

```notes
10 = "Compression: each step skips a level, and the path gets shorter for next time."
20 = "The smaller hangs from the larger: the tree grows slowly and find stays short. also swaps the two without a temporary."
```

```ruby name=accounts.rb
class UnionFind
  attr_reader :groups

  def initialize(total)
    @parent = Array.new(total) { it }
    @size = Array.new(total, 1)
    @groups = total
  end

  def find(item)
    while @parent[item] != item
      @parent[item] = @parent[@parent[item]]
      item = @parent[item]
    end
    item
  end

  # nil when already together
  def union(one, other)
    ra = find(one)
    rb = find(other)
    return if ra == rb

    ra, rb = rb, ra if @size[ra] < @size[rb]
    @parent[rb] = ra
    @size[ra] += @size[rb]
    @groups -= 1
  end
end

uf = UnionFind.new(6)
pairs = [
  [0, 1, "CPF"], [1, 2, "email"], [3, 4, "phone"],
  [4, 5, "CPF"], [5, 3, "email"]
]
pairs.each do |a, b, by|
  if uf.union(a, b)
    puts "#{a} and #{b} (#{by}): #{uf.groups} groups"
  else
    puts "pair (#{a}, #{b}): already the same"
  end
end
p (0...6).group_by { uf.find(it) }.values
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0, 1, 2], [3, 4, 5]]
```

```notes
12 = "Compression: each step skips a level, and the path gets shorter for next time."
25 = "The smaller hangs from the larger: the tree grows slowly and find stays short."
```

```csharp name=Accounts.cs
var uf = new UnionFind(6);
Par[] pairs =
[
    new(0, 1, "CPF"),
    new(1, 2, "email"),
    new(3, 4, "phone"),
    new(4, 5, "CPF"),
    new(5, 3, "email"),
];
foreach (var (a, b, by) in pairs)
{
    if (uf.Union(a, b))
        Console.WriteLine($"{a} and {b} ({by}): "
            + $"{uf.Groups} groups");
    else
        Console.WriteLine($"pair ({a}, {b}): already the same");
}
var g = Enumerable.Range(0, 6)
    .GroupBy(uf.Find)
    .Select(x => $"[{string.Join(", ", x)}]");
Console.WriteLine($"[{string.Join(", ", g)}]");

record Par(int A, int B, string By);

class UnionFind
{
    private readonly int[] parent, size;
    public int Groups { get; private set; }

    public UnionFind(int n)
    {
        parent = [.. Enumerable.Range(0, n)];
        size = new int[n];
        Array.Fill(size, 1);
        Groups = n;
    }

    public int Find(int x)
    {
        while (parent[x] != x)
        {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        return x;
    }

    public bool Union(int a, int b)
    {
        int ra = Find(a), rb = Find(b);
        if (ra == rb) return false;
        if (size[ra] < size[rb])
            (ra, rb) = (rb, ra);
        parent[rb] = ra;
        size[ra] += size[rb];
        Groups--;
        return true;
    }
}
```

```output
0 and 1 (CPF): 5 groups
1 and 2 (email): 4 groups
3 and 4 (phone): 3 groups
4 and 5 (CPF): 2 groups
pair (5, 3): already the same
[[0, 1, 2], [3, 4, 5]]
```

```notes
42 = "Compression: each step skips a level, and the path gets shorter for next time."
53 = "The smaller hangs from the larger: the tree grows slowly and find stays short."
```

## armadilha.java

{{quiz:c4-trap-1}}

# Deeper: what the interviewer digs into

- "At most k stops" breaks Dijkstra by cost: I use Bellman-Ford with k + 1 rounds, each reading a copy of the previous one. O(k · E).
- With reinsertion the heap holds up to E entries: O(E log E) = O(E log V). Weights only 0 or 1: 0-1 BFS with a deque, O(V + E).
- Grid too big: I count islands per block and stitch the borders with union-find. Total = local sum − effective unions.
- A trie is O(L) per word. With 10 million words, a radix tree, an FST or the search engine's completion.

## Flights.java

```java
import java.util.*;

public class Flights {
    static int price(int n, int[][] flights, int src,
                     int dst, int k, boolean copy) {
        int[] dist = new int[n];
        Arrays.fill(dist, Integer.MAX_VALUE);
        dist[src] = 0;
        for (int r = 0; r <= k; r++) {
            int[] prev = copy ? dist.clone() : dist;
            for (int[] f : flights)
                if (prev[f[0]] != Integer.MAX_VALUE
                    && prev[f[0]] + f[2] < dist[f[1]])
                    dist[f[1]] = prev[f[0]] + f[2];
        }
        return dist[dst] == Integer.MAX_VALUE
            ? -1 : dist[dst];
    }

    public static void main(String[] args) {
        int[][] v = {{0, 1, 1}, {1, 2, 1},
            {2, 3, 1}, {0, 3, 10}};
        System.out.println("with copy, 1 stop: "
            + price(4, v, 0, 3, 1, true));
        System.out.println("without copy, 1 stop: "
            + price(4, v, 0, 3, 1, false));
        System.out.println("no limit (Dijkstra): "
            + price(4, v, 0, 3, 4, true));
    }
}
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
10 = "Without the copy, the same round uses two edges: the flight with 1 stop becomes a path with 3 flights."
```

```rust name=flights.rs
fn price(n: usize, flights: &[[i32; 3]], src: usize, dst: usize, k: usize, copy: bool) -> i32 {
    let mut dist = vec![i32::MAX; n];
    dist[src] = 0;
    for _ in 0..=k {
        let prev = copy.then(|| dist.clone());
        for &[a, b, w] in flights {
            let (a, b) = (a as usize, b as usize);
            let from = prev.as_ref().map_or(dist[a], |p| p[a]);
            if from != i32::MAX && from + w < dist[b] {
                dist[b] = from + w;
            }
        }
    }
    if dist[dst] == i32::MAX { -1 } else { dist[dst] }
}

fn main() {
    let v = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]];
    println!("with copy, 1 stop: {}", price(4, &v, 0, 3, 1, true));
    println!("without copy, 1 stop: {}", price(4, &v, 0, 3, 1, false));
    println!("no limit (Dijkstra): {}", price(4, &v, 0, 3, 4, true));
}
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
8 = "Without the copy, the same round uses two edges: the flight with 1 stop becomes a path with 3 flights."
```

```python name=flights.py
def price(n, flights, src, dst, k, copy):
    dist = [float("inf")] * n
    dist[src] = 0
    for _ in range(k + 1):
        prev = dist[:] if copy else dist
        for a, b, w in flights:
            if prev[a] + w < dist[b]:
                dist[b] = prev[a] + w
    return -1 if dist[dst] == float("inf") else dist[dst]


v = [(0, 1, 1), (1, 2, 1), (2, 3, 1), (0, 3, 10)]
print(f"with copy, 1 stop: {price(4, v, 0, 3, 1, True)}")
print(f"without copy, 1 stop: {price(4, v, 0, 3, 1, False)}")
print(f"no limit (Dijkstra): {price(4, v, 0, 3, 4, True)}")
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
5 = "`dist[:]` makes a copy. Without it, `prev` is a second name for the same list, so one round uses two edges: the 1-stop search takes 3 flights."
```

```typescript name=flights.ts
type Flight = [from: number, to: number, price: number];

function cheapest(n: number, flights: Flight[], src: number, dst: number,
  stops: number, copy: boolean): number {
  const best = new Array<number>(n).fill(Infinity);
  best[src] = 0;
  for (let round = 0; round <= stops; round++) {
    const previous = copy ? [...best] : best;
    for (const [from, to, price] of flights) {
      best[to] = Math.min(best[to], previous[from] + price);
    }
  }
  return best[dst] === Infinity ? -1 : best[dst];
}

const flights: Flight[] = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]];
console.log(`with copy, 1 stop: ${cheapest(4, flights, 0, 3, 1, true)}`);
console.log(`without copy, 1 stop: ${cheapest(4, flights, 0, 3, 1, false)}`);
console.log(`no limit (Dijkstra): ${cheapest(4, flights, 0, 3, 4, true)}`);
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
8 = "`[...best]` makes a copy. Without it, the same round uses two edges: the 1-stop search takes 3 flights."
```

```go name=flights.go
package main

import (
	"fmt"
	"math"
	"slices"
)

func price(flights [][3]int, n, src, dst, k int, clone bool) int {
	dist := slices.Repeat([]int{math.MaxInt}, n)
	dist[src] = 0
	for range k + 1 {
		prev := dist
		if clone {
			prev = slices.Clone(dist)
		}
		for _, f := range flights {
			if prev[f[0]] != math.MaxInt && prev[f[0]]+f[2] < dist[f[1]] {
				dist[f[1]] = prev[f[0]] + f[2]
			}
		}
	}
	if dist[dst] == math.MaxInt {
		return -1
	}
	return dist[dst]
}

func main() {
	v := [][3]int{{0, 1, 1}, {1, 2, 1}, {2, 3, 1}, {0, 3, 10}}
	fmt.Println("with copy, 1 stop:", price(v, 4, 0, 3, 1, true))
	fmt.Println("without copy, 1 stop:", price(v, 4, 0, 3, 1, false))
	fmt.Println("no limit (Dijkstra):", price(v, 4, 0, 3, 4, true))
}
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
15 = "`slices.Clone` makes a copy. Without it, `prev` and `dist` share one array, so one round uses two edges: the 1-stop search takes 3 flights."
```

```kotlin name=flights.kt
data class Flight(val from: Int, val to: Int, val price: Int)

fun cheapest(
    n: Int, flights: List<Flight>, src: Int, dst: Int,
    k: Int, copy: Boolean,
): Int {
    val dist = IntArray(n) { Int.MAX_VALUE }
    dist[src] = 0
    repeat(k + 1) {
        val prev = if (copy) dist.copyOf() else dist
        for ((from, to, price) in flights)
            if (prev[from] != Int.MAX_VALUE &&
                prev[from] + price < dist[to])
                dist[to] = prev[from] + price
    }
    return if (dist[dst] == Int.MAX_VALUE) -1 else dist[dst]
}

fun main() {
    val v = listOf(Flight(0, 1, 1), Flight(1, 2, 1),
        Flight(2, 3, 1), Flight(0, 3, 10))
    println("with copy, 1 stop: " +
        cheapest(4, v, 0, 3, 1, true))
    println("without copy, 1 stop: " +
        cheapest(4, v, 0, 3, 1, false))
    println("no limit (Dijkstra): " +
        cheapest(4, v, 0, 3, 4, true))
}
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
10 = "Without the copy, the same round uses two edges: the flight with 1 stop becomes a path with 3 flights."
```

```ruby name=flights.rb
Flight = Data.define(:from, :to, :cost)

def relax(flights, dist, copy)
  prev = copy ? dist.dup : dist
  flights.each do |f|
    dist[f.to] = [dist[f.to], prev[f.from] + f.cost].min
  end
end

def price(flights, src, dst, stops, copy:)
  dist = Hash.new(Float::INFINITY)
  dist[src] = 0
  (stops + 1).times { relax(flights, dist, copy) }
  dist[dst].infinite? ? -1 : dist[dst]
end

v = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]].map { Flight.new(*it) }
puts "with copy, 1 stop: #{price(v, 0, 3, 1, copy: true)}"
puts "without copy, 1 stop: #{price(v, 0, 3, 1, copy: false)}"
puts "no limit (Dijkstra): #{price(v, 0, 3, 4, copy: true)}"
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
4 = "Without the copy, the same round uses two edges: the flight with 1 stop becomes a path with 3 flights."
```

```csharp name=Flights.cs
int[][] v = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]];
Console.WriteLine("with copy, 1 stop: "
    + Price(4, v, 0, 3, 1, true));
Console.WriteLine("without copy, 1 stop: "
    + Price(4, v, 0, 3, 1, false));
Console.WriteLine("no limit (Dijkstra): "
    + Price(4, v, 0, 3, 4, true));

static int Price(int n, int[][] flights, int src,
    int dst, int k, bool copy)
{
    var dist = new int[n];
    Array.Fill(dist, int.MaxValue);
    dist[src] = 0;
    for (var r = 0; r <= k; r++)
    {
        var prev = copy ? [.. dist] : dist;
        foreach (var f in flights)
            if (prev[f[0]] != int.MaxValue
                && prev[f[0]] + f[2] < dist[f[1]])
                dist[f[1]] = prev[f[0]] + f[2];
    }
    return dist[dst] == int.MaxValue ? -1 : dist[dst];
}
```

```output
with copy, 1 stop: 10
without copy, 1 stop: 3
no limit (Dijkstra): 3
```

```notes
17 = "Without the copy, the same round uses two edges: the flight with 1 stop becomes a path with 3 flights."
```

```panel
kind = "list"
title = "What else they dig into on shortest paths"
items = [
  "Reinsertion: each relaxation that improves puts a new entry in the heap, so it reaches E entries. Since E ≤ V², log E ≤ 2 log V. And in Java, `remove(Object)` on a `PriorityQueue` scans the queue: O(n).",
  "Weights only 0 or 1: **0-1 BFS** swaps the heap for a deque (in Java, `ArrayDeque`). A neighbor over a 0 edge has the same distance as the one leaving, and goes in at the front; over a 1 edge, it goes in at the back. The deque stays sorted: O(V + E).",
]
```

## incidente-ilhas.txt

{{quiz:c5-incident-1}}

## trie.md

```md
# From the trie to autocomplete
Trie: one node per letter and an end mark. Inserting and searching cost O(L) for a word of L letters.
Array of 26 children: fast, but only a-z. A map (Java: `HashMap`) of children: any alphabet, more memory per node.
Top 3 per prefix: DFS with a min-heap of 3, or a precomputed list in each node (costlier write, O(L) read).
Many words: a radix tree, or an FST (Finite State Transducer) like Lucene's, or the search engine.
```

```panel
kind = "flow"
title = "The trie drill"
steps = [
  "trie: insert, search, startsWith (208)",
  "top 3 per prefix",
  "doesn't fit in the heap",
]
```
