+++
title = "Testes no Spring"
npc = "Lenhador Euclides Lareira"
hello = [
  "Lareira acesa de manhã aquece a cabana o dia todo.",
  "Quem apaga e reacende a cada hora gasta a lenha do inverno inteiro. Sua suíte de testes faz isso com o Spring.",
]
after = "Uma chave só, um fogo só. Agora vá, que a lenha não se racha sozinha."

[techniques.single-context-key]
name = "Uma chave de contexto"
desc = "Mesmos mocks, com o mesmo nome de campo, mesmo perfil e mesmas propriedades numa classe base: a suíte reaproveita o contexto do cache em vez de subir outro."

[techniques.cleanup-with-sql]
name = "Limpar com @Sql"
desc = "Teste por HTTP com RANDOM_PORT limpa o banco com @Sql ou TRUNCATE, porque o @Transactional do teste não desfaz o que o servidor gravou."

[techniques.container-bean]
name = "Contêiner como @Bean"
desc = "Contêiner declarado como @Bean @ServiceConnection numa @TestConfiguration vive tanto quanto o contexto em cache, e não morre no fim da classe."
+++

# A lareira acesa: o cache de contextos

- O Spring sobe cada contexto de teste uma vez e o guarda num cache da JVM, indexado pela configuração inteira.
- Mudou uma peça, até o nome do campo do mock, e sobe outra aplicação. O cache guarda 32.
- Suíte lenta: olho o missCount no log e consolido numa classe base.

## ideia.md

```md
# Um contexto aceso para a suíte toda
- Subir o contexto é o custo da suíte. O Spring o guarda num cache estático da **JVM** (Java Virtual Machine, Máquina Virtual Java).
- A chave é a configuração inteira: perfis, propriedades, mocks (até o nome do campo), `@Import`, o método `@DynamicPropertySource` e o tipo de teste.
- Mudou uma peça, sobe outra aplicação. Lareira: acesa uma vez aquece o dia, reacender custa lenha.
- O cache guarda 32 contextos, com despejo **LRU** (Least Recently Used, Usado Menos Recentemente). `@DirtiesContext` fecha o contexto. Um fork de JVM por classe joga o cache fora.
```

```notes
5 = "Gradle `forkEvery=1` ou Surefire `reuseForks=false`: cada classe numa JVM nova, cache vazio."
```

```panel
kind = "table"
title = "O que muda a chave"
header = ["Peça", "Exemplo"]
rows = [
  ["perfil", "`@ActiveProfiles(\"test\")`"],
  ["propriedade", "`@TestPropertySource`"],
  ["mock", "`@MockitoBean` (tipo e nome do campo)"],
  ["importação", "`@Import`"],
  ["propriedade dinâmica", "o método `@DynamicPropertySource`"],
  ["tipo de teste", "`@WebMvcTest` ou `@SpringBootTest`"],
]
```

## CacheReal.java

```java
import java.util.*;
import org.springframework.context.ApplicationContext;
import org.springframework.context.annotation.*;
import org.springframework.test.context.*;
import org.springframework.test.context
    .bean.override.mockito.MockitoBean;

public class CacheReal {
    interface Gateway {}

    @Configuration
    static class App {}

    @ContextConfiguration(classes = App.class)
    static class PedidoIT {
        @MockitoBean Gateway gateway;
    }

    @ContextConfiguration(classes = App.class)
    static class EstornoIT {
        @MockitoBean Gateway gateway;
    }

    @ContextConfiguration(classes = App.class)
    static class RelatorioIT {
        @MockitoBean Gateway gatewayPagamento;
    }

    @ContextConfiguration(classes = App.class)
    @ActiveProfiles("test")
    static class AvisoIT {
        @MockitoBean Gateway gateway;
    }

    static Map<ApplicationContext, Integer> ids =
        new IdentityHashMap<>();

    static void roda(Class<?> teste) throws Exception {
        var gerente = new TestContextManager(teste);
        gerente.prepareTestInstance(teste
            .getDeclaredConstructor().newInstance());
        var ctx = gerente.getTestContext()
            .getApplicationContext();
        ids.putIfAbsent(ctx, ids.size() + 1);
        System.out.println(teste.getSimpleName()
            + ": contexto #" + ids.get(ctx));
    }

    public static void main(String[] args)
            throws Exception {
        roda(PedidoIT.class);
        roda(EstornoIT.class);
        roda(RelatorioIT.class);
        roda(AvisoIT.class);
        roda(PedidoIT.class);
        System.out.println("subidas: " + ids.size()
            + " para 5 classes");
    }
}
```

```output
PedidoIT: contexto #1
EstornoIT: contexto #1
RelatorioIT: contexto #2
AvisoIT: contexto #3
PedidoIT: contexto #1
subidas: 3 para 5 classes
```

```notes
26 = "Mesmo tipo, outro nome: sem @Qualifier, o nome do campo desempata e entra na chave."
30 = "Um perfil a mais: terceiro contexto."
```

## incidente-suite.log

{{quiz:c1-incident-1}}

# O dublê no contexto: mock sem proxy

- @MockitoBean troca o bean por um mock. @MockitoSpyBean embrulha o bean real num spy.
- O mock entra sem proxy: @Transactional, @Cacheable e @PreAuthorize somem. Em volta do spy, o proxy continua.
- Mock no contexto tira o mundo de fora do caminho. Lógica pura se testa com new e Mockito.

## ideia.md

```md
# Mock ou spy, e o proxy
- `@MockitoBean` troca o bean por um mock. `@MockitoSpyBean` embrulha o bean real num spy.
- Os dois são do Spring Framework 6.2 e substituem `@MockBean` e `@SpyBean`, removidos no Boot 4.
- O mock entra sem passar pelos pós-processadores, então fica **sem proxy**. Os aspectos somem: a **AOP** (Aspect-Oriented Programming, Programação Orientada a Aspectos) não age.
- Em volta do spy o proxy é criado, e `@Transactional`, `@Cacheable` e `@PreAuthorize` seguem valendo.
- Mock no contexto serve para tirar o mundo de fora (gateway, e-mail) do caminho.
```

```notes
2 = "O `@MockitoBean(types = X.class)` também vai na classe, não só no campo. Numa classe base, as filhas herdam o mesmo mock e a mesma chave."
6 = "Se a classe só recebe duas interfaces pelo construtor, `new` com Mockito roda em ms e nem sobe o Spring."
```

```panel
kind = "table"
title = "Mock ou spy"
header = ["", "@MockitoBean", "@MockitoSpyBean"]
rows = [
  ["Objeto por baixo", "mock vazio", "bean real"],
  ["Proxy de transação e segurança", "não", "sim, em volta do spy"],
  ["Serve para", "o mundo de fora", "observar ou forçar um erro no real"],
]
```

## Dubles.java

```java
import org.springframework.aop.support.AopUtils;
import org.springframework.context.annotation.*;
import org.springframework.test.context.*;
import org.springframework.test.context
    .bean.override.mockito.*;
import org.springframework.transaction.*;
import org.springframework.transaction.annotation.*;
import org.springframework.transaction.support.*;

public class Dubles {
    static class Estorno {
        @Transactional
        public void estornar() {
            System.out.println("estornando...");
        }
    }

    static class Gerente
            extends AbstractPlatformTransactionManager {
        protected Object doGetTransaction() {
            return new Object();
        }
        protected void doBegin(Object t,
                TransactionDefinition d) {
            System.out.println("BEGIN");
        }
        protected void doCommit(
                DefaultTransactionStatus s) {
            System.out.println("COMMIT");
        }
        protected void doRollback(
                DefaultTransactionStatus s) {
            System.out.println("ROLLBACK");
        }
    }

    @Configuration
    @EnableTransactionManagement
    static class App {
        @Bean Estorno estorno() {
            return new Estorno();
        }
        @Bean PlatformTransactionManager tm() {
            return new Gerente();
        }
    }

    @ContextConfiguration(classes = App.class)
    static class ComMock {
        @MockitoBean Estorno estorno;
    }

    @ContextConfiguration(classes = App.class)
    static class ComSpy {
        @MockitoSpyBean Estorno estorno;
    }

    static void mostra(String nome, Estorno e) {
        System.out.println(nome + ": proxy? "
            + AopUtils.isAopProxy(e));
        e.estornar();
    }

    public static void main(String[] args)
            throws Exception {
        var m = new ComMock();
        new TestContextManager(ComMock.class)
            .prepareTestInstance(m);
        mostra("ComMock", m.estorno);

        var s = new ComSpy();
        new TestContextManager(ComSpy.class)
            .prepareTestInstance(s);
        mostra("ComSpy", s.estorno);
    }
}
```

```output
ComMock: proxy? false
ComSpy: proxy? true
BEGIN
estornando...
COMMIT
```

```notes
60 = "É o proxy que abre a transação. Sem proxy, a chamada do mock não roda código nem transação."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Por onde o teste entra: fatia, MockMvc ou porta

- Fatia sobe uma camada e não carrega @Configuration: a segurança entra por @Import. Só cabe uma fatia por classe.
- Com MOCK, o MockMvc roda na thread do teste, e o @Transactional do teste engole o controller: tudo sofre rollback.
- Com RANDOM_PORT, o servidor tem a própria thread e transação. Limpe com @Sql, sem @Transactional no teste.

## ideia.md

```md
# Três jeitos de entrar
- **Fatia** com MockMvc: uma camada só. A web usa **MVC** (Model-View-Controller, Modelo-Visão-Controlador); a de banco, **JPA** (Java Persistence API, API de Persistência Java).
- `@SpringBootTest` MOCK com MockMvc: a aplicação inteira, sem servidor.
- `@SpringBootTest` RANDOM_PORT com RestTestClient: servidor de verdade, por **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto).
- A transação do teste fica presa à thread que a abriu.
```

```notes
5 = "Transação aberta mantém a sessão do JPA aberta: a coleção LAZY carrega ao ser lida. Em produção, sem `open-in-view`, o controller fica fora dela e ler a coleção estoura `LazyInitializationException`."
```

```panel
kind = "table"
title = "O que cada fatia carrega"
caption = "Precisa de web e JPA juntos? Isso já é teste de integração."
header = ["Fatia", "Carrega", "Não carrega"]
rows = [
  ["`@WebMvcTest`", "controllers, advice, filtros, conversores", "`@Service` e `@Configuration`: sem a sua segurança, vale a padrão do Boot"],
  ["`@DataJpaTest`", "entidades e repositórios, com rollback por teste", "web e services"],
  ["`@JsonTest`", "só o mapeador JSON", "todo o resto"],
]
```

## TransacaoPorThread.java

```java
import java.util.*;
import java.util.concurrent.*;

public class TransacaoPorThread {
    static List<String> banco =
        new CopyOnWriteArrayList<>();
    // o Spring prende a transação na thread assim
    static ThreadLocal<List<String>> tx =
        new ThreadLocal<>();

    static void salvar(String linha) {
        var minha = tx.get();
        boolean dona = minha == null;
        if (dona) tx.set(minha = new ArrayList<>());
        minha.add(linha);
        if (dona) { // sem transação: abre e confirma
            banco.addAll(minha);
            tx.remove();
        }
    }

    static void teste(String como, boolean servidor)
            throws Exception {
        banco.clear();
        tx.set(new ArrayList<>()); // @Transactional
        if (servidor) {
            try (var srv = Executors
                    .newSingleThreadExecutor()) {
                srv.submit(() -> salvar("pedido"))
                    .get();
            }
        } else {
            salvar("pedido");
        }
        tx.remove(); // rollback do teste
        System.out.println(como
            + " linhas depois do rollback = "
            + banco.size());
    }

    public static void main(String[] args)
            throws Exception {
        teste("MockMvc (mesma thread):", false);
        teste("RANDOM_PORT (outra thread):", true);
    }
}
```

```output
MockMvc (mesma thread): linhas depois do rollback = 0
RANDOM_PORT (outra thread): linhas depois do rollback = 1
```

```notes
8 = "O Spring prende a transação na thread exatamente assim, no TransactionSynchronizationManager."
29 = "O servidor é outra thread: não vê a transação do teste, abre a própria e confirma."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Contêiner que vive com o contexto

- @ServiceConnection lê endereço, usuário e senha do contêiner: não há URL para configurar.
- Contêiner como @Bean numa @TestConfiguration vive tanto quanto o contexto em cache. O @Container static para no fim da classe.
- A mesma config importada em todos os testes dá uma chave e um contêiner só.

## incidente-refused.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# O contêiner vive com o contexto
- `@ServiceConnection` cria os connection details a partir do contêiner, e eles vencem as propriedades.
- O contêiner como `@Bean` numa `@TestConfiguration` sobe antes dos beans da aplicação, para depois deles, e vive tanto quanto o contexto.
- A mesma config importada em todos os testes é a mesma chave: um contêiner só.
- Cada classe com o próprio `@DynamicPropertySource`, ou com contêiner `@ServiceConnection` próprio, vira outra chave.
- O reuso de contêiner é só local, nunca no CI.
```

```notes
2 = "Sem fábrica, como um `GenericContainer` qualquer? Use `@DynamicPropertySource`, declarado uma vez só, na classe base."
6 = "`.withReuse(true)` só vale com `testcontainers.reuse.enable=true` na sua máquina. No CI, banco limpo a cada pipeline."
```

```panel
kind = "flow"
title = "Ciclo de vida"
steps = [
  "O contexto sobe",
  "O contêiner (bean) sobe primeiro",
  "As classes reaproveitam o contexto do cache",
  "O contexto fecha",
  "O contêiner para por último",
]
```

# Mais fundo: o que o entrevistador cava

- Desde o Spring Framework 6.1, depois da 1ª falha de uma chave, as outras classes dela falham na hora. A causa está na primeira.
- @MockitoBean usa REPLACE_OR_CREATE (sem proxy). @MockitoSpyBean usa WRAP (o proxy envolve o spy): é ele que prova rollback.
- No Boot 4, nenhum cliente HTTP de teste vem injetado sem anotação.

## incidente-cascata.log

{{quiz:c5-incident-1}}

## Rollback.java

```java
import static org.mockito.Mockito.doThrow;
import org.springframework.context.annotation.*;
import org.springframework.test.context.*;
import org.springframework.test.context
    .bean.override.mockito.MockitoSpyBean;
import org.springframework.test.util.AopTestUtils;
import org.springframework.transaction.*;
import org.springframework.transaction.annotation.*;
import org.springframework.transaction.support.*;

public class Rollback {
    static class Estorno {
        @Transactional
        public void estornar() {
            System.out.println("estornando...");
        }
    }

    static class Gerente
            extends AbstractPlatformTransactionManager {
        protected Object doGetTransaction() {
            return new Object();
        }
        protected void doBegin(Object t,
                TransactionDefinition d) {
            System.out.println("BEGIN");
        }
        protected void doCommit(
                DefaultTransactionStatus s) {
            System.out.println("COMMIT");
        }
        protected void doRollback(
                DefaultTransactionStatus s) {
            System.out.println("ROLLBACK");
        }
    }

    @Configuration
    @EnableTransactionManagement
    static class App {
        @Bean Estorno estorno() {
            return new Estorno();
        }
        @Bean PlatformTransactionManager tm() {
            return new Gerente();
        }
    }

    @ContextConfiguration(classes = App.class)
    static class Teste {
        @MockitoSpyBean Estorno estorno;
    }

    public static void main(String[] args)
            throws Exception {
        var t = new Teste();
        new TestContextManager(Teste.class)
            .prepareTestInstance(t);
        // o stub vai no alvo, não no proxy
        Estorno alvo = AopTestUtils
            .getUltimateTargetObject(t.estorno);
        doThrow(new IllegalStateException(
                "gateway fora"))
            .when(alvo).estornar();
        try {
            t.estorno.estornar();
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
BEGIN
ROLLBACK
gateway fora
```

```notes
59 = "Stub no alvo, não no proxy. Pelo campo injetado, o próprio stub abriria uma transação: sobraria um BEGIN e um COMMIT."
```

```panel
kind = "table"
title = "As duas estratégias"
header = ["", "REPLACE_OR_CREATE", "WRAP"]
rows = [
  ["Anotação", "`@MockitoBean`", "`@MockitoSpyBean`"],
  ["Objeto por baixo", "mock vazio", "bean real"],
  ["Proxy", "não", "sim, em volta do spy"],
  ["Prova rollback", "não", "sim, com stub num método"],
]
```

## fundo.md

```md
# O resto da chave
- A chave tem ainda os initializers, o context loader e o contexto pai (`@ContextHierarchy`).
- No Spring Framework 7, contextos parados no cache são pausados: `@Scheduled` e listeners param. `-Dspring.test.context.cache.pause=never` desliga.
- Duas fatias na mesma classe não: uma fatia mais os `@AutoConfigure...` da outra.
```

```panel
kind = "table"
title = "No Boot 3 e no Boot 4"
caption = "O `WebTestClient` ainda existe, mas exige o `spring-webflux` no classpath. O `RestTestClient` vem do RestClient."
header = ["Boot 3", "Boot 4"]
rows = [
  ["`@MockBean`", "`@MockitoBean`"],
  ["`TestRestTemplate` injetado direto", "`@AutoConfigureRestTestClient` ou `@AutoConfigureTestRestTemplate`"],
  ["um `spring-boot-starter-test` só", "um starter de teste por tecnologia"],
]
```
