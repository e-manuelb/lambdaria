+++
title = "PHP-FPM, workers and queues"
npc = "Master Quitéria Manivela"
hello = [
  "A pool has a fixed number of hands, and each hand takes up room in the workshop.",
  "Slow work does not wait at the counter: it goes to the back, with a note.",
]
after = "Now you know how many hands fit, when to send them home and what to leave for later."

[techniques.php-size-pool-from-measured-memory]
name = "Size the pool from measured memory"
desc = "Set pm.max_children from the memory set aside for PHP and what a busy child really takes."

[techniques.php-exit-after-some-jobs]
name = "Leave after some jobs"
desc = "A long worker ends by itself after a number of jobs or a memory mark, and the supervisor starts a clean one."

[techniques.php-queue-slow-work]
name = "Put slow work on a queue"
desc = "The request only records the job; another process does it, and doing it twice does no harm."
+++

# The FPM pool

- A pool is a group of PHP processes waiting for requests.
- Its size has a price in memory.

## idea.md

```md
# Hands in the workshop
- `pm = static` keeps exactly `pm.max_children` processes alive.
- `pm = dynamic` keeps spare idle ones, between `pm.min_spare_servers` and `pm.max_spare_servers`, and never passes `pm.max_children`.
- `pm = ondemand` creates a process when a request arrives and ends it after `pm.process_idle_timeout` without work.
- `pm.max_requests` replaces a child after that many requests; `0` never does.
- Size from the memory that is free for PHP and from what a busy child takes, measured on the server.
- `memory_limit` is the ceiling of one script, not the size of the process.
- See the PHP manual, "FastCGI Process Manager (FPM)" and its "Configuration".
```

## pool.conf

```ini
[www]
pm = dynamic
pm.max_children = 24
pm.start_servers = 6
pm.min_spare_servers = 4
pm.max_spare_servers = 10
pm.max_requests = 1000
```

```notes
2 = "The mode: spare processes are kept ready."
3 = "The ceiling of the pool."
7 = "Each child is replaced after a thousand requests."
```

## size.php

```php
<?php

declare(strict_types=1);

$memoryForFpmMb = 2400;
$busyChildMb = [46, 52, 71, 58]; // measured with `ps` under load

$largest = max($busyChildMb);
echo intdiv($memoryForFpmMb, $largest), "\n";
```

```output
33
```

```notes
6 = "Real numbers from the server, not from `php.ini`."
9 = "Rounding down: half a child does not fit."
```

# Watching the pool

- A slow request can be written down, and a stuck one can be cut.
- The proxy in front of FPM reports each case with its own code.

## idea.md

```md
# The dials
- `request_slowlog_timeout` writes the PHP call stack of a request that takes too long to the file named in `slowlog`; the request goes on.
- `request_terminate_timeout` ends the child that runs one request for longer than that.
- `pm.status_path` serves a status page: active and idle processes, `listen queue`, `max children reached`, `slow requests`.
- With nginx in front, `502` means no valid answer came from FPM: connection refused, or closed in the middle.
- `504` means the proxy gave up waiting for the answer.
```

## watch.conf

```ini
request_slowlog_timeout = 3s
slowlog = /var/log/php-fpm/slow.log
request_terminate_timeout = 30s
pm.status_path = /fpm-status
```

```notes
1 = "Only writes down; nothing is stopped."
3 = "Ends the child, and the request with it."
```

```panel
kind = "table"
title = "What the visitor gets"
header = ["What happened", "Code from nginx"]
rows = [
  ["FPM closed the connection without a reply", "502"],
  ["the reply took longer than the proxy waits", "504"],
]
```

## incident-spike.log

{{quiz:c2-incident-1}}

# Long-running workers

- A queue worker stays alive and takes one job after another.
- It should leave on purpose, and often.

## idea.md

```md
# The night shift
- A queue worker is a command line script with a loop: take a job, do it, repeat.
- It loads the code and builds its objects once, then keeps them.
- Ending after a number of jobs, or past a memory mark, gives back whatever piled up.
- A supervisor, such as systemd or Supervisor, starts it again.
- A `SIGTERM` is read between jobs, as in the processes master.
- The queue here lives in the memory of the script; a real one is a database or a broker, outside the process.
```

## consumer.php

```php
<?php

declare(strict_types=1);

const MAX_JOBS = 3;

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE jobs (id INTEGER PRIMARY KEY, name TEXT, done INTEGER DEFAULT 0)');
$db->exec("INSERT INTO jobs (name) VALUES ('receipt'), ('invoice'), ('report'), ('export'), ('reminder')");

$next = $db->prepare('SELECT id, name FROM jobs WHERE done = 0 ORDER BY id LIMIT 1');
$finish = $db->prepare('UPDATE jobs SET done = 1 WHERE id = ?');

$handled = 0;
while ($handled < MAX_JOBS) {
    $next->execute();
    $job = $next->fetch(PDO::FETCH_ASSOC);
    $next->closeCursor();
    if ($job === false) {
        break;
    }
    echo "working on {$job['name']}\n";
    $finish->execute([$job['id']]);
    $handled++;
}

$left = $db->prepare('SELECT COUNT(*) FROM jobs WHERE done = 0');
$left->execute();
echo "leaving after $handled jobs, {$left->fetchColumn()} left\n";
```

```output
working on receipt
working on invoice
working on report
leaving after 3 jobs, 2 left
```

```notes
15 = "The limit is part of the loop condition."
29 = "The process ends here; the next one starts clean."
```

## Connections.php

{{quiz:c3-trap-1}}

## incident-release.log

{{quiz:c3-incident-1}}

# Work for later

- A request only writes down what has to be done.
- A queue may deliver the same job more than once.

## idea.md

```md
# The note in the tray
- Email, reports and calls to other services can leave the request: it pushes a job and answers.
- Queues usually deliver at least once: if a worker dies before acknowledging, the job is delivered again.
- So a job must be safe to run twice (idempotent).
- A unique key in the database can turn the second run into nothing.
- Compare: the core masters on message brokers, on guaranteed delivery and on systemd and logs.
```

## charge_once.php

```php
<?php

declare(strict_types=1);

$db = new PDO('sqlite::memory:');
$db->exec('CREATE TABLE charges (order_id INTEGER PRIMARY KEY, cents INTEGER)');
$insert = $db->prepare('INSERT OR IGNORE INTO charges (order_id, cents) VALUES (?, ?)');

foreach ([[7, 2500], [8, 900], [7, 2500]] as [$order, $cents]) {
    $insert->execute([$order, $cents]);
    echo "order $order: ", $insert->rowCount() === 1 ? 'charged' : 'already done', "\n";
}
```

```output
order 7: charged
order 8: charged
order 7: already done
```

```notes
6 = "The order number is the primary key."
11 = "A repeated row is not written, and `rowCount` says so."
```

## incident-twice.log

{{quiz:c4-incident-1}}

# Extra: workers that keep the app

- Some servers boot the application once and serve many requests with it.
- What was thrown away after each request now stays.

## idea.md

```md
# Beyond FPM
- Laravel queues run jobs in `php artisan queue:work`; Horizon shows and manages those workers on Redis.
- Laravel Octane, and the worker mode of FrankenPHP, keep the booted application between requests.
- Booting once saves time on every request.
- Static properties and objects built at boot now live across requests, as in a queue worker.
- See the Laravel docs, "Queues" and "Laravel Octane".
```

## worker_mode.php

```php
<?php

declare(strict_types=1);

final class Visits
{
    public static int $count = 0;
}

// One boot, then one turn of the loop per request.
foreach (['/home', '/cart', '/pay'] as $path) {
    Visits::$count++;
    echo $path, ': visit ', Visits::$count, "\n";
}
```

```output
/home: visit 1
/cart: visit 2
/pay: visit 3
```

```notes
12 = "Nothing resets the count between requests."
```
