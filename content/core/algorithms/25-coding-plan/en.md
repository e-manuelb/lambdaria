+++
title = "Practice plan"
npc = "Timekeeper Hiroshi"
hello = [
  "Nobody runs a half marathon by reading about running on the couch.",
  "Here you get a kata board, a stopwatch and a notebook. Moderate volume, every day.",
]
after = "A kata you can't redo in ten days isn't yours yet. Back to the board."

[techniques.review-at-3-and-10]
name = "Redo at 3 and 10 days"
desc = "Every solved problem comes back from scratch, timed, 3 and 10 days later; if it doesn't come out, it goes back in the queue."

[techniques.time-limit-then-help]
name = "Time limit, then \"with help\""
desc = "Past 15, 25 or 40 minutes: read the solution, rewrite it from scratch without looking and mark it solved with help."

[techniques.due-before-new]
name = "Due reviews before new ones"
desc = "Overdue reviews come before a new problem; a week that didn't close delays the plan, it doesn't double the next one."
+++

# One problem, one stopwatch

- I practice with a time limit: 15 minutes on an easy one, 25 on a medium, 40 on a hard. These are practice numbers.
- No idea after ~10 minutes, I read only the category or a hint, never the solution.
- At the limit, I read, understand, close it and rewrite it from scratch. I mark "with help", not "solved".
- I close with the complexity, one edge case and the trick in one line.

## ideia.md

```md
# The loop of one problem
- Before: I repeat the problem statement in English, out loud, with the questions and a small example.
- In 5 to 8 min: the brute force in one sentence, then the pattern.
- ~10 min with no idea: I read only the category or a hint.
- At the limit: I read the solution, understand it, close it and rewrite it without looking. I mark **with help**.
- After: complexity, edge case and the trick in one line, e.g.: "prefix − k in the map, {0: 1}".
```

```notes
1 = "The times are a practice heuristic. Check the format of your role with the recruiter."
5 = "On-call rule: stuck at the deadline, escalate. Don't go silent for 2 h."
```

```panel
kind = "flow"
title = "A 25-min medium"
steps = [
  "0–3",
  "3–8",
  "8–20",
  "20–25",
]
```

## incidente-caderno.log

{{quiz:c1-incident-1}}

# Redo from scratch at 3 and 10 days

- Rereading feels like mastery. Redoing from scratch after forgetting a little is what makes it stick.
- Every problem comes back at 3 days and again at 10, timed and without looking at the note.
- It didn't come out: I mark review, it is due today and the cycle starts over.
- A due review comes before a new problem.

## ideia.md

```md
# Retrieving is not rereading
- Rereading the solution fools you: it feels familiar, but you didn't produce it.
- I redo it from scratch at 3 days and again at 10, without looking at the note.
- Clean both times? The pattern is mine.
- It didn't come out: I mark **review**. It is due today, and the cycle starts over.
- A due review comes before a new problem.
```

```notes
3 = "3 and 10 are a heuristic. The basis is that spaced review retains more than massed study."
4 = "Reviews arrive mixed from earlier weeks. That is where you practice recognizing the pattern without knowing the topic, as in the interview."
```

```panel
kind = "flow"
title = "The cycle of a problem"
caption = "Branch: it didn't come out, I mark review, due today. Redone? Starts again from zero, from the day you redid it."
steps = [
  "solved",
  "redone",
  "redone",
  "pattern consolidated",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# The plan fits in the week

- Each new problem generates two reviews: in steady state, 9 new ones become 27 sessions in the week.
- At ~40 min per new problem and ~15 per review, the core of 78 in 10 weeks takes ~10 h per week.
- A week that didn't close delays the plan by one week. I don't double the next one.

## ideia.md

```md
# The week's math
- In steady state, from the 3rd week on, the 10-day reviews are already arriving.
- The week has the new problems plus double that in reviews: 9 new ones become 27 sessions.
- ~40 min per new and ~15 per review give ~10 h: 1 h 30 on weekdays and ~3 h on the weekend.
- A week that didn't close delays the plan. I don't double the next one. The last week is review only.
```

```panel
kind = "table"
title = "The 3 plans"
caption = "Practice estimates, not measurements."
header = ["Plan", "Problems", "Weeks", "Per week", "Hours"]
rows = [
  ["Core", "78", "9 + 1", "~9 new, ~18 rev.", "~10 h"],
  ["Full", "122", "14 + 1", "~9 new, ~18 rev.", "~10 h"],
  ["Light", "78", "14 + 1", "~6 new, ~12 rev.", "~7 h"],
]
```

## Plan.java

```java
import java.util.Locale;

public class Plan {
    static final int MIN_NEW = 40;     // estimate
    static final int MIN_REVIEW = 15;  // estimate

    static void plan(String name, int problems,
                     int weeks) {
        int fresh = (problems + weeks - 1)
            / weeks;                   // per week
        int reviews = fresh * 2;       // 3 and 10 days
        int min = fresh * MIN_NEW
            + reviews * MIN_REVIEW;
        System.out.printf(Locale.US,
            "%-9s %d new + %d rev"
            + " = %.1f h/week%n", name, fresh,
            reviews, min / 60.0);
    }

    public static void main(String[] args) {
        // weeks of new problems (+1 of review)
        plan("core", 78, 9);
        plan("full", 122, 14);
        plan("light", 78, 14);
        int day = 0; // solved today
        System.out.println("reviews on days "
            + (day + 3) + " and " + (day + 10));
    }
}
```

```output
core      9 new + 18 rev = 10.5 h/week
full      9 new + 18 rev = 10.5 h/week
light     6 new + 12 rev = 7.0 h/week
reviews on days 3 and 10
```

```notes
9 = "Rounds up: 78 in 9 weeks gives 9 per week, not 8."
11 = "One review at 3 days and another at 10."
```

```python name=plan.py
from math import ceil

MIN_NEW = 40     # estimate
MIN_REVIEW = 15  # estimate


def plan(name, problems, weeks):
    fresh = ceil(problems / weeks)  # per week
    reviews = fresh * 2             # 3 and 10 days
    minutes = fresh * MIN_NEW + reviews * MIN_REVIEW
    hours = f"{minutes / 60:.1f}"
    print(f"{name:<9} {fresh} new + {reviews} rev"
          f" = {hours} h/week")


# weeks of new problems (+1 of review)
plan("core", 78, 9)
plan("full", 122, 14)
plan("light", 78, 14)
day = 0  # solved today
print(f"reviews on days {day + 3} and {day + 10}")
```

```output
core      9 new + 18 rev = 10.5 h/week
full      9 new + 18 rev = 10.5 h/week
light     6 new + 12 rev = 7.0 h/week
reviews on days 3 and 10
```

```notes
8 = "Rounds up: 78 in 9 weeks gives 9 per week, not 8."
9 = "One review at 3 days and another at 10."
```

```go name=plan.go
package main

import "fmt"

const (
	minNew    = 40 // estimate
	minReview = 15 // estimate
)

func plan(name string, problems, weeks int) {
	fresh := (problems + weeks - 1) / weeks // per week
	reviews := fresh * 2                    // 3 and 10 days
	minutes := fresh*minNew + reviews*minReview
	fmt.Printf("%-9s %d new + %d rev = %.1f h/week\n",
		name, fresh, reviews, float64(minutes)/60)
}

func main() {
	// weeks of new problems (+1 of review)
	plan("core", 78, 9)
	plan("full", 122, 14)
	plan("light", 78, 14)
	day := 0 // solved today
	fmt.Println("reviews on days", day+3, "and", day+10)
}
```

```output
core      9 new + 18 rev = 10.5 h/week
full      9 new + 18 rev = 10.5 h/week
light     6 new + 12 rev = 7.0 h/week
reviews on days 3 and 10
```

```notes
11 = "Rounds up: 78 in 9 weeks gives 9 per week, not 8."
12 = "One review at 3 days and another at 10."
```

```typescript name=plan.ts
const MIN_NEW = 40; // estimate
const MIN_REVIEW = 15; // estimate

function plan(name: string, problems: number, weeks: number): void {
  const fresh = Math.ceil(problems / weeks); // per week
  const reviews = fresh * 2; // 3 and 10 days
  const minutes = fresh * MIN_NEW + reviews * MIN_REVIEW;
  console.log(
    `${name.padEnd(9)} ${fresh} new + ${reviews} rev` +
    ` = ${(minutes / 60).toFixed(1)} h/week`);
}

// weeks of new problems (+1 of review)
plan("core", 78, 9);
plan("full", 122, 14);
plan("light", 78, 14);
const day = 0; // solved today
console.log(`reviews on days ${day + 3} and ${day + 10}`);
```

```output
core      9 new + 18 rev = 10.5 h/week
full      9 new + 18 rev = 10.5 h/week
light     6 new + 12 rev = 7.0 h/week
reviews on days 3 and 10
```

```notes
5 = "`Math.ceil` rounds up: 78 in 9 weeks gives 9 per week, not 8."
6 = "One review at 3 days and another at 10."
```

```kotlin name=plan.kt
import java.util.Locale
import kotlin.math.ceil

const val MIN_NEW = 40    // estimate
const val MIN_REVIEW = 15 // estimate

fun plan(name: String, problems: Int, weeks: Int) {
    val fresh = ceil(problems / weeks.toDouble())
        .toInt()               // per week
    val reviews = fresh * 2    // 3 and 10 days
    val min = fresh * MIN_NEW + reviews * MIN_REVIEW
    val line = "%-9s %d new + %d rev = %.1f h/week"
    println(line.format(Locale.US,
        name, fresh, reviews, min / 60.0))
}

fun main() {
    // weeks of new problems (+1 of review)
    plan("core", 78, 9)
    plan("full", 122, 14)
    plan("light", 78, 14)
    val day = 0 // solved today
    println("reviews on days ${day + 3} and ${day + 10}")
}
```

```output
core      9 new + 18 rev = 10.5 h/week
full      9 new + 18 rev = 10.5 h/week
light     6 new + 12 rev = 7.0 h/week
reviews on days 3 and 10
```

```notes
8 = "`ceil` rounds up: 78 in 9 weeks gives 9 per week, not 8."
10 = "One review at 3 days and another at 10."
```

## incidente-semana.log

{{quiz:c3-incident-1}}

# Mock interview and final weeks

- Solving and narrating in English are separate skills. I record one session a week and cut the silences.
- From the middle of the plan on, one mock interview a week: two unseen problems in 35 minutes.
- In the final weeks I swap part of the new problems for the target company's list, to learn the style, not to memorize.

## ideia.md

```md
# Speaking is practiced too
- I record one session a week. Listening back, I cut long silences and the "hmm"s.
- From the middle of the plan on: one mock interview a week, two unseen problems in 35 min, with someone watching. In the last two weeks, two.
- Meta's official guide describes this format for the tech screen. I confirm my role's format with the recruiter.
- In the final weeks I swap part of the new problems for the target company's list.
```

```notes
2 = "The interviewer scores the reasoning they hear. Thinking in silence, even on the right track, doesn't show."
3 = "The interview problem rarely comes identical to the one on the list."
5 = "Premium problem? Practice the pattern on the free equivalent, e.g.: Car Pooling instead of Meeting Rooms II."
```

```panel
kind = "flow"
title = "35-min mock interview"
steps = [
  "0–16",
  "16–18",
  "18–33",
  "33–35",
]
```

## incidente-mock.txt

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- A problem I've already seen: I say so right away and offer to explain my reasoning or switch.
- Five minutes left and incomplete code: I describe what's missing, test the main function and state the complexity.
- With two problems: few questions, the optimal solution straight away if I recognize it, and ~15 minutes for the second.

## ideia.md

```md
# The moment of truth
- I've seen the problem: I say so right away, naturally. Faking it shows, because I reach the optimal too fast.
- Five minutes and incomplete code: one sentence on what's missing, a test of the main function, complexity.
- Two problems: 1 or 2 questions, the optimal straight away if I recognize it, I ask to code and keep ~15 min.
- I know where my code breaks: "abba" and the empty string in the window, intervals that touch.
```

```notes
3 = "Tested core logic is worth more than a helper written in a rush."
5 = "Touching (9 to 10 and 10 to 11) is the edge case to ask about. It usually counts as compatible (start ≥ previous end), but confirm and state the assumption."
```

```panel
kind = "table"
title = "Situation and phrase"
header = ["Situation", "Phrase to say"]
rows = [
  ["I've seen the problem", "Yes, I've practiced something very similar... happy to walk through my reasoning anyway, or take a different problem."],
  ["Long silence", "Let me think out loud. The brute force is quadratic; I'm trying to see if a hash map removes the inner loop."],
  ["5 min left", "I'll describe what remains... then test the main function on the example and state the complexity."],
]
```

## rodada-dupla.txt

{{quiz:c5-incident-1}}
