+++
title = "Arrays and hash: prefix, window and count"
npc = "Sensei Akemi of the Scoreboard"
hello = [
  "Welcome to the tatami. I write down every strike on the scoreboard, one by one.",
  "Question of the day: how many consecutive subarrays add up to 7, with negative hits in the middle?",
]
after = "A running scoreboard and a map: never again a loop inside another."

[techniques.prefix-sum-zero-seed]
name = "Prefix with {0: 1}"
desc = "A running sum and a map prefix → times seen that starts at {0: 1}: counts subarrays that sum to k even with negatives."

[techniques.count-as-key]
name = "Count as key"
desc = "Anagrams land in the same group when the map key is the count of the 26 letters."

[techniques.window-start-never-moves-back]
name = "Window start never moves back"
desc = "When you find a repeat, only jump the start if it is inside the current window."
+++

# The map that remembers

- "Seen it?" is a set; "how many times?" is a map from key to count. An O(1) lookup replaces the loop.
- Anagrams: the key is the count of the 26 letters (in Java, as a String, not int[]).
- Small alphabet: an array of 26 counters; Unicode: a map.
- Java: compare Integer counts with equals, not ==.

## ideia.md

```md
# The map that remembers
- **"Seen it?"** is a set: one O(1) lookup in place of the inner loop.
- **"How many times?"** is a map from key to count (Java: `merge`).
- A count can be the key: anagrams share it, so they group together.
- Small, known alphabet? `int[26]`, or `int[128]` for **ASCII** (American Standard Code for Information Interchange).
```

```notes
3 = "Java: == compares Integer references, reused only from -128 to 127. Use equals."
```

```panel
kind = "table"
title = "How to recognize the pattern"
caption = "This is the master's map: each chapter opens one row."
header = ["The problem says", "Think", "Why"]
rows = [
  ["already seen, duplicate, pair that sums", "HashSet / HashMap", "swaps the inner loop for an O(1) lookup"],
  ["group, anagrams", "count as key", "anagrams have the same counts"],
  ["subarray sum k, with negatives", "prefix + HashMap", "the window breaks (ch. 2)"],
  ["sorted, pair or triple that sums", "two pointers", "the order says who moves (ch. 4)"],
  ["longest subarray such that...", "variable window", "shrinking helps (ch. 3)"],
  ["every subarray of size k", "fixed window", "add who enters, subtract who leaves"],
  ["product of all except me", "ready-made prefix and suffix", "each query becomes O(1)"],
]
```

## Anagrams.java

```java
import java.util.*;

public class Anagrams {
    static List<List<String>> group(String[] ws) {
        var groups = new LinkedHashMap<String,
            List<String>>();
        for (String w : ws) {
            int[] counts = new int[26];
            for (char c : w.toCharArray())
                counts[c - 'a']++;
            groups.computeIfAbsent(
                Arrays.toString(counts),
                k -> new ArrayList<>()).add(w);
        }
        return new ArrayList<>(groups.values());
    }

    public static void main(String[] args) {
        System.out.println(group(new String[] {
            "eat", "tea", "tan", "ate", "nat", "bat"}));
        var m = new HashMap<int[], String>();
        m.put(new int[] {1, 0}, "a");
        System.out.println(m.get(new int[] {1, 0}));
    }
}
```

```output
[[eat, tea, ate], [tan, nat], [bat]]
null
```

```notes
10 = "The index is the count: no hash, no boxing."
23 = "int[] as a key does not work: an array does not override equals/hashCode."
```

```rust name=anagrams.rs
use std::collections::HashMap;

fn group(ws: &[&str]) -> Vec<Vec<String>> {
    let mut index: HashMap<[u8; 26], usize> = HashMap::new();
    let mut groups: Vec<Vec<String>> = Vec::new();
    for w in ws {
        let mut counts = [0u8; 26];
        for b in w.bytes() {
            counts[(b - b'a') as usize] += 1;
        }
        let at = *index.entry(counts).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[at].push(w.to_string());
    }
    groups
}

fn main() {
    println!("{:?}", group(&["eat", "tea", "tan", "ate", "nat", "bat"]));
    let mut m: HashMap<[i32; 2], &str> = HashMap::new();
    m.insert([1, 0], "a");
    println!("{:?}", m.get(&[1, 0]));
}
```

```output
[["eat", "tea", "ate"], ["tan", "nat"], ["bat"]]
Some("a")
```

```notes
9 = "The index is the count: no hash, no boxing."
24 = "In Rust an array is a value: `[i32; 2]` is a key as is."
```

```python name=anagrams.py
from collections import defaultdict


def group(words):
    groups = defaultdict(list)
    for w in words:
        counts = [0] * 26
        for c in w:
            counts[ord(c) - ord("a")] += 1
        groups[tuple(counts)].append(w)
    return list(groups.values())


print(group(["eat", "tea", "tan", "ate", "nat", "bat"]))
try:
    {[1, 0]: "a"}
except TypeError:
    print("TypeError: a list cannot be a key")
```

```output
[['eat', 'tea', 'ate'], ['tan', 'nat'], ['bat']]
TypeError: a list cannot be a key
```

```notes
10 = "A tuple is immutable and hashes by content: equal counts fall in the same group."
16 = "A list is mutable and has no hash: as a key it raises `TypeError` right away."
```

```go name=anagrams.go
package main

import "fmt"

func group(words []string) [][]string {
	index := map[[26]int]int{}
	var groups [][]string
	for _, w := range words {
		var counts [26]int
		for _, c := range w {
			counts[c-'a']++
		}
		at, seen := index[counts]
		if !seen {
			at = len(groups)
			index[counts] = at
			groups = append(groups, nil)
		}
		groups[at] = append(groups[at], w)
	}
	return groups
}

func main() {
	fmt.Println(group([]string{"eat", "tea", "tan", "ate", "nat", "bat"}))
	m := map[[2]int]string{{1, 0}: "a"}
	fmt.Println(m[[2]int{1, 0}])
}
```

```output
[[eat tea ate] [tan nat] [bat]]
a
```

```notes
11 = "The index is the count: no hash."
27 = "`[2]int` is a valid key; a slice `[]int` is not."
```

```typescript name=anagrams.ts
function group(words: string[]): string[][] {
  const groups = new Map<string, string[]>();
  for (const w of words) {
    const counts = new Array<number>(26).fill(0);
    for (const c of w) counts[c.charCodeAt(0) - 97] += 1;
    const key = counts.join(",");
    const members = groups.get(key);
    if (members) members.push(w);
    else groups.set(key, [w]);
  }
  return [...groups.values()];
}

console.log(group(["eat", "tea", "tan", "ate", "nat", "bat"]));
const m = new Map<number[], string>([[[1, 0], "a"]]);
console.log(m.get([1, 0]));
```

```output
[ [ 'eat', 'tea', 'ate' ], [ 'tan', 'nat' ], [ 'bat' ] ]
undefined
```

```notes
5 = "Index: the letter."
16 = "Array key: compared by reference."
```

```kotlin name=anagrams.kt
fun group(words: List<String>): List<List<String>> =
    words.groupBy { w ->
        val counts = IntArray(26)
        for (c in w) counts[c - 'a']++
        counts.contentToString()
    }.values.toList()

fun main() {
    println(group(listOf(
        "eat", "tea", "tan", "ate", "nat", "bat")))
    val m = hashMapOf(intArrayOf(1, 0) to "a")
    println(m[intArrayOf(1, 0)])
}
```

```output
[[eat, tea, ate], [tan, nat], [bat]]
null
```

```notes
4 = "The index is the count: no boxing."
12 = "An array as key fails: IntArray compares identity."
```

```ruby name=anagrams.rb
def group(words)
  words.group_by do |word|
    counts = Array.new(26, 0)
    word.each_char { counts[it.ord - "a".ord] += 1 }
    counts
  end.values
end

p group(%w[eat tea tan ate nat bat])

index = { [1, 0] => "a" }
p index[[1, 0]]
```

```output
[["eat", "tea", "ate"], ["tan", "nat"], ["bat"]]
"a"
```

```notes
4 = "The index is the letter's position in the alphabet."
12 = "Arrays hash by content: another [1, 0] matches."
```

```csharp name=Anagrams.cs
var words = new[] { "eat", "tea", "tan",
    "ate", "nat", "bat" };
var groups = Group(words)
    .Select(g => $"[{string.Join(", ", g)}]");
Console.WriteLine($"[{string.Join(", ", groups)}]");

var map = new Dictionary<int[], string>();
map[[1, 0]] = "a";
Console.WriteLine(map.ContainsKey([1, 0]));

static List<List<string>> Group(string[] ws)
{
    var groups =
        new OrderedDictionary<string, List<string>>();
    foreach (var w in ws)
    {
        var counts = new int[26];
        foreach (var c in w)
            counts[c - 'a']++;
        var key = string.Join(",", counts);
        if (!groups.TryGetValue(key, out var g))
            groups[key] = g = [];
        g.Add(w);
    }
    return [.. groups.Values];
}
```

```output
[[eat, tea, ate], [tan, nat], [bat]]
False
```

```notes
8 = "int[] does not work as a key: an array compares by reference, so an equal array is not found."
14 = "Keeps insertion order; Dictionary guarantees none."
19 = "The index is the count: no hash, no boxing."
```

```panel
kind = "table"
title = "Counting letters"
header = ["Structure", "When", "Hidden cost"]
rows = [
  ["`int[26]`", "lowercase only", "none: side-by-side counters; comparing two is O(26)"],
  ["`int[128]`", "ASCII", "same, with more space"],
  ["hash map", "Unicode, any key", "hash, heap nodes; Java boxes too"],
]
```

## incidente-contagem.log

{{quiz:c1-incident-1}}

# A subarray sum is a subtraction

- The sum of i..j is prefix[j] − prefix[i−1]: at each position I ask the map how many earlier prefixes equal prefix − k.
- The map starts with {0: 1} and I look up before I record.
- With negatives the window breaks, because shrinking can increase the sum. Prefix + map is O(n) in time and O(n) in memory with any sign.
- With 10⁵ values of up to 10⁹, the prefix overflows 32 bits: I use a 64-bit integer.

## ideia.md

```md
# A subarray sum is a subtraction
Like an odometer: the distance between stops is arrival minus departure.
If `prefix[j] − prefix[i−1] = k`, I look for `prefix − k` in the map.
The map counts prefixes and starts at `{0: 1}`. Look up before recording.
Brute force is O(n²); with the map, O(n).
```

```notes
3 = "`SUM(amount) OVER (ORDER BY date)` in **SQL** (Structured Query Language) is a prefix sum: the period's balance = today's prefix − yesterday's."
4 = "With nums = [7], k = 7: the only subarray is counted only if 0 is in the map."
```

```panel
kind = "table"
title = "Trace with nums = [1, 2, 3], k = 3"
caption = "Total 2."
header = ["i", "prefix", "looking for", "map before", "+total"]
rows = [
  ["0", "1", "-2", "{0: 1}", "0"],
  ["1", "3", "0", "{0: 1, 1: 1}", "1 (subarray 1, 2)"],
  ["2", "6", "3", "{0: 1, 1: 1, 3: 1}", "1 (subarray 3)"],
]
```

## SubarraySum.java

```java
import java.util.*;

public class SubarraySum {
    static int prefix(int[] a, int k) {
        Map<Integer, Integer> m = new HashMap<>();
        m.put(0, 1); // empty prefix
        int p = 0, total = 0;
        for (int x : a) {
            p += x;
            total += m.getOrDefault(p - k, 0);
            m.merge(p, 1, Integer::sum);
        }
        return total;
    }

    static int window(int[] a, int k) {
        int start = 0, sum = 0, total = 0;
        for (int end = 0; end < a.length; end++) {
            sum += a[end];
            while (sum > k && start <= end)
                sum -= a[start++];
            if (sum == k && start <= end) total++;
        }
        return total;
    }

    public static void main(String[] args) {
        int[] hits = {3, 4, -7, 1, 3, 3, 1, -4};
        System.out.println("prefix + map: "
            + prefix(hits, 7) + " subarrays");
        System.out.println("window:       "
            + window(hits, 7) + " subarrays");
    }
}
```

```output
prefix + map: 4 subarrays
window:       2 subarrays
```

```notes
6 = "The empty prefix."
7 = "With 10⁵ values of up to 10⁹, use long: int wraps around without warning."
10 = "Look up BEFORE recording."
20 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

```rust name=subarray_sum.rs
use std::collections::HashMap;

fn prefix(a: &[i32], k: i64) -> usize {
    let mut m: HashMap<i64, usize> = HashMap::new();
    m.insert(0, 1); // empty prefix
    let (mut p, mut total) = (0i64, 0);
    for &x in a {
        p += x as i64;
        total += m.get(&(p - k)).copied().unwrap_or(0);
        *m.entry(p).or_insert(0) += 1;
    }
    total
}

fn window(a: &[i32], k: i64) -> usize {
    let (mut start, mut sum, mut total) = (0, 0i64, 0);
    for end in 0..a.len() {
        sum += a[end] as i64;
        while sum > k && start <= end {
            sum -= a[start] as i64;
            start += 1;
        }
        if sum == k && start <= end {
            total += 1;
        }
    }
    total
}

fn main() {
    let hits = [3, 4, -7, 1, 3, 3, 1, -4];
    println!("prefix + map: {} subarrays", prefix(&hits, 7));
    println!("window:       {} subarrays", window(&hits, 7));
}
```

```output
prefix + map: 4 subarrays
window:       2 subarrays
```

```notes
5 = "The empty prefix."
8 = "With 10⁵ values of up to 10⁹, use `i64`: `i32` panics in debug and wraps in release."
9 = "Look up BEFORE recording."
19 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

```python name=subarray_sum.py
from collections import Counter


def prefix(a, k):
    seen = Counter({0: 1})  # empty prefix
    p = total = 0
    for x in a:
        p += x
        total += seen[p - k]
        seen[p] += 1
    return total


def window(a, k):
    start = running = total = 0
    for end, x in enumerate(a):
        running += x
        while running > k and start <= end:
            running -= a[start]
            start += 1
        if running == k and start <= end:
            total += 1
    return total


hits = [3, 4, -7, 1, 3, 3, 1, -4]
print(f"prefix + map: {prefix(hits, 7)} subarrays")
print(f"window:       {window(hits, 7)} subarrays")
```

```output
prefix + map: 4 subarrays
window:       2 subarrays
```

```notes
5 = "`Counter` answers 0 for a missing key; `{0: 1}` is the empty prefix."
9 = "Look up BEFORE recording. Python's `int` does not overflow."
18 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

```go name=subarray_sum.go
package main

import "fmt"

func prefix(a []int, k int) int {
	seen := map[int]int{0: 1} // empty prefix
	p, total := 0, 0
	for _, x := range a {
		p += x
		total += seen[p-k]
		seen[p]++
	}
	return total
}

func window(a []int, k int) int {
	start, sum, total := 0, 0, 0
	for end, x := range a {
		sum += x
		for sum > k && start <= end {
			sum -= a[start]
			start++
		}
		if sum == k && start <= end {
			total++
		}
	}
	return total
}

func main() {
	hits := []int{3, 4, -7, 1, 3, 3, 1, -4}
	fmt.Printf("prefix + map: %d subarrays\n", prefix(hits, 7))
	fmt.Printf("window:       %d subarrays\n", window(hits, 7))
}
```

```output
prefix + map: 4 subarrays
window:       2 subarrays
```

```notes
6 = "The empty prefix."
9 = "On 32-bit machines `int` wraps: use `int64`."
10 = "Look up BEFORE recording."
20 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

```typescript name=subarray-sum.ts
function prefix(a: number[], k: number): number {
  const seen = new Map<number, number>([[0, 1]]); // empty prefix
  let p = 0;
  let total = 0;
  for (const x of a) {
    p += x;
    total += seen.get(p - k) ?? 0;
    seen.set(p, (seen.get(p) ?? 0) + 1);
  }
  return total;
}

function window(a: number[], k: number): number {
  let start = 0;
  let sum = 0;
  let total = 0;
  for (let end = 0; end < a.length; end++) {
    sum += a[end];
    while (sum > k && start <= end) sum -= a[start++];
    if (sum === k && start <= end) total++;
  }
  return total;
}

const hits = [3, 4, -7, 1, 3, 3, 1, -4];
console.log(`prefix + map: ${prefix(hits, 7)} subarrays`);
console.log(`window:       ${window(hits, 7)} subarrays`);
```

```output
prefix + map: 4 subarrays
window:       2 subarrays
```

```notes
2 = "The empty prefix."
6 = "The sum reaches at most 10¹⁴, below 2^53: no `BigInt` needed. The 32-bit limit in the summary is Java's."
7 = "Look up BEFORE recording."
19 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

```kotlin name=subarray_sum.kt
fun prefix(a: IntArray, k: Int): Int {
    val seen = hashMapOf(0 to 1) // empty prefix
    var p = 0
    var total = 0
    for (x in a) {
        p += x
        total += seen.getOrDefault(p - k, 0)
        seen[p] = seen.getOrDefault(p, 0) + 1
    }
    return total
}

fun window(a: IntArray, k: Int): Int {
    var start = 0
    var sum = 0
    var total = 0
    for (end in a.indices) {
        sum += a[end]
        while (sum > k && start <= end)
            sum -= a[start++]
        if (sum == k && start <= end) total++
    }
    return total
}

fun main() {
    val hits = intArrayOf(3, 4, -7, 1, 3, 3, 1, -4)
    println("prefix + map: ${prefix(hits, 7)} subarrays")
    println("window:       ${window(hits, 7)} subarrays")
}
```

```output
prefix + map: 4 subarrays
window:       2 subarrays
```

```notes
2 = "The empty prefix."
3 = "With 10⁵ values of up to 10⁹, use Long: Int wraps around without warning."
7 = "Look up BEFORE recording."
19 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

```ruby name=subarray_sum.rb
def prefix(nums, target)
  seen = Hash.new(0)
  seen[0] = 1 # empty prefix
  sum = total = 0
  nums.each do |x|
    sum += x
    total += seen[sum - target]
    seen[sum] += 1
  end
  total
end

def window(nums, target)
  start = sum = total = 0
  nums.each_with_index do |x, last|
    sum += x
    while sum > target && start <= last
      sum -= nums[start]
      start += 1
    end
    total += 1 if sum == target && start <= last
  end
  total
end

hits = [3, 4, -7, 1, 3, 3, 1, -4]
puts "prefix + hash: #{prefix(hits, 7)} subarrays"
puts "window:         #{window(hits, 7)} subarrays"
```

```output
prefix + hash: 4 subarrays
window:         2 subarrays
```

```notes
3 = "The empty prefix."
6 = "Integer has no fixed size: the sum does not wrap around."
7 = "Look up BEFORE recording."
17 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

```csharp name=SubarraySum.cs
int[] hits = [3, 4, -7, 1, 3, 3, 1, -4];
Console.WriteLine($"prefix + map: "
    + $"{Prefix(hits, 7)} subarrays");
Console.WriteLine($"window:       "
    + $"{Window(hits, 7)} subarrays");

static int Prefix(int[] a, int k)
{
    var seen = new Dictionary<int, int>
    {
        [0] = 1
    };
    int p = 0, total = 0;
    foreach (var x in a)
    {
        p += x;
        total += seen.GetValueOrDefault(p - k);
        seen[p] = seen.GetValueOrDefault(p) + 1;
    }
    return total;
}

static int Window(int[] a, int k)
{
    int start = 0, sum = 0, total = 0;
    for (var end = 0; end < a.Length; end++)
    {
        sum += a[end];
        while (sum > k && start <= end)
            sum -= a[start++];
        if (sum == k && start <= end)
            total++;
    }
    return total;
}
```

```output
prefix + map: 4 subarrays
window:       2 subarrays
```

```notes
11 = "The empty prefix."
13 = "With 10⁵ values of up to 10⁹, use long: by default, C# int wraps around without warning."
17 = "Look up BEFORE recording."
29 = "The premise: removing from the start lowers the sum. The −7 breaks that."
```

## incidente-conciliacao.log

{{quiz:c2-incident-1}}

# Window: the start never moves back

- In a variable window the end always advances and the start only advances when the condition breaks.
- It is only correct if the condition is monotonic: every smaller window inside a valid one is also valid.
- The while inside the for is O(n): each index enters once and leaves at most once.
- A fixed window adds who enters and subtracts who leaves.
- In "no repeats", I only jump the start if the repeat is inside the window.

## ideia.md

```md
# Window: the start never moves back
- The **end** always advances. The **start** only advances when the condition breaks.
- It works if shrinking never makes things worse: a valid window has only valid subwindows (**monotonicity**).
- Cost: I count pointer moves, I do not multiply loops. At most 2n steps.
- **Fixed window**: add who enters, subtract who leaves.
```

```notes
2 = "In \"no repeats\", the map keeps each letter's last position, and it can be from before the start. Jumping there would make the start move back."
5 = "Latency dashboard: average of the last 60 s every second. Redoing the sum is O(60) per point; the window, O(1)."
```

```panel
kind = "table"
title = "Does the window fit?"
header = ["Problem", "Fits?"]
rows = [
  ["longest subarray with no repeats", "yes"],
  ["longest subarray with at most k distinct", "yes"],
  ["sum ≤ k, positives only", "yes"],
  ["sum = k, with negatives", "no: back to ch. 2"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## NoRepeats.java

```java
import java.util.*;

public class NoRepeats {
    static int steps;

    static int longest(String s) {
        var last = new HashMap<Character, Integer>();
        int start = 0, best = 0;
        steps = 0;
        for (int end = 0; end < s.length(); end++) {
            Integer v = last.get(s.charAt(end));
            if (v != null && v >= start) {
                steps += v + 1 - start;
                start = v + 1;
            }
            last.put(s.charAt(end), end);
            best = Math.max(best, end - start + 1);
        }
        return best;
    }

    public static void main(String[] args) {
        String[] cases = {"abcabcbb", "abba", ""};
        for (String s : cases) {
            int r = longest(s);
            System.out.println("\"" + s + "\" -> " + r
                + " (n=" + s.length()
                + ", start moved " + steps + ")");
        }
    }
}
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
12 = "The trap's fix: a repeat outside the window does not move the start."
17 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```rust name=no_repeats.rs
use std::collections::HashMap;

fn longest(s: &str) -> (usize, usize) {
    let mut last: HashMap<char, usize> = HashMap::new();
    let (mut start, mut best, mut steps) = (0, 0, 0);
    for (end, c) in s.chars().enumerate() {
        if let Some(&v) = last.get(&c)
            && v >= start
        {
            steps += v + 1 - start;
            start = v + 1;
        }
        last.insert(c, end);
        best = best.max(end - start + 1);
    }
    (best, steps)
}

fn main() {
    for s in ["abcabcbb", "abba", ""] {
        let (r, steps) = longest(s);
        println!(
            "\"{s}\" -> {r} (n={}, start moved {steps})",
            s.chars().count()
        );
    }
}
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
8 = "The trap's fix: a repeat outside the window does not move the start."
14 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```python name=no_repeats.py
def longest(s):
    last = {}
    start = best = steps = 0
    for end, c in enumerate(s):
        if last.get(c, -1) >= start:
            steps += last[c] + 1 - start
            start = last[c] + 1
        last[c] = end
        best = max(best, end - start + 1)
    return best, steps


for s in ["abcabcbb", "abba", ""]:
    r, steps = longest(s)
    print(f'"{s}" -> {r} (n={len(s)}, start moved {steps})')
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
5 = "The trap's fix: the start never moves back. Here, a repeat outside the window does not move it. -1 stands for a letter never seen."
9 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```go name=no_repeats.go
package main

import (
	"fmt"
	"unicode/utf8"
)

func longest(s string) (int, int) {
	last := map[rune]int{}
	start, best, steps := 0, 0, 0
	for end, c := range []rune(s) {
		if v, ok := last[c]; ok && v >= start {
			steps += v + 1 - start
			start = v + 1
		}
		last[c] = end
		best = max(best, end-start+1)
	}
	return best, steps
}

func main() {
	for _, s := range []string{"abcabcbb", "abba", ""} {
		r, steps := longest(s)
		n := utf8.RuneCountInString(s)
		fmt.Printf("%q -> %d (n=%d, start moved %d)\n", s, r, n, steps)
	}
}
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
11 = "`[]rune(s)` counts characters: `range` on a string yields byte positions."
12 = "A repeat from before the window does not move the start."
17 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```typescript name=no-repeats.ts
function longest(s: string): [number, number] {
  const last = new Map<string, number>();
  let start = 0;
  let best = 0;
  let steps = 0;
  for (let end = 0; end < s.length; end++) {
    const v = last.get(s[end]);
    if (v !== undefined && v >= start) {
      steps += v + 1 - start;
      start = v + 1;
    }
    last.set(s[end], end);
    best = Math.max(best, end - start + 1);
  }
  return [best, steps];
}

for (const s of ["abcabcbb", "abba", ""]) {
  const [r, steps] = longest(s);
  console.log(`"${s}" -> ${r} (n=${s.length}, start moved ${steps})`);
}
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
8 = "A repeat outside the window does not move the start."
13 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```kotlin name=no_repeats.kt
var steps = 0

fun longest(s: String): Int {
    val last = HashMap<Char, Int>()
    var start = 0
    var best = 0
    steps = 0
    s.forEachIndexed { end, c ->
        val v = last[c]
        if (v != null && v >= start) {
            steps += v + 1 - start
            start = v + 1
        }
        last[c] = end
        best = maxOf(best, end - start + 1)
    }
    return best
}

fun main() {
    for (s in listOf("abcabcbb", "abba", "")) {
        val r = longest(s)
        println("\"$s\" -> $r" +
            " (n=${s.length}, start moved $steps)")
    }
}
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
10 = "The trap's fix: a repeat outside the window does not move the start."
15 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```ruby name=no_repeats.rb
def longest(text)
  last_seen = {}
  start = best = moved = 0
  text.each_char.with_index do |char, last|
    jump = [last_seen.fetch(char, -1) + 1, start].max
    moved += jump - start
    start = jump
    last_seen[char] = last
    best = [best, last - start + 1].max
  end
  [best, moved]
end

["abcabcbb", "abba", ""].each do |s|
  r, moved = longest(s)
  puts "\"#{s}\" -> #{r} (n=#{s.size}, start moved #{moved})"
end
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
5 = "With max, a repeat outside the window does not move the start."
9 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```csharp name=NoRepeats.cs
foreach (var s in new[] { "abcabcbb", "abba", "" })
{
    var (r, steps) = Longest(s);
    Console.WriteLine($"\"{s}\" -> {r} (n={s.Length}, "
        + $"start moved {steps})");
}

static (int, int) Longest(string s)
{
    var last = new Dictionary<char, int>();
    int start = 0, best = 0, steps = 0;
    for (var end = 0; end < s.Length; end++)
    {
        if (last.TryGetValue(s[end], out var v)
            && v >= start)
        {
            steps += v + 1 - start;
            start = v + 1;
        }
        last[s[end]] = end;
        best = Math.Max(best, end - start + 1);
    }
    return (best, steps);
}
```

```output
"abcabcbb" -> 3 (n=8, start moved 7)
"abba" -> 2 (n=4, start moved 2)
"" -> 0 (n=0, start moved 0)
```

```notes
15 = "The trap's fix: a repeat outside the window does not move the start."
21 = "Keeps the largest size seen. The start moved at most n times in total: that is what makes the loop O(n)."
```

```panel
kind = "text"
title = "Space"
lines = [
  "O(min(n, alphabet)). With lowercase only, an `int[26]` of last positions works (ch. 1).",
]
```

# Two pointers: the order decides who moves

- Sorted: one pointer at each end. Sum too small, the left moves; too big, the right steps back. O(n) in time and O(1) in memory.
- Proof: if the sum with the largest one left is still too small, the left one pairs with nobody.
- 3Sum is fixing one number and running two pointers on the rest: O(n²). No Set: I skip repeats after sorting.
- Hash is O(n) in time and in memory; sorting + pointers is O(n log n) with O(1) extra.

## ideia.md

```md
# Two pointers: the order decides who moves
- Works with sorted (or sortable) input and a rule that says who moves.
- One pointer at each end: sum too small, the left moves; too big, the right steps back.
- Proof: if the sum with the largest one left is still too small, the left one pairs with nobody left.
- **3Sum**: I fix one number and run two pointers on the rest. I skip repeats.
```

```notes
4 = "Say it out loud: it can't pair with anything still in range."
```

```panel
kind = "table"
title = "Alternatives"
caption = "Brute force is also the oracle for testing the optimized one with random inputs."
header = ["Approach", "Time", "Space", "Prefer when"]
rows = [
  ["HashMap / HashSet", "O(n) expected", "O(n)", "default; unsorted input"],
  ["Sort + two pointers", "O(n log n)", "O(1) extra", "tight memory or output in order"],
  ["Count vector", "O(n)", "O(alphabet)", "small, known alphabet"],
  ["Brute force", "O(n²)", "O(1)", "starting point"],
]
```

## ThreeSum.java

```java
import java.util.*;

public class ThreeSum {
    static int[] twoSorted(int[] a, int target) {
        int left = 0, right = a.length - 1;
        while (left < right) {
            int sum = a[left] + a[right];
            if (sum == target)
                return new int[] {left + 1, right + 1};
            if (sum < target) left++; else right--;
        }
        return new int[0];
    }

    static List<List<Integer>> threeSum(int[] nums) {
        int[] a = nums.clone(); // keeps the original
        Arrays.sort(a);
        var out = new ArrayList<List<Integer>>();
        for (int i = 0; i < a.length - 2; i++) {
            if (i > 0 && a[i] == a[i - 1]) continue;
            int left = i + 1, right = a.length - 1;
            while (left < right) {
                int s = a[i] + a[left] + a[right];
                if (s < 0) left++;
                else if (s > 0) right--;
                else {
                    out.add(List.of(
                        a[i], a[left], a[right]));
                    while (left < right
                        && a[left] == a[left + 1]) left++;
                    while (left < right
                        && a[right] == a[right - 1]) right--;
                    left++;
                    right--;
                }
            }
        }
        return out;
    }

    public static void main(String[] args) {
        int[] pair = {2, 7, 11, 15};
        System.out.println(Arrays.toString(
            twoSorted(pair, 9)));
        System.out.println(threeSum(
            new int[] {-1, 0, 1, 2, -1, -4}));
        int[] zeros = {0, 0, 0, 0};
        System.out.println(threeSum(zeros));
    }
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
10 = "Each step discards an index for good."
16 = "Clone before sorting: do not sort the caller's array."
20 = "Same first number, same triples."
29 = "After a hit, the two whiles skip over the repeats."
```

```rust name=three_sum.rs
use std::cmp::Ordering;

fn two_sorted(a: &[i32], target: i32) -> Vec<usize> {
    let (mut left, mut right) = (0, a.len().saturating_sub(1));
    while left < right {
        let sum = a[left] + a[right];
        if sum == target {
            return vec![left + 1, right + 1];
        }
        if sum < target {
            left += 1;
        } else {
            right -= 1;
        }
    }
    vec![]
}

fn three_sum(nums: &[i32]) -> Vec<Vec<i32>> {
    let mut a = nums.to_vec(); // keeps the original
    a.sort();
    let mut out = Vec::new();
    for i in 0..a.len().saturating_sub(2) {
        if i > 0 && a[i] == a[i - 1] {
            continue;
        }
        let (mut left, mut right) = (i + 1, a.len() - 1);
        while left < right {
            match (a[i] + a[left] + a[right]).cmp(&0) {
                Ordering::Less => left += 1,
                Ordering::Greater => right -= 1,
                Ordering::Equal => {
                    out.push(vec![a[i], a[left], a[right]]);
                    while left < right && a[left] == a[left + 1] {
                        left += 1;
                    }
                    while left < right && a[right] == a[right - 1] {
                        right -= 1;
                    }
                    left += 1;
                    right -= 1;
                }
            }
        }
    }
    out
}

fn main() {
    println!("{:?}", two_sorted(&[2, 7, 11, 15], 9));
    println!("{:?}", three_sum(&[-1, 0, 1, 2, -1, -4]));
    println!("{:?}", three_sum(&[0, 0, 0, 0]));
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
10 = "Each step discards an index for good."
20 = "Copy before sorting: a `&[i32]` cannot be sorted in place, and the compiler already protects the caller's data."
24 = "Same first number, same triples."
34 = "After a hit, the two whiles skip over the repeats."
```

```python name=three_sum.py
def two_sorted(a, target):
    left, right = 0, len(a) - 1
    while left < right:
        total = a[left] + a[right]
        if total == target:
            return [left + 1, right + 1]
        if total < target:
            left += 1
        else:
            right -= 1
    return []


def three_sum(nums):
    a = sorted(nums)  # a copy: the original stays
    out = []
    for i, first in enumerate(a):
        if i > 0 and first == a[i - 1]:
            continue
        left, right = i + 1, len(a) - 1
        while left < right:
            total = first + a[left] + a[right]
            if total < 0:
                left += 1
            elif total > 0:
                right -= 1
            else:
                out.append([first, a[left], a[right]])
                while left < right and a[left] == a[left + 1]:
                    left += 1
                while left < right and a[right] == a[right - 1]:
                    right -= 1
                left += 1
                right -= 1
    return out


print(two_sorted([2, 7, 11, 15], 9))
print(three_sum([-1, 0, 1, 2, -1, -4]))
print(three_sum([0, 0, 0, 0]))
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
15 = "`sorted` returns a new list: the caller's one is not reordered."
18 = "Same first number, same triples."
29 = "After a hit, the two whiles skip over the repeats."
```

```go name=three_sum.go
package main

import (
	"fmt"
	"slices"
)

func twoSorted(a []int, target int) []int {
	left, right := 0, len(a)-1
	for left < right {
		sum := a[left] + a[right]
		if sum == target {
			return []int{left + 1, right + 1}
		}
		if sum < target {
			left++
		} else {
			right--
		}
	}
	return nil
}

func threeSum(nums []int) [][]int {
	a := slices.Clone(nums) // keeps the original
	slices.Sort(a)
	var out [][]int
	for i := 0; i < len(a)-2; i++ {
		if i > 0 && a[i] == a[i-1] {
			continue
		}
		left, right := i+1, len(a)-1
		for left < right {
			s := a[i] + a[left] + a[right]
			switch {
			case s < 0:
				left++
			case s > 0:
				right--
			default:
				out = append(out, []int{a[i], a[left], a[right]})
				for left < right && a[left] == a[left+1] {
					left++
				}
				for left < right && a[right] == a[right-1] {
					right--
				}
				left++
				right--
			}
		}
	}
	return out
}

func main() {
	fmt.Println(twoSorted([]int{2, 7, 11, 15}, 9))
	fmt.Println(threeSum([]int{-1, 0, 1, 2, -1, -4}))
	fmt.Println(threeSum([]int{0, 0, 0, 0}))
}
```

```output
[1 2]
[[-1 -1 2] [-1 0 1]]
[[0 0 0]]
```

```notes
16 = "Each step discards an index for good."
25 = "Clone first: `slices.Sort` sorts in place, and a slice shares the caller's array."
29 = "Same first number, same triples."
42 = "After a hit, the two loops skip over the repeats."
```

```typescript name=three-sum.ts
function twoSorted(a: number[], target: number): number[] {
  let left = 0;
  let right = a.length - 1;
  while (left < right) {
    const sum = a[left] + a[right];
    if (sum === target) return [left + 1, right + 1];
    if (sum < target) left++;
    else right--;
  }
  return [];
}

function threeSum(nums: number[]): number[][] {
  const a = nums.toSorted((x, y) => x - y); // the original stays
  const out: number[][] = [];
  for (let i = 0; i < a.length - 2; i++) {
    if (i > 0 && a[i] === a[i - 1]) continue;
    let left = i + 1;
    let right = a.length - 1;
    while (left < right) {
      const s = a[i] + a[left] + a[right];
      if (s < 0) left++;
      else if (s > 0) right--;
      else {
        out.push([a[i], a[left], a[right]]);
        while (left < right && a[left] === a[left + 1]) left++;
        while (left < right && a[right] === a[right - 1]) right--;
        left++;
        right--;
      }
    }
  }
  return out;
}

console.log(twoSorted([2, 7, 11, 15], 9));
console.log(threeSum([-1, 0, 1, 2, -1, -4]));
console.log(threeSum([0, 0, 0, 0]));
```

```output
[ 1, 2 ]
[ [ -1, -1, 2 ], [ -1, 0, 1 ] ]
[ [ 0, 0, 0 ] ]
```

```notes
8 = "Each step discards an index for good."
14 = "`toSorted` returns a sorted copy: the caller's array is unchanged."
17 = "Same first number, same triples."
26 = "After a hit, the two whiles skip over the repeats."
```

```kotlin name=three_sum.kt
fun twoSorted(a: IntArray, target: Int): IntArray {
    var left = 0
    var right = a.lastIndex
    while (left < right) {
        val sum = a[left] + a[right]
        if (sum == target)
            return intArrayOf(left + 1, right + 1)
        if (sum < target) left++ else right--
    }
    return intArrayOf()
}

fun threeSum(nums: IntArray): List<List<Int>> {
    val a = nums.sortedArray() // a sorted copy
    val out = mutableListOf<List<Int>>()
    for (i in 0..a.size - 3) {
        if (i > 0 && a[i] == a[i - 1]) continue
        var left = i + 1
        var right = a.lastIndex
        while (left < right) {
            val s = a[i] + a[left] + a[right]
            if (s < 0) left++
            else if (s > 0) right--
            else {
                out.add(listOf(a[i], a[left], a[right]))
                while (left < right &&
                    a[left] == a[left + 1]) left++
                while (left < right &&
                    a[right] == a[right - 1]) right--
                left++
                right--
            }
        }
    }
    return out
}

fun main() {
    val pair = intArrayOf(2, 7, 11, 15)
    println(twoSorted(pair, 9).contentToString())
    println(threeSum(intArrayOf(-1, 0, 1, 2, -1, -4)))
    println(threeSum(IntArray(4)))
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
8 = "Each step discards an index for good."
14 = "sortedArray() returns a sorted copy: sort() would reorder the caller's array."
17 = "Same first number, same triples."
26 = "After a hit, the two whiles skip over the repeats."
```

```ruby name=three_sum.rb
def two_sorted(nums, target)
  left = 0
  right = nums.size - 1
  while left < right
    sum = nums[left] + nums[right]
    return [left + 1, right + 1] if sum == target

    sum < target ? left += 1 : right -= 1
  end
  []
end

def three_sum(nums)
  sorted = nums.sort
  (0..(sorted.size - 3)).each_with_object([]) do |i, out|
    next if i.positive? && sorted[i] == sorted[i - 1]

    pairs_for(sorted, i, out)
  end
end

def pairs_for(sorted, first, out)
  left = first + 1
  right = sorted.size - 1
  while left < right
    triple = sorted.values_at(first, left, right)
    sum = triple.sum
    out << triple if sum.zero?
    left = jump(sorted, left, 1) if sum <= 0
    right = jump(sorted, right, -1) if sum >= 0
  end
end

def jump(sorted, pos, step)
  value = sorted[pos]
  pos += step while pos.between?(0, sorted.size - 1) && sorted[pos] == value
  pos
end

p two_sorted([2, 7, 11, 15], 9)
p three_sum([-1, 0, 1, 2, -1, -4])
p three_sum([0, 0, 0, 0])
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
8 = "Each step discards an index for good."
14 = "sort returns a new array: the caller's array stays as it was."
16 = "Same first number, same triples."
29 = "jump skips the equal values: after a hit, no triple repeats."
```

```csharp name=ThreeSum.cs
int[] pair = [2, 7, 11, 15];
Console.WriteLine(Text(TwoSorted(pair, 9)));
Show([-1, 0, 1, 2, -1, -4]);
Show([0, 0, 0, 0]);

static void Show(int[] nums) =>
    Console.WriteLine($"[{string.Join(", ",
        ThreeSum(nums).Select(Text))}]");

static string Text(int[] t) =>
    $"[{string.Join(", ", t)}]";

static int[] TwoSorted(int[] a, int target)
{
    int left = 0, right = a.Length - 1;
    while (left < right)
    {
        var sum = a[left] + a[right];
        if (sum == target)
            return [left + 1, right + 1];
        if (sum < target) left++; else right--;
    }
    return [];
}

static List<int[]> ThreeSum(int[] nums)
{
    int[] a = [.. nums];
    Array.Sort(a);
    var result = new List<int[]>();
    for (var i = 0; i < a.Length - 2; i++)
    {
        if (i > 0 && a[i] == a[i - 1]) continue;
        int left = i + 1, right = a.Length - 1;
        while (left < right)
        {
            var s = a[i] + a[left] + a[right];
            if (s < 0) left++;
            else if (s > 0) right--;
            else
            {
                result.Add([a[i], a[left], a[right]]);
                while (left < right
                    && a[left] == a[left + 1]) left++;
                while (left < right
                    && a[right] == a[right - 1]) right--;
                left++;
                right--;
            }
        }
    }
    return result;
}
```

```output
[1, 2]
[[-1, -1, 2], [-1, 0, 1]]
[[0, 0, 0]]
```

```notes
21 = "Each step discards an index for good."
28 = "Copy before sorting: Array.Sort reorders the very array it gets."
33 = "Same first number, same triples."
44 = "After a hit, the two whiles skip over the repeats."
```

# Going deeper: what the interviewer digs into

- Longest subarray with sum k: the map keeps the first position (in Java, putIfAbsent) and starts at {0: -1}.
- Sum divisible by k: I count remainders and keep them non-negative, because in many languages (Java, Go) -3 % 5 is -3.
- 3Sum has no practical algorithm below O(n²): I optimize with cuts.

## ideia.md

```md
# Prefix variations
- **"How many"**: the map counts. **"Longest"**: keep the first position and measure `i − p`.
- **"Divisible by k"**: the key is the prefix's remainder, kept non-negative (in Java, `Math.floorMod`).
- Anagrams in a fixed window: an `int[26]` of what is missing and a counter of letters that don't match, O(1) per step.
- 3Sum stays at O(n²): by the **3SUM conjecture**, there is no practical algorithm below that. I optimize with cuts: skip repeats and stop when `a[i] > 0`.
```

```notes
2 = "The same prefix further on would give a shorter subarray."
```

```panel
kind = "table"
title = "What the map keeps"
header = ["Question", "Keeps", "Starts at"]
rows = [
  ["how many", "count", "{0: 1}"],
  ["longest", "first position", "{0: -1}"],
  ["divisible by k", "count of remainders", "{0: 1}"],
]
```

## Variations.java

```java
import java.util.*;

public class Variations {
    static int longestSubarray(int[] nums, int k) {
        var first = new HashMap<Long, Integer>();
        first.put(0L, -1);
        long p = 0;
        int best = 0;
        for (int i = 0; i < nums.length; i++) {
            p += nums[i];
            Integer start = first.get(p - k);
            if (start != null)
                best = Math.max(best, i - start);
            first.putIfAbsent(p, i);
        }
        return best;
    }

    static int divisible(int[] nums, int k, boolean fm) {
        var remainders = new HashMap<Integer, Integer>();
        remainders.put(0, 1);
        int p = 0, total = 0;
        for (int x : nums) {
            p = fm ? Math.floorMod(p + x, k)
                : (p + x) % k;
            total += remainders.getOrDefault(p, 0);
            remainders.merge(p, 1, Integer::sum);
        }
        return total;
    }

    public static void main(String[] args) {
        System.out.println("longest: " + longestSubarray(
            new int[] {1, -1, 5, -2, 3}, 3));
        int[] a = {4, 5, 0, -2, -3, 1};
        System.out.println("floorMod: "
            + divisible(a, 5, true));
        System.out.println("%:        "
            + divisible(a, 5, false));
    }
}
```

```output
longest: 4
floorMod: 7
%:        4
```

```notes
6 = "The empty prefix sits \"before\" index 0."
24 = "In Java, % follows the sign of the dividend: -3 % 5 gives -3, not 2. The negative remainder becomes another key: 4 instead of 7."
```

```rust name=variations.rs
use std::collections::HashMap;

fn longest_subarray(nums: &[i32], k: i64) -> isize {
    let mut first: HashMap<i64, isize> = HashMap::new();
    first.insert(0, -1);
    let (mut p, mut best) = (0i64, 0);
    for (i, &x) in nums.iter().enumerate() {
        p += x as i64;
        if let Some(&start) = first.get(&(p - k)) {
            best = best.max(i as isize - start);
        }
        first.entry(p).or_insert(i as isize);
    }
    best
}

fn divisible(nums: &[i32], k: i32, euclid: bool) -> i32 {
    let mut remainders: HashMap<i32, i32> = HashMap::new();
    remainders.insert(0, 1);
    let (mut p, mut total) = (0, 0);
    for &x in nums {
        p = if euclid { (p + x).rem_euclid(k) } else { (p + x) % k };
        total += remainders.get(&p).copied().unwrap_or(0);
        *remainders.entry(p).or_insert(0) += 1;
    }
    total
}

fn main() {
    println!("longest: {}", longest_subarray(&[1, -1, 5, -2, 3], 3));
    let a = [4, 5, 0, -2, -3, 1];
    println!("rem_euclid: {}", divisible(&a, 5, true));
    println!("%:          {}", divisible(&a, 5, false));
}
```

```output
longest: 4
rem_euclid: 7
%:          4
```

```notes
5 = "The empty prefix sits \"before\" index 0."
12 = "`or_insert` is the putIfAbsent of the entry API: the first position wins."
22 = "`%` is the remainder in Rust and follows the dividend's sign: -3 % 5 gives -3. The negative remainder becomes another key: 4 instead of 7."
```

```python name=variations.py
import math
from collections import Counter


def longest_subarray(nums, k):
    first = {0: -1}
    p = best = 0
    for i, x in enumerate(nums):
        p += x
        if p - k in first:
            best = max(best, i - first[p - k])
        first.setdefault(p, i)
    return best


def divisible(nums, k, floored):
    remainders = Counter({0: 1})
    p = total = 0
    for x in nums:
        p = (p + x) % k if floored else math.fmod(p + x, k)
        total += remainders[p]
        remainders[p] += 1
    return total


print("longest:", longest_subarray([1, -1, 5, -2, 3], 3))
a = [4, 5, 0, -2, -3, 1]
print("%:        ", divisible(a, 5, True))
print("math.fmod:", divisible(a, 5, False))
```

```output
longest: 4
%:         7
math.fmod: 4
```

```notes
6 = "The empty prefix sits \"before\" index 0."
12 = "`setdefault` writes only if the key is new: the first position wins."
20 = "Python's `%` follows the divisor: -3 % 5 is 2. `math.fmod` follows the dividend, like Java's `%`: it counts 4, not 7."
```

```go name=variations.go
package main

import "fmt"

func longestSubarray(nums []int, k int) int {
	first := map[int]int{0: -1}
	p, best := 0, 0
	for i, x := range nums {
		p += x
		if start, ok := first[p-k]; ok {
			best = max(best, i-start)
		}
		if _, ok := first[p]; !ok {
			first[p] = i
		}
	}
	return best
}

func divisible(nums []int, k int, fix bool) int {
	remainders := map[int]int{0: 1}
	p, total := 0, 0
	for _, x := range nums {
		p = (p + x) % k
		if fix && p < 0 {
			p += k
		}
		total += remainders[p]
		remainders[p]++
	}
	return total
}

func main() {
	nums := []int{1, -1, 5, -2, 3}
	fmt.Println("longest:", longestSubarray(nums, 3))
	a := []int{4, 5, 0, -2, -3, 1}
	fmt.Println("adjusted:", divisible(a, 5, true))
	fmt.Println("%:       ", divisible(a, 5, false))
}
```

```output
longest: 4
adjusted: 7
%:        4
```

```notes
6 = "The empty prefix sits \"before\" index 0."
13 = "Writes only if the key is new: the first position wins."
24 = "`%` follows the dividend's sign: -3 % 5 is -3. Unadjusted, it becomes another key: 4 instead of 7."
```

```typescript name=variations.ts
function longestSubarray(nums: number[], k: number): number {
  const first = new Map<number, number>([[0, -1]]);
  let p = 0;
  let best = 0;
  for (let i = 0; i < nums.length; i++) {
    p += nums[i];
    const start = first.get(p - k);
    if (start !== undefined) best = Math.max(best, i - start);
    if (!first.has(p)) first.set(p, i);
  }
  return best;
}

function divisible(nums: number[], k: number, adjust: boolean): number {
  const remainders = new Map<number, number>([[0, 1]]);
  let p = 0;
  let total = 0;
  for (const x of nums) {
    p = (p + x) % k;
    if (adjust && p < 0) p += k;
    total += remainders.get(p) ?? 0;
    remainders.set(p, (remainders.get(p) ?? 0) + 1);
  }
  return total;
}

console.log("longest:", longestSubarray([1, -1, 5, -2, 3], 3));
const a = [4, 5, 0, -2, -3, 1];
console.log("adjusted:", divisible(a, 5, true));
console.log("%:       ", divisible(a, 5, false));
```

```output
longest: 4
adjusted: 7
%:        4
```

```notes
2 = "The empty prefix sits \"before\" index 0."
9 = "Writes only if the key is new: the first position wins."
19 = "`%` follows the dividend's sign: -3 % 5 gives -3. Unadjusted, it is another key: 4 instead of 7."
```

```kotlin name=variations.kt
fun longestSubarray(nums: IntArray, k: Long): Int {
    val first = hashMapOf(0L to -1)
    var p = 0L
    var best = 0
    for ((i, x) in nums.withIndex()) {
        p += x
        first[p - k]?.let { best = maxOf(best, i - it) }
        first.putIfAbsent(p, i)
    }
    return best
}

fun divisible(nums: IntArray, k: Int, mod: Boolean): Int {
    val remainders = hashMapOf(0 to 1)
    var p = 0
    var total = 0
    for (x in nums) {
        p = if (mod) (p + x).mod(k) else (p + x) % k
        val before = remainders.getOrDefault(p, 0)
        total += before
        remainders[p] = before + 1
    }
    return total
}

fun main() {
    val nums = intArrayOf(1, -1, 5, -2, 3)
    println("longest: ${longestSubarray(nums, 3)}")
    val a = intArrayOf(4, 5, 0, -2, -3, 1)
    println("mod: ${divisible(a, 5, true)}")
    println("%:   ${divisible(a, 5, false)}")
}
```

```output
longest: 4
mod: 7
%:   4
```

```notes
2 = "The empty prefix sits \"before\" index 0."
18 = "% follows the sign of the dividend: -3 % 5 gives -3; mod() gives 2. With %, the negative remainder becomes another key: 4 instead of 7."
```

```ruby name=variations.rb
def longest_run(nums, target)
  first = { 0 => -1 }
  sum = best = 0
  nums.each_with_index do |x, i|
    sum += x
    start = first[sum - target]
    best = [best, i - start].max if start
    first[sum] ||= i
  end
  best
end

def divisible(nums, divisor)
  rests = Hash.new(0)
  rests[0] = 1
  rest = total = 0
  nums.each do |x|
    rest = yield(rest + x, divisor)
    total += rests[rest]
    rests[rest] += 1
  end
  total
end

puts "longest: #{longest_run([1, -1, 5, -2, 3], 3)}"
a = [4, 5, 0, -2, -3, 1]
puts "%:         #{divisible(a, 5) { |x, k| x % k }}"
puts "remainder: #{divisible(a, 5) { |x, k| x.remainder(k) }}"
```

```output
longest: 4
%:         7
remainder: 4
```

```notes
2 = "The empty prefix sits \"before\" index 0."
8 = "The same prefix further on would give a shorter subarray."
18 = "In Ruby, % follows the sign of the divisor: -3 % 5 gives 2. remainder follows the dividend: -3, another key, so the count drops from 7 to 4."
```

```csharp name=Variations.cs
Console.WriteLine("longest: "
    + Longest([1, -1, 5, -2, 3], 3));
int[] a = [4, 5, 0, -2, -3, 1];
Console.WriteLine($"mod >= 0: {Divisible(a, 5, true)}");
Console.WriteLine($"%:          {Divisible(a, 5, false)}");

static int Longest(int[] nums, int k)
{
    var first = new Dictionary<long, int> { [0] = -1 };
    long p = 0;
    var best = 0;
    for (var i = 0; i < nums.Length; i++)
    {
        p += nums[i];
        if (first.TryGetValue(p - k, out var start))
            best = Math.Max(best, i - start);
        first.TryAdd(p, i);
    }
    return best;
}

static int Divisible(int[] nums, int k, bool positive)
{
    var remainders = new Dictionary<int, int> { [0] = 1 };
    int p = 0, total = 0;
    foreach (var x in nums)
    {
        p = (p + x) % k;
        if (positive && p < 0) p += k;
        total += remainders.GetValueOrDefault(p);
        remainders[p] = remainders.GetValueOrDefault(p) + 1;
    }
    return total;
}
```

```output
longest: 4
mod >= 0: 7
%:          4
```

```notes
9 = "The empty prefix sits \"before\" index 0."
17 = "TryAdd does not replace a stored key: the first position stays."
28 = "In C#, % follows the sign of the dividend: -3 % 5 gives -3, not 2. The negative remainder becomes another key: 4 instead of 7."
```
