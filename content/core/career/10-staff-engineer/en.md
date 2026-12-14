+++
title = "Staff engineer: scope, vision and influence"
npc = "Ingrid Halvorsen"
hello = [
  "Tenth floor. Here nobody hands you a ticket. You find the problem first.",
  "A good staff engineer is measured by what the others can do without them.",
]
after = "Map first, write the route down, and let the reasoning travel without you."

[techniques.map-the-terrain]
name = "Map the terrain first"
desc = "In the first weeks, write down who decides, what was tried and what is in flight, and check it with a sponsor before proposing anything."

[techniques.diagnosis-policy-actions]
name = "Diagnosis, policy, actions"
desc = "A strategy names what is wrong now, picks an approach that refuses something, and lists steps that reinforce each other."

[techniques.name-the-blocker]
name = "Name the blocker"
desc = "On a stalled project, find the single blocker and its owner, then fix that cause instead of pushing harder."

[techniques.teach-in-the-open]
name = "Teach in the open"
desc = "Write an answer once in a shared place and link it, so the reasoning scales past the people you can talk to."
+++

# The role: scope, shape, focus

- Staff-level work has three marks. Scope: the problem crosses team lines. Shape: nobody hands you a ticket, you frame the problem. Focus: you choose what gets attention and what does not.
- Four common archetypes: tech lead, architect, solver and right hand. The same title can mean different jobs.
- Before accepting a role, ask which archetype it is and what a normal week looks like.
- Depth stays: enough code, review or prototyping that your judgment is current.

## idea.md

```md
# Scope, shape, focus
A senior engineer builds a house well. A staff engineer helps decide which houses the village builds.
- **Scope**: the problem crosses team lines, and the result is measured in the organization.
- **Shape**: the work arrives as a vague problem, not a ticket. You frame it first.
- **Focus**: there are more problems than hours, so choosing one means leaving another alone on purpose.
- Four **archetypes**:
  - **Tech lead**: guides the approach and delivery of one team.
  - **Architect**: owns direction and quality of a domain across teams.
  - **Solver**: dives into one hard problem, then moves on.
  - **Right hand**: extends a senior leader's reach into the details.
- Two companies can use one title for two archetypes. Ask for a normal week.
```

```notes
4 = "Shape is the least visible mark: nobody sees the problem you framed, only the work that followed."
```

```panel
kind = "table"
title = "The four archetypes"
caption = "Each one also has a typical way to go wrong."
header = ["Archetype", "Asks", "Risk"]
rows = [
  ["Tech lead", "Is the team building the right thing?", "Becomes the team's bottleneck"],
  ["Architect", "Do the parts of this domain fit?", "Draws boxes nobody builds"],
  ["Solver", "What is really wrong here?", "Leaves before the fix sticks"],
  ["Right hand", "What does my leader need to know?", "Acts with no clear mandate"],
]
```

## incident-week.txt

{{quiz:c1-incident-1}}

# Orienting in the organization

- Three questions: where am I (who funds my team, who decides, what number it is judged on), what is the terrain, and where am I going.
- The terrain has two maps: the org chart and the real one, with who gets asked before a decision, what was tried and failed, and what is already in flight.
- Where you are going has two sources: your manager and a sponsor. They see different things.
- In the first weeks the output is a written map, not a proposal.

## idea.md

```md
# Where you are, the terrain, where you go
A traveler reads three things before walking: the dot that says "you are here", the terrain, the destination.
- **Where you are**: who your team reports to, what it is funded for and which number it is judged on.
- **The terrain**: the org chart plus the real map. Who is asked before a decision? What was tried before, and why did it stop? What is in flight?
- **Where you go**: what the company needs from staff engineers this year and what your next level asks. Ask your manager and a **sponsor**, someone with authority outside your line.
- Write the map and let the sponsor correct it before you propose anything.
- A proposal without the map meets its first veto in the meeting.
```

```notes
4 = "Old design docs and postmortems are a cheap way to learn what was tried."
```

```panel
kind = "table"
title = "Questions for the map"
header = ["Question", "Who knows"]
rows = [
  ["Who decides the budget here?", "Your manager's manager"],
  ["What was tried before?", "People who were there, old docs"],
  ["What does the next level look like?", "Your manager, a promoted peer"],
  ["What is already planned?", "Roadmap owners"],
]
```

## incident-proposal.txt

{{quiz:c2-incident-1}}

# Vision and strategy

- The vision is where we want to be in two or three years, in a few sentences anyone can repeat.
- The strategy is the route from today to there, in three parts: diagnosis, guiding policy and coherent actions.
- A vision with no strategy is a poster; a strategy with no vision wanders. A list of goals is not a strategy.
- The test: someone who was not in the room can use it to settle a decision. Later decisions go in ADRs that point back to it.

## idea.md

```md
# Vision and strategy
The vision is the harbor on the map. The strategy is the route, with the rocks marked.
- **Vision**: the future we want in two or three years. A few sentences, repeatable by anyone.
- **Strategy**: the route from today. Three parts:
  1. **Diagnosis**: what is going on now, with evidence.
  2. **Guiding policy**: the approach chosen, including what we will not do.
  3. **Coherent actions**: steps that reinforce each other.
- A vision with no strategy is a poster. A strategy with no vision wanders.
- "Faster, safer, cheaper" is a list of goals: it names no problem and refuses nothing.
- Test: a new engineer who was not in the room can use it to settle a decision.
```

```notes
6 = "Without a refusal there is no policy: every team could keep doing exactly what it did before."
```

```panel
kind = "flow"
title = "An illustrative strategy, in short"
steps = [
  ["Vision", "analysts answer a new question the same day"],
  ["Diagnosis", "every dataset is copied by hand into three tools, and the copies drift"],
  ["Policy", "new datasets land in one governed store; we stop building per-team copies"],
  ["Actions", "move the five most used datasets, then retire the hand copies"],
]
```

## trap-strategy.txt

{{quiz:c3-trap-1}}

# Choosing work and leading it

- Hours are a budget: each project you take is one you refuse. Weigh leverage, sponsor, risk, cost and growth.
- Prefer work that unblocks many people over work only you can finish.
- A big project starts with a one-line goal, written non-goals and a named owner for each piece.
- Milestones show value early, the risk list is reviewed every week, and bad news goes up early with options. The design doc from the leadership master is the base.

## idea.md

```md
# Choose the work, then lead it
Every project you take is one you refuse.
- **Choosing**: ask five things.
  - **Leverage**: does it help many people or only you?
  - **Sponsor**: does someone with authority want it done?
  - **Risk**: can you survive a failure and learn from it?
  - **Cost**: what do you stop doing to make room?
  - **Growth**: does it grow you or others?
- **Leading** a big project:
  - A one-line goal and the **non-goals**, in writing.
  - One **owner** per piece, with a name.
  - **Milestones** that show value early.
  - A short **risk list**, reviewed every week.
  - Bad news goes up early, with options.
```

```notes
7 = "Cost is the question people skip: say out loud what you will stop doing."
```

```panel
kind = "table"
title = "Two candidates (illustrative)"
header = ["Candidate", "Leverage", "Sponsor", "Cost", "Take it?"]
rows = [
  ["Shared test tooling", "Many teams", "Yes", "Low", "Yes"],
  ["Rewrite a favorite module", "One team", "No", "High", "No"],
]
```

## trap-kickoff.txt

{{quiz:c4-trap-1}}

# Diagnosing a stalled project

- A stall has a cause. Find it before fixing it, because pushing harder fixes none of them.
- Five common causes: unclear goal, no decision-maker, blocked dependency, scope growth and technical unknown. Each leaves a signal.
- Fix by cause: rewrite the goal, escalate with two options, negotiate or cut the dependency, cut scope, run a spike.
- Name the single blocker and its owner first.

## idea.md

```md
# Why is it stuck?
A stalled project is a car that will not move. Pushing harder helps nobody: look under the hood.
- Ask three people alone what "done" means. Different answers: **unclear goal**.
- When was the last decision? An old date: **no decision-maker**.
- Is work waiting on another team? **Blocked dependency**.
- Does the plan keep getting new items? **Scope growth**.
- Is a key piece a mystery? **Technical unknown**: run a spike.
- Name the single blocker and its owner, then pick the fix for that cause.
```

```notes
8 = "Naming the owner turns \"we are blocked\" into a request someone can answer."
```

```panel
kind = "table"
title = "Cause, signal, first fix"
header = ["Cause", "Signal", "First fix"]
rows = [
  ["Unclear goal", "Answers differ", "One-line goal, agreed"],
  ["No decision-maker", "Old last decision", "Escalate with two options"],
  ["Blocked dependency", "Tasks wait on another team", "Negotiate or cut it"],
  ["Scope growth", "New items keep arriving", "Smallest useful version"],
  ["Technical unknown", "Estimates range wildly", "A short spike"],
]
```

## incident-status.txt

{{quiz:c5-incident-1}}

# Extra: influence at scale and being a role model

- You cannot attend every meeting, so your reasoning has to travel without you.
- Write decisions down, teach in shared places, talk to affected people before the meeting and give credit in public.
- Grow others, so that good decisions happen without you.
- People copy what you do more than what you say: admit mistakes, say "I do not know", ask for feedback.

## idea.md

```md
# Influence at scale
One conversation helps one person. A document helps everyone who reads it later.
- **Write it down**: a decision explained in a document is read many times. One made in a call is heard once.
- **Teach in the open**: guides, talks and reviews in shared places, not private messages.
- **No surprises**: talk to the affected people, one by one, before the meeting.
- **Give credit** in public.
- **Grow others** so good decisions happen without you.
- **Role model**: people copy what you do. Admit a mistake in public. Say "I do not know". Ask for feedback.
- Test: how well does the team work while you are away?
```

```notes
2 = "Scale here means the number of people your reasoning reaches, not the size of your team."
```

```panel
kind = "table"
title = "Private versus open"
header = ["Private", "In the open"]
rows = [
  ["Answer in a direct message", "Answer in a guide and link it"],
  ["Decide in a call", "Record it in an ADR"],
  ["Fix it yourself", "Show how, then let the owner fix it"],
]
```

## incident-help.txt

{{quiz:c6-incident-1}}

## further-reading.md

```md
# Further reading
- *The Staff Engineer's Path*, Tanya Reilly, chapters 2 to 6 and 8.
```
