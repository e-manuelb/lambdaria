+++
title = "Behavioral: STAR and story bank"
npc = "Maggie Okafor"
hello = [
  "First floor, behavioral room. Coffee is on me. Every question starts with \"Tell me about a time\".",
  "I hire people, not teams. So tell me what you did.",
]
after = "Now I can write three solid lines about you in the debrief. That's the job."

[techniques.i-in-the-action]
name = "\"I\" in the Action"
desc = "Say what you did with \"I\"; keep \"we\" for the context and the team result."

[techniques.measured-result]
name = "Result with a number"
desc = "Close with what changed, measured, or a concrete fact anyone can check."

[techniques.two-stories-per-theme]
name = "Two stories per theme"
desc = "Map your story bank so every classic question has two candidates."
+++

# STAR: the shape of the answer

- STAR (Situation, Task, Action, Result) is the shape of the answer: a story of 2 to 3 minutes, about 280 to 420 words.
- Situation and Task are short, a quarter of the time. The Action is the core: my decisions and why, told with "I".
- "We" fits the context and the team result. In the Action it hides my part, and they are scoring me, not the team.
- The Result closes with a number or a checkable fact. Technical detail is only context for the trade-off.

## ideia.md

```md
# STAR: a fish story with a scale
Without a scale, nobody believes the fish. Ten minutes about the river, nobody listens.
**Situation** and **Task**: short.
**Action**: the core. What **I** decided, and why.
**Result**: a number or a fact someone can check.
Out loud, it takes 2 to 3 minutes.
```

```notes
4 = "\"We\" in the context and in the result is natural. The problem is the Action in the plural."
```

```panel
kind = "bars"
title = "Where the time of a 2 min story goes"
caption = "A training heuristic, not a rule."
unit = "%"
stacked = true
items = [
  { label = "Situation", value = 10.0, color = "tipo", text = "~10%" },
  { label = "Task", value = 15.0, color = "fn", text = "~15%" },
  { label = "Action", value = 55.0, color = "acento", text = "~55%" },
  { label = "Result", value = 20.0, color = "ok", text = "~20%" },
]
```

## StarCheck.java

```java
import java.util.*;

public class StarCheck {
    static String[] words(String s) {
        return s.toLowerCase().split("\\W+");
    }

    public static void main(String[] args) {
        String[][] star = {
          {"S", "Our nightly billing job took 6 hours."},
          {"T", "I owned the job and had to fix it."},
          {"A", "I profiled it and found one query per"
              + " row. I rewrote the hot path with batch"
              + " reads and paired with a junior on the"
              + " tests."},
          {"R", "The run dropped from 6 hours to 40"
              + " minutes."}};
        int total = 0;
        for (String[] p : star)
            total += words(p[1]).length;
        for (String[] p : star) {
            int w = words(p[1]).length;
            System.out.printf("%s %2d words %3d%%%n",
                p[0], w, 100 * w / total);
        }
        System.out.printf("~%d s at 140 words/min%n",
            total * 60 / 140);
        long we = Arrays.stream(words(star[2][1]))
            .filter("we"::equals).count();
        System.out.println("'we' in Action: " + we);
        System.out.println("number in Result: "
            + star[3][1].matches(".*\\d.*"));
    }
}
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: true
```

```notes
27 = "Speaking in a second language is slower: record yourself and measure your own pace."
32 = "A number, or a fact someone can check."
```

```python name=star_check.py
import re


def words(text):
    return re.findall(r"\w+", text.lower())


story = {
    "S": "Our nightly billing job took 6 hours.",
    "T": "I owned the job and had to fix it.",
    "A": "I profiled it and found one query per"
         " row. I rewrote the hot path with batch"
         " reads and paired with a junior on the"
         " tests.",
    "R": "The run dropped from 6 hours to 40"
         " minutes.",
}
total = sum(len(words(t)) for t in story.values())
for step, text in story.items():
    n = len(words(text))
    print(f"{step} {n:2} words {100 * n // total:3}%")
print(f"~{total * 60 // 140} s at 140 words/min")
we = words(story["A"]).count("we")
print("'we' in Action:", we)
has_number = bool(re.search(r"\d", story["R"]))
print("number in Result:", has_number)
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: True
```

```notes
22 = "Speaking in a second language is slower: record yourself and measure your own pace."
25 = "A number, or a fact someone can check."
```

```typescript name=star-check.ts
function words(text: string): string[] {
  return text.toLowerCase().match(/\w+/g) ?? [];
}

const story: Record<string, string> = {
  S: "Our nightly billing job took 6 hours.",
  T: "I owned the job and had to fix it.",
  A: "I profiled it and found one query per"
    + " row. I rewrote the hot path with batch"
    + " reads and paired with a junior on the"
    + " tests.",
  R: "The run dropped from 6 hours to 40"
    + " minutes.",
};
let total = 0;
for (const text of Object.values(story))
  total += words(text).length;
for (const [step, text] of Object.entries(story)) {
  const n = words(text).length;
  const share = Math.trunc((100 * n) / total);
  console.log(`${step} ${String(n).padStart(2)} words `
    + `${String(share).padStart(3)}%`);
}
const seconds = Math.trunc((total * 60) / 140);
console.log(`~${seconds} s at 140 words/min`);
const we = words(story.A)
  .filter((p) => p === "we").length;
console.log("'we' in Action:", we);
const hasNumber = /\d/.test(story.R);
console.log("number in Result:", hasNumber);
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: true
```

```notes
24 = "Speaking in a second language is slower: record yourself and measure your own pace."
29 = "A number, or a fact someone can check."
```

```go name=star_check.go
package main

import (
	"fmt"
	"regexp"
	"strings"
)

func words(text string) []string {
	return regexp.MustCompile(`\w+`).
		FindAllString(strings.ToLower(text), -1)
}

func main() {
	story := []struct{ step, text string }{
		{"S", "Our nightly billing job took 6 hours."},
		{"T", "I owned the job and had to fix it."},
		{"A", "I profiled it and found one query per" +
			" row. I rewrote the hot path with batch" +
			" reads and paired with a junior on the" +
			" tests."},
		{"R", "The run dropped from 6 hours to 40" +
			" minutes."},
	}
	total := 0
	for _, p := range story {
		total += len(words(p.text))
	}
	for _, p := range story {
		n := len(words(p.text))
		fmt.Printf("%s %2d words %3d%%\n",
			p.step, n, 100*n/total)
	}
	fmt.Printf("~%d s at 140 words/min\n", total*60/140)
	we := 0
	for _, w := range words(story[2].text) {
		if w == "we" {
			we++
		}
	}
	fmt.Println("'we' in Action:", we)
	hasNumber := regexp.MustCompile(`\d`).
		MatchString(story[3].text)
	fmt.Println("number in Result:", hasNumber)
}
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: true
```

```notes
34 = "Speaking in a second language is slower: record yourself and measure your own pace."
43 = "A number, or a fact someone can check."
```

```kotlin name=star_check.kt
fun words(s: String) =
    s.lowercase().split(Regex("\\W+")).filter { it.isNotEmpty() }

fun main() {
    val star = listOf(
        "S" to "Our nightly billing job took 6 hours.",
        "T" to "I owned the job and had to fix it.",
        "A" to "I profiled it and found one query per" +
            " row. I rewrote the hot path with batch" +
            " reads and paired with a junior on the" +
            " tests.",
        "R" to "The run dropped from 6 hours to 40" +
            " minutes.",
    )
    val total = star.sumOf { (_, text) -> words(text).size }
    for ((step, text) in star) {
        val w = words(text).size
        println("%s %2d words %3d%%".format(step, w, 100 * w / total))
    }
    println("~${total * 60 / 140} s at 140 words/min")
    val (_, action) = star[2]
    println("'we' in Action: " + words(action).count { it == "we" })
    val (_, result) = star[3]
    println("number in Result: " + result.any { it.isDigit() })
}
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: true
```

```notes
20 = "Speaking in a second language is slower: record yourself and measure your own pace."
24 = "A number, or a fact someone can check."
```

```cpp name=star_check.cpp
#include <algorithm>
#include <cctype>
#include <print>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

std::vector<std::string> words(std::string_view text) {
    std::vector<std::string> out;
    std::string word;
    for (unsigned char c : text) {
        if (std::isalnum(c) || c == '_') {
            word += static_cast<char>(std::tolower(c));
        } else if (!word.empty()) {
            out.push_back(std::exchange(word, {}));
        }
    }
    if (!word.empty()) {
        out.push_back(word);
    }
    return out;
}

int main() {
    const std::vector<std::pair<char, std::string>> story{
        {'S', "Our nightly billing job took 6 hours."},
        {'T', "I owned the job and had to fix it."},
        {'A', "I profiled it and found one query per row. I rewrote the hot path "
              "with batch reads and paired with a junior on the tests."},
        {'R', "The run dropped from 6 hours to 40 minutes."}};
    int total = 0;
    for (const auto& [step, text] : story) {
        total += static_cast<int>(words(text).size());
    }
    for (const auto& [step, text] : story) {
        const int n = static_cast<int>(words(text).size());
        std::println("{} {:2} words {:3}%", step, n, 100 * n / total);
    }
    std::println("~{} s at 140 words/min", total * 60 / 140);
    const auto we = std::ranges::count(words(story[2].second), "we");
    std::println("'we' in Action: {}", we);
    const auto digit = [](unsigned char c) { return std::isdigit(c) != 0; };
    const bool number = std::ranges::any_of(story[3].second, digit);
    std::println("number in Result: {}", number);
}
```

```output
S  7 words  14%
T  9 words  18%
A 25 words  50%
R  9 words  18%
~21 s at 140 words/min
'we' in Action: 0
number in Result: true
```

```notes
40 = "Speaking in a second language is slower: record yourself and measure your own pace."
44 = "A number, or a fact someone can check."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-seis-minutos.log

{{quiz:c1-incident-1}}

# The story bank

- Questions repeat: conflict, failure, influence, ambiguity, mentoring, deadline, disagreement. 6 to 8 real STAR stories cover almost all.
- Every classic question needs at least two candidate stories: interviewers compare notes in the debrief, and one story three times looks like one experience.
- Good senior material has a trade-off decision, people involved and a measurable result.
- I note the date and reach of each story: last 2 or 3 years, and at least one beyond my team. Before each process I read the company values and pick the stories that talk to them.

## ideia.md

```md
# A capsule wardrobe of stories
12 pieces make 30 outfits. Nobody buys new clothes for each occasion.
6 to 8 stories; each serves several questions, with a different emphasis.
At least **two** candidates per classic question.
Senior material: a trade-off decision, people, a measurable result.
Write down the date and the reach of each one.
```

```panel
kind = "list"
title = "Where to mine"
items = [
  "The incident you led",
  "The migration",
  "The architecture argument you lost or won",
  "The deadline you renegotiated",
  "The junior you unblocked",
]
```

## StoryBank.java

```java
import java.util.*;

public class StoryBank {
    record Story(String id, int year,
                 String reach, Set<String> answers) {}

    static long count(List<Story> bank, String q) {
        return bank.stream()
            .filter(s -> s.answers().contains(q))
            .count();
    }

    public static void main(String[] args) {
        var bank = List.of(
            new Story("kafka-vs-polling", 2025, "team",
                Set.of("conflict", "disagreement")),
            new Story("boleto-deploy", 2024, "team",
                Set.of("failure", "deadline")),
            new Story("db-proxy-limit", 2025, "company",
                Set.of("influence", "conflict")),
            new Story("partner-503", 2025, "company",
                Set.of("ambiguity", "failure")),
            new Story("pr-reviews", 2021, "team",
                Set.of("conflict", "disagreement")),
            new Story("pix-launch", 2024, "team",
                Set.of("ambiguity", "deadline")));
        for (String q : List.of("conflict", "failure",
                "influence", "ambiguity", "mentoring",
                "deadline", "disagreement")) {
            long n = count(bank, q);
            System.out.println(q + ": " + n
                + (n < 2 ? "  <- need 2" : ""));
        }
        var old = bank.stream()
            .filter(s -> s.year() < 2023)
            .map(Story::id).toList();
        System.out.println("older than 3 years: " + old);
        long wide = bank.stream()
            .filter(s -> !s.reach().equals("team"))
            .count();
        System.out.println("beyond the team: " + wide);
    }
}
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: [pr-reviews]
beyond the team: 2
```

```notes
4 = "\"Do you have a more recent example?\" is a common probe."
5 = "A senior needs at least one story with another team or the whole company."
```

```python name=story_bank.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Story:
    name: str
    year: int
    reach: str
    answers: set[str]


bank = [
    Story("kafka-vs-polling", 2025, "team",
          {"conflict", "disagreement"}),
    Story("boleto-deploy", 2024, "team",
          {"failure", "deadline"}),
    Story("db-proxy-limit", 2025, "company",
          {"influence", "conflict"}),
    Story("partner-503", 2025, "company",
          {"ambiguity", "failure"}),
    Story("pr-reviews", 2021, "team",
          {"conflict", "disagreement"}),
    Story("pix-launch", 2024, "team",
          {"ambiguity", "deadline"}),
]
for theme in ["conflict", "failure", "influence",
              "ambiguity", "mentoring", "deadline",
              "disagreement"]:
    n = sum(theme in s.answers for s in bank)
    warning = "  <- need 2" if n < 2 else ""
    print(f"{theme}: {n}{warning}")
old = [s.name for s in bank if s.year < 2023]
print("older than 3 years:", old)
wide = sum(s.reach != "team" for s in bank)
print("beyond the team:", wide)
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: ['pr-reviews']
beyond the team: 2
```

```notes
7 = "\"Do you have a more recent example?\" is a common probe."
8 = "A senior needs at least one story with another team or the whole company."
```

```typescript name=story-bank.ts
type Story = {
  name: string;
  year: number;
  reach: string;
  answers: Set<string>;
};

function story(name: string, year: number,
  reach: string, ...themes: string[]): Story {
  return { name, year, reach, answers: new Set(themes) };
}

const bank = [
  story("kafka-vs-polling", 2025, "team",
    "conflict", "disagreement"),
  story("boleto-deploy", 2024, "team",
    "failure", "deadline"),
  story("db-proxy-limit", 2025, "company",
    "influence", "conflict"),
  story("partner-503", 2025, "company",
    "ambiguity", "failure"),
  story("pr-reviews", 2021, "team",
    "conflict", "disagreement"),
  story("pix-launch", 2024, "team",
    "ambiguity", "deadline"),
];
for (const theme of ["conflict", "failure",
  "influence", "ambiguity", "mentoring",
  "deadline", "disagreement"]) {
  const n = bank
    .filter((h) => h.answers.has(theme)).length;
  const warning = n < 2 ? "  <- need 2" : "";
  console.log(`${theme}: ${n}${warning}`);
}
const old = bank.filter((h) => h.year < 2023)
  .map((h) => h.name);
console.log("older than 3 years:", old);
const wide = bank
  .filter((h) => h.reach !== "team").length;
console.log("beyond the team:", wide);
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: [ 'pr-reviews' ]
beyond the team: 2
```

```notes
3 = "\"Do you have a more recent example?\" is a common probe."
4 = "A senior needs at least one story with another team or the whole company."
```

```go name=story_bank.go
package main

import (
	"fmt"
	"slices"
)

type story struct {
	id      string
	year    int
	reach   string
	answers []string
}

func main() {
	bank := []story{
		{"kafka-vs-polling", 2025, "team",
			[]string{"conflict", "disagreement"}},
		{"boleto-deploy", 2024, "team",
			[]string{"failure", "deadline"}},
		{"db-proxy-limit", 2025, "company",
			[]string{"influence", "conflict"}},
		{"partner-503", 2025, "company",
			[]string{"ambiguity", "failure"}},
		{"pr-reviews", 2021, "team",
			[]string{"conflict", "disagreement"}},
		{"pix-launch", 2024, "team",
			[]string{"ambiguity", "deadline"}},
	}
	for _, q := range []string{"conflict", "failure",
		"influence", "ambiguity", "mentoring",
		"deadline", "disagreement"} {
		n := 0
		for _, s := range bank {
			if slices.Contains(s.answers, q) {
				n++
			}
		}
		warning := ""
		if n < 2 {
			warning = "  <- need 2"
		}
		fmt.Printf("%s: %d%s\n", q, n, warning)
	}
	var old []string
	wide := 0
	for _, s := range bank {
		if s.year < 2023 {
			old = append(old, s.id)
		}
		if s.reach != "team" {
			wide++
		}
	}
	fmt.Println("older than 3 years:", old)
	fmt.Println("beyond the team:", wide)
}
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: [pr-reviews]
beyond the team: 2
```

```notes
10 = "\"Do you have a more recent example?\" is a common probe."
11 = "A senior needs at least one story with another team or the whole company."
```

```kotlin name=story_bank.kt
data class Story(val id: String, val year: Int,
                 val reach: String, val answers: Set<String>)

fun main() {
    val bank = listOf(
        Story("kafka-vs-polling", 2025, "team",
            setOf("conflict", "disagreement")),
        Story("boleto-deploy", 2024, "team",
            setOf("failure", "deadline")),
        Story("db-proxy-limit", 2025, "company",
            setOf("influence", "conflict")),
        Story("partner-503", 2025, "company",
            setOf("ambiguity", "failure")),
        Story("pr-reviews", 2021, "team",
            setOf("conflict", "disagreement")),
        Story("pix-launch", 2024, "team",
            setOf("ambiguity", "deadline")),
    )
    val themes = listOf("conflict", "failure", "influence",
        "ambiguity", "mentoring", "deadline", "disagreement")
    for (theme in themes) {
        val n = bank.count { theme in it.answers }
        println("$theme: $n" + if (n < 2) "  <- need 2" else "")
    }
    val old = bank.filter { it.year < 2023 }.map { it.id }
    println("older than 3 years: $old")
    val wide = bank.count { it.reach != "team" }
    println("beyond the team: $wide")
}
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: [pr-reviews]
beyond the team: 2
```

```notes
25 = "\"Do you have a more recent example?\" is a common probe."
27 = "A senior needs at least one story with another team or the whole company."
```

```cpp name=story_bank.cpp
#include <algorithm>
#include <print>
#include <set>
#include <string>
#include <vector>

struct Story {
    std::string id;
    int year;
    std::string reach;
    std::set<std::string> answers;
};

int main() {
    const std::vector<Story> bank{
        {"kafka-vs-polling", 2025, "team", {"conflict", "disagreement"}},
        {"boleto-deploy", 2024, "team", {"failure", "deadline"}},
        {"db-proxy-limit", 2025, "company", {"influence", "conflict"}},
        {"partner-503", 2025, "company", {"ambiguity", "failure"}},
        {"pr-reviews", 2021, "team", {"conflict", "disagreement"}},
        {"pix-launch", 2024, "team", {"ambiguity", "deadline"}},
    };
    for (const std::string theme : {"conflict", "failure", "influence", "ambiguity", "mentoring",
                                    "deadline", "disagreement"}) {
        const auto n =
            std::ranges::count_if(bank, [&](const Story& h) { return h.answers.contains(theme); });
        std::println("{}: {}{}", theme, n, n < 2 ? "  <- need 2" : "");
    }
    std::vector<std::string> old;
    for (const Story& h : bank) {
        if (h.year < 2023) {
            old.push_back(h.id);
        }
    }
    std::println("older than 3 years: {::s}", old);
    const auto beyond_the_team =
        std::ranges::count_if(bank, [](const Story& h) { return h.reach != "team"; });
    std::println("beyond the team: {}", beyond_the_team);
}
```

```output
conflict: 3
failure: 2
influence: 1  <- need 2
ambiguity: 2
mentoring: 0  <- need 2
deadline: 2
disagreement: 2
older than 3 years: [pr-reviews]
beyond the team: 2
```

```notes
31 = "They ask for a recent one."
37 = "Seniors need reach beyond the team."
```

## incidente-debrief.log

{{quiz:c2-incident-1}}

# What the interviewer digs for

- The first answer is the door. Four probes follow: what you gave up, what the other thought, how you measured, what you would change.
- Measure: metric chosen before, checkable source, equivalent period. No metric? A verifiable fact, never an invented number.
- Seniority is scope, not difficulty: how far the decision reached, the ambiguity resolved, people moved without authority.
- A real criticism that changed you beats praise. "Differently" changes how you influence, not only the outcome.

## ideia.md

```md
# The first answer is only the door
1. What did you give up? Tests honesty about the trade-off.
2. What did the other person think? Tests self-awareness.
3. How did you measure? Tests data versus impression.
4. What would you do differently? Tests maturity.
Prepare each bank story with the four answers noted.
```

```notes
4 = "For people stories, measure observable behavior. \"He thanked me\" measures politeness, not effect."
5 = "More data, sooner, is more of the same. A real change speaks to what the other side is measured on."
```

```panel
kind = "table"
title = "The four probes"
header = ["Probe", "Strong", "Trap"]
rows = [
  ["Gave up", "The price, named, and how I limited it", "\"No downside\""],
  ["Other's view", "A real criticism that changed my behavior", "\"He liked it\""],
  ["Measured", "Metric chosen before, checkable source", "A number made up on the spot"],
  ["Differently", "A concrete change in how I influence", "\"Nothing\" / \"I'd communicate better\""],
]
```

## Medida.java

```java
public class Medida {
    public static void main(String[] args) {
        int before = 11, after = 4;  // pages per week
        int fixed = 7;               // noisy alerts fixed
        int lastYear = 10;  // same weeks, last year
        int drop = before - after;
        System.out.println("drop: " + drop
            + " pages/week");
        System.out.println("explained by fixed sources: "
            + Math.min(fixed, drop) + " of " + drop);
        String season = lastYear >= before - 2
            ? " -> not a quiet season" : "";
        System.out.println("same weeks last year: "
            + lastYear + season);
        System.out.println("after-hours: 5 -> 1");
    }
}
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
9 = "Ties the drop to its cause."
11 = "Compare with an equivalent period: it rules out seasonality."
```

```python name=measure.py
before, after = 11, 4  # pages per week
fixed = 7              # noisy alerts fixed
last_year = 10         # same weeks, last year
drop = before - after
print(f"drop: {drop} pages/week")
print("explained by fixed sources:",
      f"{min(fixed, drop)} of {drop}")
season = ""
if last_year >= before - 2:
    season = " -> not a quiet season"
print(f"same weeks last year: {last_year}{season}")
print("after-hours: 5 -> 1")
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
6 = "Ties the drop to its cause."
9 = "Rules out seasonality."
```

```typescript name=measure.ts
const before = 11, after = 4; // pages per week
const fixed = 7; // noisy alerts fixed
const lastYear = 10; // same weeks, last year
const drop = before - after;
console.log(`drop: ${drop} pages/week`);
console.log("explained by fixed sources:",
  `${Math.min(fixed, drop)} of ${drop}`);
const season = lastYear >= before - 2
  ? " -> not a quiet season" : "";
console.log(`same weeks last year: ${lastYear}${season}`);
console.log("after-hours: 5 -> 1");
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
4 = "Ties the drop to its cause."
8 = "Compare with an equivalent period: it rules out seasonality."
```

```go name=measure.go
package main

import "fmt"

func main() {
	before, after := 11, 4 // pages per week
	fixed := 7             // noisy alerts fixed
	lastYear := 10         // same weeks, last year
	drop := before - after
	fmt.Println("drop:", drop, "pages/week")
	fmt.Println("explained by fixed sources:",
		min(fixed, drop), "of", drop)
	season := ""
	if lastYear >= before-2 {
		season = " -> not a quiet season"
	}
	fmt.Printf("same weeks last year: %d%s\n",
		lastYear, season)
	fmt.Println("after-hours: 5 -> 1")
}
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
12 = "Ties the drop to its cause."
14 = "Equivalent period: not seasonality."
```

```kotlin name=measure.kt
fun main() {
    val before = 11   // pages per week
    val after = 4
    val fixed = 7     // noisy alerts fixed
    val lastYear = 10 // same weeks, last year
    val drop = before - after
    println("drop: $drop pages/week")
    println("explained by fixed sources: " +
        "${minOf(fixed, drop)} of $drop")
    val season =
        if (lastYear >= before - 2) " -> not a quiet season" else ""
    println("same weeks last year: $lastYear$season")
    println("after-hours: 5 -> 1")
}
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
8 = "Ties the drop to its cause."
11 = "Compare with an equivalent period: it rules out seasonality."
```

```cpp name=measure.cpp
#include <algorithm>
#include <print>

int main() {
    constexpr int before = 11; // pages per week
    constexpr int after = 4;
    constexpr int fixed = 7;      // noisy alerts fixed
    constexpr int last_year = 10; // same weeks, last year
    constexpr int drop = before - after;
    std::println("drop: {} pages/week", drop);
    std::println("explained by fixed sources: {} of {}", std::min(fixed, drop), drop);
    const char* season = last_year >= before - 2 ? " -> not a quiet season" : "";
    std::println("same weeks last year: {}{}", last_year, season);
    std::println("after-hours: 5 -> 1");
}
```

```output
drop: 7 pages/week
explained by fixed sources: 7 of 7
same weeks last year: 10 -> not a quiet season
after-hours: 5 -> 1
```

```notes
11 = "Ties the drop to its cause."
12 = "Compares with an equivalent period: it rules out seasonality."
```

```panel
kind = "list"
title = "Where the number comes from"
items = [
  "The paging tool",
  "A dashboard",
  "A ticket count",
  "Chosen BEFORE you start",
]
```

## incidente-sonda.log

{{quiz:c3-incident-1}}

# Failure and disagreement

- A good failure is my own real mistake, with a consequence, owned in first person, blaming nobody, and it ends in a mechanism, not in "I learned to be more careful". A fake flaw ("I'm a perfectionist") is a red flag.
- In the order they want to hear: stop the damage first (safe rollback), confirm, then investigate; repair (re-issue) and write a blameless postmortem.
- Disagree and commit: I disagree with data while the decision is open; once made, I execute it as mine, measure the risk and write in the ADR (Architecture Decision Record) when to revisit. The story does not end in "I was right".
- Hard feedback to a peer: early, in private, about a concrete behavior, with an open question before concluding. Going to the manager first is the trap.

## ideia.md

```md
# Three scripts they expect
**Failure**: my mistake, owned, with a consequence.
It ends in a mechanism that stops the next one.
**Disagree and commit**: data while it is open.
Decided: I execute it as mine and write when to revisit.
**Feedback to a peer**: early, in private, concrete, ask first.
```

```notes
3 = "A 5% canary and a contract test against each bank sandbox: the checklist decides, not my confidence."
6 = "The cause is often overload or process, not carelessness."
```

```panel
kind = "table"
caption = "STAR + L (Learning): in a failure, the learning is the point."
header = ["Question", "They want", "Trap"]
rows = [
  ["Failure", "Own mistake, mechanism", "Fake flaw, blaming others"],
  ["Disagreement", "Data, then commit", "Fighting on, or going quiet"],
  ["Peer feedback", "Private, concrete, open question", "Manager first"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-commit.log

{{quiz:c4-incident-1}}

# Deeper: saying no, deciding without certainty, and "why here?"

- A senior says no to the deadline or the cost, never to the customer's problem, and brings alternatives with estimates ("this in 3 weeks, that in 2 months"). Risk goes in product language: trust, date, support.
- I split reversible decisions (flag, retry queue: fast, alone) from irreversible ones or not mine (switch vendor, contract: take to who decides), and reduce uncertainty with evidence meanwhile. Amazon calls this Bias for Action.
- "Why here, why now?" links my experience to that team's problem and speaks of what I seek, not what I flee, without criticizing my current job.
- Amazon publishes 16 Leadership Principles and may put a Bar Raiser from another team in the loop; other companies have less public rubrics.

## incidente-sexta.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Saying no without saying no to the customer
No to the deadline. Not to the problem.
Two options, each with an estimate.
Name what is lost and the mitigation, in product language.
Success: they reuse your argument with their boss.
```

```notes
3 = "Real-time balance in 3 weeks was the ask. Option: a 30 s cache, with a forced refresh after the user's own transaction."
4 = "Follow-up: \"what if you had said yes?\" Tell the risk as customer trust, launch date or support load, not as tech jargon."
```

```panel
kind = "list"
title = "Why here, why now"
caption = "Amazon scores by its Leadership Principles; read the company's values and pick stories that speak to them."
items = [
  "Link your experience to their problem",
  "The scope and culture you look for",
  "What you seek, not what you flee",
]
```
