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

[[further_reading]]
title = "Site Reliability Engineering"
author = "Betsy Beyer, Chris Jones, Jennifer Petoff e Niall Richard Murphy"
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

```kotlin name=orcamento.kt
import java.util.Locale
import kotlin.math.pow

val br: Locale = Locale.of("pt", "BR")

fun mostrar(formato: String, vararg valores: Any) =
    println(formato.format(br, *valores))

fun main() {
    val minMes = 30 * 24 * 60 // 43.200
    for (slo in listOf(99.0, 99.9, 99.99)) {
        val fora = (100 - slo) / 100 * minMes
        mostrar("SLO %.2f%%: %.1f min/mês", slo, fora)
    }

    val requisicoes = 2000L * minMes // 2.000 req/min
    mostrar("orçamento a 99,9%%: %,.0f erros", requisicoes * 0.001)

    val serie = 0.999.pow(3)
    mostrar("3 dependências: %.2f%%", serie * 100)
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
19 = "Sem fallback, o checkout não promete mais que o produto das dependências: 0,999³."
```

```python name=orcamento.py
MINUTOS_NO_MES = 30 * 24 * 60  # 43.200

for slo in (99, 99.9, 99.99):
    fora = (100 - slo) / 100 * MINUTOS_NO_MES
    print(f"SLO {slo:.2f}%: {fora:.1f} min/mês".replace(".", ","))

pedidos = 2_000 * MINUTOS_NO_MES  # 2.000 req/min
erros = f"{pedidos * 0.001:,.0f}".replace(",", ".")
print(f"orçamento a 99,9%: {erros} erros")

print(f"3 dependências: {0.999 ** 3:.2%}".replace(".", ","))
```

```output
SLO 99,00%: 432,0 min/mês
SLO 99,90%: 43,2 min/mês
SLO 99,99%: 4,3 min/mês
orçamento a 99,9%: 86.400 erros
3 dependências: 99,70%
```

```notes
11 = "Sem fallback, o checkout não promete mais que o produto das dependências: 0,999³."
```

```go name=orcamento.go
package main

import (
	"fmt"
	"math"
	"strings"
)

const minutosNoMes = 30 * 24 * 60 // mês de 30 dias: 43.200 min

func exibir(s string) { fmt.Println(strings.ReplaceAll(s, ".", ",")) }

func main() {
	for _, slo := range []float64{99, 99.9, 99.99} {
		fora := (100 - slo) / 100 * minutosNoMes
		exibir(fmt.Sprintf("SLO %.2f%%: %.1f min/mês", slo, fora))
	}

	pedidos := 2_000 * minutosNoMes // 2.000 req/min
	erros := int(math.Round(float64(pedidos) * 0.001))
	fmt.Println("orçamento a 99,9%:", erros, "erros")

	serie := math.Pow(0.999, 3)
	exibir(fmt.Sprintf("3 dependências: %.2f%%", serie*100))
}
```

```output
SLO 99,00%: 432,0 min/mês
SLO 99,90%: 43,2 min/mês
SLO 99,99%: 4,3 min/mês
orçamento a 99,9%: 86400 erros
3 dependências: 99,70%
```

```notes
23 = "Sem fallback, o checkout não promete mais que o produto das dependências: 0,999³."
```

```typescript name=orcamento.ts
const MINUTOS_POR_MES = 30 * 24 * 60; // 43.200

const fixo = (n: number, casas: number) => n.toFixed(casas).replace(".", ",");

for (const slo of [99, 99.9, 99.99]) {
  const fora = ((100 - slo) / 100) * MINUTOS_POR_MES;
  console.log(`SLO ${fixo(slo, 2)}%: ${fixo(fora, 1)} min/mês`);
}

const pedidos = 2_000 * MINUTOS_POR_MES; // 2.000 req/min
const erros = Math.round(pedidos * 0.001).toLocaleString("pt-BR");
console.log(`orçamento a 99,9%: ${erros} erros`);

const serie = 0.999 ** 3;
console.log(`3 dependências: ${fixo(serie * 100, 2)}%`);
```

```output
SLO 99,00%: 432,0 min/mês
SLO 99,90%: 43,2 min/mês
SLO 99,99%: 4,3 min/mês
orçamento a 99,9%: 86.400 erros
3 dependências: 99,70%
```

```notes
14 = "Sem fallback, o checkout não promete mais que o produto das dependências: 0,999³."
```

```php name=orcamento.php
<?php

declare(strict_types=1);

$minMes = 30 * 24 * 60; // 43.200
foreach ([99.0, 99.9, 99.99] as $slo) {
    printf("SLO %s%%: %s min/mês\n",
        number_format($slo, 2, ',', '.'),
        number_format((100 - $slo) / 100 * $minMes, 1, ',', '.'));
}

$req = 2000 * $minMes; // 2.000 req/min
echo 'orçamento a 99,9%: ',
    number_format($req * 0.001, 0, ',', '.'), " erros\n";

$serie = 0.999 ** 3;
echo '3 dependências: ',
    number_format($serie * 100, 2, ',', '.'), "%\n";
```

```output
SLO 99,00%: 432,0 min/mês
SLO 99,90%: 43,2 min/mês
SLO 99,99%: 4,3 min/mês
orçamento a 99,9%: 86.400 erros
3 dependências: 99,70%
```

```notes
16 = "Sem fallback, o checkout não promete mais que o produto das dependências: 0,999³."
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
title = "As regras de alerta por taxa de queima"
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

```kotlin name=queima.kt
import java.util.Locale

val br: Locale = Locale.of("pt", "BR")
const val ORCAMENTO = 1 - 0.999 // 0,1%

fun queima(erro: Double) = erro / ORCAMENTO

fun decidir(umaHora: Double, cincoMin: Double): String {
    val agora = queima(umaHora) >= 14.4 && queima(cincoMin) >= 14.4
    return if (agora) "acorda o plantão" else "não acorda ninguém"
}

fun main() {
    val minMes = 30 * 24 * 60
    println("orçamento: %.1f min/mês".format(br, ORCAMENTO * minMes))
    // erro na última 1 h e nos últimos 5 min
    val casos = listOf(
        0.020 to 0.030,  // queda acontecendo
        0.020 to 0.0005, // queda já passou
        0.004 to 0.004,  // lenta: vira ticket
    )
    for ((h1, m5) in casos) {
        val linha = "1h %4.1fx, 5min %4.1fx: %s"
        println(linha.format(br, queima(h1), queima(m5), decidir(h1, m5)))
    }
    // fração do orçamento do mês gasta em 1 h
    println("1 h a 14,4x gasta %.0f%%".format(14.4 / (30 * 24) * 100))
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
9 = "As duas janelas precisam concordar."
19 = "A hora ainda carrega o pico, os 5 min já voltaram: ninguém acorda à toa."
```

```python name=queima.py
ORCAMENTO = 1 - 0.999  # 0,1%


def queima(erro: float) -> float:
    return erro / ORCAMENTO


def decidir(hora: float, cinco_min: float) -> str:
    agora = queima(hora) >= 14.4 and queima(cinco_min) >= 14.4
    return "acorda o plantão" if agora else "não acorda ninguém"


minutos = f"{ORCAMENTO * 30 * 24 * 60:.1f}".replace(".", ",")
print(f"orçamento: {minutos} min/mês")
# erro na última 1 h e nos últimos 5 min
casos = [
    (0.020, 0.030),   # queda acontecendo
    (0.020, 0.0005),  # queda já passou
    (0.004, 0.004),   # lenta: vira ticket
]
for h1, m5 in casos:
    taxas = f"1h {queima(h1):4.1f}x, 5min {queima(m5):4.1f}x"
    print(f"{taxas.replace('.', ',')}: {decidir(h1, m5)}")
# fração do orçamento do mês gasta em 1 h
print(f"1 h a 14,4x gasta {14.4 / (30 * 24):.0%}")
```

```output
orçamento: 43,2 min/mês
1h 20,0x, 5min 30,0x: acorda o plantão
1h 20,0x, 5min  0,5x: não acorda ninguém
1h  4,0x, 5min  4,0x: não acorda ninguém
1 h a 14,4x gasta 2%
```

```notes
9 = "As duas janelas precisam concordar."
18 = "A hora ainda carrega o pico, os 5 min já voltaram: ninguém acorda à toa."
```

```go name=queima.go
package main

import (
	"fmt"
	"strings"
)

const orcamento = 1 - 0.999 // 0,1%

func queima(erro float64) float64 { return erro / orcamento }

// exibir mostra uma linha, com vírgula decimal
func exibir(s string) { fmt.Println(strings.ReplaceAll(s, ".", ",")) }

func decidir(hora, cincoMin float64) string {
	agora := queima(hora) >= 14.4 &&
		queima(cincoMin) >= 14.4
	if agora {
		return "acorda o plantão"
	}
	return "não acorda ninguém"
}

func main() {
	exibir(fmt.Sprintf("orçamento: %.1f min/mês", orcamento*30*24*60))
	// erro na última 1 h e nos últimos 5 min
	casos := [][2]float64{
		{0.020, 0.030},  // queda acontecendo
		{0.020, 0.0005}, // queda já passou
		{0.004, 0.004},  // lenta: vira ticket
	}
	for _, c := range casos {
		exibir(fmt.Sprintf("1h %4.1fx, 5min %4.1fx: %s",
			queima(c[0]), queima(c[1]), decidir(c[0], c[1])))
	}
	// fração do orçamento do mês gasta em 1 h
	exibir(fmt.Sprintf("1 h a 14,4x gasta %.0f%%", 14.4/(30*24)*100))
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
17 = "As duas janelas precisam concordar."
29 = "A hora ainda carrega o pico, os 5 min já voltaram: ninguém acorda à toa."
```

```typescript name=queima.ts
const ORC = 1 - 0.999; // 0,1%

const queima = (taxaDeErro: number) => taxaDeErro / ORC;
const vezes = (n: number) => n.toFixed(1).replace(".", ",").padStart(4);

function decidir(hora: number, cincoMin: number): string {
  const agora = queima(hora) >= 14.4 && queima(cincoMin) >= 14.4;
  return agora ? "acorda o plantão" : "não acorda ninguém";
}

console.log(`orçamento: ${vezes(ORC * 30 * 24 * 60)} min/mês`);
// erro na última 1 h e nos últimos 5 min
const casos = [
  [0.02, 0.03], // queda acontecendo
  [0.02, 0.0005], // queda já passou
  [0.004, 0.004], // lenta: vira ticket
];
for (const [h1, m5] of casos) {
  const taxas = `1h ${vezes(queima(h1))}x, 5min ${vezes(queima(m5))}x`;
  console.log(`${taxas}: ${decidir(h1, m5)}`);
}
// fração do orçamento do mês gasta em 1 h
console.log(`1 h a 14,4x gasta ${((14.4 / (30 * 24)) * 100).toFixed(0)}%`);
```

```output
orçamento: 43,2 min/mês
1h 20,0x, 5min 30,0x: acorda o plantão
1h 20,0x, 5min  0,5x: não acorda ninguém
1h  4,0x, 5min  4,0x: não acorda ninguém
1 h a 14,4x gasta 2%
```

```notes
7 = "As duas janelas precisam concordar."
15 = "A hora ainda carrega o pico, os 5 min já voltaram: ninguém acorda à toa."
```

```php name=queima.php
<?php

declare(strict_types=1);

const ORC = 1 - 0.999; // 0,1%

function queima(float $erro): float
{
    return $erro / ORC;
}

function decidir(float $h1, float $m5): string
{
    $agora = queima($h1) >= 14.4
        && queima($m5) >= 14.4;
    return $agora ? 'acorda o plantão' : 'não acorda ninguém';
}

function vezes(float $x): string
{
    return str_pad(number_format($x, 1, ',', '.'), 4, ' ', STR_PAD_LEFT);
}

echo 'orçamento: ',
    number_format(ORC * 30 * 24 * 60, 1, ',', '.'), " min/mês\n";
// erro na última 1 h e nos últimos 5 min
$casos = [
    [0.020, 0.030],  // queda acontecendo
    [0.020, 0.0005], // queda já passou
    [0.004, 0.004],  // lenta: vira ticket
];
foreach ($casos as [$h1, $m5]) {
    echo '1h ', vezes(queima($h1)), 'x, 5min ',
        vezes(queima($m5)), 'x: ', decidir($h1, $m5), PHP_EOL;
}
// fração do orçamento do mês gasta em 1 h
printf("1 h a 14,4x gasta %.0f%%\n", 14.4 / (30 * 24) * 100);
```

```output
orçamento: 43,2 min/mês
1h 20,0x, 5min 30,0x: acorda o plantão
1h 20,0x, 5min  0,5x: não acorda ninguém
1h  4,0x, 5min  4,0x: não acorda ninguém
1 h a 14,4x gasta 2%
```

```notes
14 = "As duas janelas precisam concordar."
29 = "A hora ainda carrega o pico, os 5 min já voltaram: ninguém acorda à toa."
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

# Quebre de propósito, um pedaço por vez

- Um experimento de caos testa uma hipótese: com esta falha, um número que o usuário sente fica onde está.
- Injeto o que a produção faz de verdade: uma instância morre, a rede fica lenta, uma dependência devolve erro.
- Começo pequeno e combino antes quando parar e como desfazer.

## ideia.md

```md
# Experimento, não surpresa
- **Estado estável**: como é o normal, num número que o usuário sente (logins com sucesso, pedidos por minuto).
- **Hipótese**: "com esta falha, esse número fica dentro desta faixa".
- **Falha**: algo que a produção faz mesmo: instância morta, rede lenta, erros de uma dependência, disco cheio.
- **Raio de impacto**: quem pode se machucar. Homologação, depois uma fatia pequena da produção; só alargue se passar.
- **Regra de parada** e como retirar a falha, combinadas antes de começar, com alguém olhando.
- Fraqueza que você já conhece é ticket, não experimento: corrija antes.
- Automatize o que passou.
```

```panel
kind = "flow"
title = "Um experimento"
steps = [
  "estado estável",
  "hipótese",
  "fatia pequena",
  "injete a falha",
  "observe, pare se preciso",
  "corrija, depois alargue",
]
```

## Experimento.java

```java
public class Experimento {
    static final int LIMITE_MS = 200;
    static final int ESTOQUE_MS = 40 + 300; // 300 injetados

    // um checkout com o serviço de estoque lento
    static boolean checkout(boolean plano) {
        if (ESTOQUE_MS <= LIMITE_MS) return true;
        return plano; // o estoque em cache responde no lugar
    }

    static void rodar(boolean plano) {
        System.out.println("planoB=" + plano);
        for (int porcento : new int[] {1, 5, 25}) {
            int usuarios = 1000 * porcento / 100;
            int ok = 0;
            for (int u = 0; u < usuarios; u++)
                if (checkout(plano)) ok++;
            int taxa = 100 * ok / usuarios;
            System.out.printf("  %d usuários: %d%% ok%n",
                usuarios, taxa);
            if (taxa < 99) {
                System.out.println("  pare: tire o atraso");
                return;
            }
        }
        System.out.println("  hipótese se manteve");
    }

    public static void main(String[] args) {
        rodar(false);
        rodar(true);
    }
}
```

```output
planoB=false
  10 usuários: 0% ok
  pare: tire o atraso
planoB=true
  10 usuários: 100% ok
  50 usuários: 100% ok
  250 usuários: 100% ok
  hipótese se manteve
```

```notes
14 = "1%, depois 5%, depois 25% de 1.000 usuários: cada passo só roda depois que o anterior passou."
21 = "A regra de parada foi escrita antes: abaixo de 99% de checkouts, tire o atraso."
```

```kotlin name=experimento.kt
const val LIMITE_MS = 200
const val ESTOQUE_MS = 40 + 300 // 300 injetados

// um checkout com o serviço de estoque lento
fun checkout(planoB: Boolean): Boolean =
    ESTOQUE_MS <= LIMITE_MS || planoB // o estoque em cache responde

fun rodar(planoB: Boolean) {
    println("planoB=$planoB")
    for (porcento in listOf(1, 5, 25)) {
        val usuarios = 1000 * porcento / 100
        val ok = (1..usuarios).count { checkout(planoB) }
        val taxa = 100 * ok / usuarios
        println("  $usuarios usuários: $taxa% ok")
        if (taxa < 99) {
            println("  pare: tire o atraso")
            return
        }
    }
    println("  hipótese se manteve")
}

fun main() {
    rodar(false)
    rodar(true)
}
```

```output
planoB=false
  10 usuários: 0% ok
  pare: tire o atraso
planoB=true
  10 usuários: 100% ok
  50 usuários: 100% ok
  250 usuários: 100% ok
  hipótese se manteve
```

```notes
10 = "1%, depois 5%, depois 25% de 1.000 usuários: cada passo só roda depois que o anterior passou."
15 = "A regra de parada foi escrita antes: abaixo de 99% de checkouts, tire o atraso."
```

```python name=experimento.py
import asyncio

LIMITE_S = 0.2
ESTOQUE_S = 0.04 + 0.3  # 300 ms injetados


async def checkout(plano_b: bool) -> bool:
    try:  # um checkout com o serviço de estoque lento
        async with asyncio.timeout(LIMITE_S):
            await asyncio.sleep(ESTOQUE_S)
        return True
    except TimeoutError:
        return plano_b  # o estoque em cache responde no lugar


async def experimento(plano_b: bool) -> None:
    print(f"plano_b={plano_b}")
    for porcento in (1, 5, 25):
        usuarios = 1000 * porcento // 100
        chamadas = (checkout(plano_b) for _ in range(usuarios))
        ok = sum(await asyncio.gather(*chamadas))
        taxa = 100 * ok // usuarios
        print(f"  {usuarios} usuários: {taxa}% ok")
        if taxa < 99:
            print("  pare: tire o atraso")
            return
    print("  hipótese se manteve")


asyncio.run(experimento(plano_b=False))
asyncio.run(experimento(plano_b=True))
```

```output
plano_b=False
  10 usuários: 0% ok
  pare: tire o atraso
plano_b=True
  10 usuários: 100% ok
  50 usuários: 100% ok
  250 usuários: 100% ok
  hipótese se manteve
```

```notes
9 = "Aos 200 ms o asyncio.timeout cancela a espera e levanta TimeoutError."
18 = "1%, depois 5%, depois 25% de 1.000 usuários: cada passo só roda depois que o anterior passou."
24 = "A regra de parada foi escrita antes: abaixo de 99% de checkouts, tire o atraso."
```

```go name=experimento.go
package main

import (
	"context"
	"fmt"
	"time"
)

const (
	prazo        = 200 * time.Millisecond
	tempoEstoque = (40 + 300) * time.Millisecond // 300 injetados
)

// simulado: diz na hora se a resposta cabe no prazo
func estoque(ctx context.Context) error {
	limite, _ := ctx.Deadline()
	if time.Until(limite) < tempoEstoque {
		return context.DeadlineExceeded
	}
	return nil
}

// um checkout enquanto o estoque está lento
func comprar(planoB bool) bool {
	ctx, cancelar := context.WithTimeout(context.Background(), prazo)
	defer cancelar()
	if err := estoque(ctx); err != nil {
		return planoB // o estoque em cache responde no lugar
	}
	return true
}

func rodar(planoB bool) {
	fmt.Printf("planoB=%t\n", planoB)
	for _, percentual := range []int{1, 5, 25} {
		usuarios := 1000 * percentual / 100
		ok := 0
		for range usuarios {
			if comprar(planoB) {
				ok++
			}
		}
		taxa := 100 * ok / usuarios
		fmt.Printf("  %d usuários: %d%% ok\n", usuarios, taxa)
		if taxa < 99 {
			fmt.Println("  pare: tire o atraso")
			return
		}
	}
	fmt.Println("  hipótese se manteve")
}

func main() {
	rodar(false)
	rodar(true)
}
```

```output
planoB=false
  10 usuários: 0% ok
  pare: tire o atraso
planoB=true
  10 usuários: 100% ok
  50 usuários: 100% ok
  250 usuários: 100% ok
  hipótese se manteve
```

```notes
17 = "Simulado: o estoque diz na hora se cabe no prazo."
36 = "1%, depois 5%, depois 25% de 1.000 usuários: cada passo só roda depois que o anterior passou."
45 = "A regra de parada foi escrita antes: abaixo de 99% de checkouts, tire o atraso."
```

```typescript name=experimento.ts
import { setTimeout as sleep } from "node:timers/promises";

const LIMITE_MS = 200;
const ESTOQUE_MS = 40 + 300; // 300 injetados

// um checkout com o serviço de estoque lento
async function checkout(plano: boolean): Promise<boolean> {
  const sinal = AbortSignal.timeout(LIMITE_MS);
  try {
    await sleep(ESTOQUE_MS, undefined, { signal: sinal });
    return true;
  } catch {
    return plano; // o estoque em cache responde no lugar
  }
}

async function experimento(plano: boolean): Promise<void> {
  console.log(`planoB=${plano}`);
  for (const porcento of [1, 5, 25]) {
    const usuarios = (1000 * porcento) / 100;
    const chamadas = Array.from({ length: usuarios }, () => checkout(plano));
    const ok = (await Promise.all(chamadas)).filter(Boolean).length;
    const taxa = Math.floor((100 * ok) / usuarios);
    console.log(`  ${usuarios} usuários: ${taxa}% ok`);
    if (taxa < 99) {
      console.log("  pare: tire o atraso");
      return;
    }
  }
  console.log("  hipótese se manteve");
}

await experimento(false);
await experimento(true);
```

```output
planoB=false
  10 usuários: 0% ok
  pare: tire o atraso
planoB=true
  10 usuários: 100% ok
  50 usuários: 100% ok
  250 usuários: 100% ok
  hipótese se manteve
```

```notes
8 = "Depois de 200 ms o sinal aborta a espera, e a chamada aguardada é rejeitada."
19 = "1%, depois 5%, depois 25% de 1.000 usuários: cada passo só roda depois que o anterior passou."
25 = "A regra de parada foi escrita antes: abaixo de 99% de checkouts, tire o atraso."
```

```php name=experimento.php
<?php

declare(strict_types=1);

const LIMITE_MS = 200;
const ESTOQUE_MS = 40 + 300; // 300 injetados

// um checkout com o serviço de estoque lento
function checkout(bool $planoB, int $estoqueMs): bool
{
    if ($estoqueMs <= LIMITE_MS) {
        return true;
    }
    return $planoB; // o estoque em cache responde no lugar
}

function rodar(bool $planoB): void
{
    echo 'planoB=', $planoB ? 'true' : 'false', PHP_EOL;
    foreach ([1, 5, 25] as $porcento) {
        $usuarios = intdiv(1000 * $porcento, 100);
        $ok = 0;
        for ($u = 0; $u < $usuarios; $u++) {
            if (checkout($planoB, ESTOQUE_MS)) {
                $ok++;
            }
        }
        $taxa = intdiv(100 * $ok, $usuarios);
        printf("  %d usuários: %d%% ok\n", $usuarios, $taxa);
        if ($taxa < 99) {
            echo "  pare: tire o atraso\n";
            return;
        }
    }
    echo "  hipótese se manteve\n";
}

rodar(false);
rodar(true);
```

```output
planoB=false
  10 usuários: 0% ok
  pare: tire o atraso
planoB=true
  10 usuários: 100% ok
  50 usuários: 100% ok
  250 usuários: 100% ok
  hipótese se manteve
```

```notes
20 = "1%, depois 5%, depois 25% de 1.000 usuários: cada passo só roda depois que o anterior passou."
30 = "A regra de parada foi escrita antes: abaixo de 99% de checkouts, tire o atraso."
```

## incidente-experimento.log

{{quiz:c4-incident-2}}

# Saiba quando vai acabar

- Capacidade é o que uma instância atende ainda cumprindo o SLO, medida num teste de carga, não no chute.
- A demanda tem duas partes: a tendência e os eventos que alguém já marcou.
- Comparo quando a demanda passa da capacidade com o tempo de conseguir mais, e ajo antes.

## ideia.md

```md
# Planeje antes do teto
- **Demanda**: crescimento orgânico (a tendência) mais eventos marcados (lançamento, campanha, um cliente novo grande). Pergunte ao negócio: o gráfico não sabe.
- Traduza unidades do negócio em carga: pedidos por minuto em requisições e consultas, e meça de novo depois de releases grandes.
- **Capacidade útil**: a maior taxa que uma instância sustenta ainda cumprindo o SLO, achada num teste de carga com a mistura da produção.
- **Folga**: a sobra guardada para uma falha e para uma previsão que errou.
- **Prazo de entrega**: cota, compra ou divisão de dados levam dias ou meses. Autoscaling só ajuda dentro do que já existe.
- Teste o caminho inteiro: mais cópias de uma camada não ajudam quando outra está cheia.
```

```panel
kind = "table"
title = "O que o plano responde"
header = ["Pergunta", "Fonte"]
rows = [
  ["Quanto vai chegar?", "tendência + calendário do negócio"],
  ["Quanto uma atende?", "teste de carga contra o SLO"],
  ["Quando agir?", "data em que acaba - prazo de entrega"],
]
```

## Capacidade.java

```java
import java.util.List;

public class Capacidade {
    // um degrau do teste de carga de uma só instância
    record Degrau(int rps, int p99Ms) {}

    static int util(List<Degrau> teste, int sloMs) {
        return teste.stream()
            .filter(d -> d.p99Ms() <= sloMs)
            .mapToInt(Degrau::rps).max().orElse(0);
    }

    public static void main(String[] args) {
        List<Degrau> app = List.of(
            new Degrau(100, 80), new Degrau(200, 95),
            new Degrau(300, 140), new Degrau(400, 900));
        int porApp = util(app, 300);
        int banco = 1400; // req/s que aguenta, mesmo teste
        System.out.println("útil por app: " + porApp);
        for (int n : new int[] {4, 6, 12}) {
            int apps = n * porApp;
            System.out.printf("%2d apps: sistema %d (%s)%n",
                n, Math.min(apps, banco),
                apps < banco ? "apps" : "banco");
        }
    }
}
```

```output
útil por app: 300
 4 apps: sistema 1200 (apps)
 6 apps: sistema 1400 (banco)
12 apps: sistema 1400 (banco)
```

```notes
9 = "O degrau de 400 req/s ainda responde, mas em 900 ms: passou do SLO, não é capacidade útil."
18 = "O banco foi medido no mesmo teste. Acima de 1.400, mais cópias da aplicação não mudam nada."
```

```kotlin name=capacidade.kt
// um degrau do teste de carga de uma só instância
data class Degrau(val rps: Int, val p99Ms: Int)

fun capacidadeUtil(teste: List<Degrau>, sloMs: Int): Int =
    teste.filter { it.p99Ms <= sloMs }.maxOfOrNull { it.rps } ?: 0

fun main() {
    val app = listOf(
        Degrau(100, 80), Degrau(200, 95),
        Degrau(300, 140), Degrau(400, 900),
    )
    val porApp = capacidadeUtil(app, sloMs = 300)
    val banco = 1400 // req/s que aguenta, mesmo teste
    println("útil por app: $porApp")
    for (n in listOf(4, 6, 12)) {
        val apps = n * porApp
        val gargalo = if (apps < banco) "apps" else "banco"
        println("%2d apps: sistema %d (%s)"
            .format(n, minOf(apps, banco), gargalo))
    }
}
```

```output
útil por app: 300
 4 apps: sistema 1200 (apps)
 6 apps: sistema 1400 (banco)
12 apps: sistema 1400 (banco)
```

```notes
10 = "O degrau de 400 req/s ainda responde, mas em 900 ms: passou do SLO, não é capacidade útil."
13 = "O banco foi medido no mesmo teste. Acima de 1.400, mais cópias da aplicação não mudam nada."
```

```python name=capacidade.py
from typing import NamedTuple


class Degrau(NamedTuple):  # um degrau de carga de uma só instância
    rps: int
    p99_ms: int


def util(teste: list[Degrau], slo_ms: int) -> int:
    dentro = (d.rps for d in teste if d.p99_ms <= slo_ms)
    return max(dentro, default=0)


app = [Degrau(100, 80), Degrau(200, 95),
       Degrau(300, 140), Degrau(400, 900)]
por_app = util(app, slo_ms=300)
banco = 1400  # req/s que aguenta, mesmo teste
print(f"útil por app: {por_app}")
for n in (4, 6, 12):
    apps = n * por_app
    limite = "apps" if apps < banco else "banco"
    print(f"{n:2} apps: sistema {min(apps, banco)} ({limite})")
```

```output
útil por app: 300
 4 apps: sistema 1200 (apps)
 6 apps: sistema 1400 (banco)
12 apps: sistema 1400 (banco)
```

```notes
10 = "O degrau de 400 req/s ainda responde, mas em 900 ms: passou do SLO, não é capacidade útil."
17 = "O banco foi medido no mesmo teste. Acima de 1.400, mais cópias da aplicação não mudam nada."
```

```go name=capacidade.go
package main

import "fmt"

// um degrau do teste de carga, com uma instância só
type Degrau struct{ rps, p99Ms int }

func util(teste []Degrau, sloMs int) int {
	melhor := 0
	for _, d := range teste {
		if d.p99Ms <= sloMs {
			melhor = max(melhor, d.rps)
		}
	}
	return melhor
}

func main() {
	app := []Degrau{{100, 80}, {200, 95}, {300, 140}, {400, 900}}
	porApp := util(app, 300)
	banco := 1400 // req/s que ele sustenta, mesmo teste
	fmt.Println("útil por app:", porApp)
	for _, n := range []int{4, 6, 12} {
		apps := n * porApp
		limite := "banco"
		if apps < banco {
			limite = "apps"
		}
		fmt.Printf("%2d apps: sistema %d (%s)\n",
			n, min(apps, banco), limite)
	}
}
```

```output
útil por app: 300
 4 apps: sistema 1200 (apps)
 6 apps: sistema 1400 (banco)
12 apps: sistema 1400 (banco)
```

```notes
11 = "O degrau de 400 req/s ainda responde, mas em 900 ms: passou do SLO, não é capacidade útil."
21 = "O banco foi medido no mesmo teste. Acima de 1.400, mais cópias da aplicação não mudam nada."
```

```typescript name=capacidade.ts
// um degrau do teste de carga de uma só instância
type Degrau = { rps: number; p99Ms: number };

function util(teste: Degrau[], sloMs: number): number {
  const dentro = teste.filter((d) => d.p99Ms <= sloMs);
  return Math.max(0, ...dentro.map((d) => d.rps));
}

const app: Degrau[] = [
  { rps: 100, p99Ms: 80 },
  { rps: 200, p99Ms: 95 },
  { rps: 300, p99Ms: 140 },
  { rps: 400, p99Ms: 900 },
];
const porApp = util(app, 300);
const banco = 1400; // req/s que aguenta, mesmo teste
console.log(`útil por app: ${porApp}`);
for (const n of [4, 6, 12]) {
  const apps = n * porApp;
  const limite = apps < banco ? "apps" : "banco";
  const sistema = Math.min(apps, banco);
  console.log(`${String(n).padStart(2)} apps: sistema ${sistema} (${limite})`);
}
```

```output
útil por app: 300
 4 apps: sistema 1200 (apps)
 6 apps: sistema 1400 (banco)
12 apps: sistema 1400 (banco)
```

```notes
5 = "O degrau de 400 req/s ainda responde, mas em 900 ms: passou do SLO, não é capacidade útil."
16 = "O banco foi medido no mesmo teste. Acima de 1.400, mais cópias da aplicação não mudam nada."
```

```php name=capacidade.php
<?php

declare(strict_types=1);

// um degrau do teste de carga de uma só instância
final readonly class Degrau
{
    public function __construct(
        public int $rps,
        public int $p99Ms,
    ) {}
}

/** @param list<Degrau> $test */
function util(array $test, int $sloMs): int
{
    $aptos = array_filter($test, fn (Degrau $s) => $s->p99Ms <= $sloMs);
    return max([0, ...array_map(fn (Degrau $s) => $s->rps, $aptos)]);
}

$app = [
    new Degrau(100, 80), new Degrau(200, 95),
    new Degrau(300, 140), new Degrau(400, 900),
];
$porApp = util($app, 300);
$banco = 1400; // req/s que aguenta, mesmo teste
echo 'útil por app: ', $porApp, PHP_EOL;
foreach ([4, 6, 12] as $n) {
    $apps = $n * $porApp;
    printf("%2d apps: sistema %d (%s)\n",
        $n, min($apps, $banco),
        $apps < $banco ? 'apps' : 'banco');
}
```

```output
útil por app: 300
 4 apps: sistema 1200 (apps)
 6 apps: sistema 1400 (banco)
12 apps: sistema 1400 (banco)
```

```notes
17 = "O degrau de 400 req/s ainda responde, mas em 900 ms: passou do SLO, não é capacidade útil."
26 = "O banco foi medido no mesmo teste. Acima de 1.400, mais cópias da aplicação não mudam nada."
```

## armadilha-previsao.java

{{quiz:c5-trap-1}}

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
