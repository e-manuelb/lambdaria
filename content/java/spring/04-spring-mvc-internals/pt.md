+++
title = "Spring MVC por dentro"
npc = "Floricultora Jacinta"
hello = [
  "Todo buquê passa pela mesma bancada, sempre na mesma ordem.",
  "Se o cliente quer um papel que eu não tenho, melhor saber antes de cortar as flores.",
]
after = "Recuse na porta o que não dá para entregar. Flor cortada não volta ao pé."

[techniques.consumes-produces]
name = "consumes e produces na rota"
desc = "Declare consumes e produces na rota de escrita: o 415 ou o 406 sai no HandlerMapping, antes do método e do INSERT."

[techniques.filter-error]
name = "Erro de filtro fora do advice"
desc = "Exceção lançada num filtro não chega ao @ControllerAdvice; trate e responda no próprio filtro, como faz o ExceptionTranslationFilter."

[techniques.route-interceptor]
name = "Interceptor para regra de rota"
desc = "Regra que depende do endpoint vai num HandlerInterceptor, que recebe o HandlerMethod; o filtro não sabe qual método vai rodar."
+++

# O caminho fixo da requisição

- Uma thread do Tomcat leva o pedido do início ao fim: filtros, DispatcherServlet, mapping, preHandle, argumentos, validação, o meu método, conversor de saída, postHandle, afterCompletion.
- JSON ilegível (400), Content-Type sem conversor (415) e validação (400) param antes do meu método.
- Sem produces, o 406 só sai na escrita, depois do INSERT. Com consumes e produces na rota, o HandlerMapping recusa antes de tudo.

## ideia.md

```md
# Uma thread leva o pedido até o fim
- Uma thread do Tomcat segura a requisição **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) do início à resposta, no **MVC** (Model-View-Controller, Modelo-Visão-Controlador).
- Há um servlet só, o **DispatcherServlet** (front controller): ele delega a beans de estratégia.
- O **HandlerMapping** acha o método. O **HandlerAdapter** resolve os argumentos e chama.
- O corpo, em **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript), só é lido na resolução do `@RequestBody`.
- Sem `produces`, o `Accept` (por exemplo **XML**, Extensible Markup Language, Linguagem de Marcação Extensível) só é olhado **na escrita** da resposta. Com `produces`, e `consumes` para o `Content-Type`, o HandlerMapping já recusa antes, com 406 ou 415.
```

```panel
kind = "flow"
title = "As 9 etapas e onde nasce cada erro"
steps = [
  "Filtros",
  "HandlerMapping",
  "preHandle",
  "Argumentos e corpo",
  "Validação",
  "Seu método",
  "Conversor de saída",
  "postHandle",
  "afterCompletion",
]
```

## Pipeline.java

```java
import java.util.*;

public class Pipeline {
    static class Erro extends RuntimeException {
        final int status;
        Erro(int s) { status = s; }
    }

    static List<String> banco = new ArrayList<>();
    static Set<String> rodou;

    static String v(String etapa) {
        return rodou.contains(etapa) ? "sim" : "não";
    }

    static void despachar(String nome, String corpo,
            String accept, boolean produces) {
        boolean json = accept.contains("json");
        System.out.println("== " + nome);
        banco.clear();
        rodou = new HashSet<>();
        int status = 201;
        try {
            if (produces && !json)       // 2. mapping
                throw new Erro(406);
            rodou.add("preHandle");      // 3
            if (!corpo.endsWith("}"))    // 4. lê o corpo
                throw new Erro(400);
            banco.add("pedido");         // 5. INSERT
            if (!json)                   // 6. escreve
                throw new Erro(406);
            rodou.add("postHandle");     // 7
        } catch (Erro e) {
            status = e.status;
        }
        if (rodou.contains("preHandle"))
            rodou.add("afterCompletion");
        System.out.println(status + ": preHandle "
            + v("preHandle") + ", postHandle "
            + v("postHandle") + ", afterCompletion "
            + v("afterCompletion"));
        System.out.println("pedido gravado? "
            + (banco.isEmpty() ? "não" : "sim"));
    }

    public static void main(String[] args) {
        String ok = "application/json";
        String xml = "application/xml";
        despachar("tudo certo", "{}", ok, false);
        despachar("JSON quebrado", "{", ok, false);
        despachar("xml, sem produces", "{}", xml, false);
        despachar("xml, com produces", "{}", xml, true);
    }
}
```

```output
== tudo certo
201: preHandle sim, postHandle sim, afterCompletion sim
pedido gravado? sim
== JSON quebrado
400: preHandle sim, postHandle não, afterCompletion sim
pedido gravado? não
== xml, sem produces
406: preHandle sim, postHandle não, afterCompletion sim
pedido gravado? sim
== xml, com produces
406: preHandle não, postHandle não, afterCompletion não
pedido gravado? não
```

```notes
27 = "O corpo só é lido aqui. JSON quebrado para na etapa 4, antes do método."
30 = "Só aqui alguém olha o Accept. Sem produces, o INSERT da linha anterior já aconteceu."
33 = "A exceção virou resposta: por isso o afterCompletion recebe ex = null, e o postHandle nem roda."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Filtro, interceptor ou advice

- O filtro roda antes do Spring MVC e vê tudo, mas não sabe qual método atende: correlação, segurança e métricas HTTP.
- O HandlerInterceptor roda depois do mapping e recebe o HandlerMethod com as anotações: regra por endpoint.
- O @ControllerAdvice vive dentro do DispatcherServlet: exceção lançada num filtro não passa por ele e cai no /error.

## ideia.md

```md
# Escolha pelo que cada um enxerga
- Do mais externo ao mais interno: filtro, interceptor, aspecto, advice.
- O **filtro** vê tudo, mas não sabe qual método atende: **MDC** (Mapped Diagnostic Context, Contexto de Diagnóstico Mapeado) de correlação, segurança, métricas.
- O **interceptor** recebe o `HandlerMethod`: regra por endpoint.
- O **aspecto** (**AOP**, Aspect-Oriented Programming, Programação Orientada a Aspectos) não vê HTTP e vale fora da web.
- Exceção que escapa de um filtro sobe ao Tomcat, que depois despacha para o `/error` e só lá escreve o 500. Até então, o status da resposta ainda é 200.
```

```notes
5 = "O proxy por dentro está na Ilha da JVM."
```

```panel
kind = "table"
title = "Quatro lugares"
header = ["Mecanismo", "Onde roda", "Enxerga", "Bom para"]
rows = [
  ["filtro", "antes do DispatcherServlet", "requisição e resposta crua", "correlação, segurança, métricas"],
  ["interceptor", "depois do mapping", "HandlerMethod e anotações", "regra por endpoint"],
  ["aspecto", "em volta de um bean", "métodos, não HTTP", "transação, auditoria"],
  ["advice", "dentro do DispatcherServlet", "exceções dos handlers", "traduzir erro em resposta"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Quem traduz a exceção

- A exceção do handler percorre os HandlerExceptionResolvers em ordem, e o primeiro que resolve ganha.
- O problemdetails.enabled só cobre exceções do próprio Spring MVC. As minhas precisam de @ExceptionHandler com ProblemDetail, e um pega-tudo para Exception.
- @Valid falha em 400 sem listar os campos. @Validated num @Service lança ConstraintViolationException: 500.

## ideia.md

```md
# A cadeia de resolvers
- Ordem: `@ExceptionHandler` (do controller, depois do advice), `@ResponseStatus` e as exceções padrão do MVC.
- `spring.mvc.problemdetails.enabled` registra um advice que estende `ResponseEntityExceptionHandler`: só cobre exceções do Spring MVC.
- As suas saem em problem+json se o seu `@ExceptionHandler` devolver `ProblemDetail`. O resto cai no `/error`.
- O 400 padrão do `@Valid` diz só "Invalid request content.", sem os campos. Cada exceção do MVC tem um método `handle...` nesse advice que você pode sobrescrever: o do `@Valid` é `handleMethodArgumentNotValid`.
- O service não sabe de HTTP: quem escolhe 409 é o advice.
```

```panel
kind = "table"
title = "Quem responde cada uma"
caption = "O formato é a **RFC** (Request for Comments, Pedido de Comentários) 9457; o `type` é uma **URI** (Uniform Resource Identifier, Identificador Uniforme de Recursos) estável."
header = ["Exceção", "Quem resolve", "Resposta"]
rows = [
  ["`HttpMessageNotReadable`", "advice do Boot", "400 problem+json"],
  ["`EstoqueInsuficiente`", "seu `@ExceptionHandler`", "409 problem+json"],
  ["`IllegalStateException`", "ninguém: `BasicErrorController`", "500 com timestamp, status, error e path"],
  ["`ConstraintViolationException`, de `@Validated` num `@Service`", "ninguém: o MVC não a conhece", "500 no `/error`"],
]
```

## Resolvers.java

```java
import java.util.*;
import java.util.function.Function;

public class Resolvers {
    static class NaoLegivel extends RuntimeException {}
    static class Estoque extends RuntimeException {}
    static final String SEM = "ninguém: /error, 500 json";

    // cada resolver devolve a resposta, ou null
    static void tratar(
            List<Function<Exception, String>> cadeia,
            Exception e) {
        String resp = null;
        for (var r : cadeia) {
            resp = r.apply(e);
            if (resp != null) break;
        }
        if (resp == null) resp = SEM;
        System.out.println(e.getClass().getSimpleName()
            + " -> " + resp);
    }

    public static void main(String[] args) {
        Function<Exception, String> advice = e ->
            e instanceof NaoLegivel ? "400 problem+json"
            : e instanceof Estoque
                ? "409 problem+json" : null;
        Function<Exception, String> pegaTudo =
            e -> "500 problem+json, sem a mensagem";
        var erros = List.of(new NaoLegivel(),
            new Estoque(), new IllegalStateException());

        System.out.println("== sem pega-tudo");
        for (var e : erros) tratar(List.of(advice), e);
        System.out.println("== com pega-tudo");
        for (var e : erros)
            tratar(List.of(advice, pegaTudo), e);
    }
}
```

```output
== sem pega-tudo
NaoLegivel -> 400 problem+json
Estoque -> 409 problem+json
IllegalStateException -> ninguém: /error, 500 json
== com pega-tudo
NaoLegivel -> 400 problem+json
Estoque -> 409 problem+json
IllegalStateException -> 500 problem+json, sem a mensagem
```

```notes
14 = "O primeiro resultado não nulo ganha: os seguintes nem são consultados."
18 = "Nulo em toda a cadeia: a exceção sobe ao Tomcat e cai no /error."
```

## incidente-dois-formatos.log

{{quiz:c3-incident-1}}

# Threads: o limite que ninguém via

- No MVC cada requisição segura uma thread do Tomcat (200 por padrão). Pela Lei de Little: em andamento = chegada por segundo × tempo de resposta.
- Com virtual threads cada requisição ganha uma virtual thread e o threads.max deixa de valer. O código continua bloqueante.
- O pool de 200 era um freio implícito: sem ele o gargalo vai para o Hikari, e preciso de limite explícito e timeout curto.

## ideia.md

```md
# Cada requisição segura uma thread
- Limites do Tomcat: `threads.max` 200, `accept-count` 100, `max-connections` 8192.
- **Lei de Little**: com 200 threads e 100 ms, o teto é ~2.000 req/s. Se o parceiro passa a levar 2 s, ~100 req/s.
- Com `spring.threads.virtual.enabled=true`, cada requisição ganha uma virtual thread e o `threads.max` deixa de valer. O código continua bloqueante e não fica mais rápido: só cabem mais esperas juntas.
- O pool de 200 era um **freio implícito**. Sem ele, o gargalo vai para o pool do **JDBC** (Java Database Connectivity, Conectividade Java com Banco de Dados): 10 conexões no Hikari. O limite tem de ser explícito: semáforo por dependência e timeout curto.
```

```notes
4 = "Pinning e o porquê da virtual thread já estão na Ilha da JVM."
```

## Capacidade.java

```java
public class Capacidade {
    static final int THREADS = 200;
    static final int CONEXOES = 10; // pool do Hikari

    // Lei de Little: em voo = chegada x tempo
    static long teto(double segundos) {
        return Math.round(THREADS / segundos);
    }

    public static void main(String[] args) {
        System.out.println("200 threads, 100 ms: teto de "
            + teto(0.1) + " req/s");
        System.out.println("200 threads, 2 s: teto de "
            + teto(2) + " req/s");
        long emVoo = Math.round(500 * 0.2);
        System.out.println("virtual: " + emVoo
            + " em voo para " + CONEXOES + " conexões");
    }
}
```

```output
200 threads, 100 ms: teto de 2000 req/s
200 threads, 2 s: teto de 100 req/s
virtual: 100 em voo para 10 conexões
```

```panel
kind = "bars"
title = "Em voo contra conexões"
caption = "Cada requisição em voo quer uma conexão: 90 esperam na fila do Hikari."
unit = ""
items = [
  { label = "em voo", value = 100.0, color = "erro", text = "100" },
  { label = "conexões", value = 10.0, color = "ok", text = "10" },
]
```

## incidente-hikari.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Um parâmetro próprio, como CurrentUser, é um HandlerMethodArgumentResolver registrado em addArgumentResolvers: o mesmo mecanismo do @RequestBody.
- Restrição direto num parâmetro liga a validação de método: até o corpo inválido sai como HandlerMethodValidationException.
- DeferredResult e SseEmitter liberam a thread do Tomcat, não a conexão. WebFlux só vale para streaming e muitas conexões longas.

## Argumentos.java

```java
import java.util.*;

public class Argumentos {
    record CurrentUser(String nome) {}

    // o SecurityContext mora na thread da requisição
    static final ThreadLocal<CurrentUser> CONTEXTO =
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
                Class<?> t, String rota) {
            return Long.parseLong(rota);
        }
    }

    static class UsuarioAtual implements Resolver {
        public boolean supportsParameter(Class<?> t) {
            return t == CurrentUser.class;
        }
        public Object resolveArgument(
                Class<?> t, String rota) {
            return CONTEXTO.get();
        }
    }

    static String buscar(long id, CurrentUser user) {
        return "pedido " + id + " de " + user.nome();
    }

    public static void main(String[] args) {
        CONTEXTO.set(new CurrentUser("ana")); // o filtro
        var resolvers = List.of(new PathId(),
            new UsuarioAtual());
        var tipos = List.<Class<?>>of(long.class,
            CurrentUser.class);
        var args2 = new ArrayList<>();
        for (var t : tipos)
            for (var r : resolvers)
                if (r.supportsParameter(t)) {
                    args2.add(r.resolveArgument(t, "42"));
                    break;
                }
        System.out.println("argumentos: " + args2);
        System.out.println(
            buscar((long) args2.get(0),
                (CurrentUser) args2.get(1)));
    }
}
```

```output
argumentos: [42, CurrentUser[nome=ana]]
pedido 42 de ana
```

```notes
7 = "O SecurityContext mora na thread da requisição, preenchido pelo filtro do Security a partir do **JWT** (JSON Web Token, Token Web em JSON)."
41 = "No Spring: WebMvcConfigurer.addArgumentResolvers."
```

## mais-fundo.md

```md
# Validação de método, async e WebFlux
- Restrição direto num parâmetro (`@Min` num `@RequestParam`) liga a **validação de método**: até o corpo inválido sai como `HandlerMethodValidationException`.
- `@Validated` na classe do controller volta ao proxy AOP e à `ConstraintViolationException`.
- `DeferredResult` e `SseEmitter` (**SSE**, Server-Sent Events, Eventos Enviados pelo Servidor) liberam a thread, não a conexão. Registre `onCompletion`, `onTimeout` e `onError`, ou os emitters mortos se acumulam.
- WebFlux só vale a troca para streaming e muitas conexões longas, não para CRUD com JDBC.
```

```panel
kind = "table"
title = "Qual exceção sai"
header = ["Situação", "Exceção", "Status"]
rows = [
  ["`@Valid` no corpo", "MethodArgumentNotValid", "400"],
  ["restrição direto no parâmetro", "HandlerMethodValidation", "400"],
  ["`@Validated` no service", "ConstraintViolation", "500"],
]
```

```panel
kind = "list"
title = "Novidade do Spring Framework 7"
items = [
  "Versionamento nativo: `version = \"1.1+\"`. Cabeçalho ausente sem default dá 400.",
]
```
