+++
title = "O ecossistema Spring"
npc = "Viveirista Florêncio"
hello = [
  "Bem-vindo ao viveiro da Primavera!",
  "Aqui toda muda tem etiqueta. Spring, Framework e Boot não são a mesma planta.",
]
after = "Escreva só a versão do Boot. O resto, o calendário do viveiro decide."

[techniques.boot-managed-versions]
name = "Versão só do Boot"
desc = "Escreva só a versão do Boot e deixe o BOM escolher a das libs; para trocar uma, use a propriedade da família."

[techniques.mvc-wins-over-webflux]
name = "Duas pilhas, sobe o MVC"
desc = "Com MVC e WebFlux no classpath o Boot sobe o MVC no Tomcat; para só o cliente, use o spring-boot-starter-webclient ou o RestClient."

[techniques.jakarta-namespace]
name = "jakarta no lugar de javax"
desc = "Desde o Boot 3, Servlet, JPA e Validation são jakarta.*; biblioteca presa ao javax precisa de versão jakarta ou sai."
+++

# Marca, núcleo e kit

- Spring é a marca. O Framework é o núcleo de que todos dependem. O Boot fica em cima e decide por mim.
- Quem injeta e faz o @Transactional funcionar é o Framework, com ou sem Boot.
- Proxy ou transação com problema é do Framework. Bean que apareceu ou sumiu é do Boot.

## ideia.md

```md
# Marca, núcleo e kit
- **Spring** é a marca: o portfólio em spring.io/projects.
- O **Framework** é o núcleo: contêiner **IoC** (Inversion of Control, Inversão de Controle) com **DI** (Dependency Injection, Injeção de Dependências), **AOP** (Aspect-Oriented Programming, Programação Orientada a Aspectos), transações, **JDBC** (Java Database Connectivity, Conectividade Java com Banco de Dados), **MVC** (Model-View-Controller, Modelo-Visão-Controlador) e WebFlux.
- O **Boot** é a camada de opinião: autoconfiguração, starters, **BOM** (Bill of Materials, Lista de Materiais), servidor embutido, jar executável e Actuator.
Migrar para o Boot **não troca o contêiner**.
```

```notes
3 = "Todo projeto usa o Framework por baixo: repositório do Data é bean, regra do Security é filtro, @KafkaListener é BeanPostProcessor."
```

```panel
kind = "table"
title = "Só Framework × Com Boot"
header = ["Pergunta", "Só Framework", "Com Boot"]
rows = [
  ["Quem cria o DataSource?", "você, num `@Bean`", "a autoconfiguração, de `spring.datasource.url`"],
  ["Versão do Jackson e do Hibernate?", "você, uma a uma", "o BOM escolhe"],
  ["Onde roda o **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto)?", "WAR num Tomcat instalado", "Tomcat embutido, `java -jar`"],
  ["DI e `@Transactional`?", "Framework", "Framework: o Boot só configura"],
]
```

## SemBoot.java

```java
import org.springframework.context.annotation.*;

public class SemBoot {
    record Relogio(String hora) {}
    record Fechamento(Relogio relogio) {}

    @Configuration
    static class InfraConfig {
        @Bean Relogio relogio() {
            return new Relogio("18:00");
        }
        @Bean Fechamento fechamento(Relogio r) {
            return new Fechamento(r);
        }
    }

    public static void main(String[] args) {
        try (var ctx =
                new AnnotationConfigApplicationContext(
                    InfraConfig.class)) {
            var f = ctx.getBean(Fechamento.class);
            var r = ctx.getBean(Relogio.class);
            System.out.println("injetado pelo Framework: "
                + (f.relogio() == r));
        }
        var msg = "Spring Boot no classpath: ";
        try {
            Class.forName("org.springframework.boot"
                + ".SpringApplication");
            System.out.println(msg + "sim");
        } catch (ClassNotFoundException e) {
            System.out.println(msg + "não");
        }
    }
}
```

```output
injetado pelo Framework: true
Spring Boot no classpath: não
```

```notes
18 = "É o InfraConfig da página em miniatura: você monta o contêiner e declara cada bean. O Boot só escreveria esses @Bean por você."
```

```panel
kind = "list"
title = "O que o Boot faria aqui"
items = [
  "`SpringApplication.run` monta o contêiner.",
  "`DataSource` e `JdbcClient` nascem de `spring.datasource.*`.",
  "Tomcat embutido e `java -jar`.",
]
```

# A dependência liga o comportamento

- Starter é um pom sem código: só traz jars. Quem configura é a autoconfiguração, que reage ao classpath.
- Uma linha no build muda a subida: o starter de JPA traz Hibernate e HikariCP, e o DataSource passa a exigir um banco.
- Com MVC e WebFlux no classpath, sobe o MVC, no Tomcat. No Boot 4 cada starter puxa só o seu módulo.

## ideia.md

```md
# O starter é a mistura, a autoconfiguração é o forno
- O starter é a mistura medida do bolo: **não tem código**, só dependências.
- Quem assa é a autoconfiguração: **a presença das classes liga as condições**.
- O driver do banco nunca vem num starter.
- No Boot 4: módulos `spring-boot-<tecnologia>`, e `starter-web` virou `starter-webmvc`. Os de OAuth2 ganharam o prefixo `security`. Os nomes antigos estão depreciados.
- O classpath também escolhe o servidor web. Com MVC e WebFlux juntos, a regra do Boot é subir o MVC.
```

```notes
3 = "@ConditionalOnClass e @ConditionalOnMissingBean por dentro são com a Dona Quitéria."
```

```panel
kind = "list"
title = "O build inteiro do spring-boot-starter-kafka (Boot 4.1.2)"
caption = "Só isso. O KafkaTemplate é do Spring for Apache Kafka; a autoconfiguração mora no spring-boot-kafka."
items = [
  "`api(project(\":starter:spring-boot-starter\"))`",
  "`api(project(\":module:spring-boot-kafka\"))`",
]
```

## incidente-datasource.log

{{quiz:c2-incident-1}}

## incidente-webflux.log

{{quiz:c2-incident-2}}

# Uma versão só: a do Boot

- O BOM é uma tabela de versões testadas juntas. Não adiciona dependência: só decide a versão de quem aparecer.
- Escrevo só a versão do Boot. Versão fixada à mão congela uma peça e vira NoSuchMethodError em execução, não no build.
- Para trocar uma versão uso a propriedade da família, com um comentário para remover depois. Cloud, Modulith e AI têm BOM próprio.

## ideia.md

```md
# A orquestra afina pelo mesmo lá
- O BOM é só um `dependencyManagement`: artefato e versão.
- Cada família tem uma propriedade: `kafka.version`, `jackson-bom.version`, `postgresql.version`.
- Fixar à mão é uma combinação que ninguém testou.
- Para uma **CVE** (Common Vulnerabilities and Exposures, Vulnerabilidades e Exposições Comuns) antes do patch do Boot, troque a propriedade.
- Spring Cloud, Modulith e AI têm BOM próprio.
```

```notes
3 = "Maven sem parent (BOM importado): a propriedade não troca nada. Declare o BOM da família antes do BOM do Boot."
4 = "Compila e passa no teste com mock: o erro só aparece quando o código chama o método que mudou."
```

```panel
kind = "table"
title = "Três jeitos de trazer o BOM"
header = ["Jeito", "O que dá"]
rows = [
  ["Maven com `starter-parent`", "versões e padrões de build, inclusive o repackage do jar"],
  ["Maven com `import`", "só versões: o plugin vai à mão"],
  ["Gradle com `io.spring.dependency-management`", "importa sozinho e aceita `ext['…version']`"],
]
```

## Bom.java

```java
import java.util.Map;

public class Bom {
    // recorte do spring-boot-dependencies 4.1.2
    static final Map<String, String> BOM = Map.of(
        "spring-webmvc", "7.0.10",
        "spring-kafka", "4.1.2",
        "kafka-clients", "4.2.2");

    static void resolver(String lib, String mao) {
        String gerida = BOM.get(lib);
        if (mao != null) {
            System.out.println(lib + " " + mao
                + " à mão (BOM testou "
                + gerida + ")");
        } else if (gerida != null) {
            System.out.println(lib + " " + gerida
                + " do BOM do Boot");
        } else {
            System.out.println(lib + " ???"
                + " (fora do BOM do Boot)");
        }
    }

    public static void main(String[] args) {
        // no build: só a versão do Boot
        resolver("spring-webmvc", null);
        resolver("spring-kafka", null);
        resolver("kafka-clients", "3.9.1");
        resolver("spring-cloud-starter-config", null);
    }
}
```

```output
spring-webmvc 7.0.10 do BOM do Boot
spring-kafka 4.1.2 do BOM do Boot
kafka-clients 3.9.1 à mão (BOM testou 4.2.2)
spring-cloud-starter-config ??? (fora do BOM do Boot)
```

## build.gradle.kts

{{quiz:c3-trap-1}}

# Norma, implementação e prazo

- Jakarta EE é a norma. Tomcat, Hibernate e Hibernate Validator a implementam. O Spring usa a norma onde serve e tem peças próprias.
- Desde o Boot 3 o pacote é jakarta.*: javax.servlet.Filter e jakarta.servlet.Filter são tipos diferentes.
- Cada minor do Boot tem 12 meses de correção pública. O 3.5 acabou em 30/06/2026: último 3.5.x, limpar depreciações e subir para o 4.x.

## ideia.md

```md
# A tomada é a norma
- **Jakarta EE** (Enterprise Edition, Edição Corporativa) são as especificações. Tomcat e Hibernate são aparelhos que encaixam nelas.
- Com o Jakarta EE 9 o pacote virou `jakarta.*`: a marca `javax` ficou com a Oracle.
- O Boot 3 adotou o novo pacote, com o Jakarta EE 10 (Servlet 6.0, Tomcat 10.1). O Boot 4 exige o Jakarta EE 11: Servlet 6.1 (Tomcat 11), JPA 3.2 (Hibernate 7), Validation 3.1 (Hibernate Validator 9).
- Cada minor do Boot tem ao menos 12 meses de correções públicas e gratuitas. Depois, só o suporte comercial da Broadcom recebe patches.
- **Quarkus** e **Micronaut** montam a injeção na compilação, não na subida: partem na frente em serverless e em muitos pods pequenos. O Spring compensa com ecossistema, documentação e vagas.
```

```notes
4 = "O Undertow saiu do Boot 4: não implementa Servlet 6.1."
```

```panel
kind = "table"
title = "De quem é cada anotação"
header = ["No PedidoController", "Dono"]
rows = [
  ["`@RestController`", "Spring MVC"],
  ["`@Transactional`", "Framework, via proxy"],
  ["`@Valid`, `@NotBlank`", "Jakarta Validation, com o Hibernate Validator"],
  ["`@Entity`", "Jakarta Persistence, com o Hibernate"],
  ["`PedidoRepository`", "Spring Data JPA"],
]
```

## Pacote.java

```java
public class Pacote {
    // "pacotes" simulados: nomes completos diferentes
    interface Javax {
        interface Filter { void doFilter(); }
    }
    interface Jakarta {
        interface Filter { void doFilter(); }
    }

    static class LogAntigo implements Javax.Filter {
        public void doFilter() {}
    }
    static class LogNovo implements Jakarta.Filter {
        public void doFilter() {}
    }

    static class Tomcat11 {
        void registrar(Object f) {
            String n = f.getClass().getSimpleName();
            if (f instanceof Jakarta.Filter)
                System.out.println(n + ": na cadeia");
            else
                System.out.println(n + ": fora da cadeia"
                    + " (não é jakarta.servlet.Filter)");
        }
    }

    public static void main(String[] args) {
        var tomcat = new Tomcat11();
        tomcat.registrar(new LogAntigo());
        tomcat.registrar(new LogNovo());
    }
}
```

```output
LogAntigo: fora da cadeia (não é jakarta.servlet.Filter)
LogNovo: na cadeia
```

```notes
20 = "Para a JVM (Java Virtual Machine, Máquina Virtual Java), o tipo é o nome completo, com pacote: mesmo método não basta."
```

## incidente-suporte.log

{{quiz:c4-incident-1}}

# Mais fundo: o starter da plataforma

- Um starter próprio tem dois módulos: auditoria-spring-boot, com a @AutoConfiguration registrada em AutoConfiguration.imports, e auditoria-spring-boot-starter, só com dependências.
- O prefixo spring-boot é reservado aos artefatos oficiais. @ConditionalOnMissingBean deixa o serviço sobrescrever o bean.
- No Boot 4 a biblioteca declara o módulo real, como spring-boot-jdbc. Os starters classic são ponte só para aplicação.

## starter.md

```md
# Uma dependência e o cliente de auditoria vem pronto
- Dois módulos: `auditoria-spring-boot` (autoconfiguração) e `auditoria-spring-boot-starter` (só dependências).
- A classe vai em `META-INF/spring/org.springframework.boot.autoconfigure.AutoConfiguration.imports`.
- Com `@ConditionalOnClass` e `@ConditionalOnMissingBean`.
- As propriedades vêm de `@ConfigurationProperties("auditoria")`.
- No Boot 4 cada autoconfiguração mudou de pacote e de jar: `DataSourceAutoConfiguration` agora está em `org.springframework.boot.jdbc.autoconfigure`, no módulo `spring-boot-jdbc`.
```

```notes
3 = "Desde o Boot 3, autoconfiguração em spring.factories não é mais lida."
4 = "A autoconfiguração é processada depois dos beans do serviço, e `after`/`before` a ordenam entre outras. Classe achada por `@ComponentScan` vira código da aplicação, sem essa ordem."
6 = "Os starters \"classic\" trazem todos os módulos: ponte para a aplicação migrar. A biblioteca serve a várias aplicações e declara os módulos de que depende."
```

```panel
kind = "list"
title = "Nomes"
items = [
  "`auditoria-spring-boot`: autoconfiguração",
  "`auditoria-spring-boot-starter`: só dependências",
  "✗ `spring-boot-starter-auditoria`: prefixo reservado",
]
```

## AuditoriaStarter.java

```java
import org.springframework.boot.autoconfigure.*;
import org.springframework.boot.autoconfigure.condition.*;
import org.springframework.boot.test.context.*;
import org.springframework.boot.test.context.runner.*;
import org.springframework.context.*;
import org.springframework.context.annotation.Bean;

public class AuditoriaStarter {
    static class AuditoriaClient {
        final String dono;
        AuditoriaClient(String dono) { this.dono = dono; }
    }

    @AutoConfiguration
    @ConditionalOnClass(AuditoriaClient.class)
    public static class AuditoriaAutoConfig {
        @Bean
        @ConditionalOnMissingBean
        AuditoriaClient cliente() {
            return new AuditoriaClient("starter");
        }
    }

    static String dono(ApplicationContext c) {
        var b = c.getBeansOfType(AuditoriaClient.class);
        return b.isEmpty() ? "nenhum"
            : b.values().iterator().next().dono;
    }

    public static void main(String[] args) {
        var runner = new ApplicationContextRunner()
            .withConfiguration(AutoConfigurations.of(
                AuditoriaAutoConfig.class));
        runner.run(c -> System.out.println(
            "sem nada: cliente do " + dono(c)));
        runner.withBean(AuditoriaClient.class,
                () -> new AuditoriaClient("serviço"))
            .run(c -> System.out.println(
                "com bean: cliente do " + dono(c)));
        runner.withClassLoader(new FilteredClassLoader(
                AuditoriaClient.class))
            .run(c -> System.out.println(
                "sem classe: " + dono(c) + " cliente"));
    }
}
```

```output
sem nada: cliente do starter
com bean: cliente do serviço
sem classe: nenhum cliente
```

```notes
31 = "É assim que o time de plataforma testa o starter: contexto mínimo, sem servidor, em milissegundos."
```

## incidente-boot4.log

{{quiz:c5-incident-1}}
