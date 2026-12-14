+++
title = "Built-in collections"
npc = "Master Ivo Bucket"
hello = [
  "Welcome to the stockroom. Every pile in here has a shelf that fits it, and picking the wrong shelf costs you later.",
  "Today you learn lists, dicts and sets, how to build them in one line, and which one to grab for the job.",
]
after = "Well sorted. Pick the structure by the question you ask, never trust the order of a set, and never change a collection while you loop over it."

[techniques.sorted-returns-sort-mutates]
name = "`sorted` returns, `sort` mutates"
desc = "`sorted(items)` leaves the list alone and returns a new sorted one. `items.sort()` reorders the list itself and returns `None`, so never write `ranking = items.sort()`."

[techniques.dict-get-for-optional-keys]
name = "`dict.get` for optional keys"
desc = "When a key may be missing, `d.get(key, default)` gives a default instead of raising `KeyError`. Use `d[key]` only when a missing key really is a bug."

[techniques.counter-and-defaultdict-over-manual-counting]
name = "`Counter` and `defaultdict` instead of manual counting"
desc = "Do not write the `if key in d` dance by hand. `Counter(items)` counts, and `defaultdict(list)` builds a missing group on first use."

[techniques.never-trust-set-order]
name = "Never trust the order of a set"
desc = "A set of strings iterates in a different order from one run to the next. When the order matters, print `sorted(s)`, or keep insertion order with `dict.fromkeys(items)`."

[techniques.never-mutate-while-iterating]
name = "Never mutate while iterating"
desc = "Adding or removing items of a collection inside a `for` over it skips items or raises an error. Loop over a copy, or build a new collection with a comprehension."
+++

# Lists, slices and sorting

- A list keeps its items in order.
- `append` adds one item, `extend` adds many.
- `sorted` returns a new list, `sort` changes the list itself.

## ideia.md

```md
# Lists, slices and sorting
- A list keeps its items in order, and a position counts from 0. A negative position counts from the end.
- `items[a:b]` is a slice: a new list with the positions from `a` up to, not including, `b`. `items[::2]` takes every second item.
- `append(x)` adds `x` as one item. `extend(xs)` adds each item of `xs`.
- `sorted(items)` returns a new list. `items.sort()` reorders the list itself and returns `None`.
- `key=` names a function that turns an item into the value to compare, as in `key=len`. `reverse=True` flips the order.
- The sort is stable: items that compare equal keep their old order.
- Do not add or remove items of a list while a `for` loop walks it. Chapter 4 shows why.
- See the Python docs, "Data Structures" and "Sorting Techniques".
```

```notes
5 = "Same job, opposite effects: one returns a new list, the other returns nothing."
6 = "The key function runs once per item, and the results decide the order."
7 = "Stability lets you sort by one key and then by another."
```

## slices.py

```python
bag = ["rope", "map", "torch", "key", "coin"]
print(bag[1:3])
print(bag[-2:])
print(bag[::2])
extra = ["gem", "ring"]
bag.append(extra)
print(len(bag))
bag = bag[:5]
bag.extend(extra)
print(len(bag), bag[-1])
```

```output
['map', 'torch']
['key', 'coin']
['rope', 'torch', 'coin']
6
7 ring
```

```notes
2 = "The end of a slice is left out, so this takes positions 1 and 2."
6 = "`append` adds the whole list as one item, so the length grows by 1."
9 = "`extend` adds each item of `extra` on its own, so the length grows by 2."
```

## sorting.py

```python
words = ["pear", "Fig", "apple", "kiwi"]
print(sorted(words))
print(sorted(words, key=str.lower))
print(sorted(words, key=len, reverse=True))
print(words)
answer = words.sort()
print(answer)
print(words)
```

```output
['Fig', 'apple', 'kiwi', 'pear']
['apple', 'Fig', 'kiwi', 'pear']
['apple', 'pear', 'kiwi', 'Fig']
['pear', 'Fig', 'apple', 'kiwi']
None
['Fig', 'apple', 'kiwi', 'pear']
```

```notes
2 = "`sorted` returns a new list, and `words` is left as it was."
3 = "Capital letters sort before small ones, unless the key lowercases the text."
4 = "`pear` and `kiwi` have the same length, so they keep their old order."
6 = "`sort` reorders `words` itself and returns `None`."
```

## incident_sort_none.log

{{quiz:c1-incident-1}}

# Dicts and counting

- A dict keeps insertion order.
- `get` and `setdefault` handle a missing key.
- `Counter` and `defaultdict` replace hand-written counting.

## ideia.md

```md
# Dicts and counting
- A dict maps keys to values and, since Python 3.7, remembers insertion order. Looping over it follows that order.
- `d[key]` raises `KeyError` when the key is missing. `d.get(key)` gives `None` instead, and `d.get(key, default)` gives your default.
- `d.setdefault(key, value)` returns the stored value, and first stores `value` if the key was missing.
- `defaultdict(list)` builds the missing value by calling `list`, so `d[key].append(x)` needs no check. Even reading a missing key stores it.
- `Counter(items)` counts how often each item appears. A missing item counts as 0, and `most_common(n)` lists the top ones.
- Do not add or remove keys of a dict while looping over it: Python stops with a `RuntimeError`.
- See the Python docs, "Built-in Types" (mapping types) and "collections".
```

```notes
3 = "Choose by meaning: `get` when a miss is normal, `d[key]` when a miss is a bug."
5 = "A group appears the first time it is used, with no `if` in your code."
6 = "A `Counter` is a dict of counts, so it can replace a loop that adds one."
```

## dict_basics.py

```python
stock = {"rope": 3, "map": 1}
stock["torch"] = 5
stock["map"] = 2
print(list(stock))
print(stock.get("key"))
print(stock.get("key", 0))
shelves = {}
shelves.setdefault("tools", []).append("saw")
shelves.setdefault("tools", []).append("axe")
print(shelves)
print(stock["key"])
```

```output
['rope', 'map', 'torch']
None
0
{'tools': ['saw', 'axe']}
Traceback (most recent call last):
  File "dict_basics.py", line 11, in <module>
    print(stock["key"])
          ~~~~~^^^^^^^
KeyError: 'key'
```

```notes
4 = "Keys come out in the order they were first added. Changing `map` did not move it."
6 = "A default hides the miss, which is right only when a default makes sense."
9 = "The list is already there, so `setdefault` returns it and `axe` joins `saw`."
11 = "A missing key is an error here, and the last line of the traceback names it."
```

## counting.py

```python
from collections import Counter, defaultdict

words = "red blue red green blue red".split()
count = Counter(words)
print(count.most_common(2))
print(count["black"])
groups = defaultdict(list)
for word in words:
    groups[len(word)].append(word)
print(dict(groups))
groups[9]
print(9 in groups)
```

```output
[('red', 3), ('blue', 2)]
0
{3: ['red', 'red', 'red'], 4: ['blue', 'blue'], 5: ['green']}
True
```

```notes
6 = "A word that never appeared counts as 0, and no error is raised."
9 = "The first word of each length finds no list, and `defaultdict` makes one."
11 = "Only reading a missing key stores an empty list under it."
```

## incident_missing_key.log

{{quiz:c2-incident-1}}

# Sets and frozenset

- A set holds each value once.
- Lookup is fast, but the order is not yours.
- A `frozenset` cannot change, so it can be a key.

## ideia.md

```md
# Sets and frozenset
- A set holds each value once and has no positions. `{1, 2}` builds one, and `set()` an empty one, because `{}` is an empty dict.
- `x in s` is fast however big the set is: it hashes `x` and jumps to the spot. A list checks its items one by one.
- `&` keeps what is in both sets, `|` joins them, and `-` keeps what is only in the left one.
- Items must be hashable: a list cannot go in a set, but a tuple of numbers or text can.
- A `frozenset` cannot change, so it is hashable too: it can be a dict key.
- Python seeds the hash of every `str` and `bytes` anew at each start, so a set of strings loops in a different order on each run.
- Never trust the order of a set: print `sorted(s)`, or use `dict.fromkeys(items)` for unique items in insertion order.
- See the Python docs, "Built-in Types" (set types).
```

```notes
3 = "A set answers in the same time for 10 items or 10 million."
7 = "So the lesson never prints a raw set."
8 = "Sort for a fixed order. Use `dict.fromkeys` for the order of first appearance."
```

## sets.py

```python
seen = {"ana", "bo"}
seen.add("ana")
seen.add("cy")
print(len(seen), "bo" in seen)
left = {"x", "y", "z"}
right = {"y", "z", "w"}
print(sorted(left & right), sorted(left | right), sorted(left - right))
route = frozenset({"a", "b"})
cost = {route: 7}
print(cost[frozenset({"b", "a"})])
```

```output
3 True
['y', 'z'] ['w', 'x', 'y', 'z'] ['x']
7
```

```notes
2 = "Adding a value that is already there changes nothing."
7 = "Every result goes through `sorted`, so the print has a fixed order."
8 = "A frozenset can be a key: it never changes under the dict."
10 = "Equal sets find the same key, in any written order."
```

## dedupe.py

```python
tags = ["b", "a", "b", "c", "a"]
print(sorted(set(tags)))
print(list(dict.fromkeys(tags)))
print(len(set(tags)) == len(tags))
```

```output
['a', 'b', 'c']
['b', 'a', 'c']
False
```

```notes
2 = "`set` drops the repeats, and `sorted` gives the result a fixed order."
3 = "Dict keys are unique and keep insertion order."
```

## incident_report_order.log

{{quiz:c3-incident-1}}

# Comprehensions

- A comprehension builds a list, a dict or a set in one expression.
- Build a new collection instead of removing items while you loop.
- Python 3.15 lets a comprehension unpack with `*` and `**`.

## ideia.md

```md
# Comprehensions
- `[f(x) for x in xs if test]` builds a list. `{k: v for ...}` builds a dict, and `{x for ...}` builds a set.
- A comprehension builds a new collection and leaves the source alone. It reads better than a loop with `append` and an `if`.
- Never mutate while iterating: `remove` inside a `for` shifts the later items left, so the loop skips the item after each removal. Build a new list, or loop over a copy.
- Python 3.15 adds unpacking in comprehensions (PEP 798): `[*row for row in rows]` joins the rows into one list, and `{**d for d in dicts}` merges dicts.
- Before 3.15, the same flat list needed two loops: `[x for row in rows for x in row]`.
- In a merged dict, a later key wins over an earlier one.
- See PEP 798, "Unpacking in Comprehensions", and the Python docs, "Data Structures" (list comprehensions).
```

```notes
4 = "A loop that removes from its own list reads items that moved: the loop is the bug."
5 = "`*row` adds every item of `row`, where `row` alone would add the list as one item."
7 = "Dicts are merged left to right, so the last one wins."
```

## comprehensions.py

```python
prices = {"rope": 5, "map": 12, "torch": 3}
cheap = [name for name, cost in prices.items() if cost < 10]
double = {name: cost * 2 for name, cost in prices.items()}
sizes = {len(name) for name in prices}
print(cheap)
print(double)
print(sorted(sizes))
```

```output
['rope', 'torch']
{'rope': 10, 'map': 24, 'torch': 6}
[3, 4, 5]
```

```notes
2 = "The `if` at the end keeps only the names that pass the test."
3 = "The same shape with `key: value` builds a dict."
4 = "Braces around one value build a set, and the print sorts it."
```

## remove_loop.py

```python
nums = [2, 4, 6, 7, 8]
for n in nums:
    if n % 2 == 0:
        nums.remove(n)
print(nums)
nums = [2, 4, 6, 7, 8]
print([n for n in nums if n % 2 != 0])
print(nums)
```

```output
[4, 7]
[7]
[2, 4, 6, 7, 8]
```

```notes
4 = "Removing an item moves the next one into the spot the loop just left, so that one is skipped."
7 = "The comprehension keeps the odd numbers in a new list."
8 = "The source list is untouched."
```

## unpacking.py

```python
rows = [[1, 2], [3], [4, 5]]
print([x for row in rows for x in row])
print([*row for row in rows])
defaults = [{"hp": 10}, {"mp": 4}, {"hp": 12}]
print({**d for d in defaults})
print(sorted({*row for row in rows}))
```

```output
[1, 2, 3, 4, 5]
[1, 2, 3, 4, 5]
{'hp': 12, 'mp': 4}
[1, 2, 3, 4, 5]
```

```notes
2 = "The old way: two loops in one comprehension."
3 = "The 3.15 way: `*row` unpacks each row into the result."
5 = "`hp` is 12, because the last dict with that key wins."
```

## trap_remove.py

{{quiz:c4-trap-1}}

# Extra: deque, heapq, bisect and choosing

- `deque` is a queue with fast ends.
- `heapq` gives the smallest item next.
- `bisect` searches a list that is already sorted.

## ideia.md

```md
# Extra: deque, heapq, bisect and choosing
- `collections.deque` is a queue with fast `append` and `popleft`. `deque(maxlen=n)` drops the oldest item when a new one does not fit.
- `list.pop(0)` shifts every item, so a plain list is a slow queue.
- `heapq` keeps a list as a heap: `heappush` adds an item, and `heappop` removes the smallest. `nsmallest(n, items)` gives the n smallest.
- `bisect` finds a position in a list that is already sorted. `bisect_left` and `bisect_right` differ on equal items, and `insort` inserts and keeps the order.
- On a list that is not sorted, `bisect` still answers, but the answer means nothing.
- In Rust, `BTreeMap` and `BTreeSet` in `crates/shared/src/progress.rs` keep keys sorted, so the saved progress always lists them in one fixed order. A Python dict keeps insertion order, and a set promises none.
- Choose by the question you ask: the table has the shelf for each one.
- See the Python docs, "collections", "heapq" and "bisect".
```

```notes
3 = "Removing from the front of a list moves every item after it."
5 = "A list may hold equal items, so there are two spots to name: before them and after them."
6 = "`bisect` never checks that the list is sorted: it trusts you."
7 = "A comparison with Lambdaria's Rust, not Python code: there, the sorted order is chosen on purpose."
```

```panel
kind = "table"
title = "Which structure?"
header = ["Your question", "Reach for"]
rows = [
  ["The item at a position, in order", "`list`"],
  ["The value for a key", "`dict`"],
  ["Is it in? Or: no repeats", "`set`"],
  ["Add and take from both ends", "`deque`"],
  ["Always the smallest next", "`heapq`"],
  ["Where does it fit in a sorted list", "`bisect`"],
]
```

## queues.py

```python
import heapq
from collections import deque

recent = deque(maxlen=3)
for n in range(1, 6):
    recent.append(n)
recent.appendleft(0)
print(list(recent))
jobs = []
for job in [(3, "sweep"), (1, "deploy"), (2, "test")]:
    heapq.heappush(jobs, job)
print(heapq.heappop(jobs))
print(heapq.nsmallest(2, [9, 4, 7, 1]))
```

```output
[0, 3, 4]
(1, 'deploy')
[1, 4]
```

```notes
4 = "At most three items fit, so the oldest ones fall off the left."
7 = "The deque is full, so adding on the left pushes the right-most item out."
12 = "Tuples compare by their first number, so the smallest priority comes out first."
```

## search.py

```python
import bisect

levels = [10, 20, 40, 80]
print(bisect.bisect_left(levels, 40), bisect.bisect_right(levels, 40))
bisect.insort(levels, 30)
print(levels)
```

```output
2 3
[10, 20, 30, 40, 80]
```

```notes
4 = "40 is in the list: left gives the spot before it, right gives the spot after."
5 = "`insort` found the spot for 30 and kept the list sorted."
```

## incident_bisect.log

{{quiz:c5-incident-1}}
