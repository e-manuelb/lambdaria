+++
title = "Libraries"
npc = "Master Nodia"
hello = ["Let's run JavaScript."]
after = "Now you run JavaScript."
+++

# Pinned libraries

- Each example runs on the pinned Node.js.

## api.ts

```typescript
import Fastify from 'fastify';

const app = Fastify();
app.get('/price/:item', async (request) => {
  const { item } = request.params as { item: string };
  return { item, price: 120 };
});

const response = await app.inject({ method: 'GET', url: '/price/sword' });
console.log(response.statusCode, response.body);
await app.close();
```

```output
200 {"item":"sword","price":120}
```

## server.ts

```typescript
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';

const server = createServer((_request, response) => {
  response.end('hello from the server');
});
server.listen(0, '127.0.0.1');
await new Promise((ready) => server.once('listening', ready));

const { port } = server.address() as AddressInfo;
const response = await fetch(`http://127.0.0.1:${port}/`);
console.log(response.status, await response.text());
server.closeAllConnections();
server.close();
```

```output
200 hello from the server
```
