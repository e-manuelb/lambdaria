+++
title = "HTTP com o núcleo do Node"
npc = "Mestre Caetano Soleira"
hello = [
  "Entre, a porta está aberta. Todo serviço começa com alguém escutando do lado de dentro.",
  "Hoje você levanta um servidor só com o que o Node traz, lê o que chega e responde sem deixar ninguém esperando.",
]
after = "Bem atendido. Limite o que entra, encerre toda resposta e diga a verdade no código de status."

[techniques.cap-the-request-body]
name = "Limite o tamanho do corpo"
desc = "O corpo de uma requisição vem em pedaços, do tamanho que o cliente quiser. Conte os bytes enquanto lê e responda 413 quando passar do limite."

[techniques.always-end-the-response]
name = "Sempre encerre a resposta"
desc = "Sem `res.end`, o cliente espera até desistir. Todo caminho do handler, inclusive o de erro, precisa terminar a resposta."

[techniques.one-error-handler-with-real-status]
name = "Um só tratador de erros, status de verdade"
desc = "Concentre o `catch` num lugar e responda com o código certo: 4xx quando o pedido está errado, 500 quando o erro é seu, sem vazar detalhes."
+++

# Um servidor em poucas linhas

- `createServer` recebe uma função que roda a cada requisição.
- `listen(0, "127.0.0.1")` pede uma porta livre só na própria máquina.
- `server.close` para de aceitar conexões.

## ideia.md

```md
# Um servidor em poucas linhas
- `node:http` já vem com o Node. `createServer(handler)` chama o handler com `req` (o que chegou) e `res` (o que você devolve).
- `listen(0, "127.0.0.1")` deixa o sistema escolher uma porta livre e só aceita conexões locais. `server.address()` diz qual foi.
- `res.end(texto)` envia e termina a resposta.
- `fetch`, também embutido, faz o papel do cliente.
- `server.close()` para de aceitar conexões novas. Sem isso, o processo continua de pé.
- Compare com as rotas em Axum de `crates/server/src/content/routes.rs`, do Lambdaria, e veja o cliente em `tools/dev/chat-bot.mjs`.
- Veja a documentação do Node.js, "HTTP" e "Anatomy of an HTTP Transaction".
```

```notes
3 = "Porta 0 evita conflito entre testes."
4 = "`end` envia e fecha a resposta."
6 = "Fechar libera o processo."
```

## ola_servidor.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const servidor = createServer((req, res) => {
  res.end(`olá, ${req.method} ${req.url}`);
});
await new Promise<void>((ok) => servidor.listen(0, "127.0.0.1", ok));
const { port } = servidor.address() as AddressInfo;

const resposta = await fetch(`http://127.0.0.1:${port}/mesa`);
console.log(resposta.status, await resposta.text());
servidor.close();
```

```output
200 olá, GET /mesa
```

```notes
2 = "Só um tipo: some antes de rodar."
7 = "`listen` é por callback; embrulhe numa promise."
12 = "Sem `close`, o programa não termina."
```

# Corpos como streams

- O corpo da requisição chega em pedaços.
- Conte os bytes e imponha um limite.
- Passou do limite: responda 413.

## ideia.md

```md
# Corpos como streams
- `req` é um stream de leitura: o corpo chega em pedaços, e `for await` os entrega um a um.
- `res` é um stream de escrita: `res.write` manda um pedaço e `res.end` termina.
- O cliente decide o tamanho do corpo. Sem limite, um só pedido pode ocupar toda a memória.
- Conte os bytes e pare de guardar quando passar do teto. Continuar lendo e descartando mantém a conexão em ordem.
- `JSON.parse` lança em texto ruim: trate isso como erro do cliente.
- O cabeçalho `content-length` ajuda a recusar cedo, mas pode faltar ou mentir. Ausente, é `undefined`, e `Number(undefined)` dá `NaN`.
```

```notes
2 = "Cada volta do laço é um pedaço."
4 = "O tamanho vem de fora."
5 = "Guarde só até o teto."
7 = "Dica, não garantia."
```

## ler_corpo.ts

```typescript
import { createServer, type IncomingMessage } from "node:http";
import type { AddressInfo } from "node:net";

const TETO = 64;
async function lerCorpo(req: IncomingMessage): Promise<string | null> {
  const pedacos: Buffer[] = [];
  let total = 0;
  for await (const pedaco of req as AsyncIterable<Buffer>) {
    total += pedaco.length;
    if (total <= TETO) pedacos.push(pedaco);
  }
  return total <= TETO ? Buffer.concat(pedacos).toString() : null;
}

const servidor = createServer(async (req, res) => {
  const corpo = await lerCorpo(req);
  if (corpo === null) res.statusCode = 413;
  res.end(corpo ?? "grande demais");
});
await new Promise<void>((ok) => servidor.listen(0, "127.0.0.1", ok));
const { port } = servidor.address() as AddressInfo;

for (const body of ["pão e café", "x".repeat(500)]) {
  const r = await fetch(`http://127.0.0.1:${port}`, { method: "POST", body });
  console.log(r.status, await r.text());
}
servidor.close();
```

```output
200 pão e café
413 grande demais
```

```notes
8 = "`req` é iterável: um pedaço por volta."
10 = "Acima do teto, nada mais é guardado."
17 = "413: conteúdo grande demais."
```

## incidente_memoria.log

{{quiz:c2-incident-1}}

# Status, cabeçalhos e rotas à mão

- O código de status diz o que aconteceu.
- `Content-Type` diz o que é o corpo.
- Sem framework, o roteamento é um `if`.

## ideia.md

```md
# Status, cabeçalhos e rotas à mão
- 2xx deu certo, 4xx o pedido está errado, 5xx o servidor falhou.
- `res.writeHead(status, cabeçalhos)` manda a linha de status e os cabeçalhos antes do corpo.
- Depois que o corpo começa, o status não muda mais.
- `Content-Type: application/json` avisa o cliente de como ler o corpo.
- Rota desconhecida é 404. Método errado numa rota que existe é 405, com o cabeçalho `Allow`. Já `Accept` vem no pedido e fala de formatos.
- Todo caminho precisa de `res.end`, senão o cliente fica esperando.
- Veja a MDN, "HTTP response status codes".
```

```notes
3 = "Status primeiro, corpo depois."
6 = "404 e 405 dizem coisas diferentes."
7 = "Vale para cada `if`."
```

## rotas.ts

```typescript
import { createServer, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";

function enviar(res: ServerResponse, status: number, dado: unknown): void {
  res.writeHead(status, { "content-type": "application/json" });
  res.end(JSON.stringify(dado));
}
const servidor = createServer((req, res) => {
  if (req.url !== "/sinos") return enviar(res, 404, { erro: "não existe" });
  if (req.method !== "GET") {
    res.setHeader("allow", "GET");
    return enviar(res, 405, { erro: "método não aceito" });
  }
  enviar(res, 200, { sinos: 3 });
});
await new Promise<void>((ok) => servidor.listen(0, "127.0.0.1", ok));
const { port } = servidor.address() as AddressInfo;

const casos = [["GET", "/sinos"], ["DELETE", "/sinos"], ["GET", "/nada"]];
for (const [method, caminho] of casos) {
  const r = await fetch(`http://127.0.0.1:${port}${caminho}`, { method });
  console.log(r.status, r.headers.get("allow"), await r.text());
}
servidor.close();
```

```output
200 null {"sinos":3}
405 GET {"erro":"método não aceito"}
404 null {"erro":"não existe"}
```

```notes
5 = "Cabeçalhos e status de uma vez."
9 = "`return` garante uma só resposta por pedido."
11 = "405 informa o que é aceito."
```

## armadilha_estoque.ts

{{quiz:c3-trap-1}}

## incidente_espera.log

{{quiz:c3-incident-1}}

# O que um framework acrescenta

- Tabela de rotas no lugar de `if`s.
- Um só lugar trata os erros.
- Validação, serialização e testes vêm prontos.

## ideia.md

```md
# O que um framework acrescenta
- Com poucas rotas, o `if` resolve. Com dezenas, cada uma repete leitura do corpo, validação, JSON e tratamento de erro.
- Uma tabela de rotas mais um `catch` único já é um começo de framework.
- O `catch` separa o que é erro do cliente (4xx) do que é falha sua (500).
- A mensagem de um erro interno vai para o log, nunca para o cliente.
- Um framework como o Fastify traz roteamento, validação, serialização, tratador de erros e testes sem abrir porta.
- Os próximos mestres usam essas peças.
```

```notes
3 = "Menos repetição, menos esquecimento."
5 = "Detalhe interno não sai do servidor."
```

## sem_framework.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

class ErroDoPedido extends Error {
  status = 400;
}
type Rota = (busca: URLSearchParams) => unknown;
const rotas = new Map<string, Rota>([
  ["GET /dobro", (busca) => {
    const n = Number(busca.get("n"));
    if (!Number.isInteger(n)) throw new ErroDoPedido("n deve ser inteiro");
    return { dobro: n * 2 };
  }],
  ["GET /quebra", () => JSON.parse("{")],
]);
const servidor = createServer((req, res) => {
  const url = new URL(req.url ?? "/", "http://local");
  try {
    const rota = rotas.get(`${req.method} ${url.pathname}`);
    if (!rota) return res.writeHead(404).end("não existe");
    res.end(JSON.stringify(rota(url.searchParams)));
  } catch (e) {
    const seu = e instanceof ErroDoPedido;
    res.writeHead(seu ? e.status : 500).end(seu ? e.message : "erro interno");
  }
});
await new Promise<void>((ok) => servidor.listen(0, "127.0.0.1", ok));
const { port } = servidor.address() as AddressInfo;
for (const caminho of ["/dobro?n=21", "/dobro?n=oi", "/quebra"]) {
  const r = await fetch(`http://127.0.0.1:${port}${caminho}`);
  console.log(r.status, await r.text());
}
servidor.close();
```

```output
200 {"dobro":42}
400 n deve ser inteiro
500 erro interno
```

```notes
14 = "Falha de programação, simulada."
21 = "A rota só devolve dados."
24 = "Só o erro do cliente mostra a mensagem."
```

# Extra: keep-alive e o fechamento

- Conexões ficam abertas para o próximo pedido.
- `close` espera os pedidos em andamento.
- `closeAllConnections` corta o que sobrou.

## ideia.md

```md
# Extra: keep-alive e o fechamento
- No HTTP/1.1 a conexão fica aberta depois da resposta, para o próximo pedido usar. Isso é keep-alive.
- `server.close(cb)` para de aceitar conexões novas, fecha as ociosas e só chama `cb` quando as ocupadas terminam.
- Um pedido sem resposta segura o fechamento para sempre.
- `server.closeAllConnections()` derruba todas, ocupadas ou não: é o último recurso, depois de um prazo.
- `server.closeIdleConnections()` fecha só as ociosas.
- Veja a documentação do Node.js, "HTTP".
```

```notes
3 = "Ocupadas seguram o `close`."
5 = "Corta no meio: use um prazo antes."
```

## fechar.ts

```typescript
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";

const servidor = createServer((req, res) => {
  if (req.url === "/rapida") res.end("feito");
});
await new Promise<void>((ok) => servidor.listen(0, "127.0.0.1", ok));
const { port } = servidor.address() as AddressInfo;
console.log(await (await fetch(`http://127.0.0.1:${port}/rapida`)).text());

const chegou = new Promise((ok) => servidor.once("request", ok));
const presa = fetch(`http://127.0.0.1:${port}/presa`).catch(() => "cortada");
await chegou;
servidor.close(() => console.log("fechado"));
setTimeout(() => {
  console.log("prazo esgotado");
  servidor.closeAllConnections();
}, 200);
console.log(await presa);
```

```output
feito
prazo esgotado
fechado
cortada
```

```notes
5 = "A rota `/presa` nunca responde."
14 = "O `close` fica esperando."
17 = "O prazo corta o que sobrou."
```

## incidente_deploy.log

{{quiz:c5-incident-1}}
