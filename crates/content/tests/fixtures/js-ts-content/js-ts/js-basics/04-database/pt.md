+++
title = "Banco de dados"
npc = "Mestra Nodia"
hello = ["Vamos rodar JavaScript."]
after = "Agora você roda JavaScript."
+++

# Banco de dados

- Cada exemplo roda no Node.js fixado.

## banco.ts

```typescript
import pg from 'pg';

const cliente = new pg.Client({ connectionString: process.env.DATABASE_URL });
await cliente.connect();
await cliente.query('CREATE TABLE itens (nome TEXT, preco INT)');
await cliente.query("INSERT INTO itens VALUES ('espada', 120), ('escudo', 80)");
const { rows } = await cliente.query<{ nome: string; preco: number }>(
  'SELECT nome, preco FROM itens ORDER BY preco',
);
for (const { nome, preco } of rows) {
  console.log(nome, preco);
}
await cliente.end();
```

```output
escudo 80
espada 120
```
