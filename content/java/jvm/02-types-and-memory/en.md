+++
title = "Types, variables and memory"
npc = "Ms. Firmina of the Sacks"
hello = [
  "Come in, friend. Here in the warehouse nobody carries a sack by hand.",
  "We carry the card with its address. Copying a card is easy; the sack is still just one.",
]
after = "Check the label with equals. The card only says where the sack lives."

[techniques.objects-equals]
name = "Objects.equals on wrappers"
desc = "Long and Integer are only reused from -128 to 127; compare ids with Objects.equals or as a primitive long."

[techniques.reference-copy]
name = "Copy of the reference"
desc = "Java passes the reference by value: changing the object shows outside, reassigning the parameter does not."

[techniques.long-literal]
name = "long from the 1st factor"
desc = "Math that passes 2.1 billion takes L on the first factor, or Duration, so the int does not overflow."
+++

# The card and the sack: what a variable holds

- A primitive variable holds the value. An object variable holds the reference, and the object lives on the heap.
- Each thread has its own stack of frames. There is one heap, and an object lives while it is reachable.
- Java always passes by value: it copies the number or the reference. Changing the object through the copy shows outside; reassigning the parameter does not.
- A method that changes the object it receives leaks the change. A record or a defensive copy closes that bug.

## ideia.md

```md
# The card and the sack
- A primitive holds the **value**. An object holds the **reference**: the card with the address.
- Each call gets a frame on the **stack**, and each thread has its own. The object lives on the **heap**, one for all.
- An object lives while it is reachable: when nobody points to it anymore, the GC (Garbage Collector) collects it.
- Java always passes a copy: of the number or of the card. In the JVM (Java Virtual Machine) there is no pass by reference.
```

```notes
4 = "A GC root is the starting point: local variables of the active stacks and `static` fields. The rest is reached by following the cards."
```

```panel
kind = "table"
title = "State at step \"Account same = account\""
caption = "Two cards, one sack. At the end of `swap`, account Bia (#2) is left with no card at all."
header = ["main's stack", "Heap"]
rows = [
  ["`age` = 30", ""],
  ["`account` → #1", "#1 Account Ana, balance 100"],
  ["`same` → #1", "(the same account)"],
]
```

## AddressCard.java

```java
public class AddressCard {
    static class Sack {
        int kg;
        Sack(int kg) { this.kg = kg; }
    }

    static void fill(Sack s) { s.kg += 10; }
    static void swap(Sack s) { s = new Sack(0); }

    public static void main(String[] args) {
        Sack sack = new Sack(50);
        fill(sack);  // follows the address
        swap(sack);  // swaps only the copy
        System.out.println("sack = " + sack.kg + " kg");
    }
}
```

```output
sack = 60 kg
```

```notes
7 = "Follows the card and changes the sack: main sees it."
8 = "The copy of the card now points to another sack. main does not see it, and the new sack is left with nobody."
```

## incidente-frete.log

{{quiz:c1-incident-1}}

# == looks at the plate, equals looks at the car

- On objects, == compares references and equals compares content.
- Integer and Long reuse objects from -128 to 127: == between ids passes the tests and fails in production.
- A wrapper against a primitive unboxes: it compares values, but throws NullPointerException if the wrapper is null.
- Equal literals become one object in the pool. A String built at run time is a new object: text is compared with equals.

## ideia.md

```md
# == looks at the plate, equals looks at the car
- On primitives, `==` compares values. On objects, it compares references. `equals` compares content.
- Autoboxing calls `valueOf`, which reuses `Integer` and `Long` from -128 to 127.
- With one side primitive, the wrapper is unboxed and values are compared. Unboxing a `null` (a map's `get` without the key, for example) throws NullPointerException.
- A literal goes to the pool. `new String` and concatenation with a variable create a new object.
```

```panel
kind = "table"
title = "The lab cases"
header = ["Case", "==", "equals"]
rows = [
  ["`Integer` 127 and 127", "true", "true"],
  ["`Integer` 128 and 128", "false", "true"],
  ["`Integer` 128 with `int` 128", "true", "-"],
  ["`\"pix\"` and `\"pix\"`", "true", "true"],
  ["`new String(\"pix\")` and `\"pix\"`", "false", "true"],
  ["`p + \"ix\"` and `\"pix\"`", "false", "true"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## EqualityInJava.java

```java
import java.util.Objects;

public class EqualityInJava {
    public static void main(String[] args) {
        Long a = 42L, b = 42L;
        Long c = 1000L, d = 1000L;
        System.out.println("42 == 42: " + (a == b));
        System.out.println("1000 == 1000: " + (c == d));
        System.out.println("Objects.equals: "
            + Objects.equals(c, d));

        Integer x = 128;
        int y = 128;
        System.out.println("Integer == int: " + (x == y));

        String s = "pix", p = "p";
        System.out.println("literal: " + (s == "pix"));
        System.out.println("p + ix: " + (p + "ix" == s));
    }
}
```

```output
42 == 42: true
1000 == 1000: false
Objects.equals: true
Integer == int: true
literal: true
p + ix: false
```

```notes
8 = "Outside the cache: each autoboxing creates an object, and == compares addresses."
14 = "One side is `int`: the `Integer` is unboxed and the value is compared."
18 = "Concatenation with a variable creates the String on the spot. Only the constant `\"p\" + \"ix\"` would become the literal."
```

# Counted bits: overflow and cast

- Each primitive has a fixed size: int goes up to ~2.1 billion and long up to ~9.2 × 10^18.
- Overflow is silent and wraps around to negative. Math.addExact trades the silence for an exception.
- A cast to a smaller type keeps only the low bits, and (int) 3.99 truncates. Division between ints drops the fraction.
- Millisecond math takes L on the first factor, or better, Duration.

## ideia.md

```md
# Counted bits
- Every primitive has a fixed number of bits, like a 5-digit odometer.
- Past the maximum, it wraps around, without warning.
- A cast to a smaller type keeps only the low bits. It does not round.
- Division between ints drops the fraction: 7 / 2 = 3.
```

```panel
kind = "table"
title = "The types that matter"
header = ["Type", "Bits", "Backend use"]
rows = [
  ["`byte`", "8", "binary data, buffers"],
  ["`char`", "16", "one UTF-16 text unit"],
  ["`int`", "32", "counter, size, index (up to ~2.1 bn)"],
  ["`long`", "64", "id, timestamp in ms"],
  ["`double`", "64", "metric; never money"],
]
```

## TypeConversions.java

```java
public class TypeConversions {
    public static void main(String[] args) {
        int max = Integer.MAX_VALUE;
        System.out.println("MAX + 1 = " + (max + 1));
        try {
            Math.addExact(max, 1);
        } catch (ArithmeticException e) {
            System.out.println("addExact: "
                + e.getMessage());
        }
        System.out.println("7 / 2 = " + (7 / 2)
            + "; 7 / 2.0 = " + (7 / 2.0));
        System.out.println("(int) 3.99 = " + (int) 3.99
            + "; round = " + Math.round(3.99));
        int twoHundred = 200;
        System.out.println("(byte) 200 = "
            + (byte) twoHundred);
        long year = 365L * 24 * 60 * 60 * 1000;
        int wrong = 365 * 24 * 60 * 60 * 1000;
        System.out.println("ms per year: "
            + year + " and " + wrong);
    }
}
```

```output
MAX + 1 = -2147483648
addExact: integer overflow
7 / 2 = 3; 7 / 2.0 = 3.5
(int) 3.99 = 3; round = 4
(byte) 200 = -56
ms per year: 31536000000 and 1471228928
```

```notes
16 = "200 = 11001000. As a byte, the 1st bit becomes the sign: -56."
18 = "The L on the 1st factor does the whole math in long. At the end it is too late."
```

## incidente-ttl.log

{{quiz:c3-incident-1}}

# Money is not double

- double is binary: 0.1 has no exact representation, and adding cents causes reconciliation differences.
- Money is a BigDecimal created from a String, or a long in cents. new BigDecimal(19.90) inherits the error.
- In BigDecimal, equals compares value and scale (10.0 ≠ 10.00). compareTo compares only the value.
- An inexact division needs a scale and a RoundingMode, or it throws ArithmeticException.

## Money.java

```java
import java.math.BigDecimal;
import java.math.RoundingMode;

public class Money {
    public static void main(String[] a) {
        System.out.println("double: " + (0.1 + 0.2));
        String exact = new BigDecimal(0.1).toString();
        System.out.println("from double: "
            + exact.substring(0, 22) + "...");
        System.out.println("from String: "
            + new BigDecimal("0.1")
                .add(new BigDecimal("0.2")));
        var ten = new BigDecimal("10.0");
        var ten2 = new BigDecimal("10.00");
        System.out.println("equals: " + ten.equals(ten2));
        System.out.println("compareTo: "
            + ten.compareTo(ten2));
        System.out.println("100 / 3 = "
            + new BigDecimal("100").divide(
                new BigDecimal("3"), 2,
                RoundingMode.HALF_EVEN));
    }
}
```

```output
double: 0.30000000000000004
from double: 0.10000000000000000555...
from String: 0.3
equals: false
compareTo: 0
100 / 3 = 33.33
```

```notes
7 = "The double constructor copies the whole binary error, with dozens of digits."
20 = "The `2` is the scale. Without a scale and RoundingMode, an endless division like 100 ÷ 3 throws ArithmeticException."
21 = "HALF_EVEN is banker's rounding: the midpoint goes to the even neighbor."
```

## ideia.md

```md
# Money: scale and rounding
- `double` is off because it is binary.
- `BigDecimal` is an unbounded integer plus the **scale**: the digits after the decimal point.
- Rule: create from String or use cents, choose scale and `RoundingMode` on purpose, compare with `compareTo`.
- In JPA, map it to `numeric(19,2)`.
```

```panel
kind = "table"
title = "How to store R$ 19.90"
header = ["Form", "Stored as", "Good?"]
rows = [
  ["`double 19.90`", "19.8999999999999985...", "no"],
  ["`new BigDecimal(19.90)`", "19.8999999999999985...", "no"],
  ["`new BigDecimal(\"19.90\")`", "19.90 exact", "yes"],
  ["`long` 1990 cents", "1990", "yes"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

# Deeper: what the interviewer digs into

- A Long weighs 24 bytes. A List<Long> costs much more than a long[], so in a large collection I use a primitive.
- Compressed oops work up to ~32 GB of heap: past that, every reference doubles.
- String is immutable so it can be shared without a lock, serve as a key and stay safe after validation. In a loop, I use StringBuilder.
- NaN is equal to nothing: I use Double.isNaN. Casting a double difference to int in a comparator truncates.

## incidente-histograma.log

{{quiz:c5-incident-1}}

## heap.md

```md
# How much the heap weighs
- A `Long` weighs 24 bytes: a 12-byte header, padding and the 8-byte field. With a compact header, 16.
- An `ArrayList<Long>` of 1 million takes ~28 MB, against 8 MB for a `long[]`.
- **Compressed oops** store the reference in 32 bits up to ~32 GB of heap. Above that, every reference doubles.
```

```notes
2 = "Compact object headers: an option in JDK (Java Development Kit) 25, the default in 27."
4 = "Check it: `java -XX:+PrintFlagsFinal -version | grep UseCompressedOops`."
```

## armadilha.java

{{quiz:c5-trap-1}}

## string.md

```md
# Why String is immutable
- Shared between threads without a lock.
- Serves as a `HashMap` key: the hash is stored and does not change.
- Stays safe after validation, and allows the pool.
```

```notes
4 = "Since JDK 9, Latin-1 text uses 1 byte per character. And `intern()` on dynamic data: no."
```

```panel
kind = "text"
title = "What about double?"
lines = [
  "Dividing a double by zero does not throw: it gives infinity, or NaN (Not a Number) for 0.0 / 0.0.",
  "By the floating-point rule, `==`, `<` and `>` with NaN give false, even NaN with NaN. To test, `Double.isNaN(x)`.",
]
```
