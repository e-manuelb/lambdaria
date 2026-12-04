+++
title = "Configuration, profiles and Actuator"
npc = "Mr. Policarpo Regador"
hello = [
  "Water comes from everywhere: rain, hose, well.",
  "When two sources soak the same flowerbed, I know which one is in charge.",
]
after = "Before you blame the YAML, ask /actuator/env where the water came from."

[techniques.strongest-source-wins]
name = "The strongest source wins"
desc = "Argument, -D and environment variable beat any file; a profile only breaks ties between files, and the last active one wins."

[techniques.typed-properties]
name = "Typed and validated properties"
desc = "@ConfigurationProperties with @Validated on a record: a wrong or missing value stops startup, with no silent default."

[techniques.internal-actuator-port]
name = "Actuator on an internal port"
desc = "Expose endpoints one by one, on a management.server.port outside the load balancer and with Spring Security, never include \"*\"."
+++

# Who decides the value

- The Environment is an ordered list of sources: for each key, the first one that defines it wins.
- From strongest to weakest: -- argument, -D property, environment variable, and only then the files. A profile only breaks ties between files.
- A production value different from the YAML? I ask /actuator/env/<key> which source won.

## ideia.md

```md
# Who decides the value
- The **Environment** is an ordered list: the first source that defines the key wins.
- Order: `--` argument, then `-D` (a **JVM** system property, Java Virtual Machine), then environment variable, and only then the **YAML** files (YAML Ain't Markup Language).
- Between files, **outside the jar beats inside**, and the profile file beats the base one.
- Between active profiles, the **last in the list** wins.
```

```notes
3 = "The order is by KIND of source, not by specificity: the prod profile is not stronger than a variable."
5 = "With prod,eu the eu one wins. Swapping to eu,prod flips it, and that already broke a deploy for someone who reordered the variable."
```

```panel
kind = "flow"
title = "From strongest to weakest"
caption = "The full order has more items; these are the everyday ones."
steps = [
  "--pix.timeout=1s",
  "-Dpix.timeout=9s",
  "PIX_TIMEOUT=2s",
  "./config/application.yml",
  "application-prod.yml",
  "application.yml",
]
```

## Sources.java

```java
import java.util.List;
import java.util.Map;

public class Sources {
    record Source(String name,
                  Map<String, String> v) {}

    // PIX_DAILYLIMIT -> pix.dailylimit
    static String fromEnv(String name) {
        return name.toLowerCase().replace('_', '.');
    }

    public static void main(String[] args) {
        String env = fromEnv("PIX_TIMEOUT");
        // from strongest to weakest
        var sources = List.of(
            new Source("-- argument", Map.of()),
            new Source("system -D", Map.of()),
            new Source("environment variable",
                Map.of(env, "2s")),
            new Source("application-prod.yml",
                Map.of("pix.timeout", "3s")),
            new Source("application.yml",
                Map.of("pix.timeout", "5s")));

        boolean won = false;
        for (Source s : sources) {
            String val = s.v().get("pix.timeout");
            if (val == null) continue;
            System.out.println((won
                ? "shadowed  " : "WINS      ")
                + val + " <- " + s.name());
            won = true;
        }
    }
}
```

```output
WINS      2s <- environment variable
shadowed  3s <- application-prod.yml
shadowed  5s <- application.yml
```

```notes
9 = "Simplified: Spring's binder also drops hyphens, which is why PIX_DAILYLIMIT matches daily-limit (ch. 3)."
19 = "In Spring, this source is called systemEnvironment. The -D one is called systemProperties."
```

## incidente-env.log

{{quiz:c1-incident-1}}

# A profile is a local kit, not an environment

- A profile switches on application-<profile>.yml files, documents with on-profile and beans with @Profile.
- It is for development and test differences: a local database, SQL in the console, a fake client.
- One profile per environment with URL and password is an anti-pattern. The same artifact runs everywhere, and the environment brings what changes.

## ideia.md

```md
# The profile switches on a kit
- A profile switches on a file, a YAML document with `spring.config.activate.on-profile` or a `@Profile`.
- It is for local work and tests: database in Docker, **SQL** (Structured Query Language) in the console, fake client.
- Anti-pattern: `application-hml.yml` and `application-prod.yml` with real values.
- The same jar runs in every environment. The environment variable already beats the file: use that to your advantage.
```

```notes
2 = "spring.profiles.group gathers several under one name: local turns on local-db and sql-log at once."
```

```panel
kind = "table"
title = "What a profile is for, and what it is not"
header = ["For", "Not for"]
rows = [
  ["local database in Docker", "**URL** (Uniform Resource Locator) of the production database"],
  ["SQL in your machine's console", "the password of any environment"],
  ["fake **PSP** (Payment Service Provider) client with `@Profile(\"local\")`", "one file per environment that the jar loads"],
]
```

## armadilha.yml

{{quiz:c2-trap-1}}

# Typed and validated properties

- @ConfigurationProperties binds a prefix to a typed record: Duration accepts 5s and 500ms.
- With @Validated, a missing or invalid value stops startup: the deploy halts at the canary, not at 3 a.m.
- @Value with a wrong key and a default value falls back to the default silently. Relaxed binding: daily-limit, dailyLimit, PIX_DAILYLIMIT.

## ideia.md

```md
# Typed properties
- `@Value` scatters string keys across the code.
- `@ConfigurationProperties("pix")` on a **record** binds the whole prefix and converts `Duration` and lists.
- With `@Validated`, **failing at startup is good**.
- **Relaxed binding**: the same key can be written four ways.
```

```notes
3 = "Register it with @ConfigurationPropertiesScan on the main class. The record arrives ready through constructor injection."
```

```panel
kind = "table"
title = "How to write pix.daily-limit"
header = ["Where", "How"]
rows = [
  ["application.yml", "`pix.daily-limit`"],
  ["Java", "`dailyLimit`"],
  ["environment variable", "`PIX_DAILYLIMIT`"],
  ["list via variable", "`PIX_KEYS_0_` for `pix.keys[0]`"],
]
```

## Binding.java

```java
import java.time.Duration;
import java.util.Map;
import org.springframework.boot.context.properties.bind.*;
import org.springframework.core.env.*;

public class Binding {
    record PixProps(Duration timeout, int dailyLimit) {}

    static void bind(String timeout) {
        var source = new SystemEnvironmentPropertySource(
            "systemEnvironment", Map.of(
                "PIX_TIMEOUT", timeout,
                "PIX_DAILYLIMIT", "50"));
        var env = new StandardEnvironment();
        env.getPropertySources().addFirst(source);
        try {
            var p = Binder.get(env)
                .bind("pix", PixProps.class).get();
            System.out.println("timeout=" + p.timeout()
                + " dailyLimit=" + p.dailyLimit());
        } catch (Exception e) {
            Throwable c = e;
            while (c.getCause() != null) c = c.getCause();
            var msg = c.getMessage();
            System.out.println("failed: " + msg);
        }
    }

    public static void main(String[] args) {
        bind("500ms");
        bind("abc");
    }
}
```

```output
timeout=PT0.5S dailyLimit=50
failed: 'abc' is not a valid duration
```

```notes
17 = "It is the same Binder that Boot uses for @ConfigurationProperties."
21 = "In the application, this becomes APPLICATION FAILED TO START, with the source that brought the value."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Actuator: the right health, a closed port

- /actuator/health aggregates indicators. The liveness and readiness groups become Kubernetes probes.
- Liveness asks "am I stuck, restart me?" and only looks at internal state. Readiness asks "can I take traffic?" and may include the database.
- Over HTTP only health is exposed by default. I list endpoints one by one, use an internal port with Security and never include "*".

## ideia.md

```md
# The right health, a closed port
- **health** aggregates indicators. The `liveness` and `readiness` groups are the probes.
- Liveness failed: Kubernetes **restarts**. Readiness failed: it **takes it out of the Service**.
- The database in liveness turns a database outage into a restart of every pod at once.
- Metrics come out at `/actuator/prometheus`, via Micrometer.
- Safe exposure: explicit list, its own port and Security.
```

```notes
2 = "A custom HealthIndicator must be cheap and have a short timeout: health is called every few seconds."
3 = "Outside Kubernetes, turn it on with management.endpoint.health.probes.enabled=true."
```

```panel
kind = "table"
title = "What each endpoint risks"
header = ["Endpoint", "Exposed by default?", "Risk"]
rows = [
  ["`health`", "yes", "details only with show-details"],
  ["`info`, `metrics`, `prometheus`", "no", "safe on the internal network"],
  ["`env`, `configprops`", "no", "values masked, but they map the sources"],
  ["`loggers`", "no", "a POST changes the log level at runtime"],
  ["`heapdump`", "no", "the heap holds passwords and tokens"],
]
```

## incidente-liveness.log

{{quiz:c4-incident-1}}

## armadilha.yml

{{quiz:c4-trap-1}}

# Deeper: what the interviewer digs into

- A -D hidden in JAVA_TOOL_OPTIONS beats the file, and the JVM warns with "Picked up" at launch.
- @PropertySource loses to application.yml and comes in too late for logging.*. An environment variable is copied when the process is born.
- spring.config.import brings in secrets. A required secret goes without optional:. Since Boot 3.4, exposure and access are separate layers.

## incidente-tool-options.log

{{quiz:c5-incident-1}}

## segredos.md

```md
# Secrets come from outside
- `spring.config.import` brings in configuration from somewhere else.
- `configtree:/etc/secrets/`: the file name is the key and the content is the value. It fits a mounted Kubernetes Secret.
- `vault://` and `aws-parameterstore:` come from Spring Cloud. AWS is Amazon Web Services.
- With `optional:`, a missing location passes. Without it, `ConfigDataLocationNotFoundException` stops startup.
- An environment variable is copied into the process when it is born. After that, nothing outside changes it.
```

```panel
kind = "list"
title = "Where @PropertySource sits"
items = [
  "below application.yml",
  "above only the default properties",
  "read at context refresh, too late for `logging.*`",
]
```

```panel
kind = "table"
title = "Actuator: separate layers (Boot 3.4+)"
header = ["Key", "Decides"]
rows = [
  ["`management.endpoints.web.exposure.include`", "whether the endpoint shows up over HTTP"],
  ["`management.endpoint.<id>.access`", "`none`, `read-only` (no write operations) or `unrestricted`"],
  ["`management.endpoint.<id>.enabled`", "old model, replaced by access"],
]
```

## armadilha.yml

{{quiz:c5-trap-1}}
