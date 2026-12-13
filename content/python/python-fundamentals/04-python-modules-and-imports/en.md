+++
title = "Modules and imports"
npc = "Master Nora Pathwell"
hello = [
  "Welcome to the map room. Every file in a project is a place, and an import is the road between two places.",
  "Learn which roads Python walks, and in what order, before one of them leads you somewhere you never meant to go.",
]
after = "Well walked. Guard what a file does on its own, name your files with care, and keep your imports where everyone can see them."

[techniques.guard-script-code-with-main]
name = "Guard script code with __main__"
desc = "Put what a file does when it is run, and only then, under `if __name__ == \"__main__\":`. Anyone who imports the file gets its definitions and nothing else runs."

[techniques.never-name-a-file-like-a-stdlib-module]
name = "Never name a file like a stdlib module"
desc = "The script's folder comes first on `sys.path`, so a local `random.py` or `json.py` hides the standard one. Give your files names the standard library does not use."

[techniques.imports-at-the-top-run-once]
name = "Imports at the top, run once"
desc = "A module's code runs on its first import and is then cached in `sys.modules`. Put imports at the top of the file, so every dependency is visible and the cost is paid once, at start."
+++

# A file is a module

- Every `.py` file is a module, and its name without `.py` is what you import.
- The first `import` runs the file and caches it in `sys.modules`.
- Later imports find the cache and run nothing.

## ideia.md

```md
# A file is a module
- Every `.py` file is a module. Its name, without `.py`, is the name you import.
- `import treasure` runs the file the first time, then binds the name `treasure` to the module object.
- `from treasure import GOLD` loads the same module and binds only the name `GOLD`.
- Python keeps every loaded module in the dictionary `sys.modules`. A second import finds it there and runs nothing.
- `import math as m` only gives the module another name.
- Write imports at the top of the file, so a reader sees every dependency at once.
- See the Python docs, "Modules".
```

```notes
3 = "The whole file runs, top to bottom, before the name is bound."
5 = "The cache is keyed by module name."
7 = "Top of the file: one glance shows what the file needs."
```

```panel
kind = "flow"
title = "What `import treasure` does"
steps = [
  "Is `treasure` in `sys.modules`? If yes, use it",
  "Find `treasure.py` on the search path",
  "Run the file and store the module in `sys.modules`",
  "Bind the name `treasure`",
]
```

## import_once.py

```python
import importlib
import sys
from pathlib import Path

source = 'print("treasure: loading")\nGOLD = 50\n'
Path(__file__).with_name("treasure.py").write_text(source)
importlib.invalidate_caches()

import treasure
import treasure
from treasure import GOLD

print(GOLD)
print("treasure" in sys.modules)
print(sys.modules["treasure"] is treasure)
```

```output
treasure: loading
50
True
True
```

```notes
5 = "The demo writes its own module, so the example stays one file."
9 = "First import: the file runs and prints. These imports come late only because of line 6."
10 = "Second import: found in `sys.modules`, nothing runs."
11 = "Same cached module, and no new line printed."
14 = "The module is in the cache under its name."
```

## import_forms.py

```python
import math
import statistics as stats
from math import floor

print(math.sqrt(49))
print(stats.mean([2, 4, 9]))
print(floor(7.9))
print(floor is math.floor)
print(math.__name__, stats.__name__)
```

```output
7.0
5
7
True
math statistics
```

```notes
2 = "`stats` is a second name for the same module."
3 = "Binds `floor` directly: no `math.` prefix."
8 = "Both spellings reach the same function object."
9 = "An alias renames the variable, not the module."
```

# Where imports come from

- Python looks for a module in the folders of `sys.path`, in order.
- The folder of the running script is first.
- A local file named like a standard module hides it.

## ideia.md

```md
# Where imports come from
- `sys.path` is a list of folders. `import name` takes the first folder that has `name.py` (or a package called `name`).
- When you run `python3 app.py`, the folder of `app.py` is put first on the list, ahead of the standard library.
- So a file of yours named `random.py`, `json.py` or `email.py` wins over the standard module of that name.
- The error looks odd: the standard module did not vanish, you imported your own file by accident.
- Rename the file. The newest versions even suggest it in the error message.
- `importlib.util.find_spec("name")` shows where a name would be found, without running it.
- See the Python docs, "The import system".
```

```notes
3 = "First folder wins, and the script's folder is first."
4 = "Any file in that folder counts, in any program that runs there."
6 = "Renaming is the fix. Do not edit `sys.path` to work around it."
```

```panel
kind = "table"
title = "Safe and unsafe file names"
header = ["File name", "Verdict"]
rows = [
  ["`random.py`, `json.py`, `email.py`", "hide the standard module of that name"],
  ["`dice_roller.py`, `loot_json.py`", "names the standard library does not use"],
  ["`test.py`", "also a standard package name, so avoid it"],
]
```

## search_path.py

```python
import importlib.util
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
print(Path(sys.path[0]).resolve() == here)
spec = importlib.util.find_spec("json")
print(Path(spec.origin).parent.name)
print(spec.origin.startswith(str(here)))
print(importlib.util.find_spec("no_such_module"))
```

```output
True
json
False
None
```

```notes
6 = "The script's folder is the first entry."
7 = "`find_spec` searches the same list without running anything."
10 = "A name nobody provides gives `None`."
```

## random.py

```python
import random

print(random.randint(1, 6))
```

```output
Traceback (most recent call last):
  File "random.py", line 1, in <module>
    import random
  File "random.py", line 3, in <module>
    print(random.randint(1, 6))
          ^^^^^^^^^^^^^^
AttributeError: module 'random' has no attribute 'randint' (consider renaming 'random.py' since it has the same name as the standard library module named 'random' and prevents importing that standard library module)
```

```notes
1 = "This file is itself `random`, so it imports itself, not the standard module."
3 = "Our `random` has no `randint`, because it is still running line 3."
```

## trap-stdlib-name.py

{{quiz:c2-trap-1}}

# The main guard

- `__name__` is `"__main__"` in the file you run, and the module's name when it is imported.
- `if __name__ == "__main__":` runs code only for the first case.
- `python3 -m` runs a module by name.

## ideia.md

```md
# The main guard
- Python sets `__name__` in every module. In the file you run, it is the text `"__main__"`. In an imported file, it is the module's name.
- A script that does work at the top level does that work on every import.
- Put the work under `if __name__ == "__main__":`. Importing the file then gives its functions and nothing else.
- Definitions (`def`, `class`, constants) can stay at the top level, outside the guard.
- `python3 -m name` runs the module `name` found on the search path, with `__name__` set to `"__main__"`. For a package, it runs `name/__main__.py`.
- See the Python docs, "__main__ — Top-level code environment".
```

```notes
2 = "The same file has two possible values, depending on how it started."
3 = "A tool that imports your file to read its functions would also run this work."
6 = "`-m` also puts the current folder on the search path, not the file's folder."
```

## guard.py

```python
def double(n):
    return n * 2


print("name:", __name__)

if __name__ == "__main__":
    print(double(21))
```

```output
name: __main__
42
```

```notes
5 = "Runs every time, so it shows `__name__`."
7 = "Only runs when this file is the program."
```

## reuse.py

```python
import runpy


def double(n):
    return n * 2


print("name:", __name__)

if __name__ == "__main__":
    print(double(21))
    copy = runpy.run_path(__file__, run_name="as_library")
    print(copy["double"](5))
```

```output
name: __main__
42
name: as_library
10
```

```notes
12 = "Runs the same file again under another name, as an import would."
13 = "The second run printed only `name:`, because the guard stayed closed. It hands back its names in a dict."
```

## run_module.sh

```bash
python3 guard.py
python3 -m guard
python3 -m http.server 8000
```

```notes
2 = "Same file by module name. `__name__` is `__main__` here too."
3 = "A standard module that is meant to be run with `-m`."
```

## trap-no-guard.py

{{quiz:c3-trap-1}}

## incident-import-runs.log

{{quiz:c3-incident-1}}

# Packages and cycles

- A folder with `__init__.py` is a package, and its modules are `package.module`.
- `from .name import x` is a relative import inside a package.
- Two modules that import each other can fail halfway.

## ideia.md

```md
# Packages and cycles
- A package is a folder of modules, usually with an `__init__.py` that runs on `import package`.
- Inside a package, `from .items import Sword` is a relative import: `.` means "this package".
- `__all__` is a list of names. `from package import *` binds only those. Without it, it binds every public name.
- Prefer explicit imports to `import *`.
- If `a` imports `b` while `b` imports `a`, one of them is read half-finished, and a name it needs may not exist yet.
- Fix a cycle by moving the shared part into a third module, or by importing inside the function that needs it.
- See the Python docs, "Modules" (the section on packages).
```

```notes
3 = "Relative imports only work inside a package."
4 = "Without `__all__`, every name not starting with `_` is exported."
6 = "Python reads the first module up to the import line, and stops there."
```


## packages.py

```python
import json
import json.decoder

print(json.__package__, json.decoder.__package__)
print(hasattr(json, "__path__"))
print(hasattr(json.decoder, "__path__"))
print(sorted(json.__all__))
```

```output
json json
True
False
['JSONDecodeError', 'JSONDecoder', 'JSONEncoder', 'dump', 'dumps', 'load', 'loads']
```

```notes
2 = "Importing a submodule also loads its package first."
5 = "Only a package has `__path__`: it is a folder of modules."
7 = "`import *` on `json` would bind exactly these names."
```

## package.txt

```text
# illustrative layout, not run
game/
    __init__.py
    items.py
    combat.py
    __main__.py

# game/__init__.py
from .items import Sword, Potion
__all__ = ["Sword", "Potion"]

# game/combat.py
from .items import Sword
from game.items import Potion

# elsewhere
from game import *
```

```notes
2 = "The folder `game` is the package."
9 = "Runs on `import game`, and re-exports two names."
13 = "Relative: a sibling module."
14 = "Absolute: the same module, by its full path."
17 = "Binds only the two names in `__all__`."
```

## incident-cycle.log

{{quiz:c4-incident-1}}

# Extra: lazy imports and startup

- Python 3.15 adds `lazy import name`, which loads the module on first use.
- Startup pays for every top-level import.
- `-X importtime` shows what each import costs.

## ideia.md

```md
# Lazy imports and startup
- A normal top-level import runs at start. A program that imports many heavy modules is slow to start, even if one run uses few of them.
- Python 3.15 adds `lazy import json` (PEP 810). The name is bound at once, but the module loads on its first use.
- Until that first use, the module is not in `sys.modules`.
- A lazy import suits a command-line tool with rarely used commands. It is not a reason to scatter imports through the code.
- To find the slow ones, run `python3 -X importtime file.py` and read which imports take longest.
- See PEP 810, "Explicit lazy imports".
```

```notes
3 = "The syntax is new in 3.15. Older versions fail with a `SyntaxError`."
6 = "Read the report first: only optimize the imports that cost."
```

## lazy_import.py

```python
import sys

lazy import json

print("json" in sys.modules)
print(json.dumps({"a": 1}))
print("json" in sys.modules)
```

```output
False
{"a": 1}
True
```

```notes
3 = "Binds `json` now, loads nothing yet."
5 = "Still not loaded."
6 = "First use: the module loads here."
```

## import_time.sh

```bash
python3 -X importtime app.py 2> imports.txt
sort -t'|' -k2 -n imports.txt | tail -5
```

```notes
1 = "The report goes to stderr, so it is saved to a file."
2 = "Sorted by cumulative microseconds: the last lines are the costliest."
```

## incident-slow-start.log

{{quiz:c5-incident-1}}
