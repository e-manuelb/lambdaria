+++
title = "Unions e narrowing"
npc = "Mestre Tobias Quintela"
hello = [
  "Entre. Um valor que pode ser uma de três coisas é uma porta com três salas atrás, e o verificador quer saber qual você abriu.",
  "Hoje você vai listar as possibilidades, estreitar uma a uma e fazer o compilador contar por você.",
]
after = "Bom. Pergunte ao valor o que ele é, e deixe o compilador avisar quando aparecer um caso novo."

[techniques.narrow-before-you-use]
name = "Estreitar uma union antes de usar"
desc = "Um valor do tipo `A | B` só permite o que os dois têm. Teste com `typeof`, `in`, `instanceof` ou `===`, e dentro do ramo ele tem um tipo só. Teste `undefined` com `!== undefined`, não com truthiness, que também descarta `0` e `\"\"`."

[techniques.tag-unions-and-close-the-switch]
name = "Marcar unions e fechar o switch"
desc = "Dê a cada membro de uma union um campo literal `tipo` e faça `switch` nele. Termine o `switch` com uma chamada que recebe um parâmetro `never`: se alguém adiciona um membro e esquece o caso, o programa deixa de compilar."

[techniques.guard-instead-of-cast]
name = "Validar dado externo com guarda, não com cast"
desc = "`as` só manda o verificador olhar para o outro lado. Mantenha o dado de fora como `unknown` e prove o formato com uma guarda (`value is T`) ou uma função de asserção (`asserts value is T`) que de fato testa os campos."
+++

# Union e tipos literais

- Uma union diz que o valor é um entre vários tipos, e um tipo literal é um valor só.
- Com `strict`, `undefined` é um membro à parte: um valor que pode faltar precisa dizer isso no tipo.

## ideia.md

```md
# Union e tipos literais
- `A | B` é uma union: o valor é um `A` ou um `B`. Até você checar qual, só pode usar o que os dois têm.
- Um tipo literal tem exatamente um valor: `"vermelha"` ou `3`. Uma union de literais é uma lista fechada, como `"vermelha" | "verde" | "apagada"`, e o verificador recusa qualquer outro texto.
- Com `strict` ligado (`strictNullChecks`), `undefined` e `null` não pertencem a nenhum outro tipo. Um valor que pode faltar diz isso: `number | undefined`.
- `Map.get`, uma propriedade opcional (`rotulo?: string`) e o `Array.prototype.find` dão um tipo com `undefined`. Ler o `.length` dele é erro de compilação até você checar.
- Uma union existe só nos tipos. Na execução há apenas o valor, então nada confere se o seu código não conferir.
- Veja o TypeScript Handbook, "Everyday Types".
```

```notes
3 = "Um valor por tipo literal."
5 = "Por isso o `Map.get` tem um `undefined` no tipo."
6 = "Os tipos são apagados: o programa que roda não tem unions."
```

## situacao.ts

```typescript
type Lampada = "vermelha" | "verde" | "apagada";

function virar(lampada: Lampada): Lampada {
  if (lampada === "vermelha") return "verde";
  if (lampada === "verde") return "apagada";
  return "vermelha";
}

const niveis: (number | undefined)[] = [3, undefined, 7];
console.log(virar("vermelha"), virar("verde"), virar("apagada"));
console.log(niveis.length, niveis[1]);
```

```output
verde apagada vermelha
3 undefined
```

```notes
1 = "Só tipos: esta linha é apagada antes de o Node rodar o arquivo."
3 = "Os dois `: Lampada` também são apagados. A função e os `if` são JavaScript puro."
9 = "A anotação é apagada. O literal do array é o que roda."
```

## ausente.ts

```typescript
const precos = new Map<string, number>([["cha", 4]]);
const preco = precos.get("cha");
console.log(preco.toFixed(2));
const modo: "rapido" | "seguro" = "lento";
```

```output
ausente.ts(3,13): error TS18048: 'preco' is possibly 'undefined'.
ausente.ts(4,7): error TS2322: Type '"lento"' is not assignable to type '"rapido" | "seguro"'.
```

```notes
2 = "`get` pode não achar nada, então `preco` é `number | undefined`."
3 = "O verificador recusa ler um método de um possível `undefined`."
4 = "Uma union de literais é uma lista fechada, e `\"lento\"` não está nela."
```

## incidente-balcao.log

{{quiz:c1-incident-1}}

# Narrowing

- Testes como `typeof` e `in` dividem uma union dentro de cada ramo.
- A truthiness também estreita, mas não separa um valor ausente de um `0`.

## ideia.md

```md
# Narrowing
- O verificador segue o seu `if`. Dentro de um ramo ele sabe mais, e isso se chama narrowing.
- `typeof x === "string"` estreita para texto, e `x === null` ou `x === undefined` tira esse membro. O teste `x === y` estreita os dois lados para os tipos que eles têm em comum.
- `"ouro" in obj` mantém os membros da union que têm uma propriedade `ouro`. `x instanceof Date` mantém as instâncias da classe.
- A variável de um `catch` é `unknown` com `strict`. Teste com `erro instanceof Error` antes de ler `.message`.
- Depois de um ramo que retorna, o resto da função fica com os membros que sobraram.
- A truthiness (`if (x)`) também estreita, mas descarta `0`, `""` e `NaN` junto com `undefined`. Para perguntar "está aí", escreva `x !== undefined`.
- O narrowing é só do verificador. Os testes em si são JavaScript comum e rodam.
- Veja o TypeScript Handbook, "Narrowing".
```

```notes
2 = "O `if` é o que o verificador segue, não os comentários nem os nomes."
4 = "`in` serve para tipos de objeto com propriedades diferentes."
5 = "Com `strict`, um erro capturado é `unknown`."
7 = "Um `0` ou um texto vazio passa em `!== undefined` e falha em `if (x)`."
```

## guardas.ts

```typescript
function descrever(valor: string | number | Date | null): string {
  if (valor === null) return "nada";
  if (typeof valor === "string") return valor.toUpperCase();
  if (typeof valor === "number") return valor.toFixed(1);
  return "ano " + valor.getUTCFullYear();
}
console.log(descrever(null), descrever("mapa"), descrever(2));
console.log(descrever(new Date(0)));
```

```output
nada MAPA 2.0
ano 1970
```

```notes
1 = "Só as anotações são apagadas. Todo teste abaixo é JavaScript de verdade."
5 = "Três membros saíram, então `valor` é um `Date` aqui."
```

## chaves.ts

```typescript
type Bau = { ouro: number };
type Rede = { peixes: string[] };

function contar(achado: Bau | Rede): number {
  if ("ouro" in achado) return achado.ouro;
  return achado.peixes.length;
}

function motivo(erro: unknown): string {
  return erro instanceof Error ? erro.message : String(erro);
}

function igual(a: string | number, b: string | boolean): string {
  return a === b ? a.toUpperCase() : "diferente";
}
console.log(contar({ ouro: 5 }), contar({ peixes: ["a", "b"] }));
console.log(motivo(new Error("perdido")), motivo("cru"), igual("x", "x"));
```

```output
5 2
perdido cru X
```

```notes
5 = "`in` testa um nome de propriedade na execução e estreita."
10 = "`instanceof Error` transforma o unknown em um `Error` de verdade."
14 = "Valores iguais têm um tipo em comum, então os dois são texto no ramo verdadeiro."
```

## armadilha-tentativas.ts

{{quiz:c2-trap-1}}

# Unions discriminadas

- Um campo literal comum a todos os membros diz quem é quem.
- Um `switch` nele pode fazer o build falhar quando falta um caso.

## ideia.md

```md
# Unions discriminadas
- Dê a cada membro um campo com um valor literal diferente, como `tipo: "fala"`. Esse campo é a etiqueta. Um `switch` nela estreita cada `case` para o seu membro.
- Cada ramo pode usar os outros campos daquele membro: `msg.texto` no caso `"fala"`, e nenhum outro.
- Com um tipo de retorno declarado, um `switch` que não cobre todos os membros não compila: a função poderia não retornar nada.
- `never` é o tipo sem valores. Depois de todos os casos, o que sobra é `never`. Uma função que recebe um parâmetro `never` e lança um erro só aceita essa sobra, então um membro novo faz a chamada deixar de compilar.
- A mesma ideia no Rust do Lambdaria: `ClientMsg` e `ServerMsg` em `crates/shared/src/protocol.rs` são enums etiquetados por `type`, e um `match` precisa cobrir cada variante.
- Veja o TypeScript Handbook, "Narrowing" (discriminated unions).
```

```notes
2 = "A etiqueta é um campo comum com tipo literal."
3 = "O verificador deixa passar só os campos daquele membro."
5 = "Nenhum valor tem o tipo `never`, então a chamada recusa qualquer sobra."
```

## eventos.ts

```typescript
type Mensagem =
  | { tipo: "ping"; nonce: number }
  | { tipo: "fala"; texto: string }
  | { tipo: "anda"; x: number; y: number };

function mostrar(msg: Mensagem): string {
  switch (msg.tipo) {
    case "ping":
      return "ping " + msg.nonce;
    case "fala":
      return "fala " + msg.texto;
    case "anda":
      return "anda para " + msg.x + "," + msg.y;
  }
}
console.log(mostrar({ tipo: "ping", nonce: 7 }));
console.log(mostrar({ tipo: "anda", x: 2, y: 5 }));
```

```output
ping 7
anda para 2,5
```

```notes
1 = "Um alias de tipo: apagado."
7 = "Um `switch` comum. O verificador estreita `msg` em cada `case`."
13 = "Só `x` e `y` existem neste membro."
```

## exaustivo.ts

```typescript
type Mensagem =
  | { tipo: "ping"; nonce: number }
  | { tipo: "fala"; texto: string }
  | { tipo: "sai" };

function nuncaAqui(valor: never): never {
  throw new Error("sem caso " + JSON.stringify(valor));
}

function mostrar(msg: Mensagem): string {
  switch (msg.tipo) {
    case "ping":
      return "ping " + msg.nonce;
    case "fala":
      return "fala " + msg.texto;
    default:
      return nuncaAqui(msg);
  }
}
```

```output
exaustivo.ts(17,24): error TS2345: Argument of type '{ tipo: "sai"; }' is not assignable to parameter of type 'never'.
```

```notes
6 = "O parâmetro `never` não aceita nada, então a chamada abaixo compila só quando não sobra membro."
17 = "`sai` não tem caso: o tipo dele chega na chamada, e o build para."
```

## incidente-status.log

{{quiz:c3-incident-1}}

# Guardas, asserções e as

- Uma guarda de tipo e uma função de asserção provam um tipo com um teste de verdade.
- O `as` não prova nada.

## ideia.md

```md
# Guardas, asserções e `as`
- `JSON.parse` devolve `any`. Mantenha o que vem de fora como `unknown` e confira antes de usar.
- Uma função com o tipo de retorno `valor is Carta` é uma guarda de tipo: onde ela retorna `true`, o verificador trata `valor` como `Carta`.
- O verificador confia nessa promessa e não confere o corpo. Uma guarda que testa de menos mente para todo quem a chama.
- Uma função com o tipo de retorno `asserts valor is number` é uma função de asserção: ela só retorna se o valor tem esse tipo, e lança um erro se não tem.
- `valor as Carta` é um cast. Ele não confere nada e não gera código, então o verificador acredita em você e um formato errado falha depois, longe do cast.
- Prefira uma guarda na borda do programa, e `as` só quando você tem uma prova que o verificador não enxerga.
- Veja o TypeScript Handbook, "Narrowing" (type predicates, assertion functions).
```

```notes
4 = "O tipo é uma promessa. Só um teste real no corpo a mantém verdadeira."
5 = "A função de asserção lança um erro em vez de retornar `false`."
6 = "Um cast é apagado: nenhuma checagem roda na execução."
```

## guarda.ts

```typescript
type Carta = { id: number; titulo: string };

function ehCarta(valor: unknown): valor is Carta {
  return (
    typeof valor === "object" &&
    valor !== null &&
    "id" in valor &&
    typeof valor.id === "number" &&
    "titulo" in valor &&
    typeof valor.titulo === "string"
  );
}

function exigirContagem(valor: unknown): asserts valor is number {
  if (typeof valor !== "number") throw new TypeError("contagem deve ser numero");
}

const dados: unknown = JSON.parse('{"id": 7, "titulo": "mapa"}');
if (ehCarta(dados)) console.log(dados.titulo.toUpperCase());
console.log(ehCarta(JSON.parse("[1]")));
const bruto: unknown = JSON.parse('{"contagem": "3"}').contagem;
try {
  exigirContagem(bruto);
  console.log(bruto + 1);
} catch (erro) {
  console.log(String(erro));
}
```

```output
MAPA
false
TypeError: contagem deve ser numero
```

```notes
3 = "`valor is Carta` é apagado. Os testes dentro do corpo é que rodam."
14 = "`asserts valor is number` é apagado. O `if` e o `throw` rodam."
19 = "Depois que a guarda retorna true, `dados` é uma `Carta`."
23 = "A asserção lançou o erro, então a soma da linha 24 nunca rodou."
```

## conversao.ts

```typescript
type Carta = { id: number; titulo: string };

const carta = JSON.parse('{"id": 7}') as Carta;
console.log(carta.titulo.toUpperCase());
```

```output
conversao.ts:4
console.log(carta.titulo.toUpperCase());
                         ^

TypeError: Cannot read properties of undefined (reading 'toUpperCase')
    at conversao.ts:4:26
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
3 = "`as Carta` é apagado. O programa que roda não tem `Carta` nem checagem."
4 = "O verificador deixou esta linha passar, e a falha vem aqui, longe do cast."
```

## armadilha-resposta.ts

{{quiz:c4-trap-1}}

# Extra: never e estados que não se escrevem

- Modele cada estado só com os campos dele.
- Assim um estado inválido não compila.

## ideia.md

```md
# Extra: `never` e estados que não se escrevem
- Um tipo com campos opcionais para todo estado, como `{ estado: string; recibo?: string; rastreio?: string }`, aceita absurdos: um pedido enviado sem rastreio.
- Uma union com um objeto por estado resolve: cada membro tem exatamente os campos que o seu estado precisa.
- Escreva o trabalho do verificador como tipos, e os casos que você esquece viram erros de compilação, não bugs de produção.
- `never` também é o que um ramo recebe quando todos os membros foram descartados. Se ele aparece onde você esperava um tipo, algum teste tirou demais.
- Uma função tipada `never` nunca retorna: ela lança um erro ou fica em laço para sempre. Uma função `void` retorna, só que sem valor útil.
- Veja o TypeScript Handbook, "Everyday Types" (unions) e "More on Functions" (`never`).
```

```notes
2 = "Muitos campos opcionais: muitas combinações inválidas."
3 = "Só a etiqueta e os campos que aquele estado precisa."
```

## pedido.ts

```typescript
type Pedido =
  | { estado: "aberto" }
  | { estado: "pago"; recibo: string }
  | { estado: "enviado"; recibo: string; rastreio: string };

function rotulo(pedido: Pedido): string {
  if (pedido.estado === "aberto") return "esperando pagamento";
  if (pedido.estado === "pago") return "pago, recibo " + pedido.recibo;
  return "a caminho, rastreio " + pedido.rastreio;
}
console.log(rotulo({ estado: "aberto" }));
console.log(rotulo({ estado: "pago", recibo: "r-41" }));
console.log(rotulo({ estado: "enviado", recibo: "r-41", rastreio: "t-9" }));
```

```output
esperando pagamento
pago, recibo r-41
a caminho, rastreio t-9
```

```notes
2 = "Só a etiqueta, neste estado."
9 = "Descartado duas vezes, então `pedido` é o membro enviado e `rastreio` existe."
```

## invalido.ts

```typescript
type Pedido =
  | { estado: "aberto" }
  | { estado: "pago"; recibo: string }
  | { estado: "enviado"; recibo: string; rastreio: string };

const a: Pedido = { estado: "enviado", recibo: "r-41" };
const b: Pedido = { estado: "aberto", recibo: "r-41" };
```

```output
invalido.ts(6,7): error TS2322: Type '{ estado: "enviado"; recibo: string; }' is not assignable to type 'Pedido'.
  Property 'rastreio' is missing in type '{ estado: "enviado"; recibo: string; }' but required in type '{ estado: "enviado"; recibo: string; rastreio: string; }'.
invalido.ts(7,39): error TS2353: Object literal may only specify known properties, and 'recibo' does not exist in type '{ estado: "aberto"; }'.
```

```notes
6 = "Enviado sem rastreio: recusado."
7 = "Um recibo no estado aberto: recusado também."
```

## incidente-pedido.log

{{quiz:c5-incident-1}}
