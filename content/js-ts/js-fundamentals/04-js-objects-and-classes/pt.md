+++
title = "Objetos, protótipos e classes"
npc = "Mestre Zacarias Cadeia"
hello = [
  "Bem-vindo ao cartório, novato. Tudo o que entra em Lambdaria ganha uma ficha, e a ficha é um objeto.",
  "Hoje você aprende a escrever as fichas, a seguir a cadeia de quem herda de quem, a trancar um campo de verdade e a sobreviver à viagem por JSON.",
]
after = "Bem arquivado. Um padrão serve para o que falta, um campo # é um campo trancado, e o JSON só leva dado simples."

[techniques.defaults-only-for-undefined]
name = "Padrões só preenchem undefined"
desc = "Um padrão na desestruturação ou em um parâmetro só vale quando o valor é `undefined`. Um `null`, um `0` ou um texto vazio ficam como estão, então confira o `null` você mesmo quando ele puder chegar."

[techniques.hash-private-not-underscore]
name = "Campos `#`, não o hábito do `_`"
desc = "Um nome que começa com `_` é só um pedido. Qualquer um pode ler e escrever. Um campo que começa com `#` só pode ser tocado por código de dentro da classe, então as regras da classe são a única porta."

[techniques.revive-types-after-json-parse]
name = "Reconstrua os tipos depois do `JSON.parse`"
desc = "O JSON leva texto, números, booleanos, `null`, arrays e objetos simples. Uma `Date` volta como texto, e um `Map` ou um método se perde. Reconstrua os tipos num reviver, ou dê à classe um `toJSON`."
+++

# Literais de objeto e desestruturação

- Um literal de objeto é um saco de propriedades com nome.
- Atalhos e chaves calculadas encurtam a escrita.
- A desestruturação lê várias propriedades de uma vez, com padrões.

## ideia.md

```md
# Literais de objeto e desestruturação
- Um literal de objeto `{ a: 1 }` é um conjunto de propriedades com nome, a forma de dado mais comum em JavaScript.
- Atalho: `{ nome, vida }` significa `{ nome: nome, vida: vida }`, e `descrever() { ... }` escreve um método.
- Uma chave calculada `{ [espaco]: "cajado" }` tira o nome da propriedade do valor de `espaco`. Sem os colchetes, `espaco` seria o próprio nome.
- `"vida" in obj` diz se a propriedade existe. Uma propriedade ausente é lida como `undefined`, sem erro.
- A desestruturação `const { vida, nome } = heroi` lê várias propriedades de uma vez. `{ vida: forca }` renomeia, e `{ tela: { idioma } }` entra em um objeto aninhado.
- Um padrão `{ tamanho = 12 }` só vale quando o valor é `undefined`. Um `null`, um `0` e um texto vazio ficam como estão.
- Um parâmetro também pode ser desestruturado, e o `= {}` depois dele deixa quem chama não passar nada.
- Veja o guia da MDN "Working with objects".
```

```notes
3 = "O nome da propriedade é também o nome da variável."
4 = "Os colchetes transformam um valor em nome de propriedade."
7 = "O padrão preenche um buraco. Não troca um valor que está lá."
```

## heroi.js

```javascript
const nome = "Ila";
const vida = 30;
const espaco = "arma";

const heroi = {
  nome,
  vida,
  [espaco]: "cajado",
  descrever() {
    return `${this.nome} tem ${this.vida} de vida`;
  },
};

console.log(heroi);
console.log(heroi.descrever());
console.log(Object.keys(heroi));
console.log("vida" in heroi, heroi.armadura);
```

```output
{
  nome: 'Ila',
  vida: 30,
  arma: 'cajado',
  descrever: [Function: descrever]
}
Ila tem 30 de vida
[ 'nome', 'vida', 'arma', 'descrever' ]
true undefined
```

```notes
6 = "Atalho: a propriedade leva o nome e o valor da variável."
8 = "A propriedade se chama `arma`, o valor que `espaco` guarda."
9 = "Um método escrito dentro do literal."
17 = "Uma propriedade que não existe é `undefined`, não um erro."
```

## padroes.js

```javascript
const salvo = { volume: 0, tema: undefined, mudo: null, tela: { idioma: "pt" } };

const { volume = 5, tema = "escuro", mudo = false, idioma = "en" } = salvo;
console.log(volume, tema, mudo, idioma);

const { tela: { idioma: idiomaTela = "en", tamanho = 12 } } = salvo;
console.log(idiomaTela, tamanho);

function abrir({ largura = 80, altura = 24 } = {}) {
  return `${largura}x${altura}`;
}
console.log(abrir({ largura: 120 }), abrir());
```

```output
0 escuro null en
pt 12
120x24 80x24
```

```notes
3 = "`volume` mantém o 0 e `mudo` mantém o null. Só `tema` e `idioma` são preenchidos."
6 = "Entra em `tela`, renomeia `idioma` para `idiomaTela` e dá um padrão a `tamanho`, em uma linha."
9 = "Padrões para cada campo, e `= {}` para uma chamada sem argumento nenhum."
```

## incidente-padrao.log

{{quiz:c1-incident-1}}

# A cadeia de protótipos

- Todo objeto aponta para um protótipo.
- Uma propriedade ausente é procurada ao longo da cadeia.
- Escrever acontece sempre no próprio objeto.

## ideia.md

```md
# A cadeia de protótipos
- Todo objeto tem um protótipo, outro objeto a que ele recorre. `Object.getPrototypeOf(obj)` o devolve.
- `obj.x` procura `x` em `obj`, depois no protótipo, depois no protótipo do protótipo, até chegar a `null`.
- `Object.create(pai)` cria um objeto novo cujo protótipo é `pai`.
- As propriedades do próprio objeto são suas. `Object.hasOwn(obj, "x")` diz se `x` é própria, e `Object.keys` lista só as próprias.
- `for...in` também visita as propriedades herdadas que podem ser listadas.
- Atribuir `obj.x = 1` sempre escreve em `obj`. Isso esconde um `x` herdado e não mexe no protótipo.
- Uma mudança no protótipo aparece na hora em tudo o que herda dele. Alterar um array ou objeto herdado muda o que é compartilhado.
- Arrays, funções e objetos simples recebem seus métodos de `Array.prototype`, `Function.prototype` e `Object.prototype`.
- Veja o guia da MDN "Inheritance and the prototype chain".
```

```notes
4 = "Um objeto novo que herda de `pai`."
5 = "`hasOwn` ignora a cadeia."
6 = "Por isso o `for...in` muitas vezes pede uma checagem de propriedade própria."
7 = "Escrever nunca sobe pela cadeia."
```

## cadeia.js

```javascript
const animal = {
  come: true,
  descrever() {
    return `come: ${this.come}`;
  },
};

const cachorro = Object.create(animal);
cachorro.late = true;

console.log(Object.getPrototypeOf(cachorro) === animal);
console.log(cachorro.come, Object.hasOwn(cachorro, "come"), Object.hasOwn(cachorro, "late"));
console.log(Object.keys(cachorro));
for (const chave in cachorro) {
  console.log("em:", chave);
}
console.log(cachorro.descrever());
console.log(Object.getPrototypeOf(animal) === Object.prototype);
console.log(Object.getPrototypeOf(Object.prototype));
```

```output
true
true false true
[ 'late' ]
em: late
em: come
em: descrever
come: true
true
null
```

```notes
8 = "`cachorro` começa vazio e herda de `animal`."
12 = "`cachorro.come` é achado no protótipo, então não é uma propriedade própria."
13 = "`Object.keys` lista só as próprias."
14 = "`for...in` também anda pelo que é herdado."
19 = "A cadeia termina em `null`."
```

## sombra.js

```javascript
const base = { som: "..." };
const gato = Object.create(base);
gato.som = "miau";
console.log(gato.som, base.som);
delete gato.som;
console.log(gato.som);
base.som = "chiado";
console.log(gato.som);
console.log(Object.getPrototypeOf([]) === Array.prototype);
console.log(typeof Object.getPrototypeOf([]).map);
console.log(Object.getPrototypeOf(Array.prototype) === Object.prototype);
```

```output
miau ...
...
chiado
true
function
true
```

```notes
3 = "A escrita cria uma propriedade própria em `gato`. `base` fica intacta."
5 = "Apagar a propriedade própria descobre a herdada de novo."
7 = "`gato` vê a mudança na hora: ele ainda lê de `base`."
9 = "Todo array herda de `Array.prototype`, onde mora o `map`."
```

# Classes

- `class` é um jeito limpo de escrever construtores e protótipos.
- Campos `#` são privados, `static` pertence à classe.
- `extends` e `super` reaproveitam um pai.

## ideia.md

```md
# Classes
- `class Nome { ... }` tem um `constructor`, que roda em `new Nome(...)`, e métodos, que vão para o protótipo.
- Um campo que começa com `#` é privado: precisa ser declarado no corpo da classe, e só código de dentro dela pode ler ou escrever. Fora, até a sintaxe é recusada.
- Um sublinhado, como em `_ouro`, é só um hábito de nomes: o campo é público e qualquer um pode mudá-lo.
- Os membros `static` pertencem à classe, não às instâncias: `Nome.total`, `Nome.criar()`.
- `get ouro() { ... }` roda quando `obj.ouro` é lido. Sem um setter, uma atribuição lança um `TypeError`.
- `class Balsa extends Barco` liga `Balsa` a `Barco` pela cadeia de protótipos.
- No constructor de uma subclasse, chame `super(...)` antes de usar `this`. Dentro de um método, `super.nome()` chama a versão do pai.
- Compare: no Rust do Lambdaria, o `MasterId` em `crates/shared/src/content.rs` mantém o campo privado, então o único jeito de criar um é `MasterId::new`, que confere o texto. Lá o compilador garante o que o `#` garante aqui.
- Veja os guias da MDN "Classes" e "Private properties".
```

```notes
3 = "Um nome privado não é uma propriedade: não dá para listá-lo, e um erro de digitação é um erro."
4 = "O sublinhado pede, o `#` proíbe."
6 = "Um getter se lê como uma propriedade. Sem setter, é só de leitura."
8 = "Esquecer o `super` primeiro é um `ReferenceError`."
```

## cofre.js

```javascript
class Cofre {
  #ouro;
  static abertos = 0;

  constructor(ouro) {
    this.#ouro = ouro;
  }

  get ouro() {
    return this.#ouro;
  }

  sacar(valor) {
    if (valor > this.#ouro) {
      throw new RangeError("ouro insuficiente");
    }
    this.#ouro -= valor;
    Cofre.abertos += 1;
    return this;
  }

  static dePecas(pecas) {
    return new Cofre(pecas * 10);
  }
}

const cofre = Cofre.dePecas(5);
cofre.sacar(20).sacar(5);
console.log(cofre.ouro, Cofre.abertos);
console.log(Object.keys(cofre), cofre.ouro);
cofre.ouro = 1000;
```

```output
25 2
[] 25
cofre.js:31
cofre.ouro = 1000;
           ^

TypeError: Cannot set property ouro of #<Cofre> which has only a getter
    at cofre.js:31:12

Node.js v26.15.0
```

```notes
2 = "Um campo privado é declarado no corpo, com `#`."
3 = "`static`: um valor para a classe, lido como `Cofre.abertos`."
6 = "Só código de dentro da classe pode tocar em `#ouro`."
9 = "Um getter se lê como uma propriedade, sem parênteses."
14 = "As regras moram em um lugar só, então nada pode pulá-las."
19 = "Devolver `this` deixa as chamadas encadeadas."
22 = "Um método estático é chamado na classe e pode criar instâncias."
30 = "Um campo privado não é uma propriedade, então `Object.keys` não mostra nada."
31 = "Sem setter, a atribuição lança e o programa para."
```

## barcos.js

```javascript
class Barco {
  constructor(nome, lugares) {
    this.nome = nome;
    this.lugares = lugares;
  }

  descrever() {
    return `${this.nome} tem ${this.lugares} lugares`;
  }
}

class Balsa extends Barco {
  constructor(nome) {
    super(nome, 2);
    this.tabuas = 6;
  }

  descrever() {
    return `${super.descrever()} em ${this.tabuas} tabuas`;
  }
}

const balsa = new Balsa("Pip");
console.log(balsa.descrever());
console.log(Object.getPrototypeOf(Balsa) === Barco);
console.log(Object.getPrototypeOf(Balsa.prototype) === Barco.prototype);
console.log(balsa instanceof Barco, typeof Barco);
```

```output
Pip tem 2 lugares em 6 tabuas
true
true
true function
```

```notes
12 = "`extends` liga `Balsa` a `Barco`."
14 = "O constructor do pai roda primeiro e define `nome` e `lugares`."
19 = "`super.descrever()` é a versão do pai do método."
25 = "Duas cadeias, uma para a classe e outra para as suas instâncias."
27 = "`instanceof` segue a cadeia. E uma classe é uma função."
```

## armadilha-privado.js

{{quiz:c3-trap-1}}

# JSON de ida e volta

- `JSON.stringify` faz texto, `JSON.parse` lê de volta.
- Só dado simples sobrevive à viagem.
- Um reviver e o `toJSON` reconstroem o resto.

## ideia.md

```md
# JSON de ida e volta
- `JSON.stringify(valor)` faz texto, e `JSON.parse(texto)` lê de volta.
- O JSON guarda textos, números, `true`, `false`, `null`, arrays e objetos simples. Nada além disso.
- Em um objeto, uma propriedade `undefined` ou um método fica de fora. Em um array vira `null`.
- Uma `Date` vira texto ISO e continua texto depois do `JSON.parse`. Um `Map` e um `Set` viram `{}`, e `NaN` vira `null`.
- O `JSON.parse` sempre cria objetos simples: sem classe, sem métodos de protótipo.
- Um reviver, o segundo argumento do `JSON.parse`, roda para cada chave e devolve o valor a manter: reconstrua a `Date` ali.
- O `toJSON()` de um objeto diz ao `JSON.stringify` o que escrever por ele.
- Texto inválido lança um `SyntaxError`. Um terceiro argumento como `2` indenta o texto.
- Veja a referência da MDN "JSON".
```

```notes
3 = "Tudo fora dessa lista é mudado ou perdido."
4 = "Sem erro, sem aviso: o dado simplesmente some."
7 = "O reviver é onde os tipos são reconstruídos."
8 = "A classe decide como o seu texto fica."
```

## ida-e-volta.js

```javascript
const missao = {
  titulo: "Achar a chave",
  prazo: new Date("2026-12-24T18:00:00Z"),
  etiquetas: new Set(["facil"]),
  passos: new Map([["a", 1]]),
  premio: undefined,
  nota: NaN,
  relatorio() {
    return this.titulo;
  },
};

const texto = JSON.stringify(missao);
console.log(texto);
const volta = JSON.parse(texto);
console.log(typeof volta.prazo, volta.relatorio);
```

```output
{"titulo":"Achar a chave","prazo":"2026-12-24T18:00:00.000Z","etiquetas":{},"passos":{},"nota":null}
string undefined
```

```notes
3 = "Uma `Date` é escrita como texto ISO."
4 = "Um `Set` vira `{}`: os itens não são propriedades."
5 = "Um `Map` é igual."
6 = "`premio` fica de fora."
7 = "`NaN` não tem forma em JSON, então é escrito como `null`."
16 = "Um texto, não uma `Date`, e o método sumiu."
```

## revividor.js

```javascript
const texto = '{"nome":"Ila","entrou":"2026-03-05T08:00:00.000Z","nivel":4}';
const jogador = JSON.parse(texto, (chave, valor) => {
  if (chave === "entrou") {
    return new Date(valor);
  }
  return valor;
});
console.log(jogador.entrou instanceof Date, jogador.entrou.getUTCFullYear());

class Moeda {
  constructor(valor) {
    this.valor = valor;
  }

  toJSON() {
    return { tipo: "moeda", valor: this.valor };
  }
}

console.log(JSON.stringify({ bolsa: [new Moeda(3)] }, null, 2));

try {
  JSON.parse("{ruim");
} catch (erro) {
  console.log(erro.name);
}
```

```output
true 2026
{
  "bolsa": [
    {
      "tipo": "moeda",
      "valor": 3
    }
  ]
}
SyntaxError
```

```notes
2 = "O reviver recebe cada chave e valor, e devolve o que manter."
4 = "O texto vira uma `Date` de verdade de novo."
15 = "O `stringify` chama o `toJSON` e escreve o que ele devolve."
20 = "`null, 2`: sem filtro, dois espaços de indentação."
```

## incidente-data.log

{{quiz:c4-incident-1}}

## incidente-mapa.log

{{quiz:c4-incident-2}}

# Extra: exports nomeados e padrão

- `export const` e `export function` são exports nomeados.
- `export default` é um valor sem nome por arquivo.
- Um import nomeado precisa casar com o nome, então os erros aparecem cedo.

## ideia.md

```md
# Extra: exports nomeados e padrão
- Um export nomeado se escreve `export const limite = 3;` e se importa com `import { limite } from "./arquivo.js"`.
- Um export padrão, `export default class Tesouro {}`, é um valor por arquivo. Quem importa escolhe qualquer nome: `import Bau from "./arquivo.js"`.
- `import { dobro as dobrar }` renomeia um import nomeado só para este arquivo.
- Um import nomeado precisa casar com o nome exportado. Um nome errado para o programa quando o módulo carrega, antes de qualquer código rodar.
- Um import padrão compila com qualquer nome, então um erro de digitação passa batido e a mesma coisa ganha nomes diferentes em arquivos diferentes.
- Exports nomeados são mais fáceis de achar com uma busca e de renomear com um editor, já que todo arquivo usa o mesmo nome.
- `import * as ns from "./arquivo.js"` junta todos os exports em um objeto, e `default` é uma das suas chaves.
- Veja a referência da MDN "export" e a documentação do Node.js "Modules: ECMAScript modules".
```

```notes
3 = "O nome fica a cargo de quem importa, e só há um por arquivo."
5 = "Um nome errado falha cedo e alto."
6 = "Com o padrão, cada arquivo pode inventar o seu nome."
```

## exportacoes.js

```javascript
import * as eu from "./exportacoes.js";
import Bau, { dobro as dobrar } from "./exportacoes.js";
import caminho, { join } from "node:path";

export const limite = 3;

export function dobro(n) {
  return n * 2;
}

export default class Tesouro {}

console.log(Object.keys(eu));
console.log(Bau === eu.default, Bau.name, dobrar(limite));
console.log(join("a", "b"), caminho.join === join);
```

```output
[ 'default', 'dobro', 'limite' ]
true Tesouro 6
a/b true
```

```notes
1 = "Um módulo pode importar a si mesmo, o que deixa um arquivo mostrar os próprios exports."
2 = "`Bau` é o export padrão com outro nome, e `dobro` é renomeado com `as`."
3 = "O `node:path` oferece um export padrão e exports nomeados."
11 = "No máximo um export padrão por arquivo."
13 = "O namespace lista os exports nomeados e a chave `default`."
```

## renomear.js

```javascript
import Qualquer from "node:path";
console.log(Qualquer.sep);

import { juntar } from "node:path";
console.log(juntar("a", "b"));
```

```output
renomear.js:4
import { juntar } from "node:path";
         ^^^^^^
SyntaxError: The requested module 'node:path' does not provide an export named 'juntar'
    at ModuleJobSync.instantiateSync (node:internal/modules/esm/module_job:635:19)
    at node:internal/modules/esm/loader:375:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
1 = "Qualquer nome serve para um import padrão, então um erro de digitação não seria pego."
4 = "O import nomeado errado falha na hora de carregar, antes de a linha 2 rodar."
```
