+++
title = "ORM, JPA and the N+1 problem"
npc = "Courier Lépido"
hello = [
  "I used to be the most worn-out courier of the catacombs: one volume per trip, fifty trips per list.",
  "Now I count the trips before I climb the stairs. Come, I'll show you the counter.",
]
after = "One single trip, with JOIN FETCH, and my legs thank you."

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
