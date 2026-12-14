+++
title = "Arrays and iteration"
npc = "Master Nilo Fileira"
hello = [
  "Line up, everyone. A good list is only half the work. The other half is how you walk it.",
  "Today we map, filter and fold arrays, learn which methods change the list and which hand back a copy, and see how `for...of` really works.",
]
after = "Well done. Give `reduce` a start value, sort a copy with a comparator, and let a generator make long sequences one item at a time."

[techniques.give-reduce-a-start-value]
name = "Give `reduce` a start value"
desc = "Pass the second argument to `reduce`. An empty array then returns that value, and a call on an empty array no longer throws a `TypeError`."

[techniques.sort-a-copy-with-a-comparator]
name = "Sort a copy, with a comparator"
desc = "Use `toSorted((a, b) => a - b)` for numbers. It leaves the original array alone, and the comparator stops numbers from being sorted as text."

[techniques.lazy-sequence-with-generator]
name = "A lazy sequence with a generator"
desc = "Write `function*` with `yield` to produce values one at a time, and stop with `take`. A generator object is used up after one pass."
+++

# map, filter and friends

- `map` makes a new array by changing each item.
- `filter` keeps the items that pass a test.
- `find`, `findLast`, `some`, `every` and `flatMap` answer other questions about a list.

## idea.md

```md
# map, filter and friends
- `map(fn)` returns a new array of the same length, with `fn` applied to each item.
- `filter(fn)` returns a new array with only the items for which `fn` is true.
- Neither one changes the array it was called on.
- `find` returns the first match, `findLast` the last one, and both give `undefined` when nothing matches.
- `some` asks if any item passes. `every` asks if all do, and it is true for an empty array.
- `flatMap(fn)` maps and then joins one level of arrays into a single array.
- See MDN, "Array".
```

```notes
2 = "Same length as the input, one result per item."
3 = "The result can be shorter, or empty."
4 = "The original stays as it was."
5 = "`undefined` is easy to forget. Check it before you read a property."
6 = "An empty list passes `every` because nothing fails."
```

## transform.js

```javascript
const prices = [12, 5, 30, 8];
const doubled = prices.map((p) => p * 2);
const big = prices.filter((p) => p > 9);
console.log(doubled);
console.log(big);
console.log(prices);
const bags = [["rope", "lamp"], ["map"], []];
console.log(bags.map((b) => b.length));
console.log(bags.flatMap((b) => b));
```

```output
[ 24, 10, 60, 16 ]
[ 12, 30 ]
[ 12, 5, 30, 8 ]
[ 2, 1, 0 ]
[ 'rope', 'lamp', 'map' ]
```

```notes
2 = "`map` gives four new numbers."
3 = "`filter` keeps only the prices above 9."
6 = "`prices` was not touched by either call."
8 = "`map` gives one number per bag."
9 = "`flatMap` joins the bags into one flat array."
```

## search.js

```javascript
const scores = [40, 75, 90, 62, 88];
console.log(scores.find((s) => s > 80));
console.log(scores.findLast((s) => s > 80));
console.log(scores.find((s) => s > 100));
console.log(scores.some((s) => s > 100), scores.every((s) => s > 30));
console.log([].every((s) => s > 30), [].some((s) => s > 30));
```

```output
90
88
undefined
false true
true false
```

```notes
2 = "The first score above 80."
3 = "`findLast` starts from the end."
4 = "No match, so the result is `undefined`, not an error."
6 = "On an empty array, `every` is true and `some` is false."
```

## incident_lookup.log

{{quiz:c1-incident-1}}

# reduce

- `reduce` folds a whole list into one value.
- The second argument is the start value.
- A plain loop is sometimes clearer.

## idea.md

```md
# reduce
- `reduce(fn, start)` calls `fn(acc, item)` for each item. What `fn` returns becomes the next `acc`.
- The start value is the first `acc`. Without it, the first item is used and the loop starts at the second.
- Without a start value, an empty array throws a `TypeError`. With one, it just returns the start value.
- The start value can be a number, or an object or array that you fill up as you go.
- Use `reduce` when the result is one value built from every item, like a total or a count per key.
- Use a loop when you need `break`, or when you track more than one result in one pass.
- See MDN, "Array".
```

```notes
2 = "`acc` is the running result."
4 = "The empty-array error is a common cause of crashes at midnight."
5 = "An object start value lets `reduce` build a table."
7 = "A loop can stop early. `reduce` always visits every item."
```

## reduce.js

```javascript
const orders = [12, 5, 30, 8];
const total = orders.reduce((sum, n) => sum + n, 0);
console.log(total);
const counts = ["a", "b", "a", "c", "a"].reduce((acc, ch) => {
  acc[ch] = (acc[ch] ?? 0) + 1;
  return acc;
}, {});
console.log(counts);
console.log([].reduce((sum, n) => sum + n, 0));
console.log([].reduce((sum, n) => sum + n));
```

```output
55
{ a: 3, b: 1, c: 1 }
0
reduce.js:10
console.log([].reduce((sum, n) => sum + n));
               ^

TypeError: Reduce of empty array with no initial value
    at Array.reduce (<anonymous>)
    at reduce.js:10:16
    at #evaluateSync (node:internal/modules/esm/module_job:702:24)
    at ModuleJobSync.runSync (node:internal/modules/esm/module_job:717:43)
    at node:internal/modules/esm/loader:383:11
    at TracingChannel.traceSync (node:diagnostics_channel:557:14)
    at ModuleLoader.importForEntryPoint (node:internal/modules/esm/loader:372:21)
    at Module.executeUserEntryPoint [as runMain] (node:internal/modules/run_main:184:34)
    at node:internal/main/run_main_module:33:47

Node.js v26.15.0
```

```notes
2 = "The `0` is the start value, so `sum` begins at 0."
4 = "The start value is an empty object."
5 = "`acc[ch] ?? 0` reads the old count, or 0 for a new letter."
9 = "An empty array with a start value is fine: the answer is 0."
10 = "No start value and no items: nothing to begin with, so `reduce` throws."
```

## loop_or_reduce.js

```javascript
const levels = [3, 8, 12, 5, 20];
let firstHigh;
for (const lv of levels) {
  if (lv > 10) {
    firstHigh = lv;
    break;
  }
}
console.log(firstHigh, levels.find((lv) => lv > 10));
let low = Infinity;
let high = -Infinity;
for (const lv of levels) {
  low = Math.min(low, lv);
  high = Math.max(high, lv);
}
console.log(low, high);
```

```output
12 12
3 20
```

```notes
6 = "`break` stops the loop at the first hit."
9 = "`find` says the same thing in one line, so prefer it here."
12 = "Two results at once: a loop keeps this easy to read."
```

## incident_empty_group.log

{{quiz:c2-incident-1}}

# Change the list, or copy it?

- `sort`, `reverse` and `splice` change the array they are called on.
- `toSorted`, `toReversed`, `toSpliced` and `with` return a changed copy.
- The default `sort` compares items as text.

## idea.md

```md
# Change the list, or copy it?
- `sort`, `reverse` and `splice` change the array in place. Everyone who holds that array sees the change.
- `toSorted`, `toReversed`, `toSpliced` and `with(index, value)` leave it alone and return a new array.
- `slice(start, end)` also returns a copy, of a part of the array.
- The default order of `sort` and `toSorted` turns items into text. So 10 comes before 9.
- For numbers, give a comparator: `(a, b) => a - b`.
- Lambdaria's `tools/atlas/export.mjs` uses `.sort()` to list files.
- See MDN, "Array.prototype.sort()".
```

```notes
2 = "In place: other code holding the array is surprised."
3 = "A copy: the original is safe."
5 = "Text order: `\"10\"` is smaller than `\"9\"`."
6 = "A comparator returns a negative, zero or positive number."
```

## copies.js

```javascript
const row = [3, 1, 2];
const sorted = row.toSorted();
console.log(sorted, row);
row.sort();
console.log(row);
const flipped = row.toReversed();
console.log(flipped, row);
const swapped = row.with(0, 99);
console.log(swapped, row);
const cut = row.toSpliced(1, 1);
console.log(cut, row);
console.log(row.splice(1, 1), row);
```

```output
[ 1, 2, 3 ] [ 3, 1, 2 ]
[ 1, 2, 3 ]
[ 3, 2, 1 ] [ 1, 2, 3 ]
[ 99, 2, 3 ] [ 1, 2, 3 ]
[ 1, 3 ] [ 1, 2, 3 ]
[ 2 ] [ 1, 3 ]
```

```notes
2 = "`toSorted` returns a new sorted array."
3 = "`row` still has its old order."
4 = "`sort` reorders `row` itself."
8 = "`with` returns a copy where index 0 holds 99."
10 = "`toSpliced(1, 1)` is a copy without the item at index 1."
12 = "`splice` removes the item from `row` and returns what it removed."
```

## default_order.js

```javascript
const xp = [10, 9, 1, 100];
console.log(xp.toSorted());
console.log(xp.toSorted((a, b) => a - b));
console.log(["b", "a", "C"].toSorted());
```

```output
[ 1, 10, 100, 9 ]
[ 1, 9, 10, 100 ]
[ 'C', 'a', 'b' ]
```

```notes
2 = "Sorted as text: \"1\", \"10\", \"100\", \"9\"."
3 = "The comparator makes it a numeric sort."
4 = "Even for words, capital letters come before lower case."
```

## sort_trap.js

{{quiz:c3-trap-1}}

## incident_leaderboard.log

{{quiz:c3-incident-1}}

# Iterators and generators

- `for...of` asks an object for an iterator and calls its `next` again and again.
- Each call gives `{ value, done }`.
- A generator function makes an iterator for you, and runs only when asked.

## idea.md

```md
# Iterators and generators
- An iterable has a `[Symbol.iterator]()` method that returns an iterator. Arrays, strings, maps and sets have one.
- An iterator has `next()`, which returns `{ value, done }`. When `done` is true, the walk is over.
- `for...of` and `[...list]` both use this protocol.
- A function written as `function*` is a generator. It returns an iterator, and `yield` hands out one value and pauses.
- Nothing runs until `next()` is called, so a generator can describe an endless sequence.
- Iterator helpers such as `take`, `filter` and `toArray` work on any iterator, and `take` stops the walk.
- A generator is used up once it is done. A second `for...of` gets nothing.
- See MDN, "Iteration protocols" and "function*".
```

```notes
2 = "Arrays are iterable because of this method."
3 = "`done: true` is how the walk ends."
5 = "A generator pauses at each `yield`."
6 = "Nothing runs until `next()` is called."
7 = "`take` is what makes an endless generator safe to use."
8 = "Make a fresh generator for each pass."
```

## protocol.js

```javascript
const iter = [10, 20][Symbol.iterator]();
console.log(iter.next());
console.log(iter.next());
console.log(iter.next());
const countdown = {
  from: 3,
  [Symbol.iterator]() {
    let n = this.from;
    return {
      next: () => (n > 0 ? { value: n--, done: false } : { value: undefined, done: true }),
    };
  },
};
console.log([...countdown]);
for (const n of countdown) console.log(n);
```

```output
{ value: 10, done: false }
{ value: 20, done: false }
{ value: undefined, done: true }
[ 3, 2, 1 ]
3
2
1
```

```notes
1 = "An array gives us its iterator by hand."
4 = "The third `next()` says `done: true`."
7 = "This makes `countdown` an iterable."
10 = "`next` returns the next number, or the end marker."
14 = "`[...countdown]` calls the method on line 7, and so does the `for...of` below."
```

## generator.js

```javascript
function* ids() {
  let n = 1;
  while (true) {
    yield n++;
  }
}
const firstThree = ids().take(3).toArray();
console.log(firstThree);
const evens = ids().filter((n) => n % 2 === 0).take(3).toArray();
console.log(evens);
const g = ids();
console.log(g.next().value, g.next().value);
console.log(g.next().value);
```

```output
[ 1, 2, 3 ]
[ 2, 4, 6 ]
1 2
3
```

```notes
1 = "The `*` makes this a generator."
3 = "An endless loop is fine: it only runs when asked."
4 = "`yield` hands out `n`, then pauses here."
7 = "`take(3)` stops after three values, and `toArray()` collects them."
9 = "`filter` is lazy too, so only as many numbers are made as are needed."
12 = "Each `next()` resumes the pause where it stopped."
```

## incident_report.log

{{quiz:c4-incident-1}}

# Extra: Array.from, holes and at

- `Array.from` builds an array from anything iterable, or from a length.
- A sparse array has empty slots, and `map` skips them.
- `at(-1)` reads from the end.

## idea.md

```md
# Array.from, holes and at
- `Array.from(source)` makes an array from any iterable, such as a string. `Array.from({ length: n }, fn)` makes `n` items with `fn`.
- `new Array(2).fill(value)` puts the very same value in every slot. For an object, that is one shared object.
- `Array.from({ length: n }, () => ({ ... }))` makes a new object for each slot.
- A hole is a missing slot, as in `[1, , 3]`. `map` and `forEach` skip holes, and they stay holes.
- `at(-1)` is the last item, `at(-2)` the one before. A missing index gives `undefined`.
- See MDN, "Array".
```

```notes
2 = "`from` is the way to turn a string or a set into an array."
3 = "`fill` copies a reference, not the object."
5 = "A hole is not the same as `undefined`."
6 = "A negative index counts from the end."
```

## extras.js

```javascript
console.log(Array.from("lamp"));
console.log(Array.from({ length: 3 }, (_, i) => i * 2));
const same = new Array(2).fill({ hp: 5 });
console.log(same[0] === same[1]);
const own = Array.from({ length: 2 }, () => ({ hp: 5 }));
console.log(own[0] === own[1]);
const row = [1, 2, 3];
console.log(row.at(-1), row[row.length - 1], row.at(5));
```

```output
[ 'l', 'a', 'm', 'p' ]
[ 0, 2, 4 ]
true
false
3 3 undefined
```

```notes
1 = "A string becomes an array of its characters."
2 = "The function receives the index, so we can compute each item."
3 = "Both slots hold the same object."
5 = "The function runs for each slot, so each object is new."
8 = "`at(-1)` is a shorter `row[row.length - 1]`."
```

## holes.js

```javascript
const gap = [1, , 3];
console.log(gap.length, 1 in gap);
console.log(gap.map((x) => x * 2));
const empty = new Array(3);
console.log(empty.map(() => 0));
console.log(Array.from(empty, () => 0));
console.log(new Array(3).fill(0));
```

```output
3 false
[ 2, <1 empty item>, 6 ]
[ <3 empty items> ]
[ 0, 0, 0 ]
[ 0, 0, 0 ]
```

```notes
1 = "The middle slot was never set."
2 = "`1 in gap` is false: the hole has no entry."
3 = "`map` skips the hole, and the result keeps it."
5 = "An array of only holes: `map` does nothing."
6 = "`Array.from` visits every slot, even a hole."
```
