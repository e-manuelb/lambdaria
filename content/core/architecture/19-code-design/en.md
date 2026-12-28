+++
title = "Code design: smells and how to avoid them"
npc = "Joiner Olímpia Formão"
hello = [
  "You feel a warped board in your hand before you see it.",
  "Code is the same: the smell shows up while you are still writing.",
]
after = "Now, before you save the file, ask what the next change will cost."

[techniques.price-the-next-change]
name = "Price the next change"
desc = "Judge a smell by what it makes expensive: where code changes a lot, fix it first; where it never changes, it can wait."

[techniques.split-by-reason]
name = "Split by reason to change"
desc = "Cut a long method or a large class where the reasons to change part ways, and name each part."

[techniques.give-values-a-type]
name = "Give the value a type"
desc = "Values that travel together, or carry a rule of their own, become a type that validates at birth."

[techniques.behavior-with-its-data]
name = "Move behavior to its data"
desc = "When a method keeps asking another object for data, move the math there and ask for the result."

[techniques.one-home-per-rule]
name = "One home for each rule"
desc = "One decision, one place: a copied or scattered rule gets an owner. Look-alike code for different rules stays apart."

[techniques.delete-what-nobody-uses]
name = "Delete what nobody uses"
desc = "Dead code, hooks for a hypothetical future and comments that translate bad code all go."

[techniques.pin-then-step]
name = "Pin it down, then take short steps"
desc = "Before touching it, a test records what the code does today. Then one small step at a time, always green."

[techniques.type-per-variant]
name = "One type per variant"
desc = "A conditional repeated over the same type becomes one implementation per variant."
+++

# A smell is a cost of change

- A code smell is a sign that changing that spot will be expensive.
- It is not a bug or a matter of taste: the code runs.
- The bill arrives with the next change.

## idea.md

```md
# A smell is a cost of change
- A **code smell** is a shape in code that tends to make change slow or risky. The program works.
- **While writing**, picture the next likely request: how many places would you open, and how much would you have to understand first?
- **In review**, swap "it is ugly" for a consequence: "to change the discount, you have to read the e-mail sending".
- A smell is a clue, not a verdict. Sometimes the odd shape is the clearest one.
- The cost weighs where code **changes**. The repository history shows where that happens.
```

```panel
kind = "table"
title = "Taste or cost"
header = ["Complaint", "Say this instead"]
rows = [
  ["I don't like it", "which change gets expensive"],
  ["it is big", "what I must read to touch it"],
  ["it is confusing", "which mistake is easy to make"],
]
```

# Bloaters

- Long methods, large classes and long parameter lists grow a little at a time.
- Data clumps and primitive obsession hide a concept with no name.

## idea.md

```md
# Bloaters
- **Long method**: when you write a comment to open a block, extract the block and use the comment as its name.
- **Large class** (*god class*): methods that use different fields and change for different requests are different classes.
- **Long parameter list**: at the fourth argument, ask which ones travel together.
- **Data clump**: the same three fields in several signatures ask for a type.
- **Primitive obsession**: an e-mail as a `String`, money as a `double`. The compiler lets you swap one for another.
- The fix is a small type that validates at birth, the **value object** from DDD. In Java, a `record`.
```

```go name=ideia.md
# Bloaters
- **Long method**: when you write a comment to open a block, extract the block and use the comment as its name.
- **Large type** (the *god class* of other languages): methods that use different fields and change for different requests belong to different types.
- **Long parameter list**: at the fourth argument, ask which ones travel together.
- **Data clump**: the same three fields in several signatures ask for a type.
- **Primitive obsession**: an e-mail as a `string`, money as a `float64`. The compiler lets you pass one where another was meant.
- The fix is a small type that validates at birth, the **value object** from DDD. In Go, a struct with unexported fields and a constructor function that returns an `error`.
```

```python name=ideia.md
# Bloaters
- **Long method**: when you write a comment to open a block, extract the block and use the comment as its name.
- **Large class** (*god class*): methods that use different fields and change for different requests are different classes.
- **Long parameter list**: at the fourth argument, ask which ones travel together.
- **Data clump**: the same three fields in several signatures ask for a type.
- **Primitive obsession**: an e-mail as a `str`, money as a `float`. Python runs with one passed where another was meant.
- The fix is a small type that validates at birth, the **value object** from DDD. In Python, a `@dataclass(frozen=True)` that checks in `__post_init__`. Type hints are not enforced at run time: a checker such as mypy reads them.
```

```typescript name=ideia.md
# Bloaters
- **Long method**: when you write a comment to open a block, extract the block and use the comment as its name.
- **Large class** (*god class*): methods that use different fields and change for different requests are different classes.
- **Long parameter list**: at the fourth argument, ask which ones travel together.
- **Data clump**: the same three fields in several signatures ask for a type.
- **Primitive obsession**: e-mail and name as `string`, price and quantity as `number`. One passes for the other without error.
- The fix is a small type that validates when it is born, DDD's **value object**. In TypeScript, a class that checks in the constructor and keeps the value in a `#` field, so a look-alike object does not pass for it.
```

```kotlin name=ideia.md
# Bloaters
- **Long method**: when you write a comment to open a block, extract the block and use the comment as its name.
- **Large class** (*god class*): methods that use different fields and change for different requests are different classes.
- **Long parameter list**: at the fourth argument, ask which ones travel together.
- **Data clump**: the same three fields in several signatures ask for a type.
- **Primitive obsession**: e-mail and name as `String`, price and quantity as `Int`. One passes for the other without error.
- The fix is a small type that validates when it is created, DDD's **value object**. In Kotlin, a `value class` for a single value or a `data class` for the group, with `require` in its `init` block.
```

```panel
kind = "table"
title = "Signal and way out"
header = ["Signal", "Way out"]
rows = [
  ["block with a comment", "extract method"],
  ["fields in two groups", "extract class"],
  ["neighbouring arguments", "parameter object"],
]
```

## Invites.java

```java
public class Invites {
    record Email(String value) {
        Email {
            if (!value.contains("@")) throw new IllegalArgumentException("invalid email: " + value);
        }
    }

    static String invite(String name, String email) {
        return "invite for " + email + " (" + name + ")";
    }

    static String inviteTyped(String name, Email email) {
        return "invite for " + email.value() + " (" + name + ")";
    }

    public static void main(String[] args) {
        System.out.println(invite("lia@club.org", "Lia Prado"));
        try {
            System.out.println(inviteTyped("lia@club.org", new Email("Lia Prado")));
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
invite for Lia Prado (lia@club.org)
invalid email: Lia Prado
```

```notes
4 = "The format rule lives in the type."
17 = "Two swapped Strings: it compiles and comes out wrong."
19 = "With the type, the wrong text never becomes an Email."
```

```go name=invites.go
package main

import (
	"fmt"
	"strings"
)

type Email struct{ value string }

func NewEmail(value string) (Email, error) {
	if !strings.Contains(value, "@") {
		return Email{}, fmt.Errorf("invalid email: %s", value)
	}
	return Email{value}, nil
}

func invite(name, email string) string {
	return "invite for " + email + " (" + name + ")"
}

func inviteTyped(name string, email Email) string {
	return "invite for " + email.value + " (" + name + ")"
}

func main() {
	fmt.Println(invite("lia@club.org", "Lia Prado"))
	email, err := NewEmail("Lia Prado")
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(inviteTyped("lia@club.org", email))
}
```

```output
invite for Lia Prado (lia@club.org)
invalid email: Lia Prado
```

```notes
11 = "The format rule lives in the constructor."
26 = "Two swapped strings: it compiles and comes out wrong."
27 = "With the constructor, the wrong text is refused."
```

```python name=invites.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Email:
    value: str

    def __post_init__(self) -> None:
        if "@" not in self.value:
            raise ValueError(f"invalid email: {self.value}")


def invite(name: str, email: str) -> str:
    return f"invite for {email} ({name})"


def invite_typed(name: str, email: Email) -> str:
    return f"invite for {email.value} ({name})"


print(invite("lia@club.org", "Lia Prado"))
try:
    print(invite_typed("lia@club.org", Email("Lia Prado")))
except ValueError as error:
    print(error)
```

```output
invite for Lia Prado (lia@club.org)
invalid email: Lia Prado
```

```notes
9 = "The format rule lives in the type: it runs when the object is built."
21 = "Two swapped strings: it runs and comes out wrong."
23 = "With the type, the wrong text never becomes an Email."
```

```typescript name=invites.ts
class Email {
  readonly #value: string;

  constructor(value: string) {
    if (!value.includes("@")) throw new Error(`invalid email: ${value}`);
    this.#value = value;
  }

  get value(): string {
    return this.#value;
  }
}

function invite(name: string, email: string): string {
  return `invite for ${email} (${name})`;
}

function inviteTyped(name: string, email: Email): string {
  return `invite for ${email.value} (${name})`;
}

console.log(invite("lia@club.org", "Lia Prado"));
try {
  console.log(inviteTyped("lia@club.org", new Email("Lia Prado")));
} catch (error) {
  if (!(error instanceof Error)) throw error;
  console.log(error.message);
}
```

```output
invite for Lia Prado (lia@club.org)
invalid email: Lia Prado
```

```notes
5 = "The format rule lives in the type."
22 = "Two swapped strings: it compiles and comes out wrong."
24 = "With the type, the wrong text never becomes an Email."
```

```kotlin name=invites.kt
@JvmInline
value class Email(val value: String) {
    init {
        require("@" in value) { "invalid email: $value" }
    }
}

fun invite(name: String, email: String) =
    "invite for $email ($name)"

fun inviteTyped(name: String, email: Email) =
    "invite for ${email.value} ($name)"

fun main() {
    println(invite("lia@club.org", "Lia Prado"))
    try {
        println(inviteTyped("lia@club.org", Email("Lia Prado")))
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
invite for Lia Prado (lia@club.org)
invalid email: Lia Prado
```

```notes
4 = "The format rule lives in the type."
15 = "Two swapped Strings: it compiles and comes out wrong."
17 = "With the type, the wrong text never becomes an Email."
```

## incident-booking.log

{{quiz:c2-incident-1}}

# What changes together lives together

- A scattered change, or a class pulled from several sides, slows whoever edits it.
- Couplers: code that knows too much about another one's insides.

## idea.md

```md
# Change preventers and couplers
- **Shotgun surgery**: one decision, many edits. When you copy an `if` into a second file, stop and give it an owner.
- **Divergent change**: one class edited for unrelated reasons. Split it by reason.
- **Feature envy**: a method uses more of its neighbour's data than its own. Move the math.
- **Message chain**: `a.b().c().d()` ties the caller to the whole path. Ask the closest object for what you need.
- **Inappropriate intimacy**: reading or changing another class's internal fields. Give that class a named operation.
```

```panel
kind = "table"
title = "Two opposites"
header = ["Smell", "Symptom", "Direction"]
rows = [
  ["shotgun", "one request, many files", "gather"],
  ["divergent", "one file, many requests", "split"],
]
```

## Membership.java

```java
public class Membership {
    record Plan(int base, int perExtraClass, int includedClasses) {
        int monthlyPrice(int classes) {
            return base + Math.max(0, classes - includedClasses) * perExtraClass;
        }
    }

    // before: the invoice opens the plan and does its math
    static int priceInInvoice(Plan plan, int classes) {
        int extra = Math.max(0, classes - plan.includedClasses());
        return plan.base() + extra * plan.perExtraClass();
    }

    public static void main(String[] args) {
        Plan plan = new Plan(9000, 1500, 8);
        System.out.println("before: " + priceInInvoice(plan, 11));
        System.out.println("after:  " + plan.monthlyPrice(11));
    }
}
```

```output
before: 13500
after:  13500
```

```notes
4 = "The math uses the plan's own fields."
10 = "Envy: three reads from another object."
17 = "Same result, with a single owner."
```

```go name=membership.go
package main

import "fmt"

type Plan struct{ Base, PerExtraClass, IncludedClasses int }

func (p Plan) MonthlyPrice(classes int) int {
	return p.Base + max(0, classes-p.IncludedClasses)*p.PerExtraClass
}

// before: the invoice opens the plan and does its math
func priceInInvoice(plan Plan, classes int) int {
	extra := max(0, classes-plan.IncludedClasses)
	return plan.Base + extra*plan.PerExtraClass
}

func main() {
	plan := Plan{Base: 9000, PerExtraClass: 1500, IncludedClasses: 8}
	fmt.Println("before:", priceInInvoice(plan, 11))
	fmt.Println("after: ", plan.MonthlyPrice(11))
}
```

```output
before: 13500
after:  13500
```

```notes
8 = "The math uses the plan's own fields."
13 = "Envy: three reads from another type's data."
20 = "Same result, with a single owner."
```

```python name=membership.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Plan:
    base: int
    per_extra_class: int
    included_classes: int

    def monthly_price(self, classes: int) -> int:
        extra = max(0, classes - self.included_classes)
        return self.base + extra * self.per_extra_class


# before: the invoice opens the plan and does its math
def price_in_invoice(plan: Plan, classes: int) -> int:
    extra = max(0, classes - plan.included_classes)
    return plan.base + extra * plan.per_extra_class


plan = Plan(base=9000, per_extra_class=1500, included_classes=8)
print("before:", price_in_invoice(plan, 11))
print("after: ", plan.monthly_price(11))
```

```output
before: 13500
after:  13500
```

```notes
11 = "The math uses the plan's own fields."
17 = "Envy: three reads from another object."
23 = "Same result, with a single owner."
```

```typescript name=membership.ts
class Plan {
  readonly base: number;
  readonly perExtraClass: number;
  readonly includedClasses: number;

  constructor(base: number, perExtraClass: number, includedClasses: number) {
    this.base = base;
    this.perExtraClass = perExtraClass;
    this.includedClasses = includedClasses;
  }

  monthlyPrice(classes: number): number {
    const extra = Math.max(0, classes - this.includedClasses);
    return this.base + extra * this.perExtraClass;
  }
}

// before: the invoice opens the plan and does its math
function priceInInvoice(plan: Plan, classes: number): number {
  const extra = Math.max(0, classes - plan.includedClasses);
  return plan.base + extra * plan.perExtraClass;
}

const plan = new Plan(9000, 1500, 8);
console.log("before:", priceInInvoice(plan, 11));
console.log("after: ", plan.monthlyPrice(11));
```

```output
before: 13500
after:  13500
```

```notes
13 = "The math uses the plan's own fields."
20 = "Envy: three reads from another object."
26 = "Same result, with a single owner."
```

```kotlin name=membership.kt
data class Plan(
    val base: Int,
    val perExtraClass: Int,
    val includedClasses: Int,
) {
    fun monthlyPrice(classes: Int) =
        base + maxOf(0, classes - includedClasses) * perExtraClass
}

// before: the invoice opens the plan and does its math
fun priceInInvoice(plan: Plan, classes: Int): Int {
    val extra = maxOf(0, classes - plan.includedClasses)
    return plan.base + extra * plan.perExtraClass
}

fun main() {
    val plan = Plan(base = 9000, perExtraClass = 1500, includedClasses = 8)
    println("before: ${priceInInvoice(plan, 11)}")
    println("after:  ${plan.monthlyPrice(11)}")
}
```

```output
before: 13500
after:  13500
```

```notes
7 = "The math uses the plan's own fields."
12 = "Envy: three reads from another object."
19 = "Same result, with a single owner."
```

## incident-currency.txt

{{quiz:c3-incident-1}}

# Dispensables

- Code that is duplicated, dead or built for a future that never came costs reading time.
- A comment can hide a missing name.

## idea.md

```md
# Dispensables
- **Duplication**: the trouble is the same **knowledge** in two places. When the rule changes, one of them is left behind.
- Snippets that match by coincidence, for different rules, can stay apart: merging them ties unrelated changes together.
- **Dead code**: delete it. Version control keeps it.
- **Speculative generality**: an interface with one implementation and a parameter nobody passes, added "just in case". Write it when the second case arrives.
- **Comment as deodorant**: if it translates the code, rename or extract. A comment that says **why** stays.
```

```panel
kind = "table"
title = "Keep or drop"
header = ["Finding", "Decision"]
rows = [
  ["reason for an odd choice", "keep"],
  ["translation of the next line", "turn into a name"],
  ["method with no caller", "drop"],
]
```

## LateFee.java

{{quiz:c4-trap-1}}

# Refactoring without breaking

- Refactoring changes the shape, not the behavior.
- First a test, then small steps, each one easy to undo.

## idea.md

```md
# Refactoring without breaking
- **Test first**: without coverage, write a **characterization test** that records what the code does today, odd parts included.
- **Small steps**: one transformation, run the tests, commit. Do not mix a bug fix into the same step.
- **Extract method** and **introduce parameter object**: naming and grouping.
- **Replace primitive with value object**: one field at a time.
- **Replace conditional with polymorphism**: the same `if` over a type, repeated, becomes one implementation per type.
- Use the **IDE refactoring** to rename and move: it follows references that search and replace misses. Reflection and text configuration slip through.
```

```panel
kind = "flow"
title = "One cycle"
steps = ["tests green", "one small step", "tests green", "commit"]
```

## Rental.java

```java
public class Rental {
    sealed interface Room permits Rehearsal, Stage {
        int price(int hours);
    }

    record Rehearsal() implements Room {
        public int price(int hours) { return hours * 40; }
    }

    record Stage() implements Room {
        public int price(int hours) { return hours * 90 + 25; }
    }

    static int legacy(String type, int hours) {
        if (type.equals("REHEARSAL")) return hours * 40;
        return hours * 90 + 25;
    }

    public static void main(String[] args) {
        for (int hours : new int[] {1, 3}) {
            System.out.println("rehearsal " + hours + "h: " + legacy("REHEARSAL", hours) + " = " + new Rehearsal().price(hours));
            System.out.println("stage " + hours + "h: " + legacy("STAGE", hours) + " = " + new Stage().price(hours));
        }
    }
}
```

```output
rehearsal 1h: 40 = 40
stage 1h: 115 = 115
rehearsal 3h: 120 = 120
stage 3h: 295 = 295
```

```notes
7 = "Each variant answers for its own price."
14 = "The old one stays until the comparison passes."
21 = "Compare the two before deleting the old one."
```

```go name=rental.go
package main

import "fmt"

// lowercase: another package cannot implement price itself
type Room interface {
	price(hours int) int
}

type Rehearsal struct{}

func (Rehearsal) price(hours int) int { return hours * 40 }

type Stage struct{}

func (Stage) price(hours int) int { return hours*90 + 25 }

func legacy(kind string, hours int) int {
	if kind == "REHEARSAL" {
		return hours * 40
	}
	return hours*90 + 25
}

func compare(name, kind string, room Room, hours int) {
	fmt.Printf("%s %dh: %d = %d\n",
		name, hours, legacy(kind, hours), room.price(hours))
}

func main() {
	for _, hours := range []int{1, 3} {
		compare("rehearsal", "REHEARSAL", Rehearsal{}, hours)
		compare("stage", "STAGE", Stage{}, hours)
	}
}
```

```output
rehearsal 1h: 40 = 40
stage 1h: 115 = 115
rehearsal 3h: 120 = 120
stage 3h: 295 = 295
```

```notes
12 = "Each variant answers for its own price."
18 = "The old one stays until the comparison passes."
27 = "Compare the two before deleting the old one."
```

```python name=rental.py
from dataclasses import dataclass
from typing import Protocol


class Room(Protocol):
    def price(self, hours: int) -> int: ...


@dataclass(frozen=True)
class Rehearsal:
    def price(self, hours: int) -> int:
        return hours * 40


@dataclass(frozen=True)
class Stage:
    def price(self, hours: int) -> int:
        return hours * 90 + 25


def legacy(kind: str, hours: int) -> int:
    if kind == "REHEARSAL":
        return hours * 40
    return hours * 90 + 25


def compare(name: str, kind: str, room: Room, hours: int) -> None:
    print(f"{name} {hours}h: {legacy(kind, hours)} = {room.price(hours)}")


for hours in (1, 3):
    compare("rehearsal", "REHEARSAL", Rehearsal(), hours)
    compare("stage", "STAGE", Stage(), hours)
```

```output
rehearsal 1h: 40 = 40
stage 1h: 115 = 115
rehearsal 3h: 120 = 120
stage 3h: 295 = 295
```

```notes
12 = "Each variant answers for its own price."
21 = "The old one stays until the comparison passes."
28 = "Compare the two before deleting the old one."
```

```typescript name=rental.ts
interface Room {
  price(hours: number): number;
}

class Rehearsal implements Room {
  price(hours: number): number {
    return hours * 40;
  }
}

class Stage implements Room {
  price(hours: number): number {
    return hours * 90 + 25;
  }
}

function legacy(kind: string, hours: number): number {
  if (kind === "REHEARSAL") return hours * 40;
  return hours * 90 + 25;
}

function compare(name: string, kind: string, room: Room, hours: number): void {
  console.log(`${name} ${hours}h: ${legacy(kind, hours)} = ${room.price(hours)}`);
}

for (const hours of [1, 3]) {
  compare("rehearsal", "REHEARSAL", new Rehearsal(), hours);
  compare("stage", "STAGE", new Stage(), hours);
}
```

```output
rehearsal 1h: 40 = 40
stage 1h: 115 = 115
rehearsal 3h: 120 = 120
stage 3h: 295 = 295
```

```notes
5 = "Each variant answers for its own price."
17 = "The old one stays until the comparison passes."
23 = "Compare the two before deleting the old one."
```

```kotlin name=rental.kt
sealed interface Room {
    fun price(hours: Int): Int
}

data object Rehearsal : Room {
    override fun price(hours: Int) = hours * 40
}

data object Stage : Room {
    override fun price(hours: Int) = hours * 90 + 25
}

fun legacy(type: String, hours: Int) =
    if (type == "REHEARSAL") hours * 40 else hours * 90 + 25

fun compare(type: String, room: Room, hours: Int) {
    val name = type.lowercase()
    println("$name ${hours}h: ${legacy(type, hours)} = ${room.price(hours)}")
}

fun main() {
    for (hours in listOf(1, 3)) {
        compare("REHEARSAL", Rehearsal, hours)
        compare("STAGE", Stage, hours)
    }
}
```

```output
rehearsal 1h: 40 = 40
stage 1h: 115 = 115
rehearsal 3h: 120 = 120
stage 3h: 295 = 295
```

```notes
6 = "Each variant answers for its own price."
13 = "The old one stays until the comparison passes."
18 = "Compare the two before deleting the old one."
```

## Shipping.java

{{quiz:c5-trap-1}}

## incident-cleanup.txt

{{quiz:c5-incident-1}}

# When to leave it alone

- Refactoring is an investment: it needs a return and a safety net.
- Sometimes the right call is not to touch it now, and to say so.

## idea.md

```md
# When to leave it alone
- **Tight deadline**: make the requested change, record the debt with an owner and a date to come back.
- **Code about to disappear**: a module about to be deleted pays nothing back.
- **No tests and no way to add them**: changing the shape is a bet. Make the smallest possible edit and look for a point where you can test.
- **Code that works and nobody touches**: the smell charges no interest.
- Tidy what your task passes through, not the whole repository.
- A big rewrite abandoned halfway leaves two ways of doing the same thing.
```

```panel
kind = "table"
title = "Before you start"
header = ["Question", "If the answer is no"]
rows = [
  ["will it change again?", "leave it"],
  ["is there a safety net?", "add one, or edit the minimum"],
  ["does it fit the deadline?", "record the debt"],
]
```

## incident-rewrite.txt

{{quiz:c6-incident-1}}
