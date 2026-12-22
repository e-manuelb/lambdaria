+++
title = "Rotas e schemas no Fastify"
npc = "Mestra Delfina Rotas"
hello = [
  "Bem-vindo ao balcão. Aqui cada pedido tem um formulário, e o que não couber nele nem passa da porta.",
  "Hoje você declara o que entra e o que sai de cada rota, e testa tudo sem abrir porta nenhuma.",
]
after = "Tudo conferido. Declare a entrada, declare a saída e prove as rotas com `inject`."

[techniques.validate-with-a-route-schema]
name = "Valide com o schema da rota"
desc = "Declare corpo, parâmetros e query em JSON Schema na própria rota. O Fastify recusa com 400 antes de o seu handler rodar."

[techniques.filter-output-with-a-response-schema]
name = "Um schema de resposta filtra campos a mais"
desc = "Só os campos declarados em `response` saem do servidor. Um hash de senha que o banco devolveu fica de fora."

[techniques.test-routes-with-inject]
name = "Teste rotas com `inject()`"
desc = "`app.inject()` faz um pedido dentro do processo, sem porta nem rede. O teste fica rápido e não disputa portas."
+++

# Uma aplicação Fastify

- Cada rota tem método, caminho e handler.
- O valor devolvido vira a resposta.
- `inject` testa sem abrir porta.

## ideia.md

```md
# Uma aplicação Fastify
- `const app = Fastify()` cria a aplicação. `app.get`, `app.post` e `app.route({ method, url, handler })` registram rotas.
- `/caixas/:id` declara um parâmetro, lido em `req.params`. A query fica em `req.query`.
- Devolva um objeto e o Fastify o envia como JSON, com status 200. `reply.code(201)` muda o status.
- `app.inject({ method, url, payload })` faz o pedido dentro do processo e devolve a resposta.
- Para escutar de verdade, `await app.listen({ port, host })`. Já `app.ready()` só carrega os plugins.
- Veja a documentação do Fastify, "Routes" e "Testing".
- Compare com os extratores e rejeições do Axum em `crates/server/src/content/routes.rs`.
```

```notes
3 = "O parâmetro chega como texto."
5 = "Sem porta, sem rede."
```

## primeira_rota.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
app.get<{ Params: { id: string } }>("/caixas/:id", async (req) => {
  return { id: req.params.id, peso: 12 };
});
app.post("/caixas", async (_req, reply) => {
  reply.code(201);
  return { criada: true };
});
const uma = await app.inject({ url: "/caixas/7" });
console.log(uma.statusCode, uma.body);
const nova = await app.inject({ method: "POST", url: "/caixas" });
console.log(nova.statusCode, nova.json());
```

```output
200 {"id":"7","peso":12}
201 { criada: true }
```

```notes
4 = "O genérico é só tipo: some antes de rodar."
8 = "`reply.code` troca o status."
11 = "`inject` devolve status e corpo."
```

# Validação da entrada

- O schema da rota descreve a entrada.
- Entrada fora dele vira 400.
- O handler só vê dados conferidos.

## ideia.md

```md
# Validação da entrada
- `schema: { params, querystring, body }` usa JSON Schema.
- `required` lista o que não pode faltar, e `type`, `minimum`, `maximum` e `maxLength` limitam cada valor.
- Se não bater, o Fastify responde 400 com `error` e `message`, sem chamar o handler.
- Por padrão ele converte textos para o tipo pedido: `"3"` vira `3` quando o schema diz `integer`.
- Com `additionalProperties: false`, por padrão os campos a mais são removidos, sem erro.
- Veja a documentação do Fastify, "Validation and Serialization".
```

```notes
4 = "O 400 sai antes do handler."
6 = "Remover não é recusar."
```

## validar.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
const body = {
  type: "object",
  required: ["nome", "quantos"],
  additionalProperties: false,
  properties: {
    nome: { type: "string", minLength: 1 },
    quantos: { type: "integer", minimum: 1 },
  },
};
app.post("/pedidos", { schema: { body } }, async (req) => req.body);

for (const payload of [
  { nome: "farinha", quantos: "3", cupom: "x" },
  { nome: "farinha", quantos: 0 },
  { quantos: 1 },
]) {
  const r = await app.inject({ method: "POST", url: "/pedidos", payload });
  console.log(r.statusCode, r.json().message ?? r.body);
}
```

```output
200 {"nome":"farinha","quantos":3}
400 body/quantos must be >= 1
400 body must have required property 'nome'
```

```notes
6 = "Campos obrigatórios."
7 = "Campos fora da lista caem fora."
13 = "O handler só roda se o corpo passar."
```

## incidente_campo.log

{{quiz:c2-incident-1}}

# O que sai do servidor

- `response` declara o formato da saída.
- Campos não declarados são descartados.
- A serialização fica mais rápida.

## ideia.md

```md
# O que sai do servidor
- `schema: { response: { 200: ... } }` descreve a resposta de cada status.
- O Fastify monta o JSON a partir do schema, então só saem as propriedades declaradas.
- Um campo `required` que falta no objeto vira erro 500, não uma resposta incompleta.
- Sem schema, o objeto inteiro é serializado, inclusive o que você não queria mostrar, como o hash da `senha`.
- Um `2xx` no lugar do número vale para todos os status de sucesso.
- Veja a documentação do Fastify, "Validation and Serialization".
```

```notes
3 = "A lista é de permissão."
5 = "Sem schema, vaza o que houver."
```

## saida.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
const carteira = { apelido: "Bia", pontos: 40, anotacao: "uso interno" };
const response = {
  200: {
    type: "object",
    required: ["apelido"],
    properties: { apelido: { type: "string" }, pontos: { type: "integer" } },
  },
};
app.get("/carteira", { schema: { response } }, async () => carteira);
app.get("/quebrada", { schema: { response } }, async () => ({ pontos: 1 }));

for (const url of ["/carteira", "/quebrada"]) {
  const r = await app.inject({ url });
  console.log(r.statusCode, r.body);
}
```

```output
200 {"apelido":"Bia","pontos":40}
500 {"statusCode":500,"error":"Internal Server Error","message":"\"apelido\" is required!"}
```

```notes
9 = "`anotacao` não está aqui, então não sai."
13 = "Falta um obrigatório: 500."
```

## armadilha_perfil.ts

{{quiz:c3-trap-1}}

## incidente_sumiu.log

{{quiz:c3-incident-1}}

# Plugins, hooks e erros

- Um plugin isola rotas e hooks.
- Hooks rodam em pontos do ciclo.
- Um tratador de erros responde por todos.

## ideia.md

```md
# Plugins, hooks e erros
- `app.register(plugin, { prefix })` cria um contexto filho: hooks e decorações dele não valem fora.
- `onRequest` roda antes de ler o corpo, ótimo para autenticar. `preHandler` roda depois da validação.
- Um hook que responde com `return reply.code(401).send(...)` encerra o ciclo ali.
- `app.setErrorHandler` recebe o que rotas e hooks lançam. `error.statusCode` diz se é do cliente.
- Em 500, registre o erro e devolva um texto genérico.
- O tratador padrão do Fastify manda a mensagem do erro ao cliente, mesmo em 500.
- Veja a documentação do Fastify, "Plugins", "Hooks" e "Errors".
```

```notes
2 = "O filho não vaza para o pai."
5 = "Um só lugar para os erros."
7 = "Cuidado com o padrão."
```

## ganchos.ts

```typescript
import Fastify, { type FastifyError } from "fastify";

const app = Fastify();
app.setErrorHandler((erro: FastifyError, _req, reply) => {
  const status = erro.statusCode ?? 500;
  if (status >= 500) console.log("log:", erro.message);
  return reply.code(status).send({ erro: status >= 500 ? "erro interno" : erro.message });
});
app.register(async (cofre) => {
  cofre.addHook("onRequest", async (req, reply) => {
    if (req.headers.chave !== "abre") return reply.code(401).send({ erro: "sem chave" });
  });
  cofre.get("/ouro", async () => ({ barras: 2 }));
  cofre.get("/falha", async () => { throw new Error("disco cheio"); });
});
app.get("/praca", async () => ({ aberta: true }));

for (const [url, chave] of [["/praca", ""], ["/ouro", ""], ["/ouro", "abre"], ["/falha", "abre"]]) {
  const r = await app.inject({ url, headers: { chave } });
  console.log(url, r.statusCode, r.body);
}
```

```output
/praca 200 {"aberta":true}
/ouro 401 {"erro":"sem chave"}
/ouro 200 {"barras":2}
log: disco cheio
/falha 500 {"erro":"erro interno"}
```

```notes
4 = "Um só lugar para os erros."
10 = "O hook vale só dentro do plugin."
16 = "Fora do plugin, sem chave."
```

## incidente_tratador.log

{{quiz:c4-incident-1}}

# Extra: tipos nas rotas

- O genérico da rota tipa `req`.
- Tipo não valida nada em execução.
- Zod pode conferir além do JSON Schema.

## ideia.md

```md
# Extra: tipos nas rotas
- `app.post<{ Body: Carga }>` faz o `tsc` conhecer `req.body`. O tipo some antes de rodar.
- Quem confere em execução é o schema. Mantenha os dois de acordo.
- Zod cria o validador e o tipo de um só lugar, útil fora das rotas, como em variáveis de ambiente.
- Nas rotas, o JSON Schema é o caminho do próprio Fastify, e também serializa.
- Veja a documentação do Fastify, "TypeScript".
```

```notes
2 = "O tipo só existe para o compilador."
3 = "Conferir e tipar juntos."
```

## tipada.ts

```typescript
import Fastify from "fastify";

type Carga = { volumes: number[] };
const app = Fastify();
app.post<{ Body: Carga }>("/carga", async (req) => {
  return { total: req.body.volumes.reduce((a, b) => a + b, 0) };
});
const r = await app.inject({
  method: "POST",
  url: "/carga",
  payload: { volumes: ["4", "5"] },
});
console.log(r.statusCode, r.body);
```

```output
200 {"total":"045"}
```

```notes
3 = "Só um tipo."
6 = "Sem schema, textos se somam como textos."
```
