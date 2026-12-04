+++
title = "Build, módulos e logs"
npc = "Seu Tomé do Almoxarifado"
hello = [
  "Três empreiteiros, três modelos de parafuso, uma prateleira só.",
  "E quem anota no diário sem o número do pedido não anota nada. Senta aí.",
]
after = "Confira a árvore antes de culpar a fábrica. E log sempre com {}."

[techniques.version-mediation]
name = "Mediação de versões"
desc = "Maven escolhe a mais próxima (empate: a 1ª declarada), Gradle a maior; fixe com BOM ou strictly e confira na árvore."

[techniques.parameterized-log]
name = "Log com {}"
desc = "Use log.debug(\"pedido {}\", p): a mensagem só é montada se o nível estiver ativo."

[techniques.mdc-across-threads]
name = "MDC atravessa threads"
desc = "O MDC é por thread: copie o contexto para o @Async com um TaskDecorator e limpe no finally."
+++

# Uma versão só na prateleira

- Cada biblioteca traz as suas, e só uma versão de cada vai para o classpath.
- Maven: vence a declaração mais perto, e no empate a declarada primeiro. Gradle: vence a maior versão pedida.
- Nenhum confere compatibilidade: quebra rodando (NoSuchMethodError), não compilando.

## ideia.md

```md
# Uma versão só na prateleira
- Seu Tomé guarda **um** modelo de parafuso, mesmo com três empreiteiros pedindo modelos diferentes. No build é igual.
- Cada biblioteca traz as suas (as **transitivas**). Um SDK (Software Development Kit, Kit de Desenvolvimento de Software) de pagamentos pede a json-lib 2.0; o de relatórios, a 1.2.
- Só **uma** vai para o classpath.
- **Maven**: vence a declaração mais perto do projeto. Empatou, vence a declarada primeiro.
- **Gradle**: vence a maior versão pedida, sem olhar ordem nem profundidade.
- Nenhum confere se a vencedora serve a todos. Quebra **rodando**: `NoSuchMethodError`.
```

```notes
7 = "Compilado contra a 2.0, rodando com a 1.2: o método existe no seu editor, não no jar que subiu."
```

```panel
kind = "table"
title = "Quem vence, e o risco"
header = ["Regra", "Risco"]
rows = [
  ["**Maven**: a mais perto; empate, a 1ª declarada", "Rebaixar a versão só por causa da ordem no pom"],
  ["**Gradle**: a maior pedida", "Subir para uma versão que quebra quem pedia a menor"],
]
```

## Mediacao.java

```java
import java.util.*;

public class Mediacao {
    // quem pede json-lib e a que profundidade
    record Pedido(String quem, int prof, String v) {}

    // Maven: mais perto vence; empate, o 1º
    static String maven(List<Pedido> ps) {
        Pedido vence = ps.get(0);
        for (Pedido p : ps)
            if (p.prof() < vence.prof()) vence = p;
        return vence.v();
    }

    // Gradle: vence a maior versão pedida
    static String gradle(List<Pedido> ps) {
        Comparator<Pedido> porVersao = Comparator
            .comparing(p -> Double.valueOf(p.v()));
        return Collections.max(ps, porVersao).v();
    }

    static void caso(String nome, Pedido... ps) {
        var l = List.of(ps);
        System.out.printf("%-20s Maven %s | Gradle %s%n",
            nome, maven(l), gradle(l));
    }

    public static void main(String[] args) {
        var sdk = new Pedido("pagamentos-sdk", 2, "2.0");
        var rel = new Pedido("relatorios", 2, "1.2");
        var eu = new Pedido("o projeto", 1, "1.8");
        caso("sdk primeiro", sdk, rel);
        caso("relatorios primeiro", rel, sdk);
        caso("direta 1.8", sdk, rel, eu);
    }
}
```

```output
sdk primeiro         Maven 2.0 | Gradle 2.0
relatorios primeiro  Maven 1.2 | Gradle 2.0
direta 1.8           Maven 1.8 | Gradle 2.0
```

```notes
11 = "`<` estrito: no empate fica quem veio primeiro, como no Maven."
34 = "No Gradle, versão declarada é só um mínimo: 1.8 vira 1.8 -> 2.0."
```

```panel
kind = "text"
title = "O mvn dependency:tree -Dverbose real"
caption = "Mediação de verdade, com o grupo omitido. Procure \"omitted for conflict\"."
lines = [
  "`pedidos:1.0`",
  "`+- relatorios:1.0:compile`",
  "`|  \\- json-lib:1.2:compile`",
  "`+- pagamentos-sdk:1.0:compile`",
  "`|  \\- (json-lib:2.0:compile - omitted for conflict with 1.2)`",
  "`\\- notificacoes-client:1.0:compile`",
  "`   \\- http-core:1.0 > (json-lib:1.5 - omitted for conflict with 1.2)`",
]
```

# Mandar na versão e achar o culpado

- Diagnóstico em passos: quem tem a classe, dependency:tree -Dverbose ou dependencyInsight, ver o "omitted for conflict", corrigir e impedir que volte.
- dependencyManagement e BOM reescrevem a versão onde ela aparecer, sem adicionar dependência.
- Enforcer e failOnVersionConflict transformam conflito em erro de build, não em madrugada.

## ideia.md

```md
# Mandar na versão
- **dependencyManagement** reescreve a versão onde ela aparecer. Não adiciona nada.
- Um **BOM** (Bill of Materials, Lista de Materiais) é um pom só de versões. O parent do Spring Boot já é um: por isso o starter vem sem versão.
- No Gradle: `platform(bom)` importa o BOM; `strictly` fixa, até para baixo.
- O **Enforcer** (`requireUpperBoundDeps`) e o `failOnVersionConflict` fazem o conflito quebrar o build.
- Corrigiu? Só a árvore confirma.
```

```notes
3 = "O BOM da Amazon alinha s3, sqs e dynamodb numa versão só: importe com scope import."
4 = "Sem strictly, versão no Gradle é mínimo e a maior continua vencendo."
```

```panel
kind = "list"
title = "Quem trouxe essa versão?"
items = [
  "`mvn dependency:tree -Dverbose -Dincludes=grupo:artefato`",
  "`gradle dependencyInsight --dependency json-lib --configuration runtimeClasspath`",
  "No Gradle: `platform(...)`, `strictly(\"2.0\")` e `resolutionStrategy.failOnVersionConflict()`.",
]
```

## incidente-sdk.log

{{quiz:c2-incident-1}}

## FixarVersao.java

```java
import java.util.*;

public class FixarVersao {
    record Pedido(String quem, int prof, String v) {}

    // Maven sem regra: mais perto vence; empate, o 1º
    static String maven(List<Pedido> ps) {
        Pedido vence = ps.get(0);
        for (Pedido p : ps)
            if (p.prof() < vence.prof()) vence = p;
        return vence.v();
    }

    // dependencyManagement: ignora ordem e profundidade
    static String resolver(List<Pedido> ps,
                           Map<String, String> gerido) {
        return gerido.getOrDefault("json-lib", maven(ps));
    }

    // Enforcer: ninguém pode pedir mais que o escolhido
    static String enforcer(List<Pedido> ps, String v) {
        for (Pedido p : ps)
            if (p.v().compareTo(v) > 0)
                return "FALHA " + p.quem() + " pede "
                    + p.v() + ", recebeu " + v;
        return "ok";
    }

    public static void main(String[] args) {
        var rel = new Pedido("relatorios", 2, "1.2");
        var sdk = new Pedido("pagamentos-sdk", 2, "2.0");
        var ps = List.of(rel, sdk);
        String solta = resolver(ps, Map.of());
        System.out.println("sem regra: " + solta);
        System.out.println("gerenciada 2.0: "
            + resolver(ps, Map.of("json-lib", "2.0")));
        System.out.println("enforcer: "
            + enforcer(ps, solta));
    }
}
```

```output
sem regra: 1.2
gerenciada 2.0: 2.0
enforcer: FALHA pagamentos-sdk pede 2.0, recebeu 1.2
```

```notes
15 = "A regra explícita ignora ordem e profundidade: é o dependencyManagement."
23 = "O Enforcer compara o escolhido com o que cada um pediu: quem pediu mais derruba o build."
```

# O que o módulo esconde

- Módulo declara requires (de quem depende), exports (o que mostra) e opens (o que libera à reflexão).
- Serviço Spring Boot roda no classpath, no unnamed module, e quase nunca escreve module-info.
- O efeito que se sente é o JDK 17 fechar os internos: InaccessibleObjectException pede biblioteca nova, --add-opens é paliativo.

## ideia.md

```md
# Salas e prédios
- O pacote agrupa classes. Antes do Java 9, toda classe `public` de qualquer jar era acessível, até as internas.
- O módulo (`module-info.java`) é o prédio com portaria: **requires** (de quem depende), **exports** (o que mostra), **opens** (o que libera à reflexão).
- O JDK (Java Development Kit, Kit de Desenvolvimento Java) é modular desde o 9: `java.base`, `java.sql`.
- O JPMS (Java Platform Module System, Sistema de Módulos da Plataforma Java) quase não aparece no Spring Boot: o serviço roda no classpath.
- O que se sente é o JDK 17 ter fechado os internos (JEP, JDK Enhancement Proposal, Proposta de Melhoria do JDK, número 403).
```

```notes
4 = "Por ser modular, o `jlink` monta um runtime só com os módulos que o app usa."
```

```panel
kind = "table"
title = "module-info em 3 palavras"
header = ["Palavra", "Exemplo (br.com.loja.pix)", "Efeito"]
rows = [
  ["requires", "`requires java.net.http;`", "Depende desse módulo"],
  ["exports", "`exports br.com.loja.pix.api;`", "Outros usam esse pacote"],
  ["opens", "`opens br.com.loja.pix.api.dto;`", "Libera reflexão só nele"],
]
```

## ModulosNaPratica.java

```java
import java.lang.reflect.Field;

public class ModulosNaPratica {
    public static void main(String[] args)
            throws Exception {
        // 1) toda classe mora num módulo
        System.out.println("String: "
            + String.class.getModule());
        var meu = ModulosNaPratica.class.getModule();
        System.out.println("esta classe: "
            + (meu.isNamed() ? meu.getName()
                             : "unnamed module"));

        // 2) o módulo declara o que exporta
        Module base = String.class.getModule();
        System.out.println("exporta java.lang? "
            + base.isExported("java.lang"));
        System.out.println("exporta jdk.internal.misc? "
            + base.isExported("jdk.internal.misc"));

        // 3) encapsulamento forte (JDK 17+)
        Field valor = String.class
            .getDeclaredField("value");
        try {
            valor.setAccessible(true);
            System.out.println("abriu (não deveria)");
        } catch (RuntimeException e) {
            System.out.println("setAccessible -> "
                + e.getClass().getSimpleName());
        }
    }
}
```

```output
String: module java.base
esta classe: unnamed module
exporta java.lang? true
exporta jdk.internal.misc? false
setAccessible -> InaccessibleObjectException
```

```notes
12 = "Seu código no classpath cai aqui: é o caso de quase todo serviço Spring Boot."
25 = "Achar o campo funciona; abrir é que não. Só o dono do pacote (o `java.base`) o abre num `opens`. De fora, só a flag `--add-opens`, um remendo."
```

## incidente-jdk17.log

{{quiz:c3-incident-1}}

# Log barato e útil

- SLF4J é a fachada: código e bibliotecas dependem dela, e o backend (Logback ou Log4j2) vem do classpath.
- Com {}, a mensagem só é montada se o nível estiver ativo. Com +, o toString() roda sempre.
- A exceção vai por último, sem {}. Nada de dado pessoal no log.

## ideia.md

```md
# Fachada, nível e argumento
- **SLF4J** (Simple Logging Facade for Java, Fachada Simples de Logging para Java) é a fachada. O código chama ela; o backend (Logback, padrão do Boot, ou Log4j2) vem do classpath.
- Por isso biblioteca nunca impõe backend. Ponto extra: no Log4Shell, trocar de backend sem mexer no código importou.
- `log.debug("pedido {}", p)` só monta a mensagem com o nível ativo. Com `+`, o `toString()` roda sempre.
- A exceção vai **por último**, sem `{}`: assim sai o stack trace.
- Nunca documento, token ou cartão: log é dado pessoal sob a LGPD (Lei Geral de Proteção de Dados).
```

```panel
kind = "table"
title = "Qual nível usar"
header = ["Nível", "Quando"]
rows = [
  ["ERROR", "Alguém precisa agir"],
  ["WARN", "Anormal, mas tratado"],
  ["INFO", "Evento de negócio"],
  ["DEBUG", "Só para investigar"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Parametrizado.java

```java
import java.util.function.Supplier;

public class Parametrizado {
    static int trabalho = 0;
    static final boolean DEBUG = false; // desligado

    static void debug(String msg) {
        if (DEBUG) System.out.println(msg);
    }

    static void debug(String modelo, Supplier<Object> s) {
        if (DEBUG)
            System.out.println(modelo.replace("{}",
                String.valueOf(s.get())));
    }

    // imagine o toString() de uma entidade enorme
    static String resumoCaro() {
        trabalho++;
        return "Pedido{itens=...}";
    }

    public static void main(String[] args) {
        debug("detalhe: " + resumoCaro());
        System.out.println("concatenação com DEBUG"
            + " desligado: trabalho feito = " + trabalho);

        trabalho = 0;
        debug("detalhe: {}", Parametrizado::resumoCaro);
        System.out.println("parametrizado com DEBUG"
            + " desligado: trabalho feito = " + trabalho);
    }
}
```

```output
concatenação com DEBUG desligado: trabalho feito = 1
parametrizado com DEBUG desligado: trabalho feito = 0
```

```notes
11 = "No SLF4J 2: `log.atDebug().addArgument(() -> p.toString()).log(\"pedido {}\")`."
```

# O contexto vai junto

- O MDC é um mapa num ThreadLocal: cada thread tem o seu, e toda linha daquela thread o imprime.
- Filtro põe o requestId e remove no finally. @Async precisa de TaskDecorator, e o clear evita vazar contexto no pool.
- Em produção: log em JSON, com traceId no MDC, sem dado sensível.

## ideia.md

```md
# O contexto é por thread
- **MDC** (Mapped Diagnostic Context, Contexto de Diagnóstico Mapeado) é um mapa num `ThreadLocal`.
- Um filtro põe o `requestId` no começo e remove no `finally`: a thread volta para o pool do Tomcat.
- `@Async` roda noutra thread: o `TaskDecorator` copia o mapa na ida e o restaura lá.
- Sem `clear`, o contexto de um pedido vaza para o próximo: pior que vazio.
- Em produção, log em **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) com `logging.structured.format.console` (Boot 3.4+). O Micrometer Tracing já põe o `traceId` no MDC.
```

```notes
5 = "Thread de pool é reaproveitada: sem clear, o próximo pedido herda o requestId deste."
6 = "Entre serviços ele viaja no header traceparent: assunto da região de observabilidade."
```

```panel
kind = "flow"
title = "Uma requisição"
steps = [
  "filtro: put",
  "controller",
  "service",
  "@Async",
  "finally: remove",
]
```

## incidente-async.log

{{quiz:c5-incident-1}}

## LogComContexto.java

```java
import java.util.*;
import java.util.concurrent.*;

public class LogComContexto {
    // o MDC do SLF4J é isto: um mapa por thread
    static final ThreadLocal<Map<String, String>> MDC =
        ThreadLocal.withInitial(HashMap::new);

    static void log(String msg) {
        System.out.printf("[%s] [pedidoId=%s] %s%n",
            Thread.currentThread().getName(),
            MDC.get().getOrDefault("pedidoId", "-"), msg);
    }

    public static void main(String[] args)
            throws Exception {
        Thread.currentThread().setName("exec-1");
        MDC.get().put("pedidoId", "PED-1042");
        log("pedido recebido");

        var pool = Executors.newSingleThreadExecutor(
            r -> new Thread(r, "pool-frete-1"));
        // 1) outra thread: o contexto não veio
        pool.submit(() -> log("calculando frete")).get();

        // 2) copia ao criar a tarefa, restaura dentro
        var copia = new HashMap<>(MDC.get());
        pool.submit(() -> {
            MDC.get().putAll(copia);
            try { log("calculando frete"); }
            finally { MDC.get().clear(); }
        }).get();
        pool.shutdown();
    }
}
```

```output
[exec-1] [pedidoId=PED-1042] pedido recebido
[pool-frete-1] [pedidoId=-] calculando frete
[pool-frete-1] [pedidoId=PED-1042] calculando frete
```

```notes
6 = "É o que o MDC do SLF4J é por dentro."
29 = "É exatamente o que o TaskDecorator do Spring faz."
```

```panel
kind = "text"
title = "O TaskDecorator real"
caption = "Copia na thread de quem chama, restaura na do pool."
lines = [
  "`return tarefa -> {`",
  "`  var ctx = MDC.getCopyOfContextMap();`",
  "`  return () -> {`",
  "`    if (ctx != null) MDC.setContextMap(ctx);`",
  "`    try { tarefa.run(); }`",
  "`    finally { MDC.clear(); }`",
  "`  };`",
  "`};`",
]
```

# Mais fundo: CVE na sexta à noite

- Inventário antes da correção: SBOM a cada build, num lugar que responda "quem tem a versão X?".
- Scanner no CI e também na imagem. Forçar a transitiva depende de herdar o parent ou importar o BOM.
- Build uma vez e promova o mesmo digest: o que foi escaneado é o que roda.

## sbom.md

```md
# Inventário antes da correção
- Todo build gera um **SBOM** (Software Bill of Materials, Lista de Materiais de Software) em CycloneDX e o manda ao Dependency-Track.
- O Boot 3.3+ também serve o SBOM no Actuator, em `/sbom`.
- Scanner no **CI** (Continuous Integration, Integração Contínua) e também na imagem, com o Trivy.
- Renovate ou Dependabot abrem o PR da atualização.
- A tag é um apelido e pode passar a apontar outra imagem. O **digest** é o hash do conteúdo: não muda. Rebuild do mesmo commit pode gerar outro binário.
```

```notes
4 = "Pacote do SO vem da imagem base: nenhum scanner de pom vê."
```

## ticket-log4shell.txt

{{quiz:c6-incident-1}}

## incidente-propriedade.log

{{quiz:c6-incident-2}}
