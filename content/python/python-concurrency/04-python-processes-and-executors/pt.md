+++
title = "Processos e executores"
npc = "Mestra Otilia Garfo"
hello = [
  "Cuidado com as fagulhas. Esta é a oficina onde um trabalhador só nunca basta, e onde o tipo errado de trabalhador é pior que nenhum.",
  "Hoje você aprende a entregar trabalho a um pool de threads ou de processos, a mandá-lo por cima do muro sem quebrar, e a impedir que um serviço lento congele o laço que atende todo mundo.",
]
after = "Bem agrupado. Threads para esperar, processos para calcular, uma guarda em todo pool de processos e só dados simples atravessando o muro."

[techniques.threads-for-io-processes-for-cpu]
name = "Threads para E/S, processos para CPU"
desc = "Trabalho que quase só espera (rede, disco) vai para um `ThreadPoolExecutor`. Trabalho que calcula em Python vai para um `ProcessPoolExecutor`, onde cada worker tem o seu próprio GIL. Dimensione o pool pelos núcleos que você tem."

[techniques.guard-process-pools-with-main]
name = "Proteja pools de processos com __main__"
desc = "Inicie o pool de processos sob `if __name__ == \"__main__\":`. Um worker criado por `spawn` importa o seu arquivo de novo e, sem a guarda, iniciaria um pool próprio."

[techniques.only-picklable-work-crosses-processes]
name = "Só trabalho serializável cruza processos"
desc = "Funções, argumentos e resultados são serializados com `pickle` no caminho. Use funções de nível superior e dados simples. Envie um caminho, não um arquivo aberto, e `partial`, não uma lambda."

[techniques.blocking-work-off-the-loop-with-executors]
name = "Trabalho bloqueante fora do laço, com executores"
desc = "De uma corrotina, `await loop.run_in_executor(...)` ou `await asyncio.to_thread(...)` roda o trabalho bloqueante num pool e deixa o event loop livre."
+++

# Executores: threads e processos

- `concurrent.futures` tem dois pools com uma só API.
- Threads para trabalho que espera, processos para trabalho que calcula.
- `map` mantém a ordem das entradas.

## ideia.md

```md
# Executores: threads e processos
- `concurrent.futures` oferece dois pools com a mesma API: `ThreadPoolExecutor` e `ProcessPoolExecutor`.
- Threads servem para trabalho que espera, como a rede ou o disco. Processos servem para trabalho que calcula em Python: cada um tem o seu interpretador e o seu GIL.
- `pool.map(fn, itens)` devolve os resultados na ordem de `itens`, mesmo quando uma tarefa posterior termina antes.
- `pool.submit(fn, arg)` devolve um `Future` na hora. `future.result()` entrega o valor, ou levanta de novo o erro que a tarefa levantou.
- Saia do pool com um bloco `with`: ele espera todas as tarefas. Largue um future sem lê-lo, e a falha dele nunca aparece.
- Mais workers que núcleos não acelera trabalho de CPU: os workers disputam os mesmos núcleos. `os.process_cpu_count()` diz quantos você tem.
- Veja a documentação do Python, "concurrent.futures".
```

```notes
4 = "`map` devolve na ordem das entradas, termine quem terminar."
7 = "Workers a mais só disputam os mesmos núcleos."
```

## ordem.py

```python
import threading
from concurrent.futures import ThreadPoolExecutor

terminados = []
portao = threading.Event()


def tarefa(nome: str) -> str:
    if nome == "lenta":
        portao.wait(timeout=30)
    terminados.append(nome)
    if nome == "rapida":
        portao.set()
    return nome.upper()


with ThreadPoolExecutor(max_workers=2) as pool:
    resultados = list(pool.map(tarefa, ["lenta", "rapida"]))
print(resultados)
print(terminados)
```

```output
['LENTA', 'RAPIDA']
['rapida', 'lenta']
```

```notes
10 = "A tarefa lenta espera aqui até a rapida terminar."
13 = "A tarefa rapida abre o portao."
18 = "`map` devolve os resultados na ordem das entradas."
20 = "As tarefas terminaram na ordem contraria."
```

## futuros.py

```python
from concurrent.futures import ThreadPoolExecutor


def converter(texto: str) -> int:
    return int(texto)


with ThreadPoolExecutor(max_workers=2) as pool:
    boa = pool.submit(converter, "42")
    ruim = pool.submit(converter, "4x")
    print(boa.result())
    print(type(ruim.exception()).__name__, ruim.done())
    try:
        ruim.result()
    except ValueError as erro:
        print("levantou de novo:", erro)
```

```output
42
ValueError True
levantou de novo: invalid literal for int() with base 10: '4x'
```

```notes
9 = "`submit` devolve um `Future` na hora; um worker roda a chamada."
12 = "A tarefa que falhou não parou o pool. O erro espera no future."
14 = "`result()` levanta o erro de novo, aqui, em quem chamou."
```

## incidente_processos.log

{{quiz:c1-incident-1}}

# Processos para trabalho de CPU

- Um processo tem a sua própria memória.
- Argumentos e resultados cruzam como bytes serializados.
- Inicie o pool sob a guarda `__main__`.

## ideia.md

```md
# Processos para trabalho de CPU
- Um processo tem a sua própria memória. Um worker que muda uma global muda a sua cópia, e o pai nunca vê.
- Argumentos e resultados cruzam entre processos como bytes: o Python os serializa com `pickle` de um lado e os reconstrói do outro.
- Um método de início diz como um worker nasce. `spawn` inicia um interpretador novo que importa de novo o seu arquivo principal. `fork` copia o pai. `forkserver` faz o fork a partir de um pequeno processo auxiliar.
- O padrão depende do sistema (o Python 3.14 mudou o Linux de `fork` para `forkserver`), então escreva código que funcione com `spawn`.
- Por causa dessa importação, ponha tudo o que inicia trabalho sob `if __name__ == "__main__":`. Sem isso, cada worker tentaria iniciar um pool próprio.
- `multiprocessing.get_context("spawn")` escolhe um método pelo nome. Passe-o como `mp_context` ao pool.
- Veja a documentação do Python, "multiprocessing".
```

```notes
5 = "Nunca dependa do método padrão."
6 = "O worker importa o arquivo, mas não roda o bloco guardado."
```

## primos.py

```python
import os
from concurrent.futures import ProcessPoolExecutor

chamadas = 0


def contar_primos(limite: int) -> int:
    global chamadas
    chamadas += 1
    achados = 0
    for n in range(2, limite):
        if all(n % d for d in range(2, int(n**0.5) + 1)):
            achados += 1
    return achados


def outro_processo(pai: int) -> bool:
    return os.getpid() != pai


if __name__ == "__main__":
    with ProcessPoolExecutor(max_workers=2) as pool:
        print(list(pool.map(contar_primos, [10, 100, 1000, 10000])))
        print(pool.submit(outro_processo, os.getpid()).result())
    print("chamadas no pai:", chamadas)
```

```output
[4, 25, 168, 1229]
True
chamadas no pai: 0
```

```notes
9 = "Cada processo worker muda a sua própria cópia de `chamadas`."
21 = "A guarda: um worker criado por `spawn` importa este arquivo e pula o bloco."
25 = "O pai nunca viu mudança alguma."
```

## inicio.py

```python
import multiprocessing as mp
from concurrent.futures import ProcessPoolExecutor

MODO = "lento"


def ler_modo() -> str:
    return MODO


if __name__ == "__main__":
    MODO = "rapido"
    print("pai:", ler_modo())
    contexto = mp.get_context("spawn")
    with ProcessPoolExecutor(max_workers=1, mp_context=contexto) as pool:
        print("filho:", pool.submit(ler_modo).result())
```

```output
pai: rapido
filho: lento
```

```notes
4 = "O valor que toda importação nova deste arquivo enxerga."
12 = "Mudado só dentro da guarda, no pai."
14 = "Pede o método de início `spawn` pelo nome."
16 = "O filho importou o arquivo de novo e nunca rodou a linha 12."
```

## armadilha_sem_guarda.py

{{quiz:c2-trap-1}}

## incidente_contador.log

{{quiz:c2-incident-1}}

# O que não dá para serializar

- O pool serializa toda função, argumento e resultado.
- Uma lambda ou um arquivo aberto não serializa.
- Envie nomes e dados simples, não handles.

## ideia.md

```md
# O que não dá para serializar
- `pickle` transforma um objeto em bytes. Um pool de processos serializa toda função, argumento e resultado que cruza.
- Uma função é serializada pelo nome: o módulo e o próprio nome dela. O outro processo importa o módulo e procura o nome. Por isso só funções de nível superior viajam.
- Uma lambda ou uma função aninhada não tem esse nome: o erro é um `PicklingError`.
- Um arquivo aberto, uma trava, um socket ou uma conexão de banco guarda um handle do sistema operacional: o erro é um `TypeError`, "cannot pickle ...".
- Para consertar: use uma função de nível superior, fixe argumentos com `functools.partial` e envie um caminho ou algumas configurações, para o worker abrir o arquivo ou a conexão por conta própria.
- Nunca reconstrua bytes de uma fonte em que você não confia: isso pode rodar código.
- Veja a documentação do Python, "pickle".
```

```notes
3 = "Procurada pelo nome, como numa importação."
5 = "O traceback nomeia o tipo que falhou."
6 = "O worker constrói o seu próprio handle."
```

## nao_serializa.py

```python
import pickle
import re


def topo(x: int) -> int:
    return x + 1


def fabricar():
    def interna(x: int) -> int:
        return x

    return interna


def mostrar(rotulo: str, coisa: object) -> None:
    try:
        pickle.dumps(coisa)
    except (pickle.PicklingError, TypeError) as erro:
        print(rotulo, type(erro).__name__, re.sub(r"0x[0-9a-f]+", "0x0", str(erro)))
    else:
        print(rotulo, "ok")


mostrar("no topo:", topo)
mostrar("lambda:", lambda x: x)
mostrar("aninhada:", fabricar())
with open(__file__) as arquivo:
    mostrar("arquivo aberto:", arquivo)
```

```output
no topo: ok
lambda: PicklingError Can't pickle <function <lambda> at 0x0>: it's not found as __main__.<lambda>
aninhada: PicklingError Can't pickle local object <function fabricar.<locals>.interna at 0x0>
arquivo aberto: TypeError cannot pickle 'TextIOWrapper' instances
```

```notes
18 = "`pickle.dumps` é o que o pool faz com tudo o que cruza."
20 = "A regex esconde o endereço de memória, que muda a cada execução."
25 = "Uma função de nível superior é serializada pelo nome."
26 = "Uma lambda não tem nome para procurar."
27 = "Uma função aninhada também não é achada pelo nome."
29 = "Um arquivo guarda um handle do sistema operacional."
```

## conserto.py

```python
import pickle
from concurrent.futures import ProcessPoolExecutor
from functools import partial


def escalar(fator: int, x: int) -> int:
    return fator * x


def contar_linhas(caminho: str) -> int:
    with open(caminho) as arquivo:
        return len(arquivo.readlines())


if __name__ == "__main__":
    print(pickle.loads(pickle.dumps(escalar)) is escalar)
    with ProcessPoolExecutor(max_workers=2) as pool:
        print(list(pool.map(partial(escalar, 3), [1, 2, 3])))
        print(pool.submit(contar_linhas, __file__).result())
```

```output
True
[3, 6, 9]
19
```

```notes
16 = "Uma função viaja como nome, e carregá-la acha o mesmo objeto."
18 = "`partial` fixa `fator` num objeto serializável, sem lambda."
19 = "Um caminho é uma string simples. O worker abre o arquivo por conta própria."
```

## incidente_pickle.log

{{quiz:c3-incident-1}}

# Executores dentro do asyncio

- Uma corrotina que bloqueia congela o laço inteiro.
- `run_in_executor` leva a chamada para um pool.
- `asyncio.to_thread` é a forma curta para threads.

## ideia.md

```md
# Executores dentro do asyncio
- `asyncio.run(principal())` roda o laço numa thread só. `await` espera sem bloqueá-lo. Uma chamada que bloqueia, como uma leitura lenta, congela todas as tarefas do laço.
- `await loop.run_in_executor(pool, fn, arg)` roda `fn` num executor e devolve um future que o laço pode aguardar. `None` como pool significa o pool de threads padrão.
- Passe um `ProcessPoolExecutor` para trabalho de CPU. As regras do pickle e a guarda `__main__` valem como antes.
- `run_in_executor` aceita só argumentos posicionais. Use `functools.partial` para levar os demais.
- `await asyncio.to_thread(fn, *args, **kwargs)` é a forma curta para o pool de threads padrão, e aceita argumentos nomeados.
- `asyncio.gather(*tarefas)` roda vários awaitables juntos e devolve os resultados em ordem.
- Compare: o `spawn_blocking` do Tokio tira o trabalho bloqueante das threads assíncronas. É a mesma ideia do `to_thread`.
- Veja a documentação do Python, "asyncio", a seção sobre rodar código bloqueante.
```

```notes
3 = "O laço fica livre enquanto o pool trabalha."
5 = "Só posicionais: argumentos nomeados pedem `partial`."
7 = "A ordem segue as tarefas, não o término."
```

## laco_livre.py

```python
import asyncio
import threading

portao = threading.Event()


def leitura_bloqueante() -> str:
    portao.wait(timeout=30)
    return "dados do disco"


async def principal() -> None:
    laco = asyncio.get_running_loop()
    pendente = laco.run_in_executor(None, leitura_bloqueante)
    await asyncio.sleep(0)
    print("o laco continua livre")
    portao.set()
    print(await pendente)
    print(await asyncio.to_thread(len, "ola"))


asyncio.run(principal())
```

```output
o laco continua livre
dados do disco
3
```

```notes
8 = "Representa uma chamada lenta: não retorna antes de o portao abrir."
14 = "`None` significa o pool de threads padrão do laço."
16 = "Impresso enquanto a chamada bloqueante ainda roda numa thread."
17 = "Só agora a chamada bloqueante pode terminar."
19 = "`to_thread` é a forma curta."
```

## laco_processos.py

```python
import asyncio
from concurrent.futures import ProcessPoolExecutor
from functools import partial


def soma_de_controle(texto: str, rodadas: int) -> int:
    valor = 0
    for _ in range(rodadas):
        for letra in texto:
            valor = (valor * 31 + ord(letra)) % 1_000_003
    return valor


async def principal() -> None:
    laco = asyncio.get_running_loop()
    with ProcessPoolExecutor(max_workers=2) as pool:
        tarefas = [
            laco.run_in_executor(pool, partial(soma_de_controle, palavra, 1000))
            for palavra in ["alfa", "beta"]
        ]
        print(await asyncio.gather(*tarefas))


if __name__ == "__main__":
    asyncio.run(principal())
```

```output
[882354, 905695]
```

```notes
18 = "`run_in_executor` aceita só argumentos posicionais, então `partial` leva `rodadas`."
21 = "`gather` devolve os resultados na ordem das tarefas."
24 = "A guarda de novo: o laço e o pool começam só no pai."
```

## incidente_laco.log

{{quiz:c4-incident-1}}

# Extra: subinterpretadores

- Um subinterpretador é um interpretador dentro do mesmo processo.
- Tem as suas próprias globais e o seu próprio GIL.
- `InterpreterPoolExecutor` os usa como workers.

## ideia.md

```md
# Extra: subinterpretadores
- Um interpretador guarda o estado de um runtime Python: os módulos, as globais, os built-ins. Desde o Python 3.14, o módulo `concurrent.interpreters` (PEP 734) da biblioteca padrão deixa um processo rodar vários.
- Cada interpretador tem o seu próprio GIL, então dois deles podem rodar código Python ao mesmo tempo no mesmo processo, sem iniciar um processo novo.
- `interpreters.create()` cria um. `interp.exec("codigo")` roda um texto de código nele. `interp.call(fn, *args)` roda uma função e devolve o resultado. `interp.close()` o encerra.
- Eles são isolados: uma global definida num não aparece em outro. Um valor que cruza é copiado. `interpreters.create_queue()` cria uma fila feita para passar valores entre eles.
- Um erro na função chamada volta como `interpreters.ExecutionFailed`.
- `InterpreterPoolExecutor` tem a mesma API dos outros executores: cada worker é uma thread que roda o seu próprio interpretador.
- Confira se as bibliotecas de que você precisa funcionam num subinterpretador antes de escolhê-lo: nem todo módulo de extensão funciona ainda.
- Veja a PEP 734 e a documentação do Python, "concurrent.interpreters".
```

```notes
3 = "O GIL próprio é o que permite código Python em paralelo."
5 = "O isolamento é o preço e a segurança."
8 = "Teste primeiro com as suas bibliotecas."
```

## subinterpretador.py

```python
from concurrent import interpreters


def dobro(n: int) -> int:
    return n * 2


def estourar() -> None:
    raise ValueError("entrada ruim")


if __name__ == "__main__":
    interp = interpreters.create()
    interp.exec("total = 5")
    interp.exec("print('dentro:', total)")
    print("no principal:", "total" in globals())
    print(interp.call(dobro, 21))
    try:
        interp.call(estourar)
    except interpreters.ExecutionFailed as erro:
        print(str(erro).splitlines()[0])
    interp.close()
```

```output
dentro: 5
no principal: False
42
ValueError: entrada ruim
```

```notes
13 = "Um interpretador novo no mesmo processo, com globais próprias."
15 = "O nome `total` vive lá e só lá."
16 = "O interpretador principal nunca o recebeu."
17 = "`call` roda uma função lá dentro e devolve o resultado."
20 = "Um erro lá dentro volta como `ExecutionFailed`."
```

## pool_interpretadores.py

```python
from concurrent.futures import InterpreterPoolExecutor


def dobro(n: int) -> int:
    return n * 2


def estourar() -> None:
    raise ValueError("entrada ruim")


if __name__ == "__main__":
    with InterpreterPoolExecutor(max_workers=2) as pool:
        print(list(pool.map(dobro, [1, 2, 3])))
        futuro = pool.submit(estourar)
        erro = futuro.exception()
        print(type(erro).__name__, type(erro.__cause__).__name__)
```

```output
[2, 4, 6]
ValueError ExecutionFailed
```

```notes
13 = "A mesma API dos outros executores, com interpretadores como workers."
17 = "Quem chama recebe o tipo original. A causa é o invólucro do interpretador."
```
