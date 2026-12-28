+++
title = "API design and OpenAPI"
npc = "Copyist Hermengarda"
hello = [
  "Mind the ink, traveler. This parchment is the contract with the neighboring kingdoms.",
  "One comma out of place and their cart breaks down on the road.",
]
after = "A contract is written first, read calmly and changed only with notice."

[techniques.cursor-tiebreaker]
name = "Cursor with a tiebreaker"
desc = "Page \"after the last one seen\" by (created_at, id), not by offset: nothing repeats or vanishes when the list changes."

[techniques.tolerant-enum]
name = "Enum with a default value"
desc = "The client maps an unknown enum value to a default (UNKNOWN), and the contract warns that the list grows."

[techniques.problem-details]
name = "Errors in Problem Details"
desc = "With the status already right, every error body has a single format: application/problem+json with a stable type, which the client handles in code without reading the message."
+++

# Offset or cursor

- Offset says "skip N": the list changes, the client repeats or skips items, the database rereads the skipped.
- Cursor says "after the last one I saw": (created_at, id) doesn't repeat, doesn't skip and costs the same.
- No jump to page N: feeds and exports use a cursor; a small back-office can use offset.

## ideia.md

```md
# Offset or cursor
Every **API** (Application Programming Interface) that lists things paginates. The **SQL** (Structured Query Language) query decides if it's right.
- **Offset**: `LIMIT 20 OFFSET 40` says "skip 40". The database reads and discards the skipped rows. New item at the top: the client rereads. Item gone: it skips.
- **Cursor**: `WHERE (created_at, id) < (:t, :id) ORDER BY created_at DESC, id DESC LIMIT 20` says "after the last one I saw".
- With an index on those columns: no repeats, no skips, every page costs the same. The `id` breaks ties.
- Price: no jump to page N. Spring Data's `Pageable` is offset.
```

```notes
4 = "Like a message board: note the time of the last message, not how many I read."
6 = "Opaque cursor: the client gets the encoded key and sends it back, uninterpreted."
```

```panel
kind = "bars"
title = "Real test: PostgreSQL 16, 1 million rows, offset 500,000"
caption = "The index delivers in order, but can't find position 500,000 without counting."
unit = "index entries read"
items = [
  { label = "Offset", value = 500020.0, color = "erro", text = "500,020 entries, ~36 ms" },
  { label = "Cursor", value = 20.0, color = "ok", text = "20 entries, 0.04 ms" },
]
```

```panel
kind = "text"
track = "ruby"
title = "In Rails"
lines = [
  "`limit` with `offset` pages by position.",
  "Keyset: a `where` on the sort key, in place of `offset`.",
]
```

## Pages.java

```java
import java.util.*;

public class Pages {
    // ids grow over time: newest first
    static TreeSet<Integer> table =
        new TreeSet<>(Comparator.reverseOrder());

    static List<Integer> byOffset(int skip) {
        return table.stream().skip(skip)
            .limit(4).toList();
    }

    static List<Integer> byCursor(int last) {
        return table.stream()
            .filter(id -> id < last)
            .limit(4).toList();
    }

    public static void main(String[] args) {
        for (int i = 1; i <= 12; i++) table.add(i);
        var p1 = byOffset(0);
        System.out.println("page 1:         " + p1);
        table.addAll(List.of(13, 14)); // 2 new
        System.out.println("offset 4:       "
            + byOffset(4) + "  repeats 10 and 9");
        int last = p1.get(p1.size() - 1);
        System.out.println("cursor id < " + last
            + ": " + byCursor(last));
    }
}
```

```output
page 1:         [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repeats 10 and 9
cursor id < 9: [8, 7, 6, 5]
```

```notes
9 = "Deletion shifts too: without 12 and 11 after page 1, offset 4 would skip 8 and 7."
23 = "The new ones push everything two positions."
```

```python name=pages.py
# ids grow over time: newest first
table: list[int] = list(range(12, 0, -1))


def by_offset(skip: int) -> list[int]:
    return table[skip:skip + 4]


def by_cursor(last: int) -> list[int]:
    smaller = (i for i in table if i < last)
    return list(smaller)[:4]


p1 = by_offset(0)
print("page 1:        ", p1)
table[:0] = [14, 13]  # 2 new
print("offset 4:      ",
      by_offset(4), " repeats 10 and 9")
last = p1[-1]
print("cursor id <", last, by_cursor(last))
```

```output
page 1:         [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repeats 10 and 9
cursor id < 9 [8, 7, 6, 5]
```

```notes
6 = "Deletion shifts too: without 12 and 11 after page 1, offset 4 would skip 8 and 7."
16 = "The new ones push everything two positions."
```

```go name=pages.go
package main

import (
	"fmt"
	"slices"
)

// ids grow over time: newest first
var table []int

func byOffset(skip int) []int {
	rest := table[min(skip, len(table)):]
	return slices.Clone(rest[:min(4, len(rest))])
}

func byCursor(last int) []int {
	var page []int
	for _, id := range table {
		if id < last && len(page) < 4 {
			page = append(page, id)
		}
	}
	return page
}

func main() {
	for id := 12; id >= 1; id-- {
		table = append(table, id)
	}
	p1 := byOffset(0)
	fmt.Println("page 1:        ", p1)
	table = slices.Insert(table, 0, 14, 13) // 2 new
	fmt.Println("offset 4:      ",
		byOffset(4), " repeats 10 and 9")
	last := p1[len(p1)-1]
	fmt.Println("cursor id <", last, byCursor(last))
}
```

```output
page 1:         [12 11 10 9]
offset 4:       [10 9 8 7]  repeats 10 and 9
cursor id < 9 [8 7 6 5]
```

```notes
12 = "Deletion shifts too: without 12 and 11 after page 1, offset 4 would skip 8 and 7."
32 = "The new ones push everything two positions."
```

```typescript name=pages.ts
// ids grow over time: newest first
let table: number[] = [];

function insert(...ids: number[]) {
  table = [...table, ...ids].sort((a, b) => b - a);
}

function byOffset(skip: number): number[] {
  return table.slice(skip, skip + 4);
}

function byCursor(last: number): number[] {
  return table.filter((id) => id < last).slice(0, 4);
}

for (let i = 1; i <= 12; i++) insert(i);
const p1 = byOffset(0);
console.log("page 1:        ", p1.join(", "));
insert(13, 14); // 2 new ones
console.log("offset 4:      ",
  byOffset(4).join(", "), " repeats 10 and 9");
const last = p1[p1.length - 1];
console.log(`cursor id < ${last}:`,
  byCursor(last).join(", "));
```

```output
page 1:         12, 11, 10, 9
offset 4:       10, 9, 8, 7  repeats 10 and 9
cursor id < 9: 8, 7, 6, 5
```

```notes
9 = "Deletion shifts too: without 12 and 11 after page 1, offset 4 would skip 8 and 7."
19 = "The new ones push everything two positions."
```

```kotlin name=pages.kt
// ids grow over time: newest first
val table = sortedSetOf<Int>(reverseOrder())

fun byOffset(skip: Int) =
    table.asSequence().drop(skip).take(4).toList()

fun byCursor(last: Int) = table.asSequence()
    .filter { it < last }.take(4).toList()

fun main() {
    table.addAll(1..12)
    val p1 = byOffset(0)
    println("page 1:         $p1")
    table += listOf(13, 14) // 2 new
    println("offset 4:       ${byOffset(4)}"
        + "  repeats 10 and 9")
    val last = p1.last()
    println("cursor id < $last: ${byCursor(last)}")
}
```

```output
page 1:         [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repeats 10 and 9
cursor id < 9: [8, 7, 6, 5]
```

```notes
4 = "Deletion shifts too: without 12 and 11 after page 1, offset 4 would skip 8 and 7."
14 = "The new ones push everything two positions."
```

```ruby name=pages.rb
class Table
  def initialize(ids)
    @ids = []
    insert(ids)
  end

  # ids grow over time: newest first
  def insert(new_ids)
    @ids = (@ids + new_ids).sort.reverse
  end

  def by_offset(skip)
    @ids.drop(skip).take(4)
  end

  def by_cursor(last)
    @ids.select { it < last }.take(4)
  end
end

table = Table.new((1..12).to_a)
p1 = table.by_offset(0)
puts "page 1:         #{p1}"
table.insert([13, 14]) # 2 new
puts "offset 4:       #{table.by_offset(4)}  repeats 10 and 9"
last = p1.last
puts "cursor id < #{last}: #{table.by_cursor(last)}"
```

```output
page 1:         [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repeats 10 and 9
cursor id < 9: [8, 7, 6, 5]
```

```notes
13 = "Deletion shifts too: without 12 and 11 after page 1, offset 4 would skip 8 and 7."
24 = "The new ones push everything two positions."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-exportacao.log

{{quiz:c1-incident-1}}

# Errors have a format

- Every error comes out as Problem Details (RFC 9457, application/problem+json): type, title, status, detail and instance.
- The type is a stable URI the client handles in code; detail explains this case; extensions like traceId are allowed.
- In Spring, ProblemDetail and problemdetails.enabled; a stack trace, SQL and table name never go in the error.

## ideia.md

```md
# Errors have a format
If each **HTTP** (Hypertext Transfer Protocol) endpoint invents its own error, the client handles none.
- **RFC** (Request for Comments) 9457 standardizes the body in **JSON** (JavaScript Object Notation): `application/problem+json`.
- `type` is a stable **URI** (Uniform Resource Identifier) for the kind of problem. The default is `about:blank`.
- `title`, `status`, `detail` and `instance` complete it. Extensions like `traceId` are allowed.
- In Spring Boot, `spring.mvc.problemdetails.enabled=true` also puts the framework's errors (405, 415, unreadable body) in this format.
- Never goes in: stack trace, SQL, table name, which the database exception message often carries. The `traceId` goes in; the rest stays in the log.
```

```notes
3 = "RFC 9457 replaced 7807: the interviewer accepts both names."
```

```panel
kind = "table"
header = ["Field", "For whom", "Example"]
rows = [
  ["`type`", "client code (stable URI)", "`.../charge-not-found`"],
  ["`title`", "summary of the type", "Charge not found"],
  ["`status`", "repeats the response status", "`404`"],
  ["`detail`", "human, this case", "Charge 999 does not exist."],
  ["`instance`", "which occurrence", "`/v1/charges/999`"],
  ["extension", "support and tracing", "`chargeId`, `traceId`"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Errors in Rails"
lines = [
  "`rescue_from` turns the exception into Problem Details.",
  "A verb with no route gets 404, not 405.",
]
```

## ChargeNotFound.java

```java
import java.net.URI;
import org.springframework.http.HttpStatus;
import org.springframework.http.ProblemDetail;
import org.springframework.web.ErrorResponseException;

public class ChargeNotFound
        extends ErrorResponseException {
    ChargeNotFound(long id) {
        super(HttpStatus.NOT_FOUND, problem(id), null);
    }

    static ProblemDetail problem(long id) {
        var p = ProblemDetail.forStatusAndDetail(
            HttpStatus.NOT_FOUND,
            "Charge " + id + " does not exist.");
        p.setType(URI.create("https://api.example.com"
            + "/problems/charge-not-found"));
        p.setTitle("Charge not found");
        p.setProperty("chargeId", id);
        return p;
    }

    public static void main(String[] args) {
        try {
            throw new ChargeNotFound(999);
        } catch (ErrorResponseException e) {
            var b = e.getBody();
            System.out.println(b.getType());
            System.out.println(b.getTitle());
            System.out.println(b.getStatus());
            System.out.println(b.getDetail());
            System.out.println(b.getProperties());
        }
    }
}
```

```output
https://api.example.com/problems/charge-not-found
Charge not found
404
Charge 999 does not exist.
{chargeId=999}
```

```notes
16 = "Stable and documented: the client switches on it, never on the detail."
19 = "An extension allowed by the RFC. In Spring Boot it comes out at the top level of the JSON."
```

```python name=charge_not_found.py
import json

from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from fastapi.testclient import TestClient

BASE = "https://api.example.com/problems/"


class ChargeNotFound(Exception):
    def __init__(self, ident: int) -> None:
        self.ident = ident


app = FastAPI()


@app.exception_handler(ChargeNotFound)
def problem(req: Request,
            e: ChargeNotFound) -> JSONResponse:
    body = {
        "type": BASE + "charge-not-found",
        "title": "Charge not found",
        "status": 404,
        "detail": f"Charge {e.ident} does not exist.",
        "chargeId": e.ident,
    }
    return JSONResponse(
        body, status_code=404,
        media_type="application/problem+json")


@app.get("/v1/charges/{ident}")
def find(ident: int):
    raise ChargeNotFound(ident)


r = TestClient(app).get("/v1/charges/999")
print(r.status_code, r.headers["content-type"])
print(json.dumps(r.json(), indent=2,
                 ensure_ascii=False))
```

```output
404 application/problem+json
{
  "type": "https://api.example.com/problems/charge-not-found",
  "title": "Charge not found",
  "status": 404,
  "detail": "Charge 999 does not exist.",
  "chargeId": 999
}
```

```notes
22 = "Stable and documented: the client switches on it, never on the detail."
26 = "An extension allowed by the RFC: one more field at the top level of the JSON."
30 = "FastAPI's HTTPException answers {\"detail\": ...} as application/json: Problem Details takes your own handler."
```

```go name=charge_not_found.go
package main

import (
	"encoding/json"
	"fmt"
	"net/http"
	"net/http/httptest"
)

type problem struct {
	Type     string `json:"type"`
	Title    string `json:"title"`
	Status   int    `json:"status"`
	Detail   string `json:"detail"`
	ChargeID int    `json:"chargeId"`
}

func notFound(id int) problem {
	return problem{
		Type: "https://api.example.com" +
			"/problems/charge-not-found",
		Title:  "Charge not found",
		Status: http.StatusNotFound,
		Detail: fmt.Sprintf(
			"Charge %d does not exist.", id),
		ChargeID: id,
	}
}

func write(w http.ResponseWriter, p problem) {
	h := w.Header()
	h.Set("Content-Type", "application/problem+json")
	w.WriteHeader(p.Status)
	enc := json.NewEncoder(w)
	enc.SetIndent("", "  ")
	if err := enc.Encode(p); err != nil {
		fmt.Println(err)
	}
}

func main() {
	w := httptest.NewRecorder()
	write(w, notFound(999))
	fmt.Println(w.Code, w.Header().Get("Content-Type"))
	fmt.Print(w.Body)
}
```

```output
404 application/problem+json
{
  "type": "https://api.example.com/problems/charge-not-found",
  "title": "Charge not found",
  "status": 404,
  "detail": "Charge 999 does not exist.",
  "chargeId": 999
}
```

```notes
21 = "Stable and documented: the client switches on it, never on the detail."
15 = "An extension allowed by the RFC: one more field at the top level of the JSON."
33 = "Headers go before WriteHeader, which sends them; later changes are ignored."
```

```typescript name=charge-not-found.ts
type Problem = {
  type: string;
  title: string;
  status: number;
  detail: string;
  [extension: string]: unknown;
};

class ChargeNotFound extends Error {
  readonly problem: Problem;
  constructor(id: number) {
    super(`charge ${id} not found`);
    this.problem = {
      type: "https://api.example.com"
        + "/problems/charge-not-found",
      title: "Charge not found",
      status: 404,
      detail: `Charge ${id} does not exist.`,
      chargeId: id,
    };
  }
}

try {
  throw new ChargeNotFound(999);
} catch (e) {
  if (!(e instanceof ChargeNotFound)) throw e;
  const { type, title, status, detail, ...extensions }
    = e.problem;
  console.log(type);
  console.log(title);
  console.log(status);
  console.log(detail);
  console.log(extensions);
}
```

```output
https://api.example.com/problems/charge-not-found
Charge not found
404
Charge 999 does not exist.
{ chargeId: 999 }
```

```notes
14 = "Stable and documented: the client switches on it, never on detail."
19 = "An extension member, allowed by the RFC: it goes at the top level of the JSON."
```

```kotlin name=charge_not_found.kt
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.http.*
import io.ktor.server.application.install
import io.ktor.server.plugins.statuspages.StatusPages
import io.ktor.server.response.respondText
import io.ktor.server.routing.*
import io.ktor.server.testing.testApplication
import kotlinx.serialization.json.*

const val BASE = "https://api.example.com/problems/"

class ChargeNotFound(val id: Long) :
    RuntimeException()

fun problem(id: Long) = buildJsonObject {
    put("type", BASE + "charge-not-found")
    put("title", "Charge not found")
    put("status", 404)
    put("detail", "Charge $id does not exist.")
    put("chargeId", id)
}

fun main() = testApplication {
    install(StatusPages) {
        exception<ChargeNotFound> { call, e ->
            call.respondText(
                problem(e.id).toString(),
                ContentType.Application.ProblemJson,
                HttpStatusCode.NotFound,
            )
        }
    }
    routing {
        get("/v1/charges/{id}") {
            val id = call.parameters["id"]!!.toLong()
            throw ChargeNotFound(id)
        }
    }
    val r = client.get("/v1/charges/999")
    val type = r.contentType()?.withoutParameters()
    println("${r.status.value} $type")
    Json.parseToJsonElement(r.bodyAsText()).jsonObject
        .forEach { (field, v) -> println("$field: $v") }
}
```

```output
404 application/problem+json
type: "https://api.example.com/problems/charge-not-found"
title: "Charge not found"
status: 404
detail: "Charge 999 does not exist."
chargeId: 999
```

```notes
17 = "Stable and documented: the client switches on it, never on the detail."
21 = "An extension allowed by the RFC, at the top level of the JSON."
```

```ruby name=charge_not_found.rb
require "rails"
require "action_controller/railtie"
require "rack/mock"
require "json"

class ChargeNotFound < StandardError
  attr_reader :id

  def initialize(id)
    @id = id
    super("Charge #{id} does not exist.")
  end
end

class ChargesController < ActionController::API
  rescue_from ChargeNotFound, with: :charge_not_found

  def show
    raise ChargeNotFound, params[:id].to_i
  end

  private

  def charge_not_found(error)
    render json: problem_for(error), status: :not_found,
           content_type: "application/problem+json"
  end

  def problem_for(error)
    {
      type: "https://api.example.com/problems/charge-not-found",
      title: "Charge not found",
      status: 404,
      detail: error.message,
      chargeId: error.id
    }
  end
end

routes = ActionDispatch::Routing::RouteSet.new
routes.draw { get "/v1/charges/:id", to: ChargesController.action(:show) }
response = Rack::MockRequest.new(routes).get("/v1/charges/999")
puts "#{response.status} #{response.media_type}"
puts JSON.pretty_generate(JSON.parse(response.body))
```

```output
404 application/problem+json
{
  "type": "https://api.example.com/problems/charge-not-found",
  "title": "Charge not found",
  "status": 404,
  "detail": "Charge 999 does not exist.",
  "chargeId": 999
}
```

```notes
26 = "`render json:` alone answers application/json: the Problem Details media type is yours to set."
31 = "Stable and documented: the client switches on it, never on the detail."
35 = "An extension allowed by the RFC: one more field at the top level of the JSON."
```

```panel
kind = "table"
title = "Real responses from the application"
caption = "The 405 came from Spring itself because spring.mvc.problemdetails.enabled=true."
header = ["Request", "Response"]
rows = [
  ["`GET /v1/charges/999`", "**404** `application/problem+json`: `{\"type\":\".../charge-not-found\",\"title\":\"Charge not found\",\"status\":404,\"detail\":\"Charge 999 does not exist.\",\"instance\":\"/v1/charges/999\",\"chargeId\":999}`"],
  ["`DELETE /v1/charges/999`", "**405**, header `Allow: GET`: `{\"type\":\"about:blank\",\"title\":\"Method Not Allowed\",\"status\":405,\"detail\":\"Method 'DELETE' is not supported.\",\"instance\":\"/v1/charges/999\"}`"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Changing without breaking

- Compatible means adding; removing, renaming, retyping, making required or sending null breaks.
- A new enum value breaks the strict reader: the contract warns the list grows; the client maps the unknown to a default.
- An unavoidable break becomes a new version beside the old, with Deprecation and Sunset, measuring who still calls.

## ideia.md

```md
# Changing without breaking
- **Compatible** means adding: an optional response field, a new endpoint, an optional parameter.
- **Incompatible**: removing, renaming, changing the type, making required, sending `null`.
- Catch: a new enum value in the response. Jackson fails on a value it doesn't know.
- A good client is a **tolerant reader**: it ignores unknown fields and maps a new value to a default.
- Unavoidable break: a new version beside the old, `Deprecation`, `Sunset` and `Link` notices, measure who still calls, then switch off.
```

```notes
4 = "The schema is still valid, but the strict client isn't: \"compatible\" depends on who reads."
6 = "Example: Sunset: Mon, 01 Feb 2027 00:00:00 GMT."
```

```panel
kind = "table"
caption = "The deprecation discipline matters more than the place."
header = ["Where the version lives", "Example", "For", "Against"]
rows = [
  ["Path", "`GET /v2/charges`", "Visible in logs and browser; easy to route at the gateway", "The \"same\" charge, two URIs"],
  ["Own header", "`Api-Version: 2026-10-01`", "Stable URIs; versioning by date", "Invisible in links; cache needs `Vary`"],
  ["Media type", "`Accept: application/vnd.example.v2+json`", "Aligned with HTTP: version belongs to the representation", "Harder to test and document"],
]
```

## NewEnum.java

```java
import com.fasterxml.jackson.databind.*;
import com.fasterxml.jackson.databind.exc.*;
import com.fasterxml.jackson.databind.json.JsonMapper;

public class NewEnum {
    enum Status { PENDING, PAID }
    record Charge(long id, Status status) {}

    public static void main(String[] args)
            throws Exception {
        // it's what Spring Boot already does
        var m = JsonMapper.builder().disable(
            DeserializationFeature
                .FAIL_ON_UNKNOWN_PROPERTIES).build();
        System.out.println(m.readValue(
            "{\"id\":1,\"status\":\"PAID\","
            + "\"newField\":\"x\"}", Charge.class));
        try {
            m.readValue("{\"id\":1,"
                + "\"status\":\"REVERSED\"}",
                Charge.class);
        } catch (InvalidFormatException e) {
            var msg = e.getOriginalMessage();
            System.out.println(msg.substring(
                msg.indexOf("not one")));
        }
    }
}
```

```output
Charge[id=1, status=PAID]
not one of the values accepted for Enum class: [PAID, PENDING]
```

```notes
12 = "A plain new ObjectMapper() already fails on the new field."
22 = "For the backend it was just one more value."
```

```python name=new_enum.py
from enum import StrEnum

from pydantic import BaseModel, ValidationError


class Status(StrEnum):
    PENDING = "PENDING"
    PAID = "PAID"


class Charge(BaseModel):
    id: int
    status: Status


body = '{"id":1,"status":"PAID","newField":"x"}'
c = Charge.model_validate_json(body)
print(c.id, c.status)
try:
    body = '{"id":1,"status":"REVERSED"}'
    Charge.model_validate_json(body)
except ValidationError as e:
    print(e.errors()[0]["msg"])
```

```output
1 PAID
Input should be 'PENDING' or 'PAID'
```

```notes
13 = "A str would accept REVERSED silently; the enum does not."
17 = "Pydantic ignores unknown fields by default; extra=\"forbid\" in model_config would reject newField."
20 = "For the backend it was just one more value."
```

```go name=new_enum.go
package main

import (
	"encoding/json"
	"fmt"
)

type Status string

func (s *Status) UnmarshalText(b []byte) error {
	switch v := Status(b); v {
	case "PENDING", "PAID":
		*s = v
		return nil
	}
	return fmt.Errorf("unknown status %q", b)
}

type charge struct {
	ID     int    `json:"id"`
	Status Status `json:"status"`
}

func main() {
	var c charge
	body := `{"id":1,"status":"PAID","newField":"x"}`
	err := json.Unmarshal([]byte(body), &c)
	fmt.Println(c, err)
	body = `{"id":1,"status":"REVERSED"}`
	fmt.Println(json.Unmarshal([]byte(body), &c))
}
```

```output
{1 PAID} <nil>
unknown status "REVERSED"
```

```notes
10 = "A plain string type would take REVERSED in silence: this method makes the reader strict."
26 = "An unknown field is ignored unless the decoder calls DisallowUnknownFields."
30 = "For the backend it was just one more value."
```

```typescript name=new-enum.ts
import { z } from "zod";

const Charge = z.object({
  id: z.number(),
  status: z.enum(["PENDING", "PAID"]),
});

console.log(Charge.parse(JSON.parse(
  '{"id":1,"status":"PAID","newField":"x"}')));

const result = Charge.safeParse(JSON.parse(
  '{"id":1,"status":"REVERSED"}'));
if (!result.success)
  console.log(result.error.issues[0]?.message);
```

```output
{ id: 1, status: 'PAID' }
Invalid option: expected one of "PENDING"|"PAID"
```

```notes
3 = "`z.object` drops unknown fields; a `z.strictObject` would fail already on the new field."
13 = "For the backend it was just one more value."
```

```kotlin name=new_enum.kt
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json

enum class Status { PENDING, PAID }

@Serializable
data class Charge(val id: Long, val status: Status)

fun main() {
    val json = Json { ignoreUnknownKeys = true }
    println(json.decodeFromString<Charge>(
        """{"id":1,"status":"PAID","newField":"x"}"""))
    try {
        println(json.decodeFromString<Charge>(
            """{"id":1,"status":"REVERSED"}"""))
    } catch (e: SerializationException) {
        println(e.message!!.lineSequence().first())
    }
}
```

```output
Charge(id=1, status=PAID)
Status does not contain element with name 'REVERSED' at path $.status
```

```notes
11 = "The default `Json` already fails on the new field. It has other switches too, such as `coerceInputValues` and `isLenient`."
```

```ruby name=new_enum.rb
require "json"

STATUSES = { "PENDING" => :pending, "PAID" => :paid }.freeze
Charge = Data.define(:id, :status)

def parse_charge(text)
  fields = JSON.parse(text)
  status = STATUSES.fetch(fields.fetch("status"))
  Charge.new(id: fields.fetch("id"), status: status)
end

puts parse_charge('{"id":1,"status":"PAID","newField":"x"}')
begin
  puts parse_charge('{"id":1,"status":"REVERSED"}')
rescue KeyError => e
  puts e.message
end
```

```output
#<data Charge id=1, status=:paid>
key not found: "REVERSED"
```

```notes
8 = "`fetch` is strict; `[]` would answer nil."
9 = "Unfetched fields are ignored."
14 = "For the backend it was just one more value."
```

## incidente-estornada.log

{{quiz:c3-incident-1}}

# The contract in writing

- OpenAPI describes the API in YAML or JSON; documentation, generated clients, mocks and tests come out of it.
- Code-first (springdoc reads the controllers) or design-first (contract reviewed beforehand): I choose by the consumer.
- The generated document lies if the code doesn't say everything (a 404 without @Content); CI catches a break by comparing with the published one.

## ideia.md

```md
# The contract in writing
**OpenAPI** describes the API in **YAML** (YAML Ain't Markup Language) or JSON: paths, parameters, bodies, responses, schemas. Documentation, clients, mocks and tests come out of it. Swagger now names the tools.
- **Code-first**: springdoc reads the controllers and publishes `/v3/api-docs`. A response annotated without `content` gets the return type's schema.
- **Design-first**: the team writes and reviews the YAML before the code.
- I choose by consumer: public or cross-team API, design-first; one team's internal API, code-first.
- In both, the generated document is a reviewed artifact. **CI** (Continuous Integration) compares it with the published one and fails on a break.
```

```notes
3 = "springdoc 2.x is the Spring Boot 3 line; 3.x follows Boot 4."
4 = "Code-first is the blueprint drawn after the building: a manual, but nobody could weigh in."
```

```panel
kind = "table"
header = ["", "Code-first", "Design-first"]
rows = [
  ["Who writes first", "the code", "the contract (YAML)"],
  ["Strength", "always up to date; fast", "consumers weigh in early; mocks early"],
  ["Risk", "an unreviewed contract, which can lie", "code drifts without CI validation"],
]
```

```panel
kind = "text"
track = "ruby"
title = "In Ruby"
lines = [
  "rswag writes the OpenAPI file from request specs: code-first.",
  "committee checks requests and responses against the file.",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## api-docs.yaml

```yaml
openapi: 3.1.0
paths:
  /v1/charges:
    get:
      parameters:
      - name: cursor
        in: query
        description: Opaque cursor of the previous page
        schema:
          type: string
      - name: limit
        in: query
        schema:
          type: integer
          default: 20
  /v1/charges/{id}:
    get:
      responses:
        "200":
          description: Charge found
          content:
            application/json:
              schema:
                $ref: "#/components/schemas/Charge"
        "404":
          description: Charge does not exist
          content:
            application/problem+json:
              schema:
                $ref: "#/components/schemas/ProblemDetail"
```

```notes
1 = "Feeds the Swagger screen, the client generator and the diff in CI."
8 = "The contract says opaque: the client sends it back, doesn't interpret it."
24 = "Each class becomes a schema in components by its simple name, without the package."
25 = "Now the error from ch. 2 is documented."
```

## incidente-esquema.txt

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- Opaque is a promise, not protection: I sign the cursor with HMAC, tie filters and ordering into it and answer 400 if it doesn't match.
- In Spring Data, ScrollPosition and Window do keyset without SQL; total and "page 50" are expensive, so I offer hasNext.
- The OpenAPI diff catches a new enum; the contract test only if someone exercises the value. Spring 7 versions in the mapping.

## contrato.md

```md
# The contract in the pipeline
- **Diff in CI**: `oasdiff` compares the new OpenAPI with the published one and fails on a removed field, a new required parameter or a changed type.
- The `response-property-enum-value-added` rule treats a new enum value in a response as a break.
- **Consumer contract test** (Pact, Spring Cloud Contract): each consumer records what it expects. It only catches the enum if some test exercises the value.
- **Spring 7 (Boot 4)** versions in the mapping: `@GetMapping(version = "1.1")`.
- The version comes from a header, query, media type or path: `configureApiVersioning` or `spring.mvc.apiversion.use.header`.
- Base `"1.2+"` matches 1.2 and the supported ones above. No version and no default: 400. The `StandardApiVersionDeprecationHandler` adds `Deprecation`, `Sunset` and `Link`.
```

```panel
kind = "flow"
title = "A contract break in the pipeline"
steps = [
  "Change in the code",
  "springdoc generates the YAML",
  "oasdiff against the published one",
  "Build fails on a break",
]
```

```panel
kind = "text"
track = "ruby"
title = "Versioning in Rails"
lines = [
  "`namespace :v1` versions by path.",
  "By header: `constraints` on the route.",
]
```

## incidente-cursor.log

{{quiz:c5-incident-1}}

## WindowScroll.java

```java
import java.util.*;
import org.springframework.data.domain.*;
import org.springframework.data.support.WindowIterator;

public class WindowScroll {
    record Charge(long id, String status) {}

    static final List<Charge> TABLE = List.of(
        new Charge(10, "PAID"),
        new Charge(9, "PAID"),
        new Charge(8, "PAID"),
        new Charge(7, "PAID"),
        new Charge(6, "PAID"),
        new Charge(5, "PAID"));

    // fake repository: keyset by id
    static Window<Charge> findFirst4ByStatusOrderById(
            String status, ScrollPosition pos) {
        long before = Long.MAX_VALUE;
        if (pos instanceof KeysetScrollPosition k
                && !k.getKeys().isEmpty())
            before = (Long) k.getKeys().get("id");
        long cutoff = before;
        var items = TABLE.stream()
            .filter(c -> c.status().equals(status))
            .filter(c -> c.id() < cutoff)
            .limit(4).toList();
        return Window.from(items, i -> ScrollPosition
            .forward(Map.of("id", items.get(i).id())),
            items.size() == 4);
    }

    public static void main(String[] args) {
        var it = WindowIterator
            .of(p -> findFirst4ByStatusOrderById(
                "PAID", p))
            .startingAt(ScrollPosition.keyset());
        it.forEachRemaining(c ->
            System.out.println("charge " + c.id()));
    }
}
```

```output
charge 10
charge 9
charge 8
charge 7
charge 6
charge 5
```

```notes
17 = "In Spring Data, the findFirst4 in the method name sets the window limit."
26 = "A null sort column breaks the row comparison."
29 = "Spring appends the primary key to the end of the ordering: the tiebreaker from ch. 1."
```

```python name=window_scroll.py
import math
from collections.abc import Iterator
from dataclasses import dataclass
from itertools import islice


@dataclass(frozen=True)
class Charge:
    id: int
    status: str


TABLE = [Charge(i, "PAID") for i in range(10, 4, -1)]


# fake repository: keyset by id
def page_after(status: str, before: float
               ) -> tuple[list[Charge], bool]:
    found = (c for c in TABLE
             if c.status == status and c.id < before)
    rows = list(islice(found, 5))
    return rows[:4], len(rows) > 4


def scroll(status: str) -> Iterator[Charge]:
    before, more = math.inf, True
    while more:
        page, more = page_after(status, before)
        for c in page:
            yield c
            before = c.id


for c in scroll("PAID"):
    print("charge", c.id)
```

```output
charge 10
charge 9
charge 8
charge 7
charge 6
charge 5
```

```notes
20 = "With another sort column, id still goes at the end: the tiebreaker from ch. 1."
21 = "Reading one row past the page tells whether there is more: in SQL, LIMIT 5."
31 = "The cursor is the last id seen. A null sort column would break the comparison."
```

```go name=window_scroll.go
package main

import (
	"fmt"
	"iter"
	"math"
)

type charge struct {
	id     int
	status string
}

var table = []charge{
	{10, "PAID"}, {9, "PAID"}, {8, "PAID"},
	{7, "PAID"}, {6, "PAID"}, {5, "PAID"},
}

// fake repository: keyset by id
func pageAfter(status string,
	before int) (page []charge, more bool) {
	for _, c := range table {
		if c.status == status && c.id < before {
			page = append(page, c)
		}
		if len(page) == 4 {
			return page, true
		}
	}
	return page, false
}

func scroll(status string) iter.Seq[charge] {
	return func(yield func(charge) bool) {
		before, more := math.MaxInt, true
		for more {
			var page []charge
			page, more = pageAfter(status, before)
			for _, c := range page {
				if !yield(c) {
					return
				}
				before = c.id
			}
		}
	}
}

func main() {
	for c := range scroll("PAID") {
		fmt.Println("charge", c.id)
	}
}
```

```output
charge 10
charge 9
charge 8
charge 7
charge 6
charge 5
```

```notes
26 = "The limit of 4 is the page size: in SQL it would be LIMIT 4."
43 = "The cursor is the last id seen. A null sort column would break the comparison."
23 = "With another sort column, id still goes at the end: the tiebreaker from ch. 1."
```

```typescript name=window-scroll.ts
type Charge = { id: number; status: string };
type Slice = { items: Charge[]; hasNext: boolean };

const TABLE: Charge[] = [10, 9, 8, 7, 6, 5]
  .map((id) => ({ id, status: "PAID" }));
const PAGE_SIZE = 4;

// fake repository: keyset on id, newest first
async function findByStatus(status: string,
    before: number): Promise<Slice> {
  const rows = TABLE
    .filter((c) => c.status === status)
    .filter((c) => c.id < before);
  return {
    items: rows.slice(0, PAGE_SIZE),
    hasNext: rows.length > PAGE_SIZE,
  };
}

async function* scroll(status: string) {
  let before = Number.MAX_SAFE_INTEGER;
  while (true) {
    const { items, hasNext } =
      await findByStatus(status, before);
    yield* items;
    if (!hasNext) return;
    before = items[items.length - 1].id;
  }
}

for await (const c of scroll("PAID"))
  console.log(`charge ${c.id}`);
```

```output
charge 10
charge 9
charge 8
charge 7
charge 6
charge 5
```

```notes
6 = "The size of each window is a fixed limit, decided by the server."
13 = "A null sort column breaks the row comparison."
27 = "The id is unique, so it works alone. Sorting by another column, add the primary key at the end: the tiebreaker of ch. 1."
```

```kotlin name=window_scroll.kt
data class Charge(val id: Long, val status: String)

val TABLE = (10L downTo 5L).map { Charge(it, "PAID") }

// fake repository: keyset by id
fun pageAfter(
    status: String,
    before: Long,
): Pair<List<Charge>, Boolean> {
    val rows = TABLE.asSequence()
        .filter { it.status == status && it.id < before }
        .take(5).toList()
    return rows.take(4) to (rows.size > 4)
}

fun scroll(status: String) = sequence {
    var before = Long.MAX_VALUE
    do {
        val (page, more) = pageAfter(status, before)
        yieldAll(page)
        if (more) before = page.last().id
    } while (more)
}

fun main() {
    for (c in scroll("PAID"))
        println("charge ${c.id}")
}
```

```output
charge 10
charge 9
charge 8
charge 7
charge 6
charge 5
```

```notes
12 = "Asks for one more than the page, just to know whether there is another."
21 = "The cursor is the id of the last row delivered."
```

```ruby name=window_scroll.rb
Charge = Data.define(:id, :status)
TABLE = 10.downto(5).map { Charge.new(it, "PAID") }.freeze

# fake repository: keyset by id
def page_after(status, before)
  rows = TABLE.select { it.status == status && it.id < before }.first(5)
  [rows.first(4), (rows[3].id if rows.size > 4)]
end

def scroll(status)
  Enumerator.new do |out|
    before = Float::INFINITY
    while before
      page, before = page_after(status, before)
      page.each { out << it }
    end
  end
end

scroll("PAID").each { puts "charge #{it.id}" }
```

```output
charge 10
charge 9
charge 8
charge 7
charge 6
charge 5
```

```notes
6 = "Asks for one more than the page, just to know whether there is another."
7 = "The cursor is the id of the last row delivered. A null sort column would break the comparison."
```

```panel
kind = "table"
caption = "In PostgreSQL each transaction sees its own version of the rows, so there's no cheap counter: COUNT scans everything on each request."
header = ["", "Page", "Slice", "Window"]
rows = [
  ["Strategy", "offset", "offset", "keyset"],
  ["COUNT per page", "yes", "no", "no"],
  ["Knows if there's more", "yes", "yes (hasNext)", "yes (hasNext)"],
]
```
