+++
title = "Round-trip time"
npc = "Pilot Ada Ping"
hello = [
  "Every message you send has to come back before you know it arrived.",
  "Let's time that trip.",
]
after = "Now you can tell a slow network from a slow server."

[techniques.measure-rtt]
name = "Measure the round trip"
desc = "Time from sending a request to receiving its reply."

[techniques.set-timeouts]
name = "Set a timeout"
desc = "Give up waiting after a known time, in known units."
+++

# What a round trip is

- The round-trip time (RTT) is send time to reply time.
- It includes both directions, not just one.

## idea.md

```md
# Round-trip time

A request travels to the server, and the reply travels back.
The RTT is the time between sending and receiving the reply.
```

```notes
3 = "Both directions count."
```

```panel
kind = "flow"
title = "One round trip"
steps = ["client sends", "server replies", "client receives"]
```

## Rtt.java

```java
public class Rtt {
    public static void main(String[] args) {
        long sentAt = 100;
        long replyAt = 160;
        System.out.println("rtt = " + (replyAt - sentAt) + " ms");
    }
}
```

```output
rtt = 60 ms
```

```notes
5 = "Reply time minus send time."
```

## Wait.java

{{quiz:c1-trap-1}}

# Extra: when the trip is too long

- A timeout turns a slow reply into a clear error.

## incident-slow-login.log

{{quiz:c2-incident-1}}
