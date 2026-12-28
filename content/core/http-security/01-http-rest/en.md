+++
title = "HTTP and REST for real"
npc = "Herald Clemente"
hello = [
  "Halt! In the Citadel, every request arrives with a verb and an address.",
  "And every response leaves with a number on the seal. I announce that number out loud.",
]
after = "Reading can be repeated. Ordering something done takes a protocol. And the number on the seal never lies."

[techniques.safe-get]
name = "GET doesn't change state"
desc = "GET is safe by contract: bots, caches and retries repeat it; confirming or cancelling goes in POST, PUT, PATCH or DELETE."

[techniques.error-in-status]
name = "Error in the status, not the body"
desc = "The status number says it failed (404, 503), never a 200 with \"error\" written in the body, which the cache stores and the error dashboard counts as success."

[techniques.backoff-jitter]
name = "Backoff with jitter"
desc = "The wait ceiling doubles on each attempt and the real wait is drawn between zero and the ceiling, so clients don't all come back together."
+++

# What can go twice

- Safe only reads: GET, HEAD and OPTIONS. Idempotent has the same effect when repeated: the safe ones, plus PUT and DELETE. POST and PATCH don't.
- The worst case is the server doing it and the response getting lost. On a read timeout, the client only retries by itself what is idempotent.
- Idempotency is an effect on the server, not a response: a repeated DELETE that answers 404 worked.
- GET never changes state, because preview bots, caches and retries repeat it. Confirming or cancelling goes in POST, PUT, PATCH or DELETE.

## ideia.md

```md
# What can go twice
- **HTTP** (Hypertext Transfer Protocol) request: method + path + headers + body. Response: status + headers + body.
- The **API** (Application Programming Interface) is the contract, and the body is almost always **JSON** (JavaScript Object Notation).
- **RFC** (Request for Comments) 9110: **safe** only reads; **idempotent** has the same effect when repeated.
- Safe: GET, HEAD, OPTIONS and TRACE. Idempotent: the safe ones, plus PUT and DELETE.
- POST and PATCH are not idempotent.
- **Network worst case**: the server did it, the response got lost. The client doesn't know what happened.
```

```notes
6 = "A PATCH that sets `amount = 110` is idempotent; one that adds 10 is not. The meaning of the operation decides."
7 = "A failure to connect retries even POST: nothing arrived. A read timeout doesn't say whether the server did it. It's the rule from ch. 4 of the Harbor."
```

```panel
kind = "table"
title = "The methods"
caption = "*A PATCH that only sets values can be idempotent."
header = ["Method", "Safe", "Idempotent", "Typical use"]
rows = [
  ["GET", "yes", "yes", "read a resource or collection"],
  ["HEAD", "yes", "yes", "like GET, headers only"],
  ["PUT", "no", "yes", "replace the whole state"],
  ["DELETE", "no", "yes", "remove"],
  ["POST", "no", "no", "create with a server id; trigger a process"],
  ["PATCH", "no", "no*", "change part of the resource"],
]
```

## Repeat.java

```java
import java.util.*;

public class Repeat {
    record Resp(int status, String body) {}
    static Map<Integer, String> charges =
        new TreeMap<>();
    static int nextId = 43;

    static Resp server(String method, int id,
            String body) {
        if (method.equals("PUT")) {
            charges.put(id, body);
            return new Resp(200, body);
        }
        if (method.equals("DELETE")) {
            if (charges.remove(id) != null)
                return new Resp(204, "no body");
            return new Resp(404, "does not exist");
        }
        int created = nextId++; // POST
        charges.put(created, body);
        return new Resp(201, "/charges/" + created);
    }

    // the first 2 responses get lost on the network
    static void withRetry(String method, int id,
            String body) {
        System.out.println(method + " /charges"
            + (id > 0 ? "/" + id : ""));
        for (int t = 1; t <= 3; t++) {
            var r = server(method, id, body);
            System.out.println("  " + t + ": "
                + r.status() + " " + r.body()
                + (t < 3 ? " (lost)" : " (received)"));
        }
        System.out.println("  state: " + charges);
    }

    public static void main(String[] args) {
        charges.put(42, "R$ 100.00 PENDING");
        withRetry("PUT", 42, "R$ 100.00 PAID");
        withRetry("DELETE", 42, null);
        withRetry("POST", 0, "R$ 250.00");
    }
}
```

```output
PUT /charges/42
  1: 200 R$ 100.00 PAID (lost)
  2: 200 R$ 100.00 PAID (lost)
  3: 200 R$ 100.00 PAID (received)
  state: {42=R$ 100.00 PAID}
DELETE /charges/42
  1: 204 no body (lost)
  2: 404 does not exist (lost)
  3: 404 does not exist (received)
  state: {}
POST /charges
  1: 201 /charges/43 (lost)
  2: 201 /charges/44 (lost)
  3: 201 /charges/45 (received)
  state: {43=R$ 250.00, 44=R$ 250.00, 45=R$ 250.00}
```

```notes
18 = "The response changed, the effect didn't: treat that 404 as success."
20 = "Each POST is born with a new id: 3 attempts, 3 charges."
```

```python name=repeat.py
charges: dict[int, str] = {}
next_id = 43


def server(method: str, ident: int,
           body: str) -> tuple[int, str]:
    global next_id
    if method == "PUT":
        charges[ident] = body
        return 200, body
    if method == "DELETE":
        if charges.pop(ident, None) is not None:
            return 204, "no body"
        return 404, "does not exist"
    created = next_id  # POST
    next_id += 1
    charges[created] = body
    return 201, f"/charges/{created}"


# the first 2 responses get lost on the network
def with_retry(method: str, ident: int,
               body: str) -> None:
    path = "/charges"
    if ident:
        path += f"/{ident}"
    print(method, path)
    for t in range(1, 4):
        status, resp = server(method, ident, body)
        fate = "(lost)" if t < 3 else "(received)"
        print(f"  {t}: {status} {resp} {fate}")
    print("  state:", charges)


charges[42] = "R$ 100.00 PENDING"
with_retry("PUT", 42, "R$ 100.00 PAID")
with_retry("DELETE", 42, "")
with_retry("POST", 0, "R$ 250.00")
```

```output
PUT /charges/42
  1: 200 R$ 100.00 PAID (lost)
  2: 200 R$ 100.00 PAID (lost)
  3: 200 R$ 100.00 PAID (received)
  state: {42: 'R$ 100.00 PAID'}
DELETE /charges/42
  1: 204 no body (lost)
  2: 404 does not exist (lost)
  3: 404 does not exist (received)
  state: {}
POST /charges
  1: 201 /charges/43 (lost)
  2: 201 /charges/44 (lost)
  3: 201 /charges/45 (received)
  state: {43: 'R$ 250.00', 44: 'R$ 250.00', 45: 'R$ 250.00'}
```

```notes
14 = "The response changed, the effect didn't: treat that 404 as success."
15 = "Each POST is born with a new id: 3 attempts, 3 charges."
```

```go name=repeat.go
package main

import "fmt"

type resp struct {
	status int
	body   string
}

var charges = map[int]string{}
var nextID = 43

func server(method string, id int,
	body string) resp {
	switch method {
	case "PUT":
		charges[id] = body
		return resp{200, body}
	case "DELETE":
		if _, ok := charges[id]; ok {
			delete(charges, id)
			return resp{204, "no body"}
		}
		return resp{404, "does not exist"}
	}
	created := nextID // POST
	nextID++
	charges[created] = body
	path := fmt.Sprintf("/charges/%d", created)
	return resp{201, path}
}

// the first 2 responses get lost on the network
func withRetry(method string, id int,
	body string) {
	path := "/charges"
	if id > 0 {
		path += fmt.Sprintf("/%d", id)
	}
	fmt.Println(method, path)
	for t := 1; t <= 3; t++ {
		r := server(method, id, body)
		fate := "(lost)"
		if t == 3 {
			fate = "(received)"
		}
		fmt.Printf("  %d: %d %s %s\n",
			t, r.status, r.body, fate)
	}
	fmt.Println("  state:", charges)
}

func main() {
	charges[42] = "R$ 100.00 PENDING"
	withRetry("PUT", 42, "R$ 100.00 PAID")
	withRetry("DELETE", 42, "")
	withRetry("POST", 0, "R$ 250.00")
}
```

```output
PUT /charges/42
  1: 200 R$ 100.00 PAID (lost)
  2: 200 R$ 100.00 PAID (lost)
  3: 200 R$ 100.00 PAID (received)
  state: map[42:R$ 100.00 PAID]
DELETE /charges/42
  1: 204 no body (lost)
  2: 404 does not exist (lost)
  3: 404 does not exist (received)
  state: map[]
POST /charges
  1: 201 /charges/43 (lost)
  2: 201 /charges/44 (lost)
  3: 201 /charges/45 (received)
  state: map[43:R$ 250.00 44:R$ 250.00 45:R$ 250.00]
```

```notes
24 = "The response changed, the effect didn't: treat that 404 as success."
26 = "Each POST is born with a new id: 3 attempts, 3 charges."
```

```typescript name=repeat.ts
type Res = { status: number; body: string };
const charges = new Map<number, string>();
let nextId = 43;

function server(method: string, id: number,
    body: string): Res {
  if (method === "PUT") {
    charges.set(id, body);
    return { status: 200, body };
  }
  if (method === "DELETE") {
    if (charges.delete(id))
      return { status: 204, body: "no body" };
    return { status: 404, body: "not found" };
  }
  const created = nextId++; // POST
  charges.set(created, body);
  return { status: 201, body: `/charges/${created}` };
}

// the first 2 responses are lost on the network
function withRetry(method: string, id: number,
    body: string): void {
  console.log(`${method} /charges`
    + (id > 0 ? `/${id}` : ""));
  for (let t = 1; t <= 3; t++) {
    const r = server(method, id, body);
    console.log(`  ${t}: ${r.status} ${r.body}`
      + (t < 3 ? " (lost)" : " (received)"));
  }
  console.log("  state:",
    JSON.stringify(Object.fromEntries(charges)));
}

charges.set(42, "R$ 100.00 PENDING");
withRetry("PUT", 42, "R$ 100.00 PAID");
withRetry("DELETE", 42, "");
withRetry("POST", 0, "R$ 250.00");
```

```output
PUT /charges/42
  1: 200 R$ 100.00 PAID (lost)
  2: 200 R$ 100.00 PAID (lost)
  3: 200 R$ 100.00 PAID (received)
  state: {"42":"R$ 100.00 PAID"}
DELETE /charges/42
  1: 204 no body (lost)
  2: 404 not found (lost)
  3: 404 not found (received)
  state: {}
POST /charges
  1: 201 /charges/43 (lost)
  2: 201 /charges/44 (lost)
  3: 201 /charges/45 (received)
  state: {"43":"R$ 250.00","44":"R$ 250.00","45":"R$ 250.00"}
```

```notes
14 = "The response changed, the effect did not: treat this 404 as success."
17 = "Each POST is born with a new id: 3 attempts, 3 charges."
```

```kotlin name=repeat.kt
data class Resp(val status: Int, val body: String)

val charges = sortedMapOf<Int, String>()
var nextId = 43

fun server(method: String, id: Int, body: String) =
    when (method) {
        "PUT" -> {
            charges[id] = body
            Resp(200, body)
        }
        "DELETE" ->
            if (charges.remove(id) != null)
                Resp(204, "no body")
            else Resp(404, "does not exist")
        else -> { // POST
            val created = nextId++
            charges[created] = body
            Resp(201, "/charges/$created")
        }
    }

// the first 2 responses get lost on the network
fun withRetry(method: String, id: Int, body: String) {
    val path =
        if (id > 0) "/charges/$id" else "/charges"
    println("$method $path")
    for (t in 1..3) {
        val r = server(method, id, body)
        val end = if (t < 3) "(lost)" else "(received)"
        println("  $t: ${r.status} ${r.body} $end")
    }
    println("  state: $charges")
}

fun main() {
    charges[42] = "R$ 100.00 PENDING"
    withRetry("PUT", 42, "R$ 100.00 PAID")
    withRetry("DELETE", 42, "")
    withRetry("POST", 0, "R$ 250.00")
}
```

```output
PUT /charges/42
  1: 200 R$ 100.00 PAID (lost)
  2: 200 R$ 100.00 PAID (lost)
  3: 200 R$ 100.00 PAID (received)
  state: {42=R$ 100.00 PAID}
DELETE /charges/42
  1: 204 no body (lost)
  2: 404 does not exist (lost)
  3: 404 does not exist (received)
  state: {}
POST /charges
  1: 201 /charges/43 (lost)
  2: 201 /charges/44 (lost)
  3: 201 /charges/45 (received)
  state: {43=R$ 250.00, 44=R$ 250.00, 45=R$ 250.00}
```

```notes
15 = "The response changed, the effect didn't: treat that 404 as success."
17 = "Each POST is born with a new id: 3 attempts, 3 charges."
```

```ruby name=repeat.rb
Reply = Data.define(:status, :body)

class Api
  attr_reader :charges

  def initialize(charges)
    @charges = charges
    @ids = (43..).each
  end

  def call(method, id, body)
    case method
    when "PUT" then put(id, body)
    when "DELETE" then delete(id)
    else post(body)
    end
  end

  private

  def put(id, body)
    @charges[id] = body
    Reply.new(200, body)
  end

  def delete(id)
    return Reply.new(204, "no body") if @charges.delete(id)

    Reply.new(404, "does not exist")
  end

  def post(body)
    created = @ids.next
    @charges[created] = body
    Reply.new(201, "/charges/#{created}")
  end
end

# the first 2 responses get lost on the network
def with_retry(api, method, id, body)
  puts "#{method} /charges#{"/#{id}" if id}"
  1.upto(3) do |attempt|
    reply = api.call(method, id, body)
    fate = attempt < 3 ? "(lost)" : "(received)"
    puts "  #{attempt}: #{reply.status} #{reply.body} #{fate}"
  end
  puts "  state: #{api.charges}"
end

api = Api.new({ 42 => "R$ 100.00 PENDING" })
with_retry(api, "PUT", 42, "R$ 100.00 PAID")
with_retry(api, "DELETE", 42, nil)
with_retry(api, "POST", nil, "R$ 250.00")
```

```output
PUT /charges/42
  1: 200 R$ 100.00 PAID (lost)
  2: 200 R$ 100.00 PAID (lost)
  3: 200 R$ 100.00 PAID (received)
  state: {42 => "R$ 100.00 PAID"}
DELETE /charges/42
  1: 204 no body (lost)
  2: 404 does not exist (lost)
  3: 404 does not exist (received)
  state: {}
POST /charges
  1: 201 /charges/43 (lost)
  2: 201 /charges/44 (lost)
  3: 201 /charges/45 (received)
  state: {43 => "R$ 250.00", 44 => "R$ 250.00", 45 => "R$ 250.00"}
```

```notes
29 = "The response changed, the effect didn't: treat that 404 as success."
35 = "Each POST is born with a new id: 3 attempts, 3 charges."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Protocol on POST: the Idempotency-Key

- On a POST that charges, the client generates one key per operation, like the order id, and resends the same one on every retry.
- The server stores the key with the response, under a unique key, in the same transaction as the charge. The repeat receives the stored response.
- Automatic retry only on an idempotent method or a POST with a key. A longer timeout only changes when the duplicate happens.

## ideia.md

```md
# One key per intention
- The client sends `Idempotency-Key` with **one key per operation**, not one per attempt.
- The server stores key and response under a **uniqueness constraint**, in the **same transaction** as the charge.
- A repeat with the same key receives the stored response, identical, and nothing is created.
- Automatic retry (gateway, Resilience4j, Spring Retry) only on an idempotent method or a POST with a key.
```

```notes
3 = "A `UNIQUE` column in SQL (Structured Query Language). In the same transaction: either both are written, or neither."
5 = "Those libraries retry any failure if you let them."
```

```panel
kind = "flow"
title = "The repeat, recognized"
steps = [
  "attempt 1",
  "stores key + 201",
  "response gets lost",
  "attempt 2, same key",
  "returns the stored 201",
]
```

```panel
kind = "text"
track = "java"
title = "Where it lives in Spring"
lines = [
  "`@PostMapping`",
  "`create(@RequestHeader(\"Idempotency-Key\") String key,`",
  "`       @RequestBody NewCharge charge)`",
  "`→ ResponseEntity.created(location)`",
]
```
```panel
kind = "text"
track = "ruby"
title = "Where it lives in Rails"
lines = [
  "`post \"/charges\", to: \"charges#create\"`",
  "`key = request.headers[\"Idempotency-Key\"]`",
  "`render json: charge, status: :created,`",
  "`       location: \"/charges/#{charge.id}\"`",
]
```

## incidente-dobro.log

{{quiz:c2-incident-1}}

## RepeatWithKey.java

```java
import java.util.*;

public class RepeatWithKey {
    static Map<Integer, String> charges =
        new TreeMap<>();
    static Map<String, String> responsesByKey =
        new HashMap<>();
    static int nextId = 43;

    static String post(String key, String body) {
        var stored = responsesByKey.get(key);
        if (stored != null) return stored;
        int id = nextId++;
        charges.put(id, body);
        var r = "201 Location: /charges/" + id;
        responsesByKey.put(key, r);
        return r;
    }

    public static void main(String[] args) {
        var key = "7f3c9a10-order-981";
        System.out.println("POST /charges");
        System.out.println("  Idempotency-Key: " + key);
        for (int t = 1; t <= 3; t++)
            System.out.println("  " + t + ": "
                + post(key, "R$ 250.00"));
        System.out.println("  state: " + charges);
    }
}
```

```output
POST /charges
  Idempotency-Key: 7f3c9a10-order-981
  1: 201 Location: /charges/43
  2: 201 Location: /charges/43
  3: 201 Location: /charges/43
  state: {43=R$ 250.00}
```

```notes
6 = "Here it's a map. In production it's a table with a unique key; the map only protects one JVM (Java Virtual Machine), as the Extra shows."
```

```python name=repeat_with_key.py
charges: dict[int, str] = {}
responses_by_key: dict[str, str] = {}
next_id = 43


def post(key: str, body: str) -> str:
    global next_id
    if stored := responses_by_key.get(key):
        return stored
    ident = next_id
    next_id += 1
    charges[ident] = body
    r = f"201 Location: /charges/{ident}"
    responses_by_key[key] = r
    return r


key = "7f3c9a10-order-981"
print("POST /charges")
print("  Idempotency-Key:", key)
for t in range(1, 4):
    print(f"  {t}: {post(key, 'R$ 250.00')}")
print("  state:", charges)
```

```output
POST /charges
  Idempotency-Key: 7f3c9a10-order-981
  1: 201 Location: /charges/43
  2: 201 Location: /charges/43
  3: 201 Location: /charges/43
  state: {43: 'R$ 250.00'}
```

```notes
2 = "A dict with no lock: one request at a time. In production, a table with a unique key; a dict covers one process only, as the Extra shows."
```

```go name=repeat_with_key.go
package main

import "fmt"

var charges = map[int]string{}
var responsesByKey = map[string]string{}
var nextID = 43

func post(key, body string) string {
	if stored, ok := responsesByKey[key]; ok {
		return stored
	}
	id := nextID
	nextID++
	charges[id] = body
	r := fmt.Sprintf(
		"201 Location: /charges/%d", id)
	responsesByKey[key] = r
	return r
}

func main() {
	key := "7f3c9a10-order-981"
	fmt.Println("POST /charges")
	fmt.Println("  Idempotency-Key:", key)
	for t := 1; t <= 3; t++ {
		fmt.Printf("  %d: %s\n",
			t, post(key, "R$ 250.00"))
	}
	fmt.Println("  state:", charges)
}
```

```output
POST /charges
  Idempotency-Key: 7f3c9a10-order-981
  1: 201 Location: /charges/43
  2: 201 Location: /charges/43
  3: 201 Location: /charges/43
  state: map[43:R$ 250.00]
```

```notes
6 = "A map with no lock: one request at a time. In production, a table with a unique key; a map covers one process only, as the Extra shows."
```

```typescript name=repeat-with-key.ts
const charges = new Map<number, string>();
const responsesByKey = new Map<string, string>();
let nextId = 43;

function post(key: string, body: string): string {
  const saved = responsesByKey.get(key);
  if (saved !== undefined) return saved;
  const id = nextId++;
  charges.set(id, body);
  const res = `201 Location: /charges/${id}`;
  responsesByKey.set(key, res);
  return res;
}

const key = "7f3c9a10-order-981";
console.log("POST /charges");
console.log(`  Idempotency-Key: ${key}`);
for (let t = 1; t <= 3; t++)
  console.log(`  ${t}: ${post(key, "R$ 250.00")}`);
console.log("  state:",
  JSON.stringify(Object.fromEntries(charges)));
```

```output
POST /charges
  Idempotency-Key: 7f3c9a10-order-981
  1: 201 Location: /charges/43
  2: 201 Location: /charges/43
  3: 201 Location: /charges/43
  state: {"43":"R$ 250.00"}
```

```notes
2 = "Here it is a Map. In production it is a table with a unique key; the Map only protects one process, as the Extra shows."
```

```kotlin name=repeat_with_key.kt
val charges = sortedMapOf<Int, String>()
val responsesByKey = mutableMapOf<String, String>()
var nextId = 43

fun post(key: String, body: String): String =
    responsesByKey.getOrPut(key) {
        val id = nextId++
        charges[id] = body
        "201 Location: /charges/$id"
    }

fun main() {
    val key = "7f3c9a10-order-981"
    println("POST /charges")
    println("  Idempotency-Key: $key")
    for (t in 1..3)
        println("  $t: ${post(key, "R$ 250.00")}")
    println("  state: $charges")
}
```

```output
POST /charges
  Idempotency-Key: 7f3c9a10-order-981
  1: 201 Location: /charges/43
  2: 201 Location: /charges/43
  3: 201 Location: /charges/43
  state: {43=R$ 250.00}
```

```notes
6 = "Here it's a map, with no protection against simultaneous calls. In production it's a table with a unique key, as the Extra shows."
```

```ruby name=repeat_with_key.rb
class Api
  attr_reader :charges

  def initialize
    @charges = {}
    @responses = {}
    @ids = (43..).each
  end

  def post(key, body)
    @responses[key] ||= begin
      id = @ids.next
      @charges[id] = body
      "201 Location: /charges/#{id}"
    end
  end
end

api = Api.new
key = "7f3c9a10-order-981"
puts "POST /charges"
puts "  Idempotency-Key: #{key}"
1.upto(3) { puts "  #{it}: #{api.post(key, "R$ 250.00")}" }
puts "  state: #{api.charges}"
```

```output
POST /charges
  Idempotency-Key: 7f3c9a10-order-981
  1: 201 Location: /charges/43
  2: 201 Location: /charges/43
  3: 201 Location: /charges/43
  state: {43 => "R$ 250.00"}
```

```notes
6 = "A Hash with no lock: one request at a time. In production, a table with a unique key; a Hash covers one process only, as the Extra shows."
```

# The number on the seal

- The 1st digit says who acts: 2xx right, 3xx elsewhere, 4xx the client changes, 5xx the server failed.
- Gateway, cache, dashboard and breaker go by the number: a 200 with an error in the body hides the failure.
- 401 is "who are you?"; 403 is "I know you, and you can't"; 404 also hides that the resource exists.
- 400 is "can't read it", 422 "read it, not valid", 409 "the state won't allow it", 412 "your If-Match is stale".
- 201 with Location when the resource is born; 202 when the work is yet to happen.

## ideia.md

```md
# The 1st digit says who acts
- **2xx**: it worked.
- **3xx**: look elsewhere or use what you have.
- **4xx**: the client changes the request first.
- **5xx**: the server failed; maybe repeat later.
- **200 with an error in the body** fools whoever reads the number.
```

```notes
3 = "304 is \"use your copy\". Details: HTTP cache master, Plant."
```

```panel
kind = "table"
title = "The pairs that get confused"
caption = "Between 400 and 422, consistency matters more than the choice. Body in Problem Details (RFC 9457)."
header = ["Pair", "Difference"]
rows = [
  ["401 / 403", "who are you (with `WWW-Authenticate`) / known, but you can't"],
  ["400 / 422", "can't read it / read it, not valid"],
  ["409 / 412", "state won't allow it / `If-Match` failed"],
  ["201 / 202", "born (with `Location`) / accepted, yet to happen"],
  ["429 / 503", "you ask too much / down for all; both with `Retry-After`"],
]
```

## incidente-200.log

{{quiz:c3-incident-1}}

## armadilha.java

{{quiz:c3-trap-1}}

# REST is not JSON over HTTP

- REST is Fielding's style: resources with a URI, methods with a fixed meaning, a stateless server, responses that say whether they go to cache, and links to the next actions.
- Richardson level 2 (resources, methods and statuses) is where most good APIs sit, and it is what gives safe retry, cache and per-resource metrics.
- Level 3 takes the state rules away from the client, at the cost of complexity. Stopping at level 2 on purpose is a mature answer.

## ideia.md

```md
# What REST asks for
**REST** (Representational State Transfer) is Roy Fielding's style, from 2000:
- Each resource has a **URI** (Uniform Resource Identifier).
- **Uniform interface**: methods with a fixed meaning.
- **Stateless**: each request carries everything it needs.
- Responses say whether they can go to **cache**.
- **Links** to the next actions: HATEOAS (Hypermedia As The Engine Of Application State).
```

```notes
5 = "It's the cookie or token idea from the Harbor: any instance serves."
```

```panel
kind = "table"
title = "Richardson maturity model"
header = ["Level", "Example", "What you gain"]
rows = [
  ["0", "`POST /api {\"action\": \"payCharge\"}`", "nothing beyond transport: it's RPC (Remote Procedure Call)"],
  ["1", "`POST /charges/42/pay`", "stable addresses, per-resource logs and metrics"],
  ["2", "`GET /charges/42`, `DELETE`, 201, 409", "cache, safe retry, tools that understand the traffic"],
  ["3", "`\"_links\": {\"pay\": ...}`", "a client less tied to URLs and state rules"],
]
```

## incidente-nivel0.log

{{quiz:c4-incident-1}}

## cobranca-hal.json

```json
{
  "id": 42,
  "amount": "100.00",
  "status": "PENDING",
  "_links": {
    "self":     { "href": "/charges/42" },
    "pay":      { "href": "/charges/42/payment" },
    "cancel":   { "href": "/charges/42/cancellation" },
    "customer": { "href": "/customers/7" }
  }
}
```

```notes
5 = "Once paid, the charge loses pay and cancel and gains receipt: the server says what can be done now."
```

```panel
kind = "text"
title = "The same charge, PAID"
caption = "HAL format (Hypertext Application Language), what Spring HATEOAS generates."
lines = [
  "`\"status\": \"PAID\"`",
  "`_links`: `self`, `receipt`, `customer`",
]
```

# Going deeper: the key under fire

- Reserve the key before the work, with an INSERT under uniqueness and status "in progress": the 2nd simultaneous request gets 409. With several instances, the database is what locks.
- Store with the key a hash of method, path and body. The same key with another body is a client bug: 422.
- Your transaction doesn't undo a charge at the provider: pass the key on to it and reconcile stuck keys with a job.
- Keep keys longer than the retry window (24 h is common). Retry only on a passing failure: connect, 408, 429, 502, 503, 504.

## armadilha.java

{{quiz:c5-trap-1}}

## Reservation.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Reservation {
    static Map<String, String> keys =
        new ConcurrentHashMap<>();
    static List<String> charges =
        new CopyOnWriteArrayList<>();
    static CountDownLatch checked, saw;

    // check and then insert: two steps
    static String naive(String key)
            throws InterruptedException {
        boolean exists = keys.containsKey(key);
        checked.countDown();
        checked.await(); // both have checked
        if (exists) return "stored";
        charges.add("R$ 250.00");
        keys.put(key, "COMPLETED");
        return "201";
    }

    // reserve before charging: a single step
    static String withReservation(String key)
            throws InterruptedException {
        checked.countDown();
        checked.await(); // they arrive together
        var before = keys.putIfAbsent(key,
            "IN_PROGRESS");
        if (before != null) {
            saw.countDown();
            return "409 " + before;
        }
        saw.await(); // the other arrives midway
        charges.add("R$ 250.00");
        keys.put(key, "COMPLETED");
        return "201";
    }

    interface Route {
        String handle(String key)
            throws InterruptedException;
    }

    static void run(String name, Route route)
            throws Exception {
        keys.clear();
        charges.clear();
        checked = new CountDownLatch(2);
        saw = new CountDownLatch(1);
        var k = "order-981";
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            var a = ex.submit(() -> route.handle(k));
            var b = ex.submit(() -> route.handle(k));
            var r = List.of(a.get(), b.get())
                .stream().sorted().toList();
            System.out.println(name + ": "
                + charges.size() + " charge(s) "
                + r);
        }
    }

    public static void main(String[] args)
            throws Exception {
        run("naive", Reservation::naive);
        run("reservation", Reservation::withReservation);
    }
}
```

```output
naive: 2 charge(s) [201, 201]
reservation: 1 charge(s) [201, 409 IN_PROGRESS]
```

```notes
16 = "The latch forces both to check before either inserts: the race happens on every run."
28 = "putIfAbsent is the UNIQUE of a single JVM. In the database, it's the INSERT that fails."
```

```python name=reservation.py
import threading
from concurrent.futures import ThreadPoolExecutor

keys: dict[str, list[str]] = {}
charges: list[str] = []
checked = threading.Barrier(2)
seen = threading.Event()


# check and then insert: two steps
def naive(key: str) -> str:
    exists = key in keys
    checked.wait()  # both have checked
    if exists:
        return "stored"
    charges.append("R$ 250.00")
    keys[key] = ["COMPLETED"]
    return "201"


# reserve before charging: a single step
def with_reservation(key: str) -> str:
    checked.wait()  # they arrive together
    mine = ["IN_PROGRESS"]
    current = keys.setdefault(key, mine)
    if current is not mine:
        seen.set()
        return f"409 {current[0]}"
    seen.wait()  # the other arrives midway
    charges.append("R$ 250.00")
    mine[0] = "COMPLETED"
    return "201"


def run(name, route) -> None:
    keys.clear()
    charges.clear()
    seen.clear()
    k = "order-981"
    with ThreadPoolExecutor(max_workers=2) as ex:
        r = sorted(ex.map(route, [k, k]))
    print(f"{name}: {len(charges)} charge(s)",
          f"[{', '.join(r)}]")


run("naive", naive)
run("reservation", with_reservation)
```

```output
naive: 2 charge(s) [201, 201]
reservation: 1 charge(s) [201, 409 IN_PROGRESS]
```

```notes
13 = "The barrier makes both check before either inserts: the race happens on every run."
25 = "setdefault on a str key is the UNIQUE of a single process. In the database, it's the INSERT that fails."
```

```go name=reservation.go
package main

import (
	"fmt"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
)

var (
	keys    sync.Map
	charges atomic.Int32
	checked sync.WaitGroup
	seen    chan struct{}
)

// check and then insert: two steps
func naive(key string) string {
	_, exists := keys.Load(key)
	checked.Done()
	checked.Wait() // both have checked
	if exists {
		return "stored"
	}
	charges.Add(1)
	keys.Store(key, "COMPLETED")
	return "201"
}

// reserve before charging: a single step
func withReservation(key string) string {
	checked.Done()
	checked.Wait() // they arrive together
	before, found := keys.LoadOrStore(key,
		"IN_PROGRESS")
	if found {
		close(seen)
		return "409 " + before.(string)
	}
	<-seen // the other arrives midway
	charges.Add(1)
	keys.Store(key, "COMPLETED")
	return "201"
}

func run(name string, route func(string) string) {
	keys.Clear()
	charges.Store(0)
	checked.Add(2)
	seen = make(chan struct{})
	r := make([]string, 2)
	var wg sync.WaitGroup
	for i := range r {
		wg.Go(func() { r[i] = route("order-981") })
	}
	wg.Wait()
	slices.Sort(r)
	fmt.Printf("%s: %d charge(s) [%s]\n",
		name, charges.Load(),
		strings.Join(r, ", "))
}

func main() {
	run("naive", naive)
	run("reservation", withReservation)
}
```

```output
naive: 2 charge(s) [201, 201]
reservation: 1 charge(s) [201, 409 IN_PROGRESS]
```

```notes
22 = "Wait makes both check before either inserts: the race happens on every run."
35 = "LoadOrStore is the UNIQUE of a single process. In the database, it's the INSERT that fails."
```

```typescript name=reservation.ts
const keys = new Map<string, string>();
const charges: string[] = [];

// every call waits here until n calls arrive
function barrier(n: number): () => Promise<void> {
  const gate = Promise.withResolvers<void>();
  return () => {
    if (--n === 0) gate.resolve();
    return gate.promise;
  };
}
let bothArrived = barrier(2);
let saw = Promise.withResolvers<void>();

// check, then insert: two steps
async function naive(key: string): Promise<string> {
  const exists = keys.has(key);
  await bothArrived(); // both have checked
  if (exists) return "saved";
  charges.push("R$ 250.00");
  keys.set(key, "DONE");
  return "201";
}

// reserve before charging: a single step
async function reserve(key: string): Promise<string> {
  await bothArrived(); // they arrive together
  const before = keys.get(key);
  if (before !== undefined) {
    saw.resolve();
    return `409 ${before}`;
  }
  keys.set(key, "IN_PROGRESS");
  await saw.promise; // the other arrives midway
  charges.push("R$ 250.00");
  keys.set(key, "DONE");
  return "201";
}

async function run(name: string,
    route: (key: string) => Promise<string>) {
  keys.clear();
  charges.length = 0;
  bothArrived = barrier(2);
  saw = Promise.withResolvers<void>();
  const k = "order-981";
  const res = await Promise.all([route(k), route(k)]);
  console.log(`${name}: ${charges.length} charge(s) `
    + `[${res.sort().join(", ")}]`);
}

await run("naive", naive);
await run("reservation", reserve);
```

```output
naive: 2 charge(s) [201, 201]
reservation: 1 charge(s) [201, 409 IN_PROGRESS]
```

```notes
18 = "The barrier makes both check before either one inserts: the race happens on every run."
28 = "No `await` from this get to the set, so no other request gets in: the UNIQUE of a single process. In the database, the INSERT fails."
```

```kotlin name=reservation.kt
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.*

val keys = ConcurrentHashMap<String, String>()
val charges = CopyOnWriteArrayList<String>()

// holds each coroutine until all arrive
class Barrier(parties: Int) {
    private val left = AtomicInteger(parties)
    private val open = CompletableDeferred<Unit>()

    suspend fun await() {
        if (left.decrementAndGet() == 0)
            open.complete(Unit)
        open.await()
    }
}

lateinit var checked: Barrier
lateinit var saw: CompletableDeferred<Unit>

// check and then insert: two steps
suspend fun naive(key: String): String {
    val exists = keys.containsKey(key)
    checked.await() // both have checked
    if (exists) return "stored"
    charges += "R$ 250.00"
    keys[key] = "COMPLETED"
    return "201"
}

// reserve before charging: a single step
suspend fun withReservation(key: String): String {
    checked.await() // they arrive together
    val before =
        keys.putIfAbsent(key, "IN_PROGRESS")
    if (before != null) {
        saw.complete(Unit)
        return "409 $before"
    }
    saw.await() // the other arrives midway
    charges += "R$ 250.00"
    keys[key] = "COMPLETED"
    return "201"
}

suspend fun run(
    name: String,
    route: suspend (String) -> String,
) {
    keys.clear()
    charges.clear()
    checked = Barrier(2)
    saw = CompletableDeferred()
    val r = coroutineScope {
        List(2) {
            async(Dispatchers.Default) {
                route("order-981")
            }
        }.awaitAll()
    }.sorted()
    println("$name: ${charges.size} charge(s) $r")
}

fun main() = runBlocking {
    run("naive", ::naive)
    run("reservation", ::withReservation)
}
```

```output
naive: 2 charge(s) [201, 201]
reservation: 1 charge(s) [201, 409 IN_PROGRESS]
```

```notes
27 = "The barrier forces both to check before either inserts: the race happens on every run."
38 = "putIfAbsent is the UNIQUE of a single process. In the database, it's the INSERT that fails."
```

```ruby name=reservation.rb
class Store
  attr_reader :charges

  def initialize
    @keys = {}
    @charges = []
    @lock = Mutex.new
  end

  # check, then insert: two steps
  def naive(key, gate)
    exists = @keys.key?(key)
    gate.call # both have checked
    return "stored" if exists

    charge(key)
  end

  # reserve before charging: a single step
  def with_reservation(key, gate, seen)
    gate.call # they arrive together
    before = reserve(key)
    if before
      seen << true
      return "409 #{before}"
    end
    seen.pop # the other arrives midway
    charge(key)
  end

  private

  def reserve(key)
    @lock.synchronize do
      @keys[key].tap { @keys[key] ||= :in_progress }
    end
  end

  def charge(key)
    @charges << "R$ 250.00"
    @keys[key] = :completed
    "201"
  end
end

# holds every thread until `count` of them arrive
def barrier(count)
  arrived = Thread::Queue.new
  opened = Thread::Queue.new
  lambda do
    arrived << true
    opened.close if arrived.size == count
    opened.pop
  end
end

def run(name)
  store = Store.new
  gate = barrier(2)
  threads = Array.new(2) do
    Thread.new { yield(store, "order-981", gate) }
  end
  replies = threads.map(&:value).sort.join(", ")
  puts "#{name}: #{store.charges.size} charge(s) [#{replies}]"
end

run("naive") { |store, key, gate| store.naive(key, gate) }
seen = Thread::Queue.new
run("reservation") do |store, key, gate|
  store.with_reservation(key, gate, seen)
end
```

```output
naive: 2 charge(s) [201, 201]
reservation: 1 charge(s) [201, 409 in_progress]
```

```notes
13 = "The barrier makes both check before either inserts: the race happens on every run."
35 = "`||=` inside the `Mutex` is the UNIQUE of a single process. In the database, it's the INSERT that fails."
```

## incidente-presa.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Closing the key's loose ends
- Store with the key a **fingerprint**: hash of method, path and body. Same key, other fingerprint: **422**.
- An endpoint that requires a key and didn't get one: **400**.
- Validity **longer than the client's retry window**: date column + cleanup job, or TTL (Time To Live) in Redis.
- Once expired, the key counts as new: the client never reuses a key.
```

```notes
2 = "The 409 and 422 codes come from the IETF (Internet Engineering Task Force) draft for the Idempotency-Key header."
```

```panel
kind = "table"
title = "Which failures deserve a retry"
header = ["Failure", "Repeat?", "Why"]
rows = [
  ["failure to connect", "yes, even POST", "nothing reached the server"],
  ["read timeout", "only idempotent or with a key", "the server may have done it"],
  ["408, 429, 502, 503, 504", "yes, with a wait; POST only with a key", "the proxy may have passed it on and the server done it"],
  ["other 4xx", "no", "they'll fail the same way"],
]
```
