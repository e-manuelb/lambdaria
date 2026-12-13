+++
title = "Numbers, strings and control flow"
npc = "Master Dalva Arredonda"
hello = [
  "Come in. Python lets you write a number as big as you like, and it will not tell you when your sums go quietly wrong.",
  "Let's look at the numbers, the strings and the turns a program takes, and at the traps that sit in each.",
]
after = "Well done. A program is as honest as its numbers, so choose the right type for each one."

[techniques.decimal-for-money]
name = "`Decimal` for money, never `float`"
desc = "A `float` cannot hold most decimal fractions exactly, so sums drift by a cent. Build a `Decimal` from a string and keep money in it."

[techniques.is-none-for-missing]
name = "`is None` for \"missing\", not truthiness"
desc = "`if not x` is true for `0`, `\"\"` and `[]` as well as `None`. Test absence with `is None` and let a real zero through."

[techniques.floor-division-and-modulo]
name = "`//` and `%` round toward the floor"
desc = "`//` rounds down toward minus infinity, and `%` follows it, so `-7 // 2` is -4 and `-1 % 10` is 9. Check for a negative index before you use it."

[techniques.match-for-data-shape]
name = "`match` for the shape of data"
desc = "`match` tests the shape of a value, such as a list of two items or an `int`, and binds names in the same step. Finish with `case _` for the rest."
+++

# Numbers

- An `int` never overflows: it grows as big as memory allows.
- `/` always gives a `float`, and a `float` is a binary fraction, so `0.1 + 0.2` is not `0.3`.

## ideia.md

```md
# Numbers
- An `int` has no fixed size. `2 ** 100` is exact and nothing wraps around: the number just takes more memory.
- `/` always gives a `float`, even for `6 / 3`, which is `2.0`. `//` divides and gives a whole number.
- A `float` is a 64-bit IEEE 754 number, a binary fraction. `0.1` is stored as the nearest one, a hair above a tenth.
- So `0.1 + 0.2 == 0.3` is `False`. Compare with `math.isclose`, never with `==`.
- `round(x)` sends a tie to the even neighbor: `round(0.5)` is 0 and `round(2.5)` is 2.
- `round(2.675, 2)` is 2.67, not 2.68, because the stored value is a hair below 2.675.
- See the Python docs, "Floating-Point Arithmetic: Issues and Limitations".
```

```notes
2 = "No overflow: Python grows the number instead."
5 = "The error is in the stored value, not in the addition."
```

## big_ints.py

```python
big = 2 ** 100
print(big)
print(big + 1 - big)
print(type(big).__name__)
print(7 / 2)
print(type(7 / 2).__name__)
print(7 // 2)
```

```output
1267650600228229401496703205376
1
int
3.5
float
3
```

```notes
1 = "A hundred bits wide, with no fixed width and no wrap."
2 = "Adding one and taking it away gives back exactly 1."
5 = "`/` is true division: a `float`, even when the numbers divide evenly."
7 = "`//` gives the whole number."
```

## float_limits.py

```python
import math

print(0.1 + 0.2)
print(0.1 + 0.2 == 0.3)
print(f"{0.1:.20f}")
print(math.isclose(0.1 + 0.2, 0.3))
print(round(0.5), round(1.5), round(2.5))
print(round(2.675, 2))
```

```output
0.30000000000000004
False
0.10000000000000000555
True
0 2 2
2.67
```

```notes
3 = "The sum is a hair above 0.3."
5 = "Twenty digits show what is really stored for 0.1."
6 = "`isclose` accepts a tiny gap."
8 = "The stored 2.675 is just below the tie, so it rounds down."
```

## incidente-soma.log

{{quiz:c1-incident-1}}

# Floor division and exact values

- `//` rounds down and `%` is what is left, so a negative number floors.
- `Decimal` built from a string holds money exactly.

## ideia.md

```md
# Floor division and exact values
- `//` rounds down toward minus infinity, and `%` is the rest, so `a == (a // b) * b + a % b` always holds.
- `-7 // 2` is -4, not -3, and `-7 % 2` is 1. With a negative divisor, `%` takes its sign.
- `divmod(a, b)` gives both at once. For `-1 // 10` and `-1 % 10` you get -1 and 9: an index below zero turns into a page that does not exist.
- A habit from languages that truncate toward zero misleads here. In Python the floor rules.
- Money is never a `float`. Build a `Decimal` from a string: `Decimal("0.10")`. `Decimal(0.1)` copies the float's error.
- `Decimal` adds exactly, and `quantize(Decimal("0.01"))` rounds to cents.
- `Fraction(1, 3)` is an exact ratio, with no decimals.
- See the Python docs, "decimal" and "fractions".
```

```notes
3 = "Floor, not truncate: -4, and a remainder of 1."
4 = "This is where a negative index goes wrong."
6 = "The string holds the exact digits. A `float` was already rounded."
7 = "Sums stay exact. `quantize` picks the number of decimals."
```

## floor_div.py

```python
print(7 // 2, 7 % 2)
print(-7 // 2, -7 % 2)
print(7 // -2, 7 % -2)
print(divmod(-7, 2))
page_size = 10
print(-1 // page_size, -1 % page_size)
```

```output
3 1
-4 1
-4 -1
(-4, 1)
-1 9
```

```notes
2 = "Floors to -4 and leaves 1."
3 = "A negative divisor gives a negative remainder."
4 = "Quotient and remainder in one call."
6 = "Below zero: page -1, slot 9."
```

## money.py

```python
from decimal import Decimal
from fractions import Fraction

total = 0.0
exact = Decimal("0")
for _ in range(10):
    total += 0.1
    exact += Decimal("0.10")
print(total)
print(exact)
print(Decimal(0.1))
print(Decimal("2.675").quantize(Decimal("0.01")))
print(Fraction(1, 3) + Fraction(1, 6))
```

```output
0.9999999999999999
1.00
0.1000000000000000055511151231257827021181583404541015625
2.68
1/2
```

```notes
4 = "A `float` total."
5 = "A `Decimal` total, built from a string."
9 = "Ten times 0.1 is not 1.0 as a `float`."
10 = "The `Decimal` is exactly 1.00."
11 = "A `float` copied into a `Decimal` keeps its whole error."
```

## incidente-pagina.log

{{quiz:c2-incident-1}}

## armadilha-decimal.py

{{quiz:c2-trap-1}}

# str, bool and None

- A `str` is indexed from 0, sliced, and cannot be changed.
- Every value is true or false in an `if`.
- `None` means "nothing here", and `is None` asks for it.

## ideia.md

```md
# str, bool and None
- A `str` is indexed from 0. `word[-1]` is the last character and `word[2:5]` a slice: from 2 up to, not including, 5.
- A `str` is immutable. `word[0] = "l"` raises a `TypeError`, and `upper()` returns a new string.
- `bool` has `True` and `False`. Any value has a truth value: `0`, `0.0`, `""`, `[]` and `None` are false, most others true, and `"0"` is true.
- `None` is the value for "nothing here". There is only one, so ask `is None`.
- `if not stock:` is true for `0` and for `None` alike, so it cannot tell "zero" from "missing".
- Use `is None` when absence is the question, and plain truthiness only when every empty value means the same.
- `==` can be redefined by a class. `is` asks if it is the very same object, and for `None` that is what you want.
- See the Python docs, "Built-in Types".
```

```notes
3 = "A string is a value you cannot edit in place."
6 = "The check that mixes up zero and missing."
7 = "Say what you mean: absent, or just empty."
```

```panel
kind = "table"
title = "Truth values"
header = ["Value", "In an `if`"]
rows = [
  ["`0`, `0.0`", "false"],
  ["`\"\"`, `[]`", "false"],
  ["`None`", "false"],
  ["`\"0\"`, `[0]`", "true"],
]
```

## text_basics.py

```python
word = "Lambdaria"
print(word[0], word[-1], word[2:5])
print(word.upper(), word)
try:
    word[0] = "l"
except TypeError as error:
    print(error)
print(bool(0), bool(""), bool([]), bool("0"), bool(None))
```

```output
L a mbd
LAMBDARIA Lambdaria
'str' object does not support item assignment
False False False True False
```

```notes
2 = "Index 0, index -1 and the slice 2 to 4."
3 = "`upper()` makes a new string. The original stays."
5 = "Changing a character in place is refused."
8 = "Only `\"0\"` is true: it is text, not a zero."
```

## missing.py

```python
def describe(stock):
    if not stock:
        return "unknown"
    return f"{stock} in stock"


def describe_exact(stock):
    if stock is None:
        return "unknown"
    return f"{stock} in stock"


print(describe(0))
print(describe_exact(0))
print(describe_exact(None))
print(None == 0, None is None)
```

```output
unknown
0 in stock
unknown
False True
```

```notes
2 = "True for `0` too."
8 = "Only `None` takes this branch."
13 = "A stock of zero is reported as unknown."
14 = "Exact: zero stays zero."
16 = "`None` is not `0`, and `is` finds the one `None`."
```

## incidente-desconto.log

{{quiz:c3-incident-1}}

## armadilha-quantidade.py

{{quiz:c3-trap-1}}

# Control flow and match

- `if` and `elif` pick a branch, `for` and `while` repeat.
- A loop's `else` runs when no `break` happened.
- `match` tests the shape of a value.

## ideia.md

```md
# Control flow and match
- `if`, `elif` and `else` pick one branch. A block is the indented lines after the colon.
- `for n in range(3)` walks 0, 1 and 2: the end is out. `while` repeats while its condition holds.
- `break` leaves the loop. A loop's `else` runs only when the loop ended without a `break`.
- `match` compares a value with patterns from the top and runs the first one that fits.
- A literal pattern matches an equal value. A sequence pattern such as `["go", direction]` matches a list of two items and binds the second.
- `*items` collects the rest, `int(code)` checks the type and binds the value, and `_` matches anything.
- A `str` is never taken for a sequence pattern, so `"go"` does not match `["g", "o"]`.
- See the Python docs, "More Control Flow Tools", and PEP 636, the pattern matching tutorial.
```

```notes
3 = "`range` stops before its end."
4 = "The `else` belongs to the loop, not to an `if`."
5 = "The order of the cases is the order of the tests."
7 = "A class pattern: type check and bind in one step."
```

## flow.py

```python
def grade(score):
    if score >= 90:
        return "gold"
    elif score >= 50:
        return "silver"
    return "bronze"


for step in range(3):
    print(step, end=" ")
print()
tries = 0
while tries < 10:
    tries += 1
    if tries * tries > 20:
        break
print("stopped at", tries)
for number in [4, 6, 8]:
    if number % 2:
        print("odd found")
        break
else:
    print("all even")
print(grade(95), grade(50), grade(10))
```

```output
0 1 2 
stopped at 5
all even
gold silver bronze
```

```notes
4 = "`elif` is checked only if the first test failed."
9 = "0, 1, 2: three steps."
13 = "A `while` with a stop condition."
16 = "Leaves the loop at once."
22 = "No `break` happened, so the `else` runs."
```

## shapes.py

```python
def read(command):
    match command:
        case "quit":
            return "bye"
        case ["go", direction]:
            return f"walk {direction}"
        case ["take", *items]:
            return f"take {len(items)}"
        case int(code):
            return f"code {code}"
        case _:
            return "unknown"


for item in ["quit", ["go", "north"], ["take", "key", "map"], 7, 3.5]:
    print(read(item))
```

```output
bye
walk north
take 2
code 7
unknown
```

```notes
5 = "Two items, the first equal to \"go\"."
7 = "`*items` takes any number of items after the first."
9 = "Matches an `int` and binds it to `code`."
11 = "`_` is the case for everything else."
```

## incidente-pagina-final.log

{{quiz:c4-incident-1}}

# Extra: what an unbounded int costs

- A bigger `int` takes more memory and more time.
- `str()` of a huge `int` has a digit limit.
- The limit guards a service against a hostile number.

## ideia.md

```md
# What an unbounded int costs
- An `int` is stored in chunks, so a bigger number takes more memory. On a 64-bit build, `sys.getsizeof` says 28 bytes for `1` and 160 for `2 ** 1000`.
- Arithmetic on huge numbers is slower too: multiplying two numbers of n digits takes more than n steps.
- No overflow does not mean no limit: growth can eat memory or time on input nobody checked.
- Turning an `int` into text, or text into an `int`, has a cap. Past 4300 digits, `str()` and `int()` raise a `ValueError`.
- The cap protects a service from a request with a million-digit number. `sys.get_int_max_str_digits()` reads it.
- `sys.set_int_max_str_digits` raises it, which is safe only for numbers you trust.
- See the Python docs, "Built-in Types", on the integer string conversion length limitation.
```

```notes
2 = "Cost grows with the size of the number."
5 = "The limit is on the text, not on the `int`."
7 = "Raise it only for trusted input."
```

## int_cost.py

```python
import sys

print(sys.getsizeof(1))
print(sys.getsizeof(2 ** 100))
print(sys.getsizeof(2 ** 1000))
total = 1
for factor in range(1, 26):
    total *= factor
print(total)
```

```output
28
40
160
15511210043330985984000000
```

```notes
3 = "A small `int`: 28 bytes."
5 = "A thousand bits: 160 bytes."
8 = "The product of 1 to 25 passes 64 bits and stays exact."
```

## int_limit.py

```python
import sys

big = 10 ** 5000
print(sys.get_int_max_str_digits())
try:
    print(len(str(big)))
except ValueError as error:
    print(error)
print(big.bit_length())
```

```output
4300
Exceeds the limit (4300 digits) for integer string conversion; use sys.set_int_max_str_digits() to increase the limit
16610
```

```notes
4 = "The default cap."
6 = "5000 digits is over the cap."
8 = "The error says what to change."
9 = "The `int` itself is fine: 16610 bits."
```
