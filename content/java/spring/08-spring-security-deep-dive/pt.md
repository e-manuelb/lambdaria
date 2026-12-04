+++
title = "Spring Security a fundo"
npc = "Dona Etelvina Estufa"
hello = [
  "Na porta da estufa tem uma plaquinha com regras numeradas. Eu leio de cima para baixo.",
  "Quem escreve \"quem tem regador entra\" na linha 1 estraga todas as mudas de baixo.",
]
after = "Regras em ordem, cofre com regra própria, emissor numa lista fechada. A estufa agradece."

[techniques.specific-rule-first]
name = "Regra específica primeiro"
desc = "authorizeHttpRequests para na primeira regra que casa: as específicas antes, anyRequest() por último."

[techniques.authorize-before-write]
name = "Autorizar antes de gravar"
desc = "Método que grava usa @PreAuthorize; @PostAuthorize roda depois, quando a gravação já foi confirmada."

[techniques.closed-issuer-list]
name = "Lista fechada de emissores"
desc = "fromTrustedIssuers com os iss exatos; predicado com startsWith deixa o atacante indicar as próprias chaves."
+++

# A primeira regra que casa

- Toda decisão passa por um AuthorizationManager; hasRole, hasAuthority e permitAll são fábricas dele.
- A lista de regras é lida em ordem: a primeira que casa decide, e o que não casa com nada é negado.
- Específica primeiro, anyRequest() por último. O despacho de ERROR para /error também passa pela autorização.

## ideia.md

```md
# A primeira regra que casa decide
- Como a folha plastificada da portaria: lida de cima para baixo, vale a primeira linha que descreve quem chegou.
- Toda decisão passa por um `AuthorizationManager`: recebe quem chama e o que é protegido, e devolve concedido ou negado. `hasRole`, `hasAuthority` e `permitAll` são fábricas dele.
- `authorizeHttpRequests` é uma lista de (padrão, regra) em ordem. A primeira que casa decide. **O que não casa com nada é negado.**
- Por isso: específica primeiro, `anyRequest()` por último. Ele fecha a lista: um `requestMatchers` depois dele derruba a subida. Regra própria entra com `.access(meuManager)`.
- O `AuthorizationFilter` roda em todo despacho, inclusive o `ERROR` que o Boot faz para `/error`.
```

```notes
3 = "No Spring Security 6 (Boot 3) o método é `check()`, que devolve `AuthorizationDecision`. O 6.3 trouxe `authorize()`, o único no 7. Voters e `AccessDecisionManager` foram para um módulo legado."
4 = "Hierarquia de papéis (`ROLE_ADMIN > ROLE_SUPORTE`) é um bean `RoleHierarchy` e vale em regra de caminho e de método."
```

```panel
kind = "table"
title = "As regras da página, em ordem"
caption = "De cima para baixo; para na primeira."
header = ["#", "Casa com", "Regra"]
rows = [
  ["1", "despacho `ERROR` e `FORWARD`", "`permitAll`"],
  ["2", "`/public/**`", "`permitAll`"],
  ["3", "`GET /api/pedidos/**`", "`SCOPE_pedidos:read`"],
  ["4", "`POST /api/pedidos/**`", "`SCOPE_pedidos:write`"],
  ["5", "qualquer outra", "`authenticated`"],
]
```

## PrimeiraQueCasa.java

```java
import java.util.List;
import java.util.Set;

public class PrimeiraQueCasa {
    record Regra(String nome, String caminho,
                 String exige) {}

    static final Set<String> TOKEN =
        Set.of("SCOPE_pedidos:read");

    static String decidir(List<Regra> regras,
                          String req) {
        for (Regra r : regras) {
            if (!req.startsWith(r.caminho())) continue;
            boolean ok = r.exige() == null
                || TOKEN.contains(r.exige());
            return (ok ? "200" : "403") + " por "
                + r.nome();
        }
        return "403: nenhuma regra casou";
    }

    public static void main(String[] args) {
        var larga = new Regra("/api/** authenticated",
            "POST /api/", null);
        var escrita = new Regra("POST pedidos write",
            "POST /api/pedidos/",
            "SCOPE_pedidos:write");
        String req = "POST /api/pedidos/1";
        System.out.println("larga primeiro: "
            + decidir(List.of(larga, escrita), req));
        System.out.println("específica 1º:  "
            + decidir(List.of(escrita, larga), req));
        System.out.println("sem anyRequest: "
            + decidir(List.of(escrita, larga),
                "GET /relatorios"));
    }
}
```

```output
larga primeiro: 200 por /api/** authenticated
específica 1º:  403 por POST pedidos write
sem anyRequest: 403: nenhuma regra casou
```

```notes
14 = "Não casou: próxima regra, sem olhar a permissão."
17 = "A primeira que casa decide, mesmo que outra abaixo negasse."
20 = "É o que o `anyRequest()` evita: sem ele, nega."
```

## incidente-erro-publico.txt

{{quiz:c1-incident-1}}

# A regra que olha o dado

- A regra que olha o dado (valor, dono) mora no método; a regra de caminho não vê o pedido.
- @PreAuthorize decide antes e vê os parâmetros; @PostAuthorize decide depois, então só em leitura.
- A negação só vira 403 se chegar ao ExceptionTranslationFilter: um handler genérico a transforma em 500.

## ideia.md

```md
# A regra que olha o dado
- No banco, o segurança da porta vê o crachá; o caixa vê a conta e o valor. As **duas** checagens precisam passar.
- `@PreAuthorize`: antes do método, vê os parâmetros (`#valor`).
- `@PostAuthorize`: depois do método, vê o `returnObject`.
- `@PreFilter` e `@PostFilter`: só coleções pequenas. Lista grande se filtra na query.
- A regra de negócio vai num bean: `@PreAuthorize("@politicaPedidos.podeVer(#id, authentication)")`. Testa-se como classe comum.
- A negação no método lança uma `AccessDeniedException`, que sobe pelo DispatcherServlet até o `ExceptionTranslationFilter`: só ali vira 403. Quem a capturar no caminho decide a resposta.
```

```notes
2 = "O starter não liga a segurança por método sozinho: precisa de `@EnableMethodSecurity`."
3 = "`#valor` exige compilar com `-parameters`. Os plugins do Boot já fazem."
6 = "Só vale chamando pelo proxy: `this.estornar()` de dentro da mesma classe não é checado."
```

```panel
kind = "table"
title = "As anotações"
header = ["Anotação", "Avalia", "Serve para"]
rows = [
  ["`@PreAuthorize`", "antes; parâmetros", "escrita e leitura"],
  ["`@PostAuthorize`", "depois; `returnObject`", "só leitura"],
  ["`@PreFilter` / `@PostFilter`", "coleção de entrada ou saída", "listas pequenas; prefira a query"],
]
```

## DuasPortas.java

```java
import java.util.Set;

public class DuasPortas {
    static final Set<String> BRUNO = Set.of(
        "SCOPE_pedidos:read", "SCOPE_pedidos:write",
        "ROLE_FINANCEIRO");

    static boolean tem(String a) {
        return BRUNO.contains(a);
    }

    static String ler(String quem, String dono) {
        if (!tem("SCOPE_pedidos:read"))
            return "403 na porta";
        System.out.println("  SELECT pedido 42");
        // @PostAuthorize: decide depois do método
        if (!dono.equals(quem))
            return "403 DEPOIS de rodar";
        return "200";
    }

    static String estornar(int valor) {
        if (!tem("SCOPE_pedidos:write"))
            return "403 na porta";
        // @PreAuthorize: decide antes do método
        if (!tem("ROLE_FINANCEIRO") || valor > 1000)
            return "403 ANTES de rodar";
        System.out.println("  INSERT estorno " + valor);
        return "200";
    }

    public static void main(String[] args) {
        System.out.println("bruno lê o pedido da ana:");
        System.out.println("  -> " + ler("bruno", "ana"));
        System.out.println("bruno estorna 500:");
        System.out.println("  -> " + estornar(500));
        System.out.println("bruno estorna 5000:");
        System.out.println("  -> " + estornar(5000));
    }
}
```

```output
bruno lê o pedido da ana:
  SELECT pedido 42
  -> 403 DEPOIS de rodar
bruno estorna 500:
  INSERT estorno 500
  -> 200
bruno estorna 5000:
  -> 403 ANTES de rodar
```

```notes
15 = "O método já rodou: o SELECT está na saída. Se ele gravasse, a gravação teria acontecido."
17 = "Negou depois de o método rodar: por isso o `@PostAuthorize` só serve em leitura."
27 = "Negou antes: sem INSERT na saída. A regra vê o `valor` porque roda antes."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Do token às authorities

- Escopo diz o que o app pode fazer em nome do usuário; papel diz quem o usuário é. O conversor padrão só lê o escopo.
- Papel que o provedor põe em outra claim é ignorado, e o resultado é 403, não 401.
- Para os dois, combino dois conversores num DelegatingJwtGrantedAuthoritiesConverter.
- O jwt() do spring-security-test usa o conversor padrão dele, não o meu bean.

## ideia.md

```md
# Do token às authorities
- Como copiar o crachá de três parceiros para a pulseira da casa: se o conversor só olha o verso, o cargo de quem tem etiqueta se perde.
- **Escopo**: o que o app pode fazer em nome do usuário. **Papel**: quem o usuário é na empresa. Uma API (Application Programming Interface, Interface de Programação de Aplicações) madura costuma exigir os dois.
- O conversor padrão de JWT (JSON Web Token, Token Web em JSON) só lê `scope` ou `scp` e põe `SCOPE_`. Papéis (`roles`, `groups`, `realm_access.roles`) são ignorados: dá **403**, não 401.
- Para os dois: dois `JwtGrantedAuthoritiesConverter` num `DelegatingJwtGrantedAuthoritiesConverter`.
- Com um prefixo só, bastam as propriedades do Boot: `authority-prefix` e `authorities-claim-name`.
- No teste, o `jwt()` do spring-security-test monta a autenticação sem decoder e com o conversor padrão dele, não o seu bean: passe `.authorities(...)`.
```

```notes
6 = "`authorities-claim-name` só alcança claim de 1º nível: o `realm_access.roles` do Keycloak pede conversor próprio."
```

```panel
kind = "table"
title = "O que o conversor entrega"
header = ["No token", "Padrão", "Com conversor de papéis"]
rows = [
  ["`scope: \"pedidos:read\"`", "`SCOPE_pedidos:read`", "igual, se combinado"],
  ["`roles: [\"FINANCEIRO\"]`", "nada", "`ROLE_FINANCEIRO`"],
  ["`roles: [\"admin\"]`", "nada", "`ROLE_admin`: o `hasRole(\"admin\")` casa, o `hasRole(\"ADMIN\")` não"],
]
```

## Conversor.java

```java
import java.util.List;
import org.springframework.security.oauth2.jwt.Jwt;
import org.springframework.security.oauth2
    .server.resource.authentication.*;

public class Conversor {
    public static void main(String[] args) {
        var jwt = Jwt.withTokenValue("t")
            .header("alg", "none")
            .claim("scope", "pedidos:read pedidos:write")
            .claim("roles", List.of("FINANCEIRO"))
            .build();
        var padrao = new JwtAuthenticationConverter();
        System.out.println("padrão:     "
            + padrao.convert(jwt).getAuthorities());

        var esc = new JwtGrantedAuthoritiesConverter();
        var pap = new JwtGrantedAuthoritiesConverter();
        pap.setAuthoritiesClaimName("roles");
        pap.setAuthorityPrefix("ROLE_");
        var conv = new JwtAuthenticationConverter();
        conv.setJwtGrantedAuthoritiesConverter(
            new DelegatingJwtGrantedAuthoritiesConverter(
                esc, pap));
        System.out.println("delegating: "
            + conv.convert(jwt).getAuthorities());
    }
}
```

```output
padrão:     [SCOPE_pedidos:read, SCOPE_pedidos:write]
delegating: [SCOPE_pedidos:read, SCOPE_pedidos:write, ROLE_FINANCEIRO]
```

```notes
11 = "O token tem a claim `roles`, mas o conversor padrão nem olha para ela."
20 = "`ROLE_` é o que o `hasRole` procura."
22 = "O `Delegating` junta os dois: escopos com `SCOPE_` e papéis com `ROLE_`."
```

## incidente-papel-sumiu.txt

{{quiz:c3-incident-1}}

# Serviço chamando serviço

- Sem usuário, o serviço usa client credentials; o gerenciador reaproveita o token até faltarem 60 s para vencer.
- O token é indexado por registro e principal: dentro da requisição de um usuário, sem fixar o principal, vira um token por pessoa.
- Fora de requisição (@Scheduled, fila), o gerenciador padrão falha: uso o AuthorizedClientServiceOAuth2AuthorizedClientManager.
- Vários emissores: lista fechada em fromTrustedIssuers, nunca startsWith.

## ideia.md

```md
# O serviço pede o próprio token
- Como o motoboy com crachá de visitante: reaproveitado até vencer, sem pedir outro a cada viagem.
- Sem usuário, o serviço usa **client credentials**. O `OAuth2AuthorizedClientManager` reaproveita o token e só pede outro quando faltam menos de 60 s.
- No `RestClient`, o `OAuth2ClientHttpRequestInterceptor` pendura o token, e cada chamada diz o registro: `clientRegistrationId("estoque")`.
- O token é indexado por registro **e principal**. Dentro da requisição de um usuário, o principal é a pessoa: um token por usuário. Fixe com `principal("pedidos-api")`.
- O gerenciador padrão lê a `HttpServletRequest` atual. Fora de requisição (`@Scheduled`, fila), use o `AuthorizedClientServiceOAuth2AuthorizedClientManager`.
- Vários emissores: `fromTrustedIssuers` com **lista fechada**, nunca `startsWith`.
```

```notes
4 = "O interceptor existe desde o Spring Security 6.4 (Boot 3.4). Antes era um interceptor escrito à mão."
```

```panel
kind = "table"
title = "As peças"
caption = "Para fixar o principal, o interceptor usa o `RequestAttributePrincipalResolver`."
header = ["Peça", "Papel"]
rows = [
  ["registro (`client_credentials`, scope, `issuer-uri`)", "diz de onde vem o token"],
  ["`OAuth2AuthorizedClientManager`", "obtém e reaproveita"],
  ["`OAuth2ClientHttpRequestInterceptor`", "pendura o token no `RestClient`"],
]
```

## CrachaDeServico.java

```java
import java.util.*;

public class CrachaDeServico {
    record Token(String valor, long exp) { }
    static Map<String, Token> cache = new HashMap<>();
    static int idas;

    static Token token(String principal, long agora) {
        var chave = "estoque|" + principal;
        var t = cache.get(chave);
        if (t == null || t.exp() - agora < 60) {
            idas++;   // vai ao /token
            t = new Token("tk-" + idas, agora + 300);
            cache.put(chave, t);
        }
        return t;
    }

    static void rodar(String nome, List<String> quem) {
        cache.clear();
        idas = 0;
        for (var p : quem) token(p, 0);
        System.out.println(nome + ": chamadas="
            + quem.size() + ", idas=" + idas);
    }

    public static void main(String[] args) {
        rodar("principal fixo", Collections.nCopies(
            6, "pedidos-api"));
        rodar("por usuário", List.of("ana", "bruno",
            "carla", "ana", "bruno", "carla"));

        cache.clear();
        idas = 0;
        token("pedidos-api", 0);
        token("pedidos-api", 200);  // faltam 100 s: reusa
        token("pedidos-api", 250);  // faltam 50 s: renova
        System.out.println("relógio: idas=" + idas);
    }
}
```

```output
principal fixo: chamadas=6, idas=1
por usuário: chamadas=6, idas=3
relógio: idas=2
```

```notes
9 = "A chave é registro + principal. É aqui que o usuário entra sem ser chamado."
11 = "Faltando menos de 60 s para vencer, pede outro. Senão, reaproveita."
```

## incidente-job-noturno.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Authorization Server com os padrões do Boot gera a chave na subida: em duas réplicas, metade dos tokens volta 401.
- Com um backend intermediário, o navegador só recebe um cookie HttpOnly e os tokens ficam no servidor.
- O @MockitoBean entrega o mock sem o proxy de segurança: o teste passa com a regra quebrada.

## incidente-replicas.log

{{quiz:c5-incident-1}}

## bff.md

```md
# Tokens fora do navegador e o usuário no 3º serviço
- Tudo que o SPA (Single-Page Application, Aplicação de Página Única) guarda em `localStorage` um script injetado lê: XSS (Cross-Site Scripting, Script entre Sites). Inclusive o refresh token.
- O **BFF** (Backend for Frontend, Backend para o Frontend) guarda os tokens no servidor e entrega ao navegador só um cookie `HttpOnly`.
- O preço: o CSRF (Cross-Site Request Forgery, Falsificação de Requisição entre Sites) volta, porque o cookie vai sozinho, e o BFF vira um componente com estado.
- Chamar o 3º serviço com o usuário: repassar o token espalha um token de outra audiência. **Token exchange** troca por um novo.
```

```panel
kind = "table"
title = "Repassar ou trocar"
caption = "O token exchange é a RFC (Request for Comments, Pedido de Comentários) 8693. No Spring: `TokenExchangeOAuth2AuthorizedClientProvider`, desde o 6.3."
header = ["Opção", "Como funciona", "Custo"]
rows = [
  ["Repassar o token", "manda adiante o mesmo bearer", "audiência errada; token vazado abre vários serviços"],
  ["Token exchange", "token novo: o usuário em `sub`, o serviço em `act`", "o servidor de autorização precisa suportar"],
]
```

```panel
kind = "list"
title = "E no teste do @PreAuthorize"
items = [
  "O proxy de segurança nasce no pós-processamento do bean, quando o contexto cria o bean.",
  "O `@MockitoBean` registra o mock direto no contexto e pula esse passo. O `@MockitoSpyBean` embrulha o bean real e mantém o proxy.",
]
```
