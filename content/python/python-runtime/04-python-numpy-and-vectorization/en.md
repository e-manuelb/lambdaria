+++
title = "Data with NumPy"
npc = "Structural Engineer Dario Matriz"
hello = [
  "Adding a million numbers in a Python loop is carrying bricks one at a time.",
  "NumPy brings a full cart. Just check the `dtype` before you fill it.",
]
after = "One operation on the whole array, the right type, and be careful with every slice you write to."

[techniques.vectorize-instead-of-looping]
name = "Vectorize instead of looping"
desc = "Apply the operation to the whole array; the loop runs in C, not in the interpreter."

[techniques.watch-the-dtype]
name = "Watch the `dtype`"
desc = "Fixed-size integers wrap around without an error and floats round. Check the type before adding."

[techniques.slices-are-views]
name = "A slice of an array is a view"
desc = "An array slice uses the same memory. Writing to it changes the original; use `.copy()` to split."
+++

# Arrays, dtype and shape

- An `ndarray` holds items of one type, the `dtype`.
- `shape` gives the size of each axis.

## ideia.md

```md
# Arrays, dtype and shape
- NumPy is an array library. Install it with `pip install numpy` or `uv add numpy` and import it as `np`.
- A list holds references to any objects. An `ndarray` holds the values side by side, all of the same `dtype`, such as `int64` or `float64`.
- `shape` is a tuple with the size of each axis. In a matrix, `(rows, columns)`. `ndim` is the number of axes and `size` the number of items.
- If the values mix integers and decimals, NumPy picks a type that holds them all.
- Access uses a comma between axes: `grades[1, 2]`. A single index returns the row. Outside the shape, `IndexError`.
- See the NumPy docs, "NumPy: the absolute basics for beginners" and "Data types".
```

```notes
3 = "One type."
4 = "A tuple, one per axis."
```

## shape.py

```python
import numpy as np

grades = np.array([[7, 8, 9], [5, 6, 10]])
print(grades.shape, grades.ndim, grades.size)
print(grades.dtype, grades.nbytes)
print(grades[1, 2], grades[0])

prices = np.array([1.5, 2])
print(prices, prices.dtype)
```

```output
(2, 3) 2 6
int64 48
10 [7 8 9]
[1.5 2. ] float64
```

```notes
4 = "Six items in two rows."
5 = "8 bytes per item."
8 = "The 2 becomes `2.`."
```

# Vectorized operations

- The operation applies to the whole array, with no Python loop.
- Broadcasting combines compatible shapes.

## ideia.md

```md
# Vectorized operations
- `prices * 1.5` multiplies each item. There is a loop, but it runs inside NumPy, in C, without returning to the interpreter for each item.
- That is vectorizing. Calling a Python function for each element does the opposite: it pays the interpreter on every turn.
- `sum`, `mean` and `max` are vectorized too. `axis=0` walks the rows and returns one value per column; `axis=1`, one per row.
- Broadcasting: shapes are compared from the last axis to the first. Sizes must be equal, or one of them must be 1 or missing. Otherwise, `ValueError`.
- `a *= 2` writes into the same array. `a = a * 2` creates another one, and the old one goes away only when nothing uses it: for a moment there are two.
- See the NumPy docs, "Broadcasting".
```

```notes
5 = "Shapes from the end."
6 = "Two copies alive."
```

## vector.py

```python
import numpy as np

prices = np.array([10.0, 20.0, 30.0])
print(prices * 1.5)

table = np.array([[1, 2, 3], [4, 5, 6]])
print(table + np.array([10, 20, 30]))
print(table.sum(axis=0), table.sum(axis=1))
```

```output
[15. 30. 45.]
[[11 22 33]
 [14 25 36]]
[5 7 9] [ 6 15]
```

```notes
4 = "Three multiplications, one line."
7 = "The vector applies to each row."
```

## calls.py

```python
import numpy as np

calls = 0


def double(x):
    global calls
    calls += 1
    return x * 2


values = np.arange(1000)
slow = [double(v) for v in values]
print(calls)

calls = 0
fast = double(values)
print(calls, fast[:3])
```

```output
1000
1 [0 2 4]
```

```notes
13 = "A thousand Python calls."
17 = "One call for the whole array."
```

## doubled_memory_incident.log

{{quiz:c2-incident-1}}

# Fixed-size types

- An `int32` wraps around without a word.
- Floats round; compare with a tolerance.

## ideia.md

```md
# Fixed-size types
- Python's `int` grows as needed. NumPy integers have a fixed size: an `int8` goes only up to 127 and an `int32` up to 2147483647.
- Past that, arithmetic between arrays wraps around to negative, with no exception.
- Summing an `int32` array uses a larger accumulator by default. If you ask for `dtype=np.int32`, it wraps too.
- `float64` and `float32` round. `float32` has about 7 digits: above 16 million, adding 1 may change nothing.
- Compare decimals with `np.isclose`. For money, use integer cents in a wide type, such as `int64`.
- See the NumPy docs, "Data types".
```

```notes
3 = "No error."
5 = "Few digits."
```

## overflow.py

```python
import numpy as np

cents = np.array([2_000_000_000, 2_000_000_000], dtype=np.int32)
print(cents + cents)
print(cents.sum())
print(cents.sum(dtype=np.int32))
print(2_000_000_000 + 2_000_000_000)
```

```output
[-294967296 -294967296]
4000000000
-294967296
4000000000
```

```notes
4 = "It wrapped."
5 = "Larger accumulator."
7 = "Python's `int` does not overflow."
```

## floats.py

```python
import numpy as np

parts = np.array([0.1, 0.2, 0.3])
print(parts.sum(), parts.sum() == 0.6)
print(np.isclose(parts.sum(), 0.6))

big = np.float32(16_777_216)
print(big + np.float32(1) == big)
```

```output
0.6000000000000001 False
True
True
```

```notes
4 = "Almost 0.6."
8 = "The 1 is lost."
```

## total_trap.py

{{quiz:c3-trap-1}}

## negative_total_incident.log

{{quiz:c3-incident-1}}

# Views and copies

- A basic slice shares the memory.
- Indexing by list or mask makes a copy.

## ideia.md

```md
# Views and copies
- With a list, `items[:2]` creates another list. With an array, a slice is a view: the same data, seen from another angle.
- Writing to the view changes the original. That saves memory and is fast, but it surprises.
- Indexing with a list of positions, `a[[0, 1]]`, or with a mask, `a[a > 25]`, returns a copy. But `.view()` and, when it can, `.ravel()` return views.
- `np.shares_memory(a, b)` tells whether two arrays use the same memory. `.copy()` splits them for good.
- A function that receives an array and writes to a slice changes the caller's data.
- See the NumPy docs, "Copies and views".
```

```notes
3 = "A slice does not copy."
4 = "These copy."
```

## views.py

```python
import numpy as np

stock = np.array([10, 20, 30, 40])
head = stock[:2]
head[0] = 99
print(stock, np.shares_memory(stock, head))

picked = stock[[0, 1]]
picked[0] = 0
print(stock[0])

high = stock[stock > 25]
print(np.shares_memory(stock, high))
```

```output
[99 20 30 40] True
99
False
```

```notes
5 = "Changes the original."
8 = "A copy: the original stays."
```

## in_place.py

```python
import numpy as np

a = np.ones(3)
before = a
a *= 2
print(before is a, before)

a = a * 2
print(before is a, before, a)
```

```output
True [2. 2. 2.]
False [2. 2. 2.] [4. 4. 4.]
```

```notes
5 = "Same array."
8 = "A new array."
```

## centering_trap.py

{{quiz:c4-trap-1}}

## changed_report_incident.log

{{quiz:c4-incident-1}}

# Going deeper: tables and contiguous memory

- pandas, Polars and Arrow handle tables of columns.
- Contiguous memory and C loops explain the speed.

## ideia.md

```md
# Going deeper: tables and contiguous memory
- An array stores its bytes in sequence. The `strides` say how many bytes to jump to move one step on each axis.
- `a.T`, the transpose, only swaps the steps: it moves no data.
- Data kept together uses the processor cache well, and the C loop creates no Python object per item.
- pandas works with tables of named columns; Polars does the same with its own engine in Rust; Arrow defines a column format that several tools share.
- The common idea: describe the operation on the whole column and let native code walk it.
- See the NumPy docs, "What is NumPy?".
```

```notes
2 = "Bytes per step."
3 = "Only swaps the steps."
```

## strides.py

```python
import numpy as np

a = np.arange(6, dtype=np.int64).reshape(2, 3)
print(a.strides, a.T.strides)
print(np.shares_memory(a, a.T))
```

```output
(24, 8) (8, 24)
True
```

```notes
4 = "Same numbers, order swapped."
```
