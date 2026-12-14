+++
title = "Generics"
npc = "Mestra Ottoline Brandt"
hello = [
  "Ah, uma visita. Uma caixa que guarda o que você der é fácil de construir. Uma caixa que lembra o que você deu é o ofício.",
  "Hoje você vai escrever funções e contêineres que mantêm os seus tipos, e aprender onde um parâmetro de tipo ajuda e onde só enfeita.",
]
after = "Muito bem. Deixe o tipo viajar com o valor, e peça um parâmetro só quando ele liga dois lugares."

[techniques.constrain-with-keyof]
name = "Restringir com extends e keyof"
desc = "Quando uma função lê um campo pelo nome, declare `K extends keyof T` e devolva `T[K]`. Uma chave com erro de digitação para o build, e o resultado tem o tipo daquele campo. Restrinja `T` ao formato que o corpo realmente precisa, não a `object`."

[techniques.type-the-miss-in-generic-containers]
name = "Tipar a falha nos contêineres genéricos"
desc = "Um cache ou uma busca genérica pode não achar a chave, então o `get` devolve `V | undefined` e quem chama precisa checar. Devolva `Resultado<T, E>` quando precisar dizer por que falhou."

[techniques.generic-only-when-it-links-types]
name = "Usar generic só quando ele liga tipos"
desc = "Um parâmetro de tipo se justifica quando aparece em dois ou mais lugares, como um argumento e o resultado. O que aparece só no tipo de retorno é um cast disfarçado: devolva `unknown` e valide."
+++

# Funções genéricas

- Um parâmetro de tipo é um espaço reservado que a chamada preenche.
- Em geral o verificador o infere dos argumentos, então você quase nunca o escreve.

## ideia.md

```md
# Funções genéricas
- `function primeiro<T>(itens: T[]): T | undefined` diz: qualquer que seja o tipo do elemento, o resultado tem esse mesmo tipo.
- `T` é um parâmetro de tipo. Não é um valor, e é apagado antes de o Node rodar o arquivo.
- A cada chamada o verificador infere `T` dos argumentos: `primeiro([4, 8])` dá `number | undefined`, e `primeiro(["a"])` dá `string | undefined`.
- Uma função pode ter vários parâmetros, como `par<A, B>`. Cada um é inferido à parte.
- Escrever `primeiro<number>(...)` é permitido e fixa o `T`, então um argumento errado vira erro. Deixe de fora quando a inferência já funciona.
- Compare com `any`: `(itens: any[]): any` aceita tudo e devolve algo que o verificador não acompanha mais. O `T` mantém a ligação.
- Veja o TypeScript Handbook, "Generics".
```

```notes
3 = "Não é um valor: é apagado, como todo tipo."
4 = "A inferência lê os argumentos da chamada."
6 = "Um argumento explícito é uma checagem, não uma conversão."
```

## primeiro.ts

```typescript
function primeiro<T>(itens: T[]): T | undefined {
  return itens[0];
}

function par<A, B>(a: A, b: B): [A, B] {
  return [a, b];
}

const n = primeiro([4, 8, 15]);
const s = primeiro(["cha", "corda"]);
const nada = primeiro([]);
console.log(n, s, nada);
console.log(par("vida", 30));
```

```output
4 cha undefined
[ 'vida', 30 ]
```

```notes
1 = "Só tipos: o `<T>` e as duas anotações são apagados. O corpo é JavaScript puro."
5 = "`A` e `B` são inferidos separados, então a tupla guarda os dois tipos."
10 = "Aqui `T` é `number`, então `n` é `number | undefined`."
```

## explicito.ts

```typescript
function primeiro<T>(itens: T[]): T | undefined {
  return itens[0];
}
const a: string | undefined = primeiro([1, 2, 3]);
const b = primeiro<number>(["x"]);
```

```output
explicito.ts(4,7): error TS2322: Type 'number | undefined' is not assignable to type 'string | undefined'.
  Type 'number' is not assignable to type 'string'.
explicito.ts(5,29): error TS2322: Type 'string' is not assignable to type 'number'.
```

```notes
4 = "`T` é `number` pelo array, então o resultado não cabe em um `string`."
5 = "`<number>` fixou o `T`, e o texto deixou de caber."
```

# Restrições e keyof

- `extends` limita o que um parâmetro de tipo pode ser, e o corpo passa a contar com isso.
- `keyof T` é a union dos nomes das chaves, e `T[K]` é o tipo em uma chave.

## ideia.md

```md
# Restrições e `keyof`
- Um `T` solto pode ser qualquer coisa, e o corpo quase nada faz com ele. `T extends { length: number }` promete um `length`, e agora `item.length` compila.
- `keyof T` é a union dos nomes das propriedades de `T`. Para `{ nome: string; vida: number }` ela é `"nome" | "vida"`.
- `K extends keyof T` limita um parâmetro a chaves de verdade, e `T[K]` é o tipo naquela chave.
- Assim `extrair(heroi, "vida")` devolve um `number`, e `extrair(heroi, "nmoe")` não compila.
- Restrinja ao que o corpo precisa. `T extends object` esconde uma propriedade que falta: o corpo precisa de um cast para lê-la.
- Veja o TypeScript Handbook, "Keyof Type Operator" e "Indexed Access Types".
```

```notes
5 = "A chave decide o tipo do resultado."
6 = "Uma restrição frouxa empurra o trabalho para um cast."
```

## campo.ts

```typescript
function extrair<T, K extends keyof T>(item: T, chave: K): T[K] {
  return item[chave];
}

function maior<T extends { length: number }>(a: T, b: T): T {
  return a.length >= b.length ? a : b;
}

const heroi = { nome: "Ada", vida: 30 };
console.log(extrair(heroi, "nome"), extrair(heroi, "vida") + 1);
console.log(maior("boi", "urso"), maior([1, 2, 3], [4]));
```

```output
Ada 31
urso [ 1, 2, 3 ]
```

```notes
1 = "Os limites de `K` e o retorno `T[K]` são apagados. O que roda é `item[chave]`."
5 = "Este `extends` é um limite de tipo, também apagado."
10 = "`extrair(heroi, \"vida\")` é um `number`, então somar 1 compila."
```

## chave-errada.ts

```typescript
function extrair<T, K extends keyof T>(item: T, chave: K): T[K] {
  return item[chave];
}

const heroi = { nome: "Ada", vida: 30 };
console.log(extrair(heroi, "nmoe"));
```

```output
chave-errada.ts(6,28): error TS2345: Argument of type '"nmoe"' is not assignable to parameter of type '"nome" | "vida"'.
```

```notes
6 = "Um erro de digitação na chave: a mensagem lista as chaves que existem."
```

## armadilha-solta.ts

{{quiz:c2-trap-1}}

## incidente-ordenar.log

{{quiz:c2-incident-1}}

# Tipos e classes genéricos

- Tipos e classes também aceitam parâmetros de tipo.
- Um contêiner que pode não achar a chave precisa dizer isso no tipo.

## ideia.md

```md
# Tipos e classes genéricos
- Uma classe ou um alias de tipo pode declarar parâmetros: `class Cofre<K, V>` e `type Resultado<T, E>`. Cada uso os preenche: `Cofre<string, number>`.
- Dentro da classe, `K` e `V` aparecem em campos e métodos, e cada método os mantém coerentes.
- Uma busca pode não achar nada. O tipo honesto dela é `V | undefined`, e quem chama precisa checar. Um `get` tipado `V` mente a cada falha.
- `Resultado<T, E>` é uma union com etiqueta: `{ ok: true; valor: T } | { ok: false; erro: E }`. Testar `ok` estreita, como no capítulo anterior.
- Um parâmetro pode ter um valor padrão, como `type Caixa<T = string>`, e então `Caixa` sozinho significa `Caixa<string>`.
- Os generics são apagados: um `Cofre<string, number>` e um `Cofre<number, string>` são a mesma classe na execução.
- Veja o TypeScript Handbook, "Generics" (classes e tipos genéricos).
- A mesma ideia no Rust do Lambdaria: os auxiliares com `T: Serialize` em `crates/shared/src/protocol.rs` são funções genéricas com limite.
```

```notes
2 = "As duas formas aceitam parâmetros."
4 = "A falha pertence ao tipo."
5 = "A mesma ideia de etiqueta do capítulo das unions."
7 = "Uma classe só na execução, quantos argumentos de tipo houver."
```

## cache.ts

```typescript
class Cofre<K, V> {
  #itens = new Map<K, V>();

  get(chave: K): V | undefined {
    return this.#itens.get(chave);
  }

  set(chave: K, valor: V): this {
    this.#itens.set(chave, valor);
    return this;
  }

  get tamanho(): number {
    return this.#itens.size;
  }
}

const tamanhos = new Cofre<string, number>();
tamanhos.set("cha", 3).set("corda", 5);
console.log(tamanhos.get("corda"), tamanhos.get("carvalho"), tamanhos.tamanho);
```

```output
5 undefined 2
```

```notes
1 = "`<K, V>` é apagado. A classe é JavaScript comum com um campo `#itens`."
4 = "`V | undefined` é só tipo: o valor real é o que o `Map.get` dá."
8 = "`this` como tipo de retorno permite encadear chamadas, e é apagado."
19 = "`Cofre<string, number>` é checado aqui, e some na execução."
```

## resultado.ts

```typescript
type Resultado<T, E> = { ok: true; valor: T } | { ok: false; erro: E };

function lerPorta(texto: string): Resultado<number, string> {
  const porta = Number(texto);
  if (!Number.isInteger(porta) || porta < 1 || porta > 65535) {
    return { ok: false, erro: "porta invalida: " + texto };
  }
  return { ok: true, valor: porta };
}

for (const texto of ["8080", "http"]) {
  const resultado = lerPorta(texto);
  console.log(resultado.ok ? resultado.valor + 1 : resultado.erro);
}
```

```output
8081
porta invalida: http
```

```notes
1 = "Um alias genérico: apagado."
13 = "Testar `ok` estreita: `valor` existe em um ramo e `erro` no outro."
```

## incidente-cache.log

{{quiz:c3-incident-1}}

# Variância na prática

- Um valor de um subtipo pode ser usado onde se espera o supertipo.
- Onde o valor pode ser escrito, essa regra deixa de ser segura.

## ideia.md

```md
# Variância na prática
- Um `Gato` tem tudo o que um `Bicho` tem, então um `Gato` serve onde se espera um `Bicho`. Os arrays seguem: `Gato[]` é aceito como `Bicho[]`.
- Isso só é seguro para leitura. Pelo nome `Bicho[]`, o código pode dar `push` em um `Bicho` qualquer, e o `Gato[]` original passa a guardar algo sem `miar`. O verificador permite mesmo assim.
- `readonly Bicho[]` não tem `push`, então a mesma atribuição é segura. `string[]` é aceito como `readonly unknown[]` pelo mesmo motivo.
- Os parâmetros de função vão no sentido contrário. Uma função que aceita qualquer `Bicho` pode ocupar o lugar de uma que trata um `Gato`, mas não o oposto.
- Com `strict`, uma propriedade escrita como `alimentar: (b: Bicho) => void` é checada assim. Um método escrito como `alimentar(b: Bicho): void` é checado de forma mais frouxa, e uma função que exige um `Gato` é aceita por engano.
- Receba os parâmetros como `readonly T[]` quando só lê, e use a forma de propriedade para callbacks.
- Veja o TypeScript Handbook, "Generics" e "More on Functions".
```

```notes
3 = "O caso inseguro: uma escrita pelo tipo mais largo."
4 = "Tire as escritas, e o problema some."
6 = "O `strictFunctionTypes` cobre a sintaxe de propriedade, não a de método."
```

## leitura.ts

```typescript
type Bicho = { nome: string };
type Gato = { nome: string; miar: () => string };

function mostrar(itens: readonly Bicho[]): string {
  return itens.map((item) => item.nome).join(",");
}

const gatos: Gato[] = [{ nome: "Mimi", miar: () => "miau" }];
const bichos: Bicho[] = gatos;
bichos.push({ nome: "Rex" });
console.log(mostrar(gatos));
console.log(typeof gatos[1].miar);
```

```output
Mimi,Rex
undefined
```

```notes
4 = "Um parâmetro `readonly` promete não escrever, então é seguro passar `gatos`."
9 = "O verificador aceita esta atribuição. É o passo inseguro."
10 = "O `push` pelo nome `bichos` escreve um `Bicho` na lista de gatos."
12 = "O tipo diz que `miar` é uma função, e na execução ela não existe."
```

## variancia.ts

```typescript
type Bicho = { nome: string };
type Gato = { nome: string; miar: () => string };
type ComoMetodo = { alimentar(bicho: Bicho): void };
type ComoPropriedade = { alimentar: (bicho: Bicho) => void };

const alimentaGato = (gato: Gato): void => {};
const a: ComoMetodo = { alimentar: alimentaGato };
const b: ComoPropriedade = { alimentar: alimentaGato };

const palavras: string[] = ["a"];
const vista: readonly unknown[] = palavras;
vista.push("b");
```

```output
variancia.ts(8,30): error TS2322: Type '(gato: Gato) => void' is not assignable to type '(bicho: Bicho) => void'.
  Types of parameters 'gato' and 'bicho' are incompatible.
    Property 'miar' is missing in type 'Bicho' but required in type 'Gato'.
variancia.ts(12,7): error TS2339: Property 'push' does not exist on type 'readonly unknown[]'.
```

```notes
7 = "Sintaxe de método: o verificador aceita uma função que exige um `Gato`. Não deveria."
8 = "Sintaxe de propriedade: recusada, porque o parâmetro receberia qualquer `Bicho`."
11 = "`string[]` entra em `readonly unknown[]` sem problema."
12 = "Sem `push` em uma vista somente leitura."
```

# Extra: quando não usar um generic

- Um parâmetro de tipo precisa ligar dois lugares.
- O que não liga nada é um cast, ou só barulho.

## ideia.md

```md
# Extra: quando não usar um generic
- Conte onde o `T` aparece. Em `primeiro<T>(itens: T[]): T | undefined` ele está no argumento e no resultado: liga os dois.
- Se o `T` aparece uma vez, não liga nada. `tamanho<T extends string>(texto: T): number` faz o mesmo que `tamanho(texto: string)`, com mais coisa para ler.
- Se o `T` aparece só no tipo de retorno, como em `carregar<T>(texto: string): T`, quem chama dá o nome de um tipo e o corpo não consegue provar. Isso é `any` disfarçado.
- As formas honestas: devolver `unknown` e validar, ou escrever o formato uma vez em um schema e derivar o tipo dele.
- Um generic sem restrição também é um aviso. Se o corpo precisa ler algo, diga o quê com `extends`.
- Comece sem generic. Acrescente um quando escrever a mesma função pela segunda vez para outro tipo.
- Veja o TypeScript Handbook, "Generics" (restrições genéricas).
```

```notes
2 = "Um teste rápido: conte os usos."
3 = "Um uso só acrescenta leitura, não segurança."
4 = "O tipo vem do desejo de quem chama, e nada o checa."
```

## direto.ts

```typescript
function tamanho<T extends string>(texto: T): number {
  return texto.length;
}

function tamanhoSimples(texto: string): number {
  return texto.length;
}

function carregar<T>(texto: string): T {
  return JSON.parse(texto);
}

const config = carregar<{ porta: number }>('{"host": "a"}');
console.log(tamanho("corda"), tamanhoSimples("corda"));
console.log(config.porta);
```

```output
5 5
undefined
```

```notes
1 = "`T` aparece uma vez: não liga nada, e `tamanhoSimples` faz o mesmo."
9 = "`T` está só no resultado. O `JSON.parse` dá `any`, que serve para qualquer `T`."
13 = "Quem chama dá o nome de um tipo, e nada o confere com os dados."
15 = "Os dados não tinham `porta`, então a leitura dá `undefined`."
```

## disfarce.ts

```typescript
function carregar(texto: string): unknown {
  return JSON.parse(texto);
}

const config = carregar('{"host": "a"}');
console.log(config.porta);
```

```output
disfarce.ts(6,13): error TS18046: 'config' is of type 'unknown'.
```

```notes
1 = "Devolver `unknown` diz a verdade: o formato ainda não é conhecido."
6 = "O verificador barra a leitura até os dados serem validados."
```

## armadilha-ambiente.ts

{{quiz:c5-trap-1}}

## incidente-config.log

{{quiz:c5-incident-1}}
