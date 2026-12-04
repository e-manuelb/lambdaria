+++
title = "Spring por dentro"
npc = "Dona Amélia"
hello = [
  "Sou a secretária da diretoria da fábrica. Toda ligação passa por mim.",
  "Eu abro a pasta antes e arquivo depois. Mas se a diretora fala sozinha, eu nem fico sabendo.",
]
after = "Quer a pasta aberta? Ligue pela secretária, não pelo this."

[techniques.call-through-proxy]
name = "Chamar pelo proxy"
desc = "@Transactional e @Async só valem em chamada que vem de fora; this.metodo() pula o proxy."

[techniques.stateless-singleton]
name = "Singleton sem estado"
desc = "Um bean é compartilhado por todas as requisições: estado de requisição vai em variável local."

[techniques.object-provider]
name = "Prototype via ObjectProvider"
desc = "Prototype injetado num singleton nasce uma vez; para um novo a cada uso, chame getObject()."
+++

# Quem monta os objetos

- IoC é o princípio (o framework cria os objetos e chama o meu código). DI é a técnica (a classe recebe de fora o que precisa).
- O contêiner lê os construtores, cria de baixo para cima e guarda um singleton, o mesmo para todas as threads.
- Prefiro construtor: campos final, teste com new e ciclo que falha na subida. Estado de requisição nunca vai em campo de singleton.

## ideia.md

```md
# Quem monta os objetos
- **IoC** (Inversion of Control, Inversão de Controle): quem conduz é o framework, que chama o seu código.
- **DI** (Dependency Injection, Injeção de Dependência): a classe recebe de fora o que precisa, em geral pelo construtor.
- Dona Amélia organiza a diretoria: o contêiner lê o construtor, cria as folhas primeiro e guarda **um** de cada.
- Com um construtor só, `@Autowired` não é preciso.
```

```notes
3 = "Pelo construtor, a dependência vira campo `final` e o objeto nunca existe pela metade. No teste, basta `new PedidoService(repoFalso, gatewayFalso)`."
4 = "Singleton = uma instância por contexto, usada por todas as threads do Tomcat."
5 = "Construtor comprido é sinal visível de classe fazendo demais."
```

```panel
kind = "flow"
title = "Quem precisa de quem"
caption = "Criado de baixo para cima."
steps = [
  "PedidoRepository, PagamentoGateway",
  "PedidoService",
  "PedidoController",
]
```

## ConteinerMinimo.java

```java
import java.lang.reflect.Constructor;
import java.util.*;

public class ConteinerMinimo {
    static class PedidoRepository {}
    static class PagamentoGateway {}
    static class PedidoService {
        PedidoService(PedidoRepository r,
                      PagamentoGateway g) {}
    }
    static class PedidoController {
        PedidoController(PedidoService s) {}
    }
    // um precisa do outro: não há ordem possível
    static class EstoqueService {
        EstoqueService(ReservaService r) {}
    }
    static class ReservaService {
        ReservaService(EstoqueService e) {}
    }

    static final Map<Class<?>, Object> singletons =
        new LinkedHashMap<>();
    static final Set<Class<?>> emCriacao =
        new LinkedHashSet<>();

    static String nome(Class<?> c) {
        return c.getSimpleName();
    }

    static <T> T getBean(Class<T> tipo)
            throws Exception {
        Object pronto = singletons.get(tipo);
        if (pronto != null) return tipo.cast(pronto);
        if (!emCriacao.add(tipo)) {
            var ciclo = new ArrayList<String>();
            emCriacao.forEach(c -> ciclo.add(nome(c)));
            ciclo.add(nome(tipo));
            throw new IllegalStateException(
                "ciclo: " + String.join(" → ", ciclo));
        }
        var c = tipo.getDeclaredConstructors()[0];
        var args = new Object[c.getParameterCount()];
        for (int i = 0; i < args.length; i++)
            args[i] = getBean(c.getParameterTypes()[i]);
        Object bean = c.newInstance(args);
        singletons.put(tipo, bean);
        emCriacao.remove(tipo);
        return tipo.cast(bean);
    }

    public static void main(String[] a)
            throws Exception {
        getBean(PedidoController.class);
        System.out.println("criados, em ordem:");
        singletons.keySet().forEach(
            c -> System.out.println("  " + nome(c)));
        var s = getBean(PedidoService.class);
        System.out.println("mesmo PedidoService? "
            + (s == getBean(PedidoService.class)));
        try {
            getBean(EstoqueService.class);
        } catch (IllegalStateException e) {
            System.out.println("falhou na subida: "
                + e.getMessage());
        }
    }
}
```

```output
criados, em ordem:
  PedidoRepository
  PagamentoGateway
  PedidoService
  PedidoController
mesmo PedidoService? true
falhou na subida: ciclo: EstoqueService → ReservaService → EstoqueService
```

```notes
35 = "Pedi de novo algo ainda em criação: é um ciclo."
45 = "Dependências primeiro: a recursão desce até as folhas."
47 = "Guardou: o próximo pedido deste tipo recebe este mesmo objeto."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-subida.log

{{quiz:c1-incident-1}}

# A secretária na frente do bean

- O Spring injeta um proxy (subclasse CGLIB) que abre a transação, chama o bean real e faz commit ou rollback.
- O proxy só vê chamada de fora: this.metodo() vai direto ao objeto real e a anotação do método chamado é ignorada.
- Correção limpa: mover o método para outro bean. Sem proxy, TransactionTemplate abre a transação no código.

## ideia.md

```md
# O @Transactional vira um proxy
- No Boot é uma subclasse CGLIB (Code Generation Library, Biblioteca de Geração de Código): `PedidoService$$SpringCGLIB$$0`.
- Sem a subclasse, o proxy dinâmico do JDK (Java Development Kit, Kit de Desenvolvimento Java) só implementa interfaces.
- Ele abre a transação, chama o bean real e faz commit ou rollback.
- Dentro do bean, `this` é o objeto real: ninguém abre transação.
- Vale também para `@Async` e `@Cacheable`.
- Saídas: chamar por outro bean, que passa pelo proxy, ou abrir a transação no código com `TransactionTemplate`.
```

```notes
4 = "O proxy é como o Spring AOP (Aspect-Oriented Programming, Programação Orientada a Aspectos) aplica aspectos."
```

```panel
kind = "flow"
title = "Chamada de fora"
steps = [
  "chamador",
  "proxy: BEGIN",
  "bean",
  "proxy: COMMIT ou ROLLBACK",
]
```

```panel
kind = "flow"
title = "Chamada por this"
steps = [
  "bean",
  "this.auditar()",
  "bean",
]
```

## ProxyTx.java

```java
import java.lang.reflect.*;

public class ProxyTx {
    interface Pedidos {
        void fechar(String id);
        void auditar(String id); // REQUIRES_NEW
    }

    static class PedidosImpl implements Pedidos {
        public void fechar(String id) {
            System.out.println("  bean: fechar " + id);
            this.auditar(id); // direto, sem proxy
        }
        public void auditar(String id) {
            System.out.println("  bean: auditar " + id);
        }
    }

    public static void main(String[] args) {
        Pedidos real = new PedidosImpl();
        // o "@Transactional": abre tx e delega
        InvocationHandler tx = (p, m, a) -> {
            System.out.println("BEGIN " + m.getName());
            Object r = m.invoke(real, a);
            System.out.println("COMMIT " + m.getName());
            return r;
        };
        Pedidos bean = (Pedidos) Proxy.newProxyInstance(
            Pedidos.class.getClassLoader(),
            new Class<?>[] { Pedidos.class }, tx);
        System.out.println("injetado é PedidosImpl? "
            + (bean instanceof PedidosImpl));
        bean.fechar("P-11");
        bean.auditar("P-12");
    }
}
```

```output
injetado é PedidosImpl? false
BEGIN fechar
  bean: fechar P-11
  bean: auditar P-11
COMMIT fechar
BEGIN auditar
  bean: auditar P-12
COMMIT auditar
```

```notes
6 = "REQUIRES_NEW pede uma transação nova e independente: ela faz commit mesmo se a de fora der rollback. Mas só se a chamada passar pelo proxy."
12 = "Direto ao objeto: nenhum BEGIN para auditar."
28 = "O Boot gera uma subclasse CGLIB, mas o efeito é o mesmo."
31 = "O que foi injetado é o proxy, não a sua classe."
```

## incidente-auditoria.log

{{quiz:c2-incident-1}}

# Quando o proxy nasce

- Ordem: construtor, injeção, @PostConstruct, e só então um BeanPostProcessor troca o bean pelo proxy. No fechamento roda o @PreDestroy.
- No @PostConstruct não há proxy: this é o objeto real. Trabalho transacional na subida vai em ApplicationReadyEvent num outro bean, ou num TransactionTemplate.
- Prototype injetado num singleton é pedido uma vez só: injeto ObjectProvider e chamo getObject().

## ideia.md

```md
# O gancho que troca o bean
- O **BPP** (BeanPostProcessor, Pós-Processador de Bean) recebe cada bean recém-criado e pode devolver **outro** no lugar.
- É assim que o `@PostConstruct` roda e que o proxy nasce, depois da inicialização.
- Quem recebe o bean por injeção recebe o proxy.
- Escopos: **singleton** (padrão) e **prototype** (novo a cada pedido ao contêiner). `request` e `session` chegam por proxy de escopo.
```

```notes
5 = "Prototype injetado direto num singleton é pedido uma vez só, na criação. Para um novo a cada uso, injete `ObjectProvider<T>` e peça ao contêiner na hora."
```

```panel
kind = "table"
title = "As 5 fases de um bean"
header = ["Fase", "O que acontece"]
rows = [
  ["1. Instanciar", "Roda o construtor. Ciclo entre construtores falha aqui"],
  ["2. Injetar", "No construtor, campos `@Autowired` ainda são null"],
  ["3. Antes do init", "`@PostConstruct`: validar config, aquecer cache"],
  ["4. Depois do init", "O bean vira proxy"],
  ["5. Destruir", "`@PreDestroy`. O prototype o Spring não destrói"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Subida.java

```java
import jakarta.annotation.*;
import org.springframework.context.annotation.*;
import org.springframework.transaction.*;
import org.springframework.transaction.annotation.*;
import org.springframework.transaction.support.*;

public class Subida {
    public static void main(String[] args) {
        var ctx =
            new AnnotationConfigApplicationContext();
        ctx.register(Config.class);
        ctx.refresh();
        Precos p = ctx.getBean(Precos.class);
        System.out.println("injetado: "
            + p.getClass().getSimpleName());
        p.recalcular(); // de fora: passa pelo proxy
        ctx.close();
    }
}

@Configuration
@EnableTransactionManagement
class Config {
    @Bean Precos precos() { return new Precos(); }
    @Bean PlatformTransactionManager tm() {
        return new TxBrinquedo();
    }
}

// gerenciador de brinquedo: só imprime BEGIN/COMMIT
class TxBrinquedo
        extends AbstractPlatformTransactionManager {
    protected Object doGetTransaction() {
        return new Object();
    }
    protected void doBegin(Object t,
            TransactionDefinition d) {
        System.out.println("BEGIN " + d.getName());
    }
    protected void doCommit(
            DefaultTransactionStatus s) {
        System.out.println("COMMIT");
    }
    protected void doRollback(
            DefaultTransactionStatus s) {}
}

class Precos {
    @PostConstruct
    void aquecer() {
        System.out.println("@PostConstruct: tx ativa? "
            + TransactionSynchronizationManager
                .isActualTransactionActive());
    }

    @Transactional
    void recalcular() {
        System.out.println("de fora: tx ativa? "
            + TransactionSynchronizationManager
                .isActualTransactionActive());
    }

    @PreDestroy
    void fechar() {
        System.out.println("@PreDestroy");
    }
}
```

```output
@PostConstruct: tx ativa? false
injetado: Precos$$SpringCGLIB$$0
BEGIN Precos.recalcular
de fora: tx ativa? true
COMMIT
@PreDestroy
```

```notes
15 = "É a prova de que o injetado não é a sua classe."
49 = "Aqui `this` é o objeto real: o proxy ainda não existe."
```

# O Boot que recua

- Starter traz bibliotecas compatíveis. Autoconfiguração cria um bean só se a classe existe, a propriedade existe e eu não declarei um do mesmo tipo.
- Declarar o meu bean faz o do Boot recuar, e com ele as propriedades que o configuravam.
- Para saber o que entrou e por quê: --debug, ou /actuator/conditions.

## ideia.md

```md
# Starter, autoconfiguração e recuo
- **Starter**: uma dependência que traz um conjunto compatível de bibliotecas.
- **Autoconfiguração**: classes `@AutoConfiguration` listadas em `META-INF/spring/org.springframework.boot.autoconfigure.AutoConfiguration.imports`, guardadas por condições.
- A que mais surpreende é `@ConditionalOnMissingBean`: o seu bean desliga o do Boot.
- Para ver que condição passou ou falhou: suba com `--debug` (relatório de condições) ou abra `/actuator/conditions`.
```

```notes
4 = "É a regra de cada móvel: ponha se faltar e se couber. Se o seu bean entra, as propriedades que configuravam o do Boot ficam sem onde agir."
```

```panel
kind = "table"
title = "Três condições"
header = ["Condição", "Cria o bean se..."]
rows = [
  ["`@ConditionalOnClass`", "a classe está no classpath"],
  ["`@ConditionalOnProperty`", "a propriedade está definida"],
  ["`@ConditionalOnMissingBean`", "você não declarou um do mesmo tipo"],
]
```

## incidente-jackson.log

{{quiz:c4-incident-1}}

## Recuo.java

```java
import org.springframework.boot.autoconfigure.*;
import org.springframework.boot.autoconfigure.condition.*;
import org.springframework.boot.test.context.runner.*;
import org.springframework.context.*;
import org.springframework.context.annotation.*;

public class Recuo {
    public static void main(String[] args) {
        var runner = new ApplicationContextRunner()
            .withConfiguration(AutoConfigurations
                .of(PixAutoConfiguration.class));
        var url = "loja.pix.url=http://pix";

        runner.withPropertyValues(url).run(ctx ->
            mostrar("com url, sem bean seu", ctx));
        runner.withPropertyValues(url)
            .withUserConfiguration(MinhaConfig.class)
            .run(ctx -> mostrar("com url e o seu", ctx));
        runner.run(ctx -> mostrar("sem url", ctx));
    }

    static void mostrar(String caso,
                        ApplicationContext ctx) {
        var pix = ctx.getBeanProvider(PixClient.class)
            .getIfAvailable();
        System.out.println(caso + ": "
            + (pix == null
                ? "nenhum PixClient"
                : "PixClient " + pix.dono));
    }
}

class PixClient {
    final String dono;
    PixClient(String dono) { this.dono = dono; }
}

@AutoConfiguration
@ConditionalOnClass(PixClient.class)
class PixAutoConfiguration {
    @Bean
    @ConditionalOnMissingBean
    @ConditionalOnProperty("loja.pix.url")
    PixClient pixClient() {
        return new PixClient("do Boot");
    }
}

@Configuration
class MinhaConfig {
    @Bean
    PixClient meuPix() { return new PixClient("seu"); }
}
```

```output
com url, sem bean seu: PixClient do Boot
com url e o seu: PixClient seu
sem url: nenhum PixClient
```

```notes
42 = "É aqui que o ObjectMapper do incidente sumiu."
```

# Mais fundo: o que o entrevistador cava

- Em @Configuration completa, chamar um @Bean de outro devolve o singleton. No modo lite é Java comum: cria outro objeto.
- BFPP mexe nas definições; BPP, nas instâncias. Um @Bean que devolve BFPP precisa ser static.
- Com REQUIRED dos dois lados, a transação é uma só: exceção no proxy interno vira rollback-only.

## configuracao.md

```md
# Antes de existir o primeiro bean
- Em `@Configuration` completa, chamar um `@Bean` de outro devolve o singleton: a classe vira subclasse CGLIB.
- No modo *lite* (`@Component` ou `proxyBeanMethods = false`) é Java comum e cria outro objeto. Receber a dependência por parâmetro vale nos dois.
- O **BFPP** (BeanFactoryPostProcessor, Pós-Processador da Fábrica de Beans) mexe nas **definições**, antes de existir bean. O BPP mexe nas instâncias.
- O `ConfigurationClassPostProcessor`, que lê `@Configuration`, `@ComponentScan` e `@Import`, é um BFPP.
- Por isso um `@Bean` que devolve BFPP precisa ser `static`.
```

```notes
6 = "Sem static, o Spring cria a classe de configuração para chamar o método, antes dos BPPs. Quem processa `@Autowired` e `@Value` é BPP."
```

```panel
kind = "flow"
title = "O refresh() do contêiner"
caption = "Conferido no Spring Framework 6.2."
steps = [
  "refresh()",
  "invokeBeanFactoryPostProcessors",
  "registerBeanPostProcessors",
  "onRefresh",
  "finishBeanFactoryInitialization",
  "finishRefresh",
]
```

## incidente-rollback.log

{{quiz:c5-incident-1}}
