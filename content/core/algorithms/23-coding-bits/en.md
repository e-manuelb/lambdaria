+++
title = "Bit manipulation"
npc = "Lamplighter Tadashi"
hello = [
  "Thirty-two lanterns under the dojo eaves. Each one lit or unlit.",
  "The one at the far left is different: it says whether the number is negative.",
]
after = "Whoever arrives in a pair lights up and goes out. Only the loner stays lit."

[techniques.clear-lowest-bit]
name = "x & (x - 1) clears the bit"
desc = "Clears the lowest set bit: tests a power of 2 (with x > 0) and counts bits in one turn per set bit."

[techniques.xor-cancels-pairs]
name = "XOR cancels the pairs"
desc = "Since a ^ a = 0, the XOR of everything leaves only the number without a pair, with O(1) memory."

[techniques.byte-mask]
name = "Mask & 0xFF on the byte"
desc = "Where a byte is signed (as in Java), it becomes an int with sign extension; b & 0xFF gives back the value from 0 to 255."
+++

# 32 switches and the sign bit

- With a mask I test, set, clear or flip bit i of an int.
- In Java, bit 31 is the sign: -x is ~x + 1, and Integer.MIN_VALUE has no positive.
- In Java, >> copies the sign; >>> fills with zeros and reads the int as unsigned bits.
- In Java, an int shift uses only distance & 31: 1 << 32 is 1. Past 31, use 1L << i.

## ideia.md

```md
# 32 switches in an int
- `&`, `|`, `^` and `~` act on every bit (all 32 of a Java int) at once. `^` is the **XOR** (exclusive or): 1 when the bits differ.
- The mask picks the bit: `&` lets it through, `|` sets it, `^` flips it. Testing is `(x >> i & 1) == 1`.
- In a Java int, bit 31 is the sign. Negative is two's complement: **-x = ~x + 1**.
- `>>` copies the sign. In Java, `>>>` fills with zeros: it reads the int as unsigned.
- In Java, the shift distance counts only `& 31`: `1 << 32` is 1. Past 31, use `1L << i`.
```

```notes
3 = "In Java, == comes before &: x & 1 == 0 doesn't even compile. Write (x & 1) == 0."
4 = "In Java, Integer.MIN_VALUE is 1 followed by 31 zeros: -MIN_VALUE gives itself, and Math.abs(MIN_VALUE) is still negative."
```

```panel
kind = "table"
title = "Bit i"
header = ["I want", "I write"]
rows = [
  ["Test", "`(x >> i & 1) == 1`"],
  ["Set", "`x | (1 << i)`"],
  ["Clear", "`x & ~(1 << i)`"],
  ["Flip", "`x ^ (1 << i)`"],
]
```

## Sign.java

```java
public class Sign {
    static String bin(int x) {
        return String.format("%32s",
            Integer.toBinaryString(x)).replace(' ', '0');
    }

    public static void main(String[] args) {
        System.out.println(bin(-8) + " = -8");
        System.out.println(bin(-8 >> 1)
            + " = " + (-8 >> 1));
        System.out.println(bin(-8 >>> 1)
            + " = " + (-8 >>> 1));
        System.out.println("1 << 31 = " + (1 << 31));
        System.out.println("1 << 32 = " + (1 << 32));
        System.out.println("1L << 32 = " + (1L << 32));
        System.out.println("-MIN = "
            + -Integer.MIN_VALUE);
    }
}
```

```output
11111111111111111111111111111000 = -8
11111111111111111111111111111100 = -4
01111111111111111111111111111100 = 2147483644
1 << 31 = -2147483648
1 << 32 = 1
1L << 32 = 4294967296
-MIN = -2147483648
```

```notes
12 = "Bit 31 becomes 0: the number turns positive and huge."
14 = "The language specification uses only distance & 31 on an int and & 63 on a long."
```

```python name=sign.py
def bin32(x):
    return format(x & 0xFFFFFFFF, "032b")


print(bin(-8), "is what bin() shows for -8")
print(bin32(-8), "= -8 in 32 bits")
print(bin32(-8 >> 1), "=", -8 >> 1)
logical = (-8 & 0xFFFFFFFF) >> 1
print(bin32(logical), "=", logical)
print("1 << 31 =", 1 << 31)
print("1 << 32 =", 1 << 32)
print("~5 =", ~5)
print("-(-2**31) =", -(-(2**31)))
```

```output
-0b1000 is what bin() shows for -8
11111111111111111111111111111000 = -8 in 32 bits
11111111111111111111111111111100 = -4
01111111111111111111111111111100 = 2147483644
1 << 31 = 2147483648
1 << 32 = 4294967296
~5 = -6
-(-2**31) = 2147483648
```

```notes
2 = "An int has no fixed width: the mask picks 32 bits of its two's complement. A negative acts as if ones went on forever to the left."
5 = "`bin` shows a sign and the magnitude, not the bits."
7 = "`>>` keeps the sign. Python has no `>>>`."
8 = "To fill with zeros, mask first and then shift."
11 = "No wrap: the int just gets wider."
13 = "There is no smallest int: every negative has its positive."
```

```typescript name=sign.ts
const bin = (x: number): string =>
  (x >>> 0).toString(2).padStart(32, "0");

console.log((-8).toString(2), "is what toString(2) shows for -8");
console.log(bin(-8), "= -8 in 32 bits");
console.log(bin(-8 >> 1), "=", -8 >> 1);
console.log(bin(-8 >>> 1), "=", -8 >>> 1);
console.log("1 << 31 =", 1 << 31);
console.log("1 << 32 =", 1 << 32);
console.log("2 ** 32 =", 2 ** 32);
const smallest = -(2 ** 31);
console.log("-MIN =", -smallest, "and -MIN | 0 =", -smallest | 0);
```

```output
-1000 is what toString(2) shows for -8
11111111111111111111111111111000 = -8 in 32 bits
11111111111111111111111111111100 = -4
01111111111111111111111111111100 = 2147483644
1 << 31 = -2147483648
1 << 32 = 1
2 ** 32 = 4294967296
-MIN = 2147483648 and -MIN | 0 = -2147483648
```

```notes
1 = "The type annotations are for the type checker: Node erases them before running."
2 = "Bitwise operators turn a number (a 64-bit float) into a 32-bit integer. `>>> 0` reads those bits as unsigned."
4 = "`toString(2)` shows a sign and the magnitude, not the bits."
7 = "Bit 31 becomes 0: the number turns positive and huge."
9 = "The distance counts only its low 5 bits: shifting by 32 shifts by 0."
12 = "Negating gives a positive number; forced back to 32 bits it wraps to the same negative."
```

```go name=sign.go
package main

import (
	"fmt"
	"math"
)

func bin(x int32) string {
	return fmt.Sprintf("%032b", uint32(x))
}

func main() {
	x, one, n := int32(-8), int32(1), 31
	fmt.Println(bin(x), "=", x)
	fmt.Println(bin(x>>1), "=", x>>1)
	logical := uint32(x) >> 1
	fmt.Println(bin(int32(logical)), "=", logical)
	fmt.Println("1<<31 =", one<<n)
	fmt.Println("1<<32 =", one<<(n+1))
	fmt.Println("int64 1<<32 =", int64(1)<<(n+1))
	smallest := int32(math.MinInt32)
	fmt.Println("-MIN =", -smallest)
	fmt.Println("^5 =", ^5, "and 7&^2 =", 7&^2)
}
```

```output
11111111111111111111111111111000 = -8
11111111111111111111111111111100 = -4
01111111111111111111111111111100 = 2147483644
1<<31 = -2147483648
1<<32 = 0
int64 1<<32 = 4294967296
-MIN = -2147483648
^5 = -6 and 7&^2 = 5
```

```notes
15 = "On a signed type, from `int8` to `int64`, `>>` copies the sign. Go has no `>>>`."
16 = "On an unsigned type, from `uint8` to `uint64`, `>>` fills with zeros: convert, then shift."
19 = "Go does not mask the distance: 32 or more on an `int32` leaves no bit."
23 = "Unary `^` flips every bit, the `~` of the text above; `x &^ m` clears the bits of `m`. In Go, `x&1 == 0` is `(x&1) == 0`."
```

```kotlin name=signbit.kt
fun bin(x: Int): String =
    Integer.toBinaryString(x).padStart(32, '0')

fun main() {
    val x = -8
    println("${bin(x)} = $x")
    println("${bin(x shr 1)} = ${x shr 1}")
    println("${bin(x ushr 1)} = ${x ushr 1}")
    println("1 shl 31 = ${1 shl 31}")
    println("1 shl 32 = ${1 shl 32}")
    println("1L shl 32 = ${1L shl 32}")
    println("-MIN = ${-Int.MIN_VALUE}")
    println("inv 5 = ${5.inv()}")
    println("6 and 3 shl 2 = ${6 and 3 shl 2}")
    println("1 shl 4 - 1 = ${1 shl 4 - 1}")
}
```

```output
11111111111111111111111111111000 = -8
11111111111111111111111111111100 = -4
01111111111111111111111111111100 = 2147483644
1 shl 31 = -2147483648
1 shl 32 = 1
1L shl 32 = 4294967296
-MIN = -2147483648
inv 5 = -6
6 and 3 shl 2 = 8
1 shl 4 - 1 = 8
```

```notes
8 = "`shr` copies the sign; `ushr` fills with zeros and reads the `Int` as unsigned."
10 = "As in Java, an `Int` uses only distance and 31; a `Long`, and 63."
13 = "`inv()` is the `~` of the text."
14 = "`shl`, `and`, `or` and `xor` are infix functions with the same precedence: left to right."
15 = "Arithmetic comes before them: this is `1 shl (4 - 1)`. When mixing, write parentheses."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Three tricks that show up

- The XOR of everything cancels the pairs and leaves the single one, with O(1) memory.
- x & (x - 1) clears the lowest set bit; x & -x isolates it.
- A power of 2 is x > 0 && (x & (x - 1)) == 0: the x > 0 rules out zero (and, in Java, MIN_VALUE).
- In production Java I use Integer.bitCount; the Kernighan loop is for the interview.

## ideia.md

```md
# Three tricks
- Lamp party: each guest lights or puts out the lamp with their name. Whoever arrives in a pair vanishes. That is the XOR: `a ^ a = 0`, `a ^ 0 = a`.
- Only the single one is left, in O(1) memory. A set would cost O(n).
- `x - 1` flips the lowest set bit and the zeros below it. So `x & (x - 1)` clears that bit and `x & -x` isolates it.
- A power of 2 has a single bit: `x > 0 && (x & (x - 1)) == 0`.
- In production Java, `Integer.bitCount`: the **JVM** (Java Virtual Machine) swaps it for one **CPU** (Central Processing Unit) instruction.
```

```notes
2 = "In Missing Number, the XOR of 0..n with the elements leaves what is missing, without the overflow the sum formula can have in Java."
```

```panel
kind = "flow"
title = "x = 176"
caption = "x & -x would give 00010000: the isolated bit (Java: Integer.lowestOneBit)."
steps = [
  "10110000",
  "x - 1 = 10101111",
  "x & (x - 1) = 10100000",
]
```

## Bits.java

```java
public class Bits {
    static int single(int... nums) {
        int r = 0;
        for (int x : nums) r ^= x; // pairs vanish
        return r;
    }

    static boolean pow2(int x) {
        return x > 0 && (x & (x - 1)) == 0;
    }

    static String bin(int x) {
        return Integer.toBinaryString(x);
    }

    public static void main(String[] args) {
        System.out.println("single(4,1,2,1,2) = "
            + single(4, 1, 2, 1, 2));
        int x = 0b1011_0000; // 176
        System.out.println("x         = " + bin(x));
        System.out.println("x & (x-1) = "
            + bin(x & (x - 1)));
        System.out.println("x & -x    = "
            + bin(x & -x));
        System.out.println("pow2: 64=" + pow2(64)
            + " 96=" + pow2(96)
            + " MIN=" + pow2(Integer.MIN_VALUE));
    }
}
```

```output
single(4,1,2,1,2) = 4
x         = 10110000
x & (x-1) = 10100000
x & -x    = 10000
pow2: 64=true 96=false MIN=false
```

```notes
4 = "Order doesn't matter: a number's pair undoes what it did, even when it arrives later."
27 = "1 followed by 31 zeros: a single bit, but it is the sign, so it is negative."
```

```python name=bits.py
from functools import reduce
from operator import xor


def single(*nums):
    return reduce(xor, nums, 0)  # pairs vanish


def pow2(x):
    return x > 0 and x & (x - 1) == 0


print("single(4,1,2,1,2) =", single(4, 1, 2, 1, 2))
x = 0b1011_0000  # 176
print(f"x         = {x:b}")
print(f"x & (x-1) = {x & (x - 1):b}")
print(f"x & -x    = {x & -x:b}")
print("pow2:", pow2(64), pow2(96), pow2(-64))
print("ones:", x.bit_count())
```

```output
single(4,1,2,1,2) = 4
x         = 10110000
x & (x-1) = 10100000
x & -x    = 10000
pow2: True False False
ones: 3
```

```notes
6 = "Order doesn't matter: a number's pair undoes what it did, even when it arrives later."
10 = "`x > 0` rules out zero and every negative."
19 = "`int.bit_count()` (Python 3.10+) replaces the Kernighan loop in production."
```

```typescript name=bits.ts
function single(...nums: number[]): number {
  return nums.reduce((r, x) => r ^ x, 0); // pairs vanish
}

function pow2(x: number): boolean {
  return x > 0 && (x & (x - 1)) === 0;
}

const bin = (x: number): string => x.toString(2);

console.log("single(4,1,2,1,2) =", single(4, 1, 2, 1, 2));
const x = 0b1011_0000; // 176
console.log(`x         = ${bin(x)}`);
console.log(`x & (x-1) = ${bin(x & (x - 1))}`);
console.log(`x & -x    = ${bin(x & -x)}`);
console.log(`pow2: 64=${pow2(64)} 96=${pow2(96)} -64=${pow2(-64)}`);
```

```output
single(4,1,2,1,2) = 4
x         = 10110000
x & (x-1) = 10100000
x & -x    = 10000
pow2: 64=true 96=false -64=false
```

```notes
2 = "Order doesn't matter: a number's pair undoes what it did, even when it arrives later."
6 = "`x > 0` rules out zero and every negative. In JS `&` keeps 32 bits: the test holds for integers below 2³²."
```

```go name=bits.go
package main

import (
	"fmt"
	"math"
	"math/bits"
)

func single(nums ...int) (r int) {
	for _, x := range nums {
		r ^= x // pairs vanish
	}
	return r
}

func pow2(x int) bool {
	return x > 0 && x&(x-1) == 0
}

func main() {
	fmt.Println("single(4,1,2,1,2) =", single(4, 1, 2, 1, 2))
	x := 0b1011_0000 // 176
	fmt.Printf("x         = %b\n", x)
	fmt.Printf("x & (x-1) = %b\n", x&(x-1))
	fmt.Printf("x & -x    = %b\n", x&-x)
	fmt.Println("pow2:", pow2(64), pow2(96), pow2(math.MinInt))
	fmt.Println("ones:", bits.OnesCount(uint(x)))
}
```

```output
single(4,1,2,1,2) = 4
x         = 10110000
x & (x-1) = 10100000
x & -x    = 10000
pow2: true false false
ones: 3
```

```notes
11 = "Order doesn't matter: a number's pair undoes what it did, even when it arrives later."
17 = "`x > 0` rules out zero and every negative, including `math.MinInt`."
27 = "`math/bits` replaces the Kernighan loop in production. It takes unsigned values."
```

```kotlin name=bits.kt
fun single(vararg nums: Int): Int =
    nums.fold(0) { r, x -> r xor x } // pairs vanish

fun pot2(x: Int): Boolean = x > 0 && x and (x - 1) == 0

fun bin(x: Int): String = Integer.toBinaryString(x)

fun main() {
    println("single(4,1,2,1,2) = ${single(4, 1, 2, 1, 2)}")
    val x = 0b1011_0000 // 176
    println("x         = ${bin(x)}")
    println("x and x-1 = ${bin(x and (x - 1))}")
    println("x and -x  = ${bin(x and -x)}")
    println("pot2: 64=${pot2(64)} 96=${pot2(96)}" +
        " MIN=${pot2(Int.MIN_VALUE)}")
    println("ones: ${x.countOneBits()}")
    println("trailing zeros: ${x.countTrailingZeroBits()}")
}
```

```output
single(4,1,2,1,2) = 4
x         = 10110000
x and x-1 = 10100000
x and -x  = 10000
pot2: 64=true 96=false MIN=false
ones: 3
trailing zeros: 4
```

```notes
2 = "Order doesn't matter: a number's pair undoes what it did, even arriving later."
4 = "`x > 0` removes zero and every negative, including `Int.MIN_VALUE`."
16 = "`countOneBits` replaces Kernighan's loop."
17 = "`countTrailingZeroBits` gives the position of the lowest set bit."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Bits at Java's border

- byte has a sign: 0xF0 becomes -16. I read 0 to 255 with b & 0xFF, or use HexFormat.
- Flags: int only at the border (database, token, protocol); in the domain, EnumSet.
- A hash remainder can be negative: I strip the sign with & 0x7FFFFFFF or Math.floorMod.
- HashMap's capacity is a power of 2 so the slot is found with hash & (n - 1).

## Boundary.java

```java
import java.util.*;

public class Boundary {
    enum Permission { READ, WRITE, DELETE, ADMIN }

    public static void main(String[] args) {
        byte b = (byte) 0xF0;
        System.out.println(b + " and " + (b & 0xFF));

        byte[] d = {(byte) 0xAB, 0x0A};
        System.out.println(HexFormat.of().formatHex(d));
        System.out.println(Integer.toHexString(d[0]));

        int fromDb = 0b0011;
        var set = EnumSet.noneOf(Permission.class);
        for (var p : Permission.values()) {
            int bit = fromDb >> p.ordinal() & 1;
            if (bit == 1) set.add(p);
        }
        System.out.println(set);
        int back = 0;
        for (var p : set) back |= 1 << p.ordinal();
        System.out.println(back);
    }
}
```

```output
-16 and 240
ab0a
ffffffab
[READ, WRITE]
3
```

```notes
7 = "byte has a sign: 0xF0 is -16. Turning into an int copies the sign into the top 24 bits; & 0xFF erases them."
15 = "With up to 64 constants it is a single long: contains is a bit test, with a type and a name in toString."
17 = "ordinal() as the bit position: never reorder the constants, the database stores the position."
```

```panel
kind = "table"
title = "Instead of / Use"
header = ["Instead of", "Use"]
rows = [
  ["Kernighan loop", "`Integer.bitCount`"],
  ["int flag constants", "`EnumSet` (int only at the border)"],
  ["`HashSet<Integer>` of millions of dense identifiers", "`BitSet`: 1 bit per identifier, in a `long[]`"],
]
```

```panel
kind = "text"
title = "HashMap slot"
lines = [
  "With n a power of 2, n − 1 is all ones at the bottom (16 − 1 = 1111). `h & (n − 1)` keeps the low bits of h: it gives 0 to 15, with no division, and the sign bit stays out.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-rollout.log

{{quiz:c3-incident-1}}

# Bits at Python's border {track=python}

- Indexing bytes gives 0 to 255; int.from_bytes needs signed=True for a signed field.
- bytes.hex() writes two digits per byte.
- Flags: int only at the border (database, token, protocol); in the domain, IntFlag.
- With a positive n, h % n is never negative; for a power of 2, h & (n - 1) gives the same.

## ideia.md

```md
# Bytes, flags and remainders
- An item of `bytes` is an `int` from 0 to 255: there is no signed byte.
- A field that can be negative arrives as two's complement: say so when reading it.
- `IntFlag` names each bit and still converts to `int` at the border.
- `//` rounds down, so `h % n` takes the sign of `n`.
- A single big `int` works as a set of small dense identifiers: bit i says whether i is in.
```

```panel
kind = "table"
title = "Instead of / Use"
header = ["Instead of", "Use"]
rows = [
  ["Kernighan loop", "`x.bit_count()`"],
  ["loose int constants", "`enum.IntFlag`"],
  ["shifting each byte by hand", "`int.from_bytes` or `struct`"],
]
```

## boundary.py

```python
from enum import IntFlag, auto


class Permission(IntFlag):
    READ = auto()
    WRITE = auto()
    DELETE = auto()
    ADMIN = auto()


raw = bytes([0xF0, 0x0A])
print(raw[0], int.from_bytes(raw[:1], signed=True))
print(raw.hex())

from_db = 0b0011
granted = Permission(from_db)
print(granted.name)
print(Permission.WRITE in granted)
granted |= Permission.ADMIN
print(int(granted))

h = -1873622913
print(h % 100, h & 15, h % 16)
```

```output
240 -16
f00a
READ|WRITE
True
11
87 15 15
```

```notes
12 = "Indexing gives 240, never -16: the sign only appears if you ask for it, here with `signed=True`."
13 = "Two digits per byte, zeros included."
16 = "The int from the database becomes flags by bit position: never renumber them."
18 = "`in` tests whether the bit is on."
23 = "All three are non-negative: with a positive divisor `%` never goes below zero."
```

## armadilha.py

{{quiz:c3-trap-2}}

## incidente-contador.log

{{quiz:c3-incident-2}}

# Bits at JavaScript's border {track=js-ts}

- A Buffer is a Uint8Array: items are 0 to 255; readInt8 reads a sign.
- toString("hex") writes two digits per byte.
- Flags: int only at the border; inside, named bits (as const).
- h % n can be negative; h & (n - 1) never is (n a power of 2).

## ideia.md

```md
# Bytes, flags and remainders
- A negative field arrives as two's complement: use a signed read.
- Node rejects `enum`: use an object with `as const`.
- JavaScript's `%` takes the sign of the left side, so `-7 % 4` is -3.
- A `number` is exact up to 2⁵³ − 1: 64-bit ids need `bigint`, written like `22n`.
```

```panel
kind = "table"
title = "Instead of / Use"
header = ["Instead of", "Use"]
rows = [
  ["shifting each byte by hand", "`buf.readUInt32BE` and its siblings"],
  ["loose int constants", "an object with `as const`"],
  ["`number` for a 64-bit identifier", "`bigint`"],
]
```

## boundary.ts

```typescript
import { Buffer } from "node:buffer";

const Permission = {
  Read: 1 << 0, Write: 1 << 1, Delete: 1 << 2, Admin: 1 << 3,
} as const;
type Name = keyof typeof Permission;

const raw = Buffer.from([0xf0, 0x0a]);
console.log(raw[0], raw.readInt8(0));
console.log(raw.toString("hex"));

const fromDb = 0b0011;
const granted = (Object.keys(Permission) as Name[])
  .filter((name) => Boolean(fromDb & Permission[name]));
console.log(granted.join("|"));
console.log(fromDb | Permission.Admin);

const h = -1873622913;
console.log(h % 100, h & 15, h % 16);

const wire = Buffer.from("0020000000000001", "hex");
console.log(`${wire.readBigUInt64BE(0)}`);
```

```output
240 -16
f00a
Read|Write
11
-13 15 -1
9007199254740993
```

```notes
3 = "Each flag shifts one place more: 1, 2, 4, 8."
9 = "Same eight bits, two readings."
10 = "Two digits per byte, zeros included."
14 = "`Boolean` turns what the `&` leaves into true or false."
19 = "`%` keeps the sign of `h`; the `&` with a power of 2 minus one does not."
22 = "`readBigUInt64BE` gives a `bigint`, so no digit of the id is lost."
```

## armadilha.ts

{{quiz:c3-trap-4}}

## incidente-carrinho.log

{{quiz:c3-incident-4}}

# Bits at Go's border {track=go}

- A byte is a uint8, 0 to 255; int8(b) reads the same bits with a sign.
- hex.EncodeToString writes two digits per byte.
- Flags: int only at the border (database, token, protocol); in the domain, a named type with 1 << iota.
- % keeps the sign of h, so h % n can be negative; with n a power of 2, h & (n - 1) never is.

## ideia.md

```md
# Bytes, flags and remainders
- `byte` is another name for `uint8`: there is no negative byte until you convert it.
- A field that can be negative arrives as two's complement: convert to `int8`, `int16` and so on when reading it.
- `const` with `iota` numbers the lines, so `1 << iota` gives each flag its own bit.
- Go's `%` truncates toward zero, so `-7 % 4` is -3.
```

```panel
kind = "table"
title = "Instead of / Use"
header = ["Instead of", "Use"]
rows = [
  ["Kernighan loop", "`bits.OnesCount`"],
  ["loose int constants", "a named type with `1 << iota`"],
  ["shifting each byte by hand", "`encoding/binary`"],
]
```

## boundary.go

```go
package main

import (
	"encoding/hex"
	"fmt"
)

type Permission uint8

const (
	Read Permission = 1 << iota
	Write
	Delete
	Admin
)

func main() {
	b := byte(0xF0)
	fmt.Println(b, "and", int8(b))
	fmt.Println(hex.EncodeToString([]byte{0xAB, 0x0A}))

	fromDB := Permission(0b0011)
	fmt.Println(fromDB&Write != 0, fromDB&Admin != 0)
	fmt.Println(fromDB | Admin)

	h := -1873622913
	fmt.Println(h%100, h&15, h%16)
}
```

```output
240 and -16
ab0a
true false
11
-13 15 -1
```

```notes
19 = "Same eight bits, two readings."
11 = "Each line shifts one place more: 1, 2, 4, 8."
23 = "A flag is on when the `&` with it is not zero."
27 = "`%` keeps the sign of `h`; the `&` with a power of 2 minus one does not."
```

## armadilha.go

{{quiz:c3-trap-3}}

## incidente-assinatura.log

{{quiz:c3-incident-3}}

# Bits at Kotlin's boundary {track=kotlin}

- A Byte is signed: 0xF0 becomes -16. I read 0 to 255 with toInt() and 0xFF or toUByte().
- Flags: int only at the boundary (database, token, protocol); in the domain, EnumSet.
- % keeps the sign of h; h.mod(n), with positive n, is never negative.
- The JVM HashMap capacity is a power of 2 so the bucket is h and (n - 1).

## ideia.md

```md
# Bytes, flags and remainders
- `Byte` goes from -128 to 127; `UByte`, from 0 to 255.
- Turned into an `Int`, a negative `Byte` copies its sign into the top 24 bits.
- `EnumSet` names each bit; the `Int` shows only at the boundary.
- `%` follows the sign of the left side; `mod`, the divisor's.
```

## boundary.kt

```kotlin
import java.util.EnumSet

enum class Permission { READ, WRITE, DELETE, ADMIN }

fun main() {
    val b = 0xF0.toByte()
    println("${b.toInt()} and ${b.toInt() and 0xFF}")
    println(b.toUByte())

    val d = byteArrayOf(0xAB.toByte(), 0x0A)
    println(d.toHexString())

    val fromDb = 0b0011
    val granted = EnumSet.noneOf(Permission::class.java)
    for (p in Permission.entries) {
        if (fromDb shr p.ordinal and 1 == 1) granted.add(p)
    }
    println(granted)
    println(granted.fold(0) { m, p -> m or (1 shl p.ordinal) })

    val h = -1873622913
    println("${h % 100} ${h.mod(100)} ${h and 15}")
}
```

```output
-16 and 240
240
ab0a
[READ, WRITE]
3
-13 87 15
```

```notes
7 = "`Byte` is signed: 0xF0 becomes -16; `and 0xFF` clears the copied sign."
8 = "`toUByte()` reads the same bits as 0 to 255."
11 = "`toHexString` writes two digits per byte."
16 = "`ordinal` is the bit position: never reorder the constants."
22 = "`%` keeps the sign; `mod` with a positive divisor is never negative."
```

```panel
kind = "table"
title = "Instead of / Use"
header = ["Instead of", "Use"]
rows = [
  ["Kernighan's loop", "`countOneBits`"],
  ["loose Int constants", "`EnumSet` (Int only at the boundary)"],
  ["formatting hex by hand", "`toHexString`"],
]
```

## armadilha.kt

{{quiz:c3-trap-5}}

## incidente-permissoes.log

{{quiz:c3-incident-5}}

# Going deeper: what the interviewer digs into

- Triples don't cancel in XOR: I count each bit position and take % 3.
- With two singles, diff & -diff splits x from y and each group cancels its own pairs.
- A Snowflake-style identifier is a 64-bit integer: time in the high bits, machine in the middle, sequence at the bottom.

## Variations.java

```java
import java.util.*;

public class Variations {
    static int singleAmongTriples(int... nums) {
        int r = 0;
        for (int i = 0; i < 32; i++) {
            int sum = 0;
            for (int x : nums) sum += x >> i & 1;
            if (sum % 3 == 1) r |= 1 << i;
        }
        return r;
    }

    static int[] twoSingles(int... nums) {
        int diff = 0;
        for (int x : nums) diff ^= x;
        int bit = diff & -diff;
        int a = 0, b = 0;
        for (int x : nums) {
            if ((x & bit) == 0) a ^= x; else b ^= x;
        }
        return new int[] {a, b};
    }

    public static void main(String[] args) {
        System.out.println(singleAmongTriples(2, 2, 3, 2));
        System.out.println(
            singleAmongTriples(-4, -4, -4, 7));
        System.out.println(Arrays.toString(
            twoSingles(1, 2, 1, 3, 2, 5)));
    }
}
```

```output
3
7
[5, 3]
```

```notes
9 = "Whoever appears three times adds 0 or 3 in the column; the single one adds 0 or 1."
17 = "The trick from ch. 2: a bit where x and y disagree. Equal pairs always land in the same group."
```

```python name=variations.py
def single_among_triples(nums):
    r = 0
    for i in range(32):
        if sum(x >> i & 1 for x in nums) % 3:
            r |= 1 << i
    # bit 31 set: read the 32 bits as a negative number
    return r - (1 << 32) if r >> 31 else r


def two_singles(nums):
    diff = 0
    for x in nums:
        diff ^= x
    bit = diff & -diff
    a = b = 0
    for x in nums:
        if x & bit:
            b ^= x
        else:
            a ^= x
    return [a, b]


print(single_among_triples([2, 2, 3, 2]))
print(single_among_triples([5, -4, 5, 5]))
print(two_singles([1, 2, 1, 3, 2, 5]))
print(two_singles([-6, 9, 4, 4]))
```

```output
3
-4
[5, 3]
[-6, 9]
```

```notes
4 = "Whoever appears three times adds 0 or 3 in the column; the single one adds 0 or 1."
7 = "Bit 31 is not a sign in a Python int: without this, -4 would come out as 4294967292. The loop assumes values that fit in 32 signed bits."
14 = "The trick from ch. 2: a bit where x and y disagree. Equal pairs always land in the same group."
```

```typescript name=variations.ts
function singleAmongTriples(nums: number[]): number {
  let r = 0;
  for (let i = 0; i < 32; i++) {
    let sum = 0;
    for (const x of nums) sum += (x >> i) & 1;
    if (sum % 3 === 1) r |= 1 << i;
  }
  return r;
}

function twoSingles(nums: number[]): [number, number] {
  let diff = 0;
  for (const x of nums) diff ^= x;
  const bit = diff & -diff;
  let a = 0;
  let b = 0;
  for (const x of nums) {
    if (x & bit) b ^= x;
    else a ^= x;
  }
  return [a, b];
}

console.log(singleAmongTriples([2, 2, 3, 2]));
console.log(singleAmongTriples([5, -4, 5, 5]));
console.log(JSON.stringify(twoSingles([1, 2, 1, 3, 2, 5])));
console.log(JSON.stringify(twoSingles([-6, 9, 4, 4])));
```

```output
3
-4
[5,3]
[-6,9]
```

```notes
5 = "Whoever appears three times adds 0 or 3 in the column; the single one adds 0 or 1."
6 = "Bit 31 is the sign of the 32-bit result, so negatives come out right."
14 = "The trick from ch. 2: a bit where x and y disagree. Equal pairs always land in the same group."
```

```go name=variations.go
package main

import (
	"fmt"
	"math/bits"
)

func singleAmongTriples(nums ...int) (r int) {
	for i := range bits.UintSize {
		sum := 0
		for _, x := range nums {
			sum += x >> i & 1
		}
		if sum%3 == 1 {
			r |= 1 << i
		}
	}
	return r
}

func twoSingles(nums ...int) (a, b int) {
	diff := 0
	for _, x := range nums {
		diff ^= x
	}
	bit := diff & -diff
	for _, x := range nums {
		if x&bit == 0 {
			a ^= x
		} else {
			b ^= x
		}
	}
	return a, b
}

func main() {
	fmt.Println(singleAmongTriples(2, 2, 3, 2))
	fmt.Println(singleAmongTriples(-4, -4, -4, 7))
	fmt.Println(twoSingles(1, 2, 1, 3, 2, 5))
}
```

```output
3
7
5 3
```

```notes
12 = "Whoever appears three times adds 0 or 3 in the column; the single one adds 0 or 1."
15 = "`int` has `bits.UintSize` bits and the top one is the sign, so negatives come out right."
26 = "The trick from ch. 2: a bit where x and y disagree. Equal pairs always land in the same group."
```

```kotlin name=variations.kt
fun singleAmongTriples(vararg nums: Int): Int {
    var r = 0
    for (i in 0 until Int.SIZE_BITS) {
        val soma = nums.sumOf { it shr i and 1 }
        if (soma % 3 == 1) r = r or (1 shl i)
    }
    return r
}

fun twoSingles(vararg nums: Int): Pair<Int, Int> {
    val diff = nums.fold(0) { r, x -> r xor x }
    val bit = diff and -diff
    var a = 0
    var b = 0
    for (x in nums) {
        if (x and bit == 0) a = a xor x else b = b xor x
    }
    return a to b
}

fun main() {
    println(singleAmongTriples(2, 2, 3, 2))
    println(singleAmongTriples(-4, -4, -4, 7))
    println(twoSingles(1, 2, 1, 3, 2, 5))
}
```

```output
3
7
(5, 3)
```

```notes
4 = "A value seen three times adds 0 or 3 to the column; the single one adds 0 or 1."
12 = "The trick of ch. 2: one bit where x and y disagree. Equal pairs always fall in the same group."
```

## armadilha.java

{{quiz:c4-trap-1}}
