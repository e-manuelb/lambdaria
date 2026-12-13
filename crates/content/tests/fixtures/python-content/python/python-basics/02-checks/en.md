+++
title = "Checks"
npc = "Master Pythonia"
hello = ["Now with tools."]
after = "Now you check the code."
+++

# Tools

- Each tool has its own output.

## kinds.py

```python
def greet(name: str) -> str:
    return "Hello, " + name


def size(text: str | None) -> int:
    return len(text)


greet(42)
```

```output
kinds.py:6: error: Argument 1 to "len" has incompatible type "str | None"; expected "Sized"  [arg-type]
kinds.py:9: error: Argument 1 to "greet" has incompatible type "int"; expected "str"  [arg-type]
Found 2 errors in 1 file (checked 1 source file)
```

## typed.py

```python
def greet(name: str) -> str:
    return "Hello, " + name


print(greet("Rita"))
```

```output
Success: no issues found in 1 source file
```

## test_price.py

```python
def discounted(price: int, pct: int) -> int:
    return price - price * pct // 100


def test_ten_percent() -> None:
    assert discounted(200, 10) == 180


def test_no_discount() -> None:
    assert discounted(200, 0) == 100
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0 -- /home/runner/env/bin/python3
rootdir: /home/runner/work/ex-0004
collecting ... collected 2 items

test_price.py::test_ten_percent PASSED                                   [ 50%]
test_price.py::test_no_discount FAILED                                   [100%]

=================================== FAILURES ===================================
_______________________________ test_no_discount _______________________________

    def test_no_discount() -> None:
>       assert discounted(200, 0) == 100
E       assert 200 == 100
E        +  where 200 = discounted(200, 0)

test_price.py:10: AssertionError
=========================== short test summary info ============================
FAILED test_price.py::test_no_discount - assert 200 == 100
========================= 1 failed, 1 passed in 0.04s ==========================
```

## lint.py

```python
import sys
import os


def total(items):
    used = 0
    return sum(items)
```

```output
I001 [*] Import block is un-sorted or un-formatted
 --> lint.py:1:1
  |
1 | / import sys
2 | | import os
  | |_________^
help: Organize imports
  |
1 + import os
2 | import sys
  - import os
3 |
  |

F401 [*] `sys` imported but unused
 --> lint.py:1:8
  |
1 | import sys
  |        ^^^
2 | import os
  |
help: Remove unused import: `sys`
  |
  - import sys
1 | import os
  |

F401 [*] `os` imported but unused
 --> lint.py:2:8
  |
1 | import sys
2 | import os
  |        ^^
help: Remove unused import: `os`
  |
1 | import sys
  - import os
2 |
  |

F841 Local variable `used` is assigned to but never used
 --> lint.py:6:5
  |
5 | def total(items):
6 |     used = 0
  |     ^^^^
7 |     return sum(items)
  |
help: Remove assignment to unused variable `used`
  |
5 | def total(items):
  -     used = 0
6 |     return sum(items)
  |
note: This is an unsafe fix and may change runtime behavior

Found 4 errors.
[*] 3 fixable with `--fix` (1 unsafe fix available with `--fix --unsafe-fixes`).
```

## style.py

```python
prices = {"sword":120,"shield" : 80}
print( prices["sword"] )
```

```output
--- style.py
+++ style.py
@@ -1,2 +1,2 @@
-prices = {"sword":120,"shield" : 80}
-print( prices["sword"] )
+prices = {"sword": 120, "shield": 80}
+print(prices["sword"])

1 file would be reformatted
```

## double.py

```python
def double(n):
    return n * 2


print(double(21))
```

```output
  0           RESUME                   0

  1           LOAD_CONST               0 (<code object double at 0x0, file "double.py", line 1>)
              MAKE_FUNCTION
              STORE_NAME               0 (double)

  5           LOAD_NAME                1 (print)
              PUSH_NULL
              LOAD_NAME                0 (double)
              PUSH_NULL
              LOAD_SMALL_INT          21
              CALL                     1
              CALL                     1
              POP_TOP
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE

Disassembly of <code object double at 0x0, file "double.py", line 1>:
  1           RESUME                   0

  2           LOAD_FAST_BORROW         0 (n)
              LOAD_SMALL_INT           2
              BINARY_OP                5 (*)
              RETURN_VALUE
```

## fib.py

```python
def fib(n: int) -> int:
    return n if n < 2 else fib(n - 1) + fib(n - 2)


print(fib(10))
```

```output
55
         181 function calls (5 primitive calls) in 0.002 seconds

   Ordered by: call count

   ncalls  tottime  percall  cumtime  percall filename:lineno(function)
    177/1    0.001    0.000    0.002    0.002 fib.py:1(fib)
        1    0.000    0.000    0.000    0.000 {built-in method builtins.exec}
        1    0.000    0.000    0.000    0.000 {built-in method builtins.print}
        1    0.000    0.000    0.000    0.000 {method 'disable' of '_lsprof.Profiler' objects}
        1    0.000    0.000    0.000    0.000 fib.py:1(<module>)
```
