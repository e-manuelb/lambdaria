+++
title = "Closures e decoradores"
npc = "Tecelã Odete Fecho"
hello = [
  "Entre, e cuidado com a porta atrás de você. Na minha oficina uma função é algo que se segura na mão, se entrega a outro e se embrulha dentro de outra.",
  "Hoje a gente passa funções de um lado para o outro, fecha cada uma sobre o que ela precisa, decora sem perder o nome e põe um limite em todo cache.",
]
after = "Bem embrulhado. Amarre o valor do laço quando construir a função, ponha `functools.wraps` em todo embrulho e dê a todo cache um tamanho máximo."

[techniques.bind-loop-values-at-definition-time]
name = "Amarre o valor do laço na definição"
desc = "Uma função criada num laço lê a variável do laço quando roda, então todas veem o último valor. Amarre o valor quando construir a função, com um argumento padrão como `lambda n=n: ...` ou uma função auxiliar que o receba."

[techniques.wraps-in-every-decorator]
name = "`functools.wraps` em todo decorador"
desc = "Um embrulho sem `@functools.wraps(func)` esconde o nome e a docstring do original, e então logs e tracebacks só dizem `embrulho`. Ponha `wraps` na função interna de todo decorador."

[techniques.bound-on-every-cache]
name = "Um limite em todo cache"
desc = "`functools.cache` nunca joga nada fora, então um cache indexado por entrada do usuário cresce até o processo morrer. Use `lru_cache(maxsize=...)` para que as entradas antigas saiam."
+++

# Funções são valores

- Uma função é um objeto: guarde, passe, devolva.
- `lambda` é uma função de uma expressão, boa como `key`.
- Uma compreensão costuma ser melhor que `map` e `filter`.

## ideia.md

```md
# Funções são valores
- Uma função é um objeto como outro qualquer. Você pode guardá-la numa variável, pôr numa lista ou num dict, passar como argumento e devolver de outra função.
- `lambda x: x + 1` constrói uma função pequena a partir de uma expressão. Não tem nome (`<lambda>`) e não tem comandos, então use `def` quando o corpo pedir mais.
- `sorted(itens, key=func)` chama `func` uma vez para cada item e ordena pelo que ela devolve. Itens com chaves iguais mantêm a ordem original.
- `map` e `filter` recebem uma função e devolvem um iterador preguiçoso. Uma compreensão diz o mesmo numa linha e constrói uma lista: `[n * n for n in nums if n > 0]`.
- Veja a documentação do Python, "Sorting Techniques".
```

```notes
3 = "Sem nome, e uma única expressão."
4 = "A chave é calculada uma vez por item."
5 = "`map` continua preguiçoso; a compreensão constrói a lista."
```

## funcoes_como_valores.py

```python
def gritar(texto):
    return texto.upper() + "!"


def sussurrar(texto):
    return texto.lower() + "..."


estilos = {"gritar": gritar, "sussurrar": sussurrar, "simples": lambda texto: texto}
for nome, estilo in estilos.items():
    print(nome, estilo("Ola"))
print(gritar.__name__, type(gritar).__name__)
print(estilos["simples"].__name__)
```

```output
gritar OLA!
sussurrar ola...
simples Ola
gritar function
<lambda>
```

```notes
9 = "Funções são valores do dict: o dict escolhe o comportamento."
11 = "Chamando o que o dict guarda."
12 = "`gritar` é um objeto `function` comum."
13 = "Uma lambda guarda o nome `<lambda>`."
```

## chaves_de_ordem.py

```python
pocoes = [("bruma", 7), ("brasa", 3), ("orvalho", 7), ("musgo", 5)]
print(sorted(pocoes, key=lambda p: p[1]))
print(sorted(pocoes, key=lambda p: (-p[1], p[0])))
precos = [p[1] for p in pocoes if p[1] > 3]
mapeado = map(lambda p: p[1], pocoes)
print(precos, type(mapeado).__name__, list(mapeado))
```

```output
[('brasa', 3), ('musgo', 5), ('bruma', 7), ('orvalho', 7)]
[('bruma', 7), ('orvalho', 7), ('musgo', 5), ('brasa', 3)]
[7, 7, 5] map [7, 3, 7, 5]
```

```notes
2 = "Ordena pelo segundo item; chaves iguais mantêm a ordem."
3 = "Uma chave em tupla: preço decrescente, depois nome."
4 = "Uma compreensão faz o filtro e o mapa."
5 = "`map` devolve um objeto `map` preguiçoso, não uma lista."
```

# Closures e ligação tardia

- Uma closure guarda as variáveis da função ao redor.
- `nonlocal` religa uma variável de fora.
- Uma função criada num laço vê o último valor da variável do laço.

## ideia.md

```md
# Closures e ligação tardia
- O Python procura um nome em quatro escopos: Local, função de Fora (Enclosing), Global e Embutido (Built-in), a regra LEGB. Um nome local esconde o mesmo nome de fora.
- Uma closure é uma função interna que guarda as variáveis que usa da função de fora, mesmo depois que esta retornou.
- Atribuir a uma dessas variáveis cria um local novo. Escreva `nonlocal nome` para religar a de fora.
- Uma closure guarda a variável, não o valor: ela a lê quando roda (ligação tardia).
- Num laço, toda função criada no corpo divide a variável do laço, então todas veem o último valor.
- Amarre o valor ao construir a função: um argumento padrão, `lambda forca=forca: ...`, ou uma auxiliar que o receba.
- Compare: as closures do Rust no mestre C1 `rust-iterators-closures` (`content/rust/traits-collections/03-rust-iterators-closures`) escolhem como capturar; a do Python guarda a variável.
- Veja a documentação do Python, "Execution model" (nomes e ligações), e a PEP 3104, Access to Names in Outer Scopes.
```

```notes
5 = "A variável é lida na hora da chamada."
7 = "O padrão é calculado quando a lambda é construída."
```

## contador.py

```python
def criar_contador():
    conta = 0

    def marcar():
        nonlocal conta
        conta += 1
        return conta

    return marcar


primeiro = criar_contador()
segundo = criar_contador()
print(primeiro(), primeiro(), segundo())
```

```output
1 2 1
```

```notes
5 = "Sem esta linha, `conta += 1` cria um local novo."
14 = "Cada chamada constrói a sua `conta`: o `segundo` começa em 1."
```

## ligacao_tardia.py

```python
disparos = []
for forca in [1, 2, 3]:
    disparos.append(lambda: forca * 10)
print([disparo() for disparo in disparos])

corrigidos = []
for forca in [1, 2, 3]:
    corrigidos.append(lambda forca=forca: forca * 10)
print([disparo() for disparo in corrigidos])
print(forca)
```

```output
[30, 30, 30]
[10, 20, 30]
3
```

```notes
3 = "Cada lambda lê `forca` quando é chamada, não agora."
4 = "O laço terminou com `forca` em 3: toda lambda responde 30."
8 = "O padrão é calculado a cada volta, congelando o valor."
10 = "A variável do laço sobrevive ao laço."
```

## armadilha_laco.py

{{quiz:c2-trap-1}}

## incidente_laco.log

{{quiz:c2-incident-1}}

# Decoradores

- Um decorador recebe uma função e devolve uma função.
- `functools.wraps` guarda o nome e a docstring do original.
- Um decorador com argumentos é mais um nível: ele devolve o decorador.

## ideia.md

```md
# Decoradores
- Um decorador é uma função que recebe uma função e devolve outra, em geral um embrulho. `@registrar` sobre um `def` quer dizer `nome = registrar(nome)`.
- O embrulho recebe `*args, **kwargs`, chama o original e devolve o resultado, então serve para qualquer assinatura.
- Sozinho, o embrulho esconde o original: `__name__` e `__doc__` viram os dele, e os logs e tracebacks também.
- Ponha `@functools.wraps(func)` no embrulho. Ele copia o nome, a docstring e mais, e define `__wrapped__`.
- Um decorador com argumentos é uma função que devolve um decorador: `@tentar(3)` chama `tentar(3)` primeiro e aplica o resultado.
- Sem os parênteses, `@tentar` passa a própria função como argumento.
- Decoradores empilhados se aplicam de baixo para cima: o mais próximo do `def` embrulha primeiro.
- Veja a documentação do Python, "functools" (`wraps`), "Compound statements" (definições de função), e a PEP 318, Decorators for Functions and Methods.
```

```notes
5 = "`wraps` vai na função interna, sempre."
6 = "Três níveis: `tentar`, `decorador`, `embrulho`."
```

## embrulhos.py

```python
import functools


def simples(func):
    def embrulho(*args, **kwargs):
        return func(*args, **kwargs)

    return embrulho


def caprichado(func):
    @functools.wraps(func)
    def embrulho(*args, **kwargs):
        return func(*args, **kwargs)

    return embrulho


@simples
def forjar(metal):
    """Derrete um metal."""
    return metal


@caprichado
def polir(metal):
    """Da brilho a um metal."""
    return metal


print(forjar.__name__, forjar.__doc__)
print(polir.__name__, polir.__doc__)
print(polir.__wrapped__("ferro"))
```

```output
embrulho None
polir Da brilho a um metal.
ferro
```

```notes
5 = "O embrulho tem nome próprio e nenhuma docstring."
12 = "`wraps` copia a identidade de `func`."
31 = "`embrulho None`: os dois se perderam."
32 = "Aqui os dois sobrevivem."
33 = "`__wrapped__` leva ao original."
```

## decorador_com_args.py

```python
import functools


def tentar(vezes):
    def decorador(func):
        @functools.wraps(func)
        def embrulho(*args, **kwargs):
            for tentativa in range(1, vezes + 1):
                try:
                    return func(*args, **kwargs)
                except ConnectionError as erro:
                    print("tentativa", tentativa, "falhou:", erro)
            raise ConnectionError(f"{func.__name__} desistiu")

        return embrulho

    return decorador


chamadas = []


@tentar(3)
def buscar(url):
    chamadas.append(url)
    if len(chamadas) < 3:
        raise ConnectionError("tempo esgotado")
    return "ok " + url


print(buscar("/mapa"))
print(buscar.__name__, len(chamadas))
```

```output
tentativa 1 falhou: tempo esgotado
tentativa 2 falhou: tempo esgotado
ok /mapa
buscar 3
```

```notes
4 = "`tentar(3)` roda primeiro e devolve `decorador`."
5 = "`decorador` recebe a função."
23 = "O mesmo que `buscar = tentar(3)(buscar)`."
31 = "Duas falhas, depois um sucesso."
```

## incidente_nome.log

{{quiz:c3-incident-1}}

## incidente_args.log

{{quiz:c3-incident-2}}

# Caches, partial e despacho

- `lru_cache(maxsize=...)` limita o cache; `cache` não.
- `partial` preenche argumentos de antemão.
- `singledispatch` escolhe o código pelo tipo do primeiro argumento.

## ideia.md

```md
# Caches, partial e despacho
- `functools.cache` lembra os resultados de uma função pelos argumentos, que precisam ter hash. Uma segunda chamada com os mesmos argumentos devolve o resultado guardado.
- `cache` não tem limite: cada argumento novo cria uma entrada e nada sai. Alimentado por entrada do usuário, ele cresce até o processo morrer.
- `functools.lru_cache(maxsize=128)` guarda no máximo `maxsize` resultados e joga fora primeiro o menos usado recentemente. Dê um limite a todo cache.
- `cache_info()` mostra acertos, erros e tamanho, e `cache_clear()` esvazia o cache.
- Um cache devolve sempre o mesmo objeto. Se for uma lista, quem a muda muda para todo mundo.
- `functools.partial(func, ...)` cria uma função nova com alguns argumentos já preenchidos.
- `@functools.singledispatch` escolhe a implementação pelo tipo do primeiro argumento. Adicione uma com `@nome.register`.
- Veja a documentação do Python, "functools".
```

```notes
3 = "Sem limite, memória sem limite."
6 = "Nunca mude o que um cache lhe entregou."
8 = "A função decorada é o plano B."
```

## memoria.py

```python
import functools

vistos = []


@functools.lru_cache(maxsize=2)
def quadrado(n):
    vistos.append(n)
    return n * n


print(quadrado(3), quadrado(3), quadrado(4), quadrado(5), quadrado(3))
print(vistos)
print(quadrado.cache_info())
```

```output
9 9 16 25 9
[3, 4, 5, 3]
CacheInfo(hits=1, misses=4, maxsize=2, currsize=2)
```

```notes
6 = "`maxsize=2`: só cabem dois resultados."
12 = "O segundo `quadrado(3)` é um acerto: nada entra em `vistos`."
13 = "O `5` empurrou o `3` para fora, que rodou de novo."
14 = "Um acerto, quatro erros, duas entradas."
```

## despacho_parcial.py

```python
from functools import partial, singledispatch


@singledispatch
def descrever(valor):
    return f"algo: {valor!r}"


@descrever.register
def _(valor: int):
    return f"numero {valor}"


@descrever.register
def _(valor: list):
    return f"lista de {len(valor)}"


print(descrever(4), descrever([1, 2]), descrever("x"))
binario = partial(int, base=2)
print(binario("1011"))
```

```output
numero 4 lista de 2 algo: 'x'
11
```

```notes
4 = "O plano B, para qualquer tipo sem versão própria."
9 = "Escolhida quando o primeiro argumento é um `int`."
19 = "Um `str` não tem versão, então responde o plano B."
20 = "`base=2` fica fixo de antemão."
```

## armadilha_cache.py

{{quiz:c4-trap-1}}

## incidente_cache.log

{{quiz:c4-incident-1}}

# Extra: objetos chamáveis e decoradores de classe

- `__call__` torna um objeto chamável.
- Um decorador pode ser uma classe.
- Um decorador de classe recebe uma classe e precisa devolver uma.

## ideia.md

```md
# Extra: objetos chamáveis e decoradores de classe
- Um objeto é chamável quando a sua classe define `__call__`: `pegar(4)` roda `pegar.__call__(4)`. `callable(x)` diz se `x` pode ser chamado.
- Um objeto chamável guarda o estado em atributos, o que se lê melhor que uma closure quando o estado cresce.
- Um decorador pode ser uma classe: `__init__` recebe a função e `__call__` roda a cada chamada. `functools.update_wrapper(self, func)` faz por ele o que o `wraps` faz.
- Um decorador de classe é uma função que recebe uma classe e devolve uma classe, em geral a mesma, depois de registrá-la ou alterá-la.
- Devolva sempre a classe: o que o decorador devolve substitui o nome.
- Veja a documentação do Python, "Data model" (`__call__`), e a PEP 3129, Class Decorators.
```

```notes
2 = "O método que torna `obj(...)` legal."
4 = "`update_wrapper` faz o papel do `wraps`."
5 = "Serve para registrar ou ajustar uma classe."
6 = "Sem o return, o nome fica ligado a `None`."
```

## objeto_chamavel.py

```python
class Limitador:
    def __init__(self, limite):
        self.limite = limite
        self.usado = 0

    def __call__(self, custo):
        if self.usado + custo > self.limite:
            return False
        self.usado += custo
        return True


pegar = Limitador(10)
print(callable(pegar), callable(Limitador), callable(5))
print(pegar(4), pegar(5), pegar(3), pegar.usado)
```

```output
True True False
True True False 9
```

```notes
6 = "`__call__` torna `pegar(4)` legal."
14 = "Uma classe também é chamável, pois chamá-la constrói um objeto. Um número não é."
15 = "`9 + 3` passaria do limite, então a terceira chamada é recusada."
```

## decorador_de_classe.py

```python
import functools

registro = {}


def registrar(cls):
    registro[cls.__name__.lower()] = cls
    return cls


class Contado:
    def __init__(self, func):
        functools.update_wrapper(self, func)
        self.func = func
        self.chamadas = 0

    def __call__(self, *args, **kwargs):
        self.chamadas += 1
        return self.func(*args, **kwargs)


@registrar
class Espada:
    pass


@registrar
class Escudo:
    pass


@Contado
def rolar(lados):
    """Rola um dado."""
    return lados


rolar(6)
rolar(8)
print(sorted(registro), registro["espada"] is Espada)
print(rolar.chamadas, rolar.__name__, rolar.__doc__)
```

```output
['escudo', 'espada'] True
2 rolar Rola um dado.
```

```notes
6 = "Um decorador de classe recebe a classe."
8 = "Devolvê-la mantém o nome ligado à classe."
13 = "Copia o nome e a docstring para o objeto."
17 = "Cada chamada é contada e depois repassada."
32 = "O objeto `Contado` substitui a função `rolar`."
41 = "`rolar` ainda mostra o seu nome e a sua docstring."
```
