+++
title = "OWASP Top 10"
npc = "Master-at-Arms Rosália"
hello = [
  "In the Barracks I write the chronicle of every siege of this castle.",
  "It is almost always the same tricks. The 2025 list has ten; today we train three.",
]
after = "Data stays data, owner in the WHERE, IP checked before it goes out. The next siege will wear itself out."

[techniques.sql-bind]
name = "Values go in the bind"
desc = "The statement with ? is fixed and the values travel separately: no apostrophe becomes SQL."

[techniques.owner-in-where]
name = "Owner in the WHERE"
desc = "Every lookup filters by the caller taken from the token and answers 404 for what isn't theirs."

[techniques.check-resolved-ip]
name = "Check the resolved IP"
desc = "Before calling the customer's URL, resolve the host and refuse loopback, private network and 169.254."
+++

# Data doesn't become code

- Injection is data becoming a statement: an apostrophe closes the text and the rest becomes SQL.
- PreparedStatement sends the statement (Parse) and the values (Bind) separately: the value never changes the structure.
- The ? only works for values: ORDER BY comes from a closed list. Least privilege doesn't prevent injection, it only limits the damage.

## ideia.md

```md
# Data doesn't become code
- **OWASP** (Open Worldwide Application Security Project) maintains the Top 10:2025: a map of common flaws and a vocabulary for code review and interviews, not a checklist.
- **Injection** (A05): user data becomes part of the **SQL** (Structured Query Language) statement. It is the naive teller: "100 reais and transfer everything".
- There are two channels, code and data. Concatenating mixes them: an apostrophe closes the text and the rest becomes a statement.
- In **JDBC** (Java Database Connectivity), PreparedStatement sends the statement with `?` first (Parse) and the values after (Bind).
- The `?` only works for values. The column and direction of ORDER BY come from a closed list. The **ORM** (Object-Relational Mapping) doesn't protect the SQL I concatenate myself.
- Least privilege limits the damage: with a user that only has **DML** (Data Manipulation Language), DROP TABLE fails.
```

```notes
3 = "It also holds for operating system commands, LDAP (Lightweight Directory Access Protocol) and SpEL (Spring Expression Language)."
4 = "AND comes before OR, so `'PAID' OR '1'='1'` returns the whole table."
6 = "Escaping the apostrophe by hand depends on the database and the context. It is the last resort, not the defense."
```

```panel
kind = "table"
title = "What this master trains"
header = ["Category", "Chapter"]
rows = [
  ["A01 Broken Access Control", "2 and 3"],
  ["A02 Security Misconfiguration", "4"],
  ["A05 Injection", "1"],
  ["A10 Mishandling of Exceptional Conditions", "4"],
]
```

```panel
kind = "flow"
title = "What the driver sends"
caption = "In PostgreSQL it is literal: two driver messages."
steps = [
  "Parse with $1, $2",
  "Bind the values",
  "Execute",
]
```

## Injection.java

```java
import java.util.*;

public class Injection {
    record Order(int id, String owner, String status) {}
    static List<Order> table = List.of(
        new Order(1, "ana", "PAID"),
        new Order(2, "bia", "PAID"));

    static String concatenated(String status) {
        return "owner = 'ana' AND status = '" + status + "'";
    }

    // OR outside the quotes is code, not data
    static int orsInCode(String sql) {
        boolean text = false;
        int n = 0;
        for (int i = 0; i < sql.length(); i++) {
            if (sql.charAt(i) == '\'') text = !text;
            else if (!text && sql.startsWith(" OR ", i))
                n++;
        }
        return n;
    }

    // bind: the statement is fixed, the value comes separately
    static List<Integer> bind(String owner, String status) {
        return table.stream()
            .filter(p -> p.owner().equals(owner)
                && p.status().equals(status))
            .map(Order::id).toList();
    }

    public static void main(String[] a) {
        for (String status : List.of("PAID",
                "PAID' OR '1'='1")) {
            String sql = concatenated(status);
            System.out.println("status = " + status);
            System.out.println("  concat: " + sql);
            System.out.println("    OR became code: "
                + orsInCode(sql));
            System.out.println("  bind:   owner = ? AND"
                + " status = ? → rows " + bind("ana", status));
        }
    }
}
```

```output
status = PAID
  concat: owner = 'ana' AND status = 'PAID'
    OR became code: 0
  bind:   owner = ? AND status = ? → rows [1]
status = PAID' OR '1'='1
  concat: owner = 'ana' AND status = 'PAID' OR '1'='1'
    OR became code: 1
  bind:   owner = ? AND status = ? → rows []
```

```notes
10 = "The user's text goes into the middle of the statement."
28 = "The statement is fixed, the value travels separately."
```

```python name=injection.py
from dataclasses import dataclass


@dataclass
class Order:
    id: int
    owner: str
    status: str


table = [Order(1, "ana", "PAID"), Order(2, "bia", "PAID")]


def concatenated(status: str) -> str:
    return f"owner = 'ana' AND status = '{status}'"


# OR outside the quotes is code, not data
def ors_in_code(sql: str) -> int:
    text, n = False, 0
    for i, char in enumerate(sql):
        if char == "'":
            text = not text
        elif not text and sql.startswith(" OR ", i):
            n += 1
    return n


# bind: the statement is fixed, the value comes separately
def bind(owner: str, status: str) -> list[int]:
    return [o.id for o in table
            if o.owner == owner and o.status == status]


for status in ["PAID", "PAID' OR '1'='1"]:
    sql = concatenated(status)
    print("status =", status)
    print("  concat:", sql)
    print("    OR became code:", ors_in_code(sql))
    print("  bind:   owner = ? AND status = ? → rows",
          bind("ana", status))
```

```output
status = PAID
  concat: owner = 'ana' AND status = 'PAID'
    OR became code: 0
  bind:   owner = ? AND status = ? → rows [1]
status = PAID' OR '1'='1
  concat: owner = 'ana' AND status = 'PAID' OR '1'='1'
    OR became code: 1
  bind:   owner = ? AND status = ? → rows []
```

```notes
15 = "The user's text goes into the middle of the statement."
31 = "The statement is fixed, the value travels separately."
```

```go name=injection.go
package main

import (
	"fmt"
	"strings"
)

type Order struct {
	id            int
	owner, status string
}

var table = []Order{{1, "ana", "PAID"}, {2, "bia", "PAID"}}

func concatenated(status string) string {
	return "owner = 'ana' AND status = '" + status + "'"
}

// OR outside the quotes is code, not data
func orsInCode(sql string) int {
	text, n := false, 0
	for i := range len(sql) {
		if sql[i] == '\'' {
			text = !text
		} else if !text && strings.HasPrefix(sql[i:], " OR ") {
			n++
		}
	}
	return n
}

// bind: the statement is fixed, the value comes separately
func bind(owner, status string) []int {
	var ids []int
	for _, p := range table {
		if p.owner == owner && p.status == status {
			ids = append(ids, p.id)
		}
	}
	return ids
}

func main() {
	for _, status := range []string{"PAID", "PAID' OR '1'='1"} {
		sql := concatenated(status)
		fmt.Println("status =", status)
		fmt.Println("  concat:", sql)
		fmt.Println("    OR became code:", orsInCode(sql))
		fmt.Println("  bind:   owner = ? AND status = ? → rows",
			bind("ana", status))
	}
}
```

```output
status = PAID
  concat: owner = 'ana' AND status = 'PAID'
    OR became code: 0
  bind:   owner = ? AND status = ? → rows [1]
status = PAID' OR '1'='1
  concat: owner = 'ana' AND status = 'PAID' OR '1'='1'
    OR became code: 1
  bind:   owner = ? AND status = ? → rows []
```

```notes
16 = "The user's text goes into the middle of the statement."
36 = "The statement is fixed, the value travels separately."
```

```typescript name=injection.ts
type Order = { id: number; owner: string; status: string };
const table: Order[] = [
  { id: 1, owner: "ana", status: "PAID" },
  { id: 2, owner: "bia", status: "PAID" },
];

const concatenated = (status: string): string =>
  "owner = 'ana' AND status = '" + status + "'";

// OR outside the quotes is code, not data
function orsInCode(sql: string): number {
  let text = false;
  let n = 0;
  for (let i = 0; i < sql.length; i++) {
    if (sql[i] === "'") text = !text;
    else if (!text && sql.startsWith(" OR ", i)) n++;
  }
  return n;
}

// bind: the statement is fixed, the value comes separately
const bind = (owner: string, status: string): number[] =>
  table
    .filter((p) => p.owner === owner && p.status === status)
    .map((p) => p.id);

for (const status of ["PAID", "PAID' OR '1'='1"]) {
  const sql = concatenated(status);
  console.log("status =", status);
  console.log("  concat:", sql);
  console.log("    OR became code:", orsInCode(sql));
  console.log("  bind:   owner = ? AND status = ? → rows",
    JSON.stringify(bind("ana", status)));
}
```

```output
status = PAID
  concat: owner = 'ana' AND status = 'PAID'
    OR became code: 0
  bind:   owner = ? AND status = ? → rows [1]
status = PAID' OR '1'='1
  concat: owner = 'ana' AND status = 'PAID' OR '1'='1'
    OR became code: 1
  bind:   owner = ? AND status = ? → rows []
```

```notes
8 = "The user's text goes into the middle of the statement."
22 = "The statement is fixed, the value travels separately."
```

```kotlin name=injection.kt
data class Order(
    val id: Int, val owner: String, val status: String)

val table = listOf(
    Order(1, "ana", "PAID"),
    Order(2, "bia", "PAID"))

fun concatenated(status: String) =
    "owner = 'ana' AND status = '$status'"

// OR outside the quotes is code, not data
fun orsInCode(sql: String): Int {
    var text = false
    var n = 0
    for (i in sql.indices) {
        if (sql[i] == '\'') text = !text
        else if (!text && sql.startsWith(" OR ", i)) n++
    }
    return n
}

// bind: the statement is fixed, the value comes separately
fun bind(owner: String, status: String): List<Int> =
    table.filter { it.owner == owner && it.status == status }
        .map { it.id }

fun main() {
    for (status in listOf("PAID", "PAID' OR '1'='1")) {
        val sql = concatenated(status)
        println("status = $status")
        println("  concat: $sql")
        println("    OR became code: ${orsInCode(sql)}")
        println("  bind:   owner = ? AND status = ?" +
            " → rows ${bind("ana", status)}")
    }
}
```

```output
status = PAID
  concat: owner = 'ana' AND status = 'PAID'
    OR became code: 0
  bind:   owner = ? AND status = ? → rows [1]
status = PAID' OR '1'='1
  concat: owner = 'ana' AND status = 'PAID' OR '1'='1'
    OR became code: 1
  bind:   owner = ? AND status = ? → rows []
```

```notes
9 = "The user's text goes into the middle of the statement."
23 = "The statement is fixed, the value travels separately."
```

```panel
kind = "text"
title = "The first sign"
lines = [
  "The input `PAID'` alone gives a syntax error, and that is the first sign the attacker looks for. That is why `include-message: never` (ch. 4).",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# Authenticating is not authorizing

- The token says who the user is. Whose the object is is a rule of my domain: Spring Security doesn't know it.
- The owner goes in the WHERE (findByIdAndCustomerId), with the customer taken from the token.
- For what isn't yours, 404, the same as an id that doesn't exist. UUID is obfuscation, not a fix.
- The proof is a test where Ana asks for Bia's resource and expects 404.

## ideia.md

```md
# Authenticating is not authorizing
- At the bus station's luggage lockers, ticket 37 opens locker 37. Whoever guesses 38 and walks off with someone else's bag is the **IDOR** (Insecure Direct Object Reference).
- **Authenticating** is knowing who someone is. **Authorizing** is knowing whose the object is: a domain rule, which Spring Security doesn't know.
- The owner goes in the WHERE, taken from the token. For what isn't yours, **404**, the same as a nonexistent id: a 403 confirms the id exists.
- UUID (Universally Unique Identifier) doesn't fix it: it is obfuscation, and it leaks in logs, emails and links.
```

```panel
kind = "table"
title = "Ana asks for 1001, 1002 and 9999"
caption = "Only the owner in the WHERE hides 1002 from Ana. A 403 gives away that the id exists."
header = ["Order", "findById", "Owner in the WHERE", "403 if not the owner"]
rows = [
  ["1001 (Ana's)", "200", "200", "200"],
  ["1002 (Bia's)", "200, leaked", "404", "403"],
  ["9999 (doesn't exist)", "404", "404", "404"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## OwnerInWhere.java

```java
import java.util.*;

public class OwnerInWhere {
    record Order(long id, String owner, String amount) {}

    static final Map<Long, Order> DATABASE = Map.of(
        1001L, new Order(1001, "ana", "120.00"),
        1002L, new Order(1002, "bia", "980.00"));

    // authenticated, so reads any id: IDOR
    static Optional<Order> unchecked(
            String user, long id) {
        return Optional.ofNullable(DATABASE.get(id));
    }

    // the owner is part of the query
    static Optional<Order> ofOwner(
            String user, long id) {
        return Optional.ofNullable(DATABASE.get(id))
            .filter(p -> p.owner().equals(user));
    }

    public static void main(String[] a) {
        for (long id : List.of(1001L, 1002L, 9999L)) {
            String without = unchecked("ana", id)
                .map(p -> "200 " + p.owner())
                .orElse("404");
            String with = ofOwner("ana", id)
                .map(p -> "200 " + p.owner())
                .orElse("404");
            System.out.println("id " + id
                + " | without: " + without + " | owner: " + with);
        }
    }
}
```

```output
id 1001 | without: 200 ana | owner: 200 ana
id 1002 | without: 200 bia | owner: 404
id 9999 | without: 404 | owner: 404
```

```notes
20 = "In Spring, this is findByIdAndCustomerId: the database doesn't even return the row."
```

```python name=owner_in_where.py
from dataclasses import dataclass


@dataclass
class Order:
    id: int
    owner: str
    amount: str


DATABASE = {
    1001: Order(1001, "ana", "120.00"),
    1002: Order(1002, "bia", "980.00"),
}


# authenticated, so reads any id: IDOR
def unchecked(user: str, order_id: int) -> Order | None:
    return DATABASE.get(order_id)


# the owner is part of the query
def of_owner(user: str, order_id: int) -> Order | None:
    order = DATABASE.get(order_id)
    return order if order and order.owner == user else None


def answer(order: Order | None) -> str:
    return f"200 {order.owner}" if order else "404"


for i in [1001, 1002, 9999]:
    print(f"id {i} | without: {answer(unchecked('ana', i))}"
          f" | owner: {answer(of_owner('ana', i))}")
```

```output
id 1001 | without: 200 ana | owner: 200 ana
id 1002 | without: 200 bia | owner: 404
id 9999 | without: 404 | owner: 404
```

```notes
24 = "With SQLAlchemy, this is `where(Order.id == order_id, Order.customer_id == user_id)`: the database doesn't even return the row."
```

```go name=owner_in_where.go
package main

import "fmt"

type Order struct {
	id            int64
	owner, amount string
}

var database = map[int64]Order{
	1001: {1001, "ana", "120.00"},
	1002: {1002, "bia", "980.00"},
}

// authenticated, so reads any id: IDOR
func unchecked(user string, id int64) (Order, bool) {
	p, ok := database[id]
	return p, ok
}

// the owner is part of the query
func ofOwner(user string, id int64) (Order, bool) {
	p, ok := database[id]
	if !ok || p.owner != user {
		return Order{}, false
	}
	return p, true
}

func answer(p Order, ok bool) string {
	if !ok {
		return "404"
	}
	return "200 " + p.owner
}

func main() {
	for _, id := range []int64{1001, 1002, 9999} {
		without := answer(unchecked("ana", id))
		with := answer(ofOwner("ana", id))
		fmt.Println("id", id, "| without:", without,
			"| owner:", with)
	}
}
```

```output
id 1001 | without: 200 ana | owner: 200 ana
id 1002 | without: 200 bia | owner: 404
id 9999 | without: 404 | owner: 404
```

```notes
24 = "With database/sql, this is WHERE id = $1 AND customer_id = $2: the database doesn't even return the row."
```

```typescript name=owner-in-where.ts
type Order = { id: number; owner: string; amount: string };

const database = new Map<number, Order>([
  [1001, { id: 1001, owner: "ana", amount: "120.00" }],
  [1002, { id: 1002, owner: "bia", amount: "980.00" }],
]);

// authenticated, so reads any id: IDOR
const unchecked = (user: string, id: number) =>
  database.get(id);

// the owner is part of the query
function ofOwner(user: string, id: number) {
  const p = database.get(id);
  return p?.owner === user ? p : undefined;
}

const answer = (p: Order | undefined): string =>
  p ? `200 ${p.owner}` : "404";

for (const id of [1001, 1002, 9999]) {
  const without = answer(unchecked("ana", id));
  const withOwner = answer(ofOwner("ana", id));
  console.log("id", id, "| without:", without, "| owner:", withOwner);
}
```

```output
id 1001 | without: 200 ana | owner: 200 ana
id 1002 | without: 200 bia | owner: 404
id 9999 | without: 404 | owner: 404
```

```notes
15 = "With `pg`, this is `WHERE id = $1 AND customer_id = $2`: the database doesn't even return the row."
```

```kotlin name=owner_in_where.kt
data class Order(
    val id: Long, val owner: String, val amount: String)

val database = mapOf(
    1001L to Order(1001, "ana", "120.00"),
    1002L to Order(1002, "bia", "980.00"))

// authenticated, so reads any id: IDOR
fun unchecked(user: String, id: Long): Order? = database[id]

// the owner is part of the query
fun ofOwner(user: String, id: Long): Order? =
    database[id]?.takeIf { it.owner == user }

fun answer(order: Order?) =
    order?.let { "200 ${it.owner}" } ?: "404"

fun main() {
    for (id in listOf(1001L, 1002L, 9999L)) {
        val without = answer(unchecked("ana", id))
        val with = answer(ofOwner("ana", id))
        println("id $id | without: $without | owner: $with")
    }
}
```

```output
id 1001 | without: 200 ana | owner: 200 ana
id 1002 | without: 200 bia | owner: 404
id 9999 | without: 404 | owner: 404
```

```notes
13 = "In Spring Data: findByIdAndCustomerId."
```

```panel
kind = "list"
track = "java"
title = "In Spring, in three steps"
items = [
  "`Long.valueOf(jwt.getSubject())`: the customer comes from the token",
  "`findByIdAndCustomerId(id, customer)`: the owner in the WHERE",
  "`orElseThrow` with NOT_FOUND: 404 for what isn't theirs",
]
```

## incidente-extrato.log

{{quiz:c2-incident-1}}

# The server as a bridge: SSRF

- In SSRF the client chooses the destination, and the server, from inside the network, makes the call: it reaches the database, the Actuator and the cloud's metadata.
- I validate the resolved IP, not the URL text: 2130706433 is 127.0.0.1.
- The defense is in layers: https only, connect to the validated IP, no redirect, no returning the body, and isolated egress with IMDSv2.

## ideia.md

```md
# The server as a bridge
- Webhook, "import image by URL" and link preview are entry doors: the client chooses the destination.
- **SSRF** (Server-Side Request Forgery) is asking the luggage-locker attendant: "fetch that box from the back". He goes, because he is inside.
- The server reaches the database, the Actuator and the cloud's metadata, at address 169.254.169.254, which returns credentials.
- That is why the Top 10:2025 put SSRF inside A01, broken access control.
```

```panel
kind = "flow"
title = "How the credential leaks"
steps = [
  "Merchant registers the URL",
  "Server resolves the host",
  "GET 169.254.169.254/latest/meta-data",
  "Temporary credentials in the delivery log",
]
```

## Webhook.java

```java
import java.net.*;
import java.util.List;

public class Webhook {
    static String validate(String url) {
        URI uri = URI.create(url);
        if (!"https".equals(uri.getScheme()))
            return "REJECTED: https only";
        String host = uri.getHost();
        if (host == null) return "REJECTED: no host";
        try {
            for (InetAddress ip :
                    InetAddress.getAllByName(host)) {
                String m = internal(ip);
                String end = ip.getHostAddress();
                if (m != null) return "REJECTED: "
                    + host + " resolves to " + end
                    + " (" + m + ")";
            }
        } catch (Exception e) {
            return "REJECTED: host does not resolve";
        }
        return "accepted";
    }

    static String internal(InetAddress ip) {
        if (ip.isLoopbackAddress()) return "loopback";
        if (ip.isAnyLocalAddress()) return "0.0.0.0";
        if (ip.isLinkLocalAddress())
            return "link-local, cloud metadata";
        if (ip.isSiteLocalAddress())
            return "private network";
        return null;
    }

    public static void main(String[] a) {
        for (String u : List.of(
            "https://203.0.113.10/webhook/pix", // Pix: Brazil's instant payment system
            "http://169.254.169.254/latest/meta-data",
            "https://169.254.169.254/latest/meta-data",
            "https://localhost:8080/actuator/env",
            "https://2130706433/admin",
            "https://10.0.0.5/internal"))
            System.out.println(u + " → " + validate(u));
    }
}
```

```output
https://203.0.113.10/webhook/pix → accepted
http://169.254.169.254/latest/meta-data → REJECTED: https only
https://169.254.169.254/latest/meta-data → REJECTED: 169.254.169.254 resolves to 169.254.169.254 (link-local, cloud metadata)
https://localhost:8080/actuator/env → REJECTED: localhost resolves to 127.0.0.1 (loopback)
https://2130706433/admin → REJECTED: 2130706433 resolves to 127.0.0.1 (loopback)
https://10.0.0.5/internal → REJECTED: 10.0.0.5 resolves to 10.0.0.5 (private network)
```

```notes
13 = "It resolves before deciding: the rule applies to the IP, not the text."
42 = "A 32-bit number is an IP."
```

```python name=webhook.py
import ipaddress
import socket
from urllib.parse import urlsplit


def internal(ip) -> str | None:
    if ip.version == 6 and ip.ipv4_mapped:
        ip = ip.ipv4_mapped  # ::ffff:127.0.0.1
    if ip.is_loopback:
        return "loopback"
    if ip.is_unspecified:
        return "0.0.0.0"
    if ip.is_link_local:
        return "link-local, cloud metadata"
    if ip.is_private:
        return "private network"
    if not ip.is_global or ip.is_multicast:
        return "not a public address"
    return None


def resolve(host: str) -> list:
    found = socket.getaddrinfo(
        host, None, type=socket.SOCK_STREAM)
    ips = {ipaddress.ip_address(info[4][0]) for info in found}
    return sorted(ips, key=lambda ip: (ip.version, ip.packed))


def validate(url: str) -> str:
    parts = urlsplit(url)
    if parts.scheme != "https":
        return "REJECTED: https only"
    host = parts.hostname
    if host is None:
        return "REJECTED: no host"
    try:
        ips = resolve(host)
    except OSError:
        return "REJECTED: host does not resolve"
    for ip in ips:
        if reason := internal(ip):
            return (f"REJECTED: {host} resolves to {ip} "
                    f"({reason})")
    return "accepted"


for url in [
    "https://1.1.1.1/webhook/pix",  # Pix: Brazil's instant payment system
    "http://169.254.169.254/latest/meta-data",
    "https://169.254.169.254/latest/meta-data",
    "https://localhost:8080/actuator/env",
    "https://2130706433/admin",
    "https://10.0.0.5/internal",
]:
    print(url, "→", validate(url))
```

```output
https://1.1.1.1/webhook/pix → accepted
http://169.254.169.254/latest/meta-data → REJECTED: https only
https://169.254.169.254/latest/meta-data → REJECTED: 169.254.169.254 resolves to 169.254.169.254 (link-local, cloud metadata)
https://localhost:8080/actuator/env → REJECTED: localhost resolves to 127.0.0.1 (loopback)
https://2130706433/admin → REJECTED: 2130706433 resolves to 127.0.0.1 (loopback)
https://10.0.0.5/internal → REJECTED: 10.0.0.5 resolves to 10.0.0.5 (private network)
```

```notes
23 = "It resolves before deciding: the rule applies to the IP, not the text."
15 = "`is_private` covers 10/8, 172.16/12, 192.168/16 and other reserved ranges."
52 = "A 32-bit number is an IP. This code only validates: a client that resolves again may get another IP."
```

```go name=webhook.go
package main

import (
	"context"
	"fmt"
	"net"
	"net/netip"
	"net/url"
	"slices"
)

// Go's own resolver, the same on every system
var resolver = &net.Resolver{PreferGo: true}

func validate(address string) string {
	u, err := url.Parse(address)
	if err != nil || u.Scheme != "https" {
		return "REJECTED: https only"
	}
	host := u.Hostname()
	if host == "" {
		return "REJECTED: no host"
	}
	ips, err := resolver.LookupNetIP(
		context.Background(), "ip", host)
	if err != nil {
		return "REJECTED: host does not resolve"
	}
	slices.SortFunc(ips, func(a, b netip.Addr) int {
		return a.Unmap().Compare(b.Unmap()) // IPv4 first
	})
	for _, ip := range ips {
		ip = ip.Unmap()
		if m := internal(ip); m != "" {
			return fmt.Sprintf("REJECTED: %s resolves to %s (%s)",
				host, ip, m)
		}
	}
	return "accepted"
}

func internal(ip netip.Addr) string {
	switch {
	case ip.IsLoopback():
		return "loopback"
	case ip.IsUnspecified():
		return "0.0.0.0"
	case ip.IsLinkLocalUnicast():
		return "link-local, cloud metadata"
	case ip.IsPrivate():
		return "private network"
	}
	return ""
}

func main() {
	for _, u := range []string{
		"https://203.0.113.10/webhook/pix", // Pix: Brazil's instant payment system
		"http://169.254.169.254/latest/meta-data",
		"https://169.254.169.254/latest/meta-data",
		"https://localhost:8080/actuator/env",
		"https://2130706433/admin",
		"https://10.0.0.5/internal",
	} {
		fmt.Println(u, "→", validate(u))
	}
}
```

```output
https://203.0.113.10/webhook/pix → accepted
http://169.254.169.254/latest/meta-data → REJECTED: https only
https://169.254.169.254/latest/meta-data → REJECTED: 169.254.169.254 resolves to 169.254.169.254 (link-local, cloud metadata)
https://localhost:8080/actuator/env → REJECTED: localhost resolves to 127.0.0.1 (loopback)
https://2130706433/admin → REJECTED: host does not resolve
https://10.0.0.5/internal → REJECTED: 10.0.0.5 resolves to 10.0.0.5 (private network)
```

```notes
24 = "It resolves before deciding: the rule applies to the IP, not the text."
62 = "Go's resolver rejects a digits-only name; the system's getaddrinfo reads 127.0.0.1. This code only validates: a client that resolves again may get another IP."
```

```typescript name=webhook.ts
import { lookup } from "node:dns/promises";
import { BlockList } from "node:net";

const rules: [string, BlockList][] = [];

function rule(name: string, ...networks: string[]): void {
  const list = new BlockList();
  for (const network of networks) {
    const [ip, prefix] = network.split("/");
    list.addSubnet(ip, Number(prefix),
      ip.includes(":") ? "ipv6" : "ipv4");
  }
  rules.push([name, list]);
}

rule("loopback", "127.0.0.0/8", "::1/128");
rule("0.0.0.0", "0.0.0.0/8", "::/128");
rule("link-local, cloud metadata",
  "169.254.0.0/16", "fe80::/10");
rule("private network", "10.0.0.0/8", "172.16.0.0/12",
  "192.168.0.0/16", "fc00::/7");

async function validate(input: string): Promise<string> {
  const u = URL.parse(input);
  if (u?.protocol !== "https:") return "REJECTED: https only";
  // IPv6 comes inside brackets
  const host = u.hostname.replace(/^\[|\]$/g, "");
  const ips = await lookup(host,
    { all: true, order: "ipv4first" }).catch(() => []);
  if (ips.length === 0) return "REJECTED: host does not resolve";
  for (const { address, family } of ips) {
    const type = family === 6 ? "ipv6" : "ipv4";
    for (const [name, list] of rules)
      if (list.check(address, type))
        return `REJECTED: ${host} resolves to `
          + `${address} (${name})`;
  }
  return "accepted";
}

for (const u of [
  "https://203.0.113.10/webhook/pix", // Pix: Brazil's instant payment system
  "http://169.254.169.254/latest/meta-data",
  "https://169.254.169.254/latest/meta-data",
  "https://localhost:8080/actuator/env",
  "https://2130706433/admin",
  "https://10.0.0.5/internal",
])
  console.log(u, "→", await validate(u));
```

```output
https://203.0.113.10/webhook/pix → accepted
http://169.254.169.254/latest/meta-data → REJECTED: https only
https://169.254.169.254/latest/meta-data → REJECTED: 169.254.169.254 resolves to 169.254.169.254 (link-local, cloud metadata)
https://localhost:8080/actuator/env → REJECTED: localhost resolves to 127.0.0.1 (loopback)
https://2130706433/admin → REJECTED: 127.0.0.1 resolves to 127.0.0.1 (loopback)
https://10.0.0.5/internal → REJECTED: 10.0.0.5 resolves to 10.0.0.5 (private network)
```

```notes
28 = "Resolve before deciding. This code only validates: a client that resolves again may get another IP."
46 = "`new URL` already turns the 32-bit number into 127.0.0.1, before any lookup."
```

```kotlin name=webhook.kt
import java.net.InetAddress
import java.net.URI

fun validate(url: String): String {
    val uri = URI.create(url)
    if (uri.scheme != "https") return "REJECTED: https only"
    val host = uri.host ?: return "REJECTED: no host"
    val ips = runCatching { InetAddress.getAllByName(host) }
        .getOrElse { return "REJECTED: host does not resolve" }
    for (ip in ips) {
        val reason = internal(ip) ?: continue
        return "REJECTED: $host resolves to " +
            "${ip.hostAddress} ($reason)"
    }
    return "accepted"
}

fun internal(ip: InetAddress): String? = when {
    ip.isLoopbackAddress -> "loopback"
    ip.isAnyLocalAddress -> "0.0.0.0"
    ip.isLinkLocalAddress -> "link-local, cloud metadata"
    ip.isSiteLocalAddress -> "private network"
    else -> null
}

fun main() {
    listOf(
        "https://203.0.113.10/webhook/pix", // Pix: Brazil's instant payment system
        "http://169.254.169.254/latest/meta-data",
        "https://169.254.169.254/latest/meta-data",
        "https://localhost:8080/actuator/env",
        "https://2130706433/admin",
        "https://10.0.0.5/internal",
    ).forEach { println("$it → ${validate(it)}") }
}
```

```output
https://203.0.113.10/webhook/pix → accepted
http://169.254.169.254/latest/meta-data → REJECTED: https only
https://169.254.169.254/latest/meta-data → REJECTED: 169.254.169.254 resolves to 169.254.169.254 (link-local, cloud metadata)
https://localhost:8080/actuator/env → REJECTED: localhost resolves to 127.0.0.1 (loopback)
https://2130706433/admin → REJECTED: 2130706433 resolves to 127.0.0.1 (loopback)
https://10.0.0.5/internal → REJECTED: 10.0.0.5 resolves to 10.0.0.5 (private network)
```

```notes
8 = "It resolves before deciding: the rule applies to the IP, not the text."
32 = "A 32-bit number is an IP."
```

```panel
kind = "list"
title = "What validation alone doesn't catch"
items = [
  "**DNS rebinding**: DNS (Domain Name System) can answer a different IP the 2nd time. Connect to the validated IP.",
  "**Redirect** 302 to the internal one: turn off following.",
  "**Body echo**: never return the response to the merchant.",
]
```

## incidente-webhook.log

{{quiz:c3-incident-1}}

# Closed by default

- Spring Boot 3's default is safe. The risk is switching something on to debug and forgetting it.
- Actuator on a management port outside the load balancer, with an explicit list. The heapdump hands over what is in memory.
- The secret comes from the vault at runtime. The database user only does DML, and the container runs without root.
- If the security check fails, the code denies: a catch that returns true fails open.

## ideia.md

```md
# Closed by default
- A house with a vault lock and the key under the doormat: the lock doesn't help.
- Spring Boot 3's default is safe. The risk is whoever switches something on to debug and forgets it. Misconfiguration rose to **A02** in 2025.
- Three habits: **hardening** (only what is needed exposed), **secrets** (from the vault, never from Git) and **least privilege**.
- Fail **closed**: if the check breaks, the code denies. Failing open is **A10**.
```

```notes
4 = "In the Actuator, hardening is an explicit list of endpoints on a management port the load balancer doesn't publish."
```

```panel
kind = "table"
track = "java"
title = "Boot 3 default and the risk when changing it"
header = ["Property", "Default", "When changed"]
rows = [
  ["`management.endpoints.web.exposure.include`", "only `health`", "`\"*\"` exposes env, heapdump and loggers"],
  ["`server.error.include-stacktrace`", "`never`", "`always` gives away classes and lines"],
  ["`server.error.include-message`", "`never`", "`always` shows the database error"],
  ["`spring.h2.console.enabled`", "`false`", "database console open on the web"],
]
```

## incidente-actuator.log

{{quiz:c4-incident-1}}

## application-prod.yml

```yaml
# Actuator on a port that doesn't go out to the internet; only what is needed exposed.
management:
  server:
    port: 9090
  endpoints:
    web:
      exposure:
        include: health,info,prometheus
  endpoint:
    health:
      show-details: when-authorized

server:
  error:
    include-stacktrace: never
    include-message: never

spring:
  datasource:
    url: jdbc:postgresql://db:5432/orders
    username: app_orders
    password: ${DB_PASSWORD}   # injected by the orchestrator from the vault; never in Git
```

```notes
4 = "A port the load balancer doesn't publish."
8 = "A list, never \"*\"."
21 = "DML only: DROP fails with \"must be owner of table\"."
22 = "Injected by the orchestrator from the vault."
```

```panel
kind = "list"
title = "Outside the YAML"
items = [
  "`USER 10001` on an image with only the JRE (Java Runtime Environment): no root.",
  "The migrator owns the schema. `app_orders` only has a DML GRANT.",
  "A password in a Dockerfile `ENV` stays baked into the image, and in Git it stays forever: it arrives at runtime.",
]
```

# Going deeper: what the interviewer digs into

- For a JSON API, the useful checklist is the API Security Top 10: BOLA is the IDOR, mass assignment is API3.
- Deserialization: the data never chooses the class. With Id.CLASS, the JSON names any class on the classpath, even one that runs code when built (a gadget). I use Id.NAME with closed subtypes.
- An SBOM per build answers "who uses the vulnerable version?" in one query. Structured logging prevents forged lines.

## incidente-mass-assignment.log

{{quiz:c5-incident-1}}

## armadilha.java

{{quiz:c5-trap-1}}

## ideia.md

```md
# Supply chain and logs
- One CycloneDX **SBOM** (Software Bill of Materials) per build, indexed in a central place. In Boot 3.3 the Actuator serves the `sbom` endpoint. Scanner in CI (Continuous Integration).
- Dependency confusion: the public package with the same name and a higher version wins. Defenses: internal repository, pinned version with checksum, signature.
- Logs lie too: CR (Carriage Return) and LF (Line Feed) in the input forge lines. Structured logging in JSON (JavaScript Object Notation) escapes them: `logging.structured.format.console`, in Boot 3.4.
```

```panel
kind = "table"
title = "What changed from 2021 to 2025"
caption = "Nobody asks for the memorized list, they ask for the trend."
header = ["Category", "Change"]
rows = [
  ["A01", "still 1st and absorbed SSRF"],
  ["A02", "misconfiguration rose"],
  ["A03", "supply chain, new"],
  ["A05", "injection fell"],
  ["A10", "exceptional conditions, new"],
]
```
