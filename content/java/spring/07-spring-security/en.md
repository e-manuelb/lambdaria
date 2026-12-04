+++
title = "Spring Security inside"
npc = "Mr. Belmiro Cerca-Viva"
hello = [
  "Nobody gets into the garden without passing my hedge. And each gate asks just one question.",
  "One gate asks who you are. The other, whether you may step into this flower bed.",
]
after = "Now you know at which gate the visitor stopped. 401 and 403 won't mix you up anymore."

[techniques.scope-authority]
name = "hasAuthority with SCOPE_"
desc = "A token scope becomes SCOPE_x; hasRole looks for ROLE_x and never matches it."

[techniques.anonymous-401]
name = "Anonymous 401, logged-in 403"
desc = "Denied without authenticating goes to the entry point (401); authenticated without permission goes to the access denied handler (403)."

[techniques.csrf-bearer-only]
name = "CSRF off only without cookies"
desc = "Turn CSRF off only on an API that authenticates with Authorization: Bearer; with a session cookie, the protection stays."
+++

# Where the request stopped: 401 or 403

- Before the controller, a filter line always runs in the same order: authenticate first, authorize last.
- Denied anonymous gets 401 from the entry point; authenticated without the authority gets 403 from the access denied handler.
- An invalid token gets 401 in the authentication filter, before any rule, even on a permitAll route.

## ideia.md

```md
# Where the request stopped
- Like a building's lobby: the front desk identifies, the turnstile authorizes, the hallway guard decides what to say.
- The `FilterChainProxy` runs the filters of the 1st matching `SecurityFilterChain`, always in the same order.
- **Authenticate**: the credential becomes an `Authentication` in the `SecurityContext`. In an API (Application Programming Interface) with JWT (JSON Web Token), the `BearerTokenAuthenticationFilter` reads the token.
- With no credential, the `AnonymousAuthenticationFilter` puts in an anonymous one.
- **Authorize**: the `AuthorizationFilter` applies the rules and denies with `AccessDeniedException`.
- The `ExceptionTranslationFilter` catches the denial: anonymous goes to the entry point (**401**), authenticated to the access denied handler (**403**).
```

```notes
3 = "The CORS (Cross-Origin Resource Sharing) preflight stops at the `CorsFilter`, before authenticating."
7 = "With `formLogin`, the entry point becomes a 302 redirect to `/login`, not a 401."
```

```panel
kind = "flow"
title = "The filters that decide"
caption = "Real list printed at startup by `DefaultSecurityFilterChain` (Boot 3.2), shortened."
steps = [
  "SecurityContextHolderFilter",
  "CorsFilter",
  "BearerTokenAuthenticationFilter",
  "AnonymousAuthenticationFilter",
  "ExceptionTranslationFilter",
  "AuthorizationFilter",
  "DispatcherServlet",
]
```

## FrontDesk.java

```java
import java.util.Map;
import java.util.Set;

public class FrontDesk {
    static final Map<String, Set<String>> TOKENS =
        Map.of("tk-ana", Set.of("SCOPE_profile:read"),
               "tk-bia", Set.of("SCOPE_orders:read"));

    static int call(String token, String requires) {
        Set<String> auth = null;   // anonymous
        if (token != null) {       // bearer filter
            auth = TOKENS.get(token);
            if (auth == null) return 401;
        }
        if (requires.equals("permitAll")) return 200;
        if (auth != null && auth.contains(requires)) {
            return 200;            // AuthorizationFilter
        }
        // ExceptionTranslationFilter decides
        return auth == null ? 401 : 403;
    }

    public static void main(String[] args) {
        String p = "SCOPE_orders:read";
        System.out.println("no token      "
            + call(null, p));
        System.out.println("junk token    "
            + call("junk", p));
        System.out.println("wrong scope   "
            + call("tk-ana", p));
        System.out.println("right scope   "
            + call("tk-bia", p));
        System.out.println("public, junk  "
            + call("junk", "permitAll"));
    }
}
```

```output
no token      401
junk token    401
wrong scope   403
right scope   200
public, junk  401
```

```notes
13 = "An invalid token stops here: authorization never runs, even on a `permitAll` route."
20 = "This is the `ExceptionTranslationFilter` catch: anonymous goes to the entry point (401), authenticated to the access denied handler (403)."
```

```panel
kind = "table"
title = "Situation, filter and response"
header = ["Situation", "Where it stops", "Response"]
rows = [
  ["No token, protected route", "`AuthorizationFilter` denies the anonymous", "401"],
  ["Malformed or expired token, wrong `iss` or `aud`", "`BearerTokenAuthenticationFilter`", "401 `invalid_token`"],
  ["Valid token without the scope", "`AuthorizationFilter` denies the authenticated", "403 `insufficient_scope`"],
  ["Invalid token on a `permitAll` route", "`BearerTokenAuthenticationFilter`", "401"],
]
```

## incidente-permitall.log

{{quiz:c1-incident-1}}

# Authority: the text the rule looks for

- After authenticating, the rule only compares text: the Authentication carries a list of authorities.
- The default JWT converter produces SCOPE_x; hasRole("x") looks for ROLE_x and never matches a token.
- The resource server checks the issuer (issuer-uri) and the audience (audiences) and keeps no session.

## ideia.md

```md
# The text the rule looks for
- Like a hospital wristband: the front desk sets the color, the doors only look at the color.
- `Authentication` = name + list of **authorities**. Nobody looks at the token again.
- `hasRole("x")` looks for `ROLE_x`. The JWT converter produces `SCOPE_x` from `scope` or `scp`.
- With a token: `hasAuthority("SCOPE_x")`, or a converter that reads the roles and adds `ROLE_`.
- Resource server: `issuer-uri` discovers the JWKS (JSON Web Key Set) and checks the `iss`. `audiences` rejects a token for another API; without it, the `aud` is not even checked.
```

```notes
6 = "No session: each request authenticates from scratch. In a password login, `AuthenticationProvider` + `UserDetailsService` + `PasswordEncoder` play the role of the `JwtDecoder`."
```

```panel
kind = "table"
title = "What each rule looks for"
header = ["Rule", "Looks for"]
rows = [
  ["`hasRole(\"ADMIN\")`", "`ROLE_ADMIN`"],
  ["`hasAuthority(\"SCOPE_admin\")`", "the token's `admin` scope"],
  ["`hasRole(\"SCOPE_admin\")`", "`ROLE_SCOPE_admin`: never matches"],
]
```

## Scopes.java

```java
import java.util.List;
import org.springframework.security.core.Authentication;
import org.springframework.security.authorization.*;
import org.springframework.security.oauth2.jwt.Jwt;
import org.springframework.security.oauth2
    .server.resource.authentication.*;

public class Scopes {
    static void show(String name, Authentication a) {
        var role = AuthorityAuthorizationManager
            .<Object>hasRole("admin");
        var scope = AuthorityAuthorizationManager
            .<Object>hasAuthority("SCOPE_admin");
        System.out.println(name + a.getAuthorities());
        System.out.println("  hasRole(admin): "
            + role.check(() -> a, null).isGranted());
        System.out.println("  hasAuthority(SCOPE_admin): "
            + scope.check(() -> a, null).isGranted());
    }

    public static void main(String[] args) {
        var jwt = Jwt.withTokenValue("t")
            .header("alg", "none")
            .claim("scope", "admin orders:read")
            .claim("roles", List.of("admin"))
            .build();
        show("default ", new JwtAuthenticationConverter()
            .convert(jwt));

        var g = new JwtGrantedAuthoritiesConverter();
        g.setAuthoritiesClaimName("roles");
        g.setAuthorityPrefix("ROLE_");
        var c = new JwtAuthenticationConverter();
        c.setJwtGrantedAuthoritiesConverter(g);
        show("roles ", c.convert(jwt));
    }
}
```

```output
default [SCOPE_admin, SCOPE_orders:read]
  hasRole(admin): false
  hasAuthority(SCOPE_admin): true
roles [ROLE_admin]
  hasRole(admin): true
  hasAuthority(SCOPE_admin): false
```

```notes
24 = "The default converter reads `scope` and adds the `SCOPE_` prefix. The token has the `admin` scope, but `hasRole(\"admin\")` denies."
31 = "Now the converter reads the `roles` claim..."
32 = "...and adds `ROLE_`: `hasRole(\"admin\")` passes. This converter replaces the scopes; if you need both, combine the converters."
```

## armadilha.java

{{quiz:c2-trap-1}}

# CSRF: turning it off depends on the cookie

- Forged-request protection exists because the browser sends the cookie automatically.
- An API that only accepts Authorization: Bearer can turn it off; an API that authenticates with a session cookie cannot.
- With cookies in the front end, the token goes in a JavaScript-readable cookie and returns in X-XSRF-TOKEN.

## ideia.md

```md
# One criterion: does the API authenticate by cookie?
- Tap badge versus badge with a PIN. The cookie is the first; the **CSRF** (Cross-Site Request Forgery) token is the PIN.
- The browser attaches the cookie automatically: a malicious site fires the POST and the victim's credential goes along.
- API with only `Authorization: Bearer`: **can turn it off**. The browser does not attach that header automatically.
- Session cookie, even in a BFF (Backend for Frontend) for an SPA (Single-Page Application): **the protection stays**.
- In the SPA: `CookieCsrfTokenRepository` puts the token in a readable cookie; JavaScript sends it back in `X-XSRF-TOKEN`. SameSite helps, but does not replace the token.
```

```notes
6 = "`withHttpOnlyFalse()` lets JavaScript read the cookie. In Security 6 the token is deferred: the cookie only goes out when something in the request reads the token."
```

```panel
kind = "table"
title = "App type and CSRF"
header = ["App type", "CSRF"]
rows = [
  ["API with bearer only", "turn off (`csrf.disable` + STATELESS)"],
  ["BFF or SPA with a session in a cookie", "on, with `CookieCsrfTokenRepository`"],
  ["Thymeleaf with `formLogin`", "on (default)"],
  ["\"Any REST (Representational State Transfer) API\"", "classic mistake"],
]
```

## Browser.java

```java
public class Browser {
    static final String COOKIE = "SESSION=ana";
    static final String CSRF = "t0k3n";

    // POST /transfer, authenticated by cookie
    static int withCookie(String cookie, String csrf,
                          boolean requiresCsrf) {
        if (!COOKIE.equals(cookie)) return 401;
        if (requiresCsrf && !CSRF.equals(csrf)) return 403;
        return 200;
    }

    // POST /transfer, authenticated by bearer
    static int withBearer(String authorization) {
        return authorization == null ? 401 : 200;
    }

    public static void main(String[] args) {
        // malicious site: the browser attaches the cookie
        // automatically, but the site can't read the CSRF token
        System.out.println("cookie, no CSRF:   "
            + withCookie(COOKIE, null, false));
        System.out.println("cookie, with CSRF: "
            + withCookie(COOKIE, null, true));
        System.out.println("bearer only:       "
            + withBearer(null));
    }
}
```

```output
cookie, no CSRF:   200
cookie, with CSRF: 403
bearer only:       401
```

```notes
21 = "Cookie attached automatically and nothing else to check: the forged transfer goes through (200)."
23 = "With CSRF on, the token is missing, and the other site cannot read it: 403."
25 = "The malicious site has no token to put in the header, and the browser does not attach it automatically: 401."
```

## incidente-spa.log

{{quiz:c3-incident-1}}

# Several chains and the test that lies

- Each request runs only one chain, the first whose securityMatcher matches: the rules of two chains never add up.
- The specific one gets the lower @Order and the catch-all goes last; between two swapped specific ones, the broader wins silently.
- @WebMvcTest does not load my security configuration: without @Import, the test goes green testing the Boot default.

## ideia.md

```md
# One chain per request
- One app, two doors: `/api` with JWT (no session, no CSRF) and `/admin` with `formLogin` (session, CSRF on).
- They are two `SecurityFilterChain` beans, each with a `securityMatcher`. The `FilterChainProxy` runs only the **first that matches**, by `@Order`.
- The specific one gets the lower `@Order`. The catch-all, with no `securityMatcher`, goes last.
- In the Actuator, `EndpointRequest.toAnyEndpoint()` follows the `base-path`.
- In the test, `@WebMvcTest` is a slice: it does not load your `@Configuration` classes. Without `@Import(SecurityConfig.class)`, Boot's default chain applies, which only requires login for everything.
```

```notes
4 = "Catch-all before the others: Spring does not even start (`UnreachableFilterChainException` since 6.5; before that, `IllegalArgumentException`)."
```

```panel
kind = "table"
title = "Migrating to Security 6 (lambda DSL, Domain-Specific Language)"
header = ["Before", "Now"]
rows = [
  ["`WebSecurityConfigurerAdapter`", "`@Bean SecurityFilterChain`"],
  ["`authorizeRequests`", "`authorizeHttpRequests`"],
  ["`antMatchers`", "`requestMatchers`"],
  ["`.and()`", "lambdas"],
  ["`@EnableGlobalMethodSecurity`", "`@EnableMethodSecurity`"],
]
```

## PickChain.java

```java
import java.util.List;

public class PickChain {
    record Chain(String prefix, String name) { }

    // the first that matches decides; nothing adds up
    static String match(List<Chain> chains, String uri) {
        for (var c : chains)
            if (uri.startsWith(c.prefix()))
                return c.name();
        return "none";
    }

    // the check Spring does at startup
    static void startup(List<Chain> chains) {
        for (int i = 0; i + 1 < chains.size(); i++) {
            var c = chains.get(i);
            var next = chains.get(i + 1);
            if (c.prefix().equals("/"))
                throw new IllegalStateException(
                    next.name() + " never runs");
        }
    }

    public static void main(String[] args) {
        var all = new Chain("/", "catch-all");
        var adm = new Chain("/api/admin/", "api-admin");
        var api = new Chain("/api/", "api");
        var right = List.of(adm, api, all);
        var wrong = List.of(api, adm, all);
        for (var u : List.of("/api/admin/x", "/other"))
            System.out.println(u + " -> "
                + match(right, u));
        System.out.println("@Order swapped: "
            + match(wrong, "/api/admin/x"));
        try {
            startup(List.of(all, api));
        } catch (IllegalStateException e) {
            System.out.println("won't start: "
                + e.getMessage());
        }
    }
}
```

```output
/api/admin/x -> api-admin
/other -> catch-all
@Order swapped: api
won't start: api never runs
```

```notes
8 = "The first chain that matches runs and the others are ignored: the rules of two chains never add up."
20 = "A catch-all before another chain is detected at startup. Two swapped specific ones pass with no error."
```

## incidente-teste-verde.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- A self-contained JWT is valid until its exp: cutting it now costs state (a denylist by jti) or network (an opaque token with introspection).
- The refresh token is the target: rotation with reuse detection revokes the whole family.
- An unknown kid makes the decoder fetch the JWKS again, with no restart; the risk is a burst of made-up kids.

## incidente-demissao.txt

{{quiz:c5-incident-1}}

## chaves.md

```md
# Key rotation and refresh token
- The `kid` says which JWKS key checks the signature: the switch is transparent.
- Playbook: publish the new key before signing with it; keep the old one until the tokens expire. In an emergency, removing it at once is what you want.
- `NimbusJwtDecoder` keeps the JWKS in cache (5 min) and fetches it again when the `kid` is unknown.
- Spring turns off Nimbus's limiter: a made-up `kid` becomes a fetch. `.cache(...)` does not help; build a `JWKSource` with the limiter.
```

```panel
kind = "list"
title = "Refresh token"
items = [
  "Rotation: each use returns a new one and invalidates the previous one.",
  "Reuse detection: a used token shows up again, revoke the family (RFC 9700).",
  "In a BFF, it never even reaches the browser.",
]
```

## UnknownKid.java

```java
import java.util.Set;

public class UnknownKid {
    static Set<String> server, cache;
    static int fetches;
    static long last;

    static boolean ok(String kid, long ms, boolean lim) {
        if (cache.contains(kid)) return true;
        if (lim && ms - last < 30_000) return false;
        last = ms;
        fetches++;   // goes to the authorization server
        cache = server;
        return cache.contains(kid);
    }

    static void reset() {
        server = Set.of("k1", "k2");
        cache = Set.of("k1");
        fetches = 0;
        last = -30_000;
    }

    static void burst(String name, boolean lim) {
        reset();
        for (int i = 0; i < 1000; i++)
            ok("x" + i, i, lim);
        System.out.println(name + ": fetches=" + fetches);
    }

    public static void main(String[] args) {
        reset();
        boolean ok = ok("k2", 0, false);
        System.out.println("rotation: k2 " + ok
            + ", fetches=" + fetches);
        burst("burst without limit", false);
        burst("burst with limit", true);
    }
}
```

```output
rotation: k2 true, fetches=1
burst without limit: fetches=1000
burst with limit: fetches=1
```

```notes
10 = "The limiter (1 fetch every 30 s) is what your own `JWKSource` would add."
12 = "Each `kid` not in the cache goes to the authorization server, with no limit: that is what Spring does by default."
```

## migracao.md

```md
# From Security 6 to 7 (Boot 4), and the real test
- In 7, `.and()`, `AntPathRequestMatcher` and `MvcRequestMatcher` go away; in come `PathPatternRequestMatcher` (already in 6.5) and `csrf.spa()`.
- While still on 6.5: migrate to lambdas and `PathPatternRequestMatcher`. The upgrade becomes almost mechanical.
- The test's `jwt()` skips the `JwtDecoder`: a wrong `iss`, `aud`, `exp` or `alg` is never proven.
- For that: `@SpringBootTest` with a fake authorization server (WireMock or MockWebServer) serving discovery and JWKS, and tokens signed with a test key.
```
