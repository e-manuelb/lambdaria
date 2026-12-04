+++
title = "Como conduzir uma entrevista de system design"
npc = "Arquiteta Laudelina Prancheta"
hello = [
  "Nesta cidade em obras, ninguém levanta parede sem conversar com o dono.",
  "Antes da planta: quantos moram, qual o orçamento, o que não pode faltar?",
]
after = "Agora quem conduz a visita é você. Todo prédio da Metrópole começa assim."

[techniques.requirement-as-number]
name = "Requisito vira número"
desc = "Cada qualidade ganha uma meta medível (p99 abaixo de 100 ms, 99,99% no ar), e é ela que decide o desenho."

[techniques.size-for-peak]
name = "Dimensionar pelo pico"
desc = "Usuários × ações ÷ 86.400 dá a média; multiplique pelo fator de pico e dimensione por ele, com folga N+1."

[techniques.justified-component]
name = "Cada peça por um número"
desc = "Primeiro o desenho simples de ponta a ponta; cache, fila ou réplica só entram para resolver um número calculado."
+++

# Quem conduz é você

- Eu anuncio a pauta e conduzo: requisitos, contas, API e dados, desenho de ponta a ponta, aprofundamento e fechamento.
- Escolho 3 ou 4 ações, confirmo com o entrevistador e digo o que fica fora do escopo.
- Cada qualidade vira um número, e cada nove a mais divide o tempo fora do ar por 10.

## ideia.md

```md
# Quem conduz é você
Abro assim: "Before I design anything, I'd like to clarify the scope and the scale."
Pauta: requisitos, contas, API e dados, desenho, 1 ou 2 partes difíceis, fechamento.
- **Escopo**: 3 ou 4 ações. O resto é fora de escopo, dito em voz alta.
- **Qualidade = número**, a meta do **SLO** (Service Level Objective, Objetivo de Nível de Serviço): p99 abaixo de 100 ms, 99,99% no ar.
- A pergunta que mais rende: "consistency or availability?" Feed 2 s atrasado pode; saldo não.
```

```notes
4 = "Fora de escopo dito em voz alta é maturidade, não preguiça."
5 = "p99: 99 de cada 100 pedidos são mais rápidos que isso."
```

```panel
kind = "flow"
title = "Os 45 minutos"
caption = "Se ele puxar um assunto, siga e volte ao roteiro."
steps = [
  "Requisitos",
  "Contas",
  "API e dados",
  "Desenho",
  "Aprofundar",
  "Fechar",
]
```

```panel
kind = "list"
title = "Perguntas dos 5 primeiros minutos"
items = [
  "Who are the users and the 3 core actions?",
  "Read:write ratio? Peak vs average?",
  "How big is one item, and how long do we keep it?",
  "Target p99 and availability?",
  "Is stale data acceptable? For how long?",
]
```

## Noves.java

```java
public class Noves {
    // minutos fora do ar para uma meta de SLO
    static double foraDoAr(double slo, int minutos) {
        return minutos * (1 - slo);
    }

    static String legivel(double min) {
        if (min >= 60) return String.format(
            java.util.Locale.ROOT, "%.1f h", min / 60);
        if (min >= 1) return String.format(
            java.util.Locale.ROOT, "%.1f min", min);
        return Math.round(min * 60) + " s";
    }

    public static void main(String[] args) {
        double[] slo = {0.99, 0.999, 0.9999, 0.99999};
        String[] nome =
            {"99%", "99.9%", "99.99%", "99.999%"};
        String[] exige = {"reinicio automatico",
            "redundancia", "varias zonas",
            "varias regioes"};
        for (int i = 0; i < slo.length; i++)
            System.out.println(nome[i] + ": "
                + legivel(foraDoAr(slo[i], 43_200))
                + "/mes, "
                + legivel(foraDoAr(slo[i], 525_600))
                + "/ano, " + exige[i]);
    }
}
```

```output
99%: 7.2 h/mes, 87.6 h/ano, reinicio automatico
99.9%: 43.2 min/mes, 8.8 h/ano, redundancia
99.99%: 4.3 min/mes, 52.6 min/ano, varias zonas
99.999%: 26 s/mes, 5.3 min/ano, varias regioes
```

```notes
4 = "O tempo fora vem da fração indisponível, 1 - slo."
```

## incidente-entrevista.txt

{{quiz:c1-incident-1}}

# Contas que viram decisão

- São cinco contas: média, pico, leitura:escrita, disco e banda. Dimensiono pelo pico, não pela média.
- Arredondo sem medo e tiro uma conclusão de cada número.
- Máquinas = pico ÷ capacidade medida, mais uma (N+1) em pelo menos duas zonas.

## ideia.md

```md
# Cinco contas, cada uma com conclusão
1. **DAU** (Daily Active Users, Usuários Ativos por Dia) × ações ÷ 86.400 = média por segundo.
2. Média × fator de pico = o **RPS** (Requests Per Second, Requisições por Segundo) que dimensiono.
3. Leitura:escrita: qual caminho manda.
4. Disco = escritas × tamanho × retenção × réplicas.
5. Banda = leituras no pico × tamanho da resposta.
Arredondo: 86.400 ≈ 100 mil erra uns 16% para cima, folga de propósito. Número sem conclusão é tempo perdido.
```

```notes
3 = "QPS (Queries Per Second, Consultas por Segundo) é sinônimo. Ninguém dimensiona pela média: o tráfego tem hora de pico, como 9 h e Black Friday."
```

## Estimativa.java

```java
import java.util.Locale;

public class Estimativa {
    static final double DIA = 86_400; // segundos

    static long porSeg(double porDia, int pico) {
        return Math.round(porDia / DIA * pico);
    }

    public static void main(String[] args) {
        double dau = 10_000_000;
        double leituras = dau * 10;   // por dia
        double escritas = dau * 0.1;  // por dia
        int pico = 3;

        System.out.println("leituras/s: "
            + porSeg(leituras, 1) + " media, "
            + porSeg(leituras, pico) + " pico");
        System.out.println("escritas/s: "
            + porSeg(escritas, 1) + " media, "
            + porSeg(escritas, pico) + " pico");
        System.out.printf(Locale.ROOT,
            "leitura:escrita = %.0f:1%n",
            leituras / escritas);

        // 500 bytes, 5 anos, 3 replicas
        double bytes = escritas * 500 * 365 * 5;
        System.out.printf(Locale.ROOT,
            "disco: %.1f TB%n", bytes * 3 / 1e12);
        System.out.println("conclusao: leitura manda;"
            + " cache na frente");
    }
}
```

```output
leituras/s: 1157 media, 3472 pico
escritas/s: 12 media, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusao: leitura manda; cache na frente
```

```notes
18 = "Dimensione por este número."
27 = "Só as escritas acumulam; leitura não ocupa disco."
```

```panel
kind = "table"
title = "Três enunciados, três conclusões"
header = ["Enunciado", "Números", "Conclusão"]
rows = [
  ["Encurtador", "3,5 mil leituras/s no pico, 2,7 TB", "problema de leitura: cache"],
  ["Feed", "92,6 mil leituras/s, 1,1 PB, 7,4 Gbit/s", "sharding e **CDN** (Content Delivery Network, Rede de Distribuição de Conteúdo)"],
  ["Chat", "46 mil escritas/s, 1:1", "o caminho de escrita é o problema"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# O desenho cresce pelo gargalo

- Começo com o mínimo de ponta a ponta e percorro com um pedido concreto.
- Cada peça entra para resolver um número: cache, fila ou réplica.
- O sistema aguenta o que a etapa mais estreita aguenta, e o banco vê as faltas do cache, não os acertos.

## ideia.md

```md
# O desenho cresce pelo gargalo
Mínimo: cliente, balanceador, API, banco. Percorro com um pedido: "a user posts a link: the request hits the load balancer, then..."
Cada peça resolve um número:
- **cache**: a leitura é 100:1.
- **fila**: o pico de escrita é 5 vezes a média.
- **réplica**: o banco não aguenta as faltas do cache.
O teto é a etapa mais estreita. Escalar quem não satura não muda o teto.
```

```notes
2 = "API sem estado × N: qualquer instância atende, então essa camada escala na horizontal."
```

```panel
kind = "flow"
title = "O desenho genérico"
caption = "A fila entra ao lado, para absorver o pico de escrita."
steps = [
  "Cliente",
  "Balanceador",
  "API × N",
  "Cache",
  "Primário",
  "Réplicas",
]
```

```panel
kind = "list"
title = "O que cabe no quadro (encurtador)"
caption = "A consulta quente vira a chave primária."
items = [
  "`POST /api/v1/links` com `Idempotency-Key`",
  "`GET /{code}` → 302",
  "`code varchar(10) primary key` e índice `(owner_id, created_at desc)`",
]
```

## Gargalo.java

```java
public class Gargalo {
    record Etapa(String nome, double teto) {}

    static Etapa menor(int api, double acerto) {
        var etapas = new Etapa[] {
            new Etapa("API", api * 2_000.0),
            new Etapa("redis",
                acerto > 0 ? 100_000 : 1e9),
            new Etapa("banco",
                10_000 / (1 - acerto))
        };
        var m = etapas[0];
        for (var e : etapas)
            if (e.teto() < m.teto()) m = e;
        return m;
    }

    static void mostrar(String cfg, int api, double a) {
        var m = menor(api, a);
        System.out.println(cfg + ": " + (long) m.teto()
            + " req/s, limita " + m.nome());
    }

    public static void main(String[] args) {
        mostrar("sem cache, 10 API", 10, 0);
        mostrar("cache 90%, 10 API", 10, 0.9);
        mostrar("cache 90%, 40 API", 40, 0.9);
        mostrar("cache 80%, 40 API", 40, 0.8);
        double pico = 3_472 * 10;
        System.out.println("pico 10x: " + (long) pico);
        for (int n : new int[] {10, 20}) {
            var m = menor(n, 0.9);
            boolean ok = m.teto() >= pico;
            System.out.println(n + " API: "
                + (ok ? "aguenta" : "quebra")
                + " (" + (long) m.teto() + ")");
        }
    }
}
```

```output
sem cache, 10 API: 10000 req/s, limita banco
cache 90%, 10 API: 20000 req/s, limita API
cache 90%, 40 API: 80000 req/s, limita API
cache 80%, 40 API: 50000 req/s, limita banco
pico 10x: 34720
10 API: quebra (20000)
20 API: aguenta (40000)
```

```notes
6 = "Vem de teste de carga ou da lei de Little (Usina): 200 threads ÷ 0,1 s."
10 = "O banco só vê as faltas."
```

## incidente-black-friday.log

{{quiz:c3-incident-1}}

# Trade-off, falha e fechamento

- Toda decisão sai com o custo, antes de ele perguntar: "I chose X because of Y. The trade-off is Z."
- Percorro o desenho caixa por caixa atrás do ponto único de falha, e dimensiono as réplicas para o cache fora do ar.
- Fecho eu mesmo: o desenho em 3 frases, o que quebra primeiro com 10x e o que faço depois.

## ideia.md

```md
# Trade-off, falha, fechamento
Digo o custo antes de ele perguntar:
"I chose X because of Y. The trade-off is Z, acceptable here because W."
Depois caço o **SPOF** (Single Point of Failure, Ponto Único de Falha) caixa por caixa.
O primário pede standby em outra zona: o síncrono custa latência em cada commit; o assíncrono pode perder as últimas escritas; o failover leva segundos sem escrita.
Fecho eu: o desenho em 3 frases, o que quebra primeiro com 10x e o que faço depois.
```

```notes
5 = "Standby síncrono só: se ele fica lento, todo commit trava."
6 = "Com 10x, a API sem estado escala; as faltas do cache passam do que o banco serve. Curto prazo: réplicas; longo: sharding pela chave."
```

```panel
kind = "table"
title = "Ganha e paga"
header = ["Peça", "Ganha", "Paga"]
rows = [
  ["cache", "latência", "dado velho"],
  ["fila", "absorve o pico", "atraso e complexidade"],
  ["réplica", "leitura", "consistência eventual"],
]
```

```panel
kind = "table"
title = "O que o entrevistador anota"
header = ["Sinal forte", "Sinal fraco"]
rows = [
  ["cada conta vira decisão", "contas longas que não mudam nada"],
  ["simples primeiro, peça com motivo", "Kafka antes de entender o problema"],
  ["duas opções comparadas, decide", "\"depende\" sem dizer do quê"],
  ["diz o que acontece quando cada peça cai", "só o caminho feliz"],
  ["banco pelo acesso e volume, com ponto de virada", "banco por costume"],
]
```

## incidente-redis.txt

{{quiz:c4-incident-1}}

# Mais fundo: quando a região cai e que consistência basta

- Várias zonas protegem de uma zona, não da região. RPO e RTO escolhem a estratégia de recuperação.
- O failover isola o primário antigo antes de promover o novo, e a volta é planejada.
- R + W > N faz a leitura cruzar a última escrita, mas não dá linearizabilidade sozinho.

## ideia.md

```md
# Zona cai, região cai
Várias zonas protegem da queda de uma zona, não da região.
Antes de desenhar, pergunto ao negócio dois números:
- **RPO** (Recovery Point Objective, Objetivo de Ponto de Recuperação): quanto dado posso perder.
- **RTO** (Recovery Time Objective, Objetivo de Tempo de Recuperação): quanto tempo posso ficar fora.
RPO zero entre regiões custa uma ida e volta em cada commit. O comum: síncrono na região, assíncrono entre regiões.
Quando a região volta, o primário antigo pode se achar primário e aceitar escritas: **split brain**.
**Fencing** isola o antigo antes da promoção: credenciais revogadas, fora do service discovery. A volta (**failback**) é manual: ele vira réplica, em horário calmo.
```

```notes
2 = "Plano de recuperação que ninguém executou está quebrado: faça game day."
6 = "O atraso de replicação entre regiões é o seu RPO ao vivo: merece painel e alerta."
```

```panel
kind = "table"
title = "As 4 estratégias (AWS)"
header = ["Estratégia", "Na outra região", "Volta em"]
rows = [
  ["backup and restore", "só backups", "horas"],
  ["pilot light", "dados replicados, servidores desligados", "dezenas de minutos"],
  ["warm standby", "cópia menor, ligada", "minutos"],
  ["active-active", "o sistema inteiro, atendendo", "quase imediata"],
]
```

## incidente-failback.log

{{quiz:c5-incident-1}}

## Quorum.java

```java
public class Quorum {
    static final int N = 3;

    // toda leitura cruza toda escrita?
    static boolean cruza(int r, int w) {
        for (int e = 0; e < 1 << N; e++)
            for (int l = 0; l < 1 << N; l++)
                if (Integer.bitCount(e) == w
                    && Integer.bitCount(l) == r
                    && (e & l) == 0) return false;
        return true;
    }

    public static void main(String[] args) {
        int[][] pares = {{2, 2}, {1, 1}, {1, 3}};
        for (var p : pares) {
            int r = p[0], w = p[1];
            System.out.println("R=" + r + " W=" + w
                + ": R+W>N " + (r + w > N)
                + ", cruza " + cruza(r, w));
        }
    }
}
```

```output
R=2 W=2: R+W>N true, cruza true
R=1 W=1: R+W>N false, cruza false
R=1 W=3: R+W>N true, cruza true
```

```notes
15 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
20 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
```

```panel
kind = "table"
title = "Que garantia basta?"
header = ["Garantia", "Promete", "Custo e uso"]
rows = [
  ["read-your-writes", "quem escreveu vê a própria escrita; os outros podem ver depois", "barata: ler do primário por um tempo após escrever"],
  ["linearizabilidade", "confirmada a escrita, ninguém lê o valor antigo", "ida ao líder ou quórum em toda operação; para o que é único ou exclusivo, como um lock"],
]
```
