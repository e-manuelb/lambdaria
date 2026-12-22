+++
title = "WebSockets e operação"
npc = "Mestra Silvana Farol"
hello = [
  "Suba. Daqui do farol a gente fala com muitos barcos ao mesmo tempo, e nem todos respondem.",
  "Hoje a conversa fica aberta: você cuida dos lentos, dos mudos, do que vai para o diário e da hora de fechar.",
]
after = "Luz acesa e diário limpo. Corte quem ficou para trás, esconda os segredos e drene antes de sair."

[techniques.drop-clients-that-fall-behind]
name = "Derrube quem fica para trás"
desc = "Antes de enviar, veja `bufferedAmount`. Quem acumulou demais é desconectado em vez de inchar a memória."

[techniques.drain-on-shutdown]
name = "Drene antes de desligar"
desc = "No `SIGTERM`, pare de aceitar, espere o que está em andamento, com prazo, e feche o pool por último."

[techniques.redact-secrets-from-logs]
name = "Apague segredos do log"
desc = "Configure `redact` para os campos com senha e token. O log diz o que houve sem entregar a chave."
+++

# Um servidor WebSocket

- A conexão fica aberta nos dois sentidos.
- `ws` é o servidor, o cliente vem no Node.
- Mensagens costumam ser JSON.

## ideia.md

```md
# Um servidor WebSocket
- `new WebSocketServer({ port: 0, host: "127.0.0.1" })` abre o servidor. `wss.address()` diz a porta.
- O evento `connection` entrega um socket por cliente.
- `ws.on("message", (dados) => ...)` recebe um `Buffer`, e `ws.send(texto)` responde.
- O socket envia com `send`. Não há `write` como no `res` do HTTP.
- `new WebSocket(url)` é global no Node, com `onopen` e `onmessage`, como no navegador.
- Trate a mensagem como entrada não confiável: `JSON.parse` pode lançar.
- Veja o README do `ws`, "Usage examples".
- Veja `tools/dev/chat-bot.mjs`, um cliente WebSocket. Compare com `crates/server/src/ws.rs`, `room.rs` e `limit.rs`.
```

```notes
3 = "Um socket por cliente."
7 = "Pode lançar."
```

## eco.ts

```typescript
import { WebSocketServer } from "ws";

const wss = new WebSocketServer({ port: 0, host: "127.0.0.1" });
wss.on("connection", (ws) => {
  ws.on("message", (dados) => {
    const { nome } = JSON.parse(String(dados)) as { nome: string };
    ws.send(JSON.stringify({ ola: nome }));
  });
});
wss.on("listening", () => {
  const { port } = wss.address() as { port: number };
  const cliente = new WebSocket(`ws://127.0.0.1:${port}`);
  cliente.onopen = () => cliente.send(JSON.stringify({ nome: "Nina" }));
  cliente.onmessage = (e) => {
    console.log(e.data);
    cliente.close();
    wss.close();
  };
});
```

```output
{"ola":"Nina"}
```

```notes
6 = "`dados` é um `Buffer`."
12 = "O cliente global do Node."
```

# Avisar a sala

- Envie a quem está aberto.
- `bufferedAmount` é o que ainda não saiu.
- Derrube quem acumula.

## ideia.md

```md
# Avisar a sala
- Uma sala é um `Set` de sockets. Apague o socket no evento `close`.
- Só envie se `ws.readyState === ws.OPEN`.
- `send` não bloqueia: o que a rede não levou fica na memória do processo.
- `bufferedAmount` diz quantos bytes esperam para sair naquele socket.
- Acima de um limite, chame `ws.terminate()`, que corta sem despedida.
- Quem caiu pode reconectar e pedir o estado atual.
- Veja o README do `ws`, "Usage examples".
```

```notes
4 = "A rede lenta vira memória."
6 = "Corte seco."
```

## sala.ts

```typescript
type Socket = {
  nome: string;
  bufferedAmount: number;
  send(m: string): void;
  terminate(): void;
};
const LIMITE = 1_000;
const falso = (nome: string, parado: number): Socket => ({
  nome,
  bufferedAmount: parado,
  send: (m) => console.log(nome, "recebe", m),
  terminate: () => console.log(nome, "cortado"),
});
const sala = new Set([falso("ana", 0), falso("beto", 5_000), falso("cida", 20)]);

function avisar(m: string) {
  for (const s of sala) {
    if (s.bufferedAmount > LIMITE) {
      s.terminate();
      sala.delete(s);
    } else s.send(m);
  }
}
avisar("maré alta");
console.log(sala.size);
```

```output
ana recebe maré alta
beto cortado
cida recebe maré alta
2
```

```notes
7 = "O teto de bytes presos."
19 = "Corta e tira da sala."
```

## incidente_lento.log

{{quiz:c2-incident-1}}

# Quem sumiu

- Uma conexão morta pode não avisar.
- Mande `ping` e espere o `pong`.
- Sem resposta, corte.

## ideia.md

```md
# Quem sumiu
- Se o cabo cai, o servidor pode não receber `close` por muito tempo.
- A cada intervalo, marque o socket como mudo e mande `ws.ping()`.
- O cliente responde `pong` sozinho, e o `pong` marca o socket como vivo.
- Na volta seguinte, quem continua mudo leva `terminate()`.
- Ao fechar o servidor, pare o intervalo, senão o processo não termina.
- Veja o README do `ws`, "How to detect and close broken connections".
```

```notes
3 = "Marque, pergunte e espere."
6 = "O relógio segura o processo."
```

## batimento.ts

```typescript
import { WebSocketServer, WebSocket } from "ws";

const wss = new WebSocketServer({ port: 0, host: "127.0.0.1" });
const vivos = new WeakSet<WebSocket>();
wss.on("connection", (ws) => {
  vivos.add(ws);
  ws.on("pong", () => vivos.add(ws));
  ws.on("close", () => console.log("fechou, restam", wss.clients.size));
});
const ronda = setInterval(() => {
  for (const ws of wss.clients) {
    if (!vivos.has(ws)) {
      ws.terminate();
      clearInterval(ronda);
      wss.close();
      continue;
    }
    vivos.delete(ws);
    ws.ping();
  }
}, 100);
wss.on("listening", () => {
  const { port } = wss.address() as { port: number };
  new WebSocket(`ws://127.0.0.1:${port}`, { autoPong: false });
});
```

```output
fechou, restam 0
```

```notes
12 = "Ficou mudo desde a ronda anterior."
24 = "Um cliente que não responde."
```

## incidente_fantasma.log

{{quiz:c3-incident-1}}

# Diário e limite de pedidos

- O Fastify registra com `pino`.
- `redact` esconde campos.
- Um limite contém o excesso.

## ideia.md

```md
# Diário e limite de pedidos
- `Fastify({ logger: true })` liga o `pino`: uma linha JSON por evento.
- Use `req.log` para que a linha leve o `reqId` do pedido.
- `logger: { redact: [...] }` troca os valores dos caminhos listados por `[Redacted]`.
- Cabeçalhos como `authorization` e `cookie` são segredos.
- `@fastify/rate-limit` recebe `max` e `timeWindow` e responde 429 ao exceder.
- O contador padrão fica na memória de um processo só.
- Veja a documentação do Fastify, "Logging", e o README do `@fastify/rate-limit`.
```

```notes
4 = "Caminho por caminho."
7 = "Cada instância conta à parte."
```

## diario.ts

```typescript
import Fastify from "fastify";
import rateLimit from "@fastify/rate-limit";

const app = Fastify({
  logger: {
    level: "warn",
    base: null,
    timestamp: false,
    redact: ["cabecalhos.authorization"],
    stream: { write: (linha: string) => process.stdout.write(linha) },
  },
});
await app.register(rateLimit, { max: 2, timeWindow: "1 minute" });
app.get("/sinal", async (req) => {
  req.log.warn({ cabecalhos: { authorization: req.headers.authorization } }, "pedido");
  return "ok";
});
for (let i = 0; i < 3; i++) {
  const r = await app.inject({ url: "/sinal", headers: { authorization: "Bearer s3gr3do" } });
  console.log(r.statusCode);
}
```

```output
{"level":40,"reqId":"req-1","cabecalhos":{"authorization":"[Redacted]"},"msg":"pedido"}
200
{"level":40,"reqId":"req-2","cabecalhos":{"authorization":"[Redacted]"},"msg":"pedido"}
200
429
```

```notes
9 = "O token sai mascarado."
13 = "Duas por minuto."
```

## armadilha_log.ts

{{quiz:c4-trap-1}}

# Extra: desligar direito

- `SIGTERM` pede para sair.
- Pare de aceitar e drene.
- Feche o banco por último.

## ideia.md

```md
# Extra: desligar direito
- Orquestradores mandam `SIGTERM` e, depois de um prazo, matam o processo.
- `process.once("SIGTERM", ...)` troca a saída imediata por uma limpeza sua.
- `await app.close()` para de aceitar e espera os pedidos em andamento.
- Uma conexão keep-alive que respondeu depois do `close` ainda segura o processo: mande `connection: close`.
- Feche os sockets WebSocket com um código, como 1001, e depois o pool do banco.
- Tenha um prazo próprio, menor que o do orquestrador.
- Veja a documentação do Node.js, "Process".
```

```notes
3 = "Sem isto, o processo morre já."
6 = "Ordem: entrada antes, banco depois."
```

## saida_limpa.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
app.get("/lento", async () => {
  await new Promise((r) => setTimeout(r, 100));
  console.log("respondendo");
  return "entregue";
});
let saindo = false;
app.addHook("onSend", async (_req, reply, corpo) => {
  if (saindo) reply.header("connection", "close");
  return corpo;
});
app.addHook("onClose", async () => console.log("pool fechado"));
process.once("SIGTERM", async () => {
  saindo = true;
  console.log("saindo");
  await app.close();
  console.log("adeus:", await pedido);
});
const url = await app.listen({ port: 0, host: "127.0.0.1" });
const pedido = fetch(`${url}/lento`).then((r) => r.text());
setTimeout(() => process.kill(process.pid, "SIGTERM"), 30);
await pedido;
```

```output
saindo
respondendo
pool fechado
adeus: entregue
```

```notes
11 = "Sem isto, o keep-alive segura a saída."
14 = "Aqui iria o `pool.end()`."
```

## incidente_saida.log

{{quiz:c5-incident-1}}
