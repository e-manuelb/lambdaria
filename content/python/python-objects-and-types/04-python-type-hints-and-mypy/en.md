+++
title = "Type hints and mypy"
npc = "Master Tomas Tagwell"
hello = [
  "Welcome to the label shop. Every crate here carries a tag saying what is inside, and I am the one who checks the tags.",
  "Today you learn what a Python hint promises, who reads it, and how to make a checker catch the wrong crate before it ships.",
]
after = "Well labelled. Run the checker on every change, handle the empty case before you open the crate, and give look-alike ids their own tag."

[techniques.check-hints-with-mypy-strict]
name = "Check hints with `mypy --strict`"
desc = "Python never checks a hint, so run `python3 -m mypy --strict` on every change and in CI. It reports a call or return that breaks a hint, and a function that has none."

[techniques.narrow-optional-before-use]
name = "Narrow `X | None` before use"
desc = "A value typed `int | None` may be nothing. Rule `None` out with `if x is None: return ...` before you use it, and the checker treats the rest as the plain type."

[techniques.newtype-for-look-alike-ids]
name = "`NewType` for look-alike ids"
desc = "Two ids that are both `int` are easy to swap. Wrap each with `NewType(\"HeroId\", int)` so mypy rejects an id of the wrong kind. It costs nothing at run time."
+++

# Hints are not enforced

- A hint is an annotation, such as `n: int` or `-> int`.
- Python stores it and never checks it.
- Tools such as mypy read hints without running the code.

## ideia.md

```md
# Hints are not enforced
- A hint is an annotation: `n: int` on a parameter, `-> int` after the parentheses, `name: str = "x"` on a variable.
- Python stores annotations and does not check them. A call with the wrong type simply runs.
- The hint is data: it sits in `__annotations__`, where tools and libraries can read it.
- A variable annotation without a value, such as `count: int`, creates no name.
- Hints are for readers and for checkers like mypy, which read your code without running it.
- Data from outside (JSON, forms) can break a hint at any moment. A hint states what you expect and proves nothing.
- See PEP 484, "Type Hints", and the Python docs, "typing".
```

```notes
3 = "No error: Python stores the hint and moves on."
6 = "Only the checker looks at the hint, never the interpreter."
7 = "To trust outside data, check it where it enters the program."
```

```panel
kind = "table"
title = "Who reads a hint"
header = ["Reader", "What it does"]
rows = [
  ["Python at run time", "stores it in `__annotations__`, never checks"],
  ["mypy", "reads the code, runs nothing, reports mismatches"],
  ["You and your editor", "read it as documentation"],
]
```

## hints_ignored.py

```python
def double(n: int) -> int:
    return n * 2


print(double(21))
print(double("ab"))
print(double.__annotations__)
```

```output
42
abab
{'n': <class 'int'>, 'return': <class 'int'>}
```

```notes
1 = "Two hints: one on the parameter, one on the result."
6 = "A `str` goes in and the call runs anyway."
7 = "Hints are kept as data in a plain dict."
```

## variables.py

```python
count: int
print("count" in globals())
count: int = "many"
print(count)
```

```output
False
many
```

```notes
1 = "Only an annotation: no name is created."
3 = "The hint says `int`, Python binds the text."
```

## incident_json.log

{{quiz:c1-incident-1}}

# mypy --strict

- mypy reads the code and the hints and reports what does not match.
- `--strict` also asks every function for hints.
- An error gives exit code 1, so CI can stop the build.

## ideia.md

```md
# mypy --strict
- mypy is a type checker. It reads your code and your hints, runs nothing, and reports calls and returns that do not match.
- Run it with `python3 -m mypy --strict file.py`, after adding mypy to the project with `uv` or `pip`.
- Each message has the file, the line, the problem and a code in brackets, such as `[arg-type]`.
- `--strict` switches on the strict group of checks: every function needs hints, and typed code may not call untyped functions.
- Without hints mypy has nothing to compare, so start with the signatures of your functions.
- Exit code 0 means success and any error gives 1, so a CI job that runs mypy fails the build on an error.
- See the mypy docs, "Getting started".
```

```notes
4 = "The bracket code names the check, which helps when you search the docs."
5 = "Strict mode is the setting that makes hints worth having."
7 = "This is what turns hints into a gate."
```

## toll_error.py

```python
def toll(distance: int) -> str:
    return distance * 3


print(toll("far"))
```

```output
toll_error.py:2: error: Incompatible return value type (got "int", expected "str")  [return-value]
toll_error.py:5: error: Argument 1 to "toll" has incompatible type "str"; expected "int"  [arg-type]
Found 2 errors in 1 file (checked 1 source file)
```

```notes
2 = "An `int` comes back where the hint says `str`."
5 = "A `str` goes in where the hint says `int`."
```

## untyped.py

```python
def total(prices, tax):
    return sum(prices) * (1 + tax)


print(total([10, 20], 0.5))
```

```output
untyped.py:1: error: Function is missing a type annotation  [no-untyped-def]
untyped.py:5: error: Call to untyped function "total" in typed context  [no-untyped-call]
Found 2 errors in 1 file (checked 1 source file)
```

```notes
1 = "No hints at all: strict mode asks for them."
5 = "Module-level code counts as typed, so it may not call this."
```

## install_mypy.sh

```bash
uv add --dev mypy
uv run mypy --strict app.py
python3 -m mypy --strict app.py
```

```notes
1 = "Adds mypy to the project's development tools."
2 = "Runs it inside the project's environment."
3 = "The same check, with an interpreter that has mypy installed."
```

# X | None and narrowing

- `int | None` means an `int` or nothing.
- mypy refuses to use it as an `int` until `None` is ruled out.

## ideia.md

```md
# X | None and narrowing
- `int | None` means "an `int` or `None`" (PEP 604). `dict.get`, `re.search` and `os.environ.get` all return such a type.
- mypy will not let you use it as an `int` while it may be `None`. Ruling `None` out first is narrowing.
- After `if x is None: return ...`, the rest of the function sees `x` as the plain type.
- `isinstance(x, int)` narrows a union to one member in the `if`, and to the rest in the `else`.
- `TypeIs[int]` (Python 3.13) lets your own check function narrow in both branches.
- `reveal_type(x)` prints what mypy believes at that line.
- See the mypy docs, "Type narrowing".
- In Lambdaria's Rust, `may_enter` in `crates/shared/src/world.rs` returns a `Result<(), Barred>`: nothing on success, a reason on failure. The compiler forces the caller to look. mypy checks `X | None` the same way, but only when you run it.
```

```notes
6 = "Your own predicate can narrow, in both branches."
9 = "Compare with the Rust code named here: the compiler makes the caller handle the reason."
```

## narrow.py

```python
from typing import reveal_type


def find_torch(bag: dict[str, int], name: str) -> int | None:
    return bag.get(name)


def torch_count(bag: dict[str, int]) -> int:
    count = find_torch(bag, "torch")
    reveal_type(count)
    if count is None:
        return 0
    reveal_type(count)
    return count
```

```output
narrow.py:10: note: Revealed type is "int | None"
narrow.py:13: note: Revealed type is "int"
Success: no issues found in 1 source file
```

```notes
10 = "Before the check: `int | None`."
13 = "After the check: plain `int`."
```

## type_is.py

```python
from typing import TypeIs, reveal_type


def is_gold(value: int | str) -> TypeIs[int]:
    return isinstance(value, int)


def show(value: int | str) -> str:
    if is_gold(value):
        reveal_type(value)
        return f"{value + 1} coins"
    reveal_type(value)
    return value.upper()
```

```output
type_is.py:10: note: Revealed type is "int"
type_is.py:12: note: Revealed type is "str"
Success: no issues found in 1 source file
```

```notes
4 = "`TypeIs[int]`: true means `int`, false means not `int`."
10 = "True branch: `int`."
12 = "False branch: what is left of the union, `str`."
```

## unchecked_trap.py

{{quiz:c3-trap-1}}

## incident_nonetype.log

{{quiz:c3-incident-1}}

# Literal, Final and NewType

- `Literal` allows only exact values.
- `Final` forbids rebinding a name.
- `NewType` gives look-alike ids distinct types.

## ideia.md

```md
# Literal, Final and NewType
- `Literal["walk", "run"]` allows only those exact values. mypy rejects any other text.
- `Final` marks a name that must not be rebound. Python still lets you do it, and only the checker objects.
- `NewType("HeroId", int)` makes a type that mypy treats as different from `int`. At run time `HeroId(7)` is just `7`.
- A `match` on a `Literal` that ends in `case _: assert_never(x)` makes mypy report every value no case handles.
- Add a value to the `Literal` and each `match` that forgot it fails the check.
- See the Python docs, "typing".
```

```notes
3 = "A checker-only rule: nothing stops the rebinding at run time."
4 = "A free check: no wrapper object exists at run time."
```

## ids.py

```python
from typing import Final, NewType

HeroId = NewType("HeroId", int)
QuestId = NewType("QuestId", int)

MAX_PARTY: Final = 4


def join_quest(hero: HeroId, quest: QuestId) -> str:
    return f"hero {hero} joined quest {quest}"


hero = HeroId(7)
quest = QuestId(31)
print(join_quest(hero, quest))
print(join_quest(quest, hero))
MAX_PARTY = 5
```

```output
ids.py:16: error: Argument 1 to "join_quest" has incompatible type "QuestId"; expected "HeroId"  [arg-type]
ids.py:16: error: Argument 2 to "join_quest" has incompatible type "HeroId"; expected "QuestId"  [arg-type]
ids.py:17: error: Cannot assign to final name "MAX_PARTY"  [misc]
Found 3 errors in 1 file (checked 1 source file)
```

```notes
3 = "Distinct types for the checker, plain `int` at run time."
16 = "The ids are swapped. Both are `int` inside, and mypy still tells them apart."
17 = "Python would allow this line. mypy does not."
```

## exhaustive.py

```python
from typing import Literal, assert_never

Action = Literal["walk", "run", "rest"]


def cost(action: Action) -> int:
    match action:
        case "walk":
            return 1
        case "run":
            return 3
        case _:
            assert_never(action)


print(cost("walk"))
print(cost("jump"))
```

```output
exhaustive.py:13: error: Argument 1 to "assert_never" has incompatible type "Literal['rest']"; expected "Never"  [arg-type]
exhaustive.py:17: error: Argument 1 to "cost" has incompatible type "Literal['jump']"; expected "Literal['walk', 'run', 'rest']"  [arg-type]
Found 2 errors in 1 file (checked 1 source file)
```

```notes
3 = "Only these three texts are valid."
12 = "Reached only for a value that no case above handles."
13 = "mypy names the value left over: `rest` has no case."
17 = "`jump` is not in the `Literal`."
```

## incident_ids.log

{{quiz:c4-incident-1}}

# Extra: lazy annotations and Any

- Since Python 3.14, annotations are evaluated lazily.
- `annotationlib` reads them in several formats.
- `Any` switches the checker off for a value.

## ideia.md

```md
# Lazy annotations and Any
- Before Python 3.14, a hint was evaluated when the function was defined, so a class defined further down needed quotes.
- Since 3.14 (PEP 649 and PEP 749) a hint is evaluated on first read, so the quotes are no longer needed.
- `annotationlib.get_annotations(obj, format=...)` reads hints. `Format.STRING` returns the text and cannot fail on a missing name.
- `Any` turns checking off for a value: anything may go in and anything may come out. This is gradual typing, where typed and untyped code live together.
- A value of type `Any` can be assigned to an `int` with no complaint, so the lie shows up at run time.
- `json.loads` returns `Any`. Check outside data at the edge, then pass typed values inward.
- See "Annotations Best Practices" in the Python docs.
```

```notes
3 = "Quotes around a hint are now only a style choice."
4 = "`STRING` is the safe format when a name may not exist yet."
5 = "Use `Any` as a last resort and keep it small."
7 = "Parse or validate there, so the rest of the code can trust its hints."
```

## lazy_annotations.py

```python
import annotationlib


def pick(item: Treasure) -> Treasure:
    return item


print(annotationlib.get_annotations(pick, format=annotationlib.Format.STRING))
try:
    print(pick.__annotations__)
except NameError as error:
    print("NameError:", error)


class Treasure:
    pass


print(pick.__annotations__)
```

```output
{'item': 'Treasure', 'return': 'Treasure'}
NameError: name 'Treasure' is not defined
{'item': <class '__main__.Treasure'>, 'return': <class '__main__.Treasure'>}
```

```notes
4 = "`Treasure` does not exist yet, and the `def` still runs."
8 = "The text of the hints, with no evaluation."
10 = "Reading the real objects fails while the name is missing."
19 = "The same read works once the class exists."
```

## gradual.py

```python
import json
from typing import Any


def load(text: str) -> Any:
    return json.loads(text)


level: int = load('{"level": "9"}')["level"]
print(level + 1)
```

```output
Success: no issues found in 1 source file
```

```notes
5 = "`Any`: mypy stops checking what comes out of this function."
9 = "The value is the text `9`, yet the line is accepted as an `int`."
10 = "Run with `python3`, this line raises a `TypeError`. mypy never saw it coming."
```

## incident_any.log

{{quiz:c5-incident-1}}
