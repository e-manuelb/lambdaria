+++
title = "Payment regulation in the EU"
npc = "Inês"
hello = [
  "In Europe, payment code follows the law.",
  "It's not red tape: every rule changes your system. Come and see.",
]
after = "Classify early: whoever classifies late misses the regulator's deadline."

[techniques.card-token]
name = "A token instead of the card"
desc = "The backend stores only the token; screen and log show at most the first 6 and last 4 digits."

[techniques.dora-notification]
name = "DORA notification"
desc = "Major incident: notify the supervisor within 4 h of classification, at most 24 h after learning of it."

[techniques.exit-plan]
name = "Exit plan"
desc = "An ICT supplier with an exit strategy and tested continuity, so you can switch the route."
+++

# The card you don't see

- The less the backend touches the card, the smaller the PCI scope: the PAN goes straight to the provider and I store only the token.
- The CVV is never stored after authorization, not even encrypted. Screen and log show at most the first 6 and the last 4 digits.
- The most common leak comes from the log: an object printed with all its fields or a log of the request body.

## ideia.md

```md
# The card you don't see
- **PCI DSS** (Payment Card Industry Data Security Standard) applies to whoever stores, processes or transmits card data. Less contact, less audit scope.
- Like a front desk: it keeps the keys, and you keep only the locker number. The locker is the **token**.
- The card is typed into the provider's **hosted field** (an iframe or **SDK**, Software Development Kit). The **PAN** (Primary Account Number) goes straight to it.
- The **CVV** (Card Verification Value) is never stored after authorization, not even encrypted.
- On screen and in the log: at most the first 6 and the last 4 digits.
```

```notes
2 = "Every system connected to the card also falls in scope. The log server is one of them."
```

```panel
kind = "flow"
title = "The card's path"
caption = "The PAN never passes through your server."
steps = [
  "browser",
  "provider's hosted field",
  "token",
  "your backend",
  "provider charges by token",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## Charge.java

```java
public class Charge {
    static String mask(String pan) {
        int n = pan.length();
        return pan.substring(0, 6)
            + "*".repeat(n - 10) + pan.substring(n - 4);
    }

    record Leaky(String pan, long cents) {}

    record Clean(String pan, long cents) {
        @Override
        public String toString() {
            return "Clean[pan=" + mask(pan)
                + ", cents=" + cents + "]";
        }
    }

    public static void main(String[] args) {
        var pan = "4111111111111111";
        System.out.println(new Leaky(pan, 4_990));
        System.out.println(new Clean(pan, 4_990));
    }
}
```

```output
Leaky[pan=4111111111111111, cents=4990]
Clean[pan=411111******1111, cents=4990]
```

```notes
8 = "Records and Lombok's @Data generate a toString with every field. Logging the object is enough to leak the PAN."
12 = "Override the toString of every DTO (Data Transfer Object) that holds sensitive data."
```

```kotlin name=charge.kt
fun mask(pan: String): String =
    pan.take(6) + "*".repeat(pan.length - 10) +
        pan.takeLast(4)

data class Leaky(val pan: String, val cents: Long)

data class Clean(val pan: String, val cents: Long) {
    override fun toString() =
        "Clean(pan=${mask(pan)}, cents=$cents)"
}

fun main() {
    val pan = "4111111111111111"
    println(Leaky(pan, 4_990))
    println(Clean(pan, 4_990))
}
```

```output
Leaky(pan=4111111111111111, cents=4990)
Clean(pan=411111******1111, cents=4990)
```

```notes
5 = "A data class generates a toString with every property of the primary constructor. Logging the object is enough to leak the PAN."
8 = "Override the toString of every DTO (Data Transfer Object) that holds sensitive data."
```

```python name=charge.py
from dataclasses import dataclass


def mask(pan):
    middle = "*" * (len(pan) - 10)
    return pan[:6] + middle + pan[-4:]


@dataclass
class Leaky:
    pan: str
    cents: int


@dataclass
class Clean:
    pan: str
    cents: int

    def __repr__(self):
        return (f"Clean(pan={mask(self.pan)}, "
                f"cents={self.cents})")


pan = "4111111111111111"
print(Leaky(pan, 4_990))
print(Clean(pan, 4_990))
```

```output
Leaky(pan='4111111111111111', cents=4990)
Clean(pan=411111******1111, cents=4990)
```

```notes
9 = "`@dataclass` generates a `__repr__` with every field. Logging the object is enough to leak the PAN."
20 = "Write the `__repr__` of every DTO (Data Transfer Object) that holds sensitive data, or take the field out of it with `field(repr=False)`."
```

```go name=charge.go
package main

import (
	"fmt"
	"strings"
)

func mask(pan string) string {
	n := len(pan)
	return pan[:6] +
		strings.Repeat("*", n-10) + pan[n-4:]
}

type Leaky struct {
	Pan   string
	Cents int64
}

type Clean struct {
	Pan   string
	Cents int64
}

func (c Clean) String() string {
	return fmt.Sprintf("Clean[pan=%s, cents=%d]",
		mask(c.Pan), c.Cents)
}

func main() {
	pan := "4111111111111111"
	fmt.Println(Leaky{pan, 4_990})
	fmt.Println(Clean{pan, 4_990})
}
```

```output
{4111111111111111 4990}
Clean[pan=411111******1111, cents=4990]
```

```notes
14 = "Println shows every field of a struct with no String method. Logging the value is enough to leak the PAN."
24 = "Give every type with sensitive data a String method. %#v and encoding/json do not go through it."
```

```typescript name=charge.ts
import { inspect } from "node:util";

const mask = (pan: string) => pan.slice(0, 6)
  + "*".repeat(pan.length - 10) + pan.slice(-4);

type Leaky = { pan: string; cents: number };

class Clean {
  pan: string;
  cents: number;
  constructor(pan: string, cents: number) {
    this.pan = pan;
    this.cents = cents;
  }
  toJSON() {
    const pan = mask(this.pan);
    return { pan, cents: this.cents };
  }
  [inspect.custom]() {
    return this.toJSON();
  }
}

const pan = "4111111111111111";
const leaky: Leaky = { pan, cents: 4_990 };
const clean = new Clean(pan, 4_990);
console.log(leaky);
console.log(clean);
console.log(JSON.stringify(clean));
```

```output
{ pan: '4111111111111111', cents: 4990 }
{ pan: '411111******1111', cents: 4990 }
{"pan":"411111******1111","cents":4990}
```

```notes
6 = "`console.log` and `JSON.stringify` show every field. Logging the object is enough to leak the PAN."
15 = "Cover both paths in every sensitive DTO (Data Transfer Object): `toJSON` for JSON and `inspect.custom` for the console."
```

```csharp name=Charge.cs
var pan = "4111111111111111";
Console.WriteLine(new Leaky(pan, 4_990));
Console.WriteLine(new Clean(pan, 4_990));

record Leaky(string Pan, long Cents);

record Clean(string Pan, long Cents)
{
    static string Mask(string pan) => pan[..6]
        + new string('*', pan.Length - 10) + pan[^4..];

    public override string ToString() =>
        $"Clean {{ Pan = {Mask(Pan)}, Cents = {Cents} }}";
}
```

```output
Leaky { Pan = 4111111111111111, Cents = 4990 }
Clean { Pan = 411111******1111, Cents = 4990 }
```

```notes
5 = "A record generates a ToString with its public properties. Logging the object is enough to leak the PAN."
12 = "Override the ToString of every DTO (Data Transfer Object) that holds sensitive data."
```

```panel
kind = "list"
title = "Where the card escapes"
items = [
  "The request log. In Spring, `CommonsRequestLoggingFilter` with `includePayload` writes the whole body.",
  "An exception's message.",
  "The trace and the span.",
  "A queue dump.",
]
```

```panel
kind = "list"
track = "csharp"
title = "In ASP.NET Core"
items = [
  "HTTP logging with `HttpLoggingFields.RequestBody` (or `All`) logs the request body. The default leaves it out.",
]
```

# Strong authentication at checkout

- SCA asks for two factors from different categories, with dynamic linking to the amount and the payee. For cards online, it's 3-D Secure 2.
- An exemption is a request, and the issuer decides. A soft decline is the issuer asking for SCA: I retry with 3-D Secure instead of showing a decline.
- In a subscription, only the 1st charge has SCA. Later ones, initiated by the merchant, are out of scope.

## ideia.md

```md
# Strong authentication at checkout
- **PSD2** (Payment Services Directive 2) requires **SCA** (Strong Customer Authentication) when the customer initiates the payment.
- Two factors from different categories: what I **know**, what I **have**, what I **am**.
- **Dynamic linking**: the code is valid only for that amount and that payee.
- For cards online, SCA is **3-D Secure 2**. An **exemption** (low value, risk analysis) is a request: the issuer decides.
- A **soft decline** is not a decline: it's the issuer asking for SCA. Retry the charge with 3-D Secure.
- In a subscription, the 1st charge has SCA and creates the **mandate**. Later ones, initiated by the merchant (**MIT**, Merchant-Initiated Transaction), are out of scope.
```

```notes
5 = "The limits (€30, risk analysis bands) vary and change. For code, what counts is that the issuer can always require SCA."
```

```panel
kind = "table"
title = "Does it need SCA?"
header = ["Situation", "SCA"]
rows = [
  ["customer purchase", "yes"],
  ["exemption requested", "the issuer decides"],
  ["1st subscription charge", "yes, creates the mandate"],
  ["next monthly charge", "out of scope"],
]
```

## Checkout.java

```java
import java.util.List;

public class Checkout {
    sealed interface Result
        permits Approved, SoftDecline, Declined {}
    record Approved(String id) implements Result {}
    record SoftDecline(String code)
        implements Result {}
    record Declined(String reason)
        implements Result {}

    static String handle(Result r) {
        return switch (r) {
            case Approved a -> "confirm " + a.id();
            case SoftDecline s ->
                "3DS challenge and charge again";
            case Declined x -> "show: " + x.reason();
        };
    }

    public static void main(String[] args) {
        List<Result> cases = List.of(
            new Approved("ch_1"),
            new SoftDecline("authentication_required"),
            new Declined("insufficient funds"));
        for (Result r : cases)
            System.out.println(handle(r));
    }
}
```

```output
confirm ch_1
3DS challenge and charge again
show: insufficient funds
```

```notes
7 = "The soft decline comes back with its own code, such as authentication_required, separate from funds and from suspicion."
13 = "Sealed with switch: the compiler forces you to handle the soft decline."
```

```kotlin name=checkout.kt
sealed interface Result
data class Approved(val id: String) : Result
data class SoftDecline(val code: String) : Result
data class Declined(val reason: String) : Result

fun handle(r: Result): String = when (r) {
    is Approved -> "confirm ${r.id}"
    is SoftDecline -> "3DS challenge and charge again"
    is Declined -> "show: ${r.reason}"
}

fun main() {
    val cases = listOf(
        Approved("ch_1"),
        SoftDecline("authentication_required"),
        Declined("insufficient funds"))
    for (r in cases)
        println(handle(r))
}
```

```output
confirm ch_1
3DS challenge and charge again
show: insufficient funds
```

```notes
3 = "The soft decline comes back with its own code, such as authentication_required, separate from funds and from suspicion."
6 = "Sealed with `when`: the compiler forces you to handle the soft decline."
```

```python name=checkout.py
from dataclasses import dataclass
from typing import assert_never


@dataclass
class Approved:
    id: str


@dataclass
class SoftDecline:
    code: str


@dataclass
class Declined:
    reason: str


Result = Approved | SoftDecline | Declined


def handle(r: Result) -> str:
    match r:
        case Approved(id=charge):
            return f"confirm {charge}"
        case SoftDecline():
            return "3DS challenge and charge again"
        case Declined(reason=reason):
            return f"show: {reason}"
        case _:
            assert_never(r)


cases = [
    Approved("ch_1"),
    SoftDecline("authentication_required"),
    Declined("insufficient funds"),
]
for r in cases:
    print(handle(r))
```

```output
confirm ch_1
3DS challenge and charge again
show: insufficient funds
```

```notes
11 = "The soft decline comes back with its own code, such as authentication_required, separate from funds and from suspicion."
32 = "`match` allows a missing case; `assert_never` makes mypy report it."
```

```go name=checkout.go
package main

import "fmt"

type Result interface{ isResult() }

type Approved struct{ ID string }
type SoftDecline struct{ Code string }
type Declined struct{ Reason string }

func (Approved) isResult()    {}
func (SoftDecline) isResult() {}
func (Declined) isResult()    {}

func handle(r Result) string {
	switch x := r.(type) {
	case Approved:
		return "confirm " + x.ID
	case SoftDecline:
		return "3DS challenge and charge again"
	case Declined:
		return "show: " + x.Reason
	default:
		panic(fmt.Sprintf("unhandled result %T", x))
	}
}

func main() {
	cases := []Result{
		Approved{"ch_1"},
		SoftDecline{"authentication_required"},
		Declined{"insufficient funds"},
	}
	for _, r := range cases {
		fmt.Println(handle(r))
	}
}
```

```output
confirm ch_1
3DS challenge and charge again
show: insufficient funds
```

```notes
8 = "A soft decline has its own code, authentication_required: not funds, not suspicion."
23 = "Go does not force a type switch to cover every type: the default catches a forgotten one."
```

```typescript name=checkout.ts
type Result =
  | { kind: "approved"; id: string }
  | { kind: "soft-decline"; code: string }
  | { kind: "declined"; reason: string };

function handle(r: Result): string {
  switch (r.kind) {
    case "approved":
      return "confirm " + r.id;
    case "soft-decline":
      return "3DS challenge and charge again";
    case "declined":
      return "show: " + r.reason;
    default: {
      const never: never = r;
      throw new Error("unhandled: " + never);
    }
  }
}

const cases: Result[] = [
  { kind: "approved", id: "ch_1" },
  { kind: "soft-decline",
    code: "authentication_required" },
  { kind: "declined", reason: "insufficient funds" },
];
for (const r of cases) console.log(handle(r));
```

```output
confirm ch_1
3DS challenge and charge again
show: insufficient funds
```

```notes
3 = "The soft decline has its own code, like authentication_required, apart from funds and suspicion."
15 = "With `never`, a new result without a `case` does not compile: the compiler forces you to handle it."
```

```csharp name=Checkout.cs
Result[] cases =
[
    new Approved("ch_1"),
    new SoftDecline("authentication_required"),
    new Declined("insufficient funds"),
];
foreach (var r in cases)
    Console.WriteLine(Handle(r));

static string Handle(Result r) => r switch
{
    Approved a => "confirm " + a.Id,
    SoftDecline => "3DS challenge and charge again",
    Declined d => "show: " + d.Reason,
};

record Approved(string Id);
record SoftDecline(string Code);
record Declined(string Reason);

union Result(Approved, SoftDecline, Declined);
```

```output
confirm ch_1
3DS challenge and charge again
show: insufficient funds
```

```notes
4 = "The soft decline comes back with its own code, such as authentication_required, separate from funds and suspicion."
10 = "A union with switch needs no `_` arm: leave a case out and the compiler warns you."
```

## incidente-conversao.log

{{quiz:c2-incident-1}}

# Money that leaves in 10 seconds

- With SEPA Instant, the bank credits or rejects within 10 s, 24 hours a day: no nightly batch or window, and deploys without downtime.
- Before sending, VoP checks name and IBAN. Short timeout, no cache, and the result is stored with the payment.
- The ISO 20022 EndToEndId runs through every message and is the key for reconciliation.

## ideia.md

```md
# Money that leaves in 10 seconds
- **SEPA Instant** (Single Euro Payments Area): the payee's bank credits or rejects within **10 s**, **24/7**.
- The nightly batch and the maintenance window are gone. Deploys happen without downtime.
- Balance and fraud become synchronous checks, in hundreds of ms. Idempotency and reconciliation weigh more: the money really leaves.
- Before sending, **VoP** (Verification of Payee) checks the name against the **IBAN** (International Bank Account Number): match, partial match, no match or unavailable.
- **ISO 20022** is the standard form for the messages. The **EndToEndId** runs through all of them.
```

```notes
5 = "A valid IBAN only means it was typed correctly: it doesn't prove the account exists or that the name matches."
```

```panel
kind = "table"
title = "ISO 20022 families"
caption = "The EndToEndId is the same from pain to camt."
header = ["Family", "Example", "What for"]
rows = [
  ["`pain`", "`pain.001`", "customer's order to the bank"],
  ["`pacs`", "`pacs.008`, `pacs.002`", "transfer and status between banks"],
  ["`camt`", "`camt.053`, `camt.054`", "statement and notice, for reconciling"],
]
```

## Vop.java

```java
import java.util.concurrent.*;

public class Vop {
    enum Result {
        MATCH, PARTIAL, NO_MATCH, UNAVAILABLE
    }

    record Payment(String e2e, Result vop) {}

    static Result check(long bankMs) {
        return CompletableFuture.supplyAsync(() -> {
                sleep(bankMs);
                return Result.MATCH;
            })
            .orTimeout(800, TimeUnit.MILLISECONDS)
            .exceptionally(e -> Result.UNAVAILABLE)
            .join();
    }

    static void sleep(long ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) { }
    }

    public static void main(String[] args) {
        long t0 = System.currentTimeMillis();
        var a = new Payment("E2E-1", check(50));
        var b = new Payment("E2E-2", check(3_000));
        long spent = System.currentTimeMillis() - t0;
        System.out.println(a.e2e() + " vop=" + a.vop());
        System.out.println(b.e2e() + " vop=" + b.vop());
        var fast = spent < 1_200;
        System.out.println("under 1.2 s: " + fast);
    }
}
```

```output
E2E-1 vop=MATCH
E2E-2 vop=UNAVAILABLE
under 1.2 s: true
```

```notes
8 = "The vop stored in the record is proof of what the customer saw."
15 = "Short timeout: VoP spends the user's budget, not the 10 s one."
16 = "Unavailable is a result, not an error. No cache: the holder changes, and a stale result is worse than none."
```

```kotlin name=vop.kt
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.time.measureTime

enum class Result {
    MATCH, PARTIAL, NO_MATCH, UNAVAILABLE
}

data class Payment(val e2e: String, val vop: Result)

suspend fun check(bankMs: Long): Result =
    withTimeoutOrNull(800) {
        delay(bankMs)
        Result.MATCH
    } ?: Result.UNAVAILABLE

fun main() = runBlocking {
    val payments: List<Payment>
    val spent = measureTime {
        payments = listOf(
            Payment("E2E-1", check(50)),
            Payment("E2E-2", check(3_000)))
    }
    for (p in payments)
        println("${p.e2e} vop=${p.vop}")
    val fast = spent.inWholeMilliseconds < 1_200
    println("under 1.2 s: $fast")
}
```

```output
E2E-1 vop=MATCH
E2E-2 vop=UNAVAILABLE
under 1.2 s: true
```

```notes
10 = "The vop stored in the object is proof of what the customer saw."
13 = "Short timeout: VoP spends the user's budget, not the 10 s one."
16 = "Unavailable is a result, not an error. No cache: the holder changes, and a stale result is worse than none."
```

```python name=vop.py
import asyncio
import time
from dataclasses import dataclass
from enum import Enum

Result = Enum(
    "Result", "MATCH PARTIAL NO_MATCH UNAVAILABLE")


@dataclass(frozen=True)
class Payment:
    e2e: str
    vop: Result


async def check(bank_ms):
    try:
        async with asyncio.timeout(0.8):
            await asyncio.sleep(bank_ms / 1000)
            return Result.MATCH
    except TimeoutError:
        return Result.UNAVAILABLE


async def main():
    t0 = time.monotonic()
    a = Payment("E2E-1", await check(50))
    b = Payment("E2E-2", await check(3_000))
    spent = time.monotonic() - t0
    for p in (a, b):
        print(f"{p.e2e} vop={p.vop.name}")
    fast = spent < 1.2
    print(f"under 1.2 s: {fast}")


asyncio.run(main())
```

```output
E2E-1 vop=MATCH
E2E-2 vop=UNAVAILABLE
under 1.2 s: True
```

```notes
11 = "The vop stored in the object is proof of what the customer saw."
18 = "Short timeout: VoP spends the user's budget, not the 10 s one."
22 = "Unavailable is a result, not an error. No cache: the holder changes, and a stale result is worse than none."
```

```go name=vop.go
package main

import (
	"context"
	"fmt"
	"time"
)

type Result string

const (
	Match       Result = "MATCH"
	Partial     Result = "PARTIAL"
	NoMatch     Result = "NO_MATCH"
	Unavailable Result = "UNAVAILABLE"
)

type Payment struct {
	E2E string
	VoP Result
}

func check(bank time.Duration) Result {
	ctx, cancel := context.WithTimeout(
		context.Background(), 800*time.Millisecond)
	defer cancel()
	reply := make(chan Result, 1)
	go func() {
		time.Sleep(bank)
		reply <- Match
	}()
	select {
	case r := <-reply:
		return r
	case <-ctx.Done():
		return Unavailable
	}
}

func main() {
	start := time.Now()
	a := Payment{"E2E-1", check(50 * time.Millisecond)}
	b := Payment{"E2E-2", check(3 * time.Second)}
	spent := time.Since(start)
	fmt.Println(a.E2E, "vop="+string(a.VoP))
	fmt.Println(b.E2E, "vop="+string(b.VoP))
	fast := spent < 1200*time.Millisecond
	fmt.Println("under 1.2 s:", fast)
}
```

```output
E2E-1 vop=MATCH
E2E-2 vop=UNAVAILABLE
under 1.2 s: true
```

```notes
20 = "The vop stored in the struct is proof of what the customer saw."
24 = "Short timeout: VoP spends the user's budget, not the 10 s one."
36 = "Unavailable is a result, not an error. No cache: the holder changes, and a stale result is worse than none."
```

```typescript name=vop.ts
import { setTimeout as sleep }
  from "node:timers/promises";

type Result =
  | "MATCH" | "PARTIAL" | "NO_MATCH" | "UNAVAILABLE";

type Payment = { e2e: string; vop: Result };

async function lookup(
    bankMs: number): Promise<Result> {
  const signal = AbortSignal.timeout(800);
  try {
    await sleep(bankMs, undefined, { signal });
    return "MATCH";
  } catch {
    return "UNAVAILABLE";
  }
}

const t0 = performance.now();
const a: Payment =
  { e2e: "E2E-1", vop: await lookup(50) };
const b: Payment =
  { e2e: "E2E-2", vop: await lookup(3_000) };
const spent = performance.now() - t0;
console.log(a.e2e + " vop=" + a.vop);
console.log(b.e2e + " vop=" + b.vop);
console.log("under 1.2 s: " + (spent < 1_200));
```

```output
E2E-1 vop=MATCH
E2E-2 vop=UNAVAILABLE
under 1.2 s: true
```

```notes
7 = "The vop stored in the record is proof of what the customer saw."
11 = "Short timeout: VoP spends the user's budget, not the 10 s one."
16 = "Unavailable is a result, not an error. No cache: the holder changes, and a stale result is worse than none."
```

```csharp name=Vop.cs
var a = new Payment("E2E-1", await Check(10));
var b = new Payment("E2E-2", await Check(30_000));
Console.WriteLine($"{a.E2E} vop={a.Vop}");
Console.WriteLine($"{b.E2E} vop={b.Vop}");

static async Task<Result> Check(int bankMs)
{
    using var timeout = new CancellationTokenSource(800);
    try
    {
        await Task.Delay(bankMs, timeout.Token);
        return Result.Match;
    }
    catch (OperationCanceledException)
    {
        return Result.Unavailable;
    }
}

enum Result { Match, Partial, NoMatch, Unavailable }

record Payment(string E2E, Result Vop);
```

```output
E2E-1 vop=Match
E2E-2 vop=Unavailable
```

```notes
1 = "The vop stored in the record is proof of what the customer saw."
8 = "Short timeout: VoP spends the user's budget, not the 10 s one."
16 = "Unavailable is a result, not an error. No cache: the holder changes, and a stale result is worse than none."
```

## incidente-madrugada.log

{{quiz:c3-incident-1}}

# Incident with a regulatory clock

- DORA initial notification: 4 h after classifying and at most 24 h after detecting, whichever comes first.
- First hour: I declare, name an incident commander, mitigate before investigating and classify in parallel.
- Outsourcing doesn't outsource responsibility: the cloud going down is still my risk.

## ideia.md

```md
# The DORA clock
- **DORA** (Digital Operational Resilience Act) applies to banks and payment institutions. A major **ICT** (Information and Communication Technology) incident goes to the supervisor, with a deadline.
- Initial: **4 h** after classifying, at most **24 h** after detecting. Whichever comes **first** applies.
- Intermediate: within **72 h** of the initial. Final: within **1 month** of the last intermediate.
- First hour: declare, name an incident commander, mitigate before investigating and classify in parallel.
- Outsourcing doesn't outsource responsibility: the cloud that goes down is your risk. Ask for a register, a contract with an exit and tested continuity.
```

```notes
5 = "The classification criteria are written beforehand, in the runbook, with who decides and who notifies."
```

```panel
kind = "flow"
title = "The deadlines"
steps = [
  "detected",
  "classified as major",
  "initial",
  "intermediate",
  "final",
]
```

## Regulation.java

```java
import java.time.*;
import java.time.format.DateTimeFormatter;

public class Regulation {
    // DORA: 4 h from classification, max 24 h from detection
    static ZonedDateTime initialDeadline(
            ZonedDateTime detected,
            ZonedDateTime classified) {
        var byClassification = classified.plusHours(4);
        var byDetection = detected.plusHours(24);
        return byClassification.isBefore(byDetection)
            ? byClassification : byDetection;
    }

    public static void main(String[] args) {
        var lisbon = ZoneId.of("Europe/Lisbon");
        var f = DateTimeFormatter
            .ofPattern("dd/MM HH:mm");
        var det = ZonedDateTime.of(
            2026, 10, 29, 2, 10, 0, 0, lisbon);
        System.out.println("detected " + det.format(f));
        for (int hours : new int[] {2, 21}) {
            var cls = det.plusHours(hours);
            var end = initialDeadline(det, cls);
            System.out.println("classified "
                + cls.format(f) + " -> notify by "
                + end.format(f));
        }
    }
}
```

```output
detected 29/10 02:10
classified 29/10 04:10 -> notify by 29/10 08:10
classified 29/10 23:10 -> notify by 30/10 02:10
```

```notes
6 = "ZonedDateTime counts real hours. With LocalDateTime, a clock change in the middle of the incident gets the deadline wrong by 1 h."
```

```kotlin name=regulation.kt
import java.time.ZoneId
import java.time.ZonedDateTime
import java.time.format.DateTimeFormatter

// DORA: 4 h from classification, max 24 h from detection
fun initialDeadline(
    detected: ZonedDateTime,
    classified: ZonedDateTime,
): ZonedDateTime = minOf(
    classified.plusHours(4),
    detected.plusHours(24))

fun main() {
    val lisbon = ZoneId.of("Europe/Lisbon")
    val f = DateTimeFormatter.ofPattern("dd/MM HH:mm")
    val det = ZonedDateTime.of(
        2026, 10, 29, 2, 10, 0, 0, lisbon)
    println("detected ${det.format(f)}")
    for (hours in listOf(2L, 21L)) {
        val cls = det.plusHours(hours)
        val end = initialDeadline(det, cls)
        println("classified ${cls.format(f)} " +
            "-> notify by ${end.format(f)}")
    }
}
```

```output
detected 29/10 02:10
classified 29/10 04:10 -> notify by 29/10 08:10
classified 29/10 23:10 -> notify by 30/10 02:10
```

```notes
7 = "ZonedDateTime counts real hours. With LocalDateTime, a clock change in the middle of the incident gets the deadline wrong by 1 h."
```

```python name=regulation.py
from datetime import UTC, datetime, timedelta
from zoneinfo import ZoneInfo

LISBON = ZoneInfo("Europe/Lisbon")


# DORA: 4 h from classification, max 24 h from detection
def initial_deadline(detected, classified):
    return min(classified + timedelta(hours=4),
               detected + timedelta(hours=24))


def show(moment):
    return f"{moment.astimezone(LISBON):%d/%m %H:%M}"


det = datetime(2026, 10, 29, 2, 10, tzinfo=LISBON)
det = det.astimezone(UTC)
print("detected", show(det))
for hours in (2, 21):
    cls = det + timedelta(hours=hours)
    end = initial_deadline(det, cls)
    print(f"classified {show(cls)} "
          f"-> notify by {show(end)}")
```

```output
detected 29/10 02:10
classified 29/10 04:10 -> notify by 29/10 08:10
classified 29/10 23:10 -> notify by 30/10 02:10
```

```notes
18 = "Adding hours to a `ZoneInfo` datetime moves the wall clock: across a clock change, the deadline is off by 1 h. I count in UTC and convert only to display."
```

```go name=regulation.go
package main

import (
	"fmt"
	"time"
	_ "time/tzdata"
)

// DORA: 4 h from classification, max 24 h from detection
func initialDeadline(detected, classified time.Time) time.Time {
	byClassification := classified.Add(4 * time.Hour)
	byDetection := detected.Add(24 * time.Hour)
	if byClassification.Before(byDetection) {
		return byClassification
	}
	return byDetection
}

func main() {
	lisbon, err := time.LoadLocation("Europe/Lisbon")
	if err != nil {
		panic(err)
	}
	const f = "02/01 15:04"
	det := time.Date(2026, 10, 29, 2, 10, 0, 0, lisbon)
	fmt.Println("detected", det.Format(f))
	for _, hours := range []time.Duration{2, 21} {
		cls := det.Add(hours * time.Hour)
		end := initialDeadline(det, cls)
		fmt.Println("classified",
			cls.Format(f), "-> notify by",
			end.Format(f))
	}
}
```

```output
detected 29/10 02:10
classified 29/10 04:10 -> notify by 29/10 08:10
classified 29/10 23:10 -> notify by 30/10 02:10
```

```notes
6 = "time/tzdata embeds the time zone database in the binary, for containers that ship without it."
12 = "time.Time marks an instant, and Add counts real hours. AddDate adds calendar days, which can last 23 h or 25 h."
```

```typescript name=regulation.ts
const HOUR = 3_600_000; // ms

// DORA: 4 h from classification, 24 h from detection
function initialDeadline(
    detected: Date, classified: Date) {
  return new Date(Math.min(
    classified.getTime() + 4 * HOUR,
    detected.getTime() + 24 * HOUR));
}

const f = new Intl.DateTimeFormat("en-GB", {
  timeZone: "Europe/Lisbon",
  day: "2-digit", month: "2-digit",
  hour: "2-digit", minute: "2-digit",
});

function text(d: Date) {
  const p = Object.fromEntries(
    f.formatToParts(d).map((x) => [x.type, x.value]));
  return `${p["day"]}/${p["month"]} `
    + `${p["hour"]}:${p["minute"]}`;
}

// 29 Oct in Lisbon: winter time, UTC+0
const det = new Date("2026-10-29T02:10:00+00:00");
console.log("detected " + text(det));
for (const hours of [2, 21]) {
  const cls = new Date(det.getTime() + hours * HOUR);
  console.log("classified " + text(cls)
    + " -> notify by "
    + text(initialDeadline(det, cls)));
}
```

```output
detected 29/10 02:10
classified 29/10 04:10 -> notify by 29/10 08:10
classified 29/10 23:10 -> notify by 30/10 02:10
```

```notes
6 = "The sum runs on the instant, in real hours. Adding on the local clock is off by 1 h when the clock changes."
```

```csharp name=Regulation.cs
using System.Globalization;

var lisbon = TimeZoneInfo.FindSystemTimeZoneById("Europe/Lisbon");
var local = new DateTime(2026, 10, 29, 2, 10, 0);
var det = new DateTimeOffset(local, lisbon.GetUtcOffset(local));

Console.WriteLine($"detected {Show(det)}");
foreach (var hours in new[] { 2, 21 })
{
    var cls = det.AddHours(hours);
    var end = InitialDeadline(det, cls);
    Console.WriteLine(
        $"classified {Show(cls)} -> notify by {Show(end)}");
}

// DORA: 4 h from classification, max 24 h from detection
static DateTimeOffset InitialDeadline(
    DateTimeOffset detected, DateTimeOffset classified)
{
    var byClassification = classified.AddHours(4);
    var byDetection = detected.AddHours(24);
    return byClassification < byDetection
        ? byClassification : byDetection;
}

string Show(DateTimeOffset moment) =>
    TimeZoneInfo.ConvertTime(moment, lisbon)
        .ToString("dd/MM HH:mm", CultureInfo.InvariantCulture);
```

```output
detected 29/10 02:10
classified 29/10 04:10 -> notify by 29/10 08:10
classified 29/10 23:10 -> notify by 30/10 02:10
```

```notes
5 = "DateTimeOffset marks an instant, so AddHours counts real hours. With a local DateTime, a clock change mid-incident gets the deadline wrong by 1 h."
```

## incidente-nuvem.log

{{quiz:c4-incident-1}}

# Deeper: what the interviewer digs into

- With PSD3 and the PSR, the provider is liable for impersonation fraud: technical controls now carry financial weight.
- ISO 20022 in code: I validate against the XSD and convert to the domain at the boundary, without losing the EndToEndId.
- A hosted field doesn't bring PCI scope to zero: the page that loads the field still needs script control.

## ticket-golpe.txt

{{quiz:c5-incident-1}}

## Iso20022.java

```java
import java.io.StringReader;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.SchemaFactory;
import javax.xml.xpath.XPathFactory;
import org.xml.sax.InputSource;

public class Iso20022 {
    static final String XSD = """
        <schema xmlns="http://www.w3.org/2001/XMLSchema">
          <element name="pacs"><complexType><sequence>
            <element name="EndToEndId" type="string"/>
            <element name="Amt" type="decimal"/>
            <element name="CdtrIBAN" type="string"/>
          </sequence></complexType></element>
        </schema>""";

    record Received(
        String e2e, String amount, String iban) {}

    static Received read(String xml) throws Exception {
        var sf = SchemaFactory.newInstance(
            XMLConstants.W3C_XML_SCHEMA_NS_URI);
        var schema = sf.newSchema(src(XSD));
        schema.newValidator().validate(src(xml));
        var in = new InputSource(new StringReader(xml));
        var doc = DocumentBuilderFactory.newInstance()
            .newDocumentBuilder().parse(in);
        var xp = XPathFactory.newInstance().newXPath();
        return new Received(
            xp.evaluate("/pacs/EndToEndId", doc),
            xp.evaluate("/pacs/Amt", doc),
            xp.evaluate("/pacs/CdtrIBAN", doc));
    }

    static StreamSource src(String s) {
        return new StreamSource(new StringReader(s));
    }

    public static void main(String[] args)
            throws Exception {
        var ok = "<pacs><EndToEndId>E2E-9</EndToEndId>"
            + "<Amt>8000.00</Amt>"
            + "<CdtrIBAN>PT50000201231234567890154"
            + "</CdtrIBAN></pacs>";
        var missing = "<pacs><Amt>8000.00</Amt></pacs>";
        System.out.println(read(ok));
        try {
            read(missing);
        } catch (org.xml.sax.SAXException e) {
            var msg = e.getMessage().split(":")[0];
            System.out.println("rejected: " + msg);
        }
    }
}
```

```output
Received[e2e=E2E-9, amount=8000.00, iban=PT50000201231234567890154]
rejected: cvc-complex-type.2.4.a
```

```notes
10 = "In production, classes generated from the official XSD (XML Schema Definition), with JAXB (Jakarta XML Binding) or Prowide."
31 = "The generated type doesn't leave the boundary: the rest of the service sees your record."
```

```kotlin name=iso20022.kt
import java.io.StringReader
import javax.xml.XMLConstants
import javax.xml.parsers.DocumentBuilderFactory
import javax.xml.transform.stream.StreamSource
import javax.xml.validation.SchemaFactory
import javax.xml.xpath.XPathFactory
import org.xml.sax.InputSource
import org.xml.sax.SAXException

val XSD = """
    <schema xmlns="http://www.w3.org/2001/XMLSchema">
      <element name="pacs"><complexType><sequence>
        <element name="EndToEndId" type="string"/>
        <element name="Amt" type="decimal"/>
        <element name="CdtrIBAN" type="string"/>
      </sequence></complexType></element>
    </schema>""".trimIndent()

data class Received(
    val e2e: String, val amount: String, val iban: String)

fun src(s: String) = StreamSource(StringReader(s))

fun read(xml: String): Received {
    val sf = SchemaFactory.newInstance(
        XMLConstants.W3C_XML_SCHEMA_NS_URI)
    val schema = sf.newSchema(src(XSD))
    schema.newValidator().validate(src(xml))
    val doc = DocumentBuilderFactory.newInstance()
        .newDocumentBuilder()
        .parse(InputSource(StringReader(xml)))
    val xp = XPathFactory.newInstance().newXPath()
    return Received(
        xp.evaluate("/pacs/EndToEndId", doc),
        xp.evaluate("/pacs/Amt", doc),
        xp.evaluate("/pacs/CdtrIBAN", doc))
}

fun main() {
    val ok = "<pacs><EndToEndId>E2E-9</EndToEndId>" +
        "<Amt>8000.00</Amt>" +
        "<CdtrIBAN>PT50000201231234567890154" +
        "</CdtrIBAN></pacs>"
    val missing = "<pacs><Amt>8000.00</Amt></pacs>"
    println(read(ok))
    try {
        read(missing)
    } catch (e: SAXException) {
        val msg = e.message?.substringBefore(":")
        println("rejected: $msg")
    }
}
```

```output
Received(e2e=E2E-9, amount=8000.00, iban=PT50000201231234567890154)
rejected: cvc-complex-type.2.4.a
```

```notes
10 = "In production, classes generated from the official XSD (XML Schema Definition), with JAXB (Jakarta XML Binding) or Prowide."
33 = "The generated type doesn't leave the boundary: the rest of the service sees your data class."
```

```python name=iso20022.py
import xml.etree.ElementTree as ET
from dataclasses import dataclass

FIELDS = ["EndToEndId", "Amt", "CdtrIBAN"]


@dataclass(frozen=True)
class Received:
    e2e: str
    amount: str
    iban: str


def read(xml):
    root = ET.fromstring(xml)
    names = [child.tag for child in root]
    if root.tag != "pacs" or names != FIELDS:
        raise ValueError(f"wrong fields: {names}")
    return Received(*(child.text for child in root))


ok = ("<pacs><EndToEndId>E2E-9</EndToEndId>"
      "<Amt>8000.00</Amt>"
      "<CdtrIBAN>PT50000201231234567890154"
      "</CdtrIBAN></pacs>")
missing = "<pacs><Amt>8000.00</Amt></pacs>"
print(read(ok))
try:
    read(missing)
except ValueError as e:
    print("rejected:", e)
```

```output
Received(e2e='E2E-9', amount='8000.00', iban='PT50000201231234567890154')
rejected: wrong fields: ['Amt']
```

```notes
17 = "The standard library does not validate XSD (XML Schema Definition): I only check names and order. In production, validate with `xmlschema` or `lxml`."
19 = "Only the dataclass leaves the boundary: the rest of the service sees no XML."
```

```go name=iso20022.go
package main

import (
	"encoding/xml"
	"fmt"
)

type Received struct {
	E2E    string `xml:"EndToEndId"`
	Amount string `xml:"Amt"`
	IBAN   string `xml:"CdtrIBAN"`
}

func read(doc string) (Received, error) {
	var msg struct {
		XMLName xml.Name `xml:"pacs"`
		Received
	}
	err := xml.Unmarshal([]byte(doc), &msg)
	if err != nil {
		return Received{}, err
	}
	required := []struct{ tag, value string }{
		{"EndToEndId", msg.E2E},
		{"Amt", msg.Amount},
		{"CdtrIBAN", msg.IBAN},
	}
	for _, f := range required {
		if f.value == "" {
			return Received{}, fmt.Errorf("missing %s", f.tag)
		}
	}
	return msg.Received, nil
}

func main() {
	ok := "<pacs><EndToEndId>E2E-9</EndToEndId>" +
		"<Amt>8000.00</Amt>" +
		"<CdtrIBAN>PT50000201231234567890154" +
		"</CdtrIBAN></pacs>"
	missing := "<pacs><Amt>8000.00</Amt></pacs>"
	for _, doc := range []string{ok, missing} {
		r, err := read(doc)
		if err != nil {
			fmt.Println("rejected:", err)
			continue
		}
		fmt.Printf("%+v\n", r)
	}
}
```

```output
{E2E:E2E-9 Amount:8000.00 IBAN:PT50000201231234567890154}
rejected: missing EndToEndId
```

```notes
14 = "The standard library has no XSD validation: encoding/xml only maps. This checks presence only; type and format need further checks."
33 = "The XML shape doesn't leave the boundary: the rest of the service sees your struct."
```

```typescript name=iso20022.ts
// for this fixed shape only; real XML: parser + XSD
const SHAPE = new RegExp(
  "^<pacs><EndToEndId>([^<&]+)</EndToEndId>"
  + "<Amt>(\\d+\\.\\d{2})</Amt>"
  + "<CdtrIBAN>([A-Z0-9]+)</CdtrIBAN></pacs>$");

type Received =
  { e2e: string; amount: string; iban: string };

function read(xml: string): Received {
  const m = SHAPE.exec(xml);
  if (!m) throw new Error("wrong shape");
  return { e2e: m[1]!, amount: m[2]!, iban: m[3]! };
}

const ok = "<pacs><EndToEndId>E2E-9</EndToEndId>"
  + "<Amt>8000.00</Amt>"
  + "<CdtrIBAN>PT50000201231234567890154"
  + "</CdtrIBAN></pacs>";
const bad = "<pacs><Amt>8000.00</Amt></pacs>";
const r = read(ok);
console.log(`${r.e2e} | ${r.amount} | ${r.iban}`);
try {
  read(bad);
} catch (e) {
  if (e instanceof Error)
    console.log("rejected: " + e.message);
}
```

```output
E2E-9 | 8000.00 | PT50000201231234567890154
rejected: wrong shape
```

```notes
2 = "In production, an XML parser with the official XSD (XML Schema Definition), or types generated from it."
13 = "The bank's format doesn't leave the boundary: the rest of the service sees your type."
```

```csharp name=Iso20022.cs
using System.Globalization;
using System.Xml;
using System.Xml.Linq;
using System.Xml.Schema;

CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
const string Xsd = """
    <schema xmlns="http://www.w3.org/2001/XMLSchema">
      <element name="pacs"><complexType><sequence>
        <element name="EndToEndId" type="string"/>
        <element name="Amt" type="decimal"/>
        <element name="CdtrIBAN" type="string"/>
      </sequence></complexType></element>
    </schema>
    """;
var schemas = new XmlSchemaSet();
schemas.Add(null, XmlReader.Create(new StringReader(Xsd)));

var ok = "<pacs><EndToEndId>E2E-9</EndToEndId>"
    + "<Amt>8000.00</Amt>"
    + "<CdtrIBAN>PT50000201231234567890154"
    + "</CdtrIBAN></pacs>";
var missing = "<pacs><Amt>8000.00</Amt></pacs>";
Console.WriteLine(Read(ok));
try
{
    Read(missing);
}
catch (XmlSchemaValidationException e)
{
    Console.WriteLine($"rejected: {e.Message.Split('.')[0]}");
}

Received Read(string xml)
{
    var doc = XDocument.Parse(xml);
    doc.Validate(schemas, null); // no handler: it throws
    var root = doc.Root!;
    return new Received(
        (string)root.Element("EndToEndId")!,
        (decimal)root.Element("Amt")!,
        (string)root.Element("CdtrIBAN")!);
}

record Received(string E2E, decimal Amount, string Iban);
```

```output
Received { E2E = E2E-9, Amount = 8000.00, Iban = PT50000201231234567890154 }
rejected: The element 'pacs' has invalid child element 'Amt'
```

```notes
37 = "In production, classes generated from the official XSD (XML Schema Definition) replace the hand-written reading."
39 = "The XML types don't leave the boundary: the rest of the service sees your record."
```

## pci-v4.md

```md
# PCI scope never reaches zero
- With hosted fields, you fall under **SAQ A** (Self-Assessment Questionnaire A), the lightest one. But the scope never reaches zero.
- The page that loads the field can be tampered with by a script (skimming): the integrity of its scripts is still mandatory.
```

```panel
kind = "list"
title = "What pulls the scope back in"
items = [
  "A proxy that reads the request body.",
  "Logging at the gateway.",
  "A PAN in a queue.",
]
```
