+++
title = "Technical English for interviews"
npc = "Fiona MacLeod"
hello = [
  "Second floor, language room! Don't worry about your accent. Mine is Scottish.",
  "What worries me is silence, and words that mean the opposite.",
]
after = "Lovely. Clear beats perfect, every single time."

[techniques.think-out-loud]
name = "Think out loud"
desc = "Announce the next step with a ready phrase instead of going silent."

[techniques.check-false-friends]
name = "Check the false friend"
desc = "Say \"currently\", \"sometimes\", \"plan to\", not \"actually\", \"eventually\", \"pretend\"."

[techniques.ask-to-rephrase]
name = "Ask to rephrase"
desc = "\"Sorry, could you rephrase that?\" costs seconds; a wrong answer costs the round."
+++

# Fill the silence with signposts

- The interviewer only grades what they hear: silence looks like being lost.
- I keep one ready phrase per stage: clarify, propose, trade-off, ask for a minute, admit I don't know, ask for a hint, wrap up.
- When I don't know, I mark the guess as a guess and say how I'd find out, never invent with confidence.
- Before coding I announce the route: first assumptions, then brute force and the bottleneck, then code and test.

## ideia.md

```md
# Be the GPS, not the silence
A GPS (Global Positioning System) announces each turn and says "recalculating" out loud.
The interviewer only grades what they hear.
One phrase per stage, said out loud many times.
Filler words (basically, like, you know) → a short pause or a signpost: "So the next step is…"
Don't know? "I'm not sure, but my best guess is… because…"
```

```notes
4 = "Two common slips in these sentences: English adjectives never take a plural (\"expensives\"), and it is \"depend on\", not \"depend of\"."
5 = "Filler words work like \"tipo\" and \"né\": a few sound fluent, too many distract."
```

```panel
kind = "table"
title = "One phrase per stage"
caption = "The page's Train mode drills the other phrases."
header = ["Stage", "Say"]
rows = [
  ["Clarify", "Just to make sure I understand: … right?"],
  ["Propose", "Let me start with a brute-force approach, and then we can optimize."],
  ["Trade-off", "The trade-off here is memory for speed."],
  ["Need a minute", "Let me think out loud for a second."],
  ["Don't know", "I haven't worked with that directly, but here's how I'd reason about it."],
  ["Stuck", "I'm a bit stuck on X. Could you give me a hint?"],
  ["Wrap up", "To summarize: O(n) time, O(n) extra space. Anything you'd like me to go deeper on?"],
]
```

## incidente-silencio.txt

{{quiz:c1-incident-1}}

## armadilha.txt

{{quiz:c1-trap-1}}

# False friends flip the meaning

- A grammar slip gets ignored; a false friend gets taken literally.
- "Actually" corrects someone; for "atualmente" I say "currently".
- "Eventually" means "in the end", as in eventual consistency; for frequency I say "sometimes" or "occasionally".
- Pretend is "fingir": I say "plan to". Uncountable nouns take no -s: feedback, information, software.

## ideia.md

```md
# A "PUSH" door you pull
A grammar slip gets ignored; a false friend gets taken literally.
actually = in fact (currently = "atualmente")
eventually = in the end (sometimes / occasionally = "às vezes")
Brazilianisms don't fail you, but they add up: "make a question", "depends of", "feedbacks".
```

```notes
4 = "In system design \"eventual consistency\" is core vocabulary, so this mistake costs most exactly there."
```

```panel
kind = "table"
title = "Said → heard → say instead"
header = ["Said", "Heard", "Say instead"]
rows = [
  ["actually", "a correction", "currently"],
  ["pretend", "to fake", "plan to"],
  ["realize", "to notice (perceber)", "deliver, carry out"],
  ["assist", "to help", "attend"],
  ["sensible", "reasonable", "sensitive (data)"],
  ["doubt", "to distrust", "question"],
  ["discussion", "a neutral talk; a fight is an \"argument\"", "discussion"],
  ["push back", "to object; \"push the release back\" = postpone", "push back"],
]
```

## incidente-eventually.txt

{{quiz:c2-incident-1}}

## armadilha.java

{{quiz:c2-trap-1}}

# Say it so they recognize it

- My accent never fails me; a technical word the listener doesn't recognize does: cache is "kash", queue sounds like the letter Q, schema is "SKEE-muh".
- I read code by intent, not symbol by symbol: nums[i] is "nums of i", map.get(x) is "map dot get of x".
- O(n log n) is "O of n log n", O(1) is "constant time"; 1.5 TB is "one point five terabytes", never "comma".

## ideia.md

```md
# A "pingado" in Lisbon
Accent is fine. A word they don't recognize costs half a second, and it adds up.
Read code by intent, not by symbol.
Numbers: decimal POINT, p99 is "p ninety-nine", 10k RPS (Requests Per Second) is "ten K R-P-S".
```

```panel
kind = "table"
title = "Sounds like"
caption = "SQL = Structured Query Language. Check any term you only know in writing on Cambridge Dictionary or YouGlish."
header = ["Term", "Sounds like", "Common mistake"]
rows = [
  ["cache", "késh", "\"cachê\""],
  ["queue", "kiú", "\"kuê\""],
  ["schema", "SKÍ-mã", "\"xema\""],
  ["suite", "suít", "\"suíte\""],
  ["Nginx", "engine x", "\"enginks\""],
  ["SQL", "S-Q-L, or \"sequel\"", "\"esse-quê-éle\""],
  ["PostgreSQL", "post-gres-kiú-él", "\"postgre-es-que-éle\""],
  ["throughput", "THRÚ-put", "\"trôu-put\""],
  ["integer", "ÍN-ti-djer", "\"in-TÉ-guer\""],
  ["deprecate", "DÉ-pre-queit", "\"de-pre-CA-te\""],
]
```

## TwoSum.java

```java
import java.util.*;

public class TwoSum {
    static int[] twoSum(int[] nums, int target) {
        Map<Integer, Integer> map = new HashMap<>();
        for (int i = 0; i < nums.length; i++) {
            if (map.containsKey(target - nums[i]))
                return new int[] {
                    map.get(target - nums[i]), i };
            map.put(nums[i], i);
        }
        return new int[0];
    }

    public static void main(String[] args) {
        System.out.println(Arrays.toString(
            twoSum(new int[] {2, 7, 11, 15}, 9)));
    }
}
```

```output
[0, 1]
```

```notes
6 = "Say: \"for i from zero to nums dot length\"."
7 = "Say: \"if map dot containsKey, open paren, target minus nums of i, close paren\"."
10 = "Say: \"otherwise, map dot put, nums of i, i\"."
```

```typescript name=two-sum-aloud.ts
function twoSum(nums: number[], target: number): number[] {
  const seen = new Map<number, number>();
  for (let i = 0; i < nums.length; i++) {
    const j = seen.get(target - nums[i]);
    if (j !== undefined) return [j, i];
    seen.set(nums[i], i);
  }
  return [];
}

console.log(twoSum([2, 7, 11, 15], 9));
```

```output
[ 0, 1 ]
```

```notes
3 = "Say: \"for i from zero to nums dot length\"."
4 = "Say: \"j equals seen dot get of target minus nums of i\"."
6 = "Say: \"otherwise, seen dot set, nums of i, i\"."
```

```python name=two_sum.py
def two_sum(nums, target):
    seen = {}
    for i, x in enumerate(nums):
        if target - x in seen:
            return [seen[target - x], i]
        seen[x] = i
    return []


print(two_sum([2, 7, 11, 15], 9))
```

```output
[0, 1]
```

```notes
3 = "Say: \"for i and x in enumerate nums\"."
4 = "Say: \"if target minus x is in seen\"."
6 = "Say: \"otherwise, seen of x equals i\"."
```

```go name=two_sum_aloud.go
package main

import "fmt"

func twoSum(nums []int, target int) []int {
	m := map[int]int{}
	for i := 0; i < len(nums); i++ {
		if j, ok := m[target-nums[i]]; ok {
			return []int{j, i}
		}
		m[nums[i]] = i
	}
	return nil
}

func main() {
	fmt.Println(twoSum([]int{2, 7, 11, 15}, 9))
}
```

```output
[0 1]
```

```notes
7 = "Say: \"for i from zero to len of nums\"."
8 = "Say: \"if j and ok come from m at target minus nums at i, and ok is true\"."
11 = "Say: \"otherwise, m at nums at i equals i\"."
```

```kotlin name=two_sum_aloud.kt
fun twoSum(nums: IntArray, target: Int): IntArray {
    val map = mutableMapOf<Int, Int>()
    for (i in nums.indices) {
        if (target - nums[i] in map)
            return intArrayOf(
                map.getValue(target - nums[i]), i)
        map[nums[i]] = i
    }
    return intArrayOf()
}

fun main() {
    println(twoSum(intArrayOf(2, 7, 11, 15), 9).contentToString())
}
```

```output
[0, 1]
```

```notes
3 = "Say: \"for i in nums dot indices\"."
4 = "Say: \"if target minus nums of i is in map\"."
7 = "Say: \"otherwise, map at nums of i equals i\"."
```

```cpp name=two_sum_aloud.cpp
#include <print>
#include <unordered_map>
#include <vector>

std::vector<int> two_sum(const std::vector<int>& nums, int target) {
    std::unordered_map<int, int> map;
    for (int i = 0; i < std::ssize(nums); ++i) {
        if (map.contains(target - nums[i])) {
            return {map.at(target - nums[i]), i};
        }
        map[nums[i]] = i;
    }
    return {};
}

int main() { std::println("{}", two_sum({2, 7, 11, 15}, 9)); }
```

```output
[0, 1]
```

```notes
7 = "Say: \"for i from zero to the size of nums\"."
8 = "Say: \"if map dot contains, open paren, target minus nums of i, close paren\"."
11 = "Say: \"otherwise, map of nums of i equals i\"."
```

```panel
kind = "table"
title = "Symbol → said"
header = ["Symbol", "Said"]
rows = [
  [".", "dot"],
  ["( )", "open / close paren"],
  ["[ ]", "square brackets"],
  ["{ }", "curly braces"],
  ["==", "equals equals"],
  ["!=", "not equals, or bang equals"],
  ["->", "arrow"],
  [";", "semicolon"],
]
```

```panel
kind = "text"
title = "Complexity, out loud"
lines = [
  "\"O of n time, O of n extra space for the hash map.\"",
]
```

## incidente-tela.txt

{{quiz:c3-incident-1}}

# Check, then push back

- If I didn't catch the question, I ask: "Sorry, could you rephrase that?" It costs seconds; answering the wrong question costs the round.
- I confirm loaded words: "When you say consistent, do you mean strongly consistent?"
- To disagree I agree with the right part, name one concern and ask the question that decides it.
- When new data arrives, changing my mind is a plus if I say why: "That changes things. Given that, I'd…"

## ideia.md

```md
Missed it? "Sorry, could you rephrase that? I want to make sure I got it right."
Confirm loaded words: consistent, real-time, scale.
Agreeing with everything counts against you; "No, that's wrong" sounds aggressive.
The middle path: agree with the right part, name the concern, ask the deciding question.
New fact? Change your mind and say why.
```

```notes
1 = "On the page, a Scottish accent made the candidate answer a different question."
2 = "For a non-technical listener, say what the user sees and gets in exchange."
```

```panel
kind = "flow"
title = "Hedged disagreement"
steps = [
  "That could work at today's volume",
  ["One concern I have is…", "or \"I'd lean towards…\" / \"Have we considered…?\""],
  ["Could I check one thing first: …?", "the question that decides"],
  ["That changes things. Given that, I'd…", "when the new data arrives"],
]
```

## incidente-postgres.txt

{{quiz:c4-incident-1}}

## armadilha.txt

{{quiz:c4-trap-1}}

# Deeper: open, close and negotiate

- "Tell me about yourself" is a 60 to 90 second pitch: who I am, one result with a number, what I'm looking for, never my résumé in order.
- "Any questions for us?" is still graded: I bring three, about the week, how decisions are made and what success looks like in six months.
- On an offer call: thank them, give a number backed by level and market data, then ask about flexibility; never say OK on the spot or bluff a competing offer.

## ideia.md

```md
Pitch = role + years + domain + stack, one result with a number, what you want next.
Write it, cut it, rehearse it out loud until you don't read it.
Three questions ready: the week, the decisions, the first six months.
Offer: thanks → number with a reason → a question, not a demand.
```

```panel
kind = "list"
title = "The page's model pitch, in 3 parts"
items = [
  "Who: 5 years, payments, main language and framework",
  "Result: a few million transactions a day, led boleto issuance out of the monolith",
  "Next: a senior role with a larger scope across teams",
]
```

## armadilha.txt

{{quiz:c5-trap-1}}

## incidente-oferta.txt

{{quiz:c5-incident-1}}
