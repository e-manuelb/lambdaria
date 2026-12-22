+++
title = "Testing with node:test"
npc = "Master Benedita Prumo"
hello = [
  "Hold the plumb line. A wall that looks straight is only straight after somebody checks it.",
  "Today you write checks that fail when they should, and you learn to read what they say.",
]
after = "Straight and true. Assert something real, wait for what is slow, and read the diff before you touch the code."

[techniques.await-every-async-assertion]
name = "Await every async assertion"
desc = "`assert.rejects` returns a promise. Without `await`, the test ends before the check runs and the failure shows up later, if at all."

[techniques.compare-the-whole-value]
name = "Compare the whole value"
desc = "`assert.deepStrictEqual` checks every field and type. Checking one field lets a wrong neighbour pass."

[techniques.count-assertions-with-plan]
name = "Count the assertions"
desc = "`t.plan(n)` fails the test when fewer assertions than expected ran, so a loop over an empty list cannot pass in silence."
+++

# A first test

- `node:test` is built in.
- `assert` checks, and a failed check fails the test.
- `node --test` runs the files and reports.

## idea.md

```md
# A first test
- `node:test` ships with Node: no package to install. `test(name, fn)` declares one test.
- `node:assert/strict` compares strictly: `assert.equal` means `===`-like, with no type coercion.
- `node --test` finds and runs test files. A file named `*.test.ts` is picked up.
- The `spec` reporter prints one line per test and a summary.
- A test passes when its function returns, or its promise resolves, without throwing.
- So a test with no assertion passes, and proves only that nothing threw.
- See the Node.js docs, "Test runner" and "Assert".
```

```notes
2 = "Nothing to install."
7 = "Silence is not proof."
```

## first.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const loaves = (flour: number) => Math.floor(flour / 500);

test("500 g make one loaf", () => {
  assert.equal(loaves(500), 1);
});
test("leftover flour is not a loaf", () => {
  assert.equal(loaves(1400), 2);
});
```

```output
✔ 500 g make one loaf (0ms)
✔ leftover flour is not a loaf (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
2 = "The strict variant."
7 = "Actual first, expected second."
```

## checks.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const receipt = "order 42: soup, bread";

test("several ways to check", () => {
  assert.ok(receipt.length > 0);
  assert.notEqual(receipt, "");
  assert.match(receipt, /42/);
  assert.doesNotMatch(receipt, /fish/);
});
```

```output
✔ several ways to check (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 1
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
9 = "A regular expression on text."
```

## trap_checkout.test.ts

{{quiz:c1-trap-1}}

# Grouping and comparing

- `describe` groups, `it` declares.
- `deepStrictEqual` compares structures.
- `throws` and `rejects` check failures.

## idea.md

```md
# Grouping and comparing
- `describe(name, fn)` groups related tests, and `it` is another name for `test`.
- `assert.equal` compares objects by reference. `assert.deepStrictEqual` compares their contents, field by field.
- `assert.throws(fn, Class)` calls `fn` and expects it to throw that kind of error.
- `assert.rejects(promise, /text/)` does the same for a promise, and returns a promise itself, so `await` it.
- A second argument narrows what counts: an error class, a regular expression or an object with fields.
- `assert.ok(value)` only checks that the value is truthy, which is rarely enough.
- See the Node.js docs, "Assert".
```

```notes
3 = "Reference or contents."
5 = "The check is async too."
```

## order.test.ts

```typescript
import { describe, it } from "node:test";
import assert from "node:assert/strict";

function order(dish: string, qty: number) {
  if (qty < 1) throw new RangeError("qty must be positive");
  return { dish, qty, extras: [] as string[] };
}
const stock = async () => Promise.reject(new Error("kitchen closed"));

describe("orders", () => {
  it("builds the whole record", () => {
    assert.deepStrictEqual(order("soup", 2), { dish: "soup", qty: 2, extras: [] });
  });
  it("refuses zero", () => {
    assert.throws(() => order("soup", 0), RangeError);
  });
  it("reports a closed kitchen", async () => {
    await assert.rejects(stock(), /closed/);
  });
});
```

```output
▶ orders
  ✔ builds the whole record (0ms)
  ✔ refuses zero (0ms)
  ✔ reports a closed kitchen (0ms)
✔ orders (0ms)
ℹ tests 3
ℹ suites 1
ℹ pass 3
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
12 = "Every field, `extras` included."
15 = "A function, so `assert` can call it."
18 = "Without `await`, nothing is checked here."
```

## hooks.test.ts

```typescript
import { after, before, beforeEach, describe, it } from "node:test";
import assert from "node:assert/strict";

describe("tray", () => {
  let items: string[];

  before(() => console.log("open"));
  beforeEach(() => {
    items = ["bread"];
  });
  after(() => console.log("close"));

  it("takes one more", () => {
    items.push("soup");
    assert.equal(items.length, 2);
  });
  it("starts again", () => {
    assert.deepStrictEqual(items, ["bread"]);
  });
});
```

```output
open
close
▶ tray
  ✔ takes one more (0ms)
  ✔ starts again (0ms)
✔ tray (0ms)
ℹ tests 2
ℹ suites 1
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
7 = "Once for the group."
8 = "Before every test."
```

# Reading a failure

- A red test tells you what it expected.
- `+ actual - expected` shows the difference.
- The stack points to your line.

## idea.md

```md
# Reading a failure
- A failed `assert` throws an `AssertionError`, and the report shows its message and both values.
- In a diff, lines with `+` are what the code produced, lines with `-` what you expected.
- The first stack line inside your file is the check that failed. The `node:internal` lines are the runner.
- The process exits with code 1, so CI stops.
- Decide which side is wrong before you edit: the code, or the expectation.
- Use `node --test --test-name-pattern=prices` to run only tests whose name matches.
```

```notes
3 = "Plus is the code, minus is the wish."
4 = "Find your file first."
```

## sum.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const total = (prices: number[]) => prices.reduce((sum, p) => sum + p, 0);

test("adds the prices", () => {
  assert.deepStrictEqual({ total: total([4, 6]) }, { total: 11 });
});
```

```output
✖ adds the prices (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 0
ℹ fail 1
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0

✖ failing tests:

test at sum.test.ts:6:1
✖ adds the prices (0ms)
  AssertionError [ERR_ASSERTION]: Expected values to be strictly deep-equal:
  + actual - expected

    {
  +   total: 10
  -   total: 11
    }

      at TestContext.<anonymous> (sum.test.ts:7:10)
      at Test.runInAsyncScope (node:internal/test_runner/test:897:14)
      at Test.run (node:internal/test_runner/test:1447:25)
      at Test.start (node:internal/test_runner/test:1307:17)
      at startSubtestAfterBootstrap (node:internal/test_runner/harness:358:17) {
    generatedMessage: true,
    code: 'ERR_ASSERTION',
    actual: { total: 10 },
    expected: { total: 11 },
    operator: 'deepStrictEqual',
    diff: 'simple'
  }
```

```notes
7 = "Expected 11, produced 10."
```

## messages.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const stock = 3;

test("explains itself when it fails", () => {
  assert.ok(stock > 5, "stock is below the minimum of 5");
});
```

```output
✖ explains itself when it fails (0ms)
ℹ tests 1
ℹ suites 0
ℹ pass 0
ℹ fail 1
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0

✖ failing tests:

test at messages.test.ts:6:1
✖ explains itself when it fails (0ms)
  AssertionError [ERR_ASSERTION]: stock is below the minimum of 5
      at TestContext.<anonymous> (messages.test.ts:7:10)
      at Test.runInAsyncScope (node:internal/test_runner/test:897:14)
      at Test.run (node:internal/test_runner/test:1447:25)
      at Test.start (node:internal/test_runner/test:1307:17)
      at startSubtestAfterBootstrap (node:internal/test_runner/harness:358:17) {
    generatedMessage: false,
    code: 'ERR_ASSERTION',
    actual: false,
    expected: true,
    operator: '==',
    diff: 'simple'
  }
```

```notes
7 = "A message for the reader."
```

## incident_diff.log

{{quiz:c2-incident-1}}

# Waiting, planning, skipping

- An `async` test is awaited.
- `t.plan` counts assertions.
- `skip`, `todo` and `only` change what runs.

## idea.md

```md
# Waiting, planning, skipping
- If the test function returns a promise, the runner waits for it. A promise you drop is not watched.
- A late failure in a dropped promise is reported after the test ended, against the whole file.
- The test callback gets `t`. `t.plan(n)` fails the test unless exactly `n` of `t`'s assertions and subtests ran.
- Only `t.assert` calls are counted, not the imported `assert`.
- `await t.test(name, fn)` runs a subtest under the current one.
- `{ skip: reason }` does not run a test, and `{ todo: true }` runs it but never fails the run.
- `skip` on a `describe` group leaves out every test inside it.
- `test.only` filters nothing unless you start with `--test-only`.
```

```notes
4 = "The count belongs to `t`."
8 = "A flag is needed too."
```

## parcels.test.ts

```typescript
import { test } from "node:test";

const weigh = async (grams: number) => grams;

test("two parcels", async (t) => {
  t.plan(2);
  t.assert.equal(await weigh(300), 300);
  t.assert.equal(await weigh(800), 800);
});
test("steps", async (t) => {
  await t.test("seal", () => {});
  await t.test("stamp", () => {});
});
test("fax the slip", { skip: "no fax here" }, () => {});
test("print labels", { todo: true });
```

```output
✔ two parcels (0ms)
▶ steps
  ✔ seal (0ms)
  ✔ stamp (0ms)
✔ steps (0ms)
﹣ fax the slip (0ms) # no fax here
✔ print labels (0ms) # TODO
ℹ tests 6
ℹ suites 0
ℹ pass 4
ℹ fail 0
ℹ cancelled 0
ℹ skipped 1
ℹ todo 1
ℹ duration_ms 0
```

```notes
6 = "Two assertions, no more, no fewer."
11 = "Awaited, or it may not count."
```

## settle.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";
import { setTimeout as sleep } from "node:timers/promises";

async function settle(total: number) {
  await sleep(5);
  if (total < 0) throw new RangeError("negative total");
  return total;
}

test("waits for the value", async () => {
  assert.equal(await settle(12), 12);
});
test("waits for the failure", async () => {
  await assert.rejects(settle(-1), RangeError);
});
```

```output
✔ waits for the value (0ms)
✔ waits for the failure (0ms)
ℹ tests 2
ℹ suites 0
ℹ pass 2
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
12 = "`await` before comparing."
15 = "`await` the check too."
```

## incident_async.log

{{quiz:c4-incident-1}}

## incident_only.log

{{quiz:c4-incident-2}}

# Extra: coverage and other runners

- Coverage shows lines no test ran.
- It does not show what was checked.
- Vitest and Jest are alternatives.

## idea.md

```md
# Extra: coverage and other runners
- `--experimental-test-coverage` adds a table of lines, branches and functions run by the tests.
- A covered line ran at least once. It says nothing about whether any result was compared.
- Treat a low number as a map of untested places, not the high number as proof.
- Vitest and Jest are test frameworks with their own runners, watch modes and mocking tools, common in front-end projects.
- The built-in runner needs no dependency, which is one less thing to keep up to date.
- Lambdaria's Rust tests for the content tool live in `crates/content/tests/`.
```

```notes
3 = "Ran is not checked."
```

## commands.sh

```bash
set -e
# run every test file
node --test
# with a coverage table
node --test --experimental-test-coverage
# only tests marked with only
node --test --test-only
```

```notes
5 = "Still marked experimental."
```

## limits.test.ts

```typescript
import { test } from "node:test";
import assert from "node:assert/strict";

const fee = (km: number) => (km > 10 ? 15 : 8);

for (const [km, expected] of [[1, 8], [10, 8], [11, 15]] as const) {
  test(`fee for ${km} km`, () => {
    assert.equal(fee(km), expected);
  });
}
```

```output
✔ fee for 1 km (0ms)
✔ fee for 10 km (0ms)
✔ fee for 11 km (0ms)
ℹ tests 3
ℹ suites 0
ℹ pass 3
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 0
```

```notes
6 = "A table of cases, one test each."
```
