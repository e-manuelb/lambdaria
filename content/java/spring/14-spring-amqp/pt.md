+++
title = "Spring AMQP e RabbitMQ"
npc = "Cesteira Hortência"
hello = [
  "Separo as maçãs do pomar em cestos, uma por uma.",
  "Maçã podre que volta para o mesmo cesto apodrece a tarde inteira.",
]
after = "Podre vai para o cesto de problemas, nunca de volta à pilha. E nunca para o chão."

[techniques.reject-without-requeue]
name = "Rejeitar o erro permanente"
desc = "Erro que não melhora com nova tentativa lança AmqpRejectAndDontRequeueException e sai do carrossel de requeue."

[techniques.dead-letter-exchange]
name = "DLX antes do retry"
desc = "Toda fila de negócio com dead letter exchange (por policy): rejeitar sem requeue numa fila sem DLX é descartar."

[techniques.publisher-returns]
name = "Returns além do confirm"
desc = "Confirm com ack não prova que havia fila; publisher returns com mandatory devolve a mensagem sem rota."
+++

# A exceção decide o destino

- No AUTO, o contêiner dá ack depois do método; exceção comum devolve a mensagem à fila e ela volta na hora.
- Erro permanente eu rejeito sem requeue com AmqpRejectAndDontRequeueException, e a DLX da fila pega.
- Quorum queue limita o loop a 20 entregas, mas não o resolve: ainda preciso classificar o erro.

## ideia.md

```md
# O contêiner dá o ack
- O **AMQP** (Advanced Message Queuing Protocol, Protocolo Avançado de Enfileiramento de Mensagens) é o protocolo do RabbitMQ. Cada `@RabbitListener` vira um contêiner: threads que consomem, convertem e chamam o seu método.
- Quem dá o ack é o contêiner, não você. No modo **AUTO**, é depois que o método retorna.
- Exceção comum: a mensagem **volta para a fila** e é reentregue na hora.
- `AmqpRejectAndDontRequeueException` rejeita sem requeue: a mensagem vai para a DLQ (dead letter queue, fila de mensagens mortas) pela DLX (dead letter exchange, exchange de mensagens mortas) da fila. Sem DLX, o broker descarta.
- Erro de conversão (JSON quebrado) já é fatal: rejeita sem requeue.
```

```notes
3 = "O autoAck do RabbitMQ é o NONE do Spring: o broker esquece a mensagem ao enviar."
6 = "O ConditionalRejectingErrorHandler trata erro de conversão como fatal. O broker não sabe nada de JSON."
```

```panel
kind = "table"
title = "Os três modos de ack"
header = ["Modo", "O que acontece", "Semântica"]
rows = [
  ["AUTO (padrão)", "ack depois do método; exceção rejeita", "at-least-once"],
  ["MANUAL", "você chama `basicAck` ou `basicReject`; sem isso, fica unacked até o canal fechar", "você decide"],
  ["NONE", "`autoAck=true`: ack na entrega", "at-most-once"],
]
```

## Carrossel.java

```java
public class Carrossel {
    static void listener(String cpf) {
        throw new IllegalArgumentException(
            "CPF inválido: " + cpf);
    }

    static void rodar(String nome, boolean requeue,
                      boolean dlx) {
        System.out.println("== " + nome);
        for (int n = 1; n <= 4; n++) {
            try {
                listener("000");
                System.out.println("  ack");
                return;
            } catch (RuntimeException e) {
                String s = "  entrega " + n + ": ";
                if (requeue) {
                    System.out.println(s + "volta");
                    continue;
                }
                System.out.println(s + "rejeitada → "
                    + (dlx ? "DLQ" : "descartada"));
                return;
            }
        }
        System.out.println("  ... para sempre");
    }

    static void quorum(int limite) {
        System.out.println("== quorum, limite " + limite
            + ", com DLX");
        int contador = 0, entregas = 0;
        while (true) {
            entregas++;
            try {
                listener("000");
                return;
            } catch (RuntimeException e) {
                if (++contador > limite) {
                    System.out.println("  entrega "
                        + entregas + ": limite → DLQ");
                    return;
                }
            }
        }
    }

    public static void main(String[] args) {
        rodar("padrão: requeue=true", true, false);
        rodar("AmqpRejectAndDontRequeue + DLX",
              false, true);
        rodar("retry esgotado, sem DLX",
              false, false);
        quorum(20);
    }
}
```

```output
== padrão: requeue=true
  entrega 1: volta
  entrega 2: volta
  entrega 3: volta
  entrega 4: volta
  ... para sempre
== AmqpRejectAndDontRequeue + DLX
  entrega 1: rejeitada → DLQ
== retry esgotado, sem DLX
  entrega 1: rejeitada → descartada
== quorum, limite 20, com DLX
  entrega 21: limite → DLQ
```

```notes
18 = "defaultRequeueRejected=true: a mensagem volta e é entregue de novo em milissegundos."
39 = "x-delivery-count: só a quorum queue conta e limita. A clássica nunca para."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-carrossel.log

{{quiz:c1-incident-1}}

# Retry, recoverer e DLX

- O retry do Boot repete em memória, dentro da mesma entrega, e prende a thread e o prefetch dela.
- Esgotado o retry, o recoverer padrão rejeita sem requeue: com DLX vai para a DLQ, sem DLX a mensagem some.
- DLX vai por policy em toda fila de negócio, porque fila existente não muda de argumento.

## ideia.md

```md
# O retry repete dentro da mesma entrega
- `retry.enabled=true` põe um retry **em memória**: refaz a chamada na mesma entrega, com a mensagem sem ack. O broker vê uma entrega longa.
- Na espera, a thread dorme, e as mensagens do prefetch dela esperam junto.
- Esgotou? O **recoverer** padrão loga "Retries exhausted" e rejeita sem requeue: com DLX vai para a DLQ, sem DLX **some**.
- `RepublishMessageRecoverer` republica num exchange de erros, com o stack trace, e dá ack na original. Perde a DLX nativa.
- Classifique: erro permanente vai direto para `AmqpRejectAndDontRequeueException`. Só o transitório ganha tentativas.
- A DLX entra por argumento da fila, que só vale na criação, ou por **policy** no broker, que vale também para fila já existente.
```

```notes
2 = "Boot 4: `max-retries=3` são 3 novas tentativas, 4 chamadas. No Boot 3, `max-attempts=3` eram 3 chamadas."
```

```panel
kind = "flow"
title = "Uma entrega, quatro chamadas (multiplier=2; padrão 1.0)"
steps = [
  "falha",
  "espera 1 s",
  "falha",
  ["espera 2 s"],
  "falha",
  ["espera 4 s"],
  "falha",
  "RejectAndDontRequeueRecoverer",
  "reject sem requeue",
]
```

## RetryNaEntrega.java

```java
public class RetryNaEntrega {
    static int chamadas;

    // true se processou; o transitório passa na 3ª
    static boolean listener(boolean transitorio) {
        chamadas++;
        return transitorio && chamadas >= 3;
    }

    static void entrega(String nome, boolean transitorio,
                        boolean dlx) {
        System.out.println("== retry, " + nome);
        chamadas = 0;
        boolean ok = false;
        // 1 chamada + max-retries=3, na MESMA entrega
        for (int t = 1; t <= 4 && !ok; t++) {
            ok = listener(transitorio);
            // com multiplier=2: dorme 1 s, 2 s, 4 s
            // (padrão 1.0), mensagem sem ack
        }
        System.out.println("  entregas pelo broker: 1,"
            + " chamadas ao listener: " + chamadas);
        if (ok) {
            System.out.println("  ack: sai da fila");
            return;
        }
        // RejectAndDontRequeueRecoverer
        System.out.println("  reject sem requeue → "
            + (dlx ? "DLQ" : "descartada"));
    }

    public static void main(String[] args) {
        entrega("com DLX, permanente", false, true);
        entrega("sem DLX, permanente", false, false);
        entrega("erro transitório", true, true);
    }
}
```

```output
== retry, com DLX, permanente
  entregas pelo broker: 1, chamadas ao listener: 4
  reject sem requeue → DLQ
== retry, sem DLX, permanente
  entregas pelo broker: 1, chamadas ao listener: 4
  reject sem requeue → descartada
== retry, erro transitório
  entregas pelo broker: 1, chamadas ao listener: 3
  ack: sai da fila
```

```notes
16 = "Mesma entrega: o broker não vê as tentativas."
28 = "O recoverer padrão do Boot: esgotado o retry, rejeita sem requeue."
```

## incidente-precondition.log

{{quiz:c2-incident-1}}

# Publicar com garantia

- convertAndSend devolve void: sem confirms, o broker cair logo depois perde a mensagem sem exceção.
- O confirm diz que o broker assumiu a mensagem. Sem rota, ela também ganha ack e some: só o return, com mandatory, avisa.
- Confirm não é commit do banco: o dual write se resolve com outbox e consumidor idempotente.

## ideia.md

```md
# O que o publisher confirm garante
- `convertAndSend` devolve `void` e não espera nada: o broker cai logo depois, e a mensagem se perde sem exceção.
- O **conversor** padrão só faz String, `byte[]` e `Serializable`. Declare um `JacksonJsonMessageConverter`: o Boot o liga no template e nos listeners.
- **Confirm**: o broker assumiu a mensagem (gravou em disco; na quorum queue, o quórum aceitou).
- Sem rota, a mensagem também ganha ack e some. Só o **return** avisa, com `publisher-returns` e mandatory.
- Confirm não é commit do banco. Salvar e publicar são duas escritas (**dual write**): a aplicação pode cair entre elas. Para os dois lados, **outbox**.
```

```notes
3 = "O `SimpleMessageConverter` usa serialização Java: só uma classe Java igual lê."
```

```panel
kind = "table"
title = "O ack do confirm garante"
header = ["O broker guardou", "Havia fila", "O consumidor processou", "O banco fez commit"]
rows = [
  ["sim", "não, sem returns", "não", "não"],
]
```

## Confirmar.java

```java
import java.util.*;

public class Confirmar {
    static Map<String, String> bindings =
        Map.of("pedido.pago", "cobranca");
    static Map<String, Integer> filas = new HashMap<>();

    // o que o produtor fica sabendo, em ordem
    static List<String> publicar(String chave,
                                 boolean mandatory) {
        var avisos = new ArrayList<String>();
        String fila = bindings.get(chave);
        if (fila != null)
            filas.merge(fila, 1, Integer::sum);
        else if (mandatory)
            avisos.add("return: NO_ROUTE");
        avisos.add("confirm ack");
        return avisos;
    }

    static void mostrar(String chave, boolean mandatory) {
        var avisos = publicar(chave, mandatory);
        System.out.println(chave + ", mandatory="
            + mandatory + " -> "
            + String.join(", ", avisos));
    }

    public static void main(String[] args) {
        mostrar("pedido.pago", false);
        mostrar("pedido.pago.v2", false);
        mostrar("pedido.pago.v2", true);
        System.out.println("fila cobranca: "
            + filas.get("cobranca"));
    }
}
```

```output
pedido.pago, mandatory=false -> confirm ack
pedido.pago.v2, mandatory=false -> confirm ack
pedido.pago.v2, mandatory=true -> return: NO_ROUTE, confirm ack
fila cobranca: 1
```

```notes
16 = "O return sai antes do confirm: só ele diz que nenhuma fila recebeu."
17 = "Com ou sem rota, o broker confirma. O ack não diz que havia fila."
```

```panel
kind = "list"
title = "O mesmo, no application.yaml"
items = [
  "`spring.rabbitmq.publisher-confirm-type: correlated`",
  "`spring.rabbitmq.publisher-returns: true` (liga também o `mandatory` do template)",
]
```

## incidente-v2.log

{{quiz:c3-incident-1}}

# Escalar sem travar

- Escalo com concurrency e instâncias, e ajusto o prefetch ao tempo da tarefa.
- O que perco é a ordem de processamento; se ela importa, uso single active consumer ou filas por chave.

## ideia.md

```md
# Concorrência, prefetch e ordem
- Cada contêiner tem `concurrency` consumidores, um por thread (padrão 1), até `max-concurrency`. No listener: `concurrency = "3-10"`.
- **Prefetch**: quantas mensagens sem ack cada consumidor segura. Padrão do Spring AMQP: 250.
- Mais de um consumidor na fila perde a **ordem**, e o retry também embaralha. Se importa: **single active consumer**, ou filas por chave.
- O retry em memória segura a thread e o prefetch dela.
```

```notes
3 = "Bom para mensagens de milissegundos. Para um PDF de minutos, um consumidor fica com centenas enquanto o outro está ocioso."
```

## Prefetch.java

```java
public class Prefetch {
    static int[] tarefas = new int[20];   // segundos

    static void relatorio(String nome, int[] c) {
        System.out.println(nome + ": c1 = " + c[0]
            + " s, c2 = " + c[1] + " s, fim em "
            + Math.max(c[0], c[1]) + " s");
    }

    public static void main(String[] args) {
        for (int i = 0; i < 20; i++)
            tarefas[i] = i % 2 == 0 ? 1 : 30;

        // prefetch alto: o broker reparte em rodízio
        int[] grande = new int[2];
        for (int i = 0; i < 20; i++)
            grande[i % 2] += tarefas[i];
        relatorio("prefetch 250", grande);

        // prefetch 1: a próxima vai a quem acabar antes
        int[] um = new int[2];
        for (int t : tarefas)
            um[um[0] <= um[1] ? 0 : 1] += t;
        relatorio("prefetch 1  ", um);
    }
}
```

```output
prefetch 250: c1 = 10 s, c2 = 300 s, fim em 300 s
prefetch 1  : c1 = 156 s, c2 = 154 s, fim em 156 s
```

```notes
17 = "O rodízio deu todas as tarefas lentas a c2. O c1 fica ocioso depois de 10 s."
23 = "Prefetch 1: a próxima só chega quando há ack. Quem acaba antes pega mais."
```

```panel
kind = "bars"
title = "Tempo total, 2 consumidores, 20 tarefas"
caption = "A memória por instância é concurrency × prefetch × tamanho da mensagem."
unit = "s"
items = [
  { label = "prefetch 250", value = 300.0, color = "erro", text = "300 s" },
  { label = "prefetch 1", value = 156.0, color = "ok", text = "156 s" },
]
```

# Mais fundo: o que o entrevistador cava

- Espera longa sai da aplicação: fila de retry com TTL e DLX de volta, e o x-death conta as voltas.
- Confirms em lote: publico tudo, guardo os CorrelationData e espero uma vez, em vez de um get() por mensagem.
- No RabbitMQ 4.3, só basic.reject conta para o limite da quorum queue; o nack com requeue deixa o loop passar.

## retry-no-broker.md

```md
# Espera longa sai da aplicação
- Fila `cobranca.retry` **sem consumidor**, com `x-message-ttl` e uma DLX que aponta de volta para o exchange principal.
- O header `x-death` conta as voltas e decide quando ir para a DLQ final. A thread fica livre.
- Desenho de erro de ponta a ponta: **classificar**; DLX por policy em toda fila de negócio; DLQ com dono, alerta e replay; listener idempotente pelo id de negócio.
- Retry com estado (`stateless=false`): devolve ao broker entre as tentativas e conta pelo `messageId`. Serve quando há transação para desfazer.
- Na quorum queue, o limite de 20 entregas lê o `x-delivery-count`. Desde o RabbitMQ 4.3, só o `basic.reject` de uma entrega soma; um `basic.nack` com requeue volta sem contar.
```

```panel
kind = "flow"
title = "Fila de retry com TTL"
steps = [
  "cobranca.pedido-pago",
  "reject sem requeue",
  "cobranca.retry",
  "TTL vence",
  "x-death ≥ N",
]
```

## ConfirmLote.java

```java
import java.util.*;

public class ConfirmLote {
    static final int RTT = 5; // ms até o confirm

    record Confirm(String id, boolean ack) {}

    // o broker recusa (nack) a P-250
    static Confirm broker(String id) {
        return new Confirm(id, !id.equals("P-250"));
    }

    public static void main(String[] args) {
        int t = 0;
        for (int i = 1; i <= 500; i++) {
            broker("P-" + i);
            t += RTT;      // get(): espera cada confirm
        }
        System.out.println("um a um: " + t + " ms");

        var pendentes = new ArrayList<Confirm>();
        for (int i = 1; i <= 500; i++)
            pendentes.add(broker("P-" + i));
        var nack = pendentes.stream()
            .filter(c -> !c.ack())
            .map(Confirm::id).toList();
        // uma espera para o lote inteiro
        System.out.println("em lote: " + RTT
            + " ms, nack: " + nack);
    }
}
```

```output
um a um: 2500 ms
em lote: 5 ms, nack: [P-250]
```

```notes
17 = "Esperar cada confirm serializa a publicação em idas e voltas ao broker. Relógio simulado, 5 ms por confirm."
25 = "O CorrelationData com o pedidoId diz qual mensagem reenviar."
```

```panel
kind = "text"
title = "E as transações do canal?"
lines = [
  "O `channelTransacted=true` também garante a publicação, mas cada commit espera o broker. E o protocolo proíbe o mesmo canal em modo transacional e em modo confirm.",
]
```

## incidente-nack.log

{{quiz:c5-incident-1}}
