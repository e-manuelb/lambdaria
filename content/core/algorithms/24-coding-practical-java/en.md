+++
title = "Practical coding in Java"
npc = "Referee Valquíria"
hello = [
  "Here on the tatami, landing the strike is not enough. I watch your stance.",
  "Tests, edge cases and two threads at once: that is what I blow the whistle on.",
]
after = "A right strike with your guard down scores no point. Protect the invariant."

[techniques.await-in-while]
name = "wait inside the while"
desc = "Check the condition again on waking: another thread may have got there first (and in Java a spurious wakeup is allowed)."

[techniques.injectable-clock]
name = "Clock injected in the constructor"
desc = "Time comes in as a function (a LongSupplier in Java); the test advances a fake clock and checks the exact behavior, without depending on the real clock."

[techniques.cancel-on-timeout]
name = "Timeout that cancels the task"
desc = "A deadline on a thread's result does not stop the work: give the blocking call its own timeout. In Java, also keep the Future and call cancel(true)."

[track_titles]
python = "Practical coding in Python"
go = "Practical coding in Go"
js-ts = "Practical coding in JavaScript/TypeScript"
+++

# LRU: the index and the usage order

- An LRU is a hash map plus a doubly linked list: the map finds, the list orders by use.
- The list is doubly linked because, to take a node out of the middle, I need the previous one.
- None of the versions is thread-safe, because even get touches the list; in Java production I use Caffeine.

## ideia.md

```md
# The index and the usage order
An **LRU** is a stack of folders: the one you used goes back to the top, and the one at the bottom leaves when space runs out.
- A **hash map** is the index: it finds the node in O(1).
- The **doubly linked list** keeps the usage order and removes and inserts nodes in O(1).
- **Sentinels** at the head and the tail remove the `if`s for an empty list and for the first node.
- Short version: in Java, `LinkedHashMap(16, 0.75f, true)` plus `removeEldestEntry`; in Python, `collections.OrderedDict`.
```

```notes
2 = "LRU (Least Recently Used): when it fills up, whoever has gone unused the longest leaves."
```

```panel
kind = "flow"
title = "LeetCode 146, capacity 2"
steps = [
  "put 1, put 2: order [1, 2]",
  "get 1",
  "put 3",
  "put 4",
]
```

```panel
kind = "list"
title = "What the interviewer checks"
items = [
  "**API** (Application Programming Interface): a clear miss value on get (`Optional` in Java), capacity validated, structure hidden.",
  "Clarifying questions: capacity, thread-safe, nulls.",
  "Edge test: capacity 1.",
  "Production: a library, not a homemade LRU (in Java, Caffeine).",
]
```

## Lru.java

```java
import java.util.*;

public class Lru<K, V> {
    static class Node<K, V> {
        K k; V v; Node<K, V> prev, next;
        Node(K k, V v) { this.k = k; this.v = v; }
    }

    final int cap;
    final Map<K, Node<K, V>> index = new HashMap<>();
    // sentinels: never hold data
    final Node<K, V> head = new Node<>(null, null);
    final Node<K, V> tail = new Node<>(null, null);

    Lru(int cap) {
        if (cap <= 0)
            throw new IllegalArgumentException("cap > 0");
        this.cap = cap;
        head.next = tail;
        tail.prev = head;
    }

    void unlink(Node<K, V> n) {
        n.prev.next = n.next;
        n.next.prev = n.prev;
    }

    void addLast(Node<K, V> n) {
        n.prev = tail.prev;
        n.next = tail;
        tail.prev.next = n;
        tail.prev = n;
    }

    Optional<V> get(K k) {
        var n = index.get(k);
        if (n == null) return Optional.empty();
        unlink(n);
        addLast(n);
        return Optional.of(n.v);
    }

    void put(K k, V v) {
        var n = index.get(k);
        if (n != null) {
            n.v = v;
            unlink(n);
            addLast(n);
            return;
        }
        if (index.size() == cap) {
            var eldest = head.next;
            unlink(eldest);
            index.remove(eldest.k);
        }
        n = new Node<>(k, v);
        index.put(k, n);
        addLast(n);
    }

    @Override public String toString() {
        var ks = new ArrayList<K>();
        for (var n = head.next; n != tail; n = n.next)
            ks.add(n.k);
        return ks.toString();
    }

    public static void main(String[] args) {
        var c = new Lru<Integer, Integer>(2);
        c.put(1, 1);
        c.put(2, 2);
        System.out.println("get(1) = " + c.get(1));
        c.put(3, 3); // evicts 2
        System.out.println("get(2) = " + c.get(2));
        c.put(4, 4); // evicts 1
        System.out.println("get(1) = " + c.get(1));
        System.out.println("order: " + c);
    }
}
```

```output
get(1) = Optional[1]
get(2) = Optional.empty
get(1) = Optional.empty
order: [3, 4]
```

```notes
12 = "After the head sits the least recent; before the tail, the most recent."
24 = "That is why the list is doubly linked: without n.prev I would have to walk the list to find the previous one."
38 = "get also writes: it moves the node. That is why it is not thread-safe."
52 = "Full: the node right after the head leaves, the least recent."
```

```python name=lru.py
class Node:
    def __init__(self, key=None, value=None):
        self.key, self.value = key, value
        self.prev = self.next = None


class Lru:
    def __init__(self, capacity):
        if capacity <= 0:
            raise ValueError("capacity > 0")
        self.capacity = capacity
        self.index = {}
        # sentinels: never hold data
        self.head, self.tail = Node(), Node()
        self.head.next, self.tail.prev = self.tail, self.head

    def _unlink(self, node):
        node.prev.next = node.next
        node.next.prev = node.prev

    def _add_last(self, node):
        node.prev, node.next = self.tail.prev, self.tail
        self.tail.prev.next = node
        self.tail.prev = node

    def get(self, key):
        node = self.index.get(key)
        if node is None:
            return None
        self._unlink(node)
        self._add_last(node)
        return node.value

    def put(self, key, value):
        node = self.index.get(key)
        if node is not None:
            node.value = value
            self._unlink(node)
            self._add_last(node)
            return
        if len(self.index) == self.capacity:
            eldest = self.head.next
            self._unlink(eldest)
            del self.index[eldest.key]
        node = self.index[key] = Node(key, value)
        self._add_last(node)

    def keys(self):
        node = self.head.next
        while node is not self.tail:
            yield node.key
            node = node.next


cache = Lru(2)
cache.put(1, 1)
cache.put(2, 2)
print("get(1) =", cache.get(1))
cache.put(3, 3)  # evicts 2
print("get(2) =", cache.get(2))
cache.put(4, 4)  # evicts 1
print("get(1) =", cache.get(1))
print("order:", list(cache.keys()))
```

```output
get(1) = 1
get(2) = None
get(1) = None
order: [3, 4]
```

```notes
15 = "After the head sits the least recent; before the tail, the most recent."
18 = "That is why the list is doubly linked: without `prev` I would have to walk the list to find the previous one."
26 = "get also writes: it moves the node. That is why it is not thread-safe."
42 = "Full: the node right after the head leaves, the least recent."
```

```go name=lru.go
package main

import "fmt"

type Node struct {
	key, value int
	prev, next *Node
}

type Lru struct {
	capacity int
	index    map[int]*Node
	// sentinels: never hold data
	head, tail *Node
}

func NewLru(capacity int) *Lru {
	if capacity <= 0 {
		panic("capacity > 0")
	}
	head, tail := &Node{}, &Node{}
	head.next, tail.prev = tail, head
	return &Lru{capacity, map[int]*Node{}, head, tail}
}

func unlink(n *Node) {
	n.prev.next = n.next
	n.next.prev = n.prev
}

func (l *Lru) addLast(n *Node) {
	n.prev, n.next = l.tail.prev, l.tail
	l.tail.prev.next = n
	l.tail.prev = n
}

func (l *Lru) Get(key int) (int, bool) {
	n, ok := l.index[key]
	if !ok {
		return 0, false
	}
	unlink(n)
	l.addLast(n)
	return n.value, true
}

func (l *Lru) Put(key, value int) {
	if n, ok := l.index[key]; ok {
		n.value = value
		unlink(n)
		l.addLast(n)
		return
	}
	if len(l.index) == l.capacity {
		eldest := l.head.next
		unlink(eldest)
		delete(l.index, eldest.key)
	}
	n := &Node{key: key, value: value}
	l.index[key] = n
	l.addLast(n)
}

func (l *Lru) Keys() []int {
	var keys []int
	for n := l.head.next; n != l.tail; n = n.next {
		keys = append(keys, n.key)
	}
	return keys
}

func main() {
	cache := NewLru(2)
	cache.Put(1, 1)
	cache.Put(2, 2)
	fmt.Println(cache.Get(1))
	cache.Put(3, 3) // evicts 2
	fmt.Println(cache.Get(2))
	cache.Put(4, 4) // evicts 1
	fmt.Println(cache.Get(1))
	fmt.Println("order:", cache.Keys())
}
```

```output
1 true
0 false
0 false
order: [3 4]
```

```notes
21 = "Head side: least recent. Tail side: most recent."
26 = "`prev` is why the list is doubly linked."
37 = "Get also writes, so it is not thread-safe."
10 = "`container/list` has `PushFront`, `MoveToFront`, `MoveToBack` and `Back`."
55 = "Full: the least recent leaves."
```

```typescript name=lru.ts
class Entry<K, V> {
  key: K;
  value: V;
  // alone, an entry points to itself
  prev: Entry<K, V> = this;
  next: Entry<K, V> = this;
  constructor(key: K, value: V) {
    this.key = key;
    this.value = value;
  }
}

class Lru<K, V> {
  readonly #capacity: number;
  readonly #index = new Map<K, Entry<K, V>>();
  // one sentinel closes the ring: it never holds data
  readonly #ring = new Entry(undefined as K, undefined as V);

  constructor(capacity: number) {
    if (capacity <= 0) throw new RangeError("capacity > 0");
    this.#capacity = capacity;
  }

  #unlink(entry: Entry<K, V>): void {
    entry.prev.next = entry.next;
    entry.next.prev = entry.prev;
  }

  #addNewest(entry: Entry<K, V>): void {
    entry.prev = this.#ring.prev;
    entry.next = this.#ring;
    this.#ring.prev.next = entry;
    this.#ring.prev = entry;
  }

  get(key: K): V | undefined {
    const entry = this.#index.get(key);
    if (!entry) return undefined;
    this.#unlink(entry);
    this.#addNewest(entry);
    return entry.value;
  }

  put(key: K, value: V): void {
    let entry = this.#index.get(key);
    if (entry) {
      entry.value = value;
      this.#unlink(entry);
    } else {
      if (this.#index.size === this.#capacity) {
        const eldest = this.#ring.next;
        this.#unlink(eldest);
        this.#index.delete(eldest.key);
      }
      entry = new Entry(key, value);
      this.#index.set(key, entry);
    }
    this.#addNewest(entry);
  }

  keys(): K[] {
    const keys: K[] = [];
    for (let e = this.#ring.next; e !== this.#ring; e = e.next) {
      keys.push(e.key);
    }
    return keys;
  }
}

const cache = new Lru<number, number>(2);
cache.put(1, 1);
cache.put(2, 2);
console.log("get(1) =", cache.get(1));
cache.put(3, 3); // evicts 2
console.log("get(2) =", cache.get(2));
cache.put(4, 4); // evicts 1
console.log("get(1) =", cache.get(1));
console.log("order:", cache.keys());
```

```output
get(1) = 1
get(2) = undefined
get(1) = undefined
order: [ 3, 4 ]
```

```notes
17 = "One sentinel closes the ring: no `if` for an empty list or for the first entry."
25 = "Why doubly linked: without `prev` I would walk the ring to find the previous entry."
40 = "`get` also writes: it moves the entry."
51 = "Full: the entry after the sentinel leaves, the least recent."
```

```kotlin name=lru.kt
class Lru<K, V>(private val cap: Int) {
    private class Node<K, V>(val k: K?, var v: V?) {
        lateinit var prev: Node<K, V>
        lateinit var next: Node<K, V>
    }

    private val index = HashMap<K, Node<K, V>>()
    // sentinels: never hold data
    private val head = Node<K, V>(null, null)
    private val tail = Node<K, V>(null, null)

    init {
        require(cap > 0) { "cap > 0" }
        head.next = tail
        tail.prev = head
    }

    private fun unlink(n: Node<K, V>) {
        n.prev.next = n.next
        n.next.prev = n.prev
    }

    private fun toEnd(n: Node<K, V>) {
        n.prev = tail.prev
        n.next = tail
        tail.prev.next = n
        tail.prev = n
    }

    fun get(k: K): V? {
        val n = index[k] ?: return null
        unlink(n)
        toEnd(n)
        return n.v
    }

    fun put(k: K, v: V) {
        val found = index[k]
        if (found != null) {
            found.v = v
            unlink(found)
            toEnd(found)
            return
        }
        if (index.size == cap) {
            val oldest = head.next
            unlink(oldest)
            index.remove(oldest.k)
        }
        val n = Node(k, v)
        index[k] = n
        toEnd(n)
    }

    override fun toString(): String =
        generateSequence(head.next) { it.next }
            .takeWhile { it !== tail }
            .map { it.k }.toList().toString()
}

fun main() {
    val c = Lru<Int, Int>(2)
    c.put(1, 1)
    c.put(2, 2)
    println("get(1) = ${c.get(1)}")
    c.put(3, 3) // evicts 2
    println("get(2) = ${c.get(2)}")
    c.put(4, 4) // evicts 1
    println("get(1) = ${c.get(1)}")
    println("order: $c")
}
```

```output
get(1) = 1
get(2) = null
get(1) = null
order: [3, 4]
```

```notes
3 = "The node keeps its neighbors; the sentinels have no key or value."
57 = "Walks from head to tail, leaving the sentinels out."
```

```panel
kind = "table"
title = "By hand vs the library"
caption = "Offer both and ask which one the interviewer wants to see."
header = ["", "By hand", "Ready-made"]
rows = [
  ["Interview", "They ask for \"from scratch\": pointers and sentinels", "Shows you know the library"],
  ["Quick test", "More code to get wrong", "Ten lines and done"],
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# The ++ that loses counts

- value++ is read, add and write; two threads read the same value and one addition vanishes, with no exception.
- volatile guarantees visibility, not atomicity: I use synchronized, AtomicLong or LongAdder.
- I test with a CountDownLatch starting gate and a total that has to add up, but passing proves nothing: I say which invariant the lock protects.

## ideia.md

```md
# Three steps that look like one
`value++` is three steps: read, add and write.
Two threads read the same value and one addition vanishes, **with no exception**.
- `volatile` gives visibility, not atomicity.
- Fixes: `synchronized`, `AtomicLong`, `LongAdder`.
- Checking and acting separately on a map is the same race. The way out: `computeIfAbsent`, `merge`, `putIfAbsent`.
```

```notes
4 = "Without volatile, the JIT (Just-In-Time) compiler may keep the field in a register, and the error becomes erratic."
```

```panel
kind = "table"
title = "Which counter"
caption = "Deeper theory: Algorithms (CAS loop, cells per thread) and JVM (Atomic increment, Volatile flag)."
header = ["Counter", "When to use", "Cost"]
rows = [
  ["synchronized", "Simple, little contention", "Threads queue up on the monitor"],
  ["AtomicLong", "One value, medium contention", "CAS (Compare-And-Swap): no lock, retries if another thread changed it"],
  ["LongAdder", "Many writes, few reads", "`sum()` is not an atomic snapshot"],
]
```

## Counters.java

```java
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.function.*;

public class Counters {
    interface Counter { void add(); long value(); }

    static class Naive implements Counter {
        volatile long v;
        public void add() { v++; }
        public long value() { return v; }
    }

    static class Synchronized implements Counter {
        long v;
        public synchronized void add() { v++; }
        public synchronized long value() { return v; }
    }

    static class Atomic implements Counter {
        final AtomicLong v = new AtomicLong();
        public void add() { v.incrementAndGet(); }
        public long value() { return v.get(); }
    }

    static class Adder implements Counter {
        final LongAdder v = new LongAdder();
        public void add() { v.increment(); }
        public long value() { return v.sum(); }
    }

    static long run(Counter c, int n, int each)
            throws Exception {
        var gate = new CountDownLatch(1);
        try (var pool = Executors.newFixedThreadPool(n)) {
            for (int t = 0; t < n; t++)
                pool.submit(() -> {
                    gate.await();
                    for (int i = 0; i < each; i++)
                        c.add();
                    return null;
                });
            gate.countDown();
        }
        return c.value();
    }

    static void check(String name,
            Supplier<Counter> s) throws Exception {
        long expected = 8_000_000L;
        long v = run(s.get(), 8, 1_000_000);
        System.out.println(name + ": " + (v == expected
            ? v + " ok" : "lost increments"));
    }

    public static void main(String[] a) throws Exception {
        check("volatile long++", Naive::new);
        check("synchronized", Synchronized::new);
        check("AtomicLong", Atomic::new);
        check("LongAdder", Adder::new);
    }
}
```

```output
volatile long++: lost increments
synchronized: 8000000 ok
AtomicLong: 8000000 ok
LongAdder: 8000000 ok
```

```notes
10 = "The naive one: read, add and write. Two threads read the same value."
29 = "sum() adds up the cells: not an atomic snapshot if a write lands in between."
35 = "close() waits for the tasks: Java 19+."
38 = "They all start together: maximizes the contention."
```

```panel
kind = "list"
title = "Without the lost number"
items = [
  "The lost value changes on every run. The output only says that it lost some.",
]
```

## incidente-metricas.log

{{quiz:c2-incident-1}}

# The += that loses counts {track=python}

- `n += 1` is read, add and write, and the GIL (Global Interpreter Lock) does not join the three.
- I protect the shared value with `with lock:`, or let each worker keep its own tally and add them at the end.
- A test that passed proves nothing: I force the overlap and name the invariant the lock protects.

## ideia.md

```md
# The GIL is not your lock
In a standard CPython build, one thread at a time runs Python code. The GIL protects the interpreter, not your invariant.
- A thread can be switched out between the read and the write.
- "Look, then write" on a shared dict is the same race: one `with` around both.
- A missing dict key raises `KeyError`.
- Threads share memory. Processes do not: each has its own copy, and results come back as return values.
```

```panel
kind = "table"
title = "Which counter"
header = ["Counter", "When to use", "Cost"]
rows = [
  ["`with lock:`", "Simple and correct", "Threads queue on the lock"],
  ["Own tally per worker", "The total is only needed at the end", "No sharing, no lock"],
]
```

## counters.py

```python
import threading
from concurrent.futures import ThreadPoolExecutor

N, EACH = 8, 1000
gate = threading.Barrier(N)


class Unlocked:
    value = 0

    def add(self):
        seen = self.value      # read
        gate.wait()            # all read before any write
        self.value = seen + 1  # write


class Locked:
    value = 0
    lock = threading.Lock()

    def add(self):
        with self.lock:
            self.value += 1


def run(counter):
    def work():
        for _ in range(EACH):
            counter.add()

    with ThreadPoolExecutor(N) as pool:
        for future in [pool.submit(work) for _ in range(N)]:
            future.result()
    return counter.value


def own_tally(_):
    total = 0
    for _ in range(EACH):
        total += 1  # local: no other thread sees it
    return total


print("unlocked:", run(Unlocked()))
print("lock:", run(Locked()))
with ThreadPoolExecutor(N) as pool:
    print("own tallies:", sum(pool.map(own_tally, range(N))))
```

```output
unlocked: 1000
lock: 8000
own tallies: 8000
```

```notes
5 = "A Barrier releases the threads only when all `N` have arrived."
13 = "It forces the bad interleaving, so the failure shows on every run."
33 = "Waits for each worker before the total is read."
```

## incidente-metricas.log

{{quiz:c2-incident-2}}

# The ++ that loses counts {track=go}

- `n++` is read, add and write; goroutines that share it lose additions without any error.
- I protect the value with a `sync.Mutex`, use `atomic.Int64`, or give each goroutine its own tally.
- A test that passed proves nothing: I run it with `-race` and name the invariant.

## ideia.md

```md
# Three steps that look like one
`n++` is read, add and write.
Two goroutines read the same value and one addition vanishes, **with no panic**.
- `go run -race` and `go test -race` report unsynchronized access that really happened in that run.
- An atomic `Load` followed by an atomic `Store` is still two operations.
- `Add` does the three steps as one.
```

## counters.go

```go
package main

import (
	"fmt"
	"sync"
	"sync/atomic"
)

const workers, each = 8, 1000

func run(add func()) {
	var wg sync.WaitGroup
	for range workers {
		wg.Go(func() {
			for range each {
				add()
			}
		})
	}
	wg.Wait()
}

func unlocked() int64 {
	var total atomic.Int64
	var read, done sync.WaitGroup
	read.Add(workers)
	for range workers {
		done.Go(func() {
			seen := total.Load() // read
			read.Done()
			read.Wait()           // all read before any write
			total.Store(seen + 1) // write
		})
	}
	done.Wait()
	return total.Load()
}

func main() {
	fmt.Println("load, then store:", unlocked())

	var mu sync.Mutex
	plain := 0
	run(func() {
		mu.Lock()
		defer mu.Unlock()
		plain++
	})
	fmt.Println("mutex:", plain)

	var total atomic.Int64
	run(func() { total.Add(1) })
	fmt.Println("atomic add:", total.Load())

	tallies := make([]int, workers)
	var wg sync.WaitGroup
	for w := range workers {
		wg.Go(func() {
			for range each {
				tallies[w]++ // only w touches this slot
			}
		})
	}
	wg.Wait()
	sum := 0
	for _, t := range tallies {
		sum += t
	}
	fmt.Println("own tallies:", sum)
}
```

```output
load, then store: 1
mutex: 8000
atomic add: 8000
own tallies: 8000
```

```notes
29 = "Each call is atomic; the pair is not."
31 = "Forces the bad interleaving, so the loss shows on every run."
14 = "`wg.Go` starts the goroutine and counts it: Go 1.25+."
60 = "No sharing while they run; the sum happens after `Wait`."
```

## incidente-metricas.log

{{quiz:c2-incident-3}}

# The ++ that loses counts {track=js-ts}

- A copy of a shared value held across an await goes stale, and writing it back erases other additions.
- Worker threads run in parallel: on a SharedArrayBuffer, `n[0]++` is read, add and write, so I use `Atomics.add`.
- A test that passed proves nothing: I force the overlap and name the invariant.

## ideia.md

```md
# Where the race lives in JavaScript
A Node process runs your code on one **thread**: with no `await` in between, a read and a write cannot be split.
- Each `await` lets other calls run. What you read before it may be old after it.
- **Worker threads** run at the same time. Ordinary objects are copied to them; only a `SharedArrayBuffer` is shared.
- There `n[0]++` is three steps. `Atomics.add` is one.
- **Check, then act** on a `Map` with an `await` in between is the same race.
```


```panel
kind = "table"
title = "Which fix"
header = ["Where", "Fix"]
rows = [
  ["One thread, value in memory", "Read and write after the `await`, not around it"],
  ["One thread, value in a database", "Let the database add: `set n = n + 1`"],
  ["Worker threads", "`Atomics`, or one tally per worker"],
]
```


## counters.ts

```typescript
import { once } from "node:events";
import { setImmediate as tick } from "node:timers/promises";
import { isMainThread, Worker, workerData } from "node:worker_threads";

const WORKERS = 4;
const EACH = 10_000;
type Job = { cells: Int32Array; atomic: boolean };

function addInWorker({ cells, atomic }: Job): void {
  if (atomic) {
    for (let i = 0; i < EACH; i++) Atomics.add(cells, 0, 1);
    return;
  }
  const seen = Atomics.load(cells, 0); // read
  // cells[1] counts arrivals: all read before any write
  let arrived = Atomics.add(cells, 1, 1) + 1;
  if (arrived === WORKERS) Atomics.notify(cells, 1);
  while (arrived < WORKERS) {
    Atomics.wait(cells, 1, arrived);
    arrived = Atomics.load(cells, 1);
  }
  Atomics.store(cells, 0, seen + 1); // write
}

async function inWorkers(atomic: boolean): Promise<number> {
  const cells = new Int32Array(new SharedArrayBuffer(8));
  const workerData: Job = { cells, atomic };
  const exits = Array.from({ length: WORKERS }, () =>
    once(new Worker(new URL(import.meta.url), { workerData }),
      "exit"));
  await Promise.all(exits);
  return Atomics.load(cells, 0);
}

async function inOneThread(holdCopy: boolean): Promise<number> {
  let total = 0;
  async function add(): Promise<void> {
    if (holdCopy) {
      const seen = total;
      await tick(); // the other calls run here
      total = seen + 1;
    } else {
      await tick();
      total += 1; // read and write with no await between
    }
  }
  await Promise.all(Array.from({ length: 1000 }, add));
  return total;
}

if (isMainThread) {
  console.log("copy across an await:", await inOneThread(true));
  console.log("no await between:", await inOneThread(false));
  console.log("load, then store:", await inWorkers(false));
  console.log("Atomics.add:", await inWorkers(true));
} else {
  addInWorker(workerData as Job);
}
```

```output
copy across an await: 1
no await between: 1000
load, then store: 1
Atomics.add: 40000
```

```notes
14 = "Read, wait, write: the wait is what lets every worker read the same value."
39 = "This copy is already old when the call resumes."
```


## incidente-metricas.log

{{quiz:c2-incident-4}}

# The ++ that drops counts {track=kotlin}

- `v++` is read, add and write; two threads read the same value and one addition vanishes, with no exception.
- `@Volatile` gives visibility, not atomicity: I use `@Synchronized`, `AtomicLong` or `LongAdder`.
- A passing test proves nothing: I force contention and say which invariant the lock protects.

## ideia.md

```md
# Three steps that look like one
`total++` is three steps: read, add, write.
- Every thread sees a `@Volatile var`, but `++` is still three steps.
- `AtomicLong`: each call is atomic on its own.
- `LongAdder`: many writes; `sum()` is not an atomic snapshot.
- Check-then-act on a map is the same race: `computeIfAbsent`, `merge`, `putIfAbsent`.
```

## counters.kt

```kotlin
import java.util.concurrent.CountDownLatch
import java.util.concurrent.atomic.AtomicLong
import java.util.concurrent.atomic.LongAdder
import kotlin.concurrent.thread

interface Counter {
    fun add()
    fun value(): Long
}

class Naive : Counter {
    @Volatile var v = 0L
    override fun add() { v++ }
    override fun value() = v
}

class Synced : Counter {
    private var v = 0L
    @Synchronized override fun add() { v++ }
    @Synchronized override fun value() = v
}

class Atomic : Counter {
    private val v = AtomicLong()
    override fun add() { v.incrementAndGet() }
    override fun value() = v.get()
}

class Adder : Counter {
    private val v = LongAdder()
    override fun add() = v.increment()
    override fun value() = v.sum()
}

fun run(c: Counter, n: Int, each: Int): Long {
    val start = CountDownLatch(1)
    val ts = List(n) {
        thread {
            start.await()
            repeat(each) { c.add() }
        }
    }
    start.countDown()
    ts.forEach { it.join() }
    return c.value()
}

fun check(name: String, c: Counter) {
    val expected = 8_000_000L
    val v = run(c, 8, 1_000_000)
    println("$name: " + if (v == expected) "$v ok"
        else "lost increments")
}

fun main() {
    check("volatile long++", Naive())
    check("synchronized", Synced())
    check("AtomicLong", Atomic())
    check("LongAdder", Adder())
}
```

```output
volatile long++: lost increments
synchronized: 8000000 ok
AtomicLong: 8000000 ok
LongAdder: 8000000 ok
```

```notes
12 = "The naive one: visible to every thread, and it still drops additions."
19 = "One thread at a time on the object's monitor."
39 = "All start together: maximum contention."
44 = "I read the total only after all of them finish."
```

## incidente-metricas.log

{{quiz:c2-incident-5}}

# The time the test controls

- A token bucket refills at request time, time times rate capped at the capacity; refilling and spending share one synchronized.
- I use nanoTime, which is monotonic, and inject the clock so the test advances time without sleep.
- In a TTL I check the deadline on read, sweep now and then and remove with remove(key, entry), so a new put survives.

## ideia.md

```md
# A bucket that fills with time
Like a ticket machine at an office: there is a token, or you wait.
- **Capacity** is the largest burst; **rate** is the average pace.
- Lazy refill: on a request, add time × rate, capped at capacity. No thread fills the bucket.
- The whole method is `synchronized`: refilling and spending are a single operation.
- The clock comes in through the constructor: the test controls time.
- The **TTL** stores the expiry next to the value and checks it in `get`.
```

```notes
6 = "Use nanoTime: it is monotonic. currentTimeMillis jumps when NTP (Network Time Protocol) adjusts the clock."
7 = "TTL (Time To Live). Sweep now and then: a key never read would take up memory forever."
```

```panel
kind = "flow"
title = "A request on the bucket"
steps = [
  "Request arrives",
  "Refill: time × rate, capped at capacity",
  "Is there a token?",
  "Yes: spend one",
  "No",
]
```

## Bucket.java

```java
import java.util.concurrent.atomic.AtomicLong;
import java.util.function.LongSupplier;

public class Bucket {
    final long cap; final double perNano;
    final LongSupplier clock; // injected
    double tokens; long last;

    Bucket(long cap, double perSec, LongSupplier c) {
        this.cap = cap; perNano = perSec / 1e9;
        clock = c; tokens = cap;
        last = c.getAsLong();
    }

    synchronized boolean tryTake() { // refills and spends
        long now = clock.getAsLong();
        tokens = Math.min(cap,
            tokens + (now - last) * perNano);
        last = now;
        if (tokens < 1) return false;
        tokens--;
        return true;
    }

    String requests(int n) { // P = passed, x = 429
        var sb = new StringBuilder();
        for (int i = 0; i < n; i++)
            sb.append(tryTake() ? 'P' : 'x');
        return sb.toString();
    }

    public static void main(String[] args) {
        var t = new AtomicLong(0); // fake clock
        var b = new Bucket(5, 2.0, t::get);
        System.out.println("t=0s    " + b.requests(7));
        t.addAndGet(500_000_000L);       // +0.5 s
        System.out.println("t=0.5s  " + b.requests(2));
        t.addAndGet(60_000_000_000L);    // +60 s
        System.out.println("t=60.5s " + b.requests(7));
    }
}
```

```output
t=0s    PPPPPxx
t=0.5s  Px
t=60.5s PPPPPxx
```

```notes
15 = "Refill and spend together: otherwise two threads spend the same token."
17 = "The capacity is the ceiling: 60 s idle is not worth more than 5."
33 = "Fake clock: advancing is adding nanos."
```

```panel
kind = "table"
title = "In production, use"
header = ["Case", "Use"]
rows = [
  ["1 process", "Resilience4j RateLimiter"],
  ["Several processes", "Gateway or Redis"],
  ["Per client", "One bucket per key in a concurrent map, expiring the idle ones"],
  ["TTL", "Caffeine `expireAfterWrite` or Redis `EX`"],
]
```

## incidente-relogio.log

{{quiz:c3-incident-1}}

# A clock the test can move {track=python}

- A token bucket refills at request time, elapsed time times rate, capped at the capacity; refilling and spending share one lock.
- I measure intervals with `time.monotonic`, never with the wall clock, and inject the clock so the test needs no sleep.
- A TTL (Time To Live) keeps the deadline next to the value, checks it on read and sweeps now and then.

## ideia.md

```md
# A bucket that fills with time
There is a token, or you wait.
- **Capacity** is the largest burst; **rate** is the average pace.
- Lazy refill: on a request, add time × rate, capped at capacity. No thread fills the bucket.
- The clock is a function passed to the constructor.
- A key that is never read again stays in memory unless something sweeps it.
```

## bucket.py

```python
import threading
import time


class Bucket:
    def __init__(self, capacity, per_second, clock=time.monotonic):
        self.capacity, self.per_second = capacity, per_second
        self.clock = clock  # injected
        self.tokens, self.last = capacity, clock()
        self.lock = threading.Lock()

    def try_take(self):  # refills and spends
        with self.lock:
            now = self.clock()
            gained = (now - self.last) * self.per_second
            self.tokens = min(self.capacity, self.tokens + gained)
            self.last = now
            if self.tokens < 1:
                return False
            self.tokens -= 1
            return True


now = 0.0  # fake clock
bucket = Bucket(5, 2.0, clock=lambda: now)


def requests(n):  # P = passed, x = 429
    return "".join("P" if bucket.try_take() else "x" for _ in range(n))


print("t=0s   ", requests(7))
now += 0.5
print("t=0.5s ", requests(2))
now += 60
print("t=60.5s", requests(7))
```

```output
t=0s    PPPPPxx
t=0.5s  Px
t=60.5s PPPPPxx
```

```notes
8 = "The real program uses the default, a monotonic clock; a test passes its own."
13 = "Refill and spend together: otherwise two threads spend the same token."
16 = "The capacity is the ceiling: 60 s idle is not worth more than 5."
```

## incidente-relogio.log

{{quiz:c3-incident-2}}

# The time the test controls {track=go}

- A token bucket refills at request time, elapsed time times rate, capped at the capacity; refilling and spending share one mutex.
- `time.Now` carries a monotonic reading, so `Sub` is safe when the wall clock is adjusted.
- I inject the clock as a `func() time.Time`, so the test advances time without sleeping.

## ideia.md

```md
# A bucket that fills with time
There is a token, or you wait.
- **Capacity** is the largest burst; **rate** is the average pace.
- Lazy refill: on a request, add time × rate, capped at capacity. No goroutine fills the bucket.
- The clock is a function passed to the constructor.
- A TTL (Time To Live) keeps the deadline next to the value and checks it on read.
```

## bucket.go

```go
package main

import (
	"fmt"
	"strings"
	"sync"
	"time"
)

type Bucket struct {
	mu             sync.Mutex
	capacity, rate float64
	tokens         float64
	last           time.Time
	now            func() time.Time // injected
}

func NewBucket(capacity, rate float64,
	now func() time.Time) *Bucket {
	return &Bucket{capacity: capacity, rate: rate,
		tokens: capacity, last: now(), now: now}
}

func (b *Bucket) TryTake() bool { // refills and spends
	b.mu.Lock()
	defer b.mu.Unlock()
	t := b.now()
	gained := t.Sub(b.last).Seconds() * b.rate
	b.tokens = min(b.capacity, b.tokens+gained)
	b.last = t
	if b.tokens < 1 {
		return false
	}
	b.tokens--
	return true
}

func (b *Bucket) Requests(n int) string { // P, x = 429
	var out strings.Builder
	for range n {
		if b.TryTake() {
			out.WriteByte('P')
		} else {
			out.WriteByte('x')
		}
	}
	return out.String()
}

func main() {
	clock := time.Unix(0, 0) // fake clock
	b := NewBucket(5, 2, func() time.Time { return clock })
	fmt.Println("t=0s   ", b.Requests(7))
	clock = clock.Add(500 * time.Millisecond)
	fmt.Println("t=0.5s ", b.Requests(2))
	clock = clock.Add(60 * time.Second)
	fmt.Println("t=60.5s", b.Requests(7))
}
```

```output
t=0s    PPPPPxx
t=0.5s  Px
t=60.5s PPPPPxx
```

```notes
15 = "The real program passes `time.Now`; a test passes its own."
24 = "Refilling and spending happen under the same lock."
29 = "The capacity is the ceiling: 60 s idle is not worth more than 5."
```

## incidente-relogio.log

{{quiz:c3-incident-3}}

# The clock the test hands in {track=js-ts}

- A token bucket refills at request time, elapsed time times rate, capped at the capacity; refill and spend with no await between them.
- `performance.now()` is monotonic; `Date.now()` follows the wall clock, which can jump.
- I inject the clock as a function, so the test advances time without waiting.

## ideia.md

```md
# A bucket that fills with time
There is a token, or you wait.
- **Capacity** is the largest burst; **rate** is the average pace.
- Lazy refill: on a request, add time × rate, capped at capacity. No timer fills the bucket.
- The clock is a function passed to the constructor, with a default for production.
- A **TTL** (Time To Live) keeps the deadline next to the value and checks it on read.
```


## bucket.ts

```typescript
type Clock = () => number; // milliseconds

class Bucket {
  readonly #capacity: number;
  readonly #perMs: number;
  readonly #clock: Clock; // injected
  #tokens: number;
  #last: number;

  constructor(capacity: number, perSecond: number,
    clock: Clock = () => performance.now()) {
    this.#capacity = capacity;
    this.#perMs = perSecond / 1000;
    this.#clock = clock;
    this.#tokens = capacity;
    this.#last = clock();
  }

  tryTake(): boolean { // refills and spends, with no await
    const now = this.#clock();
    const gained = (now - this.#last) * this.#perMs;
    this.#tokens = Math.min(this.#capacity, this.#tokens + gained);
    this.#last = now;
    if (this.#tokens < 1) return false;
    this.#tokens -= 1;
    return true;
  }
}

let now = 0; // fake clock
const bucket = new Bucket(5, 2, () => now);

// P = passed, x = 429
const requests = (n: number): string =>
  Array.from({ length: n }, () => (bucket.tryTake() ? "P" : "x"))
    .join("");

console.log("t=0s   ", requests(7));
now += 500;
console.log("t=0.5s ", requests(2));
now += 60_000;
console.log("t=60.5s", requests(7));
```

```output
t=0s    PPPPPxx
t=0.5s  Px
t=60.5s PPPPPxx
```

```notes
11 = "The default is a monotonic clock; a test passes its own."
19 = "No `await` from here to the end: two requests cannot spend the same token."
22 = "The capacity is the ceiling: 60 s idle is not worth more than 5."
```


## incidente-relogio.log

{{quiz:c3-incident-4}}

# The clock the test holds {track=kotlin}

- A token bucket refills on request, time × rate capped at capacity; refill and spend share one `@Synchronized`.
- The clock is a `() -> Long` in the constructor, `System::nanoTime` by default, and the test advances it with no sleep.
- All the code reads time from that same injected clock.

## ideia.md

```md
# A bucket that fills with time
- **Capacity** is the largest burst; **rate** is the average pace.
- The refill is computed on request; no thread fills the bucket.
- `nanoTime` is monotonic and fit for measuring intervals.
- With no injected clock, the test depends on the real one.
```

## bucket.kt

```kotlin
import java.util.concurrent.atomic.AtomicLong

class Bucket(
    private val cap: Long,
    perSec: Double,
    private val clock: () -> Long = System::nanoTime,
) {
    private val perNano = perSec / 1e9
    private var tokens = cap.toDouble()
    private var last = clock()

    @Synchronized
    fun tryTake(): Boolean { // refills and spends
        val now = clock()
        tokens = minOf(cap.toDouble(),
            tokens + (now - last) * perNano)
        last = now
        if (tokens < 1) return false
        tokens--
        return true
    }

    fun requests(n: Int): String = // P = passed, x = 429
        (1..n).joinToString("") {
            if (tryTake()) "P" else "x"
        }
}

fun main() {
    val t = AtomicLong(0) // fake clock
    val b = Bucket(5, 2.0, t::get)
    println("t=0s    " + b.requests(7))
    t.addAndGet(500_000_000)       // +0.5 s
    println("t=0.5s  " + b.requests(2))
    t.addAndGet(60_000_000_000)    // +60 s
    println("t=60.5s " + b.requests(7))
}
```

```output
t=0s    PPPPPxx
t=0.5s  Px
t=60.5s PPPPPxx
```

```notes
6 = "Injected clock; the default is the real one."
12 = "Refill and spend together: otherwise two threads spend the same token."
15 = "The cap is the capacity: 60 idle seconds are worth no more than 5."
31 = "Fake clock: advancing is adding nanos."
```

## incidente-relogio.log

{{quiz:c3-incident-5}}

# Waiting without burning CPU: the blocking queue

- One lock and two conditions: whoever puts waits on notFull, whoever takes waits on notEmpty, and await releases the lock while it sleeps.
- The condition goes in a while, because waking up does not guarantee the condition: another thread may get there first (and in Java spurious wakeups exist).
- unlock in the finally; and if the one putting is a web request, offer with a deadline and a 429 instead of blocking.

## ideia.md

```md
# One lock, two waiting rooms
A bakery with a counter that holds 2 trays: the door is the lock, and the bench marked "waiting for space" is the Condition.
- `await()` releases the lock and sleeps without burning **CPU** (Central Processing Unit).
- On waking, the thread reacquires the lock before going on.
- Check the condition in a **while**, never in an `if`.
- `unlock` always in the `finally`.
- Two conditions: `signal` wakes only the side that can move.
```

```panel
kind = "flow"
title = "Another thread cuts in line"
caption = "With if, C1 would take from an empty queue: size −1."
steps = [
  "C1: await on notEmpty",
  "P1: puts A and signals",
  "C2: grabs the lock first and takes A",
  "C1: reacquires and checks in the while",
]
```

## BoundedQueue.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.concurrent.locks.*;

public class BoundedQueue<E> {
    final Object[] items;
    int head, tail, count; // circular buffer
    final ReentrantLock lock = new ReentrantLock();
    final Condition notFull = lock.newCondition();
    final Condition notEmpty = lock.newCondition();

    BoundedQueue(int cap) { items = new Object[cap]; }

    void put(E e) throws InterruptedException {
        lock.lockInterruptibly();
        try {
            while (count == items.length)
                notFull.await();
            items[tail] = e;
            tail = (tail + 1) % items.length;
            count++;
            notEmpty.signal();
        } finally {
            lock.unlock();
        }
    }

    @SuppressWarnings("unchecked")
    E take() throws InterruptedException {
        lock.lockInterruptibly();
        try {
            while (count == 0)
                notEmpty.await();
            E e = (E) items[head];
            items[head] = null;
            head = (head + 1) % items.length;
            count--;
            notFull.signal();
            return e;
        } finally {
            lock.unlock();
        }
    }

    int size() {
        lock.lock();
        try { return count; }
        finally { lock.unlock(); }
    }

    public static void main(String[] a) throws Exception {
        var q0 = new BoundedQueue<Integer>(3);
        q0.put(1); q0.put(2); q0.take();
        q0.put(3); q0.put(4);
        System.out.println("fifo: "
            + List.of(q0.take(), q0.take(), q0.take()));

        var full = new BoundedQueue<String>(1);
        full.put("a");
        var prod = Thread.ofPlatform().start(() -> {
            try { full.put("b"); }
            catch (InterruptedException e) { }
        });
        while (prod.getState() != Thread.State.WAITING)
            Thread.onSpinWait();
        System.out.println(
            "producer: " + prod.getState());
        full.take();
        prod.join();

        var q = new BoundedQueue<Integer>(8);
        var sum = new AtomicLong();
        var largest = new AtomicInteger();
        try (var pool = Executors.newFixedThreadPool(8)) {
            for (int p = 0; p < 4; p++)
                pool.submit(() -> {
                    for (int i = 1; i <= 10_000; i++) {
                        q.put(i);
                        largest.accumulateAndGet(
                            q.size(), Math::max);
                    }
                    return null;
                });
            for (int c = 0; c < 4; c++)
                pool.submit(() -> {
                    for (int i = 0; i < 10_000; i++)
                        sum.addAndGet(q.take());
                    return null;
                });
        }
        long expected = 4L * 10_000 * 10_001 / 2;
        System.out.println("sum matches = "
            + (sum.get() == expected)
            + ", largest size seen <= 8: "
            + (largest.get() <= 8));

        var empty = new BoundedQueue<Integer>(1);
        var exited = new AtomicReference<String>("took");
        var cons = Thread.ofPlatform().start(() -> {
            try { empty.take(); }
            catch (InterruptedException e) {
                exited.set("interrupted");
            }
        });
        while (cons.getState() != Thread.State.WAITING)
            Thread.onSpinWait();
        cons.interrupt();
        cons.join();
        System.out.println("take: " + exited.get());
    }
}
```

```output
fifo: [2, 3, 4]
producer: WAITING
sum matches = true, largest size seen <= 8: true
take: interrupted
```

```notes
18 = "Waking up does not guarantee space: another thread may have cut in line."
19 = "The offer with a deadline uses awaitNanos, which returns the time left."
23 = "One new item: waking ONE consumer is enough."
24 = "Without the finally, an exception would leave the lock stuck."
36 = "Does not keep a reference: lets the GC (Garbage Collector) collect it."
```

```panel
kind = "list"
title = "In production"
items = [
  "This is Java's ArrayBlockingQueue: use the real one.",
  "An unbounded queue only postpones the OutOfMemoryError.",
  "Is the one putting a request thread? Blocking ties up the server pool: refuse early.",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

# A queue that makes you wait {track=python}

- One lock and two conditions: whoever puts waits for space, whoever takes waits for an item, and `wait` releases the lock while it sleeps.
- The check goes in a `while`, because waking up does not guarantee it.
- In production I use `queue.Queue(maxsize=...)`; a request thread gives `put` a deadline instead of blocking forever.

## ideia.md

```md
# One lock, two waiting rooms
A counter that holds 2 trays: the door is the lock, and each bench is a Condition.
- `with condition:` takes the lock and releases it on the way out, even on an exception.
- `wait()` releases the lock while the thread sleeps and takes it back before returning.
- Python has no thread interrupt: to stop a consumer, send a sentinel value (`queue.Queue` also has `shutdown()`, 3.13+).
```

```panel
kind = "flow"
title = "Another thread cuts in line"
caption = "With if, C1 would take from an empty deque."
steps = [
  "C1: waits for an item",
  "P1: puts A and notifies",
  "C2: grabs the lock first and takes A",
  "C1: takes the lock back and checks in the while",
]
```

## bounded_queue.py

```python
import threading
from collections import deque


class BoundedQueue:
    def __init__(self, capacity):
        self.items, self.capacity = deque(), capacity
        lock = threading.Lock()
        self.not_full = threading.Condition(lock)
        self.not_empty = threading.Condition(lock)

    def put(self, item):
        with self.not_full:
            while len(self.items) == self.capacity:
                self.not_full.wait()
            self.items.append(item)
            self.not_empty.notify()

    def get(self):
        with self.not_empty:
            while not self.items:
                self.not_empty.wait()
            item = self.items.popleft()
            self.not_full.notify()
            return item


queue = BoundedQueue(3)
queue.put(1)
queue.put(2)
queue.get()
queue.put(3)
queue.put(4)
print("fifo:", [queue.get() for _ in range(3)])

full = BoundedQueue(1)
full.put("a")
producer = threading.Thread(target=full.put, args=("b",))
producer.start()
producer.join(0.2)  # waits a little, then looks
print("producer blocked:", producer.is_alive())
full.get()
producer.join()

jobs, done = BoundedQueue(8), []


def consume():
    while (number := jobs.get()) is not None:
        done.append(number)


consumer = threading.Thread(target=consume)
consumer.start()
for number in range(1, 101):
    jobs.put(number)
jobs.put(None)  # sentinel: no more work
consumer.join()
print("sum:", sum(done))
```

```output
fifo: [2, 3, 4]
producer blocked: True
sum: 5050
```

```notes
9 = "Two waiting rooms, one door: both conditions use the same lock."
14 = "Waking up does not guarantee space: another thread may have cut in line."
17 = "One new item: waking ONE consumer is enough."
40 = "With a timeout, `join` returns even if the thread is still running."
```

## armadilha.py

{{quiz:c4-trap-2}}

# A queue that makes you wait {track=go}

- One mutex and two `sync.Cond`: whoever puts waits for space, whoever takes waits for an item.
- `Wait` releases the lock while it sleeps, and I call it inside a `for`, never an `if`.
- A buffered channel is already a blocking queue; a request uses `select` so it never blocks forever.

## ideia.md

```md
# One lock, two waiting rooms
A counter that holds 2 trays: the door is the mutex, and each bench is a Cond.
- `Wait` releases the lock and takes it back before returning.
- On waking, check the condition again: another goroutine may have got there first.
- `defer q.mu.Unlock()` releases the lock even on a panic.
- `select` with a `default` case refuses at once instead of waiting.
```

## bounded_queue.go

```go
package main

import (
	"fmt"
	"sync"
	"time"
)

type Queue struct {
	mu                sync.Mutex
	notFull, notEmpty *sync.Cond
	items             []int
	capacity          int
}

func NewQueue(capacity int) *Queue {
	q := &Queue{capacity: capacity}
	q.notFull = sync.NewCond(&q.mu)
	q.notEmpty = sync.NewCond(&q.mu)
	return q
}

func (q *Queue) Put(item int) {
	q.mu.Lock()
	defer q.mu.Unlock()
	for len(q.items) == q.capacity {
		q.notFull.Wait()
	}
	q.items = append(q.items, item)
	q.notEmpty.Signal()
}

func (q *Queue) Get() int {
	q.mu.Lock()
	defer q.mu.Unlock()
	for len(q.items) == 0 {
		q.notEmpty.Wait()
	}
	item := q.items[0]
	q.items = q.items[1:]
	q.notFull.Signal()
	return item
}

func main() {
	q := NewQueue(3)
	q.Put(1)
	q.Put(2)
	q.Get()
	q.Put(3)
	q.Put(4)
	fmt.Println("fifo:", q.Get(), q.Get(), q.Get())

	ch := make(chan string, 1) // the built-in version
	ch <- "a"
	sent := make(chan struct{})
	go func() {
		ch <- "b"
		close(sent)
	}()
	select {
	case <-sent:
		fmt.Println("producer: done")
	case <-time.After(200 * time.Millisecond):
		fmt.Println("producer: still blocked")
	}
	fmt.Println("took:", <-ch)
	<-sent

	select {
	case ch <- "c":
		fmt.Println("accepted")
	default:
		fmt.Println("full: refuse with 429")
	}
}
```

```output
fifo: 2 3 4
producer: still blocked
took: a
full: refuse with 429
```

```notes
19 = "Two waiting rooms, one door: both use the same mutex."
26 = "Waking up does not guarantee space: another goroutine may have cut in line."
30 = "One new item: waking ONE consumer is enough."
71 = "Full channel: the `default` case runs instead of blocking."
```

## armadilha.go

{{quiz:c4-trap-3}}

# A queue that makes you wait {track=js-ts}

- Whoever puts waits for space and whoever takes waits for an item: each sleeps on a promise that the other side resolves.
- The check goes in a `while`: between the wake-up and the resume, another call may get there first.
- A request does not wait forever: when the queue is full, I refuse with 429.

## ideia.md

```md
# Waiting without blocking the thread
A counter that holds 2 trays, with two benches: one to wait for space, one to wait for a tray.
- `await` suspends the function, not the thread: everyone else keeps running.
- To sleep, the call leaves its `resolve` function on a bench; whoever changes the queue calls one.
- Resolving does not run the sleeper at once. It resumes after the current code finishes.
- So it checks again, in a `while`.
```


```panel
kind = "flow"
title = "Another call cuts in line"
caption = "With if, the sleeper would take from an empty queue and get undefined."
steps = [
  "sleeper: waits for an item",
  "producer: puts A and resolves it",
  "cutter: takes A before the sleeper resumes",
  "sleeper: resumes, checks, sleeps again",
]
```


## bounded_queue.ts

```typescript
type Wake = () => void;

class BoundedQueue<T> {
  readonly #items: T[] = [];
  readonly #capacity: number;
  // two waiting rooms: each holds the calls that are asleep
  readonly #putters: Wake[] = [];
  readonly #takers: Wake[] = [];

  constructor(capacity: number) {
    this.#capacity = capacity;
  }

  async put(item: T): Promise<void> {
    while (this.#items.length === this.#capacity) {
      await new Promise<void>((wake) => this.#putters.push(wake));
    }
    this.#items.push(item);
    this.#takers.shift()?.();
  }

  async take(): Promise<T> {
    while (this.#items.length === 0) {
      await new Promise<void>((wake) => this.#takers.push(wake));
    }
    const item = this.#items.shift() as T;
    this.#putters.shift()?.();
    return item;
  }

  offer(item: T): boolean { // never waits
    if (this.#items.length === this.#capacity) return false;
    void this.put(item);
    return true;
  }
}

const queue = new BoundedQueue<string>(1);
const sleeper = queue.take(); // empty queue: it sleeps
void queue.put("A"); // wakes it, but it has not run yet
const cutter = queue.take(); // cuts in line and takes A
void queue.put("B");
console.log("cutter:", await cutter, "| sleeper:", await sleeper);

await queue.put("C");
let entered = false;
const producer = queue.put("D").then(() => (entered = true));
await new Promise(setImmediate);
console.log("producer done:", entered);
console.log("offer:", queue.offer("E") ? "accepted" : "429");
console.log("took:", await queue.take());
await producer;
console.log("producer done:", entered);
```

```output
cutter: A | sleeper: B
producer done: false
offer: 429
took: C
producer done: true
```

```notes
15 = "Waking up does not guarantee space: check again."
19 = "One new item: waking ONE consumer is enough."
32 = "Refusing early keeps the backlog from growing."
```


## armadilha.ts

{{quiz:c4-trap-4}}

# The queue that knows how to wait {track=kotlin}

- One lock and two conditions: producers wait on notFull, consumers on notEmpty, and `await` releases the lock while it sleeps.
- The condition goes in a `while`, because waking does not guarantee it: another thread may get there first and spurious wakeups happen.
- I release the lock in `finally` (`withLock` already does that).

## ideia.md

```md
# One lock, two waiting rooms
- `await()` releases the lock and sleeps; on waking, the thread takes the lock back before going on.
- `signal()` wakes one thread waiting on that condition; `signalAll()` wakes all.
- After changing the state, signal the side that can now move.
- Check the condition in a **while**, never in an `if`.
```

## bounded_queue.kt

```kotlin
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread
import kotlin.concurrent.withLock

class BoundedQueue<E : Any>(private val cap: Int) {
    private val items = ArrayDeque<E>(cap)
    private val lock = ReentrantLock()
    private val notFull = lock.newCondition()
    private val notEmpty = lock.newCondition()

    fun put(e: E) {
        lock.lockInterruptibly()
        try {
            while (items.size == cap) notFull.await()
            items.addLast(e)
            notEmpty.signal()
        } finally {
            lock.unlock()
        }
    }

    fun take(): E {
        lock.lockInterruptibly()
        try {
            while (items.isEmpty()) notEmpty.await()
            val e = items.removeFirst()
            notFull.signal()
            return e
        } finally {
            lock.unlock()
        }
    }

    fun size(): Int = lock.withLock { items.size }
}

fun awaitWaiting(t: Thread) {
    while (t.state != Thread.State.WAITING) {
        Thread.onSpinWait()
    }
}

fun main() {
    val f = BoundedQueue<Int>(3)
    f.put(1); f.put(2); f.take()
    f.put(3); f.put(4)
    println("fifo: " + listOf(f.take(), f.take(), f.take()))

    val full = BoundedQueue<String>(1)
    full.put("a")
    val prod = thread { full.put("b") }
    awaitWaiting(prod)
    println("producer: ${prod.state}")
    full.take()
    prod.join()

    val q = BoundedQueue<Int>(8)
    val sum = AtomicLong()
    val largest = AtomicInteger()
    val puts = List(4) {
        thread {
            for (i in 1..10_000) {
                q.put(i)
                largest.accumulateAndGet(q.size(), ::maxOf)
            }
        }
    }
    val takes = List(4) {
        thread {
            repeat(10_000) { sum.addAndGet(q.take().toLong()) }
        }
    }
    (puts + takes).forEach { it.join() }
    val expected = 4L * 10_000 * 10_001 / 2
    println("sum matches = ${sum.get() == expected}," +
        " largest size seen <= 8: ${largest.get() <= 8}")

    val empty = BoundedQueue<Int>(1)
    var outcome = "took"
    val consumer = thread {
        try {
            empty.take()
        } catch (e: InterruptedException) {
            outcome = "interrupted"
        }
    }
    awaitWaiting(consumer)
    consumer.interrupt()
    consumer.join()
    println("take: $outcome")
}
```

```output
fifo: [2, 3, 4]
producer: WAITING
sum matches = true, largest size seen <= 8: true
take: interrupted
```

```notes
16 = "Waking does not guarantee room: I check again."
18 = "One new item: waking one consumer is enough."
19 = "Without the finally, an exception would leave the lock held."
36 = "Reads the size under the lock."
```

## armadilha.kt

{{quiz:c4-trap-5}}

# The deadline that frees the thread

- Fan-out goes on its own executor, never on the commonPool, with completeOnTimeout per call and overall, and Optional.empty() as the fallback.
- The timeout completes the future, but the thread stays stuck in the slow call.
- To free it, I cancel the task with cancel(true) and set the HTTP client's read timeout.

## ideia.md

```md
# The future's deadline is not the thread's deadline
- Fan-out ("call three services and join") goes on an executor that is **your own and bounded**, not the commonPool.
- `completeOnTimeout` with `Optional.empty()` as the fallback: one slow supplier does not take the response down.
- The timeout completes the **future**, not the **thread**: it stays stuck in the slow call.
- Free it with `cancel(true)` and give the HTTP client its own read timeout.
```

```notes
2 = "supplyAsync without an executor runs on the commonPool, shared by the whole application: a blocking call there ties up everyone."
```

```panel
kind = "table"
title = "What stops what"
header = ["Mechanism", "What it stops"]
rows = [
  ["completeOnTimeout", "The future"],
  ["Future.cancel(true)", "Interrupts the thread, if the call responds to interruption"],
  ["Client read timeout", "The network call"],
]
```

## incidente-cotacao.log

{{quiz:c5-incident-1}}

## Quote.java

```java
import java.time.Duration;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

public class Quote {
    record Price(String who, int cents) {}
    interface Vendor {
        Price quote() throws Exception;
    }

    static final AtomicInteger interrupted =
        new AtomicInteger();

    static Vendor fake(String w, int c, long ms,
            boolean fails) {
        return () -> {
            try { Thread.sleep(ms); }
            catch (InterruptedException e) {
                interrupted.incrementAndGet();
                throw e;
            }
            if (fails) throw new Exception("503");
            return new Price(w, c);
        };
    }

    static CompletableFuture<Optional<Price>> call(
            ExecutorService io, Vendor f) {
        var r = new CompletableFuture<Optional<Price>>();
        Future<?> task = io.submit(() -> {
            try { r.complete(Optional.of(f.quote())); }
            catch (Exception e) {
                r.complete(Optional.empty());
            }
        });
        r.completeOnTimeout(Optional.empty(), 300,
            TimeUnit.MILLISECONDS);
        r.whenComplete((v, e) -> task.cancel(true));
        return r;
    }

    static Optional<Price> best(ExecutorService io,
            List<Vendor> fs) {
        var futures = fs.stream()
            .map(f -> call(io, f)).toList();
        return CompletableFuture
            .allOf(futures
                .toArray(CompletableFuture[]::new))
            .completeOnTimeout(null, 2, TimeUnit.SECONDS)
            .thenApply(v -> futures.stream()
                .map(CompletableFuture::join)
                .flatMap(Optional::stream)
                .min(Comparator
                    .comparingInt(Price::cents)))
            .join();
    }

    public static void main(String[] a) throws Exception {
        long before;
        try (var io = Executors.newFixedThreadPool(8)) {
            var r = best(io, List.of(
                fake("Rapidex", 2590, 80, false),
                fake("Cheapo", 1990, 5_000, false),
                fake("Flaky", 1500, 50, true)));
            System.out.println("best: "
                + r.get().who());
            while (interrupted.get() < 1)
                Thread.sleep(10);
            System.out.println("slow ones interrupted: "
                + interrupted.get());
            before = System.nanoTime();
        }
        long ms = (System.nanoTime() - before) / 1_000_000;
        System.out.println("close() without waiting for"
            + " the slow one: " + (ms < 1000));
    }
}
```

```output
best: Rapidex
slow ones interrupted: 1
close() without waiting for the slow one: true
```

```notes
37 = "Past 300 ms: the future becomes empty."
39 = "Already finished: nothing. Still running: interrupts."
56 = "Never throws: everything was completed with a value."
61 = "Own bounded executor: the slow call does not tie up the rest of the application."
```

# The deadline and the work {track=python}

- A deadline on a thread's result only stops the waiting: `future.cancel()` cannot stop a task that already runs.
- In asyncio, cancellation reaches the coroutine at its next `await`, so it stops for real.
- Either way, the client of the slow service gets its own timeout.

## ideia.md

```md
# Two kinds of deadline
- Threads: `future.result(timeout=...)` raises `TimeoutError`, and the task keeps running.
- asyncio: `asyncio.timeout(...)` cancels what is being awaited inside the block.
- Fan-out ("call three services and join") needs a fallback per call, so one slow vendor does not take the response down.
- A blocking call with no timeout can hold a thread for as long as the other side wants.
```

```panel
kind = "table"
title = "What stops what"
header = ["Mechanism", "What it stops"]
rows = [
  ["`result(timeout=...)`", "Only the waiting"],
  ["`Future.cancel()` (threads)", "A task that has not started"],
  ["`asyncio.timeout`", "The coroutine, at an `await`"],
  ["Client read timeout", "The network call"],
]
```

## incidente-cotacao.log

{{quiz:c5-incident-2}}

## quote.py

```python
import asyncio


async def vendor(name, cents, delay, fails=False):
    try:
        await asyncio.sleep(delay)
        if fails:
            raise ConnectionError("503")
        return cents, name
    finally:
        print("left:", name)


async def guarded(call):
    try:
        async with asyncio.timeout(0.3):
            return await call
    except (TimeoutError, ConnectionError):
        return None  # fallback


async def main():
    offers = await asyncio.gather(
        guarded(vendor("Rapidex", 2590, 0.08)),
        guarded(vendor("Cheapo", 1990, 5)),
        guarded(vendor("Flaky", 1500, 0.05, fails=True)))
    print("best:", min(o for o in offers if o)[1])


asyncio.run(main())
```

```output
left: Flaky
left: Rapidex
left: Cheapo
best: Rapidex
```

```notes
16 = "Past 300 ms, the awaited call is cancelled and `TimeoutError` comes out."
19 = "A slow or broken vendor becomes an empty offer."
23 = "The three calls run at the same time."
```

# The deadline travels in the context {track=go}

- A `context.WithTimeout` shared by the fan-out gives every call the same deadline.
- The deadline only signals: each call has to watch `ctx.Done()` or pass the `ctx` on.
- A call that fails or times out becomes an empty offer, so one slow vendor does not take the response down.

## ideia.md

```md
# Cancelling is cooperative
- A context does not kill a goroutine: it closes the `Done` channel.
- `http.NewRequestWithContext` and `db.QueryContext` watch it for you.
- A loop or a `time.Sleep` of your own does not.
- `defer cancel()` releases the timer as soon as you leave.
- Fan-out ("call three services and join") needs a fallback per call.
```

## incidente-cotacao.log

{{quiz:c5-incident-3}}

## quote.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"sync"
	"time"
)

type Price struct {
	Vendor string
	Cents  int
}

func vendor(ctx context.Context, name string, cents int,
	delay time.Duration, fails bool) (Price, error) {
	select {
	case <-time.After(delay):
	case <-ctx.Done():
		fmt.Println(name, "gave up:", ctx.Err())
		return Price{}, ctx.Err()
	}
	if fails {
		return Price{}, errors.New("503")
	}
	return Price{name, cents}, nil
}

func main() {
	calls := []struct {
		name  string
		cents int
		delay time.Duration
		fails bool
	}{
		{"Rapidex", 2590, 80 * time.Millisecond, false},
		{"Cheapo", 1990, 5 * time.Second, false},
		{"Flaky", 1500, 50 * time.Millisecond, true},
	}
	ctx, cancel := context.WithTimeout(
		context.Background(), 300*time.Millisecond)
	defer cancel()

	offers := make([]*Price, len(calls))
	var wg sync.WaitGroup
	for i, c := range calls {
		wg.Go(func() {
			p, err := vendor(ctx, c.name, c.cents,
				c.delay, c.fails)
			if err == nil {
				offers[i] = &p
			} // else: the fallback is no offer
		})
	}
	wg.Wait()

	var best *Price
	for _, p := range offers {
		if p != nil && (best == nil || p.Cents < best.Cents) {
			best = p
		}
	}
	fmt.Println("best:", best.Vendor)
}
```

```output
Cheapo gave up: context deadline exceeded
best: Rapidex
```

```notes
20 = "This is what makes the call stop: it watches the deadline itself."
43 = "Releases the timer even when everyone answers early."
52 = "Each goroutine writes only its own slot."
56 = "Returns around 300 ms: the slow call gave up."
```

# The signal that stops the call {track=js-ts}

- A race against a timer only stops the waiting: the slow call keeps running.
- `AbortSignal.timeout(ms)` gives a deadline that the call itself can watch.
- Each call has its own fallback, so one slow vendor does not take the response down.

## ideia.md

```md
# Cancelling is cooperative
- Nothing kills a promise from outside: the code doing the work has to listen.
- `fetch` and the timers of `node:timers/promises` take a `signal` option and stop on it.
- Your own loop has to check `signal.aborted` or call `signal.throwIfAborted()`.
- Fan-out ("call three services and join"): `Promise.all` rejects at the first failure, so catch inside each call.
```


```panel
kind = "table"
title = "What stops what"
header = ["Mechanism", "What it stops"]
rows = [
  ["`Promise.race` with a timer", "Only the waiting"],
  ["`signal` passed to the call", "The call, if it listens"],
  ["Server or database timeout", "The work on the other side"],
]
```


## incidente-cotacao.log

{{quiz:c5-incident-4}}

## quote.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

type Offer = { vendor: string; cents: number };

async function quote(vendor: string, cents: number, ms: number,
  signal: AbortSignal, fails = false): Promise<Offer> {
  // the signal reaches the wait itself, so the wait stops
  await sleep(ms, undefined, { signal });
  if (fails) throw new Error("503");
  return { vendor, cents };
}

async function guarded(vendor: string,
  call: (signal: AbortSignal) => Promise<Offer>) {
  try {
    return await call(AbortSignal.timeout(300));
  } catch (error) {
    console.log(vendor, "gave up:", (error as Error).name);
    return undefined; // fallback
  }
}

const offers = await Promise.all([
  guarded("Rapidex", (s) => quote("Rapidex", 2590, 80, s)),
  guarded("Cheapo", (s) => quote("Cheapo", 1990, 5000, s)),
  guarded("Flaky", (s) => quote("Flaky", 1500, 50, s, true)),
]);
const best = offers
  .filter((offer) => offer !== undefined)
  .toSorted((a, b) => a.cents - b.cents)[0];
console.log("best:", best?.vendor);

// a race only stops the waiting: the loser keeps going
const loser = sleep(200, "late").then((value) => {
  console.log("still ran:", value);
});
console.log("race:", await Promise.race([loser, sleep(50, "out")]));
```

```output
Flaky gave up: Error
Cheapo gave up: AbortError
best: Rapidex
race: out
still ran: late
```

```notes
8 = "The wait rejects with an `AbortError` as soon as the signal fires."
16 = "After 300 ms this signal fires and the wait gives up."
30 = "`toSorted` returns a new array, cheapest first."
```

# The deadline and the thread {track=kotlin}

- Fan-out goes on its own executor, with a deadline per call and overall, and `null` as the fallback.
- The deadline completes the future, but the thread stays stuck in the slow call.
- To free it, I cancel the task with `cancel(true)` and set the HTTP client's read timeout.

## ideia.md

```md
# The future's deadline is not the thread's
- `completeOnTimeout` gives the future its fallback; the task keeps running.
- `get` with a deadline throws `TimeoutException` at the waiter and leaves the task alone.
- `cancel(true)` requests an interrupt; `cancel(false)` does not interrupt a running task.
- The interrupt is a request: `sleep` notices it; other code can ask with `Thread.interrupted()`.
```

## incidente-cotacao.log

{{quiz:c5-incident-5}}

## quote.kt

```kotlin
import java.util.concurrent.*
import java.util.concurrent.atomic.AtomicInteger

data class Price(val who: String, val cents: Int)
typealias Supplier = () -> Price

val interrupted = AtomicInteger()

fun sim(q: String, c: Int, ms: Long,
    fails: Boolean): Supplier = {
    try {
        Thread.sleep(ms)
    } catch (e: InterruptedException) {
        interrupted.incrementAndGet()
        throw e
    }
    check(!fails) { "503" }
    Price(q, c)
}

fun call(io: ExecutorService, f: Supplier):
    CompletableFuture<Price?> {
    val r = CompletableFuture<Price?>()
    val task = io.submit {
        try {
            r.complete(f())
        } catch (e: Exception) {
            r.complete(null)
        }
    }
    r.completeOnTimeout(null, 300, TimeUnit.MILLISECONDS)
    r.whenComplete { _, _ -> task.cancel(true) }
    return r
}

fun best(io: ExecutorService,
    fs: List<Supplier>): Price? {
    val futures = fs.map { call(io, it) }
    CompletableFuture.allOf(*futures.toTypedArray())
        .completeOnTimeout(null, 2, TimeUnit.SECONDS)
        .join()
    return futures.mapNotNull { it.join() }
        .minByOrNull { it.cents }
}

fun main() {
    var before = 0L
    Executors.newFixedThreadPool(8).use { io ->
        val r = best(io, listOf(
            sim("Rapidex", 2590, 80, false),
            sim("Cheapo", 1990, 5_000, false),
            sim("Flaky", 1500, 50, true),
        ))
        println("best: ${r?.who}")
        while (interrupted.get() < 1) Thread.sleep(10)
        val n = interrupted.get()
        println("slow calls interrupted: $n")
        before = System.nanoTime()
    }
    val ms = (System.nanoTime() - before) / 1_000_000
    println("close() without waiting for the" +
        " slow one: ${ms < 1000}")
}
```

```output
best: Rapidex
slow calls interrupted: 1
close() without waiting for the slow one: true
```

```notes
31 = "Past 300 ms: the future turns empty."
32 = "Already done: nothing. Still running: interrupts."
42 = "Never throws: every future completed with a value."
48 = "Own bounded executor; `use` closes it and waits for the tasks."
```

# Going deeper: what the interviewer digs into

- In an LRU the read-write lock does not help, because get also writes; striping becomes an approximate LRU and Caffeine defers the ordering with buffers.
- Against a stampede, I store the load's future with computeIfAbsent: one trip to the database per key.
- With several instances, the bucket goes to Redis with a Lua script or to the gateway, otherwise the limit multiplies by the pods.

## lru-concorrente.md

```md
# Making the LRU thread-safe
- **Single lock**: correct, but serializes everything.
- **ReadWriteLock** does not help: `get` writes, so it is always a write lock.
- **Striping** (one LRU per hash slice) reduces contention, but only approximates the global LRU.
- **Caffeine** records the reads in a concurrent buffer and applies the order later, in a batch (W-TinyLFU, not pure LRU).
```

```notes
3 = "The LinkedHashMap documentation calls get in access order a structural modification."
```

```panel
kind = "table"
title = "Option vs Cost"
header = ["Option", "Cost"]
rows = [
  ["Single lock", "Simple; all threads wait"],
  ["Read-write lock", "No gain: get also writes"],
  ["Striping", "Less contention; approximate LRU per slice"],
  ["Caffeine", "More complex; it is what you use in production"],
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
    static final AtomicInteger trips = new AtomicInteger();
    static final ExecutorService io =
        Executors.newFixedThreadPool(4);
    static final Map<String, CompletableFuture<String>>
        inFlight = new ConcurrentHashMap<>();

    static String load(String id) { // slow database
        trips.incrementAndGet();
        try { Thread.sleep(100); }
        catch (InterruptedException e) { }
        return "customer-" + id;
    }

    static CompletableFuture<String> fetch(String id) {
        return inFlight.computeIfAbsent(id, k ->
            CompletableFuture.supplyAsync(
                () -> load(k), io));
    }

    static final CyclicBarrier checked =
        new CyclicBarrier(50);

    static CompletableFuture<String> naive(String id) {
        var f = inFlight.get(id); // checks...
        try { checked.await(); } // all check before any acts (forces the overlap)
        catch (Exception e) { throw new RuntimeException(e); }
        if (f == null) {
            f = CompletableFuture.supplyAsync(
                () -> load(id), io);
            inFlight.put(id, f); // ...and acts later
        }
        return f;
    }

    static int run(Function<String,
            CompletableFuture<String>> lookup)
            throws Exception {
        trips.set(0);
        inFlight.clear();
        var gate = new CountDownLatch(1);
        var ts = new ArrayList<Thread>();
        for (int i = 0; i < 50; i++)
            ts.add(Thread.ofPlatform().start(() -> {
                try { gate.await(); }
                catch (InterruptedException e) { }
                lookup.apply("42").join();
            }));
        gate.countDown();
        for (var t : ts) t.join();
        return trips.get();
    }

    public static void main(String[] a) throws Exception {
        System.out.println("requests: 50, database trips: "
            + run(SingleFlight::fetch));
        System.out.println("get-then-put, trips: "
            + (run(SingleFlight::naive) > 1
                ? "more than 1" : "1"));
        io.shutdown();
    }
}
```

```output
requests: 50, database trips: 1
get-then-put, trips: more than 1
```

```notes
21 = "Atomic per key: only the 1st thread creates the future."
52 = "They all wait for the same future: join returns the same value."
```

```panel
kind = "list"
title = "Rules of thumb"
items = [
  "Jitter: add a random value to the TTL to spread out the expirations.",
  "nanoTime can be negative: compare a - b > 0, never a > b.",
  "Little's law, L = λ × W: a queue of 1,000 with a consumer at 200 items/s makes the last one wait ~5 s.",
]
```

# Deeper: caches, stampedes and instances {track=python}

- In an LRU even `get` writes, so reads take the same lock; striping trades exact order for less contention.
- Against a stampede, the first caller stores a Future for the key and the others wait on it.
- With several processes or instances, a limit kept in memory is one limit per copy: it moves to Redis or the gateway.

## variants.md

```md
# Making the LRU thread-safe
- **One lock**: correct, and every thread queues on it.
- **Striping** (one LRU per hash slice) reduces contention, but only approximates the global order.
- **asyncio**: the same single-flight idea stores a `Task` per key in a dict.
```

```panel
kind = "list"
title = "Rule of thumb"
items = [
  "Little's law, L = λ × W: a queue of 1,000 items with a consumer at 200 items/s makes the last one wait about 5 s.",
]
```

## single_flight.py

```python
import threading
import time
from concurrent.futures import Future, ThreadPoolExecutor

trips = 0
lock = threading.Lock()
in_flight = {}  # key -> Future of the load


def load(key):  # slow database
    global trips
    trips += 1
    time.sleep(0.3)
    return f"customer-{key}"


def fetch(key):
    with lock:
        future = in_flight.get(key)
        leader = future is None
        if leader:
            future = in_flight[key] = Future()
    if leader:  # the load runs outside the lock
        try:
            future.set_result(load(key))
        except Exception as error:
            future.set_exception(error)
        finally:
            with lock:
                del in_flight[key]
    return future.result()


start = threading.Barrier(50)


def request(_):
    start.wait()
    return fetch("42")


with ThreadPoolExecutor(50) as pool:
    answers = set(pool.map(request, range(50)))
print("requests: 50, database trips:", trips)
print("answers:", answers)
```

```output
requests: 50, database trips: 1
answers: {'customer-42'}
```

```notes
19 = "Looking and registering happen under one lock."
21 = "Only the first caller loads; the others wait on the same Future."
38 = "All 50 threads ask at the same moment."
```

## incidente-replicas.log

{{quiz:c6-incident-2}}

# Deeper: caches, stampedes and instances {track=go}

- In an LRU even `Get` writes, so a `sync.RWMutex` does not help; sharding trades exact order for less contention.
- Against a stampede, the first caller registers the load for the key and the others wait on a channel.
- With several instances, a limit kept in memory is one limit per copy: it moves to Redis or the gateway.

## variants.md

```md
# Making the LRU thread-safe
- **One mutex**: correct, and every goroutine queues on it.
- **Sharding** (several smaller LRUs) reduces contention, but only approximates the global order.
- **Single flight**: one load per key in progress; closing a channel wakes everyone who waits on it.
- Little's law, L = λ × W: a queue of 1,000 items with a consumer at 200 items/s makes the last one wait about 5 s.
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

type call struct {
	done  chan struct{}
	value string
}

var (
	mu       sync.Mutex
	inFlight = map[string]*call{}
	trips    atomic.Int64
)

func load(key string) string { // slow database
	trips.Add(1)
	time.Sleep(300 * time.Millisecond)
	return "customer-" + key
}

func fetch(key string) string {
	mu.Lock()
	c, waiting := inFlight[key]
	if !waiting {
		c = &call{done: make(chan struct{})}
		inFlight[key] = c
	}
	mu.Unlock()
	if waiting {
		<-c.done
		return c.value
	}
	defer func() {
		mu.Lock()
		delete(inFlight, key)
		mu.Unlock()
		close(c.done)
	}()
	c.value = load(key)
	return c.value
}

func main() {
	start := make(chan struct{})
	answers := make([]string, 50)
	var wg sync.WaitGroup
	for i := range answers {
		wg.Go(func() {
			<-start
			answers[i] = fetch("42")
		})
	}
	close(start)
	wg.Wait()
	fmt.Println("requests: 50, database trips:", trips.Load())
	fmt.Println("first and last:", answers[0], answers[49])
}
```

```output
requests: 50, database trips: 1
first and last: customer-42 customer-42
```

```notes
29 = "Looking and registering happen under one lock."
36 = "A receive on a closed channel returns at once, for any number of waiters."
45 = "Only the first caller loads, outside the lock."
```

# Deeper: caches, stampedes and processes {track=js-ts}

- In one thread a `get` that only touches memory needs no lock; an await in the middle of it brings the race back.
- Against a stampede, I store the load's promise before any await, and later callers wait on it.
- With several processes or instances, a limit kept in memory is one limit per copy: it moves to Redis or the gateway.

## variants.md

```md
# Making the LRU safe
- **One thread**: a synchronous `get` or `put` runs whole. No lock.
- **Worker threads**: each has its own objects, so each has its own cache. To share one, a single thread owns it and answers messages.
- **Single flight**: the `Map` holds promises, and the entry is removed when the load ends.
- Little's law, L = λ × W: a queue of 1,000 items with a consumer at 200 items/s makes the last one wait about 5 s.
```


## incidente-replicas.log

{{quiz:c6-incident-4}}

## single_flight.ts

```typescript
import { setTimeout as sleep } from "node:timers/promises";

let trips = 0;
const inFlight = new Map<string, Promise<string>>();

async function load(id: string): Promise<string> { // slow database
  trips += 1;
  await sleep(100);
  return `customer-${id}`;
}

function fetchOnce(id: string): Promise<string> {
  let pending = inFlight.get(id);
  if (!pending) {
    // stored before anyone can run: no await above
    pending = load(id).finally(() => inFlight.delete(id));
    inFlight.set(id, pending);
  }
  return pending;
}

async function naive(id: string): Promise<string> {
  const pending = inFlight.get(id); // checks...
  await sleep(10); // a log call, say: the others check too
  if (pending) return pending;
  const fresh = load(id); // ...and acts later
  inFlight.set(id, fresh);
  return fresh;
}

async function run(lookup: (id: string) => Promise<string>) {
  trips = 0;
  inFlight.clear();
  await Promise.all(Array.from({ length: 50 }, () => lookup("42")));
  return trips;
}

console.log("requests: 50, database trips:", await run(fetchOnce));
console.log("check, await, store:", await run(naive));
```

```output
requests: 50, database trips: 1
check, await, store: 50
```

```notes
16 = "`finally` drops the entry on success and on failure alike."
24 = "While this call sleeps, the other 49 also find the map empty."
```

# Deeper: caches, stampedes and many instances {track=kotlin}

- In an LRU a read-write lock does not help, because get writes too; striping gives an approximate LRU.
- Against stampedes, I store the load's future with `computeIfAbsent`: one database hit per key.
- With several instances, the bucket goes to Redis or the gateway, or the limit multiplies by the pods.

## variants.md

```md
# Making the LRU thread-safe
- **Single lock**: correct, but it serializes everything.
- **Striping**: one LRU per hash slice, each with its share of capacity and its own lock.
- **Single-flight** keeps the in-flight future, and other requests wait for the same result.
- A failed future stays failed for whoever picks it up.
- **Jitter**: add a random amount to the TTL to spread the expirations.
```

## incidente-replicas.log

{{quiz:c6-incident-5}}

## single_flight.kt

```kotlin
import java.util.concurrent.*
import java.util.concurrent.atomic.AtomicInteger
import kotlin.concurrent.thread

val hits = AtomicInteger()
val io: ExecutorService = Executors.newFixedThreadPool(4)
val inFlight =
    ConcurrentHashMap<String, CompletableFuture<String>>()

fun load(id: String): String { // slow database
    hits.incrementAndGet()
    Thread.sleep(100)
    return "customer-$id"
}

fun start(id: String): CompletableFuture<String> =
    CompletableFuture.supplyAsync({ load(id) }, io)

fun fetch(id: String): CompletableFuture<String> =
    inFlight.computeIfAbsent(id) { start(it) }

val allChecked = CyclicBarrier(50)

fun naive(id: String): CompletableFuture<String> {
    val f = inFlight[id] // check...
    allChecked.await() // forces the overlap
    // ...then act
    return f ?: start(id).also { inFlight[id] = it }
}

fun run(
    lookup: (String) -> CompletableFuture<String>,
): Int {
    hits.set(0)
    inFlight.clear()
    val gate = CountDownLatch(1)
    val ts = List(50) {
        thread {
            gate.await()
            lookup("42").join()
        }
    }
    gate.countDown()
    ts.forEach { it.join() }
    return hits.get()
}

fun main() {
    val dbHits = run(::fetch)
    println("requests: 50, database hits: $dbHits")
    val n = run(::naive)
    println("get-then-put, hits: " +
        if (n > 1) "more than 1" else "1")
    io.shutdown()
}
```

```output
requests: 50, database hits: 1
get-then-put, hits: more than 1
```

```notes
20 = "Atomic per key: only the first thread creates the future."
40 = "All wait on the future and get the same value."
```
