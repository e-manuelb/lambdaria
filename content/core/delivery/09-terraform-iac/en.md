+++
title = "Terraform and infrastructure as code"
npc = "Mr. Nanquim"
hello = [
  "Nothing goes up here without a blueprint, and nothing comes down until I see the risk.",
  "Before every job, I compare the blueprint with what is already standing in the yard.",
]
after = "Read the whole blueprint. A -/+ on a database is a demolition."

[techniques.read-the-plan]
name = "Read the -/+ in the plan"
desc = "Review the plan, not just the HCL diff, and block any destroy in production without approval in the pipeline."

[techniques.moved-block]
name = "The moved block"
desc = "Renamed a resource or module? moved { from, to } changes only the address in the state, destroying nothing in the cloud."

[techniques.state-lock]
name = "Remote state with a lock"
desc = "State in a shared, encrypted backend with a lock, so two applies don't erase each other's work."
+++

# Blueprint, notebook and ground: state and plan

- I declare what I want; Terraform compares code, state and the real cloud and works out only what is missing.
- The state links an address to a real identifier. In the plan: + creates, ~ changes, -/+ recreates, - destroys.
- Drift is the cloud differing from the code. The scheduled plan detects it, and the cause is written in the console.

## ideia.md

```md
# The list, the notebook and the bill
- The code is the **list**, the state is the **notebook** of what already exists, the plan is the **bill** of what is missing.
- You declare what you want in **HCL** (HashiCorp Configuration Language). Each resource comes from a provider, like the **AWS** (Amazon Web Services) one.
- The **state** links the address to the real identifier, with the attributes: `aws_db_instance.payments` → `db-ABC123`.
- The flow: refresh (the cloud updates the state), diff, plan, apply, state saved.
- In the plan: **+** creates, **~** changes in place, **-/+** destroys and recreates, **-** destroys.
```

```notes
4 = "The state stores attributes, passwords included: that is why it is sensitive."
5 = "A dependency graph decides the order and what runs in parallel."
```

```panel
kind = "flow"
title = "A plan, step by step"
steps = [
  "HCL code",
  "refresh",
  "diff",
  "plan",
  "apply",
]
```

## Plan.java

```java
import java.util.*;

public class Plan {
    // attributes that don't change in place (ForceNew)
    static Set<String> FORCE_NEW =
        Set.of("availability_zone", "bucket");

    // compares the state (has) with the code (wants)
    static String action(Map<String, String> has,
                         Map<String, String> wants) {
        if (has == null) return "+   create";
        if (wants == null) return "-   destroy";
        String action = "    nothing to do";
        for (var e : wants.entrySet()) {
            if (e.getValue().equals(has.get(e.getKey())))
                continue;
            if (FORCE_NEW.contains(e.getKey()))
                return "-/+ recreate (" + e.getKey() + ")";
            action = "~   change " + e.getKey();
        }
        return action;
    }

    static Map<String, String> db(String cls, String az) {
        return new TreeMap<>(Map.of("instance_class",
            cls, "availability_zone", az));
    }

    static void scenario(String name,
                         Map<String, String> has,
                         Map<String, String> wants) {
        System.out.printf("%-14s %s%n",
            name, action(has, wants));
    }

    public static void main(String[] args) {
        var st = db("db.t3.medium", "eu-west-1a");
        scenario("same:", st,
            db("db.t3.medium", "eu-west-1a"));
        scenario("bigger class:", st,
            db("db.r6g.large", "eu-west-1a"));
        scenario("other zone:", st,
            db("db.t3.medium", "eu-west-1b"));
        // renamed in the code, with no moved block:
        scenario("old name:", st, null);
        scenario("new name:", null, st);
    }
}
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ recreate (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
5 = "An attribute that doesn't change on an existing resource, like a database's zone. The provider marks \"forces replacement\"."
42 = "Same code change, opposite effect to the class: a new database is born empty."
45 = "Renaming in the code becomes destroying the old one and creating the new one. Chapter 2 fixes this."
```

```python name=plan.py
# attributes that don't change in place (ForceNew)
FORCE_NEW = {"availability_zone", "bucket"}


# compares the state (has) with the code (wants)
def action(has: dict | None, wants: dict | None) -> str:
    if has is None:
        return "+   create"
    if wants is None:
        return "-   destroy"
    result = "    nothing to do"
    for key, value in wants.items():
        if has.get(key) == value:
            continue
        if key in FORCE_NEW:
            return f"-/+ recreate ({key})"
        result = f"~   change {key}"
    return result


def db(cls: str, az: str) -> dict:
    return {"availability_zone": az,
            "instance_class": cls}


def scenario(name: str, has: dict | None,
             wants: dict | None) -> None:
    print(f"{name:<14} {action(has, wants)}")


st = db("db.t3.medium", "eu-west-1a")
scenario("same:", st,
         db("db.t3.medium", "eu-west-1a"))
scenario("bigger class:", st,
         db("db.r6g.large", "eu-west-1a"))
scenario("other zone:", st,
         db("db.t3.medium", "eu-west-1b"))
# renamed in the code, with no moved block:
scenario("old name:", st, None)
scenario("new name:", None, st)
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ recreate (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
2 = "An attribute that doesn't change on an existing resource, like a database's zone. The provider marks \"forces replacement\"."
37 = "Same code change, opposite effect to the class: a new database is born empty."
40 = "Renaming in the code becomes destroying the old one and creating the new one. Chapter 2 fixes this."
```

```go name=plan.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

// attributes that don't change in place (ForceNew)
var forceNew = []string{"availability_zone", "bucket"}

// compares the state (has) with the code (wants)
func action(has, wants map[string]string) string {
	if has == nil {
		return "+   create"
	}
	if wants == nil {
		return "-   destroy"
	}
	result := "    nothing to do"
	for _, key := range slices.Sorted(maps.Keys(wants)) {
		if wants[key] == has[key] {
			continue
		}
		if slices.Contains(forceNew, key) {
			return "-/+ recreate (" + key + ")"
		}
		result = "~   change " + key
	}
	return result
}

func db(class, az string) map[string]string {
	return map[string]string{
		"instance_class": class, "availability_zone": az}
}

func scenario(name string, has, wants map[string]string) {
	fmt.Printf("%-14s %s\n", name, action(has, wants))
}

func main() {
	st := db("db.t3.medium", "eu-west-1a")
	scenario("same:", st,
		db("db.t3.medium", "eu-west-1a"))
	scenario("bigger class:", st,
		db("db.r6g.large", "eu-west-1a"))
	scenario("other zone:", st,
		db("db.t3.medium", "eu-west-1b"))
	// renamed in the code, with no moved block:
	scenario("old name:", st, nil)
	scenario("new name:", nil, st)
}
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ recreate (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
10 = "An attribute that doesn't change on an existing resource, like a database's zone. The provider marks \"forces replacement\"."
48 = "Same code change, opposite effect to the class: a new database is born empty."
50 = "Renaming in the code becomes destroying the old one and creating the new one. Chapter 2 fixes this."
```

```typescript name=plan.ts
// attributes that don't change in place (ForceNew)
const FORCE_NEW = new Set(["availability_zone", "bucket"]);

type Attrs = Record<string, string>;

// compares the state (has) with the code (wants)
function action(has: Attrs | null, wants: Attrs | null): string {
  if (has === null) return "+   create";
  if (wants === null) return "-   destroy";
  let result = "    nothing to do";
  for (const [key, value] of Object.entries(wants)) {
    if (has[key] === value) continue;
    if (FORCE_NEW.has(key)) return `-/+ recreate (${key})`;
    result = `~   change ${key}`;
  }
  return result;
}

const db = (cls: string, az: string): Attrs =>
  ({ availability_zone: az, instance_class: cls });

function scenario(name: string, has: Attrs | null,
                  wants: Attrs | null): void {
  console.log(`${name.padEnd(14)} ${action(has, wants)}`);
}

const st = db("db.t3.medium", "eu-west-1a");
scenario("same:", st, db("db.t3.medium", "eu-west-1a"));
scenario("bigger class:", st, db("db.r6g.large", "eu-west-1a"));
scenario("other zone:", st, db("db.t3.medium", "eu-west-1b"));
// renamed in the code, with no moved block:
scenario("old name:", st, null);
scenario("new name:", null, st);
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ recreate (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
2 = "Some attributes, such as the zone of a database, cannot change on a live resource. The provider flags it as \"forces replacement\"."
30 = "The same kind of code edit as the class, with the opposite effect: the new database starts empty."
32 = "A rename in the code turns into destroying one and creating another. Chapter 2 solves it."
```

```kotlin name=plan.kt
// attributes that don't change in place (ForceNew)
val forceNew = setOf("availability_zone", "bucket")

// compares the state (has) with the code (wants)
fun action(has: Map<String, String>?,
           wants: Map<String, String>?): String {
    if (has == null) return "+   create"
    if (wants == null) return "-   destroy"
    val changed = wants.keys.filter { wants[it] != has[it] }
    val fixed = changed.firstOrNull { it in forceNew }
    return when {
        fixed != null -> "-/+ recreate ($fixed)"
        changed.isNotEmpty() -> "~   change ${changed.last()}"
        else -> "    nothing to do"
    }
}

fun db(cls: String, az: String) = sortedMapOf(
    "instance_class" to cls, "availability_zone" to az)

fun scenario(name: String, has: Map<String, String>?,
             wants: Map<String, String>?) =
    println("%-14s %s".format(name, action(has, wants)))

fun main() {
    val st = db("db.t3.medium", "eu-west-1a")
    scenario("same:", st, db("db.t3.medium", "eu-west-1a"))
    scenario("bigger class:", st,
        db("db.r6g.large", "eu-west-1a"))
    scenario("other zone:", st,
        db("db.t3.medium", "eu-west-1b"))
    // renamed in the code, with no moved block:
    scenario("old name:", st, null)
    scenario("new name:", null, st)
}
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ recreate (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
2 = "An attribute that doesn't change on an existing resource, like a database's zone. The provider marks \"forces replacement\"."
30 = "Same code change, opposite effect to the class: a new database is born empty."
33 = "Renaming in the code becomes destroying the old one and creating the new one. Chapter 2 fixes this."
```

```ruby name=plan.rb
# attributes that don't change in place (ForceNew)
FORCE_NEW = %w[availability_zone bucket].freeze

# compares the state (has) with the code (wants)
def action(has, wants)
  return "+   create" unless has
  return "-   destroy" unless wants

  changed = wants.keys.reject { |key| wants[key] == has[key] }
  blocker = changed.find { |key| FORCE_NEW.include?(key) }
  return "-/+ recreate (#{blocker})" if blocker
  return "    nothing to do" if changed.empty?

  "~   change #{changed.last}"
end

def db(cls, zone)
  { "availability_zone" => zone, "instance_class" => cls }
end

def scenario(name, has, wants)
  puts "#{name.ljust(14)} #{action(has, wants)}"
end

st = db("db.t3.medium", "eu-west-1a")
scenario("same:", st, db("db.t3.medium", "eu-west-1a"))
scenario("bigger class:", st, db("db.r6g.large", "eu-west-1a"))
scenario("other zone:", st, db("db.t3.medium", "eu-west-1b"))
# renamed in the code, with no moved block:
scenario("old name:", st, nil)
scenario("new name:", nil, st)
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ recreate (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
2 = "An attribute that doesn't change on an existing resource, like a database's zone. The provider marks \"forces replacement\"."
27 = "Same code change, opposite effect to the class: a new database is born empty."
30 = "Renaming in the code becomes destroying the old one and creating the new one. Chapter 2 fixes this."
```

```csharp name=Plan.cs
// attributes that don't change in place (ForceNew)
HashSet<string> forceNew = ["availability_zone", "bucket"];

var st = Db("db.t3.medium", "eu-west-1a");
Scenario("same:", st, Db("db.t3.medium", "eu-west-1a"));
Scenario("bigger class:", st,
    Db("db.r6g.large", "eu-west-1a"));
Scenario("other zone:", st,
    Db("db.t3.medium", "eu-west-1b"));
// renamed in the code, with no moved block:
Scenario("old name:", st, null);
Scenario("new name:", null, st);

// compares the state (has) with the code (wants)
string Action(IDictionary<string, string>? has,
              IDictionary<string, string>? wants)
{
    if (has is null) return "+   create";
    if (wants is null) return "-   destroy";
    var changed = wants.Keys
        .Where(key => wants[key] != has[key]).ToList();
    if (changed.Find(forceNew.Contains) is { } blocker)
        return $"-/+ recreate ({blocker})";
    return changed is [var first, ..]
        ? $"~   change {first}" : "    nothing to do";
}

static SortedDictionary<string, string> Db(
    string cls, string az) => new()
    {
        ["instance_class"] = cls,
        ["availability_zone"] = az,
    };

void Scenario(string name, IDictionary<string, string>? has,
              IDictionary<string, string>? wants) =>
    Console.WriteLine($"{name,-14} {Action(has, wants)}");
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ recreate (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
2 = "An attribute that doesn't change on an existing resource, like a database's zone. The provider marks \"forces replacement\"."
8 = "Same code change, opposite effect to the class: a new database is born empty."
11 = "Renaming in the code becomes destroying the old one and creating the new one. Chapter 2 fixes this."
```

```cpp name=plan.cpp
#include <map>
#include <optional>
#include <print>
#include <set>
#include <string>
#include <string_view>

using Resource = std::map<std::string, std::string>;

// attributes that can't change in place (ForceNew)
const std::set<std::string> force_new{"availability_zone", "bucket"};

// compares the state (have) with the code (want)
std::string action(const std::optional<Resource>& have, const std::optional<Resource>& want) {
    if (!have) {
        return "+   create";
    }
    if (!want) {
        return "-   destroy";
    }
    std::string result = "    nothing to do";
    for (const auto& [key, value] : *want) {
        if (have->contains(key) && have->at(key) == value) {
            continue;
        }
        if (force_new.contains(key)) {
            return "-/+ replace (" + key + ")";
        }
        result = "~   change " + key;
    }
    return result;
}

Resource db(const std::string& size, const std::string& zone) {
    return {{"instance_class", size}, {"availability_zone", zone}};
}

void scenario(std::string_view name, const std::optional<Resource>& have,
              const std::optional<Resource>& want) {
    std::println("{:<14} {}", name, action(have, want));
}

int main() {
    auto state = db("db.t3.medium", "eu-west-1a");
    scenario("same:", state, db("db.t3.medium", "eu-west-1a"));
    scenario("bigger class:", state, db("db.r6g.large", "eu-west-1a"));
    scenario("other zone:", state, db("db.t3.medium", "eu-west-1b"));
    // renamed in the code, without a moved block:
    scenario("old name:", state, std::nullopt);
    scenario("new name:", std::nullopt, state);
}
```

```output
same:              nothing to do
bigger class:  ~   change instance_class
other zone:    -/+ replace (availability_zone)
old name:      -   destroy
new name:      +   create
```

```notes
11 = "An attribute that can't change on an existing resource, such as a database's zone. The provider marks \"forces replacement\"."
14 = "`std::optional` says the resource may not exist: an empty side means create or destroy."
47 = "Same kind of code change, opposite effect to the class one: a new database starts empty."
49 = "Renaming in the code becomes destroying the old one and creating the new one. Chapter 2 fixes this."
```

```panel
kind = "table"
title = "The symbols on a database"
caption = "A -/+ shows up as 1 to add and 1 to destroy, with 0 to change."
header = ["Symbol", "Effect", "Risk"]
rows = [
  ["+", "creates", "new database, empty"],
  ["~", "changes in place", "low: the data stays"],
  ["-/+", "destroys and recreates", "loses the data"],
  ["-", "destroys", "loses the data"],
]
```

## incidente-drift.log

{{quiz:c1-incident-1}}

# What demolishes without warning: renaming and protecting

- A new address is a new resource: renaming a resource or module becomes destroying the old one and creating the new one.
- The moved block says "it's the same resource" and touches only the state. After it, the database plan shows zero changes.
- A resource with data has layers: prevent_destroy, deletion_protection, a pipeline rule and a reviewer who reads the plan.

## ideia.md

```md
# The address is the identity
- The address is `[module.name.]type.name`. The name in the cloud, like the database's identifier, is not the address.
- A new address is a new resource: renaming becomes destroy and create.
- The **moved** block says "it's the same resource" and touches only the state. It goes in the code, reviewed in the **PR** (Pull Request) and applied in each environment.
- A resource with data has layers of protection: `prevent_destroy`, `deletion_protection`, a pipeline rule and whoever reads the plan.
```

```notes
4 = "After the moved, if the plan still shows -/+, some ForceNew attribute changed too."
5 = "prevent_destroy makes the plan fail. deletion_protection belongs to AWS and blocks even whoever deletes through the console."
```

```panel
kind = "text"
title = "The moved block"
caption = "After it, the database plan shows zero changes."
lines = [
  "`from = module.billing.aws_db_instance.this`",
  "`to   = module.payments.aws_db_instance.this`",
]
```

## plan-rename.txt

{{quiz:c2-incident-1}}

## armadilha.java

{{quiz:c2-trap-1}}

# As a team: one notebook, one pen

- The state lives in a remote backend with encryption, versioning and a lock, never on a laptop or in Git.
- Without a lock, two applies start from one state and the last write wins: the other's resource becomes an orphan. The import brings the object back into the state.
- Team change: a PR with the plan commented, apply by the pipeline with a short-lived credential. No secrets in code.

## ideia.md

```md
# One notebook, one pen
- The state lives in a **remote backend**: **S3** (Simple Storage Service), with `encrypt`, versioning and a lock. Not on the laptop or in Git.
- The lock is `use_lockfile` (Terraform 1.10+). Without it, the last write wins.
- The flow: PR, fmt and validate, commented plan, merge, apply by the pipeline.
- The pipeline uses a short-lived credential via **OIDC** (OpenID Connect), with no permanent prod key.
- No secret in the code or tfvars: the service generates and stores it, and the app reads it at startup.
```

```notes
3 = "The .tflock file uses a conditional write: only one can create it."
4 = "tflint, Checkov and Trivy catch insecure config before the plan."
```

```panel
kind = "flow"
title = "Team change"
caption = "No permanent prod credential on anyone's machine."
steps = [
  "PR",
  "fmt + validate",
  "plan",
  "review",
  "merge",
  "apply",
]
```

## Lock.java

```java
import java.util.*;
import java.util.concurrent.atomic.AtomicBoolean;

public class Lock {
    record State(int v, List<String> items) {}
    static State state;
    static List<String> cloud;
    static AtomicBoolean lock = new AtomicBoolean();

    static void reset() {
        state = new State(1, List.of("db", "api"));
        cloud = new ArrayList<>(state.items());
        lock.set(false);
    }

    // apply: creates in the cloud and saves a new state
    static void apply(State read, String added) {
        cloud.add(added);
        var items = new ArrayList<>(read.items());
        items.add(added);
        state = new State(read.v() + 1, items);
    }

    static void show(String t) {
        var orphans = new ArrayList<>(cloud);
        orphans.removeAll(state.items());
        System.out.println(t + state.items()
            + " orphans: " + orphans);
    }

    public static void main(String[] args) {
        reset(); // no lock: both read v1
        var ana = state;
        var bruno = state;
        apply(ana, "queue");
        apply(bruno, "bucket"); // overwrites
        show("no lock: ");

        reset(); // with lock: Ana gets it first
        lock.compareAndSet(false, true);
        ana = state;
        if (!lock.compareAndSet(false, true))
            System.out.println(
                "Bruno: Error acquiring the state lock");
        apply(ana, "queue");
        lock.set(false); // Ana released it
        lock.compareAndSet(false, true);
        apply(state, "bucket"); // rereads v2
        show("with lock: ");
    }
}
```

```output
no lock: [db, api, bucket] orphans: [queue]
Bruno: Error acquiring the state lock
with lock: [db, api, queue, bucket] orphans: []
```

```notes
26 = "Orphan: in the cloud, not in the state. The refresh only updates what the state knows; the import block links an address to a real ID."
36 = "Last write wins: a lost update, like two transactions without @Version in JPA (Java Persistence API)."
42 = "Terraform doesn't queue either: it fails, and the loser reruns with the new state."
```

```python name=lock.py
import threading

state = {}
cloud = []
lock = threading.Lock()


def reset() -> None:
    state.update(v=1, items=["db", "api"])
    cloud[:] = state["items"]


# apply: creates in the cloud and saves a new state
def apply(read: dict, added: str) -> None:
    cloud.append(added)
    state.update(v=read["v"] + 1,
                 items=read["items"] + [added])


def show(title: str) -> None:
    orphaned = [x for x in cloud
                if x not in state["items"]]
    print(f"{title}{state['items']} orphans: {orphaned}")


reset()  # no lock: both read v1
ana = dict(state)
bruno = dict(state)
apply(ana, "queue")
apply(bruno, "bucket")  # overwrites
show("no lock: ")

reset()  # with lock: Ana gets it first
lock.acquire()
ana = dict(state)
if not lock.acquire(blocking=False):
    print("Bruno: Error acquiring the state lock")
apply(ana, "queue")
lock.release()  # Ana released it
lock.acquire()
apply(dict(state), "bucket")  # rereads v2
show("with lock: ")
```

```output
no lock: ['db', 'api', 'bucket'] orphans: ['queue']
Bruno: Error acquiring the state lock
with lock: ['db', 'api', 'queue', 'bucket'] orphans: []
```

```notes
21 = "Orphan: in the cloud, not in the state. The refresh only updates what the state knows; the import block links an address to a real ID."
30 = "Last write wins: a lost update, like two SQLAlchemy sessions saving the same row without `version_id_col`."
36 = "Terraform doesn't queue either: it fails, and the loser reruns with the new state."
```

```go name=lock.go
package main

import (
	"fmt"
	"slices"
	"sync"
)

type State struct {
	v     int
	items []string
}

var (
	state State
	cloud []string
	lock  sync.Mutex
)

func reset() {
	state = State{1, []string{"db", "api"}}
	cloud = slices.Clone(state.items)
}

// apply: creates in the cloud and saves a new state
func apply(read State, added string) {
	cloud = append(cloud, added)
	items := append(slices.Clone(read.items), added)
	state = State{read.v + 1, items}
}

func show(title string) {
	var orphans []string
	for _, item := range cloud {
		if !slices.Contains(state.items, item) {
			orphans = append(orphans, item)
		}
	}
	fmt.Println(title, state.items, "orphans:", orphans)
}

func main() {
	reset() // no lock: both read v1
	ana := state
	bruno := state
	apply(ana, "queue")
	apply(bruno, "bucket") // overwrites
	show("no lock:")

	reset() // with lock: Ana gets it first
	lock.Lock()
	ana = state
	if !lock.TryLock() {
		fmt.Println("Bruno: Error acquiring the state lock")
	}
	apply(ana, "queue")
	lock.Unlock() // Ana released it
	lock.Lock()
	apply(state, "bucket") // rereads v2
	lock.Unlock()
	show("with lock:")
}
```

```output
no lock: [db api bucket] orphans: [queue]
Bruno: Error acquiring the state lock
with lock: [db api queue bucket] orphans: []
```

```notes
33 = "Orphan: in the cloud, not in the state. The refresh only updates what the state knows; the import block links an address to a real ID."
47 = "Last write wins: a lost update, like two SQL UPDATEs with no version column."
53 = "`TryLock` does not wait. By default Terraform does not either: it fails, and the loser reruns with the new state."
```

```typescript name=lock.ts
import { setImmediate } from "node:timers/promises";

let state = { v: 1, items: ["db", "api"] };
let cloud: string[] = [];
let holder = "";

function reset(): void {
  state = { v: 1, items: ["db", "api"] };
  cloud = [...state.items];
}

// apply: reads, creates in the cloud, saves a new state
async function apply(added: string): Promise<void> {
  const read = state;
  await setImmediate(); // the cloud takes a moment
  cloud.push(added);
  state = { v: read.v + 1, items: [...read.items, added] };
}

async function locked(who: string, added: string) {
  if (holder !== "") {
    console.log(`${who}: Error acquiring the state lock`);
    return;
  }
  holder = who;
  await apply(added);
  holder = "";
}

function show(title: string): void {
  const orphans = cloud.filter((x) => !state.items.includes(x));
  console.log(`${title} [${state.items.join(" ")}] ` +
    `orphans: [${orphans.join(" ")}]`);
}

reset(); // no lock: both read v1, the last write wins
await Promise.all([apply("queue"), apply("bucket")]);
show("no lock:");

reset(); // with lock: Ana gets it first
await Promise.all(
  [locked("Ana", "queue"), locked("Bruno", "bucket")]);
await locked("Bruno", "bucket"); // reruns, reads v2
show("with lock:");
```

```output
no lock: [db api bucket] orphans: [queue]
Bruno: Error acquiring the state lock
with lock: [db api queue bucket] orphans: []
```

```notes
16 = "An orphan exists in the cloud and not in the state. A refresh only revisits what the state knows; an import block ties an address to a real ID."
17 = "The last write wins: whoever read v1 overwrites what the other one saved."
21 = "Terraform keeps no waiting line by default: it fails, and the loser runs again with the new state."
```

```kotlin name=lock.kt
import java.util.concurrent.atomic.AtomicBoolean

data class State(val v: Int, val items: List<String>)

var state = State(1, listOf("db", "api"))
var cloud = mutableListOf<String>()
val lock = AtomicBoolean()

fun reset() {
    state = State(1, listOf("db", "api"))
    cloud = state.items.toMutableList()
    lock.set(false)
}

// deploy: creates in the cloud and saves a new state
fun deploy(read: State, added: String) {
    cloud += added
    state = State(read.v + 1, read.items + added)
}

fun show(t: String) {
    val orphans = cloud - state.items.toSet()
    println("$t${state.items} orphans: $orphans")
}

fun main() {
    reset() // no lock: both read v1
    var ana = state
    val bruno = state
    deploy(ana, "queue")
    deploy(bruno, "bucket") // overwrites
    show("no lock: ")

    reset() // with lock: Ana gets it first
    lock.compareAndSet(false, true)
    ana = state
    if (!lock.compareAndSet(false, true))
        println("Bruno: Error acquiring the state lock")
    deploy(ana, "queue")
    lock.set(false) // Ana released it
    lock.compareAndSet(false, true)
    deploy(state, "bucket") // rereads v2
    show("with lock: ")
}
```

```output
no lock: [db, api, bucket] orphans: [queue]
Bruno: Error acquiring the state lock
with lock: [db, api, queue, bucket] orphans: []
```

```notes
22 = "Orphan: in the cloud, not in the state. The refresh only updates what the state knows; the import block links an address to a real ID."
31 = "Last write wins: a lost update, like two transactions without @Version in JPA (Java Persistence API)."
37 = "Terraform doesn't queue by default either: it fails, and the loser reruns with the new state."
```

```ruby name=lock.rb
State = Data.define(:version, :items)

# apply: creates in the cloud and saves a new state
def apply(world, read, added)
  world[:cloud] << added
  world[:state] = State.new(read.version + 1, read.items + [added])
end

def show(world, title)
  items = world[:state].items
  orphans = world[:cloud] - items
  puts "#{title}[#{items.join(", ")}] orphans: [#{orphans.join(", ")}]"
end

def fresh
  { state: State.new(1, %w[db api]), cloud: %w[db api] }
end

world = fresh # no lock: both read v1
ana = world[:state]
bruno = world[:state]
apply(world, ana, "queue")
apply(world, bruno, "bucket") # overwrites
show(world, "no lock: ")

world = fresh # with lock: Ana gets it first
lock = Mutex.new
lock.lock
ana = world[:state]
puts "Bruno: Error acquiring the state lock" unless lock.try_lock
apply(world, ana, "queue")
lock.unlock # Ana released it
lock.synchronize do
  apply(world, world[:state], "bucket") # rereads v2
end
show(world, "with lock: ")
```

```output
no lock: [db, api, bucket] orphans: [queue]
Bruno: Error acquiring the state lock
with lock: [db, api, queue, bucket] orphans: []
```

```notes
11 = "Orphan: in the cloud, not in the state. The refresh only updates what the state knows; the import block links an address to a real ID."
23 = "Last write wins: a lost update, like two Active Record saves without `lock_version`."
30 = "Terraform doesn't queue by default either: it fails, and the loser reruns with the new state."
```

```csharp name=Lock.cs
State state;
List<string> cloud;
var holder = 0; // 0: the lock is free

Reset(); // no lock: both read v1
var ana = state;
var bruno = state;
Apply(ana, "queue");
Apply(bruno, "bucket"); // overwrites
Show("no lock: ");

Reset(); // with lock: Ana gets it first
TryLock();
ana = state;
if (!TryLock())
    Console.WriteLine("Bruno: Error acquiring the state lock");
Apply(ana, "queue");
Unlock(); // Ana released it
TryLock();
Apply(state, "bucket"); // rereads v2
Show("with lock: ");

void Reset()
{
    state = new(1, ["db", "api"]);
    cloud = [.. state.Items];
    Unlock();
}

bool TryLock() =>
    Interlocked.CompareExchange(ref holder, 1, 0) == 0;

void Unlock() => Volatile.Write(ref holder, 0);

// apply: creates in the cloud and saves a new state
void Apply(State read, string added)
{
    cloud.Add(added);
    state = new(read.Version + 1, [.. read.Items, added]);
}

void Show(string title)
{
    var orphans = cloud.Except(state.Items);
    Console.WriteLine(
        $"{title}[{string.Join(", ", state.Items)}] "
        + $"orphans: [{string.Join(", ", orphans)}]");
}

record State(int Version, string[] Items);
```

```output
no lock: [db, api, bucket] orphans: [queue]
Bruno: Error acquiring the state lock
with lock: [db, api, queue, bucket] orphans: []
```

```notes
9 = "Last write wins: a lost update, like two EF Core saves without a concurrency token."
16 = "Terraform doesn't queue by default either: it fails, and the loser reruns with the new state."
44 = "Orphan: in the cloud, not in the state. The refresh only updates what the state knows; the import block links an address to a real ID."
```

```cpp name=lock.cpp
#include <algorithm>
#include <atomic>
#include <print>
#include <string>
#include <string_view>
#include <vector>

struct State {
    int version;
    std::vector<std::string> items;
};

State state;
std::vector<std::string> cloud;
std::atomic<bool> locked;

void reset() {
    state = {1, {"db", "api"}};
    cloud = state.items;
    locked = false;
}

bool try_lock() {
    bool expected = false;
    return locked.compare_exchange_strong(expected, true);
}

// apply: creates in the cloud and writes a new state
void apply(const State& seen, const std::string& added) {
    cloud.push_back(added);
    State next{seen.version + 1, seen.items};
    next.items.push_back(added);
    state = next;
}

void show(std::string_view title) {
    std::vector<std::string> orphans;
    for (const auto& item : cloud) {
        if (!std::ranges::contains(state.items, item)) {
            orphans.push_back(item);
        }
    }
    std::println("{}[{:n:}] orphans: [{:n:}]", title, state.items, orphans);
}

int main() {
    reset(); // no lock: both read v1
    State ana = state;
    State bruno = state;
    apply(ana, "queue");
    apply(bruno, "bucket"); // writes over it
    show("no lock: ");

    reset(); // with lock: Ana gets it first
    try_lock();
    ana = state;
    if (!try_lock()) {
        std::println("Bruno: Error acquiring the state lock");
    }
    apply(ana, "queue");
    locked = false; // Ana released it
    try_lock();
    apply(state, "bucket"); // reads v2 again
    show("with lock: ");
}
```

```output
no lock: [db, api, bucket] orphans: [queue]
Bruno: Error acquiring the state lock
with lock: [db, api, queue, bucket] orphans: []
```

```notes
25 = "`compare_exchange_strong` takes the lock only if it is free, in one atomic step. It doesn't wait: it returns false."
30 = "Orphan: exists in the cloud and not in the state. Refresh only updates what the state knows; the import block links address to real ID."
51 = "The last write wins: a lost update, like two transactions without a version column."
57 = "By default Terraform doesn't queue either: it fails, and you run it again, now on the new state."
```

## incidente-orfao.log

{{quiz:c3-incident-1}}

# Going deeper: what the interviewer digs into

- A resource with state changes through a planned migration: a replica in the new zone, sync, switch in a window and remove the old one last.
- Ten services and three environments: versioned modules, one root and one state per environment and per layer.
- moved is the team path; state mv is a one-off fix, by hand.

## plan-zona.txt

{{quiz:c4-incident-1}}

## estrutura.md

```md
# Ten services, three environments
- **Module**: a package with variables and outputs, versioned like a library. E.g.: service, queue, alarms and **IAM** (Identity and Access Management) role.
- One **root** per environment and per layer (network, data, each service), each with its own state. The differences go in variables.
- Small state: fast plan and small blast radius.
- Folders instead of workspaces, when the environments differ a lot.
- **CDK** (Cloud Development Kit) and Pulumi: infra in a programming language, Java included. More power of abstraction; easier to write something hard to review.
```

```notes
3 = "Terraform for the cluster, network, databases and IAM. The services' manifests stay with Helm and GitOps, outside the state."
5 = "Workspaces split the same code, with separate states: they fit nearly identical environments. If prod differs a lot, folders with their own roots show the difference in the PR."
```

```ruby name=estrutura.md
# Ten services, three environments
- **Module**: a package with variables and outputs, versioned like a library. E.g.: service, queue, alarms and **IAM** (Identity and Access Management) role.
- One **root** per environment and per layer (network, data, each service), each with its own state. The differences go in variables.
- Small state: fast plan and small blast radius.
- Folders instead of workspaces, when the environments differ a lot.
- **CDK** (Cloud Development Kit) and Pulumi: infra in a programming language, with no official Ruby support. A script can write `.tf.json` files instead: more power of abstraction; easier to write something hard to review.
```

```notes
3 = "Terraform for the cluster, network, databases and IAM. The services' manifests stay with Helm and GitOps, outside the state."
5 = "Workspaces split the same code, with separate states: they fit nearly identical environments. If prod differs a lot, folders with their own roots show the difference in the PR."
```

```panel
kind = "table"
title = "moved × state mv"
header = ["", "moved", "state mv"]
rows = [
  ["where it lives", "in the code, reviewed in the PR", "a command, by hand"],
  ["when it acts", "on the next plan, in each environment", "right away, only in the state it ran on"],
  ["good for", "team flow and pipeline", "one-off fix"],
]
```
