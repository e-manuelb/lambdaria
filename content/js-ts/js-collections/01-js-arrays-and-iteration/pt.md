+++
title = "Arrays e iteração"
npc = "Mestre Nilo Fileira"
hello = [
  "Em fila, pessoal. Uma boa lista é só metade do trabalho. A outra metade é como você a percorre.",
  "Hoje a gente transforma, filtra e dobra arrays, aprende quais métodos mudam a lista e quais devolvem uma cópia, e vê como o `for...of` funciona de verdade.",
]
after = "Muito bem. Dê um valor inicial ao `reduce`, ordene uma cópia com um comparador, e deixe um gerador produzir sequências longas um item por vez."

[techniques.give-reduce-a-start-value]
name = "Dar um valor inicial ao `reduce`"
desc = "Passe o segundo argumento do `reduce`. Um array vazio devolve esse valor, e a chamada num array vazio deixa de lançar um `TypeError`."

[techniques.sort-a-copy-with-a-comparator]
name = "Ordenar uma cópia, com comparador"
desc = "Use `toSorted((a, b) => a - b)` para números. O array original não é tocado, e o comparador impede que os números sejam ordenados como texto."

[techniques.lazy-sequence-with-generator]
name = "Uma sequência preguiçosa com gerador"
desc = "Escreva `function*` com `yield` para produzir valores um de cada vez, e pare com `take`. Um objeto gerador se esgota depois de uma passada."
+++

# map, filter e companhia

- `map` cria um array novo mudando cada item.
- `filter` guarda os itens que passam num teste.
- `find`, `findLast`, `some`, `every` e `flatMap` respondem a outras perguntas sobre uma lista.

## ideia.md

```md
# map, filter e companhia
- `map(fn)` devolve um array novo do mesmo tamanho, com `fn` aplicada a cada item.
- `filter(fn)` devolve um array novo só com os itens para os quais `fn` é verdadeira.
- Nenhum dos dois muda o array em que foi chamado.
- `find` devolve o primeiro que combina, `findLast` o último, e os dois dão `undefined` quando nada combina.
- `some` pergunta se algum item passa. `every` pergunta se todos passam, e é verdadeiro para um array vazio.
- `flatMap(fn)` transforma e depois junta um nível de arrays num só.
- Veja a MDN, "Array".
```

```notes
2 = "Mesmo tamanho da entrada, um resultado por item."
3 = "O resultado pode ser menor, ou vazio."
4 = "O original continua como estava."
5 = "`undefined` é fácil de esquecer. Confira antes de ler uma propriedade."
6 = "Uma lista vazia passa em `every` porque nada falha."
```

## transformar.js

```javascript
const precos = [12, 5, 30, 8];
const dobrados = precos.map((p) => p * 2);
const caros = precos.filter((p) => p > 9);
console.log(dobrados);
console.log(caros);
console.log(precos);
const bolsas = [["corda", "lampada"], ["mapa"], []];
console.log(bolsas.map((b) => b.length));
console.log(bolsas.flatMap((b) => b));
```

```output
[ 24, 10, 60, 16 ]
[ 12, 30 ]
[ 12, 5, 30, 8 ]
[ 2, 1, 0 ]
[ 'corda', 'lampada', 'mapa' ]
```

```notes
2 = "`map` devolve quatro números novos."
3 = "`filter` guarda só os preços acima de 9."
6 = "`precos` não foi tocado por nenhuma das chamadas."
8 = "`map` devolve um número por bolsa."
9 = "`flatMap` junta as bolsas num array plano."
```

## buscar.js

```javascript
const pontos = [40, 75, 90, 62, 88];
console.log(pontos.find((s) => s > 80));
console.log(pontos.findLast((s) => s > 80));
console.log(pontos.find((s) => s > 100));
console.log(pontos.some((s) => s > 100), pontos.every((s) => s > 30));
console.log([].every((s) => s > 30), [].some((s) => s > 30));
```

```output
90
88
undefined
false true
true false
```

```notes
2 = "A primeira pontuação acima de 80."
3 = "`findLast` começa pelo fim."
4 = "Nada combina, então o resultado é `undefined`, não um erro."
6 = "Num array vazio, `every` é verdadeiro e `some` é falso."
```

## incidente_busca.log

{{quiz:c1-incident-1}}

# reduce

- `reduce` dobra uma lista inteira num só valor.
- O segundo argumento é o valor inicial.
- Às vezes um laço simples é mais claro.

## ideia.md

```md
# reduce
- `reduce(fn, inicio)` chama `fn(acc, item)` para cada item. O que `fn` devolve vira o próximo `acc`.
- O valor inicial é o primeiro `acc`. Sem ele, usa-se o primeiro item e o laço começa no segundo.
- Sem valor inicial, um array vazio lança um `TypeError`. Com um, ele só devolve o valor inicial.
- O valor inicial pode ser um número, ou um objeto ou array que você vai preenchendo.
- Use `reduce` quando o resultado é um só valor feito de todos os itens, como um total ou uma contagem por chave.
- Use um laço quando precisar de `break`, ou quando acompanhar mais de um resultado numa passada.
- Veja a MDN, "Array".
```

```notes
2 = "`acc` é o resultado parcial."
4 = "O erro do array vazio causa muita queda de madrugada."
5 = "Um objeto como valor inicial deixa o `reduce` montar uma tabela."
7 = "Um laço pode parar cedo. O `reduce` sempre visita todos os itens."
```

## reduzir.js

```javascript
const pedidos = [12, 5, 30, 8];
const total = pedidos.reduce((soma, n) => soma + n, 0);
console.log(total);
const contagem = ["a", "b", "a", "c", "a"].reduce((acc, ch) => {
  acc[ch] = (acc[ch] ?? 0) + 1;
  return acc;
}, {});
console.log(contagem);
console.log([].reduce((soma, n) => soma + n, 0));
console.log([].reduce((soma, n) => soma + n));
```

```output
55
{ a: 3, b: 1, c: 1 }
0
reduzir.js:10
console.log([].reduce((soma, n) => soma + n));
               ^

TypeError: Reduce of empty array with no initial value
    at Array.reduce (<anonymous>)
    at reduzir.js:10:16
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
2 = "O `0` é o valor inicial, então `soma` começa em 0."
4 = "O valor inicial é um objeto vazio."
5 = "`acc[ch] ?? 0` lê a contagem antiga, ou 0 para uma letra nova."
9 = "Um array vazio com valor inicial é tranquilo: a resposta é 0."
10 = "Sem valor inicial e sem itens, não há por onde começar, então o `reduce` lança um erro."
```

## laco_ou_reduce.js

```javascript
const niveis = [3, 8, 12, 5, 20];
let primeiroAlto;
for (const nv of niveis) {
  if (nv > 10) {
    primeiroAlto = nv;
    break;
  }
}
console.log(primeiroAlto, niveis.find((nv) => nv > 10));
let minimo = Infinity;
let maximo = -Infinity;
for (const nv of niveis) {
  minimo = Math.min(minimo, nv);
  maximo = Math.max(maximo, nv);
}
console.log(minimo, maximo);
```

```output
12 12
3 20
```

```notes
6 = "O `break` para o laço no primeiro acerto."
9 = "O `find` diz a mesma coisa numa linha, então prefira-o aqui."
12 = "Dois resultados de uma vez: um laço deixa isso fácil de ler."
```

## incidente_grupo_vazio.log

{{quiz:c2-incident-1}}

# Mudar a lista ou copiá-la?

- `sort`, `reverse` e `splice` mudam o array em que são chamados.
- `toSorted`, `toReversed`, `toSpliced` e `with` devolvem uma cópia alterada.
- O `sort` padrão compara os itens como texto.

## ideia.md

```md
# Mudar a lista ou copiá-la?
- `sort`, `reverse` e `splice` mudam o array no lugar. Todo mundo que guarda esse array vê a mudança.
- `toSorted`, `toReversed`, `toSpliced` e `with(indice, valor)` não o tocam e devolvem um array novo.
- `slice(inicio, fim)` também devolve uma cópia, de uma parte do array.
- A ordem padrão de `sort` e `toSorted` transforma os itens em texto. Então o 10 vem antes do 9.
- Para números, dê um comparador: `(a, b) => a - b`.
- O `tools/atlas/export.mjs` do Lambdaria usa `.sort()` para listar arquivos.
- Veja a MDN, "Array.prototype.sort()".
```

```notes
2 = "No lugar: o outro código que guarda o array leva um susto."
3 = "Uma cópia: o original fica seguro."
5 = "Ordem de texto: `\"10\"` é menor que `\"9\"`."
6 = "Um comparador devolve um número negativo, zero ou positivo."
```

## copias.js

```javascript
const fila = [3, 1, 2];
const ordenada = fila.toSorted();
console.log(ordenada, fila);
fila.sort();
console.log(fila);
const invertida = fila.toReversed();
console.log(invertida, fila);
const trocada = fila.with(0, 99);
console.log(trocada, fila);
const cortada = fila.toSpliced(1, 1);
console.log(cortada, fila);
console.log(fila.splice(1, 1), fila);
```

```output
[ 1, 2, 3 ] [ 3, 1, 2 ]
[ 1, 2, 3 ]
[ 3, 2, 1 ] [ 1, 2, 3 ]
[ 99, 2, 3 ] [ 1, 2, 3 ]
[ 1, 3 ] [ 1, 2, 3 ]
[ 2 ] [ 1, 3 ]
```

```notes
2 = "`toSorted` devolve um array novo ordenado."
3 = "`fila` ainda tem a ordem antiga."
4 = "`sort` reordena a própria `fila`."
8 = "`with` devolve uma cópia em que o índice 0 guarda 99."
10 = "`toSpliced(1, 1)` é uma cópia sem o item do índice 1."
12 = "`splice` tira o item de `fila` e devolve o que tirou."
```

## ordem_padrao.js

```javascript
const xp = [10, 9, 1, 100];
console.log(xp.toSorted());
console.log(xp.toSorted((a, b) => a - b));
console.log(["b", "a", "C"].toSorted());
```

```output
[ 1, 10, 100, 9 ]
[ 1, 9, 10, 100 ]
[ 'C', 'a', 'b' ]
```

```notes
2 = "Ordenado como texto: \"1\", \"10\", \"100\", \"9\"."
3 = "O comparador torna a ordenação numérica."
4 = "Até para palavras, as maiúsculas vêm antes das minúsculas."
```

## armadilha_ordem.js

{{quiz:c3-trap-1}}

## incidente_placar.log

{{quiz:c3-incident-1}}

# Iteradores e geradores

- O `for...of` pede um iterador ao objeto e chama o `next` dele várias vezes.
- Cada chamada devolve `{ value, done }`.
- Uma função geradora cria o iterador para você, e só roda quando pedida.

## ideia.md

```md
# Iteradores e geradores
- Um iterável tem um método `[Symbol.iterator]()` que devolve um iterador. Arrays, strings, maps e sets têm um.
- Um iterador tem `next()`, que devolve `{ value, done }`. Quando `done` é verdadeiro, a caminhada acabou.
- O `for...of` e o `[...lista]` usam esse protocolo.
- Uma função escrita como `function*` é um gerador. Ela devolve um iterador, e o `yield` entrega um valor e pausa.
- Nada roda até o `next()` ser chamado, então um gerador pode descrever uma sequência sem fim.
- Os auxiliares de iterador, como `take`, `filter` e `toArray`, funcionam em qualquer iterador, e o `take` encerra a caminhada.
- Um gerador se esgota quando termina. Um segundo `for...of` não recebe nada.
- Veja a MDN, "Iteration protocols" e "function*".
```

```notes
2 = "Os arrays são iteráveis por causa desse método."
3 = "`done: true` é como a caminhada termina."
5 = "Um gerador pausa em cada `yield`."
6 = "Nada roda até o `next()` ser chamado."
7 = "O `take` é o que torna seguro usar um gerador sem fim."
8 = "Crie um gerador novo para cada passada."
```

## protocolo.js

```javascript
const iter = [10, 20][Symbol.iterator]();
console.log(iter.next());
console.log(iter.next());
console.log(iter.next());
const contagem = {
  de: 3,
  [Symbol.iterator]() {
    let n = this.de;
    return {
      next: () => (n > 0 ? { value: n--, done: false } : { value: undefined, done: true }),
    };
  },
};
console.log([...contagem]);
for (const n of contagem) console.log(n);
```

```output
{ value: 10, done: false }
{ value: 20, done: false }
{ value: undefined, done: true }
[ 3, 2, 1 ]
3
2
1
```

```notes
1 = "Um array nos dá o iterador dele na mão."
4 = "O terceiro `next()` diz `done: true`."
7 = "Isso faz de `contagem` um iterável."
10 = "O `next` devolve o próximo número, ou a marca de fim."
14 = "`[...contagem]` chama o método da linha 7, e o `for...of` logo abaixo também."
```

## gerador.js

```javascript
function* ids() {
  let n = 1;
  while (true) {
    yield n++;
  }
}
const tresPrimeiros = ids().take(3).toArray();
console.log(tresPrimeiros);
const pares = ids().filter((n) => n % 2 === 0).take(3).toArray();
console.log(pares);
const g = ids();
console.log(g.next().value, g.next().value);
console.log(g.next().value);
```

```output
[ 1, 2, 3 ]
[ 2, 4, 6 ]
1 2
3
```

```notes
1 = "O `*` faz disto um gerador."
3 = "Um laço sem fim não tem problema: ele só roda quando pedido."
4 = "O `yield` entrega `n` e pausa aqui."
7 = "`take(3)` para depois de três valores, e `toArray()` os junta."
9 = "O `filter` também é preguiçoso, então só se criam os números necessários."
12 = "Cada `next()` retoma a pausa onde ela parou."
```

## incidente_relatorio.log

{{quiz:c4-incident-1}}

# Extra: Array.from, buracos e at

- `Array.from` monta um array a partir de qualquer iterável, ou de um tamanho.
- Um array esparso tem espaços vazios, e o `map` os pula.
- `at(-1)` lê a partir do fim.

## ideia.md

```md
# Array.from, buracos e at
- `Array.from(origem)` faz um array de qualquer iterável, como uma string. `Array.from({ length: n }, fn)` faz `n` itens com `fn`.
- `new Array(2).fill(valor)` põe exatamente o mesmo valor em cada posição. Para um objeto, é um único objeto compartilhado.
- `Array.from({ length: n }, () => ({ ... }))` cria um objeto novo para cada posição.
- Um buraco é uma posição que falta, como em `[1, , 3]`. `map` e `forEach` pulam os buracos, e eles continuam buracos.
- `at(-1)` é o último item, `at(-2)` o anterior. Um índice que não existe dá `undefined`.
- Veja a MDN, "Array".
```

```notes
2 = "`from` é o jeito de transformar uma string ou um set num array."
3 = "`fill` copia uma referência, não o objeto."
5 = "Um buraco não é o mesmo que `undefined`."
6 = "Um índice negativo conta a partir do fim."
```

## extras.js

```javascript
console.log(Array.from("lume"));
console.log(Array.from({ length: 3 }, (_, i) => i * 2));
const igual = new Array(2).fill({ vida: 5 });
console.log(igual[0] === igual[1]);
const proprio = Array.from({ length: 2 }, () => ({ vida: 5 }));
console.log(proprio[0] === proprio[1]);
const fila = [1, 2, 3];
console.log(fila.at(-1), fila[fila.length - 1], fila.at(5));
```

```output
[ 'l', 'u', 'm', 'e' ]
[ 0, 2, 4 ]
true
false
3 3 undefined
```

```notes
1 = "Uma string vira um array dos seus caracteres."
2 = "A função recebe o índice, então dá para calcular cada item."
3 = "As duas posições guardam o mesmo objeto."
5 = "A função roda para cada posição, então cada objeto é novo."
8 = "`at(-1)` é um `fila[fila.length - 1]` mais curto."
```

## buracos.js

```javascript
const vao = [1, , 3];
console.log(vao.length, 1 in vao);
console.log(vao.map((x) => x * 2));
const vazio = new Array(3);
console.log(vazio.map(() => 0));
console.log(Array.from(vazio, () => 0));
console.log(new Array(3).fill(0));
```

```output
3 false
[ 2, <1 empty item>, 6 ]
[ <3 empty items> ]
[ 0, 0, 0 ]
[ 0, 0, 0 ]
```

```notes
1 = "A posição do meio nunca foi definida."
2 = "`1 in vao` é falso: o buraco não tem entrada."
3 = "O `map` pula o buraco, e o resultado o mantém."
5 = "Um array só de buracos: o `map` não faz nada."
6 = "O `Array.from` visita toda posição, até um buraco."
```
