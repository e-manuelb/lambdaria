# Etapa 5: avisando os outros

Outros sistemas querem saber quando um chamado muda, e alguns querem
avisar coisas de volta ao serviço. Nesta etapa cada mudança vira um
evento publicado, sem perder evento e sem evento de mudança que não
aconteceu, e o serviço consome eventos que podem chegar repetidos ou fora
de ordem.

Ilhas: [Arquitetura](https://github.com/e-manuelb/lambdaria/tree/main/content/core/architecture)
(lições "Entrega garantida: idempotência e outbox" e "Arquitetura
orientada a eventos") e [Concorrência e Async](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/concurrency)
(lições "Troca de mensagens com canais" e "Async na prática").

## O que o serviço precisa fazer

O contrato é [`stages/openapi.yaml`](../openapi.yaml). Em resumo:

**Toda mudança grava um evento, na mesma transação.**

- Criar, mudar e apagar um chamado (lotes também) grava uma linha numa
  tabela chamada `outbox`, na mesma transação da mudança. Os testes leem
  essa tabela: ela precisa de uma coluna de texto `event_type`. Se a
  mudança é desfeita, o evento também é; se o evento não pode ser gravado,
  a mudança falha (`500`, código `internal`).
- O evento é JSON:
  `{"id", "type", "ticket_id", "version", "ticket"}`. `id` é único por
  evento; `type` é `ticket.created`, `ticket.updated` ou `ticket.deleted`;
  `version` é 1 quando o chamado é criado e cresce um a cada mudança;
  `ticket` é o chamado como a API o responderia, ou `null` depois de
  apagado.

**Um relay entrega a outbox.**

- Com `EVENT_SINK_URL` definida, uma tarefa em segundo plano manda cada
  evento como corpo de `POST <EVENT_SINK_URL>`, do mais antigo ao mais
  novo. Sem ela, os eventos só ficam na outbox.
- Resposta `2xx` quer dizer entregue. Qualquer outra, ou nenhuma, quer
  dizer "tente de novo depois", com pausas cada vez maiores entre as
  tentativas. Um evento só é marcado como entregue depois que o destino o
  aceitou, então ele sobrevive a um reinício: a entrega é *pelo menos uma
  vez*, e cópias são normais.

**`POST /events` consome eventos de atribuição.**

- O corpo é `{"id", "type": "ticket.assigned", "ticket_id", "version",
  "assignee"}`; `assignee` é um nome (1 a 50 de `A-Z a-z 0-9 - _`) ou
  `null` para tirar a atribuição. Outros formatos dão `422`.
- A resposta é sempre `200` com `{"status": ...}`: `applied`; `duplicate`
  quando esse `id` já foi visto (nada muda, mesmo que as duas cópias
  cheguem no mesmo instante); `stale` quando a atribuição do chamado já
  tem essa versão ou uma mais nova.
- Precisa de token, e o chamado tem de ser de quem chama (senão, `404`).
  Os ids de evento são de cada usuário, como as chaves de idempotência.
- `GET /tickets/{id}/assignment` responde
  `{"ticket_id", "assignee", "version"}`: `null` e `0` antes de qualquer
  evento.

## Rode os testes da etapa

Postgres como na etapa 3. Os testes sobem o destino dos eventos eles
mesmos, em 127.0.0.1, e passam o endereço ao seu serviço em
`EVENT_SINK_URL`:

```sh
docker compose up -d postgres
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_5
```

## Pronto quando

`lambdaria / stage-5` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
