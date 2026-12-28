+++
title = "Replication, sharding and CAP"
npc = "Ms. Iolanda Réplica"
hello = [
  "I copy the notices from the official board to every corridor. One at a time.",
  "Read here right after writing there, and you read yesterday's notice.",
]
after = "Just finished writing? Read from the source. The copy arrives, but it arrives later."

[techniques.read-your-writes]
name = "Read what you wrote"
desc = "Right after writing, read from the primary or wait for the replica to catch up to the write's position."

[techniques.consistent-hash-ring]
name = "Consistent hash ring"
desc = "Shards sit at points on a ring: a new shard takes only its own slice, instead of moving almost everything like hash % N."
+++

# The copy arrives later

- Every write goes to the primary, which records it in the WAL and sends the log to the replicas; they apply it in the same order and serve reads.
- With asynchronous replication the COMMIT does not wait for the replica: whoever reads from it right after the write sees the old value. That is replication lag.
- Read-your-writes has three ways out: read from the primary right after writing, wait for the replica to apply the write's position, or return the data in the response itself.

## ideia.md

```md
# The copy arrives later
- **Leader-follower**: every write goes to the **primary**, which records it in the **WAL** (Write-Ahead Log).
- The **replicas** receive this log, apply it in the same order and serve reads.
- **Asynchronous**, the PostgreSQL default: the COMMIT does not wait for the replica. Its delay is the **replication lag**.
- Whoever writes and then reads from the replica sees the old value: **read-your-writes** broke.
- Way out 1: read from the primary right after writing, only in the flows that need it.
- Way out 2: wait for the replica to apply the write's position in the log.
- Way out 3: return the data in the write's own response.
```

```notes
8 = "It's the cheapest: the client doesn't even re-read."
```

```panel
kind = "flow"
title = "One write, one replica"
caption = "A read between the ok and the apply sees the old value."
steps = [
  "client",
  "primary: COMMIT ok",
  "WAL",
  "replica applies",
]
```

## ReadYourWrites.java

```java
import java.util.ArrayDeque;

public class ReadYourWrites {
    static String primary = "5 Old Street";
    static String replica = "5 Old Street";
    static long primaryPos = 0, replicaPos = 0;
    static ArrayDeque<String> wal = new ArrayDeque<>();

    // the COMMIT confirms without waiting for the replica
    static long write(String address) {
        primary = address;
        wal.add(address);
        return ++primaryPos;
    }

    static void replicate() {
        replica = wal.remove();
        replicaPos++;
    }

    // read-your-writes: the replica only serves
    // if it already applied my write's position
    static String read(long myPos) {
        if (replicaPos >= myPos)
            return "replica: " + replica;
        return "primary: " + primary;
    }

    public static void main(String[] args) {
        long pos = write("10 New Street");
        System.out.println("COMMIT ok, position " + pos);
        System.out.println("replica only: " + replica);
        System.out.println("with RYW -> " + read(pos));
        replicate();
        System.out.println("after lag -> " + read(pos));
    }
}
```

```output
COMMIT ok, position 1
replica only: 5 Old Street
with RYW -> primary: 10 New Street
after lag -> replica: 10 New Street
```

```notes
24 = "In PostgreSQL, this means comparing LSNs (Log Sequence Number): the position in the WAL."
34 = "Up to here, whoever reads the replica sees 5 Old Street."
```

```kotlin name=read_your_writes.kt
var primary = "5 Old Street"
var replica = "5 Old Street"
var primaryPos = 0L
var replicaPos = 0L
val wal = ArrayDeque<String>()

// COMMIT confirms without waiting for the replica
fun write(address: String): Long {
    primary = address
    wal.addLast(address)
    return ++primaryPos
}

fun replicate() {
    replica = wal.removeFirst()
    replicaPos++
}

// read-your-writes: the replica only answers
// if it has applied the position of my write
fun read(myPos: Long): String =
    if (replicaPos >= myPos) "replica: $replica"
    else "primary: $primary"

fun main() {
    val pos = write("10 New Street")
    println("COMMIT ok, position $pos")
    println("replica only: $replica")
    println("with RYW -> ${read(pos)}")
    replicate()
    println("after lag -> ${read(pos)}")
}
```

```output
COMMIT ok, position 1
replica only: 5 Old Street
with RYW -> primary: 10 New Street
after lag -> replica: 10 New Street
```

```notes
22 = "In PostgreSQL, this means comparing LSNs (Log Sequence Number): the position in the WAL."
28 = "Up to here, whoever reads the replica sees 5 Old Street."
```

```python name=read_your_writes.py
from collections import deque

primary = replica = "5 Old Street"
primary_pos = replica_pos = 0
wal = deque()

# the COMMIT confirms without waiting for the replica
def write(address):
    global primary, primary_pos
    primary = address
    wal.append(address)
    primary_pos += 1
    return primary_pos

def replicate():
    global replica, replica_pos
    replica = wal.popleft()
    replica_pos += 1

# read-your-writes: the replica only serves
# if it already applied my write's position
def read(my_pos):
    if replica_pos >= my_pos:
        return "replica: " + replica
    return "primary: " + primary

pos = write("10 New Street")
print(f"COMMIT ok, position {pos}")
print("replica only:", replica)
print("with RYW ->", read(pos))
replicate()
print("after lag ->", read(pos))
```

```output
COMMIT ok, position 1
replica only: 5 Old Street
with RYW -> primary: 10 New Street
after lag -> replica: 10 New Street
```

```notes
23 = "In PostgreSQL, this means comparing LSNs (Log Sequence Number): the position in the WAL."
31 = "Up to here, whoever reads the replica sees Old Street."
```

```typescript name=read-your-writes.ts
let primary = "5 Old Street";
let replica = "5 Old Street";
let primaryPos = 0;
let replicaPos = 0;
const wal: string[] = [];

// the COMMIT confirms without waiting for the replica
function write(address: string): number {
  primary = address;
  wal.push(address);
  return ++primaryPos;
}

function replicate() {
  replica = wal.shift()!;
  replicaPos++;
}

// read-your-writes: the replica only serves
// if it already applied my write's position
function read(myPos: number): string {
  if (replicaPos >= myPos)
    return `replica: ${replica}`;
  return `primary: ${primary}`;
}

const pos = write("10 New Street");
console.log(`COMMIT ok, position ${pos}`);
console.log(`replica only: ${replica}`);
console.log(`with RYW -> ${read(pos)}`);
replicate();
console.log(`after lag -> ${read(pos)}`);
```

```output
COMMIT ok, position 1
replica only: 5 Old Street
with RYW -> primary: 10 New Street
after lag -> replica: 10 New Street
```

```notes
22 = "In PostgreSQL, this means comparing LSNs (Log Sequence Number): the position in the WAL."
29 = "Up to here, whoever reads the replica sees 5 Old Street."
```

```go name=read_your_writes.go
package main

import "fmt"

var (
	primary          = "5 Old Street"
	replica          = "5 Old Street"
	primPos, replPos uint64
	wal              []string
)

// the COMMIT confirms without waiting for the replica
func write(address string) uint64 {
	primary = address
	wal = append(wal, address)
	primPos++
	return primPos
}

func replicate() {
	replica, wal = wal[0], wal[1:]
	replPos++
}

// read-your-writes: the replica only serves
// if it already applied my write's position
func read(myPos uint64) string {
	if replPos >= myPos {
		return "replica:  " + replica
	}
	return "primary: " + primary
}

func main() {
	pos := write("10 New Street")
	fmt.Println("COMMIT ok, position", pos)
	fmt.Println("replica only:", replica)
	fmt.Println("with RYW ->", read(pos))
	replicate()
	fmt.Println("after lag ->", read(pos))
}
```

```output
COMMIT ok, position 1
replica only: 5 Old Street
with RYW -> primary: 10 New Street
after lag -> replica:  10 New Street
```

```notes
28 = "In PostgreSQL, compare LSNs (Log Sequence Number): the position in the WAL."
39 = "Here, whoever reads the replica sees Old Street."
```

```ruby name=read_your_writes.rb
# a primary, a lagging replica and the log between them
class Database
  attr_reader :replica

  def initialize(address)
    @primary = @replica = address
    @primary_pos = @replica_pos = 0
    @wal = []
  end

  # COMMIT confirms without waiting for the replica
  def write(address)
    @primary = address
    @wal << address
    @primary_pos += 1
  end

  def replicate
    @replica = @wal.shift
    @replica_pos += 1
  end

  # read-your-writes: the replica only serves me
  # if it has applied the position of my write
  def read(my_pos)
    return "replica: #{@replica}" if @replica_pos >= my_pos

    "primary: #{@primary}"
  end
end

database = Database.new("5 Old Street")
pos = database.write("10 New Street")
puts "COMMIT ok, position #{pos}"
puts "replica only: #{database.replica}"
puts "with RYW -> #{database.read(pos)}"
database.replicate
puts "after lag -> #{database.read(pos)}"
```

```output
COMMIT ok, position 1
replica only: 5 Old Street
with RYW -> primary: 10 New Street
after lag -> replica: 10 New Street
```

```notes
15 = "In PostgreSQL: comparing LSNs (Log Sequence Numbers), WAL positions."
35 = "So far the replica shows Old Street."
```

## incidente-pedido-404.log

{{quiz:c1-incident-1}}

# Replica in Spring: the readOnly that doesn't route

- In Spring, an AbstractRoutingDataSource picks primary or replica by checking whether the transaction is readOnly.
- Without the LazyConnectionDataSourceProxy, the connection is taken before the transaction becomes readOnly, and everything goes to the primary.
- readOnly becomes a route: with read-only on the replica's pool, a write marked readOnly is refused.
- A long query on the replica can be cancelled by WAL replay: heavy reports go to a replica of their own.

## Routing.java

```java
import java.util.Map;
import javax.sql.DataSource;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.jdbc.datasource.*;
import org.springframework.jdbc.datasource.lookup.*;
import org.springframework.transaction.support.*;

public class Routing {
    static class ReadRouter
            extends AbstractRoutingDataSource {
        @Override
        protected Object determineCurrentLookupKey() {
            return TransactionSynchronizationManager
                .isCurrentTransactionReadOnly()
                ? "replica" : "primary";
        }
    }

    static String whoAnswers(DataSource ds,
            boolean readOnly) {
        var tx = new TransactionTemplate(
            new DataSourceTransactionManager(ds));
        tx.setReadOnly(readOnly);
        return tx.execute(s -> new JdbcTemplate(ds)
            .queryForObject("select name from source",
                String.class));
    }

    public static void main(String[] a) {
        var r = new ReadRouter();
        r.setTargetDataSources(Map.of(
            "primary", database("primary"),
            "replica", database("replica")));
        r.afterPropertiesSet();
        var lazy =
            new LazyConnectionDataSourceProxy(r);

        System.out.println("no proxy, readOnly:   "
            + whoAnswers(r, true));
        System.out.println("with proxy, readOnly: "
            + whoAnswers(lazy, true));
        System.out.println("with proxy, write:    "
            + whoAnswers(lazy, false));
    }

    // an in-memory H2 playing each database
    static Object database(String name) {
        var ds = new DriverManagerDataSource("jdbc:h2:"
            + "mem:" + name + ";DB_CLOSE_DELAY=-1");
        new JdbcTemplate(ds).execute("create table "
            + "source as select '" + name + "' name");
        return ds;
    }
}
```

```output
no proxy, readOnly:   primary
with proxy, readOnly: replica
with proxy, write:    primary
```

```notes
12 = "It decides when the connection is opened."
36 = "Postpones the connection until the 1st statement, when readOnly is already set."
```

```panel
kind = "list"
title = "In application.yml"
items = [
  "`read-only: true` on the replica: the database refuses a write made by mistake.",
  "Replica pool larger than the primary's (20 against 10): it takes the reads.",
  "If the WAL carries the VACUUM cleanup of rows a long query is reading, the replica waits `max_standby_streaming_delay` (30 s) and cancels it.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# Replica in SQLAlchemy: who picks the engine {track=python}

- Overriding Session.get_bind lets the session pick the engine for each statement: primary or replica.
- The choice uses what the session knows at the moment the statement needs a database.
- With postgresql_readonly on the replica engine, a write that lands there is refused.
- A long query on the replica may be cancelled by WAL replay: heavy reports go to their own replica.

## ideia.md

```md
# The session picks the database
- Two **engines**, one for the primary and one for the replica, each with its own pool.
- The **Session** asks `get_bind()` which one to use when a statement needs a database.
- The "read only" mark can travel in `session.info`, a dictionary of the session itself.
- Whoever did not mark goes to the primary: erring that way is only extra load.
- A read that needs what was just written does not go to the replica.
```

## routing.py

```python
from sqlalchemy import create_engine, text
from sqlalchemy.orm import Session

def database(name):
    # an in-memory SQLite playing each database
    engine = create_engine("sqlite://")
    with engine.begin() as conn:
        conn.execute(text("create table source (name text)"))
        conn.execute(
            text("insert into source values (:n)"), {"n": name})
    return engine

primary = database("primary")
replica = database("replica")

class RoutedSession(Session):
    # called for each statement that needs a database
    def get_bind(self, mapper=None, clause=None, **kw):
        if self.info.get("read_only"):
            return replica
        return primary

def who_answers(session):
    return session.scalar(text("select name from source"))

with RoutedSession() as s:
    print("no mark:  ", who_answers(s))

with RoutedSession(info={"read_only": True}) as s:
    print("read only:", who_answers(s))
```

```output
no mark:   primary
read only: replica
```

```notes
18 = "Asked again for each statement that needs a database."
19 = "`info` is a free dictionary on each Session."
```

```panel
kind = "list"
title = "On the engines"
items = [
  "`create_engine(url, execution_options={\"postgresql_readonly\": True})` on the replica: the database refuses a write by mistake.",
  "A larger `pool_size` on the replica than on the primary: it takes the reads.",
  "If the WAL carries VACUUM's cleanup of rows a long query is reading, the replica waits `max_standby_streaming_delay` (30 s by default) and cancels it.",
]
```

## armadilha.py

{{quiz:c2-trap-2}}

## incidente-total.log

{{quiz:c2-incident-2}}

# Replica in Node: who picks the pool {track=js-ts}

- With pg, each server has its own Pool: the code chooses, for each query, the primary or the replica.
- AsyncLocalStorage carries a "read only" mark through the async calls of one request, with no extra argument.
- With default_transaction_read_only on the replica pool, a write that lands there is refused.
- A long query on the replica may be cancelled by WAL replay: heavy reports go to their own replica.

## ideia.md

```md
# Two pools, one choice
- Two **pools**, one per server, each with its own open connections.
- **AsyncLocalStorage** keeps a value for a chain of async calls: `run(value, fn)` sets it, `getStore()` reads it.
- The "read only" mark is that value: whoever picks the pool reads it.
- A read that needs what was just written does not go to the replica.
```

## routing.ts

```typescript
import { AsyncLocalStorage } from "node:async_hooks";
import { DatabaseSync } from "node:sqlite";

// an in-memory SQLite playing each database
function database(name: string) {
  const db = new DatabaseSync(":memory:");
  db.exec("create table source (name text)");
  db.prepare("insert into source values (?)").run(name);
  return db;
}

const primary = database("primary");
const replica = database("replica");
const readOnly = new AsyncLocalStorage<boolean>();

// the mark decides which database
const pick = () =>
  readOnly.getStore() ? replica : primary;

function whoAnswers() {
  const sql = "select name from source";
  return pick().prepare(sql).get()!.name;
}

console.log("no mark:  ", whoAnswers());
readOnly.run(true, () =>
  console.log("read only:", whoAnswers()));
```

```output
no mark:   primary
read only: replica
```

```notes
14 = "Each chain of async calls sees its own value: two requests do not mix."
18 = "With no mark, `getStore()` is undefined."
```

```panel
kind = "list"
title = "On the pools"
items = [
  "`new Pool({ options: \"-c default_transaction_read_only=on\" })` on the replica: the database refuses a write by mistake.",
  "A larger `max` on the replica pool than on the primary: it takes the reads.",
  "If the WAL carries VACUUM's cleanup of rows a long query is reading, the replica waits `max_standby_streaming_delay` (30 s by default) and cancels it.",
]
```

## armadilha.ts

{{quiz:c2-trap-4}}

## incidente-ranking.log

{{quiz:c2-incident-4}}

# Replica in Go: the choice travels in the context {track=go}

- pgx does not choose between primary and replica per statement: I keep a pool for each and choose in one place.
- The read mark travels in context.Context, and whoever picks the connection checks it.
- With default_transaction_read_only on the replica connection, the server refuses a write that lands there.
- A long query on the replica may be cancelled by WAL replay: heavy reports go to their own replica.

## ideia.md

```md
# My code picks the database
- With no proxy in between, **pgx** sends the SQL through the connection I use. In production, one `pgxpool.Pool` per database.
- The "read only" mark goes in the **context.Context**, with `context.WithValue` and a key of its own type.
- `WithValue` returns a **new** context, derived from the first one.
- Whoever did not mark goes to the primary: erring that way only costs load.
```

## routing.go

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"os"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
)

type readKey struct{}

// ReadOnly derives a marked context
func ReadOnly(ctx context.Context) context.Context {
	return context.WithValue(ctx, readKey{}, true)
}

type Node struct {
	name string
	*pgx.Conn
}

type Cluster struct{ primary, replica Node }

func (b Cluster) pick(ctx context.Context) Node {
	if ro, _ := ctx.Value(readKey{}).(bool); ro {
		return b.replica
	}
	return b.primary
}

// two connections to one database play both roles
func connect(ctx context.Context, name, ro string) Node {
	cfg, err := pgx.ParseConfig(os.Getenv("DATABASE_URL"))
	check(err)
	cfg.RuntimeParams["default_transaction_read_only"] = ro
	conn, err := pgx.ConnectConfig(ctx, cfg)
	check(err)
	return Node{name, conn}
}

func main() {
	ctx := context.Background()
	b := Cluster{
		primary: connect(ctx, "primary", "off"),
		replica: connect(ctx, "replica", "on"),
	}
	_, err := b.primary.Exec(ctx, "CREATE TABLE paid (id int)")
	check(err)

	readCtx := ReadOnly(ctx)
	fmt.Println("no mark:  ", b.pick(ctx).name)
	fmt.Println("read only:", b.pick(readCtx).name)

	_, err = b.pick(readCtx).Exec(readCtx,
		"UPDATE paid SET id = 1")
	var refused *pgconn.PgError
	if errors.As(err, &refused) {
		fmt.Println("UPDATE on the replica:", refused.Message)
	}
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}
```

```output
no mark:   primary
read only: replica
UPDATE on the replica: cannot execute UPDATE in a read-only transaction
```

```notes
28 = "The key has its own unexported type: no other package can use the same one."
38 = "Every transaction of this connection starts read only: the server refuses writes."
```

```panel
kind = "list"
title = "On the pools"
items = [
  "`default_transaction_read_only=on` in the replica pool's parameters: the database refuses a write by mistake.",
  "A larger `MaxConns` on the replica than on the primary (20 against 10): it takes the reads.",
  "If the WAL carries VACUUM's cleanup of rows a long query is reading, the replica waits `max_standby_streaming_delay` (30 s by default) and cancels it.",
]
```

## armadilha.go

{{quiz:c2-trap-3}}

## incidente-cadastro.log

{{quiz:c2-incident-3}}

# Replica with Exposed: the database goes in transaction {track=kotlin}

- One Database per server: Database.connect once for the primary and once for the replica.
- The db argument of transaction says where the block runs; readOnly = true only marks the mode.
- PostgreSQL refuses a write in a read-only transaction.
- A long query on the replica can be canceled by WAL replay: heavy reports go to their own replica.

## ideia.md

```md
# Two Databases, one choice
- **Exposed** does not pick the server for me: I keep one `Database` for the **primary** and one for the **replica**.
- `transaction(db, ...)` says which of them the block runs on.
- `selectAll()` returns a `Query`, which still takes `where` and `orderBy`: it is not the list of rows.
- A nested `transaction` that asks for no other `db` reuses the outer one's connection, as seen in transactions.
- `readOnly = true` asks **JDBC** (Java Database Connectivity) for a read-only transaction; it does not choose a server.
- Two functions, `read` and `write`, keep the choice in one place.
- Whoever did not ask to read goes to the primary: erring that way only costs load.
- A read that needs what was just written does not go to the replica.
```

## routing.kt

```kotlin
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.JdbcTransaction
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

// one PostgreSQL plays both roles: the
// application_name says which one answered
fun database(name: String): Database {
    val url = System.getenv("JDBC_DATABASE_URL")
    val sep = if ('?' in url) "&" else "?"
    val target = "$url${sep}ApplicationName=$name"
    return Database.connect(target)
}

class Router(
    val primary: Database, val replica: Database,
) {
    fun <T> read(block: JdbcTransaction.() -> T): T =
        transaction(replica, readOnly = true) { block() }

    fun <T> write(block: JdbcTransaction.() -> T): T =
        transaction(primary) { block() }
}

fun JdbcTransaction.whoAnswers() = exec(
    "SELECT current_setting('application_name')"
) { rs -> rs.next(); rs.getString(1) }

fun main() {
    val r = Router(database("primary"), database("replica"))
    println("read:  " + r.read { whoAnswers() })
    println("write: " + r.write { whoAnswers() })

    r.write { exec("CREATE TABLE visit (n int)") }
    try {
        r.read {
            exec("INSERT INTO visit VALUES (1)")
        }
    } catch (e: Exception) {
        val msg = e.message!!.substringAfter("ERROR: ")
        println("refused: " + msg.lines().first())
    }
}
```

```output
read:  replica
write: primary
refused: cannot execute INSERT in a read-only transaction
```

```notes
10 = "Only so the example knows who answered: each connection introduces itself by name."
18 = "pgjdbc opens the transaction as READ ONLY, and the database refuses the write."
```

```panel
kind = "list"
title = "On the pools"
items = [
  "`default_transaction_read_only=on` on the replica: the database refuses a write by mistake.",
  "A bigger pool for the replica than for the primary: it takes the reads.",
  "If the WAL brings VACUUM cleanup of rows a long query is reading, the replica waits `max_standby_streaming_delay` (30 s by default) and cancels it.",
]
```

## armadilha.kt

{{quiz:c2-trap-5}}

## incidente-extrato.log

{{quiz:c2-incident-5}}

# Replica in Rails: the role chooses {track=ruby}

- `connects_to` says which server takes writes and which takes reads; `connected_to(role:)` switches for a block.
- The DatabaseSelector middleware sends GET and HEAD to the replica, except right after the session wrote.
- The reading role refuses a write with `ActiveRecord::ReadOnlyError`.
- A long query on the replica can be canceled by WAL replay: heavy reports go to their own replica.

## ideia.md

```md
# Two roles, one choice
- `database.yml` describes both servers: `primary` and `replica`, the latter with `replica: true`.
- `connects_to database: { writing: :primary, reading: :replica }` ties each **role** to a server.
- `connected_to(role: :reading) { ... }` switches the role while the block runs.
- In the reading role, Active Record refuses writes.
- **DatabaseSelector**, a middleware, chooses per HTTP (HyperText Transfer Protocol) request: GET and HEAD read from the replica.
- The time of the last write stays in the session: for 2 s after it, a GET reads from the primary.
- Whoever did not ask to read goes to the primary: erring that way only costs load.
- `find_or_create_by!` looks for a row and, if there is none, writes one.
```

## routing.rb

```ruby
require "active_record"

# one database plays both parts: only the connection name changes
url = ENV.fetch("DATABASE_URL")
ENV["RAILS_ENV"] = "development"
ActiveRecord::Base.configurations = {
  "development" => {
    "primary" => { "url" => url, "application_name" => "primary" },
    "replica" => { "url" => url, "application_name" => "replica",
                   "replica" => true }
  }
}

class ApplicationRecord < ActiveRecord::Base
  self.abstract_class = true
  connects_to database: { writing: :primary, reading: :replica }
end

class Visit < ApplicationRecord; end

def where_am_i
  Visit.with_connection do |connection|
    connection.select_value("SELECT current_setting('application_name')")
  end
end

Visit.with_connection { it.create_table(:visits) }

ActiveRecord::Base.connected_to(role: :reading) do
  puts "read: #{where_am_i}"
end
puts "write: #{where_am_i}"

begin
  ActiveRecord::Base.connected_to(role: :reading) { Visit.create! }
rescue ActiveRecord::ReadOnlyError => e
  puts "refused: #{e.class}"
end
```

```output
read: replica
write: primary
refused: ActiveRecord::ReadOnlyError
```

```notes
8 = "Only so the example knows who answered: each connection introduces itself by name."
16 = "Ties the roles to the servers for this class and those that inherit from it."
35 = "Active Record itself refuses: the INSERT never reaches the database."
```

```panel
kind = "list"
title = "On the pools"
items = [
  "`replica: true` keeps the replica out of schema tasks such as `db:migrate`.",
  "A bigger pool for the replica than for the primary: it takes the reads.",
  "Each `Thread.new` that queries the database takes its own connection from the pool.",
  "If the WAL brings VACUUM cleanup of rows a long query is reading, the replica waits `max_standby_streaming_delay` (30 s by default) and cancels it.",
]
```

## armadilha.rb

{{quiz:c2-trap-6}}

## incidente-recibo.log

{{quiz:c2-incident-6}}

# Who confirms the COMMIT

- Asynchronous: fast COMMIT, but a failover can promote a replica missing writes the client already saw confirmed.
- Synchronous: nothing is lost, but every write pays a round trip, and if the synchronous replica stops, writes stop.
- With ANY 1 of two replicas, a slow one doesn't block the COMMIT; the delay is measured in the replay_lag of pg_stat_replication.

## ideia.md

```md
# When the leader says "ok"
- **Asynchronous**: confirms without waiting for anyone. Fast, but a failover loses what wasn't sent.
- **Synchronous**: waits for at least one replica. Nothing is lost, but every write pays a round trip.
- If the synchronous replica stops, writes stop with it.
- `ANY 1 (replica_a, replica_b)`: either of the two confirms.
- Reporting replicas stay asynchronous.
```

```notes
3 = "A slow synchronous replica makes every COMMIT slow."
```

```panel
kind = "table"
title = "Models"
caption = "Multi-leader: local write per region, but conflicts to resolve."
header = ["Model", "Gains", "Pays"]
rows = [
  ["Asynchronous leader-follower", "fast write; replicas scale reads", "stale reads; failover loses commits"],
  ["Synchronous leader-follower", "failover without loss", "latency on every write"],
  ["Leaderless (quorum)", "survives nodes down without failover", "tuned consistency; we'll see it in the extra"],
]
```

## incidente-failover.log

{{quiz:c3-incident-1}}

## replicacao.sql

```sql
-- On the primary: how far behind each replica is
SELECT application_name, state, sync_state,
       write_lag, flush_lag, replay_lag
FROM pg_stat_replication;

-- On the replica: age of the last applied transaction
SELECT now() - pg_last_xact_replay_timestamp()
       AS delay;

-- Synchronous: the COMMIT waits for one of those listed
ALTER SYSTEM SET synchronous_standby_names =
  'ANY 1 (replica_a, replica_b)';
```

```notes
3 = "replay_lag: the number an alert should watch."
12 = "Either of the two is enough: a slow replica doesn't block writes."
```

# The network splits: CAP and PACELC

- In a partition, each operation chooses: consistency, acting as a single copy, or availability, every live node answers.
- Partition is not optional: the question is what the system does during it. Consensus refuses on the side without a majority.
- Last-write-wins converges the value, but doesn't undo the double sale.
- PACELC: with no partition, consistency still costs latency. The label belongs to the operation, not the product.

## ideia.md

```md
# CAP: when the network splits
- **CAP** (Consistency, Availability, Partition tolerance): with the network split, each operation chooses C or A.
- **C**: the system acts as a single copy. It's not the C of ACID.
- **A**: every live node answers, even without talking to the others.
- Partition is not optional: cables and zones fail. The question is what the system does during it.
- **Consensus** (Raft) chooses C: the side without a majority refuses.
- **PACELC** (if Partition, Availability or Consistency, Else Latency or Consistency): outside a partition, consistency costs latency.
```

```notes
3 = "Linearizability: every read sees the last confirmed write."
```

```panel
kind = "text"
title = "Two branches, one unit"
caption = "PostgreSQL with an asynchronous replica and automatic failover is neither CP nor AP: the label belongs to the operation."
lines = [
  "The link between the branches goes down, and a customer arrives at each one.",
  "Selling without confirming risks selling twice (A). Saying \"come back later\" loses the sale (C).",
]
```

## PartitionedNetwork.java

```java
import java.util.*;

public class PartitionedNetwork {
    static class Node {
        final String name;
        final char side;
        int stock = 1;
        long version = 0;
        List<String> orders = new ArrayList<>();
        Node(String name, char side) {
            this.name = name;
            this.side = side;
        }
    }

    final Node n1 = new Node("n1", 'A'),
        n2 = new Node("n2", 'A'), n3 = new Node("n3", 'B');
    final List<Node> nodes = List.of(n1, n2, n3);
    boolean partitioned = true;
    long clock = 0;

    List<Node> reachable(char side) {
        return nodes.stream().filter(n ->
            !partitioned || n.side == side).toList();
    }

    // CP: every write goes through the leader (n1)
    String buyCP(String cust, char side) {
        if (partitioned && n1.side != side)
            return cust + ": ERROR, no leader";
        List<Node> votes = reachable(n1.side);
        if (votes.size() < 2)
            return cust + ": ERROR, no majority";
        if (n1.stock == 0)
            return cust + ": refused, out of stock";
        clock++;
        for (Node n : votes) {
            n.stock--;
            n.version = clock;
            n.orders.add(cust);
        }
        return cust + ": OK, " + votes.size()
            + " of 3 replicas";
    }

    // AP: the local replica accepts on its own
    String buyAP(String cust, char side) {
        Node local = reachable(side).getFirst();
        if (local.stock == 0)
            return cust + ": refused, out of stock";
        int updated = local.stock - 1;
        clock++;
        for (Node n : reachable(side)) {
            n.stock = updated;
            n.version = clock;
            n.orders.add(cust);
        }
        return cust + ": OK, only " + local.name;
    }

    // reconnect: last-write-wins on the value,
    // union on the orders
    void reconnectAP() {
        partitioned = false;
        Node newest = nodes.stream().max(Comparator
            .comparingLong(n -> n.version)).get();
        var all = new LinkedHashSet<String>();
        for (Node n : nodes) all.addAll(n.orders);
        for (Node n : nodes) {
            n.stock = newest.stock;
            n.version = newest.version;
            n.orders = new ArrayList<>(all);
        }
    }

    public static void main(String[] a) {
        System.out.println("== CP, network partitioned");
        var cp = new PartitionedNetwork();
        System.out.println(cp.buyCP("Ana", 'A'));
        System.out.println(cp.buyCP("Bruno", 'B'));

        System.out.println("== AP, network partitioned");
        var ap = new PartitionedNetwork();
        System.out.println(ap.buyAP("Ana", 'A'));
        System.out.println(ap.buyAP("Bruno", 'B'));
        ap.reconnectAP();
        for (Node n : ap.nodes)
            System.out.println(n.name + ": stock="
                + n.stock + " v" + n.version);
        System.out.println("sold: "
            + ap.n1.orders + " for 1 unit");
    }
}
```

```output
== CP, network partitioned
Ana: OK, 2 of 3 replicas
Bruno: ERROR, no leader
== AP, network partitioned
Ana: OK, only n1
Bruno: OK, only n3
n1: stock=0 v2
n2: stock=0 v2
n3: stock=0 v2
sold: [Ana, Bruno] for 1 unit
```

```notes
32 = "Majority: 2 of 3. Alone, n3 would never have it."
65 = "Last-write-wins picks a number; it doesn't know the stock rule."
90 = "The replicas agree, and the damage is done: 2 confirmed sales."
```

```kotlin name=partitioned_network.kt
class Node(val name: String, val side: Char) {
    var stock = 1
    var version = 0L
    var orders = mutableListOf<String>()
}

class PartitionedNetwork {
    val n1 = Node("n1", 'A')
    val nodes = listOf(n1, Node("n2", 'A'), Node("n3", 'B'))
    var partitioned = true
    var clock = 0L

    fun reachable(side: Char) =
        nodes.filter { !partitioned || it.side == side }

    // CP: every write goes through the leader (n1)
    fun buyCP(cust: String, side: Char): String {
        if (partitioned && n1.side != side)
            return "$cust: ERROR, no leader"
        val votes = reachable(n1.side)
        if (votes.size < 2)
            return "$cust: ERROR, no majority"
        if (n1.stock == 0)
            return "$cust: refused, out of stock"
        clock++
        for (n in votes) {
            n.stock--
            n.version = clock
            n.orders += cust
        }
        return "$cust: OK, ${votes.size} of 3 replicas"
    }

    // AP: the local replica accepts on its own
    fun buyAP(cust: String, side: Char): String {
        val local = reachable(side).first()
        if (local.stock == 0)
            return "$cust: refused, out of stock"
        val updated = local.stock - 1
        clock++
        for (n in reachable(side)) {
            n.stock = updated
            n.version = clock
            n.orders += cust
        }
        return "$cust: OK, only ${local.name}"
    }

    // reconnect: last-write-wins on the value,
    // union on the orders
    fun reconnectAP() {
        partitioned = false
        val newest = nodes.maxBy { it.version }
        val all = nodes.flatMap { it.orders }.distinct()
        for (n in nodes) {
            n.stock = newest.stock
            n.version = newest.version
            n.orders = all.toMutableList()
        }
    }
}

fun main() {
    println("== CP, network partitioned")
    val cp = PartitionedNetwork()
    println(cp.buyCP("Ana", 'A'))
    println(cp.buyCP("Bruno", 'B'))

    println("== AP, network partitioned")
    val ap = PartitionedNetwork()
    println(ap.buyAP("Ana", 'A'))
    println(ap.buyAP("Bruno", 'B'))
    ap.reconnectAP()
    for (n in ap.nodes)
        println("${n.name}: " +
            "stock=${n.stock} v${n.version}")
    println("sold: ${ap.n1.orders} for 1 unit")
}
```

```output
== CP, network partitioned
Ana: OK, 2 of 3 replicas
Bruno: ERROR, no leader
== AP, network partitioned
Ana: OK, only n1
Bruno: OK, only n3
n1: stock=0 v2
n2: stock=0 v2
n3: stock=0 v2
sold: [Ana, Bruno] for 1 unit
```

```notes
21 = "Majority: 2 of 3. Alone, n3 would never have it."
53 = "Last-write-wins picks a number; it doesn't know the stock rule."
77 = "The replicas agree, and the damage is done: 2 confirmed sales."
```

```python name=partitioned_network.py
class Node:
    def __init__(self, name, side):
        self.name, self.side = name, side
        self.stock, self.version = 1, 0
        self.orders = []

class Network:
    def __init__(self):
        self.nodes = [Node("n1", "A"),
                      Node("n2", "A"), Node("n3", "B")]
        self.partitioned = True
        self.clock = 0

    def reachable(self, side):
        return [n for n in self.nodes
                if not self.partitioned or n.side == side]

    # CP: every write goes through the leader (n1)
    def buy_cp(self, cust, side):
        leader = self.nodes[0]
        if self.partitioned and leader.side != side:
            return cust + ": ERROR, no leader"
        votes = self.reachable(leader.side)
        if len(votes) < 2:
            return cust + ": ERROR, no majority"
        if leader.stock == 0:
            return cust + ": refused, out of stock"
        self.clock += 1
        for n in votes:
            n.stock -= 1
            n.version = self.clock
            n.orders.append(cust)
        return f"{cust}: OK, {len(votes)} of 3 replicas"

    # AP: the local replica accepts on its own
    def buy_ap(self, cust, side):
        local = self.reachable(side)[0]
        if local.stock == 0:
            return cust + ": refused, out of stock"
        updated = local.stock - 1
        self.clock += 1
        for n in self.reachable(side):
            n.stock, n.version = updated, self.clock
            n.orders.append(cust)
        return f"{cust}: OK, only {local.name}"

    # reconnect: last-write-wins on the value,
    # union on the orders
    def reconnect_ap(self):
        self.partitioned = False
        newest = max(self.nodes, key=lambda n: n.version)
        everyone = list(dict.fromkeys(
            o for n in self.nodes for o in n.orders))
        for n in self.nodes:
            n.stock, n.version = newest.stock, newest.version
            n.orders = list(everyone)

print("== CP, network partitioned")
cp = Network()
print(cp.buy_cp("Ana", "A"))
print(cp.buy_cp("Bruno", "B"))

print("== AP, network partitioned")
ap = Network()
print(ap.buy_ap("Ana", "A"))
print(ap.buy_ap("Bruno", "B"))
ap.reconnect_ap()
for n in ap.nodes:
    print(f"{n.name}: stock={n.stock} v{n.version}")
print("sold:", ap.nodes[0].orders, "for 1 unit")
```

```output
== CP, network partitioned
Ana: OK, 2 of 3 replicas
Bruno: ERROR, no leader
== AP, network partitioned
Ana: OK, only n1
Bruno: OK, only n3
n1: stock=0 v2
n2: stock=0 v2
n3: stock=0 v2
sold: ['Ana', 'Bruno'] for 1 unit
```

```notes
24 = "Majority: 2 of 3. Alone, n3 would never have it."
51 = "Last-write-wins picks a number; it does not know the stock rule."
67 = "After reconnecting, the replicas agree, and the damage is done: 2 confirmed sales."
```

```typescript name=partitioned-network.ts
type Side = "A" | "B";

class Replica {
  stock = 1;
  version = 0;
  orders: string[] = [];
  name: string;
  side: Side;
  constructor(name: string, side: Side) {
    this.name = name;
    this.side = side;
  }
}

class Cluster {
  n1 = new Replica("n1", "A");
  n2 = new Replica("n2", "A");
  n3 = new Replica("n3", "B");
  nodes = [this.n1, this.n2, this.n3];
  split = true;
  clock = 0;

  reach(side: Side) {
    return this.nodes.filter(
      n => !this.split || n.side === side);
  }

  // CP: every write goes through the leader (n1)
  buyCP(who: string, side: Side): string {
    if (this.split && this.n1.side !== side)
      return `${who}: ERROR, no leader`;
    const votes = this.reach(this.n1.side);
    if (votes.length < 2)
      return `${who}: ERROR, no majority`;
    if (this.n1.stock === 0)
      return `${who}: refused, out of stock`;
    this.clock++;
    for (const n of votes) {
      n.stock--;
      n.version = this.clock;
      n.orders.push(who);
    }
    return `${who}: OK, ${votes.length} of 3 replicas`;
  }

  // AP: the local replica accepts alone
  buyAP(who: string, side: Side): string {
    const local = this.reach(side)[0];
    if (local.stock === 0)
      return `${who}: refused, out of stock`;
    const left = local.stock - 1;
    this.clock++;
    for (const n of this.reach(side)) {
      n.stock = left;
      n.version = this.clock;
      n.orders.push(who);
    }
    return `${who}: OK, only ${local.name}`;
  }

  // reconnect: last-write-wins on the value,
  // union of the orders
  healAP() {
    this.split = false;
    const newest = this.nodes.reduce(
      (a, b) => (b.version > a.version ? b : a));
    const all = new Set(
      this.nodes.flatMap(n => n.orders));
    for (const n of this.nodes) {
      n.stock = newest.stock;
      n.version = newest.version;
      n.orders = [...all];
    }
  }
}

console.log("== CP, partitioned network");
const cp = new Cluster();
console.log(cp.buyCP("Ana", "A"));
console.log(cp.buyCP("Bruno", "B"));

console.log("== AP, partitioned network");
const ap = new Cluster();
console.log(ap.buyAP("Ana", "A"));
console.log(ap.buyAP("Bruno", "B"));
ap.healAP();
for (const n of ap.nodes)
  console.log(
    `${n.name}: stock=${n.stock} v${n.version}`);
console.log(
  `sold: [${ap.n1.orders.join(", ")}] for 1 unit`);
```

```output
== CP, partitioned network
Ana: OK, 2 of 3 replicas
Bruno: ERROR, no leader
== AP, partitioned network
Ana: OK, only n1
Bruno: OK, only n3
n1: stock=0 v2
n2: stock=0 v2
n3: stock=0 v2
sold: [Ana, Bruno] for 1 unit
```

```notes
33 = "Majority: 2 of 3. Alone, n3 would never have it."
65 = "Last-write-wins picks a number; it does not know the stock rule."
91 = "The replicas agree, and the damage is done: 2 confirmed sales."
```

```go name=partitioned_network.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type Node struct {
	name    string
	side    byte
	stock   int
	version int
	orders  []string
}

type Network struct {
	nodes       []*Node
	partitioned bool
	clock       int
}

func newNetwork() *Network {
	r := &Network{partitioned: true}
	for i, side := range []byte("AAB") {
		r.nodes = append(r.nodes, &Node{
			name: fmt.Sprintf("n%d", i+1),
			side: side, stock: 1,
		})
	}
	return r
}

func (r *Network) reachable(side byte) []*Node {
	var seen []*Node
	for _, n := range r.nodes {
		if !r.partitioned || n.side == side {
			seen = append(seen, n)
		}
	}
	return seen
}

// CP: every write goes through the leader (n1)
func (r *Network) buyCP(cust string, side byte) string {
	leader := r.nodes[0]
	if r.partitioned && leader.side != side {
		return cust + ": ERROR, no leader"
	}
	votes := r.reachable(leader.side)
	if len(votes) < 2 {
		return cust + ": ERROR, no majority"
	}
	if leader.stock == 0 {
		return cust + ": refused, out of stock"
	}
	r.clock++
	for _, n := range votes {
		n.stock--
		n.version = r.clock
		n.orders = append(n.orders, cust)
	}
	return fmt.Sprintf("%s: OK, %d of 3 replicas",
		cust, len(votes))
}

// AP: the local replica accepts on its own
func (r *Network) buyAP(cust string, side byte) string {
	local := r.reachable(side)[0]
	if local.stock == 0 {
		return cust + ": refused, out of stock"
	}
	updated := local.stock - 1
	r.clock++
	for _, n := range r.reachable(side) {
		n.stock, n.version = updated, r.clock
		n.orders = append(n.orders, cust)
	}
	return cust + ": OK, only " + local.name
}

// reconnect: last-write-wins on the value,
// union on the orders
func (r *Network) reconnectAP() {
	r.partitioned = false
	newest := *slices.MaxFunc(r.nodes, func(a, b *Node) int {
		return cmp.Compare(a.version, b.version)
	})
	var everyone []string
	for _, n := range r.nodes {
		for _, p := range n.orders {
			if !slices.Contains(everyone, p) {
				everyone = append(everyone, p)
			}
		}
	}
	for _, n := range r.nodes {
		n.stock, n.version = newest.stock, newest.version
		n.orders = slices.Clone(everyone)
	}
}

func main() {
	fmt.Println("== CP, network partitioned")
	cp := newNetwork()
	fmt.Println(cp.buyCP("Ana", 'A'))
	fmt.Println(cp.buyCP("Bruno", 'B'))

	fmt.Println("== AP, network partitioned")
	ap := newNetwork()
	fmt.Println(ap.buyAP("Ana", 'A'))
	fmt.Println(ap.buyAP("Bruno", 'B'))
	ap.reconnectAP()
	for _, n := range ap.nodes {
		fmt.Printf("%s: stock=%d v%d\n",
			n.name, n.stock, n.version)
	}
	fmt.Println("sold:", ap.nodes[0].orders,
		"for 1 unit")
}
```

```output
== CP, network partitioned
Ana: OK, 2 of 3 replicas
Bruno: ERROR, no leader
== AP, network partitioned
Ana: OK, only n1
Bruno: OK, only n3
n1: stock=0 v2
n2: stock=0 v2
n3: stock=0 v2
sold: [Ana Bruno] for 1 unit
```

```notes
51 = "Majority: 2 of 3. Alone, n3 would never have it."
86 = "Last-write-wins picks a number; it doesn't know the stock rule."
118 = "The replicas agree, and the damage is done: 2 confirmed sales."
```

```ruby name=partitioned_network.rb
Node = Struct.new(:name, :side, :stock, :version, :orders)

class Cluster
  attr_reader :nodes

  def initialize
    @nodes = [["n1", :a], ["n2", :a], ["n3", :b]]
             .map { |name, side| Node.new(name, side, 1, 0, []) }
    @split = true
    @clock = 0
  end

  # CP: every write goes through the leader (n1)
  def buy_cp(who, side)
    leader = nodes.first
    return "#{who}: ERROR, no leader" if @split && leader.side != side

    votes = reachable(leader.side)
    return "#{who}: ERROR, no majority" if votes.size < 2
    return "#{who}: rejected, out of stock" if leader.stock.zero?

    save(votes, leader.stock - 1, who)
    "#{who}: OK, #{votes.size} of 3 replicas"
  end

  # AP: the local replica accepts alone
  def buy_ap(who, side)
    local = reachable(side).first
    return "#{who}: rejected, out of stock" if local.stock.zero?

    save(reachable(side), local.stock - 1, who)
    "#{who}: OK, only #{local.name}"
  end

  # heal: last-write-wins on the value, union on orders
  def heal_ap
    @split = false
    newest = nodes.max_by(&:version)
    all = nodes.flat_map(&:orders).uniq
    nodes.each do |node|
      node.stock = newest.stock
      node.version = newest.version
      node.orders = all.dup
    end
  end

  private

  def reachable(side) = nodes.select { !@split || it.side == side }

  def save(replicas, stock, who)
    @clock += 1
    replicas.each do |node|
      node.stock = stock
      node.version = @clock
      node.orders << who
    end
  end
end

puts "== CP, network partitioned"
cp = Cluster.new
puts cp.buy_cp("Ana", :a)
puts cp.buy_cp("Bruno", :b)

puts "== AP, network partitioned"
ap = Cluster.new
puts ap.buy_ap("Ana", :a)
puts ap.buy_ap("Bruno", :b)
ap.heal_ap
ap.nodes.each { puts "#{it.name}: stock=#{it.stock} v#{it.version}" }
puts "sold: [#{ap.nodes.first.orders.join(", ")}] for 1 unit"
```

```output
== CP, network partitioned
Ana: OK, 2 of 3 replicas
Bruno: ERROR, no leader
== AP, network partitioned
Ana: OK, only n1
Bruno: OK, only n3
n1: stock=0 v2
n2: stock=0 v2
n3: stock=0 v2
sold: [Ana, Bruno] for 1 unit
```

```notes
19 = "A majority of 3 replicas is 2: with fewer, the leader refuses too."
38 = "Last-write-wins picks a number: it does not know the stock rule."
72 = "The replicas agree, and the damage is already done."
```

## incidente-estoque.log

{{quiz:c4-incident-1}}

# Sharding: the key you can't undo

- A replica scales reads; sharding splits the rows when the bottleneck is writes or size, and comes last.
- The shard key is the field of the most frequent query, so it touches only one shard.
- Hash % N moves almost everything when N changes; the consistent hash ring moves only the new shard's slice.

## ideia.md

```md
# Sharding: splitting the rows
- A replica scales reads. When the bottleneck is **writes or size**, the rows are split among databases: **sharding**.
- It's the last resort. Before: index, bigger machine, cache, replicas, table partitioning in the same database.
- With shards, a JOIN across shards, a globally unique id and a `@Transactional` that crosses shards stop being free.
- The **shard key** is the field of the most frequent query: in a store, `customer_id`.
- **hash % N** spreads, but changing N moves almost everything: from 3 to 4, ~75%.
- **Consistent hashing**: the new shard takes only its slice of the ring, ~1/N.
- A report that crosses shards comes from an analytical database, fed by **CDC** (Change Data Capture).
```

```panel
kind = "table"
title = "Strategies"
header = ["Strategy", "Good for", "Trap"]
rows = [
  ["Range", "scanning intervals in order", "an increasing key puts every write on the last shard"],
  ["Hash", "spreading the load", "changing N moves almost everything"],
  ["Consistent hashing", "adding a shard moving little", "needs virtual nodes to balance"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`transaction` covers one database; shards: `connects_to` and `connected_to(shard:)`.",
]
```

## incidente-shard-mes.log

{{quiz:c5-incident-1}}

## HashRing.java

```java
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;

public class HashRing {
    final TreeMap<Long, String> ring = new TreeMap<>();
    final int virtualNodes;
    HashRing(int virtualNodes) { this.virtualNodes = virtualNodes; }

    void add(String node) {
        for (int i = 0; i < virtualNodes; i++)
            ring.put(hash(node + "#" + i), node);
    }

    String nodeFor(String key) {
        var tail = ring.tailMap(hash(key));
        return tail.isEmpty()
            ? ring.firstEntry().getValue()
            : tail.get(tail.firstKey());
    }

    static long hash(String s) {
        try {
            byte[] b = s.getBytes(StandardCharsets.UTF_8);
            byte[] d = MessageDigest.getInstance("MD5")
                .digest(b);
            long h = 0;
            for (int i = 0; i < 8; i++)
                h = (h << 8) | (d[i] & 0xff);
            return h;
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    public static void main(String[] args) {
        int total = 100_000;
        String[] keys = new String[total];
        for (int i = 0; i < total; i++)
            keys[i] = code(i);
        var r = new HashRing(200);
        for (String n : List.of("shard-a",
                "shard-b", "shard-c")) r.add(n);
        String[] before = new String[total];
        for (int i = 0; i < total; i++)
            before[i] = r.nodeFor(keys[i]);

        r.add("shard-d");
        int moved = 0;
        for (int i = 0; i < total; i++)
            if (!r.nodeFor(keys[i]).equals(before[i]))
                moved++;
        System.out.printf(Locale.ROOT,
            "ring (3 -> 4): %d changed (%.1f%%)%n",
            moved, 100.0 * moved / total);

        int mod = 0;
        for (String c : keys) {
            long h = hash(c) & Long.MAX_VALUE;
            if (h % 3 != h % 4) mod++;
        }
        System.out.printf(Locale.ROOT,
            "hash %% N (3 -> 4): %d changed (%.1f%%)%n",
            mod, 100.0 * mod / total);
    }

    // realistic keys: base62 of a counter
    static final String A = "0123456789abcdefghij"
        + "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    static String code(long n) {
        var sb = new StringBuilder();
        n += 1_000_000;
        while (n > 0) {
            sb.append(A.charAt((int) (n % 62)));
            n /= 62;
        }
        return sb.reverse().toString();
    }
}
```

```output
ring (3 -> 4): 21982 changed (22.0%)
hash % N (3 -> 4): 74768 changed (74.8%)
```

```notes
11 = "Each node takes several points: the load balances out."
16 = "Clockwise: the 1st point ≥ h, the same as `ceilingEntry(h)` (ceiling). `floorEntry` would give the previous one."
25 = "MD5 here only spreads, it isn't security."
60 = "Only those with h % 3 == h % 4 stay: ~1 in 4."
```

```kotlin name=hash_ring.kt
import java.security.MessageDigest
import java.util.Locale

class HashRing(private val virtualNodes: Int) {
    private val ring = sortedMapOf<Long, String>()

    fun add(node: String) {
        repeat(virtualNodes) {
            ring[hash("$node#$it")] = node
        }
    }

    // no point ahead: wrap to the start of the ring
    fun nodeFor(key: String): String =
        ring.tailMap(hash(key)).values.firstOrNull()
            ?: ring.values.first()
}

fun hash(s: String): Long =
    MessageDigest.getInstance("MD5")
        .digest(s.toByteArray())
        .take(8)
        .fold(0L) { h, b ->
            (h shl 8) or (b.toLong() and 0xff)
        }

// realistic keys: base62 of a counter
const val A = "0123456789abcdefghij" +
    "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

fun code(n: Int): String =
    generateSequence(n + 1_000_000) { it / 62 }
        .takeWhile { it > 0 }
        .map { A[it % 62] }
        .joinToString("").reversed()

fun pct(n: Int, total: Int) =
    "%.1f".format(Locale.ROOT, 100.0 * n / total)

fun main() {
    val keys = List(100_000, ::code)
    val r = HashRing(virtualNodes = 200)
    listOf("shard-a", "shard-b", "shard-c")
        .forEach(r::add)
    val before = keys.map(r::nodeFor)

    r.add("shard-d")
    val moved = keys.indices
        .count { r.nodeFor(keys[it]) != before[it] }
    println("ring (3 -> 4): $moved changed " +
        "(${pct(moved, keys.size)}%)")

    val mod = keys.count {
        val h = hash(it) and Long.MAX_VALUE
        h % 3 != h % 4
    }
    println("hash % N (3 -> 4): $mod changed " +
        "(${pct(mod, keys.size)}%)")
}
```

```output
ring (3 -> 4): 21982 changed (22.0%)
hash % N (3 -> 4): 74768 changed (74.8%)
```

```notes
8 = "Each node takes several points: the load balances out."
15 = "Clockwise: the 1st point ≥ h. `tailMap` is the part of the map from there on."
20 = "MD5 here only spreads, it isn't security."
55 = "Only those with h % 3 == h % 4 stay: ~1 in 4."
```

```python name=hash_ring.py
import hashlib
from bisect import bisect_left, insort

class Ring:
    def __init__(self, virtual_nodes):
        self.virtual_nodes = virtual_nodes
        self.points, self.owners = [], {}

    def add(self, node):
        for i in range(self.virtual_nodes):
            h = hash_md5(f"{node}#{i}")
            insort(self.points, h)
            self.owners[h] = node

    def node_for(self, key):
        i = bisect_left(self.points, hash_md5(key))
        return self.owners[self.points[i % len(self.points)]]

# hash() of a str changes between runs; MD5 doesn't
def hash_md5(s):
    return int.from_bytes(hashlib.md5(s.encode()).digest()[:8])

# realistic keys: base62 of a counter
A = ("0123456789abcdefghij"
     "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ")

def code(n):
    n += 1_000_000
    letters = []
    while n > 0:
        n, rest = divmod(n, 62)
        letters.append(A[rest])
    return "".join(reversed(letters))

total = 100_000
keys = [code(i) for i in range(total)]
r = Ring(200)
for node in ("shard-a", "shard-b", "shard-c"):
    r.add(node)
before = [r.node_for(c) for c in keys]

r.add("shard-d")
moved = sum(r.node_for(c) != b for c, b in zip(keys, before))
print(f"ring (3 -> 4): {moved} changed "
      f"({moved / total:.1%})")

mod = sum(h % 3 != h % 4 for h in map(hash_md5, keys))
print(f"hash % N (3 -> 4): {mod} changed ({mod / total:.1%})")
```

```output
ring (3 -> 4): 21982 changed (22.0%)
hash % N (3 -> 4): 75143 changed (75.1%)
```

```notes
16 = "Clockwise: the first point greater than or equal to the hash."
47 = "Only keys with h % 3 == h % 4 stay: ~1 in 4."
```

```typescript name=hash-ring.ts
import { createHash } from "node:crypto";

// first 8 bytes of the MD5, as an unsigned integer
function hash(s: string): bigint {
  return createHash("md5").update(s).digest()
    .readBigUInt64BE(0);
}

class HashRing {
  // points sorted by hash
  ring: [bigint, string][] = [];
  virtual: number;
  constructor(virtual: number) {
    this.virtual = virtual;
  }

  add(node: string) {
    for (let i = 0; i < this.virtual; i++)
      this.ring.push([hash(`${node}#${i}`), node]);
    this.ring.sort(([a], [b]) => (a < b ? -1 : 1));
  }

  nodeOf(key: string): string {
    const h = hash(key);
    let lo = 0, hi = this.ring.length;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (this.ring[mid][0] < h) lo = mid + 1;
      else hi = mid;
    }
    return this.ring[lo % this.ring.length][1];
  }
}

// realistic keys: base62 of a counter
const A = "0123456789abcdefghij"
  + "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
function code(n: number): string {
  let out = "";
  for (n += 1_000_000; n > 0; n = Math.floor(n / 62))
    out = A[n % 62] + out;
  return out;
}

const keys = Array.from(
  { length: 100_000 }, (_, i) => code(i));
const r = new HashRing(200);
for (const n of ["shard-a", "shard-b", "shard-c"])
  r.add(n);
const before = keys.map(k => r.nodeOf(k));

r.add("shard-d");
const moved = keys.filter(
  (k, i) => r.nodeOf(k) !== before[i]).length;
const pct = (n: number) =>
  (100 * n / keys.length).toFixed(1);
console.log(
  `ring (3 -> 4): ${moved} changed (${pct(moved)}%)`);

const mod = keys.filter(
  k => hash(k) % 3n !== hash(k) % 4n).length;
console.log(
  `hash % N (3 -> 4): ${mod} changed (${pct(mod)}%)`);
```

```output
ring (3 -> 4): 21982 changed (22.0%)
hash % N (3 -> 4): 75143 changed (75.1%)
```

```notes
19 = "Each node takes several points: the load evens out."
28 = "Binary search for the first point with a hash at or after h, clockwise."
5 = "MD5 here only spreads, it is not security."
61 = "Only those with h % 3 == h % 4 stay: about 1 in 4."
```

```go name=hash_ring.go
package main

import (
	"crypto/md5"
	"encoding/binary"
	"fmt"
	"math"
	"slices"
)

type Ring struct {
	virtual int
	points  []uint64
	owners  map[uint64]string
}

func (r *Ring) add(node string) {
	for i := range r.virtual {
		h := hash(fmt.Sprintf("%s#%d", node, i))
		r.points = append(r.points, h)
		r.owners[h] = node
	}
	slices.Sort(r.points)
}

func (r *Ring) nodeFor(key string) string {
	i, _ := slices.BinarySearch(r.points, hash(key))
	return r.owners[r.points[i%len(r.points)]]
}

func hash(s string) uint64 {
	d := md5.Sum([]byte(s))
	return binary.BigEndian.Uint64(d[:8])
}

func main() {
	const total = 100_000
	keys := make([]string, total)
	for i := range keys {
		keys[i] = code(i)
	}
	r := &Ring{virtual: 200, owners: map[uint64]string{}}
	for _, node := range []string{"shard-a",
		"shard-b", "shard-c"} {
		r.add(node)
	}
	before := make([]string, total)
	for i, c := range keys {
		before[i] = r.nodeFor(c)
	}

	r.add("shard-d")
	moved := 0
	for i, c := range keys {
		if r.nodeFor(c) != before[i] {
			moved++
		}
	}
	fmt.Printf("ring (3 -> 4): %d changed (%.1f%%)\n",
		moved, 100*float64(moved)/total)

	mod := 0
	for _, c := range keys {
		h := hash(c) & math.MaxInt64
		if h%3 != h%4 {
			mod++
		}
	}
	fmt.Printf("hash %% N (3 -> 4): %d changed (%.1f%%)\n",
		mod, 100*float64(mod)/total)
}

// realistic keys: base62 of a counter
const alphabet = "0123456789abcdefghij" +
	"klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

func code(n int) string {
	var b []byte
	for n += 1_000_000; n > 0; n /= 62 {
		b = append(b, alphabet[n%62])
	}
	slices.Reverse(b)
	return string(b)
}
```

```output
ring (3 -> 4): 21982 changed (22.0%)
hash % N (3 -> 4): 74768 changed (74.8%)
```

```notes
18 = "Each node takes several points: the load balances out."
27 = "Clockwise: the 1st point ≥ h. Past the last one, `%` wraps to the first."
32 = "MD5 here only spreads, it isn't security."
65 = "Only h % 3 == h % 4 stays: ~1 in 4."
```

```ruby name=hash_ring.rb
require "digest/md5"

class Ring
  def initialize(virtual)
    @virtual = virtual
    @points = []
    @owners = {}
  end

  def add(node)
    @virtual.times do |i|
      point = Ring.hash_of("#{node}##{i}")
      @owners[point] = node
    end
    @points = @owners.keys.sort
  end

  def node_for(key)
    hash = Ring.hash_of(key)
    index = @points.bsearch_index { it >= hash } || 0
    @owners[@points[index]]
  end

  # the first 8 bytes of the MD5, unsigned
  def self.hash_of(text) = Digest::MD5.digest(text).unpack1("Q>")
end

# realistic keys: base62 of a counter
ALPHABET = [*"0".."9", *"a".."z", *"A".."Z"].join.freeze

def code(number)
  number += 1_000_000
  letters = +""
  while number.positive?
    number, rest = number.divmod(62)
    letters << ALPHABET[rest]
  end
  letters.reverse
end

total = 100_000
keys = Array.new(total) { code(it) }
ring = Ring.new(200)
%w[shard-a shard-b shard-c].each { ring.add(it) }
before = keys.map { ring.node_for(it) }

ring.add("shard-d")
moved = keys.zip(before).count { |key, node| ring.node_for(key) != node }
puts format("ring (3 -> 4): %<n>d changed (%<p>.1f%%)",
            n: moved, p: 100.0 * moved / total)

mod = keys.count do |key|
  hash = Ring.hash_of(key)
  hash % 3 != hash % 4
end
puts format("hash %% N (3 -> 4): %<n>d changed (%<p>.1f%%)",
            n: mod, p: 100.0 * mod / total)
```

```output
ring (3 -> 4): 21982 changed (22.0%)
hash % N (3 -> 4): 75143 changed (75.1%)
```

```notes
20 = "1st point ≥ hash; with none, wrap to the first."
54 = "Only h % 3 == h % 4 stays: ~1 in 4."
```

# Going deeper: what the interviewer digs into

- W + R > N makes the read cross the write, but it isn't linearizable: a concurrent read, a skewed clock and a sloppy quorum break the math.
- Split brain is the isolated primary that keeps writing; a lease in consensus with TTL and fencing prevent it.
- Monotonic reads: pin the user to one replica. Cheap-to-change shards: fixed logical partitions. Ids: UUIDv7.

## quorum.md

```md
# Quorum: the math and where it fails
- Leaderless, N=3, W=2, R=2: two groups of 2 out of 3 always overlap.
- The read queries at least one replica with the write; the client picks the newest version.
- **W + R > N is not linearizable**:
- a read concurrent with the write can go back in time;
- last-write-wins with a fast clock silently discards a newer write;
- **sloppy quorum** writes outside the usual N (hinted handoff) and undoes the overlap.
```

```notes
3 = "The quorum doesn't vote on the right value: it only guarantees that a replica with the write was queried."
```

```panel
kind = "table"
title = "Cassandra, 3 replicas in each of 2 datacenters"
header = ["Level", "Waits for", "Consequence"]
rows = [
  ["LOCAL_QUORUM", "2 of the 3 local ones", "local latency; whoever reads in the other datacenter may not see it"],
  ["QUORUM", "4 of 6", "overlap across regions; pays the round trip"],
  ["EACH_QUORUM", "a quorum in each datacenter", "same, stricter"],
]
```

```panel
kind = "table"
title = "PACELC with labels"
caption = "A configurable database has no fixed label."
header = ["Database", "Label"]
rows = [
  ["Cassandra", "PA/EL"],
  ["Spanner", "PC/EC"],
  ["MongoDB", "depends: majority pushes toward PC/EC; reading from secondaries, toward EL"],
]
```

## incidente-split-brain.log

{{quiz:c6-incident-1}}
