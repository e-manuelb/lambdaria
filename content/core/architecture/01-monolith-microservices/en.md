+++
title = "Monolith, SOA and microservices"
npc = "Bridge Builder Eleutério"
hello = [
  "Every bridge I raise is one more thing that can fall.",
  "Before you ask for a new bridge, tell me: who looks after the island on the other side?",
]
after = "A good bridge connects teams, not tables. And you raise them one at a time."

[techniques.serial-multiplies]
name = "Series multiplies"
desc = "Synchronous dependencies in series multiply availability; parallel only shortens latency, and replicas are what make up for the chain."

[techniques.team-boundary]
name = "Team boundary"
desc = "The service follows the team and domain boundary, with its own database; a boundary that cuts a team or splits a table becomes a distributed monolith."

[techniques.strangler-fig]
name = "Strangler fig"
desc = "A facade diverts one capability at a time to the new service, and the rest stays in the monolith; going back means deleting the route."
+++

# Every bridge has a cost

- A monolith is one unit of deploy: calling another part is calling a method, and one transaction covers everything.
- Each boundary trades nanoseconds for network: in series latency adds up and availability multiplies. 3 at 99.9% give 99.7%: ~130 min down per month against 43.
- Parallel only shortens latency. A replica makes up for the chain, or taking the dependency off the synchronous path.
- @Transactional does not cross the network: what the other service has already confirmed, the rollback does not undo.

## ideia.md

```md
# Every bridge has a cost
- **Monolith**: one artifact, one process, one database. Calling another part is calling a method, and one **ACID** (Atomicity, Consistency, Isolation, Durability) transaction covers everything.
- **Microservices**: each island with its own database and transaction, talking over the network, usually by **HTTP** (Hypertext Transfer Protocol).
- Each boundary trades a nanosecond method call for a network call, slower and able to fail.
- **In series**, latencies add up and availabilities **multiply**. **In parallel**, the latency is that of the slowest, but availability keeps multiplying.
- The question is which set of problems the company prefers: coupled code, or network, data and operations.
```

```notes
4 = "Measured on the page: method ~137 ns, HTTP on localhost ~192 µs, about 1,400x, no real network."
```

```panel
kind = "table"
title = "Three styles"
header = ["Style", "Deploy", "Communication", "Data"]
rows = [
  ["Monolith", "one unit", "method call", "one database, a single transaction"],
  ["Modular monolith", "one unit", "the module's public interface, internal events", "one database, tables per module"],
  ["Microservices", "one per service", "HTTP, events", "one database per service"],
]
```

## Availability.java

```java
import java.util.Locale;

public class Availability {
    static final double MIN_MONTH = 30 * 24 * 60;

    // in series: only works if ALL of them work
    static double series(double... parts) {
        double a = 1;
        for (double p : parts) a *= p;
        return a;
    }

    static void show(String name, double a) {
        System.out.printf(Locale.US,
            "%-13s %8.4f%% %6.1f min/month down%n",
            name, a * 100, (1 - a) * MIN_MONTH);
    }

    public static void main(String[] args) {
        double s = 0.999;
        show("monolith", s);
        show("3 in series", series(s, s, s));
        show("6 in series", series(s, s, s, s, s, s));
        double par = 1 - Math.pow(1 - s, 2);
        show("3 w/ replica", series(par, par, par));

        // latency: series adds up, parallel is the worst one
        int ord = 12, inv = 18, pay = 25;
        System.out.println("series:   "
            + (ord + inv + pay) + " ms");
        System.out.println("parallel: "
            + (ord + Math.max(inv, pay)) + " ms");
    }
}
```

```output
monolith       99.9000%   43.2 min/month down
3 in series    99.7003%  129.5 min/month down
6 in series    99.4015%  258.6 min/month down
3 w/ replica   99.9997%    0.1 min/month down
series:   55 ms
parallel: 37 ms
```

```notes
24 = "Two replicas only go down together if both fail. Assumes independent failures: replicas in one zone or with the same bug go down together."
```

```kotlin name=availability.kt
import java.util.Locale

const val MIN_MONTH = 30 * 24 * 60.0

// in series: only works if ALL of them work
fun series(vararg parts: Double): Double =
    parts.fold(1.0) { a, p -> a * p }

fun show(name: String, a: Double) {
    println("%-13s %8.4f%% %6.1f min/month down".format(
        Locale.US, name, a * 100, (1 - a) * MIN_MONTH))
}

fun main() {
    val s = 0.999
    show("monolith", s)
    show("3 in series", series(s, s, s))
    show("6 in series", series(s, s, s, s, s, s))
    val par = 1 - (1 - s) * (1 - s)
    show("3 w/ replica", series(par, par, par))

    // latency: series adds up, parallel is the worst one
    val order = 12
    val inventory = 18
    val payment = 25
    println("series:   ${order + inventory + payment} ms")
    println("parallel: ${order + maxOf(inventory, payment)} ms")
}
```

```output
monolith       99.9000%   43.2 min/month down
3 in series    99.7003%  129.5 min/month down
6 in series    99.4015%  258.6 min/month down
3 w/ replica   99.9997%    0.1 min/month down
series:   55 ms
parallel: 37 ms
```

```notes
19 = "Two replicas only go down together if both fail. This assumes independent failures: replicas in the same zone or with the same bug fall together."
```

```python name=availability.py
import math

MIN_MONTH = 30 * 24 * 60


# in series: works only if ALL of them work
def series(*parts):
    return math.prod(parts)


def show(name, a):
    down = (1 - a) * MIN_MONTH
    print(f"{name:<13} {a * 100:8.4f}% {down:6.1f} min/month down")


s = 0.999
show("monolith", s)
show("3 in series", series(s, s, s))
show("6 in series", series(s, s, s, s, s, s))
par = 1 - (1 - s) ** 2
show("3 w/ replica", series(par, par, par))

# latency: series adds up, parallel takes the worst
order, stock, pay = 12, 18, 25
print(f"series:   {order + stock + pay} ms")
print(f"parallel: {order + max(stock, pay)} ms")
```

```output
monolith       99.9000%   43.2 min/month down
3 in series    99.7003%  129.5 min/month down
6 in series    99.4015%  258.6 min/month down
3 w/ replica   99.9997%    0.1 min/month down
series:   55 ms
parallel: 37 ms
```

```notes
20 = "Two replicas only go down together if both fail. Assumes independent failures: replicas in one zone or with the same bug go down together."
```

```typescript name=availability.ts
const MONTH_MIN = 30 * 24 * 60;

// in series: only works if ALL of them work
function series(...parts: number[]): number {
  return parts.reduce((up, p) => up * p, 1);
}

function show(name: string, a: number) {
  const up = (a * 100).toFixed(4).padStart(8);
  const down = ((1 - a) * MONTH_MIN).toFixed(1).padStart(6);
  console.log(`${name.padEnd(13)} ${up}% ${down} min/month down`);
}

const s = 0.999;
show("monolith", s);
show("3 in series", series(s, s, s));
show("6 in series", series(s, s, s, s, s, s));
const par = 1 - (1 - s) ** 2;
show("3 w/ replica", series(par, par, par));

// latency: series adds up, parallel is the worst one
const ord = 12, inv = 18, pay = 25;
console.log(`series:   ${ord + inv + pay} ms`);
console.log(`parallel: ${ord + Math.max(inv, pay)} ms`);
```

```output
monolith       99.9000%   43.2 min/month down
3 in series    99.7003%  129.5 min/month down
6 in series    99.4015%  258.6 min/month down
3 w/ replica   99.9997%    0.1 min/month down
series:   55 ms
parallel: 37 ms
```

```notes
18 = "Two replicas only go down together if both fail. Assumes independent failures: replicas in one zone or with the same bug go down together."
```

```go name=availability.go
package main

import (
	"fmt"
	"math"
)

const monthMinutes = 30 * 24 * 60

// in series: only works if ALL of them work
func series(parts ...float64) float64 {
	a := 1.0
	for _, p := range parts {
		a *= p
	}
	return a
}

func show(name string, a float64) {
	fmt.Printf("%-13s %8.4f%% %6.1f min/month down\n",
		name, a*100, (1-a)*monthMinutes)
}

func main() {
	s := 0.999
	show("monolith", s)
	show("3 in series", series(s, s, s))
	show("6 in series", series(s, s, s, s, s, s))
	par := 1 - math.Pow(1-s, 2)
	show("3 w/ replica", series(par, par, par))

	// latency: series adds up, parallel is the worst one
	ord, inv, pay := 12, 18, 25
	fmt.Println("series:  ", ord+inv+pay, "ms")
	fmt.Println("parallel:", ord+max(inv, pay), "ms")
}
```

```output
monolith       99.9000%   43.2 min/month down
3 in series    99.7003%  129.5 min/month down
6 in series    99.4015%  258.6 min/month down
3 w/ replica   99.9997%    0.1 min/month down
series:   55 ms
parallel: 37 ms
```

```notes
29 = "Both down only if both fail; replicas with one bug go down together."
```

```csharp name=availability.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
const double MinutesPerMonth = 30 * 24 * 60;

// in series: only works if ALL of them work
static double Series(params double[] parts) =>
    parts.Aggregate(1.0, (a, p) => a * p);

void Show(string name, double a)
{
    var down = (1 - a) * MinutesPerMonth;
    Console.WriteLine(string.Create(culture,
        $"{name,-13} {a * 100,8:F4}% {down,6:F1} min/month down"));
}

var s = 0.999;
Show("monolith", s);
Show("3 in series", Series(s, s, s));
Show("6 in series", Series(s, s, s, s, s, s));
var par = 1 - Math.Pow(1 - s, 2);
Show("3 w/ replica", Series(par, par, par));

// latency: series adds up, parallel is the worst one
int order = 12, inventory = 18, payment = 25;
Console.WriteLine($"series:   {order + inventory + payment} ms");
var slowest = Math.Max(inventory, payment);
Console.WriteLine($"parallel: {order + slowest} ms");
```

```output
monolith       99.9000%   43.2 min/month down
3 in series    99.7003%  129.5 min/month down
6 in series    99.4015%  258.6 min/month down
3 w/ replica   99.9997%    0.1 min/month down
series:   55 ms
parallel: 37 ms
```

```notes
21 = "Assumes replicas fail independently."
```

```ruby name=availability.rb
MONTH_MINUTES = 30 * 24 * 60

# in series: only works if ALL of them work
def series(*parts) = parts.reduce(1.0, :*)

def show(name, uptime)
  downtime = (1 - uptime) * MONTH_MINUTES
  puts format("%<name>-13s %<pct>8.4f%% %<downtime>6.1f min/month down",
              name:, pct: uptime * 100, downtime:)
end

single = 0.999
show("monolith", single)
show("3 in series", series(*[single] * 3))
show("6 in series", series(*[single] * 6))
replica = 1 - ((1 - single)**2)
show("3 w/ replica", series(*[replica] * 3))

# latency: series adds up, parallel is the worst one
orders = 12
inventory = 18
payment = 25
total = [orders, inventory, payment].sum
slowest = orders + [inventory, payment].max
puts "series:   #{total} ms"
puts "parallel: #{slowest} ms"
```

```output
monolith       99.9000%   43.2 min/month down
3 in series    99.7003%  129.5 min/month down
6 in series    99.4015%  258.6 min/month down
3 w/ replica   99.9997%    0.1 min/month down
series:   55 ms
parallel: 37 ms
```

```notes
16 = "Down only if both replicas fail, assuming independent failures."
```

```panel
kind = "bars"
title = "Minutes down per month"
caption = "This is the number that goes into the SLA (Service Level Agreement)."
unit = "min"
items = [
  { label = "monolith", value = 43.2, color = "ok", text = "43.2" },
  { label = "3 in series", value = 129.5, color = "num", text = "129.5" },
  { label = "6 in series", value = 258.6, color = "erro", text = "258.6" },
  { label = "3 w/ replica", value = 0.1, color = "acento", text = "0.1" },
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-reserva.log

{{quiz:c1-incident-1}}

# A team boundary, not a table boundary

- The good reason is organizational: teams shipping without waiting. Rarely scale.
- By Conway's Law, a boundary that cuts a team becomes a meeting, and a service that only comes up with another is a distributed monolith.
- I split by business capability, with its own database; by entity or layer, changes cross services.
- With one or two teams and a hazy domain, I start with the modular monolith.
- SOA aimed at reuse, with rules in an ESB and a shared database; microservices, at autonomy, with logic at the endpoints and a database per service.

## ideia.md

```md
# A team boundary, not a table boundary
- The good reason is **independent deploy**: teams shipping without waiting.
- **Conway's Law**: the system copies the organization's communication. A boundary that cuts a team becomes a meeting.
- A service that only comes up with another is a **distributed monolith**.
- Split by **business capability**, with its own database. A shared database is an implicit contract.
- One or two teams, hazy domain? **Modular monolith** first, as on the Spring island; extract later.
```

```notes
6 = "Prime Video, 2023: merged a distributed flow into one process and cut the cost by more than 90%."
```

```panel
kind = "table"
title = "SOA (Service-Oriented Architecture) vs microservices"
header = ["", "SOA", "Microservices"]
rows = [
  ["Goal", "corporate reuse", "team autonomy"],
  ["Integration", "ESB (Enterprise Service Bus) in the middle, with rules", "smart endpoints, simple pipes"],
  ["Data", "shared database", "one database per service"],
]
```

## Boundaries.java

```java
import java.util.*;

public class Boundaries {
    static List<String> MODULES = List.of("orders",
        "payment", "inventory", "shipping",
        "catalog", "customers", "invoice");
    static List<String> TEAM = List.of(
        "Checkout", "Checkout", "Logistics",
        "Logistics", "Catalog", "Registration",
        "Registration");
    // synchronous calls from checkout
    static String[] CHECKOUT = {
        "orders customers", "orders catalog",
        "orders inventory", "orders shipping",
        "orders payment", "shipping inventory",
        "payment customers"};
    // modules that each feature changes
    static String[] FEATURES = {
        "orders payment catalog", // coupon
        "shipping",        // new carrier
        "payment",         // Pix in installments (Brazil's instant payment)
        "inventory orders", // 15 min reservation
        "invoice customers", // new invoice
        "shipping orders"};  // free shipping

    // how many services these modules land in
    static int services(String map, String mods) {
        Set<Character> s = new HashSet<>();
        for (String m : mods.split(" "))
            s.add(map.charAt(MODULES.indexOf(m)));
        return s.size();
    }

    static void cut(String name, String map) {
        int network = 0, coord = 0, twoTeams = 0;
        for (String c : CHECKOUT)
            if (services(map, c) > 1) network++;
        for (String f : FEATURES)
            if (services(map, f) > 1) coord++;
        var teams = new HashMap<Character,
            Set<String>>();
        for (int i = 0; i < MODULES.size(); i++)
            teams.computeIfAbsent(map.charAt(i),
                k -> new HashSet<>())
                .add(TEAM.get(i));
        for (Set<String> t : teams.values())
            if (t.size() > 1) twoTeams++;
        System.out.printf("%-11s %4d %6d %7d%n",
            name, network, coord, twoTeams);
    }

    public static void main(String[] args) {
        System.out.println(
            "cut          net  coord  2 teams");
        // digit i = service of module i
        cut("monolith", "1111111");
        cut("entity", "1234567");
        cut("capability", "1122344");
        cut("wrong", "1221334");
    }
}
```

```output
cut          net  coord  2 teams
monolith       0      0       1
entity         7      4       0
capability     5      3       0
wrong          6      3       3
```

```notes
37 = "A call between modules in different services is network: latency and one more point of failure."
47 = "A service with two teams: every deploy is a negotiation. In the monolith, the four teams share one deploy."
57 = "By entity: 7 calls in checkout and 4 of 6 features with a coordinated deploy."
```

```kotlin name=boundaries.kt
val MODULES = listOf("orders", "payment", "inventory",
    "shipping", "catalog", "customers", "invoice")
val TEAM = listOf("Checkout", "Checkout", "Logistics",
    "Logistics", "Catalog", "Registration",
    "Registration")

// synchronous calls from checkout
val CHECKOUT = listOf(
    "orders customers", "orders catalog",
    "orders inventory", "orders shipping",
    "orders payment", "shipping inventory",
    "payment customers")

// modules that each feature changes
val FEATURES = listOf(
    "orders payment catalog", // coupon
    "shipping",         // new carrier
    "payment",          // Pix in installments (Brazil's instant payment)
    "inventory orders", // 15 min reservation
    "invoice customers", // new invoice
    "shipping orders")  // free shipping

// how many services these modules land in
fun services(map: String, mods: String): Int =
    mods.split(" ")
        .map { map[MODULES.indexOf(it)] }
        .toSet().size

fun cut(name: String, map: String) {
    val network = CHECKOUT.count { services(map, it) > 1 }
    val coord = FEATURES.count { services(map, it) > 1 }
    val twoTeams = MODULES.indices
        .groupBy({ map[it] }, { TEAM[it] })
        .values
        .count { it.toSet().size > 1 }
    println("%-11s %4d %6d %7d".format(
        name, network, coord, twoTeams))
}

fun main() {
    println("cut          net  coord  2 teams")
    // digit i = service of module i
    cut("monolith", "1111111")
    cut("entity", "1234567")
    cut("capability", "1122344")
    cut("wrong", "1221334")
}
```

```output
cut          net  coord  2 teams
monolith       0      0       1
entity         7      4       0
capability     5      3       0
wrong          6      3       3
```

```notes
30 = "A call between modules of different services becomes network: latency and one more point of failure."
35 = "A service with two owning teams: every deploy turns into a negotiation. In the monolith, the four teams share one deploy."
44 = "By entity: 7 calls at checkout and 4 of 6 features with a coordinated deploy."
```

```python name=boundaries.py
MODULES = ["orders", "payment", "inventory", "shipping",
           "catalog", "customers", "invoice"]
TEAM = ["Checkout", "Checkout", "Logistics", "Logistics",
        "Catalog", "Registration", "Registration"]
# synchronous calls from checkout
CHECKOUT = [
    "orders customers", "orders catalog", "orders inventory",
    "orders shipping", "orders payment", "shipping inventory",
    "payment customers"]
# modules that each feature changes
FEATURES = [
    "orders payment catalog",  # coupon
    "shipping",          # new carrier
    "payment",           # Pix in installments (Brazil's instant payment)
    "inventory orders",  # 15 min reservation
    "invoice customers",  # new invoice
    "shipping orders"]   # free shipping


# how many services these modules land in
def services(layout, mods):
    return len({layout[MODULES.index(m)] for m in mods.split()})


def cut(name, layout):
    network = sum(services(layout, c) > 1 for c in CHECKOUT)
    coord = sum(services(layout, f) > 1 for f in FEATURES)
    teams = {}
    for service, team in zip(layout, TEAM):
        teams.setdefault(service, set()).add(team)
    two_teams = sum(len(t) > 1 for t in teams.values())
    print(f"{name:<11} {network:4} {coord:6} {two_teams:7}")


print("cut          net  coord  2 teams")
# digit i = service of module i
cut("monolith", "1111111")
cut("entity", "1234567")
cut("capability", "1122344")
cut("wrong", "1221334")
```

```output
cut          net  coord  2 teams
monolith       0      0       1
entity         7      4       0
capability     5      3       0
wrong          6      3       3
```

```notes
26 = "A call between modules in different services is network: latency and one more point of failure."
31 = "A service with two teams: every deploy is a negotiation. In the monolith, the four teams share one deploy."
38 = "By entity: 7 calls in checkout and 4 of 6 features with a coordinated deploy."
```

```typescript name=boundaries.ts
const MODULES = ["orders", "payment", "inventory", "shipping",
  "catalog", "customers", "invoice"];
const TEAM = ["Checkout", "Checkout", "Logistics", "Logistics",
  "Catalog", "Registration", "Registration"];
// synchronous calls from checkout
const CHECKOUT = [
  "orders customers", "orders catalog", "orders inventory",
  "orders shipping", "orders payment", "shipping inventory",
  "payment customers"];
// modules that each feature changes
const FEATURES = [
  "orders payment catalog", // coupon
  "shipping",         // new carrier
  "payment",          // Pix in installments (Brazil's instant payment)
  "inventory orders", // 15 min reservation
  "invoice customers", // new invoice
  "shipping orders"]; // free shipping

// how many services these modules land in
function services(layout: string, mods: string): number {
  const hit = mods.split(" ").map((m) => layout[MODULES.indexOf(m)]);
  return new Set(hit).size;
}

function cut(name: string, layout: string) {
  const split = (list: string[]) =>
    list.filter((mods) => services(layout, mods) > 1).length;
  const teams = new Map<string, Set<string | undefined>>();
  [...layout].forEach((service, i) => {
    const owners = teams.get(service) ?? new Set();
    teams.set(service, owners.add(TEAM[i]));
  });
  const shared = [...teams.values()].filter((t) => t.size > 1).length;
  const row = [split(CHECKOUT), split(FEATURES), shared];
  console.log(name.padEnd(11), String(row[0]).padStart(4),
    String(row[1]).padStart(6), String(row[2]).padStart(7));
}

console.log("cut          net  coord  2 teams");
// digit i = service of module i
cut("monolith", "1111111");
cut("entity", "1234567");
cut("capability", "1122344");
cut("wrong", "1221334");
```

```output
cut          net  coord  2 teams
monolith       0      0       1
entity         7      4       0
capability     5      3       0
wrong          6      3       3
```

```notes
27 = "A call between modules in different services is network: latency and one more point of failure."
33 = "A service with two teams: every deploy is a negotiation. In the monolith, the four teams share one deploy."
42 = "By entity: 7 calls in checkout and 4 of 6 features with a coordinated deploy."
```

```go name=boundaries.go
package main

import (
	"fmt"
	"slices"
	"strings"
)

var modules = []string{"orders", "payment", "inventory",
	"shipping", "catalog", "customers", "invoice"}

// owner[i] is the team of modules[i]
var owner = []string{"Checkout", "Checkout", "Logistics",
	"Logistics", "Catalog", "Registration", "Registration"}

// synchronous calls from checkout
var checkout = []string{
	"orders customers", "orders catalog",
	"orders inventory", "orders shipping",
	"orders payment", "shipping inventory",
	"payment customers"}

// modules that each feature changes
var features = []string{
	"orders payment catalog", // coupon
	"shipping",               // new carrier
	"payment",                // Pix in installments (Brazil's instant payment)
	"inventory orders",       // 15 min reservation
	"invoice customers",      // new invoice
	"shipping orders"}        // free shipping

// how many services these modules land in
func services(layout, mods string) int {
	seen := map[byte]bool{}
	for _, m := range strings.Fields(mods) {
		seen[layout[slices.Index(modules, m)]] = true
	}
	return len(seen)
}

func cut(name, layout string) {
	network, coord, twoTeams := 0, 0, 0
	for _, call := range checkout {
		if services(layout, call) > 1 {
			network++
		}
	}
	for _, feature := range features {
		if services(layout, feature) > 1 {
			coord++
		}
	}
	teams := map[byte]map[string]bool{}
	for i, t := range owner {
		if teams[layout[i]] == nil {
			teams[layout[i]] = map[string]bool{}
		}
		teams[layout[i]][t] = true
	}
	for _, t := range teams {
		if len(t) > 1 {
			twoTeams++
		}
	}
	fmt.Printf("%-11s %4d %6d %7d\n",
		name, network, coord, twoTeams)
}

func main() {
	fmt.Println("cut          net  coord  2 teams")
	// digit i = service of module i
	cut("monolith", "1111111")
	cut("entity", "1234567")
	cut("capability", "1122344")
	cut("wrong", "1221334")
}
```

```output
cut          net  coord  2 teams
monolith       0      0       1
entity         7      4       0
capability     5      3       0
wrong          6      3       3
```

```notes
45 = "A call between modules in different services is network: latency and one more point of failure."
62 = "A service with two teams: every deploy is a negotiation. In the monolith, the four teams share one deploy."
73 = "By entity: 7 calls in checkout and 4 of 6 features with a coordinated deploy."
```

```csharp name=boundaries.cs
string[] modules = ["orders", "payment", "inventory",
    "shipping", "catalog", "customers", "invoice"];
string[] team = ["Checkout", "Checkout", "Logistics",
    "Logistics", "Catalog", "Registration", "Registration"];
// synchronous calls from checkout
string[] checkout = [
    "orders customers", "orders catalog",
    "orders inventory", "orders shipping",
    "orders payment", "shipping inventory",
    "payment customers"];
// modules that each feature changes
string[] features = [
    "orders payment catalog", // coupon
    "shipping",        // new carrier
    "payment",       // Pix in installments (Brazil's instant payment)
    "inventory orders", // 15 min reservation
    "invoice customers", // new invoice
    "shipping orders"];  // free shipping

// how many services these modules land in
int Services(string map, string mods) => mods.Split(' ')
    .Select(m => map[Array.IndexOf(modules, m)])
    .Distinct().Count();

void Cut(string name, string map)
{
    var network = checkout.Count(c => Services(map, c) > 1);
    var coord = features.Count(f => Services(map, f) > 1);
    var twoTeams = team.Select((t, i) => (Service: map[i], Team: t))
        .GroupBy(x => x.Service, x => x.Team)
        .Count(g => g.Distinct().Count() > 1);
    Console.WriteLine($"{name,-11} {network,4} {coord,6} {twoTeams,7}");
}

Console.WriteLine("cut          net  coord  2 teams");
// digit i = service of module i
Cut("monolith", "1111111");
Cut("entity", "1234567");
Cut("capability", "1122344");
Cut("wrong", "1221334");
```

```output
cut          net  coord  2 teams
monolith       0      0       1
entity         7      4       0
capability     5      3       0
wrong          6      3       3
```

```notes
27 = "A call between modules in different services is network: latency and one more point of failure."
31 = "A service with two teams: every deploy is a negotiation. In the monolith, the four teams share one deploy."
38 = "By entity: 7 calls in checkout and 4 of 6 features with a coordinated deploy."
```

```ruby name=boundaries.rb
MODULES = %w[
  orders payment inventory shipping
  catalog customers invoice
].freeze
TEAMS = %w[
  Checkout Checkout Logistics Logistics
  Catalog Registration Registration
].freeze
# synchronous calls from checkout
CHECKOUT = [
  %w[orders customers], %w[orders catalog],
  %w[orders inventory], %w[orders shipping],
  %w[orders payment], %w[shipping inventory],
  %w[payment customers]
].freeze
# modules that each feature changes
FEATURES = [
  %w[orders payment catalog], # coupon
  %w[shipping], # new carrier
  %w[payment], # Pix in installments (Brazil's instant payment)
  %w[inventory orders], # 15 min reservation
  %w[invoice customers], # new invoice
  %w[shipping orders] # free shipping
].freeze

# how many services these modules land in
def services(layout, modules)
  modules.map { layout[MODULES.index(it)] }.uniq.size
end

def cut(name, layout)
  network = CHECKOUT.count { services(layout, it) > 1 }
  coordinated = FEATURES.count { services(layout, it) > 1 }
  owners = layout.chars.zip(TEAMS).group_by(&:first)
  two_teams = owners.values.count do |pairs|
    pairs.map(&:last).uniq.size > 1
  end
  puts format("%<name>-11s %<net>4d %<co>6d %<two>7d",
              name:, net: network, co: coordinated, two: two_teams)
end

puts "cut          net  coord  2 teams"
# digit i = service of module i
cut("monolith", "1111111")
cut("entity", "1234567")
cut("capability", "1122344")
cut("wrong", "1221334")
```

```output
cut          net  coord  2 teams
monolith       0      0       1
entity         7      4       0
capability     5      3       0
wrong          6      3       3
```

```notes
32 = "A call between modules in different services is network: latency and one more point of failure."
35 = "A service with two teams: every deploy is a negotiation. In the monolith, the four teams share one deploy."
45 = "By entity: 7 calls in checkout and 4 of 6 features with a coordinated deploy."
```

## incidente-ordem-de-deploy.log

{{quiz:c2-incident-1}}

# One bridge at a time

- Strangler fig: a facade diverts one capability at a time to the new service, and the rest stays in the monolith. Going back is turning off the route.
- I start with what changes a lot and has few dependencies, never with the whole rewrite or with a technical layer.
- Extracting the code is the easy part. Before moving the data, the new service becomes the only one that writes, the monolith calls its API and loses the grants on the tables.

## ideia.md

```md
# One bridge at a time
- **Strangler fig**: a facade diverts **one capability at a time** to the new service. The rest stays in the monolith.
- The facade can be the reverse proxy itself. Each step delivers value, and going back is turning off the route.
- Start with what **changes a lot and has few dependencies**. Never the whole rewrite, nor by technical layer.
- **Owner before change**: the new service becomes the only one that writes to its tables. The monolith calls the **API** (Application Programming Interface) and loses the grants.
```

```notes
3 = "In nginx, one `location` per capability: `/api/payments/` to the new service, `/` to the monolith."
```

```panel
kind = "flow"
title = "The first step"
steps = [
  "client",
  "facade",
  "new service",
  "monolith",
]
```

## Facade.java

```java
import java.util.*;

public class Facade {
    static Map<String, String> ROUTES = Map.of(
        "/", "monolith",
        "/api/payments/", "payments");
    static boolean paymentsInNew = true;

    static String destination(String path) {
        String best = "/";
        for (String p : ROUTES.keySet())
            if (path.startsWith(p)
                    && p.length() > best.length())
                best = p;
        String target = ROUTES.get(best);
        if (target.equals("payments")
                && !paymentsInNew)
            return "monolith";
        return target;
    }

    static void route(String path) {
        System.out.printf("%-20s -> %s%n",
            path, destination(path));
    }

    public static void main(String[] args) {
        route("/api/payments/42");
        route("/api/orders/7");
        route("/home");
        paymentsInNew = false; // it went wrong
        route("/api/payments/42");
    }
}
```

```output
/api/payments/42     -> payments
/api/orders/7        -> monolith
/home                -> monolith
/api/payments/42     -> monolith
```

```notes
13 = "Longest prefix wins: `/api/payments/42` matches `/` and `/api/payments/`, and the more specific one wins."
31 = "Rollback is configuration, not a deploy: the flag gives payments back to the monolith."
```

```kotlin name=facade.kt
val ROUTES = mapOf(
    "/" to "monolith",
    "/api/payments/" to "payments")

var paymentsInNew = true

fun destination(path: String): String {
    val best = ROUTES.keys
        .filter { path.startsWith(it) }
        .maxBy { it.length }
    val target = ROUTES.getValue(best)
    return if (target == "payments" && !paymentsInNew)
        "monolith" else target
}

fun route(path: String) {
    println("%-20s -> %s".format(path, destination(path)))
}

fun main() {
    route("/api/payments/42")
    route("/api/orders/7")
    route("/home")
    paymentsInNew = false // it went wrong
    route("/api/payments/42")
}
```

```output
/api/payments/42     -> payments
/api/orders/7        -> monolith
/home                -> monolith
/api/payments/42     -> monolith
```

```notes
10 = "Longest prefix wins: `/api/payments/42` matches both `/` and `/api/payments/`, and the more specific one takes it."
24 = "Rollback is configuration, not a deploy: the flag gives payments back to the monolith."
```

```python name=facade.py
ROUTES = {
    "/": "monolith",
    "/api/payments/": "payments",
}
payments_in_new = True


def destination(path):
    best = max((p for p in ROUTES if path.startswith(p)), key=len)
    target = ROUTES[best]
    if target == "payments" and not payments_in_new:
        return "monolith"
    return target


def route(path):
    print(f"{path:<20} -> {destination(path)}")


route("/api/payments/42")
route("/api/orders/7")
route("/home")
payments_in_new = False  # it went wrong
route("/api/payments/42")
```

```output
/api/payments/42     -> payments
/api/orders/7        -> monolith
/home                -> monolith
/api/payments/42     -> monolith
```

```notes
9 = "Longest prefix wins: `/api/payments/42` matches `/` and `/api/payments/`, and the more specific one wins."
23 = "Rollback is configuration, not a deploy: the flag gives payments back to the monolith."
```

```typescript name=facade.ts
const ROUTES = new Map([
  ["/", "monolith"],
  ["/api/payments/", "payments"],
]);
let paymentsInNew = true;

function destination(path: string): string {
  let best = "/";
  for (const p of ROUTES.keys())
    if (path.startsWith(p) && p.length > best.length) best = p;
  const target = ROUTES.get(best)!;
  if (target === "payments" && !paymentsInNew) return "monolith";
  return target;
}

function route(path: string) {
  console.log(`${path.padEnd(20)} -> ${destination(path)}`);
}

route("/api/payments/42");
route("/api/orders/7");
route("/home");
paymentsInNew = false; // it went wrong
route("/api/payments/42");
```

```output
/api/payments/42     -> payments
/api/orders/7        -> monolith
/home                -> monolith
/api/payments/42     -> monolith
```

```notes
10 = "Longest prefix wins: `/api/payments/42` matches `/` and `/api/payments/`, and the more specific one wins."
23 = "Rollback is configuration, not a deploy: the flag gives payments back to the monolith."
```

```go name=facade.go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

var paymentsInNew = true

func monolith(w http.ResponseWriter, _ *http.Request) {
	fmt.Fprint(w, "monolith")
}

func payments(w http.ResponseWriter, r *http.Request) {
	if !paymentsInNew {
		monolith(w, r)
		return
	}
	fmt.Fprint(w, "payments")
}

func main() {
	facade := http.NewServeMux()
	facade.HandleFunc("/", monolith)
	facade.HandleFunc("/api/payments/", payments)

	route := func(path string) {
		rec := httptest.NewRecorder()
		facade.ServeHTTP(rec, httptest.NewRequest("GET", path, nil))
		fmt.Printf("%-20s -> %s\n", path, rec.Body)
	}
	route("/api/payments/42")
	route("/api/orders/7")
	route("/home")
	paymentsInNew = false // it went wrong
	route("/api/payments/42")
}
```

```output
/api/payments/42     -> payments
/api/orders/7        -> monolith
/home                -> monolith
/api/payments/42     -> monolith
```

```notes
26 = "The most specific pattern wins: `/api/payments/42` matches `/` and `/api/payments/`, and `ServeMux` picks the second."
36 = "Rollback is configuration, not a deploy: the flag gives payments back to the monolith."
```

```csharp name=facade.cs
var routes = new Dictionary<string, string>
{
    ["/"] = "monolith",
    ["/api/payments/"] = "payments",
};
var paymentsInNew = true;

string Destination(string path)
{
    var best = routes.Keys
        .Where(path.StartsWith)
        .MaxBy(p => p.Length)!;
    var target = routes[best];
    return target == "payments" && !paymentsInNew
        ? "monolith"
        : target;
}

void Route(string path) =>
    Console.WriteLine($"{path,-20} -> {Destination(path)}");

Route("/api/payments/42");
Route("/api/orders/7");
Route("/home");
paymentsInNew = false; // it went wrong
Route("/api/payments/42");
```

```output
/api/payments/42     -> payments
/api/orders/7        -> monolith
/home                -> monolith
/api/payments/42     -> monolith
```

```notes
12 = "Longest prefix wins: `/api/payments/42` matches `/` and `/api/payments/`, and the more specific one wins."
25 = "Rollback is configuration, not a deploy: the flag gives payments back to the monolith."
```

```ruby name=facade.rb
ROUTES = {
  "/" => "monolith",
  "/api/payments/" => "payments"
}.freeze

class Facade
  attr_writer :payments_in_new

  def initialize = @payments_in_new = true

  def destination(path)
    prefixes = ROUTES.keys.select { path.start_with?(it) }
    target = ROUTES.fetch(prefixes.max_by(&:length))
    return "monolith" if target == "payments" && !@payments_in_new

    target
  end

  def route(path)
    puts format("%<path>-20s -> %<to>s",
                path:, to: destination(path))
  end
end

facade = Facade.new
facade.route("/api/payments/42")
facade.route("/api/orders/7")
facade.route("/home")
facade.payments_in_new = false # it went wrong
facade.route("/api/payments/42")
```

```output
/api/payments/42     -> payments
/api/orders/7        -> monolith
/home                -> monolith
/api/payments/42     -> monolith
```

```notes
13 = "Longest prefix wins: `/api/payments/42` matches `/` and `/api/payments/`, and the more specific one wins."
29 = "Rollback is configuration, not a deploy: the flag gives payments back to the monolith."
```

## incidente-duas-verdades.log

{{quiz:c3-incident-1}}

# Going deeper: what the interviewer digs into

- To move the data without stopping, I use CDC: a snapshot and then the WAL or the binlog feeding the new database. A dual write by the application diverges at the first partial failure.
- I flip the switch after a parallel run with zero divergence for a whole business cycle, month-end close included, and only with reverse sync, a flag on the facade and idempotent processing.
- Fan-out amplifies the tail: with 5 calls, ~5% of checkouts hit someone's slowest 1%. I measure on the caller's side.
- A service mesh solves transport (mTLS, retries, timeouts, weighted canary), not consistency. And Istio already does 2 retries by default.

## virada.md

```md
# Flipping the switch on the data
1. **Owner before change**: only the new service writes (ch. 3).
2. **Copy without stopping**: **CDC** (Change Data Capture). A snapshot, then PostgreSQL's **WAL** (Write-Ahead Log) or MySQL's binlog feeds the new database.
3. **Prove it**: parallel run, plus reconciliation of counts and checksums. Switch with zero divergence for a whole cycle, month-end close included.
4. **Way back**: reverse sync to the old tables, route behind a flag, idempotent processing.
```

```notes
3 = "Debezium does this. A dual write by the application does not: without a shared transaction, the first partial failure leaves the databases different."
5 = "Without a reverse path, going back means losing the period's payments. The team says this out loud before the cutover."
```

```panel
kind = "flow"
title = "The safe order"
steps = [
  "owner",
  "copy",
  "proof",
  "way back",
]
```

## ParallelRun.java

```java
import java.util.*;

public class ParallelRun {
    // 1st installment in cents: the remainder goes in it
    static long monolith(long total, int n) {
        return total / n + total % n;
    }

    // new service: the remainder stayed in the last one
    static long newService(long total, int n) {
        return total / n;
    }

    static List<String> divergences =
        new ArrayList<>();

    static long facade(long total, int n) {
        long response = monolith(total, n);
        long shadow = newService(total, n);
        if (response != shadow)
            divergences.add(total + " in " + n
                + "x: monolith " + response
                + ", new " + shadow);
        return response;
    }

    public static void main(String[] args) {
        long[][] orders = {{9000, 3}, {12000, 4},
            {10000, 3}, {5990, 1}, {25000, 5}};
        for (long[] o : orders)
            facade(o[0], (int) o[1]);
        System.out.println("divergences: "
            + divergences.size() + " of "
            + orders.length);
        divergences.forEach(System.out::println);
    }
}
```

```output
divergences: 1 of 5
10000 in 3x: monolith 3334, new 3333
```

```notes
3 = "GitHub published this pattern as the Scientist library."
20 = "In a real facade, the comparison runs in the background."
24 = "Whoever answers the user is always the monolith. The new one is only compared."
```

```kotlin name=parallel_run.kt
// 1st installment in cents: the remainder goes in it
fun monolith(total: Long, n: Int): Long =
    total / n + total % n

// new service: the remainder stayed in the last one
fun newService(total: Long, n: Int): Long = total / n

val divergences = mutableListOf<String>()

fun facade(total: Long, n: Int): Long {
    val response = monolith(total, n)
    val shadow = newService(total, n)
    if (response != shadow) {
        divergences += "$total in ${n}x: " +
            "monolith $response, new $shadow"
    }
    return response
}

fun main() {
    val orders = listOf(9000L to 3, 12000L to 4,
        10000L to 3, 5990L to 1, 25000L to 5)
    for ((total, n) in orders) facade(total, n)
    println("divergences: ${divergences.size} of ${orders.size}")
    divergences.forEach(::println)
}
```

```output
divergences: 1 of 5
10000 in 3x: monolith 3334, new 3333
```

```notes
12 = "GitHub published this pattern as the Scientist library."
13 = "In a real facade, the comparison runs in the background."
17 = "The one answering the user is always the monolith. The new one is only compared."
```

```python name=parallel_run.py
# 1st installment in cents: the remainder goes in it
def monolith(total, n):
    return total // n + total % n


# new service: the remainder stayed in the last one
def new_service(total, n):
    return total // n


divergences = []


def facade(total, n):
    response = monolith(total, n)
    shadow = new_service(total, n)
    if response != shadow:
        divergences.append(f"{total} in {n}x: monolith {response}, "
                           f"new {shadow}")
    return response


orders = [(9000, 3), (12000, 4), (10000, 3), (5990, 1), (25000, 5)]
for total, n in orders:
    facade(total, n)
print(f"divergences: {len(divergences)} of {len(orders)}")
for d in divergences:
    print(d)
```

```output
divergences: 1 of 5
10000 in 3x: monolith 3334, new 3333
```

```notes
11 = "GitHub published this pattern as the Scientist library."
16 = "In a real facade, the comparison runs in the background."
20 = "Whoever answers the user is always the monolith. The new one is only compared."
```

```typescript name=parallel-run.ts
// 1st installment in cents: the remainder goes in it
function monolith(total: number, n: number): number {
  return Math.floor(total / n) + (total % n);
}

// new service: the remainder stayed in the last one
function newService(total: number, n: number): number {
  return Math.floor(total / n);
}

const divergences: string[] = [];

function facade(total: number, n: number): number {
  const response = monolith(total, n);
  const shadow = newService(total, n);
  if (response !== shadow)
    divergences.push(`${total} in ${n}x: monolith ${response}, `
      + `new ${shadow}`);
  return response;
}

const orders: [number, number][] = [[9000, 3], [12000, 4],
  [10000, 3], [5990, 1], [25000, 5]];
for (const [total, n] of orders) facade(total, n);
console.log(`divergences: ${divergences.length} of ${orders.length}`);
for (const d of divergences) console.log(d);
```

```output
divergences: 1 of 5
10000 in 3x: monolith 3334, new 3333
```

```notes
13 = "GitHub published this pattern as the Scientist library."
16 = "In a real facade, the comparison runs in the background."
19 = "Whoever answers the user is always the monolith. The new one is only compared."
```

```go name=parallel_run.go
package main

import "fmt"

// 1st installment in cents: the remainder goes in it
func monolith(total, n int64) int64 { return total/n + total%n }

// new service: the remainder stayed in the last one
func newService(total, n int64) int64 { return total / n }

type facade struct{ divergences []string }

func (f *facade) first(total, n int64) int64 {
	response := monolith(total, n)
	shadow := newService(total, n)
	if response != shadow {
		f.divergences = append(f.divergences, fmt.Sprintf(
			"%d in %dx: monolith %d, new %d",
			total, n, response, shadow))
	}
	return response
}

func main() {
	orders := []struct{ total, n int64 }{{9000, 3},
		{12000, 4}, {10000, 3}, {5990, 1}, {25000, 5}}
	var f facade
	for _, o := range orders {
		f.first(o.total, o.n)
	}
	fmt.Println("divergences:", len(f.divergences),
		"of", len(orders))
	for _, d := range f.divergences {
		fmt.Println(d)
	}
}
```

```output
divergences: 1 of 5
10000 in 3x: monolith 3334, new 3333
```

```notes
13 = "GitHub published this pattern as the Scientist library."
15 = "In a real facade, the comparison runs in the background."
21 = "Whoever answers the user is always the monolith. The new one is only compared."
```

```csharp name=parallel_run.cs
List<string> divergences = [];

(long, int)[] orders = [(9000, 3), (12000, 4),
    (10000, 3), (5990, 1), (25000, 5)];
foreach (var (total, n) in orders)
{
    Facade(total, n);
}
Console.WriteLine(
    $"divergences: {divergences.Count} of {orders.Length}");
divergences.ForEach(Console.WriteLine);

// 1st installment in cents: the remainder goes in it
static long Monolith(long total, int n) => total / n + total % n;

// new service: the remainder stayed in the last one
static long NewService(long total, int n) => total / n;

long Facade(long total, int n)
{
    var response = Monolith(total, n);
    var shadow = NewService(total, n);
    if (response != shadow)
    {
        divergences.Add($"{total} in {n}x: "
            + $"monolith {response}, new {shadow}");
    }
    return response;
}
```

```output
divergences: 1 of 5
10000 in 3x: monolith 3334, new 3333
```

```notes
1 = "GitHub published this pattern as the Scientist library."
22 = "In a real facade, the comparison runs in the background."
28 = "Whoever answers the user is always the monolith. The new one is only compared."
```

```ruby name=parallel_run.rb
# 1st installment in cents: the remainder goes in it
def monolith(total, count) = (total / count) + (total % count)

# new service: the remainder stayed in the last one
def new_service(total, count) = total / count

class ParallelRun
  attr_reader :divergences

  def initialize = @divergences = []

  def facade(total, count)
    response = monolith(total, count)
    shadow = new_service(total, count)
    if response != shadow
      difference = "monolith #{response}, new #{shadow}"
      @divergences << "#{total} in #{count}x: #{difference}"
    end
    response
  end
end

orders = [
  [9000, 3], [12_000, 4], [10_000, 3], [5990, 1], [25_000, 5]
]
run = ParallelRun.new
orders.each { |total, count| run.facade(total, count) }
count = run.divergences.size
puts "divergences: #{count} of #{orders.size}"
puts run.divergences
```

```output
divergences: 1 of 5
10000 in 3x: monolith 3334, new 3333
```

```notes
10 = "GitHub published this pattern as the Scientist library."
14 = "In a real facade, the comparison runs in the background."
19 = "Whoever answers the user is always the monolith. The new one is only compared."
```

```panel
kind = "text"
title = "Why tests don't catch it"
lines = [
  "Only R$ 100.00 in 3 installments does not divide exactly. The test with round values passes; real data finds the cent.",
]
```

## incidente-p99.log

{{quiz:c4-incident-1}}
