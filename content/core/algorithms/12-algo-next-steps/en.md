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

## incidente-bloom.log

{{quiz:c5-incident-1}}
