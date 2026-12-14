+++
title = "TypeScript em cima do Node"
npc = "Mestra Ilka Rovena"
hello = [
  "Bem-vindo à oficina. Aqui o programa é o mesmo, mas cada valor veste uma etiqueta.",
  "O Node roda sem ler as etiquetas, então outra ferramenta precisa lê-las. Vamos conhecer as duas.",
]
after = "Bom. Rode o verificador antes de rodar o programa, e fique na sintaxe que o Node sabe apagar."

[techniques.check-types-before-running]
name = "Checar os tipos antes de rodar"
desc = "O Node apaga os tipos e nunca os confere. Rode `tsc --noEmit` no projeto inteiro, no editor e na CI, para que um erro de tipo pare o trabalho antes de o programa começar."

[techniques.unknown-instead-of-any]
name = "`unknown` no lugar de `any`"
desc = "Dê o tipo `unknown` a um valor pelo qual você não pode responder. O compilador então exige uma checagem antes de qualquer uso, enquanto o `any` desliga a checagem desse valor e de tudo o que ele toca."

[techniques.erasable-replacements-for-enum]
name = "Trocas apagáveis para o `enum`"
desc = "Use uma união de literais ou um objeto `as const` no lugar do `enum`, e campos comuns no lugar de propriedades de parâmetro. São só tipos ou JavaScript comum, então o Node roda como estão escritos."
+++

# O mesmo programa, com tipos

- Um arquivo `.ts` roda com `node preco.ts`.
- O Node remove os tipos e roda o que sobra.
- O Node não os confere.

## ideia.md

```md
# O mesmo programa, com tipos
- `node preco.ts` roda um arquivo TypeScript. O Node apaga as anotações com espaços e roda o JavaScript que resta.
- Um irmão `.js` do programa imprimiria o mesmo. Só as etiquetas mudam.
- Apagado: declarações `type`, anotações depois de um nome (`: number`) e `import type`. Em execução: todo comando, chamada e valor.
- O Node não procura erros. Um tipo errado roda do mesmo jeito, até o código quebrar.
- Apagar com espaços mantém cada linha e coluna no lugar, então o stack trace aponta a linha que você escreveu.
- O Node 26 faz isso por padrão. Veja a documentação do Node.js, "Modules: TypeScript".
```

```notes
3 = "A mesma saída da versão em JavaScript puro."
4 = "Os tipos só vivem no código-fonte. Somem quando o programa roda."
6 = "Por isso aqui não precisa de source map."
```

## preco.ts

```typescript
type Item = { nome: string; centavos: number };

function total(itens: Item[]): number {
  let soma = 0;
  for (const item of itens) {
    soma += item.centavos;
  }
  return soma;
}

const carrinho: Item[] = [
  { nome: "mapa", centavos: 450 },
  { nome: "chave", centavos: 1250 },
];
console.log(total(carrinho));
console.log(`total: ${(total(carrinho) / 100).toFixed(2)}`);
```

```output
1700
total: 17.00
```

```notes
1 = "Só tipos: esta linha some antes da execução."
3 = "`: Item[]` e `: number` são apagados. O `function` e o corpo são JavaScript em execução."
5 = "Um laço comum: isto roda de verdade."
11 = "`: Item[]` é apagado. O array literal é real."
```

## tira.ts

```typescript
import { stripTypeScriptTypes } from "node:module";

const fonte = `function dobro(n: number): number {
  return n * 2;
}`;
const js = stripTypeScriptTypes(fonte);
console.log(js.replaceAll(" ", "."));
```

```output
function.dobro(n........).........{
..return.n.*.2;
}
```

```notes
1 = "Um import que roda. Esta função do Node é experimental, então também avisa no stderr."
3 = "O texto a apagar. A primeira linha tem duas anotações."
7 = "Cada espaço vira um ponto, para você ver os brancos que ficaram no lugar dos tipos."
```

# Checando com o tsc

- `tsc --noEmit` checa e não escreve nada.
- `strict` liga a família de checagens rígidas.
- Um erro de tipo é mensagem do `tsc`, não do Node.

## ideia.md

```md
# Checando com o tsc
- `tsc --noEmit` lê os arquivos e imprime cada erro de tipo. Não escreve `.js` e não roda nada.
- O `tsconfig.json` define as regras. O do runner aparece aqui uma vez: `strict`, `noEmit` e `erasableSyntaxOnly` importam mais.
- `strict` é um grupo de checagens. Uma delas, `strictNullChecks`, faz do `undefined` um valor que você precisa tratar.
- Cada mensagem traz arquivo, linha, coluna, um código como `TS2345` e o motivo.
- Um programa com erros de tipo ainda roda no Node. Só o `tsc` reclama. Veja o TSConfig Reference, "strict".
```

```notes
3 = "Estas três opções são as primeiras a ler."
5 = "O começo de cada mensagem diz onde: `arquivo(linha,coluna)`."
6 = "O Node roda, o `tsc` checa. O Node ignora o arquivo."
```

## tsconfig.json

```json
{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "esnext",
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "erasableSyntaxOnly": true,
    "verbatimModuleSyntax": true
  }
}
```

```notes
3 = "Todas as checagens rígidas de uma vez."
4 = "Só checar. Não escrever nada."
8 = "Recusa TypeScript que o Node não sabe apagar."
9 = "O `import type` passa a ser obrigatório para importar só tipos."
```

## tipo-errado.ts

```typescript
function aplicarDesconto(centavos: number, percentual: number): number {
  return centavos - (centavos * percentual) / 100;
}

console.log(aplicarDesconto(2000, "10"));
```

```output
tipo-errado.ts(5,35): error TS2345: Argument of type 'string' is not assignable to parameter of type 'number'.
```

```notes
5 = "A chamada passa texto onde a linha 1 pede um número. O `tsc` marca o argumento."
```

## nulo-estrito.ts

```typescript
const nomes = ["ada", "bo"];
const achado = nomes.find((n) => n.startsWith("c"));
console.log(achado.toUpperCase());
```

```output
nulo-estrito.ts(3,13): error TS18048: 'achado' is possibly 'undefined'.
```

```notes
2 = "O `find` devolve o elemento ou `undefined`. O tipo diz isso."
3 = "Com `strict`, chamar um método nesse resultado é recusado."
```

## incidente-excluido.log

{{quiz:c2-incident-1}}

# Anotação e inferência

- O compilador infere a maioria dos tipos.
- `any` desliga as checagens. `unknown` as mantém.
- Anote o que sai de um arquivo.

## ideia.md

```md
# Anotação e inferência
- `const rotulo = "mapa"` não precisa de anotação: o compilador infere `string` pelo valor.
- Anote onde não há de onde inferir: parâmetros e o tipo de retorno de uma função exportada.
- Uma assinatura exportada é um contrato. Escrita, ela não muda sozinha quando o corpo muda.
- `any` aceita tudo e permite qualquer operação. Os tipos param de checar por onde o `any` passar.
- `JSON.parse` devolve `any`, então o resultado escapa do verificador.
- `unknown` aceita tudo, mas não permite nada até você estreitar o tipo, por exemplo com `typeof`.
- Prefira `unknown` para valores pelos quais você não responde. Veja o TS Handbook, "Everyday Types".
```

```notes
2 = "Inferido pelo valor. Nada escrito à mão."
3 = "Um parâmetro não tem valor de onde inferir."
6 = "O `JSON.parse` tem tipo de retorno `any`."
7 = "Depois de um `typeof`, o valor é estreitado dentro do `if`."
```

## inferido.ts

```typescript
const rotulo = "mapa";
let contagem = 3;
const marcas = ["a", "b"];

export function descrever(item: string, qtd: unknown): string {
  if (typeof qtd === "number") {
    return `${qtd} x ${item}`;
  }
  return `? x ${item}`;
}

console.log(typeof rotulo, typeof contagem, marcas.length);
console.log(descrever(rotulo, contagem));
console.log(descrever(rotulo, "3"));
```

```output
string number 2
3 x mapa
? x mapa
```

```notes
1 = "Sem anotação: inferido como `string`. Toda anotação deste arquivo é apagada, e o resto roda."
2 = "Inferido como `number`. O `let` permite outro número depois."
5 = "As anotações são apagadas. O `export` fica: ele roda."
6 = "Um `typeof` de verdade, em execução. É ele também que estreita o tipo."
```

## solto.ts

```typescript
const cru: unknown = JSON.parse('{"qtd": 2}');
const solto: any = JSON.parse('{"qtd": 2}');
console.log(solto.qtd.toFixed(1));
console.log(cru.qtd);
```

```output
solto.ts(4,13): error TS18046: 'cru' is of type 'unknown'.
```

```notes
2 = "`any`: nenhuma checagem neste valor, nunca."
3 = "Aceito. Um nome de campo errado aqui também seria aceito."
4 = "Recusado: nada permite ler uma propriedade de `unknown` antes de uma checagem."
```

## armadilha-any.ts

{{quiz:c3-trap-1}}

# Só o que o Node sabe apagar

- `erasableSyntaxOnly` recusa o que não é só tipo.
- `enum`, `namespace` e propriedades de parâmetro geram código de verdade.
- Cada um tem uma troca simples.

## ideia.md

```md
# Só o que o Node sabe apagar
- Apagar só deixa em branco. Sintaxe que gera código não roda no Node.
- `erasableSyntaxOnly` faz o `tsc` recusar `enum`, `namespace` com valores e propriedades de parâmetro (`constructor(private x: T)`).
- Troque o `enum` por uma união de literais (`"vermelho" | "azul"`), ou por um objeto `as const` se precisar de valores.
- Troque uma propriedade de parâmetro por um campo mais uma atribuição no construtor.
- `import type` marca um import como só de tipos, e o `verbatimModuleSyntax` o exige. Um nome como `PathLike`, de `node:fs`, existe só como tipo, então um import comum dele para o Node. Veja o TSConfig Reference, "erasableSyntaxOnly".
```

```notes
3 = "Os três viram erros no próximo exemplo."
4 = "Um objeto `as const` é JavaScript comum, e o tipo dele pode ser derivado."
6 = "Um import só de tipos é apagado por inteiro."
```

## recusado.ts

```typescript
enum Cor {
  Vermelho,
  Azul,
}

namespace Ferramentas {
  export const versao = 2;
}

class Carrinho {
  constructor(private itens: string[]) {}
}
```

```output
recusado.ts(1,6): error TS1294: This syntax is not allowed when 'erasableSyntaxOnly' is enabled.
recusado.ts(6,11): error TS1294: This syntax is not allowed when 'erasableSyntaxOnly' is enabled.
recusado.ts(11,15): error TS1294: This syntax is not allowed when 'erasableSyntaxOnly' is enabled.
```

```notes
1 = "Um `enum` não é só tipo: ele monta um objeto quando roda."
6 = "Um namespace com valor faz o mesmo."
11 = "`private itens` declara e atribui um campo: não é só anotação."
```

## apagavel.ts

```typescript
import { statSync } from "node:fs";
import type { Stats } from "node:fs";

type Cor = "vermelho" | "azul";
const Nivel = { baixo: 1, alto: 2 } as const;
type Nivel = (typeof Nivel)[keyof typeof Nivel];

class Carrinho {
  itens: string[];
  constructor(itens: string[]) {
    this.itens = itens;
  }
}

const tinta: Cor = "vermelho";
const topo: Nivel = Nivel.alto;
const aqui: Stats = statSync(".");
console.log(tinta, topo, Nivel.baixo);
console.log(new Carrinho(["mapa"]).itens.length, aqui.isDirectory());
```

```output
vermelho 2 1
1 true
```

```notes
1 = "Roda: `statSync` é uma função de verdade."
2 = "Apagado. Traz só um tipo."
4 = "Uma união de literais: só tipos, apagada."
5 = "Um objeto comum. O `as const` é apagado, o objeto fica."
6 = "O mesmo nome do objeto, como tipo: apagado."
9 = "Declaração de campo comum. A anotação `: string[]` é apagada; o campo fica."
11 = "A atribuição é código de execução, escrito à mão."
```

## incidente-sintaxe.log

{{quiz:c4-incident-1}}

# Extra: o que os tipos não fazem

- Os tipos nunca mudam o que roda.
- O `tsc` pode emitir `.js`, e bundlers também apagam tipos.
- Um cast não converte nada.

## ideia.md

```md
# Extra: o que os tipos não fazem
- Apagar os tipos não pode mudar o comportamento. Um programa sem os tipos faz a mesma coisa.
- Um cast (`as number`) é uma promessa ao verificador. Não converte nada e não checa nada.
- O `tsc` sem `--noEmit` escreve arquivos `.js`. Rode-os com `node` ou entregue-os a um bundler.
- Bundlers e outros runtimes também apagam os tipos, e cada um tem sua lista de sintaxes aceitas. A do Node é a mais curta.
- Dado de fora chega como texto ou JSON. O formato verdadeiro dele só se conhece em execução.
- Veja a documentação do Node.js, "Modules: TypeScript".
```

```notes
3 = "O verificador acredita no cast. Ninguém o testa."
4 = "Emitir é uma etapa de build. O type stripping do Node não precisa de nenhuma."
6 = "Tipos não descrevem um dado que ainda não chegou."
```

## mentira.ts

```typescript
function dobro(n: number): number {
  return n + n;
}

const doJson = JSON.parse('"21"') as number;
console.log(dobro(doJson));
console.log(typeof doJson);
```

```output
2121
string
```

```notes
5 = "`as number` é apagado. O valor continua sendo o texto `21`."
6 = "O `+` entre dois textos os junta. A anotação não impediu isso."
```

## emitir.sh

```bash
npx tsc --noEmit false --outDir dist
node dist/preco.js
```

```notes
1 = "Escreve os arquivos `.js` em `dist`."
2 = "Roda o JavaScript emitido."
```

## armadilha-json.ts

{{quiz:c5-trap-1}}

## incidente-execucao.log

{{quiz:c5-incident-1}}
