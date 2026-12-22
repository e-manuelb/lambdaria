+++
title = "Libraries"
npc = "Mestre Rita"
hello = ["Vamos compilar."]
after = "Agora roda."
+++

# Exemplos

- Cada arquivo é um exemplo.

## pass.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

int add(int left, int right) { return left + right; }

TEST_CASE("add sums two numbers") { CHECK(add(2, 3) == 5); }
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 1 | 1 passed | 0 failed |
[doctest] Status: SUCCESS!
```

## fail.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

int add(int left, int right) { return left + right; }

TEST_CASE("add sums two numbers") { CHECK(add(2, 3) == 6); }
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
fail.cpp:6:
TEST CASE:  add sums two numbers

fail.cpp:6: ERROR: CHECK( add(2, 3) == 6 ) is NOT correct!
  values: CHECK( 5 == 6 )

===============================================================================
[doctest] test cases: 1 | 0 passed | 1 failed | 0 skipped
[doctest] assertions: 1 | 0 passed | 1 failed |
[doctest] Status: FAILURE!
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
{"name":"lamp","price":12}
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
200 hello
```
