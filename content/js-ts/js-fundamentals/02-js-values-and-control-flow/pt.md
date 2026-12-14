+++
title = "Valores e controle de fluxo"
npc = "Mestre Nilo Cambraia"
hello = [
  "Entre. O JavaScript compara um número com uma string, diz que são iguais e não avisa ninguém.",
  "Vamos olhar os valores, como são comparados e as voltas que um programa dá, com as armadilhas de cada um.",
]
after = "Muito bem. Nesta linguagem, diga exatamente o que você quer dizer e confira o que recebeu."

[techniques.strict-equality-by-default]
name = "`===` por padrão, `==` quase nunca"
desc = "`==` converte os operandos antes, então `0 == \"\"` é verdadeiro. `===` não converte. `NaN` não é igual a si mesmo, então teste-o com `Number.isNaN`."

[techniques.nullish-for-defaults]
name = "`??` para valores padrão, não `||`"
desc = "`a || b` troca todo `a` falsy, até um `0` ou `\"\"` válido. `a ?? b` troca só `null` e `undefined`, e `?.` lê um caminho que pode faltar."

[techniques.cents-and-bigint-for-exact-numbers]
name = "Centavos inteiros e `bigint` para números exatos"
desc = "Um `number` é um float binário: `0.1 + 0.2` escorrega, e inteiros acima de 2 ** 53 se confundem. Guarde dinheiro em centavos inteiros e ids grandes como `bigint` ou texto."
+++

# Tipos primitivos e typeof

- O JavaScript tem sete tipos primitivos, e todo o resto é objeto.
- `typeof` dá o nome do tipo, com um erro famoso: `null`.

## ideia.md

```md
# Tipos primitivos e `typeof`
- O JavaScript tem sete tipos primitivos: `string`, `number`, `bigint`, `boolean`, `undefined`, `symbol` e `null`. Todo o resto é objeto.
- Um primitivo é um valor simples e não muda. `toUpperCase()` devolve uma string nova e deixa a antiga como estava.
- `typeof` dá o nome do tipo como string: `"string"`, `"number"`, `"bigint"`, `"boolean"`, `"undefined"`, `"symbol"`, `"function"` ou `"object"`.
- `typeof null` é `"object"`. É um erro antigo mantido por compatibilidade. Teste o null com `=== null`.
- Arrays também são objetos, então `typeof []` é `"object"`. Pergunte com `Array.isArray(valor)`.
- `new String("x")` cria um objeto empacotador, não uma string. Escreva literais simples.
- Veja a MDN, "JavaScript data types and data structures".
```

```notes
2 = "Sete primitivos. Uma função diz o próprio nome, `function`."
5 = "A checagem que surpreende: `null` não é um objeto."
6 = "`typeof` não separa um array de um objeto simples."
```

## tipos.js

```javascript
console.log(typeof "texto", typeof 42, typeof 10n, typeof true);
console.log(typeof undefined, typeof Symbol("chave"));
console.log(typeof null, typeof {}, typeof [], typeof (() => 1));
console.log(Array.isArray([]), Array.isArray({}));
```

```output
string number bigint boolean
undefined symbol
object object object function
true false
```

```notes
1 = "Quatro primitivos. O sufixo `n` cria um `bigint`."
3 = "`null` diz `object`: o erro antigo."
4 = "`Array.isArray` separa um array de um objeto simples."
```

## textos.js

```javascript
const palavra = "node";
console.log(palavra.toUpperCase(), palavra);
try {
  palavra[0] = "N";
} catch (erro) {
  console.log(erro.name + ": " + erro.message);
}
const caixa = new String("node");
console.log(typeof palavra, typeof caixa);
```

```output
NODE node
TypeError: Cannot assign to read only property '0' of string 'node'
string object
```

```notes
2 = "`toUpperCase()` cria uma string nova. A original fica."
4 = "Uma string não se edita no lugar. Um módulo roda em modo estrito, então isto lança erro."
8 = "Um objeto empacotador, não uma string."
9 = "`typeof` separa os dois."
```

# Números: number e bigint

- Um `number` é um float binário, então decimais escorregam.
- `bigint` é exato.

## ideia.md

```md
# Números: `number` e `bigint`
- Um `number` é um float binário de 64 bits, para inteiros e frações. Não existe um tipo inteiro.
- Só frações feitas de potências de dois, como 0.5, são exatas. `0.1` é guardado como o valor binário mais próximo, então `0.1 + 0.2` é `0.30000000000000004`.
- Não compare floats com `===`. Compare a diferença com `Number.EPSILON`, ou guarde dinheiro em centavos inteiros e divida no fim.
- Inteiros são exatos até `Number.MAX_SAFE_INTEGER`, 2 ** 53 - 1. Acima dele, vizinhos se confundem. `Number.isSafeInteger` e `Number.isInteger` conferem um valor.
- `JSON.parse` lê todo número como `number`, então um id acima de 2 ** 53 é arredondado antes de o seu código vê-lo. Envie ids grandes como texto.
- Um `bigint` guarda um inteiro de qualquer tamanho, escrito `10n`. Ele não se mistura com `number`: `1n + 1` lança um `TypeError`. Converta de propósito com `BigInt(x)` ou `Number(x)`. `7n / 2n` é `3n`: sem frações.
- Veja a MDN, "Number" e "BigInt".
```

```notes
3 = "O erro está no valor guardado, não na soma."
5 = "Acima do limite, um inteiro não é seguro."
```

## flutuantes.js

```javascript
console.log(0.1 + 0.2);
console.log(0.1 + 0.2 === 0.3);
console.log(Math.abs(0.1 + 0.2 - 0.3) < Number.EPSILON);
console.log(Number.MAX_SAFE_INTEGER);
console.log(Number.MAX_SAFE_INTEGER + 1, Number.MAX_SAFE_INTEGER + 2);
const preco = 4.35;
console.log(preco * 100, Math.round(preco * 100));
```

```output
0.30000000000000004
false
true
9007199254740991
9007199254740992 9007199254740992
434.99999999999994 435
```

```notes
1 = "A soma fica um fio acima de 0.3."
3 = "Compare a diferença, não os dois valores."
5 = "Passado o limite seguro, duas somas diferentes caem no mesmo número."
6 = "Um preço guardado como float."
7 = "O produto fica um fio abaixo de 435. Arredondar dá centavos inteiros."
```

## grandes.js

```javascript
const grande = 2n ** 64n;
console.log(grande, typeof grande);
console.log(BigInt(Number.MAX_SAFE_INTEGER) + 2n);
try {
  console.log(grande + 1);
} catch (erro) {
  console.log(erro.name + ": " + erro.message);
}
console.log(Number(grande), 7n / 2n);
```

```output
18446744073709551616n bigint
9007199254740993n
TypeError: Cannot mix BigInt and other types, use explicit conversions
18446744073709552000 3n
```

```notes
1 = "O sufixo `n` cria um `bigint`."
5 = "Misturar `bigint` e `number` é recusado."
9 = "De volta a `number` arredonda."
```

## incidente-id.log

{{quiz:c2-incident-1}}

## incidente-total.log

{{quiz:c2-incident-2}}

# Igualdade, NaN e valores verdadeiros

- `==` converte, `===` não, e `NaN` não é igual a nada.
- Em um `if`, todo valor é truthy ou falsy.

## ideia.md

```md
# Igualdade, `NaN` e valores verdadeiros
- `===` compara sem converter. `==` converte os operandos antes, então `"5" == 5` e `0 == ""` são verdadeiros. Use `===` por padrão.
- `NaN` é o que uma conta que falhou devolve, como `Number("abc")`. É o único valor que não é igual a si mesmo, então `x === NaN` é sempre falso. Use `Number.isNaN(x)`.
- `Object.is` é `===` com duas diferenças: `Object.is(NaN, NaN)` é verdadeiro e `Object.is(0, -0)` é falso.
- Objetos e arrays se comparam por identidade: dois `{ id: 1 }` separados não são `===`, não importa o que guardem.
- Em um `if`, todo valor é truthy ou falsy. Os falsy são `false`, `0`, `-0`, `0n`, `""`, `null`, `undefined` e `NaN`. Todo o resto é truthy, até `"0"`, `"false"`, `[]` e `{}`.
- Truthy responde "existe algo", não "é válido". Diga o que quer dizer: compare, ou teste o tipo.
- Veja a MDN, "Equality comparisons and sameness".
```

```notes
2 = "`==` é uma tabela de conversões para decorar, ou evitar."
3 = "`Number.isNaN` é o teste que funciona."
6 = "Uma string com texto é truthy, diga o que disser."
```

## igualdade.js

```javascript
console.log("5" == 5, 0 == "", null == undefined, null == 0);
console.log("5" === 5, 0 === "", null === undefined);
console.log(NaN === NaN, Number.isNaN(NaN), Number.isNaN("abc"));
console.log(Object.is(NaN, NaN), Object.is(0, -0), 0 === -0);
```

```output
true true true false
false false false
false true false
true false true
```

```notes
1 = "`==` converte antes de comparar."
2 = "`===` não converte: tipos diferentes são diferentes."
3 = "`NaN` não é igual a si mesmo."
4 = "`Object.is` acerta `NaN` e o sinal do zero."
```

## verdade.js

```javascript
const casos = [
  [0, "zero"],
  ["", "texto vazio"],
  ["0", "texto zero"],
  [[], "lista vazia"],
  [{}, "objeto vazio"],
  [NaN, "NaN"],
  [0n, "bigint zero"],
];
for (const par of casos) {
  console.log(par[1] + ": " + (par[0] ? "truthy" : "falsy"));
}
```

```output
zero: falsy
texto vazio: falsy
texto zero: truthy
lista vazia: truthy
objeto vazio: truthy
NaN: falsy
bigint zero: falsy
```

```notes
4 = "Texto com um zero dentro é texto."
5 = "Uma lista vazia é truthy."
6 = "Um objeto vazio também."
11 = "O teste de um `if`, escrito como ternário."
```

## incidente-ambiente.log

{{quiz:c3-incident-1}}

## armadilha-total.js

{{quiz:c3-trap-1}}

# Valores ausentes, switch e laços

- `null` e `undefined` querem dizer ausente, e o `??` só conhece esses dois.
- `switch` atravessa os casos, e `for...in` percorre chaves.

## ideia.md

```md
# Valores ausentes, `switch` e laços
- `undefined` quer dizer "nunca definido": uma propriedade que falta, um parâmetro não passado. `null` quer dizer "definido como nada" de propósito.
- `a ?? b` dá `b` só quando `a` é `null` ou `undefined`. `a || b` dá `b` para qualquer `a` falsy, então troca um `0` ou `""` válido.
- Use `??` para valores padrão. Use `||` só quando todo valor falsy quer dizer "ausente".
- `a?.b` para em `null` ou `undefined` e dá `undefined` em vez de lançar erro. Também existe como `a?.[chave]`.
- `switch` compara com `===` e atravessa para o caso seguinte, a menos que você use `break` ou `return`. Um `default` pega o resto.
- `for (const x of lista)` percorre os valores de um array ou de uma string. `for (const k in obj)` percorre as chaves enumeráveis de um objeto, como strings.
- Não use `for...in` em um array: ele dá os índices como strings, mais qualquer propriedade extra.
- Veja a MDN, "Nullish coalescing operator (??)" e "Optional chaining (?.)".
```

```notes
3 = "`||` e `??` só diferem em valores falsy que não são ausentes."
5 = "A cadeia para no primeiro elo ausente."
6 = "Um `break` esquecido é um bug clássico."
8 = "Use `for...of` em arrays."
```

## ausente.js

```javascript
const config = { tentativas: 0, nome: "", porta: null };
console.log(config.tentativas || 3, config.tentativas ?? 3);
console.log(config.nome || "anonimo", config.nome ?? "anonimo");
console.log(config.porta ?? 8080, config.servidor ?? "localhost");
console.log(config.proxy?.url, config.proxy?.url ?? "nenhum");
console.log(typeof config.servidor, config.servidor === undefined);
```

```output
3 0
anonimo
8080 localhost
undefined nenhum
undefined true
```

```notes
2 = "`||` troca o 0. `??` o mantém."
3 = "O mesmo para a string vazia."
4 = "`null` e `undefined` ficam com o valor padrão."
5 = "`?.` para no proxy que falta."
6 = "Uma propriedade que falta é `undefined`."
```

## fluxo.js

```javascript
function peso(pacote) {
  let total = 1;
  switch (pacote) {
    case "caixa":
      total += 4;
    case "saco":
      total += 2;
      break;
    default:
      total = 0;
  }
  return total;
}
console.log(peso("caixa"), peso("saco"), peso("barril"));
const letras = ["a", "b"];
letras.marca = "x";
for (const item of letras) console.log(item);
for (const chave in letras) console.log(chave, typeof chave);
```

```output
7 3 0
a
b
0 string
1 string
marca string
```

```notes
5 = "Sem `break`: este caso atravessa para o seguinte."
8 = "`break` encerra a travessia."
14 = "A caixa recebe as duas somas."
16 = "Uma propriedade extra no array."
17 = "`of` percorre os valores."
18 = "`in` percorre as chaves, como strings, com a propriedade extra."
```

## incidente-plano.log

{{quiz:c4-incident-1}}

## armadilha-volume.js

{{quiz:c4-trap-1}}

# Extra: strings são UTF-16

- `length` conta unidades de 16 bits, não o que o leitor vê.
- `Intl` formata para uma região, e você deve nomeá-la.

## ideia.md

```md
# Extra: strings são UTF-16
- Uma string é uma sequência de unidades de código UTF-16, de 16 bits cada. `length` conta unidades de código, não o que o leitor vê.
- Um caractere acima de U+FFFF, como um emoji, ocupa duas unidades, então o seu `length` é 2. `Array.from(texto)` e `for...of` percorrem pontos de código inteiros.
- `texto.codePointAt(0)` dá o ponto de código do primeiro caractere. `"\u{1F680}"` é o escape de U+1F680.
- Uma letra acentuada pode ser um ponto de código (`"\u00e9"`) ou dois (`"e\u0301"`). Parecem iguais, mas não são `===`.
- `Intl` formata números e datas para uma região. Passe uma explicitamente, como `"en-US"` ou `"pt-BR"`. Sem ela, o resultado segue a máquina que roda o código.
- Veja a MDN, "Intl" e "String".
```

```notes
3 = "Duas unidades de código formam um emoji."
6 = "Nomeie a região, ou a saída muda com a máquina."
```

## utf16.js

```javascript
const foguete = "\u{1F680}";
console.log(foguete.length, Array.from(foguete).length, foguete.codePointAt(0));
console.log(foguete.codePointAt(0).toString(16));
console.log("caf\u00e9".length, "cafe\u0301".length);
console.log("caf\u00e9" === "cafe\u0301");
```

```output
2 1 128640
1f680
4 5
false
```

```notes
2 = "Duas unidades de código, um ponto de código."
3 = "A forma hexadecimal do ponto de código."
4 = "Um ponto de código contra dois."
5 = "O mesmo visual, mas não são iguais."
```

## regiao.js

```javascript
const valor = 1234567.891;
console.log(new Intl.NumberFormat("en-US").format(valor));
console.log(new Intl.NumberFormat("de-DE").format(valor));
const moeda = { style: "currency", currency: "BRL" };
console.log(new Intl.NumberFormat("pt-BR", moeda).format(valor));
const dia = new Intl.DateTimeFormat("en-US", { timeZone: "UTC", dateStyle: "medium" });
console.log(dia.format(new Date(0)));
```

```output
1,234,567.891
1.234.567,891
R$ 1.234.567,89
Jan 1, 1970
```

```notes
2 = "Vírgula para milhares, ponto para decimais."
3 = "O contrário."
5 = "Uma moeda, na região do leitor."
7 = "Uma data, com o fuso nomeado."
```
