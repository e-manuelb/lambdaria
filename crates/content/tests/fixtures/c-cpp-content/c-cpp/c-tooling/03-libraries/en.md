+++
title = "Libraries"
npc = "Master Rita"
hello = ["Let us compile."]
after = "Now it runs."
+++

# Examples

- Each file is one example.

## pass.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

int add(int left, int right) { return left + right; }

TEST_CASE("add sums two numbers") { CHECK(add(2, 3) == 5); }
```

```output
TODO
```

## fail.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

int add(int left, int right) { return left + right; }

TEST_CASE("add sums two numbers") { CHECK(add(2, 3) == 6); }
```

```output
TODO
```

## json.cpp

```cpp
#include "json.hpp"

#include <print>

int main() {
    nlohmann::json item = {{"name", "lamp"}, {"price", 12}};
    std::println("{}", item.dump());
}
```

```output
TODO
```

## http.cpp

```cpp
#include "httplib.h"

#include <print>
#include <thread>

int main() {
    httplib::Server server;
    server.Get("/hello", [](const httplib::Request&, httplib::Response& response) {
        response.set_content("hello", "text/plain");
    });
    const int port = server.bind_to_any_port("127.0.0.1");
    std::thread listener([&server] { server.listen_after_bind(); });
    server.wait_until_ready();
    httplib::Client client("127.0.0.1", port);
    if (auto response = client.Get("/hello")) {
        std::println("{} {}", response->status, response->body);
    }
    server.stop();
    listener.join();
}
```

```output
TODO
```
