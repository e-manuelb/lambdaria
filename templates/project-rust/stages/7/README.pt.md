# Etapa 7: enxergar o que o serviço faz

Um serviço em produção é uma caixa-preta, a não ser que conte o que
acontece lá dentro. Nesta etapa cada requisição deixa três rastros: uma
linha de log que uma máquina consegue ler, números que um painel consegue
desenhar e um trace id que amarra uma requisição de ponta a ponta entre
serviços.

Ilhas: [Escala e Observabilidade](https://github.com/e-manuelb/lambdaria/tree/main/content/core/scale-observability)
(lição "Logs, métricas e traces") e
[Runtime e Desempenho](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/performance)
(lição "Perfil de execução e benchmarks").

## O que o serviço precisa fazer

O contrato é o [`stages/openapi.yaml`](../openapi.yaml). Em resumo:

**Logs em JSON no stdout.** Toda linha que o serviço escreve no stdout é
um objeto JSON com um `level` em texto (`trace`, `debug`, `info`, `warn`
ou `error`) e um `msg` em texto, não vazio. Cada requisição escreve
exatamente uma linha com o campo `status`, com `method`, `path`, `status`
(número), `duration_ms` (o tempo medido, número) e `trace_id`. `path` é o
modelo da rota (`/tickets/{id}`), nunca o caminho cru, para que um milhão
de tickets não vire um milhão de valores diferentes.

**Trace ids.** Uma requisição com um cabeçalho W3C `traceparent` válido
(`00-<32 hex>-<16 hex>-<2 hex>`, minúsculo, versão `00`, ids que não sejam
só zeros) mantém o seu trace id; sem ele, ou com um inválido, ganha um id
aleatório novo. Toda resposta de toda operação, erros inclusive, traz o
trace id no cabeçalho `X-Trace-Id`. Os eventos da etapa 5 ganham o campo
`trace_id`: o trace id da requisição que fez a mudança.

**Métricas.** `GET /metrics`, sem token, responde no formato de texto do
Prometheus (`text/plain`) com um contador `http_requests_total` com os
rótulos `method`, `route` e `status`, e um histograma
`http_request_duration_seconds` com os rótulos `method` e `route` (mais
`le` nos baldes). Toda requisição conta, erros inclusive.

**Nada de segredo no log.** Nenhum token (o do seed, o de um usuário ou um
errado) e nenhum campo `Authorization` chega ao stdout ou ao stderr.

Pode usar crates como `tracing` ou um cliente do Prometheus, ou escrever
as linhas JSON e o formato de texto você mesmo: os dois são pequenos.

## Rode os testes da etapa

Os testes leem o que o seu serviço escreve no stdout. Um deles deixa o
Postgres lento pelo Toxiproxy (veja a etapa 6) para conferir os tempos
medidos.

```sh
docker compose up -d postgres toxiproxy
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_7
```

## Pronto quando

`lambdaria / stage-7` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
