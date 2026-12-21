# Etapa 3: um banco de dados de verdade

Até aqui, reiniciar o serviço apagava todos os chamados. Nesta etapa os
dados vão para o PostgreSQL: o esquema sai de migrations, uma consulta
comum ganha um índice, e um pedido que grava várias linhas grava todas ou
nenhuma.

Ilhas: [Dados](https://github.com/e-manuelb/lambdaria/tree/main/content/core/data)
(lições "SQL e modelo relacional", "Migrations", "Índices" e "Transações,
ACID e isolamento") e
[Backend: Axum, Tokio e sqlx](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/backend)
(lição "sqlx e PostgreSQL").

## O que o serviço precisa fazer

O contrato é [`stages/openapi.yaml`](../openapi.yaml). Em resumo:

**Postgres a partir de `DATABASE_URL`.**

- O serviço lê a URL de conexão da variável de ambiente `DATABASE_URL` e
  guarda lá todos os chamados e todas as chaves de idempotência. Reiniciar
  não perde nada: o mesmo chamado, o mesmo próximo id, a mesma resposta
  para uma chave já usada.
- Ao subir num banco vazio, o serviço aplica as próprias migrations (onde
  elas ficam é escolha sua). Os testes olham dentro do banco, então os
  chamados ficam numa tabela chamada `tickets`, com as colunas `title` e
  `status`.
- `GET /tickets?status=open` (ou `in_progress`, `closed`) lista só os
  chamados com esse status, nas mesmas páginas por cursor da etapa 2.
  Outro valor dá `400` com o código `invalid_query`. Um índice em
  `tickets` que inclua a coluna `status` atende essa consulta.

**`POST /tickets/batch`, tudo ou nada.**

- O corpo é `{"items": [...]}` com de 1 a 100 chamados novos. A resposta é
  `201` com `{"items": [...]}`: todos os chamados criados, na mesma ordem.
- Um item inválido recusa o lote inteiro com `422`, e nada é criado.
- Se o banco recusar uma linha no meio do caminho, a resposta é `500` com
  o código `internal` e nenhum chamado do lote fica para trás. Uma
  transação em volta do lote inteiro resolve isso.

Os testes das etapas 0 a 2 precisam continuar passando, agora com o
Postgres.

## Rode os testes da etapa

O `docker-compose.yml` do template tem um Postgres para rodar localmente.
Cada teste cria um banco novo nele e o apaga no fim.

```sh
docker compose up -d postgres
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_3
```

No CI, todo job de etapa sobe esse mesmo Postgres para você.

## Pronto quando

`lambdaria / stage-3` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
