+++
title = "I/O, dates, regex and annotations"
npc = "Mr. Licínio Telégrafo"
hello = [
  "Coffee station, the village telegraph. Come on in.",
  "Pulses arrive here, not letters. And train times, each on its own city's clock.",
]
after = "Write it on the single clock, convert only to tell the passenger."

[techniques.instant-utc]
name = "Store the Instant"
desc = "Store the moment as Instant or timestamptz and convert to the time zone only for display."

[techniques.unambiguous-regex]
name = "Unambiguous regex"
desc = "Each character consumed in one way only, plus a size limit on the input, prevents ReDoS."

[techniques.runtime-retention]
name = "RUNTIME retention"
desc = "An annotation read by a framework needs @Retention(RUNTIME); the CLASS default vanishes from reflection."
+++

# The exact moment, time zone only at the edge

- Instant is the exact moment. LocalDateTime is just a wall clock: the same 12:00 becomes 15:00Z in São Paulo and 16:00Z in New York.
- I store Instant in Java and timestamptz in PostgreSQL, send ISO-8601 with offset and convert to ZoneId only at the edge.
- A due date is a LocalDate plus the business time zone. "Now" comes from an injected Clock, and the test freezes it with Clock.fixed.

## ideia.md

```md
# The pilot writes on a single clock
- The pilot writes everything on a single clock and converts only to tell the passengers.
- **Instant** is the exact moment, in **UTC** (Coordinated Universal Time). It is what you store and compare.
- **LocalDateTime** is just the wall clock: it does not say when something happened.
- In **JSON** (JavaScript Object Notation), send text in the **ISO** (International Organization for Standardization) 8601 format, with offset.
- The time zone (`ZoneId`) comes in only at the edge: display, or a calendar rule.
```

```notes
3 = "PostgreSQL's `timestamptz` stores only the instant: it converts to UTC, drops the received offset and returns it in the session's time zone."
```

```panel
kind = "table"
title = "Which type to use"
header = ["Type", "Use for"]
rows = [
  ["`Instant`", "when something happened"],
  ["`OffsetDateTime`", "JSON and reading `timestamptz`"],
  ["`ZonedDateTime`", "calendar math"],
  ["`LocalDate`", "birthday, due date"],
  ["`LocalDateTime`", "almost never for storing"],
]
```

## Moment.java

```java
import java.time.*;

public class Moment {
    static final ZoneId SP =
        ZoneId.of("America/Sao_Paulo");
    static final ZoneId NY =
        ZoneId.of("America/New_York");

    public static void main(String[] args) {
        // store the exact moment: Instant, in UTC
        Instant pix =
            Instant.parse("2026-03-08T12:00:00Z");
        System.out.println("in SP: "
            + pix.atZone(SP).toLocalTime());
        System.out.println("in NY: "
            + pix.atZone(NY).toLocalTime());

        // wall clock: the reader picks the time zone
        var noon =
            LocalDateTime.of(2026, 3, 8, 12, 0);
        System.out.println("12:00 in SP: "
            + noon.atZone(SP).toInstant());
        System.out.println("12:00 in NY: "
            + noon.atZone(NY).toInstant());
    }
}
```

```output
in SP: 09:00
in NY: 08:00
12:00 in SP: 2026-03-08T15:00:00Z
12:00 in NY: 2026-03-08T16:00:00Z
```

```notes
20 = "Same text, two moments: the reader picks the time zone."
```

## incidente-boleto.log

{{quiz:c1-incident-1}}

## DueDate.java

```java
import java.time.*;

public class DueDate {
    static final ZoneId SP =
        ZoneId.of("America/Sao_Paulo");

    static String status(LocalDate today, LocalDate d) {
        return today.isAfter(d) ? "overdue" : "on time";
    }

    public static void main(String[] args) {
        LocalDate due = LocalDate.of(2026, 3, 9);
        // in the test, time stands still: 21:30 on the 9th in SP
        Clock clock = Clock.fixed(
            Instant.parse("2026-03-10T00:30:00Z"),
            ZoneOffset.UTC);

        LocalDate todayUtc = LocalDate.now(clock);
        LocalDate todaySp =
            LocalDate.now(clock.withZone(SP));
        System.out.println("in UTC: "
            + status(todayUtc, due));
        System.out.println("in São Paulo: "
            + status(todaySp, due));
    }
}
```

```output
in UTC: overdue
in São Paulo: on time
```

```notes
14 = "In Spring, a `@Bean Clock`. In the test, `Clock.fixed` freezes time."
20 = "`Instant.now()` scattered through the code makes this test impossible."
```

# The day with 23 hours

- With daylight saving time, one local hour vanishes and another repeats. java.time throws no error: it pushes forward in the gap and picks the earlier offset in the overlap.
- `plusDays(1)` keeps the local clock; `plus(Duration.ofDays(1))` adds exactly 24 h. Calendar is `plusDays` or `Period`; a timeout is `Duration`.
- A job on local time gets an explicit time zone, avoids the change window and is idempotent by business date.

## ideia.md

```md
# One hour vanishes, another repeats
- With daylight saving time, one local hour does not exist (the **gap**) and another happens twice (the **overlap**).
- java.time throws no error: in the gap it pushes forward by the gap's length, and in the overlap it picks the earlier offset.
- `plusDays(1)` keeps the local clock. `plus(Duration.ofDays(1))` adds exactly 24 h.
- A monthly fee and "tomorrow at the same time" are calendar. Timeout and TTL are `Duration`.
- `@Scheduled` without `zone` uses the server's time zone, and 02:30 may not exist or may repeat. Set the `zone`, avoid the change window and make the job **idempotent** by business date: running twice breaks nothing.
```

```notes
2 = "Brazil has had no daylight saving time since 2019, but customers, partners and servers may be elsewhere. The rule is set by decree: the time zone database changes."
```

```panel
kind = "flow"
title = "New York, 03/08/2026"
steps = [
  "01:59 -05:00",
  "03:00 -04:00",
  "02:30",
]
```

```panel
kind = "flow"
title = "New York, 11/01/2026"
steps = [
  "01:30 -04:00",
  "01:30 -05:00",
]
```

## Telegraph.java

```java
import java.time.*;

public class Telegraph {
    static final ZoneId NY =
        ZoneId.of("America/New_York");

    static ZonedDateTime at(int m, int d, int h, int mi) {
        var local = LocalDateTime.of(2026, m, d, h, mi);
        return ZonedDateTime.of(local, NY);
    }

    public static void main(String[] args) {
        // gap: 02:30 does not exist in NY on this day
        var gap = at(3, 8, 2, 30);
        System.out.println("02:30 becomes "
            + gap.toLocalTime());

        // overlap: 01:30 happens twice
        var dup = at(11, 1, 1, 30);
        System.out.println("01:30: " + dup.getOffset()
            + " and " + dup.withLaterOffsetAtOverlap()
                .getOffset());

        // one calendar day versus exactly 24 h
        var sat = at(3, 7, 9, 0);
        System.out.println("plusDays(1):  "
            + sat.plusDays(1).toLocalTime());
        System.out.println("Duration 24h: "
            + sat.plus(Duration.ofDays(1)).toLocalTime());
        System.out.println("hours until Sunday 09:00: "
            + Duration.between(sat, sat.plusDays(1))
                .toHours());
    }
}
```

```output
02:30 becomes 03:30
01:30: -04:00 and -05:00
plusDays(1):  09:00
Duration 24h: 10:00
hours until Sunday 09:00: 23
```

```notes
31 = "This Sunday has 23 hours."
```

## incidente-lembrete.log

{{quiz:c2-incident-1}}

# The regex that locks the thread

- The engine goes back. On an ambiguous regex, input that fails at the end forces 2^(n-1) paths: each letter doubles the time.
- It is ReDoS: 27 characters pin a thread at 100% CPU. I fix it with an unambiguous regex and a size limit before the match.
- `Pattern` is costly to compile and immutable: `static final`. The `Matcher` is per use. `String.matches` compiles on every call.

## ideia.md

```md
# The word search with free cuts
- If the rule lets you cut the sequence into pieces of any size, 4 letters have 8 cuts and 26 letters have 33 million.
- The engine **goes back** (backtracking). On an ambiguous regex, input that fails at the end forces it to try every path.
- It is **ReDoS** (Regular Expression Denial of Service): 27 characters pin a thread with the **CPU** (Central Processing Unit) at 100%.
- Fix: an unambiguous regex and a size limit before the match.
```

```notes
3 = "Since JDK (Java Development Kit) 9, the classic (a+)+$ no longer explodes. A {1,64} limit or a backreference turns the protection off."
```

```panel
kind = "bars"
title = "Measured on JDK 21 (Apple M4 Pro)"
caption = "Doubles with each letter. The unambiguous regex takes 2 ms with 100,000 letters."
unit = "ms"
items = [
  { label = "16 letters", value = 3.0, color = "ok" },
  { label = "18 letters", value = 7.0, color = "ok" },
  { label = "20 letters", value = 21.0, color = "num" },
  { label = "22 letters", value = 83.0, color = "num" },
  { label = "24 letters", value = 346.0, color = "erro" },
  { label = "26 letters", value = 1325.0, color = "erro", text = "1,325" },
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## CatastrophicRegex.java

```java
import java.util.regex.Pattern;

public class CatastrophicRegex {
    // ambiguous: the {1,64} turns off the JDK protection
    static final Pattern BAD = Pattern.compile(
        "^([a-z0-9]+[._-]?){1,64}@[a-z]+\\.com$");

    // unambiguous: each letter has a single path
    static final Pattern GOOD = Pattern.compile(
        "^[a-z0-9]+(?:[._-][a-z0-9]+)*@[a-z]+\\.com$");

    static long ms(Pattern p, String input) {
        long start = System.nanoTime();
        p.matcher(input).matches();
        return (System.nanoTime() - start) / 1_000_000;
    }

    public static void main(String[] args) {
        String ok = "ana.souza@bank.com";
        System.out.println(BAD.matcher(ok).matches()
            + " " + GOOD.matcher(ok).matches());

        long bad = ms(BAD, "a".repeat(26) + "!");
        long good = ms(GOOD, "a".repeat(100_000) + "!");
        var b = bad > 200
            ? "slow (> 200 ms)" : "fast";
        var g = good < 100
            ? "fast (< 100 ms)" : "slow";
        System.out.println("bad, 26 letters + !: " + b);
        System.out.println("good, 100k + !: " + g);
    }
}
```

```output
true true
bad, 26 letters + !: slow (> 200 ms)
good, 100k + !: fast (< 100 ms)
```

```notes
5 = "Compiling the regex is costly, and the finished `Pattern` is immutable: one serves every thread. The `Matcher` keeps the match state: one per use."
10 = "A separator must be followed by a letter: only one way to slice."
```

## incidente-cadastro.log

{{quiz:c3-incident-1}}

# An annotation is a label: someone has to read it

- An annotation is metadata and runs nothing: the code that reads it does the work.
- `@Retention`: SOURCE stays in the source code, CLASS (the default) goes into the .class but reflection cannot see it, RUNTIME reaches execution. Spring, JPA and Jackson read RUNTIME.
- Spring reads once at startup and adds a proxy. A custom annotation without RUNTIME never fires, and gives no error.

## ideia.md

```md
# The "fragile" label on the box
- An annotation is metadata: it runs nothing. Someone has to read it.
- The label only counts if the loader reads it. Torn off before the box leaves the warehouse, he never finds out.
- `@Retention` says how far it gets. RUNTIME is what Spring, **JPA** (Jakarta Persistence API) and Jackson read.
- Spring scans at startup, registers beans, maps routes and puts a proxy on `@Transactional`.
```

```notes
5 = "Reflection is slow and bypasses the compiler: that is why the framework scans once at startup and keeps the result."
```

```panel
kind = "table"
title = "The three retentions"
header = ["Retention", "Who reads it", "Example"]
rows = [
  ["SOURCE", "compiler and processors", "`@Override`, Lombok"],
  ["CLASS (default)", "bytecode tools", "almost never what you want"],
  ["RUNTIME", "reflection, at run time", "`@Transactional`, `@Entity`"],
]
```

## Annotations.java

```java
import java.lang.annotation.*;
import java.lang.reflect.Method;
import java.util.*;

public class Annotations {
    // RUNTIME: reaches execution, as in Spring
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.METHOD)
    @interface Audit { String action(); }

    // CLASS (the default): goes into the .class, but
    // reflection cannot see it
    @Retention(RetentionPolicy.CLASS)
    @Target(ElementType.METHOD)
    @interface BytecodeOnly {}

    public static class PixService {
        @Audit(action = "PIX_SENT")
        public String send(String key) {
            return "pix sent to " + key;
        }

        @BytecodeOnly
        public String lookup(String key) {
            return "key " + key + " active";
        }
    }

    public static void main(String[] args)
            throws Exception {
        var service = new PixService();
        var ms = PixService.class.getDeclaredMethods();
        Arrays.sort(ms,
            Comparator.comparing(Method::getName));
        for (Method m : ms) {
            var a = m.getAnnotation(Audit.class);
            boolean only =
                m.isAnnotationPresent(BytecodeOnly.class);
            System.out.println(m.getName()
                + ": @Audit? " + (a != null)
                + ", @BytecodeOnly? " + only);
            if (a != null) {
                System.out.println("  > " + a.action());
                Object r = m.invoke(service, "ana");
                System.out.println("  = " + r);
            }
        }
    }
}
```

```output
lookup: @Audit? false, @BytecodeOnly? false
send: @Audit? true, @BytecodeOnly? false
  > PIX_SENT
  = pix sent to ana
```

```notes
7 = "Without this line, CLASS applies."
36 = "This is all a framework does: ask."
44 = "Spring wraps it in a proxy instead of calling through reflection every time."
```

# Bytes are not text

- Files and the network deliver bytes. The charset is the table, and the bytes do not say which one to use: I always pass `StandardCharsets.UTF_8`.
- The wrong table almost works: ASCII comes out the same, and only the accents turn into garbage (ConceiÃ§Ã£o).
- `Files.lines`, `list` and `walk` hold the file open: always in try-with-resources, or else "Too many open files".

## ideia.md

```md
# The telegraphist and the pulse code
- **I/O** (Input/Output): `InputStream` and `OutputStream` move bytes. `Reader` and `Writer` move characters and need a charset.
- The bytes do not say which table to use. Always pass `StandardCharsets.UTF_8`.
- The wrong table almost works: **ASCII** (American Standard Code for Information Interchange) comes out the same, and only the accents turn into garbage.
- Since Java 18, the default is **UTF** (Unicode Transformation Format) 8, through **JEP** (JDK Enhancement Proposal) 400. Partners may use ISO-8859-1.
```

```notes
5 = "Before Java 18, the default depended on the system: the same code read correctly on Linux and wrongly on Windows."
```

## Bytes.java

```java
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.Locale;
import java.util.stream.Stream;

public class Bytes {
    public static void main(String[] args)
            throws Exception {
        var utf8 = StandardCharsets.UTF_8;
        var csv = Files.createTempFile("orders", ".csv");
        Files.writeString(csv, "id;customer;amount\n"
            + "1;Ana;120.50\n2;João;80.00\n"
            + "3;Conceição;42.10\n", utf8);

        try (Stream<String> lines =
                Files.lines(csv, utf8)) {
            double total = lines.skip(1).mapToDouble(
                l -> Double.parseDouble(l.split(";")[2]))
                .sum();
            System.out.printf(Locale.ROOT,
                "total: %.2f (%d bytes)%n",
                total, Files.size(csv));
        }
        Files.delete(csv);

        String name = "Conceição";
        byte[] bytes = name.getBytes(utf8);
        System.out.println(name.length() + " characters, "
            + bytes.length + " bytes in UTF-8");
        var iso = StandardCharsets.ISO_8859_1;
        System.out.println("as ISO-8859-1: "
            + new String(bytes, iso));
    }
}
```

```output
total: 242.60 (66 bytes)
9 characters, 11 bytes in UTF-8
as ISO-8859-1: ConceiÃ§Ã£o
```

```notes
15 = "`Files.lines` reads on demand and holds the file open: it needs the try."
32 = "The ç becomes 2 bytes in UTF-8. The wrong table shows each byte as a letter."
```

## incidente-conciliacao.log

{{quiz:c5-incident-1}}

# Deeper: dates at the boundary and a hardened regex

- An Instant coming out as a number in JSON is almost always a custom `@Bean ObjectMapper` that replaced Boot's. Customize Boot's.
- A `timestamp` column without time zone: the JDBC conversion uses the JVM's time zone, and two pods store the same Instant 3 h apart.
- Possessive and atomic cut the explosion, but change the meaning: I use them where I never need to go back.

## incidente-jackson.log

{{quiz:c6-incident-1}}

## incidente-dois-pods.log

{{quiz:c6-incident-2}}

## regex-blindada.md

```md
# Extra defenses against the explosion
- **Possessive** (`a++`) and **atomic** (`(?>...)`) forbid the engine from giving back what it consumed.
- But they change the meaning: `[a-z]++a` never matches, because the final `a` was already swallowed.
- The `Matcher` does not stop on interruption. Test with malicious input: many valid ones and one invalid at the end.
```

```notes
4 = "A production trick: a `CharSequence` that checks a deadline in `charAt` and throws, to cut off a third-party regex."
```

```panel
kind = "table"
title = "From the cheapest defense to the most expensive"
header = ["Defense", "Cost"]
rows = [
  ["Limit the size", "almost none"],
  ["Rewrite without ambiguity", "thinking about the regex"],
  ["Possessive or atomic", "changes the meaning"],
  ["Test with malicious input", "one more test"],
]
```
