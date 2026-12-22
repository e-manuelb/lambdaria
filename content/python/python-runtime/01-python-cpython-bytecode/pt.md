+++
title = "CPython: do código ao bytecode"
npc = "Mestra Ilse Engrenagem"
hello = [
  "Você escreve texto; a máquina não lê texto. Entre, vou abrir a caixa de engrenagens.",
  "Hoje você aprende a ler o bytecode, a seguir os quadros de um traceback e a ver o interpretador se adaptar.",
]
after = "Agora você olha antes de adivinhar. Quando alguém disser que um jeito é mais rápido, abra o bytecode e depois meça."

[techniques.read-dis-before-guessing]
name = "Ler o `dis` antes de adivinhar"
desc = "Antes de reescrever por desempenho, desmonte a função com `dis` e compare as instruções. O que parece caro no texto nem sempre vira mais instruções."

[techniques.local-names-in-hot-loops]
name = "Nomes locais em laços quentes"
desc = "Num laço muito executado e medido como lento, guarde a global, o atributo ou o método num nome local antes do laço."

[techniques.wheels-before-upgrading]
name = "Conferir wheels antes de atualizar"
desc = "Antes de trocar a versão do Python, confira se cada dependência com código compilado publica um wheel para ela."
+++

# Do texto ao bytecode

- O CPython compila o código para bytecode e então o executa.
- Módulos importados guardam o bytecode em arquivos `.pyc`.
- `dis` mostra as instruções.

## ideia.md

```md
# Do texto ao bytecode
- O CPython lê o arquivo, compila para um objeto de código (`code`) e o interpretador executa as instruções dele, o bytecode. Não é código de máquina do processador.
- Ao importar um módulo, o resultado vai para `__pycache__`, num arquivo `.pyc` com a versão no nome. Na próxima importação, se o fonte não mudou, a compilação é pulada. O script principal não é guardado.
- O `.pyc` acelera a carga, não a execução: as instruções são as mesmas.
- `python3 -m dis arquivo.py` desmonta o arquivo. Cada linha traz o número da linha do fonte, a instrução e o argumento. No código, `dis.dis(funcao)` faz o mesmo com uma função.
- O bytecode muda entre versões do Python. Ele não é uma interface estável.
- Pacotes com código em C são publicados como wheels por versão. Sem wheel para a sua, o instalador compila o sdist, o que pede compilador e demora. Confira isso antes de atualizar o Python.
- Veja a documentação do Python, "dis" e "Glossary" (bytecode).
```

```notes
4 = "Carga, não velocidade."
7 = "Vale olhar antes do upgrade."
```

## dobrar.py

```python
def dobrar(n):
    return n * 2
```

```output
  0           RESUME                   0

  1           LOAD_CONST               0 (<code object dobrar at 0x0, file "dobrar.py", line 1>)
              MAKE_FUNCTION
              STORE_NAME               0 (dobrar)
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE

Disassembly of <code object dobrar at 0x0, file "dobrar.py", line 1>:
  1           RESUME                   0

  2           LOAD_FAST_BORROW         0 (n)
              LOAD_SMALL_INT           2
              BINARY_OP                5 (*)
              RETURN_VALUE
```

```notes
2 = "Uma multiplicação vira uma instrução `BINARY_OP`."
```

## compilar.py

```python
import py_compile
from importlib.util import cache_from_source
from pathlib import Path

Path("taxa.py").write_text("TAXA = 5\n")
alvo = Path(cache_from_source("taxa.py"))
print(alvo)
print(alvo.exists())
py_compile.compile("taxa.py")
print(alvo.exists())

codigo = compile("total = preco * 2", "loja", "exec")
print(codigo.co_names)
```

```output
__pycache__/taxa.cpython-315.pyc
False
True
('preco', 'total')
```

```notes
9 = "Grava o `.pyc` mesmo sem importar."
12 = "`compile` devolve um objeto de código."
13 = "Os nomes que o código usa."
```

## incidente_instalacao_lenta.log

{{quiz:c1-incident-1}}

# Quadros e o laço de avaliação

- Cada chamada cria um quadro com seus nomes locais.
- O traceback lista os quadros, do mais antigo ao mais novo.

## ideia.md

```md
# Quadros e o laço de avaliação
- O interpretador é um laço: pega a próxima instrução, executa, repete. Uma pilha de valores guarda os resultados parciais.
- Cada chamada de função cria um quadro (frame): o código, os nomes locais, a instrução atual e uma ligação para quem chamou (`f_back`).
- Por isso duas chamadas da mesma função não misturam variáveis: cada uma tem o seu quadro.
- Quando uma exceção sobe sem ser tratada, o traceback mostra esses quadros. O último é onde o erro aconteceu, então leia de baixo para cima.
- O nome ser local ou global é decidido na compilação: se a função atribui o nome em qualquer linha, ele é local na função inteira, a menos que ela declare `global`. Ler o nome antes da atribuição levanta `UnboundLocalError`.
- Recursão sem fim cria quadros até estourar o limite e levantar `RecursionError`.
- Veja a documentação do Python, "Data model" (frame objects) e "Execution model".
```

```notes
3 = "Um quadro por chamada."
6 = "Atribuir torna o nome local."
```

## caminho.py

```python
import sys


def caminho():
    quadro = sys._getframe()
    nomes = []
    while quadro:
        nomes.append(quadro.f_code.co_name)
        quadro = quadro.f_back
    return nomes


def fechar_pedido():
    return caminho()


print(fechar_pedido())
```

```output
['caminho', 'fechar_pedido', '<module>']
```

```notes
5 = "O quadro desta chamada."
9 = "Sobe para quem chamou."
```

## preco_faltando.py

```python
def buscar(precos, item):
    return precos[item]


def somar(itens):
    precos = {"pao": 4}
    return sum(buscar(precos, i) for i in itens)


print(somar(["pao", "mel"]))
```

```output
Traceback (most recent call last):
  File "preco_faltando.py", line 10, in <module>
    print(somar(["pao", "mel"]))
          ~~~~~^^^^^^^^^^^^^^^^
  File "preco_faltando.py", line 7, in somar
    return sum(buscar(precos, i) for i in itens)
  File "preco_faltando.py", line 7, in <genexpr>
    return sum(buscar(precos, i) for i in itens)
               ~~~~~~^^^^^^^^^^^
  File "preco_faltando.py", line 2, in buscar
    return precos[item]
           ~~~~~~^^^^^^
KeyError: 'mel'
```

```notes
2 = "O quadro mais fundo: onde falhou."
```

## armadilha_contador_visitas.py

{{quiz:c2-trap-1}}

# Locais, globais e atributos

- Um nome local é um índice; um global é uma busca em dicionário.
- Atributos são buscados a cada uso.
- Só mude o que um laço quente realmente gasta.

## ideia.md

```md
# Locais, globais e atributos
- Locais ficam numa lista no quadro e são lidos por posição: `LOAD_FAST`.
- Uma global é procurada por nome no dicionário do módulo e, se não estiver lá, no de builtins: `LOAD_GLOBAL`. Um nome como `len` passa pelos dois.
- `obj.campo` é `LOAD_ATTR`, repetido a cada passagem do laço.
- No nível do módulo, os nomes usam `LOAD_NAME` e `STORE_NAME`, que também são buscas em dicionário. Por isso um laço dentro de uma função costuma ser mais rápido.
- Num laço quente, `taxa = config.taxa` antes do `for` troca uma busca por passagem por uma leitura local.
- Fora de um laço quente, isso só deixa o código pior de ler. Desmonte, e depois meça.
- O nome local é uma foto: se a global mudar durante o laço, a cópia não muda.
```

```notes
2 = "Posição, não nome."
6 = "A troca típica."
```

## taxas.py

```python
TAXA = 3


def cobrar(precos, caixa):
    total = 0
    for p in precos:
        total += p * caixa.margem + TAXA
    return total
```

```output
  0           RESUME                   0

  1           LOAD_SMALL_INT           3
              STORE_NAME               0 (TAXA)

  4           LOAD_CONST               1 (<code object cobrar at 0x0, file "taxas.py", line 4>)
              MAKE_FUNCTION
              STORE_NAME               1 (cobrar)
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE

Disassembly of <code object cobrar at 0x0, file "taxas.py", line 4>:
  4           RESUME                   0

  5           LOAD_SMALL_INT           0
              STORE_FAST               2 (total)

  6           LOAD_FAST                0 (precos)
              GET_ITER                 0
      L1:     FOR_ITER                39 (to L2)
              STORE_FAST               3 (p)

  7           LOAD_FAST_BORROW_LOAD_FAST_BORROW 35 (total, p)
              LOAD_FAST_BORROW         1 (caixa)
              LOAD_ATTR                0 (margem)
              BINARY_OP                5 (*)
              LOAD_GLOBAL              2 (TAXA)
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
7 = "`LOAD_ATTR` e `LOAD_GLOBAL` dentro do laço."
```

## contar_buscas.py

```python
import dis

PESO = 2


def lento(caixas):
    return [c * PESO + len(str(c)) for c in caixas]


def rapido(caixas, peso=PESO, tamanho=len, texto=str):
    return [c * peso + tamanho(texto(c)) for c in caixas]


for f in (lento, rapido):
    ops = [i.opname for i in dis.get_instructions(f)]
    print(f.__name__, sum(o.startswith("LOAD_GLOBAL") for o in ops))
    print(f([5, 70]))
```

```output
lento 3
[11, 142]
rapido 0
[11, 142]
```

```notes
7 = "Três nomes globais por passagem."
10 = "Valores padrão viram locais."
```

## armadilha_laco_de_precos.py

{{quiz:c3-trap-1}}

## incidente_script_lento.log

{{quiz:c3-incident-1}}

# O interpretador que se adapta

- Depois de aquecer, instruções viram versões especializadas (PEP 659).
- Mudar de tipo faz a instrução se readaptar.

## ideia.md

```md
# O interpretador que se adapta
- O CPython observa o que cada instrução recebe. Depois de algumas execuções, troca a instrução genérica por uma especializada, como `BINARY_OP_ADD_INT` para somar inteiros. É o interpretador adaptativo especializante, PEP 659.
- A versão especializada faz uma checagem barata e, se o palpite falhar, volta ao caminho geral. O resultado nunca muda, só o custo.
- `dis` mostra por padrão o bytecode original. `adaptive=True` mostra o que está em uso agora.
- Uma medição de uma única chamada pega o código frio. Meça muitas repetições.
- Código com tipos estáveis num mesmo ponto aproveita mais. Não escreva o programa em função disso sem medir.
- Veja a PEP 659, "Specializing Adaptive Interpreter".
```

```notes
2 = "Palpite observado."
4 = "O que roda agora."
```

## aquecer.py

```python
import dis


def juntar(a, b):
    return a + b


def ver():
    for i in dis.get_instructions(juntar, adaptive=True):
        if i.opname.startswith("BINARY"):
            print(i.opname)


ver()
for _ in range(100):
    juntar(1, 2)
ver()
for _ in range(100):
    juntar("a", "b")
ver()
```

```output
BINARY_OP
BINARY_OP_ADD_INT
BINARY_OP_ADD_UNICODE
```

```notes
14 = "Frio: instrução genérica."
15 = "Aquece com inteiros."
18 = "Agora com textos."
```

## incidente_dis_sem_especializacao.log

{{quiz:c4-incident-1}}

# Mais fundo: JIT e outras implementações

- O JIT experimental (PEP 744) vem desligado.
- CPython é uma implementação; há outras.

## ideia.md

```md
# Mais fundo: JIT e outras implementações
- Um JIT compila trechos quentes para código de máquina durante a execução. O do CPython (PEP 744) é experimental e vem desligado; onde o build o inclui, `PYTHON_JIT=1` o liga.
- `sys._jit.is_enabled()` responde se ele está ativo. O sublinhado avisa que é um detalhe desta implementação.
- PyPy é outra implementação da linguagem, com um JIT maduro. Há também Python para microcontroladores, como o MicroPython, e para outras plataformas.
- Recursos e desempenho variam entre elas. Extensões em C nem sempre funcionam fora do CPython.
- `sys.implementation.name` diz em qual você está.
- Antes de trocar de implementação, rode a suíte de testes nela e meça o seu programa.
- Veja a documentação do Python, "What's New In Python 3.15", e a PEP 744.
```

```notes
2 = "Experimental e opcional."
```

## qual_python.py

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
5 = "Desligado, a menos que você peça."
```
