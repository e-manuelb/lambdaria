+++
title = "Threads e o GIL"
npc = "Mestra Iolanda Trama"
hello = [
  "Puxe um fio e o pano todo se mexe. Aqui eu conto cada thread, e nenhuma pode adivinhar.",
  "Hoje você inicia threads e espera por elas, descobre o que o GIL deixa mesmo que elas façam, conserta uma condição de corrida com uma trava e passa o trabalho por uma fila.",
]
after = "Bem tecido. Dê join antes de ler, deixe o trabalho de CPU fora das threads, trave toda atualização compartilhada e deixe a fila carregar o trabalho."

[techniques.join-before-reading-results]
name = "Dê join nas threads antes de ler os resultados"
desc = "O resultado de uma thread só existe depois que ela termina. Chame `join()` em cada thread, leia o que elas escreveram e imprima numa ordem fixa, em vez de imprimir de dentro das threads."

[techniques.threads-for-waiting-not-computing]
name = "Threads para E/S, processos para CPU"
desc = "Uma thread que espera larga o GIL, e as esperas se sobrepõem. Cálculo em Python puro segura o GIL, e mais threads não dão velocidade: use processos ou um build free-threaded."

[techniques.lock-around-shared-updates]
name = "Uma `Lock` em volta das atualizações compartilhadas"
desc = "`contador += 1` é ler, somar e escrever. Ponha todo ler-modificar-escrever de dado compartilhado em `with trava:`, com uma trava só para todas as threads que o tocam."

[techniques.queue-between-producer-and-consumer]
name = "Uma `Queue` entre produtor e consumidor"
desc = "Passe o trabalho por uma `queue.Queue` em vez de uma lista compartilhada. Ela faz a própria trava, mantém a ordem, e uma sentinela ou um `Event` avisa o consumidor para parar."
+++

# Threads: start e join

- `Thread` constrói, `start()` executa, `join()` espera.
- Um resultado só é seguro de ler depois do `join()`.
- Uma thread que falha não avisa quem a chamou.

## ideia.md

```md
# Threads: start e join
- `threading.Thread(target=fn, args=(...))` constrói uma thread. `start()` a inicia, e `join()` espera até ela terminar.
- As threads compartilham a memória do programa, então uma thread pode escrever numa lista que a thread principal possui.
- Leia um resultado só depois do `join()`. Antes dele, a thread talvez ainda não tenha escrito nada.
- Não imprima de várias threads. Dê a cada thread a sua vaga, dê join em todas e imprima na ordem das vagas.
- Uma exceção que ninguém captura dentro de uma thread termina só aquela thread. O `join()` volta normalmente.
- Compare: em Rust, o `join` devolve a quem chamou o resultado da thread, ou o panic dela. Veja o mestre da trilha Rust `rust-threads-send-sync`.
- Veja a documentação do Python, "threading".
```

```notes
3 = "A thread escreve onde a thread principal enxerga: esse é o uso e também o perigo."
4 = "Sem `join()` ainda, não há garantia de que o resultado esteja lá."
5 = "As vagas mantêm a ordem fixa, qualquer que seja a thread que termine primeiro."
```

## buscar_todos.py

```python
import threading


def preparar(item, vaga, resultados):
    resultados[vaga] = f"{item}: pronto"


itens = ["corda", "lampada", "mapa"]
resultados = [None] * len(itens)
threads = []
for vaga, item in enumerate(itens):
    thread = threading.Thread(target=preparar, args=(item, vaga, resultados))
    thread.start()
    threads.append(thread)

for thread in threads:
    thread.join()

for linha in resultados:
    print(linha)
print(sum(t.is_alive() for t in threads), "threads ainda rodando")
```

```output
corda: pronto
lampada: pronto
mapa: pronto
0 threads ainda rodando
```

```notes
5 = "Cada thread escreve na sua vaga, então duas threads nunca tocam o mesmo lugar."
12 = "`target` é a função e `args` os argumentos dela. Nada roda ainda."
13 = "`start()` inicia a thread."
17 = "`join()` espera até a thread terminar. Leia `resultados` só depois dele."
20 = "O print acontece aqui, na ordem das vagas, e a velocidade nunca muda a saída."
```

## erro_na_thread.py

```python
import threading

capturados = []


def registrar(args):
    capturados.append((args.thread.name, args.exc_type.__name__, str(args.exc_value)))


threading.excepthook = registrar


def arriscada():
    raise ValueError("lampiao quebrou")


operaria = threading.Thread(target=arriscada, name="operaria-1")
operaria.start()
operaria.join()
print("join voltou normalmente")
print(capturados)
```

```output
join voltou normalmente
[('operaria-1', 'ValueError', 'lampiao quebrou')]
```

```notes
10 = "`excepthook` roda na thread que falhou. Por padrão imprime um traceback no stderr."
14 = "Esse erro termina a thread operária, não o programa."
19 = "`join()` volta como se tudo tivesse dado certo: quem chamou não é avisado."
```

## incidente_resultados.log

{{quiz:c1-incident-1}}

# O GIL: E/S e CPU

- O GIL deixa uma thread por vez executar bytecode Python.
- Uma thread que espera larga o GIL, e as esperas se sobrepõem.
- Cálculo em Python puro não acelera com threads.

## ideia.md

```md
# O GIL: E/S e CPU
- O CPython tem uma trava global do interpretador, o GIL: só uma thread executa bytecode Python a cada instante.
- Pede-se à thread que roda que passe a trava adiante depois de um intervalo de troca, 5 ms por padrão (`sys.getswitchinterval()`).
- Uma thread que espera num sleep, num socket, numa trava ou numa fila larga o GIL enquanto espera, e as outras threads rodam.
- Trabalho limitado por E/S passa quase todo o tempo esperando. Threads ajudam, porque as esperas se sobrepõem.
- Trabalho limitado por CPU passa o tempo calculando em Python. Oito tarefas de um milhão de passos continuam sendo oito milhões de passos, um depois do outro: oito threads não ganham nada.
- Para trabalho de CPU use processos (um mestre adiante), ou um build free-threaded (o capítulo extra).
- Veja a documentação do Python, "Glossary", global interpreter lock.
```

```notes
2 = "Só uma thread segura o GIL de cada vez. As outras esperam a vez."
4 = "Uma thread bloqueada não roda Python, então não precisa da trava."
7 = "Cada processo tem o seu GIL."
```

## revezamento.py

```python
import sys
import threading

print(sys.getswitchinterval())
sys.setswitchinterval(0.01)
print(sys.getswitchinterval())

portao = threading.Barrier(4)
chegaram = []


def esperar_no_portao(nome):
    chegaram.append(nome)
    portao.wait()


threads = [threading.Thread(target=esperar_no_portao, args=(n,)) for n in "abcd"]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
print(sorted(chegaram), "passaram juntas pelo portao")
```

```output
0.005
0.01
['a', 'b', 'c', 'd'] passaram juntas pelo portao
```

```notes
4 = "Depois desse tempo, em segundos, pede-se à thread em execução que largue o GIL."
14 = "Uma thread bloqueada aqui não segura o GIL, então as outras ainda rodam."
22 = "A barreira só abre quando quatro threads esperam ao mesmo tempo."
```

## incidente_redimensiona.log

{{quiz:c2-incident-1}}

# Condições de corrida e Lock

- `contador += 1` são várias instruções.
- Uma troca de thread entre elas perde uma atualização.
- `with trava:` deixa passar uma thread por vez.

## ideia.md

```md
# Condições de corrida e Lock
- `contador += 1` é uma linha, mas o `dis` mostra que ela lê o valor, soma um e o escreve de volta: instruções separadas.
- Uma troca de thread pode cair entre a leitura e a escrita. Duas threads leem 7 e as duas escrevem 8: uma atualização se perde.
- Se isso acontece depende de tempo, versão e carga. Um programa pode passar nos testes por meses e falhar em produção. Raciocine sobre a corrida: não conte com imprimi-la.
- Uma `Lock` deixa entrar num bloco uma thread por vez. `with trava:` a pega e sempre a solta, até num erro.
- Toda thread que toca o valor compartilhado deve usar a mesma trava, inclusive nas leituras que alimentam uma escrita.
- Mantenha o bloco travado curto: sem E/S e sem espera dentro dele.
- O GIL não torna o `+=` seguro. Veja a documentação do Python, "threading", Lock Objects.
```

```notes
2 = "Ler, somar, escrever: três passos que outra thread pode separar."
3 = "A atualização perdida é explicada, não impressa: ela não aparece em toda execução."
5 = "`with` solta a trava em todo caminho, como no mestre de gerenciadores de contexto."
6 = "Duas travas diferentes não protegem nada uma da outra."
```

## passos.py

```python
import dis

contador = 0


def somar():
    global contador
    contador += 1


dis.dis(somar)
```

```output
  6           RESUME                   0

  8           LOAD_GLOBAL              0 (contador)
              LOAD_SMALL_INT           1
              BINARY_OP               13 (+=)
              STORE_GLOBAL             0 (contador)
              LOAD_COMMON_CONSTANT     7 (None)
              RETURN_VALUE
```

```notes
8 = "Uma linha de código, mas ler, somar e escrever são instruções separadas."
11 = "`dis.dis` imprime o bytecode da função: o que o interpretador executa."
```

## com_trava.py

```python
import threading

contador = 0
trava = threading.Lock()


def somar_varias(vezes):
    global contador
    for _ in range(vezes):
        with trava:
            contador += 1


threads = [threading.Thread(target=somar_varias, args=(10_000,)) for _ in range(4)]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
print(contador)
```

```output
40000
```

```notes
4 = "Uma trava, compartilhada por toda thread que toca `contador`."
10 = "Só uma thread por vez passa dessa linha. As outras esperam."
11 = "Ler, somar e escrever agora acontecem sem outra thread no meio."
19 = "Sempre 40000: quatro threads, 10 000 atualizações cada."
```

## armadilha_sem_trava.py

{{quiz:c3-trap-1}}

## incidente_perdidas.log

{{quiz:c3-incident-1}}

# Queue e Event

- `queue.Queue` passa trabalho entre threads e se trava sozinha.
- `get()` espera enquanto a fila está vazia.
- Uma sentinela ou um `Event` avisa o consumidor para parar.

## ideia.md

```md
# Queue e Event
- `queue.Queue` é uma fila, primeiro a entrar, primeiro a sair, entre threads. Ela faz a própria trava: `put` adiciona, `get` retira.
- `get()` espera enquanto a fila está vazia. Produtores e consumidores conversam por ela, em vez de dividir uma lista.
- Para parar um consumidor, ponha na fila uma sentinela como `None`, ou use um `threading.Event`.
- `parar.set()` vira um `Event` para toda thread que confere `parar.is_set()`. Junte-o a `get(timeout=...)` para o laço acordar e conferir.
- `task_done()` marca um item como tratado, e `join()` na fila espera até todo item estar feito.
- Compare: o servidor do Lambdaria dá a cada sala uma task que é dona do estado e recebe mensagens numa caixa de entrada (ADR 010, `crates/server/src/room.rs`). É a mesma ideia, em Rust.
- Veja a documentação do Python, "queue".
```

```notes
2 = "Nenhuma trava sua é preciso em volta de `put` e `get`."
3 = "Um `get()` bloqueado é o motivo comum de um operário nunca sair."
5 = "Acordar por timeout deixa a thread perceber o evento."
```

## esteira.py

```python
import queue
import threading

tarefas = queue.Queue()
quadrados = []


def produtor():
    for n in range(1, 6):
        tarefas.put(n)
    tarefas.put(None)


def consumidor():
    while True:
        n = tarefas.get()
        if n is None:
            break
        quadrados.append(n * n)


operarios = [threading.Thread(target=produtor), threading.Thread(target=consumidor)]
for operario in operarios:
    operario.start()
for operario in operarios:
    operario.join()
print(quadrados)
```

```output
[1, 4, 9, 16, 25]
```

```notes
10 = "`put` adiciona no fim. A fila faz a própria trava."
11 = "`None` é a sentinela: nada mais vem por aí."
16 = "`get` espera quando a fila está vazia, e devolve os itens na ordem em que foram postos."
18 = "A sentinela termina o laço, e com ele a thread."
27 = "Um produtor e um consumidor mantêm a ordem: primeiro a entrar, primeiro a sair."
```

## parar_evento.py

```python
import queue
import threading

caixa = queue.Queue()
parar = threading.Event()
tratados = []


def operario():
    while not parar.is_set():
        try:
            nome = caixa.get(timeout=0.05)
        except queue.Empty:
            continue
        tratados.append(nome.upper())
        caixa.task_done()


thread = threading.Thread(target=operario)
thread.start()
for nome in ["ana", "bia", "caio"]:
    caixa.put(nome)
caixa.join()
parar.set()
thread.join()
print(tratados, thread.is_alive())
```

```output
['ANA', 'BIA', 'CAIO'] False
```

```notes
10 = "O laço confere o evento antes de cada volta."
12 = "Depois de 0.05 s sem nada para retirar, `get` levanta `Empty` e o laço confere `parar` de novo."
16 = "Avisa a fila que esse item foi totalmente tratado."
23 = "`join()` numa fila espera até todo item posto ser marcado como feito."
24 = "`set()` vira o evento para toda thread que o observa."
```

## incidente_travado.log

{{quiz:c4-incident-1}}

# Extra: CPython free-threaded

- Um build free-threaded roda sem o GIL.
- A PEP 703 o tornou possível e a PEP 779 o tornou suportado.
- Travas e filas continuam necessárias.

## ideia.md

```md
# Extra: CPython free-threaded
- A PEP 703 tornou o GIL opcional, e a PEP 779 tornou o build free-threaded oficialmente suportado (Python 3.14).
- É um build à parte, com interpretador próprio. `sys._is_gil_enabled()` diz se o GIL está ligado, e `Py_GIL_DISABLED` diz qual build é.
- Nesse build as threads executam Python em vários núcleos ao mesmo tempo, e as threads de CPU finalmente podem acelerar.
- Seu código mantém as regras. Uma corrida que o GIL escondia por sorte pode aparecer ali, então travas e filas ficam.
- Um módulo de extensão que não declara suporte pode religar o GIL quando é importado.
- O Python destas lições é o build usual: os exemplos rodam com o GIL.
- Veja a documentação do Python, "Python support for free threading", e a PEP 703.
```

```notes
3 = "A pergunta vai ao interpretador em execução, não à máquina."
5 = "Sem GIL não quer dizer sem corridas: só tira uma máscara."
7 = "Por isso os exemplos mostram o que este build responde."
```

## compilacao.py

```python
import sys
import sysconfig

print("GIL ligado:", sys._is_gil_enabled())
print("build free-threaded:", sysconfig.get_config_var("Py_GIL_DISABLED"))
print(sys.version_info[:2])
```

```output
GIL ligado: True
build free-threaded: 0
(3, 15)
```

```notes
4 = "`sys._is_gil_enabled()` diz se o GIL está ligado neste interpretador em execução."
5 = "O valor é 1 num build free-threaded e 0 no usual."
```

## gil_desligado.py

```python
import subprocess
import sys

resultado = subprocess.run(
    [sys.executable, "-X", "gil=0", "-c", "print('iniciou')"],
    capture_output=True,
    text=True,
)
print("falhou:", resultado.returncode != 0)
print("stdout:", repr(resultado.stdout))
print(resultado.stderr.splitlines()[0])
```

```output
falhou: True
stdout: ''
Fatal Python error: config_read_gil: Disabling the GIL is not supported by this build
```

```notes
5 = "`-X gil=0` pede a um novo interpretador que rode sem o GIL."
11 = "O build usual se recusa a iniciar com essa opção, e diz isso."
```
