+++
title = "Migrating a monolith, step by step"
npc = "Carpenter Heitor Escora"
hello = [
  "You do not pull out a wall's beam before the prop is in place.",
  "Tell me what holds up what, and we will set the props first.",
]
after = "Prop it, swap it, prove it, and only then take the old one down."

[techniques.branch-by-abstraction]
name = "Branch by abstraction"
desc = "Put an interface at the seam, build the replacement behind it, switch with a flag and delete the old code, all on the main line."

[techniques.decorate-the-collaborator]
name = "Decorate the collaborator"
desc = "Wrap the component the monolith already calls, so new behavior is added without editing the callers."

[techniques.run-both-trust-the-old]
name = "Run both, trust the old"
desc = "Serve the old result, run the new code beside it, compare the fields that matter and log every difference."

[techniques.view-before-copy]
name = "View before copy"
desc = "Give the new service a read-only view first, and a synced copy only when the view is not enough."

[techniques.one-writer-at-cutover]
name = "One writer at cutover"
desc = "When ownership moves, the old sync stops and the old writes are revoked, so one writer is left."

[[further_reading]]
title = "Monolith to Microservices"
author = "Sam Newman"
chapter = "chapters 3 and 4"
+++

# Branch by abstraction

- A proxy sees only calls that cross the network. A call between two classes in the same process never reaches it.
- Branch by abstraction: an interface at the seam, the new code behind it, a flag to switch, then delete the old code.
- Everything happens on the main line. There is no long branch to merge.

## ideia.md

```md
# Branch by abstraction
- The strangler fig diverts traffic at the edge. It cannot replace code that others call **inside** the process.
- **Branch by abstraction** works inside the code, in five steps:
  1. Add an **interface** (the seam) in front of the old code.
  2. Move every caller to the interface.
  3. Build the new implementation behind the same interface, on the main line, switched off.
  4. A **flag** picks the implementation. Turn it on for one caller, then for all.
  5. Delete the old implementation and the flag.
- Every step can be released. Going back is turning the flag off.
- The new code may live in the same process or call a new service. The callers cannot tell.
- The interface is scaffolding. If it also fits a port of the domain (see ports and adapters), keep it; if not, delete it too.
```

```panel
kind = "flow"
title = "Five steps"
steps = [
  "interface",
  "callers move",
  "new behind it",
  "flag on",
  "delete old",
]
```

## TaxSwitch.java

```java
import java.util.*;

public class TaxSwitch {
    interface TaxCalc {
        int taxCents(int netCents);
    }

    // the old code, still the default
    static class LegacyTax implements TaxCalc {
        public int taxCents(int netCents) {
            return netCents * 20 / 100;
        }
    }

    // the replacement, built behind the same interface
    static class RateTableTax implements TaxCalc {
        private final Map<String, Integer> rates = Map.of("standard", 20);

        public int taxCents(int netCents) {
            return netCents * rates.get("standard") / 100;
        }
    }

    static boolean useNew = false;

    // callers know only the interface; one flag picks the code
    static TaxCalc current() {
        return useNew ? new RateTableTax() : new LegacyTax();
    }

    static int invoiceTotal(int netCents) {
        return netCents + current().taxCents(netCents);
    }

    public static void main(String[] args) {
        String name = current().getClass().getSimpleName();
        System.out.println("flag off: " + name + " -> " + invoiceTotal(4000));
        useNew = true;
        name = current().getClass().getSimpleName();
        System.out.println("flag on:  " + name + " -> " + invoiceTotal(4000));
        useNew = false;
        name = current().getClass().getSimpleName();
        System.out.println("rollback: " + name + " -> " + invoiceTotal(4000));
    }
}
```

```output
flag off: LegacyTax -> 4800
flag on:  RateTableTax -> 4800
rollback: LegacyTax -> 4800
```

```notes
28 = "The flag is the only place that knows both implementations."
32 = "The caller goes through the interface and never names a class."
```

```go name=tax_switch.go
package main

import "fmt"

type TaxCalc interface {
	TaxCents(net int) int
}

// the old code, still the default
type LegacyTax struct{}

func (LegacyTax) TaxCents(net int) int {
	return net * 20 / 100
}

// the replacement, built behind the same interface
type RateTableTax struct {
	rates map[string]int
}

func (i RateTableTax) TaxCents(net int) int {
	return net * i.rates["standard"] / 100
}

var useNew = false

// callers know only the interface; one flag picks the code
func current() TaxCalc {
	if useNew {
		return RateTableTax{map[string]int{"standard": 20}}
	}
	return LegacyTax{}
}

func invoiceTotal(net int) int {
	return net + current().TaxCents(net)
}

func main() {
	fmt.Printf("flag off: %T -> %d\n", current(), invoiceTotal(4000))
	useNew = true
	fmt.Printf("flag on:  %T -> %d\n", current(), invoiceTotal(4000))
	useNew = false
	fmt.Printf("rollback: %T -> %d\n", current(), invoiceTotal(4000))
}
```

```output
flag off: main.LegacyTax -> 4800
flag on:  main.RateTableTax -> 4800
rollback: main.LegacyTax -> 4800
```

```notes
28 = "The flag is the only place that chooses between the two implementations."
36 = "The caller goes through the interface and never names an implementation."
```

```python name=tax_switch.py
from typing import Protocol


class TaxCalc(Protocol):
    def tax_cents(self, net_cents: int) -> int: ...


# the old code, still the default
class LegacyTax:
    def tax_cents(self, net_cents: int) -> int:
        return net_cents * 20 // 100


# the replacement, built behind the same interface
class RateTableTax:
    rates = {"standard": 20}

    def tax_cents(self, net_cents: int) -> int:
        return net_cents * self.rates["standard"] // 100


use_new = False


# callers know only the interface; one flag picks the code
def current() -> TaxCalc:
    return RateTableTax() if use_new else LegacyTax()


def invoice_total(net_cents: int) -> int:
    return net_cents + current().tax_cents(net_cents)


name = type(current()).__name__
print(f"flag off: {name} -> {invoice_total(4000)}")
use_new = True
name = type(current()).__name__
print(f"flag on:  {name} -> {invoice_total(4000)}")
use_new = False
name = type(current()).__name__
print(f"rollback: {name} -> {invoice_total(4000)}")
```

```output
flag off: LegacyTax -> 4800
flag on:  RateTableTax -> 4800
rollback: LegacyTax -> 4800
```

```notes
27 = "The flag is the only place that knows both implementations."
31 = "The caller goes through the interface and never names a class."
```

```typescript name=tax-switch.ts
type TaxCalc = (netCents: number) => number;

// the old code, still the default
const legacyTax: TaxCalc = (netCents) =>
  Math.floor((netCents * 20) / 100);

// the replacement, built with the same function type
const rates = { standard: 20 };
const rateTableTax: TaxCalc = (netCents) =>
  Math.floor((netCents * rates.standard) / 100);

let useNew = false;

// callers know only the type; one flag picks the code
function current(): TaxCalc {
  return useNew ? rateTableTax : legacyTax;
}

function invoiceTotal(netCents: number): number {
  return netCents + current()(netCents);
}

console.log(`flag off: ${current().name} -> ${invoiceTotal(4000)}`);
useNew = true;
console.log(`flag on:  ${current().name} -> ${invoiceTotal(4000)}`);
useNew = false;
console.log(`rollback: ${current().name} -> ${invoiceTotal(4000)}`);
```

```output
flag off: legacyTax -> 4800
flag on:  rateTableTax -> 4800
rollback: legacyTax -> 4800
```

```notes
1 = "A function type: it vanishes at run time, and any function with that signature fits."
16 = "The flag is the only place that knows both implementations."
20 = "The caller goes through the function type and never names an implementation."
```

```kotlin name=tax_switch.kt
interface TaxCalc {
    fun taxCents(netCents: Int): Int
}

// the old code, still the default
class LegacyTax : TaxCalc {
    override fun taxCents(netCents: Int) = netCents * 20 / 100
}

// the replacement, built behind the same interface
class RateTableTax : TaxCalc {
    private val rates = mapOf("standard" to 20)

    override fun taxCents(netCents: Int) =
        netCents * rates.getValue("standard") / 100
}

var useNew = false

// callers know only the interface; one flag picks the code
fun current(): TaxCalc = if (useNew) RateTableTax() else LegacyTax()

fun invoiceTotal(netCents: Int) = netCents + current().taxCents(netCents)

fun main() {
    var name = current()::class.simpleName
    println("flag off: $name -> ${invoiceTotal(4000)}")
    useNew = true
    name = current()::class.simpleName
    println("flag on:  $name -> ${invoiceTotal(4000)}")
    useNew = false
    name = current()::class.simpleName
    println("rollback: $name -> ${invoiceTotal(4000)}")
}
```

```output
flag off: LegacyTax -> 4800
flag on:  RateTableTax -> 4800
rollback: LegacyTax -> 4800
```

```notes
21 = "The flag is the only place that knows both implementations."
23 = "The caller goes through the interface and never names a class."
```

```csharp name=tax_switch.cs
var name = Billing.Current().GetType().Name;
Console.WriteLine($"flag off: {name} -> {Billing.InvoiceTotal(4000)}");
Billing.UseNew = true;
name = Billing.Current().GetType().Name;
Console.WriteLine($"flag on:  {name} -> {Billing.InvoiceTotal(4000)}");
Billing.UseNew = false;
name = Billing.Current().GetType().Name;
Console.WriteLine($"go back:  {name} -> {Billing.InvoiceTotal(4000)}");

interface ITaxCalculator
{
    int TaxInCents(int net);
}

// the old code, still the default
class OldTax : ITaxCalculator
{
    public int TaxInCents(int net) => net * 20 / 100;
}

// the replacement, built behind the same interface
class TableTax : ITaxCalculator
{
    private readonly Dictionary<string, int> _rates =
        new() { ["standard"] = 20 };

    public int TaxInCents(int net) =>
        net * _rates["standard"] / 100;
}

// callers only know the interface; one flag picks the code
static class Billing
{
    public static bool UseNew { get; set; }

    public static ITaxCalculator Current() =>
        UseNew ? new TableTax() : new OldTax();

    public static int InvoiceTotal(int net) =>
        net + Current().TaxInCents(net);
}
```

```output
flag off: OldTax -> 4800
flag on:  TableTax -> 4800
go back:  OldTax -> 4800
```

```notes
37 = "The flag is the only place that knows both implementations."
40 = "Callers go through the interface and never name a class."
```

## armadilha-ramo.txt

{{quiz:c1-trap-1}}

# Decorating the collaborator

- A decorator implements the same interface as the component it wraps. It forwards the call, then adds something.
- Use it when the new service must hear about what the monolith does, and the monolith's code should stay as it is.
- The original result is the one that counts. The new call must never break it.

## ideia.md

```md
# Decorating the collaborator
- A **collaborator** is a component the monolith already calls, such as the one that places an order.
- A **decorator** has the same interface. It calls the original and then does one more thing, such as telling the new service.
- Callers and the original code are not edited. Only the wiring changes, in one place.
- Branch by abstraction **replaces** code. The decorator **adds** beside it, and the old logic keeps running.
- Rules for the extra call:
  - The original result is always returned.
  - The original runs first, or the extra call has a short timeout, so a slow new service never holds up the old path.
  - A failure of the extra call is caught and recorded. A missed message needs a catch-up (see the outbox).
- When the new service is ready to own the behavior, swap the decorator for branch by abstraction.
```

```panel
kind = "table"
title = "Two ways into the monolith"
header = ["Technique", "The old code", "Use when"]
rows = [
  ["branch by abstraction", "replaced", "the behavior moves out"],
  ["decorator", "kept, observed", "the new side must hear about it"],
]
```

## LoyaltyHook.java

```java
import java.util.*;

public class LoyaltyHook {
    interface OrderPlacer {
        String place(String orderId, int cents);
    }

    // the monolith's own code, untouched
    static class MonolithPlacer implements OrderPlacer {
        public String place(String orderId, int cents) {
            return "placed " + orderId;
        }
    }

    static boolean loyaltyUp = true;
    static List<String> loyaltyLog = new ArrayList<>();

    static void loyaltyService(String orderId, int cents) {
        if (!loyaltyUp) throw new IllegalStateException("loyalty is down");
        loyaltyLog.add(orderId + ":" + cents / 100);
    }

    // the decorator forwards first, then tells the new service
    static class LoyaltyDecorator implements OrderPlacer {
        private final OrderPlacer inner;

        LoyaltyDecorator(OrderPlacer inner) {
            this.inner = inner;
        }

        public String place(String orderId, int cents) {
            String result = inner.place(orderId, cents);
            try {
                loyaltyService(orderId, cents);
            } catch (RuntimeException e) {
                System.out.println("  skipped " + orderId + ": " + e.getMessage());
            }
            return result;
        }
    }

    public static void main(String[] args) {
        OrderPlacer placer = new LoyaltyDecorator(new MonolithPlacer());
        System.out.println(placer.place("A1", 2500));
        loyaltyUp = false;
        System.out.println(placer.place("A2", 1800));
        System.out.println("loyalty saw: " + loyaltyLog);
    }
}
```

```output
placed A1
  skipped A2: loyalty is down
placed A2
loyalty saw: [A1:25]
```

```notes
32 = "The original runs first and its result is kept."
35 = "A failure in the new service is recorded and swallowed: the order is placed anyway."
```

```go name=loyalty_hook.go
package main

import (
	"errors"
	"fmt"
)

type OrderPlacer interface {
	Place(orderID string, cents int) string
}

// the monolith's own code, untouched
type MonolithPlacer struct{}

func (MonolithPlacer) Place(orderID string, cents int) string {
	return "placed " + orderID
}

var loyaltyUp = true
var loyaltyLog []string

func loyaltyService(orderID string, cents int) error {
	if !loyaltyUp {
		return errors.New("loyalty is down")
	}
	loyaltyLog = append(loyaltyLog, fmt.Sprintf("%s:%d", orderID, cents/100))
	return nil
}

// the decorator forwards first, then tells the new service
type LoyaltyDecorator struct {
	inner OrderPlacer
}

func (d LoyaltyDecorator) Place(orderID string, cents int) string {
	result := d.inner.Place(orderID, cents)
	if err := loyaltyService(orderID, cents); err != nil {
		fmt.Printf("  skipped %s: %v\n", orderID, err)
	}
	return result
}

func main() {
	placer := LoyaltyDecorator{MonolithPlacer{}}
	fmt.Println(placer.Place("A1", 2500))
	loyaltyUp = false
	fmt.Println(placer.Place("A2", 1800))
	fmt.Println("loyalty saw:", loyaltyLog)
}
```

```output
placed A1
  skipped A2: loyalty is down
placed A2
loyalty saw: [A1:25]
```

```notes
36 = "The original runs first and its result is kept."
37 = "The new service's error is recorded and goes no further: the order is placed anyway."
```

```python name=loyalty_hook.py
from typing import Protocol


class OrderPlacer(Protocol):
    def place(self, order_id: str, cents: int) -> str: ...


# the monolith's own code, untouched
class MonolithPlacer:
    def place(self, order_id: str, cents: int) -> str:
        return f"placed {order_id}"


loyalty_up = True
loyalty_log: list[str] = []


def loyalty_service(order_id: str, cents: int) -> None:
    if not loyalty_up:
        raise RuntimeError("loyalty is down")
    loyalty_log.append(f"{order_id}:{cents // 100}")


# the decorator forwards first, then tells the new service
class LoyaltyDecorator:
    def __init__(self, inner: OrderPlacer) -> None:
        self.inner = inner

    def place(self, order_id: str, cents: int) -> str:
        result = self.inner.place(order_id, cents)
        try:
            loyalty_service(order_id, cents)
        except Exception as error:
            print(f"  skipped {order_id}: {error}")
        return result


placer = LoyaltyDecorator(MonolithPlacer())
print(placer.place("A1", 2500))
loyalty_up = False
print(placer.place("A2", 1800))
print(f"loyalty saw: {loyalty_log}")
```

```output
placed A1
  skipped A2: loyalty is down
placed A2
loyalty saw: ['A1:25']
```

```notes
30 = "The original runs first and its result is kept."
33 = "A failure in the new service is recorded and swallowed: the order is placed anyway."
```

```typescript name=loyalty-hook.ts
type OrderPlacer = (orderId: string, cents: number) => string;

// the monolith's own code, untouched
const monolithPlacer: OrderPlacer = (orderId) =>
  `placed ${orderId}`;

let loyaltyUp = true;
const loyaltyLog: string[] = [];

function loyaltyService(orderId: string, cents: number): void {
  if (!loyaltyUp) throw new Error("loyalty is down");
  loyaltyLog.push(`${orderId}:${Math.floor(cents / 100)}`);
}

// the decorator forwards first, then tells the new service
function withLoyalty(inner: OrderPlacer): OrderPlacer {
  return (orderId, cents) => {
    const result = inner(orderId, cents);
    try {
      loyaltyService(orderId, cents);
    } catch (error) {
      if (!(error instanceof Error)) throw error;
      console.log(`  skipped ${orderId}: ${error.message}`);
    }
    return result;
  };
}

const place = withLoyalty(monolithPlacer);
console.log(place("A1", 2500));
loyaltyUp = false;
console.log(place("A2", 1800));
console.log(`loyalty saw: ${JSON.stringify(loyaltyLog)}`);
```

```output
placed A1
  skipped A2: loyalty is down
placed A2
loyalty saw: ["A1:25"]
```

```notes
18 = "The original runs first and its result is kept."
23 = "A failure in the new service is recorded and swallowed: the order is placed anyway."
```

```kotlin name=loyalty_hook.kt
interface OrderPlacer {
    fun place(orderId: String, cents: Int): String
    fun cancel(orderId: String): String
}

// the monolith's own code, untouched
class MonolithPlacer : OrderPlacer {
    override fun place(orderId: String, cents: Int) = "placed $orderId"
    override fun cancel(orderId: String) = "cancelled $orderId"
}

var loyaltyUp = true
val loyaltyLog = mutableListOf<String>()

fun loyaltyService(orderId: String, cents: Int) {
    check(loyaltyUp) { "loyalty is down" }
    loyaltyLog.add("$orderId:${cents / 100}")
}

// `by inner` forwards every member the decorator does not override
class LoyaltyDecorator(private val inner: OrderPlacer) : OrderPlacer by inner {
    // place forwards first, then tells the new service
    override fun place(orderId: String, cents: Int): String {
        val result = inner.place(orderId, cents)
        try {
            loyaltyService(orderId, cents)
        } catch (e: RuntimeException) {
            println("  skipped $orderId: ${e.message}")
        }
        return result
    }
}

fun main() {
    val placer = LoyaltyDecorator(MonolithPlacer())
    println(placer.place("A1", 2500))
    loyaltyUp = false
    println(placer.place("A2", 1800))
    println(placer.cancel("A1"))
    println("loyalty saw: $loyaltyLog")
}
```

```output
placed A1
  skipped A2: loyalty is down
placed A2
cancelled A1
loyalty saw: [A1:25]
```

```notes
21 = "Delegation does the forwarding: `cancel` reaches the monolith on its own."
24 = "The original runs first and its result is kept."
27 = "A failure in the new service is recorded and swallowed: the order is placed anyway."
```

```csharp name=loyalty_hook.cs
var loyalty = new LoyaltyService();
IOrderRecorder recorder =
    new LoyaltyDecorator(new MonolithRecorder(), loyalty);
Console.WriteLine(recorder.Record("A1", 2500));
loyalty.Up = false;
Console.WriteLine(recorder.Record("A2", 1800));
var saw = string.Join(", ", loyalty.Log);
Console.WriteLine($"loyalty saw: [{saw}]");

interface IOrderRecorder
{
    string Record(string orderId, int cents);
}

// the monolith's own code, untouched
class MonolithRecorder : IOrderRecorder
{
    public string Record(string orderId, int cents) =>
        $"recorded {orderId}";
}

class LoyaltyService
{
    public bool Up { get; set; } = true;
    public List<string> Log { get; } = [];

    public void Notify(string orderId, int cents)
    {
        if (!Up)
            throw new InvalidOperationException("loyalty is down");
        Log.Add($"{orderId}:{cents / 100}");
    }
}

// the decorator forwards first, then tells the new service
class LoyaltyDecorator(
    IOrderRecorder inner, LoyaltyService loyalty)
    : IOrderRecorder
{
    public string Record(string orderId, int cents)
    {
        var result = inner.Record(orderId, cents);
        try
        {
            loyalty.Notify(orderId, cents);
        }
        catch (Exception e)
        {
            Console.WriteLine($"  skipped {orderId}: {e.Message}");
        }
        return result;
    }
}
```

```output
recorded A1
  skipped A2: loyalty is down
recorded A2
loyalty saw: [A1:25]
```

```notes
42 = "The original runs first and its result is kept."
49 = "A failure in the new service is logged and swallowed: the order is recorded anyway."
```

## incidente-notificacao.txt

{{quiz:c2-incident-1}}

# Parallel run: trust the old

- In a parallel run, the caller gets the old result and the new code runs beside it, only to be compared.
- Compare the fields that carry business meaning. Timestamps and generated ids always differ.
- The shadow path must not repeat real side effects, and must not hurt the caller when it fails.

## ideia.md

```md
# Parallel run: trust the old
- **Parallel run**: each request goes to both versions. The caller receives the **old** result.
- The new result is **compared**, never served. A difference is logged with the input that caused it.
- Compare only the **fields that matter** (a fee, a total). Times, generated ids and ordering are noise.
- Keep the comparison off the critical path: a short timeout, and any error in the shadow path is caught.
- The shadow path must be free of side effects: no email, no charge, no write to shared data. Read, or write to a sandbox.
- On a busy system, **sample**: compare a share of requests, and all of the risky ones.
- Cutover is a decision, not a date: switch when the differences are explained or fixed, over a full business cycle. Not every difference is a bug in the new code: some are old bugs nobody knew.
```

```panel
kind = "table"
title = "What to do with a difference"
header = ["Difference", "Likely cause", "Action"]
rows = [
  ["timestamp, id", "noise", "leave it out of the comparison"],
  ["rounding", "a rule written two ways", "decide which is right"],
  ["new fails alone", "a bug or a missing input", "fix, keep running"],
]
```

## ShadowCompare.java

```java
import java.util.*;

public class ShadowCompare {
    record Quote(int feeCents, long computedAtMs) {}

    static Quote oldQuote(int grams) {
        return new Quote((grams * 3 + 50) / 100, 1000L);
    }

    static Quote newQuote(int grams) {
        return new Quote(grams * 3 / 100, 1007L);
    }

    static int diffs = 0;

    // the caller always gets the old answer; the new one is only compared
    static Quote serve(int grams) {
        Quote served = oldQuote(grams);
        try {
            Quote shadow = newQuote(grams);
            if (served.feeCents() != shadow.feeCents()) {
                diffs++;
                System.out.println("DIFF grams=" + grams + " old=" + served.feeCents() + " new=" + shadow.feeCents());
            }
        } catch (RuntimeException e) {
            System.out.println("shadow failed: " + e.getMessage());
        }
        return served;
    }

    public static void main(String[] args) {
        int[] inputs = {100, 250, 1000, 333, 840};
        int total = 0;
        for (int grams : inputs) total += serve(grams).feeCents();
        System.out.println("served total: " + total);
        System.out.println("diffs: " + diffs + " of " + inputs.length);
    }
}
```

```output
DIFF grams=250 old=8 new=7
DIFF grams=333 old=10 new=9
served total: 76
diffs: 2 of 5
```

```notes
18 = "What the caller receives always comes from the old code."
21 = "Only the fee is compared. The computation time differs in every request and is left out."
25 = "A crash in the new code is logged and never reaches the caller."
```

```go name=shadow_compare.go
package main

import "fmt"

type Quote struct {
	FeeCents     int
	ComputedAtMs int64
}

func oldQuote(grams int) Quote {
	return Quote{(grams*3 + 50) / 100, 1000}
}

func newQuote(grams int) Quote {
	return Quote{grams * 3 / 100, 1007}
}

var diffs = 0

func compare(grams int, served Quote) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("shadow failed:", r)
		}
	}()
	shadow := newQuote(grams)
	if served.FeeCents != shadow.FeeCents {
		diffs++
		fmt.Printf("DIFF grams=%d old=%d new=%d\n",
			grams, served.FeeCents, shadow.FeeCents)
	}
}

// the caller always gets the old answer; the new one is only compared
func serve(grams int) Quote {
	served := oldQuote(grams)
	compare(grams, served)
	return served
}

func main() {
	inputs := []int{100, 250, 1000, 333, 840}
	total := 0
	for _, grams := range inputs {
		total += serve(grams).FeeCents
	}
	fmt.Println("served total:", total)
	fmt.Println("diffs:", diffs, "of", len(inputs))
}
```

```output
DIFF grams=250 old=8 new=7
DIFF grams=333 old=10 new=9
served total: 76
diffs: 2 of 5
```

```notes
22 = "A `panic` in the new code is recovered here and never reaches the caller."
27 = "Only the fee is compared. The computation time differs in every request and is left out."
38 = "What the caller receives always comes from the old code."
```

```python name=shadow_compare.py
from typing import NamedTuple


class Quote(NamedTuple):
    fee_cents: int
    computed_at_ms: int


def old_quote(grams: int) -> Quote:
    return Quote((grams * 3 + 50) // 100, 1000)


def new_quote(grams: int) -> Quote:
    return Quote(grams * 3 // 100, 1007)


diffs = 0


# the caller always gets the old answer; the new one is only compared
def serve(grams: int) -> Quote:
    global diffs
    served = old_quote(grams)
    try:
        shadow = new_quote(grams)
        if served.fee_cents != shadow.fee_cents:
            diffs += 1
            print(f"DIFF grams={grams} old={served.fee_cents} "
                  f"new={shadow.fee_cents}")
    except Exception as error:
        print(f"shadow failed: {error}")
    return served


inputs = [100, 250, 1000, 333, 840]
total = sum(serve(grams).fee_cents for grams in inputs)
print(f"served total: {total}")
print(f"diffs: {diffs} of {len(inputs)}")
```

```output
DIFF grams=250 old=8 new=7
DIFF grams=333 old=10 new=9
served total: 76
diffs: 2 of 5
```

```notes
23 = "What the caller receives always comes from the old code."
26 = "Only the fee is compared. The computation time differs in every request and is left out."
30 = "A crash in the new code is logged and never reaches the caller."
```

```typescript name=shadow-compare.ts
type Quote = { feeCents: number; computedAtMs: number };

function oldQuote(grams: number): Quote {
  return { feeCents: Math.floor((grams * 3 + 50) / 100), computedAtMs: 1000 };
}

function newQuote(grams: number): Quote {
  return { feeCents: Math.floor((grams * 3) / 100), computedAtMs: 1007 };
}

let diffs = 0;

// the caller always gets the old answer; the new one is only compared
function serve(grams: number): Quote {
  const served = oldQuote(grams);
  try {
    const shadow = newQuote(grams);
    if (served.feeCents !== shadow.feeCents) {
      diffs += 1;
      console.log(
        `DIFF grams=${grams} old=${served.feeCents} new=${shadow.feeCents}`,
      );
    }
  } catch (error) {
    console.log(`shadow failed: ${error}`);
  }
  return served;
}

const inputs = [100, 250, 1000, 333, 840];
const total = inputs.reduce((sum, grams) => sum + serve(grams).feeCents, 0);
console.log(`served total: ${total}`);
console.log(`diffs: ${diffs} of ${inputs.length}`);
```

```output
DIFF grams=250 old=8 new=7
DIFF grams=333 old=10 new=9
served total: 76
diffs: 2 of 5
```

```notes
18 = "Only the fee is compared. The computation time differs in every request and is left out."
25 = "A crash in the new code is logged and never reaches the caller."
27 = "What the caller receives always comes from the old code."
```

```kotlin name=shadow_compare.kt
data class Quote(val feeCents: Int, val computedAtMs: Long)

fun oldQuote(grams: Int) = Quote((grams * 3 + 50) / 100, 1000L)

fun newQuote(grams: Int) = Quote(grams * 3 / 100, 1007L)

var diffs = 0

// the caller always gets the old answer; the new one is only compared
fun serve(grams: Int): Quote {
    val served = oldQuote(grams)
    try {
        val shadow = newQuote(grams)
        if (served.feeCents != shadow.feeCents) {
            diffs++
            println("DIFF grams=$grams old=${served.feeCents} new=${shadow.feeCents}")
        }
    } catch (e: RuntimeException) {
        println("shadow failed: ${e.message}")
    }
    return served
}

fun main() {
    val inputs = intArrayOf(100, 250, 1000, 333, 840)
    var total = 0
    for (grams in inputs) total += serve(grams).feeCents
    println("served total: $total")
    println("diffs: $diffs of ${inputs.size}")
}
```

```output
DIFF grams=250 old=8 new=7
DIFF grams=333 old=10 new=9
served total: 76
diffs: 2 of 5
```

```notes
14 = "Only the fee is compared. The computation time differs in every request and is left out."
18 = "A crash in the new code is logged and never reaches the caller."
21 = "What the caller receives always comes from the old code."
```

```csharp name=shadow_compare.cs
int[] inputs = [100, 250, 1000, 333, 840];
var shadow = new ShadowRunner();
var total = 0;
foreach (var grams in inputs) total += shadow.Serve(grams).FeeCents;
Console.WriteLine($"served total: {total}");
Console.WriteLine($"mismatches: {shadow.Diffs} of {inputs.Length}");

record Quote(int FeeCents, long ComputedAtMs);

class ShadowRunner
{
    public int Diffs { get; private set; }

    static Quote OldQuote(int grams) =>
        new((grams * 3 + 50) / 100, 1000);

    static Quote NewQuote(int grams) => new(grams * 3 / 100, 1007);

    // the caller always gets the old answer; the new one is compared
    public Quote Serve(int grams)
    {
        var served = OldQuote(grams);
        try
        {
            var shadow = NewQuote(grams);
            if (served.FeeCents != shadow.FeeCents)
            {
                Diffs++;
                Console.WriteLine($"DIFF grams={grams} "
                    + $"old={served.FeeCents} "
                    + $"new={shadow.FeeCents}");
            }
        }
        catch (Exception e)
        {
            Console.WriteLine($"shadow failed: {e.Message}");
        }
        return served;
    }
}
```

```output
DIFF grams=250 old=8 new=7
DIFF grams=333 old=10 new=9
served total: 76
mismatches: 2 of 5
```

```notes
22 = "What the caller receives always comes from the old code."
26 = "Only the fee is compared. The computation time differs on every request and is left out."
36 = "A failure in the new code is logged and never reaches the caller."
```

## armadilha-sombra.txt

{{quiz:c3-trap-1}}

# Splitting the database

- Order: shared schema, read-only view, synced copy, move of the writer.
- When the writer moves, the old sync stops and the old grants go away. Two writers and a sync overwrite each other.

## ideia.md

```md
# Splitting the database
- **Shared database**: the new service uses the monolith's tables. It starts fast, but a change on one side breaks the other. Keep it short.
- **View**: the monolith still owns the table and exposes a **read-only view** with the columns the new service may read. The view is the contract, and the table can change behind it.
- **Sync**: the new service gets its own table, filled from the old one by events or CDC. One side is the source, and the sync runs in one direction.
- **Move the owner**: the new table becomes the source. Writes go to the new service, the old sync stops, and the old write grants are revoked.
- A **foreign key** cannot cross two databases. Keep the id as plain data and check it by a call or by a copy.
```

```panel
kind = "table"
title = "Stages of a split"
header = ["Stage", "Who writes", "New service reads"]
rows = [
  ["shared schema", "both, by habit", "the tables"],
  ["view", "monolith", "a read-only view"],
  ["sync", "monolith", "its own copy"],
  ["moved owner", "new service", "its own table"],
]
```

## incidente-dono-duplo.txt

{{quiz:c4-incident-1}}
