+++
title = "SOAP, gRPC and GraphQL"
npc = "Ambassador Fulgêncio"
hello = [
  "Greetings. I speak three court languages, and each kingdom demands its own.",
  "To the bank, a sealed letter in XML. To the neighbors, short code. To the people, a free question.",
]
after = "Diplomacy is knowing which language each kingdom speaks, and what it costs."

[techniques.field-number-contract]
name = "The field number is the contract"
desc = "In the .proto, never change or reuse a field's number; when you remove it, mark it as reserved."

[techniques.always-deadline]
name = "A deadline on every call"
desc = "A gRPC call without a deadline waits forever and ties up the caller's resources (in Java, withDeadlineAfter)."

[techniques.query-cost-limit]
name = "Depth and cost limits"
desc = "A public GraphQL API analyzes the query before running it and refuses one that is too deep or too expensive."
+++

# Who designs the response

- REST returns fixed resources: useless fields, and another round for the linked ones.
- SOAP and gRPC: a made-to-measure operation. GraphQL: the client asks.
- Public REST, gRPC between services, GraphQL as a BFF, SOAP only if the partner demands it.

## ideia.md

```md
# Who designs the response
- "Order detail" screen: **REST** (Representational State Transfer) returns each resource whole, with useless fields (**over-fetching**).
- The order carries only ids: one more round (**under-fetching**), and each one costs an RTT (Round-Trip Time).
- **RPC** (Remote Procedure Call): one operation returns everything at once.
- **SOAP** (Simple Object Access Protocol) does RPC in XML (Extensible Markup Language). The contract is the WSDL (Web Services Description Language).
- **gRPC** (gRPC Remote Procedure Calls) does RPC in binary. The contract is a `.proto` file.
- **GraphQL**: the client picks the fields; the response is JSON (JavaScript Object Notation).
All over HTTP (Hypertext Transfer Protocol). What changes is who designs the API's (Application Programming Interface) response.
```

```notes
5 = "Lives where a formal contract weighs more: banks, insurers, government. It's legacy you integrate with, not a choice for starting from scratch."
6 = "Shines between services: small messages, a contract generated on both sides, streaming. The browser needs a proxy; binary is hard to debug."
7 = "In the page's lab, unchecking fields shrinks the GraphQL response, not the REST one."
```

```panel
kind = "bars"
title = "Bytes for the same screen"
caption = "Output of the page's program. Ch. 2 shows why gRPC fits in 53."
unit = "bytes"
items = [
  { label = "REST (4 requests, 2 rounds)", value = 506.0, color = "num" },
  { label = "GraphQL", value = 198.0, color = "fn" },
  { label = "SOAP", value = 568.0, color = "erro" },
  { label = "gRPC", value = 53.0, color = "ok" },
]
```

## Rounds.java

```java
public class Rounds {
    static final int MOBILE = 100; // ms
    static final int INTERNAL = 1; // datacenter

    // each round waits one whole RTT
    static int waits(int rounds, int rtt) {
        return rounds * rtt;
    }

    public static void main(String[] args) {
        // GET /orders/1001, then customer
        // and products in parallel
        int rest = waits(2, MOBILE);

        // 1 POST /graphql; inside, order,
        // items and products, one after another
        int bff = waits(1, MOBILE)
            + waits(3, INTERNAL);

        System.out.println("REST over mobile: "
            + rest + " ms");
        System.out.println("GraphQL/BFF: "
            + bff + " ms");
    }
}
```

```output
REST over mobile: 200 ms
GraphQL/BFF: 103 ms
```

```notes
2 = "Illustrative value, the same as on the page. It's the Harbor's math: latency = RTT × waits."
13 = "The 2nd round waits for the 1st: the customer and product ids come in it."
17 = "The **BFF** (Backend for Frontend) doesn't eliminate the lookups: it moves them close to the data."
```

```python name=rounds.py
MOBILE = 100  # ms
INTERNAL = 1  # datacenter


# each round waits one whole RTT
def waits(rounds: int, rtt: int) -> int:
    return rounds * rtt


# GET /orders/1001, then customer
# and products in parallel
rest = waits(2, MOBILE)

# 1 POST /graphql; inside, order,
# items and products, one after another
bff = waits(1, MOBILE) + waits(3, INTERNAL)

print("REST over mobile:", rest, "ms")
print("GraphQL/BFF:", bff, "ms")
```

```output
REST over mobile: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Illustrative value, the same as on the page. It's the Harbor's math: latency = RTT × waits."
12 = "The 2nd round waits for the 1st: the customer and product ids come in it."
16 = "The **BFF** (Backend for Frontend) doesn't eliminate the lookups: it moves them close to the data."
```

```go name=rounds.go
package main

import "fmt"

const mobile = 100 // ms
const internal = 1 // datacenter

// each round waits one whole RTT
func waits(rounds, rtt int) int {
	return rounds * rtt
}

func main() {
	// GET /orders/1001, then customer
	// and products in parallel
	rest := waits(2, mobile)

	// 1 POST /graphql; inside, order,
	// items and products, one after another
	bff := waits(1, mobile) +
		waits(3, internal)

	fmt.Println("REST over mobile:", rest, "ms")
	fmt.Println("GraphQL/BFF:", bff, "ms")
}
```

```output
REST over mobile: 200 ms
GraphQL/BFF: 103 ms
```

```notes
5 = "Illustrative value, the same as on the page. It's the Harbor's math: latency = RTT × waits."
16 = "The 2nd round waits for the 1st: the customer and product ids come in it."
20 = "The **BFF** (Backend for Frontend) doesn't eliminate the lookups: it moves them close to the data."
```

```typescript name=rounds.ts
const MOBILE = 100; // ms
const INTERNAL = 1; // datacenter

// each round waits a whole RTT
function waits(rounds: number, rtt: number): number {
  return rounds * rtt;
}

// GET /orders/1001, then customer
// and products in parallel
const rest = waits(2, MOBILE);

// 1 POST /graphql; inside it, order,
// items and products, one after another
const bff = waits(1, MOBILE)
  + waits(3, INTERNAL);

console.log(`REST over mobile: ${rest} ms`);
console.log(`GraphQL/BFF: ${bff} ms`);
```

```output
REST over mobile: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Illustrative value, the same as on the page. It is the harbor's sum: latency = RTT × waits."
11 = "The 2nd round waits for the 1st: the customer and product ids come in it."
15 = "The **BFF** (Backend for Frontend) does not remove the lookups: it moves them close to the data."
```

```kotlin name=rounds.kt
const val MOBILE = 100 // ms
const val INTERNAL = 1 // datacenter

// each round waits one whole RTT
fun waits(rounds: Int, rtt: Int) = rounds * rtt

fun main() {
    // GET /orders/1001, then customer
    // and products in parallel
    val rest = waits(2, MOBILE)

    // 1 POST /graphql; inside, order,
    // items and products, one after another
    val bff = waits(1, MOBILE) + waits(3, INTERNAL)

    println("REST over mobile: $rest ms")
    println("GraphQL/BFF: $bff ms")
}
```

```output
REST over mobile: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Illustrative value, the same as on the page. It's the Harbor's math: latency = RTT × waits."
10 = "The 2nd round waits for the 1st: the customer and product ids come in it."
14 = "The **BFF** (Backend for Frontend) doesn't eliminate the lookups: it moves them close to the data."
```

```ruby name=rounds.rb
MOBILE = 100 # ms
INTERNAL = 1 # datacenter

# each round waits one whole RTT
def waits(rounds, rtt) = rounds * rtt

# GET /orders/1001, then customer
# and products in parallel
rest = waits(2, MOBILE)

# 1 POST /graphql; inside, order,
# items and products, one after another
bff = waits(1, MOBILE) + waits(3, INTERNAL)

puts "REST over mobile: #{rest} ms"
puts "GraphQL/BFF: #{bff} ms"
```

```output
REST over mobile: 200 ms
GraphQL/BFF: 103 ms
```

```notes
1 = "Illustrative value, the same as on the page. It's the Harbor's math: latency = RTT × waits."
9 = "The 2nd round waits for the 1st: the customer and product ids come in it."
13 = "The **BFF** (Backend for Frontend) doesn't eliminate the lookups: it moves them close to the data."
```

## incidente-wsdl.txt

{{quiz:c1-incident-1}}

# In gRPC, the number is the contract

- The contract is the .proto; protoc generates the client stub and the server base.
- Only the field number travels on the wire: tag = (number << 3) | wire type, and integers in varint, 7 bits per byte.
- A new field gets a new number; I never change a number or a type; a removed one becomes reserved.

## ideia.md

```md
# The name doesn't travel, only the number
- The contract is a `.proto`: services, methods and messages. `protoc` generates the client **stub** and the server base.
- Each field goes as **tag** + value. Tag = `(number << 3) | wire type`.
- Integers go in **varint**: 7 bits per byte. 150 becomes `08 96 01`; 1001 fits in 2 bytes.
- Each call is an HTTP/2 stream, with 5 bytes in front: 1 for "compressed?" and 4 for the length.
- The browser doesn't speak gRPC directly: it needs **gRPC-Web** and a proxy.
```

```notes
3 = "The wire type tells the size of the value. That way the reader skips a field whose number it doesn't know."
5 = "Many calls run together on a single connection: that's HTTP/2 multiplexing, taught at the Harbor."
```

```panel
kind = "table"
title = "The response's bytes"
caption = "Only whoever has the `.proto` knows field 1 is id. The whole response: 48 bytes + 5 of framing."
header = ["Bytes", "Meaning"]
rows = [
  ["`08 e9 07`", "field 1, varint: 1001"],
  ["`12 04 50 41 49 44`", "field 2, length 4: \"PAID\""],
  ["`18 fa 74`", "field 3, varint: 14970"],
]
```

## Protobuf.java

```java
import java.io.ByteArrayOutputStream;
import java.util.HexFormat;

public class Protobuf {
    // 7 bits per byte; bit 8 says "more follows"
    static void varint(ByteArrayOutputStream out,
                       long v) {
        while ((v & ~0x7FL) != 0) {
            out.write((int) ((v & 0x7F) | 0x80));
            v >>>= 7;
        }
        out.write((int) v);
    }

    public static void main(String[] args) {
        var pb = new ByteArrayOutputStream();
        varint(pb, (1 << 3) | 0); // field 1, varint
        varint(pb, 150);
        var hex = HexFormat.ofDelimiter(" ");
        System.out.println("field 1 = 150: "
            + hex.formatHex(pb.toByteArray()));

        var id = new ByteArrayOutputStream();
        varint(id, 1001);
        System.out.println("varint of 1001: "
            + hex.formatHex(id.toByteArray()));

        String json = "{\"id\":150}";
        System.out.println("protobuf: " + pb.size()
            + " bytes, JSON: " + json.length()
            + " bytes");
        // the name "id" doesn't travel, only the number 1
    }
}
```

```output
field 1 = 150: 08 96 01
varint of 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
9 = "Keeps the low 7 bits and sets bit 8: \"another byte follows\". The last byte goes out without it."
17 = "The field number shifted 3 bits, plus the wire type: 0 is varint, 2 is length + bytes."
```

```python name=protobuf.py
# 7 bits per byte; bit 8 says "more follows"
def varint(out: bytearray, v: int) -> None:
    while v >= 0x80:
        out.append((v & 0x7F) | 0x80)
        v >>= 7
    out.append(v)


pb = bytearray()
varint(pb, (1 << 3) | 0)  # field 1, varint
varint(pb, 150)
print("field 1 = 150:", pb.hex(" "))

ident = bytearray()
varint(ident, 1001)
print("varint of 1001:", ident.hex(" "))

json = '{"id":150}'
print("protobuf:", len(pb),
      "bytes, JSON:", len(json), "bytes")
# the name "id" doesn't travel, only the number 1
```

```output
field 1 = 150: 08 96 01
varint of 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
4 = "Keeps the low 7 bits and sets bit 8: \"another byte follows\". The last byte goes out without it."
10 = "The field number shifted 3 bits, plus the wire type: 0 is varint, 2 is length + bytes."
```

```go name=protobuf.go
package main

import "fmt"

// 7 bits per byte; bit 8 says "more follows"
func varint(out []byte, v uint64) []byte {
	for v >= 0x80 {
		out = append(out, byte(v&0x7F)|0x80)
		v >>= 7
	}
	return append(out, byte(v))
}

func main() {
	var pb []byte
	pb = varint(pb, (1<<3)|0) // field 1, varint
	pb = varint(pb, 150)
	fmt.Printf("field 1 = 150: % x\n", pb)

	fmt.Printf("varint of 1001: % x\n",
		varint(nil, 1001))

	json := `{"id":150}`
	fmt.Println("protobuf:", len(pb),
		"bytes, JSON:", len(json), "bytes")
	// the name "id" doesn't travel, only the number 1
}
```

```output
field 1 = 150: 08 96 01
varint of 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
8 = "Keeps the low 7 bits and sets bit 8: \"another byte follows\". The last byte goes out without it."
16 = "The field number shifted 3 bits, plus the wire type: 0 is varint, 2 is length + bytes."
```

```typescript name=protobuf.ts
// 7 bits per byte; bit 8 says "there is more"
function varint(out: number[], v: number): void {
  while (v >= 128) {
    out.push((v % 128) | 0x80);
    v = Math.floor(v / 128);
  }
  out.push(v);
}

const hex = (bytes: number[]): string =>
  Buffer.from(bytes).toString("hex")
    .match(/../g)!.join(" ");

const pb: number[] = [];
varint(pb, (1 << 3) | 0); // field 1, varint
varint(pb, 150);
console.log(`field 1 = 150: ${hex(pb)}`);

const id: number[] = [];
varint(id, 1001);
console.log(`varint of 1001: ${hex(id)}`);

const json = JSON.stringify({ id: 150 });
console.log(`protobuf: ${pb.length} bytes, `
  + `JSON: ${Buffer.byteLength(json)} bytes`);
// the name "id" does not travel, only number 1
```

```output
field 1 = 150: 08 96 01
varint of 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
4 = "Keeps the 7 low bits and sets bit 8: \"there is another byte\". The last byte goes without it."
15 = "Field number shifted by 3 bits, plus the wire type: 0 is varint, 2 is length + bytes."
```

```kotlin name=protobuf.kt
import java.io.ByteArrayOutputStream

// 7 bits per byte; bit 8 says "more follows"
fun ByteArrayOutputStream.varint(value: Long) {
    var v = value
    while (v and 0x7FL.inv() != 0L) {
        write((v and 0x7F or 0x80).toInt())
        v = v ushr 7
    }
    write(v.toInt())
}

fun main() {
    val pb = ByteArrayOutputStream()
    pb.varint((1L shl 3) or 0) // field 1, varint
    pb.varint(150)
    val format = HexFormat { bytes.byteSeparator = " " }
    println("field 1 = 150: "
        + pb.toByteArray().toHexString(format))

    val id = ByteArrayOutputStream()
    id.varint(1001)
    println("varint of 1001: "
        + id.toByteArray().toHexString(format))

    val json = """{"id":150}"""
    println("protobuf: ${pb.size()} bytes, " +
        "JSON: ${json.length} bytes")
    // the name "id" doesn't travel, only the number 1
}
```

```output
field 1 = 150: 08 96 01
varint of 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
7 = "Keeps the low 7 bits and sets bit 8: \"another byte follows\". The last byte goes out without it."
15 = "The field number shifted 3 bits, plus the wire type: 0 is varint, 2 is length + bytes."
```

```ruby name=protobuf.rb
# 7 bits per byte; bit 8 says "more follows"
def varint(value)
  bytes = []
  while value > 0x7F
    bytes << ((value & 0x7F) | 0x80)
    value >>= 7
  end
  bytes << value
end

def hex(bytes) = bytes.map { format("%02x", it) }.join(" ")

message = varint((1 << 3) | 0) + varint(150) # field 1, varint
puts "field 1 = 150: #{hex(message)}"
puts "varint of 1001: #{hex(varint(1001))}"

json = '{"id":150}'
puts "protobuf: #{message.size} bytes, JSON: #{json.bytesize} bytes"
# the name "id" doesn't travel, only the number 1
```

```output
field 1 = 150: 08 96 01
varint of 1001: e9 07
protobuf: 3 bytes, JSON: 10 bytes
```

```notes
5 = "Keeps the low 7 bits and sets bit 8: \"another byte follows\". The last byte goes out without it."
13 = "The field number shifted 3 bits, plus the wire type: 0 is varint, 2 is length + bytes."
```

## armadilha.proto

{{quiz:c2-trap-1}}

# gRPC in production: deadline and balancing

- Without a deadline a gRPC call waits forever: withDeadlineAfter on every call, shorter than the caller's own deadline.
- The code says whether I retry: UNAVAILABLE yes, DEADLINE_EXCEEDED only if idempotent, NOT_FOUND never.
- The channel uses one long HTTP/2 connection, and an L4 Service balances connections: per-call balancing, with round_robin and a headless service or an L7 proxy.
- With plain DNS, maxConnectionAge on the server makes new pods receive traffic.

## ideia.md

```md
# One channel, many calls
- The `ManagedChannel` keeps one long HTTP/2 connection and multiplexes everything on it. One per destination, reused, like the HttpClient.
- A **deadline** on every call: the deadline travels with it, and the server knows how much is left.
- Without a deadline there's no limit: a stuck partner ties up the caller's threads.
- Every call ends with a **status code**. It, not the text, says whether it's worth retrying.
```

```panel
kind = "table"
title = "Worth retrying?"
caption = "Backoff with jitter belongs to the HTTP and REST master."
header = ["Code", "Retry?"]
rows = [
  ["`UNAVAILABLE`", "yes: it usually never even arrived; in payments, only with an idempotency key"],
  ["`DEADLINE_EXCEEDED`", "only if idempotent: the server may have executed it"],
  ["`NOT_FOUND`, `INVALID_ARGUMENT`", "never: the response won't change"],
]
```

```panel
kind = "text"
track = "ruby"
title = "In Ruby"
lines = [
  "`stub.get_charge(req, deadline: Time.now + 0.3)`",
  "With no `deadline:` and no `timeout:` on the stub, there is no time limit.",
  "Channel option: `\"grpc.lb_policy_name\" => \"round_robin\"`.",
  "Server option: `grpc.max_connection_age_ms`.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-pod.log

{{quiz:c3-incident-1}}

# GraphQL: the cost changes sides

- A typed schema, the client asks only for the fields, one resolver per field: good for a BFF.
- A resolver per field causes N+1: 50 orders become 201 SELECTs. The fix is the DataLoader, Spring's @BatchMapping.
- What stays on the server: hard HTTP caching, errors with 200, a cost limit, per-field authorization.

## ideia.md

```md
# The client asks, the server pays
- The server publishes a typed **schema**. The client sends, almost always in a `POST /graphql`, only the fields it wants.
- The server calls one **resolver** per field. One round, just the order: that's why it shines as a BFF.
- **N+1**: each resolver fetches on its own. The **DataLoader** gathers the lookups into a batch.
- **HTTP caching** almost disappears: everything is a POST to the same address.
- An error can come with status 200 and an `errors` array.
- The client writes the query: limit depth and cost **before** running it, and authorize per field, not per endpoint.
```

```notes
4 = "In Spring for GraphQL, the batch is @BatchMapping: one method receives all the parents together."
6 = "The GraphQL over HTTP spec asks for a 4xx only when the query doesn't even run."
7 = "graphql-java ships MaxQueryDepthInstrumentation and MaxQueryComplexityInstrumentation; Spring Boot applies every Instrumentation bean."
```

```panel
kind = "flow"
title = "One query, many resolvers"
caption = "If each resolver goes to the database: 1 + 50 + 50 + 100 = 201 lookups."
steps = [
  "Query.recentOrders",
  "Order.customer",
  "Order.items",
  "Item.product",
]
```

```panel
kind = "text"
track = "ruby"
title = "In graphql-ruby"
lines = [
  "`dataloader.with(CustomerSource).load(id)`",
  "`fetch(ids)` queries once per batch.",
  "Limits: `max_depth`, `max_complexity`, `default_max_page_size`.",
]
```

## incidente-201.log

{{quiz:c4-incident-1}}

## Resolvers.java

```java
import static java.util.stream.Collectors.toSet;

import java.util.*;

public class Resolvers {
    record Order(int id, int customerId) {}
    record Item(int orderId, int productId) {}

    // fake repository: each call, 1 SELECT
    static int selects;
    static <T> T select(T rows) {
        selects++;
        return rows;
    }

    static List<Order> recent() {
        var l = new ArrayList<Order>();
        for (int i = 1; i <= 50; i++)
            l.add(new Order(i, i % 7));
        return select(l);
    }

    static List<Item> items(Collection<Integer> os) {
        var l = new ArrayList<Item>();
        for (int o : os) {
            l.add(new Item(o, 1));
            l.add(new Item(o, 2));
        }
        return select(l);
    }

    static Map<Integer, String> byId(
            Collection<Integer> ids, String table) {
        var m = new HashMap<Integer, String>();
        for (int id : ids) m.put(id, table + id);
        return select(m);
    }

    public static void main(String[] args) {
        // one resolver per object: fetches on its own
        for (var o : recent()) {
            byId(List.of(o.customerId()), "customer");
            for (var i : items(List.of(o.id())))
                byId(List.of(i.productId()), "prod");
        }
        System.out.println("field by field: "
            + selects + " SELECTs");

        // one resolver per field: the whole list
        selects = 0;
        var os = recent();
        var customers = byId(os.stream()
            .map(Order::customerId).collect(toSet()),
            "customer");
        var its = items(os.stream()
            .map(Order::id).toList());
        var prods = byId(its.stream()
            .map(Item::productId).collect(toSet()),
            "prod");
        System.out.println("by batch: " + selects
            + " SELECTs (" + customers.size()
            + " customers, " + prods.size()
            + " products)");
    }
}
```

```output
field by field: 201 SELECTs
by batch: 4 SELECTs (7 customers, 2 products)
```

```notes
42 = "It's the plain @SchemaMapping: runs once per order. 50 orders, 50 customer lookups."
52 = "It's the @BatchMapping: `Map<Order, Customer> customer(List<Order> batch)`, called once with all orders."
53 = "In Spring the map comes from toMap, which rejects null: leave out the order with no customer."
```

```python name=resolvers.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Order:
    id: int
    customer_id: int


@dataclass(frozen=True)
class Item:
    order_id: int
    product_id: int


# fake repository: each call, 1 SELECT
selects = 0


def query[T](rows: T) -> T:
    global selects
    selects += 1
    return rows


def recent() -> list[Order]:
    return query(
        [Order(i, i % 7) for i in range(1, 51)])


def items(orders: list[int]) -> list[Item]:
    return query(
        [Item(o, n) for o in orders for n in (1, 2)])


def by_id(table: str,
          ids: set[int]) -> dict[int, str]:
    return query({i: f"{table}{i}" for i in ids})


# one resolver per object: fetches on its own
for o in recent():
    by_id("customer", {o.customer_id})
    for i in items([o.id]):
        by_id("prod", {i.product_id})
print("field by field:", selects, "SELECTs")

# one resolver per field: the whole list
selects = 0
orders = recent()
customers = by_id("customer",
                  {o.customer_id for o in orders})
rows = items([o.id for o in orders])
products = by_id("prod", {i.product_id for i in rows})
print(f"by batch: {selects} SELECTs "
      f"({len(customers)} customers, "
      f"{len(products)} products)")
```

```output
field by field: 201 SELECTs
by batch: 4 SELECTs (7 customers, 2 products)
```

```notes
42 = "One resolver per object: runs once per order. 50 orders, 50 customer lookups."
51 = "The batch resolver: one call gets the ids of all the orders, as a DataLoader does."
52 = "The set drops repeated ids: 50 orders ask for 7 customers."
```

```go name=resolvers.go
package main

import (
	"fmt"
	"slices"
)

type Order struct{ ID, CustomerID int }
type Item struct{ OrderID, ProductID int }

// fake repository: each call, 1 SELECT
var selects int

func query[T any](rows T) T {
	selects++
	return rows
}

func recent() (l []Order) {
	for i := 1; i <= 50; i++ {
		l = append(l, Order{i, i % 7})
	}
	return query(l)
}

func items(orders ...int) (l []Item) {
	for _, o := range orders {
		l = append(l, Item{o, 1}, Item{o, 2})
	}
	return query(l)
}

func byID(table string, ids ...int) map[int]string {
	m := map[int]string{}
	for _, id := range ids {
		m[id] = fmt.Sprint(table, id)
	}
	return query(m)
}

func unique(ids []int) []int {
	slices.Sort(ids)
	return slices.Compact(ids)
}

func main() {
	// one resolver per object: fetches on its own
	for _, o := range recent() {
		byID("customer", o.CustomerID)
		for _, i := range items(o.ID) {
			byID("prod", i.ProductID)
		}
	}
	fmt.Println("field by field:", selects, "SELECTs")

	// one resolver per field: the whole list
	selects = 0
	var orderIDs, customerIDs, productIDs []int
	for _, o := range recent() {
		orderIDs = append(orderIDs, o.ID)
		customerIDs = append(customerIDs, o.CustomerID)
	}
	customers := byID("customer", unique(customerIDs)...)
	for _, i := range items(orderIDs...) {
		productIDs = append(productIDs, i.ProductID)
	}
	products := byID("prod", unique(productIDs)...)
	fmt.Printf("by batch: %d SELECTs "+
		"(%d customers, %d products)\n",
		selects, len(customers), len(products))
}
```

```output
field by field: 201 SELECTs
by batch: 4 SELECTs (7 customers, 2 products)
```

```notes
49 = "One resolver per object: runs once per order. 50 orders, 50 customer lookups."
63 = "The batch resolver: one call gets the ids of all the orders, as a DataLoader does."
43 = "Ids repeat: sorted and compacted, 50 orders ask for 7 customers."
```

```typescript name=resolvers.ts
type Order = { id: number; customerId: number };
type Item = { orderId: number; productId: number };

// fake repository: each call is 1 SELECT
let selects = 0;
function select<T>(rows: T): T {
  selects++;
  return rows;
}

const recent = (): Order[] => select(Array.from(
  { length: 50 },
  (_, i) => ({ id: i + 1, customerId: (i + 1) % 7 })));

const itemsOf = (orders: number[]): Item[] =>
  select(orders.flatMap((orderId) =>
    [1, 2].map((prod) => ({ orderId, productId: prod }))));

const byId = (ids: Set<number>, table: string) =>
  select(new Map(
    [...ids].map((id) => [id, table + id])));

// one resolver per object: each fetches on its own
for (const o of recent()) {
  byId(new Set([o.customerId]), "customer");
  for (const i of itemsOf([o.id]))
    byId(new Set([i.productId]), "product");
}
console.log(`field by field: ${selects} SELECTs`);

// one resolver per field: the whole list
selects = 0;
const orders = recent();
const customers = byId(
  new Set(orders.map((o) => o.customerId)), "customer");
const items = itemsOf(orders.map((o) => o.id));
const products = byId(
  new Set(items.map((i) => i.productId)), "product");
console.log(`by batch: ${selects} SELECTs`
  + ` (${customers.size} customers,`
  + ` ${products.size} products)`);
```

```output
field by field: 201 SELECTs
by batch: 4 SELECTs (7 customers, 2 products)
```

```notes
25 = "The usual field resolver: it runs once per order. 50 orders, 50 customer lookups."
34 = "The batch resolver receives all the orders and fetches once. In the JS ecosystem, the DataLoader library does this grouping."
```

```kotlin name=resolvers.kt
data class Order(val id: Int, val customerId: Int)
data class Item(val orderId: Int, val productId: Int)

// fake repository: each call, 1 SELECT
var selects = 0

fun <T> select(rows: T): T = rows.also { selects++ }

fun recent() =
    select(List(50) { Order(it + 1, (it + 1) % 7) })

fun items(orders: List<Int>) = select(orders.flatMap {
    listOf(Item(it, 1), Item(it, 2))
})

fun byId(ids: Collection<Int>, table: String) =
    select(ids.associateWith { "$table$it" })

fun main() {
    // one resolver per object: fetches on its own
    for (o in recent()) {
        byId(listOf(o.customerId), "customer")
        for (i in items(listOf(o.id)))
            byId(listOf(i.productId), "prod")
    }
    println("field by field: $selects SELECTs")

    // one resolver per field: the whole list
    selects = 0
    val os = recent()
    val customers = byId(
        os.map { it.customerId }.toSet(), "customer")
    val its = items(os.map { it.id })
    val prods = byId(
        its.map { it.productId }.toSet(), "prod")
    println("by batch: $selects SELECTs " +
        "(${customers.size} customers, " +
        "${prods.size} products)")
}
```

```output
field by field: 201 SELECTs
by batch: 4 SELECTs (7 customers, 2 products)
```

```notes
22 = "One resolver per object: runs once per order. 50 orders, 50 customer lookups."
31 = "It's the DataLoader idea: gather the keys and fetch once."
32 = "`toSet` drops the repeats: 50 orders, 7 customers."
```

```ruby name=resolvers.rb
Order = Data.define(:id, :customer_id)
Item = Data.define(:order_id, :product_id)

# fake repository: each call, 1 SELECT
class Repo
  attr_reader :selects

  def initialize
    @selects = 0
  end

  def recent
    select((1..50).map { Order.new(it, it % 7) })
  end

  def items(ids)
    select(ids.flat_map { [Item.new(it, 1), Item.new(it, 2)] })
  end

  def by_id(ids, table)
    select(ids.to_h { [it, "#{table}#{it}"] })
  end

  private

  def select(rows)
    @selects += 1
    rows
  end
end

# one resolver per object: fetches on its own
repo = Repo.new
repo.recent.each do |order|
  repo.by_id([order.customer_id], "customer")
  repo.items([order.id]).each { repo.by_id([it.product_id], "prod") }
end
puts "field by field: #{repo.selects} SELECTs"

# one resolver per field: the whole list
repo = Repo.new
orders = repo.recent
ids = orders.map(&:customer_id).uniq
customers = repo.by_id(ids, "customer")
items = repo.items(orders.map(&:id))
products = repo.by_id(items.map(&:product_id).uniq, "prod")
puts "by batch: #{repo.selects} SELECTs " \
     "(#{customers.size} customers, #{products.size} products)"
```

```output
field by field: 201 SELECTs
by batch: 4 SELECTs (7 customers, 2 products)
```

```notes
35 = "One resolver per object: 50 orders, 50 lookups."
43 = "`uniq`: 50 orders, 7 customers."
44 = "In graphql-ruby, a `GraphQL::Dataloader::Source` does this batch."
```

# Going deeper: what the interviewer digs into

- Above 4 MB the gRPC receiver refuses with RESOURCE_EXHAUSTED: I paginate or stream in chunks, respecting isReady.
- Keepalive on the client needs permitKeepAliveTime on the server, or you get GOAWAY too_many_pings.
- A business error with data goes in a google.rpc.Status with typed details; hedging, only on idempotent calls.
- Public GraphQL: cost by points and trusted documents; APQ doesn't protect; a field leaves with @deprecated and measurement.

## incidente-grande.log

{{quiz:c5-incident-1}}

## graphql-publico.md

```md
# Public GraphQL: one request takes down the database
- The client nests deep, asks for huge lists, repeats an expensive field with **aliases** or sends several operations in one POST.
- A per-request rate limit sees just one. Charge **cost points** per client, weighting lists by `first` or `limit`, like the GitHub API.
- In your own app: **trusted documents** (persisted queries) registered at build time. The client sends only the hash, by GET, which the CDN caches.
- **APQ** (Automatic Persisted Queries) registers on first use: saves bandwidth, doesn't protect.
- A schema that isn't public: `spring.graphql.schema.introspection.enabled=false`.
- No /v2: mark the field `@deprecated`, measure who still asks for it, and only then remove it.
```

```panel
kind = "table"
title = "Defense: does it protect?"
header = ["Defense", "Protects?"]
rows = [
  ["per-request rate limit", "no"],
  ["timeout", "no: the database already got it"],
  ["`MaxQueryComplexityInstrumentation`", "yes"],
  ["trusted documents", "yes"],
  ["APQ", "no"],
]
```

```panel
kind = "text"
track = "ruby"
title = "In graphql-ruby"
lines = [
  "`max_complexity` on the schema caps the cost.",
  "`disable_introspection_entry_points` closes introspection.",
]
```

```panel
kind = "text"
track = "ruby"
title = "In gRPC Ruby"
lines = [
  "`RpcServer.new(server_args: {...})` takes the server options, such as `grpc.http2.min_ping_interval_without_data_ms`.",
  "`retryPolicy` and `hedgingPolicy` go in the service config.",
]
```

## incidente-ping.log

{{quiz:c5-incident-2}}
