+++
title = "Spring Kafka a fundo"
npc = "Vindimadora Leonor"
hello = [
  "Cada fileira de parreira tem número, e eu anoto até onde já colhi.",
  "Anotar antes de colher é pular uvas. Anotar só no fim é colher de novo.",
]
after = "Anote depois do cesto cheio, e faça a colheita aguentar ser repetida."

[techniques.ack-after-effect]
name = "Ack depois do efeito"
desc = "Confirme o offset só depois do efeito: no máximo repete (at-least-once); confirmar antes pode pular registro."

[techniques.blocking-retry]
name = "Retry bloqueante no estado"
desc = "Eventos de estado da mesma entidade usam o DefaultErrorHandler, que segura a partição; @RetryableTopic quebra a ordem."

[techniques.safe-deserializer]
name = "Embrulhar o desserializador"
desc = "ErrorHandlingDeserializer com o Jackson como delegado: bytes inválidos viram registro com erro, que o DefaultErrorHandler com DeadLetterPublishingRecoverer manda à DLT."
+++

# Quando o offset anda

- O offset confirmado é o próximo a ler: processado e não confirmado volta, confirmado e não processado some.
- O Spring confirma pelo AckMode, e o padrão BATCH confirma só depois do lote do poll(), até 500 registros.
- Nenhum modo fecha a janela entre o efeito e o commit: o consumidor precisa ser idempotente, e o ack vem depois do efeito.

## ideia.md

```md
# Quando o offset anda
- O offset confirmado do grupo é o **próximo a ler**. Quem assume a partição (queda, rebalance, deploy) começa dali.
- O Spring desliga o auto commit do cliente e confirma ele mesmo, pelo **AckMode**. O padrão, **BATCH**, confirma depois de processar o lote inteiro do `poll()`.
- Processado e não confirmado **volta**. Confirmado e não processado **some**.
- Nenhum modo elimina a duplicata: entre o efeito e o commit há uma janela. O consumidor precisa ser idempotente.
```

```notes
3 = "O marcador de página só anda no fim do capítulo: até 500 registros (`max.poll.records`)."
```

```panel
kind = "table"
title = "AckMode"
caption = "TIME, COUNT e COUNT_TIME confirmam os pendentes por tempo ou contagem."
header = ["Modo", "Quando confirma", "Se morre no meio"]
rows = [
  ["BATCH (padrão)", "depois do lote do `poll()`", "volta até 500 registros"],
  ["RECORD", "depois de cada registro", "volta o registro da vez"],
  ["MANUAL", "`acknowledge()` no método; o commit sai no fim do lote", "como BATCH"],
  ["MANUAL_IMMEDIATE", "`acknowledge()` confirma na hora", "como RECORD, se o ack vier depois do efeito"],
]
```

## Offsets.java

```java
import java.util.ArrayList;
import java.util.List;

public class Offsets {
    enum Modo { BATCH, RECORD, ACK_ANTES }

    static void rodar(Modo m, boolean depoisDoEfeito) {
        int[] feitos = new int[6]; // offsets 0..5
        int ok = 0;                // offset confirmado
        for (int n = 0; n < 6; n++) {
            if (m == Modo.ACK_ANTES) ok = n + 1;
            if (n == 3 && !depoisDoEfeito)
                break;             // SIGKILL
            feitos[n]++;           // a cobrança
            if (n == 3) break;     // antes do commit
            if (m == Modo.RECORD) ok = n + 1;
        }
        // BATCH só confirmaria no fim do lote.
        // Outro consumidor assume no confirmado:
        for (int n = ok; n < 6; n++) feitos[n]++;
        List<Integer> dup = new ArrayList<>();
        List<Integer> perdeu = new ArrayList<>();
        for (int i = 0; i < 6; i++) {
            if (feitos[i] > 1) dup.add(i);
            if (feitos[i] == 0) perdeu.add(i);
        }
        System.out.println(m
            + (depoisDoEfeito ? " (após o efeito)" : "")
            + ": volta no " + ok
            + ", repete " + dup + ", perde " + perdeu);
    }

    public static void main(String[] args) {
        rodar(Modo.BATCH, false);
        rodar(Modo.RECORD, false);
        rodar(Modo.RECORD, true);
        rodar(Modo.ACK_ANTES, false);
    }
}
```

```output
BATCH: volta no 0, repete [0, 1, 2], perde []
RECORD: volta no 3, repete [], perde []
RECORD (após o efeito): volta no 3, repete [3], perde []
ACK_ANTES: volta no 4, repete [], perde [3]
```

```notes
11 = "O offset andou antes da cobrança."
15 = "Queda depois do efeito e antes do commit: a janela encolheu para um registro, mas não fechou."
```

## incidente-rollout.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# O laço do contêiner

- Cada @KafkaListener vira um contêiner, e concurrency = N cria N consumidores, cada um com a sua thread.
- O método roda na thread do consumidor: lote lento passa de max.poll.interval.ms e o consumidor sai do grupo.
- Os consumidores úteis são instâncias × concurrency, até o número de partições; passar o trabalho a outra thread perde registro.

## ideia.md

```md
# O laço do consumidor
- Cada `@KafkaListener` vira um contêiner. Com `concurrency = N`, são N consumidores, cada um com a sua thread: o `KafkaConsumer` não é thread-safe.
- O seu método roda **na thread do consumidor**, no laço `poll()`, processar, confirmar, `poll()`.
- Se o lote passa de `max.poll.interval.ms`, o consumidor sai do grupo, há rebalance e o lote volta para outro.
- Consumidores úteis: instâncias × concurrency, **até o número de partições**. O resto fica ocioso.
```

```panel
kind = "flow"
title = "O laço"
caption = "Se o passo 2 passar de 5 min, o consumidor sai do grupo."
steps = [
  "poll() até 500",
  "seu método, registro a registro",
  "commit",
  "poll() de novo",
]
```

## Laco.java

```java
public class Laco {
    public static void main(String[] args) {
        int msPorRegistro = 700;
        int prazo = 300;   // s: max.poll.interval.ms
        for (int lote : new int[] {500, 100}) {
            int s = lote * msPorRegistro / 1000;
            System.out.println("poll de " + lote + ": "
                + s + " s de " + prazo + " s -> "
                + (s > prazo
                    ? "expulso: o lote volta inteiro"
                    : "cabe"));
        }
        int instancias = 2, concurrency = 6;
        int particoes = 6;
        int consumidores = instancias * concurrency;
        int uteis = Math.min(consumidores, particoes);
        System.out.println(consumidores
            + " consumidores: trabalham " + uteis
            + ", ociosos "
            + (consumidores - uteis));
    }
}
```

```output
poll de 500: 350 s de 300 s -> expulso: o lote volta inteiro
poll de 100: 70 s de 300 s -> cabe
12 consumidores: trabalham 6, ociosos 6
```

```notes
4 = "O padrão do `max.poll.interval.ms` é 5 minutos."
5 = "500 registros por poll é o padrão do cliente."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-threads.log

{{quiz:c2-incident-1}}

# O registro que falha

- Exceção não é queda: o contêiner confirma o processado e faz seek para o registro que falhou, e os anteriores não voltam.
- Sem configuração, são 10 tentativas sem espera, e depois só loga e segue: a DLT guarda o registro, e erro que não melhora vai direto.
- Bytes ilegíveis quebram dentro do poll(): o ErrorHandlingDeserializer transforma a falha num registro que o handler manda à DLT.

## ideia.md

```md
# Exceção não é queda
- Com exceção no método, o contêiner confirma o que já foi processado, chama o `DefaultErrorHandler`, e ele faz **seek** para o registro que falhou.
- Sem configuração: 10 tentativas, sem espera, e depois **só loga e segue**. A mensagem some do fluxo.
- Para guardar, o `DeadLetterPublishingRecoverer` publica na **DLT** (Dead Letter Topic, Tópico de Mensagens Mortas), `<tópico>-dlt`.
- Erro que não melhora tentando (validação) vai direto: `addNotRetryableExceptions`.
- O backoff é um `sleep` na thread do consumidor.
- Se o desserializador não lê os bytes, o erro estoura dentro do `poll()`: o registro nem chega ao método, e o handler não tem o que pular. O `ErrorHandlingDeserializer` envolve o desserializador real (o delegado) e põe a falha num header do registro.
```

```notes
6 = "A soma das esperas conta contra o `max.poll.interval.ms` do capítulo anterior."
```

```panel
kind = "table"
title = "O que volta"
header = ["O que houve", "O que volta"]
rows = [
  ["queda ou rebalance", "o lote desde o último commit"],
  ["exceção no método", "o registro que falhou e os seguintes"],
]
```

## Seek.java

```java
import java.util.List;

public class Seek {
    static boolean falha(int pos, int t, int falhas) {
        return pos == 3 && t <= falhas;
    }

    static void rodar(String nome, int falhas) {
        System.out.println("== " + nome);
        var lote = List.of(0, 1, 2, 3, 4, 5);
        for (int pos : lote) {
            int t = 1;
            for (; falha(pos, t, falhas); t++) {
                if (t == 1) {
                    System.out.println("  exceção no "
                        + pos + ": commit até " + pos
                        + ", seek " + pos);
                    System.out.println("    voltam "
                        + lote.subList(pos, 6)
                        + ", não voltam "
                        + lote.subList(0, pos));
                }
                if (t == 10) {
                    System.out.println("  10 tentativas: "
                        + "logado e pulado");
                    break;
                }
            }
            if (t > 1 && t < 10)
                System.out.println(
                    "  passou na tentativa " + t);
        }
    }

    public static void main(String[] args) {
        rodar("falha 2 vezes, depois passa", 2);
        rodar("falha sempre", 100);
    }
}
```

```output
== falha 2 vezes, depois passa
  exceção no 3: commit até 3, seek 3
    voltam [3, 4, 5], não voltam [0, 1, 2]
  passou na tentativa 3
== falha sempre
  exceção no 3: commit até 3, seek 3
    voltam [3, 4, 5], não voltam [0, 1, 2]
  10 tentativas: logado e pulado
```

```notes
15 = "Ao falhar, o contêiner confirma até o 3 e faz seek: o 3 e os seguintes voltam."
```

## incidente-poison.log

{{quiz:c3-incident-1}}

# Bloquear ou desviar

- Retry bloqueante segura a partição: a ordem por chave fica, e a vazão daquela partição para.
- @RetryableTopic libera a partição, mas perde a garantia de ordem.
- Mudança de estado da mesma entidade fica no bloqueante, com checagem de versão; eventos independentes vão para o desvio.

## ideia.md

```md
# Bloquear ou desviar
- **Bloqueante**: segura a partição enquanto tenta.
- **`@RetryableTopic`**: publica num tópico de retry e libera a partição. A documentação avisa: perde a ordem.
- Estado da mesma entidade: bloqueante, ignorando evento com versão menor que a gravada. Eventos independentes (e-mail): desviado.
```

```panel
kind = "table"
title = "Bloqueante e @RetryableTopic"
header = ["", "Bloqueante", "`@RetryableTopic`"]
rows = [
  ["Ordem", "preservada", "perdida"],
  ["Partição", "parada durante a tentativa", "livre"],
  ["Onde mora a espera", "na thread do consumidor", "em outro tópico"],
  ["Quando usar", "estado de uma entidade", "eventos independentes"],
]
```

## Ordem.java

```java
public class Ordem {
    record Evento(String status, int versao) {}

    static String estado;
    static int versao;

    static void aplicar(Evento e, boolean checar) {
        if (checar && e.versao() < versao) return;
        estado = e.status();
        versao = e.versao();
    }

    static void rodar(String nome, boolean desviar,
                      boolean checar) {
        estado = ""; versao = 0;
        var pago = new Evento("PAGO", 1);
        var enviado = new Evento("ENVIADO", 2);
        if (desviar) {
            aplicar(enviado, checar); // PAGO foi ao retry
            aplicar(pago, checar);    // e volta depois
        } else {
            aplicar(pago, checar);    // na partição
            aplicar(enviado, checar);
        }
        System.out.printf("%-18s %s%n",
            nome + ":", estado);
    }

    public static void main(String[] args) {
        rodar("bloqueante", false, false);
        rodar("desviado", true, false);
        rodar("desviado + versão", true, true);
    }
}
```

```output
bloqueante:        ENVIADO
desviado:          PAGO
desviado + versão: ENVIADO
```

```notes
8 = "É a mesma ideia de ignorar valor velho. Só protege se o evento leva versão."
```

## incidente-status.log

{{quiz:c4-incident-1}}

# Publicar e transacionar

- send() só põe no buffer e devolve um future: ignorá-lo esconde a falha, e .get() em cada envio derruba a vazão.
- Com transaction-id-prefix, o offset consumido e os send() do método são confirmados juntos, e quem lê a saída usa read_committed.
- É exactly-once só de Kafka para Kafka: o efeito externo ainda se repete, então o INSERT precisa ser idempotente.

## ideia.md

```md
# Enviar é assíncrono; transação é de Kafka a Kafka
- `send()` põe no buffer e devolve um `CompletableFuture`. Ignorar o future esconde a falha num log; `.get()` em cada envio derruba a vazão. Use `whenComplete`, ou espere o lote no fim.
- Com `transaction-id-prefix`, o Boot cria o `KafkaTransactionManager`: uma transação por registro, com os `send()` do método e o offset consumido.
- Quem lê a saída precisa de `read_committed`. O padrão do Boot é `read_uncommitted`.
- É **exactly-once só de Kafka para Kafka**. O efeito externo (INSERT, HTTP, e-mail) se repete.
```

```notes
3 = "O prefixo vale para o template, não só para o listener: todo `send()` dele passa a exigir uma transação aberta."
5 = "É a mesma fronteira do Arquipélago, agora vista no Spring."
```

```panel
kind = "flow"
title = "Uma transação por registro"
steps = [
  "contêiner abre a transação",
  "seu método: send() entra nela",
  "offset consumido",
  "commit: os dois ou nenhum",
]
```

## armadilha.java

{{quiz:c5-trap-1}}

## incidente-review.log

{{quiz:c5-incident-1}}

# Mais fundo: o que o entrevistador cava

- A DLT publica na mesma partição do original e precisa de template de byte[] para o que não deu para ler.
- O @Transactional do JPA com KafkaTemplate transacional são dois commits em sequência; o outbox fecha o buraco.
- Teste de consumidor com broker de verdade e Awaitility, incluindo o caminho da DLT.

## incidente-dlt.log

{{quiz:c6-incident-1}}

## ideia.md

```md
# Dois commits, protocolos novos, testes
- `@Transactional` do JPA (Jakarta Persistence API, API de Persistência Jakarta) com `KafkaTemplate` transacional: o Spring sincroniza, mas são **dois commits em sequência**, não transação distribuída. Quem fecha o buraco é o outbox.
- **KIP-848** (Kafka Improvement Proposal, Proposta de Melhoria do Kafka): o commit não muda. O broker calcula a divisão, e o rebalance move só as partições que mudaram, e o `onPartitionsAssigned` pode vir várias vezes, em pedaços.
- **Share groups** (Kafka 4.2): vários consumidores na mesma partição, ack por registro, concorrência acima das partições, ao custo da ordem. O Boot 4.1.2 não autoconfigura.
```

```panel
kind = "table"
title = "@EmbeddedKafka e Testcontainers"
caption = "Espere o efeito com Awaitility, nunca com `Thread.sleep`."
header = ["", "@EmbeddedKafka", "Testcontainers"]
rows = [
  ["O que sobe", "broker dentro do processo do teste (KRaft)", "broker real num contêiner Docker"],
  ["Ligação com o Boot", "preenche `bootstrap-servers` sozinho", "`@ServiceConnection`"],
  ["Ponto forte", "sem Docker, sobe rápido", "mesma versão de produção"],
  ["Ponto fraco", "a versão do broker é a do jar de teste", "precisa de Docker no CI, e é mais lento"],
]
```
