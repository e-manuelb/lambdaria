+++
title = "Unit tests with pytest"
npc = "Master Tobias Greenlight"
hello = [
  "Red light, something broke. Green light, maybe nothing was tested. I teach how to tell them apart.",
  "You will write tests with a plain `assert`, read the report to the end, expect exceptions the right way and stop comparing floats with `==`.",
]
after = "Well read. One behavior per test, a name that says what you expect, and when it turns red, read the difference before you touch the code."

[techniques.plain-assert-read-the-diff]
name = "Plain assert, then read the diff"
desc = "Write `assert a == b` with no message and no special method. pytest rewrites the line and shows both values and where they differ; read that before you open a debugger."

[techniques.raises-with-match]
name = "pytest.raises with match"
desc = "Expect the exception with `with pytest.raises(Type, match=...)`, with a single call inside the block, so the test cannot pass on an error you did not expect."

[techniques.approx-for-floats]
name = "approx for floats"
desc = "Compare floating-point numbers with `pytest.approx`, which accepts the small rounding difference. For money, prefer integer cents or `Decimal`."
+++

# Your first test

- pytest finds `test_*.py` files and `test_*` functions.
- A test is a function with an `assert`; if nothing raises, it passes.
- `-q` prints a short report.

## ideia.md

```md
# Your first test
- A test is a function whose name starts with `test_`, in a file that starts with `test_`. pytest finds both by itself.
- The body calls the code and uses `assert`. If nothing raises, the test passes; any exception, `AssertionError` included, makes it fail.
- `python3 -m pytest -q` runs and summarizes: a dot per passing test, `F` per failure, and the count at the end.
- A function without the prefix, such as `check_total` or `assert_total`, is not collected: it never runs, and nothing warns you.
- Install pytest in the project's environment, in a development group.
- See the pytest docs, "Get Started" and "Good Integration Practices".

In Lambdaria, the same role is played by the tests in `crates/content/tests/`, written with Rust's own test tool.
```

```notes
2 = "Two prefixes: on the file and on the function."
4 = "The short report."
5 = "Silence is not success."
```

## test_price.py

```python
def with_discount(price: int, percent: int) -> int:
    return price - price * percent // 100


def test_ten_percent_discount():
    assert with_discount(200, 10) == 180


def test_no_discount():
    assert with_discount(200, 0) == 200
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
5 = "The name says what you expect."
6 = "A plain `assert` is enough."
```

## run_tests.sh

```bash
python3 -m pytest -q
python3 -m pytest -q test_price.py
python3 -m pytest -q test_price.py::test_no_discount
python3 -m pytest -q -k discount
```

```notes
3 = "One test, by name."
4 = "The tests whose name contains the text."
```

## tuple_assert_trap.py

{{quiz:c1-trap-1}}

## missing_test_incident.log

{{quiz:c1-incident-1}}

# Reading the diff

- pytest rewrites `assert` to show the values.
- For a list, it points to the index that differs.
- Read the first `E` line and the diff before changing code.

## ideia.md

```md
# Reading the diff
- When pytest imports a test file, it rewrites each `assert` to keep the intermediate values. Without that, Python would only say `AssertionError`.
- Lines with `>` show the failing code; lines with `E` show what pytest saw.
- For lists it names the first index that differs; for dicts, the keys and values that changed. `-v` shows more.
- `sorted(items)` returns lowest to highest; `reverse=True` flips the order.
- A wrong order is a difference too: `[3, 1]` is not `[1, 3]`.
- Do not write a message just to repeat the values: the report has them. A message is for explaining why.
- See the pytest docs, "How to write and report assertions in tests".
```

```notes
2 = "Rewriting happens only in test files."
3 = "Where it failed and what was there."
6 = "Lists compare position by position."
```

## test_inventory.py

```python
def stock_after_sale(stock: dict[str, int], item: str) -> dict[str, int]:
    new = dict(stock)
    new[item] = new[item] - 2
    return new


def test_sell_one_potion():
    before = {"potion": 5, "map": 2}
    assert stock_after_sale(before, "potion") == {"potion": 4, "map": 2}
```

```output
F                                                                        [100%]
=================================== FAILURES ===================================
_____________________________ test_sell_one_potion _____________________________

    def test_sell_one_potion():
        before = {"potion": 5, "map": 2}
>       assert stock_after_sale(before, "potion") == {"potion": 4, "map": 2}
E       AssertionError: assert {'potion': 3, 'map': 2} == {'potion': 4, 'map': 2}
E         
E         Omitting 1 identical items, use -vv to show
E         Differing items:
E         {'potion': 3} != {'potion': 4}
E         Use -v to get more diff

test_inventory.py:9: AssertionError
=========================== short test summary info ============================
FAILED test_inventory.py::test_sell_one_potion - AssertionError: assert {'pot...
1 failed in 0.02s
```

```notes
3 = "The planted defect: it should take one."
9 = "Compares the whole dict."
```

## test_queue.py

```python
def call_next(queue: list[str]) -> list[str]:
    return queue[1:]


def test_who_stays():
    assert call_next(["Ann", "Bea", "Cal"]) == ["Bea", "Dan"]
```

```output
F                                                                        [100%]
=================================== FAILURES ===================================
________________________________ test_who_stays ________________________________

    def test_who_stays():
>       assert call_next(["Ann", "Bea", "Cal"]) == ["Bea", "Dan"]
E       AssertionError: assert ['Bea', 'Cal'] == ['Bea', 'Dan']
E         
E         At index 1 diff: 'Cal' != 'Dan'
E         Use -v to get more diff

test_queue.py:6: AssertionError
=========================== short test summary info ============================
FAILED test_queue.py::test_who_stays - AssertionError: assert ['Bea', 'Cal'] ...
1 failed in 0.01s
```

```notes
6 = "The test expects a name that is not in the queue."
```

# Exceptions and floats

- `pytest.raises` expects an exception; `match` checks the message.
- Keep a single call inside the `with` block.
- Compare floats with `pytest.approx`.

## ideia.md

```md
# Exceptions and floats
- `with pytest.raises(ValueError):` passes if the block raises `ValueError`, and fails if nothing is raised.
- `match="..."` is a regular expression searched anywhere in the message. Parentheses and dots are special: use `re.escape` for literal text.
- Put a single call in the block. Lines after the one that raises never run.
- A `try` with `except Exception` in a test swallows its own `AssertionError`, so the test always passes.
- `0.1 + 0.2 == 0.3` is false in binary. `pytest.approx(0.3)` accepts a small relative tolerance; `abs=` sets an absolute one.
- `math.isclose` also compares with a tolerance, but `approx` works inside `==` and reports well.
- See the pytest docs, "How to write and report assertions in tests".
```

```notes
2 = "No exception means failure."
3 = "It is a search, not equality."
4 = "The rest of the block never runs."
5 = "The test that cannot fail."
```

## test_withdraw.py

```python
import re

import pytest


def withdraw(balance: int, amount: int) -> int:
    if amount > balance:
        raise ValueError(f"insufficient balance (short by {amount - balance})")
    return balance - amount


def test_withdraw_over_balance():
    with pytest.raises(ValueError, match="insufficient"):
        withdraw(100, 130)


def test_exact_withdraw_message():
    with pytest.raises(ValueError, match=re.escape("(short by 30)")):
        withdraw(100, 130)
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
13 = "A piece of the message is enough."
18 = "The parentheses become literal text."
```

## test_average.py

```python
import pytest


def average(scores: list[float]) -> float:
    return sum(scores) / len(scores)


def test_average_with_approx():
    assert average([0.1, 0.2, 0.3]) == pytest.approx(0.2)


def test_average_with_equality():
    assert average([0.1, 0.2, 0.3]) == 0.2
```

```output
.F                                                                       [100%]
=================================== FAILURES ===================================
__________________________ test_average_with_equality __________________________

    def test_average_with_equality():
>       assert average([0.1, 0.2, 0.3]) == 0.2
E       assert 0.19999999999999998 == 0.2
E        +  where 0.19999999999999998 = average([0.1, 0.2, 0.3])

test_average.py:13: AssertionError
=========================== short test summary info ============================
FAILED test_average.py::test_average_with_equality - assert 0.199999999999999...
1 failed, 1 passed in 0.01s
```

```notes
9 = "Passes: the gap is only rounding."
13 = "Fails, and the report shows why."
```

## raises_block_trap.py

{{quiz:c3-trap-1}}

## green_test_incident.log

{{quiz:c3-incident-1}}

# One behavior per test

- Each test covers one behavior, and the name says which.
- Arrange, act, assert.
- A failure then points straight at the defect.

## ideia.md

```md
# One behavior per test
- A test stops at the first failing `assert`. Whatever came after goes unanswered.
- One behavior per test gives each failure a name: `test_empty_cart_costs_zero`.
- Shape the body in three parts: arrange the data, act by calling the code, assert on the result.
- `append` changes the list only when its line runs.
- Act before you `assert`: if the result is read before the change, the test checks the old state.
- `-v` lists each test as `PASSED` or `FAILED`, which doubles as documentation of the behavior.
- Test what the code does for its user, not its internal steps.
```

```notes
2 = "One failure hides the next ones."
4 = "Arrange, act, assert."
6 = "The order decides what gets checked."
```

## test_cart.py

```python
def total(items: list[int], coupon: int = 0) -> int:
    return max(sum(items) - coupon, 0)


def test_empty_cart_costs_zero():
    assert total([]) == 0


def test_coupon_lowers_the_total():
    items = [30, 20]
    result = total(items, coupon=10)
    assert result == 40


def test_coupon_never_makes_total_negative():
    assert total([5], coupon=10) == 0
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0
rootdir: work
collecting ... collected 3 items

test_cart.py::test_empty_cart_costs_zero PASSED                          [ 33%]
test_cart.py::test_coupon_lowers_the_total PASSED                        [ 66%]
test_cart.py::test_coupon_never_makes_total_negative PASSED              [100%]

============================== 3 passed in 0.01s ===============================
```

```notes
10 = "Arrange."
11 = "Act."
12 = "Assert."
```

## giant_test_incident.log

{{quiz:c4-incident-1}}

# Extra: unittest and doctest

- `unittest` ships with the standard library, with classes and `assert...` methods.
- `doctest` runs examples written in docstrings.
- pytest also runs `unittest` tests.

## ideia.md

```md
# unittest and doctest
- `unittest` is already installed: make a class that inherits from `unittest.TestCase`, with `test_...` methods and checks such as `assertEqual`.
- `setUp` runs before each method, to prepare the state.
- `doctest` looks in docstrings for lines starting with `>>>`, runs them and compares the output with the text. It keeps documentation examples true.
- `doctest` is brittle for long or changing values: use it for short examples.
- pytest runs `unittest` classes unchanged; with `--doctest-modules` it runs doctests too.
- In a project with no dependencies, `python3 -m unittest` is enough.
- See the Python docs, "unittest" and "doctest".
```

```notes
2 = "A class and methods, not loose functions."
4 = "The example is the test."
7 = "Nothing to install."
```

## doctest_example.py

```python
import doctest


def double(n: int) -> int:
    """
    >>> double(4)
    8
    >>> double(-1)
    -2
    """
    return n * 2


result = doctest.testmod()
print(result.attempted, "examples,", result.failed, "failures")
```

```output
2 examples, 0 failures
```

```notes
6 = "Example and expected output."
14 = "Runs the examples of this module."
```

## unittest_example.py

```python
import unittest


class StackTest(unittest.TestCase):
    def setUp(self) -> None:
        self.stack: list[int] = []

    def test_empty(self) -> None:
        self.assertEqual(self.stack, [])

    def test_push(self) -> None:
        self.stack.append(1)
        self.assertEqual(len(self.stack), 2)


suite = unittest.TestLoader().loadTestsFromTestCase(StackTest)
result = unittest.TestResult()
suite.run(result)
print("run:", result.testsRun, "failures:", len(result.failures))
```

```output
run: 2 failures: 1
```

```notes
5 = "Fresh state for each method."
13 = "A deliberate defect: the size is 1."
```
