+++
title = "Fixtures, fakes e mocks"
npc = "Mestra Helena Dublê"
hello = [
  "Todo bom ensaio precisa de um palco montado antes da cena e varrido depois, e de um dublê que saiba as falas do ator de verdade.",
  "Hoje você aprende a preparar testes com fixtures, a repetir um teste em muitos casos, a trocar relógios e serviços por dublês e a caçar o teste que só falha às terças.",
]
after = "Bem ensaiado. Fixtures com yield que limpam, um teste parametrizado no lugar de cinco cópias, fakes que vêm de fora e mocks que conhecem a assinatura real."

[techniques.yield-fixtures-clean-up]
name = "Fixtures com yield limpam"
desc = "Escreva a preparação antes do `yield` e a limpeza depois. O pytest roda a limpeza mesmo quando o teste falha, então nada vaza para o teste seguinte."

[techniques.parametrize-instead-of-copy-paste]
name = "Parametrize em vez de copiar e colar"
desc = "Use `@pytest.mark.parametrize` para rodar o mesmo corpo de teste em muitos casos. Cada caso é relatado sozinho, então uma falha não esconde as outras."

[techniques.fakes-behind-an-injected-dependency]
name = "Fakes atrás de uma dependência injetada"
desc = "Passe o relógio, o remetente ou o armazenamento como argumento. O teste entrega um fake pequeno e o controla, sem patch e sem espera real."

[techniques.autospec-on-every-mock]
name = "Autospec em todo mock"
desc = "Crie mocks com `create_autospec` ou `patch(..., autospec=True)`. Um método digitado errado ou uma lista de argumentos errada faz o teste falhar, em vez de passar por acaso."

+++

# Fixtures e limpeza

- Uma fixture prepara o que o teste precisa.
- O teste a pede pelo nome do parâmetro.
- O código depois do `yield` é a limpeza.

## ideia.md

```md
# Fixtures e limpeza
- `@pytest.fixture` marca uma função que monta algo de que o teste precisa. O teste a pede com um parâmetro de mesmo nome.
- Uma fixture pode usar `yield` no lugar de `return`. O que vem antes do `yield` é preparação, o que vem depois é limpeza. A limpeza roda mesmo se o teste falhar.
- O `scope` diz quanto tempo um valor vive: `"function"` (o padrão) monta um para cada teste, e `"module"` um por arquivo.
- `tmp_path` é uma fixture pronta: uma pasta nova e vazia para cada teste, como um `Path`.
- No relatório de falha, o pytest mostra o que a fixture imprimiu, separado entre preparação e limpeza.
- Veja a documentação do pytest, "How to use fixtures".
```

```notes
2 = "O nome do parâmetro pede a fixture."
3 = "Prepara, entrega com yield e limpa."
4 = "Escopo maior é compartilhado, e isso pede cuidado."
5 = "Não precisa inventar pastas temporárias à mão."
6 = "O relatório diz em que fase cada texto saiu."
```

## test_limpeza.py

```python
import pytest


@pytest.fixture
def entradas():
    print("abriu")
    registro: list[str] = []
    yield registro
    print("fechou com", len(registro))


def test_anotar(entradas):
    entradas.append("jogada")
    assert len(entradas) == 2
```

```output
F                                                                        [100%]
=================================== FAILURES ===================================
_________________________________ test_anotar __________________________________

entradas = ['jogada']

    def test_anotar(entradas):
        entradas.append("jogada")
>       assert len(entradas) == 2
E       AssertionError: assert 1 == 2
E        +  where 1 = len(['jogada'])

test_limpeza.py:14: AssertionError
---------------------------- Captured stdout setup -----------------------------
abriu
--------------------------- Captured stdout teardown ---------------------------
fechou com 1
=========================== short test summary info ============================
FAILED test_limpeza.py::test_anotar - AssertionError: assert 1 == 2
1 failed in 0.00s
```

```notes
4 = "Marca a função como fixture."
8 = "O teste recebe este valor."
9 = "A limpeza roda depois do teste, passando ou não."
12 = "Nomear o parâmetro pede a fixture."
14 = "Esta afirmação está errada de propósito, para ver o relatório."
```

## test_escopo.py

```python
import pytest

montadas = []


@pytest.fixture(scope="module")
def regras():
    montadas.append("regras")
    return {"vida_max": 100}


def test_teto_de_vida(regras):
    assert regras["vida_max"] == 100


def test_montada_uma_vez(regras):
    assert montadas == ["regras"]


def test_salvar(tmp_path):
    arquivo = tmp_path / "save.txt"
    arquivo.write_text("vida=100")
    assert arquivo.read_text() == "vida=100"
```

```output
...                                                                      [100%]
3 passed in 0.00s
```

```notes
6 = "Um valor só para o arquivo todo."
8 = "Anota cada vez que é montada."
17 = "A fixture rodou uma vez para dois testes."
21 = "Pasta nova, só deste teste."
```

# Um teste, muitos casos

- `parametrize` alimenta um teste com uma tabela.
- Cada linha é um teste próprio.
- `ids` dão nomes legíveis às linhas.

## ideia.md

```md
# Um teste, muitos casos
- Copiar um teste para mudar dois números cria cinco lugares para corrigir depois. `@pytest.mark.parametrize` mantém um corpo e uma tabela de casos.
- O primeiro argumento nomeia os parâmetros, e o segundo é a lista de linhas. Cada linha é coletada e relatada como um teste separado.
- `ids=[...]` dá nome às linhas, e o relatório mostra `[limite]` em vez de um monte de valores.
- Empilhar duas marcas `parametrize` roda todas as combinações.
- `pytest.param(..., marks=pytest.mark.xfail(reason="..."))` marca uma linha como falha esperada: ela sai como `XFAIL`, e não quebra o build.
- Veja a documentação do pytest, "How to parametrize fixtures and test functions".
```

```notes
2 = "Um corpo, muitas linhas."
3 = "Uma linha que falha não para as outras."
4 = "Nomes deixam o relatório legível."
5 = "Duas marcas se multiplicam."
6 = "Um bug conhecido fica visível sem quebrar a execução."
```

## test_preco.py

```python
import pytest


def preco(pontos: int) -> int:
    return pontos * 2 if pontos < 10 else pontos * 3


@pytest.mark.parametrize(
    ("pontos", "esperado"),
    [(1, 2), (9, 18), (10, 20)],
    ids=["um", "abaixo", "limite"],
)
def test_preco(pontos, esperado):
    assert preco(pontos) == esperado
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0
rootdir: work
collecting ... collected 3 items

test_preco.py::test_preco[um] PASSED                                     [ 33%]
test_preco.py::test_preco[abaixo] PASSED                                 [ 66%]
test_preco.py::test_preco[limite] FAILED                                 [100%]

=================================== FAILURES ===================================
______________________________ test_preco[limite] ______________________________

pontos = 10, esperado = 20

    @pytest.mark.parametrize(
        ("pontos", "esperado"),
        [(1, 2), (9, 18), (10, 20)],
        ids=["um", "abaixo", "limite"],
    )
    def test_preco(pontos, esperado):
>       assert preco(pontos) == esperado
E       assert 30 == 20
E        +  where 30 = preco(10)

test_preco.py:14: AssertionError
=========================== short test summary info ============================
FAILED test_preco.py::test_preco[limite] - assert 30 == 20
========================= 1 failed, 2 passed in 0.00s ==========================
```

```notes
9 = "Os nomes dos dois parâmetros."
10 = "Cada tupla vira um teste."
11 = "Um nome para cada linha."
14 = "O mesmo corpo atende todas as linhas."
```

## test_grade.py

```python
import pytest


@pytest.mark.parametrize("tamanho", [2, 3])
@pytest.mark.parametrize("peca", ["x", "o"])
def test_linha(tamanho, peca):
    assert len(peca * tamanho) == tamanho


@pytest.mark.parametrize(
    "palavra",
    [
        "arara",
        pytest.param("Arara", marks=pytest.mark.xfail(reason="caixa")),
    ],
)
def test_palindromo(palavra):
    assert palavra == palavra[::-1]
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0
rootdir: work
collecting ... collected 6 items

test_grade.py::test_linha[x-2] PASSED                                    [ 16%]
test_grade.py::test_linha[x-3] PASSED                                    [ 33%]
test_grade.py::test_linha[o-2] PASSED                                    [ 50%]
test_grade.py::test_linha[o-3] PASSED                                    [ 66%]
test_grade.py::test_palindromo[arara] PASSED                             [ 83%]
test_grade.py::test_palindromo[Arara] XFAIL (caixa)                      [100%]

========================= 5 passed, 1 xfailed in 0.00s =========================
```

```notes
4 = "Dois tamanhos..."
5 = "...vezes duas peças dá quatro testes."
14 = "Esta linha deve falhar, e diz por quê."
18 = "A comparação diferencia maiúsculas."
```

# Fakes, mocks e patches

- Injete aquilo de que o código depende.
- Um fake é um dublê pequeno que funciona.
- Um mock com spec conhece o formato real.

## ideia.md

```md
# Fakes, mocks e patches
- Um teste não pode esperar de verdade nem mandar e-mail. Passe a dependência e entregue um dublê.
- Um fake é uma versão minúscula que funciona: um relógio que devolve o número definido. É a mesma ideia do relógio injetado do Lambdaria, em `crates/server/src/clock.rs`, e de `KeySource` em `crates/server/src/receipt.rs`.
- `monkeypatch` é uma fixture que troca atributos ou variáveis de ambiente e restaura depois.
- `unittest.mock.Mock` aceita qualquer método e qualquer argumento. `create_autospec(Carteiro, instance=True)` copia a classe real: nome ou argumento errado falham.
- `patch` troca um nome onde ele é procurado, não onde foi definido.
- Veja a documentação do Python, "unittest.mock", e a do pytest, "How to monkeypatch/mock modules and environments".
```

```notes
2 = "Código que recebe suas ferramentas é testável."
3 = "Fakes são código comum que você controla."
4 = "A troca é desfeita por você."
5 = "A spec é o que torna o mock honesto."
6 = "Faça patch no nome que o código realmente lê."
```

## test_relogio.py

```python
import os


class Recarga:
    def __init__(self, relogio) -> None:
        self.relogio = relogio
        self.ultimo = None

    def lancar(self) -> bool:
        agora = self.relogio()
        if self.ultimo is not None and agora - self.ultimo < 30:
            return False
        self.ultimo = agora
        return True


class RelogioFalso:
    def __init__(self) -> None:
        self.agora = 0.0

    def __call__(self) -> float:
        return self.agora


def test_recarga_pede_trinta_segundos():
    relogio = RelogioFalso()
    magia = Recarga(relogio)
    assert magia.lancar()
    relogio.agora = 29.0
    assert not magia.lancar()
    relogio.agora = 30.0
    assert magia.lancar()


def test_regiao_vem_do_ambiente(monkeypatch):
    monkeypatch.setenv("REGIAO", "sul")
    assert os.environ["REGIAO"] == "sul"
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
5 = "O relógio vem de fora."
17 = "Um fake: poucas linhas, todo sob controle."
29 = "O tempo só anda quando o teste manda."
36 = "Restaurado quando o teste termina."
```

## test_molde.py

```python
from unittest.mock import Mock, create_autospec

import pytest


class Carteiro:
    def enviar(self, para: str, texto: str) -> None:
        raise RuntimeError("rede de verdade")


def test_mock_solto_aceita_tudo():
    carteiro = Mock()
    carteiro.envair("ana")
    carteiro.envair.assert_called_once_with("ana")


def test_autospec_confere_os_argumentos():
    carteiro = create_autospec(Carteiro, instance=True)
    with pytest.raises(TypeError):
        carteiro.enviar("ana")


def test_autospec_confere_o_nome():
    carteiro = create_autospec(Carteiro, instance=True)
    with pytest.raises(AttributeError):
        carteiro.envair("ana", "oi")
```

```output
...                                                                      [100%]
3 passed in 0.00s
```

```notes
12 = "Sem spec: qualquer nome é aceito."
14 = "O teste passa, mas `envair` não existe."
18 = "O mock copia a assinatura de `Carteiro`."
20 = "Falta um argumento."
26 = "Um método digitado errado é recusado."
```

## armadilha_mock_solto.py

{{quiz:c3-trap-1}}

## incidente_patch.log

{{quiz:c3-incident-1}}

# Testes assíncronos e rotas

- `pytest.mark.anyio` roda um teste assíncrono.
- Rotas podem ser chamadas sem servidor.
- Troque dependências só durante o teste.

## ideia.md

```md
# Testes assíncronos e rotas
- Uma função de teste comum não pode usar `await`. O plugin do AnyIO para pytest roda testes `async def` marcados com `@pytest.mark.anyio`.
- A fixture `anyio_backend` escolhe o laço de eventos: devolva `"asyncio"` para ficar no `asyncio`.
- `httpx.ASGITransport(app=app)` manda requisições direto para o app FastAPI, sem porta e sem servidor. `AsyncClient` é o cliente assíncrono.
- `TestClient` faz o mesmo para testes síncronos comuns.
- `app.dependency_overrides[pegar_temporada] = ...` troca uma dependência durante o teste. Limpe depois, ou o próximo teste herda o fake.
- Veja a documentação do AnyIO, "Testing with AnyIO", e a do FastAPI, "Testing".
```

```notes
2 = "A marca entrega a corrotina a um executor."
3 = "Uma fixture, um backend."
4 = "No mesmo processo: nada escuta na rede."
6 = "Override esquecido é estado compartilhado."
```

## test_assincrono.py

```python
import asyncio

import pytest


@pytest.fixture
def anyio_backend():
    return "asyncio"


async def carregar_nome(jogador_id: int) -> str:
    await asyncio.sleep(0)
    return f"jogador-{jogador_id}"


@pytest.mark.anyio
async def test_carregar_nome():
    assert await carregar_nome(7) == "jogador-7"
```

```output
.                                                                        [100%]
1 passed in 0.00s
```

```notes
7 = "A fixture diz qual laço de eventos usar."
16 = "Sem a marca, a corrotina não roda como teste."
18 = "O próprio teste pode usar await."
```

## test_rota.py

```python
import httpx
import pytest
from fastapi import Depends, FastAPI

app = FastAPI()


def pegar_temporada() -> str:
    raise RuntimeError("banco de verdade")


@app.get("/temporada")
def temporada(nome: str = Depends(pegar_temporada)) -> dict[str, str]:
    return {"temporada": nome}


@pytest.fixture
def anyio_backend():
    return "asyncio"


@pytest.mark.anyio
async def test_rota_da_temporada():
    app.dependency_overrides[pegar_temporada] = lambda: "inverno"
    transporte = httpx.ASGITransport(app=app)
    try:
        async with httpx.AsyncClient(transport=transporte, base_url="http://t") as cliente:
            resposta = await cliente.get("/temporada")
    finally:
        app.dependency_overrides.clear()
    assert resposta.status_code == 200
    assert resposta.json() == {"temporada": "inverno"}
```

```output
.                                                                        [100%]
1 passed in 0.00s
```

```notes
9 = "A dependência real precisaria de um banco."
24 = "O teste fornece o valor no lugar dela."
25 = "As requisições entram direto no app."
30 = "Sempre desfaça o override."
```

## incidente_rota.log

{{quiz:c4-incident-1}}

# Extra: testes instáveis

- Um teste instável passa e falha no mesmo código.
- Estado compartilhado faz a ordem importar.
- Esperas reais fazem a velocidade importar.

## ideia.md

```md
# Extra: testes instáveis
- Um teste instável muda de veredito sem nenhuma mudança no código. A confiança na suíte inteira vai junto.
- Listas, caches e singletons no nível do módulo sobrevivem de um teste para o outro, então um teste pode depender de quem rodou antes. Rodado sozinho, dá outro resultado.
- A cura é uma fixture que cria um objeto novo para cada teste.
- Chamadas reais de `sleep` fazem o resultado depender da máquina. Injete um relógio.
- Não esconda um teste instável rodando de novo até passar: ache o estado compartilhado.
- Veja a documentação do pytest, "Flaky tests".
```

```notes
2 = "Mesmo código, veredito diferente."
3 = "O que um teste deixa, o próximo encontra."
4 = "Estado novo para cada teste."
5 = "Um relógio que você controla vence um sleep."
```

## test_estado.py

```python
inventario: list[str] = []


def adicionar(item: str) -> int:
    inventario.append(item)
    return len(inventario)


def test_primeiro_item():
    assert adicionar("pocao") == 1


def test_primeira_espada():
    assert adicionar("espada") == 1
```

```output
.F                                                                       [100%]
=================================== FAILURES ===================================
_____________________________ test_primeira_espada _____________________________

    def test_primeira_espada():
>       assert adicionar("espada") == 1
E       AssertionError: assert 2 == 1
E        +  where 2 = adicionar('espada')

test_estado.py:14: AssertionError
=========================== short test summary info ============================
FAILED test_estado.py::test_primeira_espada - AssertionError: assert 2 == 1
1 failed, 1 passed in 0.00s
```

```notes
1 = "Uma lista só para o módulo todo."
10 = "Passa: a lista estava vazia."
14 = "Falha só porque o outro teste rodou antes."
```

## test_limpo.py

```python
import pytest


@pytest.fixture
def inventario():
    return []


def adicionar(inventario: list[str], item: str) -> int:
    inventario.append(item)
    return len(inventario)


def test_primeiro_item(inventario):
    assert adicionar(inventario, "pocao") == 1


def test_primeira_espada(inventario):
    assert adicionar(inventario, "espada") == 1
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
5 = "Uma lista nova para cada teste."
9 = "A função recebe a lista que vai mudar."
19 = "Agora a ordem não importa."
```

## incidente_ordem.log

{{quiz:c5-incident-1}}
