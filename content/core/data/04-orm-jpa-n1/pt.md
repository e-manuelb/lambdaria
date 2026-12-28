+++
title = "ORM, JPA e o problema N+1"
npc = "Estafeta Lépido"
hello = [
  "Já fui o estafeta mais cansado das catacumbas: um volume por viagem, cinquenta viagens por lista.",
  "Hoje eu conto as viagens antes de subir a escada. Vem que eu te mostro o contador.",
]
after = "Buscou tudo de uma vez, e as minhas pernas agradecem."

[track_titles]
python = "ORM, SQLAlchemy e o problema N+1"
go = "N+1 com consultas diretas"
js-ts = "N+1 com node-postgres"
kotlin = "N+1 com a DSL do Exposed"
php = "ORM, Eloquent e o problema N+1"

[techniques.join-fetch]
name = "Buscar junto no caso de uso"
desc = "Quando a tela vai usar a associação, busque junto: poucas consultas, em número fixo, em vez de 1 + N (em JPA, JOIN FETCH ou @EntityGraph)."

[techniques.paginate-ids-first]
name = "Paginar os ids primeiro"
desc = "Paginar sobre um join de coleção conta errado: pagine só os ids e depois busque esses pedidos com os itens (em JPA, JOIN FETCH com Pageable também pagina em memória)."

[techniques.open-in-view-off]
name = "Nada de consulta na resposta"
desc = "O que a resposta usa vem por busca explícita ou DTO, sem consulta nem conexão presa na hora do JSON (em Spring, spring.jpa.open-in-view=false)."
+++

# Uma ida ao banco por pedido

- Spring Data gera JPQL, o Hibernate gera SQL e no fim tudo é JDBC: o SQL que roda depende do mapeamento e dos métodos que eu chamo.
- Coleção LAZY é um proxy: a consulta sai no primeiro uso, como size() ou iteração, não no getItens().
- Tocar a coleção lazy de cada pai num laço faz 1 + N consultas; num @ManyToOne lazy, N é o número de pais distintos.
- O custo é consultas × RTT: eu olho o SQL em desenvolvimento e conto as consultas num teste.

## ideia.md

```md
# Uma ida ao banco por pedido
- **Spring Data** gera a consulta pelo nome do método, em **JPQL** (Jakarta Persistence Query Language, Linguagem de Consulta da Persistência Jakarta).
- **JPA** (Jakarta Persistence API, API de Persistência Jakarta) é o padrão de **ORM** (Object-Relational Mapping, Mapeamento Objeto-Relacional). O **Hibernate** o implementa e traduz JPQL em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada).
- No fim, tudo é **JDBC** (Java Database Connectivity, Conectividade Java com Banco de Dados): conexão do pool, PreparedStatement, ResultSet.
- Coleção (`@OneToMany`) é **LAZY** por padrão, um proxy: o SELECT sai quando a coleção é usada pela primeira vez (size, iteração).
- `getItens()` num laço: 1 consulta da lista + **N**, uma por pedido.
- `@ManyToOne` lazy: N é o número de **clientes distintos**. O contexto não busca o mesmo id duas vezes.
```

```notes
4 = "Em dev, `spring.jpa.show-sql=true`. Em teste, conte as consultas (estatísticas do Hibernate)."
6 = "É ir ao mercado 30 vezes por 30 itens, em vez de levar o carrinho."
```

```panel
kind = "bars"
title = "Consultas com lazy"
caption = "Com RTT (Round-Trip Time, Tempo de Ida e Volta) de 1 ms, 1001 consultas são 1 s só de rede."
unit = "consultas"
items = [
  { label = "N = 10", value = 11.0, color = "ok" },
  { label = "N = 100", value = 101.0, color = "num" },
  { label = "N = 1000", value = 1001.0, color = "erro" },
]
```

## ContaConsultas.java

```java
import java.util.*;

public class ContaConsultas {
    static int sql = 0; // contador de consultas
    static final List<String> ITENS =
        List.of("Livro", "Caneca", "Camiseta");

    static List<Integer> pedidos() { // 50 pedidos
        sql++;
        var ids = new ArrayList<Integer>();
        for (int i = 1; i <= 50; i++) ids.add(i);
        return ids;
    }
    static List<String> itens(int pedido) {
        sql++;
        return ITENS;
    }
    static String cliente(int id) {
        sql++;
        return "cliente " + id;
    }
    // select p ... join fetch p.itens: 150 linhas
    static int joinFetch() { sql++; return 50 * 3; }

    public static void main(String[] args) {
        int total = 0;
        for (int p : pedidos()) // p.getItens() no laço
            total += itens(p).size();
        System.out.println("lazy, itens: " + total
            + " itens em " + sql + " consultas");

        sql = 0; // p.getCliente(): 5 clientes
        var contexto = new HashMap<Integer, String>();
        for (int p : pedidos())
            contexto.computeIfAbsent(p % 5,
                ContaConsultas::cliente);
        System.out.println("lazy, cliente: " + sql
            + " consultas (1 + 5 distintos)");

        sql = 0;
        total = joinFetch();
        System.out.println("join fetch: " + total
            + " itens em " + sql + " consulta");
    }
}
```

```output
lazy, itens: 150 itens em 51 consultas
lazy, cliente: 6 consultas (1 + 5 distintos)
join fetch: 150 itens em 1 consulta
```

```notes
23 = "150 linhas numa consulta: menos viagens, mais linhas."
35 = "É o contexto de persistência: um mapa por id, por isso 5 e não 50."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Uma ida ao banco por pedido {track=python}

- O SQLAlchemy monta o SQL a partir do select() e do mapeamento, e um driver o envia: as consultas que rodam dependem de como declarei e usei os relacionamentos.
- Um relacionamento é lazy por padrão (lazy="select"): a consulta sai no primeiro acesso ao atributo, como pedido.itens.
- Acessar o relacionamento de cada pai num laço faz 1 + N consultas; num muitos-para-um, N é o número de pais distintos.
- O custo é consultas × RTT: eu olho o SQL em desenvolvimento e conto as consultas num teste.

## ideia.md

```md
# Uma ida ao banco por pedido
- O **SQLAlchemy** é o **ORM** (Object-Relational Mapping, Mapeamento Objeto-Relacional): classes viram tabelas, `select()` vira **SQL** (Structured Query Language, Linguagem de Consulta Estruturada).
- Por baixo há um driver **DB-API** (API de Banco de Dados do Python), como pg8000 ou psycopg, numa conexão do **pool**.
- `relationship()` é **lazy** por padrão: o SELECT sai no primeiro acesso ao atributo.
- `pedido.itens` num laço: 1 consulta da lista + **N**, uma por pedido.
- Muitos-para-um, `pedido.cliente`: N é o número de **clientes distintos**. A Session acha pela chave primária os que já tem.
```

```notes
4 = "Em dev, `create_engine(..., echo=True)` mostra o SQL. Em teste, conte com o evento `before_cursor_execute`."
6 = "É ir ao mercado 30 vezes por 30 itens, em vez de levar o carrinho."
```

```panel
kind = "bars"
title = "Consultas com lazy"
caption = "Com RTT (Round-Trip Time, Tempo de Ida e Volta) de 1 ms, 1001 consultas são 1 s só de rede."
unit = "consultas"
items = [
  { label = "N = 10", value = 11.0, color = "ok" },
  { label = "N = 100", value = 101.0, color = "num" },
  { label = "N = 1000", value = 1001.0, color = "erro" },
]
```

## conta_consultas.py

```python
import os

from sqlalchemy import (
    ForeignKey, create_engine, event, select)
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session,
    joinedload, mapped_column, relationship)

class Base(DeclarativeBase):
    pass

class Cliente(Base):
    __tablename__ = "cliente"
    id: Mapped[int] = mapped_column(primary_key=True)

class Pedido(Base):
    __tablename__ = "pedido"
    id: Mapped[int] = mapped_column(primary_key=True)
    cliente_id: Mapped[int] = mapped_column(
        ForeignKey("cliente.id"))
    cliente: Mapped[Cliente] = relationship()
    itens: Mapped[list["Item"]] = relationship()

class Item(Base):
    __tablename__ = "item"
    id: Mapped[int] = mapped_column(primary_key=True)
    pedido_id: Mapped[int] = mapped_column(
        ForeignKey("pedido.id"))

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add_all(
        Cliente(id=c) for c in range(1, 6))
    session.add_all(
        Pedido(id=n, cliente_id=n % 5 + 1,
               itens=[Item(), Item(), Item()])
        for n in range(1, 51))

sql = []  # todo comando enviado ao banco

@event.listens_for(engine, "before_cursor_execute")
def contar(conn, cursor, comando, *args):
    sql.append(comando)

with Session(engine) as session:
    pedidos = session.scalars(select(Pedido)).all()
    total = sum(len(p.itens) for p in pedidos)
    print(f"lazy, itens: {total} itens "
          f"em {len(sql)} consultas")

sql.clear()
with Session(engine) as session:
    pedidos = session.scalars(select(Pedido)).all()
    donos = {p.cliente.id for p in pedidos}
    print(f"lazy, cliente: {len(sql)} consultas "
          f"(1 + {len(donos)} distintos)")

sql.clear()
with Session(engine) as session:
    pedidos = session.scalars(
        select(Pedido).options(joinedload(Pedido.itens))
    ).unique().all()
    total = sum(len(p.itens) for p in pedidos)
    print(f"joinedload: {total} itens "
          f"em {len(sql)} consulta")
```

```output
lazy, itens: 150 itens em 51 consultas
lazy, cliente: 6 consultas (1 + 5 distintos)
joinedload: 150 itens em 1 consulta
```

```notes
42 = "Um evento do engine: roda antes de cada comando, inclusive as cargas lazy."
55 = "Só cinco clientes: o mapa de identidade da Session atende as repetições, por isso 6 e não 51."
62 = "Uma consulta com JOIN: 150 linhas, menos viagens."
```

## armadilha.py

{{quiz:c1-trap-2}}

# Cada consulta no loop é uma viagem {track=go}

- O pgx roda exatamente o SQL que escrevo: não há ORM nem coleção lazy.
- Uma consulta dentro de um loop sobre uma lista faz 1 + N consultas.
- Um mapa do que já foi lido baixa o N para os valores distintos; um JOIN baixa para uma.
- O custo é consultas × RTT (Round-Trip Time): conto as consultas num teste.

## ideia.md

```md
# Cada consulta no loop é uma viagem
- Aqui não há **ORM** (Object-Relational Mapping): o **pgx** envia o **SQL** (Structured Query Language) que escrevo, quando chamo.
- `Query` ou `QueryRow` num loop: 1 consulta para a lista + **N**, uma por elemento.
- Um `map` dos clientes já lidos faz o N ser o número de **distintos**.
- Cada consulta custa um **RTT** (Round-Trip Time), mesmo quando o banco responde na hora.
- Um `pgx.QueryTracer` vê cada consulta: num teste, ele as conta.
```

```notes
3 = "`QueryRow` parece barato no código, mas cada chamada atravessa a rede."
```

## conta_consultas.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

// viagens conta cada comando enviado
type viagens struct{ n int }

func (v *viagens) TraceQueryStart(ctx context.Context, _ *pgx.Conn,
	_ pgx.TraceQueryStartData) context.Context {
	v.n++
	return ctx
}
func (v *viagens) TraceQueryEnd(context.Context, *pgx.Conn,
	pgx.TraceQueryEndData) {
}

const esquema = `
CREATE TABLE cliente (id int PRIMARY KEY, nome text);
INSERT INTO cliente SELECT g, 'c' || g FROM generate_series(1, 5) g;
CREATE TABLE pedido (id int PRIMARY KEY, cliente_id int);
INSERT INTO pedido SELECT g, g % 5 + 1 FROM generate_series(1, 50) g;
CREATE TABLE item (pedido_id int, nome text);
INSERT INTO item SELECT g, n FROM generate_series(1, 50) g,
  unnest(ARRAY['Livro', 'Caneca', 'Camiseta']) n`

func main() {
	ctx := context.Background()
	cfg, _ := pgx.ParseConfig(os.Getenv("DATABASE_URL"))
	conta := &viagens{}
	cfg.Tracer = conta
	banco, err := pgx.ConnectConfig(ctx, cfg)
	checar(err)
	defer banco.Close(ctx)
	_, err = banco.Exec(ctx, esquema)
	checar(err)

	conta.n = 0
	total := 0
	for _, id := range inteiros(ctx, banco, "SELECT id FROM pedido") {
		total += len(inteiros(ctx, banco,
			"SELECT pedido_id FROM item WHERE pedido_id = $1", id))
	}
	fmt.Println("no loop:", total, "itens em", conta.n, "consultas")

	conta.n = 0
	nomes := map[int]string{} // clientes já lidos
	for _, c := range inteiros(ctx, banco, "SELECT cliente_id FROM pedido") {
		if _, ok := nomes[c]; !ok {
			var nome string
			checar(banco.QueryRow(ctx,
				"SELECT nome FROM cliente WHERE id = $1", c).Scan(&nome))
			nomes[c] = nome
		}
	}
	fmt.Println("com um mapa:", conta.n, "consultas (1 + 5 distintos)")

	conta.n = 0
	total = len(inteiros(ctx, banco, `SELECT p.id FROM pedido p
		JOIN item i ON i.pedido_id = p.id`))
	fmt.Println("JOIN:", total, "itens em", conta.n, "consulta")
}

func inteiros(ctx context.Context, banco *pgx.Conn, sql string, args ...any) []int {
	linhas, err := banco.Query(ctx, sql, args...)
	checar(err)
	lista, err := pgx.CollectRows(linhas, pgx.RowTo[int])
	checar(err)
	return lista
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
no loop: 150 itens em 51 consultas
com um mapa: 6 consultas (1 + 5 distintos)
JOIN: 150 itens em 1 consulta
```

```notes
14 = "O pgx chama isto uma vez para cada consulta enviada."
52 = "O mapa vive só nesta requisição: 5 leituras no lugar de 50."
```

## armadilha.go

{{quiz:c1-trap-3}}

# Cada await no laço é uma viagem {track=js-ts}

- O pg manda exatamente o SQL que eu escrevo: não há ORM nem coleção preguiçosa.
- Uma consulta dentro de um laço sobre uma lista faz 1 + N consultas.
- Promise.all não diminui a contagem: só sobrepõe as viagens.
- Um Map do que já foi lido, ou um JOIN, baixa o número: eu conto as consultas num teste.

## ideia.md

```md
# Cada consulta no laço é uma viagem
Sem **ORM** (Object-Relational Mapping) aqui: o `pg` manda o **SQL** (Structured Query Language) que eu escrevo.
`await db.query` num `for`: 1 consulta da lista + **N**, uma por elemento.
`Promise.all` manda as mesmas N consultas: elas só esperam juntas.
Um `Map` dos clientes já lidos faz N virar o número de **distintos**.
Cada consulta paga um **RTT** (Round-Trip Time), mesmo que o banco responda na hora.
Para contar, embrulho o `query` numa função minha.
```

```notes
4 = "Num `pg.Client` sozinho, as consultas ainda entram em fila, uma por vez."
```

## contar-consultas.ts

```typescript
import pg from "pg";

const schema = `
CREATE TABLE cliente (id int PRIMARY KEY, nome text);
INSERT INTO cliente SELECT g, 'c' || g FROM generate_series(1, 5) g;
CREATE TABLE pedido (id int PRIMARY KEY, cliente_id int);
INSERT INTO pedido SELECT g, g % 5 + 1 FROM generate_series(1, 50) g;
CREATE TABLE item (pedido_id int, nome text);
INSERT INTO item SELECT g, n FROM generate_series(1, 50) g,
  unnest(ARRAY['Livro', 'Caneca', 'Camiseta']) n`;

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(schema);

// conta cada consulta enviada
let viagens = 0;
async function consultar(sql: string, params: unknown[] = []) {
  viagens++;
  return (await db.query(sql, params)).rows;
}

viagens = 0;
let total = 0;
for (const pedido of await consultar("SELECT id FROM pedido")) {
  const itens = await consultar(
    "SELECT * FROM item WHERE pedido_id = $1", [pedido.id]);
  total += itens.length;
}
console.log(`no laço: ${total} itens em ${viagens} consultas`);

viagens = 0;
const nomes = new Map<number, string>(); // clientes já lidos
for (const pedido of await consultar("SELECT cliente_id FROM pedido")) {
  const id: number = pedido.cliente_id;
  if (!nomes.has(id)) {
    const [c] = await consultar(
      "SELECT nome FROM cliente WHERE id = $1", [id]);
    nomes.set(id, c.nome);
  }
}
console.log(`com um Map: ${viagens} consultas (1 + 5 distintos)`);

viagens = 0;
total = (await consultar(`SELECT o.id FROM pedido o
  JOIN item i ON i.pedido_id = o.id`)).length;
console.log(`JOIN: ${total} itens em ${viagens} consulta`);
await db.end();
```

```output
no laço: 150 itens em 51 consultas
com um Map: 6 consultas (1 + 5 distintos)
JOIN: 150 itens em 1 consulta
```

```notes
18 = "Toda consulta passa por aqui: o contador não perde nenhuma."
36 = "O Map vive só neste pedido: 5 leituras em vez de 50."
```

## armadilha.ts

{{quiz:c1-trap-4}}

# Cada consulta no laço é uma viagem {track=kotlin}

- A DSL do Exposed não carrega nada sozinha: toda consulta é uma que eu escrevi.
- Uma consulta dentro de um laço sobre uma lista faz 1 + N consultas.
- Uma `Query` não envia nada ao ser montada: ela roda quando eu a percorro, e de novo na vez seguinte.
- Um mapa do que já foi lido, ou um join, baixa o número: eu conto as consultas num teste.

## ideia.md

```md
# Cada consulta no laço é uma viagem
A **DSL** (Domain-Specific Language) do Exposed não tem associação lazy: cada `selectAll` vira o **SQL** (Structured Query Language) que eu escrevi.
Uma consulta dentro de um `for` é 1 pela lista + **N**, uma por elemento.
Uma `Query` é uma descrição: `toList()` a roda uma vez e guarda as linhas.
Um `map` de clientes já lidos faz N ser o número de clientes **distintos**.
Cada consulta custa um **RTT** (Round-Trip Time), mesmo que o banco responda na hora.
Para contá-las, registro um `SqlLogger` com `addLogger`.
```

```notes
4 = "Percorrer a mesma `Query` duas vezes envia o SQL duas vezes."
```

## contar_consultas.kt

```kotlin
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.statements.StatementContext
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Clientes : Table("cliente") {
    val id = integer("id")
    val nome = varchar("nome", 20)
    override val primaryKey = PrimaryKey(id)
}

object Pedidos : Table("pedido") {
    val id = integer("id")
    val cliente = integer("cliente_id") references Clientes.id
    override val primaryKey = PrimaryKey(id)
}

object Itens : Table("item") {
    val pedido = integer("pedido_id") references Pedidos.id
    val nome = varchar("nome", 20)
}

// todo comando passa por aqui
var viagens = 0
val contador = object : SqlLogger {
    override fun log(
        context: StatementContext, transaction: Transaction,
    ) { viagens++ }
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction {
        SchemaUtils.drop(Itens, Pedidos, Clientes)
        SchemaUtils.create(Clientes, Pedidos, Itens)
        Clientes.batchInsert(1..5) {
            this[Clientes.id] = it
            this[Clientes.nome] = "c$it"
        }
        Pedidos.batchInsert(1..50) {
            this[Pedidos.id] = it
            this[Pedidos.cliente] = it % 5 + 1
        }
        val nomes = listOf("Livro", "Caneca", "Camiseta")
        Itens.batchInsert((1..50).flatMap { p ->
            nomes.map { p to it }
        }) { (p, n) ->
            this[Itens.pedido] = p
            this[Itens.nome] = n
        }
    }
    transaction {
        addLogger(contador)

        var total = 0
        for (pedido in Pedidos.selectAll()) {
            total += Itens.selectAll()
                .where { Itens.pedido eq pedido[Pedidos.id] }
                .count().toInt()
        }
        println("no laço: $total itens em $viagens consultas")

        viagens = 0
        val mapa = mutableMapOf<Int, String>() // já lidos
        for (pedido in Pedidos.selectAll()) {
            mapa.getOrPut(pedido[Pedidos.cliente]) {
                Clientes.selectAll()
                    .where {
                        Clientes.id eq pedido[Pedidos.cliente]
                    }
                    .single()[Clientes.nome]
            }
        }
        println(
            "com um mapa: $viagens consultas (1 + 5 distintos)"
        )

        viagens = 0
        total = (Pedidos innerJoin Itens)
            .selectAll().toList().size
        println("join: $total itens em $viagens consulta")

        viagens = 0
        val consulta = Pedidos.selectAll() // nada enviado ainda
        val antes = viagens
        consulta.forEach { }
        consulta.forEach { }
        println(
            "Query: $antes ao montar, $viagens após 2 laços"
        )
    }
}
```

```output
no laço: 150 itens em 51 consultas
com um mapa: 6 consultas (1 + 5 distintos)
join: 150 itens em 1 consulta
Query: 0 ao montar, 2 após 2 laços
```

```notes
26 = "O Exposed chama isto a cada comando que envia."
66 = "O mapa vive só nesta execução: 5 leituras em vez de 50."
```

## armadilha.kt

{{quiz:c1-trap-5}}

# Cada toque numa relação pode ser uma viagem {track=php}

- Uma relação do Eloquent é lazy por padrão: a primeira leitura dela roda uma consulta.
- Ler a relação dentro de um laço faz 1 + N consultas, mesmo num muitos-para-um.
- `with()` lê uma relação da lista inteira com uma consulta a mais.
- O Eloquent não compartilha modelos por id: dois pedidos do mesmo cliente leem o cliente duas vezes.

## ideia.md

```md
# Cada toque numa relação pode ser uma viagem
O **Eloquent** é o **ORM** (Object-Relational Mapping) do Laravel: um modelo é uma linha, e o **SQL** (Structured Query Language) sai pelo **PDO** (PHP Data Objects).
`$pedido->artigos` roda a consulta na primeira leitura e guarda o resultado naquele objeto.
Num laço: 1 consulta para a lista + **N**, uma por pedido.
`with('artigos')` pede todos os artigos de uma vez; `load()` preenche uma relação de modelos que já tenho.
`withCount('artigos')` soma à lista um total por pedido.
Cada consulta custa um **RTT** (Round-Trip Time): com `enableQueryLog()` eu as conto.
```

```notes
3 = "Uma segunda leitura da relação no mesmo objeto não envia nada."
```

## contar_consultas.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasMany;

/** @property-read string $nome */
final class Cliente extends Model
{
    public $timestamps = false;
}

final class Artigo extends Model
{
    public $timestamps = false;
}

/**
 * @property-read Cliente $cliente
 * @property-read Collection<int, Artigo> $artigos
 */
final class Pedido extends Model
{
    public $timestamps = false;

    /** @return BelongsTo<Cliente, $this> */
    public function cliente(): BelongsTo
    {
        return $this->belongsTo(Cliente::class);
    }

    /** @return HasMany<Artigo, $this> */
    public function artigos(): HasMany
    {
        return $this->hasMany(Artigo::class);
    }
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$db = $capsule->getConnection();
$db->unprepared('
    create table clientes (id integer primary key, nome text);
    create table pedidos (id integer primary key, cliente_id int);
    create table artigos (id integer primary key, pedido_id int)');
for ($c = 1; $c <= 5; $c++) {
    $db->table('clientes')->insert(['id' => $c, 'nome' => "C$c"]);
}
for ($o = 1; $o <= 50; $o++) {
    $db->table('pedidos')->insert(
        ['id' => $o, 'cliente_id' => $o % 5 + 1]);
    $db->table('artigos')->insert([['pedido_id' => $o],
        ['pedido_id' => $o], ['pedido_id' => $o]]);
}

function consultas(Closure $trabalho): int
{
    $db = Manager::connection();
    $db->flushQueryLog();
    $db->enableQueryLog();
    $trabalho();
    return count($db->getQueryLog());
}

echo "artigos lazy, 50 pedidos: ", consultas(function (): void {
    foreach (Pedido::all() as $pedido) {
        $pedido->artigos->count();
    }
}), " consultas\n";

echo "cliente lazy, 5 clientes: ", consultas(function (): void {
    $nomes = [];
    foreach (Pedido::all() as $pedido) {
        $nomes[] = $pedido->cliente->nome;
    }
}), " consultas\n";

echo "with('artigos'): ", consultas(function (): void {
    foreach (Pedido::query()->with('artigos')->get() as $pedido) {
        $pedido->artigos->count();
    }
}), " consultas\n";

$a = Pedido::query()->findOrFail(1)->cliente;
$b = Pedido::query()->findOrFail(6)->cliente;
echo "pedidos 1 e 6, o mesmo objeto cliente: ",
    var_export($a === $b, true), "\n";
```

```output
artigos lazy, 50 pedidos: 51 consultas
cliente lazy, 5 clientes: 51 consultas
with('artigos'): 2 consultas
pedidos 1 e 6, o mesmo objeto cliente: false
```

```notes
88 = "Os artigos da lista vêm numa consulta, antes do laço."
96 = "Duas leituras separadas: dois objetos para a mesma linha de cliente."
```

## armadilha.php

{{quiz:c1-trap-6}}

# Buscar junto, sem pagar outra conta

- Tudo LAZY no mapeamento, e cada caso de uso diz o que buscar: EAGER não se desliga por consulta.
- JOIN FETCH e @EntityGraph trazem tudo numa consulta e multiplicam linhas; batch faz 1 + N/lote; DTO traz só as colunas da tela.
- JOIN FETCH de coleção com Pageable pagina em memória: eu pagino os ids e depois busco esses pais com os filhos.
- Relatório, SQL analítico e bulk ficam melhor em JdbcClient com DTO; JPA brilha em escrita transacional de agregados.

## ideia.md

```md
# Três jeitos de buscar junto
- **JOIN FETCH**: pai e filhos numa consulta, mas cada item vira uma linha.
- **@EntityGraph**`(attributePaths = "itens")`: o mesmo, como LEFT JOIN, até em método derivado.
- **Batch fetching**: o lazy continua, mas cada toque carrega um lote (`hibernate.default_batch_fetch_size=50`).
- **DTO** (Data Transfer Object, Objeto de Transferência de Dados): só as colunas da tela, com `select new ...ResumoPedido(p.id, c.nome, size(p.itens))`.
- Regra do time do Hibernate: **tudo LAZY**, e cada caso de uso diz o que buscar.
- SQL que não vira entidade (window functions, UPDATE em massa): `JdbcClient` ou jOOQ.
```

```notes
2 = "O Hibernate 6 devolve cada pedido uma vez. Duas List no mesmo fetch dão MultipleBagFetchException."
6 = "EAGER não se desliga numa consulta; buscar junto, sim."
```

```panel
kind = "table"
title = "1000 pedidos, 3 itens cada"
header = ["Estratégia", "Consultas", "Linhas", "Quando usar"]
rows = [
  ["lazy", "1001", "4000", "ninguém olha os itens"],
  ["JOIN FETCH", "1", "3000", "a tela usa os itens"],
  ["batch de 50", "21", "4000", "paginação, várias coleções"],
  ["DTO", "1", "1000", "leitura para tela ou relatório"],
]
```

## Lotes.java

```java
public class Lotes {
    static int sql;

    // p.getItens().size() em cada pedido da página
    static int consultas(int n, int lote) {
        sql = 1; // select dos pedidos
        var carregada = new boolean[n];
        for (int i = 0; i < n; i++) {
            if (carregada[i]) continue;
            sql++; // itens do lote, de uma vez
            int fim = Math.min(i + lote, n);
            for (int j = i; j < fim; j++)
                carregada[j] = true;
        }
        return sql;
    }

    // join fetch: pedidos e itens no mesmo select
    static final int JOIN_FETCH = 1;

    public static void main(String[] a) {
        for (int n : new int[] {10, 100, 1000})
            System.out.printf(
                "N = %4d  lazy: %4d | join fetch: %d"
                + " | batch de 50: %d%n",
                n, consultas(n, 1), JOIN_FETCH,
                consultas(n, 50));
    }
}
```

```output
N =   10  lazy:   11 | join fetch: 1 | batch de 50: 2
N =  100  lazy:  101 | join fetch: 1 | batch de 50: 3
N = 1000  lazy: 1001 | join fetch: 1 | batch de 50: 21
```

```notes
10 = "No PostgreSQL, o Hibernate gera `where pedido_id = any (?)`."
13 = "Ao tocar uma lista, carrega também as dos próximos pedidos."
```

## incidente-pagina.log

{{quiz:c2-incident-1}}

# Buscar junto, sem pagar outra conta {track=python}

- Os relacionamentos ficam lazy no modelo, e cada consulta diz o que carregar com options(): selectinload, joinedload ou raiseload.
- selectinload soma uma consulta por relacionamento, pelas chaves dos pais, 500 por vez; joinedload usa um único JOIN e multiplica linhas, por isso uma coleção pede unique().
- Com limit(), o joinedload põe a página numa subconsulta; um join meu com contains_eager limita linhas, não pais. Na dúvida, pagino os pais e carrego os filhos depois.
- Relatório e bulk ficam melhor com um select de colunas, ou com o Core, do que com entidades; o ORM brilha em escrita transacional.

## ideia.md

```md
# Jeitos de buscar junto
- **selectinload**: depois dos pais, um `SELECT ... WHERE pedido_id IN (...)`; 500 pais por consulta.
- **joinedload**: pai e filhos numa consulta, uma linha por filho.
- Duas coleções com joinedload dão **filhos × filhos** linhas por pai.
- **contains_eager**: preenche a coleção a partir de um `join()` que escrevi, com as linhas que esse join devolver.
- **raiseload**: o acesso dá erro em vez de consultar.
- Telas e relatórios: `select(Pedido.id, Cliente.nome)` traz linhas, não entidades.
```

```notes
2 = "Relacionamentos aninhados encadeiam os carregadores: `selectinload(A.bs).selectinload(B.cs)`."
5 = "Filtrar o join também filtra a coleção que é preenchida."
```

```panel
kind = "table"
title = "1000 pedidos, 3 itens cada"
header = ["Estratégia", "Consultas", "Linhas", "Quando usar"]
rows = [
  ["lazy", "1001", "4000", "ninguém olha os itens"],
  ["joinedload", "1", "3000", "muitos-para-um, coleção pequena"],
  ["selectinload", "3", "4000", "coleções, várias delas"],
  ["só colunas", "1", "o que pedir", "leitura para tela ou relatório"],
]
```

## lotes.py

```python
import os

from sqlalchemy import (
    ForeignKey, create_engine, event, select)
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, joinedload,
    mapped_column, relationship, selectinload)

class Base(DeclarativeBase):
    pass

class Pedido(Base):
    __tablename__ = "pedido"
    id: Mapped[int] = mapped_column(primary_key=True)
    itens: Mapped[list["Item"]] = relationship()

class Item(Base):
    __tablename__ = "item"
    id: Mapped[int] = mapped_column(primary_key=True)
    pedido_id: Mapped[int] = mapped_column(
        ForeignKey("pedido.id"), index=True)

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add_all(
        Pedido(id=n, itens=[Item(), Item(), Item()])
        for n in range(1, 1001))

totais = {"consultas": 0, "linhas": 0}

@event.listens_for(engine, "after_cursor_execute")
def contar(conn, cursor, *args):
    totais["consultas"] += 1
    totais["linhas"] += cursor.rowcount

estrategias = {
    "lazy": [],
    "selectinload": [selectinload(Pedido.itens)],
    "joinedload": [joinedload(Pedido.itens)],
}
for nome, opcoes in estrategias.items():
    totais.update(consultas=0, linhas=0)
    with Session(engine) as session:
        consulta = select(Pedido).options(*opcoes)
        pedidos = session.scalars(consulta).unique().all()
        for pedido in pedidos:
            len(pedido.itens)
    print(f"{nome:12} consultas={totais['consultas']:<4} "
          f"linhas={totais['linhas']}")
```

```output
lazy         consultas=1001 linhas=4000
selectinload consultas=3    linhas=4000
joinedload   consultas=1    linhas=3000
```

```notes
32 = "rowcount de um SELECT: as linhas que voltaram."
46 = "Com joinedload numa coleção, unique() é obrigatório: há uma linha por item."
```

## incidente-pagina.log

{{quiz:c2-incident-2}}

# Buscar junto em SQL puro {track=go}

- Um JOIN traz pais e filhos numa consulta, uma linha por filho.
- Duas consultas mantêm os pais inteiros: a página, depois os filhos com = ANY($1), agrupados num mapa.
- LIMIT sobre um JOIN conta linhas, não pais: pagino os ids primeiro.
- Uma segunda lista no mesmo JOIN multiplica linhas: cada lista tem a sua consulta.

## ideia.md

```md
# Buscar junto em SQL puro
- **JOIN**: pai e filho numa consulta; o pai se repete em cada linha.
- **Duas consultas**: os pais, depois `WHERE pedido_id = ANY($1)` com os ids deles.
- O pgx envia a slice como um único parâmetro de array: um comando para 10 ou 1000 ids.
- Agrupo os filhos num `map[int][]string` pelo id do pai, para juntar tudo no Go.
- Para uma tela, seleciono só as colunas que ela mostra.
```

```notes
4 = "Sem montar uma string de `$1, $2, $3`."
```

## duas_consultas.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

const esquema = `
CREATE TABLE pedido (id int PRIMARY KEY);
INSERT INTO pedido SELECT generate_series(1, 1000);
CREATE TABLE item (pedido_id int, nome text);
INSERT INTO item SELECT g, n FROM generate_series(1, 1000) g,
  unnest(ARRAY['Livro', 'Caneca', 'Camiseta']) n`

type item struct {
	PedidoID int
	Nome     string
}

func main() {
	ctx := context.Background()
	banco, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	checar(err)
	defer banco.Close(ctx)
	_, err = banco.Exec(ctx, esquema)
	checar(err)

	for _, n := range []int{10, 100, 1000} {
		linhas, err := banco.Query(ctx,
			"SELECT id FROM pedido ORDER BY id LIMIT $1", n)
		checar(err)
		pagina, err := pgx.CollectRows(linhas, pgx.RowTo[int])
		checar(err)
		linhas, err = banco.Query(ctx, `SELECT pedido_id, nome FROM item
			WHERE pedido_id = ANY($1)`, pagina)
		checar(err)
		itens, err := pgx.CollectRows(linhas, pgx.RowToStructByPos[item])
		checar(err)

		porPedido := map[int][]string{}
		for _, it := range itens {
			porPedido[it.PedidoID] = append(porPedido[it.PedidoID], it.Nome)
		}
		fmt.Printf("N = %4d  loop: %4d consultas | ANY: 2 consultas,"+
			" %4d linhas de item, %4d grupos\n",
			n, 1+n, len(itens), len(porPedido))
	}
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
N =   10  loop:   11 consultas | ANY: 2 consultas,   30 linhas de item,   10 grupos
N =  100  loop:  101 consultas | ANY: 2 consultas,  300 linhas de item,  100 grupos
N = 1000  loop: 1001 consultas | ANY: 2 consultas, 3000 linhas de item, 1000 grupos
```

```notes
38 = "A página inteira vai num parâmetro."
45 = "Uma passada nas linhas monta os grupos."
```

## incidente-pagina.log

{{quiz:c2-incident-3}}

# Buscar junto com SQL e um Map {track=js-ts}

- Um JOIN traz pais e filhos numa consulta, uma linha por filho.
- Duas consultas mantêm os pais inteiros: a página, depois os filhos com = ANY($1), agrupados num Map.
- LIMIT sobre um JOIN conta linhas, não pais: pagino os ids primeiro.
- Uma segunda lista no mesmo JOIN multiplica as linhas: cada lista na sua consulta.

## ideia.md

```md
# Buscar junto com SQL e um Map
**JOIN**: pai e filho numa consulta; o pai se repete a cada linha.
**Duas consultas**: os pais, depois `WHERE pedido_id = ANY($1)` com os ids.
O `pg` manda o array como um parâmetro só: `[ids]` na lista de valores.
Agrupo os filhos num `Map` pelo id do pai.
O `pg` entrega `int8` como texto: as chaves do meu `Map` têm um tipo só.
```

```notes
4 = "Não precisa montar `$1, $2, $3` à mão."
```

## duas-consultas.ts

```typescript
import pg from "pg";

const schema = `
CREATE TABLE pedido (id int PRIMARY KEY);
INSERT INTO pedido SELECT generate_series(1, 1000);
CREATE TABLE item (pedido_id int, nome text);
INSERT INTO item SELECT g, n FROM generate_series(1, 1000) g,
  unnest(ARRAY['Livro', 'Caneca', 'Camiseta']) n`;

type Item = { pedido_id: number; nome: string };

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(schema);

for (const n of [10, 100, 1000]) {
  const pagina = await db.query<{ id: number }>(
    "SELECT id FROM pedido ORDER BY id LIMIT $1", [n]);
  const ids = pagina.rows.map((r) => r.id);
  const itens = await db.query<Item>(
    `SELECT pedido_id, nome FROM item
     WHERE pedido_id = ANY($1)`, [ids]);

  const porPedido = new Map<number, string[]>();
  for (const it of itens.rows) {
    const lista = porPedido.get(it.pedido_id) ?? [];
    lista.push(it.nome);
    porPedido.set(it.pedido_id, lista);
  }
  console.log(`N = ${String(n).padStart(4)}  laço: `
    + `${String(1 + n).padStart(4)} consultas | ANY: 2 consultas, `
    + `${String(itens.rows.length).padStart(4)} linhas de item, `
    + `${String(porPedido.size).padStart(4)} grupos`);
}
await db.end();
```

```output
N =   10  laço:   11 consultas | ANY: 2 consultas,   30 linhas de item,   10 grupos
N =  100  laço:  101 consultas | ANY: 2 consultas,  300 linhas de item,  100 grupos
N = 1000  laço: 1001 consultas | ANY: 2 consultas, 3000 linhas de item, 1000 grupos
```

```notes
22 = "A página inteira vai num parâmetro."
25 = "Uma passada pelas linhas monta os grupos."
```

## incidente-pagina.log

{{quiz:c2-incident-4}}

# Buscar junto com a DSL do Exposed {track=kotlin}

- `innerJoin` traz pais e filhos numa consulta, uma linha por filho.
- Duas consultas mantêm os pais inteiros: a página, depois os filhos com `inList`, agrupados com `groupBy`.
- `limit()` sobre um join conta linhas, não pais: primeiro pagino os ids.
- Uma segunda lista no mesmo join multiplica as linhas: cada lista ganha a sua consulta.

## ideia.md

```md
# Buscar junto com a DSL do Exposed
**Join**: `innerJoin` usa a chave declarada com `references`; o pai se repete em cada linha.
**Duas consultas**: os pais, depois `where { Itens.pedido inList ids }`.
`groupBy` no resultado dá um mapa do id do pai para os filhos.
`associateBy` monta um mapa com uma linha por id.
Para uma tela, `select(...)` nomeia só as colunas que ela mostra.
Uma coluna fora do `select` não pode ser lida da linha.
```

```notes
5 = "Ler essa coluna lança `IllegalStateException`: ela não está no resultado."
```

```panel
kind = "table"
title = "1000 pedidos, 3 itens cada"
header = ["Estratégia", "Consultas", "Linhas", "Quando usar"]
rows = [
  ["consulta no laço", "1001", "4000", "nunca para uma lista"],
  ["join", "1", "3000", "uma lista, sem paginação"],
  ["duas consultas", "2", "4000", "paginação, várias listas"],
  ["select de colunas", "1", "o que pedir", "leitura para tela ou relatório"],
]
```

## duas_consultas.kt

```kotlin
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.statements.StatementContext
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Pedidos : Table("pedido") {
    val id = integer("id")
    override val primaryKey = PrimaryKey(id)
}

object Itens : Table("item") {
    val pedido = integer("pedido_id") references Pedidos.id
    val nome = varchar("nome", 20)
}

// todo comando passa por aqui
var viagens = 0
val contador = object : SqlLogger {
    override fun log(
        context: StatementContext, transaction: Transaction,
    ) { viagens++ }
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction {
        SchemaUtils.drop(Itens, Pedidos)
        SchemaUtils.create(Pedidos, Itens)
        Pedidos.batchInsert(1..1000) { this[Pedidos.id] = it }
        val nomes = listOf("Livro", "Caneca", "Camiseta")
        Itens.batchInsert((1..1000).flatMap { p ->
            nomes.map { p to it }
        }) { (p, n) ->
            this[Itens.pedido] = p
            this[Itens.nome] = n
        }
    }
    for (n in listOf(10, 100, 1000)) transaction {
        addLogger(contador)
        viagens = 0
        val pagina = Pedidos.selectAll().orderBy(Pedidos.id)
            .limit(n).map { it[Pedidos.id] }
        val porPedido = Itens.selectAll()
            .where { Itens.pedido inList pagina }
            .groupBy({ it[Itens.pedido] }, { it[Itens.nome] })
        val linhas = porPedido.values.sumOf { it.size }
        println(
            "N = %4d  laço: %4d consultas | inList: %d consultas,"
                .format(n, 1 + n, viagens)
                + " %4d linhas de item, %4d grupos"
                    .format(linhas, porPedido.size)
        )
    }
    transaction {
        val juntos = (Pedidos innerJoin Itens).selectAll()
            .orderBy(Pedidos.id).limit(10)
        val achados = juntos.map { it[Pedidos.id] }.distinct()
        println("join com limit(10): ${achados.size} pedidos")
    }
}
```

```output
N =   10  laço:   11 consultas | inList: 2 consultas,   30 linhas de item,   10 grupos
N =  100  laço:  101 consultas | inList: 2 consultas,  300 linhas de item,  100 grupos
N = 1000  laço: 1001 consultas | inList: 2 consultas, 3000 linhas de item, 1000 grupos
join com limit(10): 4 pedidos
```

```notes
44 = "A página inteira vai numa consulta só."
45 = "Uma passada pelas linhas monta os grupos."
58 = "10 linhas, não 10 pedidos: cada pedido tem 3 itens."
```

## incidente-pagina.log

{{quiz:c2-incident-5}}

# Carregar junto com o Eloquent {track=php}

- `with()` roda uma consulta por relação, com `IN` sobre os ids da lista.
- O ponto vai mais fundo: `with('artigos.produto')`.
- Um join repete o pai uma vez por filho, então `limit()` conta linhas.
- Para paginar, pagino os pais e carrego os filhos daquela página com `with()`.

## ideia.md

```md
# Carregar junto com o Eloquent
**with()**: a consulta da lista, depois `select * from artigos where artigos.pedido_id in (...)`.
O Eloquent entrega cada filho ao seu pai pela chave estrangeira.
**join**: uma consulta, uma linha por filho; as colunas do pai se repetem.
`whereHas()` filtra os pais pelo que os filhos têm.
Um relatório que só quer linhas pode pular os modelos com `toBase()`.
```

```panel
kind = "table"
title = "1000 pedidos, 3 artigos cada"
header = ["Estratégia", "Consultas", "Linhas", "Quando usar"]
rows = [
  ["consulta no laço", "1001", "4000", "nunca numa lista"],
  ["join", "1", "3000", "uma lista, sem paginar"],
  ["`with()`", "2", "4000", "paginação, várias listas"],
]
```

## duas_consultas.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

final class Artigo extends Model
{
    public $timestamps = false;
}

/** @property-read Collection<int, Artigo> $artigos */
final class Pedido extends Model
{
    public $timestamps = false;

    /** @return HasMany<Artigo, $this> */
    public function artigos(): HasMany
    {
        return $this->hasMany(Artigo::class);
    }
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$db = $capsule->getConnection();
$db->unprepared('
    create table pedidos (id integer primary key);
    create table artigos (id integer primary key, pedido_id int,
        nome text);
    insert into pedidos (id) values (1), (2), (3);
    insert into artigos (pedido_id, nome) values
        (1, "giz"), (1, "cola"), (1, "bloco"), (2, "mapa")');

$db->enableQueryLog();
$pedidos = Pedido::query()->with('artigos')
    ->orderBy('id')->limit(2)->get();
foreach ($db->getQueryLog() as ['query' => $sql]) {
    echo str_replace('"', '', $sql), "\n";
}
echo "with: ", $pedidos->count(), " pedidos, ",
    $pedidos->pluck('artigos')->flatten()->count(), " artigos\n";

$linhas = Pedido::query()
    ->join('artigos', 'artigos.pedido_id', '=', 'pedidos.id')
    ->orderBy('pedidos.id')->limit(2)->get();
echo "join: ", $linhas->count(), " linhas, ",
    $linhas->unique('pedido_id')->count(), " pedido\n";
```

```output
select * from pedidos order by id asc limit 2
select * from artigos where artigos.pedido_id in (1, 2)
with: 2 pedidos, 4 artigos
join: 2 linhas, 1 pedido
```

```notes
44 = "Dois comandos: os pedidos, depois os artigos deles com `IN`."
53 = "Aqui o `limit(2)` conta linhas do join, não pedidos."
```

## incidente-pagina.log

{{quiz:c2-incident-6}}

# O contexto lembra de tudo

- Na transação, o contexto de persistência é um mapa id → entidade: o mesmo id devolve o mesmo objeto, sem segundo SELECT.
- O Hibernate guarda uma foto ao carregar; no flush, antes do commit, compara e faz UPDATE só do que mudou. save() numa entidade gerenciada é redundante.
- Fora da transação a entidade fica detached: mudar não gera SQL, e save() dela vira merge, com SELECT e depois UPDATE.
- Qualquer set numa entidade managed vira UPDATE no commit, mesmo que eu só quisesse formatar a resposta.

## ideia.md

```md
# O contexto lembra de tudo
- **Mapa de identidade**: dentro da transação, um id, uma instância.
- **Foto**: ao carregar, o Hibernate guarda o estado de cada entidade.
- **Flush**: antes do COMMIT, e antes de consulta que dependa do que mudou.
- **Dirty checking**: no flush, compara com a foto e faz UPDATE só das alteradas.
- Estados: **transient** (new), **managed** (no contexto), **detached** (contexto fechado). Há também removed.
```

```notes
3 = "Mudar para o mesmo valor não gera UPDATE (conferido no Hibernate 6.6)."
5 = "Por padrão o UPDATE grava todas as colunas; @DynamicUpdate grava só as alteradas."
```

```panel
kind = "flow"
title = "A vida de uma entidade"
steps = [
  "new",
  "persist ou findById",
  "flush + COMMIT",
  "contexto fecha",
  "save()",
]
```

## ContextoDePersistencia.java

```java
import java.util.*;

public class ContextoDePersistencia {
    static class Cliente {
        final long id;
        String nome;
        Cliente(long id, String nome) {
            this.id = id;
            this.nome = nome;
        }
    }
    static Map<Long, String> tabela =
        new TreeMap<>(Map.of(1L, "Ana", 2L, "Bia"));
    static void sql(String s) {
        System.out.println("  SQL: " + s);
    }

    static class EntityManager {
        Map<Long, Cliente> gerenciadas = new HashMap<>();
        Map<Long, String> fotos = new HashMap<>();

        Cliente find(long id) {
            var c = gerenciadas.get(id);
            if (c != null) return c;
            sql("select ... where id = " + id);
            c = new Cliente(id, tabela.get(id));
            gerenciadas.put(id, c);
            fotos.put(id, c.nome);
            return c;
        }
        Cliente merge(Cliente detached) {
            var c = find(detached.id);
            c.nome = detached.nome;
            return c;
        }
        void flush() {
            for (var c : gerenciadas.values())
                if (!c.nome.equals(fotos.get(c.id))) {
                    sql("update ... set nome = '"
                        + c.nome + "'");
                    tabela.put(c.id, c.nome);
                    fotos.put(c.id, c.nome);
                }
        }
        void close() {
            gerenciadas.clear();
            fotos.clear();
        }
    }

    public static void main(String[] args) {
        System.out.println("1) find(1) duas vezes:");
        var em = new EntityManager();
        var a = em.find(1);
        System.out.println("  mesma instância? "
            + (a == em.find(1)));
        System.out.println("2) setNome, sem save():");
        a.nome = "Ana Souza";
        em.flush();
        System.out.println("3) commit sem mudança:");
        em.flush();
        System.out.println("  (nenhum UPDATE)");
        System.out.println("4) depois do commit:");
        em.close(); // a fica detached
        a.nome = "Ana S.";
        System.out.println("  banco: " + tabela.get(1L));
        System.out.println("5) save() da detached:");
        var em2 = new EntityManager();
        var b = em2.merge(a);
        System.out.println("  outra instância? "
            + (b != a));
        em2.flush();
    }
}
```

```output
1) find(1) duas vezes:
  SQL: select ... where id = 1
  mesma instância? true
2) setNome, sem save():
  SQL: update ... set nome = 'Ana Souza'
3) commit sem mudança:
  (nenhum UPDATE)
4) depois do commit:
  banco: Ana Souza
5) save() da detached:
  SQL: select ... where id = 1
  outra instância? true
  SQL: update ... set nome = 'Ana S.'
```

```notes
24 = "Mapa de identidade: já está no contexto, nada de SQL."
38 = "Dirty checking: compara com a foto do carregamento."
```

## armadilha.java

{{quiz:c3-trap-1}}

# A Session lembra de tudo {track=python}

- A Session guarda um mapa de identidade: uma chave primária, um objeto; get() de um objeto que ela já tem não gera SQL.
- Ela anota o que mudei e, no flush, faz UPDATE só dessas colunas. O flush acontece no commit e, com autoflush, antes de uma consulta; não existe save().
- commit() expira os objetos: o próximo acesso recarrega. Fora da Session eles ficam detached, e merge() traz um de volta.
- Qualquer mudança num objeto carregado vira SQL no commit, mesmo que eu só quisesse formatar a resposta.

## ideia.md

```md
# A Session lembra de tudo
- **Mapa de identidade**: dentro da Session, uma chave primária, uma instância.
- **Unit of work**: as mudanças são anotadas e gravadas no **flush**, em ordem.
- **Autoflush**: antes de uma consulta, o que está pendente é enviado.
- **Commit** expira os atributos carregados: ler um deles recarrega numa transação nova.
- Estados: **transient**, **pending**, **persistent**, **detached**. Há também deleted.
```

```notes
2 = "get() procura primeiro no mapa; a chave é a classe mais a chave primária."
5 = "`expire_on_commit=False` desliga a expiração."
```

```panel
kind = "flow"
title = "A vida de um objeto"
steps = [
  "transient",
  "add()",
  "flush + commit",
  "a Session fecha",
  "merge()",
]
```

## contexto_de_persistencia.py

```python
import os

from sqlalchemy import create_engine, event, select
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, mapped_column)

class Base(DeclarativeBase):
    pass

class Cliente(Base):
    __tablename__ = "cliente"
    id: Mapped[int] = mapped_column(primary_key=True)
    nome: Mapped[str]
    cidade: Mapped[str]

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add(Cliente(id=1, nome="Ana", cidade="Faro"))

@event.listens_for(engine, "before_cursor_execute")
def mostrar(conn, cursor, comando, *args):
    partes = comando.split()
    fim = partes.index("WHERE")
    if partes[0] == "SELECT":
        print("  SQL: SELECT ...", *partes[fim:fim + 2])
    else:
        print("  SQL:", *partes[:fim])

with Session(engine) as session:
    print("1) get(1) duas vezes:")
    a = session.get(Cliente, 1)
    print("  mesma instância?", a is session.get(Cliente, 1))
    print("2) nome novo, depois uma consulta:")
    a.nome = "Ana Souza"
    session.scalars(select(Cliente).where(
        Cliente.cidade == "Faro")).all()
    print("3) commit:")
    session.commit()
    print("4) ler o nome depois do commit:")
    print(" ", a.nome)

print("5) sessão fechada:")
a.nome = "Ana S."  # a está detached
print("  nenhum SQL")
print("6) merge() numa sessão nova:")
with Session(engine) as session, session.begin():
    b = session.merge(a)
    print("  outra instância?", b is not a)
```

```output
1) get(1) duas vezes:
  SQL: SELECT ... WHERE cliente.id
  mesma instância? True
2) nome novo, depois uma consulta:
  SQL: UPDATE cliente SET nome=%s::VARCHAR
  SQL: SELECT ... WHERE cliente.cidade
3) commit:
4) ler o nome depois do commit:
  SQL: SELECT ... WHERE cliente.id
  Ana Souza
5) sessão fechada:
  nenhum SQL
6) merge() numa sessão nova:
  SQL: SELECT ... WHERE cliente.id
  outra instância? True
  SQL: UPDATE cliente SET nome=%s::VARCHAR
```

```notes
33 = "Mapa de identidade: já está lá, nada de SQL."
35 = "Nada é enviado aqui; a consulta abaixo faz o flush antes."
48 = "merge() carrega a linha, copia o estado e devolve outro objeto."
```

## armadilha.py

{{quiz:c3-trap-2}}

# Linhas viram cópias {track=go}

- O pgx não guarda contexto nem snapshot: cada leitura cria valores novos.
- Mudar um campo muda só a minha struct; o banco muda quando envio o UPDATE.
- Atribuir uma struct a copia, e o range me entrega uma cópia de cada elemento.
- RowsAffected diz quantas linhas uma escrita alterou.

## ideia.md

```md
# Linhas viram cópias
- Ler o mesmo id duas vezes envia duas consultas e cria **duas structs**.
- Não há dirty checking: mudar um campo não envia SQL.
- A escrita é explícita: `Exec` com `UPDATE`, conferindo `RowsAffected`.
- Em `for _, p := range lista`, `p` é uma **cópia**: para mudar o elemento, uso `lista[i]`.
- Ter uma instância por id é trabalho meu: um `map[int]*Cliente` no escopo da requisição.
```

```notes
3 = "Dirty checking é o que um ORM faz no commit. O pgx não tem."
```

## copias.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

type cliente struct {
	ID   int
	Nome string
}

func buscar(ctx context.Context, banco *pgx.Conn, id int) *cliente {
	linhas, _ := banco.Query(ctx,
		"SELECT id, nome FROM cliente WHERE id = $1", id)
	c, err := pgx.CollectExactlyOneRow(linhas,
		pgx.RowToAddrOfStructByPos[cliente])
	checar(err)
	return c
}

func main() {
	ctx := context.Background()
	banco, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	checar(err)
	defer banco.Close(ctx)
	_, err = banco.Exec(ctx, `CREATE TABLE cliente (id int, nome text);
		INSERT INTO cliente VALUES (1, 'Ana')`)
	checar(err)

	a, b := buscar(ctx, banco, 1), buscar(ctx, banco, 1)
	fmt.Println("mesmo ponteiro?", a == b)

	a.Nome = "Ana Souza"
	fmt.Println("depois de mudar o campo:", buscar(ctx, banco, 1).Nome)

	tag, err := banco.Exec(ctx,
		"UPDATE cliente SET nome = $1 WHERE id = $2", a.Nome, a.ID)
	checar(err)
	fmt.Println("depois do UPDATE:", buscar(ctx, banco, 1).Nome,
		"| linhas:", tag.RowsAffected())
	fmt.Println("a outra cópia:", b.Nome)
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
mesmo ponteiro? false
depois de mudar o campo: Ana
depois do UPDATE: Ana Souza | linhas: 1
a outra cópia: Ana
```

```notes
34 = "Duas leituras, duas structs."
40 = "Só esta linha muda o banco."
```

## armadilha.go

{{quiz:c3-trap-3}}

# Linhas do pg são objetos comuns {track=js-ts}

- O pg não guarda contexto nem foto: cada leitura cria objetos novos.
- Mudar uma propriedade muda só o meu objeto; o banco muda quando mando o UPDATE.
- Atribuir ou copiar um array não duplica os objetos dentro dele.
- rowCount diz quantas linhas a escrita tocou, e RETURNING devolve os valores novos.

## ideia.md

```md
# Linhas são objetos comuns
Ler o mesmo id duas vezes manda duas consultas e cria **dois objetos**.
Não há dirty checking: mudar uma propriedade não manda SQL.
A escrita é explícita: `UPDATE`, conferindo o `rowCount`.
`const b = a` e `[...linhas]` compartilham os objetos; `{ ...a }` copia só o primeiro nível.
`sort` reordena o próprio array; `toSorted` devolve outro.
Uma instância por id é trabalho meu: um `Map` dentro do pedido.
```

```notes
3 = "Dirty checking é o que um ORM faz no commit; o `pg` não tem."
```

## copias.ts

```typescript
import pg from "pg";

type Cliente = { id: number; nome: string };

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(`
CREATE TABLE cliente (id int, nome text);
INSERT INTO cliente VALUES (1, 'Ana')`);

async function buscar(id: number): Promise<Cliente> {
  const r = await db.query<Cliente>(
    "SELECT id, nome FROM cliente WHERE id = $1", [id]);
  return r.rows[0]!;
}

const a = await buscar(1);
const b = await buscar(1);
console.log("mesmo objeto?", a === b);

a.nome = "Ana Souza";
console.log("depois de mudar a propriedade:", (await buscar(1)).nome);

const r = await db.query(
  "UPDATE cliente SET nome = $1 WHERE id = $2", [a.nome, a.id]);
console.log("depois do UPDATE:", (await buscar(1)).nome,
  "| linhas:", r.rowCount);
console.log("a outra cópia:", b.nome);
await db.end();
```

```output
mesmo objeto? false
depois de mudar a propriedade: Ana
depois do UPDATE: Ana Souza | linhas: 1
a outra cópia: Ana
```

```notes
19 = "Duas leituras, dois objetos."
24 = "Só esta chamada muda o banco."
```

## armadilha.ts

{{quiz:c3-trap-4}}

# Linhas viram cópias {track=kotlin}

- A DSL do Exposed não guarda contexto nem fotografia: cada consulta monta linhas novas.
- `copy()` muda só o meu objeto; o banco muda quando eu chamo `update`.
- Duas leituras podem dar data classes iguais que não são o mesmo objeto.
- Ler, somar e gravar pode perder a mudança de outra requisição: `it[preco] = preco + 5` calcula no banco.

## ideia.md

```md
# Linhas viram cópias
Uma `ResultRow`, ou a data class que monto a partir dela, é uma foto do momento da consulta.
Nada observa o objeto: sem `update`, nada é gravado.
`update` devolve quantas linhas mudou: 0 quer dizer que a condição não casou.
Uma condição no `where`, como o valor antigo ou uma versão, detecta que alguém mudou a linha.
`updateReturning` devolve os valores novos no mesmo comando (PostgreSQL).
```

```notes
3 = "Uma data class com `val` deixa isso visível: mudar gera outro objeto."
```

## copias.kt

```kotlin
import org.jetbrains.exposed.v1.core.*
import org.jetbrains.exposed.v1.core.statements.StatementContext
import org.jetbrains.exposed.v1.jdbc.*
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.transactions.inTopLevelTransaction

object Produtos : Table("produto") {
    val id = integer("id")
    val preco = integer("preco")
    override val primaryKey = PrimaryKey(id)
}

data class Produto(val id: Int, val preco: Int)

fun ler(): Produto {
    val linha = Produtos.selectAll()
        .where { Produtos.id eq 1 }.single()
    return Produto(linha[Produtos.id], linha[Produtos.preco])
}

// outra requisição: transação própria, commit na hora
fun outraSoma5() = inTopLevelTransaction {
    Produtos.update({ Produtos.id eq 1 }) {
        it[preco] = preco + 5
    }
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"))
    transaction {
        SchemaUtils.drop(Produtos)
        SchemaUtils.create(Produtos)
        Produtos.insert {
            it[id] = 1
            it[preco] = 10
        }
    }
    val primeiro = transaction {
        val a = ler()
        val b = ler()
        println(
            "duas leituras: iguais ${a == b}, o mesmo ${a === b}"
        )

        val maisCaro = a.copy(preco = 99)
        println("cópia ${maisCaro.preco}, banco ${ler().preco}")
        a
    }
    transaction {
        val lido = ler().preco
        outraSoma5()
        Produtos.update({ Produtos.id eq 1 }) {
            it[preco] = lido + 5
        }
        println("ler e gravar: ${ler().preco}, não 20")
    }
    transaction {
        outraSoma5()
        Produtos.update({ Produtos.id eq 1 }) {
            it[preco] = preco + 5
        }
        println("calculado no banco: ${ler().preco}")
    }
    println("o objeto do começo: ${primeiro.preco}")
}
```

```output
duas leituras: iguais true, o mesmo false
cópia 99, banco 10
ler e gravar: 15, não 20
calculado no banco: 25
o objeto do começo: 10
```

```notes
45 = "Um objeto novo; a linha segue com 10."
53 = "O valor foi lido antes do outro commit: os 5 dele somem."
60 = "`preco` aqui é a coluna: o PostgreSQL soma ao valor atual."
```

## armadilha.kt

{{quiz:c3-trap-5}}

# Cada leitura monta modelos novos {track=php}

- O Eloquent não tem contexto de persistência: toda leitura monta um modelo novo.
- Uma mudança vive no meu objeto até o `save()`.
- `save()` descobre o que mudou comparando com os valores que leu.
- `increment()` soma no banco; ler, somar e salvar pode perder a mudança de outro.

## ideia.md

```md
# Cada leitura monta modelos novos
Um modelo é a cópia de uma linha, tirada no momento da consulta.
Cada coluna vira uma propriedade dele, como `$p->preco`.
Nada o observa: sem `save()`, nada é gravado.
`refresh()` lê a linha de novo para este mesmo objeto.
`update()` num modelo preenche os atributos e salva.
```

## copias.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Model;

/**
 * @property string $situacao
 * @property string $nota
 */
final class Pedido extends Model
{
    public $timestamps = false;
    protected $guarded = [];
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$db = $capsule->getConnection();
$db->unprepared('
    create table pedidos (id integer primary key,
        situacao text, nota text)');
Pedido::query()->create(['situacao' => 'novo', 'nota' => '-']);

$primeiro = Pedido::query()->findOrFail(1);
$segundo = Pedido::query()->findOrFail(1);
echo "mesmo objeto: ",
    var_export($primeiro === $segundo, true), "\n";

$primeiro->situacao = 'pago';
$primeiro->save();
echo "o segundo ainda diz: ", $segundo->situacao, "\n";

$segundo->nota = 'presente';
$db->enableQueryLog();
$segundo->save();
foreach ($db->getQueryLog() as ['query' => $sql]) {
    echo str_replace('"', '', $sql), "\n";
}
$segundo->refresh();
echo "depois do refresh: ", $segundo->situacao, ", ",
    $segundo->nota, "\n";
```

```output
mesmo objeto: false
o segundo ainda diz: novo
update pedidos set nota = ? where id = ?
depois do refresh: pago, presente
```

```notes
34 = "Mesmo id, duas leituras, dois objetos."
46 = "O `refresh()` traz também a mudança do primeiro objeto."
```

## armadilha.php

{{quiz:c3-trap-6}}

# Quando o contexto fecha

- LazyInitializationException é lazy tocado com o contexto fechado, em geral no controller ou no JSON.
- A correção é carregar na transação o que o caso de uso usa: fetch join, @EntityGraph ou DTO. EAGER e open-in-view só escondem.
- O open-in-view, ligado por padrão no Spring Boot, segura a conexão até o fim da requisição. Eu desligo.
- Padrões do JPA: para-muitos LAZY, para-um EAGER. Eu marco @ManyToOne e @OneToOne como LAZY.

## ideia.md

```md
# Quando o contexto fecha
- **LazyInitializationException**: proxy tocado sem contexto ("no Session").
- O Spring Boot liga o **open-in-view**: o contexto fica aberto até a resposta sair.
- O preço: SELECT escondido ao gerar o **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) e conexão presa a requisição inteira.
- Eu desligo: `spring.jpa.open-in-view=false`. O lazy escondido vira exceção nos testes.
- Correção: carregar **na transação** o que o caso de uso usa: fetch join, `@EntityGraph` ou DTO.
```

```notes
3 = "Na subida vem o WARN \"spring.jpa.open-in-view is enabled by default\"."
```

```panel
kind = "table"
title = "Padrões de fetch do JPA"
caption = "Em JPQL, um @ManyToOne EAGER ainda pode virar uma consulta extra por linha."
header = ["Anotação", "Padrão", "O que eu faço"]
rows = [
  ["`@OneToMany`, `@ManyToMany`", "LAZY", "deixo LAZY"],
  ["`@ManyToOne`, `@OneToOne`", "EAGER", "marco LAZY"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-1}}

## incidente-pool.log

{{quiz:c4-incident-2}}

# Quando a Session fecha {track=python}

- DetachedInstanceError é um atributo lazy ou expirado acessado depois que a Session fechou, em geral na resposta.
- A correção é carregar dentro da Session o que o caso de uso usa, com uma opção de carga ou um select de colunas, e devolver dados simples.
- A Session segura a conexão da primeira consulta até commit, rollback ou close. Não deixo transação aberta durante uma chamada lenta.
- Muitos-para-um também é lazy="select". expire_on_commit=False mantém, depois do commit, o que já estava carregado.

## ideia.md

```md
# Quando a Session fecha
- **DetachedInstanceError**: "is not bound to a Session".
- Uma **Session por requisição**, aberta por uma dependência: a conexão fica emprestada desde a primeira consulta.
- O preço de uma requisição longa: o pool (5 + 10 de overflow por padrão) acaba enquanto todos esperam.
- `lazy="raise"` ou `raiseload("*")` fazem a consulta escondida virar erro nos testes.
- Correção: carregar **dentro do bloco** o que a resposta usa e converter em dict ou schema.
```

```notes
4 = "Pool padrão: `pool_size=5`, `max_overflow=10`, `pool_timeout=30`."
```

```panel
kind = "table"
title = "Estratégias de carga declaradas no relacionamento"
header = ["lazy=", "No acesso", "Uso"]
rows = [
  ['`"select"` (padrão)', "roda uma consulta", "opções da consulta substituem"],
  ['`"selectin"`, `"joined"`', "já está carregado", "sempre necessário"],
  ['`"raise"`', "dá erro", "achar consultas escondidas"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-3}}

## incidente-pool.log

{{quiz:c4-incident-4}}

# Linhas abertas seguram a conexão {track=go}

- Um Query no pool fica com uma conexão até as Rows fecharem.
- Um return antecipado não as fecha.
- Uma consulta dentro do loop pega uma segunda conexão.
- rows.Err() diz se a lista está completa.

## ideia.md

```md
# Linhas abertas seguram a conexão
- `pool.Query` pega uma conexão e só a devolve quando as **Rows** fecham.
- `defer rows.Close()` logo depois de conferir o erro cobre todo `return`.
- `pgx.CollectRows` lê tudo e fecha: aí posso consultar de novo.
- `rows.Next()` retorna false no fim **e** na falha: `rows.Err()` diz qual foi.
```

```notes
2 = "`QueryRow` a devolve dentro do `Scan`."
```

## incidente-aninhado.log

{{quiz:c4-incident-5}}

## incidente-pool.log

{{quiz:c4-incident-6}}

# As conexões do pool são emprestadas {track=js-ts}

- pool.query pega uma conexão, roda e devolve sozinho.
- Com pool.connect() o cliente é meu até o release(), que vai no finally.
- Passou do max, o pedido espera na fila; connectionTimeoutMillis limita essa espera.
- Uma conexão parada que cai emite error no pool: preciso de um ouvinte.

## ideia.md

```md
# Conexões são emprestadas
pool.query: pega, roda, devolve
pool.connect: minha até client.release()
release mora no finally, uma vez só
max: 10 conexões por padrão
connectionTimeoutMillis: 0 = espera para sempre
pool.on("error", ...): erro de conexão parada
```

```notes
7 = "Sem ouvinte, um `error` emitido derruba o processo do Node."
```

```panel
kind = "table"
title = "Duas formas de consultar"
header = ["Forma", "Quem devolve a conexão"]
rows = [
  ["`pool.query`", "o pool, ao fim da consulta"],
  ["`pool.connect` + `client.query`", "eu, com `client.release()`"],
]
```

## incidente-vazamento.log

{{quiz:c4-incident-7}}

## incidente-fila.log

{{quiz:c4-incident-8}}

# Quando o bloco da transação fecha {track=kotlin}

- Uma `Query` só roda dentro de uma transação: percorrida fora de uma, ela falha.
- Linhas já lidas, e objetos montados a partir delas, podem sair do bloco.
- O bloco segura a conexão do primeiro comando até o fim, chamadas lentas incluídas.
- Com o pool Hikari cheio, uma nova requisição espera até `connectionTimeout` e então falha.

## ideia.md

```md
# Quando o bloco da transação fecha
`transaction { }` devolve o último valor do bloco, e a conexão volta ao pool.
Transformo as linhas nos meus objetos **dentro** do bloco, com `map` ou `toList()`.
HTTP, e-mail e filas ficam **fora**: antes do bloco, ou depois que ele volta.
Um `transaction { }` aninhado entra no de fora e usa a mesma conexão.
`inTopLevelTransaction { }` pega uma **segunda** conexão com a primeira ainda presa.
```

```panel
kind = "table"
title = "O que pode sair do bloco"
header = ["Valor", "Usado fora"]
rows = [
  ["`Query` ainda não percorrida", "falha: sem transação"],
  ["`toList()` de linhas", "funciona"],
  ["minha data class", "funciona"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-9}}

## incidente-pool.log

{{quiz:c4-incident-10}}

# A conexão e a consulta tardia {track=php}

- O Laravel conecta na primeira consulta, e o PHP-FPM larga a conexão quando a requisição acaba.
- Cada worker ocupado do FPM segura a própria conexão, inclusive nas chamadas lentas.
- `Model::preventLazyLoading()` fora de produção transforma um `with()` esquecido em exceção.
- `toArray()` e `toJson()` incluem as relações já carregadas.

## ideia.md

```md
# A conexão e a consulta tardia
O **FPM** (FastCGI Process Manager) roda uma requisição por vez em cada worker.
Então as conexões em uso chegam a `pm.max_children` vezes o número de máquinas.
O **PostgreSQL** recusa conexões novas além de `max_connections`.
Deixo HTTP e e-mail fora da requisição, ou faço com que sejam curtos.
`DB::disconnect()` devolve a conexão antes da hora, como antes de uma chamada lenta.
Um pooler na frente do PostgreSQL divide poucas conexões do servidor entre muitos clientes.
```

```notes
1 = "Com `PDO::ATTR_PERSISTENT`, a conexão fica no worker entre as requisições."
```

## incidente-lazy.log

{{quiz:c4-incident-11}}

## incidente-pool.log

{{quiz:c4-incident-12}}

# Mais fundo: o contexto é um cache

- Bulk update em JPQL passa por fora do contexto: @Modifying(clearAutomatically = true), e flushAutomatically se houver mudança pendente.
- readOnly = true com Hibernate põe o flush em MANUAL e não guarda fotos: sem dirty checking, menos memória e CPU.
- Exportar milhões de entidades enche o contexto: Stream com fetch size e clear() em lotes, StatelessSession, ou DTO com JdbcClient.
- Em entidade: equals por id com checagem de null, hashCode que não depende do id, instanceof e getter, porque o proxy é subclasse.

## incidente-bulk.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# O contexto cresce e não vê o que passa por fora
- `@Transactional(readOnly = true)` com Hibernate: flush **MANUAL**, sessão read-only, sem fotos, sem dirty checking.
- Economiza memória e CPU (Central Processing Unit, Unidade Central de Processamento), e chama `Connection.setReadOnly(true)`, uma dica ao driver.
- Toda entidade carregada fica no contexto até o fim da transação: exportar milhões termina em OOM (Out Of Memory, Sem Memória), o `OutOfMemoryError`.
- Saídas: Stream com fetch size e `entityManager.clear()` a cada poucos milhares; `StatelessSession`, que não tem contexto; ou DTO com JdbcClient, o que eu prefiro para exportar.
```

```notes
5 = "No PostgreSQL, o fetch size só vale com autocommit desligado, isto é, dentro de transação."
```

## IdNoHash.java

```java
import java.util.*;

public class IdNoHash {
    static class PorId {
        Long id;
        @Override public boolean equals(Object o) {
            return o instanceof PorId p
                && Objects.equals(id, p.id);
        }
        @Override public int hashCode() {
            return Objects.hash(id);
        }
    }

    static class Seguro {
        Long id;
        Long getId() { return id; }
        @Override public boolean equals(Object o) {
            if (this == o) return true;
            return o instanceof Seguro s
                && id != null && id.equals(s.getId());
        }
        @Override public int hashCode() {
            return getClass().hashCode();
        }
    }

    public static void main(String[] a) {
        var p = new PorId();
        var set = new HashSet<PorId>();
        set.add(p);  // id ainda null
        p.id = 42L;  // o persist gerou o id
        System.out.println("hash do id: contains = "
            + set.contains(p));

        var s = new Seguro();
        var set2 = new HashSet<Seguro>();
        set2.add(s);
        s.id = 42L;
        System.out.println("hash da classe: contains = "
            + set2.contains(s));
    }
}
```

```output
hash do id: contains = false
hash da classe: contains = true
```

```notes
10 = "O @Data do Lombok gera equals e hashCode assim, mas com todos os campos, inclusive as associações lazy."
11 = "O hash muda quando o id sai de null: o objeto fica no balde antigo."
20 = "instanceof, não getClass(): o proxy do Hibernate (lazy ou getReference) é uma subclasse gerada da entidade."
21 = "Pelo getter: no proxy, o campo id fica null até ele inicializar."
24 = "Parece estranho, mas não muda no persist. Custa só em Sets enormes da mesma entidade."
```

# Mais fundo: a Session é um cache {track=python}

- Um update() do ORM pela Session também atualiza os objetos carregados; SQL em text() passa por fora, e eu faço refresh ou expire depois.
- Um select de colunas devolve linhas que não são rastreadas: nada para o flush e menos memória.
- Exportar milhões de entidades: yield_per as monta em lotes em vez de todas de uma vez; melhor ainda, selecionar só as colunas.
- Em entidade, a igualdade padrão é a identidade. Se escrevo __eq__ e __hash__, uso uma chave de negócio que nunca muda, não o id gerado no flush.

## incidente-bulk.log

{{quiz:c5-incident-2}}

## ideia.md

```md
# A Session não vê o que passa por fora
- `session.execute(update(Pedido)...)` sincroniza os objetos já carregados.
- `session.execute(text("update ..."))` não: os objetos ficam com os valores velhos até **expire** ou **refresh**.
- O mapa de identidade segura objetos limpos de forma **fraca**: quem segura a memória é a lista que você guarda.
- `.all()` monta todos os objetos antes do laço; `execution_options(yield_per=1000)` vai de 1000 em 1000.
- Para exportar, seleciono **colunas** e gravo cada linha conforme chega.
```

```notes
5 = "yield_per também pede ao driver um cursor em streaming, quando ele tem um."
```

## id_no_hash.py

```python
import os

from sqlalchemy import create_engine
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, mapped_column)

class Base(DeclarativeBase):
    pass

class PorId(Base):
    __tablename__ = "por_id"
    id: Mapped[int] = mapped_column(primary_key=True)

    def __eq__(self, outro):
        return (isinstance(outro, PorId)
                and self.id == outro.id)

    def __hash__(self):
        return hash(self.id)

class PorPadrao(Base):  # sem __eq__ nem __hash__
    __tablename__ = "por_padrao"
    id: Mapped[int] = mapped_column(primary_key=True)

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)

with Session(engine) as session:
    a, b = PorId(), PorPadrao()
    conj_a, conj_b = {a}, {b}  # o id ainda é None
    session.add_all([a, b])
    session.flush()  # o banco gera o id
    print(f"hash do id: id={a.id} "
          f"no set? {a in conj_a}")
    print(f"hash padrão: id={b.id} "
          f"no set? {b in conj_b}")
```

```output
hash do id: id=1 no set? False
hash padrão: id=1 no set? True
```

```notes
18 = "O hash depende do id, que ainda é None antes do flush."
30 = "Cada set arquiva o objeto com o hash que ele tem agora."
32 = "O id é atribuído aqui, e o objeto fica no balde antigo."
```

# Grandes volumes e structs velhas {track=go}

- Um UPDATE em massa muda linhas, não as structs que já li.
- Gravar uma struct velha inteira devolve valores antigos: atualizo só o que mudei.
- CollectRows guarda todas as linhas; ForEachRow ou Next tratam uma por vez.
- Um pgx.Batch envia muitos comandos numa ida e volta.

## ideia.md

```md
# Grandes volumes e structs velhas
- Uma slice de structs é uma foto do momento da consulta: escritas posteriores não chegam nela.
- `UPDATE ... WHERE` trata um milhão de linhas sem trazer nenhuma.
- **CollectRows** monta a slice inteira: milhões de linhas podem terminar em **OOM** (Out Of Memory).
- `pgx.ForEachRow` lê cada linha nas mesmas variáveis e chama a minha função.
- Um **pgx.Batch** enfileira comandos e os envia juntos: uma ida e volta.
```

```notes
3 = "A contagem volta no command tag."
```

## fluxo.go

```go
package main

import (
	"context"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
)

const consulta = "SELECT g::int FROM generate_series(1, 100000) g"

func main() {
	ctx := context.Background()
	banco, err := pgx.Connect(ctx, os.Getenv("DATABASE_URL"))
	checar(err)
	defer banco.Close(ctx)

	linhas, err := banco.Query(ctx, consulta)
	checar(err)
	todas, err := pgx.CollectRows(linhas, pgx.RowTo[int])
	checar(err)
	fmt.Println("CollectRows: valores na memória de uma vez:", len(todas))

	linhas, err = banco.Query(ctx, consulta)
	checar(err)
	var v, soma int
	tag, err := pgx.ForEachRow(linhas, []any{&v}, func() error {
		soma += v // uma linha por vez
		return nil
	})
	checar(err)
	fmt.Println("ForEachRow: linhas vistas:", tag.RowsAffected(),
		"| soma:", soma)
}

func checar(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
CollectRows: valores na memória de uma vez: 100000
ForEachRow: linhas vistas: 100000 | soma: 5000050000
```

```notes
21 = "Os 100000 valores ficam na slice."
29 = "`v` é sobrescrito a cada linha."
```

## incidente-bulk.log

{{quiz:c5-incident-3}}

# Grandes volumes e objetos velhos {track=js-ts}

- Um UPDATE em conjunto muda as linhas, não os objetos que eu já li.
- Gravar um objeto velho inteiro devolve valores antigos: atualizo só o que mudei.
- O result.rows guarda todas as linhas: leio grandes tabelas em lotes, pelo último id.
- Muitas linhas vão num comando só, com arrays e unnest.

## ideia.md

```md
# Grandes volumes e objetos velhos
Um objeto lido é uma foto do momento: escritas depois não chegam nele.
`UPDATE ... WHERE` trata um milhão de linhas sem trazer nenhuma.
`db.query` monta `rows` inteiro: milhões de linhas podem acabar em **OOM** (Out Of Memory).
Em lotes: `WHERE id > $1 ORDER BY id LIMIT 1000`, com o último id lido.
`INSERT ... SELECT * FROM unnest($1::int[], $2::text[])` leva um array por coluna.
```

```notes
3 = "O `rowCount` diz quantas linhas mudaram."
```

## lotes-por-id.ts

```typescript
import pg from "pg";

const db = new pg.Client({ connectionString: process.env.DATABASE_URL });
await db.connect();
await db.query(`
CREATE TABLE venda (id int PRIMARY KEY);
INSERT INTO venda SELECT generate_series(1, 100000)`);

const tudo = await db.query("SELECT id FROM venda");
console.log("de uma vez: linhas na memória:", tudo.rows.length);

let ultimo = 0;
let consultas = 0;
let maior = 0;
let soma = 0;
while (true) {
  const { rows } = await db.query<{ id: number }>(
    "SELECT id FROM venda WHERE id > $1 ORDER BY id LIMIT 1000",
    [ultimo]);
  consultas++;
  if (rows.length === 0) break;
  maior = Math.max(maior, rows.length);
  for (const r of rows) soma += r.id; // um lote por vez
  ultimo = rows.at(-1)!.id;
}
console.log(`em lotes: ${consultas} consultas, `
  + `no máximo ${maior} linhas, soma ${soma}`);
await db.end();
```

```output
de uma vez: linhas na memória: 100000
em lotes: 101 consultas, no máximo 1000 linhas, soma 5000050000
```

```notes
9 = "Os 100000 objetos existem ao mesmo tempo."
22 = "Nunca há mais que um lote na mão."
```

## incidente-envio.log

{{quiz:c5-incident-4}}

# Mais fundo: escrita em massa e valores velhos {track=kotlin}

- `update`, `deleteWhere` e SQL cru mudam linhas, não os objetos que já li.
- `toList()` guarda todas as linhas: tabelas grandes eu leio em lotes, pelo último id.
- `batchInsert` envia muitas linhas como um lote JDBC.
- Uma data class com id em `var` se perde num `HashSet` quando o id muda.

## ideia.md

```md
# Mais fundo: escrita em massa e valores velhos
Um objeto que li é uma foto daquele momento: depois de uma escrita em massa, leio de novo.
`exec("...")` roda SQL cru; o Exposed não atualiza nada do que tenho em mãos.
Para milhões de linhas: `where { id greater ultimo }`, `orderBy(id)`, `limit(1000)`.
`batchInsert` usa lotes **JDBC** (Java Database Connectivity).
Uma data class gera `equals` e `hashCode` com as propriedades do construtor, inclusive as `var`.
```

```notes
5 = "Igualdade por id pede um hash que não muda, e dois objetos sem id não são iguais."
```

## id_no_hash.kt

```kotlin
data class PorData(var id: Int? = null, val titulo: String)

class PorId(var id: Int? = null) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        return other is PorId && id != null && id == other.id
    }

    override fun hashCode() = javaClass.hashCode()
}

fun main() {
    val chamado = PorData(titulo = "impressora") // ainda sem id
    val conjunto = hashSetOf(chamado)
    chamado.id = 42 // o insert gerou o id
    println("data class: contém = ${chamado in conjunto}")

    val outro = PorId()
    val conjunto2 = hashSetOf(outro)
    outro.id = 42
    println("hash da classe: contém = ${outro in conjunto2}")
}
```

```output
data class: contém = false
hash da classe: contém = true
```

```notes
1 = "O id é propriedade do construtor, então entra no hash."
9 = "Parece estranho, mas não muda quando o id chega."
```

## incidente-bulk.log

{{quiz:c5-incident-5}}

# Mais fundo: escrever e ler em massa {track=php}

- Um `update()` em massa numa consulta vai direto à tabela, sem montar modelos.
- `all()` e `get()` montam todos os modelos antes de retornar; `lazyById()` lê em lotes.
- `chunk()` pagina por offset, `chunkById()` continua depois do último id visto.
- O resultado inteiro de uma consulta chega ao driver antes de o PHP ler a primeira linha.

## incidente-bulk.log

{{quiz:c5-incident-6}}

## ideia.md

```md
# Modelos em massa
`Produto::query()->where(...)->update([...])` é um `UPDATE` só: nenhum modelo é lido para isso.
`lazyById()` e `chunkById()` pedem o próximo lote depois do último id visto.
`cursor()` envia uma consulta só e monta um modelo por vez.
Um filtro como `where('feita', false)` vale com qualquer um deles.
Um modelo é um objeto: uma nova leitura da mesma linha dá outro.
Como chave de um `SplObjectStorage`, o que vale é o objeto, não a linha.
```

## identidade.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Database\Capsule\Manager;
use Illuminate\Database\Eloquent\Model;

/** @property int $id */
final class Etiqueta extends Model
{
    public $timestamps = false;
    protected $guarded = [];
}

$capsule = new Manager();
$capsule->addConnection(
    ['driver' => 'sqlite', 'database' => ':memory:']);
$capsule->setAsGlobal();
$capsule->bootEloquent();
$capsule->getConnection()->unprepared(
    'create table etiquetas (id integer primary key, nome text)');

$php = new Etiqueta(['nome' => 'php']);
$sql = new Etiqueta(['nome' => 'sql']);
echo "sem salvar, is(): ", var_export($php->is($sql), true), "\n";

/** @var SplObjectStorage<Etiqueta, string> $vistos */
$vistos = new SplObjectStorage();
$vistos[$php] = 'primeira';
$php->save();
$sql->save();

echo "depois de salvar, o mesmo objeto é achado: ",
    var_export(isset($vistos[$php]), true), "\n";
$lida = Etiqueta::query()->findOrFail($php->id);
echo "relido, o mesmo objeto é achado: ",
    var_export(isset($vistos[$lida]), true), "\n";
echo "relido, is(): ", var_export($lida->is($php), true), "\n";
```

```output
sem salvar, is(): true
depois de salvar, o mesmo objeto é achado: true
relido, o mesmo objeto é achado: false
relido, is(): true
```

```notes
27 = "Nenhum tem id ainda, então o `is()` diz que são o mesmo."
37 = "Objeto novo para a mesma linha: o storage não o conhece."
```
