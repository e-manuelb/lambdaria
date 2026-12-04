+++
title = "Spring Boot inside"
npc = "Ms. Quitéria Sementeira"
hello = [
  "Easy now, everything here is a sprout. Each seed only sprouts if its condition holds.",
  "If you already planted your own seedling, the Boot's seedbed won't plant another.",
]
after = "Want a different flower color? Fertilize the Boot's seedling, don't pull it out."

[techniques.customize-not-replace]
name = "Customize, don't replace"
desc = "Change what Boot creates with a Customizer or WebMvcConfigurer; a bean of your own or @EnableWebMvc makes Boot's back off, along with the properties."

[techniques.conditions-report]
name = "Read the conditions report"
desc = "A bean went missing or is left over: start with --debug (or /actuator/conditions) and read positive and negative matches before guessing."

[techniques.early-listener]
name = "Early listener from outside"
desc = "Events from before the context (like EnvironmentPrepared) only arrive via addListeners or spring.factories, never at a @Component."
+++

# A recipe with conditions

- @SpringBootApplication combines @SpringBootConfiguration, @ComponentScan (starting from its package) and @EnableAutoConfiguration.
- Each auto-configuration, listed in the jars' .imports, only gets in if its conditions pass: class, property, bean.
- My classes are read first. That is why @ConditionalOnMissingBean sees my bean and Boot's backs off.

## ideia.md

```md
# A recipe with conditions
- **@SpringBootApplication** = @SpringBootConfiguration + @ComponentScan + @EnableAutoConfiguration.
- @EnableAutoConfiguration reads, in every jar, `META-INF/spring/...AutoConfiguration.imports`: one class per line.
- Each one goes through conditions: class, property, bean.
- **Your classes are processed first**: that is what makes Boot back off.
- Result: Tomcat, pool, **JSON** (JavaScript Object Notation) mapper and executor, without a single @Bean of yours.
```

```notes
2 = "The scan starts at the main class's package: a class outside it does not become a bean."
5 = "It is a DeferredImportSelector. That is why a bean condition is only reliable inside an auto-configuration: only there is the order guaranteed."
```

```panel
kind = "table"
title = "The conditions you will read most"
header = ["Condition", "Passes when", "Example in Boot 4.1"]
rows = [
  ["`@ConditionalOnClass`", "the class is on the classpath", "FlywayAutoConfiguration requires Flyway"],
  ["`@ConditionalOnMissingBean`", "you did not declare the bean", "Boot's JsonMapper is only born without yours"],
  ["`@ConditionalOnProperty` with `matchIfMissing`", "the property is on, or absent", "`spring.flyway.enabled` is true if absent"],
  ["`@ConditionalOnSingleCandidate`", "there is a single candidate", "JdbcTemplate (**JDBC**, Java Database Connectivity) requires exactly one DataSource"],
  ["`@ConditionalOnWebApplication(SERVLET)`", "the app is servlet", "Tomcat and **MVC** (Model-View-Controller)"],
]
```

## Conditions.java

```java
import java.util.*;

public class Conditions {
    record Auto(String name, String bean) {}

    static final List<Auto> AUTOS = List.of(
        new Auto("Jackson", "JsonMapper"),
        new Auto("DataSource", "DataSource"),
        new Auto("WebMvc", "WebMvcConfigurationSupport"));

    static void start(String scenario, String... yours) {
        System.out.println("== " + scenario);
        // your definitions go in FIRST
        var beans = new HashSet<>(List.of(yours));
        for (var a : AUTOS) {
            if (beans.contains(a.bean())) {
                System.out.println("- backed off: " + a.name()
                    + " found your " + a.bean());
            } else {
                beans.add(a.bean());
                System.out.println(
                    "+ got in: " + a.name());
            }
        }
    }

    public static void main(String[] args) {
        start("nothing of yours");
        start("your DataSource + @EnableWebMvc",
            "DataSource", "WebMvcConfigurationSupport");
    }
}
```

```output
== nothing of yours
+ got in: Jackson
+ got in: DataSource
+ got in: WebMvc
== your DataSource + @EnableWebMvc
+ got in: Jackson
- backed off: DataSource found your DataSource
- backed off: WebMvc found your WebMvcConfigurationSupport
```

```notes
9 = "@EnableWebMvc registers a WebMvcConfigurationSupport: that is what the condition finds."
14 = "This is the DeferredImportSelector: the user's beans are already in the set when each auto-configuration is evaluated."
```

```panel
kind = "flow"
title = "The path of each auto-configuration"
steps = [
  "your @Configuration",
  ".imports of each jar",
  "conditions",
  "Boot beans that remain",
]
```

# Customize without pulling out

- If I declare a bean of the same type, Boot's backs off and its properties (spring.jackson.*) no longer apply to mine.
- To customize without replacing, I use the customizer or a WebMvcConfigurer. To remove a whole auto-configuration, exclude.
- @EnableWebMvc turns off Boot's whole MVC: static resources, converters and spring.mvc.*.

## ideia.md

```md
# Customizing is not replacing
- The back-off takes the **properties** with it.
- The **customizer** adjusts Boot's object and keeps the properties.
- **exclude** removes everything: `@SpringBootApplication(exclude=...)` or `spring.autoconfigure.exclude`.
- In Boot 4 (Jackson 3) the bean that replaces is `JsonMapper`, not `ObjectMapper`.
```

```notes
5 = "Declaring an ObjectMapper no longer replaces anything: MVC goes on with Boot's JsonMapper."
```

```panel
kind = "table"
title = "I want... / I do"
header = ["I want", "I do"]
rows = [
  ["to customize the JSON", "`JsonMapperBuilderCustomizer`"],
  ["to add an interceptor", "`WebMvcConfigurer`, WITHOUT `@EnableWebMvc`"],
  ["to customize the executor or Tomcat", "`ThreadPoolTaskExecutorCustomizer`, `TomcatConnectorCustomizer`"],
  ["to swap the whole object", "a `@Bean` of yours: you configure everything in it"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## BackOff.java

```java
import java.util.Map;
import org.springframework.boot.jackson.autoconfigure.*;
import org.springframework.context.annotation.*;
import org.springframework.core.env.MapPropertySource;
import tools.jackson.databind.json.JsonMapper;

public class BackOff {
    record Order(String customerName) {}
    static boolean customized;

    @Configuration
    static class YourMapper {
        @Bean JsonMapper jsonMapper() {
            return JsonMapper.builder().build();
        }
    }

    @Configuration
    static class YourCustomizer {
        @Bean JsonMapperBuilderCustomizer c() {
            return b -> customized = true;
        }
    }

    static AnnotationConfigApplicationContext c() {
        var x = new AnnotationConfigApplicationContext();
        var props = Map.<String, Object>of(
            "spring.jackson.property-naming-strategy",
            "SNAKE_CASE");
        var source = new MapPropertySource("yml", props);
        x.getEnvironment().getPropertySources()
            .addFirst(source);
        return x;
    }

    static void start(String name, Class<?>... yours) {
        customized = false;
        try (var ctx = c()) {
            for (var s : yours) ctx.register(s);
            ctx.register(JacksonAutoConfiguration.class);
            ctx.refresh();
            var mapper = ctx.getBean(JsonMapper.class);
            var json = mapper.writeValueAsString(
                new Order("Ana"));
            System.out.println(name + json + (customized
                ? " + customizer ran" : ""));
        }
    }

    public static void main(String[] args) {
        start("nothing:    ");
        start("your @Bean: ", YourMapper.class);
        start("customizer: ", YourCustomizer.class);
    }
}
```

```output
nothing:    {"customer_name":"Ana"}
your @Bean: {"customerName":"Ana"}
customizer: {"customer_name":"Ana"} + customizer ran
```

```notes
13 = "Boot's builder, which applies spring.jackson.*, never runs: this scenario comes out in camelCase."
21 = "It works on Boot's builder: the property still applies."
```

# Read the report before guessing

- Bean missing or left over: I start with --debug or open /actuator/conditions and read Positive and Negative matches.
- If the auto-configuration is not even listed, it was never a candidate: in Boot 4 the module is missing, so I use the starter.
- A true condition does not guarantee a working bean: the creation error comes in the APPLICATION FAILED TO START block.

## ideia.md

```md
# Three states in the report
- `--debug` (or `debug=true`) prints the conditions report. `/actuator/conditions` gives the same.
- **Positive**: got in. **Negative**: blocked, with the condition. **Absent**: never a candidate.
- Boot 4 is modular: `spring-boot-flyway`, `spring-boot-jdbc`, `spring-boot-jackson`, each with its own `.imports`. A third-party library alone turns nothing on: use the starter.
The condition does not build the bean.
```

```notes
2 = "The endpoint must be in the exposure list: do not expose it on the public port."
4 = "Other names that changed: starter-web became starter-webmvc, starter-aop became starter-aspectj."
```

```panel
kind = "text"
title = "The real report"
caption = "Each line gives the condition and the class that decided."
lines = [
  "**Positive matches:**",
  "`DataSourceAutoConfiguration matched:` `@ConditionalOnClass found required classes ...`",
  "**Negative matches:**",
  "`FlywayAutoConfiguration:` `Did not match:` `@ConditionalOnClass did not find required class 'org.flywaydb.core.Flyway'`",
]
```

## incidente-flyway.log

{{quiz:c3-incident-1}}

## incidente-datasource.log

{{quiz:c3-incident-2}}

# From main() to traffic

- run builds the Environment, creates the context, does the refresh, runs the runners and only then declares the application ready.
- An event from before the context does not reach a @Component: I register the listener with addListeners.
- Readiness only becomes ACCEPTING_TRAFFIC after the runners. The startup probe must tolerate the warm-up.

## ideia.md

```md
# The fixed sequence of run
- The server is created **in the middle of the refresh** and only opens the port at the end, after all singletons.
- Events from before the context go to the list of the `SpringApplication` itself.
- **Readiness** only becomes ACCEPTING_TRAFFIC after the runners.
- Kubernetes restarts the pod when the liveness probe fails. The **startup probe** gives a startup deadline: until it passes, liveness is not even tested.
- `spring.main.lazy-initialization=true` makes every bean lazy: each one is only born, and resolves its `@Value`, when someone asks for it. Startup gets shorter, and the configuration error moves to later with it.
```

```notes
3 = "@EventListener in a @Component for these events compiles and never fires."
4 = "Liveness CORRECT comes out before the runners, together with ApplicationStartedEvent."
```

```panel
kind = "flow"
title = "The run"
caption = "An exception at any step: ApplicationFailedEvent, a failure analyzer explains, the context is closed (@PreDestroy, pool closed) and the process exits with a non-zero code."
steps = [
  "Environment ready",
  "context created",
  "refresh",
  "Started",
  "runners",
  "Ready",
]
```

## Startup.java

```java
import java.util.Map;
import org.springframework.boot.*;
import org.springframework.boot.availability.*;
import org.springframework.boot.context.event.*;
import org.springframework.context.annotation.*;
import org.springframework.context.event.EventListener;

public class Startup {
    static void p(String s) { System.out.println(s); }

    static class Listener {
        @EventListener
        void environment(
                ApplicationEnvironmentPreparedEvent e) {
            p("bean: environment ready");
        }
        @EventListener
        void state(AvailabilityChangeEvent<?> e) {
            var s = e.getState();
            var ok = s == LivenessState.CORRECT
                || s == ReadinessState.ACCEPTING_TRAFFIC;
            if (ok) p("bean: "
                + s.getClass().getSimpleName() + " " + s);
        }
    }

    @Configuration
    static class Config {
        @Bean Listener listener() { return new Listener(); }
        @Bean ApplicationRunner runner() {
            return a -> p("runner: warming up cache");
        }
    }

    public static void main(String[] args) {
        var app = new SpringApplication(Config.class);
        app.setWebApplicationType(
            WebApplicationType.NONE);
        app.setBannerMode(Banner.Mode.OFF);
        app.setDefaultProperties(
            Map.of("logging.level.root", "WARN"));
        app.addListeners(
            (ApplicationEnvironmentPreparedEvent e) ->
                p("early: environment ready"));
        app.run(args).close();
    }
}
```

```output
early: environment ready
bean: LivenessState CORRECT
runner: warming up cache
bean: ReadinessState ACCEPTING_TRAFFIC
```

```notes
13 = "Notice: it does not show up in the output. The bean did not exist when the event went out."
42 = "Only this listener, registered in the SpringApplication's list, receives the early event."
```

## incidente-probe.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- With two DataSources and no @Primary, Boot's JdbcTemplate, JdbcClient and transaction manager back off.
- The executable jar has JarLauncher as Main-Class. In the container I extract it in layers, so a commit only re-sends the application layer.
- after and before order the registration of definitions between auto-configurations, not the creation of beans.

## incidente-dois-bancos.log

{{quiz:c5-incident-1}}

## incidente-imagem.log

{{quiz:c5-incident-2}}
