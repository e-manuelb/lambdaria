+++
title = "Dynamic programming"
npc = "Master Tábula"
hello = [
  "Shh. On this floor of the tower nobody does the same sum twice.",
  "Every small answer becomes a line in my notebook. Come see the knapsack.",
]
after = "Wrote it down? Then never redo it. The next floor is waiting."

[techniques.dp-table]
name = "Table of subproblems"
desc = "Writes down the best answer of each smaller problem in a table and builds the big one from them."

[techniques.single-row-backwards]
name = "One row, back to front"
desc = "Knapsack with an array of W + 1 slots, walking the capacity from largest to smallest."

[techniques.backtrack-path]
name = "Way back through the table"
desc = "From the last cell upward: if it differs from the one above, the item went in; subtract the weight and climb."
+++

# The question of each cell

- Greedy stops at R$ 3,000, brute force doubles with every item, and the table finds R$ 3,500 in n × W cells.
- Dynamic programming needs optimal substructure and subproblems that repeat.
- Each cell is max(A, B): the one above, or the item plus the best of the leftover in the row above.
- For any table I answer: what the cell holds, the choice, the edge, the order, and where the answer sits.

## ideia.md

```md
# The question of each cell
- **Brute force** tests the 8 combinations and finds R$ 3,500. With 32 items, that is 4 billion.
- **Greedy** takes the priciest, the radio, and stops at R$ 3,000.
- **Table** first solves the knapsacks of 1, 2 and 3 kg and finds R$ 3,500.
- **Optimal substructure**: the best big answer uses the best small ones.
- **Overlapping subproblems**: the same small questions repeat.
**Cell = max(A, B)**. A: the one above, without the item. B: the item + the best of the leftover, read in the row above.
```

```notes
3 = "Guitar + laptop = 4 kg and R$ 3,500: taking the priciest first leaves the wrong space."
6 = "Merge sort splits into halves that never repeat: divide and conquer, no notebook."
```

```panel
kind = "table"
title = "Three ways"
caption = "With 3 items and 4 kg, the table has 12 cells; brute force tests 8 combinations, and each extra item doubles that."
header = ["Way", "Time", "Result"]
rows = [
  ["Brute force", "O(2ⁿ)", "perfect"],
  ["Greedy", "O(n log n)", "may be wrong"],
  ["Table", "O(n × W)", "perfect"],
]
```

## Knapsack.java

```java
public class Knapsack {
    public static void main(String[] args) {
        String[] name =
            {"Guitar", "Radio", "Laptop"};
        int[] weight = {1, 4, 3};
        int[] value = {1500, 3000, 2000};
        int W = 4, n = name.length;
        // row 0 and column 0 stay zero
        int[][] t = new int[n + 1][W + 1];
        for (int i = 1; i <= n; i++) {
            int p = weight[i - 1];
            for (int w = 1; w <= W; w++) {
                int a = t[i - 1][w]; // (A) without the item
                if (p > w) { t[i][w] = a; continue; }
                // (B) item + best of the leftover
                int b = value[i - 1] + t[i - 1][w - p];
                t[i][w] = Math.max(a, b);
            }
            System.out.printf("%-9s", name[i - 1]);
            for (int w = 1; w <= W; w++)
                System.out.printf("%6d", t[i][w]);
            System.out.println();
        }
        // way back: changed? the item went in
        int w = W;
        for (int i = n; i >= 1; i--) {
            if (t[i][w] != t[i - 1][w]) {
                System.out.println(
                    "take " + name[i - 1]);
                w -= weight[i - 1];
            }
        }
        System.out.println("total: R$ " + t[n][W]);
    }
}
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
13 = "Without this item: the best the rows above already found in this space."
16 = "The leftover is read at i - 1: the row above has not used this item yet."
27 = "Changed from the one above? Then the item went in: subtract the weight and climb."
```

```rust name=knapsack.rs
fn main() {
    let name = ["Guitar", "Radio", "Laptop"];
    let weight = [1usize, 4, 3];
    let value = [1500u32, 3000, 2000];
    let cap = 4;
    let n = name.len();
    // row 0 and column 0 stay zero
    let mut t = vec![vec![0u32; cap + 1]; n + 1];
    for i in 1..=n {
        let p = weight[i - 1];
        for w in 1..=cap {
            let a = t[i - 1][w]; // (A) without the item
            if p > w {
                t[i][w] = a;
                continue;
            }
            // (B) item + best of the leftover
            let b = value[i - 1] + t[i - 1][w - p];
            t[i][w] = a.max(b);
        }
        print!("{:<9}", name[i - 1]);
        for w in 1..=cap {
            print!("{:6}", t[i][w]);
        }
        println!();
    }
    // way back: changed? the item went in
    let mut w = cap;
    for i in (1..=n).rev() {
        if t[i][w] != t[i - 1][w] {
            println!("take {}", name[i - 1]);
            w -= weight[i - 1];
        }
    }
    println!("total: R$ {}", t[n][cap]);
}
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
12 = "Without this item: the best the rows above already found in this space."
18 = "The leftover is read at i - 1: the row above has not used this item yet."
30 = "Changed from the one above? Then the item went in: subtract the weight and climb."
```

```python name=knapsack.py
names = ["Guitar", "Radio", "Laptop"]
weights = [1, 4, 3]
values = [1500, 3000, 2000]
capacity = 4

# row 0 and column 0 stay zero
table = [[0] * (capacity + 1)]
for name, weight, value in zip(names, weights, values):
    above = table[-1]
    row = above.copy()  # (A) without the item
    for w in range(weight, capacity + 1):
        # (B) item + best of the leftover
        row[w] = max(above[w], value + above[w - weight])
    table.append(row)
    print(f"{name:<9}" + "".join(f"{cell:6}" for cell in row[1:]))

# way back: changed? the item went in
w = capacity
for i in range(len(names), 0, -1):
    if table[i][w] != table[i - 1][w]:
        print("take", names[i - 1])
        w -= weights[i - 1]
print(f"total: R$ {table[-1][capacity]}")
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
10 = "Without this item: the best the rows above already found in this space."
13 = "The leftover is read in `above`: the row above has not used this item yet."
20 = "Changed from the one above? Then the item went in: subtract the weight and climb."
```

```go name=knapsack.go
package main

import "fmt"

func main() {
	name := []string{"Guitar", "Radio", "Laptop"}
	weight := []int{1, 4, 3}
	value := []int{1500, 3000, 2000}
	capacity, n := 4, len(name)
	// row 0 and column 0 stay zero
	t := make([][]int, n+1)
	for i := range t {
		t[i] = make([]int, capacity+1)
	}
	for i := 1; i <= n; i++ {
		p := weight[i-1]
		for w := 1; w <= capacity; w++ {
			a := t[i-1][w] // (A) without the item
			if p > w {
				t[i][w] = a
				continue
			}
			// (B) item + best of the leftover
			b := value[i-1] + t[i-1][w-p]
			t[i][w] = max(a, b)
		}
		fmt.Printf("%-9s", name[i-1])
		for w := 1; w <= capacity; w++ {
			fmt.Printf("%6d", t[i][w])
		}
		fmt.Println()
	}
	// way back: changed? the item went in
	w := capacity
	for i := n; i >= 1; i-- {
		if t[i][w] != t[i-1][w] {
			fmt.Println("take", name[i-1])
			w -= weight[i-1]
		}
	}
	fmt.Println("total: R$", t[n][capacity])
}
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
18 = "Without this item: the best the rows above already found in this space."
24 = "The leftover is read at i - 1: the row above has not used this item yet."
36 = "Changed from the one above? Then the item went in: subtract the weight and climb."
```

```typescript name=knapsack.ts
type Item = { name: string; kg: number; value: number };

const items: Item[] = [
  { name: "Guitar", kg: 1, value: 1500 },
  { name: "Radio", kg: 4, value: 3000 },
  { name: "Laptop", kg: 3, value: 2000 },
];
const capacity = 4;

// row 0 and column 0 stay zero
const table = [new Array<number>(capacity + 1).fill(0)];
for (const { name, kg, value } of items) {
  const above = table[table.length - 1];
  const row = above.map((without, w) => {
    if (kg > w) return without; // (A) without the item
    // (B) item + best of the leftover
    return Math.max(without, value + above[w - kg]);
  });
  table.push(row);
  const cells = row.slice(1).map((cell) => String(cell).padStart(6));
  console.log(name.padEnd(9) + cells.join(""));
}

// way back: changed? the item went in
let w = capacity;
for (let i = items.length; i > 0; i--) {
  if (table[i][w] !== table[i - 1][w]) {
    console.log("take", items[i - 1].name);
    w -= items[i - 1].kg;
  }
}
console.log(`total: R$ ${table[items.length][capacity]}`);
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
1 = "Only types: erased before running."
15 = "Without the item: the row above."
17 = "`above` has not used this item yet."
27 = "Changed? The item went in."
```

```kotlin name=knapsack.kt
fun main() {
    val name = listOf("Guitar", "Radio", "Laptop")
    val weight = intArrayOf(1, 4, 3)
    val value = intArrayOf(1500, 3000, 2000)
    val cap = 4
    val n = name.size
    // row 0 and column 0 stay zero
    val t = Array(n + 1) { IntArray(cap + 1) }
    for (i in 1..n) {
        val p = weight[i - 1]
        for (w in 1..cap) {
            val a = t[i - 1][w] // (A) without the item
            if (p > w) {
                t[i][w] = a
                continue
            }
            // (B) item + best of the leftover
            val b = value[i - 1] + t[i - 1][w - p]
            t[i][w] = maxOf(a, b)
        }
        val cells = t[i].drop(1).joinToString("") { "%6d".format(it) }
        println(name[i - 1].padEnd(9) + cells)
    }
    // way back: changed? the item went in
    var w = cap
    for (i in n downTo 1) {
        if (t[i][w] != t[i - 1][w]) {
            println("take ${name[i - 1]}")
            w -= weight[i - 1]
        }
    }
    println("total: R$ ${t[n][cap]}")
}
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
12 = "Without this item: the best the rows above already found in this space."
18 = "The leftover is read at i - 1: the row above has not used this item yet."
27 = "Changed from the one above? Then the item went in: subtract the weight and climb."
```

```ruby name=knapsack.rb
names = %w[Guitar Radio Laptop]
weights = [1, 4, 3]
values = [1500, 3000, 2000]
capacity = 4

# row 0 and column 0 stay zero
table = [Array.new(capacity + 1, 0)]
names.zip(weights, values) do |name, weight, value|
  above = table.last
  row = above.dup # (A) without the item
  (weight..capacity).each do |w|
    # (B) item + best of the leftover
    row[w] = [above[w], value + above[w - weight]].max
  end
  table << row
  puts format("%-9s", name) + row.drop(1).map { format("%6d", it) }.join
end

# way back: changed? the item went in
w = capacity
names.size.downto(1) do |i|
  next if table[i][w] == table[i - 1][w]

  puts "take #{names[i - 1]}"
  w -= weights[i - 1]
end
puts "total: R$ #{table.last[capacity]}"
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
10 = "Without this item: the new row starts as a copy of the one above, the best found so far for each space."
13 = "The leftover is read from `above`: the row above has not used this item yet."
22 = "Different from the row above? Then the item went in: subtract its weight and move up."
```

```cpp name=knapsack.cpp
#include <algorithm>
#include <print>
#include <string>
#include <vector>

int main() {
    const std::vector<std::string> name = {"Guitar", "Radio", "Laptop"};
    const std::vector<int> weight = {1, 4, 3};
    const std::vector<int> value = {1500, 3000, 2000};
    const int W = 4, n = static_cast<int>(name.size());
    // row 0 and column 0 stay zero
    std::vector<std::vector<int>> t(n + 1, std::vector<int>(W + 1, 0));
    for (int i = 1; i <= n; ++i) {
        const int p = weight[i - 1];
        for (int w = 1; w <= W; ++w) {
            int a = t[i - 1][w]; // (A) without the item
            if (p > w) {
                t[i][w] = a;
                continue;
            }
            // (B) item + best of the leftover
            int b = value[i - 1] + t[i - 1][w - p];
            t[i][w] = std::max(a, b);
        }
        std::print("{:<9}", name[i - 1]);
        for (int w = 1; w <= W; ++w) {
            std::print("{:6}", t[i][w]);
        }
        std::println("");
    }
    // way back: changed? the item went in
    int w = W;
    for (int i = n; i >= 1; --i) {
        if (t[i][w] != t[i - 1][w]) {
            std::println("take {}", name[i - 1]);
            w -= weight[i - 1];
        }
    }
    std::println("total: R$ {}", t[n][W]);
}
```

```output
Guitar     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Laptop     1500  1500  2000  3500
take Laptop
take Guitar
total: R$ 3500
```

```notes
16 = "Without this item: the best the rows above already found in this space."
22 = "The leftover is read at i - 1: the row above has not used this item yet."
34 = "Changed from the one above? Then the item went in: subtract the weight and climb."
```

```panel
kind = "table"
title = "The recipe applied to the knapsack"
caption = "The five questions build any new table."
header = ["Question", "In the knapsack"]
rows = [
  ["What does the cell hold?", "the best value with the first i items in w kg"],
  ["What is the choice?", "skip the item or take it"],
  ["What is the edge?", "row 0 and column 0 are worth 0"],
  ["In what order do I fill?", "row by row, top to bottom"],
  ["Where is the answer?", "`t[n][W]`"],
]
```

# Two words, three rules

- Two words become an (m + 1) × (n + 1) table, O(m × n); an equal letter takes the diagonal.
- Different letter: subsequence copies the larger neighbor, substring resets to zero, edit pays 1 + the smallest of the three.
- The answer is the corner, except in substring, where it is the largest number in the table.
- git diff is a subsequence; spellcheck and fuzzy search are edit distance.

## ideia.md

```md
# Two words, three rules
- fish × fosh: the longest glued piece in common is "sh", 2 letters. That is the **substring**.
- f-s-h in the same order, skipping letters, gives 3. That is the **subsequence**.
- **Edit distance** (Levenshtein): how many insertions, removals or swaps take A to B.
Rows are the letters of A, columns those of B: (m + 1) × (n + 1) cells, O(m × n).
```

```notes
4 = "The three operations become the three neighbors: diagonal swaps, above deletes A's letter, left inserts B's."
```

```panel
kind = "table"
title = "Three rules, one table"
header = ["Problem", "Equal letter", "Different letter", "Edge", "Answer"]
rows = [
  ["subsequence", "diagonal + 1", "larger of above and left", "0", "corner"],
  ["substring", "diagonal + 1", "0", "0", "largest number in the table"],
  ["edit", "diagonal", "1 + smallest of the three neighbors", "0, 1, 2, 3…", "corner"],
]
```

## Words.java

```java
public class Words {
    static void compare(String a, String b) {
        int m = a.length(), n = b.length();
        int[][] seq = new int[m + 1][n + 1];
        int[][] sub = new int[m + 1][n + 1];
        int[][] ed = new int[m + 1][n + 1];
        for (int i = 0; i <= m; i++) ed[i][0] = i;
        for (int j = 0; j <= n; j++) ed[0][j] = j;
        int longest = 0;
        for (int i = 1; i <= m; i++)
        for (int j = 1; j <= n; j++) {
            char x = a.charAt(i - 1);
            char y = b.charAt(j - 1);
            int diag = ed[i - 1][j - 1];
            int up = ed[i - 1][j];
            int left = ed[i][j - 1];
            if (x == y) {
                seq[i][j] = seq[i - 1][j - 1] + 1;
                sub[i][j] = sub[i - 1][j - 1] + 1;
                ed[i][j] = diag;
            } else {
                seq[i][j] = Math.max(
                    seq[i - 1][j], seq[i][j - 1]);
                sub[i][j] = 0;
                ed[i][j] = 1 + Math.min(diag,
                    Math.min(up, left));
            }
            longest = Math.max(longest, sub[i][j]);
        }
        System.out.println(a + " × " + b
            + "  subseq=" + seq[m][n]
            + " substring=" + longest
            + " edit=" + ed[m][n]);
    }

    public static void main(String[] args) {
        compare("fosh", "fish");
        compare("fosh", "fort");
        compare("hish", "fish");
    }
}
```

```output
fosh × fish  subseq=3 substring=2 edit=1
fosh × fort  subseq=2 substring=2 edit=2
hish × fish  subseq=3 substring=3 edit=1
```

```notes
7 = "Turning \"fos\", the start of fosh, into the empty word: 3 removals."
22 = "Subsequence: gains no letter, but loses nothing it already had."
24 = "Substring: the glued piece was interrupted."
25 = "Edit: pays 1, keeps the cheapest operation."
```

```rust name=words.rs
fn compare(sa: &str, sb: &str) {
    let a: Vec<char> = sa.chars().collect();
    let b: Vec<char> = sb.chars().collect();
    let (m, n) = (a.len(), b.len());
    let mut seq = vec![vec![0; n + 1]; m + 1];
    let mut sub = vec![vec![0; n + 1]; m + 1];
    let mut ed = vec![vec![0; n + 1]; m + 1];
    for i in 0..=m {
        ed[i][0] = i;
    }
    for j in 0..=n {
        ed[0][j] = j;
    }
    let mut longest = 0;
    for i in 1..=m {
        for j in 1..=n {
            let diag = ed[i - 1][j - 1];
            let up = ed[i - 1][j];
            let left = ed[i][j - 1];
            if a[i - 1] == b[j - 1] {
                seq[i][j] = seq[i - 1][j - 1] + 1;
                sub[i][j] = sub[i - 1][j - 1] + 1;
                ed[i][j] = diag;
            } else {
                seq[i][j] = seq[i - 1][j].max(seq[i][j - 1]);
                sub[i][j] = 0;
                ed[i][j] = 1 + diag.min(up).min(left);
            }
            longest = longest.max(sub[i][j]);
        }
    }
    println!(
        "{sa} x {sb}  subseq={} substring={longest} edit={}",
        seq[m][n], ed[m][n]
    );
}

fn main() {
    compare("fosh", "fish");
    compare("fosh", "fort");
    compare("hish", "fish");
}
```

```output
fosh x fish  subseq=3 substring=2 edit=1
fosh x fort  subseq=2 substring=2 edit=2
hish x fish  subseq=3 substring=3 edit=1
```

```notes
9 = "Turning \"fos\", the start of fosh, into the empty word: 3 removals."
25 = "Subsequence: gains no letter, but loses nothing it already had."
26 = "Substring: the glued piece was interrupted."
27 = "Edit: pays 1, keeps the cheapest operation."
```

```python name=words.py
from itertools import product


def compare(a, b):
    m, n = len(a), len(b)
    seq = [[0] * (n + 1) for _ in range(m + 1)]
    sub = [[0] * (n + 1) for _ in range(m + 1)]
    # edit distance starts with the cost of emptying each prefix
    ed = [[i + j if 0 in (i, j) else 0 for j in range(n + 1)]
          for i in range(m + 1)]
    for i, j in product(range(1, m + 1), range(1, n + 1)):
        if a[i - 1] == b[j - 1]:
            seq[i][j] = seq[i - 1][j - 1] + 1
            sub[i][j] = sub[i - 1][j - 1] + 1
            ed[i][j] = ed[i - 1][j - 1]
        else:
            seq[i][j] = max(seq[i - 1][j], seq[i][j - 1])
            sub[i][j] = 0
            ed[i][j] = 1 + min(ed[i - 1][j - 1], ed[i - 1][j], ed[i][j - 1])
    longest = max(map(max, sub))
    print(f"{a} x {b}  subseq={seq[m][n]} substring={longest} edit={ed[m][n]}")


for pair in [("fosh", "fish"), ("fosh", "fort"), ("hish", "fish")]:
    compare(*pair)
```

```output
fosh x fish  subseq=3 substring=2 edit=1
fosh x fort  subseq=2 substring=2 edit=2
hish x fish  subseq=3 substring=3 edit=1
```

```notes
17 = "Subsequence: gains no letter, but loses nothing it already had."
18 = "Substring: the glued piece was interrupted."
19 = "Edit: pays 1, keeps the cheapest operation."
```

```go name=words.go
package main

import "fmt"

func grid(m, n int) [][]int {
	t := make([][]int, m+1)
	for i := range t {
		t[i] = make([]int, n+1)
	}
	return t
}

func compare(sa, sb string) {
	a, b := []rune(sa), []rune(sb)
	m, n := len(a), len(b)
	seq, sub, ed := grid(m, n), grid(m, n), grid(m, n)
	for i := 0; i <= m; i++ {
		ed[i][0] = i
	}
	for j := 0; j <= n; j++ {
		ed[0][j] = j
	}
	longest := 0
	for i := 1; i <= m; i++ {
		for j := 1; j <= n; j++ {
			diag := ed[i-1][j-1]
			up := ed[i-1][j]
			left := ed[i][j-1]
			if a[i-1] == b[j-1] {
				seq[i][j] = seq[i-1][j-1] + 1
				sub[i][j] = sub[i-1][j-1] + 1
				ed[i][j] = diag
			} else {
				seq[i][j] = max(seq[i-1][j], seq[i][j-1])
				sub[i][j] = 0
				ed[i][j] = 1 + min(diag, up, left)
			}
			longest = max(longest, sub[i][j])
		}
	}
	fmt.Printf("%s x %s  subseq=%d substring=%d edit=%d\n",
		sa, sb, seq[m][n], longest, ed[m][n])
}

func main() {
	compare("fosh", "fish")
	compare("fosh", "fort")
	compare("hish", "fish")
}
```

```output
fosh x fish  subseq=3 substring=2 edit=1
fosh x fort  subseq=2 substring=2 edit=2
hish x fish  subseq=3 substring=3 edit=1
```

```notes
18 = "Turning \"fos\", the start of fosh, into the empty word: 3 removals."
34 = "Subsequence: gains no letter, but loses nothing it already had."
35 = "Substring: the glued piece was interrupted."
36 = "Edit: pays 1, keeps the cheapest operation."
```

```typescript name=words.ts
const grid = (rows: number, cols: number): number[][] =>
  Array.from({ length: rows }, () => new Array<number>(cols).fill(0));

function compare(a: string, b: string): void {
  const [m, n] = [a.length, b.length];
  const seq = grid(m + 1, n + 1);
  const sub = grid(m + 1, n + 1);
  const ed = grid(m + 1, n + 1);
  for (let i = 0; i <= m; i++) ed[i][0] = i;
  for (let j = 0; j <= n; j++) ed[0][j] = j;

  let longest = 0;
  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      const diag = ed[i - 1][j - 1];
      if (a[i - 1] === b[j - 1]) {
        seq[i][j] = seq[i - 1][j - 1] + 1;
        sub[i][j] = sub[i - 1][j - 1] + 1;
        ed[i][j] = diag;
      } else {
        seq[i][j] = Math.max(seq[i - 1][j], seq[i][j - 1]);
        sub[i][j] = 0;
        ed[i][j] = 1 + Math.min(diag, ed[i - 1][j], ed[i][j - 1]);
      }
      longest = Math.max(longest, sub[i][j]);
    }
  }
  console.log(`${a} × ${b}  subseq=${seq[m][n]}` +
    ` substring=${longest} edit=${ed[m][n]}`);
}

compare("fosh", "fish");
compare("fosh", "fort");
compare("hish", "fish");
```

```output
fosh × fish  subseq=3 substring=2 edit=1
fosh × fort  subseq=2 substring=2 edit=2
hish × fish  subseq=3 substring=3 edit=1
```

```notes
9 = "Emptying a prefix: i removals."
21 = "Subsequence keeps its best."
22 = "Substring resets."
23 = "Edit pays 1."
```

```kotlin name=words.kt
fun compare(a: String, b: String) {
    val m = a.length
    val n = b.length
    val seq = Array(m + 1) { IntArray(n + 1) }
    val sub = Array(m + 1) { IntArray(n + 1) }
    // edit distance starts with the cost of emptying each prefix
    val ed = Array(m + 1) { i ->
        IntArray(n + 1) { j -> if (i == 0 || j == 0) i + j else 0 }
    }
    var longest = 0
    for (i in 1..m) {
        for (j in 1..n) {
            val diag = ed[i - 1][j - 1]
            val up = ed[i - 1][j]
            val left = ed[i][j - 1]
            if (a[i - 1] == b[j - 1]) {
                seq[i][j] = seq[i - 1][j - 1] + 1
                sub[i][j] = sub[i - 1][j - 1] + 1
                ed[i][j] = diag
            } else {
                seq[i][j] = maxOf(seq[i - 1][j], seq[i][j - 1])
                sub[i][j] = 0
                ed[i][j] = 1 + minOf(diag, up, left)
            }
            longest = maxOf(longest, sub[i][j])
        }
    }
    println("$a × $b  subseq=${seq[m][n]}" +
        " substring=$longest edit=${ed[m][n]}")
}

fun main() {
    compare("fosh", "fish")
    compare("fosh", "fort")
    compare("hish", "fish")
}
```

```output
fosh × fish  subseq=3 substring=2 edit=1
fosh × fort  subseq=2 substring=2 edit=2
hish × fish  subseq=3 substring=3 edit=1
```

```notes
8 = "Turning \"fos\", the start of fosh, into the empty word: 3 removals."
21 = "Subsequence: gains no letter, but loses nothing it already had."
22 = "Substring: the glued piece was interrupted."
23 = "Edit: pays 1, keeps the cheapest operation."
```

```ruby name=words.rb
# prefix table with the edges already filled
def edges(rows, columns, cost)
  Array.new(rows + 1) do |i|
    Array.new(columns + 1) { |j| i.zero? || j.zero? ? (i + j) * cost : 0 }
  end
end

# the diagonal and, apart, the cells above and to the left
def around(table, row, col)
  [table[row - 1][col - 1], [table[row - 1][col], table[row][col - 1]]]
end

# walks the prefix pairs; the block gives the cell rule
def fill(first, second, cost)
  table = edges(first.size, second.size, cost)
  first.each_char.with_index(1) do |x, i|
    second.each_char.with_index(1) do |y, j|
      table[i][j] = yield(x == y, *around(table, i, j))
    end
  end
  table
end

def subsequence(first, second)
  table = fill(first, second, 0) do |same, diag, nearby|
    same ? diag + 1 : nearby.max
  end
  table.last.last
end

def substring(first, second)
  table = fill(first, second, 0) do |same, diag, _|
    same ? diag + 1 : 0
  end
  table.map(&:max).max
end

def edit_distance(first, second)
  table = fill(first, second, 1) do |same, diag, nearby|
    same ? diag : 1 + [diag, *nearby].min
  end
  table.last.last
end

[%w[fosh fish], %w[fosh fort], %w[hish fish]].each do |one, other|
  puts "#{one} x #{other}  subseq=#{subsequence(one, other)} " \
       "substring=#{substring(one, other)} edit=#{edit_distance(one, other)}"
end
```

```output
fosh x fish  subseq=3 substring=2 edit=1
fosh x fort  subseq=2 substring=2 edit=2
hish x fish  subseq=3 substring=3 edit=1
```

```notes
4 = "Turning \"fos\" into the empty word costs 3 deletions."
26 = "Subsequence: keeps what it had."
33 = "Substring: the contiguous piece was broken."
40 = "Edit: pay 1 and keep the cheapest operation."
```

```cpp name=words.cpp
#include <algorithm>
#include <cstddef>
#include <print>
#include <string>
#include <vector>

void compare(const std::string& a, const std::string& b) {
    const std::size_t m = a.size(), n = b.size();
    std::vector<std::vector<int>> seq(m + 1, std::vector<int>(n + 1, 0));
    auto sub = seq;
    auto ed = seq;
    for (std::size_t i = 0; i <= m; ++i)
        ed[i][0] = static_cast<int>(i);
    for (std::size_t j = 0; j <= n; ++j)
        ed[0][j] = static_cast<int>(j);
    int longest = 0;
    for (std::size_t i = 1; i <= m; ++i) {
        for (std::size_t j = 1; j <= n; ++j) {
            const int diag = ed[i - 1][j - 1];
            const int up = ed[i - 1][j];
            const int left = ed[i][j - 1];
            if (a[i - 1] == b[j - 1]) {
                seq[i][j] = seq[i - 1][j - 1] + 1;
                sub[i][j] = sub[i - 1][j - 1] + 1;
                ed[i][j] = diag;
            } else {
                seq[i][j] = std::max(seq[i - 1][j], seq[i][j - 1]);
                sub[i][j] = 0;
                ed[i][j] = 1 + std::min({diag, up, left});
            }
            longest = std::max(longest, sub[i][j]);
        }
    }
    std::println("{} x {}  subseq={} substring={} edit={}", a, b, seq[m][n], longest, ed[m][n]);
}

int main() {
    compare("fosh", "fish");
    compare("fosh", "fort");
    compare("hish", "fish");
}
```

```output
fosh x fish  subseq=3 substring=2 edit=1
fosh x fort  subseq=2 substring=2 edit=2
hish x fish  subseq=3 substring=3 edit=1
```

```notes
13 = "Turning \"fos\", the start of fosh, into the empty word: 3 removals."
27 = "Subsequence: gains no letter, but loses nothing it already had."
28 = "Substring: the glued piece was interrupted."
29 = "Edit: pays 1, keeps the cheapest operation."
```

```panel
kind = "list"
title = "In the backend"
items = [
  "`git diff` is the common subsequence between lines. Git uses Myers' algorithm, the same idea, more efficient.",
  "\"Did you mean\" and fuzzy search are edit distance.",
]
```

## incidente-sugestao.txt

{{quiz:c2-incident-1}}

# One row only, from above or from below

- Each row only reads the one above: an array of W + 1, back to front, gives O(W) memory.
- Front to back, the leftover already has the current item, and it goes in again.
- To know which items went in, I keep the whole table and walk back from the last cell.
- Top-down computes only what it reaches but uses the stack; bottom-up has no stack and lets me throw rows away.

## ideia.md

```md
# One row only, from above or from below
- Each row only reads the one above: **an array of W + 1**, rewritten for each item. Memory O(W).
- Walk w **from the largest capacity to the smallest**, so the leftover still comes from the row above.
- The price: without the rows above, **there is no way back**.
- **Top-down**: the natural recursion, with a `Map` that writes down each answer (memoization).
- **Bottom-up**: loops from the smallest cell to the largest, as in `Knapsack.java`.
- In Spring, `@Cacheable` writes down a service's answers. It is only safe if the answer depends **only on the arguments**.
```

```notes
5 = "It is the annotated fib from the recursion master, now with two indexes: the Map key is (i, w)."
```

```panel
kind = "table"
title = "Top-down or bottom-up"
caption = "Same Big O. In an interview: I explain top-down, then convert."
header = ["", "Top-down", "Bottom-up"]
rows = [
  ["Computes", "only the states reached", "the whole table"],
  ["Stack", "one level per item: can hit `StackOverflowError`", "none"],
  ["Memory", "the Map of states", "can discard rows"],
  ["When", "many unreachable states", "dense table or deep recursion"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## KnapsackMemo.java

```java
import java.util.*;

public class KnapsackMemo {
    static int[] weight = {1000, 4000, 3000}; // g
    static int[] value = {1500, 3000, 2000};
    static Map<String, Integer> memo =
        new HashMap<>();

    // best value with the first i items in w
    static int best(int i, int w) {
        if (i == 0 || w == 0) return 0; // edge
        String key = i + "," + w;
        Integer saved = memo.get(key);
        if (saved != null) return saved;
        int p = weight[i - 1];
        int r = best(i - 1, w);         // (A)
        if (p <= w) r = Math.max(r,
            value[i - 1] + best(i - 1, w - p));
        memo.put(key, r);
        return r;
    }

    public static void main(String[] args) {
        int W = 4000, n = weight.length;
        System.out.println("best: R$ "
            + best(n, W));
        System.out.println("states computed: "
            + memo.size());
        System.out.println(String.format(
            Locale.US,
            "table cells: %,d",
            (n + 1) * (W + 1)));
    }
}
```

```output
best: R$ 3500
states computed: 5
table cells: 16,004
```

```notes
4 = "The same knapsack, in grams: the table would have 4,001 columns per row."
14 = "Already written down? Return it without recomputing."
16 = "Each item is one stack level: with tens of thousands of items, StackOverflowError."
```

```rust name=knapsack_memo.rs
use std::collections::HashMap;

const WEIGHT: [usize; 3] = [1000, 4000, 3000]; // g
const VALUE: [u32; 3] = [1500, 3000, 2000];

// best value with the first i items in w
fn best(i: usize, w: usize, memo: &mut HashMap<(usize, usize), u32>) -> u32 {
    if i == 0 || w == 0 {
        return 0; // edge
    }
    if let Some(&saved) = memo.get(&(i, w)) {
        return saved;
    }
    let p = WEIGHT[i - 1];
    let mut r = best(i - 1, w, memo); // (A)
    if p <= w {
        r = r.max(VALUE[i - 1] + best(i - 1, w - p, memo));
    }
    memo.insert((i, w), r);
    r
}

fn main() {
    let cap = 4000;
    let n = WEIGHT.len();
    let mut memo = HashMap::new();
    println!("best: R$ {}", best(n, cap, &mut memo));
    println!("states computed: {}", memo.len());
    println!("table cells: {}", (n + 1) * (cap + 1));
}
```

```output
best: R$ 3500
states computed: 5
table cells: 16004
```

```notes
3 = "The same knapsack, in grams: the table would have 4001 columns per row."
11 = "Already written down? Return it without recomputing."
15 = "Each item is one stack level: with too many items, the stack overflows."
```

```python name=knapsack_memo.py
from functools import cache

WEIGHTS = (1000, 4000, 3000)  # g
VALUES = (1500, 3000, 2000)


# best value with the first i items in w
@cache
def best(i, w):
    if i == 0 or w == 0:
        return 0  # edge
    weight = WEIGHTS[i - 1]
    result = best(i - 1, w)  # (A)
    if weight <= w:
        result = max(result, VALUES[i - 1] + best(i - 1, w - weight))
    return result


capacity = 4000
print(f"best: R$ {best(len(WEIGHTS), capacity)}")
# cached calls, edges (i == 0 or w == 0) included
states = best.cache_info().currsize
print(f"cached calls: {states}")
print(f"table cells: {(len(WEIGHTS) + 1) * (capacity + 1):,}")
```

```output
best: R$ 3500
cached calls: 10
table cells: 16,004
```

```notes
3 = "The same knapsack, in grams: the table would have 4,001 columns per row."
8 = "`@cache` writes down each answer, keyed by the arguments: called again, it returns without recomputing."
15 = "Each item is one stack level: with about a thousand items, Python raises `RecursionError`."
```

```go name=knapsack_memo.go
package main

import "fmt"

var (
	weights = []int{1000, 4000, 3000} // g
	values  = []int{1500, 3000, 2000}
)

type state struct{ i, w int }

// best value with the first i items in w
func best(i, w int, memo map[state]int) int {
	if i == 0 || w == 0 {
		return 0 // edge
	}
	k := state{i, w}
	if v, ok := memo[k]; ok {
		return v
	}
	p := weights[i-1]
	r := best(i-1, w, memo) // (A)
	if p <= w {
		r = max(r, values[i-1]+best(i-1, w-p, memo))
	}
	memo[k] = r
	return r
}

func main() {
	capacity, n := 4000, len(weights)
	memo := map[state]int{}
	fmt.Println("best: R$", best(n, capacity, memo))
	fmt.Println("states computed:", len(memo))
	fmt.Println("table cells:", (n+1)*(capacity+1))
}
```

```output
best: R$ 3500
states computed: 5
table cells: 16004
```

```notes
6 = "The same knapsack, in grams: the table would have 4,001 columns per row."
18 = "Already written down? Return it without recomputing."
22 = "Each item is one stack level: the goroutine stack grows as needed, up to 1 GB by default on 64-bit."
```

```typescript name=knapsack-memo.ts
const WEIGHTS = [1000, 4000, 3000]; // g
const VALUES = [1500, 3000, 2000];
const memo = new Map<string, number>();

// best value with the first i items in w
function best(i: number, w: number): number {
  if (i === 0 || w === 0) return 0; // edge
  const key = `${i},${w}`; // text: two equal arrays are two keys
  const saved = memo.get(key);
  if (saved !== undefined) return saved;
  const weight = WEIGHTS[i - 1];
  let result = best(i - 1, w); // (A)
  if (weight <= w) {
    result = Math.max(result, VALUES[i - 1] + best(i - 1, w - weight));
  }
  memo.set(key, result);
  return result;
}

const capacity = 4000;
console.log(`best: R$ ${best(WEIGHTS.length, capacity)}`);
console.log(`states computed: ${memo.size}`);
const cells = (WEIGHTS.length + 1) * (capacity + 1);
console.log(`table cells: ${cells.toLocaleString("en-US")}`);
```

```output
best: R$ 3500
states computed: 5
table cells: 16,004
```

```notes
1 = "In grams: 4,001 columns per row."
10 = "A stored 0 counts too."
12 = "One stack level per item: thousands raise `RangeError`."
```

```kotlin name=knapsack_memo.kt
import java.util.Locale

val weights = intArrayOf(1000, 4000, 3000) // g
val values = intArrayOf(1500, 3000, 2000)
val memo = mutableMapOf<Pair<Int, Int>, Int>()

// best value with the first i items in w
fun best(i: Int, w: Int): Int {
    if (i == 0 || w == 0) return 0 // edge
    return memo.getOrPut(i to w) {
        val weight = weights[i - 1]
        val without = best(i - 1, w) // (A)
        if (weight > w) without
        else maxOf(without, values[i - 1] + best(i - 1, w - weight))
    }
}

fun main() {
    val cap = 4000
    val n = weights.size
    println("best: R$ ${best(n, cap)}")
    println("states computed: ${memo.size}")
    val cells = (n + 1) * (cap + 1)
    println("table cells: %,d".format(Locale.US, cells))
}
```

```output
best: R$ 3500
states computed: 5
table cells: 16,004
```

```notes
3 = "The same knapsack, in grams: the table would have 4,001 columns per row."
10 = "Already written down? `getOrPut` returns it; else it runs the block and saves the result. A Pair key compares by value."
12 = "Each item is one stack level: with tens of thousands of items, StackOverflowError."
```

```ruby name=knapsack_memo.rb
WEIGHTS = [1000, 4000, 3000].freeze # g
VALUES = [1500, 3000, 2000].freeze

# best value with the first i items in w;
# the block only runs when the key is not there yet
best = Hash.new do |memo, (i, w)|
  next memo[[i, w]] = 0 if i.zero? || w.zero? # edge

  weight = WEIGHTS[i - 1]
  result = memo[[i - 1, w]] # (A)
  if weight <= w
    with_item = VALUES[i - 1] + memo[[i - 1, w - weight]]
    result = [result, with_item].max
  end
  memo[[i, w]] = result
end

capacity = 4000
puts "best: R$ #{best[[WEIGHTS.size, capacity]]}"
# keys in the memo, edges included (i == 0 or w == 0)
puts "keys in the memo: #{best.size}"
cells = (WEIGHTS.size + 1) * (capacity + 1)
puts "table cells: #{cells.to_s.reverse.scan(/\d{1,3}/).join(",").reverse}"
```

```output
best: R$ 3500
keys in the memo: 10
table cells: 16,004
```

```notes
1 = "The same knapsack, in grams: the table would have 4,001 columns per row."
6 = "The `Hash.new` block only runs when the key is missing. The key `[i, w]` is an array, compared by content."
10 = "Each item is one stack level: with tens of thousands of items, SystemStackError."
```

```cpp name=knapsack_memo.cpp
#include <algorithm>
#include <map>
#include <print>
#include <string>
#include <utility>
#include <vector>

const std::vector<int> weight = {1000, 4000, 3000}; // g
const std::vector<int> value = {1500, 3000, 2000};
std::map<std::pair<int, int>, int> memo;

// best value with the first i items in w
int best(int i, int w) {
    if (i == 0 || w == 0)
        return 0; // edge
    const std::pair key{i, w};
    if (auto saved = memo.find(key); saved != memo.end()) {
        return saved->second;
    }
    const int p = weight[i - 1];
    int r = best(i - 1, w); // (A)
    if (p <= w)
        r = std::max(r, value[i - 1] + best(i - 1, w - p));
    memo[key] = r;
    return r;
}

// thousands separator, set by hand
std::string grouped(long long v) {
    std::string s = std::to_string(v);
    for (int at = static_cast<int>(s.size()) - 3; at > 0; at -= 3) {
        s.insert(at, 1, ',');
    }
    return s;
}

int main() {
    const int W = 4000, n = static_cast<int>(weight.size());
    std::println("best: R$ {}", best(n, W));
    std::println("states computed: {}", memo.size());
    std::println("table cells: {}", grouped((n + 1) * (W + 1)));
}
```

```output
best: R$ 3500
states computed: 5
table cells: 16,004
```

```notes
8 = "The same knapsack, in grams: the table would have 4,001 columns per row."
17 = "Already written down? Return it without recomputing."
21 = "Each item is one recursion level: with too many items, the stack overflows."
```

# When the table does not fit

- Choosing what fits in a budget or a time window is a knapsack: the limit becomes a column.
- O(n × W) depends on the value of W, not on the size of the input: it is pseudo-polynomial.
- A budget in cents becomes 800 GB and OutOfMemoryError; I use a coarser unit, the table by value, or a solver.

## ideia.md

```md
# When the table does not fit
- Campaigns in a budget, jobs in a maintenance window: it is the **knapsack by another name**.
- The table has n × W cells, and W is the **value** of the capacity, not how many items there are.
- That is why O(n × W) is **pseudo-polynomial**.
- Ways out: a coarser unit, accepting rounding; table by value; or an optimization solver.
```

```notes
4 = "One more digit in W multiplies the table by 10; one more item only adds a row."
```

```panel
kind = "table"
title = "The same knapsack in three units"
caption = "200 campaigns, 4 bytes a cell (8 doubles it). The single row of ch. 3 divides by 200, but loses the list."
header = ["Unit", "Columns per row", "Table memory"]
rows = [
  ["cents", "1,000,000,001", "≈ 804 GB"],
  ["reais", "10,000,001", "≈ 8 GB"],
  ["thousands of reais", "10,001", "≈ 8 MB"],
]
```

## incidente-orcamento.log

{{quiz:c4-incident-1}}

# Going deeper: what the interviewer digs into

- With small values and huge weights, the column becomes the value and the cell holds the smallest weight.
- If one item changes the cost of another, the subproblems stop being independent and the table is wrong.
- Fractional is solved by greedy on value/kg; the 0/1 is not.

## KnapsackByValue.java

```java
import java.util.*;

public class KnapsackByValue {
    public static void main(String[] args) {
        // weights in mg, values in hundreds of R$
        int[] weight =
            {1_000_000, 4_000_000, 3_000_000};
        int[] value = {15, 30, 20};
        long W = 4_000_000;
        int sum = Arrays.stream(value).sum();
        // minWeight[v]: smallest weight that adds up to value v
        long[] minWeight = new long[sum + 1];
        Arrays.fill(minWeight, Long.MAX_VALUE);
        minWeight[0] = 0;
        for (int i = 0; i < weight.length; i++)
            for (int v = sum; v >= value[i]; v--) {
                long s = minWeight[v - value[i]];
                if (s == Long.MAX_VALUE) continue;
                minWeight[v] = Math.min(minWeight[v],
                    s + weight[i]);
            }
        int best = 0;
        for (int v = 0; v <= sum; v++)
            if (minWeight[v] <= W) best = v;
        System.out.println(String.format(
            Locale.US,
            "columns: %,d instead of %,d",
            sum + 1, W + 1));
        System.out.println("best: R$ "
            + best * 100);
    }
}
```

```output
columns: 66 instead of 4,000,001
best: R$ 3500
```

```notes
14 = "Minimum weight to reach value 0 is 0; the rest starts unreachable."
16 = "Back to front, like the single row of ch. 3: each item goes in once."
24 = "The answer: the largest v with minWeight[v] <= W."
```

```rust name=knapsack_by_value.rs
fn main() {
    // weights in mg, values in hundreds of R$
    let weight: [u64; 3] = [1_000_000, 4_000_000, 3_000_000];
    let value: [usize; 3] = [15, 30, 20];
    let cap: u64 = 4_000_000;
    let sum: usize = value.iter().sum();
    // min_weight[v]: smallest weight that adds up to value v
    let mut min_weight = vec![u64::MAX; sum + 1];
    min_weight[0] = 0;
    for i in 0..weight.len() {
        for v in (value[i]..=sum).rev() {
            let s = min_weight[v - value[i]];
            if s == u64::MAX {
                continue;
            }
            min_weight[v] = min_weight[v].min(s + weight[i]);
        }
    }
    let mut best = 0;
    for v in 0..=sum {
        if min_weight[v] <= cap {
            best = v;
        }
    }
    println!("columns: {} instead of {}", sum + 1, cap + 1);
    println!("best: R$ {}", best * 100);
}
```

```output
columns: 66 instead of 4000001
best: R$ 3500
```

```notes
9 = "Minimum weight to reach value 0 is 0; the rest starts unreachable."
11 = "Back to front, like the single row of ch. 3: each item goes in once."
21 = "The answer: the largest v with min_weight[v] <= cap."
```

```python name=knapsack_by_value.py
from math import inf

# weights in mg, values in hundreds of R$
weights = [1_000_000, 4_000_000, 3_000_000]
values = [15, 30, 20]
capacity = 4_000_000
total = sum(values)

# min_weight[v]: smallest weight that adds up to value v
min_weight = [0] + [inf] * total
for weight, value in zip(weights, values):
    for v in range(total, value - 1, -1):
        min_weight[v] = min(min_weight[v], min_weight[v - value] + weight)

best = max(v for v, w in enumerate(min_weight) if w <= capacity)
print(f"columns: {total + 1:,} instead of {capacity + 1:,}")
print(f"best: R$ {best * 100}")
```

```output
columns: 66 instead of 4,000,001
best: R$ 3500
```

```notes
10 = "Minimum weight to reach value 0 is 0; the rest starts unreachable."
12 = "Back to front, like the single row of ch. 3: each item goes in once."
15 = "The answer: the largest v with min_weight[v] <= capacity."
```

```go name=knapsack_by_value.go
package main

import (
	"fmt"
	"math"
)

func main() {
	// weights in mg, values in hundreds of R$
	weights := []int{1_000_000, 4_000_000, 3_000_000}
	values := []int{15, 30, 20}
	capacity := 4_000_000
	total := 0
	for _, value := range values {
		total += value
	}
	// minWeight[v]: smallest weight that adds up to value v
	minWeight := make([]int, total+1)
	for v := 1; v <= total; v++ {
		minWeight[v] = math.MaxInt
	}
	for i, weight := range weights {
		for v := total; v >= values[i]; v-- {
			s := minWeight[v-values[i]]
			if s == math.MaxInt {
				continue
			}
			minWeight[v] = min(minWeight[v], s+weight)
		}
	}
	best := 0
	for v, p := range minWeight {
		if p <= capacity {
			best = v
		}
	}
	fmt.Printf("columns: %d instead of %d\n", total+1, capacity+1)
	fmt.Println("best: R$", best*100)
}
```

```output
columns: 66 instead of 4000001
best: R$ 3500
```

```notes
20 = "Minimum weight to reach value 0 is 0; the rest starts unreachable."
23 = "Back to front, like the single row of ch. 3: each item goes in once."
33 = "The answer: the largest v with minWeight[v] <= capacity."
```

```typescript name=knapsack-by-value.ts
// weights in mg, values in hundreds of R$
const weights = [1_000_000, 4_000_000, 3_000_000];
const values = [15, 30, 20];
const capacity = 4_000_000;
const total = values.reduce((sum, value) => sum + value, 0);

// minWeight[v]: smallest weight that adds up to value v
const minWeight = new Array<number>(total + 1).fill(Infinity);
minWeight[0] = 0;
values.forEach((value, item) => {
  for (let v = total; v >= value; v--) {
    const taken = minWeight[v - value] + weights[item];
    minWeight[v] = Math.min(minWeight[v], taken);
  }
});

const best = minWeight.findLastIndex((weight) => weight <= capacity);
const format = (n: number) => n.toLocaleString("en-US");
console.log(`columns: ${format(total + 1)} instead of ${format(capacity + 1)}`);
console.log(`best: R$ ${best * 100}`);
```

```output
columns: 66 instead of 4,000,001
best: R$ 3500
```

```notes
9 = "Minimum weight to reach value 0 is 0; the rest starts unreachable."
11 = "Back to front, like the single row of ch. 3: each item goes in once."
17 = "The answer: the largest v with minWeight[v] <= capacity."
```

```kotlin name=knapsack_by_value.kt
import java.util.Locale

fun main() {
    // weights in mg, values in hundreds of R$
    val weights = intArrayOf(1_000_000, 4_000_000, 3_000_000)
    val values = intArrayOf(15, 30, 20)
    val cap = 4_000_000L
    val sum = values.sum()
    // minWeight[v]: smallest weight that adds up to value v
    val minWeight = LongArray(sum + 1) { Long.MAX_VALUE }
    minWeight[0] = 0
    for ((i, value) in values.withIndex())
        for (v in sum downTo value) {
            val s = minWeight[v - value]
            if (s == Long.MAX_VALUE) continue
            minWeight[v] = minOf(minWeight[v], s + weights[i])
        }
    val best = minWeight.indexOfLast { it <= cap }
    println("columns: %,d instead of %,d".format(Locale.US, sum + 1, cap + 1))
    println("best: R$ ${best * 100}")
}
```

```output
columns: 66 instead of 4,000,001
best: R$ 3500
```

```notes
11 = "Minimum weight to reach value 0 is 0; the rest starts unreachable."
13 = "Back to front, like the single row of ch. 3: each item goes in once."
18 = "The answer: the largest v with minWeight[v] <= cap."
```

```ruby name=knapsack_by_value.rb
# weights in mg, values in hundreds of R$
weights = [1_000_000, 4_000_000, 3_000_000]
values = [15, 30, 20]
capacity = 4_000_000
sum = values.sum

# min_weight[v]: smallest weight that adds up to value v
min_weight = [0] + Array.new(sum, Float::INFINITY)
weights.zip(values) do |weight, value|
  sum.downto(value) do |v|
    min_weight[v] = [min_weight[v], min_weight[v - value] + weight].min
  end
end

best = min_weight.rindex { it <= capacity }
columns = (capacity + 1).to_s.reverse.scan(/\d{1,3}/).join(",").reverse
puts "columns: #{sum + 1} instead of #{columns}"
puts "best: R$ #{best * 100}"
```

```output
columns: 66 instead of 4,000,001
best: R$ 3500
```

```notes
8 = "The minimum weight to reach value 0 is 0; the rest starts unreachable."
10 = "Backwards, like the single row of ch. 3: each item goes in once."
15 = "The answer: the largest v with `min_weight[v]` <= capacity."
```

```cpp name=knapsack_by_value.cpp
#include <algorithm>
#include <limits>
#include <numeric>
#include <print>
#include <string>
#include <vector>

// thousands separator, set by hand
std::string grouped(long long v) {
    std::string s = std::to_string(v);
    for (int at = static_cast<int>(s.size()) - 3; at > 0; at -= 3) {
        s.insert(at, 1, ',');
    }
    return s;
}

int main() {
    // weights in mg, values in hundreds of R$
    const std::vector<int> weight = {1'000'000, 4'000'000, 3'000'000};
    const std::vector<int> value = {15, 30, 20};
    const long long W = 4'000'000;
    const int sum = std::accumulate(value.begin(), value.end(), 0);
    // min_weight[v]: smallest weight that adds up to value v
    constexpr long long none = std::numeric_limits<long long>::max();
    std::vector<long long> min_weight(sum + 1, none);
    min_weight[0] = 0;
    for (std::size_t i = 0; i < weight.size(); ++i) {
        for (int v = sum; v >= value[i]; --v) {
            const long long s = min_weight[v - value[i]];
            if (s == none)
                continue;
            min_weight[v] = std::min(min_weight[v], s + weight[i]);
        }
    }
    int best = 0;
    for (int v = 0; v <= sum; ++v) {
        if (min_weight[v] <= W)
            best = v;
    }
    std::println("columns: {} instead of {}", grouped(sum + 1), grouped(W + 1));
    std::println("best: R$ {}", best * 100);
}
```

```output
columns: 66 instead of 4,000,001
best: R$ 3500
```

```notes
26 = "Minimum weight to reach value 0 is 0; the rest starts unreachable."
28 = "Back to front, like the single row of ch. 3: each item goes in once."
37 = "The answer: the largest v with min_weight[v] <= W."
```

## ideia.md

```md
# When the table is wrong, and when it is not even needed
- **Dependent items**: the Eiffel Tower makes the Louvre cheaper, from 1.5 days to 1. The table is wrong.
- Each cell trusts that an item's value does not change with the others. Then it is a solver, not a table.
- **Fractional knapsack** (you can take a piece, like grains): greedy by value/kg is optimal.
- **Fuzzy search** does not run the edit table against every word: Elasticsearch (Lucene) uses Levenshtein automata.
- There, fuzziness goes up to 2 edits. AUTO: 0 up to 2 letters, 1 from 3 to 5, 2 above. A transposition counts 1.
```

```notes
4 = "In the 0/1 it is not: the item goes in whole, and the best ratio first can leave capacity another combination would fill."
```

```panel
kind = "table"
title = "Which tool"
header = ["Situation", "Tool"]
rows = [
  ["moderate integer weights", "table by weight"],
  ["small values, huge weights", "table by value"],
  ["fractional items", "greedy by value/kg"],
  ["dependent items or several constraints", "solver"],
  ["\"did you mean\" in a large catalog", "the index's fuzzy, not a Levenshtein loop"],
]
```
