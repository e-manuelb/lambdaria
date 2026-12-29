+++
title = "Cache HTTP"
npc = "Leiturista Severino Ponteiro"
hello = [
  "Leio o medidor e anoto a hora. Até a próxima ronda, a leitura vale.",
  "Venceu? Pergunto ao medidor se mudou. Não copio o painel inteiro de novo.",
]
after = "Leitura pública vai para o quadro geral. A de cada casa fica com o dono."

[techniques.private-or-no-store]
name = "Private ou no-store"
desc = "Resposta com dado de usuário leva private ou no-store, para a CDN compartilhada nunca guardá-la."

[techniques.version-etag]
name = "ETag da versão da linha"
desc = "ETag tirada da versão da linha: igual em toda instância, e o 304 sai sem montar o corpo (em Spring, @Version e checkNotModified)."

[techniques.vary-header]
name = "Vary no que muda"
desc = "Se a resposta muda por Origin ou Accept-Encoding, o Vary põe esse cabeçalho na chave da CDN; nunca Vary: Cookie."
+++

# Fresca, velha e o 304

- Fresca (idade < max-age): o cache responde sem falar com a origem. O max-age é o atraso máximo que aceito ver.
- Velha: o cache manda a ETag em If-None-Match. Casou, 304 sem corpo e o prazo renova; não casou, 200 com o corpo novo.
- O 304 poupa o corpo, não a ida e volta. Só o max-age poupa a viagem.
- no-cache guarda e revalida a cada uso; no-store não guarda. Sempre declaro o Cache-Control.

## ideia.md

```md
# Rótulo de validade na resposta
- Na resposta **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto), o **Cache-Control** é a data no leite. `max-age=60`: por 60 s a cópia está **fresca** e ninguém pergunta à origem.
- Passou do prazo, a cópia está **velha**: o cache revalida com `If-None-Match` e a **ETag** (Entity Tag, Etiqueta da Entidade). Casou, volta **304** sem corpo. Não casou, volta 200 com o corpo novo.
- **O 304 poupa o corpo, não o RTT** (Round-Trip Time, Tempo de Ida e Volta). Só o max-age poupa a viagem.
- **no-cache** guarda, mas revalida a cada uso. **no-store** não guarda.
```

```notes
2 = "Sem prazo declarado, o cache usa uma heurística: uma fração da idade desde o Last-Modified."
3 = "Last-Modified e If-Modified-Since fazem o mesmo com data de 1 s de resolução. Com os dois, a ETag manda."
```

```panel
kind = "table"
title = "Três jeitos de atender"
header = ["Situação", "Quem responde", "Corpo", "Viagem"]
rows = [
  ["fresca", "o cache", "0", "nenhuma"],
  ["velha e igual", "304", "0", "1 RTT"],
  ["velha e mudou", "200", "inteiro", "1 RTT"],
]
```

## Revalida.java

```java
public class Revalida {
    static int versao = 7; // @Version da linha
    static String etagGuardada; // no navegador
    static long frescaAte = -1; // max-age=60

    static String origem(String ifNoneMatch) {
        String etag = "\"42-v" + versao + "\"";
        if (etag.equals(ifNoneMatch))
            return "304 " + etag; // sem corpo
        return "200 " + etag;     // corpo inteiro
    }

    static void get(long t) {
        System.out.printf("t=%3ds  ", t);
        if (t < frescaAte) {
            System.out.println("fresca, usa "
                + etagGuardada);
            return;
        }
        String pedido = etagGuardada == null
            ? "GET"
            : "If-None-Match: " + etagGuardada;
        String r = origem(etagGuardada);
        etagGuardada = r.substring(4);
        frescaAte = t + 60; // 200 e 304 renovam
        System.out.println(pedido + " -> " + r);
    }

    public static void main(String[] args) {
        get(0);
        get(30);
        get(90);
        versao = 8; // preço muda na origem
        get(120);   // ainda fresca: preço velho
        get(160);
    }
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresca, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresca, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
25 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
34 = "O preço mudou aos 120 s, mas a cópia está fresca: ninguém pergunta. max-age = atraso máximo."
```

```python name=revalida.py
versao = 7  # a coluna de versão da linha
etag_guardado = None  # no navegador
fresco_ate = -1  # max-age=60


def origem(if_none_match: str | None) -> tuple[int, str]:
    etag = f'"42-v{versao}"'
    if etag == if_none_match:
        return 304, etag  # sem corpo
    return 200, etag  # corpo inteiro


def get(t: int) -> None:
    global etag_guardado, fresco_ate
    print(f"t={t:3}s  ", end="")
    if t < fresco_ate:
        print(f"fresco, usa {etag_guardado}")
        return
    pedido = (
        f"If-None-Match: {etag_guardado}" if etag_guardado else "GET"
    )
    status, etag_guardado = origem(etag_guardado)
    fresco_ate = t + 60  # 200 e 304 renovam
    print(f"{pedido} -> {status} {etag_guardado}")


get(0)
get(30)
get(90)
versao = 8  # preço muda na origem
get(120)  # ainda fresco: preço velho
get(160)
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresco, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresco, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
23 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
30 = "O preço mudou aos 120 s, mas a cópia está fresca: ninguém pergunta. max-age = atraso máximo."
```

```go name=revalida.go
package main

import "fmt"

var (
	versao       = 7    // coluna de versao da linha
	etagGuardada string // no navegador
	frescaAte    = -1   // max-age=60
)

func origem(ifNoneMatch string) (int, string) {
	etag := fmt.Sprintf(`"42-v%d"`, versao)
	if etag == ifNoneMatch {
		return 304, etag // sem corpo
	}
	return 200, etag // corpo inteiro
}

func buscar(t int) {
	fmt.Printf("t=%3ds  ", t)
	if t < frescaAte {
		fmt.Println("fresca, usa", etagGuardada)
		return
	}
	pedido := "GET"
	if etagGuardada != "" {
		pedido = "If-None-Match: " + etagGuardada
	}
	status, etag := origem(etagGuardada)
	etagGuardada = etag
	frescaAte = t + 60 // 200 e 304 renovam
	fmt.Println(pedido, "->", status, etag)
}

func main() {
	buscar(0)
	buscar(30)
	buscar(90)
	versao = 8  // preco muda na origem
	buscar(120) // ainda fresca: preco velho
	buscar(160)
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresca, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresca, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
31 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
39 = "O preço mudou aos 120 s, mas a cópia está fresca: ninguém pergunta. max-age = atraso máximo."
```

```typescript name=revalida.ts
let versao = 7; // coluna de versão da linha
let etagGuardada: string | undefined; // no navegador
let frescaAte = -1; // max-age=60

function origem(ifNoneMatch?: string): { status: number; etag: string } {
  const etag = `"42-v${versao}"`;
  if (etag === ifNoneMatch) return { status: 304, etag }; // sem corpo
  return { status: 200, etag }; // corpo inteiro
}

function buscar(t: number): void {
  const hora = `t=${String(t).padStart(3)}s  `;
  if (t < frescaAte) {
    console.log(`${hora}fresca, usa ${etagGuardada}`);
    return;
  }
  const pedido = etagGuardada ? `If-None-Match: ${etagGuardada}` : "GET";
  const { status, etag } = origem(etagGuardada);
  etagGuardada = etag;
  frescaAte = t + 60; // 200 e 304 renovam
  console.log(`${hora}${pedido} -> ${status} ${etag}`);
}

buscar(0);
buscar(30);
buscar(90);
versao = 8; // preço muda na origem
buscar(120); // ainda fresca: preço velho
buscar(160);
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresca, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresca, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
20 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
28 = "O preço mudou aos 120 s, mas a cópia está fresca: ninguém pergunta. max-age = atraso máximo."
```

```kotlin name=revalida.kt
var versao = 7 // @Version da linha
var etagGuardada: String? = null // no navegador
var frescaAte = -1 // max-age=60

fun origem(ifNoneMatch: String?): Pair<Int, String> {
    val etag = "\"42-v$versao\""
    // 304 não leva corpo; 200 leva o corpo inteiro
    return (if (etag == ifNoneMatch) 304 else 200) to etag
}

fun buscar(t: Int) {
    print("t=%3ds  ".format(t))
    if (t < frescaAte) return println("fresca, usa $etagGuardada")
    val pedido =
        etagGuardada?.let { "If-None-Match: $it" } ?: "GET"
    val (status, etag) = origem(etagGuardada)
    etagGuardada = etag
    frescaAte = t + 60 // 200 e 304 renovam
    println("$pedido -> $status $etag")
}

fun main() {
    buscar(0)
    buscar(30)
    buscar(90)
    versao = 8 // preço muda na origem
    buscar(120) // ainda fresca: preço velho
    buscar(160)
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresca, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresca, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
18 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
26 = "O preço mudou aos 120 s, mas a cópia está fresca: ninguém pergunta. max-age = atraso máximo."
```

```cpp name=revalida.cpp
#include <print>
#include <string>
#include <utility>

int versao = 7;         // coluna de versao da linha
std::string etag_salva; // no navegador
int fresca_ate = -1;    // max-age=60

std::pair<int, std::string> origem(const std::string& if_none_match) {
    std::string etag = "\"42-v" + std::to_string(versao) + "\"";
    if (etag == if_none_match) {
        return {304, etag}; // sem corpo
    }
    return {200, etag}; // corpo inteiro
}

void buscar(int t) {
    std::print("t={:3}s  ", t);
    if (t < fresca_ate) {
        std::println("fresca, usa {}", etag_salva);
        return;
    }
    std::string pedido = etag_salva.empty() ? "GET" : "If-None-Match: " + etag_salva;
    auto [status, etag] = origem(etag_salva);
    etag_salva = etag;
    fresca_ate = t + 60; // 200 e 304 renovam
    std::println("{} -> {} {}", pedido, status, etag);
}

int main() {
    buscar(0);
    buscar(30);
    buscar(90);
    versao = 8;  // o preco muda na origem
    buscar(120); // ainda fresca: preco antigo
    buscar(160);
}
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresca, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresca, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
26 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
34 = "O preço mudou em 120 s, mas a cópia está fresca: ninguém pergunta. max-age = atraso máximo."
```

```ruby name=revalida.rb
class Origem
  attr_accessor :versao # o lock_version da linha

  def initialize(versao)
    @versao = versao
  end

  def responder(if_none_match)
    etag = %("42-v#{versao}")
    return [304, etag] if if_none_match == etag # sem corpo

    [200, etag] # corpo inteiro
  end
end

class Navegador
  def initialize(origem)
    @origem = origem
    @etag = nil
    @fresca_ate = -1 # max-age=60
  end

  def get(agora)
    marca = "t=#{agora.to_s.rjust(3)}s  "
    return puts "#{marca}fresca, usa #{@etag}" if agora < @fresca_ate

    pedido = @etag ? "If-None-Match: #{@etag}" : "GET"
    status, @etag = @origem.responder(@etag)
    @fresca_ate = agora + 60 # 200 e 304 renovam
    puts "#{marca}#{pedido} -> #{status} #{@etag}"
  end
end

origem = Origem.new(7)
navegador = Navegador.new(origem)
[0, 30, 90].each { navegador.get(it) }
origem.versao = 8 # preço muda na origem
navegador.get(120) # ainda fresca: preço velho
navegador.get(160)
```

```output
t=  0s  GET -> 200 "42-v7"
t= 30s  fresca, usa "42-v7"
t= 90s  If-None-Match: "42-v7" -> 304 "42-v7"
t=120s  fresca, usa "42-v7"
t=160s  If-None-Match: "42-v7" -> 200 "42-v8"
```

```notes
29 = "O 304 também renova o prazo: a cópia ganha mais 60 s sem baixar nada."
37 = "O preço mudou aos 120 s, mas a cópia está fresca: ninguém pergunta. max-age é o atraso máximo."
```

## incidente-catalogo.log

{{quiz:c1-incident-1}}

# Quem pode guardar: navegador ou CDN

- Cache compartilhado atende muita gente: resposta com dado de usuário vai com private ou no-store.
- A RFC só protege a requisição com Authorization. Sessão por cookie não tem essa proteção, e é onde vaza.
- s-maxage dá à CDN um prazo maior que o do navegador. Se a resposta muda por Origin, o Vary entra na chave.
- No Spring, cada rota declara a política com CacheControl.

## ideia.md

```md
# Quem guarda a resposta da sua API?
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) fala com um navegador, que atende uma pessoa, ou com uma **CDN** (Content Delivery Network, Rede de Distribuição de Conteúdo), que atende muita gente.
- `private`: só o navegador guarda. `public`: qualquer um. `s-maxage`: prazo só do compartilhado.
- A **RFC** (Request for Comments, Pedido de Comentários) 9111 só protege sozinha a requisição com `Authorization`. Sessão por **cookie** não tem proteção.
- A chave do cache é a **URL** (Uniform Resource Locator, Localizador Uniforme de Recursos) mais os cabeçalhos do **Vary**.
- **Purge** tira algo da CDN antes do prazo.
```

```notes
3 = "O s-maxage vale para todo cache compartilhado, não só para a CDN (ver extra)."
```

```panel
kind = "table"
title = "Que política vai em cada rota"
header = ["Rota", "Cache-Control", "Por quê"]
rows = [
  ["catálogo", "`public, max-age=60, s-maxage=300`", "igual para todos; a CDN segura mais"],
  ["/me/pedidos", "`private, no-cache`", "dado do usuário logado"],
  ["extrato", "`no-store`", "sensível, não vai para o disco"],
  ["index.html", "`no-cache` + ETag", "sempre revalida; aponta para o deploy novo"],
  ["app.3f9a1c.js", "`public, max-age=31536000, immutable`", "o hash no nome muda a cada build"],
]
```

## Politicas.java

```java
import static java.time.Duration.*;
import org.springframework.http.CacheControl;

public class Politicas {
    static void rota(String nome, CacheControl c) {
        System.out.println(nome + "  "
            + c.getHeaderValue());
    }

    public static void main(String[] args) {
        rota("catalogo", CacheControl
            .maxAge(ofSeconds(60)).cachePublic()
            .sMaxAge(ofSeconds(300))
            .staleWhileRevalidate(ofSeconds(30)));
        rota("pedidos ", CacheControl
            .noCache().cachePrivate());
        rota("extrato ", CacheControl.noStore());
        rota("app.js  ", CacheControl
            .maxAge(ofDays(365)).cachePublic()
            .immutable());
    }
}
```

```output
catalogo  max-age=60, public, s-maxage=300, stale-while-revalidate=30
pedidos   no-cache, private
extrato   no-store
app.js    max-age=31536000, public, immutable
```

```notes
14 = "Pode servir a cópia velha por mais 30 s enquanto revalida em segundo plano (RFC 5861)."
20 = "Só com hash no nome do arquivo: o navegador nem revalida."
```

```python name=politicas.py
from fastapi import Depends, FastAPI, Response
from fastapi.testclient import TestClient

app = FastAPI()


def cache_control(valor: str):
    def por_cabecalho(response: Response) -> None:
        response.headers["Cache-Control"] = valor

    return [Depends(por_cabecalho)]


CATALOGO = "public, max-age=60, s-maxage=300, stale-while-revalidate=30"
ARQUIVO = "public, max-age=31536000, immutable"


@app.get("/catalogo", dependencies=cache_control(CATALOGO))
def catalogo() -> list:
    return []


@app.get("/pedidos", dependencies=cache_control("private, no-cache"))
def pedidos() -> list:
    return []


@app.get("/extrato", dependencies=cache_control("no-store"))
def extrato() -> list:
    return []


@app.get("/app.3f9a1c.js", dependencies=cache_control(ARQUIVO))
def arquivo() -> str:
    return ""


client = TestClient(app)
for path in ("/catalogo", "/pedidos", "/extrato", "/app.3f9a1c.js"):
    print(f"{path:16}{client.get(path).headers['cache-control']}")
```

```output
/catalogo       public, max-age=60, s-maxage=300, stale-while-revalidate=30
/pedidos        private, no-cache
/extrato        no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
14 = "stale-while-revalidate: pode servir a cópia velha por mais 30 s enquanto revalida em segundo plano (RFC 5861)."
15 = "Só com hash no nome do arquivo: o navegador nem revalida."
```

```go name=politicas.go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

// cada rota declara a propria politica
func comCache(politica string) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Cache-Control", politica)
	}
}

func main() {
	mux := http.NewServeMux()
	mux.Handle("GET /catalogo", comCache(
		"public, max-age=60, s-maxage=300, stale-while-revalidate=30"))
	mux.Handle("GET /pedidos", comCache("private, no-cache"))
	mux.Handle("GET /extrato", comCache("no-store"))
	mux.Handle("GET /app.3f9a1c.js", comCache(
		"public, max-age=31536000, immutable"))

	for _, caminho := range []string{
		"/catalogo", "/pedidos", "/extrato", "/app.3f9a1c.js",
	} {
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, httptest.NewRequest("GET", caminho, nil))
		fmt.Printf("%-16s%s\n", caminho, rec.Header().Get("Cache-Control"))
	}
}
```

```output
/catalogo       public, max-age=60, s-maxage=300, stale-while-revalidate=30
/pedidos        private, no-cache
/extrato        no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
19 = "stale-while-revalidate: pode servir a cópia velha por mais 30 s enquanto revalida em segundo plano (RFC 5861)."
23 = "Só com hash no nome do arquivo: o navegador nem revalida."
```

```typescript name=politicas.ts
import Fastify from "fastify";

const app = Fastify();

// cada rota declara a própria política
function rota(caminho: string, politica: string): void {
  app.get(caminho, async (_request, reply) => {
    reply.header("cache-control", politica);
    return "ok";
  });
}

rota("/catalogo", "public, max-age=60, s-maxage=300, stale-while-revalidate=30");
rota("/pedidos", "private, no-cache");
rota("/extrato", "no-store");
rota("/app.3f9a1c.js", "public, max-age=31536000, immutable");

for (const caminho of ["/catalogo", "/pedidos", "/extrato", "/app.3f9a1c.js"]) {
  const resposta = await app.inject({ url: caminho });
  console.log(caminho.padEnd(16) + resposta.headers["cache-control"]);
}
```

```output
/catalogo       public, max-age=60, s-maxage=300, stale-while-revalidate=30
/pedidos        private, no-cache
/extrato        no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
13 = "stale-while-revalidate: pode servir a cópia velha por mais 30 s enquanto revalida em segundo plano (RFC 5861)."
16 = "Só com hash no nome do arquivo: o navegador nem revalida."
```

```kotlin name=politicas.kt
import io.ktor.client.request.*
import io.ktor.http.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*

val publico = CacheControl.Visibility.Public
val politicas = mapOf(
    "catalogo" to listOf(
        CacheControl.MaxAge(60, proxyMaxAgeSeconds = 300,
            visibility = publico),
    ),
    "pedidos" to listOf(
        CacheControl.NoCache(CacheControl.Visibility.Private),
    ),
    "extrato" to listOf(CacheControl.NoStore(null)),
)

fun main() = testApplication {
    routing {
        for ((rota, regras) in politicas) get("/$rota") {
            regras.forEach { call.response.cacheControl(it) }
            if (rota == "catalogo") call.response.header(
                HttpHeaders.CacheControl,
                "stale-while-revalidate=30")
            call.respondText("ok")
        }
        get("/app.js") { // o Ktor não tem tipo para immutable
            call.response.header(HttpHeaders.CacheControl,
                "public, max-age=31536000, immutable")
            call.respondText("ok")
        }
    }
    for (rota in politicas.keys + "app.js") {
        val resposta = client.get("/$rota")
        val valores = resposta.headers.getAll("Cache-Control")
        println("${rota.padEnd(11)}${valores?.joinToString()}")
    }
}
```

```output
catalogo   max-age=60, s-maxage=300, public, stale-while-revalidate=30
pedidos    no-cache, private
extrato    no-store
app.js     public, max-age=31536000, immutable
```

```notes
25 = "stale-while-revalidate: pode servir a cópia velha por mais 30 s enquanto revalida em segundo plano (RFC 5861)."
30 = "Só com hash no nome do arquivo: o navegador nem revalida."
```

```cpp name=politicas.cpp
#include "httplib.h"
#include <print>
#include <string>
#include <thread>

// cada rota declara a sua politica
httplib::Server::Handler guarda(const std::string& politica) {
    return [politica](const httplib::Request&, httplib::Response& resposta) {
        resposta.set_header("Cache-Control", politica);
        resposta.set_content("ok", "text/plain");
    };
}

int main() {
    httplib::Server servidor;
    servidor.Get("/catalog", guarda("public, max-age=60, s-maxage=300, stale-while-revalidate=30"));
    servidor.Get("/orders", guarda("private, no-cache"));
    servidor.Get("/statement", guarda("no-store"));
    servidor.Get("/app.3f9a1c.js", guarda("public, max-age=31536000, immutable"));
    const int porta = servidor.bind_to_any_port("127.0.0.1");
    std::jthread servindo([&servidor] { servidor.listen_after_bind(); });
    servidor.wait_until_ready();

    httplib::Client cliente("127.0.0.1", porta);
    for (const std::string rota : {"/catalog", "/orders", "/statement", "/app.3f9a1c.js"}) {
        if (auto resposta = cliente.Get(rota)) {
            std::println("{:16}{}", rota, resposta->get_header_value("Cache-Control"));
        }
    }
    servidor.stop();
}
```

```output
/catalog        public, max-age=60, s-maxage=300, stale-while-revalidate=30
/orders         private, no-cache
/statement      no-store
/app.3f9a1c.js  public, max-age=31536000, immutable
```

```notes
17 = "no-cache guarda a cópia, mas pergunta antes de usar; no-store não guarda nada."
19 = "O hash no nome do arquivo muda quando o conteúdo muda, então esta URL pode ficar um ano."
```

```ruby name=politicas.rb
require "action_controller"
require "rack/mock"

class PoliticasController < ActionController::Base
  def catalogo
    expires_in 60, public: true, "s-maxage": 300,
                   stale_while_revalidate: 30
    head :ok
  end

  def pedidos
    expires_now # sozinho, escreve só no-cache
    response.cache_control[:extras] = ["private"]
    head :ok
  end

  def extrato
    no_store
    head :ok
  end

  def app_js
    expires_in 365.days, public: true, immutable: true
    head :ok
  end
end

%i[catalogo pedidos extrato app_js].each do |rota|
  app = Rack::MockRequest.new(PoliticasController.action(rota))
  puts "#{rota.to_s.ljust(9)} #{app.get("/")["cache-control"]}"
end
```

```output
catalogo  max-age=60, public, stale-while-revalidate=30, s-maxage=300
pedidos   no-cache, private
extrato   no-store
app_js    max-age=31536000, public, immutable
```

```notes
7 = "Pode servir a cópia velha por mais 30 s enquanto revalida em segundo plano (RFC 5861)."
23 = "Só com hash no nome do arquivo: o navegador nem revalida."
```

## incidente-cdn.log

{{quiz:c2-incident-1}}

# ETag no Spring sem enganar ninguém

- A ETag barata vem do @Version da linha: o checkNotModified compara e responde 304 antes de serializar o corpo.
- O ShallowEtagHeaderFilter faz hash do corpo pronto: poupa banda, não banco nem CPU.
- A ETag sai igual em qualquer carga e instância: nada de hashCode de identidade.
- O Spring Security põe no-store em toda resposta sem Cache-Control próprio: a rota pública declara o seu.

## ideia.md

```md
# Três jeitos de gerar a ETag
- **@Version** da linha (**JPA**, Jakarta Persistence API, API de Persistência Jakarta): barata. O `checkNotModified` responde 304 antes de montar o corpo.
- **ShallowEtagHeaderFilter**: hash do corpo pronto. Poupa banda, não banco nem **CPU** (Central Processing Unit, Unidade Central de Processamento).
- **hashCode()** da entidade: hash de identidade, nunca casa.
- A ETag tem de sair igual em qualquer instância.
- O **Spring Security** escreve `no-cache, no-store` em toda resposta que sai sem Cache-Control próprio. Se o controller declara um, ele respeita.
```

```notes
2 = "O 304 tem de repetir o Cache-Control do 200 (RFC 9110, 15.4.5). Para não ir ao banco, busque só a versão."
```

```panel
kind = "table"
title = "O que cada ETag poupa no 304"
header = ["ETag de onde", "Poupa", "Armadilha"]
rows = [
  ["`hashCode()` da entidade", "nada", "nunca casa"],
  ["ShallowEtagHeaderFilter", "só banda", "roda o controller inteiro"],
  ["@Version + checkNotModified", "banda e serialização", "nenhuma"],
]
```

```panel
kind = "list"
title = "O controller em 4 passos"
items = [
  "A ETag vem da versão: `\"42-v7\"`.",
  "`req.checkNotModified(etag)` compara com o If-None-Match.",
  "Casou: `status(NOT_MODIFIED).cacheControl(cache).build()`.",
  "Não casou: `ok().cacheControl(cache).eTag(etag).body(p)`.",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-security.log

{{quiz:c3-incident-1}}

# ETag no FastAPI sem enganar ninguém {track=python}

- O ETag barato vem da coluna de versão da linha: compare o If-None-Match e responda 304 antes de carregar e serializar o corpo.
- Um middleware que faz o hash do corpo pronto poupa banda, não banco nem CPU.
- O ETag precisa sair igual em todo processo e instância: ele vem de dado gravado.
- O FastAPI não põe Cache-Control sozinho: cada rota declara sua política.

## ideia.md

```md
# Dois jeitos de gerar o ETag
- **Coluna de versão** (`version_id_col` do SQLAlchemy): cada UPDATE que o ORM grava no flush de um objeto alterado a incrementa. Leia, compare, responda **304**.
- **Hash do corpo** num middleware: a rota roda inteira, depois o hash decide. Poupa só banda.
- O ETag vai entre aspas, e o cliente o devolve exatamente como recebeu.
```

```notes
2 = "O 304 deve repetir o Cache-Control do 200 (RFC 9110, 15.4.5)."
```

```panel
kind = "table"
title = "O que cada ETag poupa no 304"
header = ["ETag de onde", "Poupa"]
rows = [
  ["hash do corpo pronto", "só banda"],
  ["coluna de versão", "carga, serialização e banda"],
]
```

## rota_etag.py

```python
from fastapi import FastAPI, Request, Response
from fastapi.testclient import TestClient

app = FastAPI()
PRODUTO = {"version": 7, "nome": "Cafeteira"}
cargas = 0


@app.get("/catalogo/42")
def produto(request: Request, response: Response):
    global cargas
    etag = f'"42-v{PRODUTO["version"]}"'
    headers = {"ETag": etag, "Cache-Control": "public, max-age=60"}
    if request.headers.get("if-none-match") == etag:
        return Response(status_code=304, headers=headers)
    cargas += 1  # a carga cara
    response.headers.update(headers)
    return PRODUTO


client = TestClient(app)
primeira = client.get("/catalogo/42")
etag = primeira.headers["etag"]
print(primeira.status_code, etag, f"cargas={cargas}")
de_novo = client.get("/catalogo/42", headers={"If-None-Match": etag})
print(de_novo.status_code, f"corpo={len(de_novo.content)} bytes", f"cargas={cargas}")
```

```output
200 "42-v7" cargas=1
304 corpo=0 bytes cargas=1
```

```notes
14 = "A comparação vem antes da carga cara: é aí que se poupa trabalho."
15 = "O 304 leva o mesmo ETag e Cache-Control, sem corpo."
```

## armadilha.py

{{quiz:c3-trap-2}}

## incidente-cdn-zero.log

{{quiz:c3-incident-2}}

# ETag no net/http sem enganar ninguém {track=go}

- A ETag barata vem da coluna de versão da linha: compare o If-None-Match e responda 304 antes de carregar e serializar o corpo.
- Um wrapper que tira o hash do corpo pronto poupa banda, não banco nem CPU.
- A ETag tem que sair igual em todo processo e instância: ela vem do dado guardado.
- O net/http não põe Cache-Control sozinho: cada rota declara a sua política.

## ideia.md

```md
# Dois lugares de onde tirar a ETag
- **Coluna de versão**: cada UPDATE soma 1 nela. Leia, compare, responda **304**.
- **Hash do corpo**: o handler escreve num buffer e o `sha256` decide depois. O trabalho todo já foi feito.
- A ETag é um texto entre aspas: monte com as aspas e compare como ela chega.
- O **http.ServeContent** lê o If-None-Match sozinho depois que o handler define a ETag.
```

```notes
2 = "O 304 deve repetir o Cache-Control do 200 (RFC 9110, 15.4.5)."
```

```panel
kind = "table"
title = "O que o 304 poupa com cada ETag"
header = ["Tirada de", "Poupa"]
rows = [
  ["coluna de versão", "carga, serialização, banda"],
  ["hash do corpo", "só a banda"],
]
```

## rota_etag.go

```go
package main

import (
	"fmt"
	"net/http"
	"net/http/httptest"
)

type produto struct {
	versao int
	nome   string
}

var (
	linha  = produto{7, "Cafeteira"}
	cargas int
)

func mostrar(w http.ResponseWriter, r *http.Request) {
	etag := fmt.Sprintf(`"42-v%d"`, linha.versao)
	w.Header().Set("ETag", etag)
	w.Header().Set("Cache-Control", "public, max-age=60")
	if r.Header.Get("If-None-Match") == etag {
		w.WriteHeader(http.StatusNotModified)
		return
	}
	cargas++ // a carga cara
	fmt.Fprintf(w, `{"nome":%q}`, linha.nome)
}

func buscar(etag string) *httptest.ResponseRecorder {
	r := httptest.NewRequest("GET", "/catalogo/42", nil)
	r.Header.Set("If-None-Match", etag)
	rec := httptest.NewRecorder()
	mostrar(rec, r)
	return rec
}

func main() {
	primeira := buscar("")
	etag := primeira.Header().Get("ETag")
	fmt.Println(primeira.Code, etag, "cargas =", cargas)
	outra := buscar(etag)
	fmt.Println(outra.Code, "corpo =", outra.Body.Len(), "bytes, cargas =", cargas)
}
```

```output
200 "42-v7" cargas = 1
304 corpo = 0 bytes, cargas = 1
```

```notes
23 = "A comparação vem antes da carga cara: é aí que o trabalho é poupado."
24 = "O 304 sai com a ETag e o Cache-Control definidos acima, e sem corpo."
```

## armadilha.go

{{quiz:c3-trap-3}}

## incidente-estoque-csv.log

{{quiz:c3-incident-3}}

# ETag no Fastify sem enganar ninguém {track=js-ts}

- A ETag barata vem da coluna de versão da linha: compare o If-None-Match e responda 304 antes de carregar e serializar o corpo.
- Um hook que faz o hash do corpo pronto poupa banda, não banco nem CPU.
- A ETag precisa sair igual em todo processo e instância: ela vem de dado gravado.
- O Fastify não põe Cache-Control sozinho: cada rota declara a sua política.

## ideia.md

```md
# Dois jeitos de gerar a ETag
- **Coluna de versão**: leia só a versão, compare com o If-None-Match e responda **304**.
- **Hash do corpo** num hook onSend: o handler roda inteiro, depois o hash decide. Poupa só banda.
- A ETag vai entre aspas, e o cliente a devolve exatamente como recebeu.
```

```notes
2 = "O 304 deve repetir o Cache-Control do 200 (RFC 9110, 15.4.5)."
```

## rota-etag.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
const produto = { nome: "cafeteira", preco: "89.90", versao: 7 };

app.get("/produtos/42", async (request, reply) => {
  const etag = `"42-v${produto.versao}"`;
  reply.header("cache-control", "no-cache").header("etag", etag);
  if (request.headers["if-none-match"] === etag) {
    return reply.code(304).send(); // nem monta o corpo
  }
  return { nome: produto.nome, preco: produto.preco };
});

async function buscar(etag?: string): Promise<string> {
  const resposta = await app.inject({
    url: "/produtos/42",
    headers: etag ? { "if-none-match": etag } : {},
  });
  const recebida = String(resposta.headers.etag);
  console.log(`${resposta.statusCode} ${recebida} corpo=${resposta.body.length}`);
  return recebida;
}

const primeira = await buscar();
await buscar(primeira);
produto.preco = "94.90";
produto.versao++; // o preço mudou: a versão muda junto
await buscar(primeira);
```

```output
200 "42-v7" corpo=36
304 "42-v7" corpo=0
200 "42-v8" corpo=36
```

```notes
9 = "A comparação vem antes de montar o corpo: é aí que se poupa trabalho."
10 = "O 304 leva a ETag e o Cache-Control definidos acima, sem corpo."
```

## armadilha.ts

{{quiz:c3-trap-4}}

## incidente-preco-antigo.log

{{quiz:c3-incident-4}}

# ETag no Ktor sem enganar ninguém {track=kotlin}

- A ETag barata vem da coluna de versão da linha: compare o If-None-Match antes da carga cara e responda 304.
- A ETag precisa mudar sempre que a resposta muda, e sair igual em todo processo: um hashCode de identidade não serve. Uma data class só põe no hash as propriedades do construtor.
- Aqui a comparação é escrita à mão no handler. Um hash do corpo já pronto pouparia só banda.
- O 304 leva a ETag e o Cache-Control da rota, sem corpo.

## ideia.md

```md
# De onde vem a ETag
- **Coluna de versão**: leia só a versão, compare com o If-None-Match e responda **304**.
- **Hash do corpo**: a resposta é montada inteira antes de decidir. Poupa só banda.
- A ETag vai entre aspas, e o cliente a devolve exatamente como recebeu.
```

```notes
2 = "O 304 deve repetir o Cache-Control do 200 (RFC 9110, 15.4.5)."
```

## rotaEtag.kt

```kotlin
import io.ktor.client.request.*
import io.ktor.client.statement.*
import io.ktor.http.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import io.ktor.server.testing.*

data class Produto(val versao: Int, val nome: String)

val produto = Produto(7, "Cafeteira")
var cargas = 0

fun main() = testApplication {
    routing {
        get("/catalogo/42") {
            val etag = "\"42-v${produto.versao}\""
            call.response.header(HttpHeaders.ETag, etag)
            call.response.cacheControl(CacheControl.MaxAge(60))
            val enviada =
                call.request.headers[HttpHeaders.IfNoneMatch]
            if (enviada == etag) {
                call.respond(HttpStatusCode.NotModified)
                return@get
            }
            cargas++ // a carga cara
            call.respondText(produto.nome)
        }
    }
    val primeira = client.get("/catalogo/42")
    val etag = primeira.headers[HttpHeaders.ETag]!!
    println("${primeira.status.value} $etag cargas=$cargas")
    val repetida = client.get("/catalogo/42") {
        header(HttpHeaders.IfNoneMatch, etag)
    }
    val tamanho = repetida.bodyAsText().length
    println("${repetida.status.value} corpo=$tamanho cargas=$cargas")
}
```

```output
200 "42-v7" cargas=1
304 corpo=0 cargas=1
```

```notes
21 = "A comparação vem antes da carga cara: é aí que se poupa trabalho."
```

## armadilha.kt

{{quiz:c3-trap-5}}

## incidente-formato.log

{{quiz:c3-incident-5}}

# ETag com httplib sem enganar ninguém {track=c-cpp}

- O ETag barato vem da coluna de versão da linha: compare o If-None-Match antes da carga cara e responda 304.
- O ETag tem de mudar sempre que a resposta mudar e sair igual em todo processo. O std::hash só promete isso dentro de uma execução.
- O httplib não põe ETag nem Cache-Control no que o handler escreve: o handler define os dois.
- O 304 leva o ETag e o Cache-Control da rota, sem corpo.

## ideia.md

```md
# De onde vem o ETag
- **Coluna de versão**: leia só a versão, compare com o If-None-Match e responda **304**.
- **Hash do corpo**: a resposta inteira é montada antes de decidir. Poupa só banda.
- O ETag vai entre aspas, e o cliente o devolve exatamente como recebeu.
```

```notes
2 = "O 304 tem de repetir o Cache-Control do 200 (RFC 9110, 15.4.5)."
```

## rota_etag.cpp

```cpp
#include "httplib.h"
#include <atomic>
#include <print>
#include <string>
#include <thread>

struct Produto {
    int versao;
    std::string nome;
};

int main() {
    const Produto produto{7, "Cafeteira"};
    std::atomic<int> cargas = 0;
    httplib::Server servidor;
    servidor.Get("/catalog/42", [&](const httplib::Request& pedido, httplib::Response& resposta) {
        const std::string etag = "\"42-v" + std::to_string(produto.versao) + "\"";
        resposta.set_header("ETag", etag);
        resposta.set_header("Cache-Control", "public, max-age=60");
        if (pedido.get_header_value("If-None-Match") == etag) {
            resposta.status = 304;
            return;
        }
        ++cargas; // a carga cara
        resposta.set_content(produto.nome, "text/plain");
    });
    const int porta = servidor.bind_to_any_port("127.0.0.1");
    std::jthread servindo([&servidor] { servidor.listen_after_bind(); });
    servidor.wait_until_ready();

    httplib::Client cliente("127.0.0.1", porta);
    auto primeira = cliente.Get("/catalog/42");
    if (!primeira) {
        return 1;
    }
    const std::string etag = primeira->get_header_value("ETag");
    std::println("{} {} cargas={}", primeira->status, etag, cargas.load());
    if (auto outra = cliente.Get("/catalog/42", httplib::Headers{{"If-None-Match", etag}})) {
        std::println("{} corpo={} cargas={}", outra->status, outra->body.size(), cargas.load());
    }
    servidor.stop();
}
```

```output
200 "42-v7" cargas=1
304 corpo=0 cargas=1
```

```notes
20 = "A comparação vem antes da carga cara: é aí que se poupa trabalho."
27 = "Uma porta local livre; o servidor roda em outra thread e o cliente o chama."
```

## armadilha.cpp

{{quiz:c3-trap-6}}

## incidente-app.log

{{quiz:c3-incident-6}}

# ETag no Rails sem enganar ninguém {track=ruby}

- O stale? e o fresh_when montam o ETag do que você passa e respondem 304 antes de renderizar.
- O Rack::ETag, ligado por padrão no Rails, faz o hash do corpo pronto: poupa banda, não banco nem CPU.
- O ETag precisa sair igual em todo processo e instância, e mudar quando a resposta muda.
- O `hash` do próprio Ruby muda de um processo para outro: não serve de ETag.
- O padrão do Rails é `max-age=0, private, must-revalidate`: a rota pública declara a sua política.

## ideia.md

```md
# Quem monta o ETag no Rails
- **stale?** recebe um registro ou um valor, compara com o If-None-Match e, se casar, já responde **304**: o render não roda.
- **Rack::ETag** (middleware): a action roda inteira, depois o hash do corpo decide. Poupa só banda.
- Com um registro, o Rails usa a chave e o `updated_at` dele; com `lock_version`, você pode montar a tag à mão.
```

```notes
2 = "O 304 deve repetir o Cache-Control do 200 (RFC 9110, 15.4.5)."
```

```panel
kind = "table"
title = "O que cada ETag poupa no 304"
header = ["ETag de onde", "Poupa"]
rows = [
  ["Rack::ETag (hash do corpo)", "só banda"],
  ["stale? com o registro", "serialização e banda"],
  ["stale? com a versão lida sozinha", "carga, serialização e banda"],
]
```

## rota_etag.rb

```ruby
require "rails"
require "action_controller/railtie"
require "rack/test"

Produto = Struct.new(:id, :lock_version, :nome)
CAFETEIRA = Produto.new(42, 7, "Cafeteira")
CARGAS = Hash.new(0)

class App < Rails::Application
  config.eager_load = false
  config.logger = Logger.new(nil)
  config.hosts.clear
  config.secret_key_base = "x" * 64
  routes.append do
    get "/catalogo/42" => "catalogo#show"
    get "/catalogo/42/hash" => "catalogo#sem_checar"
  end
end

class CatalogoController < ActionController::API
  def show
    expires_in 60, public: true
    etag = "42-v#{CAFETEIRA.lock_version}"
    return unless stale?(strong_etag: etag)

    render json: carregar
  end

  def sem_checar = render(json: carregar)

  private

  def carregar
    CARGAS[action_name] += 1 # a carga cara
    CAFETEIRA.to_h
  end
end

App.initialize!
cliente = Rack::Test::Session.new(Rails.application)

["/catalogo/42", "/catalogo/42/hash"].each do |caminho|
  primeira = cliente.get(caminho)
  etag = primeira.headers["etag"]
  de_novo = cliente.get(caminho, {}, "HTTP_IF_NONE_MATCH" => etag)
  acao = caminho.end_with?("hash") ? "sem_checar" : "show"
  puts caminho
  puts "  #{primeira.status} depois #{de_novo.status}, " \
       "corpo=#{de_novo.body.bytesize} bytes, cargas=#{CARGAS[acao]}"
  puts "  #{de_novo.headers["cache-control"]}"
end
```

```output
/catalogo/42
  200 depois 304, corpo=0 bytes, cargas=1
  max-age=60, public
/catalogo/42/hash
  200 depois 304, corpo=0 bytes, cargas=2
  max-age=0, private, must-revalidate
```

```notes
24 = "stale? devolve false quando o If-None-Match casa: a resposta 304 já está montada."
29 = "Sem stale?, o 304 ainda sai, pelo Rack::ETag, mas a carga cara rodou de novo."
```

## armadilha.rb

{{quiz:c3-trap-7}}

## incidente-categoria.log

{{quiz:c3-incident-7}}

# Mais fundo: o que o entrevistador cava

- Vary: Cookie dá uma cópia por usuário e derruba o acerto da CDN. A proteção é private.
- s-maxage vale para todo cache compartilhado; CDN-Cache-Control fala só com a CDN. Purge por etiqueta atualiza na hora.
- stale-if-error mantém o site no ar com a origem fora. O gzip enfraquece a ETag: If-None-Match segue dando 304, If-Match falha.

## incidente-vary.log

{{quiz:c4-incident-1}}

## cdn.md

```md
# CDN, purge e ETag fraca
- **CDN-Cache-Control** (RFC 9213): só a CDN lê, e vale mais que o Cache-Control. O `s-maxage` pega todo cache compartilhado.
- **Purge por etiqueta** (Surrogate-Key, Cache-Tag) apaga tudo o que a tem, disparado pelo mesmo evento que invalida o Redis.
- **stale-while-revalidate** tira a espera do caminho normal. **stale-if-error** serve a cópia velha com a origem fora.
- ETag **forte** promete bytes iguais. **Fraca** (`W/`) promete conteúdo equivalente.
```

```notes
3 = "Um produto aparece no detalhe, nas listagens e na busca: ninguém lista todas as URLs."
5 = "Atrás do balanceador, cada pedido pode cair noutra instância. ETag que depende da máquina (data do arquivo, hora do build) não casa no If-None-Match, e volta 200."
```

```panel
kind = "text"
title = "Navegador 1 min, CDN 10 min"
lines = [
  "`Cache-Control: max-age=60`",
  "`CDN-Cache-Control: max-age=600`",
  "`Surrogate-Key: produto-42 lista-cafeteiras`",
]
```

```panel
kind = "table"
title = "Fraca contra forte"
header = ["Comparação", "Regra", "Quem usa"]
rows = [
  ["fraca", "ignora o `W/` dos dois lados", "If-None-Match (o 304)"],
  ["forte", "as duas fortes e iguais", "If-Match (escrita condicional)"],
]
```

## incidente-gzip.log

{{quiz:c4-incident-2}}
