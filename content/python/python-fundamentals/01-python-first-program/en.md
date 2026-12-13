+++
title = "From python3 to a running program"
npc = "Master Rafael Rastro"
hello = [
  "Come into the blue and yellow workshop. Here a program is one file and one command.",
  "Let's run it, break it on purpose, and learn to read what Python says when it fails.",
]
after = "Good. When Python complains, start at the last line. It says what happened."

[techniques.read-traceback-bottom-up]
name = "Read the traceback bottom-up"
desc = "The last line holds the error type and the message. Then climb the frames to the last `File` of your own code, which points at the line where the error showed up."

[techniques.errors-to-stderr]
name = "Errors go to stderr"
desc = "Write error messages with `print(..., file=sys.stderr)`. Then `>` and `|` carry only the data, and whatever watches stderr sees the failure."

[techniques.repr-in-fstrings]
name = "`!r` in f-strings when debugging"
desc = "Use `{value!r}` to see the `repr`: the quotes reveal stray spaces and tell the text `None` apart from the value `None`."
+++

# A first program

- `python3 hello.py` runs a file, top to bottom.
- `print` writes to the screen, with `sep` and `end` adjustable.
- A `def` only defines the function: the body runs when it is called.

## ideia.md

```md
# A first program
- `python3 hello.py` reads the file and runs one statement after another, top to bottom.
- `print` writes its arguments separated by a space and ends with a newline.
- `sep=` changes the separator and `end=` changes the ending.
- There is no required `main`: the file itself is the program.
- A block is marked by indentation (four spaces), not by braces.
- A `def` only defines the function. The body runs when it is called.
- See the Python docs, "An Informal Introduction to Python".
```

```notes
3 = "Each argument is turned into text with `str`, and the texts are joined by the separator."
5 = "A `main` is only a convention. The chapter on modules shows what `__name__` is for."
7 = "Defining and calling are two steps. Without the call, the body never runs."
```

## hello.py

```python
print("start")
total = 2 + 3
print(total)
print("a", "b", sep="-")
print("no newline", end="|")
print("end")
```

```output
start
5
a-b
no newline|end
```

```notes
1 = "The first line runs first. There is no entry point to declare."
4 = "Two arguments, joined by `sep`."
5 = "`end` swaps the newline for a bar, so the next `print` continues on the same line."
```

## order.py

```python
def greet():
    print("inside greet")

print("before")
greet()
print("after")
```

```output
before
inside greet
after
```

```notes
1 = "`def` creates the function and prints nothing."
5 = "The call runs the body, and only then does line 6 run."
```

# Names and values

- `=` binds a name to a value.
- The type lives in the value, not in the name.
- PEP 8 asks for `snake_case` for ordinary names.

## ideia.md

```md
# Names and values
- `=` binds a name to a value. There is no type declaration.
- The type belongs to the value. The same name can later be bound to a value of another type.
- `type(x)` shows the type of the value `x` has right now.
- The basic types: `int`, `float`, `str` and `bool`.
- PEP 8 asks for `snake_case` for variables and functions, and `UPPER_CASE` for constants.
- A constant is only a convention: Python does not stop you from rebinding it.
- See the Python docs, "An Informal Introduction to Python", and PEP 8.
```

```notes
3 = "Binding again does not change the old value, it only moves the name."
4 = "`type` describes the value, not the name."
6 = "Names like `playerName` work, but they break the community's style."
```

```panel
kind = "table"
title = "Names in PEP 8"
header = ["For", "Style", "Example"]
rows = [
  ["variable, function", "`snake_case`", "`extra_lives`"],
  ["constant", "`UPPER_CASE`", "`MAX_LIVES`"],
  ["class", "`CamelCase`", "`Backpack`"],
]
```

## values.py

```python
lives = 3
lives = lives - 1
name = "Ada"
price = 9.5
ready = True
print(name, lives, price, ready)
print(type(lives), type(name), type(price), type(ready))
lives = "three"
print(type(lives))
```

```output
Ada 2 9.5 True
<class 'int'> <class 'str'> <class 'float'> <class 'bool'>
<class 'str'>
```

```notes
2 = "This binds `lives` to the result of the sum, a new `int`."
7 = "Four values, four types."
8 = "The same name now points to a `str`. Nothing complains."
```

## incident-types.log

{{quiz:c2-incident-1}}

# Reading a traceback

- The last line holds the error and the message.
- Frames run from oldest to most recent.
- A `SyntaxError` shows up before any line runs.

## ideia.md

```md
# Reading a traceback
- An unhandled error prints `Traceback (most recent call last):`, the frames and, last, the error.
- Each frame shows file, line, function and the code.
- Frames come in order: the most recent call is last, right above the error.
- The carets (PEP 657) and the `~` marks show the part of the line that failed.
- Read bottom-up: the type and message, then the last frame of your own code.
- `NameError` is the error for a name that was never bound. It only shows when the line runs.
- A `SyntaxError` comes from reading the file, before any line runs.
- See it in Lambdaria: no Python code. Compare the server's `main` in `crates/server/src/main.rs`, where Rust's compiler reports a wrong name before anything runs. See the Python docs, "Errors and Exceptions", and PEP 657.
```

```notes
2 = "The text in parentheses gives the order: the most recent call comes last."
5 = "The marks point at the exact expression. With several calls on one line, that matters."
7 = "The message may suggest a similar name."
```

## crash.py

```python
def cart_total(prices):
    total = 0
    for price in prices:
        total = total + price
    return totl

print("begin")
print(cart_total([10, 20]))
```

```output
begin
Traceback (most recent call last):
  File "crash.py", line 8, in <module>
    print(cart_total([10, 20]))
          ~~~~~~~~~~^^^^^^^^^^
  File "crash.py", line 5, in cart_total
    return totl
           ^^^^
NameError: name 'totl' is not defined. Did you mean: 'total'?
```

```notes
5 = "The line that failed: `totl` was never bound."
```

## syntax.py

```python
lives = 3
if lives > 0
    print("alive")
```

```output
  File "syntax.py", line 2
    if lives > 0
                ^
SyntaxError: expected ':'
```

```notes
2 = "The `:` at the end of the `if` is missing."
```

## trap-name.py

{{quiz:c3-trap-1}}

## incident-name.log

{{quiz:c3-incident-1}}

# f-strings and stderr

- `f"{name}"` puts values in text.
- `{x!r}`, `{x:.2f}` and `{x=}` help to debug and to format.
- Errors go to stderr.

## ideia.md

```md
# f-strings and stderr
- A string with an `f` prefix evaluates what is in braces: `f"Hi, {name}"`.
- `{expr!r}` shows the value's `repr`, with quotes around text. It is the best way to debug.
- `{price:.2f}` formats with two decimal places.
- `{x=}` shows the expression's text, the `=` and the value.
- Without the `f` prefix, the braces stay in the text as they are.
- `print(..., file=sys.stderr)` writes to stderr, the error channel. A bare `print` uses stdout.
- `>` and `|` carry only stdout. stderr still reaches the terminal.
- See the Python docs, "Input and Output", and "Lexical analysis".
```

```notes
4 = "`.2f` asks for two places, even if the value is 9.5."
5 = "Handy for a quick `print`: the name shows up without typing it twice."
8 = "Redirecting to a file does not capture stderr."
```

```panel
kind = "table"
title = "Inside the braces"
header = ["Written", "Shows"]
rows = [
  ["`{x}`", "the value, as `str`"],
  ["`{x!r}`", "the value's `repr`"],
  ["`{x:.2f}`", "the value with two places"],
  ["`{x=}`", "`x=` and the value"],
]
```

## texts.py

```python
import sys

name = "Ada"
items = ["map", "key"]
price = 9.5
print(f"Hello, {name}!")
print(f"{name} carries {len(items)} items")
print(f"price: {price:.2f}")
print(f"{name!r} and {items!r}")
print(f"{price=}")
print("warning: low light", file=sys.stderr)
```

```output
Hello, Ada!
Ada carries 2 items
price: 9.50
'Ada' and ['map', 'key']
price=9.5
```

```notes
7 = "The call to `len` runs inside the braces."
10 = "`{price=}` prints the name, the `=` and the value."
11 = "This goes to stderr, so it does not show in the output above."
```

## brackets.py

```python
code = "A1 "
print(f"[{code}]")
print(f"[{code!r}]")
```

```output
[A1 ]
['A1 ']
```

```notes
2 = "The trailing space hides between the brackets."
3 = "The `repr` quotes reveal the stray space."
```

## trap-prefix.py

{{quiz:c4-trap-1}}

## incident-stdout.log

{{quiz:c4-incident-1}}

# Extra: what python3 does

- `python3` compiles the file to bytecode and runs it.
- `.pyc` files live in `__pycache__`.
- The REPL and template strings (PEP 750).

## ideia.md

```md
# What python3 does
- `python3` compiles the file to bytecode and then runs it on a virtual machine.
- The bytecode of an imported module is cached in `__pycache__`, in `.pyc` files.
- `python3 -m dis` prints a file's bytecode.
- The REPL (`python3` without a file) reads, runs and shows the value of each expression.
- In the REPL, `_` holds the last value shown.
- A template string (PEP 750), written `t"..."`, is a `Template`: it keeps the texts and the values apart.
- Whoever receives the `Template` decides how to join the parts, for example by escaping HTML.
- See the Python docs, "dis", and PEP 750.
```

```notes
4 = "Each line of `dis` is a bytecode instruction, with the code's line number on the left."
7 = "The `t` in place of the `f` does not build the text: it keeps the parts."
8 = "That avoids building a query or HTML by gluing values together by hand."
```

```panel
kind = "flow"
title = "From file to process"
steps = ["`hello.py`", "compile", "bytecode", "the virtual machine runs it"]
```

## bytecode.py

```python
print("hello")
```

```output
  0           RESUME                   0

  1           LOAD_NAME                0 (print)
              PUSH_NULL
              LOAD_CONST               0 ('hello')
              CALL                     1
              POP_TOP
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE
```

```notes
1 = "One line of code becomes a few instructions."
```

## template.py

```python
name = "Ada"
template = t"Hello, {name}!"
print(type(template).__name__)
print(template.strings)
print(template.values)
```

```output
Template
('Hello, ', '!')
('Ada',)
```

```notes
2 = "The `t` prefix creates a `Template`, not a `str`."
4 = "The fixed texts, around the value."
5 = "The values, in the order they appear."
```
