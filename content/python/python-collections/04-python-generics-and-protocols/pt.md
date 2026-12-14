+++
title = "Genéricos e protocolos"
npc = "Mestra Soraia Tomada"
hello = [
  "Bem-vindo à oficina de tomadas. Aqui cada plugue encaixa pelos pinos, não pelo nome na caixa, e sou eu quem testa o encaixe.",
  "Hoje você aprende a pedir só o que uma função precisa, a descrevê-lo com um protocolo e a deixar uma função servir a muitos tipos sem perder a conta de qual é qual.",
]
after = "Bom encaixe. Peça o mínimo que você usa, descreva com um protocolo pequeno e deixe o parâmetro de tipo carregar o tipo até o fim."

[techniques.abstract-types-for-parameters]
name = "Tipos abstratos nos parâmetros"
desc = "Tipe um parâmetro com o mínimo que o corpo usa: `Iterable` para percorrer, `Sequence` para indexar, `Mapping` para buscar por chave. Assim lista, tupla ou gerador servem, e um `set` só é recusado onde a ordem importa."

[techniques.protocol-for-what-you-need]
name = "Um `Protocol` para o que você precisa"
desc = "Quando uma função chama um ou dois métodos de objetos que não são seus, descreva-os com um `Protocol` pequeno. Qualquer classe com esses métodos serve, e o mypy aponta o plugin que não tem um deles antes de o código rodar."

[techniques.generic-keeps-the-type]
name = "Genéricos guardam o tipo"
desc = "Escreva `def primeiro[T](itens: Sequence[T]) -> T` em vez de devolver `Any` ou `object`. Quem chama recebe o tipo do elemento de volta, e uma `Sequence` só de leitura aceita uma lista de subclasses onde uma `list` invariante não aceita."
+++

# Duck typing e tipos abstratos nos parâmetros

- O Python pergunta o que um objeto sabe fazer, não como ele se chama.
- `Iterable`, `Sequence` e `Mapping`, de `collections.abc`, dizem o que um parâmetro precisa.
- Uma dica `list` estreita recusa quem teria funcionado.

## ideia.md

```md
# Duck typing e tipos abstratos nos parâmetros
- Duck typing: se um objeto tem os métodos que a função chama, a função funciona com ele, seja qual for a sua classe.
- `collections.abc` dá nome a habilidades comuns: `Iterable` (pode ser percorrido), `Sequence` (também tem tamanho e posições) e `Mapping` (lido por chave).
- Use-os nos parâmetros. `Iterable[int]` aceita uma lista, uma tupla, um `range`, um gerador e uma classe sua com `__iter__`.
- Peça o mínimo que o corpo usa: para percorrer, `Iterable`; para indexar, `Sequence`. Uma dica `list` recusa uma tupla sem motivo.
- Um `set` é `Iterable`, mas não `Sequence`: não tem posições. O mypy distingue os dois antes de o código rodar.
- Aceite tipos abstratos e devolva concretos, como `list[int]`.
- Uma `str` também é um `Iterable[str]`, um caractere por vez, então um texto solto passa onde se queria uma lista de nomes.
- Veja a documentação do Python, "collections.abc".
```

```notes
4 = "Qualquer um serve, sem nenhuma classe base em comum."
5 = "A dica é uma promessa sobre o que o corpo realmente usa."
8 = "O mypy aceita esta chamada. Se um texto não pode passar, confira você mesmo."
```

## patos.py

```python
from collections.abc import Iterable, Iterator


class Caixote:
    def __init__(self, pesos: list[int]) -> None:
        self.pesos = pesos

    def __iter__(self) -> Iterator[int]:
        return iter(self.pesos)


def somar(pesos: Iterable[int]) -> int:
    return sum(pesos)


print(somar([4, 6]))
print(somar((5, 5, 5)))
print(somar(range(5)))
print(somar(p * 2 for p in [1, 2, 3]))
print(somar(Caixote([7, 8])))
```

```output
10
15
10
12
15
```

```notes
8 = "Sem classe base: ter `__iter__` basta para ser iterável."
12 = "Pede só o que o corpo faz: percorrer."
19 = "Um gerador não tem tamanho nem posições, e mesmo assim serve."
```

## tipos_param.py

```python
from collections.abc import Iterable, Mapping, Sequence


def ultima_palavra(palavras: Sequence[str]) -> str:
    return palavras[-1]


def contar_palavras(palavras: Iterable[str]) -> int:
    return sum(1 for _ in palavras)


def preco_de(precos: Mapping[str, int], nome: str) -> int:
    return precos[nome]


print(ultima_palavra(["a", "b"]))
print(ultima_palavra({"a", "b"}))
print(contar_palavras({"a", "b"}))
print(preco_de({"arco": 9}, "arco"))
```

```output
tipos_param.py:17: error: Argument 1 to "ultima_palavra" has incompatible type "set[str]"; expected "Sequence[str]"  [arg-type]
Found 1 error in 1 file (checked 1 source file)
```

```notes
5 = "Uma `Sequence` promete posições, então o índice `-1` é seguro."
9 = "Só percorre: `Iterable` basta, então um `set` passa aqui."
17 = "Um `set` não tem posições, e o mypy o recusa aqui."
```

## incidente_texto.log

{{quiz:c1-incident-1}}

# ABCs e protocolos

- Uma classe base abstrata faz as subclasses prometerem métodos.
- Um `Protocol` descreve um formato: qualquer classe com esses métodos serve.
- O mypy confere o encaixe antes de o código rodar.

## ideia.md

```md
# ABCs e protocolos
- Uma ABC herda de `abc.ABC` e marca métodos com `@abstractmethod`. Uma subclasse precisa escrevê-los todos.
- O Python impõe isso na hora de criar o objeto: uma subclasse que deixou um método de fora levanta `TypeError` ao ser instanciada.
- Um `Protocol` (PEP 544) lista métodos, e qualquer classe que os tenha serve. A classe não herda dele nem o cita.
- O mypy confere um protocolo e o Python não: um objeto errado roda até o método que falta ser chamado.
- Escolha uma ABC para classes suas, com base obrigatória ou código compartilhado.
- Escolha um `Protocol` para o que uma função precisa de objetos que não são seus, como plugins.
- Veja a documentação do mypy, "Protocols and structural subtyping".
```

```notes
3 = "A instanciação é o momento da conferência."
4 = "Tipagem estrutural: o formato decide, não a árvore de família."
5 = "Sem o mypy no CI, uma lacuna só aparece na execução."
```

## abc_engenhoca.py

```python
from abc import ABC, abstractmethod


class Engenhoca(ABC):
    @abstractmethod
    def rodar(self) -> str: ...


class Lampada(Engenhoca):
    def rodar(self) -> str:
        return "brilha"


class Defeito(Engenhoca):
    pass


print(Lampada().rodar())
print(Defeito().rodar())
```

```output
brilha
Traceback (most recent call last):
  File "abc_engenhoca.py", line 19, in <module>
    print(Defeito().rodar())
          ~~~~~~~^^
TypeError: Can't instantiate abstract class Defeito without an implementation for abstract method 'rodar'
```

```notes
5 = "As subclasses precisam sobrescrever isto."
15 = "`Defeito` vale até alguém construir uma."
19 = "O erro vem ao construir, antes de `rodar`."
```

## protocolo_encaixe.py

```python
from typing import Protocol


class Aceso(Protocol):
    def acender(self) -> str: ...


class Tocha:
    def acender(self) -> str:
        return "a tocha arde"


class Pedra:
    def pesar(self) -> int:
        return 3


def mostrar(item: Aceso) -> str:
    return item.acender()


print(mostrar(Tocha()))
print(mostrar(Pedra()))
```

```output
protocolo_encaixe.py:23: error: Argument 1 to "mostrar" has incompatible type "Pedra"; expected "Aceso"  [arg-type]
Found 1 error in 1 file (checked 1 source file)
```

```notes
4 = "O protocolo cita um método."
8 = "`Tocha` nunca menciona `Aceso`, e serve."
23 = "`Pedra` não tem `acender`, então o mypy a recusa."
```

## incidente_plugin.log

{{quiz:c2-incident-1}}

# Genéricos com a sintaxe da PEP 695

- Um parâmetro de tipo deixa uma função ou classe servir a muitos tipos.
- Ele ainda guarda qual tipo cada chamada usou.
- O Python 3.12 trouxe a forma curta: `def primeiro[T]`, `class Caixa[T]` e `type`.

## ideia.md

```md
# Genéricos com a sintaxe da PEP 695
- `def primeiro[T](itens: Sequence[T]) -> T` diz que o resultado tem o tipo do elemento de tudo o que entra. O mypy infere `T` a cada chamada.
- Sem `T`, você escreveria `-> object` ou `Any`, e quem chama perde o tipo.
- Uma classe também recebe parâmetros: `class Caixa[T]`, usada como `Caixa[int]`. Seus métodos podem citar `T`.
- Um limite, como em `[S: Sized]`, restringe `S`: o corpo pode chamar `len`, e um tipo que fura o limite é erro na chamada.
- `type Par[A] = tuple[A, A]` dá nome a um tipo uma vez. Essas formas vêm da PEP 695 (Python 3.12); código antigo escreve `TypeVar` e `Generic`.
- No Rust do Lambdaria, o mestre `rust-generics-traits` (`content/rust/traits-collections/02-rust-generics-traits`) limita um tipo com uma trait, e `encode<T: Serialize>` em `crates/shared/src/protocol.rs` aceita qualquer mensagem serializável. Um tipo Rust entra numa trait com um `impl` explícito; um `Protocol` do Python serve só pelo formato.
- Veja a PEP 695, "Type Parameter Syntax", e a documentação do Python, "typing".
```

```notes
2 = "Um nome, `T`, liga a entrada à saída."
5 = "O limite deixa o corpo chamar `len`. Um tipo fora dele é erro."
6 = "Aliases com `type` também recebem parâmetros."
7 = "Uma comparação com o código Rust citado aqui, não com código Python."
```

## primeiro_item.py

```python
from collections.abc import Sequence


def primeiro[T](itens: Sequence[T]) -> T:
    return itens[0]


class Caixa[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    def pegar(self) -> T:
        return self.item


type Par[A] = tuple[A, A]


def inverter[A](par: Par[A]) -> Par[A]:
    return (par[1], par[0])


print(primeiro(["x", "y"]))
print(primeiro([3, 4]))
print(Caixa("gema").pegar())
print(inverter((1, 2)))
```

```output
x
3
gema
(2, 1)
```

```notes
4 = "`T` é declarado entre colchetes, depois do nome."
8 = "Uma classe genérica: `Caixa[int]` e `Caixa[str]` são tipos diferentes para o mypy."
```

## limites.py

```python
from collections.abc import Sequence, Sized
from typing import reveal_type


def primeiro[T](itens: Sequence[T]) -> T:
    return itens[0]


def maior[S: Sized](a: S, b: S) -> S:
    return a if len(a) >= len(b) else b


reveal_type(primeiro(["x", "y"]))
reveal_type(maior([1], [2, 3]))
print(maior(4, 5))
```

```output
limites.py:13: note: Revealed type is "str"
limites.py:14: note: Revealed type is "list[int]"
limites.py:15: error: Value of type variable "S" of "maior" cannot be "int"  [type-var]
Found 1 error in 1 file (checked 1 source file)
```

```notes
13 = "`T` virou `str`: quem chama guarda o tipo."
15 = "Um `int` não tem tamanho, então fura o limite."
```

## incidente_retorno.log

{{quiz:c3-incident-1}}

# Variância

- `list[Cao]` não é um `list[Animal]`, mesmo que `Cao` seja um `Animal`.
- Uma `Sequence[Cao]` só de leitura é uma `Sequence[Animal]`.
- O mypy aponta a diferença, e a mensagem diz o conserto.

## ideia.md

```md
# Variância
- `Cao` é subclasse de `Animal`, mas um `list[Cao]` não é um `list[Animal]`. A `list` é invariante.
- Uma função que segura um `list[Animal]` pode anexar um `Gato`, e a lista de cães de quem chamou passaria a ter um gato.
- Uma `Sequence[Cao]` pode valer como `Sequence[Animal]`, porque não oferece como adicionar. Ela é covariante, como `tuple`, `frozenset` e os valores de um `Mapping`.
- Um parâmetro que você só lê deve ser `Sequence` ou `Iterable`. Um parâmetro que você muda precisa casar exatamente: `list[Animal]`.
- Uma classe PEP 695 tem a variância inferida: uma `Prateleira[T]` que só entrega itens é covariante, e uma `Vaga[T]` com atributo atribuível é invariante.
- A mensagem do mypy sugere `Sequence`.
- Veja a documentação do mypy, "Generics".
```

```notes
3 = "O risco é uma escrita pelo tipo mais amplo."
6 = "Sem anotação: o mypy lê como `T` é usado."
```

## invariancia.py

```python
from collections.abc import Sequence


class Animal: ...


class Cao(Animal): ...


def contar_lista(bichos: list[Animal]) -> int:
    return len(bichos)


def contar_seq(bichos: Sequence[Animal]) -> int:
    return len(bichos)


caes: list[Cao] = [Cao(), Cao()]
print(contar_lista(caes))
print(contar_seq(caes))
```

```output
invariancia.py:19: error: Argument 1 to "contar_lista" has incompatible type "list[Cao]"; expected "list[Animal]"  [arg-type]
invariancia.py:19: note: "list" is invariant -- see https://mypy.readthedocs.io/en/stable/common_issues.html#variance
invariancia.py:19: note: Consider using "Sequence" instead, which is covariant
Found 1 error in 1 file (checked 1 source file)
```

```notes
10 = "Um parâmetro `list[Animal]` permite escrever."
14 = "Um parâmetro `Sequence[Animal]` só lê."
19 = "Recusado: a função poderia anexar algo que não é `Cao`."
20 = "Aceito, e esta linha não tem erro."
```

## inferida.py

```python
class Animal: ...


class Cao(Animal): ...


class Prateleira[T]:
    def __init__(self, item: T) -> None:
        self._item = item

    def espiar(self) -> T:
        return self._item


class Vaga[T]:
    def __init__(self, item: T) -> None:
        self.item = item


def olhar(prateleira: Prateleira[Animal]) -> Animal:
    return prateleira.espiar()


def trocar(vaga: Vaga[Animal]) -> None:
    vaga.item = Animal()


prateleira_de_caes = Prateleira(Cao())
vaga_de_caes = Vaga(Cao())
olhar(prateleira_de_caes)
trocar(vaga_de_caes)
```

```output
inferida.py:31: error: Argument 1 to "trocar" has incompatible type "Vaga[Cao]"; expected "Vaga[Animal]"  [arg-type]
Found 1 error in 1 file (checked 1 source file)
```

```notes
11 = "`Prateleira` só devolve `T`: covariante."
17 = "`Vaga` guarda `T` num atributo público: invariante."
30 = "Aceito: uma prateleira de cães é uma prateleira de animais."
31 = "Recusado: `trocar` poderia guardar um `Animal` qualquer."
```

## armadilha_lista_variancia.py

{{quiz:c4-trap-1}}

# Extra: runtime_checkable e genéricos apagados

- `@runtime_checkable` deixa o `isinstance` testar um protocolo, só pelos nomes.
- Os argumentos genéricos não são conferidos na execução.

## ideia.md

```md
# Extra: runtime_checkable e genéricos apagados
- `@runtime_checkable` num protocolo faz `isinstance(x, Fechavel)` funcionar. Sem ele, o `isinstance` levanta `TypeError`.
- A conferência só pergunta se existe um atributo com o nome de cada método. Ignora parâmetros, tipos de retorno e se o atributo é chamável.
- Então um `fechar` com a assinatura errada, ou `fechar = 5`, passa. Use como guarda rápida e deixe o encaixe de verdade para o mypy.
- Os genéricos são apagados na execução: `Caixa[int]("texto")` roda, porque a dica é para o mypy.
- `isinstance(x, list[int])` levanta `TypeError`: teste contra `list` e confira os itens você mesmo.
- Veja a documentação do Python, "typing" (`runtime_checkable`).
```

```notes
4 = "Até um número simples no lugar do método conta."
6 = "Só a classe pura pode ser testada."
```

## verificavel.py

```python
from typing import Protocol, runtime_checkable


@runtime_checkable
class Fechavel(Protocol):
    def fechar(self) -> None: ...


class Porta:
    def fechar(self) -> None:
        print("porta fechada")


class Estranha:
    def fechar(self, forca: bool, atraso: int) -> str:
        return "?"


class Emperrada:
    fechar = 5


print(isinstance(Porta(), Fechavel))
print(isinstance(Estranha(), Fechavel))
print(isinstance(Emperrada(), Fechavel))
print(isinstance(object(), Fechavel))
```

```output
True
True
True
False
```

```notes
4 = "Sem este decorador, os `isinstance` levantam `TypeError`."
15 = "Parâmetros e retorno errados: ainda `True`."
20 = "`fechar` é um número aqui: ainda `True`."
```

## apagado.py

```python
class Caixa[T]:
    def __init__(self, item: T) -> None:
        self.item = item


caixa = Caixa[int]("nao e um numero")
print(caixa.item)
try:
    isinstance([1], list[int])
except TypeError as erro:
    print("TypeError:", erro)
```

```output
nao e um numero
TypeError: isinstance() argument 2 cannot be a parameterized generic
```

```notes
6 = "O `int` é descartado na execução: sem conferência, sem erro."
9 = "Um genérico parametrizado não pode ser testado."
```

## incidente_verificavel.log

{{quiz:c5-incident-1}}
