+++
title = "Kotlin para quem vem do Java"
npc = "Nádia Barqueira"
hello = [
  "Venho da Ilha de Kotlin, aqui do lado. Mesma JVM, mesmo café.",
  "Lá a geladeira tem fechadura: o pote vencido nem abre. Vem ver o que muda na travessia.",
]
after = "Na fronteira com Java, desconfie: String? até provar o contrário."

[techniques.nullable-boundary]
name = "String? na fronteira"
desc = "Retorno de Java sem anotação é tipo de plataforma: declare String? e trate o null ali."

[techniques.entity-without-data-class]
name = "Entidade sem data class"
desc = "data class usa as propriedades do construtor; entidade é classe comum com hashCode estável."

[techniques.dispatcher-io]
name = "Bloqueio no Dispatchers.IO"
desc = "JDBC ou Thread.sleep dentro de coroutine prende a thread: mova para withContext(Dispatchers.IO)."
+++

# O null mora no tipo

- Em Kotlin o null mora no tipo: String nunca é null, String? pode ser, e o compilador cobra o tratamento.
- ?. chama se houver valor, ?: dá o padrão, e cada !! merece uma pergunta no code review.
- Retorno de Java sem anotação é tipo de plataforma (String!): na fronteira, declaro String? e trato o null.

## ideia.md

```md
# O compilador cobra o null
- `String` nunca é null; `String?` pode ser. Na JVM (Java Virtual Machine, Máquina Virtual Java) as duas são `java.lang.String`.
- `?.` só chama se houver valor. `?:` dá o padrão (aceita `throw` e `return`). O smart cast vale dentro do `if`.
- `!!` é "confia em mim": lança `NullPointerException`.
- `val` é final. Classes e métodos também são final por padrão (importa no capítulo 2). Não há exceção checada.
- Retorno de Java sem anotação é `String!`: declare `String?` na fronteira.
```

```notes
4 = "O conversor do IntelliJ gera !! onde o Java não era anotado: revise."
```

```panel
kind = "table"
title = "Java para Kotlin"
caption = "Tudo vira bytecode comum: o Java enxerga métodos estáticos, getters e equals."
header = ["Java", "Kotlin"]
rows = [
  ["`record`, mais `with` à mão", "`data class` com `copy`"],
  ["`if` e `Optional` encadeados", "`cliente?.endereco?.cidade ?: \"desconhecida\"`"],
  ["Classe utilitária estática", "`fun String.mascararIban()`"],
  ["Builder", "`Pagamento(valor = ...)`, argumentos nomeados"],
  ["`switch` sobre sealed", "`when` sem `else`"],
]
```

## LadoJava.java

```java
import java.util.Map;
import kotlin.jvm.internal.Intrinsics;

public class LadoJava {
    // Kotlin: data class Cliente(val nome: String,
    //                            val email: String?)
    record Cliente(String nome, String email) {}

    // Kotlin: c.email?.substringAfter('@')
    //             ?: "(sem e-mail)"
    static String dominio(Cliente c) {
        String e = c.email();
        if (e == null) return "(sem e-mail)";
        return e.substring(e.indexOf('@') + 1);
    }

    // Java legado: pode devolver null, ninguém avisa
    static String emailDe(String u) {
        return Map.of("ana", "ana@acme.pt").get(u);
    }

    public static void main(String[] args) {
        var ana = new Cliente("Ana", "ana@acme.pt");
        var bruno = new Cliente("Bruno", null);
        System.out.println(dominio(ana) + " | "
            + dominio(bruno));
        System.out.println("Java aceita calado: "
            + emailDe("carla"));
        try {
            // o que o Kotlin gera ao guardar num String
            Intrinsics.checkNotNullExpressionValue(
                emailDe("carla"), "emailDe(...)");
        } catch (NullPointerException e) {
            System.out.println("Kotlin na fronteira: "
                + e.getMessage());
        }
    }
}
```

```output
acme.pt | (sem e-mail)
Java aceita calado: null
Kotlin na fronteira: emailDe(...) must not be null
```

```notes
19 = "Map.get devolve null e a assinatura não avisa: para o Kotlin isso é String!."
31 = "É isto que o Kotlin gera ao guardar um String! num String: falha na fronteira, não no uso."
```

## armadilha.kt

{{quiz:c1-trap-1}}

# Kotlin dentro do Spring

- Classes e métodos Kotlin são final, e o Spring faz proxy por herança. Classe final: o contexto não sobe. Método final: o proxy nasce, mas não intercepta, e a chamada roda no próprio proxy, com os campos null.
- kotlin-spring abre o que o Spring proxia; kotlin-jpa gera o construtor sem argumentos do Hibernate.
- Entidade não é data class. Injeção por construtor com val, não lateinit var com @Autowired.

## ideia.md

```md
# O que precisa estar certo
- Em Kotlin, classes e métodos são `final`. O Spring faz proxy por **herança**, com CGLIB (Code Generation Library, Biblioteca de Geração de Código).
- `kotlin-spring` (allopen) abre as classes e os métodos com anotações do Spring.
- `kotlin-jpa` (no-arg) cria o construtor sem argumentos que o Hibernate pede na JPA (Java Persistence API, API de Persistência Java).
- Entidade não é `data class`: o `equals` e o `hashCode` usam as propriedades do construtor, inclusive o id gerado.
- `jackson-module-kotlin` respeita construtor, padrão e tipo não nulo: o Boot o registra sozinho. Injete por construtor com `val`.
```

```notes
5 = "O hashCode muda depois do save: a entidade some do HashSet onde estava."
```

```panel
kind = "list"
title = "build.gradle.kts"
items = [
  "`kotlin(\"plugin.spring\")`",
  "`kotlin(\"plugin.jpa\")`",
  "`implementation(\"com.fasterxml.jackson.module:jackson-module-kotlin\")`",
]
```

## ProxyFinal.java

```java
import org.aopalliance.intercept.MethodInterceptor;
import org.springframework.aop.framework.ProxyFactory;

public class ProxyFinal {
    static int chamadas = 0;

    static final class ClasseFinal {
        void salvar() {}
    }
    static class MetodoFinal {
        final void salvar() {}
    }
    static class MetodoAberto {
        void salvar() {}
    }

    @SuppressWarnings("unchecked")
    static <T> T proxy(T alvo) {
        var f = new ProxyFactory(alvo);
        f.setProxyTargetClass(true); // proxy por herança
        f.addAdvice((MethodInterceptor) inv -> {
            chamadas++; // é o "BEGIN" do @Transactional
            return inv.proceed();
        });
        return (T) f.getProxy();
    }

    public static void main(String[] args) {
        try {
            proxy(new ClasseFinal());
        } catch (Exception e) {
            System.out.println("classe final: "
                + e.getMessage().split(" of class")[0]);
        }
        proxy(new MetodoFinal()).salvar();
        System.out.println("método final: interceptado "
            + chamadas + " vez");
        chamadas = 0;
        proxy(new MetodoAberto()).salvar();
        System.out.println("método aberto: interceptado "
            + chamadas + " vez");
    }
}
```

```output
classe final: Could not generate CGLIB subclass
método final: interceptado 0 vez
método aberto: interceptado 1 vez
```

```notes
30 = "É o erro de quem esquece o plugin: o contexto não sobe."
35 = "O perigoso: sobe e não intercepta. Com um campo injetado, vira o NullPointerException do incidente a seguir."
```

```panel
kind = "table"
title = "Sem o plugin"
header = ["O que é final", "Resultado"]
rows = [
  ["A classe", "O contexto não sobe"],
  ["O método", "`@Transactional` e `@Cacheable` ignorados; a chamada roda no proxy, com campos null"],
]
```

## incidente-transacao.log

{{quiz:c2-incident-1}}

# Coroutines ou virtual threads

- Uma suspend fun só libera a thread num ponto de suspensão. Bloqueio dentro de coroutine segura a thread do dispatcher, que tem poucas.
- Correção: withContext(Dispatchers.IO), dispatcher sobre virtual threads ou cliente que suspende.
- Spring MVC com JDBC: virtual threads. WebFlux, Ktor, fan-out com cancelamento ou Flow: coroutines. As duas convivem.

## ideia.md

```md
# Duas formas de não esperar parado
- Uma `suspend fun` guarda onde parou numa `Continuation` escondida.
- A thread só é solta num ponto de suspensão (`delay`, cliente que suspende), não em qualquer espera.
- Concorrência estruturada: o escopo cancela as filhas se uma falha.
- Virtual thread: a JVM a desmonta da thread real ao bloquear. O código segue bloqueante, e o JDBC (Java Database Connectivity, Conectividade Java com Bancos de Dados) funciona.
- A armadilha: `Thread.sleep` ou JDBC dentro de coroutine prende a thread do dispatcher.
```

```notes
2 = "Para a JVM: Object buscarSaldo(String, Continuation). É bytecode comum."
```

```panel
kind = "table"
title = "Qual escolher"
caption = "A concorrência estruturada do Java (StructuredTaskScope) ainda está em preview."
header = ["Cenário", "Escolha"]
rows = [
  ["Spring MVC com JDBC", "Virtual threads (`spring.threads.virtual.enabled=true`)"],
  ["WebFlux, Ktor, fan-out com cancelamento", "Coroutines"],
  ["Os dois", "Dispatcher sobre `newVirtualThreadPerTaskExecutor().asCoroutineDispatcher()`"],
]
```

## UmaThread.java

```java
import java.util.concurrent.*;
import static java.util.concurrent.TimeUnit.MILLISECONDS;

public class UmaThread {
    static final int N = 20;
    static final ScheduledThreadPoolExecutor UMA =
        new ScheduledThreadPoolExecutor(1);

    static void dormir() {
        try { Thread.sleep(100); }
        catch (InterruptedException e) {}
    }

    static void suspendem() throws Exception {
        var fim = new CountDownLatch(N);
        for (int i = 0; i < N; i++)
            UMA.execute(() -> UMA.schedule(
                fim::countDown, 100, MILLISECONDS));
        fim.await();
    }

    static void bloqueiam() throws Exception {
        var fim = new CountDownLatch(N);
        for (int i = 0; i < N; i++)
            UMA.execute(() -> {
                dormir();
                fim.countDown();
            });
        fim.await();
    }

    static void virtuais() {
        try (var vt = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < N; i++)
                vt.submit(UmaThread::dormir);
        }
    }

    interface Tarefa { void rodar() throws Exception; }

    static void medir(String nome, Tarefa t)
            throws Exception {
        long ini = System.nanoTime();
        t.rodar();
        long ms = (System.nanoTime() - ini) / 1_000_000;
        System.out.println(nome + ": "
            + (ms < 200 ? "< 200 ms" : "> 1500 ms"));
    }

    public static void main(String[] args)
            throws Exception {
        medir("suspendem", UmaThread::suspendem);
        medir("bloqueiam", UmaThread::bloqueiam);
        medir("virtual threads", UmaThread::virtuais);
        UMA.shutdown();
    }
}
```

```output
suspendem: < 200 ms
bloqueiam: > 1500 ms
virtual threads: < 200 ms
```

```notes
17 = "É o que um delay faz: agenda a volta e solta a thread."
26 = "É JDBC dentro de coroutine: a única thread fica presa e as outras 19 fazem fila."
```

```panel
kind = "bars"
title = "20 esperas de 100 ms numa thread só"
caption = "Medido nesta máquina; a saída do exemplo só diz de que lado cada um fica."
unit = "ms"
items = [
  { label = "Suspendem", value = 100.0, color = "ok", text = "~100 ms" },
  { label = "Bloqueiam", value = 2100.0, color = "erro", text = "~2.100 ms" },
  { label = "Virtual threads", value = 100.0, color = "num", text = "~100 ms" },
]
```

## incidente-webflux.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- NullPointerException sem nenhum !! entra por três portas: tipo de plataforma, reflexão e lateinit.
- Quatro fechaduras: String? na fronteira, JSpecify no Java, -Xjsr305=strict e o módulo Kotlin do Jackson.
- Bloqueante escondido: thread dump sob carga, BlockHound nos testes e withTimeout em escopo estruturado.

## incidente-null.log

{{quiz:c4-incident-1}}

## fechaduras.md

```md
# Quatro fechaduras, uma por porta
- **Fronteira com Java sem anotação**: declare `String?` e trate ali.
- **Lado Java**: anote com JSpecify (`@NullMarked`, `@Nullable`), que o Spring Framework 7 e o Boot 4 adotaram.
- **Compilador**: `-Xjsr305=strict`, para a anotação da JSR (Java Specification Request, Pedido de Especificação Java) 305 virar erro, não aviso.
- **Jackson**: registre o `jackson-module-kotlin`.
```

```notes
4 = "Sem ele, @Nullable do Java vira só aviso e o tipo continua String!."
```

```panel
kind = "table"
title = "Java chamando Kotlin"
header = ["No Kotlin", "No Java"]
rows = [
  ["Função de topo", "Método estático de `ArquivoKt`"],
  ["`companion object`", "Estático só com `@JvmStatic`"],
  ["Valor padrão", "Sobrecarga só com `@JvmOverloads`"],
  ["Exceção checada", "Capturável só com `@Throws`"],
  ["`List`", "Só leitura, não imutável: o Java consegue `add` se a lista for mutável"],
]
```

```panel
kind = "list"
title = "Depois de mover um bloqueante"
items = [
  "`withTimeout` no escopo estruturado cancela o trabalho quando a dependência fica lenta.",
  "**BlockHound** nos testes acusa chamada bloqueante numa thread que não pode bloquear: pega o próximo antes da produção.",
]
```
