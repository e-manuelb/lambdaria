+++
title = "CPython: from source to bytecode"
npc = "Master Ilse Engrenagem"
hello = [
  "You write text; the machine does not read text. Come in, I will open the gearbox.",
  "Today you learn to read bytecode, follow the frames of a traceback and watch the interpreter adapt.",
]
after = "Now you look before you guess. When somebody says one way is faster, open the bytecode and then measure."

[techniques.read-dis-before-guessing]
name = "Read `dis` before guessing"
desc = "Before rewriting for speed, disassemble the function with `dis` and compare instructions. What looks costly in the text is not always more instructions."

[techniques.local-names-in-hot-loops]
name = "Local names in hot loops"
desc = "In a loop that runs a lot and was measured as slow, bind the global, attribute or method to a local name before the loop."

[techniques.wheels-before-upgrading]
name = "Check wheels before upgrading"
desc = "Before moving to a new Python version, check that every dependency with compiled code publishes a wheel for it."
+++

# From source to bytecode

- CPython compiles source to bytecode and then runs it.
- Imported modules cache their bytecode in `.pyc` files.
- `dis` shows the instructions.

## ideia.md

```md
# From source to bytecode
- CPython reads the file, compiles it to a code object (`code`) and the interpreter runs its instructions, the bytecode. It is not the processor's machine code.
- When a module is imported, the result goes to `__pycache__`, in a `.pyc` file named after the version. On the next import, if the source did not change, compiling is skipped. The main script is not cached.
- A `.pyc` speeds up loading, not running: the instructions are the same.
- `python3 -m dis file.py` disassembles the file. Each line has the source line number, the instruction and its argument. In code, `dis.dis(func)` does the same for one function.
- Bytecode changes between Python versions. It is not a stable interface.
- Packages with C code are published as wheels per version. With no wheel for yours, the installer builds the sdist, which needs a compiler and takes long. Check this before upgrading Python.
- See the Python docs, "dis" and "Glossary" (bytecode).
```

```notes
4 = "Loading, not speed."
7 = "Worth a look before upgrading."
```

## double.py

```python
def double(n):
    return n * 2
```

```output
  0           RESUME                   0

  1           LOAD_CONST               0 (<code object double at 0x0, file "double.py", line 1>)
              MAKE_FUNCTION
              STORE_NAME               0 (double)
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE

Disassembly of <code object double at 0x0, file "double.py", line 1>:
  1           RESUME                   0

  2           LOAD_FAST_BORROW         0 (n)
              LOAD_SMALL_INT           2
              BINARY_OP                5 (*)
              RETURN_VALUE
```

```notes
2 = "One multiplication becomes a `BINARY_OP` instruction."
```

## compile_it.py

```python
import py_compile
from importlib.util import cache_from_source
from pathlib import Path

Path("fee.py").write_text("FEE = 5\n")
target = Path(cache_from_source("fee.py"))
print(target)
print(target.exists())
py_compile.compile("fee.py")
print(target.exists())

code = compile("total = price * 2", "shop", "exec")
print(code.co_names)
```

```output
__pycache__/fee.cpython-315.pyc
False
True
('price', 'total')
```

```notes
9 = "Writes the `.pyc` without importing."
12 = "`compile` returns a code object."
13 = "The names the code uses."
```

## slow_install_incident.log

{{quiz:c1-incident-1}}

# Frames and the evaluation loop

- Each call creates a frame with its local names.
- A traceback lists the frames, oldest first.

## ideia.md

```md
# Frames and the evaluation loop
- The interpreter is a loop: fetch the next instruction, run it, repeat. A value stack holds partial results.
- Each function call creates a frame: the code, the local names, the current instruction and a link to the caller (`f_back`).
- That is why two calls of the same function do not mix variables: each has its own frame.
- When an exception goes up unhandled, the traceback shows those frames. The last one is where the error happened, so read from the bottom up.
- Whether a name is local or global is decided at compile time: if the function assigns the name on any line, it is local in the whole function, unless it declares `global`. Reading the name before the assignment raises `UnboundLocalError`.
- Endless recursion creates frames until it passes the limit and raises `RecursionError`.
- See the Python docs, "Data model" (frame objects) and "Execution model".
```

```notes
3 = "One frame per call."
6 = "Assigning makes the name local."
```

## path.py

```python
import sys


def path():
    frame = sys._getframe()
    names = []
    while frame:
        names.append(frame.f_code.co_name)
        frame = frame.f_back
    return names


def close_order():
    return path()


print(close_order())
```

```output
['path', 'close_order', '<module>']
```

```notes
5 = "The frame of this call."
9 = "Goes up to the caller."
```

## missing_price.py

```python
def lookup(prices, item):
    return prices[item]


def add_up(items):
    prices = {"bread": 4}
    return sum(lookup(prices, i) for i in items)


print(add_up(["bread", "honey"]))
```

```output
Traceback (most recent call last):
  File "missing_price.py", line 10, in <module>
    print(add_up(["bread", "honey"]))
          ~~~~~~^^^^^^^^^^^^^^^^^^^^
  File "missing_price.py", line 7, in add_up
    return sum(lookup(prices, i) for i in items)
  File "missing_price.py", line 7, in <genexpr>
    return sum(lookup(prices, i) for i in items)
               ~~~~~~^^^^^^^^^^^
  File "missing_price.py", line 2, in lookup
    return prices[item]
           ~~~~~~^^^^^^
KeyError: 'honey'
```

```notes
2 = "The deepest frame: where it failed."
```

## visit_counter_trap.py

{{quiz:c2-trap-1}}

# Locals, globals and attributes

- A local name is an index; a global is a dictionary lookup.
- Attributes are looked up on every use.
- Change only what a hot loop really spends.

## ideia.md

```md
# Locals, globals and attributes
- Locals live in an array in the frame and are read by position: `LOAD_FAST`.
- A global is searched by name in the module dictionary and, if absent, in builtins: `LOAD_GLOBAL`. A name such as `len` goes through both.
- `obj.field` is `LOAD_ATTR`, repeated on every pass of the loop.
- At module level, names use `LOAD_NAME` and `STORE_NAME`, which are dictionary lookups too. That is why a loop inside a function is usually faster.
- In a hot loop, `rate = config.rate` before the `for` trades one lookup per pass for a local read.
- Outside a hot loop it only makes the code harder to read. Disassemble, then measure.
- The local name is a snapshot: if the global changes during the loop, the copy does not.
```

```notes
2 = "Position, not name."
6 = "The usual swap."
```

## fees.py

```python
RATE = 3


def charge(prices, till):
    total = 0
    for p in prices:
        total += p * till.margin + RATE
    return total
```

```output
  0           RESUME                   0

  1           LOAD_SMALL_INT           3
              STORE_NAME               0 (RATE)

  4           LOAD_CONST               1 (<code object charge at 0x0, file "fees.py", line 4>)
              MAKE_FUNCTION
              STORE_NAME               1 (charge)
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE

Disassembly of <code object charge at 0x0, file "fees.py", line 4>:
  4           RESUME                   0

  5           LOAD_SMALL_INT           0
              STORE_FAST               2 (total)

  6           LOAD_FAST                0 (prices)
              GET_ITER                 0
      L1:     FOR_ITER                39 (to L2)
              STORE_FAST               3 (p)

  7           LOAD_FAST_BORROW_LOAD_FAST_BORROW 35 (total, p)
              LOAD_FAST_BORROW         1 (till)
              LOAD_ATTR                0 (margin)
              BINARY_OP                5 (*)
              LOAD_GLOBAL              2 (RATE)
              BINARY_OP                0 (+)
              BINARY_OP               13 (+=)
              STORE_FAST               2 (total)
              JUMP_BACKWARD           41 (to L1)

  6   L2:     END_FOR
              POP_ITER

  8           LOAD_FAST_BORROW         2 (total)
              RETURN_VALUE
```

```notes
7 = "`LOAD_ATTR` and `LOAD_GLOBAL` inside the loop."
```

## count_lookups.py

```python
import dis

WEIGHT = 2


def slow(boxes):
    return [c * WEIGHT + len(str(c)) for c in boxes]


def fast(boxes, weight=WEIGHT, size=len, text=str):
    return [c * weight + size(text(c)) for c in boxes]


for f in (slow, fast):
    ops = [i.opname for i in dis.get_instructions(f)]
    print(f.__name__, sum(o.startswith("LOAD_GLOBAL") for o in ops))
    print(f([5, 70]))
```

```output
slow 3
[11, 142]
fast 0
[11, 142]
```

```notes
7 = "Three global names per pass."
10 = "Default values become locals."
```

## price_loop_trap.py

{{quiz:c3-trap-1}}

## slow_script_incident.log

{{quiz:c3-incident-1}}

# The adaptive interpreter

- After warming up, instructions turn into specialized versions (PEP 659).
- Changing types makes the instruction adapt again.

## ideia.md

```md
# The adaptive interpreter
- CPython watches what each instruction receives. After a few runs, it swaps the generic instruction for a specialized one, such as `BINARY_OP_ADD_INT` for adding integers. This is the specializing adaptive interpreter, PEP 659.
- The specialized version does a cheap check and, if the guess fails, falls back to the general path. The result never changes, only the cost.
- `dis` shows the original bytecode by default. `adaptive=True` shows what is in use now.
- A measurement of a single call catches cold code. Measure many repetitions.
- Code with stable types at one spot benefits more. Do not shape a program around it without measuring.
- See PEP 659, "Specializing Adaptive Interpreter".
```

```notes
2 = "An observed guess."
4 = "What runs now."
```

## warm_up.py

```python
import dis


def join_two(a, b):
    return a + b


def show():
    for i in dis.get_instructions(join_two, adaptive=True):
        if i.opname.startswith("BINARY"):
            print(i.opname)


show()
for _ in range(100):
    join_two(1, 2)
show()
for _ in range(100):
    join_two("a", "b")
show()
```

```output
BINARY_OP
BINARY_OP_ADD_INT
BINARY_OP_ADD_UNICODE
```

```notes
14 = "Cold: generic instruction."
15 = "Warms up with integers."
18 = "Now with strings."
```

## no_specialization_incident.log

{{quiz:c4-incident-1}}

# Going deeper: the JIT and other implementations

- The experimental JIT (PEP 744) is off by default.
- CPython is one implementation; there are others.

## ideia.md

```md
# Going deeper: the JIT and other implementations
- A JIT compiles hot code to machine code while running. CPython's (PEP 744) is experimental and off by default; where the build includes it, `PYTHON_JIT=1` turns it on.
- `sys._jit.is_enabled()` answers whether it is active. The underscore warns that this is a detail of this implementation.
- PyPy is another implementation of the language, with a mature JIT. There is also Python for microcontrollers, such as MicroPython, and for other platforms.
- Features and performance vary between them. C extensions do not always work outside CPython.
- `sys.implementation.name` says which one you are on.
- Before switching implementations, run the test suite on it and measure your program.
- See the Python docs, "What's New In Python 3.15", and PEP 744.
```

```notes
2 = "Experimental and opt-in."
```

## which_python.py

```python
import sys

print(sys.implementation.name)
print(sys.version_info[:2])
print("jit:", sys._jit.is_enabled())
```

```output
cpython
(3, 15)
jit: False
```

```notes
5 = "Off unless you ask."
```
