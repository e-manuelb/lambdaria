+++
title = "Gerenciadores de contexto"
npc = "Mestra Cora Chaveira"
hello = [
  "Bem-vindo à banca do chaveiro. Aqui tudo é emprestado: uma chave, uma lamparina, uma porta mantida aberta. A única regra é que tudo volta.",
  "Hoje você aprende o bloco `with`, que devolve as coisas mesmo quando você tropeça no caminho, e a criar o seu para ninguém precisar lembrar.",
]
after = "Bom trabalho. Abra com `with`, guarde no mesmo fôlego e nunca confie num destrutor para arrumar a casa na hora certa."

[techniques.with-closes-what-it-opens]
name = "`with` fecha o que abre"
desc = "Abra arquivos, locks e conexões num bloco `with`, para que sejam fechados ou liberados quando o bloco acabar, mesmo com erro ou `return` antecipado. Um `close()` manual depois do trabalho é pulado quando um erro vem antes."

[techniques.contextmanager-for-a-quick-resource]
name = "`contextmanager` para um recurso rápido"
desc = "Para embrulhar um recurso em poucas linhas, escreva um gerador com `@contextmanager`: prepare, faça o `yield` dentro de um `try` e ponha a limpeza no `finally`, para ela rodar mesmo quando o bloco levanta um erro."

[techniques.exitstack-for-many-resources]
name = "`ExitStack` para vários recursos"
desc = "Quando o número de recursos só se sabe em tempo de execução, entre com cada um no `ExitStack` usando `enter_context`. Um só `with` fecha todos, o último aberto primeiro, mesmo quando um deles falha."
+++

# `with` fecha o arquivo

- `with open(...) as f:` fecha o arquivo quando o bloco acaba.
- Fecha também quando o bloco levanta erro, retorna ou dá `break`.
- Um `close()` escrito à mão é pulado quando um erro vem antes.

## ideia.md

```md
# `with` fecha o arquivo
- `open(caminho)` toma do sistema um descritor de arquivo. Cada processo tem um número limitado deles.
- `with open(caminho) as alca:` fecha o arquivo quando o bloco acaba, seja normalmente, com `return`, `break` ou uma exceção.
- Depois do bloco o nome continua existindo, e `alca.closed` vale `True`.
- Um `alca.close()` escrito à mão, depois do trabalho, é pulado quando um erro vem antes dele.
- Arquivos abertos num laço sem `with` se acumulam até o sistema recusar o próximo, com `OSError`.
- Um `with` aceita vários itens: `with open(a) as um, open(b) as dois:`. Na saída, `dois` fecha primeiro e depois `um`.
- Um arquivo aberto para escrita também descarrega o que está pendente quando fecha.
```

```notes
3 = "O fechamento não depende de como o bloco termina."
5 = "Este é o ponto fraco da versão manual."
6 = "Muitos arquivos abertos esgotam os descritores bem antes da memória."
```

## fecha_no_erro.py

```python
with open("log.txt", "w") as saida:
    saida.write("inicio\n")
print(saida.closed)
try:
    with open("log.txt") as origem:
        primeira = origem.readline()
        raise ValueError("linha ruim")
except ValueError as erro:
    print("pegou", erro)
print(origem.closed, repr(primeira))
```

```output
True
pegou linha ruim
True 'inicio\n'
```

```notes
1 = "O bloco abre o arquivo e garante o seu fechamento."
3 = "O nome continua vivo, mas o arquivo já está fechado."
7 = "O erro sai do bloco, e o arquivo é fechado na saída."
10 = "Fechado mesmo depois do erro. A linha já lida continua existindo."
```

## fechar_a_mao.py

```python
abertos = []


def primeira_linha(caminho):
    origem = open(caminho)
    abertos.append(origem)
    linha = origem.readline()
    if not linha:
        raise ValueError("arquivo vazio")
    origem.close()
    return linha


open("vazio.txt", "w").close()
try:
    primeira_linha("vazio.txt")
except ValueError as erro:
    print("pegou", erro)
print(abertos[0].closed)
```

```output
pegou arquivo vazio
False
```

```notes
6 = "A lista só serve para olharmos o arquivo depois."
9 = "O erro sai da função antes do `close`."
19 = "`False`: o arquivo ficou aberto."
```

## armadilha_sem_with.py

{{quiz:c1-trap-1}}

## incidente_arquivos.log

{{quiz:c1-incident-1}}

# `__enter__` e `__exit__`

- `with` chama `__enter__` na entrada e `__exit__` na saída.
- `as nome` recebe o que `__enter__` devolve.
- Se `__exit__` devolve um valor verdadeiro, a exceção é engolida.

## ideia.md

```md
# `__enter__` e `__exit__`
- Um gerenciador de contexto é um objeto com `__enter__` e `__exit__`. O `with` chama o primeiro na entrada e o segundo na saída.
- `with obj as nome:` liga `nome` ao que `__enter__` devolve, que nem sempre é o `obj`.
- `__exit__(exc_type, exc, tb)` recebe os dados da exceção, ou três `None` quando o bloco terminou bem.
- Se `__exit__` devolve um valor verdadeiro, a exceção é suprimida e o programa segue depois do bloco.
- Devolver `None` ou `False` deixa a exceção seguir. Esquecer o `return` também.
- Cuidado: devolver `exc_type` ou qualquer valor não vazio também suprime.
- `__exit__` é o lugar da limpeza. Suprima só o tipo de erro que você espera, e nenhum outro.
- Um `threading.Lock` é um gerenciador de contexto: `with trava:` chama `acquire` na entrada e `release` na saída.
```

```notes
3 = "`__enter__` decide o que cai no nome depois do `as`."
5 = "Suprimir é decisão do `__exit__`, pelo valor que ele devolve."
9 = "O `release` acontece mesmo se o bloco levantar erro."
```

## ingresso.py

```python
class Ingresso:
    def __init__(self, nome):
        self.nome = nome

    def __enter__(self):
        print("entra", self.nome)
        return self

    def __exit__(self, exc_type, exc, tb):
        print("sai", self.nome, exc_type.__name__ if exc_type else None)
        return False


with Ingresso("a") as ingresso:
    print("dentro", ingresso.nome)
try:
    with Ingresso("b"):
        raise KeyError("x")
except KeyError:
    print("seguiu o erro")
```

```output
entra a
dentro a
sai a None
entra b
sai b KeyError
seguiu o erro
```

```notes
5 = "Roda quando o bloco começa. O que devolve vai para o nome depois do `as`."
9 = "Roda quando o bloco termina. Aqui recebe `None` quando tudo deu certo."
11 = "`False`: não suprime nada."
19 = "O erro passou pelo `__exit__` e ainda chegou ao `except`."
```

## silencio.py

```python
class Silencio:
    def __enter__(self):
        return self

    def __exit__(self, exc_type, exc, tb):
        return exc_type is ValueError


with Silencio():
    raise ValueError("ignorado")
print("depois do erro de valor")
with Silencio():
    raise KeyError("alto")
print("nunca impresso")
```

```output
depois do erro de valor
Traceback (most recent call last):
  File "silencio.py", line 13, in <module>
    raise KeyError("alto")
KeyError: 'alto'
```

```notes
6 = "Devolve um valor verdadeiro só para um `ValueError`: é o único engolido."
10 = "O `ValueError` some e o programa segue depois do bloco."
13 = "Um `KeyError` não é suprimido e encerra o programa."
```

## incidente_trava.log

{{quiz:c2-incident-1}}

# contextlib: contextmanager, suppress, closing

- `@contextmanager` transforma um gerador num gerenciador de contexto.
- `suppress(...)` engole os tipos de erro que você listar.
- `closing(obj)` chama `obj.close()` no fim.

## ideia.md

```md
# contextlib: contextmanager, suppress, closing
- `@contextmanager` transforma uma função geradora num gerenciador de contexto, sem classe.
- O que vem antes do `yield` é a entrada. O valor entregue vai para o `as`. O que vem depois é a saída.
- Com erro no bloco, a exceção é levantada no `yield`. A limpeza pertence a um `finally`, ou é pulada.
- `suppress(KeyError)` engole os tipos de erro que você listar, e só esses. Use no caso "se não existe, tudo bem".
- `closing(obj)` faz um objeto com `close()` mas sem `__exit__` funcionar num `with`.
- Um `yield` depois do `try` e antes do `finally` é a receita inteira de um recurso rápido.
```

```notes
4 = "O erro entra no `yield`, então `try` e `finally` ficam em volta dele."
5 = "Só os tipos listados são engolidos. Os outros seguem."
```

## rapido.py

```python
from contextlib import contextmanager


@contextmanager
def anunciado(rotulo):
    print("abre", rotulo)
    try:
        yield rotulo.upper()
    finally:
        print("fecha", rotulo)


with anunciado("portao") as mostrado:
    print("usando", mostrado)
try:
    with anunciado("porta"):
        raise RuntimeError("emperrou")
except RuntimeError as erro:
    print("pegou", erro)
```

```output
abre portao
usando PORTAO
fecha portao
abre porta
fecha porta
pegou emperrou
```

```notes
6 = "Tudo antes do `yield` roda na entrada."
8 = "O valor entregue vai para o nome depois do `as`."
9 = "O `finally` roda na saída, mesmo com erro no bloco."
18 = "O `fecha` veio antes do `except`: a limpeza é feita primeiro."
```

## ajudantes.py

```python
from contextlib import closing, suppress

estoque = {"maca": 3}
with suppress(KeyError):
    del estoque["pera"]
print("seguiu", estoque)


class Cano:
    def close(self):
        print("cano fechado")


with closing(Cano()):
    print("usando o cano")
```

```output
seguiu {'maca': 3}
usando o cano
cano fechado
```

```notes
4 = "O `KeyError` da pera ausente é engolido, e o programa segue."
9 = "`Cano` tem `close`, mas não é um gerenciador de contexto."
14 = "`closing` chama `close` quando o bloco termina."
```

## armadilha_sem_finally.py

{{quiz:c3-trap-1}}

## incidente_conexao.log

{{quiz:c3-incident-1}}

# ExitStack e async with

- `ExitStack` é uma pilha de limpezas que você enche aos poucos.
- `enter_context` entra num gerenciador e registra a saída dele.
- `async with` é a mesma ideia para código que espera.

## ideia.md

```md
# ExitStack e async with
- Quando o número de recursos só se sabe em tempo de execução, um `with` fixo não serve. O `ExitStack` serve.
- `pilha.enter_context(gc)` entra em `gc` e registra a saída dele. `pilha.callback(fn, *args)` registra uma função comum.
- Ao sair do `with ExitStack()`, as limpezas rodam em ordem inversa: a última registrada roda primeiro.
- Se uma limpeza levantar erro, as outras ainda rodam.
- `async with` chama `__aenter__` e `__aexit__`, que podem esperar (`await`). Só funciona dentro de `async def`.
- Muitas bibliotecas assíncronas abrem conexões e sessões com `async with`.
- O `ExitStack` tem um gêmeo assíncrono, `AsyncExitStack`, para o mesmo serviço.
```

```notes
4 = "A ordem é a inversa do registro, como uma pilha de pratos."
6 = "O `with` comum não espera: o `async with` pode."
```

## pilha.py

```python
from contextlib import ExitStack

nomes = ["a.txt", "b.txt", "c.txt"]
with ExitStack() as pilha:
    arquivos = [pilha.enter_context(open(nome, "w")) for nome in nomes]
    pilha.callback(print, "callback rodou")
    for numero, alca in enumerate(arquivos):
        alca.write(str(numero))
    print([alca.closed for alca in arquivos])
print([alca.closed for alca in arquivos])
```

```output
[False, False, False]
callback rodou
[True, True, True]
```

```notes
5 = "Um arquivo por nome, quantos nomes houver."
6 = "O callback é registrado por último, então roda primeiro."
9 = "Dentro do bloco, todos ainda estão abertos."
10 = "Depois do `with`, a pilha fechou todos."
```

## async_com.py

```python
import asyncio


class Sessao:
    async def __aenter__(self):
        print("abre sessao")
        return self

    async def __aexit__(self, exc_type, exc, tb):
        print("fecha sessao")


async def principal():
    async with Sessao():
        await asyncio.sleep(0)
        print("trabalhando")


asyncio.run(principal())
```

```output
abre sessao
trabalhando
fecha sessao
```

```notes
5 = "A versão assíncrona do `__enter__`."
9 = "A versão assíncrona do `__exit__`."
14 = "O `async with` chama o par assíncrono, e o gerenciador pode esperar."
```

# Extra: try/finally e `__del__`

- `with` é um `try`/`finally` que você não escreve.
- `__del__` roda quando a última referência some, e isso pode ser tarde.
- Não conte com o `__del__` para arrumar a casa.

## ideia.md

```md
# Extra: try/finally e `__del__`
- `with trava:` faz o que `trava.acquire()`, `try:` e `finally: trava.release()` fazem, numa linha que ninguém esquece.
- O par que abre e fecha mora no gerenciador, não em cada chamador.
- `__del__` roda quando o CPython larga a última referência, e outros Pythons rodam mais tarde ou nunca.
- Qualquer referência extra adia: uma lista, um cache, um traceback que segura o quadro.
- No fim do programa, o `__del__` também não é garantido.
- Para limpar, use `with`. Um `__del__` é último recurso e nunca um plano.
- O Rust roda o `Drop` num ponto fixo, o fim do escopo (o mestre do C1 `rust-smart-pointers`). O Java tem try-with-resources (o `exceptions` da trilha Java). No Python, quem faz esse papel é o `with`.
```

```notes
4 = "Outras implementações podem rodar bem mais tarde que o CPython."
5 = "Quem segura mais uma referência atrasa a limpeza."
8 = "As três linguagens resolvem o mesmo problema com um bloco."
```

## finally_ou_with.py

```python
import threading

trava = threading.Lock()


def trabalho():
    raise ValueError("boom")


try:
    with trava:
        trabalho()
except ValueError:
    print("with:", trava.locked())
trava.acquire()
try:
    trabalho()
except ValueError:
    print("sem finally:", trava.locked())
```

```output
with: False
sem finally: True
```

```notes
11 = "O `with` liberou a trava mesmo com o erro."
15 = "Adquirida à mão, sem `finally`."
19 = "Continua travada: ninguém liberou."
```

## del_tardio.py

```python
class Alca:
    def __init__(self, nome):
        self.nome = nome

    def __del__(self):
        print("limpeza", self.nome)


primeira = Alca("um")
guarda = [primeira]
del primeira
print("nome apagado")
guarda.clear()
print("lista limpa")
```

```output
nome apagado
limpeza um
lista limpa
```

```notes
11 = "O nome some, mas o objeto continua vivo dentro da lista."
12 = "Ainda sem limpeza: existe uma referência."
13 = "Só agora a última referência some, e o `__del__` roda."
```

## incidente_sessoes.log

{{quiz:c5-incident-1}}
