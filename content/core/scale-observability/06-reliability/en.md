+++
title = "Reliability and incidents"
npc = "Ms. Iracema Comando"
hello = [
  "Quiet in the room. The panel only blinks when it matters.",
  "And nobody hunts for someone to blame. First we hold the load.",
]
after = "An alarm that rings for nothing teaches people to ignore it. Mine rings rarely and always counts."

[techniques.burn-rate]
name = "Burn-rate alert"
desc = "Wakes someone only if the budget burns above 14.4x over the last hour and also over the last 5 minutes."

[techniques.mitigate-first]
name = "Mitigate before understanding"
desc = "In an incident, roll back the deploy or turn off the flag first; the root cause is investigated once the impact is contained."

[techniques.blameless-postmortem]
name = "Blameless postmortem"
desc = "The action changes the system that let the error through, with an owner and a deadline, instead of asking one person to be careful."
+++

# The budget for what can fail

- SLI is the measurement, SLO is the target over a window, SLA is the contract, always looser than the SLO.
- Error budget = (1 - SLO) × window: 99.9% leaves 43 min a month, 99.99% leaves 4.
- The policy is agreed beforehand: budget left, ship; budget gone, freeze what is risky. Chained dependencies multiply.

## ideia.md

```md
# The budget for what can fail
- **SLI** (Service Level Indicator): the measurement. E.g.: fraction of requests without 5xx and under 300 ms.
- **SLO** (Service Level Objective): the target over a window. E.g.: 99.9% in 30 days.
- **SLA** (Service Level Agreement): the contract, with a penalty. It sits below the SLO, so the team reacts before the penalty.
- **Error budget** = (1 - SLO) × window. 99.9% leaves 43.2 min a month.
- Policy agreed beforehand: budget left, ship at the normal pace. Budget gone, freeze what is risky.
```

```notes
2 = "Measure as close to the user as you can: at the load balancer or the gateway, not in the pod."
3 = "The SLO is chosen with the business, not by the team alone."
```

```panel
kind = "table"
title = "The nines"
caption = "Each extra nine costs far more engineering."
header = ["SLO", "Minutes down per month"]
rows = [
  ["99%", "432"],
  ["99.5%", "216"],
  ["99.9%", "43.2"],
  ["99.95%", "21.6"],
  ["99.99%", "4.3"],
]
```

## Budget.java

```java
import java.util.Locale;

public class Budget {
    static void p(String f, Object... a) {
        System.out.printf(f + "%n", a);
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        int minMonth = 30 * 24 * 60; // 43,200
        for (double slo : new double[] {99, 99.9, 99.99})
            p("SLO %.2f%%: %.1f min/month",
                slo, (100 - slo) / 100 * minMonth);

        long req = 2000L * minMonth; // 2,000 req/min
        p("budget at 99.9%%: %,.0f errors", req * 0.001);

        double chain = Math.pow(0.999, 3);
        p("3 dependencies: %.2f%%", chain * 100);
    }
}
```

```output
SLO 99.00%: 432.0 min/month
SLO 99.90%: 43.2 min/month
SLO 99.99%: 4.3 min/month
budget at 99.9%: 86,400 errors
3 dependencies: 99.70%
```

```notes
18 = "Without a fallback, checkout can't promise more than the product of its dependencies: 0.999³."
```

## armadilha.java

{{quiz:c1-trap-1}}

# An alert worth waking someone for

- Burn is the error rate divided by the budget: 14.4 spends 2% of the month in one hour.
- I wake someone only if burn passes 14.4 over the last hour AND the last 5 minutes. Slow burn becomes a ticket.
- A page is for a symptom the user feels, and it has a runbook. CPU, disk and queue are causes: they go on the dashboard.

## ideia.md

```md
# Burn: how fast the budget goes
- **Burn rate** = error rate / (1 - SLO). Burn 1 spends the month exactly. **14.4 spends 2% of the month in 1 hour.**
- **Page** (an alert that wakes someone) only if burn passes 14.4 over the last hour **and** the last 5 min. The long window avoids false alarms, the short one makes the alert stop when the problem ends.
- Slow burn (1× over 3 days) becomes a ticket.
- A page is for a **symptom** the user feels, and always has a runbook. CPU (Central Processing Unit), disk and queue are causes: dashboard or ticket.
- An alert nobody acts on for weeks is deleted.
```

```notes
2 = "In Prometheus it is rate() over each window. Sloth and Pyrra generate the rules from the SLO."
```

```panel
kind = "table"
title = "The rules from Google's alerting book"
caption = "Remember only the 1st. The middle one covers the gap between the two."
header = ["Burn", "Windows", "Action"]
rows = [
  ["14.4×", "1 h and 5 min", "page"],
  ["6×", "6 h and 30 min", "page"],
  ["1×", "3 d and 6 h", "ticket"],
]
```

## Burn.java

```java
import java.util.Locale;

public class Burn {
    static final double BUDGET = 1 - 0.999; // 0.1%
    static final String F = "1h %4.1fx, 5min %4.1fx: %s%n";

    static double burn(double error) {
        return error / BUDGET;
    }

    static String decide(double h1, double m5) {
        boolean now = burn(h1) >= 14.4
                   && burn(m5) >= 14.4;
        return now ? "wakes the on-call"
                   : "wakes nobody";
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        System.out.printf("budget: %.1f min/month%n",
            BUDGET * 30 * 24 * 60);
        // error in the last 1 h and the last 5 min
        double[][] cases = {
            {0.020, 0.030},   // outage happening
            {0.020, 0.0005},  // outage already over
            {0.004, 0.004},   // slow: becomes a ticket
        };
        for (double[] c : cases)
            System.out.printf(F,
                burn(c[0]), burn(c[1]),
                decide(c[0], c[1]));
        // share of the month's budget spent in 1 h
        System.out.printf("1 h at 14.4x spends %.0f%%%n",
            14.4 / (30 * 24) * 100);
    }
}
```

```output
budget: 43.2 min/month
1h 20.0x, 5min 30.0x: wakes the on-call
1h 20.0x, 5min  0.5x: wakes nobody
1h  4.0x, 5min  4.0x: wakes nobody
1 h at 14.4x spends 2%
```

```notes
13 = "Both windows must agree."
25 = "The hour still carries the spike, the 5 min are already back: nobody is woken for nothing."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-degradacao.log

{{quiz:c2-incident-1}}

# In an incident, mitigate first; then, no blame

- I declare early, with a severity and a channel. The commander coordinates and doesn't code.
- I mitigate before understanding: roll back, turn off the flag, shift traffic. The root cause comes with the impact contained.
- Blameless postmortem: impact in numbers, a timeline and a few system-changing actions, each with an owner and deadline.

## incidente-sem-processo.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Mitigate first, understand later
- **Declare early**, with a SEV (severity) and a channel. A false alarm costs little.
- Three roles: the **commander** coordinates and doesn't touch the code, the **operator** executes, the **communicator** updates at a fixed interval.
- **Mitigate before understanding**: roll back, turn off the flag, shift the traffic. The root cause comes once the impact is contained.
- The timeline is recorded in the channel as it happens.
- **Blameless postmortem**: impact, timeline, contributing factors (more than one) and actions with owner and deadline.
```

```notes
6 = "Ask what in the system let the error through. \"More attention\" depends on memory and fails again."
```

```panel
kind = "flow"
title = "The playbook"
steps = [
  "page",
  "confirm impact",
  "declare SEV and channel",
  "did something change?",
  "communicate",
  "cause, calmly",
  "postmortem",
]
```

```panel
kind = "table"
title = "The same bug"
header = ["", "No process", "With process"]
rows = [
  ["time to detect", "23 min", "2 min"],
  ["time to mitigate", "71 min", "6 min"],
  ["affected", "100%", "5%"],
]
```

## rascunho-postmortem.txt

{{quiz:c3-incident-2}}

# Going deeper: what the interviewer digs into

- If rolling back doesn't fix it, I look for what changed outside my code and keep mitigating without the cause.
- I communicate at the agreed interval, even with no news.
- 99.99% is a cost calculation: 4 min a month demands failover, automatic rollback and isolated dependencies.

## incidente-rollback.log

{{quiz:c4-incident-1}}

## produto.md

```md
# When they ask for more nines
- 99.99% is 4.3 min a month: automatic failover, automatic rollback and isolated dependencies.
- Promising more than the chain of dependencies allows needs async, cache or **degraded mode**: accept the payment and run the anti-fraud check later, in low-risk cases.
- A budget that blows up every month: the SLO or the architecture is wrong, not the team.
- A service always far above its SLO: customers start depending on what nobody promised.
```

```panel
kind = "list"
title = "To prove degraded mode works"
items = [
  "5% canary driven by burn (Argo Rollouts, Flagger).",
  "Toxiproxy with Testcontainers, to inject latency in an integration test.",
]
```
