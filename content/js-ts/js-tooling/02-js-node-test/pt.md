+++
title = "Testes com node:test"
npc = "Mestra Benedita Prumo"
hello = [
  "Segure o prumo. Um muro que parece reto só é reto depois que alguém confere.",
  "Hoje você escreve conferências que falham quando devem, e aprende a ler o que elas dizem.",
]
after = "Reto e certo. Verifique algo de verdade, espere o que demora e leia o diff antes de mexer no código."

[techniques.await-every-async-assertion]
name = "Espere toda verificação assíncrona"
desc = "`assert.rejects` devolve uma promise. Sem `await`, o teste termina antes da conferência e a falha aparece depois, se aparecer."

[techniques.compare-the-whole-value]
name = "Compare o valor inteiro"
desc = "`assert.deepStrictEqual` confere cada campo e tipo. Conferir um só campo deixa o vizinho errado passar."

[techniques.count-assertions-with-plan]
name = "Conte as verificações"
desc = "`t.plan(n)` reprova o teste quando rodam menos verificações que o esperado, e assim um laço sobre lista vazia não passa calado."
+++

# O primeiro teste

- O `node:test` já vem embutido.
- O `assert` confere, e uma conferência falha reprova o teste.
- `node --test` roda os arquivos e relata.

## ideia.md

```md
# O primeiro teste
- `node:test` vem com o Node: não há pacote para instalar. `test(nome, fn)` declara um teste.
- `node:assert/strict` compara de forma estrita: `assert.equal` usa `Object.is`, sem converter tipos.
- `node --test` acha e roda os arquivos de teste. Um arquivo `*.test.ts` é encontrado.
- O relator `spec` imprime uma linha por teste e um resumo.
- Um teste passa quando a função retorna, ou a promise resolve, sem lançar.
- Então um teste sem verificação passa e só prova que nada lançou.
- Veja a documentação do Node.js, "Test runner" e "Assert".
```

```notes
2 = "Nada a instalar."
7 = "Silêncio não é prova."
```

## primeiro.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const paes = (farinha: number) => Math.floor(farinha / 500);

test("500 g dao um pao", () => {
  assert.equal(paes(500), 1);
});
test("sobra de farinha nao e pao", () => {
  assert.equal(paes(1400), 2);
});
```

```output
✔ 500 g dao um pao (0ms)
✔ sobra de farinha nao e pao (0ms)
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
2 = "A variante estrita."
7 = "O obtido primeiro, o esperado depois."
```

## conferencias.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const recibo = "pedido 42: sopa, pão";

test("várias formas de conferir", () => {
  assert.ok(recibo.length > 0);
  assert.notEqual(recibo, "");
  assert.match(recibo, /42/);
  assert.doesNotMatch(recibo, /peixe/);
});
```

```output
✔ várias formas de conferir (0ms)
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
9 = "Uma expressão regular sobre texto."
```

## armadilha_fechamento.test.ts

{{quiz:c1-trap-1}}

# Agrupar e comparar

- `describe` agrupa, `it` declara.
- `deepStrictEqual` compara estruturas.
- `throws` e `rejects` conferem falhas.

## ideia.md

```md
# Agrupar e comparar
- `describe(nome, fn)` agrupa testes relacionados, e `it` é outro nome de `test`.
- `assert.equal` compara objetos por referência. `assert.deepStrictEqual` compara o conteúdo, campo a campo.
- `assert.throws(fn, Classe)` chama `fn` e espera que lance aquele tipo de erro.
- `assert.rejects(promise, /texto/)` faz o mesmo com uma promise e devolve uma promise, então use `await`.
- Um segundo argumento restringe o que conta: uma classe de erro, uma expressão regular ou um objeto com campos.
- `assert.ok(valor)` só confere se o valor é verdadeiro, o que raramente basta.
- Veja a documentação do Node.js, "Assert".
```

```notes
3 = "Referência ou conteúdo."
5 = "A conferência também é assíncrona."
```

## pedido.test.ts

```typescript
import { describe, it } from "node:test";
import assert from "node:assert/strict";

function pedir(prato: string, qtd: number) {
  if (qtd < 1) throw new RangeError("qtd deve ser positiva");
  return { prato, qtd, adicionais: [] as string[] };
}
const estoque = async () => Promise.reject(new Error("cozinha fechada"));

describe("pedidos", () => {
  it("monta o registro inteiro", () => {
    assert.deepStrictEqual(pedir("sopa", 2), { prato: "sopa", qtd: 2, adicionais: [] });
  });
  it("recusa zero", () => {
    assert.throws(() => pedir("sopa", 0), RangeError);
  });
  it("avisa cozinha fechada", async () => {
    await assert.rejects(estoque(), /fechada/);
  });
});
```

```output
▶ pedidos
  ✔ monta o registro inteiro (0ms)
  ✔ recusa zero (0ms)
  ✔ avisa cozinha fechada (0ms)
✔ pedidos (0ms)
ℹ tests 3
ℹ suites 1
ℹ pass 3
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
12 = "Todos os campos, inclusive `adicionais`."
15 = "Uma função, para o `assert` chamar."
18 = "Sem `await`, nada é conferido aqui."
```

## ganchos.test.ts

```typescript
import { after, before, beforeEach, describe, it } from "node:test";
import assert from "node:assert/strict";

describe("bandeja", () => {
  let itens: string[];

  before(() => console.log("abrir"));
  beforeEach(() => {
    itens = ["pão"];
  });
  after(() => console.log("fechar"));

  it("recebe mais um", () => {
    itens.push("sopa");
    assert.equal(itens.length, 2);
  });
  it("começa de novo", () => {
    assert.deepStrictEqual(itens, ["pão"]);
  });
});
```

```output
abrir
fechar
▶ bandeja
  ✔ recebe mais um (0ms)
  ✔ começa de novo (0ms)
✔ bandeja (0ms)
ℹ tests 2
ℹ suites 1
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
7 = "Uma vez para o grupo."
8 = "Antes de cada teste."
```

# Lendo uma falha

- Um teste vermelho diz o que esperava.
- `+ actual - expected` mostra a diferença.
- A pilha aponta a sua linha.

## ideia.md

```md
# Lendo uma falha
- Um `assert` que falha lança um `AssertionError`, e o relatório mostra a mensagem e os dois valores.
- Num diff, as linhas com `+` são o que o código produziu, as com `-` o que você esperava.
- A primeira linha da pilha dentro do seu arquivo é a conferência que falhou. As linhas `node:internal` são o executor.
- O processo sai com código 1, e o CI para.
- Decida qual lado está errado antes de editar: o código ou a expectativa.
- Use `node --test --test-name-pattern=precos` para rodar só os testes cujo nome combina.
```

```notes
3 = "Mais é o código, menos é o desejo."
4 = "Ache primeiro o seu arquivo."
```

## soma.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const somar = (precos: number[]) => precos.reduce((soma, p) => soma + p, 0);

test("soma os precos", () => {
  assert.deepStrictEqual({ total: somar([4, 6]) }, { total: 11 });
});
```

```output
✖ soma os precos (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 0
ℹ fail 1
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0

✖ failing tests:

test at soma.test.ts:6:1
✖ soma os precos (0ms)
  AssertionError [ERR_ASSERTION]: Expected values to be strictly deep-equal:
  + actual - expected

    {
  +   total: 10
  -   total: 11
    }

      at TestContext.<anonymous> (soma.test.ts:7:10)
      at Test.runInAsyncScope (node:internal/test_runner/test:897:14)
      at Test.run (node:internal/test_runner/test:1447:25)
      at Test.start (node:internal/test_runner/test:1307:17)
      at startSubtestAfterBootstrap (node:internal/test_runner/harness:358:17) {
    generatedMessage: true,
    code: 'ERR_ASSERTION',
    actual: { total: 10 },
    expected: { total: 11 },
    operator: 'deepStrictEqual',
    diff: 'simple'
  }
```

```notes
7 = "Esperava 11, produziu 10."
```

## mensagens.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const estoque = 3;

test("explica quando falha", () => {
  assert.ok(estoque > 5, "estoque abaixo do mínimo de 5");
});
```

```output
✖ explica quando falha (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 0
ℹ fail 1
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0

✖ failing tests:

test at mensagens.test.ts:6:1
✖ explica quando falha (0ms)
  AssertionError [ERR_ASSERTION]: estoque abaixo do mínimo de 5
      at TestContext.<anonymous> (mensagens.test.ts:7:10)
      at Test.runInAsyncScope (node:internal/test_runner/test:897:14)
      at Test.run (node:internal/test_runner/test:1447:25)
      at Test.start (node:internal/test_runner/test:1307:17)
      at startSubtestAfterBootstrap (node:internal/test_runner/harness:358:17) {
    generatedMessage: false,
    code: 'ERR_ASSERTION',
    actual: false,
    expected: true,
    operator: '==',
    diff: 'simple'
  }
```

```notes
7 = "Uma mensagem para quem lê."
```

## incidente_diff.log

{{quiz:c2-incident-1}}

# Esperar, planejar, pular

- Um teste `async` é aguardado.
- `t.plan` conta verificações.
- `skip`, `todo` e `only` mudam o que roda.

## ideia.md

```md
# Esperar, planejar, pular
- Se a função do teste devolve uma promise, o executor espera. Uma promise solta não é vigiada.
- Uma falha tardia numa promise solta é relatada depois que o teste acabou, contra o arquivo inteiro.
- O callback do teste recebe `t`. `t.plan(n)` reprova o teste se não rodarem exatamente `n` verificações e subtestes de `t`.
- Só chamadas de `t.assert` são contadas, não o `assert` importado.
- `await t.test(nome, fn)` roda um subteste dentro do atual.
- `{ skip: motivo }` não roda o teste, e `{ todo: true }` o roda sem nunca reprovar.
- `skip` num `describe` pula todos os testes dele.
- `test.only` não filtra nada a menos que você use `--test-only`.
```

```notes
4 = "A contagem é do `t`."
8 = "Falta também uma opção."
```

## pacotes.test.ts

```typescript
import { test } from "node:test";

const pesar = async (gramas: number) => gramas;

test("dois pacotes", async (t) => {
  t.plan(2);
  t.assert.equal(await pesar(300), 300);
  t.assert.equal(await pesar(800), 800);
});
test("etapas", async (t) => {
  await t.test("lacrar", () => {});
  await t.test("carimbar", () => {});
});
test("passar fax", { skip: "sem fax aqui" }, () => {});
test("imprimir etiquetas", { todo: true });
```

```output
✔ dois pacotes (0ms)
▶ etapas
  ✔ lacrar (0ms)
  ✔ carimbar (0ms)
✔ etapas (0ms)
﹣ passar fax (0ms) # sem fax aqui
✔ imprimir etiquetas (0ms) # TODO
ℹ tests 6
ℹ suites 0
ℹ pass 4
ℹ fail 0
ℹ cancelled 0
ℹ skipped 1
ℹ todo 1
ℹ duration_ms 0
```

```notes
6 = "Duas verificações, nem mais nem menos."
11 = "Aguardado, ou pode não contar."
```

## acerto.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";
import { setTimeout as dormir } from "node:timers/promises";

async function acertar(total: number) {
  await dormir(5);
  if (total < 0) throw new RangeError("total negativo");
  return total;
}

test("espera o valor", async () => {
  assert.equal(await acertar(12), 12);
});
test("espera a falha", async () => {
  await assert.rejects(acertar(-1), RangeError);
});
```

```output
✔ espera o valor (0ms)
✔ espera a falha (0ms)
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
12 = "`await` antes de comparar."
15 = "`await` na conferência também."
```

## incidente_assincrono.log

{{quiz:c4-incident-1}}

## incidente_only.log

{{quiz:c4-incident-2}}

# Mais fundo: cobertura e outros executores

- A cobertura mostra linhas que nenhum teste rodou.
- Ela não mostra o que foi conferido.
- Vitest e Jest são alternativas.

## ideia.md

```md
# Mais fundo: cobertura e outros executores
- `--experimental-test-coverage` acrescenta uma tabela de linhas, ramos e funções rodados pelos testes.
- Uma linha coberta rodou pelo menos uma vez. Isso não diz se algum resultado foi comparado.
- Trate o número baixo como um mapa de lugares sem teste, não o alto como prova.
- Vitest e Jest são frameworks com executores, modo de observação e ferramentas de mock próprios, comuns em projetos de front-end.
- O executor embutido não pede dependência, uma coisa a menos para manter atualizada.
- Os testes em Rust da ferramenta de conteúdo do Lambdaria ficam em `crates/content/tests/`.
```

```notes
3 = "Rodar não é conferir."
```

## comandos.sh

```bash
set -e
# roda todos os arquivos de teste
node --test
# com tabela de cobertura
node --test --experimental-test-coverage
# so os testes marcados com only
node --test --test-only
```

```notes
5 = "Ainda marcado como experimental."
```

## limites.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const taxa = (km: number) => (km > 10 ? 15 : 8);

for (const [km, esperado] of [[1, 8], [10, 8], [11, 15]] as const) {
  test(`taxa para ${km} km`, () => {
    assert.equal(taxa(km), esperado);
  });
}
```

```output
✔ taxa para 1 km (0ms)
✔ taxa para 10 km (0ms)
✔ taxa para 11 km (0ms)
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
6 = "Uma tabela de casos, um teste para cada."
```
