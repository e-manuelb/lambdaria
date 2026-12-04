+++
title = "Spring Security por dentro"
npc = "Seu Belmiro Cerca-Viva"
hello = [
  "Ninguém entra no jardim sem passar pela minha cerca. E cada portão faz uma pergunta só.",
  "Um portão pergunta quem é você. O outro, se pode pisar neste canteiro.",
]
after = "Agora você sabe em que portão a visita parou. 401 e 403 não confundem mais."

[techniques.scope-authority]
name = "hasAuthority com SCOPE_"
desc = "Escopo do token vira SCOPE_x; hasRole procura ROLE_x e nunca casa com ele."

[techniques.anonymous-401]
name = "Anônimo 401, logado 403"
desc = "Negado sem autenticar vai ao entry point (401); autenticado sem permissão vai ao access denied handler (403)."

[techniques.csrf-bearer-only]
name = "CSRF fora só sem cookie"
desc = "Desligue CSRF só na API que autentica por Authorization: Bearer; com cookie de sessão a proteção fica."
+++

# Onde a requisição parou: 401 ou 403

- Antes do controller, uma fila de filtros roda sempre na mesma ordem: primeiro autentica, por último autoriza.
- Anônimo negado leva 401 pelo entry point; autenticado sem a authority leva 403 pelo access denied handler.
- Token inválido leva 401 no filtro de autenticação, antes de qualquer regra, até em rota permitAll.

## ideia.md

```md
# Onde a requisição parou
- Como a portaria de um prédio: a recepção identifica, a catraca autoriza, o segurança do corredor decide o que dizer.
- O `FilterChainProxy` roda os filtros da 1ª `SecurityFilterChain` que casa, sempre na mesma ordem.
- **Autenticar**: a credencial vira um `Authentication` no `SecurityContext`. Numa API (Application Programming Interface, Interface de Programação de Aplicações) com JWT (JSON Web Token, Token Web em JSON), quem lê o token é o `BearerTokenAuthenticationFilter`.
- Sem credencial, o `AnonymousAuthenticationFilter` põe um anônimo.
- **Autorizar**: o `AuthorizationFilter` aplica as regras e nega com `AccessDeniedException`.
- O `ExceptionTranslationFilter` pega a negação: anônimo vai ao entry point (**401**), autenticado ao access denied handler (**403**).
```

```notes
3 = "O preflight de CORS (Cross-Origin Resource Sharing, Compartilhamento de Recursos entre Origens) para no `CorsFilter`, antes de autenticar."
7 = "Com `formLogin`, o entry point vira um redirecionamento 302 para `/login`, não um 401."
```

```panel
kind = "flow"
title = "Os filtros que decidem"
caption = "Lista real impressa na subida pelo `DefaultSecurityFilterChain` (Boot 3.2), encurtada."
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

## Portaria.java

```java
import java.util.Map;
import java.util.Set;

public class Portaria {
    static final Map<String, Set<String>> TOKENS =
        Map.of("tk-ana", Set.of("SCOPE_perfil:read"),
               "tk-bia", Set.of("SCOPE_pedidos:read"));

    static int chamar(String token, String exige) {
        Set<String> auth = null;   // anônimo
        if (token != null) {       // filtro de bearer
            auth = TOKENS.get(token);
            if (auth == null) return 401;
        }
        if (exige.equals("permitAll")) return 200;
        if (auth != null && auth.contains(exige)) {
            return 200;            // AuthorizationFilter
        }
        // ExceptionTranslationFilter decide
        return auth == null ? 401 : 403;
    }

    public static void main(String[] args) {
        String p = "SCOPE_pedidos:read";
        System.out.println("sem token     "
            + chamar(null, p));
        System.out.println("token lixo    "
            + chamar("lixo", p));
        System.out.println("escopo errado "
            + chamar("tk-ana", p));
        System.out.println("escopo certo  "
            + chamar("tk-bia", p));
        System.out.println("pública, lixo "
            + chamar("lixo", "permitAll"));
    }
}
```

```output
sem token     401
token lixo    401
escopo errado 403
escopo certo  200
pública, lixo 401
```

```notes
13 = "Token inválido para aqui: a autorização nem roda, nem numa rota `permitAll`."
20 = "É o catch do `ExceptionTranslationFilter`: anônimo vai ao entry point (401), autenticado ao access denied handler (403)."
```

```panel
kind = "table"
title = "Situação, filtro e resposta"
header = ["Situação", "Onde para", "Resposta"]
rows = [
  ["Sem token, rota protegida", "`AuthorizationFilter` nega o anônimo", "401"],
  ["Token malformado, vencido, `iss` ou `aud` errados", "`BearerTokenAuthenticationFilter`", "401 `invalid_token`"],
  ["Token válido sem o escopo", "`AuthorizationFilter` nega o autenticado", "403 `insufficient_scope`"],
  ["Token inválido em rota `permitAll`", "`BearerTokenAuthenticationFilter`", "401"],
]
```

## incidente-permitall.log

{{quiz:c1-incident-1}}

# Authority: o texto que a regra procura

- Depois de autenticar, a regra só compara texto: o Authentication carrega uma lista de authorities.
- O conversor padrão de JWT gera SCOPE_x; hasRole("x") procura ROLE_x e nunca casa com token.
- O resource server confere o emissor (issuer-uri) e a audiência (audiences) e não guarda sessão.

## ideia.md

```md
# O texto que a regra procura
- Como a pulseira do hospital: a recepção põe a cor, as portas só olham a cor.
- `Authentication` = nome + lista de **authorities**. Ninguém olha o token de novo.
- `hasRole("x")` procura `ROLE_x`. O conversor de JWT gera `SCOPE_x` a partir de `scope` ou `scp`.
- Com token: `hasAuthority("SCOPE_x")`, ou um conversor que leia os papéis e ponha `ROLE_`.
- Resource server: `issuer-uri` descobre o JWKS (JSON Web Key Set, Conjunto de Chaves Web em JSON) e confere o `iss`. `audiences` recusa token de outra API; sem ele, o `aud` nem é conferido.
```

```notes
6 = "Sem sessão: cada requisição se autentica do zero. Num login com senha, `AuthenticationProvider` + `UserDetailsService` + `PasswordEncoder` fazem o papel do `JwtDecoder`."
```

```panel
kind = "table"
title = "O que cada regra procura"
header = ["Regra", "Procura"]
rows = [
  ["`hasRole(\"ADMIN\")`", "`ROLE_ADMIN`"],
  ["`hasAuthority(\"SCOPE_admin\")`", "o escopo `admin` do token"],
  ["`hasRole(\"SCOPE_admin\")`", "`ROLE_SCOPE_admin`: nunca casa"],
]
```

## Escopos.java

```java
import java.util.List;
import org.springframework.security.core.Authentication;
import org.springframework.security.authorization.*;
import org.springframework.security.oauth2.jwt.Jwt;
import org.springframework.security.oauth2
    .server.resource.authentication.*;

public class Escopos {
    static void checar(String nome, Authentication a) {
        var role = AuthorityAuthorizationManager
            .<Object>hasRole("admin");
        var scope = AuthorityAuthorizationManager
            .<Object>hasAuthority("SCOPE_admin");
        System.out.println(nome + a.getAuthorities());
        System.out.println("  hasRole(admin): "
            + role.check(() -> a, null).isGranted());
        System.out.println("  hasAuthority(SCOPE_admin): "
            + scope.check(() -> a, null).isGranted());
    }

    public static void main(String[] args) {
        var jwt = Jwt.withTokenValue("t")
            .header("alg", "none")
            .claim("scope", "admin pedidos:read")
            .claim("roles", List.of("admin"))
            .build();
        checar("padrão ", new JwtAuthenticationConverter()
            .convert(jwt));

        var g = new JwtGrantedAuthoritiesConverter();
        g.setAuthoritiesClaimName("roles");
        g.setAuthorityPrefix("ROLE_");
        var c = new JwtAuthenticationConverter();
        c.setJwtGrantedAuthoritiesConverter(g);
        checar("papéis ", c.convert(jwt));
    }
}
```

```output
padrão [SCOPE_admin, SCOPE_pedidos:read]
  hasRole(admin): false
  hasAuthority(SCOPE_admin): true
papéis [ROLE_admin]
  hasRole(admin): true
  hasAuthority(SCOPE_admin): false
```

```notes
24 = "O conversor padrão lê `scope` e põe o prefixo `SCOPE_`. O token tem o escopo `admin`, mas `hasRole(\"admin\")` nega."
31 = "Agora o conversor lê a claim `roles`..."
32 = "...e põe `ROLE_`: o `hasRole(\"admin\")` passa. Este conversor troca os escopos; se precisar dos dois, combine os conversores."
```

## armadilha.java

{{quiz:c2-trap-1}}

# CSRF: desligar depende do cookie

- A proteção contra requisição forjada existe porque o navegador manda o cookie sozinho.
- API que só aceita Authorization: Bearer pode desligá-la; API que autentica por cookie de sessão não pode.
- No front-end com cookie, o token vai num cookie legível pelo JavaScript e volta em X-XSRF-TOKEN.

## ideia.md

```md
# O critério é um só: a API autentica por cookie?
- Crachá por aproximação contra crachá com senha. O cookie é o primeiro; o token **CSRF** (Cross-Site Request Forgery, Falsificação de Requisição entre Sites) é a senha.
- O navegador anexa o cookie sozinho: um site malicioso dispara o POST e a credencial da vítima vai junto.
- API só com `Authorization: Bearer`: **pode desligar**. O navegador não anexa esse cabeçalho sozinho.
- Cookie de sessão, até num BFF (Backend for Frontend, Backend para o Frontend) de SPA (Single-Page Application, Aplicação de Página Única): **a proteção fica**.
- No SPA: `CookieCsrfTokenRepository` põe o token num cookie legível; o JavaScript devolve em `X-XSRF-TOKEN`. SameSite ajuda, mas não substitui o token.
```

```notes
6 = "`withHttpOnlyFalse()` deixa o JavaScript ler o cookie. No Security 6 o token é deferido: o cookie só sai quando algo na requisição lê o token."
```

```panel
kind = "table"
title = "Tipo de app e CSRF"
header = ["Tipo de app", "CSRF"]
rows = [
  ["API só com bearer", "desligar (`csrf.disable` + STATELESS)"],
  ["BFF ou SPA com sessão em cookie", "ligado, com `CookieCsrfTokenRepository`"],
  ["Thymeleaf com `formLogin`", "ligado (padrão)"],
  ["\"Qualquer API REST (Representational State Transfer, Transferência de Estado Representacional)\"", "erro clássico"],
]
```

## Navegador.java

```java
public class Navegador {
    static final String COOKIE = "SESSION=ana";
    static final String CSRF = "t0k3n";

    // POST /transferir, autenticado por cookie
    static int comCookie(String cookie, String csrf,
                         boolean exigeCsrf) {
        if (!COOKIE.equals(cookie)) return 401;
        if (exigeCsrf && !CSRF.equals(csrf)) return 403;
        return 200;
    }

    // POST /transferir, autenticado por bearer
    static int comBearer(String authorization) {
        return authorization == null ? 401 : 200;
    }

    public static void main(String[] args) {
        // site malicioso: o navegador anexa o cookie
        // sozinho, mas o site não lê o token CSRF
        System.out.println("cookie, sem CSRF: "
            + comCookie(COOKIE, null, false));
        System.out.println("cookie, com CSRF: "
            + comCookie(COOKIE, null, true));
        System.out.println("só bearer:        "
            + comBearer(null));
    }
}
```

```output
cookie, sem CSRF: 200
cookie, com CSRF: 403
só bearer:        401
```

```notes
21 = "Cookie anexado sozinho e nada mais a conferir: a transferência forjada passa (200)."
23 = "Com CSRF ligado, falta o token, que o outro site não consegue ler: 403."
25 = "O site malicioso não tem o token para pôr no cabeçalho, e o navegador não o anexa sozinho: 401."
```

## incidente-spa.log

{{quiz:c3-incident-1}}

# Várias cadeias e o teste que mente

- Cada requisição roda uma cadeia só, a primeira cujo securityMatcher casa: as regras de duas cadeias nunca se somam.
- A específica leva @Order menor e a pega-tudo vai por último; entre duas específicas trocadas, a mais larga vence em silêncio.
- O @WebMvcTest não carrega a minha configuração de segurança: sem @Import, o teste fica verde testando o padrão do Boot.

## ideia.md

```md
# Uma cadeia por pedido
- Uma app, duas portas: `/api` com JWT (sem sessão, sem CSRF) e `/admin` com `formLogin` (sessão, CSRF ligado).
- São dois beans `SecurityFilterChain`, cada um com `securityMatcher`. O `FilterChainProxy` roda só a **primeira que casa**, pelo `@Order`.
- A específica leva `@Order` menor. A pega-tudo, sem `securityMatcher`, vai por último.
- No Actuator, `EndpointRequest.toAnyEndpoint()` segue o `base-path`.
- No teste, o `@WebMvcTest` é uma fatia: não carrega as suas classes `@Configuration`. Sem `@Import(SecurityConfig.class)`, vale a cadeia padrão do Boot, que só exige login em tudo.
```

```notes
4 = "Pega-tudo antes das outras: o Spring nem sobe (`UnreachableFilterChainException` desde o 6.5; antes, `IllegalArgumentException`)."
```

```panel
kind = "table"
title = "Migração para o Security 6 (DSL, Domain-Specific Language, Linguagem Específica de Domínio, de lambdas)"
header = ["Antes", "Agora"]
rows = [
  ["`WebSecurityConfigurerAdapter`", "`@Bean SecurityFilterChain`"],
  ["`authorizeRequests`", "`authorizeHttpRequests`"],
  ["`antMatchers`", "`requestMatchers`"],
  ["`.and()`", "lambdas"],
  ["`@EnableGlobalMethodSecurity`", "`@EnableMethodSecurity`"],
]
```

## EscolheCadeia.java

```java
import java.util.List;

public class EscolheCadeia {
    record Cadeia(String prefixo, String nome) { }

    // a primeira que casa decide; nada se soma
    static String casa(List<Cadeia> fila, String uri) {
        for (var c : fila)
            if (uri.startsWith(c.prefixo()))
                return c.nome();
        return "nenhuma";
    }

    // a checagem que o Spring faz na subida
    static void subida(List<Cadeia> fila) {
        for (int i = 0; i + 1 < fila.size(); i++) {
            var c = fila.get(i);
            var prox = fila.get(i + 1);
            if (c.prefixo().equals("/"))
                throw new IllegalStateException(
                    prox.nome() + " nunca roda");
        }
    }

    public static void main(String[] args) {
        var tudo = new Cadeia("/", "pega-tudo");
        var adm = new Cadeia("/api/admin/", "api-admin");
        var api = new Cadeia("/api/", "api");
        var certa = List.of(adm, api, tudo);
        var errada = List.of(api, adm, tudo);
        for (var u : List.of("/api/admin/x", "/outro"))
            System.out.println(u + " -> "
                + casa(certa, u));
        System.out.println("@Order trocado: "
            + casa(errada, "/api/admin/x"));
        try {
            subida(List.of(tudo, api));
        } catch (IllegalStateException e) {
            System.out.println("não sobe: "
                + e.getMessage());
        }
    }
}
```

```output
/api/admin/x -> api-admin
/outro -> pega-tudo
@Order trocado: api
não sobe: api nunca roda
```

```notes
8 = "A primeira cadeia que casa roda e as outras são ignoradas: as regras de duas cadeias nunca se somam."
20 = "A pega-tudo antes de outra cadeia é detectada na subida. Duas específicas trocadas passam sem erro."
```

## incidente-teste-verde.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- JWT autocontido vale até o exp: cortar já custa estado (denylist por jti) ou rede (token opaco com introspection).
- O refresh token é o alvo: rotação com detecção de reuso revoga a família inteira.
- Kid desconhecido faz o decoder buscar o JWKS de novo, sem restart; o risco é a rajada de kids inventados.

## incidente-demissao.txt

{{quiz:c5-incident-1}}

## chaves.md

```md
# Rotação de chave e refresh token
- O `kid` diz qual chave do JWKS confere a assinatura: a troca é transparente.
- Roteiro: publicar a chave nova antes de assinar com ela; manter a antiga até os tokens vencerem. Na emergência, remover na hora é o que se quer.
- O `NimbusJwtDecoder` guarda o JWKS em cache (5 min) e busca de novo quando o `kid` é desconhecido.
- O Spring desliga o limitador do Nimbus: `kid` inventado vira uma busca. `.cache(...)` não ajuda; monte um `JWKSource` com o limitador.
```

```panel
kind = "list"
title = "Refresh token"
items = [
  "Rotação: cada uso devolve um novo e invalida o anterior.",
  "Detecção de reuso: token usado reaparece, revoga a família (RFC 9700).",
  "No BFF, ele nem chega ao navegador.",
]
```

## KidDesconhecido.java

```java
import java.util.Set;

public class KidDesconhecido {
    static Set<String> servidor, cache;
    static int buscas;
    static long ultima;

    static boolean ok(String kid, long ms, boolean lim) {
        if (cache.contains(kid)) return true;
        if (lim && ms - ultima < 30_000) return false;
        ultima = ms;
        buscas++;   // vai ao servidor de autorização
        cache = servidor;
        return cache.contains(kid);
    }

    static void zerar() {
        servidor = Set.of("k1", "k2");
        cache = Set.of("k1");
        buscas = 0;
        ultima = -30_000;
    }

    static void rajada(String nome, boolean lim) {
        zerar();
        for (int i = 0; i < 1000; i++)
            ok("x" + i, i, lim);
        System.out.println(nome + ": buscas=" + buscas);
    }

    public static void main(String[] args) {
        zerar();
        boolean ok = ok("k2", 0, false);
        System.out.println("rotação: k2 " + ok
            + ", buscas=" + buscas);
        rajada("rajada sem limite", false);
        rajada("rajada com limite", true);
    }
}
```

```output
rotação: k2 true, buscas=1
rajada sem limite: buscas=1000
rajada com limite: buscas=1
```

```notes
10 = "O limitador (1 busca a cada 30 s) é o que o `JWKSource` próprio acrescentaria."
12 = "Cada `kid` fora do cache vai ao servidor de autorização, sem limite: é o que o Spring faz por padrão."
```

## migracao.md

```md
# Do Security 6 para o 7 (Boot 4), e o teste de verdade
- No 7 saem o `.and()`, o `AntPathRequestMatcher` e o `MvcRequestMatcher`; entra o `PathPatternRequestMatcher` (já no 6.5) e o `csrf.spa()`.
- Ainda no 6.5: migre para lambdas e `PathPatternRequestMatcher`. A atualização vira quase mecânica.
- O `jwt()` do teste pula o `JwtDecoder`: `iss`, `aud`, `exp` e `alg` errados nunca são provados.
- Para isso: `@SpringBootTest` com um servidor de autorização falso (WireMock ou MockWebServer) servindo discovery e JWKS, e tokens assinados com chave de teste.
```
