+++
title = "Classes e métodos especiais"
npc = "Mestra Teodora Molde"
hello = [
  "Entre e cuidado com as prateleiras. Tudo na minha oficina foi fundido num molde, e o molde é uma classe.",
  "Hoje a gente aprende o que a classe guarda para todos, o que cada objeto guarda para si e como ensinar o Python a mostrar, comparar e proteger os seus objetos.",
]
after = "Bem fundido. Guarde dados compartilhados na classe de propósito, defina igualdade e hash juntos e deixe uma property proteger o que precisa ser sempre verdade."

[techniques.class-attributes-are-shared]
name = "Atributos de classe são compartilhados"
desc = "Um nome no corpo da classe é um único objeto para todas as instâncias. Ponha constantes ali, nunca uma lista ou um dict que as instâncias vão alterar. Construa o estado mutável no `__init__`."

[techniques.eq-and-hash-together]
name = "`__eq__` e `__hash__` juntos"
desc = "Definir `__eq__` põe `__hash__` em `None`. Se os objetos vão para um set ou são chaves de dict, defina `__hash__` também, a partir dos mesmos dados que o `__eq__` compara."

[techniques.property-keeps-the-invariant]
name = "`@property` guarda a invariante"
desc = "Guarde o valor sob um nome privado e exponha-o por uma property cujo setter confere a regra. Toda atribuição, até a do `__init__`, passa pela conferência."
+++

# Classes e atributos

- `class` define um tipo, e chamá-la constrói uma instância.
- `__init__` define o que cada instância possui.
- Um nome no corpo da classe é compartilhado por todas as instâncias.

## ideia.md

```md
# Classes e atributos
- `class Nome:` define um tipo novo. Chamar `Nome(...)` constrói um objeto, uma instância dele.
- `__init__` roda em toda instância nova. `self` é essa instância, e `self.vida = 30` guarda um atributo de instância.
- Um nome escrito no corpo da classe é um atributo de classe: um valor só para todas as instâncias.
- Ler `obj.x` procura primeiro na instância, depois na classe.
- Atribuir `obj.x = 1` sempre escreve na instância. Isso esconde o valor da classe só para aquele objeto.
- Um atributo de classe mutável, como uma lista, é um objeto só para todas as instâncias: uma mudança feita por uma delas aparece em todas.
- `vars(obj)` mostra os atributos que a instância possui.
- Veja a documentação do Python, "Classes", no tutorial.
```

```notes
3 = "Quem chama `__init__` não é você: construir o objeto é que o chama."
4 = "Atributos de classe servem para constantes. O estado que muda pertence à instância."
6 = "A instância ganha o seu próprio nome. A classe mantém o dela."
7 = "É por isso que uma lista no nível da classe vaza entre objetos."
```

## heroi.py

```python
class Heroi:
    reino = "Lambdaria"

    def __init__(self, nome, vida):
        self.nome = nome
        self.vida = vida

    def golpe(self, dano):
        self.vida -= dano


ada = Heroi("Ada", 30)
bo = Heroi("Bo", 25)
ada.golpe(8)
print(ada.nome, ada.vida)
print(bo.nome, bo.vida)
print(ada.reino, bo.reino, Heroi.reino)
print(type(ada).__name__)
```

```output
Ada 22
Bo 25
Lambdaria Lambdaria Lambdaria
Heroi
```

```notes
2 = "Escrito no corpo da classe, `reino` é um valor só para todos os heróis."
5 = "`self.nome` é guardado na instância nova."
9 = "Só a `ada` perde vida: o `bo` tem a sua própria `vida`."
17 = "Pela instância ou pela classe, o mesmo valor compartilhado."
```

## sombra.py

```python
class Heroi:
    reino = "Lambdaria"
    contagem = 0

    def __init__(self, nome):
        self.nome = nome
        Heroi.contagem += 1


ada = Heroi("Ada")
bo = Heroi("Bo")
bo.reino = "Exilio"
print(ada.reino, bo.reino, Heroi.reino)
print("reino" in vars(ada), "reino" in vars(bo))
print(Heroi.contagem, ada.contagem)
```

```output
Lambdaria Exilio Lambdaria
False True
2 2
```

```notes
7 = "Escrito pelo nome da classe, isto muda o contador compartilhado."
12 = "Atribuir pelo `bo` cria um atributo de instância que esconde o da classe."
14 = "Só o `bo` possui um `reino`."
```

## armadilha_atributo.py

{{quiz:c1-trap-1}}

## incidente_construtor.log

{{quiz:c1-incident-1}}

# Mostrar, comparar e calcular o hash

- `__repr__` é para quem programa, `__str__` é para o jogador.
- `__eq__` define `==` e remove o `__hash__`.
- `total_ordering` completa as comparações.

## ideia.md

```md
# Mostrar, comparar e calcular o hash
- `__repr__` é para quem programa e para logs. Faça-o identificar o objeto. `repr(x)` o chama, e uma lista mostra os seus itens com ele.
- `__str__` é para o jogador. `print(x)` e `str(x)` o usam, e usam o `__repr__` quando falta o `__str__`.
- `__eq__` define `==`. Devolva `NotImplemented` para um tipo que você não conhece.
- Definir `__eq__` põe `__hash__` em `None`: a classe fica não hasheável, então não entra num set nem serve de chave de dict.
- Objetos iguais precisam ter hashes iguais. Defina os dois, a partir dos mesmos dados.
- `functools.total_ordering` monta `<=`, `>` e `>=` a partir do `__eq__` e de um entre `<`, `<=`, `>`, `>=`.
- Compare: o Rust do Lambdaria deriva `Debug`, `PartialEq`, `Eq` e `Hash` nos tipos de id de `crates/shared/src/content.rs`, e escreve o `Display` à mão.
- Veja a documentação do Python, "Data model", special method names.
```

```notes
5 = "Um set acha objetos primeiro pelo hash, então precisa de um."
6 = "Iguais com hashes diferentes ficariam em dois baldes do mesmo set."
```

## mostrar.py

```python
class Item:
    def __init__(self, nome, peso):
        self.nome = nome
        self.peso = peso

    def __repr__(self):
        return f"Item({self.nome!r}, {self.peso})"

    def __str__(self):
        return f"{self.nome} ({self.peso} kg)"


corda = Item("corda", 2)
print(corda)
print(repr(corda))
print([corda])
print(f"{corda!r}")
```

```output
corda (2 kg)
Item('corda', 2)
[Item('corda', 2)]
Item('corda', 2)
```

```notes
7 = "O `repr` parece a chamada que constrói o objeto. `!r` coloca o nome entre aspas."
16 = "Uma lista mostra os itens com `repr`, e o `!r` numa f-string também."
```

## igual_hash.py

```python
from functools import total_ordering


@total_ordering
class Posto:
    def __init__(self, nivel):
        self.nivel = nivel

    def __eq__(self, outro):
        if not isinstance(outro, Posto):
            return NotImplemented
        return self.nivel == outro.nivel

    def __lt__(self, outro):
        if not isinstance(outro, Posto):
            return NotImplemented
        return self.nivel < outro.nivel

    def __hash__(self):
        return hash(self.nivel)


class Solto:
    def __eq__(self, outro):
        return True


a, b, c = Posto(3), Posto(3), Posto(5)
print(a == b, a is b)
print(a <= c, c > a, a >= b)
print(len({a, b, c}))
print(Solto.__hash__)
```

```output
True False
True True True
2
None
```

```notes
14 = "Só o `<` foi escrito. O `total_ordering` deriva o resto."
32 = "Definir só o `__eq__` deixou o `__hash__` em `None`."
```

## incidente_hash.log

{{quiz:c2-incident-1}}

## incidente_repr.log

{{quiz:c2-incident-2}}

# property e nomes privados

- `@property` faz um método ser lido como atributo.
- Um setter pode recusar um valor ruim.
- `_nome` é convenção, `__nome` é renomeado.

## ideia.md

```md
# property e nomes privados
- `@property` transforma um método num atributo que se lê sem parênteses: `w.ouro`.
- `@nome.setter` roda código em `w.ouro = valor`, então a classe pode recusar um valor ruim.
- Use para guardar uma invariante, uma regra que precisa valer sempre, como "o ouro nunca é negativo".
- Guarde o valor real sob um nome privado, como `_ouro`, e deixe a property protegê-lo.
- `self.ouro = ouro` no `__init__` também passa pelo setter, então o primeiro valor é conferido.
- Sem setter a property é só de leitura: atribuir a ela levanta `AttributeError`.
- `_nome` é convenção: "interno, por favor não mexa". O Python não obriga.
- `__nome`, com dois sublinhados no começo, é guardado como `_Classe__nome`. Isso evita choques com subclasses. Não é segurança.
- `raise ValueError("...")` interrompe a chamada com esse erro, e quem chamou vê um traceback.
- Veja a documentação do Python, "Classes" (variáveis privadas), e "Built-in Functions", `property`.
```

```notes
3 = "O setter roda em toda atribuição a esse nome."
4 = "Confira a regra num lugar só, e nenhum chamador consegue pulá-la."
6 = "Até o primeiro valor passa pela mesma porta."
7 = "Uma property sem setter protege o valor contra atribuição."
9 = "A renomeação evita acidentes, não é uma tranca."
```

## carteira.py

```python
class Carteira:
    def __init__(self, ouro):
        self.ouro = ouro

    @property
    def ouro(self):
        return self._ouro

    @ouro.setter
    def ouro(self, valor):
        if valor < 0:
            raise ValueError("ouro nao pode ser negativo")
        self._ouro = valor


w = Carteira(10)
w.ouro += 5
print(w.ouro)
w.ouro = -1
```

```output
15
Traceback (most recent call last):
  File "carteira.py", line 19, in <module>
    w.ouro = -1
    ^^^^^^
  File "carteira.py", line 12, in ouro
    raise ValueError("ouro nao pode ser negativo")
ValueError: ouro nao pode ser negativo
```

```notes
3 = "Até o primeiro valor passa pelo setter."
6 = "O getter: `w.ouro` é uma chamada, sem parênteses."
12 = "A regra mora num lugar só."
17 = "`+=` lê pelo getter e escreve pelo setter."
19 = "O setter recusa o valor e o programa para aqui."
```

## cofre.py

```python
class Cofre:
    def __init__(self):
        self._aberto = True
        self.__codigo = 1234


v = Cofre()
print(v._aberto)
print(sorted(vars(v)))
print(v._Cofre__codigo)
print(v.__codigo)
```

```output
True
['_Cofre__codigo', '_aberto']
1234
Traceback (most recent call last):
  File "cofre.py", line 11, in <module>
    print(v.__codigo)
          ^^^^^^^^^^
AttributeError: 'Cofre' object has no attribute '__codigo'
```

```notes
3 = "Um sublinhado: uma dica para quem lê, nada além disso."
4 = "Dentro do corpo da classe, `__codigo` é guardado como `_Cofre__codigo`."
9 = "Os nomes guardados mostram a renomeação."
11 = "Fora da classe o nome não é renomeado, então não é encontrado."
```

## armadilha_propriedade.py

{{quiz:c3-trap-1}}

# Herança, super e fábricas

- Uma subclasse reaproveita e troca os métodos do pai.
- `super()` segue a MRO.
- `@classmethod` constrói objetos, `@staticmethod` é uma função comum.

## ideia.md

```md
# Herança, super e fábricas
- `class Mago(Unidade):` faz de `Mago` uma subclasse: ela recebe os métodos e atributos de `Unidade` e pode trocá-los.
- O `__init__` de uma subclasse precisa chamar `super().__init__(...)` para rodar a preparação do pai. Esqueça e os atributos do pai nunca existem.
- `super()` acha a próxima classe na MRO, a ordem de resolução de métodos: a lista de classes que o Python percorre, em ordem. `Mago.__mro__` a mostra.
- Com `class D(B, C)`, a MRO tenta `B` antes de `C`, e o pai que eles dividem vem depois dos dois.
- `@classmethod` recebe a classe como `cls`. Uma fábrica como `cls("pequena", 10)` constrói a subclasse pela qual foi chamada.
- `@staticmethod` não recebe nada extra: uma função comum posta na classe por organização.
- `isinstance(obj, Unidade)` é verdadeiro também para instâncias de subclasses.
- Veja a documentação do Python, "Classes" (herança), e "Built-in Functions", `classmethod`.
```

```notes
3 = "Faltar o `super().__init__` é um motivo comum de `AttributeError`."
4 = "É uma lista, então sempre há uma resposta clara de onde um nome vem."
5 = "A ordem em que você escreve os pais decide quem vence."
6 = "Chamada numa subclasse, `cls` é essa subclasse."
```

## heranca.py

```python
class Unidade:
    def __init__(self, nome, vida):
        self.nome = nome
        self.vida = vida

    def descrever(self):
        return f"{self.nome} com {self.vida} de vida"


class Mago(Unidade):
    def __init__(self, nome, vida, mana):
        super().__init__(nome, vida)
        self.mana = mana

    def descrever(self):
        return super().descrever() + f" e {self.mana} de mana"


m = Mago("Ila", 20, 50)
print(m.descrever())
print(Mago.__mro__)
print(isinstance(m, Unidade))
```

```output
Ila com 20 de vida e 50 de mana
(<class '__main__.Mago'>, <class '__main__.Unidade'>, <class 'object'>)
True
```

```notes
12 = "O `__init__` do pai define `nome` e `vida`."
16 = "`super().descrever()` reaproveita o texto do pai e acrescenta."
21 = "Ordem de busca: `Mago`, depois `Unidade`, depois `object`."
```

## fabricas.py

```python
class Pocao:
    def __init__(self, nome, cura):
        self.nome = nome
        self.cura = cura

    @classmethod
    def pequena(cls):
        return cls("pequena", 10)

    @staticmethod
    def cura_valida(cura):
        return 0 < cura <= 100

    def __repr__(self):
        return f"{type(self).__name__}({self.nome!r}, {self.cura})"


class Elixir(Pocao):
    pass


print(Pocao.pequena())
print(Elixir.pequena())
print(Pocao.cura_valida(150))
```

```output
Pocao('pequena', 10)
Elixir('pequena', 10)
False
```

```notes
8 = "`cls` é a classe pela qual a chamada veio."
11 = "Sem `self` e sem `cls`: só uma função guardada na classe."
23 = "A fábrica devolveu um `Elixir`, não uma `Pocao`."
```

## incidente_super.log

{{quiz:c4-incident-1}}

# Extra: descritores

- Um descritor é um objeto com `__get__`, e talvez `__set__`.
- `property` e métodos são descritores.
- Um descritor pode proteger vários atributos.

## ideia.md

```md
# Extra: descritores
- Um descritor é um objeto guardado numa classe com um método `__get__`, e muitas vezes `__set__`.
- O Python os chama quando você lê ou atribui esse nome por uma instância: `caixa.tamanho = 3` roda o `__set__`.
- `property` é um descritor, e toda função numa classe também: o `__get__` dela monta um método ligado que lembra da instância.
- `__set_name__` diz ao descritor o nome que ele recebeu no corpo da classe.
- Um descritor com `__set__` vence os atributos próprios da instância.
- Uma classe de descritor pode proteger vários atributos: escreva a regra uma vez e reutilize.
- Veja a documentação do Python, "Descriptor Guide".
```

```notes
4 = "Esta é a engrenagem que o `@property` esconde."
7 = "Reutilizar vale mais do que copiar uma property para cada atributo."
```

## descritor.py

```python
class Positivo:
    def __set_name__(self, dono, nome):
        self.espaco = "_" + nome

    def __get__(self, obj, dono=None):
        if obj is None:
            return self
        return getattr(obj, self.espaco)

    def __set__(self, obj, valor):
        if valor <= 0:
            raise ValueError(f"{self.espaco[1:]} deve ser positivo")
        setattr(obj, self.espaco, valor)


class Caixote:
    peso = Positivo()
    volume = Positivo()

    def __init__(self, peso, volume):
        self.peso = peso
        self.volume = volume


c = Caixote(4, 9)
print(c.peso, c.volume)
print(type(Caixote.peso).__name__)
print(sorted(vars(c)))
c.volume = 0
```

```output
4 9
Positivo
['_peso', '_volume']
Traceback (most recent call last):
  File "descritor.py", line 29, in <module>
    c.volume = 0
    ^^^^^^^^
  File "descritor.py", line 12, in __set__
    raise ValueError(f"{self.espaco[1:]} deve ser positivo")
ValueError: volume deve ser positivo
```

```notes
3 = "`espaco` é o nome privado onde o valor realmente mora."
8 = "Ler `c.peso` roda este método."
10 = "`c.peso = 4` roda o método acima, não uma atribuição comum."
17 = "Um descritor por atributo, criado no corpo da classe."
28 = "Os valores ficam em `_peso` e `_volume`."
```

## porta.py

```python
class Porta:
    def abrir(self):
        return "rangido"


d = Porta()
ligado = d.abrir
print(ligado())
print(Porta.abrir(d))
print(ligado.__self__ is d)
print(type(Porta.__dict__["abrir"]).__name__)
print(hasattr(Porta.abrir, "__get__"))
```

```output
rangido
rangido
True
function
True
```

```notes
7 = "O `__get__` de uma função monta um método ligado."
10 = "O método ligado guarda `d` como `__self__`."
12 = "Uma função comum tem `__get__`: é assim que o `self` é preenchido."
```
