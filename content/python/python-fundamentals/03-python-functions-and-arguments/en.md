+++
title = "Functions and arguments"
npc = "Master Olívia Argumento"
hello = [
  "Sit down. A function is a promise: these values in, that value out.",
  "Today we learn what a call may leave out, what it must name, and what a function can see.",
]
after = "Well done. Build the new list inside, name the arguments that look alike, and hand results back with return."

[techniques.none-default-build-inside]
name = "None as the default, build inside"
desc = "A default value is made once, when `def` runs. Default to `None` and create the list or dict inside the function, so no call inherits another call's data."

[techniques.keyword-only-for-clarity]
name = "Keyword-only arguments for clarity"
desc = "Put a bare `*` before parameters that look alike, as in `def move(*, source, target)`. The call must name them, so a swapped pair cannot slip through."

[techniques.return-values-not-globals]
name = "Return values, not globals"
desc = "Pass what a function needs as arguments and hand the result back with `return`. A function that changes module names is hard to test and to follow."
+++

# Functions, return and None

- `def` starts a function, and `return` hands a value back.
- A function without a `return` gives back `None`.
- The docstring is the first line of the body, in triple quotes.

## ideia.md

```md
# Functions, return and None
- `def name(params):` starts a function. The indented block under it is the body.
- `return value` sends a value back and ends the call at once.
- A function that reaches its end without `return` gives back `None`, the only value of its type.
- `print` shows text on the screen. `return` hands a value to the caller. A function that only prints gives its caller `None`.
- Arithmetic on `None` fails with `TypeError`, often far from the real mistake.
- A string in triple quotes on the first line of the body is the docstring. It is stored in `__doc__`.
- See the Python docs, "More Control Flow Tools", and PEP 257, Docstring Conventions.
```

```notes
2 = "The body is whatever is indented under the `def` line."
5 = "Printing is not returning: the caller receives nothing useful."
7 = "Docstrings are written for the next reader, and tools read them too."
```

## damage.py

```python
def damage(base, bonus):
    """Return the damage of one hit."""
    return base + bonus


def announce(hero):
    print(f"{hero} enters the arena")


print(damage(7, 3))
result = announce("Ada")
print(result)
print(damage.__doc__)
```

```output
10
Ada enters the arena
None
Return the damage of one hit.
```

```notes
2 = "The docstring: the first statement of the body is a plain string."
3 = "`return` ends the call and sends the sum back."
7 = "`announce` prints, but nothing is returned."
12 = "`result` holds `None`, which is what a call without `return` gives."
```

## no_return.py

```python
def heal(hp, potion):
    hp + potion


hp = heal(10, 5)
print(hp + 1)
```

```output
Traceback (most recent call last):
  File "no_return.py", line 6, in <module>
    print(hp + 1)
          ~~~^~~
TypeError: unsupported operand type(s) for +: 'NoneType' and 'int'
```

```notes
2 = "The sum is computed and thrown away: there is no `return`."
5 = "`heal` gives back `None`, and `hp` now holds it."
6 = "The crash is here, one line away from the real mistake."
```

## incident_no_return.log

{{quiz:c1-incident-1}}

# Defaults are built once

- A default value is made once, when `def` runs.
- A mutable default is shared by every call that skips it.
- The fix: default to `None` and build the value inside.

## ideia.md

```md
# Defaults are built once
- `def f(x, y=3):` makes `y` optional: a call may leave it out.
- The default is evaluated once, when the `def` line runs, not at each call.
- Every call that skips the parameter gets that same object.
- With a mutable default (a list, a dict, a set), a change made in one call is still there in the next.
- The fix: default to `None` and build the new value inside, under `if bag is None:`.
- Test `is None`, not `if not bag`: an empty list passed on purpose would be replaced.
- See the Python docs, "More Control Flow Tools", on default argument values.
```

```notes
3 = "The value was made before any call."
6 = "Create the value in the body, so each call builds its own."
7 = "An empty list passed by the caller is falsy, so `not bag` would drop it."
```

## shared_default.py

```python
def pick_up(item, bag=[]):
    bag.append(item)
    return bag


first = pick_up("sword")
second = pick_up("shield")
print(first)
print(second)
print(first is second)
print(pick_up.__defaults__)
```

```output
['sword', 'shield']
['sword', 'shield']
True
(['sword', 'shield'],)
```

```notes
1 = "The `[]` is built once, when this line runs."
7 = "The second call skips `bag`, so it reuses the same list."
10 = "Both names point to one list, which is also the stored default."
```

## none_default.py

```python
def pick_up(item, bag=None):
    if bag is None:
        bag = []
    bag.append(item)
    return bag


first = pick_up("sword")
second = pick_up("shield")
mine = pick_up("map", ["rope"])
print(first)
print(second)
print(mine)
print(pick_up.__defaults__)
```

```output
['sword']
['shield']
['rope', 'map']
(None,)
```

```notes
3 = "A fresh list is built inside, at every call that needs one."
14 = "The stored default is `None`: nothing can pile up."
```

## default_trap.py

{{quiz:c2-trap-1}}

## incident_cart.log

{{quiz:c2-incident-1}}

# *args, **kwargs and keyword-only

- `*args` and `**kwargs` collect extra arguments.
- A bare `*` makes what follows keyword-only.
- A `/` makes what comes before it positional-only.

## ideia.md

```md
# *args, **kwargs and keyword-only
- `*rolls` collects extra positional arguments into a tuple.
- `**tags` collects extra named arguments into a dict.
- A bare `*` in the parameters ends the positional ones: what follows can only be given by name.
- A `/` does the reverse: what comes before it can only be given by position.
- Keyword-only parameters make a call read clearly, and stop two values of the same type from being swapped.
- At a call, `*items` spreads a sequence into positional arguments, and `**opts` spreads a dict into named ones.
- See the Python docs, "More Control Flow Tools", PEP 3102 and PEP 570.
```

```notes
4 = "Use it for options that a reader should see by name at the call."
5 = "Positional-only keeps a parameter's name free to change later."
7 = "The star in a call and the star in a `def` are opposite moves."
```

## star_args.py

```python
def log_hit(target, /, *rolls, crit=False, **tags):
    total = sum(rolls)
    if crit:
        total *= 2
    print(target, total, tags)


log_hit("orc", 3, 4)
log_hit("troll", 5, 6, crit=True, zone="head", weather="rain")
rolls = [1, 2, 3]
extra = {"zone": "leg"}
log_hit("imp", *rolls, **extra)
```

```output
orc 7 {}
troll 22 {'zone': 'head', 'weather': 'rain'}
imp 6 {'zone': 'leg'}
```

```notes
1 = "`target` is positional-only, `rolls` is a tuple, `crit` is keyword-only, `tags` is a dict."
9 = "`crit=True` goes to the keyword-only parameter, and the other names land in `tags`."
12 = "`*rolls` spreads the list, and `**extra` spreads the dict."
```

## only_keyword.py

```python
def move(*, source, target, amount):
    return f"moved {amount} from {source} to {target}"


print(move(source=3, target=8, amount=5))
print(move(3, 8, 5))
```

```output
moved 5 from 3 to 8
Traceback (most recent call last):
  File "only_keyword.py", line 6, in <module>
    print(move(3, 8, 5))
          ~~~~^^^^^^^^^
TypeError: move() takes 0 positional arguments but 3 were given
```

```notes
1 = "The bare `*` makes all three parameters keyword-only."
5 = "Named, the call reads like a sentence."
6 = "Positional values are refused, so a swap cannot happen silently."
```

## incident_swap.log

{{quiz:c3-incident-1}}

# Scope: local and global

- A name assigned in a function is local to the whole body.
- A name only read is looked up outside.
- `global` lets a function rebind a module name. Avoid it.

## ideia.md

```md
# Scope: local and global
- A name assigned inside a function is local to that function, in the whole body.
- A name that is only read is looked up outside: first in the module, then in the built-ins.
- Read a name that is assigned later in the same body, and you get `UnboundLocalError`.
- `global name` makes assignments change the module's name instead of a local one.
- Prefer arguments in and `return` out. A function that touches globals is hard to test and to follow.
- Closures and `nonlocal` come in a later island.
- See the Python docs, "Execution model".
```

```notes
2 = "Python decides this when it compiles the function, not when the line runs."
5 = "Without this line, `gold = 0` would create a new local name."
6 = "Pass the value in and return the result, and no `global` is needed."
```

## scopes.py

```python
gold = 10


def spend(cost):
    left = gold - cost
    return left


def reset():
    global gold
    gold = 0


print(spend(3))
print(gold)
reset()
print(gold)
```

```output
7
10
0
```

```notes
5 = "`gold` is only read here, so it is found in the module."
6 = "`left` is local: it does not exist outside `spend`."
10 = "`global` is what lets `reset` change the module's name."
```

## unbound.py

```python
gold = 10


def spend(cost):
    gold = gold - cost
    return gold


print(spend(3))
```

```output
Traceback (most recent call last):
  File "unbound.py", line 9, in <module>
    print(spend(3))
          ~~~~~^^^
  File "unbound.py", line 5, in spend
    gold = gold - cost
           ^^^^
UnboundLocalError: cannot access local variable 'gold' where it is not associated with a value
```

```notes
5 = "The assignment makes `gold` local, so the right side reads a local that is still empty."
```

## incident_scope.log

{{quiz:c4-incident-1}}

# Extra: functions are objects

- A function is a value: store it, pass it, return it.
- `callable` tells whether you may call a value.
- `functools.partial` fills in some arguments in advance.

## ideia.md

```md
# Functions are objects
- A function is a value, like a number: put it in a variable, a list or a dict.
- `attack` without parentheses is the function. `attack(10)` calls it.
- A dict of functions can replace a chain of `if` and `elif` for picking an action.
- `callable(x)` tells whether you may call `x`, and `f.__name__` is the name of a function.
- `functools.partial(f, a)` makes a new function with some arguments already filled in.
- `from functools import partial` brings one name from a module. Modules have their own master.
- See the Python docs, "functools".
```

```notes
3 = "No parentheses, no call: the name just refers to the function."
6 = "The new function keeps the filled-in values and waits for the rest."
```

## first_class.py

```python
def slash(power):
    return power * 2


def bash(power):
    return power + 5


attacks = {"slash": slash, "bash": bash}
for name in attacks:
    print(name, attacks[name](10))
print(slash.__name__)
print(callable(slash))
```

```output
slash 20
bash 15
slash
True
```

```notes
9 = "The dict stores the functions themselves, not their results."
11 = "`attacks[name]` is a function, and `(10)` calls it."
```

## use_partial.py

```python
from functools import partial


def hit(power, target, bonus):
    return f"{target} takes {power + bonus}"


hit_orc = partial(hit, 10, "orc")
print(hit_orc(2))
print(hit_orc(bonus=5))
print(hit_orc.args)
```

```output
orc takes 12
orc takes 15
(10, 'orc')
```

```notes
8 = "`power` and `target` are filled in. `bonus` is still open."
10 = "The open parameter can be given by name."
11 = "The stored arguments are on the object, as a tuple."
```
