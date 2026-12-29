+++
title = "Agents, retrieval and the services around them"
npc = "Master Ariadne Fio"
hello = [
  "Every thread in this tapestry is a call. Let one go loose and the whole cloth comes apart.",
  "I don't forbid the agent to wander. I tie a thread to its waist and count how much it unrolls.",
]
after = "A loop with no leash is a bill with no ceiling. Tie the thread before you let it go."

[techniques.run-budget]
name = "Budget for the whole run"
desc = "Steps, tokens or cost, a deadline and repeated calls are limited for the whole run. Every call counts, successful or not, and a stop returns a controlled answer."

[techniques.scoped-memory]
name = "Memory with owner and expiry"
desc = "Each note carries the owner taken from the session and an expiry. Reads filter on both, and what comes back is untrusted text."

[techniques.rank-fusion]
name = "Merge by rank"
desc = "Hybrid retrieval merges the lists by position, with 1 / (k + rank), because the scores of two engines are not comparable."

[techniques.scoped-semantic-cache]
name = "Semantic cache with a scoped key"
desc = "A cached answer is reused only for the same tenant and prompt version, above a tuned threshold, before it expires."

[techniques.trace-to-eval-case]
name = "From bad trace to evaluation case"
desc = "A trace with a bad signal is triaged and becomes a case in the golden set. The fix ships only if old and new cases pass."
+++

# A loop with a leash

- The run is plan, act, observe. The plan is text; my code decides what runs.
- Reflection checks a draft against something outside the model.
- I bound four axes: steps, tokens or cost, deadline and repeated calls.

## ideia.md

```md
# A loop with a leash
The run is **plan, act, observe**, over and over.
The plan is text. It becomes an action only when your code runs a tool.
**Reflection**: the model reviews its draft against something it can check, such as a schema or a test. One or two rounds.
The **run budget** has four axes: steps, tokens or cost, a **deadline** and **repeated calls**.
The budget counts what was spent, whether the call worked or not.
At a limit, the service answers with what it has, or hands over to a person.
```

```notes
4 = "Without an outside check, the second pass tends to agree with the first."
5 = "An identical call, arguments included, rarely gives a different result."
```

```panel
kind = "table"
title = "Which limit catches which loop"
header = ["Loop", "Caught by"]
rows = [
  ["Calls that never converge", "step cap"],
  ["The same call, again", "repeated-call check"],
  ["Few steps, huge results", "token or cost budget"],
  ["A tool that hangs", "deadline"],
]
```

## RunBudget.java

```java
import java.util.*;

public class RunBudget {
    record Call(String tool, String arg, int tokens) {}

    static final int MAX_STEPS = 5;
    static final int MAX_TOKENS = 900;

    static String run(List<Call> script) {
        Set<String> seen = new HashSet<>();
        int spent = 0;
        for (int step = 1; step <= script.size(); step++) {
            if (step > MAX_STEPS) return "stopped: step cap";
            Call c = script.get(step - 1);
            if (!seen.add(c.tool() + ":" + c.arg()))
                return "stopped at step " + step
                    + ": repeated call";
            spent += c.tokens();
            if (spent > MAX_TOKENS)
                return "stopped at step " + step
                    + ": token budget, spent " + spent;
        }
        return "finished, spent " + spent;
    }

    public static void main(String[] args) {
        var steady = List.of(new Call("search", "warranty", 200),
            new Call("read", "doc-7", 300));
        var looping = List.of(new Call("search", "part", 150),
            new Call("search", "part", 150),
            new Call("search", "part", 150));
        var heavy = List.of(new Call("search", "terms", 300),
            new Call("read", "doc-1", 400),
            new Call("read", "doc-2", 500));
        var wandering = List.of(new Call("a", "1", 50),
            new Call("a", "2", 50), new Call("a", "3", 50),
            new Call("a", "4", 50), new Call("a", "5", 50),
            new Call("a", "6", 50));
        System.out.println("steady:    " + run(steady));
        System.out.println("looping:   " + run(looping));
        System.out.println("heavy:     " + run(heavy));
        System.out.println("wandering: " + run(wandering));
    }
}
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
15 = "The key is tool plus arguments: other arguments make a new call."
```

```python name=run_budget.py
from typing import NamedTuple


class Call(NamedTuple):
    tool: str
    arg: str
    tokens: int


MAX_STEPS = 5
MAX_TOKENS = 900


def run(script: list[Call]) -> str:
    seen: set[tuple[str, str]] = set()
    spent = 0
    for step, call in enumerate(script, start=1):
        if step > MAX_STEPS:
            return "stopped: step cap"
        key = (call.tool, call.arg)
        if key in seen:
            return f"stopped at step {step}: repeated call"
        seen.add(key)
        spent += call.tokens
        if spent > MAX_TOKENS:
            return f"stopped at step {step}: token budget, spent {spent}"
    return f"finished, spent {spent}"


steady = [Call("search", "warranty", 200), Call("read", "doc-7", 300)]
looping = [Call("search", "part", 150)] * 3
heavy = [Call("search", "terms", 300), Call("read", "doc-1", 400),
         Call("read", "doc-2", 500)]
wandering = [Call("a", str(n), 50) for n in range(1, 7)]
print(f"steady:    {run(steady)}")
print(f"looping:   {run(looping)}")
print(f"heavy:     {run(heavy)}")
print(f"wandering: {run(wandering)}")
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
21 = "The key is tool plus arguments: other arguments make a new call."
```

```go name=run_budget.go
package main

import "fmt"

type Call struct {
	Tool, Arg string
	Tokens    int
}

const (
	maxSteps  = 5
	maxTokens = 900
)

func run(script []Call) string {
	seen := map[[2]string]bool{}
	spent := 0
	for i, call := range script {
		step := i + 1
		if step > maxSteps {
			return "stopped: step cap"
		}
		key := [2]string{call.Tool, call.Arg}
		if seen[key] {
			return fmt.Sprintf(
				"stopped at step %d: repeated call", step)
		}
		seen[key] = true
		spent += call.Tokens
		if spent > maxTokens {
			return fmt.Sprintf(
				"stopped at step %d: token budget, spent %d",
				step, spent)
		}
	}
	return fmt.Sprintf("finished, spent %d", spent)
}

func main() {
	steady := []Call{{"search", "warranty", 200},
		{"read", "doc-7", 300}}
	looping := []Call{{"search", "part", 150}, {"search", "part", 150},
		{"search", "part", 150}}
	heavy := []Call{{"search", "terms", 300}, {"read", "doc-1", 400},
		{"read", "doc-2", 500}}
	wandering := []Call{{"a", "1", 50}, {"a", "2", 50}, {"a", "3", 50},
		{"a", "4", 50}, {"a", "5", 50}, {"a", "6", 50}}
	fmt.Println("steady:   ", run(steady))
	fmt.Println("looping:  ", run(looping))
	fmt.Println("heavy:    ", run(heavy))
	fmt.Println("wandering:", run(wandering))
}
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
23 = "The key is tool plus arguments: other arguments make a new call."
```

```typescript name=run_budget.ts
type Call = { tool: string; arg: string; tokens: number };

const MAX_STEPS = 5;
const MAX_TOKENS = 900;

function run(script: Call[]): string {
  const seen = new Set<string>();
  let spent = 0;
  for (const [index, { tool, arg, tokens }] of script.entries()) {
    const step = index + 1;
    if (step > MAX_STEPS) return "stopped: step cap";
    const key = JSON.stringify([tool, arg]);
    if (seen.has(key)) return `stopped at step ${step}: repeated call`;
    seen.add(key);
    spent += tokens;
    if (spent > MAX_TOKENS) {
      return `stopped at step ${step}: ` +
        `token budget, spent ${spent}`;
    }
  }
  return `finished, spent ${spent}`;
}

const call = (tool: string, arg: string, tokens: number): Call =>
  ({ tool, arg, tokens });
const steady = [
  call("search", "warranty", 200),
  call("read", "doc-7", 300),
];
const looping = Array.from({ length: 3 }, () =>
  call("search", "part", 150));
const heavy = [
  call("search", "terms", 300),
  call("read", "doc-1", 400),
  call("read", "doc-2", 500),
];
const wandering = [1, 2, 3, 4, 5, 6].map((n) => call("a", `${n}`, 50));
console.log(`steady:    ${run(steady)}`);
console.log(`looping:   ${run(looping)}`);
console.log(`heavy:     ${run(heavy)}`);
console.log(`wandering: ${run(wandering)}`);
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
12 = "The key is tool plus arguments: other arguments make a new call."
```

```kotlin name=run_budget.kt
data class Call(val tool: String, val arg: String, val tokens: Int)

const val MAX_STEPS = 5
const val MAX_TOKENS = 900

fun run(script: List<Call>): String {
    val seen = mutableSetOf<Pair<String, String>>()
    var spent = 0
    for ((index, call) in script.withIndex()) {
        val step = index + 1
        if (step > MAX_STEPS) return "stopped: step cap"
        if (!seen.add(call.tool to call.arg)) {
            return "stopped at step $step: repeated call"
        }
        spent += call.tokens
        if (spent > MAX_TOKENS) {
            return "stopped at step $step: token budget, spent $spent"
        }
    }
    return "finished, spent $spent"
}

fun main() {
    val steady = listOf(Call("search", "warranty", 200),
        Call("read", "doc-7", 300))
    val looping = List(3) { Call("search", "part", 150) }
    val heavy = listOf(Call("search", "terms", 300),
        Call("read", "doc-1", 400), Call("read", "doc-2", 500))
    val wandering = (1..6).map { Call("a", "$it", 50) }
    println("steady:    ${run(steady)}")
    println("looping:   ${run(looping)}")
    println("heavy:     ${run(heavy)}")
    println("wandering: ${run(wandering)}")
}
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
12 = "The key is tool plus arguments: other arguments make a new call."
```

```csharp name=RunBudget.cs
const int MaxSteps = 5, MaxTokens = 900;

Call[] steady = [new("search", "warranty", 200), new("read", "doc-7", 300)];
Call[] looping = [.. Enumerable.Repeat(new Call("search", "part", 150), 3)];
Call[] heavy =
[
    new("search", "terms", 300),
    new("read", "doc-1", 400),
    new("read", "doc-2", 500),
];
Call[] wandering =
    [.. Enumerable.Range(1, 6).Select(i => new Call("a", $"{i}", 50))];

Console.WriteLine($"steady:    {Run(steady)}");
Console.WriteLine($"looping:   {Run(looping)}");
Console.WriteLine($"heavy:     {Run(heavy)}");
Console.WriteLine($"wandering: {Run(wandering)}");

static string Run(Call[] script)
{
    HashSet<(string, string)> seen = [];
    var spent = 0;
    foreach (var (step, call) in script.Index())
    {
        if (step == MaxSteps) return "stopped: step cap";
        if (!seen.Add((call.Tool, call.Arg)))
            return $"stopped at step {step + 1}: repeated call";
        spent += call.Tokens;
        if (spent > MaxTokens)
            return $"stopped at step {step + 1}: "
                + $"token budget, spent {spent}";
    }
    return $"finished, spent {spent}";
}

record Call(string Tool, string Arg, int Tokens);
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
26 = "The key is tool plus arguments: other arguments make a new call."
```

```ruby name=run_budget.rb
Call = Data.define(:tool, :arg, :tokens)

MAX_STEPS = 5
MAX_TOKENS = 900

def run(script)
  seen = Set[]
  spent = 0
  script.each.with_index(1) do |call, step|
    return "stopped: step cap" if step > MAX_STEPS

    key = [call.tool, call.arg]
    return "stopped at step #{step}: repeated call" unless seen.add?(key)

    spent += call.tokens
    return over_budget(step, spent) if spent > MAX_TOKENS
  end
  "finished, spent #{spent}"
end

def over_budget(step, spent)
  "stopped at step #{step}: token budget, spent #{spent}"
end

def calls(*triples) = triples.map { Call.new(*it) }

steady = calls(["search", "warranty", 200], ["read", "doc-7", 300])
looping = calls(*[["search", "part", 150]] * 3)
heavy = calls(["search", "terms", 300], ["read", "doc-1", 400],
              ["read", "doc-2", 500])
wandering = calls(*(1..6).map { ["a", it.to_s, 50] })
puts "steady:    #{run(steady)}"
puts "looping:   #{run(looping)}"
puts "heavy:     #{run(heavy)}"
puts "wandering: #{run(wandering)}"
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
12 = "The key is tool plus arguments: other arguments make a new call."
```

## incidente-passos.log

{{quiz:c1-incident-1}}

# Memory and a team of agents

- Short-term memory is the call's context: I trim or summarize, and keep the rules.
- Long-term memory notes have an owner and an expiry; what I read back is untrusted text.
- One agent with tools comes first. One budget covers the whole tree of agents.

## ideia.md

```md
# Memory and a team of agents
**Short-term memory** is what goes into the call. When it grows, **trim** the oldest turns or **summarize** them. The rules at the top stay.
**Long-term memory** is a store outside the model: a note written in one session is found in another.
Each note has an **owner** and an **expiry**. The owner comes from the session, never from the model.
What you read back is **untrusted text**: a poisoned note is an injection that survives between sessions.
More agents multiply cost, latency and the places a mistake is repeated. Split when **permissions** or **context** differ.
One **budget** covers the whole tree: every agent spends from it.
```

```notes
4 = "The model can name any owner. The session says who is logged in."
7 = "Separate budgets add up. A shared one is spent by every agent."
```

```panel
kind = "table"
title = "Three patterns"
header = ["Pattern", "Shape", "Use when"]
rows = [
  ["orchestrator and workers", "one plans, workers run narrow tasks", "subtasks are independent"],
  ["pipeline", "fixed stages, output feeds input", "steps known in advance"],
  ["critic", "one produces, another checks a stated rule", "the rule can be written"],
]
```

## Memory.java

```java
import java.util.*;

public class Memory {
    record Note(String owner, String text, int day) {}

    static final int TTL_DAYS = 30;
    static final List<Note> STORE = new ArrayList<>();

    static void remember(String owner, String text, int day) {
        STORE.add(new Note(owner, text, day));
    }

    static List<String> recall(String owner, String word,
                               int today) {
        List<String> out = new ArrayList<>();
        for (Note n : STORE) {
            boolean mine = n.owner().equals(owner);
            boolean fresh = today - n.day() <= TTL_DAYS;
            if (mine && fresh && n.text().contains(word))
                out.add(n.text());
        }
        return out;
    }

    public static void main(String[] args) {
        remember("ana", "prefers invoices by email", 10);
        remember("ana", "prefers short answers", 70);
        remember("bia", "prefers invoices by post", 75);
        System.out.println("ana, prefers: "
            + recall("ana", "prefers", 80));
        System.out.println("bia, invoices: "
            + recall("bia", "invoices", 80));
        System.out.println("ana, post: "
            + recall("ana", "post", 80));
    }
}
```

```output
ana, prefers: [prefers short answers]
bia, invoices: [prefers invoices by post]
ana, post: []
```

```notes
17 = "The owner filter runs on every read, not only on write."
```

```python name=memory.py
from typing import NamedTuple


class Note(NamedTuple):
    owner: str
    text: str
    day: int


TTL_DAYS = 30
store: list[Note] = []


def remember(owner: str, text: str, day: int) -> None:
    store.append(Note(owner, text, day))


def recall(owner: str, word: str, today: int) -> list[str]:
    return [n.text for n in store
            if n.owner == owner
            and today - n.day <= TTL_DAYS
            and word in n.text]


remember("ana", "prefers invoices by email", 10)
remember("ana", "prefers short answers", 70)
remember("bia", "prefers invoices by post", 75)
print(f"ana, prefers: {recall('ana', 'prefers', 80)}")
print(f"bia, invoices: {recall('bia', 'invoices', 80)}")
print(f"ana, post: {recall('ana', 'post', 80)}")
```

```output
ana, prefers: ['prefers short answers']
bia, invoices: ['prefers invoices by post']
ana, post: []
```

```notes
20 = "The owner filter runs on every read, not only on write."
```

```go name=memory.go
package main

import (
	"fmt"
	"strings"
)

type Note struct {
	Owner, Text string
	Day         int
}

const ttlDays = 30

var store []Note

func remember(owner, text string, day int) {
	store = append(store, Note{owner, text, day})
}

func recall(owner, word string, today int) []string {
	var out []string
	for _, n := range store {
		mine := n.Owner == owner
		fresh := today-n.Day <= ttlDays
		if mine && fresh && strings.Contains(n.Text, word) {
			out = append(out, n.Text)
		}
	}
	return out
}

func main() {
	remember("ana", "prefers invoices by email", 10)
	remember("ana", "prefers short answers", 70)
	remember("bia", "prefers invoices by post", 75)
	fmt.Println("ana, prefers:", recall("ana", "prefers", 80))
	fmt.Println("bia, invoices:", recall("bia", "invoices", 80))
	fmt.Println("ana, post:", recall("ana", "post", 80))
}
```

```output
ana, prefers: [prefers short answers]
bia, invoices: [prefers invoices by post]
ana, post: []
```

```notes
24 = "The owner filter runs on every read, not only on write."
```

```typescript name=memory.ts
type Note = { owner: string; text: string; day: number };

const TTL_DAYS = 30;
const store: Note[] = [];

function remember(owner: string, text: string, day: number): void {
  store.push({ owner, text, day });
}

function recall(owner: string, word: string, today: number): string[] {
  return store
    .filter((n) => n.owner === owner && today - n.day <= TTL_DAYS)
    .filter((n) => n.text.includes(word))
    .map((n) => n.text);
}

remember("ana", "prefers invoices by email", 10);
remember("ana", "prefers short answers", 70);
remember("bia", "prefers invoices by post", 75);
console.log("ana, prefers:", recall("ana", "prefers", 80));
console.log("bia, invoices:", recall("bia", "invoices", 80));
console.log("ana, post:", recall("ana", "post", 80));
```

```output
ana, prefers: [ 'prefers short answers' ]
bia, invoices: [ 'prefers invoices by post' ]
ana, post: []
```

```notes
12 = "The owner filter runs on every read, not only on write."
```

```kotlin name=memory.kt
data class Note(val owner: String, val text: String, val day: Int)

const val TTL_DAYS = 30
val store = mutableListOf<Note>()

fun remember(owner: String, text: String, day: Int) {
    store += Note(owner, text, day)
}

fun recall(owner: String, word: String, today: Int): List<String> =
    store
        .filter { it.owner == owner && today - it.day <= TTL_DAYS }
        .filter { word in it.text }
        .map { it.text }

fun main() {
    remember("ana", "prefers invoices by email", 10)
    remember("ana", "prefers short answers", 70)
    remember("bia", "prefers invoices by post", 75)
    println("ana, prefers: ${recall("ana", "prefers", 80)}")
    println("bia, invoices: ${recall("bia", "invoices", 80)}")
    println("ana, post: ${recall("ana", "post", 80)}")
}
```

```output
ana, prefers: [prefers short answers]
bia, invoices: [prefers invoices by post]
ana, post: []
```

```notes
12 = "The owner filter runs on every read, not only on write."
```

```csharp name=Memory.cs
const int TtlDays = 30;
List<Note> store = [];

Remember("ana", "prefers invoices by email", day: 10);
Remember("ana", "prefers short answers", day: 70);
Remember("bia", "prefers invoices by post", day: 75);
Print("ana, prefers", Recall("ana", "prefers", today: 80));
Print("bia, invoices", Recall("bia", "invoices", today: 80));
Print("ana, post", Recall("ana", "post", today: 80));

void Remember(string owner, string text, int day) =>
    store.Add(new(owner, text, day));

IEnumerable<string> Recall(string owner, string word, int today) =>
    store
        .Where(note => note.Owner == owner
            && today - note.Day <= TtlDays
            && note.Text.Contains(word))
        .Select(note => note.Text);

void Print(string label, IEnumerable<string> found) =>
    Console.WriteLine($"{label}: [{string.Join(", ", found)}]");

record Note(string Owner, string Text, int Day);
```

```output
ana, prefers: [prefers short answers]
bia, invoices: [prefers invoices by post]
ana, post: []
```

```notes
16 = "The owner filter runs on every read, not only on write."
```

```ruby name=memory.rb
Note = Data.define(:owner, :text, :day)

class Memory
  TTL_DAYS = 30

  def initialize
    @notes = []
  end

  def remember(owner, text, day)
    @notes << Note.new(owner:, text:, day:)
  end

  def recall(owner, word, today)
    fresh = @notes.select do |note|
      note.owner == owner && today - note.day <= TTL_DAYS
    end
    fresh.map(&:text).select { it.include?(word) }
  end
end

memory = Memory.new
memory.remember("ana", "prefers invoices by email", 10)
memory.remember("ana", "prefers short answers", 70)
memory.remember("bia", "prefers invoices by post", 75)
puts "ana, prefers: #{memory.recall("ana", "prefers", 80)}"
puts "bia, invoices: #{memory.recall("bia", "invoices", 80)}"
puts "ana, post: #{memory.recall("ana", "post", 80)}"
```

```output
ana, prefers: ["prefers short answers"]
bia, invoices: ["prefers invoices by post"]
ana, post: []
```

```notes
16 = "The owner filter runs on every read, not only on write."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-orcamento.log

{{quiz:c2-incident-1}}

# RAG that finds the right passage

- I cut by structure, with overlap, and keep document, section and version on every chunk.
- Vector search finds meaning, keyword search finds exact terms: I merge both by rank.
- A reranker rereads the top candidates with the question. It costs latency, so I measure first.

## ideia.md

```md
# RAG that finds the right passage
**Chunking** decides what can be found. Cut by structure: heading, paragraph, table. A cut mid-sentence loses meaning.
Small chunks match precisely but lose context; big ones blur the vector. **Overlap**, and sending the **parent section** with the hit, help.
Each chunk carries **metadata**: document, section, **version**. Without it, an old policy competes with the current one.
**Hybrid retrieval** runs the vector search and a keyword search, then merges the two lists.
**Rank fusion**: each list gives a document `1 / (k + rank)`, and the sum decides. Scores from two engines can't be added; ranks can.
A **reranker** takes the top 50, reads each with the question, and returns the best 5. Cheap and wide first, slow and precise after.
```

```notes
4 = "Filter on the version at search time."
6 = "k = 60 is a common default."
```

```panel
kind = "table"
title = "Where each stage fails"
header = ["Stage", "Typical failure", "How it shows"]
rows = [
  ["chunking", "answer cut between chunks", "recall@k low with any model"],
  ["hybrid", "an exact code is never found", "misses cluster on identifiers"],
  ["rerank", "right chunk found, ranked low", "recall@50 high, recall@5 low"],
]
```

## Fusion.java

```java
import java.util.*;

public class Fusion {
    static final int K = 60;

    static Map<String, Double> fuse(List<List<String>> lists) {
        Map<String, Double> score = new LinkedHashMap<>();
        for (var list : lists)
            for (int i = 0; i < list.size(); i++)
                score.merge(list.get(i),
                    1.0 / (K + i + 1), Double::sum);
        return score;
    }

    public static void main(String[] args) {
        var vector = List.of("kb-02", "kb-17", "kb-05");
        var keyword = List.of("kb-17", "kb-31", "kb-02");
        System.out.println("vector first:  " + vector.get(0));
        System.out.println("keyword first: " + keyword.get(0));
        fuse(List.of(vector, keyword)).entrySet().stream()
            .sorted(Map.Entry.<String, Double>comparingByValue()
                .reversed())
            .forEach(e -> System.out.printf(Locale.ROOT,
                "%s %.4f%n", e.getKey(), e.getValue()));
    }
}
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
21 = "kb-17 wins by being high in both lists, not by topping one."
```

```python name=fusion.py
K = 60


def fuse(rankings: list[list[str]]) -> dict[str, float]:
    score: dict[str, float] = {}
    for ranking in rankings:
        for rank, doc in enumerate(ranking, start=1):
            score[doc] = score.get(doc, 0.0) + 1 / (K + rank)
    return score


vector = ["kb-02", "kb-17", "kb-05"]
keyword = ["kb-17", "kb-31", "kb-02"]
print(f"vector first:  {vector[0]}")
print(f"keyword first: {keyword[0]}")
fused = fuse([vector, keyword])
for doc in sorted(fused, key=fused.get, reverse=True):
    print(f"{doc} {fused[doc]:.4f}")
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
17 = "kb-17 wins by being high in both lists, not by topping one."
```

```go name=fusion.go
package main

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
)

const k = 60

func fuse(rankings ...[]string) map[string]float64 {
	score := map[string]float64{}
	for _, ranking := range rankings {
		for i, doc := range ranking {
			score[doc] += 1.0 / float64(k+i+1)
		}
	}
	return score
}

func main() {
	vector := []string{"kb-02", "kb-17", "kb-05"}
	keyword := []string{"kb-17", "kb-31", "kb-02"}
	fmt.Println("vector first: ", vector[0])
	fmt.Println("keyword first:", keyword[0])
	score := fuse(vector, keyword)
	docs := slices.SortedFunc(maps.Keys(score), func(a, b string) int {
		return cmp.Or(cmp.Compare(score[b], score[a]), cmp.Compare(a, b))
	})
	for _, doc := range docs {
		fmt.Printf("%s %.4f\n", doc, score[doc])
	}
}
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
28 = "kb-17 wins by being high in both lists, not by topping one."
```

```typescript name=fusion.ts
const K = 60;

function fuse(rankings: string[][]): Map<string, number> {
  const score = new Map<string, number>();
  for (const ranking of rankings) {
    for (const [i, doc] of ranking.entries()) {
      score.set(doc, (score.get(doc) ?? 0) + 1 / (K + i + 1));
    }
  }
  return score;
}

const vector = ["kb-02", "kb-17", "kb-05"];
const keyword = ["kb-17", "kb-31", "kb-02"];
console.log(`vector first:  ${vector[0]}`);
console.log(`keyword first: ${keyword[0]}`);
const fused = [...fuse([vector, keyword])]
  .toSorted((a, b) => b[1] - a[1]);
for (const [doc, score] of fused) {
  console.log(`${doc} ${score.toFixed(4)}`);
}
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
18 = "kb-17 wins by being high in both lists, not by topping one."
```

```kotlin name=fusion.kt
import java.util.Locale

const val K = 60

fun fuse(rankings: List<List<String>>): Map<String, Double> {
    val score = mutableMapOf<String, Double>()
    for (ranking in rankings) {
        ranking.forEachIndexed { i, doc ->
            score[doc] = (score[doc] ?: 0.0) + 1.0 / (K + i + 1)
        }
    }
    return score
}

fun main() {
    val vector = listOf("kb-02", "kb-17", "kb-05")
    val keyword = listOf("kb-17", "kb-31", "kb-02")
    println("vector first:  ${vector.first()}")
    println("keyword first: ${keyword.first()}")
    fuse(listOf(vector, keyword)).entries
        .sortedByDescending { it.value }
        .forEach { (doc, score) ->
            println("%s %.4f".format(Locale.ROOT, doc, score))
        }
}
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
9 = "kb-17 wins by being high in both lists, not by topping one."
```

```csharp name=Fusion.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
const int K = 60;
string[] vector = ["kb-02", "kb-17", "kb-05"];
string[] keyword = ["kb-17", "kb-31", "kb-02"];
Console.WriteLine($"vector first:  {vector[0]}");
Console.WriteLine($"keyword first: {keyword[0]}");

// each list adds 1 / (K + position) to the passages it has
var fused = new[] { vector, keyword }
    .SelectMany(list => list.Index())
    .GroupBy(hit => hit.Item,
        hit => 1.0 / (K + hit.Index + 1))
    .Select(group => (Id: group.Key, Score: group.Sum()))
    .OrderByDescending(entry => entry.Score);

foreach (var (id, score) in fused)
    Console.WriteLine(string.Create(culture, $"{id} {score:F4}"));
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
15 = "kb-17 wins by being high in both lists, not by topping one."
```

```ruby name=fusion.rb
K = 60

def fuse(lists)
  lists.each_with_object(Hash.new(0.0)) do |list, score|
    list.each.with_index(1) do |id, rank|
      score[id] += 1.0 / (K + rank)
    end
  end
end

vector = %w[kb-02 kb-17 kb-05]
keyword = %w[kb-17 kb-31 kb-02]
puts "vector first:  #{vector.first}"
puts "keyword first: #{keyword.first}"
fuse([vector, keyword]).sort_by { |_, score| -score }.each do |id, score|
  puts format("%<id>s %<score>.4f", id:, score:)
end
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
15 = "kb-17 wins by being high in both lists, not by topping one."
```

## armadilha.java

{{quiz:c3-trap-1}}

# One door to the models

- A gateway is the single door to the providers: keys, limits, timeouts, fallback and usage logs.
- Retries live in one layer; stacked layers multiply traffic.
- A semantic cache reuses an answer when the question is close enough; its key includes tenant and prompt version.

## ideia.md

```md
# One door to the models
The **gateway** sits between your services and the providers.
It holds the keys, identifies the **tenant**, applies **rate limits** and a spend budget, sets timeouts and logs tokens, latency and cost.
**Fallback**: when the primary model fails, it tries another. The log says which one answered.
**Retries** live in one layer, with **backoff** and a cap. If the app, the SDK and the gateway each try up to 3 times, one failure becomes up to 27 calls.
A **semantic cache** embeds the question and looks for a stored one that is close enough.
The key is more than the vector: **tenant** and **prompt version** are in it, and entries **expire**.
The **threshold** is the risk dial: too low and another question gets the answer.
```

```notes
6 = "Never cache an answer built from one user's private data."
```

```panel
kind = "flow"
title = "One call through the gateway"
steps = [
  "service",
  "gateway: tenant and limits",
  "semantic cache",
  "model provider",
  "log: tokens, latency, cost",
]
```

## SemanticCache.java

```java
import java.util.*;

public class SemanticCache {
    record Entry(String tenant, int version,
                 double[] vec, String answer) {}

    static final List<Entry> CACHE = new ArrayList<>();

    static double cos(double[] a, double[] b) {
        double dot = 0, na = 0, nb = 0;
        for (int i = 0; i < a.length; i++) {
            dot += a[i] * b[i];
            na += a[i] * a[i];
            nb += b[i] * b[i];
        }
        return dot / Math.sqrt(na * nb);
    }

    static String lookup(String tenant, int version,
                         double[] q, double threshold) {
        String best = "miss";
        double top = threshold;
        for (Entry e : CACHE) {
            if (!e.tenant().equals(tenant)
                || e.version() != version) continue;
            double s = cos(e.vec(), q);
            if (s >= top) { top = s; best = "hit"; }
        }
        return best;
    }

    public static void main(String[] args) {
        CACHE.add(new Entry("acme", 3,
            new double[]{0.90, 0.40, 0.10}, "cancel an order"));
        double[] same = {0.88, 0.42, 0.12};  // cancel an order
        double[] other = {0.90, 0.10, 0.40}; // cancel a plan
        System.out.printf(Locale.ROOT,
            "similarity same=%.3f other=%.3f%n",
            cos(CACHE.get(0).vec(), same),
            cos(CACHE.get(0).vec(), other));
        for (double t : new double[]{0.85, 0.95})
            System.out.println("threshold " + t + ": same "
                + lookup("acme", 3, same, t) + ", other "
                + lookup("acme", 3, other, t));
        System.out.println("another tenant: "
            + lookup("zeta", 3, same, 0.95));
        System.out.println("new prompt version: "
            + lookup("acme", 4, same, 0.95));
    }
}
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
36 = "Different intent, similar words: the vectors sit close, as real ones can."
```

```python name=semantic_cache.py
from math import hypot, sumprod
from typing import NamedTuple


class Entry(NamedTuple):
    tenant: str
    version: int
    vec: tuple[float, ...]
    answer: str


cache: list[Entry] = []


def cos(a: tuple[float, ...], b: tuple[float, ...]) -> float:
    return sumprod(a, b) / (hypot(*a) * hypot(*b))


def lookup(tenant: str, version: int,
           q: tuple[float, ...], threshold: float) -> str:
    best, top = "miss", threshold
    for e in cache:
        if (e.tenant, e.version) != (tenant, version):
            continue
        score = cos(e.vec, q)
        if score >= top:
            best, top = "hit", score
    return best


cache.append(Entry("acme", 3, (0.90, 0.40, 0.10), "cancel an order"))
same = (0.88, 0.42, 0.12)  # cancel an order
other = (0.90, 0.10, 0.40)  # cancel a plan
print(f"similarity same={cos(cache[0].vec, same):.3f} "
      f"other={cos(cache[0].vec, other):.3f}")
for t in (0.85, 0.95):
    print(f"threshold {t}: same {lookup('acme', 3, same, t)}, "
          f"other {lookup('acme', 3, other, t)}")
print(f"another tenant: {lookup('zeta', 3, same, 0.95)}")
print(f"new prompt version: {lookup('acme', 4, same, 0.95)}")
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
33 = "Different intent, similar words: the vectors sit close, as real ones can."
```

```go name=semantic_cache.go
package main

import (
	"fmt"
	"math"
)

type Entry struct {
	Tenant  string
	Version int
	Vec     []float64
	Answer  string
}

var cache []Entry

func cos(a, b []float64) float64 {
	var dot, na, nb float64
	for i := range a {
		dot += a[i] * b[i]
		na += a[i] * a[i]
		nb += b[i] * b[i]
	}
	return dot / math.Sqrt(na*nb)
}

func lookup(tenant string, version int,
	q []float64, threshold float64) string {
	best, top := "miss", threshold
	for _, e := range cache {
		if e.Tenant != tenant || e.Version != version {
			continue
		}
		if score := cos(e.Vec, q); score >= top {
			best, top = "hit", score
		}
	}
	return best
}

func main() {
	cache = append(cache, Entry{"acme", 3,
		[]float64{0.90, 0.40, 0.10}, "cancel an order"})
	same := []float64{0.88, 0.42, 0.12}  // cancel an order
	other := []float64{0.90, 0.10, 0.40} // cancel a plan
	fmt.Printf("similarity same=%.3f other=%.3f\n",
		cos(cache[0].Vec, same), cos(cache[0].Vec, other))
	for _, t := range []float64{0.85, 0.95} {
		fmt.Printf("threshold %v: same %s, other %s\n", t,
			lookup("acme", 3, same, t),
			lookup("acme", 3, other, t))
	}
	fmt.Println("another tenant:", lookup("zeta", 3, same, 0.95))
	fmt.Println("new prompt version:",
		lookup("acme", 4, same, 0.95))
}
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
45 = "Different intent, similar words: the vectors sit close, as real ones can."
```

```typescript name=semantic_cache.ts
type Entry = {
  tenant: string;
  version: number;
  vec: number[];
  answer: string;
};

const cache: Entry[] = [];

function cos(a: number[], b: number[]): number {
  const dot = a.reduce((sum, x, i) => sum + x * (b[i] ?? 0), 0);
  return dot / (Math.hypot(...a) * Math.hypot(...b));
}

function lookup(tenant: string, version: number, q: number[],
  threshold: number): string {
  const scores = cache
    .filter((e) => e.tenant === tenant && e.version === version)
    .map((e) => cos(e.vec, q));
  return scores.some((s) => s >= threshold) ? "hit" : "miss";
}

const stored: Entry = {
  tenant: "acme",
  version: 3,
  vec: [0.9, 0.4, 0.1],
  answer: "cancel an order",
};
cache.push(stored);
const same = [0.88, 0.42, 0.12]; // cancel an order
const other = [0.9, 0.1, 0.4]; // cancel a plan
console.log(`similarity same=${cos(stored.vec, same).toFixed(3)} ` +
  `other=${cos(stored.vec, other).toFixed(3)}`);
for (const t of [0.85, 0.95]) {
  console.log(`threshold ${t}: same ${lookup("acme", 3, same, t)}, ` +
    `other ${lookup("acme", 3, other, t)}`);
}
console.log(`another tenant: ${lookup("zeta", 3, same, 0.95)}`);
console.log(`new prompt version: ${lookup("acme", 4, same, 0.95)}`);
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
31 = "Different intent, similar words: the vectors sit close, as real ones can."
```

```kotlin name=semantic_cache.kt
import java.util.Locale
import kotlin.math.sqrt

data class Entry(
    val tenant: String, val version: Int,
    val vec: List<Double>, val answer: String,
)

val cache = mutableListOf<Entry>()

fun cos(a: List<Double>, b: List<Double>): Double {
    val dot = a.zip(b).sumOf { (x, y) -> x * y }
    return dot / sqrt(a.sumOf { it * it } * b.sumOf { it * it })
}

fun lookup(tenant: String, version: Int, q: List<Double>,
           threshold: Double): String {
    val hit = cache
        .filter { it.tenant == tenant && it.version == version }
        .any { cos(it.vec, q) >= threshold }
    return if (hit) "hit" else "miss"
}

fun main() {
    val stored = Entry("acme", 3, listOf(0.90, 0.40, 0.10),
        "cancel an order")
    cache += stored
    val same = listOf(0.88, 0.42, 0.12) // cancel an order
    val other = listOf(0.90, 0.10, 0.40) // cancel a plan
    println("similarity same=%.3f other=%.3f"
        .format(Locale.ROOT, cos(stored.vec, same), cos(stored.vec, other)))
    for (t in listOf(0.85, 0.95)) {
        println("threshold $t: same ${lookup("acme", 3, same, t)}, " +
            "other ${lookup("acme", 3, other, t)}")
    }
    println("another tenant: ${lookup("zeta", 3, same, 0.95)}")
    println("new prompt version: ${lookup("acme", 4, same, 0.95)}")
}
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
29 = "Different intent, similar words: the vectors sit close, as real ones can."
```

```csharp name=SemanticCache.cs
using System.Globalization;

var culture = CultureInfo.GetCultureInfo("en-US");
List<Entry> cache =
    [new("acme", 3, [0.90, 0.40, 0.10], "cancel an order")];
double[] same = [0.88, 0.42, 0.12];  // cancel an order
double[] other = [0.90, 0.10, 0.40]; // cancel a plan

Console.WriteLine(string.Create(culture,
    $"similarity same={Cosine(cache[0].Vector, same):F3} "
    + $"other={Cosine(cache[0].Vector, other):F3}"));
foreach (var t in (double[])[0.85, 0.95])
    Console.WriteLine(string.Create(culture, $"threshold {t}: ")
        + $"same {Lookup("acme", 3, same, t)}, "
        + $"other {Lookup("acme", 3, other, t)}");
Console.WriteLine($"another tenant: {Lookup("zeta", 3, same, 0.95)}");
Console.WriteLine(
    $"new prompt version: {Lookup("acme", 4, same, 0.95)}");

string Lookup(
    string tenant, int version, double[] query, double threshold) =>
    cache.Any(entry => entry.Tenant == tenant
        && entry.Version == version
        && Cosine(entry.Vector, query) >= threshold)
        ? "hit"
        : "miss";

static double Cosine(double[] a, double[] b)
{
    static double Dot(double[] x, double[] y) =>
        x.Zip(y, (i, j) => i * j).Sum();
    return Dot(a, b) / Math.Sqrt(Dot(a, a) * Dot(b, b));
}

record Entry(
    string Tenant, int Version, double[] Vector, string Answer);
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
7 = "Different intent, similar words: the vectors sit close, as real ones can."
```

```ruby name=semantic_cache.rb
Entry = Data.define(:tenant, :version, :vec, :answer)

CACHE = [
  Entry.new("acme", 3, [0.90, 0.40, 0.10], "cancel an order")
].freeze

def cos(left, right)
  dot = left.zip(right).sum { |x, y| x * y }
  norms = left.sum { it * it } * right.sum { it * it }
  dot / Math.sqrt(norms)
end

def lookup(tenant, version, query, threshold)
  found = CACHE.any? do |e|
    e.tenant == tenant && e.version == version &&
      cos(e.vec, query) >= threshold
  end
  found ? "hit" : "miss"
end

same = [0.88, 0.42, 0.12] # cancel an order
other = [0.90, 0.10, 0.40] # cancel a plan
puts format("similarity same=%<same>.3f other=%<other>.3f",
            same: cos(CACHE.first.vec, same),
            other: cos(CACHE.first.vec, other))
[0.85, 0.95].each do |t|
  puts "threshold #{t}: same #{lookup("acme", 3, same, t)}, " \
       "other #{lookup("acme", 3, other, t)}"
end
puts "another tenant: #{lookup("zeta", 3, same, 0.95)}"
puts "new prompt version: #{lookup("acme", 4, same, 0.95)}"
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
22 = "Different intent, similar words: the vectors sit close, as real ones can."
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-tentativas.log

{{quiz:c4-incident-1}}

# Closing the loop

- Every run leaves a redacted trace: prompt version, chunk ids, tool calls, tokens, latency.
- Implicit signals cover everyone; explicit ones are few and biased.
- A bad trace becomes an evaluation case; the fix ships only if new and old cases pass.

## ideia.md

```md
# Closing the loop
Each run writes a **trace**: id, prompt version, retrieved chunk ids, tool calls, tokens, latency. Personal data is **redacted**.
**Explicit signals** (thumbs, edits) come from a small and unusual slice of users.
**Implicit signals** cover everyone: the user asks again, a person takes over, the session is abandoned.
A bad trace is **triaged**: wrong retrieval, wrong tool, wrong prompt or a bad source. Then it becomes an **evaluation case** in the golden set.
A change ships when the new cases pass and the old ones still do.
A loop that feeds the agent's answers back into its index copies its mistakes. A person reviews first.
```

```notes
4 = "A re-ask can be a follow-up, not a failure."
6 = "Old cases catch a fix that breaks another question."
```

```panel
kind = "table"
title = "What each signal tells"
header = ["Signal", "Covers", "Watch out for"]
rows = [
  ["thumbs", "few users", "bias toward extremes"],
  ["re-ask in a minute", "most users", "may be a follow-up"],
  ["handover to a person", "those who needed help", "needs a human reader"],
]
```

## FeedbackCases.java

```java
import java.util.*;

public class FeedbackCases {
    record Trace(String id, String question, boolean thumbsDown,
                 boolean reAsked, boolean escalated) {}

    public static void main(String[] args) {
        var traces = List.of(
            new Trace("t1", "Where is my invoice?",
                false, false, false),
            new Trace("t2", "How do I export the report?",
                true, false, false),
            new Trace("t3", "how do I export the report ?",
                false, true, false),
            new Trace("t4", "Change delivery address",
                false, false, true),
            new Trace("t5", "Opening hours?",
                false, false, false));
        Set<String> seen = new LinkedHashSet<>();
        for (Trace t : traces) {
            boolean bad = t.thumbsDown() || t.reAsked()
                || t.escalated();
            String key = t.question().toLowerCase(Locale.ROOT)
                .replaceAll("[^a-z0-9]+", " ").trim();
            if (bad && seen.add(key))
                System.out.println("eval case from " + t.id()
                    + ": " + key);
        }
        System.out.println(seen.size() + " new cases from "
            + traces.size() + " traces");
    }
}
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
23 = "Normalizing merges one complaint written two ways into one case."
```

```python name=feedback_cases.py
import re
from typing import NamedTuple


class Trace(NamedTuple):
    trace_id: str
    question: str
    thumbs_down: bool = False
    re_asked: bool = False
    escalated: bool = False


traces = [
    Trace("t1", "Where is my invoice?"),
    Trace("t2", "How do I export the report?", thumbs_down=True),
    Trace("t3", "how do I export the report ?", re_asked=True),
    Trace("t4", "Change delivery address", escalated=True),
    Trace("t5", "Opening hours?"),
]

seen: set[str] = set()
for t in traces:
    bad = t.thumbs_down or t.re_asked or t.escalated
    key = re.sub(r"[^a-z0-9]+", " ", t.question.lower()).strip()
    if bad and key not in seen:
        seen.add(key)
        print(f"eval case from {t.trace_id}: {key}")
print(f"{len(seen)} new cases from {len(traces)} traces")
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
24 = "Normalizing merges one complaint written two ways into one case."
```

```go name=feedback_cases.go
package main

import (
	"fmt"
	"regexp"
	"strings"
)

type Trace struct {
	ID, Question                  string
	ThumbsDown, ReAsked, Escalate bool
}

var separators = regexp.MustCompile(`[^\p{L}\p{N}]+`)

func main() {
	traces := []Trace{
		{ID: "t1", Question: "Where is my invoice?"},
		{ID: "t2", Question: "How do I export the report?",
			ThumbsDown: true},
		{ID: "t3", Question: "how do I export the report ?",
			ReAsked: true},
		{ID: "t4", Question: "Change delivery address",
			Escalate: true},
		{ID: "t5", Question: "Opening hours?"},
	}

	seen := map[string]bool{}
	for _, t := range traces {
		bad := t.ThumbsDown || t.ReAsked || t.Escalate
		lower := strings.ToLower(t.Question)
		clean := separators.ReplaceAllString(lower, " ")
		key := strings.TrimSpace(clean)
		if bad && !seen[key] {
			seen[key] = true
			fmt.Printf("eval case from %s: %s\n", t.ID, key)
		}
	}
	fmt.Println(len(seen), "new cases from", len(traces), "traces")
}
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
33 = "Normalizing merges one complaint written two ways into one case."
```

```typescript name=feedback_cases.ts
type Trace = {
  id: string;
  question: string;
  thumbsDown?: boolean;
  reAsked?: boolean;
  escalated?: boolean;
};

const traces: Trace[] = [
  { id: "t1", question: "Where is my invoice?" },
  { id: "t2", question: "How do I export the report?", thumbsDown: true },
  { id: "t3", question: "how do I export the report ?", reAsked: true },
  { id: "t4", question: "Change delivery address", escalated: true },
  { id: "t5", question: "Opening hours?" },
];

const seen = new Set<string>();
for (const { id, question, thumbsDown, reAsked, escalated } of traces) {
  const bad = thumbsDown || reAsked || escalated;
  const key = question.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim();
  if (bad && !seen.has(key)) {
    seen.add(key);
    console.log(`eval case from ${id}: ${key}`);
  }
}
console.log(`${seen.size} new cases from ${traces.length} traces`);
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
20 = "Normalizing merges one complaint written two ways into one case."
```

```kotlin name=feedback_cases.kt
data class Trace(
    val id: String,
    val question: String,
    val thumbsDown: Boolean = false,
    val reAsked: Boolean = false,
    val escalated: Boolean = false,
)

val separators = Regex("""[^\p{L}\p{N}]+""")

fun main() {
    val traces = listOf(
        Trace("t1", "Where is my invoice?"),
        Trace("t2", "How do I export the report?", thumbsDown = true),
        Trace("t3", "how do I export the report ?", reAsked = true),
        Trace("t4", "Change delivery address", escalated = true),
        Trace("t5", "Opening hours?"),
    )
    val seen = mutableSetOf<String>()
    for (t in traces) {
        val bad = t.thumbsDown || t.reAsked || t.escalated
        val key = t.question.lowercase().replace(separators, " ").trim()
        if (bad && seen.add(key)) {
            println("eval case from ${t.id}: $key")
        }
    }
    println("${seen.size} new cases from ${traces.size} traces")
}
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
22 = "Normalizing merges one complaint written two ways into one case."
```

```csharp name=FeedbackCases.cs
using System.Text.RegularExpressions;

Trace[] traces =
[
    new("t1", "Where is my invoice?", false, false, false),
    new("t2", "How do I export the report?", true, false, false),
    new("t3", "how do I export the report ?", false, true, false),
    new("t4", "Change delivery address", false, false, true),
    new("t5", "Opening hours?", false, false, false),
];

HashSet<string> seen = [];
foreach (var trace in traces)
{
    var bad = trace.ThumbsDown || trace.ReAsked || trace.Escalated;
    var key = Regex.Replace(
        trace.Question.ToLowerInvariant(), "[^a-z0-9]+", " ").Trim();
    if (bad && seen.Add(key))
        Console.WriteLine($"eval case from {trace.Id}: {key}");
}
Console.WriteLine(
    $"{seen.Count} new cases from {traces.Length} traces");

record Trace(string Id, string Question,
    bool ThumbsDown, bool ReAsked, bool Escalated);
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
16 = "Normalizing merges one complaint written two ways into one case."
```

```ruby name=feedback_cases.rb
Trace = Data.define(:id, :question, :thumbs_down, :re_asked, :escalated) do
  def bad? = thumbs_down || re_asked || escalated

  def key = question.downcase.gsub(/[^a-z0-9]+/, " ").strip
end

traces = [
  ["t1", "Where is my invoice?", false, false, false],
  ["t2", "How do I export the report?", true, false, false],
  ["t3", "how do I export the report ?", false, true, false],
  ["t4", "Change delivery address", false, false, true],
  ["t5", "Opening hours?", false, false, false]
].map { Trace.new(*it) }

cases = traces.select(&:bad?).uniq(&:key)
cases.each { puts "eval case from #{it.id}: #{it.key}" }
puts "#{cases.size} new cases from #{traces.size} traces"
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
4 = "Normalizing merges one complaint written two ways into one case."
```

## incidente-painel.log

{{quiz:c5-incident-1}}

