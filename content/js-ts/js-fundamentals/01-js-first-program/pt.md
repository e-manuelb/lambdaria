+++
title = "Do node a um programa rodando"
npc = "Mestre Jairo Lume"
hello = [
  "Entre, o lampião está aceso. Aqui um programa é um arquivo e um comando.",
  "Vamos rodar, errar de propósito e aprender a ler o que o Node diz quando falha.",
]
after = "Bom. Quando o Node reclamar, leia a primeira linha da mensagem. Ela diz o que aconteceu."

[techniques.read-the-first-error-line]
name = "Ler a primeira linha do erro"
desc = "Num erro não tratado, a linha `ReferenceError: ...` (ou outro tipo) traz o tipo e a mensagem. A linha acima mostra arquivo, linha e um acento circunflexo. Depois leia o primeiro quadro do seu código."

[techniques.const-binds-not-freezes]
name = "`const` liga o nome, não congela o valor"
desc = "Um `const` impede que o nome seja atribuído de novo, mas o objeto por trás dele ainda pode mudar. Quando um valor não pode mudar, copie antes de editar ou congele de propósito."

[techniques.errors-to-stderr-with-exit-code]
name = "Erros no stderr e um código de saída que avisa"
desc = "Escreva falhas com `console.error` e ponha em `process.exitCode` um número diferente de zero. Assim `>` e `|` levam só os dados, e quem roda o script percebe que ele falhou."
+++

# Um primeiro programa

- `node ola.js` roda um arquivo, de cima para baixo.
- O `console.log` escreve na tela.
- Objetos saem em forma legível, mas, juntos a um texto, viram `[object Object]`.

## ideia.md

```md
# Um primeiro programa
- `node ola.js` lê o arquivo e executa um comando depois do outro, de cima para baixo.
- O `console.log` escreve os argumentos separados por um espaço e termina com uma quebra de linha.
- Objetos e arrays saem em forma legível. Juntado a um texto com `+`, um objeto vira `[object Object]`.
- Não existe um `main` obrigatório: o próprio arquivo é o programa.
- Um `package.json` com `{ "type": "module" }` fica ao lado do arquivo, e assim os arquivos `.js` são módulos ES. O runner o escreve para todo exemplo. Esta é a única vez que ele aparece.
- Veja a documentação do Node.js, "Modules: ECMAScript modules" e "Console".
```

```notes
3 = "Cada argumento é convertido em texto, e os textos são unidos por um espaço."
4 = "Um `+` com texto pede ao objeto a sua forma em texto, que é a mesma para todo objeto simples."
6 = "Sem essa chave, um arquivo `.js` é tratado como CommonJS, e o Node só tenta adivinhar o ESM pela sintaxe."
```

## ola.js

```javascript
console.log("inicio");
const total = 2 + 3;
console.log(total);
console.log("a", "b", 42);
console.log("fim", true, null, undefined);
```

```output
inicio
5
a b 42
fim true null undefined
```

```notes
1 = "A primeira linha roda primeiro. Nada a declarar."
4 = "Três argumentos, unidos por espaços simples. Números saem sem aspas."
5 = "`true`, `null` e `undefined` saem com o próprio nome."
```

## mostra.js

```javascript
const jogador = { nome: "Ada", vidas: 3 };
console.log(jogador);
console.log("jogador:", jogador);
console.log("jogador: " + jogador);
console.log([1, "dois", [3]]);
```

```output
{ nome: 'Ada', vidas: 3 }
jogador: { nome: 'Ada', vidas: 3 }
jogador: [object Object]
[ 1, 'dois', [ 3 ] ]
```

```notes
2 = "Um objeto sozinho sai com as chaves, e os textos dentro dele ganham aspas."
3 = "Com vírgula, o `console.log` ainda mostra o objeto."
4 = "Com `+`, o objeto vira texto antes, e as chaves se perdem."
```

# Nomes e valores

- `const` para um nome ligado uma vez, `let` para um que muda.
- Evite `var`: ele ignora blocos.
- Um objeto `const` ainda pode mudar por dentro.

## ideia.md

```md
# Nomes e valores
- `const` liga um nome uma só vez. Atribuir de novo a ele lança um `TypeError`.
- `let` liga um nome que pode ser atribuído de novo.
- `var` é a forma antiga: ele pertence à função inteira, não ao bloco, e pode ser usado antes da sua linha. Evite.
- `const` protege o nome, não o valor. Um objeto ou array atrás de um `const` ainda pode mudar.
- `Object.freeze` bloqueia mudanças no primeiro nível de um objeto, em tempo de execução.
- Veja o MDN, "let", "const" e "Object.freeze()".
```

```notes
4 = "`var` ignora as chaves de um `if` ou de um laço."
5 = "O nome continua ligado ao mesmo objeto."
6 = "O `freeze` é raso: um objeto dentro do congelado ainda muda."
```

```panel
kind = "table"
title = "Três jeitos de ligar"
header = ["Palavra", "Atribuir de novo?", "Escopo"]
rows = [
  ["`const`", "não", "o bloco"],
  ["`let`", "sim", "o bloco"],
  ["`var`", "sim", "a função inteira"],
]
```

## valores.js

```javascript
const bolsa = ["mapa"];
bolsa.push("chave");
console.log(bolsa);
const heroi = { nome: "Ada", vidas: 3 };
heroi.vidas = heroi.vidas - 1;
console.log(heroi);
let moedas = 5;
moedas = moedas + 1;
console.log(moedas);
if (moedas > 0) {
  var visto = "var vaza";
  let guardado = "let fica";
}
console.log(visto);
console.log(typeof guardado);
```

```output
[ 'mapa', 'chave' ]
{ nome: 'Ada', vidas: 2 }
6
var vaza
undefined
```

```notes
2 = "`bolsa` é um `const`, e mesmo assim cresceu. O nome não foi atribuído de novo."
5 = "O mesmo para o objeto: uma propriedade mudou, o nome não se mexeu."
11 = "O `var` escapa das chaves do `if`."
12 = "O `let` fica dentro delas."
```

## reatribuir.js

```javascript
const limite = 10;
console.log("limite:", limite);
limite = 20;
console.log("nunca impresso");
```

```output
limite: 10
reatribuir.js:3
limite = 20;
       ^

TypeError: Assignment to constant variable.
    at reatribuir.js:3:8
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)

Node.js v26.15.0
```

```notes
3 = "Uma nova atribuição a um nome `const` é recusada."
```

## armadilha-const.js

{{quiz:c2-trap-1}}

## incidente-config.log

{{quiz:c2-incident-1}}

# Lendo erros

- Um erro não tratado imprime arquivo, linha, acento circunflexo e o erro.
- A primeira linha do erro traz o tipo e a mensagem.
- Um `SyntaxError` aparece antes de qualquer linha rodar.

## ideia.md

```md
# Lendo erros
- Um erro não tratado imprime o arquivo e a linha, o código com um acento circunflexo, depois `Tipo: mensagem` e a pilha.
- A pilha lista os quadros da chamada mais recente até os do próprio Node. A última linha diz qual Node rodou.
- Leia a primeira linha do erro, depois o primeiro quadro do seu arquivo.
- `ReferenceError` é o erro de um nome que nunca foi declarado. Só aparece quando a linha roda.
- Um `SyntaxError` vem da leitura do arquivo, então nenhuma linha roda, nem o primeiro `console.log`.
- Veja no Lambdaria: `tools/atlas/leak-check.mjs` escreve as próprias falhas com `console.error`. Veja a documentação do Node.js, "Errors".
```

```notes
2 = "Arquivo, linha, código e um acento sob o lugar."
3 = "A chamada mais recente vem primeiro. Quadros em `node:internal` são do Node."
5 = "Um nome errado dorme até a linha rodar."
```

## quebra.js

```javascript
function totalDoCarrinho(precos) {
  let total = 0;
  for (const preco of precos) {
    total = total + preco;
  }
  return totl;
}

console.log("comeco");
console.log(totalDoCarrinho([10, 20]));
```

```output
comeco
quebra.js:6
  return totl;
  ^

ReferenceError: totl is not defined
    at totalDoCarrinho (quebra.js:6:3)
    at quebra.js:10:13
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)

Node.js v26.15.0
```

```notes
6 = "O nome errado. `total` foi declarado, `totl` nunca."
9 = "Isto saiu: o arquivo começou a rodar. O erro veio depois, quando `totalDoCarrinho` foi chamada."
```

## sintaxe.js

```javascript
const vidas = 3;
if (vidas > 0 {
  console.log("vivo");
}
```

```output
sintaxe.js:2
if (vidas > 0 {
              ^

SyntaxError: Unexpected token '{'
    at compileSourceTextModule (node:internal/modules/esm/utils:356:16)
    at ModuleLoader.moduleStrategy (node:internal/modules/esm/translators:94:18)
    at #translate (node:internal/modules/esm/loader:480:20)

Node.js v26.15.0
```

```notes
2 = "Falta o parêntese de fechamento. O Node percebe no token seguinte, onde está o acento circunflexo."
```

## incidente-primeira-linha.log

{{quiz:c3-incident-1}}

# Textos e saída

- Crases fazem um template literal: `${...}` põe valores no texto.
- `console.error` escreve no stderr.
- `process.exitCode` define o código de saída. `process.exit` para na hora.

## ideia.md

```md
# Textos e saída
- Um template literal usa crases: `Oi, ${nome}`. Dentro do `${}` vai qualquer expressão.
- Aspas, simples ou duplas, não interpolam: `${nome}` fica como foi escrito.
- Um template literal pode ocupar várias linhas, e as quebras de linha ficam no texto.
- `console.error` escreve no stderr, o canal de erros. O `console.log` usa o stdout.
- `>` e `|` levam só o stdout. O stderr ainda chega ao terminal.
- `process.exitCode = 1` define o código de saída e deixa o programa terminar. `process.exit(1)` o encerra ali mesmo.
- Código de saída 0 significa sucesso. Qualquer outro significa falha.
- Veja no Lambdaria: `tools/atlas/leak-check.mjs` sai com 2 para uso errado e com 1 quando acha um vazamento. Veja a documentação do Node.js, "Process" e o MDN, "Template literals".
```

```notes
2 = "A expressão roda, e o valor dela vira texto."
```

## textos.js

```javascript
const nome = "Ada";
const itens = ["mapa", "chave"];
const preco = 9.5;
console.log(`Ola, ${nome}!`);
console.log(`${nome} leva ${itens.length} itens`);
console.log(`preco: ${preco.toFixed(2)}`);
const ficha = `Nome: ${nome}
Itens: ${itens.join(", ")}`;
console.log(ficha);
console.error("aviso: pouca luz");
```

```output
Ola, Ada!
Ada leva 2 itens
preco: 9.50
Nome: Ada
Itens: mapa, chave
```

```notes
5 = "Uma leitura de propriedade roda dentro do `${}`."
6 = "`toFixed(2)` pede duas casas decimais, mesmo para 9.5."
7 = "Este texto tem duas linhas, por causa da quebra dentro das crases."
10 = "Isto vai para o stderr, então não aparece na saída acima."
```

## saida.js

```javascript
process.on("exit", (codigo) => {
  console.log("limpeza, codigo", codigo);
});
console.log("um");
process.exit(0);
console.log("dois");
```

```output
um
limpeza, codigo 0
```

```notes
1 = "Um tratador do evento `exit` roda quando o processo está prestes a acabar."
5 = "`process.exit` encerra o programa aqui. A linha 6 nunca roda."
```

## armadilha-aspas.js

{{quiz:c4-trap-1}}

## incidente-stdout.log

{{quiz:c4-incident-1}}

# Extra: módulos

- `import` e `export` são a sintaxe dos módulos ES.
- `node:` marca os módulos embutidos do Node.
- O CommonJS, com `require`, veio antes.

## ideia.md

```md
# Módulos
- Um arquivo é um módulo. `export` oferece um nome, e `import` o traz.
- `import { basename } from "node:path"` carrega um módulo embutido. O prefixo `node:` diz que é do Node, não de um pacote.
- `import.meta.url` é o endereço do arquivo atual, como uma URL `file://`.
- `fileURLToPath` transforma essa URL num caminho comum.
- O CommonJS foi o primeiro sistema de módulos: `require` e `module.exports`. Um arquivo `.js` é CommonJS por padrão, a menos que o pacote diga `"type": "module"`; a extensão `.cjs` sempre força CommonJS.
- Num módulo ES, `require` e `module` não existem. O `createRequire` cria um `require` quando precisa de código antigo.
- Quem roda um script, como o cron ou um job de CI, lê o código de saída dele. Mantenha-o honesto.
- Veja no Lambdaria: `tools/atlas/leak-check.mjs` é um módulo ES, num arquivo `.mjs`, que importa de `node:child_process`, `node:fs` e `node:path`. Veja a documentação do Node.js, "Modules: ECMAScript modules".
```

```notes
3 = "Nenhum pacote a instalar: os embutidos vêm com o Node."
4 = "Uma URL, não um caminho. Converta quando uma função pedir um caminho."
7 = "Os dois sistemas ainda se encontram em projetos reais."
```

```panel
kind = "flow"
title = "Do import ao valor"
steps = ["a linha `import`", "o Node acha o módulo", "o arquivo roda uma vez", "os nomes ficam disponíveis"]
```

## modulos.js

```javascript
import { basename } from "node:path";
import { fileURLToPath } from "node:url";

const arquivo = fileURLToPath(import.meta.url);
console.log(basename(arquivo));
console.log(import.meta.url.startsWith("file://"));
```

```output
modulos.js
true
```

```notes
1 = "Um embutido, carregado com o prefixo `node:`."
4 = "Do endereço deste arquivo para um caminho."
5 = "O `basename` guarda só o nome do arquivo."
```

## commonjs.js

```javascript
import { createRequire } from "node:module";

console.log(typeof require, typeof module);
const carregar = createRequire(import.meta.url);
const sistema = carregar("node:os");
console.log(typeof sistema.EOL);
```

```output
undefined undefined
string
```

```notes
3 = "Num módulo ES, nenhum dos dois nomes existe."
4 = "O `createRequire` monta um `require` ligado a este arquivo."
```

## incidente-codigo.log

{{quiz:c5-incident-1}}
