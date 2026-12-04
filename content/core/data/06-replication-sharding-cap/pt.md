+++
title = "Replicação, sharding e CAP"
npc = "Dona Iolanda Réplica"
hello = [
  "Eu copio os avisos do quadro oficial para cada corredor. Um por vez.",
  "Leia aqui logo depois de escrever lá, e você lê o aviso de ontem.",
]
after = "Acabou de escrever? Leia na fonte. A cópia chega, mas chega depois."

[techniques.read-your-writes]
name = "Ler o que escreveu"
desc = "Logo depois de gravar, leia do primário ou espere a réplica alcançar a posição da escrita."

[techniques.consistent-hash-ring]
name = "Anel de hashing consistente"
desc = "Shards em pontos de um anel: um shard novo pega só a sua fatia, em vez de mover quase tudo como hash % N."
+++

# A cópia chega depois

- Toda escrita vai ao primário, que grava no WAL e manda o log às réplicas; elas aplicam na mesma ordem e servem leitura.
- Na assíncrona o COMMIT não espera a réplica: logo depois de gravar, quem lê nela vê o valor velho. É o replication lag.
- Read-your-writes tem três saídas: ler do primário logo após escrever, esperar a réplica aplicar a posição da escrita ou devolver o dado na própria resposta.

## ideia.md

```md
# A cópia chega depois
- **Líder-seguidor**: toda escrita vai ao **primário**, que grava no **WAL** (Write-Ahead Log, Log de Escrita Antecipada).
- As **réplicas** recebem esse log, aplicam na mesma ordem e servem leitura.
- **Assíncrona**, o padrão do PostgreSQL: o COMMIT não espera a réplica. O atraso dela é o **replication lag**.
- Quem grava e logo lê da réplica vê o velho: quebrou o **read-your-writes**.
- Saída 1: ler do primário logo após escrever, só nos fluxos que pedem.
- Saída 2: esperar a réplica aplicar a posição da escrita no log.
- Saída 3: devolver o dado na resposta da própria escrita.
```

```notes
8 = "É a mais barata: o cliente nem relê."
```

```panel
kind = "flow"
title = "Uma escrita, uma réplica"
caption = "Leitura entre o ok e a aplicação vê o velho."
steps = [
  "cliente",
  "primário: COMMIT ok",
  "WAL",
  "réplica aplica",
]
```

## LerOQueEscreveu.java

```java
import java.util.ArrayDeque;

public class LerOQueEscreveu {
    static String primario = "Rua Velha, 5";
    static String replica = "Rua Velha, 5";
    static long posPrim = 0, posRepl = 0;
    static ArrayDeque<String> wal = new ArrayDeque<>();

    // o COMMIT confirma sem esperar a réplica
    static long gravar(String endereco) {
        primario = endereco;
        wal.add(endereco);
        return ++posPrim;
    }

    static void replicar() {
        replica = wal.remove();
        posRepl++;
    }

    // read-your-writes: a réplica só serve
    // se já aplicou a posição da minha escrita
    static String ler(long minhaPos) {
        if (posRepl >= minhaPos)
            return "réplica:  " + replica;
        return "primário: " + primario;
    }

    public static void main(String[] args) {
        long pos = gravar("Rua Nova, 10");
        System.out.println("COMMIT ok, posição " + pos);
        System.out.println("só réplica: " + replica);
        System.out.println("com RYW -> " + ler(pos));
        replicar();
        System.out.println("após lag -> " + ler(pos));
    }
}
```

```output
COMMIT ok, posição 1
só réplica: Rua Velha, 5
com RYW -> primário: Rua Nova, 10
após lag -> réplica:  Rua Nova, 10
```

```notes
24 = "No PostgreSQL, é comparar LSNs (Log Sequence Number, Número de Sequência no Log): a posição no WAL."
34 = "Até aqui, quem lê a réplica vê Rua Velha."
```

## incidente-pedido-404.log

{{quiz:c1-incident-1}}

# Réplica no Spring: o readOnly que não roteia

- Em Spring, um AbstractRoutingDataSource escolhe primário ou réplica olhando se a transação é readOnly.
- Sem o LazyConnectionDataSourceProxy, a conexão sai antes de a transação virar readOnly, e tudo vai ao primário.
- readOnly vira rota: na réplica com read-only no pool, uma escrita marcada readOnly é recusada.
- Consulta longa na réplica pode ser cancelada pelo replay do WAL: relatório pesado vai para réplica própria.

## Roteamento.java

```java
import java.util.Map;
import javax.sql.DataSource;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.jdbc.datasource.*;
import org.springframework.jdbc.datasource.lookup.*;
import org.springframework.transaction.support.*;

public class Roteamento {
    static class RoteadorLeitura
            extends AbstractRoutingDataSource {
        @Override
        protected Object determineCurrentLookupKey() {
            return TransactionSynchronizationManager
                .isCurrentTransactionReadOnly()
                ? "replica" : "primario";
        }
    }

    static String quemResponde(DataSource ds,
            boolean readOnly) {
        var tx = new TransactionTemplate(
            new DataSourceTransactionManager(ds));
        tx.setReadOnly(readOnly);
        return tx.execute(s -> new JdbcTemplate(ds)
            .queryForObject("select nome from origem",
                String.class));
    }

    public static void main(String[] a) {
        var r = new RoteadorLeitura();
        r.setTargetDataSources(Map.of(
            "primario", banco("primario"),
            "replica", banco("replica")));
        r.afterPropertiesSet();
        var lazy =
            new LazyConnectionDataSourceProxy(r);

        System.out.println("sem proxy, readOnly: "
            + quemResponde(r, true));
        System.out.println("com proxy, readOnly: "
            + quemResponde(lazy, true));
        System.out.println("com proxy, escrita:  "
            + quemResponde(lazy, false));
    }

    // um H2 em memória fazendo papel de cada banco
    static Object banco(String nome) {
        var ds = new DriverManagerDataSource("jdbc:h2:"
            + "mem:" + nome + ";DB_CLOSE_DELAY=-1");
        new JdbcTemplate(ds).execute("create table "
            + "origem as select '" + nome + "' nome");
        return ds;
    }
}
```

```output
sem proxy, readOnly: primario
com proxy, readOnly: replica
com proxy, escrita:  primario
```

```notes
12 = "Decide na hora de abrir a conexão."
36 = "Adia a conexão até o 1º comando, quando o readOnly já está marcado."
```

```panel
kind = "list"
title = "No application.yml"
items = [
  "`read-only: true` na réplica: o banco recusa escrita por engano.",
  "Pool da réplica maior que o do primário (20 contra 10): ela leva as leituras.",
  "Se o WAL traz a limpeza do VACUUM de linhas que uma consulta longa lê, a réplica espera `max_standby_streaming_delay` (30 s) e a cancela.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# Quem confirma o COMMIT

- Assíncrona: COMMIT rápido, mas o failover pode promover uma réplica sem escritas que o cliente já viu confirmadas.
- Síncrona: nada se perde, mas toda escrita paga uma ida e volta, e se a réplica síncrona parar, as escritas param.
- Com ANY 1 de duas réplicas, uma lenta não trava o COMMIT; o atraso se mede no replay_lag do pg_stat_replication.

## ideia.md

```md
# Quando o líder diz "ok"
- **Assíncrona**: confirma sem esperar ninguém. Rápida, mas o failover perde o que não foi enviado.
- **Síncrona**: espera ao menos uma réplica. Nada se perde, mas toda escrita paga uma ida e volta.
- Se a réplica síncrona parar, as escritas param junto.
- `ANY 1 (replica_a, replica_b)`: qualquer uma das duas confirma.
- Réplicas de relatório seguem assíncronas.
```

```notes
3 = "Uma réplica síncrona lenta deixa todo COMMIT lento."
```

```panel
kind = "table"
title = "Modelos"
caption = "Multi-líder: escrita local por região, mas conflitos para resolver."
header = ["Modelo", "Ganha", "Paga"]
rows = [
  ["Líder-seguidor assíncrono", "escrita rápida; réplicas escalam leitura", "leitura velha; failover perde commits"],
  ["Líder-seguidor síncrono", "failover sem perda", "latência em toda escrita"],
  ["Sem líder (quórum)", "aguenta nós fora sem failover", "consistência ajustada; veremos no extra"],
]
```

## incidente-failover.log

{{quiz:c3-incident-1}}

## replicacao.sql

```sql
-- No primário: quanto cada réplica está atrás
SELECT application_name, state, sync_state,
       write_lag, flush_lag, replay_lag
FROM pg_stat_replication;

-- Na réplica: idade da última transação aplicada
SELECT now() - pg_last_xact_replay_timestamp()
       AS atraso;

-- Síncrona: o COMMIT espera uma das listadas
ALTER SYSTEM SET synchronous_standby_names =
  'ANY 1 (replica_a, replica_b)';
```

```notes
3 = "replay_lag: o número que um alerta deve olhar."
12 = "Uma das duas basta: uma réplica lenta não trava as escritas."
```

# A rede parte: CAP e PACELC

- Na partição, cada operação escolhe: consistência, agir como uma cópia só, ou disponibilidade, todo nó de pé responde.
- Partição não é opcional: a pergunta é o que o sistema faz durante ela. Consenso recusa no lado sem maioria.
- Last-write-wins converge o valor, mas não desfaz a venda dupla.
- PACELC: sem partição, consistência ainda custa latência. O rótulo é da operação, não do produto.

## ideia.md

```md
# CAP: quando a rede parte
- **CAP** (Consistency, Availability, Partition tolerance; Consistência, Disponibilidade, Tolerância a Partição): com a rede partida, cada operação escolhe C ou A.
- **C**: o sistema age como uma cópia só. Não é o C do ACID.
- **A**: todo nó de pé responde, mesmo sem falar com os outros.
- Partição não é opcional: cabos e zonas falham. A pergunta é o que o sistema faz durante ela.
- **Consenso** (Raft) escolhe C: o lado sem maioria recusa.
- **PACELC** (if Partition, Availability or Consistency, Else Latency or Consistency; com Partição, A ou C, senão Latência ou Consistência): fora da partição, consistência custa latência.
```

```notes
3 = "Linearizabilidade: toda leitura vê a última escrita confirmada."
```

```panel
kind = "text"
title = "Duas filiais, uma unidade"
caption = "PostgreSQL com réplica assíncrona e failover automático não é CP nem AP: o rótulo é da operação."
lines = [
  "A linha entre as filiais cai, e chega um cliente em cada uma.",
  "Vender sem confirmar arrisca vender duas vezes (A). Dizer \"volte depois\" perde a venda (C).",
]
```

## RedePartida.java

```java
import java.util.*;

public class RedePartida {
    static class No {
        final String nome;
        final char lado;
        int estoque = 1;
        long versao = 0;
        List<String> pedidos = new ArrayList<>();
        No(String nome, char lado) {
            this.nome = nome;
            this.lado = lado;
        }
    }

    final No n1 = new No("n1", 'A'),
        n2 = new No("n2", 'A'), n3 = new No("n3", 'B');
    final List<No> nos = List.of(n1, n2, n3);
    boolean partida = true;
    long relogio = 0;

    List<No> alcanca(char lado) {
        return nos.stream().filter(n ->
            !partida || n.lado == lado).toList();
    }

    // CP: toda escrita passa pelo líder (n1)
    String comprarCP(String cli, char lado) {
        if (partida && n1.lado != lado)
            return cli + ": ERRO, sem o líder";
        List<No> votos = alcanca(n1.lado);
        if (votos.size() < 2)
            return cli + ": ERRO, sem maioria";
        if (n1.estoque == 0)
            return cli + ": recusado, sem estoque";
        relogio++;
        for (No n : votos) {
            n.estoque--;
            n.versao = relogio;
            n.pedidos.add(cli);
        }
        return cli + ": OK, " + votos.size()
            + " de 3 réplicas";
    }

    // AP: a réplica local aceita sozinha
    String comprarAP(String cli, char lado) {
        No local = alcanca(lado).getFirst();
        if (local.estoque == 0)
            return cli + ": recusado, sem estoque";
        int novo = local.estoque - 1;
        relogio++;
        for (No n : alcanca(lado)) {
            n.estoque = novo;
            n.versao = relogio;
            n.pedidos.add(cli);
        }
        return cli + ": OK, só " + local.nome;
    }

    // religa: last-write-wins no valor,
    // união nos pedidos
    void religarAP() {
        partida = false;
        No maisNovo = nos.stream().max(Comparator
            .comparingLong(n -> n.versao)).get();
        var todos = new LinkedHashSet<String>();
        for (No n : nos) todos.addAll(n.pedidos);
        for (No n : nos) {
            n.estoque = maisNovo.estoque;
            n.versao = maisNovo.versao;
            n.pedidos = new ArrayList<>(todos);
        }
    }

    public static void main(String[] a) {
        System.out.println("== CP, rede partida");
        var cp = new RedePartida();
        System.out.println(cp.comprarCP("Ana", 'A'));
        System.out.println(cp.comprarCP("Bruno", 'B'));

        System.out.println("== AP, rede partida");
        var ap = new RedePartida();
        System.out.println(ap.comprarAP("Ana", 'A'));
        System.out.println(ap.comprarAP("Bruno", 'B'));
        ap.religarAP();
        for (No n : ap.nos)
            System.out.println(n.nome + ": estoque="
                + n.estoque + " v" + n.versao);
        System.out.println("vendidos: "
            + ap.n1.pedidos + " para 1 unidade");
    }
}
```

```output
== CP, rede partida
Ana: OK, 2 de 3 réplicas
Bruno: ERRO, sem o líder
== AP, rede partida
Ana: OK, só n1
Bruno: OK, só n3
n1: estoque=0 v2
n2: estoque=0 v2
n3: estoque=0 v2
vendidos: [Ana, Bruno] para 1 unidade
```

```notes
32 = "Maioria: 2 de 3. Sozinho, o n3 nunca a teria."
65 = "Last-write-wins escolhe um número; não conhece a regra do estoque."
90 = "As réplicas concordam, e o estrago está feito: 2 vendas confirmadas."
```

## incidente-estoque.log

{{quiz:c4-incident-1}}

# Sharding: a chave que não se desfaz

- Réplica escala leitura; sharding divide as linhas quando o gargalo é escrita ou tamanho, e vem por último.
- A chave de shard é o campo da consulta mais frequente, para ela tocar um shard só.
- Hash % N move quase tudo quando N muda; o anel de hashing consistente move só a fatia do shard novo.

## ideia.md

```md
# Sharding: dividir as linhas
- Réplica escala leitura. Quando o gargalo é **escrita ou tamanho**, as linhas se dividem entre bancos: **sharding**.
- É o último recurso. Antes: índice, máquina maior, cache, réplicas, particionamento de tabela no mesmo banco.
- Com shards, JOIN entre shards, id único global e `@Transactional` que cruza shards deixam de ser de graça.
- A **chave de shard** é o campo da consulta mais frequente: em loja, `cliente_id`.
- **hash % N** espalha, mas mudar N move quase tudo: de 3 para 4, ~75%.
- **Hashing consistente**: o shard novo pega só a sua fatia do anel, ~1/N.
- Relatório que cruza shards sai de um banco analítico, alimentado por **CDC** (Change Data Capture, Captura de Mudanças de Dados).
```

```panel
kind = "table"
title = "Estratégias"
header = ["Estratégia", "Bom para", "Armadilha"]
rows = [
  ["Faixa", "varrer intervalos em ordem", "chave crescente põe toda escrita no último shard"],
  ["Hash", "espalhar a carga", "mudar N move quase tudo"],
  ["Hashing consistente", "adicionar shard movendo pouco", "precisa de nós virtuais para equilibrar"],
]
```

## incidente-shard-mes.log

{{quiz:c5-incident-1}}

## HashRing.java

```java
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;

public class HashRing {
    final TreeMap<Long, String> anel = new TreeMap<>();
    final int virtuais;
    HashRing(int virtuais) { this.virtuais = virtuais; }

    void adicionar(String no) {
        for (int i = 0; i < virtuais; i++)
            anel.put(hash(no + "#" + i), no);
    }

    String noDa(String chave) {
        var cauda = anel.tailMap(hash(chave));
        return cauda.isEmpty()
            ? anel.firstEntry().getValue()
            : cauda.get(cauda.firstKey());
    }

    static long hash(String s) {
        try {
            byte[] b = s.getBytes(StandardCharsets.UTF_8);
            byte[] d = MessageDigest.getInstance("MD5")
                .digest(b);
            long h = 0;
            for (int i = 0; i < 8; i++)
                h = (h << 8) | (d[i] & 0xff);
            return h;
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    public static void main(String[] args) {
        int total = 100_000;
        String[] chaves = new String[total];
        for (int i = 0; i < total; i++)
            chaves[i] = codigo(i);
        var r = new HashRing(200);
        for (String n : List.of("shard-a",
                "shard-b", "shard-c")) r.adicionar(n);
        String[] antes = new String[total];
        for (int i = 0; i < total; i++)
            antes[i] = r.noDa(chaves[i]);

        r.adicionar("shard-d");
        int movidas = 0;
        for (int i = 0; i < total; i++)
            if (!r.noDa(chaves[i]).equals(antes[i]))
                movidas++;
        System.out.printf(Locale.ROOT,
            "anel (3 -> 4): %d mudaram (%.1f%%)%n",
            movidas, 100.0 * movidas / total);

        int mod = 0;
        for (String c : chaves) {
            long h = hash(c) & Long.MAX_VALUE;
            if (h % 3 != h % 4) mod++;
        }
        System.out.printf(Locale.ROOT,
            "hash %% N (3 -> 4): %d mudaram (%.1f%%)%n",
            mod, 100.0 * mod / total);
    }

    // chaves realistas: base62 de um contador
    static final String A = "0123456789abcdefghij"
        + "klmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    static String codigo(long n) {
        var sb = new StringBuilder();
        n += 1_000_000;
        while (n > 0) {
            sb.append(A.charAt((int) (n % 62)));
            n /= 62;
        }
        return sb.reverse().toString();
    }
}
```

```output
anel (3 -> 4): 21982 mudaram (22.0%)
hash % N (3 -> 4): 74768 mudaram (74.8%)
```

```notes
11 = "Cada nó ocupa vários pontos: a carga se equilibra."
16 = "Sentido horário: o 1º ponto ≥ h, o mesmo que `ceilingEntry(h)` (teto). `floorEntry` daria o anterior."
25 = "MD5 aqui só espalha, não é segurança."
60 = "Só fica quem tem h % 3 == h % 4: ~1 em 4."
```

# Mais fundo: o que o entrevistador cava

- W + R > N faz a leitura cruzar a escrita, mas não é linearizável: leitura concorrente, relógio desalinhado e sloppy quorum quebram a conta.
- Split brain é o primário isolado que segue escrevendo; lease em consenso com TTL e fencing evitam.
- Monotonic reads: fixar o usuário numa réplica. Shards baratos de mudar: partições lógicas fixas. Ids: UUIDv7.

## quorum.md

```md
# Quórum: a conta e onde ela falha
- Sem líder, N=3, W=2, R=2: dois grupos de 2 em 3 sempre se cruzam.
- A leitura consulta ao menos uma réplica com a escrita; o cliente escolhe a versão mais nova.
- **W + R > N não é linearizável**:
- leitura concorrente com a escrita pode voltar no tempo;
- last-write-wins com relógio adiantado descarta em silêncio uma escrita mais nova;
- **sloppy quorum** grava fora dos N de sempre (hinted handoff) e desfaz a sobreposição.
```

```notes
3 = "O quórum não vota no valor certo: só garante que uma réplica com a escrita foi consultada."
```

```panel
kind = "table"
title = "Cassandra, 3 réplicas em cada um de 2 datacenters"
header = ["Nível", "Espera", "Consequência"]
rows = [
  ["LOCAL_QUORUM", "2 das 3 locais", "latência local; quem lê no outro datacenter pode não ver"],
  ["QUORUM", "4 de 6", "sobreposição entre regiões; paga a ida e volta"],
  ["EACH_QUORUM", "quórum em cada datacenter", "idem, mais estrito"],
]
```

```panel
kind = "table"
title = "PACELC com rótulos"
caption = "Banco configurável não tem rótulo fixo."
header = ["Banco", "Rótulo"]
rows = [
  ["Cassandra", "PA/EL"],
  ["Spanner", "PC/EC"],
  ["MongoDB", "depende: majority empurra a PC/EC; ler de secundários, a EL"],
]
```

## incidente-split-brain.log

{{quiz:c6-incident-1}}
