+++
title = "PostgreSQL com o pg"
npc = "Mestre Honório Poço"
hello = [
  "Chegue mais perto do poço. A água é de todos, e há poucos baldes.",
  "Hoje você pega um balde, usa com cuidado e devolve, e nunca cola texto de estranho dentro da consulta.",
]
after = "Balde devolvido. Parâmetros separados, transação num só cliente e `release` no `finally`."

[techniques.bind-never-concatenate-sql]
name = "Passe parâmetros, nunca concatene SQL"
desc = "Use `$1`, `$2` e a lista de valores. O banco recebe o texto da consulta e os dados em separado."

[techniques.one-client-per-transaction]
name = "Um só cliente para a transação inteira"
desc = "`BEGIN`, as consultas e o `COMMIT` ou `ROLLBACK` vão pelo mesmo cliente tirado do pool."

[techniques.release-clients-in-finally]
name = "Devolva o cliente no `finally`"
desc = "Todo `pool.connect()` pede um `client.release()`, mesmo quando uma consulta lança."

[techniques.parse-bigint-columns-on-purpose]
name = "Converta `bigint` e `numeric` de propósito"
desc = "Eles chegam como texto. Converta onde precisar, com `BigInt` ou `Number` e sabendo o limite."
+++

# Pool e consultas

- O pool guarda conexões prontas.
- `pool.query` pega, usa e devolve.
- A URL vem de `DATABASE_URL`.

## ideia.md

```md
# Pool e consultas
- `pg.Client` é uma conexão só, aberta com `connect()` e fechada com `end()`.
- `pg.Pool` mantém várias, até o limite `max` (10 por padrão), e as reaproveita.
- `pool.query(texto, valores)` pega uma livre, roda e devolve. Serve para consultas soltas.
- O endereço vem de `process.env.DATABASE_URL`, nunca escrito no código.
- O resultado traz `rows`, uma lista de objetos por linha, e `rowCount`.
- `await pool.end()` fecha tudo. Sem isso o processo espera as conexões ociosas.
- Veja a documentação do node-postgres, "Pooling" e "Queries".
- Compare com `crates/server/src/db.rs` e `crates/server/migrations/`, do Lambdaria.
```

```notes
3 = "Várias conexões, um limite."
5 = "Segredo fica no ambiente."
```

## consultar.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE barcos (nome text, remos int)");
const ins = await pool.query("INSERT INTO barcos VALUES ('Ana', 4), ('Lua', 2)");
console.log(ins.rowCount);
const res = await pool.query("SELECT * FROM barcos ORDER BY remos");
console.log(res.rows);
console.log(pool.totalCount, pool.idleCount);
await pool.end();
```

```output
2
[ { nome: 'Lua', remos: 2 }, { nome: 'Ana', remos: 4 } ]
1 1
```

```notes
3 = "O pool não conecta ainda."
6 = "Quantas linhas mudaram."
9 = "Uma conexão, e já livre."
```

# Parâmetros e injeção

- `$1` marca o lugar do valor.
- O valor viaja separado do SQL.
- Nomes de coluna não são parâmetros.

## ideia.md

```md
# Parâmetros e injeção
- Um texto de template com entrada do usuário mistura dado com comando.
- Uma aspa no valor encerra o texto SQL, e o resto vira parte da consulta.
- Com `$1` e `[valor]`, o servidor nunca lê o valor como SQL.
- `$n` serve só para valores, não para nomes de tabela ou de coluna. Vale também em `LIKE` e `ILIKE`.
- Para ordenar por uma coluna escolhida, compare com uma lista fixa de nomes permitidos.
- Veja a documentação do node-postgres, "Queries".
```

```notes
3 = "A aspa é o começo do ataque."
5 = "Não vale para nomes."
```

## parametro.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE cofre (dono text, moedas int)");
await pool.query("INSERT INTO cofre VALUES ('Rui', 5), ('Eva', 900)");
const dono = "x' OR '1'='1";
const colado = await pool.query(`SELECT * FROM cofre WHERE dono = '${dono}'`);
console.log("colado:", colado.rowCount);
const ligado = await pool.query("SELECT * FROM cofre WHERE dono = $1", [dono]);
console.log("ligado:", ligado.rowCount);
await pool.end();
```

```output
colado: 2
ligado: 0
```

```notes
6 = "Um nome que é um comando."
7 = "Vira `OR` verdadeiro: tudo sai."
9 = "Aqui é só um nome estranho."
```

## armadilha_busca.ts

{{quiz:c2-trap-1}}

# Transações

- Uma transação é de uma conexão.
- Tire um cliente e devolva sempre.
- Erro pede `ROLLBACK`.

## ideia.md

```md
# Transações
- `const client = await pool.connect()` reserva uma conexão só para você.
- `BEGIN`, as consultas e `COMMIT` vão todas pelo `client`.
- Se algo lançar, envie `ROLLBACK` e relance o erro.
- `client.release()` fica no `finally`, para valer nos dois caminhos.
- Vários `pool.query` podem usar conexões diferentes, então não formam uma transação.
- Veja a documentação do node-postgres, "Transactions".
```

```notes
3 = "Tudo ou nada, na mesma conexão."
5 = "Devolver sempre."
```

## transferir.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
await pool.query("CREATE TABLE saldo (nome text, v int CHECK (v >= 0))");
await pool.query("INSERT INTO saldo VALUES ('a', 10), ('b', 0)");
const soma = "UPDATE saldo SET v = v + $1 WHERE nome = $2";
async function mover(q: number) {
  const c = await pool.connect();
  try {
    await c.query("BEGIN");
    await c.query(soma, [q, "b"]);
    await c.query(soma, [-q, "a"]);
    await c.query("COMMIT");
  } catch (e) {
    await c.query("ROLLBACK");
    console.log((e as Error).message);
  } finally {
    c.release();
  }
}
await mover(25);
console.log((await pool.query("SELECT v FROM saldo ORDER BY nome")).rows);
await pool.end();
```

```output
new row for relation "saldo" violates check constraint "saldo_v_check"
[ { v: 10 }, { v: 0 } ]
```

```notes
4 = "O `CHECK` recusa saldo negativo."
11 = "O crédito entra primeiro."
15 = "Desfaz o crédito também."
```

## incidente_metade.log

{{quiz:c3-incident-1}}

# Os tipos que chegam

- `bigint` e `numeric` chegam como texto.
- `timestamptz` chega como `Date`.
- Converta de propósito.

## ideia.md

```md
# Os tipos que chegam
- `int4` vira `number`. `int8` (`bigint`) e `numeric` viram `string`, para não perder precisão.
- `count(*)` devolve `bigint`, então também é texto.
- `number` é exato até `Number.MAX_SAFE_INTEGER`. Acima disso use `BigInt`.
- `timestamptz` vira `Date`, um instante sem fuso guardado.
- Somar duas strings concatena, e o `tsc` não avisa, porque o tipo da linha é `any` por padrão.
- Veja a documentação do node-postgres, "Data Types".
```

```notes
2 = "Texto, não número."
4 = "O limite do `number`."
```

## tipos.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({ connectionString: process.env.DATABASE_URL });
const { rows } = await pool.query(`
  SELECT 7::int AS curto, 9007199254740993::bigint AS longo,
         12.50::numeric AS preco,
         timestamptz '2026-03-01 12:00+00' AS quando`);
const l = rows[0];
console.log(typeof l.curto, typeof l.longo, typeof l.preco);
console.log(l.longo, Number(l.longo), BigInt(l.longo));
console.log(l.preco + l.preco);
console.log(l.quando.toISOString());
await pool.end();
```

```output
number string string
9007199254740993 9007199254740992 9007199254740993n
12.5012.50
2026-03-01T12:00:00.000Z
```

```notes
10 = "`Number` arredonda o valor."
11 = "Duas strings se colam."
```

## incidente_total.log

{{quiz:c4-incident-1}}

# Extra: limite e migrações

- O pool tem um máximo.
- O banco também limita conexões.
- Migrações são SQL versionado.

## ideia.md

```md
# Extra: limite e migrações
- Cada processo tem seu pool: `max` vezes o número de instâncias não pode passar de `max_connections`.
- Com o pool cheio, `connect` espera na fila. `connectionTimeoutMillis` põe um prazo. `idleTimeoutMillis` fecha as paradas.
- Uma migração é um arquivo SQL numerado, aplicado uma vez e guardado no repositório.
- Ferramentas anotam numa tabela quais já rodaram.
- Prisma, Drizzle e TypeORM geram SQL a partir de modelos. Vale saber o SQL que sai.
- Veja a documentação do node-postgres, "Pooling".
```

```notes
3 = "A fila precisa de prazo."
4 = "Ordem pelo número."
```

## limite.ts

```typescript
import pg from "pg";

const pool = new pg.Pool({
  connectionString: process.env.DATABASE_URL,
  max: 2,
  connectionTimeoutMillis: 2000,
});
const a = await pool.connect();
const b = await pool.connect();
try {
  await pool.query("SELECT 1");
} catch (e) {
  console.log((e as Error).message, pool.waitingCount);
}
a.release();
console.log((await pool.query("SELECT 1 AS um")).rows);
b.release();
await pool.end();
```

```output
timeout exceeded when trying to connect 0
[ { um: 1 } ]
```

```notes
5 = "Só duas conexões."
11 = "Não há livre: estoura o prazo."
```

## incidente_fila.log

{{quiz:c5-incident-1}}
