+++
title = "Names and mutability"
npc = "Master Nora Alias"
hello = [
  "Come in. Here we do not ask what a name holds, we ask what it points to.",
  "Today you learn when two names are one object, which objects may change, and how to copy without regret.",
]
after = "Well done. Compare values with ==, identity with is, and copy before you change what is shared."

[techniques.is-for-identity-eq-for-value]
name = "`is` for identity, `==` for value"
desc = "Use `==` to ask whether two objects hold equal values. Use `is` only to ask whether two names point to one object, as in `x is None`. Never use `is` to compare numbers or text."

[techniques.copy-before-mutating-shared]
name = "Copy before mutating a shared value"
desc = "Two names for one list are one list. Before a function or a second owner changes it, take a copy with a slice or `copy.copy`, or build and return a new value."

[techniques.deepcopy-for-nested-data]
name = "`deepcopy` for nested data"
desc = "A shallow copy makes a new outer container and keeps the same inner objects. When the data holds lists or dicts inside, use `copy.deepcopy` so the copy shares nothing."
+++

# Names, objects and identity

- Every value is an object, and a name points to it.
- `==` compares values. `is` compares identity.
- A second name for an object copies nothing.

## ideia.md

```md
# Names, objects and identity
- Every value is an object: numbers, text, lists and functions alike. Each has a type, and `type(x)` shows it.
- A name is not a box with a value inside. It is a label that points to an object.
- `b = a` puts a second label on the same object. Nothing is copied.
- `==` asks whether two objects have equal values. `is` asks whether two names point to one and the same object.
- Test for `None` with `is None`, because there is only one `None`.
- Assigning a name again moves its label to another object. The old object is not touched.
- See the Python docs, "Data model", on objects, values and types.
```

```notes
3 = "A label is not a box: the value lives in the object, and names only point to it."
5 = "`is` compares identity, which is a different question from equality."
6 = "`None` is a single object, so `is None` is the exact test."
```

## names.py

```python
a = [1, 2, 3]
b = a
c = [1, 2, 3]
print(a == c)
print(a is c)
print(a is b)
print(type(a).__name__, type(len).__name__, type(3).__name__)
```

```output
True
False
True
list builtin_function_or_method int
```

```notes
2 = "`b` is a second label on the same list, not a copy."
3 = "A new list that happens to hold equal values."
5 = "Equal values, but two objects, so `is` says `False`."
7 = "Lists, functions and numbers all have a type: all are objects."
```

## rebind.py

```python
hero = "Ada"
guest = hero
hero = "Bo"
print(guest)
print(hero is guest)
```

```output
Ada
False
```

```notes
3 = "This moves the label `hero` to another text. `guest` still points to `Ada`."
```

# Mutable and immutable

- Numbers, text and tuples never change after they are made.
- Lists, dicts and sets can change in place.
- `+=` changes a list in place, but rebuilds a tuple or a string.

## ideia.md

```md
# Mutable and immutable
- An immutable object never changes once made: numbers, strings and tuples.
- A mutable object can change in place: lists, dicts and sets.
- `+=` on a list extends the same list, so every other name for it sees the change.
- `+=` on a tuple, a string or a number builds a new object and moves the name to it.
- Item assignment, as in `t[0] = 1`, fails with `TypeError` on a tuple or a string.
- A tuple is fixed only on its own level: a list inside it can still change.
- See the Python docs, "Data model", on the standard type hierarchy.
```

```notes
4 = "A list changes in place, and a new list is not built."
5 = "A tuple needs a new object for every change, so `+=` cannot work in place."
7 = "A tuple fixes which objects it holds, not what those objects do inside."
```

## mutable.py

```python
tags = ["a", "b"]
before = tags
tags += ["c"]
print(before, before is tags)
pair = ("a", "b")
old = pair
pair += ("c",)
print(old, old is pair)
name = "ab"
other = name
name += "c"
print(other, other is name)
```

```output
['a', 'b', 'c'] True
('a', 'b') False
ab False
```

```notes
3 = "On a list, `+=` changes the same object, so `before` shows the new item."
7 = "A tuple cannot grow, so `pair` moves to a new, longer tuple."
8 = "`old` still holds the short tuple: another object."
11 = "Same for text: `+=` builds a new string, so `other` keeps `ab`."
```

## tuple_item.py

```python
loot = (1, [2])
loot[1].append(3)
print(loot)
loot[0] = 9
```

```output
(1, [2, 3])
Traceback (most recent call last):
  File "tuple_item.py", line 4, in <module>
    loot[0] = 9
    ~~~~^^^
TypeError: 'tuple' object does not support item assignment
```

```notes
2 = "The tuple holds that list, and the list itself may still change."
4 = "A slot of the tuple cannot be given another object."
```

## incident_position.log

{{quiz:c2-incident-1}}

# Aliases and arguments

- Two names for one list are aliases: a change shows in both.
- A call assigns each argument to its parameter. Nothing is copied.
- A function can change the caller's list, but cannot rebind the caller's name.

## ideia.md

```md
# Aliases and arguments
- Two names for one list are aliases: a change made through either name shows in both.
- A call assigns each argument to its parameter, as `=` does. No copy is made.
- This is called passing by assignment: the parameter is a new name for the caller's object.
- A method such as `append` changes the object, so the caller sees the change.
- `param = ...` only moves the local name, and the caller sees nothing. `param += ...` on a list changes the object itself.
- To keep the caller's data safe, copy it first (next chapter) or return a new value.
- In Rust, the C1 masters `rust-ownership-moves` and `rust-borrowing` show a compiler that refuses two names able to write the same value. Python lets every alias write.
- See the Python docs, "Programming FAQ", on how arguments are passed.
```

```notes
3 = "No copy is made when a call hands over an argument."
6 = "Two lines that look alike behave differently: one rebinds, the other mutates."
8 = "Compare with the Rust masters named here: aliasing a mutable value is a compile error there."
```

## aliases.py

```python
def add_loot(bag, item):
    bag.append(item)


def rename(title):
    title = title.upper()


party = ["Ada"]
roster = party
roster.append("Bo")
print(party)
add_loot(party, "map")
print(party)
label = "boss"
rename(label)
print(label)
```

```output
['Ada', 'Bo']
['Ada', 'Bo', 'map']
boss
```

```notes
11 = "`roster` is an alias, so this also changes `party`."
13 = "Inside `add_loot`, `bag` is another name for `party`, so the caller sees the new item."
16 = "`rename` only moves its own `title` label, so `label` stays as it was."
```

## plus_vs_iadd.py

```python
def with_plus(bag):
    bag = bag + ["x"]


def with_iadd(bag):
    bag += ["x"]


items = []
with_plus(items)
print(items)
with_iadd(items)
print(items)
```

```output
[]
['x']
```

```notes
2 = "`bag + [...]` builds a new list, and the label `bag` moves to it."
6 = "`bag += [...]` extends the list that the caller also holds."
```

## incident_config.log

{{quiz:c3-incident-1}}

# Copies

- A shallow copy is a new outer list that shares its inner objects.
- `copy.deepcopy` copies the inner objects too.
- `[row] * n` repeats one reference, not n rows.

## ideia.md

```md
# Copies
- `items[:]`, `list(items)`, `items.copy()` and `copy.copy(items)` make a shallow copy: a new outer list that holds the same inner objects.
- `copy.deepcopy(items)` copies the inner objects as well, at any depth.
- A shallow copy is enough for a list of numbers or text, because those cannot change inside.
- With lists or dicts inside, a shallow copy still shares them, and a change shows in the original.
- `[row] * 3` repeats one reference three times, so `[[0] * 3] * 3` is one row seen three times.
- Build separate rows with `[[0] * 3 for _ in range(3)]`, which runs `[0] * 3` once per row.
```

```notes
3 = "Deep means the whole tree, not only the first level."
6 = "The repeat copies the reference, never the row."
7 = "The expression after `for` is evaluated again for each row."
```

## copies.py

```python
import copy

grid = [[1, 2], [3, 4]]
sliced = grid[:]
shallow = copy.copy(grid)
deep = copy.deepcopy(grid)
grid[0].append(9)
print(sliced[0])
print(shallow[0])
print(deep[0])
print(sliced is grid, sliced[0] is grid[0], deep[0] is grid[0])
```

```output
[1, 2, 9]
[1, 2, 9]
[1, 2]
False True False
```

```notes
4 = "A new outer list, with the same two inner lists."
6 = "Only this copy builds new inner lists."
7 = "The change goes through an inner list that two copies share."
11 = "`sliced` is a new list, but its first row is the very same object."
```

## grid.py

```python
wrong = [[0] * 3] * 3
wrong[0][1] = 7
print(wrong)
right = [[0] * 3 for _ in range(3)]
right[0][1] = 7
print(right)
print(wrong[0] is wrong[2], right[0] is right[2])
```

```output
[[0, 7, 0], [0, 7, 0], [0, 7, 0]]
[[0, 7, 0], [0, 0, 0], [0, 0, 0]]
True False
```

```notes
1 = "One row, listed three times."
4 = "Three separate rows, each built by its own `[0] * 3`."
7 = "The rows of `wrong` are one object, and the rows of `right` are three."
```

## grid_trap.py

{{quiz:c4-trap-1}}

## incident_inventory.log

{{quiz:c4-incident-1}}

# Extra: reference counts and small numbers

- CPython counts the references to each object.
- `sys.getrefcount` shows the count, plus one for the call.
- `is` on numbers can seem to work. It is a detail, not a rule.

## ideia.md

```md
# Extra: reference counts and small numbers
- CPython keeps a count of the names and containers that refer to each object. At zero, the memory is freed.
- `sys.getrefcount(x)` shows it, plus one for the call's own argument. Compare with a baseline, not with a fixed number.
- `del name` removes a label, and the count drops by one.
- CPython reuses some small numbers, so `is` on two equal small ints can be `True`. Which numbers are shared is an implementation detail, and it changes between versions.
- Never use `is` to compare numbers or text. Keep `is` for `None` and for asking whether two names are one object.
- See the Python docs, "sys" (getrefcount) and "Data model".
```

```notes
2 = "At zero nobody points to the object, so its memory can be freed."
3 = "The argument of the call is one more reference, so read a difference."
5 = "A cache of small ints is why the example below can say `True`."
```

## refcount.py

```python
import sys

data = []
base = sys.getrefcount(data)
alias = data
print(sys.getrefcount(data) - base)
del alias
print(sys.getrefcount(data) - base)
```

```output
1
0
```

```notes
4 = "The baseline already counts `data` and the call's argument."
5 = "A new label means one more reference."
7 = "`del` removes the label, and the count goes back."
```

## small_ints.py

```python
a = int("100")
b = int("100")
print(a is b)
c = int("50000")
d = int("50000")
print(c is d)
print(c == d)
```

```output
True
False
True
```

```notes
3 = "Shared, because CPython caches small ints: this is not a rule of the language."
6 = "The same numeric value, but two objects."
7 = "`==` is the test that is true everywhere."
```

## incident_ids.log

{{quiz:c5-incident-1}}
