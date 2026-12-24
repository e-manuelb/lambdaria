+++
title = "ORM, JPA and the N+1 problem"
npc = "Courier Lépido"
hello = [
  "I used to be the most worn-out courier of the catacombs: one volume per trip, fifty trips per list.",
  "Now I count the trips before I climb the stairs. Come, I'll show you the counter.",
]
after = "One single trip, with JOIN FETCH, and my legs thank you."

[track_titles]
python = "ORM, SQLAlchemy and the N+1 problem"

[techniques.join-fetch]
name = "JOIN FETCH in the use case"
desc = "When the screen will use the association, fetch it together (JOIN FETCH or @EntityGraph): 1 query instead of 1 + N."

[techniques.paginate-ids-first]
name = "Paginate the ids first"
desc = "JOIN FETCH of a collection with Pageable paginates in memory and counts wrong; paginate only the ids, then fetch those orders with their items."

[techniques.open-in-view-off]
name = "Turn open-in-view off"
desc = "With spring.jpa.open-in-view=false, lazy loading doesn't leak into the JSON or hold the connection; each case becomes an explicit fetch or a DTO."
+++

# One trip to the database per order

- Spring Data generates JPQL, Hibernate generates SQL and in the end it is all JDBC: the SQL that runs depends on the mapping and the methods I call.
- A LAZY collection is a proxy: the query goes out on first use, like size() or iteration, not on getItems().
- Touching each parent's lazy collection in a loop makes 1 + N queries; on a lazy @ManyToOne, N is the number of distinct parents.
- The cost is queries × RTT: I look at the SQL in development and count the queries in a test.

## ideia.md

```md
# One trip to the database per order
- **Spring Data** generates the query from the method name, in **JPQL** (Jakarta Persistence Query Language).
- **JPA** (Jakarta Persistence API) is the **ORM** (Object-Relational Mapping) standard. **Hibernate** implements it and translates JPQL into **SQL** (Structured Query Language).
- In the end, it is all **JDBC** (Java Database Connectivity): pool connection, PreparedStatement, ResultSet.
- A collection (`@OneToMany`) is **LAZY** by default, a proxy: the SELECT goes out when the collection is first used (size, iteration).
- `getItems()` in a loop: 1 query for the list + **N**, one per order.
- Lazy `@ManyToOne`: N is the number of **distinct customers**. The context doesn't fetch the same id twice.
```

```notes
4 = "In dev, `spring.jpa.show-sql=true`. In a test, count the queries (Hibernate statistics)."
6 = "It's like going to the market 30 times for 30 items, instead of taking the cart."
```

```panel
kind = "bars"
title = "Queries with lazy"
caption = "With an RTT (Round-Trip Time) of 1 ms, 1001 queries are 1 s of network alone."
unit = "queries"
items = [
  { label = "N = 10", value = 11.0, color = "ok" },
  { label = "N = 100", value = 101.0, color = "num" },
  { label = "N = 1000", value = 1001.0, color = "erro" },
]
```

## QueryCounter.java

```java
import java.util.*;

public class QueryCounter {
    static int sql = 0; // query counter
    static final List<String> ITEMS =
        List.of("Book", "Mug", "T-shirt");

    static List<Integer> orders() { // 50 orders
        sql++;
        var ids = new ArrayList<Integer>();
        for (int i = 1; i <= 50; i++) ids.add(i);
        return ids;
    }
    static List<String> items(int order) {
        sql++;
        return ITEMS;
    }
    static String customer(int id) {
        sql++;
        return "customer " + id;
    }
    // select o ... join fetch o.items: 150 rows
    static int joinFetch() { sql++; return 50 * 3; }

    public static void main(String[] args) {
        int total = 0;
        for (int o : orders()) // o.getItems() in the loop
            total += items(o).size();
        System.out.println("lazy, items: " + total
            + " items in " + sql + " queries");

        sql = 0; // o.getCustomer(): 5 customers
        var context = new HashMap<Integer, String>();
        for (int o : orders())
            context.computeIfAbsent(o % 5,
                QueryCounter::customer);
        System.out.println("lazy, customer: " + sql
            + " queries (1 + 5 distinct)");

        sql = 0;
        total = joinFetch();
        System.out.println("join fetch: " + total
            + " items in " + sql + " query");
    }
}
```

```output
lazy, items: 150 items in 51 queries
lazy, customer: 6 queries (1 + 5 distinct)
join fetch: 150 items in 1 query
```

```notes
23 = "150 rows in one query: fewer trips, more rows."
35 = "It's the persistence context: a map by id, which is why it's 5 and not 50."
```

## armadilha.java

{{quiz:c1-trap-1}}

# One trip to the database per order {track=python}

- SQLAlchemy builds the SQL from select() and the mapping, and a driver sends it: the queries that run depend on how I declared and used the relationships.
- A relationship is lazy by default (lazy="select"): the query goes out the first time I access the attribute, such as order.items.
- Accessing each parent's relationship in a loop makes 1 + N queries; on a many-to-one, N is the number of distinct parents.
- The cost is queries × RTT: I look at the SQL in development and count the queries in a test.

## ideia.md

```md
# One trip to the database per order
- **SQLAlchemy** is the **ORM** (Object-Relational Mapping): classes are mapped to tables, `select()` becomes **SQL** (Structured Query Language).
- Below it there is a **DB-API** (Python Database API) driver, such as pg8000 or psycopg, over a connection from the **pool**.
- `relationship()` is **lazy** by default: the SELECT goes out on the first access to the attribute.
- `order.items` in a loop: 1 query for the list + **N**, one per order.
- Many-to-one, `order.customer`: N is the number of **distinct customers**. The Session finds the ones it already has by primary key.
```

```notes
4 = "In dev, `create_engine(..., echo=True)` prints the SQL. In a test, count with the `before_cursor_execute` event."
6 = "It's like going to the market 30 times for 30 items, instead of taking the cart."
```

```panel
kind = "bars"
title = "Queries with lazy"
caption = "With an RTT (Round-Trip Time) of 1 ms, 1001 queries are 1 s of network alone."
unit = "queries"
items = [
  { label = "N = 10", value = 11.0, color = "ok" },
  { label = "N = 100", value = 101.0, color = "num" },
  { label = "N = 1000", value = 1001.0, color = "erro" },
]
```

## query_counter.py

```python
import os

from sqlalchemy import (
    ForeignKey, create_engine, event, select)
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session,
    joinedload, mapped_column, relationship)

class Base(DeclarativeBase):
    pass

class Customer(Base):
    __tablename__ = "customer"
    id: Mapped[int] = mapped_column(primary_key=True)

class Order(Base):
    __tablename__ = "orders"
    id: Mapped[int] = mapped_column(primary_key=True)
    customer_id: Mapped[int] = mapped_column(
        ForeignKey("customer.id"))
    customer: Mapped[Customer] = relationship()
    items: Mapped[list["Item"]] = relationship()

class Item(Base):
    __tablename__ = "item"
    id: Mapped[int] = mapped_column(primary_key=True)
    order_id: Mapped[int] = mapped_column(
        ForeignKey("orders.id"))

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add_all(
        Customer(id=c) for c in range(1, 6))
    session.add_all(
        Order(id=n, customer_id=n % 5 + 1,
              items=[Item(), Item(), Item()])
        for n in range(1, 51))

sql = []  # every statement sent to the database

@event.listens_for(engine, "before_cursor_execute")
def count(conn, cursor, statement, *args):
    sql.append(statement)

with Session(engine) as session:
    orders = session.scalars(select(Order)).all()
    total = sum(len(o.items) for o in orders)
    print(f"lazy, items: {total} items "
          f"in {len(sql)} queries")

sql.clear()
with Session(engine) as session:
    orders = session.scalars(select(Order)).all()
    buyers = {o.customer.id for o in orders}
    print(f"lazy, customer: {len(sql)} queries "
          f"(1 + {len(buyers)} distinct)")

sql.clear()
with Session(engine) as session:
    orders = session.scalars(
        select(Order).options(joinedload(Order.items))
    ).unique().all()
    total = sum(len(o.items) for o in orders)
    print(f"joinedload: {total} items "
          f"in {len(sql)} query")
```

```output
lazy, items: 150 items in 51 queries
lazy, customer: 6 queries (1 + 5 distinct)
joinedload: 150 items in 1 query
```

```notes
42 = "An engine event: it runs before every statement, lazy loads included."
55 = "Five customers only: the Session's identity map answers the repeats, which is why it's 6 and not 51."
62 = "One query with a JOIN: 150 rows, fewer trips."
```

## armadilha.py

{{quiz:c1-trap-2}}

# Fetch together, without paying another bill

- Everything LAZY in the mapping, and each use case says what to fetch: EAGER can't be turned off per query.
- JOIN FETCH and @EntityGraph bring everything in one query and multiply rows; batch makes 1 + N/batch; a DTO brings only the screen's columns.
- JOIN FETCH of a collection with Pageable paginates in memory: I paginate the ids and then fetch those parents with their children.
- Reports, analytical SQL and bulk work fit JdbcClient with a DTO better; JPA shines at transactional writes of aggregates.

## ideia.md

```md
# Three ways to fetch together
- **JOIN FETCH**: parent and children in one query, but each item becomes a row.
- **@EntityGraph**`(attributePaths = "items")`: the same, as a LEFT JOIN, even on a derived method.
- **Batch fetching**: lazy stays, but each touch loads a batch (`hibernate.default_batch_fetch_size=50`).
- **DTO** (Data Transfer Object): only the screen's columns, with `select new ...OrderSummary(o.id, c.name, size(o.items))`.
- Hibernate team's rule: **everything LAZY**, and each use case says what to fetch.
- SQL that doesn't become an entity (window functions, bulk UPDATE): `JdbcClient` or jOOQ.
```

```notes
2 = "Hibernate 6 returns each order once. Two Lists in the same fetch give MultipleBagFetchException."
6 = "EAGER can't be turned off in a query; fetching together can."
```

```panel
kind = "table"
title = "1000 orders, 3 items each"
header = ["Strategy", "Queries", "Rows", "When to use"]
rows = [
  ["lazy", "1001", "4000", "nobody looks at the items"],
  ["JOIN FETCH", "1", "3000", "the screen uses the items"],
  ["batch of 50", "21", "4000", "pagination, several collections"],
  ["DTO", "1", "1000", "read for a screen or report"],
]
```

## Batches.java

```java
public class Batches {
    static int sql;

    // o.getItems().size() on each order of the page
    static int queries(int n, int batch) {
        sql = 1; // select of the orders
        var loaded = new boolean[n];
        for (int i = 0; i < n; i++) {
            if (loaded[i]) continue;
            sql++; // items of the batch, all at once
            int end = Math.min(i + batch, n);
            for (int j = i; j < end; j++)
                loaded[j] = true;
        }
        return sql;
    }

    // join fetch: orders and items in the same select
    static final int JOIN_FETCH = 1;

    public static void main(String[] a) {
        for (int n : new int[] {10, 100, 1000})
            System.out.printf(
                "N = %4d  lazy: %4d | join fetch: %d"
                + " | batch of 50: %d%n",
                n, queries(n, 1), JOIN_FETCH,
                queries(n, 50));
    }
}
```

```output
N =   10  lazy:   11 | join fetch: 1 | batch of 50: 2
N =  100  lazy:  101 | join fetch: 1 | batch of 50: 3
N = 1000  lazy: 1001 | join fetch: 1 | batch of 50: 21
```

```notes
10 = "On PostgreSQL, Hibernate generates `where order_id = any (?)`."
13 = "Touching one list also loads those of the next orders."
```

## incidente-pagina.log

{{quiz:c2-incident-1}}

# Fetch together, without paying another bill {track=python}

- Relationships stay lazy in the model, and each query says what to load with options(): selectinload, joinedload or raiseload.
- selectinload adds one query per relationship, by the parents' keys, 500 at a time; joinedload uses a single JOIN and multiplies rows, so a collection needs unique().
- With limit(), joinedload wraps the page in a subquery; a join of mine with contains_eager limits rows, not parents. When in doubt, I page the parents and load the children after.
- Reports and bulk work fit a select of columns, or Core, better than entities; the ORM shines at transactional writes.

## ideia.md

```md
# Ways to fetch together
- **selectinload**: after the parents, one `SELECT ... WHERE order_id IN (...)`; 500 parents per query.
- **joinedload**: parent and children in one query, one row per child.
- Two collections with joinedload give **children × children** rows per parent.
- **contains_eager**: fills the collection from a `join()` I wrote, with whatever rows that join returns.
- **raiseload**: the access raises instead of querying.
- Screens and reports: `select(Order.id, Customer.name)` brings rows, not entities.
```

```notes
2 = "Nested relationships chain the loaders: `selectinload(A.bs).selectinload(B.cs)`."
5 = "Filtering the join also filters the collection that gets filled."
```

```panel
kind = "table"
title = "1000 orders, 3 items each"
header = ["Strategy", "Queries", "Rows", "When to use"]
rows = [
  ["lazy", "1001", "4000", "nobody looks at the items"],
  ["joinedload", "1", "3000", "many-to-one, small collection"],
  ["selectinload", "3", "4000", "collections, several of them"],
  ["columns only", "1", "as asked", "read for a screen or report"],
]
```

## loading.py

```python
import os

from sqlalchemy import (
    ForeignKey, create_engine, event, select)
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, joinedload,
    mapped_column, relationship, selectinload)

class Base(DeclarativeBase):
    pass

class Order(Base):
    __tablename__ = "orders"
    id: Mapped[int] = mapped_column(primary_key=True)
    items: Mapped[list["Item"]] = relationship()

class Item(Base):
    __tablename__ = "item"
    id: Mapped[int] = mapped_column(primary_key=True)
    order_id: Mapped[int] = mapped_column(
        ForeignKey("orders.id"), index=True)

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add_all(
        Order(id=n, items=[Item(), Item(), Item()])
        for n in range(1, 1001))

stats = {"queries": 0, "rows": 0}

@event.listens_for(engine, "after_cursor_execute")
def count(conn, cursor, *args):
    stats["queries"] += 1
    stats["rows"] += cursor.rowcount

strategies = {
    "lazy": [],
    "selectinload": [selectinload(Order.items)],
    "joinedload": [joinedload(Order.items)],
}
for name, options in strategies.items():
    stats.update(queries=0, rows=0)
    with Session(engine) as session:
        query = select(Order).options(*options)
        orders = session.scalars(query).unique().all()
        for order in orders:
            len(order.items)
    print(f"{name:12} queries={stats['queries']:<4} "
          f"rows={stats['rows']}")
```

```output
lazy         queries=1001 rows=4000
selectinload queries=3    rows=4000
joinedload   queries=1    rows=3000
```

```notes
32 = "rowcount of a SELECT: the rows that came back."
46 = "With joinedload on a collection, unique() is required: one row per item."
```

## incidente-pagina.log

{{quiz:c2-incident-2}}

# The context remembers everything

- In the transaction, the persistence context is an id → entity map: the same id returns the same object, with no second SELECT.
- Hibernate keeps a snapshot on load; at flush, before commit, it compares and UPDATEs only what changed. save() on a managed entity is redundant.
- Outside the transaction the entity is detached: changing it generates no SQL, and save() on it becomes a merge, with a SELECT and then an UPDATE.
- Any set on a managed entity becomes an UPDATE at commit, even if I only wanted to format the response.

## ideia.md

```md
# The context remembers everything
- **Identity map**: inside the transaction, one id, one instance.
- **Snapshot**: on load, Hibernate keeps the state of each entity.
- **Flush**: before COMMIT, and before a query that depends on what changed.
- **Dirty checking**: at flush, it compares with the snapshot and UPDATEs only the changed ones.
- States: **transient** (new), **managed** (in the context), **detached** (context closed). There is also removed.
```

```notes
3 = "Changing to the same value generates no UPDATE (checked on Hibernate 6.6)."
5 = "By default the UPDATE writes all columns; @DynamicUpdate writes only the changed ones."
```

```panel
kind = "flow"
title = "The life of an entity"
steps = [
  "new",
  "persist or findById",
  "flush + COMMIT",
  "context closes",
  "save()",
]
```

## PersistenceContext.java

```java
import java.util.*;

public class PersistenceContext {
    static class Customer {
        final long id;
        String name;
        Customer(long id, String name) {
            this.id = id;
            this.name = name;
        }
    }
    static Map<Long, String> table =
        new TreeMap<>(Map.of(1L, "Ana", 2L, "Bia"));
    static void sql(String s) {
        System.out.println("  SQL: " + s);
    }

    static class EntityManager {
        Map<Long, Customer> managed = new HashMap<>();
        Map<Long, String> snapshots = new HashMap<>();

        Customer find(long id) {
            var c = managed.get(id);
            if (c != null) return c;
            sql("select ... where id = " + id);
            c = new Customer(id, table.get(id));
            managed.put(id, c);
            snapshots.put(id, c.name);
            return c;
        }
        Customer merge(Customer detached) {
            var c = find(detached.id);
            c.name = detached.name;
            return c;
        }
        void flush() {
            for (var c : managed.values())
                if (!c.name.equals(snapshots.get(c.id))) {
                    sql("update ... set name = '"
                        + c.name + "'");
                    table.put(c.id, c.name);
                    snapshots.put(c.id, c.name);
                }
        }
        void close() {
            managed.clear();
            snapshots.clear();
        }
    }

    public static void main(String[] args) {
        System.out.println("1) find(1) twice:");
        var em = new EntityManager();
        var a = em.find(1);
        System.out.println("  same instance? "
            + (a == em.find(1)));
        System.out.println("2) setName, without save():");
        a.name = "Ana Souza";
        em.flush();
        System.out.println("3) commit with no change:");
        em.flush();
        System.out.println("  (no UPDATE)");
        System.out.println("4) after the commit:");
        em.close(); // a becomes detached
        a.name = "Ana S.";
        System.out.println("  database: " + table.get(1L));
        System.out.println("5) save() of the detached:");
        var em2 = new EntityManager();
        var b = em2.merge(a);
        System.out.println("  other instance? "
            + (b != a));
        em2.flush();
    }
}
```

```output
1) find(1) twice:
  SQL: select ... where id = 1
  same instance? true
2) setName, without save():
  SQL: update ... set name = 'Ana Souza'
3) commit with no change:
  (no UPDATE)
4) after the commit:
  database: Ana Souza
5) save() of the detached:
  SQL: select ... where id = 1
  other instance? true
  SQL: update ... set name = 'Ana S.'
```

```notes
24 = "Identity map: already in the context, no SQL."
38 = "Dirty checking: compares with the snapshot taken on load."
```

## armadilha.java

{{quiz:c3-trap-1}}

# The Session remembers everything {track=python}

- The Session keeps an identity map: one primary key, one object; get() of an object it already has emits no SQL.
- It tracks what I changed and, at flush, UPDATEs only those columns. Flush happens at commit and, with autoflush, before a query; there is no save().
- commit() expires the objects: the next access reloads them. Outside the Session they are detached, and merge() brings one back.
- Any change to a loaded object becomes SQL at commit, even if I only wanted to format the response.

## ideia.md

```md
# The Session remembers everything
- **Identity map**: inside the Session, one primary key, one instance.
- **Unit of work**: changes are recorded and written at **flush**, in order.
- **Autoflush**: before a query, pending changes are sent.
- **Commit** expires the loaded attributes: reading one reloads it in a new transaction.
- States: **transient**, **pending**, **persistent**, **detached**. There is also deleted.
```

```notes
2 = "get() looks in the map first; the key is the class and the primary key."
5 = "`expire_on_commit=False` turns expiry off."
```

```panel
kind = "flow"
title = "The life of an object"
steps = [
  "transient",
  "add()",
  "flush + commit",
  "Session closes",
  "merge()",
]
```

## persistence_context.py

```python
import os

from sqlalchemy import create_engine, event, select
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, mapped_column)

class Base(DeclarativeBase):
    pass

class Customer(Base):
    __tablename__ = "customer"
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
    city: Mapped[str]

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session, session.begin():
    session.add(Customer(id=1, name="Ana", city="Faro"))

@event.listens_for(engine, "before_cursor_execute")
def show(conn, cursor, statement, *args):
    words = statement.split()
    end = words.index("WHERE")
    if words[0] == "SELECT":
        print("  SQL: SELECT ...", *words[end:end + 2])
    else:
        print("  SQL:", *words[:end])

with Session(engine) as session:
    print("1) get(1) twice:")
    a = session.get(Customer, 1)
    print("  same instance?", a is session.get(Customer, 1))
    print("2) new name, then a query:")
    a.name = "Ana Souza"
    session.scalars(select(Customer).where(
        Customer.city == "Faro")).all()
    print("3) commit:")
    session.commit()
    print("4) read the name after the commit:")
    print(" ", a.name)

print("5) closed session:")
a.name = "Ana S."  # a is detached
print("  no SQL")
print("6) merge() in a new session:")
with Session(engine) as session, session.begin():
    b = session.merge(a)
    print("  other instance?", b is not a)
```

```output
1) get(1) twice:
  SQL: SELECT ... WHERE customer.id
  same instance? True
2) new name, then a query:
  SQL: UPDATE customer SET name=%s::VARCHAR
  SQL: SELECT ... WHERE customer.city
3) commit:
4) read the name after the commit:
  SQL: SELECT ... WHERE customer.id
  Ana Souza
5) closed session:
  no SQL
6) merge() in a new session:
  SQL: SELECT ... WHERE customer.id
  other instance? True
  SQL: UPDATE customer SET name=%s::VARCHAR
```

```notes
33 = "Identity map: already there, no SQL."
35 = "Nothing is sent here; the query below flushes first."
48 = "merge() loads the row, copies the state and returns another object."
```

## armadilha.py

{{quiz:c3-trap-2}}

# When the context closes

- LazyInitializationException: a lazy association touched with the context closed, usually in the controller or JSON.
- The fix is to load in the transaction what the use case uses: fetch join, @EntityGraph or DTO. EAGER and open-in-view only hide it.
- Open-in-view, on by default in Spring Boot, holds the connection until the request ends. I turn it off.
- JPA defaults: to-many LAZY, to-one EAGER. I mark @ManyToOne and @OneToOne as LAZY.

## ideia.md

```md
# When the context closes
- **LazyInitializationException**: a proxy touched without a context ("no Session").
- Spring Boot turns **open-in-view** on: the context stays open until the response goes out.
- The price: a hidden SELECT while generating the **JSON** (JavaScript Object Notation) and a connection held all request.
- I turn it off: `spring.jpa.open-in-view=false`. The hidden lazy becomes an exception in the tests.
- Fix: load **in the transaction** what the use case uses: fetch join, `@EntityGraph` or DTO.
```

```notes
3 = "At startup comes the WARN \"spring.jpa.open-in-view is enabled by default\"."
```

```panel
kind = "table"
title = "JPA fetch defaults"
caption = "In JPQL, an EAGER @ManyToOne can still become an extra query per row."
header = ["Annotation", "Default", "What I do"]
rows = [
  ["`@OneToMany`, `@ManyToMany`", "LAZY", "I leave it LAZY"],
  ["`@ManyToOne`, `@OneToOne`", "EAGER", "I mark it LAZY"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-1}}

## incidente-pool.log

{{quiz:c4-incident-2}}

# When the Session closes {track=python}

- DetachedInstanceError: a lazy or expired attribute accessed after the Session closed, often in the response.
- Fix: load inside the Session what the use case uses, with a loader option or a column select, and return plain data.
- A Session holds its connection from the first query until commit, rollback or close. I don't keep a transaction open across a slow call.
- Many-to-one is lazy="select" too. expire_on_commit=False keeps, after the commit, what was already loaded.

## ideia.md

```md
# When the Session closes
- **DetachedInstanceError**: "is not bound to a Session".
- A **Session per request**, opened by a dependency: the connection stays checked out from the first query.
- The price of a long request: the pool (5 + 10 overflow by default) runs out while everyone waits.
- `lazy="raise"` or `raiseload("*")` turn a hidden query into an error in the tests.
- Fix: load **inside the block** what the response uses and convert it to a dict or a schema.
```

```notes
4 = "Default pool: `pool_size=5`, `max_overflow=10`, `pool_timeout=30`."
```

```panel
kind = "table"
title = "Loading strategies declared on the relationship"
header = ["lazy=", "On access", "Use"]
rows = [
  ['`"select"` (default)', "runs a query", "per-query options override it"],
  ['`"selectin"`, `"joined"`', "already loaded", "always needed"],
  ['`"raise"`', "raises", "finding hidden queries"],
]
```

## incidente-lazy.log

{{quiz:c4-incident-3}}

## incidente-pool.log

{{quiz:c4-incident-4}}

# Going deeper: the context is a cache

- A bulk update in JPQL goes around the context: @Modifying(clearAutomatically = true), and flushAutomatically if there is a pending change.
- readOnly = true with Hibernate sets flush to MANUAL and keeps no snapshots: no dirty checking, less memory and CPU.
- Exporting millions of entities fills the context: Stream with fetch size and clear() in batches, StatelessSession, or a DTO with JdbcClient.
- In an entity: equals by id with a null check, a hashCode that doesn't depend on the id, instanceof and the getter, because the proxy is a subclass.

## incidente-bulk.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# The context grows and doesn't see what goes around it
- `@Transactional(readOnly = true)` with Hibernate: **MANUAL** flush, read-only session, no snapshots, no dirty checking.
- It saves memory and CPU (Central Processing Unit), and calls `Connection.setReadOnly(true)`, a hint to the driver.
- Every loaded entity stays in the context until the end of the transaction: exporting millions ends in OOM (Out Of Memory), the `OutOfMemoryError`.
- Ways out: Stream with fetch size and `entityManager.clear()` every few thousand; `StatelessSession`, which has no context; or a DTO with JdbcClient, which I prefer for exporting.
```

```notes
5 = "On PostgreSQL, the fetch size only applies with autocommit off, that is, inside a transaction."
```

## IdInHash.java

```java
import java.util.*;

public class IdInHash {
    static class ById {
        Long id;
        @Override public boolean equals(Object o) {
            return o instanceof ById p
                && Objects.equals(id, p.id);
        }
        @Override public int hashCode() {
            return Objects.hash(id);
        }
    }

    static class Safe {
        Long id;
        Long getId() { return id; }
        @Override public boolean equals(Object o) {
            if (this == o) return true;
            return o instanceof Safe s
                && id != null && id.equals(s.getId());
        }
        @Override public int hashCode() {
            return getClass().hashCode();
        }
    }

    public static void main(String[] a) {
        var p = new ById();
        var set = new HashSet<ById>();
        set.add(p);  // id still null
        p.id = 42L;  // persist generated the id
        System.out.println("hash of the id: contains = "
            + set.contains(p));

        var s = new Safe();
        var set2 = new HashSet<Safe>();
        set2.add(s);
        s.id = 42L;
        System.out.println("hash of the class: contains = "
            + set2.contains(s));
    }
}
```

```output
hash of the id: contains = false
hash of the class: contains = true
```

```notes
10 = "Lombok's @Data generates equals and hashCode like this, but with all the fields, including lazy associations."
11 = "The hash changes when the id leaves null: the object stays in the old bucket."
20 = "instanceof, not getClass(): Hibernate's proxy (lazy or getReference) is a generated subclass of the entity."
21 = "Through the getter: on the proxy, the id field stays null until it initializes."
24 = "Looks odd, but it doesn't change on persist. It costs only in huge Sets of the same entity."
```

# Going deeper: the Session is a cache {track=python}

- An ORM update() through the Session also updates the loaded objects; text() SQL goes around it, and I refresh or expire afterwards.
- A select of columns returns rows that are not tracked: nothing to flush and less memory.
- Exporting millions of entities: yield_per builds them in batches instead of all at once; better still, select only the columns.
- In an entity, the default equality is identity. If I write __eq__ and __hash__, I use a business key that never changes, not the id generated at flush.

## incidente-bulk.log

{{quiz:c5-incident-2}}

## ideia.md

```md
# The Session does not see what goes around it
- `session.execute(update(Order)...)` synchronizes the objects already loaded.
- `session.execute(text("update ..."))` does not: the objects keep the old values until **expire** or **refresh**.
- The identity map holds clean objects **weakly**: the list you keep is what holds the memory.
- `.all()` builds every object before the loop; `execution_options(yield_per=1000)` goes 1000 at a time.
- To export, I select **columns** and write each row as it comes.
```

```notes
5 = "yield_per also asks the driver for a streaming cursor, where it has one."
```

## id_in_hash.py

```python
import os

from sqlalchemy import create_engine
from sqlalchemy.orm import (
    DeclarativeBase, Mapped, Session, mapped_column)

class Base(DeclarativeBase):
    pass

class ById(Base):
    __tablename__ = "by_id"
    id: Mapped[int] = mapped_column(primary_key=True)

    def __eq__(self, other):
        return (isinstance(other, ById)
                and self.id == other.id)

    def __hash__(self):
        return hash(self.id)

class ByDefault(Base):  # no __eq__, no __hash__
    __tablename__ = "by_default"
    id: Mapped[int] = mapped_column(primary_key=True)

engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)

with Session(engine) as session:
    a, b = ById(), ByDefault()
    set_a, set_b = {a}, {b}  # id is still None
    session.add_all([a, b])
    session.flush()  # the database generates the id
    print(f"hash of the id: id={a.id} "
          f"in the set? {a in set_a}")
    print(f"default hash: id={b.id} "
          f"in the set? {b in set_b}")
```

```output
hash of the id: id=1 in the set? False
default hash: id=1 in the set? True
```

```notes
18 = "The hash depends on the id, which is still None before the flush."
30 = "Each set files the object under the hash it has now."
32 = "The id is assigned here, and the object stays in the old bucket."
```
