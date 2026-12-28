+++
title = "GDPR and personal data"
npc = "Notary Leocádia"
hello = [
  "Quiet, please. In the Archive I keep the records of every citizen.",
  "Every scroll has a reason and a deadline. Deadline passed, the name comes off it.",
]
after = "Name swapped for a mark, deadline met, key burned. The Archive stays in order."

[techniques.hmac-pseudonym]
name = "HMAC pseudonym in the log"
desc = "Logs and events carry the id or the email's HMAC, computed with a secret key and no token vault, never the data itself; still personal, but it doesn't spread."

[techniques.crypto-shredding]
name = "Burn the data subject's key"
desc = "Encrypt per data subject whatever you can't edit, like a backup; destroying the key erases every copy."

[techniques.anonymize-expired]
name = "Anonymize what expired"
desc = "A job enforces the retention period: it anonymizes the customer and keeps only what the law requires."
+++

# Does it lead to a person?

- Personal data leads to a person, directly or indirectly: even IP, cookie and the internal id.
- A plain email hash is reversed with a list; the HMAC secret holder can get back. Pseudonymized is still personal.
- The data controller decides and answers; the processor acts for it, under contract. Selling to the EU means being subject.

## ideia.md

```md
# Does it lead to a person?
- **Personal data** leads to a person, directly or indirectly: name, email, CPF (Brazil's taxpayer ID), IP, cookie and the internal id linked to the name.
- **Pseudonymized** is still personal: the plain hash (SHA, Secure Hash Algorithm) of an email is reversed with a list of emails. The HMAC (Hash-based Message Authentication Code) comes back for whoever has the secret, and the data controller has it.
- Only truly **anonymized** data leaves the GDPR (General Data Protection Regulation).
- **Sensitive** (art. 9): health, biometrics to identify, religion. Not "dangerous if leaked": a card is personal, not sensitive.
- The **data controller** decides why and how, and answers for it. The **processor** acts for it (cloud, email or log SaaS) and needs a contract (art. 28).
- A Brazilian company selling to people in the EU (European Union) is subject. Brazil's LGPD (General Data Protection Law) follows nearly the same ideas.
```

```notes
3 = "Recital 26: what counts is what is reasonable for reaching the person. Email or secret holders have the means."
4 = "A small aggregate re-identifies: sales per neighborhood with 1 customer point to them."
```

```panel
kind = "table"
title = "Classify the registration"
caption = "Biometrics is only sensitive when processed to identify."
header = ["Field", "Class"]
rows = [
  ["name", "personal"],
  ["IP", "personal"],
  ["internal id (linked to the name)", "personal"],
  ["email hash", "personal (pseudonym)"],
  ["dietary restriction", "sensitive (hints at health or religion)"],
  ["selfie with face recognition", "sensitive (biometrics)"],
  ["the same selfie as a profile photo", "personal"],
  ["last 4 digits of the card", "personal"],
  ["sales per neighborhood", "not personal, if the group is large"],
]
```

## Pseudonym.java

```java
import java.security.MessageDigest;
import java.util.*;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

public class Pseudonym {
    static String sha256(String email) throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(email.getBytes());
        return HexFormat.of().formatHex(h, 0, 5);
    }

    // same email, same token; without the secret,
    // you can't get back to the email. Still personal.
    static String pseudonym(String email, String s)
            throws Exception {
        Mac mac = Mac.getInstance("HmacSHA256");
        mac.init(new SecretKeySpec(s.getBytes(),
            "HmacSHA256"));
        byte[] h = mac.doFinal(
            email.toLowerCase().getBytes());
        return "usr_" + HexFormat.of()
            .formatHex(h, 0, 5);
    }

    public static void main(String[] a)
            throws Exception {
        var known = List.of("bia@example.com",
            "ana@example.com", "caio@example.com");
        String vault = "secret-in-vault";

        String h = sha256("ana@example.com");
        for (String e : known)
            if (sha256(e).equals(h))
                System.out.println(
                    "sha256: re-identified " + e);

        String t = pseudonym("ana@example.com", vault);
        String found = "none";
        for (String e : known)
            if (pseudonym(e, "guess").equals(t))
                found = e;
        System.out.println(
            "hmac without secret: " + found);
        boolean same = t.equals(
            pseudonym("ANA@example.com", vault));
        System.out.println("hmac: " + t
            + (same ? " (same token)" : ""));
    }
}
```

```output
sha256: re-identified ana@example.com
hmac without secret: none
hmac: usr_aa94d3de92 (same token)
```

```notes
8 = "Without a secret, anyone with a list of emails recomputes each hash and finds the person."
17 = "HMAC reduces the risk, it doesn't take you out of the GDPR: the data controller has the secret and links the token to the data subject."
41 = "Without the secret, no email on the list matches. ANA@ and ana@ give the same token."
```

```python name=pseudonym.py
import hmac
from hashlib import sha256


def digest(email: str) -> str:
    return sha256(email.encode()).hexdigest()[:10]


# same email, same token; without the secret,
# you can't get back to the email. Still personal.
def pseudonym(email: str, secret: str) -> str:
    mac = hmac.new(secret.encode(),
                   email.lower().encode(), sha256)
    return "usr_" + mac.hexdigest()[:10]


known = ["bia@example.com", "ana@example.com",
         "caio@example.com"]
vault = "secret-in-vault"

h = digest("ana@example.com")
for e in known:
    if digest(e) == h:
        print("sha256: re-identified", e)

t = pseudonym("ana@example.com", vault)
found = next((e for e in known
              if pseudonym(e, "guess") == t), "none")
print("hmac without secret:", found)
same = t == pseudonym("ANA@example.com", vault)
print("hmac:", t + (" (same token)" if same else ""))
```

```output
sha256: re-identified ana@example.com
hmac without secret: none
hmac: usr_aa94d3de92 (same token)
```

```notes
6 = "Without a secret, anyone with a list of emails recomputes each hash and finds the person."
12 = "HMAC reduces the risk, it doesn't take you out of the GDPR: the data controller has the secret and links the token to the data subject."
30 = "Without the secret, no email on the list matches. ANA@ and ana@ give the same token."
```

```go name=pseudonym.go
package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"strings"
)

func sha(email string) string {
	h := sha256.Sum256([]byte(email))
	return hex.EncodeToString(h[:5])
}

// same email, same token; without the secret,
// you can't get back to the email. Still personal.
func pseudonym(email, s string) string {
	mac := hmac.New(sha256.New, []byte(s))
	mac.Write([]byte(strings.ToLower(email)))
	return "usr_" + hex.EncodeToString(mac.Sum(nil)[:5])
}

func main() {
	known := []string{"bia@example.com",
		"ana@example.com", "caio@example.com"}
	vault := "secret-in-vault"

	h := sha("ana@example.com")
	for _, e := range known {
		if sha(e) == h {
			fmt.Println("sha256: re-identified", e)
		}
	}

	t := pseudonym("ana@example.com", vault)
	found := "none"
	for _, e := range known {
		if pseudonym(e, "guess") == t {
			found = e
		}
	}
	fmt.Println("hmac without secret:", found)
	same := ""
	if pseudonym("ANA@example.com", vault) == t {
		same = " (same token)"
	}
	fmt.Println("hmac: " + t + same)
}
```

```output
sha256: re-identified ana@example.com
hmac without secret: none
hmac: usr_aa94d3de92 (same token)
```

```notes
12 = "Without a secret, anyone with a list of emails recomputes each hash and finds the person."
19 = "HMAC reduces the risk, it doesn't take you out of the GDPR: the data controller has the secret and links the token to the data subject."
45 = "Without the secret, no email on the list matches. ANA@ and ana@ give the same token."
```

```typescript name=pseudonym.ts
import { createHash, createHmac } from "node:crypto";

const sha = (email: string): string =>
  createHash("sha256").update(email).digest("hex").slice(0, 10);

// same email, same token; without the secret,
// you can't get back to the email. Still personal.
const pseudonym = (email: string, s: string): string =>
  "usr_" + createHmac("sha256", s)
    .update(email.toLowerCase())
    .digest("hex").slice(0, 10);

const known = ["bia@example.com",
  "ana@example.com", "caio@example.com"];
const vault = "secret-in-vault";

const h = sha("ana@example.com");
for (const e of known)
  if (sha(e) === h) console.log("sha256: re-identified", e);

const t = pseudonym("ana@example.com", vault);
const found = known.find(
  (e) => pseudonym(e, "guess") === t) ?? "none";
console.log("hmac without secret:", found);
const same = pseudonym("ANA@example.com", vault) === t
  ? " (same token)" : "";
console.log("hmac: " + t + same);
```

```output
sha256: re-identified ana@example.com
hmac without secret: none
hmac: usr_aa94d3de92 (same token)
```

```notes
17 = "Without a secret, anyone with a list of emails recomputes each hash and finds the person."
21 = "HMAC lowers the risk but doesn't take it out of GDPR: the controller has the secret and links the token to the subject."
22 = "Without the secret, no email on the list matches. ANA@ and ana@ give the same token."
```

```kotlin name=pseudonym.kt
import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

fun sha256(email: String) = MessageDigest.getInstance("SHA-256")
    .digest(email.toByteArray())
    .toHexString().take(10)

// same email, same token; without the secret,
// you can't get back to the email. Still personal.
fun pseudonym(email: String, s: String): String {
    val mac = Mac.getInstance("HmacSHA256")
    mac.init(SecretKeySpec(s.toByteArray(), "HmacSHA256"))
    val h = mac.doFinal(email.lowercase().toByteArray())
    return "usr_" + h.toHexString().take(10)
}

fun main() {
    val known = listOf("bia@example.com",
        "ana@example.com", "caio@example.com")
    val vault = "secret-in-vault"

    val h = sha256("ana@example.com")
    for (e in known)
        if (sha256(e) == h) println("sha256: re-identified $e")

    val t = pseudonym("ana@example.com", vault)
    val found = known.find { pseudonym(it, "guess") == t }
        ?: "none"
    println("hmac without secret: $found")
    val same = t == pseudonym("ANA@example.com", vault)
    println("hmac: $t" + if (same) " (same token)" else "")
}
```

```output
sha256: re-identified ana@example.com
hmac without secret: none
hmac: usr_aa94d3de92 (same token)
```

```notes
5 = "With a list of emails, anyone recomputes the hash."
12 = "Still personal data: the controller has the secret."
28 = "Without the secret, no email on the list matches. ANA@ and ana@ give the same token."
```

```csharp name=Pseudonym.cs
using System.Security.Cryptography;
using System.Text;

string[] known = ["bia@example.com",
    "ana@example.com", "caio@example.com"];
var vault = "secret-in-vault";

var h = Sha("ana@example.com");
foreach (var e in known)
    if (Sha(e) == h)
        Console.WriteLine($"sha256: re-identified {e}");

var t = Pseudonym("ana@example.com", vault);
var found = known.FirstOrDefault(
    e => Pseudonym(e, "guess") == t) ?? "none";
Console.WriteLine($"hmac without secret: {found}");
var same = t == Pseudonym("ANA@example.com", vault);
Console.WriteLine($"hmac: {t}"
    + (same ? " (same token)" : ""));

static string Sha(string email) => Short(
    SHA256.HashData(Encoding.UTF8.GetBytes(email)));

// same email, same token; without the secret,
// you can't get back to the email. Still personal.
static string Pseudonym(string email, string secret) =>
    "usr_" + Short(HMACSHA256.HashData(
        Encoding.UTF8.GetBytes(secret),
        Encoding.UTF8.GetBytes(email.ToLowerInvariant())));

static string Short(byte[] hash) =>
    Convert.ToHexStringLower(hash, 0, 5);
```

```output
sha256: re-identified ana@example.com
hmac without secret: none
hmac: usr_aa94d3de92 (same token)
```

```notes
21 = "With a list of emails, anyone recomputes the hash."
26 = "Still personal data: the controller has the secret."
14 = "Without the secret, no email on the list matches. ANA@ and ana@ give the same token."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Reason, minimum and deadline

- Every processing needs a legal basis; consent is just one, and withdrawing it has to work.
- Minimization: I collect, show and log only what is needed. The log carries the id.
- The GDPR sets no deadlines: each personal column has a documented basis and deadline, and a job that deletes or anonymizes what expired.

## ideia.md

```md
# Reason, minimum and deadline
- Every processing needs one of the **6 legal bases** (art. 6). Consent is just one, and whoever consented can withdraw: the system honors it.
- **Minimization**: collect, show and log only what is needed. The log carries the id; the support screen, the masked CPF.
- **Storage limitation**: the GDPR sets no deadlines. The purpose and other laws, like tax law, set them.
- Each personal column has a documented basis and deadline, and a job that deletes or anonymizes what expired.
- Anonymize the customer and keep the order: the accounting continues, the person leaves.
```

```notes
2 = "Legitimate interest, like anti-fraud with IP, requires a written balancing test."
3 = "A record's `toString()` prints every field: logging the whole object carries the CPF and email along."
```

```panel
kind = "table"
title = "Legal basis and a delivery example"
caption = "Vital interests and public interest are missing: they hardly appear in a private backend."
header = ["Basis", "Example"]
rows = [
  ["Consent", "newsletter and push, as easy to withdraw as it was to give"],
  ["Contract", "address to deliver the order"],
  ["Legal obligation", "invoice, for the deadline set by the tax law"],
  ["Legitimate interest", "anti-fraud with IP, with a balancing test"],
]
```

## Retention.java

```java
import java.time.LocalDate;
import java.util.*;

public class Retention {
    record Order(int id, int customerId, int amount,
                 String address, String phone,
                 LocalDate delivery) {}
    record Customer(int id, String email,
                    LocalDate lastAccess) {}

    public static void main(String[] a) {
        LocalDate today = LocalDate.of(2026, 11, 12);
        var orders = new ArrayList<>(List.of(
            new Order(1, 41, 80, "A Street, 10",
                "1199-0001", LocalDate.of(2026, 11, 1)),
            new Order(2, 42, 55, "B Street, 20",
                "1199-0002", LocalDate.of(2024, 3, 9))));
        var customers = new ArrayList<>(List.of(
            new Customer(41, "ana@example.com",
                LocalDate.of(2026, 10, 1)),
            new Customer(42, "bia@example.com",
                LocalDate.of(2024, 3, 9))));

        int addresses = 0, accounts = 0;
        for (int i = 0; i < orders.size(); i++) {
            Order p = orders.get(i);
            if (p.address() != null && p.delivery()
                    .isBefore(today.minusDays(90))) {
                orders.set(i, new Order(p.id(),
                    p.customerId(), p.amount(),
                    null, null, p.delivery()));
                addresses++;
            }
        }
        for (int i = 0; i < customers.size(); i++) {
            Customer c = customers.get(i);
            if (c.lastAccess()
                    .isBefore(today.minusYears(2))) {
                customers.set(i, new Customer(c.id(),
                    "anon-" + c.id() + "@invalid",
                    c.lastAccess()));
                accounts++;
            }
        }
        System.out.println("retention: " + addresses
            + " address, " + accounts + " account");
        System.out.println("order 2 stays: R$ "
            + orders.get(1).amount() + ", "
            + customers.get(1).email());
    }
}
```

```output
retention: 1 address, 1 account
order 2 stays: R$ 55, anon-42@invalid
```

```notes
28 = "The deadline comes from the retention policy, not from the dev's taste: 90 days after delivery."
38 = "A customer inactive for 2 years becomes anon-42@invalid. The order and the amount stay for accounting."
```

```python name=retention.py
from dataclasses import dataclass, replace
from datetime import date, timedelta


@dataclass(frozen=True)
class Order:
    id: int
    customer_id: int
    amount: int
    address: str | None
    phone: str | None
    delivery: date


@dataclass(frozen=True)
class Customer:
    id: int
    email: str
    last_access: date


today = date(2026, 11, 12)
orders = [
    Order(1, 41, 80, "A Street, 10", "1199-0001",
          date(2026, 11, 1)),
    Order(2, 42, 55, "B Street, 20", "1199-0002",
          date(2024, 3, 9)),
]
customers = [
    Customer(41, "ana@example.com", date(2026, 10, 1)),
    Customer(42, "bia@example.com", date(2024, 3, 9)),
]

addresses = accounts = 0
for i, o in enumerate(orders):
    if o.address and o.delivery < today - timedelta(days=90):
        orders[i] = replace(o, address=None, phone=None)
        addresses += 1
# a Feb 29 "today" would need its own rule here
limit = today.replace(year=today.year - 2)
for i, c in enumerate(customers):
    if c.last_access < limit:
        customers[i] = replace(c, email=f"anon-{c.id}@invalid")
        accounts += 1

print(f"retention: {addresses} address, {accounts} account")
print(f"order 2 stays: R$ {orders[1].amount}, "
      f"{customers[1].email}")
```

```output
retention: 1 address, 1 account
order 2 stays: R$ 55, anon-42@invalid
```

```notes
36 = "The deadline comes from the retention policy, not from the dev's taste: 90 days after delivery."
43 = "A customer inactive for 2 years becomes anon-42@invalid. The order and the amount stay for accounting."
```

```go name=retention.go
package main

import (
	"fmt"
	"time"
)

type Order struct {
	id, customerID, amount int
	address, phone         string
	delivery               time.Time
}

type Customer struct {
	id         int
	email      string
	lastAccess time.Time
}

func day(a int, m time.Month, d int) time.Time {
	return time.Date(a, m, d, 0, 0, 0, 0, time.UTC)
}

func main() {
	today := day(2026, 11, 12)
	orders := []Order{
		{1, 41, 80, "A Street, 10", "1199-0001", day(2026, 11, 1)},
		{2, 42, 55, "B Street, 20", "1199-0002", day(2024, 3, 9)},
	}
	customers := []Customer{
		{41, "ana@example.com", day(2026, 10, 1)},
		{42, "bia@example.com", day(2024, 3, 9)},
	}

	addresses, accounts := 0, 0
	for i := range orders {
		p := &orders[i]
		if p.address != "" &&
			p.delivery.Before(today.AddDate(0, 0, -90)) {
			p.address, p.phone = "", ""
			addresses++
		}
	}
	for i := range customers {
		c := &customers[i]
		if c.lastAccess.Before(today.AddDate(-2, 0, 0)) {
			c.email = fmt.Sprintf("anon-%d@invalid", c.id)
			accounts++
		}
	}
	fmt.Printf("retention: %d address, %d account\n",
		addresses, accounts)
	fmt.Printf("order 2 stays: R$ %d, %s\n",
		orders[1].amount, customers[1].email)
}
```

```output
retention: 1 address, 1 account
order 2 stays: R$ 55, anon-42@invalid
```

```notes
39 = "The retention policy sets the deadline: 90 days."
47 = "After 2 idle years: anon-42@invalid. The order stays."
```

```typescript name=retention.ts
type Order = {
  id: number; customerId: number; amount: number;
  address: string | null; phone: string | null;
  delivery: Date;
};
type Customer = { id: number; email: string; lastAccess: Date };

const today = new Date("2026-11-12");
const orders: Order[] = [
  { id: 1, customerId: 41, amount: 80, address: "A Street, 10",
    phone: "1199-0001", delivery: new Date("2026-11-01") },
  { id: 2, customerId: 42, amount: 55, address: "B Street, 20",
    phone: "1199-0002", delivery: new Date("2024-03-09") },
];
const customers: Customer[] = [
  { id: 41, email: "ana@example.com",
    lastAccess: new Date("2026-10-01") },
  { id: 42, email: "bia@example.com",
    lastAccess: new Date("2024-03-09") },
];

const ninetyDays = new Date(today);
ninetyDays.setUTCDate(ninetyDays.getUTCDate() - 90);
const twoYears = new Date(today);
twoYears.setUTCFullYear(twoYears.getUTCFullYear() - 2);

let addresses = 0;
let accounts = 0;
for (const p of orders) {
  if (p.address !== null && p.delivery < ninetyDays) {
    p.address = null;
    p.phone = null;
    addresses++;
  }
}
for (const c of customers) {
  if (c.lastAccess < twoYears) {
    c.email = `anon-${c.id}@invalid`;
    accounts++;
  }
}
console.log(`retention: ${addresses} address, ${accounts} account`);
console.log(`order 2 stays: R$ ${orders[1].amount}, `
  + customers[1].email);
```

```output
retention: 1 address, 1 account
order 2 stays: R$ 55, anon-42@invalid
```

```notes
23 = "The deadline comes from the retention policy: 90 days."
38 = "Inactive for 2 years becomes anon-42@invalid; the order stays."
```

```kotlin name=retention.kt
import java.time.LocalDate

data class Order(val id: Int, val customerId: Int,
    val amount: Int, val address: String?,
    val phone: String?, val delivery: LocalDate)
data class Customer(val id: Int, val email: String,
    val lastAccess: LocalDate)

fun main() {
    val today = LocalDate.of(2026, 11, 12)
    val orders = mutableListOf(
        Order(1, 41, 80, "A Street, 10", "1199-0001",
            LocalDate.of(2026, 11, 1)),
        Order(2, 42, 55, "B Street, 20", "1199-0002",
            LocalDate.of(2024, 3, 9)))
    val customers = mutableListOf(
        Customer(41, "ana@example.com",
            LocalDate.of(2026, 10, 1)),
        Customer(42, "bia@example.com",
            LocalDate.of(2024, 3, 9)))

    var addresses = 0
    var accounts = 0
    orders.replaceAll { o ->
        if (o.address != null &&
            o.delivery < today.minusDays(90)) {
            addresses++
            o.copy(address = null, phone = null)
        } else o
    }
    customers.replaceAll { c ->
        if (c.lastAccess < today.minusYears(2)) {
            accounts++
            c.copy(email = "anon-${c.id}@invalid")
        } else c
    }
    println("retention: $addresses address, $accounts account")
    println("order 2 stays: R$ ${orders[1].amount}, " +
        customers[1].email)
}
```

```output
retention: 1 address, 1 account
order 2 stays: R$ 55, anon-42@invalid
```

```notes
26 = "The deadline comes from the retention policy, not from the dev's taste: 90 days after delivery."
32 = "A customer inactive for 2 years becomes anon-42@invalid. The order and the amount stay for accounting."
```

```csharp name=Retention.cs
var today = new DateOnly(2026, 11, 12);
List<Order> orders =
[
    new(1, 41, 80, "A Street, 10", "1199-0001",
        new DateOnly(2026, 11, 1)),
    new(2, 42, 55, "B Street, 20", "1199-0002",
        new DateOnly(2024, 3, 9)),
];
List<Customer> customers =
[
    new(41, "ana@example.com", new DateOnly(2026, 10, 1)),
    new(42, "bia@example.com", new DateOnly(2024, 3, 9)),
];

int addresses = 0, accounts = 0;
for (var i = 0; i < orders.Count; i++)
{
    var o = orders[i];
    if (o.Address is not null
        && o.Delivery < today.AddDays(-90))
    {
        orders[i] = o with { Address = null, Phone = null };
        addresses++;
    }
}
for (var i = 0; i < customers.Count; i++)
{
    var c = customers[i];
    if (c.LastAccess < today.AddYears(-2))
    {
        customers[i] = c with { Email = $"anon-{c.Id}@invalid" };
        accounts++;
    }
}

Console.WriteLine(
    $"retention: {addresses} address, {accounts} account");
Console.WriteLine($"order 2 stays: R$ {orders[1].Amount}, "
    + customers[1].Email);

record Order(int Id, int CustomerId, int Amount,
    string? Address, string? Phone, DateOnly Delivery);

record Customer(int Id, string Email, DateOnly LastAccess);
```

```output
retention: 1 address, 1 account
order 2 stays: R$ 55, anon-42@invalid
```

```notes
20 = "The deadline comes from the retention policy, not from the dev's taste: 90 days after delivery."
31 = "A customer inactive for 2 years becomes anon-42@invalid. The order and the amount stay for accounting."
```

```panel
kind = "list"
title = "In Spring Boot"
items = [
  "`@Scheduled(cron = \"0 0 3 * * *\")` on a method of a `@Component`, and `@EnableScheduling` on a `@Configuration`.",
  "Inside `@Transactional`, the policy's SQL (Structured Query Language): `UPDATE orders SET delivery_address = NULL ...`.",
  "The inventory lives in the database: `COMMENT ON COLUMN customers.email IS 'personal; basis: contract; retention: 2 years'`.",
]
```

```panel
kind = "list"
track = "csharp"
title = "In ASP.NET Core"
items = [
  "A `BackgroundService`, registered with `AddHostedService`, runs the policy on each tick of a `PeriodicTimer`. It opens a scope per round to get the `DbContext`.",
  "In EF Core (Entity Framework Core), `ExecuteUpdateAsync` writes the policy as one `UPDATE`, without loading the rows.",
  "`HasComment(\"personal; basis: contract; retention: 2 years\")` on a column takes the inventory to the database, through the migration.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Erase everywhere

- The data subject asks for access, erasure and portability; the answer comes within 1 month.
- The hard part is "everywhere": inventory where the data lives, then delete or anonymize, except what the law requires.
- A backup can't be edited: I reapply the erasures, or destroy the data subject's key.

## ideia.md

```md
# Erasing is finding every copy
- The data subject asks for **access** (a copy), **erasure** and **portability**. The answer comes within 1 month, extendable.
- The hard part is **everywhere**. Start with an inventory of where the data lives.
- Art. 17(3) exception: only what the law requires stays, like the invoice. Never `DELETE` the customer with `ON DELETE CASCADE`.
- Three techniques: **don't spread it** (events and logs carry the id), **pseudonymize** what needs a stable id, **encrypt per data subject** what can't be edited.
- **Crypto-shredding**: destroying the data subject's key leaves every copy unreadable. The key lives in a KMS (Key Management Service), apart from the backup.
```

```notes
4 = "The cascade would take orders and invoices along, which the law requires keeping."
```

```panel
kind = "table"
title = "Where the data lives and how to erase it"
header = ["Where", "How"]
rows = [
  ["Database", "delete or anonymize, except what the law requires"],
  ["Logs", "don't log email or CPF"],
  ["Kafka", "event with the id only; tombstone on the key"],
  ["Cache and search", "event for an erased data subject"],
  ["Backups", "crypto-shredding, or reapply the erasures on restore"],
  ["Processors", "pass the request on; the contract covers it"],
]
```

```panel
kind = "flow"
title = "One request, many destinations"
steps = [
  "Erasure request",
  "DataSubjectErased event",
  "Cache",
  "Search",
  "Warehouse",
  "Processors",
]
```

## incidente-restore.log

{{quiz:c3-incident-1}}

## KeyErasure.java

```java
import java.security.SecureRandom;
import java.util.*;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

public class KeyErasure {
    // one key per data subject; in production, in the KMS,
    // away from the database and the backups
    static final Map<String, SecretKey> keys =
        new HashMap<>();
    static final SecureRandom RANDOM =
        new SecureRandom();

    record Encrypted(byte[] iv, byte[] data) {}

    static Encrypted encrypt(String id, String text)
            throws Exception {
        SecretKey k = keys.computeIfAbsent(id,
            x -> newKey());
        byte[] iv = new byte[12];
        RANDOM.nextBytes(iv); // fresh IV for each encryption
        Cipher c = Cipher.getInstance(
            "AES/GCM/NoPadding");
        c.init(Cipher.ENCRYPT_MODE, k,
            new GCMParameterSpec(128, iv));
        return new Encrypted(iv,
            c.doFinal(text.getBytes()));
    }

    static String decrypt(String id, Encrypted x)
            throws Exception {
        SecretKey k = keys.get(id);
        if (k == null) return "(unreadable: no key)";
        Cipher c = Cipher.getInstance(
            "AES/GCM/NoPadding");
        c.init(Cipher.DECRYPT_MODE, k,
            new GCMParameterSpec(128, x.iv()));
        return new String(c.doFinal(x.data()));
    }

    static SecretKey newKey() {
        try {
            var g = KeyGenerator.getInstance("AES");
            g.init(256);
            return g.generateKey();
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    public static void main(String[] a)
            throws Exception {
        Encrypted db = encrypt("customer-42",
            "Ana Souza, 123.456.789-09");
        Encrypted backup = new Encrypted(
            db.iv().clone(), db.data().clone());
        System.out.println("before, backup: "
            + decrypt("customer-42", backup));
        keys.remove("customer-42");
        System.out.println("after, database: "
            + decrypt("customer-42", db));
        System.out.println("after, backup: "
            + decrypt("customer-42", backup));
        System.out.println("bytes in backup: "
            + backup.data().length);
    }
}
```

```output
before, backup: Ana Souza, 123.456.789-09
after, database: (unreadable: no key)
after, backup: (unreadable: no key)
bytes in backup: 41
```

```notes
11 = "The data subject's key stays in the KMS, apart from the database and backups."
23 = "Fresh IV for each encryption: AES (Advanced Encryption Standard) with GCM (Galois/Counter Mode) requires it."
61 = "It removes the key, leaving the backup alone. The copies become meaningless bytes."
```

```python name=key_erasure.py
import hmac
import secrets
from hashlib import sha256, shake_256

# one key per data subject; in production, in the KMS,
# away from the database and the backups
keys: dict[str, bytes] = {}


# toy cipher, since the standard library has no AES
def xor(key: bytes, nonce: bytes, data: bytes) -> bytes:
    stream = shake_256(key + nonce).digest(len(data))
    return bytes(a ^ b for a, b in zip(data, stream))


def encrypt(who: str, text: str) -> tuple[bytes, bytes]:
    key = keys.setdefault(who, secrets.token_bytes(32))
    nonce = secrets.token_bytes(12)  # fresh each time
    body = xor(key, nonce, text.encode())
    tag = hmac.digest(key, nonce + body, sha256)[:16]
    return nonce, body + tag


def decrypt(who: str, box: tuple[bytes, bytes]) -> str:
    key = keys.get(who)
    if key is None:
        return "(unreadable: no key)"
    nonce, data = box
    body, tag = data[:-16], data[-16:]
    expected = hmac.digest(key, nonce + body, sha256)[:16]
    if not hmac.compare_digest(tag, expected):
        raise ValueError("data was changed")
    return xor(key, nonce, body).decode()


db = encrypt("customer-42", "Ana Souza, 123.456.789-09")
backup = tuple(db)
print("before, backup:", decrypt("customer-42", backup))
del keys["customer-42"]
print("after, database:", decrypt("customer-42", db))
print("after, backup:", decrypt("customer-42", backup))
print("bytes in backup:", len(backup[1]))
```

```output
before, backup: Ana Souza, 123.456.789-09
after, database: (unreadable: no key)
after, backup: (unreadable: no key)
bytes in backup: 41
```

```notes
7 = "The key stays in the KMS, apart from database and backups."
11 = "A toy cipher because the standard library has no AES. In real code, use `AESGCM` from the `cryptography` package and never invent a cipher."
39 = "Only the key goes: the copies become noise."
```

```go name=key_erasure.go
package main

import (
	"bytes"
	"crypto/aes"
	"crypto/cipher"
	"crypto/rand"
	"fmt"
)

// one key per data subject; in production, in the KMS,
// away from the database and the backups
var keys = map[string][]byte{}

type Encrypted struct{ iv, data []byte }

func newCipher(k []byte) cipher.AEAD {
	bloco, err := aes.NewCipher(k)
	if err != nil {
		panic(err)
	}
	gcm, err := cipher.NewGCM(bloco)
	if err != nil {
		panic(err)
	}
	return gcm
}

func encrypt(id, text string) Encrypted {
	k, ok := keys[id]
	if !ok {
		k = make([]byte, 32)
		rand.Read(k)
		keys[id] = k
	}
	iv := make([]byte, 12)
	rand.Read(iv) // fresh IV for each encryption
	return Encrypted{iv, newCipher(k).Seal(nil, iv, []byte(text), nil)}
}

func decrypt(id string, x Encrypted) string {
	k, ok := keys[id]
	if !ok {
		return "(unreadable: no key)"
	}
	plain, err := newCipher(k).Open(nil, x.iv, x.data, nil)
	if err != nil {
		panic(err)
	}
	return string(plain)
}

func main() {
	db := encrypt("customer-42", "Ana Souza, 123.456.789-09")
	backup := Encrypted{bytes.Clone(db.iv), bytes.Clone(db.data)}
	fmt.Println("before, backup:", decrypt("customer-42", backup))
	delete(keys, "customer-42")
	fmt.Println("after, database:", decrypt("customer-42", db))
	fmt.Println("after, backup:", decrypt("customer-42", backup))
	fmt.Println("bytes in backup:", len(backup.data))
}
```

```output
before, backup: Ana Souza, 123.456.789-09
after, database: (unreadable: no key)
after, backup: (unreadable: no key)
bytes in backup: 41
```

```notes
13 = "The data subject's key stays in the KMS, apart from the database and backups."
37 = "Fresh IV for each encryption: AES (Advanced Encryption Standard) with GCM (Galois/Counter Mode) requires it."
57 = "It removes the key, leaving the backup alone. The copies become meaningless bytes."
```

```typescript name=key-erasure.ts
import {
  createCipheriv, createDecipheriv, randomBytes,
} from "node:crypto";

// one key per data subject; in production, in the KMS,
// away from the database and the backups
const keys = new Map<string, Buffer>();

type Encrypted = { iv: Buffer; data: Buffer };

function encrypt(id: string, text: string): Encrypted {
  let k = keys.get(id);
  if (!k) keys.set(id, k = randomBytes(32));
  const iv = randomBytes(12); // fresh IV for each encryption
  const c = createCipheriv("aes-256-gcm", k, iv);
  // the 16-byte tag goes at the end of the data
  const data = Buffer.concat(
    [c.update(text), c.final(), c.getAuthTag()]);
  return { iv, data };
}

function decrypt(id: string, x: Encrypted): string {
  const k = keys.get(id);
  if (!k) return "(unreadable: no key)";
  const d = createDecipheriv("aes-256-gcm", k, x.iv,
    { authTagLength: 16 });
  d.setAuthTag(x.data.subarray(-16));
  return d.update(x.data.subarray(0, -16), undefined, "utf8")
    + d.final("utf8");
}

const db = encrypt("customer-42", "Ana Souza, 123.456.789-09");
const backup = {
  iv: Buffer.from(db.iv), data: Buffer.from(db.data),
};
console.log("before, backup:", decrypt("customer-42", backup));
keys.delete("customer-42");
console.log("after, database:", decrypt("customer-42", db));
console.log("after, backup:", decrypt("customer-42", backup));
console.log("bytes in backup:", backup.data.length);
```

```output
before, backup: Ana Souza, 123.456.789-09
after, database: (unreadable: no key)
after, backup: (unreadable: no key)
bytes in backup: 41
```

```notes
7 = "The data subject's key stays in the KMS, apart from the database and the backups."
14 = "A fresh IV for each encryption: AES (Advanced Encryption Standard) with GCM (Galois/Counter Mode) requires it."
37 = "It removes the key and leaves the backup alone. The copies become meaningless bytes."
```

```kotlin name=key_erasure.kt
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

// one key per data subject; in production, in the KMS,
// away from the database and the backups
val keys = mutableMapOf<String, SecretKey>()
val random = SecureRandom()

class Encrypted(val iv: ByteArray, val data: ByteArray)

fun newKey(): SecretKey = KeyGenerator.getInstance("AES")
    .apply { init(256) }
    .generateKey()

fun gcm(mode: Int, k: SecretKey, iv: ByteArray): Cipher {
    val c = Cipher.getInstance("AES/GCM/NoPadding")
    c.init(mode, k, GCMParameterSpec(128, iv))
    return c
}

fun encrypt(id: String, text: String): Encrypted {
    val k = keys.getOrPut(id) { newKey() }
    val iv = ByteArray(12)
    random.nextBytes(iv) // fresh IV for each encryption
    val c = gcm(Cipher.ENCRYPT_MODE, k, iv)
    return Encrypted(iv, c.doFinal(text.toByteArray()))
}

fun decrypt(id: String, x: Encrypted): String {
    val k = keys[id] ?: return "(unreadable: no key)"
    val c = gcm(Cipher.DECRYPT_MODE, k, x.iv)
    return c.doFinal(x.data).decodeToString()
}

fun main() {
    val db = encrypt("customer-42",
        "Ana Souza, 123.456.789-09")
    val backup = Encrypted(db.iv.copyOf(), db.data.copyOf())
    println("before, backup: " +
        decrypt("customer-42", backup))
    keys.remove("customer-42")
    println("after, database: " +
        decrypt("customer-42", db))
    println("after, backup: " +
        decrypt("customer-42", backup))
    println("bytes in backup: ${backup.data.size}")
}
```

```output
before, backup: Ana Souza, 123.456.789-09
after, database: (unreadable: no key)
after, backup: (unreadable: no key)
bytes in backup: 41
```

```notes
9 = "The data subject's key stays in the KMS, apart from the database and backups."
27 = "Fresh IV for each encryption: AES (Advanced Encryption Standard) with GCM (Galois/Counter Mode) requires it."
44 = "It removes the key, leaving the backup alone. The copies become meaningless bytes."
```

```csharp name=KeyErasure.cs
using System.Security.Cryptography;
using System.Text;

// one key per data subject; in production, in the KMS,
// away from the database and the backups
var keys = new Dictionary<string, byte[]>();

var db = Encrypt("customer-42",
    "Ana Souza, 123.456.789-09");
var backup = db with
{
    Data = [.. db.Data],
};
Console.WriteLine("before, backup: "
    + Decrypt("customer-42", backup));
keys.Remove("customer-42");
Console.WriteLine("after, database: "
    + Decrypt("customer-42", db));
Console.WriteLine("after, backup: "
    + Decrypt("customer-42", backup));
Console.WriteLine("bytes in backup: "
    + (backup.Data.Length + backup.Tag.Length));

Encrypted Encrypt(string id, string text)
{
    if (!keys.TryGetValue(id, out var key))
        keys[id] = key = RandomNumberGenerator.GetBytes(32);
    // fresh nonce for each encryption
    var nonce = RandomNumberGenerator.GetBytes(12);
    var plain = Encoding.UTF8.GetBytes(text);
    var data = new byte[plain.Length];
    var tag = new byte[16];
    using var aes = new AesGcm(key, tag.Length);
    aes.Encrypt(nonce, plain, data, tag);
    return new(nonce, data, tag);
}

string Decrypt(string id, Encrypted x)
{
    if (!keys.TryGetValue(id, out var key))
        return "(unreadable: no key)";
    var plain = new byte[x.Data.Length];
    using var aes = new AesGcm(key, x.Tag.Length);
    aes.Decrypt(x.Nonce, x.Data, x.Tag, plain);
    return Encoding.UTF8.GetString(plain);
}

record Encrypted(byte[] Nonce, byte[] Data, byte[] Tag);
```

```output
before, backup: Ana Souza, 123.456.789-09
after, database: (unreadable: no key)
after, backup: (unreadable: no key)
bytes in backup: 41
```

```notes
6 = "The data subject's key stays in the KMS, apart from the database and backups."
29 = "Fresh nonce for each encryption: AES (Advanced Encryption Standard) with GCM (Galois/Counter Mode) requires it."
16 = "It removes the key, leaving the backup alone. The copies become meaningless bytes."
```

# It leaked: the clock and the border

- A leak with risk: notify the authority within 72 h of awareness, weekends included.
- Every leak is documented, even if not notified. The processor tells the data controller at once.
- Data leaving the EU needs adequacy or standard clauses; best design: EU data in an EU region.

## ideia.md

```md
# The clock and the border
- A leak that risks people: notify the **authority** without delay and, if possible, within **72 h straight** of awareness (art. 33). High risk: tell the data subjects too (art. 34).
- The **processor** tells the data controller without delay. **Every** leak is documented, even if not notified.
- Data leaving the EU needs a mechanism: an adequacy decision (the US through the DPF (Data Privacy Framework); Brazil since 2026) or SCC (Standard Contractual Clauses).
- In the design: EU data in an EU region, and processors listed with country and safeguard. The best transfer is none.
```

```notes
4 = "No transfer mechanism: up to 20 million euros or 4%. Late breach notice: up to 10 million or 2%."
```

```panel
kind = "table"
title = "GDPR and LGPD"
header = ["", "GDPR", "LGPD"]
rows = [
  ["Incident notice", "72 h straight", "ANPD (Brazil's data protection authority): 3 business days"],
  ["Maximum fine", "20 million euros or 4% of global revenue", "2% of revenue in Brazil, up to R$ 50 million per infraction"],
]
```

## incidente-bucket.log

{{quiz:c4-incident-1}}

## Deadline.java

```java
import java.time.*;
import java.util.*;

public class Deadline {
    static ZonedDateTime businessDays(ZonedDateTime t,
                                      int n) {
        while (n > 0) {
            t = t.plusDays(1);
            DayOfWeek d = t.getDayOfWeek();
            if (d != DayOfWeek.SATURDAY
                    && d != DayOfWeek.SUNDAY) n--;
        }
        return t;
    }

    public static void main(String[] a) {
        var awareness = ZonedDateTime.of(2026, 11, 13,
            22, 0, 0, 0, ZoneId.of("Europe/Lisbon"));
        System.out.println("GDPR 72 h: "
            + awareness.plusHours(72).toLocalDateTime());
        System.out.println("ANPD 3 business days: "
            + businessDays(awareness, 3).toLocalDateTime());

        // external IP and data subject of each GET in the bucket
        var log = List.of("203.0.113.9 cust-7",
            "10.0.0.5 cust-7", "203.0.113.9 cust-9",
            "198.51.100.2 cust-7", "198.51.100.2 cust-12");
        var subjects = new TreeSet<String>();
        for (String l : log) {
            String[] p = l.split(" ");
            if (!p[0].startsWith("10."))
                subjects.add(p[1]);
        }
        System.out.println("exposed data subjects: "
            + subjects.size() + " " + subjects);
    }
}
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 business days: 2026-11-18T22:00
exposed data subjects: 3 [cust-12, cust-7, cust-9]
```

```notes
20 = "When possible: if late, you notify with the reasons for the delay."
35 = "This count decides whether the risk is high and whether the data subjects are notified too."
```

```python name=deadline.py
from datetime import UTC, datetime, timedelta
from zoneinfo import ZoneInfo

SATURDAY = 5


def business_days(t: datetime, n: int) -> datetime:
    while n > 0:
        t += timedelta(days=1)
        if t.weekday() < SATURDAY:
            n -= 1
    return t


zone = ZoneInfo("Europe/Lisbon")
awareness = datetime(2026, 11, 13, 22, 0, tzinfo=zone)
# 72 real hours: add in UTC, then show in local time
due = awareness.astimezone(UTC) + timedelta(hours=72)
local = due.astimezone(zone)
print("GDPR 72 h:", f"{local:%Y-%m-%dT%H:%M}")
anpd = business_days(awareness, 3)
print("ANPD 3 business days:", f"{anpd:%Y-%m-%dT%H:%M}")

# external IP and data subject of each GET in the bucket
log = ["203.0.113.9 cust-7", "10.0.0.5 cust-7",
       "203.0.113.9 cust-9", "198.51.100.2 cust-7",
       "198.51.100.2 cust-12"]
subjects = sorted({who for ip, who in map(str.split, log)
                   if not ip.startswith("10.")})
print("exposed data subjects:", len(subjects),
      f"[{', '.join(subjects)}]")
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 business days: 2026-11-18T22:00
exposed data subjects: 3 [cust-12, cust-7, cust-9]
```

```notes
18 = "Adding in local time is off by 1 h across daylight saving; UTC isn't."
29 = "This count decides whether the risk is high and whether the data subjects are notified too."
```

```go name=deadline.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
	"time"
	_ "time/tzdata"
)

func businessDays(t time.Time, n int) time.Time {
	for n > 0 {
		t = t.AddDate(0, 0, 1)
		d := t.Weekday()
		if d != time.Saturday && d != time.Sunday {
			n--
		}
	}
	return t
}

func main() {
	lisbon, err := time.LoadLocation("Europe/Lisbon")
	if err != nil {
		panic(err)
	}
	awareness := time.Date(2026, 11, 13, 22, 0, 0, 0, lisbon)
	const layout = "2006-01-02T15:04"
	fmt.Println("GDPR 72 h:",
		awareness.Add(72*time.Hour).Format(layout))
	fmt.Println("ANPD 3 business days:",
		businessDays(awareness, 3).Format(layout))

	// external IP and data subject of each GET in the bucket
	log := []string{"203.0.113.9 cust-7",
		"10.0.0.5 cust-7", "203.0.113.9 cust-9",
		"198.51.100.2 cust-7", "198.51.100.2 cust-12"}
	subjects := map[string]bool{}
	for _, l := range log {
		ip, subject, _ := strings.Cut(l, " ")
		if !strings.HasPrefix(ip, "10.") {
			subjects[subject] = true
		}
	}
	list := slices.Sorted(maps.Keys(subjects))
	fmt.Printf("exposed data subjects: %d [%s]\n",
		len(list), strings.Join(list, ", "))
}
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 business days: 2026-11-18T22:00
exposed data subjects: 3 [cust-12, cust-7, cust-9]
```

```notes
9 = "Embeds the time zones, so LoadLocation always works."
30 = "Late? Notify with the reasons."
47 = "The count sets the risk and who is told."
```

```typescript name=deadline.ts
function businessDays(t: Temporal.ZonedDateTime,
    n: number): Temporal.ZonedDateTime {
  while (n > 0) {
    t = t.add({ days: 1 });
    if (t.dayOfWeek < 6) n--; // 6 is Saturday, 7 is Sunday
  }
  return t;
}

const format = (t: Temporal.ZonedDateTime): string =>
  t.toPlainDateTime().toString({ smallestUnit: "minute" });

const awareness = Temporal.ZonedDateTime.from(
  "2026-11-13T22:00[Europe/Lisbon]");
console.log("GDPR 72 h:", format(awareness.add({ hours: 72 })));
console.log("ANPD 3 business days:",
  format(businessDays(awareness, 3)));

// external IP and data subject of each GET in the bucket
const log = ["203.0.113.9 cust-7",
  "10.0.0.5 cust-7", "203.0.113.9 cust-9",
  "198.51.100.2 cust-7", "198.51.100.2 cust-12"];
const subjects = new Set<string>();
for (const l of log) {
  const [ip, subject] = l.split(" ");
  if (!ip.startsWith("10.")) subjects.add(subject);
}
const list = [...subjects].sort();
console.log(`exposed data subjects: ${list.length}`
  + ` [${list.join(", ")}]`);
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 business days: 2026-11-18T22:00
exposed data subjects: 3 [cust-12, cust-7, cust-9]
```

```notes
14 = "`Temporal` ships in Node 26, no library needed; the time zone goes inside the text."
15 = "Late? Notify with the reasons."
28 = "The count decides the risk and the notice to data subjects."
```

```kotlin name=deadline.kt
import java.time.DayOfWeek
import java.time.ZoneId
import java.time.ZonedDateTime

fun businessDays(t: ZonedDateTime, n: Int): ZonedDateTime =
    generateSequence(t.plusDays(1)) { it.plusDays(1) }
        .filter {
            it.dayOfWeek != DayOfWeek.SATURDAY &&
                it.dayOfWeek != DayOfWeek.SUNDAY
        }
        .elementAt(n - 1)

fun main() {
    val awareness = ZonedDateTime.of(2026, 11, 13,
        22, 0, 0, 0, ZoneId.of("Europe/Lisbon"))
    println("GDPR 72 h: " +
        awareness.plusHours(72).toLocalDateTime())
    println("ANPD 3 business days: " +
        businessDays(awareness, 3).toLocalDateTime())

    // external IP and data subject of each GET in the bucket
    val log = listOf("203.0.113.9 cust-7",
        "10.0.0.5 cust-7", "203.0.113.9 cust-9",
        "198.51.100.2 cust-7", "198.51.100.2 cust-12")
    val subjects = log.map { it.split(" ") }
        .filterNot { (ip, _) -> ip.startsWith("10.") }
        .map { (_, subject) -> subject }
        .toSortedSet()
    println("exposed data subjects: " +
        "${subjects.size} $subjects")
}
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 business days: 2026-11-18T22:00
exposed data subjects: 3 [cust-12, cust-7, cust-9]
```

```notes
17 = "When possible: if late, you notify with the reasons for the delay."
30 = "This count decides whether the risk is high and whether the data subjects are notified too."
```

```csharp name=Deadline.cs
using System.Globalization;

var lisbon = TimeZoneInfo.FindSystemTimeZoneById(
    "Europe/Lisbon");
var local = new DateTime(2026, 11, 13, 22, 0, 0);
var awareness = new DateTimeOffset(
    local, lisbon.GetUtcOffset(local));

var due = TimeZoneInfo.ConvertTime(
    awareness.AddHours(72), lisbon);
Console.WriteLine("GDPR 72 h: " + Format(due.DateTime));
Console.WriteLine("ANPD 3 business days: "
    + Format(BusinessDays(local, 3)));

// external IP and data subject of each GET in the bucket
string[] log = ["203.0.113.9 cust-7",
    "10.0.0.5 cust-7", "203.0.113.9 cust-9",
    "198.51.100.2 cust-7", "198.51.100.2 cust-12"];
var subjects = new SortedSet<string>(StringComparer.Ordinal);
foreach (var entry in log)
{
    var p = entry.Split(' ');
    if (!p[0].StartsWith("10."))
        subjects.Add(p[1]);
}
Console.WriteLine($"exposed data subjects: {subjects.Count} "
    + $"[{string.Join(", ", subjects)}]");

static DateTime BusinessDays(DateTime t, int n)
{
    while (n > 0)
    {
        t = t.AddDays(1);
        if (t.DayOfWeek is not (DayOfWeek.Saturday
            or DayOfWeek.Sunday)) n--;
    }
    return t;
}

static string Format(DateTime t) => t.ToString(
    "yyyy-MM-ddTHH:mm", CultureInfo.InvariantCulture);
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 business days: 2026-11-18T22:00
exposed data subjects: 3 [cust-12, cust-7, cust-9]
```

```notes
10 = "When possible: if late, you notify with the reasons for the delay."
24 = "This count decides whether the risk is high and whether the data subjects are notified too."
```

# Going deeper: what the interviewer digs into

- A solely automated decision with a significant effect needs a basis and safeguards; an analyst's rubber stamp doesn't count.
- Generating the score can already be the decision (SCHUFA): I have to explain the factors.
- Remote access from outside the EU is a transfer; the DPF may fall, and SCC in the contract is plan B.

## incidente-score.txt

{{quiz:c5-incident-1}}

## transferencias.md

```md
# Transferring is more than a contract
- Logs with email going to a SaaS in the US have **two layers**: a processor contract, with a list of sub-processors, and a transfer mechanism (DPF or SCC).
- The DPF may fall: the Privacy Shield fell in Schrems II (2020), and the DPF was upheld in 2025, with an appeal. **SCC in the contract is the cheap plan B.**
- An EU region doesn't settle it if support accesses from outside: **remote access is a transfer**.
- The DPIA comes before launching a high-risk processing; every processing goes into the records of processing activities (art. 30). Both depend on flows and fields that only engineering knows.
```

```notes
5 = "The COMMENT ON COLUMN from chapter 2 is the raw material for the records."
```

```panel
kind = "table"
title = "Layer and what is needed"
header = ["Layer", "I need"]
rows = [
  ["Contract (art. 28)", "list of sub-processors and the right to object"],
  ["Transfer", "DPF, if certified; otherwise SCC"],
  ["What goes out", "remove or pseudonymize the email first"],
]
```

## incidente-plantao.log

{{quiz:c5-incident-2}}
