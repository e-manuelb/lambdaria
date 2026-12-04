+++
title = "Exceções"
npc = "Engenheira Zulmira Válvula"
hello = [
  "Ouviu o apito curto? É alarme de pressão, subindo de andar em andar.",
  "Quem não resolve passa adiante. Mas fecha a sua válvula antes de sair.",
]
after = "Alarme engolido é caldeira explodindo em silêncio."

[techniques.preserve-cause]
name = "Embrulhar com a causa"
desc = "Ao trocar o tipo da exceção, passe a original como causa: new X(\"contexto\", e), e o stack trace de origem fica no log."

[techniques.rollback-for]
name = "rollbackFor na checked"
desc = "O @Transactional só faz rollback de RuntimeException e Error; checked faz commit, a não ser com rollbackFor."

[techniques.try-with-resources]
name = "try-with-resources"
desc = "Fecha os recursos em ordem inversa antes do catch, e a falha do close vira suprimida sem apagar a principal."
+++

# O alarme sobe a pilha

- O throw interrompe o método. A JVM procura um catch pelo tipo e, sem achar, descarta o frame e procura em quem chamou.
- O finally dos frames descartados roda no caminho, antes do catch lá de cima.
- O stack trace é tirado no new: mostra onde a exceção nasceu, não onde foi capturada.

## ideia.md

```md
# O alarme sobe a pilha
- O `throw` interrompe o método na hora.
- A JVM (Java Virtual Machine, Máquina Virtual Java) procura um `catch` que aceite o tipo, ou um pai dele.
- Não achou? Descarta o frame, roda o `finally` dele e procura em quem chamou.
- Sem `catch` em lugar nenhum, a thread morre com o stack trace.
- O trace é tirado no `new`: mostra onde a exceção nasceu.
```

```notes
3 = "`catch (RuntimeException e)` pega tudo o que é unchecked. É largo demais para um controller."
```

```panel
kind = "flow"
title = "Para onde o alarme sobe"
caption = "Quem não trata passa adiante, mas fecha a sua válvula."
steps = [
  "reservar",
  "fechar",
  "criar",
  "main",
]
```

## ExcecaoSobeAPilha.java

```java
public class ExcecaoSobeAPilha {
    static class EstoqueInsuficienteException
            extends RuntimeException {
        EstoqueInsuficienteException(String msg) {
            super(msg);
        }
    }

    static class EstoqueService {
        void reservar(int qtd) {
            System.out.println("  reservar: verifica");
            if (qtd > 2)
                throw new EstoqueInsuficienteException(
                    "pedido " + qtd + ", disponivel 2");
        }
    }

    static class PedidoService {
        void fechar(int qtd) {
            System.out.println(" fechar: inicio");
            try {
                new EstoqueService().reservar(qtd);
            } finally {
                System.out.println(" fechar: finally");
            }
        }
    }

    static class PedidoController {
        EstoqueInsuficienteException ultima;
        String criar(int qtd) {
            System.out.println("criar: inicio");
            try {
                new PedidoService().fechar(qtd);
                return "201 Created";
            } catch (EstoqueInsuficienteException e) {
                System.out.println("criar: catch");
                ultima = e;
                return "409 Conflict";
            }
        }
    }

    public static void main(String[] args) {
        var c = new PedidoController();
        System.out.println(c.criar(5));
        for (var f : c.ultima.getStackTrace())
            if (f.getClassName().startsWith("Exc"))
                System.out.println("  at "
                    + f.getMethodName()
                    + ":" + f.getLineNumber());
    }
}
```

```output
criar: inicio
 fechar: inicio
  reservar: verifica
 fechar: finally
criar: catch
409 Conflict
  at reservar:13
  at fechar:22
  at criar:34
  at main:46
```

```notes
13 = "O trace é tirado aqui, no new: aponta onde nasceu, mesmo capturado 2 frames acima."
24 = "Roda antes do catch de criar: o frame de fechar está sendo descartado."
39 = "HTTP (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) 409: o estado atual não aceita o pedido."
```

# Checked, unchecked e a causa

- Error é problema da JVM: investigo, não trato. RuntimeException e filhas são unchecked. O resto de Exception é checked.
- No serviço, prefiro exceção de domínio unchecked, tratada num lugar central. As checked vazam por todas as camadas.
- Ao trocar o tipo, passo a original como causa. Sem isso, o log perde o Caused by.

## ideia.md

```md
# Quem é checked e quem não é
- Tudo herda de `Throwable`. `Error` é problema da JVM: não se trata, se investiga.
- `RuntimeException` e filhas são **unchecked**. O resto de `Exception` é **checked**: o compilador obriga a tratar ou declarar.
- A checked nasceu para forçar o tratamento de falha prevista. Hoje o Spring e o código moderno preferem unchecked, tratada num lugar central.
- Ao embrulhar uma exceção em outra, passe a original como **causa**: `new X("contexto", e)`.
```

```notes
4 = "O Spring traduz a SQLException do JDBC (Java Database Connectivity, Conectividade Java com Banco de Dados) para DataAccessException, unchecked."
```

```panel
kind = "table"
title = "Os três ramos"
caption = "SQL (Structured Query Language, Linguagem de Consulta Estruturada)."
header = ["Tipo", "Exemplos", "Compilador obriga?"]
rows = [
  ["unchecked", "`IllegalArgumentException`, `NullPointerException`", "não"],
  ["checked", "`IOException`, `SQLException`, `InterruptedException`", "sim: throws ou catch"],
  ["`Error`", "`OutOfMemoryError`, `StackOverflowError`", "não"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Fechar sempre: finally e try-with-resources

- O finally roda sempre que o try termina. Serve para limpar, nunca para return: ele engole a exceção em voo.
- O try-with-resources fecha cada AutoCloseable em ordem inversa, antes do catch.
- Se o corpo e o close lançam, a do corpo é a principal e a do close vira suprimida.

## ideia.md

```md
# Fechar sempre
- O `finally` roda sempre que o `try` termina. É para limpar, nunca para `return`: um `return` que sai dele descarta a exceção que estava subindo.
- Jeito antigo: `close()` no `finally`. Se o `close` lançava, a 2ª exceção substituía a 1ª.
- **try-with-resources**: fecha cada `AutoCloseable` em ordem inversa, antes do `catch`.
- A falha do `close` vira **suprimida** (`getSuppressed()`) e não apaga a principal.
```

```notes
4 = "Ordem inversa, como numa pilha: o statement depende da conexão, então fecha antes dela."
```

## Caldeira.java

```java
public class Caldeira {
    static class Valvula implements AutoCloseable {
        final String nome;
        final boolean emperra;
        Valvula(String nome, boolean emperra) {
            this.nome = nome;
            this.emperra = emperra;
            System.out.println("abre " + nome);
        }
        public void close() {
            System.out.println("fecha " + nome);
            if (emperra) throw new IllegalStateException(
                nome + " emperrou");
        }
    }

    public static void main(String[] args) {
        try (var vapor = new Valvula("vapor", false);
             var agua = new Valvula("agua", true)) {
            throw new RuntimeException("pressão alta");
        } catch (RuntimeException e) {
            System.out.println("catch: "
                + e.getMessage());
            for (Throwable s : e.getSuppressed())
                System.out.println("suprimida: "
                    + s.getMessage());
        }
    }
}
```

```output
abre vapor
abre agua
fecha agua
fecha vapor
catch: pressão alta
suprimida: agua emperrou
```

```notes
20 = "As duas válvulas fecham antes de o catch ver a exceção."
24 = "A falha da válvula água não apagou a pressão alta."
```

# O proxy decide o rollback pelo tipo

- O @Transactional é um proxy: só vê a exceção que sai do método. Se eu capturo e não relanço, ele faz commit.
- Por padrão, RuntimeException e Error fazem rollback. Checked faz commit, a menos que eu use rollbackFor.
- Se um @Transactional interno marca rollback-only e o externo engole a exceção, o commit estoura UnexpectedRollbackException.

## ideia.md

```md
# O proxy decide pelo tipo
- O `@Transactional` é um proxy: só vê a exceção que **sai** do método.
- Saiu normal: commit. `RuntimeException` e `Error`: rollback. Checked: **commit**.
- Para incluir a checked, use `rollbackFor`.
- Bean `@Transactional` chamado por outro entra na mesma transação (propagação **REQUIRED**, o padrão). Se a exceção sai do proxy interno, ele marca a transação comum como **rollback-only**, e o commit do externo vira rollback.
```

```notes
4 = "Spring 6.2+ (Boot 3.4+): `@EnableTransactionManagement(rollbackOn = ALL_EXCEPTIONS)` muda o padrão da aplicação inteira."
```

```panel
kind = "table"
title = "Rollback por padrão?"
header = ["Tipo", "Rollback?"]
rows = [
  ["`RuntimeException` e filhas", "sim"],
  ["`Exception` checked", "não: faz commit"],
  ["`Error`", "sim"],
]
```

## incidente-cobranca.log

{{quiz:c4-incident-1}}

## RollbackPorTipo.java

```java
import java.lang.annotation.*;
import java.lang.reflect.*;
import java.util.*;

public class RollbackPorTipo {
    @Retention(RetentionPolicy.RUNTIME)
    @interface Tx {
        Class<? extends Throwable>[] rollbackFor()
            default {};
    }
    static class GatewayFora extends Exception {}

    interface Cobranca {
        @Tx
        void cobrar() throws GatewayFora;
        @Tx(rollbackFor = Exception.class)
        void cobrarComRollbackFor() throws GatewayFora;
    }

    static final List<String> banco = new ArrayList<>();
    static class Impl implements Cobranca {
        public void cobrar() throws GatewayFora {
            banco.add("cobranca 812");
            throw new GatewayFora();
        }
        public void cobrarComRollbackFor()
                throws GatewayFora {
            cobrar();
        }
    }

    static boolean rollback(Throwable e, Tx cfg) {
        for (var t : cfg.rollbackFor())
            if (t.isInstance(e)) return true;
        return e instanceof RuntimeException
            || e instanceof Error;
    }

    static Cobranca comTx(Cobranca alvo) {
        return (Cobranca) Proxy.newProxyInstance(
            Cobranca.class.getClassLoader(),
            new Class<?>[]{Cobranca.class},
            (p, m, args) -> {
                try {
                    return m.invoke(alvo, args);
                } catch (InvocationTargetException e) {
                    var ex = e.getCause();
                    var cfg = m.getAnnotation(Tx.class);
                    boolean rb = rollback(ex, cfg);
                    if (rb) banco.clear();
                    System.out.println(
                        rb ? "rollback" : "COMMIT");
                    throw ex;
                }
            });
    }

    public static void main(String[] a) {
        var servico = comTx(new Impl());
        try { servico.cobrar(); }
        catch (Exception e) { /* chamador recebe */ }
        System.out.println("banco = " + banco);
        banco.clear();
        try { servico.cobrarComRollbackFor(); }
        catch (Exception e) { /* chamador recebe */ }
        System.out.println("banco = " + banco);
    }
}
```

```output
COMMIT
banco = [cobranca 812]
rollback
banco = []
```

```notes
35 = "É a regra do Spring, palavra por palavra: RuntimeException e Error."
46 = "O proxy só vê o que saiu do método."
```

# A borda traduz: @RestControllerAdvice

- O service lança exceção de domínio e não sabe de HTTP. Um @RestControllerAdvice traduz cada tipo num status e num corpo.
- Logo uma vez, com o stack trace, na borda. O cliente nunca vê stack trace.
- O ProblemDetail (RFC 9457) é opt-in: de fábrica o Boot 3 devolve o JSON do BasicErrorController.

## ideia.md

```md
# A borda traduz
- O service lança exceção de domínio e não sabe nada de HTTP.
- Um `@RestControllerAdvice` traduz cada tipo num status e num corpo.
- O cliente de uma API (Application Programming Interface, Interface de Programação de Aplicações) REST (Representational State Transfer, Transferência de Estado Representacional) nunca vê stack trace.
- O `ProblemDetail` (RFC, Request for Comments, Pedido de Comentários, 9457) é opt-in.
```

```notes
5 = "No Boot 3, sem configurar nada, o corpo é um JSON (JavaScript Object Notation, Notação de Objetos JavaScript) `{timestamp, status, error, path}`. O problem+json só vem se você pedir."
```

```panel
kind = "table"
title = "Exceção para status"
header = ["Exceção", "Status"]
rows = [
  ["validação", "400"],
  ["não encontrado", "404"],
  ["estoque ou estado", "409"],
  ["regra de negócio", "422"],
  ["inesperada", "500 (o log fica aqui)"],
]
```

## incidente-log-triplo.log

{{quiz:c5-incident-1}}

## TratamentoDeErros.java

```java
import java.net.URI;
import org.springframework.http.HttpStatus;
import org.springframework.http.ProblemDetail;
import org.springframework.web.bind.annotation.*;

public class TratamentoDeErros {
    static class SemEstoqueException
            extends RuntimeException {
        final String produto;
        SemEstoqueException(String produto) {
            super("Estoque insuficiente para " + produto);
            this.produto = produto;
        }
    }

    @RestControllerAdvice
    static class Advice {
        @ExceptionHandler(SemEstoqueException.class)
        ProblemDetail estoque(SemEstoqueException e) {
            var pd = ProblemDetail.forStatusAndDetail(
                HttpStatus.CONFLICT, e.getMessage());
            pd.setType(URI.create(
                "https://api.loja.com.br/erros/estoque"));
            pd.setProperty("produto", e.produto);
            return pd;
        }

        @ExceptionHandler(Exception.class)
        ProblemDetail inesperado(Exception e) {
            System.err.println("log.error: " + e);
            return ProblemDetail.forStatusAndDetail(
                HttpStatus.INTERNAL_SERVER_ERROR,
                "Erro inesperado");
        }
    }

    public static void main(String[] args) {
        var advice = new Advice();
        var pd = advice.estoque(
            new SemEstoqueException("CANECA"));
        System.out.println(pd.getStatus() + " "
            + pd.getDetail());
        System.out.println(pd.getProperties());
        var erro = advice.inesperado(new Exception("x"));
        System.out.println(erro.getStatus() + " "
            + erro.getDetail());
    }
}
```

```output
409 Estoque insuficiente para CANECA
{produto=CANECA}
500 Erro inesperado
```

```notes
24 = "Extensão da RFC 9457: o cliente lê o campo sem fazer parse da mensagem."
29 = "O catch-all é o único log com stack trace do pedido inteiro."
```

# Mais fundo: o que o entrevistador cava

- Catch de InterruptedException que só loga apaga o pedido de parar. Religo a flag e encerro o trabalho.
- No assíncrono, a exceção precisa de transporte: some no submit sem get e chega embrulhada no CompletableFuture.
- O caro é criar a exceção (fillInStackTrace), não lançar. Meço com profiler antes de mudar.

## incidente-desligar.log

{{quiz:c6-incident-1}}

## Assincrono.java

```java
import java.util.concurrent.*;

public class Assincrono {
    public static void main(String[] a) throws Exception {
        var pool = Executors.newFixedThreadPool(1);
        Future<?> f = pool.submit(() -> {
            throw new IllegalStateException("falhou");
        });
        System.out.println("1. submit: sem aviso");
        try {
            f.get();
        } catch (ExecutionException e) {
            System.out.println("2. get: "
                + e.getCause().getMessage());
        }
        pool.shutdown();

        CompletableFuture.supplyAsync(() -> {
            throw new IllegalStateException("cotacao");
        }).exceptionally(t -> {
            var causa = t.getCause();
            System.out.println("3. recebeu "
                + t.getClass().getSimpleName());
            System.out.println("   causa "
                + causa.getClass().getSimpleName());
            return null;
        }).join();
    }
}
```

```output
1. submit: sem aviso
2. get: falhou
3. recebeu CompletionException
   causa IllegalStateException
```

```notes
11 = "Só o get mostra a falha, embrulhada em ExecutionException: a original está em getCause()."
20 = "Chega embrulhada em CompletionException: desembrulhe getCause() antes de testar o tipo."
```

```panel
kind = "table"
title = "Para onde vai a exceção"
header = ["API", "Vai para", "Armadilha"]
rows = [
  ["`submit`", "o Future", "ninguém chama get: some"],
  ["`execute`", "o handler da thread", "só aparece no stderr"],
  ["`CompletableFuture`", "CompletionException", "testar o tipo sem desembrulhar"],
  ["`@Async` void", "AsyncUncaughtExceptionHandler", "só loga. Para reagir, devolva CompletableFuture"],
]
```

## incidente-npe.log

{{quiz:c6-incident-2}}
