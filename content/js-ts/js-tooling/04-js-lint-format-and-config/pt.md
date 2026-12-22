+++
title = "Lint, formatação e configuração"
npc = "Mestra Celina Lima"
hello = [
  "Ponha o seu trabalho sobre o vidro. A lente não julga ninguém, só mostra o que já estava lá.",
  "Hoje as ferramentas leem o código antes de alguém rodá-lo.",
]
after = "Claro e parelho. Deixe a máquina cuidar das regras, para as pessoas falarem do que o código faz."

[techniques.lint-floating-promises-with-types]
name = "Faça lint com os tipos"
desc = "Regras como `no-floating-promises` precisam dos tipos para saber que uma chamada devolve uma promise. Ligue o lint com tipos."

[techniques.check-formatting-in-ci]
name = "Confira a formatação no CI"
desc = "`prettier --check` reprova o build com arquivos fora do padrão, sem reescrevê-los, e o estilo não se perde."

[techniques.turn-on-stricter-index-checks]
name = "Ligue a checagem de índices"
desc = "`noUncheckedIndexedAccess` torna `lista[i]` possivelmente `undefined`, e o caso ausente é tratado antes da produção achá-lo."
+++

# O linter e a configuração

- Um linter lê, não executa.
- A configuração é um arquivo JavaScript.
- Regras pegam erros prováveis.

## ideia.md

```md
# O linter e a configuração
- O ESLint lê o seu código e aponta padrões que provavelmente são erros.
- A configuração plana, `eslint.config.js`, exporta uma lista de objetos. Os últimos vencem os primeiros.
- Cada item pode escolher `files`, somar `rules` e definir opções. Os conjuntos `recommended` são um bom começo.
- Uma regra fica desligada, em `warn` ou em `error`. Só erros fazem o comando falhar.
- A opção `--fix` reescreve os achados que têm correção segura.
- Para calar um achado, escreva `// eslint-disable-next-line nome-da-regra -- motivo`.
- Veja a documentação do ESLint, "Configuration Files".
```

```notes
3 = "A ordem importa."
7 = "Pontual e explicado."
```

## eslint.config.js

```javascript
import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import tseslint from "typescript-eslint";

export default defineConfig(
  js.configs.recommended,
  {
    files: ["**/*.ts"],
    extends: [tseslint.configs.recommendedTypeChecked],
    languageOptions: { parserOptions: { projectService: true } },
  },
);
```

```notes
6 = "As regras básicas."
10 = "Deixa as regras verem os tipos."
```

## achado.ts

```typescript
export function somar(precos: number[]) {
  let total = 0;
  let unidade = "moedas";
  for (const p of precos) total += p;
  return total;
}
```

```output
achado.ts
  3:7  error  'unidade' is never reassigned. Use 'const' instead  prefer-const
  3:7  error  'unidade' is assigned a value but never used        @typescript-eslint/no-unused-vars

✖ 2 problems (2 errors, 0 warnings)
  1 error and 0 warnings potentially fixable with the `--fix` option.
```

```notes
3 = "Nunca muda, nunca é usada."
```

## vazio.ts

```typescript
export function ler(texto: string) {
  let valor: unknown = null;
  try {
    valor = JSON.parse(texto);
  } catch {}
  if (true) return valor;
}
```

```output
vazio.ts
  5:11  error  Empty block statement          no-empty
  6:7   error  Unexpected constant condition  no-constant-condition

✖ 2 problems (2 errors, 0 warnings)
```

```notes
5 = "Uma falha engolida em silêncio."
6 = "Este `if` nunca muda."
```

## armadilha_disable.ts

{{quiz:c1-trap-1}}

# Lint com tipos e promises

- Algumas regras pedem tipos.
- Um `await` esquecido é achado.
- Um callback assíncrono que ninguém espera também.

## ideia.md

```md
# Lint com tipos e promises
- Sem tipos, um linter não sabe que `save()` devolve uma promise.
- Com `projectService`, as regras perguntam ao compilador TypeScript sobre cada expressão.
- Uma regra com tipos sem `projectService` nem `project` faz o ESLint parar com um erro de configuração.
- `no-floating-promises` aponta a promise que não é aguardada, devolvida, tratada nem marcada com `void`.
- `no-misused-promises` aponta uma função async onde se espera um callback `void`, como no `forEach`.
- `void tarefa()` cala a regra sem tratar falhas. Mantenha um `.catch` ali.
- Regras com tipos são mais lentas, pois carregam o projeto inteiro.
- Veja a documentação do typescript-eslint, "Linting with Type Information" e "no-floating-promises".
```

```notes
3 = "O compilador ajuda o linter."
6 = "Calado não é tratado."
```

## solta.ts

```typescript
const salvar = (id: string) => Promise.resolve(console.log("salvo", id));

export function guardar(ids: string[]) {
  salvar("primeiro");
  ids.forEach(async (id) => {
    await salvar(id);
  });
}
```

```output
solta.ts
  4:3   error  Promises must be awaited, end with a call to .catch, end with a call to .then with a rejection handler or be explicitly marked as ignored with the `void` operator  @typescript-eslint/no-floating-promises
  5:15  error  Promise returned in function argument where a void return was expected                                                                                              @typescript-eslint/no-misused-promises

✖ 2 problems (2 errors, 0 warnings)
```

```notes
4 = "Ninguém espera este."
5 = "O `forEach` ignora as promises."
```

## inseguro.ts

```typescript
export function total(corpo: string): number {
  const dados = JSON.parse(corpo);
  return dados.preco * 2;
}

export async function rotulo() {
  return await "pronto";
}
```

```output
inseguro.ts
  2:9   error  Unsafe assignment of an `any` value                         @typescript-eslint/no-unsafe-assignment
  3:16  error  Unsafe member access .preco on an `any` value               @typescript-eslint/no-unsafe-member-access
  7:10  error  Unexpected `await` of a non-Promise (non-"Thenable") value  @typescript-eslint/await-thenable

✖ 3 problems (3 errors, 0 warnings)
```

```notes
2 = "`JSON.parse` devolve `any`."
7 = "Não há o que esperar."
```

## tratado.ts

```typescript
const salvar = async (id: string) => {
  if (id === "") throw new RangeError("id vazio");
  return `salvo ${id}`;
};

async function guardar(ids: string[]) {
  const resultados = await Promise.allSettled(ids.map((id) => salvar(id)));
  for (const resultado of resultados) {
    console.log(resultado.status === "fulfilled" ? resultado.value : "falhou");
  }
}

await guardar(["a1", "", "b2"]);
```

```output
salvo a1
falhou
salvo b2
```

```notes
7 = "Toda promise é aguardada."
9 = "Nenhuma falha se perde."
```

## incidente_queda.log

{{quiz:c2-incident-1}}

# Prettier no CI

- O Prettier decide o layout.
- `--check` só relata.
- O CI roda a checagem.

## ideia.md

```md
# Prettier no CI
- O Prettier reimprime o código num só estilo e encerra a discussão sobre espaços e vírgulas.
- `prettier --write .` reescreve os arquivos. Rode na sua máquina ou ao salvar.
- `prettier --check .` não escreve nada e sai com código 1 se algum arquivo difere.
- Formatar não é lint: o Prettier cuida do layout e o ESLint dos erros prováveis.
- Fixe a versão, pois uma versão nova pode mudar como o código é impresso.
- Veja a documentação do Prettier, "CLI".
```

```notes
3 = "Para você."
4 = "Para o robô."
```

## cardapio.ts

```typescript
const cardapio = {nome:"sopa", preco: 8}
console.log( cardapio )
export {}
```

```output
Checking formatting...
[warn] cardapio.ts
[warn] Code style issues found in the above file. Run Prettier with --write to fix.
```

```notes
2 = "Espaços a mais e sem ponto e vírgula."
```

## arrumado.ts

```typescript
const cardapio = { nome: "sopa", preco: 8 };
console.log(cardapio);
export {};
```

```output
Checking formatting...
All matched files use Prettier code style!
```

```notes
1 = "Os mesmos dados, formatados."
```

## regras.js

```javascript
export function estaAberto(hora) {
  if (hora == "12") {
    debugger;
    return false;
  }
  return hora > 8;
}
```

```output
regras.js
  3:5  error  Unexpected 'debugger' statement  no-debugger

✖ 1 problem (1 error, 0 warnings)
```

```notes
2 = "Igualdade frouxa não é regra padrão."
3 = "Esquecido por engano."
```

## incidente_formato.log

{{quiz:c3-incident-1}}

# Opções mais rígidas

- `strict` não é tudo.
- Um índice pode estar vazio.
- Opcional não é undefined.

## ideia.md

```md
# Opções mais rígidas
- Com `strict`, `lista[i]` ainda tem o tipo do elemento, mesmo depois do fim.
- `noUncheckedIndexedAccess` soma `| undefined` a todo acesso por índice ou chave.
- Um laço `for...of` só visita elementos que existem, e a variável fica com o tipo do elemento.
- Trate com checagem ou `??`, que só usa o reserva para `null` ou `undefined`. `!` só esconde.
- `exactOptionalPropertyTypes` diz que `apelido?: string` pode faltar, mas não receber `undefined`.
- A diferença aparece em `"apelido" in usuario` e em spreads que sobrescrevem um valor.
- Veja o TSConfig Reference.
```

```notes
3 = "Depois do fim."
5 = "Faltar e ser undefined não são o mesmo."
```

## indice.ts

```typescript
const fila: string[] = ["ana"];

const proximo = fila[1];
console.log(proximo.toUpperCase());
export {};
```

```output
indice.ts(4,13): error TS18048: 'proximo' is possibly 'undefined'.
```

```notes
3 = "O tipo agora inclui `undefined`."
```

## opcional.ts

```typescript
interface Usuario {
  nome: string;
  apelido?: string;
}

export const usuario: Usuario = { nome: "bia", apelido: undefined };
```

```output
opcional.ts(6,14): error TS2375: Type '{ nome: string; apelido: undefined; }' is not assignable to type 'Usuario' with 'exactOptionalPropertyTypes: true'. Consider adding 'undefined' to the types of the target's properties.
  Types of property 'apelido' are incompatible.
    Type 'undefined' is not assignable to type 'string'.
```

```notes
3 = "Pode faltar."
6 = "Presente, com undefined."
```

## protegido.ts

```typescript
const fila: string[] = ["ana"];
const precos: Record<string, number> = { sopa: 8 };

const proximo = fila[1];
if (proximo === undefined) {
  console.log("a fila está vazia aqui");
}
console.log(precos.pao ?? 0);
console.log("sopa" in precos, "pao" in precos);
export {};
```

```output
a fila está vazia aqui
0
true false
```

```notes
5 = "Tratado, não escondido."
8 = "Um reserva para chave ausente."
```

## retornos.ts

```typescript
export function taxa(km: number) {
  if (km <= 10) {
    return 8;
  }
}
```

```output
retornos.ts(1,17): error TS7030: Not all code paths return a value.
```

```notes
1 = "Um caminho não devolve nada."
```

## incidente_indefinido.log

{{quiz:c4-incident-1}}

# Extra: o pipeline e o futuro

- Ordene as checagens pelo custo.
- Instale pelo lock.
- Builds e compiladores mudam.

## ideia.md

```md
# Extra: o pipeline e o futuro
- Um pipeline comum roda formatação, lint, tipos e testes, e falha no primeiro problema.
- Comece com `npm ci`, para as ferramentas terem as versões do lockfile.
- Uma versão nova de um linter pode trazer regras novas, então atualize em uma mudança própria.
- Um bundler junta módulos em menos arquivos, quase sempre para navegadores. Um servidor costuma dispensá-lo.
- O TypeScript 7 refez o compilador em código nativo, e checar tipos ficou bem mais rápido. Os exemplos aqui rodam na 6.0.
- O CI da própria Lambdaria roda formatação, Clippy com avisos como erros, testes e build, no mesmo espírito.
```

```notes
2 = "O mais barato primeiro."
4 = "Uma mudança de cada vez."
```

## ci.yml

```yaml
name: ci
on: [pull_request]
jobs:
  checar:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: actions/setup-node@v6
        with:
          node-version: 26
      # prettier, eslint e typescript sao devDependencies: o npm ci os instala
      - run: npm ci
      - run: npx prettier --check .
      - run: npx eslint .
      - run: npx tsc --noEmit
      - run: node --test
```

```notes
12 = "Primeiro as versões exatas."
13 = "Checagens rápidas antes das lentas."
```

## esteira.ts

```typescript
const passos = [
  { nome: "formato", ok: true },
  { nome: "lint", ok: false },
  { nome: "tipos", ok: true },
  { nome: "testes", ok: true },
];

for (const passo of passos) {
  console.log(`${passo.nome}: ${passo.ok ? "ok" : "falhou"}`);
  if (!passo.ok) {
    console.log("parando aqui");
    break;
  }
}
export {};
```

```output
formato: ok
lint: falhou
parando aqui
```

```notes
8 = "Em ordem."
11 = "Os passos seguintes nem rodam."
```

## incidente_versao.log

{{quiz:c5-incident-1}}
