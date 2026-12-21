# Etapa 6: quando o banco se comporta mal

Bancos ficam lentos, conexões caem, servidores reiniciam. Nesta etapa o
serviço passa a responder rápido e com clareza quando isso acontece, em vez
de travar, e deixa um banco em apuros se recuperar em vez de jogar mais
carga nele.

Ilhas: [Escala e Observabilidade](https://github.com/e-manuelb/lambdaria/tree/main/content/core/scale-observability)
(lições "Resiliência" e "Confiabilidade e incidentes") e
[Concorrência e Async](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/concurrency)
(lições "Async e await" e "Async na prática").

## O que o serviço precisa fazer

O contrato é [`stages/openapi.yaml`](../openapi.yaml). Em resumo:

**Um limite de tempo em toda chamada ao banco.** Uma chamada que passa de
`DB_TIMEOUT_MS` é abandonada. O pedido responde `503` com o código
`unavailable` e o cabeçalho `Retry-After` em segundos inteiros. Uma
gravação recusada (uma restrição violada) continua `500` com o código
`internal`: o banco respondeu, só disse não.

**Novas tentativas com espera crescente.** Uma leitura que falhou por um
motivo passageiro (conexão perdida, tempo esgotado) é tentada de novo, até
`DB_RETRY_ATTEMPTS` tentativas no total, esperando `DB_RETRY_BASE_MS` antes
da segunda, o dobro antes da terceira, e assim por diante. Assim uma queda
curta nunca chega ao cliente. Repetir uma gravação fica a seu critério: uma
gravação que chegou ao banco antes de a conexão cair seria aplicada duas
vezes, a não ser que seja idempotente.

**Um disjuntor (circuit breaker).** Depois de `BREAKER_THRESHOLD` chamadas
seguidas com falha, pare de chamar o banco por `BREAKER_COOL_DOWN_MS`:
todo pedido que precisa dele responde `503` na hora, com `Retry-After`
igual ao tempo que falta. Depois deixe uma chamada passar. Se ela der
certo, feche o disjuntor; se não, espere mais um período.

**A saúde continua de pé.** `GET /health` não toca no banco: diz que o
processo está vivo e responde `200` mesmo com o banco fora do ar.

As cinco configurações são variáveis de ambiente com valores padrão à sua
escolha (por exemplo 2000, 3, 100, 5 e 10000). Os testes usam valores
pequenos para rodar em segundos.

## Rode os testes da etapa

Os testes põem o [Toxiproxy](https://github.com/Shopify/toxiproxy) entre o
seu serviço e o Postgres e quebram a conexão de propósito: somam latência,
derrubam conexões e param de responder. Eles falam com a API do Toxiproxy
em `TOXIPROXY_URL` (padrão `http://127.0.0.1:8474`), criam um proxy
`postgres` que escuta na porta 15432 e repassa para `TOXIPROXY_UPSTREAM`
(padrão `postgres:5432`, o serviço do compose), e sobem o seu serviço com
um `DATABASE_URL` que passa por ele.

```sh
docker compose up -d postgres toxiproxy
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_6
```

Já tem um Postgres na sua máquina na porta 5432? Suba só o proxy com
`docker compose up -d --no-deps toxiproxy` e
`export TOXIPROXY_UPSTREAM=host.docker.internal:5432`.

## Pronto quando

`lambdaria / stage-6` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
