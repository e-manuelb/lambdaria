+++
title = "Tipos utilitários e mapeados"
npc = "Mestre Orlen Vasque"
hello = [
  "Entre. Um bom tipo não se digita duas vezes: ele nasce de outro, e assim os dois não se afastam.",
  "Hoje você vai derivar tipos, transformá-los chave por chave e fazer o compilador ler as suas strings.",
]
after = "Bom. Derive em vez de copiar, ajuste com um tipo de ajuste e deixe os templates vigiarem os nomes."

[techniques.derive-types-from-their-source]
name = "Derivar tipos da fonte"
desc = "Monte o tipo a partir do que já existe com `Pick`, `Omit`, `ReturnType` ou um tipo mapeado, em vez de redigitar os campos. Quando a fonte muda, todo tipo derivado acompanha e o `tsc` aponta o que deixou de servir."

[techniques.partial-is-for-patches]
name = "`Partial` é para ajustes"
desc = "Use `Partial<T>` para uma atualização que diz só o que muda, e junte-a ao registro guardado. Nunca salve um `Partial` como o registro inteiro: as chaves que ele deixou de fora são gravadas como ausentes."

[techniques.template-literals-for-names]
name = "Template literal types para nomes"
desc = "Dê aos nomes de evento e às rotas um template literal type montado com uniões pequenas. Um nome errado falha no `tsc`, e o `infer` tira os parâmetros de uma rota."
+++

# Tipos utilitários

- Um tipo utilitário monta um tipo novo a partir de um existente.
- `Partial` torna chaves opcionais, `Pick` guarda algumas, `Omit` tira algumas.
- `ReturnType` e `Awaited` leem os tipos de funções e de promises.

## ideia.md

```md
# Tipos utilitários
- Um tipo utilitário monta um tipo a partir de outro, então o tipo novo acompanha a fonte.
- `Pick<T, K>` guarda as chaves listadas. `Omit<T, K>` tira essas chaves.
- `Partial<T>` torna toda chave opcional, `Required<T>` obrigatória, `Readonly<T>` protegida contra escrita.
- `Partial` serve para um ajuste: quem chama diz só o que muda. Não serve para uma troca completa.
- `ReturnType<F>` e `Parameters<F>` leem o tipo de uma função, como em `ReturnType<typeof fn>`. `Awaited<T>` abre uma promise.
- Todos somem antes de o Node rodar o arquivo. Veja o TS Handbook, "Utility Types".
```

```notes
2 = "Os dois recebem as chaves como tipos literais de string."
4 = "Um ajuste é um `Partial`. Um registro guardado não é."
5 = "`typeof fn` numa posição de tipo pega o tipo de um valor que existe."
6 = "Apagados: só existem para o `tsc`."
```

## utilitarios.ts

```typescript
type Jogador = { id: number; nome: string; nivel: number; guilda: string };

type Resumo = Pick<Jogador, "id" | "nome">;
type NovoJogador = Omit<Jogador, "id">;
type Ajuste = Partial<Jogador>;

function aplicarAjuste(jogador: Readonly<Jogador>, ajuste: Ajuste): Jogador {
  return { ...jogador, ...ajuste };
}

const ada: Jogador = { id: 1, nome: "Ada", nivel: 4, guilda: "mapas" };
const resumo: Resumo = { id: ada.id, nome: ada.nome };
const novo: NovoJogador = { nome: "Bo", nivel: 1, guilda: "chaves" };
console.log(resumo);
console.log(novo);
console.log(aplicarAjuste(ada, { nivel: 5 }));
```

```output
{ id: 1, nome: 'Ada' }
{ nome: 'Bo', nivel: 1, guilda: 'chaves' }
{ id: 1, nome: 'Ada', nivel: 5, guilda: 'mapas' }
```

```notes
1 = "Toda linha `type` é apagada. Só o corpo da função e as linhas `const` e `console.log` rodam."
3 = "`Pick` guarda `id` e `nome` e mais nada."
4 = "`Omit` tira o `id`: um jogador novo ainda não tem."
7 = "`Readonly` faz o `tsc` recusar escritas em `jogador` dentro da função."
```

## derivados.ts

```typescript
async function carregarJogador(id: number, comGuilda: boolean) {
  return { id, nome: "Ada", guilda: comGuilda ? "mapas" : null };
}

type Carregado = Awaited<ReturnType<typeof carregarJogador>>;
type Args = Parameters<typeof carregarJogador>;

const args: Args = [7, true];
const carregado: Carregado = await carregarJogador(...args);
console.log(args);
console.log(carregado);
```

```output
[ 7, true ]
{ id: 7, nome: 'Ada', guilda: 'mapas' }
```

```notes
5 = "`ReturnType` dá a promise e `Awaited` o objeto dentro dela."
9 = "O `await` de topo roda. A anotação é apagada."
```

## incidente-parcial.log

{{quiz:c1-incident-1}}

# Tipos mapeados

- `[K in keyof T]` visita toda chave de `T`.
- O tipo do valor é você quem escolhe.
- `as` renomeia uma chave ou a descarta.

## ideia.md

```md
# Tipos mapeados
- `{ [K in keyof T]: X }` monta um tipo de objeto com as mesmas chaves de `T` e `X` como tipo de cada valor.
- `T[K]` é o tipo da chave `K` em `T`. Reuse-o para manter os tipos de valor originais.
- Um `readonly` ou `?` na frente põe o modificador em toda chave. Um `-` na frente o tira.
- `as` depois da chave a reescreve: um template literal a renomeia, e `never` a descarta.
- Tipos mapeados são a base de `Partial`, `Pick` e `Readonly`. Cada um tem poucas linhas.
- `Readonly` é raso: protege as chaves, não o que os valores guardam. Veja o TS Handbook, "Mapped Types".
```

```notes
2 = "O tipo do valor é qualquer tipo, montado com `K` e `T[K]` se quiser."
4 = "`-readonly` e `-?` são formas válidas."
5 = "`never` como chave nova remove a chave do resultado."
7 = "Um campo array readonly ainda muda por seus métodos, a menos que o tipo seja `readonly string[]`."
```

## mapeado.ts

```typescript
type Estoque = { mapas: number; chaves: number };

type Baixo<T> = { [K in keyof T]: boolean };
type Leitores<T> = {
  [K in keyof T as `ler${Capitalize<string & K>}`]: () => T[K];
};

const estoque: Estoque = { mapas: 4, chaves: 0 };
const baixo: Baixo<Estoque> = { mapas: estoque.mapas < 2, chaves: estoque.chaves < 2 };
const leitor: Leitores<Estoque> = {
  lerMapas: () => estoque.mapas,
  lerChaves: () => estoque.chaves,
};
console.log(baixo);
console.log(leitor.lerChaves());
```

```output
{ mapas: false, chaves: true }
0
```

```notes
1 = "Só tipos, como toda linha `type`. Os objetos literais abaixo são a parte que roda."
3 = "As mesmas chaves de `Estoque`, cada valor um booleano."
5 = "`as` renomeia cada chave: `mapas` vira `lerMapas`."
```

## congelado.ts

```typescript
type Congelado<T> = { readonly [K in keyof T]: T[K] };
type Config = { limite: number; marcas: string[] };

const config: Congelado<Config> = { limite: 3, marcas: ["a"] };
config.marcas.push("b");
config.limite = 4;
```

```output
congelado.ts(6,8): error TS2540: Cannot assign to 'limite' because it is a read-only property.
```

```notes
5 = "Aceito: a chave `marcas` é protegida, mas o array que ela guarda não é."
6 = "Recusado: `limite` é somente leitura."
```

## incidente-raso.log

{{quiz:c2-incident-1}}

# Tipos condicionais e infer

- `A extends B ? X : Y` escolhe um tipo a partir de um teste.
- `infer` dá nome a um pedaço do tipo testado.
- Um condicional sobre uma união roda uma vez por membro.

## ideia.md

```md
# Tipos condicionais e infer
- `T extends U ? X : Y` é `X` quando `T` cabe em `U`, e `Y` caso contrário. Quem decide é o `tsc`, não a execução.
- `infer N` dentro do teste dá nome a um pedaço de `T` e o deixa usável em `X`.
- `ReturnType` e `Awaited` são escritos assim.
- Com um parâmetro de tipo solto, o teste roda para cada membro de uma união e junta os resultados.
- Para testar a união inteira, envolva os dois lados: `[T] extends [U]`.
- Use para perguntas pequenas sobre um tipo. Veja o TS Handbook, "Conditional Types".
```

```notes
3 = "`infer` só aparece depois de `extends`, dentro do teste."
5 = "Um condicional distributivo: `A | B` vira o resultado de `A` junto com o de `B`."
6 = "Os colchetes desligam a distribuição."
```

## condicional.ts

```typescript
type ElementoDe<T> = T extends readonly (infer U)[] ? U : T;
type NomeDe<T> = T extends { nome: infer N } ? N : "nenhum";

function primeiro<T extends readonly unknown[]>(lista: T): ElementoDe<T> | undefined {
  return lista[0] as ElementoDe<T> | undefined;
}

const a: NomeDe<{ nome: "Ada"; nivel: 3 }> = "Ada";
const b: NomeDe<{ nivel: 3 }> = "nenhum";
const c: ElementoDe<number[]> = primeiro([10, 20]) ?? 0;
console.log(a, b, c);
```

```output
Ada nenhum 10
```

```notes
1 = "`infer U` dá nome ao tipo do elemento de um array."
2 = "Um objeto com `nome` dá o tipo dele. Qualquer outro dá o texto `nenhum`."
5 = "O cast é apagado. Ele diz ao `tsc` o que o condicional não resolve dentro da função."
10 = "`ElementoDe<number[]>` é `number`."
```

## distributivo.ts

```typescript
type Embrulho<T> = T extends unknown ? T[] : never;
type Inteiro<T> = [T] extends [unknown] ? T[] : never;

const cada: Embrulho<string | number> = ["a"];
const junto: Inteiro<string | number> = ["a", 1];
const ruim: Embrulho<string | number> = ["a", 1];
```

```output
distributivo.ts(6,7): error TS2322: Type '(string | number)[]' is not assignable to type 'string[] | number[]'.
  Type '(string | number)[]' is not assignable to type 'string[]'.
    Type 'string | number' is not assignable to type 'string'.
      Type 'number' is not assignable to type 'string'.
```

```notes
1 = "`T` está solto, então o teste roda para `string` e para `number` e junta: `string[] | number[]`."
2 = "Entre colchetes, a união é testada de uma vez: `(string | number)[]`."
5 = "Aceito: um array misto é um array da união."
6 = "Recusado: `Embrulho` quer um array só de strings ou só de números."
```

# Template literal types

- Um template literal type monta tipos de string.
- As uniões dentro dele se multiplicam.
- O `infer` pode desmontar uma rota.

## ideia.md

```md
# Template literal types
- Um tipo de string pode ser um template: `` `${A}:${B}` `` é todo texto desse formato.
- Cada união dentro do template se multiplica: duas entidades e duas ações dão quatro nomes.
- Uma função que recebe esse tipo recusa qualquer outra string, então o erro de digitação para no `tsc`.
- Com `infer`, um tipo pode ler uma string: `` `/mapas/:${infer P}` `` captura o que vem depois dos dois pontos.
- `Capitalize`, `Lowercase` e `Uppercase` mudam a caixa de um tipo de string.
- Tipos não existem na execução: uma string montada de uma variável é `string` comum. Veja o TS Handbook, "Template Literal Types".
```

```notes
3 = "`${\"mapa\" | \"pino\"}:criado` dá `mapa:criado` e `pino:criado`."
4 = "O erro aparece na chamada, antes de o programa rodar."
5 = "`infer` captura um pedaço da string, como nos tipos condicionais."
7 = "Um cast ou uma variável `string` contorna a checagem."
```

## rotas.ts

```typescript
type Entidade = "mapa" | "pino";
type Acao = "criado" | "removido";
type NomeEvento = `${Entidade}:${Acao}`;

type Params<S extends string> = S extends `${string}:${infer P}/${infer Resto}`
  ? P | Params<`/${Resto}`>
  : S extends `${string}:${infer P}`
    ? P
    : never;

const contagem: Record<NomeEvento, number> = {
  "mapa:criado": 0,
  "mapa:removido": 0,
  "pino:criado": 0,
  "pino:removido": 0,
};

function emitir(evento: NomeEvento): void {
  contagem[evento] += 1;
}

function montar<R extends string>(rota: R, params: Record<Params<R>, string | number>): string {
  let caminho: string = rota;
  for (const [nome, valor] of Object.entries(params)) {
    caminho = caminho.replace(`:${nome}`, String(valor));
  }
  return caminho;
}

emitir("mapa:criado");
emitir("pino:criado");
emitir("pino:criado");
console.log(contagem);
console.log(montar("/mapas/:id/pinos/:pino", { id: 12, pino: 3 }));
```

```output
{
  'mapa:criado': 1,
  'mapa:removido': 0,
  'pino:criado': 2,
  'pino:removido': 0
}
/mapas/12/pinos/3
```

```notes
3 = "Quatro nomes: as duas uniões multiplicadas."
5 = "`Params` lê uma rota e dá os nomes depois de cada dois pontos."
11 = "`Record<NomeEvento, number>` exige exatamente essas quatro chaves."
23 = "Os únicos nomes de parâmetro permitidos são `id` e `pino`."
24 = "Roda: `Object.entries` lista os pares que foram passados."
```

## eventos.ts

```typescript
type NomeEvento = `${"mapa" | "pino"}:${"criado" | "removido"}`;

function emitir(evento: NomeEvento): void {
  console.log(evento);
}

emitir("pino:removido");
emitir("pino:remover");
emitir("tag:criado");
```

```output
eventos.ts(8,8): error TS2345: Argument of type '"pino:remover"' is not assignable to parameter of type '"mapa:criado" | "mapa:removido" | "pino:criado" | "pino:removido"'.
eventos.ts(9,8): error TS2345: Argument of type '"tag:criado"' is not assignable to parameter of type '"mapa:criado" | "mapa:removido" | "pino:criado" | "pino:removido"'.
```

```notes
8 = "Uma letra a menos: recusado."
9 = "Uma entidade desconhecida: recusado."
```

## incidente-rota.log

{{quiz:c4-incident-1}}

# Extra: tipos legíveis

- Um tipo com nome lê melhor que uma pilha de utilitários.
- Uma `interface` mantém o nome nas mensagens.
- Derive quando poupa trabalho e pare quando esconde o sentido.

## ideia.md

```md
# Extra: tipos legíveis
- Cada utilitário é fácil sozinho. Cinco empilhados numa linha não são, e ninguém diz qual é o resultado.
- Dê nome uma vez a uma combinação útil: `type Ajuste<T> = Partial<Omit<T, "id">>`.
- Uma `interface` com `extends` mantém o nome nas mensagens de erro. Interseções longas e tipos mapeados costumam aparecer por inteiro.
- Use uma `interface` simples para um objeto simples, escrito uma vez e lido muitas.
- Derive só quando o tipo derivado precisa acompanhar a fonte. Um tipo usado uma vez pode ser escrito por extenso.
- O editor mostra a forma final de um tipo quando você passa o mouse.
```

```notes
3 = "Um nome documenta a intenção, e o compilador confere o corpo."
4 = "A mensagem para uma interface a nomeia. Compare com o próximo exemplo."
7 = "Passe o mouse antes de escrever o décimo utilitário em volta de um tipo."
```

## legivel.ts

```typescript
interface Base {
  id: number;
  nome: string;
}

interface Mago extends Base {
  mana: number;
}

type Ajuste<T extends { id: number }> = Partial<Omit<T, "id">>;

function atualizar(mago: Mago, ajuste: Ajuste<Mago>): Mago {
  return { ...mago, ...ajuste };
}

console.log(atualizar({ id: 1, nome: "Ada", mana: 5 }, { mana: 9 }));
```

```output
{ id: 1, nome: 'Ada', mana: 9 }
```

```notes
1 = "Só tipos. O corpo da função e a última linha são a parte que roda."
11 = "Um auxiliar com nome. Todo ponto de uso lê `Ajuste<Mago>`."
```

## mensagem.ts

```typescript
interface Mago {
  id: number;
  mana: number;
}

type Rascunho = Required<Omit<Partial<Mago>, "id">> & { tipo: string };

const a: Mago = { id: 1 };
const b: Rascunho = { mana: 3 };
```

```output
mensagem.ts(8,7): error TS2741: Property 'mana' is missing in type '{ id: number; }' but required in type 'Mago'.
mensagem.ts(9,7): error TS2322: Type '{ mana: number; }' is not assignable to type 'Rascunho'.
  Property 'tipo' is missing in type '{ mana: number; }' but required in type '{ tipo: string; }'.
```

```notes
7 = "Três utilitários e uma interseção numa linha."
8 = "A mensagem nomeia `Mago`."
9 = "A mensagem aponta a parte sem nome `{ tipo: string; }`, não um nome que você escreveu."
```

## armadilha-copia.ts

{{quiz:c5-trap-1}}
