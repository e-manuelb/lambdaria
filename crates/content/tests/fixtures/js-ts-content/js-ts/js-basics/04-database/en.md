+++
title = "Database"
npc = "Master Nodia"
hello = ["Let's run JavaScript."]
after = "Now you run JavaScript."
+++

# Database

- Each example runs on the pinned Node.js.

## bank.ts

```typescript
import pg from 'pg';

const client = new pg.Client({ connectionString: process.env.DATABASE_URL });
await client.connect();
await client.query('CREATE TABLE items (name TEXT, price INT)');
await client.query("INSERT INTO items VALUES ('sword', 120), ('shield', 80)");
const { rows } = await client.query<{ name: string; price: number }>(
  'SELECT name, price FROM items ORDER BY price',
);
for (const { name, price } of rows) {
  console.log(name, price);
}
await client.end();
```

```output
shield 80
sword 120
```
