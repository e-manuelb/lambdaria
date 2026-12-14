+++
title = "Classes and special methods"
npc = "Master Teodora Molde"
hello = [
  "Come in and mind the shelves. Every thing in my workshop was cast from a mold, and the mold is a class.",
  "Today we learn what a class keeps for everyone, what each object keeps for itself, and how to teach Python to show, compare and guard your objects.",
]
after = "Well cast. Keep shared data in the class on purpose, define equality and hash together, and let a property guard what must always be true."

[techniques.class-attributes-are-shared]
name = "Class attributes are shared"
desc = "A name in the class body is one object for every instance. Put constants there, never a list or a dict that instances will change. Build mutable state in `__init__`."

[techniques.eq-and-hash-together]
name = "`__eq__` and `__hash__` together"
desc = "Defining `__eq__` sets `__hash__` to `None`. If the objects go in a set or are dict keys, define `__hash__` too, from the same data that `__eq__` compares."

[techniques.property-keeps-the-invariant]
name = "`@property` keeps the invariant"
desc = "Store the value under a private name and expose it through a property whose setter checks the rule. Every assignment, even the one in `__init__`, goes through the check."
+++

# Classes and attributes

- `class` defines a type, and calling it builds an instance.
- `__init__` sets what each instance owns.
- A name in the class body is shared by all instances.

## ideia.md

```md
# Classes and attributes
- `class Name:` defines a new type. Calling `Name(...)` builds an object, an instance of it.
- `__init__` runs on every new instance. `self` is that instance, and `self.hp = 30` stores an instance attribute.
- A name written in the class body is a class attribute: one value for every instance.
- Reading `obj.x` looks in the instance first, then in the class.
- Assigning `obj.x = 1` always writes to the instance. It hides the class value for that object only.
- A mutable class attribute, such as a list, is one object for all instances: a change through any of them shows in every one.
- `vars(obj)` shows the attributes the instance owns.
- See the Python docs, "Classes", in the tutorial.
```

```notes
3 = "`__init__` is not called by you: building the object calls it."
4 = "Class attributes suit constants. State that changes belongs to the instance."
6 = "The instance gets its own name. The class keeps its own value."
7 = "That is why a class-level list leaks between objects."
```

## hero.py

```python
class Hero:
    realm = "Lambdaria"

    def __init__(self, name, hp):
        self.name = name
        self.hp = hp

    def hit(self, damage):
        self.hp -= damage


ada = Hero("Ada", 30)
bo = Hero("Bo", 25)
ada.hit(8)
print(ada.name, ada.hp)
print(bo.name, bo.hp)
print(ada.realm, bo.realm, Hero.realm)
print(type(ada).__name__)
```

```output
Ada 22
Bo 25
Lambdaria Lambdaria Lambdaria
Hero
```

```notes
2 = "Written in the class body, so `realm` is one value shared by all heroes."
5 = "`self.name` is stored on the new instance."
9 = "Only `ada` loses hit points: `bo` has its own `hp`."
17 = "Through an instance or through the class, the same shared value."
```

## shadow.py

```python
class Hero:
    realm = "Lambdaria"
    count = 0

    def __init__(self, name):
        self.name = name
        Hero.count += 1


ada = Hero("Ada")
bo = Hero("Bo")
bo.realm = "Exile"
print(ada.realm, bo.realm, Hero.realm)
print("realm" in vars(ada), "realm" in vars(bo))
print(Hero.count, ada.count)
```

```output
Lambdaria Exile Lambdaria
False True
2 2
```

```notes
7 = "Written through the class name, this changes the shared counter."
12 = "Assigning through `bo` creates an instance attribute that hides the class one."
14 = "Only `bo` owns a `realm`."
```

## attribute_trap.py

{{quiz:c1-trap-1}}

## incident_constructor.log

{{quiz:c1-incident-1}}

# Showing, comparing and hashing

- `__repr__` is for developers, `__str__` is for players.
- `__eq__` defines `==`, and removes `__hash__`.
- `total_ordering` completes the comparisons.

## ideia.md

```md
# Showing, comparing and hashing
- `__repr__` is for developers and logs. Make it identify the object. `repr(x)` calls it, and a list shows its items with it.
- `__str__` is for players. `print(x)` and `str(x)` use it, and use `__repr__` when `__str__` is missing.
- `__eq__` defines `==`. Return `NotImplemented` for a type you do not know.
- Defining `__eq__` sets `__hash__` to `None`: the class becomes unhashable, so it cannot go in a set or be a dict key.
- Objects that are equal must have equal hashes. Define both, from the same data.
- `functools.total_ordering` builds `<=`, `>` and `>=` from `__eq__` and one of `<`, `<=`, `>`, `>=`.
- Compare: Lambdaria's Rust derives `Debug`, `PartialEq`, `Eq` and `Hash` on the id types of `crates/shared/src/content.rs`, and writes `Display` by hand.
- See the Python docs, "Data model", special method names.
```

```notes
5 = "A set finds objects by hash first, so it needs a hash."
6 = "Equal objects with different hashes would sit in two buckets of one set."
```

## show.py

```python
class Item:
    def __init__(self, name, weight):
        self.name = name
        self.weight = weight

    def __repr__(self):
        return f"Item({self.name!r}, {self.weight})"

    def __str__(self):
        return f"{self.name} ({self.weight} kg)"


rope = Item("rope", 2)
print(rope)
print(repr(rope))
print([rope])
print(f"{rope!r}")
```

```output
rope (2 kg)
Item('rope', 2)
[Item('rope', 2)]
Item('rope', 2)
```

```notes
7 = "The `repr` looks like the call that builds the object. `!r` quotes the name."
16 = "A list shows its items with `repr`, and so does `!r` in an f-string."
```

## eq_hash.py

```python
from functools import total_ordering


@total_ordering
class Rank:
    def __init__(self, level):
        self.level = level

    def __eq__(self, other):
        if not isinstance(other, Rank):
            return NotImplemented
        return self.level == other.level

    def __lt__(self, other):
        if not isinstance(other, Rank):
            return NotImplemented
        return self.level < other.level

    def __hash__(self):
        return hash(self.level)


class Loose:
    def __eq__(self, other):
        return True


a, b, c = Rank(3), Rank(3), Rank(5)
print(a == b, a is b)
print(a <= c, c > a, a >= b)
print(len({a, b, c}))
print(Loose.__hash__)
```

```output
True False
True True True
2
None
```

```notes
14 = "Only `<` is written. `total_ordering` derives the rest."
32 = "Defining `__eq__` alone left `__hash__` as `None`."
```

## incident_hash.log

{{quiz:c2-incident-1}}

## incident_repr.log

{{quiz:c2-incident-2}}

# property and private names

- `@property` makes a method read like an attribute.
- A setter can refuse a bad value.
- `_name` is a convention, `__name` is renamed.

## ideia.md

```md
# property and private names
- `@property` turns a method into an attribute you read without parentheses: `w.gold`.
- `@name.setter` runs code on `w.gold = value`, so the class can refuse a bad value.
- Use it to keep an invariant, a rule that must always hold, such as "gold is never negative".
- Store the real value under a private name, like `_gold`, and let the property guard it.
- `self.gold = gold` in `__init__` goes through the setter too, so the first value is checked.
- Without a setter the property is read only: assigning to it raises `AttributeError`.
- `_name` is a convention: "internal, please do not touch". Python does not enforce it.
- `__name`, with two leading underscores, is stored as `_Class__name`. It avoids clashes with subclasses. It is not security.
- `raise ValueError("...")` stops the call with that error, and the caller sees a traceback.
- See the Python docs, "Classes" (private variables), and "Built-in Functions", `property`.
```

```notes
3 = "The setter runs on every assignment to the name."
4 = "Check the rule in one place, and no caller can skip it."
6 = "Even the first value goes through the one door."
7 = "A property with no setter protects the value from assignment."
9 = "The renaming is a way to avoid accidents, not a lock."
```

## wallet.py

```python
class Wallet:
    def __init__(self, gold):
        self.gold = gold

    @property
    def gold(self):
        return self._gold

    @gold.setter
    def gold(self, value):
        if value < 0:
            raise ValueError("gold cannot be negative")
        self._gold = value


w = Wallet(10)
w.gold += 5
print(w.gold)
w.gold = -1
```

```output
15
Traceback (most recent call last):
  File "wallet.py", line 19, in <module>
    w.gold = -1
    ^^^^^^
  File "wallet.py", line 12, in gold
    raise ValueError("gold cannot be negative")
ValueError: gold cannot be negative
```

```notes
3 = "Even the first value goes through the setter."
6 = "The getter: `w.gold` is a call, with no parentheses."
12 = "The rule lives in one place."
17 = "`+=` reads through the getter and writes through the setter."
19 = "The setter refuses the value and the program stops here."
```

## vault.py

```python
class Vault:
    def __init__(self):
        self._open = True
        self.__code = 1234


v = Vault()
print(v._open)
print(sorted(vars(v)))
print(v._Vault__code)
print(v.__code)
```

```output
True
['_Vault__code', '_open']
1234
Traceback (most recent call last):
  File "vault.py", line 11, in <module>
    print(v.__code)
          ^^^^^^^^
AttributeError: 'Vault' object has no attribute '__code'
```

```notes
3 = "One underscore: a hint to readers, nothing more."
4 = "Inside the class body, `__code` is stored as `_Vault__code`."
9 = "The stored names show the renaming."
11 = "Outside the class the name is not renamed, so it is not found."
```

## property_trap.py

{{quiz:c3-trap-1}}

# Inheritance, super and factories

- A subclass reuses and replaces the parent's methods.
- `super()` follows the MRO.
- `@classmethod` builds objects, `@staticmethod` is a plain function.

## ideia.md

```md
# Inheritance, super and factories
- `class Mage(Unit):` makes `Mage` a subclass: it gets the methods and attributes of `Unit` and may replace them.
- A subclass `__init__` must call `super().__init__(...)` to run the parent's setup. Forget it and the parent's attributes never exist.
- `super()` finds the next class in the MRO, the method resolution order: the list of classes Python searches, in order. `Mage.__mro__` shows it.
- With `class D(B, C)`, the MRO tries `B` before `C`, and the parent they share comes after both.
- `@classmethod` receives the class as `cls`. A factory such as `cls("small", 10)` builds the subclass it was called on.
- `@staticmethod` receives nothing extra: a plain function placed in the class for tidiness.
- `isinstance(obj, Unit)` is true for instances of subclasses too.
- See the Python docs, "Classes" (inheritance), and "Built-in Functions", `classmethod`.
```

```notes
3 = "A missing `super().__init__` is a common reason for `AttributeError`."
4 = "It is a list, so there is always one clear answer to where a name comes from."
5 = "The order you write the parents in decides who wins."
6 = "Called on a subclass, `cls` is that subclass."
```

## inheritance.py

```python
class Unit:
    def __init__(self, name, hp):
        self.name = name
        self.hp = hp

    def describe(self):
        return f"{self.name} with {self.hp} hp"


class Mage(Unit):
    def __init__(self, name, hp, mana):
        super().__init__(name, hp)
        self.mana = mana

    def describe(self):
        return super().describe() + f" and {self.mana} mana"


m = Mage("Ila", 20, 50)
print(m.describe())
print(Mage.__mro__)
print(isinstance(m, Unit))
```

```output
Ila with 20 hp and 50 mana
(<class '__main__.Mage'>, <class '__main__.Unit'>, <class 'object'>)
True
```

```notes
12 = "The parent's `__init__` sets `name` and `hp`."
16 = "`super().describe()` reuses the parent's text and adds to it."
21 = "Search order: `Mage`, then `Unit`, then `object`."
```

## factories.py

```python
class Potion:
    def __init__(self, name, heal):
        self.name = name
        self.heal = heal

    @classmethod
    def small(cls):
        return cls("small", 10)

    @staticmethod
    def is_valid_heal(heal):
        return 0 < heal <= 100

    def __repr__(self):
        return f"{type(self).__name__}({self.name!r}, {self.heal})"


class Elixir(Potion):
    pass


print(Potion.small())
print(Elixir.small())
print(Potion.is_valid_heal(150))
```

```output
Potion('small', 10)
Elixir('small', 10)
False
```

```notes
8 = "`cls` is the class the call came through."
11 = "No `self` and no `cls`: just a function stored in the class."
23 = "The factory returned an `Elixir`, not a `Potion`."
```

## incident_super.log

{{quiz:c4-incident-1}}

# Extra: descriptors

- A descriptor is an object with `__get__`, and maybe `__set__`.
- `property` and methods are descriptors.
- One descriptor can guard many attributes.

## ideia.md

```md
# Extra: descriptors
- A descriptor is an object stored in a class with a `__get__` method, and often `__set__`.
- Python calls them when you read or assign that name through an instance: `box.size = 3` runs `__set__`.
- `property` is a descriptor, and so is every function in a class: its `__get__` builds a bound method that remembers the instance.
- `__set_name__` tells a descriptor the name it was given in the class body.
- A descriptor with `__set__` wins over the instance's own attributes.
- One descriptor class can guard many attributes: write the rule once, reuse it.
- See the Python docs, "Descriptor Guide".
```

```notes
4 = "This is the machinery `@property` hides."
7 = "Reuse beats copying a property for each attribute."
```

## descriptor.py

```python
class Positive:
    def __set_name__(self, owner, name):
        self.slot = "_" + name

    def __get__(self, obj, owner=None):
        if obj is None:
            return self
        return getattr(obj, self.slot)

    def __set__(self, obj, value):
        if value <= 0:
            raise ValueError(f"{self.slot[1:]} must be positive")
        setattr(obj, self.slot, value)


class Crate:
    weight = Positive()
    volume = Positive()

    def __init__(self, weight, volume):
        self.weight = weight
        self.volume = volume


c = Crate(4, 9)
print(c.weight, c.volume)
print(type(Crate.weight).__name__)
print(sorted(vars(c)))
c.volume = 0
```

```output
4 9
Positive
['_volume', '_weight']
Traceback (most recent call last):
  File "descriptor.py", line 29, in <module>
    c.volume = 0
    ^^^^^^^^
  File "descriptor.py", line 12, in __set__
    raise ValueError(f"{self.slot[1:]} must be positive")
ValueError: volume must be positive
```

```notes
3 = "`slot` is the private name where the value really lives."
8 = "Reading `c.weight` runs this method."
10 = "`c.weight = 4` runs the method above, not a plain assignment."
17 = "One descriptor per attribute, created in the class body."
28 = "The values sit under `_weight` and `_volume`."
```

## door.py

```python
class Door:
    def open(self):
        return "creak"


d = Door()
bound = d.open
print(bound())
print(Door.open(d))
print(bound.__self__ is d)
print(type(Door.__dict__["open"]).__name__)
print(hasattr(Door.open, "__get__"))
```

```output
creak
creak
True
function
True
```

```notes
7 = "A function's `__get__` builds a bound method."
10 = "The bound method keeps `d` as `__self__`."
12 = "A plain function has `__get__`: that is how `self` gets filled in."
```
