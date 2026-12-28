+++
title = "CI/CD"
npc = "Mr. Correia"
hello = [
  "On my line nothing skips a step: weld, test, seal, yard.",
  "And the cargo that reaches the ship is the same one that was checked in the yard.",
]
after = "New cargo goes to the ship a little at a time. If it rocks, it goes back to the yard."

[techniques.build-once]
name = "Build once, deploy many"
desc = "Build the image once, at the commit, and promote the same digest from staging to production."

[techniques.expand-contract]
name = "Expand/contract in the database"
desc = "First add, then migrate, remove only at the end: the schema serves both versions during the deploy."

[techniques.canary-baseline]
name = "Canary against the stable"
desc = "Compare the canary's error with the stable's over the same interval, with a minimum sample, and not with a fixed threshold."
+++

# The pipeline and the single package

- CI integrates little and often: every push runs build and tests. Continuous delivery ends at a human button; continuous deployment has no button.
- Build once, deploy many: the image is born once, and the same digest goes through staging and production.
- Rebuilding for production, or using the latest tag, is running an artifact nobody tested.

## ideia.md

```md
# The pipeline carries a single package
- **CI** (Continuous Integration): integrate into main often. Every push runs build and tests.
- **Continuous delivery** ends at a human button. **Continuous deployment** has no button. The acronym **CD** (Continuous Delivery or Deployment) covers both.
- **Build once, deploy many**: the image is born once, at the commit. The same digest goes to staging and production.
- Between environments only the configuration changes, coming from outside the image.
```

```notes
2 = "A 40-minute pipeline makes the team batch up big changes. Keep the pipeline fast."
4 = "A tag is a moving name: `latest` changes with every build, and each node pulls the one from when it starts. The digest, a hash of the content, never changes."
```

```panel
kind = "flow"
title = "A web service's pipeline"
caption = "Testcontainers instead of H2 or SQLite is a topic for the testing master."
steps = [
  "build",
  "tests",
  "analysis",
  "image",
  "staging",
  "approval",
  "production",
]
```

## Pipeline.java

```java
import java.security.MessageDigest;
import java.util.*;

public class Pipeline {
    static String digest(String s) throws Exception {
        var md = MessageDigest.getInstance("SHA-256");
        byte[] h = md.digest(s.getBytes("UTF-8"));
        return "sha256:" + HexFormat.of()
            .formatHex(h, 0, 6);
    }

    static void run(String commit, Set<String> failing)
            throws Exception {
        System.out.println("== commit " + commit);
        // build once: the image is born only once
        String img = "orders@" + digest(commit);
        for (String stage : List.of("build",
                "tests", "image", "staging",
                "smoke", "production")) {
            if (failing.contains(stage)) {
                System.out.println("  X " + stage
                    + ": pipeline stops here");
                return;
            }
            boolean deploy = stage.equals("staging")
                || stage.equals("production");
            System.out.println("  ok " + stage
                + (deploy ? " <- " + img : ""));
        }
    }

    public static void main(String[] a)
            throws Exception {
        run("a1b2c3d", Set.of());
        run("e4f5a6b", Set.of("tests"));
    }
}
```

```output
== commit a1b2c3d
  ok build
  ok tests
  ok image
  ok staging <- orders@sha256:c660617cef9b
  ok smoke
  ok production <- orders@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X tests: pipeline stops here
```

```notes
16 = "The image is born once, before any environment. The digest comes from the commit."
28 = "Staging and production get the SAME digest: what was tested is what goes live."
```

```kotlin name=pipeline.kt
import java.security.MessageDigest

fun digest(s: String): String {
    val md = MessageDigest.getInstance("SHA-256")
    val h = md.digest(s.toByteArray())
    return "sha256:" + h.toHexString(0, 6)
}

fun run(commit: String, failing: Set<String>) {
    println("== commit $commit")
    // build once: the image is born only once
    val img = "orders@" + digest(commit)
    for (stage in listOf("build", "tests", "image",
            "staging", "smoke", "production")) {
        if (stage in failing) {
            println("  X $stage: pipeline stops here")
            return
        }
        val deploy = stage == "staging" || stage == "production"
        println("  ok $stage" + if (deploy) " <- $img" else "")
    }
}

fun main() {
    run("a1b2c3d", emptySet())
    run("e4f5a6b", setOf("tests"))
}
```

```output
== commit a1b2c3d
  ok build
  ok tests
  ok image
  ok staging <- orders@sha256:c660617cef9b
  ok smoke
  ok production <- orders@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X tests: pipeline stops here
```

```notes
12 = "The image is born once, before any environment. The digest comes from the commit."
20 = "Staging and production get the SAME digest: what was tested is what goes live."
```

```python name=pipeline.py
from hashlib import sha256

STAGES = ["build", "tests", "image",
          "staging", "smoke", "production"]


def digest(commit: str) -> str:
    return "sha256:" + sha256(commit.encode()).hexdigest()[:12]


def run(commit: str, failing: set[str]) -> None:
    print("== commit", commit)
    # build once: the image is born only once
    image = f"orders@{digest(commit)}"
    for stage in STAGES:
        if stage in failing:
            print(f"  X {stage}: pipeline stops here")
            return
        deploy = stage in ("staging", "production")
        print(f"  ok {stage}" + (f" <- {image}" if deploy else ""))


run("a1b2c3d", set())
run("e4f5a6b", {"tests"})
```

```output
== commit a1b2c3d
  ok build
  ok tests
  ok image
  ok staging <- orders@sha256:c660617cef9b
  ok smoke
  ok production <- orders@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X tests: pipeline stops here
```

```notes
14 = "The image is born once, before any environment. The digest comes from the commit."
19 = "Staging and production get the SAME digest: what was tested is what goes live."
```

```go name=pipeline.go
package main

import (
	"crypto/sha256"
	"fmt"
)

func digest(commit string) string {
	h := sha256.Sum256([]byte(commit))
	return fmt.Sprintf("sha256:%x", h[:6])
}

func run(commit string, fail string) {
	fmt.Println("== commit", commit)
	// build once: the image is created only once
	image := "orders@" + digest(commit)
	for _, stage := range []string{"build", "tests",
		"image", "staging", "smoke", "production"} {
		if stage == fail {
			fmt.Printf("  X %s: pipeline stops here\n", stage)
			return
		}
		suffix := ""
		if stage == "staging" || stage == "production" {
			suffix = " <- " + image
		}
		fmt.Println("  ok " + stage + suffix)
	}
}

func main() {
	run("a1b2c3d", "")
	run("e4f5a6b", "tests")
}
```

```output
== commit a1b2c3d
  ok build
  ok tests
  ok image
  ok staging <- orders@sha256:c660617cef9b
  ok smoke
  ok production <- orders@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X tests: pipeline stops here
```

```notes
16 = "The image is born once, before any environment. The digest comes from the commit."
25 = "Staging and production get the SAME digest: what was tested is what goes live."
```

```typescript name=pipeline.ts
import { createHash } from "node:crypto";

const STAGES = ["build", "tests", "image",
  "staging", "smoke", "production"];

function digest(commit: string): string {
  const hex = createHash("sha256").update(commit).digest("hex");
  return `sha256:${hex.slice(0, 12)}`;
}

function run(commit: string, broken: Set<string>): void {
  console.log(`== commit ${commit}`);
  // build once: the image is born a single time
  const image = `orders@${digest(commit)}`;
  for (const stage of STAGES) {
    if (broken.has(stage)) {
      console.log(`  X ${stage}: pipeline stops here`);
      return;
    }
    const deploy = stage === "staging" || stage === "production";
    console.log(`  ok ${stage}` + (deploy ? ` <- ${image}` : ""));
  }
}

run("a1b2c3d", new Set());
run("e4f5a6b", new Set(["tests"]));
```

```output
== commit a1b2c3d
  ok build
  ok tests
  ok image
  ok staging <- orders@sha256:c660617cef9b
  ok smoke
  ok production <- orders@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X tests: pipeline stops here
```

```notes
14 = "The image is born once, before any environment. The digest comes from the commit."
21 = "Staging and production get the SAME digest: what was tested is what goes live."
```

```cpp name=pipeline.cpp
#include <array>
#include <bit>
#include <cstdint>
#include <format>
#include <print>
#include <set>
#include <string>

// SHA-256 by hand (std has none); for up to 55 bytes
std::string digest(const std::string& s) {
    std::array<std::uint32_t, 64> k{
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2};
    std::array<std::uint8_t, 64> m{};
    for (std::size_t i = 0; i < s.size(); i++)
        m[i] = static_cast<std::uint8_t>(s[i]);
    m[s.size()] = 0x80;
    m[62] = static_cast<std::uint8_t>(s.size() * 8 >> 8);
    m[63] = static_cast<std::uint8_t>(s.size() * 8);

    std::uint32_t w[64]{};
    for (int i = 0; i < 64; i++)
        w[i / 4] = w[i / 4] << 8 | m[i];
    for (int i = 16; i < 64; i++) {
        auto s0 = std::rotr(w[i - 15], 7) ^ std::rotr(w[i - 15], 18) ^ (w[i - 15] >> 3);
        auto s1 = std::rotr(w[i - 2], 17) ^ std::rotr(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    std::uint32_t a = 0x6a09e667, b = 0xbb67ae85, c = 0x3c6ef372, d = 0xa54ff53a;
    std::uint32_t e = 0x510e527f, f = 0x9b05688c, g = 0x1f83d9ab, h = 0x5be0cd19;
    std::uint32_t h0 = a, h1 = b;
    for (int i = 0; i < 64; i++) {
        auto t1 = h + (std::rotr(e, 6) ^ std::rotr(e, 11) ^ std::rotr(e, 25)) +
                  ((e & f) ^ (~e & g)) + k[i] + w[i];
        auto t2 =
            (std::rotr(a, 2) ^ std::rotr(a, 13) ^ std::rotr(a, 22)) + ((a & b) ^ (a & c) ^ (b & c));
        h = g, g = f, f = e, e = d + t1, d = c, c = b, b = a, a = t1 + t2;
    }
    return std::format("sha256:{:08x}{:04x}", h0 + a, (h1 + b) >> 16);
}

void run(const std::string& commit, const std::set<std::string>& failing) {
    std::println("== commit {}", commit);
    // build once: the image is born only once
    std::string img = "orders@" + digest(commit);
    for (std::string stage : {"build", "tests", "image", "staging", "smoke", "production"}) {
        if (failing.contains(stage)) {
            std::println("  X {}: pipeline stops here", stage);
            return;
        }
        bool deploy = stage == "staging" || stage == "production";
        std::println("  ok {}{}", stage, deploy ? " <- " + img : "");
    }
}

int main() {
    run("a1b2c3d", {});
    run("e4f5a6b", {"tests"});
}
```

```output
== commit a1b2c3d
  ok build
  ok tests
  ok image
  ok staging <- orders@sha256:c660617cef9b
  ok smoke
  ok production <- orders@sha256:c660617cef9b
== commit e4f5a6b
  ok build
  X tests: pipeline stops here
```

```notes
53 = "The image is born once, before any environment. The digest comes from the commit."
60 = "Staging and production get the SAME digest: what was tested is what goes live."
```

## incidente-commit.log

{{quiz:c1-incident-1}}

# Who sees the new version first

- Rolling is Kubernetes' default: both versions serve together; going back is another rolling.
- Blue-green flips and flips back by switching the route, in seconds, for double the capacity.
- Canary exposes a fraction and compares with the stable over the same interval, never a fixed threshold. Rollback is weight 0%.

## ideia.md

```md
# Who sees the new version first
- **Recreate**: takes everything down and brings it up. It has downtime.
- **Rolling**: swaps the pods a few at a time. Both versions serve together.
- **Blue-green**: two environments, and the flip is the route. Goes back in seconds, costs double.
- **Canary**: a fraction of the traffic, compared with the stable.
- The choice is the size of the damage against the speed of the flip.
```

```notes
4 = "Blue-green and canary usually share the same database. Keep that in mind for chapter 3."
```

```panel
kind = "table"
title = "Strategies"
header = ["Strategy", "Who sees it", "Rollback"]
rows = [
  ["Recreate", "everyone, after downtime", "another deploy, with more downtime"],
  ["Rolling", "a growing slice", "another rolling, taking the same time"],
  ["Blue-green", "everyone, at the flip", "route back, in seconds"],
  ["Canary", "a chosen fraction", "weight goes back to 0%"],
]
```

## CanaryAnalysis.java

```java
import java.util.List;
import java.util.Locale;

public class CanaryAnalysis {
    record Window(int weight, long reqS, long errS,
                  long reqC, long errC) {}

    static final long MIN_SAMPLE = 500;
    static final double MARGIN = 0.01;
    static final int TOLERATED_FAILURES = 1;

    static String evaluate(Window w) {
        if (w.reqC() < MIN_SAMPLE)
            return "INCONCLUSIVE";
        double stable = (double) w.errS() / w.reqS();
        double canary = (double) w.errC() / w.reqC();
        return canary <= stable + MARGIN
            ? "PASSED" : "FAILED";
    }

    static void execute(String name, List<Window> ws) {
        System.out.println("== " + name);
        int failures = 0;
        for (var w : ws) {
            var v = evaluate(w);
            System.out.printf(Locale.ROOT,
                "weight %2d%% | stable %.2f%% | "
                + "canary %.2f%% (%d req) -> %s%n",
                w.weight(), 100.0 * w.errS() / w.reqS(),
                100.0 * w.errC() / w.reqC(),
                w.reqC(), v);
            if (v.equals("FAILED")
                    && ++failures > TOLERATED_FAILURES) {
                System.out.println("ROLLBACK: weight 0%");
                return;
            }
            if (v.equals("PASSED")) failures = 0;
        }
        System.out.println("PROMOTED");
    }

    public static void main(String[] a) {
        execute("bug that only shows up under load", List.of(
            new Window(5, 19_000, 95, 1_000, 7),
            new Window(25, 15_000, 75, 5_000, 160),
            new Window(25, 15_000, 78, 5_000, 410),
            new Window(50, 10_000, 50, 10_000, 1_200)));
        execute("night with little traffic", List.of(
            new Window(5, 2_280, 11, 120, 3),
            new Window(5, 11_400, 57, 600, 3)));
    }
}
```

```output
== bug that only shows up under load
weight  5% | stable 0.50% | canary 0.70% (1000 req) -> PASSED
weight 25% | stable 0.50% | canary 3.20% (5000 req) -> FAILED
weight 25% | stable 0.52% | canary 8.20% (5000 req) -> FAILED
ROLLBACK: weight 0%
== night with little traffic
weight  5% | stable 0.48% | canary 2.50% (120 req) -> INCONCLUSIVE
weight  5% | stable 0.50% | canary 0.50% (600 req) -> PASSED
PROMOTED
```

```notes
13 = "With 120 requests, 1 error is almost 1 point. A small sample misleads."
17 = "Same-interval comparison: a slow database for everyone isn't the canary's fault."
34 = "The stable never went offline. Rollback is just routing."
45 = "The small pool only blows up under load: 5% passes, 25% fails. Hence the weight rises in steps."
```

```kotlin name=canary_analysis.kt
import java.util.Locale

data class Window(val weight: Int, val reqS: Long, val errS: Long,
    val reqC: Long, val errC: Long)

const val MIN_SAMPLE = 500L
const val MARGIN = 0.01
const val TOLERATED_FAILURES = 1

fun evaluate(w: Window): String {
    if (w.reqC < MIN_SAMPLE) return "INCONCLUSIVE"
    val stable = w.errS.toDouble() / w.reqS
    val canary = w.errC.toDouble() / w.reqC
    return if (canary <= stable + MARGIN) "PASSED" else "FAILED"
}

fun execute(name: String, ws: List<Window>) {
    println("== $name")
    var failures = 0
    for (w in ws) {
        val v = evaluate(w)
        println("weight %2d%% | stable %.2f%% | canary %.2f%% (%d req) -> %s"
            .format(Locale.ROOT, w.weight, 100.0 * w.errS / w.reqS,
                100.0 * w.errC / w.reqC, w.reqC, v))
        if (v == "FAILED" && ++failures > TOLERATED_FAILURES) {
            println("ROLLBACK: weight 0%")
            return
        }
        if (v == "PASSED") failures = 0
    }
    println("PROMOTED")
}

fun main() {
    execute("bug that only shows up under load", listOf(
        Window(5, 19_000, 95, 1_000, 7),
        Window(25, 15_000, 75, 5_000, 160),
        Window(25, 15_000, 78, 5_000, 410),
        Window(50, 10_000, 50, 10_000, 1_200)))
    execute("night with little traffic", listOf(
        Window(5, 2_280, 11, 120, 3),
        Window(5, 11_400, 57, 600, 3)))
}
```

```output
== bug that only shows up under load
weight  5% | stable 0.50% | canary 0.70% (1000 req) -> PASSED
weight 25% | stable 0.50% | canary 3.20% (5000 req) -> FAILED
weight 25% | stable 0.52% | canary 8.20% (5000 req) -> FAILED
ROLLBACK: weight 0%
== night with little traffic
weight  5% | stable 0.48% | canary 2.50% (120 req) -> INCONCLUSIVE
weight  5% | stable 0.50% | canary 0.50% (600 req) -> PASSED
PROMOTED
```

```notes
6 = "With 120 requests, 1 error is almost 1 point. A small sample misleads."
14 = "Same-interval comparison: a slow database for everyone isn't the canary's fault."
26 = "The stable never went offline. Rollback is just routing."
37 = "The small pool only blows up under load: 5% passes, 25% fails. Hence the weight rises in steps."
```

```python name=canary_analysis.py
from typing import NamedTuple


class Window(NamedTuple):
    weight: int
    req_s: int  # stable
    err_s: int
    req_c: int  # canary
    err_c: int


MIN_SAMPLE = 500
MARGIN = 0.01
TOLERATED_FAILURES = 1


def evaluate(w: Window) -> str:
    if w.req_c < MIN_SAMPLE:
        return "INCONCLUSIVE"
    ok = w.err_c / w.req_c <= w.err_s / w.req_s + MARGIN
    return "PASSED" if ok else "FAILED"


def execute(name: str, windows: list[Window]) -> None:
    print("==", name)
    failures = 0
    for w in windows:
        v = evaluate(w)
        print(f"weight {w.weight:2}% | "
              f"stable {w.err_s / w.req_s:.2%} | "
              f"canary {w.err_c / w.req_c:.2%} "
              f"({w.req_c} req) -> {v}")
        if v == "FAILED":
            failures += 1
            if failures > TOLERATED_FAILURES:
                print("ROLLBACK: weight 0%")
                return
        elif v == "PASSED":
            failures = 0
    print("PROMOTED")


execute("bug that only shows up under load", [
    Window(5, 19_000, 95, 1_000, 7),
    Window(25, 15_000, 75, 5_000, 160),
    Window(25, 15_000, 78, 5_000, 410),
    Window(50, 10_000, 50, 10_000, 1_200)])
execute("night with little traffic", [
    Window(5, 2_280, 11, 120, 3),
    Window(5, 11_400, 57, 600, 3)])
```

```output
== bug that only shows up under load
weight  5% | stable 0.50% | canary 0.70% (1000 req) -> PASSED
weight 25% | stable 0.50% | canary 3.20% (5000 req) -> FAILED
weight 25% | stable 0.52% | canary 8.20% (5000 req) -> FAILED
ROLLBACK: weight 0%
== night with little traffic
weight  5% | stable 0.48% | canary 2.50% (120 req) -> INCONCLUSIVE
weight  5% | stable 0.50% | canary 0.50% (600 req) -> PASSED
PROMOTED
```

```notes
12 = "With 120 requests, 1 error is almost 1 point. A small sample misleads."
20 = "Same-interval comparison: a slow database for everyone isn't the canary's fault."
36 = "The stable never went offline. Rollback is just routing."
45 = "The small pool only blows up under load: 5% passes, 25% fails. Hence the weight rises in steps."
```

```go name=canary_analysis.go
package main

import "fmt"

type Window struct {
	weight     int
	reqE, errE int // stable
	reqC, errC int // canary
}

const (
	minSample   = 500
	margin      = 0.01
	maxFailures = 1
)

func rate(errs, total int) float64 {
	return float64(errs) / float64(total)
}

func evaluate(w Window) string {
	if w.reqC < minSample {
		return "INCONCLUSIVE"
	}
	if rate(w.errC, w.reqC) <= rate(w.errE, w.reqE)+margin {
		return "PASSED"
	}
	return "FAILED"
}

func execute(name string, windows []Window) {
	fmt.Println("==", name)
	failures := 0
	for _, w := range windows {
		v := evaluate(w)
		fmt.Printf("weight %2d%% | stable %.2f%% | "+
			"canary %.2f%% (%d req) -> %s\n",
			w.weight, 100*rate(w.errE, w.reqE),
			100*rate(w.errC, w.reqC), w.reqC, v)
		switch v {
		case "FAILED":
			failures++
			if failures > maxFailures {
				fmt.Println("ROLLBACK: weight 0%")
				return
			}
		case "PASSED":
			failures = 0
		}
	}
	fmt.Println("PROMOTED")
}

func main() {
	execute("bug that only shows up under load", []Window{
		{5, 19_000, 95, 1_000, 7},
		{25, 15_000, 75, 5_000, 160},
		{25, 15_000, 78, 5_000, 410},
		{50, 10_000, 50, 10_000, 1_200}})
	execute("night with little traffic", []Window{
		{5, 2_280, 11, 120, 3},
		{5, 11_400, 57, 600, 3}})
}
```

```output
== bug that only shows up under load
weight  5% | stable 0.50% | canary 0.70% (1000 req) -> PASSED
weight 25% | stable 0.50% | canary 3.20% (5000 req) -> FAILED
weight 25% | stable 0.52% | canary 8.20% (5000 req) -> FAILED
ROLLBACK: weight 0%
== night with little traffic
weight  5% | stable 0.48% | canary 2.50% (120 req) -> INCONCLUSIVE
weight  5% | stable 0.50% | canary 0.50% (600 req) -> PASSED
PROMOTED
```

```notes
12 = "With 120 requests, 1 error is almost 1 point. A small sample misleads."
25 = "Same-interval comparison: a slow database for everyone isn't the canary's fault."
44 = "The stable never went offline. Rollback is just routing."
57 = "The small pool only blows up under load: 5% passes, 25% fails. Hence the weight rises in steps."
```

```typescript name=canary_analysis.ts
type Window = {
  weight: number;
  reqS: number; errS: number; // stable
  reqC: number; errC: number; // canary
};

const MIN_SAMPLE = 500;
const MARGIN = 0.01;
const TOLERATED_FAILURES = 1;

function evaluate(w: Window): "PASSED" | "FAILED" | "INCONCLUSIVE" {
  if (w.reqC < MIN_SAMPLE) return "INCONCLUSIVE";
  const ok = w.errC / w.reqC <= w.errS / w.reqS + MARGIN;
  return ok ? "PASSED" : "FAILED";
}

const percent = (errors: number, total: number): string =>
  `${((100 * errors) / total).toFixed(2)}%`;

function run(name: string, windows: Window[]): void {
  console.log(`== ${name}`);
  let failures = 0;
  for (const w of windows) {
    const v = evaluate(w);
    console.log(`weight ${String(w.weight).padStart(2)}% | ` +
      `stable ${percent(w.errS, w.reqS)} | ` +
      `canary ${percent(w.errC, w.reqC)} (${w.reqC} req) -> ${v}`);
    if (v === "FAILED" && ++failures > TOLERATED_FAILURES) {
      console.log("ROLLBACK: weight 0%");
      return;
    }
    if (v === "PASSED") failures = 0;
  }
  console.log("PROMOTED");
}

const at = (weight: number, reqS: number, errS: number,
  reqC: number, errC: number): Window =>
  ({ weight, reqS, errS, reqC, errC });

run("bug that only shows up under load", [
  at(5, 19_000, 95, 1_000, 7),
  at(25, 15_000, 75, 5_000, 160),
  at(25, 15_000, 78, 5_000, 410),
  at(50, 10_000, 50, 10_000, 1_200),
]);
run("night with little traffic", [
  at(5, 2_280, 11, 120, 3),
  at(5, 11_400, 57, 600, 3),
]);
```

```output
== bug that only shows up under load
weight  5% | stable 0.50% | canary 0.70% (1000 req) -> PASSED
weight 25% | stable 0.50% | canary 3.20% (5000 req) -> FAILED
weight 25% | stable 0.52% | canary 8.20% (5000 req) -> FAILED
ROLLBACK: weight 0%
== night with little traffic
weight  5% | stable 0.48% | canary 2.50% (120 req) -> INCONCLUSIVE
weight  5% | stable 0.50% | canary 0.50% (600 req) -> PASSED
PROMOTED
```

```notes
12 = "With 120 requests, 1 error is almost 1 point. A small sample misleads."
13 = "Same-interval comparison: a slow database for everyone isn't the canary's fault."
29 = "The stable never went offline. Rollback is just routing."
43 = "The small pool only blows up under load: 5% passes, 25% fails. Hence the weight rises in steps."
```

```cpp name=canary_analysis.cpp
#include <print>
#include <string>
#include <vector>

struct Window {
    int weight;
    long req_s, err_s, req_c, err_c;
};

const long MIN_SAMPLE = 500;
const double MARGIN = 0.01;
const int TOLERATED_FAILURES = 1;

double rate(long err, long req) { return static_cast<double>(err) / req; }

std::string evaluate(const Window& w) {
    if (w.req_c < MIN_SAMPLE)
        return "INCONCLUSIVE";
    double stable = rate(w.err_s, w.req_s);
    double canary = rate(w.err_c, w.req_c);
    return canary <= stable + MARGIN ? "PASSED" : "FAILED";
}

void execute(const std::string& name, const std::vector<Window>& windows) {
    std::println("== {}", name);
    int failures = 0;
    for (const auto& w : windows) {
        std::string v = evaluate(w);
        std::println("weight {:2}% | stable {:.2f}% | canary {:.2f}% ({} req) -> {}", w.weight,
                     100 * rate(w.err_s, w.req_s), 100 * rate(w.err_c, w.req_c), w.req_c, v);
        if (v == "FAILED" && ++failures > TOLERATED_FAILURES) {
            std::println("ROLLBACK: weight 0%");
            return;
        }
        if (v == "PASSED")
            failures = 0;
    }
    std::println("PROMOTED");
}

int main() {
    execute("bug that only shows up under load", {{5, 19'000, 95, 1'000, 7},
                                                  {25, 15'000, 75, 5'000, 160},
                                                  {25, 15'000, 78, 5'000, 410},
                                                  {50, 10'000, 50, 10'000, 1'200}});
    execute("night with little traffic", {{5, 2'280, 11, 120, 3}, {5, 11'400, 57, 600, 3}});
}
```

```output
== bug that only shows up under load
weight  5% | stable 0.50% | canary 0.70% (1000 req) -> PASSED
weight 25% | stable 0.50% | canary 3.20% (5000 req) -> FAILED
weight 25% | stable 0.52% | canary 8.20% (5000 req) -> FAILED
ROLLBACK: weight 0%
== night with little traffic
weight  5% | stable 0.48% | canary 2.50% (120 req) -> INCONCLUSIVE
weight  5% | stable 0.50% | canary 0.50% (600 req) -> PASSED
PROMOTED
```

```notes
17 = "With 120 requests, 1 error is almost 1 point. A small sample misleads."
19 = "Same-interval comparison: a slow database for everyone isn't the canary's fault."
32 = "The stable never went offline. Rollback is just routing."
43 = "The small pool only blows up under load: 5% passes, 25% fails. Hence the weight rises in steps."
```

```panel
kind = "list"
title = "In the cluster"
items = [
  "Argo Rollouts or Flagger do this with queries on Prometheus.",
  "Also watch p99 latency and a business metric: a bug can return 200 with a wrong value.",
]
```

## incidente-limite-fixo.log

{{quiz:c2-incident-1}}

# Rollback brings back the code, not the database

- During rolling and canary, the new and the old version read the same database at the same time.
- Rolling back the image doesn't roll back the database: a destructive migration breaks the old version, and Flyway doesn't undo it.
- Expand/contract: add, write to both, backfill, switch the reads, and only in a later release remove.

## V23__release.sql

{{quiz:c3-trap-1}}

## ideia.md

```md
# One database for both versions
- In rolling and canary, the new and the old version read the same database at the same time.
- **Flyway** doesn't undo a migration: rolling back the image after a destructive migration breaks the old version.
- **Alembic** has `downgrade`, but it doesn't bring back the data a `DROP` erased.
- **Expand/contract**: add the new column, write to both, do the **backfill** (filling in the old data) in batches and switch the reads.
- Only in a later release remove the old column. The destructive step comes last and alone.
```

```notes
5 = "`cpf` (Brazil's taxpayer ID) accepts null from step 1, so v3's INSERTs don't break."
```

```panel
kind = "flow"
title = "Renaming cpf to document"
steps = [
  "expand",
  "v2 writes to both",
  "backfill in batches",
  "v3 reads only document",
  "contract",
]
```

## ExpandContract.java

```java
import java.util.*;

public class ExpandContract {
    static final Map<String, Set<String>> USES = Map.of(
        "v1", Set.of("cpf"),
        "v2", Set.of("cpf", "document"),
        "v3", Set.of("document"));

    record Step(String name, Set<String> schema,
            List<String> running, String rollbackTo) {}

    static boolean serves(Step p, String v) {
        return p.schema().containsAll(USES.get(v));
    }

    static void run(String name, List<Step> ps) {
        System.out.println(name);
        for (var p : ps) {
            var breaking = p.running().stream()
                .filter(v -> !serves(p, v)).toList();
            System.out.println("  " + p.name()
                + ": breaks " + breaking
                + " | back to " + p.rollbackTo() + ": "
                + (serves(p, p.rollbackTo())
                    ? "ok" : "BREAKS"));
        }
    }

    public static void main(String[] a) {
        var cd = Set.of("cpf", "document");
        var d = Set.of("document");
        run("all at once", List.of(
            new Step("RENAME cpf to document", d,
                List.of("v1", "v3"), "v1")));
        run("expand/contract", List.of(
            new Step("ADD document", cd,
                List.of("v1"), "v1"),
            new Step("deploy v2", cd,
                List.of("v1", "v2"), "v1"),
            new Step("deploy v3", cd,
                List.of("v2", "v3"), "v2"),
            new Step("DROP cpf", d,
                List.of("v3"), "v2")));
    }
}
```

```output
all at once
  RENAME cpf to document: breaks [v1] | back to v1: BREAKS
expand/contract
  ADD document: breaks [] | back to v1: ok
  deploy v2: breaks [] | back to v1: ok
  deploy v3: breaks [] | back to v2: ok
  DROP cpf: breaks [] | back to v2: BREAKS
```

```notes
13 = "The schema serves the version if it has all the columns that version uses."
42 = "The destructive step comes last and alone: here the rollback to v2 no longer exists."
```

```kotlin name=expand_contract.kt
val uses = mapOf(
    "v1" to setOf("cpf"),
    "v2" to setOf("cpf", "document"),
    "v3" to setOf("document"))

data class Step(val name: String, val schema: Set<String>,
    val running: List<String>, val rollbackTo: String)

fun serves(p: Step, v: String) =
    p.schema.containsAll(uses.getValue(v))

fun run(name: String, ps: List<Step>) {
    println(name)
    for (p in ps) {
        val breaking = p.running.filterNot { serves(p, it) }
        println("  ${p.name}: breaks $breaking | back to ${p.rollbackTo}: " +
            if (serves(p, p.rollbackTo)) "ok" else "BREAKS")
    }
}

fun main() {
    val cd = setOf("cpf", "document")
    val d = setOf("document")
    run("all at once", listOf(
        Step("RENAME cpf to document", d,
            listOf("v1", "v3"), "v1")))
    run("expand/contract", listOf(
        Step("ADD document", cd, listOf("v1"), "v1"),
        Step("deploy v2", cd, listOf("v1", "v2"), "v1"),
        Step("deploy v3", cd, listOf("v2", "v3"), "v2"),
        Step("DROP cpf", d, listOf("v3"), "v2")))
}
```

```output
all at once
  RENAME cpf to document: breaks [v1] | back to v1: BREAKS
expand/contract
  ADD document: breaks [] | back to v1: ok
  deploy v2: breaks [] | back to v1: ok
  deploy v3: breaks [] | back to v2: ok
  DROP cpf: breaks [] | back to v2: BREAKS
```

```notes
10 = "The schema serves the version if it has all the columns that version uses."
31 = "The destructive step comes last and alone: here the rollback to v2 no longer exists."
```

```python name=expand_contract.py
from typing import NamedTuple

USES = {
    "v1": {"cpf"},
    "v2": {"cpf", "document"},
    "v3": {"document"},
}


class Step(NamedTuple):
    name: str
    schema: set[str]
    running: list[str]
    rollback_to: str


def serves(step: Step, version: str) -> bool:
    return USES[version] <= step.schema


def run(name: str, steps: list[Step]) -> None:
    print(name)
    for s in steps:
        breaking = [v for v in s.running if not serves(s, v)]
        back = "ok" if serves(s, s.rollback_to) else "BREAKS"
        print(f"  {s.name}: breaks {breaking} "
              f"| back to {s.rollback_to}: {back}")


both = {"cpf", "document"}
new = {"document"}
run("all at once", [
    Step("RENAME cpf to document", new, ["v1", "v3"], "v1")])
run("expand/contract", [
    Step("ADD document", both, ["v1"], "v1"),
    Step("deploy v2", both, ["v1", "v2"], "v1"),
    Step("deploy v3", both, ["v2", "v3"], "v2"),
    Step("DROP cpf", new, ["v3"], "v2")])
```

```output
all at once
  RENAME cpf to document: breaks ['v1'] | back to v1: BREAKS
expand/contract
  ADD document: breaks [] | back to v1: ok
  deploy v2: breaks [] | back to v1: ok
  deploy v3: breaks [] | back to v2: ok
  DROP cpf: breaks [] | back to v2: BREAKS
```

```notes
18 = "The schema serves the version if it has all the columns that version uses."
38 = "The destructive step comes last and alone: here the rollback to v2 no longer exists."
```

```go name=expand_contract.go
package main

import (
	"fmt"
	"slices"
)

var uses = map[string][]string{
	"v1": {"cpf"},
	"v2": {"cpf", "document"},
	"v3": {"document"},
}

type Step struct {
	name    string
	schema  []string
	running []string
	back    string
}

func serve(p Step, version string) bool {
	for _, column := range uses[version] {
		if !slices.Contains(p.schema, column) {
			return false
		}
	}
	return true
}

func run(name string, steps []Step) {
	fmt.Println(name)
	for _, p := range steps {
		var broken []string
		for _, v := range p.running {
			if !serve(p, v) {
				broken = append(broken, v)
			}
		}
		end := "BREAKS"
		if serve(p, p.back) {
			end = "ok"
		}
		fmt.Printf("  %s: breaks %v | back to %s: %s\n",
			p.name, broken, p.back, end)
	}
}

func main() {
	both := []string{"cpf", "document"}
	only := []string{"document"}
	run("all at once", []Step{
		{"RENAME cpf to document", only,
			[]string{"v1", "v3"}, "v1"}})
	run("expand/contract", []Step{
		{"ADD document", both, []string{"v1"}, "v1"},
		{"deploy v2", both, []string{"v1", "v2"}, "v1"},
		{"deploy v3", both, []string{"v2", "v3"}, "v2"},
		{"DROP cpf", only, []string{"v3"}, "v2"}})
}
```

```output
all at once
  RENAME cpf to document: breaks [v1] | back to v1: BREAKS
expand/contract
  ADD document: breaks [] | back to v1: ok
  deploy v2: breaks [] | back to v1: ok
  deploy v3: breaks [] | back to v2: ok
  DROP cpf: breaks [] | back to v2: BREAKS
```

```notes
21 = "The schema serves the version if it has all the columns that version uses."
58 = "The destructive step comes last and alone: here the rollback to v2 no longer exists."
```

```typescript name=expand_contract.ts
const USES = {
  v1: ["cpf"],
  v2: ["cpf", "document"],
  v3: ["document"],
};
type Version = keyof typeof USES;

type Step = {
  name: string;
  schema: Set<string>;
  running: Version[];
  rollbackTo: Version;
};

function serves(p: Step, v: Version): boolean {
  return USES[v].every((column) => p.schema.has(column));
}

function run(title: string, steps: Step[]): void {
  console.log(title);
  for (const p of steps) {
    const breaking = p.running.filter((v) => !serves(p, v));
    const back = serves(p, p.rollbackTo) ? "ok" : "BREAKS";
    console.log(`  ${p.name}: breaks [${breaking.join(", ")}]` +
      ` | back to ${p.rollbackTo}: ${back}`);
  }
}

const step = (name: string, schema: Set<string>,
  running: Version[], rollbackTo: Version): Step =>
  ({ name, schema, running, rollbackTo });

const both = new Set(["cpf", "document"]);
const only = new Set(["document"]);
run("all at once", [
  step("RENAME cpf to document", only, ["v1", "v3"], "v1"),
]);
run("expand/contract", [
  step("ADD document", both, ["v1"], "v1"),
  step("deploy v2", both, ["v1", "v2"], "v1"),
  step("deploy v3", both, ["v2", "v3"], "v2"),
  step("DROP cpf", only, ["v3"], "v2"),
]);
```

```output
all at once
  RENAME cpf to document: breaks [v1] | back to v1: BREAKS
expand/contract
  ADD document: breaks [] | back to v1: ok
  deploy v2: breaks [] | back to v1: ok
  deploy v3: breaks [] | back to v2: ok
  DROP cpf: breaks [] | back to v2: BREAKS
```

```notes
16 = "The schema serves the version if it has all the columns that version uses."
42 = "The destructive step comes last and alone: here the rollback to v2 no longer exists."
```

```cpp name=expand_contract.cpp
#include <algorithm>
#include <map>
#include <print>
#include <set>
#include <string>
#include <vector>

using Columns = std::set<std::string>;

const std::map<std::string, Columns> USES{
    {"v1", {"cpf"}}, {"v2", {"cpf", "document"}}, {"v3", {"document"}}};

struct Step {
    std::string name;
    Columns schema;
    std::vector<std::string> running;
    std::string rollback_to;
};

bool serves(const Step& p, const std::string& v) {
    return std::ranges::includes(p.schema, USES.at(v));
}

void run(const std::string& name, const std::vector<Step>& steps) {
    std::println("{}", name);
    for (const auto& p : steps) {
        std::vector<std::string> breaking;
        for (const auto& v : p.running)
            if (!serves(p, v))
                breaking.push_back(v);
        std::println("  {}: breaks {::} | back to {}: {}", p.name, breaking, p.rollback_to,
                     serves(p, p.rollback_to) ? "ok" : "BREAKS");
    }
}

int main() {
    Columns cd{"cpf", "document"};
    Columns d{"document"};
    run("all at once", {{"RENAME cpf to document", d, {"v1", "v3"}, "v1"}});
    run("expand/contract", {{"ADD document", cd, {"v1"}, "v1"},
                            {"deploy v2", cd, {"v1", "v2"}, "v1"},
                            {"deploy v3", cd, {"v2", "v3"}, "v2"},
                            {"DROP cpf", d, {"v3"}, "v2"}});
}
```

```output
all at once
  RENAME cpf to document: breaks [v1] | back to v1: BREAKS
expand/contract
  ADD document: breaks [] | back to v1: ok
  deploy v2: breaks [] | back to v1: ok
  deploy v3: breaks [] | back to v2: ok
  DROP cpf: breaks [] | back to v2: BREAKS
```

```notes
21 = "The schema serves the version if it has all the columns that version uses."
43 = "The destructive step comes last and alone: here the rollback to v2 no longer exists."
```

# Deploying is not releasing

- A feature flag separates deploying (the code is in production) from releasing (the customer sees it). Turning the flag off is faster than any rollback.
- The bucket comes from the flag name and the customer id: going from 10% to 50% only adds customers.
- An unknown flag is off. A release flag has an owner and a deadline, and leaves the code after 100%.

## ideia.md

```md
# Deploying is not releasing
- A **feature flag** is the circuit breaker: the new code goes to production switched off.
- **Deploying**: the code is there. **Releasing**: the customer sees it.
- **Kill switch**: zeroing the flag in operation, with no build or deploy.
- A flag is debt: each flag doubles the code paths.
```

```notes
5 = "Knight Capital, 2012: old code reactivated by a faulty deploy, US$ 460 million in 45 minutes. Lesson: remove flags and dead code."
```

```panel
kind = "table"
title = "Two kinds of flag"
header = ["Flag", "Lifetime"]
rows = [
  ["release", "goes away after 100%"],
  ["operational (kill switch)", "can stay, with an owner and tests for both sides"],
]
```

## FeatureFlags.java

```java
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.zip.CRC32;

public class FeatureFlags {
    // flag -> % released (comes from a flag service)
    static final Map<String, Integer> pct =
        new ConcurrentHashMap<>();

    // bucket 0 to 99: depends on the flag and the customer
    static int bucket(String flag, String cust) {
        var crc = new CRC32();
        crc.update((flag + ":" + cust).getBytes());
        return (int) (crc.getValue() % 100);
    }

    static boolean enabled(String flag, String cust) {
        int p = pct.getOrDefault(flag, 0);
        return bucket(flag, cust) < p;
    }

    static int enabledCount(String flag) {
        int n = 0;
        for (int i = 1; i <= 10_000; i++)
            if (enabled(flag, "customer-" + i)) n++;
        return n;
    }

    public static void main(String[] a) {
        var f = "pix-installments"; // Pix: Brazil's instant payment system
        pct.put(f, 10);
        System.out.println("10%: " + enabledCount(f)
            + " of 10000");
        var before = new boolean[10_001];
        for (int i = 1; i <= 10_000; i++)
            before[i] = enabled(f, "customer-" + i);
        pct.put(f, 50);
        int lost = 0;
        for (int i = 1; i <= 10_000; i++)
            if (before[i] && !enabled(f, "customer-" + i))
                lost++;
        System.out.println("50%: " + enabledCount(f)
            + " of 10000, lost: " + lost);
        var c = "customer-42";
        System.out.println(c + " in bucket "
            + bucket(f, c) + ": " + enabled(f, c));
        pct.put(f, 0);
        System.out.println("kill switch: " + enabledCount(f));
        System.out.println("flag that doesn't exist: "
            + enabled("forgotten-flag", c));
    }
}
```

```output
10%: 1009 of 10000
50%: 5009 of 10000, lost: 0
customer-42 in bucket 49: true
kill switch: 0
flag that doesn't exist: false
```

```notes
13 = "The flag name spreads the risk across customers. Without it, the same 10% get every novelty first."
18 = "An unknown flag is off: a safe default."
47 = "No build, no deploy: just zero the percentage."
```

```kotlin name=feature_flags.kt
import java.util.concurrent.ConcurrentHashMap
import java.util.zip.CRC32

// flag -> % released (comes from a flag service)
val pct = ConcurrentHashMap<String, Int>()

// bucket 0 to 99: depends on the flag and the customer
fun bucket(flag: String, cust: String): Int {
    val crc = CRC32()
    crc.update("$flag:$cust".toByteArray())
    return (crc.value % 100).toInt()
}

fun enabled(flag: String, cust: String) =
    bucket(flag, cust) < pct.getOrDefault(flag, 0)

fun enabledCount(flag: String) =
    (1..10_000).count { enabled(flag, "customer-$it") }

fun main() {
    val f = "pix-installments" // Pix: Brazil's instant payment system
    pct[f] = 10
    println("10%: ${enabledCount(f)} of 10000")
    val before = (1..10_000).filter { enabled(f, "customer-$it") }
    pct[f] = 50
    val lost = before.count { !enabled(f, "customer-$it") }
    println("50%: ${enabledCount(f)} of 10000, lost: $lost")
    val c = "customer-42"
    println("$c in bucket ${bucket(f, c)}: ${enabled(f, c)}")
    pct[f] = 0
    println("kill switch: ${enabledCount(f)}")
    println("flag that doesn't exist: ${enabled("forgotten-flag", c)}")
}
```

```output
10%: 1009 of 10000
50%: 5009 of 10000, lost: 0
customer-42 in bucket 49: true
kill switch: 0
flag that doesn't exist: false
```

```notes
10 = "The flag name spreads the risk across customers. Without it, the same 10% get every novelty first."
15 = "An unknown flag is off: a safe default."
30 = "No build, no deploy: just zero the percentage."
```

```python name=feature_flags.py
from zlib import crc32

# flag -> % released (comes from a flag service)
pct: dict[str, int] = {}


# bucket 0 to 99: depends on the flag and the customer
def bucket(flag: str, customer: str) -> int:
    return crc32(f"{flag}:{customer}".encode()) % 100


def enabled(flag: str, customer: str) -> bool:
    return bucket(flag, customer) < pct.get(flag, 0)


def enabled_set(flag: str) -> set[int]:
    return {i for i in range(1, 10_001)
            if enabled(flag, f"customer-{i}")}


flag = "pix-installments"  # Pix: Brazil's instant payment system
pct[flag] = 10
before = enabled_set(flag)
print(f"10%: {len(before)} of 10000")
pct[flag] = 50
after = enabled_set(flag)
print(f"50%: {len(after)} of 10000, lost: {len(before - after)}")
c = "customer-42"
print(f"{c} in bucket {bucket(flag, c)}: {enabled(flag, c)}")
pct[flag] = 0
print("kill switch:", len(enabled_set(flag)))
print("flag that doesn't exist:", enabled("forgotten-flag", c))
```

```output
10%: 1009 of 10000
50%: 5009 of 10000, lost: 0
customer-42 in bucket 49: True
kill switch: 0
flag that doesn't exist: False
```

```notes
9 = "The flag name spreads the risk across customers. Without it, the same 10% get every novelty first."
13 = "An unknown flag is off: a safe default."
30 = "No build, no deploy: just zero the percentage."
```

```go name=feature_flags.go
package main

import (
	"fmt"
	"hash/crc32"
	"sync"
)

// flag -> % enabled (comes from a flag service)
var pct sync.Map

// bucket 0 to 99: depends on flag and customer
func bucket(flag, customer string) int {
	sum := crc32.ChecksumIEEE([]byte(flag + ":" + customer))
	return int(sum % 100)
}

func enabled(flag, customer string) bool {
	p, ok := pct.Load(flag)
	return ok && bucket(flag, customer) < p.(int)
}

func enabledSet(flag string) map[int]bool {
	who := map[int]bool{}
	for i := 1; i <= 10_000; i++ {
		if enabled(flag, fmt.Sprintf("customer-%d", i)) {
			who[i] = true
		}
	}
	return who
}

func main() {
	flag := "pix-installments"
	pct.Store(flag, 10)
	before := enabledSet(flag)
	fmt.Printf("10%%: %d of 10000\n", len(before))
	pct.Store(flag, 50)
	after := enabledSet(flag)
	lost := 0
	for i := range before {
		if !after[i] {
			lost++
		}
	}
	fmt.Printf("50%%: %d of 10000, lost: %d\n",
		len(after), lost)
	c := "customer-42"
	fmt.Printf("%s in bucket %d: %t\n",
		c, bucket(flag, c), enabled(flag, c))
	pct.Store(flag, 0)
	fmt.Println("kill switch:", len(enabledSet(flag)))
	fmt.Println("flag that does not exist:",
		enabled("forgotten-flag", c))
}
```

```output
10%: 1009 of 10000
50%: 5009 of 10000, lost: 0
customer-42 in bucket 49: true
kill switch: 0
flag that does not exist: false
```

```notes
14 = "The flag name spreads the risk across customers. Without it, the same 10% get every novelty first."
20 = "An unknown flag is off: a safe default."
51 = "No build, no deploy: just zero the percentage."
```

```typescript name=feature_flags.ts
import { crc32 } from "node:zlib";

// flag -> % released (comes from a flag service)
const pct = new Map<string, number>();

// bucket 0 to 99: depends on the flag and the customer
function bucket(flag: string, cust: string): number {
  return crc32(`${flag}:${cust}`) % 100;
}

function enabled(flag: string, cust: string): boolean {
  return bucket(flag, cust) < (pct.get(flag) ?? 0);
}

const customers = Array.from({ length: 10_000 },
  (_, i) => `customer-${i + 1}`);

function reached(flag: string): string[] {
  return customers.filter((cust) => enabled(flag, cust));
}

const f = "pix-installments"; // Pix: Brazil's instant payments
pct.set(f, 10);
const before = reached(f);
console.log(`10%: ${before.length} of 10000`);
pct.set(f, 50);
const lost = before.filter((cust) => !enabled(f, cust)).length;
console.log(`50%: ${reached(f).length} of 10000, ` +
  `lost: ${lost}`);
const c = "customer-42";
console.log(`${c} in bucket ${bucket(f, c)}: ${enabled(f, c)}`);
pct.set(f, 0);
console.log(`kill switch: ${reached(f).length}`);
const ghost = enabled("forgotten-flag", c);
console.log(`flag that doesn't exist: ${ghost}`);
```

```output
10%: 1009 of 10000
50%: 5009 of 10000, lost: 0
customer-42 in bucket 49: true
kill switch: 0
flag that doesn't exist: false
```

```notes
8 = "The flag name spreads the risk across customers. Without it, the same 10% get every novelty first."
12 = "An unknown flag is off: a safe default."
32 = "No build, no deploy: just zero the percentage."
```

```cpp name=feature_flags.cpp
#include <cstdint>
#include <map>
#include <print>
#include <string>
#include <vector>

// flag -> % released (comes from a flag service)
std::map<std::string, int> pct;

// CRC-32 by hand (the same as in zip)
std::uint32_t crc32(const std::string& s) {
    std::uint32_t crc = 0xFFFFFFFF;
    for (unsigned char byte : s) {
        crc ^= byte;
        for (int i = 0; i < 8; i++)
            crc = crc >> 1 ^ (crc & 1 ? 0xEDB88320 : 0);
    }
    return ~crc;
}

// bucket 0 to 99: depends on the flag and the customer
int bucket(const std::string& flag, const std::string& cust) {
    return static_cast<int>(crc32(flag + ":" + cust) % 100);
}

bool enabled(const std::string& flag, const std::string& cust) {
    auto it = pct.find(flag);
    int p = it == pct.end() ? 0 : it->second;
    return bucket(flag, cust) < p;
}

int enabled_count(const std::string& flag) {
    int n = 0;
    for (int i = 1; i <= 10'000; i++)
        if (enabled(flag, "customer-" + std::to_string(i)))
            n++;
    return n;
}

int main() {
    std::string f = "pix-installments"; // Pix: Brazil's instant payment system
    pct[f] = 10;
    std::println("10%: {} of 10000", enabled_count(f));
    std::vector<bool> before(10'001);
    for (int i = 1; i <= 10'000; i++)
        before[i] = enabled(f, "customer-" + std::to_string(i));
    pct[f] = 50;
    int lost = 0;
    for (int i = 1; i <= 10'000; i++)
        if (before[i] && !enabled(f, "customer-" + std::to_string(i)))
            lost++;
    std::println("50%: {} of 10000, lost: {}", enabled_count(f), lost);
    std::string c = "customer-42";
    std::println("{} in bucket {}: {}", c, bucket(f, c), enabled(f, c));
    pct[f] = 0;
    std::println("kill switch: {}", enabled_count(f));
    std::println("flag that doesn't exist: {}", enabled("forgotten-flag", c));
}
```

```output
10%: 1009 of 10000
50%: 5009 of 10000, lost: 0
customer-42 in bucket 49: true
kill switch: 0
flag that doesn't exist: false
```

```notes
23 = "The flag name spreads the risk across customers. Without it, the same 10% get every novelty first."
28 = "An unknown flag is off: a safe default."
55 = "No build, no deploy: just zero the percentage."
```

## armadilha.java

{{quiz:c4-trap-1}}

# Dark launch, and one repository or many

- Dark launch: the new path runs on real traffic, its answer is compared and thrown away, and it must have no side effects.
- It is deploy without release; a parallel run is that comparison carried until the old path can leave.
- Monorepo makes a change across projects one commit; multirepo keeps teams apart and versions what they share. Neither deploys two services at once.

## idea.md

```md
# Rehearse with the lights off
The new cook makes the same order in the back; the customer gets the old cook's plate.
- Old answer goes to the customer; new one is only **compared**.
- No writes, e-mails or charges from the dark path, or they happen twice.
- It costs extra load: sample if needed.
- **Monorepo**: one commit changes the library and its users; CI must build only what was touched.
- **Multirepo**: each team has its pace; the shared library is released with a version.
- Either way, old and new live together during a rollout.
```

```panel
kind = "table"
title = "Ways to try new code"
header = ["Technique", "Who sees the new answer"]
rows = [
  ["Dark launch", "nobody"],
  ["Canary", "a slice of customers"],
  ["Flag release", "whoever you choose"],
]
```

## DarkLaunch.java

```java
import java.util.*;

public class DarkLaunch {
    static int oldFee(int grams) {
        return grams <= 1000 ? 1500 : 2500;
    }

    static int newFee(int grams) {
        return grams < 1000 ? 1500 : 2500;
    }

    public static void main(String[] args) {
        int mismatches = 0;
        var shown = new ArrayList<Integer>();
        for (int grams : new int[] {300, 1000, 1800}) {
            int fee = oldFee(grams);
            int dark = newFee(grams); // never shown
            if (dark != fee) {
                mismatches++;
                System.out.println("differs at "
                    + grams + " g: old " + fee
                    + ", new " + dark);
            }
            shown.add(fee);
        }
        System.out.println("customer saw: " + shown);
        System.out.println("mismatches: " + mismatches);
    }
}
```

```output
differs at 1000 g: old 1500, new 2500
customer saw: [1500, 1500, 2500]
mismatches: 1
```

```notes
17 = "The new result is computed and never returned."
```

```kotlin name=dark_launch.kt
fun oldFee(grams: Int) =
    if (grams <= 1000) 1500 else 2500

fun newFee(grams: Int) =
    if (grams < 1000) 1500 else 2500

fun main() {
    var mismatches = 0
    val shown = mutableListOf<Int>()
    for (grams in listOf(300, 1000, 1800)) {
        val fee = oldFee(grams)
        val dark = newFee(grams) // never shown
        if (dark != fee) {
            mismatches++
            println("differs at $grams g: old $fee, new $dark")
        }
        shown.add(fee)
    }
    println("customer saw: $shown")
    println("mismatches: $mismatches")
}
```

```output
differs at 1000 g: old 1500, new 2500
customer saw: [1500, 1500, 2500]
mismatches: 1
```

```notes
12 = "The new result is computed and never returned."
```

```python name=dark_launch.py
def old_fee(grams: int) -> int:
    return 1500 if grams <= 1000 else 2500


def new_fee(grams: int) -> int:
    return 1500 if grams < 1000 else 2500


mismatches = 0
shown = []
for grams in (300, 1000, 1800):
    fee = old_fee(grams)
    dark = new_fee(grams)  # never shown
    if dark != fee:
        mismatches += 1
        print(f"differs at {grams} g: old {fee}, new {dark}")
    shown.append(fee)
print("customer saw:", shown)
print("mismatches:", mismatches)
```

```output
differs at 1000 g: old 1500, new 2500
customer saw: [1500, 1500, 2500]
mismatches: 1
```

```notes
13 = "The new result is computed and never returned."
```

```go name=dark_launch.go
package main

import "fmt"

func oldShipping(grams int) int {
	if grams <= 1000 {
		return 1500
	}
	return 2500
}

func newShipping(grams int) int {
	if grams < 1000 {
		return 1500
	}
	return 2500
}

func main() {
	mismatches := 0
	var shown []int
	for _, grams := range []int{300, 1000, 1800} {
		price := oldShipping(grams)
		dark := newShipping(grams) // nobody sees it
		if dark != price {
			mismatches++
			fmt.Printf("differs at %d g: old %d, new %d\n",
				grams, price, dark)
		}
		shown = append(shown, price)
	}
	fmt.Println("customer saw:", shown)
	fmt.Println("mismatches:", mismatches)
}
```

```output
differs at 1000 g: old 1500, new 2500
customer saw: [1500 1500 2500]
mismatches: 1
```

```notes
24 = "The new result is computed and never returned."
```

```typescript name=dark_launch.ts
function oldFee(grams: number): number {
  return grams <= 1000 ? 1500 : 2500;
}

function newFee(grams: number): number {
  return grams < 1000 ? 1500 : 2500;
}

let mismatches = 0;
const shown: number[] = [];
for (const grams of [300, 1000, 1800]) {
  const fee = oldFee(grams);
  const dark = newFee(grams); // never shown
  if (dark !== fee) {
    mismatches++;
    console.log(`differs at ${grams} g: ` +
      `old ${fee}, new ${dark}`);
  }
  shown.push(fee);
}
console.log(`customer saw: [${shown.join(", ")}]`);
console.log(`mismatches: ${mismatches}`);
```

```output
differs at 1000 g: old 1500, new 2500
customer saw: [1500, 1500, 2500]
mismatches: 1
```

```notes
13 = "The new result is computed and never returned."
```

```cpp name=dark_launch.cpp
#include <print>
#include <vector>

int old_fee(int grams) { return grams <= 1000 ? 1500 : 2500; }

int new_fee(int grams) { return grams < 1000 ? 1500 : 2500; }

int main() {
    int mismatches = 0;
    std::vector<int> shown;
    for (int grams : {300, 1000, 1800}) {
        int fee = old_fee(grams);
        int dark = new_fee(grams); // never shown
        if (dark != fee) {
            mismatches++;
            std::println("differs at {} g: old {}, new {}", grams, fee, dark);
        }
        shown.push_back(fee);
    }
    std::println("customer saw: {}", shown);
    std::println("mismatches: {}", mismatches);
}
```

```output
differs at 1000 g: old 1500, new 2500
customer saw: [1500, 1500, 2500]
mismatches: 1
```

```notes
18 = "The new result is computed and never returned."
```

## trap-dark.java

{{quiz:c5-trap-1}}

# Going deeper: what the interviewer digs into

- Flyway at each pod's startup ties the migration to startup. I prefer a Job before the rollout, with spring.flyway.enabled=false in the app.
- Every ALTER TABLE asks for an exclusive lock and joins the queue: short lock_timeout and retry. A big index is CREATE INDEX CONCURRENTLY, alone in its file.
- In GitOps, rollback is git revert. For the cloud, OIDC with an exact sub, no stored key.

## incidente-oidc.log

{{quiz:c5-incident-1}}

## gitops.md

```md
# GitOps, DORA and keyless identity
- In **GitOps**, CI opens a PR in the configuration repository and **Argo CD** pulls the state into the cluster. CI holds no cluster credential.
- Rollback is `git revert`. With `selfHeal` on (it is off by default), `kubectl rollout undo` gets undone.
- To know whether delivery improved, use the **DORA** metrics (DevOps Research and Assessment).
- For the cloud, **OIDC** (OpenID Connect) swaps a short-lived token for temporary credentials. The trust policy checks the exact `sub`.
```

```panel
kind = "table"
title = "DORA metrics"
caption = "Frequency alone misleads: it inflates with empty deploys."
header = ["Group", "Metric"]
rows = [
  ["throughput", "change lead time, deployment frequency, failed deployment recovery time"],
  ["instability", "change fail rate, deployment rework rate"],
]
```

## incidente-sync.log

{{quiz:c5-incident-2}}
