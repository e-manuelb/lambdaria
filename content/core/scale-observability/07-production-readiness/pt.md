+++
title = "Prontidão para produção"
npc = "Fiscal Rosalva Vistoria"
hello = [
  "Prancheta na mão. Ninguém abre a usina antes de eu ler cada linha.",
  "Não pergunto se funciona. Pergunto o que acontece no dia em que não funcionar.",
]
after = "Lançar não é o dia em que o código fica pronto. É o dia em que as perguntas têm resposta."

[techniques.review-before-launch]
name = "Revisão antes do lançamento"
desc = "Rode um checklist de estabilidade, escalabilidade, tolerância a falhas, preparo para catástrofes, monitoramento e documentação; cada lacuna ganha dono e veredito, e o que pode custar o serviço inteiro bloqueia o lançamento."

[techniques.survive-losing-one]
name = "Sobreviver a perder um"
desc = "Dimensione a camada para que n - 1 instâncias carreguem o pico, porque as sobreviventes de uma falha herdam o tráfego dela e o mesmo defeito."

[techniques.bound-every-result]
name = "Limitar todo resultado"
desc = "Ponha um limite na consulta e um máximo rígido no que o chamador pode pedir; busque uma linha a mais para saber se há próxima página."

[[further_reading]]
title = "Production-Ready Microservices"
author = "Susan J. Fowler"

[[further_reading]]
title = "Release It!"
author = "Michael T. Nygard"
+++

# A revisão antes de entrar no ar

- Uma revisão de prontidão faz seis perguntas antes do tráfego real: estável, escalável, tolerante a falhas, pronto para desastre, observado, documentado.
- Ela confere se cada técnica existe para este serviço, com evidência.
- Cada lacuna ganha dono e veredito: pronto, pronto com ação datada, ou bloqueia o lançamento.

## idea.md

```md
# A revisão antes de entrar no ar
- A **revisão de prontidão para produção** é um checklist rodado antes de um serviço receber tráfego real.
- Seis áreas: **estabilidade**, **escalabilidade**, **tolerância a falhas**, **preparo para catástrofes**, **monitoramento**, **documentação**.
- A revisão confere se as técnicas que você conhece existem para este serviço, com evidência: um teste, um painel, um link.
- Cada achado ganha dono e veredito: pronto, pronto com ação datada, ou **bloqueia o lançamento**.
- Lacuna que pode custar o serviço inteiro (os dados, a disponibilidade) bloqueia. Lacuna que só custa comodidade ganha data.
```

```notes
4 = "Timeouts e disjuntores foram Resiliência; o SLO e o alerta de queima, Confiabilidade. Aqui só se pergunta se existem."
6 = "Pergunte o pior desfecho, não o custo do conserto."
```

```panel
kind = "table"
title = "As seis áreas"
caption = "Pergunta e evidência."
header = ["Área", "Pergunta", "Evidência"]
rows = [
  ["estabilidade", "Um deploy ruim se desfaz em minutos?", "um rollback testado em homologação"],
  ["escalabilidade", "Que limite batemos primeiro quando a carga dobra?", "o resultado de um teste de carga"],
  ["tolerância a falhas", "O que acontece quando cada dependência cai?", "um plano B por dependência"],
  ["preparo para catástrofes", "E se perdermos os dados ou um site inteiro?", "uma restauração testada neste trimestre"],
  ["monitoramento", "Saberíamos antes do cliente?", "um alerta de sintoma com runbook"],
  ["documentação", "Um recém-chegado atenderia o page às 3h?", "donos, runbook, diagrama"],
]
```

## incident-review.txt

{{quiz:c1-incident-1}}

# Cai um, caem os outros

- Uma reação em cadeia acontece dentro de uma camada de instâncias idênticas: uma morre, as outras pegam o tráfego dela e morrem também.
- Toda cópia leva o mesmo defeito, então o que matou uma espera as demais.
- Eu dimensiono para perder uma: com n instâncias, n - 1 precisam carregar o pico.

## idea.md

```md
# Cai um, caem os outros
- **Reação em cadeia**: numa camada de instâncias idênticas, uma falha, as sobreviventes pegam o tráfego dela, e cada uma chega mais perto do limite que matou a primeira.
- As cópias dividem o mesmo defeito (vazamento, consulta lenta, lock). Mais carga o dispara mais cedo.
- **Falha em cascata** cruza camadas: uma camada que falha empurra erro e espera para quem a chama, como as threads presas em Resiliência.
- Uma alimenta a outra: sobreviventes lentas fazem os chamadores esperarem, e os pools enchem.
- **Dimensione para perder uma**: com n instâncias de capacidade c, a camada só sobrevive a uma perda se (n - 1) × c cobre o pico.
- Passou disso, descarte carga (um 503) em vez de tentar atender todo mundo.
```

```notes
3 = "O mesmo código em toda cópia torna a falha correlacionada: não é azar."
7 = "Fila limitada e 503, de Resiliência: recuse o excesso."
```

```panel
kind = "flow"
title = "Uma reação em cadeia"
steps = [
  "uma instância morre",
  "a carga vai para as sobreviventes",
  "as sobreviventes passam do limite",
  "a próxima instância morre",
  "a camada acabou",
]
```

## Cadeia.java

```java
public class Cadeia {
    static final int LIMITE = 100; // req/s por instancia

    static void perde(int n, int pico) {
        int parte = pico / (n - 1);
        System.out.printf("%d instancias, pico %d: %d cada%n",
            n, pico, parte);
        System.out.println(parte <= LIMITE
            ? "  sobreviventes aguentam"
            : "  sobreviventes caem: nenhuma sobra");
    }

    public static void main(String[] args) {
        perde(4, 280);
        perde(4, 340);
        for (int n = 2; n <= 5; n++)
            System.out.printf("n=%d aguenta %d apos uma perda%n",
                n, (n - 1) * LIMITE);
    }
}
```

```output
4 instancias, pico 280: 93 cada
  sobreviventes aguentam
4 instancias, pico 340: 113 cada
  sobreviventes caem: nenhuma sobra
n=2 aguenta 100 apos uma perda
n=3 aguenta 200 apos uma perda
n=4 aguenta 300 apos uma perda
n=5 aguenta 400 apos uma perda
```

```notes
5 = "Com uma instância a menos, n - 1 dividem o pico."
10 = "Acima da capacidade, as sobreviventes caem juntas, não uma a uma."
```

```python name=cadeia.py
LIMITE = 100  # req/s por instância


def perder(n: int, pico: int) -> None:
    parte = pico // (n - 1)
    print(f"{n} instâncias, pico {pico}: {parte} cada")
    print("  sobreviventes aguentam" if parte <= LIMITE
          else "  sobreviventes caem: nenhuma sobra")


perder(4, 280)
perder(4, 340)
for n in range(2, 6):
    print(f"n={n} aguenta {(n - 1) * LIMITE} após uma perda")
```

```output
4 instâncias, pico 280: 93 cada
  sobreviventes aguentam
4 instâncias, pico 340: 113 cada
  sobreviventes caem: nenhuma sobra
n=2 aguenta 100 após uma perda
n=3 aguenta 200 após uma perda
n=4 aguenta 300 após uma perda
n=5 aguenta 400 após uma perda
```

```notes
5 = "Com uma instância a menos, n - 1 dividem o pico."
7 = "Acima da capacidade, as sobreviventes caem juntas, não uma a uma."
```

```go name=cadeia.go
package main

import "fmt"

const limite = 100 // req/s por instância

func perde(n, pico int) {
	parte := pico / (n - 1)
	fmt.Printf("%d instâncias, pico %d: %d cada\n", n, pico, parte)
	if parte <= limite {
		fmt.Println("  sobreviventes aguentam")
	} else {
		fmt.Println("  sobreviventes caem: nenhuma sobra")
	}
}

func main() {
	perde(4, 280)
	perde(4, 340)
	for n := 2; n <= 5; n++ {
		fmt.Printf("n=%d aguenta %d após uma perda\n", n, (n-1)*limite)
	}
}
```

```output
4 instâncias, pico 280: 93 cada
  sobreviventes aguentam
4 instâncias, pico 340: 113 cada
  sobreviventes caem: nenhuma sobra
n=2 aguenta 100 após uma perda
n=3 aguenta 200 após uma perda
n=4 aguenta 300 após uma perda
n=5 aguenta 400 após uma perda
```

```notes
8 = "Com uma instância a menos, n - 1 dividem o pico."
10 = "Acima da capacidade, as sobreviventes caem juntas, não uma a uma."
```

```typescript name=cadeia.ts
const LIMITE = 100; // req/s por instância

function perder(n: number, pico: number): void {
  const parte = Math.floor(pico / (n - 1));
  console.log(`${n} instâncias, pico ${pico}: ${parte} cada`);
  console.log(parte <= LIMITE
    ? "  sobreviventes aguentam"
    : "  sobreviventes caem: nenhuma sobra");
}

perder(4, 280);
perder(4, 340);
for (let n = 2; n <= 5; n++) {
  console.log(`n=${n} aguenta ${(n - 1) * LIMITE} após uma perda`);
}
```

```output
4 instâncias, pico 280: 93 cada
  sobreviventes aguentam
4 instâncias, pico 340: 113 cada
  sobreviventes caem: nenhuma sobra
n=2 aguenta 100 após uma perda
n=3 aguenta 200 após uma perda
n=4 aguenta 300 após uma perda
n=5 aguenta 400 após uma perda
```

```notes
4 = "Com uma instância a menos, n - 1 dividem o pico."
8 = "Acima da capacidade, as sobreviventes caem juntas, não uma a uma."
```

```kotlin name=cadeia.kt
const val LIMITE = 100 // req/s por instância

fun perder(n: Int, pico: Int) {
    val parte = pico / (n - 1)
    println("$n instâncias, pico $pico: $parte cada")
    println(
        if (parte <= LIMITE) "  sobreviventes aguentam"
        else "  sobreviventes caem: nenhuma sobra"
    )
}

fun main() {
    perder(4, 280)
    perder(4, 340)
    for (n in 2..5) {
        println("n=$n aguenta ${(n - 1) * LIMITE} após uma perda")
    }
}
```

```output
4 instâncias, pico 280: 93 cada
  sobreviventes aguentam
4 instâncias, pico 340: 113 cada
  sobreviventes caem: nenhuma sobra
n=2 aguenta 100 após uma perda
n=3 aguenta 200 após uma perda
n=4 aguenta 300 após uma perda
n=5 aguenta 400 após uma perda
```

```notes
4 = "Com uma instância a menos, n - 1 dividem o pico."
7 = "Acima da capacidade, as sobreviventes caem juntas, não uma a uma."
```

```php name=cadeia.php
<?php

declare(strict_types=1);

const LIMITE = 100; // req/s por instância

function perde(int $n, int $pico): void
{
    $parte = intdiv($pico, $n - 1);
    printf("%d instâncias, pico %d: %d cada\n", $n, $pico, $parte);
    echo $parte <= LIMITE
        ? "  sobreviventes aguentam\n"
        : "  sobreviventes caem: nenhuma sobra\n";
}

perde(4, 280);
perde(4, 340);
for ($n = 2; $n <= 5; $n++) {
    printf("n=%d aguenta %d após uma perda\n", $n, ($n - 1) * LIMITE);
}
```

```output
4 instâncias, pico 280: 93 cada
  sobreviventes aguentam
4 instâncias, pico 340: 113 cada
  sobreviventes caem: nenhuma sobra
n=2 aguenta 100 após uma perda
n=3 aguenta 200 após uma perda
n=4 aguenta 300 após uma perda
n=5 aguenta 400 após uma perda
```

```notes
9 = "Sem uma, n - 1 dividem o pico."
13 = "Acima disso, caem juntas."
```


## trap-sizing.java

{{quiz:c2-trap-1}}

## incident-consumers.log

{{quiz:c2-incident-1}}

# Resultado sem limite

- Um resultado sem limite é uma consulta ou API que devolve tudo o que casa. Funciona até a tabela crescer.
- O custo mora nos dados: memória, tempo de banco, bytes na rede.
- Eu limito a consulta e o que o chamador pode pedir, e busco uma linha a mais para saber se há próxima página.

## idea.md

```md
# Todo resultado precisa de um teto
- **Resultado sem limite**: uma consulta ou API que devolve tudo o que casa. Com 50 linhas no teste, tudo bem. Com 5 milhões em produção, é uma queda.
- Falha devagar: o código fica, a tabela cresce, e um dia falta memória, tempo ou rede.
- Ponha um **teto** na consulta e um máximo rígido no que o chamador pode pedir.
- Busque uma linha a mais que o limite. Se ela chegar, avise que há mais em vez de cortar a lista em silêncio.
- Exportação grande vira um job em segundo plano que escreve em pedaços.
- **Autonegação** é o mesmo erro com tráfego: uma mensagem a todos os clientes de uma vez é um pico que você convidou. Escalone o envio.
```

```notes
4 = "O máximo mora no servidor."
5 = "Contar a tabela inteira já é uma consulta cara."
```

```panel
kind = "table"
title = "Onde vai o teto"
caption = "Cada camada tem o seu."
header = ["Camada", "Teto"]
rows = [
  ["consulta", "limit, ordem estável"],
  ["API", "um tamanho máximo de página"],
  ["job em lote", "um tamanho de pedaço"],
  ["exportação", "job em segundo plano"],
]
```

## Pagina.java

```java
import java.util.Locale;

public class Pagina {
    static final int MAXIMO = 100;
    static final int LINHA = 2_000; // bytes, ilustrativo

    static long buscadas(long tabela, boolean limitado) {
        return limitado ? Math.min(tabela, MAXIMO + 1) : tabela;
    }

    static long kbs(long linhas) {
        return linhas * LINHA / 1000;
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.of("pt", "BR"));
        for (long t : new long[] {50, 20_000, 5_000_000}) {
            System.out.printf("tabela %,d: aberta %,d KB%n",
                t, kbs(buscadas(t, false)));
            System.out.printf("  limitada %,d KB, mais=%b%n",
                kbs(buscadas(t, true)), t > MAXIMO);
        }
    }
}
```

```output
tabela 50: aberta 100 KB
  limitada 100 KB, mais=false
tabela 20.000: aberta 40.000 KB
  limitada 202 KB, mais=true
tabela 5.000.000: aberta 10.000.000 KB
  limitada 202 KB, mais=true
```

```notes
8 = "MAXIMO + 1: a linha extra só prova que há mais. Ela não vai para o chamador."
```

```python name=pagina.py
MAXIMO = 100
LINHA = 2_000  # bytes, ilustrativo
SEPARADOR = "."


def buscadas(tabela: int, limitado: bool) -> int:
    if limitado and tabela > MAXIMO:
        return MAXIMO + 1
    return tabela


def kbs(linhas: int) -> int:
    return linhas * LINHA // 1000


def agrupado(valor: int) -> str:
    return f"{valor:,}".replace(",", SEPARADOR)


for t in (50, 20_000, 5_000_000):
    aberta = agrupado(kbs(buscadas(t, False)))
    print(f"tabela {agrupado(t)}: aberta {aberta} KB")
    limitada = agrupado(kbs(buscadas(t, True)))
    print(f"  limitada {limitada} KB, mais={t > MAXIMO}")
```

```output
tabela 50: aberta 100 KB
  limitada 100 KB, mais=False
tabela 20.000: aberta 40.000 KB
  limitada 202 KB, mais=True
tabela 5.000.000: aberta 10.000.000 KB
  limitada 202 KB, mais=True
```

```notes
8 = "MAXIMO + 1: a linha extra só prova que há mais. Ela não vai para o chamador."
```

```go name=pagina.go
package main

import (
	"fmt"
	"strconv"
)

const (
	maximo    = 100
	linha     = 2_000 // bytes, ilustrativo
	separador = "."
)

func buscadas(tabela int, limitado bool) int {
	if limitado && tabela > maximo {
		return maximo + 1
	}
	return tabela
}

func kbs(linhas int) int { return linhas * linha / 1000 }

// fmt não tem separador de milhar
func agrupado(n int) string {
	s := strconv.Itoa(n)
	for i := len(s) - 3; i > 0; i -= 3 {
		s = s[:i] + separador + s[i:]
	}
	return s
}

func main() {
	for _, t := range []int{50, 20_000, 5_000_000} {
		tudo := agrupado(kbs(buscadas(t, false)))
		fmt.Printf("tabela %s: aberta %s KB\n", agrupado(t), tudo)
		cortada := agrupado(kbs(buscadas(t, true)))
		fmt.Printf("  limitada %s KB, mais=%t\n", cortada, t > maximo)
	}
}
```

```output
tabela 50: aberta 100 KB
  limitada 100 KB, mais=false
tabela 20.000: aberta 40.000 KB
  limitada 202 KB, mais=true
tabela 5.000.000: aberta 10.000.000 KB
  limitada 202 KB, mais=true
```

```notes
16 = "maximo + 1: a linha extra só prova que há mais. Ela não vai para o chamador."
```

```typescript name=pagina.ts
const MAXIMO = 100;
const LINHA = 2_000; // bytes, ilustrativo
const agrupado = new Intl.NumberFormat("pt-BR");

function buscadas(tabela: number, limitado: boolean): number {
  return limitado ? Math.min(tabela, MAXIMO + 1) : tabela;
}

function kbs(linhas: number): string {
  return agrupado.format(Math.floor(linhas * LINHA / 1000));
}

for (const t of [50, 20_000, 5_000_000]) {
  const aberta = kbs(buscadas(t, false));
  console.log(`tabela ${agrupado.format(t)}: aberta ${aberta} KB`);
  const limitada = kbs(buscadas(t, true));
  console.log(`  limitada ${limitada} KB, mais=${t > MAXIMO}`);
}
```

```output
tabela 50: aberta 100 KB
  limitada 100 KB, mais=false
tabela 20.000: aberta 40.000 KB
  limitada 202 KB, mais=true
tabela 5.000.000: aberta 10.000.000 KB
  limitada 202 KB, mais=true
```

```notes
6 = "MAXIMO + 1: a linha extra só prova que há mais. Ela não vai para o chamador."
```

```kotlin name=pagina.kt
import java.util.Locale

const val MAXIMO = 100L
const val LINHA = 2_000L // bytes, ilustrativo

fun buscadas(tabela: Long, limitado: Boolean): Long =
    if (limitado) minOf(tabela, MAXIMO + 1) else tabela

fun kbs(linhas: Long): Long = linhas * LINHA / 1000

fun Long.agrupado(): String = "%,d".format(Locale.of("pt", "BR"), this)

fun main() {
    for (t in longArrayOf(50, 20_000, 5_000_000)) {
        val aberta = kbs(buscadas(t, false)).agrupado()
        println("tabela ${t.agrupado()}: aberta $aberta KB")
        val limitada = kbs(buscadas(t, true)).agrupado()
        println("  limitada $limitada KB, mais=${t > MAXIMO}")
    }
}
```

```output
tabela 50: aberta 100 KB
  limitada 100 KB, mais=false
tabela 20.000: aberta 40.000 KB
  limitada 202 KB, mais=true
tabela 5.000.000: aberta 10.000.000 KB
  limitada 202 KB, mais=true
```

```notes
7 = "MAXIMO + 1: a linha extra só prova que há mais. Não é mostrada."
```

```php name=pagina.php
<?php

declare(strict_types=1);

const MAXIMO = 100;
const LINHA = 2_000; // bytes, ilustrativo

function buscadas(int $tabela, bool $limitado): int
{
    return $limitado ? min($tabela, MAXIMO + 1) : $tabela;
}

function kbs(int $linhas): string
{
    return number_format(intdiv($linhas * LINHA, 1000), 0, ',', '.');
}

foreach ([50, 20_000, 5_000_000] as $t) {
    printf("tabela %s: aberta %s KB\n",
        number_format($t, 0, ',', '.'), kbs(buscadas($t, false)));
    printf("  limitada %s KB, mais=%s\n",
        kbs(buscadas($t, true)), $t > MAXIMO ? 'true' : 'false');
}
```

```output
tabela 50: aberta 100 KB
  limitada 100 KB, mais=false
tabela 20.000: aberta 40.000 KB
  limitada 202 KB, mais=true
tabela 5.000.000: aberta 10.000.000 KB
  limitada 202 KB, mais=true
```

```notes
10 = "A linha extra só prova que há mais."
```


## trap-all-rows.java

{{quiz:c3-trap-1}}

## incident-export.log

{{quiz:c3-incident-1}}

# Indo além: a parte que os times pulam

- Backup que ninguém restaurou é esperança. Preparo para desastre é um simulado que mede tempo e dados perdidos.
- Dois números dão o quadro: RPO, quantos dados posso perder, e RTO, por quanto tempo posso ficar fora do ar.
- Monitoramento e documentação entram na revisão: todo page tem runbook e um dono que atende.

## idea.md

```md
# Pronto para o dia em que quebrar
- **RPO** (recovery point objective, objetivo de ponto de recuperação): quantos dados recentes o negócio aceita perder, medido em tempo. **RTO** (recovery time objective, objetivo de tempo de recuperação): por quanto tempo aceita ficar fora do ar.
- Backup noturno significa um RPO de até um dia. Se o negócio quer minutos, muda o desenho (replicação), não o horário.
- Backup só se prova com um **simulado de restauração**: restaure num lugar limpo, cronometre, confira os dados. O tempo medido é o seu RTO de verdade.
- Monitoramento na revisão: um alerta de sintoma para cada promessa ao usuário, e todo page com runbook e um dono que atende.
- Documentação na revisão: quem é dono do serviço, de que ele depende, como reverter, quem chamar. Mora junto do código e tem data de revisão.
```

```notes
3 = "Réplica e backup são ferramentas diferentes: a réplica copia o erro também."
```

## incident-drill.txt

{{quiz:c4-incident-1}}
