+++
title = "HTTP servers with net/http"
npc = "Master Porfírio Balcão"
hello = [
  "Behind every counter someone answers one request at a time. In Go, that someone is a `Handler`.",
  "The standard library already ships the whole counter. You only need to know where to put the rules.",
]
after = "Clear routes, layers around the handler and a limit on everything a stranger sends. The counter is ready."

[techniques.put-method-and-path-in-the-pattern]
name = "Method and path in the route pattern"
desc = "Register `GET /items/{id}` in the `ServeMux`: the router picks the handler, reads `{id}` and answers 405 by itself."

[techniques.test-handlers-with-httptest]
name = "Test handlers with httptest"
desc = "`NewRequest` and `NewRecorder` call the handler in the same process, with no port and no network."

[techniques.wrap-handlers-with-middleware]
name = "Middleware wraps a handler"
desc = "A `func(http.Handler) http.Handler` adds request ids, logging and recover around any route."

[techniques.set-timeouts-on-every-http-server]
name = "Timeouts on every `http.Server`"
desc = "Zero means no limit. Set `ReadHeaderTimeout`, `ReadTimeout`, `WriteTimeout` and `IdleTimeout`."

[techniques.limit-the-request-body]
name = "Limit the request body"
desc = "`http.MaxBytesReader` stops reading at the limit and the handler answers 413."
+++

# The handler

- A `Handler` has one method.
- `HandlerFunc` adapts a function.
- `httptest` calls it without a network.

## ideia.md

```md
# The handler
- `http.Handler` is an interface with one method: `ServeHTTP(w, r)`.
- `http.HandlerFunc` makes a plain function with that signature count as a `Handler`.
- `w` is an `http.ResponseWriter`: headers first, then the status, then the body.
- If you only write the body, the status goes out as 200.
- `httptest.NewRecorder` is a `ResponseWriter` that keeps what the handler wrote.
- See "net/http" and "net/http/httptest" on pkg.go.dev.
- The same idea in Lambdaria's Rust: `crates/server/src/content/routes.rs`.
```

```notes
3 = "Order matters: the status leaves with the first byte of the body."
```

## hello_handler.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func greet(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/plain")
	w.WriteHeader(http.StatusAccepted)
	fmt.Fprintf(w, "hi, %s", r.URL.Query().Get("name"))
}

func main() {
	var h http.Handler = http.HandlerFunc(greet)
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest("GET", "/?name=Lia", nil))
	fmt.Println(rec.Code, rec.Header().Get("Content-Type"))
	fmt.Println(rec.Body.String())
}
```

```output
202 text/plain
hi, Lia
```

```notes
11 = "The status before any byte of the body."
16 = "The function becomes a `Handler`."
18 = "A direct call, no port."
```

## hello_test.go

```go
package main

import (
	"net/http"
	"net/http/httptest"
	"testing"
)

func health(w http.ResponseWriter, r *http.Request) {
	w.Write([]byte("ok"))
}

func TestHealth(t *testing.T) {
	rec := httptest.NewRecorder()
	health(rec, httptest.NewRequest("GET", "/health", nil))
	if rec.Code != http.StatusOK || rec.Body.String() != "ok" {
		t.Errorf("status %d, body %q", rec.Code, rec.Body)
	}
}
```

```output
=== RUN   TestHealth
--- PASS: TestHealth (0.00s)
PASS
ok  	command-line-arguments	0.000s
```

```notes
10 = "No `WriteHeader`: the status is 200."
15 = "The test calls the function and inspects the record."
```

## incident_status.log

{{quiz:c1-incident-1}}

# Routes with ServeMux

- Method and path in the pattern.
- `{id}` is read with `PathValue`.
- The most specific pattern wins.

## ideia.md

```md
# Routes with ServeMux
- `mux.HandleFunc("GET /items/{id}", f)` matches the method and the path.
- `r.PathValue("id")` returns the part that matched `{id}`.
- A known path with the wrong method gets 405 and the `Allow` header.
- If two patterns fit, the more specific one wins, whatever the registration order.
- `{$}` matches only the end of the path; `{rest...}` takes what is left.
- Patterns that overlap with neither being more specific are refused at registration.
- `r.FormValue` reads the query and the form; `PathValue`, the wildcards; `r.Header.Get`, the headers.
- See the post "Routing Enhancements for Go 1.22".
```

```notes
2 = "Since Go 1.22."
5 = "The choice does not depend on line order."
```

## routes.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func ask(h http.Handler, method, path string) {
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest(method, path, nil))
	fmt.Println(method, path, rec.Code, rec.Header().Get("Allow"))
}

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /items/{id}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println("item", r.PathValue("id"))
	})
	ask(mux, "GET", "/items/42")
	ask(mux, "DELETE", "/items/42")
	ask(mux, "GET", "/items")
}
```

```output
item 42
GET /items/42 200 
DELETE /items/42 405 GET, HEAD
GET /items 404 
```

```notes
17 = "Method, space, path."
21 = "`Allow` says which methods exist."
```

## most_specific.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /items/{id}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println("one item", r.PathValue("id"))
	})
	mux.HandleFunc("GET /items/new", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println("form")
	})
	mux.HandleFunc("GET /files/{rest...}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println(r.PathValue("rest"))
	})
	for _, p := range []string{"/items/7", "/items/new", "/files/a/b.txt"} {
		mux.ServeHTTP(httptest.NewRecorder(), httptest.NewRequest("GET", p, nil))
	}
}
```

```output
one item 7
form
a/b.txt
```

```notes
14 = "A literal is more specific than `{id}`."
17 = "Takes the rest, slashes included."
```

## incident_startup.log

{{quiz:c2-incident-1}}

# Middleware

- A function wraps a handler.
- The order decides who sees what.
- Recover turns a panic into a 500.

## ideia.md

```md
# Middleware
- A middleware has the shape `func(http.Handler) http.Handler`.
- It does something before, calls `next.ServeHTTP` and may do something after.
- The outermost one runs first going in and last coming out.
- An id per request, in the header and in the log, ties the lines of one call together.
- With `log/slog`, record method, path and status, never `Authorization` or cookies.
- An outer `recover` turns a handler panic into a 500.
- See "log/slog" on pkg.go.dev.
```

```notes
2 = "One interface in, the same out."
6 = "A secret in a log leaks to whoever reads it."
```

## request_id.go

```go
package main

import (
	"fmt"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"os"
)

func logged(log *slog.Logger, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		id := "req-1"
		w.Header().Set("X-Request-ID", id)
		next.ServeHTTP(w, r)
		log.Info("request", "id", id, "method", r.Method, "path", r.URL.Path)
	})
}

func main() {
	opts := &slog.HandlerOptions{ReplaceAttr: noTime}
	log := slog.New(slog.NewTextHandler(os.Stdout, opts))
	h := logged(log, http.NotFoundHandler())
	rec := httptest.NewRecorder()
	req := httptest.NewRequest("GET", "/account", nil)
	req.Header.Set("Authorization", "Bearer secret")
	h.ServeHTTP(rec, req)
	fmt.Println(rec.Header().Get("X-Request-ID"))
}

func noTime(_ []string, a slog.Attr) slog.Attr {
	if a.Key == slog.TimeKey {
		return slog.Attr{}
	}
	return a
}
```

```output
level=INFO msg=request id=req-1 method=GET path=/account
req-1
```

```notes
15 = "Calls the next one in line."
16 = "Only what is safe to keep. The token stays out."
32 = "Drops the time so the output never changes."
```

## recover.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func recovered(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		defer func() {
			if v := recover(); v != nil {
				fmt.Println("panic contained:", v)
				http.Error(w, "internal error", http.StatusInternalServerError)
			}
		}()
		next.ServeHTTP(w, r)
	})
}

func main() {
	var prices map[string]int
	h := recovered(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		prices["x"] = 1
	}))
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest("GET", "/", nil))
	fmt.Println(rec.Code)
}
```

```output
panic contained: assignment to entry in nil map
500
```

```notes
11 = "The `defer` runs even on a panic."
14 = "A generic message: the detail stays in the log."
```

# Limits and timeouts

- Zero means no limit.
- Each timeout covers one phase.
- `MaxBytesReader` caps the body.

## ideia.md

```md
# Limits and timeouts
- A new `http.Server` has no timeout at all: a slow client holds its connection forever.
- `ReadHeaderTimeout` limits reading the headers; `ReadTimeout`, the whole request.
- `WriteTimeout` limits writing the response; `IdleTimeout`, the wait between requests on one connection.
- Each open connection uses a file descriptor, and they run out.
- `http.MaxBytesReader(w, r.Body, n)` returns an `*http.MaxBytesError` after `n` bytes.
- The `http.ListenAndServe` shortcut takes no configuration: build an `http.Server`.
- Answer 413 in that case.
- See "net/http" on pkg.go.dev.
```

```notes
2 = "The default is the most dangerous."
6 = "An error type you can recognize."
```

## body_limit.go

```go
package main

import (
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
)

func upload(w http.ResponseWriter, r *http.Request) {
	r.Body = http.MaxBytesReader(w, r.Body, 8)
	b, err := io.ReadAll(r.Body)
	var tooBig *http.MaxBytesError
	switch {
	case errors.As(err, &tooBig):
		http.Error(w, "too large", http.StatusRequestEntityTooLarge)
	case err != nil:
		http.Error(w, "read failed", http.StatusBadRequest)
	default:
		fmt.Fprintf(w, "%d bytes", len(b))
	}
}

func main() {
	for _, body := range []string{"short", "very long body"} {
		rec := httptest.NewRecorder()
		upload(rec, httptest.NewRequest("POST", "/", strings.NewReader(body)))
		fmt.Println(rec.Code, strings.TrimSpace(rec.Body.String()))
	}
}
```

```output
200 5 bytes
413 too large
```

```notes
13 = "Reading stops at the eighth byte."
17 = "Recognizes the limit, even when wrapped."
```

## timeouts.go

```go
package main

import (
	"fmt"
	"net/http"
	"time"
)

func newServer(h http.Handler) *http.Server {
	return &http.Server{
		Addr:              "127.0.0.1:8080",
		Handler:           h,
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       15 * time.Second,
		WriteTimeout:      15 * time.Second,
		IdleTimeout:       time.Minute,
	}
}

func main() {
	s := newServer(http.NewServeMux())
	var zero http.Server
	fmt.Println(s.ReadHeaderTimeout, s.WriteTimeout, s.IdleTimeout)
	fmt.Println(zero.ReadHeaderTimeout, zero.WriteTimeout, zero.IdleTimeout)
}
```

```output
5s 15s 1m0s
0s 0s 0s
```

```notes
13 = "The first one to set against slow clients."
24 = "Zero everywhere: no limit at all."
```

## trap_server.go

{{quiz:c4-trap-1}}

## incident_connections.log

{{quiz:c4-incident-1}}

# Extra: going live

- `ListenAndServe` blocks.
- HTTP/2 comes with TLS.
- The standard library is often enough.

## ideia.md

```md
# Extra: going live
- `ListenAndServe` opens the port and only returns with an error.
- With TLS, the server negotiates HTTP/2 with no extra code; the handler does not change.
- With Go 1.22 routing, a typical service needs no framework.
- A framework still helps in cases such as generating API docs.
- See "net/http" on pkg.go.dev.
```

## serve.go

```go
package main

import (
	"errors"
	"fmt"
	"net/http"
	"time"
)

func main() {
	s := &http.Server{
		Addr:              "127.0.0.1:0",
		Handler:           http.NewServeMux(),
		ReadHeaderTimeout: 5 * time.Second,
		ReadTimeout:       15 * time.Second,
		WriteTimeout:      15 * time.Second,
		IdleTimeout:       time.Minute,
	}
	time.AfterFunc(100*time.Millisecond, func() { s.Close() })
	err := s.ListenAndServe()
	fmt.Println(errors.Is(err, http.ErrServerClosed), err)
}
```

```output
true http: Server closed
```

```notes
12 = "Port 0 on loopback: the system picks a free one."
19 = "Returns only with an error; after `Close` it is `http.ErrServerClosed`."
```

## protocol.go

```go
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
)

func main() {
	s := httptest.NewUnstartedServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprint(w, r.Proto)
	}))
	s.EnableHTTP2 = true
	s.StartTLS()
	defer s.Close()

	res, err := s.Client().Get(s.URL)
	if err != nil {
		fmt.Println(err)
		return
	}
	defer res.Body.Close()
	b, _ := io.ReadAll(res.Body)
	fmt.Println(string(b))
}
```

```output
HTTP/2.0
```

```notes
15 = "Test TLS, on loopback only."
12 = "The protocol version that arrived."
```
