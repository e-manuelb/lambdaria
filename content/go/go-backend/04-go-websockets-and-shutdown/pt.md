+++
title = "WebSockets e desligamento"
npc = "Mestra Noêmia Sineta"
hello = [
  "Uma sala cheia fala ao mesmo tempo. Meu trabalho é que um ouvinte distraído não cale os outros.",
  "E quando eu toco o sino do fim, ninguém sai no meio da frase.",
]
after = "Sino tocado. Você abre WebSockets, gerencia uma sala, corta quem atrasa e desliga sem largar pedidos no ar."

[techniques.drop-slow-clients-from-a-broadcast]
name = "Descartar clientes lentos da transmissão"
desc = "Dê a cada cliente uma fila limitada e um prazo de escrita; quem não acompanha é removido."

[techniques.drain-with-shutdown-before-exit]
name = "Drenar com `Shutdown` antes de sair"
desc = "No sinal de término, chame `Server.Shutdown` com prazo e feche os WebSockets com um status."
+++

# Aceitar e discar

- Um pedido HTTP vira conexão aberta.
- `Read` e `Write` recebem contexto.
- Feche com um status.

## ideia.md

```md
# Aceitar e discar
- Um WebSocket começa como um `GET` e é promovido a uma conexão de mão dupla.
- No servidor, `websocket.Accept(w, r, nil)`; no cliente, `websocket.Dial(ctx, url, nil)`.
- `c.Read(ctx)` devolve tipo, bytes e erro; `c.Write(ctx, tipo, bytes)` envia.
- `c.Close(status, motivo)` faz o aperto de mão de fechamento; `c.CloseNow()` corta.
- `websocket.CloseStatus(err)` lê o status de quem fechou.
- Veja a documentação do pacote `github.com/coder/websocket`.
```

```notes
5 = "Sem ler, o `Close` do outro lado fica esperando a resposta."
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

func eco(w http.ResponseWriter, r *http.Request) {
	c, err := websocket.Accept(w, r, nil)
	if err != nil {
		return
	}
	defer c.CloseNow()
	for {
		tipo, b, err := c.Read(r.Context())
		if err != nil {
			return
		}
		c.Write(r.Context(), tipo, b)
	}
}

func main() {
	s := httptest.NewServer(http.HandlerFunc(eco))
	defer s.Close()
	ctx := context.Background()
	c, resp, err := websocket.Dial(ctx, s.URL, nil)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(resp.StatusCode)
	c.Write(ctx, websocket.MessageText, []byte("oi"))
	_, b, err := c.Read(ctx)
	fmt.Println(string(b), err)
	c.Close(websocket.StatusNormalClosure, "")
}
```

```output
101
oi <nil>
```

```notes
13 = "`Accept` responde à promoção; depois disso, não use mais o `w`."
36 = "101 é o código de troca de protocolo."
```

## fechamento.go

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
		c.Close(websocket.StatusPolicyViolation, "sem convite")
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
18 = "O status e o motivo viajam no quadro de fechamento."
```

# A sala e a transmissão

- Um `map` protegido por mutex.
- Entra ao aceitar, sai ao falhar.
- Transmitir é escrever em cada um.

## ideia.md

```md
# A sala e a transmissão
- A sala é um `map` de conexões; um `sync.Mutex` protege leituras e escritas.
- Cada conexão tem sua goroutine de leitura, a própria do handler.
- Quando `Read` devolve erro, tire a conexão do `map`, com `defer`.
- Quem sai sem ser removido deixa memória e escritas inúteis para sempre.
- Compare com `crates/server/src/room.rs`, onde o Lambdaria guarda as salas.
```

```notes
4 = "O `defer` cobre toda saída, até um panic."
```

## sala.go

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

type Sala struct {
	mu    sync.Mutex
	gente map[*websocket.Conn]bool
	mudou chan int
}

func (s *Sala) marcar(c *websocket.Conn, dentro bool) {
	s.mu.Lock()
	if dentro {
		s.gente[c] = true
	} else {
		delete(s.gente, c)
	}
	n := len(s.gente)
	s.mu.Unlock()
	s.mudou <- n
}

func (s *Sala) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	c, err := websocket.Accept(w, r, nil)
	if err != nil {
		return
	}
	defer c.CloseNow()
	s.marcar(c, true)
	defer s.marcar(c, false)
	for {
		if _, _, err := c.Read(r.Context()); err != nil {
			return
		}
	}
}

func main() {
	sala := &Sala{gente: map[*websocket.Conn]bool{}, mudou: make(chan int, 8)}
	s := httptest.NewServer(sala)
	defer s.Close()
	ctx := context.Background()
	a, _, _ := websocket.Dial(ctx, s.URL, nil)
	fmt.Println("na sala:", <-sala.mudou)
	b, _, _ := websocket.Dial(ctx, s.URL, nil)
	fmt.Println("na sala:", <-sala.mudou)

	sala.mu.Lock()
	for c := range sala.gente {
		c.Write(ctx, websocket.MessageText, []byte("aviso"))
	}
	sala.mu.Unlock()
	for _, c := range []*websocket.Conn{a, b} {
		_, m, _ := c.Read(ctx)
		fmt.Println(string(m))
	}
	a.Close(websocket.StatusNormalClosure, "")
	fmt.Println("na sala:", <-sala.mudou)
}
```

```output
na sala: 1
na sala: 2
aviso
aviso
na sala: 1
```

```notes
38 = "A saída fica agendada logo após a entrada."
57 = "Escrever com o mutex preso é simples, mas um leitor lento segura todos."
```

## incidente_memoria.log

{{quiz:c2-incident-1}}

# Clientes lentos

- Fila limitada por cliente.
- Prazo em cada escrita.
- Limite de leitura.

## ideia.md

```md
# Clientes lentos
- Um cliente com rede ruim demora a receber; se a transmissão espera por ele, todos esperam.
- Dê a cada cliente um canal com capacidade e uma goroutine que escreve dele.
- Na transmissão, use `select` com `default`: canal cheio significa descartar o cliente.
- Cada `Write` leva um `context.WithTimeout` próprio.
- `c.SetReadLimit(n)` limita o tamanho de uma mensagem recebida.
```

```notes
4 = "Mandar para um canal cheio bloquearia; o `default` evita."
```

## fila.go

```go
package main

import "fmt"

type cliente struct {
	nome  string
	saida chan string
}

func transmitir(todos map[*cliente]bool, m string) {
	for c := range todos {
		select {
		case c.saida <- m:
		default:
			delete(todos, c)
			close(c.saida)
			fmt.Println("descartado:", c.nome)
		}
	}
}

func main() {
	rapido := &cliente{"rápido", make(chan string, 8)}
	lento := &cliente{"lento", make(chan string, 2)}
	todos := map[*cliente]bool{rapido: true, lento: true}
	for i := range 4 {
		transmitir(todos, fmt.Sprint("m", i))
	}
	fmt.Println("restam:", len(todos), "na fila:", len(rapido.saida))
}
```

```output
descartado: lento
restam: 1 na fila: 4
```

```notes
14 = "Ninguém leu o canal de `lento`: na terceira mensagem ele sai."
16 = "Fechar o canal encerra a goroutine escritora, se houver."
```

## limite.go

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
	lido := make(chan bool)
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c, err := websocket.Accept(w, r, nil)
		if err != nil {
			return
		}
		defer c.CloseNow()
		c.SetReadLimit(64)
		_, _, err = c.Read(r.Context())
		lido <- err != nil
	}))
	defer s.Close()

	ctx := context.Background()
	c, _, _ := websocket.Dial(ctx, s.URL, nil)
	c.Write(ctx, websocket.MessageText, []byte(strings.Repeat("a", 200)))
	fmt.Println("recusada:", <-lido)
	_, _, err := c.Read(ctx)
	fmt.Println(websocket.CloseStatus(err))
}
```

```output
recusada: true
StatusMessageTooBig
```

```notes
21 = "O padrão é 32 KiB; aqui o limite é apertado de propósito."
```

## armadilha_transmissao.go

{{quiz:c3-trap-1}}

## incidente_lento.log

{{quiz:c3-incident-1}}

# Desligar sem perder nada

- O sinal cancela um contexto.
- `Shutdown` espera os pedidos.
- WebSockets você fecha.

## ideia.md

```md
# Desligar sem perder nada
- `signal.NotifyContext(ctx, os.Interrupt, syscall.SIGTERM)` cancela o contexto no sinal.
- `Server.Shutdown(ctx)` fecha a escuta, espera os pedidos em andamento e respeita o prazo.
- `ListenAndServe` devolve `http.ErrServerClosed` de imediato; não saia do programa por isso.
- `Shutdown` não fecha nem espera conexões sequestradas, como WebSockets.
- Feche-as você, com `StatusGoingAway`, para o cliente saber que deve reconectar.
```

```notes
3 = "Use um contexto novo no `Shutdown`: o do sinal já está cancelado."
```

## drenar.go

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
	chegou := make(chan bool)
	srv := &http.Server{ReadHeaderTimeout: time.Second, Handler: http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		chegou <- true
		time.Sleep(100 * time.Millisecond)
		io.WriteString(w, "pronto")
	})}
	l, _ := net.Listen("tcp", "127.0.0.1:0")
	fim := make(chan error)
	go func() { fim <- srv.Serve(l) }()
	corpo := make(chan string)
	go func() {
		resp, err := http.Get("http://" + l.Addr().String())
		if err != nil {
			corpo <- err.Error()
			return
		}
		b, _ := io.ReadAll(resp.Body)
		corpo <- string(b)
	}()

	<-chegou
	syscall.Kill(os.Getpid(), syscall.SIGTERM)
	<-ctx.Done()
	prazo, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	fmt.Println("shutdown:", srv.Shutdown(prazo))
	fmt.Println("serve:", <-fim)
	fmt.Println("cliente:", <-corpo)
}
```

```output
shutdown: <nil>
serve: http: Server closed
cliente: pronto
```

```notes
39 = "O programa envia o próprio sinal, como o orquestrador faria."
43 = "Volta só depois que o pedido lento terminou."
```

## avisar.go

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
	abertas := make(chan *websocket.Conn, 1)
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		c, err := websocket.Accept(w, r, nil)
		if err != nil {
			return
		}
		abertas <- c
		c.Read(context.Background())
	}))
	defer s.Close()

	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	c, _, _ := websocket.Dial(ctx, s.URL, nil)
	servidor := <-abertas
	fmt.Println("shutdown:", s.Config.Shutdown(ctx))
	go servidor.Close(websocket.StatusGoingAway, "reiniciando")
	_, _, err := c.Read(ctx)
	fmt.Println(websocket.CloseStatus(err))
}
```

```output
shutdown: <nil>
StatusGoingAway
```

```notes
29 = "`Shutdown` devolve sem tocar no WebSocket aberto."
30 = "Quem encerra a conexão é o seu código."
```

## incidente_deploy.log

{{quiz:c4-incident-1}}

# Limitar a taxa e conferir a origem

- Um balde de fichas limita.
- O relógio pode ser injetado.
- A origem é conferida.

## ideia.md

```md
# Limitar a taxa e conferir a origem
- Balde de fichas: cabem N, repõem-se com o tempo, e cada mensagem gasta uma.
- Receba o relógio como `func() time.Time`: o teste avança o tempo sem dormir.
- `Accept` recusa outra origem de navegador por padrão.
- `AcceptOptions.OriginPatterns` lista os hosts permitidos.
- Compare com `crates/server/src/limit.rs` e `ws.rs` do Lambdaria.
```

```notes
4 = "Sem isso, outro site abriria uma conexão com o cookie do usuário."
```

## balde.go

```go
package main

import (
	"fmt"
	"time"
)

type Balde struct {
	fichas, teto float64
	porSegundo   float64
	ultimo       time.Time
	agora        func() time.Time
}

func (b *Balde) Permite() bool {
	t := b.agora()
	b.fichas = min(b.teto, b.fichas+t.Sub(b.ultimo).Seconds()*b.porSegundo)
	b.ultimo = t
	if b.fichas < 1 {
		return false
	}
	b.fichas--
	return true
}

func main() {
	t := time.Unix(0, 0)
	b := &Balde{fichas: 2, teto: 2, porSegundo: 1, ultimo: t, agora: func() time.Time { return t }}
	fmt.Println(b.Permite(), b.Permite(), b.Permite())
	t = t.Add(time.Second)
	fmt.Println(b.Permite(), b.Permite())
}
```

```output
true true false
true false
```

```notes
17 = "Repõe pelo tempo decorrido, sem passar do teto."
```

## origem.go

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
		c, err := websocket.Accept(w, r, &websocket.AcceptOptions{OriginPatterns: []string{"loja.example"}})
		if err == nil {
			c.CloseNow()
		}
	}))
	defer s.Close()

	for _, o := range []string{"https://loja.example", "https://outro.example"} {
		h := http.Header{"Origin": {o}}
		_, resp, err := websocket.Dial(context.Background(), s.URL, &websocket.DialOptions{HTTPHeader: h})
		fmt.Println(o, resp.StatusCode, err == nil)
	}
}
```

```output
https://loja.example 101 true
https://outro.example 403 false
```

```notes
14 = "Um host fora da lista recebe 403."
```
