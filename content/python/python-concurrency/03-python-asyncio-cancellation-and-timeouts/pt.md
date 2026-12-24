+++
title = "Cancelamento, timeouts e limites"
npc = "Mestre Ludovico Prazo"
hello = [
  "Sente-se, mas não se acomode. Toda chamada que você faz ao mundo de fora tem um prazo, mesmo que você nunca o tenha escrito.",
  "Hoje você aprende a parar uma tarefa com limpeza, a dar a cada chamada remota um limite de tempo, a deixar o cancelamento passar em vez de comê-lo e a impedir que uma enxurrada de trabalho te afogue.",
]
after = "Bem segurado. Ponha limite em toda espera, deixe o cancelamento passar e faça o lado rápido esperar o lento."

[techniques.timeout-on-every-remote-call]
name = "Um timeout em toda chamada remota"
desc = "Envolva cada chamada a outro serviço em `asyncio.timeout` ou `wait_for`. Sem limite, uma dependência lenta segura todos os chamadores pelo tempo que quiser."

[techniques.reraise-cancelled-error]
name = "Levante `CancelledError` de novo"
desc = "Capture `CancelledError` só para limpar, e depois faça `raise` de novo. Um tratador que o engole torna a tarefa impossível de parar e trava timeouts e desligamentos."

[techniques.semaphore-bounds-concurrency]
name = "Um `Semaphore` limita a concorrência"
desc = "Tome uma vaga com `async with sem:` em volta de cada chamada. No máximo `n` rodam ao mesmo tempo, e as outras esperam sem travar o loop."

[techniques.queue-maxsize-backpressure]
name = "Uma fila limitada dá contrapressão"
desc = "Crie a fila com `maxsize`. Quando ela enche, `put` espera, então um produtor rápido desacelera em vez de encher a memória."

[techniques.cancel-cleanup-in-finally]
name = "Limpeza no `finally`"
desc = "Feche no `finally` o que a tarefa abriu. Ele roda quando a tarefa termina, falha ou é cancelada, então um cancelamento não deixa nada para trás."

+++

# Cancelando uma tarefa

- `task.cancel()` pede que uma tarefa pare.
- `CancelledError` é levantado no `await` em que a tarefa está.
- A limpeza vai no `finally`.

## ideia.md

```md
# Cancelando uma tarefa
- `task.cancel()` só pede. A tarefa para quando o próximo `await` levanta `CancelledError`.
- Uma tarefa que não chega a um `await` não pode ser interrompida ali. Uma tarefa cancelada antes de começar nunca roda o corpo.
- Feche no `finally` o que a tarefa abriu. Ele roda se a tarefa terminar, falhar ou for cancelada.
- Para reagir ao cancelamento, capture `CancelledError` e depois levante-o de novo com `raise`.
- Esperar uma tarefa cancelada levanta `CancelledError` em quem espera. `task.cancelled()` diz se a tarefa terminou por cancelamento.
- Veja a documentação do Python, "Coroutines and Tasks".
```

```notes
2 = "Só um pedido: nada para até um `await`."
3 = "Um corpo que nunca começou não tem o que limpar."
4 = "A limpeza roda em todo tipo de fim."
5 = "Capture só para reagir, e levante de novo."
```

## mineiro.py

```python
import asyncio


async def cavar() -> None:
    try:
        print("cavando")
        await asyncio.sleep(10)
        print("nunca impresso")
    except asyncio.CancelledError:
        print("cancelada no await")
        raise
    finally:
        print("lampada apagada")


async def principal() -> None:
    tarefa = asyncio.create_task(cavar())
    await asyncio.sleep(0)
    tarefa.cancel()
    try:
        await tarefa
    except asyncio.CancelledError:
        print("o principal viu:", tarefa.cancelled())


asyncio.run(principal())
```

```output
cavando
cancelada no await
lampada apagada
o principal viu: True
```

```notes
7 = "A tarefa fica suspensa aqui, e o erro chega aqui."
11 = "Levantado de novo: a tarefa termina mesmo cancelada."
13 = "Roda em todo fim, inclusive o cancelamento."
19 = "Pede que a tarefa pare."
```

## cancela_cedo.py

```python
import asyncio


async def servico() -> None:
    try:
        print("rodando")
        await asyncio.sleep(1)
    finally:
        print("limpeza")


async def principal() -> None:
    tarefa = asyncio.create_task(servico())
    tarefa.cancel()
    await asyncio.gather(tarefa, return_exceptions=True)
    print(tarefa.cancelled(), tarefa.done())


asyncio.run(principal())
```

```output
True True
```

```notes
14 = "Cancelada antes de ter chance de começar."
15 = "A tarefa cancelada volta como um erro na lista."
16 = "Nem `rodando` nem `limpeza` saiu: o corpo nunca começou."
```

# Timeouts

- `asyncio.timeout(segundos)` limita um bloco.
- `asyncio.wait_for(coro, timeout)` limita uma chamada.
- Os dois levantam `TimeoutError` quando o tempo acaba.

## ideia.md

```md
# Timeouts
- Uma chamada remota sem limite espera o quanto o outro lado quiser. Ponha limite em todas.
- `async with asyncio.timeout(2):` cancela o bloco quando passam 2 segundos, e o `async with` levanta `TimeoutError`.
- `await asyncio.wait_for(chamada(), timeout=2)` faz o mesmo para um só awaitable.
- Dentro do bloco a tarefa vê um `CancelledError`, então o `finally` roda. Só fora do bloco ele vira `TimeoutError`.
- O timeout só age num `await`. Uma chamada que trava a thread não pode ser interrompida.
- Em exemplos, deixe uma margem larga: um limite de 0,05 s em volta de uma espera de 2 s.
- Veja a documentação do Python, "Coroutines and Tasks".
```

```notes
3 = "O bloco é a unidade que recebe o prazo."
4 = "Uma chamada recebe o seu próprio limite."
5 = "Dois erros diferentes: um dentro, outro fora."
```

## prazo.py

```python
import asyncio


async def chamada_lenta() -> str:
    await asyncio.sleep(2)
    return "tarde"


async def principal() -> None:
    try:
        async with asyncio.timeout(0.05):
            await chamada_lenta()
    except TimeoutError:
        print("o bloco desistiu")
    try:
        print(await asyncio.wait_for(chamada_lenta(), timeout=0.05))
    except TimeoutError:
        print("wait_for desistiu")
    async with asyncio.timeout(1) as escopo:
        await asyncio.sleep(0)
    print("expirou:", escopo.expired())


asyncio.run(principal())
```

```output
o bloco desistiu
wait_for desistiu
expirou: False
```

```notes
11 = "O bloco pode durar 0,05 s; a chamada precisa de 2 s."
16 = "`wait_for` limita só esta chamada."
19 = "Um bloco rápido: o limite está longe."
21 = "O prazo nunca disparou."
```

## dentro_e_fora.py

```python
import asyncio


async def buscar() -> str:
    try:
        await asyncio.sleep(2)
        return "dados"
    except asyncio.CancelledError:
        print("dentro:", "CancelledError")
        raise
    finally:
        print("conexao fechada")


async def principal() -> None:
    try:
        async with asyncio.timeout(0.05):
            await buscar()
    except TimeoutError as erro:
        print("fora:", type(erro).__name__)
        print(type(erro.__cause__).__name__)


asyncio.run(principal())
```

```output
dentro: CancelledError
conexao fechada
fora: TimeoutError
CancelledError
```

```notes
8 = "Por dentro, a tarefa vê um cancelamento."
12 = "A limpeza rodou antes de o timeout aparecer."
19 = "Fora do bloco é um `TimeoutError`."
21 = "O `CancelledError` original fica como causa."
```

## incidente_dependencia.log

{{quiz:c2-incident-1}}

# Nunca engula o cancelamento

- `CancelledError` é um `BaseException`, não um `Exception`.
- Um `except` amplo que o come torna a tarefa impossível de parar.
- `asyncio.shield` protege uma tarefa interna de um cancelamento externo.

## ideia.md

```md
# Nunca engula o cancelamento
- `CancelledError` deriva de `BaseException`, então `except Exception` o deixa passar.
- `except BaseException`, ou um `except:` sozinho, o captura. Se o tratador não faz `raise`, a tarefa ignora o cancelamento e segue.
- Timeouts, `TaskGroup` e desligamento funcionam cancelando. Uma tarefa que engole o erro trava tudo isso.
- Capture `CancelledError` só para limpar, e depois faça `raise`.
- `await asyncio.shield(tarefa)` protege `tarefa` quando quem chama é cancelado. Quem chama recebe o `CancelledError`, e a tarefa interna segue rodando.
- Use `shield` com parcimônia. A tarefa interna ainda precisa de um dono e de um limite próprio.
- Veja a documentação do Python, "Coroutines and Tasks".
```

```notes
2 = "A família de classes errada para ele."
3 = "Engolir é um `raise` que faltou."
6 = "A tarefa externa é cancelada, a interna não."
```

## engolido.py

```python
import asyncio


async def teimosa() -> str:
    try:
        await asyncio.sleep(2)
    except BaseException:
        print("engolido")
    return "terminou mesmo assim"


async def principal() -> None:
    tarefa = asyncio.create_task(teimosa())
    await asyncio.sleep(0)
    tarefa.cancel()
    print(await tarefa)
    print(tarefa.cancelled())
    print([c.__name__ for c in asyncio.CancelledError.__mro__])
    print(issubclass(asyncio.CancelledError, Exception))


asyncio.run(principal())
```

```output
engolido
terminou mesmo assim
False
['CancelledError', 'BaseException', 'object']
False
```

```notes
7 = "Captura o cancelamento também."
9 = "Sem `raise`: a tarefa segue como se nada tivesse acontecido."
17 = "Não cancelada: terminou com um valor."
19 = "Não é um `Exception`, então `except Exception` não o pegaria."
```

## escudo.py

```python
import asyncio


async def salvar(portao: asyncio.Event) -> str:
    await portao.wait()
    return "salvo"


async def chamador(interna: asyncio.Task[str]) -> None:
    await asyncio.shield(interna)


async def principal() -> None:
    portao = asyncio.Event()
    interna = asyncio.create_task(salvar(portao))
    externa = asyncio.create_task(chamador(interna))
    await asyncio.sleep(0)
    externa.cancel()
    await asyncio.gather(externa, return_exceptions=True)
    print("externa cancelada:", externa.cancelled())
    print("interna pronta:", interna.done())
    portao.set()
    print(await interna)


asyncio.run(principal())
```

```output
externa cancelada: True
interna pronta: False
salvo
```

```notes
10 = "Quem chama espera a `interna` pelo escudo."
18 = "Cancela só quem chama."
21 = "A tarefa interna sobreviveu ao cancelamento."
22 = "Libera a tarefa interna, que termina normalmente."
```

## armadilha_engole.py

{{quiz:c3-trap-1}}

## incidente_desligamento.log

{{quiz:c3-incident-1}}

# Limitando a concorrência

- `Semaphore(n)` deixa entrar no máximo `n` tarefas num bloco.
- `Queue(maxsize=n)` faz o produtor esperar quando a fila está cheia.
- Essa espera se chama contrapressão.

## ideia.md

```md
# Limitando a concorrência
- Criar uma tarefa por item é fácil, e mil chamadas de uma vez podem esmagar um banco ou uma API remota.
- `asyncio.Semaphore(5)` guarda um contador. `async with sem:` toma uma vaga, e a sexta tarefa espera até haver uma livre.
- `asyncio.Queue(maxsize=n)` tem tamanho limitado. `await q.put(x)` espera enquanto a fila está cheia.
- Sem `maxsize` a fila não tem limite: um produtor rápido enche a memória.
- Contrapressão é o lado lento dizendo ao lado rápido que espere.
- Junto com um timeout: a vaga e a fila limitam quantas, o timeout limita por quanto tempo.
- Veja a documentação do Python, "Synchronization Primitives" e "Queues".
```

```notes
4 = "A espera é um `await` normal: o loop atende os outros."
5 = "O padrão é sem limite."
```

## limite.py

```python
import asyncio


async def principal() -> None:
    sem = asyncio.Semaphore(2)
    ativas = 0
    pico = 0

    async def chamar(n: int) -> int:
        nonlocal ativas, pico
        async with sem:
            ativas += 1
            pico = max(pico, ativas)
            await asyncio.sleep(0)
            ativas -= 1
            return n * 10

    resultados = await asyncio.gather(*(chamar(n) for n in range(6)))
    print(resultados)
    print("pico:", pico)


asyncio.run(principal())
```

```output
[0, 10, 20, 30, 40, 50]
pico: 2
```

```notes
5 = "Duas vagas."
11 = "A sexta tarefa só entra quando uma sai."
13 = "Anota quantas estavam dentro ao mesmo tempo."
20 = "Nunca acima do limite."
```

## fila_limitada.py

```python
import asyncio


async def principal() -> None:
    fila: asyncio.Queue[str] = asyncio.Queue(maxsize=2)
    await fila.put("a")
    await fila.put("b")
    print("cheia:", fila.full())
    terceira = asyncio.create_task(fila.put("c"))
    await asyncio.sleep(0)
    print("terceira pronta:", terceira.done())
    print("saiu", await fila.get())
    await terceira
    print("terceira pronta:", terceira.done(), "tamanho:", fila.qsize())


asyncio.run(principal())
```

```output
cheia: True
terceira pronta: False
saiu a
terceira pronta: True tamanho: 2
```

```notes
5 = "Cabem dois itens."
9 = "O terceiro `put` precisa esperar."
11 = "Ainda esperando: a fila está cheia."
13 = "Uma vaga livre deixa o produtor seguir."
```

## incidente_fila.log

{{quiz:c4-incident-1}}

# Extra: desligamento limpo

- Pare de aceitar trabalho novo, termine o que está em andamento e cancele o resto.
- `gather(..., return_exceptions=True)` espera todas as tarefas canceladas.
- `Queue.join()` espera até todo item estar pronto.

## ideia.md

```md
# Extra: desligamento limpo
- Um serviço parado de repente deixa trabalho pela metade. Desligue em etapas.
- Primeiro pare a entrada. Depois deixe os operários terminarem: cada um chama `q.task_done()` por item, e `await q.join()` volta quando tudo está pronto.
- Depois cancele os operários, que esperam num `await q.get()` sem mais nada a fazer.
- Cancelar não espera. Rode `await asyncio.gather(*tasks, return_exceptions=True)` para que todo `finally` tenha rodado antes de o programa acabar.
- Envolva a drenagem em `asyncio.timeout`: um operário que não termina a tempo é cancelado.
- Sem `return_exceptions=True`, o primeiro `CancelledError` é levantado no seu código de desligamento.
- Compare: o servidor do Lambdaria guarda seus limites de taxa em `crates/server/src/limit.rs` e usa `tokio::time::timeout` em `crates/server/src/ws.rs`; as mesmas ideias, em Rust.
- Veja a documentação do Python, "Coroutines and Tasks" (timeouts e cancelamento) e "Queues".
```

```notes
3 = "Espera os itens, não os operários."
5 = "Espera até todo `finally` ter rodado."
6 = "A última defesa contra um operário preso."
```

## desligar.py

```python
import asyncio


async def operario(nome: str, diario: list[str]) -> None:
    try:
        await asyncio.sleep(10)
    finally:
        diario.append(f"{nome} limpou")


async def principal() -> None:
    diario: list[str] = []
    tarefas = [asyncio.create_task(operario(f"o{i}", diario)) for i in range(3)]
    await asyncio.sleep(0)
    for tarefa in tarefas:
        tarefa.cancel()
    resultados = await asyncio.gather(*tarefas, return_exceptions=True)
    print(diario)
    print([type(r).__name__ for r in resultados])


asyncio.run(principal())
```

```output
['o0 limpou', 'o1 limpou', 'o2 limpou']
['CancelledError', 'CancelledError', 'CancelledError']
```

```notes
7 = "Cada operário limpa quando é cancelado."
16 = "Cancelar é só um pedido."
17 = "Espera todos, sem levantar erro."
19 = "Cada resultado é o próprio cancelamento."
```

## drenar.py

```python
import asyncio


async def operario(fila: asyncio.Queue[int], feitos: list[int]) -> None:
    while True:
        item = await fila.get()
        feitos.append(item * item)
        fila.task_done()


async def principal() -> None:
    fila: asyncio.Queue[int] = asyncio.Queue()
    feitos: list[int] = []
    operarios = [asyncio.create_task(operario(fila, feitos)) for _ in range(2)]
    for n in range(1, 5):
        fila.put_nowait(n)
    await fila.join()
    for o in operarios:
        o.cancel()
    await asyncio.gather(*operarios, return_exceptions=True)
    print(sorted(feitos))
    print([o.cancelled() for o in operarios])


asyncio.run(principal())
```

```output
[1, 4, 9, 16]
[True, True]
```

```notes
8 = "Marca o item como terminado."
17 = "Volta quando todo item foi marcado."
19 = "Agora os operários ociosos podem ser cancelados."
22 = "Os dois terminaram por cancelamento."
```

## incidente_deploy.log

{{quiz:c5-incident-1}}
