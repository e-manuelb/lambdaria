+++
title = "Spring inside"
npc = "Ms. Amélia"
hello = [
  "I'm the secretary to the factory's board. Every call goes through me.",
  "I open the folder before and file it after. But if the director talks to herself, I never even hear about it.",
]
after = "Want the folder open? Call through the secretary, not through this."

[techniques.call-through-proxy]
name = "Call through the proxy"
desc = "@Transactional and @Async only apply to a call that comes from outside; this.method() skips the proxy."

[techniques.stateless-singleton]
name = "Stateless singleton"
desc = "A bean is shared by every request: request state goes in a local variable."

[techniques.object-provider]
name = "Prototype via ObjectProvider"
desc = "A prototype injected into a singleton is born once; for a new one on each use, call getObject()."
+++

# Who builds the objects

- IoC is the principle (the framework creates the objects and calls my code). DI is the technique (the class receives what it needs from outside).
- The container reads the constructors, creates bottom-up and keeps one singleton, the same for every thread.
- I prefer the constructor: final fields, tests with new, and a cycle that fails at startup. Request state never goes in a singleton field.

## ideia.md

```md
# Who builds the objects
- **IoC** (Inversion of Control): the framework is in charge, and it calls your code.
- **DI** (Dependency Injection): the class receives what it needs from outside, usually through the constructor.
- Ms. Amélia organizes the board: the container reads the constructor, creates the leaves first and keeps **one** of each.
- With a single constructor, `@Autowired` is not needed.
```

```notes
3 = "Through the constructor, the dependency becomes a `final` field and the object never exists half-built. In a test, just `new OrderService(fakeRepo, fakeGateway)`."
4 = "Singleton = one instance per context, used by every Tomcat thread."
5 = "A long constructor is a visible sign of a class doing too much."
```

```panel
kind = "flow"
title = "Who needs whom"
caption = "Created bottom-up."
steps = [
  "OrderRepository, PaymentGateway",
  "OrderService",
  "OrderController",
]
```

## MinimalContainer.java

```java
import java.lang.reflect.Constructor;
import java.util.*;

public class MinimalContainer {
    static class OrderRepository {}
    static class PaymentGateway {}
    static class OrderService {
        OrderService(OrderRepository r,
                     PaymentGateway g) {}
    }
    static class OrderController {
        OrderController(OrderService s) {}
    }
    // each needs the other: no order is possible
    static class InventoryService {
        InventoryService(ReservationService r) {}
    }
    static class ReservationService {
        ReservationService(InventoryService e) {}
    }

    static final Map<Class<?>, Object> singletons =
        new LinkedHashMap<>();
    static final Set<Class<?>> inCreation =
        new LinkedHashSet<>();

    static String name(Class<?> c) {
        return c.getSimpleName();
    }

    static <T> T getBean(Class<T> type)
            throws Exception {
        Object ready = singletons.get(type);
        if (ready != null) return type.cast(ready);
        if (!inCreation.add(type)) {
            var cycle = new ArrayList<String>();
            inCreation.forEach(c -> cycle.add(name(c)));
            cycle.add(name(type));
            throw new IllegalStateException(
                "cycle: " + String.join(" → ", cycle));
        }
        var c = type.getDeclaredConstructors()[0];
        var args = new Object[c.getParameterCount()];
        for (int i = 0; i < args.length; i++)
            args[i] = getBean(c.getParameterTypes()[i]);
        Object bean = c.newInstance(args);
        singletons.put(type, bean);
        inCreation.remove(type);
        return type.cast(bean);
    }

    public static void main(String[] a)
            throws Exception {
        getBean(OrderController.class);
        System.out.println("created, in order:");
        singletons.keySet().forEach(
            c -> System.out.println("  " + name(c)));
        var s = getBean(OrderService.class);
        System.out.println("same OrderService? "
            + (s == getBean(OrderService.class)));
        try {
            getBean(InventoryService.class);
        } catch (IllegalStateException e) {
            System.out.println("failed at startup: "
                + e.getMessage());
        }
    }
}
```

```output
created, in order:
  OrderRepository
  PaymentGateway
  OrderService
  OrderController
same OrderService? true
failed at startup: cycle: InventoryService → ReservationService → InventoryService
```

```notes
35 = "I asked again for something still being created: that is a cycle."
45 = "Dependencies first: the recursion goes down to the leaves."
47 = "Stored: the next request for this type gets this same object."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-subida.log

{{quiz:c1-incident-1}}

# The secretary in front of the bean

- Spring injects a proxy (a CGLIB subclass) that opens the transaction, calls the real bean and commits or rolls back.
- The proxy only sees calls from outside: this.method() goes straight to the real object, and the called method's annotation is ignored.
- Clean fix: move the method to another bean. Without a proxy, TransactionTemplate opens the transaction in code.

## ideia.md

```md
# @Transactional becomes a proxy
- In Boot it is a CGLIB (Code Generation Library) subclass: `OrderService$$SpringCGLIB$$0`.
- Without the subclass, the JDK (Java Development Kit) dynamic proxy only implements interfaces.
- It opens the transaction, calls the real bean and commits or rolls back.
- Inside the bean, `this` is the real object: nobody opens a transaction.
- The same goes for `@Async` and `@Cacheable`.
- Ways out: call through another bean, which goes through the proxy, or open the transaction in code with `TransactionTemplate`.
```

```notes
4 = "The proxy is how Spring AOP (Aspect-Oriented Programming) applies aspects."
```

```panel
kind = "flow"
title = "Call from outside"
steps = [
  "caller",
  "proxy: BEGIN",
  "bean",
  "proxy: COMMIT or ROLLBACK",
]
```

```panel
kind = "flow"
title = "Call through this"
steps = [
  "bean",
  "this.audit()",
  "bean",
]
```

## ProxyTx.java

```java
import java.lang.reflect.*;

public class ProxyTx {
    interface Orders {
        void close(String id);
        void audit(String id); // REQUIRES_NEW
    }

    static class OrdersImpl implements Orders {
        public void close(String id) {
            System.out.println("  bean: close " + id);
            this.audit(id); // direct, no proxy
        }
        public void audit(String id) {
            System.out.println("  bean: audit " + id);
        }
    }

    public static void main(String[] args) {
        Orders real = new OrdersImpl();
        // the "@Transactional": opens tx and delegates
        InvocationHandler tx = (p, m, a) -> {
            System.out.println("BEGIN " + m.getName());
            Object r = m.invoke(real, a);
            System.out.println("COMMIT " + m.getName());
            return r;
        };
        Orders bean = (Orders) Proxy.newProxyInstance(
            Orders.class.getClassLoader(),
            new Class<?>[] { Orders.class }, tx);
        System.out.println("injected is OrdersImpl? "
            + (bean instanceof OrdersImpl));
        bean.close("P-11");
        bean.audit("P-12");
    }
}
```

```output
injected is OrdersImpl? false
BEGIN close
  bean: close P-11
  bean: audit P-11
COMMIT close
BEGIN audit
  bean: audit P-12
COMMIT audit
```

```notes
6 = "REQUIRES_NEW asks for a new, independent transaction: it commits even if the outer one rolls back. But only if the call goes through the proxy."
12 = "Straight to the object: no BEGIN for audit."
28 = "Boot generates a CGLIB subclass, but the effect is the same."
31 = "What was injected is the proxy, not your class."
```

## incidente-auditoria.log

{{quiz:c2-incident-1}}

# When the proxy is born

- Order: constructor, injection, @PostConstruct, and only then a BeanPostProcessor swaps the bean for the proxy. On shutdown, @PreDestroy runs.
- In @PostConstruct there is no proxy: this is the real object. Transactional work at startup goes in ApplicationReadyEvent in another bean, or in a TransactionTemplate.
- A prototype injected into a singleton is requested only once: I inject ObjectProvider and call getObject().

## ideia.md

```md
# The hook that swaps the bean
- The **BPP** (BeanPostProcessor) receives each newly created bean and can return **another** in its place.
- That is how `@PostConstruct` runs and how the proxy is born, after initialization.
- Whoever receives the bean by injection receives the proxy.
- Scopes: **singleton** (default) and **prototype** (new on each request to the container). `request` and `session` arrive through a scoped proxy.
```

```notes
5 = "A prototype injected straight into a singleton is requested only once, at creation. For a new one on each use, inject `ObjectProvider<T>` and ask the container at that moment."
```

```panel
kind = "table"
title = "The 5 phases of a bean"
header = ["Phase", "What happens"]
rows = [
  ["1. Instantiate", "The constructor runs. A cycle between constructors fails here"],
  ["2. Inject", "In the constructor, `@Autowired` fields are still null"],
  ["3. Before init", "`@PostConstruct`: validate config, warm up a cache"],
  ["4. After init", "The bean becomes a proxy"],
  ["5. Destroy", "`@PreDestroy`. Spring does not destroy a prototype"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Startup.java

```java
import jakarta.annotation.*;
import org.springframework.context.annotation.*;
import org.springframework.transaction.*;
import org.springframework.transaction.annotation.*;
import org.springframework.transaction.support.*;

public class Startup {
    public static void main(String[] args) {
        var ctx =
            new AnnotationConfigApplicationContext();
        ctx.register(Config.class);
        ctx.refresh();
        Prices p = ctx.getBean(Prices.class);
        System.out.println("injected: "
            + p.getClass().getSimpleName());
        p.recalculate(); // from outside: through the proxy
        ctx.close();
    }
}

@Configuration
@EnableTransactionManagement
class Config {
    @Bean Prices prices() { return new Prices(); }
    @Bean PlatformTransactionManager tm() {
        return new ToyTx();
    }
}

// toy manager: only prints BEGIN/COMMIT
class ToyTx
        extends AbstractPlatformTransactionManager {
    protected Object doGetTransaction() {
        return new Object();
    }
    protected void doBegin(Object t,
            TransactionDefinition d) {
        System.out.println("BEGIN " + d.getName());
    }
    protected void doCommit(
            DefaultTransactionStatus s) {
        System.out.println("COMMIT");
    }
    protected void doRollback(
            DefaultTransactionStatus s) {}
}

class Prices {
    @PostConstruct
    void warmUp() {
        System.out.println("@PostConstruct: tx active? "
            + TransactionSynchronizationManager
                .isActualTransactionActive());
    }

    @Transactional
    void recalculate() {
        System.out.println("from outside: tx active? "
            + TransactionSynchronizationManager
                .isActualTransactionActive());
    }

    @PreDestroy
    void close() {
        System.out.println("@PreDestroy");
    }
}
```

```output
@PostConstruct: tx active? false
injected: Prices$$SpringCGLIB$$0
BEGIN Prices.recalculate
from outside: tx active? true
COMMIT
@PreDestroy
```

```notes
15 = "This is the proof that what was injected is not your class."
49 = "Here `this` is the real object: the proxy does not exist yet."
```

# The Boot that backs off

- A starter brings compatible libraries. Auto-configuration creates a bean only if the class exists, the property exists and I have not declared one of the same type.
- Declaring my own bean makes Boot's back off, and with it the properties that configured it.
- To learn what got in and why: --debug, or /actuator/conditions.

## ideia.md

```md
# Starter, auto-configuration and back-off
- **Starter**: a dependency that brings a compatible set of libraries.
- **Auto-configuration**: `@AutoConfiguration` classes listed in `META-INF/spring/org.springframework.boot.autoconfigure.AutoConfiguration.imports`, guarded by conditions.
- The most surprising one is `@ConditionalOnMissingBean`: your bean switches Boot's off.
- To see which condition passed or failed: start with `--debug` (conditions report) or open `/actuator/conditions`.
```

```notes
4 = "Each furniture piece's rule: put it in if missing and if it fits. Once your bean is in, the properties that configured Boot's have nowhere to act."
```

```panel
kind = "table"
title = "Three conditions"
header = ["Condition", "Creates the bean if..."]
rows = [
  ["`@ConditionalOnClass`", "the class is on the classpath"],
  ["`@ConditionalOnProperty`", "the property is set"],
  ["`@ConditionalOnMissingBean`", "you have not declared one of the same type"],
]
```

## incidente-jackson.log

{{quiz:c4-incident-1}}

## BackOff.java

```java
import org.springframework.boot.autoconfigure.*;
import org.springframework.boot.autoconfigure.condition.*;
import org.springframework.boot.test.context.runner.*;
import org.springframework.context.*;
import org.springframework.context.annotation.*;

public class BackOff {
    public static void main(String[] args) {
        var runner = new ApplicationContextRunner()
            .withConfiguration(AutoConfigurations
                .of(PixAutoConfiguration.class));
        var url = "shop.pix.url=http://pix";

        runner.withPropertyValues(url).run(ctx ->
            show("with url, no bean of yours", ctx));
        runner.withPropertyValues(url)
            .withUserConfiguration(MyConfig.class)
            .run(ctx -> show("with url and yours", ctx));
        runner.run(ctx -> show("no url", ctx));
    }

    static void show(String scenario,
                     ApplicationContext ctx) {
        var pix = ctx.getBeanProvider(PixClient.class)
            .getIfAvailable();
        System.out.println(scenario + ": "
            + (pix == null
                ? "no PixClient"
                : "PixClient " + pix.owner));
    }
}

class PixClient {
    final String owner;
    PixClient(String owner) { this.owner = owner; }
}

@AutoConfiguration
@ConditionalOnClass(PixClient.class)
class PixAutoConfiguration {
    @Bean
    @ConditionalOnMissingBean
    @ConditionalOnProperty("shop.pix.url")
    PixClient pixClient() {
        return new PixClient("from Boot");
    }
}

@Configuration
class MyConfig {
    @Bean
    PixClient myPix() { return new PixClient("yours"); }
}
```

```output
with url, no bean of yours: PixClient from Boot
with url and yours: PixClient yours
no url: no PixClient
```

```notes
42 = "This is where the incident's ObjectMapper vanished."
```

# Deeper: what the interviewer digs into

- In a full @Configuration, calling one @Bean from another returns the singleton. In lite mode it is plain Java: it creates another object.
- A BFPP works on the definitions; a BPP, on the instances. A @Bean that returns a BFPP must be static.
- With REQUIRED on both sides, there is only one transaction: an exception in the inner proxy turns it rollback-only.

## configuracao.md

```md
# Before the first bean exists
- In a full `@Configuration`, calling one `@Bean` from another returns the singleton: the class becomes a CGLIB subclass.
- In *lite* mode (`@Component` or `proxyBeanMethods = false`) it is plain Java and creates another object. Receiving the dependency as a parameter works in both.
- The **BFPP** (BeanFactoryPostProcessor) works on the **definitions**, before any bean exists. The BPP works on the instances.
- `ConfigurationClassPostProcessor`, which reads `@Configuration`, `@ComponentScan` and `@Import`, is a BFPP.
- That is why a `@Bean` that returns a BFPP must be `static`.
```

```notes
6 = "Without static, Spring creates the configuration class to call the method, before the BPPs. What processes `@Autowired` and `@Value` is a BPP."
```

```panel
kind = "flow"
title = "The container's refresh()"
caption = "Checked against Spring Framework 6.2."
steps = [
  "refresh()",
  "invokeBeanFactoryPostProcessors",
  "registerBeanPostProcessors",
  "onRefresh",
  "finishBeanFactoryInitialization",
  "finishRefresh",
]
```

## incidente-rollback.log

{{quiz:c5-incident-1}}
