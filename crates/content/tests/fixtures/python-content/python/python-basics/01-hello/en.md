+++
title = "Hello"
npc = "Master Pythonia"
hello = ["Let us run Python."]
after = "Now you run Python."
+++

# First programs

- Each example runs on the pinned CPython.

## hello.py

```python
name = "Lambdaria"
print(f"Hello, {name}!")
print(f"{len(name)} letters")
```

```output
Hello, Lambdaria!
9 letters
```

## parse.py

```python
text = "abc"
total = 10 * int(text)
print(total)
```

```output
Traceback (most recent call last):
  File "parse.py", line 2, in <module>
    total = 10 * int(text)
                 ~~~^^^^^^
ValueError: invalid literal for int() with base 10: 'abc'
```

## syntax.py

```python
def double(n)
    return n * 2
```

```output
  File "syntax.py", line 1
    def double(n)
                 ^
SyntaxError: expected ':'
```

## tasks.py

```python
import asyncio


async def fetch(name: str, seconds: float) -> int:
    await asyncio.sleep(seconds)
    return len(name)


async def main() -> None:
    async with asyncio.TaskGroup() as group:
        first = group.create_task(fetch("inventory", 0.2))
        second = group.create_task(fetch("prices", 0.1))
    print(f"total = {first.result() + second.result()}")


asyncio.run(main())
```

```output
total = 15
```
