# Etapa 4: quem está pedindo

Até aqui qualquer um lia e mudava qualquer chamado. Nesta etapa entram
usuários com tokens bearer, cada chamado passa a ser de quem o criou, e o
serviço põe limites no que um cliente pode mandar.

Ilha: [HTTP e Segurança](https://github.com/e-manuelb/lambdaria/tree/main/content/core/http-security)
(lições "Sessão, token e JWT", "OWASP Top 10" e "Segurança de API a
fundo").

## O que o serviço precisa fazer

O contrato é [`stages/openapi.yaml`](../openapi.yaml). Em resumo:

**Usuários e tokens.**

- `POST /users` com `{"name": "ana"}` não precisa de token. Responde `201`
  com `{"id", "name", "token"}`. O nome tem de 1 a 50 caracteres
  (`A-Z a-z 0-9 - _`); outro nome dá `422`, e um nome já usado dá `409`
  com o código `name_taken`.
- Toda rota de `/tickets` precisa de `Authorization: Bearer <token>`. Sem
  token, com um token desconhecido ou com outro esquema, a resposta é `401`
  com o código `unauthorized` e o cabeçalho `WWW-Authenticate: Bearer`.
  `GET /health` continua aberto.
- Os tokens são longos e aleatórios, e o banco nunca os guarda como texto
  puro: guarde um hash (SHA-256 serve para tokens aleatórios) e compare
  hashes.
- **O usuário seed.** Quando a variável `AUTH_SEED_TOKEN` está definida, o
  serviço aceita o valor dela como token de um usuário chamado `seed`. Os
  auxiliares de teste a definem e a mandam em todo pedido, então os testes
  das etapas 0 a 3 continuam passando sem saber de usuários. Em produção,
  deixe-a sem valor.

**Cada usuário vê só os próprios chamados.**

- As listas mostram só os chamados de quem pede. Um chamado de outro
  usuário dá `404` com o código `not_found` em `GET`, `PATCH` e `DELETE`, e
  continua como estava. `404` em vez de `403`: a resposta nem conta que o
  id existe.
- As chaves de idempotência são de cada usuário: dois usuários podem usar
  a mesma chave sem ver a resposta um do outro.

**Limites na entrada.**

- Um corpo com mais de 64 KiB (65 536 bytes) dá `413` com o código
  `payload_too_large`, em qualquer rota.
- Os campos mantêm os limites com um token válido (título até 200
  caracteres, descrição até 5 000): `422`.
- Texto que parece SQL é só texto: é guardado e devolvido como chegou.
  Passe os valores como parâmetros nas consultas; nunca os cole no SQL.

## Rode os testes da etapa

Postgres como na etapa 3:

```sh
docker compose up -d postgres
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_4
```

## Pronto quando

`lambdaria / stage-4` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
