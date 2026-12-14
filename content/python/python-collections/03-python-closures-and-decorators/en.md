+++
title = "Closures and decorators"
npc = "Weaver Odete Fecho"
hello = [
  "Come in, and mind the door behind you. In my workshop a function is something you hold in your hand, hand over and wrap inside another.",
  "Today we pass functions around, close them over what they need, decorate them without losing their names, and put a bound on every cache.",
]
after = "Well wrapped. Bind loop values when you build the function, put `functools.wraps` on every wrapper, and give every cache a maximum size."

[techniques.bind-loop-values-at-definition-time]
name = "Bind loop values at definition time"
desc = "A function made in a loop reads the loop variable when it runs, so all of them see the last value. Bind the value when you build the function, with a default argument such as `lambda n=n: ...` or a helper that takes it."

[techniques.wraps-in-every-decorator]
name = "`functools.wraps` in every decorator"
desc = "A wrapper without `@functools.wraps(func)` hides the name and the docstring of the original, so logs and tracebacks all say `wrapper`. Put `wraps` on the inner function of every decorator."

[techniques.bound-on-every-cache]
name = "A bound on every cache"
desc = "`functools.cache` never drops anything, so a cache keyed by user input grows until the process dies. Use `lru_cache(maxsize=...)` so old entries leave."
+++

# Functions are values

- A function is an object: store it, pass it, return it.
- `lambda` is a one-expression function, handy as a `key`.
- A comprehension usually beats `map` and `filter`.

## ideia.md

```md
# Functions are values
- A function is an object like any other. You can keep it in a variable, put it in a list or a dict, pass it as an argument and return it from another function.
- `lambda x: x + 1` builds a small function from one expression. It has no name (`<lambda>`) and no statements, so use `def` when the body needs more.
- `sorted(items, key=func)` calls `func` once for each item and sorts by what it returns. Items with equal keys keep their original order.
- `map` and `filter` take a function and give back a lazy iterator. A comprehension says the same in one line and builds a list: `[n * n for n in nums if n > 0]`.
- See the Python docs, "Sorting Techniques".
```

```notes
3 = "No name, and a single expression."
4 = "The key is computed once per item."
5 = "`map` stays lazy; a comprehension builds the list."
```

## functions_as_values.py

```python
def shout(text):
    return text.upper() + "!"


def whisper(text):
    return text.lower() + "..."


styles = {"shout": shout, "whisper": whisper, "plain": lambda text: text}
for name, style in styles.items():
    print(name, style("Hello"))
print(shout.__name__, type(shout).__name__)
print(styles["plain"].__name__)
```

```output
shout HELLO!
whisper hello...
plain Hello
shout function
<lambda>
```

```notes
9 = "Functions are dict values: the dict picks the behaviour."
11 = "Calling whatever the dict holds."
12 = "`shout` is an ordinary `function` object."
13 = "A lambda keeps the name `<lambda>`."
```

## sort_keys.py

```python
potions = [("mist", 7), ("ember", 3), ("dew", 7), ("moss", 5)]
print(sorted(potions, key=lambda p: p[1]))
print(sorted(potions, key=lambda p: (-p[1], p[0])))
prices = [p[1] for p in potions if p[1] > 3]
mapped = map(lambda p: p[1], potions)
print(prices, type(mapped).__name__, list(mapped))
```

```output
[('ember', 3), ('moss', 5), ('mist', 7), ('dew', 7)]
[('dew', 7), ('mist', 7), ('moss', 5), ('ember', 3)]
[7, 7, 5] map [7, 3, 7, 5]
```

```notes
2 = "Sorts by the second item; equal keys keep their order."
3 = "A tuple key: price down, then name."
4 = "One comprehension does the filter and the map."
5 = "`map` hands back a lazy `map` object, not a list."
```

# Closures and late binding

- A closure keeps the variables of the function around it.
- `nonlocal` rebinds an enclosing variable.
- A function made in a loop sees the last value of the loop variable.

## ideia.md

```md
# Closures and late binding
- Python looks a name up in four scopes: Local, Enclosing function, Global, Built-in (LEGB). A local name hides the same name outside.
- A closure is an inner function that keeps the variables it uses from the enclosing function, even after it returned.
- Assigning to such a variable makes a new local instead. Write `nonlocal name` to rebind the enclosing one.
- A closure keeps the variable, not its value: it reads it when it runs (late binding).
- In a loop, every function made in the body shares the loop variable, so all see its last value.
- Bind the value when building the function: a default argument, `lambda power=power: ...`, or a helper that takes it.
- Compare: Rust closures in the C1 master `rust-iterators-closures` (`content/rust/traits-collections/03-rust-iterators-closures`) choose how to capture; a Python closure keeps the variable.
- See the Python docs, "Execution model" (naming and binding), and PEP 3104, Access to Names in Outer Scopes.
```

```notes
5 = "The variable is read at call time."
7 = "The default is computed when the lambda is built."
```

## counter.py

```python
def make_counter():
    count = 0

    def tick():
        nonlocal count
        count += 1
        return count

    return tick


first = make_counter()
second = make_counter()
print(first(), first(), second())
```

```output
1 2 1
```

```notes
5 = "Without this line, `count += 1` makes a new local."
14 = "Each call builds its own `count`: `second` starts at 1."
```

## late_binding.py

```python
shots = []
for power in [1, 2, 3]:
    shots.append(lambda: power * 10)
print([shot() for shot in shots])

fixed = []
for power in [1, 2, 3]:
    fixed.append(lambda power=power: power * 10)
print([shot() for shot in fixed])
print(power)
```

```output
[30, 30, 30]
[10, 20, 30]
3
```

```notes
3 = "Each lambda reads `power` when called, not now."
4 = "The loop ended with `power` at 3: every lambda answers 30."
8 = "The default is computed on each pass, freezing the value."
10 = "The loop variable outlives the loop."
```

## loop_trap.py

{{quiz:c2-trap-1}}

## loop_incident.log

{{quiz:c2-incident-1}}

# Decorators

- A decorator takes a function and returns a function.
- `functools.wraps` keeps the original's name and docstring.
- A decorator with arguments is one more level: it returns the decorator.

## ideia.md

```md
# Decorators
- A decorator is a function that takes a function and returns another, usually a wrapper. `@logged` above a `def` means `name = logged(name)`.
- The wrapper takes `*args, **kwargs`, calls the original and returns its result, so it fits any signature.
- On its own, the wrapper hides the original: `__name__` and `__doc__` become the wrapper's, and so do logs and tracebacks.
- Put `@functools.wraps(func)` on the wrapper. It copies the name, the docstring and more, and sets `__wrapped__`.
- A decorator with arguments is a function that returns a decorator: `@retry(3)` calls `retry(3)` first and applies the result.
- Without the parentheses, `@retry` passes the function itself as the argument.
- Stacked decorators apply from the bottom up: the one closest to `def` wraps first.
- See the Python docs, "functools" (`wraps`), "Compound statements" (function definitions), and PEP 318, Decorators for Functions and Methods.
```

```notes
5 = "`wraps` goes on the inner function, every time."
6 = "Three levels: `retry`, `decorator`, `wrapper`."
```

## wraps.py

```python
import functools


def plain(func):
    def wrapper(*args, **kwargs):
        return func(*args, **kwargs)

    return wrapper


def tidy(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        return func(*args, **kwargs)

    return wrapper


@plain
def forge(metal):
    """Melt a metal."""
    return metal


@tidy
def polish(metal):
    """Shine a metal."""
    return metal


print(forge.__name__, forge.__doc__)
print(polish.__name__, polish.__doc__)
print(polish.__wrapped__("iron"))
```

```output
wrapper None
polish Shine a metal.
iron
```

```notes
5 = "The wrapper has its own name and no docstring."
12 = "`wraps` copies the identity of `func`."
31 = "`wrapper None`: both were lost."
32 = "Both survive here."
33 = "`__wrapped__` leads to the original."
```

## decorator_args.py

```python
import functools


def retry(times):
    def decorator(func):
        @functools.wraps(func)
        def wrapper(*args, **kwargs):
            for attempt in range(1, times + 1):
                try:
                    return func(*args, **kwargs)
                except ConnectionError as error:
                    print("attempt", attempt, "failed:", error)
            raise ConnectionError(f"{func.__name__} gave up")

        return wrapper

    return decorator


calls = []


@retry(3)
def fetch(url):
    calls.append(url)
    if len(calls) < 3:
        raise ConnectionError("timeout")
    return "ok " + url


print(fetch("/map"))
print(fetch.__name__, len(calls))
```

```output
attempt 1 failed: timeout
attempt 2 failed: timeout
ok /map
fetch 3
```

```notes
4 = "`retry(3)` runs first and returns `decorator`."
5 = "`decorator` receives the function."
23 = "The same as `fetch = retry(3)(fetch)`."
31 = "Two failures, then a success."
```

## name_incident.log

{{quiz:c3-incident-1}}

## args_incident.log

{{quiz:c3-incident-2}}

# Caches, partial and dispatch

- `lru_cache(maxsize=...)` bounds the cache; `cache` does not.
- `partial` fills in arguments ahead of time.
- `singledispatch` picks code by the type of the first argument.

## ideia.md

```md
# Caches, partial and dispatch
- `functools.cache` remembers a function's results by its arguments, which must be hashable. A second call with the same arguments returns the stored result.
- `cache` has no limit: every new argument adds an entry and nothing ever leaves. Fed by user input, it grows until the process dies.
- `functools.lru_cache(maxsize=128)` keeps at most `maxsize` results and drops the least recently used first. Give every cache a bound.
- `cache_info()` shows hits, misses and size, and `cache_clear()` empties the cache.
- A cache hands back the same object every time. If it is a list, a caller that changes it changes it for everyone.
- `functools.partial(func, ...)` makes a new function with some arguments already filled in.
- `@functools.singledispatch` picks the implementation by the type of the first argument. Add one with `@name.register`.
- See the Python docs, "functools".
```

```notes
3 = "No bound, unbounded memory."
6 = "Never change what a cache gave you."
8 = "The decorated function is the fallback."
```

## cache.py

```python
import functools

seen = []


@functools.lru_cache(maxsize=2)
def square(n):
    seen.append(n)
    return n * n


print(square(3), square(3), square(4), square(5), square(3))
print(seen)
print(square.cache_info())
```

```output
9 9 16 25 9
[3, 4, 5, 3]
CacheInfo(hits=1, misses=4, maxsize=2, currsize=2)
```

```notes
6 = "`maxsize=2`: only two results fit."
12 = "The second `square(3)` is a hit: nothing added to `seen`."
13 = "`5` pushed `3` out, so it ran again."
14 = "One hit, four misses, two entries."
```

## dispatch_partial.py

```python
from functools import partial, singledispatch


@singledispatch
def describe(value):
    return f"something: {value!r}"


@describe.register
def _(value: int):
    return f"number {value}"


@describe.register
def _(value: list):
    return f"list of {len(value)}"


print(describe(4), describe([1, 2]), describe("x"))
binary = partial(int, base=2)
print(binary("1011"))
```

```output
number 4 list of 2 something: 'x'
11
```

```notes
4 = "The fallback, for any type without its own version."
9 = "Chosen when the first argument is an `int`."
19 = "A `str` has no version, so the fallback answers."
20 = "`base=2` is fixed ahead of time."
```

## cache_trap.py

{{quiz:c4-trap-1}}

## cache_incident.log

{{quiz:c4-incident-1}}

# Extra: callable objects and class decorators

- `__call__` makes an object callable.
- A decorator can be a class.
- A class decorator receives a class and must return one.

## ideia.md

```md
# Extra: callable objects and class decorators
- An object is callable when its class defines `__call__`: `take(4)` runs `take.__call__(4)`. `callable(x)` tells whether `x` can be called.
- A callable object keeps its state in attributes, which reads better than a closure when the state grows.
- A decorator can be a class: `__init__` receives the function and `__call__` runs on each call. `functools.update_wrapper(self, func)` does for it what `wraps` does.
- A class decorator is a function that receives a class and returns a class, usually the same one after registering or changing it.
- Always return the class: what the decorator returns replaces the name.
- See the Python docs, "Data model" (`__call__`), and PEP 3129, Class Decorators.
```

```notes
2 = "The method that makes `obj(...)` legal."
4 = "`update_wrapper` plays the role of `wraps`."
5 = "Used to register or adjust a class."
6 = "Forget the return and the name is bound to `None`."
```

## callable_object.py

```python
class Limiter:
    def __init__(self, limit):
        self.limit = limit
        self.used = 0

    def __call__(self, cost):
        if self.used + cost > self.limit:
            return False
        self.used += cost
        return True


take = Limiter(10)
print(callable(take), callable(Limiter), callable(5))
print(take(4), take(5), take(3), take.used)
```

```output
True True False
True True False 9
```

```notes
6 = "`__call__` makes `take(4)` legal."
14 = "A class is callable too, since calling it builds an object. A number is not."
15 = "`9 + 3` would pass the limit, so the third call is refused."
```

## class_decorator.py

```python
import functools

registry = {}


def register(cls):
    registry[cls.__name__.lower()] = cls
    return cls


class Counted:
    def __init__(self, func):
        functools.update_wrapper(self, func)
        self.func = func
        self.calls = 0

    def __call__(self, *args, **kwargs):
        self.calls += 1
        return self.func(*args, **kwargs)


@register
class Sword:
    pass


@register
class Shield:
    pass


@Counted
def roll(sides):
    """Roll a die."""
    return sides


roll(6)
roll(8)
print(sorted(registry), registry["sword"] is Sword)
print(roll.calls, roll.__name__, roll.__doc__)
```

```output
['shield', 'sword'] True
2 roll Roll a die.
```

```notes
6 = "A class decorator receives the class."
8 = "Returning it keeps the name bound to the class."
13 = "Copies the name and docstring onto the object."
17 = "Each call is counted, then passed on."
32 = "The `Counted` object replaces the function `roll`."
41 = "`roll` still reports its own name and docstring."
```
