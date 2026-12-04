+++
title = "Spring Data Redis and MongoDB"
npc = "Ice-Cream Maker Dulce"
hello = [
  "Hot, huh? Good ice cream melts at the right time.",
  "Cache is the same: no deadline, and one day you serve something gone sour.",
]
after = "And the lock freezer only opens with your own token. Deal?"

[techniques.lock-token]
name = "Release the lock with a token"
desc = "Only delete the Redis lock if its value is still your token, in an atomic Lua script."

[techniques.typed-json-prefix]
name = "Typed JSON and a v2 prefix"
desc = "Swap Java serialization for typed JSON per cache, and change the prefix when the class changes."

[techniques.explicit-index]
name = "Create the real index"
desc = "@Indexed is only metadata: create the Mongo index at startup or in a migration, and check it with getIndexes()."
+++

# @Cacheable only says what

- @Cacheable puts a proxy in front of the method: it builds the key, asks the CacheManager for the cache and only calls the method on a miss.
- Where to store and for how long belongs to the CacheManager: there is no TTL on the annotation, and in Boot with Redis the default is to never expire.
- Every parameter that changes the result goes into the key; condition decides before, unless decides after.

## ideia.md

```md
# The annotation says what
- The **proxy**, wired by `@EnableCaching`, builds the key, asks the `CacheManager` for the cache by name and only calls the method on a miss.
- Where to store and for how long belongs to the **CacheManager**. There is no TTL (Time To Live) on `@Cacheable`.
- Default key: the parameter, if there is only one; several become a `SimpleKey`. In Redis it is `prices::42`.
- Your own key in **SpEL** (Spring Expression Language): `key = "#zip + ':' + #weight"`. A parameter that changes the result but stays out of the key makes the cache return someone else's response.
- `condition` decides before and can skip the cache. `unless` decides after, looking at `#result`, and only prevents the write.
- Boot defaults with Redis: no TTL, null stored, Java serialization.
```

```notes
2 = "Calling `this.price()` from inside the same class does not go through the proxy: that call gets no cache."
```

```panel
kind = "flow"
title = "What the proxy does"
steps = [
  "call",
  "proxy",
  "CacheManager.getCache(\"prices\")",
  "hit: return | miss: method + put",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## CacheExpiry.java

```java
import java.util.*;

public class CacheExpiry {
    record Entry(String value, long expires) {}
    static Map<String, Entry> redis = new HashMap<>();
    static long now = 0;            // seconds
    static String db = "19.90";

    // what the @Cacheable proxy does around it
    static String price(int id, long ttl) {
        String key = "prices::" + id;
        Entry e = redis.get(key);
        if (e != null && e.expires() > now)
            return e.value();                // hit
        String v = db;                       // SELECT
        redis.put(key, new Entry(v,
            ttl == 0 ? Long.MAX_VALUE : now + ttl));
        return v;
    }

    static void scenario(String name, long ttl,
                         long late) {
        redis.clear(); now = 0; db = "19.90";
        price(42, ttl);
        db = "22.90";        // UPDATE, no @CacheEvict
        now = 9;
        String early = price(42, ttl);
        now = late;
        System.out.println(name + " t=9 " + early
            + " | t=" + late + " " + price(42, ttl));
    }

    public static void main(String[] args) {
        scenario("with TTL:", 10, 12);
        scenario("no TTL:", 0, 600);
    }
}
```

```output
with TTL: t=9 19.90 | t=12 22.90
no TTL: t=9 19.90 | t=600 19.90
```

```notes
13 = "Hit: the entry is still valid, and the method does not even run."
17 = "TTL 0 becomes \"never expires\", the Boot default with Redis."
```

```panel
kind = "list"
title = "Boot's application.yaml"
items = [
  "`spring.cache.type: redis`",
  "`spring.cache.redis.time-to-live: 10m` applies to every cache (without it, nothing expires)",
  "TTL for a single cache: `RedisCacheConfiguration.defaultCacheConfig().entryTtl(...)`, handed to the `RedisCacheManager`",
  "`spring.cache.redis.cache-null-values: true` (the default)",
  "`spring.cache.redis.enable-statistics: true` turns on the `cache.gets` metric",
]
```

# The bytes the deploy cannot read

- The cache's default serializer in Redis is Java's: unreadable bytes, tied to the class. Change the class, and the new pod cannot read what the old one wrote.
- Without a TTL the broken key never expires: I use typed JSON per cache, a TTL on every cache and a versioned prefix.
- Without spring.data.redis.timeout, Lettuce waits 60 s per command; with a timeout and an error handler, a cache outage is just a busier database.

## Serialization.java

```java
import java.io.*;
import java.nio.ByteBuffer;
import static java.nio.charset.StandardCharsets.*;

public class Serialization {
    // no serialVersionUID: the JVM computes one
    static class Product implements Serializable {
        String sku = "CAF-500";
    }

    public static void main(String[] args)
            throws Exception {
        var bos = new ByteArrayOutputStream();
        try (var o = new ObjectOutputStream(bos)) {
            o.writeObject(new Product());
        }
        byte[] b = bos.toByteArray();
        System.out.printf("%d bytes, starting with"
            + " %02x %02x%n", b.length, b[0], b[1]);

        // simulates the previous version: different UID
        String name = Product.class.getName();
        int pos = new String(b, ISO_8859_1).indexOf(name)
            + name.length();
        var buf = ByteBuffer.wrap(b, pos, 8);
        buf.putLong(pos, buf.getLong() + 1);

        try (var i = new ObjectInputStream(
                new ByteArrayInputStream(b))) {
            i.readObject();
        } catch (InvalidClassException e) {
            System.out.println("GET: " + e.getClass()
                .getSimpleName() + ": local class "
                + "incompatible");
        }
    }
}
```

```output
79 bytes, starting with ac ed
GET: InvalidClassException: local class incompatible
```

```notes
7 = "Without a fixed serialVersionUID, Java computes the version number from the class structure: new field, new number."
26 = "Swaps the 8 bytes of the stored serialVersionUID: simulates the previous version of the class."
```

## ideia.md

```md
# A box with a label
- **JDK** (Java Development Kit): bytes `ac ed`, unreadable in `redis-cli` and tied to the class. It is the Boot default.
- **Typed JSON** per cache: readable, no class name inside. It tolerates a new field if the mapper ignores unknown properties.
- **Generic JSON** writes `@class` and ties the value to the class name again.
- Incompatible change: a new prefix, such as `v2:`. The old keys are orphaned and the TTL cleans them up.
- `LoggingCacheErrorHandler`: a read error becomes a miss, not a 500.
- `spring.data.redis.timeout`: without it, Lettuce waits 60 s per command and a slow Redis holds every thread.
```

```panel
kind = "table"
title = "The serializers"
caption = "In Boot 3 the names are `Jackson2JsonRedisSerializer` and `GenericJackson2JsonRedisSerializer`."
header = ["Serializer", "Readable in redis-cli?", "Tied to the class?"]
rows = [
  ["`JdkSerializationRedisSerializer`", "no", "yes"],
  ["`JacksonJsonRedisSerializer<T>`", "yes", "no"],
  ["`GenericJacksonJsonRedisSerializer`", "yes", "yes: writes `@class`"],
]
```

## incidente-deploy.log

{{quiz:c2-incident-1}}

# Who coordinates the instances

- sync = true is a hint: the provider is the one that synchronizes, and Boot's default RedisCacheManager synchronizes nothing.
- Caffeine gives one load per key in each JVM; the locking writer gives one in the cluster, but locks the whole cache.
- A lock in Redis carries a token and is released by a Lua script, but it only saves work: correctness comes from the database.

## ideia.md

```md
# The path of sync = true
- Without sync: `get`, method and `put`, three steps. With sync: a single call, `Cache.get(key, loader)`.
- **Default Redis**: the `RedisCache` delegates to the `RedisCacheWriter`, which has no lock. It is GET, load, SET.
- **Locking writer**: one load in the cluster, but the lock covers the whole cache (`prices~lock`).
- **Caffeine**: one load per key inside each JVM (Java Virtual Machine).
```

```notes
3 = "Up to 3.3 there was a local ReentrantLock per cache. The upgrade changed the behavior without changing a line."
```

```panel
kind = "bars"
title = "SELECTs for 6 threads in 2 pods"
caption = "With the lock, even a read of another key waited."
unit = "SELECTs"
items = [
  { label = "no sync", value = 6.0, color = "erro" },
  { label = "sync + default Redis", value = 6.0, color = "erro" },
  { label = "locking writer", value = 1.0, color = "ok" },
  { label = "Caffeine", value = 2.0, color = "tipo" },
]
```

## Stampede.java

```java
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;

public class Stampede {
    enum Mode {
        NO_SYNC, SYNC_REDIS, REDIS_LOCK, CAFFEINE
    }

    static AtomicInteger selects = new AtomicInteger();

    static void pause(long ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) { }
    }

    static String select() {
        selects.incrementAndGet();
        pause(200);
        return "19.90";
    }

    static class Jvm {
        Map<String, String> redis;
        Mode mode;
        Map<String, CompletableFuture<String>> loading =
            new ConcurrentHashMap<>();

        Jvm(Map<String, String> r, Mode m) {
            redis = r; mode = m;
        }

        String get(String key) {
            if (mode == Mode.REDIS_LOCK)
                awaitLock();
            String v = redis.get(key);
            if (v != null) return v;
            return switch (mode) {
                case NO_SYNC, SYNC_REDIS ->
                    load(key);
                case REDIS_LOCK -> withLock(key);
                case CAFFEINE -> perKey(key);
            };
        }

        String load(String key) {
            String v = select();
            redis.put(key, v);
            return v;
        }

        void awaitLock() {
            while (redis.containsKey("prices~lock"))
                pause(50);
        }

        String withLock(String key) {
            while (redis.putIfAbsent("prices~lock", "x")
                    != null)
                awaitLock();
            try {
                String v = redis.get(key);
                return v != null ? v : load(key);
            } finally {
                redis.remove("prices~lock");
            }
        }

        String perKey(String key) {
            var mine = new CompletableFuture<String>();
            var other = loading.putIfAbsent(key, mine);
            if (other != null) return other.join();
            String v = load(key);
            mine.complete(v);
            loading.remove(key);
            return v;
        }
    }

    static void run(Mode mode)
            throws Exception {
        selects.set(0);
        var a = new ConcurrentHashMap<String, String>();
        var b = mode == Mode.CAFFEINE
            ? new ConcurrentHashMap<String, String>()
            : a;
        a.put("prices::7", "8.50");
        b.put("prices::7", "8.50");
        var pods = List.of(
            new Jvm(a, mode), new Jvm(b, mode));
        var start = new CountDownLatch(1);
        var ts = new ArrayList<Thread>();
        for (var pod : pods)
            for (int k = 0; k < 3; k++)
                ts.add(Thread.ofVirtual().start(() -> {
                    waitFor(start);
                    pod.get("prices::42");
                }));
        long[] ms = {0};
        ts.add(Thread.ofVirtual().start(() -> {
            waitFor(start);
            pause(30);
            long t0 = System.nanoTime();
            pods.get(0).get("prices::7");
            ms[0] = (System.nanoTime() - t0) / 1_000_000;
        }));
        start.countDown();
        for (var t : ts) t.join();
        System.out.printf("%-11s SELECTs: %d"
            + " | other key waited: %s%n", mode,
            selects.get(), ms[0] > 100 ? "yes" : "no");
    }

    static void waitFor(CountDownLatch l) {
        try { l.await(); }
        catch (InterruptedException e) { }
    }

    public static void main(String[] args)
            throws Exception {
        for (Mode m : Mode.values()) run(m);
    }
}
```

```output
NO_SYNC     SELECTs: 6 | other key waited: no
SYNC_REDIS  SELECTs: 6 | other key waited: no
REDIS_LOCK  SELECTs: 1 | other key waited: yes
CAFFEINE    SELECTs: 2 | other key waited: no
```

```notes
52 = "Every cache operation waits for the lock, even one for another key."
58 = "The lock belongs to the cache, not to the entry."
71 = "Per key, like Caffeine: whoever arrives later waits on the same future."
```

## incidente-upgrade.log

{{quiz:c3-incident-1}}

## RedisLock.java

```java
import java.util.*;

public class RedisLock {
    record Lock(String owner, long expires) {}
    static Map<String, Lock> redis =
        new HashMap<>();
    static long now = 0;     // seconds

    // SET lock token NX PX 30000
    static boolean acquire(String token) {
        Lock t = redis.get("lock");
        if (t != null && t.expires() > now)
            return false;
        redis.put("lock",
            new Lock(token, now + 30));
        return true;
    }

    static void release(String token,
                        boolean blind) {
        Lock t = redis.get("lock");
        if (blind || t != null
                && t.owner().equals(token))
            redis.remove("lock");
    }

    public static void main(String[] args) {
        for (boolean blind : List.of(true, false)) {
            redis.clear(); now = 0;
            acquire("A");
            now = 40;     // A stalled 40 s in a GC
            acquire("B"); // A's lock expired
            release("A", blind);
            System.out.println(
                (blind ? "blind DEL:  " : "with token: ")
                + "C gets in along with B? "
                + (acquire("C") ? "yes" : "no"));
        }
    }
}
```

```output
blind DEL:  C gets in along with B? yes
with token: C gets in along with B? no
```

```notes
9 = "In Spring: `opsForValue().setIfAbsent(key, token, Duration)`."
22 = "In real Redis, GET and DEL go in a Lua script, atomic on the server."
```

```panel
kind = "list"
title = "Limits that are not about code"
items = [
  "A GC (Garbage Collector) pause longer than the lock's TTL.",
  "Asynchronous replication: a failover can lose the lock. Correctness comes from the database (UNIQUE, version) or from a fencing token.",
  "Use `StringRedisTemplate`: `RedisTemplate<Object, Object>` writes even the key as Java bytes, and `redis-cli` cannot find `order:1`.",
]
```

# MongoDB: what Spring does not do for you

- @Indexed, @CompoundIndex and unique are only metadata: automatic creation comes off, so I create the index explicitly and clean up duplicates first.
- A write that depends on the current state goes through MongoTemplate.updateFirst; reading, changing and save() replaces the whole document, unless there is @Version.
- @Transactional on Mongo needs a MongoTransactionManager and a replica set; without the bean, each save stands alone.

## ideia.md

```md
# Repository, template, index, transaction
- **CRUD** (Create, Read, Update, Delete) and simple queries: `MongoRepository`.
- A write that depends on the current state: `MongoTemplate.updateFirst` with the condition in the filter (`$push`, `$inc`). It is atomic on the document, and `getModifiedCount` tells whether the condition held.
- `save()` replaces the whole document and loses the write of whoever saved in between. With `@Version`, the stale save fails with `OptimisticLockingFailureException`.
- `@Indexed` is only metadata, and automatic creation comes off. An index is a migration: created explicitly. For a unique index, clean up the duplicates first, because MongoDB refuses.
- Multi-document transaction: `MongoTransactionManager` (Boot does not create it) and a replica set. Until then, keep in the same document what changes together.
```

```panel
kind = "table"
title = "What Spring does not do"
caption = "In tests, Testcontainers 2 starts a standalone MongoDB: use `withReplicaSet()`. With JPA alongside there are two managers: say which one each method uses."
header = ["You write", "Spring does", "Left to you"]
rows = [
  ["`@Indexed(unique = true)`", "stores metadata", "create the index"],
  ["`save(p)`", "replaces the whole document", "`@Version` or `updateFirst` with a condition"],
  ["`@Transactional`", "nothing on Mongo without the bean", "`MongoTransactionManager` + replica set"],
]
```

## incidente-duplicados.log

{{quiz:c4-incident-1}}

## IndexLabel.java

```java
import java.lang.annotation.*;
import java.util.*;

public class IndexLabel {
    @Retention(RetentionPolicy.RUNTIME)
    @interface Indexed {
        boolean unique() default false;
    }

    record Order(
        @Indexed(unique = true) String number,
        String customer) {}

    static List<Order> collection = new ArrayList<>();
    static boolean index = false;

    static boolean repeats(Order o) {
        return collection.stream()
            .anyMatch(x ->
                x.number().equals(o.number()));
    }

    static void insert(Order o) {
        if (index && repeats(o))
            throw new IllegalStateException(
                "E11000 duplicate key: " + o.number());
        collection.add(o);
    }

    // what auto-index-creation would do at startup
    static void createIndexes() {
        for (var c : Order.class
                .getRecordComponents()) {
            var i = c.getAnnotation(Indexed.class);
            if (i == null || !i.unique()) continue;
            var seen = new HashSet<String>();
            for (var o : collection)
                if (!seen.add(o.number()))
                    throw new IllegalStateException(
                        "duplicate: " + o.number());
            index = true;
        }
    }

    public static void main(String[] args) {
        insert(new Order("1001", "ana"));
        insert(new Order("1001", "rui"));
        System.out.println("no index: "
            + collection.size() + " orders 1001");
        try { createIndexes(); }
        catch (IllegalStateException e) {
            System.out.println(
                "create: " + e.getMessage());
        }
        collection.remove(1);   // removes the duplicate
        createIndexes();
        try { insert(new Order("1001", "rui")); }
        catch (IllegalStateException e) {
            System.out.println(
                "insert: " + e.getMessage());
        }
    }
}
```

```output
no index: 2 orders 1001
create: duplicate: 1001
insert: E11000 duplicate key: 1001
```

```notes
26 = "E11000 is MongoDB's duplicate key error."
34 = "This is what auto-index-creation would do at the startup of each pod: read the annotation and create the index."
```

# Deeper: what the interviewer digs into

- Without transactionAware(), the evict can run before the commit and a reader writes the old value back for a whole TTL; even with it, the cache-aside race remains.
- Unreadable value with sync: the user gets the right response, but the broken value stays and every read goes to the database until it expires. The versioned prefix is the real fix.
- An index is created as a migration, and OptimisticLockingFailureException calls for redoing the whole operation, not repeating the save.

## incidente-evict.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# When the cache fails from the inside
- With `LoggingCacheErrorHandler`, the unreadable value becomes a miss and the method runs. What remains depends on whether there is `sync`.
- The generic serializer, with a permissive validator, lets you deserialize types you did not expect.
- `auto-index-creation` turned on creates indexes at the startup of each pod, against production: a heavy build on a large collection, and a name conflict brings startup down. An index is a migration, checked with `explain()` and `getIndexes()`.
- `OptimisticLockingFailureException`: repeating the `save` does not help, the object has the old version. Read again and redo the whole operation, outside the transaction.
- `TransientTransactionError` in a multi-document transaction: retry the whole transaction. Keep it short, with `w: majority`.
```

```panel
kind = "table"
title = "Unreadable value: with and without sync"
caption = "The sync behavior is from Spring Framework 6.2 onward. The real fix is the versioned prefix, `v2:`."
header = ["Flow", "What fails", "Afterwards"]
rows = [
  ["without sync (get, method, put)", "only the get", "The error becomes a miss and the put writes over it: the cache heals itself."],
  ["with sync (get with loader)", "the whole operation", "The user gets the right response, but there is no put: the broken value stays and every read goes to the database until it expires."],
]
```
