+++
title = "HTTP with cpp-httplib"
npc = "Master Dalva Balcão"
hello = [
  "Every request is someone leaning on my counter.",
  "I hear them all, but nobody gets to drop a whole cartload on it.",
]
after = "The counter has a size, a clock and an answer for every kind of request."

[techniques.cpp-limit-the-request-body]
name = "Limit the request body"
desc = "Call `set_payload_max_length` with what the service really needs, so the server refuses the rest."

[techniques.cpp-set-server-timeouts]
name = "Timeouts on the HTTP server"
desc = "Set the read, write and keep-alive timeouts, so a slow client gives its thread back."

[techniques.cpp-check-the-response-status]
name = "Check the status, not only the reply"
desc = "A client result that holds a response may still hold an error: read `status` before trusting it."

+++

# Routes and replies

- One handler per method and path.
- The server runs on its thread.
- A reply has a status.

## idea.md

```md
# Routes and replies
- cpp-httplib is a single header: `httplib::Server` and `httplib::Client`. This island uses version 0.72.
- `server.Get`, `server.Post` and `server.Delete` register a handler for a method and a path. It fills `status` and the body.
- `bind_to_any_port` picks a free port and returns it; `listen_after_bind` blocks until `stop`.
- The client returns a result: false when no response arrived, otherwise `->status` and `->body`.
- 2xx means success, 4xx a mistake of the client, 5xx of the server.
- See it in Lambdaria: compare the Axum routes in `crates/server/src/content/routes.rs`.
- See the cpp-httplib README, the sections on server and client, and MDN, "HTTP response status codes".
```

## two_routes.cpp

```cpp
#include "httplib.h"
#include <print>
#include <string>
#include <thread>

int main() {
    httplib::Server server;
    server.Get("/health", [](const httplib::Request&, httplib::Response& response) {
        response.set_content("ok", "text/plain");
    });
    server.Post("/notes", [](const httplib::Request& request, httplib::Response& response) {
        response.status = 201;
        response.set_content("stored " + request.body, "text/plain");
    });
    const int port = server.bind_to_any_port("127.0.0.1");
    std::jthread serving([&server] { server.listen_after_bind(); });
    server.wait_until_ready();

    httplib::Client client("127.0.0.1", port);
    if (auto response = client.Get("/health")) {
        std::println("{} {}", response->status, response->body);
    }
    if (auto response = client.Post("/notes", "milk", "text/plain")) {
        std::println("{} {}", response->status, response->body);
    }
    if (auto response = client.Get("/missing")) {
        std::println("{}", response->status);
    }
    server.stop();
    return 0;
}
```

```output
200 ok
201 stored milk
404
```

```notes
17 = "Returns once the server thread is accepting."
```

# Paths, queries and errors

- `:name` captures a path part.
- Query parameters are optional.
- Bad input gets a 4xx.

## idea.md

```md
# Paths, queries and errors
- In `/orders/:id`, `:id` takes one segment of the path, and `path_params` holds it as text.
- After `?` come query parameters: `has_param` and `get_param_value` read them.
- Everything from the client is text and may be wrong. Parse it, and answer 400 when it does not parse, 404 when the thing does not exist.
- Text becomes a number with `std::from_chars`, which returns an error, or `std::stoi`, which throws.
- Routes are tried in the order you registered them: the first that matches wins.
- An exception that leaves a handler becomes a 500, which blames the server for a client mistake.
```

## order_lookup.cpp

```cpp
#include "httplib.h"
#include <charconv>
#include <print>
#include <string>
#include <thread>

bool parse_number(const std::string& text, int& number) {
    const char* last = text.data() + text.size();
    const auto [stopped, error] = std::from_chars(text.data(), last, number);
    return error == std::errc{} && stopped == last;
}

int main() {
    httplib::Server server;
    server.Get("/orders/:id", [](const httplib::Request& request, httplib::Response& response) {
        int id = 0;
        if (!parse_number(request.path_params.at("id"), id)) {
            response.status = 400;
            response.set_content("id must be a number", "text/plain");
            return;
        }
        if (id != 7) {
            response.status = 404;
            response.set_content("no such order", "text/plain");
            return;
        }
        const std::string unit = request.has_param("unit") ? request.get_param_value("unit") : "kg";
        response.set_content("order 7: 3 " + unit, "text/plain");
    });
    const int port = server.bind_to_any_port("127.0.0.1");
    std::jthread serving([&server] { server.listen_after_bind(); });
    server.wait_until_ready();

    httplib::Client client("127.0.0.1", port);
    for (const std::string path : {"/orders/7", "/orders/7?unit=lb", "/orders/9", "/orders/7x"}) {
        if (auto response = client.Get(path)) {
            std::println("{} {} {}", path, response->status, response->body);
        }
    }
    server.stop();
    return 0;
}
```

```output
/orders/7 200 order 7: 3 kg
/orders/7?unit=lb 200 order 7: 3 lb
/orders/9 404 no such order
/orders/7x 400 id must be a number
```

```notes
17 = "The id is checked before it is used."
```

## incident_profile.log

{{quiz:c2-incident-1}}

# Limits and clocks

- A body has a size limit.
- Reads and writes have timeouts.
- Too big is 413.

## idea.md

```md
# Limits and clocks
- A server holds the whole body in memory before your handler runs.
- In this version, the default limit is 100 MB per request. Set your own with `set_payload_max_length`; a larger body gets 413.
- `set_read_timeout` and `set_write_timeout` limit each read and write on a connection; `set_keep_alive_timeout` limits the wait for a request to start on a connection, the first one included.
- The client has its own timeouts, and needs them too.
- A result that is true only says that a response came.
```

## upload_limits.cpp

```cpp
#include "httplib.h"
#include <chrono>
#include <print>
#include <string>
#include <thread>

int main() {
    using namespace std::chrono_literals;
    httplib::Server server;
    server.set_payload_max_length(16);
    server.set_read_timeout(3s);
    server.set_write_timeout(3s);
    int handled = 0;
    server.Post("/upload",
                [&handled](const httplib::Request& request, httplib::Response& response) {
                    ++handled;
                    response.set_content(std::to_string(request.body.size()), "text/plain");
                });
    const int port = server.bind_to_any_port("127.0.0.1");
    std::jthread serving([&server] { server.listen_after_bind(); });
    server.wait_until_ready();

    httplib::Client client("127.0.0.1", port);
    client.set_read_timeout(3s);
    for (const int size : {8, 4000}) {
        const std::string body(size, 'a');
        if (auto response = client.Post("/upload", body, "text/plain")) {
            std::println("{} bytes: {}", size, response->status);
        } else {
            std::println("{} bytes: {}", size, httplib::to_string(response.error()));
        }
    }
    server.stop();
    serving.join();
    std::println("handled: {}", handled);
    return 0;
}
```

```output
8 bytes: 200
4000 bytes: 413
handled: 1
```

```notes
30 = "No response at all: `error()` says what happened."
```

## trap_receipts.cpp

{{quiz:c3-trap-1}}

## incident_memory.log

{{quiz:c3-incident-1}}

# Middleware

- Runs before every route.
- It can stop a request.
- One place for ids and logs.

## idea.md

```md
# Middleware
- `set_pre_routing_handler` runs before the server looks for a route: a single place for logs, request ids and checks of identity.
- It returns `HandlerResponse::Unhandled` to let routing go on, or `Handled` to say the request is already answered.
- A request id in a header and in the log lets you find one request among thousands.
- Log to `stderr`, and never log tokens or passwords.
```

## request_ids.cpp

```cpp
#include "httplib.h"
#include <atomic>
#include <print>
#include <string>
#include <thread>

int main() {
    httplib::Server server;
    std::atomic<int> next_id = 0;
    server.set_pre_routing_handler(
        [&next_id](const httplib::Request& request, httplib::Response& response) {
            const std::string id = "req-" + std::to_string(++next_id);
            response.set_header("X-Request-Id", id);
            std::println(stderr, "{} {} {}", id, request.method, request.path);
            if (request.path.starts_with("/admin") && !request.has_header("Authorization")) {
                response.status = 401;
                return httplib::Server::HandlerResponse::Handled;
            }
            return httplib::Server::HandlerResponse::Unhandled;
        });
    server.Get("/admin/report", [](const httplib::Request&, httplib::Response& response) {
        response.set_content("secret figures", "text/plain");
    });
    const int port = server.bind_to_any_port("127.0.0.1");
    std::jthread serving([&server] { server.listen_after_bind(); });
    server.wait_until_ready();

    httplib::Client client("127.0.0.1", port);
    const httplib::Headers staff = {{"Authorization", "Bearer demo"}};
    for (const bool with_token : {false, true}) {
        auto response = client.Get("/admin/report", with_token ? staff : httplib::Headers{});
        if (response) {
            std::println("{} {} [{}]", response->get_header_value("X-Request-Id"), response->status,
                         response->body);
        }
    }
    server.stop();
    return 0;
}
```

```output
req-1 401 []
req-2 200 [secret figures]
```

```notes
17 = "The route is never reached."
```

# The thread pool

- Each connection takes a thread.
- The pool has a maximum.
- Waiting clients hold it.

## idea.md

```md
# The thread pool
- The server hands each connection to a pool of threads, and keeps it there while it waits on that client.
- `new_task_queue` sets the pool: `ThreadPool(n, max)` starts with `n` threads and grows up to `max`.
- When all threads are busy, new connections wait in a queue.
- Handlers run at the same time, so shared data needs a mutex or an atomic.
- For many connections that mostly wait, a framework built on an event loop fits better than one thread per connection.
```

## small_pool.cpp

```cpp
#include "httplib.h"
#include <chrono>
#include <print>
#include <thread>
#include <vector>

int main() {
    using namespace std::chrono_literals;
    httplib::Server server;
    server.new_task_queue = [] { return new httplib::ThreadPool(2, 2); };
    server.Get("/slow", [](const httplib::Request&, httplib::Response& response) {
        std::this_thread::sleep_for(50ms);
        response.set_content("done", "text/plain");
    });
    const int port = server.bind_to_any_port("127.0.0.1");
    std::jthread serving([&server] { server.listen_after_bind(); });
    server.wait_until_ready();

    std::vector<int> statuses(6);
    {
        std::vector<std::jthread> callers;
        for (int i = 0; i < 6; ++i) {
            callers.emplace_back([port, &status = statuses[i]] {
                httplib::Client client("127.0.0.1", port);
                client.set_keep_alive(false);
                if (auto response = client.Get("/slow")) {
                    status = response->status;
                }
            });
        }
    }
    for (const int status : statuses) {
        std::print("{} ", status);
    }
    std::println("");
    server.stop();
    return 0;
}
```

```output
200 200 200 200 200 200 
```

```notes
10 = "Exactly two threads, to show the queue."
```

## incident_pool.log

{{quiz:c5-incident-1}}
