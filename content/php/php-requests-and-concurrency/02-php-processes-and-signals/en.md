+++
title = "Processes and signals"
npc = "Master Bruna Holloway"
hello = [
  "A process I start is a promise: I will come back to hear how it ended.",
  "And when someone asks me to stop, I finish the plate first.",
]
after = "Start, wait, listen. You can be trusted with workers now."

[techniques.php-meaningful-exit-code]
name = "Exit codes that mean something"
desc = "A script ends with 0 only on success, and the caller checks the code."

[techniques.php-wait-every-child]
name = "Wait for every child"
desc = "The parent waits for each process it forked and reads how it ended."

[techniques.php-graceful-sigterm]
name = "Stop gracefully on SIGTERM"
desc = "The signal sets a flag, and the worker finishes its job before leaving."
+++

# Running a program

- `proc_open` starts a program and gives you its pipes.
- The exit code says whether it worked.

## ideia.md

```md
# A child with pipes
- `proc_open` takes the command and says which pipes to create: 0 stdin, 1 stdout, 2 stderr.
- A command given as an array runs without a shell.
- Read the pipes, close them, then `proc_close` returns the exit code.
- 0 means success. Any other number is a failure the caller must notice.
- `exit(3)` sets the code of your own script.
- See the PHP manual, "proc_open".
```

## run_child.php

```php
<?php

declare(strict_types=1);

$code = 'echo "2 files read\n"; fwrite(STDERR, "1 unreadable\n"); exit(3);';
$pipeSpec = [1 => ["pipe", "w"], 2 => ["pipe", "w"]];
$process = proc_open([PHP_BINARY, "-r", $code], $pipeSpec, $pipes);
if ($process === false) {
    exit(1);
}

echo "out: ", stream_get_contents($pipes[1]);
echo "err: ", stream_get_contents($pipes[2]);
fclose($pipes[1]);
fclose($pipes[2]);
echo "exit: ", proc_close($process), "\n";
```

```output
out: 2 files read
err: 1 unreadable
exit: 3
```

```notes
5 = "The child writes to both streams and ends with 3."
16 = "The code arrives only when the child is collected."
```

## incident-nightly.log

{{quiz:c1-incident-1}}

# Forking and waiting

- `pcntl_fork` copies the running process.
- The parent waits for its children and prints in an order it chooses.

## ideia.md

```md
# Two copies
- `pcntl_fork` returns the child's PID in the parent, 0 in the child, -1 on failure.
- The child gets a copy of the parent's memory and open handles.
- A child ends with `exit`, or it goes on running the parent's code.
- `pcntl_waitpid` waits for one child; `pcntl_wexitstatus` reads its code.
- With the `WNOHANG` option it does not wait: it returns 0 while the child is still running.
- A finished child stays listed as a zombie until its parent collects it.
- See the PHP manual, "Process Control" and "pcntl_fork".
```

## workers.php

```php
<?php

declare(strict_types=1);

$children = [];
foreach (["north", "south", "center"] as $region) {
    $pid = pcntl_fork();
    if ($pid === -1) {
        exit(1);
    }
    if ($pid === 0) {
        exit(strlen($region));
    }
    $children[$region] = $pid;
}

foreach ($children as $region => $pid) {
    $status = 0;
    pcntl_waitpid($pid, $status);
    echo "$region: ", pcntl_wexitstatus($status), "\n";
}
```

```output
north: 5
south: 5
center: 6
```

```notes
12 = "Only the child takes this branch; its code is the length of the name."
19 = "Waiting in a fixed order makes the output predictable."
```

## dispatch.php

{{quiz:c2-trap-1}}

## incident-fork.log

{{quiz:c2-incident-1}}

# Stopping cleanly

- `SIGTERM` asks a process to stop.
- A handler sets a flag that the loop checks between jobs.

## ideia.md

```md
# Signals
- A signal is a short notice from the system. `SIGTERM` asks to stop; `SIGKILL` cannot be caught.
- `pcntl_signal` registers a handler; `pcntl_async_signals(true)` lets it run at once.
- Without async signals, the handlers run only when the script calls `pcntl_signal_dispatch()`.
- The handler sets a flag. The loop reads it before taking the next job.
- `sleep($seconds)` asks the system to pause the script.
- A deploy sends `SIGTERM`, waits for a grace period and then sends `SIGKILL`.
- `posix_kill(posix_getpid(), SIGTERM)` lets a script signal itself.
- See the PHP manual, "pcntl_signal".
- Compare the core master "Processes and signals" (shell) and `tokio::signal` in Lambdaria's `crates/server/src/main.rs`.
```

## graceful.php

```php
<?php

declare(strict_types=1);

final class Worker
{
    public bool $stopping = false;
}

$worker = new Worker();
pcntl_async_signals(true);
pcntl_signal(SIGTERM, function () use ($worker): void {
    echo "SIGTERM received\n";
    $worker->stopping = true;
});

foreach (["email", "invoice", "report"] as $job) {
    if ($worker->stopping) {
        break;
    }
    echo "start $job\n";
    if ($job === "invoice") {
        posix_kill(posix_getpid(), SIGTERM);
    }
    echo "done $job\n";
}
echo "bye\n";
```

```output
start email
done email
start invoice
SIGTERM received
done invoice
bye
```

```notes
14 = "The handler only takes note."
18 = "The check sits between two jobs, never in the middle of one."
```

## incident-deploy.log

{{quiz:c3-incident-1}}

# Why workers are processes

- Each FPM worker has its own memory.
- A crash costs one request, and the price is memory per worker.

## ideia.md

```md
# Isolation
- Each FPM worker is a process: one cannot write into another's variables.
- A fatal crash takes one worker and its request; FPM starts a new one.
- No lock is needed around ordinary variables.
- The cost is memory: the workers together must fit in the machine.
- `pm.max_requests` replaces a worker after some requests, which contains slow leaks.
```

## isolation.php

```php
<?php

declare(strict_types=1);

$seats = 10;
$pid = pcntl_fork();
if ($pid === -1) {
    exit(1);
}
if ($pid === 0) {
    $seats -= 4;
    echo "child sees $seats\n";
    exit(0);
}

$status = 0;
pcntl_waitpid($pid, $status);
echo "parent sees $seats\n";
```

```output
child sees 6
parent sees 10
```

```notes
11 = "The child changes its own copy."
18 = "The parent's value is untouched."
```

## incident-memory.log

{{quiz:c4-incident-1}}

# Extra: how a child ended

- A process can exit or be killed by a signal.
- `pcntl` belongs to command line programs.

## ideia.md

```md
# Beyond the exit code
- `pcntl_wifexited` says the child exited; `pcntl_wifsignaled` says a signal ended it.
- `pcntl_wtermsig` names that signal by number.
- Use `pcntl` in command line programs: queue workers and daemons, not web requests.
- A supervisor, such as systemd, starts a worker again when it dies.
- Extensions such as `parallel` add threads, for special cases.
```

## how_it_ended.php

```php
<?php

declare(strict_types=1);

$pid = pcntl_fork();
if ($pid === -1) {
    exit(1);
}
if ($pid === 0) {
    posix_kill(posix_getpid(), SIGKILL);
    exit(0);
}

$status = 0;
pcntl_waitpid($pid, $status);
if (pcntl_wifsignaled($status)) {
    echo "killed by signal ", pcntl_wtermsig($status), "\n";
} else {
    echo "exited with ", pcntl_wexitstatus($status), "\n";
}
```

```output
killed by signal 9
```

```notes
10 = "The child never reaches its own `exit`."
17 = "Signal 9 is `SIGKILL`."
```
