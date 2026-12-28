+++
title = "Money in Java"
npc = "Mr. Centavo"
hello = [
  "Ah, a new duty officer! Have a seat.",
  "Thirty years at a bank branch taught me: computers get cents wrong too.",
]
after = "Remember: money is not a double. Ever."

[techniques.bigdecimal-from-string]
name = "BigDecimal from a String"
desc = "Created from a String (or valueOf), never with new BigDecimal(double)."

[techniques.round-half-even]
name = "Round at the end (HALF_EVEN)"
desc = "A single rounding, on the result, with the contract's mode, usually HALF_EVEN."

[techniques.largest-remainder-split]
name = "Largest remainder split"
desc = "Hands out the leftover cents by a fixed rule, and the sum always adds up."
+++

# Money is not a double

- A double stores fractions in base 2, so 0.1 becomes a repeating fraction and 0.1 + 0.2 gives 0.30000000000000004.
- Balance as a long of cents; rates and intermediate math in BigDecimal created from a String.
- BigDecimal's equals looks at the scale (2.0 ≠ 2.00): I compare with compareTo and normalize the scale.

## ideia.md

```md
# Money is not a double
- **double** stores fractions in base 2: 0.1 repeats forever, like 1/3 in decimal.
- Balance and entry: a **long** of cents. It's exact and fits in a BIGINT.
- Rate, interest and intermediate math: **BigDecimal**, always created from a String.
- Compare with `compareTo`. `equals` looks at the scale too.
- BigDecimal is immutable: `total.add(x)` without assigning does nothing.
```

```notes
2 = "The double's ruler marks powers of 2. A tenth doesn't land on any mark."
3 = "`Math.addExact` and `multiplyExact` throw ArithmeticException on overflow, instead of silently turning into garbage."
```

```panel
kind = "table"
title = "Which type, for what"
header = ["Type", "Use for"]
rows = [
  ["`long` of cents", "balance, entry, payment amount"],
  ["`BigDecimal`", "rate, interest, exchange, intermediate math"],
  ["`double`", "never for amounts; fine for metrics"],
]
```

## MoneyBasics.java

```java
import java.math.BigDecimal;
import java.util.*;

public class MoneyBasics {
    public static void main(String[] args) {
        System.out.println(0.1 + 0.2);
        System.out.println(new BigDecimal(0.1));
        System.out.println(new BigDecimal("0.1"));

        var a = new BigDecimal("2.0");
        var b = new BigDecimal("2.00");
        System.out.println(a.equals(b));
        System.out.println(a.compareTo(b) == 0);
        var set = new HashSet<>(List.of(a, b));
        System.out.println(set.size());
    }
}
```

```output
0.30000000000000004
0.1000000000000000055511151231257827021181583404541015625
0.1
false
true
2
```

```notes
7 = "The double constructor inherits the error: the 0.1 that arrived crooked from base 2 becomes these 55 digits."
15 = "Two elements: `2.0` and `2.00` have different hashes. A TreeSet uses compareTo and would keep 1."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-tarifa.log

{{quiz:c1-incident-1}}

# Money is not a Double {track=kotlin}

- A Double stores fractions in base 2, so 0.1 becomes a repeating fraction and 0.1 + 0.2 gives 0.30000000000000004.
- Balance as a Long of cents; rates and intermediate math in BigDecimal created from a String.
- On BigDecimal, == calls equals, which looks at the scale (2.0 ≠ 2.00): I compare with compareTo, < or >.

## ideia.md

```md
# Money is not a Double
- **Double** stores fractions in base 2: 0.1 repeats forever, like 1/3 in decimal.
- Balance and entry: a **Long** of cents. It's exact and fits in a BIGINT.
- Rate, interest and intermediate math: **BigDecimal**, from a String: `"0.1".toBigDecimal()`.
- BigDecimal works with `+ - * /`. `==` calls `equals`, which looks at the scale too; `compareTo`, `<` and `>` look only at the value.
- BigDecimal is immutable: `total + x` without assigning does nothing.
```

```notes
2 = "The double's ruler marks powers of 2. A tenth doesn't land on any mark."
3 = "`Long` arithmetic wraps around silently on overflow. `Math.addExact` and `multiplyExact` throw ArithmeticException instead."
```

```panel
kind = "table"
title = "Which type, for what"
header = ["Type", "Use for"]
rows = [
  ["`Long` of cents", "balance, entry, payment amount"],
  ["`BigDecimal`", "rate, interest, exchange, intermediate math"],
  ["`Double`", "never for amounts; fine for metrics"],
]
```

## money_basics.kt

```kotlin
import java.math.BigDecimal

fun main() {
    println(0.1 + 0.2)
    println(BigDecimal(0.1))
    println(0.1.toBigDecimal())
    println("0.1".toBigDecimal())

    val a = "2.0".toBigDecimal()
    val b = "2.00".toBigDecimal()
    println(a == b)
    println(a.compareTo(b) == 0)
    println(setOf(a, b).size)

    var total = a
    total + b
    println(total)
    total += b
    println(total)
}
```

```output
0.30000000000000004
0.1000000000000000055511151231257827021181583404541015625
0.1
0.1
false
true
2
2.0
4.00
```

```notes
5 = "The Double constructor inherits the error: the 0.1 that arrived crooked from base 2 becomes these 55 digits."
6 = "Kotlin's `Double.toBigDecimal()` goes through the Double's text, so it prints 0.1. It can't repair a sum that already drifted."
13 = "Two elements: `2.0` and `2.00` have different hashes. `sortedSetOf` uses compareTo and would keep 1."
16 = "The result is thrown away, and the compiler warns about it. `total += b` on a `var` stores the new object."
```

## armadilha.kt

{{quiz:c1-trap-2}}

## incidente-fechamento.log

{{quiz:c1-incident-2}}

# Money is not a float {track=python}

- A float stores fractions in base 2, so 0.1 never ends and 0.1 + 0.2 gives 0.30000000000000004.
- Balances in int cents, rates and intermediate math in a Decimal built from text.
- Decimal == looks at the value (2.0 == 2.00), but the text keeps the scale.

## ideia.md

```md
# Money is not a float
- A **float** stores fractions in base 2: 0.1 never ends, like 1/3 in decimal.
- Balances and entries: **int** cents. It is exact and fits a BIGINT.
- Rates, interest and intermediate math: **Decimal**, built from text: `Decimal("0.1")`.
- `Decimal * float` is refused: it raises TypeError, so the mistake shows early.
- Decimal is immutable: `total + x` without assigning does nothing.
```

```notes
2 = "A float's ruler is marked in powers of 2. One tenth falls on no mark."
3 = "A Python `int` does not overflow, but a BIGINT column has a limit: validate before saving."
```

```panel
kind = "table"
title = "Which type, for what"
header = ["Type", "Use it for"]
rows = [
  ["`int` cents", "balance, entry, payment amount"],
  ["`Decimal`", "rates, interest, exchange, intermediate math"],
  ["`float`", "never for amounts; fine for metrics"],
]
```

## money_basics.py

```python
from decimal import Decimal

print(0.1 + 0.2)
print(Decimal(0.1))
print(Decimal(str(0.1)))
print(Decimal("0.1"))

a = Decimal("2.0")
b = Decimal("2.00")
print(a == b, len({a, b}))
print(a, b)

try:
    Decimal("19.90") * 1.1
except TypeError as error:
    print(type(error).__name__)

total = a
total + b
print(total)
total += b
print(total)
```

```output
0.30000000000000004
0.1000000000000000055511151231257827021181583404541015625
0.1
0.1
True 1
2.0 2.00
TypeError
2.0
4.00
```

```notes
4 = "`Decimal(0.1)` copies the whole float, base 2 error included: those are the 55 digits."
5 = "`str(0.1)` is the float's short text and gives 0.1. It does not fix a sum that already drifted."
10 = "`2.0` and `2.00` are equal and hash alike: the set keeps just one."
19 = "The result is thrown away, with no warning. `total += b` keeps the new object."
```

## armadilha.py

{{quiz:c1-trap-3}}

## incidente-webhook.log

{{quiz:c1-incident-3}}

# Money is not a float64 {track=go}

- A float64 stores fractions in base 2, so 0.1 becomes a repeating fraction, and adding float64 variables holding 0.1 and 0.2 gives 0.30000000000000004.
- Balance as an int64 of cents; rates and intermediate math in big.Rat, created from a string.
- A *big.Rat is a pointer: == compares addresses, so I compare values with Cmp.

## ideia.md

```md
# Money is not a float64
- **float64** stores fractions in base 2: 0.1 repeats forever, like 1/3 in decimal.
- Balance and entry: an **int64** of cents. It's exact and fits in a BIGINT.
- Rate, interest and intermediate math: **big.Rat**, an exact fraction from math/big, created from a string with `SetString`.
- Compare values with `Cmp`. `==` on two *big.Rat looks at the pointers.
- A big.Rat method writes into its receiver: `total.Add(total, x)` changes total itself.
```

```notes
2 = "The float's ruler marks powers of 2. A tenth doesn't land on any mark."
3 = "int64 math wraps around silently on overflow. Go has no checked `+`: test the limit before adding."
```

## money_basics.go

```go
package main

import (
	"fmt"
	"math/big"
)

func main() {
	tenth, fifth := 0.1, 0.2
	fmt.Println(tenth + fifth)
	fmt.Println(0.1 + 0.2)
	fromFloat := new(big.Rat).SetFloat64(0.1)
	fmt.Println(fromFloat.FloatString(55))
	fromText, _ := new(big.Rat).SetString("0.1")
	fmt.Println(fromText.FloatString(1))

	a, _ := new(big.Rat).SetString("2.0")
	b, _ := new(big.Rat).SetString("2.00")
	fmt.Println(a == b)
	fmt.Println(a.Cmp(b) == 0)
	seen := map[*big.Rat]bool{a: true, b: true}
	fmt.Println(len(seen))
}
```

```output
0.30000000000000004
0.3
0.1000000000000000055511151231257827021181583404541015625
0.1
false
true
2
```

```notes
11 = "Literals are untyped constants, added exactly at compile time: this prints 0.3. The drift shows with float64 variables."
12 = "SetFloat64 keeps exactly what the float64 holds: 55 places of the crooked tenth."
21 = "A *big.Rat key is compared by pointer, so a and b are two keys."
```

## armadilha.go

{{quiz:c1-trap-4}}

## incidente-taxa-externa.log

{{quiz:c1-incident-4}}

# Money is not a number {track=js-ts}

- A number stores fractions in base 2, so 0.1 becomes a repeating fraction and 0.1 + 0.2 gives 0.30000000000000004.
- Balance as a bigint of cents; rates as an integer with a scale.
- An integer in a number is only exact up to 2^53 - 1: above that, neighbors blur together.

## ideia.md

```md
# Money is not a number
- A **number** stores fractions in base 2: 0.1 repeats forever, like 1/3 in decimal.
- Balance and entry: cents in a **bigint**. It's exact and fits in a BIGINT.
- Rate: an integer with a scale. 0.033% is `33n` over `100_000n`.
- Text becomes cents by reading the digits, never through `Number(text) * 100`.
- `bigint` and `number` don't mix in arithmetic: you get a TypeError.
```

```notes
2 = "A number's ruler marks powers of 2. A tenth doesn't land on any mark."
3 = "`bigint` has no ceiling like a number, but a BIGINT column does: validate before saving."
```

```panel
kind = "table"
title = "Which type, for what"
header = ["Type", "Use for"]
rows = [
  ["`bigint` of cents", "balance, entry, payment amount"],
  ["integer with a scale", "rate, interest, exchange, intermediate math"],
  ["`number`", "never for amounts; fine for metrics"],
]
```

## money_basics.ts

```typescript
console.log(0.1 + 0.2);
console.log((0.1).toFixed(20));
console.log(Number.MAX_SAFE_INTEGER);
console.log(2 ** 53 + 1);
console.log(9007199254740991n + 2n);

function cents(text: string): bigint {
  const m = /^(\d+)(?:\.(\d{1,2}))?$/.exec(text);
  if (!m) throw new Error("invalid amount: " + text);
  const rest = (m[2] ?? "").padEnd(2, "0");
  return BigInt(m[1]!) * 100n + BigInt(rest);
}

console.log(new Set(["2.0", "2.00"]).size);
const same = [cents("2.0"), cents("2.00")];
console.log(new Set(same).size);
```

```output
0.30000000000000004
0.10000000000000000555
9007199254740991
9007199254740992
9007199254740993n
2
1
```

```notes
2 = "`toFixed(20)` shows the stored value: 0.1 arrives crooked from base 2."
4 = "Past 2^53 - 1, a `number` skips integers: the last digit is lost with no error."
16 = "As `bigint`, 2.0 and 2.00 become the same 200 cents. As text, they are two entries."
```

## armadilha.ts

{{quiz:c1-trap-5}}

## incidente-recarga.log

{{quiz:c1-incident-5}}

# Money is not a double {track=csharp}

- A double stores fractions in base 2, so 0.1 has no exact form and 0.1 + 0.2 gives 0.30000000000000004.
- Keep balances as a long of cents, and do rates and intermediate math in decimal, which works in base 10.
- Comparing two decimals looks at the value, so 2.0m equals 2.00m, but the text keeps the places.

## ideia.md

```md
# Money is not a double
- A **double** stores fractions in base 2: 0.1 repeats forever, like 1/3 in decimal.
- Balance and entry: cents in a **long**. It's exact and fits in a BIGINT.
- Rate and intermediate math: **decimal**, written with an `m`, as in `0.1m`. It holds 28 to 29 significant digits.
- `decimal` and `double` don't mix: `total * 1.1` doesn't compile.
- A `decimal` is immutable: `decimal.Add(total, x)` returns a new value.
```

```notes
2 = "A double's ruler marks powers of 2. A tenth doesn't land on any mark."
3 = "A `long` of cents has a ceiling far above any balance, and it's the same size as a BIGINT column."
```

```panel
kind = "table"
title = "Which type, for what"
header = ["Type", "Use for"]
rows = [
  ["`long` of cents", "balance, entry, payment amount"],
  ["`decimal`", "rate, interest, exchange, intermediate math"],
  ["`double`", "never for amounts; fine for metrics"],
]
```

## MoneyBasics.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

Console.WriteLine(0.1 + 0.2);
Console.WriteLine(0.1m + 0.2m);
Console.WriteLine(new decimal(0.1));
Console.WriteLine((decimal)(0.1 + 0.2));
Console.WriteLine(0.1 + 0.2 == 0.3);

var a = 2.0m;
var b = 2.00m;
Console.WriteLine(a == b);
Console.WriteLine(new HashSet<decimal> { a, b }.Count);
Console.WriteLine($"{a} {b}");

var total = a;
decimal.Add(total, b);
Console.WriteLine(total);
total += b;
Console.WriteLine(total);
```

```output
0.30000000000000004
0.3
0.1000000000000000055511151231
0.3000000000000000444089209850
False
True
1
2.0 2.00
2.0
4.00
```

```notes
7 = "Built from a double, the decimal copies the double's error. In .NET 11 that goes for `new decimal` and the cast alike; earlier versions rounded to 15 digits."
14 = "2.0m and 2.00m are equal and have the same hash code: one element in the set."
18 = "The result is thrown away, and `total` stays 2.0."
```

## armadilha.cs

{{quiz:c1-trap-6}}

## incidente-pedido.log

{{quiz:c1-incident-6}}

# Round once, by the contract's rule

- Any math that creates decimal places needs an explicit scale and mode: divide without a scale on a repeating fraction throws ArithmeticException.
- HALF_UP builds up bias in a sum. HALF_EVEN takes the tie to the even digit and the bias disappears.
- The mode comes from the contract or the regulator, and I round once, at the end.

## ideia.md

```md
# A new decimal place needs a scale and a mode
- Division, rates, interest and exchange create decimal places: always state the **scale** and the **mode**.
- **HALF_UP** rounds every tie up and creates bias. **HALF_EVEN**, the banker's rounding, takes the tie to the even digit: 2.345 becomes 2.34 and 2.355 becomes 2.36.
- The mode comes from the **contract** or the regulator. I make it explicit, in one place, with a test.
- Round **once, at the end**: rounding at every step makes the error compound.
```

```notes
2 = "`UNNECESSARY` throws an exception if rounding is needed: good for validating input."
3 = "`DOWN` truncates toward zero. `FLOOR` goes down even on negatives: -2.345 becomes -2.35."
```

```panel
kind = "bars"
title = "Adding up 10,000 amounts with half a cent"
caption = "Exact sum: 500,000.00. The canteen that rounds every half cent up wins on every change."
unit = "R$"
items = [
  { label = "HALF_UP", value = 50.0, color = "erro", text = "+50.00" },
  { label = "HALF_EVEN", value = 0.0, color = "ok", text = "+0.00" },
]
```

## Rounding.java

```java
import java.math.*;
import java.util.List;
import static java.math.RoundingMode.*;

public class Rounding {
    static String r(String v, RoundingMode m) {
        var x = new BigDecimal(v);
        return x.setScale(2, m).toString();
    }

    public static void main(String[] args) {
        var cases = List.of("2.345", "2.355", "-2.345");
        for (var v : cases) {
            System.out.println(v
                + " UP=" + r(v, HALF_UP)
                + " EVEN=" + r(v, HALF_EVEN)
                + " DOWN=" + r(v, DOWN)
                + " FLOOR=" + r(v, FLOOR));
        }
        var ten = new BigDecimal("10");
        var three = new BigDecimal("3");
        try {
            ten.divide(three);
        } catch (ArithmeticException e) {
            var msg = e.getMessage();
            System.out.println(msg.split(";")[0]);
        }
        var q = ten.divide(three, 2, HALF_EVEN);
        System.out.println(q);
    }
}
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
Non-terminating decimal expansion
3.33
```

```notes
18 = "DOWN and FLOOR only part ways on negatives: -2.345 gives -2.34 with DOWN and -2.35 with FLOOR."
23 = "Without a scale, 10/3 never ends and throws an exception."
```

## incidente-parcelas.log

{{quiz:c2-incident-1}}

# Round once, by the contract's rule {track=kotlin}

- Any math that creates decimal places needs a scale and a mode: divide without them on a repeating fraction throws ArithmeticException.
- Kotlin's / on BigDecimal rounds with HALF_EVEN and keeps the left side's scale: handy, and an easy way to lose places.
- HALF_UP builds up bias in a sum. The mode comes from the contract or the regulator, and I round once, at the end.

## ideia.md

```md
# A new decimal place needs a scale and a mode
- Division, rates, interest and exchange create decimal places: always know the **scale** and the **mode**.
- **HALF_UP** rounds every tie up and creates bias. **HALF_EVEN**, the banker's rounding, takes the tie to the even digit: 2.345 becomes 2.34 and 2.355 becomes 2.36.
- `a / b` is `a.divide(b, RoundingMode.HALF_EVEN)`: the result has the **scale of `a`**.
- The mode comes from the **contract** or the regulator. I make it explicit, in one place, with a test.
- Round **once, at the end**: rounding at every step makes the error compound.
```

```notes
2 = "`UNNECESSARY` throws an exception if rounding is needed: good for validating input."
3 = "`DOWN` truncates toward zero. `FLOOR` goes down even on negatives: -2.345 becomes -2.35."
```

```panel
kind = "bars"
title = "Adding up 10,000 amounts with half a cent"
caption = "Exact sum: 500,000.00. The canteen that rounds every half cent up wins on every change."
unit = "R$"
items = [
  { label = "HALF_UP", value = 50.0, color = "erro", text = "+50.00" },
  { label = "HALF_EVEN", value = 0.0, color = "ok", text = "+0.00" },
]
```

## rounding.kt

```kotlin
import java.math.BigDecimal
import java.math.RoundingMode
import java.math.RoundingMode.*

fun r(v: String, mode: RoundingMode) =
    v.toBigDecimal().setScale(2, mode)

fun main() {
    for (v in listOf("2.345", "2.355", "-2.345")) {
        println("$v UP=${r(v, HALF_UP)}" +
            " EVEN=${r(v, HALF_EVEN)}" +
            " DOWN=${r(v, DOWN)}" +
            " FLOOR=${r(v, FLOOR)}")
    }
    val ten = "10".toBigDecimal()
    val three = "3".toBigDecimal()
    try {
        ten.divide(three)
    } catch (e: ArithmeticException) {
        println(e.message?.substringBefore(";"))
    }
    println(ten.divide(three, 2, HALF_EVEN))
    println(ten / three)
    println("10.00".toBigDecimal() / three)
}
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
Non-terminating decimal expansion
3.33
3
3.33
```

```notes
13 = "DOWN and FLOOR only part ways on negatives: -2.345 gives -2.34 with DOWN and -2.35 with FLOOR."
18 = "Without a scale, 10/3 never ends and throws an exception."
23 = "The operator keeps the scale of the left side: `10` has scale 0, so 10 / 3 gives 3."
```

## incidente-taxa.log

{{quiz:c2-incident-2}}

# Round once, by the contract's rule {track=python}

- Decimal cuts every operation to the context precision (28 digits): a repeating decimal raises nothing, and the cent comes from a quantize.
- HALF_UP builds up bias in a sum. HALF_EVEN, the context default, sends a tie to the even digit.
- The mode comes from the contract or the regulator, and I round once, at the end.

## ideia.md

```md
# A new decimal place needs a scale and a mode
- Division, rates, interest and exchange create places: always know the **scale** and the **mode**.
- **HALF_UP** rounds every tie up and creates bias. **HALF_EVEN**, the banker's, sends a tie to the even digit: 2.345 becomes 2.34 and 2.355 becomes 2.36.
- `x.quantize(Decimal("0.01"))` gives `x` the places of the model; with no `rounding=`, the context mode applies.
- The mode comes from the **contract** or the regulator. I keep it explicit, in one place, with a test.
- Round **once, at the end**: rounding at each step makes the error earn.
```

```notes
2 = "Turning on the context's `Inexact` trap makes any rounding raise: good for validating input."
3 = "`ROUND_DOWN` truncates towards zero. `ROUND_FLOOR` goes down even for negatives: -2.345 becomes -2.35."
```

```panel
kind = "bars"
title = "Adding 10,000 amounts with half a cent"
caption = "Exact sum: 500,000.00. A canteen that rounds every half cent up gains on each change."
unit = "R$"
items = [
  { label = "HALF_UP", value = 50.0, color = "erro", text = "+50.00" },
  { label = "HALF_EVEN", value = 0.0, color = "ok", text = "+0.00" },
]
```

## rounding.py

```python
from decimal import (
    ROUND_DOWN, ROUND_FLOOR, ROUND_HALF_EVEN,
    ROUND_HALF_UP, Decimal, Inexact, localcontext)

CENT = Decimal("0.01")


def r(v, mode):
    return Decimal(v).quantize(CENT, rounding=mode)


for v in ["2.345", "2.355", "-2.345"]:
    print(f"{v} UP={r(v, ROUND_HALF_UP)}"
          f" EVEN={r(v, ROUND_HALF_EVEN)}"
          f" DOWN={r(v, ROUND_DOWN)}"
          f" FLOOR={r(v, ROUND_FLOOR)}")

third = Decimal("10") / Decimal("3")
print(third)
print(third.quantize(CENT))
print(Decimal("2.665").quantize(CENT))
print(round(Decimal("2.665"), 2), round(2.665, 2))

with localcontext() as context:
    context.traps[Inexact] = True
    try:
        Decimal("2.665").quantize(CENT)
    except Inexact:
        print("would need rounding")
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
3.333333333333333333333333333
3.33
2.66
2.66 2.67
would need rounding
```

```notes
16 = "DOWN and FLOOR differ only for negatives: -2.345 gives -2.34 with DOWN and -2.35 with FLOOR."
19 = "10/3 never ends, and the context cuts it at 28 digits, with no exception."
22 = "`round` on a Decimal uses HALF_EVEN. The float 2.665 is already a hair above 2.665, so it goes up."
25 = "With the trap on, rounding raises `Inexact`."
```

## incidente-juros.log

{{quiz:c2-incident-3}}

# Round once, by the contract's rule {track=go}

- Any math that creates decimal places needs a scale and a mode: int64 division drops the remainder in silence.
- Half-up builds up bias in a sum. Half-even takes the tie to the even digit and the bias disappears.
- The mode comes from the contract or the regulator, and I round once, at the end.

## ideia.md

```md
# A new decimal place needs a scale and a mode
- Division, rates, interest and exchange create decimal places: always state the **scale** and the **mode**.
- **Half-up** rounds every tie away from zero and creates bias. **Half-even**, the banker's rounding, takes the tie to the even digit: 2.345 becomes 2.34 and 2.355 becomes 2.36.
- `big.Int.Divide` rounds a quotient with `big.Trunc`, `big.Floor`, `big.Round` (half-even) or `big.Ceil`. It has no half-up mode.
- The mode comes from the **contract** or the regulator. I make it explicit, in one place, with a test.
- Round **once, at the end**: rounding at every step makes the error compound.
```

```notes
2 = "With int64 money, the scale is the unit you picked: cents mean two places."
4 = "`big.Trunc` cuts toward zero. `big.Floor` goes down even on negatives."
```

## rounding.go

```go
package main

import (
	"fmt"
	"math/big"
)

func cents(c *big.Int) string {
	return new(big.Rat).SetFrac(c, big.NewInt(100)).FloatString(2)
}

func main() {
	for _, milli := range []int64{2345, 2355, -2345} {
		x := big.NewInt(milli)
		ten := big.NewInt(10)
		even, _ := new(big.Int).Divide(x, ten, nil, big.Round)
		down, _ := new(big.Int).Divide(x, ten, nil, big.Trunc)
		floor, _ := new(big.Int).Divide(x, ten, nil, big.Floor)
		value := big.NewRat(milli, 1000)
		fmt.Println(value.FloatString(3),
			"UP="+value.FloatString(2),
			"EVEN="+cents(even),
			"DOWN="+cents(down),
			"FLOOR="+cents(floor))
	}
	third := big.NewRat(10, 3)
	fmt.Println(third.RatString(), third.FloatString(2))
}
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
10/3 3.33
```

```notes
18 = "Trunc and Floor part ways only on negatives: -2.345 gives -2.34 with Trunc and -2.35 with Floor."
21 = "FloatString breaks ties away from zero, which is half-up: formatting is also a rounding."
27 = "A big.Rat keeps 10/3 exact. It only becomes a decimal in FloatString, which asks for the places."
```

## incidente-comissao.log

{{quiz:c2-incident-4}}

# Round once, by the contract's rule {track=js-ts}

- bigint division cuts the fraction off: the rounding mode is your own code, over the remainder.
- Half to even takes a tie to the even digit. A single rounding, at the end, with the contract's mode.
- toFixed rounds the binary value, not the decimal you typed.

## ideia.md

```md
# A new decimal place needs a scale and a mode
- Division, rates, interest and exchange create decimal places: always state the **scale** and the **mode**.
- **Half up** takes every tie away from zero and creates bias. **Half to even**, the banker's rounding, takes the tie to the even digit: 2.345 becomes 2.34 and 2.355 becomes 2.36.
- `bigint` division cuts toward zero: the mode comes from the quotient and the remainder, in one place, with a test.
- `toFixed` works on the binary value: `(1.005).toFixed(2)` gives "1.00".
- For display, `Intl.NumberFormat` has a `roundingMode` option and takes the decimal as text.
- Round **once, at the end**: rounding at every step makes the error compound.
```

```notes
2 = "The scale is the unit you store in: cents are two places."
4 = "Cutting toward zero is DOWN. FLOOR goes down even on negatives: -2.345 becomes -2.35."
```

## rounding.ts

```typescript
type Mode = "up" | "even" | "down" | "floor";

// d > 0: cut, then round the remainder only once
function divide(n: bigint, d: bigint, mode: Mode) {
  let q = n / d; // cuts toward zero
  const r = n % d;
  const sign = n < 0n ? -1n : 1n;
  const twice = 2n * r * sign;
  const odd = q % 2n !== 0n;
  if (mode === "floor" && r < 0n) q -= 1n;
  if (mode === "up" && twice >= d) q += sign;
  if (mode === "even"
      && (twice > d || (twice === d && odd)))
    q += sign;
  return q;
}

function text(c: bigint) {
  const s = c < 0n ? "-" : "";
  const a = c < 0n ? -c : c;
  const end = String(a % 100n).padStart(2, "0");
  return `${s}${a / 100n}.${end}`;
}

const cases = [2345n, 2355n, -2345n]; // thousandths
for (const v of cases) {
  const r = (m: Mode) => text(divide(v, 10n, m));
  console.log((Number(v) / 1000).toFixed(3)
    + " UP=" + r("up") + " EVEN=" + r("even")
    + " DOWN=" + r("down") + " FLOOR=" + r("floor"));
}
console.log(10n / 3n);
console.log(text(divide(1000n, 3n, "even")));
console.log((1.005).toFixed(2));
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
3n
3.33
1.00
```

```notes
30 = "DOWN and FLOOR only part ways on negatives: -2.345 gives -2.34 with DOWN and -2.35 with FLOOR."
32 = "10/3 in `bigint` gives 3: the remainder vanishes without a warning."
```

## incidente-estorno.log

{{quiz:c2-incident-5}}

# Round once, by the contract's rule {track=csharp}

- 10m / 3 throws nothing: the result is cut at 28 to 29 digits, and the cent comes from Math.Round with a stated mode.
- Math.Round with no mode sends a tie to the even digit; AwayFromZero is half up and builds a bias.
- Take the mode from the contract, and round a single time, at the end.

## ideia.md

```md
# A new decimal place needs a scale and a mode
- Say both: how many places, and which **MidpointRounding** mode.
- **AwayFromZero** takes a tie up on positive amounts. **ToEven** takes it to the even digit: 2.345 becomes 2.34 and 2.355 becomes 2.36.
- `Math.Round(x, 2)` with no mode is **ToEven**. The mode is the third argument.
- The rule comes from the **contract**, not from the engineer's taste.
- Round **once**, at the end. Intermediate math keeps all the digits.
- To get a whole number, the `(long)` cast drops the fraction, and `Convert.ToInt64` rounds it.
```

```notes
3 = "Over many ties, always going up piles up a cent after a cent. Going to even, the ups and downs cancel out."
4 = "`ToZero` just cuts. `ToNegativeInfinity` and `ToPositiveInfinity` don't wait for a tie: each goes toward its own side."
```

```panel
kind = "bars"
title = "Adding up 10,000 amounts with half a cent"
caption = "Exact sum: 500,000.00. Sending every half cent up adds a whole 50.00 to it."
unit = "R$"
items = [
  { label = "AwayFromZero", value = 50.0, color = "erro", text = "+50.00" },
  { label = "ToEven", value = 0.0, color = "ok", text = "+0.00" },
]
```

## Rounding.cs

```csharp
using System.Globalization;
using static System.MidpointRounding;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

foreach (var v in new[] { 2.345m, 2.355m, -2.345m })
{
    Console.WriteLine($"{v} UP={Math.Round(v, 2, AwayFromZero)}"
        + $" EVEN={Math.Round(v, 2, ToEven)}"
        + $" DOWN={Math.Round(v, 2, ToZero)}"
        + $" FLOOR={Math.Round(v, 2, ToNegativeInfinity)}");
}

var third = 10m / 3;
Console.WriteLine(third);
Console.WriteLine(Math.Round(third, 2, ToEven));
Console.WriteLine(Math.Round(2.665m, 2));
```

```output
2.345 UP=2.35 EVEN=2.34 DOWN=2.34 FLOOR=2.34
2.355 UP=2.36 EVEN=2.36 DOWN=2.35 FLOOR=2.35
-2.345 UP=-2.35 EVEN=-2.34 DOWN=-2.34 FLOOR=-2.35
3.3333333333333333333333333333
3.33
2.66
```

```notes
10 = "`ToZero` truncates toward zero, on both signs."
17 = "No mode given: the tie in 2.665 goes to the even digit, 6."
```

## incidente-recibo.log

{{quiz:c2-incident-6}}

# The leftover cent

- Rounding each share almost never adds up: 100.00 split in 3 gives 99.99.
- Largest remainder: I truncate to cents and give the missing cents to the shares with the largest remainder, with a fixed tie-break.
- I defend and test the invariant: the shares sum to the total, and each share is less than 1 cent from the ideal.

## ideia.md

```md
# The leftover cent
- Three friends, a 100.00 bill: 33.33 each and 1 cent is left over. Someone pays 33.34.
- **Largest remainder**: I truncate each share to cents and give the missing cents, one by one, to the shares with the largest remainder.
- The extra cent goes to a **fixed, documented** place: the 1st installment, the largest share or the house account. The audit redoes the math.
- It shows up in splits between merchants, installments, shipping and commission.
```

```notes
4 = "In Brazilian installment plans, the 1st or the last installment commonly absorbs the difference, as the contract says."
```

```panel
kind = "table"
title = "100.00 with weights 1, 1 and 1"
header = ["Share", "Ideal", "Rounded", "Largest remainder"]
rows = [
  ["1", "33.3333", "33.33", "33.34"],
  ["2", "33.3333", "33.33", "33.33"],
  ["3", "33.3333", "33.33", "33.33"],
  ["**Sum**", "100.00", "99.99", "100.00"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Split.java

```java
import java.math.BigDecimal;
import java.util.*;

public class Split {
    static long[] split(long total, long... weights) {
        int n = weights.length;
        long sum = Arrays.stream(weights).sum();
        long[] share = new long[n], rest = new long[n];
        long given = 0;
        for (int i = 0; i < n; i++) {
            long v = Math.multiplyExact(total, weights[i]);
            share[i] = v / sum;
            rest[i] = v % sum;
            given += share[i];
        }
        Integer[] order = new Integer[n];
        for (int i = 0; i < n; i++) order[i] = i;
        Arrays.sort(order,
            (a, b) -> Long.compare(rest[b], rest[a]));
        for (int k = 0; k < total - given; k++)
            share[order[k]]++;
        return share;
    }

    static String r(long[] a) {
        return Arrays.stream(a)
            .mapToObj(c -> BigDecimal.valueOf(c, 2))
            .toList().toString();
    }

    static boolean addsUp(long total, long[] weights) {
        long[] p = split(total, weights);
        long sum = Arrays.stream(weights).sum(), s = 0;
        for (int i = 0; i < p.length; i++) {
            double ideal = 1.0 * total * weights[i] / sum;
            if (Math.abs(p[i] - ideal) >= 1) return false;
            s += p[i];
        }
        return s == total;
    }

    public static void main(String[] args) {
        System.out.println(r(split(10_000, 1, 1, 1)));
        System.out.println(r(split(10_000, 50, 30, 20)));
        System.out.println(r(split(1_999, 85, 10, 5)));

        var rnd = new Random(3);
        boolean ok = true;
        for (int t = 0; t < 100_000; t++) {
            long total = rnd.nextInt(10_000_000);
            int n = 1 + rnd.nextInt(12);
            var weights = rnd.longs(n, 1, 1000);
            ok &= addsUp(total, weights.toArray());
        }
        var res = ok ? "ok" : "FAILED";
        System.out.println("100k splits: " + res);
    }
}
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100k splits: ok
```

```notes
18 = "Arrays.sort on objects is stable: on a remainder tie, the lowest index wins. That's the fixed tie-break."
47 = "Property test: draws 100k random cases and checks the invariant. It's the test I'd take to the project."
```

```kotlin name=split.kt
import java.math.BigDecimal
import kotlin.math.abs
import kotlin.random.Random

fun split(total: Long, weights: List<Long>): LongArray {
    val sum = weights.sum()
    val exact = weights.map {
        Math.multiplyExact(total, it)
    }
    val share = LongArray(weights.size) { exact[it] / sum }
    val order = weights.indices
        .sortedByDescending { exact[it] % sum }
    val left = (total - share.sum()).toInt()
    for (i in order.take(left)) share[i]++
    return share
}

fun show(a: LongArray) =
    a.map { BigDecimal.valueOf(it, 2) }

fun addsUp(total: Long, weights: List<Long>): Boolean {
    val share = split(total, weights)
    val sum = weights.sum()
    val close = weights.indices.all {
        val ideal = 1.0 * total * weights[it] / sum
        abs(share[it] - ideal) < 1
    }
    return close && share.sum() == total
}

fun main() {
    println(show(split(10_000, listOf(1L, 1, 1))))
    println(show(split(10_000, listOf(50L, 30, 20))))
    println(show(split(1_999, listOf(85L, 10, 5))))

    val rnd = Random(3)
    val ok = (1..100_000).all {
        val total = rnd.nextLong(10_000_000)
        val weights = List(rnd.nextInt(1, 13)) {
            rnd.nextLong(1, 1000)
        }
        addsUp(total, weights)
    }
    val res = if (ok) "ok" else "FAILED"
    println("100k splits: $res")
}
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100k splits: ok
```

```notes
12 = "`sortedByDescending` is stable: on a remainder tie, the lowest index wins. That's the fixed tie-break."
37 = "Property test: draws 100k random cases and checks the invariant. It's the test I'd take to the project."
```

```python name=split.py
import random
from decimal import Decimal


def split(total, weights):
    whole = sum(weights)
    cuts = [divmod(total * w, whole) for w in weights]
    part = [q for q, _ in cuts]
    order = sorted(range(len(weights)),
                   key=lambda i: cuts[i][1],
                   reverse=True)
    for i in order[:total - sum(part)]:
        part[i] += 1
    return part


def show(parts):
    money = [str(Decimal(c).scaleb(-2)) for c in parts]
    return "[" + ", ".join(money) + "]"


def holds(total, weights):
    parts = split(total, weights)
    whole = sum(weights)
    close = all(
        abs(part * whole - total * weight) < whole
        for part, weight in zip(parts, weights))
    return close and sum(parts) == total


print(show(split(10_000, [1, 1, 1])))
print(show(split(10_000, [50, 30, 20])))
print(show(split(1_001, [40, 35, 25])))

draw = random.Random(3)
ok = True
for _ in range(100_000):
    total = draw.randrange(10_000_000)
    n = draw.randint(1, 12)
    weights = [draw.randrange(1, 1000) for _ in range(n)]
    ok &= holds(total, weights)
result = "ok" if ok else "FAILED"
print(f"100 thousand splits: {result}")
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[4.01, 3.50, 2.50]
100 thousand splits: ok
```

```notes
9 = "`sorted` is stable, even with `reverse=True`: on a tie of remainders the lowest index wins. That is the fixed tie-break."
26 = "The invariant uses only integers: each part is less than 1 cent from the ideal."
37 = "Property test: draws 100 thousand cases and checks the invariant. It is the test I would take to the project."
```

```go name=split.go
package main

import (
	"cmp"
	"fmt"
	"math"
	"math/big"
	"math/rand/v2"
	"slices"
)

func split(total int64, weights []int64) []int64 {
	var sum, given int64
	for _, w := range weights {
		sum += w
	}
	share := make([]int64, len(weights))
	rest := make([]int64, len(weights))
	order := make([]int, len(weights))
	for i, w := range weights {
		share[i] = total * w / sum
		rest[i] = total * w % sum
		given += share[i]
		order[i] = i
	}
	slices.SortStableFunc(order, func(a, b int) int {
		return cmp.Compare(rest[b], rest[a])
	})
	for _, i := range order[:total-given] {
		share[i]++
	}
	return share
}

func show(a []int64) []string {
	var out []string
	for _, c := range a {
		out = append(out, big.NewRat(c, 100).FloatString(2))
	}
	return out
}

func addsUp(total int64, weights []int64) bool {
	var sum, s int64
	for _, w := range weights {
		sum += w
	}
	share := split(total, weights)
	for i, w := range weights {
		ideal := float64(total) * float64(w) / float64(sum)
		if math.Abs(float64(share[i])-ideal) >= 1 {
			return false
		}
		s += share[i]
	}
	return s == total
}

func main() {
	fmt.Println(show(split(10_000, []int64{1, 1, 1})))
	fmt.Println(show(split(10_000, []int64{50, 30, 20})))
	fmt.Println(show(split(1_999, []int64{85, 10, 5})))

	rnd := rand.New(rand.NewPCG(3, 3))
	ok := true
	for range 100_000 {
		total := rnd.Int64N(10_000_000)
		weights := make([]int64, 1+rnd.IntN(12))
		for i := range weights {
			weights[i] = 1 + rnd.Int64N(999)
		}
		ok = addsUp(total, weights) && ok
	}
	res := "ok"
	if !ok {
		res = "FAILED"
	}
	fmt.Println("100k splits:", res)
}
```

```output
[33.34 33.33 33.33]
[50.00 30.00 20.00]
[16.99 2.00 1.00]
100k splits: ok
```

```notes
26 = "SortStableFunc keeps the original order on a remainder tie, so the lowest index wins. That's the fixed tie-break."
66 = "Property test: draws 100k random cases and checks the invariant. It's the test I'd take to the project."
```

```typescript name=split.ts
function split(total: bigint, weights: bigint[]) {
  const sum = weights.reduce((s, w) => s + w, 0n);
  const part = weights.map((w) => (total * w) / sum);
  const rest = weights.map((w) => (total * w) % sum);
  const given = part.reduce((s, p) => s + p, 0n);
  const order = weights.map((_, i) => i).sort(
    (a, b) => Number(rest[b]! - rest[a]!));
  for (let k = 0; k < Number(total - given); k++)
    part[order[k]!]! += 1n;
  return part;
}

function text(parts: bigint[]) {
  const one = (c: bigint) =>
    `${c / 100n}.${String(c % 100n).padStart(2, "0")}`;
  return "[" + parts.map(one).join(", ") + "]";
}

function adds(total: bigint, weights: bigint[]) {
  const p = split(total, weights);
  const sum = weights.reduce((s, w) => s + w, 0n);
  let s = 0n;
  for (let i = 0; i < p.length; i++) {
    const d = p[i]! * sum - total * weights[i]!;
    if (d >= sum || d <= -sum) return false;
    s += p[i]!;
  }
  return s === total;
}

console.log(text(split(10_000n, [1n, 1n, 1n])));
console.log(text(split(10_000n, [50n, 30n, 20n])));
console.log(text(split(1_999n, [85n, 10n, 5n])));

let seed = 3;
const draw = (n: number) => {
  seed = (seed * 48271) % 2147483647;
  return seed % n;
};
let ok = true;
for (let t = 0; t < 100_000; t++) {
  const total = BigInt(draw(10_000_000));
  const weights = Array.from(
    { length: 1 + draw(12) },
    () => BigInt(1 + draw(999)));
  ok &&= adds(total, weights);
}
console.log("100k splits: " + (ok ? "ok" : "FAILED"));
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100k splits: ok
```

```notes
6 = "`sort` is stable: on a remainder tie, the lowest index wins. That's the fixed tie-break."
35 = "Property test: draws 100k cases, with a fixed seed, and checks the invariant."
```

```csharp name=Split.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");

Console.WriteLine(Show(Split(10_000, [1, 1, 1])));
Console.WriteLine(Show(Split(10_000, [50, 30, 20])));
Console.WriteLine(Show(Split(1_999, [85, 10, 5])));

var draw = new Random(3);
var ok = true;
for (var t = 0; t < 100_000; t++)
{
    long total = draw.Next(10_000_000);
    var weights = new long[draw.Next(1, 13)];
    for (var i = 0; i < weights.Length; i++)
        weights[i] = draw.Next(1, 1000);
    ok &= Holds(total, weights);
}
Console.WriteLine("100k splits: " + (ok ? "ok" : "FAILED"));

static long[] Split(long total, long[] weights)
{
    var sum = weights.Sum();
    var exact = weights.Select(w => checked(total * w)).ToArray();
    var share = exact.Select(e => e / sum).ToArray();
    var order = Enumerable.Range(0, weights.Length)
        .OrderByDescending(i => exact[i] % sum);
    foreach (var i in order.Take((int)(total - share.Sum())))
        share[i]++;
    return share;
}

string Show(long[] shares) =>
    "[" + string.Join(", ",
        shares.Select(c => (c / 100m).ToString("F2", culture))) + "]";

static bool Holds(long total, long[] weights)
{
    var share = Split(total, weights);
    var sum = weights.Sum();
    var close = share.Zip(weights,
        (s, w) => Math.Abs(s * sum - total * w) < sum);
    return close.All(x => x) && share.Sum() == total;
}
```

```output
[33.34, 33.33, 33.33]
[50.00, 30.00, 20.00]
[16.99, 2.00, 1.00]
100k splits: ok
```

```notes
17 = "Property test: draws 100k cases, with a fixed seed, and checks the invariant."
27 = "`OrderByDescending` is stable: on a remainder tie, the lowest index wins. That's the fixed tie-break."
```

# An amount has a currency, and the edge brings the double back

- An amount without a currency is a loose number: the Money record refuses to add different currencies.
- Each currency has its own decimal places (EUR 2, JPY 0, KWD 3): I use getDefaultFractionDigits, never a fixed × 100.
- In the API the amount goes as an integer in the minor unit plus the currency, and in the database as NUMERIC or BIGINT, never FLOAT.

## ideia.md

```md
# An amount has a currency
- **Money** = amount in the minor unit + currency, together in a record.
- Each currency has its own decimal places. Ask the currency, never assume 2.
- Different currencies don't add up: Money refuses.
- Too many decimal places too: 10.005 in EUR is refused.
```

```panel
kind = "table"
title = "Decimal places per currency"
header = ["Currency", "Places"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## Currencies.java

```java
import java.math.*;
import java.util.Currency;
import static java.math.RoundingMode.UNNECESSARY;

public class Currencies {
    record Money(long cents, Currency currency) {
        static Money of(String amount, String code) {
            var c = Currency.getInstance(code);
            int places = c.getDefaultFractionDigits();
            var v = new BigDecimal(amount)
                .setScale(places, UNNECESSARY);
            var un = v.movePointRight(places);
            return new Money(un.longValueExact(), c);
        }

        Money plus(Money o) {
            if (!currency.equals(o.currency))
                throw new IllegalArgumentException(
                    "different currencies");
            long s = Math.addExact(cents, o.cents);
            return new Money(s, currency);
        }

        public String toString() {
            int places = currency.getDefaultFractionDigits();
            return BigDecimal.valueOf(cents, places)
                + " " + currency.getCurrencyCode();
        }
    }

    static void attempt(String label, Runnable r) {
        try {
            r.run();
        } catch (RuntimeException e) {
            var msg = e.getMessage();
            System.out.println(label + ": " + msg);
        }
    }

    public static void main(String[] args) {
        System.out.println(Money.of("1500", "JPY")
            + " · " + Money.of("12.345", "KWD"));
        attempt("10.005 EUR",
            () -> Money.of("10.005", "EUR"));
        attempt("EUR + BRL",
            () -> Money.of("10", "EUR")
                .plus(Money.of("10", "BRL")));
    }
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: Rounding necessary
EUR + BRL: different currencies
```

```notes
11 = "UNNECESSARY refuses 10.005 in EUR: rounding would be silently losing money."
13 = "longValueExact overflows instead of truncating."
```

## incidente-iene.log

{{quiz:c4-incident-1}}

## bordas.md

```md
# At the edge, the double comes back
- In the **API** (Application Programming Interface), the amount goes as an integer in the minor unit plus the currency: `{"amount": 1999, "currency": "BRL"}`.
- A **JSON** (JavaScript Object Notation) number like `19.99` becomes a double in JavaScript and, without configuration, in Jackson too.
- In the database, `NUMERIC` or a `BIGINT` of cents, with the currency in a column next to it. In **JPA** (Jakarta Persistence API), `BigDecimal` with explicit precision and scale.
```

```panel
kind = "table"
title = "At the edge"
header = ["Layer", "Do", "Never"]
rows = [
  ["JSON", "integer `amount` + `currency`, or a string", "the number 19.99"],
  ["Jackson", "`USE_BIG_DECIMAL_FOR_FLOATS`", "DTO with `double`"],
  ["Database", "`NUMERIC(19,4)` or `BIGINT` + currency", "`FLOAT`"],
  ["JPA", "`@Column(precision = 19, scale = 4)` or `@Embeddable Money`", "`Double` in the entity"],
]
```

# An amount has a currency, and the edge brings the Double back {track=kotlin}

- An amount without a currency is a loose number: the Money data class refuses to add different currencies.
- Each currency has its own decimal places (EUR 2, JPY 0, KWD 3): I use defaultFractionDigits, never a fixed × 100.
- In the API the amount goes as an integer in the minor unit plus the currency, and in the database as NUMERIC or BIGINT, never FLOAT.

## ideia.md

```md
# An amount has a currency
- **Money** = amount in the minor unit + currency, together in a data class.
- Each currency has its own decimal places. Ask the currency, never assume 2.
- `operator fun plus` lets `a + b` check the currencies: Money refuses to mix them.
- Too many decimal places too: 10.005 in EUR is refused.
```

```panel
kind = "table"
title = "Decimal places per currency"
header = ["Currency", "Places"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## currencies.kt

```kotlin
import java.math.BigDecimal
import java.math.RoundingMode.UNNECESSARY
import java.util.Currency

data class Money(val cents: Long, val currency: Currency) {
    operator fun plus(other: Money): Money {
        require(currency == other.currency) {
            "different currencies"
        }
        val sum = Math.addExact(cents, other.cents)
        return copy(cents = sum)
    }

    override fun toString(): String {
        val places = currency.defaultFractionDigits
        return BigDecimal.valueOf(cents, places)
            .toString() + " " + currency.currencyCode
    }

    companion object {
        fun of(amount: String, code: String): Money {
            val currency = Currency.getInstance(code)
            val places = currency.defaultFractionDigits
            val units = amount.toBigDecimal()
                .setScale(places, UNNECESSARY)
                .movePointRight(places)
            return Money(units.longValueExact(), currency)
        }
    }
}

fun attempt(label: String, block: () -> Unit) {
    try {
        block()
    } catch (e: RuntimeException) {
        println("$label: ${e.message}")
    }
}

fun main() {
    val yen = Money.of("1500", "JPY")
    val dinar = Money.of("12.345", "KWD")
    println("$yen · $dinar")
    attempt("10.005 EUR") { Money.of("10.005", "EUR") }
    attempt("EUR + BRL") {
        Money.of("10", "EUR") + Money.of("10", "BRL")
    }
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: Rounding necessary
EUR + BRL: different currencies
```

```notes
25 = "UNNECESSARY refuses 10.005 in EUR: rounding would be silently losing money."
27 = "longValueExact throws on overflow instead of truncating."
```

## incidente-centavo.log

{{quiz:c4-incident-2}}

## bordas.md

```md
# At the edge, the Double comes back
- In the **API** (Application Programming Interface), the amount goes as an integer in the minor unit plus the currency: `{"amount": 1999, "currency": "BRL"}`.
- A **JSON** (JavaScript Object Notation) number like `19.99` becomes a double in JavaScript and, without configuration, in Jackson too.
- With **kotlinx.serialization**, declare the DTO property as `val amount: Long`. BigDecimal has no built-in serializer: send a String or write your own.
- In the database, `NUMERIC` or a `BIGINT` of cents, with the currency in a column next to it. In **Exposed**, `decimal("amount", 19, 4)`.
```

```panel
kind = "table"
title = "At the edge"
header = ["Layer", "Do", "Never"]
rows = [
  ["JSON", "integer `amount` + `currency`, or a string", "the number 19.99"],
  ["DTO", "`Long`, or `String` turned into `BigDecimal`", "a `Double` property"],
  ["Jackson", "`USE_BIG_DECIMAL_FOR_FLOATS`", "DTO with `Double`"],
  ["Database", "`NUMERIC(19,4)` or `BIGINT` + currency", "`FLOAT`"],
  ["Exposed", "`decimal(\"amount\", 19, 4)`", "`double(\"amount\")`"],
]
```

# An amount has a currency, and the edge brings the float back {track=python}

- An amount with no currency is a loose number: the Money dataclass refuses to add different currencies.
- Each currency has its decimal places (EUR 2, JPY 0, KWD 3): I keep them in a table, never a fixed × 100.
- In the API the amount travels as an integer in the minor unit plus the currency, and in the database as NUMERIC or BIGINT, never FLOAT.

## ideia.md

```md
# An amount has a currency
- **Money** = amount in minor units + currency, together in a dataclass.
- Each currency has its decimal places. The standard library has no such table: I keep it.
- With `__add__`, `a + b` checks the currencies: Money refuses to mix them.
- Too many places too: 10.005 in EUR is refused.
```

```panel
kind = "table"
title = "Places per currency"
header = ["Currency", "Places"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## currencies.py

```python
from dataclasses import dataclass
from decimal import Decimal

PLACES = {"EUR": 2, "BRL": 2, "JPY": 0, "KWD": 3}


@dataclass(frozen=True)
class Money:
    cents: int
    currency: str

    @classmethod
    def of(cls, amount, currency):
        units = Decimal(amount).scaleb(PLACES[currency])
        if units != units.to_integral_value():
            raise ValueError("too many places")
        return cls(int(units), currency)

    def __add__(self, other):
        if self.currency != other.currency:
            raise ValueError("different currencies")
        total = self.cents + other.cents
        return Money(total, self.currency)

    def __str__(self):
        places = PLACES[self.currency]
        amount = Decimal(self.cents).scaleb(-places)
        return f"{amount} {self.currency}"


def attempt(label, action):
    try:
        action()
    except ValueError as error:
        print(f"{label}: {error}")


print(Money.of("1500", "JPY"), "·",
      Money.of("12.345", "KWD"))
attempt("10.005 EUR",
        lambda: Money.of("10.005", "EUR"))
attempt("EUR + BRL",
        lambda: Money.of("10", "EUR")
        + Money.of("10", "BRL"))
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: too many places
EUR + BRL: different currencies
```

```notes
14 = "`scaleb` moves the decimal point without going through a float."
15 = "A fraction of a cent is left: refusing beats rounding in silence."
```

## incidente-importacao.log

{{quiz:c4-incident-3}}

## bordas.md

```md
# At the edge, the float comes back
- In the **API** (Application Programming Interface), the amount travels as an integer in the minor unit plus the currency: `{"amount": 1999, "currency": "BRL"}`.
- A **JSON** (JavaScript Object Notation) number such as `19.99` becomes a double in JavaScript and, with no setup, a float in Python's `json`.
- `json.loads(body, parse_float=Decimal)` hands the number over as a Decimal. For writing, `json.dumps` refuses a Decimal: send `str(amount)`.
- In the database, `NUMERIC` or `BIGINT` cents, with the currency in a column beside it. In **SQLAlchemy**, `Numeric(19, 4)`.
```

```panel
kind = "table"
title = "At the edge"
header = ["Layer", "Do", "Never"]
rows = [
  ["JSON", "integer `amount` + `currency`, or a string", "the number 19.99"],
  ["DTO", "`int`, or a `Decimal` read from a string", "a `float` field"],
  ["`json`", "`parse_float=Decimal`", "a `float` along the way"],
  ["Database", "`NUMERIC(19,4)` or `BIGINT` + currency", "`FLOAT`"],
  ["SQLAlchemy", "`Numeric(19, 4)`", "`Float`"],
]
```

# An amount has a currency, and the edge brings the float64 back {track=go}

- An amount without a currency is a loose number: Money's Add refuses different currencies.
- Each currency has its own decimal places (EUR 2, JPY 0, KWD 3): Go's standard library has no currency table, so I keep one, never a fixed × 100.
- In the API the amount goes as an integer in the minor unit plus the currency, and in the database as NUMERIC or BIGINT, never FLOAT.

## ideia.md

```md
# An amount has a currency
- **Money** = amount in the minor unit + currency, together in a struct.
- Each currency has its own decimal places. Look them up by currency code, never assume 2.
- Different currencies don't add up: Add returns an error.
- Too many decimal places too: 10.005 in EUR is refused.
```

## currencies.go

```go
package main

import (
	"errors"
	"fmt"
	"math/big"
)

var places = map[string]int{
	"EUR": 2, "BRL": 2, "JPY": 0, "KWD": 3,
}

type Money struct {
	Units    int64
	Currency string
}

func pow10(n int) int64 {
	unit := int64(1)
	for range n {
		unit *= 10
	}
	return unit
}

func Parse(amount, code string) (Money, error) {
	n, ok := places[code]
	if !ok {
		return Money{}, errors.New("unknown currency")
	}
	v, ok := new(big.Rat).SetString(amount)
	if !ok {
		return Money{}, errors.New("not a number")
	}
	v.Mul(v, big.NewRat(pow10(n), 1))
	if !v.IsInt() || !v.Num().IsInt64() {
		return Money{}, fmt.Errorf("more than %d places", n)
	}
	return Money{v.Num().Int64(), code}, nil
}

func (m Money) Add(o Money) (Money, error) {
	if m.Currency != o.Currency {
		return Money{}, errors.New("different currencies")
	}
	return Money{m.Units + o.Units, m.Currency}, nil
}

func (m Money) String() string {
	n := places[m.Currency]
	value := big.NewRat(m.Units, pow10(n))
	return value.FloatString(n) + " " + m.Currency
}

func main() {
	yen, _ := Parse("1500", "JPY")
	dinar, _ := Parse("12.345", "KWD")
	fmt.Println(yen, "·", dinar)
	if _, err := Parse("10.005", "EUR"); err != nil {
		fmt.Println("10.005 EUR:", err)
	}
	eur, _ := Parse("10", "EUR")
	brl, _ := Parse("10", "BRL")
	if _, err := eur.Add(brl); err != nil {
		fmt.Println("EUR + BRL:", err)
	}
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: more than 2 places
EUR + BRL: different currencies
```

```notes
27 = "The ok catches a code missing from the table: without it the map would answer with a zero value."
36 = "IsInt refuses 10.005 in EUR: rounding would be silently losing money."
```

## incidente-zerado.log

{{quiz:c4-incident-4}}

## bordas.md

```md
# At the edge, the float64 comes back
- In the **API** (Application Programming Interface), the amount goes as an integer in the minor unit plus the currency: `{"amount": 1999, "currency": "BRL"}`.
- **encoding/json** puts a **JSON** (JavaScript Object Notation) number like `19.99` into a float64 when the target is `any`. An int64 field refuses it with an error.
- If a decimal has to arrive whole, take it as a string, or call `UseNumber` on the decoder and read a `json.Number`.
- In the database, `NUMERIC` or a `BIGINT` of cents, with the currency in a column next to it. With **pgx**, scan the BIGINT into an int64.
```

# An amount has a currency, and the edge brings the number back {track=js-ts}

- An amount without a currency is a loose number: the sum refuses different currencies.
- Each currency has its own decimal places (EUR 2, JPY 0, KWD 3): I use the ISO 4217 table, never a fixed × 100.
- In the API the amount goes as an integer in the minor unit plus the currency, and in the database as NUMERIC or BIGINT, never FLOAT.

## ideia.md

```md
# An amount has a currency
- **Money** = amount in the minor unit, a `bigint`, plus the currency, together in one type.
- Each currency has its own decimal places. Take them from the ISO 4217 table, never assume 2.
- Different currencies don't add up: the sum function refuses.
- Too many decimal places too: 10.005 in EUR is refused.
```

```panel
kind = "table"
title = "Decimal places per currency"
header = ["Currency", "Places"]
rows = [
  ["EUR", "2"],
  ["BRL", "2"],
  ["JPY", "0"],
  ["KWD", "3"],
]
```

## currencies.ts

```typescript
type Money = { minor: bigint; currency: string };

const PLACES: Record<string, number> =
  { EUR: 2, BRL: 2, JPY: 0, KWD: 3 };
function places(code: string) {
  const n = PLACES[code];
  if (n === undefined) throw new Error(code);
  return n;
}

function of(value: string, code: string): Money {
  const n = places(code);
  const [int = "", frac = ""] = value.split(".");
  if (frac.length > n)
    throw new Error("too many places for " + code);
  const minor = BigInt(int + frac.padEnd(n, "0"));
  return { minor, currency: code };
}

function plus(a: Money, b: Money): Money {
  if (a.currency !== b.currency)
    throw new Error("different currencies");
  return { ...a, minor: a.minor + b.minor };
}

function text(m: Money) {
  const n = places(m.currency);
  const s = String(m.minor).padStart(n + 1, "0");
  const cut = s.length - n;
  const value = n === 0 ? s
    : s.slice(0, cut) + "." + s.slice(cut);
  return value + " " + m.currency;
}

function attempt(label: string, f: () => unknown) {
  try {
    f();
  } catch (e) {
    if (e instanceof Error)
      console.log(label + ": " + e.message);
  }
}

console.log(text(of("1500", "JPY"))
  + " · " + text(of("12.345", "KWD")));
attempt("10.005 EUR", () => of("10.005", "EUR"));
attempt("EUR + BRL",
  () => plus(of("10", "EUR"), of("10", "BRL")));
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: too many places for EUR
EUR + BRL: different currencies
```

```notes
4 = "The ISO 4217 table (or the provider's). `Intl` is for display: its places are not the minor unit."
15 = "Refusing beats rounding in silence: 10.005 in EUR would lose money."
16 = "`BigInt` reads the digits as text: the amount never goes through a `number`."
```

## incidente-exportacao.log

{{quiz:c4-incident-5}}

## bordas.md

```md
# At the edge, the number comes back
- In the **API** (Application Programming Interface), the amount goes as an integer in the minor unit plus the currency: `{"amount": 1999, "currency": "BRL"}`.
- `JSON.parse` hands a **JSON** (JavaScript Object Notation) number over as a `number`: `19.99` arrives in binary.
- `JSON.stringify` refuses a `bigint` with a TypeError: send a large amount as a string and read it with `BigInt`.
- In the database, `NUMERIC` or a `BIGINT` of cents, with the currency in a column next to it.
```

```panel
kind = "table"
title = "At the edge"
header = ["Layer", "Do", "Never"]
rows = [
  ["JSON", "integer `amount` + `currency`, or a string", "the number 19.99"],
  ["DTO", "`bigint` read from a string or a checked integer", "a `number` field with a fraction"],
  ["Database", "`NUMERIC(19,4)` or `BIGINT` + currency", "`FLOAT`"],
]
```

# An amount has a currency, and the edge brings the double back {track=csharp}

- An amount without a currency is a loose number: the sum refuses different currencies.
- Each currency has its own decimal places (EUR 2, JPY 0, KWD 3): I keep a table by ISO 4217 code, never a fixed × 100.
- In the API the amount goes as an integer in the minor unit plus the currency, and in the database as NUMERIC or BIGINT, never a floating-point column.

## ideia.md

```md
# An amount has a currency
- Amount and **currency** travel together in one type, such as `record Money`.
- Adding euro to real is an error, not a conversion.
- .NET has no currency type with its places: keep a table by **ISO 4217** code.
- Refuse input with more places than the currency has: silent rounding hides a bug in the sender.
```

```notes
2 = "A record compares by value: two amounts are equal only if number and currency both match."
```

```panel
kind = "table"
title = "Decimal places by currency"
header = ["Currency", "Places", "1 unit in the minor unit"]
rows = [
  ["EUR", "2", "100"],
  ["BRL", "2", "100"],
  ["JPY", "0", "1"],
  ["KWD", "3", "1000"],
]
```

## Currencies.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

Console.WriteLine($"{Money.Of("1500", "JPY")} · {Money.Of("12.345", "KWD")}");
Attempt("10.005 EUR", () => Money.Of("10.005", "EUR"));
Attempt("EUR + BRL", () => Money.Of("10", "EUR") + Money.Of("10", "BRL"));

static void Attempt(string label, Func<Money> make)
{
    try
    {
        make();
    }
    catch (ArgumentException e)
    {
        Console.WriteLine($"{label}: {e.Message}");
    }
}

record Money(long Cents, string Currency)
{
    static readonly Dictionary<string, int> Places =
        new() { ["EUR"] = 2, ["BRL"] = 2, ["JPY"] = 0, ["KWD"] = 3 };

    static decimal Unit(string code)
    {
        var unit = 1m;
        for (var i = 0; i < Places[code]; i++) unit *= 10;
        return unit;
    }

    public static Money Of(string amount, string code)
    {
        var minor = decimal.Parse(amount, CultureInfo.InvariantCulture)
            * Unit(code);
        if (minor != decimal.Truncate(minor))
            throw new ArgumentException("too many decimal places");
        return new Money((long)minor, code);
    }

    public static Money operator +(Money a, Money b)
    {
        if (a.Currency != b.Currency)
            throw new ArgumentException("different currencies");
        return new Money(checked(a.Cents + b.Cents), a.Currency);
    }

    public override string ToString() =>
        (Cents / Unit(Currency)).ToString($"F{Places[Currency]}",
            CultureInfo.InvariantCulture) + " " + Currency;
}
```

```output
1500 JPY · 12.345 KWD
10.005 EUR: too many decimal places
EUR + BRL: different currencies
```

```notes
24 = "The table is the source of the places. A code that isn't in it throws, instead of assuming 2."
37 = "A third place in EUR is refused, not rounded away."
```

## incidente-dinar.log

{{quiz:c4-incident-6}}

## bordas.md

```md
# At the edge, the double comes back
- In the **API** (Application Programming Interface), the amount goes as an integer in the minor unit plus the currency: `{"amount": 1999, "currency": "BRL"}`.
- A **JSON** (JavaScript Object Notation) number becomes a `double` in a JavaScript client: `19.99` arrives in binary.
- With **System.Text.Json**, declare the property as `decimal`, which is read from the text of the number. Never `double`.
- In the database, `NUMERIC(19,4)` or a `BIGINT` of cents, with the currency in a column next to it.
- With **EF Core** (Entity Framework Core), state the column's size: `HasPrecision(19, 4)`.
```

```panel
kind = "table"
title = "At the edge"
header = ["Layer", "Do", "Never"]
rows = [
  ["JSON", "integer `amount` + `currency`", "the number 19.99"],
  ["DTO", "`long` of cents, or `decimal`", "a `double` property"],
  ["Database", "`NUMERIC(19,4)` or `BIGINT` + currency", "`double precision` or `real`"],
]
```


# Deeper: interest, spreadsheet and exchange

- Simple interest is one calculation and a setScale at the end. For compound interest, the MathContext fixes the intermediate precision.
- A difference against the spreadsheet: compare the rule before the code and a sample before the total.
- An exchange rate is a historical fact: I store the rate, the source and the moment, and never recalculate with today's rate.

## juros.md

```md
# Interest: one calculation, one rounding
- **Simple**: principal × daily rate × days, and one `setScale` at the end.
- **Compound**: principal × (1 + rate)^n. Rounding every day makes the error compound.
- `pow` without a limit creates endless decimal places. The **MathContext** fixes the intermediate precision: `DECIMAL128` gives 34 digits.
- **Precision** is the total number of digits. **Scale** is the places after the decimal point, and it only applies to the result.
- **Exchange** is a historical fact: store source and target currency, rate, rate source and time.
```

```notes
2 = "The rate comes in as a String or from the database as NUMERIC, never through a double."
6 = "The ledger posts both legs, and the difference goes to an FX gain or loss account."
```

## Interest.java

```java
import java.math.*;

public class Interest {
    public static void main(String[] args) {
        var principal = new BigDecimal("1234.56");
        var rate = new BigDecimal("0.00033"); // per day
        int days = 47;

        var simple = principal.multiply(rate)
            .multiply(BigDecimal.valueOf(days))
            .setScale(2, RoundingMode.HALF_EVEN);
        var factor = BigDecimal.ONE.add(rate);
        var pow = factor.pow(days, MathContext.DECIMAL128);
        var compound = principal.multiply(pow)
            .subtract(principal)
            .setScale(2, RoundingMode.HALF_EVEN);
        System.out.println("simple:   " + simple);
        System.out.println("compound: " + compound);
        System.out.println("scale without MathContext: "
            + factor.pow(days).scale());
    }
}
```

```output
simple:   19.15
compound: 19.29
scale without MathContext: 235
```

```notes
11 = "The mode comes from the contract, not from the engineer."
```

## incidente-planilha.txt

{{quiz:c5-incident-1}}

# Deeper: interest, spreadsheet and exchange {track=kotlin}

- Simple interest is one calculation and a setScale at the end. For compound interest, the MathContext fixes the intermediate precision.
- A difference against the spreadsheet: compare the rule before the code and a sample before the total.
- An exchange rate is a historical fact: I store the rate, the source and the moment, and never recalculate with today's rate.

## juros.md

```md
# Interest: one calculation, one rounding
- **Simple**: `principal * rate * days.toBigDecimal()`, and one `setScale` at the end.
- **Compound**: principal × (1 + rate)^n. Rounding every day makes the error compound.
- `*` adds up the scales, and `pow` without a limit creates endless decimal places. The **MathContext** fixes the intermediate precision: `DECIMAL128` gives 34 digits.
- **Precision** is the total number of digits. **Scale** is the places after the decimal point, and it only applies to the result.
- **Exchange** is a historical fact: store source and target currency, rate, rate source and time.
```

```notes
2 = "The rate comes in as a String or from the database as NUMERIC, never through a double."
6 = "The ledger posts both legs, and the difference goes to an FX gain or loss account."
```

## interest.kt

```kotlin
import java.math.BigDecimal
import java.math.MathContext.DECIMAL128
import java.math.RoundingMode.HALF_EVEN

fun main() {
    val principal = "1234.56".toBigDecimal()
    val rate = "0.00033".toBigDecimal() // per day
    val days = 47

    val simple = (principal * rate * days.toBigDecimal())
        .setScale(2, HALF_EVEN)
    val factor = BigDecimal.ONE + rate
    val power = factor.pow(days, DECIMAL128)
    val compound = (principal * power - principal)
        .setScale(2, HALF_EVEN)
    println("simple:   $simple")
    println("compound: $compound")
    println("scale without MathContext: " +
        factor.pow(days).scale())
}
```

```output
simple:   19.15
compound: 19.29
scale without MathContext: 235
```

```notes
11 = "The mode comes from the contract, not from the engineer."
```

## incidente-relatorio.txt

{{quiz:c5-incident-2}}

# Deeper: interest, spreadsheet and exchange {track=python}

- Simple interest is one calculation and one quantize at the end. With compound interest, the context precision limits the intermediate digits.
- A difference against the spreadsheet: compare the rule before the code and a sample before the total.
- Exchange is a historical fact: I store rate, source and moment, and never recalculate with today's rate.

## juros.md

```md
# Interest: one calculation, one rounding
- **Simple**: `principal * rate * days`, and one `quantize` at the end.
- **Compound**: principal × (1 + rate)^n. Rounding each day makes the error earn.
- `*` adds up places, up to the **context** limit: 28 digits by default. `localcontext(prec=34)` changes it only inside the block.
- **Precision** is the total number of digits. **Scale** is the places after the point, and only enters the result.
- **Exchange** is a historical fact: store source, target, rate, source of the quote and time.
```

```notes
2 = "The rate comes in as text or from the database as NUMERIC, never through a float."
6 = "The ledger posts both legs, and the difference goes to an exchange gain or loss account."
```

## interest.py

```python
from decimal import (
    ROUND_HALF_EVEN, Decimal, getcontext, localcontext)

CENT = Decimal("0.01")
principal = Decimal("1234.56")
rate = Decimal("0.00033")  # per day
days = 47

simple = principal * rate * days
factor = (1 + rate) ** days
compound = principal * factor - principal
for name, interest in [("simple:  ", simple),
                       ("compound:", compound)]:
    final = interest.quantize(CENT, ROUND_HALF_EVEN)
    print(name, final)

print("default precision:", getcontext().prec)
print("factor places:", -factor.as_tuple().exponent)
with localcontext(prec=1000):
    exact = (1 + rate) ** days
    print("places uncut:", -exact.as_tuple().exponent)
```

```output
simple:   19.15
compound: 19.29
default precision: 28
factor places: 27
places uncut: 235
```

```notes
14 = "The mode comes from the contract, not from the engineer."
19 = "With precision to spare, the exact power would have 235 places."
```

## incidente-saldo.log

{{quiz:c5-incident-3}}

# Deeper: interest, spreadsheet and exchange {track=go}

- Simple interest is one calculation and one rounding at the end. For compound interest, big.Rat stays exact and its digits keep growing.
- A difference against the spreadsheet: compare the rule before the code and a sample before the total.
- An exchange rate is a historical fact: I store the rate, the source and the moment, and never recalculate with today's rate.

## juros.md

```md
# Interest: one calculation, one rounding
- **Simple**: principal × daily rate × days, and one rounding at the end.
- **Compound**: principal × (1 + rate)^n. Rounding every day makes the error compound.
- A big.Rat is exact: each multiplication makes numerator and denominator longer. There is no precision limit to choose, but size and cost grow with the days.
- The **scale** is the places after the decimal point, and it only applies to the result.
- **Exchange** is a historical fact: store source and target currency, rate, rate source and time.
```

```notes
2 = "The rate comes in as a string or from the database as NUMERIC, never through a float64."
6 = "The ledger posts both legs, and the difference goes to an FX gain or loss account."
```

## interest.go

```go
package main

import (
	"fmt"
	"math/big"
)

func cents(v *big.Rat) string {
	x := new(big.Rat).Mul(v, big.NewRat(100, 1))
	q, _ := new(big.Int).Divide(
		x.Num(), x.Denom(), nil, big.Round)
	r := new(big.Rat).SetFrac(q, big.NewInt(100))
	return r.FloatString(2)
}

func main() {
	principal := big.NewRat(123456, 100)
	rate := big.NewRat(33, 100_000) // per day
	days := 47

	simple := new(big.Rat).Mul(principal, rate)
	simple.Mul(simple, big.NewRat(int64(days), 1))

	factor := new(big.Rat).Add(big.NewRat(1, 1), rate)
	power := big.NewRat(1, 1)
	for range days {
		power.Mul(power, factor)
	}
	compound := new(big.Rat).Mul(principal, power)
	compound.Sub(compound, principal)

	fmt.Println("simple:  ", cents(simple))
	fmt.Println("compound:", cents(compound))
	fmt.Println("digits in the denominator:",
		len(power.Denom().String()))
}
```

```output
simple:   19.15
compound: 19.29
digits in the denominator: 236
```

```notes
10 = "The one rounding, on the result. The mode comes from the contract, not from the engineer."
```

## incidente-acumulo.txt

{{quiz:c5-incident-4}}

# Deeper: interest, spreadsheet and exchange {track=js-ts}

- Simple interest is one calculation and one rounding. For compound interest, bigint keeps the exact power until the end.
- A difference against the spreadsheet: compare the rule before the code and a sample before the total.
- An exchange rate is a historical fact: I store the rate, the source and the moment, and never recalculate with today's rate.

## juros.md

```md
# Interest: one calculation, one rounding
- **Simple**: principal × daily rate × days, and one rounding at the end.
- **Compound**: principal × (1 + rate)^n. Rounding every day makes the error compound.
- With `bigint`, `**` is exact: the number and the scale grow every day, and so does the cost.
- **Scale** is the places after the decimal point, and it only applies to the result.
- **Exchange** is a historical fact: store source and target currency, rate, rate source and time.
```

```notes
2 = "The rate comes in as text or from the database as NUMERIC, never through a `number`."
6 = "The ledger posts both legs, and the difference goes to an FX gain or loss account."
```

## interest.ts

```typescript
// half to even, for positive values only
function halfEven(n: bigint, d: bigint) {
  const q = n / d;
  const twice = 2n * (n % d);
  const up = twice > d
    || (twice === d && q % 2n === 1n);
  return up ? q + 1n : q;
}

const principal = 123456n; // cents
const rate = 33n; // per day: 33 over the scale
const scale = 100_000n;
const days = 47n;

const simple = halfEven(
  principal * rate * days, scale);
const factor = (scale + rate) ** days;
const base = scale ** days;
const compound = halfEven(
  principal * (factor - base), base);

const text = (c: bigint) =>
  `${c / 100n}.${String(c % 100n).padStart(2, "0")}`;
console.log("simple:   " + text(simple));
console.log("compound: " + text(compound));
console.log("digits of the divisor: "
  + String(base).length);
```

```output
simple:   19.15
compound: 19.29
digits of the divisor: 236
```

```notes
19 = "The mode comes from the contract, not from the engineer."
```

## incidente-projecao.log

{{quiz:c5-incident-5}}

# Deeper: interest, spreadsheet and exchange {track=csharp}

- Simple interest is one calculation and one Math.Round. For compound interest, multiply in decimal, one day at a time.
- A difference against the spreadsheet: compare the rule before the code and a sample before the total.
- An exchange rate is a historical fact: I store the rate, the source and the moment, and never recalculate with today's rate.

## juros.md

```md
# Interest: one calculation, one rounding
- **Simple**: principal × daily rate × days, and one `Math.Round` at the end.
- **Compound**: principal × (1 + rate)^n. Rounding every day makes the error compound.
- `Math.Pow` takes and returns `double`: for money, multiply the `decimal` in a loop.
- A `decimal` holds 28 to 29 significant digits; places beyond that are rounded away in silence.
- **Precision** is the total number of digits. **Scale** is the places after the decimal point.
- **Exchange** is a historical fact: store source and target currency, rate, rate source and time.
```

```notes
2 = "The rate comes in as text or from the database as NUMERIC, never through a `double`."
7 = "The ledger posts both legs, and the difference goes to an FX gain or loss account."
```

## Interest.cs

```csharp
using System.Globalization;

CultureInfo.CurrentCulture = CultureInfo.GetCultureInfo("en-US");

var principal = 1234.56m;
var rate = 0.00033m; // per day
var days = 47;

var simple = Math.Round(principal * rate * days, 2,
    MidpointRounding.ToEven);

var factor = 1m;
for (var day = 0; day < days; day++)
    factor *= 1 + rate;
var compound = Math.Round(principal * factor - principal, 2,
    MidpointRounding.ToEven);

Console.WriteLine($"simple:   {simple}");
Console.WriteLine($"compound: {compound}");
Console.WriteLine($"factor scale: {factor.Scale}");
```

```output
simple:   19.15
compound: 19.29
factor scale: 28
```

```notes
14 = "Each multiplication adds places until the type is full, and from there on it rounds."
```

## incidente-prazo.log

{{quiz:c5-incident-6}}
