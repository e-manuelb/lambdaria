# Etapa 2: páginas e repetições seguras

Duas coisas que toda API de verdade precisa. A lista de chamados cresce,
então ela vem em páginas. E um cliente que perdeu a conexão depois de mandar
um pedido precisa poder mandá-lo de novo sem criar o chamado duas vezes.

Ilha: [HTTP e Segurança](https://github.com/e-manuelb/lambdaria/tree/main/content/core/http-security)
(lições "Desenho de APIs e OpenAPI", para cursores, e "Coleções e escritas
seguras", para chaves de idempotência).

## O que o serviço precisa fazer

O contrato continua sendo [`stages/openapi.yaml`](../openapi.yaml). Em
resumo:

**Paginação por cursor em `GET /tickets`.**

- `limit` de 1 a 100, 20 por padrão. Qualquer outro valor dá `400` com o
  código `invalid_query`.
- Toda página é `{"items": [...], "next_cursor": ...}`. `next_cursor` é
  `null` quando nenhum chamado vem depois da página; se não, é um texto para
  mandar de volta como `?cursor=...` e pedir a próxima.
- O cursor é opaco (só o seu serviço o lê) e usa só caracteres seguros em
  URL (`A-Z a-z 0-9 - _ . ~`). Um cursor que o seu serviço não fez dá `400`
  com o código `invalid_cursor`.
- Seguindo os cursores da primeira à última página, cada chamado aparece
  exatamente uma vez, em ordem, mesmo quando chamados são criados ou
  apagados entre duas páginas. Por isso o cursor diz "depois deste chamado",
  e não "pule N chamados".

**Chaves de idempotência em `POST /tickets`.**

- Com o cabeçalho `Idempotency-Key` (de 1 a 255 caracteres; se não, `400`,
  `invalid_idempotency_key`), o primeiro pedido cria o chamado e o serviço
  guarda a resposta.
- A mesma chave com o mesmo corpo recebe a mesma resposta (`201`, o mesmo
  corpo e o mesmo `Location`) e não cria nada, mesmo que o chamado tenha
  mudado depois.
- A mesma chave com outro corpo dá `422`, `idempotency_key_reused`.
- Vários pedidos com a mesma chave no mesmo instante criam um só chamado.
  Cada um responde esse chamado, ou `409` com o código `conflict` enquanto o
  primeiro ainda está rodando.
- Sem o cabeçalho, nada muda em relação à etapa 1.

Os dados ainda podem ficar na memória. Os testes das etapas 0 e 1 precisam
continuar passando.

## Rode os testes da etapa

```sh
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_2
```

## Pronto quando

`lambdaria / stage-2` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
