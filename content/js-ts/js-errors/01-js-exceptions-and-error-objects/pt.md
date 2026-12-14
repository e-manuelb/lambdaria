+++
title = "Exceções e objetos Error"
npc = "Mestre Odilon Fonseca"
hello = [
  "Bem-vindo à torre do sino. Quando algo quebra em Lambdaria, um sino toca, e um bom sino diz quem o tocou e de que andar.",
  "Hoje você aprende o que lançar, como capturar sem perder o rastro e como guardar as coisas mesmo quando a escada desaba.",
]
after = "Bem tocado. Lance um `Error` e guarde a causa, estreite o que o `catch` entrega e libere o que você abriu."

[techniques.throw-error-objects-with-cause]
name = "Lance um `Error` e guarde a causa"
desc = "Uma string lançada não tem pilha nem nome. Lance um `Error` ou uma subclasse e, ao embrulhar uma falha, passe a original como `cause`, para o rastro não ser cortado."

[techniques.narrow-unknown-in-catch]
name = "Estreite o que o `catch` entrega"
desc = "No TypeScript estrito o valor capturado é `unknown`, porque qualquer coisa pode ser lançada. Confira com `instanceof Error` antes de ler `message` e trate os outros valores de propósito."

[techniques.release-with-using-or-finally]
name = "Libere em `finally` ou com `using`"
desc = "A limpeza que fica depois da linha arriscada é pulada quando ela lança. Ponha em `finally`, ou declare o recurso com `using` para o `Symbol.dispose` rodar quando o escopo acabar."
+++

# Lançar e a pilha

- `throw` encerra a função e entrega um valor ao `catch` mais próximo.
- Sem `catch`, o Node imprime o erro e sai com código 1.
- A pilha lista as chamadas ainda abertas, a mais nova primeiro.

## ideia.md

```md
# Lançar e a pilha
- `throw` para a função na hora e entrega um valor ao `catch` mais próximo acima. Se não existe `catch`, o Node imprime o erro e encerra o processo com código de saída 1.
- A saída começa com o arquivo e a linha que lançou, depois a mensagem, depois a pilha: uma linha `at` para cada chamada ainda aberta, a mais nova primeiro.
- A pilha é gravada quando o `Error` é criado, não onde ele é capturado.
- Dá para lançar qualquer coisa, mas uma string ou um número não tem pilha nem `name`. Lance um `Error` para o rastro vir junto.
- O que o programa imprimiu antes da falha continua impresso.
- Veja a documentação do Node.js, "Errors".
```

```notes
2 = "O topo da saída nomeia a linha que lançou."
3 = "A pilha se lê do quadro de cima para baixo."
4 = "Criado onde é lançado, então monte-o ali."
5 = "Uma string não leva rastro."
```

## explosao.ts

```typescript
function lerNivel(texto: string): number {
  const nivel = Number(texto);
  if (Number.isNaN(nivel)) {
    throw new Error(`nao e um nivel: ${texto}`);
  }
  return nivel;
}
function entrar(texto: string): void {
  console.log("entrando", lerNivel(texto));
}
entrar("3");
entrar("tres");
console.log("fim");
```

```output
entrando 3
explosao.ts:4
    throw new Error(`nao e um nivel: ${texto}`);
          ^

Error: nao e um nivel: tres
    at lerNivel (explosao.ts:4:11)
    at entrar (explosao.ts:9:27)
    at explosao.ts:12:1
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
1 = "Só tipos: o Node os apaga e roda JavaScript puro."
4 = "A linha para onde o cabeçalho da saída aponta."
12 = "A segunda chamada lança, então a linha 13 nunca roda."
```

## texto.ts

```typescript
function tentar(lancador: () => void): void {
  try {
    lancador();
  } catch (e) {
    const pilha = (e as { stack?: string }).stack;
    console.log(typeof e, pilha?.split("\n")[0]);
  }
}
tentar(() => {
  throw "disco cheio";
});
tentar(() => {
  throw new Error("disco cheio");
});
```

```output
string undefined
object Error: disco cheio
```

```notes
5 = "Só tipos: uma promessa ao verificador, nada é conferido na execução."
6 = "A primeira linha de uma pilha é o nome e a mensagem."
10 = "Uma string: nenhuma pilha."
13 = "Um `Error`: a pilha começa com o nome dele."
```

# Subclasses e causa

- `name` e `message` descrevem a falha; subclasses dão a ela um tipo.
- `instanceof` distingue as subclasses.
- `cause` leva a falha de baixo.

## ideia.md

```md
# Subclasses e causa
- `new Error(mensagem)` tem `message`, `name` e `stack`. Uma subclasse com `extends Error` deixa quem chama perguntar com `instanceof` que tipo de falha é.
- Defina `this.name` no construtor, porque o herdado diz só `Error`. A primeira linha da pilha e `String(err)` usam esse nome.
- Acrescente campos para o que o tratador precisa, como o número de um slot.
- Embrulhar uma falha: `new Error(mensagem, { cause })` guarda a original em `cause`.
- Lance um erro novo sem `cause` e a original some: mensagem, tipo e pilha.
- Deixe a mensagem do embrulho para quem lê o log, e a causa para quem depura.
- Veja a MDN, "Error" e "Error: cause".
```

```notes
2 = "O nome padrão é `Error`."
3 = "Campos ficam no objeto."
4 = "A original viaja com o erro novo."
5 = "Sem `cause`, o rastro acaba aqui."
```

## classes.ts

```typescript
class ErroDeSave extends Error {
  readonly slot: number;
  constructor(mensagem: string, slot: number, opcoes?: ErrorOptions) {
    super(mensagem, opcoes);
    this.name = "ErroDeSave";
    this.slot = slot;
  }
}
const erro = new ErroDeSave("slot cheio", 2);
console.log(erro.name, erro.message, erro.slot);
console.log(erro instanceof ErroDeSave, erro instanceof Error);
console.log(String(erro));
console.log(erro.stack?.split("\n")[0]);
```

```output
ErroDeSave slot cheio 2
true true
ErroDeSave: slot cheio
ErroDeSave: slot cheio
```

```notes
2 = "Um campo: só tipos aqui, o valor é definido na linha 6."
5 = "Sem esta linha o nome seria `Error`."
11 = "Um `ErroDeSave` também é um `Error`."
12 = "`String` junta o nome e a mensagem."
```

## causa.ts

```typescript
function lerSlot(bruto: string): unknown {
  try {
    return JSON.parse(bruto);
  } catch (causa) {
    throw new Error("slot 2 ilegivel", { cause: causa });
  }
}
try {
  lerSlot("{ruim");
} catch (e) {
  if (e instanceof Error) {
    console.log(e.message);
    console.log(e.cause instanceof SyntaxError);
    console.log((e.cause as Error).name);
  }
}
```

```output
slot 2 ilegivel
true
SyntaxError
```

```notes
5 = "O erro original viaja junto como `cause`."
12 = "O embrulho é o erro que você capturou."
13 = "A primeira falha continua ali, com o tipo dela."
```

## incidente_causa.log

{{quiz:c2-incident-1}}

# try, catch, finally

- `finally` roda tendo o código lançado ou não.
- No TypeScript estrito o valor capturado é `unknown`.
- `instanceof Error` o estreita.

## ideia.md

```md
# try, catch, finally
- `catch` roda quando o bloco `try` lança. `finally` roda depois dos dois, mesmo quando `try` ou `catch` termina com `return`.
- Ponha a limpeza em `finally`: fechar, destravar, parar um temporizador.
- Qualquer coisa pode ser lançada, então no TypeScript estrito o valor capturado é `unknown`. Ler `e.message` é erro até você estreitar.
- `e instanceof Error` estreita para um erro. Trate strings e outros valores em ramos próprios, ou relance.
- Um `catch` que registra e segue trata a falha como resolvida. Só faça isso quando for verdade.
- Se você não resolve aqui, deixe subir: relance, ou não capture.
- Veja a MDN, "try...catch".
```

```notes
2 = "Os dois caminhos passam por `finally`."
4 = "`unknown` obriga a conferir."
5 = "Um teste, e `message` fica seguro de ler."
6 = "Registrar não é tratar."
```

## finalmente.ts

```typescript
function rodar(falha: boolean): string {
  try {
    console.log("try");
    if (falha) throw new Error("x");
    return "ok";
  } catch {
    console.log("catch");
    return "falhou";
  } finally {
    console.log("finally");
  }
}
console.log(rodar(false));
console.log(rodar(true));
```

```output
try
finally
ok
try
catch
finally
falhou
```

```notes
5 = "O valor de retorno espera o `finally` rodar."
7 = "`catch` sem nome, quando o valor não é preciso."
10 = "Roda nos dois caminhos, depois de decidido o `return`."
```

## desconhecido.ts

```typescript
try {
  JSON.parse("{");
} catch (e) {
  console.log(e.message);
}
```

```output
desconhecido.ts(4,15): error TS18046: 'e' is of type 'unknown'.
```

```notes
4 = "O valor capturado é `unknown`: ler `message` é recusado."
```

## estreitar.ts

```typescript
function descrever(e: unknown): string {
  if (e instanceof Error) return `${e.name}: ${e.message}`;
  if (typeof e === "string") return `texto: ${e}`;
  return `outro: ${String(e)}`;
}
for (const lancado of [new RangeError("longe demais"), "ops", 42, null]) {
  try {
    throw lancado;
  } catch (e) {
    console.log(descrever(e));
  }
}
```

```output
RangeError: longe demais
texto: ops
outro: 42
outro: null
```

```notes
2 = "Depois deste teste, `e` é um `Error`."
4 = "Todo o resto ganha um ramo próprio."
8 = "Quatro valores diferentes, um só tratador."
```

## armadilha_continua.ts

{{quiz:c3-trap-1}}

# using e AggregateError

- `using` roda `Symbol.dispose` quando o escopo acaba, mesmo num throw.
- Os recursos são liberados em ordem inversa.
- `AggregateError` guarda vários erros em `errors`.

## ideia.md

```md
# using e AggregateError
- `using nome = recurso` registra o método `[Symbol.dispose]()` do objeto. Ele roda quando o bloco acaba, normalmente ou por um throw.
- Com vários `using` no mesmo bloco, a liberação é em ordem inversa, o último aberto primeiro.
- Faz o trabalho de um `finally`, com a abertura e o fechamento lado a lado.
- `await using` e `Symbol.asyncDispose` são a mesma ideia para limpeza que precisa esperar; o próximo mestre mostra.
- `AggregateError` guarda uma lista em `errors` e uma `message`. Use quando várias falhas acontecem e você quer relatar todas como uma só.
- `Promise.any` rejeita com um `AggregateError` quando todas as promises falham.
- Veja a MDN, "using" e "AggregateError".
```

```notes
2 = "Roda mesmo quando o bloco lança."
3 = "Ordem inversa, como uma pilha."
7 = "Muitas falhas, um só erro."
```

## descarte.ts

```typescript
class Lampiao {
  readonly nome: string;
  constructor(nome: string) {
    this.nome = nome;
    console.log("acende", nome);
  }
  [Symbol.dispose](): void {
    console.log("apaga", this.nome);
  }
}
function visita(): void {
  using salao = new Lampiao("salao");
  using porao = new Lampiao("porao");
  console.log("andando");
  throw new Error("alcapao");
}
try {
  visita();
} catch (e) {
  console.log(e instanceof Error ? e.message : e);
}
```

```output
acende salao
acende porao
andando
apaga porao
apaga salao
alcapao
```

```notes
2 = "Só tipos; o campo é definido no construtor."
7 = "O método que o `using` chama no fim do escopo."
13 = "Aberto primeiro, fechado por último."
16 = "O throw vem depois do andar, antes de apagar os lampiões."
20 = "Os lampiões já estavam apagados quando o `catch` rodou."
```

## agregado.ts

```typescript
const problemas: Error[] = [];
for (const texto of ["4", "x", "9", "y"]) {
  try {
    if (Number.isNaN(Number(texto))) throw new TypeError(`nao e numero: ${texto}`);
  } catch (e) {
    problemas.push(e as Error);
  }
}
const todos = new AggregateError(problemas, `${problemas.length} valores ruins`);
console.log(todos.name, todos.message);
for (const p of todos.errors) console.log("-", p.message);
try {
  await Promise.any([Promise.reject(new Error("a")), Promise.reject(new Error("b"))]);
} catch (e) {
  console.log(e instanceof AggregateError, (e as AggregateError).errors.length);
}
```

```output
AggregateError 2 valores ruins
- nao e numero: x
- nao e numero: y
true 2
```

```notes
1 = "Junte as falhas em vez de parar na primeira."
9 = "Um erro que leva a lista."
11 = "Cada erro original está em `errors`."
13 = "Quando toda promise falha, `Promise.any` rejeita com este tipo."
```

## incidente_arquivo.log

{{quiz:c4-incident-1}}

# Extra: erros como valores

- Algumas falhas são esperadas e se devolvem, não se lançam.
- `Number.parseInt` dá `NaN` e `Map.get` dá `undefined`.
- Confira o valor antes de usar.

## ideia.md

```md
# Extra: erros como valores
- Nem toda falha é emergência. Uma chave ausente ou um número ruim é um resultado normal que quem chama espera.
- `Number.parseInt("x")` devolve `NaN` e não lança. `Map.get` devolve `undefined` para chave ausente. `indexOf` devolve `-1`.
- Esses valores não param o programa. O `NaN` atravessa a aritmética e sai do outro lado como `NaN`.
- Confira na hora com `Number.isNaN`, `=== undefined` ou `-1`, e decida ali.
- Lance o que quem chama não pode esperar nem resolver aqui; devolva um valor para o que pode.
- No Rust do Lambdaria, `ExitCode` em `crates/content/src/main.rs` transforma uma falha em código de saída do processo. Scripts de ferramenta como `tools/atlas/export.mjs` fazem à mão: um pequeno auxiliar `fail` escreve em `console.error` e chama `process.exit(1)`.
- Veja a MDN, "parseInt()" e "Map".
```

```notes
2 = "Três jeitos comuns de dizer \"não achei\"."
3 = "O `NaN` se espalha em silêncio."
4 = "Decida no ponto da chamada."
6 = "O mesmo objetivo em Rust e num script Node."
```

## valores.ts

```typescript
const qtd = Number.parseInt("12 macas", 10);
const ruim = Number.parseInt("macas", 10);
console.log(qtd, ruim, ruim * 2 + 1, Number.isNaN(ruim));
const estoque = new Map<string, number>([["corda", 3]]);
console.log(estoque.get("corda"), estoque.get("lampada"));
console.log(["a", "b"].indexOf("z"));
```

```output
12 NaN NaN true
3 undefined
-1
```

```notes
2 = "Sem throw: volta `NaN`."
3 = "O `NaN` sobrevive à aritmética."
5 = "Uma chave ausente dá `undefined`."
6 = "Não achado é `-1`."
```

## ausente.ts

```typescript
const precos = new Map<string, number>([["corda", 4]]);
function precoDe(item: string): number {
  const preco = precos.get(item);
  if (preco === undefined) {
    throw new RangeError(`sem preco para ${item}`);
  }
  return preco;
}
console.log(precoDe("corda"));
try {
  precoDe("lampada");
} catch (e) {
  console.log(e instanceof RangeError, (e as Error).message);
}
```

```output
4
true sem preco para lampada
```

```notes
3 = "Conferido na hora, no mesmo lugar."
5 = "Aqui quem chama não tem preço para seguir, então a função lança."
```

## incidente_nan.log

{{quiz:c5-incident-1}}
