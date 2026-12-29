+++
title = "AWS for backend"
npc = "Captain Eclusa"
hello = [
  "Halt! Nobody docks in my shipyard without passing the gatehouse.",
  "Each quay has its list of who may enter. And nobody gets past my deny list.",
]
after = "Name on the deny list, door shut. Not even the admiral gets through."

[techniques.explicit-deny-wins]
name = "Explicit deny wins"
desc = "What must never happen gets an explicit Deny: no Allow, not even AdministratorAccess, overrides it."

[techniques.generous-visibility-timeout]
name = "Visibility above the worst case"
desc = "A visibility timeout longer than the slowest processing (or extended during it), so the message doesn't return to the queue mid-work."

[techniques.source-security-group]
name = "Security group as the source"
desc = "The database accepts port 5432 only from whoever has sg-app, never from 0.0.0.0/0; the rule holds even when IPs change."
+++

# The POST's path to the database

- Only the ALB sits in the public subnet; the task and the database go in the private ones.
- A security group only allows, can cite another security group and drops silently: with no rule, the pool waits 30 s.

## ideia.md

```md
# The POST's path to the database
- On **AWS** (Amazon Web Services), a region has several **AZs** (Availability Zones): data centers with their own network.
- The **VPC** (Virtual Private Cloud) is your network, split into subnets by zone. A **public** subnet has a route to the internet gateway.
- Only the **ALB** (Application Load Balancer) sits in the public ones.
- The **ECS** (Elastic Container Service) task and the **RDS** (Relational Database Service) database sit in the **private** ones, with no public IP.
- A **security group** only allows, keeps state and can cite another security group as the source.
- Whatever has no rule **vanishes silently**.
```

```notes
5 = "Private all the way to SQS (Simple Queue Service) requires NAT (Network Address Translation) or a VPC endpoint. NAT charges per GB."
```

```panel
kind = "flow"
title = "The POST /orders, arrow by arrow"
caption = "Each arrow has a rule; the source is a security group, not an IP. "
steps = [
  "client",
  "Route 53",
  "internet gateway",
  "ALB (public)",
  "ECS task (private)",
  "RDS (private)",
]
```

## incidente-sg.log

{{quiz:c1-incident-1}}

# Who can do what: IAM

- IAM evaluates in three steps: a matching Deny denies; otherwise a matching Allow permits; otherwise it denies.
- There is no order among policies: not even AdministratorAccess overrides a Deny.
- The service assumes a role and gets a temporary credential, never an access key in the code.
- The execution role acts before the code (image, logs, secrets); the task role is the code's.

## ideia.md

```md
# Who can do what
- Every call goes through **IAM** (Identity and Access Management).
- Three steps: a matching **Deny** denies; otherwise a matching **Allow** permits; otherwise it denies.
- The service assumes a **role** and gets a temporary credential. Never an access key in the code.
- The **task role** is your code's. The **execution role** acts before it: it pulls the image from **ECR** (Elastic Container Registry) and ships logs.
- **Least privilege**: specific actions and **ARNs** (Amazon Resource Name), never `s3:*` on `*`.
```

```notes
3 = "A bucket policy can deny anyone not coming through the VPC endpoint (aws:SourceVpce): it protects even against a leaked key."
```

```panel
kind = "list"
title = "IAM's order"
caption = "In the same account, a single Allow on the identity OR on the resource is enough."
items = [
  "1. Does a Deny match? **Deny.**",
  "2. Does an Allow match? **Permit.**",
  "3. Nothing matched? **Deny.**",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-ecs.log

{{quiz:c2-incident-1}}

# The queue delivers at least once

- Standard SQS delivers at least once: receiving hides the message, and only deleting removes it.
- Pass the visibility timeout without deleting and it comes back, so the work runs twice.
- The fix: a timeout above the worst case and a consumer that is idempotent by the order id.
- The DLQ gets the message after maxReceiveCount receives, not when the timeout runs out.

## ideia.md

```md
# The queue delivers at least once
- Like the kitchen tray: the dish picked up vanishes from the tray for a while, the **visibility timeout** (30 s by default).
- Standard SQS delivers **at least once**, with no guaranteed order.
- Done? **Delete it**. If you don't delete in time, the message goes back to another consumer.
- Always failing? It goes to the **DLQ** (Dead-Letter Queue) after `maxReceiveCount` receives.
- Duplicate work is normal: the consumer is **idempotent**, by the natural key (the order id).
```

```notes
4 = "Spring Cloud AWS 3's @SqsListener: deletes if the method finishes without an exception."
```

```panel
kind = "table"
title = "standard x FIFO"
caption = "Neither one removes the need for an idempotent consumer."
header = ["", "standard", "FIFO"]
rows = [
  ["Order", "no guarantee", "per message group"],
  ["Deduplication", "none", "of sends, in a 5-minute window"],
  ["Throughput", "almost unlimited", "lower"],
]
```

## MessageQueue.java

```java
public class MessageQueue {
    // SQS: whoever receives leaves the message invisible
    // for "vis" seconds; if it isn't deleted, it comes back.
    static int deliveries(int duration, int vis) {
        int n = 0, visibleAt = 0;
        int deleteAt = Integer.MAX_VALUE;
        for (int t = 0; t <= 120; t++) {
            if (t == deleteAt) break; // deleted
            if (t < visibleAt) continue;
            n++; // a consumer receives
            visibleAt = t + vis;
            deleteAt = Math.min(deleteAt, t + duration);
            System.out.println("  t=" + t
                + "s delivery " + n);
        }
        return n;
    }

    static void scenario(int duration, int vis) {
        System.out.println("processing takes " + duration
            + " s, visibility " + vis + " s:");
        int n = deliveries(duration, vis);
        System.out.println("  invoices issued: " + n);
    }

    public static void main(String[] args) {
        scenario(12, 30);
        scenario(45, 30); // went past the timeout
        scenario(45, 90); // timeout > worst case
    }
}
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
11 = "Receiving hides, it doesn't delete: SQS doesn't know the consumer is still working."
28 = "SQS counts ApproximateReceiveCount: a 2nd delivery is already a sign of slow processing."
```

```python name=message_queue.py
# SQS: whoever receives leaves the message invisible
# for "vis" seconds; if it isn't deleted, it comes back.
def deliveries(duration: int, vis: int) -> int:
    count = 0
    visible_at = 0
    delete_at = float("inf")
    for t in range(121):
        if t == delete_at:
            break  # deleted
        if t < visible_at:
            continue
        count += 1  # a consumer receives
        visible_at = t + vis
        delete_at = min(delete_at, t + duration)
        print(f"  t={t}s delivery {count}")
    return count


def scenario(duration: int, vis: int) -> None:
    print(f"processing takes {duration} s, visibility {vis} s:")
    count = deliveries(duration, vis)
    print(f"  invoices issued: {count}")


scenario(12, 30)
scenario(45, 30)  # went past the timeout
scenario(45, 90)  # timeout > worst case
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
13 = "Receiving hides, it doesn't delete: SQS doesn't know the consumer is still working."
14 = "In boto3, you delete it yourself: `delete_message`."
15 = "A 2nd delivery in ApproximateReceiveCount is a sign of slow or failed processing."
```

```go name=message_queue.go
package main

import "fmt"

// SQS: whoever receives leaves the message invisible
// for "vis" seconds; if it isn't deleted, it comes back.
func deliveries(duration, vis int) int {
	n, visibleAt := 0, 0
	deleteAt := -1 // no delete scheduled yet
	for t := range 121 {
		if t == deleteAt {
			break // deleted
		}
		if t < visibleAt {
			continue
		}
		n++ // a consumer receives
		visibleAt = t + vis
		if deleteAt < 0 {
			deleteAt = t + duration
		}
		fmt.Printf("  t=%ds delivery %d\n", t, n)
	}
	return n
}

func scenario(duration, vis int) {
	fmt.Printf("processing takes %d s, visibility %d s:\n",
		duration, vis)
	fmt.Println("  invoices issued:", deliveries(duration, vis))
}

func main() {
	scenario(12, 30)
	scenario(45, 30) // went past the timeout
	scenario(45, 90) // timeout > worst case
}
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
17 = "Receiving hides, it doesn't delete: SQS doesn't know the consumer is still working."
35 = "SQS counts ApproximateReceiveCount: a 2nd delivery is already a sign of slow processing."
```

```typescript name=message-queue.ts
// SQS: whoever receives leaves the message invisible
// for "vis" seconds; if it isn't deleted, it comes back.
function deliveries(duration: number, vis: number): number {
  let count = 0;
  let visibleAt = 0;
  let deleteAt = Infinity;
  for (let t = 0; t <= 120 && t < deleteAt; t++) {
    if (t < visibleAt) continue;
    count++; // a consumer receives
    visibleAt = t + vis;
    deleteAt = Math.min(deleteAt, t + duration);
    console.log(`  t=${t}s delivery ${count}`);
  }
  return count;
}

function scenario(duration: number, vis: number): void {
  console.log(`processing takes ${duration} s, ` +
    `visibility ${vis} s:`);
  const count = deliveries(duration, vis);
  console.log(`  invoices issued: ${count}`);
}

scenario(12, 30);
scenario(45, 30); // went past the timeout
scenario(45, 90); // timeout > worst case
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
9 = "Receiving hides the message and does not delete it: the queue has no idea the consumer is still busy."
21 = "A second delivery shows up in ApproximateReceiveCount: an early sign that processing is slow."
```

```kotlin name=queue.kt
// SQS: whoever receives leaves the message invisible
// for "vis" seconds; if it isn't deleted, it comes back.
fun deliveries(duration: Int, vis: Int): Int {
    var n = 0
    var visibleAt = 0
    var deleteAt = Int.MAX_VALUE
    for (t in 0..120) {
        if (t == deleteAt) break // deleted
        if (t < visibleAt) continue
        n++ // a consumer receives
        visibleAt = t + vis
        deleteAt = minOf(deleteAt, t + duration)
        println("  t=${t}s delivery $n")
    }
    return n
}

fun main() {
    // 12 s fits; 45 s overruns; visibility > worst case
    val scenarios = listOf(12 to 30, 45 to 30, 45 to 90)
    for ((duration, vis) in scenarios) {
        println("processing takes $duration s, visibility $vis s:")
        val n = deliveries(duration, vis)
        println("  invoices issued: $n")
    }
}
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
11 = "Receiving hides, it doesn't delete: SQS doesn't know the consumer is still working."
24 = "SQS counts ApproximateReceiveCount: a 2nd delivery is already a sign of slow processing."
```

```csharp name=MessageQueue.cs
Scenario(12, 30);
Scenario(45, 30); // went past the timeout
Scenario(45, 90); // timeout > worst case

static void Scenario(int duration, int vis)
{
    Console.WriteLine(
        $"processing takes {duration} s, visibility {vis} s:");
    var n = Deliveries(duration, vis);
    Console.WriteLine($"  invoices issued: {n}");
}

// SQS: whoever receives leaves the message invisible
// for "vis" seconds; if it isn't deleted, it comes back.
static int Deliveries(int duration, int vis)
{
    int n = 0, visibleAt = 0, deleteAt = int.MaxValue;
    // t == deleteAt means the consumer deleted it
    for (var t = 0; t <= 120 && t != deleteAt; t++)
    {
        if (t < visibleAt) continue;
        n++; // a consumer receives
        visibleAt = t + vis;
        deleteAt = Math.Min(deleteAt, t + duration);
        Console.WriteLine($"  t={t}s delivery {n}");
    }
    return n;
}
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
2 = "SQS counts ApproximateReceiveCount: a 2nd delivery is already a sign of slow processing."
23 = "Receiving hides, it doesn't delete: SQS doesn't know the consumer is still working."
24 = "In .NET, your code deletes it: `DeleteMessageAsync`."
```

```ruby name=message_queue.rb
# SQS: whoever receives leaves the message invisible
# for "vis" seconds; if it isn't deleted, it comes back.
def deliveries(duration, vis)
  delete_at = duration # the first consumer finishes here
  receipts = 0.step(by: vis, to: 120).take_while { it < delete_at }
  receipts.each.with_index(1) do |t, n|
    puts "  t=#{t}s delivery #{n}"
  end
  receipts.size
end

def scenario(duration, vis)
  puts "processing takes #{duration} s, visibility #{vis} s:"
  puts "  invoices issued: #{deliveries(duration, vis)}"
end

scenario(12, 30)
scenario(45, 30) # went past the timeout
scenario(45, 90) # timeout > worst case
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
4 = "`Aws::SQS::QueuePoller` deletes after a block without errors."
5 = "Receiving hides, it doesn't delete: SQS doesn't know the consumer is still working."
7 = "SQS counts ApproximateReceiveCount: a 2nd delivery is already a sign of slow processing."
```

```cpp name=message_queue.cpp
#include <algorithm>
#include <climits>
#include <print>

// SQS: whoever receives leaves the message invisible
// for "vis" seconds; if it isn't deleted, it comes back.
int deliveries(int duration, int vis) {
    int count = 0;
    int visible_at = 0;
    int delete_at = INT_MAX;
    for (int t = 0; t <= 120 && t != delete_at; t++) {
        if (t < visible_at) {
            continue;
        }
        count++; // a consumer receives
        visible_at = t + vis;
        delete_at = std::min(delete_at, t + duration);
        std::println("  t={}s delivery {}", t, count);
    }
    return count;
}

void scenario(int duration, int vis) {
    std::println("processing takes {} s, visibility {} s:", duration, vis);
    int count = deliveries(duration, vis);
    std::println("  invoices issued: {}", count);
}

int main() {
    scenario(12, 30);
    scenario(45, 30); // went past the timeout
    scenario(45, 90); // timeout > worst case
}
```

```output
processing takes 12 s, visibility 30 s:
  t=0s delivery 1
  invoices issued: 1
processing takes 45 s, visibility 30 s:
  t=0s delivery 1
  t=30s delivery 2
  invoices issued: 2
processing takes 45 s, visibility 90 s:
  t=0s delivery 1
  invoices issued: 1
```

```notes
16 = "Receiving hides, it doesn't delete: SQS doesn't know the consumer is still working."
17 = "In a real consumer, your code calls `DeleteMessage` only after the work succeeds."
18 = "SQS counts ApproximateReceiveCount: a 2nd delivery is already a sign of slow or failed processing."
```

## incidente-nota.log

{{quiz:c3-incident-1}}

# Where it runs and when the zone goes down

- A stable Spring Boot API runs in a container on ECS with Fargate: a warm JVM and a normal pool.
- Lambda suits events, but it charges a cold start, 30 minutes per run and a burst of connections.
- Multi-AZ is something you design up front: each zone must handle all the traffic on its own.
- On an RDS failover, the same name points to another IP and the pool must reconnect.

## ideia.md

```md
# Where it runs and when the zone goes down
- **EC2** (Elastic Compute Cloud) is buying the car: the operating system is yours.
- **ECS with Fargate** is renting with a driver: you hand over the container. It fits the stable API.
- **Lambda** is the ride-hailing app: good for events, but with the JVM's cold start, 30 minutes per run and a burst of connections on the database.
- **Multi-AZ** is spare room per zone: each one handles all the traffic, or the one left over falls to overload.
- On an RDS failover, the same name points to another IP: open connections die.
```

```notes
6 = "The JVM's DNS up to 60 s and the pool's maxLifetime were already seen at the harbor: this is where they matter."
```

```panel
kind = "table"
title = "Where to run"
caption = "EKS (Elastic Kubernetes Service): real Kubernetes, only if the company already uses it."
header = ["", "You take care of", "Watch out for"]
rows = [
  ["EC2", "operating system, patching, scaling", "an idle instance costs the same"],
  ["ECS + Fargate", "image and task configuration", "price per vCPU, above well-used EC2"],
  ["Lambda", "only the code", "cold start, 30 min, connections"],
]
```

## incidente-zona.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- A secret in the task definition is read once, when the container starts: rotation doesn't reach the old tasks.
- Across accounts both sides must allow, and the SCP only limits.
- Disaster recovery starts with each service's RTO and RPO.

## incidente-rotacao.log

{{quiz:c5-incident-1}}

## envelope.md

```md
# Encrypting a large document: envelope
- **KMS** (Key Management Service) encrypts up to 4,096 bytes per call, and there is a call quota.
- So: `GenerateDataKey`, encrypt locally, store the encrypted data key alongside, `Decrypt` only that key on read.
- The KMS key never leaves KMS.
- The key policy and CloudTrail say who can and who decrypted.
```

```panel
kind = "flow"
title = "Envelope encryption"
caption = "The AWS Encryption SDK and S3 and RDS encryption do this under the hood."
steps = [
  "GenerateDataKey",
  "local encrypt",
  "store",
  "read",
]
```

```panel
kind = "list"
title = "What else it digs into"
items = [
  "**SCP** (Service Control Policy): a ceiling on everything an organization account's principals can do. It never grants, only limits. Across accounts, both sides must allow.",
  "**RDS** (Relational Database Service) Proxy lends a real connection only for the length of the transaction. Session state in PostgreSQL (a session SET, a temporary table, a cursor) pins the client to the connection: that's **pinning**.",
  "Whole region down: before the architecture, two numbers per service. **RTO** (Recovery Time Objective) and **RPO** (Recovery Point Objective). The lower they are, the more expensive the strategy, from backup to active-active.",
]
```
