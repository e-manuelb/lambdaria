+++
title = "DDD: domain, aggregates and bounded contexts"
npc = "Interpreter Ondina"
hello = [
  "On every island, \"customer\" means something different.",
  "I don't mix the languages. Each island speaks its own.",
]
after = "Want to change the block? Ask the root, never the pieces."

[techniques.change-through-root]
name = "Only through the root"
desc = "The aggregate's children are added and changed only through methods of the root, which checks the invariant; never save the child directly."

[techniques.value-object]
name = "Value object"
desc = "An immutable type that validates itself in the constructor replaces loose text: an invalid ZIP code never even exists (in Java, a record instead of the String)."

[techniques.reference-by-id]
name = "Another aggregate by id"
desc = "Keep the other aggregate's id, not the object: the transaction stays within one aggregate and nothing drags in half the database (in Java, Long customerId, not @ManyToOne Customer)."
+++

# The same word, four models

- A bounded context is the boundary where a model and its language hold: the Customer of Collections is not the Customer of Invoicing, and each has its own, linked only by id.
- Ubiquitous language: the name the business uses in the meeting is the class name (Receivable, DunningSchedule); translation is where the requirement gets lost.
- I cut a service or module by context, not by noun: the 80-field Customers service is the classic mistake. Context is a design decision; becoming a service, a deploy one.
- The core domain (what sets the business apart) deserves the best model; the generic part (login, email, gateway) is bought.

## ideia.md

```md
# The same word, four models
- **DDD** (Domain-Driven Design): the code speaks the language of the business.
- For sales, **customer** is who signed the plan. For finance, it is who owes money.
- **Ubiquitous language**: the name from the meeting is the class name. Finance says "receivable"? The code has `Receivable`.
- **Bounded context**: the boundary where a model and its language hold. Inside it, "customer" has a single meaning.
- Each context has its own `Customer`, linked by id, by events or by a small **API** (Application Programming Interface). Never by the tables.
- Cut a service or module **by context, not by noun**.
- **Core domain**, what sets the business apart, gets the best model. The generic part (login, email, gateway) is bought off the shelf.
```

```notes
5 = "Modular monolith first: one package per context. Becoming a separate service is a deploy decision."
```

```panel
kind = "table"
title = "Customer in four contexts"
caption = "Four models, linked only by id."
header = ["Context", "What \"customer\" means"]
rows = [
  ["Subscriptions", "subscriber: plan and period"],
  ["Invoicing", "billed party: tax data"],
  ["Collections", "debtor: arrears, contact, agreements"],
  ["Payments", "payer: saved card (token)"],
]
```

## incidente-clientes.txt

{{quiz:c1-incident-1}}

# Value without identity

- An entity has an identity that survives changes to its attributes (order 4512); a value object is defined only by its values (Money, Email, Cpf; a CPF is Brazil's individual taxpayer ID), is immutable, and two equal ones are interchangeable.
- In Java 21, a value object is a record with a compact constructor: it validates and normalizes at birth, so an invalid value does not exist and equals comes for free.
- Replacing String cpf with a Cpf record removes scattered validation and makes the compiler refuse a ZIP code where a CPF is expected.

## ideia.md

```md
# Value without identity
- An **entity** has an identity: order 4512 is still itself when it changes address.
- A **value object** is just its values: `Money`, `Email`. Immutable; two equal ones are interchangeable.
- A R$ 20 bill is worth any other. Your cart is yours, even if you swap half the purchases.
- In Java 21: **record with a compact constructor**. It validates at birth, and `equals` comes for free.
- `String cpf` in 40 methods: validated here, forgotten there. The **CPF** becomes `record Cpf`, and the compiler refuses a **ZIP code** in its place.
```

```kotlin name=ideia.md
# Value without identity
- An **entity** has an identity: order 4512 is still itself when it changes address.
- A **value object** is just its values: `Money`, `Email`. Immutable; two equal ones are interchangeable.
- A R$ 20 bill is worth any other. Your cart is yours, even if you swap half the purchases.
- In Kotlin: **`data class` or `value class`** with `require`. It validates at birth, and `equals` comes for free.
- `String cpf` in 40 methods: validated here, forgotten there. The **CPF** becomes `value class Cpf`, and the compiler refuses a **ZIP code** in its place.
```

```python name=ideia.md
# Value without identity
- An **entity** has an identity: order 4512 is still itself when it changes address.
- A **value object** is just its values: `Money`, `Email`. Immutable; two equal ones are interchangeable.
- A R$ 20 bill is worth any other. Your cart is yours, even if you swap half the purchases.
- In Python: **frozen dataclass with `__post_init__`**. It validates at birth, and `__eq__` comes for free.
- `cpf: str` in 40 methods: validated here, forgotten there. The **CPF** becomes `class Cpf`, and mypy refuses a **ZIP code** in its place.
```

```go name=ideia.md
# Value without identity
- An **entity** has an identity: order 4512 is still itself when it changes address.
- A **value object** is just its values: `Money`, `Email`. Immutable; two equal ones are interchangeable.
- A R$ 20 bill is worth any other. Your cart is yours, even if you swap half the purchases.
- In Go: a **struct** with unexported fields and a `New...` function that validates. `==` compares field by field. The zero value still exists.
- `cpf string` in 40 functions: validated here, forgotten there. The **CPF** becomes a `Cpf` type, and the compiler refuses a **ZIP code** in its place.
```

```php name=ideia.md
# Value without identity
- An **entity** has an identity: order 4512 is still itself when it changes address.
- A **value object** is just its values: `Money`, `Email`. Immutable; two equal ones are interchangeable.
- A R$ 20 bill is worth any other. Your cart is yours, even if you swap half the purchases.
- In PHP: **`final readonly class` that validates in the constructor**. It validates at birth, and `==` compares the properties.
- `string $cpf` in 40 methods: validated here, forgotten there. The **CPF** becomes `class Cpf`, and PHP throws a `TypeError` if a **ZIP code** shows up in its place.
```

```panel
kind = "table"
title = "The two blocks"
header = ["", "Entity", "Value object"]
rows = [
  ["Defines", "identity", "the values"],
  ["Changes?", "yes", "no: swap for another"],
  ["Equal when", "same id", "same content"],
  ["Examples", "`Order`, `User`", "`Money`, `Email`, `ZipCode`"],
]
```

## Values.java

```java
import java.math.BigDecimal;
import java.math.RoundingMode;

public class Values {
    record Email(String value) {
        Email {
            if (!value.matches("[^@]+@[^@]+\\..+"))
                throw new IllegalArgumentException(
                    "invalid email: " + value);
            value = value.toLowerCase();
        }
    }

    record Money(BigDecimal value) {
        Money {
            if (value.signum() < 0)
                throw new IllegalArgumentException(
                    "negative value");
            value = value.setScale(2,
                RoundingMode.HALF_EVEN);
        }
        static Money brl(String v) {
            return new Money(new BigDecimal(v));
        }
    }

    record Cpf(String value) {
        Cpf {
            value = value.replaceAll("\\D", "");
            if (value.length() != 11)
                throw new IllegalArgumentException(
                    "invalid CPF: " + value);
        }
    }

    record ZipCode(String value) {}

    static void register(Cpf cpf, ZipCode zip) {}
    // register(zip, cpf); -> does not compile

    public static void main(String[] args) {
        System.out.println(new Email("Ana@Shop.com")
            .equals(new Email("ana@shop.com")));
        System.out.println(Money.brl("19.9")
            .equals(Money.brl("19.90")));
        System.out.println(Money.brl("19.9"));
        System.out.println(new Cpf("123.456.789-09"));
        try {
            new Email("bia@shop");
        } catch (IllegalArgumentException e) {
            System.out.println("rejected: "
                + e.getMessage());
        }
    }
}
```

```output
true
true
Money[value=19.90]
Cpf[value=12345678909]
rejected: invalid email: bia@shop
```

```notes
6 = "Compact constructor: runs before the fields are assigned. You can validate and rewrite the parameter."
19 = "`BigDecimal.equals` compares the scale: without this, 19.9 and 19.90 would be different."
39 = "With `String, String`, the swap would compile and the bug would go to production."
```

```kotlin name=values.kt
import java.math.BigDecimal
import java.math.RoundingMode

// private constructor: only of() creates an Email
@ConsistentCopyVisibility
data class Email private constructor(val value: String) {
    companion object {
        fun of(text: String): Email {
            require(Regex("[^@]+@[^@]+\\..+")
                .matches(text)) {
                "invalid email: $text"
            }
            return Email(text.lowercase())
        }
    }
}

@ConsistentCopyVisibility
data class Money private constructor(
    val value: BigDecimal,
) {
    companion object {
        fun brl(text: String): Money {
            val v = text.toBigDecimal()
            require(v.signum() >= 0) { "negative value" }
            return Money(
                v.setScale(2, RoundingMode.HALF_EVEN))
        }
    }
}

@JvmInline
value class Cpf private constructor(val value: String) {
    companion object {
        fun of(text: String): Cpf {
            val digits = text.filter { it.isDigit() }
            require(digits.length == 11) {
                "invalid CPF: $digits"
            }
            return Cpf(digits)
        }
    }
}

@JvmInline
value class ZipCode(val value: String)

fun register(cpf: Cpf, zip: ZipCode) {}
// register(zip, cpf) -> does not compile

fun main() {
    println(Email.of("Ana@Shop.com") ==
        Email.of("ana@shop.com"))
    println(Money.brl("19.9") ==
        Money.brl("19.90"))
    println(Money.brl("19.9"))
    println(Cpf.of("123.456.789-09"))
    try {
        Email.of("bia@shop")
    } catch (e: IllegalArgumentException) {
        println("rejected: ${e.message}")
    }
}
```

```output
true
true
Money(value=19.90)
Cpf(value=12345678909)
rejected: invalid email: bia@shop
```

```notes
9 = "Validates in the factory: with a private constructor, `of` is the only way to create an Email from outside."
27 = "`BigDecimal.equals` compares the scale: without this, 19.9 and 19.90 would be different."
48 = "With `String, String`, the swap would compile and the bug would go to production."
```

```python name=values.py
import re
from dataclasses import dataclass
from decimal import ROUND_HALF_EVEN, Decimal


@dataclass(frozen=True)
class Email:
    value: str

    def __post_init__(self) -> None:
        if not re.fullmatch(r"[^@]+@[^@]+\..+", self.value):
            raise ValueError(
                f"invalid email: {self.value}"
            )
        object.__setattr__(
            self, "value", self.value.lower()
        )


@dataclass(frozen=True)
class Money:
    value: Decimal

    def __post_init__(self) -> None:
        if self.value < 0:
            raise ValueError("negative value")
        cents = self.value.quantize(
            Decimal("0.01"), ROUND_HALF_EVEN
        )
        object.__setattr__(self, "value", cents)

    @classmethod
    def brl(cls, v: str) -> "Money":
        return cls(Decimal(v))


@dataclass(frozen=True)
class Cpf:
    value: str

    def __post_init__(self) -> None:
        digits = re.sub(r"\D", "", self.value)
        if len(digits) != 11:
            raise ValueError(f"invalid CPF: {digits}")
        object.__setattr__(self, "value", digits)


@dataclass(frozen=True)
class ZipCode:
    value: str


def register(cpf: Cpf, zip_code: ZipCode) -> None: ...


# register(zip_code, cpf) -> mypy refuses


print(Email("Ana@Shop.com") == Email("ana@shop.com"))
print(Money.brl("19.9") == Money.brl("19.90"))
print(Money.brl("19.9"))
print(Cpf("123.456.789-09"))
try:
    Email("bia@shop")
except ValueError as e:
    print(f"rejected: {e}")
```

```output
True
True
Money(value=Decimal('19.90'))
Cpf(value='12345678909')
rejected: invalid email: bia@shop
```

```notes
10 = "`__post_init__` runs after the fields are set. In a frozen class, `object.__setattr__` writes them: validate and normalize here."
27 = "`quantize` leaves every value with 2 decimal places, so they all print the same way."
49 = "With `str, str`, mypy would accept the swap and the bug would go to production."
```


```go name=values.go
package main

import (
	"errors"
	"fmt"
	"regexp"
	"strconv"
	"strings"
)

var emailShape = regexp.MustCompile(`^[^@]+@[^@]+\..+$`)

type Email struct{ value string }

func NewEmail(v string) (Email, error) {
	if !emailShape.MatchString(v) {
		return Email{}, errors.New("invalid email: " + v)
	}
	return Email{strings.ToLower(v)}, nil
}

type Money struct{ cents int64 }

// "19.9" and "19.90" become the same 1990
func BRL(v string) (Money, error) {
	units, frac, _ := strings.Cut(v, ".")
	n, err := strconv.ParseInt(units+(frac + "00")[:2], 10, 64)
	if err != nil || n < 0 || len(frac) > 2 {
		return Money{}, errors.New("invalid value: " + v)
	}
	return Money{n}, nil
}

func (m Money) String() string {
	return fmt.Sprintf("Money{%d.%02d}", m.cents/100, m.cents%100)
}

type Cpf struct{ value string }

func NewCpf(v string) (Cpf, error) {
	d := regexp.MustCompile(`\D`).ReplaceAllString(v, "")
	if len(d) != 11 {
		return Cpf{}, errors.New("invalid CPF: " + v)
	}
	return Cpf{d}, nil
}

func (c Cpf) String() string { return "Cpf{" + c.value + "}" }

type ZipCode struct{ value string }

func register(cpf Cpf, zip ZipCode) {}

// register(zip, cpf) -> does not compile

func main() {
	a, _ := NewEmail("Ana@Shop.com")
	b, _ := NewEmail("ana@shop.com")
	fmt.Println(a == b)
	x, _ := BRL("19.9")
	y, _ := BRL("19.90")
	fmt.Println(x == y)
	fmt.Println(x)
	c, _ := NewCpf("123.456.789-09")
	fmt.Println(c)
	if _, err := NewEmail("bia@shop"); err != nil {
		fmt.Println("rejected:", err)
	}
}
```

```output
true
true
Money{19.90}
Cpf{12345678909}
rejected: invalid email: bia@shop
```

```notes
15 = "Other packages cannot set the unexported field, so they build a valid value through this function. The zero value `Email{}` still exists."
27 = "Cents in an `int64`: `19.9` and `19.90` become the same number."
52 = "With `string, string`, the swap would compile and the bug would go to production."
```

```typescript name=values.ts
class Email {
  readonly value: string;
  constructor(value: string) {
    if (!/^[^@]+@[^@]+\..+$/.test(value))
      throw new RangeError(`invalid email: ${value}`);
    this.value = value.toLowerCase();
  }
  equals(other: Email) { return this.value === other.value; }
}

class Money {
  readonly cents: number;
  private constructor(cents: number) { this.cents = cents; }
  static brl(text: string): Money {
    if (!/^\d+(\.\d{1,2})?$/.test(text))
      throw new RangeError(`invalid value: ${text}`);
    return new Money(Math.round(Number(text) * 100));
  }
  equals(other: Money) { return this.cents === other.cents; }
  toString() { return `R$ ${(this.cents / 100).toFixed(2)}`; }
}

class Cpf {
  readonly #digits: string;
  constructor(text: string) {
    this.#digits = text.replace(/\D/g, "");
    if (this.#digits.length !== 11)
      throw new RangeError(`invalid CPF: ${text}`);
  }
  toString() { return this.#digits; }
}

class ZipCode {
  readonly #text: string;
  constructor(text: string) { this.#text = text; }
  toString() { return this.#text; }
}

function register(cpf: Cpf, zip: ZipCode) {}
// register(zip, cpf); -> does not compile

console.log(new Email("Ana@Shop.com")
  .equals(new Email("ana@shop.com")));
console.log(Money.brl("19.9").equals(Money.brl("19.90")));
console.log(String(Money.brl("19.9")));
console.log(String(new Cpf("123.456.789-09")));
try {
  new Email("bia@shop");
} catch (error) {
  console.log(`rejected: ${(error as Error).message}`);
}
```

```output
true
true
R$ 19.90
12345678909
rejected: invalid email: bia@shop
```

```notes
3 = "The constructor runs at birth: it validates and normalizes before anyone holds the object."
17 = "Integer cents: \"19.9\" and \"19.90\" both become 1990, so they are equal."
40 = "With two plain strings, the swap would compile and the bug would go to production."
```

```php name=values.php
<?php

declare(strict_types=1);

final readonly class Email
{
    public string $value;

    public function __construct(string $value)
    {
        if (preg_match('/^[^@]+@[^@]+\..+$/', $value) !== 1) {
            throw new InvalidArgumentException(
                "invalid email: $value",
            );
        }
        $this->value = strtolower($value);
    }
}

final readonly class Money
{
    private function __construct(public int $cents)
    {
        if ($cents < 0) {
            throw new InvalidArgumentException('negative value');
        }
    }

    /** @param numeric-string $text */
    public static function brl(string $text): self
    {
        return new self((int) bcmul($text, '100'));
    }

    public function format(): string
    {
        return 'Money(' . bcdiv((string) $this->cents, '100', 2) . ')';
    }
}

final readonly class Cpf
{
    public string $value;

    public function __construct(string $value)
    {
        $digits = (string) preg_replace('/\D/', '', $value);
        if (strlen($digits) !== 11) {
            throw new InvalidArgumentException(
                "invalid CPF: $digits",
            );
        }
        $this->value = $digits;
    }
}

final readonly class ZipCode
{
    public function __construct(public string $value) {}
}

function register(Cpf $cpf, ZipCode $zip): void {}
// register($zip, $cpf); -> TypeError; PHPStan flags it too

// == on two objects compares their properties
var_dump(new Email('Ana@Shop.com') == new Email('ana@shop.com'));
var_dump(Money::brl('19.9') == Money::brl('19.90'));
echo Money::brl('19.9')->format(), PHP_EOL;
echo 'Cpf(', new Cpf('123.456.789-09')->value, ')', PHP_EOL;
try {
    new Email('bia@shop');
} catch (InvalidArgumentException $e) {
    echo 'rejected: ', $e->getMessage(), PHP_EOL;
}
```

```output
bool(true)
bool(true)
Money(19.90)
Cpf(12345678909)
rejected: invalid email: bia@shop
```

```notes
16 = "The constructor validates before assigning the property, so it can rewrite the value first."
32 = "Text 19.9 and 19.90 become the same cents, so `==` sees one value."
63 = "With two plain strings, the swap would run and the bug would go to production."
```

## armadilha.java

{{quiz:c2-trap-1}}

# The aggregate guards the rule

- An aggregate is the group that changes together to protect an invariant: the subscription and its users, with at most N users.
- The root is the only door: nobody saves a child directly, and there is one repository per root, not per table.
- Counting and inserting outside the root causes write skew: two requests read 3, both write, and the plan of 4 ends up with 5, with no error in the log.
- With @Version on the root, the second write loses (ObjectOptimisticLockingFailureException), reloads, tries again, and the rule sees the new state.

## ideia.md

```md
# The aggregate guards the rule
- **Aggregate**: the group that changes together to protect an **invariant**. The subscription and its users: at most N.
- At the express checkout, "up to 10 items" is checked by looking at the whole cart, not each product.
- The **root** is the only door. Nobody outside holds a subscription's user or saves it directly.
- **One repository per root**, not per table: it loads and saves the whole aggregate.
- An aggregate is not a **JPA** entity (Jakarta Persistence API). JPA lets you navigate and save anything; DDD asks for limits.
```

```python name=ideia.md
# The aggregate guards the rule
- **Aggregate**: the group that changes together to protect an **invariant**. The subscription and its users: at most N.
- At the express checkout, "up to 10 items" is checked by looking at the whole cart, not each product.
- The **root** is the only door. Nobody outside holds a subscription's user or saves it directly.
- **One repository per root**, not per table: it loads and saves the whole aggregate.
- An aggregate is not an **ORM** (Object-Relational Mapping) class. SQLAlchemy lets you navigate and save anything; DDD asks for limits.
```

```go name=ideia.md
# The aggregate guards the rule
- **Aggregate**: the group that changes together to protect an **invariant**. The subscription and its users: at most N.
- At the express checkout, "up to 10 items" is checked by looking at the whole cart, not each product.
- The **root** is the only door. Nobody outside holds a subscription's user or saves it directly.
- **One repository per root**, not per table: it loads and saves the whole aggregate.
- An aggregate is not a struct that mirrors a table row. A generic repository lets you save any table; DDD asks for limits.
```

```php name=ideia.md
# The aggregate guards the rule
- **Aggregate**: the group that changes together to protect an **invariant**. The subscription and its users: at most N.
- At the express checkout, "up to 10 items" is checked by looking at the whole cart, not each product.
- The **root** is the only door. Nobody outside holds a subscription's user or saves it directly.
- **One repository per root**, not per table: it loads and saves the whole aggregate.
- An aggregate is not an **ORM** (Object-Relational Mapping) class. Doctrine lets you navigate and save anything; DDD asks for limits.
```

```panel
kind = "flow"
title = "Straight to the table, plan of 4"
caption = "Different rows: nothing conflicts in the database, no error in the log. This is **write skew**."
steps = [
  "Req A counts 3",
  "Req B counts 3",
  "A writes Davi",
  "B writes Eva",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## SubscriptionAggregate.java

```java
import java.util.*;

public class SubscriptionAggregate {
    record Email(String value) {} // the one from ch. 2

    static final class User { // entity
        final Email email;
        String name; // changes and stays the same
        User(Email e, String n) {
            email = e; name = n;
        }
    }

    static final class Subscription { // the root
        final String id;
        final int limit;
        private final List<User> users =
            new ArrayList<>();
        long version; // the repository controls it

        Subscription(String id, int limit) {
            this.id = id; this.limit = limit;
        }

        void addUser(Email e, String n) {
            if (users.size() >= limit)
                throw new IllegalStateException(
                    "limit of " + limit
                    + " users reached");
            users.add(new User(e, n));
        }

        Subscription copy() { // "read from the database"
            var c = new Subscription(id, limit);
            c.users.addAll(users);
            c.version = version;
            return c;
        }
    }

    static final class Repository {
        final Map<String, Subscription> database =
            new HashMap<>();

        Subscription find(String id) {
            return database.get(id).copy();
        }

        void save(Subscription s) {
            var current = database.get(s.id);
            if (current != null
                    && current.version != s.version)
                throw new IllegalStateException(
                    "conflict: read at version "
                    + s.version + ", database is at "
                    + current.version);
            s.version++;
            database.put(s.id, s.copy());
        }
    }

    static Email email(String n) {
        return new Email(n + "@shop.com");
    }

    public static void main(String[] args) {
        var repo = new Repository();
        var fresh = new Subscription("sub-1", 4);
        for (var n : List.of("ana", "bia", "caio"))
            fresh.addUser(email(n), n);
        repo.save(fresh);
        System.out.println("3 users, version "
            + fresh.version);

        var req1 = repo.find("sub-1");
        var req2 = repo.find("sub-1");
        req1.addUser(email("davi"), "Davi");
        req2.addUser(email("eva"), "Eva");
        repo.save(req1);
        System.out.println("req1 saved → version "
            + req1.version);
        try {
            repo.save(req2);
        } catch (IllegalStateException e) {
            System.out.println("req2 rejected → "
                + e.getMessage());
        }
        var retry = repo.find("sub-1");
        try {
            retry.addUser(
                email("eva"), "Eva");
        } catch (IllegalStateException e) {
            System.out.println("req2 reloads"
                + " (version " + retry.version + ") → "
                + e.getMessage());
        }
    }
}
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
25 = "The rule can only live here: only the root sees all the users."
51 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```kotlin name=subscription_aggregate.kt
@JvmInline
value class Email(val value: String) // the one from ch. 2

// entity: changes and stays the same
class User(val email: Email, var name: String)

// the root
class Subscription(val id: String, val limit: Int) {
    private val users = mutableListOf<User>()
    var version = 0L // the repository controls it

    fun addUser(email: Email, name: String) {
        check(users.size < limit) {
            "limit of $limit users reached"
        }
        users += User(email, name)
    }

    // "read from the database"
    fun copy() = Subscription(id, limit).also {
        it.users += users
        it.version = version
    }
}

class Repository {
    private val db = mutableMapOf<String, Subscription>()

    fun find(id: String) = db.getValue(id).copy()

    fun save(s: Subscription) {
        val stored = db[s.id]
        val same = stored == null || stored.version == s.version
        check(same) {
            "conflict: read at version ${s.version}," +
                " database is at ${stored?.version}"
        }
        s.version++
        db[s.id] = s.copy()
    }
}

fun email(n: String) = Email("$n@shop.com")

fun main() {
    val repo = Repository()
    val fresh = Subscription("sub-1", 4)
    listOf("ana", "bia", "caio").forEach {
        fresh.addUser(email(it), it)
    }
    repo.save(fresh)
    println("3 users, version ${fresh.version}")

    val req1 = repo.find("sub-1")
    val req2 = repo.find("sub-1")
    req1.addUser(email("davi"), "Davi")
    req2.addUser(email("eva"), "Eva")
    repo.save(req1)
    println("req1 saved → version ${req1.version}")
    try {
        repo.save(req2)
    } catch (e: IllegalStateException) {
        println("req2 rejected → ${e.message}")
    }
    val retry = repo.find("sub-1")
    try {
        retry.addUser(email("eva"), "Eva")
    } catch (e: IllegalStateException) {
        println("req2 reloads" +
            " (version ${retry.version}) → ${e.message}")
    }
}
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
13 = "The rule can only live here: only the root sees all the users."
33 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```python name=subscription_aggregate.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Email:  # the one from ch. 2
    value: str


class User:  # entity
    def __init__(self, email: Email, name: str) -> None:
        self.email = email
        self.name = name  # changes and stays the same


class Subscription:  # the root
    def __init__(self, sub_id: str, limit: int) -> None:
        self.id = sub_id
        self.limit = limit
        self._users: list[User] = []
        self.version = 0  # the repository controls it

    def add_user(
        self, email: Email, name: str
    ) -> None:
        if len(self._users) >= self.limit:
            raise ValueError(
                f"limit of {self.limit} users reached"
            )
        self._users.append(User(email, name))

    def copy(
        self,
    ) -> "Subscription":  # "read from the database"
        c = Subscription(self.id, self.limit)
        c._users.extend(self._users)
        c.version = self.version
        return c


class Repository:
    def __init__(self) -> None:
        self.database: dict[str, Subscription] = {}

    def find(self, sub_id: str) -> Subscription:
        return self.database[sub_id].copy()

    def save(self, s: Subscription) -> None:
        current = self.database.get(s.id)
        if current and current.version != s.version:
            raise RuntimeError(
                f"conflict: read at version {s.version}, "
                f"database is at {current.version}"
            )
        s.version += 1
        self.database[s.id] = s.copy()


def email_of(n: str) -> Email:
    return Email(f"{n}@shop.com")


repo = Repository()
fresh = Subscription("sub-1", 4)
for n in ["ana", "bia", "caio"]:
    fresh.add_user(email_of(n), n)
repo.save(fresh)
print(f"3 users, version {fresh.version}")

req1 = repo.find("sub-1")
req2 = repo.find("sub-1")
req1.add_user(email_of("davi"), "Davi")
req2.add_user(email_of("eva"), "Eva")
repo.save(req1)
print(f"req1 saved → version {req1.version}")
try:
    repo.save(req2)
except RuntimeError as e:
    print(f"req2 rejected → {e}")
retry = repo.find("sub-1")
try:
    retry.add_user(email_of("eva"), "Eva")
except ValueError as e:
    print(f"req2 reloads (version {retry.version}) → {e}")
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
25 = "The rule can only live here: only the root sees all the users."
49 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```go name=subscription_aggregate.go
package main

import (
	"fmt"
	"slices"
)

type User struct{ email, name string } // entity

type Subscription struct { // the root
	id      string
	limit   int
	users   []User
	version int // the repository controls it
}

func (s *Subscription) AddUser(email, name string) error {
	if len(s.users) >= s.limit {
		return fmt.Errorf("limit of %d users reached", s.limit)
	}
	s.users = append(s.users, User{email, name})
	return nil
}

func (s Subscription) copy() *Subscription { // "read from the database"
	s.users = slices.Clone(s.users)
	return &s
}

type Repository map[string]Subscription

func (r Repository) Find(id string) *Subscription {
	return r[id].copy()
}

func (r Repository) Save(s *Subscription) error {
	current, found := r[s.id]
	if found && current.version != s.version {
		return fmt.Errorf("conflict: read at version %d,"+
			" database is at %d", s.version, current.version)
	}
	s.version++
	r[s.id] = *s.copy()
	return nil
}

func email(n string) string { return n + "@shop.com" }

func main() {
	repo := Repository{}
	fresh := &Subscription{id: "sub-1", limit: 4}
	for _, n := range []string{"ana", "bia", "caio"} {
		fresh.AddUser(email(n), n)
	}
	repo.Save(fresh)
	fmt.Println("3 users, version", fresh.version)

	req1 := repo.Find("sub-1")
	req2 := repo.Find("sub-1")
	req1.AddUser(email("davi"), "Davi")
	req2.AddUser(email("eva"), "Eva")
	repo.Save(req1)
	fmt.Println("req1 saved → version", req1.version)
	if err := repo.Save(req2); err != nil {
		fmt.Println("req2 rejected →", err)
	}
	retry := repo.Find("sub-1")
	if err := retry.AddUser(email("eva"), "Eva"); err != nil {
		fmt.Printf("req2 reloads (version %d) → %v\n",
			retry.version, err)
	}
}
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
18 = "The rule lives here: the root sees all the users."
38 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```typescript name=subscription-aggregate.ts
type User = { email: string; name: string }; // entity

class Subscription { // the root
  readonly id: string;
  readonly limit: number;
  #users: User[] = [];
  version = 0; // the repository controls it

  constructor(id: string, limit: number) {
    this.id = id;
    this.limit = limit;
  }

  addUser(email: string, name: string) {
    if (this.#users.length >= this.limit)
      throw new Error(`limit of ${this.limit} users reached`);
    this.#users.push({ email, name });
  }

  copy(): Subscription { // "read from the database"
    const c = new Subscription(this.id, this.limit);
    c.#users = [...this.#users];
    c.version = this.version;
    return c;
  }
}

class Repository {
  #database = new Map<string, Subscription>();

  find(id: string): Subscription {
    return this.#database.get(id)!.copy();
  }

  save(s: Subscription) {
    const current = this.#database.get(s.id);
    if (current && current.version !== s.version)
      throw new Error(`conflict: read at version ${s.version}`
        + `, database is at ${current.version}`);
    s.version++;
    this.#database.set(s.id, s.copy());
  }
}

const email = (n: string) => `${n}@shop.com`;
const why = (e: unknown) => (e as Error).message;

const repo = new Repository();
const fresh = new Subscription("sub-1", 4);
for (const n of ["ana", "bia", "caio"])
  fresh.addUser(email(n), n);
repo.save(fresh);
console.log(`3 users, version ${fresh.version}`);

const req1 = repo.find("sub-1");
const req2 = repo.find("sub-1");
req1.addUser(email("davi"), "Davi");
req2.addUser(email("eva"), "Eva");
repo.save(req1);
console.log(`req1 saved → version ${req1.version}`);
try {
  repo.save(req2);
} catch (e) {
  console.log(`req2 rejected → ${why(e)}`);
}
const retry = repo.find("sub-1");
try {
  retry.addUser(email("eva"), "Eva");
} catch (e) {
  console.log("req2 reloads "
    + `(version ${retry.version}) → ${why(e)}`);
}
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
15 = "The rule can only live here: only the root sees all the users."
37 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```php name=subscription_aggregate.php
<?php

declare(strict_types=1);

final readonly class Email // the one from ch. 2
{
    public function __construct(public string $value) {}
}

final class User // entity
{
    public function __construct(
        public readonly Email $email,
        public string $name, // changes and stays the same
    ) {}
}

final class Subscription // the root
{
    /** @var list<User> */
    private array $users = [];
    public int $version = 0; // the repository controls it

    public function __construct(
        public readonly string $id,
        public readonly int $limit,
    ) {}

    public function addUser(Email $email, string $name): void
    {
        if (count($this->users) >= $this->limit) {
            throw new DomainException(
                "limit of {$this->limit} users reached",
            );
        }
        $this->users[] = new User($email, $name);
    }
}

final class Repository
{
    /** @var array<string, Subscription> */
    private array $database = [];

    public function find(string $id): Subscription
    {
        return clone $this->database[$id]; // "read from the database"
    }

    public function save(Subscription $s): void
    {
        $current = $this->database[$s->id] ?? null;
        if ($current !== null && $current->version !== $s->version) {
            throw new RuntimeException(
                "conflict: read at version {$s->version},"
                . " database is at {$current->version}",
            );
        }
        $s->version++;
        $this->database[$s->id] = clone $s;
    }
}

function email(string $name): Email
{
    return new Email("$name@shop.com");
}

$repo = new Repository();
$fresh = new Subscription('sub-1', 4);
foreach (['ana', 'bia', 'caio'] as $name) {
    $fresh->addUser(email($name), $name);
}
$repo->save($fresh);
echo "3 users, version {$fresh->version}", PHP_EOL;

$req1 = $repo->find('sub-1');
$req2 = $repo->find('sub-1');
$req1->addUser(email('davi'), 'Davi');
$req2->addUser(email('eva'), 'Eva');
$repo->save($req1);
echo "req1 saved → version {$req1->version}", PHP_EOL;
try {
    $repo->save($req2);
} catch (RuntimeException $e) {
    echo 'req2 rejected → ', $e->getMessage(), PHP_EOL;
}
$retry = $repo->find('sub-1');
try {
    $retry->addUser(email('eva'), 'Eva');
} catch (DomainException $e) {
    echo "req2 reloads (version {$retry->version}) → ",
        $e->getMessage(), PHP_EOL;
}
```

```output
3 users, version 1
req1 saved → version 2
req2 rejected → conflict: read at version 1, database is at 2
req2 reloads (version 2) → limit of 4 users reached
```

```notes
31 = "The rule can only live here: only the root sees all the users."
53 = "It is the `UPDATE ... WHERE id = ? AND version = ?`: 0 rows updated = conflict."
```

```panel
kind = "list"
track = "java"
title = "In Spring Boot"
items = [
  "`@Version` on the root.",
  "Children with `@OneToMany(cascade = ALL, orphanRemoval = true)`.",
  "No `SubscriptionUserRepository`.",
  "The conflict arrives as `ObjectOptimisticLockingFailureException`: reload and try again.",
  "Editing a field of an existing child does not bump the root's version: use `OPTIMISTIC_FORCE_INCREMENT`.",
]
```

```panel
kind = "list"
track = "kotlin"
title = "With Spring and Kotlin"
items = [
  "`@Version` on the root.",
  "Children with `@OneToMany(cascade = [CascadeType.ALL], orphanRemoval = true)`.",
  "No `SubscriptionUserRepository`.",
  "The conflict arrives as `ObjectOptimisticLockingFailureException`: reload and try again.",
  "Editing a field of an existing child does not bump the root's version: use `OPTIMISTIC_FORCE_INCREMENT`.",
]
```

```panel
kind = "list"
track = "python"
title = "With SQLAlchemy"
items = [
  "`version_id_col` on the root.",
  'Children with `relationship(cascade="all, delete-orphan")`.',
  "No `SubscriptionUserRepository`.",
  "The conflict arrives as `StaleDataError`: reload and try again.",
  "Changing only the children, even adding one, does not bump the root's version: change a column of the root too.",
]
```

# Boundaries: id, event and translator

- Another aggregate I reference by id (Long customerId), not by @ManyToOne: it makes clear that changing it is another transaction and does not drag in half the database through lazy loading.
- One transaction changes one aggregate; the rest reacts to a domain event (InvoiceClosed), each in its own transaction, with eventual consistency agreed with the business.
- The anti-corruption layer translates the outside model (gateway, legacy) into my language in one place; without it, I become a conformist without having chosen to.

## ideia.md

```md
# Boundaries: id, event and translator
- Another aggregate, **by id only**: `Long customerId`, not `@ManyToOne Customer`.
- **One transaction changes one aggregate.** The rest changes later, each in its own.
- What announces it is the **domain event**, in the past tense: `InvoiceClosed`.
- The delay between the two is **eventual consistency**, agreed with the business.
- **Conformist**: I adopt the outside model as it comes.
- **Anti-corruption layer**: a translator at the boundary puts the outside model in my language, in one place.
```

```notes
4 = "In Spring Data, `AbstractAggregateRoot.registerEvent` publishes on `save()`, in memory and inside the transaction. Only `@TransactionalEventListener` waits for the commit."
```

```kotlin name=ideia.md
# Boundaries: id, event and translator
- Another aggregate, **by id only**: `customerId: Long`, not `@ManyToOne val customer: Customer`.
- **One transaction changes one aggregate.** The rest changes later, each in its own.
- What announces it is the **domain event**, in the past tense: `InvoiceClosed`.
- The delay between the two is **eventual consistency**, agreed with the business.
- **Conformist**: I adopt the outside model as it comes.
- **Anti-corruption layer**: a translator at the boundary puts the outside model in my language, in one place.
```

```notes
4 = "In Spring Data, `AbstractAggregateRoot.registerEvent` publishes on `save()`, in memory and inside the transaction. Only `@TransactionalEventListener` waits for the commit."
```

```python name=ideia.md
# Boundaries: id, event and translator
- Another aggregate, **by id only**: `customer_id: int`, not a `relationship` to `Customer`.
- **One transaction changes one aggregate.** The rest changes later, each in its own.
- What announces it is the **domain event**, in the past tense: `InvoiceClosed`.
- The delay between the two is **eventual consistency**, agreed with the business.
- **Conformist**: I adopt the outside model as it comes.
- **Anti-corruption layer**: a translator at the boundary puts the outside model in my language, in one place.
```

```notes
4 = "SQLAlchemy events are persistence hooks, not domain events. One option: the root keeps a list and the application service publishes after the commit."
```

```go name=ideia.md
# Boundaries: id, event and translator
- Another aggregate, **by id only**: `CustomerID int64`, not a `*Customer` field.
- **One transaction changes one aggregate.** The rest changes later, each in its own.
- What announces it is the **domain event**, in the past tense: `InvoiceClosed`.
- The delay between the two is **eventual consistency**, agreed with the business.
- **Conformist**: I adopt the outside model as it comes.
- **Anti-corruption layer**: a translator at the boundary puts the outside model in my language, in one place.
```

```notes
4 = "In Go no framework publishes it for you: the root collects its events in a slice, and the application service writes them to an outbox, in the same transaction."
```

```php name=ideia.md
# Boundaries: id, event and translator
- Another aggregate, **by id only**: `int $customerId`, not a `#[ORM\ManyToOne]` to `Customer`.
- **One transaction changes one aggregate.** The rest changes later, each in its own.
- What announces it is the **domain event**, in the past tense: `InvoiceClosed`.
- The delay between the two is **eventual consistency**, agreed with the business.
- **Conformist**: I adopt the outside model as it comes.
- **Anti-corruption layer**: a translator at the boundary puts the outside model in my language, in one place.
```

```notes
4 = "Doctrine lifecycle events are persistence hooks, not domain events. One option: the root keeps a list and the application service publishes after the commit."
```

```panel
kind = "flow"
title = "Context map of collections"
steps = [
  "Subscriptions",
  "Invoicing",
  "Collections",
  "Payments",
]
```

## incidente-fechamento.log

{{quiz:c4-incident-1}}

## AntiCorruptionLayer.java

```java
import java.math.BigDecimal;
import java.util.List;

public class AntiCorruptionLayer {
    // gateway model: we don't control it
    record GatewayCharge(String charge_id,
        long amount_cents, String status,
        String decline_code) {}

    // our language, in the Payments context
    enum Status {
        APPROVED, DECLINED_NO_FUNDS, DECLINED_OTHER
    }
    record Payment(String externalId,
        BigDecimal amount, Status status) {}

    // the only place that knows the gateway
    static Payment translate(GatewayCharge c) {
        Status s = switch (c.status()) {
            case "succeeded", "captured" ->
                Status.APPROVED;
            case "declined" -> "insufficient_funds"
                    .equals(c.decline_code())
                ? Status.DECLINED_NO_FUNDS
                : Status.DECLINED_OTHER;
            default -> throw
                new IllegalArgumentException(
                "unknown status: " + c.status());
        };
        var amount = BigDecimal.valueOf(
            c.amount_cents(), 2);
        return new Payment(c.charge_id(), amount, s);
    }

    public static void main(String[] args) {
        var responses = List.of(
            new GatewayCharge("ch_1", 18000,
                "succeeded", null),
            new GatewayCharge("ch_2", 18000,
                "captured", null),
            new GatewayCharge("ch_3", 4990,
                "declined", "insufficient_funds"),
            new GatewayCharge("ch_4", 100,
                "chargeback_opened", null));
        for (var c : responses) {
            try {
                var p = translate(c);
                System.out.println(c.status()
                    + " → " + p.status()
                    + " R$ " + p.amount());
            } catch (IllegalArgumentException e) {
                System.out.println("blocked: "
                    + e.getMessage());
            }
        }
    }
}
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
20 = "Two versions of the gateway API, one concept of ours."
26 = "Anything new from outside is stopped here, it does not leak into the domain."
30 = "Cents become `BigDecimal` with 2 decimal places: `amount_cents` does not cross the boundary."
```

```kotlin name=anti_corruption_layer.kt
import java.math.BigDecimal

// the gateway's model: we don't control it
data class GatewayCharge(
    val chargeId: String,
    val amountCents: Long,
    val status: String,
    val declineCode: String? = null,
)

// our language, in the Payments context
enum class Status {
    APPROVED, DECLINED_NO_FUNDS, DECLINED_OTHER
}

data class Payment(
    val externalId: String,
    val amount: BigDecimal,
    val status: Status,
)

// the only place that knows the gateway
fun translate(c: GatewayCharge): Payment {
    val status = when (c.status) {
        "succeeded", "captured" -> Status.APPROVED
        "declined" ->
            if (c.declineCode == "insufficient_funds")
                Status.DECLINED_NO_FUNDS
            else Status.DECLINED_OTHER
        else -> throw IllegalArgumentException(
            "unknown status: ${c.status}")
    }
    val amount = BigDecimal.valueOf(c.amountCents, 2)
    return Payment(c.chargeId, amount, status)
}

fun main() {
    val responses = listOf(
        GatewayCharge("ch_1", 18000, "succeeded"),
        GatewayCharge("ch_2", 18000, "captured"),
        GatewayCharge("ch_3", 4990, "declined",
            "insufficient_funds"),
        GatewayCharge("ch_4", 100, "chargeback_opened"),
    )
    for (c in responses) {
        try {
            val p = translate(c)
            println("${c.status} → ${p.status}" +
                " R$ ${p.amount}")
        } catch (e: IllegalArgumentException) {
            println("blocked: ${e.message}")
        }
    }
}
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
25 = "Two versions of the gateway API, one concept of ours."
30 = "Anything new from outside is stopped here, it does not leak into the domain."
33 = "Cents become `BigDecimal` with 2 decimal places: `amountCents` does not cross the boundary."
```

```python name=anti_corruption_layer.py
from dataclasses import dataclass
from decimal import Decimal
from enum import Enum, auto


# gateway model: we don't control it
@dataclass(frozen=True)
class GatewayCharge:
    charge_id: str
    amount_cents: int
    status: str
    decline_code: str | None = None


# our language, in the Payments context
class Status(Enum):
    APPROVED = auto()
    DECLINED_NO_FUNDS = auto()
    DECLINED_OTHER = auto()


@dataclass(frozen=True)
class Payment:
    external_id: str
    amount: Decimal
    status: Status


# the only place that knows the gateway
def translate(c: GatewayCharge) -> Payment:
    match c.status:
        case "succeeded" | "captured":
            s = Status.APPROVED
        case "declined" if (
            c.decline_code == "insufficient_funds"
        ):
            s = Status.DECLINED_NO_FUNDS
        case "declined":
            s = Status.DECLINED_OTHER
        case _:
            raise ValueError(
                f"unknown status: {c.status}"
            )
    amount = Decimal(c.amount_cents).scaleb(-2)
    return Payment(c.charge_id, amount, s)


responses = [
    GatewayCharge("ch_1", 18000, "succeeded"),
    GatewayCharge("ch_2", 18000, "captured"),
    GatewayCharge(
        "ch_3", 4990, "declined", "insufficient_funds"
    ),
    GatewayCharge("ch_4", 100, "chargeback_opened"),
]
for c in responses:
    try:
        p = translate(c)
        print(f"{c.status} → {p.status.name} R$ {p.amount}")
    except ValueError as e:
        print(f"blocked: {e}")
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
32 = "Two versions of the gateway API, one concept of ours."
40 = "Anything new from outside is stopped here, it does not leak into the domain."
44 = "Cents become `Decimal` with 2 decimal places: `amount_cents` does not cross the boundary."
```


```go name=anti_corruption_layer.go
package main

import "fmt"

// gateway model: we don't control it
type gatewayCharge struct {
	chargeID    string
	amountCents int64
	status      string
	declineCode string
}

// our language, in the Payments context
type Status string

const (
	Approved        Status = "APPROVED"
	DeclinedNoFunds Status = "DECLINED_NO_FUNDS"
	DeclinedOther   Status = "DECLINED_OTHER"
)

type Payment struct {
	ExternalID string
	Cents      int64
	Status     Status
}

// the only place that knows the gateway
func translate(c gatewayCharge) (Payment, error) {
	var s Status
	switch c.status {
	case "succeeded", "captured":
		s = Approved
	case "declined":
		s = DeclinedOther
		if c.declineCode == "insufficient_funds" {
			s = DeclinedNoFunds
		}
	default:
		return Payment{}, fmt.Errorf("unknown status: %s", c.status)
	}
	return Payment{c.chargeID, c.amountCents, s}, nil
}

func main() {
	responses := []gatewayCharge{
		{"ch_1", 18000, "succeeded", ""},
		{"ch_2", 18000, "captured", ""},
		{"ch_3", 4990, "declined", "insufficient_funds"},
		{"ch_4", 100, "chargeback_opened", ""},
	}
	for _, c := range responses {
		p, err := translate(c)
		if err != nil {
			fmt.Println("blocked:", err)
			continue
		}
		fmt.Printf("%s → %s R$ %d.%02d\n",
			c.status, p.Status, p.Cents/100, p.Cents%100)
	}
}
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
32 = "Two versions of the gateway API, one concept of ours."
40 = "Anything new from outside is stopped here, it does not leak into the domain."
42 = "Cents stay in an `int64`, under our own name: `amountCents` does not cross the boundary."
```

```typescript name=anti-corruption-layer.ts
// gateway model: we don't control it
type GatewayCharge = { charge_id: string;
  amount_cents: number; status: string;
  decline_code?: string };

// our language, in the Payments context
type Status =
  "APPROVED" | "DECLINED_NO_FUNDS" | "DECLINED_OTHER";
type Payment =
  { externalId: string; cents: number; status: Status };

function statusOf(c: GatewayCharge): Status {
  switch (c.status) {
    case "succeeded":
    case "captured":
      return "APPROVED";
    case "declined":
      return c.decline_code === "insufficient_funds"
        ? "DECLINED_NO_FUNDS"
        : "DECLINED_OTHER";
    default:
      throw new Error(`unknown status: ${c.status}`);
  }
}

// the only place that knows the gateway
const translate = (c: GatewayCharge): Payment => ({
  externalId: c.charge_id,
  cents: c.amount_cents,
  status: statusOf(c),
});

const responses: GatewayCharge[] = [
  { charge_id: "ch_1", amount_cents: 18_000,
    status: "succeeded" },
  { charge_id: "ch_2", amount_cents: 18_000,
    status: "captured" },
  { charge_id: "ch_3", amount_cents: 4_990,
    status: "declined", decline_code: "insufficient_funds" },
  { charge_id: "ch_4", amount_cents: 100,
    status: "chargeback_opened" },
];

for (const c of responses) {
  try {
    const p = translate(c);
    console.log(`${c.status} → ${p.status}`
      + ` R$ ${(p.cents / 100).toFixed(2)}`);
  } catch (e) {
    console.log(`blocked: ${(e as Error).message}`);
  }
}
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
15 = "Two versions of the gateway API, one concept of ours."
22 = "Anything new from outside is stopped here, it does not leak into the domain."
29 = "The gateway's name stops here: `amount_cents` does not cross the boundary."
```

```php name=anti_corruption_layer.php
<?php

declare(strict_types=1);

// gateway model: we don't control it
final readonly class GatewayCharge
{
    public function __construct(
        public string $charge_id,
        public int $amount_cents,
        public string $status,
        public ?string $decline_code = null,
    ) {}
}

// our language, in the Payments context
enum Status
{
    case APPROVED;
    case DECLINED_NO_FUNDS;
    case DECLINED_OTHER;
}

final readonly class Payment
{
    public function __construct(
        public string $externalId,
        public string $amount,
        public Status $status,
    ) {}
}

// the only place that knows the gateway
function translate(GatewayCharge $c): Payment
{
    $status = match ($c->status) {
        'succeeded', 'captured' => Status::APPROVED,
        'declined' => $c->decline_code === 'insufficient_funds'
            ? Status::DECLINED_NO_FUNDS
            : Status::DECLINED_OTHER,
        default => throw new UnexpectedValueException(
            "unknown status: {$c->status}",
        ),
    };
    $amount = bcdiv((string) $c->amount_cents, '100', 2);
    return new Payment($c->charge_id, $amount, $status);
}

$responses = [
    new GatewayCharge('ch_1', 18000, 'succeeded'),
    new GatewayCharge('ch_2', 18000, 'captured'),
    new GatewayCharge(
        'ch_3', 4990, 'declined', 'insufficient_funds'),
    new GatewayCharge('ch_4', 100, 'chargeback_opened'),
];
foreach ($responses as $c) {
    try {
        $p = translate($c);
        echo "{$c->status} → {$p->status->name}",
            ' R$ ', $p->amount, PHP_EOL;
    } catch (UnexpectedValueException $e) {
        echo 'blocked: ', $e->getMessage(), PHP_EOL;
    }
}
```

```output
succeeded → APPROVED R$ 180.00
captured → APPROVED R$ 180.00
declined → DECLINED_NO_FUNDS R$ 49.90
blocked: unknown status: chargeback_opened
```

```notes
37 = "Two versions of the gateway API, one concept of ours."
41 = "Anything new from outside is stopped here, it does not leak into the domain."
45 = "Cents become a decimal string with 2 places: `amount_cents` does not cross the boundary."
```

# The rule that belongs to nobody: domain service

- A domain service holds a business rule that needs several objects and fits in no single aggregate root; it has no state.
- The application service only loads, calls, saves and opens the transaction; the decision stays in the domain.
- A service does not make a rule immediate: concurrent requests still need one aggregate or a lock.

## idea.md

```md
# A referee for two teams
The rule "who may transfer to whom" belongs to neither wallet, so a referee holds it.
- **Domain service**: stateless, named in the business language (`TransferPolicy`).
- **Application service**: `@Transactional`, repositories, events. No business `if`.
- Credit limit across accounts: the service receives the totals and **decides**; a `CreditLine` aggregate still guards simultaneous spends.
- First try the root or a value object: a service for everything leaves entities empty.
```

```python name=idea.md
# A referee for two teams
The rule "who may transfer to whom" belongs to neither wallet, so a referee holds it.
- **Domain service**: stateless, named in the business language (`TransferPolicy`).
- **Application service**: `with session.begin():`, repositories, events. No business `if`.
- Credit limit across accounts: the service receives the totals and **decides**; a `CreditLine` aggregate still guards simultaneous spends.
- First try the root or a value object: a service for everything leaves entities empty.
```

```go name=ideia.md
# A referee for two teams
The rule "who may transfer to whom" belongs to neither wallet, so a referee holds it.
- **Domain service**: stateless, named in the business language (`TransferPolicy`).
- **Application service**: `db.BeginTx`, repositories, events. No business `if`.
- Credit limit across accounts: the service receives the totals and **decides**; a `CreditLine` aggregate still guards simultaneous spends.
- First try the root or a value object: a service for everything leaves entities empty.
```

```php name=idea.md
# A referee for two teams
The rule "who may transfer to whom" belongs to neither wallet, so a referee holds it.
- **Domain service**: stateless, named in the business language (`TransferPolicy`).
- **Application service**: `$em->wrapInTransaction()`, repositories, events. No business `if`.
- Credit limit across accounts: the service receives the totals and **decides**; a `CreditLine` aggregate still guards simultaneous spends.
- First try the root or a value object: a service for everything leaves entities empty.
```

```panel
kind = "table"
title = "Which service?"
header = ["", "Domain", "Application"]
rows = [
  ["Decides business rules", "yes", "no"],
  ["Opens the transaction", "no", "yes"],
  ["Keeps state", "no", "no"],
]
```

## TransferRule.java

```java
public class TransferRule {
    record Wallet(String owner, int balance) {}

    // domain service: a business rule, no state
    static class TransferPolicy {
        String check(Wallet from, Wallet to, int cents) {
            if (from.owner().equals(to.owner()))
                return "same owner";
            if (from.balance() < cents)
                return "not enough balance";
            return "allowed";
        }
    }

    public static void main(String[] args) {
        var policy = new TransferPolicy();
        var ana = new Wallet("ana", 5000);
        var bia = new Wallet("bia", 100);
        System.out.println(
            policy.check(ana, bia, 3000));
        System.out.println(
            policy.check(bia, ana, 3000));
    }
}
```

```output
allowed
not enough balance
```

```notes
6 = "No field: the same instance can serve every request."
```

```kotlin name=transfer_rule.kt
data class Wallet(val owner: String, val balance: Int)

// domain service: a rule, with no state
class TransferPolicy {
    fun check(from: Wallet, to: Wallet, cents: Int) = when {
        from.owner == to.owner -> "same owner"
        from.balance < cents -> "not enough balance"
        else -> "allowed"
    }
}

fun main() {
    val policy = TransferPolicy()
    val ana = Wallet("ana", 5000)
    val bia = Wallet("bia", 100)
    println(policy.check(ana, bia, 3000))
    println(policy.check(bia, ana, 3000))
}
```

```output
allowed
not enough balance
```

```notes
4 = "No property: the same instance can serve every request."
```

```python name=transfer_rule.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Wallet:
    owner: str
    balance: int


# domain service: a business rule, no state
class TransferPolicy:
    def check(
        self, source: Wallet, target: Wallet, cents: int
    ) -> str:
        if source.owner == target.owner:
            return "same owner"
        if source.balance < cents:
            return "not enough balance"
        return "allowed"


policy = TransferPolicy()
ana = Wallet("ana", 5000)
bia = Wallet("bia", 100)
print(policy.check(ana, bia, 3000))
print(policy.check(bia, ana, 3000))
```

```output
allowed
not enough balance
```

```notes
11 = "No attribute: the same instance can serve every request."
```


```go name=transfer_rule.go
package main

import "fmt"

type Wallet struct {
	owner   string
	balance int
}

// domain service: a business rule, no state
type TransferPolicy struct{}

func (TransferPolicy) Check(from, to Wallet, cents int) string {
	if from.owner == to.owner {
		return "same owner"
	}
	if from.balance < cents {
		return "not enough balance"
	}
	return "allowed"
}

func main() {
	var policy TransferPolicy
	ana := Wallet{"ana", 5000}
	bia := Wallet{"bia", 100}
	fmt.Println(policy.Check(ana, bia, 3000))
	fmt.Println(policy.Check(bia, ana, 3000))
}
```

```output
allowed
not enough balance
```

```notes
11 = "No field: the same value can serve every request."
```

```typescript name=transfer-rule.ts
type Wallet = { owner: string; balance: number };
type Verdict =
  "allowed" | "same owner" | "not enough balance";

// domain service: a business rule, no state
function transferPolicy(from: Wallet, to: Wallet,
    cents: number): Verdict {
  if (from.owner === to.owner) return "same owner";
  if (from.balance < cents) return "not enough balance";
  return "allowed";
}

const ana: Wallet = { owner: "ana", balance: 5000 };
const bia: Wallet = { owner: "bia", balance: 100 };
console.log(transferPolicy(ana, bia, 3000));
console.log(transferPolicy(bia, ana, 3000));
```

```output
allowed
not enough balance
```

```notes
6 = "No state: a plain function, the same one serves every request."
```

```php name=transfer_rule.php
<?php

declare(strict_types=1);

final readonly class Wallet
{
    public function __construct(
        public string $owner,
        public int $balance,
    ) {}
}

// domain service: a business rule, no state
final class TransferPolicy
{
    public function check(Wallet $from, Wallet $to, int $cents): string
    {
        if ($from->owner === $to->owner) {
            return 'same owner';
        }
        if ($from->balance < $cents) {
            return 'not enough balance';
        }
        return 'allowed';
    }
}

$policy = new TransferPolicy();
$ana = new Wallet('ana', 5000);
$bia = new Wallet('bia', 100);
echo $policy->check($ana, $bia, 3000), PHP_EOL;
echo $policy->check($bia, $ana, 3000), PHP_EOL;
```

```output
allowed
not enough balance
```

```notes
14 = "No property: the same instance can serve every request."
```

## trap-service.java

{{quiz:c5-trap-1}}

# One repository per aggregate

- A repository exists for each aggregate root, never for each table; it loads and saves the whole aggregate.
- In JPA, cascade and orphanRemoval stay inside the aggregate; across aggregates there is only an id.
- Lazy loading after the session closes fails (`open-in-view` hides it in web requests): fetch what the root needs when you load it.

## idea.md

```md
# The whole folder, not loose sheets
The archive hands you the complete folder and takes it back complete.
- `OrderRepository` yes; `OrderItemRepository` no: an item saved alone skips the root's rules.
- Inside: `cascade = ALL` and `orphanRemoval = true`, so removing from the list deletes the row.
- Across: never cascade to another root; deleting it would take someone else's data.
- `LazyInitializationException`: the session closed. Use a `join fetch` or an entity graph.
- Reports need no repository per table: query a read model.
```

```python name=idea.md
# The whole folder, not loose sheets
The archive hands you the complete folder and takes it back complete.
- `OrderRepository` yes; `OrderItemRepository` no: an item saved alone skips the root's rules.
- Inside: `relationship(cascade="all, delete-orphan")`, so removing from the list deletes the row.
- Across: never cascade to another root; deleting it would take someone else's data.
- `DetachedInstanceError`: the session closed. Load it in the query with `selectinload` or `joinedload`.
- Reports need no repository per table: query a read model.
```

```go name=ideia.md
# The whole folder, not loose sheets
The archive hands you the complete folder and takes it back complete.
- `OrderRepository` yes; `OrderItemRepository` no: an item saved alone skips the root's rules.
- Inside: `Save` writes the root and its children in one transaction, and deletes the rows of the children that left the slice.
- Across: the repository of one root never deletes another root; that would take someone else's data.
- Nothing loads lazily by itself: the root's repository fetches what it needs, with a `JOIN` or one more query.
- Reports need no repository per table: query a read model.
```

```php name=idea.md
# The whole folder, not loose sheets
The archive hands you the complete folder and takes it back complete.
- `OrderRepository` yes; `OrderItemRepository` no: an item saved alone skips the root's rules.
- Inside: `cascade: ['persist', 'remove']` and `orphanRemoval: true`, so removing from the list deletes the row.
- Across: never cascade to another root; deleting it would take someone else's data.
- A lazy collection queries on first access: in a list of roots, that is N+1. Use a fetch join.
- Reports need no repository per table: query a read model.
```

```panel
kind = "table"
title = "Cascade by boundary"
header = ["Relation", "Mapping"]
rows = [
  ["root to its children", "cascade ALL, orphanRemoval"],
  ["to another root", "an id, no cascade"],
]
```

## WholeAggregate.java

```java
import java.util.*;

public class WholeAggregate {
    static class Playlist {
        final String id;
        final List<String> tracks;

        Playlist(String id, List<String> tracks) {
            this.id = id;
            this.tracks = new ArrayList<>(tracks);
        }
    }

    // one repository for the root; none for tracks
    static class Playlists {
        Map<String, List<String>> rows =
            new HashMap<>();

        void save(Playlist p) {
            rows.put(p.id, List.copyOf(p.tracks));
        }

        Playlist byId(String id) {
            return new Playlist(id, rows.get(id));
        }
    }

    public static void main(String[] args) {
        var repo = new Playlists();
        repo.save(new Playlist("p1",
            List.of("intro", "solo", "outro")));
        var loaded = repo.byId("p1");
        loaded.tracks.remove("solo");
        System.out.println("before save: "
            + repo.byId("p1").tracks);
        repo.save(loaded);
        System.out.println("after save:  "
            + repo.byId("p1").tracks);
    }
}
```

```output
before save: [intro, solo, outro]
after save:  [intro, outro]
```

```notes
14 = "The repository speaks in lists, never in single tracks."
```

```kotlin name=whole_aggregate.kt
class Playlist(val id: String, tracks: List<String>) {
    val tracks = tracks.toMutableList()
}

// a repository for the root; none for the tracks
class Playlists {
    private val rows =
        mutableMapOf<String, List<String>>()

    fun save(p: Playlist) {
        rows[p.id] = p.tracks.toList()
    }

    fun byId(id: String) = Playlist(id, rows.getValue(id))
}

fun main() {
    val repo = Playlists()
    repo.save(Playlist("p1",
        listOf("intro", "solo", "outro")))
    val loaded = repo.byId("p1")
    loaded.tracks.remove("solo")
    println("before save: ${repo.byId("p1").tracks}")
    repo.save(loaded)
    println("after save:  ${repo.byId("p1").tracks}")
}
```

```output
before save: [intro, solo, outro]
after save:  [intro, outro]
```

```notes
6 = "The repository speaks in lists, never in single tracks."
```

```python name=whole_aggregate.py
class Playlist:
    def __init__(
        self, playlist_id: str, tracks: list[str]
    ) -> None:
        self.id = playlist_id
        self.tracks = list(tracks)


# one repository for the root; none for tracks
class Playlists:
    def __init__(self) -> None:
        self.rows: dict[str, tuple[str, ...]] = {}

    def save(self, p: Playlist) -> None:
        self.rows[p.id] = tuple(p.tracks)

    def by_id(self, playlist_id: str) -> Playlist:
        return Playlist(
            playlist_id, list(self.rows[playlist_id])
        )


repo = Playlists()
repo.save(Playlist("p1", ["intro", "solo", "outro"]))
loaded = repo.by_id("p1")
loaded.tracks.remove("solo")
print(f"before save: {repo.by_id('p1').tracks}")
repo.save(loaded)
print(f"after save:  {repo.by_id('p1').tracks}")
```

```output
before save: ['intro', 'solo', 'outro']
after save:  ['intro', 'outro']
```

```notes
10 = "The repository takes and returns whole playlists, never single tracks."
```


```go name=whole_aggregate.go
package main

import (
	"fmt"
	"slices"
)

type Playlist struct {
	id     string
	tracks []string
}

// one repository for the root; none for tracks
type Playlists map[string][]string

func (r Playlists) Save(p Playlist) {
	r[p.id] = slices.Clone(p.tracks)
}

func (r Playlists) ByID(id string) Playlist {
	return Playlist{id, slices.Clone(r[id])}
}

func main() {
	repo := Playlists{}
	repo.Save(Playlist{"p1", []string{"intro", "solo", "outro"}})
	loaded := repo.ByID("p1")
	loaded.tracks = slices.DeleteFunc(loaded.tracks,
		func(t string) bool { return t == "solo" })
	fmt.Println("before save:", repo.ByID("p1").tracks)
	repo.Save(loaded)
	fmt.Println("after save: ", repo.ByID("p1").tracks)
}
```

```output
before save: [intro solo outro]
after save:  [intro outro]
```

```notes
14 = "The repository speaks in whole playlists, never in single tracks."
```

```typescript name=whole-aggregate.ts
class Playlist {
  readonly id: string;
  readonly tracks: string[];

  constructor(id: string, tracks: readonly string[]) {
    this.id = id;
    this.tracks = [...tracks];
  }
}

// one repository for the root; none for tracks
class Playlists {
  #rows = new Map<string, readonly string[]>();

  save(p: Playlist) {
    this.#rows.set(p.id, [...p.tracks]);
  }

  byId(id: string): Playlist {
    return new Playlist(id, this.#rows.get(id)!);
  }
}

const repo = new Playlists();
repo.save(new Playlist("p1", ["intro", "solo", "outro"]));
const loaded = repo.byId("p1");
loaded.tracks.splice(loaded.tracks.indexOf("solo"), 1);
const list = () => `[${repo.byId("p1").tracks.join(", ")}]`;
console.log(`before save: ${list()}`);
repo.save(loaded);
console.log(`after save:  ${list()}`);
```

```output
before save: [intro, solo, outro]
after save:  [intro, outro]
```

```notes
15 = "The repository speaks in lists, never in single tracks."
```

```php name=whole_aggregate.php
<?php

declare(strict_types=1);

final class Playlist
{
    /** @param list<string> $tracks */
    public function __construct(
        public readonly string $id,
        public array $tracks,
    ) {}
}

// one repository for the root; none for tracks
final class Playlists
{
    /** @var array<string, list<string>> */
    private array $rows = [];

    public function save(Playlist $p): void
    {
        $this->rows[$p->id] = $p->tracks;
    }

    public function byId(string $id): Playlist
    {
        return new Playlist($id, $this->rows[$id]);
    }
}

/** @param list<string> $tracks */
function show(array $tracks): string
{
    return '[' . implode(', ', $tracks) . ']';
}

$repo = new Playlists();
$repo->save(new Playlist('p1', ['intro', 'solo', 'outro']));
$loaded = $repo->byId('p1');
$loaded->tracks = array_values(
    array_diff($loaded->tracks, ['solo']),
);
echo 'before save: ', show($repo->byId('p1')->tracks), PHP_EOL;
$repo->save($loaded);
echo 'after save:  ', show($repo->byId('p1')->tracks), PHP_EOL;
```

```output
before save: [intro, solo, outro]
after save:  [intro, outro]
```

```notes
15 = "The repository speaks in lists, never in single tracks."
```

## incident-cascade.log

{{quiz:c6-incident-1}}

# Born valid: factories

- A factory creates a whole aggregate in one step, so its invariants hold from birth.
- A method on a root fits when that root owns the context; a separate factory fits when creation needs other objects or choices.
- Creation checks today's rules and raises events; reconstitution only rebuilds what storage holds.

## idea.md

```md
# A birth certificate is issued once
Showing the certificate again later is not a new birth.
- `new Order()` plus five setters leaves a half-built order anyone can save.
- **Factory method on the root**: `auction.placeBid(...)` creates a bid with the auction's rules.
- **Separate factory**: many collaborators, or several kinds to choose.
- **Reconstitution** (from the database) must not fire "created" events or apply today's limits to old records.
```

```kotlin name=idea.md
# A birth certificate is issued once
Showing the certificate again later is not a new birth.
- `Order()` plus five `var`s filled in later leaves a half-built order anyone can save.
- **Factory method on the root**: `auction.placeBid(...)` creates a bid with the auction's rules.
- **Separate factory**: many collaborators, or several kinds to choose.
- **Reconstitution** (from the database) must not fire "created" events or apply today's limits to old records.
```

```python name=idea.md
# A birth certificate is issued once
Showing the certificate again later is not a new birth.
- `Order()` plus five assignments leaves a half-built order anyone can save.
- **Factory method on the root**: `auction.place_bid(...)` creates a bid with the auction's rules.
- **Separate factory**: many collaborators, or several kinds to choose.
- **Reconstitution** (from the database) must not fire "created" events or apply today's limits to old records.
```

```php name=idea.md
# A birth certificate is issued once
Showing the certificate again later is not a new birth.
- `new Order()` plus five setters leaves a half-built order anyone can save.
- **Factory method on the root**: `$auction->placeBid(...)` creates a bid with the auction's rules.
- **Separate factory**: many collaborators, or several kinds to choose.
- **Reconstitution** (from the database) must not fire "created" events or apply today's limits to old records.
```

```panel
kind = "table"
title = "Create or restore"
header = ["", "Create", "Restore"]
rows = [
  ["Checks today's rules", "yes", "no"],
  ["Raises an event", "yes", "no"],
]
```

## BirthAndLoad.java

```java
import java.util.*;

public class BirthAndLoad {
    static class Loan {
        final String book;
        final int days;
        final List<String> events = new ArrayList<>();

        private Loan(String book, int days) {
            this.book = book;
            this.days = days;
        }

        // creation: checks the rules of today
        static Loan open(String book, int days) {
            if (days > 14)
                throw new IllegalArgumentException(
                    "at most 14 days");
            var loan = new Loan(book, days);
            loan.events.add("LoanOpened");
            return loan;
        }

        // reconstitution: it already happened
        static Loan restore(String book, int days) {
            return new Loan(book, days);
        }
    }

    public static void main(String[] args) {
        var out = System.out;
        out.println("new: "
            + Loan.open("Dune", 7).events);
        out.println("loaded: "
            + Loan.restore("Dune", 30).events);
        try {
            Loan.open("Dune", 30);
        } catch (IllegalArgumentException e) {
            out.println("refused: " + e.getMessage());
        }
    }
}
```

```output
new: [LoanOpened]
loaded: []
refused: at most 14 days
```

```notes
15 = "The only way to make a new loan: it checks and records the event."
25 = "No check, no event: the loan already exists."
```

```kotlin name=birth_and_load.kt
class Loan private constructor(
    val book: String,
    val days: Int,
) {
    val events = mutableListOf<String>()

    companion object {
        // creation: validates today's rules
        fun open(book: String, days: Int): Loan {
            require(days <= 14) { "at most 14 days" }
            val loan = Loan(book, days)
            loan.events += "LoanOpened"
            return loan
        }

        // reconstitution: this already happened
        fun restore(book: String, days: Int) =
            Loan(book, days)
    }
}

fun main() {
    println("new: " +
        Loan.open("Dune", 7).events)
    println("loaded: " +
        Loan.restore("Dune", 30).events)
    try {
        Loan.open("Dune", 30)
    } catch (e: IllegalArgumentException) {
        println("refused: ${e.message}")
    }
}
```

```output
new: [LoanOpened]
loaded: []
refused: at most 14 days
```

```notes
9 = "The only way to make a new loan: it checks and records the event."
17 = "No check, no event: the loan already exists."
```

```python name=birth_and_load.py
class Loan:
    def __init__(self, book: str, days: int) -> None:
        self.book = book
        self.days = days
        self.events: list[str] = []

    # creation: checks the rules of today
    @classmethod
    def open(cls, book: str, days: int) -> "Loan":
        if days > 14:
            raise ValueError("at most 14 days")
        loan = cls(book, days)
        loan.events.append("LoanOpened")
        return loan

    # reconstitution: it already happened
    @classmethod
    def restore(
        cls, book: str, days: int
    ) -> "Loan":
        return cls(book, days)


print(f"new: {Loan.open('Dune', 7).events}")
print(
    f"loaded: {Loan.restore('Dune', 30).events}"
)
try:
    Loan.open("Dune", 30)
except ValueError as e:
    print(f"refused: {e}")
```

```output
new: ['LoanOpened']
loaded: []
refused: at most 14 days
```

```notes
9 = "Code that creates a loan calls this: it checks and records the event."
18 = "No check, no event: the loan already exists."
```


```go name=birth_and_load.go
package main

import (
	"errors"
	"fmt"
)

type Loan struct {
	book   string
	days   int
	events []string
}

// creation: checks the rules of today
func OpenLoan(book string, days int) (*Loan, error) {
	if days > 14 {
		return nil, errors.New("at most 14 days")
	}
	loan := &Loan{book: book, days: days}
	loan.events = append(loan.events, "LoanOpened")
	return loan, nil
}

// reconstitution: it already happened
func RestoreLoan(book string, days int) *Loan {
	return &Loan{book: book, days: days}
}

func main() {
	fresh, _ := OpenLoan("Dune", 7)
	fmt.Println("new:", fresh.events)
	fmt.Println("loaded:", RestoreLoan("Dune", 30).events)
	if _, err := OpenLoan("Dune", 30); err != nil {
		fmt.Println("refused:", err)
	}
}
```

```output
new: [LoanOpened]
loaded: []
refused: at most 14 days
```

```notes
15 = "The path for a new loan: it checks and records the event."
26 = "No check, no event: the loan already exists."
```

```typescript name=birth-and-load.ts
class Loan {
  readonly book: string;
  readonly days: number;
  readonly events: string[] = [];

  private constructor(book: string, days: number) {
    this.book = book;
    this.days = days;
  }

  // creation: checks the rules of today
  static open(book: string, days: number): Loan {
    if (days > 14) throw new RangeError("at most 14 days");
    const loan = new Loan(book, days);
    loan.events.push("LoanOpened");
    return loan;
  }

  // reconstitution: it already happened
  static restore(book: string, days: number): Loan {
    return new Loan(book, days);
  }
}

const list = (l: Loan) => `[${l.events.join(", ")}]`;
console.log(`new: ${list(Loan.open("Dune", 7))}`);
console.log(`loaded: ${list(Loan.restore("Dune", 30))}`);
try {
  Loan.open("Dune", 30);
} catch (e) {
  console.log(`refused: ${(e as Error).message}`);
}
```

```output
new: [LoanOpened]
loaded: []
refused: at most 14 days
```

```notes
12 = "The only way to make a new loan: it checks and records the event."
20 = "No check, no event: the loan already exists."
```

```php name=birth_and_load.php
<?php

declare(strict_types=1);

final class Loan
{
    /** @var list<string> */
    public array $events = [];

    private function __construct(
        public readonly string $book,
        public readonly int $days,
    ) {}

    // creation: checks the rules of today
    public static function open(string $book, int $days): self
    {
        if ($days > 14) {
            throw new InvalidArgumentException('at most 14 days');
        }
        $loan = new self($book, $days);
        $loan->events[] = 'LoanOpened';
        return $loan;
    }

    // reconstitution: it already happened
    public static function restore(string $book, int $days): self
    {
        return new self($book, $days);
    }
}

function show(Loan $loan): string
{
    return '[' . implode(', ', $loan->events) . ']';
}

echo 'new: ', show(Loan::open('Dune', 7)), PHP_EOL;
echo 'loaded: ', show(Loan::restore('Dune', 30)), PHP_EOL;
try {
    Loan::open('Dune', 30);
} catch (InvalidArgumentException $e) {
    echo 'refused: ', $e->getMessage(), PHP_EOL;
}
```

```output
new: [LoanOpened]
loaded: []
refused: at most 14 days
```

```notes
16 = "The only way to make a new loan: it checks and records the event."
27 = "No check, no event: the loan already exists."
```

## trap-factory.java

{{quiz:c7-trap-1}}

# Going deeper: what the interviewer digs into

- A rule that crosses aggregates does not fit in one root: unique email becomes a UNIQUE in the database translated into a domain error, or a reservation aggregate with the email as id.
- Before deciding, I ask the business how immediate the rule is: a limit that can never be exceeded becomes its own aggregate (and a point of contention); a short, acceptable overflow becomes detection by event.
- An aggregate that is too big shows up as a high rate of ObjectOptimisticLockingFailureException between unrelated requests: I break it into small ones and measure before and after.
- A domain event is internal; an integration event is a contract. Publishing outward through AbstractAggregateRoot alone is a dual write: I use an outbox or Spring Modulith's registry (already seen in Guaranteed delivery).
- Contexts are discovered with those who know the business (Event Storming), not from the database schema; to another team I offer an API or published events, never my tables.

## incidente-empresa.log

{{quiz:c5-incident-1}}

## regras-entre-agregados.md

```md
# A rule that no root sees
- **Unique email**: each user is an aggregate. Querying before inserting is the write skew from ch. 3.
- Pragmatic way out: `UNIQUE` in the database, with the violation translated into "email already registered".
- In the model: a **reservation aggregate**, with the email as id, written in the same transaction as the user.
- **Credit summed over 200 accounts**: I ask the business whose rule it is, and how fast.
```

```panel
kind = "table"
title = "Credit limit"
header = ["The rule is", "Model"]
rows = [
  ["immediate", "`CreditLine` aggregate reserves before each spend; becomes a point of contention"],
  ["accepts a short overflow", "free accounts; a process reads the events, detects and blocks"],
]
```

```panel
kind = "text"
title = "Finding the contexts in a monolith"
lines = [
  "The code and the tables show how the system was written, not where the business splits.",
  "**Event Storming**: the business experts stick the events on a wall, in order. The boundary shows up where the same word changes meaning.",
]
```

## EmailReservation.java

```java
import java.util.*;

public class EmailReservation {
    public static void main(String[] args) {
        String email = "ana@shop.com";

        // query first: table without UNIQUE
        List<String> users = new ArrayList<>();
        boolean freeA = !users.contains(email);
        boolean freeB = !users.contains(email);
        if (freeA) users.add(email); // req A
        if (freeB) users.add(email); // req B
        System.out.println("query first: "
            + users);

        // unique key: the email is the identity
        Map<String, String> reservations =
            new HashMap<>();
        for (var req : List.of("req A", "req B")) {
            var owner = reservations.putIfAbsent(email, req);
            System.out.println(req + " → "
                + (owner == null ? "reserved"
                : "already registered by " + owner));
        }
    }
}
```

```output
query first: [ana@shop.com, ana@shop.com]
req A → reserved
req B → already registered by req A
```

```notes
20 = "That is the job of UNIQUE: the collision happens at write time, not at query time."
```

```kotlin name=email_reservation.kt
fun main() {
    val email = "ana@shop.com"

    // query first: a table with no UNIQUE
    val users = mutableListOf<String>()
    val freeA = email !in users
    val freeB = email !in users
    if (freeA) users += email // req A
    if (freeB) users += email // req B
    println("query first: $users")

    // unique key: the email is the identity
    val bookings = mutableMapOf<String, String>()
    for (req in listOf("req A", "req B")) {
        val owner = bookings.putIfAbsent(email, req)
        val end = owner?.let { "already registered by $it" }
            ?: "reserved"
        println("$req → $end")
    }
}
```

```output
query first: [ana@shop.com, ana@shop.com]
req A → reserved
req B → already registered by req A
```

```notes
15 = "That is the job of UNIQUE: the collision happens at write time, not at query time."
```

```python name=email_reservation.py
email = "ana@shop.com"

# query first: table without UNIQUE
users: list[str] = []
free_a = email not in users
free_b = email not in users
if free_a:
    users.append(email)  # req A
if free_b:
    users.append(email)  # req B
print(f"query first: {users}")

# unique key: the email is the identity
reservations: dict[str, str] = {}
for req in ["req A", "req B"]:
    owner = reservations.setdefault(email, req)
    print(
        f"{req} → "
        + (
            "reserved"
            if owner == req
            else f"already registered by {owner}"
        )
    )
```

```output
query first: ['ana@shop.com', 'ana@shop.com']
req A → reserved
req B → already registered by req A
```

```notes
16 = "That is the job of UNIQUE: the collision happens at write time, not at query time."
```


```go name=email_reservation.go
package main

import (
	"fmt"
	"slices"
)

func main() {
	email := "ana@shop.com"

	// query first: table without UNIQUE
	var users []string
	freeA := !slices.Contains(users, email)
	freeB := !slices.Contains(users, email)
	if freeA {
		users = append(users, email) // req A
	}
	if freeB {
		users = append(users, email) // req B
	}
	fmt.Println("query first:", users)

	// unique key: the email is the identity
	reservations := map[string]string{}
	for _, req := range []string{"req A", "req B"} {
		if owner, taken := reservations[email]; taken {
			fmt.Println(req, "→ already registered by", owner)
			continue
		}
		reservations[email] = req
		fmt.Println(req, "→ reserved")
	}
}
```

```output
query first: [ana@shop.com ana@shop.com]
req A → reserved
req B → already registered by req A
```

```notes
30 = "It plays the part of UNIQUE: the collision shows up on write. A Go map shared by goroutines also needs a `sync.Mutex` around check and write."
```

```typescript name=email-reservation.ts
import { setImmediate as nextTurn } from "node:timers/promises";

const email = "ana@shop.com";

// query first: table without UNIQUE
const users: string[] = [];
async function register(address: string) {
  const free = !users.includes(address);
  await nextTurn(); // the other request runs here
  if (free) users.push(address);
}
await Promise.all([register(email), register(email)]);
console.log(`query first: [${users.join(", ")}]`);

// unique key: the email is the identity
const reservations = new Map<string, string>();
function reserve(address: string, request: string) {
  const owner = reservations.get(address);
  if (owner) return `already registered by ${owner}`;
  reservations.set(address, request);
  return "reserved";
}
for (const request of ["req A", "req B"])
  console.log(`${request} → ${reserve(email, request)}`);
```

```output
query first: [ana@shop.com, ana@shop.com]
req A → reserved
req B → already registered by req A
```

```notes
18 = "With no await between get and set, no other request slips in: it stands for UNIQUE, which rejects at write time."
```

```php name=email_reservation.php
<?php

declare(strict_types=1);

final class UsersTable // no UNIQUE
{
    /** @var list<string> */
    public array $emails = [];

    public function has(string $email): bool
    {
        return in_array($email, $this->emails, true);
    }
}

final class Reservations // unique key: the email
{
    /** @var array<string, string> */
    private array $owners = [];

    /** returns who already had the key, or null */
    public function putIfAbsent(string $email, string $owner): ?string
    {
        $current = $this->owners[$email] ?? null;
        $this->owners[$email] = $current ?? $owner;
        return $current;
    }
}

$email = 'ana@shop.com';

// query first: table without UNIQUE
$users = new UsersTable();
$freeA = !$users->has($email);
$freeB = !$users->has($email);
if ($freeA) {
    $users->emails[] = $email; // req A
}
if ($freeB) {
    $users->emails[] = $email; // req B
}
echo 'query first: [', implode(', ', $users->emails), ']', PHP_EOL;

// unique key: the email is the identity
$reservations = new Reservations();
foreach (['req A', 'req B'] as $req) {
    $owner = $reservations->putIfAbsent($email, $req);
    echo "$req → ", $owner === null
        ? 'reserved'
        : "already registered by $owner", PHP_EOL;
}
```

```output
query first: [ana@shop.com, ana@shop.com]
req A → reserved
req B → already registered by req A
```

```notes
47 = "That is the job of UNIQUE: the collision happens at write time, not at query time."
```

## evento-para-fora.md

```md
# From the domain event to the other service
- A **domain event** uses the internal model and changes with it. An **integration event** is a contract: schema, version, consumers I don't control.
- `AbstractAggregateRoot` publishes in memory on `save()`. Before the commit, a rolled-back event can go out; after it, a crash loses the event.
- Way out: an outbox in the same transaction, or Spring Modulith's publication registry. Details in Guaranteed delivery.
- "Can we read your tables?" No: **an open service with a published language**, an API or events with a documented schema.
```

```python name=evento-para-fora.md
# From the domain event to the other service
- A **domain event** uses the internal model and changes with it. An **integration event** is a contract: schema, version, consumers I don't control.
- Events the root collects in a list live in memory. Published before the commit, a rolled-back event can go out; after it, a crash loses the event.
- Way out: an outbox in the same transaction. Details in Guaranteed delivery.
- "Can we read your tables?" No: **an open service with a published language**, an API or events with a documented schema.
```

```go name=evento-para-fora.md
# From the domain event to the other service
- A **domain event** uses the internal model and changes with it. An **integration event** is a contract: schema, version, consumers I don't control.
- A handler called in memory, in the same process: before the commit, a rolled-back event can go out; after it, a crash loses the event.
- Way out: an outbox in the same transaction. Details in Guaranteed delivery.
- "Can we read your tables?" No: **an open service with a published language**, an API or events with a documented schema.
```

```php name=evento-para-fora.md
# From the domain event to the other service
- A **domain event** uses the internal model and changes with it. An **integration event** is a contract: schema, version, consumers I don't control.
- Events the root collects in an array live in memory. Published before the commit, a rolled-back event can go out; after it, a crash loses the event.
- Way out: an outbox in the same transaction. Details in Guaranteed delivery.
- "Can we read your tables?" No: **an open service with a published language**, an API or events with a documented schema.
```

```panel
kind = "flow"
title = "With an outbox"
steps = [
  "save()",
  "listener writes outbox",
  "commit",
  "publisher reads outbox",
]
```
