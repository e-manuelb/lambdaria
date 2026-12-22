+++
title = "Profiling and optimization"
npc = "Timekeeper Olga Ampulheta"
hello = [
  "Everybody knows where the program is slow. Almost everybody is wrong.",
  "Today you learn to ask the profile, read call counts and win for real with the right structure.",
]
after = "Measure, change one thing, measure again. If the number did not move, undo it."

[techniques.profile-before-optimizing]
name = "Profile before optimizing"
desc = "Run a profile with a realistic load and attack what dominates calls or time, not what looks ugly."

[techniques.sets-for-membership]
name = "Sets for membership"
desc = "To test many times whether something is in a collection, use a `set` or `dict` instead of scanning a list."

[techniques.join-instead-of-plus-equals]
name = "`join` instead of `+=`"
desc = "To build a long string, collect the pieces in a list and call `\"\".join` once."
+++

# First, the profile

- `cProfile` counts calls and times each function.
- Sorting by `ncalls` shows what runs many times.

## ideia.md

```md
# First, the profile
- Before rewriting anything, run the profile: `python3 -m cProfile -s ncalls program.py`.
- The columns are `ncalls` (calls), `tottime` (time in the function itself), `cumtime` (time including what it calls) and where the function is.
- `-s ncalls` sorts by calls; `-s cumtime` shows the most expensive branches.
- Times change with each run and machine; call counts are stable for the same input. That is why the lessons zero the times.
- A function called far more often than you expected is usually a loop inside a loop.
- Measure with data of real size. A tiny input hides the problem.
- See the Python docs, "profile".
```

```notes
3 = "The two times."
5 = "What repeats."
```

## scoreboard.py

```python
def normalize(name):
    return name.strip().lower()


def same_player(a, b):
    return normalize(a) == normalize(b)


def count_wins(wins, players):
    return sum(
        1 for v in wins for j in players if same_player(v, j)
    )


wins = ["Ana ", "bia", "ANA"] * 20
print(count_wins(wins, ["ana", "bia", "caio", "duda"]))
```

```output
60
         1747 function calls in 0.000 seconds

   Ordered by: call count

   ncalls  tottime  percall  cumtime  percall filename:lineno(function)
      480    0.000    0.000    0.000    0.000 {method 'lower' of 'str' objects}
      480    0.000    0.000    0.000    0.000 {method 'strip' of 'str' objects}
      480    0.000    0.000    0.000    0.000 scoreboard.py:1(normalize)
      240    0.000    0.000    0.000    0.000 scoreboard.py:5(same_player)
       61    0.000    0.000    0.000    0.000 scoreboard.py:10(<genexpr>)
        1    0.000    0.000    0.000    0.000 {built-in method builtins.exec}
        1    0.000    0.000    0.000    0.000 {built-in method builtins.print}
        1    0.000    0.000    0.000    0.000 {built-in method builtins.sum}
        1    0.000    0.000    0.000    0.000 {method 'disable' of '_lsprof.Profiler' objects}
        1    0.000    0.000    0.000    0.000 scoreboard.py:9(count_wins)
        1    0.000    0.000    0.000    0.000 scoreboard.py:1(<module>)
```

```notes
6 = "Normalizes both for every pair."
11 = "A loop inside a loop."
```

## wrong_target_incident.log

{{quiz:c1-incident-1}}

# The profiling package and sampling

- Python 3.15 groups the profilers in the `profiling` package (PEP 799).
- Sampling looks at the stack from time to time.

## ideia.md

```md
# The profiling package and sampling
- `profiling.tracing` records every call and is exact on counts, but costs a lot. `cProfile` is still the same profiler.
- `profiling.sampling` is statistical: from outside, it looks at the process stack many times a second and counts where it was. It barely slows the program.
- `python3 -m profiling.sampling run script.py` runs and samples; `attach PID` looks at a process already running. It may ask for administrator rights.
- In `nsamples`, the first number is the function running and the second, the function anywhere on the stack.
- The output below is from one run, without the header and the `runpy` lines. Numbers change every time.
- Use sampling in production and tracing when you need counts.
- See the Python docs, "profiling", and PEP 799.
```

```notes
3 = "Looks from outside."
6 = "A snapshot, not a fixed value."
```

## spin.py

```python
def square(n):
    return n * n


def add_up(count):
    total = 0
    for i in range(count):
        total += square(i)
    return total


print(add_up(30_000_000))
```

```notes
8 = "The hottest line in the sample."
```

## sampling.txt

```text
Profile Stats:
       nsamples   sample%  tottime (ms)    cumul%   cumtime (s)  filename:lineno(function)
        797/981      73.6       797.000      90.6         0.981  spin.py:8(add_up)
        152/152      14.0       152.000      14.0         0.152  spin.py:2(square)
        102/102       9.4       102.000       9.4         0.102  spin.py:7(add_up)
          32/32       3.0        32.000       3.0         0.032  spin.py:1(square)
```

## count_calls.py

```python
import cProfile
import profiling.tracing
import pstats


def square(n):
    return n * n


def add_up(count):
    return sum(square(i) for i in range(count))


profiler = profiling.tracing.Profile()
profiler.runcall(add_up, 50)
for (_, _, name), data in pstats.Stats(profiler).stats.items():
    if name in ("square", "add_up"):
        print(name, data[1])
print(cProfile.Profile is profiling.tracing.Profile)
```

```output
add_up 1
square 50
True
```

```notes
15 = "Profiles just this call."
19 = "Same class."
```

# Complexity wins

- `in` on a list scans; on a `set` it hashes.
- One `join` copies each piece once.

## ideia.md

```md
# Complexity wins
- `x in items` compares item by item until it finds it: at worst, `n` comparisons. Inside a loop, that turns quadratic.
- A `set` hashes `x` and looks almost straight at the spot: constant cost on average. Items must be hashable.
- Building the `set` costs one pass. For a single search it does not pay.
- Strings are immutable. Each `+=` may create a new string, copying what was there. CPython sometimes reuses the space, but do not count on it.
- `"".join(pieces)` computes the total size and copies each piece once.
- Changing the data structure beats tuning the loop.
- See the Python docs, "Time complexity" and "str.join".
```

```notes
2 = "Scans the list."
3 = "Goes almost straight."
```

## comparisons.py

```python
class Stamp:
    comparisons = 0

    def __init__(self, n):
        self.n = n

    def __hash__(self):
        return self.n

    def __eq__(self, other):
        Stamp.comparisons += 1
        return self.n == other.n


shelf = [Stamp(i) for i in range(1000)]
index = set(shelf)
targets = [Stamp(i) for i in range(990, 1000)]

for box in (shelf, index):
    Stamp.comparisons = 0
    found = sum(a in box for a in targets)
    print(type(box).__name__, found, Stamp.comparisons)
```

```output
list 10 9955
set 10 10
```

```notes
11 = "Counts each comparison."
16 = "One pass to build."
21 = "The list scans until it finds."
```

## build_text.py

```python
pieces = ["gold;"] * 1000

text, copied = "", 0
for p in pieces:
    copied += len(text)
    text += p

joined = "".join(pieces)
print(text == joined)
print("worst case with +=:", copied + len(text))
print("with join:", len(joined))
```

```output
True
worst case with +=: 2502500
with join: 5000
```

```notes
5 = "Worst case model: copy it all."
8 = "One final allocation."
```

## slow_stock_trap.py

{{quiz:c3-trap-1}}

## quadratic_endpoint_incident.log

{{quiz:c3-incident-1}}

# timeit and caching

- `timeit` repeats the snippet instead of measuring once.
- `functools.cache` trades time for memory.

## ideia.md

```md
# timeit and caching
- `timeit.timeit(func, number=N)` calls the function `N` times and returns the total time. `repeat` runs several rounds; keep the smallest, the least disturbed.
- Pass the function, without parentheses. With parentheses it runs first and its result goes to `timeit`.
- If what arrives is neither a function nor a string, `timeit` raises `ValueError`.
- A single run on a cold process measures import and warm-up too.
- The lessons print no times: they do not repeat. They print counts.
- `functools.cache` keeps the result of each argument. Arguments must be hashable, and memory grows without limit; `lru_cache(maxsize=...)` bounds it.
- Only cache pure functions: the answer depends only on the arguments.
- See the Python docs, "timeit" and "functools".
```

```notes
3 = "The function, not the result."
7 = "Memory without limit."
```

## repeat_it.py

```python
import timeit

calls = 0


def step():
    global calls
    calls += 1


times = timeit.repeat(step, number=100, repeat=5)
print(len(times), calls)
```

```output
5 500
```

```notes
11 = "Passes the function, without calling it."
```

## cached.py

```python
from functools import cache


@cache
def paths(n):
    if n < 2:
        return 1
    return paths(n - 1) + paths(n - 2)


print(paths(30))
info = paths.cache_info()
print(info.misses, info.hits)
```

```output
1346269
31 28
```

```notes
4 = "Keeps each argument."
13 = "31 computations instead of over a million calls."
```

## cache_trap.py

{{quiz:c4-trap-1}}

## cold_benchmark_incident.log

{{quiz:c4-incident-1}}

# Going deeper: native extensions

- Hot spots can move to C or Rust.
- First exhaust algorithms and ready-made libraries.

## ideia.md

```md
# Going deeper: native extensions
- An extension module is compiled code, in C or C++, imported like an ordinary module. Many parts of the standard library are like that.
- In Rust, PyO3 binds Rust functions to Python, and `maturin` builds the wheel. Each platform and version needs its own.
- Crossing between Python and native code costs. It pays off when each call does a lot of work, not in a loop of tiny calls.
- The price is maintenance: compiling, testing on every platform and errors that crash the process.
- On Linux, `perf` can show Python functions in the native stack, with `python3 -X perf`.
- A sensible order: profile, algorithm, ready-made library, and only then native code.
- See the Python docs, "Python support for the perf map compatible profilers".
```

```notes
3 = "A wheel per target."
```

## native_modules.py

```python
import math
import sys

print("math" in sys.builtin_module_names)
print(type(math.sqrt).__name__)
print(type(len).__name__)
```

```output
True
builtin_function_or_method
builtin_function_or_method
```

```notes
4 = "Compiled into the interpreter."
```
