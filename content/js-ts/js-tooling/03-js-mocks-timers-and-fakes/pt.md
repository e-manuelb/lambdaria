+++
title = "Mocks, timers e dublês"
npc = "Mestre Amaro Pêndulo"
hello = [
  "Ouça o pêndulo. Um teste que espera o relógio de verdade é um teste que ninguém quer rodar.",
  "Hoje o tempo anda quando você mandar, e o mundo lá fora responde com as suas próprias palavras.",
]
after = "No compasso. Troque o que você não controla, dê a cada teste o seu próprio estado e não deixe nenhum depender do relógio da parede."

[techniques.mock-the-timers-not-the-wait]
name = "Simule os timers, não espere"
desc = "O `mock.timers` anda num relógio falso com `tick`, e um prazo de dez segundos é testado na hora e sempre igual."

[techniques.pass-the-clock-as-a-parameter]
name = "Receba o relógio de fora"
desc = "Código que recebe `now` como parâmetro pode ser testado em qualquer instante, sem mexer em globais."

[techniques.give-each-test-fresh-state]
name = "Dê estado novo a cada teste"
desc = "Crie os objetos dentro do teste ou no `beforeEach`. Estado que sobrevive de um teste a outro faz a ordem importar."
+++

# Funções e métodos simulados

- `t.mock.fn` registra chamadas.
- `t.mock.method` troca um método.
- Ele volta ao normal depois do teste.

## ideia.md

```md
# Funções e métodos simulados
- Um mock é um substituto que você controla, e o teste nunca manda mensagem nem cobra cartão de verdade.
- `t.mock.fn(impl)` cria uma função que roda `impl` e lembra de cada chamada.
- `t.mock.method(objeto, nome, impl)` troca um método de um objeto existente.
- Sem implementação, `t.mock.method` registra as chamadas e o método original ainda roda.
- `mock.callCount()` diz quantas chamadas houve. `mock.calls[i]` guarda `arguments` e `result`.
- Mocks feitos por `t.mock` são desfeitos no fim do teste. O objeto `mock` importado não se desfaz sozinho.
- Confira o que importa: que a mensagem saiu uma vez, para a pessoa certa.
- Veja a documentação do Node.js, "Test runner", seção sobre mocks.
```

```notes
2 = "Sem mundo real."
6 = "Desfeito para você."
```

## simulacros.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const correio = {
  enviar(para: string): string { throw new Error("sem rede nos testes"); },
};
const avisar = (nomes: string[]) => nomes.map((n) => correio.enviar(n));

test("avisa cada nome", (t) => {
  const envio = t.mock.method(correio, "enviar", () => "na fila");
  assert.deepStrictEqual(avisar(["ana", "bia"]), ["na fila", "na fila"]);
  assert.equal(envio.mock.callCount(), 2);
  assert.deepStrictEqual(envio.mock.calls[1]?.arguments, ["bia"]);
});
test("o método real voltou", () => {
  assert.throws(() => correio.enviar("ana"), /sem rede/);
});
test("registra um callback", (t) => {
  const dobro = t.mock.fn((n: number) => n * 2);
  dobro(5);
  assert.equal(dobro.mock.calls[0]?.result, 10);
});
```

```output
✔ avisa cada nome (0ms)
✔ o método real voltou (0ms)
✔ registra um callback (0ms)
ℹ tests 3
ℹ suites 0
ℹ pass 3
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
10 = "Trocado só neste teste."
13 = "Com o que foi chamado."
16 = "O de verdade outra vez."
```

## sequencia.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

test("responde diferente a cada chamada", (t) => {
  const proximo = t.mock.fn(() => "esgotado");
  proximo.mock.mockImplementationOnce(() => "fresco");

  assert.equal(proximo(), "fresco");
  assert.equal(proximo(), "esgotado");
});
```

```output
✔ responde diferente a cada chamada (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
6 = "Só para a próxima chamada."
```

## incidente_chamadas.log

{{quiz:c1-incident-1}}

# Tempo de mentira

- `mock.timers` manda no relógio.
- `tick` faz o relógio andar.
- Sem espera de verdade.

## ideia.md

```md
# Tempo de mentira
- Um teste que espera dez segundos de verdade é lento e, numa máquina ocupada, pode falhar sem motivo.
- `t.mock.timers.enable({ apis: ["setTimeout"] })` troca as funções de timer por falsas.
- `t.mock.timers.tick(ms)` avança o relógio falso e roda os callbacks que venceram.
- Os timers vencidos rodam na ordem do prazo. Um timer criado por um callback conta a partir dali e pode pedir outro `tick`.
- Ligue antes de o código criar o timer: um timer já criado continua no tempo real.
- Some `"Date"` a `apis`, com `now`, para controlar também `Date.now()` e `new Date()`.
- Teste os dois lados do prazo: um milissegundo antes e exatamente nele.
```

```notes
3 = "Falso daqui em diante."
5 = "A ordem importa."
```

## prazo.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

function vencer(ms: number, aoVencer: () => void) {
  setTimeout(aoVencer, ms);
}

test("libera a mesa depois de 10 s", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const liberar = t.mock.fn();
  vencer(10_000, liberar);
  t.mock.timers.tick(9_999);
  assert.equal(liberar.mock.callCount(), 0);
  t.mock.timers.tick(1);
  assert.equal(liberar.mock.callCount(), 1);
});
test("a data segue o relógio falso", (t) => {
  t.mock.timers.enable({ apis: ["Date"], now: 0 });
  t.mock.timers.tick(60_000);
  assert.equal(new Date().toISOString(), "1970-01-01T00:01:00.000Z");
});
```

```output
✔ libera a mesa depois de 10 s (0ms)
✔ a data segue o relógio falso (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
9 = "Antes de o timer existir."
12 = "Ainda não."
14 = "Agora venceu."
```

## batimento.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

function batimento(bater: () => void) {
  const temporizador = setInterval(bater, 1_000);
  return () => clearInterval(temporizador);
}

test("bate uma vez por segundo até parar", (t) => {
  t.mock.timers.enable({ apis: ["setInterval"] });
  const bater = t.mock.fn();
  const parar = batimento(bater);

  t.mock.timers.tick(1_000);
  t.mock.timers.tick(1_000);
  parar();
  t.mock.timers.tick(5_000);

  assert.equal(bater.mock.callCount(), 2);
});
```

```output
✔ bate uma vez por segundo até parar (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
10 = "Intervalos também são falsos."
16 = "Depois disto, silêncio."
```

## armadilha_espera.test.ts

{{quiz:c2-trap-1}}

# Relógios injetados e dublês

- Passe o relógio de fora.
- Um dublê é um objeto pequeno.
- Prefira isso a alterar módulos.

## ideia.md

```md
# Relógios injetados e dublês
- Em vez de chamar `Date.now()` lá dentro, o código recebe uma função que devolve a hora.
- Em produção passa `Date.now`, no teste passa uma variável que ele controla.
- Um dublê é uma implementação mínima de uma interface, como um `find` que responde a partir de duas entradas.
- O `mock.module` troca um import, mas é experimental e pede `--experimental-test-module-mocks`.
- Um parâmetro aparece na assinatura. Um módulo alterado é mágica escondida.
- A Lambdaria faz isso em Rust: o `Clock` em `crates/server/src/clock.rs` tem um modo manual, e o `KeySource` em `receipt.rs` é um trait.
```

```notes
2 = "O tempo como parâmetro."
5 = "Ainda experimental."
```

## relogio.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

type Relogio = () => number;
const criarFichas = (agora: Relogio) => ({
  emitir: (duracao: number) => agora() + duracao,
  vale: (fim: number) => agora() < fim,
});

test("vence exatamente no prazo", () => {
  let hora = 1_000;
  const fichas = criarFichas(() => hora);
  const fim = fichas.emitir(60);
  hora = 1_059;
  assert.equal(fichas.vale(fim), true);
  hora = 1_060;
  assert.equal(fichas.vale(fim), false);
});

interface Cofre { achar(id: string): string | undefined }
const dono = (cofre: Cofre, id: string) => cofre.achar(id) ?? "ninguém";

test("um cofre falso cabe em poucas linhas", () => {
  const falso: Cofre = { achar: (id) => (id === "k1" ? "ana" : undefined) };
  assert.equal(dono(falso, "k1"), "ana");
  assert.equal(dono(falso, "k2"), "ninguém");
});
```

```output
✔ vence exatamente no prazo (0ms)
✔ um cofre falso cabe em poucas linhas (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
5 = "O relógio vem de fora."
16 = "Mova o tempo à mão."
24 = "Sem biblioteca."
```

## caixa.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

interface Carteiro { enviar(para: string): void }

class CaixaDeSaida {
  enviados: string[] = [];
  enviar(para: string) { this.enviados.push(para); }
}

const saudar = (carteiro: Carteiro, nomes: string[]) =>
  nomes.forEach((nome) => carteiro.enviar(nome));

test("o dublê lembra o que foi enviado", () => {
  const caixa = new CaixaDeSaida();
  saudar(caixa, ["ana", "bia"]);
  assert.deepStrictEqual(caixa.enviados, ["ana", "bia"]);
});
```

```output
✔ o dublê lembra o que foi enviado (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
6 = "Um dublê com memória."
```

## incidente_relogio.log

{{quiz:c3-incident-1}}

# Testando rotas com inject

- `inject` não usa porta.
- Crie o app dentro do teste.
- Feche-o depois.

## ideia.md

```md
# Testando rotas com inject
- Uma função `criarApp()` que devolve o app sem chamar `listen` é o que um teste precisa.
- `await app.inject({ method, url, payload })` passa o pedido por rotas, hooks e validação.
- Um handler que lança vira uma resposta 500, e o `inject` resolve normalmente.
- A resposta tem `statusCode`, `json()`, `body` e `headers`.
- Passe as dependências ao `criarApp`, como o estoque, para cada teste ter as suas.
- `t.after(() => app.close())` fecha o app mesmo quando uma verificação falha.
- Veja a documentação do Fastify, "Testing".
```

```notes
2 = "Crie, não escute."
6 = "Limpeza que sempre roda."
```

## rotas.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";
import Fastify from "fastify";

function criarApp(estoque: Map<string, number>) {
  const app = Fastify();
  app.post<{ Params: { id: string } }>("/prateleiras/:id/retirar", async (req, reply) => {
    const sobra = estoque.get(req.params.id) ?? 0;
    if (sobra === 0) return reply.code(409).send({ erro: "vazia" });
    estoque.set(req.params.id, sobra - 1);
    return { sobra: sobra - 1 };
  });
  return app;
}

test("retira até a prateleira esvaziar", async (t) => {
  const app = criarApp(new Map([["a1", 1]]));
  t.after(() => app.close());
  const url = "/prateleiras/a1/retirar";
  const primeira = await app.inject({ method: "POST", url });
  assert.equal(primeira.statusCode, 200);
  assert.deepStrictEqual(primeira.json(), { sobra: 0 });
  const segunda = await app.inject({ method: "POST", url });
  assert.equal(segunda.statusCode, 409);
});
```

```output
✔ retira até a prateleira esvaziar (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
5 = "O estado entra por fora."
18 = "Fechado mesmo com falha."
20 = "Nenhuma porta é aberta."
```

## esquema.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";
import Fastify from "fastify";

const esquema = {
  querystring: {
    type: "object",
    required: ["tamanho"],
    properties: { tamanho: { type: "integer" } },
  },
};

test("recusa a consulta sem o campo", async (t) => {
  const app = Fastify();
  app.get("/copos", { schema: esquema }, async () => ({ ok: true }));
  t.after(() => app.close());

  const ruim = await app.inject({ url: "/copos" });
  const bom = await app.inject({ url: "/copos?tamanho=2" });

  assert.equal(ruim.statusCode, 400);
  assert.equal(bom.statusCode, 200);
});
```

```output
✔ recusa a consulta sem o campo (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
5 = "O contrato da rota."
21 = "A validação rodou, o handler não."
```

## incidente_rotas.log

{{quiz:c4-incident-1}}

# Extra: o que torna testes instáveis

- Um teste instável passa e falha com o mesmo código.
- Estado compartilhado, tempo real e ordem são causas comuns.
- Embaralhe a ordem para achá-los.

## ideia.md

```md
# Extra: o que torna testes instáveis
- Uma variável no nível do módulo vive enquanto o arquivo vive, e um teste deixa algo para o seguinte.
- `beforeEach(fn)` roda antes de cada teste e é um bom lugar para criar objetos novos.
- `--test-randomize` roda os testes em ordem aleatória, e `--test-random-seed` repete uma ordem.
- Rede real, relógio real e portas fixas são outras fontes de sorte.
- Rodar de novo até passar esconde o defeito. Descubra do que o teste depende.
```

```notes
3 = "Recomeço a cada vez."
6 = "Sorte não é conserto."
```

## comandos.sh

```bash
set -e
# ordem aleatória, para expor dependências escondidas
node --test --test-randomize
# repete uma ordem, com a semente impressa pelo runner
node --test --test-random-seed=1234
```

```notes
5 = "A mesma ordem outra vez."
```

## novo.test.ts

```typescript
import { beforeEach, test } from "node:test";
import assert from "node:assert/strict";

let cesta: string[];

beforeEach(() => {
  cesta = [];
});

test("põe pão", () => {
  cesta.push("pão");
  assert.equal(cesta.length, 1);
});
test("põe leite", () => {
  cesta.push("leite");
  assert.equal(cesta.length, 1);
});
```

```output
✔ põe pão (0ms)
✔ põe leite (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
6 = "Recriada antes de cada teste."
```
