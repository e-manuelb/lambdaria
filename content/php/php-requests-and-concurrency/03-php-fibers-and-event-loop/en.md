+++
title = "Fibers and the event loop"
npc = "Master Corvin Lathe"
hello = [
  "I juggle many tasks with two hands, one at a time.",
  "The trick is that each one knows when to let go.",
]
after = "You saw it: nobody takes the turn away. It has to be given."

[techniques.php-never-block-in-fiber]
name = "Never block inside a fiber"
desc = "Waiting is done by suspending, so that the other fibers keep running."
+++

# A function that pauses

- A `Fiber` suspends itself and is resumed later.
- Values travel in both directions.

## ideia.md

```md
# Start, suspend, resume
- A `Fiber` wraps a function that can pause in the middle (PHP 8.1).
- `start()` runs it until it suspends or returns.
- `Fiber::suspend($value)` hands control and a value back to the caller.
- `resume($value)` continues it; that value is what `suspend` returns inside.
- `throw($exception)` continues it by raising the exception where it suspended, so `finally` blocks run.
- `getReturn()` reads the result once `isTerminated()` is true.
- Only one fiber runs at a time: a fiber is not a thread.
- See the PHP manual, "Fibers", and the RFC "Fibers".
```

## handoff.php

```php
<?php

declare(strict_types=1);

$fiber = new Fiber(function (string $name): string {
    echo "fiber: hello $name\n";
    $answer = Fiber::suspend("which table?");
    echo "fiber: table $answer\n";

    return "served";
});

$question = $fiber->start("Lia");
echo "main: $question\n";
$fiber->resume("7");
echo "main: ", $fiber->getReturn(), "\n";
```

```output
fiber: hello Lia
main: which table?
fiber: table 7
main: served
```

```notes
7 = "The function stops here until someone resumes it."
13 = "The value of `suspend` arrives at the caller."
```

## incident-pending.log

{{quiz:c1-incident-1}}

# A scheduler by hand

- A queue of fibers, served in turns, is a tiny scheduler.
- Each task decides where it gives up its turn.

## ideia.md

```md
# Round-robin
- Take the first fiber of the queue, start or resume it.
- If it suspended, put it back at the end; if it ended, drop it.
- Scheduling is cooperative: nothing interrupts a running fiber.
- A task that never suspends keeps the turn until it returns.
```

## scheduler.php

```php
<?php

declare(strict_types=1);

/** @return Fiber<void, void, void, void> */
function task(string $name, int $steps): Fiber
{
    return new Fiber(function () use ($name, $steps): void {
        for ($step = 1; $step <= $steps; $step++) {
            echo "$name $step\n";
            Fiber::suspend();
        }
    });
}

$queue = [task("bread", 3), task("soup", 2)];
while ($queue !== []) {
    $fiber = array_shift($queue);
    $fiber->isStarted() ? $fiber->resume() : $fiber->start();
    if (!$fiber->isTerminated()) {
        $queue[] = $fiber;
    }
}
```

```output
bread 1
soup 1
bread 2
soup 2
bread 3
```

```notes
11 = "Each step ends by giving up the turn."
20 = "Only unfinished fibers go back to the queue."
```

# The event loop

- Revolt calls your callbacks when their turn comes.
- A suspension parks the current fiber until a callback resumes it.

## ideia.md

```md
# Revolt
- An event loop waits for timers and streams, and calls the callback that is due.
- `EventLoop::queue` runs a callback before the loop goes on to anything else.
- `EventLoop::defer` runs it on the next turn of the loop.
- `EventLoop::delay` runs it after some seconds.
- `EventLoop::repeat` runs it at every interval, until `EventLoop::cancel` receives its id.
- `EventLoop::run()` works until nothing is left to do.
- `EventLoop::getSuspension()` lets the current code wait for a callback.
- See the Revolt documentation, "Event Loop".
- Compare `async` and `.await` on Tokio: the Rust master "Async and await" and Lambdaria's `crates/server/src/ws.rs`.
```

## loop.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

EventLoop::delay(0.02, function (): void {
    echo "delayed\n";
});
EventLoop::defer(function (): void {
    echo "deferred\n";
});
EventLoop::queue(function (): void {
    echo "queued\n";
});

echo "registered\n";
EventLoop::run();
```

```output
registered
queued
deferred
delayed
```

```notes
20 = "Nothing runs before this script reaches `run`."
9 = "The order comes from the kind of callback, not from the order of registration."
```

## suspension.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

$suspension = EventLoop::getSuspension();
EventLoop::delay(0.01, function () use ($suspension): void {
    $suspension->resume("ready");
});

echo "waiting\n";
$value = $suspension->suspend();
echo "got $value\n";
```

```output
waiting
got ready
```

```notes
15 = "`suspend` runs the loop until the timer resumes this code."
```

## incident-reminder.log

{{quiz:c3-incident-1}}

# One call stops them all

- The loop and its callbacks share one thread.
- Whatever does not give the turn back delays everyone.

## ideia.md

```md
# Blocking
- Control moves only when the running code returns or suspends.
- A function that waits for a file, the network or the database does neither.
- A long computation does neither either.
- While it lasts, due timers and ready connections wait.
- Async code asks without waiting: non-blocking streams, `EventLoop::onReadable` and a suspension.
```

## blocking.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

EventLoop::defer(function (): void {
    echo "sum: start\n";
    $sum = 0;
    for ($i = 1; $i <= 3_000_000; $i++) {
        $sum += $i;
    }
    echo "sum: $sum\n";
});
EventLoop::delay(0.001, function (): void {
    echo "timer: due after 1 ms\n";
});
EventLoop::run();
```

```output
sum: start
sum: 4500001500000
timer: due after 1 ms
```

```notes
12 = "No point inside this loop gives the turn back."
17 = "The timer can only run after the sum, however long it takes."
```

## server.php

{{quiz:c4-trap-1}}

## incident-chat.log

{{quiz:c4-incident-1}}

# Extra: async libraries

- AMPHP and ReactPHP offer async clients and servers.
- Waiting at the same time is what saves the time.

## ideia.md

```md
# Above the loop
- AMPHP builds on Revolt: clients for HTTP and databases that suspend while they wait.
- ReactPHP has its own event loop and is built on promises.
- A library helps only if the I/O goes through it.
- Proposals for built-in async in PHP are under discussion.
```

## together.php

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Revolt\EventLoop;

foreach (["slow" => 0.2, "fast" => 0.01] as $name => $seconds) {
    EventLoop::queue(function () use ($name, $seconds): void {
        $suspension = EventLoop::getSuspension();
        echo "$name: asked\n";
        EventLoop::delay($seconds, function () use ($suspension): void {
            $suspension->resume();
        });
        $suspension->suspend();
        echo "$name: answered\n";
    });
}
EventLoop::run();
```

```output
slow: asked
fast: asked
fast: answered
slow: answered
```

```notes
16 = "Each callback waits in its own fiber."
12 = "Both requests are out before either answer."
```
