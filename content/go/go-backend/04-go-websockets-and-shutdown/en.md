+++
title = "WebSockets and shutdown"
npc = "Master Noêmia Sineta"
hello = [
  "A full room talks at once. My job is that one distracted listener never silences the rest.",
  "And when I ring the closing bell, nobody leaves mid-sentence.",
]
after = "Bell rung. You open WebSockets, run a room, cut off the laggards and shut down without dropping requests."

[techniques.drop-slow-clients-from-a-broadcast]
name = "Drop slow clients from a broadcast"
desc = "Give each client a bounded queue and a write deadline; whoever cannot keep up is removed."

[techniques.drain-with-shutdown-before-exit]
name = "Drain with `Shutdown` before exit"
desc = "On the termination signal, call `Server.Shutdown` with a deadline and close WebSockets with a status."
+++

# Accept and dial

- An HTTP request becomes an open connection.
- `Read` and `Write` take a context.
- Close with a status.

## ideia.md

```md
# Accept and dial
- A WebSocket starts as a `GET` and is upgraded to a two-way connection.
- On the server `websocket.Accept(w, r, nil)`; on the client `websocket.Dial(ctx, url, nil)`.
- `c.Read(ctx)` returns type, bytes and error; `c.Write(ctx, type, bytes)` sends.
- `c.Close(status, reason)` does the closing handshake; `c.CloseNow()` cuts.
- `websocket.CloseStatus(err)` reads the status the other side closed with.
- See the docs of package `github.com/coder/websocket`.
```

```notes
5 = "Without reading, the other side's `Close` sits waiting for the reply."
```

## echo.go

```go
package main

import (
	"context"
	"fmt"
	"net/http"
	"net/http/httptest"

	"github.com/coder/websocket"
)

func echo(w http.ResponseWriter, r *http.Request) {
	c, err := websocket.Accept(w, r, nil)
	if err != nil {
		return
	}
	defer c.CloseNow()
	for {
		kind, b, err := c.Read(r.Context())
		if err != nil {
			return
		}
		c.Write(r.Context(), kind, b)
	}
}

func main() {
	s := httptest.NewServer(http.HandlerFunc(echo))
	defer s.Close()
	ctx := context.Background()
	c, resp, err := websocket.Dial(ctx, s.URL, nil)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(resp.StatusCode)
	c.Write(ctx, websocket.MessageText, []byte("hi"))
	_, b, err := c.Read(ctx)
	fmt.Println(string(b), err)
	c.Close(websocket.StatusNormalClosure, "")
}
```

```output
101
hi <nil>
```

```notes
13 = "`Accept` answers the upgrade; after it, stop using `w`."
36 = "101 is the protocol-switch code."
```

## closing.go

```go
package main

import (
	"context"
	"fmt"
	"net/http"
	"net/http/httptest"

	"github.com/coder/websocket"
)

func main() {
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c, err := websocket.Accept(w, r, nil)
		if err != nil {
			return
		}
		c.Close(websocket.StatusPolicyViolation, "no invite")
	}))
	defer s.Close()

	ctx := context.Background()
	c, _, _ := websocket.Dial(ctx, s.URL, nil)
	_, _, err := c.Read(ctx)
	fmt.Println(websocket.CloseStatus(err) == websocket.StatusPolicyViolation)
	fmt.Println(int(websocket.CloseStatus(err)))
}
```

```output
true
1008
```

```notes
18 = "The status and reason travel in the close frame."
```

# The room and the broadcast

- A map guarded by a mutex.
- Join on accept, leave on failure.
- Broadcasting is writing to each one.

## ideia.md

```md
# The room and the broadcast
- The room is a `map` of connections; a `sync.Mutex` guards reads and writes.
- Each connection has its reading goroutine, the handler's own.
- When `Read` returns an error, take the connection out of the map, with `defer`.
- Whoever leaves without being removed keeps memory and useless writes forever.
- Compare `crates/server/src/room.rs`, where Lambdaria keeps its rooms.
```

```notes
4 = "The `defer` covers every exit, even a panic."
```

## room.go

```go
package main

import (
	"context"
	"fmt"
	"net/http"
	"net/http/httptest"
	"sync"

	"github.com/coder/websocket"
)

type Room struct {
	mu      sync.Mutex
	people  map[*websocket.Conn]bool
	changed chan int
}

func (s *Room) mark(c *websocket.Conn, inside bool) {
	s.mu.Lock()
	if inside {
		s.people[c] = true
	} else {
		delete(s.people, c)
	}
	n := len(s.people)
	s.mu.Unlock()
	s.changed <- n
}

func (s *Room) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	c, err := websocket.Accept(w, r, nil)
	if err != nil {
		return
	}
	defer c.CloseNow()
	s.mark(c, true)
	defer s.mark(c, false)
	for {
		if _, _, err := c.Read(r.Context()); err != nil {
			return
		}
	}
}

func main() {
	room := &Room{people: map[*websocket.Conn]bool{}, changed: make(chan int, 8)}
	s := httptest.NewServer(room)
	defer s.Close()
	ctx := context.Background()
	a, _, _ := websocket.Dial(ctx, s.URL, nil)
	fmt.Println("in the room:", <-room.changed)
	b, _, _ := websocket.Dial(ctx, s.URL, nil)
	fmt.Println("in the room:", <-room.changed)

	room.mu.Lock()
	for c := range room.people {
		c.Write(ctx, websocket.MessageText, []byte("notice"))
	}
	room.mu.Unlock()
	for _, c := range []*websocket.Conn{a, b} {
		_, m, _ := c.Read(ctx)
		fmt.Println(string(m))
	}
	a.Close(websocket.StatusNormalClosure, "")
	fmt.Println("in the room:", <-room.changed)
}
```

```output
in the room: 1
in the room: 2
notice
notice
in the room: 1
```

```notes
38 = "The exit is scheduled right after the entry."
57 = "Writing with the mutex held is simple, but one slow reader holds everyone."
```

## memory_incident.log

{{quiz:c2-incident-1}}

# Slow clients

- A bounded queue per client.
- A deadline on every write.
- A read limit.

## ideia.md

```md
# Slow clients
- A client on a bad network is slow to receive; if the broadcast waits for it, everyone waits.
- Give each client a buffered channel and a goroutine that writes from it.
- In the broadcast use `select` with `default`: a full channel means dropping the client.
- Each `Write` gets its own `context.WithTimeout`.
- `c.SetReadLimit(n)` caps the size of an incoming message.
```

```notes
4 = "Sending to a full channel would block; `default` avoids that."
```

## queue.go

```go
package main

import "fmt"

type client struct {
	name   string
	outbox chan string
}

func broadcast(all map[*client]bool, m string) {
	for c := range all {
		select {
		case c.outbox <- m:
		default:
			delete(all, c)
			close(c.outbox)
			fmt.Println("dropped:", c.name)
		}
	}
}

func main() {
	fast := &client{"fast", make(chan string, 8)}
	slow := &client{"slow", make(chan string, 2)}
	all := map[*client]bool{fast: true, slow: true}
	for i := range 4 {
		broadcast(all, fmt.Sprint("m", i))
	}
	fmt.Println("left:", len(all), "queued:", len(fast.outbox))
}
```

```output
dropped: slow
left: 1 queued: 4
```

```notes
14 = "Nobody reads the `slow` channel: at the third message it goes."
16 = "Closing the channel ends the writer goroutine, if any."
```

## limit.go

```go
package main

import (
	"context"
	"fmt"
	"net/http"
	"net/http/httptest"
	"strings"

	"github.com/coder/websocket"
)

func main() {
	read := make(chan bool)
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c, err := websocket.Accept(w, r, nil)
		if err != nil {
			return
		}
		defer c.CloseNow()
		c.SetReadLimit(64)
		_, _, err = c.Read(r.Context())
		read <- err != nil
	}))
	defer s.Close()

	ctx := context.Background()
	c, _, _ := websocket.Dial(ctx, s.URL, nil)
	c.Write(ctx, websocket.MessageText, []byte(strings.Repeat("a", 200)))
	fmt.Println("refused:", <-read)
	_, _, err := c.Read(ctx)
	fmt.Println(websocket.CloseStatus(err))
}
```

```output
refused: true
StatusMessageTooBig
```

```notes
21 = "The default is 32 KiB; here the limit is tight on purpose."
```

## broadcast_trap.go

{{quiz:c3-trap-1}}

## slow_incident.log

{{quiz:c3-incident-1}}

# Shutting down without losing anything

- The signal cancels a context.
- `Shutdown` waits for requests.
- WebSockets you close yourself.

## ideia.md

```md
# Shutting down without losing anything
- `signal.NotifyContext(ctx, os.Interrupt, syscall.SIGTERM)` cancels the context on the signal.
- `Server.Shutdown(ctx)` closes the listener, waits for requests in flight and honors the deadline.
- `ListenAndServe` returns `http.ErrServerClosed` at once; do not exit the program on that.
- `Shutdown` neither closes nor waits for hijacked connections, such as WebSockets.
- Close them yourself, with `StatusGoingAway`, so the client knows to reconnect.
```

```notes
3 = "Give `Shutdown` a fresh context: the signal's one is already canceled."
```

## drain.go

```go
package main

import (
	"context"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"
)

func main() {
	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGTERM)
	defer stop()
	arrived := make(chan bool)
	srv := &http.Server{ReadHeaderTimeout: time.Second, Handler: http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		arrived <- true
		time.Sleep(100 * time.Millisecond)
		io.WriteString(w, "done")
	})}
	l, _ := net.Listen("tcp", "127.0.0.1:0")
	end := make(chan error)
	go func() { end <- srv.Serve(l) }()
	body := make(chan string)
	go func() {
		resp, err := http.Get("http://" + l.Addr().String())
		if err != nil {
			body <- err.Error()
			return
		}
		b, _ := io.ReadAll(resp.Body)
		body <- string(b)
	}()

	<-arrived
	syscall.Kill(os.Getpid(), syscall.SIGTERM)
	<-ctx.Done()
	limit, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	fmt.Println("shutdown:", srv.Shutdown(limit))
	fmt.Println("serve:", <-end)
	fmt.Println("client:", <-body)
}
```

```output
shutdown: <nil>
serve: http: Server closed
client: done
```

```notes
39 = "The program sends itself the signal, as the orchestrator would."
43 = "Returns only after the slow request finished."
```

## notify.go

```go
package main

import (
	"context"
	"fmt"
	"net/http"
	"net/http/httptest"
	"time"

	"github.com/coder/websocket"
)

func main() {
	open := make(chan *websocket.Conn, 1)
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c, err := websocket.Accept(w, r, nil)
		if err != nil {
			return
		}
		open <- c
		c.Read(context.Background())
	}))
	defer s.Close()

	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	c, _, _ := websocket.Dial(ctx, s.URL, nil)
	server := <-open
	fmt.Println("shutdown:", s.Config.Shutdown(ctx))
	go server.Close(websocket.StatusGoingAway, "restarting")
	_, _, err := c.Read(ctx)
	fmt.Println(websocket.CloseStatus(err))
}
```

```output
shutdown: <nil>
StatusGoingAway
```

```notes
29 = "`Shutdown` returns without touching the open WebSocket."
30 = "Your code is what ends the connection."
```

## deploy_incident.log

{{quiz:c4-incident-1}}

# Rate limits and origin checks

- A token bucket limits.
- The clock can be injected.
- The origin is checked.

## ideia.md

```md
# Rate limits and origin checks
- Token bucket: it holds N, refills with time, and each message spends one.
- Take the clock as a `func() time.Time`: a test moves time forward without sleeping.
- `Accept` refuses a different browser origin by default.
- `AcceptOptions.OriginPatterns` lists the allowed hosts.
- Compare Lambdaria's `crates/server/src/limit.rs` and `ws.rs`.
```

```notes
4 = "Without it another site could open a connection carrying the user's cookie."
```

## bucket.go

```go
package main

import (
	"fmt"
	"time"
)

type Bucket struct {
	tokens, max float64
	perSecond   float64
	last        time.Time
	now         func() time.Time
}

func (b *Bucket) Allow() bool {
	t := b.now()
	b.tokens = min(b.max, b.tokens+t.Sub(b.last).Seconds()*b.perSecond)
	b.last = t
	if b.tokens < 1 {
		return false
	}
	b.tokens--
	return true
}

func main() {
	t := time.Unix(0, 0)
	b := &Bucket{tokens: 2, max: 2, perSecond: 1, last: t, now: func() time.Time { return t }}
	fmt.Println(b.Allow(), b.Allow(), b.Allow())
	t = t.Add(time.Second)
	fmt.Println(b.Allow(), b.Allow())
}
```

```output
true true false
true false
```

```notes
17 = "Refills by elapsed time, never past the cap."
```

## origin.go

```go
package main

import (
	"context"
	"fmt"
	"net/http"
	"net/http/httptest"

	"github.com/coder/websocket"
)

func main() {
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c, err := websocket.Accept(w, r, &websocket.AcceptOptions{OriginPatterns: []string{"shop.example"}})
		if err == nil {
			c.CloseNow()
		}
	}))
	defer s.Close()

	for _, o := range []string{"https://shop.example", "https://other.example"} {
		h := http.Header{"Origin": {o}}
		_, resp, err := websocket.Dial(context.Background(), s.URL, &websocket.DialOptions{HTTPHeader: h})
		fmt.Println(o, resp.StatusCode, err == nil)
	}
}
```

```output
https://shop.example 101 true
https://other.example 403 false
```

```notes
14 = "A host off the list gets a 403."
```
