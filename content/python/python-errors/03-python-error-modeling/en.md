+++
title = "Modeling errors"
npc = "Master Percival Mishap"
hello = [
  "Come in, mind the floor. Every stain on it is an error somebody never named.",
  "Today you learn to give your failures a family of their own, to tell a broken promise from a plain bug, to report many failures at once, and to write them in the log so that you can still read them at three in the morning.",
]
after = "Well modeled. Give each failure a name and a family, report all of them and not only the first, and never let a secret travel inside a message."

[techniques.domain-exception-hierarchy]
name = "A domain exception hierarchy"
desc = "Derive every error of your program from one base class of your own, and one subclass per kind of failure. A caller can catch a single case, or the whole family with the base class."

[techniques.except-star-for-groups]
name = "`except*` for groups of failures"
desc = "When several tasks fail together, wrap the errors in an `ExceptionGroup`. Each `except*` clause handles the errors of its type, and whatever no clause takes keeps travelling up."

[techniques.logger-exception-keeps-traceback]
name = "`logger.exception` keeps the traceback"
desc = "Inside an `except` block, call `logger.exception(...)`. The log gets the message and the full traceback, where `str(err)` alone keeps only a short text, without the type or the place."

[techniques.no-secrets-in-error-messages]
name = "No secrets in error messages"
desc = "Messages end up in logs, tickets and screens. Name the user or the host, never the password, the token or a connection string that holds one."

+++

# A domain exception hierarchy

- A domain error breaks a rule of your own program.
- One base class of yours, one subclass per kind of failure.
- Catching the base class catches the whole family.

## ideia.md

```md
# A domain exception hierarchy
- A domain error is a failure of your own program's rules, such as a dock that is full. Give it a class named for the problem.
- Start with one base class, `class HarborError(Exception)`, and derive each specific error from it.
- `except UnknownShip` catches that class and its subclasses. `except HarborError` catches every error of the harbor.
- Python tries the `except` clauses from top to bottom and runs the first that matches. Put a subclass before its base class, or it never runs.
- Extra facts go in attributes set in `__init__`, such as `err.name`, so a caller reads them without parsing text.
- A class can inherit from a built-in too, as in `class BadTonnage(HarborError, ValueError)`. Code written for `ValueError` still catches it.
- See the Python docs, "Built-in Exceptions".
```

```notes
3 = "One base class: the root of the family."
5 = "The order of the clauses decides which one runs."
6 = "The attribute travels with the error."
7 = "Two parents: a harbor error and a `ValueError`."
```

## harbor.py

```python
class HarborError(Exception):
    pass


class UnknownShip(HarborError):
    def __init__(self, name: str) -> None:
        super().__init__(f"no ship called {name!r}")
        self.name = name


class DockFull(HarborError):
    pass


FREE = {"gull": 1, "wren": 0}


def berth(ship: str) -> str:
    if ship not in FREE:
        raise UnknownShip(ship)
    if FREE[ship] == 0:
        raise DockFull(f"{ship} must wait")
    return f"{ship} docked"


for ship in ["gull", "wren", "kite"]:
    try:
        print(berth(ship))
    except UnknownShip as err:
        print("unknown:", err.name)
    except HarborError as err:
        print("harbor:", type(err).__name__, err)
print(DockFull.__base__.__name__, issubclass(DockFull, Exception))
```

```output
gull docked
harbor: DockFull wren must wait
unknown: kite
HarborError True
```

```notes
1 = "The base class of the harbor."
5 = "A subclass that also stores the ship name."
8 = "The attribute a caller can read."
20 = "A domain error: the harbor's own rule."
29 = "Specific clause first."
31 = "The base class takes every other harbor error."
```

## tonnage.py

```python
class HarborError(Exception):
    pass


class BadTonnage(HarborError, ValueError):
    pass


def load(tons: int) -> int:
    if tons <= 0:
        raise BadTonnage(f"tonnage must be positive, got {tons}")
    return tons


for kind in (ValueError, HarborError, KeyError):
    try:
        load(0)
    except kind as err:
        print(kind.__name__, "caught", type(err).__name__)
    except Exception:
        print(kind.__name__, "missed it")
print([c.__name__ for c in BadTonnage.__mro__])
```

```output
ValueError caught BadTonnage
HarborError caught BadTonnage
KeyError missed it
['BadTonnage', 'HarborError', 'ValueError', 'Exception', 'BaseException', 'object']
```

```notes
5 = "Two parents in one class."
15 = "Each loop turn catches by a different class."
20 = "`KeyError` is not a parent, so it misses."
22 = "The class and its parents, closest first."
```

## order_incident.log

{{quiz:c1-incident-1}}

# Domain errors and bugs

- A domain error is an expected failure. A bug is a mistake in the code.
- Raise when the caller must react. Return `None` or a result for a normal "nothing".
- Never hide a bug behind a return value.

## ideia.md

```md
# Domain errors and bugs
- A domain error is something the program expects can happen: bad input, a missing record. A bug is a mistake in the code: a typo, a wrong type, a `None` used as a number.
- Raise an exception when the caller cannot go on and must react, such as a ship that does not exist.
- Return `None` when "nothing there" is a normal answer, as `dict.get` does. The type says so: `int | None`.
- Return a small result object when the caller needs the reason. One frozen dataclass for success, one for failure, read with `match`.
- Never signal a failure with a value that looks like data, such as `-1` or an empty string.
- Do not catch a bug to hide it. A `TypeError` from your own code should reach a traceback, not become a quiet `return None`.
- See the Python docs, "Errors and Exceptions".
```

```notes
3 = "An exception interrupts. The caller has to deal with it."
4 = "The return type is part of the contract."
5 = "The reason travels with the failure."
6 = "A sentinel number gets added to the totals."
```

## coupon.py

```python
COUPONS = {"SPRING": 10}


def find_coupon(code: str) -> int | None:
    return COUPONS.get(code)


def total(price: int, code: str) -> int:
    return price - find_coupon(code)


print(total(50, "SPRING"))
print(total(50, "WINTER"))
```

```output
40
Traceback (most recent call last):
  File "coupon.py", line 13, in <module>
    print(total(50, "WINTER"))
          ~~~~~^^^^^^^^^^^^^^
  File "coupon.py", line 9, in total
    return price - find_coupon(code)
           ~~~~~~^~~~~~~~~~~~~~~~~~~
TypeError: unsupported operand type(s) for -: 'int' and 'NoneType'
```

```notes
4 = "The type says `None` is possible."
5 = "`get` returns `None` for a code that does not exist."
9 = "The caller forgot the `None` case: a bug."
13 = "The error shows up here, far from its cause."
```

## parse_age.py

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Ok:
    value: int


@dataclass(frozen=True)
class Failed:
    reason: str


def parse_age(text: str) -> Ok | Failed:
    if not text.isdigit():
        return Failed(f"{text!r} is not a number")
    return Ok(int(text))


for text in ["42", "4x", ""]:
    match parse_age(text):
        case Ok(value=age):
            print("age", age)
        case Failed(reason=why):
            print("skip:", why)
```

```output
age 42
skip: '4x' is not a number
skip: '' is not a number
```

```notes
5 = "A frozen dataclass for success."
10 = "Another one for failure, with the reason."
14 = "The return type names both outcomes."
21 = "`match` reads whichever one came back."
```

## sentinel_trap.py

{{quiz:c2-trap-1}}

# ExceptionGroup, except* and add_note

- An `ExceptionGroup` holds several errors at once.
- Each `except*` clause takes the errors of its type.
- `add_note` attaches a line to an error.

## ideia.md

```md
# ExceptionGroup, except* and add_note
- `ExceptionGroup("message", [err1, err2])` wraps several errors in one. Use it when many tasks fail together and each failure matters.
- `group.exceptions` is the tuple of the errors inside.
- `except* ValueError` takes the `ValueError`s of a group. Every `except*` clause that matches something runs, not only the first.
- An error that no clause takes stays in a new group, raised again after the clauses.
- `except*` and a plain `except` cannot be mixed in one `try`: it is a `SyntaxError`.
- `err.add_note("text")` attaches a line to an error. The traceback prints it under the message.
- See the Python docs, "Built-in Exceptions", PEP 654, Exception Groups and except*, and PEP 678, Enriching Exceptions with Notes.
```

```notes
3 = "The errors inside are a plain tuple."
4 = "Each clause sees only its own errors."
5 = "Nobody takes it, so it keeps travelling."
7 = "The note follows the error to the traceback."
```

## batch.py

```python
def upload(name: str) -> None:
    if name.endswith(".tmp"):
        raise ValueError(f"{name}: temporary file")
    if name.startswith("x"):
        raise PermissionError(f"{name}: denied")


failures = []
for name in ["a.txt", "b.tmp", "xray.txt", "c.tmp"]:
    try:
        upload(name)
    except Exception as err:
        failures.append(err)

try:
    raise ExceptionGroup("upload batch", failures)
except* ValueError as group:
    print("bad:", [str(e) for e in group.exceptions])
except* PermissionError as group:
    print("denied:", len(group.exceptions))
```

```output
bad: ['b.tmp: temporary file', 'c.tmp: temporary file']
denied: 1
```

```notes
8 = "Collect the errors instead of stopping at the first."
16 = "One group with all of them."
17 = "Takes the two `ValueError`s together."
19 = "Takes the `PermissionError`. Both clauses ran."
```

## notes.py

```python
def parse(line: str) -> int:
    try:
        return int(line)
    except ValueError as err:
        err.add_note(f"while reading {line!r}")
        raise


errors = []
for line in ["7", "x", "9y"]:
    try:
        parse(line)
    except ValueError as err:
        errors.append(err)

raise ExceptionGroup("config", errors)
```

```output
  + Exception Group Traceback (most recent call last):
  |   File "notes.py", line 16, in <module>
  |     raise ExceptionGroup("config", errors)
  | ExceptionGroup: config (2 sub-exceptions)
  +-+---------------- 1 ----------------
    | Traceback (most recent call last):
    |   File "notes.py", line 12, in <module>
    |     parse(line)
    |     ~~~~~^^^^^^
    |   File "notes.py", line 3, in parse
    |     return int(line)
    | ValueError: invalid literal for int() with base 10: 'x'
    | while reading 'x'
    +---------------- 2 ----------------
    | Traceback (most recent call last):
    |   File "notes.py", line 12, in <module>
    |     parse(line)
    |     ~~~~~^^^^^^
    |   File "notes.py", line 3, in parse
    |     return int(line)
    | ValueError: invalid literal for int() with base 10: '9y'
    | while reading '9y'
    +------------------------------------
```

```notes
5 = "The note records which input was being read."
6 = "A bare `raise` keeps the same error."
16 = "Nothing catches the group: every error is printed, each with its note."
```

## group_incident.log

{{quiz:c3-incident-1}}

# Logging exceptions

- `logger.exception` logs the message and the traceback.
- Call it inside an `except` block.
- A message must never carry a secret.

## ideia.md

```md
# Logging exceptions
- A logger writes records: `log.info`, `log.warning`, `log.error`. A record below the configured level is dropped.
- `log.exception("text")` is `log.error` plus the traceback of the error being handled. Call it inside an `except` block.
- Outside an `except` block there is nothing to attach, and the log shows `NoneType: None`.
- `log.error("failed: %s", err)` keeps only the text of the error. The type and the place are gone.
- Pass values as arguments with `%s`, not in an f-string. The text is built only if the record is kept.
- A message travels to logs, tickets and screens. Never put a password, a token or a connection string in it. Name the user or the host.
- See the Python docs, "logging", and "Logging HOWTO".
```

```notes
3 = "Same level as `error`, with the traceback attached."
4 = "`NoneType: None` means: no error was being handled."
5 = "The text of a `KeyError` is only the missing key."
7 = "The log is read by many people, and kept for a long time."
```

## report.py

```python
import logging
import sys

logging.basicConfig(stream=sys.stdout, format="%(levelname)s %(message)s")
log = logging.getLogger("forge")


def smelt(ore: str) -> int:
    raise ValueError(f"bad ore {ore!r}")


try:
    smelt("tin")
except ValueError as err:
    log.error("smelt failed: %s", err)

try:
    smelt("tin")
except ValueError:
    log.exception("smelt failed")
sys.exit(1)
```

```output
ERROR smelt failed: bad ore 'tin'
ERROR smelt failed
Traceback (most recent call last):
  File "report.py", line 18, in <module>
    smelt("tin")
    ~~~~~^^^^^^^
  File "report.py", line 9, in smelt
    raise ValueError(f"bad ore {ore!r}")
ValueError: bad ore 'tin'
```

```notes
4 = "The log goes to the standard output, with a format of its own."
15 = "Only the text: no type, no line."
20 = "The traceback, with the line that raised."
21 = "The program ends with status 1, as a failed job would."
```

## levels.py

```python
import logging
import sys

logging.basicConfig(
    stream=sys.stdout,
    format="%(levelname)s:%(name)s:%(message)s",
    level=logging.WARNING,
)
log = logging.getLogger("forge.furnace")

log.info("heating")
log.warning("low fuel: %d%%", 12)
log.exception("nothing was caught")
print(log.parent.name, log.isEnabledFor(logging.INFO))
```

```output
WARNING:forge.furnace:low fuel: 12%
ERROR:forge.furnace:nothing was caught
NoneType: None
root False
```

```notes
7 = "Records below `WARNING` are dropped."
11 = "Dropped: `INFO` is below the level."
12 = "The `%d` takes its value from the argument."
13 = "No error is being handled here."
```

## password_trap.py

{{quiz:c4-trap-1}}

## text_incident.log

{{quiz:c4-incident-1}}

# Extra: warnings and collected errors

- `warnings.warn` announces a deprecation, and the program goes on.
- Collect every problem of an input, then report them together.

## ideia.md

```md
# Extra: warnings and collected errors
- `warnings.warn(msg, DeprecationWarning, stacklevel=2)` tells callers a function is going away. With `stacklevel=2` the warning points at the caller's line.
- A warning is not an error: the program goes on. Running with `python3 -W error` turns warnings into exceptions, which suits tests.
- Code that checks input should not stop at the first problem. Put each problem in a list, then report them together.
- Return the list, or raise once at the end an `ExceptionGroup` of the problems.
- Compare: Lambdaria's Rust content tool fills a `Vec<ContentError>` in `load_tree` (`crates/content/src/lesson.rs`, `crates/content/src/error.rs`) and reports every problem of the tree in one run.
- See the Python docs, "warnings".
```

```notes
2 = "The caller's line is the one that has to change."
4 = "The user fixes everything in one go."
```

## old_api.py

```python
import warnings


def old_total(items: list[int]) -> int:
    warnings.warn("old_total is deprecated, use sum", DeprecationWarning, stacklevel=2)
    return sum(items)


with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    print(old_total([1, 2, 3]))
note = caught[0]
print(note.category.__name__, note.message, note.lineno)
```

```output
6
DeprecationWarning old_total is deprecated, use sum 11
```

```notes
5 = "A `DeprecationWarning`, blamed on the caller."
9 = "Records the warnings instead of printing them."
10 = "Without `always`, a repeated warning is shown once."
11 = "The call is on line 11: the warning blames this line, not the function."
```

## form.py

```python
def check(form: dict[str, str]) -> list[str]:
    problems = []
    if not form.get("name"):
        problems.append("name is empty")
    if not form.get("age", "").isdigit():
        problems.append("age is not a number")
    if "@" not in form.get("email", ""):
        problems.append("email has no @")
    return problems


for form in [{"name": "Ana", "age": "31", "email": "a@x.org"}, {"age": "x"}]:
    problems = check(form)
    print(len(problems), problems)
```

```output
0 []
3 ['name is empty', 'age is not a number', 'email has no @']
```

```notes
2 = "One list for every problem."
9 = "All the problems come back together."
```

## form_incident.log

{{quiz:c5-incident-1}}
