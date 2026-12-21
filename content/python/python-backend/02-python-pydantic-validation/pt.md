+++
title = "Validação com Pydantic"
npc = "Mestra Valéria Confere"
hello = [
  "Alto. Toda mensagem que cruza este portão diz ser um movimento, uma compra ou uma fala de chat. Eu não acredito na palavra dela, e o seu código também não deveria.",
  "Hoje você aprende a descrever cada payload como um modelo, a escolher o rigor da checagem, a distinguir os tipos de mensagem por uma etiqueta e a manter os clientes antigos funcionando quando o modelo cresce.",
]
after = "Bem conferido. Um modelo para cada payload, uma etiqueta para distinguir os tipos de mensagem, padrões para os campos que você adiciona e recusa para os campos que ninguém pediu."

[techniques.model-for-every-payload]
name = "Um modelo para cada payload"
desc = "Descreva cada payload de entrada como um `BaseModel` e chame `model_validate_json`. O código depois dele vê atributos tipados, e a entrada ruim vira um `ValidationError` com todos os problemas listados."

[techniques.tag-field-for-message-unions]
name = "Um campo-etiqueta nas uniões de mensagens"
desc = "Quando um canal carrega vários tipos de mensagem, dê a cada modelo uma etiqueta `Literal` e use `Field(discriminator=\"tipo\")`. O Pydantic lê a etiqueta primeiro e relata só os erros daquele tipo."

[techniques.defaults-keep-old-clients-working]
name = "Padrões mantêm os clientes antigos funcionando"
desc = "Um campo novo num modelo que os clientes já usam ganha um valor padrão. Um campo novo obrigatório transforma toda requisição de um cliente antigo num erro de validação."

[techniques.forbid-unknown-fields-on-input]
name = "Proíba campos desconhecidos na entrada"
desc = "Use `ConfigDict(extra=\"forbid\")` nos modelos que leem requisições. Por padrão um campo desconhecido é descartado sem aviso, e um erro de digitação numa chave parece um sucesso."

+++

# Modelos para cada payload

- Uma classe `BaseModel` descreve o formato de um payload.
- `model_validate_json` lê e confere num passo só.
- Entrada ruim dá um `ValidationError` que lista todos os problemas.

## ideia.md

```md
# Modelos para cada payload
- Uma classe que estende `BaseModel` com nomes anotados é um contrato: `x: int` diz que o campo `x` precisa ser um inteiro.
- `Movimento.model_validate_json(texto)` lê o JSON e o confere. Você recebe um `Movimento` com valores de verdade nos campos, e o resto do código nunca vê dicts crus.
- `model_validate(dados)` faz o mesmo para dados que já são um dict.
- Na falha o Pydantic levanta `ValidationError`. Ele junta todos os problemas, não só o primeiro: `errors()` devolve uma lista com `type`, `loc` (o caminho até o campo) e `msg`.
- Um texto que nem é JSON dá o tipo `json_invalid`.
- Veja a documentação do Pydantic, "Models" e "Validation Errors".
```

```notes
2 = "As anotações são o contrato."
3 = "Ler e conferir acontecem juntos."
5 = "Todos os problemas voltam de uma vez, com o lugar de cada um."
6 = "Um texto quebrado é relatado como JSON inválido."
```

## primeiro_modelo.py

```python
from pydantic import BaseModel


class Movimento(BaseModel):
    jogador: str
    x: int
    y: int


bruto = '{"jogador": "ana", "x": 3, "y": 4}'
movimento = Movimento.model_validate_json(bruto)
print(movimento)
print(movimento.x + movimento.y)
print(type(movimento).__name__, movimento.model_fields_set == {"jogador", "x", "y"})
```

```output
jogador='ana' x=3 y=4
7
Movimento True
```

```notes
4 = "A classe é o contrato."
6 = "Cada nome anotado é um campo com um tipo."
11 = "Lê o texto e o confere."
13 = "Os campos são inteiros de verdade, prontos para a conta."
```

## entrada_ruim.py

```python
from pydantic import BaseModel, ValidationError


class Movimento(BaseModel):
    jogador: str
    x: int
    y: int


try:
    Movimento.model_validate_json('{"jogador": "ana", "x": "esquerda"}')
except ValidationError as erro:
    print(erro.error_count())
    for item in erro.errors():
        print(item["type"], item["loc"], item["msg"])
try:
    Movimento.model_validate_json('{"jogador": ')
except ValidationError as erro:
    print(erro.errors()[0]["type"])
```

```output
2
int_parsing ('x',) Input should be a valid integer, unable to parse string as an integer
missing ('y',) Field required
json_invalid
```

```notes
11 = "Dois problemas numa mensagem só."
13 = "Os dois são contados."
15 = "Cada um diz o quê, onde e por quê."
17 = "Metade de um texto JSON."
19 = "É um problema de sintaxe, não de campo."
```

# Campos, validadores e modo estrito

- `Field` põe limites e tamanhos num campo.
- `field_validator` adiciona uma regra sua.
- Por padrão o Pydantic converte; o modo estrito recusa.

## ideia.md

```md
# Campos, validadores e modo estrito
- `nome: str = Field(min_length=2, max_length=12)` e `vida: int = Field(ge=0, le=100)` põem limites no tipo. Um limite quebrado tem seu próprio tipo de erro, como `string_too_short`.
- `@field_validator("nome")` marca um método que roda depois da checagem do tipo. Levante `ValueError` para recusar o valor, ou devolva-o, talvez alterado.
- Por padrão o Pydantic é frouxo: converte o que dá para converter com segurança. O texto `"42"` vira 42, `3.0` vira 3 e `True` vira 1. Um valor que perderia a fração, como `3.5`, é recusado.
- `ConfigDict(strict=True)` desliga a conversão no modelo. Uma string ou um float é recusado num campo `int`.
- No modo estrito, o texto JSON ainda funciona para o que o JSON sabe dizer: `{"vida": 42}` é aceito.
- Veja a documentação do Pydantic, "Fields", "Validators" e "Strict Mode".
```

```notes
2 = "Os limites ficam junto do tipo, e cada um tem seu erro."
3 = "Um validador roda depois que o tipo está certo."
4 = "O modo frouxo converte, e pode esconder um bug do cliente."
5 = "O modo estrito recusa em vez de converter."
```

## campos.py

```python
from pydantic import BaseModel, Field, ValidationError, field_validator


class Heroi(BaseModel):
    nome: str = Field(min_length=2, max_length=12)
    vida: int = Field(ge=0, le=100)

    @field_validator("nome")
    @classmethod
    def sem_espacos(cls, valor: str) -> str:
        if " " in valor:
            raise ValueError("o nome deve ser uma palavra")
        return valor


heroi = Heroi.model_validate({"nome": "Lyra", "vida": "42"})
print(heroi.vida, type(heroi.vida).__name__)
for dados in ({"nome": "L", "vida": 10}, {"nome": "Lyra Lua", "vida": 150}):
    try:
        Heroi.model_validate(dados)
    except ValidationError as erro:
        print([(e["loc"][0], e["type"]) for e in erro.errors()])
```

```output
42 int
[('nome', 'string_too_short')]
[('nome', 'value_error'), ('vida', 'less_than_equal')]
```

```notes
5 = "Um limite de tamanho no texto."
6 = "Uma faixa numérica."
8 = "A regra fica presa ao campo `nome`."
12 = "Recusar o valor é um `ValueError`."
17 = "O texto `42` foi convertido no número 42."
22 = "Uma recusa própria recebe o tipo `value_error`."
```

## estrito.py

```python
from pydantic import BaseModel, ConfigDict, ValidationError


class Frouxo(BaseModel):
    vida: int


class Estrito(BaseModel):
    model_config = ConfigDict(strict=True)
    vida: int


for valor in ("42", 3.0, 3.5, True):
    try:
        print(repr(valor), "frouxo ->", repr(Frouxo(vida=valor).vida))
    except ValidationError as erro:
        print(repr(valor), "frouxo ->", erro.errors()[0]["type"])
for valor in ("42", 3.0, 42):
    try:
        print(repr(valor), "estrito ->", repr(Estrito(vida=valor).vida))
    except ValidationError as erro:
        print(repr(valor), "estrito ->", erro.errors()[0]["type"])
print(Estrito.model_validate_json('{"vida": 42}').vida)
```

```output
'42' frouxo -> 42
3.0 frouxo -> 3
3.5 frouxo -> int_from_float
True frouxo -> 1
'42' estrito -> int_type
3.0 estrito -> int_type
42 estrito -> 42
42
```

```notes
9 = "Uma linha desliga a conversão."
15 = "O frouxo aceita o texto, o float e até um booleano."
17 = "Só um float com fração é recusado."
20 = "O estrito aceita apenas um inteiro de verdade."
23 = "Um número JSON ainda é aceito no modo estrito."
```

## incidente_coercao.log

{{quiz:c2-incident-1}}

# Uniões etiquetadas

- Um canal pode carregar vários tipos de mensagem.
- Um campo-etiqueta `Literal` dá o nome do tipo.
- `Field(discriminator=...)` faz o Pydantic ler a etiqueta primeiro.

## ideia.md

```md
# Uniões etiquetadas
- Um socket ou uma fila costuma carregar vários tipos de mensagem. `Entrar | Falar` é uma união: o valor precisa caber em um dos modelos.
- Sem ajuda, o Pydantic tenta cada modelo na vez, e uma falha lista os erros de todos eles. O relatório é longo e aponta os modelos errados.
- Dê uma etiqueta a cada modelo: `tipo: Literal["entrar"]`. O valor é fixo, então identifica o tipo.
- `Annotated[Entrar | Falar, Field(discriminator="tipo")]` manda o Pydantic ler a etiqueta primeiro e conferir só aquele modelo.
- Uma etiqueta desconhecida dá um erro claro, `union_tag_invalid`, com a lista das etiquetas válidas.
- `TypeAdapter(...)` valida um tipo que não é uma classe de modelo, como uma união.
- Veja a documentação do Pydantic, "Unions" e "Discriminated Unions".
```

```notes
2 = "Cada tipo é um modelo; o valor precisa caber em um."
3 = "Sem etiqueta, todo modelo é tentado e todos reclamam."
4 = "A etiqueta é um `Literal`, então tem um único valor permitido."
5 = "A etiqueta escolhe o modelo antes de qualquer outra checagem."
6 = "Um erro só, e ele nomeia as etiquetas válidas."
7 = "Uma união não é uma classe, então precisa de um adaptador."
```

## uniao.py

```python
from typing import Annotated, Literal

from pydantic import BaseModel, Field, TypeAdapter


class Entrar(BaseModel):
    tipo: Literal["entrar"]
    nome: str


class Falar(BaseModel):
    tipo: Literal["falar"]
    texto: str


Mensagem = Annotated[Entrar | Falar, Field(discriminator="tipo")]
adaptador = TypeAdapter(Mensagem)

for bruto in ('{"tipo": "entrar", "nome": "ana"}', '{"tipo": "falar", "texto": "oi"}'):
    mensagem = adaptador.validate_json(bruto)
    print(type(mensagem).__name__, mensagem)
```

```output
Entrar tipo='entrar' nome='ana'
Falar tipo='falar' texto='oi'
```

```notes
7 = "A etiqueta da mensagem de entrada é fixa."
12 = "A etiqueta da mensagem de fala."
16 = "A união diz qual campo guarda a etiqueta."
17 = "Um adaptador valida a união."
20 = "O resultado já é a classe certa."
```

## etiquetas.py

```python
from typing import Annotated, Literal

from pydantic import BaseModel, Field, TypeAdapter, ValidationError


class Entrar(BaseModel):
    tipo: Literal["entrar"]
    nome: str


class Falar(BaseModel):
    tipo: Literal["falar"]
    texto: str


Etiquetada = TypeAdapter(Annotated[Entrar | Falar, Field(discriminator="tipo")])
Solta = TypeAdapter(Entrar | Falar)

for rotulo, adaptador in (("solta", Solta), ("etiquetada", Etiquetada)):
    try:
        adaptador.validate_json('{"tipo": "falar"}')
    except ValidationError as erro:
        print(rotulo, [(e["type"], e["loc"]) for e in erro.errors()])
try:
    Etiquetada.validate_json('{"tipo": "dancar"}')
except ValidationError as erro:
    print(erro.errors()[0]["type"], erro.errors()[0]["ctx"]["expected_tags"])
```

```output
solta [('literal_error', ('Entrar', 'tipo')), ('missing', ('Entrar', 'nome')), ('missing', ('Falar', 'texto'))]
etiquetada [('missing', ('falar', 'texto'))]
union_tag_invalid 'entrar', 'falar'
```

```notes
17 = "A mesma união sem etiqueta."
21 = "Uma mensagem de fala que esqueceu o texto."
23 = "Solta: três erros, dois sobre `Entrar`. Etiquetada: um, sobre `falar`."
25 = "Uma etiqueta que ninguém conhece."
```

## incidente_etiqueta.log

{{quiz:c3-incident-1}}

# Campos extras e clientes antigos

- Campos desconhecidos são descartados por padrão.
- `extra="forbid"` os transforma em erros.
- Um campo novo precisa de padrão, ou os clientes antigos quebram.

## ideia.md

```md
# Campos extras e clientes antigos
- Por padrão uma chave que o modelo não conhece é ignorada. Um cliente que manda `"titlo"` no lugar de `"titulo"` recebe um sucesso, e o valor se perde.
- `ConfigDict(extra="forbid")` faz uma chave desconhecida virar o erro `extra_forbidden`. Use nos modelos que leem requisições.
- `model_dump()` devolve o modelo como dict, `model_dump(exclude_none=True)` deixa de fora os valores `None`, e `model_dump_json()` dá o texto JSON.
- Um modelo cresce: você adiciona `velocidade`. Clientes feitos antes ainda mandam o formato antigo. Se `velocidade` tem padrão, eles continuam funcionando.
- Se `velocidade` não tem padrão, toda requisição antiga falha com `missing`. Dê o padrão ao campo novo primeiro, e só o torne obrigatório quando todos os clientes migrarem.
- Veja a documentação do Pydantic, "Serialization" e "Configuration".
```

```notes
2 = "Ignorar é o padrão, e isso esconde erros de digitação."
3 = "Proibir relata a chave desconhecida pelo nome."
4 = "O dump é a saída do modelo."
5 = "Um padrão é o que torna o campo novo seguro."
6 = "Um campo novo obrigatório rejeita todo cliente antigo."
```

## extras.py

```python
from pydantic import BaseModel, ConfigDict, ValidationError


class Quieto(BaseModel):
    nome: str
    titulo: str | None = None


class Barulhento(BaseModel):
    model_config = ConfigDict(extra="forbid")
    nome: str
    titulo: str | None = None


carga = {"nome": "Lyra", "titlo": "Matadora de Dragoes"}
print(Quieto.model_validate(carga))
try:
    Barulhento.model_validate(carga)
except ValidationError as erro:
    print(erro.errors()[0]["type"], erro.errors()[0]["loc"])
heroi = Quieto(nome="Lyra")
print(heroi.model_dump())
print(heroi.model_dump(exclude_none=True))
print(heroi.model_dump_json())
```

```output
nome='Lyra' titulo=None
extra_forbidden ('titlo',)
{'nome': 'Lyra', 'titulo': None}
{'nome': 'Lyra'}
{"nome":"Lyra","titulo":null}
```

```notes
6 = "Um campo opcional tem `None` como padrão."
10 = "Chaves desconhecidas agora são erros."
15 = "A chave tem um erro de digitação."
16 = "O Quieto aceita e o título se perde."
20 = "O erro nomeia a chave que ninguém pediu."
23 = "Deixa de fora os valores `None`."
```

## padroes.py

```python
from pydantic import BaseModel, ValidationError


class MoveV1(BaseModel):
    jogador: str
    x: int


class MoveV2(BaseModel):
    jogador: str
    x: int
    velocidade: int = 1


class MoveV3(BaseModel):
    jogador: str
    x: int
    velocidade: int


cliente_antigo = '{"jogador": "ana", "x": 3}'
print(MoveV2.model_validate_json(cliente_antigo))
print(sorted(MoveV2.model_validate_json(cliente_antigo).model_fields_set))
try:
    MoveV3.model_validate_json(cliente_antigo)
except ValidationError as erro:
    print(erro.errors()[0]["type"], erro.errors()[0]["loc"])
```

```output
jogador='ana' x=3 velocidade=1
['jogador', 'x']
missing ('velocidade',)
```

```notes
12 = "O campo novo tem um padrão."
18 = "O campo novo não tem padrão."
21 = "Um cliente antigo manda o formato antigo."
22 = "O padrão preenche a lacuna."
23 = "Só os campos que o cliente mandou são listados."
27 = "Sem padrão: `missing`."
```

## armadilha_campo_novo.py

{{quiz:c4-trap-1}}

## incidente_campo_perdido.log

{{quiz:c4-incident-1}}

# Extra: modelos no FastAPI

- Um modelo como parâmetro vira o corpo da requisição.
- Corpos inválidos respondem 422 com o caminho em `loc`.
- `response_model` filtra o que sai.

## ideia.md

```md
# Extra: modelos no FastAPI
- Um parâmetro de rota cujo tipo é um modelo é lido do corpo JSON: `def somar(placar: NovoPlacar)`. O FastAPI o valida com as mesmas regras do Pydantic.
- Um corpo que falha responde 422 e a rota nunca roda. O `loc` de cada erro começa com `body`, seguido do campo.
- `Field(ge=0)` e os outros limites funcionam igual aqui, e um corpo que não é JSON dá `json_invalid`.
- `response_model=JogadorSaida` filtra o que a rota envia. Campos que o modelo de saída não tem, como uma senha, ficam de fora da resposta.
- O modelo de saída é o contrato com o cliente. A rota pode devolver mais, e o modelo decide o que sai.
- Veja a documentação do FastAPI, "Request Body" e "Response Model".
```

```notes
2 = "A dica de modelo é o que faz dele um corpo."
3 = "Os mesmos erros, com `body` na frente do caminho."
5 = "O modelo de resposta é um filtro na saída."
6 = "A rota pode guardar mais do que o cliente pode ver."
```

## corpo.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient
from pydantic import BaseModel, Field


class NovoPlacar(BaseModel):
    jogador: str
    pontos: int = Field(ge=0)


app = FastAPI()


@app.post("/placares", status_code=201)
def somar_placar(placar: NovoPlacar) -> dict[str, object]:
    return {"salvo": placar.jogador, "pontos": placar.pontos}


cliente = TestClient(app)
resposta = cliente.post("/placares", json={"jogador": "ana", "pontos": 90})
print(resposta.status_code, resposta.json())
resposta = cliente.post("/placares", json={"jogador": "ana", "pontos": -5})
print(resposta.status_code, resposta.json()["detail"][0]["loc"], resposta.json()["detail"][0]["type"])
resposta = cliente.post("/placares", content="sem json", headers={"content-type": "application/json"})
print(resposta.status_code, resposta.json()["detail"][0]["type"])
```

```output
201 {'salvo': 'ana', 'pontos': 90}
422 ['body', 'pontos'] greater_than_equal
422 json_invalid
```

```notes
8 = "O mesmo tipo de limite de antes."
15 = "O parâmetro de modelo é lido do corpo."
16 = "A rota recebe um objeto já conferido."
22 = "Um placar negativo nunca chega à rota."
24 = "Um corpo que não é JSON também é recusado."
```

## resposta.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient
from pydantic import BaseModel


class NovoJogador(BaseModel):
    nome: str
    senha: str


class JogadorSaida(BaseModel):
    id: int
    nome: str


app = FastAPI()


@app.post("/jogadores", response_model=JogadorSaida)
def criar_jogador(jogador: NovoJogador) -> dict[str, object]:
    return {"id": 7, "nome": jogador.nome, "senha": jogador.senha}


cliente = TestClient(app)
resposta = cliente.post("/jogadores", json={"nome": "ana", "senha": "hunter2"})
print(resposta.status_code, resposta.json())
```

```output
200 {'id': 7, 'nome': 'ana'}
```

```notes
8 = "O modelo de entrada tem um campo secreto."
13 = "O modelo de saída não tem a senha."
19 = "O modelo de saída filtra a resposta."
21 = "A rota de fato guarda a senha."
26 = "A senha não está na resposta."
```
