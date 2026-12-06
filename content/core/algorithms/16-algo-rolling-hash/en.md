+++
title = "Rolling hash: Rabin-Karp and content-defined chunks"
npc = "Scribe Rolando"
hello = [
  "I look for phrases in scrolls a thousand meters long. I never reread every stretch.",
  "I carry a number for the window and only really read when it matches.",
]
after = "An equal number is a suspicion, not proof. Always check the scroll."

[techniques.rolling-window]
name = "Rolling window"
desc = "Updates the window hash in O(1): remove what left, multiply by the base, add what entered, with floorMod."

[techniques.check-collision]
name = "Check when the hash matches"
desc = "An equal hash doesn't prove equal text: confirm with regionMatches before recording the find."

[techniques.content-defined-chunking]
name = "Cut by content"
desc = "Cuts chunks where the rolling hash ends in zeros: inserting bytes at the start only changes the chunks near the insertion."
+++

# The polynomial hash Java already uses

- A polynomial hash reads the text as a number in base B. String.hashCode uses base 31, h = 31 * h + c, with int overflow, cached in the String.
- The formula is public, so collisions can be manufactured: "Aa" and "BB" give 2112, and so does any concatenation. That was HashDoS; since JDK 8, a crowded slot becomes a tree, O(log n).
- An equal hash is a suspicion, not proof. With 32 bits, a collision passes 50% chance around 77 thousand keys: hashCode is not an identity.

## ideia.md

```md
# The hash Java already uses
"472" = 4·100 + 7·10 + 2: a **polynomial hash** of base 10. Each character is a digit.
`String.hashCode` uses base 31: `h = 31 * h + c` per character, with `int` overflow.
The String caches it in the `hash` field: a String key in a HashMap is cheap.
The formula is public, so **collisions can be manufactured**: "Aa" and "BB" give 2112, and so does any concatenation.
That was **HashDoS** in 2011, a Denial of Service attack: form parameters built to share a slot.
Since the JDK (Java Development Kit) 8, a crowded HashMap slot becomes a **tree**: worst case O(log n), not O(n).
```

```notes
3 = "31 is odd and prime; the JVM (Java Virtual Machine) swaps `31 * h` for `(h << 5) - h`."
7 = "The tree works because String is Comparable: colliding keys can still be sorted."
```

```panel
kind = "table"
title = "The math of 2112"
caption = "Lowering the 1st character by 1 takes off 31; raising the 2nd by 31 gives it back."
header = ["String", "Math", "Hash"]
rows = [
  ["\"Aa\"", "65·31 + 97", "2112"],
  ["\"BB\"", "66·31 + 66", "2112"],
]
```

## JavaPolynomial.java

```java
import java.util.*;

public class JavaPolynomial {
    static int hashLikeJava(String s) {
        int h = 0;
        for (int i = 0; i < s.length(); i++)
            h = 31 * h + s.charAt(i);
        return h;
    }

    public static void main(String[] a) {
        System.out.println("Aa by hand: "
            + hashLikeJava("Aa")
            + ", hashCode: " + "Aa".hashCode());
        System.out.println("BB: " + "BB".hashCode());
        for (var s : List.of("AaAa", "AaBB",
                "BBAa", "BBBB"))
            System.out.println(s + ": " + s.hashCode());

        // 10 pieces, each Aa or BB: 2^10 strings
        var hashes = new HashSet<Integer>();
        for (int bits = 0; bits < 1 << 10; bits++) {
            var sb = new StringBuilder();
            for (int k = 0; k < 10; k++)
                sb.append((bits >> k & 1) == 0
                    ? "Aa" : "BB");
            hashes.add(sb.toString().hashCode());
        }
        System.out.println("1024 strings, "
            + hashes.size() + " hash");
    }
}
```

```output
Aa by hand: 2112, hashCode: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
```

```notes
22 = "It is the raw material of HashDoS: a thousand keys in the same slot."
```

## incidente-dedup.log

{{quiz:c1-incident-1}}

# Rabin-Karp: the rolling window

- Rolling the window costs three operations, O(1): remove the outgoing character times B^(m−1), multiply by B, add the incoming one, all modulo a prime M.
- When the hashes match, I confirm with regionMatches. Expected O(n + m); with many collisions, O(n·m).
- In Java: math in long, M below 2³¹, and Math.floorMod because % returns negatives.
- For a single pattern, I use String.indexOf. Rabin-Karp pays off with many patterns of the same length or to find repeated stretches.

## ideia.md

```md
# The rolling window
Looking for 728 in a strip of digits: instead of rereading the window at every position, I keep the **window number**.
Rolling costs three operations, **O(1)**: remove the outgoing × B^(m−1), multiply by B, add the incoming.
All **modulo a prime M**. In Java: math in `long`, M below 2³¹.
Hash matched? **Check** with `regionMatches`: it may be a collision.
Expected **O(n + m)**. With many collisions, it goes back to **O(n·m)**.
```

```notes
4 = "A prime spreads the values. Below 2³¹, two values smaller than M multiplied together fit in a long."
```

```panel
kind = "flow"
title = "Base 10, window 472 → 728"
caption = "Without rereading the window."
steps = [
  "472",
  "72",
  "720",
  "728",
]
```

```panel
kind = "table"
title = "When to use what"
caption = "Rabin-Karp: many patterns of the same length, or repeated stretches."
header = ["Case", "Use"]
rows = [
  ["one pattern", "`String.indexOf`: optimized, accelerated by the JVM, no collisions"],
  ["guaranteed worst case", "KMP (Knuth-Morris-Pratt)"],
  ["many patterns of varying lengths", "Aho-Corasick"],
]
```

## RabinKarp.java

```java
public class RabinKarp {
    static final long B = 31, M = 13; // small M

    public static void main(String[] a) {
        String txt = "abracadabra", pat = "abra";
        int m = pat.length();
        long bm = 1; // B^(m-1) mod M
        for (int i = 1; i < m; i++) bm = bm * B % M;
        long hp = 0, hw = 0;
        for (int i = 0; i < m; i++) {
            hp = (hp * B + pat.charAt(i)) % M;
            hw = (hw * B + txt.charAt(i)) % M;
        }
        for (int i = 0; ; i++) {
            if (hp == hw) {
                boolean ok = txt.regionMatches(
                    i, pat, 0, m);
                System.out.println("pos " + i + " "
                    + txt.substring(i, i + m) + ": "
                    + (ok ? "found" : "collision"));
            }
            if (i + m >= txt.length()) break;
            long out = txt.charAt(i) * bm % M;
            hw = Math.floorMod(hw - out, M);
            hw = (hw * B + txt.charAt(i + m)) % M;
        }
    }
}
```

```output
pos 0 abra: found
pos 1 brac: collision
pos 7 abra: found
```

```notes
7 = "B^(m−1) is computed once: it is the weight of the outgoing character."
15 = "With M = 13 there are plenty of collisions; with 1,000,000,007 almost never, but the check stays."
24 = "Java's `%` keeps the sign: hw − out can be negative. `floorMod` always returns 0 to M − 1."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Content chunks: two hashes, two roles

- With fixed-size chunks, inserting a few bytes at the start shifts every cut and nothing is reused.
- With content-defined cuts, a small window rolls and cuts where the last k bits of the hash are zero: chunks of ~2^k bytes, and the cuts return to the same places.
- The rolling hash only decides where to cut. What identifies the chunk is SHA-256: the file becomes a list of hashes and only a new chunk is uploaded.

## ideia.md

```md
# Cutting by content
A book in chunks of 10 pages: one new page at the start shifts every cut. Nothing is reused.
Cutting at the end of each chapter, only the 1st chunk changes.
**Content-defined chunking**: a window of ~48 bytes rolls and cuts where the last k bits of the hash are zero. Chunks of ~2^k bytes.
Each chunk is keyed by its **SHA-256** (Secure Hash Algorithm) in a **content-addressed store**.
The file becomes a list of hashes, and only a new chunk is uploaded.
restic and Borg deduplicate versions this way. rsync uses a rolling checksum to find what the destination already has.
```

```panel
kind = "table"
title = "Two hashes, two roles"
header = ["Role", "Hash", "Needs"]
rows = [
  ["decide where to cut", "rolling", "O(1) per byte"],
  ["identify the chunk", "SHA-256", "collision resistance"],
]
```

## Chunks.java

```java
import java.util.*;

public class Chunks {
    static final long B = 256, M = 1_000_000_007L;

    static List<String> byContent(String s,
            int w, int bits) {
        var chunks = new ArrayList<String>();
        long bw = 1; // B^(w-1) mod M
        for (int i = 1; i < w; i++) bw = bw * B % M;
        long mask = (1L << bits) - 1, h = 0;
        int start = 0;
        for (int i = 0; i < s.length(); i++) {
            if (i >= w) h = Math.floorMod(
                h - s.charAt(i - w) * bw % M, M);
            h = (h * B + s.charAt(i)) % M;
            if (i + 1 - start >= w
                    && (h & mask) == 0) {
                chunks.add(s.substring(start, i + 1));
                start = i + 1;
            }
        }
        if (start < s.length())
            chunks.add(s.substring(start));
        return chunks;
    }

    static List<String> fixed(String s, int size) {
        var c = new ArrayList<String>();
        for (int i = 0; i < s.length(); i += size)
            c.add(s.substring(i,
                Math.min(s.length(), i + size)));
        return c;
    }

    static String reuse(List<String> v1,
            List<String> v2) {
        var before = new HashSet<>(v1);
        long r = v2.stream()
            .filter(before::contains).count();
        return String.format(Locale.US,
            "%d of %d (%.1f%%)", r, v2.size(),
            100.0 * r / v2.size());
    }

    public static void main(String[] a) {
        String[] w = {"order", "customer",
            "payment", "status", "amount",
            "delivery", "note", "voucher", "transfer",
            "card"};
        var r = new Random(9);
        var doc = new StringBuilder();
        for (int i = 0; i < 4_000; i++)
            doc.append(w[r.nextInt(w.length)])
                .append(' ');
        String v1 = doc.toString();
        String v2 = "THE NEW HEADER " + v1;
        System.out.println("fixed 64:   " + reuse(
            fixed(v1, 64), fixed(v2, 64)));
        System.out.println("by content: " + reuse(
            byContent(v1, 16, 6),
            byContent(v2, 16, 6)));
    }
}
```

```output
fixed 64:   0 of 458 (0.0%)
by content: 357 of 358 (99.7%)
```

```notes
17 = "There is no full window since the last cut yet: no cut."
18 = "6 zero bits: a 1 in 64 chance at each position."
```

```panel
kind = "bars"
title = "Chunks reused in version 2"
caption = "Version 2 only gained 15 characters at the start."
unit = "%"
items = [
  { label = "fixed 64", value = 0.0, color = "erro", text = "0%" },
  { label = "by content", value = 99.7, color = "ok", text = "99.7%" },
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Deeper: what the interviewer digs into

- With a small alphabet, the window becomes an exact number: DNA at 2 bits per letter, rolling is a shift by 2, OR with the new letter and a 20-bit mask.
- If a repeated substring of length L exists, one exists for every smaller length: binary search on L with the rolling hash, O(n log n) expected.
- Checking guarantees correctness; randomizing guarantees time: a base drawn at startup and, if needed, two moduli.
- In content-defined cuts, the minimum avoids tiny chunks and the maximum avoids a giant chunk in a stretch of one repeated byte.

## ideia.md

```md
# What the interviewer digs into
**Small alphabet**: DNA (Deoxyribonucleic Acid) has 4 letters, A=00, C=01, G=10, T=11. 10 letters fit in 20 bits.
This is an **encoding**, not a hash: no collisions, so no need to check.
**Longest Duplicate Substring**: "is there a repeat of length L?" runs in O(n) expected with the rolling hash.
The answer is **monotonic**: binary search on L between 1 and n−1, **O(n log n)** expected.
An **adversary** who knows B and M makes every window collide: back to O(n·m).
Defense: a **random base** drawn at startup and, if needed, a **double hash** with two moduli.
```

```notes
5 = "If a repeat of length L exists, cut one character from both copies: they are still equal."
7 = "Treat as equal only what matches in both moduli."
```

```panel
kind = "table"
title = "Check vs randomize"
header = ["Defense", "Guarantees"]
rows = [
  ["check character by character", "the right answer"],
  ["random base", "the time"],
]
```

## Repeated10.java

```java
import java.util.*;

public class Repeated10 {
    static List<String> repeated10(String s) {
        int k = 10, mask = (1 << (2 * k)) - 1;
        Set<Integer> seen = new HashSet<>(),
            alreadyInAnswer = new HashSet<>();
        List<String> answer = new ArrayList<>();
        int window = 0;
        for (int i = 0; i < s.length(); i++) {
            int code = switch (s.charAt(i)) {
                case 'A' -> 0; case 'C' -> 1;
                case 'G' -> 2; default -> 3;
            };
            window = ((window << 2) | code)
                & mask;
            if (i >= k - 1 && !seen.add(window)
                    && alreadyInAnswer.add(window))
                answer.add(
                    s.substring(i - k + 1, i + 1));
        }
        return answer;
    }

    public static void main(String[] a) {
        System.out.println(repeated10(
            "AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"));
    }
}
```

```output
[AAAAACCCCC, CCCCCAAAAA]
```

```notes
15 = "Pushes the oldest letter out; the mask cuts off what went past 20 bits."
17 = "add returns false when it already existed: that is the repeat."
```

## incidente-backup.log

{{quiz:c4-incident-1}}
