+++
title = "Olá"
npc = "Mestra Pythonia"
hello = ["Vamos rodar Python."]
after = "Agora você roda Python."
+++

# Primeiros programas

- Cada exemplo roda no CPython fixado.

## ola.py

```python
nome = "Lambdaria"
print(f"Olá, {nome}!")
print(f"{len(nome)} letras")
```

```output
Olá, Lambdaria!
9 letras
```

## converte.py

```python
texto = "abc"
total = 10 * int(texto)
print(total)
```

```output
Traceback (most recent call last):
  File "converte.py", line 2, in <module>
    total = 10 * int(texto)
                 ~~~^^^^^^^
ValueError: invalid literal for int() with base 10: 'abc'
```

## sintaxe.py

```python
def dobro(n)
    return n * 2
```

```output
  File "sintaxe.py", line 1
    def dobro(n)
                ^
SyntaxError: expected ':'
```

## tarefas.py

```python
import asyncio


async def buscar(nome: str, segundos: float) -> int:
    await asyncio.sleep(segundos)
    return len(nome)


async def main() -> None:
    async with asyncio.TaskGroup() as grupo:
        primeira = grupo.create_task(buscar("inventory", 0.2))
        segunda = grupo.create_task(buscar("prices", 0.1))
    print(f"total = {primeira.result() + segunda.result()}")


asyncio.run(main())
```

```output
total = 15
```
