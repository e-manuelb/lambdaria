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

```python name=noves.py
# minutos fora do ar para uma meta de SLO
def fora_do_ar(slo: float, minutos: int) -> float:
    return minutos * (1 - slo)


def legivel(minutos: float) -> str:
    if minutos >= 60:
        return f"{minutos / 60:.1f} h"
    if minutos >= 1:
        return f"{minutos:.1f} min"
    return f"{round(minutos * 60)} s"


metas = [
    ("99%", 0.99, "reinício automático"),
    ("99.9%", 0.999, "redundância"),
    ("99.99%", 0.9999, "várias zonas"),
    ("99.999%", 0.99999, "várias regiões"),
]
for nome, slo, exige in metas:
    mes = legivel(fora_do_ar(slo, 43_200))
    ano = legivel(fora_do_ar(slo, 525_600))
    print(f"{nome}: {mes}/mês, {ano}/ano, {exige}")
```

```output
99%: 7.2 h/mês, 87.6 h/ano, reinício automático
99.9%: 43.2 min/mês, 8.8 h/ano, redundância
99.99%: 4.3 min/mês, 52.6 min/ano, várias zonas
99.999%: 26 s/mês, 5.3 min/ano, várias regiões
```

```notes
3 = "O tempo fora vem da fração indisponível, 1 - slo."
```

```kotlin name=noves.kt
import java.util.Locale
import kotlin.math.roundToInt

// minutos fora do ar para uma meta de SLO
fun foraDoAr(slo: Double, minutos: Int) =
    minutos * (1 - slo)

fun legivel(min: Double) = when {
    min >= 60 -> "%.1f h".format(Locale.ROOT, min / 60)
    min >= 1 -> "%.1f min".format(Locale.ROOT, min)
    else -> "${(min * 60).roundToInt()} s"
}

fun main() {
    val metas = listOf(
        Triple("99%", 0.99, "reinício automático"),
        Triple("99.9%", 0.999, "redundância"),
        Triple("99.99%", 0.9999, "várias zonas"),
        Triple("99.999%", 0.99999, "várias regiões"),
    )
    for ((nome, slo, exige) in metas) {
        val mes = legivel(foraDoAr(slo, 43_200))
        val ano = legivel(foraDoAr(slo, 525_600))
        println("$nome: $mes/mês, " +
            "$ano/ano, $exige")
    }
}
```

```output
99%: 7.2 h/mês, 87.6 h/ano, reinício automático
99.9%: 43.2 min/mês, 8.8 h/ano, redundância
99.99%: 4.3 min/mês, 52.6 min/ano, várias zonas
99.999%: 26 s/mês, 5.3 min/ano, várias regiões
```

```notes
6 = "O tempo fora vem da fração indisponível, 1 - slo."
```

```go name=noves.go
package main

import (
	"fmt"
	"math"
)

// minutos fora do ar para uma meta de SLO
func foraDoAr(slo, minutos float64) float64 {
	return minutos * (1 - slo)
}

func legivel(min float64) string {
	switch {
	case min >= 60:
		return fmt.Sprintf("%.1f h", min/60)
	case min >= 1:
		return fmt.Sprintf("%.1f min", min)
	}
	return fmt.Sprintf("%.0f s", math.Round(min*60))
}

func main() {
	slos := []float64{0.99, 0.999, 0.9999, 0.99999}
	nomes := []string{"99%", "99.9%", "99.99%", "99.999%"}
	exige := []string{"reinício automático",
		"redundância", "várias zonas",
		"várias regiões"}
	for i, slo := range slos {
		fmt.Println(nomes[i] + ": " +
			legivel(foraDoAr(slo, 43_200)) +
			"/mês, " +
			legivel(foraDoAr(slo, 525_600)) +
			"/ano, " + exige[i])
	}
}
```

```output
99%: 7.2 h/mês, 87.6 h/ano, reinício automático
99.9%: 43.2 min/mês, 8.8 h/ano, redundância
99.99%: 4.3 min/mês, 52.6 min/ano, várias zonas
99.999%: 26 s/mês, 5.3 min/ano, várias regiões
```

```notes
10 = "O tempo fora vem da fração indisponível, 1 - slo."
```

```typescript name=noves.ts
// minutos fora do ar para uma meta de SLO
const foraDoAr = (slo: number, minutos: number) => minutos * (1 - slo);

function legivel(min: number): string {
  if (min >= 60) return `${(min / 60).toFixed(1)} h`;
  if (min >= 1) return `${min.toFixed(1)} min`;
  return `${Math.round(min * 60)} s`;
}

const metas = [
  ["99%", 0.99, "reinício automático"],
  ["99.9%", 0.999, "redundância"],
  ["99.99%", 0.9999, "várias zonas"],
  ["99.999%", 0.99999, "várias regiões"],
] as const;

for (const [nome, slo, exige] of metas) {
  const mes = legivel(foraDoAr(slo, 43_200));
  const ano = legivel(foraDoAr(slo, 525_600));
  console.log(`${nome}: ${mes}/mês, ${ano}/ano, ${exige}`);
}
```

```output
99%: 7.2 h/mês, 87.6 h/ano, reinício automático
99.9%: 43.2 min/mês, 8.8 h/ano, redundância
99.99%: 4.3 min/mês, 52.6 min/ano, várias zonas
99.999%: 26 s/mês, 5.3 min/ano, várias regiões
```

```notes
2 = "O tempo fora vem da fração indisponível, 1 - slo."
```

```ruby name=noves.rb
# minutos fora do ar para uma meta de SLO
def fora_do_ar(slo, minutos) = minutos * (1 - slo)

def legivel(minutos)
  return format("%.1f h", minutos / 60) if minutos >= 60
  return format("%.1f min", minutos) if minutos >= 1

  "#{(minutos * 60).round} s"
end

metas = [
  ["99%", 0.99, "reinício automático"],
  ["99.9%", 0.999, "redundância"],
  ["99.99%", 0.9999, "várias zonas"],
  ["99.999%", 0.99999, "várias regiões"]
]
metas.each do |nome, slo, exige|
  mes = legivel(fora_do_ar(slo, 43_200))
  ano = legivel(fora_do_ar(slo, 525_600))
  puts "#{nome}: #{mes}/mês, #{ano}/ano, #{exige}"
end
```

```output
99%: 7.2 h/mês, 87.6 h/ano, reinício automático
99.9%: 43.2 min/mês, 8.8 h/ano, redundância
99.99%: 4.3 min/mês, 52.6 min/ano, várias zonas
99.999%: 26 s/mês, 5.3 min/ano, várias regiões
```

```notes
2 = "O tempo fora vem da fração indisponível, 1 - slo."
```

```csharp name=noves.cs
using System.Globalization;

var invariante = CultureInfo.InvariantCulture;

// minutos fora do ar para uma meta de SLO
double ForaDoAr(double slo, int minutos) => minutos * (1 - slo);

string Legivel(double min) => min switch
{
    >= 60 => string.Create(invariante, $"{min / 60:F1} h"),
    >= 1 => string.Create(invariante, $"{min:F1} min"),
    _ => string.Create(invariante, $"{Math.Round(min * 60):F0} s"),
};

(string Nome, double Slo, string Exige)[] metas =
[
    ("99%", 0.99, "reinício automático"),
    ("99.9%", 0.999, "redundância"),
    ("99.99%", 0.9999, "várias zonas"),
    ("99.999%", 0.99999, "várias regiões"),
];
foreach (var (nome, slo, exige) in metas)
{
    var mes = Legivel(ForaDoAr(slo, 43_200));
    var ano = Legivel(ForaDoAr(slo, 525_600));
    Console.WriteLine($"{nome}: {mes}/mês, {ano}/ano, {exige}");
}
```

```output
99%: 7.2 h/mês, 87.6 h/ano, reinício automático
99.9%: 43.2 min/mês, 8.8 h/ano, redundância
99.99%: 4.3 min/mês, 52.6 min/ano, várias zonas
99.999%: 26 s/mês, 5.3 min/ano, várias regiões
```

```notes
6 = "O tempo fora vem da fração indisponível, 1 - slo."
```

```php name=noves.php
<?php

declare(strict_types=1);

// minutos fora do ar para uma meta de SLO
function foraDoAr(float $slo, int $minutos): float
{
    return $minutos * (1 - $slo);
}

function legivel(float $min): string
{
    return match (true) {
        $min >= 60 => sprintf('%.1f h', $min / 60),
        $min >= 1 => sprintf('%.1f min', $min),
        default => sprintf('%.0f s', $min * 60),
    };
}

$metas = [
    ['99%', 0.99, 'reinício automático'],
    ['99.9%', 0.999, 'redundância'],
    ['99.99%', 0.9999, 'várias zonas'],
    ['99.999%', 0.99999, 'várias regiões'],
];
foreach ($metas as [$nome, $slo, $exige]) {
    $mes = legivel(foraDoAr($slo, 43_200));
    $ano = legivel(foraDoAr($slo, 525_600));
    echo "$nome: $mes/mês, $ano/ano, $exige\n";
}
```

```output
99%: 7.2 h/mês, 87.6 h/ano, reinício automático
99.9%: 43.2 min/mês, 8.8 h/ano, redundância
99.99%: 4.3 min/mês, 52.6 min/ano, várias zonas
99.999%: 26 s/mês, 5.3 min/ano, várias regiões
```

```notes
8 = "O tempo fora vem da fração indisponível, 1 - slo."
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

```python name=estimativa.py
DIA = 86_400  # segundos


def por_seg(por_dia: float, pico: int = 1) -> int:
    return round(por_dia / DIA * pico)


dau = 10_000_000
leituras = dau * 10      # por dia
escritas = dau // 10     # por dia
pico = 3

print(f"leituras/s: {por_seg(leituras)} média, "
      f"{por_seg(leituras, pico)} pico")
print(f"escritas/s: {por_seg(escritas)} média, "
      f"{por_seg(escritas, pico)} pico")
print(f"leitura:escrita = {leituras / escritas:.0f}:1")

# 500 bytes, 5 anos, 3 réplicas
tamanho = escritas * 500 * 365 * 5
print(f"disco: {tamanho * 3 / 1e12:.1f} TB")
print("conclusão: leitura manda; cache na frente")
```

```output
leituras/s: 1157 média, 3472 pico
escritas/s: 12 média, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusão: leitura manda; cache na frente
```

```notes
5 = "Dimensione por este número."
20 = "Só as escritas acumulam; leitura não ocupa disco."
```

```kotlin name=estimativa.kt
import java.util.Locale
import kotlin.math.roundToLong

const val DIA = 86_400.0 // segundos

fun porSeg(porDia: Double, pico: Int = 1) =
    (porDia / DIA * pico).roundToLong()

fun main() {
    val dau = 10_000_000.0
    val leituras = dau * 10   // por dia
    val escritas = dau * 0.1  // por dia
    val pico = 3

    println("leituras/s: ${porSeg(leituras)} média, " +
        "${porSeg(leituras, pico)} pico")
    println("escritas/s: ${porSeg(escritas)} média, " +
        "${porSeg(escritas, pico)} pico")
    val razao = leituras / escritas
    println("leitura:escrita = %.0f:1".format(Locale.ROOT, razao))

    // 500 bytes, 5 anos, 3 réplicas
    val bytes = escritas * 500 * 365 * 5
    println("disco: %.1f TB".format(Locale.ROOT, bytes * 3 / 1e12))
    println("conclusão: leitura manda; cache na frente")
}
```

```output
leituras/s: 1157 média, 3472 pico
escritas/s: 12 média, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusão: leitura manda; cache na frente
```

```notes
7 = "Dimensione por este número."
23 = "Só as escritas acumulam; leitura não ocupa disco."
```

```go name=estimativa.go
package main

import (
	"fmt"
	"math"
)

const dia = 86_400.0 // segundos

func porSeg(porDia float64, pico int) int64 {
	return int64(math.Round(porDia / dia * float64(pico)))
}

func main() {
	dau := 10_000_000.0
	leituras := dau * 10  // por dia
	escritas := dau * 0.1 // por dia
	pico := 3
	fmt.Printf("leituras/s: %d média, %d pico\n",
		porSeg(leituras, 1),
		porSeg(leituras, pico))
	fmt.Printf("escritas/s: %d média, %d pico\n",
		porSeg(escritas, 1),
		porSeg(escritas, pico))
	fmt.Printf("leitura:escrita = %.0f:1\n",
		leituras/escritas)
	// 500 bytes, 5 anos, 3 réplicas
	bytes := escritas * 500 * 365 * 5
	fmt.Printf("disco: %.1f TB\n", bytes*3/1e12)
	fmt.Println("conclusão: leitura manda;" +
		" cache na frente")
}
```

```output
leituras/s: 1157 média, 3472 pico
escritas/s: 12 média, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusão: leitura manda; cache na frente
```

```notes
21 = "Dimensione por este número."
28 = "Só as escritas acumulam; leitura não ocupa disco."
```

```typescript name=estimativa.ts
const DIA = 86_400; // segundos

const porSeg = (porDia: number, pico = 1) => Math.round((porDia / DIA) * pico);

const dau = 10_000_000;
const leituras = dau * 10; // por dia
const escritas = dau / 10; // por dia
const pico = 3;

console.log(`leituras/s: ${porSeg(leituras)} média, ${porSeg(leituras, pico)} pico`);
console.log(`escritas/s: ${porSeg(escritas)} média, ${porSeg(escritas, pico)} pico`);
console.log(`leitura:escrita = ${(leituras / escritas).toFixed(0)}:1`);

// 500 bytes, 5 anos, 3 réplicas
const bytes = escritas * 500 * 365 * 5;
console.log(`disco: ${((bytes * 3) / 1e12).toFixed(1)} TB`);
console.log("conclusão: leitura manda; cache na frente");
```

```output
leituras/s: 1157 média, 3472 pico
escritas/s: 12 média, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusão: leitura manda; cache na frente
```

```notes
8 = "Dimensione por este número."
15 = "Só as escritas acumulam; leitura não ocupa disco."
```

```ruby name=estimativa.rb
DIA = 86_400.0 # segundos

def por_seg(por_dia, pico: 1) = (por_dia / DIA * pico).round

dau = 10_000_000
leituras = dau * 10 # por dia
escritas = dau / 10 # por dia
pico = 3

puts "leituras/s: #{por_seg(leituras)} média, " \
     "#{por_seg(leituras, pico:)} pico"
puts "escritas/s: #{por_seg(escritas)} média, " \
     "#{por_seg(escritas, pico:)} pico"
puts "leitura:escrita = #{leituras / escritas}:1"

# 500 bytes, 5 anos, 3 réplicas
bytes = escritas * 500 * 365 * 5
puts format("disco: %.1f TB", bytes * 3 / 1e12)
puts "conclusão: leitura manda; cache na frente"
```

```output
leituras/s: 1157 média, 3472 pico
escritas/s: 12 média, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusão: leitura manda; cache na frente
```

```notes
11 = "Dimensione por este número."
17 = "Só as escritas acumulam; leitura não ocupa disco."
```

```csharp name=estimativa.cs
using System.Globalization;

const double Dia = 86_400; // segundos

long PorSeg(double porDia, int fatorPico = 1) =>
    (long)Math.Round(porDia / Dia * fatorPico);

double dau = 10_000_000;
var leituras = dau * 10;   // por dia
var escritas = dau * 0.1;  // por dia
var pico = 3;

Console.WriteLine(
    $"leituras/s: {PorSeg(leituras)} média, {PorSeg(leituras, pico)} pico");
Console.WriteLine(
    $"escritas/s: {PorSeg(escritas)} média, {PorSeg(escritas, pico)} pico");
var cultura = CultureInfo.InvariantCulture;
Console.WriteLine(string.Create(cultura,
    $"leitura:escrita = {leituras / escritas:F0}:1"));

// 500 bytes, 5 anos, 3 réplicas
var bytes = escritas * 500 * 365 * 5;
Console.WriteLine(string.Create(cultura,
    $"disco: {bytes * 3 / 1e12:F1} TB"));
Console.WriteLine("conclusão: leitura manda; cache na frente");
```

```output
leituras/s: 1157 média, 3472 pico
escritas/s: 12 média, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusão: leitura manda; cache na frente
```

```notes
14 = "Dimensione por este número."
22 = "Só as escritas acumulam; leitura não ocupa disco."
```

```php name=estimativa.php
<?php

declare(strict_types=1);

const DIA = 86_400; // segundos

function porSeg(int $porDia, int $pico = 1): int
{
    return (int) round($porDia / DIA * $pico);
}

$dau = 10_000_000;
$leituras = $dau * 10;          // por dia
$escritas = intdiv($dau, 10);  // por dia
$pico = 3;

echo 'leituras/s: ', porSeg($leituras), ' média, ',
    porSeg($leituras, $pico), " pico\n";
echo 'escritas/s: ', porSeg($escritas), ' média, ',
    porSeg($escritas, $pico), " pico\n";
printf("leitura:escrita = %.0f:1\n", $leituras / $escritas);

// 500 bytes, 5 anos, 3 réplicas
$bytes = $escritas * 500 * 365 * 5;
printf("disco: %.1f TB\n", $bytes * 3 / 1e12);
echo "conclusão: leitura manda; cache na frente\n";
```

```output
leituras/s: 1157 média, 3472 pico
escritas/s: 12 média, 35 pico
leitura:escrita = 100:1
disco: 2.7 TB
conclusão: leitura manda; cache na frente
```

```notes
18 = "Dimensione por este número."
24 = "Só as escritas acumulam; leitura não ocupa disco."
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

```python name=gargalo.py
from typing import NamedTuple


class Etapa(NamedTuple):
    nome: str
    teto: float


def menor(api: int, acerto: float) -> Etapa:
    etapas = [
        Etapa("API", api * 2_000),
        Etapa("redis", 100_000 if acerto > 0 else 1e9),
        Etapa("banco", 10_000 / (1 - acerto)),
    ]
    return min(etapas, key=lambda e: e.teto)


def mostrar(cfg: str, api: int, acerto: float) -> None:
    m = menor(api, acerto)
    print(f"{cfg}: {int(m.teto)} req/s, limita {m.nome}")


mostrar("sem cache, 10 API", 10, 0)
mostrar("cache 90%, 10 API", 10, 0.9)
mostrar("cache 90%, 40 API", 40, 0.9)
mostrar("cache 80%, 40 API", 40, 0.8)
pico = 3_472 * 10
print(f"pico 10x: {pico}")
for n in (10, 20):
    m = menor(n, 0.9)
    veredito = "aguenta" if m.teto >= pico else "quebra"
    print(f"{n} API: {veredito} ({int(m.teto)})")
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
11 = "Vem de teste de carga ou da lei de Little (Usina): 200 threads ÷ 0,1 s."
13 = "O banco só vê as faltas."
```

```kotlin name=gargalo.kt
data class Etapa(val nome: String, val teto: Double)

fun menor(api: Int, acerto: Double) = listOf(
    Etapa("API", api * 2_000.0),
    Etapa("redis", if (acerto > 0) 100_000.0 else 1e9),
    Etapa("banco", 10_000 / (1 - acerto)),
).minBy { it.teto }

fun mostrar(cfg: String, api: Int, a: Double) {
    val m = menor(api, a)
    println("$cfg: ${m.teto.toLong()} req/s, limita ${m.nome}")
}

fun main() {
    mostrar("sem cache, 10 API", 10, 0.0)
    mostrar("cache 90%, 10 API", 10, 0.9)
    mostrar("cache 90%, 40 API", 40, 0.9)
    mostrar("cache 80%, 40 API", 40, 0.8)
    val pico = 3_472 * 10.0
    println("pico 10x: ${pico.toLong()}")
    for (n in listOf(10, 20)) {
        val m = menor(n, 0.9)
        val veredito =
            if (m.teto >= pico) "aguenta" else "quebra"
        println("$n API: $veredito (${m.teto.toLong()})")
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
4 = "Vem de teste de carga ou da lei de Little (Usina): 200 threads ÷ 0,1 s."
6 = "O banco só vê as faltas."
```

```go name=gargalo.go
package main

import "fmt"

type etapa struct {
	nome string
	teto float64
}

func menor(api int, acerto float64) etapa {
	redis := 1e9
	if acerto > 0 {
		redis = 100_000
	}
	etapas := []etapa{
		{"API", float64(api) * 2_000},
		{"redis", redis},
		{"banco", 10_000 / (1 - acerto)},
	}
	m := etapas[0]
	for _, e := range etapas {
		if e.teto < m.teto {
			m = e
		}
	}
	return m
}

func mostrar(cfg string, api int, a float64) {
	m := menor(api, a)
	fmt.Printf("%s: %d req/s, limita %s\n",
		cfg, int64(m.teto), m.nome)
}

func main() {
	mostrar("sem cache, 10 API", 10, 0)
	mostrar("cache 90%, 10 API", 10, 0.9)
	mostrar("cache 90%, 40 API", 40, 0.9)
	mostrar("cache 80%, 40 API", 40, 0.8)
	pico := 3_472.0 * 10
	fmt.Println("pico 10x:", int64(pico))
	for _, n := range []int{10, 20} {
		m := menor(n, 0.9)
		estado := "quebra"
		if m.teto >= pico {
			estado = "aguenta"
		}
		fmt.Printf("%d API: %s (%d)\n",
			n, estado, int64(m.teto))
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
16 = "Vem de teste de carga ou da lei de Little (Usina): 200 requisições ao mesmo tempo ÷ 0,1 s."
18 = "O banco só vê as faltas."
```

```typescript name=gargalo.ts
type Etapa = { nome: string; teto: number };

function menor(api: number, acerto: number): Etapa {
  const etapas = [
    { nome: "API", teto: api * 2_000 },
    { nome: "redis", teto: acerto > 0 ? 100_000 : 1e9 },
    { nome: "banco", teto: 10_000 / (1 - acerto) },
  ];
  return etapas.reduce((m, e) => (e.teto < m.teto ? e : m));
}

function mostrar(cfg: string, api: number, acerto: number) {
  const { teto, nome } = menor(api, acerto);
  console.log(`${cfg}: ${Math.trunc(teto)} req/s, limita ${nome}`);
}

mostrar("sem cache, 10 API", 10, 0);
mostrar("cache 90%, 10 API", 10, 0.9);
mostrar("cache 90%, 40 API", 40, 0.9);
mostrar("cache 80%, 40 API", 40, 0.8);
const pico = 3_472 * 10;
console.log(`pico 10x: ${pico}`);
for (const n of [10, 20]) {
  const { teto } = menor(n, 0.9);
  const laudo = teto >= pico ? "aguenta" : "quebra";
  console.log(`${n} API: ${laudo} (${Math.trunc(teto)})`);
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
5 = "Vem de teste de carga ou da lei de Little (Usina): 200 pedidos de uma vez ÷ 0,1 s."
7 = "O banco só vê as faltas."
```

```ruby name=gargalo.rb
Etapa = Data.define(:nome, :teto)

def menor(api, acerto)
  [
    Etapa.new("API", api * 2_000),
    Etapa.new("redis", acerto.positive? ? 100_000 : 1e9),
    Etapa.new("banco", 10_000 / (1.0 - acerto))
  ].min_by(&:teto)
end

def mostrar(cfg, api, acerto)
  etapa = menor(api, acerto)
  puts "#{cfg}: #{etapa.teto.to_i} req/s, " \
       "limita #{etapa.nome}"
end

mostrar("sem cache, 10 API", 10, 0)
mostrar("cache 90%, 10 API", 10, 0.9)
mostrar("cache 90%, 40 API", 40, 0.9)
mostrar("cache 80%, 40 API", 40, 0.8)
pico = 3_472 * 10
puts "pico 10x: #{pico}"
[10, 20].each do |n|
  teto = menor(n, 0.9).teto
  veredito = teto >= pico ? "aguenta" : "quebra"
  puts "#{n} API: #{veredito} (#{teto.to_i})"
end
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
5 = "Vem de teste de carga ou da lei de Little (Usina): 200 requisições ao mesmo tempo ÷ 0,1 s."
7 = "O banco só vê as faltas."
```

```csharp name=gargalo.cs
Etapa Menor(int api, double acerto) => new Etapa[]
{
    new("API", api * 2_000.0),
    new("redis", acerto > 0 ? 100_000 : 1e9),
    new("banco", 10_000 / (1 - acerto)),
}.MinBy(e => e.Teto)!;

void Mostrar(string cfg, int api, double acerto)
{
    var m = Menor(api, acerto);
    Console.WriteLine($"{cfg}: {(long)m.Teto} req/s, limita {m.Nome}");
}

Mostrar("sem cache, 10 API", 10, 0);
Mostrar("cache 90%, 10 API", 10, 0.9);
Mostrar("cache 90%, 40 API", 40, 0.9);
Mostrar("cache 80%, 40 API", 40, 0.8);
var pico = 3_472 * 10;
Console.WriteLine($"pico 10x: {pico}");
foreach (var n in new[] { 10, 20 })
{
    var m = Menor(n, 0.9);
    var estado = m.Teto >= pico ? "aguenta" : "quebra";
    Console.WriteLine($"{n} API: {estado} ({(long)m.Teto})");
}

record Etapa(string Nome, double Teto);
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
3 = "Vem de teste de carga ou da lei de Little (Usina): 200 requisições ao mesmo tempo ÷ 0,1 s."
5 = "O banco só vê as faltas."
```

```php name=gargalo.php
<?php

declare(strict_types=1);

final readonly class Etapa
{
    public function __construct(public string $nome, public float $teto) {}
}

function menor(int $api, float $acerto): Etapa
{
    $menor = new Etapa('API', $api * 2_000);
    $resto = [
        new Etapa('redis', $acerto > 0 ? 100_000 : 1e9),
        new Etapa('banco', 10_000 / (1 - $acerto)),
    ];
    foreach ($resto as $etapa) {
        if ($etapa->teto < $menor->teto) {
            $menor = $etapa;
        }
    }
    return $menor;
}

function mostrar(string $cfg, int $api, float $acerto): void
{
    $m = menor($api, $acerto);
    echo "$cfg: ", (int) $m->teto, " req/s, limita {$m->nome}\n";
}

mostrar('sem cache, 10 API', 10, 0);
mostrar('cache 90%, 10 API', 10, 0.9);
mostrar('cache 90%, 40 API', 40, 0.9);
mostrar('cache 80%, 40 API', 40, 0.8);
$pico = 3_472 * 10;
echo "pico 10x: $pico\n";
foreach ([10, 20] as $n) {
    $m = menor($n, 0.9);
    $veredito = $m->teto >= $pico ? 'aguenta' : 'quebra';
    echo "$n API: $veredito (", (int) $m->teto, ")\n";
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
12 = "Vem de teste de carga ou da lei de Little (Usina): 200 requisições ao mesmo tempo ÷ 0,1 s."
15 = "O banco só vê as faltas."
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

```python name=quorum.py
from itertools import combinations

N = 3


# toda leitura cruza toda escrita?
def cruza(r: int, w: int) -> bool:
    return all(
        set(ws) & set(rs)
        for ws in combinations(range(N), w)
        for rs in combinations(range(N), r)
    )


for r, w in [(2, 2), (1, 1), (1, 3)]:
    print(f"R={r} W={w}: R+W>N {r + w > N}, "
          f"cruza {cruza(r, w)}")
```

```output
R=2 W=2: R+W>N True, cruza True
R=1 W=1: R+W>N False, cruza False
R=1 W=3: R+W>N True, cruza True
```

```notes
15 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
17 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
```

```kotlin name=quorum.kt
const val N = 3

// toda leitura cruza toda escrita?
fun cruza(r: Int, w: Int): Boolean {
    val conjuntos = 0 until (1 shl N)
    return conjuntos.filter { it.countOneBits() == w }.all { ws ->
        conjuntos.filter { it.countOneBits() == r }
            .all { rs -> ws and rs != 0 }
    }
}

fun main() {
    for ((r, w) in listOf(2 to 2, 1 to 1, 1 to 3)) {
        println("R=$r W=$w: R+W>N ${r + w > N}, " +
            "cruza ${cruza(r, w)}")
    }
}
```

```output
R=2 W=2: R+W>N true, cruza true
R=1 W=1: R+W>N false, cruza false
R=1 W=3: R+W>N true, cruza true
```

```notes
13 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
14 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
```

```go name=quorum.go
package main

import (
	"fmt"
	"math/bits"
)

const n = 3

// toda leitura cruza toda escrita?
func cruza(r, w int) bool {
	for e := range uint(1 << n) {
		for l := range uint(1 << n) {
			if bits.OnesCount(e) == w &&
				bits.OnesCount(l) == r &&
				e&l == 0 {
				return false
			}
		}
	}
	return true
}

func main() {
	pares := [][2]int{{2, 2}, {1, 1}, {1, 3}}
	for _, p := range pares {
		r, w := p[0], p[1]
		fmt.Printf("R=%d W=%d: R+W>N %t, cruza %t\n",
			r, w, r+w > n, cruza(r, w))
	}
}
```

```output
R=2 W=2: R+W>N true, cruza true
R=1 W=1: R+W>N false, cruza false
R=1 W=3: R+W>N true, cruza true
```

```notes
25 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
29 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
```

```typescript name=quorum.ts
const N = 3;

// todo subconjunto das N réplicas, um bit por réplica
const grupos = Array.from({ length: 1 << N }, (_, i) => i);
const tamanho = (grupo: number) => grupo.toString(2).replaceAll("0", "").length;

// toda leitura cruza toda escrita?
const cruza = (r: number, w: number) =>
  grupos
    .filter((e) => tamanho(e) === w)
    .every((e) => grupos.filter((l) => tamanho(l) === r).every((l) => (e & l) !== 0));

for (const [r, w] of [[2, 2], [1, 1], [1, 3]] as const) {
  console.log(`R=${r} W=${w}: R+W>N ${r + w > N}, cruza ${cruza(r, w)}`);
}
```

```output
R=2 W=2: R+W>N true, cruza true
R=1 W=1: R+W>N false, cruza false
R=1 W=3: R+W>N true, cruza true
```

```notes
13 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
14 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
```

```ruby name=quorum.rb
N = 3

# toda leitura cruza toda escrita?
def cruza?(lidas, gravadas)
  replicas = (1..N).to_a
  replicas.combination(gravadas).all? do |escrita|
    replicas.combination(lidas).all? do |leitura|
      escrita.intersect?(leitura)
    end
  end
end

[[2, 2], [1, 1], [1, 3]].each do |r, w|
  puts "R=#{r} W=#{w}: R+W>N #{r + w > N}, " \
       "cruza #{cruza?(r, w)}"
end
```

```output
R=2 W=2: R+W>N true, cruza true
R=1 W=1: R+W>N false, cruza false
R=1 W=3: R+W>N true, cruza true
```

```notes
13 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
15 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
```

```csharp name=quorum.cs
using System.Numerics;

const int N = 3;

// toda leitura cruza toda escrita?
bool Cruza(int r, int w)
{
    var grupos = Enumerable.Range(0, 1 << N);
    return grupos.Where(e => BitOperations.PopCount((uint)e) == w)
        .All(e => grupos
            .Where(l => BitOperations.PopCount((uint)l) == r)
            .All(l => (e & l) != 0));
}

foreach (var (r, w) in new[] { (2, 2), (1, 1), (1, 3) })
{
    Console.WriteLine(
        $"R={r} W={w}: R+W>N {r + w > N}, cruza {Cruza(r, w)}");
}
```

```output
R=2 W=2: R+W>N True, cruza True
R=1 W=1: R+W>N False, cruza False
R=1 W=3: R+W>N True, cruza True
```

```notes
12 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
15 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
```

```php name=quorum.php
<?php

declare(strict_types=1);

const N = 3;

// toda leitura cruza toda escrita?
function cruza(int $r, int $w): bool
{
    $conjuntos = range(0, (1 << N) - 1);
    $tamanho = fn (int $s): int => substr_count(decbin($s), '1');
    foreach ($conjuntos as $ws) {
        foreach ($conjuntos as $rs) {
            $solto = ($ws & $rs) === 0;
            if ($tamanho($ws) === $w && $tamanho($rs) === $r && $solto) {
                return false;
            }
        }
    }
    return true;
}

foreach ([[2, 2], [1, 1], [1, 3]] as [$r, $w]) {
    echo "R=$r W=$w: R+W>N ", var_export($r + $w > N, true),
        ', cruza ', var_export(cruza($r, $w), true), "\n";
}
```

```output
R=2 W=2: R+W>N true, cruza true
R=1 W=1: R+W>N false, cruza false
R=1 W=3: R+W>N true, cruza true
```

```notes
5 = "No Cassandra, R=W=2 com N=3 é QUORUM: maioria das réplicas da chave, não do cluster."
23 = "Cruzar a escrita não é linearizar: LWW (Last-Write-Wins, a última vence) depende de relógio."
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
