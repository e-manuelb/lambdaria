+++
title = "Team topologies: who owns what"
npc = "Rosa Iturbe"
hello = [
  "Show me who talks to whom and I will sketch your system.",
  "Draw the teams as carefully as you draw the services.",
]
after = "Change the boxes on the org chart and the code together, then look again."

[techniques.shape-teams-for-the-design]
name = "Shape teams for the design"
desc = "Decide which parts should change independently, then give each one a team that can deliver it alone."

[techniques.size-the-load]
name = "Size the load"
desc = "Count what a team has to hold in its head, and move some of it elsewhere when it does not fit."

[techniques.choose-the-interaction]
name = "Choose the interaction"
desc = "Pick how two teams work together and for how long, instead of letting it happen."

[techniques.run-the-platform-as-product]
name = "Run the platform as a product"
desc = "Treat the teams that use it as customers and earn their adoption."
+++

# The system copies the teams

- **Conway's law**, met in Monolith, SOA and microservices: a system tends to mirror how its people communicate.
- Teams split by layer tend to produce software split by layer, so one feature crosses several queues.
- The **inverse Conway maneuver** shapes the teams to get the design you want.

## idea.md

```md
# Teams first, boxes second
- Look at who has to talk to whom, and you can often guess where the software is cut.
- A **component team** owns a layer: screens, API, database. A gift card feature needs all three, and waits in three queues.
- A **stream team** owns one flow of work from request to production, screens, code and data.
- The **inverse Conway maneuver**: first decide which parts should change on their own, then form teams around them.
- A redrawn chart does not move code. Plan the split of the code with the change of the teams.
```

```notes
3 = "The wait between teams is usually longer than the work itself."
```

```panel
kind = "table"
title = "By layer or by flow"
header = ["Teams", "A new feature", "Typical cost"]
rows = [
  ["By layer", "crosses every team", "hand-offs and queues"],
  ["By flow", "stays mostly in one team", "some skills repeated"],
]
```

## incident-records.txt

{{quiz:c1-incident-1}}

# Four kinds of team

- **Stream-aligned**: delivers one flow of value end to end. Most teams should be this.
- **Platform**, **enabling** and **complicated-subsystem** teams exist to take load off the stream teams.
- **Cognitive load** is the limit: a team owns only what it can hold.

## idea.md

```md
# Four kinds, one purpose
- **Stream-aligned**: owns one flow of work, such as checkout, from idea to operation.
- **Platform**: offers internal services others use on their own, such as logs and alerts.
- **Enabling**: specialists who help another team gain a skill, such as tracing, and then leave.
- **Complicated-subsystem**: owns one part that needs deep knowledge, such as a tax calculation engine.
- The last three should lighten stream teams, not become a queue they wait in.
- **Cognitive load**: the domain, the tools and the operations a team must keep in mind. Past what fits, every change is slow and risky.
```

```notes
4 = "An enabling team that becomes permanent help has stopped enabling."
```

```panel
kind = "table"
title = "Which team is this?"
caption = "Ask what the team leaves behind."
header = ["Kind", "Leaves behind"]
rows = [
  ["Stream-aligned", "working features in use"],
  ["Platform", "services others use alone"],
  ["Enabling", "teams that now know how"],
  ["Complicated-subsystem", "one hard part that works"],
]
```

## trap-charter.txt

{{quiz:c2-trap-1}}

# How teams work together

- Three **interaction modes**: collaboration, X-as-a-service and facilitating.
- Each has a cost. Choose one on purpose and say when it ends.
- The mode is a choice to revisit, not a permanent contract.

## idea.md

```md
# Three ways to meet
- **Collaboration**: two teams work closely on one problem. Good for discovering what is not yet known, and expensive.
- **X-as-a-service**: one team uses what the other offers through a clear interface, with little talk.
- **Facilitating**: one team helps the other learn or remove an obstacle, and leaves the skill with them.
- Give a collaboration an end: what you expect to learn, and by when.
```

```notes
5 = "If nobody can say when it ends, the two teams have quietly become one."
```

```panel
kind = "table"
title = "Cost and gain"
header = ["Mode", "Gain", "Cost"]
rows = [
  ["Collaboration", "fast discovery", "much shared time"],
  ["X-as-a-service", "teams move apart", "needs a solid interface"],
  ["Facilitating", "a skill stays", "helpers are few"],
]
```

## incident-handover.txt

{{quiz:c3-incident-1}}

# Platform as a product, and signs to change

- A platform's users are developers. Listen to them as you would to customers.
- Adoption and time saved tell more than the number of features shipped.
- Team shapes are not permanent: watch for signs that a boundary is wrong.

## idea.md

```md
# Keep watching the shape
- A **platform as a product** has users, a roadmap built from their problems and documentation they can follow.
- Start small: offer what most teams already struggle to build themselves.
- Offer a **paved road**: the easy, supported way. Leave room for a team with a real reason to leave it.
- Measure how many teams use it and how long a new service takes to reach production.
- Team shapes age: look again when work keeps waiting on others or on-call is spread too thin.
```

```notes
5 = "Time to production counts the waiting, not only the typing."
```

```panel
kind = "list"
title = "Signs a boundary is wrong"
items = [
  "Tickets pile up at one team.",
  "One team is paged for code it never wrote.",
  "Nobody can say who owns a failing part.",
]
```

## incident-portal.txt

{{quiz:c4-incident-1}}
