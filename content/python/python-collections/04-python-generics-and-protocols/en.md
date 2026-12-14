+++
title = "Generics and protocols"
npc = "Master Sorrel Socket"
hello = [
  "Welcome to the socket workshop. Every plug here fits by its pins, not by the name on its box, and I am the one who tests the fit.",
  "Today you learn to ask for just what a function needs, to describe it with a protocol, and to let one function serve many types without losing track of which.",
]
after = "A good fit. Ask for the least you use, describe it with a small protocol, and let the type parameter carry the type through."

[techniques.abstract-types-for-parameters]
name = "Abstract types for parameters"
desc = "Type a parameter with the least the body uses: `Iterable` to loop, `Sequence` to index, `Mapping` to look up by key. Then a list, a tuple or a generator all fit, and a `set` is turned away only where order matters."

[techniques.protocol-for-what-you-need]
name = "A `Protocol` for what you need"
desc = "When a function calls a method or two on objects you do not own, describe them with a small `Protocol`. Any class with those methods fits, and mypy reports a plugin that lacks one before the code runs."

[techniques.generic-keeps-the-type]
name = "Generics keep the type"
desc = "Write `def first[T](items: Sequence[T]) -> T` instead of returning `Any` or `object`. The caller gets the element type back, and a read-only `Sequence` accepts a list of subclasses where an invariant `list` does not."
+++

# Duck typing and abstract parameter types

- Python asks what an object can do, not what it is called.
- `Iterable`, `Sequence` and `Mapping` from `collections.abc` name what a parameter needs.
- A narrow `list` hint turns away callers that would have worked.

## ideia.md

```md
# Duck typing and abstract parameter types
- Duck typing: if an object has the methods a function calls, the function works with it, whatever its class.
- `collections.abc` names common abilities: `Iterable` (can be looped over), `Sequence` (also has a length and positions) and `Mapping` (read by key).
- Use them for parameters. `Iterable[int]` accepts a list, a tuple, a `range`, a generator and a class of your own with `__iter__`.
- Ask for the least the body uses: to loop, `Iterable`; to index, `Sequence`. A `list` hint turns away a tuple for no reason.
- A `set` is `Iterable` but not `Sequence`: it has no positions. mypy tells them apart before the code runs.
- Accept abstract types and return concrete ones, such as `list[int]`.
- A `str` is an `Iterable[str]` too, one character at a time, so a bare text passes where a list of names was meant.
- See the Python docs, "collections.abc".
```

```notes
4 = "Any of these fits, with no base class in common."
5 = "The hint is a promise about what the body really uses."
8 = "mypy accepts this call. If a text must not pass, check for it yourself."
```

## ducks.py

```python
from collections.abc import Iterable, Iterator


class Crate:
    def __init__(self, weights: list[int]) -> None:
        self.weights = weights

    def __iter__(self) -> Iterator[int]:
        return iter(self.weights)


def total(weights: Iterable[int]) -> int:
    return sum(weights)


print(total([4, 6]))
print(total((5, 5, 5)))
print(total(range(5)))
print(total(w * 2 for w in [1, 2, 3]))
print(total(Crate([7, 8])))
```

```output
10
15
10
12
15
```

```notes
8 = "No base class: having `__iter__` is enough to be iterable."
12 = "Asks only for what the body does: loop."
19 = "A generator has no length and no positions, and still fits."
```

## param_types.py

```python
from collections.abc import Iterable, Mapping, Sequence


def last_word(words: Sequence[str]) -> str:
    return words[-1]


def count_words(words: Iterable[str]) -> int:
    return sum(1 for _ in words)


def price_of(prices: Mapping[str, int], name: str) -> int:
    return prices[name]


print(last_word(["a", "b"]))
print(last_word({"a", "b"}))
print(count_words({"a", "b"}))
print(price_of({"bow": 9}, "bow"))
```

```output
param_types.py:17: error: Argument 1 to "last_word" has incompatible type "set[str]"; expected "Sequence[str]"  [arg-type]
Found 1 error in 1 file (checked 1 source file)
```

```notes
5 = "A `Sequence` promises positions, so index `-1` is safe."
9 = "Only looping: `Iterable` is enough, so a `set` passes here."
17 = "A `set` has no positions, so mypy refuses it here."
```

## incident_text.log

{{quiz:c1-incident-1}}

# ABCs and protocols

- An abstract base class makes subclasses promise methods.
- A `Protocol` describes a shape: any class with those methods fits.
- mypy checks the fit before the code runs.

## ideia.md

```md
# ABCs and protocols
- An ABC inherits `abc.ABC` and marks methods with `@abstractmethod`. A subclass must write them all.
- Python enforces it when you create an object: a subclass that left a method out raises `TypeError` on instantiation.
- A `Protocol` (PEP 544) lists methods, and any class that has them fits. The class does not inherit it or name it.
- mypy checks a protocol and Python does not: a wrong object runs until the missing method is called.
- Pick an ABC for classes you own, when you want a forced base or shared code.
- Pick a `Protocol` for what a function needs from objects you do not own, such as plugins.
- See the mypy docs, "Protocols and structural subtyping".
```

```notes
3 = "Instantiation is the moment of the check."
4 = "Structural typing: the shape decides, not the family tree."
5 = "Without mypy in CI, a gap shows up only at run time."
```

## abc_gadget.py

```python
from abc import ABC, abstractmethod


class Gadget(ABC):
    @abstractmethod
    def run(self) -> str: ...


class Lamp(Gadget):
    def run(self) -> str:
        return "glow"


class Dud(Gadget):
    pass


print(Lamp().run())
print(Dud().run())
```

```output
glow
Traceback (most recent call last):
  File "abc_gadget.py", line 19, in <module>
    print(Dud().run())
          ~~~^^
TypeError: Can't instantiate abstract class Dud without an implementation for abstract method 'run'
```

```notes
5 = "Subclasses must override this."
15 = "`Dud` is a fine class until someone builds one."
19 = "The error comes at construction, before `run` is called."
```

## protocol_fit.py

```python
from typing import Protocol


class Lit(Protocol):
    def light(self) -> str: ...


class Torch:
    def light(self) -> str:
        return "torch burns"


class Rock:
    def weigh(self) -> int:
        return 3


def show(item: Lit) -> str:
    return item.light()


print(show(Torch()))
print(show(Rock()))
```

```output
protocol_fit.py:23: error: Argument 1 to "show" has incompatible type "Rock"; expected "Lit"  [arg-type]
Found 1 error in 1 file (checked 1 source file)
```

```notes
4 = "The protocol names one method."
8 = "`Torch` never mentions `Lit`, and fits."
23 = "`Rock` has no `light`, so mypy refuses it."
```

## incident_plugin.log

{{quiz:c2-incident-1}}

# Generics with PEP 695 syntax

- A type parameter lets one function or class serve many types.
- It still tracks which type each call used.
- Python 3.12 added the short form: `def first[T]`, `class Box[T]` and `type`.

## ideia.md

```md
# Generics with PEP 695 syntax
- `def first[T](items: Sequence[T]) -> T` says the result has the element type of whatever comes in. mypy infers `T` at each call.
- Without `T` you would write `-> object` or `Any`, and the caller loses the type.
- A class takes parameters too: `class Box[T]`, used as `Box[int]`. Its methods may mention `T`.
- A bound, as in `[S: Sized]`, limits `S`: the body may call `len`, and a type that breaks the bound is an error at the call.
- `type Pair[A] = tuple[A, A]` names a type once. These forms come from PEP 695 (Python 3.12); older code writes `TypeVar` and `Generic`.
- In Lambdaria's Rust, the master `rust-generics-traits` (`content/rust/traits-collections/02-rust-generics-traits`) bounds a type with a trait, and `encode<T: Serialize>` in `crates/shared/src/protocol.rs` takes any serializable message. A Rust type joins a trait with an explicit `impl`; a Python `Protocol` fits by shape alone.
- See PEP 695, "Type Parameter Syntax", and the Python docs, "typing".
```

```notes
2 = "One name, `T`, ties the input to the output."
5 = "The bound lets the body call `len`. A type outside it is an error."
6 = "`type` aliases take parameters too."
7 = "A comparison with the Rust code named here, not Python code."
```

## first_pick.py

```python
from collections.abc import Sequence


def first[T](items: Sequence[T]) -> T:
    return items[0]


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    def get(self) -> T:
        return self.item


type Pair[A] = tuple[A, A]


def flip[A](pair: Pair[A]) -> Pair[A]:
    return (pair[1], pair[0])


print(first(["x", "y"]))
print(first([3, 4]))
print(Box("gem").get())
print(flip((1, 2)))
```

```output
x
3
gem
(2, 1)
```

```notes
4 = "`T` is declared in brackets after the name."
8 = "A generic class: `Box[int]` and `Box[str]` are different types for mypy."
```

## bounds.py

```python
from collections.abc import Sequence, Sized
from typing import reveal_type


def first[T](items: Sequence[T]) -> T:
    return items[0]


def longer[S: Sized](a: S, b: S) -> S:
    return a if len(a) >= len(b) else b


reveal_type(first(["x", "y"]))
reveal_type(longer([1], [2, 3]))
print(longer(4, 5))
```

```output
bounds.py:13: note: Revealed type is "str"
bounds.py:14: note: Revealed type is "list[int]"
bounds.py:15: error: Value of type variable "S" of "longer" cannot be "int"  [type-var]
Found 1 error in 1 file (checked 1 source file)
```

```notes
13 = "`T` became `str`: the caller keeps the type."
15 = "An `int` has no length, so it breaks the bound."
```

## incident_return.log

{{quiz:c3-incident-1}}

# Variance

- `list[Dog]` is not a `list[Animal]`, even though `Dog` is an `Animal`.
- A read-only `Sequence[Dog]` is a `Sequence[Animal]`.
- mypy reports the difference, and its message names the fix.

## ideia.md

```md
# Variance
- `Dog` is a subclass of `Animal`, but a `list[Dog]` is not a `list[Animal]`. `list` is invariant.
- A function holding a `list[Animal]` may append a `Cat`, and the caller's list of dogs would then hold a cat.
- A `Sequence[Dog]` can stand in for a `Sequence[Animal]`, because it offers no way to add. It is covariant, like `tuple`, `frozenset` and the values of a `Mapping`.
- A parameter you only read should be `Sequence` or `Iterable`. A parameter you change must match exactly: `list[Animal]`.
- A PEP 695 class gets its variance inferred: a `Shelf[T]` that only hands items out is covariant, and a `Slot[T]` with an assignable attribute is invariant.
- The message from mypy suggests `Sequence`.
- See the mypy docs, "Generics".
```

```notes
3 = "The risk is a write through the wider type."
6 = "No annotation needed: mypy reads how `T` is used."
```

## invariance.py

```python
from collections.abc import Sequence


class Animal: ...


class Dog(Animal): ...


def count_list(pets: list[Animal]) -> int:
    return len(pets)


def count_seq(pets: Sequence[Animal]) -> int:
    return len(pets)


dogs: list[Dog] = [Dog(), Dog()]
print(count_list(dogs))
print(count_seq(dogs))
```

```output
invariance.py:19: error: Argument 1 to "count_list" has incompatible type "list[Dog]"; expected "list[Animal]"  [arg-type]
invariance.py:19: note: "list" is invariant -- see https://mypy.readthedocs.io/en/stable/common_issues.html#variance
invariance.py:19: note: Consider using "Sequence" instead, which is covariant
Found 1 error in 1 file (checked 1 source file)
```

```notes
10 = "A `list[Animal]` parameter allows writes."
14 = "A `Sequence[Animal]` parameter only reads."
19 = "Refused: the callee could append a non-`Dog`."
20 = "Accepted, and there is no error on this line."
```

## inferred.py

```python
class Animal: ...


class Dog(Animal): ...


class Shelf[T]:
    def __init__(self, item: T) -> None:
        self._item = item

    def peek(self) -> T:
        return self._item


class Slot[T]:
    def __init__(self, item: T) -> None:
        self.item = item


def look(shelf: Shelf[Animal]) -> Animal:
    return shelf.peek()


def swap(slot: Slot[Animal]) -> None:
    slot.item = Animal()


shelf_of_dogs = Shelf(Dog())
slot_of_dogs = Slot(Dog())
look(shelf_of_dogs)
swap(slot_of_dogs)
```

```output
inferred.py:31: error: Argument 1 to "swap" has incompatible type "Slot[Dog]"; expected "Slot[Animal]"  [arg-type]
Found 1 error in 1 file (checked 1 source file)
```

```notes
11 = "`Shelf` only returns `T`: covariant."
17 = "`Slot` stores `T` in a public attribute: invariant."
30 = "Accepted: a shelf of dogs is a shelf of animals."
31 = "Refused: `swap` could store a plain `Animal`."
```

## trap_list_variance.py

{{quiz:c4-trap-1}}

# Extra: runtime_checkable and erased generics

- `@runtime_checkable` lets `isinstance` test a protocol, by names only.
- Generic arguments are not checked at run time.

## ideia.md

```md
# Extra: runtime_checkable and erased generics
- `@runtime_checkable` on a protocol lets `isinstance(x, Closable)` work. Without it, `isinstance` raises `TypeError`.
- The check asks only whether an attribute with each method's name exists. It ignores parameters, return types and whether the attribute is callable.
- So a `close` with the wrong signature, or `close = 5`, passes. Use it as a quick guard and leave the real fit to mypy.
- Generics are erased at run time: `Box[int]("text")` runs, because the hint is for mypy.
- `isinstance(x, list[int])` raises `TypeError`: test against `list` and check the items yourself.
- See the Python docs, "typing" (`runtime_checkable`).
```

```notes
4 = "Even a plain number in place of the method counts."
6 = "Only the bare class can be tested."
```

## checkable.py

```python
from typing import Protocol, runtime_checkable


@runtime_checkable
class Closable(Protocol):
    def close(self) -> None: ...


class Door:
    def close(self) -> None:
        print("door shut")


class Odd:
    def close(self, force: bool, delay: int) -> str:
        return "?"


class Stuck:
    close = 5


print(isinstance(Door(), Closable))
print(isinstance(Odd(), Closable))
print(isinstance(Stuck(), Closable))
print(isinstance(object(), Closable))
```

```output
True
True
True
False
```

```notes
4 = "Without this decorator, the `isinstance` calls raise `TypeError`."
15 = "Wrong parameters and return type: still `True`."
20 = "`close` is a number here: still `True`."
```

## erased.py

```python
class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item


box = Box[int]("not a number")
print(box.item)
try:
    isinstance([1], list[int])
except TypeError as error:
    print("TypeError:", error)
```

```output
not a number
TypeError: isinstance() argument 2 cannot be a parameterized generic
```

```notes
6 = "The `int` is dropped at run time: no check, no error."
9 = "A parameterized generic cannot be tested."
```

## incident_checkable.log

{{quiz:c5-incident-1}}
