+++
title = "Databases with Exposed and PostgreSQL"
npc = "Master Benício Tabela"
hello = [
  "Welcome, traveler. Every service in this land keeps its memory in a database, and a careless query can empty the vault.",
  "I will teach you to open connections with a budget, to read and write tables with Exposed, and to change data all at once or not at all.",
]
after = "Well done. Your service now borrows connections with care, never pastes input into a query, and leaves no change half written."

[techniques.pool-size-is-a-budget]
name = "The pool is a budget"
desc = "A pool holds a fixed number of connections, and `connectionTimeout` limits the wait. Give each connection back quickly, so the next request does not time out."

[techniques.query-with-the-exposed-dsl]
name = "Query with the Exposed DSL"
desc = "A `Table` object names the columns, and `insert`, `selectAll().where { ... }` and `update` build typed statements. A wrong column or type fails to compile."

[techniques.bind-values-never-paste]
name = "Bind values, never paste them"
desc = "A value pasted into an SQL string can change the query, which is SQL injection. Send values as binds, with `?` in JDBC or the Exposed DSL, and the text stays a value."

[techniques.one-transaction-one-change]
name = "One transaction per change"
desc = "A change with several statements goes in one `transaction { }`. An exception rolls it all back, and a nullable column is a `T?` in Kotlin."
+++

# Connections and the pool

- Opening a connection costs time, so a pool keeps a few open and lends them.
- The pool has a maximum, and `connectionTimeout` says how long a caller waits.
- `Database.connect` gives Exposed the pool.

## ideia.md

```md
# Connections and the pool
- JDBC is the JVM's standard way to talk to a database, through a driver.
- Opening a connection takes time, so `HikariCP` keeps some open in a pool and lends them. `maximumPoolSize` limits how many exist.
- With all of them lent, the next caller waits. `connectionTimeout` says for how long, and then the call fails.
- A connection goes back to the pool on `close()`, or when `use { }` ends.
- `Database.connect(pool)` tells Exposed which pool to use, and each `transaction { }` borrows one connection.
- Compare Lambdaria's Rust: `crates/server/src/db.rs` opens a pool of at most 10 connections and lets a caller wait 5 seconds for one (ADR 022).
- See the Exposed documentation, "Get started with Exposed".
```

```notes
3 = "The pool's size is a budget, not a suggestion."
4 = "The wait has a limit, and after it the call fails."
5 = "A connection that is not given back is one nobody else can use."
```

## pool.kt

```kotlin
import com.zaxxer.hikari.HikariConfig
import com.zaxxer.hikari.HikariDataSource
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

fun main() {
    val config = HikariConfig().apply {
        jdbcUrl = System.getenv("JDBC_DATABASE_URL")
        maximumPoolSize = 3
    }
    HikariDataSource(config).use { pool ->
        Database.connect(pool)
        val answer = transaction {
            exec("SELECT 41 + 1") { rows ->
                rows.next()
                rows.getInt(1)
            }
        }
        println("answer: $answer")
        println("pool maximum: ${pool.maximumPoolSize}")
    }
}
```

```output
answer: 42
pool maximum: 3
```

```notes
9 = "The pool never holds more than this many connections."
12 = "Exposed now borrows its connections from the pool."
13 = "One transaction borrows a connection and returns it at the end."
```

## exhausted.kt

```kotlin
import com.zaxxer.hikari.HikariConfig
import com.zaxxer.hikari.HikariDataSource
import java.sql.SQLTransientConnectionException

fun main() {
    val config = HikariConfig().apply {
        jdbcUrl = System.getenv("JDBC_DATABASE_URL")
        maximumPoolSize = 2
        connectionTimeout = 250
    }
    HikariDataSource(config).use { pool ->
        val first = pool.connection
        val second = pool.connection
        try {
            pool.connection
        } catch (e: SQLTransientConnectionException) {
            println("third call failed: ${e.message?.substringAfter("ms ")}")
        }
        first.close()
        pool.connection.use { println("after a release: ok") }
        second.close()
    }
}
```

```output
third call failed: (total=2, active=2, idle=0, waiting=0)
after a release: ok
```

```notes
13 = "Both connections of the pool are lent now."
15 = "The pool is empty, so this call waits and then fails."
19 = "Giving one back lets the next caller in."
```

## incident-pool.log

{{quiz:c1-incident-1}}

# Tables and the Exposed DSL

- A `Table` object describes a table, and each `val` is a column.
- `insert`, `selectAll().where { }` and `update` build the SQL from typed code.
- A wrong column name or type does not compile.

## ideia.md

```md
# Tables and the Exposed DSL
- An `object` that extends `Table` names the table and its columns: `integer`, `varchar`, `text`. `primaryKey` says which column identifies a row.
- `SchemaUtils.create(Table)` creates the table if it is missing. Real services use migrations for that, as chapter 5 shows.
- `Table.insert { it[column] = value }` adds a row. The column fixes the type, so a `String` into an `integer` column does not compile.
- `Table.selectAll().where { condition }` reads rows. Conditions use infix names such as `eq`, `less` and `greaterEq`, and `and` joins them.
- `row[Table.column]` reads a value with the column's own type.
- `Table.update({ condition }) { it[column] = value }` changes rows and returns how many it changed. `deleteWhere` removes them.
- Every call runs inside a `transaction { }`, which the next chapters explain.
- See the Exposed documentation, "Get started with Exposed".
```

```notes
2 = "The table is a Kotlin object, and its columns are typed properties."
5 = "The condition is typed code, not a string."
7 = "An update tells you how many rows it changed."
```

## shop.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Potions : Table("potions") {
    val id = integer("id").autoIncrement()
    val name = varchar("name", 40)
    val price = integer("price")
    override val primaryKey = PrimaryKey(id)
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Potions)
        for ((potion, price) in listOf("healing" to 12, "speed" to 45, "mana" to 30)) {
            Potions.insert {
                it[name] = potion
                it[Potions.price] = price
            }
        }
        for (row in Potions.selectAll().orderBy(Potions.price)) {
            println("${row[Potions.id]} ${row[Potions.name]} ${row[Potions.price]}")
        }
    }
}
```

```output
1 healing 12
3 mana 30
2 speed 45
```

```notes
8 = "The table is a Kotlin object, and each column is typed."
20 = "Each insert adds one row."
25 = "Rows come back sorted by price, not in insertion order."
```

## change.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.greaterEq
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.core.less
import org.jetbrains.exposed.v1.core.plus
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.batchInsert
import org.jetbrains.exposed.v1.jdbc.deleteWhere
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.update

object Potions : Table("potions") {
    val id = integer("id").autoIncrement()
    val name = varchar("name", 40)
    val price = integer("price")
    override val primaryKey = PrimaryKey(id)
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Potions)
        Potions.batchInsert(listOf("healing" to 12, "speed" to 45, "mana" to 30)) { (potion, cost) ->
            this[Potions.name] = potion
            this[Potions.price] = cost
        }
        val raised = Potions.update({ Potions.price greaterEq 30 }) { it[price] = price + 5 }
        println("raised: $raised")
        val cheap = Potions.selectAll().where { Potions.price less 20 }.map { it[Potions.name] }
        println("cheap: $cheap")
        val removed = Potions.deleteWhere { name eq "mana" }
        println("removed: $removed")
    }
}
```

```output
raised: 2
cheap: [healing]
removed: 1
```

```notes
29 = "`update` returns the number of rows it changed."
31 = "The condition is typed code, so a wrong column does not compile."
33 = "`deleteWhere` also says how many rows it removed."
```

# Binds and SQL injection

- An SQL string built from input lets the input change the query.
- A bind sends the value apart from the text, so it is only ever a value.
- The Exposed DSL always binds.

## ideia.md

```md
# Binds and SQL injection
- If you paste input into an SQL string with a template, the database cannot tell your text from the user's. Quotes in the input become part of the query.
- That is SQL injection. An input such as `' OR '1'='1` turns a filter into a condition that is always true, and the query returns rows it should hide.
- A bind keeps the two apart: the query text has a `?`, and the value travels separately. The database never reads it as SQL.
- In plain JDBC, a `PreparedStatement` with `setString` binds. A `Statement` plus a template does not.
- The Exposed DSL binds every value you give it: `where { Potions.name eq input }` is safe by construction.
- Escaping quotes by hand is not a fix. Bind, always.
- See the Exposed documentation, "Get started with Exposed".
```

```notes
3 = "The quote in the input ends the text early, and the rest runs as SQL."
4 = "The value never becomes part of the query text."
```

## pasted.kt

```kotlin
import java.sql.DriverManager

fun main() {
    DriverManager.getConnection(System.getenv("JDBC_DATABASE_URL")).use { connection ->
        connection.createStatement().use { statement ->
            statement.execute("CREATE TABLE potions (name TEXT, secret BOOLEAN)")
            statement.execute("INSERT INTO potions VALUES ('healing', false), ('elixir', true)")
            val input = "' OR '1'='1"
            val sql = "SELECT name FROM potions WHERE secret = false AND name = '$input'"
            println(sql)
            val rows = statement.executeQuery(sql)
            while (rows.next()) {
                println("found: ${rows.getString(1)}")
            }
        }
    }
}
```

```output
SELECT name FROM potions WHERE secret = false AND name = '' OR '1'='1'
found: healing
found: elixir
```

```notes
9 = "The input is pasted into the text of the query."
11 = "The database runs the whole text, including what the input added."
```

## bound.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.and
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import java.sql.DriverManager

object Potions : Table("potions") {
    val name = varchar("name", 40)
    val secret = bool("secret")
}

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    val db = Database.connect(url, driver = "org.postgresql.Driver")
    val input = "' OR '1'='1"
    transaction(db) {
        SchemaUtils.create(Potions)
        Potions.insert { it[name] = "healing"; it[secret] = false }
        Potions.insert { it[name] = "elixir"; it[secret] = true }
        val found = Potions.selectAll().where { (Potions.secret eq false) and (Potions.name eq input) }
        println("dsl found: ${found.map { it[Potions.name] }}")
    }
    DriverManager.getConnection(url).use { connection ->
        val sql = "SELECT name FROM potions WHERE secret = false AND name = ?"
        connection.prepareStatement(sql).use { statement ->
            statement.setString(1, input)
            val rows = statement.executeQuery()
            println("jdbc found: ${generateSequence { if (rows.next()) rows.getString(1) else null }.toList()}")
        }
    }
}
```

```output
dsl found: []
jdbc found: []
```

```notes
24 = "The DSL sends the input as a bind."
28 = "The `?` marks where the value goes."
30 = "The value travels apart from the query text."
```

## trap-pasted.kt

{{quiz:c3-trap-1}}

# Transactions and nullable columns

- A `transaction { }` commits when it ends and rolls back when it throws.
- Without one, each statement is its own change.
- A nullable column reads as a `T?`.

## ideia.md

```md
# Transactions and nullable columns
- A transaction groups statements into one change: all of them take effect, or none does.
- `transaction { }` in Exposed opens one, commits when the block ends, and rolls back if the block throws. The exception then goes on to the caller.
- Plain JDBC starts in auto-commit mode: every statement is committed on its own. An exception between two statements leaves the first one done.
- A nullable column is declared with `.nullable()`, and `row[column]` is a `T?`. The compiler makes you handle the `null`.
- Filter on `null` with `isNull()`, never with `eq null`.
- See the Exposed documentation, "Transactions".
```

```notes
3 = "A throw inside the block undoes everything the block wrote."
4 = "Each statement is already a finished change here."
5 = "The type of a nullable column tells you the value may be missing."
```

## half_write.kt

```kotlin
import java.sql.DriverManager

fun main() {
    val url = System.getenv("JDBC_DATABASE_URL")
    DriverManager.getConnection(url).use { connection ->
        connection.createStatement().use { statement ->
            statement.execute("CREATE TABLE accounts (owner TEXT PRIMARY KEY, balance INT)")
            statement.execute("INSERT INTO accounts VALUES ('ana', 100), ('bruno', 100)")
            try {
                statement.executeUpdate("UPDATE accounts SET balance = balance - 50 WHERE owner = 'ana'")
                throw IllegalStateException("bank offline")
            } catch (e: IllegalStateException) {
                println("failed: ${e.message}")
            }
            val rows = statement.executeQuery("SELECT owner, balance FROM accounts ORDER BY owner")
            while (rows.next()) {
                println("${rows.getString(1)}=${rows.getInt(2)}")
            }
        }
    }
}
```

```output
failed: bank offline
ana=50
bruno=100
```

```notes
10 = "This update is already committed on its own."
11 = "The failure comes after the debit and before the credit."
```

## atomic.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.core.minus
import org.jetbrains.exposed.v1.core.plus
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.update

object Accounts : Table("accounts") {
    val owner = varchar("owner", 20)
    val balance = integer("balance")
    override val primaryKey = PrimaryKey(owner)
}

fun transfer(amount: Int, fail: Boolean) = transaction {
    Accounts.update({ Accounts.owner eq "ana" }) { it[balance] = balance - amount }
    if (fail) throw IllegalStateException("bank offline")
    Accounts.update({ Accounts.owner eq "bruno" }) { it[balance] = balance + amount }
}

fun show(label: String) = transaction {
    val all = Accounts.selectAll().orderBy(Accounts.owner).map { "${it[Accounts.owner]}=${it[Accounts.balance]}" }
    println("$label: $all")
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Accounts)
        Accounts.insert { it[owner] = "ana"; it[balance] = 100 }
        Accounts.insert { it[owner] = "bruno"; it[balance] = 100 }
    }
    try {
        transfer(50, fail = true)
    } catch (e: IllegalStateException) {
        println("failed: ${e.message}")
    }
    show("after failure")
    transfer(50, fail = false)
    show("after success")
}
```

```output
failed: bank offline
after failure: [ana=100, bruno=100]
after success: [ana=50, bruno=150]
```

```notes
18 = "Both updates belong to one transaction."
20 = "A throw here rolls back the debit above."
```

## nullable.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.isNull
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction

object Potions : Table("potions") {
    val name = varchar("name", 40)
    val note = text("note").nullable()
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Potions)
        Potions.insert { it[name] = "healing"; it[note] = "red, sweet" }
        Potions.insert { it[name] = "mana" }
        for (row in Potions.selectAll().orderBy(Potions.name)) {
            val note: String? = row[Potions.note]
            println("${row[Potions.name]}: ${note ?: "(no note)"}")
        }
        val without = Potions.selectAll().where { Potions.note.isNull() }.count()
        println("without a note: $without")
    }
}
```

```output
healing: red, sweet
mana: (no note)
without a note: 1
```

```notes
11 = "`nullable()` makes the column a `String?` in Kotlin."
21 = "The value may be `null`, so the type says so."
24 = "`isNull()` is the filter for a missing value."
```

## incident-half.log

{{quiz:c4-incident-1}}

# Extra: migrations and the N+1 query

- A migration is a versioned SQL script, applied once and in order.
- The N+1 problem is one query for the list plus one more per item.
- A join answers the same question in one statement.

## ideia.md

```md
# Extra: migrations and the N+1 query
- `SchemaUtils.create` is fine for a lesson. A service changes its schema over time, so it keeps numbered SQL scripts and applies each one once, in order.
- A small table, such as `schema_version`, records which versions ran. A new run applies only the missing ones, so running twice changes nothing.
- Never edit a script that already ran somewhere. Add a new version.
- Compare Lambdaria's Rust: `crates/server/migrations/` holds numbered files, and `db.rs` applies the ones the database does not have (ADR 022).
- The N+1 query: you read a list of shops, then run one more query per shop to read its potions. A hundred shops make 101 statements.
- A join reads the shops and their potions in one statement. Count the statements, not the lines of code.
- Exposed's DAO layer has the same trap when a property loads its related rows one entity at a time. That layer is not in this lesson's runner, but the fix is the same: load the related rows together.
- See the Exposed documentation, "Get started with Exposed".
```

```notes
3 = "The version table is what makes a second run harmless."
6 = "The cost is the number of statements, not the size of the loop."
```

## migrations.kt

```kotlin
import java.sql.Connection
import java.sql.DriverManager

val migrations = listOf(
    1 to "CREATE TABLE potions (id SERIAL PRIMARY KEY, name TEXT NOT NULL)",
    2 to "ALTER TABLE potions ADD COLUMN price INT NOT NULL DEFAULT 10",
    3 to "INSERT INTO potions (name) VALUES ('healing'), ('mana')",
)

fun migrate(connection: Connection): List<Int> {
    connection.createStatement().use {
        it.execute("CREATE TABLE IF NOT EXISTS schema_version (version INT PRIMARY KEY)")
    }
    val done = mutableSetOf<Int>()
    connection.createStatement().use { statement ->
        val rows = statement.executeQuery("SELECT version FROM schema_version")
        while (rows.next()) done += rows.getInt(1)
    }
    val applied = mutableListOf<Int>()
    for ((version, script) in migrations.sortedBy { it.first }) {
        if (version in done) continue
        connection.autoCommit = false
        connection.createStatement().use { it.execute(script) }
        connection.prepareStatement("INSERT INTO schema_version VALUES (?)").use {
            it.setInt(1, version)
            it.executeUpdate()
        }
        connection.commit()
        connection.autoCommit = true
        applied += version
    }
    return applied
}

fun main() {
    DriverManager.getConnection(System.getenv("JDBC_DATABASE_URL")).use { connection ->
        println("first run applied: ${migrate(connection)}")
        println("second run applied: ${migrate(connection)}")
        connection.createStatement().use { statement ->
            val rows = statement.executeQuery("SELECT name, price FROM potions ORDER BY name")
            while (rows.next()) println("${rows.getString(1)} ${rows.getInt(2)}")
        }
    }
}
```

```output
first run applied: [1, 2, 3]
second run applied: []
healing 10
mana 10
```

```notes
4 = "Each version is a script that runs once."
21 = "A version that already ran is skipped."
28 = "The script and its version record commit together."
```

## n_plus_one.kt

```kotlin
import org.jetbrains.exposed.v1.core.Table
import org.jetbrains.exposed.v1.core.eq
import org.jetbrains.exposed.v1.jdbc.Database
import org.jetbrains.exposed.v1.jdbc.SchemaUtils
import org.jetbrains.exposed.v1.jdbc.insert
import org.jetbrains.exposed.v1.jdbc.selectAll
import org.jetbrains.exposed.v1.jdbc.transactions.transaction
import org.jetbrains.exposed.v1.jdbc.transactions.TransactionManager

object Shops : Table("shops") {
    val id = integer("id").autoIncrement()
    val name = varchar("name", 20)
    override val primaryKey = PrimaryKey(id)
}

object Potions : Table("potions") {
    val id = integer("id").autoIncrement()
    val shopId = reference("shop_id", Shops.id)
    val name = varchar("name", 20)
    override val primaryKey = PrimaryKey(id)
}

fun main() {
    Database.connect(System.getenv("JDBC_DATABASE_URL"), driver = "org.postgresql.Driver")
    transaction {
        SchemaUtils.create(Shops, Potions)
        for (shopName in listOf("north", "south", "east")) {
            val shop = Shops.insert { it[name] = shopName }[Shops.id]
            for (n in 1..2) Potions.insert { it[shopId] = shop; it[name] = "$shopName-$n" }
        }
        val start = TransactionManager.current().statementCount
        var count = 0
        for (shop in Shops.selectAll()) {
            count += Potions.selectAll().where { Potions.shopId eq shop[Shops.id] }.count().toInt()
        }
        println("one by one: $count potions, statements: ${TransactionManager.current().statementCount - start}")
        val before = TransactionManager.current().statementCount
        val joined = (Shops innerJoin Potions).selectAll().count()
        println("join: $joined potions, statements: ${TransactionManager.current().statementCount - before}")
    }
}
```

```output
one by one: 6 potions, statements: 4
join: 6 potions, statements: 1
```

```notes
33 = "One query for the shops, then one more for each of them."
38 = "A join reads both tables in one statement."
```

## incident-migration.log

{{quiz:c5-incident-1}}
