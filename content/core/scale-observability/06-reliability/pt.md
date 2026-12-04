+++
title = "Confiabilidade e incidentes"
npc = "Dona Iracema Comando"
hello = [
  "Silêncio na sala. Painel aqui só pisca quando importa.",
  "E ninguém procura culpado. Primeiro a gente segura a carga.",
]
after = "Alarme que toca à toa ensina a ignorar. O meu toca pouco e sempre vale."

[techniques.burn-rate]
name = "Alerta por taxa de queima"
desc = "Acorda alguém só se o orçamento queimar acima de 14,4x na última hora e também nos últimos 5 minutos."

[techniques.mitigate-first]
name = "Mitigar antes de entender"
desc = "No incidente, reverta o deploy ou desligue a flag primeiro; a causa raiz se investiga com o impacto contido."

[techniques.blameless-postmortem]
name = "Postmortem sem culpados"
desc = "A ação muda o sistema que deixou o erro passar, com dono e prazo, em vez de pedir cuidado a uma pessoa."
+++

# O orçamento do que pode falhar

- SLI é a medida, SLO é a meta numa janela, SLA é o contrato, sempre mais frouxo que o SLO.
- Orçamento de erro = (1 - SLO) × janela: 99,9% deixa 43 min por mês, 99,99% deixa 4.
- A política é combinada antes: sobrou, entrega; acabou, congela o que é arriscado. Dependências em série se multiplicam.

## ideia.md

```md
# O orçamento do que pode falhar
- **SLI** (Service Level Indicator, Indicador de Nível de Serviço): a medida. Ex.: fração de requisições sem 5xx e abaixo de 300 ms.
- **SLO** (Service Level Objective, Objetivo de Nível de Serviço): a meta numa janela. Ex.: 99,9% em 30 dias.
- **SLA** (Service Level Agreement, Acordo de Nível de Serviço): o contrato, com multa. Fica abaixo do SLO, para o time reagir antes da multa.
- **Orçamento de erro** = (1 - SLO) × janela. 99,9% deixa 43,2 min por mês.
- Política combinada antes: sobrou, entrega no ritmo normal. Acabou, congela o que é arriscado.
```

```notes
2 = "Meça o mais perto do usuário que der: no balanceador ou no gateway, não no pod."
3 = "O SLO se escolhe com o negócio, não com o time sozinho."
```

```panel
kind = "table"
title = "Os noves"
caption = "Cada nove a mais custa muito mais engenharia."
header = ["SLO", "Minutos fora por mês"]
rows = [
  ["99%", "432"],
  ["99,5%", "216"],
  ["99,9%", "43,2"],
  ["99,95%", "21,6"],
  ["99,99%", "4,3"],
]
```

## Orcamento.java

```java
import java.util.Locale;

public class Orcamento {
    static void p(String f, Object... a) {
        System.out.printf(f + "%n", a);
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.of("pt", "BR"));
        int minMes = 30 * 24 * 60; // 43.200
        for (double slo : new double[] {99, 99.9, 99.99})
            p("SLO %.2f%%: %.1f min/mês",
                slo, (100 - slo) / 100 * minMes);

        long req = 2000L * minMes; // 2.000 req/min
        p("orçamento a 99,9%%: %,.0f erros", req * 0.001);

        double serie = Math.pow(0.999, 3);
        p("3 dependências: %.2f%%", serie * 100);
    }
}
```

```output
SLO 99,00%: 432,0 min/mês
SLO 99,90%: 43,2 min/mês
SLO 99,99%: 4,3 min/mês
orçamento a 99,9%: 86.400 erros
3 dependências: 99,70%
```

```notes
18 = "Sem fallback, o checkout não promete mais que o produto das dependências: 0,999³."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Alerta que vale acordar alguém

- Queima é a taxa de erro dividida pelo orçamento: 14,4 gasta 2% do mês em uma hora.
- Acordo alguém só se a queima passar de 14,4 na última hora E nos últimos 5 minutos. Queima lenta vira ticket.
- Page é por sintoma que o usuário sente e tem runbook. CPU, disco e fila são causas: vão para o painel.

## ideia.md

```md
# Queima: a pressa do orçamento
- **Taxa de queima** = taxa de erro / (1 - SLO). Queima 1 gasta o mês exato. **14,4 gasta 2% do mês em 1 hora.**
- **Page** (alerta que acorda alguém) só se a queima passar de 14,4 na última hora **e** nos últimos 5 min. A janela longa evita alarme à toa, a curta faz o alerta parar quando o problema passa.
- Queima lenta (1× em 3 dias) vira ticket.
- Page é por **sintoma** que o usuário sente, e sempre tem runbook. CPU (Central Processing Unit, Unidade Central de Processamento), disco e fila são causas: painel ou ticket.
- Alerta que ninguém age em semanas é apagado.
```

```notes
2 = "No Prometheus é rate() em cada janela. Sloth e Pyrra geram as regras a partir do SLO."
```

```panel
kind = "table"
title = "As regras do livro de alertas do Google"
caption = "Só a 1ª precisa ficar na cabeça. A do meio cobre o que fica entre as duas."
header = ["Queima", "Janelas", "Ação"]
rows = [
  ["14,4×", "1 h e 5 min", "page"],
  ["6×", "6 h e 30 min", "page"],
  ["1×", "3 d e 6 h", "ticket"],
]
```

## Queima.java

```java
import java.util.Locale;

public class Queima {
    static final double ORC = 1 - 0.999; // 0,1%
    static final String F = "1h %4.1fx, 5min %4.1fx: %s%n";

    static double queima(double erro) {
        return erro / ORC;
    }

    static String decidir(double h1, double m5) {
        boolean agora = queima(h1) >= 14.4
                     && queima(m5) >= 14.4;
        return agora ? "acorda o plantão"
                     : "não acorda ninguém";
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.of("pt", "BR"));
        System.out.printf("orçamento: %.1f min/mês%n",
            ORC * 30 * 24 * 60);
        // erro na última 1 h e nos últimos 5 min
        double[][] casos = {
            {0.020, 0.030},   // queda acontecendo
            {0.020, 0.0005},  // queda já passou
            {0.004, 0.004},   // lenta: vira ticket
        };
        for (double[] c : casos)
            System.out.printf(F,
                queima(c[0]), queima(c[1]),
                decidir(c[0], c[1]));
        // fração do orçamento do mês gasta em 1 h
        System.out.printf("1 h a 14,4x gasta %.0f%%%n",
            14.4 / (30 * 24) * 100);
    }
}
```

```output
orçamento: 43,2 min/mês
1h 20,0x, 5min 30,0x: acorda o plantão
1h 20,0x, 5min  0,5x: não acorda ninguém
1h  4,0x, 5min  4,0x: não acorda ninguém
1 h a 14,4x gasta 2%
```

```notes
13 = "As duas janelas precisam concordar."
25 = "A hora ainda carrega o pico, os 5 min já voltaram: ninguém acorda à toa."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-degradacao.log

{{quiz:c2-incident-1}}

# No incidente, mitigar primeiro; depois, sem culpados

- Declaro cedo, com severidade e canal. O comandante coordena e não mexe no código.
- Mitigo antes de entender: reverter, desligar a flag, desviar tráfego. A causa raiz vem com o impacto contido.
- Postmortem sem culpados: impacto em números, linha do tempo e poucas ações que mudam o sistema, com dono e prazo.

## incidente-sem-processo.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Mitigar primeiro, entender depois
- **Declare cedo**, com SEV (severity, severidade) e canal próprio. Falso alarme custa pouco.
- Três papéis: **comandante** coordena e não mexe no código, **operador** executa, **comunicador** avisa em intervalo fixo.
- **Mitigar antes de entender**: reverter, desligar a flag, desviar o tráfego. A causa raiz vem com o impacto contido.
- A linha do tempo é registrada no canal enquanto acontece.
- **Postmortem sem culpados**: impacto, linha do tempo, fatores que contribuíram (mais de um) e ações com dono e prazo.
```

```notes
6 = "A pergunta é o que no sistema deixou o erro passar. Ação do tipo \"mais atenção\" depende de memória e falha de novo."
```

```panel
kind = "flow"
title = "O roteiro"
steps = [
  "page",
  "confirmar impacto",
  "declarar SEV e canal",
  "mudou algo?",
  "comunicar",
  "causa com calma",
  "postmortem",
]
```

```panel
kind = "table"
title = "O mesmo bug"
header = ["", "Sem processo", "Com processo"]
rows = [
  ["tempo até detectar", "23 min", "2 min"],
  ["tempo até mitigar", "71 min", "6 min"],
  ["afetados", "100%", "5%"],
]
```

## rascunho-postmortem.txt

{{quiz:c3-incident-2}}

# Mais fundo: o que o entrevistador cava

- Se reverter não resolve, procuro o que mudou fora do meu código e sigo mitigando sem a causa.
- Comunico no intervalo combinado, mesmo sem novidade.
- 99,99% é uma conta de custo: 4 min por mês exigem failover, rollback automático e dependências isoladas.

## incidente-rollback.log

{{quiz:c4-incident-1}}

## produto.md

```md
# Quando pedem mais noves
- 99,99% são 4,3 min por mês: failover automático, rollback automático e dependências isoladas.
- Prometer mais que a série de dependências pede assíncrono, cache ou **modo degradado**: aceitar o pagamento e rodar a antifraude depois, nos casos de baixo risco.
- Orçamento que estoura todo mês: o SLO ou a arquitetura está errado, não o time.
- Serviço sempre muito acima do SLO: os clientes passam a depender do que ninguém prometeu.
```

```panel
kind = "list"
title = "Para provar que o modo degradado funciona"
items = [
  "Canário de 5% guiado pela queima (Argo Rollouts, Flagger).",
  "Toxiproxy com Testcontainers, para injetar latência num teste de integração.",
]
```
