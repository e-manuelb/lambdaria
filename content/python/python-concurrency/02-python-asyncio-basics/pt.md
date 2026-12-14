+++
title = "asyncio e concorrência estruturada"
npc = "Mestra Otília Cedevez"
hello = [
  "Psiu, escute. Está ouvindo? Nada espera nesta sala, e mesmo assim tudo anda devagar. Uma coisa fica parada e segura todas as outras.",
  "Hoje você aprende a escrever código que cede a vez aos vizinhos: corrotinas, tarefas e grupos que terminam juntos, e como achar a chamada que trava o laço inteiro.",
]
after = "Bem esperado. Sempre faça await no que criar, mantenha as tarefas dentro de um grupo e nunca deixe uma chamada bloqueante segurar o laço."

[techniques.always-await-a-coroutine]
name = "Sempre `await` numa corrotina"
desc = "Chamar uma função `async def` só constrói uma corrotina. Faça `await` nela, ou entregue a uma tarefa. Uma corrotina descartada nunca roda, e o Python só responde com um `RuntimeWarning`."

[techniques.taskgroup-over-loose-tasks]
name = "`TaskGroup` em vez de tarefas soltas"
desc = "Inicie tarefas relacionadas dentro de `async with asyncio.TaskGroup()`. O bloco espera todas, uma falha cancela as irmãs, e os erros chegam como um `ExceptionGroup`, enquanto uma tarefa solta pode falhar sem ninguém ver."

[techniques.never-block-the-event-loop]
name = "Nunca bloqueie o event loop"
desc = "Uma thread roda todas as tarefas, e uma tarefa devolve a vez só num `await`. Uma chamada como `time.sleep` dentro de uma corrotina para todas as outras até ela voltar."

[techniques.to-thread-for-blocking-calls]
name = "`to_thread` para chamadas bloqueantes"
desc = "Quando uma chamada não pode receber `await`, rode-a com `await asyncio.to_thread(func, arg)`. Ela vai para uma thread de trabalho, e o laço continua atendendo as outras tarefas."

+++

# async def, await e asyncio.run

- Chamar uma função `async def` constrói uma corrotina e não roda nada.
- `await` a executa e dá o resultado. `asyncio.run` inicia o laço.
- Uma corrotina sem `await` é trabalho perdido.

## ideia.md

```md
# async def, await e asyncio.run
- Uma função escrita com `async def` é uma função de corrotina. Chamá-la não roda o corpo: devolve um objeto corrotina.
- `await coro` roda a corrotina até o fim e dá o seu resultado. Só é permitido dentro de um `async def`.
- `asyncio.run(principal())` inicia um event loop, roda `principal` até o fim e fecha o laço.
- Uma corrotina que precisa esperar devolve a vez ao laço no seu `await`. `await asyncio.sleep(0)` faz só isso: deixa as outras rodarem.
- Uma corrotina criada e nunca esperada não faz nada. Quando o objeto é descartado, o Python avisa com `RuntimeWarning: coroutine '...' was never awaited`. Sempre faça `await` numa corrotina, ou faça dela uma tarefa.
- Veja a documentação do Python, "Coroutines and Tasks", e a PEP 492.
```

```notes
2 = "Uma chamada constrói um objeto. O corpo não rodou."
4 = "`run` é a ponte do código comum para o laço."
6 = "O aviso é o único sinal de que o trabalho se perdeu."
```

## saudacao.py

```python
import asyncio


async def saudar(nome: str) -> str:
    print("preparando", nome)
    await asyncio.sleep(0)
    return f"ola, {nome}"


async def principal() -> None:
    primeira = saudar("Ana")
    print(type(primeira).__name__)
    print(await primeira)


asyncio.run(principal())
```

```output
coroutine
preparando Ana
ola, Ana
```

```notes
11 = "Nada roda ainda: `primeira` é só um objeto corrotina."
12 = "O tipo é `coroutine`."
13 = "`await` roda o corpo agora, e o primeiro print vem daqui."
16 = "`asyncio.run` inicia o laço e roda `principal`."
```

## esquecida.py

```python
import asyncio
import warnings


async def salvar(item: str) -> None:
    print("salvou", item)


async def principal() -> None:
    with warnings.catch_warnings(record=True) as pegos:
        warnings.simplefilter("always")
        salvar("a")
        await salvar("b")
    print(pegos[0].category.__name__, pegos[0].message)


asyncio.run(principal())
```

```output
salvou b
RuntimeWarning coroutine 'salvar' was never awaited
```

```notes
10 = "Grave os avisos em vez de deixá-los imprimir."
12 = "Chamada, sem `await`: o corpo não roda."
13 = "Com `await`: o corpo roda e imprime."
```

## incidente_esquecida.log

{{quiz:c1-incident-1}}

# create_task e gather

- `create_task` agenda uma corrotina para rodar junto das outras.
- As tarefas se revezam a cada `await`.
- `gather` espera várias e mantém a ordem dos argumentos.

## ideia.md

```md
# create_task e gather
- `asyncio.create_task(coro)` agenda a corrotina no laço e devolve uma `Task`. Ela não começa na hora: começa quando a corrotina atual chega a um `await`.
- `await tarefa` espera a tarefa e dá o seu resultado.
- As tarefas se revezam. Uma tarefa roda até um `await` que precisa esperar, e então o laço escolhe a próxima pronta.
- `await asyncio.sleep(0)` é uma vez sem espera. Os exemplos o usam, e por isso a ordem impressa depende só do código, nunca do relógio.
- `asyncio.gather(a(), b(), c())` roda todas como tarefas, espera todas e devolve os resultados numa lista na ordem dos argumentos, não na ordem em que terminaram.
- Compare: o servidor Rust do Lambdaria roda uma tarefa do Tokio por conexão e um laço `select!` dentro dela, em `crates/server/src/ws.rs`. Nos dois mundos, as tarefas se revezam nos pontos de espera.
- Veja a documentação do Python, "Coroutines and Tasks".
```

```notes
2 = "`create_task` agenda a tarefa, e ela começa num `await` posterior."
5 = "As vezes vêm do código, não do relógio."
7 = "A mesma ideia em outra linguagem: a troca ocorre nos pontos de espera."
```

## vezes.py

```python
import asyncio


async def passo(nome: str, voltas: int) -> str:
    for i in range(voltas):
        print(nome, i)
        await asyncio.sleep(0)
    return nome


async def principal() -> None:
    primeira = asyncio.create_task(passo("a", 2))
    segunda = asyncio.create_task(passo("b", 2))
    print("criadas")
    print(await primeira, await segunda)


asyncio.run(principal())
```

```output
criadas
a 0
b 0
a 1
b 1
a b
```

```notes
7 = "Cada `await` é uma vez: a outra tarefa roda agora."
12 = "Agendada, não iniciada: `principal` não chegou a um `await`."
14 = "`criadas` sai antes de qualquer passo."
15 = "O primeiro `await` de `principal` passa o laço às tarefas."
```

## ordem.py

```python
import asyncio


async def trabalho(nome: str, voltas: int) -> str:
    for _ in range(voltas):
        await asyncio.sleep(0)
    print("pronto", nome)
    return nome.upper()


async def principal() -> None:
    resultados = await asyncio.gather(trabalho("lenta", 3), trabalho("rapida", 1), trabalho("media", 2))
    print(resultados)


asyncio.run(principal())
```

```output
pronto rapida
pronto media
pronto lenta
['LENTA', 'RAPIDA', 'MEDIA']
```

```notes
6 = "Cada corrotina usa `voltas` vezes antes de acabar."
7 = "A mais curta acaba primeiro."
12 = "Três corrotinas rodam juntas."
13 = "A lista segue os argumentos, não a ordem de término."
```

# TaskGroup

- `async with asyncio.TaskGroup()` é dono das suas filhas.
- O bloco só termina quando todas as filhas terminam.
- Uma falha cancela as irmãs e sai como um `ExceptionGroup`.

## ideia.md

```md
# TaskGroup
- `asyncio.TaskGroup` é concorrência estruturada: as tarefas vivem dentro de um bloco `async with`, e o bloco só termina quando todas terminam.
- `grupo.create_task(coro)` inicia uma filha. Depois do bloco, `tarefa.result()` dá cada valor.
- Quando uma filha lança um erro, o grupo cancela as irmãs. Cada irmã recebe um `CancelledError` no `await` onde espera.
- Os erros saem do bloco como um `ExceptionGroup`, mesmo que haja só um. Um `except ValueError` simples não o captura: use `except*`.
- Uma tarefa criada com um `create_task` avulso e nunca esperada é uma tarefa solta. Se ela falha, o Python só registra `Task exception was never retrieved`, talvez muito depois.
- Prefira um `TaskGroup` a tarefas soltas.
- Veja a documentação do Python, "Coroutines and Tasks", Task Groups.
```

```notes
2 = "O bloco é o escopo das suas filhas."
3 = "Os resultados se leem depois do bloco."
4 = "A irmã recebe ordem de parar, não fica rodando."
5 = "Um erro ou vários: sempre vem num grupo."
6 = "A falha de uma tarefa solta pode não chegar a ninguém."
```

## grupo_ok.py

```python
import asyncio


async def quadrado(n: int) -> int:
    await asyncio.sleep(0)
    return n * n


async def principal() -> None:
    async with asyncio.TaskGroup() as grupo:
        tarefas = [grupo.create_task(quadrado(n)) for n in (1, 2, 3)]
    print("depois do bloco")
    print([tarefa.result() for tarefa in tarefas])


asyncio.run(principal())
```

```output
depois do bloco
[1, 4, 9]
```

```notes
10 = "O bloco só termina quando todas as filhas acabam."
11 = "`grupo.create_task` inicia cada filha."
12 = "Isto imprime depois que todas as filhas terminaram."
13 = "Os resultados já estão prontos aqui."
```

## grupo_falha.py

```python
import asyncio


async def paciente() -> None:
    try:
        for _ in range(5):
            await asyncio.sleep(0)
        print("paciente terminou")
    except asyncio.CancelledError:
        print("paciente cancelado")
        raise


async def quebrada() -> None:
    await asyncio.sleep(0)
    raise ValueError("boom")


async def principal() -> None:
    try:
        async with asyncio.TaskGroup() as grupo:
            grupo.create_task(paciente())
            grupo.create_task(quebrada())
    except* ValueError as erros:
        print("pegou", [str(erro) for erro in erros.exceptions])


asyncio.run(principal())
```

```output
paciente cancelado
pegou ['boom']
```

```notes
7 = "Cada volta é um `await`, onde um cancelamento pode chegar."
9 = "A irmã é cancelada no seu `await`."
11 = "Lance de novo, para o cancelamento seguir adiante."
16 = "A filha que falha."
24 = "O erro vem num grupo, então `except*`."
```

## incidente_solta.log

{{quiz:c3-incident-1}}

# Uma thread, um laço

- Uma única thread roda o laço e todas as tarefas.
- `time.sleep` dentro de uma corrotina para todas.
- `asyncio.to_thread` leva uma chamada bloqueante a uma thread de trabalho.

## ideia.md

```md
# Uma thread, um laço
- O event loop e todas as tarefas rodam numa thread. As tarefas só trocam num `await`.
- `time.sleep(1)` dentro de uma corrotina não devolve a vez: nada mais roda durante esse segundo. Use `await asyncio.sleep(1)`.
- O mesmo vale para qualquer chamada bloqueante: uma leitura de arquivo comum, um laço longo de cálculo, uma biblioteca sem suporte a `async`.
- `await asyncio.to_thread(func, arg)` roda uma função comum numa thread de trabalho, e o laço segue enquanto isso. O resultado é o valor que a função devolve.
- Passe a função e os argumentos: `to_thread(f, x)`. Escrever `to_thread(f(x))` chama `f` primeiro, dentro do laço, e o problema volta.
- `to_thread` ajuda com chamadas que esperam, como ler um arquivo ou consultar um serviço lento sem cliente async.
- Veja a documentação do Python, "Developing with asyncio".
```

```notes
3 = "A ordem mostra: o laço não roda outras tarefas nesse segundo."
6 = "Função e argumentos separados, para a chamada ocorrer na thread."
7 = "A espera lenta sai do laço, que fica livre."
```

## travado.py

```python
import asyncio
import time


async def relogio(diario: list[str]) -> None:
    for i in range(3):
        diario.append(f"tique {i}")
        await asyncio.sleep(0)


async def bloqueio(diario: list[str]) -> None:
    diario.append("bloqueio comeca")
    time.sleep(0.01)
    diario.append("bloqueio termina")


async def principal() -> None:
    diario: list[str] = []
    await asyncio.gather(relogio(diario), bloqueio(diario))
    print(diario)


asyncio.run(principal())
```

```output
['tique 0', 'bloqueio comeca', 'bloqueio termina', 'tique 1', 'tique 2']
```

```notes
7 = "O relógio escreve um tique e cede a vez."
13 = "Sem `await` aqui: nada mais pode rodar."
19 = "As duas corrotinas são tarefas do mesmo laço."
20 = "Nenhum tique fica entre as duas linhas do bloqueio."
```

## desvio.py

```python
import asyncio
import threading
import time


def dobrar_lento(texto: str) -> str:
    print("trabalhador na thread principal:", threading.current_thread() is threading.main_thread())
    time.sleep(0.1)
    return texto * 2


async def relogio(diario: list[str]) -> None:
    for i in range(3):
        diario.append(f"tique {i}")
        await asyncio.sleep(0)


async def principal() -> None:
    diario: list[str] = []
    tiquetaque = asyncio.create_task(relogio(diario))
    resposta = await asyncio.to_thread(dobrar_lento, "ab")
    diario.append(f"resposta {resposta}")
    print(diario)
    print("laco na thread principal:", threading.current_thread() is threading.main_thread())


asyncio.run(principal())
```

```output
trabalhador na thread principal: False
['tique 0', 'tique 1', 'tique 2', 'resposta abab']
laco na thread principal: True
```

```notes
7 = "Isto roda numa thread de trabalho, não na thread do laço."
20 = "O relógio é uma tarefa à parte."
21 = "O laço fica livre durante este `await`."
23 = "Todos os tiques vieram antes da resposta."
24 = "A thread do laço é a thread principal."
```

## armadilha_sleep.py

{{quiz:c4-trap-1}}

## incidente_travou.log

{{quiz:c4-incident-1}}

# Extra: async for, async with e geradores async

- Um gerador async tem `yield` dentro de um `async def`.
- `async for` o lê, esperando cada item.
- `async with` pode esperar ao abrir e ao fechar.

## ideia.md

```md
# Extra: async for, async with e geradores async
- Um `async def` que contém `yield` é um gerador async. Chamá-lo dá um objeto que você lê com `async for`.
- `async for item in fonte:` espera cada próximo item, e por isso o laço atende outras tarefas entre os itens.
- `[n async for n in fonte]` é a forma de compreensão. Só é permitida dentro de um `async def`.
- `async with` chama `__aenter__` e `__aexit__`, que podem esperar. Como no `with`, a saída roda mesmo quando o bloco lança um erro.
- `contextlib.asynccontextmanager` escreve um com `try`, `yield` e `finally`, como o `contextmanager` faz.
- Use `async with` para o que precisa de um `await` para abrir ou fechar, como uma conexão tirada de um pool.
- Veja a documentação do Python, "Asynchronous Generator Functions", e a PEP 525.
```

```notes
3 = "Cada item pode levar uma vez para chegar."
5 = "A saída roda também nos erros, e pode esperar."
6 = "Mesma forma da versão síncrona."
```

## contagem.py

```python
import asyncio


async def contagem(inicio: int):
    while inicio > 0:
        await asyncio.sleep(0)
        yield inicio
        inicio -= 1


async def principal() -> None:
    async for n in contagem(3):
        print(n)
    print([n async for n in contagem(2)])


asyncio.run(principal())
```

```output
3
2
1
[2, 1]
```

```notes
5 = "O gerador espera entre os itens."
7 = "`yield` faz dele um gerador async."
12 = "`async for` espera cada item."
14 = "A forma de compreensão."
```

## sessao.py

```python
import asyncio
from contextlib import asynccontextmanager


@asynccontextmanager
async def conexao(nome: str):
    print("abre", nome)
    try:
        yield nome
    finally:
        await asyncio.sleep(0)
        print("fecha", nome)


async def principal() -> None:
    try:
        async with conexao("db") as con:
            print("usando", con)
            raise RuntimeError("opa")
    except RuntimeError as erro:
        print("pegou", erro)


asyncio.run(principal())
```

```output
abre db
usando db
fecha db
pegou opa
```

```notes
5 = "Transforma um gerador num gerenciador de contexto async."
10 = "A limpeza roda mesmo quando o bloco lançou um erro."
11 = "Um `await` na limpeza é permitido."
17 = "`async with` abre a conexão."
19 = "Um erro no bloco."
```

## incidente_pool.log

{{quiz:c5-incident-1}}
