+++
title = "Valores, referências e memória"
npc = "Mestra Odete Cabide"
hello = [
  "Me entregue o casaco e pegue uma ficha. A ficha não é o casaco, e todo o truque desta sala está aí.",
  "Hoje você aprende o que um nome guarda de verdade, como fazer uma cópia que é só sua e quando a memória volta.",
]
after = "Bem guardado. Copie antes de mudar o que outros seguram, faça cópia profunda com `structuredClone` e tranque em tempo de execução, além dos tipos."

[techniques.copy-shared-before-editing]
name = "Copiar antes de mudar o que outros seguram"
desc = "Um objeto que você recebeu pode estar nas mãos de outro código. Faça uma cópia com spread ou `Array.from`, mude a cópia e devolva-a, ou deixe claro no nome que a função altera o argumento."

[techniques.deep-copy-with-structured-clone]
name = "Cópia profunda com `structuredClone`"
desc = "O spread copia um nível, então os objetos de dentro continuam compartilhados. Use `structuredClone(valor)` quando precisar de uma cópia totalmente separada, e lembre que ele falha com funções e perde os métodos de classe."

[techniques.freeze-at-runtime-readonly-at-compile-time]
name = "`Object.freeze` na execução, `readonly` nos tipos"
desc = "`readonly` só orienta o verificador e é apagado. `Object.freeze` recusa escritas enquanto o programa roda, mas só um nível. Use os dois quando um valor não pode mudar."
+++

# Cópias e objetos compartilhados

- Um número, uma string ou um booleano é copiado quando você atribui.
- Um objeto ou um array não: o nome guarda uma referência, e o `=` copia só a referência.
- `===` entre dois objetos pergunta "é o mesmo objeto?", não "o conteúdo é igual?".

## ideia.md

```md
# Cópias e objetos compartilhados
- Um primitivo (número, string, booleano, `undefined`, `null`) é copiado quando você atribui.
- Um objeto ou array não é copiado: o nome guarda uma referência, e o `=` copia só ela.
- Então `const b = a` dá dois nomes para um objeto, e uma mudança por um aparece no outro.
- `===` entre objetos pergunta "é o mesmo objeto?", não "o conteúdo é o mesmo?".
- `const` impede reatribuir o nome, não mudar o objeto para o qual ele aponta.
- Uma variável no topo de um módulo existe uma só vez no programa inteiro, então toda requisição a compartilha.
- No Rust do Lambdaria, `content/rust/ownership/01-rust-ownership-moves`, um move entrega o valor, então dois nomes vivos não dividem uma `String`.
- Veja a MDN, "Working with objects".
```

```notes
2 = "Um número copiado é só seu."
3 = "Só a referência viaja."
5 = "A identidade decide, não o conteúdo."
6 = "Um objeto `const` ainda pode mudar por dentro."
```

## compartilha.ts

```typescript
type Heroi = { nome: string; vida: number };
let vida1: number = 10;
let vida2: number = vida1;
vida2 += 5;
console.log(vida1, vida2);
const a: Heroi = { nome: "Ada", vida: 10 };
const b: Heroi = a;
b.vida += 5;
console.log(a.vida, b.vida, a === b);
const c: Heroi = { nome: "Ada", vida: 15 };
console.log(a === c);
```

```output
10 15
15 15 true
false
```

```notes
1 = "Só tipos: apagados, então o Node roda JavaScript puro."
3 = "Um número é copiado."
8 = "Um objeto, dois nomes: os dois mudam."
9 = "`true`: o mesmo objeto."
11 = "Conteúdo igual, outro objeto."
```

## sacola.ts

```typescript
const sacola: string[] = ["corda"];
const mesma: string[] = sacola;
mesma.push("lampiao");
console.log(sacola);
const outra: string[] = ["corda", "lampiao"];
console.log(sacola === outra);
const palavra: string = "ab";
console.log(palavra, palavra.toUpperCase());
```

```output
[ 'corda', 'lampiao' ]
false
ab AB
```

```notes
2 = "O `const` fixa o nome, não o array."
3 = "O `push` altera o único array compartilhado."
6 = "Mesmos itens, dois arrays."
8 = "Um método de string devolve uma string nova."
```

## incidente_modulo.log

{{quiz:c1-incident-1}}

# Cópias rasas e profundas

- Spread, `Object.assign` e `Array.from` copiam só um nível.
- Os objetos de dentro continuam compartilhados entre o original e a cópia.
- `structuredClone` copia todos os níveis, mas não funções nem métodos.

## ideia.md

```md
# Cópias rasas e profundas
- Uma cópia rasa é um objeto ou array externo novo, cujos objetos de dentro ainda são os originais.
- Spread (`{ ...obj }`, `[...lista]`), `Object.assign({}, obj)` e `Array.from(lista)` são todos rasos.
- Mudar um campo de primeiro nível fica só na cópia. Mudar um objeto de dentro aparece nos dois.
- `structuredClone(valor)` é uma cópia profunda: todo objeto de dentro é copiado, e ciclos são mantidos.
- Ele copia `Date`, `Map` e `Set` direito, o que `JSON.stringify` e `JSON.parse` não fazem.
- Ele não copia uma função: isso lança um `DataCloneError`. Uma instância de classe volta como objeto simples, sem o protótipo e os métodos.
- Uma cópia profunda custa tempo e memória, então copie só o que vai mudar.
- Veja a MDN, "structuredClone() global function".
```

```notes
3 = "Três ferramentas rasas, uma regra."
4 = "O primeiro nível é novo, o segundo é compartilhado."
7 = "O tipo pode dizer `Lampiao`, mas o valor é um objeto simples."
```

## rasa.ts

```typescript
type Caixa = { id: number; itens: string[] };
const original: Caixa = { id: 1, itens: ["corda"] };
const copia: Caixa = { ...original };
copia.id = 2;
copia.itens.push("lampiao");
console.log(original.id, original.itens);
const viaAtribuir: Caixa = Object.assign({}, original);
const linhas: string[][] = [["a"], ["b"]];
const copiaLinhas: string[][] = Array.from(linhas);
console.log(viaAtribuir.itens === original.itens, copiaLinhas[0] === linhas[0]);
```

```output
1 [ 'corda', 'lampiao' ]
true true
```

```notes
3 = "Um objeto novo, mas `itens` é o mesmo array."
4 = "Um campo de primeiro nível: só a cópia muda."
5 = "Um array de dentro: o original também vê."
10 = "As duas cópias ainda dividem arrays de dentro."
```

## profunda.ts

```typescript
type Jogo = { heroi: string; quando: Date; marcas: Set<string>; sacola: string[] };
const jogo: Jogo = { heroi: "Ada", quando: new Date(0), marcas: new Set(["a"]), sacola: ["corda"] };
const funda: Jogo = structuredClone(jogo);
funda.sacola.push("lampiao");
console.log(jogo.sacola, funda.sacola);
console.log(funda.quando instanceof Date, funda.marcas.has("a"), funda.quando === jogo.quando);
class Lampiao {
  acesa = true;
  brilhar(): string {
    return "forte";
  }
}
const lampiao: Lampiao = structuredClone(new Lampiao());
console.log(lampiao instanceof Lampiao, lampiao.acesa);
try {
  structuredClone({ rodar() {} });
} catch (erro) {
  console.log(erro instanceof Error ? erro.name : "outro");
}
```

```output
[ 'corda' ] [ 'corda', 'lampiao' ]
true true false
false true
DataCloneError
```

```notes
3 = "Todos os níveis são copiados."
6 = "`Date` e `Set` sobrevivem, e a data é nova."
13 = "O verificador confia em `Lampiao`, mas é um objeto simples."
14 = "`instanceof` mostra que o protótipo se foi."
16 = "Uma função não pode ser clonada."
```

## incidente_rasa.log

{{quiz:c2-incident-1}}

# Congelar e readonly

- `Object.freeze` recusa escritas enquanto o programa roda, um nível só.
- `readonly` e `as const` são conferidos pelo compilador e depois apagados.
- Um nome `readonly` ainda vê mudanças feitas por um nome mutável.

## ideia.md

```md
# Congelar e readonly
- `Object.freeze(obj)` tranca `obj` na execução: adicionar, remover ou mudar uma propriedade falha. Num módulo a falha é um `TypeError`.
- Congelar é raso. Um objeto ou array dentro de um objeto congelado ainda pode mudar.
- `readonly` numa propriedade, `readonly T[]` (também escrito `ReadonlyArray<T>`) e `as const` existem só para o compilador. São apagados, então nada impede uma escrita na execução.
- `readonly` é uma visão, não uma cópia: o código que segura o array mutável ainda pode mudar o que o nome somente leitura enxerga.
- Um tipo com campos `readonly` é aceito onde se espera um tipo sem eles, então o verificador não pega toda escrita.
- `as const` deixa um literal somente leitura até o fundo e guarda seus tipos literais exatos.
- Use os dois: `readonly` para ajudar o verificador, `Object.freeze` para recusar mudanças na execução.
- Veja a MDN, "Object.freeze()", e o Handbook do TypeScript, "Object Types" (readonly).
```

```notes
3 = "Um objeto congelado ainda pode guardar um array vivo."
4 = "Apagado: na execução não existe `readonly`."
5 = "Uma visão só mostra o array, não o protege."
6 = "O compilador deixa isto passar, e por isso a trava em tempo de execução importa."
```

## congela.ts

```typescript
type Config = { modo: string };
const opcoes = Object.freeze({ modo: "rapido", marcas: ["a"] });
opcoes.marcas.push("b");
console.log(opcoes.marcas, Object.isFrozen(opcoes), Object.isFrozen(opcoes.marcas));
function definirModo(config: Config, modo: string): void {
  config.modo = modo;
}
definirModo(opcoes, "lento");
```

```output
[ 'a', 'b' ] true false
congela.ts:6
  config.modo = modo;
              ^

TypeError: Cannot assign to read only property 'modo' of object '#<Object>'
    at definirModo (congela.ts:6:15)
    at congela.ts:8:1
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
3 = "Permitido: o congelamento para em `opcoes`, não no array dela."
4 = "O objeto de fora está congelado, o array de dentro não."
6 = "Para o verificador `config` é gravável, então não há erro de tipo."
8 = "A chamada passa na checagem de tipos, e a trava de execução recusa a escrita."
```

## somente_leitura.ts

```typescript
type Ponto = { readonly x: number; y: number };
const p: Ponto = { x: 1, y: 2 };
p.y = 3;
p.x = 4;
const xs: readonly number[] = [1, 2];
xs.push(3);
const dirs = ["n", "s"] as const;
dirs[0] = "l";
```

```output
somente_leitura.ts(4,3): error TS2540: Cannot assign to 'x' because it is a read-only property.
somente_leitura.ts(6,4): error TS2339: Property 'push' does not exist on type 'readonly number[]'.
somente_leitura.ts(8,6): error TS2540: Cannot assign to '0' because it is a read-only property.
```

```notes
3 = "Um campo normal: permitido."
4 = "Um campo `readonly`: recusado em tempo de compilação."
6 = "Um array somente leitura não tem `push` no seu tipo."
8 = "O `as const` deixou os elementos somente leitura."
```

## armadilha_congela.ts

{{quiz:c3-trap-1}}

# Alcançabilidade e WeakMap

- A memória é liberada para valores que nada mais consegue alcançar.
- Um `Map` mantém suas chaves vivas, então um cache indexado por objetos cresce.
- Um `WeakMap` deixa os objetos-chave irem embora, e não tem `size`.

## ideia.md

```md
# Alcançabilidade e WeakMap
- O JavaScript libera memória por você. O coletor de lixo mantém todo valor que você ainda alcança a partir de uma função em execução, de uma variável de módulo ou do objeto global, e pode liberar o resto.
- Um valor é alcançável se uma cadeia de referências leva até ele. Pôr um nome em `null` não libera nada enquanto sobrar outra referência.
- Um `Map` guarda chaves e valores com força: enquanto o `Map` vive, seus objetos-chave continuam alcançáveis.
- Um `WeakMap` guarda as chaves de forma fraca. Quando nada mais alcança o objeto-chave, a entrada também pode ir.
- Um `WeakMap` só aceita objetos (e símbolos não registrados) como chave. Ele não tem `size` e não dá para percorrê-lo, porque o coletor decide quando as entradas somem.
- Use um `WeakMap` para dados que pertencem a um objeto e devem viver tanto quanto ele: contadores, caches, anotações.
- Nunca escreva código que dependa de quando o coletor roda.
- Veja a MDN, "Memory management" e "WeakMap".
```

```notes
3 = "Alcançável: algum nome vivo chega lá."
4 = "Enquanto o `Map` vive, suas chaves também."
5 = "As entradas seguem a vida da chave."
6 = "Sem `size`: a resposta mudaria sob seus pés."
```

## alcancavel.ts

```typescript
let sessao: { id: number } | null = { id: 7 };
const forte = new Map<object, string>();
forte.set(sessao, "token");
sessao = null;
console.log(sessao, forte.size);
for (const [chave, valor] of forte) {
  console.log(chave, valor);
}
```

```output
null 1
{ id: 7 } token
```

```notes
1 = "O `| null` é só tipo. O `let` e o objeto são de execução."
4 = "O nome foi limpo, mas o `Map` segura o objeto."
6 = "A chave ainda está lá: o objeto é alcançável."
```

## fraco.ts

```typescript
type Jogador = { nome: string };
const visitas = new WeakMap<Jogador, number>();
const ada: Jogador = { nome: "Ada" };
visitas.set(ada, 1);
visitas.set(ada, (visitas.get(ada) ?? 0) + 1);
console.log(visitas.get(ada), visitas.has({ nome: "Ada" }));
console.log("size" in visitas, typeof visitas.get);
```

```output
2 false
false function
```

```notes
5 = "A entrada pertence ao objeto `ada`, não ao texto dentro dele."
6 = "Um literal novo é outra chave, então `has` diz `false`."
7 = "Não há `size`: esse é o preço das chaves fracas."
```

## incidente_memoria.log

{{quiz:c4-incident-1}}

# Extra: argumentos são passados por compartilhamento

- Uma chamada copia a referência para o parâmetro, não o objeto.
- Mudar o objeto pelo parâmetro aparece para quem chamou.
- Reatribuir o parâmetro não muda nada lá fora.

## ideia.md

```md
# Extra: argumentos são passados por compartilhamento
- Uma chamada copia a referência do argumento para o parâmetro. O parâmetro e o nome de quem chamou passam a apontar para um só objeto. Isso se chama passagem por compartilhamento.
- Mudar o objeto pelo parâmetro (`pedido.itens.push(...)`) o muda para quem chamou.
- Reatribuir o parâmetro (`pedido = ...`) só reaponta o nome local. O nome de quem chamou fica como estava.
- Um argumento número ou string é uma cópia, então uma função nunca muda o número de quem chamou.
- Um valor padrão como `opc = { tentativas: 3 }` é montado de novo a cada chamada. Um padrão que aponta para um objeto definido fora é o mesmo objeto sempre.
- Prefira uma função que devolve um valor novo a uma que edita o argumento. Se ela precisa editar, diga isso no nome.
- Veja a MDN, "Functions".
```

```notes
3 = "O objeto é compartilhado."
4 = "Um nome novo para o objeto, nada mais."
5 = "Primitivos entram como cópia, então isto é seguro."
6 = "Onde o objeto padrão é criado decide quem o compartilha."
```

## argumentos.ts

```typescript
type Pedido = { itens: string[] };
function darGorjeta(pedido: Pedido): void {
  pedido.itens.push("gorjeta");
}
function zerar(pedido: Pedido): void {
  pedido = { itens: [] };
}
function somar(n: number): void {
  n += 1;
}
const pedido: Pedido = { itens: ["cha"] };
let conta = 1;
darGorjeta(pedido);
zerar(pedido);
somar(conta);
console.log(pedido.itens, conta);
```

```output
[ 'cha', 'gorjeta' ] 1
```

```notes
3 = "Edita o array de quem chamou."
6 = "Agora só o nome local aponta para um objeto novo."
9 = "Só a cópia local do número muda."
```

## padroes.ts

```typescript
type Opcoes = { tentativas: number };
function nova(opc: Opcoes = { tentativas: 3 }): number {
  opc.tentativas -= 1;
  return opc.tentativas;
}
const comum: Opcoes = { tentativas: 3 };
function velha(opc: Opcoes = comum): number {
  opc.tentativas -= 1;
  return opc.tentativas;
}
console.log(nova(), nova());
console.log(velha(), velha());
```

```output
2 2
2 1
```

```notes
2 = "O objeto padrão é criado de novo a cada chamada."
7 = "Este padrão é `comum`, um objeto para todas as chamadas."
12 = "A segunda chamada vê o que a primeira fez."
```

## armadilha_padrao.ts

{{quiz:c5-trap-1}}

## incidente_padrao.log

{{quiz:c5-incident-1}}
