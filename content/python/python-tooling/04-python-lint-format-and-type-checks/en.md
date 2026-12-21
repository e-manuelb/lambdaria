+++
title = "Lint, format and type checks in CI"
npc = "Master Bartholomew Tidy"
hello = [
  "Look at this workshop: every tool hangs on its own nail, and nobody argues about where the nail goes. That is how a codebase should feel.",
  "Today you learn to let Ruff find the silly mistakes, to let it settle the layout, to let mypy read your types, and to make a machine say no before a person has to.",
]
after = "Spotless. Ruff guarding the pipeline instead of a tired reviewer, strict types from the first day, and every silenced warning naming the rule it silences."

[techniques.ruff-in-ci-not-in-review]
name = "Lint and format in CI, not in review"
desc = "Run `ruff check` and `ruff format --check` in the pipeline. The machine refuses bad layout and unused code, so reviews spend their time on design."

[techniques.strict-mypy-from-day-one]
name = "Strict from day one"
desc = "Turn on `mypy --strict` when a project starts. For old code, adopt it module by module, and never let a new module in without it."

[techniques.noqa-names-its-rule]
name = "A silenced rule is named"
desc = "Silence one rule on one line, such as `# noqa: F401`, and say why. A blanket `# noqa` or `# type: ignore` also hides the problems you have not seen yet."

+++

# Ruff, the linter

- A linter reads code without running it.
- Each finding has a rule code.
- Silence one rule, and say why.

## ideia.md

```md
# Ruff, the linter
- A linter looks for mistakes without running the program: unused imports, unused variables, names that are never defined.
- `ruff check` prints each finding with its rule code, the place and often a suggested fix. The exit code is 1 when something is found, so a script can stop.
- `F401` is an unused import and `F841` an unused local variable.
- `--fix` applies the safe fixes. Some fixes are marked unsafe, because they may change behavior.
- `# noqa: F401` silences that rule on that line. Add the reason after it.
- See the Ruff docs, "The Ruff Linter".
```

```notes
2 = "Nothing is executed."
3 = "The code tells you what to look up."
4 = "Two codes you will meet often."
5 = "Read an unsafe fix before applying it."
6 = "Narrow and explained, never blanket."
```

## lint_demo.py

```python
import os
import sys


def total(points: list[int]) -> int:
    bonus = 10
    return sum(points)


print(total([3, 4]), sys.argv[1:])
```

```output
F401 [*] `os` imported but unused
 --> lint_demo.py:1:8
  |
1 | import os
  |        ^^
2 | import sys
  |
help: Remove unused import: `os`
  |
  - import os
1 | import sys
  |

F841 Local variable `bonus` is assigned to but never used
 --> lint_demo.py:6:5
  |
5 | def total(points: list[int]) -> int:
6 |     bonus = 10
  |     ^^^^^
7 |     return sum(points)
  |
help: Remove assignment to unused variable `bonus`
  |
5 | def total(points: list[int]) -> int:
  -     bonus = 10
6 |     return sum(points)
  |
note: This is an unsafe fix and may change runtime behavior

Found 2 errors.
[*] 1 fixable with `--fix` (1 unsafe fix available with `--fix --unsafe-fixes`).
```

```notes
1 = "Nothing uses `os`."
6 = "`bonus` is written and never read."
```

## noqa_demo.py

```python
import json  # noqa: F401  (re-exported for plugins)
import sys


def total(points: list[int]) -> int:
    return sum(points)


print(total([3, 4]), sys.argv[1:])
```

```output
All checks passed!
```

```notes
1 = "One rule, one line, one reason."
```

# Formatting

- A formatter rewrites the layout only.
- `--diff` shows what would change.
- One style ends the debates.

## ideia.md

```md
# Formatting
- `ruff format` rewrites spaces, quotes and line breaks. It does not change what the code does.
- `ruff format --diff` changes no file: it prints the change that would be made. The exit code is 1 when there is one.
- `ruff format --check` reports the files that would change and writes nothing. That is what a pipeline runs.
- PEP 8 is the Python style guide. A formatter applies it the same way for everyone, so reviews stop arguing about commas.
- Format once, in one commit, when you adopt it on old code.
- See the Ruff docs, "The Ruff Formatter", and PEP 8, "Style Guide for Python Code".
```

```notes
2 = "Layout only."
3 = "See first, write later."
4 = "No writing, only a verdict."
5 = "A tool decides, not a person."
6 = "A single big diff is easier to skip in history."
```

## messy.py

```python
def greet( name:str,shout:bool=False )->str:
    text = 'hello, ' + name
    if shout: return text.upper( )
    return text
```

```output
--- messy.py
+++ messy.py
@@ -1,4 +1,5 @@
-def greet( name:str,shout:bool=False )->str:
-    text = 'hello, ' + name
-    if shout: return text.upper( )
+def greet(name: str, shout: bool = False) -> str:
+    text = "hello, " + name
+    if shout:
+        return text.upper()
     return text

1 file would be reformatted
```

```notes
1 = "Spaces in odd places."
2 = "Single quotes become double quotes."
3 = "The `if` body moves to its own line."
```

## tidy.py

```python
def greet(name: str, shout: bool = False) -> str:
    text = "hello, " + name
    if shout:
        return text.upper()
    return text
```

```output
1 file already formatted
```

```notes
1 = "Already in the formatter's style, so there is nothing to print but a verdict."
```

# mypy in the pipeline

- `--strict` asks for every annotation.
- `X | None` must be checked before use.
- Old code is typed one module at a time.

## ideia.md

```md
# mypy in the pipeline
- `python3 -m mypy --strict file.py` reads the annotations and reports type errors without running the code.
- `--strict` also refuses functions without annotations and calls to untyped functions.
- Settings live in `pyproject.toml`: under `[tool.mypy]`, `strict = true` turns it on for everyone.
- To adopt it on an old codebase, keep strict for new modules and list the old ones in a `[[tool.mypy.overrides]]` entry with looser rules. Shrink that list as you go.
- `# type: ignore[union-attr]` silences one error code. Without the code it silences everything on that line.
- See the mypy docs, "The mypy command line" and "Using mypy with an existing codebase".
```

```notes
2 = "A check before anything runs."
3 = "Strict leaves no untyped corners."
4 = "One file, one truth for the whole team."
5 = "The list of exceptions only gets shorter."
6 = "Always name the code."
```

## strict_demo.py

```python
def find_hero(name: str) -> str | None:
    heroes = {"ana": "Ana the Bold"}
    return heroes.get(name)


def shout(name):
    return find_hero(name).upper()


print(shout("ana"))
```

```output
strict_demo.py:6: error: Function is missing a type annotation  [no-untyped-def]
strict_demo.py:7: error: Item "None" of "str | None" has no attribute "upper"  [union-attr]
strict_demo.py:10: error: Call to untyped function "shout" in typed context  [no-untyped-call]
Found 3 errors in 1 file (checked 1 source file)
```

```notes
1 = "The hint says the hero may be missing."
6 = "No annotations: strict refuses."
7 = "`None` has no `upper`."
```

## gradual_demo.py

```python
def find_hero(name: str) -> str | None:
    heroes = {"ana": "Ana the Bold"}
    return heroes.get(name)


def shout(name: str) -> str:
    title = find_hero(name)
    if title is None:
        return "UNKNOWN"
    return title.upper()


print(shout("ana"), shout("bo"))
```

```output
Success: no issues found in 1 source file
```

```notes
6 = "Annotated, so it is checked."
8 = "After this test, mypy knows `title` is a string."
```

## ignore_trap.py

{{quiz:c3-trap-1}}

## none_incident.log

{{quiz:c3-incident-1}}

# The pipeline

- CI runs every check on every change.
- Fast checks go first.
- Pin the tool versions.

## ideia.md

```md
# The pipeline
- A pipeline (CI) runs the same commands on a clean machine for every change. A failing step blocks the merge.
- A good order is lint, format check, types and tests: the cheapest answers come first.
- The check must not edit files: use `ruff format --check`, never a plain `ruff format`.
- Pin the tools, for example in a lock file. An unpinned linter can add rules overnight and turn a green build red.
- Lambdaria does the same for its Rust in `.github/workflows/ci.yml`: format check, lints with warnings denied, then tests.
```

```notes
2 = "The machine says no, not a person."
3 = "Cheapest first."
4 = "A check reports, it does not repair."
5 = "Upgrades happen on purpose, in their own change."
```

## ci.yml

```yaml
name: ci
on: [pull_request]
jobs:
  checks:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: astral-sh/setup-uv@v7
      - run: uv sync --locked
      - run: uv run ruff check .
      - run: uv run ruff format --check .
      - run: uv run mypy .
      - run: uv run pytest -q
```

```notes
9 = "Installs exactly what the lock file says."
10 = "Lint first."
11 = "Checks, never rewrites."
13 = "Tests come last."
```

## version_incident.log

{{quiz:c4-incident-1}}

# Extra: docstrings and warnings

- A docstring describes the function.
- A warning is a polite failure.
- `-W error` makes it loud.

## ideia.md

```md
# Extra: docstrings and warnings
- A string written as the first statement of a function is its docstring. It is kept at run time, in `__doc__`.
- PEP 257 asks for a one-line summary, a blank line, and then the details.
- `inspect.getdoc` returns the docstring with the indentation cleaned up.
- A `DeprecationWarning` says that something will stop working. It is easy to miss among other lines.
- `python3 -W error` turns warnings into exceptions, so tests and scripts fail while the fix is still cheap. pytest has the same switch.
- See PEP 257, "Docstring Conventions".
```

```notes
2 = "Not a comment: the program can read it."
3 = "Summary first."
4 = "Indentation is removed for you."
5 = "Advance notice of a breaking change."
6 = "Fail now, not after the upgrade."
```

## docs_demo.py

```python
import inspect


def clamp(value: int, limit: int) -> int:
    """Return value, never above limit.

    The limit itself is allowed.
    """
    return min(value, limit)


print(inspect.getdoc(clamp))
print((clamp.__doc__ or "").splitlines()[0])
```

```output
Return value, never above limit.

The limit itself is allowed.
Return value, never above limit.
```

```notes
5 = "One-line summary."
7 = "Details after a blank line."
12 = "Cleaned of the indentation."
13 = "The first line is the summary."
```

## warn_demo.py

```python
import warnings


def old_total(points: list[int]) -> int:
    warnings.warn("use sum()", DeprecationWarning, stacklevel=2)
    return sum(points)


print(old_total([1, 2]))
```

```output
Traceback (most recent call last):
  File "warn_demo.py", line 9, in <module>
    print(old_total([1, 2]))
          ~~~~~~~~~^^^^^^^^
  File "warn_demo.py", line 5, in old_total
    warnings.warn("use sum()", DeprecationWarning, stacklevel=2)
    ~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
DeprecationWarning: use sum()
```

```notes
5 = "`stacklevel=2` blames the caller."
9 = "With `-W error` this line raises."
```

## warning_incident.log

{{quiz:c5-incident-1}}
