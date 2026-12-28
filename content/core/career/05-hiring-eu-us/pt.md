+++
title = "Processos na Europa e nos EUA"
npc = "Camille Moreau"
hello = [
  "Terceiro andar. Daqui dá para ver Nova York e Berlim. Quase.",
  "Antes de qualquer oferta, conheça o mapa: etapas, aviso, visto e fuso.",
]
after = "Agora peça a oferta por escrito, ano a ano. Sempre."

[techniques.notice-period]
name = "Saber o aviso prévio"
desc = "Tenha o aviso prévio pronto na primeira ligação: ele define o início."

[techniques.total-comp-by-year]
name = "Total ano a ano"
desc = "Compare base, bônus e ações por ano, com vesting e cliff."

[techniques.line-up-offers]
name = "Alinhar as ofertas"
desc = "Comece os processos juntos e conte aos outros recrutadores o prazo da oferta, sem nomes."
+++

# O mapa: triagem, loop e comitê

- O processo é recruiter screen, tech screen, um loop de 4 a 5 entrevistas e, nas big techs, um comitê que decide sem mim.
- O comitê lê notas escritas, então cada entrevista precisa deixar sinais explícitos: requisito, trade-off, resultado medido.
- "Senior" é rótulo: no 1º contato pergunto para qual nível, pelo nome interno, estou sendo avaliado.

## ideia.md

```md
# Olheiro, peneira, jogo-treino, diretoria
Como a seleção de um clube: olheiro, peneira, jogo-treino e a diretoria.
**Recruiter screen**, depois **tech screen**, depois um **loop** de 4 a 5 entrevistas.
O loop mistura coding, system design, behavioral e um deep dive.
Nas big techs, um **comitê** lê as notas e recomenda contratar **e o nível**. Algumas aprovam antes e fazem team matching depois.
Quem entrevista não decide sozinho.
```

```notes
5 = "Notas escritas decidem; o que você não disse em voz alta não existe no debrief."
```

```panel
kind = "flow"
title = "Caminho típico"
steps = [
  "Recruiter screen",
  "Tech screen",
  ["Loop", "coding · design · behavioral · deep dive"],
  ["Debrief / comitê", "sem você: aprova e define o nível"],
  "Team matching e oferta",
]
```

```panel
kind = "table"
title = "O que mais pesa"
header = ["Empresa", "O que mais pesa"]
rows = [
  ["Big tech", "Longo e padronizado: algoritmo e design em escala"],
  ["Scale-up", "Take-home ou pair com código de produção"],
  ["Startup", "Poucas conversas com fundador ou CTO (Chief Technology Officer, Diretor de Tecnologia), decisão em dias"],
]
```

## recruiter-email.txt

{{quiz:c1-incident-1}}

# A primeira ligação: aviso, visto, dinheiro e fuso

- Europa: semanas a meses de aviso definem o início. EUA: at-will.
- Visto: a verdade e um caminho (escritório europeu e depois L-1, ou employer of record).
- No salário peço a faixa da vaga; nunca ancoro no meu salário atual convertido.
- Fuso usa zona (Europe/Berlin), nunca offset fixo.

## ideia.md

```md
# Aviso, visto, dinheiro
Os EUA são aluguel por temporada; a Europa é contrato de 30 meses, com regras próprias de saída.
EUA: **at-will**, qualquer lado encerra quando quiser; duas semanas é costume. Europa: o aviso por lei e contrato define o início, por isso perguntam na 1ª ligação.
**Visto**: um H-1B novo para quem mora fora é raro e incerto. Realista: escritório europeu e depois L-1 (exige 1 ano na empresa), ou remoto via **EOR** (Employer of Record, empregador registrado). Na Europa, o Blue Card.
A autorização segue onde você trabalha fisicamente.
**Dinheiro**: um número baixo dito cedo ancora a negociação. O comum é pedir antes a faixa da vaga.
```

```notes
4 = "Seleção por nível de salário e taxa nova em disputa judicial: confira a situação na época; não decore números."
```

```panel
kind = "table"
title = "EUA x Europa"
header = ["", "EUA", "Europa"]
rows = [
  ["Encerrar o contrato", "Qualquer lado, sem aviso (at-will)", "Aviso por lei e contrato"],
  ["Aviso", "Duas semanas por costume", "Semanas a meses"],
  ["Experiência", "Definida pela empresa", "Até 6 meses, em regra"],
]
```

## screen-call.txt

{{quiz:c2-incident-1}}

## Overlap.java

```java
import java.time.*;

public class Overlap {
    static final ZoneId SP =
        ZoneId.of("America/Sao_Paulo");
    static final ZoneId BERLIN =
        ZoneId.of("Europe/Berlin");

    // Berlin team works 09:00-17:00 local time
    static void day(LocalDate d) {
        var start = ZonedDateTime.of(d,
            LocalTime.of(9, 0), BERLIN);
        LocalTime s = start.withZoneSameInstant(SP)
            .toLocalTime();
        LocalTime e = s.plusHours(8);
        // you work 09:00-18:00 in Sao Paulo
        int overlap = e.getHour() - 9;
        System.out.println(d + ": their day is "
            + s + "-" + e + " in SP, overlap "
            + overlap + " h");
    }

    public static void main(String[] args) {
        day(LocalDate.of(2026, 1, 15));   // winter
        day(LocalDate.of(2026, 7, 15));   // summer
        // contract says 3 months of notice
        LocalDate resign = LocalDate.of(2026, 3, 2);
        System.out.println("resign " + resign
            + ", earliest start " + resign.plusMonths(3));
    }
}
```

```output
2026-01-15: their day is 05:00-13:00 in SP, overlap 4 h
2026-07-15: their day is 04:00-12:00 in SP, overlap 3 h
resign 2026-03-02, earliest start 2026-06-02
```

```notes
7 = "Use ZoneId, não ZoneOffset.ofHours(-3): o offset deles muda com o horário de verão, o seu não."
29 = "Aviso conta em meses de calendário: plusMonths, não plusDays(90)."
```

```typescript name=sobreposicao.ts
const SP = "America/Sao_Paulo";
const BERLIM = "Europe/Berlin";

// o time de Berlim trabalha das 09:00 às 17:00 de lá
function dia(d: string) {
  const inicio = Temporal.PlainDateTime.from(`${d}T09:00`)
    .toZonedDateTime(BERLIM);
  const s = inicio.withTimeZone(SP).toPlainTime();
  const e = s.add({ hours: 8 });
  // você trabalha das 09:00 às 18:00 em São Paulo
  const comum = e.hour - 9;
  const hm = { smallestUnit: "minute" } as const;
  console.log(`${d}: o dia deles é ${s.toString(hm)}` +
    `-${e.toString(hm)} em SP, sobreposição ${comum} h`);
}

dia("2026-01-15"); // inverno de lá
dia("2026-07-15"); // verão de lá
// o contrato pede 3 meses de aviso
const aviso = Temporal.PlainDate.from("2026-03-02");
const primeiro = aviso.add({ months: 3 });
console.log(`demissão ${aviso}, início mais cedo ${primeiro}`);
```

```output
2026-01-15: o dia deles é 05:00-13:00 em SP, sobreposição 4 h
2026-07-15: o dia deles é 04:00-12:00 em SP, sobreposição 3 h
demissão 2026-03-02, início mais cedo 2026-06-02
```

```notes
2 = "Zona nomeada, não offset fixo: o deles muda no verão."
21 = "Meses de calendário, não 90 dias."
```

```python name=sobreposicao.py
from calendar import monthrange
from datetime import date, datetime, timedelta
from zoneinfo import ZoneInfo

SP = ZoneInfo("America/Sao_Paulo")
BERLIM = ZoneInfo("Europe/Berlin")


# o time de Berlim trabalha das 09:00 às 17:00 de lá
def dia(d):
    inicio = datetime(d.year, d.month, d.day, 9, tzinfo=BERLIM)
    s = inicio.astimezone(SP)
    e = s + timedelta(hours=8)
    # você trabalha das 09:00 às 18:00 em São Paulo
    comum = e.hour - 9
    print(f"{d}: o dia deles é {s:%H:%M}-{e:%H:%M}"
          f" em SP, sobreposição {comum} h")


def somar_meses(d, n):
    anos, mes = divmod(d.month - 1 + n, 12)
    ano = d.year + anos
    ultimo = monthrange(ano, mes + 1)[1]
    return date(ano, mes + 1, min(d.day, ultimo))


dia(date(2026, 1, 15))  # inverno de lá
dia(date(2026, 7, 15))  # verão de lá
# o contrato pede 3 meses de aviso
aviso = date(2026, 3, 2)
print(f"demissão {aviso}, início mais cedo {somar_meses(aviso, 3)}")
```

```output
2026-01-15: o dia deles é 05:00-13:00 em SP, sobreposição 4 h
2026-07-15: o dia deles é 04:00-12:00 em SP, sobreposição 3 h
demissão 2026-03-02, início mais cedo 2026-06-02
```

```notes
5 = "`ZoneInfo`, não offset fixo: há horário de verão."
21 = "Meses de calendário, não 90 dias."
```

```go name=sobreposicao.go
package main

import (
	"fmt"
	"time"
	_ "time/tzdata" // fusos
)

var saoPaulo, _ = time.LoadLocation("America/Sao_Paulo")
var berlin, _ = time.LoadLocation("Europe/Berlin")

// Berlim: 09:00-17:00
func dia(d time.Time) {
	inicio := time.Date(d.Year(), d.Month(), d.Day(),
		9, 0, 0, 0, berlin)
	s := inicio.In(saoPaulo)
	e := s.Add(8 * time.Hour)
	// você: 09:00-18:00
	comum := e.Hour() - 9
	fmt.Printf("%s: their day is %s-%s in SP, overlap %d h\n",
		d.Format(time.DateOnly), s.Format("15:04"),
		e.Format("15:04"), comum)
}

func data(y int, m time.Month, d int) time.Time {
	return time.Date(y, m, d, 0, 0, 0, 0, time.UTC)
}

func main() {
	dia(data(2026, 1, 15)) // inverno deles
	dia(data(2026, 7, 15)) // verão deles
	// aviso: 3 meses
	saida := data(2026, 3, 2)
	fmt.Printf("resign %s, earliest start %s\n",
		saida.Format(time.DateOnly),
		saida.AddDate(0, 3, 0).Format(time.DateOnly))
}
```

```output
2026-01-15: their day is 05:00-13:00 in SP, overlap 4 h
2026-07-15: their day is 04:00-12:00 in SP, overlap 3 h
resign 2026-03-02, earliest start 2026-06-02
```

```notes
9 = "Zona com nome, não `time.FixedZone`: só o offset deles muda."
36 = "Meses de calendário, não 90 dias."
```

```kotlin name=sobreposicao.kt
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZonedDateTime

val SP: ZoneId = ZoneId.of("America/Sao_Paulo")
val BERLIM: ZoneId = ZoneId.of("Europe/Berlin")

// dia deles: 09:00-17:00
fun dia(d: LocalDate) {
    val inicio = ZonedDateTime.of(d, LocalTime.of(9, 0), BERLIM)
    val s = inicio.withZoneSameInstant(SP).toLocalTime()
    val e = s.plusHours(8)
    // o seu: 09:00-18:00
    val comum = e.hour - 9
    println("$d: o dia deles é $s-$e em SP, sobreposição $comum h")
}

fun main() {
    dia(LocalDate.of(2026, 1, 15)) // inverno de lá
    dia(LocalDate.of(2026, 7, 15)) // verão de lá
    // 3 meses de aviso
    val aviso = LocalDate.of(2026, 3, 2)
    println("saída $aviso, início ${aviso.plusMonths(3)}")
}
```

```output
2026-01-15: o dia deles é 05:00-13:00 em SP, sobreposição 4 h
2026-07-15: o dia deles é 04:00-12:00 em SP, sobreposição 3 h
saída 2026-03-02, início 2026-06-02
```

```notes
7 = "`ZoneId` segue o horário de verão."
24 = "Meses de calendário, não 90 dias."
```

```cpp name=sobreposicao.cpp
#include <chrono>
#include <cstdlib>
#include <ctime>
#include <print>

using std::chrono::year_month_day;

constexpr const char* SP = "America/Sao_Paulo";
constexpr const char* BERLIN = "Europe/Berlin";

// a hora local de `zona` às `hora`:00 do dia d, como um instante
std::time_t instante(const char* zona, year_month_day d, int hora) {
    setenv("TZ", zona, 1);
    tzset();
    std::tm t{};
    t.tm_year = static_cast<int>(d.year()) - 1900;
    t.tm_mon = static_cast<int>(static_cast<unsigned>(d.month())) - 1;
    t.tm_mday = static_cast<int>(static_cast<unsigned>(d.day()));
    t.tm_hour = hora;
    t.tm_isdst = -1;
    return std::mktime(&t);
}

// o time de Berlim trabalha das 09:00 às 17:00 locais
void dia(year_month_day d) {
    const std::time_t comeco = instante(BERLIN, d, 9);
    setenv("TZ", SP, 1);
    tzset();
    std::tm sp{};
    localtime_r(&comeco, &sp);
    const int s = sp.tm_hour;
    const int e = s + 8;
    // você trabalha das 09:00 às 18:00 em São Paulo
    std::println("{}: o dia deles é {:02}:00-{:02}:00 em SP, sobreposição {} h", d, s, e, e - 9);
}

int main() {
    dia(std::chrono::year{2026} / 1 / 15); // inverno
    dia(std::chrono::year{2026} / 7 / 15); // verão
    // o contrato pede 3 meses de aviso
    const year_month_day saida = std::chrono::year{2026} / 3 / 2;
    std::println("aviso {}, primeiro dia possível {}", saida, saida + std::chrono::months{3});
}
```

```output
2026-01-15: o dia deles é 05:00-13:00 em SP, sobreposição 4 h
2026-07-15: o dia deles é 04:00-12:00 em SP, sobreposição 3 h
aviso 2026-03-02, primeiro dia possível 2026-06-02
```

```notes
9 = "Nome do fuso, não offset fixo."
13 = "`zoned_time` é experimental aqui."
42 = "30/11 + 3 meses não existe: cheque `ok()`."
```

```panel
kind = "table"
title = "O relógio deles contra São Paulo"
caption = "Pergunte quantas horas de sobreposição a vaga exige."
header = ["Lugar", "Inverno deles", "Verão deles"]
rows = [
  ["Nova York", "2 h atrás", "1 h atrás"],
  ["São Francisco", "5 h atrás", "4 h atrás"],
  ["Lisboa / Londres", "3 h à frente", "4 h à frente"],
  ["Berlim / Amsterdã", "4 h à frente", "5 h à frente"],
]
```

# Ler uma oferta: total, ano a ano

- Comparo ofertas pela remuneração total, ano a ano, nunca pela base.
- RSUs são entregues num calendário, em geral 4 anos, com cliff de 1 ano: saio no mês 11 e recebo zero.
- O sign-on paga só o ano 1, e sem refresh grants a remuneração cai no ano 5.
- CLT, PJ e EOR mudam a conta: comparo pelo custo anual completo.

## ideia.md

```md
# Total, ano a ano
**Remuneração total** = base + bônus + ações, ano a ano, nos dois primeiros anos ou nos quatro do vesting.
**RSU** (Restricted Stock Units, ações restritas) de empresa aberta é dinheiro entregue num calendário, o **vesting**, em geral 4 anos.
**Cliff** de 1 ano: sair com 11 meses dá zero; aos 12 entra a 1ª parcela de uma vez.
O **sign-on** paga só o ano 1. Sem **refresh** grants, a remuneração cai no ano 5.
Peça a oferta por escrito, ano a ano.
```

```notes
4 = "Exemplo: 4.800 ações em 4 anos. Com 11 meses, 0 ação. Aos 12, um quarto (1.200) de uma vez."
```

```panel
kind = "table"
title = "Modalidade"
caption = "PJ: fale com um contador antes."
header = ["Tipo", "O que pesar"]
rows = [
  ["CLT", "CLT (Consolidação das Leis do Trabalho): 13º, férias e FGTS (Fundo de Garantia do Tempo de Serviço)"],
  ["PJ", "PJ (Pessoa Jurídica, contractor): férias, saúde e previdência saem do seu bolso"],
  ["EOR", "Mantém os direitos locais sem a empresa abrir filial"],
  ["Contrato local + relocation", "Regras e impostos locais; confira os termos da mudança"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Years.java

```java
public class Years {
    record Offer(String name, int base,
                 int signOn, int grant) {}

    // 4-year vesting, sign-on only in year 1
    static int year(Offer o, int y) {
        return o.base()
            + (y == 1 ? o.signOn() : 0)
            + (y <= 4 ? o.grant() / 4 : 0);
    }

    public static void main(String[] args) {
        var a = new Offer("A", 180_000, 0, 0);
        var b = new Offer("B", 160_000, 20_000, 240_000);
        for (var o : new Offer[] {a, b}) {
            System.out.print(o.name() + ":");
            for (int y = 1; y <= 5; y++)
                System.out.print(" " + year(o, y));
            System.out.println();
        }
    }
}
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
8 = "Paga uma vez; às vezes devolve se sair antes de 1 ano."
9 = "Sem refresh o 5º ano despenca: pergunte se há refresh e como é decidido."
```

```typescript name=anos.ts
type Oferta = {
  nome: string;
  base: number;
  bonusEntrada: number;
  acoes: number; // pacote de 4 anos
};

// vesting de 4 anos, bônus de entrada só no ano 1
function ano(o: Oferta, y: number): number {
  return o.base
    + (y === 1 ? o.bonusEntrada : 0)
    + (y <= 4 ? o.acoes / 4 : 0);
}

const ofertas: Oferta[] = [
  { nome: "A", base: 180_000, bonusEntrada: 0, acoes: 0 },
  { nome: "B", base: 160_000, bonusEntrada: 20_000,
    acoes: 240_000 },
];
for (const o of ofertas) {
  const totais = [1, 2, 3, 4, 5].map((y) => ano(o, y));
  console.log(`${o.nome}: ${totais.join(" ")}`);
}
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
11 = "Pago uma vez; às vezes você devolve se sair antes de 1 ano."
12 = "Sem refresh, o ano 5 despenca: pergunte se há refresh e como é decidido."
```

```python name=anos.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Oferta:
    nome: str
    base: int
    bonus_entrada: int = 0
    acoes: int = 0  # pacote de 4 anos

    # vesting de 4 anos, bônus de entrada só no ano 1
    def ano(self, y):
        entrada = self.bonus_entrada if y == 1 else 0
        parcela = self.acoes // 4 if y <= 4 else 0
        return self.base + entrada + parcela


ofertas = [Oferta("A", 180_000),
           Oferta("B", 160_000, 20_000, 240_000)]
for o in ofertas:
    print(f"{o.nome}:", *(o.ano(y) for y in range(1, 6)))
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
13 = "Pago uma vez; às vezes você devolve se sair antes de 1 ano."
14 = "Sem refresh, o ano 5 despenca: pergunte se há refresh e como é decidido."
```

```go name=anos.go
package main

import "fmt"

type oferta struct {
	nome  string
	base  int
	bonus int
	acoes int // pacote de 4 anos
}

// vesting de 4 anos, bônus de entrada só no ano 1
func (o oferta) ano(y int) int {
	soma := o.base
	if y == 1 {
		soma += o.bonus
	}
	if y <= 4 {
		soma += o.acoes / 4
	}
	return soma
}

func main() {
	ofertas := []oferta{
		{"A", 180_000, 0, 0},
		{"B", 160_000, 20_000, 240_000},
	}
	for _, o := range ofertas {
		fmt.Print(o.nome, ":")
		for y := 1; y <= 5; y++ {
			fmt.Print(" ", o.ano(y))
		}
		fmt.Println()
	}
}
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
15 = "Paga uma vez; às vezes devolve se sair antes de 1 ano."
18 = "Sem refresh o 5º ano despenca: pergunte se há refresh e como é decidido."
```

```kotlin name=anos.kt
data class Oferta(val nome: String, val base: Int,
                  val bonusEntrada: Int = 0, val acoes: Int = 0) {
    // vesting de 4 anos, bônus de entrada só no ano 1
    fun ano(y: Int) = base +
        (if (y == 1) bonusEntrada else 0) +
        (if (y <= 4) acoes / 4 else 0)
}

fun main() {
    val ofertas = listOf(Oferta("A", 180_000),
        Oferta("B", 160_000, 20_000, 240_000))
    for (oferta in ofertas) {
        val anos = (1..5).joinToString(" ") { oferta.ano(it).toString() }
        println("${oferta.nome}: $anos")
    }
}
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
5 = "Paga uma vez; às vezes você devolve se sair antes de 1 ano."
6 = "Sem refresh o 5º ano despenca: pergunte se há refresh e como é decidido."
```

```cpp name=anos.cpp
#include <print>
#include <string>
#include <vector>

struct Proposta {
    std::string nome;
    int base;
    int bonus_entrada;
    int acoes;
};

// vesting de 4 anos, bônus de entrada só no ano 1
constexpr int no_ano(const Proposta& o, int ano) {
    return o.base                             // todo ano
           + (ano == 1 ? o.bonus_entrada : 0) // uma vez
           + (ano <= 4 ? o.acoes / 4 : 0);    // até o 4º ano
}

int main() {
    const std::vector<Proposta> propostas{{"A", 180'000, 0, 0}, {"B", 160'000, 20'000, 240'000}};
    for (const auto& o : propostas) {
        std::print("{}:", o.nome);
        for (int ano = 1; ano <= 5; ++ano) {
            std::print(" {}", no_ano(o, ano));
        }
        std::println();
    }
}
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
15 = "Paga uma vez; às vezes devolve se sair antes de 1 ano."
16 = "Sem refresh o 5º ano despenca: pergunte se há refresh e como é decidido."
```

```panel
kind = "bars"
title = "Oferta B, ano 1"
unit = "k"
stacked = true
items = [
  { label = "base", value = 160.0, color = "tipo", text = "160k" },
  { label = "sign-on", value = 20.0, color = "fn", text = "20k" },
  { label = "ações", value = 60.0, color = "ok", text = "60k" },
]
```

```panel
kind = "bars"
title = "Oferta B, ano 5"
caption = "O pacote acabou: B cai abaixo de A no ano 5."
unit = "k"
stacked = true
items = [
  { label = "base", value = 160.0, color = "tipo", text = "160k" },
  { label = "sign-on", value = 0.0, color = "fn", text = "0" },
  { label = "ações", value = 0.0, color = "ok", text = "0" },
]
```

# Prazos e negociação

- Processos de big tech levam semanas, então começo todos juntos para as ofertas chegarem juntas.
- Com um prazo, conto às outras empresas que existe, a data e a minha fase, sem nomes, e nunca blefo nem escondo.
- A base é a parte menos flexível; sign-on, ações e nível mexem mais, e o nível é a maior alavanca.

## ideia.md

```md
# Comece junto, conte o prazo
Comece todos os processos juntos: as ofertas chegam próximas no tempo.
Com uma oferta na mão: diga que existe, o prazo e a sua fase, **sem nomes**, e peça para adiantar etapas.
Nunca blefe uma oferta, nunca esconda o prazo.
A **base** é rígida, presa à faixa do nível. O **sign-on** cobre o ano 1, as **ações** os seguintes, e o **nível** é a maior alavanca.
```

```notes
4 = "O recrutador pode pedir detalhes da oferta; blefe descoberto encerra a confiança e às vezes o processo."
```

## calendar.txt

{{quiz:c4-incident-1}}

## recruiter-reply.txt

{{quiz:c4-incident-2}}

# Mais fundo: o que o entrevistador cava

- Opção não é ação: é o direito de comprar pelo strike, e só paga com a ação acima dele e com liquidez.
- Entre países comparo o líquido depois do imposto contra o custo de vida, não o bruto.
- O background check compara títulos e datas, então uso títulos que consigo provar.

## equity.md

```md
# RSU ou opção?
Uma **RSU** é ação entregue num calendário.
Uma **opção de compra** é o direito de comprar pelo **strike**. Só vale com a ação acima do strike e com liquidez: venda ou **IPO** (Initial Public Offering, oferta pública inicial).
Exercer custa dinheiro. Uma janela de 90 dias depois de sair pode obrigar a pagar para não perder o que já ganhou.
Pergunte sobre ações: calendário depois do cliff, refresh e como é decidido, quantidade. Sobre opções: strike, último valuation e janela de exercício.
Entre países compare líquido e custo de vida. Holanda: 30% ruling (27% a partir de 2027). Portugal: IFICI, o regime que substituiu o antigo NHR, 20% fixo. Confirme a elegibilidade com um contador.
```

```notes
3 = "Comparar o valor anunciado de opções com RSU de empresa aberta como se fossem iguais é o erro clássico."
```

```panel
kind = "table"
title = "RSU x Option"
header = ["", "RSU", "Opção"]
rows = [
  ["O que é", "Ações entregues", "Direito de comprar pelo strike"],
  ["Vale dinheiro quando", "É entregue", "Ação acima do strike e liquidez"],
  ["Custo para exercer", "Nenhum", "Strike vezes ações, mais imposto"],
]
```

## background-check.txt

{{quiz:c5-incident-1}}
