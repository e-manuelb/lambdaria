+++
title = "Hiring processes in Europe and the US"
npc = "Camille Moreau"
hello = [
  "Third floor. From here you can see New York and Berlin. Almost.",
  "Before any offer, know the map: stages, notice, visas, time zones.",
]
after = "Now ask for the offer in writing, year by year. Always."

[techniques.notice-period]
name = "Know your notice period"
desc = "Have your notice period ready on the first call: it sets the start date."

[techniques.total-comp-by-year]
name = "Total comp, year by year"
desc = "Compare base, bonus and stock per year, with vesting and cliff."

[techniques.line-up-offers]
name = "Line up the offers"
desc = "Start processes together and tell the other recruiters about the offer deadline, without names."
+++

# The map: screen, loop, committee

- The process is a recruiter screen, a tech screen, a loop of 4 to 5 interviews and, at big tech, a committee that decides without me.
- The committee reads written notes, so each interview must leave explicit signals: requirement, trade-off, measured result.
- "Senior" is a label: on the first call I ask which level, by internal name, I am being assessed for.

## ideia.md

```md
# Scout, trial, match, board
Like a club trial: a scout, a quick test, a watched match, then the board.
**Recruiter screen**, then **tech screen**, then a **loop** of 4 to 5 interviews.
The loop mixes coding, system design, behavioral and a deep dive.
At big tech a **committee** reads the notes and recommends hire **and level**. Some approve first and match you to a team later.
Who interviews you does not decide alone.
```

```notes
5 = "Written notes decide; what you did not say out loud does not exist in the debrief."
```

```panel
kind = "flow"
title = "Typical path"
steps = [
  "Recruiter screen",
  "Tech screen",
  ["Loop", "coding · design · behavioral · deep dive"],
  ["Debrief / committee", "without you: approves and sets the level"],
  "Team matching and offer",
]
```

```panel
kind = "table"
title = "What weighs most"
header = ["Company", "What weighs most"]
rows = [
  ["Big tech", "Long, standardized: algorithms and design at scale"],
  ["Scale-up", "Take-home or pair on production code"],
  ["Startup", "A few talks with a founder or CTO (Chief Technology Officer), decision in days"],
]
```

## recruiter-email.txt

{{quiz:c1-incident-1}}

# The first call: notice, visa, money, time zone

- Europe: weeks to months of notice set your start date. US: at-will.
- Visa: the truth plus a path (European office then L-1, or an employer of record).
- On salary I ask for the role's range; I never anchor on my current pay converted.
- Time zones use zone names (Europe/Berlin), never fixed offsets.

## ideia.md

```md
# Notice, visa, money
The US is a short-term rental; Europe is a 30-month lease with its own exit rules.
US: **at-will**, either side ends it anytime; two weeks is custom. Europe: notice by law and contract sets your start, so they ask on the first call.
**Visa**: a new H-1B from abroad is rare and uncertain. Realistic: a European office then L-1 (needs 1 year there), or remote via an **EOR** (Employer of Record). In Europe, the Blue Card.
Work authorization follows where you physically work.
**Money**: a low early number anchors the negotiation; ask for the role's range first.
```

```notes
4 = "Wage-level selection and a new fee are in court: check the current state; do not memorize numbers."
```

```panel
kind = "table"
title = "US vs Europe"
header = ["", "US", "Europe"]
rows = [
  ["Ending the contract", "Either side, no notice (at-will)", "Notice by law and contract"],
  ["Notice", "Two weeks by custom", "Weeks to months"],
  ["Trial period", "Set by the company", "Up to 6 months, as a rule"],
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
7 = "Use ZoneId, not ZoneOffset.ofHours(-3): their offset changes with daylight saving time, yours does not."
29 = "Notice counts in calendar months: plusMonths, not plusDays(90)."
```

```typescript name=overlap.ts
const SP = "America/Sao_Paulo";
const BERLIN = "Europe/Berlin";

// the Berlin team works 09:00-17:00 local time
function day(d: string) {
  const start = Temporal.PlainDateTime.from(`${d}T09:00`)
    .toZonedDateTime(BERLIN);
  const s = start.withTimeZone(SP).toPlainTime();
  const e = s.add({ hours: 8 });
  // you work 09:00-18:00 in Sao Paulo
  const overlap = e.hour - 9;
  const hm = { smallestUnit: "minute" } as const;
  console.log(`${d}: their day is ${s.toString(hm)}` +
    `-${e.toString(hm)} in SP, overlap ${overlap} h`);
}

day("2026-01-15"); // their winter
day("2026-07-15"); // their summer
// the contract says 3 months of notice
const resign = Temporal.PlainDate.from("2026-03-02");
const first = resign.add({ months: 3 });
console.log(`resign ${resign}, earliest start ${first}`);
```

```output
2026-01-15: their day is 05:00-13:00 in SP, overlap 4 h
2026-07-15: their day is 04:00-12:00 in SP, overlap 3 h
resign 2026-03-02, earliest start 2026-06-02
```

```notes
2 = "A named zone, not a fixed offset like `+01:00`: their offset moves with daylight saving time."
21 = "Calendar months, not 90 days."
```

```python name=overlap.py
from calendar import monthrange
from datetime import date, datetime, timedelta
from zoneinfo import ZoneInfo

SP = ZoneInfo("America/Sao_Paulo")
BERLIN = ZoneInfo("Europe/Berlin")


# the Berlin team works 09:00-17:00 local time
def day(d):
    start = datetime(d.year, d.month, d.day, 9, tzinfo=BERLIN)
    s = start.astimezone(SP)
    e = s + timedelta(hours=8)
    # you work 09:00-18:00 in Sao Paulo
    overlap = e.hour - 9
    print(f"{d}: their day is {s:%H:%M}-{e:%H:%M}"
          f" in SP, overlap {overlap} h")


def add_months(d, n):
    years, month = divmod(d.month - 1 + n, 12)
    year = d.year + years
    last = monthrange(year, month + 1)[1]
    return date(year, month + 1, min(d.day, last))


day(date(2026, 1, 15))  # their winter
day(date(2026, 7, 15))  # their summer
# the contract says 3 months of notice
resign = date(2026, 3, 2)
print(f"resign {resign}, earliest start {add_months(resign, 3)}")
```

```output
2026-01-15: their day is 05:00-13:00 in SP, overlap 4 h
2026-07-15: their day is 04:00-12:00 in SP, overlap 3 h
resign 2026-03-02, earliest start 2026-06-02
```

```notes
5 = "`ZoneInfo`, not a fixed offset: DST moves it."
21 = "Calendar months, not 90 days."
```

```go name=overlap.go
package main

import (
	"fmt"
	"time"
	_ "time/tzdata" // zones
)

var saoPaulo, _ = time.LoadLocation("America/Sao_Paulo")
var berlin, _ = time.LoadLocation("Europe/Berlin")

// Berlin: 09:00-17:00
func day(d time.Time) {
	start := time.Date(d.Year(), d.Month(), d.Day(),
		9, 0, 0, 0, berlin)
	s := start.In(saoPaulo)
	e := s.Add(8 * time.Hour)
	// you: 09:00-18:00
	overlap := e.Hour() - 9
	fmt.Printf("%s: their day is %s-%s in SP, overlap %d h\n",
		d.Format(time.DateOnly), s.Format("15:04"),
		e.Format("15:04"), overlap)
}

func date(y int, m time.Month, d int) time.Time {
	return time.Date(y, m, d, 0, 0, 0, 0, time.UTC)
}

func main() {
	day(date(2026, 1, 15)) // their winter
	day(date(2026, 7, 15)) // their summer
	// notice: 3 months
	resign := date(2026, 3, 2)
	fmt.Printf("resign %s, earliest start %s\n",
		resign.Format(time.DateOnly),
		resign.AddDate(0, 3, 0).Format(time.DateOnly))
}
```

```output
2026-01-15: their day is 05:00-13:00 in SP, overlap 4 h
2026-07-15: their day is 04:00-12:00 in SP, overlap 3 h
resign 2026-03-02, earliest start 2026-06-02
```

```notes
9 = "Named zone, not `time.FixedZone`: only their offset changes."
36 = "Calendar months, not 90 days."
```

```kotlin name=overlap.kt
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZonedDateTime

val SP: ZoneId = ZoneId.of("America/Sao_Paulo")
val BERLIN: ZoneId = ZoneId.of("Europe/Berlin")

// their day: 09:00-17:00
fun day(d: LocalDate) {
    val start = ZonedDateTime.of(d, LocalTime.of(9, 0), BERLIN)
    val s = start.withZoneSameInstant(SP).toLocalTime()
    val e = s.plusHours(8)
    // yours: 09:00-18:00
    val overlap = e.hour - 9
    println("$d: their day is $s-$e in SP, overlap $overlap h")
}

fun main() {
    day(LocalDate.of(2026, 1, 15)) // winter
    day(LocalDate.of(2026, 7, 15)) // summer
    // 3 months of notice
    val resign = LocalDate.of(2026, 3, 2)
    println("resign $resign, earliest start ${resign.plusMonths(3)}")
}
```

```output
2026-01-15: their day is 05:00-13:00 in SP, overlap 4 h
2026-07-15: their day is 04:00-12:00 in SP, overlap 3 h
resign 2026-03-02, earliest start 2026-06-02
```

```notes
7 = "`ZoneId` follows daylight saving."
24 = "Calendar months, not 90 days."
```

```cpp name=overlap.cpp
#include <chrono>
#include <cstdlib>
#include <ctime>
#include <print>

using std::chrono::year_month_day;

constexpr const char* SP = "America/Sao_Paulo";
constexpr const char* BERLIN = "Europe/Berlin";

// `hour`:00 local time of `zone` on day d, as an instant
std::time_t instant(const char* zone, year_month_day d, int hour) {
    setenv("TZ", zone, 1);
    tzset();
    std::tm t{};
    t.tm_year = static_cast<int>(d.year()) - 1900;
    t.tm_mon = static_cast<int>(static_cast<unsigned>(d.month())) - 1;
    t.tm_mday = static_cast<int>(static_cast<unsigned>(d.day()));
    t.tm_hour = hour;
    t.tm_isdst = -1;
    return std::mktime(&t);
}

// Berlin team works 09:00-17:00 local time
void day(year_month_day d) {
    const std::time_t start = instant(BERLIN, d, 9);
    setenv("TZ", SP, 1);
    tzset();
    std::tm sp{};
    localtime_r(&start, &sp);
    const int s = sp.tm_hour;
    const int e = s + 8;
    // you work 09:00-18:00 in Sao Paulo
    std::println("{}: their day is {:02}:00-{:02}:00 in SP, overlap {} h", d, s, e, e - 9);
}

int main() {
    day(std::chrono::year{2026} / 1 / 15); // winter
    day(std::chrono::year{2026} / 7 / 15); // summer
    // contract says 3 months of notice
    const year_month_day resign = std::chrono::year{2026} / 3 / 2;
    std::println("resign {}, earliest start {}", resign, resign + std::chrono::months{3});
}
```

```output
2026-01-15: their day is 05:00-13:00 in SP, overlap 4 h
2026-07-15: their day is 04:00-12:00 in SP, overlap 3 h
resign 2026-03-02, earliest start 2026-06-02
```

```notes
9 = "Zone names, not fixed offsets."
13 = "`zoned_time` is experimental here."
42 = "Nov 30 + 3 months is invalid: check `ok()`."
```

```panel
kind = "table"
title = "Their clock vs São Paulo"
caption = "Ask how many hours of overlap the role requires."
header = ["Place", "Their winter", "Their summer"]
rows = [
  ["New York", "2 h behind", "1 h behind"],
  ["San Francisco", "5 h behind", "4 h behind"],
  ["Lisbon / London", "3 h ahead", "4 h ahead"],
  ["Berlin / Amsterdam", "4 h ahead", "5 h ahead"],
]
```

# Reading an offer: total comp, year by year

- I compare offers by total compensation, year by year, never by base.
- RSUs vest on a schedule, usually 4 years, with a 1-year cliff: leave at month 11 and I get zero.
- The sign-on pays year one only, and without refresh grants pay drops in year 5.
- CLT, PJ and EOR change the math: compare full annual cost.

## ideia.md

```md
# Total comp, year by year
**Total compensation** = base + bonus + stock, year by year, for the first two years or the four of vesting.
**RSU** (Restricted Stock Units) of a public company is money delivered on a schedule, the **vesting**, usually 4 years.
**Cliff** of 1 year: leave at month 11 and you get zero; at 12 the first slice arrives at once.
The **sign-on** pays only year one. Without **refresh** grants, pay falls in year 5.
Ask for the offer in writing, year by year.
```

```notes
4 = "Example: 4,800 shares over 4 years. At 11 months, 0 shares. At 12, a quarter (1,200) at once."
```

```panel
kind = "table"
title = "Contract type"
caption = "PJ: talk to an accountant first."
header = ["Type", "What to weigh"]
rows = [
  ["CLT", "CLT (Consolidação das Leis do Trabalho): 13th salary, vacation, FGTS (Fundo de Garantia do Tempo de Serviço)"],
  ["PJ", "PJ (Pessoa Jurídica, contractor): vacation, health and pension come out of your pocket"],
  ["EOR", "Keeps local rights without the company opening a branch"],
  ["Local contract + relocation", "Local rules and taxes; check the relocation terms"],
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
8 = "Paid once; sometimes you pay it back if you leave before 1 year."
9 = "Without refresh, year 5 plunges: ask whether there is a refresh and how it is decided."
```

```typescript name=years.ts
type Offer = {
  name: string;
  base: number;
  signOn: number;
  grant: number; // 4-year package
};

// 4-year vesting, sign-on only in year 1
function year(o: Offer, y: number): number {
  return o.base
    + (y === 1 ? o.signOn : 0)
    + (y <= 4 ? o.grant / 4 : 0);
}

const offers: Offer[] = [
  { name: "A", base: 180_000, signOn: 0, grant: 0 },
  { name: "B", base: 160_000, signOn: 20_000,
    grant: 240_000 },
];
for (const o of offers) {
  const totals = [1, 2, 3, 4, 5].map((y) => year(o, y));
  console.log(`${o.name}: ${totals.join(" ")}`);
}
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
11 = "Paid once; sometimes you pay it back if you leave before 1 year."
12 = "Without refresh, year 5 plunges: ask whether there is a refresh and how it is decided."
```

```python name=years.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Offer:
    name: str
    base: int
    sign_on: int = 0
    grant: int = 0  # 4-year package

    # 4-year vesting, sign-on only in year 1
    def year(self, y):
        entry = self.sign_on if y == 1 else 0
        slice_ = self.grant // 4 if y <= 4 else 0
        return self.base + entry + slice_


offers = [Offer("A", 180_000),
          Offer("B", 160_000, 20_000, 240_000)]
for o in offers:
    print(f"{o.name}:", *(o.year(y) for y in range(1, 6)))
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
13 = "Paid once; sometimes you pay it back if you leave before 1 year."
14 = "Without refresh, year 5 plunges: ask whether there is a refresh and how it is decided."
```

```go name=years.go
package main

import "fmt"

type offer struct {
	name   string
	base   int
	signOn int
	grant  int // 4-year package
}

// 4-year vesting, sign-on only in year 1
func (o offer) year(y int) int {
	total := o.base
	if y == 1 {
		total += o.signOn
	}
	if y <= 4 {
		total += o.grant / 4
	}
	return total
}

func main() {
	offers := []offer{
		{"A", 180_000, 0, 0},
		{"B", 160_000, 20_000, 240_000},
	}
	for _, o := range offers {
		fmt.Print(o.name, ":")
		for y := 1; y <= 5; y++ {
			fmt.Print(" ", o.year(y))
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
15 = "Paid once; sometimes you pay it back if you leave before 1 year."
18 = "Without refresh, year 5 plunges: ask whether there is a refresh and how it is decided."
```

```kotlin name=years.kt
data class Offer(val name: String, val base: Int,
                 val signOn: Int = 0, val grant: Int = 0) {
    // 4-year vesting, sign-on only in year 1
    fun year(y: Int) = base +
        (if (y == 1) signOn else 0) +
        (if (y <= 4) grant / 4 else 0)
}

fun main() {
    val offers = listOf(Offer("A", 180_000),
        Offer("B", 160_000, 20_000, 240_000))
    for (offer in offers) {
        val years = (1..5).joinToString(" ") { offer.year(it).toString() }
        println("${offer.name}: $years")
    }
}
```

```output
A: 180000 180000 180000 180000 180000
B: 240000 220000 220000 220000 160000
```

```notes
5 = "Paid once; sometimes you pay it back if you leave before 1 year."
6 = "Without refresh, year 5 plunges: ask whether there is a refresh and how it is decided."
```

```cpp name=years.cpp
#include <print>
#include <string>
#include <vector>

struct Offer {
    std::string name;
    int base;
    int sign_on;
    int grant;
};

// 4-year vesting, sign-on only in year 1
constexpr int year(const Offer& o, int y) {
    return o.base                        // every year
           + (y == 1 ? o.sign_on : 0)    // once
           + (y <= 4 ? o.grant / 4 : 0); // up to year 4
}

int main() {
    const std::vector<Offer> offers{{"A", 180'000, 0, 0}, {"B", 160'000, 20'000, 240'000}};
    for (const auto& o : offers) {
        std::print("{}:", o.name);
        for (int y = 1; y <= 5; ++y) {
            std::print(" {}", year(o, y));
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
15 = "Paid once; sometimes you pay it back if you leave before 1 year."
16 = "Without a refresh year 5 drops: ask whether there is one and how it is decided."
```

```panel
kind = "bars"
title = "Offer B, year 1"
unit = "k"
stacked = true
items = [
  { label = "base", value = 160.0, color = "tipo", text = "160k" },
  { label = "sign-on", value = 20.0, color = "fn", text = "20k" },
  { label = "stock", value = 60.0, color = "ok", text = "60k" },
]
```

```panel
kind = "bars"
title = "Offer B, year 5"
caption = "The package ends: B falls below A in year 5."
unit = "k"
stacked = true
items = [
  { label = "base", value = 160.0, color = "tipo", text = "160k" },
  { label = "sign-on", value = 0.0, color = "fn", text = "0" },
  { label = "stock", value = 0.0, color = "ok", text = "0" },
]
```

# Deadlines and negotiation

- Big tech processes take weeks, so I start them all together for the offers to arrive together.
- With a deadline I tell the others it exists, its date and my stage, without names, and never bluff or hide it.
- Base is the least flexible part; sign-on, stock and level move more, and level is the biggest lever.

## ideia.md

```md
# Start together, tell the date
Start all processes together: the offers then arrive close in time.
With an offer in hand: say it exists, the deadline and your stage, **without names**, and ask them to speed up.
Never bluff an offer, never hide the deadline.
**Base** is rigid, tied to the level band. **Sign-on** covers year 1, **stock** the next years, and the **level** is the biggest lever.
```

```notes
4 = "The recruiter may ask for details of the offer. A caught bluff ends trust, and sometimes the process."
```

## calendar.txt

{{quiz:c4-incident-1}}

## recruiter-reply.txt

{{quiz:c4-incident-2}}

# Deeper: what the interviewer digs into

- An option is not a share: it is the right to buy at the strike, and only pays with the stock above it and liquidity.
- Across countries I compare net after tax against cost of living, not gross.
- The background check compares titles and dates, so I use titles I can prove.

## equity.md

```md
# RSU or option?
An **RSU** is a share delivered on a schedule.
A **stock option** is the right to buy at the **strike**. It pays only with the stock above the strike and with liquidity: a sale or an **IPO** (Initial Public Offering).
Exercising costs money. A 90-day window after you leave may force you to pay or lose what you earned.
Ask on shares: schedule after the cliff, refresh and how it is decided, number of shares. On options: strike, last valuation, exercise window.
Across countries compare net vs cost of living. Netherlands: 30% ruling (27% from 2027). Portugal: IFICI, the regime that replaced the old NHR, flat 20%. Confirm eligibility with an accountant.
```

```notes
3 = "Comparing the advertised value of options with public-company RSUs as if they were equal is the classic mistake."
```

```panel
kind = "table"
title = "RSU x Option"
header = ["", "RSU", "Option"]
rows = [
  ["What it is", "Shares delivered", "Right to buy at the strike"],
  ["Worth money when", "It vests", "Stock above strike and liquidity"],
  ["Cost to exercise", "None", "Strike times shares, plus tax"],
]
```

## background-check.txt

{{quiz:c5-incident-1}}
