+++
title = "Bibliotecas"
npc = "Mestre Gofredo"
hello = ["Vamos rodar Go."]
after = "Agora você roda Go."
+++

# Programas em Go

- Cada exemplo roda no Go fixado.

## servidor.go

```go
package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
)

func main() {
	rotas := http.NewServeMux()
	rotas.HandleFunc("GET /ola/{nome}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Fprintf(w, "olá, %s", r.PathValue("nome"))
	})
	servidor := httptest.NewServer(rotas)
	defer servidor.Close()

	resposta, err := http.Get(servidor.URL + "/ola/ana")
	if err != nil {
		panic(err)
	}
	defer resposta.Body.Close()
	corpo, _ := io.ReadAll(resposta.Body)
	fmt.Println(resposta.StatusCode, string(corpo))
}
```

```output
200 olá, ana
```

## eco.go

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
	eco := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		conexao, err := websocket.Accept(w, r, nil)
		if err != nil {
			return
		}
		defer conexao.CloseNow()
		tipo, dados, err := conexao.Read(r.Context())
		if err != nil {
			return
		}
		conexao.Write(r.Context(), tipo, append([]byte("eco: "), dados...))
		conexao.Close(websocket.StatusNormalClosure, "")
	})
	servidor := httptest.NewServer(eco)
	defer servidor.Close()

	ctx := context.Background()
	conexao, _, err := websocket.Dial(ctx, servidor.URL, nil)
	if err != nil {
		panic(err)
	}
	defer conexao.CloseNow()
	conexao.Write(ctx, websocket.MessageText, []byte("olá"))
	_, resposta, err := conexao.Read(ctx)
	if err != nil {
		panic(err)
	}
	fmt.Println(string(resposta))
}
```

```output
eco: olá
```

## grupo.go

```go
package main

import (
	"fmt"

	"golang.org/x/sync/errgroup"
)

func main() {
	var g errgroup.Group
	quadrados := make([]int, 4)
	for i := range quadrados {
		g.Go(func() error {
			quadrados[i] = i * i
			return nil
		})
	}
	if err := g.Wait(); err != nil {
		panic(err)
	}
	fmt.Println(quadrados)
}
```

```output
[0 1 4 9]
```
