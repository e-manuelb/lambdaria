+++
title = "HTTP cache"
npc = "Meter Reader Severino Ponteiro"
hello = [
  "I read the meter and note the time. Until the next round, the reading stands.",
  "Expired? I ask the meter if it changed. I don't copy the whole panel again.",
]
after = "A public reading goes on the main board. Each house's own stays with its owner."

[techniques.private-or-no-store]
name = "Private or no-store"
desc = "A response with user data carries private or no-store, so the shared CDN never keeps it."

[techniques.version-etag]
name = "ETag from the row version"
desc = "ETag taken from the row version: the same on every instance, and the 304 goes out without building the body (in Spring, @Version and checkNotModified)."

[techniques.vary-header]
name = "Vary on what changes"
desc = "If the response changes by Origin or Accept-Encoding, Vary puts that header in the CDN key; never Vary: Cookie."
+++

# Fresh, stale and the 304

- Fresh (age < max-age): the cache answers without talking to the origin. max-age is the maximum delay I accept seeing.
- Stale: the cache sends the ETag in If-None-Match. Match: 304 with no body and the lifetime renews; no match: 200 with the new body.
- The 304 saves the body, not the round trip. Only max-age saves the trip.
- no-cache stores and revalidates on every use; no-store doesn't store. I always declare Cache-Control.

## ideia.md

```md
# A validity label on the response
- On the **HTTP** (Hypertext Transfer Protocol) response, **Cache-Control** is the date on the milk. `max-age=60`: for 60 s the copy is **fresh** and nobody asks the origin.
- Past the lifetime, the copy is **stale**: the cache revalidates with `If-None-Match` and the **ETag** (Entity Tag). Match, and a **304** comes back with no body. No match, and a 200 comes back with the new body.
- **The 304 saves the body, not the RTT** (Round-Trip Time). Only max-age saves the trip.
- **no-cache** stores, but revalidates on every use. **no-store** doesn't store.
```

```notes
2 = "With no declared lifetime, the cache uses a heuristic: a fraction of the age since Last-Modified."
3 = "Last-Modified and If-Modified-Since do the same with a date of 1 s resolution. With both, the ETag rules."
```

```panel
kind = "table"
title = "Three ways to serve"
header = ["Situation", "Who answers", "Body", "Trip"]
rows = [
  ["fresh", "the cache", "0", "none"],
  ["stale and same", "304", "0", "1 RTT"],
  ["stale and changed", "200", "whole", "1 RTT"],
]
```

## Revalidate.java

```java
public class Revalidate {
    static int version = 7; // the row's @Version
    static String storedEtag; // in the browser
    static long freshUntil = -1; // max-age=60

    static String origin(String ifNoneMatch) {
        String etag = "\"42-v" + version + "\"";
        if (etag.equals(ifNoneMatch))
            return "304 " + etag; // no body
        return "200 " + etag;     // whole body
    }

    static void get(long t) {
        System.out.printf("t=%3ds  ", t);
        if (t < freshUntil) {
            System.out.println("fresh, uses "
                + storedEtag);
            return;
        }
        String request = storedEtag == null
            ? "GET"
            : "If-None-Match: " + storedEtag;
        String r = origin(storedEtag);
        storedEtag = r.substring(4);
        freshUntil = t + 60; // 200 and 304 renew
        System.out.println(request + " -> " + r);
    }

    public static void main(String[] args) {
        get(0);
        get(30);
        get(90);
        version = 8; // price changes at the origin
        get(120);    // still fresh: old price
        get(160);
    }
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresh, uses "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresh, uses "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
25 = "The 304 also renews the lifetime: the copy gains another 60 s without downloading anything."
34 = "The price changed at 120 s, but the copy is fresh: nobody asks. max-age = maximum delay."
```

```python name=revalidate.py
version = 7  # the row's version column
stored_etag = None  # in the browser
fresh_until = -1  # max-age=60


def origin(if_none_match: str | None) -> tuple[int, str]:
    etag = f'"42-v{version}"'
    if etag == if_none_match:
        return 304, etag  # no body
    return 200, etag  # whole body


def get(t: int) -> None:
    global stored_etag, fresh_until
    print(f"t={t:3}s  ", end="")
    if t < fresh_until:
        print(f"fresh, uses {stored_etag}")
        return
    request = (
        f"If-None-Match: {stored_etag}" if stored_etag else "GET"
    )
    status, stored_etag = origin(stored_etag)
    fresh_until = t + 60  # 200 and 304 renew
    print(f"{request} -> {status} {stored_etag}")


get(0)
get(30)
get(90)
version = 8  # price changes at the origin
get(120)  # still fresh: old price
get(160)
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresh, uses "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresh, uses "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
23 = "The 304 also renews the lifetime: the copy gains another 60 s without downloading anything."
30 = "The price changed at 120 s, but the copy is fresh: nobody asks. max-age = maximum delay."
```

```go name=revalidate.go
package main

import "fmt"

var (
	version    = 7    // the row's version column
	storedETag string // in the browser
	freshUntil = -1   // max-age=60
)

func origin(ifNoneMatch string) (int, string) {
	etag := fmt.Sprintf(`"42-v%d"`, version)
	if etag == ifNoneMatch {
		return 304, etag // no body
	}
	return 200, etag // whole body
}

func get(t int) {
	fmt.Printf("t=%3ds  ", t)
	if t < freshUntil {
		fmt.Println("fresh, uses", storedETag)
		return
	}
	request := "GET"
	if storedETag != "" {
		request = "If-None-Match: " + storedETag
	}
	status, etag := origin(storedETag)
	storedETag = etag
	freshUntil = t + 60 // 200 and 304 renew
	fmt.Println(request, "->", status, etag)
}

func main() {
	get(0)
	get(30)
	get(90)
	version = 8 // price changes at the origin
	get(120)    // still fresh: old price
	get(160)
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresh, uses "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresh, uses "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
31 = "The 304 also renews the lifetime: the copy gains another 60 s without downloading anything."
39 = "The price changed at 120 s, but the copy is fresh: nobody asks. max-age = maximum delay."
```

```typescript name=revalidate.ts
let version = 7; // the row's version column
let storedEtag: string | undefined; // in the browser
let freshUntil = -1; // max-age=60

function origin(ifNoneMatch?: string): { status: number; etag: string } {
  const etag = `"42-v${version}"`;
  if (etag === ifNoneMatch) return { status: 304, etag }; // no body
  return { status: 200, etag }; // whole body
}

function fetchIt(t: number): void {
  const time = `t=${String(t).padStart(3)}s  `;
  if (t < freshUntil) {
    console.log(`${time}fresh, uses ${storedEtag}`);
    return;
  }
  const request = storedEtag ? `If-None-Match: ${storedEtag}` : "GET";
  const { status, etag } = origin(storedEtag);
  storedEtag = etag;
  freshUntil = t + 60; // 200 and 304 renew it
  console.log(`${time}${request} -> ${status} ${etag}`);
}

fetchIt(0);
fetchIt(30);
fetchIt(90);
version = 8; // price changes at the origin
fetchIt(120); // still fresh: old price
fetchIt(160);
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresh, uses "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresh, uses "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
20 = "The 304 also renews the deadline: the copy gets 60 more seconds without downloading anything."
28 = "The price changed at 120 s, but the copy is fresh: nobody asks. max-age = maximum delay."
```

```kotlin name=revalidate.kt
var version = 7 // the row's @Version
var storedEtag: String? = null // in the browser
var freshUntil = -1 // max-age=60

fun origin(ifNoneMatch: String?): Pair<Int, String> {
    val etag = "\"42-v$version\""
    // a 304 has no body; a 200 has the whole body
    return (if (etag == ifNoneMatch) 304 else 200) to etag
}

fun fetch(t: Int) {
    print("t=%3ds  ".format(t))
    if (t < freshUntil) return println("fresh, uses $storedEtag")
    val request =
        storedEtag?.let { "If-None-Match: $it" } ?: "GET"
    val (status, etag) = origin(storedEtag)
    storedEtag = etag
    freshUntil = t + 60 // 200 and 304 renew it
    println("$request -> $status $etag")
}

fun main() {
    fetch(0)
    fetch(30)
    fetch(90)
    version = 8 // the price changes at the origin
    fetch(120) // still fresh: old price
    fetch(160)
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresh, uses "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresh, uses "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
18 = "A 304 also renews the deadline: the copy gets 60 more s with nothing downloaded."
26 = "The price changed at 120 s, but the copy is fresh: nobody asks. max-age = maximum delay."
```

```cpp name=revalidate.cpp
#include <print>
#include <string>
#include <utility>

int version = 7;         // the row's version column
std::string stored_etag; // in the browser
int fresh_until = -1;    // max-age=60

std::pair<int, std::string> origin(const std::string& if_none_match) {
    std::string etag = "\"42-v" + std::to_string(version) + "\"";
    if (etag == if_none_match) {
        return {304, etag}; // no body
    }
    return {200, etag}; // whole body
}

void get(int t) {
    std::print("t={:3}s  ", t);
    if (t < fresh_until) {
        std::println("fresh, uses {}", stored_etag);
        return;
    }
    std::string request = stored_etag.empty() ? "GET" : "If-None-Match: " + stored_etag;
    auto [status, etag] = origin(stored_etag);
    stored_etag = etag;
    fresh_until = t + 60; // 200 and 304 renew
    std::println("{} -> {} {}", request, status, etag);
}

int main() {
    get(0);
    get(30);
    get(90);
    version = 8; // price changes at the origin
    get(120);    // still fresh: old price
    get(160);
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresh, uses "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresh, uses "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
26 = "A 304 also renews the deadline: the copy gets 60 more s with nothing downloaded."
34 = "The price changed at 120 s, but the copy is fresh: nobody asks. max-age = maximum delay."
```

```ruby name=revalidate.rb
class Origin
  attr_accessor :version # the row's lock_version

  def initialize(version)
    @version = version
  end

  def respond(if_none_match)
    etag = %("42-v#{version}")
    return [304, etag] if if_none_match == etag # no body

    [200, etag] # whole body
  end
end

class Browser
  def initialize(origin)
    @origin = origin
    @etag = nil
    @fresh_until = -1 # max-age=60
  end

  def get(now)
    stamp = "t=#{now.to_s.rjust(3)}s  "
    return puts "#{stamp}fresh, uses #{@etag}" if now < @fresh_until

    request = @etag ? "If-None-Match: #{@etag}" : "GET"
    status, @etag = @origin.respond(@etag)
    @fresh_until = now + 60 # 200 and 304 both renew
    puts "#{stamp}#{request} -> #{status} #{@etag}"
  end
end

origin = Origin.new(7)
browser = Browser.new(origin)
[0, 30, 90].each { browser.get(it) }
origin.version = 8 # the price changes at the origin
browser.get(120) # still fresh: old price
browser.get(160)
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresh, uses "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresh, uses "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
29 = "A 304 also renews the lifetime: the copy gets 60 more seconds without downloading anything."
37 = "The price changed at 120 s, but the copy is fresh: nobody asks. max-age is the maximum delay."
```

## incidente-catalogo.log

{{quiz:c1-incident-1}}

# Who may store it: browser or CDN

- A shared cache serves many people: a response with user data goes out with private or no-store.
- The RFC only protects the request with Authorization. A cookie session has no such protection, and that's where it leaks.
- s-maxage gives the CDN a longer lifetime than the browser's. If the response changes by Origin, Vary goes in the key.
- In Spring, each route declares its policy with CacheControl.

## ideia.md

```md
# Who stores your API's response?
- The **API** (Application Programming Interface) talks to a browser, which serves one person, or to a **CDN** (Content Delivery Network), which serves many.
- `private`: only the browser stores it. `public`: anyone. `s-maxage`: a lifetime for shared caches only.
- **RFC** (Request for Comments) 9111 only protects a request with `Authorization` on its own. A session by **cookie** has no protection.
- The cache key is the **URL** (Uniform Resource Locator) plus the headers named in **Vary**.
- **Purge** removes something from the CDN before the lifetime.
```

```notes
3 = "s-maxage applies to every shared cache, not just the CDN (see the extra)."
```

```panel
kind = "table"
title = "Which policy goes on each route"
header = ["Route", "Cache-Control", "Why"]
rows = [
  ["catalog", "`public, max-age=60, s-maxage=300`", "same for everyone; the CDN holds it longer"],
  ["/me/orders", "`private, no-cache`", "logged-in user's data"],
  ["statement", "`no-store`", "sensitive, doesn't go to disk"],
  ["index.html", "`no-cache` + ETag", "always revalidates; points to the new deploy"],
  ["app.3f9a1c.js", "`public, max-age=31536000, immutable`", "the hash in the name changes on every build"],
]
```

## Policies.java

```java
import static java.time.Duration.*;
import org.springframework.http.CacheControl;

public class Policies {
    static void route(String name, CacheControl c) {
        System.out.println(name + "  "
            + c.getHeaderValue());
    }

    public static void main(String[] args) {
        route("catalog  ", CacheControl
            .maxAge(ofSeconds(60)).cachePublic()
            .sMaxAge(ofSeconds(300))
            .staleWhileRevalidate(ofSeconds(30)));
        route("orders   ", CacheControl
            .noCache().cachePrivate());
        route("statement", CacheControl.noStore());
        route("app.js   ", CacheControl
            .maxAge(ofDays(365)).cachePublic()
            .immutable());
    }
}
```

```output
catalog    max-age=60, public, s-maxage=300, stale-while-revalidate=30
orders     no-cache, private
statement  no-store
app.js     max-age=31536000, public, immutable
```

```notes
14 = "It may serve the stale copy for another 30 s while revalidating in the background (RFC 5861)."
20 = "Only with a hash in the file name: the browser doesn't even revalidate."
```

```python name=policies.py
from fastapi import Depends, FastAPI, Response
from fastapi.testclient import TestClient

app = FastAPI()


def cache_control(value: str):
    def set_header(response: Response) -> None:
        response.headers["Cache-Control"] = value

    return [Depends(set_header)]


CATALOG = "public, max-age=60, s-maxage=300, stale-while-revalidate=30"
ASSET = "public, max-age=31536000, immutable"


@app.get("/catalog", dependencies=cache_control(CATALOG))
def catalog() -> list:
    return []


@app.get("/orders", dependencies=cache_control("private, no-cache"))
def orders() -> list:
    return []


@app.get("/statement", dependencies=cache_control("no-store"))
def statement() -> list:
    return []


@app.get("/app.3f9a1c.js", dependencies=cache_control(ASSET))
def asset() -> str:
    return ""


client = TestClient(app)
for path in ("/catalog", "/orders", "/statement", "/app.3f9a1c.js"):
    print(f"{path:16}{client.get(path).headers['cache-control']}")
```

```output
/catalog        public, max-age=60, s-maxage=300, stale-while-revalidate=30
/orders         private, no-cache
/statement      no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
14 = "stale-while-revalidate: it may serve the stale copy for another 30 s while revalidating in the background (RFC 5861)."
15 = "Only with a hash in the file name: the browser doesn't even revalidate."
```

```go name=policies.go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

// each route declares its own policy
func cached(policy string) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Cache-Control", policy)
	}
}

func main() {
	mux := http.NewServeMux()
	mux.Handle("GET /catalog", cached(
		"public, max-age=60, s-maxage=300, stale-while-revalidate=30"))
	mux.Handle("GET /orders", cached("private, no-cache"))
	mux.Handle("GET /statement", cached("no-store"))
	mux.Handle("GET /app.3f9a1c.js", cached(
		"public, max-age=31536000, immutable"))

	for _, path := range []string{
		"/catalog", "/orders", "/statement", "/app.3f9a1c.js",
	} {
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, httptest.NewRequest("GET", path, nil))
		fmt.Printf("%-16s%s\n", path, rec.Header().Get("Cache-Control"))
	}
}
```

```output
/catalog        public, max-age=60, s-maxage=300, stale-while-revalidate=30
/orders         private, no-cache
/statement      no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
19 = "stale-while-revalidate: it may serve the stale copy for another 30 s while revalidating in the background (RFC 5861)."
23 = "Only with a hash in the file name: the browser doesn't even revalidate."
```

```typescript name=policies.ts
import Fastify from "fastify";

const app = Fastify();

// each route declares its own policy
function route(path: string, policy: string): void {
  app.get(path, async (_request, reply) => {
    reply.header("cache-control", policy);
    return "ok";
  });
}

route("/catalog", "public, max-age=60, s-maxage=300, stale-while-revalidate=30");
route("/orders", "private, no-cache");
route("/statement", "no-store");
route("/app.3f9a1c.js", "public, max-age=31536000, immutable");

for (const path of ["/catalog", "/orders", "/statement", "/app.3f9a1c.js"]) {
  const response = await app.inject({ url: path });
  console.log(path.padEnd(16) + response.headers["cache-control"]);
}
```

```output
/catalog        public, max-age=60, s-maxage=300, stale-while-revalidate=30
/orders         private, no-cache
/statement      no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
13 = "stale-while-revalidate: it may serve the stale copy for 30 more seconds while revalidating in the background (RFC 5861)."
16 = "Only with a hash in the file name: the browser does not even revalidate."
```

```kotlin name=policies.kt
import io.ktor.client.request.*
import io.ktor.http.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*

val shared = CacheControl.Visibility.Public
val policies = mapOf(
    "catalog" to listOf(
        CacheControl.MaxAge(60, proxyMaxAgeSeconds = 300,
            visibility = shared),
    ),
    "orders" to listOf(
        CacheControl.NoCache(CacheControl.Visibility.Private),
    ),
    "statement" to listOf(CacheControl.NoStore(null)),
)

fun main() = testApplication {
    routing {
        for ((route, rules) in policies) get("/$route") {
            rules.forEach { call.response.cacheControl(it) }
            if (route == "catalog") call.response.header(
                HttpHeaders.CacheControl,
                "stale-while-revalidate=30")
            call.respondText("ok")
        }
        get("/app.js") { // Ktor has no type for immutable
            call.response.header(HttpHeaders.CacheControl,
                "public, max-age=31536000, immutable")
            call.respondText("ok")
        }
    }
    for (route in policies.keys + "app.js") {
        val response = client.get("/$route")
        val values = response.headers.getAll("Cache-Control")
        println("${route.padEnd(11)}${values?.joinToString()}")
    }
}
```

```output
catalog    max-age=60, s-maxage=300, public, stale-while-revalidate=30
orders     no-cache, private
statement  no-store
app.js     public, max-age=31536000, immutable
```

```notes
25 = "stale-while-revalidate: may serve the stale copy for 30 more s while revalidating in the background (RFC 5861)."
30 = "Only with a hash in the file name: the browser doesn't even revalidate."
```

```cpp name=policies.cpp
#include "httplib.h"
#include <print>
#include <string>
#include <thread>

// each route declares its own policy
httplib::Server::Handler cached(const std::string& policy) {
    return [policy](const httplib::Request&, httplib::Response& response) {
        response.set_header("Cache-Control", policy);
        response.set_content("ok", "text/plain");
    };
}

int main() {
    httplib::Server server;
    server.Get("/catalog", cached("public, max-age=60, s-maxage=300, stale-while-revalidate=30"));
    server.Get("/orders", cached("private, no-cache"));
    server.Get("/statement", cached("no-store"));
    server.Get("/app.3f9a1c.js", cached("public, max-age=31536000, immutable"));
    const int port = server.bind_to_any_port("127.0.0.1");
    std::jthread serving([&server] { server.listen_after_bind(); });
    server.wait_until_ready();

    httplib::Client client("127.0.0.1", port);
    for (const std::string path : {"/catalog", "/orders", "/statement", "/app.3f9a1c.js"}) {
        if (auto response = client.Get(path)) {
            std::println("{:16}{}", path, response->get_header_value("Cache-Control"));
        }
    }
    server.stop();
}
```

```output
/catalog        public, max-age=60, s-maxage=300, stale-while-revalidate=30
/orders         private, no-cache
/statement      no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
17 = "no-cache stores the copy but asks before using it; no-store does not keep it at all."
19 = "The hash in the file name changes when the content changes, so this URL can stay for a year."
```

```ruby name=policies.rb
require "action_controller"
require "rack/mock"

class PoliciesController < ActionController::Base
  def catalog
    expires_in 60, public: true, "s-maxage": 300,
                   stale_while_revalidate: 30
    head :ok
  end

  def orders
    expires_now # on its own, writes just no-cache
    response.cache_control[:extras] = ["private"]
    head :ok
  end

  def statement
    no_store
    head :ok
  end

  def app_js
    expires_in 365.days, public: true, immutable: true
    head :ok
  end
end

%i[catalog orders statement app_js].each do |route|
  app = Rack::MockRequest.new(PoliciesController.action(route))
  puts "#{route.to_s.ljust(9)} #{app.get("/")["cache-control"]}"
end
```

```output
catalog   max-age=60, public, stale-while-revalidate=30, s-maxage=300
orders    no-cache, private
statement no-store
app_js    max-age=31536000, public, immutable
```

```notes
7 = "It may serve the stale copy for 30 more seconds while it revalidates in the background (RFC 5861)."
23 = "Only with a hash in the file name: the browser does not even revalidate."
```

## incidente-cdn.log

{{quiz:c2-incident-1}}

# ETag in Spring without fooling anyone

- The cheap ETag comes from the row's @Version: checkNotModified compares and answers 304 before serializing the body.
- ShallowEtagHeaderFilter hashes the finished body: it saves bandwidth, not database or CPU.
- The ETag comes out the same under any load and on any instance: no identity hashCode.
- Spring Security puts no-store on every response without its own Cache-Control: the public route declares its own.

## ideia.md

```md
# Three ways to generate the ETag
- The row's **@Version** (**JPA**, Jakarta Persistence API): cheap. `checkNotModified` answers 304 before building the body.
- **ShallowEtagHeaderFilter**: a hash of the finished body. It saves bandwidth, not database or **CPU** (Central Processing Unit).
- The entity's **hashCode()**: an identity hash, it never matches.
- The ETag has to come out the same on any instance.
- **Spring Security** writes `no-cache, no-store` on every response that leaves without its own Cache-Control. If the controller declares one, it respects it.
```

```notes
2 = "The 304 must repeat the 200's Cache-Control (RFC 9110, 15.4.5). To avoid the database, fetch only the version."
```

```panel
kind = "table"
title = "What each ETag saves on a 304"
header = ["ETag from where", "Saves", "Trap"]
rows = [
  ["the entity's `hashCode()`", "nothing", "never matches"],
  ["ShallowEtagHeaderFilter", "bandwidth only", "runs the whole controller"],
  ["@Version + checkNotModified", "bandwidth and serialization", "none"],
]
```

```panel
kind = "list"
title = "The controller in 4 steps"
items = [
  "The ETag comes from the version: `\"42-v7\"`.",
  "`req.checkNotModified(etag)` compares with If-None-Match.",
  "Match: `status(NOT_MODIFIED).cacheControl(cache).build()`.",
  "No match: `ok().cacheControl(cache).eTag(etag).body(p)`.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-security.log

{{quiz:c3-incident-1}}

# ETag in FastAPI without fooling anyone {track=python}

- The cheap ETag comes from the row's version column: compare If-None-Match and answer 304 before loading and serializing the body.
- A middleware that hashes the finished body saves bandwidth, not database or CPU.
- The ETag must come out the same in every process and instance: it comes from stored data.
- FastAPI adds no Cache-Control on its own: each route declares its policy.

## idea.md

```md
# Two ways to generate the ETag
- **Version column** (SQLAlchemy `version_id_col`): each UPDATE the ORM flushes for a changed object raises it. Read it, compare, answer **304**.
- **Hash of the body** in a middleware: the route runs whole, then the hash decides. It saves bandwidth only.
- The ETag goes between quotes, and the client sends it back exactly as it got it.
```

```notes
2 = "The 304 must repeat the 200's Cache-Control (RFC 9110, 15.4.5)."
```

```panel
kind = "table"
title = "What each ETag saves on a 304"
header = ["ETag from where", "Saves"]
rows = [
  ["hash of the finished body", "bandwidth only"],
  ["version column", "load, serialization and bandwidth"],
]
```

## etag_route.py

```python
from fastapi import FastAPI, Request, Response
from fastapi.testclient import TestClient

app = FastAPI()
PRODUCT = {"version": 7, "name": "Coffee maker"}
loads = 0


@app.get("/catalog/42")
def product(request: Request, response: Response):
    global loads
    etag = f'"42-v{PRODUCT["version"]}"'
    headers = {"ETag": etag, "Cache-Control": "public, max-age=60"}
    if request.headers.get("if-none-match") == etag:
        return Response(status_code=304, headers=headers)
    loads += 1  # the expensive load
    response.headers.update(headers)
    return PRODUCT


client = TestClient(app)
first = client.get("/catalog/42")
etag = first.headers["etag"]
print(first.status_code, etag, f"loads={loads}")
again = client.get("/catalog/42", headers={"If-None-Match": etag})
print(again.status_code, f"body={len(again.content)} bytes", f"loads={loads}")
```

```output
200 "42-v7" loads=1
304 body=0 bytes loads=1
```

```notes
14 = "The comparison comes before the expensive load: that is where the work is saved."
15 = "The 304 takes the same ETag and Cache-Control, and no body."
```

## trap.py

{{quiz:c3-trap-2}}

## incident-cdn-zero.log

{{quiz:c3-incident-2}}

# ETag in net/http without fooling anyone {track=go}

- The cheap ETag comes from the row's version column: compare If-None-Match and answer 304 before loading and serializing the body.
- A wrapper that hashes the finished body saves bandwidth, not database or CPU.
- The ETag must come out the same in every process and instance: it comes from stored data.
- net/http adds no Cache-Control on its own: each route declares its policy.

## idea.md

```md
# Two places to take the ETag from
- **Version column**: every UPDATE adds 1 to it. Read it, compare, answer **304**.
- **Hash of the body**: the handler writes into a buffer and `sha256` decides afterwards. All the work is already done.
- An ETag is a quoted string: build it with the quotes, and compare it as it arrives.
- **http.ServeContent** reads If-None-Match by itself once the handler has set an ETag.
```

```notes
2 = "The 304 must repeat the 200's Cache-Control (RFC 9110, 15.4.5)."
```

```panel
kind = "table"
title = "What a 304 spares with each ETag"
header = ["Taken from", "Spares"]
rows = [
  ["the version column", "load, serialization, bandwidth"],
  ["a hash of the body", "bandwidth only"],
]
```

## etag_route.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

type product struct {
	version int
	name    string
}

var (
	row   = product{7, "Coffee maker"}
	loads int
)

func show(w http.ResponseWriter, r *http.Request) {
	etag := fmt.Sprintf(`"42-v%d"`, row.version)
	w.Header().Set("ETag", etag)
	w.Header().Set("Cache-Control", "public, max-age=60")
	if r.Header.Get("If-None-Match") == etag {
		w.WriteHeader(http.StatusNotModified)
		return
	}
	loads++ // the expensive load
	fmt.Fprintf(w, `{"name":%q}`, row.name)
}

func get(etag string) *httptest.ResponseRecorder {
	r := httptest.NewRequest("GET", "/catalog/42", nil)
	r.Header.Set("If-None-Match", etag)
	rec := httptest.NewRecorder()
	show(rec, r)
	return rec
}

func main() {
	first := get("")
	etag := first.Header().Get("ETag")
	fmt.Println(first.Code, etag, "loads =", loads)
	again := get(etag)
	fmt.Println(again.Code, "body =", again.Body.Len(), "bytes, loads =", loads)
}
```

```output
200 "42-v7" loads = 1
304 body = 0 bytes, loads = 1
```

```notes
23 = "The comparison comes before the expensive load: that is where the work is saved."
24 = "The 304 leaves with the ETag and Cache-Control set above, and no body."
```

## trap.go

{{quiz:c3-trap-3}}

## incident-stock-csv.log

{{quiz:c3-incident-3}}

# ETag in Fastify without fooling anyone {track=js-ts}

- The cheap ETag comes from the row's version column: compare If-None-Match and answer 304 before loading and serializing the body.
- A hook that hashes the finished body saves bandwidth, not database or CPU.
- The ETag must come out the same in every process and instance: it comes from stored data.
- Fastify does not set Cache-Control on its own: each route declares its policy.

## idea.md

```md
# Two ways to generate the ETag
- **Version column**: read only the version, compare it with If-None-Match and answer **304**.
- **Body hash** in an onSend hook: the whole handler runs, then the hash decides. It saves only bandwidth.
- The ETag goes in quotes, and the client sends it back exactly as received.
```

```notes
2 = "The 304 should repeat the 200's Cache-Control (RFC 9110, 15.4.5)."
```

## etag-route.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
const product = { name: "coffee maker", price: "89.90", version: 7 };

app.get("/products/42", async (request, reply) => {
  const etag = `"42-v${product.version}"`;
  reply.header("cache-control", "no-cache").header("etag", etag);
  if (request.headers["if-none-match"] === etag) {
    return reply.code(304).send(); // never builds the body
  }
  return { name: product.name, price: product.price };
});

async function get(etag?: string): Promise<string> {
  const response = await app.inject({
    url: "/products/42",
    headers: etag ? { "if-none-match": etag } : {},
  });
  const received = String(response.headers.etag);
  console.log(`${response.statusCode} ${received} body=${response.body.length}`);
  return received;
}

const first = await get();
await get(first);
product.price = "94.90";
product.version++; // the price changed: so does the version
await get(first);
```

```output
200 "42-v7" body=39
304 "42-v7" body=0
200 "42-v8" body=39
```

```notes
9 = "The comparison comes before building the body: that is where work is saved."
10 = "The 304 carries the ETag and Cache-Control set above, with no body."
```

## trap.ts

{{quiz:c3-trap-4}}

## incident-old-price.log

{{quiz:c3-incident-4}}

# ETag in Ktor without fooling anyone {track=kotlin}

- The cheap ETag comes from the row's version column: compare If-None-Match before the expensive load and answer 304.
- The ETag has to change whenever the response changes, and come out the same in every process: an identity hashCode will not do. A data class hashes only its constructor properties.
- Here the comparison is handwritten in the handler. A hash of the finished body would save bandwidth only.
- The 304 carries the route's ETag and Cache-Control, with no body.

## idea.md

```md
# Where the ETag comes from
- **Version column**: read only the version, compare with If-None-Match and answer **304**.
- **Body hash**: the whole response is built before deciding. Saves bandwidth only.
- The ETag goes in quotes, and the client returns it exactly as received.
```

```notes
2 = "The 304 must repeat the 200's Cache-Control (RFC 9110, 15.4.5)."
```

## etagRoute.kt

```kotlin
import io.ktor.client.request.*
import io.ktor.client.statement.*
import io.ktor.http.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*

data class Product(val version: Int, val name: String)

val product = Product(7, "Coffee maker")
var loads = 0

fun main() = testApplication {
    routing {
        get("/catalog/42") {
            val etag = "\"42-v${product.version}\""
            call.response.header(HttpHeaders.ETag, etag)
            call.response.cacheControl(CacheControl.MaxAge(60))
            val sent =
                call.request.headers[HttpHeaders.IfNoneMatch]
            if (sent == etag) {
                call.respond(HttpStatusCode.NotModified)
                return@get
            }
            loads++ // the expensive load
            call.respondText(product.name)
        }
    }
    val first = client.get("/catalog/42")
    val etag = first.headers[HttpHeaders.ETag]!!
    println("${first.status.value} $etag loads=$loads")
    val again = client.get("/catalog/42") {
        header(HttpHeaders.IfNoneMatch, etag)
    }
    val size = again.bodyAsText().length
    println("${again.status.value} body=$size loads=$loads")
}
```

```output
200 "42-v7" loads=1
304 body=0 loads=1
```

```notes
21 = "The comparison comes before the expensive load: that is where work is saved."
```

## trap.kt

{{quiz:c3-trap-5}}

## incident-format.log

{{quiz:c3-incident-5}}

# ETag with httplib without fooling anyone {track=c-cpp}

- The cheap ETag comes from the row's version column: compare If-None-Match before the expensive load and answer 304.
- The ETag has to change whenever the response changes, and come out the same in every process. std::hash only promises that within one run.
- httplib adds no ETag or Cache-Control to what a handler writes: the handler sets both.
- The 304 carries the route's ETag and Cache-Control, with no body.

## idea.md

```md
# Where the ETag comes from
- **Version column**: read only the version, compare with If-None-Match and answer **304**.
- **Body hash**: the whole response is built before deciding. Saves bandwidth only.
- The ETag goes in quotes, and the client returns it exactly as received.
```

```notes
2 = "The 304 must repeat the 200's Cache-Control (RFC 9110, 15.4.5)."
```

## etag_route.cpp

```cpp
#include "httplib.h"
#include <atomic>
#include <print>
#include <string>
#include <thread>

struct Product {
    int version;
    std::string name;
};

int main() {
    const Product product{7, "Coffee maker"};
    std::atomic<int> loads = 0;
    httplib::Server server;
    server.Get("/catalog/42", [&](const httplib::Request& request, httplib::Response& response) {
        const std::string etag = "\"42-v" + std::to_string(product.version) + "\"";
        response.set_header("ETag", etag);
        response.set_header("Cache-Control", "public, max-age=60");
        if (request.get_header_value("If-None-Match") == etag) {
            response.status = 304;
            return;
        }
        ++loads; // the expensive load
        response.set_content(product.name, "text/plain");
    });
    const int port = server.bind_to_any_port("127.0.0.1");
    std::jthread serving([&server] { server.listen_after_bind(); });
    server.wait_until_ready();

    httplib::Client client("127.0.0.1", port);
    auto first = client.Get("/catalog/42");
    if (!first) {
        return 1;
    }
    const std::string etag = first->get_header_value("ETag");
    std::println("{} {} loads={}", first->status, etag, loads.load());
    if (auto again = client.Get("/catalog/42", httplib::Headers{{"If-None-Match", etag}})) {
        std::println("{} body={} loads={}", again->status, again->body.size(), loads.load());
    }
    server.stop();
}
```

```output
200 "42-v7" loads=1
304 body=0 loads=1
```

```notes
20 = "The comparison comes before the expensive load: that is where work is saved."
27 = "A free local port; the server runs on another thread and the client calls it."
```

## trap.cpp

{{quiz:c3-trap-6}}

## incident-app.log

{{quiz:c3-incident-6}}

# ETag in Rails without fooling anyone {track=ruby}

- stale? and fresh_when build the ETag from what you pass and answer 304 before rendering.
- Rack::ETag, on by default in Rails, hashes the finished body: it saves bandwidth, not database or CPU.
- The ETag must come out the same in every process and instance, and change when the response changes.
- Ruby's own `hash` changes from one process to the next: it can't be the ETag.
- The Rails default is `max-age=0, private, must-revalidate`: a public route declares its own policy.

## idea.md

```md
# Who builds the ETag in Rails
- **stale?** takes a record or a value, compares with If-None-Match and, on a match, already answers **304**: render does not run.
- **Rack::ETag** (middleware): the whole action runs, then the hash of the body decides. It saves bandwidth only.
- With a record, Rails uses its key and `updated_at`; with `lock_version`, you can build the tag by hand.
```

```notes
2 = "The 304 must repeat the Cache-Control of the 200 (RFC 9110, 15.4.5)."
```

```panel
kind = "table"
title = "What each ETag saves on a 304"
header = ["ETag from", "Saves"]
rows = [
  ["Rack::ETag (body hash)", "bandwidth only"],
  ["stale? with the record", "serialization and bandwidth"],
  ["stale? with the version read on its own", "load, serialization and bandwidth"],
]
```

## etag_route.rb

```ruby
require "rails"
require "action_controller/railtie"
require "rack/test"

Product = Struct.new(:id, :lock_version, :name)
COFFEE_MAKER = Product.new(42, 7, "Coffee maker")
LOADS = Hash.new(0)

class App < Rails::Application
  config.eager_load = false
  config.logger = Logger.new(nil)
  config.hosts.clear
  config.secret_key_base = "x" * 64
  routes.append do
    get "/catalog/42" => "catalog#show"
    get "/catalog/42/hash" => "catalog#unchecked"
  end
end

class CatalogController < ActionController::API
  def show
    expires_in 60, public: true
    etag = "42-v#{COFFEE_MAKER.lock_version}"
    return unless stale?(strong_etag: etag)

    render json: load_product
  end

  def unchecked = render(json: load_product)

  private

  def load_product
    LOADS[action_name] += 1 # the expensive load
    COFFEE_MAKER.to_h
  end
end

App.initialize!
client = Rack::Test::Session.new(Rails.application)

["/catalog/42", "/catalog/42/hash"].each do |path|
  first = client.get(path)
  etag = first.headers["etag"]
  again = client.get(path, {}, "HTTP_IF_NONE_MATCH" => etag)
  action = path.end_with?("hash") ? "unchecked" : "show"
  puts path
  puts "  #{first.status} then #{again.status}, " \
       "body=#{again.body.bytesize} bytes, loads=#{LOADS[action]}"
  puts "  #{again.headers["cache-control"]}"
end
```

```output
/catalog/42
  200 then 304, body=0 bytes, loads=1
  max-age=60, public
/catalog/42/hash
  200 then 304, body=0 bytes, loads=2
  max-age=0, private, must-revalidate
```

```notes
24 = "stale? returns false when If-None-Match matches: the 304 response is already built."
29 = "Without stale? the 304 still goes out, through Rack::ETag, but the expensive load ran again."
```

## trap.rb

{{quiz:c3-trap-7}}

## incident-category.log

{{quiz:c3-incident-7}}

# Going deeper: what the interviewer digs into

- Vary: Cookie gives one copy per user and wrecks the CDN's hit rate. The protection is private.
- s-maxage applies to every shared cache; CDN-Cache-Control talks only to the CDN. Purge by tag updates instantly.
- stale-if-error keeps the site up with the origin down. gzip weakens the ETag: If-None-Match still gives 304, If-Match fails.

## incidente-vary.log

{{quiz:c4-incident-1}}

## cdn.md

```md
# CDN, purge and weak ETag
- **CDN-Cache-Control** (RFC 9213): only the CDN reads it, and it outranks Cache-Control. `s-maxage` reaches every shared cache.
- **Purge by tag** (Surrogate-Key, Cache-Tag) deletes everything that carries it, fired by the same event that invalidates Redis.
- **stale-while-revalidate** takes the wait out of the normal path. **stale-if-error** serves the stale copy with the origin down.
- A **strong** ETag promises identical bytes. A **weak** one (`W/`) promises equivalent content.
```

```notes
3 = "One product shows up in the detail, the listings and the search: nobody lists all the URLs."
5 = "Behind the load balancer, each request may land on another instance. An ETag that depends on the machine (file date, build time) doesn't match If-None-Match, and a 200 comes back."
```

```panel
kind = "text"
title = "Browser 1 min, CDN 10 min"
lines = [
  "`Cache-Control: max-age=60`",
  "`CDN-Cache-Control: max-age=600`",
  "`Surrogate-Key: product-42 list-coffee-makers`",
]
```

```panel
kind = "table"
title = "Weak against strong"
header = ["Comparison", "Rule", "Who uses it"]
rows = [
  ["weak", "ignores the `W/` on both sides", "If-None-Match (the 304)"],
  ["strong", "both strong and equal", "If-Match (conditional write)"],
]
```

## incidente-gzip.log

{{quiz:c4-incident-2}}
