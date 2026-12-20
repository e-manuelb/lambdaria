+++
title = "Packet loss"
npc = "Keeper Rhea Retry"
hello = ["Some packets never arrive.", "We send them again, but politely."]
after = "Now a lost packet is just a short delay."

[techniques.retry-with-backoff]
name = "Retry with backoff"
desc = "Try again, waiting a little longer each time."
+++

# Lost on the way

- A packet can be dropped anywhere between two machines.
- Retrying with a growing wait avoids flooding the network.

## idea.md

```md
A dropped packet looks exactly like a slow one.
Wait, then try again, and wait longer the next time.
```

```panel
kind = "bars"
title = "Waits between tries"
unit = "ms"
items = [
  { label = "1st", value = 100, color = "#3b6fd1" },
  { label = "2nd", value = 200, color = "#3b6fd1" },
  { label = "3rd", value = 400, color = "#d9b45a", text = "last try" },
]
```

## Retry.java

```java
public class Retry {
    public static void main(String[] args) {
        long waitMs = 100;
        for (int attempt = 1; attempt <= 3; attempt++) {
            System.out.println("attempt " + attempt + " waits " + waitMs + " ms");
            waitMs *= 2;
        }
    }
}
```

```output
attempt 1 waits 100 ms
attempt 2 waits 200 ms
attempt 3 waits 400 ms
```

```notes
6 = "Double the wait after every try."
```

## incident-lost-order.log

{{quiz:c1-incident-1}}
