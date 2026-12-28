+++
title = "Design patterns"
npc = "Goldsmith Galdino"
hello = [
  "Every jewel has its mold. I don't melt the ring down to make an earring.",
  "A new order from the islands? New mold. The old ones rest quietly in the drawer.",
]
after = "Pick the mold by what changes most. And no fetching tools in the middle of the job."

[techniques.class-per-case]
name = "One class per case"
desc = "Strategy: each case implements the same interface, and a new case is a new class, without editing the ones that already work."

[techniques.sealed-operations]
name = "Closed types for operations"
desc = "Fixed types and growing operations: a closed set of types and a switch over them (in Java, a sealed interface with a pattern switch, and the compiler flags the forgotten type)."

[techniques.constructor-injection]
name = "Dependency in the constructor"
desc = "The dependency comes in through the constructor, visible in its signature; no fetching it in the middle of a method (in Spring, a missing bean then breaks startup, and getBean() is out; an injected ObjectProvider is still fine)."
+++

# One class per case

- When the same if by type repeats in several places, each case becomes a class of the same interface.
- In Spring, one more @Component joins the injected List, and what works is not touched; forgetting a method becomes a compile error.
- With one or two stable cases, I stay with the if.

## ideia.md

```md
# One class per case
The `if (method.equals("PIX"))` (Pix is Brazil's instant payment; a boleto is a Brazilian payment slip) started with 3 branches. Today it has 12, spread across 5 services.
Each new method edits every place: fee, reversal, reconciliation. Forgetting one still compiles.
The maps app has one calculator per mode. The scooter joins as one more.
**Strategy**: each case is a class of the same interface, and the code just asks the object.
A new case is a new class, without editing what works: the **open-closed principle**.
In Spring, each case is a `@Component`, and the service receives `List<Interface>` in the constructor.
```

```notes
5 = "The Comparator you pass to sort is a one-method Strategy."
6 = "A pattern is a tool, not a goal: each interface and factory is one more file to follow. It pays off only when the same if repeats in several places."
```

```ruby name=ideia.md
# One class per case
The `if method == "PIX"` (Pix is Brazil's instant payment; a boleto is a Brazilian payment slip) started with 3 branches. Today it has 12, spread across 5 services.
Each new method edits every place: fee, reversal, reconciliation. Forgetting one goes unnoticed until that path runs.
The maps app has one calculator per mode. The scooter joins as one more.
**Strategy**: each case is a class that answers the same methods, and the code just asks the object.
A new case is a new class, without editing what works: the **open-closed principle**.
In Ruby you declare no interface: the object only has to respond to the call (duck typing). The list is built once, at startup.
```

```notes
5 = "The block you pass to `sort_by` is a one-method strategy."
6 = "A pattern is a tool, not a goal: each class is one more file to follow. It pays off only when the same if repeats in several places."
```

```panel
kind = "table"
title = "Installment Pix arrived"
caption = "The 3 places: charge, reversal and reconciliation."
header = ["", "scattered if", "Strategy"]
rows = [
  ["existing files edited", "3", "0"],
  ["forgot one place", "compiles; error in the 3 a.m. reconciliation", "does not compile"],
]
```

```panel
kind = "text"
track = "ruby"
title = "In Ruby"
lines = [
  "Nothing is compiled ahead: a class that misses a method raises NoMethodError only when someone calls it.",
  "A test that calls every method of every class does the compiler's job here.",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## Strategy.java

```java
import java.util.*;
import java.util.stream.Collectors;

public class Strategy {
    interface Method {
        String code();
        long fee(long cents);
    }
    record Pix() implements Method {
        public String code() { return "PIX"; }
        public long fee(long v) { return 0; }
    }
    record Boleto() implements Method {
        public String code() { return "BOLETO"; }
        public long fee(long v) { return 350; }
    }
    record Card() implements Method {
        public String code() { return "CARD"; }
        public long fee(long v) {
            return v * 299 / 10_000;   // 2.99%
        }
    }
    // new method: one new class, nothing else changes
    record InstallmentPix(int n) implements Method {
        public String code() { return "PIX_3X"; }
        public long fee(long v) {
            return v * 149 / 10_000 * n;   // 1.49%
        }
    }

    // picks the method by its code
    static class Payments {
        final Map<String, Method> byCode;
        // in Spring: List<Method> with the @Components
        Payments(List<Method> methods) {
            byCode = methods.stream()
                .collect(Collectors.toMap(
                    Method::code, m -> m,
                    (a, b) -> {
                        throw new IllegalStateException(
                            "duplicate code: "
                            + a.code());
                    },
                    LinkedHashMap::new));
        }
    }

    public static void main(String[] args) {
        var p = new Payments(List.of(new Pix(),
            new Boleto(), new Card(),
            new InstallmentPix(3)));
        long order = 25_000;   // R$ 250.00
        for (Method m : p.byCode.values()) {
            long t = m.fee(order);
            System.out.printf("%-7s fee R$ %d.%02d%n",
                m.code(), t / 100, t % 100);
        }
        try {
            new Payments(
                List.of(new Pix(), new Pix()));
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
34 = "Spring injects every bean that implements the interface; the new method joins just by existing."
39 = "Without the merge function, toMap already throws IllegalStateException on a duplicate key; the merge only makes the message clear. Failure at startup, not at 3 a.m."
```

```kotlin name=strategy.kt
interface Method {
    val code: String
    fun fee(cents: Long): Long
}

object Pix : Method {
    override val code = "PIX"
    override fun fee(cents: Long) = 0L
}

object Boleto : Method {
    override val code = "BOLETO"
    override fun fee(cents: Long) = 350L
}

object Card : Method {
    override val code = "CARD"
    override fun fee(cents: Long) =
        cents * 299 / 10_000 // 2.99%
}

// new method: one new class, nothing else changes
class InstallmentPix(private val n: Int) : Method {
    override val code = "PIX_3X"
    override fun fee(cents: Long) =
        cents * 149 / 10_000 * n // 1.49%
}

// picks the method by its code
class Payments(methods: List<Method>) {
    val byCode: Map<String, Method> = buildMap {
        for (m in methods) {
            val old = put(m.code, m)
            check(old == null) { "duplicate code: ${m.code}" }
        }
    }
}

fun main() {
    val p = Payments(
        listOf(Pix, Boleto, Card, InstallmentPix(3)))
    val order = 25_000L // R$ 250.00
    for (m in p.byCode.values) {
        val t = m.fee(order)
        println("%-7s fee R$ %d.%02d".format(
            m.code, t / 100, t % 100))
    }
    try {
        Payments(listOf(Pix, Pix))
    } catch (e: IllegalStateException) {
        println(e.message)
    }
}
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
30 = "No container here: whoever assembles the app passes the list; a new method is one more item in it."
33 = "`associateBy` would silently keep the last one; `put` returns the previous value, so the duplicate fails at startup, not at 3 a.m."
```

```python name=strategy.py
from typing import Protocol


class Method(Protocol):
    code: str

    def fee(self, cents: int) -> int: ...


class Pix:
    code = "PIX"

    def fee(self, cents: int) -> int:
        return 0


class Boleto:
    code = "BOLETO"

    def fee(self, cents: int) -> int:
        return 350


class Card:
    code = "CARD"

    def fee(self, cents: int) -> int:
        return cents * 299 // 10_000  # 2.99%


# new method: one new class, nothing else changes
class InstallmentPix:
    code = "PIX_3X"

    def __init__(self, n: int) -> None:
        self.n = n

    def fee(self, cents: int) -> int:
        return cents * 149 // 10_000 * self.n


# picks the method by its code
class Payments:
    # the list comes from whoever assembles the app
    def __init__(self, methods: list[Method]) -> None:
        self.by_code: dict[str, Method] = {}
        for m in methods:
            if m.code in self.by_code:
                raise ValueError(f"duplicate code: {m.code}")
            self.by_code[m.code] = m


p = Payments([Pix(), Boleto(), Card(), InstallmentPix(3)])
order = 25_000  # R$ 250.00
for m in p.by_code.values():
    reais, cents = divmod(m.fee(order), 100)
    print(f"{m.code:<7} fee R$ {reais}.{cents:02}")
try:
    Payments([Pix(), Pix()])
except ValueError as e:
    print(e)
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
48 = "Assigning to a `dict` key that already exists replaces the value without any error: without this check, the second one would silently win."
53 = "No container here: whoever assembles the app passes the list; a new method is one more item in it."
```

```typescript name=strategy.ts
interface Method {
  readonly code: string;
  fee(cents: number): number;
}
class Pix implements Method {
  readonly code = "PIX";
  fee(): number { return 0; }
}
class Boleto implements Method {
  readonly code = "BOLETO";
  fee(): number { return 350; }
}
class Card implements Method {
  readonly code = "CARD";
  fee(v: number): number {
    return Math.floor((v * 299) / 10_000); // 2.99%
  }
}
// new method: one new class, nothing else changes
class InstallmentPix implements Method {
  readonly code = "PIX_3X";
  readonly n: number;
  constructor(n: number) { this.n = n; }
  fee(v: number): number {
    return Math.floor((v * 149) / 10_000) * this.n;
  }
}

// picks the method by its code
class Payments {
  readonly byCode = new Map<string, Method>();
  // the list comes from whoever assembles the app
  constructor(methods: Method[]) {
    for (const m of methods) {
      if (this.byCode.has(m.code))
        throw new Error("duplicate code: " + m.code);
      this.byCode.set(m.code, m);
    }
  }
}

const p = new Payments([new Pix(), new Boleto(),
  new Card(), new InstallmentPix(3)]);
const order = 25_000; // R$ 250.00
for (const m of p.byCode.values()) {
  const t = m.fee(order);
  const cents = String(t % 100).padStart(2, "0");
  console.log(m.code.padEnd(7),
    `fee R$ ${Math.floor(t / 100)}.${cents}`);
}
try {
  new Payments([new Pix(), new Pix()]);
} catch (e) {
  console.log((e as Error).message);
}
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
33 = "No container here: whoever assembles the app passes the list; a new method is one more item in it."
36 = "`Map.set` on a key that already exists replaces the value without any error: without this check, the second one would silently win."
```

```go name=strategy.go
package main

import "fmt"

type Method interface {
	Code() string
	Fee(cents int64) int64
}

type Pix struct{}

func (Pix) Code() string    { return "PIX" }
func (Pix) Fee(int64) int64 { return 0 }

type Boleto struct{}

func (Boleto) Code() string    { return "BOLETO" }
func (Boleto) Fee(int64) int64 { return 350 }

type Card struct{}

func (Card) Code() string      { return "CARD" }
func (Card) Fee(v int64) int64 { return v * 299 / 10_000 } // 2.99%

// new method: one new type, nothing else changes
type InstallmentPix struct{ N int64 }

func (InstallmentPix) Code() string { return "PIX_3X" }
func (p InstallmentPix) Fee(v int64) int64 {
	return v * 149 / 10_000 * p.N // 1.49%
}

// picks the method by its code
func NewPayments(methods ...Method) (map[string]Method, error) {
	byCode := map[string]Method{}
	for _, m := range methods {
		if _, taken := byCode[m.Code()]; taken {
			return nil, fmt.Errorf("duplicate code: %s", m.Code())
		}
		byCode[m.Code()] = m
	}
	return byCode, nil
}

func main() {
	methods := []Method{Pix{}, Boleto{}, Card{}, InstallmentPix{3}}
	byCode, err := NewPayments(methods...)
	if err != nil {
		panic(err)
	}
	const order = 25_000 // R$ 250.00
	for _, m := range methods {
		t := byCode[m.Code()].Fee(order)
		fmt.Printf("%-7s fee R$ %d.%02d\n", m.Code(), t/100, t%100)
	}
	if _, err := NewPayments(Pix{}, Pix{}); err != nil {
		fmt.Println(err)
	}
}
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
46 = "Go does not collect implementations by itself: the new type also has to go into this list."
37 = "Writing a repeated map key overwrites silently; without this check, startup would not fail."
```

```csharp name=strategy.cs
using System.Globalization;

// in ASP.NET Core: one registration per class, and the
// constructor receives an IEnumerable with all of them
var p = new Payments([new Pix(), new Boleto(),
    new Card(), new InstallmentPix(3)]);
var culture = CultureInfo.GetCultureInfo("en-US");
long order = 25_000;   // R$ 250.00
foreach (var m in p.ByCode.Values)
{
    var t = m.Fee(order) / 100m;
    Console.WriteLine(string.Create(culture, $"{m.Code,-7} fee R$ {t:F2}"));
}
try
{
    _ = new Payments([new Pix(), new Pix()]);
}
catch (ArgumentException)
{
    Console.WriteLine("duplicate code: PIX");
}

interface IMethod
{
    string Code { get; }
    long Fee(long cents);
}
sealed class Pix : IMethod
{
    public string Code => "PIX";
    public long Fee(long v) => 0;
}
sealed class Boleto : IMethod
{
    public string Code => "BOLETO";
    public long Fee(long v) => 350;
}
sealed class Card : IMethod
{
    public string Code => "CARD";
    public long Fee(long v) => v * 299 / 10_000;   // 2.99%
}
// new method: one new class, nothing else changes
sealed class InstallmentPix(int n) : IMethod
{
    public string Code => "PIX_3X";
    public long Fee(long v) => v * 149 / 10_000 * n;   // 1.49%
}

// picks the method by its code
sealed class Payments(IEnumerable<IMethod> methods)
{
    public Dictionary<string, IMethod> ByCode { get; } =
        methods.ToDictionary(m => m.Code);
}
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
5 = "In the app, `services.AddSingleton<IMethod, Pix>()` and friends replace this list; the constructor stays the same."
54 = "`ToDictionary` throws `ArgumentException` on a repeated key: the failure shows up as soon as `Payments` is built."
```

```ruby name=strategy.rb
class Pix
  def code = "PIX"

  def fee(_cents) = 0
end

class Boleto
  def code = "BOLETO"

  def fee(_cents) = 350
end

class Card
  def code = "CARD"

  # 2.99%
  def fee(cents) = cents * 299 / 10_000
end

# new method: one new class, nothing else changes
class InstallmentPix
  def initialize(times) = @times = times

  def code = "PIX_3X"

  # 1.49%
  def fee(cents) = cents * 149 / 10_000 * @times
end

# picks the method by its code
class Payments
  attr_reader :by_code

  # the list comes from whoever builds the application
  def initialize(list)
    @by_code = {}
    list.each do |m|
      raise ArgumentError, "duplicate code: #{m.code}" if @by_code[m.code]

      @by_code[m.code] = m
    end
  end
end

payments = Payments.new([Pix.new, Boleto.new, Card.new,
                         InstallmentPix.new(3)])
order = 25_000 # R$ 250.00
payments.by_code.each_value do |m|
  reais, cents = m.fee(order).divmod(100)
  puts "#{m.code.ljust(7)} fee R$ #{reais}.#{format("%02d", cents)}"
end
begin
  Payments.new([Pix.new, Pix.new])
rescue ArgumentError => e
  puts e.message
end
```

```output
PIX     fee R$ 0.00
BOLETO  fee R$ 3.50
CARD    fee R$ 7.47
PIX_3X  fee R$ 11.16
duplicate code: PIX
```

```notes
35 = "No container here: whoever builds the application passes the list; a new method is one more item in it."
38 = "Writing to a Hash key that already exists replaces the value with no error: without this check, the second one would silently win."
```

# Pick by the axis that changes

- Strategy makes adding types easy; a switch over sealed types makes adding operations easy.
- I pick by the axis that changes most.
- Without a default, a new type in permits breaks compilation wherever it is not handled.

## ideia.md

```md
# Two axes: types and operations
Strategy makes a **new type** cheap, but a **new operation** edits every class.
`sealed interface` + pattern switch (Java 21) does the opposite: a new operation is one method, in one place.
Types fixed by regulation and a new operation every week (report, tax, export)? sealed.
**Pick by the axis that changes most.**
```

```ruby name=ideia.md
# Two axes: types and operations
Strategy makes a **new type** cheap, but a **new operation** edits every class.
`Data` types + `case/in` do the opposite: a new operation is one method, in one place.
Ruby checks no coverage ahead: without `else`, a forgotten type raises `NoMatchingPatternError` when it reaches that line.
Types fixed by regulation and a new operation every week (report, tax, export)? `case/in`.
**Pick by the axis that changes most.**
```

```panel
kind = "table"
title = "What each change costs"
caption = "The plain if-else has neither guarantee."
header = ["Change", "Strategy", "sealed + switch"]
rows = [
  ["new type", "1 new class", "every switch changes (the compiler points them out)"],
  ["new operation", "every class changes", "1 new method"],
]
```

## Taxes.java

```java
import java.util.List;

public class Taxes {
    sealed interface Payment
        permits Pix, Boleto, Card {}
    record Pix(long v) implements Payment {}
    record Boleto(long v) implements Payment {}
    record Card(long v) implements Payment {}

    // illustrative rates, in cents
    static long tax(Payment p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> b.v() * 2 / 100;
            case Card c -> c.v() * 5 / 100;
        };
    }

    // new operation: one method, no record changes
    static int daysToClear(Payment p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> 2;
            case Card c -> 30;
        };
    }

    public static void main(String[] args) {
        List<Payment> ps = List.of(new Pix(10_000),
            new Boleto(10_000), new Card(10_000));
        for (Payment p : ps)
            System.out.printf(
                "%-6s tax %3d days %d%n",
                p.getClass().getSimpleName(),
                tax(p), daysToClear(p));
    }
}
```

```output
Pix    tax   0 days 0
Boleto tax 200 days 2
Card   tax 500 days 30
```

```notes
12 = "No default. Add Debit to permits and javac flags it: the switch expression does not cover all possible input values."
19 = "With Strategy, this operation would be a new method on the interface and on each of the classes."
```

```kotlin name=taxes.kt
sealed interface Payment { val v: Long }
data class Pix(override val v: Long) : Payment
data class Boleto(override val v: Long) : Payment
data class Card(override val v: Long) : Payment

// illustrative rates, in cents
fun tax(p: Payment): Long = when (p) {
    is Pix -> 0
    is Boleto -> p.v * 2 / 100
    is Card -> p.v * 5 / 100
}

// new operation: one function, no class changes
fun daysToClear(p: Payment): Int = when (p) {
    is Pix -> 0
    is Boleto -> 2
    is Card -> 30
}

fun main() {
    val ps = listOf(Pix(10_000), Boleto(10_000), Card(10_000))
    for (p in ps) {
        println("%-6s tax %3d days %d".format(
            p::class.simpleName, tax(p), daysToClear(p)))
    }
}
```

```output
Pix    tax   0 days 0
Boleto tax 200 days 2
Card   tax 500 days 30
```

```notes
7 = "No `else`. Add a `Debit` subclass and the compiler flags this `when` until it handles it."
14 = "With Strategy, this operation would be a new method on the interface and on each of the classes."
```

```python name=taxes.py
from dataclasses import dataclass


@dataclass
class Pix:
    v: int


@dataclass
class Boleto:
    v: int


@dataclass
class Card:
    v: int


Payment = Pix | Boleto | Card


# illustrative rates, in cents
def tax(p: Payment) -> int:
    match p:
        case Pix():
            return 0
        case Boleto(v):
            return v * 2 // 100
        case Card(v):
            return v * 5 // 100


# new operation: one function, no type changes
def days_to_clear(p: Payment) -> int:
    match p:
        case Pix():
            return 0
        case Boleto():
            return 2
        case Card():
            return 30


ps: list[Payment] = [Pix(10_000), Boleto(10_000), Card(10_000)]
for p in ps:
    name = type(p).__name__
    print(f"{name:<6} tax {tax(p):>3} days {days_to_clear(p)}")
```

```output
Pix    tax   0 days 0
Boleto tax 200 days 2
Card   tax 500 days 30
```

```notes
24 = "No `case _`. Add `Debit` to `Payment` and `mypy --strict` flags it: `Missing return statement`."
34 = "With Strategy, this operation would be a new method on the protocol and on each of the classes."
```

```typescript name=taxes.ts
type Payment =
  | { kind: "Pix"; v: number }
  | { kind: "Boleto"; v: number }
  | { kind: "Card"; v: number };

// illustrative rates, in cents
function tax(p: Payment): number {
  switch (p.kind) {
    case "Pix": return 0;
    case "Boleto": return Math.floor((p.v * 2) / 100);
    case "Card": return Math.floor((p.v * 5) / 100);
  }
}

// new operation: one function, no type changes
function daysToClear(p: Payment): number {
  switch (p.kind) {
    case "Pix": return 0;
    case "Boleto": return 2;
    case "Card": return 30;
  }
}

const ps: Payment[] = [
  { kind: "Pix", v: 10_000 },
  { kind: "Boleto", v: 10_000 },
  { kind: "Card", v: 10_000 },
];
for (const p of ps) {
  const t = String(tax(p)).padStart(3);
  console.log(
    `${p.kind.padEnd(6)} tax ${t} days ${daysToClear(p)}`);
}
```

```output
Pix    tax   0 days 0
Boleto tax 200 days 2
Card   tax 500 days 30
```

```notes
8 = "No `default`. Add `Debit` to `Payment` and `tsc` flags it: `Function lacks ending return statement and return type does not include 'undefined'.`"
16 = "With Strategy, this operation would be a new method on the interface and on each of the classes."
```

```go name=taxes.go
package main

import "fmt"

type Payment interface{ Accept(Operation) }

// one method per type: an operation must handle them all
type Operation interface {
	Pix(Pix)
	Boleto(Boleto)
	Card(Card)
}

type Pix struct{ V int64 }
type Boleto struct{ V int64 }
type Card struct{ V int64 }

func (p Pix) Accept(o Operation)    { o.Pix(p) }
func (b Boleto) Accept(o Operation) { o.Boleto(b) }
func (c Card) Accept(o Operation)   { o.Card(c) }

// illustrative rates, in cents
type Tax struct{ Cents int64 }

func (t *Tax) Pix(Pix)         { t.Cents = 0 }
func (t *Tax) Boleto(b Boleto) { t.Cents = b.V * 2 / 100 }
func (t *Tax) Card(c Card)     { t.Cents = c.V * 5 / 100 }

// new operation: one new type, no payment changes
type DaysToClear struct{ Days int }

func (d *DaysToClear) Pix(Pix)       { d.Days = 0 }
func (d *DaysToClear) Boleto(Boleto) { d.Days = 2 }
func (d *DaysToClear) Card(Card)     { d.Days = 30 }

func main() {
	ps := []Payment{Pix{10_000}, Boleto{10_000}, Card{10_000}}
	for _, p := range ps {
		var t Tax
		var d DaysToClear
		p.Accept(&t)
		p.Accept(&d)
		fmt.Printf("%-11s tax %3d days %d\n",
			fmt.Sprintf("%T", p), t.Cents, d.Days)
	}
}
```

```output
main.Pix    tax   0 days 0
main.Boleto tax 200 days 2
main.Card   tax 500 days 30
```

```notes
8 = "Add Debit: its Accept needs a new method here, and every operation stops compiling until it has one. A plain type switch would still compile."
30 = "With Strategy, this operation would be a new method on the interface and on each of the types."
```

```csharp name=taxes.cs
Payment[] ps = [new Pix(10_000), new Boleto(10_000), new Card(10_000)];
foreach (var p in ps)
{
    Console.WriteLine($"{Name(p),-6} tax {Tax(p),3} days {DaysToClear(p)}");
}

// illustrative rates, in cents
static long Tax(Payment p) => p switch
{
    Pix => 0,
    Boleto b => b.V * 2 / 100,
    Card c => c.V * 5 / 100,
};

// new operation: one method, no record changes
static int DaysToClear(Payment p) => p switch
{
    Pix => 0,
    Boleto => 2,
    Card => 30,
};

static string Name(Payment p) => p switch
{
    Pix => "Pix",
    Boleto => "Boleto",
    Card => "Card",
};

record Pix(long V);
record Boleto(long V);
record Card(long V);
union Payment(Pix, Boleto, Card);
```

```output
Pix    tax   0 days 0
Boleto tax 200 days 2
Card   tax 500 days 30
```

```notes
12 = "No `_` arm. Add `Debit` to the union and the compiler warns with CS8509 on this switch."
16 = "With Strategy, this operation would be a new member on the interface and on each of the classes."
```

```ruby name=taxes.rb
Pix = Data.define(:cents)
Boleto = Data.define(:cents)
Card = Data.define(:cents)

# illustrative rates, in cents
def tax(payment)
  case payment
  in Pix then 0
  in Boleto(cents:) then cents * 2 / 100
  in Card(cents:) then cents * 5 / 100
  end
end

# new operation: one method, no type changes
def days_to_clear(payment)
  case payment
  in Pix then 0
  in Boleto then 2
  in Card then 30
  end
end

[Pix.new(10_000), Boleto.new(10_000), Card.new(10_000)].each do |p|
  days = days_to_clear(p)
  puts "#{p.class.name.ljust(6)} tax #{format("%3d", tax(p))} days #{days}"
end
```

```output
Pix    tax   0 days 0
Boleto tax 200 days 2
Card   tax 500 days 30
```

```notes
7 = "No `else`: give `tax` a type it does not list and `case/in` raises `NoMatchingPatternError`."
15 = "With Strategy, this operation would be a new method in each of the classes."
```

```panel
kind = "list"
track = "java"
title = "Try it"
items = [
  "Delete `case Card c -> 30;` and run: `Taxes.java:21: error: the switch expression does not cover all possible input values`.",
  "With `default` or `case Payment p`, the new type slips through silently.",
]
```

```panel
kind = "list"
track = "kotlin"
title = "Try it"
items = [
  "Delete `is Card -> p.v * 5 / 100` from `tax` and compile: `taxes.kt:7:29: error: 'when' expression must be exhaustive. Add the 'is Card' branch or an 'else' branch.`.",
  "With `else`, the new type slips through silently.",
]
```

```panel
kind = "list"
track = "ruby"
title = "Try it"
items = [
  "Delete `in Card then 30` and run: after the Pix and Boleto lines, the script stops with `NoMatchingPatternError`.",
  "With an `else`, the new type passes silently.",
]
```

# Build and receive objects

- A factory hides which class is born; each @Bean is one.
- A builder for many optionals, with validation in the compact constructor, so build() never returns garbage.
- The dependency comes in the constructor: getBean in the middle of a method is a Service Locator and fails in production, not at startup.

## ideia.md

```md
# Ask for it ready-made or assemble it step by step
At the pizzeria you ask for "one pepperoni" and the kitchen decides how: **factory**.
At the build-your-own sandwich shop, each step has a name, and what you skip stays at the default: **builder**.
A factory hides which class is born: `List.of`, `Duration.ofSeconds`. It has a name and can return an existing object or a subtype. Each `@Bean` is a factory method.
A builder serves many optionals: `new Charge("P-1", 1990, null, null, true)` says nothing. You already use `RestClient.builder()` and `ResponseEntity.status(201).body(...)`.
With two or three required fields, a constructor or static factory is enough.
The dependency comes in the constructor. `getBean` in the middle of a method is a **Service Locator**.
```

```notes
5 = "Effective Java, items 1 and 2: prefer a static factory to a constructor; a builder when there are many parameters."
```

```ruby name=ideia.md
# Ask for it ready-made or assemble it step by step
At the pizzeria you ask for "one pepperoni" and the kitchen decides how: **factory**.
At the build-your-own sandwich shop, each step has a name, and what you skip stays at the default: **builder**.
A factory hides how an object is born: `Set[1, 2]`, `Time.at(0)`. It has a name and can return an existing object or a subclass.
A builder serves many optionals: `Charge.new("P-1", 1990, nil, nil, true)` says nothing. Ruby rarely needs one: keyword arguments with defaults name each value.
With two or three required values, a plain `new` is enough.
The dependency comes in `initialize`. Fetching it from a global registry in the middle of a method is a **Service Locator**.
```

```notes
5 = "A keyword left out takes its default; one the method does not declare raises `ArgumentError`."
```

## Charge.java

```java
import java.time.LocalDate;
import java.util.Objects;

public record Charge(String order, long amount,
        String method, LocalDate dueDate) {
    public Charge {   // compact constructor
        Objects.requireNonNull(order, "order");
        Objects.requireNonNull(method, "method");
        if (amount <= 0) throw new
            IllegalArgumentException(
                "amount must be positive");
    }

    public static Builder builder() {
        return new Builder();
    }

    public static final class Builder {
        private String order;
        private long amount;
        private String method = "PIX";
        private LocalDate dueDate;
        public Builder order(String o) {
            order = o; return this;
        }
        public Builder amount(long a) {
            amount = a; return this;
        }
        public Builder method(String m) {
            method = m; return this;
        }
        public Builder dueDate(LocalDate d) {
            dueDate = d; return this;
        }
        public Charge build() {
            return new Charge(order, amount,
                method, dueDate);
        }
    }

    public static void main(String[] args) {
        System.out.println(Charge.builder()
            .order("P-1").amount(1990).build());
        try {
            Charge.builder().order("P-2").build();
        } catch (IllegalArgumentException e) {
            System.out.println("build() refused: "
                + e.getMessage());
        }
    }
}
```

```output
Charge[order=P-1, amount=1990, method=PIX, dueDate=null]
build() refused: amount must be positive
```

```notes
6 = "Runs on every new, including the one in build(): no Charge is born invalid."
21 = "Default in the builder: only whoever needs to changes it."
```

```kotlin name=charge.kt
import java.time.LocalDate

data class Charge(
    val order: String,
    val amount: Long,
    val method: String = "PIX",
    val dueDate: LocalDate? = null,
) {
    init {
        require(amount > 0) { "amount must be positive" }
    }
}

fun main() {
    println(Charge(order = "P-1", amount = 1990))
    try {
        Charge(order = "P-2", amount = 0)
    } catch (e: IllegalArgumentException) {
        println("refused: ${e.message}")
    }
}
```

```output
Charge(order=P-1, amount=1990, method=PIX, dueDate=null)
refused: amount must be positive
```

```notes
6 = "A default in the constructor: only whoever needs it changes it."
9 = "`init` runs on every construction: no Charge is born invalid."
15 = "Named arguments and defaults do what a builder does in Java."
```

```python name=charge.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Charge:
    order: str
    amount: int
    method: str
    due_date: str | None


# defaults and validation in one place
def create_charge(*, order: str, amount: int, method: str = "PIX",
                  due_date: str | None = None) -> Charge:
    if amount <= 0:
        raise ValueError("amount must be positive")
    return Charge(order, amount, method, due_date)


print(create_charge(order="P-1", amount=1990))
try:
    create_charge(order="P-2", amount=0)
except ValueError as e:
    print(f"create_charge() refused: {e}")
```

```output
Charge(order='P-1', amount=1990, method='PIX', due_date=None)
create_charge() refused: amount must be positive
```

```notes
13 = "No default: leaving `amount` out raises `TypeError` on the call. The value is checked at run time, because the type hint does not see it."
14 = "Default in the signature: only whoever needs to changes it."
15 = "Runs on every `create_charge()` call. Building `Charge(...)` directly skips it: the type hint does not check the value."
```

```typescript name=charge.ts
type Charge = Readonly<{
  order: string;
  amount: number;
  method: string;
  dueDate: string | null;
}>;
type ChargeInput = {
  order: string;
  amount: number;
  method?: string;
  dueDate?: string;
};

// defaults and validation in one place
function createCharge({ order, amount,
    method = "PIX", dueDate }: ChargeInput): Charge {
  if (!Number.isInteger(amount) || amount <= 0)
    throw new Error("amount must be positive");
  return { order, amount, method,
    dueDate: dueDate ?? null };
}

console.log(createCharge({ order: "P-1", amount: 1990 }));
try {
  createCharge({ order: "P-2", amount: 0 });
} catch (e) {
  console.log("createCharge() refused: "
    + (e as Error).message);
}
```

```output
{ order: 'P-1', amount: 1990, method: 'PIX', dueDate: null }
createCharge() refused: amount must be positive
```

```notes
9 = "No `?`: leaving `amount` out does not compile. The value is checked at run time, because the type does not see it."
16 = "Default in the destructuring: only whoever needs to changes it."
17 = "Runs on every `createCharge()` call. A literal annotated as `Charge` skips it: the type checks the shape, not the value."
```

```go name=charge.go
package main

import (
	"errors"
	"fmt"
	"time"
)

type Charge struct {
	Order   string
	Amount  int64
	Method  string
	DueDate *time.Time
}

type Option func(*Charge)

func WithMethod(m string) Option { return func(c *Charge) { c.Method = m } }

func WithDueDate(d time.Time) Option {
	return func(c *Charge) { c.DueDate = &d }
}

func NewCharge(order string, amount int64, opts ...Option) (Charge, error) {
	c := Charge{Order: order, Amount: amount, Method: "PIX"}
	for _, opt := range opts {
		opt(&c)
	}
	if c.Order == "" || c.Method == "" {
		return Charge{}, errors.New("order and method are required")
	}
	if c.Amount <= 0 {
		return Charge{}, errors.New("amount must be positive")
	}
	return c, nil
}

func main() {
	c, err := NewCharge("P-1", 1990)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%+v\n", c)
	if _, err := NewCharge("P-2", 0); err != nil {
		fmt.Println("NewCharge refused:", err)
	}
}
```

```output
{Order:P-1 Amount:1990 Method:PIX DueDate:<nil>}
NewCharge refused: amount must be positive
```

```notes
25 = "Default set before the options: only whoever needs to changes it. These option functions play the builder's role."
32 = "Runs after the options: NewCharge never returns an invalid charge. A Charge{} literal goes around it."
```

```csharp name=charge.cs
Console.WriteLine(new Charge { Order = "P-1", Amount = 1990 });
try
{
    Console.WriteLine(new Charge { Order = "P-2", Amount = 0 });
}
catch (ArgumentOutOfRangeException)
{
    Console.WriteLine("object refused: the amount must be positive");
}

record Charge
{
    public required string Order { get; init; }

    public required long Amount
    {
        get;
        init
        {
            ArgumentOutOfRangeException.ThrowIfNegativeOrZero(value);
            field = value;
        }
    }

    public string Method { get; init; } = "PIX";
    public DateOnly? DueDate { get; init; }
}
```

```output
Charge { Order = P-1, Amount = 1990, Method = PIX, DueDate =  }
object refused: the amount must be positive
```

```notes
20 = "The check lives in the property, so a bad amount never gets in, whoever writes the initializer."
25 = "Default on the property: only whoever needs to changes it. With `required`, named members do the builder's job."
```

```ruby name=charge.rb
Charge = Data.define(:order, :amount, :payment_method, :due_date) do
  # defaults and validation in one place
  def initialize(order:, amount:, payment_method: "PIX", due_date: nil)
    raise ArgumentError, "amount must be positive" unless amount.positive?

    super
  end
end

puts Charge.new(order: "P-1", amount: 1990).inspect
begin
  Charge.new(order: "P-2", amount: 0)
rescue ArgumentError => e
  puts "Charge.new refused: #{e.message}"
end
```

```output
#<data Charge order="P-1", amount=1990, payment_method="PIX", due_date=nil>
Charge.new refused: amount must be positive
```

```notes
3 = "Keyword arguments and defaults do the job of a builder."
```

## incidente-builder.log

{{quiz:c3-incident-1}}

# Wrap and notify

- Decorator adds and stacks, Proxy controls access, Adapter swaps the interface; the first two have the same shape.
- In a retry decorator, the operation must be idempotent, or it charges twice.
- @EventListener runs inside the transaction; an external effect goes in a @TransactionalEventListener after the commit.

## ideia.md

```md
# Wrap without touching, notify without knowing
The gift gets a box, paper and ribbon: each layer adds, and the order matters. The plug adapter adds nothing: it only fits.
- **Decorator**: same interface, adds and stacks: `new BufferedReader(new FileReader(f))`.
- **Proxy**: same shape, but controls access: Spring puts one in front of the `@Transactional` bean.
- **Adapter**: swaps the interface. The gateway's SDK (Software Development Kit) sits behind your `Gateway` interface.
- **Observer**: the publisher does not know the listeners: `ApplicationEventPublisher` and `@EventListener`.
- **Template Method**: the base fixes the script and you fill in one step.
```

```notes
4 = "It is the object Spring injects in place of your bean; only what goes through it is intercepted."
6 = "`@EventListener` runs right away, on the same thread and inside the publisher's transaction. `@TransactionalEventListener` waits for the transaction: by default, it only runs after the commit."
```

```ruby name=ideia.md
# Wrap without touching, notify without knowing
The gift gets a box, paper and ribbon: each layer adds, and the order matters. The plug adapter adds nothing: it only fits.
- **Decorator**: same interface, adds and stacks: `Zlib::GzipWriter.new(file)`.
- **Proxy**: same shape, but controls access: a `has_many` association stands in for the list and loads it on first use.
- **Adapter**: swaps the interface. The gateway's gem sits behind your own `Gateway` object.
- **Observer**: the publisher does not know the listeners: `ActiveSupport::Notifications`.
- **Template Method**: the base fixes the script and you fill in one step.
```

```notes
4 = "`customer.orders` runs no query until you use the list."
6 = "`instrument` calls its subscribers right away, on the same thread as the publisher."
```

```panel
kind = "table"
track = "java"
title = "Where Spring and Java already use them"
header = ["Pattern", "Where"]
rows = [
  ["Strategy", "Comparator, PasswordEncoder, injected List of implementations"],
  ["Factory", "BeanFactory, @Bean methods, List.of"],
  ["Builder", "RestClient.builder(), ResponseEntity, HttpSecurity"],
  ["Decorator / Proxy", "proxies of @Transactional, @Async, @Cacheable; BufferedReader"],
  ["Adapter", "HandlerAdapter; InputStreamReader"],
  ["Observer", "ApplicationEventPublisher, @EventListener"],
  ["Template Method", "OncePerRequestFilter; by callback, JdbcTemplate and TransactionTemplate"],
]
```

```panel
kind = "table"
track = "ruby"
title = "Where Ruby and Rails already use them"
header = ["Pattern", "Where"]
rows = [
  ["Strategy", "blocks for sort_by and min_by"],
  ["Factory", "Set[], Time.at"],
  ["Builder", "the Active Record query chain: where, order, limit"],
  ["Decorator / Proxy", "Zlib::GzipWriter; association proxies"],
  ["Adapter", "Active Record database adapters"],
  ["Observer", "ActiveSupport::Notifications, model callbacks"],
  ["Template Method", "Active Job: you write perform; Comparable: you write <=>"],
]
```

## Wrapping.java

```java
import java.util.*;

public class Wrapping {
    interface Gateway {
        String charge(String order, long cents);
    }

    // charges and loses the 1st response on the way
    static class FlakyGateway implements Gateway {
        final List<String> effective = new ArrayList<>();
        final Map<String, String> byKey =
            new HashMap<>();
        final boolean honorsKey;
        int calls = 0;
        FlakyGateway(boolean honorsKey) {
            this.honorsKey = honorsKey;
        }
        public String charge(String order, long c) {
            calls++;
            if (honorsKey
                    && byKey.containsKey(order))
                return byKey.get(order);
            String id = "CB-" + (effective.size() + 1);
            effective.add(id + " (" + order + ")");
            byKey.put(order, id);
            if (calls == 1)
                throw new RuntimeException(
                    "timeout reading the response");
            return id;
        }
    }

    record WithLog(Gateway target) implements Gateway {
        public String charge(String order, long c) {
            System.out.println("  log: " + order);
            String r = target.charge(order, c);
            System.out.println("  log: ok " + r);
            return r;
        }
    }

    record WithRetry(Gateway target, int attempts)
            implements Gateway {
        public String charge(String order, long c) {
            for (int i = 1; ; i++) {
                try {
                    return target.charge(order, c);
                } catch (RuntimeException e) {
                    System.out.println(
                        "  retry: " + i + " failed");
                    if (i == attempts) throw e;
                }
            }
        }
    }

    static void run(String order, boolean key) {
        var gw = new FlakyGateway(key);
        Gateway g = new WithLog(new WithRetry(gw, 3));
        g.charge(order, 19_990);
        System.out.println("effective charges: "
            + gw.effective);
    }

    public static void main(String[] args) {
        System.out.println("== without key");
        run("P-7", false);
        System.out.println("== with key");
        run("P-8", true);
    }
}
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7), CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
27 = "The gateway charged; the caller does not know. Repeating charges again."
59 = "Every layer has the same interface: stack them in any order; the order changes what each sees."
```

```kotlin name=wrapping.kt
interface Gateway {
    fun charge(order: String, cents: Long): String
}

// charges and loses the 1st response on the way
class FlakyGateway(private val honorsKey: Boolean) : Gateway {
    val effective = mutableListOf<String>()
    private val byKey = mutableMapOf<String, String>()
    private var calls = 0

    override fun charge(order: String, cents: Long): String {
        calls++
        if (honorsKey) byKey[order]?.let { return it }
        val id = "CB-${effective.size + 1}"
        effective += "$id ($order)"
        byKey[order] = id
        if (calls == 1)
            throw RuntimeException("timeout reading the response")
        return id
    }
}

class WithLog(private val target: Gateway) : Gateway {
    override fun charge(order: String, cents: Long): String {
        println("  log: $order")
        val r = target.charge(order, cents)
        println("  log: ok $r")
        return r
    }
}

class WithRetry(
    private val target: Gateway,
    private val attempts: Int,
) : Gateway {
    override fun charge(order: String, cents: Long): String {
        var i = 1
        while (true) {
            try {
                return target.charge(order, cents)
            } catch (e: RuntimeException) {
                println("  retry: $i failed")
                if (i++ == attempts) throw e
            }
        }
    }
}

fun run(order: String, key: Boolean) {
    val gw = FlakyGateway(key)
    val g: Gateway = WithLog(WithRetry(gw, 3))
    g.charge(order, 19_990)
    println("effective charges: ${gw.effective}")
}

fun main() {
    println("== without key")
    run("P-7", false)
    println("== with key")
    run("P-8", true)
}
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7), CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
17 = "The gateway charged; the caller does not know. Repeating charges again."
35 = "Every layer has the same interface: you can stack them in any order, and the order changes what each one sees."
```

```python name=wrapping.py
from typing import Protocol


class Gateway(Protocol):
    def charge(self, order: str, cents: int) -> str: ...


# charges and loses the 1st response on the way
class FlakyGateway:
    def __init__(self, honors_key: bool) -> None:
        self.honors_key = honors_key
        self.effective: list[str] = []
        self.by_key: dict[str, str] = {}
        self.calls = 0

    def charge(self, order: str, cents: int) -> str:
        self.calls += 1
        seen = self.by_key.get(order)
        if self.honors_key and seen is not None:
            return seen
        charge_id = f"CB-{len(self.effective) + 1}"
        self.effective.append(f"{charge_id} ({order})")
        self.by_key[order] = charge_id
        if self.calls == 1:
            raise TimeoutError("timeout reading the response")
        return charge_id


class WithLog:
    def __init__(self, target: Gateway) -> None:
        self.target = target

    def charge(self, order: str, cents: int) -> str:
        print(f"  log: {order}")
        r = self.target.charge(order, cents)
        print(f"  log: ok {r}")
        return r


class WithRetry:
    def __init__(self, target: Gateway, attempts: int) -> None:
        self.target = target
        self.attempts = attempts

    def charge(self, order: str, cents: int) -> str:
        for i in range(1, self.attempts):
            try:
                return self.target.charge(order, cents)
            except TimeoutError:
                print(f"  retry: {i} failed")
        return self.target.charge(order, cents)  # last attempt


def run(order: str, key: bool) -> None:
    gw = FlakyGateway(key)
    g = WithLog(WithRetry(gw, 3))
    g.charge(order, 19_990)
    print(f"effective charges: [{', '.join(gw.effective)}]")


print("== without key")
run("P-7", False)
print("== with key")
run("P-8", True)
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7), CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
25 = "The gateway charged; the caller does not know. Repeating charges again."
29 = "Every layer takes a `Gateway` and offers the same `charge`: stack them in any order; the order changes what each sees."
```

```typescript name=wrapping.ts
interface Gateway {
  charge(order: string, cents: number): Promise<string>;
}

// charges and loses the 1st response on the way
class FlakyGateway implements Gateway {
  readonly effective: string[] = [];
  readonly byKey = new Map<string, string>();
  readonly honorsKey: boolean;
  calls = 0;
  constructor(honorsKey: boolean) {
    this.honorsKey = honorsKey;
  }
  async charge(order: string): Promise<string> {
    this.calls++;
    const seen = this.byKey.get(order);
    if (this.honorsKey && seen !== undefined)
      return seen;
    const id = "CB-" + (this.effective.length + 1);
    this.effective.push(`${id} (${order})`);
    this.byKey.set(order, id);
    if (this.calls === 1)
      throw new Error("timeout reading the response");
    return id;
  }
}

function withLog(target: Gateway): Gateway {
  return {
    async charge(order, cents) {
      console.log("  log: " + order);
      const r = await target.charge(order, cents);
      console.log("  log: ok " + r);
      return r;
    },
  };
}

function withRetry(target: Gateway,
    attempts: number): Gateway {
  return {
    async charge(order, cents) {
      for (let i = 1; ; i++) {
        try {
          return await target.charge(order, cents);
        } catch (e) {
          console.log(`  retry: ${i} failed`);
          if (i === attempts) throw e;
        }
      }
    },
  };
}

async function run(order: string, key: boolean) {
  const gw = new FlakyGateway(key);
  const g = withLog(withRetry(gw, 3));
  await g.charge(order, 19_990);
  console.log("effective charges: ["
    + gw.effective.join(", ") + "]");
}

console.log("== without key");
await run("P-7", false);
console.log("== with key");
await run("P-8", true);
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7), CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
23 = "The gateway charged; the caller does not know. Repeating charges again."
28 = "Every layer takes a `Gateway` and returns a `Gateway`: stack them in any order; the order changes what each sees."
45 = "Without this `await`, the rejected promise leaves the `try` and the `catch` never runs."
```

```go name=wrapping.go
package main

import (
	"errors"
	"fmt"
)

type Gateway interface {
	Charge(order string, cents int64) (string, error)
}

// charges and loses the 1st response on the way
type FlakyGateway struct {
	effective []string
	byKey     map[string]string
	honorsKey bool
	calls     int
}

func (g *FlakyGateway) Charge(order string, c int64) (string, error) {
	g.calls++
	if id, seen := g.byKey[order]; seen && g.honorsKey {
		return id, nil
	}
	id := fmt.Sprintf("CB-%d", len(g.effective)+1)
	g.effective = append(g.effective, id+" ("+order+")")
	g.byKey[order] = id
	if g.calls == 1 {
		return "", errors.New("timeout reading the response")
	}
	return id, nil
}

type WithLog struct{ target Gateway }

func (w WithLog) Charge(order string, c int64) (string, error) {
	fmt.Println("  log:", order)
	r, err := w.target.Charge(order, c)
	if err == nil {
		fmt.Println("  log: ok", r)
	}
	return r, err
}

type WithRetry struct {
	target   Gateway
	attempts int
}

func (w WithRetry) Charge(order string, c int64) (string, error) {
	for i := 1; ; i++ {
		r, err := w.target.Charge(order, c)
		if err == nil {
			return r, nil
		}
		fmt.Println("  retry:", i, "failed")
		if i == w.attempts {
			return "", err
		}
	}
}

func run(order string, key bool) {
	gw := &FlakyGateway{byKey: map[string]string{}, honorsKey: key}
	g := WithLog{WithRetry{gw, 3}}
	if _, err := g.Charge(order, 19_990); err != nil {
		fmt.Println(err)
	}
	fmt.Println("effective charges:", gw.effective)
}

func main() {
	fmt.Println("== without key")
	run("P-7", false)
	fmt.Println("== with key")
	run("P-8", true)
}
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7) CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
29 = "The gateway charged; the caller does not know. Repeating charges again."
34 = "Every layer satisfies the same interface: stack them in any order; the order changes what each sees."
```

```csharp name=wrapping.cs
Console.WriteLine("== without key");
Run("P-7", false);
Console.WriteLine("== with key");
Run("P-8", true);

static void Run(string order, bool key)
{
    var gw = new FlakyGateway(key);
    IGateway g = new WithLog(new WithRetry(gw, 3));
    g.Charge(order, 19_990);
    Console.WriteLine($"effective charges: [{string.Join(", ", gw.Effective)}]");
}

interface IGateway
{
    string Charge(string order, long cents);
}

// charges and loses the 1st response on the way
sealed class FlakyGateway(bool honorsKey) : IGateway
{
    readonly Dictionary<string, string> byKey = [];
    public List<string> Effective { get; } = [];
    int calls;

    public string Charge(string order, long c)
    {
        calls++;
        if (honorsKey && byKey.TryGetValue(order, out var known))
        {
            return known;
        }
        var id = $"CB-{Effective.Count + 1}";
        Effective.Add($"{id} ({order})");
        byKey[order] = id;
        return calls == 1
            ? throw new TimeoutException("timeout reading the response")
            : id;
    }
}

sealed class WithLog(IGateway target) : IGateway
{
    public string Charge(string order, long c)
    {
        Console.WriteLine($"  log: {order}");
        var r = target.Charge(order, c);
        Console.WriteLine($"  log: ok {r}");
        return r;
    }
}

sealed class WithRetry(IGateway target, int attempts) : IGateway
{
    public string Charge(string order, long c)
    {
        for (var i = 1; ; i++)
        {
            try
            {
                return target.Charge(order, c);
            }
            catch (TimeoutException)
            {
                Console.WriteLine($"  retry: {i} failed");
                if (i == attempts) throw;
            }
        }
    }
}
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7), CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
9 = "Every layer has the same interface: stack them in any order; the order changes what each sees."
34 = "The gateway charged; the caller does not know. Repeating charges again."
```

```ruby name=wrapping.rb
require "timeout"

# charges and loses the 1st response on the way
class FlakyGateway
  attr_reader :effective

  def initialize(honors_key)
    @honors_key = honors_key
    @effective = []
    @by_key = {}
    @calls = 0
  end

  def charge(order, _cents)
    @calls += 1
    return @by_key[order] if @honors_key && @by_key.key?(order)

    id = "CB-#{@effective.size + 1}"
    @effective << "#{id} (#{order})"
    @by_key[order] = id
    raise Timeout::Error, "timeout reading the response" if @calls == 1

    id
  end
end

class WithLog
  def initialize(target) = @target = target

  def charge(order, cents)
    puts "  log: #{order}"
    result = @target.charge(order, cents)
    puts "  log: ok #{result}"
    result
  end
end

class WithRetry
  def initialize(target, attempts)
    @target = target
    @attempts = attempts
  end

  def charge(order, cents)
    attempt = 0
    begin
      attempt += 1
      @target.charge(order, cents)
    rescue Timeout::Error
      puts "  retry: #{attempt} failed"
      retry if attempt < @attempts
      raise
    end
  end
end

def run(order, key)
  gateway = FlakyGateway.new(key)
  wrapped = WithLog.new(WithRetry.new(gateway, 3))
  wrapped.charge(order, 19_990)
  puts "effective charges: [#{gateway.effective.join(", ")}]"
end

puts "== without key"
run("P-7", false)
puts "== with key"
run("P-8", true)
```

```output
== without key
  log: P-7
  retry: 1 failed
  log: ok CB-2
effective charges: [CB-1 (P-7), CB-2 (P-7)]
== with key
  log: P-8
  retry: 1 failed
  log: ok CB-1
effective charges: [CB-1 (P-8)]
```

```notes
21 = "The gateway charged; the caller does not know. Repeating charges again."
51 = "`retry` runs the `begin` block again; after the last attempt, `raise` sends the error up."
```

```panel
kind = "text"
title = "Retry only on an idempotent operation"
lines = [
  "A read timeout does not say whether the charge happened.",
  "With the key (the order id), the gateway returns the same response instead of charging again.",
]
```

## incidente-email.log

{{quiz:c4-incident-1}}

# The rest of the creational family

- A static factory has a name (of, valueOf); a factory method lets a subclass choose the class; an abstract factory returns a matching family.
- A Spring bean is a managed singleton; a hand-written static one is global state that tests cannot swap.
- A prototype is copied; a shallow copy still shares the mutable lists.

## idea.md

```md
# Who decides what gets born
- **Static factory** (`Money.ofReais(3)`): a clear name. Skip it when a constructor is plain enough.
- **Factory method**: an abstract `newParser()` that each subclass fills. Skip it with a single product.
- **Abstract factory**: one per payment provider, returning its client *and* its signature checker, so they never mix. Skip it for one product.
- **Singleton**: let the container do it. Skip `getInstance()`.
- **Prototype**: copy a configured object. Skip it if building is cheap.
```

```ruby name=idea.md
# Who decides what gets born
- **Static factory** (`Money.of_reais(3)`): a clear name. Skip it when `new` is plain enough.
- **Factory method**: a `new_parser` the base calls and each subclass fills. Skip it with a single product.
- **Abstract factory**: one per payment provider, returning its client *and* its signature checker, so they never mix. Skip it for one product.
- **Singleton**: build one object at startup and pass it on. Skip `include Singleton`.
- **Prototype**: `dup` a configured object; it copies only the top level. Skip it if building is cheap.
```

```panel
kind = "table"
title = "Name the need"
header = ["Need", "Pattern"]
rows = [
  ["a clearer constructor", "static factory"],
  ["matching objects", "abstract factory"],
  ["a copy to tweak", "prototype"],
]
```

## Creational.java

```java
import java.util.*;

public class Creational {
    record Money(long cents) {
        // static factory: a name and a unit
        static Money ofReais(long reais) {
            return new Money(reais * 100);
        }
    }

    static class Report {
        final List<String> columns;

        Report(List<String> columns) {
            this.columns = columns;
        }

        Report shallowCopy() { // prototype
            return new Report(columns);
        }

        Report deepCopy() {
            return new Report(
                new ArrayList<>(columns));
        }
    }

    public static void main(String[] args) {
        System.out.println(Money.ofReais(3));
        var base = new Report(
            new ArrayList<>(List.of("date")));
        var safe = base.deepCopy();
        safe.columns.add("tax");
        System.out.println("deep:    "
            + base.columns);
        var risky = base.shallowCopy();
        risky.columns.add("cost");
        System.out.println("shallow: "
            + base.columns);
    }
}
```

```output
Money[cents=300]
deep:    [date]
shallow: [date, cost]
```

```notes
19 = "Same list in both objects: the trap of prototype."
```

```kotlin name=creational.kt
data class Money(val cents: Long) {
    companion object {
        // static factory: a name and a unit
        fun ofReais(reais: Long) = Money(reais * 100)
    }
}

data class Report(val columns: MutableList<String>) {
    fun shallowCopy() = copy() // prototype
    fun deepCopy() = copy(columns = columns.toMutableList())
}

fun main() {
    println(Money.ofReais(3))
    val base = Report(mutableListOf("date"))
    val safe = base.deepCopy()
    safe.columns += "tax"
    println("deep:    ${base.columns}")
    val risky = base.shallowCopy()
    risky.columns += "cost"
    println("shallow: ${base.columns}")
}
```

```output
Money(cents=300)
deep:    [date]
shallow: [date, cost]
```

```notes
9 = "`copy()` is shallow: the same list in both objects, the prototype trap."
```

```python name=creational.py
import copy
from dataclasses import dataclass


@dataclass(frozen=True)
class Money:
    cents: int

    # named factory: the name says the unit
    @classmethod
    def of_reais(cls, reais: int) -> "Money":
        return cls(reais * 100)


class Report:
    def __init__(self, columns: list[str]) -> None:
        self.columns = columns

    def shallow_copy(self) -> "Report":  # prototype
        return copy.copy(self)

    def deep_copy(self) -> "Report":
        return copy.deepcopy(self)


print(Money.of_reais(3))
base = Report(["date"])
safe = base.deep_copy()
safe.columns.append("tax")
print(f"deep:    [{', '.join(base.columns)}]")
risky = base.shallow_copy()
risky.columns.append("cost")
print(f"shallow: [{', '.join(base.columns)}]")
```

```output
Money(cents=300)
deep:    [date]
shallow: [date, cost]
```

```notes
20 = "The same list in both objects: the trap of prototype. `copy.copy` duplicates the object, not the list inside it."
```

```typescript name=creational.ts
class Money {
  readonly cents: number;
  private constructor(cents: number) {
    this.cents = cents;
  }
  // static factory: a name and a unit
  static ofReais(reais: number): Money {
    return new Money(reais * 100);
  }
}

class Report {
  readonly columns: string[];
  constructor(columns: string[]) {
    this.columns = columns;
  }
  shallowCopy(): Report { // prototype
    return new Report(this.columns);
  }
  deepCopy(): Report {
    return new Report([...this.columns]);
  }
}

console.log(Money.ofReais(3));
const base = new Report(["date"]);
const safe = base.deepCopy();
safe.columns.push("tax");
console.log(`deep:    [${base.columns.join(", ")}]`);
const risky = base.shallowCopy();
risky.columns.push("cost");
console.log(`shallow: [${base.columns.join(", ")}]`);
```

```output
Money { cents: 300 }
deep:    [date]
shallow: [date, cost]
```

```notes
18 = "The same array in both objects: the trap of prototype. `readonly` only blocks reassigning the field, not `push`."
```

```go name=creational.go
package main

import (
	"fmt"
	"slices"
)

type Money struct{ Cents int64 }

// constructor function
func FromReais(reais int64) Money { return Money{reais * 100} }

type Report struct{ Columns []string }

// prototype: copying the struct copies the slice header
func (r Report) ShallowCopy() Report { return r }

func (r Report) DeepCopy() Report {
	return Report{slices.Clone(r.Columns)}
}

func main() {
	fmt.Printf("%+v\n", FromReais(3))
	base := Report{[]string{"date"}}
	safe := base.DeepCopy()
	safe.Columns[0] = "tax"
	fmt.Println("deep:   ", base.Columns)
	risky := base.ShallowCopy()
	risky.Columns[0] = "cost"
	fmt.Println("shallow:", base.Columns)
}
```

```output
{Cents:300}
deep:    [date]
shallow: [cost]
```

```notes
16 = "Both slices point at the same array: changing an element shows in the base. The trap of prototype."
```

```csharp name=creational.cs
Console.WriteLine(Money.FromReais(3));
var original = new Report(["date"]);
var safe = original with { Columns = [.. original.Columns] };
safe.Columns.Add("tax");
Console.WriteLine($"deep:    [{string.Join(", ", original.Columns)}]");
var risky = original with { }; // prototype
risky.Columns.Add("cost");
Console.WriteLine($"shallow: [{string.Join(", ", original.Columns)}]");

record Money(long Cents)
{
    // static factory: a name and a unit
    public static Money FromReais(long reais) => new(reais * 100);
}

record Report(List<string> Columns);
```

```output
Money { Cents = 300 }
deep:    [date]
shallow: [date, cost]
```

```notes
6 = "`with` copies the record, not what it points to: both reports hold the same list."
```

```ruby name=creational.rb
Money = Data.define(:cents) do
  # named factory: the name says the unit
  def self.of_reais(reais) = new(cents: reais * 100)
end

class Report
  attr_reader :columns

  def initialize(columns) = @columns = columns

  # prototype
  def shallow_copy = dup

  def deep_copy = Report.new(columns.map(&:dup))
end

puts Money.of_reais(3).inspect
base = Report.new([+"date"])
safe = base.deep_copy
safe.columns << "tax"
puts "deep:    #{base.columns}"
risky = base.shallow_copy
risky.columns << "cost"
puts "shallow: #{base.columns}"
```

```output
#<data Money cents=300>
deep:    ["date"]
shallow: ["date", "cost"]
```

```notes
12 = "`dup` makes a new Report that still points to the same array: the trap of prototype."
```

## trap-family.java

{{quiz:c5-trap-1}}

# Behavioral patterns for backend

- Chain of Responsibility passes the request through links; each one handles, forwards or stops it, and order changes what happens.
- State writes in one place which transitions of an order are valid, and refuses the others.
- Command turns an intention into data: it fits a queue, can be delivered twice and needs an idempotent handler.


## ideia.md

```md
# Who handles it, what is allowed, what was asked
- **Chain of Responsibility**: Spring Security filters, `HandlerInterceptor` and middleware. Each link lets it go on, or not.
- **State**: a payment "refunded" before "paid" is a bug. A table or `enum` of transitions, in one place.
- **Command**: "send the receipt for order P1" becomes a record with the ids. CQRS uses the same word for its write side; reads go another way.
- A job may arrive twice: the handler checks the state.
- **Mediator**: one object coordinates the others, which do not know each other.
- **Visitor**: on your own `sealed` types, a pattern `switch` usually suffices.
```

```ruby name=ideia.md
# Who handles it, what is allowed, what was asked
- **Chain of Responsibility**: Rack middleware and `before_action` in Rails. Each link lets it go on, or not.
- **State**: a payment "refunded" before "paid" is a bug. A table of transitions, in one place.
- **Command**: "send the receipt for order P1" becomes a small object with the ids. CQRS uses the same word for its write side; reads go another way.
- A job may arrive twice: the handler checks the state.
- **Mediator**: one object coordinates the others, which do not know each other.
- **Visitor**: on your own `Data` types, a `case/in` usually suffices.
```

## Chain.java

```java
import java.util.*;
import java.util.function.Function;

public class Chain {
    record Request(String user, String path,
        int calls) {}

    interface Link {
        String handle(Request r,
            Function<Request, String> next);
    }

    static final Link AUTH = (r, next) ->
        r.user() == null ? "401" : next.apply(r);
    static final Link RATE_LIMIT = (r, next) ->
        r.calls() > 100 ? "429" : next.apply(r);
    static final Link LOG = (r, next) -> {
        String status = next.apply(r);
        System.out.println("  log " + r.path()
            + " " + status);
        return status;
    };

    static String run(List<Link> links, int i,
            Request r) {
        if (i == links.size()) return "200";
        return links.get(i).handle(r,
            forwarded -> run(links, i + 1, forwarded));
    }

    public static void main(String[] args) {
        var anonymous = new Request(null, "/balance", 1);
        var greedy = new Request("bea", "/balance", 101);
        System.out.println("log first");
        var a = List.of(LOG, AUTH, RATE_LIMIT);
        System.out.println(run(a, 0, anonymous));
        System.out.println(run(a, 0, greedy));
        System.out.println("log after auth");
        var b = List.of(AUTH, LOG, RATE_LIMIT);
        System.out.println(run(b, 0, anonymous));
        System.out.println(run(b, 0, greedy));
    }
}
```

```output
log first
  log /balance 401
401
  log /balance 429
429
log after auth
401
  log /balance 429
429
```

```notes
39 = "With no auth before it, the log sees even the anonymous call; after it, the 401 never reaches the log."
```

```kotlin name=chain.kt
data class Request(val user: String?, val path: String,
    val calls: Int)

typealias Next = (Request) -> String

fun interface Link {
    fun handle(r: Request, next: Next): String
}

val AUTH = Link { r, next ->
    if (r.user == null) "401" else next(r)
}
val RATE_LIMIT = Link { r, next ->
    if (r.calls > 100) "429" else next(r)
}
val LOG = Link { r, next ->
    val status = next(r)
    println("  log ${r.path} $status")
    status
}

fun run(links: List<Link>, r: Request): String {
    val end: Next = { "200" }
    val chain = links.foldRight(end) { link, next ->
        { link.handle(it, next) }
    }
    return chain(r)
}

fun main() {
    val anonymous = Request(null, "/balance", 1)
    val greedy = Request("bea", "/balance", 101)
    println("log first")
    val a = listOf(LOG, AUTH, RATE_LIMIT)
    println(run(a, anonymous))
    println(run(a, greedy))
    println("log after auth")
    val b = listOf(AUTH, LOG, RATE_LIMIT)
    println(run(b, anonymous))
    println(run(b, greedy))
}
```

```output
log first
  log /balance 401
401
  log /balance 429
429
log after auth
401
  log /balance 429
429
```

```notes
34 = "With no authentication first, the log sees even the anonymous request; after it, the 401 never reaches the log."
```

```python name=chain.py
from collections.abc import Callable, Sequence
from dataclasses import dataclass


@dataclass
class Request:
    user: str | None
    path: str
    calls: int


Next = Callable[[Request], str]
Link = Callable[[Request, Next], str]


def auth(r: Request, proceed: Next) -> str:
    return "401" if r.user is None else proceed(r)


def rate_limit(r: Request, proceed: Next) -> str:
    return "429" if r.calls > 100 else proceed(r)


def log(r: Request, proceed: Next) -> str:
    status = proceed(r)
    print(f"  log {r.path} {status}")
    return status


def run(links: Sequence[Link], r: Request) -> str:
    if not links:
        return "200"
    return links[0](r, lambda forwarded: run(links[1:], forwarded))


anonymous = Request(None, "/balance", 1)
greedy = Request("bea", "/balance", 101)
print("log first")
a = [log, auth, rate_limit]
print(run(a, anonymous))
print(run(a, greedy))
print("log after auth")
b = [auth, log, rate_limit]
print(run(b, anonymous))
print(run(b, greedy))
```

```output
log first
  log /balance 401
401
  log /balance 429
429
log after auth
401
  log /balance 429
429
```

```notes
39 = "With no auth before it, the log sees even the anonymous call; after it, the 401 never reaches the log."
```

```typescript name=chain.ts
type Req = {
  user: string | null;
  path: string;
  calls: number;
};
type Link = (r: Req, next: (r: Req) => string) => string;

const AUTH: Link = (r, next) =>
  r.user === null ? "401" : next(r);
const RATE_LIMIT: Link = (r, next) =>
  r.calls > 100 ? "429" : next(r);
const LOG: Link = (r, next) => {
  const status = next(r);
  console.log(`  log ${r.path} ${status}`);
  return status;
};

function run(links: Link[], i: number, r: Req): string {
  if (i === links.length) return "200";
  return links[i](r,
    (forwarded) => run(links, i + 1, forwarded));
}

const anonymous = { user: null, path: "/balance", calls: 1 };
const greedy = { user: "bea", path: "/balance", calls: 101 };
console.log("log first");
const a = [LOG, AUTH, RATE_LIMIT];
console.log(run(a, 0, anonymous));
console.log(run(a, 0, greedy));
console.log("log after auth");
const b = [AUTH, LOG, RATE_LIMIT];
console.log(run(b, 0, anonymous));
console.log(run(b, 0, greedy));
```

```output
log first
  log /balance 401
401
  log /balance 429
429
log after auth
401
  log /balance 429
429
```

```notes
31 = "With no auth before it, the log sees even the anonymous call; after it, the 401 never reaches the log."
```

```go name=chain.go
package main

import "fmt"

type Msg struct {
	User, Path string
	Calls      int
}

type Handler func(Msg) string

type Link func(r Msg, next Handler) string

func auth(r Msg, next Handler) string {
	if r.User == "" {
		return "401"
	}
	return next(r)
}

func rateLimit(r Msg, next Handler) string {
	if r.Calls > 100 {
		return "429"
	}
	return next(r)
}

func logLink(r Msg, next Handler) string {
	status := next(r)
	fmt.Println("  log", r.Path, status)
	return status
}

func run(links []Link, r Msg) string {
	if len(links) == 0 {
		return "200"
	}
	return links[0](r, func(forwarded Msg) string {
		return run(links[1:], forwarded)
	})
}

func main() {
	anonymous := Msg{"", "/balance", 1}
	greedy := Msg{"bea", "/balance", 101}
	fmt.Println("log first")
	a := []Link{logLink, auth, rateLimit}
	fmt.Println(run(a, anonymous))
	fmt.Println(run(a, greedy))
	fmt.Println("log after auth")
	b := []Link{auth, logLink, rateLimit}
	fmt.Println(run(b, anonymous))
	fmt.Println(run(b, greedy))
}
```

```output
log first
  log /balance 401
401
  log /balance 429
429
log after auth
401
  log /balance 429
429
```

```notes
47 = "With no auth before it, the log sees even the anonymous call; after it, the 401 never reaches the log."
```

```csharp name=chain.cs
Link auth = (r, next) => r.User is null ? "401" : next(r);
Link rateLimit = (r, next) => r.Calls > 100 ? "429" : next(r);
Link log = (r, next) =>
{
    var status = next(r);
    Console.WriteLine($"  log {r.Path} {status}");
    return status;
};

var anonymous = new Request(null, "/balance", 1);
var greedy = new Request("bea", "/balance", 101);
Console.WriteLine("log first");
Link[] a = [log, auth, rateLimit];
Console.WriteLine(Run(a, 0, anonymous));
Console.WriteLine(Run(a, 0, greedy));
Console.WriteLine("log after auth");
Link[] b = [auth, log, rateLimit];
Console.WriteLine(Run(b, 0, anonymous));
Console.WriteLine(Run(b, 0, greedy));

static string Run(Link[] links, int i, Request r) =>
    i == links.Length
        ? "200"
        : links[i](r, forwarded => Run(links, i + 1, forwarded));

record Request(string? User, string Path, int Calls);

delegate string Link(Request r, Func<Request, string> next);
```

```output
log first
  log /balance 401
401
  log /balance 429
429
log after auth
401
  log /balance 429
429
```

```notes
17 = "With no auth before it, the log sees even the anonymous call; after it, the 401 never reaches the log."
```

```ruby name=chain.rb
Request = Data.define(:user, :path, :calls)

# each link gets the request and what comes next
AUTH = ->(req, nxt) { req.user.nil? ? "401" : nxt.call(req) }
RATE_LIMIT = ->(req, nxt) { req.calls > 100 ? "429" : nxt.call(req) }
LOG = lambda do |req, nxt|
  status = nxt.call(req)
  puts "  log #{req.path} #{status}"
  status
end

def run(links, req)
  first, *rest = links
  return "200" unless first

  first.call(req, ->(forwarded) { run(rest, forwarded) })
end

anonymous = Request.new(user: nil, path: "/balance", calls: 1)
greedy = Request.new(user: "bea", path: "/balance", calls: 101)
puts "log first"
a = [LOG, AUTH, RATE_LIMIT]
puts run(a, anonymous)
puts run(a, greedy)
puts "log after auth"
b = [AUTH, LOG, RATE_LIMIT]
puts run(b, anonymous)
puts run(b, greedy)
```

```output
log first
  log /balance 401
401
  log /balance 429
429
log after auth
401
  log /balance 429
429
```

```notes
22 = "With no auth before it, the log sees even the anonymous call; after it, the 401 never reaches the log."
```

## OrderFlow.java

```java
import java.util.*;

public class OrderFlow {
    enum State {
        CREATED, PAID, SHIPPED, CANCELLED;

        Set<State> nextStates() {
            return switch (this) {
                case CREATED -> EnumSet.of(PAID, CANCELLED);
                case PAID -> EnumSet.of(SHIPPED, CANCELLED);
                case SHIPPED, CANCELLED ->
                    EnumSet.noneOf(State.class);
            };
        }
    }

    // a command is plain data: it fits a queue
    record Command(String order, State target) {}

    static final Map<String, State> orders =
        new HashMap<>();

    static String execute(Command c) {
        State current = orders.get(c.order());
        if (current == c.target()) return "duplicate, ignored";
        if (!current.nextStates().contains(c.target()))
            return "rejected: " + current + " -> " + c.target();
        orders.put(c.order(), c.target());
        return "ok: " + current + " -> " + c.target();
    }

    public static void main(String[] args) {
        orders.put("P1", State.CREATED);
        var queue = new ArrayDeque<>(List.of(
            new Command("P1", State.SHIPPED),
            new Command("P1", State.PAID),
            new Command("P1", State.PAID),
            new Command("P1", State.SHIPPED),
            new Command("P1", State.CANCELLED)));
        while (!queue.isEmpty())
            System.out.println(execute(queue.poll()));
    }
}
```

```output
rejected: CREATED -> SHIPPED
ok: CREATED -> PAID
duplicate, ignored
ok: PAID -> SHIPPED
rejected: SHIPPED -> CANCELLED
```

```notes
18 = "The command carries the id and the target, never the live object: the handler reads the current state."
25 = "Redelivery: it is already in the target, so there is nothing to do."
```

```kotlin name=order_flow.kt
enum class State {
    CREATED, PAID, SHIPPED, CANCELLED;

    fun nextStates(): Set<State> = when (this) {
        CREATED -> setOf(PAID, CANCELLED)
        PAID -> setOf(SHIPPED, CANCELLED)
        SHIPPED, CANCELLED -> emptySet()
    }
}

// a command is plain data: it fits a queue
data class Command(val order: String, val target: State)

val orders = mutableMapOf<String, State>()

fun execute(c: Command): String {
    val current = orders.getValue(c.order)
    if (current == c.target) return "duplicate, ignored"
    if (c.target !in current.nextStates())
        return "rejected: $current -> ${c.target}"
    orders[c.order] = c.target
    return "ok: $current -> ${c.target}"
}

fun main() {
    orders["P1"] = State.CREATED
    val queue = ArrayDeque(listOf(
        Command("P1", State.SHIPPED),
        Command("P1", State.PAID),
        Command("P1", State.PAID),
        Command("P1", State.SHIPPED),
        Command("P1", State.CANCELLED)))
    while (queue.isNotEmpty())
        println(execute(queue.removeFirst()))
}
```

```output
rejected: CREATED -> SHIPPED
ok: CREATED -> PAID
duplicate, ignored
ok: PAID -> SHIPPED
rejected: SHIPPED -> CANCELLED
```

```notes
12 = "The command carries the id and the target, never the live object: the handler reads the current state."
18 = "Redelivery: it is already at the target, so there is nothing to do."
```

```python name=order_flow.py
from dataclasses import dataclass
from enum import StrEnum


class State(StrEnum):
    CREATED = "CREATED"
    PAID = "PAID"
    SHIPPED = "SHIPPED"
    CANCELLED = "CANCELLED"


NEXT = {
    State.CREATED: {State.PAID, State.CANCELLED},
    State.PAID: {State.SHIPPED, State.CANCELLED},
    State.SHIPPED: set(),
    State.CANCELLED: set(),
}


# a command is plain data: it fits a queue
@dataclass(frozen=True)
class Command:
    order: str
    target: State


orders: dict[str, State] = {}


def execute(c: Command) -> str:
    current = orders.get(c.order)
    if current is None:
        return "unknown order"
    if current == c.target:
        return "duplicate, ignored"
    if c.target not in NEXT[current]:
        return f"rejected: {current} -> {c.target}"
    orders[c.order] = c.target
    return f"ok: {current} -> {c.target}"


orders["P1"] = State.CREATED
queue = [
    Command("P1", State.SHIPPED),
    Command("P1", State.PAID),
    Command("P1", State.PAID),
    Command("P1", State.SHIPPED),
    Command("P1", State.CANCELLED),
]
for c in queue:
    print(execute(c))
```

```output
rejected: CREATED -> SHIPPED
ok: CREATED -> PAID
duplicate, ignored
ok: PAID -> SHIPPED
rejected: SHIPPED -> CANCELLED
```

```notes
12 = "Every state needs an entry: without one, `NEXT[current]` only raises `KeyError` at run time."
22 = "The command carries the id and the target, never the live object: the handler reads the current state."
34 = "Redelivery: it is already in the target, so there is nothing to do."
```

```typescript name=order-flow.ts
type State = "CREATED" | "PAID" | "SHIPPED" | "CANCELLED";

const NEXT: Record<State, State[]> = {
  CREATED: ["PAID", "CANCELLED"],
  PAID: ["SHIPPED", "CANCELLED"],
  SHIPPED: [],
  CANCELLED: [],
};

// a command is plain data: it fits a queue
type Command = { order: string; target: State };

const orders = new Map<string, State>();

function execute(c: Command): string {
  const current = orders.get(c.order);
  if (current === undefined) return "unknown order";
  if (current === c.target) return "duplicate, ignored";
  if (!NEXT[current].includes(c.target))
    return `rejected: ${current} -> ${c.target}`;
  orders.set(c.order, c.target);
  return `ok: ${current} -> ${c.target}`;
}

orders.set("P1", "CREATED");
const queue: Command[] = [
  { order: "P1", target: "SHIPPED" },
  { order: "P1", target: "PAID" },
  { order: "P1", target: "PAID" },
  { order: "P1", target: "SHIPPED" },
  { order: "P1", target: "CANCELLED" },
];
for (const c of queue) console.log(execute(c));
```

```output
rejected: CREATED -> SHIPPED
ok: CREATED -> PAID
duplicate, ignored
ok: PAID -> SHIPPED
rejected: SHIPPED -> CANCELLED
```

```notes
3 = "`Record<State, State[]>` requires an entry for every state: a new one with no entry does not compile."
11 = "The command carries the id and the target, never the live object: the handler reads the current state."
18 = "Redelivery: it is already in the target, so there is nothing to do."
```

```go name=order_flow.go
package main

import (
	"fmt"
	"slices"
)

type State string

const (
	Created   State = "CREATED"
	Paid      State = "PAID"
	Shipped   State = "SHIPPED"
	Cancelled State = "CANCELLED"
)

var nextStates = map[State][]State{
	Created: {Paid, Cancelled},
	Paid:    {Shipped, Cancelled},
}

// a command is plain data: it fits a queue
type Command struct {
	Order  string
	Target State
}

var orders = map[string]State{}

func execute(c Command) string {
	current := orders[c.Order]
	if current == c.Target {
		return "duplicate, ignored"
	}
	if !slices.Contains(nextStates[current], c.Target) {
		return fmt.Sprintf("rejected: %s -> %s", current, c.Target)
	}
	orders[c.Order] = c.Target
	return fmt.Sprintf("ok: %s -> %s", current, c.Target)
}

func main() {
	orders["P1"] = Created
	queue := []Command{
		{"P1", Shipped},
		{"P1", Paid},
		{"P1", Paid},
		{"P1", Shipped},
		{"P1", Cancelled},
	}
	for _, c := range queue {
		fmt.Println(execute(c))
	}
}
```

```output
rejected: CREATED -> SHIPPED
ok: CREATED -> PAID
duplicate, ignored
ok: PAID -> SHIPPED
rejected: SHIPPED -> CANCELLED
```

```notes
23 = "The command carries the id and the target, never the live object: the handler reads the current state."
32 = "Redelivery: it is already in the target, so there is nothing to do."
```

```csharp name=order_flow.cs
var orders = new Dictionary<string, State> { ["P1"] = State.Created };
var queue = new Queue<Command>([
    new("P1", State.Shipped),
    new("P1", State.Paid),
    new("P1", State.Paid),
    new("P1", State.Shipped),
    new("P1", State.Cancelled)]);
while (queue.TryDequeue(out var c))
{
    Console.WriteLine(Execute(c));
}

string Execute(Command c)
{
    var current = orders[c.Order];
    if (current == c.Target) return "duplicate, ignored";
    if (!NextStates(current).Contains(c.Target))
        return $"rejected: {current} -> {c.Target}";
    orders[c.Order] = c.Target;
    return $"ok: {current} -> {c.Target}";
}

static State[] NextStates(State s) => s switch
{
    State.Created => [State.Paid, State.Cancelled],
    State.Paid => [State.Shipped, State.Cancelled],
    _ => [],
};

// a command is plain data: it fits a queue
record Command(string Order, State Target);

enum State { Created, Paid, Shipped, Cancelled }
```

```output
rejected: Created -> Shipped
ok: Created -> Paid
duplicate, ignored
ok: Paid -> Shipped
rejected: Shipped -> Cancelled
```

```notes
15 = "The command carries the id and the target, never the live object: the handler reads the current state."
16 = "Redelivery: it is already in the target, so there is nothing to do."
```

```ruby name=order_flow.rb
NEXT_STATES = {
  created: %i[paid cancelled],
  paid: %i[shipped cancelled],
  shipped: [],
  cancelled: []
}.freeze

# a command is plain data: it fits a queue
Command = Data.define(:order, :target)

def execute(orders, command)
  current = orders.fetch(command.order)
  return "duplicate, ignored" if current == command.target

  step = "#{current} -> #{command.target}"
  allowed = NEXT_STATES.fetch(current)
  return "rejected: #{step}" unless allowed.include?(command.target)

  orders[command.order] = command.target
  "ok: #{step}"
end

orders = { "P1" => :created }
queue = %i[shipped paid paid shipped cancelled].map do |target|
  Command.new(order: "P1", target:)
end
puts execute(orders, queue.shift) until queue.empty?
```

```output
rejected: created -> shipped
ok: created -> paid
duplicate, ignored
ok: paid -> shipped
rejected: shipped -> cancelled
```

```notes
9 = "The command carries the id and the target, never the live object: the handler reads the current state."
13 = "Redelivery: it is already in the target, so there is nothing to do."
16 = "Every state needs an entry: without one, `fetch` raises `KeyError`, only at run time."
```

## incidente-cota.log

{{quiz:c6-incident-1}}

# Structural patterns: facade and composite

- Facade gives one simple entry to several services; a BFF is a facade made for one kind of client.
- Composite treats one rule and a group of rules through the same interface, and groups nest.
- Both have a price: the facade grows into a god class, and the rule tree hides why something failed.


## ideia.md

```md
# One door in front, one tree inside
- **Facade**: the caller makes one request; the facade orchestrates the services and builds the answer.
- **BFF** (Backend for Frontend): one backend per client (app, web), in the shape each screen asks for.
- An optional part being down need not take the whole screen with it.
- **Composite**: `all`, `any` and the leaves share one interface. It is the base of the Specification pattern.
- Watch out: "all" of an empty list is true.
- **Bridge**: splits two dimensions that vary (notification and channel). **Flyweight**: shares the immutable part of many objects.
```

## Rules.java

```java
import java.util.*;

public class Rules {
    record Cart(int cents, boolean firstPurchase,
        String state) {}

    interface Rule {
        boolean holds(Cart c);
    }

    // leaves
    static Rule atLeast(int v) {
        return c -> c.cents() >= v;
    }
    static Rule inState(String state) {
        return c -> c.state().equals(state);
    }
    static final Rule NEWCOMER = Cart::firstPurchase;

    // composites: each is also a Rule
    static Rule all(Rule... parts) {
        return c -> Arrays.stream(parts)
            .allMatch(r -> r.holds(c));
    }
    static Rule any(Rule... parts) {
        return c -> Arrays.stream(parts)
            .anyMatch(r -> r.holds(c));
    }

    public static void main(String[] args) {
        Rule freeShipping = any(
            atLeast(20_000),
            all(NEWCOMER, inState("SP")));
        var carts = List.of(
            new Cart(25_000, false, "BA"),
            new Cart(5_000, true, "SP"),
            new Cart(5_000, true, "BA"));
        for (var c : carts)
            System.out.println(c.state() + " "
                + c.cents() + " "
                + freeShipping.holds(c));
        System.out.println("empty all(): "
            + all().holds(carts.get(2)));
    }
}
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
empty all(): true
```

```notes
21 = "A group returns the same interface as a leaf: you can put a group inside a group."
42 = "Vacuous truth: with no rule at all, the cart gets free shipping."
```

```kotlin name=rules.kt
data class Cart(val cents: Int, val firstPurchase: Boolean,
    val state: String)

fun interface Rule {
    fun holds(c: Cart): Boolean
}

// leaves
fun atLeast(v: Int) = Rule { it.cents >= v }
fun inState(state: String) = Rule { it.state == state }
val NEWCOMER = Rule { it.firstPurchase }

// composites: each is also a Rule
fun all(vararg parts: Rule) = Rule { c ->
    parts.all { it.holds(c) }
}
fun any(vararg parts: Rule) = Rule { c ->
    parts.any { it.holds(c) }
}

fun main() {
    val freeShipping = any(
        atLeast(20_000),
        all(NEWCOMER, inState("SP")))
    val carts = listOf(
        Cart(25_000, false, "BA"),
        Cart(5_000, true, "SP"),
        Cart(5_000, true, "BA"))
    for (c in carts)
        println("${c.state} ${c.cents} ${freeShipping.holds(c)}")
    println("empty all(): ${all().holds(carts[2])}")
}
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
empty all(): true
```

```notes
14 = "A group returns the same interface as a leaf: you can put a group inside a group."
31 = "Vacuous truth: with no rule at all, the cart gets free shipping."
```

```python name=rules.py
from collections.abc import Callable
from dataclasses import dataclass


@dataclass
class Cart:
    cents: int
    first_purchase: bool
    state: str


Rule = Callable[[Cart], bool]


# leaves
def at_least(v: int) -> Rule:
    return lambda c: c.cents >= v


def in_state(state: str) -> Rule:
    return lambda c: c.state == state


def newcomer(c: Cart) -> bool:
    return c.first_purchase


# composites: each is also a Rule
def all_of(*parts: Rule) -> Rule:
    return lambda c: all(r(c) for r in parts)


def any_of(*parts: Rule) -> Rule:
    return lambda c: any(r(c) for r in parts)


free_shipping = any_of(
    at_least(20_000),
    all_of(newcomer, in_state("SP")))
carts = [
    Cart(25_000, False, "BA"),
    Cart(5_000, True, "SP"),
    Cart(5_000, True, "BA"),
]
for c in carts:
    print(c.state, c.cents, free_shipping(c))
print("empty all_of():", all_of()(carts[2]))
```

```output
BA 25000 True
SP 5000 True
BA 5000 False
empty all_of(): True
```

```notes
29 = "A group returns the same type as a leaf: you can put a group inside a group."
47 = "Vacuous truth: with no rule at all, the cart gets free shipping."
```

```typescript name=rules.ts
type Cart = {
  cents: number;
  firstPurchase: boolean;
  state: string;
};
type Rule = (c: Cart) => boolean;

// leaves
const atLeast = (v: number): Rule =>
  (c) => c.cents >= v;
const inState = (state: string): Rule =>
  (c) => c.state === state;
const NEWCOMER: Rule = (c) => c.firstPurchase;

// composites: each is also a Rule
const all = (...parts: Rule[]): Rule =>
  (c) => parts.every((r) => r(c));
const any = (...parts: Rule[]): Rule =>
  (c) => parts.some((r) => r(c));

const freeShipping = any(
  atLeast(20_000),
  all(NEWCOMER, inState("SP")));
const carts: Cart[] = [
  { cents: 25_000, firstPurchase: false, state: "BA" },
  { cents: 5_000, firstPurchase: true, state: "SP" },
  { cents: 5_000, firstPurchase: true, state: "BA" },
];
for (const c of carts)
  console.log(c.state, c.cents, freeShipping(c));
console.log("empty all():", all()(carts[2]));
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
empty all(): true
```

```notes
16 = "A group returns the same type as a leaf: you can put a group inside a group."
31 = "Vacuous truth: with no rule at all, the cart gets free shipping."
```

```go name=rules.go
package main

import "fmt"

type Cart struct {
	Cents         int
	FirstPurchase bool
	State         string
}

type Rule func(Cart) bool

// leaves
func atLeast(v int) Rule {
	return func(c Cart) bool { return c.Cents >= v }
}

func inState(state string) Rule {
	return func(c Cart) bool { return c.State == state }
}

func newcomer(c Cart) bool { return c.FirstPurchase }

// composites: each is also a Rule
func all(parts ...Rule) Rule {
	return func(c Cart) bool {
		for _, r := range parts {
			if !r(c) {
				return false
			}
		}
		return true
	}
}

func anyOf(parts ...Rule) Rule {
	return func(c Cart) bool {
		for _, r := range parts {
			if r(c) {
				return true
			}
		}
		return false
	}
}

func main() {
	freeShipping := anyOf(
		atLeast(20_000),
		all(newcomer, inState("SP")))
	carts := []Cart{
		{25_000, false, "BA"},
		{5_000, true, "SP"},
		{5_000, true, "BA"},
	}
	for _, c := range carts {
		fmt.Println(c.State, c.Cents, freeShipping(c))
	}
	fmt.Println("empty all():", all()(carts[2]))
}
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
empty all(): true
```

```notes
25 = "A group returns the same type as a leaf: you can put a group inside a group."
59 = "Vacuous truth: with no rule at all, the cart gets free shipping."
```

```csharp name=rules.cs
Rule newcomer = c => c.FirstPurchase;

Rule freeShipping = Any(
    AtLeast(20_000),
    All(newcomer, InState("SP")));
Cart[] carts = [
    new(25_000, false, "BA"),
    new(5_000, true, "SP"),
    new(5_000, true, "BA")];
foreach (var c in carts)
{
    Console.WriteLine($"{c.State} {c.Cents} {freeShipping(c)}");
}
Console.WriteLine($"empty All(): {All()(carts[2])}");

// leaves
static Rule AtLeast(int v) => c => c.Cents >= v;
static Rule InState(string state) => c => c.State == state;

// composites: each is also a Rule
static Rule All(params Rule[] parts) => c => parts.All(r => r(c));
static Rule Any(params Rule[] parts) => c => parts.Any(r => r(c));

record Cart(int Cents, bool FirstPurchase, string State);

delegate bool Rule(Cart c);
```

```output
BA 25000 True
SP 5000 True
BA 5000 False
empty All(): True
```

```notes
14 = "Vacuous truth: with no rule at all, the cart gets free shipping."
22 = "A group returns the same type as a leaf: you can put a group inside a group."
```

```ruby name=rules.rb
Cart = Data.define(:cents, :first_purchase, :state)

# leaves
def at_least(min) = ->(cart) { cart.cents >= min }
def in_state(state) = ->(cart) { cart.state == state }

NEWCOMER = lambda(&:first_purchase)

# composites: each is also a rule
def all(*parts) = ->(cart) { parts.all? { |rule| rule.call(cart) } }
def any(*parts) = ->(cart) { parts.any? { |rule| rule.call(cart) } }

free_shipping = any(
  at_least(20_000),
  all(NEWCOMER, in_state("SP"))
)
carts = [
  Cart.new(cents: 25_000, first_purchase: false, state: "BA"),
  Cart.new(cents: 5_000, first_purchase: true, state: "SP"),
  Cart.new(cents: 5_000, first_purchase: true, state: "BA")
]
carts.each do |c|
  puts "#{c.state} #{c.cents} #{free_shipping.call(c)}"
end
puts "empty all: #{all.call(carts.last)}"
```

```output
BA 25000 true
SP 5000 true
BA 5000 false
empty all: true
```

```notes
10 = "A group returns the same kind of thing as a leaf: you can put a group inside a group."
25 = "Vacuous truth: with no rule at all, the cart gets free shipping."
```

## HomeScreen.java

```java
import java.util.*;
import java.util.function.Supplier;

public class HomeScreen {
    record Response(String greeting, int openOrders,
        List<String> suggestions) {}

    static class Facade {
        final Supplier<String> profile;
        final Supplier<List<String>> orders;
        final Supplier<List<String>> showcase;

        Facade(Supplier<String> profile,
                Supplier<List<String>> orders,
                Supplier<List<String>> showcase) {
            this.profile = profile;
            this.orders = orders;
            this.showcase = showcase;
        }

        Response home() {
            List<String> suggestions;
            try {
                suggestions = showcase.get();
            } catch (RuntimeException e) {
                suggestions = List.of(); // optional
            }
            return new Response("Hi, " + profile.get(),
                orders.get().size(), suggestions);
        }
    }

    public static void main(String[] args) {
        var facade = new Facade(
            () -> "Lia",
            () -> List.of("P7", "P9"),
            () -> {
                throw new IllegalStateException("down");
            });
        System.out.println(facade.home());
    }
}
```

```output
Response[greeting=Hi, Lia, openOrders=2, suggestions=[]]
```

```notes
26 = "Only the showcase is optional; profile and orders still propagate the failure."
```

```kotlin name=home_screen.kt
data class Response(val greeting: String, val openOrders: Int,
    val suggestions: List<String>)

class Facade(
    private val profile: () -> String,
    private val orders: () -> List<String>,
    private val showcase: () -> List<String>,
) {
    fun home(): Response {
        val suggestions = try {
            showcase()
        } catch (e: IllegalStateException) {
            emptyList() // optional
        }
        return Response("Hi, ${profile()}",
            orders().size, suggestions)
    }
}

fun main() {
    val facade = Facade(
        profile = { "Lia" },
        orders = { listOf("P7", "P9") },
        showcase = { error("down") })
    println(facade.home())
}
```

```output
Response(greeting=Hi, Lia, openOrders=2, suggestions=[])
```

```notes
13 = "Only the showcase is optional; profile and orders keep propagating the failure."
```

```python name=home_screen.py
from collections.abc import Callable


class Facade:
    def __init__(self, profile: Callable[[], str],
                 orders: Callable[[], list[str]],
                 showcase: Callable[[], list[str]]) -> None:
        self.profile = profile
        self.orders = orders
        self.showcase = showcase

    def home(self) -> dict[str, object]:
        try:
            suggestions = self.showcase()
        except ConnectionError:
            suggestions = []  # optional
        return {
            "greeting": "Hi, " + self.profile(),
            "open_orders": len(self.orders()),
            "suggestions": suggestions,
        }


def showcase_down() -> list[str]:
    raise ConnectionError("down")


facade = Facade(lambda: "Lia", lambda: ["P7", "P9"], showcase_down)
print(facade.home())
```

```output
{'greeting': 'Hi, Lia', 'open_orders': 2, 'suggestions': []}
```

```notes
15 = "Only the showcase is optional; profile and orders still propagate the failure."
```

```typescript name=home-screen.ts
type Source<T> = () => Promise<T>;

class Facade {
  readonly profile: Source<string>;
  readonly orders: Source<string[]>;
  readonly showcase: Source<string[]>;

  constructor(profile: Source<string>,
      orders: Source<string[]>,
      showcase: Source<string[]>) {
    this.profile = profile;
    this.orders = orders;
    this.showcase = showcase;
  }

  async home() {
    let suggestions: string[];
    try {
      suggestions = await this.showcase();
    } catch {
      suggestions = []; // optional
    }
    return {
      greeting: "Hi, " + (await this.profile()),
      openOrders: (await this.orders()).length,
      suggestions,
    };
  }
}

const facade = new Facade(
  async () => "Lia",
  async () => ["P7", "P9"],
  async () => {
    throw new Error("down");
  });
console.log(await facade.home());
```

```output
{ greeting: 'Hi, Lia', openOrders: 2, suggestions: [] }
```

```notes
21 = "Only the showcase is optional; profile and orders still propagate the failure."
```

```go name=home_screen.go
package main

import (
	"errors"
	"fmt"
)

type Response struct {
	Greeting    string
	OpenOrders  int
	Suggestions []string
}

type Facade struct {
	Profile  func() (string, error)
	Orders   func() ([]string, error)
	Showcase func() ([]string, error)
}

func (f Facade) Home() (Response, error) {
	suggestions, err := f.Showcase()
	if err != nil {
		suggestions = nil // optional
	}
	name, err := f.Profile()
	if err != nil {
		return Response{}, err
	}
	orders, err := f.Orders()
	if err != nil {
		return Response{}, err
	}
	return Response{"Hi, " + name, len(orders), suggestions}, nil
}

func main() {
	facade := Facade{
		Profile: func() (string, error) { return "Lia", nil },
		Orders: func() ([]string, error) {
			return []string{"P7", "P9"}, nil
		},
		Showcase: func() ([]string, error) {
			return nil, errors.New("down")
		},
	}
	r, err := facade.Home()
	if err != nil {
		panic(err)
	}
	fmt.Printf("%+v\n", r)
}
```

```output
{Greeting:Hi, Lia OpenOrders:2 Suggestions:[]}
```

```notes
23 = "Only the showcase is optional; profile and orders still return the error."
```

```csharp name=home_screen.cs
var facade = new Facade(
    () => Task.FromResult("Lia"),
    () => Task.FromResult<string[]>(["P7", "P9"]),
    () => Task.FromException<string[]>(new InvalidOperationException("down")));
Console.WriteLine(await facade.HomeAsync());

sealed class Facade(
    Func<Task<string>> profile,
    Func<Task<string[]>> orders,
    Func<Task<string[]>> showcase)
{
    public async Task<Response> HomeAsync()
    {
        string[] suggestions;
        try
        {
            suggestions = await showcase();
        }
        catch (InvalidOperationException)
        {
            suggestions = []; // optional
        }
        var open = await orders();
        return new($"Hi, {await profile()}", open.Length, suggestions.Length);
    }
}

record Response(string Greeting, int OpenOrders, int Suggestions);
```

```output
Response { Greeting = Hi, Lia, OpenOrders = 2, Suggestions = 0 }
```

```notes
21 = "Only the showcase is optional; profile and orders still propagate the failure."
```

```ruby name=home_screen.rb
Response = Data.define(:greeting, :open_orders, :suggestions)

class Facade
  def initialize(profile:, orders:, showcase:)
    @profile = profile
    @orders = orders
    @showcase = showcase
  end

  def home
    Response.new(greeting: "Hi, #{@profile.call}",
                 open_orders: @orders.call.size,
                 suggestions: suggestions)
  end

  private

  # optional: an outage leaves the list empty
  def suggestions
    @showcase.call
  rescue IOError
    []
  end
end

facade = Facade.new(
  profile: -> { "Lia" },
  orders: -> { %w[P7 P9] },
  showcase: -> { raise IOError, "down" }
)
puts facade.home.inspect
```

```output
#<data Response greeting="Hi, Lia", open_orders=2, suggestions=[]>
```

```notes
21 = "Only the showcase is optional; profile and orders still propagate the failure."
```

```panel
kind = "list"
title = "Before you add the facade"
items = [
  "If it only forwards one call, it simplifies nothing.",
  "Business rules stay in the services, not in the facade.",
  "One facade per use case or client, not one for the whole system.",
]
```

## armadilha-fachada.java

{{quiz:c7-trap-1}}

# Going deeper: what the interviewer digs into

- A @Component filter inside the security chain runs twice.
- On AFTER_COMMIT, writing requires REQUIRES_NEW, and a mandatory effect goes to an outbox, because an in-memory event vanishes on a crash.
- A retry outside the breaker counts every attempt; inside, only the result.

## incidente-filtro.log

{{quiz:c5-incident-1}}

## limites.md

```md
# The limits of the proxy and the event
- The proxy has a physical boundary: `this.reserve()` does not go through it (details on the Spring island).
- A repository in an AFTER_COMMIT listener joins the already finished transaction: it writes nothing, with no exception.
- The fix is `@Transactional(propagation = REQUIRES_NEW)`. Since Spring 6.1, any other propagation there (except NOT_SUPPORTED) breaks startup.
- An application event lives in memory: a crash between the commit and the listener loses it. A mandatory effect goes to an outbox or to Modulith's registry.
- Choosing an implementation by name without `getBean`: an injected `Map<String, Interface>`, or `ObjectProvider` for a lazy, optional or new instance.
```

```ruby name=limites.md
# The limits of the wrapper and the callback
- A wrapper object has a boundary: `self.reserve` inside the wrapped object skips it. `prepend` wraps those calls too.
- `after_commit` runs after the transaction has ended: what it does is no longer covered by it.
- An error raised there reaches the caller, but the row is already saved.
- An in-memory callback dies with the process. A mandatory effect goes to an outbox table, written in the same transaction.
```

```panel
kind = "flow"
title = "Decorator order"
caption = "With the circuit open, the retry fails fast. Retry inside: the breaker sees only the final result. Whatever the order, retry only wraps an idempotent operation."
steps = [
  "retry outside",
  "breaker",
  "gateway",
]
```
