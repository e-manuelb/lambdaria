+++
title = "Verificações"
npc = "Mestra Pythonia"
hello = ["Agora com ferramentas."]
after = "Agora você confere o código."
+++

# Ferramentas

- Cada ferramenta tem a sua saída.

## tipos.py

```python
def saudar(nome: str) -> str:
    return "Olá, " + nome


def tamanho(texto: str | None) -> int:
    return len(texto)


saudar(42)
```

```output
tipos.py:6: error: Argument 1 to "len" has incompatible type "str | None"; expected "Sized"  [arg-type]
tipos.py:9: error: Argument 1 to "saudar" has incompatible type "int"; expected "str"  [arg-type]
Found 2 errors in 1 file (checked 1 source file)
```

## tipado.py

```python
def saudar(nome: str) -> str:
    return "Olá, " + nome


print(saudar("Rita"))
```

```output
Success: no issues found in 1 source file
```

## test_preco.py

```python
def com_desconto(preco: int, pct: int) -> int:
    return preco - preco * pct // 100


def test_dez_por_cento() -> None:
    assert com_desconto(200, 10) == 180


def test_sem_desconto() -> None:
    assert com_desconto(200, 0) == 100
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0 -- /home/runner/env/bin/python3
rootdir: /home/runner/work/ex-0004
collecting ... collected 2 items

test_preco.py::test_dez_por_cento PASSED                                 [ 50%]
test_preco.py::test_sem_desconto FAILED                                  [100%]

=================================== FAILURES ===================================
______________________________ test_sem_desconto _______________________________

    def test_sem_desconto() -> None:
>       assert com_desconto(200, 0) == 100
E       assert 200 == 100
E        +  where 200 = com_desconto(200, 0)

test_preco.py:10: AssertionError
=========================== short test summary info ============================
FAILED test_preco.py::test_sem_desconto - assert 200 == 100
========================= 1 failed, 1 passed in 0.04s ==========================
```

## estilo.py

```python
import sys
import os


def total(itens):
    usado = 0
    return sum(itens)
```

```output
I001 [*] Import block is un-sorted or un-formatted
 --> estilo.py:1:1
  |
1 | / import sys
2 | | import os
  | |_________^
help: Organize imports
  |
1 + import os
2 | import sys
  - import os
3 |
  |

F401 [*] `sys` imported but unused
 --> estilo.py:1:8
  |
1 | import sys
  |        ^^^
2 | import os
  |
help: Remove unused import: `sys`
  |
  - import sys
1 | import os
  |

F401 [*] `os` imported but unused
 --> estilo.py:2:8
  |
1 | import sys
2 | import os
  |        ^^
help: Remove unused import: `os`
  |
1 | import sys
  - import os
2 |
  |

F841 Local variable `usado` is assigned to but never used
 --> estilo.py:6:5
  |
5 | def total(itens):
6 |     usado = 0
  |     ^^^^^
7 |     return sum(itens)
  |
help: Remove assignment to unused variable `usado`
  |
5 | def total(itens):
  -     usado = 0
6 |     return sum(itens)
  |
note: This is an unsafe fix and may change runtime behavior

Found 4 errors.
[*] 3 fixable with `--fix` (1 unsafe fix available with `--fix --unsafe-fixes`).
```

## formato.py

```python
precos = {"espada":120,"escudo" : 80}
print( precos["espada"] )
```

```output
--- formato.py
+++ formato.py
@@ -1,2 +1,2 @@
-precos = {"espada":120,"escudo" : 80}
-print( precos["espada"] )
+precos = {"espada": 120, "escudo": 80}
+print(precos["espada"])

1 file would be reformatted
```

## dobro.py

```python
def dobro(n):
    return n * 2


print(dobro(21))
```

```output
  0           RESUME                   0

  1           LOAD_CONST               0 (<code object dobro at 0x0, file "dobro.py", line 1>)
              MAKE_FUNCTION
              STORE_NAME               0 (dobro)

  5           LOAD_NAME                1 (print)
              PUSH_NULL
              LOAD_NAME                0 (dobro)
              PUSH_NULL
              LOAD_SMALL_INT          21
              CALL                     1
              CALL                     1
              POP_TOP
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE

Disassembly of <code object dobro at 0x0, file "dobro.py", line 1>:
  1           RESUME                   0

  2           LOAD_FAST_BORROW         0 (n)
              LOAD_SMALL_INT           2
              BINARY_OP                5 (*)
              RETURN_VALUE
```

## fib.py

```python
def fib(n: int) -> int:
    return n if n < 2 else fib(n - 1) + fib(n - 2)


print(fib(10))
```

```output
55
         181 function calls (5 primitive calls) in 0.002 seconds

   Ordered by: call count

   ncalls  tottime  percall  cumtime  percall filename:lineno(function)
    177/1    0.001    0.000    0.002    0.002 fib.py:1(fib)
        1    0.000    0.000    0.000    0.000 {built-in method builtins.exec}
        1    0.000    0.000    0.000    0.000 {built-in method builtins.print}
        1    0.000    0.000    0.000    0.000 {method 'disable' of '_lsprof.Profiler' objects}
        1    0.000    0.000    0.000    0.000 fib.py:1(<module>)
```
