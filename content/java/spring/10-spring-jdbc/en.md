+++
title = "JdbcClient and Spring Data JDBC"
npc = "Potter Quirino"
hello = [
  "Welcome to the pottery. Everything here is made by hand, piece by piece.",
  "You shape the SQL; Spring just turns the wheel.",
]
after = "Bricks go in a full cart, never one per trip: batch."

[techniques.jdbc-optional]
name = "optional() in JdbcClient"
desc = "A lookup that may find nothing uses .optional(), because queryForObject throws EmptyResultDataAccessException."

[techniques.batch-update]
name = "batchUpdate from the templates"
desc = "A large load goes in batches with JdbcTemplate's batchUpdate, because JdbcClient has no batch."

[techniques.small-aggregate]
name = "Small aggregate in Data JDBC"
desc = "A large collection becomes its own aggregate, because each save() deletes and reinserts all the children."
+++

# You write the SQL, Spring turns the wheel

- The template gets the connection, binds the parameters, closes everything and translates the SQLException into a DataAccessException.
- JdbcClient is a fluent facade over the templates; the terminal (list, single, optional) says how many rows I expect.
- A lookup that may find nothing uses optional(): queryForObject throws EmptyResultDataAccessException and it becomes a 500 error.

## ideia.md

```md
# You write the SQL, Spring turns the wheel
- You write the SQL (Structured Query Language). The template, on top of JDBC (Java Database Connectivity), gets the connection, binds the parameters and closes everything.
- It translates the `SQLException` into a `DataAccessException`, which does not depend on the database.
- `JdbcClient` is a fluent facade: `sql`, `param`, `query(Type.class)` and a terminal.
- The terminal says how many rows you expect: `list()` zero or more, `single()` exactly one, `optional()` zero or one.
- A lookup that may find nothing: `optional()`. `queryForObject` throws `EmptyResultDataAccessException`.
```

```notes
4 = "Boot already registers the three beans: `JdbcClient`, `JdbcTemplate` and `NamedParameterJdbcTemplate`."
```

```panel
kind = "flow"
title = "What the template does for you"
steps = [
  "connection (from the pool or the transaction)",
  "PreparedStatement",
  "binds the parameters",
  "executes",
  "RowMapper",
  "closes everything",
  "translates the exception",
]
```

## Queries.java

```java
import java.util.List;
import java.util.Optional;
import org.h2.jdbcx.JdbcDataSource;
import org.springframework.dao.DuplicateKeyException;
import org.springframework.jdbc.core.simple.JdbcClient;

public class Queries {
    record Customer(long id, String name,
                    String homeCity) { }

    static Optional<Customer> one(JdbcClient j, long id) {
        return j.sql("select * from customer"
                + " where id = :id")
            .param("id", id)
            .query(Customer.class).optional();
    }

    public static void main(String[] args) {
        var ds = new JdbcDataSource();
        ds.setURL("jdbc:h2:mem:shop;DB_CLOSE_DELAY=-1");
        var j = JdbcClient.create(ds);  // in Boot: the bean
        j.sql("create table customer(id int primary key,"
            + " name varchar(30),"
            + " home_city varchar(30))").update();
        j.sql("insert into customer values"
            + " (7, 'Ana', 'Recife'),"
            + " (8, 'Bia', 'Natal')").update();

        System.out.println(one(j, 7));
        System.out.println(one(j, 9999));
        System.out.println(
            j.sql("select name from customer"
                    + " where id in (:ids)")
                .param("ids", List.of(7, 8))
                .query(String.class).list());
        try {
            j.sql("insert into customer"
                + " values (7, 'X', 'Y')").update();
        } catch (DuplicateKeyException e) {
            System.out.println("duplicate: "
                + e.getClass().getSimpleName());
        }
    }
}
```

```output
Optional[Customer[id=7, name=Ana, homeCity=Recife]]
Optional.empty
[Ana, Bia]
duplicate: DuplicateKeyException
```

```notes
15 = "`Customer` is built through its constructor, and `home_city` matches `homeCity`."
21 = "In a Boot app, this is the injected bean, already tied to the pool."
34 = "The collection becomes `in (?, ?)`, one parameter per element."
39 = "The exception arrives translated: the same `catch` works on PostgreSQL."
```

## armadilha.java

{{quiz:c1-trap-1}}

# A full cart: batch

- In a load, what costs is the number of trips to the database, not the INSERT: one update() per row is one trip per row.
- The templates' batchUpdate prepares the statement once and sends the parameters in batches; JdbcClient has no batch.
- Commit per batch: per row is slow, and in one giant transaction you hold locks and lose everything if it fails at the end.

## Batch.java

```java
import java.lang.reflect.*;
import java.sql.*;
import java.util.*;
import javax.sql.DataSource;
import org.h2.jdbcx.JdbcDataSource;
import org.springframework.jdbc.core.JdbcTemplate;

public class Batch {
    static int trips;

    static Object call(Method m, Object o, Object[] a)
            throws Throwable {
        try { return m.invoke(o, a); }
        catch (InvocationTargetException e) {
            throw e.getCause();
        }
    }

    // proxy that only counts: each execute* is a trip
    static Object counting(Object target, Class<?> type) {
        InvocationHandler h = (p, m, a) -> {
            Object r = call(m, target, a);
            var n = m.getName();
            if (n.startsWith("execute")) trips++;
            if (n.equals("prepareStatement"))
                return counting(r, PreparedStatement.class);
            if (n.equals("getConnection"))
                return counting(r, Connection.class);
            return r;
        };
        return Proxy.newProxyInstance(
            type.getClassLoader(),
            new Class<?>[] { type }, h);
    }

    public static void main(String[] args) {
        var h2 = new JdbcDataSource();
        h2.setURL("jdbc:h2:mem:batch;DB_CLOSE_DELAY=-1");
        new JdbcTemplate(h2).execute(
            "create table item(id int, name varchar(9))");
        var jdbc = new JdbcTemplate(
            (DataSource) counting(h2, DataSource.class));
        var sql = "insert into item values (?, ?)";
        var rows = new ArrayList<Object[]>();
        for (int i = 0; i < 1000; i++)
            rows.add(new Object[] { i, "n" + i });

        for (var r : rows) jdbc.update(sql, r);
        System.out.println("update() in a loop: "
            + trips + " trips");

        jdbc.update("delete from item");
        trips = 0;
        jdbc.batchUpdate(sql, rows, 500, (ps, r) -> {
            ps.setInt(1, (Integer) r[0]);
            ps.setString(2, (String) r[1]);
        });
        System.out.println("batchUpdate, batch 500: "
            + trips + " trips");
    }
}
```

```output
update() in a loop: 1000 trips
batchUpdate, batch 500: 2 trips
```

```notes
19 = "The proxy only counts: each driver `execute*` is a trip to the database. Nothing changes in behavior."
48 = "A thousand `update()` calls, a thousand trips. Over a real network, each one waits for its reply."
54 = "`batchUpdate(sql, list, 500, setter)` cuts into batches of 500 and returns an `int[][]`: two trips. `JdbcClient` has no batch; `JdbcTemplate` and `NamedParameterJdbcTemplate` do."
```

```panel
kind = "table"
title = "Where the commit goes"
header = ["Commit", "Cost", "If it fails halfway"]
rows = [
  ["per row", "the database writes the WAL (Write-Ahead Log) on every row", "what is done stays"],
  ["per batch", "one WAL per batch", "restarts from the last committed batch"],
  ["single transaction", "locks held the whole time", "loses everything"],
]
```

## incidente-carga.log

{{quiz:c2-incident-1}}

# The aggregate goes whole

- Spring Data JDBC loads the whole aggregate and only writes on save(): no session, lazy loading, cache or dirty checking.
- With no snapshot of what it read, save() on an existing aggregate deletes all the children and inserts them all again: the aggregate is small.
- Another aggregate comes in only by its id, with AggregateReference, never as an object.

## ideia.md

```md
# The aggregate goes whole
- In **DDD** (Domain-Driven Design), the aggregate is the root and what belongs to it. Fetch it, and it all comes.
- Unlike JPA (Jakarta Persistence API), Spring Data JDBC only writes on `save()`: no session, lazy loading, cache or dirty checking.
- With no snapshot of what it read, `save()` on an existing aggregate updates the root, deletes **all** the children and inserts them all again. That is why the aggregate must be small.
- Another aggregate comes in only by its id: `AggregateReference`, never as an object.
```

```panel
kind = "table"
title = "JPA versus Data JDBC"
header = ["", "JPA", "Data JDBC"]
rows = [
  ["On load", "root; children on demand", "the whole aggregate"],
  ["On write", "only what changed, at flush", "rewrites everything, on `save()`"],
  ["Knows what changed", "yes, from the snapshot", "no"],
  ["Another aggregate", "association", "`AggregateReference` (only the id)"],
]
```

## Aggregate.java

```java
import java.util.*;

public class Aggregate {
    record Item(String product, int qty) {}

    // JPA: compares with the snapshot from the read
    static int jpa(List<Item> snapshot,
                   List<Item> current) {
        int updates = 0;
        for (int i = 0; i < current.size(); i++)
            if (!current.get(i).equals(snapshot.get(i)))
                updates++;
        return updates;
    }

    public static void main(String[] args) {
        for (int total : new int[] {3, 5000}) {
            List<Item> snapshot = new ArrayList<>();
            for (int i = 0; i < total; i++)
                snapshot.add(new Item("p" + i, 1));
            var current = new ArrayList<>(snapshot);
            current.set(1, new Item("p1", 3));
            System.out.println(total
                + " items, change the qty of 1:");
            System.out.println("  JPA: "
                + jpa(snapshot, current) + " UPDATE");
            // Data JDBC has no snapshot: rewrites
            System.out.println("  Data JDBC: "
                + "UPDATE root, DELETE items, "
                + current.size() + " INSERTs");
        }
    }
}
```

```output
3 items, change the qty of 1:
  JPA: 1 UPDATE
  Data JDBC: UPDATE root, DELETE items, 3 INSERTs
5000 items, change the qty of 1:
  JPA: 1 UPDATE
  Data JDBC: UPDATE root, DELETE items, 5000 INSERTs
```

```notes
11 = "The snapshot from the read says what changed: only the changed item becomes an UPDATE."
28 = "With no snapshot, Data JDBC does not know what changed: it deletes the items and inserts them all again."
```

```panel
kind = "bars"
title = "Change 1 item of order 7 (3 items)"
caption = "From the page's lab: JPA with findById + dirty checking; Data JDBC with findById + save."
unit = "statements"
items = [
  { label = "JdbcClient", value = 1.0, color = "ok", text = "1" },
  { label = "JPA", value = 3.0, color = "tipo", text = "3" },
  { label = "Spring Data JDBC", value = 7.0, color = "erro", text = "7" },
]
```

## incidente-carrinho.log

{{quiz:c3-incident-1}}

# Choosing the tool and sharing the transaction

- I choose by use case, in the same service: JPA for an aggregate with rules, JdbcClient for reports and loads, Data JDBC for a small aggregate.
- All three use the same @Transactional: with JPA, JdbcClient gets the same connection and the same transaction.
- Plain SQL does not trigger a flush: before reading through JdbcClient what I changed through JPA, I call em.flush().

## ideia.md

```md
# One tool per use case
- All three fit in the same service, each in its own case.
- They all use the same `@Transactional`. With JPA, the `JpaTransactionManager` hands `JdbcClient` the same connection and the same transaction.
- Plain SQL **does not trigger a flush**: before reading through `JdbcClient` what changed through JPA, call `em.flush()`.
```

```notes
3 = "With JDBC only, Boot configures a `JdbcTransactionManager`; with JPA, a `JpaTransactionManager`, which exposes the connection."
```

```panel
kind = "table"
title = "Choose by use case"
header = ["Tool", "Choose when", "Avoid when"]
rows = [
  ["JPA", "aggregate with rules and associations", "reports and bulk loads"],
  ["JdbcClient", "reports, database-specific SQL, loads", "lots of domain rules and associations"],
  ["Data JDBC", "small aggregate, no session", "aggregate with thousands of children"],
]
```

## incidente-fechamento.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- A pool exhausted while the database is idle means connections held without work: isolate the job and keep transactions short.
- On PostgreSQL, beyond batch: reWriteBatchedInserts=true and COPY.
- In Data JDBC, save() with an assigned id and no @Version becomes an UPDATE of 0 rows, which throws IncorrectUpdateSemanticsDataAccessException.

## incidente-pool.log

{{quiz:c5-incident-1}}

## carga.md

```md
# Fast loading on PostgreSQL and JPA
- `reWriteBatchedInserts=true` (off by default) rewrites the batch into a multi-row INSERT. The driver docs speak of 2 to 3 times faster: measure in your case.
- For a large load, `COPY ... FROM STDIN`, through the driver's `CopyManager`.
- In JPA, `IDENTITY` turns off INSERT batching: use a sequence, `hibernate.jdbc.batch_size` and `flush()` + `clear()` every batch.
- In Data JDBC, `save()` with an assigned id and no `@Version` becomes an UPDATE of 0 rows, which throws `IncorrectUpdateSemanticsDataAccessException`. Ways out: `Persistable`, `@Version` or `JdbcAggregateTemplate.insert()`.
```

```notes
5 = "On load, Data JDBC runs one query for the roots plus one per collection of each aggregate. Single Query Loading, which joins it all, is experimental and restricted."
```

```panel
kind = "text"
title = "COPY through the driver"
lines = [
  "`CopyManager cm = con.unwrap(PGConnection.class).getCopyAPI();`",
  "`cm.copyIn(\"COPY item FROM STDIN (FORMAT csv)\", reader);`",
]
```
