+++
title = "Testing in Spring"
npc = "Woodcutter Euclides Lareira"
hello = [
  "A hearth lit in the morning keeps the cabin warm all day.",
  "Whoever puts it out and relights it every hour burns a whole winter's firewood. Your test suite does that with Spring.",
]
after = "One key, one fire. Now off you go, the wood won't split itself."

[techniques.single-context-key]
name = "One context key"
desc = "Same mocks, with the same field name, same profile and same properties in a base class: the suite reuses the cached context instead of starting another."

[techniques.cleanup-with-sql]
name = "Clean up with @Sql"
desc = "An HTTP test with RANDOM_PORT cleans the database with @Sql or TRUNCATE, because the test's @Transactional does not undo what the server wrote."

[techniques.container-bean]
name = "Container as @Bean"
desc = "A container declared as @Bean @ServiceConnection in a @TestConfiguration lives as long as the cached context, and does not die at the end of the class."
+++

# The lit hearth: the context cache

- Spring starts each test context once and keeps it in a JVM cache, keyed by the whole configuration.
- Change one piece, even the mock's field name, and another application starts. The cache holds 32.
- Slow suite: I look at missCount in the log and consolidate into a base class.

## ideia.md

```md
# One context lit for the whole suite
- Starting the context is the suite's cost. Spring keeps it in a static **JVM** (Java Virtual Machine) cache.
- The key is the whole configuration: profiles, properties, mocks (even the field name), `@Import`, the `@DynamicPropertySource` method and the test type.
- Change one piece, and another application starts. Hearth: lit once, it warms the day; relighting costs firewood.
- The cache holds 32 contexts, with **LRU** (Least Recently Used) eviction. `@DirtiesContext` closes the context. One JVM fork per class throws the cache away.
```

```notes
5 = "Gradle `forkEvery=1` or Surefire `reuseForks=false`: each class in a new JVM, empty cache."
```

```panel
kind = "table"
title = "What changes the key"
header = ["Piece", "Example"]
rows = [
  ["profile", "`@ActiveProfiles(\"test\")`"],
  ["property", "`@TestPropertySource`"],
  ["mock", "`@MockitoBean` (type and field name)"],
  ["import", "`@Import`"],
  ["dynamic property", "the `@DynamicPropertySource` method"],
  ["test type", "`@WebMvcTest` or `@SpringBootTest`"],
]
```

## RealCache.java

```java
import java.util.*;
import org.springframework.context.ApplicationContext;
import org.springframework.context.annotation.*;
import org.springframework.test.context.*;
import org.springframework.test.context
    .bean.override.mockito.MockitoBean;

public class RealCache {
    interface Gateway {}

    @Configuration
    static class App {}

    @ContextConfiguration(classes = App.class)
    static class OrderIT {
        @MockitoBean Gateway gateway;
    }

    @ContextConfiguration(classes = App.class)
    static class ReversalIT {
        @MockitoBean Gateway gateway;
    }

    @ContextConfiguration(classes = App.class)
    static class ReportIT {
        @MockitoBean Gateway paymentGateway;
    }

    @ContextConfiguration(classes = App.class)
    @ActiveProfiles("test")
    static class NoticeIT {
        @MockitoBean Gateway gateway;
    }

    static Map<ApplicationContext, Integer> ids =
        new IdentityHashMap<>();

    static void run(Class<?> test) throws Exception {
        var manager = new TestContextManager(test);
        manager.prepareTestInstance(test
            .getDeclaredConstructor().newInstance());
        var ctx = manager.getTestContext()
            .getApplicationContext();
        ids.putIfAbsent(ctx, ids.size() + 1);
        System.out.println(test.getSimpleName()
            + ": context #" + ids.get(ctx));
    }

    public static void main(String[] args)
            throws Exception {
        run(OrderIT.class);
        run(ReversalIT.class);
        run(ReportIT.class);
        run(NoticeIT.class);
        run(OrderIT.class);
        System.out.println("startups: " + ids.size()
            + " for 5 classes");
    }
}
```

```output
OrderIT: context #1
ReversalIT: context #1
ReportIT: context #2
NoticeIT: context #3
OrderIT: context #1
startups: 3 for 5 classes
```

```notes
26 = "Same type, different name: without @Qualifier, the field name breaks the tie and goes into the key."
30 = "One more profile: a third context."
```

## incidente-suite.log

{{quiz:c1-incident-1}}

# The double in the context: a mock without a proxy

- @MockitoBean swaps the bean for a mock. @MockitoSpyBean wraps the real bean in a spy.
- The mock goes in without a proxy: @Transactional, @Cacheable and @PreAuthorize vanish. Around the spy, the proxy stays.
- A mock in the context gets the outside world out of the way. Pure logic is tested with new and Mockito.

## ideia.md

```md
# Mock or spy, and the proxy
- `@MockitoBean` swaps the bean for a mock. `@MockitoSpyBean` wraps the real bean in a spy.
- Both come from Spring Framework 6.2 and replace `@MockBean` and `@SpyBean`, removed in Boot 4.
- The mock goes in without passing through the post-processors, so it has **no proxy**. The aspects vanish: **AOP** (Aspect-Oriented Programming) does not act.
- Around the spy the proxy is created, and `@Transactional`, `@Cacheable` and `@PreAuthorize` still apply.
- A mock in the context is for getting the outside world (gateway, email) out of the way.
```

```notes
2 = "`@MockitoBean(types = X.class)` also goes on the class, not just on the field. In a base class, subclasses inherit the same mock and the same key."
6 = "If the class only receives two interfaces through the constructor, `new` with Mockito runs in ms and does not even start Spring."
```

```panel
kind = "table"
title = "Mock or spy"
header = ["", "@MockitoBean", "@MockitoSpyBean"]
rows = [
  ["Object underneath", "empty mock", "real bean"],
  ["Transaction and security proxy", "no", "yes, around the spy"],
  ["Used for", "the outside world", "observing or forcing an error in the real one"],
]
```

## Doubles.java

```java
import org.springframework.aop.support.AopUtils;
import org.springframework.context.annotation.*;
import org.springframework.test.context.*;
import org.springframework.test.context
    .bean.override.mockito.*;
import org.springframework.transaction.*;
import org.springframework.transaction.annotation.*;
import org.springframework.transaction.support.*;

public class Doubles {
    static class Reversal {
        @Transactional
        public void reverse() {
            System.out.println("reversing...");
        }
    }

    static class Manager
            extends AbstractPlatformTransactionManager {
        protected Object doGetTransaction() {
            return new Object();
        }
        protected void doBegin(Object t,
                TransactionDefinition d) {
            System.out.println("BEGIN");
        }
        protected void doCommit(
                DefaultTransactionStatus s) {
            System.out.println("COMMIT");
        }
        protected void doRollback(
                DefaultTransactionStatus s) {
            System.out.println("ROLLBACK");
        }
    }

    @Configuration
    @EnableTransactionManagement
    static class App {
        @Bean Reversal reversal() {
            return new Reversal();
        }
        @Bean PlatformTransactionManager tm() {
            return new Manager();
        }
    }

    @ContextConfiguration(classes = App.class)
    static class WithMock {
        @MockitoBean Reversal reversal;
    }

    @ContextConfiguration(classes = App.class)
    static class WithSpy {
        @MockitoSpyBean Reversal reversal;
    }

    static void show(String name, Reversal r) {
        System.out.println(name + ": proxy? "
            + AopUtils.isAopProxy(r));
        r.reverse();
    }

    public static void main(String[] args)
            throws Exception {
        var m = new WithMock();
        new TestContextManager(WithMock.class)
            .prepareTestInstance(m);
        show("WithMock", m.reversal);

        var s = new WithSpy();
        new TestContextManager(WithSpy.class)
            .prepareTestInstance(s);
        show("WithSpy", s.reversal);
    }
}
```

```output
WithMock: proxy? false
WithSpy: proxy? true
BEGIN
reversing...
COMMIT
```

```notes
60 = "The proxy is what opens the transaction. Without a proxy, the mock's call runs no code and no transaction."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Where the test comes in: slice, MockMvc or port

- A slice starts one layer and does not load @Configuration: security comes in through @Import. Only one slice fits per class.
- With MOCK, MockMvc runs on the test's thread, and the test's @Transactional swallows the controller: everything is rolled back.
- With RANDOM_PORT, the server has its own thread and transaction. Clean up with @Sql, with no @Transactional on the test.

## ideia.md

```md
# Three ways in
- **Slice** with MockMvc: one layer only. The web one uses **MVC** (Model-View-Controller); the database one, **JPA** (Java Persistence API).
- `@SpringBootTest` MOCK with MockMvc: the whole application, no server.
- `@SpringBootTest` RANDOM_PORT with RestTestClient: a real server, over **HTTP** (Hypertext Transfer Protocol).
- The test's transaction is tied to the thread that opened it.
```

```notes
5 = "An open transaction keeps the JPA session open: the LAZY collection loads when read. In production, without `open-in-view`, the controller is outside it and reading the collection throws `LazyInitializationException`."
```

```panel
kind = "table"
title = "What each slice loads"
caption = "Need web and JPA together? That is already an integration test."
header = ["Slice", "Loads", "Does not load"]
rows = [
  ["`@WebMvcTest`", "controllers, advice, filters, converters", "`@Service` and `@Configuration`: without your security, Boot's default applies"],
  ["`@DataJpaTest`", "entities and repositories, with rollback per test", "web and services"],
  ["`@JsonTest`", "only the JSON mapper", "everything else"],
]
```

## TransactionPerThread.java

```java
import java.util.*;
import java.util.concurrent.*;

public class TransactionPerThread {
    static List<String> database =
        new CopyOnWriteArrayList<>();
    // Spring pins the transaction to the thread like this
    static ThreadLocal<List<String>> tx =
        new ThreadLocal<>();

    static void save(String row) {
        var mine = tx.get();
        boolean owner = mine == null;
        if (owner) tx.set(mine = new ArrayList<>());
        mine.add(row);
        if (owner) { // no transaction: open and commit
            database.addAll(mine);
            tx.remove();
        }
    }

    static void test(String how, boolean server)
            throws Exception {
        database.clear();
        tx.set(new ArrayList<>()); // @Transactional
        if (server) {
            try (var srv = Executors
                    .newSingleThreadExecutor()) {
                srv.submit(() -> save("order"))
                    .get();
            }
        } else {
            save("order");
        }
        tx.remove(); // the test's rollback
        System.out.println(how
            + " rows after the rollback = "
            + database.size());
    }

    public static void main(String[] args)
            throws Exception {
        test("MockMvc (same thread):", false);
        test("RANDOM_PORT (other thread):", true);
    }
}
```

```output
MockMvc (same thread): rows after the rollback = 0
RANDOM_PORT (other thread): rows after the rollback = 1
```

```notes
8 = "Spring pins the transaction to the thread exactly like this, in the TransactionSynchronizationManager."
29 = "The server is another thread: it does not see the test's transaction, so it opens its own and commits."
```

## armadilha.java

{{quiz:c3-trap-1}}

# A container that lives with the context

- @ServiceConnection reads address, user and password from the container: there is no URL to configure.
- A container as @Bean in a @TestConfiguration lives as long as the cached context. The static @Container stops at the end of the class.
- The same config imported in every test gives one key and one container.

## incidente-refused.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# The container lives with the context
- `@ServiceConnection` creates the connection details from the container, and they win over the properties.
- The container as a `@Bean` in a `@TestConfiguration` starts before the application's beans, stops after them, and lives as long as the context.
- The same config imported in every test is the same key: a single container.
- Each class with its own `@DynamicPropertySource`, or with its own `@ServiceConnection` container, becomes another key.
- Container reuse is local only, never in CI.
```

```notes
2 = "No factory, as with a plain `GenericContainer`? Use `@DynamicPropertySource`, declared only once, in the base class."
6 = "`.withReuse(true)` only works with `testcontainers.reuse.enable=true` on your machine. In CI, a clean database on every pipeline."
```

```panel
kind = "flow"
title = "Lifecycle"
steps = [
  "The context starts",
  "The container (bean) starts first",
  "The classes reuse the cached context",
  "The context closes",
  "The container stops last",
]
```

# Deeper: what the interviewer digs into

- Since Spring Framework 6.1, after a key's 1st failure, its other classes fail right away. The cause is in the first one.
- @MockitoBean uses REPLACE_OR_CREATE (no proxy). @MockitoSpyBean uses WRAP (the proxy wraps the spy): it is the one that proves a rollback.
- In Boot 4, no HTTP test client is injected without an annotation.

## incidente-cascata.log

{{quiz:c5-incident-1}}

## Rollback.java

```java
import static org.mockito.Mockito.doThrow;
import org.springframework.context.annotation.*;
import org.springframework.test.context.*;
import org.springframework.test.context
    .bean.override.mockito.MockitoSpyBean;
import org.springframework.test.util.AopTestUtils;
import org.springframework.transaction.*;
import org.springframework.transaction.annotation.*;
import org.springframework.transaction.support.*;

public class Rollback {
    static class Reversal {
        @Transactional
        public void reverse() {
            System.out.println("reversing...");
        }
    }

    static class Manager
            extends AbstractPlatformTransactionManager {
        protected Object doGetTransaction() {
            return new Object();
        }
        protected void doBegin(Object t,
                TransactionDefinition d) {
            System.out.println("BEGIN");
        }
        protected void doCommit(
                DefaultTransactionStatus s) {
            System.out.println("COMMIT");
        }
        protected void doRollback(
                DefaultTransactionStatus s) {
            System.out.println("ROLLBACK");
        }
    }

    @Configuration
    @EnableTransactionManagement
    static class App {
        @Bean Reversal reversal() {
            return new Reversal();
        }
        @Bean PlatformTransactionManager tm() {
            return new Manager();
        }
    }

    @ContextConfiguration(classes = App.class)
    static class Test {
        @MockitoSpyBean Reversal reversal;
    }

    public static void main(String[] args)
            throws Exception {
        var t = new Test();
        new TestContextManager(Test.class)
            .prepareTestInstance(t);
        // stub the target, not the proxy
        Reversal target = AopTestUtils
            .getUltimateTargetObject(t.reversal);
        doThrow(new IllegalStateException(
                "gateway down"))
            .when(target).reverse();
        try {
            t.reversal.reverse();
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
BEGIN
ROLLBACK
gateway down
```

```notes
59 = "Stub the target, not the proxy. Through the injected field, the stub itself would open a transaction: an extra BEGIN and COMMIT would be left over."
```

```panel
kind = "table"
title = "The two strategies"
header = ["", "REPLACE_OR_CREATE", "WRAP"]
rows = [
  ["Annotation", "`@MockitoBean`", "`@MockitoSpyBean`"],
  ["Object underneath", "empty mock", "real bean"],
  ["Proxy", "no", "yes, around the spy"],
  ["Proves rollback", "no", "yes, with a stub on a method"],
]
```

## fundo.md

```md
# The rest of the key
- The key also holds the initializers, the context loader and the parent context (`@ContextHierarchy`).
- In Spring Framework 7, idle contexts in the cache are paused: `@Scheduled` and listeners stop. `-Dspring.test.context.cache.pause=never` turns this off.
- Two slices in the same class: no. One slice plus the other's `@AutoConfigure...`.
```

```panel
kind = "table"
title = "In Boot 3 and in Boot 4"
caption = "`WebTestClient` still exists, but it requires `spring-webflux` on the classpath. `RestTestClient` comes from RestClient."
header = ["Boot 3", "Boot 4"]
rows = [
  ["`@MockBean`", "`@MockitoBean`"],
  ["`TestRestTemplate` injected directly", "`@AutoConfigureRestTestClient` or `@AutoConfigureTestRestTemplate`"],
  ["a single `spring-boot-starter-test`", "one test starter per technology"],
]
```
