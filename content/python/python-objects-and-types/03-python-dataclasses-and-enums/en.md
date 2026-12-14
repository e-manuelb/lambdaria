+++
title = "Dataclasses, enums and records"
npc = "Master Quill Ledger"
hello = [
  "Welcome to the registry. Every record in my shelves has a shape, and I will not file a record that has none.",
  "Today we learn how to let Python write the dull methods, how to freeze a record, how to name a closed set of choices, and how to pick the right container for a bundle of data.",
]
after = "Well filed. Give each mutable field its own factory, freeze the records that stand for a value, and name every closed choice with an enum."

[techniques.default-factory-for-mutable-fields]
name = "`default_factory` for mutable fields"
desc = "A list, dict or set cannot be a dataclass default. Write `field(default_factory=list)` so each new object builds its own, instead of all of them sharing one."

[techniques.frozen-for-value-objects]
name = "`frozen` for value objects"
desc = "A record that stands for a value, such as a version or a position, is declared `frozen=True`. It cannot change after it is built, it can be hashed, and `replace` makes a changed copy."

[techniques.enums-instead-of-magic-strings]
name = "Enums instead of magic strings"
desc = "Name a closed set of choices with an `Enum` or `StrEnum`. A typo in a member name fails at once, where a typo in a raw string is accepted and breaks something later."
+++

# Dataclasses

- `@dataclass` writes `__init__`, `__repr__` and `__eq__` from the fields.
- A mutable default needs `field(default_factory=...)`.
- Only annotated names are fields.

## ideia.md

```md
# Dataclasses
- `@dataclass` reads the annotated names in the class body, the fields, and writes `__init__`, `__repr__` and `__eq__` for you.
- The fields become the parameters of `__init__`, in the order you wrote them. A field with a default must come after the ones without.
- `__repr__` shows the class and every field. `__eq__` compares two objects of the same class, field by field.
- A name without an annotation is not a field. It stays an ordinary class attribute, shared by every instance.
- A list, dict or set as a default is refused with `ValueError`, because every object would share it.
- `field(default_factory=list)` calls `list()` for each new object, so each one gets its own.
- Compare: Lambdaria's Rust writes the same trio with `#[derive(Debug, Clone, PartialEq, Eq)]` on structs and enums of `crates/shared/src/protocol.rs`, such as `PlayerView` and `ErrorCode`.
- See the Python docs, "dataclasses", and PEP 557, Data Classes.
```

```notes
3 = "The order of the fields is the order of the positional arguments."
5 = "`tags = []` with no annotation would be shared, with no error."
```

## quest.py

```python
from dataclasses import dataclass, field


@dataclass
class Quest:
    title: str
    reward: int = 10
    tags: list[str] = field(default_factory=list)


a = Quest("Find the key")
b = Quest("Find the key")
a.tags.append("easy")
print(a)
print(a == b)
print(b.tags)
b.tags.append("easy")
print(a == b)
```

```output
Quest(title='Find the key', reward=10, tags=['easy'])
False
[]
True
```

```notes
4 = "The decorator reads the fields below and writes the methods."
8 = "A fresh list for every `Quest`."
14 = "`__repr__` came for free."
15 = "The tags differ, so the objects differ: `__eq__` compares every field."
16 = "`b` kept its own empty list."
```

## mutable_default.py

```python
from dataclasses import dataclass


try:
    @dataclass
    class Bag:
        items: list[str] = []
except ValueError as err:
    print(err)
```

```output
mutable default <class 'list'> for field items is not allowed: use default_factory
```

```notes
5 = "The check runs when the class is built, before any object exists."
```

## field_trap.py

{{quiz:c1-trap-1}}

## order_incident.log

{{quiz:c1-incident-1}}

# frozen, slots, order and replace

- `frozen=True` makes a record read only, and hashable.
- `slots=True` and `order=True` add memory savings and sorting.
- `replace` builds a changed copy.

## ideia.md

```md
# frozen, slots, order and replace
- `@dataclass(frozen=True)` blocks assignment to the fields: it raises `FrozenInstanceError`. Use it for a value object, one that is the same as another when its data is the same.
- With `eq=True` and `frozen=True` the class gets a `__hash__` made from its fields, so objects can go in sets and be dict keys.
- With `eq=True` and no `frozen`, `__hash__` is set to `None`: the objects are unhashable.
- `slots=True` keeps the fields in fixed slots instead of a `__dict__` per object. It saves memory and refuses new attribute names.
- `order=True` writes `<`, `<=`, `>` and `>=`, comparing the fields in order, like tuples.
- `dataclasses.replace(obj, field=value)` returns a new object with that field changed. The original stays as it was.
- `replace` copies the fields by reference: a list inside is shared by the old and the new object.
- See the Python docs, "dataclasses".
```

```notes
2 = "Use it for a version, a position or a price: things defined by their data."
4 = "The same rule as `__eq__` alone: hash and equality go together."
8 = "A shallow copy: it copies the references, not what they point to."
```

## frozen.py

```python
from dataclasses import dataclass, replace


@dataclass(frozen=True, order=True, slots=True)
class Version:
    major: int
    minor: int = 0


v = Version(1, 2)
w = replace(v, minor=3)
print(v, w)
print(v < w, v == Version(1, 2))
print(len({v, Version(1, 2), w}))
print(hasattr(v, "__dict__"))
v.major = 2
```

```output
Version(major=1, minor=2) Version(major=1, minor=3)
True True
2
False
Traceback (most recent call last):
  File "frozen.py", line 16, in <module>
    v.major = 2
    ^^^^^^^
  File "<string>", line 32, in __setattr__
dataclasses.FrozenInstanceError: cannot assign to field 'major'
```

```notes
4 = "Three options at once: read only, sortable, and no per-object `__dict__`."
11 = "A new `Version`: `v` is untouched."
13 = "`<` compares `(major, minor)` as a pair."
14 = "Two equal versions count once in a set."
15 = "With `slots`, there is no `__dict__`."
16 = "The frozen object refuses the assignment."
```

## no_hash.py

```python
from dataclasses import dataclass


@dataclass
class Cell:
    row: int
    col: int


print(Cell(0, 0) == Cell(0, 0))
print(Cell.__hash__)
seen = {Cell(0, 0)}
```

```output
True
None
Traceback (most recent call last):
  File "no_hash.py", line 12, in <module>
    seen = {Cell(0, 0)}
           ^^^^^^^^^^^^
TypeError: cannot use 'Cell' as a set element (unhashable type: 'Cell')
```

```notes
4 = "`eq=True` is the default, and without `frozen` it removes the hash."
11 = "`None`: this class has no hash."
12 = "A set needs a hash, so the program stops here."
```

## hash_incident.log

{{quiz:c2-incident-1}}

# Enum, StrEnum and match

- An `Enum` names a closed set of choices.
- A `StrEnum` member is also a string.
- `match` can test members.

## ideia.md

```md
# Enum, StrEnum and match
- An `Enum` is a closed set of named constants, such as `Phase.OPEN` and `Phase.CLOSED`. Each one is a member, with a `name` and a `value`.
- `auto()` picks the values for you, starting at 1.
- `Phase["OPEN"]` looks a member up by name, and `Phase(1)` by value. An unknown value raises `ValueError`.
- Compare members with `is`. A loop over the class gives them in written order.
- A `StrEnum` member is also a `str`: `Level.HARD == "hard"`.
- A raw string, like `"hrad"`, is accepted anywhere and fails late. `Level("hrad")` fails right there.
- `case Phase.OPEN:` in a `match` compares against the member. A dotted name is a value, not a new variable.
- See the Python docs, "enum".
```

```notes
4 = "Two ways in: by name with brackets, by value with parentheses."
7 = "The typo is caught where the text enters the program."
8 = "Without the dot, `case OPEN:` would bind a name and match anything."
```

## status.py

```python
from enum import Enum, StrEnum, auto


class Phase(Enum):
    OPEN = auto()
    CLOSED = auto()


class Level(StrEnum):
    EASY = "easy"
    HARD = "hard"


def describe(phase: Phase) -> str:
    match phase:
        case Phase.OPEN:
            return "doors open"
        case Phase.CLOSED:
            return "doors shut"


print(Phase.OPEN, Phase.OPEN.name, Phase.OPEN.value)
print(repr(Phase(2)), Phase["OPEN"] is Phase.OPEN)
print(Level("hard") == "hard", Level.EASY.upper())
print(describe(Phase.CLOSED))
print([p.name for p in Phase])
```

```output
Phase.OPEN OPEN 1
<Phase.CLOSED: 2> True
True EASY
doors shut
['OPEN', 'CLOSED']
```

```notes
5 = "`auto()` gives this member the value 1, and the next one 2."
9 = "A `StrEnum`: its members are real strings."
16 = "A dotted name compares with the member."
23 = "`Phase(2)` looks up by value and finds `CLOSED`."
```

## text_typo.py

```python
from enum import StrEnum


class Level(StrEnum):
    EASY = "easy"
    HARD = "hard"


raw = "hrad"
print(raw == "hard")
try:
    Level(raw)
except ValueError as err:
    print(err)
```

```output
False
'hrad' is not a valid Level
```

```notes
10 = "A typo in a raw string is just another string: no error."
12 = "The enum has a closed list, and the typo is not on it."
```

## status_incident.log

{{quiz:c3-incident-1}}

# Choosing a record

- A dataclass, a `NamedTuple`, a `TypedDict` and a dict are different tools.
- A tuple unpacks, a dict is open.
- Changing a record's shape changes its callers.

## ideia.md

```md
# Choosing a record
- A record is a small bundle of named data. Python has four common shapes for it.
- A `@dataclass` is a normal class: mutable unless `frozen=True`, equal only to its own class, and free to have methods and defaults.
- A `NamedTuple` is a tuple with field names. It is immutable, unpacks like a tuple (`x, y = p`), and equals a plain tuple with the same items.
- A `TypedDict` is an ordinary `dict` at run time. Its keys and value types exist only for a type checker, which comes later in this island.
- A plain `dict` suits data whose keys are not known beforehand.
- Pick by who uses the record. Callers that unpack want a tuple shape. Data read from JSON fits a `TypedDict`. Methods and validation want a dataclass.
- Changing a record's shape breaks its callers: unpacking a dict gives its keys, not its values.
- See the Python docs, "typing" (`NamedTuple`, `TypedDict`) and "dataclasses".
```

```notes
3 = "More than data: this one can carry methods."
4 = "A tuple with names: `p.x` and `p[0]` are the same item."
5 = "No new type at run time: the checker reads the annotations."
8 = "A shape change can pass silently when the sizes happen to match."
```

## records.py

```python
from dataclasses import dataclass
from typing import NamedTuple, TypedDict


class Point(NamedTuple):
    x: int
    y: int


class Shot(TypedDict):
    target: str
    power: int


@dataclass
class Spell:
    name: str
    cost: int


p = Point(3, 4)
x, y = p
print(p, p.x, x + y)
print(p == (3, 4))
s: Shot = {"target": "orc", "power": 7}
print(s, type(s).__name__)
print(Spell("fire", 5))
print(Spell("fire", 5) == ("fire", 5))
```

```output
Point(x=3, y=4) 3 7
True
{'target': 'orc', 'power': 7} dict
Spell(name='fire', cost=5)
False
```

```notes
5 = "A `NamedTuple` class: a tuple with names."
10 = "A `TypedDict` class: a description of a dict."
22 = "The tuple unpacks into two names."
24 = "A `NamedTuple` equals a plain tuple with the same items."
26 = "At run time `s` is only a `dict`."
28 = "A dataclass equals only its own class."
```

## tuple_incident.log

{{quiz:c4-incident-1}}

# Extra: how frozen is frozen

- `frozen` freezes the field names, not the objects they hold.
- `replace` makes a shallow copy.
- `frozendict` arrives in Python 3.15.

## ideia.md

```md
# Extra: how frozen is frozen
- `frozen=True` freezes each field's binding, not the object it points to. A list inside a frozen dataclass can still change.
- Such an object is also unhashable: its `__hash__` hashes the fields, and a list has no hash.
- `replace` is shallow too, so the copy and the original share that list.
- For a field that must not change, use a `tuple`, as in `members: tuple[str, ...]`.
- A `frozendict` is a read-only mapping, built in since Python 3.15 (PEP 814). It has no item assignment, and it is hashable when its keys and values are.
- `fd | {"k": 1}` gives a new `frozendict`. The original stays as it was.
- See the Python docs, "dataclasses", and PEP 814, Add frozendict built-in type.
```

```notes
2 = "A frozen object is only as stable as the things it holds."
6 = "`frozendict` is a built-in name: no import."
7 = "Merging builds a new mapping."
```

## squad.py

```python
from dataclasses import dataclass, field, replace


@dataclass(frozen=True)
class Squad:
    name: str
    members: list[str] = field(default_factory=list)


red = Squad("red", ["ana"])
red.members.append("bo")
blue = replace(red, name="blue")
print(red)
print(blue.members is red.members)
hash(red)
```

```output
Squad(name='red', members=['ana', 'bo'])
True
Traceback (most recent call last):
  File "squad.py", line 15, in <module>
    hash(red)
    ~~~~^^^^^
  File "<string>", line 23, in __hash__
TypeError: unhashable type: 'list'
```

```notes
11 = "The list is changed through the frozen object, with no error."
12 = "A shallow copy: the new squad shares the list."
15 = "Hashing the object hashes the list, and the list has no hash."
```

## frozen_dict.py

```python
prices = frozendict({"tea": 3, "ale": 5})
print(prices)
print(prices["tea"], prices == frozendict(ale=5, tea=3))
print(hash(prices) == hash(frozendict(ale=5, tea=3)))
more = prices | {"rum": 9}
print(type(more).__name__, len(more), len(prices))
prices["tea"] = 4
```

```output
frozendict({'tea': 3, 'ale': 5})
3 True
True
frozendict 3 2
Traceback (most recent call last):
  File "frozen_dict.py", line 7, in <module>
    prices["tea"] = 4
    ~~~~~~^^^^^^^
TypeError: 'frozendict' object does not support item assignment
```

```notes
1 = "No import: `frozendict` is built in from Python 3.15."
4 = "Equal mappings have equal hashes, whatever the key order."
5 = "A new `frozendict` with three items. `prices` keeps two."
7 = "Read only: assignment is refused."
```

## list_trap.py

{{quiz:c5-trap-1}}
