+++
title = "Spring Security in depth"
npc = "Ms. Etelvina Estufa"
hello = [
  "On the greenhouse door there is a little sign with numbered rules. I read it top to bottom.",
  "Whoever writes \"anyone with a watering can gets in\" on line 1 ruins every seedling below it.",
]
after = "Rules in order, the vault with its own rule, issuers on a closed list. The greenhouse thanks you."

[techniques.specific-rule-first]
name = "Specific rule first"
desc = "authorizeHttpRequests stops at the first rule that matches: the specific ones first, anyRequest() last."

[techniques.authorize-before-write]
name = "Authorize before writing"
desc = "A method that writes uses @PreAuthorize; @PostAuthorize runs afterwards, when the write is already committed."

[techniques.closed-issuer-list]
name = "Closed list of issuers"
desc = "fromTrustedIssuers with the exact iss values; a startsWith predicate lets the attacker point to their own keys."
+++

# The first rule that matches

- Every decision goes through an AuthorizationManager; hasRole, hasAuthority and permitAll are factories for it.
- The list of rules is read in order: the first one that matches decides, and whatever matches nothing is denied.
- Specific first, anyRequest() last. The ERROR dispatch to /error also goes through authorization.

## ideia.md

```md
# The first rule that matches decides
- Like the laminated sheet at the front desk: read top to bottom, the first line that describes who arrived wins.
- Every decision goes through an `AuthorizationManager`: it receives the caller and what is protected, and returns granted or denied. `hasRole`, `hasAuthority` and `permitAll` are factories for it.
- `authorizeHttpRequests` is an ordered list of (pattern, rule) pairs. The first one that matches decides. **Whatever matches nothing is denied.**
- Hence: specific first, `anyRequest()` last. It closes the list: a `requestMatchers` after it breaks startup. A custom rule goes in with `.access(myManager)`.
- The `AuthorizationFilter` runs on every dispatch, including the `ERROR` one that Boot makes to `/error`.
```

```notes
3 = "In Spring Security 6 (Boot 3) the method is `check()`, which returns `AuthorizationDecision`. 6.3 added `authorize()`, the only one in 7. Voters and `AccessDecisionManager` moved to a legacy module."
4 = "A role hierarchy (`ROLE_ADMIN > ROLE_SUPPORT`) is a `RoleHierarchy` bean and applies to path rules and method rules."
```

```panel
kind = "table"
title = "The page's rules, in order"
caption = "Top to bottom; stops at the first."
header = ["#", "Matches", "Rule"]
rows = [
  ["1", "`ERROR` and `FORWARD` dispatch", "`permitAll`"],
  ["2", "`/public/**`", "`permitAll`"],
  ["3", "`GET /api/orders/**`", "`SCOPE_orders:read`"],
  ["4", "`POST /api/orders/**`", "`SCOPE_orders:write`"],
  ["5", "anything else", "`authenticated`"],
]
```

## FirstMatch.java

```java
import java.util.List;
import java.util.Set;

public class FirstMatch {
    record Rule(String name, String path,
                String requires) {}

    static final Set<String> TOKEN =
        Set.of("SCOPE_orders:read");

    static String decide(List<Rule> rules,
                         String req) {
        for (Rule r : rules) {
            if (!req.startsWith(r.path())) continue;
            boolean ok = r.requires() == null
                || TOKEN.contains(r.requires());
            return (ok ? "200" : "403") + " by "
                + r.name();
        }
        return "403: no rule matched";
    }

    public static void main(String[] args) {
        var broad = new Rule("/api/** authenticated",
            "POST /api/", null);
        var write = new Rule("POST orders write",
            "POST /api/orders/",
            "SCOPE_orders:write");
        String req = "POST /api/orders/1";
        System.out.println("broad first:    "
            + decide(List.of(broad, write), req));
        System.out.println("specific first: "
            + decide(List.of(write, broad), req));
        System.out.println("no anyRequest:  "
            + decide(List.of(write, broad),
                "GET /reports"));
    }
}
```

```output
broad first:    200 by /api/** authenticated
specific first: 403 by POST orders write
no anyRequest:  403: no rule matched
```

```notes
14 = "No match: next rule, without looking at the permission."
17 = "The first one that matches decides, even if another one below would deny."
20 = "This is what `anyRequest()` prevents: without it, the request is denied."
```

## incidente-erro-publico.txt

{{quiz:c1-incident-1}}

# The rule that looks at the data

- The rule that looks at the data (amount, owner) lives on the method; a path rule does not see the order.
- @PreAuthorize decides before and sees the parameters; @PostAuthorize decides after, so it is for reads only.
- A denial only becomes 403 if it reaches the ExceptionTranslationFilter: a generic handler turns it into 500.

## ideia.md

```md
# The rule that looks at the data
- At the bank, the guard at the door checks the badge; the teller checks the account and the amount. **Both** checks have to pass.
- `@PreAuthorize`: before the method, sees the parameters (`#amount`).
- `@PostAuthorize`: after the method, sees the `returnObject`.
- `@PreFilter` and `@PostFilter`: small collections only. A large list is filtered in the query.
- The business rule goes in a bean: `@PreAuthorize("@orderPolicy.canView(#id, authentication)")`. It is tested like a plain class.
- A denial on the method throws an `AccessDeniedException`, which goes up through the DispatcherServlet to the `ExceptionTranslationFilter`: only there does it become 403. Whoever catches it on the way decides the response.
```

```notes
2 = "The starter does not turn on method security by itself: it needs `@EnableMethodSecurity`."
3 = "`#amount` requires compiling with `-parameters`. Boot's plugins already do it."
6 = "It only works when called through the proxy: `this.reverse()` from inside the same class is not checked."
```

```panel
kind = "table"
title = "The annotations"
header = ["Annotation", "Evaluates", "Used for"]
rows = [
  ["`@PreAuthorize`", "before; parameters", "writes and reads"],
  ["`@PostAuthorize`", "after; `returnObject`", "reads only"],
  ["`@PreFilter` / `@PostFilter`", "input or output collection", "small lists; prefer the query"],
]
```

## TwoDoors.java

```java
import java.util.Set;

public class TwoDoors {
    static final Set<String> BRUNO = Set.of(
        "SCOPE_orders:read", "SCOPE_orders:write",
        "ROLE_FINANCE");

    static boolean has(String a) {
        return BRUNO.contains(a);
    }

    static String read(String who, String owner) {
        if (!has("SCOPE_orders:read"))
            return "403 at the door";
        System.out.println("  SELECT order 42");
        // @PostAuthorize: decides after the method
        if (!owner.equals(who))
            return "403 AFTER running";
        return "200";
    }

    static String reverse(int amount) {
        if (!has("SCOPE_orders:write"))
            return "403 at the door";
        // @PreAuthorize: decides before the method
        if (!has("ROLE_FINANCE") || amount > 1000)
            return "403 BEFORE running";
        System.out.println("  INSERT reversal " + amount);
        return "200";
    }

    public static void main(String[] args) {
        System.out.println("bruno reads ana's order:");
        System.out.println("  -> " + read("bruno", "ana"));
        System.out.println("bruno reverses 500:");
        System.out.println("  -> " + reverse(500));
        System.out.println("bruno reverses 5000:");
        System.out.println("  -> " + reverse(5000));
    }
}
```

```output
bruno reads ana's order:
  SELECT order 42
  -> 403 AFTER running
bruno reverses 500:
  INSERT reversal 500
  -> 200
bruno reverses 5000:
  -> 403 BEFORE running
```

```notes
15 = "The method already ran: the SELECT is in the output. Had it written, the write would have happened."
17 = "Denied after the method ran: that is why `@PostAuthorize` is only for reads."
27 = "Denied before: no INSERT in the output. The rule sees the `amount` because it runs first."
```

## armadilha.java

{{quiz:c2-trap-1}}

# From the token to the authorities

- A scope says what the app may do on the user's behalf; a role says who the user is. The default converter only reads the scope.
- A role the provider puts in another claim is ignored, and the result is 403, not 401.
- For both, I combine two converters in a DelegatingJwtGrantedAuthoritiesConverter.
- The jwt() from spring-security-test uses its own default converter, not my bean.

## ideia.md

```md
# From the token to the authorities
- Like copying the badges of three partners onto the house wristband: if the converter only looks at the back, the job title of whoever has a sticker is lost.
- **Scope**: what the app may do on the user's behalf. **Role**: who the user is in the company. A mature API (Application Programming Interface) usually requires both.
- The default JWT (JSON Web Token) converter only reads `scope` or `scp` and adds `SCOPE_`. Roles (`roles`, `groups`, `realm_access.roles`) are ignored: you get **403**, not 401.
- For both: two `JwtGrantedAuthoritiesConverter`s in a `DelegatingJwtGrantedAuthoritiesConverter`.
- With a single prefix, Boot's properties are enough: `authority-prefix` and `authorities-claim-name`.
- In a test, the `jwt()` from spring-security-test builds the authentication with no decoder and with its own default converter, not your bean: pass `.authorities(...)`.
```

```notes
6 = "`authorities-claim-name` only reaches a top-level claim: Keycloak's `realm_access.roles` needs a custom converter."
```

```panel
kind = "table"
title = "What the converter delivers"
header = ["In the token", "Default", "With a role converter"]
rows = [
  ["`scope: \"orders:read\"`", "`SCOPE_orders:read`", "the same, if combined"],
  ["`roles: [\"FINANCE\"]`", "nothing", "`ROLE_FINANCE`"],
  ["`roles: [\"admin\"]`", "nothing", "`ROLE_admin`: `hasRole(\"admin\")` matches, `hasRole(\"ADMIN\")` does not"],
]
```

## Converter.java

```java
import java.util.List;
import org.springframework.security.oauth2.jwt.Jwt;
import org.springframework.security.oauth2
    .server.resource.authentication.*;

public class Converter {
    public static void main(String[] args) {
        var jwt = Jwt.withTokenValue("t")
            .header("alg", "none")
            .claim("scope", "orders:read orders:write")
            .claim("roles", List.of("FINANCE"))
            .build();
        var standard = new JwtAuthenticationConverter();
        System.out.println("default:    "
            + standard.convert(jwt).getAuthorities());

        var scopes = new JwtGrantedAuthoritiesConverter();
        var roles = new JwtGrantedAuthoritiesConverter();
        roles.setAuthoritiesClaimName("roles");
        roles.setAuthorityPrefix("ROLE_");
        var conv = new JwtAuthenticationConverter();
        conv.setJwtGrantedAuthoritiesConverter(
            new DelegatingJwtGrantedAuthoritiesConverter(
                scopes, roles));
        System.out.println("delegating: "
            + conv.convert(jwt).getAuthorities());
    }
}
```

```output
default:    [SCOPE_orders:read, SCOPE_orders:write]
delegating: [SCOPE_orders:read, SCOPE_orders:write, ROLE_FINANCE]
```

```notes
11 = "The token has the `roles` claim, but the default converter does not even look at it."
20 = "`ROLE_` is what `hasRole` looks for."
22 = "The `Delegating` one joins both: scopes with `SCOPE_` and roles with `ROLE_`."
```

## incidente-papel-sumiu.txt

{{quiz:c3-incident-1}}

# Service calling service

- With no user, the service uses client credentials; the manager reuses the token until 60 s before it expires.
- The token is keyed by registration and principal: inside a user's request, unless the principal is fixed, it becomes one token per person.
- Outside a request (@Scheduled, queue), the default manager fails: I use the AuthorizedClientServiceOAuth2AuthorizedClientManager.
- Several issuers: a closed list in fromTrustedIssuers, never startsWith.

## ideia.md

```md
# The service asks for its own token
- Like the courier with a visitor badge: reused until it expires, without asking for another on every trip.
- With no user, the service uses **client credentials**. The `OAuth2AuthorizedClientManager` reuses the token and only asks for another when less than 60 s are left.
- In the `RestClient`, the `OAuth2ClientHttpRequestInterceptor` attaches the token, and each call names the registration: `clientRegistrationId("inventory")`.
- The token is keyed by registration **and principal**. Inside a user's request, the principal is the person: one token per user. Fix it with `principal("orders-api")`.
- The default manager reads the current `HttpServletRequest`. Outside a request (`@Scheduled`, queue), use the `AuthorizedClientServiceOAuth2AuthorizedClientManager`.
- Several issuers: `fromTrustedIssuers` with a **closed list**, never `startsWith`.
```

```notes
4 = "The interceptor exists since Spring Security 6.4 (Boot 3.4). Before, it was hand-written."
```

```panel
kind = "table"
title = "The pieces"
caption = "To fix the principal, the interceptor uses the `RequestAttributePrincipalResolver`."
header = ["Piece", "Role"]
rows = [
  ["registration (`client_credentials`, scope, `issuer-uri`)", "says where the token comes from"],
  ["`OAuth2AuthorizedClientManager`", "obtains and reuses"],
  ["`OAuth2ClientHttpRequestInterceptor`", "attaches the token to the `RestClient`"],
]
```

## ServiceBadge.java

```java
import java.util.*;

public class ServiceBadge {
    record Token(String value, long exp) { }
    static Map<String, Token> cache = new HashMap<>();
    static int trips;

    static Token token(String principal, long now) {
        var key = "inventory|" + principal;
        var t = cache.get(key);
        if (t == null || t.exp() - now < 60) {
            trips++;   // goes to /token
            t = new Token("tk-" + trips, now + 300);
            cache.put(key, t);
        }
        return t;
    }

    static void run(String name, List<String> who) {
        cache.clear();
        trips = 0;
        for (var p : who) token(p, 0);
        System.out.println(name + ": calls="
            + who.size() + ", trips=" + trips);
    }

    public static void main(String[] args) {
        run("fixed principal", Collections.nCopies(
            6, "orders-api"));
        run("per user", List.of("ana", "bruno",
            "carla", "ana", "bruno", "carla"));

        cache.clear();
        trips = 0;
        token("orders-api", 0);
        token("orders-api", 200);  // 100 s left: reuses
        token("orders-api", 250);  // 50 s left: renews
        System.out.println("clock: trips=" + trips);
    }
}
```

```output
fixed principal: calls=6, trips=1
per user: calls=6, trips=3
clock: trips=2
```

```notes
9 = "The key is registration + principal. This is where the user slips in uninvited."
11 = "With less than 60 s before it expires, it asks for another. Otherwise, it reuses it."
```

## incidente-job-noturno.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- An Authorization Server with Boot's defaults generates its key at startup: with two replicas, half the tokens come back 401.
- With an intermediate backend, the browser only gets an HttpOnly cookie and the tokens stay on the server.
- @MockitoBean delivers the mock without the security proxy: the test passes with the rule broken.

## incidente-replicas.log

{{quiz:c5-incident-1}}

## bff.md

```md
# Tokens out of the browser and the user at the 3rd service
- Anything the SPA (Single-Page Application) keeps in `localStorage` can be read by an injected script: XSS (Cross-Site Scripting). The refresh token included.
- The **BFF** (Backend for Frontend) keeps the tokens on the server and gives the browser only an `HttpOnly` cookie.
- The price: CSRF (Cross-Site Request Forgery) comes back, because the cookie is sent on its own, and the BFF becomes a stateful component.
- Calling the 3rd service as the user: passing the token along spreads a token meant for another audience. **Token exchange** swaps it for a new one.
```

```panel
kind = "table"
title = "Pass along or exchange"
caption = "Token exchange is RFC (Request for Comments) 8693. In Spring: `TokenExchangeOAuth2AuthorizedClientProvider`, since 6.3."
header = ["Option", "How it works", "Cost"]
rows = [
  ["Pass the token along", "forwards the same bearer", "wrong audience; a leaked token opens several services"],
  ["Token exchange", "new token: the user in `sub`, the service in `act`", "the authorization server must support it"],
]
```

```panel
kind = "list"
title = "And in the @PreAuthorize test"
items = [
  "The security proxy is born in the bean's post-processing, when the context creates the bean.",
  "`@MockitoBean` registers the mock directly in the context and skips that step. `@MockitoSpyBean` wraps the real bean and keeps the proxy.",
]
```
