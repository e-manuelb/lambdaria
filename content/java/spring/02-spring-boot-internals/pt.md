+++
title = "Spring Boot por dentro"
npc = "Dona Quitéria Sementeira"
hello = [
  "Devagar, que aqui tudo é broto. Cada semente só brota se a condição dela bater.",
  "Se você já plantou a sua muda, a sementeira do Boot não planta outra.",
]
after = "Quer outra cor de flor? Adube a muda do Boot, não a arranque."

[techniques.customize-not-replace]
name = "Ajustar sem substituir"
desc = "Mude o que o Boot cria com um Customizer ou WebMvcConfigurer; um bean seu ou @EnableWebMvc faz o do Boot recuar junto com as propriedades."

[techniques.conditions-report]
name = "Ler o relatório de condições"
desc = "Bean que sumiu ou sobrou: suba com --debug (ou /actuator/conditions) e leia positive e negative matches antes de chutar."

[techniques.early-listener]
name = "Listener cedo por fora"
desc = "Eventos de antes do contexto (como EnvironmentPrepared) só chegam via addListeners ou spring.factories, nunca a um @Component."
+++

# Receita com condição

- A @SpringBootApplication junta @SpringBootConfiguration, @ComponentScan (a partir do pacote dela) e @EnableAutoConfiguration.
- Cada auto-configuração, listada nos .imports dos jars, só entra se as condições passarem: classe, propriedade, bean.
- As minhas classes são lidas antes. Por isso o @ConditionalOnMissingBean enxerga o meu bean e o do Boot recua.

## ideia.md

```md
# Receita com condição
- **@SpringBootApplication** = @SpringBootConfiguration + @ComponentScan + @EnableAutoConfiguration.
- O @EnableAutoConfiguration lê, em todos os jars, `META-INF/spring/...AutoConfiguration.imports`: uma classe por linha.
- Cada uma passa por condições: classe, propriedade, bean.
- **As suas classes são processadas antes**: é isso que faz o Boot recuar.
- Resultado: Tomcat, pool, mapper de **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) e executor, sem nenhum @Bean seu.
```

```notes
2 = "O scan começa no pacote da classe main: classe fora dele não vira bean."
5 = "É um DeferredImportSelector. Por isso condição de bean só é confiável dentro de auto-configuração: só ali a ordem é garantida."
```

```panel
kind = "table"
title = "As condições que você mais vai ler"
header = ["Condição", "Passa quando", "Exemplo no Boot 4.1"]
rows = [
  ["`@ConditionalOnClass`", "a classe está no classpath", "FlywayAutoConfiguration exige o Flyway"],
  ["`@ConditionalOnMissingBean`", "você não declarou o bean", "o JsonMapper do Boot só nasce sem o seu"],
  ["`@ConditionalOnProperty` com `matchIfMissing`", "a propriedade está ligada, ou ausente", "`spring.flyway.enabled` vale true se ausente"],
  ["`@ConditionalOnSingleCandidate`", "há um único candidato", "o JdbcTemplate (**JDBC**, Java Database Connectivity, Conectividade Java com Banco de Dados) exige um só DataSource"],
  ["`@ConditionalOnWebApplication(SERVLET)`", "a app é servlet", "Tomcat e **MVC** (Model-View-Controller, Modelo-Visão-Controlador)"],
]
```

## Condicoes.java

```java
import java.util.*;

public class Condicoes {
    record Auto(String nome, String bean) {}

    static final List<Auto> AUTOS = List.of(
        new Auto("Jackson", "JsonMapper"),
        new Auto("DataSource", "DataSource"),
        new Auto("WebMvc", "WebMvcConfigurationSupport"));

    static void subir(String cenario, String... seus) {
        System.out.println("== " + cenario);
        // as suas definições entram ANTES
        var beans = new HashSet<>(List.of(seus));
        for (var a : AUTOS) {
            if (beans.contains(a.bean())) {
                System.out.println("- recuou: " + a.nome()
                    + " achou o seu " + a.bean());
            } else {
                beans.add(a.bean());
                System.out.println(
                    "+ entrou: " + a.nome());
            }
        }
    }

    public static void main(String[] args) {
        subir("nada seu");
        subir("DataSource seu + @EnableWebMvc",
            "DataSource", "WebMvcConfigurationSupport");
    }
}
```

```output
== nada seu
+ entrou: Jackson
+ entrou: DataSource
+ entrou: WebMvc
== DataSource seu + @EnableWebMvc
+ entrou: Jackson
- recuou: DataSource achou o seu DataSource
- recuou: WebMvc achou o seu WebMvcConfigurationSupport
```

```notes
9 = "@EnableWebMvc registra um WebMvcConfigurationSupport: é ele que a condição acha."
14 = "É o DeferredImportSelector: os beans do usuário já estão no conjunto quando cada auto-configuração é avaliada."
```

```panel
kind = "flow"
title = "O caminho de cada auto-configuração"
steps = [
  "suas @Configuration",
  ".imports de cada jar",
  "condições",
  "beans do Boot que sobraram",
]
```

# Ajustar sem arrancar

- Se declaro um bean do mesmo tipo, o do Boot recua e as propriedades dele (spring.jackson.*) deixam de valer para o meu.
- Para ajustar sem substituir uso o customizer ou um WebMvcConfigurer. Para tirar uma auto-configuração inteira, exclude.
- @EnableWebMvc desliga o MVC do Boot inteiro: recursos estáticos, conversores e spring.mvc.*.

## ideia.md

```md
# Ajustar é diferente de substituir
- O recuo leva as **propriedades** junto.
- O **customizer** ajusta o objeto do Boot e mantém as propriedades.
- **exclude** tira tudo: `@SpringBootApplication(exclude=...)` ou `spring.autoconfigure.exclude`.
- No Boot 4 (Jackson 3) o bean que substitui é `JsonMapper`, não `ObjectMapper`.
```

```notes
5 = "Declarar ObjectMapper não substitui mais nada: o MVC segue com o JsonMapper do Boot."
```

```panel
kind = "table"
title = "Quero... / Faço"
header = ["Quero", "Faço"]
rows = [
  ["ajustar o JSON", "`JsonMapperBuilderCustomizer`"],
  ["somar um interceptor", "`WebMvcConfigurer`, SEM `@EnableWebMvc`"],
  ["ajustar o executor ou o Tomcat", "`ThreadPoolTaskExecutorCustomizer`, `TomcatConnectorCustomizer`"],
  ["trocar o objeto inteiro", "`@Bean` seu: você configura tudo nele"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Recuo.java

```java
import java.util.Map;
import org.springframework.boot.jackson.autoconfigure.*;
import org.springframework.context.annotation.*;
import org.springframework.core.env.MapPropertySource;
import tools.jackson.databind.json.JsonMapper;

public class Recuo {
    record Pedido(String nomeCliente) {}
    static boolean customizou;

    @Configuration
    static class MapperSeu {
        @Bean JsonMapper jsonMapper() {
            return JsonMapper.builder().build();
        }
    }

    @Configuration
    static class CustomizerSeu {
        @Bean JsonMapperBuilderCustomizer c() {
            return b -> customizou = true;
        }
    }

    static AnnotationConfigApplicationContext c() {
        var x = new AnnotationConfigApplicationContext();
        var props = Map.<String, Object>of(
            "spring.jackson.property-naming-strategy",
            "SNAKE_CASE");
        var fonte = new MapPropertySource("yml", props);
        x.getEnvironment().getPropertySources()
            .addFirst(fonte);
        return x;
    }

    static void subir(String nome, Class<?>... seus) {
        customizou = false;
        try (var ctx = c()) {
            for (var s : seus) ctx.register(s);
            ctx.register(JacksonAutoConfiguration.class);
            ctx.refresh();
            var mapper = ctx.getBean(JsonMapper.class);
            var json = mapper.writeValueAsString(
                new Pedido("Ana"));
            System.out.println(nome + json + (customizou
                ? " + customizer rodou" : ""));
        }
    }

    public static void main(String[] args) {
        subir("nada seu:   ");
        subir("@Bean seu:  ", MapperSeu.class);
        subir("customizer: ", CustomizerSeu.class);
    }
}
```

```output
nada seu:   {"nome_cliente":"Ana"}
@Bean seu:  {"nomeCliente":"Ana"}
customizer: {"nome_cliente":"Ana"} + customizer rodou
```

```notes
13 = "O builder do Boot, que aplica spring.jackson.*, nunca roda: o cenário sai em camelCase."
21 = "Mexe no builder do Boot: a propriedade continua valendo."
```

# Ler o relatório antes de chutar

- Bean que sumiu ou sobrou: subo com --debug ou abro /actuator/conditions e leio Positive e Negative matches.
- Se a auto-configuração nem aparece, ela não foi candidata: no Boot 4 falta o módulo, então uso o starter.
- Condição verdadeira não garante bean que funciona: o erro de criação vem no bloco APPLICATION FAILED TO START.

## ideia.md

```md
# Três estados no relatório
- `--debug` (ou `debug=true`) imprime o relatório de condições. `/actuator/conditions` dá o mesmo.
- **Positive**: entrou. **Negative**: barrou, com a condição. **Ausente**: nunca foi candidata.
- O Boot 4 é modular: `spring-boot-flyway`, `spring-boot-jdbc`, `spring-boot-jackson`, cada um com o próprio `.imports`. Biblioteca de terceiro sozinha não liga nada: use o starter.
A condição não constrói o bean.
```

```notes
2 = "O endpoint precisa estar na lista de exposure: não o exponha na porta pública."
4 = "Outros nomes que mudaram: starter-web virou starter-webmvc, starter-aop virou starter-aspectj."
```

```panel
kind = "text"
title = "O relatório real"
caption = "Cada linha diz a condição e a classe que decidiram."
lines = [
  "**Positive matches:**",
  "`DataSourceAutoConfiguration matched:` `@ConditionalOnClass found required classes ...`",
  "**Negative matches:**",
  "`FlywayAutoConfiguration:` `Did not match:` `@ConditionalOnClass did not find required class 'org.flywaydb.core.Flyway'`",
]
```

## incidente-flyway.log

{{quiz:c3-incident-1}}

## incidente-datasource.log

{{quiz:c3-incident-2}}

# Do main() ao tráfego

- O run monta o Environment, cria o contexto, faz o refresh, roda os runners e só então declara a aplicação pronta.
- Evento de antes do contexto não chega a um @Component: registro o listener com addListeners.
- A readiness só vira ACCEPTING_TRAFFIC depois dos runners. O startup probe precisa tolerar o aquecimento.

## ideia.md

```md
# A sequência fixa do run
- O servidor é criado **no meio do refresh** e só abre a porta no fim, depois de todos os singletons.
- Eventos de antes do contexto vão para a lista do próprio `SpringApplication`.
- A **readiness** só vira ACCEPTING_TRAFFIC depois dos runners.
- O Kubernetes reinicia o pod quando o liveness probe falha. O **startup probe** dá um prazo de subida: enquanto ele não passa, o liveness nem é testado.
- `spring.main.lazy-initialization=true` deixa todos os beans preguiçosos: cada um só nasce, e resolve seus `@Value`, quando alguém o pede. A subida encurta, e o erro de configuração vai junto para depois.
```

```notes
3 = "@EventListener num @Component para esses eventos compila e nunca dispara."
4 = "O liveness CORRECT sai antes dos runners, junto do ApplicationStartedEvent."
```

```panel
kind = "flow"
title = "O run"
caption = "Exceção em qualquer passo: ApplicationFailedEvent, failure analyzer explica, contexto fechado (@PreDestroy, pool fechado) e o processo sai com código diferente de zero."
steps = [
  "Environment pronto",
  "contexto criado",
  "refresh",
  "Started",
  "runners",
  "Ready",
]
```

## Subida.java

```java
import java.util.Map;
import org.springframework.boot.*;
import org.springframework.boot.availability.*;
import org.springframework.boot.context.event.*;
import org.springframework.context.annotation.*;
import org.springframework.context.event.EventListener;

public class Subida {
    static void p(String s) { System.out.println(s); }

    static class Ouvinte {
        @EventListener
        void ambiente(
                ApplicationEnvironmentPreparedEvent e) {
            p("bean: ambiente pronto");
        }
        @EventListener
        void estado(AvailabilityChangeEvent<?> e) {
            var s = e.getState();
            var ok = s == LivenessState.CORRECT
                || s == ReadinessState.ACCEPTING_TRAFFIC;
            if (ok) p("bean: "
                + s.getClass().getSimpleName() + " " + s);
        }
    }

    @Configuration
    static class Config {
        @Bean Ouvinte ouvinte() { return new Ouvinte(); }
        @Bean ApplicationRunner runner() {
            return a -> p("runner: aquecendo cache");
        }
    }

    public static void main(String[] args) {
        var app = new SpringApplication(Config.class);
        app.setWebApplicationType(
            WebApplicationType.NONE);
        app.setBannerMode(Banner.Mode.OFF);
        app.setDefaultProperties(
            Map.of("logging.level.root", "WARN"));
        app.addListeners(
            (ApplicationEnvironmentPreparedEvent e) ->
                p("cedo: ambiente pronto"));
        app.run(args).close();
    }
}
```

```output
cedo: ambiente pronto
bean: LivenessState CORRECT
runner: aquecendo cache
bean: ReadinessState ACCEPTING_TRAFFIC
```

```notes
13 = "Repare: não aparece na saída. O bean não existia quando o evento saiu."
42 = "Só este listener, registrado na lista do SpringApplication, recebe o evento cedo."
```

## incidente-probe.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Com dois DataSource sem @Primary, o JdbcTemplate, o JdbcClient e o gerenciador de transações do Boot recuam.
- O jar executável tem o JarLauncher no Main-Class. No contêiner extraio em camadas, para um commit só reenviar a camada application.
- after e before ordenam o registro de definições entre auto-configurações, não a criação dos beans.

## incidente-dois-bancos.log

{{quiz:c5-incident-1}}

## incidente-imagem.log

{{quiz:c5-incident-2}}
