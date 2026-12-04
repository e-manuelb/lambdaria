+++
title = "Spring MVC inside"
npc = "Florist Jacinta"
hello = [
  "Every bouquet goes across the same bench, always in the same order.",
  "If the customer wants a wrapping paper I don't have, better to know before I cut the flowers.",
]
after = "Turn away at the door what you can't deliver. A cut flower doesn't go back on the stem."

[techniques.consumes-produces]
name = "consumes and produces on the route"
desc = "Declare consumes and produces on the write route: the 415 or the 406 comes from the HandlerMapping, before the method and the INSERT."

[techniques.filter-error]
name = "Filter error outside the advice"
desc = "An exception thrown in a filter never reaches the @ControllerAdvice; handle it and respond in the filter itself, as the ExceptionTranslationFilter does."

[techniques.route-interceptor]
name = "Interceptor for a route rule"
desc = "A rule that depends on the endpoint goes in a HandlerInterceptor, which receives the HandlerMethod; the filter doesn't know which method will run."
+++

# The fixed path of a request

- One Tomcat thread carries the request from start to finish: filters, DispatcherServlet, mapping, preHandle, arguments, validation, my method, output converter, postHandle, afterCompletion.
- Unreadable JSON (400), a Content-Type with no converter (415) and validation (400) stop before my method.
- Without produces, the 406 only comes out at the write, after the INSERT. With consumes and produces on the route, the HandlerMapping refuses before anything else.

## ideia.md

```md
# One thread carries the request to the end
- One Tomcat thread holds the **HTTP** (Hypertext Transfer Protocol) request from the start to the response, in **MVC** (Model-View-Controller).
- There is a single servlet, the **DispatcherServlet** (front controller): it delegates to strategy beans.
- The **HandlerMapping** finds the method. The **HandlerAdapter** resolves the arguments and calls it.
- The body, in **JSON** (JavaScript Object Notation), is only read when the `@RequestBody` is resolved.
- Without `produces`, the `Accept` (for example **XML**, Extensible Markup Language) is only looked at **when the response is written**. With `produces`, and `consumes` for the `Content-Type`, the HandlerMapping already refuses earlier, with 406 or 415.
```

```panel
kind = "flow"
title = "The 9 steps and where each error is born"
steps = [
  "Filters",
  "HandlerMapping",
  "preHandle",
  "Arguments and body",
  "Validation",
  "Your method",
  "Output converter",
  "postHandle",
  "afterCompletion",
]
```

## Pipeline.java

```java
import java.util.*;

public class Pipeline {
    static class HttpError extends RuntimeException {
        final int status;
        HttpError(int s) { status = s; }
    }

    static List<String> db = new ArrayList<>();
    static Set<String> ran;

    static String v(String step) {
        return ran.contains(step) ? "yes" : "no";
    }

    static void dispatch(String name, String body,
            String accept, boolean produces) {
        boolean json = accept.contains("json");
        System.out.println("== " + name);
        db.clear();
        ran = new HashSet<>();
        int status = 201;
        try {
            if (produces && !json)       // 2. mapping
                throw new HttpError(406);
            ran.add("preHandle");        // 3
            if (!body.endsWith("}"))     // 4. reads the body
                throw new HttpError(400);
            db.add("order");             // 5. INSERT
            if (!json)                   // 6. writes
                throw new HttpError(406);
            ran.add("postHandle");       // 7
        } catch (HttpError e) {
            status = e.status;
        }
        if (ran.contains("preHandle"))
            ran.add("afterCompletion");
        System.out.println(status + ": preHandle "
            + v("preHandle") + ", postHandle "
            + v("postHandle") + ", afterCompletion "
            + v("afterCompletion"));
        System.out.println("order stored? "
            + (db.isEmpty() ? "no" : "yes"));
    }

    public static void main(String[] args) {
        String ok = "application/json";
        String xml = "application/xml";
        dispatch("all good", "{}", ok, false);
        dispatch("broken JSON", "{", ok, false);
        dispatch("xml, no produces", "{}", xml, false);
        dispatch("xml, with produces", "{}", xml, true);
    }
}
```

```output
== all good
201: preHandle yes, postHandle yes, afterCompletion yes
order stored? yes
== broken JSON
400: preHandle yes, postHandle no, afterCompletion yes
order stored? no
== xml, no produces
406: preHandle yes, postHandle no, afterCompletion yes
order stored? yes
== xml, with produces
406: preHandle no, postHandle no, afterCompletion no
order stored? no
```

```notes
27 = "The body is only read here. Broken JSON stops at step 4, before the method."
30 = "Only here does anyone look at the Accept. Without produces, the INSERT on the line above has already happened."
33 = "The exception became a response: that is why afterCompletion gets ex = null, and postHandle doesn't even run."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Filter, interceptor or advice

- The filter runs before Spring MVC and sees everything, but doesn't know which method will handle the request: correlation, security and HTTP metrics.
- The HandlerInterceptor runs after the mapping and receives the HandlerMethod with its annotations: a rule per endpoint.
- The @ControllerAdvice lives inside the DispatcherServlet: an exception thrown in a filter doesn't go through it and lands in /error.

## ideia.md

```md
# Choose by what each one sees
- From the outermost to the innermost: filter, interceptor, aspect, advice.
- The **filter** sees everything, but doesn't know which method handles the request: correlation **MDC** (Mapped Diagnostic Context), security, metrics.
- The **interceptor** receives the `HandlerMethod`: a rule per endpoint.
- The **aspect** (**AOP**, Aspect-Oriented Programming) doesn't see HTTP and works outside the web too.
- An exception that escapes a filter goes up to Tomcat, which then dispatches to `/error` and only there writes the 500. Until then, the response status is still 200.
```

```notes
5 = "How the proxy works inside is on the JVM island."
```

```panel
kind = "table"
title = "Four places"
header = ["Mechanism", "Where it runs", "Sees", "Good for"]
rows = [
  ["filter", "before the DispatcherServlet", "raw request and response", "correlation, security, metrics"],
  ["interceptor", "after the mapping", "HandlerMethod and annotations", "a rule per endpoint"],
  ["aspect", "around a bean", "methods, not HTTP", "transaction, audit"],
  ["advice", "inside the DispatcherServlet", "the handlers' exceptions", "turning an error into a response"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Who translates the exception

- The handler's exception goes through the HandlerExceptionResolvers in order, and the first one that resolves it wins.
- problemdetails.enabled only covers Spring MVC's own exceptions. Mine need an @ExceptionHandler with ProblemDetail, and a catch-all for Exception.
- @Valid fails with a 400 that doesn't list the fields. @Validated on a @Service throws ConstraintViolationException: 500.

## ideia.md

```md
# The resolver chain
- Order: `@ExceptionHandler` (the controller's, then the advice's), `@ResponseStatus` and the MVC default exceptions.
- `spring.mvc.problemdetails.enabled` registers an advice that extends `ResponseEntityExceptionHandler`: it only covers Spring MVC exceptions.
- Yours come out as problem+json if your `@ExceptionHandler` returns a `ProblemDetail`. The rest lands in `/error`.
- The default 400 from `@Valid` only says "Invalid request content.", without the fields. Each MVC exception has a `handle...` method in that advice that you can override: the one for `@Valid` is `handleMethodArgumentNotValid`.
- The service knows nothing about HTTP: the advice is the one that picks 409.
```

```panel
kind = "table"
title = "Who answers each one"
caption = "The format is **RFC** (Request for Comments) 9457; the `type` is a stable **URI** (Uniform Resource Identifier)."
header = ["Exception", "Who resolves it", "Response"]
rows = [
  ["`HttpMessageNotReadable`", "Boot's advice", "400 problem+json"],
  ["`InsufficientStock`", "your `@ExceptionHandler`", "409 problem+json"],
  ["`IllegalStateException`", "nobody: `BasicErrorController`", "500 with timestamp, status, error and path"],
  ["`ConstraintViolationException`, from `@Validated` on a `@Service`", "nobody: MVC doesn't know it", "500 in `/error`"],
]
```

## Resolvers.java

```java
import java.util.*;
import java.util.function.Function;

public class Resolvers {
    static class NotReadable extends RuntimeException {}
    static class Stock extends RuntimeException {}
    static final String NONE = "nobody: /error, 500 json";

    // each resolver returns the response, or null
    static void handle(
            List<Function<Exception, String>> chain,
            Exception e) {
        String resp = null;
        for (var r : chain) {
            resp = r.apply(e);
            if (resp != null) break;
        }
        if (resp == null) resp = NONE;
        System.out.println(e.getClass().getSimpleName()
            + " -> " + resp);
    }

    public static void main(String[] args) {
        Function<Exception, String> advice = e ->
            e instanceof NotReadable ? "400 problem+json"
            : e instanceof Stock
                ? "409 problem+json" : null;
        Function<Exception, String> catchAll =
            e -> "500 problem+json, without the message";
        var errors = List.of(new NotReadable(),
            new Stock(), new IllegalStateException());

        System.out.println("== without catch-all");
        for (var e : errors) handle(List.of(advice), e);
        System.out.println("== with catch-all");
        for (var e : errors)
            handle(List.of(advice, catchAll), e);
    }
}
```

```output
== without catch-all
NotReadable -> 400 problem+json
Stock -> 409 problem+json
IllegalStateException -> nobody: /error, 500 json
== with catch-all
NotReadable -> 400 problem+json
Stock -> 409 problem+json
IllegalStateException -> 500 problem+json, without the message
```

```notes
14 = "The first non-null result wins: the ones after it are not even asked."
18 = "Null across the whole chain: the exception goes up to Tomcat and lands in /error."
```

## incidente-dois-formatos.log

{{quiz:c3-incident-1}}

# Threads: the limit nobody saw

- In MVC each request holds a Tomcat thread (200 by default). By Little's Law: in progress = arrivals per second × response time.
- With virtual threads each request gets a virtual thread and threads.max no longer applies. The code is still blocking.
- The pool of 200 was an implicit brake: without it the bottleneck moves to Hikari, and I need an explicit limit and a short timeout.

## ideia.md

```md
# Each request holds a thread
- Tomcat limits: `threads.max` 200, `accept-count` 100, `max-connections` 8192.
- **Little's Law**: with 200 threads and 100 ms, the ceiling is ~2,000 req/s. If the partner starts taking 2 s, ~100 req/s.
- With `spring.threads.virtual.enabled=true`, each request gets a virtual thread and `threads.max` no longer applies. The code is still blocking and doesn't get faster: more waits just fit at once.
- The pool of 200 was an **implicit brake**. Without it, the bottleneck moves to the **JDBC** (Java Database Connectivity) pool: 10 connections in Hikari. The limit has to be explicit: a semaphore per dependency and a short timeout.
```

```notes
4 = "Pinning and the reason for virtual threads are already on the JVM island."
```

## Capacity.java

```java
public class Capacity {
    static final int THREADS = 200;
    static final int CONNECTIONS = 10; // Hikari pool

    // Little's Law: in flight = arrivals x time
    static long ceiling(double seconds) {
        return Math.round(THREADS / seconds);
    }

    public static void main(String[] args) {
        System.out.println("200 threads, 100 ms: ceiling of "
            + ceiling(0.1) + " req/s");
        System.out.println("200 threads, 2 s: ceiling of "
            + ceiling(2) + " req/s");
        long inFlight = Math.round(500 * 0.2);
        System.out.println("virtual: " + inFlight
            + " in flight for " + CONNECTIONS + " connections");
    }
}
```

```output
200 threads, 100 ms: ceiling of 2000 req/s
200 threads, 2 s: ceiling of 100 req/s
virtual: 100 in flight for 10 connections
```

```panel
kind = "bars"
title = "In flight versus connections"
caption = "Each request in flight wants a connection: 90 wait in the Hikari queue."
unit = ""
items = [
  { label = "in flight", value = 100.0, color = "erro", text = "100" },
  { label = "connections", value = 10.0, color = "ok", text = "10" },
]
```

## incidente-hikari.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- A custom parameter, such as CurrentUser, is a HandlerMethodArgumentResolver registered in addArgumentResolvers: the same mechanism as @RequestBody.
- A constraint directly on a parameter turns on method validation: even an invalid body comes out as HandlerMethodValidationException.
- DeferredResult and SseEmitter free the Tomcat thread, not the connection. WebFlux is only worth it for streaming and many long connections.

## Arguments.java

```java
import java.util.*;

public class Arguments {
    record CurrentUser(String name) {}

    // the SecurityContext lives on the request thread
    static final ThreadLocal<CurrentUser> CONTEXT =
        new ThreadLocal<>();

    interface Resolver {
        boolean supportsParameter(Class<?> t);
        Object resolveArgument(Class<?> t, String r);
    }

    static class PathId implements Resolver {
        public boolean supportsParameter(Class<?> t) {
            return t == long.class;
        }
        public Object resolveArgument(
                Class<?> t, String route) {
            return Long.parseLong(route);
        }
    }

    static class CurrentUserResolver implements Resolver {
        public boolean supportsParameter(Class<?> t) {
            return t == CurrentUser.class;
        }
        public Object resolveArgument(
                Class<?> t, String route) {
            return CONTEXT.get();
        }
    }

    static String find(long id, CurrentUser user) {
        return "order " + id + " of " + user.name();
    }

    public static void main(String[] args) {
        CONTEXT.set(new CurrentUser("ana")); // the filter
        var resolvers = List.of(new PathId(),
            new CurrentUserResolver());
        var types = List.<Class<?>>of(long.class,
            CurrentUser.class);
        var args2 = new ArrayList<>();
        for (var t : types)
            for (var r : resolvers)
                if (r.supportsParameter(t)) {
                    args2.add(r.resolveArgument(t, "42"));
                    break;
                }
        System.out.println("arguments: " + args2);
        System.out.println(
            find((long) args2.get(0),
                (CurrentUser) args2.get(1)));
    }
}
```

```output
arguments: [42, CurrentUser[name=ana]]
order 42 of ana
```

```notes
7 = "The SecurityContext lives on the request thread, filled by the Security filter from the **JWT** (JSON Web Token)."
41 = "In Spring: WebMvcConfigurer.addArgumentResolvers."
```

## mais-fundo.md

```md
# Method validation, async and WebFlux
- A constraint directly on a parameter (`@Min` on a `@RequestParam`) turns on **method validation**: even an invalid body comes out as `HandlerMethodValidationException`.
- `@Validated` on the controller class goes back to the AOP proxy and to `ConstraintViolationException`.
- `DeferredResult` and `SseEmitter` (**SSE**, Server-Sent Events) free the thread, not the connection. Register `onCompletion`, `onTimeout` and `onError`, or dead emitters pile up.
- WebFlux is only worth the switch for streaming and many long connections, not for CRUD over JDBC.
```

```panel
kind = "table"
title = "Which exception comes out"
header = ["Situation", "Exception", "Status"]
rows = [
  ["`@Valid` on the body", "MethodArgumentNotValid", "400"],
  ["constraint directly on the parameter", "HandlerMethodValidation", "400"],
  ["`@Validated` on the service", "ConstraintViolation", "500"],
]
```

```panel
kind = "list"
title = "New in Spring Framework 7"
items = [
  "Native versioning: `version = \"1.1+\"`. A missing header with no default gives 400.",
]
```
