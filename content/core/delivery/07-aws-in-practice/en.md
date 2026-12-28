+++
title = "AWS in practice"
npc = "Mr. Abílio Conferente"
hello = [
  "Every container that comes in gets a label, and the label says which stack it goes on.",
  "If everyone labels it with today's date, one stack topples and the others stay empty.",
]
after = "A good label spreads the load. A bad label sinks a single stack."

[techniques.query-sort-key]
name = "Query by SK range"
desc = "Design PK and SK from the access patterns, so a Query reads only an ordered slice instead of a Scan over the whole table."

[techniques.write-sharding]
name = "Suffix on the hot key"
desc = "Spread a hot PK value with a suffix (MERCHANT#id#7) and read by querying all the suffixes."

[techniques.sns-fan-out]
name = "SNS fan-out to queues"
desc = "An SNS topic with one SQS queue per consumer: each service at its own pace, with its own retry and DLQ."
+++

# Queue, topic, bus or stream

- A queue is work for one consumer; a topic is a fact with one copy per subscriber; a bus routes by content; a stream keeps the data and lets you reread it.
- To notify several services, I use a topic with one queue per consumer: each has its own pace, its own retry and its own DLQ.
- Whoever decides the outcome stays synchronous. And every consumer is idempotent, because delivery is at least once.

## ideia.md

```md
# Who gets the message?
- **Queue**, the kitchen tray: each slip goes to one cook only. On **AWS** (Amazon Web Services) it is **SQS** (Simple Queue Service).
- **Topic**, the loudspeaker: every subscriber hears it. It is **SNS** (Simple Notification Service).
- **Bus**, the front desk that reads the addressee: rules route by content. It is EventBridge.
- **Stream**, the logbook: each one rereads at its own pace. It is Kafka on **MSK** (Managed Streaming for Apache Kafka) or Kinesis.
**Rule:** work to do → queue; a fact for many → topic with queues; route by content → bus; order and rereading → stream.
- All of them deliver **at least once**: the consumer must be idempotent.
```

```notes
2 = "The FIFO (First In, First Out) queue gives order per group and deduplication, with lower throughput."
5 = "SQS deletes the message when consumed. The stream keeps the history, and each consumer rereads at its own pace."
```

```panel
kind = "table"
title = "Four models"
header = ["Model", "Service", "Who receives", "Choose when"]
rows = [
  ["queue", "SQS", "one consumer per message", "work to do, with retry and DLQ (Dead-Letter Queue)"],
  ["topic", "SNS", "all subscribers", "telling several of a fact"],
  ["bus", "EventBridge", "whoever matches the rule", "route by content"],
  ["stream", "MSK, Kinesis", "each consumer, rereading", "high volume, order per key"],
]
```

## FanOut.java

```java
public class FanOut {
    static final String[] S =
        {"antifraud", "email", "accounting"};

    static void show(String title, int[] n) {
        System.out.println(title);
        for (int i = 0; i < 3; i++)
            System.out.println(
                "  " + S[i] + ": " + n[i]);
    }

    public static void main(String[] args) {
        // one queue: each message goes to only one
        int[] queue = new int[3];
        for (int p = 0; p < 6; p++) queue[p % 3]++;
        show("one queue (of 6):", queue);

        // topic + one queue per service
        int[] queues = new int[3];
        int sent = 0;
        for (int p = 0; p < 6; p++, sent++)
            for (int i = 0; i < 3; i++) queues[i]++;
        // the publisher sent each message once
        show("topic + queues (of 6):", queues);

        // email goes down; the others consume everything
        queues[0] = 0;
        queues[2] = 0;
        show("email is down (pending):", queues);
        System.out.println("publisher sent "
            + sent + " messages, not 18");
    }
}
```

```output
one queue (of 6):
  antifraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  antifraud: 6
  email: 6
  accounting: 6
email is down (pending):
  antifraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
22 = "Publishes once; SNS copies it to each subscribing queue."
29 = "The message waits in the queue. After N failures, it goes to the DLQ."
```

```python name=fan_out.py
from collections import deque
from itertools import cycle

SERVICES = ("antifraud", "email", "accounting")


def show(title: str, totals: dict) -> None:
    print(title)
    for name, total in totals.items():
        print(f"  {name}: {total}")


# one queue: each message goes to only one
got = dict.fromkeys(SERVICES, 0)
for _, name in zip(range(6), cycle(SERVICES)):
    got[name] += 1
show("one queue (of 6):", got)

# topic + one queue per service
queues = {name: deque() for name in SERVICES}
sent = 0
for payment in range(6):
    sent += 1  # the publisher sends once
    for queue in queues.values():
        queue.append(payment)
show("topic + queues (of 6):",
     {name: len(q) for name, q in queues.items()})

# email goes down; the others consume everything
for name, queue in queues.items():
    if name != "email":
        queue.clear()
show("email is down (pending):",
     {name: len(q) for name, q in queues.items()})
print(f"publisher sent {sent} messages, not 18")
```

```output
one queue (of 6):
  antifraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  antifraud: 6
  email: 6
  accounting: 6
email is down (pending):
  antifraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
23 = "Publishes once; SNS copies it to each subscribing queue."
30 = "The message waits in the queue. After N failures, it goes to the DLQ."
```

```go name=fan_out.go
package main

import "fmt"

var services = []string{"antifraud", "email", "accounting"}

func show(title string, n []int) {
	fmt.Println(title)
	for i, name := range services {
		fmt.Printf("  %s: %d\n", name, n[i])
	}
}

func main() {
	// one queue: each message goes to only one
	queue := make([]int, len(services))
	for p := range 6 {
		queue[p%len(queue)]++
	}
	show("one queue (of 6):", queue)

	// topic + one queue per service
	queues := make([]int, len(services))
	sent := 0
	for range 6 {
		sent++ // the publisher sends each message once
		for i := range queues {
			queues[i]++
		}
	}
	show("topic + queues (of 6):", queues)

	// email goes down; the others consume everything
	queues[0], queues[2] = 0, 0
	show("email is down (pending):", queues)
	fmt.Println("publisher sent", sent, "messages, not 18")
}
```

```output
one queue (of 6):
  antifraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  antifraud: 6
  email: 6
  accounting: 6
email is down (pending):
  antifraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
28 = "Publishes once; SNS copies it to each subscribing queue."
35 = "The message waits in the queue. After N failures, it goes to the DLQ."
```

```typescript name=fan-out.ts
const services = ["antifraud", "email", "accounting"];

function show(title: string, counts: number[]): void {
  console.log(title);
  services.forEach((service, i) => {
    console.log(`  ${service}: ${counts[i]}`);
  });
}

// one queue: each message goes to only one
const queue = [0, 0, 0];
for (let p = 0; p < 6; p++) queue[p % 3]++;
show("one queue (of 6):", queue);

// topic + one queue per service
const queues: number[][] = services.map(() => []);
let sent = 0;
for (let payment = 0; payment < 6; payment++) {
  sent++; // the publisher sends once
  for (const pending of queues) pending.push(payment);
}
show("topic + queues (of 6):", queues.map((q) => q.length));

// email goes down; the others consume everything
queues.forEach((pending, i) => {
  if (services[i] !== "email") pending.length = 0;
});
show("email is down (pending):", queues.map((q) => q.length));
console.log(`publisher sent ${sent} messages, not 18`);
```

```output
one queue (of 6):
  antifraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  antifraud: 6
  email: 6
  accounting: 6
email is down (pending):
  antifraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
19 = "One publish call; SNS hands a copy to every subscribed queue."
28 = "Pending messages stay in the queue. After N failed attempts they move to the DLQ."
```

```kotlin name=fanout.kt
val services = listOf("antifraud", "email", "accounting")

fun show(title: String, n: IntArray) {
    println(title)
    services.forEachIndexed { i, s -> println("  $s: ${n[i]}") }
}

fun main() {
    // one queue: each message goes to only one
    val queue = IntArray(3)
    repeat(6) { queue[it % 3]++ }
    show("one queue (of 6):", queue)

    // topic + one queue per service
    val queues = IntArray(3)
    var sent = 0
    repeat(6) {
        for (i in queues.indices) queues[i]++
        sent++
    }
    // the publisher sent each message once
    show("topic + queues (of 6):", queues)

    // email goes down; the others consume everything
    queues[0] = 0
    queues[2] = 0
    show("email is down (pending):", queues)
    println("publisher sent $sent messages, not 18")
}
```

```output
one queue (of 6):
  antifraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  antifraud: 6
  email: 6
  accounting: 6
email is down (pending):
  antifraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
18 = "Publishes once; SNS copies it to each subscribing queue."
27 = "The message waits in the queue. After N failures, it goes to the DLQ."
```

```csharp name=FanOut.cs
string[] services = ["antifraud", "email", "accounting"];

// one queue: each message goes to only one
var queue = new int[3];
for (var p = 0; p < 6; p++) queue[p % 3]++;
Show("one queue (of 6):", queue);

// topic + one queue per service
var queues = new int[3];
var sent = 0;
for (var p = 0; p < 6; p++, sent++)
    for (var i = 0; i < queues.Length; i++) queues[i]++;
// the publisher sent each message once
Show("topic + queues (of 6):", queues);

// email goes down; the others consume everything
queues[0] = 0;
queues[2] = 0;
Show("email is down (pending):", queues);
Console.WriteLine($"publisher sent {sent} messages, not 18");

void Show(string title, int[] counts)
{
    Console.WriteLine(title);
    foreach (var (service, n) in services.Zip(counts))
        Console.WriteLine($"  {service}: {n}");
}
```

```output
one queue (of 6):
  antifraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  antifraud: 6
  email: 6
  accounting: 6
email is down (pending):
  antifraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
12 = "Publishes once; SNS copies it to each subscribing queue."
18 = "The message waits in the queue. After N failures, it goes to the DLQ."
```

```ruby name=fan_out.rb
SERVICES = %w[antifraud email accounting].freeze

def show(title, totals)
  puts title
  totals.each { |name, total| puts "  #{name}: #{total}" }
end

# one queue: each message goes to only one
show("one queue (of 6):", SERVICES.cycle.take(6).tally)

# topic + one queue per service
queues = SERVICES.to_h { [it, []] }
sent = 0
6.times do |payment|
  sent += 1 # the publisher sends once
  queues.each_value { it << payment }
end
show("topic + queues (of 6):", queues.transform_values(&:size))

# email goes down; the others consume everything
queues.except("email").each_value(&:clear)
show("email is down (pending):", queues.transform_values(&:size))
puts "publisher sent #{sent} messages, not 18"
```

```output
one queue (of 6):
  antifraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  antifraud: 6
  email: 6
  accounting: 6
email is down (pending):
  antifraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
15 = "Publishes once; SNS copies it to each subscribing queue."
21 = "The message waits in the queue. After N failures, it goes to the DLQ."
```

```cpp name=fan_out.cpp
#include <array>
#include <cstddef>
#include <print>
#include <string_view>

constexpr std::array<std::string_view, 3> services{"anti-fraud", "email", "accounting"};

void show(std::string_view title, const std::array<int, 3>& count) {
    std::println("{}", title);
    for (std::size_t i = 0; i < services.size(); i++) {
        std::println("  {}: {}", services[i], count[i]);
    }
}

int main() {
    // one queue: each message goes to only one
    std::array<int, 3> queue{};
    for (int order = 0; order < 6; order++) {
        queue[order % 3]++;
    }
    show("one queue (of 6):", queue);

    // topic + one queue per service
    std::array<int, 3> queues{};
    int sent = 0;
    for (int order = 0; order < 6; order++, sent++) {
        for (int& waiting : queues) {
            waiting++;
        }
    }
    // the publisher sent each message once
    show("topic + queues (of 6):", queues);

    // email goes down; the others consume everything
    queues[0] = 0;
    queues[2] = 0;
    show("email went down (pending):", queues);
    std::println("publisher sent {} messages, not 18", sent);
}
```

```output
one queue (of 6):
  anti-fraud: 2
  email: 2
  accounting: 2
topic + queues (of 6):
  anti-fraud: 6
  email: 6
  accounting: 6
email went down (pending):
  anti-fraud: 0
  email: 6
  accounting: 0
publisher sent 6 messages, not 18
```

```notes
27 = "Publish once; SNS copies to every subscribed queue. `int&` changes the array itself; without `&`, it would change a copy."
35 = "The message waits in its queue. After N failures, it goes to the DLQ."
```

## incidente-pagamento.log

{{quiz:c1-incident-1}}

# A big file goes straight to S3

- The file does not go through the API: it authorizes and returns a short presigned URL, and the client uploads straight to S3.
- The bucket event lands in a queue and a worker processes it, so the API stays stateless, with no blown heap and no timeout.
- I create one SDK client per application, as a bean, and the credential comes from the default chain, never from the code.

## ideia.md

```md
# Who signs, who receives
- **S3** (Simple Storage Service) stores the file. The **API** (Application Programming Interface) only signs a presigned **URL** (Uniform Resource Locator).
- The URL is a short permission: it lasts a few minutes.
- A big file goes **multipart**: parts in parallel and resume after failure. Some **SDKs** (Software Development Kit) ship a transfer manager; without one, you send the parts yourself.
- **Block Public Access** on, always: a bucket made public by mistake is the classic leak.
- A **lifecycle** rule deletes incomplete multipart uploads, which bill silently.
- A created object becomes an event in a queue, and a worker processes it.
```

```notes
7 = "The worker is idempotent: the event may arrive twice, as in chapter 1."
```

```panel
kind = "flow"
title = "The receipt's path"
caption = "With a role credential, the URL's validity ends together with the session's."
steps = [
  "client asks for the URL",
  "API",
  "client",
  "S3",
  "SQS queue",
  "worker processes",
]
```

## incidente-upload.log

{{quiz:c2-incident-1}}

## Presign.java

```java
import java.net.URI;
import java.time.Duration;
import software.amazon.awssdk.auth.credentials.*;
import software.amazon.awssdk.regions.Region;
import software.amazon.awssdk.services.s3.presigner.*;

public class Presign {
    public static void main(String[] args) {
        // fake keys, just to run offline
        var creds = AwsBasicCredentials
            .create("AKIAFAKE", "fake-secret");
        var presigner = S3Presigner.builder()
            .region(Region.EU_WEST_1)
            .credentialsProvider(
                StaticCredentialsProvider
                    .create(creds))
            .build();

        var url = presigner.presignPutObject(r -> r
            .signatureDuration(Duration.ofMinutes(10))
            .putObjectRequest(b -> b
                .bucket("acme-receipts")
                .key("payments/p233.pdf")));
        var u = URI.create(url.url().toString());
        p("method", url.httpRequest().method());
        p("host", u.getHost());
        p("path", u.getPath());
        p("expires (s)", q(u, "X-Amz-Expires"));
        p("signed", q(u, "X-Amz-SignedHeaders"));
        p("file bytes through the API", 0);
    }

    static void p(String k, Object v) {
        System.out.println(k + ": " + v);
    }

    static String q(URI u, String name) {
        for (var s : u.getQuery().split("&"))
            if (s.startsWith(name + "="))
                return s.substring(name.length() + 1);
        return "?";
    }
}
```

```output
method: PUT
host: acme-receipts.s3.eu-west-1.amazonaws.com
path: /payments/p233.pdf
expires (s): 600
signed: host
file bytes through the API: 0
```

```notes
10 = "In production, no keys here: the default credentials chain finds the ECS (Elastic Container Service) task role."
12 = "One per application, as a @Bean. This holds for S3Client: thread-safe, it keeps the connection pool. Signing is local math: it does not call the network."
```

```python name=presign.py
import hashlib
import hmac
from urllib.parse import parse_qs, quote, urlencode, urlsplit

# fake keys, just to run offline
ACCESS_KEY = "AKIAFAKE"
SECRET_KEY = "fake-secret"
REGION = "eu-west-1"


def mac(key: bytes, text: str) -> bytes:
    return hmac.new(key, text.encode(), hashlib.sha256).digest()


def presign_put(bucket: str, key: str, expires: int,
                now: str) -> str:
    host = f"{bucket}.s3.{REGION}.amazonaws.com"
    path = "/" + quote(key)
    scope = f"{now[:8]}/{REGION}/s3/aws4_request"
    query = urlencode({
        "X-Amz-Algorithm": "AWS4-HMAC-SHA256",
        "X-Amz-Credential": f"{ACCESS_KEY}/{scope}",
        "X-Amz-Date": now,
        "X-Amz-Expires": expires,
        "X-Amz-SignedHeaders": "host",
    }, quote_via=quote, safe="")
    request = "\n".join(["PUT", path, query, f"host:{host}",
                         "", "host", "UNSIGNED-PAYLOAD"])
    digest = hashlib.sha256(request.encode()).hexdigest()
    to_sign = "\n".join(
        ["AWS4-HMAC-SHA256", now, scope, digest])
    signer = f"AWS4{SECRET_KEY}".encode()
    for part in (now[:8], REGION, "s3", "aws4_request"):
        signer = mac(signer, part)
    signature = mac(signer, to_sign).hex()
    return (f"https://{host}{path}?{query}"
            f"&X-Amz-Signature={signature}")


# fixed date, so the output repeats
url = urlsplit(presign_put(
    "acme-receipts", "payments/p233.pdf", 600,
    "20261001T120000Z"))
params = parse_qs(url.query)
print("method: PUT")
print(f"host: {url.netloc}")
print(f"path: {url.path}")
print(f"expires (s): {params['X-Amz-Expires'][0]}")
print(f"signed: {params['X-Amz-SignedHeaders'][0]}")
print("file bytes through the API: 0")
```

```output
method: PUT
host: acme-receipts.s3.eu-west-1.amazonaws.com
path: /payments/p233.pdf
expires (s): 600
signed: host
file bytes through the API: 0
```

```notes
6 = "In production, no keys here: boto3 picks up the ECS (Elastic Container Service) task role through the default chain."
15 = "Signed by hand to see inside; with boto3, use `generate_presigned_url`. It is local math: no network call."
```

```go name=presign.go
package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"net/url"
	"strconv"
	"strings"
	"time"
)

// fake keys, just to run offline
const key, secret = "AKIAFAKE", "fake-secret"
const region = "eu-west-1"

func mac(k []byte, data string) []byte {
	h := hmac.New(sha256.New, k)
	h.Write([]byte(data))
	return h.Sum(nil)
}

// presign builds an S3 URL signed with SigV4, offline
func presign(method, host, path string,
	now time.Time, ttl time.Duration) string {
	day := now.Format("20060102")
	stamp := now.Format("20060102T150405Z")
	scope := day + "/" + region + "/s3/aws4_request"
	q := url.Values{
		"X-Amz-Algorithm":     {"AWS4-HMAC-SHA256"},
		"X-Amz-Credential":    {key + "/" + scope},
		"X-Amz-Date":          {stamp},
		"X-Amz-Expires":       {strconv.Itoa(int(ttl.Seconds()))},
		"X-Amz-SignedHeaders": {"host"},
	}.Encode() // sorted by name, as the signature needs
	request := strings.Join([]string{method, path, q,
		"host:" + host + "\n", "host", "UNSIGNED-PAYLOAD"}, "\n")
	sum := sha256.Sum256([]byte(request))
	toSign := "AWS4-HMAC-SHA256\n" + stamp + "\n" + scope + "\n" +
		hex.EncodeToString(sum[:])
	k := mac([]byte("AWS4"+secret), day)
	k = mac(mac(mac(k, region), "s3"), "aws4_request")
	return "https://" + host + path + "?" + q +
		"&X-Amz-Signature=" + hex.EncodeToString(mac(k, toSign))
}

func main() {
	host := "acme-receipts.s3." + region + ".amazonaws.com"
	signed := presign("PUT", host, "/payments/p233.pdf",
		time.Now().UTC(), 10*time.Minute)
	u, err := url.Parse(signed)
	if err != nil {
		panic(err)
	}
	fmt.Println("method: PUT")
	fmt.Println("host:", u.Host)
	fmt.Println("path:", u.Path)
	fmt.Println("expires (s):", u.Query().Get("X-Amz-Expires"))
	fmt.Println("signed:", u.Query().Get("X-Amz-SignedHeaders"))
	fmt.Println("file bytes through the API:", 0)
}
```

```output
method: PUT
host: acme-receipts.s3.eu-west-1.amazonaws.com
path: /payments/p233.pdf
expires (s): 600
signed: host
file bytes through the API: 0
```

```notes
15 = "In production, no keys here: the default credentials chain finds the ECS (Elastic Container Service) task role."
25 = "In production, aws-sdk-go-v2 does this (s3.NewPresignClient): one client per application, safe for concurrent use. Signing is local math: it does not call the network."
```

```typescript name=presign.ts
import { createHash, createHmac } from "node:crypto";

// fake keys, just to run offline
const ACCESS_KEY = "AKIAFAKE";
const SECRET_KEY = "fake-secret";
const REGION = "eu-west-1";

const mac = (key: string | Buffer, text: string): Buffer =>
  createHmac("sha256", key).update(text).digest();

function presignPut(bucket: string, key: string,
                    expires: number, now: string): string {
  const host = `${bucket}.s3.${REGION}.amazonaws.com`;
  const path = "/" +
    key.split("/").map(encodeURIComponent).join("/");
  const scope = `${now.slice(0, 8)}/${REGION}/s3/aws4_request`;
  const query = new URLSearchParams({
    "X-Amz-Algorithm": "AWS4-HMAC-SHA256",
    "X-Amz-Credential": `${ACCESS_KEY}/${scope}`,
    "X-Amz-Date": now,
    "X-Amz-Expires": String(expires),
    "X-Amz-SignedHeaders": "host",
  }).toString();
  const request = ["PUT", path, query, `host:${host}`,
    "", "host", "UNSIGNED-PAYLOAD"].join("\n");
  const digest = createHash("sha256").update(request)
    .digest("hex");
  const toSign = ["AWS4-HMAC-SHA256", now, scope, digest]
    .join("\n");
  let signer: string | Buffer = `AWS4${SECRET_KEY}`;
  for (const part of
    [now.slice(0, 8), REGION, "s3", "aws4_request"]) {
    signer = mac(signer, part);
  }
  const signature = mac(signer, toSign).toString("hex");
  return `https://${host}${path}?${query}` +
    `&X-Amz-Signature=${signature}`;
}

// fixed date, so the output repeats
const url = new URL(presignPut(
  "acme-receipts", "payments/p233.pdf", 600,
  "20261001T120000Z"));
console.log("method: PUT");
console.log(`host: ${url.host}`);
console.log(`path: ${url.pathname}`);
console.log("expires (s): " +
  url.searchParams.get("X-Amz-Expires"));
console.log("signed: " +
  url.searchParams.get("X-Amz-SignedHeaders"));
console.log("file bytes through the API: 0");
```

```output
method: PUT
host: acme-receipts.s3.eu-west-1.amazonaws.com
path: /payments/p233.pdf
expires (s): 600
signed: host
file bytes through the API: 0
```

```notes
5 = "Production code holds no keys: the default credential chain of the SDK picks up the ECS (Elastic Container Service) task role."
41 = "SDK v3: getSignedUrl takes an S3Client and signs locally."
```

```kotlin name=presign.kt
import java.net.URI
import java.net.URLEncoder
import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

// fake keys, just to run offline
const val KEY = "AKIAFAKE"
const val SECRET = "fake-secret"
const val REGION = "eu-west-1"

fun mac(k: ByteArray, text: String): ByteArray =
    Mac.getInstance("HmacSHA256").run {
        init(SecretKeySpec(k, algorithm))
        doFinal(text.toByteArray())
    }

fun enc(s: String): String = URLEncoder.encode(s, "UTF-8")

fun presignPut(bucket: String, key: String,
               expires: Int, now: String): String {
    val host = "$bucket.s3.$REGION.amazonaws.com"
    val day = now.take(8)
    val scope = "$day/$REGION/s3/aws4_request"
    val query = listOf(
        "X-Amz-Algorithm" to "AWS4-HMAC-SHA256",
        "X-Amz-Credential" to "$KEY/$scope",
        "X-Amz-Date" to now,
        "X-Amz-Expires" to "$expires",
        "X-Amz-SignedHeaders" to "host",
    ).joinToString("&") { (k, v) -> "$k=${enc(v)}" }
    val request = listOf("PUT", "/$key", query,
        "host:$host", "", "host", "UNSIGNED-PAYLOAD")
        .joinToString("\n")
    val digest = MessageDigest.getInstance("SHA-256")
        .digest(request.toByteArray()).toHexString()
    val toSign = "AWS4-HMAC-SHA256\n$now\n$scope\n$digest"
    val signingKey = listOf(day, REGION, "s3", "aws4_request")
        .fold("AWS4$SECRET".toByteArray(), ::mac)
    val signature = mac(signingKey, toSign).toHexString()
    return "https://$host/$key?$query" +
        "&X-Amz-Signature=$signature"
}

fun main() {
    // fixed date, so the output repeats
    val url = URI(presignPut("acme-receipts",
        "payments/p233.pdf", 600, "20261001T120000Z"))
    val params = url.query.split("&").associate {
        it.substringBefore("=") to it.substringAfter("=")
    }
    println("method: PUT")
    println("host: ${url.host}")
    println("path: ${url.path}")
    println("expires (s): ${params["X-Amz-Expires"]}")
    println("signed: ${params["X-Amz-SignedHeaders"]}")
    println("file bytes through the API: 0")
}
```

```output
method: PUT
host: acme-receipts.s3.eu-west-1.amazonaws.com
path: /payments/p233.pdf
expires (s): 600
signed: host
file bytes through the API: 0
```

```notes
8 = "In production, no keys here: without a `credentialsProvider`, the SDK finds the ECS (Elastic Container Service) task role."
41 = "Signature V4 by hand with the JDK, to see inside; in a service, use `presignPutObject` from the AWS SDK for Kotlin on your one `S3Client`. Local math: no network."
```

```csharp name=Presign.cs
using System.Security.Cryptography;
using System.Text;

// fake keys, just to run offline
const string AccessKey = "AKIAFAKE", SecretKey = "fake-secret";
const string Region = "eu-west-1";

var url = new Uri(Presign("PUT",
    $"acme-receipts.s3.{Region}.amazonaws.com",
    "/payments/p233.pdf",
    new DateTime(2026, 10, 1, 12, 0, 0, DateTimeKind.Utc),
    TimeSpan.FromMinutes(10)));

var query = url.Query.TrimStart('?').Split('&')
    .Select(pair => pair.Split('='))
    .ToDictionary(kv => kv[0], kv => kv[1]);
Console.WriteLine("method: PUT");
Console.WriteLine($"host: {url.Host}");
Console.WriteLine($"path: {url.AbsolutePath}");
Console.WriteLine($"expires (s): {query["X-Amz-Expires"]}");
Console.WriteLine($"signed: {query["X-Amz-SignedHeaders"]}");
Console.WriteLine("file bytes through the API: 0");

// Signature Version 4 in the query string
static string Presign(string method, string host,
    string path, DateTime now, TimeSpan life)
{
    var stamp = now.ToString("yyyyMMdd'T'HHmmss'Z'");
    var day = stamp[..8];
    var scope = $"{day}/{Region}/s3/aws4_request";
    var query = "X-Amz-Algorithm=AWS4-HMAC-SHA256"
        + "&X-Amz-Credential="
        + Uri.EscapeDataString($"{AccessKey}/{scope}")
        + $"&X-Amz-Date={stamp}"
        + $"&X-Amz-Expires={(int)life.TotalSeconds}"
        + "&X-Amz-SignedHeaders=host";
    var request = $"{method}\n{path}\n{query}\n"
        + $"host:{host}\n\nhost\nUNSIGNED-PAYLOAD";
    var toSign = $"AWS4-HMAC-SHA256\n{stamp}\n{scope}\n"
        + Hex(SHA256.HashData(Encoding.UTF8.GetBytes(request)));
    var key = Encoding.UTF8.GetBytes("AWS4" + SecretKey);
    foreach (var part in (string[])
        [day, Region, "s3", "aws4_request"])
        key = Hmac(key, part);
    var signature = Hex(Hmac(key, toSign));
    return $"https://{host}{path}?{query}"
        + $"&X-Amz-Signature={signature}";
}

static byte[] Hmac(byte[] key, string data) =>
    HMACSHA256.HashData(key, Encoding.UTF8.GetBytes(data));

static string Hex(byte[] bytes) =>
    Convert.ToHexStringLower(bytes);
```

```output
method: PUT
host: acme-receipts.s3.eu-west-1.amazonaws.com
path: /payments/p233.pdf
expires (s): 600
signed: host
file bytes through the API: 0
```

```notes
5 = "In production, no keys here: the parameterless `AmazonS3Client` finds the ECS (Elastic Container Service) task role through the default credential chain."
25 = "Signed by hand to see inside; in a service, call `GetPreSignedURL` on your one `IAmazonS3`. Local math: no network."
```

```ruby name=presign.rb
require "openssl"
require "uri"

# fake keys, just to run offline
ACCESS_KEY = "AKIAFAKE".freeze
SECRET_KEY = "fake-secret".freeze
REGION = "eu-west-1".freeze

def mac(key, text) = OpenSSL::HMAC.digest("SHA256", key, text)

def query_for(scope, expires, now)
  URI.encode_www_form(
    "X-Amz-Algorithm" => "AWS4-HMAC-SHA256",
    "X-Amz-Credential" => "#{ACCESS_KEY}/#{scope}",
    "X-Amz-Date" => now,
    "X-Amz-Expires" => expires,
    "X-Amz-SignedHeaders" => "host"
  )
end

def signature(scope, now, request)
  hash = OpenSSL::Digest::SHA256.hexdigest(request)
  to_sign = ["AWS4-HMAC-SHA256", now, scope, hash].join("\n")
  day_key = scope.split("/").reduce("AWS4#{SECRET_KEY}") do |key, part|
    mac(key, part)
  end
  OpenSSL::HMAC.hexdigest("SHA256", day_key, to_sign)
end

def presign_put(bucket:, key:, expires:, now:)
  host = "#{bucket}.s3.#{REGION}.amazonaws.com"
  scope = "#{now[0, 8]}/#{REGION}/s3/aws4_request"
  query = query_for(scope, expires, now)
  request = ["PUT", "/#{key}", query, "host:#{host}", "",
             "host", "UNSIGNED-PAYLOAD"].join("\n")
  signed = "#{query}&X-Amz-Signature=#{signature(scope, now, request)}"
  URI("https://#{host}/#{key}?#{signed}")
end

# fixed date, so the output repeats
url = presign_put(bucket: "acme-receipts", key: "payments/p233.pdf",
                  expires: 600, now: "20261001T120000Z")
params = URI.decode_www_form(url.query).to_h
puts "method: PUT"
puts "host: #{url.host}"
puts "path: #{url.path}"
puts "expires (s): #{params["X-Amz-Expires"]}"
puts "signed: #{params["X-Amz-SignedHeaders"]}"
puts "file bytes through the API: 0"
```

```output
method: PUT
host: acme-receipts.s3.eu-west-1.amazonaws.com
path: /payments/p233.pdf
expires (s): 600
signed: host
file bytes through the API: 0
```

```notes
5 = "In production, no keys here: the default credential chain finds the ECS (Elastic Container Service) task role."
30 = "By hand only to show it: use `Aws::S3::Presigner`."
```

```panel
kind = "table"
track = "java"
title = "In Spring Boot (Spring Cloud AWS 3.x)"
header = ["I need", "I use"]
rows = [
  ["presigned URL", "`S3Template.createSignedPutURL`"],
  ["queue", "`SqsTemplate` and `@SqsListener`"],
  ["topic", "`SnsTemplate`"],
  ["secret as a property", "`spring.config.import: aws-secretsmanager:/prod/payments/db`"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# DynamoDB: the table is born from the questions

- In DynamoDB I start from the access patterns: each one becomes a Query with a PK and an SK range.
- The PK picks the partition by hash; the SK orders the items inside it and allows range and prefix.
- Scan reads and bills the whole table. A new pattern gets a GSI, and an ad hoc query or a join is a case for a relational database.

## ideia.md

```md
# Label, drawer and sheet
- **DynamoDB** is a filing cabinet of hanging folders. The **PK** (Partition Key) is the label: by hash, it picks the drawer.
- The **SK** (Sort Key) keeps the sheets of the folder in order.
- **Query** opens one folder and reads a contiguous stretch. **Scan** reads the whole cabinet.
- First list the access patterns; then design the keys.
- A pattern the key does not cover gets a **GSI** (Global Secondary Index).
- Reports, free-form filters and joins: relational database.
```

```notes
2 = "Each partition takes about 1,000 writes/s (items up to 1 KB), however big the table is. Traffic piled on one PK can hit that limit and be rejected."
6 = "Another PK and SK over the same items, updated asynchronously: a read on it may be late."
```

```panel
kind = "table"
title = "From access pattern to key"
caption = "An item is at most 400 KB."
header = ["Access pattern", "Key"]
rows = [
  ["a customer's orders in October", "PK `CUSTOMER#42`, SK between `ORDER#2026-10` and `ORDER#2026-10~`"],
  ["profile and orders in one trip", "PK `CUSTOMER#42`, entities by prefix in the same table"],
  ["pending of the day", "GSI with PK `STATUS#PENDING`"],
]
```

## Table.java

```java
import java.util.*;

public class Table {
    // PK -> (SK in order -> value)
    static Map<String, TreeMap<String, String>> t =
        new HashMap<>();

    static void put(String pk, String sk, String v) {
        t.computeIfAbsent(pk, k -> new TreeMap<>())
            .put(sk, v);
    }

    public static void main(String[] args) {
        String pk = "CUSTOMER#42";
        put(pk, "PROFILE", "Ana");
        put(pk, "ORDER#2026-09-12", "39.90");
        put(pk, "ORDER#2026-10-01", "120.00");
        put(pk, "ORDER#2026-10-15", "15.50");
        put(pk, "ORDER#2026-11-02", "42.00");
        for (int c = 1; c <= 2000; c++)
            put("CUSTOMER#" + (1000 + c),
                "ORDER#2026-10-05", "10.00");

        // Query: one PK and an SK range
        var october = t.get(pk).subMap(
            "ORDER#2026-10", "ORDER#2026-11");
        System.out.println("Query: " + october);
        System.out.println("items read: "
            + october.size());

        // Scan: reads the whole table and filters later
        int read = t.values().stream()
            .mapToInt(Map::size).sum();
        System.out.println("Scan would read: " + read);
    }
}
```

```output
Query: {ORDER#2026-10-01=120.00, ORDER#2026-10-15=15.50}
items read: 2
Scan would read: 2005
```

```notes
25 = "This is the Query: one PK and an SK range. It reads only what it returns."
32 = "The Scan's filter comes after the read: you pay for all 2,005 items."
```

```python name=table.py
from bisect import bisect_left, insort

# PK -> list of (SK, value), kept in SK order
table: dict = {}


def put(pk: str, sk: str, value: str) -> None:
    insort(table.setdefault(pk, []), (sk, value))


def query(pk: str, low: str, high: str) -> list:
    items = table[pk]
    start = bisect_left(items, (low,))
    end = bisect_left(items, (high,))
    return items[start:end]


pk = "CUSTOMER#42"
put(pk, "PROFILE", "Ana")
put(pk, "ORDER#2026-09-12", "39.90")
put(pk, "ORDER#2026-10-01", "120.00")
put(pk, "ORDER#2026-10-15", "15.50")
put(pk, "ORDER#2026-11-02", "42.00")
for c in range(1, 2001):
    put(f"CUSTOMER#{1000 + c}", "ORDER#2026-10-05", "10.00")

# Query: one PK and an SK range
october = query(pk, "ORDER#2026-10", "ORDER#2026-11")
print(f"Query: {dict(october)}")
print(f"items read: {len(october)}")

# Scan: reads the whole table and filters later
read = sum(len(items) for items in table.values())
print(f"Scan would read: {read}")
```

```output
Query: {'ORDER#2026-10-01': '120.00', 'ORDER#2026-10-15': '15.50'}
items read: 2
Scan would read: 2005
```

```notes
28 = "This is the Query: one PK and an SK range. It reads only what it returns."
33 = "The Scan's filter comes after the read: you pay for all 2,005 items."
```

```go name=table.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type Item struct{ SK, Value string }

// PK -> items kept in SK order
var table = map[string][]Item{}

func position(items []Item, sk string) int {
	i, _ := slices.BinarySearchFunc(items, sk,
		func(it Item, sk string) int { return cmp.Compare(it.SK, sk) })
	return i
}

func put(pk, sk, value string) {
	items := table[pk]
	i := position(items, sk)
	table[pk] = slices.Insert(items, i, Item{sk, value})
}

func main() {
	pk := "CUSTOMER#42"
	put(pk, "PROFILE", "Ana")
	put(pk, "ORDER#2026-09-12", "39.90")
	put(pk, "ORDER#2026-10-01", "120.00")
	put(pk, "ORDER#2026-10-15", "15.50")
	put(pk, "ORDER#2026-11-02", "42.00")
	for c := range 2000 {
		put(fmt.Sprintf("CUSTOMER#%d", 1001+c),
			"ORDER#2026-10-05", "10.00")
	}

	// Query: one PK and an SK range
	items := table[pk]
	october := items[position(items, "ORDER#2026-10"):position(items,
		"ORDER#2026-11")]
	fmt.Println("Query:", october)
	fmt.Println("items read:", len(october))

	// Scan: reads the whole table and filters later
	read := 0
	for _, all := range table {
		read += len(all)
	}
	fmt.Println("Scan would read:", read)
}
```

```output
Query: [{ORDER#2026-10-01 120.00} {ORDER#2026-10-15 15.50}]
items read: 2
Scan would read: 2005
```

```notes
40 = "This is the Query: one PK and an SK range. It reads only what it returns."
46 = "The Scan's filter comes after the read: you pay for all 2,005 items."
```

```typescript name=table.ts
// PK -> [SK, value] pairs, kept in SK order
const table = new Map<string, [string, string][]>();

function put(pk: string, sk: string, value: string): void {
  const items = table.get(pk) ?? [];
  const at = items.findIndex(([other]) => other > sk);
  items.splice(at < 0 ? items.length : at, 0, [sk, value]);
  table.set(pk, items);
}

function query(pk: string, from: string, to: string) {
  const items = table.get(pk)!;
  const start = items.findIndex(([sk]) => sk >= from);
  if (start < 0) return [];
  const end = items.findIndex(([sk]) => sk >= to);
  return items.slice(start, end < 0 ? items.length : end);
}

const pk = "CUSTOMER#42";
put(pk, "PROFILE", "Ana");
put(pk, "ORDER#2026-09-12", "39.90");
put(pk, "ORDER#2026-10-01", "120.00");
put(pk, "ORDER#2026-10-15", "15.50");
put(pk, "ORDER#2026-11-02", "42.00");
for (let c = 1; c <= 2000; c++) {
  put(`CUSTOMER#${1000 + c}`, "ORDER#2026-10-05", "10.00");
}

// Query: one PK and an SK range
const october = query(pk, "ORDER#2026-10", "ORDER#2026-11");
console.log("Query:", Object.fromEntries(october));
console.log(`items read: ${october.length}`);

// Scan: reads the whole table and filters later
const read = [...table.values()]
  .reduce((total, items) => total + items.length, 0);
console.log(`Scan would read: ${read}`);
```

```output
Query: { 'ORDER#2026-10-01': '120.00', 'ORDER#2026-10-15': '15.50' }
items read: 2
Scan would read: 2005
```

```notes
30 = "This is the Query: one PK and an SK range. It reads only what it returns."
35 = "A Scan filters after reading: all 2,005 items are on your bill."
```

```kotlin name=table.kt
import java.util.TreeMap

// PK -> (SK in order -> value)
val table = HashMap<String, TreeMap<String, String>>()

fun put(pk: String, sk: String, v: String) {
    table.getOrPut(pk) { TreeMap() }[sk] = v
}

fun main() {
    val pk = "CUSTOMER#42"
    put(pk, "PROFILE", "Ana")
    put(pk, "ORDER#2026-09-12", "39.90")
    put(pk, "ORDER#2026-10-01", "120.00")
    put(pk, "ORDER#2026-10-15", "15.50")
    put(pk, "ORDER#2026-11-02", "42.00")
    for (c in 1..2000)
        put("CUSTOMER#${1000 + c}",
            "ORDER#2026-10-05", "10.00")

    // Query: one PK and an SK range
    val october = table.getValue(pk)
        .subMap("ORDER#2026-10", "ORDER#2026-11")
    println("Query: $october")
    println("items read: ${october.size}")

    // Scan: reads the whole table and filters later
    val read = table.values.sumOf { it.size }
    println("Scan would read: $read")
}
```

```output
Query: {ORDER#2026-10-01=120.00, ORDER#2026-10-15=15.50}
items read: 2
Scan would read: 2005
```

```notes
22 = "This is the Query: one PK and an SK range. It reads only what it returns."
28 = "The Scan's filter comes after the read: you pay for all 2,005 items."
```

```csharp name=Table.cs
// PK -> items kept in SK order
var table = new Dictionary<string, SortedSet<Item>>();
var bySortKey = Comparer<Item>.Create(
    (a, b) => string.CompareOrdinal(a.Sk, b.Sk));

var customer = "CUSTOMER#42";
Put(customer, "PROFILE", "Ana");
Put(customer, "ORDER#2026-09-12", "39.90");
Put(customer, "ORDER#2026-10-01", "120.00");
Put(customer, "ORDER#2026-10-15", "15.50");
Put(customer, "ORDER#2026-11-02", "42.00");
for (var c = 1; c <= 2000; c++)
    Put($"CUSTOMER#{1000 + c}", "ORDER#2026-10-05", "10.00");

// Query: one PK and an SK range
var october = table[customer].GetViewBetween(
    new("ORDER#2026-10", ""), new("ORDER#2026-11", ""));
var found = october.Select(i => $"{i.Sk}={i.Value}");
Console.WriteLine($"Query: {{{string.Join(", ", found)}}}");
Console.WriteLine($"items read: {october.Count}");

// Scan: reads the whole table and filters later
var read = table.Values.Sum(folder => folder.Count);
Console.WriteLine($"Scan would read: {read}");

void Put(string pk, string sk, string value)
{
    if (!table.TryGetValue(pk, out var folder))
        table[pk] = folder = new(bySortKey);
    folder.Add(new(sk, value));
}

record Item(string Sk, string Value);
```

```output
Query: {ORDER#2026-10-01=120.00, ORDER#2026-10-15=15.50}
items read: 2
Scan would read: 2005
```

```notes
16 = "This is the Query: one PK and an SK range. It reads only what it returns."
23 = "The Scan's filter comes after the read: you pay for all 2,005 items."
```

```ruby name=table.rb
# PK -> [SK, value] pairs, kept in SK order
TABLE = Hash.new { |table, pk| table[pk] = [] }

def position(items, sort_key)
  items.bsearch_index { |key, _| key >= sort_key } || items.size
end

def put(partition, sort_key, value)
  items = TABLE[partition]
  items.insert(position(items, sort_key), [sort_key, value])
end

def query(partition, first, limit)
  items = TABLE.fetch(partition)
  items[position(items, first)...position(items, limit)]
end

pk = "CUSTOMER#42"
put(pk, "PROFILE", "Ana")
put(pk, "ORDER#2026-09-12", "39.90")
put(pk, "ORDER#2026-10-01", "120.00")
put(pk, "ORDER#2026-10-15", "15.50")
put(pk, "ORDER#2026-11-02", "42.00")
1.upto(2000) do |c|
  put("CUSTOMER#{1000 + c}", "ORDER#2026-10-05", "10.00")
end

# Query: one PK and an SK range
october = query(pk, "ORDER#2026-10", "ORDER#2026-11")
puts "Query: #{october.to_h}"
puts "items read: #{october.size}"

# Scan: reads the whole table and filters later
puts "Scan would read: #{TABLE.values.sum(&:size)}"
```

```output
Query: {"ORDER#2026-10-01" => "120.00", "ORDER#2026-10-15" => "15.50"}
items read: 2
Scan would read: 2005
```

```notes
29 = "This is the Query: one PK and an SK range. It reads only what it returns."
34 = "The Scan's filter comes after the read: you pay for all 2,005 items."
```

```cpp name=table.cpp
#include <cstddef>
#include <map>
#include <print>
#include <string>

// PK -> (SK in order -> value)
std::map<std::string, std::map<std::string, std::string>> table;

void put(const std::string& pk, const std::string& sk, const std::string& value) {
    table[pk][sk] = value;
}

int main() {
    const std::string pk = "CUSTOMER#42";
    put(pk, "PROFILE", "Ana");
    put(pk, "ORDER#2026-09-12", "39.90");
    put(pk, "ORDER#2026-10-01", "120.00");
    put(pk, "ORDER#2026-10-15", "15.50");
    put(pk, "ORDER#2026-11-02", "42.00");
    for (int c = 1; c <= 2000; c++) {
        auto other = "CUSTOMER#" + std::to_string(1000 + c);
        put(other, "ORDER#2026-10-05", "10.00");
    }

    // Query: one PK and an SK range
    const auto& orders = table.at(pk);
    auto last = orders.lower_bound("ORDER#2026-11");
    int read = 0;
    for (auto it = orders.lower_bound("ORDER#2026-10"); it != last; ++it) {
        std::println("Query: {} = {}", it->first, it->second);
        read++;
    }
    std::println("items read: {}", read);

    // Scan: reads the whole table and filters later
    std::size_t scanned = 0;
    for (const auto& [key, items] : table) {
        scanned += items.size();
    }
    std::println("Scan would read: {}", scanned);
}
```

```output
Query: ORDER#2026-10-01 = 120.00
Query: ORDER#2026-10-15 = 15.50
items read: 2
Scan would read: 2005
```

```notes
10 = "`std::map` keeps its keys in order, like the sort key inside a partition. `[]` creates the entry that is missing."
29 = "This is the Query: one PK and an SK range. `lower_bound` jumps to the start of the range."
38 = "A Scan's filter comes after the read: you pay for all 2,005 items."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Hot key: an idle table that rejects

- Each partition handles about 1,000 writes and 3,000 reads per second, no matter the table's capacity. A hot PK can hit that ceiling.
- I find the key with CloudWatch Contributor Insights, which shows the most accessed and the most rejected PKs.
- I fix it with a suffix on the PK, paying N Queries on read, or with a high-cardinality PK and a GSI. On-demand does not fix a hot key.

## incidente-throttling.log

{{quiz:c4-incident-1}}

## Partitions.java

```java
import java.util.*;
import java.util.function.*;

public class Partitions {
    static final int N = 10, LIMIT = 1000;

    static int partition(String pk) {
        return Math.floorMod(
            pk.hashCode() * 0x9E3779B1, N);
    }

    static char bar(int x) {
        if (x > LIMIT) return '█';
        if (x > LIMIT / 2) return '▆';
        return x > 0 ? '▂' : '·';
    }

    // 5,000 writes/s; each key lands on a partition
    static void load(String name,
                     Supplier<String> key) {
        int[] p = new int[N];
        var b = new StringBuilder();
        for (int i = 0; i < 5000; i++)
            p[partition(key.get())]++;
        int rej = 0;
        for (int x : p) {
            rej += Math.max(0, x - LIMIT);
            b.append(bar(x));
        }
        System.out.printf("%-26s %s  rejected %4d%n",
            name, b, rej);
    }

    public static void main(String[] args) {
        var r = new Random(1);
        // 200 stores; store-1 has 40% of the traffic
        Supplier<String> store = () ->
            r.nextDouble() < 0.4 ? "store-1"
                : "store-" + (2 + r.nextInt(199));
        load("PK = date", () -> "2026-10-29");
        load("PK = storeId", store);
        load("PK = storeId + suffix 0..9",
            () -> store.get() + "#" + r.nextInt(10));
        load("PK = orderId (UUID)", () ->
            new UUID(r.nextLong(), r.nextLong())
                .toString());
    }
}
```

```output
PK = date                  ····█·····  rejected 4000
PK = storeId               ▂▂▂▂▂▂▂▂▂█  rejected 1211
PK = storeId + suffix 0..9 ▂▆▂▆▂▂▆▂▆▆  rejected    0
PK = orderId (UUID)        ▂▂▆▆▂▆▂▂▆▂  rejected    0
```

```notes
40 = "All the day's writes on the same key: 80% rejected."
43 = "Here the suffix is drawn at random. Compute it from something in the item, like the order id, so you know where each one is."
45 = "It spreads well, but only answers \"order X\"."
```

```python name=partitions.py
import hashlib
import random
import uuid

N, LIMIT = 10, 1000


def partition(pk: str) -> int:
    digest = hashlib.md5(pk.encode()).digest()
    return int.from_bytes(digest) % N


def bar(x: int) -> str:
    if x > LIMIT:
        return "█"
    if x > LIMIT / 2:
        return "▆"
    return "▂" if x > 0 else "·"


# 5,000 writes/s; each key lands on a partition
def load(name: str, key) -> None:
    writes = [0] * N
    for _ in range(5000):
        writes[partition(key())] += 1
    rejected = sum(max(0, x - LIMIT) for x in writes)
    bars = "".join(map(bar, writes))
    print(f"{name:<26} {bars}  rejected {rejected:4}")


rng = random.Random(1)


# 200 stores; store-1 has 40% of the traffic
def store() -> str:
    if rng.random() < 0.4:
        return "store-1"
    return f"store-{rng.randint(2, 200)}"


load("PK = date", lambda: "2026-10-29")
load("PK = storeId", store)
load("PK = storeId + suffix 0..9",
     lambda: f"{store()}#{rng.randrange(10)}")
load("PK = orderId (UUID)",
     lambda: str(uuid.UUID(int=rng.getrandbits(128))))
```

```output
PK = date                  ·········█  rejected 4000
PK = storeId               ▂▂█▂▂▂▂▂▂▂  rejected 1279
PK = storeId + suffix 0..9 ▆▂▂▂▂▆▆▂▆▆  rejected    0
PK = orderId (UUID)        ▂▆▂▆▆▂▂▆▆▂  rejected    0
```

```notes
41 = "All the day's writes on the same key: 80% rejected."
44 = "Here the suffix is drawn at random. Compute it from something in the item, like the order id, so you know where each one is."
45 = "It spreads well, but only answers \"order X\"."
```

```go name=partitions.go
package main

import (
	"encoding/binary"
	"fmt"
	"hash/crc32"
	"math/rand/v2"
	"strconv"
	"strings"
	"uuid"
)

const n, limit = 10, 1000

func partition(pk string) int {
	return int(crc32.ChecksumIEEE([]byte(pk)) % n)
}

func bar(x int) string {
	switch {
	case x > limit:
		return "█"
	case x > limit/2:
		return "▆"
	case x > 0:
		return "▂"
	}
	return "·"
}

// 5,000 writes/s; each key lands on a partition
func load(name string, key func() string) {
	var p [n]int
	for range 5000 {
		p[partition(key())]++
	}
	rej := 0
	var b strings.Builder
	for _, x := range p {
		rej += max(0, x-limit)
		b.WriteString(bar(x))
	}
	fmt.Printf("%-26s %s  rejected %4d\n", name, b.String(), rej)
}

func main() {
	r := rand.New(rand.NewPCG(1, 2))
	// 200 stores; store-1 has 40% of the traffic
	store := func() string {
		if r.Float64() < 0.4 {
			return "store-1"
		}
		return "store-" + strconv.Itoa(2+r.IntN(199))
	}
	load("PK = date", func() string { return "2026-10-29" })
	load("PK = storeId", store)
	load("PK = storeId + suffix 0..9",
		func() string { return store() + "#" + strconv.Itoa(r.IntN(10)) })
	load("PK = orderId (UUID)", func() string {
		var id uuid.UUID
		binary.BigEndian.PutUint64(id[:8], r.Uint64())
		binary.BigEndian.PutUint64(id[8:], r.Uint64())
		return id.String()
	})
}
```

```output
PK = date                  ········█·  rejected 4000
PK = storeId               ▂▂█▂▂▂▂▂▂▂  rejected 1276
PK = storeId + suffix 0..9 ▂▂▆▂▂▆▆▆▂▂  rejected    0
PK = orderId (UUID)        ▂▆▂▂▆▂▆▂▂▆  rejected    0
```

```notes
55 = "All the day's writes on the same key: 80% rejected."
58 = "Here the suffix is drawn at random. Compute it from something in the item, like the order id, so you know where each one is."
59 = "It spreads well, but only answers \"order X\"."
```

```typescript name=partitions.ts
const N = 10;
const LIMIT = 1000;

// FNV-1a hash of the PK picks the partition
function partition(pk: string): number {
  let hash = 0x811c9dc5;
  for (const char of pk) {
    hash = Math.imul(hash ^ char.codePointAt(0)!, 0x01000193);
  }
  return (hash >>> 0) % N;
}

function bar(x: number): string {
  if (x > LIMIT) return "█";
  if (x > LIMIT / 2) return "▆";
  return x > 0 ? "▂" : "·";
}

// seeded generator (mulberry32), so the output repeats
let seed = 1;
function random(): number {
  let t = (seed += 0x6d2b79f5);
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const below = (n: number) => Math.floor(random() * n);
const hex = () => below(2 ** 32).toString(16).padStart(8, "0");

// 5,000 writes/s; each key lands on a partition
function load(name: string, key: () => string): void {
  const writes: number[] = Array.from({ length: N }, () => 0);
  for (let i = 0; i < 5000; i++) writes[partition(key())]++;
  const rejected = writes.reduce(
    (total, x) => total + Math.max(0, x - LIMIT), 0);
  const bars = writes.map(bar).join("");
  console.log(`${name.padEnd(26)} ${bars}` +
    `  rejected ${String(rejected).padStart(4)}`);
}

// 200 stores; store-1 has 40% of the traffic
const store = () =>
  random() < 0.4 ? "store-1" : `store-${2 + below(199)}`;

load("PK = date", () => "2026-10-29");
load("PK = storeId", store);
load("PK = storeId + suffix 0..9",
  () => `${store()}#${below(10)}`);
load("PK = orderId (random)", () => hex() + hex());
```

```output
PK = date                  ·······█··  rejected 4000
PK = storeId               █▂▂▂▂▂▂▂▂▂  rejected 1240
PK = storeId + suffix 0..9 ▆▆▆▆▂▂▆▂▂▆  rejected    0
PK = orderId (random)      ▆▆▂▆▆▂▂▂▂▆  rejected    0
```

```notes
45 = "Every write of the day lands on one key: 80% rejected."
48 = "The suffix is random here. Derive it from a field of the item, such as the order id, to know where each one went."
49 = "Spreads well, but the only question it answers is \"order X\"."
```

```kotlin name=partitions.kt
import java.util.Random
import java.util.UUID

const val N = 10
const val LIMIT = 1000

fun partition(pk: String) =
    (pk.hashCode() * 0x9E3779B1.toInt()).mod(N)

fun bar(x: Int) = when {
    x > LIMIT -> "█"
    x > LIMIT / 2 -> "▆"
    x > 0 -> "▂"
    else -> "·"
}

// 5,000 writes/s; each key lands on a partition
fun load(name: String, key: () -> String) {
    val p = IntArray(N)
    repeat(5000) { p[partition(key())]++ }
    val rej = p.sumOf { maxOf(0, it - LIMIT) }
    val bars = p.joinToString("") { bar(it) }
    println("%-26s %s  rejected %4d".format(name, bars, rej))
}

fun main() {
    val r = Random(1)
    // 200 stores; store-1 has 40% of the traffic
    val store = {
        if (r.nextDouble() < 0.4) "store-1"
        else "store-${2 + r.nextInt(199)}"
    }
    load("PK = date") { "2026-10-29" }
    load("PK = storeId", store)
    load("PK = storeId + suffix 0..9") {
        "${store()}#${r.nextInt(10)}"
    }
    load("PK = orderId (UUID)") {
        UUID(r.nextLong(), r.nextLong()).toString()
    }
}
```

```output
PK = date                  ····█·····  rejected 4000
PK = storeId               ▂▂▂▂▂▂▂▂▂█  rejected 1211
PK = storeId + suffix 0..9 ▂▆▂▆▂▂▆▂▆▆  rejected    0
PK = orderId (UUID)        ▂▂▆▆▂▆▂▂▆▂  rejected    0
```

```notes
33 = "All the day's writes on the same key: 80% rejected."
36 = "Here the suffix is drawn at random. Compute it from something in the item, like the order id, so you know where each one is."
38 = "It spreads well, but only answers \"order X\"."
```

```csharp name=Partitions.cs
using System.Buffers.Binary;
using System.Security.Cryptography;
using System.Text;

const int Partitions = 10, Limit = 1000;

var r = new Random(1);
// 200 stores; store-1 has 40% of the traffic
Func<string> store = () => r.NextDouble() < 0.4
    ? "store-1" : $"store-{r.Next(2, 201)}";

Load("PK = date", () => "2026-10-29");
Load("PK = storeId", store);
Load("PK = storeId + suffix 0..9",
    () => $"{store()}#{r.Next(10)}");
Load("PK = orderId (UUID)", () =>
{
    var bytes = new byte[16];
    r.NextBytes(bytes);
    return new Guid(bytes).ToString();
});

// a fixed hash: string.GetHashCode() changes on each run
static int PartitionOf(string pk) =>
    (int)(BinaryPrimitives.ReadUInt32BigEndian(MD5.HashData(
        Encoding.UTF8.GetBytes(pk)).AsSpan(4)) % Partitions);

static char Bar(int x) => x switch
{
    > Limit => '█',
    > Limit / 2 => '▆',
    > 0 => '▂',
    _ => '·',
};

// 5,000 writes/s; each key lands on a partition
static void Load(string name, Func<string> key)
{
    var p = new int[Partitions];
    for (var i = 0; i < 5000; i++) p[PartitionOf(key())]++;
    var rejected = p.Sum(x => Math.Max(0, x - Limit));
    var bars = string.Concat(p.Select(Bar));
    Console.WriteLine(
        $"{name,-26} {bars}  rejected {rejected,4}");
}
```

```output
PK = date                  ····█·····  rejected 4000
PK = storeId               ▂▂▂▂▂▂▂▂█▂  rejected 1350
PK = storeId + suffix 0..9 ▂▂▂▆▂▂▆▆▂▆  rejected    0
PK = orderId (UUID)        ▂▂▂▆▂▆▆▆▆▂  rejected    0
```

```notes
12 = "All the day's writes on the same key: 80% rejected."
14 = "Here the suffix is drawn at random. Compute it from something in the item, like the order id, so you know where each one is."
16 = "It spreads well, but only answers \"order X\"."
```

```ruby name=partitions.rb
require "random/formatter"
require "zlib"

PARTITIONS = 10
LIMIT = 1000

def partition(key) = Zlib.crc32(key) % PARTITIONS

def bar(writes)
  case writes
  when 0 then "·"
  when ..(LIMIT / 2) then "▂"
  when ..LIMIT then "▆"
  else "█"
  end
end

# 5,000 writes/s; each key lands on a partition
def simulate(name)
  counts = Array.new(5000) { partition(yield) }.tally
  writes = Array.new(PARTITIONS) { counts.fetch(it, 0) }
  rejected = writes.sum { [it - LIMIT, 0].max }
  bars = writes.map { bar(it) }.join
  label = name.ljust(26)
  puts "#{label} #{bars}  rejected #{rejected.to_s.rjust(4)}"
end

rng = Random.new(1)

# 200 stores; store-1 has 40% of the traffic
store = -> { rng.rand < 0.4 ? "store-1" : "store-#{rng.rand(2..200)}" }

simulate("PK = date") { "2026-10-29" }
simulate("PK = storeId") { store.call }
simulate("PK = storeId + suffix 0..9") { "#{store.call}##{rng.rand(10)}" }
simulate("PK = orderId (UUID)") { rng.uuid }
```

```output
PK = date                  ········█·  rejected 4000
PK = storeId               ▂▂█▂▂▂▂▂▂▂  rejected 1315
PK = storeId + suffix 0..9 ▆▂▆▂▂▆▆▆▂▂  rejected    0
PK = orderId (UUID)        ▂▂▆▆▂▆▂▆▆▂  rejected    0
```

```notes
33 = "All the day's writes on the same key: 80% rejected."
35 = "Here the suffix is drawn at random. Compute it from something in the item, like the order id, so you know where each one is."
36 = "It spreads well, but only answers \"order X\"."
```

```cpp name=partitions.cpp
#include <algorithm>
#include <array>
#include <cstdint>
#include <functional>
#include <print>
#include <random>
#include <string>
#include <string_view>

constexpr int partitions = 10;
constexpr int limit = 1000;

// FNV-1a: a fixed hash, the same on every run
int partition_of(std::string_view key) {
    std::uint32_t hash = 2166136261u;
    for (unsigned char byte : key) {
        hash = (hash ^ byte) * 16777619u;
    }
    return static_cast<int>(hash % partitions);
}

std::string_view bar(int writes) {
    if (writes > limit) {
        return "█";
    }
    if (writes > limit / 2) {
        return "▆";
    }
    return writes > 0 ? "▂" : "·";
}

// 5,000 writes/s; each key lands on one partition
void load(std::string_view name, const std::function<std::string()>& key) {
    std::array<int, partitions> writes{};
    for (int i = 0; i < 5000; i++) {
        writes[partition_of(key())]++;
    }
    std::string bars;
    int rejected = 0;
    for (int w : writes) {
        rejected += std::max(0, w - limit);
        bars += bar(w);
    }
    std::println("{:<26} {}  rejected {:4}", name, bars, rejected);
}

int main() {
    std::mt19937 random(1);
    // 200 shops; shop-1 has 40% of the traffic
    auto shop = [&random]() -> std::string {
        if (random() % 10 < 4) {
            return "shop-1";
        }
        return "shop-" + std::to_string(2 + random() % 199);
    };
    load("PK = date", [] { return std::string("2026-10-29"); });
    load("PK = shopId", shop);
    load("PK = shopId + suffix 0..9", [&] { return shop() + "#" + std::to_string(random() % 10); });
    load("PK = orderId", [&random] { return std::to_string(random()); });
}
```

```output
PK = date                  ·······█··  rejected 4000
PK = shopId                ▂▂▂▂▂▂▂▂▂█  rejected 1338
PK = shopId + suffix 0..9  ▂▆▆▆▂▂▆▆▆▂  rejected    0
PK = orderId               ▂▆▆▆▆▂▂▂▂▆  rejected    0
```

```notes
19 = "DynamoDB hashes the PK to pick the partition. FNV-1a here stands in for that internal hash."
48 = "With a fixed seed, `std::mt19937` gives the same sequence on every run."
56 = "Every write of the day on the same key: 80% rejected."
58 = "Here the suffix is random. Derive it from something in the item, such as the order id, to know where each one is."
59 = "It spreads well, but only answers \"order X\"."
```

```panel
kind = "table"
title = "Two paths"
caption = "On-demand mode adjusts the capacity of the whole table, not the limit of each partition."
header = ["Fix", "Write", "Read"]
rows = [
  ["suffix on the hot PK", "spreads over N keys", "N parallel Queries, then merge"],
  ["PK = orderId + GSI by store", "spreads", "the GSI also has partitions and heats up the same way"],
]
```

# Going deeper: the bill doubled and the rest of the map

- High bill: Cost Explorer by service and tag, then by usage type. NAT, cross-zone traffic, logs and Scans do not show up in the diagram.
- S3 and DynamoDB through the NAT: a free gateway endpoint. Other services: an interface endpoint, which pays off with volume.
- At the edge, an ALB is enough for Spring on ECS; API Gateway comes in with Lambda, keys and usage plans.

## incidente-fatura.log

{{quiz:c5-incident-1}}

## borda-e-config.md

```md
# Edge, secrets and log cost
- **ALB** (Application Load Balancer) is enough for Spring on ECS. API Gateway comes in with Lambda, keys and per-client usage plans, and cuts off at 29 s by default.
- **Secrets Manager** has rotation and bills per secret. **Parameter Store** holds configuration and SecureString, and the standard tier is free.
- **CloudWatch Logs** bills per GB ingested and keeps forever without retention. DEBUG and request bodies cost more than the server.
- **LocalStack** requires an account and token since March 2026. Alternatives: ElasticMQ and Moto.
- The best test isolates the SDK behind an interface of your own.
- **DynamoDB**: on-demand is great for uneven load. With high, steady load, provisioned capacity with auto scaling is much cheaper.
```

```notes
3 = "Read once and cache it, respecting rotation; never on every request."
5 = "In CI (Continuous Integration) too: the token becomes a pipeline secret."
```
