+++
title = "WebSockets e middleware"
npc = "Mestra Cordélia Fiação"
hello = [
  "Silêncio, por favor. Cada fio deste salão fica aberto até alguém desligar, e eu conto todos. Um fio esquecido é um vazamento, e vazamento não avisa que chegou.",
  "Hoje você monta o lado ao vivo de um serviço: sockets que falam nos dois sentidos, salas que se limpam sozinhas, middleware que nunca escreve um segredo no log e um limite para quem fala demais.",
]
after = "Bem ligado. Tire cada socket da sala quando ele sair, mantenha segredos fora dos logs e deixe um balde de fichas frear quem grita."

[techniques.remove-socket-on-disconnect]
name = "Tire o socket ao desconectar"
desc = "Ponha o socket na sala depois do `accept` e tire-o num bloco `finally`, para que uma desconexão ou um erro sempre o remova. Um socket que fica no conjunto vaza memória e quebra o próximo broadcast."

[techniques.no-secrets-in-request-logs]
name = "Sem segredos nos logs de requisição"
desc = "Registre método, caminho, status e um id da requisição, e oculte `Authorization`, cookies e chaves de API pelo nome. Uma linha de log é copiada, pesquisada e guardada por meses, então um token escrito ali é um token vazado."

[techniques.token-bucket-rate-limit]
name = "Limite com balde de fichas"
desc = "Mantenha um balde de fichas que se enche com o tempo. Cada requisição pega uma, e balde vazio responde 429. Receba o relógio como parâmetro, para o teste mexer no tempo sem dormir."

+++

# Um endpoint WebSocket, testado no mesmo processo

- `@app.websocket` transforma uma função num endpoint de socket.
- `accept`, `receive` e `send` levam mensagens nos dois sentidos.
- O `TestClient` abre um socket no mesmo processo.

## ideia.md

```md
# Um endpoint WebSocket
- `@app.websocket("/caminho")` registra uma função que recebe um `WebSocket`. Nada flui até você chamar `await ws.accept()`.
- `receive_text`, `receive_json`, `send_text` e `send_json` levam uma mensagem por chamada. A conexão fica aberta até alguém fechar.
- Quando o cliente sai, o próximo `receive` levanta `WebSocketDisconnect`, e o `code` diz o motivo. 1000 é um fechamento normal.
- `await ws.close(code=..., reason=...)` encerra a conexão pelo servidor. Códigos a partir de 4000 são seus para definir.
- `cliente.websocket_connect("/caminho")` abre um socket no mesmo processo, sem servidor e sem porta. Use num bloco `with`.
```

```notes
2 = "Nada flui antes do accept."
3 = "Uma mensagem por chamada, em ordem."
4 = "Um cliente que sai vira exceção."
5 = "O servidor fecha e diz o motivo."
6 = "Um bloco with, como um arquivo."
```

## eco.py

```python
from fastapi import FastAPI, WebSocket
from fastapi.testclient import TestClient

app = FastAPI()


@app.websocket("/eco")
async def eco(ws: WebSocket) -> None:
    await ws.accept()
    texto = await ws.receive_text()
    await ws.send_text(f"voce disse: {texto}")
    dados = await ws.receive_json()
    await ws.send_json({"recebi": dados, "chaves": sorted(dados)})


cliente = TestClient(app)
with cliente.websocket_connect("/eco") as ws:
    ws.send_text("ola")
    print(ws.receive_text())
    ws.send_json({"heroi": "ana", "nivel": 7})
    print(ws.receive_json())
```

```output
voce disse: ola
{'recebi': {'heroi': 'ana', 'nivel': 7}, 'chaves': ['heroi', 'nivel']}
```

```notes
9 = "O aperto de mão: o cliente espera por ele."
10 = "Espera uma mensagem de texto."
13 = "Um dict sai como JSON."
17 = "O bloco with abre e fecha o socket."
18 = "O cliente tem os mesmos verbos."
```

## desconexao.py

```python
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from fastapi.testclient import TestClient

app = FastAPI()
eventos: list[str] = []


@app.websocket("/ouvir")
async def ouvir(ws: WebSocket) -> None:
    await ws.accept()
    try:
        while True:
            texto = await ws.receive_text()
            eventos.append(f"recebi {texto}")
    except WebSocketDisconnect as exc:
        eventos.append(f"saiu com codigo {exc.code}")


@app.websocket("/vip")
async def vip(ws: WebSocket) -> None:
    await ws.accept()
    await ws.send_text("bem-vinda")
    await ws.close(code=4001, reason="so para vip")


cliente = TestClient(app)
with cliente.websocket_connect("/ouvir") as ws:
    ws.send_text("a")
    ws.send_text("b")
print(eventos)

with cliente.websocket_connect("/vip") as ws:
    print(ws.receive_text())
    try:
        ws.receive_text()
    except WebSocketDisconnect as exc:
        print(exc.code, exc.reason)
```

```output
['recebi a', 'recebi b', 'saiu com codigo 1000']
bem-vinda
4001 so para vip
```

```notes
12 = "Repete até o cliente sair."
15 = "Um cliente que sai encerra a espera com uma exceção."
16 = "O código 1000 é um fechamento normal."
23 = "O servidor fecha com um código seu."
30 = "Até aqui as duas mensagens e o fechamento foram vistos."
37 = "O cliente vê o código e o motivo."
```


# Salas e desconexões

- Uma sala é um conjunto de sockets.
- O broadcast envia a cada um.
- O `finally` tira o socket, sempre.

## ideia.md

```md
# Salas e desconexões
- Uma sala é um conjunto de sockets. Ponha o socket depois do `accept` e repita `receive_text` enquanto o cliente ficar.
- Para transmitir, envie a cada socket em sequência. Percorra `list(sala)`, porque um tratador pode mudar o conjunto nesse meio tempo.
- Tire o socket no `finally`. Um fechamento normal levanta `WebSocketDisconnect`, mas uma queda ou um envio que falha deixa a mesma bagunça.
- Um socket que fica no conjunto depois de o cliente ir embora é um vazamento: a memória cresce e o próximo envio a ele falha.
- `ws.client_state` diz se um socket ainda está `CONNECTED` ou já `DISCONNECTED`.
```

```notes
2 = "A sala é só um conjunto."
3 = "Uma cópia: o conjunto pode mudar durante o laço."
4 = "Sempre, mesmo depois de uma queda."
5 = "Um vazamento que ninguém vê."
6 = "O estado que um socket largado informa."
```

## sala.py

```python
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from fastapi.testclient import TestClient

app = FastAPI()


class Sala:
    def __init__(self) -> None:
        self.sockets: set[WebSocket] = set()

    async def transmitir(self, texto: str) -> None:
        for ws in list(self.sockets):
            await ws.send_text(texto)


sala = Sala()


@app.websocket("/sala/{nome}")
async def entrar(ws: WebSocket, nome: str) -> None:
    await ws.accept()
    sala.sockets.add(ws)
    await sala.transmitir(f"{nome} entrou")
    try:
        while True:
            texto = await ws.receive_text()
            await sala.transmitir(f"{nome}: {texto}")
    except WebSocketDisconnect:
        pass
    finally:
        sala.sockets.discard(ws)


cliente = TestClient(app)
with cliente.websocket_connect("/sala/ana") as ana:
    print(ana.receive_text())
    with cliente.websocket_connect("/sala/bruno") as bruno:
        print(ana.receive_text())
        print(bruno.receive_text())
        bruno.send_text("oi pessoal")
        print(ana.receive_text())
        print(bruno.receive_text())
        print(len(sala.sockets))
    print(len(sala.sockets))
print(len(sala.sockets))
```

```output
ana entrou
bruno entrou
bruno entrou
bruno: oi pessoal
bruno: oi pessoal
2
1
0
```

```notes
9 = "A sala é só um conjunto."
12 = "Uma cópia, para o conjunto poder mudar."
22 = "Entra depois do accept."
31 = "Fora da sala, aconteça o que acontecer."
43 = "Os dois estão dentro."
44 = "O tratador do Bruno já terminou."
45 = "A Ana também saiu: a sala está vazia."
```

## vazamento.py

```python
from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from fastapi.testclient import TestClient

app = FastAPI()
vazando: set[WebSocket] = set()
limpo: set[WebSocket] = set()


@app.websocket("/vazando")
async def rota_vazando(ws: WebSocket) -> None:
    await ws.accept()
    vazando.add(ws)
    try:
        await ws.receive_text()
    except WebSocketDisconnect:
        pass


@app.websocket("/limpo")
async def rota_limpa(ws: WebSocket) -> None:
    await ws.accept()
    limpo.add(ws)
    try:
        await ws.receive_text()
    except WebSocketDisconnect:
        pass
    finally:
        limpo.discard(ws)


cliente = TestClient(app)
for _ in range(3):
    with cliente.websocket_connect("/vazando"):
        pass
    with cliente.websocket_connect("/limpo"):
        pass
print(len(vazando), len(limpo))
print(sorted({ws.client_state.name for ws in vazando}))
```

```output
3 0
['DISCONNECTED']
```

```notes
12 = "Adicionado e nunca removido."
28 = "Removido até num erro."
37 = "Três sockets mortos ficam no primeiro conjunto."
38 = "Eles ainda dizem desconectado."
```

## incidente_sockets_mortos.log

{{quiz:c2-incident-1}}


# Middleware: ids de requisição e logs seguros

- `@app.middleware` envolve cada requisição.
- Um id de requisição une as linhas.
- Oculte segredos pelo nome.

## ideia.md

```md
# Middleware: ids de requisição e logs seguros
- `@app.middleware("http")` envolve cada requisição. O código antes de `await call_next(request)` vê a requisição, o código depois vê a resposta.
- Um id de requisição une as linhas de uma mesma requisição. Reuse o cabeçalho `x-id-requisicao` quando quem chamou enviou um, senão crie um id novo.
- Guarde-o em `request.state` para a rota, e num cabeçalho da resposta para o cliente.
- Uma linha de log é copiada, pesquisada e guardada por meses. Registre método, caminho, status e o id.
- Nunca registre `Authorization`, cookies ou chaves de API, e nunca despeje todos os cabeçalhos. Oculte pelo nome, a partir de um conjunto que você controla.
```

```notes
2 = "Antes e depois da rota."
3 = "Reuse o id de quem chamou ou crie um."
4 = "A rota lê o id daqui."
5 = "Meses de cópias: registre pouco."
6 = "Oculte pelo nome, num conjunto seu."
```

## id_requisicao.py

```python
import itertools

from fastapi import FastAPI, Request
from fastapi.testclient import TestClient

app = FastAPI()
contador = itertools.count(1)


@app.middleware("http")
async def por_id(request: Request, call_next):
    id_req = request.headers.get("x-id-requisicao") or f"req-{next(contador)}"
    request.state.id_req = id_req
    resposta = await call_next(request)
    resposta.headers["x-id-requisicao"] = id_req
    return resposta


@app.get("/ping")
def ping(request: Request) -> dict[str, str]:
    return {"id": request.state.id_req}


cliente = TestClient(app)
primeira = cliente.get("/ping")
print(primeira.headers["x-id-requisicao"], primeira.json())
segunda = cliente.get("/ping")
print(segunda.headers["x-id-requisicao"], segunda.json())
rastreada = cliente.get("/ping", headers={"x-id-requisicao": "do-gateway-7"})
print(rastreada.headers["x-id-requisicao"], rastreada.json())
```

```output
req-1 {'id': 'req-1'}
req-2 {'id': 'req-2'}
do-gateway-7 {'id': 'do-gateway-7'}
```

```notes
12 = "Reuse o id de quem chamou ou crie um."
13 = "A rota lê o id daqui."
14 = "A rota roda dentro desta chamada."
15 = "O cliente recebe o id de volta."
```

## log_seguro.py

```python
import logging

from fastapi import FastAPI, Request
from fastapi.testclient import TestClient

linhas: list[str] = []


class ListaHandler(logging.Handler):
    def emit(self, record: logging.LogRecord) -> None:
        linhas.append(record.getMessage())


log = logging.getLogger("acesso")
log.addHandler(ListaHandler())
log.setLevel(logging.INFO)

CABECALHOS_SECRETOS = {"authorization", "cookie", "x-api-key"}


def cabecalhos_seguros(request: Request) -> dict[str, str]:
    return {
        nome: "[oculto]" if nome in CABECALHOS_SECRETOS else valor
        for nome, valor in sorted(request.headers.items())
        if nome in CABECALHOS_SECRETOS or nome.startswith("x-")
    }


app = FastAPI()


@app.middleware("http")
async def log_acesso(request: Request, call_next):
    resposta = await call_next(request)
    log.info("%s %s %s %s", request.method, request.url.path, resposta.status_code, cabecalhos_seguros(request))
    return resposta


@app.get("/eu")
def eu() -> dict[str, str]:
    return {"nome": "ana"}


cliente = TestClient(app)
cliente.get("/eu", headers={"authorization": "Bearer abc123", "x-rastro": "t-1"})
print(linhas[0])
```

```output
GET /eu 200 {'authorization': '[oculto]', 'x-rastro': 't-1'}
```

```notes
18 = "Nomes em minúsculas, como o Starlette entrega."
23 = "O valor secreto nunca chega ao log."
25 = "Só estes cabeçalhos são listados."
35 = "Uma linha por requisição, depois da resposta."
```

## armadilha_log_autorizacao.py

{{quiz:c3-trap-1}}

## incidente_token_no_log.log

{{quiz:c3-incident-1}}


# Um limite de taxa e o tamanho da mensagem

- Um balde de fichas se enche com o tempo.
- Balde vazio responde 429.
- Feche o socket que envia demais.

## ideia.md

```md
# Um limite de taxa e o tamanho da mensagem
- Um balde de fichas guarda até `capacidade` fichas e se enche a um ritmo constante. Cada requisição pega uma ficha, e sem nenhuma a resposta é 429.
- Um balde cheio permite uma rajada, e o ritmo de reposição define a velocidade no longo prazo.
- Receba o relógio como parâmetro. O teste mexe num relógio falso e confere o resultado, sem `sleep`.
- Uma dependência em `dependencies=[Depends(limite)]` roda antes da rota e levanta `HTTPException(429)` quando o balde está vazio.
- Num WebSocket, confira o tamanho de cada mensagem e feche com o código 1009 antes de usá-la.
```

```notes
2 = "Uma rajada é permitida, depois manda o ritmo."
3 = "Um balde cheio é uma rajada."
4 = "Um relógio falso mantém o teste rápido."
5 = "Roda antes da rota."
6 = "1009 quer dizer mensagem grande demais."
```

## balde.py

```python
from collections.abc import Callable

from fastapi import Depends, FastAPI, HTTPException
from fastapi.testclient import TestClient


class BaldeDeFichas:
    def __init__(self, capacidade: int, por_segundo: float, relogio: Callable[[], float]) -> None:
        self.capacidade = capacidade
        self.por_segundo = por_segundo
        self.relogio = relogio
        self.fichas = float(capacidade)
        self.ultimo = relogio()

    def pegar(self) -> bool:
        agora = self.relogio()
        self.fichas = min(self.capacidade, self.fichas + (agora - self.ultimo) * self.por_segundo)
        self.ultimo = agora
        if self.fichas >= 1:
            self.fichas -= 1
            return True
        return False


agora = [0.0]
balde = BaldeDeFichas(capacidade=3, por_segundo=1.0, relogio=lambda: agora[0])


def limite() -> None:
    if not balde.pegar():
        raise HTTPException(status_code=429, detail="mais devagar")


app = FastAPI()


@app.get("/rolar", dependencies=[Depends(limite)])
def rolar() -> dict[str, str]:
    return {"resultado": "ok"}


cliente = TestClient(app)
print([cliente.get("/rolar").status_code for _ in range(5)])
agora[0] = 2.0
print([cliente.get("/rolar").status_code for _ in range(3)])
agora[0] = 100.0
print([cliente.get("/rolar").status_code for _ in range(4)])
```

```output
[200, 200, 200, 429, 429]
[200, 200, 429]
[200, 200, 200, 429]
```

```notes
12 = "Começa cheio: uma rajada é permitida."
17 = "Repõe pelo tempo decorrido, nunca acima da capacidade."
19 = "Precisa de uma ficha inteira."
26 = "O relógio é injetado: aqui, um falso."
31 = "Balde vazio, então 429."
37 = "A checagem roda antes da rota."
44 = "Dois segundos depois, duas fichas voltaram."
46 = "Uma espera longa enche até a capacidade, não além."
```

## limite_tamanho.py

```python
from fastapi import FastAPI, WebSocket
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

MAX_CARACTERES = 20

app = FastAPI()


@app.websocket("/conversa")
async def conversa(ws: WebSocket) -> None:
    await ws.accept()
    while True:
        texto = await ws.receive_text()
        if len(texto) > MAX_CARACTERES:
            await ws.close(code=1009, reason="mensagem grande demais")
            return
        await ws.send_text(f"ok {len(texto)}")


cliente = TestClient(app)
with cliente.websocket_connect("/conversa") as ws:
    ws.send_text("curta")
    print(ws.receive_text())
    ws.send_text("x" * MAX_CARACTERES)
    print(ws.receive_text())
    ws.send_text("x" * (MAX_CARACTERES + 1))
    try:
        ws.receive_text()
    except WebSocketDisconnect as exc:
        print(exc.code, exc.reason)
```

```output
ok 5
ok 20
1009 mensagem grande demais
```

```notes
15 = "Conferido antes de usar a mensagem."
16 = "1009 quer dizer mensagem grande demais."
25 = "Exatamente no limite ainda passa."
```

## incidente_enxurrada.log

{{quiz:c4-incident-1}}


# Extra: ciclo de vida e clientes lentos

- O `lifespan` roda código na partida e no desligamento.
- O `with TestClient` o inicia.
- Um socket lento pode travar um broadcast.

## ideia.md

```md
# Extra: ciclo de vida e clientes lentos
- `FastAPI(lifespan=...)` recebe um gerenciador de contexto assíncrono: o código antes do `yield` roda na partida, o código depois dele no desligamento.
- `with TestClient(app) as cliente:` roda o lifespan. Sem o `with`, ele não roda.
- No desligamento, feche os sockets ainda abertos com o código 1001 ("saindo"), para os clientes saberem que devem reconectar.
- Enviar aos sockets um depois do outro deixa um cliente lento segurar o broadcast inteiro.
- Envie a todos de uma vez com `asyncio.gather`, ponha um prazo em cada envio com `asyncio.wait_for` e descarte os sockets que estouram o prazo.
```

```notes
2 = "Antes do yield é partida, depois é desligamento."
3 = "Só o bloco with o executa."
4 = "O 1001 avisa que o servidor está saindo."
5 = "Cada envio espera o anterior."
6 = "Sockets lentos são descartados, não esperados."
```

## ciclo_de_vida.py

```python
from contextlib import asynccontextmanager

from fastapi import FastAPI, WebSocket
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

eventos: list[str] = []


@asynccontextmanager
async def ciclo(app: FastAPI):
    app.state.sockets = set()
    eventos.append("partida")
    yield
    eventos.append(f"desligamento com {len(app.state.sockets)} abertos")


app = FastAPI(lifespan=ciclo)


@app.websocket("/ao-vivo")
async def ao_vivo(ws: WebSocket) -> None:
    await ws.accept()
    app.state.sockets.add(ws)
    try:
        await ws.receive_text()
    except WebSocketDisconnect:
        pass
    finally:
        app.state.sockets.discard(ws)


eventos.append("antes do cliente")
with TestClient(app) as cliente:
    eventos.append("cliente pronto")
    with cliente.websocket_connect("/ao-vivo") as ws:
        ws.send_text("oi")
eventos.append("depois do cliente")
print(eventos)
```

```output
['antes do cliente', 'partida', 'cliente pronto', 'desligamento com 0 abertos', 'depois do cliente']
```

```notes
12 = "Partida: monta o estado compartilhado."
14 = "O que vem antes roda na partida, o que vem depois no desligamento."
15 = "Roda quando o app para."
34 = "O bloco with inicia o lifespan."
38 = "O desligamento já rodou."
```

## cliente_lento.py

```python
import asyncio


class SocketFalso:
    def __init__(self, nome: str, atraso: float) -> None:
        self.nome = nome
        self.atraso = atraso
        self.recebidos: list[str] = []

    async def send_text(self, texto: str) -> None:
        await asyncio.sleep(self.atraso)
        self.recebidos.append(texto)


async def transmitir_em_fila(sockets: list[SocketFalso], texto: str) -> None:
    for ws in sockets:
        await ws.send_text(texto)


async def transmitir_com_prazo(sockets: list[SocketFalso], texto: str, prazo: float) -> list[str]:
    async def um(ws: SocketFalso) -> str | None:
        try:
            await asyncio.wait_for(ws.send_text(texto), prazo)
        except TimeoutError:
            return ws.nome
        return None

    resultados = await asyncio.gather(*(um(ws) for ws in sockets))
    return [nome for nome in resultados if nome]


async def principal() -> None:
    sockets = [SocketFalso("lento", 0.5), SocketFalso("rapido", 0.0)]
    inicio = asyncio.get_running_loop().time()
    tarefa = asyncio.create_task(transmitir_em_fila(sockets, "tic"))
    await asyncio.sleep(0.1)
    print("rapido apos 0,1 s:", sockets[1].recebidos)
    await tarefa
    print("levou 0,5 s ou mais:", asyncio.get_running_loop().time() - inicio >= 0.5)

    sockets = [SocketFalso("lento", 0.5), SocketFalso("rapido", 0.0)]
    descartados = await transmitir_com_prazo(sockets, "tic", prazo=0.1)
    print("descartados:", descartados, "rapido:", sockets[1].recebidos, "lento:", sockets[0].recebidos)


asyncio.run(principal())
```

```output
rapido apos 0,1 s: []
levou 0,5 s ou mais: True
descartados: ['lento'] rapido: ['tic'] lento: []
```

```notes
16 = "Cada envio espera o anterior."
23 = "Desiste de um socket depois do prazo."
28 = "Todos os envios rodam juntos."
37 = "O rápido ainda está vazio: espera atrás do lento."
42 = "Um prazo curto: só o lento é descartado."
```

## incidente_cliente_lento.log

{{quiz:c5-incident-1}}
