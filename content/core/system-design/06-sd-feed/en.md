+++
title = "News feed"
npc = "Urban Planner Abigail Praça"
hello = [
  "Welcome to the feed district. Every post is a flyer.",
  "A neighbor's flyer goes in every mailbox. The star's doesn't: it stays on the board in the square.",
]
after = "A full mailbox we empty from the bottom, never from the front."

[techniques.celebrity-hybrid-feed]
name = "Celebrity pulled on read"
desc = "Push for ordinary accounts; above the follower limit, posts are fetched on read and merged into the timeline."

[techniques.trimmed-timeline]
name = "Trimmed timeline, ids only"
desc = "The timeline keeps only the most recent ids and cuts the oldest on every insert; the body comes in hydration."

[techniques.hysteresis]
name = "Two limits to switch"
desc = "Becomes pull above 1 million and goes back to push only below 800 thousand, so the account on the line doesn't keep flipping."
+++

# Pay on write or on read

- The feed question is when the list is built: on publish (push) or when the app opens (pull).
- Push costs posts × followers; pull costs opens × followed accounts. I pay where the operation is rare.
- With 20 reads for every write, the default is push, and eventual consistency accepts a delay of seconds.

## ideia.md

```md
# Feed: when to build the list?
- The feed is the list of recent posts from the people you follow, newest to oldest.
- **Push** (fan-out on write): on publish, copy the post id into each follower's timeline.
- **Pull** (fan-out on read): on open, fetch the posts of each followed person and merge everything.
- Teacher's notice: either a copy in each student's backpack (push), or written on the board (pull).
- The requirements allow push: p99 under 200 ms on the **API** (Application Programming Interface) read and the post arriving seconds later.
```

```panel
kind = "bars"
title = "Operations per second, 200 followers on average"
caption = "200 million users a day: ~46 thousand opens/s against 2,300 posts/s."
unit = "ops/s"
items = [
  { label = "push: write", value = 460000.0, color = "acento", text = "460 thousand" },
  { label = "push: read", value = 46000.0, color = "ok", text = "46 thousand" },
  { label = "pull: write", value = 2300.0, color = "ok", text = "2.3 thousand" },
  { label = "pull: read", value = 9200000.0, color = "erro", text = "9.2 million" },
]
```

## FeedCost.java

```java
public class FeedCost {
    public static void main(String[] args) {
        long posts = 2_300;      // posts per second
        long opens = 46_000;     // feed opens/s
        long followers = 200;    // on average
        long ratio = opens / posts;

        // push: the id goes to each timeline
        long pushWrites = posts * followers;
        // pull: each open fetches each followed account
        long pullReads = opens * followers;

        System.out.println("push: " + pushWrites
            + " writes/s, " + opens
            + " reads/s");
        System.out.println("pull: " + posts
            + " writes/s, " + pullReads
            + " reads/s");
        System.out.println("reads per write: "
            + ratio + "x");
    }
}
```

```output
push: 460000 writes/s, 46000 reads/s
pull: 2300 writes/s, 9200000 reads/s
reads per write: 20x
```

```notes
6 = "Opening the feed is 20x more frequent than posting."
9 = "Push: 2,300 × 200 = 460 thousand inserts/s, on the rare side."
11 = "Pull: 46 thousand × 200 = 9.2 million lookups/s, on the frequent side."
```

```python name=feed_cost.py
posts = 2_300  # posts per second
opens = 46_000  # feed opens/s
followers = 200  # on average
ratio = opens // posts

# push: the id goes to each timeline
push_writes = posts * followers
# pull: each open fetches each followed account
pull_reads = opens * followers

print(f"push: {push_writes} writes/s, "
      f"{opens} reads/s")
print(f"pull: {posts} writes/s, "
      f"{pull_reads} reads/s")
print(f"reads per write: {ratio}x")
```

```output
push: 460000 writes/s, 46000 reads/s
pull: 2300 writes/s, 9200000 reads/s
reads per write: 20x
```

```notes
4 = "Opening the feed is 20x more frequent than posting."
7 = "Push: 2,300 × 200 = 460 thousand inserts/s, on the rare side."
9 = "Pull: 46 thousand × 200 = 9.2 million lookups/s, on the frequent side."
```

```typescript name=feed-cost.ts
const posts = 2_300; // posts per second
const opens = 46_000; // feed opens/s
const followers = 200; // on average
const ratio = Math.floor(opens / posts);

// push: the id goes to each timeline
const pushWrites = posts * followers;
// pull: each open fetches each followed account
const pullReads = opens * followers;

console.log(
  `push: ${pushWrites} writes/s, ${opens} reads/s`,
);
console.log(
  `pull: ${posts} writes/s, ${pullReads} reads/s`,
);
console.log(`reads per write: ${ratio}x`);
```

```output
push: 460000 writes/s, 46000 reads/s
pull: 2300 writes/s, 9200000 reads/s
reads per write: 20x
```

```notes
4 = "Opening the feed is 20x more frequent than posting."
7 = "Push: 2,300 × 200 = 460 thousand inserts/s, on the rare side."
9 = "Pull: 46 thousand × 200 = 9.2 million lookups/s, on the frequent side."
```

```kotlin name=feedCost.kt
fun main() {
    val posts = 2_300L // posts per second
    val opens = 46_000L // feed opens/s
    val followers = 200L // on average
    val ratio = opens / posts

    // push: the id goes to each timeline
    val pushWrites = posts * followers
    // pull: each open fetches each followed account
    val pullReads = opens * followers

    println("push: $pushWrites writes/s, " +
        "$opens reads/s")
    println("pull: $posts writes/s, " +
        "$pullReads reads/s")
    println("reads per write: ${ratio}x")
}
```

```output
push: 460000 writes/s, 46000 reads/s
pull: 2300 writes/s, 9200000 reads/s
reads per write: 20x
```

```notes
5 = "Opening the feed is 20x more frequent than posting."
8 = "Push: 2,300 × 200 = 460 thousand inserts/s, on the rare side."
10 = "Pull: 46 thousand × 200 = 9.2 million lookups/s, on the frequent side."
```

```go name=feed_cost.go
package main

import "fmt"

func main() {
	posts := 2_300   // posts per second
	opens := 46_000  // feed opens/s
	followers := 200 // on average
	ratio := opens / posts

	// push: the id goes to each timeline
	pushWrites := posts * followers
	// pull: each open fetches each followed account
	pullReads := opens * followers

	fmt.Printf("push: %d writes/s, %d reads/s\n",
		pushWrites, opens)
	fmt.Printf("pull: %d writes/s, %d reads/s\n",
		posts, pullReads)
	fmt.Printf("reads per write: %dx\n", ratio)
}
```

```output
push: 460000 writes/s, 46000 reads/s
pull: 2300 writes/s, 9200000 reads/s
reads per write: 20x
```

```notes
9 = "Opening the feed is 20x more frequent than posting."
12 = "Push: 2,300 × 200 = 460 thousand inserts/s, on the rare side."
14 = "Pull: 46 thousand × 200 = 9.2 million lookups/s, on the frequent side."
```

```ruby name=feed_cost.rb
posts = 2_300     # posts per second
opens = 46_000    # feed opens/s
followers = 200   # on average
ratio = opens / posts

# push: the id goes to each timeline
push_writes = posts * followers
# pull: each open fetches each followed account
pull_reads = opens * followers

puts "push: #{push_writes} writes/s, " \
     "#{opens} reads/s"
puts "pull: #{posts} writes/s, " \
     "#{pull_reads} reads/s"
puts "reads per write: #{ratio}x"
```

```output
push: 460000 writes/s, 46000 reads/s
pull: 2300 writes/s, 9200000 reads/s
reads per write: 20x
```

```notes
4 = "Opening the feed is 20x more frequent than posting."
7 = "Push: 2,300 × 200 = 460 thousand inserts/s, on the rare side."
9 = "Pull: 46 thousand × 200 = 9.2 million lookups/s, on the frequent side."
```

```csharp name=feed_cost.cs
long posts = 2_300;   // posts per second
long opens = 46_000;  // feed opens/s
long followers = 200; // on average
var ratio = opens / posts;

// push: the id goes to each timeline
var pushWrites = posts * followers;
// pull: each open fetches each followed account
var pullReads = opens * followers;

Console.WriteLine($"push: {pushWrites} writes/s, "
    + $"{opens} reads/s");
Console.WriteLine($"pull: {posts} writes/s, "
    + $"{pullReads} reads/s");
Console.WriteLine($"reads per write: {ratio}x");
```

```output
push: 460000 writes/s, 46000 reads/s
pull: 2300 writes/s, 9200000 reads/s
reads per write: 20x
```

```notes
4 = "Opening the feed is 20x more frequent than posting."
7 = "Push: 2,300 × 200 = 460 thousand inserts/s, on the rare side."
9 = "Pull: 46 thousand × 200 = 9.2 million lookups/s, on the frequent side."
```

# The celebrity and the hybrid

- The cost of push is proportional to followers: an account with 50 million becomes 50 million inserts.
- The hybrid pushes for ordinary accounts and pulls only for those above a limit, which is a tunable parameter.
- Two limits (1 million to become pull, 800 thousand to go back) prevent switching mode on every follower.

## ideia.md

```md
# Celebrity: push doesn't scale with followers
- A post from someone with 50 million becomes 50 million inserts.
- At 100 thousand inserts/s, the last fan sees the post 500 s after the first.
- **Hybrid**: push for ordinary accounts, pull only above a limit. The reader merges the ready timeline with the recent posts of the ~10 celebrities they follow.
- The celebrities' lists are **hot keys**: they stay in cache, replicated across several nodes.
```

```panel
kind = "flow"
title = "What happens on publish"
steps = [
  "Publish the post",
  "Over the limit?",
  "Yes: just store",
  "No: fan-out",
]
```

## HybridFeed.java

```java
import java.util.Map;
import java.util.TreeMap;

public class HybridFeed {
    static final long LIMIT = 1_000_000;
    static final long BACK = 800_000;
    static final long RATE = 100_000; // ins./s

    public static void main(String[] args) {
        var authors = new TreeMap<>(Map.of(
            "ana", 200L, "bia", 350L,
            "singer", 50_000_000L));
        long push = 0, hybrid = 0;
        for (long fol : authors.values()) {
            push += fol;
            if (fol < LIMIT) hybrid += fol;
        }
        System.out.println("push only: " + push);
        System.out.println("hybrid: " + hybrid);
        System.out.println("last fan, push only: "
            + authors.get("singer") / RATE + " s");
        // hysteresis: two limits, no flicker
        boolean pull = false;
        for (long s : new long[]{990_000, 1_010_000,
                950_000, 1_001_000, 790_000}) {
            if (!pull && s > LIMIT) pull = true;
            else if (pull && s < BACK) pull = false;
            System.out.println(s + " -> "
                + (pull ? "pull" : "push"));
        }
    }
}
```

```output
push only: 50000550
hybrid: 550
last fan, push only: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
7 = "Illustrative: 100 thousand inserts per second in total, with few consumers on the post."
22 = "A single limit flickers: near 1 million, the account would switch mode on every follower."
27 = "It goes back to push only below 800 thousand, not 1 million."
```

```python name=hybrid_feed.py
LIMIT = 1_000_000
BACK = 800_000
RATE = 100_000  # ins./s

authors = {"ana": 200, "bia": 350, "singer": 50_000_000}
push = sum(authors.values())
hybrid = sum(f for f in authors.values() if f < LIMIT)
print(f"push only: {push}")
print(f"hybrid: {hybrid}")
print(f"last fan, push only: "
      f"{authors['singer'] // RATE} s")

# hysteresis: two limits, no flicker
pull = False
for s in (990_000, 1_010_000, 950_000,
          1_001_000, 790_000):
    if not pull and s > LIMIT:
        pull = True
    elif pull and s < BACK:
        pull = False
    print(f"{s} -> {'pull' if pull else 'push'}")
```

```output
push only: 50000550
hybrid: 550
last fan, push only: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Illustrative: 100 thousand inserts per second in total, with few consumers on the post."
17 = "A single limit flickers: near 1 million, the account would switch mode on every follower."
19 = "It goes back to push only below 800 thousand, not 1 million."
```

```typescript name=hybrid-feed.ts
const LIMIT = 1_000_000;
const BACK = 800_000;
const RATE = 100_000; // ins./s

const authors = new Map([
  ["ana", 200],
  ["bia", 350],
  ["singer", 50_000_000],
]);
const counts = [...authors.values()];
const sum = (xs: number[]): number =>
  xs.reduce((total, x) => total + x, 0);
console.log(`push only: ${sum(counts)}`);
const ordinary = counts.filter((n) => n < LIMIT);
console.log(`hybrid: ${sum(ordinary)}`);
const last = authors.get("singer")! / RATE;
console.log(`last fan, push only: ${last} s`);

// hysteresis: two limits, no flicker
let pull = false;
for (const s of [
  990_000, 1_010_000, 950_000, 1_001_000, 790_000,
]) {
  if (!pull && s > LIMIT) pull = true;
  else if (pull && s < BACK) pull = false;
  console.log(`${s} -> ${pull ? "pull" : "push"}`);
}
```

```output
push only: 50000550
hybrid: 550
last fan, push only: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Illustrative: 100 thousand inserts per second in total, with few consumers on the post."
24 = "A single limit flickers: near 1 million, the account would switch mode on every follower."
25 = "It goes back to push only below 800 thousand, not 1 million."
```

```kotlin name=hybridFeed.kt
const val LIMIT = 1_000_000L
const val BACK = 800_000L
const val RATE = 100_000L // ins./s

fun main() {
    val authors = mapOf(
        "ana" to 200L, "bia" to 350L,
        "singer" to 50_000_000L)
    val push = authors.values.sum()
    val hybrid = authors.values.filter { it < LIMIT }.sum()
    println("push only: $push")
    println("hybrid: $hybrid")
    println("last fan, push only: " +
        "${authors.getValue("singer") / RATE} s")
    // hysteresis: two limits, no flicker
    var pull = false
    val samples = longArrayOf(990_000, 1_010_000,
        950_000, 1_001_000, 790_000)
    for (s in samples) {
        pull = if (pull) s >= BACK else s > LIMIT
        println("$s -> ${if (pull) "pull" else "push"}")
    }
}
```

```output
push only: 50000550
hybrid: 550
last fan, push only: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Illustrative: 100 thousand inserts per second in total, with few consumers on the post."
16 = "A single limit flickers: near 1 million, the account would switch mode on every follower."
20 = "It goes back to push only below 800 thousand, not 1 million."
```

```go name=hybrid_feed.go
package main

import "fmt"

const (
	limit = 1_000_000
	back  = 800_000
	rate  = 100_000 // ins./s
)

type author struct {
	name      string
	followers int
}

func main() {
	singer := author{"singer", 50_000_000}
	authors := []author{
		{"ana", 200}, {"bia", 350}, singer}
	push, hybrid := 0, 0
	for _, a := range authors {
		push += a.followers
		if a.followers < limit {
			hybrid += a.followers
		}
	}
	fmt.Println("push only:", push)
	fmt.Println("hybrid:", hybrid)
	fmt.Printf("last fan, push only: %d s\n",
		singer.followers/rate)
	// hysteresis: two limits, no flicker
	pull := false
	for _, s := range []int{990_000, 1_010_000,
		950_000, 1_001_000, 790_000} {
		if !pull && s > limit {
			pull = true
		} else if pull && s < back {
			pull = false
		}
		mode := "push"
		if pull {
			mode = "pull"
		}
		fmt.Println(s, "->", mode)
	}
}
```

```output
push only: 50000550
hybrid: 550
last fan, push only: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
8 = "Illustrative: 100 thousand inserts per second in total, with few consumers on the post."
35 = "A single limit flickers: near 1 million, the account would switch mode on every follower."
37 = "It goes back to push only below 800 thousand, not 1 million."
```

```ruby name=hybrid_feed.rb
LIMIT = 1_000_000
BACK = 800_000
RATE = 100_000 # ins./s

authors = {
  "ana" => 200, "bia" => 350, "singer" => 50_000_000
}
puts "push only: #{authors.values.sum}"
puts "hybrid: #{authors.values.select { it < LIMIT }.sum}"
puts "last fan, push only: #{authors["singer"] / RATE} s"

# hysteresis: two limits, no flicker
pull = false
sizes = [990_000, 1_010_000, 950_000,
         1_001_000, 790_000]
sizes.each do |followers|
  if !pull && followers > LIMIT
    pull = true
  elsif pull && followers < BACK
    pull = false
  end
  puts "#{followers} -> #{pull ? "pull" : "push"}"
end
```

```output
push only: 50000550
hybrid: 550
last fan, push only: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Illustrative: 100 thousand inserts per second in total, with few consumers on the post."
17 = "A single limit flickers: near 1 million, the account would switch mode on every follower."
19 = "It goes back to push only below 800 thousand, not 1 million."
```

```csharp name=hybrid_feed.cs
const long Limit = 1_000_000;
const long Back = 800_000;
const long Rate = 100_000; // ins./s

var authors = new SortedDictionary<string, long>
{
    ["ana"] = 200,
    ["bia"] = 350,
    ["singer"] = 50_000_000,
};
long push = 0, hybrid = 0;
foreach (var fol in authors.Values)
{
    push += fol;
    if (fol < Limit) hybrid += fol;
}
Console.WriteLine($"push only: {push}");
Console.WriteLine($"hybrid: {hybrid}");
Console.WriteLine("last fan, push only: "
    + $"{authors["singer"] / Rate} s");
// hysteresis: two limits, no flicker
var pull = false;
foreach (var s in new long[]
    { 990_000, 1_010_000, 950_000, 1_001_000, 790_000 })
{
    if (!pull && s > Limit) pull = true;
    else if (pull && s < Back) pull = false;
    Console.WriteLine($"{s} -> {(pull ? "pull" : "push")}");
}
```

```output
push only: 50000550
hybrid: 550
last fan, push only: 500 s
990000 -> push
1010000 -> pull
950000 -> pull
1001000 -> pull
790000 -> push
```

```notes
3 = "Illustrative: 100 thousand inserts per second in total, with few consumers on the post."
26 = "A single limit flickers: near 1 million, the account would switch mode on every follower."
27 = "It goes back to push only below 800 thousand, not 1 million."
```

## armadilha.java

{{quiz:c2-trap-1}}

# The timeline: ids only, trimmed and derived

- The timeline keeps only the ~800 most recent ids, trims on every insert, and the post body comes later, in a batch.
- Redis fits because the structure is compact: a LIST takes ~10x less than a ZSET, and only active users have a timeline.
- It is derived data: if Redis loses a shard, the feed is built on read and the timeline is rebuilt on the 1st access.

## ideia.md

```md
# The timeline holds ids, not posts
- Only the ~800 most recent ids, trimmed on every insert: `ZADD` and `ZREMRANGEBYRANK 0 -801`.
- The post body and the counters come later, in a batch lookup in the post cache: the **hydration**.
- The timeline is **derived** data. The truth is the posts and who follows whom.
- If a Redis shard goes down, only speed is lost. The rebuild limits how many run together, so it doesn't take down the post database.
```

```panel
kind = "table"
title = "Memory per timeline of 800 ids"
caption = "Measured with MEMORY USAGE on Redis 7. Hence: only active users have a timeline, and it is short and compact."
header = ["Structure", "Per user", "200 million"]
rows = [
  ["ZSET", "~84 KB", "~17 TB"],
  ["LIST", "~8 KB", "~1.7 TB"],
  ["ZSET up to 128 members", "~3 KB", "only if short"],
]
```

## MergeFeed.java

```java
import java.util.*;

public class MergeFeed {
    record Source(Iterator<Integer> it, int current) {}

    public static void main(String[] args) {
        var lists = List.of(
            List.of(90, 70, 50, 30), // ready timeline
            List.of(95, 60),         // celebrity A
            List.of(80, 70));        // celebrity B
        // heap: the larger id (newer) comes out first
        var heap = new PriorityQueue<Source>(
            (x, y) -> y.current() - x.current());
        for (var l : lists) {
            var it = l.iterator();
            heap.add(new Source(it, it.next()));
        }
        var seen = new HashSet<Integer>();
        var feed = new ArrayList<Integer>();
        while (feed.size() < 5 && !heap.isEmpty()) {
            var f = heap.poll();
            if (!seen.add(f.current()))
                System.out.println("duplicate dropped: "
                    + f.current());
            else feed.add(f.current());
            if (f.it().hasNext()) {
                int next = f.it().next();
                heap.add(new Source(f.it(), next));
            }
        }
        System.out.println("feed: " + feed);
    }
}
```

```output
duplicate dropped: 70
feed: [95, 90, 80, 70, 60]
```

```notes
12 = "Merging k sorted lists with a heap costs O(n log k), with no full re-sort."
18 = "The post pushed before the mode switch can also arrive through the celebrity: the Set drops the duplicate."
```

```python name=merge_feed.py
from heapq import merge

lists = [
    [90, 70, 50, 30],  # ready timeline
    [95, 60],  # celebrity A
    [80, 70],  # celebrity B
]

seen: set[int] = set()
feed: list[int] = []
# lazy merge: the larger id (newer) comes out first
for post in merge(*lists, reverse=True):
    if post in seen:
        print(f"duplicate dropped: {post}")
        continue
    seen.add(post)
    feed.append(post)
    if len(feed) == 5:
        break
print(f"feed: {feed}")
```

```output
duplicate dropped: 70
feed: [95, 90, 80, 70, 60]
```

```notes
12 = "`heapq.merge` joins k sorted lists with a heap: each item costs O(log k), with no full re-sort."
13 = "The post pushed before the mode switch can also arrive through the celebrity: the set drops the duplicate."
```

```typescript name=merge-feed.ts
const lists = [
  [90, 70, 50, 30], // ready timeline
  [95, 60], // celebrity A
  [80, 70], // celebrity B
];

// lazy merge: the larger id (newer) comes out first
function* merge(sources: number[][]): Generator<number> {
  const next = sources.map(() => 0);
  const head = (i: number): number =>
    sources[i][next[i]] ?? -Infinity;
  while (true) {
    let best = 0;
    for (let i = 1; i < sources.length; i++) {
      if (head(i) > head(best)) best = i;
    }
    if (head(best) === -Infinity) return;
    yield head(best);
    next[best]++;
  }
}

const seen = new Set<number>();
const feed: number[] = [];
for (const post of merge(lists)) {
  if (seen.has(post)) {
    console.log(`duplicate dropped: ${post}`);
    continue;
  }
  seen.add(post);
  feed.push(post);
  if (feed.length === 5) break;
}
console.log(`feed: ${feed.join(", ")}`);
```

```output
duplicate dropped: 70
feed: 95, 90, 80, 70, 60
```

```notes
14 = "JavaScript has no built-in heap. Scanning k heads costs O(k) per item, fine for ~10 lists; with many, use a heap: O(log k)."
26 = "The post pushed before the mode switch can also arrive through the celebrity: the Set drops the duplicate."
```

```kotlin name=mergeFeed.kt
import java.util.PriorityQueue

class Source(val current: Int, val rest: Iterator<Int>)

fun main() {
    val lists = listOf(
        listOf(90, 70, 50, 30), // ready timeline
        listOf(95, 60), // celebrity A
        listOf(80, 70)) // celebrity B
    // heap: the larger id (newer) comes out first
    val heap = PriorityQueue<Source>(
        compareByDescending { it.current })
    for (list in lists) {
        val it = list.iterator()
        heap += Source(it.next(), it)
    }
    val seen = mutableSetOf<Int>()
    val feed = mutableListOf<Int>()
    while (feed.size < 5 && heap.isNotEmpty()) {
        val f = heap.remove()
        if (seen.add(f.current)) feed += f.current
        else println("duplicate dropped: ${f.current}")
        if (f.rest.hasNext())
            heap += Source(f.rest.next(), f.rest)
    }
    println("feed: $feed")
}
```

```output
duplicate dropped: 70
feed: [95, 90, 80, 70, 60]
```

```notes
12 = "Merging k sorted lists with a heap costs O(n log k), with no full re-sort."
21 = "The post pushed before the mode switch can also arrive through the celebrity: the Set drops the duplicate."
```

```go name=merge_feed.go
package main

import (
	"container/heap"
	"fmt"
)

// max-heap: the list with the newest id on top
type sources [][]int

func (s sources) Len() int           { return len(s) }
func (s sources) Less(i, j int) bool { return s[i][0] > s[j][0] }
func (s sources) Swap(i, j int)      { s[i], s[j] = s[j], s[i] }
func (s *sources) Push(x any)        { *s = append(*s, x.([]int)) }
func (s *sources) Pop() any {
	old := *s
	last := old[len(old)-1]
	*s = old[:len(old)-1]
	return last
}

func main() {
	h := &sources{
		{90, 70, 50, 30}, // ready timeline
		{95, 60},         // celebrity A
		{80, 70},         // celebrity B
	}
	heap.Init(h)
	seen := map[int]bool{}
	var feed []int
	for len(feed) < 5 && h.Len() > 0 {
		list := heap.Pop(h).([]int)
		id := list[0]
		if seen[id] {
			fmt.Println("duplicate dropped:", id)
		} else {
			seen[id] = true
			feed = append(feed, id)
		}
		if len(list) > 1 {
			heap.Push(h, list[1:])
		}
	}
	fmt.Println("feed:", feed)
}
```

```output
duplicate dropped: 70
feed: [95 90 80 70 60]
```

```notes
28 = "Merging k sorted lists with a heap costs O(n log k), with no full re-sort."
34 = "The post pushed before the mode switch can also arrive through the celebrity: the map drops the duplicate."
```

```ruby name=merge_feed.rb
lists = [
  [90, 70, 50, 30], # ready timeline
  [95, 60],         # celebrity A
  [80, 70]          # celebrity B
]
seen = Set.new
feed = []
while feed.size < 5
  # the list whose head is newest (larger id)
  newest = lists.reject(&:empty?).max_by(&:first)
  break unless newest

  id = newest.shift
  if seen.add?(id)
    feed << id
  else
    puts "duplicate dropped: #{id}"
  end
end
puts "feed: #{feed}"
```

```output
duplicate dropped: 70
feed: [95, 90, 80, 70, 60]
```

```notes
10 = "Ruby's standard library has no heap: `max_by` over the k heads costs O(k) per id. Fine for ~10 lists; with many, use a heap."
14 = "`add?` returns nil if the id is already there: the post pushed before the mode switch also arrives through the celebrity."
```

```csharp name=merge_feed.cs
int[][] lists =
[
    [90, 70, 50, 30], // ready timeline
    [95, 60],         // celebrity A
    [80, 70],         // celebrity B
];
// min-heap: -id as priority, newest comes out first
var heap = new PriorityQueue<IEnumerator<int>, int>();
foreach (var list in lists)
{
    var it = ((IEnumerable<int>)list).GetEnumerator();
    it.MoveNext();
    heap.Enqueue(it, -it.Current);
}
var seen = new HashSet<int>();
var feed = new List<int>();
while (feed.Count < 5 && heap.Count > 0)
{
    var it = heap.Dequeue();
    if (!seen.Add(it.Current))
        Console.WriteLine($"duplicate dropped: {it.Current}");
    else feed.Add(it.Current);
    if (it.MoveNext()) heap.Enqueue(it, -it.Current);
}
Console.WriteLine($"feed: [{string.Join(", ", feed)}]");
```

```output
duplicate dropped: 70
feed: [95, 90, 80, 70, 60]
```

```notes
8 = "`PriorityQueue` dequeues the lowest priority, so the id goes in negated. Merging k sorted lists this way costs O(n log k), with no full re-sort."
20 = "The post pushed before the mode switch can also arrive through the celebrity: the `HashSet` drops the duplicate."
```

## incidente-timeline.log

{{quiz:c3-incident-1}}

# Publish without blocking, paginate without repeating

- Whoever publishes stores the post and an event; workers do the fan-out in batches of 1,000, sized for the peak.
- Following asks for a backfill of the last N posts; unfollowing filters on read and cleans up asynchronously.
- OFFSET repeats posts in a feed that changes; the cursor is the id of the last post seen, with Slice in Spring Data.

## ideia.md

```md
# Publish without blocking
- The API stores the post and publishes an event to Kafka. Whoever publishes doesn't wait for delivery.
- Workers read the followers in pages of a thousand and insert the ids in a batch, with a Redis pipeline.
- Size the workers for the peak, not the average: otherwise the delay becomes minutes.
- Following: push only covers the future, so a backfill job inserts the last N posts.
- Unfollowing: the read filters by the current set and the cleanup is asynchronous.
```

```notes
3 = "In Kafka, the message key decides the partition, and each partition is read by only one consumer of the group at a time."
```

```panel
kind = "flow"
title = "The write path"
caption = "Read: timeline + celebrities, hydration, page."
steps = [
  "Publish",
  "Posts (database)",
  "event in Kafka",
  "workers",
  "timelines in Redis",
]
```

## incidente-particao.log

{{quiz:c4-incident-1}}

## OffsetPage.java

```java
import java.util.*;

public class OffsetPage {
    // ids grow over time; the newest comes first
    static List<Integer> feed = new ArrayList<>();

    static List<Integer> offset(int off) {
        return List.copyOf(feed.subList(off, off + 20));
    }

    static List<Integer> cursor(int last) {
        return feed.stream().filter(id -> id < last)
            .limit(20).toList();
    }

    static List<Integer> repeated(List<Integer> a,
            List<Integer> b) {
        return b.stream().filter(a::contains).toList();
    }

    public static void main(String[] args) {
        for (int id = 100; id >= 61; id--) feed.add(id);
        var p1 = offset(0);
        for (int id = 101; id <= 103; id++)
            feed.add(0, id); // 3 new posts arrive
        var p2 = offset(20);
        var c2 = cursor(p1.get(19));
        System.out.println("offset: repeated "
            + repeated(p1, p2));
        System.out.println("cursor: repeated "
            + repeated(p1, c2));
    }
}
```

```output
offset: repeated [83, 82, 81]
cursor: repeated []
```

```notes
26 = "Page 1 has the ids 100 to 81. With 3 new posts on top, OFFSET 20 starts three positions earlier."
27 = "In **SQL** (Structured Query Language): `WHERE id < :lastSeen`. In Spring Data, `Slice<Post> findByIdLessThanOrderByIdDesc`, without the COUNT that Page does."
```

```python name=offset_page.py
# ids grow over time; the newest comes first
feed = list(range(100, 60, -1))


def by_offset(off: int) -> list[int]:
    return feed[off:off + 20]


def by_cursor(last: int) -> list[int]:
    return [i for i in feed if i < last][:20]


def repeated(a: list[int], b: list[int]) -> list[int]:
    return [i for i in b if i in a]


p1 = by_offset(0)
for i in range(101, 104):
    feed.insert(0, i)  # 3 new posts arrive
p2 = by_offset(20)
c2 = by_cursor(p1[-1])
print(f"offset: repeated {repeated(p1, p2)}")
print(f"cursor: repeated {repeated(p1, c2)}")
```

```output
offset: repeated [83, 82, 81]
cursor: repeated []
```

```notes
20 = "Page 1 has the ids 100 to 81. With 3 new posts on top, offset 20 starts three positions earlier."
21 = "In **SQL** (Structured Query Language): `WHERE id < :last_seen ORDER BY id DESC LIMIT 20`, with no COUNT."
```

```typescript name=offset-page.ts
// ids grow over time; the newest comes first
const feed = Array.from({ length: 40 }, (_, i) => 100 - i);

const byOffset = (off: number): number[] =>
  feed.slice(off, off + 20);
const byCursor = (last: number): number[] =>
  feed.filter((id) => id < last).slice(0, 20);
const repeated = (a: number[], b: number[]): number[] => {
  const first = new Set(a);
  return b.filter((id) => first.has(id));
};

const p1 = byOffset(0);
for (const id of [101, 102, 103]) {
  feed.unshift(id); // 3 new posts arrive
}
const p2 = byOffset(20);
const c2 = byCursor(p1.at(-1)!);
console.log(
  `offset: repeated ${JSON.stringify(repeated(p1, p2))}`,
);
console.log(
  `cursor: repeated ${JSON.stringify(repeated(p1, c2))}`,
);
```

```output
offset: repeated [83,82,81]
cursor: repeated []
```

```notes
17 = "Page 1 has the ids 100 to 81. With 3 new posts on top, offset 20 starts three positions earlier."
18 = "In **SQL** (Structured Query Language): `WHERE id < $1 ORDER BY id DESC LIMIT 20`, with no COUNT."
```

```kotlin name=offsetPage.kt
// ids grow over time; the newest comes first
val feed = (100 downTo 61).toMutableList()

fun offset(start: Int): List<Int> =
    feed.subList(start, start + 20).toList()

fun cursor(last: Int): List<Int> =
    feed.filter { it < last }.take(20)

fun main() {
    val p1 = offset(0)
    for (id in 101..103)
        feed.add(0, id) // 3 new posts arrive
    val p2 = offset(20)
    val c2 = cursor(p1.last())
    println("offset: repeated ${p2.filter { it in p1 }}")
    println("cursor: repeated ${c2.filter { it in p1 }}")
}
```

```output
offset: repeated [83, 82, 81]
cursor: repeated []
```

```notes
7 = "In **SQL** (Structured Query Language): `WHERE id < :lastSeen`. In Spring Data, `Slice<Post> findByIdLessThanOrderByIdDesc`, without the COUNT that Page does."
14 = "Page 1 has the ids 100 to 81. With 3 new posts on top, OFFSET 20 starts three positions earlier."
```

```go name=offset_page.go
package main

import (
	"fmt"
	"slices"
)

// ids grow over time; the newest comes first
var feed []int

func offset(off int) []int {
	return slices.Clone(feed[off : off+20])
}

func cursor(last int) []int {
	var page []int
	for _, id := range feed {
		if id < last && len(page) < 20 {
			page = append(page, id)
		}
	}
	return page
}

func repeated(a, b []int) []int {
	var out []int
	for _, id := range b {
		if slices.Contains(a, id) {
			out = append(out, id)
		}
	}
	return out
}

func main() {
	for id := 100; id >= 61; id-- {
		feed = append(feed, id)
	}
	p1 := offset(0)
	for id := 101; id <= 103; id++ {
		feed = slices.Insert(feed, 0, id) // 3 new posts
	}
	p2 := offset(20)
	c2 := cursor(p1[19])
	fmt.Println("offset: repeated", repeated(p1, p2))
	fmt.Println("cursor: repeated", repeated(p1, c2))
}
```

```output
offset: repeated [83 82 81]
cursor: repeated []
```

```notes
43 = "Page 1 has the ids 100 to 81. With 3 new posts on top, OFFSET 20 starts three positions earlier."
44 = "In **SQL** (Structured Query Language): `WHERE id < :last_seen ORDER BY id DESC LIMIT 20`, with the last id as a query parameter and no COUNT."
```

```ruby name=offset_page.rb
# ids grow over time; the newest comes first
feed = 100.downto(61).to_a

offset = ->(skip) { feed[skip, 20] }
cursor = lambda do |last|
  feed.lazy.select { it < last }.first(20)
end

page1 = offset.call(0)
feed.unshift(103, 102, 101) # 3 new posts arrive
page2 = offset.call(20)
next_page = cursor.call(page1.last)
puts "offset: repeated #{page1 & page2}"
puts "cursor: repeated #{page1 & next_page}"
```

```output
offset: repeated [83, 82, 81]
cursor: repeated []
```

```notes
11 = "Page 1 has the ids 100 to 81. With 3 new posts on top, OFFSET 20 starts three positions earlier."
12 = "In **SQL** (Structured Query Language): `WHERE id < :last_seen`. In Active Record, `where(id: ...last).order(id: :desc).limit(20)`, with no COUNT."
```

```csharp name=offset_page.cs
// ids grow over time; the newest comes first
var feed = new List<int>();

List<int> Offset(int off) => feed.GetRange(off, 20);

List<int> Cursor(int last) =>
    feed.Where(id => id < last).Take(20).ToList();

List<int> Repeated(List<int> a, List<int> b) =>
    b.Where(a.Contains).ToList();

for (var id = 100; id >= 61; id--) feed.Add(id);
var p1 = Offset(0);
for (var id = 101; id <= 103; id++)
    feed.Insert(0, id); // 3 new posts arrive
var p2 = Offset(20);
var c2 = Cursor(p1[19]);
Console.WriteLine("offset: repeated "
    + $"[{string.Join(", ", Repeated(p1, p2))}]");
Console.WriteLine("cursor: repeated "
    + $"[{string.Join(", ", Repeated(p1, c2))}]");
```

```output
offset: repeated [83, 82, 81]
cursor: repeated []
```

```notes
6 = "In **SQL** (Structured Query Language): `WHERE id < :lastSeen`. In EF Core, `Where(p => p.Id < lastSeen).OrderByDescending(p => p.Id).Take(20)`, with no COUNT."
16 = "Page 1 has the ids 100 to 81. With 3 new posts on top, OFFSET 20 starts three positions earlier."
```

# Going deeper: what the interviewer digs into

- Two-stage ranking: the timeline generates candidates, the ranking scores them, and the ranked list stays in a short cache so pages are slices of it.
- Hot counter: split it into sub-counters or use a buffer per instance; the like is the row, with ON CONFLICT DO NOTHING.
- Views don't need to be exact: pre-aggregate and use HyperLogLog. Exactness is for what turns into money.

## ideia.md

```md
# Hot counter and precision
- The split counter has N sub-counters, and the read sums them. Or a buffer per instance writes once per second.
- The like is the row `(post_id, user_id)` with `ON CONFLICT DO NOTHING`. Only the insert that created the row emits +1.
- Views don't need to be exact: pre-aggregate per post per second and count uniques with **HyperLogLog**.
- Ranking: the timeline generates hundreds of candidates and the ranking scores each one. Scores change every second: re-ranking on every page makes posts jump from one page to another.
```

```notes
2 = "A single key in Redis only moves the place of the contention: it lives on one node and receives all the increments."
```

```panel
kind = "table"
title = "Does it need to be exact?"
header = ["Count", "Precision"]
rows = [
  ["displayed like", "a few seconds of delay"],
  ["view", "approximate, HyperLogLog"],
  ["monetized view", "exact, deduplicated pipeline"],
]
```

```panel
kind = "list"
title = "Media: the bytes don't go through the API"
items = [
  "The client uploads directly with a presigned **URL** (Uniform Resource Locator).",
  "Delivery is through a **CDN** (Content Delivery Network), with an immutable URL and a one-year cache.",
  "Deleting from **S3** (Simple Storage Service) doesn't remove the CDN copy: it keeps serving until it expires, unless you call the invalidation (purge) of those paths.",
]
```

## incidente-curtidas.log

{{quiz:c5-incident-1}}
