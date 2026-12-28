+++
title = "Desenho de APIs e OpenAPI"
npc = "Copista Hermengarda"
hello = [
  "Cuidado com a tinta, viajante. Este pergaminho é o contrato com os reinos vizinhos.",
  "Uma vírgula fora do lugar e a carroça deles quebra na estrada.",
]
after = "Contrato se escreve antes, se lê com calma e só se muda com aviso."

[techniques.cursor-tiebreaker]
name = "Cursor com desempate"
desc = "Pagine \"depois do último visto\" por (criada_em, id), não por offset: nada repete nem some quando a lista muda."

[techniques.tolerant-enum]
name = "Enum com valor padrão"
desc = "O cliente mapeia valor de enum desconhecido para um padrão (DESCONHECIDO), e o contrato avisa que a lista cresce."

[techniques.problem-details]
name = "Erro em Problem Details"
desc = "Com o status já certo, o corpo de todo erro tem um formato só: application/problem+json com um type estável, que o cliente trata em código sem ler a mensagem."
+++

# Offset ou cursor

- Offset diz "pule N": a lista muda, o cliente repete ou pula itens, e o banco relê o que pulou.
- Cursor diz "depois do último que vi": (criada_em, id) não repete, não pula e custa o mesmo.
- Sem salto para a página N: feed e exportação usam cursor; back-office pequeno pode usar offset.

## ideia.md

```md
# Offset ou cursor
Toda **API** (Application Programming Interface, Interface de Programação de Aplicações) que lista coisas pagina. A consulta em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) decide se sai certa.
- **Offset**: `LIMIT 20 OFFSET 40` diz "pule 40". O banco lê e descarta o que pulou. Entrou item no topo: o cliente relê. Saiu item: ele pula.
- **Cursor**: `WHERE (criada_em, id) < (:t, :id) ORDER BY criada_em DESC, id DESC LIMIT 20` diz "depois do último que vi".
- Com índice nessas colunas: não repete, não pula, toda página custa o mesmo. O `id` desempata o mesmo instante.
- Preço: sem salto para a página N. `Pageable` do Spring Data é offset.
```

```notes
4 = "Como no mural de recados: anotar a hora do último recado lido, não quantos li."
6 = "Cursor opaco: o cliente recebe a chave codificada e só a devolve, sem interpretar."
```

```panel
kind = "bars"
title = "Teste real: PostgreSQL 16, 1 milhão de linhas, offset 500.000"
caption = "O índice entrega em ordem, mas não sabe onde fica a posição 500.000 sem contar."
unit = "entradas do índice lidas"
items = [
  { label = "Offset", value = 500020.0, color = "erro", text = "500.020 entradas, ~36 ms" },
  { label = "Cursor", value = 20.0, color = "ok", text = "20 entradas, 0,04 ms" },
]
```

```panel
kind = "text"
track = "ruby"
title = "No Rails"
lines = [
  "`limit` com `offset` pagina por posição.",
  "Keyset: um `where` na chave de ordenação, no lugar do `offset`.",
]
```

## Paginas.java

```java
import java.util.*;

public class Paginas {
    // ids crescem com o tempo: mais novas primeiro
    static TreeSet<Integer> tabela =
        new TreeSet<>(Comparator.reverseOrder());

    static List<Integer> porOffset(int pular) {
        return tabela.stream().skip(pular)
            .limit(4).toList();
    }

    static List<Integer> porCursor(int ultimo) {
        return tabela.stream()
            .filter(id -> id < ultimo)
            .limit(4).toList();
    }

    public static void main(String[] args) {
        for (int i = 1; i <= 12; i++) tabela.add(i);
        var p1 = porOffset(0);
        System.out.println("página 1:       " + p1);
        tabela.addAll(List.of(13, 14)); // 2 novas
        System.out.println("offset 4:       "
            + porOffset(4) + "  repete 10 e 9");
        int ultimo = p1.get(p1.size() - 1);
        System.out.println("cursor id < " + ultimo
            + ": " + porCursor(ultimo));
    }
}
```

```output
página 1:       [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repete 10 e 9
cursor id < 9: [8, 7, 6, 5]
```

```notes
9 = "Remoção também desloca: sem 12 e 11 depois da página 1, o offset 4 pularia 8 e 7."
23 = "As novas empurram tudo duas posições."
```

```python name=paginas.py
# ids crescem com o tempo: mais novas primeiro
tabela: list[int] = list(range(12, 0, -1))


def por_offset(pular: int) -> list[int]:
    return tabela[pular:pular + 4]


def por_cursor(ultimo: int) -> list[int]:
    menores = (i for i in tabela if i < ultimo)
    return list(menores)[:4]


p1 = por_offset(0)
print("página 1:      ", p1)
tabela[:0] = [14, 13]  # 2 novas
print("offset 4:      ",
      por_offset(4), " repete 10 e 9")
ultimo = p1[-1]
print("cursor id <", ultimo, por_cursor(ultimo))
```

```output
página 1:       [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repete 10 e 9
cursor id < 9 [8, 7, 6, 5]
```

```notes
6 = "Apagar também desloca: sem 12 e 11 depois da página 1, o offset 4 pularia 8 e 7."
16 = "As novas empurram tudo duas posições."
```

```go name=paginas.go
package main

import (
	"fmt"
	"slices"
)

// ids crescem com o tempo: mais novas primeiro
var tabela []int

func porOffset(pular int) []int {
	resto := tabela[min(pular, len(tabela)):]
	return slices.Clone(resto[:min(4, len(resto))])
}

func porCursor(ultimo int) []int {
	var pagina []int
	for _, id := range tabela {
		if id < ultimo && len(pagina) < 4 {
			pagina = append(pagina, id)
		}
	}
	return pagina
}

func main() {
	for id := 12; id >= 1; id-- {
		tabela = append(tabela, id)
	}
	p1 := porOffset(0)
	fmt.Println("página 1:      ", p1)
	tabela = slices.Insert(tabela, 0, 14, 13) // 2 novas
	fmt.Println("offset 4:      ",
		porOffset(4), " repete 10 e 9")
	ultimo := p1[len(p1)-1]
	fmt.Println("cursor id <", ultimo, porCursor(ultimo))
}
```

```output
página 1:       [12 11 10 9]
offset 4:       [10 9 8 7]  repete 10 e 9
cursor id < 9 [8 7 6 5]
```

```notes
12 = "Apagar também desloca: sem 12 e 11 depois da página 1, o offset 4 pularia 8 e 7."
32 = "As novas empurram tudo duas posições."
```

```typescript name=paginas.ts
// ids crescem com o tempo: mais novas primeiro
let tabela: number[] = [];

function inserir(...ids: number[]) {
  tabela = [...tabela, ...ids].sort((a, b) => b - a);
}

function porOffset(pular: number): number[] {
  return tabela.slice(pular, pular + 4);
}

function porCursor(ultimo: number): number[] {
  return tabela.filter((id) => id < ultimo).slice(0, 4);
}

for (let i = 1; i <= 12; i++) inserir(i);
const p1 = porOffset(0);
console.log("página 1:      ", p1.join(", "));
inserir(13, 14); // 2 novas
console.log("offset 4:      ",
  porOffset(4).join(", "), " repete 10 e 9");
const ultimo = p1[p1.length - 1];
console.log(`cursor id < ${ultimo}:`,
  porCursor(ultimo).join(", "));
```

```output
página 1:       12, 11, 10, 9
offset 4:       10, 9, 8, 7  repete 10 e 9
cursor id < 9: 8, 7, 6, 5
```

```notes
9 = "Remoção também desloca: sem 12 e 11 depois da página 1, o offset 4 pularia 8 e 7."
19 = "As novas empurram tudo duas posições."
```

```kotlin name=paginas.kt
// ids crescem com o tempo: mais novas primeiro
val tabela = sortedSetOf<Int>(reverseOrder())

fun porOffset(pular: Int) =
    tabela.asSequence().drop(pular).take(4).toList()

fun porCursor(ultimo: Int) = tabela.asSequence()
    .filter { it < ultimo }.take(4).toList()

fun main() {
    tabela.addAll(1..12)
    val p1 = porOffset(0)
    println("página 1:       $p1")
    tabela += listOf(13, 14) // 2 novas
    println("offset 4:       ${porOffset(4)}"
        + "  repete 10 e 9")
    val ultimo = p1.last()
    println("cursor id < $ultimo: ${porCursor(ultimo)}")
}
```

```output
página 1:       [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repete 10 e 9
cursor id < 9: [8, 7, 6, 5]
```

```notes
4 = "Exclusão também desloca: sem o 12 e o 11 depois da página 1, o offset 4 pularia o 8 e o 7."
14 = "As novas empurram tudo duas posições."
```

```ruby name=paginas.rb
class Tabela
  def initialize(ids)
    @ids = []
    inserir(ids)
  end

  # ids crescem com o tempo: mais novas primeiro
  def inserir(novos)
    @ids = (@ids + novos).sort.reverse
  end

  def por_offset(pular)
    @ids.drop(pular).take(4)
  end

  def por_cursor(ultimo)
    @ids.select { it < ultimo }.take(4)
  end
end

tabela = Tabela.new((1..12).to_a)
p1 = tabela.por_offset(0)
puts "página 1:         #{p1}"
tabela.inserir([13, 14]) # 2 novas
puts "offset 4:       #{tabela.por_offset(4)}  repete 10 e 9"
ultimo = p1.last
puts "cursor id < #{ultimo}: #{tabela.por_cursor(ultimo)}"
```

```output
página 1:         [12, 11, 10, 9]
offset 4:       [10, 9, 8, 7]  repete 10 e 9
cursor id < 9: [8, 7, 6, 5]
```

```notes
13 = "A exclusão também desloca: sem 12 e 11 depois da página 1, o offset 4 pularia 8 e 7."
24 = "As novas empurram tudo duas posições."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-exportacao.log

{{quiz:c1-incident-1}}

# Erro tem formato

- Todo erro sai em Problem Details (RFC 9457, application/problem+json): type, title, status, detail e instance.
- O type é uma URI estável que o cliente trata em código; detail explica este caso; extensões como traceId são permitidas.
- No Spring, ProblemDetail e a propriedade problemdetails.enabled; stack trace, SQL e nome de tabela nunca vão no erro.

## ideia.md

```md
# Erro tem formato
Se cada endpoint **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) inventa o seu erro, o cliente não trata nenhum.
- A **RFC** (Request for Comments, Pedido de Comentários) 9457 padroniza o corpo em **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript): `application/problem+json`.
- `type` é uma **URI** (Uniform Resource Identifier, Identificador Uniforme de Recursos) estável do tipo de problema. O padrão é `about:blank`.
- `title`, `status`, `detail` e `instance` completam. Extensões como `traceId` são permitidas.
- No Spring Boot, `spring.mvc.problemdetails.enabled=true` põe também os erros do framework (405, 415, corpo ilegível) nesse formato.
- Nunca vai: stack trace, SQL, nome de tabela, que a mensagem da exceção do banco costuma trazer. Vai o `traceId`; o resto fica no log.
```

```notes
3 = "A RFC 9457 substituiu a 7807: o entrevistador aceita os dois nomes."
```

```panel
kind = "table"
header = ["Campo", "Para quem", "Exemplo"]
rows = [
  ["`type`", "código do cliente (URI estável)", "`.../cobranca-nao-encontrada`"],
  ["`title`", "resumo do tipo", "Cobrança não encontrada"],
  ["`status`", "repete o status da resposta", "`404`"],
  ["`detail`", "humano, este caso", "A cobrança 999 não existe."],
  ["`instance`", "qual ocorrência", "`/v1/cobrancas/999`"],
  ["extensão", "suporte e rastreio", "`cobrancaId`, `traceId`"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Erros no Rails"
lines = [
  "`rescue_from` transforma a exceção em Problem Details.",
  "Verbo sem rota recebe 404, não 405.",
]
```

## CobrancaNaoEncontrada.java

```java
import java.net.URI;
import org.springframework.http.HttpStatus;
import org.springframework.http.ProblemDetail;
import org.springframework.web.ErrorResponseException;

public class CobrancaNaoEncontrada
        extends ErrorResponseException {
    CobrancaNaoEncontrada(long id) {
        super(HttpStatus.NOT_FOUND, problema(id), null);
    }

    static ProblemDetail problema(long id) {
        var p = ProblemDetail.forStatusAndDetail(
            HttpStatus.NOT_FOUND,
            "A cobrança " + id + " não existe.");
        p.setType(URI.create("https://api.loja.com.br"
            + "/problemas/cobranca-nao-encontrada"));
        p.setTitle("Cobrança não encontrada");
        p.setProperty("cobrancaId", id);
        return p;
    }

    public static void main(String[] args) {
        try {
            throw new CobrancaNaoEncontrada(999);
        } catch (ErrorResponseException e) {
            var b = e.getBody();
            System.out.println(b.getType());
            System.out.println(b.getTitle());
            System.out.println(b.getStatus());
            System.out.println(b.getDetail());
            System.out.println(b.getProperties());
        }
    }
}
```

```output
https://api.loja.com.br/problemas/cobranca-nao-encontrada
Cobrança não encontrada
404
A cobrança 999 não existe.
{cobrancaId=999}
```

```notes
16 = "Estável e documentada: o cliente faz switch nela, nunca no detail."
19 = "Extensão permitida pela RFC. No Spring Boot sai no nível de cima do JSON."
```

```python name=cobranca_nao_encontrada.py
import json

from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from fastapi.testclient import TestClient

BASE = "https://api.loja.com.br/problemas/"


class CobrancaNaoEncontrada(Exception):
    def __init__(self, ident: int) -> None:
        self.ident = ident


app = FastAPI()


@app.exception_handler(CobrancaNaoEncontrada)
def problema(req: Request,
             e: CobrancaNaoEncontrada) -> JSONResponse:
    corpo = {
        "type": BASE + "cobranca-nao-encontrada",
        "title": "Cobrança não encontrada",
        "status": 404,
        "detail": f"A cobrança {e.ident} não existe.",
        "cobrancaId": e.ident,
    }
    return JSONResponse(
        corpo, status_code=404,
        media_type="application/problem+json")


@app.get("/v1/cobrancas/{ident}")
def buscar(ident: int):
    raise CobrancaNaoEncontrada(ident)


r = TestClient(app).get("/v1/cobrancas/999")
print(r.status_code, r.headers["content-type"])
print(json.dumps(r.json(), indent=2,
                 ensure_ascii=False))
```

```output
404 application/problem+json
{
  "type": "https://api.loja.com.br/problemas/cobranca-nao-encontrada",
  "title": "Cobrança não encontrada",
  "status": 404,
  "detail": "A cobrança 999 não existe.",
  "cobrancaId": 999
}
```

```notes
22 = "Estável e documentado: o cliente decide por ele, nunca pelo detail."
26 = "Uma extensão que a RFC permite: mais um campo no topo do JSON."
30 = "O HTTPException do FastAPI responde {\"detail\": ...} como application/json: Problem Details pede seu próprio handler."
```

```go name=cobranca_nao_encontrada.go
package main

import (
	"encoding/json"
	"fmt"
	"net/http"
	"net/http/httptest"
)

type problema struct {
	Type       string `json:"type"`
	Title      string `json:"title"`
	Status     int    `json:"status"`
	Detail     string `json:"detail"`
	CobrancaID int    `json:"cobrancaId"`
}

func naoEncontrada(id int) problema {
	return problema{
		Type: "https://api.loja.com.br" +
			"/problemas/cobranca-nao-encontrada",
		Title:  "Cobrança não encontrada",
		Status: http.StatusNotFound,
		Detail: fmt.Sprintf(
			"A cobrança %d não existe.", id),
		CobrancaID: id,
	}
}

func escrever(w http.ResponseWriter, p problema) {
	h := w.Header()
	h.Set("Content-Type", "application/problem+json")
	w.WriteHeader(p.Status)
	enc := json.NewEncoder(w)
	enc.SetIndent("", "  ")
	if err := enc.Encode(p); err != nil {
		fmt.Println(err)
	}
}

func main() {
	w := httptest.NewRecorder()
	escrever(w, naoEncontrada(999))
	fmt.Println(w.Code, w.Header().Get("Content-Type"))
	fmt.Print(w.Body)
}
```

```output
404 application/problem+json
{
  "type": "https://api.loja.com.br/problemas/cobranca-nao-encontrada",
  "title": "Cobrança não encontrada",
  "status": 404,
  "detail": "A cobrança 999 não existe.",
  "cobrancaId": 999
}
```

```notes
21 = "Estável e documentado: o cliente decide por ele, nunca pelo detail."
15 = "Uma extensão que a RFC permite: mais um campo no topo do JSON."
33 = "Cabeçalhos vêm antes de WriteHeader, que os envia; o que mudar depois é ignorado."
```

```typescript name=cobranca-nao-encontrada.ts
type Problema = {
  type: string;
  title: string;
  status: number;
  detail: string;
  [extensao: string]: unknown;
};

class CobrancaNaoEncontrada extends Error {
  readonly problema: Problema;
  constructor(id: number) {
    super(`cobrança ${id} não encontrada`);
    this.problema = {
      type: "https://api.loja.com.br"
        + "/problemas/cobranca-nao-encontrada",
      title: "Cobrança não encontrada",
      status: 404,
      detail: `A cobrança ${id} não existe.`,
      cobrancaId: id,
    };
  }
}

try {
  throw new CobrancaNaoEncontrada(999);
} catch (e) {
  if (!(e instanceof CobrancaNaoEncontrada)) throw e;
  const { type, title, status, detail, ...extensoes }
    = e.problema;
  console.log(type);
  console.log(title);
  console.log(status);
  console.log(detail);
  console.log(extensoes);
}
```

```output
https://api.loja.com.br/problemas/cobranca-nao-encontrada
Cobrança não encontrada
404
A cobrança 999 não existe.
{ cobrancaId: 999 }
```

```notes
14 = "Estável e documentada: o cliente faz switch nela, nunca no detail."
19 = "Membro de extensão, permitido pela RFC: sai no nível de cima do JSON."
```

```kotlin name=cobranca_nao_encontrada.kt
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.http.*
import io.ktor.server.application.install
import io.ktor.server.plugins.statuspages.StatusPages
import io.ktor.server.response.respondText
import io.ktor.server.routing.*
import io.ktor.server.testing.testApplication
import kotlinx.serialization.json.*

const val BASE = "https://api.loja.com.br/problemas/"

class CobrancaNaoEncontrada(val id: Long) :
    RuntimeException()

fun problema(id: Long) = buildJsonObject {
    put("type", BASE + "cobranca-nao-encontrada")
    put("title", "Cobrança não encontrada")
    put("status", 404)
    put("detail", "A cobrança $id não existe.")
    put("cobrancaId", id)
}

fun main() = testApplication {
    install(StatusPages) {
        exception<CobrancaNaoEncontrada> { call, e ->
            call.respondText(
                problema(e.id).toString(),
                ContentType.Application.ProblemJson,
                HttpStatusCode.NotFound,
            )
        }
    }
    routing {
        get("/v1/cobrancas/{id}") {
            val id = call.parameters["id"]!!.toLong()
            throw CobrancaNaoEncontrada(id)
        }
    }
    val r = client.get("/v1/cobrancas/999")
    val tipo = r.contentType()?.withoutParameters()
    println("${r.status.value} $tipo")
    Json.parseToJsonElement(r.bodyAsText()).jsonObject
        .forEach { (campo, v) -> println("$campo: $v") }
}
```

```output
404 application/problem+json
type: "https://api.loja.com.br/problemas/cobranca-nao-encontrada"
title: "Cobrança não encontrada"
status: 404
detail: "A cobrança 999 não existe."
cobrancaId: 999
```

```notes
17 = "Estável e documentado: o cliente decide por ele, nunca pelo detail."
21 = "Uma extensão permitida pela RFC, no nível de cima do JSON."
```

```ruby name=cobranca_nao_encontrada.rb
require "rails"
require "action_controller/railtie"
require "rack/mock"
require "json"

class CobrancaNaoEncontrada < StandardError
  attr_reader :id

  def initialize(id)
    @id = id
    super("A cobrança #{id} não existe.")
  end
end

class CobrancasController < ActionController::API
  rescue_from CobrancaNaoEncontrada, with: :cobranca_nao_encontrada

  def show
    raise CobrancaNaoEncontrada, params[:id].to_i
  end

  private

  def cobranca_nao_encontrada(erro)
    render json: problema_de(erro), status: :not_found,
           content_type: "application/problem+json"
  end

  def problema_de(erro)
    {
      type: "https://api.loja.com.br/problemas/cobranca-nao-encontrada",
      title: "Cobrança não encontrada",
      status: 404,
      detail: erro.message,
      cobrancaId: erro.id
    }
  end
end

rotas = ActionDispatch::Routing::RouteSet.new
rotas.draw { get "/v1/cobrancas/:id", to: CobrancasController.action(:show) }
resposta = Rack::MockRequest.new(rotas).get("/v1/cobrancas/999")
puts "#{resposta.status} #{resposta.media_type}"
puts JSON.pretty_generate(JSON.parse(resposta.body))
```

```output
404 application/problem+json
{
  "type": "https://api.loja.com.br/problemas/cobranca-nao-encontrada",
  "title": "Cobrança não encontrada",
  "status": 404,
  "detail": "A cobrança 999 não existe.",
  "cobrancaId": 999
}
```

```notes
26 = "`render json:` sozinho responde application/json: o tipo do Problem Details é você quem define."
31 = "Estável e documentado: o cliente decide por ele, nunca pelo detail."
35 = "Extensão permitida pela RFC: um campo a mais no topo do JSON."
```

```panel
kind = "table"
title = "Respostas reais da aplicação"
caption = "O 405 veio do próprio Spring porque spring.mvc.problemdetails.enabled=true."
header = ["Pedido", "Resposta"]
rows = [
  ["`GET /v1/cobrancas/999`", "**404** `application/problem+json`: `{\"type\":\".../cobranca-nao-encontrada\",\"title\":\"Cobrança não encontrada\",\"status\":404,\"detail\":\"A cobrança 999 não existe.\",\"instance\":\"/v1/cobrancas/999\",\"cobrancaId\":999}`"],
  ["`DELETE /v1/cobrancas/999`", "**405**, cabeçalho `Allow: GET`: `{\"type\":\"about:blank\",\"title\":\"Method Not Allowed\",\"status\":405,\"detail\":\"Method 'DELETE' is not supported.\",\"instance\":\"/v1/cobrancas/999\"}`"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Mudar sem quebrar

- Compatível é acrescentar; remover, renomear, trocar tipo, tornar obrigatório ou mandar null quebra.
- Valor novo de enum quebra o leitor estrito: o contrato avisa que a lista cresce e o cliente mapeia o desconhecido para um padrão.
- Quebra inevitável vira versão nova ao lado da antiga, com Deprecation e Sunset, medindo quem ainda chama.

## ideia.md

```md
# Mudar sem quebrar
- **Compatível** é acrescentar: campo opcional na resposta, endpoint novo, parâmetro opcional.
- **Incompatível**: remover, renomear, trocar o tipo, tornar obrigatório, passar a mandar `null`.
- Pegadinha: valor novo de enum na resposta. O Jackson falha em valor que não conhece.
- Cliente bom é **leitor tolerante**: ignora o campo que não conhece e mapeia valor novo para um padrão.
- Quebra inevitável: versão nova ao lado da antiga, avisos `Deprecation`, `Sunset` e `Link`, medir quem ainda chama, só então desligar.
```

```notes
4 = "O schema continua válido, mas o cliente estrito não: por isso \"compatível\" depende de quem lê."
6 = "Exemplo de cabeçalho: Sunset: Mon, 01 Feb 2027 00:00:00 GMT."
```

```panel
kind = "table"
caption = "Mais que o lugar, importa a disciplina de depreciação."
header = ["Onde fica a versão", "Exemplo", "A favor", "Contra"]
rows = [
  ["Caminho", "`GET /v2/cobrancas`", "Visível em logs e no navegador; fácil de rotear no gateway", "A \"mesma\" cobrança tem duas URIs"],
  ["Cabeçalho próprio", "`Api-Version: 2026-10-01`", "URIs estáveis; permite versão por data", "Invisível em links; o cache precisa de `Vary`"],
  ["Tipo de mídia", "`Accept: application/vnd.loja.v2+json`", "Alinhado ao HTTP: a versão é da representação", "Mais difícil de testar e de documentar"],
]
```

## EnumNovo.java

```java
import com.fasterxml.jackson.databind.*;
import com.fasterxml.jackson.databind.exc.*;
import com.fasterxml.jackson.databind.json.JsonMapper;

public class EnumNovo {
    enum Status { PENDENTE, PAGA }
    record Cobranca(long id, Status status) {}

    public static void main(String[] args)
            throws Exception {
        // é o que o Spring Boot já faz
        var m = JsonMapper.builder().disable(
            DeserializationFeature
                .FAIL_ON_UNKNOWN_PROPERTIES).build();
        System.out.println(m.readValue(
            "{\"id\":1,\"status\":\"PAGA\","
            + "\"campoNovo\":\"x\"}", Cobranca.class));
        try {
            m.readValue("{\"id\":1,"
                + "\"status\":\"ESTORNADA\"}",
                Cobranca.class);
        } catch (InvalidFormatException e) {
            var msg = e.getOriginalMessage();
            System.out.println(msg.substring(
                msg.indexOf("not one")));
        }
    }
}
```

```output
Cobranca[id=1, status=PAGA]
not one of the values accepted for Enum class: [PAGA, PENDENTE]
```

```notes
12 = "Um new ObjectMapper() puro falharia já no campo novo."
22 = "Para o backend era só um valor a mais."
```

```python name=enum_novo.py
from enum import StrEnum

from pydantic import BaseModel, ValidationError


class Status(StrEnum):
    PENDENTE = "PENDENTE"
    PAGA = "PAGA"


class Cobranca(BaseModel):
    id: int
    status: Status


corpo = '{"id":1,"status":"PAGA","campoNovo":"x"}'
c = Cobranca.model_validate_json(corpo)
print(c.id, c.status)
try:
    corpo = '{"id":1,"status":"ESTORNADA"}'
    Cobranca.model_validate_json(corpo)
except ValidationError as e:
    print(e.errors()[0]["msg"])
```

```output
1 PAGA
Input should be 'PENDENTE' or 'PAGA'
```

```notes
13 = "Um str aceitaria ESTORNADA calado; o enum não."
17 = "O Pydantic ignora campo desconhecido por padrão; extra=\"forbid\" no model_config recusaria campoNovo."
20 = "Para o backend era só mais um valor."
```

```go name=enum_novo.go
package main

import (
	"encoding/json"
	"fmt"
)

type Status string

func (s *Status) UnmarshalText(b []byte) error {
	switch v := Status(b); v {
	case "PENDENTE", "PAGA":
		*s = v
		return nil
	}
	return fmt.Errorf("status desconhecido %q", b)
}

type cobranca struct {
	ID     int    `json:"id"`
	Status Status `json:"status"`
}

func main() {
	var c cobranca
	corpo := `{"id":1,"status":"PAGA","campoNovo":"x"}`
	err := json.Unmarshal([]byte(corpo), &c)
	fmt.Println(c, err)
	corpo = `{"id":1,"status":"ESTORNADA"}`
	fmt.Println(json.Unmarshal([]byte(corpo), &c))
}
```

```output
{1 PAGA} <nil>
status desconhecido "ESTORNADA"
```

```notes
10 = "Um tipo string puro aceitaria ESTORNADA calado: este método torna o leitor estrito."
26 = "Campo desconhecido é ignorado, a não ser que o decoder chame DisallowUnknownFields."
30 = "Para o backend era só mais um valor."
```

```typescript name=enum-novo.ts
import { z } from "zod";

const Cobranca = z.object({
  id: z.number(),
  status: z.enum(["PENDENTE", "PAGA"]),
});

console.log(Cobranca.parse(JSON.parse(
  '{"id":1,"status":"PAGA","campoNovo":"x"}')));

const resultado = Cobranca.safeParse(JSON.parse(
  '{"id":1,"status":"ESTORNADA"}'));
if (!resultado.success)
  console.log(resultado.error.issues[0]?.message);
```

```output
{ id: 1, status: 'PAGA' }
Invalid option: expected one of "PENDENTE"|"PAGA"
```

```notes
3 = "O `z.object` descarta campo desconhecido; um `z.strictObject` falharia já no campo novo."
13 = "Para o backend era só um valor a mais."
```

```kotlin name=enum_novo.kt
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.Json

enum class Status { PENDENTE, PAGA }

@Serializable
data class Cobranca(val id: Long, val status: Status)

fun main() {
    val json = Json { ignoreUnknownKeys = true }
    println(json.decodeFromString<Cobranca>(
        """{"id":1,"status":"PAGA","campoNovo":"x"}"""))
    try {
        println(json.decodeFromString<Cobranca>(
            """{"id":1,"status":"ESTORNADA"}"""))
    } catch (e: SerializationException) {
        println(e.message!!.lineSequence().first())
    }
}
```

```output
Cobranca(id=1, status=PAGA)
Status does not contain element with name 'ESTORNADA' at path $.status
```

```notes
11 = "O `Json` padrão já falha no campo novo. Ele tem outras chaves também, como `coerceInputValues` e `isLenient`."
```

```ruby name=enum_novo.rb
require "json"

SITUACOES = { "PENDENTE" => :pendente, "PAGA" => :paga }.freeze
Cobranca = Data.define(:id, :status)

def ler_cobranca(texto)
  campos = JSON.parse(texto)
  status = SITUACOES.fetch(campos.fetch("status"))
  Cobranca.new(id: campos.fetch("id"), status: status)
end

puts ler_cobranca('{"id":1,"status":"PAGA","campoNovo":"x"}')
begin
  puts ler_cobranca('{"id":1,"status":"ESTORNADA"}')
rescue KeyError => e
  puts e.message
end
```

```output
#<data Cobranca id=1, status=:paga>
key not found: "ESTORNADA"
```

```notes
8 = "`fetch` é estrito; `[]` daria nil."
9 = "Campo não lido é ignorado."
14 = "Para o backend era só mais um valor."
```

## incidente-estornada.log

{{quiz:c3-incident-1}}

# O contrato por escrito

- O OpenAPI descreve a API em YAML ou JSON e dele saem documentação, clientes gerados, mocks e testes.
- Code-first (springdoc lê os controllers) ou design-first (contrato revisado antes): escolho pelo consumidor.
- O documento gerado mente se o código não diz tudo (404 sem @Content); a quebra de contrato se pega no CI, comparando com o publicado.

## ideia.md

```md
# O contrato por escrito
O **OpenAPI** descreve a API em **YAML** (YAML Ain't Markup Language, YAML Não É Linguagem de Marcação) ou JSON: caminhos, parâmetros, corpos, respostas, esquemas. Dele saem documentação, clientes, mocks e testes. Swagger hoje é o nome das ferramentas.
- **Code-first**: o springdoc lê os controllers e publica `/v3/api-docs`. Resposta anotada sem `content` ganha o esquema do tipo de retorno.
- **Design-first**: o time escreve e revisa o YAML antes do código.
- Escolho pelo consumidor: API pública ou entre times, design-first; API interna de um time, code-first.
- Nos dois, o documento gerado é artefato revisado. A **CI** (Continuous Integration, Integração Contínua) compara com o publicado e falha em quebra.
```

```notes
3 = "O springdoc 2.x é a linha do Spring Boot 3; a 3.x acompanha o Boot 4."
4 = "Code-first é a planta desenhada depois da obra: serve de manual, mas ninguém pôde dar palpite."
```

```panel
kind = "table"
header = ["", "Code-first", "Design-first"]
rows = [
  ["Quem escreve primeiro", "o código", "o contrato (YAML)"],
  ["Ponto forte", "sempre atualizado; rápido", "consumidores opinam antes; mocks cedo"],
  ["Risco", "contrato sem revisão, que pode mentir", "código se afasta sem validação no CI"],
]
```

```panel
kind = "text"
track = "ruby"
title = "No Ruby"
lines = [
  "rswag gera o arquivo OpenAPI a partir de specs de request: code-first.",
  "committee confere requisições e respostas contra o arquivo.",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## api-docs.yaml

```yaml
openapi: 3.1.0
paths:
  /v1/cobrancas:
    get:
      parameters:
      - name: cursor
        in: query
        description: Cursor opaco da página anterior
        schema:
          type: string
      - name: limite
        in: query
        schema:
          type: integer
          default: 20
  /v1/cobrancas/{id}:
    get:
      responses:
        "200":
          description: Cobrança encontrada
          content:
            application/json:
              schema:
                $ref: "#/components/schemas/Cobranca"
        "404":
          description: Cobrança não existe
          content:
            application/problem+json:
              schema:
                $ref: "#/components/schemas/ProblemDetail"
```

```notes
1 = "Alimenta a tela do Swagger, o gerador de cliente e o diff no CI."
8 = "O contrato diz opaco: o cliente devolve, não interpreta."
24 = "Cada classe vira um esquema em components pelo nome simples, sem o pacote."
25 = "Agora o erro do cap. 2 está documentado."
```

## incidente-esquema.txt

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Opaco é promessa, não proteção: assino o cursor com HMAC, amarro filtros e ordenação nele e respondo 400 se não conferir.
- No Spring Data, ScrollPosition e Window fazem keyset sem SQL; total e "página 50" custam caro, então ofereço hasNext.
- O diff de OpenAPI pega enum novo; o teste de contrato só se alguém exercitar o valor. O Spring 7 versiona no mapeamento.

## contrato.md

```md
# O contrato no pipeline
- **Diff no CI**: o `oasdiff` compara o OpenAPI novo com o publicado e falha em campo removido, parâmetro obrigatório novo ou tipo trocado.
- A regra `response-property-enum-value-added` trata valor novo de enum em resposta como quebra.
- **Teste de contrato do consumidor** (Pact, Spring Cloud Contract): cada consumidor registra o que espera. Só pega o enum se algum teste exercitar o valor.
- **Spring 7 (Boot 4)** versiona no mapeamento: `@GetMapping(version = "1.1")`.
- A versão vem de cabeçalho, query, tipo de mídia ou caminho: `configureApiVersioning` ou `spring.mvc.apiversion.use.header`.
- Base `"1.2+"` casa 1.2 e as suportadas acima. Sem versão e sem padrão: 400. O `StandardApiVersionDeprecationHandler` põe `Deprecation`, `Sunset` e `Link`.
```

```panel
kind = "flow"
title = "Quebra de contrato no pipeline"
steps = [
  "Mudança no código",
  "springdoc gera o YAML",
  "oasdiff contra o publicado",
  "Build falha em quebra",
]
```

```panel
kind = "text"
track = "ruby"
title = "Versão no Rails"
lines = [
  "`namespace :v1` versiona pelo caminho.",
  "Por cabeçalho: `constraints` na rota.",
]
```

## incidente-cursor.log

{{quiz:c5-incident-1}}

## Janela.java

```java
import java.util.*;
import org.springframework.data.domain.*;
import org.springframework.data.support.WindowIterator;

public class Janela {
    record Cobranca(long id, String status) {}

    static final List<Cobranca> TABELA = List.of(
        new Cobranca(10, "PAID"),
        new Cobranca(9, "PAID"),
        new Cobranca(8, "PAID"),
        new Cobranca(7, "PAID"),
        new Cobranca(6, "PAID"),
        new Cobranca(5, "PAID"));

    // repositório de mentira: keyset pelo id
    static Window<Cobranca> findFirst4ByStatusOrderById(
            String status, ScrollPosition pos) {
        long antes = Long.MAX_VALUE;
        if (pos instanceof KeysetScrollPosition k
                && !k.getKeys().isEmpty())
            antes = (Long) k.getKeys().get("id");
        long corte = antes;
        var lista = TABELA.stream()
            .filter(c -> c.status().equals(status))
            .filter(c -> c.id() < corte)
            .limit(4).toList();
        return Window.from(lista, i -> ScrollPosition
            .forward(Map.of("id", lista.get(i).id())),
            lista.size() == 4);
    }

    public static void main(String[] args) {
        var it = WindowIterator
            .of(p -> findFirst4ByStatusOrderById(
                "PAID", p))
            .startingAt(ScrollPosition.keyset());
        it.forEachRemaining(c ->
            System.out.println("cobrança " + c.id()));
    }
}
```

```output
cobrança 10
cobrança 9
cobrança 8
cobrança 7
cobrança 6
cobrança 5
```

```notes
17 = "No Spring Data, o findFirst4 do nome do método dá o limite da janela."
26 = "Coluna de ordenação nula quebra a comparação de linha."
29 = "O Spring acrescenta a chave primária ao fim da ordenação: o desempate do cap. 1."
```

```python name=janela.py
import math
from collections.abc import Iterator
from dataclasses import dataclass
from itertools import islice


@dataclass(frozen=True)
class Cobranca:
    id: int
    status: str


TABELA = [Cobranca(i, "PAID") for i in range(10, 4, -1)]


# repositório de mentira: keyset pelo id
def pagina_apos(status: str, antes: float
                ) -> tuple[list[Cobranca], bool]:
    achadas = (c for c in TABELA
               if c.status == status and c.id < antes)
    linhas = list(islice(achadas, 5))
    return linhas[:4], len(linhas) > 4


def percorrer(status: str) -> Iterator[Cobranca]:
    antes, mais = math.inf, True
    while mais:
        pagina, mais = pagina_apos(status, antes)
        for c in pagina:
            yield c
            antes = c.id


for c in percorrer("PAID"):
    print("cobrança", c.id)
```

```output
cobrança 10
cobrança 9
cobrança 8
cobrança 7
cobrança 6
cobrança 5
```

```notes
20 = "Com outra coluna de ordenação, o id vai no fim: o desempate do cap. 1."
21 = "Ler uma linha além da página diz se há mais: em SQL, LIMIT 5."
31 = "O cursor é o último id visto. Uma coluna de ordenação nula quebraria a comparação."
```

```go name=janela.go
package main

import (
	"fmt"
	"iter"
	"math"
)

type cobranca struct {
	id     int
	status string
}

var tabela = []cobranca{
	{10, "PAID"}, {9, "PAID"}, {8, "PAID"},
	{7, "PAID"}, {6, "PAID"}, {5, "PAID"},
}

// repositório de mentira: keyset pelo id
func paginaApos(status string,
	antes int) (pagina []cobranca, mais bool) {
	for _, c := range tabela {
		if c.status == status && c.id < antes {
			pagina = append(pagina, c)
		}
		if len(pagina) == 4 {
			return pagina, true
		}
	}
	return pagina, false
}

func percorrer(status string) iter.Seq[cobranca] {
	return func(yield func(cobranca) bool) {
		antes, mais := math.MaxInt, true
		for mais {
			var pagina []cobranca
			pagina, mais = paginaApos(status, antes)
			for _, c := range pagina {
				if !yield(c) {
					return
				}
				antes = c.id
			}
		}
	}
}

func main() {
	for c := range percorrer("PAID") {
		fmt.Println("cobrança", c.id)
	}
}
```

```output
cobrança 10
cobrança 9
cobrança 8
cobrança 7
cobrança 6
cobrança 5
```

```notes
26 = "O limite de 4 é o tamanho da página: em SQL seria LIMIT 4."
43 = "O cursor é o último id visto. Uma coluna de ordenação nula quebraria a comparação."
23 = "Com outra coluna de ordenação, o id vai no fim: o desempate do cap. 1."
```

```typescript name=janela.ts
type Cobranca = { id: number; status: string };
type Fatia = { itens: Cobranca[]; temMais: boolean };

const TABELA: Cobranca[] = [10, 9, 8, 7, 6, 5]
  .map((id) => ({ id, status: "PAID" }));
const TAMANHO = 4;

// repositório falso: keyset pelo id, novas primeiro
async function buscarPorStatus(status: string,
    antes: number): Promise<Fatia> {
  const linhas = TABELA
    .filter((c) => c.status === status)
    .filter((c) => c.id < antes);
  return {
    itens: linhas.slice(0, TAMANHO),
    temMais: linhas.length > TAMANHO,
  };
}

async function* rolar(status: string) {
  let antes = Number.MAX_SAFE_INTEGER;
  while (true) {
    const { itens, temMais } =
      await buscarPorStatus(status, antes);
    yield* itens;
    if (!temMais) return;
    antes = itens[itens.length - 1].id;
  }
}

for await (const c of rolar("PAID"))
  console.log(`cobrança ${c.id}`);
```

```output
cobrança 10
cobrança 9
cobrança 8
cobrança 7
cobrança 6
cobrança 5
```

```notes
6 = "O tamanho de cada janela é um limite fixo, decidido pelo servidor."
13 = "Coluna de ordenação nula quebra a comparação de linha."
27 = "O id é único, então basta sozinho. Ordenando por outra coluna, ponha a chave primária no fim: o desempate do cap. 1."
```

```kotlin name=janela.kt
data class Cobranca(val id: Long, val status: String)

val TABELA = (10L downTo 5L).map { Cobranca(it, "PAID") }

// repositório de mentira: keyset pelo id
fun paginaDepois(
    status: String,
    antes: Long,
): Pair<List<Cobranca>, Boolean> {
    val linhas = TABELA.asSequence()
        .filter { it.status == status && it.id < antes }
        .take(5).toList()
    return linhas.take(4) to (linhas.size > 4)
}

fun percorrer(status: String) = sequence {
    var antes = Long.MAX_VALUE
    do {
        val (pagina, tem) = paginaDepois(status, antes)
        yieldAll(pagina)
        if (tem) antes = pagina.last().id
    } while (tem)
}

fun main() {
    for (c in percorrer("PAID"))
        println("cobrança ${c.id}")
}
```

```output
cobrança 10
cobrança 9
cobrança 8
cobrança 7
cobrança 6
cobrança 5
```

```notes
12 = "Pede um a mais que a página, só para saber se há outra."
21 = "O cursor é o id da última linha entregue."
```

```ruby name=janela.rb
Cobranca = Data.define(:id, :status)
TABELA = 10.downto(5).map { Cobranca.new(it, "PAID") }.freeze

# repositório de mentira: keyset pelo id
def pagina_apos(status, antes)
  linhas = TABELA.select { it.status == status && it.id < antes }.first(5)
  [linhas.first(4), (linhas[3].id if linhas.size > 4)]
end

def percorrer(status)
  Enumerator.new do |saida|
    antes = Float::INFINITY
    while antes
      pagina, antes = pagina_apos(status, antes)
      pagina.each { saida << it }
    end
  end
end

percorrer("PAID").each { puts "cobrança #{it.id}" }
```

```output
cobrança 10
cobrança 9
cobrança 8
cobrança 7
cobrança 6
cobrança 5
```

```notes
6 = "Pede um a mais que a página, só para saber se existe outra."
7 = "O cursor é o id da última linha entregue. Coluna de ordem nula quebraria a comparação."
```

```panel
kind = "table"
caption = "No PostgreSQL cada transação vê a sua versão das linhas, então não há contador barato: o COUNT varre tudo a cada pedido."
header = ["", "Page", "Slice", "Window"]
rows = [
  ["Estratégia", "offset", "offset", "keyset"],
  ["COUNT por página", "sim", "não", "não"],
  ["Sabe se há mais", "sim", "sim (hasNext)", "sim (hasNext)"],
]
```
