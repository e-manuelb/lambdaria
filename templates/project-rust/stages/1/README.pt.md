# Etapa 1: chamados

O serviço ganha o primeiro recurso de verdade: os chamados. Nesta etapa
você cria, lê, lista, altera e apaga chamados, responde com os códigos de
status certos e recusa entrada ruim com um erro claro.

Ilha: [HTTP e Segurança](https://github.com/e-manuelb/lambdaria/tree/main/content/core/http-security)
(lições "HTTP e REST de verdade" e "Desenho de APIs e OpenAPI"). Para o lado
do Rust, ajudam as lições "Rotas com Axum" e "Serde e JSON" da ilha
[Backend: Axum, Tokio e sqlx](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/backend).

## O que o serviço precisa fazer

O contrato é [`stages/openapi.yaml`](../openapi.yaml): cada rota, campo,
código de status e código de erro que os testes conferem está escrito lá.
Em resumo:

| Pedido | Resposta |
|---|---|
| `POST /tickets` | `201`, o chamado e `Location: /tickets/{id}` |
| `GET /tickets/{id}` | `200` e o chamado, ou `404` |
| `GET /tickets` | `200` e `{"items": [...]}`, do mais antigo ao mais novo |
| `PATCH /tickets/{id}` | `200` e o chamado, mudando só os campos enviados |
| `DELETE /tickets/{id}` | `204` sem corpo, ou `404` |

- Um chamado tem `id` (dado pelo serviço, sempre crescente), `title`,
  `description`, `status` (`open`, `in_progress`, `closed`; chamado novo
  começa `open`) e `priority` (`low`, `normal`, `high`).
- Corpo que não é JSON dá `400` com o código `invalid_json`. JSON que quebra
  uma regra (sem título, título em branco ou longo demais, valor ou campo
  desconhecido) dá `422` com o código `validation_failed`. Todo corpo de
  erro é `{"error": {"code": "...", "message": "..."}}`.
- Os limites de tamanho contam caracteres, não bytes.

Por enquanto, guarde os chamados na memória (um mapa atrás de uma trava
basta); o banco de dados vem na etapa 3. Dica: veja o que o seu extrator de
JSON responde para um JSON com valor errado, como um número onde se espera
uma palavra; o contrato quer `422` nesse caso, não `400`.

## Rode os testes da etapa

```sh
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_1
```

Cada teste sobe o seu serviço numa porta livre e fala com ele por HTTP. Dá
para fazer as mesmas chamadas à mão com `cargo run` e `curl`:

```sh
curl -i -X POST localhost:8080/tickets \
  -H 'Content-Type: application/json' -d '{"title":"Impressora pegando fogo"}'
```

Os testes da etapa 0 também precisam continuar passando.

## Pronto quando

`lambdaria / stage-1` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
