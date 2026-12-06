+++
title = "Probabilistic stream structures"
npc = "Seer Bruma"
hello = [
  "I don't count every grain that falls in the tower's hourglass. There are billions.",
  "I estimate. And I know exactly which way and by how much I can be wrong.",
]
after = "If the exact fits in memory, use the exact. The mist is only for what doesn't fit."

[techniques.count-min]
name = "Count-Min Sketch"
desc = "Counts frequencies with d rows of w counters and keeps the smallest: it errs only upward, with fixed memory."

[techniques.bloom-filter]
name = "Bloom filter"
desc = "Answers \"seen it?\" with a few bits per item: the \"no\" is certain, the \"yes\" is a maybe and goes to the database to confirm."

[techniques.hyperloglog]
name = "HyperLogLog"
desc = "Estimates how many distinct with about 12 KB; to join days, merge the registers by the maximum instead of adding counts."
+++

# Counting with fixed memory: Count-Min Sketch

- Count-Min Sketch: d rows of w counters, one hash function per row. Adding puts +1 in one cell of each row; estimating takes the smallest of the d.
- Collisions only add, so it errs only upward, never downward.
- w = ⌈e/ε⌉ sets the size of the error (ε·N); d = ⌈ln(1/δ)⌉, the chance of exceeding it. ε = 0.1% and δ = 1% give 5 × 2,719 counters, about 100 KB, for a thousand or a billion keys.
- The error is absolute: invisible on heavy items, it can double the rare ones. Use it to find the heavy, not to measure the light.

## ideia.md

```md
# How many times did this show up? No keys stored
- A table of **d rows × w columns** of counters, one hash function per row.
- **Add**: +1 in the item's cell in each row. **Estimate**: the smallest of the d cells.
- Like ballot boxes with shared drawers: some hold intruders; the smallest is the most honest.
- A collision only adds: it errs **upward, never downward**.
- **w = ⌈e/ε⌉** and **d = ⌈ln(1/δ)⌉**: it exceeds ε·N (N = total events) with chance at most δ.
```

```notes
6 = "e ≈ 2.718; ln(1/0.01) ≈ 4.6, so 5 rows."
```

```panel
kind = "table"
title = "What each dimension does"
caption = "On the page: 5 × 2,719 = 13,595 counters against 47,496 keys of an exact map."
header = ["Dimension", "Effect"]
rows = [
  ["w (columns)", "size of the error: ε·N"],
  ["d (rows)", "chance δ of exceeding it"],
  ["memory", "w × d counters"],
]
```

## CountMin.java

```java
import java.util.*;

public class CountMin {
    static final int D = 3, W = 8; // 3 x 8
    static final int[] SEED = {11, 23, 47};
    static final long[][] t = new long[D][W];

    static int pos(int l, String k) {
        int h = (k.hashCode() ^ SEED[l]) * 0x9E3779B1;
        return Math.floorMod(h ^ (h >>> 15), W);
    }
    static void add(String k) {
        for (int l = 0; l < D; l++) t[l][pos(l, k)]++;
    }
    static long estimate(String k) {
        long m = Long.MAX_VALUE;
        for (int l = 0; l < D; l++)
            m = Math.min(m, t[l][pos(l, k)]);
        return m;
    }

    public static void main(String[] a) {
        String stream = "get get post get put get post"
            + " del get patch get post head opt";
        var actual = new TreeMap<String, Integer>();
        for (String k : stream.split(" ")) {
            add(k);
            actual.merge(k, 1, Integer::sum);
        }
        actual.forEach((k, v) -> System.out.printf(
            "%-6s actual %d  estimated %d%n",
            k, v, estimate(k)));
    }
}
```

```output
del    actual 1  estimated 1
get    actual 6  estimated 6
head   actual 1  estimated 4
opt    actual 1  estimated 2
patch  actual 1  estimated 1
post   actual 3  estimated 4
put    actual 1  estimated 1
```

```notes
4 = "8 columns is little on purpose: that way the collisions show up."
18 = "Every cell holds the actual count plus intruders. The smallest has the fewest."
30 = "head: actual 1, estimated 4. The rare one suffers most."
```

```panel
kind = "bars"
title = "Error on the page (1 million hits)"
caption = "The same absolute error, about 100 extra. Opposite weights."
unit = "%"
items = [
  { label = "route-0", value = 0.1, color = "ok", text = "87,342 → 87,445 (+0.1%)" },
  { label = "route-1000", value = 98.0, color = "erro", text = "103 → 204 (+98%)" },
]
```

## incidente-ratelimit.log

{{quiz:c1-incident-1}}

# The most frequent in an endless stream

- With a finite list, the top-k is exact: the HashMap counts and a min-heap of size k keeps the k largest, in O(n log k).
- In an endless stream the HashMap grows without limit: I bound time with windows and space with Space-Saving, or with Count-Min and a heap.
- Space-Saving: k counters. A new item with no free slot removes the smallest (m) and enters with m + 1, noting m as the error. count − error ≤ actual ≤ count.
- Every item above N/k is on the board. To show a top 10, I use hundreds of counters.
- Local top-ks don't add up: the route that is 11th on every machine can be 1st overall. I merge the whole summaries and take the top only at the end.

## ideia.md

```md
# Top-k: from exact to stream
- **Finite list**: a HashMap counts, a min-heap of size k keeps the k largest. O(n log k).
- **Endless stream**: the HashMap grows without limit. A window bounds the time; **Space-Saving** bounds the space.
- It is a board with k spots: whoever is on it gets a tally mark on each request.
- New and no free spot: the one with the smallest count m leaves, and the new one enters with **m + 1**, error noted as m.
- **Guarantee**: every item above N/k is on the board. Below that, the long tail misleads.
```

```notes
2 = "With several machines, a central node joins the summaries. The top cut counts only at the end: whoever is 11th everywhere vanishes from the local lists."
5 = "Inheriting m + 1 is pessimistic on purpose: a heavy item that arrives late doesn't get stuck behind the old ones."
```

```panel
kind = "bars"
title = "Top 10 right out of 1 million hits (page)"
caption = "With 20, passing items inherited counts and rose to the top."
items = [
  { label = "20 counters", value = 5.0, color = "erro", text = "5 of 10 · N/k = 50,000" },
  { label = "200 counters", value = 10.0, color = "ok", text = "10 of 10 · N/k = 5,000" },
]
```

## SpaceSaving.java

```java
import java.util.*;

public class SpaceSaving {
    static final int K = 3; // spots on the board
    // item -> {count, error}
    static Map<String, long[]> c = new HashMap<>();

    static void add(String x) {
        long[] v = c.get(x);
        if (v != null) { v[0]++; return; }
        if (c.size() < K) {
            c.put(x, new long[]{1, 0});
            return;
        }
        String smallest = null;
        long min = Long.MAX_VALUE;
        for (var e : c.entrySet())
            if (e.getValue()[0] < min) {
                min = e.getValue()[0];
                smallest = e.getKey();
            }
        c.remove(smallest);
        c.put(x, new long[]{min + 1, min});
    }

    public static void main(String[] a) {
        String stream = "coffee bread coffee juice coffee bread"
            + " coffee juice coffee bread coffee"
            + " cake pie tea";
        var actual = new HashMap<String, Integer>();
        for (String x : stream.split(" ")) {
            add(x);
            actual.merge(x, 1, Integer::sum);
        }
        c.forEach((x, v) -> System.out.printf(
            "%-6s %d (error ≤ %d) · actual %d%n",
            x, v[0], v[1], actual.get(x)));
    }
}
```

```output
tea    4 (error ≤ 3) · actual 1
coffee 6 (error ≤ 0) · actual 6
pie    4 (error ≤ 3) · actual 1
```

```notes
23 = "pie entered with 4 and error 3: the actual count lies between 4 − 3 = 1 and 4."
```

```panel
kind = "list"
title = "Who has the guarantee"
items = [
  "N = 14 and k = 3: N/k ≈ 4.7.",
  "`coffee` (6) is above 4.7: guaranteed, and exact.",
  "`bread` (3) is not above it: it left, and passing items took the board.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# A fair sample without knowing the size

- Reservoir sampling (algorithm R): I keep the first k; the i-th item, counting from 1, enters with chance k/i in place of a randomly drawn one.
- At the end, each item is in the sample with exact chance k/n, without knowing n, in one pass and with O(k) memory.
- Proof: it enters with k/i, survives each following item j with (j−1)/j, and the product gives k/n.
- Used for samples of logs, traces and rows for analysis. A sample counts nothing: it doesn't replace a summary.

## ideia.md

```md
# 10 photos from a trip with no end date
- Keep the first k. At photo i, roll a die with i faces: if it shows 1 to k, the photo replaces the one at that position.
- The i-th item enters with chance **k/i**: at the start almost all, at the end it's rare.
- At the end, each one has chance **k/n**, without knowing n. One pass, **O(k)** memory.
- Used for: samples of logs, traces and rows for analysis.
```

```panel
kind = "flow"
title = "The proof"
steps = [
  "enters: k/i",
  "survives i+1: i/(i+1)",
  "... n: (n−1)/n",
  "product: k/n",
]
```

## Reservoir.java

```java
import java.util.*;

public class Reservoir {
    // k uniform items from a stream of n items
    static int[] reservoir(int n, int k,
                           Random r) {
        int[] res = new int[k];
        for (int i = 0; i < n; i++) {
            if (i < k) res[i] = i;
            else {
                int j = r.nextInt(i + 1);
                if (j < k) res[j] = i;
            }
        }
        return res;
    }

    public static void main(String[] a) {
        var r = new Random(2026);
        long[] times = new long[100];
        for (int i = 0; i < 200_000; i++)
            for (int x : reservoir(100, 10, r))
                times[x]++;
        System.out.println("expected: 20000 each");
        System.out.println("min: " + Arrays
            .stream(times).min().getAsLong());
        System.out.println("max: " + Arrays
            .stream(times).max().getAsLong());
        System.out.println("1st item: " + times[0]
            + " · last: " + times[99]);
    }
}
```

```output
expected: 20000 each
min: 19652
max: 20297
1st item: 19893 · last: 20032
```

```notes
11 = "i starts at 0: drawing among i + 1 positions is the same as k/i counting from 1."
29 = "The 1st and the last have the same chance: that is what \"uniform\" means."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Which structure, and whether the exact fits

- I choose by the question: "seen it?" is Bloom; "how many distinct?", HyperLogLog; "how many times?", Count-Min; "which are the most frequent?", Space-Saving; "a sample", reservoir.
- Bloom filter: the "no" is certain; the "yes" is a maybe and goes to the database. A standard filter can't remove: I rebuild it from the database.
- HyperLogLog: about 12 KB per key in Redis, error of ~0.8%. I join days by the maximum of each register (PFMERGE), never by adding counts.
- I decide by the math: if the exact fits (2 million counters are tens of MB), I use the exact, which has no error to explain.

## ideia.md

```md
# Choose by the question, decide by the math
- The question picks the structure (table alongside).
- **Bloom**: the "no" is certain; the "yes" is a maybe, and goes to the database to confirm.
- **HyperLogLog**: ~12 KB per key, any volume. Merges by the maximum of each register.
- The memory math decides: a probabilistic structure is for when the exact **doesn't fit**.
```

```notes
3 = "~10 bits per item for a 1% false positive. Clearing a bit would erase other names, so rebuild."
4 = "In Redis: PFADD, PFCOUNT, PFMERGE."
```

```panel
kind = "table"
title = "Choose by the question"
header = ["Question", "Structure", "Memory", "How it errs"]
rows = [
  ["\"Seen it?\"", "Bloom", "~10 bits per item", "false positive; never false negative"],
  ["\"How many times?\"", "Count-Min", "d × w counters", "only upward, up to ε·N"],
  ["\"The most frequent?\"", "Space-Saving", "k counters", "inflates; above N/k is guaranteed"],
  ["\"How many distinct?\"", "HyperLogLog", "~12 KB", "~0.8%, in both directions"],
  ["\"A sample\"", "reservoir", "k items", "it's a sample, not a summary"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-repasse.txt

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- Top 10 URLs at 1 million events/s: per window, Space-Saving with hundreds of counters or Count-Min with a heap; one summary per node, merged at the center; error ~N/k, checked in batch, offline.
- Merging: Count-Min adds cell by cell (same d, w and seeds), Space-Saving adds counts and errors, HyperLogLog takes the maximum, Bloom does a bitwise OR.
- If an item's count − error is above the 11th's count, it is guaranteed in the top 10; the rest is uncertain. The empirical check is the exact count of one window, offline.
- Caffeine's W-TinyLFU decides who enters the cache with a 4-bit Count-Min, halved from time to time. Redis Stack ships CMS, TOPK and BF ready-made.

## Merge.java

```java
import java.util.*;

public class Merge {
    static final int D = 3, W = 8;

    static class CountMin {
        final long[][] t = new long[D][W];
        final int[] seed = new int[D];
        CountMin(long seedValue) {
            var r = new Random(seedValue);
            for (int l = 0; l < D; l++)
                seed[l] = r.nextInt() | 1;
        }
        int pos(int l, String k) {
            int h = k.hashCode() * seed[l];
            h ^= h >>> 16; h *= 0x45d9f3b;
            return Math.floorMod(h ^ (h >>> 16), W);
        }
        void add(String k) {
            for (int l = 0; l < D; l++)
                t[l][pos(l, k)]++;
        }
        long estimate(String k) {
            long m = Long.MAX_VALUE;
            for (int l = 0; l < D; l++)
                m = Math.min(m, t[l][pos(l, k)]);
            return m;
        }
        void merge(CountMin o) {
            for (int l = 0; l < D; l++)
                for (int c = 0; c < W; c++)
                    t[l][c] += o.t[l][c];
        }
    }

    public static void main(String[] a) {
        String[] stream = ("home search home pay"
            + " home login search home cart"
            + " home search pay home help")
            .split(" ");
        var single = new CountMin(1);
        var m1 = new CountMin(1); // machine 1
        var m2 = new CountMin(1); // machine 2
        var m2x = new CountMin(2); // another seed
        for (int i = 0; i < stream.length; i++) {
            single.add(stream[i]);
            if (i % 2 == 0) m1.add(stream[i]);
            else {
                m2.add(stream[i]);
                m2x.add(stream[i]);
            }
        }
        var same = new CountMin(1);
        same.merge(m1); same.merge(m2);
        var skewed = new CountMin(1);
        skewed.merge(m1); skewed.merge(m2x);
        System.out.println(
            "route  single same other");
        for (String k : List.of("home", "search",
                "pay", "help"))
            System.out.printf("%-6s %5d %6d %6d%n", k,
                single.estimate(k), same.estimate(k),
                skewed.estimate(k));
    }
}
```

```output
route  single same other
home       6      6      6
search     3      3      2
pay        2      2      0
help       1      1      0
```

```notes
32 = "It only holds with the same d, the same w and the same hash functions."
44 = "Seed 2, other hash functions: the sum joins cells that don't correspond, and pay drops from 2 to 0."
```

```panel
kind = "table"
title = "How each summary merges"
header = ["Structure", "How it merges", "Requires"]
rows = [
  ["Count-Min", "adds cell by cell", "same d, w and hash functions"],
  ["Space-Saving", "combines counters and errors", "final error is the sum of the errors"],
  ["HyperLogLog", "maximum per register", "same precision"],
  ["Bloom", "bitwise OR", "same size and hash functions"],
  ["local top-ks", "doesn't merge", "loses the median item everywhere"],
]
```

## incidente-validar.log

{{quiz:c5-incident-1}}

## producao.md

```md
# In production
- **Caffeine**: W-TinyLFU (LFU: Least Frequently Used) decides who enters the cache with a Count-Min of 4-bit counters.
- From time to time, it halves all the counters.
- **Redis Stack**: `CMS.INCRBY` (CMS: Count-Min Sketch), `TOPK.ADD` and `BF.ADD` (BF: Bloom filter), ready-made.
- **Rate limiting** per window: the Count-Min points out candidates for blocking.
- **Tail sampling** on traces: a cousin of sampling, which prioritizes the slow ones and those with errors.
```

```notes
3 = "Halving gives weight to the recent: what was popular yesterday doesn't hold the spot today."
```
