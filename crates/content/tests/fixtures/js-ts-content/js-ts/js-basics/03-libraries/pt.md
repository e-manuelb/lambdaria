+++
title = "Bibliotecas"
npc = "Mestra Nodia"
hello = ["Vamos rodar JavaScript."]
after = "Agora você roda JavaScript."
+++

# Bibliotecas fixadas

- Cada exemplo roda no Node.js fixado.

## api.ts

```typescript
import Fastify from 'fastify';

const app = Fastify();
app.get('/preco/:item', async (pedido) => {
  const { item } = pedido.params as { item: string };
  return { item, preco: 120 };
});

const resposta = await app.inject({ method: 'GET', url: '/preco/espada' });
console.log(resposta.statusCode, resposta.body);
await app.close();
```

```output
200 {"item":"espada","preco":120}
```

## servidor.ts

```typescript
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';

const servidor = createServer((_pedido, resposta) => {
  resposta.end('olá do servidor');
});
servidor.listen(0, '127.0.0.1');
await new Promise((pronto) => servidor.once('listening', pronto));

const { port } = servidor.address() as AddressInfo;
const resposta = await fetch(`http://127.0.0.1:${port}/`);
console.log(resposta.status, await resposta.text());
servidor.closeAllConnections();
servidor.close();
```

```output
200 olá do servidor
```
