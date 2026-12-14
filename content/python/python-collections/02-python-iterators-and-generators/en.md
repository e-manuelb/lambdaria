+++
title = "Iterators and generators"
npc = "Master Rory Streamwell"
hello = [
  "Welcome to the quay. The water passes once here, and whoever does not grab a bucket in time is left staring at a dry bed.",
  "Today you learn to ask for items one by one, to let a function pause halfway, and not to read twice a stream that only flows once.",
]
after = "Good fishing. Pull items on demand, sort before you group neighbours, and remember: an exhausted iterator only hands you silence."

[techniques.generators-for-streams]
name = "Generators for streams"
desc = "For a big or endless stream, such as the lines of a file, use a generator or a generator expression and let the consumer pull one item at a time, instead of building a whole list in memory."

[techniques.an-iterator-runs-once]
name = "An iterator runs once"
desc = "`zip`, `map`, `filter` and generators are used up by the first read, and the second comes back empty, with no error. To read twice, keep the items with `list(...)` or make a new iterator."

[techniques.sort-before-groupby]
name = "Sort before `groupby`"
desc = "`groupby` only joins neighbouring items with the same key. Sort the data by the same key first, or one key turns into several groups."
+++

# Iterable and iterator

- An iterable is what a `for` loops over. An iterator hands out one item per `next`.
- `iter` asks for the iterator, and `StopIteration` says it is finished.
- A `for` does exactly that underneath.

## ideia.md

```md
# Iterable and iterator
- An iterable is anything a `for` loops over: a list, tuple, dict, string, `range`.
- `iter(x)` asks the iterable for an iterator. The iterator remembers where it stopped and hands out one item per `next`.
- When the items run out, `next` raises `StopIteration`. That is how an iterator says it is finished.
- `next(it, default)` returns the default instead of raising `StopIteration`.
- A `for` calls `iter` once, calls `next` until `StopIteration`, and catches it without a word.
- An iterator returns itself from `iter(it)`. A list returns a new iterator on every `iter`, which is why you can loop over it as often as you like.
- An open file is an iterator of lines.
- `next` directly on a list raises `TypeError`: ask for an iterator with `iter` first.
- See the Python docs, "Functional Programming HOWTO", on iterators.
```

```notes
3 = "Each `next` asks for one item, and nothing beyond it is computed."
4 = "`StopIteration` is the end signal, not a failure."
7 = "This difference is why a list can be looped over again and an iterator cannot."
```

```panel
kind = "table"
title = "Iterable or iterator"
header = ["Thing", "`iter(x)`", "`next(x)`"]
rows = [
  ["list, tuple, `range`", "a new iterator", "`TypeError`"],
  ["iterator, generator, file", "itself", "the next item"],
]
```

## iter_by_hand.py

```python
route = ["dock", "bridge", "lighthouse"]
walker = iter(route)
print(next(walker))
print(next(walker))
print(next(walker))
print(iter(walker) is walker, iter(route) is route)
print(next(walker))
```

```output
dock
bridge
lighthouse
True False
Traceback (most recent call last):
  File "iter_by_hand.py", line 7, in <module>
    print(next(walker))
          ~~~~^^^^^^^^
StopIteration
```

```notes
2 = "`iter` asks the list for an iterator that remembers its place."
3 = "Each `next` hands out the following item."
6 = "An iterator returns itself from `iter`. A list returns a new iterator each time."
7 = "The items are gone: `next` raises `StopIteration`."
```

## what_for_does.py

```python
route = ["dock", "bridge", "lighthouse"]
print(hasattr(route, "__next__"), hasattr(iter(route), "__next__"))
walker = iter(route)
while True:
    try:
        stop = next(walker)
    except StopIteration:
        break
    print("visit", stop)
print(len(list(route)), len(list(route)))
```

```output
False True
visit dock
visit bridge
visit lighthouse
3 3
```

```notes
2 = "The list is iterable but has no `__next__`. The iterator does."
4 = "This loop is what a `for` does underneath."
7 = "`StopIteration` is the end signal, and the `for` catches it silently."
10 = "Each `list(route)` takes a new iterator, so the list gives the same 3 stops again."
```

# Generator functions and yield

- A function with `yield` returns a generator when called. None of the body runs yet.
- Each `next` runs to the next `yield` and freezes the function there.
- A generator hands out one item at a time, so it suits big streams.

## ideia.md

```md
# Generator functions and yield
- A function with `yield` in its body is a generator function. Calling it does not run the body: it returns a generator.
- Each `next` runs the body to the next `yield`, hands out the value and freezes the function there, local variables included.
- When the body ends, the generator raises `StopIteration` and the `for` stops.
- A generator is an iterator: it works with `for`, `list`, `sum` and `next`.
- Only the current item has to fit in memory, and a generator may even have no end.
- `file.readlines()` builds the list of all the lines at once. `for line in file` reads one at a time.
- `return` ends the function and hands out no item. To hand out an item, use `yield`.
- See PEP 255, "Simple Generators".
```

```notes
2 = "Calling the function runs nothing of the body."
3 = "The state is kept between one item and the next."
7 = "Reading with `readlines` costs the memory of the whole file, and `for line in file` costs one line."
```

## lazy.py

```python
def lanterns(count):
    print("lighting starts")
    for number in range(1, count + 1):
        print("lighting", number)
        yield number
    print("lighting done")


gen = lanterns(2)
print("generator made")
print(next(gen))
print(next(gen))
print(list(gen))
```

```output
generator made
lighting starts
lighting 1
1
lighting 2
2
lighting done
[]
```

```notes
1 = "The `yield` in the body makes this a generator function."
5 = "`yield` hands out the value and freezes the function at this point."
9 = "Calling `lanterns` only creates the generator. The body has not run yet."
13 = "`list` drains what is left: the rest of the body runs and the generator ends."
```

## running.py

```python
def running(values):
    total = 0
    for value in values:
        total += value
        yield total


print(list(running([3, 1, 4])))
print(type(running([])).__name__)
```

```output
[3, 4, 8]
generator
```

```notes
4 = "`total` keeps its value between one `yield` and the next: the state lives in the paused generator."
9 = "The type is `generator`, an iterator."
```

## incident_memory.log

{{quiz:c2-incident-1}}

# Generator pipelines and itertools

- A generator expression is a generator without a `def`.
- Chained stages pull one item at a time.
- `groupby` only joins neighbours.

## ideia.md

```md
# Generator pipelines and itertools
- A generator expression, `(f(x) for x in data if cond)`, is a generator without a `def`. Nothing runs until someone pulls.
- Chained, each stage pulls from the previous one, one item at a time. The final consumer, such as `sum` or a `for`, makes it all move.
- `yield from other` hands out every item of another iterable, with no manual loop.
- `itertools` keeps lazy parts: `islice` cuts, `chain` joins, `batched` groups into tuples of a fixed size (3.12 or newer) and `groupby` groups neighbours with the same key.
- `groupby` only joins neighbouring items. With scattered keys, one key becomes several groups: sort by the key first.
- Each `groupby` group shares the stream with the loop. Use the group, for example with `list(group)`, before the loop moves on.
- In Lambdaria's Rust, `unique_ids` and the slot check in `crates/content/src/check.rs` chain `flat_map`, `filter_map` and `map` just as lazily.
- See the Python docs, "itertools", PEP 289 and PEP 380.
```

```notes
6 = "This line is the cause of the most common bug with `groupby`."
8 = "In Rust too, the chain only moves when the loop pulls."
```

## pipeline.py

```python
lines = ["ok 12", "err 7", "ok 30", "ok 5", "err 9"]
oks = (line for line in lines if line.startswith("ok"))
sizes = (int(line.split()[1]) for line in oks)
print(sum(sizes))


def walk(*groups):
    for group in groups:
        yield from group


print(list(walk([1, 2], [3], "ab")))
```

```output
47
[1, 2, 3, 'a', 'b']
```

```notes
2 = "Round brackets make a generator expression. Nothing has been read yet."
9 = "`yield from` hands out every item of the other iterable."
```

## tools.py

```python
from itertools import batched, chain, count, groupby, islice

print(list(islice(count(10, 5), 4)))
print(list(chain("ab", [1, 2])))
print(list(batched(range(7), 3)))
boats = ["b-red", "a-blue", "b-green", "a-gold"]
print([(k, len(list(g))) for k, g in groupby(boats, key=lambda b: b[0])])
print([(k, len(list(g))) for k, g in groupby(sorted(boats), key=lambda b: b[0])])
```

```output
[10, 15, 20, 25]
['a', 'b', 1, 2]
[(0, 1, 2), (3, 4, 5), (6,)]
[('b', 1), ('a', 1), ('b', 1), ('a', 1)]
[('a', 2), ('b', 2)]
```

```notes
5 = "`batched` groups into tuples of up to 3. The last one may be shorter."
7 = "Unsorted, equal keys that are apart become separate groups."
8 = "Sorted first, each key forms a single block."
```

## incident_groups.log

{{quiz:c3-incident-1}}

# An iterator runs once

- An iterator does not go back to the start: used up, it only hands out nothing.
- `zip`, `map` and generators are used up by the first read, with no error.
- To read twice, keep the items with `list` or make a new iterator.

## ideia.md

```md
# An iterator runs once
- An iterator does not go back to the start. After handing out everything, it is exhausted.
- `zip`, `map`, `filter`, `enumerate` and generators are single-pass iterators.
- Reading an exhausted one raises no error: the `for` does not run, `list` gives `[]` and `sum` gives 0. The bug is silent.
- A list, tuple, dict, set or `range` is an iterable that gives a new iterator on every `for`, so it serves for many passes.
- If you need two passes, keep the items with `list(...)` or return a new generator for each use.
- A function that reads a parameter twice accepts a list but fails silently with a generator. Convert with `list` at the start, or read only once.
- In Lambdaria's Rust, `unique_ids`, in `crates/content/src/check.rs`, calls `.clone()` on `islands` before using it twice, because a consumed iterator cannot be used again. In Python the second use passes without a word.
- See the Python docs, "Functional Programming HOWTO".
```

```notes
4 = "No error ever appears: only the empty result."
7 = "The same code passes the test with a list and fails in production with a generator."
8 = "Rust's compiler refuses the second use, and Python lets it through."
```

## once.py

```python
stops = zip("abc", [1, 2, 3])
print(list(stops))
print(list(stops))
doubled = map(abs, [-1, -2, -3])
print(sum(doubled), sum(doubled))
lamps = (n * 2 for n in range(3))
print(sum(lamps), sum(lamps))
```

```output
[('a', 1), ('b', 2), ('c', 3)]
[]
6 0
6 0
```

```notes
3 = "The second read comes back empty: the `zip` was already consumed."
5 = "The second `sum` gives 0, because `map` also runs once."
7 = "Same for a generator expression."
```

## fresh.py

```python
def evens(limit):
    return (n for n in range(limit) if n % 2 == 0)


print(sum(evens(7)), max(evens(7)))
kept = list(evens(7))
print(sum(kept), max(kept), len(kept))
```

```output
12 6
12 6 4
```

```notes
2 = "Return a new generator on each call."
5 = "Each call to `evens` creates a new generator, so both read everything."
```

## trap_twice.py

{{quiz:c4-trap-1}}

## incident_second_pass.log

{{quiz:c4-incident-1}}

# Extra: send and the ancestors of coroutines

- `x = yield value` hands out the value and receives what comes from `send`.
- The first `next` primes the generator before the first `send`.
- Generators that receive values paved the way for `async`/`await`.

## ideia.md

```md
# Extra: send and the ancestors of coroutines
- `yield` is also an expression: in `x = yield value`, the generator hands out `value` and, on resuming, `x` receives what came from `gen.send(...)`.
- The first `next(gen)` runs to the first `yield`. Before it, `send` with anything other than `None` raises `TypeError`.
- `gen.close()` ends the generator.
- `return value` ends the generator, and the value goes in the `value` attribute of the `StopIteration`. The `for` ignores it, and `yield from` captures it.
- A `StopIteration` raised inside a generator body becomes a `RuntimeError` (PEP 479). Handle the empty case, for example with `next(it, None)`.
- Generators that receive values were Python's first coroutines, and `async`/`await` grows from that idea.
- See PEP 342, "Coroutines via Enhanced Generators", and PEP 380.
```

```notes
2 = "The value that comes in through `send` appears where the `yield` was."
5 = "A `return` in a generator is not an item: it rides inside the `StopIteration`."
6 = "Without the default in `next`, the empty case becomes a `RuntimeError` in here."
```

## average.py

```python
def averager():
    total = 0
    count = 0
    mean = None
    while True:
        value = yield mean
        total += value
        count += 1
        mean = total / count


gen = averager()
print(next(gen))
print(gen.send(10))
print(gen.send(20))
gen.close()
```

```output
None
10.0
15.0
```

```notes
6 = "`yield` is an expression: the value from `send` arrives here."
13 = "The first `next` runs to the first `yield` and hands out `None`."
14 = "`send(10)` resumes with `value = 10`, and the next `yield` returns the new mean."
16 = "`close` ends the generator."
```

## first_send.py

```python
def greeter():
    name = yield
    print("hello", name)


gen = greeter()
gen.send("Ada")
```

```output
Traceback (most recent call last):
  File "first_send.py", line 7, in <module>
    gen.send("Ada")
    ~~~~~~~~^^^^^^^
TypeError: can't send non-None value to a just-started generator
```

```notes
2 = "This `yield` waits for a value."
7 = "No `yield` is waiting yet, so `send` with a value fails."
```

## incident_header.log

{{quiz:c5-incident-1}}
