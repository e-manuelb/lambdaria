+++
title = "Durable execution"
npc = "Ms. Perpétua Retomada"
hello = [
  "This registry never loses a case: everything that happened is in the book.",
  "Power went out halfway? I open the book, reread it and go on from the next line.",
]
after = "A process's memory dies with the process. What is in the book does not."

[techniques.record-then-replay]
name = "Record, then replay"
desc = "Each finished step goes into a history; after a crash the code runs again and gets the stored result instead of repeating the step."

[techniques.keep-workflow-deterministic]
name = "Keep the workflow deterministic"
desc = "Workflow code decides from its input and the history only; clock, dice, network and configuration come through a recorded step."

[techniques.make-activities-repeatable]
name = "Make the activity repeatable"
desc = "An activity may run again; send the other service a key that identifies the business operation."

[techniques.compensate-the-doubtful]
name = "Compensate the doubtful too"
desc = "A step that timed out may have happened; the compensation has to reach it and accept finding nothing."
+++

# A process that outlives the process

- A **workflow** is multi-step code that finishes even if the machine dies halfway.
- Each effect on the world is an **activity**; the engine records its result in a history.
- On resume, the engine runs the workflow from the start and hands back the recorded results.

## idea.md

```md
# The registry book
- A school enrolment: create the account, create the mailbox, send the welcome. Dying between the 2nd and 3rd step leaves half a student.
- **Durable execution** engines (Temporal, Restate, Azure Durable Functions) keep the progress outside your process.
- **Activity**: the step that talks to the world. **Workflow**: the code that decides the order.
- **Replay**: the engine runs the workflow again. For each activity already in the history, it returns the result without calling it.
- What is stored is the history, not the stack or the thread.
- The history has a size limit: a very long loop starts over in a fresh run, carrying its state.
```

```panel
kind = "flow"
title = "Resuming after a crash"
steps = [
  "the worker dies",
  "another worker takes the run",
  "the workflow runs from line one",
  "recorded steps return their result",
  "the first unrecorded step executes",
]
```

## Resume.java

```java
import java.util.*;
import java.util.function.Supplier;

public class Resume {
    static final List<String> history = new ArrayList<>();
    static int position;

    static String step(String name, Supplier<String> activity) {
        if (position < history.size())
            return history.get(position++);
        System.out.println("  runs " + name);
        String result = activity.get();
        history.add(result);
        position++;
        return result;
    }

    static void enroll(boolean crash) {
        position = 0;
        String account = step("create-account", () -> "a-7");
        String mailbox = step("create-mailbox", () -> account + "@school");
        if (crash) throw new IllegalStateException("power cut");
        step("welcome", () -> "sent to " + mailbox);
    }

    public static void main(String[] args) {
        for (boolean crash : new boolean[] {true, false}) {
            System.out.println("start, recorded=" + history.size());
            try {
                enroll(crash);
            } catch (IllegalStateException e) {
                System.out.println("  " + e.getMessage());
            }
        }
        System.out.println(history);
    }
}
```

```output
start, recorded=0
  runs create-account
  runs create-mailbox
  power cut
start, recorded=2
  runs welcome
[a-7, a-7@school, sent to a-7@school]
```

```notes
10 = "Already recorded: returns without calling the activity."
22 = "The crash comes after two recorded steps."
```

```go name=resume.go
package main

import (
	"errors"
	"fmt"
)

var (
	history  []string
	position int
)

func step(name string, activity func() string) string {
	if position < len(history) {
		position++
		return history[position-1]
	}
	fmt.Println("  runs", name)
	result := activity()
	history = append(history, result)
	position++
	return result
}

func enroll(crash bool) error {
	position = 0
	account := step("create-account", func() string { return "a-7" })
	mailbox := step("create-mailbox", func() string { return account + "@school" })
	if crash {
		return errors.New("power cut")
	}
	step("welcome", func() string { return "sent to " + mailbox })
	return nil
}

func main() {
	for _, crash := range []bool{true, false} {
		fmt.Printf("start, recorded=%d\n", len(history))
		if err := enroll(crash); err != nil {
			fmt.Println(" ", err)
		}
	}
	fmt.Println(history)
}
```

```output
start, recorded=0
  runs create-account
  runs create-mailbox
  power cut
start, recorded=2
  runs welcome
[a-7 a-7@school sent to a-7@school]
```

```notes
16 = "Already recorded: returns without calling the activity."
30 = "The crash comes after two recorded steps."
```

```python name=resume.py
from collections.abc import Callable

history: list[str] = []
position = 0


def step(name: str, activity: Callable[[], str]) -> str:
    global position
    if position < len(history):
        position += 1
        return history[position - 1]
    print("  runs", name)
    result = activity()
    history.append(result)
    position += 1
    return result


def enroll(crash: bool) -> None:
    global position
    position = 0
    account = step("create-account", lambda: "a-7")
    mailbox = step("create-mailbox", lambda: f"{account}@school")
    if crash:
        raise RuntimeError("power cut")
    step("welcome", lambda: f"sent to {mailbox}")


for crash in (True, False):
    print(f"start, recorded={len(history)}")
    try:
        enroll(crash)
    except RuntimeError as error:
        print(" ", error)
print(history)
```

```output
start, recorded=0
  runs create-account
  runs create-mailbox
  power cut
start, recorded=2
  runs welcome
['a-7', 'a-7@school', 'sent to a-7@school']
```

```notes
9 = "Already recorded: returns without calling the activity."
24 = "The crash comes after two recorded steps."
```

```typescript name=resume.ts
const history: string[] = [];
let position = 0;

function step(name: string, activity: () => string): string {
  if (position < history.length) {
    return history[position++];
  }
  console.log(`  runs ${name}`);
  const result = activity();
  history.push(result);
  position++;
  return result;
}

function enroll(crash: boolean): void {
  position = 0;
  const account = step("create-account", () => "a-7");
  const mailbox = step("create-mailbox", () => `${account}@school`);
  if (crash) throw new Error("power cut");
  step("welcome", () => `sent to ${mailbox}`);
}

for (const crash of [true, false]) {
  console.log(`start, recorded=${history.length}`);
  try {
    enroll(crash);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    console.log(`  ${error.message}`);
  }
}
console.log(history);
```

```output
start, recorded=0
  runs create-account
  runs create-mailbox
  power cut
start, recorded=2
  runs welcome
[ 'a-7', 'a-7@school', 'sent to a-7@school' ]
```

```notes
6 = "Already recorded: returns without calling the activity."
19 = "The crash comes after two recorded steps."
```

```kotlin name=resume.kt
val history = mutableListOf<String>()
var position = 0

fun step(name: String, activity: () -> String): String {
    if (position < history.size) return history[position++]
    println("  runs $name")
    return activity().also {
        history += it
        position++
    }
}

fun enroll(crash: Boolean) {
    position = 0
    val account = step("create-account") { "a-7" }
    val mailbox = step("create-mailbox") { "$account@school" }
    check(!crash) { "power cut" }
    step("welcome") { "sent to $mailbox" }
}

fun main() {
    for (crash in listOf(true, false)) {
        println("start, recorded=${history.size}")
        try {
            enroll(crash)
        } catch (e: IllegalStateException) {
            println("  ${e.message}")
        }
    }
    println(history)
}
```

```output
start, recorded=0
  runs create-account
  runs create-mailbox
  power cut
start, recorded=2
  runs welcome
[a-7, a-7@school, sent to a-7@school]
```

```notes
5 = "Already recorded: returns without calling the activity."
17 = "The crash comes after two recorded steps."
```

## incidente-onboarding.log

{{quiz:c1-incident-1}}

# Code that must repeat itself exactly

- Replay only works if the code asks for the same activities, in the same order.
- Anything that can differ between two runs enters through a recorded step.
- Changing code with runs still open needs a version.

## idea.md

```md
# The same path, every time
- The engine compares what the code asks now with what the history recorded. If they differ, the run stops advancing with a **non-determinism** error.
- Sources of drift: clock, dice, random ids, environment variable, configuration, database, network, order between threads.
- Rule: the workflow decides; whoever looks outside is an activity, or the engine's own function for it (time, dice, id).
- Changing code: adding, removing or reordering calls breaks replay for runs already started. Some engines offer **version** markers in the code; others keep the old code serving the old runs.
```

## Drift.java

```java
import java.util.*;

public class Drift {
    static String replay(List<String> history, List<String> asked) {
        for (int i = 0; i < history.size(); i++) {
            if (!asked.get(i).equals(history.get(i)))
                return "diverged at step " + (i + 1) + ": recorded "
                    + history.get(i) + ", asked " + asked.get(i);
        }
        return "ok";
    }

    static List<String> order(int hour) {
        String notice = hour < 12 ? "morning-note" : "evening-note";
        return List.of("reserve", notice, "charge");
    }

    public static void main(String[] args) {
        var history = List.of("reserve", "morning-note");
        System.out.println(replay(history, order(11)));
        System.out.println(replay(history, order(15)));
    }
}
```

```output
ok
diverged at step 2: recorded morning-note, asked evening-note
```

```notes
14 = "The clock picks the activity: replayed in the afternoon, the path changes."
```

```go name=drift.go
package main

import "fmt"

func replay(history, asked []string) string {
	for i := range history {
		if asked[i] != history[i] {
			return fmt.Sprintf("diverged at step %d: recorded %s, asked %s",
				i+1, history[i], asked[i])
		}
	}
	return "ok"
}

func order(hour int) []string {
	notice := "evening-note"
	if hour < 12 {
		notice = "morning-note"
	}
	return []string{"reserve", notice, "charge"}
}

func main() {
	history := []string{"reserve", "morning-note"}
	fmt.Println(replay(history, order(11)))
	fmt.Println(replay(history, order(15)))
}
```

```output
ok
diverged at step 2: recorded morning-note, asked evening-note
```

```notes
17 = "The clock picks the activity: replayed in the afternoon, the path changes."
```

```python name=drift.py
def replay(history: list[str], asked: list[str]) -> str:
    for number, recorded in enumerate(history, start=1):
        wanted = asked[number - 1]
        if wanted != recorded:
            return (
                f"diverged at step {number}: "
                f"recorded {recorded}, asked {wanted}"
            )
    return "ok"


def order(hour: int) -> list[str]:
    notice = "morning-note" if hour < 12 else "evening-note"
    return ["reserve", notice, "charge"]


history = ["reserve", "morning-note"]
print(replay(history, order(11)))
print(replay(history, order(15)))
```

```output
ok
diverged at step 2: recorded morning-note, asked evening-note
```

```notes
13 = "The clock picks the activity: replayed in the afternoon, the path changes."
```

```typescript name=drift.ts
function replay(history: string[], asked: string[]): string {
  for (const [index, recorded] of history.entries()) {
    if (asked[index] !== recorded) {
      return `diverged at step ${index + 1}: `
        + `recorded ${recorded}, asked ${asked[index]}`;
    }
  }
  return "ok";
}

function order(hour: number): string[] {
  const notice = hour < 12 ? "morning-note" : "evening-note";
  return ["reserve", notice, "charge"];
}

const history = ["reserve", "morning-note"];
console.log(replay(history, order(11)));
console.log(replay(history, order(15)));
```

```output
ok
diverged at step 2: recorded morning-note, asked evening-note
```

```notes
12 = "The clock picks the activity: replayed in the afternoon, the path changes."
```

```kotlin name=drift.kt
fun replay(history: List<String>, asked: List<String>): String {
    val i = history.indices.firstOrNull { asked[it] != history[it] }
        ?: return "ok"
    return "diverged at step ${i + 1}: " +
        "recorded ${history[i]}, asked ${asked[i]}"
}

fun order(hour: Int): List<String> {
    val notice = if (hour < 12) "morning-note" else "evening-note"
    return listOf("reserve", notice, "charge")
}

fun main() {
    val history = listOf("reserve", "morning-note")
    println(replay(history, order(11)))
    println(replay(history, order(15)))
}
```

```output
ok
diverged at step 2: recorded morning-note, asked evening-note
```

```notes
9 = "The clock picks the activity: replayed in the afternoon, the path changes."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-deploy.log

{{quiz:c2-incident-1}}

# Activities run at least once

- The crash can come after the effect and before the record; then the activity runs again.
- Each activity has a timeout and a retry policy; a long one sends a **heartbeat**.
- Long waits become engine timers, not a `sleep` on your thread.

## idea.md

```md
# The effect happened, the record did not
- Between "the other service did it" and "the history noted it" there is a gap. Dying there repeats the activity: the **at least once** of guaranteed delivery.
- Pass the service a key that identifies the **business operation**, as in the idempotency master.
- Retry with backoff and errors that must not repeat: the policy sits on the activity (see Resilience).
- A long activity sends **heartbeats**: a sign of life, with its own timeout between one beat and the next.
- **Durable timer**: "wait 30 days" is a record in the engine; no thread sits waiting.
```

## FailureGap.java

```java
public class FailureGap {
    static int deliveries;

    static boolean attempt(int number) {
        deliveries++;                    // the effect on the world
        boolean recorded = number > 1;   // the 1st dies before saving
        System.out.println("attempt " + number
            + ": deliveries=" + deliveries + " recorded=" + recorded);
        return recorded;
    }

    public static void main(String[] args) {
        int number = 1;
        while (!attempt(number)) number++;
    }
}
```

```output
attempt 1: deliveries=1 recorded=false
attempt 2: deliveries=2 recorded=true
```

```notes
5 = "The effect leaves your process before the engine knows."
```

```go name=failure_gap.go
package main

import "fmt"

var deliveries int

func attempt(number int) bool {
	deliveries++           // the effect on the world
	recorded := number > 1 // the 1st dies before saving
	fmt.Printf("attempt %d: deliveries=%d recorded=%t\n",
		number, deliveries, recorded)
	return recorded
}

func main() {
	number := 1
	for !attempt(number) {
		number++
	}
}
```

```output
attempt 1: deliveries=1 recorded=false
attempt 2: deliveries=2 recorded=true
```

```notes
8 = "The effect leaves your process before the engine knows."
```

```python name=failure_gap.py
from itertools import count

deliveries = 0


def attempt(number: int) -> bool:
    global deliveries
    deliveries += 1          # the effect on the world
    recorded = number > 1    # the 1st dies before saving
    print(f"attempt {number}: deliveries={deliveries} recorded={recorded}")
    return recorded


for number in count(1):
    if attempt(number):
        break
```

```output
attempt 1: deliveries=1 recorded=False
attempt 2: deliveries=2 recorded=True
```

```notes
8 = "The effect leaves your process before the engine knows."
```

```typescript name=failure-gap.ts
let deliveries = 0;

function attempt(count: number): boolean {
  deliveries++; // the effect on the world
  const recorded = count > 1; // the 1st dies before saving
  console.log(`attempt ${count}: deliveries=${deliveries} recorded=${recorded}`);
  return recorded;
}

let count = 1;
while (!attempt(count)) count++;
```

```output
attempt 1: deliveries=1 recorded=false
attempt 2: deliveries=2 recorded=true
```

```notes
4 = "The effect leaves your process before the engine knows."
```

```kotlin name=failure_gap.kt
var deliveries = 0

fun attempt(number: Int): Boolean {
    deliveries++                     // the effect on the world
    val recorded = number > 1        // the 1st dies before saving
    println("attempt $number: deliveries=$deliveries recorded=$recorded")
    return recorded
}

fun main() {
    generateSequence(1) { it + 1 }.first(::attempt)
}
```

```output
attempt 1: deliveries=1 recorded=false
attempt 2: deliveries=2 recorded=true
```

```notes
4 = "The effect leaves your process before the engine knows."
```

## incidente-video.log

{{quiz:c3-incident-1}}

# Workflow and saga

- A durable workflow is a good home for an orchestrated saga: state and deadlines are already kept.
- Compensation is still your code, and there is no isolation.
- The engine has a cost, and not every flow repays it.

## idea.md

```md
# What the engine does and what stays with you
- In a hand-written saga you keep the current step in a table, reread it, schedule deadlines. The engine does that part.
- It does **not** invent the compensation, unsend an e-mail or hide the intermediate state from others (see distributed transactions).
- Compensation is a list in the workflow itself, undone from the last step back to the first.
- An activity that gave up by timeout may have done its work. No answer is not "no".
- Cost: one more system to run, latency per recorded step and the determinism rules.
```

```panel
kind = "table"
title = "Hand-written saga or workflow"
caption = "Who does what."
header = ["Task", "By hand", "Durable workflow"]
rows = [
  ["remember the current step", "your table", "the engine"],
  ["deadlines and retries", "your scheduler", "the engine"],
  ["undo", "you", "you"],
]
```

## incidente-pedido.log

{{quiz:c4-incident-1}}
