+++
title = "Exceptions and tracebacks"
npc = "Master Vesper Netwright"
hello = [
  "Mind the nets. In my house things fall on purpose, and a fall is never the problem. A catch at the wrong height is.",
  "Today you learn to raise an error, read its traceback, catch it at the right height, and chain one error to the next without losing the story.",
]
after = "Well caught. Catch the narrowest error you can, never write an except with no type, keep the success path in else, and say from when you wrap an error."

[techniques.catch-the-narrowest-exception]
name = "Catch the narrowest exception"
desc = "Name the exact type you expect, around the one line that can raise it. A wide `except` or a long `try` body hides bugs that have nothing to do with the error you planned for."

[techniques.never-an-untyped-except]
name = "Never an `except` without a type"
desc = "A bare `except:` also catches `KeyboardInterrupt` and `SystemExit`, so Ctrl-C and `sys.exit` stop working. Name a type, and keep `Exception` for the top of a program."

[techniques.else-for-the-success-path]
name = "`else` for the success path"
desc = "Guard only the risky line in `try`. Put what depends on its success in `else`, so an error there is not caught by a handler written for the other line."

[techniques.raise-from-keeps-the-cause]
name = "`raise ... from` keeps the cause"
desc = "When you wrap an error in another, write `raise New(...) from err`, so the traceback shows both. Use `from None` only when the original adds nothing."
+++

# raise and the traceback

- `raise` builds an exception and stops the function.
- An uncaught exception prints a traceback and exits with code 1.
- `sys.exit(n)` raises `SystemExit`, and `n` is the exit code.

## ideia.md

```md
# raise and the traceback
- An exception is an object. `raise ValueError("text")` builds one and stops the current function at once.
- Python looks for a handler in each caller in turn. With none, the program ends.
- An uncaught exception prints a traceback to stderr and ends the program with exit code 1.
- A traceback lists the calls from the oldest to the newest. The last line holds the exception type and message: read it first.
- `sys.exit(3)` raises `SystemExit`. Uncaught, it ends the program quietly with that code.
- Exit code 0 means success. Any other code tells the shell the run failed.
- Compare: Lambdaria's Rust command line returns an `ExitCode` from `main` in `crates/content/src/main.rs`, and the shell reads it the same way.
- See the Python docs, "Errors and Exceptions", in the tutorial.
```

```notes
3 = "No handler in any caller means the whole program stops."
4 = "stderr is a stream apart from the stdout that `print` uses."
5 = "Start at the bottom, then climb to see who called what."
7 = "A scheduler sees only this number, not your messages."
```

## stock.py

```python
def check_qty(qty):
    if qty < 0:
        raise ValueError(f"quantity cannot be negative: {qty}")
    return qty


def restock(shelf, qty):
    shelf["potions"] += check_qty(qty)


shelf = {"potions": 4}
restock(shelf, 3)
print(shelf)
restock(shelf, -2)
print("never printed")
```

```output
{'potions': 7}
Traceback (most recent call last):
  File "stock.py", line 14, in <module>
    restock(shelf, -2)
    ~~~~~~~^^^^^^^^^^^
  File "stock.py", line 8, in restock
    shelf["potions"] += check_qty(qty)
                        ~~~~~~~~~^^^^^
  File "stock.py", line 3, in check_qty
    raise ValueError(f"quantity cannot be negative: {qty}")
ValueError: quantity cannot be negative: -2
```

```notes
3 = "`raise` builds the error and stops `check_qty` here: the `return` below is skipped."
8 = "`restock` has no handler, so the error moves on to its caller."
14 = "This call fails. The module has no handler either, so the program ends."
15 = "Never runs: the program ended on line 14."
```

## exit_code.py

```python
import subprocess
import sys


def run(code):
    return subprocess.run([sys.executable, "-c", code], capture_output=True, text=True)


crash = run("raise ValueError('boom')")
print(crash.returncode, crash.stderr.splitlines()[-1])
leave = run("import sys; sys.exit(3)")
print(leave.returncode, repr(leave.stderr))
fine = run("print('fine')")
print(fine.returncode, fine.stdout.strip())
```

```output
1 ValueError: boom
3 ''
0 fine
```

```notes
6 = "Runs a fresh Python as a child process and captures what it prints and its exit code."
9 = "An uncaught `ValueError` in the child: exit code 1, traceback on stderr."
10 = "The last line of a traceback is the exception type and message."
11 = "`sys.exit(3)` raises `SystemExit`: code 3 and nothing on stderr."
```

## incident_status.log

{{quiz:c1-incident-1}}

# try, except, else and finally

- `except` names the type it handles.
- `else` holds the success path.
- `finally` runs on every path.

## ideia.md

```md
# try, except, else and finally
- `try:` runs a block. If it raises, Python tests the `except` clauses from top to bottom and runs the first that matches.
- `except ValueError as err:` matches that type and its subclasses, and `err` holds the exception. `except (KeyError, IndexError):` matches either.
- An exception that no clause matches goes on to the caller. Catch only what you know how to handle.
- Keep the `try` body short: the one line that can raise the error you expect.
- `else:` runs only when the `try` body raised nothing. Put the success path there, so an error in it is not caught by a handler meant for the line above.
- `finally:` runs on every path: success, caught error, uncaught error, even a `return`. Use it for cleanup.
- See the Python docs, "Errors and Exceptions", "Handling Exceptions".
```

```notes
3 = "Clauses are tried in order, and the first match wins."
5 = "A wide `try` hides errors that have nothing to do with the plan."
6 = "The success path stays outside the guarded line."
7 = "Even the `return` of a `try` waits for it."
```

## parse_qty.py

```python
def read_qty(text):
    try:
        qty = int(text)
    except ValueError as err:
        print(f"  bad number {text!r}: {err}")
        return None
    else:
        print(f"  parsed {qty}")
        return qty
    finally:
        print(f"  checked {text!r}")


for text in ["12", "twelve", ""]:
    print(text or "(empty)")
    read_qty(text)
```

```output
12
  parsed 12
  checked '12'
twelve
  bad number 'twelve': invalid literal for int() with base 10: 'twelve'
  checked 'twelve'
(empty)
  bad number '': invalid literal for int() with base 10: ''
  checked ''
```

```notes
3 = "The only line that can raise the error we expect."
4 = "Runs only for a `ValueError`, and `err` holds it."
7 = "Runs only when the `try` body raised nothing."
10 = "Runs on every path, even after a `return`."
```

## narrow.py

```python
def read_hp(line):
    parts = line.split("=")
    try:
        value = int(parts[1])
    except IndexError:
        return "missing value"
    except ValueError:
        return "not a number"
    return value


for line in ["hp=30", "hp", "hp=x"]:
    print(line, "->", read_hp(line))

try:
    read_hp(None)
except AttributeError as err:
    print("not handled inside:", type(err).__name__, err)
```

```output
hp=30 -> 30
hp -> missing value
hp=x -> not a number
not handled inside: AttributeError 'NoneType' object has no attribute 'split'
```

```notes
2 = "Outside the `try`: nothing below hides a bad `line`."
4 = "Two failures here, so two clauses."
5 = "`parts[1]` does not exist: `IndexError`."
7 = "The text is not a number: `ValueError`."
16 = "`None` has no `split`: an `AttributeError`, caught by no clause."
```

## incident_default.log

{{quiz:c2-incident-1}}

# The hierarchy and the bare except

- `BaseException` is the root, and `Exception` holds the errors a program handles.
- `KeyboardInterrupt` and `SystemExit` sit outside `Exception`.
- A bare `except:` makes a program impossible to stop.

## ideia.md

```md
# The hierarchy and the bare except
- Every exception inherits from `BaseException`. Nearly all the errors a program can handle inherit from `Exception`, its subclass.
- `KeyboardInterrupt` (Ctrl-C) and `SystemExit` inherit from `BaseException` only, so `except Exception` lets them through.
- `except ValueError` also catches its subclasses. `KeyError` is a `LookupError`, so `except LookupError` catches it.
- A bare `except:` catches everything, Ctrl-C and `sys.exit` included. The program can no longer be stopped from outside.
- `except: pass` is worse: the error vanishes and nothing records that it happened.
- Your own error type is a subclass: `class ConfigError(Exception): pass`. Raise it like any other.
- Catch `BaseException` only at the top of a program that cleans up and then calls a bare `raise`, which re-raises the exception being handled.
- `Cls.__mro__` lists a class and its parents, nearest first.
- See the Python docs, "Built-in Exceptions", the exception hierarchy.
```

```notes
3 = "That keeps Ctrl-C and `sys.exit` working."
5 = "No type means no filter. Name one."
6 = "Silence is the worst outcome: a bug then looks like success."
8 = "Clean up first, then let the exception go on."
```

## hierarchy.py

```python
class ConfigError(Exception):
    pass


for cls in (KeyError, ConfigError, KeyboardInterrupt, SystemExit):
    print(" > ".join(c.__name__ for c in cls.__mro__))
print(issubclass(KeyboardInterrupt, Exception))
print(issubclass(ConfigError, Exception))
```

```output
KeyError > LookupError > Exception > BaseException > object
ConfigError > Exception > BaseException > object
KeyboardInterrupt > BaseException > object
SystemExit > BaseException > object
False
True
```

```notes
5 = "`__mro__` is the chain of parents, nearest first."
7 = "`KeyboardInterrupt` is outside `Exception`."
```

## bare.py

```python
def stop_exit():
    raise SystemExit(2)


def stop_ctrl_c():
    raise KeyboardInterrupt


def run_bare(task):
    try:
        task()
    except:
        return "swallowed"
    return "finished"


def run_exception(task):
    try:
        task()
    except Exception:
        return "handled"
    return "finished"


for task in (stop_exit, stop_ctrl_c):
    print(task.__name__, run_bare(task))
    try:
        print(task.__name__, run_exception(task))
    except BaseException as err:
        print(task.__name__, "escaped:", type(err).__name__)
```

```output
stop_exit swallowed
stop_exit escaped: SystemExit
stop_ctrl_c swallowed
stop_ctrl_c escaped: KeyboardInterrupt
```

```notes
2 = "`SystemExit` is what `sys.exit(2)` raises."
12 = "No type: this clause takes everything, even the two stops above."
20 = "`Exception` does not match `SystemExit` or `KeyboardInterrupt`."
29 = "They escape `run_exception`, and only a `BaseException` clause sees them."
```

## bare_trap.py

{{quiz:c3-trap-1}}

## incident_ctrl_c.log

{{quiz:c3-incident-1}}

# Chaining: raise from

- `raise New(...) from err` keeps the original as the cause.
- Without `from`, Python still links it, as the context.
- `from None` hides the original.

## ideia.md

```md
# Chaining: raise from
- `raise NewError("...") from err` wraps a low-level error in one that fits the caller, and keeps the original as `__cause__`.
- The traceback shows both errors, joined by "The above exception was the direct cause of the following exception".
- A `raise` inside an `except` block without `from` still keeps the old error, in `__context__`. The message then reads "During handling of the above exception, another exception occurred", as if by accident.
- `raise ... from None` hides the old error from the traceback. Use it only when the original adds nothing.
- A bare `raise` inside an `except` block re-raises the same exception, unchanged.
- See the Python docs, "Errors and Exceptions", "Exception Chaining", and PEP 3134.
```

```notes
2 = "The caller gets an error in its own words and loses nothing."
4 = "Two messages exist. `from` says which one you mean."
5 = "`__suppress_context__` becomes true, and the traceback skips the old error."
```

## chain_from.py

```python
class ConfigError(Exception):
    pass


def read_port(settings):
    try:
        return int(settings["port"])
    except KeyError as err:
        raise ConfigError("port is not configured") from err


print(read_port({"port": "8080"}))
read_port({})
```

```output
8080
Traceback (most recent call last):
  File "chain_from.py", line 7, in read_port
    return int(settings["port"])
               ~~~~~~~~^^^^^^^^
KeyError: 'port'

The above exception was the direct cause of the following exception:

Traceback (most recent call last):
  File "chain_from.py", line 13, in <module>
    read_port({})
    ~~~~~~~~~^^^^
  File "chain_from.py", line 9, in read_port
    raise ConfigError("port is not configured") from err
ConfigError: port is not configured
```

```notes
7 = "A missing key raises `KeyError`."
8 = "`as err` keeps the original in a variable."
9 = "`from err` links it as the cause, and the traceback shows both errors."
13 = "The `KeyError` prints first, then the error it caused."
```

## implicit.py

```python
def implicit():
    try:
        {}["a"]
    except KeyError:
        raise RuntimeError("fallback failed")


def explicit():
    try:
        {}["a"]
    except KeyError as err:
        raise RuntimeError("fallback failed") from err


def hidden():
    try:
        {}["a"]
    except KeyError:
        raise RuntimeError("fallback failed") from None


for fn in (implicit, explicit, hidden):
    try:
        fn()
    except RuntimeError as err:
        print(fn.__name__, type(err.__cause__).__name__, type(err.__context__).__name__, err.__suppress_context__)
```

```output
implicit NoneType KeyError False
explicit KeyError KeyError True
hidden NoneType KeyError True
```

```notes
5 = "No `from`: the `KeyError` is still kept, in `__context__`."
12 = "`from err` sets `__cause__` as well."
19 = "`from None` sets `__cause__` to `None` and `__suppress_context__` to true."
26 = "Cause, context, and whether the traceback hides the context."
```

## incident_cause.log

{{quiz:c4-incident-1}}

# Extra: EAFP, LBYL and finally

- EAFP tries and handles the failure. LBYL checks first.
- Python favors EAFP.
- `return` inside `finally` swallows an exception.

## ideia.md

```md
# Extra: EAFP, LBYL and finally
- LBYL, "look before you leap", checks first: `if text.isdigit(): int(text)`.
- EAFP, "easier to ask forgiveness than permission", tries and handles the failure: `try: int(text)`.
- Python favors EAFP. A check can disagree with the operation, and in shared code the state can change between the check and the use.
- LBYL is fine for cheap checks that cannot disagree, such as `if items:`.
- A `return`, `break` or `continue` inside `finally` throws away an exception that is in flight. The error just disappears.
- Since Python 3.14 (PEP 765) the compiler warns about it with a `SyntaxWarning`. Treat the warning as a bug.
- See the Python docs, "Glossary" (EAFP, LBYL), and PEP 765.
```

```notes
3 = "One attempt is the check and the use in a single step."
6 = "A `finally` runs while the exception waits, so its `return` wins."
```

## eafp.py

```python
def lbyl(text):
    if text.isdigit():
        return int(text)
    return None


def eafp(text):
    try:
        return int(text)
    except ValueError:
        return None


for text in ["42", "-5"]:
    print(repr(text), lbyl(text), eafp(text))
try:
    lbyl("\u00b2")
except ValueError as err:
    print("lbyl crashed:", err)
```

```output
'42' 42 42
'-5' None -5
lbyl crashed: invalid literal for int() with base 10: '²'
```

```notes
2 = "The check follows one rule and `int` follows another."
15 = "The check refuses `-5`, which `int` accepts."
17 = "`isdigit` is true for the superscript two, and `int` rejects it."
```

## finally_return.py

```python
import warnings

source = '''
def load():
    try:
        raise OSError("disk gone")
    finally:
        return "default"
'''

with warnings.catch_warnings(record=True) as caught:
    warnings.simplefilter("always")
    code = compile(source, "<load>", "exec")
print([w.category.__name__ for w in caught])
print(caught[0].message)

namespace = {}
exec(code, namespace)
print(namespace["load"]())
```

```output
['SyntaxWarning']
'return' in a 'finally' block
default
```

```notes
8 = "`return` in `finally` runs while the `OSError` is in flight, and cancels it."
13 = "Compiling the source is what raises the warning. The example collects it to print it."
19 = "No error: `load()` returns the default, and the `OSError` is gone."
```
