+++
title = "Practical coding in Java"
npc = "Referee Valquíria"
hello = [
  "Here on the tatami, landing the strike is not enough. I watch your stance.",
  "Tests, edge cases and two threads at once: that is what I blow the whistle on.",
]
after = "A right strike with your guard down scores no point. Protect the invariant."

[techniques.await-in-while]
name = "await inside the while"
desc = "Check the condition again on waking: another thread may have got there first, and a spurious wakeup is allowed."

[techniques.injectable-clock]
name = "Clock injected in the constructor"
desc = "Time comes in as a function (a LongSupplier in Java); the test advances a fake clock and checks the exact behavior, without depending on the real clock."

[techniques.cancel-on-timeout]
name = "Timeout that cancels the task"
desc = "A deadline on a thread's result does not stop the work: give the blocking call its own timeout. In Java, also keep the Future and call cancel(true)."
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
caption = "Deeper theory: Algorithms (CAS loop, LongAdder cells) and JVM (Atomic increment, Volatile flag)."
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

# Waiting without burning CPU: the blocking queue

- One lock and two conditions: whoever puts waits on notFull, whoever takes waits on notEmpty, and await releases the lock while it sleeps.
- The condition goes in a while, because waking up does not guarantee the condition: another thread may get there first, and spurious wakeups exist.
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
