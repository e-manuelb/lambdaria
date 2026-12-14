+++
title = "Dataclasses, enums e registros"
npc = "Mestre Quirino Registro"
hello = [
  "Bem-vindo ao cartório. Todo registro das minhas estantes tem uma forma, e eu não arquivo registro que não tenha nenhuma.",
  "Hoje a gente aprende a deixar o Python escrever os métodos chatos, a congelar um registro, a nomear um conjunto fechado de escolhas e a escolher o recipiente certo para um pacote de dados.",
]
after = "Bem arquivado. Dê a cada campo mutável a sua própria fábrica, congele os registros que representam um valor e nomeie toda escolha fechada com um enum."

[techniques.default-factory-for-mutable-fields]
name = "`default_factory` para campos mutáveis"
desc = "Uma lista, um dict ou um set não pode ser o padrão de uma dataclass. Escreva `field(default_factory=list)` para que cada objeto novo construa o seu, em vez de todos dividirem um só."

[techniques.frozen-for-value-objects]
name = "`frozen` para objetos de valor"
desc = "Um registro que representa um valor, como uma versão ou uma posição, é declarado `frozen=True`. Ele não muda depois de construído, tem hash e pode ser chave de dict, e `replace` faz uma cópia alterada."

[techniques.enums-instead-of-magic-strings]
name = "Enums em vez de strings mágicas"
desc = "Nomeie um conjunto fechado de escolhas com um `Enum` ou `StrEnum`. Um erro de digitação no nome do membro falha na hora, enquanto um erro numa string crua é aceito e quebra algo mais tarde."
+++

# Dataclasses

- `@dataclass` escreve `__init__`, `__repr__` e `__eq__` a partir dos campos.
- Um padrão mutável precisa de `field(default_factory=...)`.
- Só nomes anotados são campos.

## ideia.md

```md
# Dataclasses
- `@dataclass` lê os nomes anotados no corpo da classe, os campos, e escreve `__init__`, `__repr__` e `__eq__` para você.
- Os campos viram os parâmetros do `__init__`, na ordem em que você os escreveu. Um campo com padrão precisa vir depois dos que não têm.
- `__repr__` mostra a classe e todos os campos. `__eq__` compara dois objetos da mesma classe, campo a campo.
- Um nome sem anotação não é um campo. Ele continua sendo um atributo de classe comum, compartilhado por todas as instâncias.
- Uma lista, um dict ou um set como padrão é recusado com `ValueError`, porque todos os objetos o dividiriam.
- `field(default_factory=list)` chama `list()` para cada objeto novo, e assim cada um ganha o seu.
- Compare: o Rust do Lambdaria gera o mesmo trio com `#[derive(Debug, Clone, PartialEq, Eq)]` em `crates/shared/src/protocol.rs`, como em `PlayerView` e `ErrorCode`.
- Veja a documentação do Python, "dataclasses", e a PEP 557, Data Classes.
```

```notes
3 = "A ordem dos campos é a ordem dos argumentos posicionais."
5 = "`etiquetas = []` sem anotação seria compartilhado, sem erro."
```

## missao.py

```python
from dataclasses import dataclass, field


@dataclass
class Missao:
    titulo: str
    recompensa: int = 10
    etiquetas: list[str] = field(default_factory=list)


a = Missao("Achar a chave")
b = Missao("Achar a chave")
a.etiquetas.append("facil")
print(a)
print(a == b)
print(b.etiquetas)
b.etiquetas.append("facil")
print(a == b)
```

```output
Missao(titulo='Achar a chave', recompensa=10, etiquetas=['facil'])
False
[]
True
```

```notes
4 = "O decorador lê os campos abaixo e escreve os métodos."
8 = "Uma lista nova para cada `Missao`."
14 = "O `__repr__` veio de graça."
15 = "As etiquetas diferem, então os objetos diferem: o `__eq__` compara todos os campos."
16 = "`b` ficou com a sua própria lista vazia."
```

## padrao_mutavel.py

```python
from dataclasses import dataclass


try:
    @dataclass
    class Mochila:
        itens: list[str] = []
except ValueError as erro:
    print(erro)
```

```output
mutable default <class 'list'> for field itens is not allowed: use default_factory
```

```notes
5 = "A conferência roda quando a classe é construída, antes de existir qualquer objeto."
```

## armadilha_campo.py

{{quiz:c1-trap-1}}

## incidente_ordem.log

{{quiz:c1-incident-1}}

# frozen, slots, order e replace

- `frozen=True` deixa o registro só de leitura, e com hash.
- `slots=True` e `order=True` economizam memória e permitem ordenar.
- `replace` constrói uma cópia alterada.

## ideia.md

```md
# frozen, slots, order e replace
- `@dataclass(frozen=True)` bloqueia a atribuição aos campos: ela levanta `FrozenInstanceError`. Use em um objeto de valor, que é igual a outro quando os dados são iguais.
- Com `eq=True` e `frozen=True`, a classe ganha um `__hash__` feito dos campos, então os objetos podem entrar em sets e ser chaves de dict.
- Com `eq=True` e sem `frozen`, o `__hash__` vira `None`: os objetos não têm hash.
- `slots=True` guarda os campos em posições fixas, em vez de um `__dict__` por objeto. Economiza memória e recusa nomes de atributo novos.
- `order=True` escreve `<`, `<=`, `>` e `>=`, comparando os campos em ordem, como tuplas.
- `dataclasses.replace(obj, campo=valor)` devolve um objeto novo com aquele campo trocado. O original continua como estava.
- `replace` copia os campos por referência: uma lista dentro dele é dividida entre o objeto antigo e o novo.
- Veja a documentação do Python, "dataclasses".
```

```notes
2 = "Use em uma versão, uma posição ou um preço: coisas definidas pelos seus dados."
4 = "A mesma regra do `__eq__` sozinho: hash e igualdade andam juntos."
8 = "Uma cópia rasa: copia as referências, não o que elas apontam."
```

## congelado.py

```python
from dataclasses import dataclass, replace


@dataclass(frozen=True, order=True, slots=True)
class Versao:
    maior: int
    menor: int = 0


v = Versao(1, 2)
w = replace(v, menor=3)
print(v, w)
print(v < w, v == Versao(1, 2))
print(len({v, Versao(1, 2), w}))
print(hasattr(v, "__dict__"))
v.maior = 2
```

```output
Versao(maior=1, menor=2) Versao(maior=1, menor=3)
True True
2
False
Traceback (most recent call last):
  File "congelado.py", line 16, in <module>
    v.maior = 2
    ^^^^^^^
  File "<string>", line 32, in __setattr__
dataclasses.FrozenInstanceError: cannot assign to field 'maior'
```

```notes
4 = "Três opções de uma vez: só leitura, ordenável e sem `__dict__` por objeto."
11 = "Uma `Versao` nova: `v` não foi tocada."
13 = "`<` compara `(maior, menor)` como um par."
14 = "Duas versões iguais contam uma só vez no set."
15 = "Com `slots`, não existe `__dict__`."
16 = "O objeto congelado recusa a atribuição."
```

## sem_hash.py

```python
from dataclasses import dataclass


@dataclass
class Celula:
    linha: int
    coluna: int


print(Celula(0, 0) == Celula(0, 0))
print(Celula.__hash__)
vistas = {Celula(0, 0)}
```

```output
True
None
Traceback (most recent call last):
  File "sem_hash.py", line 12, in <module>
    vistas = {Celula(0, 0)}
             ^^^^^^^^^^^^^^
TypeError: cannot use 'Celula' as a set element (unhashable type: 'Celula')
```

```notes
4 = "`eq=True` é o padrão, e sem `frozen` ele remove o hash."
11 = "`None`: esta classe não tem hash."
12 = "Um set precisa de hash, então o programa para aqui."
```

## incidente_hash.log

{{quiz:c2-incident-1}}

# Enum, StrEnum e match

- Um `Enum` nomeia um conjunto fechado de escolhas.
- Um membro de `StrEnum` também é uma string.
- `match` pode testar membros.

## ideia.md

```md
# Enum, StrEnum e match
- Um `Enum` é um conjunto fechado de constantes, como `Fase.ABERTA` e `Fase.FECHADA`. Cada uma é um membro, com `name` e `value`.
- `auto()` escolhe os valores para você, começando em 1.
- `Fase["ABERTA"]` busca um membro pelo nome, e `Fase(1)`, pelo valor. Um valor desconhecido levanta `ValueError`.
- Compare membros com `is`. Um laço sobre a classe os dá na ordem escrita.
- Um membro de `StrEnum` também é um `str`: `Nivel.DIFICIL == "dificil"`.
- Uma string crua, como `"dficil"`, é aceita em qualquer lugar e falha tarde. `Nivel("dficil")` falha ali mesmo.
- `case Fase.ABERTA:` num `match` compara com o membro. Um nome com ponto é um valor, não uma variável nova.
- Veja a documentação do Python, "enum".
```

```notes
4 = "Pelo nome, com colchetes; pelo valor, com parênteses."
7 = "O erro é pego onde o texto entra."
8 = "Sem o ponto, `case ABERTA:` casaria com qualquer coisa."
```

## estado.py

```python
from enum import Enum, StrEnum, auto


class Fase(Enum):
    ABERTA = auto()
    FECHADA = auto()


class Nivel(StrEnum):
    FACIL = "facil"
    DIFICIL = "dificil"


def descrever(fase: Fase) -> str:
    match fase:
        case Fase.ABERTA:
            return "portas abertas"
        case Fase.FECHADA:
            return "portas fechadas"


print(Fase.ABERTA, Fase.ABERTA.name, Fase.ABERTA.value)
print(repr(Fase(2)), Fase["ABERTA"] is Fase.ABERTA)
print(Nivel("dificil") == "dificil", Nivel.FACIL.upper())
print(descrever(Fase.FECHADA))
print([f.name for f in Fase])
```

```output
Fase.ABERTA ABERTA 1
<Fase.FECHADA: 2> True
True FACIL
portas fechadas
['ABERTA', 'FECHADA']
```

```notes
5 = "`auto()` dá a este membro o valor 1, e ao próximo o 2."
9 = "Um `StrEnum`: os membros são strings de verdade."
16 = "Um nome com ponto compara com o membro."
23 = "`Fase(2)` busca pelo valor e acha `FECHADA`."
```

## erro_texto.py

```python
from enum import StrEnum


class Nivel(StrEnum):
    FACIL = "facil"
    DIFICIL = "dificil"


cru = "dficil"
print(cru == "dificil")
try:
    Nivel(cru)
except ValueError as erro:
    print(erro)
```

```output
False
'dficil' is not a valid Nivel
```

```notes
10 = "Um erro numa string crua é só outra string."
12 = "O enum tem uma lista fechada, e o erro não está nela."
```

## incidente_estado.log

{{quiz:c3-incident-1}}

# Escolhendo um registro

- Uma dataclass, uma `NamedTuple`, um `TypedDict` e um dict são ferramentas diferentes.
- Uma tupla desempacota, um dict é aberto.
- Mudar a forma de um registro muda quem o chama.

## ideia.md

```md
# Escolhendo um registro
- Um registro é um pacote pequeno de dados com nome. O Python tem quatro formas comuns para ele.
- Uma `@dataclass` é uma classe normal: mutável, a menos que seja `frozen=True`, igual só à sua própria classe, e livre para ter métodos e padrões.
- Uma `NamedTuple` é uma tupla com nomes de campos. É imutável, desempacota como tupla (`x, y = p`) e é igual a uma tupla comum com os mesmos itens.
- Um `TypedDict` é um `dict` comum em tempo de execução. Suas chaves e tipos de valor existem só para um verificador de tipos, que vem mais adiante nesta ilha.
- Um `dict` comum serve para dados cujas chaves não se conhecem de antemão.
- Escolha por quem usa o registro. Quem desempacota quer uma forma de tupla. Dados lidos de JSON combinam com `TypedDict`. Métodos e validação pedem uma dataclass.
- Mudar a forma de um registro quebra quem o chama: desempacotar um dict dá as chaves, não os valores.
- Veja a documentação do Python, "typing" (`NamedTuple`, `TypedDict`) e "dataclasses".
```

```notes
3 = "Mais que dados: esta pode carregar métodos."
4 = "Uma tupla com nomes: `p.x` e `p[0]` são o mesmo item."
5 = "Nenhum tipo novo em tempo de execução: o verificador lê as anotações."
8 = "Uma mudança de forma pode passar em silêncio quando os tamanhos coincidem."
```

## registros.py

```python
from dataclasses import dataclass
from typing import NamedTuple, TypedDict


class Ponto(NamedTuple):
    x: int
    y: int


class Tiro(TypedDict):
    alvo: str
    forca: int


@dataclass
class Feitico:
    nome: str
    custo: int


p = Ponto(3, 4)
x, y = p
print(p, p.x, x + y)
print(p == (3, 4))
t: Tiro = {"alvo": "orco", "forca": 7}
print(t, type(t).__name__)
print(Feitico("fogo", 5))
print(Feitico("fogo", 5) == ("fogo", 5))
```

```output
Ponto(x=3, y=4) 3 7
True
{'alvo': 'orco', 'forca': 7} dict
Feitico(nome='fogo', custo=5)
False
```

```notes
5 = "Uma classe `NamedTuple`: uma tupla com nomes."
10 = "Uma classe `TypedDict`: a descrição de um dict."
22 = "A tupla desempacota em dois nomes."
24 = "Uma `NamedTuple` é igual a uma tupla comum com os mesmos itens."
26 = "Em tempo de execução `t` é só um `dict`."
28 = "Uma dataclass é igual só à sua própria classe."
```

## incidente_tupla.log

{{quiz:c4-incident-1}}

# Extra: quão congelado é o frozen

- `frozen` congela os nomes dos campos, não os objetos que eles guardam.
- `replace` faz uma cópia rasa.
- `frozendict` chega no Python 3.15.

## ideia.md

```md
# Extra: quão congelado é o frozen
- `frozen=True` congela a ligação de cada campo, não o objeto para o qual ele aponta. Uma lista dentro de uma dataclass congelada ainda pode mudar.
- Esse objeto também fica sem hash: o seu `__hash__` calcula o hash dos campos, e uma lista não tem hash.
- `replace` também é raso, então a cópia e o original dividem aquela lista.
- Para um campo que não pode mudar, use uma `tuple`, como em `membros: tuple[str, ...]`.
- Um `frozendict` é um mapeamento só de leitura, embutido desde o Python 3.15 (PEP 814). Não aceita atribuição de itens e tem hash quando as chaves e os valores têm.
- `fd | {"k": 1}` dá um `frozendict` novo. O original continua como estava.
- Veja a documentação do Python, "dataclasses", e a PEP 814, Add frozendict built-in type.
```

```notes
2 = "Um objeto congelado é tão estável quanto as coisas que ele guarda."
6 = "`frozendict` é um nome embutido: sem import."
7 = "Juntar constrói um mapeamento novo."
```

## esquadrao.py

```python
from dataclasses import dataclass, field, replace


@dataclass(frozen=True)
class Esquadrao:
    nome: str
    membros: list[str] = field(default_factory=list)


vermelho = Esquadrao("vermelho", ["ana"])
vermelho.membros.append("bo")
azul = replace(vermelho, nome="azul")
print(vermelho)
print(azul.membros is vermelho.membros)
hash(vermelho)
```

```output
Esquadrao(nome='vermelho', membros=['ana', 'bo'])
True
Traceback (most recent call last):
  File "esquadrao.py", line 15, in <module>
    hash(vermelho)
    ~~~~^^^^^^^^^^
  File "<string>", line 23, in __hash__
TypeError: unhashable type: 'list'
```

```notes
11 = "A lista muda por dentro do objeto congelado, sem erro nenhum."
12 = "Uma cópia rasa: o esquadrão novo divide a lista."
15 = "Calcular o hash do objeto calcula o hash da lista, e a lista não tem hash."
```

## dicionario_congelado.py

```python
precos = frozendict({"cha": 3, "cerveja": 5})
print(precos)
print(precos["cha"], precos == frozendict(cerveja=5, cha=3))
print(hash(precos) == hash(frozendict(cerveja=5, cha=3)))
mais = precos | {"rum": 9}
print(type(mais).__name__, len(mais), len(precos))
precos["cha"] = 4
```

```output
frozendict({'cha': 3, 'cerveja': 5})
3 True
True
frozendict 3 2
Traceback (most recent call last):
  File "dicionario_congelado.py", line 7, in <module>
    precos["cha"] = 4
    ~~~~~~^^^^^^^
TypeError: 'frozendict' object does not support item assignment
```

```notes
1 = "Sem import: `frozendict` é embutido a partir do Python 3.15."
4 = "Mapeamentos iguais têm hashes iguais, qualquer que seja a ordem das chaves."
5 = "Um `frozendict` novo com três itens. `precos` continua com dois."
7 = "Só leitura: a atribuição é recusada."
```

## armadilha_lista.py

{{quiz:c5-trap-1}}
