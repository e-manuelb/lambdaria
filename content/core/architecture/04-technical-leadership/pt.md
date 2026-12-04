+++
title = "Liderança técnica: design docs, ADRs, code review e estimativa"
npc = "Conselheira Raimunda"
hello = [
  "O conselho das ilhas não decide no grito. Decide no papel, com as alternativas.",
  "E prazo aqui se dá como maré: entre esta e aquela, com a chance de acerto.",
]
after = "Mudou de ideia? Escreva outra ata. A velha conta por que pensamos diferente."

[techniques.range-estimate]
name = "Prazo em intervalo"
desc = "Três pontos por tarefa, soma por Monte Carlo e um percentil prometido, nunca a soma dos mais prováveis."

[techniques.spike-on-uncertainty]
name = "Spike na maior dúvida"
desc = "Ataque primeiro a tarefa com maior distância entre otimista e pessimista: o intervalo inteiro estreita."

[techniques.new-adr-supersedes]
name = "ADR novo substitui"
desc = "Decisão mudou: escreva um ADR novo e marque o antigo como substituído, sem editar nem apagar o antigo."
+++

# Decidir no papel, registrar a decisão

- Design doc quando a mudança cruza times, é cara de desfazer ou tem risco alto. O resto, no PR.
- Ele traz contexto com números, não objetivos, alternativas descartadas, riscos e rollback. Circulo um a um antes.
- ADR: contexto, decisão e consequências, inclusive as ruins. Aceito, não se edita: um novo o substitui.
- Divergência de desenho sai do PR e vira ADR. Perdi? Discordo e me comprometo, e o ADR guarda a objeção.

## ideia.md

```md
# Decidir no papel, registrar a decisão
- **Design doc** é a planta: mudar no papel custa uma borracha; depois, uma obra.
- Escrevo quando a mudança **cruza times**, é **cara de desfazer** (esquema de dados, contrato público, escolha de banco) ou tem **risco alto**.
- Mudança local e reversível se resolve no **PR** (Pull Request, Pedido de Integração).
- Seções: contexto com números, objetivos e **não objetivos**, alternativas descartadas, riscos, rollout e rollback.
- Circulo um a um com os mais afetados antes da reunião: ela não traz surpresa.
- **ADR** (Architecture Decision Record, Registro de Decisão de Arquitetura): uma página no repositório: título, status, contexto, decisão e consequências, inclusive as ruins.
- ADR aceito **não se edita**: um novo o substitui, e o antigo fica "substituído por 0012".
```

```notes
5 = "Os não objetivos impedem o escopo de crescer na revisão."
7 = "O valor aparece um ano depois, quando perguntam \"por que não usamos Kafka aqui?\"."
8 = "Perdeu? **Discordar e se comprometer**: a objeção fica escrita, e você executa a decisão por inteiro."
```

```panel
kind = "table"
title = "Design doc x ADR"
header = ["", "Design doc", "ADR"]
rows = [
  ["Tamanho", "2 a 6 páginas", "1 página"],
  ["Onde mora", "wiki do time", "`docs/adr/0007-usar-outbox.md`"],
  ["Vida", "até aprovar o desenho", "para sempre; só muda o status"],
]
```

## Adrs.java

```java
import java.util.*;

public class Adrs {
    record Adr(int num, String titulo,
        String status, List<String> alts,
        List<String> cons) {}

    // docs/adr: um arquivo por decisão
    static Map<Integer, Adr> docs = new TreeMap<>();

    static void aceitar(Adr a) {
        docs.put(a.num(), a);
    }

    // a decisão mudou: acrescenta, não edita
    static void substituir(int velho, Adr novo) {
        Adr v = docs.get(velho);
        String st = "substituído por %04d"
            .formatted(novo.num());
        docs.put(velho, new Adr(velho, v.titulo(),
            st, v.alts(), v.cons()));
        aceitar(novo);
    }

    static void checar(Adr a) {
        String id = "ADR %04d: falta "
            .formatted(a.num());
        if (a.alts().size() < 2)
            System.out.println(id + "alternativa");
        if (a.cons().stream()
                .noneMatch(c -> c.startsWith("−")))
            System.out.println(
                id + "consequência negativa");
    }

    public static void main(String[] args) {
        var opcoes = List.of("RabbitMQ", "Kafka");
        aceitar(new Adr(7, "RabbitMQ para eventos",
            "aceito", opcoes, List.of(
                "+ o time já opera",
                "− não guarda eventos já lidos")));
        substituir(7, new Adr(12,
            "Kafka para eventos", "aceito", opcoes,
            List.of("+ reprocessa eventos",
                "− mais um cluster para operar")));
        System.out.println("docs/adr");
        for (Adr a : docs.values())
            System.out.printf("%04d %-22s %s%n",
                a.num(), a.titulo(), a.status());

        checar(new Adr(13, "Cache no catálogo",
            "proposto", List.of("Redis", "Caffeine"),
            List.of("+ menos leituras no banco")));
    }
}
```

```output
docs/adr
0007 RabbitMQ para eventos  substituído por 0012
0012 Kafka para eventos     aceito
ADR 0013: falta consequência negativa
```

```notes
20 = "O 0007 fica, só muda o status: a história continua legível."
31 = "ADR só com vantagens é propaganda, não decisão."
```

## incidente-pr.txt

{{quiz:c1-incident-1}}

# Code review que melhora código e gente

- Como autor: PR pequeno, até umas 400 linhas, com o porquê e como testar, e reviso o meu diff antes de pedir revisão.
- Como revisor: respondo rápido e olho desenho e corretude primeiro, depois testes, depois legibilidade. Estilo é do formatador e do linter no CI.
- Rotulo a severidade (Bloqueante, sugestão, nit), explico o porquê e pergunto quando não sei. Três idas e voltas viram call de cinco minutos.
- Colega trava PR por estilo: converso em particular e levo o estilo para o formatador, combinado uma vez pelo time.

## ideia.md

```md
# Review que melhora código e gente
O revisor é um editor de livro: não reescreve do jeito dele e separa erro de preferência.
- **Autor**: PR pequeno (até umas 400 linhas), o porquê e como testar na descrição, e revisa o próprio diff antes.
- **Revisor**: responde rápido, porque PR parado bloqueia o autor.
- Ordem: **desenho e corretude** (concorrência, erros, limites), depois testes, depois legibilidade.
- Estilo é do formatador e do linter no **CI** (Continuous Integration, Integração Contínua).
- Rotulo a severidade (**Bloqueante**, sugestão, `nit:`), explico o porquê e pergunto quando não tenho certeza.
- Passou de três idas e voltas: vira call de cinco minutos.
```

```notes
5 = "Concorrência é o que o linter e os testes do caminho feliz não pegam."
```

```panel
kind = "table"
title = "Evite x Prefira"
header = ["Evite", "Prefira"]
rows = [
  ["\"Isso está errado.\"", "\"Bloqueante: duas requisições passam no exists e criam dois pagamentos. Um índice único resolve?\""],
  ["\"Eu faria diferente.\"", "\"nit: findOrNull poderia devolver Optional, não bloqueia.\""],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-review.txt

{{quiz:c2-incident-1}}

# Prazo é intervalo, não número

- Somar os prováveis quase nunca se cumpre: a cauda é à direita, os atrasos se somam e as folgas quase não aparecem. No exemplo, 21 dias têm 2% de chance.
- Estimo cada parte em três pontos, somo por Monte Carlo e prometo um percentil com a confiança: P50 em 27,5 dias, P85 em 31,5.
- Incerteza é a largura entre otimista e pessimista: um spike na tarefa mais larga estreita o intervalo inteiro.
- Não dou número na hora: peço um ou dois dias, decomponho, acho as incógnitas e volto com intervalo e confiança. Mudou algo, reestimo e aviso cedo.

## ideia.md

```md
# Prazo é intervalo
Estime cada tarefa em três pontos: otimista, provável, pessimista.
A cauda é à direita: atraso se acumula, adiantamento quase não vem.
Como ir ao aeroporto: você sai com folga para o dia de trânsito, não para os 40 minutos.
Some por **simulação de Monte Carlo** e prometa um percentil: "P85 em 31,5 dias".
Incerteza é a largura entre otimista e pessimista: um **spike** na mais larga estreita o intervalo inteiro.
```

```notes
5 = "Times maduros simulam com o próprio histórico de tempo por item (cycle time), em vez de pontos de história."
```

```panel
kind = "table"
title = "Provável x média, em dias"
caption = "A cauda puxa a média para a direita: a soma dos prováveis fica curta."
header = ["Tarefa", "Provável", "Média"]
rows = [
  ["integração com o adquirente", "5,0", "7,7"],
  ["webhooks e reconciliação", "4,0", "5,0"],
  ["observabilidade e alertas", "2,0", "2,3"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Estimativa.java

```java
import java.util.*;

public class Estimativa {
    record Tarefa(double oti, double prov, double pess) {
        // sorteio numa distribuição triangular
        double sortear(Random rnd) {
            double a = oti, c = prov, b = pess;
            double u = rnd.nextDouble();
            double f = (c - a) / (b - a);
            return u < f
                ? a + Math.sqrt(u * (b - a) * (c - a))
                : b - Math.sqrt((1 - u) * (b - a)
                    * (b - c));
        }
    }

    public static void main(String[] args) {
        List<Tarefa> projeto = List.of(
            new Tarefa(2, 3, 6), new Tarefa(3, 4, 8),
            new Tarefa(3, 5, 15),   // adquirente
            new Tarefa(2, 4, 9), new Tarefa(1, 2, 4),
            new Tarefa(2, 3, 7));
        double prov = 0;
        for (Tarefa t : projeto) prov += t.prov();

        int n = 100_000, cumpre = 0;
        double[] tot = new double[n];
        Random rnd = new Random(42);   // semente fixa
        for (int i = 0; i < n; i++) {
            for (Tarefa t : projeto)
                tot[i] += t.sortear(rnd);
            if (tot[i] <= prov) cumpre++;
        }
        Arrays.sort(tot);
        Locale br = Locale.of("pt", "BR");
        System.out.printf(br,
            "soma dos prováveis: %.0f dias%n", prov);
        System.out.printf(br,
            "chance de cumprir:  %.0f%%%n",
            100.0 * cumpre / n);
        for (int p : new int[] {50, 85, 95})
            System.out.printf(br, "P%d: %.1f dias%n",
                p, tot[n * p / 100]);
    }
}
```

```output
soma dos prováveis: 21 dias
chance de cumprir:  2%
P50: 27,5 dias
P85: 31,5 dias
P95: 33,8 dias
```

```notes
10 = "Sorteio numa triangular: simples e suficiente para estimativa. Não é preciso decorar a fórmula."
28 = "Semente fixa: a mesma saída a cada execução."
43 = "Percentil é uma posição no vetor ordenado: o P85 é o total que 85% das simulações não passaram."
```

```panel
kind = "bars"
title = "Spike no adquirente: 3/5/15 vira 4/5/7, mais 2 dias de spike"
caption = "Mesmo pagando 2 dias de spike, o P85 cai e o intervalo estreita."
unit = "dias"
items = [
  { label = "P85 antes", value = 31.5, color = "erro", text = "31,5" },
  { label = "P85 depois", value = 29.6, color = "ok", text = "29,6" },
  { label = "largura P10 a P95 antes", value = 10.6, color = "erro", text = "10,6" },
  { label = "largura P10 a P95 depois", value = 7.3, color = "ok", text = "7,3" },
]
```

## incidente-data.txt

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Data fixa faz o escopo variar: defino a menor versão que atende o objetivo da data, vejo se o P85 dela cabe, deixo a fase 2 por escrito e combino pontos de controle.
- Atraso no meio: aviso já, com o novo intervalo e as alavancas e o custo de cada uma. Quem escolhe é o negócio; depois, a retrospectiva procura por que a estimativa errou.
- Gente nova perto do fim raramente ajuda: aprende com o tempo de quem já está. A exceção é quem já conhece a parte travada.
- História de liderança vai no STAR: contexto com números, a minha responsabilidade, o que eu fiz e o efeito medido, não "e deu certo".

## incidente-atraso.txt

{{quiz:c4-incident-1}}

## entrevista.md

```md
# Data fixa e a história certa
- Escopo, prazo e pessoas: travou um, outro cede. Data fixa pede **escopo variável**.
- O restaurante com a hora do jantar marcada não atrasa: tira do cardápio o prato que não vai dar tempo.
- Defino a versão mínima que atende o objetivo da data e vejo se o P85 dela cabe. A fase 2 fica por escrito.
- Gente nova no fim aprende o contexto com o tempo de quem já está. Exceção: quem conhece a parte travada.
- História de liderança vai no **STAR** (Situation, Task, Action, Result: Situação, Tarefa, Ação, Resultado).
- O erro comum: gastar o tempo na situação e terminar em "e deu certo".
- Em mentoria, o Resultado é observável: o que a pessoa passou a fazer sem você.
```

```notes
6 = "A Ação vai na 1ª pessoa: os dados que reuni, as conversas um a um, o protótipo, o ADR."
```

```panel
kind = "table"
title = "Uma história em STAR"
header = ["Parte", "Exemplo"]
rows = [
  ["Situação", "eventos de pagamento se perdiam: 3 divergências de conciliação no trimestre"],
  ["Tarefa", "eu conduzia a decisão de como publicar os eventos"],
  ["Ação", "protótipo do outbox, conversa com o time de dados, ADR com as alternativas"],
  ["Resultado", "zero divergências em dois trimestres; chamaria o time de dados mais cedo"],
]
```
