+++
title = "Memória e coleta de lixo"
npc = "Zelador Baltazar Faxina"
hello = [
  "Nada some por mágica aqui: ou ninguém aponta mais para a coisa, ou alguém vem varrer.",
  "Hoje você aprende a contar referências, a quebrar ciclos, a medir objetos e a achar onde a memória cresce.",
]
after = "Quando a memória subir, pergunte quem ainda aponta para o objeto. Depois meça, e só então mude o código."

[techniques.refcounting-frees-at-once]
name = "Contagem libera na hora"
desc = "No CPython, o objeto é liberado quando a última referência some. Solte a referência com `del`, ou deixe a variável sair de escopo, em vez de chamar o coletor."

[techniques.weak-references-for-caches]
name = "Referências fracas em caches"
desc = "Um cache que não deve manter objetos vivos usa `weakref.WeakValueDictionary`: a entrada some quando o objeto morre."

[techniques.slots-for-many-small-objects]
name = "`__slots__` para muitos objetos"
desc = "Se há muitos objetos pequenos com os mesmos campos, declare `__slots__` e economize o dicionário de cada um."

[techniques.tracemalloc-for-growth]
name = "`tracemalloc` para o crescimento"
desc = "Tire dois instantâneos, compare-os por linha e olhe a linha que mais cresceu antes de mudar qualquer coisa."
+++

# Contagem de referências

- Cada objeto conta quantas referências apontam para ele.
- Ao chegar a zero, ele é liberado na hora.

## ideia.md

```md
# Contagem de referências
- No CPython cada objeto guarda um contador de referências. Atribuir a um nome, pôr numa lista ou passar para uma função aumenta a conta.
- `del nome` apaga o nome, não o objeto. O objeto morre quando a conta chega a zero.
- Então a liberação é imediata e previsível: não espera um coletor.
- `sys.getrefcount(x)` mostra a conta. Ela inclui a referência temporária do próprio argumento.
- `__del__` roda quando o objeto é destruído. Serve para observar, não para fechar recursos: para isso use `with`.
- Outra implementação do Python pode liberar mais tarde. Não dependa da hora exata.
- Veja a documentação do Python, "sys" (getrefcount) e "Data model".
```

```notes
3 = "Apaga o nome."
4 = "Sem esperar."
```

## contar_referencias.py

```python
import sys

mochila = []
print(sys.getrefcount(mochila))

atalho = mochila
print(sys.getrefcount(mochila))

lista = [mochila]
print(sys.getrefcount(mochila))

del atalho, lista
print(sys.getrefcount(mochila))
```

```output
2
3
4
2
```

```notes
4 = "O argumento também conta."
6 = "Outro nome, mais um."
```

## morte_imediata.py

```python
class Tocha:
    def __del__(self):
        print("apagada")


tocha = Tocha()
outra = tocha
del tocha
print("ainda acesa")
del outra
print("fim")
```

```output
ainda acesa
apagada
fim
```

```notes
8 = "Ainda há `outra`."
10 = "Última referência: liberado aqui."
```

# Ciclos e referências fracas

- Um ciclo nunca chega a zero; o coletor cíclico o encontra.
- Uma referência fraca não mantém o objeto vivo.

## ideia.md

```md
# Ciclos e referências fracas
- Se `a` aponta para `b` e `b` aponta para `a`, apagar os nomes não zera a conta de nenhum. Isso é um ciclo.
- O coletor cíclico (módulo `gc`) procura grupos inalcançáveis e os libera de tempos em tempos. `gc.collect()` força uma passada e devolve quantos objetos inalcançáveis achou.
- Até lá o ciclo ocupa memória, junto com tudo o que ele segura.
- `weakref.ref(x)` aponta sem contar. Depois que `x` morre, chamar a referência devolve `None`.
- `weakref.WeakValueDictionary` é um dicionário cujas entradas somem quando o valor morre. `WeakSet` faz algo parecido para um conjunto.
- Um dicionário comum no módulo, usado como cache, nunca esquece: cada objeto guardado vive até o fim do processo. O mesmo vale para uma lista no módulo.
- Nem todo tipo aceita referência fraca: `list`, `dict` e `int` não.
- Veja a documentação do Python, "gc" e "weakref".
```

```notes
2 = "Contas nunca zeram."
7 = "O cache que só cresce."
```

## ciclo.py

```python
import gc


class No:
    def __init__(self, nome):
        self.nome = nome
        self.par = None

    def __del__(self):
        print("solto", self.nome)


gc.disable()
a, b = No("a"), No("b")
a.par, b.par = b, a
del a, b
print("nada solto ainda")
print(gc.collect())
```

```output
nada solto ainda
solto a
solto b
2
```

```notes
13 = "Sem passadas automáticas, só para mostrar."
16 = "Os nomes somem; o ciclo fica."
18 = "A passada acha os dois."
```

## cache_fraco.py

```python
import weakref


class Mapa:
    def __init__(self, cidade):
        self.cidade = cidade


cache = weakref.WeakValueDictionary()
mapa = Mapa("porto")
cache["porto"] = mapa
print(len(cache))
del mapa
print(len(cache))
```

```output
1
0
```

```notes
9 = "Entradas que não seguram."
13 = "O objeto morre, a entrada sai."
```

## armadilha_cache_de_fichas.py

{{quiz:c2-trap-1}}

## incidente_ciclo_na_memoria.log

{{quiz:c2-incident-1}}

# Tamanho dos objetos

- `sys.getsizeof` mede só o objeto, não o que ele aponta.
- `__slots__` e `array` gastam menos.

## ideia.md

```md
# Tamanho dos objetos
- `sys.getsizeof(x)` devolve os bytes do próprio objeto. Para uma lista, são os ponteiros, sem os itens.
- Uma instância comum guarda os campos num `__dict__`, que é outro objeto.
- `__slots__ = ("x", "y")` troca o dicionário por posições fixas. Cada instância fica menor e não aceita campos novos.
- Vale a pena com muitos objetos pequenos. Em poucos, o ganho não paga a rigidez.
- `array("q", ...)` guarda os números crus, um ao lado do outro. Uma lista guarda ponteiros para objetos `int`.
- Para medir o custo de um grupo de objetos, meça o conjunto, por exemplo com `tracemalloc`.
- Veja a documentação do Python, "Data model" (slots) e "array".
```

```notes
2 = "Raso, não profundo."
6 = "Números crus."
```

## tamanhos.py

```python
import sys
from array import array

numeros = [1] * 1000
print(sys.getsizeof([]))
print(sys.getsizeof(numeros))
print(sys.getsizeof(array("q", numeros)))
print(sys.getsizeof(["x" * 10_000]))
```

```output
56
8056
8080
64
```

```notes
6 = "Mil ponteiros de 8 bytes."
8 = "A string grande não entra."
```

## slots.py

```python
import tracemalloc


class Comum:
    def __init__(self, x):
        self.x = x


class Enxuta:
    __slots__ = ("x",)

    def __init__(self, x):
        self.x = x


def custo(tipo):
    tracemalloc.start()
    guarda = [tipo(i) for i in range(10_000)]
    usado, _ = tracemalloc.get_traced_memory()
    tracemalloc.stop()
    return usado


print(custo(Enxuta) < custo(Comum))
print(hasattr(Enxuta(1), "__dict__"))
```

```output
True
False
```

```notes
10 = "Posições fixas."
16 = "Mede o grupo todo."
25 = "Sem dicionário."
```

## armadilha_total_de_memoria.py

{{quiz:c3-trap-1}}

## incidente_milhoes_de_pontos.log

{{quiz:c3-incident-1}}

# Achar o crescimento com tracemalloc

- `tracemalloc` atribui cada alocação à linha que a fez.
- Comparar instantâneos mostra o que cresceu.

## ideia.md

```md
# Achar o crescimento com tracemalloc
- `tracemalloc.start()` passa a registrar onde cada bloco de memória foi alocado.
- `take_snapshot()` tira uma foto. `depois.compare_to(antes, "lineno")` ordena as linhas pela diferença.
- Cada estatística traz a linha, quantos blocos a mais (`count_diff`) e quantos bytes a mais (`size_diff`).
- A comparação mostra crescimento, não culpa: um cache legítimo também cresce. Leia a linha.
- Rastrear custa memória e tempo. Ligue para investigar, não o deixe sempre ligado sem motivo.
- Os números variam com a máquina e a versão. Compare instantâneos do mesmo processo.
- Veja a documentação do Python, "tracemalloc".
```

```notes
3 = "Ordena pela diferença."
4 = "Blocos e bytes."
```

## onde_cresce.py

```python
import tracemalloc

historico = []


def registrar():
    historico.append(bytes(1000))


tracemalloc.start()
antes = tracemalloc.take_snapshot()
for _ in range(200):
    registrar()
depois = tracemalloc.take_snapshot()
topo = depois.compare_to(antes, "lineno")[0]
print("linha", topo.traceback[0].lineno)
print("blocos a mais", topo.count_diff >= 200)
```

```output
linha 7
blocos a mais True
```

```notes
3 = "Lista no módulo: nunca esvazia."
15 = "A maior diferença vem primeiro."
16 = "Aponta a linha do `append`."
```

## incidente_memoria_sobe.log

{{quiz:c4-incident-1}}

# Mais fundo: objetos imortais

- Alguns objetos nunca são liberados (PEP 683).
- A versão sem GIL conta referências de outro jeito.

## ideia.md

```md
# Mais fundo: objetos imortais
- `None`, `True`, `False` e outros objetos embutidos são imortais: o contador deles fica num valor fixo e não sobe nem desce (PEP 683).
- `sys.getrefcount(None)` devolve um número enorme, que não diz quantos usam o objeto.
- Isso evita escrever na memória desses objetos a cada uso, o que ajuda cópias compartilhadas entre processos e o Python sem GIL.
- Na versão free-threaded (PEP 703), a contagem usa outras técnicas, como a contagem enviesada para a thread dona.
- Por isso, nunca escreva lógica que dependa do valor exato da conta.
- `sys._is_immortal(x)` é um detalhe do CPython, bom só para aprender.
- Veja a PEP 683, "Immortal Objects", e a PEP 703.
```

```notes
3 = "Um número que não significa nada."
```

## imortais.py

```python
import sys

print(sys._is_immortal(None), sys._is_immortal([]))
print(sys.getrefcount(None) > 1_000_000)
print(sys._is_gil_enabled())
```

```output
True False
True
True
```

```notes
3 = "Uma lista nova é mortal."
5 = "A versão padrão tem GIL."
```
