+++
title = "Spring Data JPA in depth"
npc = "Confectioner Ernestina"
hello = [
  "Every jar here has a label, and the label says what goes inside.",
  "You write the label, the interface. Spring cooks the recipe.",
  "A label with an ingredient that doesn't exist? The pot never even goes on the stove.",
]
after = "Remember: a jar with a UUID and no Persistable opens the pantry twice."

[techniques.persistable-new]
name = "Persistable on an assigned id"
desc = "With a UUID in the constructor, implement Persistable (or @Version Long) so save() inserts without a SELECT first."

[techniques.slice-without-count]
name = "Slice instead of Page"
desc = "A \"load more\" screen uses Slice: it fetches one extra row and never runs the count."

[techniques.clear-after-modifying]
name = "clearAutomatically on @Modifying"
desc = "After a bulk UPDATE, clear the context so you do not read the stale entity from memory."
+++

# The repository is a proxy

- I write only the interface; at startup Spring Data creates one proxy per repository, and that is the bean injected.
- Each declared method has its query built once, at startup: a property that does not exist brings startup down.
- Up to two conditions, derivation; beyond that, @Query. Declared methods have no transaction: it starts in the service.

## ideia.md

```md
# The repository is a proxy
- You write only the interface. At startup, Spring Data creates one JDK (Java Development Kit) **proxy** per repository, and that is the bean injected.
- Inherited methods (`save`, `findById`) go to `SimpleJpaRepository`. Each declared method has its query built **once, at startup**: `@Query`, then a named query, then the name.
- A property that does not exist brings startup down (`PropertyReferenceException`): the typo shows up in the 1st context test.
- Derivation has a limit: up to two conditions, the name. Beyond that, `@Query` in JPQL (Jakarta Persistence Query Language).
- Inherited methods already come with `@Transactional`. **Declared ones do not**: the transaction starts in the service.
```

```notes
3 = "A named query (`@NamedQuery` on the entity) is legacy, rare in new code."
4 = "Spring Data JPA (Jakarta Persistence API) validates the names when the context starts: that is why the context test catches the error."
```

```panel
kind = "flow"
title = "From the interface to the call"
caption = "On the call: an inherited method goes to SimpleJpaRepository; a declared one runs the query built at startup."
steps = [
  "interface OrderRepository",
  "JpaRepositoryFactory",
  "proxy",
  "SimpleJpaRepository",
  "built query",
]
```

## DerivedRepository.java

```java
import java.lang.reflect.*;
import java.util.*;

public class DerivedRepository {
    static final Set<String> PROPS =
        Set.of("status", "amount", "createdAt");

    interface OrderRepo {
        String findByStatus(String s);
        String countByStatus(String s);
        String findByStatusAndAmount(String s, int v);
    }

    interface BrokenRepo {
        String findByCustomerName(String n);
    }

    static String derive(Method m) {
        var name = m.getName();
        var conds = new ArrayList<String>();
        var s = name.replaceFirst("^(find|count)By", "");
        for (var c : s.split("And")) {
            var p = Character.toLowerCase(c.charAt(0))
                + c.substring(1);
            if (!PROPS.contains(p))
                throw new IllegalStateException(
                    "No property '" + p
                    + "' found for type 'Order'");
            int i = conds.size() + 1;
            conds.add("p." + p + " = ?" + i);
        }
        var sel = "p";
        if (name.startsWith("count")) sel = "COUNT(p)";
        return "SELECT " + sel + " FROM Order p WHERE "
            + String.join(" AND ", conds);
    }

    static <T> T create(Class<T> type) {
        var jpql = new HashMap<String, String>();
        // everything is built and validated at startup
        for (var m : type.getDeclaredMethods())
            jpql.put(m.getName(), derive(m));
        return type.cast(Proxy.newProxyInstance(
            type.getClassLoader(),
            new Class<?>[] { type },
            (px, m, a) -> jpql.get(m.getName())));
    }

    public static void main(String[] args) {
        var r = create(OrderRepo.class);
        System.out.println("bean: " + r.getClass()
            .getSimpleName());
        var p = "PAID";
        System.out.println(r.findByStatus(p));
        System.out.println(r.countByStatus(p));
        System.out.println(r.findByStatusAndAmount(p, 9));
        try {
            create(BrokenRepo.class);
        } catch (IllegalStateException e) {
            System.out.println("startup failed: "
                + e.getMessage());
        }
    }
}
```

```output
bean: $Proxy0
SELECT p FROM Order p WHERE p.status = ?1
SELECT COUNT(p) FROM Order p WHERE p.status = ?1
SELECT p FROM Order p WHERE p.status = ?1 AND p.amount = ?2
startup failed: No property 'customerName' found for type 'Order'
```

```notes
41 = "The loop runs when the repository is created: every query is built and validated at startup, before the 1st call."
43 = "`Proxy.newProxyInstance`: the injected bean is a JDK proxy, not a class of yours."
```

```panel
kind = "table"
title = "The name becomes JPQL"
caption = "`And` binds before `Or`, and there are no parentheses. Up to two conditions, derive."
header = ["Method", "Becomes"]
rows = [
  ["`findTop3ByCustomerNameOrderByCreatedAtDesc`", "hidden `INNER JOIN`, limit 3"],
  ["`existsByCustomerId`", "no `JOIN`, limit 1"],
  ["`findByStatusOrAmountGreaterThanAndCreatedAtAfter`", "`status` OR (`amount` AND `date`)"],
  ["`findByCode(null)`", "`code IS NULL`"],
]
```

## incidente-codigo-null.log

{{quiz:c1-incident-1}}

# save() asks: is it new?

- save() asks one question only, isNew: Persistable, then a null @Version wrapper, then a null id.
- New becomes persist (one INSERT); everything else becomes merge, with a SELECT first.
- An id assigned by the application is never null: every save becomes SELECT + INSERT. Persistable or @Version Long fix it.

## ideia.md

```md
# save() asks one question only: is it new?
- Order of `isNew`: `Persistable` (the entity's `isNew()`), then a null `@Version` wrapper, then a null `id`.
- New: `persist`, one INSERT. Not new: `merge`, which does a **SELECT first** and then UPDATE or INSERT.
- With an assigned id (a UUID (Universally Unique Identifier) in the constructor) the id is never null: every `save` becomes SELECT + INSERT.
- Ways out: `Persistable`, or a `@Version Long` that starts null. `saveAll` is `save` in a loop: it changes nothing.
- An entity fetched in the same transaction does not even need `save`: dirty checking writes it at flush.
```

```notes
5 = "A primitive id counts 0 as new. A primitive `@Version` (`long`) does not work for `isNew`."
```

```panel
kind = "flow"
title = "What save decides"
steps = [
  "save(e)",
  "isNew?",
  "yes: persist",
  "no: merge",
]
```

## SaveNew.java

```java
import java.util.*;

public class SaveNew {
    // the question SimpleJpaRepository.save() asks
    static List<String> save(Object id,
            Boolean isNew, Set<Object> db) {
        boolean brandNew = isNew != null
            ? isNew : id == null;
        if (brandNew) return List.of("insert");
        // merge: looks up the row first
        return db.contains(id)
            ? List.of("select", "update")
            : List.of("select", "insert");
    }

    public static void main(String[] args) {
        Set<Object> db = Set.of(7L);
        UUID u = UUID.fromString(
          "00000000-0000-0000-0000-000000000042");
        System.out.println("generated id, null:  "
            + save(null, null, db));
        System.out.println("id 7, already in db: "
            + save(7L, null, db));
        System.out.println("UUID in constructor: "
            + save(u, null, db));
        System.out.println("UUID + Persistable:  "
            + save(u, true, db));
        int n = 1000;
        System.out.println(n + " UUIDs: "
            + n * save(u, null, db).size()
            + " statements; with Persistable: "
            + n * save(u, true, db).size());
    }
}
```

```output
generated id, null:  [insert]
id 7, already in db: [select, update]
UUID in constructor: [select, insert]
UUID + Persistable:  [insert]
1000 UUIDs: 2000 statements; with Persistable: 1000
```

```notes
7 = "The same question as `SimpleJpaRepository`, without the `@Version` step: `isNew` if given, otherwise a null id."
30 = "In an import of 1 million, that is 1 million SELECTs that find nothing."
```

## incidente-importacao.log

{{quiz:c2-incident-1}}

# Paginate without paying for what you don't use

- Page brings the page and the total, which costs a count, skipped only when the page is incomplete.
- Slice asks for size + 1 rows and never counts: it suits "load more".
- Window with keyset continues after the last row seen: page 500 costs the same as the 1st. A projection brings only the requested columns.

## ideia.md

```md
# Page, Slice and Window
- **Page**: the page plus the total. The total is a 2nd query, the `count`, skipped only if the page is incomplete.
- **Slice**: asks for size + 1 rows and never counts. The extra row just answers `hasNext()`.
- **Window** (`ScrollPosition.keyset()`): starts after the values of the last row seen, with the id as tiebreaker.
- In a listing, a projection (closed interface or DTO (Data Transfer Object)) brings only the requested columns and stays outside the persistence context.
```

```notes
4 = "`@EntityGraph(attributePaths = \"items\")` on the method says what comes along in that use case. N+1 is another page's topic."
5 = "Closed: only property getters, like `getStatus()`, and the SELECT brings only those columns. Open: with `@Value` and an expression, it loads the whole entity."
```

```panel
kind = "table"
title = "Which to use"
header = ["Type", "Queries", "Good for"]
rows = [
  ["Page", "page + count (skipped if incomplete)", "screen with total and page numbers"],
  ["Slice", "1, size + 1", "\"load more\""],
  ["Window keyset", "1, `WHERE` after the last one", "deep scrolling, export"],
]
```

## Pages.java

```java
import java.util.List;
import java.util.stream.IntStream;

public class Pages {
    static final int N = 57;   // PAID orders, ids 1 to 57
    static int queries;

    // select ... where id > :after order by id limit :n
    static List<Integer> read(int after, int n) {
        queries++;
        return IntStream.rangeClosed(after + 1, N)
            .limit(n).boxed().toList();
    }

    static int count() {
        queries++;
        return N;
    }

    static String page(int number, int size) {
        var p = read(number * size, size);
        boolean last = p.size() < size && !p.isEmpty();
        int total = last
            ? number * size + p.size() : count();
        return "total=" + total;
    }

    static String slice(int number, int size) {
        var p = read(number * size, size + 1);
        return "hasNext=" + (p.size() > size);
    }

    static String window(int lastSeen, int size) {
        var p = read(lastSeen, size);
        return "next starts at #" + p.get(0);
    }

    static void run(String name, String result) {
        System.out.println(name + " queries="
            + queries + ", " + result);
        queries = 0;
    }

    public static void main(String[] args) {
        run("Page 0:   ", page(0, 20));
        run("Page 2:   ", page(2, 20));
        run("Slice 0:  ", slice(0, 20));
        run("Window #20:", window(20, 20));
    }
}
```

```output
Page 0:    queries=2, total=57
Page 2:    queries=1, total=57
Slice 0:   queries=1, hasNext=true
Window #20: queries=1, next starts at #21
```

```notes
22 = "Incomplete and not empty: the total is computed, offset + size. The count does not run."
29 = "Asks for size + 1: the extra row only says whether there is a next page."
```

```panel
kind = "list"
title = "Count queries for real"
items = [
  "`logging.level.org.hibernate.SQL=debug`",
  "`hibernate.generate_statistics=true`, in tests that count queries.",
]
```

## incidente-admin.log

{{quiz:c3-incident-1}}

# Bulk statements and readOnly

- @Modifying goes straight to the database and does not update what is already loaded: clearAutomatically clears afterwards.
- A derived delete loads the entities and removes them one by one; for volume, a @Modifying delete in batches.
- readOnly = true is a hint, not a lock: manual flush and a connection marked read-only.

## ideia.md

```md
# @Modifying goes around the context
- Like a photo on the wall: the database changed, the context's snapshot did not. The next `findById` returns the stale object.
- `clearAutomatically` clears the context afterwards; `flushAutomatically` writes what is pending before.
- A declared method has no transaction: `@Modifying` without `@Transactional` in the service fails with `InvalidDataAccessApiUsageException`.
- `deleteByX` is not one DELETE: it loads the entities and calls `remove()` on each one. For volume, a `@Modifying` delete in batches (no callbacks, cascade or auditing).
- `readOnly = true` is a hint: manual flush, entities without a snapshot, a read-only JDBC (Java Database Connectivity) connection.
```

```notes
2 = "`@Modifying` goes around the `AuditingEntityListener`: `@LastModifiedDate` does not change."
3 = "`clearAutomatically` detaches everything that was managed."
```

```panel
kind = "table"
title = "What readOnly = true does"
header = ["Does", "Effect"]
rows = [
  ["`MANUAL` flush", "no dirty checking at commit"],
  ["read-only session", "no snapshot, less memory"],
  ["`Connection.setReadOnly`", "the driver may refuse writes"],
  ["**Does not**", "prevent writes; apply inside a write transaction opened before"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-limpeza.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- IDENTITY turns off insert batching; SEQUENCE with allocationSize or an assigned id with Persistable turns it on.
- Bulk load: batch_size with order_inserts and flush() + clear() every batch.
- OFFSET generates and discards the earlier rows; keyset starts right after the last one seen.

## incidente-identity.log

{{quiz:c5-incident-1}}

## IdsInBlocks.java

```java
public class IdsInBlocks {
    static final int N = 1000, BATCH = 50;

    static void load(String name, boolean idFirst,
                     boolean clear) {
        int context = 0, peak = 0, statements = 0;
        for (int i = 1; i <= N; i++) {
            context++;               // persist(e)
            peak = Math.max(peak, context);
            if (i % BATCH == 0) {     // flush() + clear()
                statements += idFirst ? 1 : BATCH;
                if (clear) context = 0;
            }
        }
        System.out.println(name + ": statements=" + statements
            + ", context=" + peak);
    }

    public static void main(String[] args) {
        load("IDENTITY, with clear", false, true);
        load("SEQUENCE/UUID, with clear", true, true);
        load("SEQUENCE/UUID, without clear", true, false);
    }
}
```

```output
IDENTITY, with clear: statements=1000, context=50
SEQUENCE/UUID, with clear: statements=20, context=50
SEQUENCE/UUID, without clear: statements=20, context=1000
```

```notes
10 = "Every batch: `flush()` sends what was waiting and `clear()` empties the context. Without the `clear`, it reaches 1,000 entities."
11 = "With the id before the INSERT, a batch of 50 goes out as 1 statement. With IDENTITY, it is 50."
```

```panel
kind = "table"
title = "Id strategies"
caption = "Batch without JPA: JdbcClient and Spring Data JDBC."
header = ["Strategy", "When the id exists", "Insert batching"]
rows = [
  ["IDENTITY", "after the INSERT", "off"],
  ["SEQUENCE", "before, in blocks (`allocationSize`)", "on"],
  ["assigned", "before (UUID)", "on"],
]
```

```panel
kind = "text"
title = "merge of a row that vanished"
lines = [
  "A generated id or a filled `@Version` wrapper tells Hibernate the entity already existed.",
  "Since 6.6, if the merge's SELECT does not find the row, it throws `OptimisticLockException` (in Spring, `ObjectOptimisticLockingFailureException`). Before, it silently inserted it again.",
]
```

## keyset.md

```md
# Why OFFSET grows, and keyset does not
- `OFFSET` generates and discards all earlier rows, even with an index. Page 500 costs 500 pages.
- Keyset becomes an expanded `WHERE`, with the id as tiebreaker, and needs an index on `(status, created_at, id)`.
- With open-in-view on, `readOnly` only sets the flush to `MANUAL`: the `EntityManager` already existed, and the entities keep a snapshot.
```

```notes
4 = "The detail comes from `HibernateJpaDialect`: it only marks the session read-only when the transaction created the `EntityManager`."
```

```panel
kind = "text"
title = "The 2nd window"
lines = [
  "`where status = ? and (created_at < ? or (created_at = ? and id < ?))`",
  "`order by created_at desc, id desc limit 21`",
  "Index: `(status, created_at DESC, id DESC)`.",
]
```
