+++
title = "Servidores HTTP com net/http"
npc = "Mestre Porfírio Balcão"
hello = [
  "Atrás de cada balcão há alguém que responde a um pedido por vez. Em Go, esse alguém é um `Handler`.",
  "A biblioteca padrão já traz o balcão inteiro. Você só precisa saber onde pôr as regras.",
]
after = "Rotas claras, camadas em volta do handler e um limite para tudo que um estranho manda. O balcão está pronto."

[techniques.put-method-and-path-in-the-pattern]
name = "Método e caminho no padrão da rota"
desc = "Registre `GET /itens/{id}` no `ServeMux`: o roteador escolhe o handler, lê o `{id}` e responde 405 sozinho."

[techniques.test-handlers-with-httptest]
name = "Testar handlers com httptest"
desc = "`NewRequest` e `NewRecorder` chamam o handler no mesmo processo, sem porta e sem rede."

[techniques.wrap-handlers-with-middleware]
name = "Middleware embrulha um handler"
desc = "Uma função `func(http.Handler) http.Handler` junta id de requisição, log e recover em volta de qualquer rota."

[techniques.set-timeouts-on-every-http-server]
name = "Timeouts em todo `http.Server`"
desc = "Zero significa sem limite. Defina `ReadHeaderTimeout`, `ReadTimeout`, `WriteTimeout` e `IdleTimeout`."

[techniques.limit-the-request-body]
name = "Limitar o corpo da requisição"
desc = "`http.MaxBytesReader` corta a leitura no limite e o handler responde 413."
+++

# O handler

- Um `Handler` tem um só método.
- `HandlerFunc` adapta uma função.
- `httptest` chama sem rede.

## ideia.md

```md
# O handler
- `http.Handler` é uma interface com um método: `ServeHTTP(w, r)`.
- `http.HandlerFunc` faz uma função comum com essa assinatura valer como `Handler`.
- `w` é um `http.ResponseWriter`: cabeçalhos primeiro, depois o status, depois o corpo.
- Se você só escrever o corpo, o status vai como 200.
- `httptest.NewRecorder` é um `ResponseWriter` que guarda o que o handler escreveu.
- Veja "net/http" e "net/http/httptest" em pkg.go.dev.
- A mesma ideia no Rust do Lambdaria: `crates/server/src/content/routes.rs`.
```

```notes
4 = "A ordem importa: o status sai junto com o primeiro byte do corpo."
```

## ola_handler.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func saudar(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "text/plain")
	w.WriteHeader(http.StatusAccepted)
	fmt.Fprintf(w, "oi, %s", r.URL.Query().Get("nome"))
}

func main() {
	var h http.Handler = http.HandlerFunc(saudar)
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest("GET", "/?nome=Lia", nil))
	fmt.Println(rec.Code, rec.Header().Get("Content-Type"))
	fmt.Println(rec.Body.String())
}
```

```output
202 text/plain
oi, Lia
```

```notes
11 = "Status antes de qualquer byte do corpo."
16 = "A função vira um `Handler`."
18 = "Chamada direta, sem porta."
```

## ola_test.go

```go
package main

import (
	"net/http"
	"net/http/httptest"
	"testing"
)

func saude(w http.ResponseWriter, r *http.Request) {
	w.Write([]byte("ok"))
}

func TestSaude(t *testing.T) {
	rec := httptest.NewRecorder()
	saude(rec, httptest.NewRequest("GET", "/saude", nil))
	if rec.Code != http.StatusOK || rec.Body.String() != "ok" {
		t.Errorf("status %d, corpo %q", rec.Code, rec.Body)
	}
}
```

```output
=== RUN   TestSaude
--- PASS: TestSaude (0.00s)
PASS
ok  	command-line-arguments	0.000s
```

```notes
10 = "Sem `WriteHeader`: o status é 200."
15 = "O teste chama a função e olha o que ficou gravado."
```

## incidente_status.log

{{quiz:c1-incident-1}}

# Rotas com o ServeMux

- Método e caminho no padrão.
- `{id}` é lido com `PathValue`.
- O padrão mais específico vence.

## ideia.md

```md
# Rotas com o ServeMux
- `mux.HandleFunc("GET /itens/{id}", f)` casa o método e o caminho.
- `r.PathValue("id")` devolve o pedaço que casou com `{id}`.
- Um caminho conhecido com método errado recebe 405 e o cabeçalho `Allow`.
- Se dois padrões servem, o mais específico vence, em qualquer ordem de registro.
- `{$}` casa só o fim do caminho; `{resto...}` pega o que sobrar.
- Padrões que se sobrepõem sem um ser mais específico são recusados no registro.
- `r.FormValue` lê a query e o formulário; `PathValue`, os curingas; `r.Header.Get`, os cabeçalhos.
- Veja o post "Routing Enhancements for Go 1.22".
```

```notes
2 = "Desde o Go 1.22."
5 = "A escolha não depende da ordem das linhas."
```

## rotas.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func pedir(h http.Handler, method, path string) {
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest(method, path, nil))
	fmt.Println(method, path, rec.Code, rec.Header().Get("Allow"))
}

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /itens/{id}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println("item", r.PathValue("id"))
	})
	pedir(mux, "GET", "/itens/42")
	pedir(mux, "DELETE", "/itens/42")
	pedir(mux, "GET", "/itens")
}
```

```output
item 42
GET /itens/42 200 
DELETE /itens/42 405 GET, HEAD
GET /itens 404 
```

```notes
17 = "Método, espaço, caminho."
21 = "O `Allow` diz quais métodos existem."
```

## mais_especifico.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /itens/{id}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println("um item", r.PathValue("id"))
	})
	mux.HandleFunc("GET /itens/novo", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println("formulário")
	})
	mux.HandleFunc("GET /arquivos/{resto...}", func(w http.ResponseWriter, r *http.Request) {
		fmt.Println(r.PathValue("resto"))
	})
	for _, p := range []string{"/itens/7", "/itens/novo", "/arquivos/a/b.txt"} {
		mux.ServeHTTP(httptest.NewRecorder(), httptest.NewRequest("GET", p, nil))
	}
}
```

```output
um item 7
formulário
a/b.txt
```

```notes
14 = "Um literal é mais específico que `{id}`."
17 = "Pega o resto, barras incluídas."
```

## incidente_subida.log

{{quiz:c2-incident-1}}

# Middleware

- Uma função embrulha um handler.
- A ordem define quem vê o quê.
- Recover transforma panic em 500.

## ideia.md

```md
# Middleware
- Um middleware tem a forma `func(http.Handler) http.Handler`.
- Ele faz algo antes, chama `next.ServeHTTP` e pode fazer algo depois.
- Quem está por fora roda primeiro na ida e por último na volta.
- Um id por requisição, no cabeçalho e no log, liga as linhas de uma mesma chamada.
- Com `log/slog`, registre método, caminho e status, nunca `Authorization` nem cookies.
- Um `recover` por fora transforma o panic de um handler em 500.
- Veja "log/slog" em pkg.go.dev.
```

```notes
2 = "Uma interface na entrada, a mesma na saída."
6 = "Segredo em log vaza para quem lê o log."
```

## id_requisicao.go

```go
package main

import (
	"fmt"
	"log/slog"
	"net/http"
	"net/http/httptest"
	"os"
)

func registrar(log *slog.Logger, next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		id := "req-1"
		w.Header().Set("X-Request-ID", id)
		next.ServeHTTP(w, r)
		log.Info("requisicao", "id", id, "method", r.Method, "path", r.URL.Path)
	})
}

func main() {
	opts := &slog.HandlerOptions{ReplaceAttr: semHora}
	log := slog.New(slog.NewTextHandler(os.Stdout, opts))
	h := registrar(log, http.NotFoundHandler())
	rec := httptest.NewRecorder()
	req := httptest.NewRequest("GET", "/conta", nil)
	req.Header.Set("Authorization", "Bearer segredo")
	h.ServeHTTP(rec, req)
	fmt.Println(rec.Header().Get("X-Request-ID"))
}

func semHora(_ []string, a slog.Attr) slog.Attr {
	if a.Key == slog.TimeKey {
		return slog.Attr{}
	}
	return a
}
```

```output
level=INFO msg=requisicao id=req-1 method=GET path=/conta
req-1
```

```notes
15 = "Chama o próximo da fila."
16 = "Só o que é seguro guardar. O token fica fora."
32 = "Tira a hora para a saída ser sempre igual."
```

## recuperar.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

func recuperar(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		defer func() {
			if v := recover(); v != nil {
				fmt.Println("panic contido:", v)
				http.Error(w, "erro interno", http.StatusInternalServerError)
			}
		}()
		next.ServeHTTP(w, r)
	})
}

func main() {
	var precos map[string]int
	h := recuperar(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		precos["x"] = 1
	}))
	rec := httptest.NewRecorder()
	h.ServeHTTP(rec, httptest.NewRequest("GET", "/", nil))
	fmt.Println(rec.Code)
}
```

```output
panic contido: assignment to entry in nil map
500
```

```notes
11 = "O `defer` roda mesmo com panic."
14 = "Mensagem genérica: o detalhe fica no log."
```

# Limites e timeouts

- Zero é sem limite.
- Cada timeout cobre uma fase.
- `MaxBytesReader` corta o corpo.

## ideia.md

```md
# Limites e timeouts
- Um `http.Server` novo não tem timeout nenhum: um cliente lento prende a conexão para sempre.
- `ReadHeaderTimeout` limita a leitura dos cabeçalhos; `ReadTimeout`, a da requisição inteira.
- `WriteTimeout` limita a escrita da resposta; `IdleTimeout`, a espera entre requisições na mesma conexão.
- Cada conexão aberta gasta um descritor de arquivo, e eles acabam.
- `http.MaxBytesReader(w, r.Body, n)` devolve erro `*http.MaxBytesError` depois de `n` bytes.
- Responda 413 nesse caso.
- O atalho `http.ListenAndServe` não recebe configuração: monte um `http.Server`.
- Veja "net/http" em pkg.go.dev.
```

```notes
2 = "O padrão é o mais perigoso."
6 = "Um tipo de erro que dá para reconhecer."
```

## limite_corpo.go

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

func enviar(w http.ResponseWriter, r *http.Request) {
	r.Body = http.MaxBytesReader(w, r.Body, 8)
	b, err := io.ReadAll(r.Body)
	var grande *http.MaxBytesError
	switch {
	case errors.As(err, &grande):
		http.Error(w, "grande demais", http.StatusRequestEntityTooLarge)
	case err != nil:
		http.Error(w, "leitura falhou", http.StatusBadRequest)
	default:
		fmt.Fprintf(w, "%d bytes", len(b))
	}
}

func main() {
	for _, corpo := range []string{"curto", "muito comprido"} {
		rec := httptest.NewRecorder()
		enviar(rec, httptest.NewRequest("POST", "/", strings.NewReader(corpo)))
		fmt.Println(rec.Code, strings.TrimSpace(rec.Body.String()))
	}
}
```

```output
200 5 bytes
413 grande demais
```

```notes
13 = "A leitura para no oitavo byte."
17 = "Reconhece o limite, mesmo embrulhado."
```

## prazos.go

```go
package main

import (
	"fmt"
	"net/http"
	"time"
)

func novoServidor(h http.Handler) *http.Server {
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
	s := novoServidor(http.NewServeMux())
	var padrao http.Server
	fmt.Println(s.ReadHeaderTimeout, s.WriteTimeout, s.IdleTimeout)
	fmt.Println(padrao.ReadHeaderTimeout, padrao.WriteTimeout, padrao.IdleTimeout)
}
```

```output
5s 15s 1m0s
0s 0s 0s
```

```notes
13 = "O primeiro a definir contra clientes lentos."
24 = "Zero em todos: nenhum limite."
```

## armadilha_servidor.go

{{quiz:c4-trap-1}}

## incidente_conexoes.log

{{quiz:c4-incident-1}}

# Extra: no ar de verdade

- `ListenAndServe` bloqueia.
- HTTP/2 vem junto no TLS.
- A biblioteca padrão costuma bastar.

## ideia.md

```md
# Extra: no ar de verdade
- `ListenAndServe` abre a porta e só retorna com erro.
- Com TLS, o servidor negocia HTTP/2 sem código a mais; o handler não muda.
- Com o roteamento do Go 1.22, um serviço comum dispensa framework.
- Um framework ainda ajuda em casos como geração de documentação da API.
- Veja "net/http" em pkg.go.dev.
```

## servir.go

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
12 = "Porta 0 em loopback: o sistema escolhe uma livre."
19 = "Só retorna com erro; depois de `Close`, é `http.ErrServerClosed`."
```

## protocolo.go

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
15 = "TLS de teste, só no loopback."
12 = "A versão do protocolo que chegou."
```
