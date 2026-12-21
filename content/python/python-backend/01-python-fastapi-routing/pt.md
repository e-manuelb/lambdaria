+++
title = "HTTP com FastAPI"
npc = "Mestra Rosalinda Roteiro"
hello = [
  "Toc, toc. Todo mundo que entra neste salão quer alguma coisa: uma pontuação, um jogador, uma lista. Meu trabalho é responder a cada batida com a página certa, ou com a recusa certa.",
  "Hoje você monta um serviço pequeno: rotas que leem os parâmetros pelas dicas de tipo, erros que viram códigos de status honestos e verificações compartilhadas que moram num lugar só.",
]
after = "Bem respondido. Deixe as dicas de tipo conferirem a entrada, diga não com um código de status de verdade, guarde as verificações comuns numa dependência só e nunca bloqueie dentro de um `async def`."

[techniques.test-routes-with-testclient]
name = "Teste as rotas com `TestClient`"
desc = "Chame o app no mesmo processo: `TestClient(app).get(\"/caminho\")` roda a rota e devolve uma resposta de verdade, sem servidor e sem porta aberta. Confira o status e o JSON."

[techniques.type-hints-validate-parameters]
name = "Dicas de tipo validam parâmetros"
desc = "Declare `item_id: int` e o FastAPI converte o valor do caminho ou da consulta e responde 422 quando ele não serve. Não converta na mão: `int(valor)` com entrada ruim vira um 500."

[techniques.httpexception-for-client-errors]
name = "`HTTPException` para erros do cliente"
desc = "Quando quem chama erra, faça `raise HTTPException(status_code=404, detail=...)`. A resposta leva o status real. Um tratador que devolve um corpo com o 200 padrão esconde a falha."

[techniques.depends-for-shared-request-logic]
name = "`Depends` para a lógica comum da requisição"
desc = "Ponha a paginação ou a checagem de acesso numa função só e declare-a com `Depends`. Toda rota que a lista roda a checagem, e uma cópia esquecida numa rota não pode deixá-la aberta."

[techniques.no-blocking-calls-in-async-def]
name = "Sem chamadas bloqueantes em `async def`"
desc = "Um endpoint `async def` roda no event loop, então `time.sleep` ou um driver bloqueante trava todas as requisições. Use um `def` comum, que roda numa thread de trabalho, ou uma chamada assíncrona."

+++

# Um app FastAPI e o TestClient

- `@app.get` e `@app.post` transformam uma função numa operação de caminho.
- O valor devolvido vira o corpo JSON.
- O `TestClient` chama o app no mesmo processo.

## ideia.md

```md
# Um app FastAPI e o TestClient
- `app = FastAPI()` é a aplicação. `@app.get("/ping")` registra a função logo abaixo como a resposta de `GET /ping`. `@app.post(...)` faz o mesmo para `POST`.
- O `dict` ou a `list` devolvido vira JSON, e o status é 200 a menos que você diga outro.
- `TestClient(app)` chama o app no mesmo processo, sem servidor e sem porta. `client.get("/ping")` devolve uma resposta com `status_code` e `json()`.
- Um caminho que ninguém registrou responde 404, e um caminho registrado com outro método responde 405.
- Com os pins destas lições, importar o `TestClient` imprime um aviso de depreciação no stderr. Os exemplos mostram só o stdout.
- Veja a documentação do FastAPI, "First Steps" e "Testing".
```

```notes
2 = "O decorador liga um método e um caminho à função."
3 = "O status é 200 por padrão."
4 = "Nenhum servidor roda: a chamada entra direto no app."
5 = "Duas recusas diferentes: sem caminho, método errado."
```

## app_ola.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()
JOGADORES = {1: "Ana", 2: "Bruno"}


@app.get("/ping")
def ping() -> dict[str, str]:
    return {"estado": "ok"}


@app.get("/jogadores/{id_jogador}")
def ler_jogador(id_jogador: int) -> dict[str, object]:
    return {"id": id_jogador, "nome": JOGADORES.get(id_jogador, "desconhecido")}


cliente = TestClient(app)
resposta = cliente.get("/ping")
print(resposta.status_code, resposta.json())
resposta = cliente.get("/jogadores/2")
print(resposta.status_code, resposta.json())
print(resposta.headers["content-type"])
```

```output
200 {'estado': 'ok'}
200 {'id': 2, 'nome': 'Bruno'}
application/json
```

```notes
8 = "Registra `ping` para `GET /ping`."
13 = "`{id_jogador}` é um espaço no caminho."
14 = "O espaço chega como o argumento de mesmo nome."
18 = "O cliente envolve o app. Nenhuma porta é aberta."
20 = "Um dict entra, JSON sai, com status 200."
```

## metodos.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()
pontos: list[int] = []


@app.get("/pontos")
def listar_pontos() -> list[int]:
    return pontos


@app.post("/pontos")
def somar_pontos(valor: int) -> dict[str, int]:
    pontos.append(valor)
    return {"total": len(pontos)}


cliente = TestClient(app)
print(cliente.post("/pontos", params={"valor": 40}).json())
print(cliente.get("/pontos").json())
print(cliente.get("/sumiu").status_code)
print(cliente.delete("/pontos").status_code)
```

```output
{'total': 1}
[40]
404
405
```

```notes
8 = "Um caminho, um método: `GET /pontos`."
13 = "O mesmo caminho com `POST` é outra operação."
20 = "`params` preenche a query string."
22 = "Caminho que não existe: 404."
23 = "O caminho existe, o método não: 405."
```

# Parâmetros de caminho e de consulta

- Um nome no caminho ou um argumento com valor padrão é lido da requisição.
- A dica de tipo converte o valor.
- Um valor que não serve dá 422 antes do seu código rodar.

## ideia.md

```md
# Parâmetros de caminho e de consulta
- Um nome entre chaves no caminho, como `{item_id}`, é um parâmetro de caminho. Qualquer outro argumento da função é um parâmetro de consulta: `?limit=3`.
- A dica de tipo decide o tipo: `item_id: int` transforma o texto `"7"` no número 7.
- Um argumento com valor padrão (`limit: int = 10`) é opcional. Um sem valor padrão é obrigatório.
- Quando o valor não serve para o tipo, o FastAPI responde 422 e nunca roda a sua função. O corpo lista cada problema com o `type`, o `loc` (onde estava) e uma `msg`.
- `Annotated[int, Query(ge=1, le=50)]` põe limites, e `str | None = None` deixa um parâmetro opcional sem valor.
- Veja a documentação do FastAPI, "Path Parameters" e "Query Parameters".
```

```notes
2 = "Caminho ou consulta: quem decide é o texto do caminho."
3 = "A dica é a validação."
5 = "O 422 vem antes da função: entrada ruim fica de fora."
6 = "Os limites moram na assinatura, junto do tipo."
```

## parametros.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()


@app.get("/itens/{id_item}")
def ler_item(id_item: int, limite: int = 10) -> dict[str, int]:
    return {"id_item": id_item, "limite": limite}


cliente = TestClient(app)
print(cliente.get("/itens/7?limite=3").json())
print(cliente.get("/itens/7").json())
resposta = cliente.get("/itens/abc")
print(resposta.status_code)
erro = resposta.json()["detail"][0]
print(erro["type"], erro["loc"])
print(erro["msg"])
```

```output
{'id_item': 7, 'limite': 3}
{'id_item': 7, 'limite': 10}
422
int_parsing ['path', 'id_item']
Input should be a valid integer, unable to parse string as an integer
```

```notes
8 = "`id_item` está no caminho, `limite` está na consulta."
13 = "O texto `7` chega como o número 7."
14 = "Sem `limite`, vale o valor padrão."
15 = "`abc` não é um int: 422."
18 = "O relatório diz onde estava o problema."
```

## consulta.py

```python
from typing import Annotated

from fastapi import FastAPI, Query
from fastapi.testclient import TestClient

app = FastAPI()


@app.get("/busca")
def buscar(
    limite: Annotated[int, Query(ge=1, le=50)] = 10,
    etiqueta: str | None = None,
) -> dict[str, object]:
    return {"limite": limite, "etiqueta": etiqueta}


cliente = TestClient(app)
print(cliente.get("/busca").json())
print(cliente.get("/busca?limite=50&etiqueta=chefe").json())
for url in ("/busca?limite=0", "/busca?limite=51"):
    resposta = cliente.get(url)
    print(resposta.status_code, resposta.json()["detail"][0]["type"])
print(cliente.get("/busca?limite=2.5").json()["detail"][0]["msg"])
```

```output
{'limite': 10, 'etiqueta': None}
{'limite': 50, 'etiqueta': 'chefe'}
422 greater_than_equal
422 less_than_equal
Input should be a valid integer, unable to parse string as an integer
```

```notes
11 = "No mínimo 1 e no máximo 50."
12 = "Opcional, e `None` quando falta."
19 = "Os dois limites são aceitos."
22 = "Fora dos limites dá 422, com a regra quebrada em `type`."
23 = "`2.5` não é um inteiro."
```

## incidente_conversao.log

{{quiz:c2-incident-1}}

# Códigos de status, HTTPException e tratadores

- `raise HTTPException` encerra a rota com um status real.
- `status_code=201` define o status de sucesso.
- Um tratador de exceção transforma o seu próprio erro numa resposta.

## ideia.md

```md
# Códigos de status, HTTPException e tratadores
- `@app.post("/players", status_code=201)` define o status de uma resposta de sucesso: 201 significa criado.
- `raise HTTPException(status_code=404, detail="no such player")` interrompe a rota. Quem chamou recebe esse status e o corpo `{"detail": "no such player"}`.
- Use 4xx quando quem chama erra (400, 404, 409, 422) e deixe o 5xx para as suas próprias falhas. Um erro não tratado é um 500.
- `@app.exception_handler(MeuErro)` registra uma função que transforma a sua exceção numa resposta, e as rotas só precisam de `raise MeuErro`.
- Um tratador precisa escolher o status: `JSONResponse(status_code=409, content=...)`. Se esquecer, o status é 200 e o cliente vê sucesso.
- Veja a documentação do FastAPI, "Handling Errors".
```

```notes
2 = "Criado, e não só ok."
3 = "O status e o corpo vêm da exceção."
4 = "Um 5xx avisa quem chamou de que o problema é seu."
5 = "Um tratador serve toda rota que levanta o erro."
6 = "Diga o status no tratador, sempre."
```

## nao_achou.py

```python
from fastapi import FastAPI, HTTPException
from fastapi.testclient import TestClient

app = FastAPI()
JOGADORES = {1: "Ana"}


@app.get("/jogadores/{id_jogador}")
def ler_jogador(id_jogador: int) -> dict[str, str]:
    if id_jogador not in JOGADORES:
        raise HTTPException(status_code=404, detail="jogador nao existe")
    return {"nome": JOGADORES[id_jogador]}


@app.post("/jogadores", status_code=201)
def criar_jogador(nome: str) -> dict[str, str]:
    if not nome.strip():
        raise HTTPException(status_code=400, detail="nome vazio")
    return {"nome": nome}


cliente = TestClient(app)
resposta = cliente.get("/jogadores/9")
print(resposta.status_code, resposta.json())
resposta = cliente.post("/jogadores", params={"nome": "Bea"})
print(resposta.status_code, resposta.json())
resposta = cliente.post("/jogadores", params={"nome": "  "})
print(resposta.status_code, resposta.json())
```

```output
404 {'detail': 'jogador nao existe'}
201 {'nome': 'Bea'}
400 {'detail': 'nome vazio'}
```

```notes
11 = "Quem chamou pediu algo que não existe."
15 = "Sucesso numa criação é 201."
17 = "Um nome vazio é erro de quem chamou: 400."
24 = "O status e o detalhe saem juntos."
```

## tratador.py

```python
from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from fastapi.testclient import TestClient


class SemEstoque(Exception):
    def __init__(self, item: str) -> None:
        self.item = item


app = FastAPI()


@app.exception_handler(SemEstoque)
def sem_estoque(requisicao: Request, erro: SemEstoque) -> JSONResponse:
    return JSONResponse(status_code=409, content={"erro": f"{erro.item} esgotou"})


@app.post("/comprar/{item}")
def comprar(item: str) -> dict[str, str]:
    if item == "pocao":
        raise SemEstoque(item)
    return {"comprou": item}


cliente = TestClient(app)
resposta = cliente.post("/comprar/espada")
print(resposta.status_code, resposta.json())
resposta = cliente.post("/comprar/pocao")
print(resposta.status_code, resposta.json())
```

```output
200 {'comprou': 'espada'}
409 {'erro': 'pocao esgotou'}
```

```notes
6 = "Uma exceção comum, nossa."
14 = "Registra o tratador para este tipo."
15 = "O status é escolhido aqui: 409."
20 = "A rota só levanta o erro."
```

## armadilha_tratador_200.py

{{quiz:c3-trap-1}}

# Depends e APIRouter

- `Depends` roda uma função antes da rota e entrega o resultado.
- Uma dependência pode servir a muitas rotas.
- `APIRouter` agrupa rotas sob um prefixo.

## ideia.md

```md
# Depends e APIRouter
- Uma dependência é uma função comum. `page: Annotated[dict, Depends(paging)]` faz o FastAPI chamar `paging` a cada requisição e passar o resultado como `page`.
- A dependência lê os próprios parâmetros da requisição, então `limit` e `offset` valem em toda rota que a usa, com a mesma validação.
- Uma dependência pode levantar `HTTPException`: a rota nunca roda. É o lugar de uma checagem de acesso, escrita uma vez só.
- `APIRouter(prefix="/admin", dependencies=[Depends(check)])` agrupa rotas e aplica a checagem a todas. `app.include_router(router)` adiciona o grupo.
- Num teste, `app.dependency_overrides[original] = substituta` troca uma dependência.
- Veja a documentação do FastAPI, "Dependencies" e "Bigger Applications".
```

```notes
2 = "O FastAPI a chama a cada requisição."
3 = "Escrita uma vez, validada igual em toda rota."
4 = "Uma recusa aqui interrompe a rota."
5 = "O roteador carrega a checagem, então nenhuma rota esquece."
6 = "Os testes trocam a checagem real, não a rota."
```

## compartilhado.py

```python
from typing import Annotated

from fastapi import Depends, FastAPI, HTTPException
from fastapi.testclient import TestClient

app = FastAPI()


def paginacao(limite: int = 2, inicio: int = 0) -> dict[str, int]:
    return {"limite": limite, "inicio": inicio}


Pagina = Annotated[dict[str, int], Depends(paginacao)]
NOMES = ["Ana", "Bruno", "Carla", "Davi"]


@app.get("/jogadores")
def jogadores(pagina: Pagina) -> list[str]:
    return NOMES[pagina["inicio"] : pagina["inicio"] + pagina["limite"]]


@app.get("/guildas")
def guildas(pagina: Pagina) -> dict[str, int]:
    return pagina


cliente = TestClient(app)
print(cliente.get("/jogadores").json())
print(cliente.get("/jogadores?inicio=2&limite=1").json())
print(cliente.get("/guildas?limite=5").json())
print(cliente.get("/jogadores?limite=muitos").status_code)
```

```output
['Ana', 'Bruno']
['Carla']
{'limite': 5, 'inicio': 0}
422
```

```notes
9 = "Lê `limite` e `inicio` da consulta."
13 = "Um nome para a dependência, para reusar nas assinaturas."
18 = "O resultado de `paginacao` chega como `pagina`."
23 = "A segunda rota usa a mesma lógica."
31 = "Um `limite` ruim também dá 422 aqui."
```

## roteador.py

```python
from typing import Annotated

from fastapi import APIRouter, Depends, FastAPI, Header, HTTPException
from fastapi.testclient import TestClient


def exigir_chave(x_chave: Annotated[str | None, Header()] = None) -> str:
    if x_chave != "abre-te-sesamo":
        raise HTTPException(status_code=401, detail="chave ausente ou errada")
    return x_chave


admin = APIRouter(prefix="/admin", dependencies=[Depends(exigir_chave)])


@admin.get("/resumo")
def resumo() -> dict[str, int]:
    return {"jogadores": 2}


@admin.get("/banidos")
def banidos() -> list[str]:
    return []


app = FastAPI()
app.include_router(admin)
print(sorted(app.openapi()["paths"]))

cliente = TestClient(app)
print(cliente.get("/admin/resumo").status_code)
print(cliente.get("/admin/banidos", headers={"X-Chave": "abre-te-sesamo"}).json())
app.dependency_overrides[exigir_chave] = lambda: "teste"
print(cliente.get("/admin/resumo").json())
```

```output
['/admin/banidos', '/admin/resumo']
401
[]
{'jogadores': 2}
```

```notes
7 = "Um cabeçalho chamado `x-chave` vira o argumento."
9 = "Sem chave, sem rota: 401."
13 = "Toda rota deste roteador recebe a checagem."
28 = "O prefixo é somado a cada caminho."
31 = "Sem o cabeçalho: a rota nunca foi alcançada."
33 = "Num teste, a checagem é trocada."
```

## incidente_rota_aberta.log

{{quiz:c4-incident-1}}

# Extra: rodando com uvicorn, def e async def

- O uvicorn serve o app; as lições só usam o `TestClient`.
- Uma rota `def` comum roda numa thread de trabalho.
- Uma rota `async def` roda no event loop.

## ideia.md

```md
# Extra: rodando com uvicorn, def e async def
- Um servidor de verdade roda o app. `uvicorn main:app` carrega o objeto `app` de `main.py` e escuta numa porta. As lições não o iniciam: elas chamam o app com o `TestClient`.
- Uma rota escrita com `def` roda num pool de threads de trabalho, então uma chamada bloqueante ali só segura a própria thread.
- Uma rota escrita com `async def` roda no event loop, junto com todas as outras requisições. Ela só pode esperar com `await`.
- Uma chamada bloqueante dentro de `async def` (`time.sleep`, um driver de banco bloqueante, uma leitura de arquivo) trava todas as requisições até voltar. Quando a biblioteca não é assíncrona, use um `def` comum.
- Veja a documentação do FastAPI, "Concurrency and async / await".
```

```notes
2 = "Mostrado aqui, nunca rodado pelas lições."
3 = "Bloquear é seguro aqui: só uma thread de trabalho espera."
4 = "Um laço para todas as requisições."
5 = "Uma linha bloqueante para todas."
```

## pool_threads.py

```python
import threading

from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()
vistas: dict[str, str] = {}


@app.get("/comum")
def comum() -> None:
    vistas["def"] = threading.current_thread().name


@app.get("/assincrona")
async def corrotina() -> None:
    vistas["async def"] = threading.current_thread().name


cliente = TestClient(app)
cliente.get("/comum")
cliente.get("/assincrona")
print(vistas["def"].startswith("AnyIO worker"))
print(vistas["async def"].startswith("AnyIO worker"))
```

```output
True
False
```

```notes
11 = "Uma função comum: o FastAPI a manda para uma thread de trabalho."
16 = "Uma corrotina: roda na thread do laço."
23 = "A rota `def` rodou numa thread de trabalho."
24 = "A rota `async def` não."
```

## bloqueio.py

```python
import asyncio
import threading
import time

import httpx
from fastapi import FastAPI

app = FastAPI()
registro: list[str] = []
portao = threading.Barrier(2, timeout=5)


@app.get("/bloqueia/{nome}")
async def bloqueia(nome: str) -> None:
    registro.append(f"{nome} inicio")
    time.sleep(0.05)
    registro.append(f"{nome} fim")


@app.get("/em_thread/{nome}")
def em_thread(nome: str) -> None:
    registro.append(f"{nome} inicio")
    portao.wait()
    registro.append(f"{nome} fim")


async def chamar_as_duas(caminho: str) -> None:
    transporte = httpx.ASGITransport(app=app)
    async with httpx.AsyncClient(transport=transporte, base_url="http://test") as cliente:
        await asyncio.gather(cliente.get(f"{caminho}/a"), cliente.get(f"{caminho}/b"))


asyncio.run(chamar_as_duas("/bloqueia"))
print(registro)
registro.clear()
asyncio.run(chamar_as_duas("/em_thread"))
print(sorted(registro[:2]))
print(sorted(registro[2:]))
```

```output
['a inicio', 'a fim', 'b inicio', 'b fim']
['a inicio', 'b inicio']
['a fim', 'b fim']
```

```notes
16 = "Bloqueia o laço: a outra requisição não consegue começar."
23 = "Espera as duas requisições estarem dentro, então só funciona se rodarem juntas."
30 = "Duas requisições enviadas ao mesmo tempo."
34 = "a termina antes de b começar: elas se revezaram."
37 = "As duas começaram antes de qualquer uma terminar."
```

## incidente_bloqueio.log

{{quiz:c5-incident-1}}
