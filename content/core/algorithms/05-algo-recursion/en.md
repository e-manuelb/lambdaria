+++
title = "Recursion and the call stack"
npc = "Mage Eco"
hello = [
  "Echo... echo... On this spiral staircase, each step calls the one below.",
  "But every echo ends somewhere. Forget that, and the tower brings you down.",
]
after = "Remember: say when to stop, and get closer with every call. The rest is echo."

[techniques.base-case]
name = "Base case and a smaller problem"
desc = "Every recursion needs a point to stop and a call that gets closer to it."

[techniques.explicit-stack]
name = "Explicit stack on the heap"
desc = "Recursion that goes too deep becomes a loop with a stack of your own, which lives on the heap (in Java, ArrayDeque)."

[techniques.memoized-fib]
name = "Write the answers down"
desc = "Plain Fibonacci redoes work, about 1.6ⁿ calls; writing down each fib(k) makes it O(n)."
+++

# When to stop and what shrinks

- Every recursion has a base case, which answers directly, and a recursive case, which calls itself with a smaller input. If the input doesn't shrink, it never reaches the base case.
- Each call pushes a frame onto the thread's stack: parameters, local variables and return address. Only the top works; the ones below wait, paused.
- When the top returns, its frame leaves and the caller continues from the line where it stopped. That's why the answers go down the stack.

## ideia.md

```md
# A smaller version of the same problem
- **Base case**: the input is so simple that the answer comes out directly, without calling anyone.
- **Recursive case**: the function calls itself with a **smaller** input, closer to the base case.
- Each call gets a **frame** on the thread's stack: parameters, local variables and return address.
- **Only the top works.** The frames below wait, paused.
```

```notes
4 = "The return address is the exact line in the caller where execution continues."
```

```panel
kind = "flow"
title = "fact(3) on the stack"
caption = "The way in pushes, the way back multiplies."
steps = [
  "push fact(3)",
  "push fact(2)",
  "push fact(1)",
  "pop fact(1) = 1",
  "pop fact(2) = 2 × 1",
  "pop fact(3) = 3 × 2 = 6",
]
```

## CallStack.java

```java
public class CallStack {
    static int fact(int x, String indent) {
        System.out.println(indent + "push fact("
            + x + ")");
        int r = (x == 1) ? 1
            : x * fact(x - 1, indent + "  ");
        System.out.println(indent + "pop  fact(" + x
            + ") = " + r);
        return r;
    }

    public static void main(String[] args) {
        fact(3, "");
    }
}
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
5 = "Base case: answers without calling anyone."
6 = "fact(3) pauses here: the `x *` only runs when fact(2) returns."
```

```rust name=call_stack.rs
fn fact(x: u32, indent: &str) -> u32 {
    println!("{indent}push fact({x})");
    let r = if x == 1 {
        1
    } else {
        x * fact(x - 1, &format!("{indent}  "))
    };
    println!("{indent}pop  fact({x}) = {r}");
    r
}

fn main() {
    fact(3, "");
}
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
4 = "Base case: answers without calling anyone."
6 = "fact(3) pauses here: the `x *` only runs when fact(2) returns."
```

```python name=call_stack.py
def fact(x, indent):
    print(f"{indent}push fact({x})")
    r = 1 if x == 1 else x * fact(x - 1, indent + "  ")
    print(f"{indent}pop  fact({x}) = {r}")
    return r


fact(3, "")
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
3 = "Base case and recursion on one line: fact(3) pauses here, and the `x *` only runs when fact(2) returns."
```

```go name=call_stack.go
package main

import "fmt"

func fact(x int, indent string) int {
	fmt.Printf("%spush fact(%d)\n", indent, x)
	r := 1
	if x > 1 {
		r = x * fact(x-1, indent+"  ")
	}
	fmt.Printf("%spop  fact(%d) = %d\n", indent, x, r)
	return r
}

func main() {
	fact(3, "")
}
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
8 = "Base case: at 1 the `if` is skipped and nobody else is called."
9 = "fact(3) pauses here: the `x *` only runs when fact(2) returns."
```

```typescript name=call-stack.ts
function fact(x: number, indent: string): number {
  console.log(`${indent}push fact(${x})`);
  const r = x === 1
    ? 1
    : x * fact(x - 1, `${indent}  `);
  console.log(`${indent}pop  fact(${x}) = ${r}`);
  return r;
}

fact(3, "");
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
4 = "Base case: answers without calling anyone."
5 = "fact(3) pauses here: the `x *` only runs when fact(2) returns."
```

```kotlin name=call_stack.kt
fun fact(x: Int, indent: String): Int {
    println("${indent}push fact($x)")
    val r = if (x == 1) 1
    else x * fact(x - 1, "$indent  ")
    println("${indent}pop  fact($x) = $r")
    return r
}

fun main() {
    fact(3, "")
}
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
3 = "Base case: answers without calling anyone."
4 = "fact(3) pauses here: the `x *` only runs when fact(2) returns."
```

```php name=call_stack.php
<?php

declare(strict_types=1);

function fact(int $x, string $indent): int
{
    echo "{$indent}push fact($x)\n";
    $r = $x === 1 ? 1
        : $x * fact($x - 1, "$indent  ");
    echo "{$indent}pop  fact($x) = $r\n";
    return $r;
}

fact(3, "");
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
8 = "Base case: answers without calling anyone."
9 = "fact(3) pauses here: the `$x *` only runs when fact(2) returns."
```

```cpp name=call_stack.cpp
#include <print>
#include <string>

int fact(int x, const std::string& indent) {
    std::println("{}push fact({})", indent, x);
    int r = (x == 1) ? 1 : x * fact(x - 1, indent + "  ");
    std::println("{}pop  fact({}) = {}", indent, x, r);
    return r;
}

int main() { fact(3, ""); }
```

```output
push fact(3)
  push fact(2)
    push fact(1)
    pop  fact(1) = 1
  pop  fact(2) = 2
pop  fact(3) = 6
```

```notes
5 = "Printed on the way in and on the way out of each call."
6 = "`x == 1` is the base case: the one call that doesn't call again."
```

## armadilha.java

{{quiz:c1-trap-1}}

# The stack has a bottom

- Each thread's stack has a fixed size (-Xss, usually 1 MB). Too many frames give StackOverflowError, an Error, not an Exception.
- Java doesn't eliminate tail calls. Use recursion only with small, bounded depth; a long list or a degenerate tree calls for a loop.
- Recursion is a stack the JVM looks after. With ArrayDeque, I look after it, on the heap, which is much bigger.
- A trace repeating the same cycle is recursion with no base case. In Spring: Jackson serializing a bidirectional entity; return a DTO.

## ideia.md

```md
# The stack has a bottom
- Each thread has its own stack, of fixed size: `-Xss`, usually 1 MB on 64-bit Linux.
- Filled up: **StackOverflowError**. It's an `Error`, not an `Exception`.
- An infinite loop doesn't fill the stack: it always uses the same frame.
- The JVM (Java Virtual Machine) doesn't eliminate tail calls: each level is a frame.
- The **stack trace** is the stack printed out, top first.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with `ArrayDeque`"],
  ["nested JSON (JavaScript Object Notation) from a third party", "unbounded", "loop"],
]
```

## incidente-json.log

{{quiz:c2-incident-1}}

## NestedSum.java

```java
import java.util.*;

public class NestedSum {
    static long recursive(List<?> list) {
        long total = 0;
        for (Object e : list) {
            if (e instanceof Integer n) total += n;
            else total += recursive((List<?>) e);
        }
        return total;
    }

    static long explicit(List<?> root) {
        var pending = new ArrayDeque<Object>();
        pending.push(root);
        long total = 0;
        while (!pending.isEmpty()) {
            Object e = pending.pop();
            if (e instanceof Integer n) total += n;
            else ((List<?>) e)
                .forEach(pending::push);
        }
        return total;
    }

    public static void main(String[] args) {
        // [1, [1, [1, ...]]] with 100,000 levels
        List<Object> root = new ArrayList<>();
        List<Object> current = root;
        for (int i = 0; i < 100_000; i++) {
            var child = new ArrayList<Object>();
            current.add(1);
            current.add(child);
            current = child;
        }
        try {
            System.out.println("recursive: "
                + recursive(root));
        } catch (StackOverflowError e) {
            System.out.println(
                "recursive: StackOverflowError");
        }
        System.out.println("explicit stack: "
            + explicit(root));
    }
}
```

```output
recursive: StackOverflowError
explicit stack: 100000
```

```notes
18 = "The same role as the call stack's pop, only on the heap."
27 = "Don't print the list: ArrayList's toString is recursive too."
39 = "Only for the demo: in production you don't catch an Error."
```

# A stack that aborts {track=rust}

- Each thread's stack has a fixed size: 2 MiB with `std::thread::spawn`, adjustable with `Builder::stack_size`. Too many frames abort the whole process with `stack overflow`: not a panic, and `catch_unwind` doesn't catch it.
- Rust doesn't promise tail-call elimination: a debug build keeps every frame. Use recursion only with small, bounded depth; otherwise, a loop.
- With a `Vec`, I look after the stack myself, on the heap, which is much bigger. Dropping a long chain of `Box` is recursive too.

## ideia.md

```md
# The stack has a bottom
- Each thread has its own stack, of fixed size: 2 MiB with `std::thread::spawn`.
- Filled up: the process **aborts** with `stack overflow`. It's not a panic: `catch_unwind` doesn't see it.
- Rust doesn't promise to eliminate tail calls: each level can be a frame.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with a `Vec`"],
  ["nested third-party data", "unbounded", "loop"],
]
```

## incidente-drop.log

{{quiz:c2-incident-2}}

## nested_sum.rs

```rust
enum Nested {
    Num(i64),
    List(Vec<Nested>),
}

fn recursive(e: &Nested, depth: usize) -> Option<i64> {
    if depth > 1_000 {
        return None;
    }
    match e {
        Nested::Num(n) => Some(*n),
        Nested::List(items) => items.iter().map(|i| recursive(i, depth + 1)).sum(),
    }
}

fn explicit(root: Nested) -> i64 {
    let mut pending = vec![root];
    let mut total = 0;
    while let Some(e) = pending.pop() {
        match e {
            Nested::Num(n) => total += n,
            Nested::List(items) => pending.extend(items),
        }
    }
    total
}

fn main() {
    // [1, [1, [1, ...]]] with 100,000 levels
    let mut root = Nested::List(vec![Nested::Num(1)]);
    for _ in 1..100_000 {
        root = Nested::List(vec![Nested::Num(1), root]);
    }
    match recursive(&root, 0) {
        Some(total) => println!("recursive: {total}"),
        None => println!("recursive: too deep"),
    }
    println!("explicit stack: {}", explicit(root));
}
```

```output
recursive: too deep
explicit stack: 100000
```

```notes
7 = "Without a limit, a deep input aborts the process: there is no error to catch."
19 = "The same role as the call stack's pop, only on the heap."
22 = "The items move out: nothing deep is left to drop."
```

# The stack has a limit {track=python}

- CPython caps recursion depth: 1,000 open calls by default (`sys.getrecursionlimit()`). Past it you get `RecursionError`, an ordinary exception: you can catch it and the process goes on.
- CPython doesn't eliminate tail calls. Use recursion only with small, bounded depth; a long list or a degenerate tree calls for a loop.
- With a `list` as a stack, I look after it myself, on the heap, which is much bigger.

## ideia.md

```md
# The stack has a limit
- CPython counts the open calls. The default ceiling is **1,000**.
- Past it: **RecursionError**, a subclass of `RuntimeError`. The frames unwind and the program can go on.
- `sys.setrecursionlimit(n)` changes the ceiling, for the whole interpreter.
- CPython doesn't eliminate tail calls: each level is a frame.
- The **traceback** is the stack printed out, the oldest call first.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with a `list`"],
  ["nested third-party data", "unbounded", "loop"],
]
```

## incidente-respostas.log

{{quiz:c2-incident-3}}

## nested_sum.py

```python
import sys


def recursive(item):
    total = 0
    for i in item:
        total += i if isinstance(i, int) else recursive(i)
    return total


def explicit(root):
    pending, total = [root], 0
    while pending:
        item = pending.pop()
        if isinstance(item, int):
            total += item
        else:
            pending.extend(item)
    return total


# [1, [1, [1, ...]]] with 100,000 levels
root = [1]
for _ in range(99_999):
    root = [1, root]
print(f"limit: {sys.getrecursionlimit()}")
try:
    print(f"recursive: {recursive(root)}")
except RecursionError as error:
    print(f"recursive: {type(error).__name__}")
print(f"explicit stack: {explicit(root)}")
```

```output
limit: 1000
recursive: RecursionError
explicit stack: 100000
```

```notes
7 = "With no case that stops before the ceiling, a deep input becomes a `RecursionError`."
14 = "The same role as the call stack's pop, only on the heap."
29 = "Only for the demo: catching it doesn't fix the deep recursion."
```

# A stack that grows {track=go}

- The goroutine stack grows, but only up to a ceiling.
- Depth from outside data needs a cap, or a loop with a slice.
- A trace repeating one cycle: recursion with no base case.

## ideia.md

```md
# The stack has a ceiling
- Each goroutine has its own stack: it starts at a few KB and **grows** when needed.
- The limit is **1 GB** by default on 64-bit (`debug.SetMaxStack` changes it).
- Past it: **`fatal error: stack overflow`**. Not a panic: `recover` doesn't see it.
- Go doesn't eliminate tail calls: each level keeps a frame.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with a slice"],
  ["nested third-party data", "unbounded", "loop or depth cap"],
]
```

## incidente-categoria.log

{{quiz:c2-incident-4}}

## nested_sum.go

```go
package main

import (
	"fmt"
	"runtime/debug"
)

func recursive(list []any) int {
	total := 0
	for _, e := range list {
		switch v := e.(type) {
		case int:
			total += v
		case []any:
			total += recursive(v)
		}
	}
	return total
}

func explicit(root []any) int {
	pending := []any{root}
	total := 0
	for len(pending) > 0 {
		e := pending[len(pending)-1]
		pending = pending[:len(pending)-1]
		switch v := e.(type) {
		case int:
			total += v
		case []any:
			pending = append(pending, v...)
		}
	}
	return total
}

func main() {
	// SetMaxStack returns the previous limit: read it and put it back
	limit := debug.SetMaxStack(1 << 30)
	debug.SetMaxStack(limit)
	fmt.Println("stack limit in bytes:", limit)

	// [1, [1, [1, ...]]] with 100,000 levels
	root := []any{1}
	for range 99_999 {
		root = []any{1, root}
	}
	fmt.Println("recursive:", recursive(root))
	fmt.Println("explicit stack:", explicit(root))
}
```

```output
stack limit in bytes: 1000000000
recursive: 100000
explicit stack: 100000
```

```notes
15 = "100,000 levels: the goroutine's stack just grows, and nothing fails."
26 = "The call stack's pop, on the heap."
39 = "1 GB, the default."
```

# The stack runs out {track=js-ts}

- Too many frames throw `RangeError`, which you can catch.
- Recursion only for small, bounded depth; otherwise, a loop.
- With an array as a stack, I use the heap, which is bigger.

## ideia.md

```md
# The stack runs out
- Each JavaScript thread has one stack, of limited size (`--stack-size`).
- Past it: **RangeError**. Bigger frames, fewer levels.
- V8 doesn't eliminate tail calls: each level is a frame.
- An `async` function runs on the same stack as any other until its first wait.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with an array"],
  ["nested third-party data", "unbounded", "loop"],
]
```

## incidente-emails.log

{{quiz:c2-incident-5}}

## nested-sum.ts

```typescript
type Nested = number | Nested[];

function recursive(item: Nested): number {
  if (typeof item === "number") return item;
  return item.reduce<number>((sum, child) => sum + recursive(child), 0);
}

function explicit(root: Nested): number {
  const pending: Nested[] = [root];
  let total = 0;
  while (pending.length > 0) {
    const item = pending.pop()!;
    if (typeof item === "number") total += item;
    else for (const child of item) pending.push(child);
  }
  return total;
}

// [1, [1, [1, ...]]] with 100,000 levels
let root: Nested = [1];
for (let i = 1; i < 100_000; i++) root = [1, root];

try {
  console.log("recursive:", recursive(root));
} catch (error) {
  const { name, message } = error as Error;
  console.log(`recursive: ${name}: ${message}`);
}
console.log("explicit stack:", explicit(root));
```

```output
recursive: RangeError: Maximum call stack size exceeded
explicit stack: 100000
```

```notes
5 = "A deep input ends in `RangeError`."
12 = "The stack's pop, on the heap."
25 = "Demo only: catching fixes nothing."
```

# A stack with a ceiling {track=kotlin}

- Kotlin on the JVM uses the thread's stack, of fixed size (-Xss). Too many frames give StackOverflowError, an Error, not an Exception.
- An ordinary function is not turned into a loop, even when the recursive call is the last thing; that takes `tailrec`. Use recursion only with small, bounded depth; a long list or a degenerate tree calls for a loop.
- With `ArrayDeque`, I look after the stack myself, on the heap, which is much bigger.

## ideia.md

```md
# The stack has a ceiling
- Each JVM thread has its own stack, of fixed size: `-Xss` sets it.
- Filled up: **StackOverflowError**. It's an `Error`, not an `Exception`.
- An infinite loop doesn't fill the stack: it always uses the same frame.
- Without `tailrec`, each recursive call is a new frame.
- The **stack trace** is the stack printed out, top first.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with `ArrayDeque`"],
  ["nested JSON (JavaScript Object Notation) from a third party", "unbounded", "loop"],
]
```

## incidente-cadastro.log

{{quiz:c2-incident-6}}

## nested_sum.kt

```kotlin
fun recursive(list: List<*>): Long {
    var total = 0L
    for (e in list) {
        if (e is Int) total += e
        else total += recursive(e as List<*>)
    }
    return total
}

fun explicit(root: List<*>): Long {
    val pending = ArrayDeque<Any?>()
    pending.addLast(root)
    var total = 0L
    while (pending.isNotEmpty()) {
        val e = pending.removeLast()
        if (e is Int) total += e
        else pending.addAll(e as List<*>)
    }
    return total
}

fun main() {
    // [1, [1, [1, ...]]] with 100,000 levels
    val root = mutableListOf<Any>()
    var current = root
    repeat(100_000) {
        val child = mutableListOf<Any>()
        current.add(1)
        current.add(child)
        current = child
    }
    try {
        println("recursive: ${recursive(root)}")
    } catch (e: StackOverflowError) {
        println("recursive: StackOverflowError")
    }
    println("explicit stack: ${explicit(root)}")
}
```

```output
recursive: StackOverflowError
explicit stack: 100000
```

```notes
15 = "The same role as the call stack's pop, only on the heap."
24 = "Don't print the list: its toString is recursive too."
34 = "Only for the demo: in production you don't catch an Error."
```

# A stack that goes on until memory ends {track=php}

- Plain PHP-to-PHP calls have no fixed depth: the ceiling is `memory_limit`, and reaching it is fatal.
- Calls through the engine (`__toString`, `array_map`) stop at `zend.max_allowed_stack_size` (8.3): Error.
- No tail-call elimination: recursion only with bounded depth; otherwise, a loop with an array as the stack.

## ideia.md

```md
# The ceiling is memory
- Each plain call takes a frame out of `memory_limit`.
- Filled up: **Allowed memory size exhausted**. `catch` doesn't see it.
- Even a call in last position opens a new frame.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with an array"],
  ["nested JSON (JavaScript Object Notation) from a third party", "unbounded", "loop"],
]
```

## incidente-importacao.log

{{quiz:c2-incident-7}}

## nested_sum.php

```php
<?php

declare(strict_types=1);

/** @param array<mixed> $list */
function recursive(array $list): int
{
    $total = 0;
    foreach ($list as $e) {
        $total += is_int($e) ? $e : recursive($e);
    }
    return $total;
}

/** @param array<mixed> $root */
function explicit(array $root): int
{
    $pending = [$root];
    $total = 0;
    while ($pending !== []) {
        $e = array_pop($pending);
        if (is_int($e)) {
            $total += $e;
        } else {
            array_push($pending, ...$e);
        }
    }
    return $total;
}

// [1, [1, [1, ...]]] with 100,000 levels
$root = [1];
for ($i = 1; $i < 100_000; $i++) {
    $root = [1, $root];
}

echo "recursive: ", recursive($root), "\n";
echo "explicit stack: ", explicit($root), "\n";
json_encode($root);
echo "json_encode: ", json_last_error_msg(), "\n";
```

```output
recursive: 100000
explicit stack: 100000
json_encode: Maximum stack depth exceeded
```

```notes
10 = "100,000 levels fit in 128 MB."
21 = "The call stack's pop, in your own array."
39 = "`json_encode` stops at 512 levels by default."
```

# A stack with no error to catch {track=c-cpp}

- Each thread's stack has a fixed size: on Linux the main thread usually gets 8 MiB (`ulimit -s`). Past it, in practice the process dies with a segmentation fault: it isn't an exception, and `catch (...)` never sees it.
- C++ doesn't promise tail-call elimination: an optimized build may do it, a debug build keeps the frames. Use recursion only with small, bounded depth; otherwise, a loop.
- With a `std::vector`, I look after the stack myself, on the heap, which is much bigger. Destroying a nested structure is recursive too.

## ideia.md

```md
# The stack has a bottom
- Each thread has its own stack, of fixed size: usually 8 MiB on the Linux main thread.
- Filled up: **segmentation fault**. There is no exception to catch.
- C++ doesn't promise to eliminate tail calls: each level can be a frame.
- In `gdb`, `bt` prints the stack, top first.
```

```panel
kind = "table"
title = "Recursion or loop?"
header = ["Input", "Depth", "Choice"]
rows = [
  ["balanced tree", "log n", "recursion"],
  ["list or degenerate tree", "n", "loop with `std::vector`"],
  ["nested third-party data", "unbounded", "loop"],
]
```

## incidente-indexacao.log

{{quiz:c2-incident-8}}

## nested_sum.cpp

```cpp
#include <optional>
#include <print>
#include <utility>
#include <vector>

struct Nested {
    bool is_list = false;
    long long number = 0;
    std::vector<Nested> items{};
};

std::optional<long long> recursive(const Nested& e, int depth) {
    if (depth > 1'000) {
        return std::nullopt;
    }
    if (!e.is_list) {
        return e.number;
    }
    long long total = 0;
    for (const Nested& item : e.items) {
        auto total_item = recursive(item, depth + 1);
        if (!total_item) {
            return std::nullopt;
        }
        total += *total_item;
    }
    return total;
}

long long explicit_stack(Nested root) {
    std::vector<Nested> pending;
    pending.push_back(std::move(root));
    long long total = 0;
    while (!pending.empty()) {
        Nested e = std::move(pending.back());
        pending.pop_back();
        if (!e.is_list) {
            total += e.number;
        }
        for (Nested& item : e.items) {
            pending.push_back(std::move(item));
        }
    }
    return total;
}

int main() {
    // [1, [1, [1, ...]]] with 100,000 levels
    Nested root{.is_list = true};
    root.items.push_back({.number = 1});
    for (int i = 1; i < 100'000; ++i) {
        Nested level{.is_list = true};
        level.items.push_back({.number = 1});
        level.items.push_back(std::move(root));
        root = std::move(level);
    }
    if (auto total = recursive(root, 0)) {
        std::println("recursive: {}", *total);
    } else {
        std::println("recursive: too deep");
    }
    std::println("explicit stack: {}", explicit_stack(std::move(root)));
}
```

```output
recursive: too deep
explicit stack: 100000
```

```notes
13 = "A depth limit answers \"too deep\" before the stack runs out."
35 = "The same role as the call stack's pop, only on the heap."
41 = "The items move out: nothing deep is left to destroy."
```

# Fibonacci: the cost is time, not stack

- fib(n) = fib(n-1) + fib(n-2) calls twice per call and redoes the same work: exponential time, close to O(2ⁿ).
- Fibonacci's stack never goes past n frames. The problem is time, not memory.
- Memoization cures it without leaving recursion: I write down each fib(k) in an array or HashMap the 1st time and read it the next times. Time drops to O(n).

## ideia.md

```md
# Two calls per call
- **fib(n) = fib(n-1) + fib(n-2)**, with fib(0) = 0 and fib(1) = 1.
- Each call fires two more, and nobody writes anything down.
- fib(5) computes fib(3) twice and fib(2) three times.
- **The stack grows up to n; the calls explode.**
```

```panel
kind = "bars"
title = "Calls to compute fib(n)"
caption = "Every 10 more multiplies the plain one by ~123. Memoization adds 20."
items = [
  { label = "plain, n = 10", value = 177.0, color = "erro", text = "177" },
  { label = "plain, n = 20", value = 21891.0, color = "erro", text = "21,891" },
  { label = "plain, n = 30", value = 2692537.0, color = "erro", text = "2,692,537" },
  { label = "memo, n = 10", value = 19.0, color = "ok", text = "19" },
  { label = "memo, n = 20", value = 39.0, color = "ok", text = "39" },
  { label = "memo, n = 30", value = 59.0, color = "ok", text = "59" },
]
```

## Fibonacci.java

```java
import java.util.HashMap;

public class Fibonacci {
    static long calls = 0;

    static long fib(int n) {
        calls++;
        if (n < 2) return n;      // base case
        return fib(n - 1) + fib(n - 2);
    }

    static long fibWithLoop(int n) {
        long a = 0, b = 1;
        for (int round = 0; round < n; round++) {
            long next = a + b;
            a = b;
            b = next;
        }
        return a;
    }

    static HashMap<Integer, Long> notebook =
        new HashMap<>();

    static long fibMemo(int n) {
        calls++;
        if (n < 2) return n;
        if (notebook.containsKey(n)) {
            return notebook.get(n);
        }
        long answer =
            fibMemo(n - 1) + fibMemo(n - 2);
        notebook.put(n, answer);
        return answer;
    }

    public static void main(String[] args) {
        System.out.println(
            " n |   answer |   plain | memo | loop");
        for (int n : new int[] {10, 20, 30}) {
            calls = 0;
            long r = fib(n);
            long plain = calls;
            calls = 0;
            notebook.clear();
            fibMemo(n);
            System.out.printf(
                "%2d | %8d | %7d | %4d | %d%n",
                n, r, plain, calls, n);
        }
        System.out.println("fibWithLoop(90) = "
            + fibWithLoop(90));
    }
}
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibWithLoop(90) = 2880067194370816120
```

```notes
6 = "`long`: fib(47) no longer fits in an int."
9 = "Two calls: the tree doubles at each level."
28 = "Already computed? Just read it: each fib(k) is computed once."
```

```rust name=fibonacci.rs
use std::collections::HashMap;

fn fib(n: u32, calls: &mut u64) -> u64 {
    *calls += 1;
    if n < 2 {
        return n as u64; // base case
    }
    fib(n - 1, calls) + fib(n - 2, calls)
}

fn fib_with_loop(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

fn fib_memo(n: u32, notebook: &mut HashMap<u32, u64>, calls: &mut u64) -> u64 {
    *calls += 1;
    if n < 2 {
        return n as u64;
    }
    if let Some(&known) = notebook.get(&n) {
        return known;
    }
    let answer = fib_memo(n - 1, notebook, calls) + fib_memo(n - 2, notebook, calls);
    notebook.insert(n, answer);
    answer
}

fn main() {
    println!(" n |   answer |   plain | memo | loop");
    for n in [10, 20, 30] {
        let mut plain = 0;
        let r = fib(n, &mut plain);
        let mut memo = 0;
        fib_memo(n, &mut HashMap::new(), &mut memo);
        println!("{n:2} | {r:8} | {plain:7} | {memo:4} | {n}");
    }
    println!("fib_with_loop(90) = {}", fib_with_loop(90));
}
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fib_with_loop(90) = 2880067194370816120
```

```notes
3 = "`u64`: fib(48) no longer fits in a u32."
8 = "Two calls: the tree doubles at each level."
24 = "Already computed? Just read it: each fib(k) is computed once."
```

```python name=fibonacci.py
def fib(n, calls):
    calls[0] += 1
    if n < 2:
        return n  # base case
    return fib(n - 1, calls) + fib(n - 2, calls)


def fib_with_loop(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def fib_memo(n, notebook, calls):
    calls[0] += 1
    if n < 2:
        return n
    if n in notebook:
        return notebook[n]
    answer = fib_memo(n - 1, notebook, calls) + fib_memo(n - 2, notebook, calls)
    notebook[n] = answer
    return answer


print(" n |   answer |   plain | memo | loop")
for n in (10, 20, 30):
    plain, memo = [0], [0]
    result = fib(n, plain)
    fib_memo(n, {}, memo)
    print(f"{n:2} | {result:8} | {plain[0]:7} | {memo[0]:4} | {n}")
print(f"fib_with_loop(90) = {fib_with_loop(90)}")
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fib_with_loop(90) = 2880067194370816120
```

```notes
5 = "Two calls: the tree doubles at each level."
11 = "`int` has no ceiling: the result stays exact."
20 = "Already computed? Just read it. In real code, `functools.cache` keeps this dict for you."
```

```go name=fibonacci.go
package main

import "fmt"

var calls int

func fib(n int) int {
	calls++
	if n < 2 {
		return n // base case
	}
	return fib(n-1) + fib(n-2)
}

func fibWithLoop(n int) int {
	a, b := 0, 1
	for range n {
		a, b = b, a+b
	}
	return a
}

var notebook = map[int]int{}

func fibMemo(n int) int {
	calls++
	if n < 2 {
		return n
	}
	if known, ok := notebook[n]; ok {
		return known
	}
	answer := fibMemo(n-1) + fibMemo(n-2)
	notebook[n] = answer
	return answer
}

func main() {
	fmt.Println(" n |   answer |   plain | memo | loop")
	for _, n := range []int{10, 20, 30} {
		calls = 0
		r := fib(n)
		plain := calls
		calls = 0
		clear(notebook)
		fibMemo(n)
		fmt.Printf("%2d | %8d | %7d | %4d | %d\n", n, r, plain, calls, n)
	}
	fmt.Println("fibWithLoop(90) =", fibWithLoop(90))
}
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibWithLoop(90) = 2880067194370816120
```

```notes
7 = "`int` has 64 bits here; in 32 bits, fib(47) would not fit."
12 = "Two calls: the tree doubles at each level."
30 = "Already computed? Just read it: each fib(k) is computed once."
```

```typescript name=fibonacci.ts
let calls = 0;

function fib(n: number): number {
  calls++;
  if (n < 2) return n; // base case
  return fib(n - 1) + fib(n - 2);
}

function fibWithLoop(n: number): bigint {
  let [a, b] = [0n, 1n];
  for (let i = 0; i < n; i++) [a, b] = [b, a + b];
  return a;
}

function fibMemo(n: number, notebook = new Map<number, number>()): number {
  calls++;
  if (n < 2) return n;
  const known = notebook.get(n);
  if (known !== undefined) return known;
  const answer = fibMemo(n - 1, notebook) + fibMemo(n - 2, notebook);
  notebook.set(n, answer);
  return answer;
}

console.log(" n |   answer |   plain | memo | loop");
const cell = (value: number, width: number) =>
  String(value).padStart(width);
for (const n of [10, 20, 30]) {
  calls = 0;
  const result = fib(n);
  const plain = calls;
  calls = 0;
  fibMemo(n);
  console.log(
    [
      cell(n, 2), cell(result, 8),
      cell(plain, 7), cell(calls, 4), n,
    ].join(" | "),
  );
}
console.log(`fibWithLoop(90) = ${fibWithLoop(90)}`);
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibWithLoop(90) = 2880067194370816120
```

```notes
9 = "`bigint`: fib(90) no longer fits exactly in a `number`."
6 = "Two calls: the tree doubles at each level."
19 = "Already computed? Just read it: each fib(k) is computed once."
```

```kotlin name=fibonacci.kt
var calls = 0L

fun fib(n: Int): Long {
    calls++
    if (n < 2) return n.toLong() // base case
    return fib(n - 1) + fib(n - 2)
}

fun fibWithLoop(n: Int): Long {
    var a = 0L
    var b = 1L
    repeat(n) {
        val next = a + b
        a = b
        b = next
    }
    return a
}

val notebook = HashMap<Int, Long>()

fun fibMemo(n: Int): Long {
    calls++
    if (n < 2) return n.toLong()
    notebook[n]?.let { return it }
    val answer = fibMemo(n - 1) + fibMemo(n - 2)
    notebook[n] = answer
    return answer
}

fun main() {
    println(" n |   answer |   plain | memo | loop")
    for (n in listOf(10, 20, 30)) {
        calls = 0
        val r = fib(n)
        val plain = calls
        calls = 0
        notebook.clear()
        fibMemo(n)
        println("%2d | %8d | %7d | %4d | %d".format(n, r, plain, calls, n))
    }
    println("fibWithLoop(90) = ${fibWithLoop(90)}")
}
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibWithLoop(90) = 2880067194370816120
```

```notes
3 = "`Long`: fib(47) no longer fits in an `Int`."
6 = "Two calls: the tree doubles at each level."
25 = "Already computed? `?.let` hands it back: each fib(k) is computed once."
```

```php name=fibonacci.php
<?php

declare(strict_types=1);

function fib(int $n, int &$calls): int
{
    $calls++;
    if ($n < 2) {
        return $n; // base case
    }
    return fib($n - 1, $calls) + fib($n - 2, $calls);
}

function fibWithLoop(int $n): int
{
    [$a, $b] = [0, 1];
    for ($i = 0; $i < $n; $i++) {
        [$a, $b] = [$b, $a + $b];
    }
    return $a;
}

/** @param array<int, int> $notebook */
function fibMemo(int $n, array &$notebook, int &$calls): int
{
    $calls++;
    if ($n < 2) {
        return $n;
    }
    if (isset($notebook[$n])) {
        return $notebook[$n];
    }
    $answer = fibMemo($n - 1, $notebook, $calls)
        + fibMemo($n - 2, $notebook, $calls);
    $notebook[$n] = $answer;
    return $answer;
}

echo " n |   answer |   plain | memo | loop\n";
foreach ([10, 20, 30] as $n) {
    $plain = 0;
    $result = fib($n, $plain);
    $memo = 0;
    $notebook = [];
    fibMemo($n, $notebook, $memo);
    printf("%2d | %8d | %7d | %4d | %d\n", $n, $result, $plain, $memo, $n);
}
echo "fibWithLoop(90) = ", fibWithLoop(90), "\n";
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibWithLoop(90) = 2880067194370816120
```

```notes
5 = "`&$calls`: passed by reference, so every call adds to the same counter."
11 = "Two calls: the tree doubles at each level."
18 = "`int` has 64 bits on a 64-bit PHP: past fib(92) the sum turns into a `float`."
30 = "Already computed? Just read it: each fib(k) is computed once."
```

```cpp name=fibonacci.cpp
#include <print>
#include <unordered_map>

long long calls = 0;

long long fib(int n) {
    ++calls;
    if (n < 2) {
        return n; // base case
    }
    return fib(n - 1) + fib(n - 2);
}

long long fib_with_loop(int n) {
    long long a = 0;
    long long b = 1;
    for (int round = 0; round < n; ++round) {
        long long next = a + b;
        a = b;
        b = next;
    }
    return a;
}

std::unordered_map<int, long long> notebook;

long long fib_memo(int n) {
    ++calls;
    if (n < 2) {
        return n;
    }
    if (auto it = notebook.find(n); it != notebook.end()) {
        return it->second;
    }
    long long answer = fib_memo(n - 1) + fib_memo(n - 2);
    notebook[n] = answer;
    return answer;
}

int main() {
    std::println(" n |   answer |   plain | memo | loop");
    for (int n : {10, 20, 30}) {
        calls = 0;
        long long result = fib(n);
        long long plain = calls;
        calls = 0;
        notebook.clear();
        fib_memo(n);
        std::println("{:2} | {:8} | {:7} | {:4} | {}", n, result, plain, calls, n);
    }
    std::println("fib_with_loop(90) = {}", fib_with_loop(90));
}
```

```output
 n |   answer |   plain | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fib_with_loop(90) = 2880067194370816120
```

```notes
4 = "`calls` counts how many times a function is entered."
6 = "`long long`: fib(47) no longer fits in 32 bits."
32 = "Already computed? `find` gets it from `notebook` and returns."
```

# Deeper: what the interviewer digs into

- Naive Fibonacci makes 2·fib(n+1) − 1 calls, close to 1.6ⁿ, the golden ratio: fib(50) goes past 40 billion.
- The dynamic programming ladder: plain recursive, memoization (top-down), table (bottom-up) and two variables, with O(1) memory and no stack.
- A tail call is when calling itself is the last thing the function does. The JVM doesn't eliminate it; Kotlin with `tailrec` and Scala with `@tailrec` turn it into a loop in the compiler.
- Mutual recursion overflows too: Lombok's @Data or @ToString on a bidirectional entity give StackOverflowError outside Jackson.

## ideia.md

```md
# The exact count and the tail
- There are **2·fib(n+1) − 1** calls: they grow like Fibonacci itself, ~1.618 per step, the golden ratio.
- 1.618¹⁰ ≈ 123: that's the jump from 21,891 to 2,692,537 calls.
- **Tail call**: calling itself is the last thing the function does.
- `return x * fact(x - 1)` is not a tail call: the `x *` runs afterwards. The tail one carries an accumulator: `fact(x - 1, acc * x)`.
```

```notes
4 = "The JVM doesn't eliminate it, to keep the stack trace complete. Kotlin and Scala rewrite it as a loop in the compiler."
```

```panel
kind = "table"
title = "The dynamic programming ladder"
caption = "Chapter 3's fibWithLoop is already the last step."
header = ["Version", "Time", "Memory"]
rows = [
  ["plain recursive", "≈ 1.6ⁿ", "stack O(n)"],
  ["memoization (top-down)", "O(n)", "O(n): cache and stack"],
  ["table (bottom-up)", "O(n)", "O(n), no stack"],
  ["two variables", "O(n)", "O(1)"],
]
```

## incidente-lombok.log

{{quiz:c4-incident-1}}
