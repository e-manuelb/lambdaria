+++
title = "Maps, Sets e objetos"
npc = "Mestra Tamires Torre"
hello = [
  "Bem-vindo aos escaninhos. Cada encomenda aqui tem um vão, e cada vão tem uma etiqueta que precisa bater exatamente.",
  "Hoje você aprende quando a etiqueta é texto simples e quando é a própria encomenda, quem fica primeiro na fila e que prateleira montar.",
]
after = "Bem separado. Use um `Map` para chaves que vêm de fora, chaveie um cache por algo estável e pergunte a um `Set` quando a dúvida é \"está aí?\"."

[techniques.map-for-untrusted-keys]
name = "Um `Map` para chaves que vêm de fora"
desc = "Um objeto já nasce com nomes herdados como `toString` e `__proto__`, e transforma toda chave em texto. Use um `Map` (ou `Object.create(null)`) quando as chaves vêm de usuários, arquivos ou da rede."

[techniques.key-by-a-stable-value]
name = "Chaveie por um valor estável, não por um objeto novo"
desc = "Um `Map` ou `Set` compara objetos por identidade, então um literal novo nunca bate. Chaveie o cache por um id ou por um texto montado dos campos, ou guarde o próprio objeto que você armazenou."

[techniques.set-for-membership-and-dedupe]
name = "Um `Set` para \"está aí?\" e para duplicatas"
desc = "`has` num `Set` responde sem percorrer a lista, e `[...new Set(lista)]` tira repetidos na ordem em que apareceram. Monte o `Set` uma vez e pergunte várias vezes."
+++

# Map ou objeto simples

- Um objeto simples serve a um registro de nomes conhecidos; um `Map` serve a um dicionário montado de dados.
- Um objeto vira texto toda chave e já nasce com nomes herdados.
- Um `Map` guarda as chaves como são e nasce vazio.

## ideia.md

```md
# Map ou objeto simples
- Um objeto simples serve a um registro com nomes que você escreveu, como `{ nome, vida }`. Um `Map` serve a um dicionário cujas chaves vêm de dados.
- Chaves de objeto são texto ou símbolos. `obj[1]` e `obj["1"]` são uma só chave. Um `Map` separa `1` de `"1"` e aceita qualquer valor, até um objeto, como chave.
- Um objeto simples já nasce com nomes herdados como `toString`, `constructor` e `__proto__`. Ler `obj["toString"]` acha uma função que você nunca definiu.
- Um `Map` nasce vazio. `get` dá `undefined` para chave ausente, `has` diz se a chave existe e `size` conta quantas há.
- Num objeto, conte com `Object.keys(obj).length` e teste as chaves próprias com `Object.hasOwn(obj, chave)`, não com `in`.
- Chaves que vêm de usuários, arquivos ou da rede pertencem a um `Map`. `Object.create(null)` é a outra saída: um objeto sem nomes herdados.
- Veja a MDN, "Map".
```

```notes
3 = "Número e texto colidem num objeto."
4 = "Nomes herdados aparecem sem ninguém definir."
5 = "Um `Map` novo só sabe o que você põe."
7 = "Chaves de fora: `Map`."
```

## dicionario.ts

```typescript
const simples: Record<string, number> = {};
simples["maca"] = 3;
console.log(simples["maca"], simples["toString"]);
console.log("constructor" in simples, Object.keys(simples).length);
const seguro = new Map<string, number>();
seguro.set("maca", 3);
console.log(seguro.get("toString"), seguro.has("constructor"), seguro.size);
```

```output
3 [Function: toString]
true 1
undefined false 1
```

```notes
1 = "Só tipos: apagados, então o Node roda JavaScript puro."
3 = "`toString` nunca foi definido, mas volta uma função."
4 = "`in` vê nomes herdados, `Object.keys` só os próprios."
7 = "O `Map` só conhece a única chave que você pôs."
```

## chaves.ts

```typescript
const comoObjeto: Record<PropertyKey, string> = {};
comoObjeto[1] = "numero";
comoObjeto["1"] = "texto";
console.log(Object.keys(comoObjeto), comoObjeto[1]);
const comoMapa = new Map<number | string, string>();
comoMapa.set(1, "numero");
comoMapa.set("1", "texto");
console.log(comoMapa.size, comoMapa.get(1));
const ponto = { x: 1, y: 2 };
console.log(String(ponto));
```

```output
[ '1' ] texto
2 numero
[object Object]
```

```notes
2 = "Uma chave numérica vira o texto `\"1\"`."
3 = "A mesma chave de novo: o valor é sobrescrito."
6 = "O `Map` separa número de texto."
10 = "Um objeto como chave de objeto vira este texto, então todos colidiriam."
```

## armadilha_proto.ts

{{quiz:c1-trap-1}}

# Igualdade de chaves

- `Map` e `Set` comparam chaves por SameValueZero: `NaN` é igual a `NaN`.
- Uma chave-objeto só casa consigo mesma, nunca com outro objeto de mesmos campos.
- Um literal novo é um objeto novo a cada vez.

## ideia.md

```md
# Igualdade de chaves
- `Map` e `Set` comparam chaves com SameValueZero: como `===`, exceto que `NaN` é igual a `NaN`. `0` e `-0` são uma só chave.
- `includes` num array usa a mesma regra, enquanto `indexOf` usa `===` e nunca acha `NaN`.
- Números e strings comparam por valor. Um objeto compara por identidade: dois objetos com os mesmos campos são duas chaves diferentes.
- Um literal como `{ x: 1 }` cria um objeto novo a cada execução, então `get({ x: 1 })` nunca acha o que `set({ x: 1 }, ...)` guardou.
- Guarde o objeto que você armazenou e devolva-o, ou monte a chave a partir de um primitivo: um id, ou um texto como `"1,2"`.
- Um cache chaveado por objetos recém-criados nunca acerta, e só cresce.
- Veja a MDN, "Keyed collections".
```

```notes
2 = "Uma regra para `Map`, `Set` e `includes`."
4 = "Identidade, não conteúdo."
5 = "Um objeto novo a cada execução."
6 = "Escolha uma chave que continue igual."
```

## igualdade.ts

```typescript
const nan = Number("oops");
const vistos = new Set<number>([nan, 0]);
console.log(vistos.has(nan), vistos.has(-0), nan === nan);
console.log([nan].includes(nan), [nan].indexOf(nan));
const codigos = new Map<number, string>();
codigos.set(-0, "zero");
console.log(codigos.get(0), Object.is(-0, 0), [...codigos.keys()]);
```

```output
true true false
true -1
zero false [ 0 ]
```

```notes
1 = "`Number(\"oops\")` é `NaN`."
3 = "O `Set` acha `NaN`; o `===` simples nunca acha."
4 = "`includes` concorda com o `Set`; `indexOf` não acha."
6 = "`-0` é guardado como `0`."
```

## identidade.ts

```typescript
type Pos = { x: number; y: number };
const celulas = new Map<Pos, string>();
celulas.set({ x: 1, y: 2 }, "portao");
console.log(celulas.get({ x: 1, y: 2 }), celulas.size);
const portao: Pos = { x: 1, y: 2 };
celulas.set(portao, "porta");
console.log(celulas.get(portao), celulas.size);
const porTexto = new Map<string, string>();
const rotulo = (p: Pos): string => `${p.x},${p.y}`;
porTexto.set(rotulo(portao), "porta");
console.log(porTexto.get(rotulo({ x: 1, y: 2 })));
```

```output
undefined 1
porta 2
porta
```

```notes
3 = "Este literal é um objeto, usado uma vez."
4 = "Um segundo literal é outro objeto: nada casa."
7 = "O próprio objeto que guardamos: achado."
9 = "Uma chave montada dos campos."
11 = "Outro objeto, mas o mesmo texto: achado."
```

## incidente_cache.log

{{quiz:c2-incident-1}}

# Ordem

- Um `Map` e um `Set` iteram na ordem de inserção.
- Um objeto simples lista primeiro as chaves tipo inteiro, em ordem numérica.
- Definir uma chave que já existe mantém o lugar dela.

## ideia.md

```md
# Ordem
- Um `Map` e um `Set` iteram na ordem de inserção, e essa ordem é garantida.
- Definir uma chave que existe mantém o lugar. Apagá-la e pô-la de novo a leva para o fim.
- Um objeto simples ordena as chaves de outro jeito: primeiro as chaves tipo inteiro (como `"2"` e `"10"`), em ordem numérica crescente, depois as outras chaves de texto na ordem de inserção, depois os símbolos.
- `"-1"`, `"01"` e `"1.5"` não são tipo inteiro, então ficam na ordem de inserção.
- `Object.keys`, `Object.entries`, `for...in` e `JSON.stringify` seguem essa ordem.
- Um `Map` também guarda chaves numéricas na ordem de inserção, então use um quando a ordem de chegada importa, como num ranking.
- No Rust do Lambdaria, `crates/shared/src/progress.rs` guarda capítulos num `BTreeMap` e chefes num `BTreeSet`, que iteram na ordem das chaves. Um `Map` do JavaScript itera na ordem de inserção.
- Veja a MDN, "Keyed collections" e "Object.keys()".
```

```notes
2 = "Atualizar não é mover."
4 = "Só números inteiros sem zero à esquerda furam a fila."
6 = "Um `Map` guarda a ordem de chegada, até com números."
8 = "Uma coleção ordenada no Rust, uma por ordem de chegada aqui."
```

## ordem.ts

```typescript
const estoque = new Map<string, number>([["b", 1], ["a", 2], ["c", 3]]);
estoque.set("b", 9);
estoque.delete("a");
estoque.set("a", 4);
console.log([...estoque.keys()]);
const marcas = new Set(["x", "y"]);
marcas.add("x");
marcas.add("z");
console.log([...marcas]);
```

```output
[ 'b', 'c', 'a' ]
[ 'x', 'y', 'z' ]
```

```notes
2 = "`b` é atualizado no lugar."
4 = "`a` foi removido, então volta por último."
8 = "Adicionar um repetido não muda nada."
```

## inteiras.ts

```typescript
const estante: Record<string, string> = { b: "x", 10: "y", a: "z", 2: "w" };
console.log(Object.keys(estante));
const estranho: Record<string, string> = { b: "x", "-1": "m", "01": "n", "7": "q" };
console.log(JSON.stringify(estranho));
const postos = new Map<number, string>([[10, "x"], [2, "y"]]);
console.log([...postos.keys()]);
```

```output
[ '2', '10', 'b', 'a' ]
{"7":"q","b":"x","-1":"m","01":"n"}
[ 10, 2 ]
```

```notes
1 = "Escrito como `b, 10, a, 2`."
2 = "Os números `2` e `10` vêm primeiro, crescentes."
4 = "Só o `7` fura a fila; `-1` e `01` não."
6 = "O `Map` mantém o `10` antes do `2`."
```

## incidente_ordem.log

{{quiz:c3-incident-1}}

# Sets, agrupamento e entradas

- `Set` tira repetidos e tem `union`, `intersection` e `difference`.
- `Object.groupBy` e `Map.groupBy` reúnem itens por uma chave.
- `Record<K, V>` tipa um dicionário no TypeScript.

## ideia.md

```md
# Sets, agrupamento e entradas
- `new Set(lista)` tira repetidos e mantém a ordem em que apareceram. `[...new Set(lista)]` é o dedupe usual.
- `union`, `intersection`, `difference` e `isSubsetOf` pedem Node 22 ou mais novo. Cada um devolve um set novo.
- `Object.groupBy(lista, fn)` reúne itens pela chave que `fn` devolve num objeto sem protótipo. `Map.groupBy` faz isso num `Map`, com qualquer tipo de chave.
- `Object.entries(obj)` dá pares `[chave, valor]`; `Object.fromEntries(pares)` monta o objeto de volta, e com chave repetida o último par vence.
- No TypeScript, `Record<K, V>` tem uma propriedade por chave de `K`. Com uma união de nomes exige todos e recusa os outros; com `string` é um dicionário aberto.
- Chave ausente num `Record<string, V>` tem o tipo `V`, mas é `undefined` na execução.
- Veja a MDN, "Set" e "Object.groupBy()", e o TypeScript Handbook, "Utility Types".
```

```notes
3 = "Operações de set criam um set novo."
5 = "Pares entram, objeto sai; o último repetido vence."
6 = "Nomes numa união: todos são obrigatórios."
7 = "O tipo é mais otimista que a execução."
```

## conjuntos.ts

```typescript
const minha = new Set(["corda", "lampiao", "mapa"]);
const sua = new Set(["lampiao", "chave"]);
console.log(minha.union(sua));
console.log(minha.intersection(sua));
console.log(minha.difference(sua));
console.log(minha.isSubsetOf(sua), new Set(["lampiao"]).isSubsetOf(minha));
console.log([...new Set([3, 1, 3, 2, 1])]);
```

```output
Set(4) { 'corda', 'lampiao', 'mapa', 'chave' }
Set(1) { 'lampiao' }
Set(2) { 'corda', 'mapa' }
false true
[ 3, 1, 2 ]
```

```notes
3 = "Tudo o que está em qualquer um dos sets."
4 = "Só o que os dois têm."
5 = "Está em `minha`, mas não em `sua`."
7 = "Dedupe: os repetidos saem, a ordem de chegada fica."
```

## agrupar.ts

```typescript
type Item = { nome: string; tipo: string };
const itens: Item[] = [
  { nome: "corda", tipo: "ferramenta" },
  { nome: "maca", tipo: "comida" },
  { nome: "lampiao", tipo: "ferramenta" },
];
const porTipo = Object.groupBy(itens, (item) => item.tipo);
console.log(Object.keys(porTipo), porTipo.ferramenta?.length, Object.getPrototypeOf(porTipo));
const contagens = Map.groupBy(itens, (item) => item.tipo);
console.log(contagens.get("ferramenta")?.length, contagens.size);
const pares = Object.entries({ a: 1, b: 2 });
console.log(pares, Object.fromEntries(pares.map(([k, v]) => [k, v * 10])));
console.log(Object.fromEntries([["x", 1], ["x", 2]]));
```

```output
[ 'ferramenta', 'comida' ] 2 null
2 2
[ [ 'a', 1 ], [ 'b', 2 ] ] { a: 10, b: 20 }
{ x: 2 }
```

```notes
7 = "Um objeto sem protótipo, chaveado pelo tipo."
8 = "Sem nomes herdados, então `toString` não é um grupo."
9 = "O mesmo agrupamento num `Map`."
12 = "Pares de volta num objeto."
13 = "A mesma chave duas vezes: a última vence."
```

## registro.ts

```typescript
type Espaco = "cabeca" | "mao";
const equipo: Record<Espaco, string> = { cabeca: "gorro" };
const aberto: Record<string, number> = {};
aberto["qualquer"] = 1;
const nenhum: Record<Espaco, string> = { cabeca: "gorro", mao: "luva", pe: "bota" };
```

```output
registro.ts(2,7): error TS2741: Property 'mao' is missing in type '{ cabeca: string; }' but required in type 'Record<Espaco, string>'.
registro.ts(5,72): error TS2353: Object literal may only specify known properties, and 'pe' does not exist in type 'Record<Espaco, string>'.
```

```notes
1 = "Só tipos: o arquivo inteiro é apagado."
2 = "Uma chave em união torna cada espaço obrigatório."
4 = "Chaves `string`: qualquer nome entra."
5 = "Um nome a mais também é recusado."
```

## armadilha_agrupar.ts

{{quiz:c4-trap-1}}

## incidente_entradas.log

{{quiz:c4-incident-1}}

# Extra: WeakSet e escolha

- Um `WeakSet` marca objetos sem mantê-los vivos.
- Escolha a coleção pela pergunta que você faz.
- Monte um `Set` ou `Map` uma vez em vez de buscar na lista várias vezes.

## ideia.md

```md
# Extra: WeakSet e escolha
- Um `WeakSet` guarda objetos de forma fraca, como as chaves de um `WeakMap`: nunca mantém um vivo, não tem `size` e não dá para percorrer. Só tem `add`, `has` e `delete`.
- Use-o para marcar objetos que você já viu (visitado, já processado) sem mantê-los na memória.
- Escolha pela pergunta. Um registro de campos conhecidos: um objeto. Um dicionário de chaves variáveis ou de fora: um `Map`. Valores únicos, ou "está aí?": um `Set`. Marcas em objetos que podem sumir: um `WeakSet` ou `WeakMap`.
- `includes` e `find` num array olham item por item. Para muitas consultas, monte um `Set` ou um `Map` uma vez e pergunte a ele.
- Fique com o array quando você mais percorre, ordena ou lê por posição.
- Veja a MDN, "WeakSet".
```

```notes
2 = "Sem `size`: o coletor decide quando as marcas somem."
3 = "Quatro formas, quatro perguntas."
5 = "Uma montagem, muitas perguntas rápidas."
```

## vigia.ts

```typescript
type Sala = { nome: string };
const visitadas = new WeakSet<Sala>();
const salao: Sala = { nome: "salao" };
visitadas.add(salao);
console.log(visitadas.has(salao), visitadas.has({ nome: "salao" }));
console.log("size" in visitadas, "add" in visitadas);
```

```output
true false
false true
```

```notes
5 = "Um literal parecido é outro objeto: `false`."
6 = "Não há `size` para ler."
```

## escolha.ts

```typescript
const ids = Array.from({ length: 5 }, (_, i) => i * 2);
const comoSet = new Set(ids);
console.log(ids.includes(6), comoSet.has(6));
type Usuario = { id: number; nome: string };
const usuarios: Usuario[] = [{ id: 1, nome: "Ada" }, { id: 2, nome: "Bo" }];
const porId = new Map(usuarios.map((u): [number, Usuario] => [u.id, u]));
console.log(usuarios.find((u) => u.id === 2)?.nome, porId.get(2)?.nome);
```

```output
true true
Bo Bo
```

```notes
2 = "Montado uma vez."
6 = "Pares entram, um `Map` chaveado por id sai."
7 = "Mesma resposta: o `find` percorre, o `get` pula."
```

## incidente_busca.log

{{quiz:c5-incident-1}}
