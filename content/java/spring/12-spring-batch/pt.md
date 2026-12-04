+++
title = "Spring Batch"
npc = "Celeireiro Juvenal"
hello = [
  "No celeiro, saco entra de dez em dez, e cada lote vai para o livro.",
  "Choveu no meio? Abro o livro e sigo do último lote anotado.",
]
after = "No livro, anote o dia, nunca a hora: o mesmo dia não entra duas vezes."

[techniques.day-identifying-parameter]
name = "Dia como parâmetro identificador"
desc = "Job de negócio se identifica pelo que processa, sem incrementer nem timestamp, e rodar de novo vira restart."

[techniques.retry-transient-only]
name = "Retry e skip separados no step"
desc = "No step faultTolerant, retry() lista só as exceções passageiras e skip() as de dado: a linha inválida é pulada de cara, sem 3 tentativas com espera."

[techniques.batch-jdbc-starter]
name = "Starter batch-jdbc"
desc = "No Boot 4, use spring-boot-starter-batch-jdbc para o JobRepository gravar no banco e permitir restart."
+++

# O lote é a transação

- Um chunk é uma transação: ler, processar e gravar N itens, com o checkpoint salvo no mesmo commit.
- Falhou sem tolerância: o chunk inteiro é desfeito, o que já tinha commit fica, e o restart segue do checkpoint.
- Chunk maior dá menos commits, mas rollback, memória e locks maiores: começo com centenas e meço.

## ideia.md

```md
# O lote é a transação
Como o cartório: carimba de 10 em 10. A luz cai no 6º lote, e só ele se perde.
- **Job** é o processamento inteiro, feito de **Steps**. O step é tasklet (uma tarefa só: limpar staging, mover arquivo) ou chunk.
- No chunk, o `ItemReader` devolve um item por vez, o `ItemProcessor` transforma ou filtra, e o `ItemWriter` grava N de uma vez.
- Ler, processar e gravar os N é **uma transação**. N é o commit interval.
- No commit, o checkpoint (o `ExecutionContext`) vai na mesma transação: dados e posição andam juntos.
- Batch 6: `.chunk(500).transactionManager(tx)`. Sem o `transactionManager`, entra um `ResourcelessTransactionManager`, que não faz nada. No Batch 5: `chunk(10, tx)`.
```

```notes
4 = "O `JdbcBatchItemWriter` (JDBC, Java Database Connectivity, Conectividade Java com Banco de Dados) manda o chunk como um batch só. Devolver null no processor descarta o item."
```

```panel
kind = "flow"
title = "Uma transação"
steps = [
  "read x N",
  "process x N",
  "write(lista)",
  "COMMIT",
]
```

## Chunks.java

```java
import java.util.*;

public class Chunks {
    static final int CHUNK = 10, TOTAL = 100;
    static int checkpoint = 0; // JobRepository
    static List<Integer> destino =
        new ArrayList<>();

    static String rodar(int falhaEm) {
        while (checkpoint < TOTAL) {
            var tx = new ArrayList<Integer>();
            int fim = checkpoint + CHUNK;
            for (int i = checkpoint + 1;
                     i <= fim; i++) {
                if (i == falhaEm) // rollback
                    return "FAILED no item " + i
                        + ", checkpoint "
                        + checkpoint;
                tx.add(i);
            }
            destino.addAll(tx);  // commit:
            checkpoint = fim;    // dados + posição
        }
        return "COMPLETED, checkpoint "
            + checkpoint;
    }

    public static void main(String[] args) {
        System.out.println("execução 1: "
            + rodar(57));
        System.out.println("  no destino: "
            + destino.size());
        // corrigiram o 57; mesma JobInstance
        System.out.println("execução 2: "
            + rodar(-1));
        System.out.println("  no destino: "
            + destino.size() + ", distintos: "
            + destino.stream().distinct().count());
    }
}
```

```output
execução 1: FAILED no item 57, checkpoint 50
  no destino: 50
execução 2: COMPLETED, checkpoint 100
  no destino: 100, distintos: 100
```

```notes
15 = "Rollback: o chunk 51 a 60 inteiro some, porque nada dele chegou ao destino."
21 = "Commit: dados e posição na mesma transação. É isso que faz o restart não duplicar."
```

```panel
kind = "table"
title = "O tamanho do chunk é uma troca"
caption = "Não há número certo: comece com algumas centenas, meça a vazão e o tempo de transação, e ajuste."
header = ["", "Menor", "Maior"]
rows = [
  ["Commits", "mais", "menos"],
  ["Batch JDBC", "menos eficiente", "mais eficiente"],
  ["Rollback", "pequeno", "grande"],
  ["Memória e locks", "menos", "mais, por mais tempo"],
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# O JobRepository lembra o que já rodou

- A JobInstance é o job mais os parâmetros identificadores: o dia, não a hora. Disparar de novo o mesmo dia vira restart ou "já completo".
- O RunIdIncrementer ou um timestamp como identificador cria instância nova a cada disparo e desliga o restart.
- No Boot 4, só o spring-boot-starter-batch guarda em memória, sem restart: use o starter batch-jdbc.

## ideia.md

```md
# O livro de ponto da obra
- **JobInstance** é o job mais os parâmetros **identificadores**: `importacaoPagamentos` do dia 2026-10-27.
- Cada tentativa é uma **JobExecution**. Cada step dela tem uma **StepExecution**, com contadores e o **ExecutionContext**.
- Identificador é o que se processa: o dia, o nome lógico do arquivo.
- O como (caminho no disco, tamanho do chunk) vai com `addString(nome, valor, false)`.
```

```notes
2 = "No banco, a `BATCH_JOB_INSTANCE` tem unicidade em nome do job + hash dos identificadores."
3 = "O `ExecutionContext` guarda a posição do reader, como `leitorExtrato.read.count = 50`, salva em cada commit."
```

```panel
kind = "table"
title = "Mesmos parâmetros: o que acontece"
header = ["Última execução", "O que acontece"]
rows = [
  ["nenhuma", "cria a instância e a 1ª execução"],
  ["FAILED ou STOPPED", "restart: steps COMPLETED são pulados, e o que falhou reabre o reader no checkpoint"],
  ["COMPLETED", "`JobInstanceAlreadyCompleteException`"],
  ["STARTED", "`JobExecutionAlreadyRunningException`"],
]
```

```panel
kind = "table"
title = "Boot 3 e Boot 4"
caption = "Num PostgreSQL de verdade, as tabelas BATCH_* vêm da sua migração."
header = ["", "Boot 3 / Batch 5", "Boot 4 / Batch 6"]
rows = [
  ["Repositório padrão", "JDBC, com DataSource", "`ResourcelessJobRepository`: memória, sem restart"],
  ["Starter", "`spring-boot-starter-batch`", "`spring-boot-starter-batch-jdbc` para ter JDBC"],
  ["`@EnableBatchProcessing`", "a autoconfiguração recua inteira (tabelas e runner)", "recuam repositório e tabelas; o runner continua"],
]
```

## Instancias.java

```java
import java.util.*;

public class Instancias {
    // o JobRepository: instância -> última execução
    static Map<String, String> repo = new HashMap<>();
    static String ultima;
    static int runId = 0;

    static String start(String dia, boolean inc) {
        // job + hash dos parâmetros identificadores
        ultima = "fechar|dia=" + dia
            + (inc ? "|run.id=" + ++runId : "");
        String status = repo.get(ultima);
        if (status == null) {
            repo.put(ultima, "STARTED");
            return "nova instância";
        }
        return switch (status) {
            case "FAILED" -> {
                repo.put(ultima, "STARTED");
                yield "restart da que falhou";
            }
            case "COMPLETED" ->
                "JobInstanceAlreadyCompleteException";
            default ->
                "JobExecutionAlreadyRunningException";
        };
    }

    public static void main(String[] args) {
        for (boolean inc : List.of(false, true)) {
            repo.clear(); runId = 0;
            System.out.println(inc ? "com incrementer:"
                : "sem incrementer:");
            System.out.println(
                "  1º: " + start("27", inc));
            repo.put(ultima, "FAILED");   // chunk 300
            System.out.println(
                "  2º: " + start("27", inc));
            repo.put(ultima, "COMPLETED");
            System.out.println(
                "  3º: " + start("27", inc));
        }
    }
}
```

```output
sem incrementer:
  1º: nova instância
  2º: restart da que falhou
  3º: JobInstanceAlreadyCompleteException
com incrementer:
  1º: nova instância
  2º: nova instância
  3º: nova instância
```

```notes
11 = "A chave é o job mais o hash dos parâmetros identificadores."
12 = "Com incrementer, o run.id entra na chave: todo disparo é uma instância nova."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Quando um item falha: skip, retry e scan

- Com faultTolerant, falha no reader ou no processor é de um item; no writer, vira rollback e scan.
- Retry é para o passageiro, skip é para o determinístico, e retry(Exception) espera 1 s por tentativa à toa.
- O skipLimit é o alarme de dado ruim, e o SkipListener grava o motivo de cada skip.

## ideia.md

```md
# Refugo, retry e scan
Linha de montagem: peça defeituosa vai para o refugo, parafusadeira engasgada tenta de novo, refugo cheio para a linha.
- Sem `.faultTolerant()`: qualquer exceção desfaz o chunk, e o step termina FAILED.
- No reader ou no processor, a falha é de **um item**: retry ali mesmo; esgotou e é pulável, o item sai e o chunk segue, sem rollback.
- No writer, ele recebeu o chunk inteiro e não sabe qual item quebrou. Esgotou e é pulável: rollback e **modo scan**, um item por transação.
- **Retry** para o passageiro (deadlock, timeout). **Skip** para o determinístico (linha mal formatada).
- O `skipLimit` soma leitura, processamento e escrita (padrão 10).
```

```notes
6 = "O `retryLimit` padrão é 0, e configurá-lo sem `retry(...)` tenta de novo qualquer Exception."
7 = "Todo skip vai para um `SkipListener` que grava o motivo numa tabela de rejeitados. Sem ele, os itens somem."
```

## Scan.java

```java
import java.util.*;

public class Scan {
    static List<Integer> destino = new ArrayList<>();
    static int tx = 0;

    static int processar(int item) {
        return item;
    }

    static void escrever(List<Integer> itens) {
        for (int i : itens)
            if (i == 57) // falha permanente
                throw new IllegalStateException("57");
        destino.addAll(itens);
    }

    static void chunk(int de) {
        tx++;
        var itens = new ArrayList<Integer>();
        for (int i = de; i < de + 10; i++)
            itens.add(processar(i));
        try {
            escrever(itens);
        } catch (IllegalStateException e) {
            System.out.println("tx-" + tx + " chunk ["
                + de + ".." + (de + 9) + "]: writer"
                + " falhou no " + e.getMessage()
                + " -> ROLLBACK, scan");
            for (int i = de; i < de + 10; i++)
                varrer(i);
        }
    }

    static void varrer(int item) {
        tx++;
        try {
            escrever(List.of(processar(item)));
            System.out.println("  scan tx-" + tx
                + " item " + item + " COMMIT");
        } catch (IllegalStateException e) {
            System.out.println("  scan tx-" + tx
                + " item " + item + " ROLLBACK, pulado");
        }
    }

    public static void main(String[] args) {
        for (int de = 1; de <= 91; de += 10) chunk(de);
        System.out.println("destino: " + destino.size()
            + " linhas, sem o 57: "
            + !destino.contains(57));
    }
}
```

```output
tx-6 chunk [51..60]: writer falhou no 57 -> ROLLBACK, scan
  scan tx-7 item 51 COMMIT
  scan tx-8 item 52 COMMIT
  scan tx-9 item 53 COMMIT
  scan tx-10 item 54 COMMIT
  scan tx-11 item 55 COMMIT
  scan tx-12 item 56 COMMIT
  scan tx-13 item 57 ROLLBACK, pulado
  scan tx-14 item 58 COMMIT
  scan tx-15 item 59 COMMIT
  scan tx-16 item 60 COMMIT
destino: 99 linhas, sem o 57: true
```

```notes
25 = "Falha permanente no 57. O writer recebeu 10 itens e não sabe qual quebrou: desfaz tudo e varre um por transação."
38 = "O processor roda de novo no scan, para cada item."
```

## incidente-leiaute.log

{{quiz:c3-incident-1}}

# Disparar sem rodar duas vezes

- Disparo na subida, @Scheduled ou CronJob: com várias réplicas, o @Scheduled dispara em todas, e o CronJob com Forbid é o mais limpo.
- Idempotência em duas camadas: o JobRepository transforma "rodar de novo" em restart ou "já feito", e o writer aguenta gravar o mesmo item duas vezes.
- Pod morto no meio deixa a execução STARTED e trava os disparos: confirmo que morreu, recover e restart.

## ideia.md

```md
# Quem dispara, e quantas vezes
Na padaria: o padeiro que mora em cima, ou o chamado pela agenda.
- **Na subida**: `spring.batch.job.enabled`, padrão true.
- **`@Scheduled`** num serviço no ar: com 3 réplicas, os 3 disparam.
- **CronJob do Kubernetes**: a imagem sobe, roda e termina. O mais limpo para job pesado.
- **Idempotência em duas camadas**: o JobRepository e o writer.
- Pod morto não atualiza o repositório: a execução fica STARTED. Antes do restart, `JobOperator.recover` (Batch 6) a encerra.
```

```notes
4 = "Quem segura é a unicidade de BATCH_JOB_INSTANCE, só com dia identificador e repositório JDBC: por acidente. Use trava ou tire o job do serviço."
6 = "Sobram janelas: commit confirmado sem a resposta chegar, step sem estado, parâmetro mudado, disparo manual."
```

```panel
kind = "list"
title = "O CronJob em YAML (YAML Ain't Markup Language, YAML Não É Linguagem de Marcação)"
items = [
  "`schedule` e `timeZone`",
  "`concurrencyPolicy: Forbid`: não começa outro se o anterior ainda roda",
  "`backoffLimit`: o pod de novo faz o papel do restart",
  "`restartPolicy: Never`",
  "O runner trata `JobInstanceAlreadyCompleteException` como sucesso: código de saída 0",
]
```

## Regravar.java

```java
import java.util.*;
import java.util.function.Consumer;
import java.util.stream.IntStream;

public class Regravar {
    static List<Integer> simples = new ArrayList<>();
    static Set<Integer> unica = new LinkedHashSet<>();

    // insert simples
    static void insert(List<Integer> chunk) {
        simples.addAll(chunk);
    }

    // insert ... on conflict (id) do nothing
    static void upsert(List<Integer> chunk) {
        unica.addAll(chunk);
    }

    static void rodar(Consumer<List<Integer>> writer) {
        int checkpoint = 0;
        boolean caiu = false;
        while (checkpoint < 100) {
            var chunk = IntStream
                .rangeClosed(checkpoint + 1,
                             checkpoint + 10)
                .boxed().toList();
            writer.accept(chunk);     // COMMIT
            if (checkpoint == 50 && !caiu) {
                caiu = true;     // resposta perdida:
                continue;        // sem checkpoint
            }
            checkpoint += 10;
        }
    }

    public static void main(String[] args) {
        rodar(Regravar::insert);
        System.out.println("insert simples: "
            + simples.size() + " linhas, "
            + simples.stream().distinct().count()
            + " distintas");
        rodar(Regravar::upsert);
        System.out.println("on conflict: "
            + unica.size() + " linhas");
    }
}
```

```output
insert simples: 110 linhas, 100 distintas
on conflict: 100 linhas
```

```notes
16 = "O Set ignora o id que já existe, como o ON CONFLICT DO NOTHING do banco."
29 = "O banco confirmou o chunk 51 a 60, mas a resposta se perdeu: o restart lê o mesmo chunk de novo."
```

## incidente-already-running.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Escalar começa medindo. Multi-thread só paraleliza o processor; o particionamento em faixas disjuntas mantém o restart por faixa.
- STARTED preso pede recover só com certeza de que o pod morreu; UNKNOWN pede conferir os dados antes de liberar.
- O scan roda o processor de novo: efeito colateral nele roda duas vezes.

## incidente-unknown.log

{{quiz:c5-incident-1}}

## escala.md

```md
# Escalar sem perder o restart
Primeiro **meça**: a query do reader, as idas e voltas do writer, a chamada remota no processor.
- **Multi-thread** (Batch 6): só o processor roda em várias threads, e precisa ser thread-safe.
- **Particionamento**: um `Partitioner` divide em faixas disjuntas e estáveis, cada uma com restart próprio. É o que mais aparece.
- **Remote chunking**: o gerente lê sozinho e manda os itens aos trabalhadores.
- **Desligamento gracioso** (Batch 6): o `JobExecutionShutdownHook` faz o sinal de parada do Kubernetes encerrar o step na fronteira do chunk, com o job STOPPED, pronto para restart.
```

```notes
3 = "No Batch 5, eram o reader e o writer que precisavam ser thread-safe."
```

```panel
kind = "list"
title = "Scan e processor"
items = [
  "No scan, o processor roda de novo para cada item: a escrita que falhou pode ter alterado os objetos de saída, como um id de JPA (Jakarta Persistence API, API de Persistência Jakarta) atribuído no flush desfeito.",
  "Saída imutável e processor caro: `processorNonTransactional()` guarda a saída e a reaproveita.",
]
```

```panel
kind = "table"
title = "Escalar, em ordem de complexidade"
header = ["Técnica", "O que paraleliza", "Quando usar"]
rows = [
  ["multi-thread", "só o processor", "o cálculo pesado está no processor"],
  ["particionamento", "leitura, processamento e escrita, por faixa", "volume grande, com restart por partição"],
  ["remote chunking", "processar e gravar nos trabalhadores", "só se o gargalo é processar"],
]
```

## armadilha.java

{{quiz:c5-trap-1}}
