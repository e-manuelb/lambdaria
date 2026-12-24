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
desc = "Updates the window hash in O(1): remove what left, multiply by the base, add what entered, keeping the remainder non-negative."

[techniques.check-collision]
name = "Check when the hash matches"
desc = "An equal hash doesn't prove equal text: compare the characters before recording the find."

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

# The hash Rust gives you {track=rust}

- Rust has no String.hashCode: Hash feeds bytes to a Hasher, and the default one has a random seed and an unspecified algorithm.
- By hand, h = 31 * h + c needs wrapping_mul: a plain * panics in a debug build.
- A known formula lets anyone manufacture collisions; an equal hash is a suspicion, not proof.

## ideia.md

```md
# The hash Rust gives you
"472" = 4·100 + 7·10 + 2: a **polynomial hash** of base 10. Each character is a digit.
Rust has no `String::hashCode`. A type that implements `Hash` feeds its bytes to a `Hasher`. As a key it needs `#[derive(PartialEq, Eq, Hash)]`.
The default one is **seeded at random**, and its algorithm is **unspecified**: never store its number.
By hand, base 31: `h.wrapping_mul(31).wrapping_add(c)`. A plain `*` **panics** on overflow in a debug build.
A public formula means **collisions can be manufactured**: "Aa" and "BB" give 2112.
That was **HashDoS** in 2011. A secret seed makes the slot unpredictable.
```

```notes
3 = "`derive(Hash)` hashes the fields in order; `Eq` says equality is total, which an `f64` is not."
7 = "Today `HashMap` uses SipHash with a random key; the documentation warns that this may change."
```

## polynomial_hash.rs

```rust
use std::collections::HashSet;
use std::hash::{BuildHasher, RandomState};

fn hash_like_java(s: &str) -> u32 {
    let mut h: u32 = 0;
    for c in s.chars() {
        h = h.wrapping_mul(31).wrapping_add(c as u32);
    }
    h
}

fn main() {
    println!("Aa by hand: {}", hash_like_java("Aa"));
    println!("BB: {}", hash_like_java("BB"));
    for s in ["AaAa", "AaBB", "BBAa", "BBBB"] {
        println!("{s}: {}", hash_like_java(s));
    }

    // 10 pieces, each Aa or BB: 2^10 strings
    let mut hashes = HashSet::new();
    for bits in 0..1u32 << 10 {
        let mut s = String::new();
        for k in 0..10 {
            s.push_str(if bits >> k & 1 == 0 { "Aa" } else { "BB" });
        }
        hashes.insert(hash_like_java(&s));
    }
    println!("1024 strings, {} hash", hashes.len());

    // the std hasher is seeded at random for each map
    let (a, b) = (RandomState::new(), RandomState::new());
    println!("same seed, Aa vs BB: {}", a.hash_one("Aa") == a.hash_one("BB"));
    println!("two seeds, same Aa: {}", a.hash_one("Aa") == b.hash_one("Aa"));
}
```

```output
Aa by hand: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
same seed, Aa vs BB: false
two seeds, same Aa: false
```

```notes
7 = "`wrapping_mul` wraps around like Java's `int`; a plain `*` here would panic in a debug build."
33 = "Another seed, another number: an attacker can't predict the slot."
```

## incidente-dedup.log

{{quiz:c1-incident-2}}

# The hash Python gives you {track=python}

- hash() of a str is randomized per process: each run draws its own seed, so the number is not one to store or to share.
- By hand, h = 31 * h + c: a Python int never overflows, so without a mask or a modulus it only grows, and each step gets slower.
- A known formula lets anyone manufacture collisions; an equal hash is a suspicion, not proof.

## ideia.md

```md
# The hash Python gives you
"472" = 4·100 + 7·10 + 2: a **polynomial hash** of base 10. Each character is a digit.
`hash("Aa")` is **randomized**: the seed changes with each process. `PYTHONHASHSEED` pins it.
A dict or set key needs `__hash__` and `__eq__` that agree. A `list` has no hash.
By hand, base 31: `(31 * h + ord(c)) & 0xFFFFFFFF` keeps 32 bits. Without the mask, the `int` **grows without limit**.
A public formula means **collisions can be manufactured**: "Aa" and "BB" give 2112.
That was **HashDoS** in 2011. A secret seed makes the slot unpredictable.
```

```notes
3 = "For `str` and `bytes`, CPython uses SipHash keyed by that seed. A small non-negative `int` hashes to its own value, with no seed."
5 = "Arithmetic on a huge `int` costs time in proportion to its size."
```

## polynomial_hash.py

```python
import os
import subprocess
import sys


def hash_by_hand(s):
    h = 0
    for c in s:
        h = (31 * h + ord(c)) & 0xFFFFFFFF
    return h


print("Aa by hand:", hash_by_hand("Aa"))
print("BB:", hash_by_hand("BB"))
for s in ["AaAa", "AaBB", "BBAa", "BBBB"]:
    print(f"{s}: {hash_by_hand(s)}")

# 10 pieces, each Aa or BB: 2^10 strings
texts = [""]
for _ in range(10):
    texts = [t + p for t in texts for p in ("Aa", "BB")]
hashes = {hash_by_hand(t) for t in texts}
print(f"{len(texts)} strings, {len(hashes)} hash")

# no mask: the int never wraps, it just grows
h = 0
for c in "abracadabra" * 100:
    h = 31 * h + ord(c)
print("bits without a mask:", h.bit_length())


# the built-in hash() of a str, in other processes
def builtin_hash(seed):
    env = {**os.environ, "PYTHONHASHSEED": seed}
    code = "print(hash('Aa'))"
    cmd = [sys.executable, "-c", code]
    return subprocess.check_output(cmd, env=env)


print("same seed:", builtin_hash("1") == builtin_hash("1"))
print("other seed:", builtin_hash("1") == builtin_hash("2"))
```

```output
Aa by hand: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
bits without a mask: 5452
same seed: True
other seed: False
```

```notes
9 = "The mask keeps the low 32 bits, as an overflow would in a fixed-width integer."
28 = "An `int` of thousands of bits: every new step multiplies the whole thing."
41 = "Another seed, another number: an attacker can't predict the slot."
```

## incidente-dedup.log

{{quiz:c1-incident-3}}

# The hash Go gives you {track=go}

- Go strings have no hashCode: a map hashes its keys with a random seed, and hash/maphash is seeded too.
- By hand, h = 31*h + c in an unsigned integer: past the limit it wraps around, with no panic.
- A known formula lets anyone manufacture collisions; an equal hash is a suspicion, not proof.

## ideia.md

```md
# The hash Go gives you
"472" = 4·100 + 7·10 + 2: a **polynomial hash** of base 10. Each character is a digit.
Go has no `hashCode` on strings. A `map` hashes keys with a **random seed** and never shows the number.
`hash/maphash` gives you one, also **seeded**: another seed, another number.
By hand, base 31: `h = 31*h + uint32(s[i])`. Unsigned arithmetic **wraps around**: no error.
A public formula means **collisions can be manufactured**: "Aa" and "BB" give 2112.
That was **HashDoS** in 2011. A secret seed makes the slot unpredictable.
```

```notes
3 = "A struct whose fields are all comparable is a map key as it is: there is no method to write."
5 = "Wrapping is for values computed at run time: a constant that overflows does not compile."
```

## polynomial_hash.go

```go
package main

import (
	"fmt"
	"hash/maphash"
	"math"
)

func hashBase31(s string) uint32 {
	var h uint32
	for i := range len(s) {
		h = 31*h + uint32(s[i])
	}
	return h
}

func main() {
	fmt.Println("Aa by hand:", hashBase31("Aa"))
	fmt.Println("BB:", hashBase31("BB"))
	for _, s := range []string{"AaAa", "AaBB", "BBAa", "BBBB"} {
		fmt.Printf("%s: %d\n", s, hashBase31(s))
	}

	// 10 pieces, each Aa or BB: 2^10 strings
	hashes := map[uint32]bool{}
	for bits := range 1 << 10 {
		s := ""
		for k := range 10 {
			s += []string{"Aa", "BB"}[bits>>k&1]
		}
		hashes[hashBase31(s)] = true
	}
	fmt.Println("1024 strings,", len(hashes), "hash")

	// an unsigned integer wraps around, with no error
	top := uint64(math.MaxUint64)
	fmt.Println("top + 1:", top+1)

	// hash/maphash: the number depends on a random seed
	a, b := maphash.MakeSeed(), maphash.MakeSeed()
	fmt.Println("same seed, Aa vs BB:",
		maphash.String(a, "Aa") == maphash.String(a, "BB"))
	fmt.Println("two seeds, same Aa:",
		maphash.String(a, "Aa") == maphash.String(b, "Aa"))
}
```

```output
Aa by hand: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
top + 1: 0
same seed, Aa vs BB: false
two seeds, same Aa: false
```

```notes
12 = "A `uint32` keeps the low 32 bits: the same bits as an overflowed 32-bit sum."
37 = "The largest `uint64` plus one is 0: arithmetic modulo 2⁶⁴, defined by the language."
44 = "Another seed, another number: an attacker can't predict the slot."
```

## incidente-dedup.log

{{quiz:c1-incident-4}}

# The hash JavaScript gives you {track=js-ts}

- JavaScript strings have no hashCode: Map and Set match them by content and never show a hash.
- By hand, h = 31 * h + c in a number needs | 0: past 2⁵³, a number silently drops low digits.
- A known formula lets anyone manufacture collisions; an equal hash is a suspicion, not proof.

## ideia.md

```md
# The hash JavaScript gives you
"472" = 4·100 + 7·10 + 2: a **polynomial hash** of base 10. Each character is a digit.
A JavaScript string has no `hashCode`. `Map` and `Set` match strings by content and never show a hash.
By hand, base 31: `(31 * h + s.charCodeAt(i)) | 0` keeps 32 bits, as Java's `int` does.
Without `| 0`, the `number` passes **2⁵³** and **drops low digits**, with no error.
A public formula means **collisions can be manufactured**: "Aa" and "BB" give 2112.
That was **HashDoS** in 2011. To store a digest, use `createHash` (**SHA-256**).
```

```notes
4 = "`| 0` cuts to a signed 32-bit integer."
```

## polynomial_hash.ts

```typescript
import { createHash } from "node:crypto";

function hashLikeJava(s: string): number {
  let h = 0;
  for (let i = 0; i < s.length; i++) {
    h = (31 * h + s.charCodeAt(i)) | 0;
  }
  return h;
}

console.log("Aa by hand:", hashLikeJava("Aa"));
console.log("BB:", hashLikeJava("BB"));
for (const s of ["AaAa", "AaBB", "BBAa", "BBBB"]) {
  console.log(`${s}: ${hashLikeJava(s)}`);
}

// 10 pieces, each Aa or BB: 2^10 strings
let texts = [""];
for (let k = 0; k < 10; k++) {
  texts = texts.flatMap((t) => [t + "Aa", t + "BB"]);
}
const hashes = new Set(texts.map((t) => hashLikeJava(t)));
console.log(`${texts.length} strings, ${hashes.size} hash`);

// past 2^53, a number no longer holds every integer
console.log("2**53 + 1:", 2 ** 53 + 1);

// SHA-256 has no seed: every process gets the same digest
const digest = createHash("sha256").update("Aa").digest("hex");
console.log("SHA-256 of Aa:", digest.slice(0, 16));
```

```output
Aa by hand: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
2**53 + 1: 9007199254740992
SHA-256 of Aa: 81acaafba961bb83
```

```notes
6 = "Each step wraps to 32 bits."
26 = "The exact answer ends in 993."
29 = "No seed: same digest in every process."
```

## incidente-dedup.log

{{quiz:c1-incident-5}}

# The hash Kotlin takes from Java {track=kotlin}

- On the JVM, a Kotlin String is Java's String: hashCode() is the base-31 polynomial, in an Int that wraps with no error.
- By hand, h = 31 * h + c.code: a Char only enters the math through its code.
- A known formula lets anyone manufacture collisions; an equal hash is a suspicion, not proof.

## ideia.md

```md
# The hash Kotlin takes from Java
"472" = 4·100 + 7·10 + 2: a **polynomial hash** of base 10. Each character is a digit.
On the **JVM** (Java Virtual Machine), a Kotlin `String` is Java's: `hashCode()` uses base 31.
By hand: `fold(0) { h, c -> 31 * h + c.code }`, one step per character.
Past 2³¹, the `Int` **wraps with no error**, and the result may be negative.
A public formula means **collisions can be manufactured**: "Aa" and "BB" give 2112.
That was **HashDoS** in 2011. To identify content, use `MessageDigest` (**SHA-256**, Secure Hash Algorithm).
```

```notes
4 = "`fold` carries the hash from one character to the next; `c.code` is the number of the `Char`."
```

## polynomial_hash.kt

```kotlin
import java.security.MessageDigest

fun hashByHand(s: String): Int =
    s.fold(0) { h, c -> 31 * h + c.code }

fun main() {
    println("Aa by hand: ${hashByHand("Aa")}")
    println("BB: ${"BB".hashCode()}")
    for (s in listOf("AaAa", "AaBB", "BBAa", "BBBB")) {
        println("$s: ${s.hashCode()}")
    }

    // 10 pieces, each Aa or BB: 2^10 strings
    var texts = listOf("")
    repeat(10) {
        texts = texts.flatMap { listOf(it + "Aa", it + "BB") }
    }
    val hashes = texts.map { it.hashCode() }.toSet()
    println("${texts.size} strings, ${hashes.size} hash")

    // past 2^31 - 1, an Int wraps around
    var big = Int.MAX_VALUE
    big += 1
    println("MAX_VALUE + 1: $big")

    val digest = MessageDigest.getInstance("SHA-256")
        .digest("Aa".toByteArray())
    println("SHA-256: ${digest.size} bytes, hashCode: ${Int.SIZE_BYTES}")
}
```

```output
Aa by hand: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
MAX_VALUE + 1: -2147483648
SHA-256: 32 bytes, hashCode: 4
```

```notes
4 = "31 times the previous value, plus the character."
23 = "No exception: the value jumps to the most negative `Int`."
```

## incidente-dedup.log

{{quiz:c1-incident-6}}

# Rabin-Karp: the rolling window

- Rolling the window costs three operations, O(1): remove the outgoing character times B^(m−1), multiply by B, add the incoming one, all modulo a prime M.
- When the hashes match, I compare the characters. Expected O(n + m); with many collisions, O(n·m).
- M below 2³¹ keeps the products within 64-bit integers, and the remainder after subtracting must never stay negative.
- For a single pattern, I use the standard library's search. Rabin-Karp pays off with many patterns of the same length or to find repeated stretches.

## ideia.md

```md
# The rolling window
Looking for 728 in a strip of digits: instead of rereading the window at every position, I keep the **window number**.
Rolling costs three operations, **O(1)**: remove the outgoing × B^(m−1), multiply by B, add the incoming.
All **modulo a prime M** below 2³¹, so products fit in 64-bit integers.
Hash matched? **Check** the characters: it may be a collision.
Expected **O(n + m)**. With many collisions, it goes back to **O(n·m)**.
```

```notes
4 = "A prime spreads the values. Below 2³¹, two values smaller than M multiplied together fit in a 64-bit integer."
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
  ["one pattern", "standard search (`indexOf`, `find`): optimized, no collisions"],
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
2 = "The math is in `long`: with M below 2³¹, the products do not overflow."
7 = "B^(m−1) is computed once: it is the weight of the outgoing character."
15 = "With M = 13 there are plenty of collisions; with 1,000,000,007 almost never, but the check stays."
16 = "`regionMatches` compares in place, without creating a substring."
24 = "Java's `%` keeps the sign: hw − out can be negative. `floorMod` always returns 0 to M − 1."
```

```rust name=rabin_karp.rs
fn main() {
    const B: u64 = 31;
    const M: u64 = 13; // small M
    let txt = "abracadabra".as_bytes();
    let pat = "abra".as_bytes();
    let m = pat.len();
    let mut bm = 1; // B^(m-1) mod M
    for _ in 1..m {
        bm = bm * B % M;
    }
    let (mut hp, mut hw) = (0, 0);
    for i in 0..m {
        hp = (hp * B + pat[i] as u64) % M;
        hw = (hw * B + txt[i] as u64) % M;
    }
    for i in 0.. {
        if hp == hw {
            let window = &txt[i..i + m];
            let ok = window == pat;
            println!(
                "pos {i} {}: {}",
                String::from_utf8_lossy(window),
                if ok { "found" } else { "collision" }
            );
        }
        if i + m >= txt.len() {
            break;
        }
        let out = txt[i] as u64 * bm % M;
        hw = (hw + M - out) % M;
        hw = (hw * B + txt[i + m] as u64) % M;
    }
}
```

```output
pos 0 abra: found
pos 1 brac: collision
pos 7 abra: found
```

```notes
3 = "With M = 13 there are plenty of collisions; with 1,000,000,007 almost never, but the check stays."
7 = "B^(m−1) is computed once: it is the weight of the outgoing character."
30 = "A `u64` has no negatives: `hw - out` would panic in a debug build. Adding `M` first keeps the result between 0 and M − 1."
```

```python name=rabin_karp.py
B, M = 31, 13  # small M

txt, pat = "abracadabra", "abra"
m = len(pat)
bm = pow(B, m - 1, M)  # B^(m-1) mod M
hp = hw = 0
for i in range(m):
    hp = (hp * B + ord(pat[i])) % M
    hw = (hw * B + ord(txt[i])) % M

for i in range(len(txt) - m + 1):
    if hp == hw:
        window = txt[i:i + m]
        ok = window == pat
        verdict = "found" if ok else "collision"
        print(f"pos {i} {window}: {verdict}")
    if i + m < len(txt):
        out = ord(txt[i]) * bm
        hw = ((hw - out) * B + ord(txt[i + m])) % M
```

```output
pos 0 abra: found
pos 1 brac: collision
pos 7 abra: found
```

```notes
5 = "`pow(B, m - 1, M)` takes the remainder along the way, so the number stays small."
19 = "Python's `%` with a positive `M` never gives a negative: no correction after the subtraction."
```

```go name=rabin_karp.go
package main

import "fmt"

func main() {
	const B, M uint64 = 31, 13 // small M
	txt, pat := "abracadabra", "abra"
	m := len(pat)
	bm := uint64(1) // B^(m-1) mod M
	for range m - 1 {
		bm = bm * B % M
	}
	var hp, hw uint64
	for i := range m {
		hp = (hp*B + uint64(pat[i])) % M
		hw = (hw*B + uint64(txt[i])) % M
	}
	for i := 0; ; i++ {
		if hp == hw {
			window := txt[i : i+m]
			verdict := "collision"
			if window == pat {
				verdict = "found"
			}
			fmt.Printf("pos %d %s: %s\n", i, window, verdict)
		}
		if i+m >= len(txt) {
			break
		}
		out := uint64(txt[i]) * bm % M
		hw = (hw + M - out) % M
		hw = (hw*B + uint64(txt[i+m])) % M
	}
}
```

```output
pos 0 abra: found
pos 1 brac: collision
pos 7 abra: found
```

```notes
6 = "With M = 13 there are plenty of collisions; with 1,000,000,007 almost never, but the check stays."
9 = "B^(m−1) is computed once: it is the weight of the outgoing character."
31 = "The outgoing character comes off here: the window loses it without rehashing the rest."
```

```typescript name=rabin_karp.ts
const B = 31, M = 13; // small M
const txt = "abracadabra", pat = "abra";
const m = pat.length;
let bm = 1; // B^(m-1) mod M
for (let i = 1; i < m; i++) bm = (bm * B) % M;

let hp = 0, hw = 0;
for (let i = 0; i < m; i++) {
  hp = (hp * B + pat.charCodeAt(i)) % M;
  hw = (hw * B + txt.charCodeAt(i)) % M;
}

for (let i = 0; ; i++) {
  if (hp === hw) {
    const window = txt.slice(i, i + m);
    const verdict = window === pat ? "found" : "collision";
    console.log(`pos ${i} ${window}: ${verdict}`);
  }
  if (i + m >= txt.length) break;
  const out = (txt.charCodeAt(i) * bm) % M;
  hw = (hw - out + M) % M;
  hw = (hw * B + txt.charCodeAt(i + m)) % M;
}
```

```output
pos 0 abra: found
pos 1 brac: collision
pos 7 abra: found
```

```notes
1 = "A small M forces collisions."
4 = "Weight of the outgoing character."
21 = "`%` keeps the sign: add `M` first."
22 = "A `number` is exact to 2⁵³: one factor here is just B."
```

```kotlin name=rabin_karp.kt
const val B = 31L
const val M = 13L // small M

fun main() {
    val txt = "abracadabra"
    val pat = "abra"
    val m = pat.length
    var bm = 1L // B^(m-1) mod M
    repeat(m - 1) { bm = bm * B % M }
    var hp = 0L
    var hw = 0L
    for (i in 0 until m) {
        hp = (hp * B + pat[i].code) % M
        hw = (hw * B + txt[i].code) % M
    }
    for (i in 0..txt.length - m) {
        if (hp == hw) {
            val window = txt.substring(i, i + m)
            val verdict = if (window == pat) "found" else "collision"
            println("pos $i $window: $verdict")
        }
        if (i + m < txt.length) {
            val out = txt[i].code * bm % M
            hw = (hw - out).mod(M)
            hw = (hw * B + txt[i + m].code) % M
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
2 = "A small M forces collisions."
9 = "Weight of the outgoing character, computed once."
19 = "Equal hashes only raise a suspicion: the text is checked before it counts."
24 = "`%` keeps the sign, so `mod` brings the result back to 0 to M − 1."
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

```rust name=chunks.rs
use std::collections::HashSet;

const B: u64 = 256;
const M: u64 = 1_000_000_007;

fn by_content(s: &[u8], w: usize, bits: u32) -> Vec<&[u8]> {
    let mut chunks = Vec::new();
    let mut bw = 1; // B^(w-1) mod M
    for _ in 1..w {
        bw = bw * B % M;
    }
    let mask = (1u64 << bits) - 1;
    let (mut h, mut start) = (0u64, 0);
    for i in 0..s.len() {
        if i >= w {
            h = (h + M - s[i - w] as u64 * bw % M) % M;
        }
        h = (h * B + s[i] as u64) % M;
        if i + 1 - start >= w
            && h & mask == 0
        {
            chunks.push(&s[start..=i]);
            start = i + 1;
        }
    }
    if start < s.len() {
        chunks.push(&s[start..]);
    }
    chunks
}

fn reuse(v1: &[&[u8]], v2: &[&[u8]]) -> String {
    let before: HashSet<_> = v1.iter().collect();
    let r = v2.iter().filter(|c| before.contains(c)).count();
    let pct = 100.0 * r as f64 / v2.len() as f64;
    format!("{r} of {} ({pct:.1}%)", v2.len())
}

fn main() {
    let w = ["order", "customer", "payment", "status", "amount",
        "delivery", "note", "voucher", "transfer", "card"];
    let mut state: u64 = 9;
    let mut doc = String::new();
    for _ in 0..3_500 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        doc.push_str(w[(state >> 33) as usize % w.len()]);
        doc.push(' ');
    }
    let v1 = doc.as_bytes();
    let v2_text = format!("THE NEW HEADER {doc}");
    let v2 = v2_text.as_bytes();
    let f1: Vec<&[u8]> = v1.chunks(64).collect();
    let f2: Vec<&[u8]> = v2.chunks(64).collect();
    println!("fixed 64:   {}", reuse(&f1, &f2));
    println!("by content: {}", reuse(&by_content(v1, 16, 6), &by_content(v2, 16, 6)));
}
```

```output
fixed 64:   0 of 398 (0.0%)
by content: 306 of 307 (99.7%)
```

```notes
19 = "There is no full window since the last cut yet: no cut."
20 = "6 zero bits: a 1 in 64 chance at each position."
46 = "The `std` has no random numbers: a small LCG with `wrapping_mul` gives the same text on every run."
```

```python name=chunks.py
import random

B, M = 256, 1_000_000_007


def by_content(s, w, bits):
    chunks = []
    bw = pow(B, w - 1, M)  # B^(w-1) mod M
    mask = (1 << bits) - 1
    h = start = 0
    for i, c in enumerate(s):
        if i >= w:
            h -= ord(s[i - w]) * bw
        h = (h * B + ord(c)) % M
        if i + 1 - start >= w and h & mask == 0:
            chunks.append(s[start:i + 1])
            start = i + 1
    if start < len(s):
        chunks.append(s[start:])
    return chunks


def fixed(s, size):
    return [s[i:i + size] for i in range(0, len(s), size)]


def reuse(v1, v2):
    before = set(v1)
    r = sum(chunk in before for chunk in v2)
    pct = f"{r / len(v2):.1%}"
    return f"{r} of {len(v2)} ({pct})"


words = ["order", "customer", "payment", "status", "amount",
         "delivery", "note", "voucher", "transfer", "card"]
rng = random.Random(9)
v1 = "".join(rng.choice(words) + " " for _ in range(4_000))
v2 = "THE NEW HEADER " + v1
print("fixed 64:  ", reuse(fixed(v1, 64), fixed(v2, 64)))
print("by content:", reuse(by_content(v1, 16, 6),
                           by_content(v2, 16, 6)))
```

```output
fixed 64:   0 of 458 (0.0%)
by content: 394 of 395 (99.7%)
```

```notes
15 = "There is no full window since the last cut yet: no cut."
36 = "A `Random` with a fixed seed gives the same text on every run."
```

```go name=chunks.go
package main

import (
	"fmt"
	"math/rand/v2"
	"strings"
)

const B, M uint64 = 256, 1_000_000_007

func byContent(s string, w, bits int) []string {
	var chunks []string
	bw := uint64(1) // B^(w-1) mod M
	for range w - 1 {
		bw = bw * B % M
	}
	mask := uint64(1)<<bits - 1
	var h uint64
	start := 0
	for i := range len(s) {
		if i >= w {
			h = (h + M - uint64(s[i-w])*bw%M) % M
		}
		h = (h*B + uint64(s[i])) % M
		if i+1-start >= w &&
			h&mask == 0 {
			chunks = append(chunks, s[start:i+1])
			start = i + 1
		}
	}
	if start < len(s) {
		chunks = append(chunks, s[start:])
	}
	return chunks
}

func fixed(s string, size int) []string {
	var c []string
	for i := 0; i < len(s); i += size {
		c = append(c, s[i:min(len(s), i+size)])
	}
	return c
}

func reuse(v1, v2 []string) string {
	before := map[string]bool{}
	for _, c := range v1 {
		before[c] = true
	}
	r := 0
	for _, c := range v2 {
		if before[c] {
			r++
		}
	}
	pct := 100 * float64(r) / float64(len(v2))
	return fmt.Sprintf("%d of %d (%.1f%%)", r, len(v2), pct)
}

func main() {
	words := []string{"order", "customer", "payment", "status", "amount",
		"delivery", "note", "voucher", "transfer", "card"}
	rng := rand.New(rand.NewPCG(9, 9))
	var doc strings.Builder
	for range 3_500 {
		doc.WriteString(words[rng.IntN(len(words))])
		doc.WriteByte(' ')
	}
	v1 := doc.String()
	v2 := "THE NEW HEADER " + v1
	fmt.Println("fixed 64:  ", reuse(fixed(v1, 64), fixed(v2, 64)))
	fmt.Println("by content:", reuse(
		byContent(v1, 16, 6), byContent(v2, 16, 6)))
}
```

```output
fixed 64:   0 of 402 (0.0%)
by content: 313 of 314 (99.7%)
```

```notes
25 = "There is no full window since the last cut yet: no cut."
26 = "6 zero bits: a 1 in 64 chance at each position."
63 = "A `PCG` with a fixed seed gives the same text on every run."
```


```typescript name=chunks.ts
const B = 256, M = 1_000_000_007;

function byContent(s: string, w: number, bits: number): string[] {
  const chunks: string[] = [];
  let bw = 1; // B^(w-1) mod M
  for (let i = 1; i < w; i++) bw = (bw * B) % M;
  const mask = (1 << bits) - 1;
  let h = 0, start = 0;
  for (let i = 0; i < s.length; i++) {
    if (i >= w) {
      h = (h - ((s.charCodeAt(i - w) * bw) % M) + M) % M;
    }
    h = (h * B + s.charCodeAt(i)) % M;
    if (i + 1 - start >= w && (h & mask) === 0) {
      chunks.push(s.slice(start, i + 1));
      start = i + 1;
    }
  }
  if (start < s.length) chunks.push(s.slice(start));
  return chunks;
}

function fixed(s: string, size: number): string[] {
  const chunks: string[] = [];
  for (let i = 0; i < s.length; i += size) {
    chunks.push(s.slice(i, i + size));
  }
  return chunks;
}

function reuse(v1: string[], v2: string[]): string {
  const before = new Set(v1);
  const r = v2.filter((c) => before.has(c)).length;
  const pct = ((100 * r) / v2.length).toFixed(1);
  return `${r} of ${v2.length} (${pct}%)`;
}

const words = ["order", "customer", "payment", "status", "amount",
  "delivery", "note", "voucher", "transfer", "card"];
let seed = 21; // Park-Miller: same text on every run
let v1 = "";
for (let i = 0; i < 4_000; i++) {
  seed = (seed * 48_271) % 2_147_483_647;
  v1 += words[seed % words.length] + " ";
}
const v2 = "THE NEW HEADER " + v1;
console.log("fixed 64:  ", reuse(fixed(v1, 64), fixed(v2, 64)));
console.log("by content:",
  reuse(byContent(v1, 16, 6), byContent(v2, 16, 6)));
```

```output
fixed 64:   0 of 453 (0.0%)
by content: 347 of 348 (99.7%)
```

```notes
14 = "No cut before `w` bytes since the last one; then 6 zero bits are a 1 in 64 chance."
40 = "`Math.random` takes no seed, so a small generator gives the same text on every run."
```

```kotlin name=chunks.kt
import java.util.Locale
import java.util.Random

const val B = 256L
const val M = 1_000_000_007L

fun byContent(s: String, w: Int, bits: Int): List<String> {
    val chunks = mutableListOf<String>()
    var bw = 1L // B^(w-1) mod M
    repeat(w - 1) { bw = bw * B % M }
    val mask = (1L shl bits) - 1
    var h = 0L
    var start = 0
    for (i in s.indices) {
        if (i >= w) h = (h - s[i - w].code * bw % M).mod(M)
        h = (h * B + s[i].code) % M
        if (i + 1 - start >= w && (h and mask) == 0L) {
            chunks.add(s.substring(start, i + 1))
            start = i + 1
        }
    }
    if (start < s.length) chunks.add(s.substring(start))
    return chunks
}

fun reuse(v1: List<String>, v2: List<String>): String {
    val before = v1.toHashSet()
    val r = v2.count { it in before }
    val pct = "%.1f".format(Locale.US, 100.0 * r / v2.size)
    return "$r of ${v2.size} ($pct%)"
}

fun main() {
    val words = listOf("order", "customer",
        "payment", "status", "amount", "delivery", "note",
        "voucher", "transfer", "card")
    val rng = Random(9)
    val doc = StringBuilder()
    repeat(4_000) { doc.append(words[rng.nextInt(words.size)]).append(' ') }
    val v1 = doc.toString()
    val v2 = "THE NEW HEADER " + v1
    println("fixed 64:   " + reuse(v1.chunked(64), v2.chunked(64)))
    println("by content: " + reuse(byContent(v1, 16, 6), byContent(v2, 16, 6)))
}
```

```output
fixed 64:   0 of 458 (0.0%)
by content: 357 of 358 (99.7%)
```

```notes
17 = "A full window since the last cut and 6 zero bits (1 in 64): cut."
34 = "`java.util.Random` with a fixed seed gives the same text on every run."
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

```rust name=repeated10.rs
use std::collections::HashSet;

fn repeated10(s: &str) -> Vec<&str> {
    let k = 10;
    let mask: u32 = (1 << (2 * k)) - 1;
    let mut seen = HashSet::new();
    let mut already_in_answer = HashSet::new();
    let mut answer = Vec::new();
    let mut window: u32 = 0;
    for (i, b) in s.bytes().enumerate() {
        let code = match b {
            b'A' => 0,
            b'C' => 1,
            b'G' => 2,
            _ => 3,
        };
        window = ((window << 2) | code)
            & mask;
        if i >= k - 1 && !seen.insert(window)
            && already_in_answer.insert(window)
        {
            answer.push(&s[i + 1 - k..=i]);
        }
    }
    answer
}

fn main() {
    println!("{:?}", repeated10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"));
}
```

```output
["AAAAACCCCC", "CCCCCAAAAA"]
```

```notes
17 = "Pushes the oldest letter out; the mask cuts off what went past 20 bits."
19 = "`insert` returns false when the value was already there: that is the repeat."
```

```python name=repeated10.py
CODES = {"A": 0, "C": 1, "G": 2, "T": 3}


def repeated10(s):
    k = 10
    mask = (1 << (2 * k)) - 1
    seen, already_in_answer = set(), set()
    answer = []
    window = 0
    for i, letter in enumerate(s):
        window = ((window << 2) | CODES[letter]) & mask
        if i < k - 1:
            continue
        if window not in seen:
            seen.add(window)
        elif window not in already_in_answer:
            already_in_answer.add(window)
            answer.append(s[i - k + 1:i + 1])
    return answer


print(repeated10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"))
```

```output
['AAAAACCCCC', 'CCCCCAAAAA']
```

```notes
11 = "Pushes the oldest letter out; the mask cuts off what went past 20 bits. A Python `int` would keep them all."
```

```go name=repeated10.go
package main

import "fmt"

func repeated10(s string) []string {
	const k = 10
	const mask uint32 = 1<<(2*k) - 1
	codes := map[byte]uint32{'A': 0, 'C': 1, 'G': 2, 'T': 3}
	seen := map[uint32]bool{}
	alreadyInAnswer := map[uint32]bool{}
	var answer []string
	var window uint32
	for i := range len(s) {
		window = (window<<2 | codes[s[i]]) & mask
		if i < k-1 {
			continue
		}
		if !seen[window] {
			seen[window] = true
		} else if !alreadyInAnswer[window] {
			alreadyInAnswer[window] = true
			answer = append(answer, s[i-k+1:i+1])
		}
	}
	return answer
}

func main() {
	fmt.Println(repeated10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"))
}
```

```output
[AAAAACCCCC CCCCCAAAAA]
```

```notes
14 = "Pushes the oldest letter out; the mask cuts off what went past 20 bits."
18 = "A missing key reads as `false`: no need to test for it first."
```

```typescript name=repeated10.ts
const CODES: Record<string, number> = { A: 0, C: 1, G: 2, T: 3 };

function repeated10(s: string): string[] {
  const k = 10;
  const mask = (1 << (2 * k)) - 1;
  const seen = new Set<number>();
  const alreadyInAnswer = new Set<number>();
  const answer: string[] = [];
  let window = 0;
  for (let i = 0; i < s.length; i++) {
    window = ((window << 2) | CODES[s[i]]) & mask;
    if (i < k - 1) continue;
    if (!seen.has(window)) {
      seen.add(window);
    } else if (!alreadyInAnswer.has(window)) {
      alreadyInAnswer.add(window);
      answer.push(s.slice(i - k + 1, i + 1));
    }
  }
  return answer;
}

console.log(repeated10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"));
```

```output
[ 'AAAAACCCCC', 'CCCCCAAAAA' ]
```

```notes
11 = "Pushes the oldest letter out; the mask cuts off what went past 20 bits."
15 = "Seen before and not yet listed: that is the repeat."
```

```kotlin name=repeated10.kt
fun repeated10(s: String): List<String> {
    val k = 10
    val mask = (1 shl (2 * k)) - 1
    val seen = HashSet<Int>()
    val alreadyInAnswer = HashSet<Int>()
    val answer = mutableListOf<String>()
    var window = 0
    for ((i, letter) in s.withIndex()) {
        val code = when (letter) {
            'A' -> 0
            'C' -> 1
            'G' -> 2
            else -> 3
        }
        window = ((window shl 2) or code) and mask
        if (i >= k - 1 && !seen.add(window) && alreadyInAnswer.add(window)) {
            answer.add(s.substring(i - k + 1, i + 1))
        }
    }
    return answer
}

fun main() {
    println(repeated10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"))
}
```

```output
[AAAAACCCCC, CCCCCAAAAA]
```

```notes
8 = "`withIndex()` hands each character with its position."
15 = "`shl` pushes the oldest letter out; `and` cuts what went past 20 bits."
16 = "`add` returns false when it was already there: that is the repeat."
```

## incidente-backup.log

{{quiz:c4-incident-1}}
