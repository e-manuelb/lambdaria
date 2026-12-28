+++
title = "Clean and hexagonal architecture"
npc = "Storekeeper Sebastião Tomada"
hello = [
  "A lamp does not care if the wall socket is old or new. It cares that the plug fits.",
  "Your business rules are the lamp. Everything else is a wall.",
]
after = "Rules in the middle, plugs at the edge, and every arrow pointing inward."

[techniques.point-dependencies-inward]
name = "Dependencies point inward"
desc = "Source code in the inner rings never names the outer ones: no import of web, database or framework types in the domain or the use cases."

[techniques.own-the-port]
name = "The inside owns the port"
desc = "The interface lives with the code that needs it, in the language of the use case; the adapter implements it from the outside."

[techniques.map-at-the-boundary]
name = "Map at the boundary"
desc = "Convert between transport, storage and domain types at the edge, so no outer type crosses into the center."

[[further_reading]]
title = "Clean Architecture"
author = "Robert C. Martin"
chapter = "the chapter on the dependency rule and the part on component principles"
+++

# The dependency rule

- Business rules sit in the center. Web, database and frameworks are outer details.
- Source code dependencies point only inward: inner code never names an outer type.
- Control may go out and come back; the arrow of dependency does not.

## idea.md

```md
# The dependency rule
- Draw rings. Center: **domain** rules. Next: **use cases**. Outside: adapters (web, database, queue) and the framework.
- The rule: a **source dependency** points inward only. An inner ring never imports an outer one.
- Why: the rules should not change because the database or the web framework did.
- The **flow of control** can still go out and back: the use case asks to save, the database saves, control returns.
- The trick is that the use case calls an interface it owns, and the outer code implements it.
- A quick test: delete the web and database folders. Does the center still compile?
```

```notes
7 = "If it does not compile, some inner file names an outer type."
```

```panel
kind = "table"
title = "The rings"
header = ["Ring", "Holds", "May import"]
rows = [
  ["Domain", "entities, business rules", "nothing outside itself"],
  ["Use cases", "what the app does for an actor", "domain"],
  ["Adapters", "web, database, queues", "use cases, domain"],
  ["Framework", "libraries, drivers", "everything"],
]
```

## trap-imports.txt

{{quiz:c1-trap-1}}

# Ports and adapters

- A port is an interface owned by the application: what it offers (driving) or what it needs (driven).
- An adapter plugs a technology into a port: an HTTP controller, a database repository, a queue consumer.
- The hexagon only says "many sides". Swap an adapter and the center does not notice.

## idea.md

```md
# Ports and adapters
- A **port** is an interface that belongs to the application.
- **Driving** (inbound) port: how the world asks the app to do something, such as the use case itself.
- **Driven** (outbound) port: what the app needs from the world, such as "save an order".
- An **adapter** implements or calls a port with a real technology: a controller, a repository, a queue.
- The hexagon is just a picture with many sides: each side is a port with adapters.
- Test with a fake adapter, run with the real one. The use case is the same code.
```

```notes
3 = "A use case is also a port: controllers call it, and tests call it."
```

## SwapAdapter.java

```java
import java.util.*;

public class SwapAdapter {
    record Order(String id, int cents) {}

    // port: owned by the use case, no technology in it
    interface OrderStore {
        void save(Order order);
        List<Order> all();
    }

    // use case: knows the port, never the adapter
    static class PlaceOrder {
        private final OrderStore store;

        PlaceOrder(OrderStore store) {
            this.store = store;
        }

        String run(String id, int cents) {
            if (cents <= 0) return "rejected " + id;
            store.save(new Order(id, cents));
            return "placed " + id;
        }
    }

    // adapter 1: a list in memory
    static class MemoryStore implements OrderStore {
        private final List<Order> rows = new ArrayList<>();

        public void save(Order order) {
            rows.add(order);
        }

        public List<Order> all() {
            return rows;
        }
    }

    // adapter 2: text lines, as a file would hold them
    static class CsvStore implements OrderStore {
        private final StringBuilder file = new StringBuilder();

        public void save(Order order) {
            file.append(order.id()).append(',')
                .append(order.cents()).append('\n');
        }

        public List<Order> all() {
            List<Order> out = new ArrayList<>();
            for (String line : file.toString().split("\n")) {
                if (line.isEmpty()) continue;
                String[] part = line.split(",");
                out.add(new Order(part[0],
                    Integer.parseInt(part[1])));
            }
            return out;
        }
    }

    public static void main(String[] args) {
        List<OrderStore> stores =
            List.of(new MemoryStore(), new CsvStore());
        for (OrderStore store : stores) {
            PlaceOrder useCase = new PlaceOrder(store);
            System.out.println(store.getClass().getSimpleName());
            System.out.println(useCase.run("A1", 1250));
            System.out.println(useCase.run("B2", 0));
            System.out.println(useCase.run("C3", 480));
            System.out.println(store.all());
        }
    }
}
```

```output
MemoryStore
placed A1
rejected B2
placed C3
[Order[id=A1, cents=1250], Order[id=C3, cents=480]]
CsvStore
placed A1
rejected B2
placed C3
[Order[id=A1, cents=1250], Order[id=C3, cents=480]]
```

```notes
7 = "The port speaks the use case's language: save and list orders, nothing about files or SQL."
14 = "The field has the port's type. No adapter name appears inside the use case."
63 = "Only the entry point names both adapters. Swapping one for the other changes this line, nothing else."
```

```go name=swap_adapter.go
package main

import (
	"fmt"
	"strconv"
	"strings"
)

type Order struct {
	Code  string
	Cents int
}

// port: owned by the use case, no technology in it
type OrderStore interface {
	Save(o Order)
	All() []Order
}

// use case: knows the port, never the adapter
type PlaceOrder struct {
	store OrderStore
}

func (u PlaceOrder) Run(code string, cents int) string {
	if cents <= 0 {
		return "rejected " + code
	}
	u.store.Save(Order{code, cents})
	return "placed " + code
}

// adapter 1: a list in memory
type MemoryStore struct {
	rows []Order
}

func (r *MemoryStore) Save(o Order) {
	r.rows = append(r.rows, o)
}

func (r *MemoryStore) All() []Order {
	return r.rows
}

// adapter 2: text lines, as a file would hold them
type CSVStore struct {
	file strings.Builder
}

func (r *CSVStore) Save(o Order) {
	fmt.Fprintf(&r.file, "%s,%d\n", o.Code, o.Cents)
}

func (r *CSVStore) All() []Order {
	var out []Order
	for line := range strings.Lines(r.file.String()) {
		code, rest, _ := strings.Cut(strings.TrimSpace(line), ",")
		cents, _ := strconv.Atoi(rest)
		out = append(out, Order{code, cents})
	}
	return out
}

func main() {
	stores := []OrderStore{&MemoryStore{}, &CSVStore{}}
	for _, store := range stores {
		useCase := PlaceOrder{store}
		fmt.Printf("%T\n", store)
		fmt.Println(useCase.Run("A1", 1250))
		fmt.Println(useCase.Run("B2", 0))
		fmt.Println(useCase.Run("C3", 480))
		fmt.Printf("%+v\n", store.All())
	}
}
```

```output
*main.MemoryStore
placed A1
rejected B2
placed C3
[{Code:A1 Cents:1250} {Code:C3 Cents:480}]
*main.CSVStore
placed A1
rejected B2
placed C3
[{Code:A1 Cents:1250} {Code:C3 Cents:480}]
```

```notes
15 = "The port is an interface written in the words of the use case. No adapter declares that it implements it: having the methods is enough."
22 = "The field has the port's type. No adapter name appears inside the use case."
66 = "Only this line names both adapters. Swapping one for the other changes this line, nothing else."
```

```python name=swap_adapter.py
from dataclasses import dataclass
from typing import Protocol


@dataclass(frozen=True)
class Order:
    code: str
    cents: int


# port: owned by the use case, no technology in it
class OrderStore(Protocol):
    def save(self, order: Order) -> None: ...

    def all(self) -> list[Order]: ...


# use case: knows the port, never the adapter
class PlaceOrder:
    def __init__(self, store: OrderStore) -> None:
        self.store = store

    def run(self, code: str, cents: int) -> str:
        if cents <= 0:
            return f"rejected {code}"
        self.store.save(Order(code, cents))
        return f"placed {code}"


# adapter 1: a list in memory
class MemoryStore:
    def __init__(self) -> None:
        self.rows: list[Order] = []

    def save(self, order: Order) -> None:
        self.rows.append(order)

    def all(self) -> list[Order]:
        return self.rows


# adapter 2: text lines, as a file would hold them
class CsvStore:
    def __init__(self) -> None:
        self.file = ""

    def save(self, order: Order) -> None:
        self.file += f"{order.code},{order.cents}\n"

    def all(self) -> list[Order]:
        parts = [line.split(",") for line in self.file.splitlines()]
        return [Order(code, int(cents)) for code, cents in parts]


stores: list[OrderStore] = [MemoryStore(), CsvStore()]
for store in stores:
    use_case = PlaceOrder(store)
    print(type(store).__name__)
    print(use_case.run("A1", 1250))
    print(use_case.run("B2", 0))
    print(use_case.run("C3", 480))
    print(store.all())
```

```output
MemoryStore
placed A1
rejected B2
placed C3
[Order(code='A1', cents=1250), Order(code='C3', cents=480)]
CsvStore
placed A1
rejected B2
placed C3
[Order(code='A1', cents=1250), Order(code='C3', cents=480)]
```

```notes
12 = "The `Protocol` is the port, written in the words of the use case. Adapters do not need to inherit from it."
21 = "The attribute has the port's type. No adapter name appears inside the use case."
55 = "Only this line names both adapters. Swapping one for the other changes this line, nothing else."
```

```typescript name=swap-adapter.ts
type Order = { code: string; cents: number };

// port: owned by the use case, no technology in it
type OrderStore = {
  save(order: Order): void;
  all(): Order[];
};

// use case: knows the port, never the adapter
function placeOrder(store: OrderStore) {
  return (code: string, cents: number): string => {
    if (cents <= 0) return `rejected ${code}`;
    store.save({ code, cents });
    return `placed ${code}`;
  };
}

// adapter 1: a list in memory
function memoryStore(): OrderStore {
  const rows: Order[] = [];
  return {
    save: (order) => void rows.push(order),
    all: () => rows,
  };
}

// adapter 2: text lines, as a file would hold them
function csvStore(): OrderStore {
  let file = "";
  return {
    save: ({ code, cents }) => {
      file += `${code},${cents}\n`;
    },
    all: () =>
      file.trimEnd().split("\n").filter(Boolean).map((line) => {
        const [code, cents] = line.split(",");
        return { code, cents: Number(cents) };
      }),
  };
}

const options = { memory: memoryStore(), csv: csvStore() };
for (const [name, store] of Object.entries(options)) {
  const place = placeOrder(store);
  console.log(name);
  console.log(place("A1", 1250));
  console.log(place("B2", 0));
  console.log(place("C3", 480));
  console.log(JSON.stringify(store.all()));
}
```

```output
memory
placed A1
rejected B2
placed C3
[{"code":"A1","cents":1250},{"code":"C3","cents":480}]
csv
placed A1
rejected B2
placed C3
[{"code":"A1","cents":1250},{"code":"C3","cents":480}]
```

```notes
4 = "The port is just a type, written in the words of the use case, and Node erases it. Adapters inherit from nothing."
10 = "The parameter has the port's type. No adapter name appears inside the use case."
42 = "Only this line creates both adapters. Swapping one for the other changes this line, nothing else."
```

```kotlin name=swap_adapter.kt
data class Order(val id: String, val cents: Int)

// port: owned by the use case, no technology in it
interface OrderStore {
    fun save(order: Order)
    fun all(): List<Order>
}

// use case: knows the port, never the adapter
class PlaceOrder(private val store: OrderStore) {
    fun run(id: String, cents: Int): String {
        if (cents <= 0) return "rejected $id"
        store.save(Order(id, cents))
        return "placed $id"
    }
}

// adapter 1: a list in memory
class MemoryStore : OrderStore {
    private val rows = mutableListOf<Order>()

    override fun save(order: Order) {
        rows.add(order)
    }

    override fun all(): List<Order> = rows
}

// adapter 2: text lines, as a file would hold them
class CsvStore : OrderStore {
    private val file = StringBuilder()

    override fun save(order: Order) {
        file.append(order.id).append(',')
            .append(order.cents).append('\n')
    }

    override fun all(): List<Order> =
        file.lines().filter { it.isNotEmpty() }.map { line ->
            val (id, cents) = line.split(",")
            Order(id, cents.toInt())
        }
}

fun main() {
    for (store in listOf(MemoryStore(), CsvStore())) {
        val useCase = PlaceOrder(store)
        println(store::class.simpleName)
        println(useCase.run("A1", 1250))
        println(useCase.run("B2", 0))
        println(useCase.run("C3", 480))
        println(store.all())
    }
}
```

```output
MemoryStore
placed A1
rejected B2
placed C3
[Order(id=A1, cents=1250), Order(id=C3, cents=480)]
CsvStore
placed A1
rejected B2
placed C3
[Order(id=A1, cents=1250), Order(id=C3, cents=480)]
```

```notes
4 = "The port speaks the use case's language: save and list orders, nothing about files or SQL."
10 = "The constructor takes the port's type. No adapter name appears inside the use case."
46 = "Only the entry point names both adapters. Swapping one for the other changes this line, nothing else."
```

## incident-slow-tests.txt

{{quiz:c2-incident-1}}

# Use cases at the center

- A use case is one thing the app does for an actor: place an order, cancel it.
- It orchestrates domain objects through ports, and holds application rules, not HTTP or SQL.
- Input and output cross the boundary as plain data, mapped at the edge.

## idea.md

```md
# Use cases at the center
- A **use case** is one thing the app does for one actor: place an order, cancel an order, issue a refund.
- It loads domain objects through driven ports, asks them to apply the rules and stores the result.
- It knows **nothing** about HTTP status codes, JSON, tables or screens.
- Input and output are **plain data**: a request and a response object, not a web type or a database row.
- **Map at the boundary**: the controller turns JSON into the request, the repository turns rows into domain objects.
- A framework type inside the use case ties the center to that framework.
```

```panel
kind = "flow"
title = "One request, mapped at each edge"
steps = ["controller: JSON to request", "use case: rules", "repository: object to row"]
```

## CancelOrder.java

{{quiz:c3-trap-1}}

# Cohesion and coupling of components

- Things that change together belong in one component. Things used together should be released together.
- Instability measures how easily a component moves: outgoing dependencies over all dependencies.
- Depend toward the stable. Cycles between components must be broken.

## idea.md

```md
# Cohesion and coupling of components
- A **component** is a unit you release: a module, a library, a package.
- **Cohesion**: classes that change for the same reason sit together.
- **Coupling**: count the arrows between components. Fewer, and pointing one way, is better.
- **Afferent** coupling (Ca): how many components depend on me. **Efferent** coupling (Ce): how many I depend on.
- **Instability** = Ce / (Ca + Ce). Near 0: stable, hard to move, many depend on it. Near 1: free to change.
- Rule: depend toward stability. Rules and abstractions should be stable; adapters can be unstable.
- **Cycles** between components make them one unit: release and test them together.
```

```notes
6 = "A component with 3 dependents and 1 dependency has instability 1 / (3 + 1) = 0.25."
```

```panel
kind = "table"
title = "Instability in a small shop"
header = ["Component", "Ca", "Ce", "Instability"]
rows = [
  ["domain", "3", "0", "0"],
  ["use cases", "2", "1", "0.33"],
  ["web adapter", "0", "2", "1"],
]
```

## incident-cycle.txt

{{quiz:c4-incident-1}}

# SOLID without dogma

- Each letter prevents a concrete bug; name it before you apply the letter.
- Overdone, each becomes indirection nobody asked for: one-implementation interfaces, one-method classes.
- The signal to apply one is the pain of changing or testing the code, not a pretty diagram.


## idea.md

```md
# Five letters, five bugs
- **S**, single responsibility: a class changes for one reason. Overdone: one flow spreads across ten files.
- **O**, open/closed: a new case does not rewrite what works. Overdone: extension points nobody uses.
- **L**, Liskov substitution: the subtype keeps the type's promise. Overdone: banning all inheritance.
- **I**, interface segregation: nobody depends on what they do not use. Overdone: one interface per method.
- **D**, dependency inversion: the rule does not know the database. Overdone: an interface for everything, even a record.
```

```go name=idea.md
# Five letters, five bugs
- **S**, single responsibility: a type changes for one reason. Overdone: one flow spreads across ten files.
- **O**, open/closed: a new case does not rewrite what works. Overdone: extension points nobody uses.
- **L**, Liskov substitution: the subtype keeps the type's promise. Overdone: banning all embedding. Go has no inheritance: a type that embeds another and satisfies the interface makes the same promise.
- **I**, interface segregation: nobody depends on what they do not use. Overdone: one interface per method.
- **D**, dependency inversion: the rule does not know the database. Overdone: an interface for everything, even a data-only struct.
```

```panel
kind = "table"
title = "The bug each one prevents"
header = ["Letter", "Bug"]
rows = [
  ["S", "changing the report breaks the tax calculation"],
  ["O", "the new type forgotten in one of several ifs"],
  ["L", "the batch that stops halfway on a subtype's exception"],
  ["I", "the mandatory method that only throws"],
  ["D", "the rule you can test only with the database up"],
]
```

## Substitution.java

```java
import java.util.*;

public class Substitution {
    static class Account {
        protected int balance = 100;

        void withdraw(int v) {
            balance -= v;
        }
    }

    // inherits the type, breaks the promise
    static class SavingsAccount extends Account {
        @Override
        void withdraw(int v) {
            throw new UnsupportedOperationException(
                "locked period");
        }
    }

    static void chargeFee(List<Account> accounts) {
        for (Account c : accounts) {
            c.withdraw(10);
            System.out.println("fee ok, balance "
                + c.balance);
        }
    }

    public static void main(String[] args) {
        try {
            chargeFee(List.of(new Account(),
                new SavingsAccount(), new Account()));
        } catch (UnsupportedOperationException e) {
            System.out.println("batch stopped: "
                + e.getMessage());
        }
    }
}
```

```output
fee ok, balance 90
batch stopped: locked period
```

```notes
16 = "It compiles: the type says withdraw exists, and the subtype answers with an exception."
23 = "The third account is never charged: the loop dies on the second."
```

```go name=substitution.go
package main

import "fmt"

// the contract: withdraw takes the amount from the balance
type Withdrawable interface {
	Withdraw(amount int)
	Balance() int
}

type Account struct{ balance int }

func (c *Account) Withdraw(amount int) { c.balance -= amount }

func (c *Account) Balance() int { return c.balance }

// embeds the account, but breaks the promise
type SavingsAccount struct{ *Account }

func (SavingsAccount) Withdraw(amount int) {
	panic("locked period")
}

func chargeFee(accounts []Withdrawable) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("batch stopped:", r)
		}
	}()
	for _, c := range accounts {
		c.Withdraw(10)
		fmt.Println("fee ok, balance", c.Balance())
	}
}

func main() {
	chargeFee([]Withdrawable{
		&Account{100},
		SavingsAccount{&Account{100}},
		&Account{100},
	})
}
```

```output
fee ok, balance 90
batch stopped: locked period
```

```notes
18 = "Go has no inheritance: the type embeds the account and gets its methods."
20 = "The signature is the same, so it compiles and satisfies the interface, and the method answers with a `panic`."
40 = "The third account is never charged: the loop dies on the second."
```

```python name=substitution.py
class Account:
    def __init__(self) -> None:
        self.balance = 100

    def withdraw(self, amount: int) -> None:
        self.balance -= amount


# inherits the type, breaks the promise
class SavingsAccount(Account):
    def withdraw(self, amount: int) -> None:
        raise NotImplementedError("locked period")


def charge_fee(accounts: list[Account]) -> None:
    for account in accounts:
        account.withdraw(10)
        print(f"fee ok, balance {account.balance}")


try:
    charge_fee([Account(), SavingsAccount(), Account()])
except NotImplementedError as error:
    print(f"batch stopped: {error}")
```

```output
fee ok, balance 90
batch stopped: locked period
```

```notes
12 = "The signature is the same, so a type checker accepts it, and the subtype answers with an exception."
17 = "The third account is never charged: the loop dies on the second."
```

```typescript name=substitution.ts
class Account {
  balance = 100;

  withdraw(amount: number): void {
    this.balance -= amount;
  }
}

// inherits the type, breaks the promise
class SavingsAccount extends Account {
  withdraw(amount: number): void {
    throw new Error("locked period");
  }
}

function chargeFee(accounts: Account[]): void {
  for (const account of accounts) {
    account.withdraw(10);
    console.log(`fee ok, balance ${account.balance}`);
  }
}

try {
  chargeFee([new Account(), new SavingsAccount(), new Account()]);
} catch (error) {
  if (!(error instanceof Error)) throw error;
  console.log(`batch stopped: ${error.message}`);
}
```

```output
fee ok, balance 90
batch stopped: locked period
```

```notes
12 = "The signature is the same, so a type checker accepts it, and the subtype answers with an exception."
24 = "The third account is never charged: the loop dies on the second."
```

```kotlin name=substitution.kt
// open: without it, Kotlin refuses to let anyone inherit or override
open class Account {
    var balance = 100
        protected set

    open fun withdraw(v: Int) {
        balance -= v
    }
}

// inherits the type, breaks the promise
class SavingsAccount : Account() {
    override fun withdraw(v: Int) {
        throw UnsupportedOperationException("locked period")
    }
}

fun chargeFee(accounts: List<Account>) {
    for (c in accounts) {
        c.withdraw(10)
        println("fee ok, balance ${c.balance}")
    }
}

fun main() {
    try {
        chargeFee(listOf(Account(), SavingsAccount(), Account()))
    } catch (e: UnsupportedOperationException) {
        println("batch stopped: ${e.message}")
    }
}
```

```output
fee ok, balance 90
batch stopped: locked period
```

```notes
2 = "Kotlin classes and functions are final unless marked `open`. Opening them allows the subclass, but the compiler still cannot check that it keeps the promise."
14 = "It compiles: the type says withdraw exists, and the subtype answers with an exception."
20 = "The third account is never charged: the loop dies on the second."
```

## armadilha-solid.java

{{quiz:c5-trap-1}}

# Going deeper: keeping the rule, and its price

- Guard the rule with a fitness function, as in Architecture characteristics, or it will erode.
- The price is mapping code and indirection. A thin CRUD screen may not earn it.
- Clean, hexagonal and onion are the same idea with different drawings.
- A vocabulary of coupling kinds and of connascence names what you are cutting.

## idea.md

```md
# Keeping the rule, and its price
- A rule in a document erodes. Turn it into a **check**: a test that fails when an inner package imports an outer one.
- The price: mappers, request and response classes, one more interface per dependency.
- Worth it when the rules are rich, long-lived and need fast tests without a database.
- Not worth it for a thin CRUD screen: a record goes from table to JSON and back.
- **Clean**, **hexagonal** and **onion** draw the same rule with different pictures.
- A **layered** style can follow the rule too, if the data layer depends on an interface the business layer owns.
```

```notes
2 = "See Architecture characteristics, chapter 4, for fitness functions."
```

## coupling.md

```md
# Kinds of coupling
- **Information hiding**: a component shows a small surface and keeps its internals private. Less shown, less to break.
- **Domain** coupling: A calls B because B owns a business step. Normal and wanted.
- **Pass-through** coupling: A sends B data that only a third component uses. B now depends on a shape it never reads.
- **Common** coupling: components share one mutable thing, such as a settings table.
- **Content** coupling: A reaches into B's internals, such as its private tables.
- **Connascence**: two pieces are connascent when changing one forces a change in the other.
- Weak forms: the same name or type. Strong forms: the same position in a list, the same meaning of a magic value.
- Lower the strength, and keep strong forms close together.
```

```panel
kind = "table"
title = "Four kinds of coupling"
header = ["Kind", "Example", "Risk"]
rows = [
  ["domain", "orders asks pricing for a total", "expected"],
  ["pass-through", "a coupon object travels through shipping to billing", "shipping breaks when coupons change"],
  ["common", "two parts write one settings table", "either can break the other"],
  ["content", "a report reads another part's private tables", "a rename breaks the report"],
]
```

## incident-crud.txt

{{quiz:c5-incident-1}}
