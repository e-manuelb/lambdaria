# Etapa 8: fechar a trilha

A última etapa não acrescenta recurso. Ela confere que tudo o que você
construiu funciona junto, como um serviço só, usado por um cliente do
cadastro à última requisição, e pede que você escreva por que ele é feito
do jeito que é.

Ilhas: [Runtime e Desempenho](https://github.com/e-manuelb/lambdaria/tree/main/content/rust/performance),
a última ilha de Rust, e
[Escala e Observabilidade](https://github.com/e-manuelb/lambdaria/tree/main/content/core/scale-observability)
(lição "Prontidão para produção").

## O que o serviço precisa fazer

**Passar nas etapas 0 a 7, em todas.** No CI, o job `lambdaria / stage-8`
só roda depois que todos os jobs das etapas anteriores passaram no mesmo
commit; se um falhar, a etapa 8 é pulada.

**Funcionar de ponta a ponta.** Os testes fazem uma sessão longa com um
serviço só: dois usuários se cadastram, criam tickets (um com chave de
idempotência, enviado duas vezes), criam um lote, percorrem a lista em
páginas, mudam e apagam tickets e só enxergam os seus. Depois conferem os
eventos que o receptor recebeu (versões, trace ids), mandam um evento de
atribuição e a sua repetição, deixam o Postgres lento demais por um
instante (`503` rápido, depois recuperação) e leem as métricas e os logs
de tudo isso. Nada novo: cada regra é de uma etapa anterior, agora num
fluxo só.

**Explicar o seu design.** Escreva um `DESIGN.md` na raiz do seu
repositório (ao lado do `Cargo.toml`) com estes títulos de nível 2, cada
um seguido de pelo menos uma linha de texto:

- `## Architecture`: os módulos e o caminho de uma requisição por eles;
- `## Data`: as tabelas, as chaves e os índices, e por quê;
- `## Reliability`: timeouts, novas tentativas, o disjuntor, idempotência,
  a outbox;
- `## Observability`: logs, métricas e trace ids;
- `## Trade-offs`: o que você escolheu não fazer, e quando mudaria.

Os títulos ficam em inglês, como no resto do repositório. Como os testes
leem o arquivo:

- Um título é uma linha, fora de bloco de código cercado, que começa com
  `#`. Um título de nível 2 é exatamente `## ` e o nome (os nomes acima,
  com as mesmas maiúsculas), sem espaço antes; espaços no fim não
  importam.
- Um bloco de código cercado começa numa linha que abre (depois de
  espaços, se houver) com três crases ou três tils e termina na próxima
  linha que abre com os mesmos três caracteres. Um `# comentário` dentro
  dele é código, não título.
- Uma seção vai do seu título até o próximo título de qualquer nível. Ela
  tem texto quando uma das suas linhas não está em branco e não é linha de
  cerca (código dentro do bloco conta como texto).

É só isso que eles conferem; o que você escreve é para você e para quem
ler o seu código depois.

## Rode os testes da etapa

```sh
docker compose up -d postgres toxiproxy
export DATABASE_URL=postgres://tickets:tickets-local@localhost:5432/tickets
LAMBDARIA_SUITES_PATH=stages scripts/fetch-suites.sh
cargo test -p stage-tests --test stage_8
```

## Pronto quando

`lambdaria / stage-8` fica verde no último commit da sua branch principal.
Aí é só apertar "Verificar meu CI" na tela do projeto, no Lambdaria.
