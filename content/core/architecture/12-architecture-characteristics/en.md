+++
title = "Architecture characteristics and trade-offs"
npc = "Structural Engineer Teodora Vão"
hello = [
  "A bridge is not built to be everything. It is built to carry one load, and I know which.",
  "Software is the same. Tell me what must hold, and I will tell you what it costs.",
]
after = "Few drivers, each with a number, and a check that rings when one slips."

[techniques.rank-the-drivers]
name = "Rank the drivers"
desc = "Agree with the business on the two or three characteristics that shape the design, and let the rest be good enough."

[techniques.give-it-a-number]
name = "Give it a number"
desc = "A characteristic becomes a requirement when it has a value, a unit, a place where it is measured and a time window."

[techniques.guard-with-a-check]
name = "Guard it with a check"
desc = "A fitness function in the pipeline or in production fails loudly when a driving characteristic drifts."
+++

# The few that shape the design

- A characteristic is a quality the system must have that is not a feature: availability, deployability, security.
- Most are implicit: nobody writes them down, everybody expects them.
- The driving ones are two or three. Each extra one costs money and pulls against the others.

## idea.md

```md
# The few that shape the design
- A **characteristic** (an "-ility") is a quality the system must have: availability, scalability, testability, security.
- A feature says what the system does. A characteristic decides how it must be built.
- Most are **implicit**: nobody writes "do not lose a paid order", everybody expects it.
- The **driving** ones are the two or three the design protects first.
- Each extra one adds cost and pulls against the others.
- Read the business to find them: a flash-sale shop fears downtime, a tax tool fears wrong numbers.
```

```notes
5 = "A fourth top priority usually means nobody ranked anything."
```

```panel
kind = "table"
title = "Same code base, different drivers"
header = ["Product", "Drivers"]
rows = [
  ["Flash-sale shop", "availability, elasticity, performance"],
  ["Payroll export", "correctness, auditability, security"],
  ["Internal wiki", "simplicity, cost, deployability"],
]
```

## incident-kickoff.txt

{{quiz:c1-incident-1}}

# From wish to number

- "Scalable" and "fast" cannot fail a test. A requirement needs a value, a unit and a place of measurement.
- Say where and when: the gateway, the server and the browser disagree, and a minute is not a month.
- Prefer percentiles to averages for anything users wait for.

## idea.md

```md
# From wish to number
- A wish: "the site must scale". A requirement: "3,000 checkouts per minute, p95 under 400 ms".
- Four parts: a **value**, a **unit**, **where** it is measured, over **which window**.
- Availability "99.9%" means little until you say: of which requests, measured where, per month or per year.
- Three families of numbers: operational (latency, errors), structural (build time, import cycles) and process (lead time).
- Use **percentiles** for waiting; an average hides the slow tail.
```

```notes
3 = "99.9% per month allows about 43 minutes of failure. Per year, about 8 hours."
```

```panel
kind = "table"
title = "Wish to requirement"
header = ["Wish", "Requirement"]
rows = [
  ["Reliable", "99.9% of API calls answer without a 5xx, per month, at the load balancer"],
  ["Easy to change", "a new release reaches users within 1 day of merge"],
  ["Fast", "search p95 under 300 ms at 200 requests per second"],
]
```

## trap-sheet.txt

{{quiz:c2-trap-1}}

# Trade-off analysis

- Each choice improves one driver by costing another. Compare options only on the drivers.
- Write the costs next to the gains. A design without a listed downside was not examined.
- Record the result as a short decision note, so the revisit condition is on paper.

## idea.md

```md
# Trade-off analysis
- No option is best. Each one is the least bad for **these** drivers.
- Compare two or three options, only on the drivers you ranked.
- Pairs that pull apart: low write latency and strong consistency across regions; strict security checks and speed; flexibility and simplicity.
- For each option list what it **gains** and what it **costs**.
- "No downside" means the downsides were not looked for.
- Keep the outcome as an ADR, with a condition to revisit it (see Technical leadership).
```

```panel
kind = "table"
title = "Receipt email at checkout"
header = ["Option", "Gains", "Costs"]
rows = [
  ["Call the mail provider inline", "simple; receipt is instant", "a mail outage fails the checkout"],
  ["Put it on a queue", "checkout stays fast and survives the outage", "receipt may be late; one more part to run"],
]
```

## trap-adr.txt

{{quiz:c3-trap-1}}

# Fitness functions

- A fitness function is an automated check that fails when a driving characteristic drifts.
- Atomic ones test one thing (no module imports a forbidden package). Holistic ones test the whole path (load test, error rate).
- Triggered ones run in the pipeline. Continuous ones watch production.

## idea.md

```md
# Fitness functions
- A **fitness function** is an automated check of a characteristic. It fails the build or raises an alert when the value drifts.
- **Atomic**: one rule, for instance "nothing in `domain` imports `web`", checked with a tool such as `ArchUnit`.
- **Holistic**: the whole path, for instance a load test that fails above p95 400 ms or 1% errors.
- **Triggered**: runs on each merge or each night.
- **Continuous**: watches production, for instance an alert on the error budget.
- Without the check, a target in a document decays in silence.
```

```notes
3 = "ArchUnit is a Java library that tests package dependencies as unit tests."
```

## incident-retro.txt

{{quiz:c4-incident-1}}

# Going deeper: the architecture quantum

- A quantum is the smallest part deployed on its own, with its own data and its own characteristics.
- Calls between quanta bind their characteristics together: a synchronous call makes the weaker one the limit.
- Parts with different drivers should not share one quantum.

## idea.md

```md
# The architecture quantum
- A **quantum** is a part that deploys on its own, owns its data and has its own driving characteristics.
- One system can hold several: checkout needs availability, the weekly report needs only correctness.
- A **synchronous** call ties the caller to the callee's availability. The weaker one becomes the limit (the serial availability from Monolith, SOA and microservices).
- A queue or event loosens that tie, and costs delay.
- Two parts with different drivers inside one quantum force the strictest driver on both, or hurt each other.
- So the split follows the drivers, not the nouns.
```

```panel
kind = "flow"
title = "Where the limit comes from"
steps = ["checkout 99.95%", "calls", "tax service 99.5%", "so checkout is at most 99.5%"]
```

## incident-monday.txt

{{quiz:c5-incident-1}}

## further-reading.md

```md
# Further reading
- *Fundamentals of Software Architecture*, Mark Richards and Neal Ford: the chapters on identifying, measuring and governing architecture characteristics.
- *Software Architecture: The Hard Parts*, Neal Ford, Mark Richards, Pramod Sadalage and Zhamak Dehghani: the chapters on trade-off analysis and quanta.
```
