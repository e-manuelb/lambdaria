+++
title = "Libraries"
npc = "Master Gofredo"
hello = ["Let's run Go."]
after = "Now you run Go."
+++

# Go programs

- Each example runs on the pinned Go.

## server.go

```go
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
)

func main() {
	routes := http.NewServeMux()
	routes.HandleFunc("GET /hello/{name}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprintf(w, "hello, %s", r.PathValue("name"))
	})
	server := httptest.NewServer(routes)
	defer server.Close()

	response, err := http.Get(server.URL + "/hello/ana")
	if err != nil {
		panic(err)
	}
	defer response.Body.Close()
	body, _ := io.ReadAll(response.Body)
	fmt.Println(response.StatusCode, string(body))
}
```

```output
200 hello, ana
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

func main() {
	echo := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		conn, err := websocket.Accept(w, r, nil)
		if err != nil {
			return
		}
		defer conn.CloseNow()
		kind, data, err := conn.Read(r.Context())
		if err != nil {
			return
		}
		conn.Write(r.Context(), kind, append([]byte("echo: "), data...))
		conn.Close(websocket.StatusNormalClosure, "")
	})
	server := httptest.NewServer(echo)
	defer server.Close()

	ctx := context.Background()
	conn, _, err := websocket.Dial(ctx, server.URL, nil)
	if err != nil {
		panic(err)
	}
	defer conn.CloseNow()
	conn.Write(ctx, websocket.MessageText, []byte("hello"))
	_, reply, err := conn.Read(ctx)
	if err != nil {
		panic(err)
	}
	fmt.Println(string(reply))
}
```

```output
echo: hello
```

## group.go

```go
package main

import (
	"fmt"

	"golang.org/x/sync/errgroup"
)

func main() {
	var g errgroup.Group
	squares := make([]int, 4)
	for i := range squares {
		g.Go(func() error {
			squares[i] = i * i
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		panic(err)
	}
	fmt.Println(squares)
}
```

```output
[0 1 4 9]
```
