+++
title = "Sorting: selection, quicksort and merge sort"
npc = "Archivist Ordália"
hello = [
  "Ten thousand grimoires pass through this floor, and every one leaves in order.",
  "I only compare two at a time. The secret is how I pick the pair.",
]
after = "Draw the pivot at random, apprentice. A shelf already in order shows no mercy."

[techniques.random-pivot]
name = "Random pivot"
desc = "Pick the quicksort pivot at random: with the first item, an already sorted list becomes the worst case, O(n²)."

[techniques.stable-sort]
name = "Stable sort"
desc = "With a stable sort, ties keep their previous order: sort by the secondary key, then by the primary one."

[techniques.external-merge-sort]
name = "External merge sort"
desc = "Data bigger than memory: sort chunks, write runs to disk and merge them with a min-heap."
+++

# Counting comparisons

- A computer sorts only by comparing two items and swapping them; counting comparisons measures the work.
- Selection always makes n(n-1)/2 comparisons, in order or not: double the list and the work grows 4 times.
- n log n is another scale: with 1,000 items, about 500 thousand comparisons against about 10 thousand.
- Comparing alone can't go below n log n in the worst case, because there are n! possible orders. Counting and radix sort escape by using the key's value.

## ideia.md

```md
# Counting comparisons
- The computer only **compares** two items and **swaps** them. Counting comparisons measures the work.
- **Selection**: find the smallest of what's left and put it in front. Repeat.
- That's about **n × n** looks: double the list and the work grows **4×**. It's O(n²).
- **n log n** is another scale. The log counts how many halvings fit: 1,000 → 500 → 250… ≈ 10.
- With 1,000 items: about 500 thousand comparisons against about 10 thousand.
```

```notes
3 = "With 6 cards it's always 5 + 4 + 3 + 2 + 1 = 15 comparisons."
5 = "Each comparison is yes or no and cuts at most half of the n! possible orders. So log₂(n!) ≈ n log n is the floor for comparing alone."
```

```panel
kind = "table"
title = "Comparisons, up close"
caption = "Counting sort is O(n + k) for integers in a small range, like ages 0 to 120: it counts how many of each value there are, without comparing."
header = ["n", "selection (n²/2)", "n log n"]
rows = [
  ["1,000", "~500 thousand", "~10 thousand"],
  ["2,000", "~2 million", "~22 thousand"],
  ["1,000,000", "~500 billion", "~20 million"],
]
```

## Selection.java

```java
public class Selection {
    static long comparisons;

    static void selection(int[] a) {
        for (int i = 0; i < a.length - 1; i++) {
            int smallest = i;
            for (int j = i + 1; j < a.length; j++) {
                comparisons++;
                if (a[j] < a[smallest]) smallest = j;
            }
            int t = a[i];
            a[i] = a[smallest];
            a[smallest] = t;
        }
    }

    static long count(int n) {
        int[] a = new int[n];
        for (int i = 0; i < n; i++) a[i] = i;
        comparisons = 0;
        selection(a); // list ALREADY in order
        return comparisons;
    }

    public static void main(String[] args) {
        long thousand = count(1000), twoK = count(2000);
        System.out.println("n = 1000: " + thousand);
        System.out.println("n = 2000: " + twoK);
        System.out.println("n doubled, work x"
            + Math.round((double) twoK / thousand));
    }
}
```

```output
n = 1000: 499500
n = 2000: 1999000
n doubled, work x4
```

```notes
7 = "Runs in full even if the list is already in order: selection doesn't notice."
```

# The pivot decides

- Quicksort: I pick a pivot, split the smaller from the bigger and repeat on each side until a group of 0 or 1 item is left.
- A pivot in the middle splits into halves: log n rounds of up to n comparisons, O(n log n).
- A pivot always at the edge, like the first one in an already sorted list, removes one item per round: ~n²/2 comparisons and a stack the size of the list.
- I draw the pivot at random so no common input hits the worst case; in production, I use Arrays.sort, not a hand-made quicksort.

## ideia.md

```md
# The pivot decides
- **Quicksort**: students by height. I pick a **pivot**; the shorter ones go left, the taller ones go right.
- I repeat in each group until 0 or 1 student is left: the **base case**.
- Pivot in the middle: 100 → 50 → 25 → 13 → 7 → 4 → 2 → 1. That's 7 rounds, ~700 comparisons: **O(n log n)**.
- Pivot = first in a line **already sorted**: nobody goes left. 100 rounds, ~5,000 comparisons: **O(n²)**.
- Each round is a call waiting on the **stack**: 100 rounds, a stack of 100.
```

```notes
5 = "Duplicates hurt too: those equal to the pivot fall on one side. Java's `Arrays.sort` takes its pivots from a sample of five and doesn't sink on a sorted list."
```

```panel
kind = "table"
title = "n = 100, list already sorted"
caption = "With a shuffled list, the two end up close."
header = ["Pivot", "Comparisons", "Max stack"]
rows = [
  ["first", "4,950", "100"],
  ["random", "659", "13"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## RandomPivot.java

```java
import java.util.Random;

public class RandomPivot {
    static long comparisons;
    static int maxStack;
    static Random random = new Random(42);

    static void quick(int[] a, int lo, int hi,
                      boolean randomize, int level) {
        maxStack = Math.max(maxStack, level);
        if (lo >= hi) return;
        if (randomize) swap(a, lo,
            lo + random.nextInt(hi - lo + 1));
        int pivot = a[lo], i = lo;
        for (int j = lo + 1; j <= hi; j++) {
            comparisons++;
            if (a[j] < pivot) swap(a, ++i, j);
        }
        swap(a, lo, i);
        quick(a, lo, i - 1, randomize, level + 1);
        quick(a, i + 1, hi, randomize, level + 1);
    }

    static void swap(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
    }

    static String run(boolean randomize) {
        int[] a = new int[100];
        for (int i = 0; i < 100; i++) a[i] = i;
        comparisons = 0;
        maxStack = 0;
        quick(a, 0, 99, randomize, 1); // ALREADY sorted
        return comparisons + " comparisons, stack "
            + maxStack;
    }

    public static void main(String[] args) {
        System.out.println("100 items already in order");
        System.out.println("pivot = first: "
            + run(false));
        System.out.println("random pivot:  "
            + run(true));
    }
}
```

```output
100 items already in order
pivot = first: 4950 comparisons, stack 100
random pivot:  659 comparisons, stack 13
```

```notes
10 = "Each call inside another adds a level. With the bad pivot, 100 calls are waiting at the same time."
12 = "Moves the drawn one to the start; the rest of the code doesn't change."
```

## incidente-pilha.log

{{quiz:c2-incident-1}}

# Merging and the fixed cost

- Merge sort: I split in half until 1 item is left and join two sorted halves by always taking the smaller of the two tops.
- There are log n levels of merging, each going through n items: O(n log n) on any input, with an extra desk the size of the list.
- On a tie, I take from the left, and the sort stays stable.
- With the same Big O, the cost of each step decides: quicksort doesn't copy and usually wins; merge sort wins on guarantees, stability, linked lists and data outside memory.

## ideia.md

```md
# Merging and the fixed cost
- **Merge sort**: a pile of exams. I split it in half until each pile has 1 exam.
- **Merge**: I look at the top of two sorted piles and always take the smaller one.
- There are **log n** levels of merging, each going through n items: **O(n log n) always**.
- It needs an **extra desk** the size of the list: O(n) of memory.
- On a tie, I take from the left: the sort is **stable**.
- Same Big O? The **fixed cost** of each step decides. Quicksort doesn't copy to the desk and reads neighbors: it usually wins.
```

```notes
7 = "Two people read the same list; one waits 1 s before each name. Same number of steps, different times."
```

```panel
kind = "table"
title = "The 4 axes the interviewer wants"
caption = "Insertion is almost O(n) on an almost sorted list: that's why it lives inside professional sorts."
header = ["", "Average", "Worst case", "Extra memory", "Stable"]
rows = [
  ["random quicksort", "n log n", "n², almost impossible", "just the stack", "no"],
  ["merge sort", "n log n", "n log n", "O(n)", "yes"],
  ["selection", "n²", "n²", "none", "no"],
  ["insertion", "n²", "n²", "none", "yes"],
]
```

## MergeSort.java

```java
import java.util.*;

public class MergeSort {
    static long writes;

    static void mergeSort(int[] a, int[] desk,
                          int lo, int hi) {
        if (hi <= lo) return; // 1 item
        int mid = (lo + hi) / 2;
        mergeSort(a, desk, lo, mid);
        mergeSort(a, desk, mid + 1, hi);
        merge(a, desk, lo, mid, hi);
    }

    static void merge(int[] a, int[] desk,
                      int lo, int mid, int hi) {
        for (int k = lo; k <= hi; k++) {
            desk[k] = a[k]; // copy to the desk
            writes++;
        }
        int i = lo, j = mid + 1;
        for (int k = lo; k <= hi; k++) {
            writes++;
            if (i > mid) a[k] = desk[j++];
            else if (j > hi) a[k] = desk[i++];
            else if (desk[j] < desk[i])
                a[k] = desk[j++];
            else a[k] = desk[i++]; // tie: left
        }
    }

    static Random random = new Random(42);

    static void quick(int[] a, int lo, int hi) {
        if (lo >= hi) return;
        swap(a, lo,
            lo + random.nextInt(hi - lo + 1));
        int pivot = a[lo], i = lo;
        for (int j = lo + 1; j <= hi; j++)
            if (a[j] < pivot) swap(a, ++i, j);
        swap(a, lo, i);
        quick(a, lo, i - 1);
        quick(a, i + 1, hi);
    }

    static void swap(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
        writes += 2;
    }

    public static void main(String[] args) {
        int[] eight = {38, 27, 43, 3, 9, 82, 10, 3};
        mergeSort(eight, new int[8], 0, 7);
        System.out.println(Arrays.toString(eight));

        int[] m = new int[2000];
        for (int i = 0; i < m.length; i++) m[i] = i;
        var r = new Random(7);
        for (int i = m.length - 1; i > 0; i--)
            swap(m, i, r.nextInt(i + 1));
        int[] q = m.clone();

        writes = 0;
        mergeSort(m, new int[m.length], 0, 1999);
        System.out.println("merge sort: " + writes
            + " writes");
        writes = 0;
        quick(q, 0, 1999);
        System.out.println("quicksort:  " + writes
            + " writes");
    }
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 writes
quicksort:  28672 writes
```

```notes
18 = "Each level copies n items to the desk and back: this is where the fixed cost lives."
28 = "This is what makes merge sort stable: on a tie, the left one, which came first, goes out first."
```

```panel
kind = "bars"
title = "Writes on the same shuffled list of 2,000"
caption = "A swap counts as 2 writes. Merge sort copies each item out and back on each of the ~11 levels, on any input."
items = [
  { label = "merge sort", value = 43904.0, color = "erro", text = "43,904" },
  { label = "random quicksort", value = 28672.0, color = "ok", text = "28,672" },
]
```

# Sorting in the Java backend

- Arrays.sort(int[]) uses dual-pivot quicksort, unstable. It doesn't matter: equal ints can't be told apart.
- List.sort, Collections.sort and Arrays.sort(Object[]) use TimSort: a stable merge sort.
- With a stable sort, I sort by the secondary key, then by the primary, or use thenComparing.
- ORDER BY without a unique tiebreaker: pagination repeats or skips items. I put the id last.
- A sort bigger than work_mem goes to disk; with LIMIT, PostgreSQL uses a top-N heapsort.

## ideia.md

```md
# Two algorithms in the same Arrays.sort
- **Primitives** (`int[]`, `long[]`): dual-pivot quicksort. Fast, in place, **unstable**.
- **Objects**: **TimSort**, a **stable** merge sort, close to O(n) on an almost sorted list.
- **Stable**: emails by sender, then by date. On the same day, still by sender.
- Two passes: **secondary** key first, **primary** after.
```

```notes
2 = "It doesn't matter: nobody can tell whether two 7s swapped places."
```

```panel
kind = "table"
title = "Which sort runs"
header = ["Call", "Algorithm", "Stable?"]
rows = [
  ["`Arrays.sort(int[])`", "dual-pivot quicksort", "no"],
  ["`Arrays.sort(Object[])`", "TimSort", "yes"],
  ["`List.sort`, `Collections.sort`", "TimSort", "yes"],
]
```

## Orders.java

```java
import java.util.*;

public class Orders {
    record Order(String customer, int day) {}

    public static void main(String[] args) {
        var orders = new ArrayList<>(List.of(
            new Order("Bia", 12),
            new Order("Ana", 9),
            new Order("Bia", 3),
            new Order("Ana", 15),
            new Order("Caio", 1)));

        orders.sort(Comparator
            .comparing(Order::customer)
            .thenComparingInt(Order::day));

        for (var o : orders)
            System.out.println(o.customer()
                + " day " + o.day());
    }
}
```

```output
Ana day 9
Ana day 15
Bia day 3
Bia day 12
Caio day 1
```

```notes
14 = "`List.sort` is TimSort: stable."
16 = "An explicit tiebreaker, not relying on stability. In the database, ORDER BY with no tiebreaker returns ties in any order, varying between queries."
```

## incidente-paginacao.log

{{quiz:c4-incident-1}}

## incidente-explain.log

{{quiz:c4-incident-2}}

# Going deeper: what the interviewer digs into

- Real sorts pick the pivot from a sample, like the median of three; introsort switches to heapsort when the stack goes past a limit proportional to log n.
- A fixed, known pivot rule is attack leverage: whoever controls the input builds the quadratic case and burns CPU.
- 100 GB with 8 GB of memory: I sort chunks, write runs and merge k runs with a min-heap, O(N log k) of CPU, but disk dominates.
- Across several machines, each one sorts its part, the data is redistributed by key range and each one merges its own: that's the shuffle of MapReduce and Spark.

## pivos.md

```md
# How real sorts pick the pivot
- **Median of three**: look at the first, the middle and the last and use the middle one. On a sorted list, it gives the exact middle.
- Random draws and medians guarantee nothing: bad luck or a crafted input still go deep.
- **Introsort**: a quicksort that watches the stack. Past a limit proportional to log n, it switches to **heapsort** for that part.
- `Arrays.sort` for primitives picks two pivots among five samples and also falls back to heapsort.
- A fixed, known pivot is leverage: the attacker builds the quadratic input and burns **CPU** (Central Processing Unit). It's a denial of service.
- Quicksort wins through **cache locality**.
- Merge sort wins on **linked lists** and on data that doesn't fit in memory.
```

```notes
4 = "Heapsort builds a heap and takes out one item at a time: always O(n log n), but with a higher fixed cost than quicksort."
7 = "The processor fetches memory in blocks; whoever reads neighbors uses the whole block."
8 = "With no numbered positions, you can't jump to the middle or swap by index. Merging is just relinking pointers."
```

## MergeK.java

```java
import java.util.*;

public class MergeK {
    record Head(int value, int run) {}

    public static void main(String[] args) {
        int[][] runs = {         // already on disk
            {3, 17, 40}, {1, 8, 22, 50},
            {5, 9}, {2, 30, 31}};
        int[] next = new int[runs.length];
        var heap = new PriorityQueue<Head>(
            Comparator.comparingInt(Head::value));
        for (int c = 0; c < runs.length; c++) {
            heap.offer(new Head(runs[c][0], c));
            next[c] = 1;
        }

        var out = new ArrayList<Integer>();
        while (!heap.isEmpty()) {
            Head h = heap.poll();
            out.add(h.value());
            int c = h.run();
            if (next[c] < runs[c].length)
                heap.offer(new Head(
                    runs[c][next[c]++], c));
        }
        System.out.println(out);
        System.out.println(out.size()
            + " items went through a heap of "
            + runs.length);
    }
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 items went through a heap of 4
```

```notes
11 = "The heap holds only k items: each pass costs log k, not log N."
20 = "Takes the smallest; below, puts back the next one from the same run."
```

```panel
kind = "list"
title = "Sorting 100 GB with 8 GB of memory"
items = [
  "Phase 1: read chunks that fit, sort and write each one. That's a **run**.",
  "Phase 2: merge the k runs with a min-heap: O(N log k) of CPU.",
  "Disk dominates: everything is read and written again.",
  "A buffer for each run: one pass. Too many runs: several, each rereading everything.",
  "Several machines: each one sorts its part, redistributes by key range and merges its own range.",
]
```
