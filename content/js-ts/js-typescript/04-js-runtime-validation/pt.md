+++
title = "O que os tipos não enxergam"
npc = "Mestre Ilário Penedo"
hello = [
  "Sente-se. Tipo é uma promessa que você faz a si mesmo, e o dado que vem de fora nunca assinou.",
  "Vamos pegar o que chega como texto, conferir na porta e só então dar um tipo a ele.",
]
after = "Bom. Tudo o que vem de fora é unknown até uma checagem dizer o contrário."

[techniques.treat-parsed-json-as-unknown]
name = "Tratar o JSON lido como `unknown`"
desc = "`JSON.parse` devolve `any`, que desliga o verificador para tudo em que encosta. Ponha o resultado numa variável `unknown`, e o compilador exige uma checagem antes de qualquer propriedade ser lida."

[techniques.validate-once-at-the-boundary]
name = "Validar uma vez, na fronteira"
desc = "Cheque o dado onde ele entra no programa (corpo de requisição, variável de ambiente, arquivo) com um schema, e passe o resultado tipado para dentro. Lá dentro os tipos merecem confiança, e nenhuma checagem se repete."

[techniques.brand-ids-that-must-not-mix]
name = "Marcar ids que não podem se misturar"
desc = "Para o verificador, dois ids que são strings são intercambiáveis. Dê uma marca a cada um e crie uma função que confere e fabrica o valor, assim um id de pedido não entra mais onde se espera um id de usuário."
+++

# O dado lido é unknown

- `JSON.parse` devolve `any`, e `any` desliga o verificador.
- Uma função tipada que recebe esse valor leva o que o texto trouxe.
- `unknown` obriga a checar antes de usar.

## ideia.md

```md
# O dado lido é unknown
- `JSON.parse` devolve `any`. Um valor `any` é aceito em qualquer lugar, então um formato errado atravessa o código tipado até quebrar.
- Os tipos são apagados antes da execução. `qtd * preco` multiplica o que estiver lá: um campo ausente dá `NaN`.
- `unknown` aceita qualquer valor, mas não permite nada até ser estreitado com `typeof`, `in` ou uma guarda de tipo.
- Ponha o valor lido numa variável `unknown`, e o compilador pede a checagem.
- Uma guarda `valor is Pedido` precisa checar todos os campos do tipo. A que checa menos é uma mentira.
- Compare `crates/shared/src/protocol.rs`: o serde decodifica `ClientMsg` e recusa o que não cabe.
- Veja o TS Handbook, "Everyday Types".
```

```notes
3 = "Apagados antes da execução: sobram só os dados do texto."
4 = "`unknown` aceita qualquer valor e não deixa sair nada."
6 = "A guarda precisa checar cada campo que promete."
```

## confia.ts

```typescript
type Pedido = { id: string; qtd: number; preco: number };

function total(pedido: Pedido): number {
  return pedido.qtd * pedido.preco;
}

const corpo = JSON.parse('{"id":"a1","qtd":2}');
console.log(total(corpo));
console.log(corpo.preco);
```

```output
NaN
undefined
```

```notes
1 = "Só tipos: apagado quando o Node remove os tipos."
3 = "`: Pedido` e `: number` são apagados. A linha 4 é o JavaScript que roda."
8 = "`NaN`: um número vezes `undefined`."
```

## desconhecido.ts

```typescript
type Pedido = { id: string; qtd: number; preco: number };

const dado: unknown = JSON.parse('{"id":"a1","qtd":2,"preco":5}');
console.log(dado.qtd);

function ehPedido(valor: unknown): valor is Pedido {
  if (typeof valor !== "object" || valor === null) return false;
  return (
    "id" in valor && typeof valor.id === "string" &&
    "qtd" in valor && typeof valor.qtd === "number" &&
    "preco" in valor && typeof valor.preco === "number"
  );
}

if (ehPedido(dado)) {
  console.log(dado.qtd * dado.preco);
}
```

```output
desconhecido.ts(4,13): error TS18046: 'dado' is of type 'unknown'.
```

```notes
3 = "`: unknown` é apagado."
4 = "Ler uma propriedade de `unknown` é recusado."
6 = "`valor is Pedido` é uma promessa que o corpo precisa cumprir."
9 = "Cada teste estreita `valor` mais um campo."
```

## armadilha-json.ts

{{quiz:c1-trap-1}}

## incidente-nan.log

{{quiz:c1-incident-1}}

# Um schema na porta

- Um schema do Zod descreve o formato e o confere em tempo de execução.
- `safeParse` devolve um resultado, `parse` lança.
- `z.infer` dá o tipo a partir do schema.

## ideia.md

```md
# Um schema na porta
- Um schema do Zod (`z.object`, `z.string`, `z.number`) é um valor de execução que confere dados. Versão fixada: Zod 4.6.7.
- `safeParse(x)` devolve `{ success: true, data }` ou `{ success: false, error }`. `parse(x)` devolve o dado ou lança um `ZodError`.
- `error.issues` lista cada problema: `path` diz onde, `message` diz o quê.
- `z.infer<typeof schema>` é o tipo que o schema aceita: tipo e checagem saem de uma definição.
- Um schema de objeto descarta chaves desconhecidas, e `.default(...)` preenche a que faltou.
- Só o `data` do resultado é tipado. A entrada continua sem checagem.
- Veja a documentação do Zod.
```

```notes
3 = "Um só formato de resultado para ramificar, ou um throw."
4 = "`path` é uma lista de chaves."
5 = "Mude o schema e o tipo acompanha."
6 = "Uma chave escrita errada se perde em silêncio."
```

## esquema.ts

```typescript
import { z } from "zod";

const EsquemaPedido = z.object({
  id: z.string(),
  qtd: z.number().int().positive(),
  preco: z.number(),
});
type Pedido = z.infer<typeof EsquemaPedido>;

function total(pedido: Pedido): number {
  return pedido.qtd * pedido.preco;
}

const bom = EsquemaPedido.safeParse(JSON.parse('{"id":"a1","qtd":2,"preco":5}'));
if (bom.success) {
  console.log(total(bom.data));
}
const ruim = EsquemaPedido.safeParse(JSON.parse('{"id":"a1","qtd":"2"}'));
if (!ruim.success) {
  for (const problema of ruim.error.issues) {
    console.log(problema.path.join("."), "->", problema.message);
  }
}
```

```output
10
qtd -> Invalid input: expected number, received string
preco -> Invalid input: expected number, received undefined
```

```notes
3 = "O schema é JavaScript: ele roda a checagem."
8 = "Só tipos: `Pedido` é apagado."
15 = "`success` diz ao TypeScript qual é o resultado."
18 = "`qtd` é texto e `preco` não veio: os dois são relatados."
```

## padroes.ts

```typescript
import { z } from "zod";

const Config = z.object({
  porta: z.number().int(),
  modo: z.enum(["dev", "prod"]).default("dev"),
});

const lido = Config.parse({ porta: 8080, sobra: true });
console.log(lido);

try {
  Config.parse({ porta: "8080" });
} catch (erro) {
  if (erro instanceof z.ZodError) {
    console.log(erro.issues.length, erro.issues[0]?.code);
  }
}
```

```output
{ porta: 8080, modo: 'dev' }
1 invalid_type
```

```notes
5 = "Um `modo` ausente vira `\"dev\"`."
8 = "`sobra` não está no schema, então é descartado."
```

## armadilha-ignorado.ts

{{quiz:c2-trap-1}}

## incidente-descartado.log

{{quiz:c2-incident-1}}

# satisfies e anotações

- Uma anotação fixa o tipo da variável no que você escreveu.
- `satisfies` confere o valor contra um tipo e mantém o tipo mais estreito que ele tem.
- Os dois são apagados: só a checagem muda.

## ideia.md

```md
# `satisfies` e anotações
- `const x: T = valor` confere `valor` com `T`, e depois `x` tem o tipo `T`. O que o valor tinha de mais estreito é esquecido.
- `valor satisfies T` confere do mesmo jeito, mas `x` guarda o tipo que o valor tem. Isso chegou no TypeScript 4.9.
- Num objeto de configuração, `satisfies` dá as duas coisas: um erro de digitação numa chave vira erro, e cada propriedade guarda o seu tipo (string continua string, lista continua lista).
- `satisfies` nunca muda o valor e não deixa rastro em tempo de execução.
- Ele não valida dado de fora: o caso dele é um literal no seu próprio arquivo.
- Veja as notas da versão 4.9 do TypeScript, "The satisfies Operator".
```

```notes
2 = "A anotação diz o que o nome pode guardar, não o que ele guarda."
3 = "A checagem é a mesma, o tipo resultante não."
5 = "Nenhum dos dois existe depois que os tipos são removidos."
```

```panel
kind = "table"
title = "Mesmo valor, dois tipos"
header = ["Escrito como", "Conferido com o tipo", "Tipo de `cores.ok`"]
rows = [
  ["`const cores: Paleta = {...}`", "sim", "`string | number[]`"],
  ["`const cores = {...} satisfies Paleta`", "sim", "`string`"],
]
```

## config.ts

```typescript
type Paleta = Record<"ok" | "aviso" | "falha", string | number[]>;

const cores = {
  ok: "verde",
  aviso: [255, 200, 0],
  falha: "vermelho",
} satisfies Paleta;

console.log(cores.ok.toUpperCase());
console.log(cores.aviso.join(","));
```

```output
VERDE
255,200,0
```

```notes
1 = "Só tipos: a linha é apagada. `Record` faz uma chave para cada nome da união."
7 = "Só tipos: `satisfies Paleta` some, e o objeto fica como foi escrito."
9 = "`cores.ok` é uma `string`, então `toUpperCase` é permitido."
10 = "`cores.aviso` é um `number[]`, então `join` é permitido."
```

## anotacao.ts

```typescript
type Paleta = Record<"ok" | "aviso" | "falha", string | number[]>;

const anotada: Paleta = { ok: "verde", aviso: [255, 200, 0], falha: "vermelho" };
console.log(anotada.ok.toUpperCase());

const erro = { ok: "verde", aviso: [255, 200, 0], falhaa: "vermelho" } satisfies Paleta;
```

```output
anotacao.ts(4,24): error TS2339: Property 'toUpperCase' does not exist on type 'string | number[]'.
  Property 'toUpperCase' does not exist on type 'number[]'.
anotacao.ts(6,51): error TS2561: Object literal may only specify known properties, but 'falhaa' does not exist in type 'Paleta'. Did you mean to write 'falha'?
```

```notes
3 = "A anotação guarda só `string | number[]` para cada chave."
4 = "Por isso um método de string é recusado aqui, embora o valor seja uma string."
6 = "`satisfies` ainda confere as chaves: `falhaa` não está em `Paleta`, e `falha` falta."
```

# Ids que não se misturam

- Dois ids que são strings cabem no lugar um do outro.
- Uma marca é uma etiqueta só de tipo que os diferencia.
- Uma função confere o texto e cria o valor marcado.

## ideia.md

```md
# Ids que não se misturam
- `type IdUsuario = string` é só outro nome para `string`, então qualquer string cabe, até um id de pedido.
- Uma marca põe uma etiqueta: `string & { readonly marca: "IdUsuario" }`. Nenhuma string de verdade tem essa propriedade, então só cabe o valor feito como `IdUsuario`.
- A marca existe só nos tipos. Em tempo de execução o id é uma string comum.
- Uma função cria a marca: confere o texto e usa `as` uma vez. Esse `as` é onde você manda o compilador confiar, então a checagem fica logo acima.
- O Zod marca um schema: `z.string().brand<"IdUsuario">()`.
- Compare, no Rust: uma struct de tupla com um campo, como `struct IdUsuario(String)`, é a mesma ideia.
- Veja o TS Handbook, "Everyday Types" (type assertions).
```

```notes
2 = "Um alias é outro nome, não um tipo novo."
3 = "A etiqueta serve só ao verificador."
5 = "Mantenha a checagem e o `as` juntos."
```

## marca.ts

```typescript
type IdUsuario = string & { readonly marca: "IdUsuario" };
type IdPedido = string & { readonly marca: "IdPedido" };

function idUsuario(bruto: string): IdUsuario {
  if (!bruto.startsWith("u-")) throw new Error(`nao e id de usuario: ${bruto}`);
  return bruto as IdUsuario;
}

function idPedido(bruto: string): IdPedido {
  if (!bruto.startsWith("p-")) throw new Error(`nao e id de pedido: ${bruto}`);
  return bruto as IdPedido;
}

function carregarUsuario(id: IdUsuario): string {
  return `usuario ${id}`;
}

console.log(carregarUsuario(idUsuario("u-17")));
console.log(idPedido("p-9"), typeof idPedido("p-9"));
try {
  idUsuario("p-9");
} catch (erro) {
  console.log(String(erro));
}
```

```output
usuario u-17
p-9 string
Error: nao e id de usuario: p-9
```

```notes
1 = "Só tipos. A marca é apagada: os ids continuam strings comuns."
6 = "`as IdUsuario` também é apagado. A checagem de verdade é o `if` acima."
18 = "Um id marcado é usado como qualquer string."
19 = "`typeof` diz `string`: nada foi acrescentado."
```

## misturar.ts

```typescript
type IdUsuario = string & { readonly marca: "IdUsuario" };
type IdPedido = string & { readonly marca: "IdPedido" };

declare function idPedido(bruto: string): IdPedido;

function carregarUsuario(id: IdUsuario): string {
  return `usuario ${id}`;
}

carregarUsuario(idPedido("p-9"));
carregarUsuario("u-17");
```

```output
misturar.ts(10,17): error TS2345: Argument of type 'IdPedido' is not assignable to parameter of type 'IdUsuario'.
  Type 'IdPedido' is not assignable to type '{ readonly marca: "IdUsuario"; }'.
    Types of property 'marca' are incompatible.
      Type '"IdPedido"' is not assignable to type '"IdUsuario"'.
misturar.ts(11,17): error TS2345: Argument of type 'string' is not assignable to parameter of type 'IdUsuario'.
  Type 'string' is not assignable to type '{ readonly marca: "IdUsuario"; }'.
```

```notes
4 = "`declare` diz que a função existe sem escrever o corpo: é só tipo."
10 = "Um id de pedido no lugar de um id de usuário é recusado."
11 = "Uma string comum também: só a função que cria faz um `IdUsuario`."
```

## incidente-ids.log

{{quiz:c4-incident-1}}

# Mais fundo: onde fica a fronteira

- A fronteira é todo lugar em que dado entra no seu programa.
- Confira ali, uma vez, e passe valores tipados para dentro.
- Variáveis de ambiente são sempre texto.

## ideia.md

```md
# Onde fica a fronteira
- O dado entra num programa em poucos lugares: corpo HTTP, query string, variáveis de ambiente, arquivos, uma linha do banco, uma mensagem de outro serviço.
- Em cada um, o valor é `unknown` até um schema aceitá-lo. Logo depois do schema, o valor tem um tipo de verdade.
- Valide uma vez ali. As funções de dentro recebem o valor tipado e não conferem de novo: confiam nos tipos, porque a porta fez o trabalho.
- Variáveis de ambiente são sempre strings. `z.coerce.number()` converte o texto em número primeiro e depois confere. O valor `"8080"` vira `8080`.
- Uma checagem que falha na fronteira é uma resposta ao remetente (um 400, uma partida recusada), não uma exceção no meio do programa.
- Compare, no Rust do Lambdaria, `crates/shared/src/protocol.rs`: uma mensagem é decodificada em `ClientMsg` quando chega, e o resto do código só enxerga esse tipo.
```

```notes
4 = "Validar duas vezes não é mais seguro, só esconde qual camada é dona da regra."
5 = "Sem a conversão, `PORTA + 1` juntaria texto: `\"80801\"`."
6 = "Quem chamou recebe uma resposta clara, em vez de uma queda várias chamadas depois."
```

```panel
kind = "flow"
title = "Do fio ao código tipado"
steps = ["texto bruto", "`JSON.parse` como `unknown`", "`safeParse` do schema", "`data` tipado", "funções de dentro"]
```

## ambiente.ts

```typescript
import { z } from "zod";

const Amb = z.object({
  PORTA: z.coerce.number().int().min(1).max(65535),
  MODO: z.enum(["dev", "prod"]),
});

const doAmbiente = { PORTA: "8080", MODO: "dev" };
const amb = Amb.parse(doAmbiente);
console.log(amb.PORTA + 1, amb.MODO);
console.log(Amb.safeParse({ PORTA: "oitenta", MODO: "dev" }).success);
```

```output
8081 dev
false
```

```notes
4 = "`coerce` converte o texto primeiro, e só depois as checagens rodam sobre o número."
8 = "Aqui não há tipos: é um objeto comum de JavaScript, e todo valor dele é texto."
10 = "A soma é um número, porque `PORTA` agora é um."
```

## borda.ts

```typescript
import { z } from "zod";

const Corpo = z.object({
  usuario: z.string().brand<"IdUsuario">(),
  qtd: z.number().int().positive(),
});
type DadosCorpo = z.infer<typeof Corpo>;

function preco(pedido: DadosCorpo): number {
  return pedido.qtd * 4;
}

function tratar(bruto: string): string {
  let json: unknown;
  try {
    json = JSON.parse(bruto);
  } catch {
    return "400 nao e json";
  }
  const lido = Corpo.safeParse(json);
  if (!lido.success) return "400 corpo invalido";
  return `200 total ${preco(lido.data)}`;
}

console.log(tratar('{"usuario":"u-1","qtd":3}'));
console.log(tratar('{"usuario":"u-1","qtd":"3"}'));
console.log(tratar("nao e json"));
```

```output
200 total 12
400 corpo invalido
400 nao e json
```

```notes
7 = "`DadosCorpo` é apagado. O `usuario` dele tem a marca."
10 = "`preco` não confere nada: a entrada foi conferida na porta."
14 = "`let json: unknown` ainda não tem valor. A parte `: unknown` é apagada."
22 = "Só `lido.data` segue adiante. O `json` cru fica aqui."
```

## incidente-ambiente.log

{{quiz:c5-incident-1}}
