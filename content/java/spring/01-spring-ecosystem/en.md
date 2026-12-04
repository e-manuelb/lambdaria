+++
title = "The Spring ecosystem"
npc = "Nursery Keeper Florêncio"
hello = [
  "Welcome to the Spring nursery!",
  "Every seedling here has a label. Spring, Framework and Boot are not the same plant.",
]
after = "Write only the Boot version. The rest is up to the nursery's calendar."

[techniques.boot-managed-versions]
name = "Only the Boot version"
desc = "Write only the Boot version and let the BOM pick the libs' versions; to change one, use the family's property."

[techniques.mvc-wins-over-webflux]
name = "Two stacks, MVC starts"
desc = "With MVC and WebFlux on the classpath, Boot starts MVC on Tomcat; for just the client, use spring-boot-starter-webclient or RestClient."

[techniques.jakarta-namespace]
name = "jakarta instead of javax"
desc = "Since Boot 3, Servlet, JPA and Validation are jakarta.*; a library stuck on javax needs a jakarta version or goes."
+++

# Brand, core and kit

- Spring is the brand. The Framework is the core everyone depends on. Boot sits on top and decides for me.
- What injects and makes @Transactional work is the Framework, with or without Boot.
- A proxy or transaction problem belongs to the Framework. A bean that appeared or vanished belongs to Boot.

## ideia.md

```md
# Brand, core and kit
- **Spring** is the brand: the portfolio at spring.io/projects.
- The **Framework** is the core: the **IoC** (Inversion of Control) container with **DI** (Dependency Injection), **AOP** (Aspect-Oriented Programming), transactions, **JDBC** (Java Database Connectivity), **MVC** (Model-View-Controller) and WebFlux.
- **Boot** is the opinion layer: auto-configuration, starters, **BOM** (Bill of Materials), embedded server, executable jar and Actuator.
Moving to Boot **does not swap the container**.
```

```notes
3 = "Every project uses the Framework underneath: a Data repository is a bean, a Security rule is a filter, @KafkaListener is a BeanPostProcessor."
```

```panel
kind = "table"
title = "Framework only × With Boot"
header = ["Question", "Framework only", "With Boot"]
rows = [
  ["Who creates the DataSource?", "you, in a `@Bean`", "auto-configuration, from `spring.datasource.url`"],
  ["Jackson and Hibernate versions?", "you, one by one", "the BOM picks"],
  ["Where does **HTTP** (Hypertext Transfer Protocol) run?", "a WAR in an installed Tomcat", "embedded Tomcat, `java -jar`"],
  ["DI and `@Transactional`?", "Framework", "Framework: Boot only configures"],
]
```

## NoBoot.java

```java
import org.springframework.context.annotation.*;

public class NoBoot {
    record Clock(String time) {}
    record Closing(Clock clock) {}

    @Configuration
    static class InfraConfig {
        @Bean Clock clock() {
            return new Clock("18:00");
        }
        @Bean Closing closing(Clock c) {
            return new Closing(c);
        }
    }

    public static void main(String[] args) {
        try (var ctx =
                new AnnotationConfigApplicationContext(
                    InfraConfig.class)) {
            var f = ctx.getBean(Closing.class);
            var c = ctx.getBean(Clock.class);
            System.out.println("injected by the Framework: "
                + (f.clock() == c));
        }
        var msg = "Spring Boot on the classpath: ";
        try {
            Class.forName("org.springframework.boot"
                + ".SpringApplication");
            System.out.println(msg + "yes");
        } catch (ClassNotFoundException e) {
            System.out.println(msg + "no");
        }
    }
}
```

```output
injected by the Framework: true
Spring Boot on the classpath: no
```

```notes
18 = "This is the page's InfraConfig in miniature: you build the container and declare each bean. Boot would only write these @Bean methods for you."
```

```panel
kind = "list"
title = "What Boot would do here"
items = [
  "`SpringApplication.run` builds the container.",
  "`DataSource` and `JdbcClient` are born from `spring.datasource.*`.",
  "Embedded Tomcat and `java -jar`.",
]
```

# The dependency switches the behavior on

- A starter is a pom with no code: it only brings jars. What configures is auto-configuration, which reacts to the classpath.
- One line in the build changes startup: the JPA starter brings Hibernate and HikariCP, and the DataSource then demands a database.
- With MVC and WebFlux on the classpath, MVC starts, on Tomcat. In Boot 4 each starter pulls only its own module.

## ideia.md

```md
# The starter is the mix, auto-configuration is the oven
- The starter is the cake's measured mix: **it has no code**, only dependencies.
- What bakes is auto-configuration: **the presence of classes switches the conditions on**.
- The database driver never comes in a starter.
- In Boot 4: modules `spring-boot-<technology>`, and `starter-web` became `starter-webmvc`. The OAuth2 ones gained the `security` prefix. The old names are deprecated.
- The classpath also picks the web server. With MVC and WebFlux together, Boot's rule is to start MVC.
```

```notes
3 = "@ConditionalOnClass and @ConditionalOnMissingBean on the inside are Ms. Quitéria's lesson."
```

```panel
kind = "list"
title = "The whole build of spring-boot-starter-kafka (Boot 4.1.2)"
caption = "That's all. KafkaTemplate belongs to Spring for Apache Kafka; the auto-configuration lives in spring-boot-kafka."
items = [
  "`api(project(\":starter:spring-boot-starter\"))`",
  "`api(project(\":module:spring-boot-kafka\"))`",
]
```

## incidente-datasource.log

{{quiz:c2-incident-1}}

## incidente-webflux.log

{{quiz:c2-incident-2}}

# One version only: Boot's

- The BOM is a table of versions tested together. It adds no dependency: it only decides the version of whatever shows up.
- I write only the Boot version. A version pinned by hand freezes one piece and becomes a NoSuchMethodError at runtime, not in the build.
- To change a version I use the family's property, with a comment to remove it later. Cloud, Modulith and AI have their own BOM.

## ideia.md

```md
# The orchestra tunes to the same A
- The BOM is just a `dependencyManagement`: artifact and version.
- Each family has a property: `kafka.version`, `jackson-bom.version`, `postgresql.version`.
- Pinning by hand is a combination nobody tested.
- For a **CVE** (Common Vulnerabilities and Exposures) before Boot's patch, change the property.
- Spring Cloud, Modulith and AI have their own BOM.
```

```notes
3 = "Maven without the parent (BOM imported): the property changes nothing. Declare the family's BOM before Boot's BOM."
4 = "It compiles and passes the test with a mock: the error only shows up when the code calls the method that changed."
```

```panel
kind = "table"
title = "Three ways to bring in the BOM"
header = ["Way", "What it gives"]
rows = [
  ["Maven with `starter-parent`", "versions and build defaults, including the jar repackage"],
  ["Maven with `import`", "versions only: the plugin goes in by hand"],
  ["Gradle with `io.spring.dependency-management`", "imports it on its own and accepts `ext['…version']`"],
]
```

## Bom.java

```java
import java.util.Map;

public class Bom {
    // excerpt of spring-boot-dependencies 4.1.2
    static final Map<String, String> BOM = Map.of(
        "spring-webmvc", "7.0.10",
        "spring-kafka", "4.1.2",
        "kafka-clients", "4.2.2");

    static void resolve(String lib, String byHand) {
        String managed = BOM.get(lib);
        if (byHand != null) {
            System.out.println(lib + " " + byHand
                + " by hand (BOM tested "
                + managed + ")");
        } else if (managed != null) {
            System.out.println(lib + " " + managed
                + " from Boot's BOM");
        } else {
            System.out.println(lib + " ???"
                + " (outside Boot's BOM)");
        }
    }

    public static void main(String[] args) {
        // in the build: only the Boot version
        resolve("spring-webmvc", null);
        resolve("spring-kafka", null);
        resolve("kafka-clients", "3.9.1");
        resolve("spring-cloud-starter-config", null);
    }
}
```

```output
spring-webmvc 7.0.10 from Boot's BOM
spring-kafka 4.1.2 from Boot's BOM
kafka-clients 3.9.1 by hand (BOM tested 4.2.2)
spring-cloud-starter-config ??? (outside Boot's BOM)
```

## build.gradle.kts

{{quiz:c3-trap-1}}

# Standard, implementation and deadline

- Jakarta EE is the standard. Tomcat, Hibernate and Hibernate Validator implement it. Spring uses the standard where it fits and has its own pieces.
- Since Boot 3 the package is jakarta.*: javax.servlet.Filter and jakarta.servlet.Filter are different types.
- Each Boot minor gets 12 months of public fixes. 3.5 ended on 2026-06-30: latest 3.5.x, clean up deprecations and move up to 4.x.

## ideia.md

```md
# The socket is the standard
- **Jakarta EE** (Enterprise Edition) is the set of specifications. Tomcat and Hibernate are appliances that plug into them.
- With Jakarta EE 9 the package became `jakarta.*`: the `javax` brand stayed with Oracle.
- Boot 3 adopted the new package, with Jakarta EE 10 (Servlet 6.0, Tomcat 10.1). Boot 4 requires Jakarta EE 11: Servlet 6.1 (Tomcat 11), JPA 3.2 (Hibernate 7), Validation 3.1 (Hibernate Validator 9).
- Each Boot minor gets at least 12 months of public, free fixes. After that, only Broadcom's commercial support gets patches.
- **Quarkus** and **Micronaut** wire injection at compile time, not at startup: they lead in serverless and in many small pods. Spring makes up for it with ecosystem, documentation and jobs.
```

```notes
4 = "Undertow left Boot 4: it does not implement Servlet 6.1."
```

```panel
kind = "table"
title = "Who owns each annotation"
header = ["In OrderController", "Owner"]
rows = [
  ["`@RestController`", "Spring MVC"],
  ["`@Transactional`", "Framework, via proxy"],
  ["`@Valid`, `@NotBlank`", "Jakarta Validation, with Hibernate Validator"],
  ["`@Entity`", "Jakarta Persistence, with Hibernate"],
  ["`OrderRepository`", "Spring Data JPA"],
]
```

## Packages.java

```java
public class Packages {
    // simulated "packages": different full names
    interface Javax {
        interface Filter { void doFilter(); }
    }
    interface Jakarta {
        interface Filter { void doFilter(); }
    }

    static class OldLog implements Javax.Filter {
        public void doFilter() {}
    }
    static class NewLog implements Jakarta.Filter {
        public void doFilter() {}
    }

    static class Tomcat11 {
        void register(Object f) {
            String n = f.getClass().getSimpleName();
            if (f instanceof Jakarta.Filter)
                System.out.println(n + ": in the chain");
            else
                System.out.println(n + ": outside the chain"
                    + " (not a jakarta.servlet.Filter)");
        }
    }

    public static void main(String[] args) {
        var tomcat = new Tomcat11();
        tomcat.register(new OldLog());
        tomcat.register(new NewLog());
    }
}
```

```output
OldLog: outside the chain (not a jakarta.servlet.Filter)
NewLog: in the chain
```

```notes
20 = "To the JVM (Java Virtual Machine), the type is the full name, package included: the same method is not enough."
```

## incidente-suporte.log

{{quiz:c4-incident-1}}

# Deeper: the platform starter

- A starter of your own has two modules: audit-spring-boot, with the @AutoConfiguration registered in AutoConfiguration.imports, and audit-spring-boot-starter, with dependencies only.
- The spring-boot prefix is reserved for official artifacts. @ConditionalOnMissingBean lets the service override the bean.
- In Boot 4 the library declares the real module, such as spring-boot-jdbc. The classic starters are a bridge for applications only.

## starter.md

```md
# One dependency and the audit client comes ready
- Two modules: `audit-spring-boot` (auto-configuration) and `audit-spring-boot-starter` (dependencies only).
- The class goes in `META-INF/spring/org.springframework.boot.autoconfigure.AutoConfiguration.imports`.
- With `@ConditionalOnClass` and `@ConditionalOnMissingBean`.
- The properties come from `@ConfigurationProperties("audit")`.
- In Boot 4 every auto-configuration changed package and jar: `DataSourceAutoConfiguration` now lives in `org.springframework.boot.jdbc.autoconfigure`, in the `spring-boot-jdbc` module.
```

```notes
3 = "Since Boot 3, auto-configuration in spring.factories is no longer read."
4 = "Auto-configuration is processed after the service's beans, and `after`/`before` order it among others. A class found by `@ComponentScan` becomes application code, without that order."
6 = "The \"classic\" starters bring every module: a bridge for the application to migrate. The library serves many applications and declares the modules it depends on."
```

```panel
kind = "list"
title = "Names"
items = [
  "`audit-spring-boot`: auto-configuration",
  "`audit-spring-boot-starter`: dependencies only",
  "✗ `spring-boot-starter-audit`: reserved prefix",
]
```

## AuditStarter.java

```java
import org.springframework.boot.autoconfigure.*;
import org.springframework.boot.autoconfigure.condition.*;
import org.springframework.boot.test.context.*;
import org.springframework.boot.test.context.runner.*;
import org.springframework.context.*;
import org.springframework.context.annotation.Bean;

public class AuditStarter {
    static class AuditClient {
        final String owner;
        AuditClient(String owner) { this.owner = owner; }
    }

    @AutoConfiguration
    @ConditionalOnClass(AuditClient.class)
    public static class AuditAutoConfig {
        @Bean
        @ConditionalOnMissingBean
        AuditClient client() {
            return new AuditClient("starter");
        }
    }

    static String owner(ApplicationContext c) {
        var b = c.getBeansOfType(AuditClient.class);
        return b.isEmpty() ? "no"
            : b.values().iterator().next().owner;
    }

    public static void main(String[] args) {
        var runner = new ApplicationContextRunner()
            .withConfiguration(AutoConfigurations.of(
                AuditAutoConfig.class));
        runner.run(c -> System.out.println(
            "with nothing: client from " + owner(c)));
        runner.withBean(AuditClient.class,
                () -> new AuditClient("service"))
            .run(c -> System.out.println(
                "with bean: client from " + owner(c)));
        runner.withClassLoader(new FilteredClassLoader(
                AuditClient.class))
            .run(c -> System.out.println(
                "no class: " + owner(c) + " client"));
    }
}
```

```output
with nothing: client from starter
with bean: client from service
no class: no client
```

```notes
31 = "This is how the platform team tests the starter: minimal context, no server, in milliseconds."
```

## incidente-boot4.log

{{quiz:c5-incident-1}}
