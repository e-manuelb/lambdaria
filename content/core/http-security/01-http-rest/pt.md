+++
title = "HTTP e REST de verdade"
npc = "Arauto Clemente"
hello = [
  "Alto lá! Na Cidadela, todo pedido chega com verbo e endereço.",
  "E toda resposta sai com um número no selo. Eu anuncio o número em voz alta.",
]
after = "Ler pode repetir. Mandar fazer, só com protocolo. E o número do selo nunca mente."

[techniques.safe-get]
name = "GET não muda estado"
desc = "GET é seguro por contrato: robôs, caches e retries o repetem; confirmar ou cancelar vai em POST, PUT, PATCH ou DELETE."

[techniques.error-in-status]
name = "Erro no status, não no corpo"
desc = "O número do status diz que falhou (404, 503), nunca 200 com \"erro\" escrito no corpo, que o cache guarda e o painel de erros conta como sucesso."

[techniques.backoff-jitter]
name = "Backoff com jitter"
desc = "O teto da espera dobra a cada tentativa e a espera real é sorteada entre zero e o teto, para os clientes não voltarem juntos."
+++

# O que pode ir duas vezes

- Seguro só lê: GET, HEAD e OPTIONS. Idempotente tem o mesmo efeito se repetido: os seguros, mais PUT e DELETE. POST e PATCH não.
- O pior caso é o servidor fazer e a resposta se perder. Num read timeout, o cliente só repete sozinho o que é idempotente.
- Idempotência é efeito no servidor, não resposta: um DELETE repetido que responde 404 deu certo.
- GET nunca muda estado, porque robô de prévia, cache e retry o repetem. Confirmar ou cancelar vai em POST, PUT, PATCH ou DELETE.

## ideia.md

```md
# O que pode ir duas vezes
- Pedido **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto): método + caminho + cabeçalhos + corpo. Resposta: status + cabeçalhos + corpo.
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) é o contrato, e o corpo vai quase sempre em **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript).
- A **RFC** (Request for Comments, Pedido de Comentários) 9110: **seguro** só lê; **idempotente** tem o mesmo efeito se repetido.
- Seguros: GET, HEAD, OPTIONS e TRACE. Idempotentes: os seguros, mais PUT e DELETE.
- POST e PATCH não são idempotentes.
- **Pior caso da rede**: o servidor fez, a resposta se perdeu. O cliente não sabe o que aconteceu.
```

```notes
6 = "PATCH que define `valor = 110` é idempotente; um que soma 10, não. Quem decide é o significado da operação."
7 = "Falha ao conectar repete até POST: nada chegou. Read timeout não diz se o servidor fez. É a regra do cap. 4 do Porto."
```

```panel
kind = "table"
title = "Os métodos"
caption = "*Um PATCH que só define valores pode ser idempotente."
header = ["Método", "Seguro", "Idempotente", "Uso típico"]
rows = [
  ["GET", "sim", "sim", "ler um recurso ou coleção"],
  ["HEAD", "sim", "sim", "como GET, só cabeçalhos"],
  ["PUT", "não", "sim", "substituir o estado inteiro"],
  ["DELETE", "não", "sim", "remover"],
  ["POST", "não", "não", "criar com id do servidor; disparar processo"],
  ["PATCH", "não", "não*", "alterar parte do recurso"],
]
```

## Repetir.java

```java
import java.util.*;

public class Repetir {
    record Resp(int status, String corpo) {}
    static Map<Integer, String> cobrancas =
        new TreeMap<>();
    static int proximoId = 43;

    static Resp servidor(String metodo, int id,
            String corpo) {
        if (metodo.equals("PUT")) {
            cobrancas.put(id, corpo);
            return new Resp(200, corpo);
        }
        if (metodo.equals("DELETE")) {
            if (cobrancas.remove(id) != null)
                return new Resp(204, "sem corpo");
            return new Resp(404, "não existe");
        }
        int novo = proximoId++; // POST
        cobrancas.put(novo, corpo);
        return new Resp(201, "/cobrancas/" + novo);
    }

    // as 2 primeiras respostas se perdem na rede
    static void comRetry(String metodo, int id,
            String corpo) {
        System.out.println(metodo + " /cobrancas"
            + (id > 0 ? "/" + id : ""));
        for (int t = 1; t <= 3; t++) {
            var r = servidor(metodo, id, corpo);
            System.out.println("  " + t + ": "
                + r.status() + " " + r.corpo()
                + (t < 3 ? " (perdida)" : " (recebida)"));
        }
        System.out.println("  estado: " + cobrancas);
    }

    public static void main(String[] args) {
        cobrancas.put(42, "R$ 100,00 PENDENTE");
        comRetry("PUT", 42, "R$ 100,00 PAGA");
        comRetry("DELETE", 42, null);
        comRetry("POST", 0, "R$ 250,00");
    }
}
```

```output
PUT /cobrancas/42
  1: 200 R$ 100,00 PAGA (perdida)
  2: 200 R$ 100,00 PAGA (perdida)
  3: 200 R$ 100,00 PAGA (recebida)
  estado: {42=R$ 100,00 PAGA}
DELETE /cobrancas/42
  1: 204 sem corpo (perdida)
  2: 404 não existe (perdida)
  3: 404 não existe (recebida)
  estado: {}
POST /cobrancas
  1: 201 /cobrancas/43 (perdida)
  2: 201 /cobrancas/44 (perdida)
  3: 201 /cobrancas/45 (recebida)
  estado: {43=R$ 250,00, 44=R$ 250,00, 45=R$ 250,00}
```

```notes
18 = "A resposta mudou, o efeito não: trate esse 404 como sucesso."
20 = "Cada POST nasce com id novo: 3 tentativas, 3 cobranças."
```

```python name=repetir.py
cobrancas: dict[int, str] = {}
proximo_id = 43


def servidor(metodo: str, ident: int,
             corpo: str) -> tuple[int, str]:
    global proximo_id
    if metodo == "PUT":
        cobrancas[ident] = corpo
        return 200, corpo
    if metodo == "DELETE":
        if cobrancas.pop(ident, None) is not None:
            return 204, "sem corpo"
        return 404, "não existe"
    novo = proximo_id  # POST
    proximo_id += 1
    cobrancas[novo] = corpo
    return 201, f"/cobrancas/{novo}"


# as 2 primeiras respostas se perdem na rede
def com_retry(metodo: str, ident: int,
              corpo: str) -> None:
    caminho = "/cobrancas"
    if ident:
        caminho += f"/{ident}"
    print(metodo, caminho)
    for t in range(1, 4):
        status, resp = servidor(metodo, ident, corpo)
        fim = "(perdida)" if t < 3 else "(recebida)"
        print(f"  {t}: {status} {resp} {fim}")
    print("  estado:", cobrancas)


cobrancas[42] = "R$ 100,00 PENDENTE"
com_retry("PUT", 42, "R$ 100,00 PAGA")
com_retry("DELETE", 42, "")
com_retry("POST", 0, "R$ 250,00")
```

```output
PUT /cobrancas/42
  1: 200 R$ 100,00 PAGA (perdida)
  2: 200 R$ 100,00 PAGA (perdida)
  3: 200 R$ 100,00 PAGA (recebida)
  estado: {42: 'R$ 100,00 PAGA'}
DELETE /cobrancas/42
  1: 204 sem corpo (perdida)
  2: 404 não existe (perdida)
  3: 404 não existe (recebida)
  estado: {}
POST /cobrancas
  1: 201 /cobrancas/43 (perdida)
  2: 201 /cobrancas/44 (perdida)
  3: 201 /cobrancas/45 (recebida)
  estado: {43: 'R$ 250,00', 44: 'R$ 250,00', 45: 'R$ 250,00'}
```

```notes
14 = "A resposta mudou, o efeito não: trate esse 404 como sucesso."
15 = "Cada POST nasce com id novo: 3 tentativas, 3 cobranças."
```

```go name=repetir.go
package main

import "fmt"

type resp struct {
	status int
	corpo  string
}

var cobrancas = map[int]string{}
var proximoID = 43

func servidor(metodo string, id int,
	corpo string) resp {
	switch metodo {
	case "PUT":
		cobrancas[id] = corpo
		return resp{200, corpo}
	case "DELETE":
		if _, ok := cobrancas[id]; ok {
			delete(cobrancas, id)
			return resp{204, "sem corpo"}
		}
		return resp{404, "não existe"}
	}
	novo := proximoID // POST
	proximoID++
	cobrancas[novo] = corpo
	caminho := fmt.Sprintf("/cobrancas/%d", novo)
	return resp{201, caminho}
}

// as 2 primeiras respostas se perdem na rede
func comRetry(metodo string, id int,
	corpo string) {
	caminho := "/cobrancas"
	if id > 0 {
		caminho += fmt.Sprintf("/%d", id)
	}
	fmt.Println(metodo, caminho)
	for t := 1; t <= 3; t++ {
		r := servidor(metodo, id, corpo)
		fim := "(perdida)"
		if t == 3 {
			fim = "(recebida)"
		}
		fmt.Printf("  %d: %d %s %s\n",
			t, r.status, r.corpo, fim)
	}
	fmt.Println("  estado:", cobrancas)
}

func main() {
	cobrancas[42] = "R$ 100,00 PENDENTE"
	comRetry("PUT", 42, "R$ 100,00 PAGA")
	comRetry("DELETE", 42, "")
	comRetry("POST", 0, "R$ 250,00")
}
```

```output
PUT /cobrancas/42
  1: 200 R$ 100,00 PAGA (perdida)
  2: 200 R$ 100,00 PAGA (perdida)
  3: 200 R$ 100,00 PAGA (recebida)
  estado: map[42:R$ 100,00 PAGA]
DELETE /cobrancas/42
  1: 204 sem corpo (perdida)
  2: 404 não existe (perdida)
  3: 404 não existe (recebida)
  estado: map[]
POST /cobrancas
  1: 201 /cobrancas/43 (perdida)
  2: 201 /cobrancas/44 (perdida)
  3: 201 /cobrancas/45 (recebida)
  estado: map[43:R$ 250,00 44:R$ 250,00 45:R$ 250,00]
```

```notes
24 = "A resposta mudou, o efeito não: trate esse 404 como sucesso."
26 = "Cada POST nasce com id novo: 3 tentativas, 3 cobranças."
```

```typescript name=repetir.ts
type Resp = { status: number; corpo: string };
const cobrancas = new Map<number, string>();
let proximoId = 43;

function servidor(metodo: string, id: number,
    corpo: string): Resp {
  if (metodo === "PUT") {
    cobrancas.set(id, corpo);
    return { status: 200, corpo };
  }
  if (metodo === "DELETE") {
    if (cobrancas.delete(id))
      return { status: 204, corpo: "sem corpo" };
    return { status: 404, corpo: "não existe" };
  }
  const novo = proximoId++; // POST
  cobrancas.set(novo, corpo);
  return { status: 201, corpo: `/cobrancas/${novo}` };
}

// as 2 primeiras respostas se perdem na rede
function comRetry(metodo: string, id: number,
    corpo: string): void {
  console.log(`${metodo} /cobrancas`
    + (id > 0 ? `/${id}` : ""));
  for (let t = 1; t <= 3; t++) {
    const r = servidor(metodo, id, corpo);
    console.log(`  ${t}: ${r.status} ${r.corpo}`
      + (t < 3 ? " (perdida)" : " (recebida)"));
  }
  console.log("  estado:",
    JSON.stringify(Object.fromEntries(cobrancas)));
}

cobrancas.set(42, "R$ 100,00 PENDENTE");
comRetry("PUT", 42, "R$ 100,00 PAGA");
comRetry("DELETE", 42, "");
comRetry("POST", 0, "R$ 250,00");
```

```output
PUT /cobrancas/42
  1: 200 R$ 100,00 PAGA (perdida)
  2: 200 R$ 100,00 PAGA (perdida)
  3: 200 R$ 100,00 PAGA (recebida)
  estado: {"42":"R$ 100,00 PAGA"}
DELETE /cobrancas/42
  1: 204 sem corpo (perdida)
  2: 404 não existe (perdida)
  3: 404 não existe (recebida)
  estado: {}
POST /cobrancas
  1: 201 /cobrancas/43 (perdida)
  2: 201 /cobrancas/44 (perdida)
  3: 201 /cobrancas/45 (recebida)
  estado: {"43":"R$ 250,00","44":"R$ 250,00","45":"R$ 250,00"}
```

```notes
14 = "A resposta mudou, o efeito não: trate esse 404 como sucesso."
17 = "Cada POST nasce com id novo: 3 tentativas, 3 cobranças."
```

```kotlin name=repetir.kt
data class Resp(val status: Int, val corpo: String)

val cobrancas = sortedMapOf<Int, String>()
var proximoId = 43

fun servidor(metodo: String, id: Int, corpo: String) =
    when (metodo) {
        "PUT" -> {
            cobrancas[id] = corpo
            Resp(200, corpo)
        }
        "DELETE" ->
            if (cobrancas.remove(id) != null)
                Resp(204, "sem corpo")
            else Resp(404, "não existe")
        else -> { // POST
            val novo = proximoId++
            cobrancas[novo] = corpo
            Resp(201, "/cobrancas/$novo")
        }
    }

// as 2 primeiras respostas se perdem na rede
fun comRetry(metodo: String, id: Int, corpo: String) {
    val caminho =
        if (id > 0) "/cobrancas/$id" else "/cobrancas"
    println("$metodo $caminho")
    for (t in 1..3) {
        val r = servidor(metodo, id, corpo)
        val fim = if (t < 3) "(perdida)" else "(recebida)"
        println("  $t: ${r.status} ${r.corpo} $fim")
    }
    println("  estado: $cobrancas")
}

fun main() {
    cobrancas[42] = "R$ 100,00 PENDENTE"
    comRetry("PUT", 42, "R$ 100,00 PAGA")
    comRetry("DELETE", 42, "")
    comRetry("POST", 0, "R$ 250,00")
}
```

```output
PUT /cobrancas/42
  1: 200 R$ 100,00 PAGA (perdida)
  2: 200 R$ 100,00 PAGA (perdida)
  3: 200 R$ 100,00 PAGA (recebida)
  estado: {42=R$ 100,00 PAGA}
DELETE /cobrancas/42
  1: 204 sem corpo (perdida)
  2: 404 não existe (perdida)
  3: 404 não existe (recebida)
  estado: {}
POST /cobrancas
  1: 201 /cobrancas/43 (perdida)
  2: 201 /cobrancas/44 (perdida)
  3: 201 /cobrancas/45 (recebida)
  estado: {43=R$ 250,00, 44=R$ 250,00, 45=R$ 250,00}
```

```notes
15 = "A resposta mudou, o efeito não: trate esse 404 como sucesso."
17 = "Cada POST nasce com id novo: 3 tentativas, 3 cobranças."
```

```ruby name=repetir.rb
Resposta = Data.define(:status, :corpo)

class Api
  attr_reader :cobrancas

  def initialize(cobrancas)
    @cobrancas = cobrancas
    @ids = (43..).each
  end

  def chamar(metodo, id, corpo)
    case metodo
    when "PUT" then put(id, corpo)
    when "DELETE" then delete(id)
    else post(corpo)
    end
  end

  private

  def put(id, corpo)
    @cobrancas[id] = corpo
    Resposta.new(200, corpo)
  end

  def delete(id)
    return Resposta.new(204, "sem corpo") if @cobrancas.delete(id)

    Resposta.new(404, "não existe")
  end

  def post(corpo)
    criada = @ids.next
    @cobrancas[criada] = corpo
    Resposta.new(201, "/cobrancas/#{criada}")
  end
end

# as 2 primeiras respostas se perdem na rede
def com_retry(api, metodo, id, corpo)
  puts "#{metodo} /cobrancas#{"/#{id}" if id}"
  1.upto(3) do |tentativa|
    resposta = api.chamar(metodo, id, corpo)
    fim = tentativa < 3 ? "(perdida)" : "(recebida)"
    puts "  #{tentativa}: #{resposta.status} #{resposta.corpo} #{fim}"
  end
  puts "  estado: #{api.cobrancas}"
end

api = Api.new({ 42 => "R$ 100,00 PENDENTE" })
com_retry(api, "PUT", 42, "R$ 100,00 PAGA")
com_retry(api, "DELETE", 42, nil)
com_retry(api, "POST", nil, "R$ 250,00")
```

```output
PUT /cobrancas/42
  1: 200 R$ 100,00 PAGA (perdida)
  2: 200 R$ 100,00 PAGA (perdida)
  3: 200 R$ 100,00 PAGA (recebida)
  estado: {42 => "R$ 100,00 PAGA"}
DELETE /cobrancas/42
  1: 204 sem corpo (perdida)
  2: 404 não existe (perdida)
  3: 404 não existe (recebida)
  estado: {}
POST /cobrancas
  1: 201 /cobrancas/43 (perdida)
  2: 201 /cobrancas/44 (perdida)
  3: 201 /cobrancas/45 (recebida)
  estado: {43 => "R$ 250,00", 44 => "R$ 250,00", 45 => "R$ 250,00"}
```

```notes
29 = "A resposta mudou, o efeito não: trate esse 404 como sucesso."
35 = "Cada POST nasce com id novo: 3 tentativas, 3 cobranças."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Protocolo no POST: a Idempotency-Key

- Num POST que cobra, o cliente gera uma chave por operação, como o id do pedido, e reenvia a mesma em todo retry.
- O servidor grava a chave com a resposta, sob chave única, na mesma transação da cobrança. A repetição recebe a resposta guardada.
- Retry automático só em método idempotente ou POST com chave. Timeout maior só muda quando a duplicata acontece.

## ideia.md

```md
# Uma chave por intenção
- O cliente manda `Idempotency-Key` com **uma chave por operação**, não uma por tentativa.
- O servidor grava chave e resposta sob **restrição de unicidade**, na **mesma transação** da cobrança.
- Repetição com a mesma chave recebe a resposta guardada, igual, e nada é criado.
- Retry automático (gateway, Resilience4j, Spring Retry) só em método idempotente ou POST com chave.
```

```notes
3 = "Uma coluna `UNIQUE` no SQL (Structured Query Language, Linguagem de Consulta Estruturada). Na mesma transação: ou as duas gravam, ou nenhuma."
5 = "Essas bibliotecas repetem qualquer falha se você deixar."
```

```panel
kind = "flow"
title = "A repetição reconhecida"
steps = [
  "tentativa 1",
  "grava chave + 201",
  "resposta se perde",
  "tentativa 2, mesma chave",
  "devolve o 201 guardado",
]
```

```panel
kind = "text"
track = "java"
title = "Onde mora no Spring"
lines = [
  "`@PostMapping`",
  "`criar(@RequestHeader(\"Idempotency-Key\") String chave,`",
  "`      @RequestBody NovaCobranca nova)`",
  "`→ ResponseEntity.created(location)`",
]
```
```panel
kind = "text"
track = "ruby"
title = "Onde mora no Rails"
lines = [
  "`post \"/cobrancas\", to: \"cobrancas#create\"`",
  "`chave = request.headers[\"Idempotency-Key\"]`",
  "`render json: cobranca, status: :created,`",
  "`       location: \"/cobrancas/#{cobranca.id}\"`",
]
```

## incidente-dobro.log

{{quiz:c2-incident-1}}

## RepetirComChave.java

```java
import java.util.*;

public class RepetirComChave {
    static Map<Integer, String> cobrancas =
        new TreeMap<>();
    static Map<String, String> respostasPorChave =
        new HashMap<>();
    static int proximoId = 43;

    static String post(String chave, String corpo) {
        var guardada = respostasPorChave.get(chave);
        if (guardada != null) return guardada;
        int id = proximoId++;
        cobrancas.put(id, corpo);
        var r = "201 Location: /cobrancas/" + id;
        respostasPorChave.put(chave, r);
        return r;
    }

    public static void main(String[] args) {
        var chave = "7f3c9a10-pedido-981";
        System.out.println("POST /cobrancas");
        System.out.println("  Idempotency-Key: " + chave);
        for (int t = 1; t <= 3; t++)
            System.out.println("  " + t + ": "
                + post(chave, "R$ 250,00"));
        System.out.println("  estado: " + cobrancas);
    }
}
```

```output
POST /cobrancas
  Idempotency-Key: 7f3c9a10-pedido-981
  1: 201 Location: /cobrancas/43
  2: 201 Location: /cobrancas/43
  3: 201 Location: /cobrancas/43
  estado: {43=R$ 250,00}
```

```notes
6 = "Aqui é um mapa. Em produção é uma tabela com chave única; o mapa só protege uma JVM (Java Virtual Machine, Máquina Virtual Java), como o Extra mostra."
```

```python name=repetir_com_chave.py
cobrancas: dict[int, str] = {}
respostas_por_chave: dict[str, str] = {}
proximo_id = 43


def post(chave: str, corpo: str) -> str:
    global proximo_id
    if guardada := respostas_por_chave.get(chave):
        return guardada
    ident = proximo_id
    proximo_id += 1
    cobrancas[ident] = corpo
    r = f"201 Location: /cobrancas/{ident}"
    respostas_por_chave[chave] = r
    return r


chave = "7f3c9a10-pedido-981"
print("POST /cobrancas")
print("  Idempotency-Key:", chave)
for t in range(1, 4):
    print(f"  {t}: {post(chave, 'R$ 250,00')}")
print("  estado:", cobrancas)
```

```output
POST /cobrancas
  Idempotency-Key: 7f3c9a10-pedido-981
  1: 201 Location: /cobrancas/43
  2: 201 Location: /cobrancas/43
  3: 201 Location: /cobrancas/43
  estado: {43: 'R$ 250,00'}
```

```notes
2 = "Dict sem trava: um pedido por vez. Em produção, uma tabela com chave única; o dict só cobre um processo, como o Extra mostra."
```

```go name=repetir_com_chave.go
package main

import "fmt"

var cobrancas = map[int]string{}
var respostasPorChave = map[string]string{}
var proximoID = 43

func post(chave, corpo string) string {
	if guardada, ok := respostasPorChave[chave]; ok {
		return guardada
	}
	id := proximoID
	proximoID++
	cobrancas[id] = corpo
	r := fmt.Sprintf(
		"201 Location: /cobrancas/%d", id)
	respostasPorChave[chave] = r
	return r
}

func main() {
	chave := "7f3c9a10-pedido-981"
	fmt.Println("POST /cobrancas")
	fmt.Println("  Idempotency-Key:", chave)
	for t := 1; t <= 3; t++ {
		fmt.Printf("  %d: %s\n",
			t, post(chave, "R$ 250,00"))
	}
	fmt.Println("  estado:", cobrancas)
}
```

```output
POST /cobrancas
  Idempotency-Key: 7f3c9a10-pedido-981
  1: 201 Location: /cobrancas/43
  2: 201 Location: /cobrancas/43
  3: 201 Location: /cobrancas/43
  estado: map[43:R$ 250,00]
```

```notes
6 = "Mapa sem trava: um pedido por vez. Em produção, uma tabela com chave única; o mapa só cobre um processo, como o Extra mostra."
```

```typescript name=repetir-com-chave.ts
const cobrancas = new Map<number, string>();
const respostasPorChave = new Map<string, string>();
let proximoId = 43;

function post(chave: string, corpo: string): string {
  const guardada = respostasPorChave.get(chave);
  if (guardada !== undefined) return guardada;
  const id = proximoId++;
  cobrancas.set(id, corpo);
  const r = `201 Location: /cobrancas/${id}`;
  respostasPorChave.set(chave, r);
  return r;
}

const chave = "7f3c9a10-pedido-981";
console.log("POST /cobrancas");
console.log(`  Idempotency-Key: ${chave}`);
for (let t = 1; t <= 3; t++)
  console.log(`  ${t}: ${post(chave, "R$ 250,00")}`);
console.log("  estado:",
  JSON.stringify(Object.fromEntries(cobrancas)));
```

```output
POST /cobrancas
  Idempotency-Key: 7f3c9a10-pedido-981
  1: 201 Location: /cobrancas/43
  2: 201 Location: /cobrancas/43
  3: 201 Location: /cobrancas/43
  estado: {"43":"R$ 250,00"}
```

```notes
2 = "Aqui é um Map. Em produção é uma tabela com chave única; o Map só protege um processo, como o Extra mostra."
```

```kotlin name=repetir_com_chave.kt
val cobrancas = sortedMapOf<Int, String>()
val respostasPorChave = mutableMapOf<String, String>()
var proximoId = 43

fun post(chave: String, corpo: String): String =
    respostasPorChave.getOrPut(chave) {
        val id = proximoId++
        cobrancas[id] = corpo
        "201 Location: /cobrancas/$id"
    }

fun main() {
    val chave = "7f3c9a10-pedido-981"
    println("POST /cobrancas")
    println("  Idempotency-Key: $chave")
    for (t in 1..3)
        println("  $t: ${post(chave, "R$ 250,00")}")
    println("  estado: $cobrancas")
}
```

```output
POST /cobrancas
  Idempotency-Key: 7f3c9a10-pedido-981
  1: 201 Location: /cobrancas/43
  2: 201 Location: /cobrancas/43
  3: 201 Location: /cobrancas/43
  estado: {43=R$ 250,00}
```

```notes
6 = "Aqui é um mapa, sem proteção para chamadas simultâneas. Em produção é uma tabela com chave única, como o Extra mostra."
```

```ruby name=repetir_com_chave.rb
class Api
  attr_reader :cobrancas

  def initialize
    @cobrancas = {}
    @respostas = {}
    @ids = (43..).each
  end

  def post(chave, corpo)
    @respostas[chave] ||= begin
      id = @ids.next
      @cobrancas[id] = corpo
      "201 Location: /cobrancas/#{id}"
    end
  end
end

api = Api.new
chave = "7f3c9a10-pedido-981"
puts "POST /cobrancas"
puts "  Idempotency-Key: #{chave}"
1.upto(3) { puts "  #{it}: #{api.post(chave, "R$ 250,00")}" }
puts "  estado: #{api.cobrancas}"
```

```output
POST /cobrancas
  Idempotency-Key: 7f3c9a10-pedido-981
  1: 201 Location: /cobrancas/43
  2: 201 Location: /cobrancas/43
  3: 201 Location: /cobrancas/43
  estado: {43 => "R$ 250,00"}
```

```notes
6 = "Um Hash sem trava: um pedido por vez. Em produção, uma tabela com chave única barra o segundo write; o Hash só cobre um processo, como o Extra mostra."
```

# O número do selo

- O 1º dígito diz quem age: 2xx certo, 3xx outro lugar, 4xx o cliente muda, 5xx o servidor falhou.
- Gateway, cache, painel e circuit breaker decidem pelo número: 200 com erro no corpo esconde a falha.
- 401 é "não sei quem você é"; 403 é "sei, e não pode"; 404 também esconde que o recurso existe.
- 400 é "nem consigo ler", 422 "li, mas não vale", 409 "o estado não deixa", 412 "seu If-Match já mudou".
- 201 com Location quando o recurso nasce; 202 quando o trabalho ainda vai acontecer.

## ideia.md

```md
# O 1º dígito diz quem age
- **2xx**: deu certo.
- **3xx**: procure em outro lugar ou use o que já tem.
- **4xx**: o cliente muda o pedido antes de tentar de novo.
- **5xx**: o servidor falhou; talvez valha repetir depois.
- **200 com erro no corpo** engana quem lê só o número.
```

```notes
3 = "304 é \"use a sua cópia\". O detalhe fica no mestre de cache HTTP da Usina."
```

```panel
kind = "table"
title = "Os pares que confundem"
caption = "Entre 400 e 422, ser consistente vale mais que a escolha. O corpo vai em Problem Details (RFC 9457)."
header = ["Par", "Diferença"]
rows = [
  ["401 / 403", "não sei quem é (com `WWW-Authenticate`) / sei, e não pode"],
  ["400 / 422", "nem consigo ler / li, mas não vale"],
  ["409 / 412", "o estado não deixa / o `If-Match` falhou"],
  ["201 / 202", "nasceu (com `Location`) / aceito, ainda vai acontecer"],
  ["429 / 503", "você pede demais / fora do ar para todos; os dois com `Retry-After`"],
]
```

## incidente-200.log

{{quiz:c3-incident-1}}

## armadilha.java

{{quiz:c3-trap-1}}

# REST não é JSON sobre HTTP

- REST é o estilo de Fielding: recursos com URI, métodos com significado fixo, servidor sem estado, respostas que dizem se vão para cache e links para as próximas ações.
- O nível 2 de Richardson (recursos, métodos e status) é onde está a maioria das APIs boas, e é ele que dá retry seguro, cache e métricas por recurso.
- O nível 3 tira do cliente as regras de estado, ao custo de complexidade. Parar no nível 2 de propósito é resposta madura.

## ideia.md

```md
# O que REST pede
**REST** (Representational State Transfer, Transferência de Estado Representacional) é o estilo de Roy Fielding, de 2000:
- Cada recurso tem uma **URI** (Uniform Resource Identifier, Identificador Uniforme de Recursos).
- **Interface uniforme**: métodos com significado fixo.
- **Sem estado**: cada pedido traz tudo o que precisa.
- Respostas dizem se podem ir para **cache**.
- **Links** para as próximas ações: HATEOAS (Hypermedia As The Engine Of Application State, Hipermídia como Motor do Estado da Aplicação).
```

```notes
5 = "É a ideia do cookie ou token do Porto: qualquer instância atende."
```

```panel
kind = "table"
title = "Modelo de maturidade de Richardson"
header = ["Nível", "Exemplo", "O que ganha"]
rows = [
  ["0", "`POST /api {\"acao\": \"pagarCobranca\"}`", "nada além do transporte: é RPC (Remote Procedure Call, Chamada de Procedimento Remoto)"],
  ["1", "`POST /cobrancas/42/pagar`", "endereços estáveis, logs e métricas por recurso"],
  ["2", "`GET /cobrancas/42`, `DELETE`, 201, 409", "cache, retry seguro, ferramentas que entendem o tráfego"],
  ["3", "`\"_links\": {\"pagar\": ...}`", "cliente menos preso às URLs e às regras de estado"],
]
```

## incidente-nivel0.log

{{quiz:c4-incident-1}}

## cobranca-hal.json

```json
{
  "id": 42,
  "valor": "100.00",
  "status": "PENDENTE",
  "_links": {
    "self":     { "href": "/cobrancas/42" },
    "pagar":    { "href": "/cobrancas/42/pagamento" },
    "cancelar": { "href": "/cobrancas/42/cancelamento" },
    "cliente":  { "href": "/clientes/7" }
  }
}
```

```notes
5 = "Paga, a cobrança perde pagar e cancelar e ganha recibo: o servidor diz o que dá para fazer agora."
```

```panel
kind = "text"
title = "A mesma cobrança, PAGA"
caption = "Formato HAL (Hypertext Application Language, Linguagem de Aplicação de Hipertexto), o que o Spring HATEOAS gera."
lines = [
  "`\"status\": \"PAGA\"`",
  "`_links`: `self`, `recibo`, `cliente`",
]
```

# Mais fundo: a chave sob fogo

- Reserve a chave antes do trabalho, com INSERT sob unicidade e status "em andamento": a 2ª requisição simultânea leva 409. Com várias instâncias, quem trava é o banco.
- Guarde com a chave um hash de método, caminho e corpo. Mesma chave com outro corpo é bug do cliente: 422.
- Sua transação não desfaz uma cobrança no provedor: repasse a chave a ele e reconcilie as chaves presas com um job.
- Guarde as chaves mais que a janela de retry (24 h é comum). Retry só em falha passageira: conectar, 408, 429, 502, 503, 504.

## armadilha.java

{{quiz:c5-trap-1}}

## Reserva.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Reserva {
    static Map<String, String> chaves =
        new ConcurrentHashMap<>();
    static List<String> cobrancas =
        new CopyOnWriteArrayList<>();
    static CountDownLatch checaram, viu;

    // checar e depois inserir: dois passos
    static String ingenua(String chave)
            throws InterruptedException {
        boolean existe = chaves.containsKey(chave);
        checaram.countDown();
        checaram.await(); // as 2 já checaram
        if (existe) return "guardada";
        cobrancas.add("R$ 250,00");
        chaves.put(chave, "CONCLUIDA");
        return "201";
    }

    // reservar antes de cobrar: um passo só
    static String comReserva(String chave)
            throws InterruptedException {
        checaram.countDown();
        checaram.await(); // chegam juntas
        var antes = chaves.putIfAbsent(chave,
            "EM_ANDAMENTO");
        if (antes != null) {
            viu.countDown();
            return "409 " + antes;
        }
        viu.await(); // a outra chega no meio
        cobrancas.add("R$ 250,00");
        chaves.put(chave, "CONCLUIDA");
        return "201";
    }

    interface Rota {
        String trata(String chave)
            throws InterruptedException;
    }

    static void rodar(String nome, Rota rota)
            throws Exception {
        chaves.clear();
        cobrancas.clear();
        checaram = new CountDownLatch(2);
        viu = new CountDownLatch(1);
        var k = "pedido-981";
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            var a = ex.submit(() -> rota.trata(k));
            var b = ex.submit(() -> rota.trata(k));
            var r = List.of(a.get(), b.get())
                .stream().sorted().toList();
            System.out.println(nome + ": "
                + cobrancas.size() + " cobrança(s) "
                + r);
        }
    }

    public static void main(String[] args)
            throws Exception {
        rodar("ingênua", Reserva::ingenua);
        rodar("reserva", Reserva::comReserva);
    }
}
```

```output
ingênua: 2 cobrança(s) [201, 201]
reserva: 1 cobrança(s) [201, 409 EM_ANDAMENTO]
```

```notes
16 = "O latch força as duas a checar antes de qualquer uma inserir: a corrida acontece em toda execução."
28 = "putIfAbsent é a UNIQUE de uma JVM só. No banco, é o INSERT que falha."
```

```python name=reserva.py
import threading
from concurrent.futures import ThreadPoolExecutor

chaves: dict[str, list[str]] = {}
cobrancas: list[str] = []
checaram = threading.Barrier(2)
viu = threading.Event()


# checar e depois inserir: dois passos
def ingenua(chave: str) -> str:
    existe = chave in chaves
    checaram.wait()  # as 2 já checaram
    if existe:
        return "guardada"
    cobrancas.append("R$ 250,00")
    chaves[chave] = ["CONCLUIDA"]
    return "201"


# reservar antes de cobrar: um passo só
def com_reserva(chave: str) -> str:
    checaram.wait()  # chegam juntas
    minha = ["EM_ANDAMENTO"]
    atual = chaves.setdefault(chave, minha)
    if atual is not minha:
        viu.set()
        return f"409 {atual[0]}"
    viu.wait()  # a outra chega no meio
    cobrancas.append("R$ 250,00")
    minha[0] = "CONCLUIDA"
    return "201"


def rodar(nome, rota) -> None:
    chaves.clear()
    cobrancas.clear()
    viu.clear()
    k = "pedido-981"
    with ThreadPoolExecutor(max_workers=2) as ex:
        r = sorted(ex.map(rota, [k, k]))
    print(f"{nome}: {len(cobrancas)} cobrança(s)",
          f"[{', '.join(r)}]")


rodar("ingênua", ingenua)
rodar("reserva", com_reserva)
```

```output
ingênua: 2 cobrança(s) [201, 201]
reserva: 1 cobrança(s) [201, 409 EM_ANDAMENTO]
```

```notes
13 = "A barreira faz as duas checarem antes de qualquer uma inserir: a corrida acontece em toda execução."
25 = "setdefault com chave str é a UNIQUE de um processo só. No banco, é o INSERT que falha."
```

```go name=reserva.go
package main

import (
	"fmt"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
)

var (
	chaves    sync.Map
	cobrancas atomic.Int32
	checaram  sync.WaitGroup
	viu       chan struct{}
)

// checar e depois inserir: dois passos
func ingenua(chave string) string {
	_, existe := chaves.Load(chave)
	checaram.Done()
	checaram.Wait() // as 2 já checaram
	if existe {
		return "guardada"
	}
	cobrancas.Add(1)
	chaves.Store(chave, "CONCLUIDA")
	return "201"
}

// reservar antes de cobrar: um passo só
func comReserva(chave string) string {
	checaram.Done()
	checaram.Wait() // chegam juntas
	antes, achou := chaves.LoadOrStore(chave,
		"EM_ANDAMENTO")
	if achou {
		close(viu)
		return "409 " + antes.(string)
	}
	<-viu // a outra chega no meio
	cobrancas.Add(1)
	chaves.Store(chave, "CONCLUIDA")
	return "201"
}

func rodar(nome string, rota func(string) string) {
	chaves.Clear()
	cobrancas.Store(0)
	checaram.Add(2)
	viu = make(chan struct{})
	r := make([]string, 2)
	var wg sync.WaitGroup
	for i := range r {
		wg.Go(func() { r[i] = rota("pedido-981") })
	}
	wg.Wait()
	slices.Sort(r)
	fmt.Printf("%s: %d cobrança(s) [%s]\n",
		nome, cobrancas.Load(),
		strings.Join(r, ", "))
}

func main() {
	rodar("ingênua", ingenua)
	rodar("reserva", comReserva)
}
```

```output
ingênua: 2 cobrança(s) [201, 201]
reserva: 1 cobrança(s) [201, 409 EM_ANDAMENTO]
```

```notes
22 = "O Wait força as duas a checar antes de qualquer uma inserir: a corrida acontece em toda execução."
35 = "LoadOrStore é a UNIQUE de um processo só. No banco, é o INSERT que falha."
```

```typescript name=reserva.ts
const chaves = new Map<string, string>();
const cobrancas: string[] = [];

// cada chamada espera aqui até chegarem n
function barreira(n: number): () => Promise<void> {
  const porta = Promise.withResolvers<void>();
  return () => {
    if (--n === 0) porta.resolve();
    return porta.promise;
  };
}
let chegaram = barreira(2);
let viu = Promise.withResolvers<void>();

// checar e depois inserir: dois passos
async function ingenua(chave: string): Promise<string> {
  const existe = chaves.has(chave);
  await chegaram(); // as duas já checaram
  if (existe) return "guardada";
  cobrancas.push("R$ 250,00");
  chaves.set(chave, "CONCLUIDA");
  return "201";
}

// reservar antes de cobrar: um passo só
async function reservar(chave: string): Promise<string> {
  await chegaram(); // chegam juntas
  const antes = chaves.get(chave);
  if (antes !== undefined) {
    viu.resolve();
    return `409 ${antes}`;
  }
  chaves.set(chave, "EM_ANDAMENTO");
  await viu.promise; // a outra chega no meio
  cobrancas.push("R$ 250,00");
  chaves.set(chave, "CONCLUIDA");
  return "201";
}

async function rodar(nome: string,
    rota: (chave: string) => Promise<string>) {
  chaves.clear();
  cobrancas.length = 0;
  chegaram = barreira(2);
  viu = Promise.withResolvers<void>();
  const k = "pedido-981";
  const r = await Promise.all([rota(k), rota(k)]);
  console.log(`${nome}: ${cobrancas.length} cobrança(s) `
    + `[${r.sort().join(", ")}]`);
}

await rodar("ingênua", ingenua);
await rodar("reserva", reservar);
```

```output
ingênua: 2 cobrança(s) [201, 201]
reserva: 1 cobrança(s) [201, 409 EM_ANDAMENTO]
```

```notes
18 = "A barreira faz as duas checarem antes de qualquer uma inserir: a corrida acontece em toda execução."
28 = "Sem `await` entre este get e o set: nenhum outro pedido deste processo entra no meio. É a UNIQUE de um processo só; no banco, é o INSERT que falha."
```

```kotlin name=reserva.kt
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.*

val chaves = ConcurrentHashMap<String, String>()
val cobrancas = CopyOnWriteArrayList<String>()

// segura cada corrotina até todas chegarem
class Barreira(partes: Int) {
    private val faltam = AtomicInteger(partes)
    private val aberta = CompletableDeferred<Unit>()

    suspend fun aguardar() {
        if (faltam.decrementAndGet() == 0)
            aberta.complete(Unit)
        aberta.await()
    }
}

lateinit var checaram: Barreira
lateinit var viu: CompletableDeferred<Unit>

// checar e depois inserir: dois passos
suspend fun ingenua(chave: String): String {
    val existe = chaves.containsKey(chave)
    checaram.aguardar() // as 2 já checaram
    if (existe) return "guardada"
    cobrancas += "R$ 250,00"
    chaves[chave] = "CONCLUIDA"
    return "201"
}

// reservar antes de cobrar: um passo só
suspend fun comReserva(chave: String): String {
    checaram.aguardar() // chegam juntas
    val antes =
        chaves.putIfAbsent(chave, "EM_ANDAMENTO")
    if (antes != null) {
        viu.complete(Unit)
        return "409 $antes"
    }
    viu.await() // a outra chega no meio
    cobrancas += "R$ 250,00"
    chaves[chave] = "CONCLUIDA"
    return "201"
}

suspend fun rodar(
    nome: String,
    rota: suspend (String) -> String,
) {
    chaves.clear()
    cobrancas.clear()
    checaram = Barreira(2)
    viu = CompletableDeferred()
    val r = coroutineScope {
        List(2) {
            async(Dispatchers.Default) {
                rota("pedido-981")
            }
        }.awaitAll()
    }.sorted()
    println("$nome: ${cobrancas.size} cobrança(s) $r")
}

fun main() = runBlocking {
    rodar("ingênua", ::ingenua)
    rodar("reserva", ::comReserva)
}
```

```output
ingênua: 2 cobrança(s) [201, 201]
reserva: 1 cobrança(s) [201, 409 EM_ANDAMENTO]
```

```notes
27 = "A barreira obriga as duas a checar antes de qualquer uma inserir: a corrida acontece em toda execução."
38 = "O putIfAbsent é o UNIQUE de um processo só. No banco, é o INSERT que falha."
```

```ruby name=reserva.rb
class Loja
  attr_reader :cobrancas

  def initialize
    @chaves = {}
    @cobrancas = []
    @trava = Mutex.new
  end

  # verifica e depois insere: dois passos
  def ingenua(chave, porta)
    existe = @chaves.key?(chave)
    porta.call # as duas já verificaram
    return "guardada" if existe

    cobrar(chave)
  end

  # reserva antes de cobrar: um passo só
  def com_reserva(chave, porta, viu)
    porta.call # chegam juntas
    antes = reservar(chave)
    if antes
      viu << true
      return "409 #{antes}"
    end
    viu.pop # a outra chega no meio
    cobrar(chave)
  end

  private

  def reservar(chave)
    @trava.synchronize do
      @chaves[chave].tap { @chaves[chave] ||= :em_andamento }
    end
  end

  def cobrar(chave)
    @cobrancas << "R$ 250,00"
    @chaves[chave] = :concluida
    "201"
  end
end

# segura cada thread até chegarem `total` delas
def barreira(total)
  chegaram = Thread::Queue.new
  aberta = Thread::Queue.new
  lambda do
    chegaram << true
    aberta.close if chegaram.size == total
    aberta.pop
  end
end

def rodar(nome)
  loja = Loja.new
  porta = barreira(2)
  threads = Array.new(2) do
    Thread.new { yield(loja, "pedido-981", porta) }
  end
  respostas = threads.map(&:value).sort.join(", ")
  puts "#{nome}: #{loja.cobrancas.size} cobrança(s) [#{respostas}]"
end

rodar("ingênua") { |loja, chave, porta| loja.ingenua(chave, porta) }
viu = Thread::Queue.new
rodar("reserva") do |loja, chave, porta|
  loja.com_reserva(chave, porta, viu)
end
```

```output
ingênua: 2 cobrança(s) [201, 201]
reserva: 1 cobrança(s) [201, 409 em_andamento]
```

```notes
13 = "A barreira força a corrida em toda execução."
35 = "`||=` dentro do `Mutex` é o UNIQUE de um processo só. No banco, é o INSERT que falha."
```

## incidente-presa.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# Fechar as pontas da chave
- Guarde com a chave um **fingerprint**: hash de método, caminho e corpo. Mesma chave, outro fingerprint: **422**.
- Endpoint que exige chave e não a recebeu: **400**.
- Validade **maior que a janela de retry** do cliente: coluna de data + job de limpeza, ou TTL (Time To Live, Tempo de Vida) no Redis.
- Expirou, a chave conta como nova: o cliente nunca reusa uma chave.
```

```notes
2 = "Os códigos 409 e 422 vêm do rascunho da IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) do cabeçalho Idempotency-Key."
```

```panel
kind = "table"
title = "Quais falhas merecem retry"
header = ["Falha", "Repetir?", "Por quê"]
rows = [
  ["falha ao conectar", "sim, até POST", "nada chegou ao servidor"],
  ["read timeout", "só idempotente ou com chave", "o servidor pode ter feito"],
  ["408, 429, 502, 503, 504", "sim, com espera; POST só com chave", "o proxy pode ter repassado e o servidor ter feito"],
  ["outros 4xx", "não", "vão falhar igual"],
]
```
