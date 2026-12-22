+++
title = "Memory and garbage collection"
npc = "Caretaker Baltazar Faxina"
hello = [
  "Nothing vanishes by magic here: either nothing points to the thing anymore, or someone comes to sweep.",
  "Today you learn to count references, break cycles, measure objects and find where memory grows.",
]
after = "When memory climbs, ask who still points to the object. Then measure, and only then change the code."

[techniques.refcounting-frees-at-once]
name = "Refcounting frees at once"
desc = "In CPython an object is freed when its last reference goes. Drop the reference with `del`, or let the variable leave scope, instead of calling the collector."

[techniques.weak-references-for-caches]
name = "Weak references for caches"
desc = "A cache that must not keep objects alive uses `weakref.WeakValueDictionary`: the entry disappears when the object dies."

[techniques.slots-for-many-small-objects]
name = "`__slots__` for many objects"
desc = "With many small objects that share the same fields, declare `__slots__` and save the dictionary of each one."

[techniques.tracemalloc-for-growth]
name = "`tracemalloc` for growth"
desc = "Take two snapshots, compare them by line and look at the line that grew most before changing anything."
+++

# Reference counting

- Each object counts the references that point to it.
- At zero, it is freed at once.

## ideia.md

```md
# Reference counting
- In CPython each object keeps a reference count. Binding a name, putting it in a list or passing it to a function raises the count.
- `del name` removes the name, not the object. The object dies when the count reaches zero.
- So freeing is immediate and predictable: it does not wait for a collector.
- `sys.getrefcount(x)` shows the count. It includes the temporary reference of its own argument.
- `__del__` runs when the object is destroyed. It is for observing, not for closing resources: use `with` for that.
- Another Python implementation may free later. Do not depend on the exact moment.
- See the Python docs, "sys" (getrefcount) and "Data model".
```

```notes
3 = "Removes the name."
4 = "No waiting."
```

## count_references.py

```python
import sys

backpack = []
print(sys.getrefcount(backpack))

alias = backpack
print(sys.getrefcount(backpack))

shelf = [backpack]
print(sys.getrefcount(backpack))

del alias, shelf
print(sys.getrefcount(backpack))
```

```output
2
3
4
2
```

```notes
4 = "The argument counts too."
6 = "Another name, one more."
```

## instant_death.py

```python
class Torch:
    def __del__(self):
        print("out")


torch = Torch()
other = torch
del torch
print("still lit")
del other
print("end")
```

```output
still lit
out
end
```

```notes
8 = "`other` still exists."
10 = "Last reference: freed here."
```

# Cycles and weak references

- A cycle never reaches zero; the cyclic collector finds it.
- A weak reference does not keep the object alive.

## ideia.md

```md
# Cycles and weak references
- If `a` points to `b` and `b` points to `a`, deleting the names zeroes neither count. That is a cycle.
- The cyclic collector (module `gc`) looks for unreachable groups and frees them from time to time. `gc.collect()` forces a pass and returns how many unreachable objects it found.
- Until then the cycle takes memory, along with everything it holds.
- `weakref.ref(x)` points without counting. After `x` dies, calling the reference returns `None`.
- `weakref.WeakValueDictionary` is a dictionary whose entries vanish when the value dies. `WeakSet` does something similar for a set.
- A plain dictionary at module level, used as a cache, never forgets: every object it holds lives until the process ends. The same goes for a list at module level.
- Not every type accepts a weak reference: `list`, `dict` and `int` do not.
- See the Python docs, "gc" and "weakref".
```

```notes
2 = "Counts never reach zero."
7 = "The cache that only grows."
```

## cycle.py

```python
import gc


class Node:
    def __init__(self, name):
        self.name = name
        self.pair = None

    def __del__(self):
        print("freed", self.name)


gc.disable()
a, b = Node("a"), Node("b")
a.pair, b.pair = b, a
del a, b
print("nothing freed yet")
print(gc.collect())
```

```output
nothing freed yet
freed a
freed b
2
```

```notes
13 = "No automatic passes, just for the demo."
16 = "Names go; the cycle stays."
18 = "The pass finds both."
```

## weak_cache.py

```python
import weakref


class Chart:
    def __init__(self, city):
        self.city = city


cache = weakref.WeakValueDictionary()
chart = Chart("harbor")
cache["harbor"] = chart
print(len(cache))
del chart
print(len(cache))
```

```output
1
0
```

```notes
9 = "Entries that do not hold on."
13 = "The object dies, the entry leaves."
```

## profile_cache_trap.py

{{quiz:c2-trap-1}}

## cycle_memory_incident.log

{{quiz:c2-incident-1}}

# Object sizes

- `sys.getsizeof` measures only the object, not what it points to.
- `__slots__` and `array` use less.

## ideia.md

```md
# Object sizes
- `sys.getsizeof(x)` returns the bytes of the object itself. For a list, that is the pointers, not the items.
- An ordinary instance keeps its fields in a `__dict__`, which is another object.
- `__slots__ = ("x", "y")` replaces the dictionary with fixed positions. Each instance gets smaller and takes no new fields.
- It pays off with many small objects. With a few, the gain does not repay the rigidity.
- `array("q", ...)` keeps the raw numbers side by side. A list keeps pointers to `int` objects.
- To measure what a group of objects costs, measure the group, for example with `tracemalloc`.
- See the Python docs, "Data model" (slots) and "array".
```

```notes
2 = "Shallow, not deep."
6 = "Raw numbers."
```

## sizes.py

```python
import sys
from array import array

numbers = [1] * 1000
print(sys.getsizeof([]))
print(sys.getsizeof(numbers))
print(sys.getsizeof(array("q", numbers)))
print(sys.getsizeof(["x" * 10_000]))
```

```output
56
8056
8080
64
```

```notes
6 = "A thousand 8-byte pointers."
8 = "The big string is not counted."
```

## slots.py

```python
import tracemalloc


class Plain:
    def __init__(self, x):
        self.x = x


class Slim:
    __slots__ = ("x",)

    def __init__(self, x):
        self.x = x


def cost(kind):
    tracemalloc.start()
    keep = [kind(i) for i in range(10_000)]
    used, _ = tracemalloc.get_traced_memory()
    tracemalloc.stop()
    return used


print(cost(Slim) < cost(Plain))
print(hasattr(Slim(1), "__dict__"))
```

```output
True
False
```

```notes
10 = "Fixed positions."
16 = "Measures the whole group."
25 = "No dictionary."
```

## memory_total_trap.py

{{quiz:c3-trap-1}}

## millions_of_points_incident.log

{{quiz:c3-incident-1}}

# Finding growth with tracemalloc

- `tracemalloc` credits each allocation to the line that made it.
- Comparing snapshots shows what grew.

## ideia.md

```md
# Finding growth with tracemalloc
- `tracemalloc.start()` begins recording where each memory block was allocated.
- `take_snapshot()` takes a picture. `after.compare_to(before, "lineno")` sorts the lines by the difference.
- Each statistic has the line, how many more blocks (`count_diff`) and how many more bytes (`size_diff`).
- The comparison shows growth, not guilt: a legitimate cache grows too. Read the line.
- Tracing costs memory and time. Turn it on to investigate, not by default.
- The numbers vary with machine and version. Compare snapshots from the same process.
- See the Python docs, "tracemalloc".
```

```notes
3 = "Sorts by the difference."
4 = "Blocks and bytes."
```

## where_grows.py

```python
import tracemalloc

history = []


def record():
    history.append(bytes(1000))


tracemalloc.start()
before = tracemalloc.take_snapshot()
for _ in range(200):
    record()
after = tracemalloc.take_snapshot()
top = after.compare_to(before, "lineno")[0]
print("line", top.traceback[0].lineno)
print("more blocks", top.count_diff >= 200)
```

```output
line 7
more blocks True
```

```notes
3 = "Module list: never emptied."
15 = "The biggest difference comes first."
16 = "Points at the `append` line."
```

## memory_climbs_incident.log

{{quiz:c4-incident-1}}

# Going deeper: immortal objects

- Some objects are never freed (PEP 683).
- The free-threaded build counts references differently.

## ideia.md

```md
# Going deeper: immortal objects
- `None`, `True`, `False` and other built-in objects are immortal: their count stays at a fixed value and neither rises nor falls (PEP 683).
- `sys.getrefcount(None)` returns a huge number, which does not say how many use the object.
- This avoids writing to those objects' memory on every use, which helps copies shared between processes and the free-threaded Python.
- In the free-threaded build (PEP 703), counting uses other techniques, such as biased counting for the owning thread.
- So never write logic that depends on the exact count.
- `sys._is_immortal(x)` is a CPython detail, good only for learning.
- See PEP 683, "Immortal Objects", and PEP 703.
```

```notes
3 = "A number that means nothing."
```

## immortals.py

```python
import sys

print(sys._is_immortal(None), sys._is_immortal([]))
print(sys.getrefcount(None) > 1_000_000)
print(sys._is_gil_enabled())
```

```output
True False
True
True
```

```notes
3 = "A new list is mortal."
5 = "The standard build has a GIL."
```
