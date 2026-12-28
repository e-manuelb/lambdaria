+++
title = "Idempotência em pagamentos"
npc = "Kai"
hello = [
  "Ei! Aqui na Central toda chamada pode chegar duas vezes.",
  "Clique duplo, retry, fila, webhook... Bora aprender a cobrar uma vez só?",
]
after = "Chave nasce uma vez, antes da primeira tentativa. Tatua isso!"

[techniques.idempotency-key]
name = "Chave de idempotência"
desc = "Uma chave por operação, gravada antes de cobrar e reenviada igual em todo retry."

[techniques.dedupe-by-event-id]
name = "Dedupe por event_id"
desc = "Guarda o id de cada evento processado e ignora as reentregas."

[techniques.state-machine]
name = "Máquina de estados"
desc = "O pagamento só anda para a frente, e repetir a mesma transição não faz nada."
+++

# A chave que lembra

- Em pagamento toda chamada pode chegar duas vezes. Idempotente é repetir sem mudar o efeito: cobrar uma vez só.
- O cliente gera uma chave por operação e a reusa em todo retry. O servidor grava a chave antes de cobrar, de forma atômica.
- Chave repetida com o mesmo corpo devolve a resposta guardada (replay), em andamento dá 409 e corpo diferente dá 422.

## ideia.md

```md
# A chave que lembra
- O app cobra R$ 49,90, a resposta se perde e ele tenta de novo: uma ou duas cobranças?
- Na **API** (Application Programming Interface, Interface de Programação de Aplicações), toda chamada pode chegar duas vezes: clique duplo, retry do app ou do proxy.
- Como a senha do guichê: voltou com ela, ganha o mesmo comprovante.
- O cliente gera **uma chave por operação**, um **UUID** (Universally Unique Identifier, Identificador Único Universal), no cabeçalho `Idempotency-Key` do **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). Reusa em todo retry.
- O servidor grava a chave **antes** de cobrar, com o hash do corpo. Depois de cobrar, guarda a resposta.
```

```notes
6 = "Atômico é INSERT numa tabela com chave única, um put-if-absent atômico ou SET NX no Redis: só um consegue."
```

```panel
kind = "table"
title = "O que o servidor encontra"
caption = "A chave expira em ~24 h. Sem chave num POST de pagamento: 400."
header = ["Encontra", "Responde"]
rows = [
  ["nada", "grava \"em andamento\" e processa"],
  ["em andamento", "409 Conflict"],
  ["concluída, mesmo hash", "200 com a resposta guardada"],
  ["hash diferente", "422"],
]
```

## Idempotencia.java

```java
import java.util.*;
import java.util.concurrent.*;

public class Idempotencia {
    // resposta null = ainda em andamento
    record Reg(int hashCorpo, String resposta) {}
    static Map<String, Reg> chaves =
        new ConcurrentHashMap<>();
    static int cobrancas = 0;

    static String pagar(String chave, String corpo) {
        int h = corpo.hashCode();
        // grava a chave ANTES do efeito, de forma atômica
        Reg r = chaves.putIfAbsent(chave,
            new Reg(h, null));
        if (r != null) {
            if (r.hashCorpo() != h)
                return "422 outro corpo";
            if (r.resposta() == null)
                return "409 em andamento";
            return "200 " + r.resposta() + " (replay)";
        }
        // efeito: cobrar
        String resp = "ch_" + (++cobrancas);
        chaves.put(chave, new Reg(h, resp));
        return "201 " + resp;
    }

    public static void main(String[] args) {
        // a chave nasce uma vez, antes da 1ª tentativa
        String chave = "k-123";
        System.out.println(pagar(chave, "valor=4990"));
        System.out.println(pagar(chave, "valor=4990"));
        System.out.println(pagar(chave, "valor=9990"));
        System.out.println("cobranças: " + cobrancas);
    }
}
```

```output
201 ch_1
200 ch_1 (replay)
422 outro corpo
cobranças: 1
```

```notes
12 = "Na vida real, o hash é um SHA-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo canônico."
14 = "Só uma thread grava. A outra recebe o registro que já existe."
19 = "Resposta nula: outra cópia ainda processa. O cliente espera e repete com a mesma chave."
```

```kotlin name=idempotencia.kt
import java.util.concurrent.ConcurrentHashMap

// resposta null = ainda em andamento
data class Reg(val hashCorpo: Int, val resposta: String?)

val chaves = ConcurrentHashMap<String, Reg>()
var cobrancas = 0

fun pagar(chave: String, corpo: String): String {
    val h = corpo.hashCode()
    // grava a chave ANTES do efeito, de forma atômica
    val r = chaves.putIfAbsent(chave, Reg(h, null))
    if (r != null) {
        if (r.hashCorpo != h) return "422 outro corpo"
        val salva = r.resposta ?: return "409 em andamento"
        return "200 $salva (replay)"
    }
    // efeito: cobrar
    val resp = "ch_${++cobrancas}"
    chaves[chave] = Reg(h, resp)
    return "201 $resp"
}

fun main() {
    // a chave nasce uma vez, antes da 1ª tentativa
    val chave = "k-123"
    println(pagar(chave, "valor=4990"))
    println(pagar(chave, "valor=4990"))
    println(pagar(chave, "valor=9990"))
    println("cobranças: $cobrancas")
}
```

```output
201 ch_1
200 ch_1 (replay)
422 outro corpo
cobranças: 1
```

```notes
10 = "Na vida real, o hash é um SHA-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo canônico."
12 = "Só uma thread grava. A outra recebe o registro que já existe."
15 = "Resposta nula: outra cópia ainda processa. O cliente espera e repete com a mesma chave."
```

```python name=idempotencia.py
import hashlib
import threading
from dataclasses import dataclass


@dataclass
class Reg:
    hash_corpo: str
    resposta: str | None = None  # None: em andamento


chaves = {}
trava = threading.Lock()
cobrancas = []


def pagar(chave, corpo):
    h = hashlib.sha256(corpo.encode()).hexdigest()
    # grava a chave ANTES do efeito, de forma atômica
    with trava:
        r = chaves.get(chave)
        if r is None:
            novo = chaves[chave] = Reg(h)
    if r is not None:
        if r.hash_corpo != h:
            return "422 outro corpo"
        if r.resposta is None:
            return "409 em andamento"
        return f"200 {r.resposta} (replay)"
    cobrancas.append(corpo)  # efeito: cobrar
    novo.resposta = f"ch_{len(cobrancas)}"
    return f"201 {novo.resposta}"


# a chave nasce uma vez, antes da 1ª tentativa
chave = "k-123"
print(pagar(chave, "valor=4990"))
print(pagar(chave, "valor=4990"))
print(pagar(chave, "valor=9990"))
print(f"cobranças: {len(cobrancas)}")
```

```output
201 ch_1
200 ch_1 (replay)
422 outro corpo
cobranças: 1
```

```notes
18 = "SHA-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo; na vida real, do canônico."
20 = "Só uma thread grava. A outra recebe o registro que já existe."
27 = "Sem resposta ainda: outra cópia está processando. O cliente espera e repete com a mesma chave."
```

```go name=idempotencia.go
package main

import (
	"crypto/sha256"
	"fmt"
	"sync"
	"sync/atomic"
)

// resposta vazia = ainda em andamento
type Reg struct {
	hashCorpo [32]byte
	resposta  string
}

var chaves sync.Map
var cobrancas atomic.Int64

func pagar(chave, corpo string) string {
	h := sha256.Sum256([]byte(corpo))
	// grava a chave ANTES do efeito, de forma atômica
	v, existe := chaves.LoadOrStore(chave, Reg{hashCorpo: h})
	if existe {
		r := v.(Reg)
		if r.hashCorpo != h {
			return "422 outro corpo"
		}
		if r.resposta == "" {
			return "409 em andamento"
		}
		return "200 " + r.resposta + " (replay)"
	}
	// efeito: cobrar
	resp := fmt.Sprintf("ch_%d", cobrancas.Add(1))
	chaves.Store(chave, Reg{h, resp})
	return "201 " + resp
}

func main() {
	// a chave nasce uma vez, antes da 1ª tentativa
	chave := "k-123"
	fmt.Println(pagar(chave, "valor=4990"))
	fmt.Println(pagar(chave, "valor=4990"))
	fmt.Println(pagar(chave, "valor=9990"))
	fmt.Println("cobranças:", cobrancas.Load())
}
```

```output
201 ch_1
200 ch_1 (replay)
422 outro corpo
cobranças: 1
```

```notes
20 = "SHA-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo. Na vida real, da forma canônica."
22 = "Só uma goroutine grava. As outras recebem o registro que já existe."
28 = "Resposta vazia: outra cópia ainda processa. O cliente espera e repete com a mesma chave."
```

```typescript name=idempotencia.ts
import { createHash } from "node:crypto";

// sem resposta = ainda em andamento
type Reg = { hash: string; resposta?: string };
const chaves = new Map<string, Reg>();
let cobrancas = 0;

async function pagar(chave: string, corpo: string) {
  const hash = createHash("sha256")
    .update(corpo).digest("hex");
  const r = chaves.get(chave);
  if (r) {
    if (r.hash !== hash) return "422 outro corpo";
    if (!r.resposta) return "409 em andamento";
    return "200 " + r.resposta + " (replay)";
  }
  // grava a chave ANTES do efeito, sem await no meio
  chaves.set(chave, { hash });
  // efeito: cobrar
  const resposta = await Promise.resolve(
    "ch_" + (++cobrancas));
  chaves.set(chave, { hash, resposta });
  return "201 " + resposta;
}

// a chave nasce uma vez, antes da 1ª tentativa
const chave = "k-123";
console.log(await pagar(chave, "valor=4990"));
console.log(await pagar(chave, "valor=4990"));
console.log(await pagar(chave, "valor=9990"));
console.log("cobranças: " + cobrancas);
export {};
```

```output
201 ch_1
200 ch_1 (replay)
422 outro corpo
cobranças: 1
```

```notes
9 = "O hash é SHA-256 (Secure Hash Algorithm). Em produção, sobre o corpo canônico."
14 = "Sem resposta: outra cópia ainda processa. O cliente espera e repete com a mesma chave."
18 = "Sem `await` entre o `get` e o `set`, nenhum outro pedido entra no meio. Vale para um processo só."
```

```csharp name=Idempotencia.cs
using System.Collections.Concurrent;
using System.Security.Cryptography;
using System.Text;

var chaves = new ConcurrentDictionary<string, Reg>();
var cobrancas = 0;

// a chave nasce uma vez, antes da 1a tentativa
var k = "k-123";
Console.WriteLine(Pagar(k, "valor=4990"));
Console.WriteLine(Pagar(k, "valor=4990"));
Console.WriteLine(Pagar(k, "valor=9990"));
Console.WriteLine($"cobrancas: {cobrancas}");

string Pagar(string chave, string corpo)
{
    var hash = Convert.ToHexString(
        SHA256.HashData(Encoding.UTF8.GetBytes(corpo)));
    // grava a chave ANTES do efeito, de forma atomica
    var minha = new Reg(hash, null);
    if (!chaves.TryAdd(chave, minha))
    {
        var r = chaves[chave];
        if (r.HashCorpo != hash)
            return "422 outro corpo";
        if (r.Resposta is null)
            return "409 em andamento";
        return $"200 {r.Resposta} (replay)";
    }
    // efeito: cobrar
    var resposta = $"ch_{Interlocked.Increment(ref cobrancas)}";
    chaves[chave] = minha with { Resposta = resposta };
    return $"201 {resposta}";
}

// resposta null = ainda em andamento
record Reg(string HashCorpo, string? Resposta);
```

```output
201 ch_1
200 ch_1 (replay)
422 outro corpo
cobrancas: 1
```

```notes
18 = "Na vida real, o hash é um SHA-256 (Secure Hash Algorithm, Algoritmo de Hash Seguro) do corpo canônico."
21 = "TryAdd é atômico: só um chamador grava. Os outros leem o registro que já existe."
26 = "Resposta nula: outra cópia ainda processa. O cliente espera e repete com a mesma chave."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Timeout é "não sei"

- Timeout não é falha: a cobrança pode ter ocorrido e só a resposta se perdeu. Marco PENDENTE e consulto o adquirente antes de repetir.
- Repasso a chave ao adquirente, e o lançamento no ledger usa um id derivado dela.
- A chave do cliente dá o replay, e uma constraint única do domínio é a rede de segurança se o cliente errar.

## ideia.md

```md
# A falha no meio
- Pior caso: cobrei no adquirente e caí antes de gravar a resposta.
- **Repasse a chave** ao adquirente: Stripe e Adyen deduplicam por ela. O lançamento no ledger usa um id derivado da chave.
- Timeout vira **PENDENTE**: consulte pela chave e só repita, com a mesma chave, se ele não cobrou.
- Uma **constraint única do domínio**, como uma captura por pedido, é a rede de segurança se o cliente errar a chave.
```

```notes
5 = "Baixa de boleto e Pix: o nosso número e o end-to-end id já são chaves naturais. Arquivo processado duas vezes não dá baixa dupla."
```

```panel
kind = "flow"
title = "Queda no meio do caminho"
steps = [
  "grava a chave: em andamento",
  "cobra no adquirente, com a chave",
  "o servidor cai aqui",
  "retry com a mesma chave",
  "o adquirente reconhece a chave",
]
```

## incidente-timeout.log

{{quiz:c2-incident-1}}

## QuedaNoMeio.java

```java
import java.util.*;
import java.util.concurrent.*;

public class QuedaNoMeio {
    static Map<String, String> adquirente =
        new HashMap<>();
    static Map<String, String> resposta =
        new ConcurrentHashMap<>();
    static int cobrancas = 0;

    // o adquirente deduplica pela chave
    static String cobrar(String chave) {
        return adquirente.computeIfAbsent(chave,
            k -> "ch_" + (++cobrancas));
    }

    static String pagar(String chave, boolean cai) {
        var antes = resposta.putIfAbsent(chave, "");
        if (antes != null && !antes.isEmpty())
            return "200 " + antes + " (replay)";
        // novo, ou em andamento de uma cópia que caiu
        String ch = cobrar(chave);
        if (cai) throw new IllegalStateException();
        resposta.put(chave, ch);
        return "201 " + ch;
    }

    public static void main(String[] args) {
        try {
            pagar("k-1", true);
        } catch (IllegalStateException e) {
            System.out.println("1ª tentativa: caiu "
                + "depois de cobrar");
        }
        var r = pagar("k-1", false);
        System.out.println("retry: " + r);
        System.out.println("cobranças no adquirente: "
            + cobrancas);
    }
}
```

```output
1ª tentativa: caiu depois de cobrar
retry: 201 ch_1
cobranças no adquirente: 1
```

```notes
13 = "Sem repassar a chave, o adquirente cobraria de novo e o total seria 2."
22 = "A chave ficou \"em andamento\" porque a cópia caiu. Aqui o prazo da trava já venceu. Antes dele, seria 409."
```

```kotlin name=queda_no_meio.kt
import java.util.concurrent.ConcurrentHashMap

val adquirente = mutableMapOf<String, String>()
val resposta = ConcurrentHashMap<String, String>()
var cobrancas = 0

// o adquirente deduplica pela chave
fun cobrar(chave: String): String =
    adquirente.getOrPut(chave) { "ch_${++cobrancas}" }

fun pagar(chave: String, cai: Boolean): String {
    val antes = resposta.putIfAbsent(chave, "")
    if (!antes.isNullOrEmpty())
        return "200 $antes (replay)"
    // novo, ou em andamento de uma cópia que caiu
    val ch = cobrar(chave)
    check(!cai)
    resposta[chave] = ch
    return "201 $ch"
}

fun main() {
    try {
        pagar("k-1", true)
    } catch (e: IllegalStateException) {
        println("1ª tentativa: caiu depois de cobrar")
    }
    println("retry: ${pagar("k-1", false)}")
    println("cobranças no adquirente: $cobrancas")
}
```

```output
1ª tentativa: caiu depois de cobrar
retry: 201 ch_1
cobranças no adquirente: 1
```

```notes
9 = "Sem repassar a chave, o adquirente cobraria de novo e o total seria 2."
16 = "A chave ficou \"em andamento\" porque a cópia caiu. Aqui o prazo da trava já venceu. Antes dele, seria 409."
```

```python name=queda_no_meio.py
adquirente = {}
resposta = {}


# o adquirente deduplica pela chave
def cobrar(chave):
    return adquirente.setdefault(
        chave, f"ch_{len(adquirente) + 1}")


def pagar(chave, cai):
    antes = resposta.setdefault(chave, "")
    if antes:
        return f"200 {antes} (replay)"
    # novo, ou em andamento de uma cópia que caiu
    ch = cobrar(chave)
    if cai:
        raise ConnectionError
    resposta[chave] = ch
    return f"201 {ch}"


try:
    pagar("k-1", True)
except ConnectionError:
    print("1ª tentativa: caiu depois de cobrar")
print(f"retry: {pagar('k-1', False)}")
print(f"cobranças no adquirente: {len(adquirente)}")
```

```output
1ª tentativa: caiu depois de cobrar
retry: 201 ch_1
cobranças no adquirente: 1
```

```notes
7 = "Sem repassar a chave, o adquirente cobraria de novo e o total seria 2."
16 = "A cópia caiu e a trava já venceu. Antes do prazo, seria 409."
```

```go name=queda_no_meio.go
package main

import (
	"errors"
	"fmt"
	"sync"
)

var adquirente = map[string]string{}
var resposta sync.Map
var cobrancas int

var errQueda = errors.New("caiu")

// o adquirente deduplica pela chave
func cobrar(chave string) string {
	if ch, ok := adquirente[chave]; ok {
		return ch
	}
	cobrancas++
	adquirente[chave] = fmt.Sprintf("ch_%d", cobrancas)
	return adquirente[chave]
}

func pagar(chave string, cai bool) (string, error) {
	antes, existe := resposta.LoadOrStore(chave, "")
	if existe && antes != "" {
		return fmt.Sprintf("200 %s (replay)", antes), nil
	}
	// novo, ou em andamento de uma cópia que caiu
	ch := cobrar(chave)
	if cai {
		return "", errQueda
	}
	resposta.Store(chave, ch)
	return "201 " + ch, nil
}

func main() {
	if _, err := pagar("k-1", true); err != nil {
		fmt.Println("1ª tentativa: caiu depois de cobrar")
	}
	r, err := pagar("k-1", false)
	if err != nil {
		panic(err)
	}
	fmt.Println("retry:", r)
	fmt.Println("cobranças no adquirente:", cobrancas)
}
```

```output
1ª tentativa: caiu depois de cobrar
retry: 201 ch_1
cobranças no adquirente: 1
```

```notes
17 = "Sem repassar a chave, o adquirente cobraria de novo e o total seria 2."
30 = "A chave ficou \"em andamento\" porque a cópia caiu. Aqui o prazo da trava já venceu. Antes dele, seria 409."
```

```typescript name=queda_no_meio.ts
const adquirente = new Map<string, string>();
const respostas = new Map<string, string>();
let cobrancas = 0;

// o adquirente deduplica pela chave
function cobrar(chave: string) {
  let ch = adquirente.get(chave);
  if (ch === undefined) {
    ch = "ch_" + (++cobrancas);
    adquirente.set(chave, ch);
  }
  return ch;
}

function pagar(chave: string, cai: boolean) {
  const antes = respostas.get(chave);
  if (antes) return "200 " + antes + " (replay)";
  // novo, ou em andamento de uma cópia que caiu
  respostas.set(chave, "");
  const ch = cobrar(chave);
  if (cai) throw new Error("caiu");
  respostas.set(chave, ch);
  return "201 " + ch;
}

try {
  pagar("k-1", true);
} catch {
  console.log("1ª tentativa: caiu depois de cobrar");
}
console.log("retry: " + pagar("k-1", false));
console.log("cobranças no adquirente: " + cobrancas);
```

```output
1ª tentativa: caiu depois de cobrar
retry: 201 ch_1
cobranças no adquirente: 1
```

```notes
7 = "Sem repassar a chave, o adquirente cobra de novo e o total é 2."
20 = "A chave ficou \"em andamento\" porque a cópia caiu. Aqui o prazo do lock já venceu; antes dele, 409."
```

```csharp name=QuedaNoMeio.cs
using System.Collections.Concurrent;

var adquirente = new Dictionary<string, string>();
var respostas = new ConcurrentDictionary<string, string>();

try
{
    Pagar("k-1", cai: true);
}
catch (InvalidOperationException)
{
    Console.WriteLine("1a tentativa: caiu depois de cobrar");
}
Console.WriteLine($"retry: {Pagar("k-1", cai: false)}");
Console.WriteLine($"cobrancas no adquirente: {adquirente.Count}");

// o adquirente deduplica pela chave
string Cobrar(string chave)
{
    if (!adquirente.TryGetValue(chave, out var id))
        adquirente[chave] = id = $"ch_{adquirente.Count + 1}";
    return id;
}

string Pagar(string chave, bool cai)
{
    var antes = respostas.GetOrAdd(chave, "");
    if (antes != "")
        return $"200 {antes} (replay)";
    // novo, ou em andamento de uma copia que caiu
    var cobranca = Cobrar(chave);
    if (cai)
        throw new InvalidOperationException();
    respostas[chave] = cobranca;
    return $"201 {cobranca}";
}
```

```output
1a tentativa: caiu depois de cobrar
retry: 201 ch_1
cobrancas no adquirente: 1
```

```notes
31 = "Sem repassar a chave, o adquirente cobraria de novo e o total seria 2."
27 = "A chave ficou \"em andamento\" porque a cópia caiu. Aqui o prazo da trava já venceu. Antes dele, seria 409."
```

```panel
kind = "list"
track = "java"
title = "No Spring"
items = [
  "Um filtro (`OncePerRequestFilter`) ou aspecto lê o cabeçalho. Sem chave num POST, 400.",
  "A chave vai numa tabela com chave única, na mesma transação do lançamento interno.",
  "Redis `SET NX` com prazo só se aceitar perder a atomicidade com o banco.",
]
```

```panel
kind = "list"
track = "python"
title = "No FastAPI"
items = [
  "`Header(default=None)` lê a chave. POST sem ela: 400.",
  "Grave-a como única, junto do lançamento.",
  "`dict` com `threading.Lock` vale só num processo.",
]
```

```panel
kind = "list"
track = "csharp"
title = "No ASP.NET Core"
items = [
  "Um filtro de endpoint (`IEndpointFilter`) ou middleware lê o cabeçalho. Sem chave num POST, 400.",
  "A chave vai numa tabela com índice único, na mesma transação do lançamento interno.",
  "Um `ConcurrentDictionary` vale só num processo.",
]
```

# O pagamento só anda para a frente

- Pagamento é máquina de estados: repetir a transição é nada a fazer, e a ilegal lança exceção.
- No banco, o UPDATE leva o estado esperado no WHERE: 0 linhas afetadas quer dizer que outro já fez.
- Webhook chega pelo menos uma vez, duplicado e fora de ordem: verifico a assinatura, deduplico pelo id e só deixo o id marcado se a transição foi aplicada: na mesma transação, ou removendo-o se falhar.

## ideia.md

```md
# O pagamento só anda para a frente
- Como a encomenda dos Correios: postada, em trânsito, entregue. Não volta.
- CRIADO, AUTORIZADO, CAPTURADO, e a saída ESTORNADO. Cada estado declara os **próximos**.
- **Repetir** a transição é "nada a fazer". **Transição ilegal** lança exceção.
- No banco, o `UPDATE` em **SQL** (Structured Query Language, Linguagem de Consulta Estruturada) leva o estado esperado na condição.
- O **webhook** chega pelo menos uma vez, duplicado e fora de ordem. Verifique a assinatura **HMAC** (Hash-based Message Authentication Code, Código de Autenticação de Mensagem baseado em Hash), deduplique pelo id e responda 2xx rápido.
```

```notes
6 = "Assinatura HMAC primeiro: sem ela, qualquer um captura um pagamento com um POST."
```

```panel
kind = "flow"
title = "Os estados"
caption = "FALHOU sai de CRIADO ou AUTORIZADO. FALHOU e ESTORNADO são terminais."
steps = [
  "CRIADO",
  "AUTORIZADO",
  "CAPTURADO",
  "ESTORNADO",
]
```

```panel
kind = "text"
title = "No banco"
lines = [
  "`UPDATE pagamento SET status = 'CAPTURADO', versao = versao + 1 WHERE id = ? AND status = 'AUTORIZADO'`",
  "Linhas afetadas 1: fiz. 0: alguém fez antes, ou o estado não permite.",
]
```

## Pagamento.java

```java
import java.util.*;

public class Pagamento {
    enum Status {
        CRIADO, AUTORIZADO, CAPTURADO, FALHOU, ESTORNADO;

        Set<Status> proximos() {
            return switch (this) {
                case CRIADO ->
                    EnumSet.of(AUTORIZADO, FALHOU);
                case AUTORIZADO ->
                    EnumSet.of(CAPTURADO, FALHOU);
                case CAPTURADO -> EnumSet.of(ESTORNADO);
                case FALHOU, ESTORNADO ->
                    EnumSet.noneOf(Status.class);
            };
        }
    }

    Status status = Status.CRIADO;
    int versao = 0;

    synchronized boolean mudar(Status novo) {
        if (status == novo) return false;
        if (!status.proximos().contains(novo))
            throw new IllegalStateException(
                status + " → " + novo + " ilegal");
        status = novo;
        versao++;
        return true;
    }

    public static void main(String[] args) {
        var p = new Pagamento();
        var a = Status.AUTORIZADO;
        System.out.println("CRIADO → AUTORIZADO: "
            + p.mudar(a));
        System.out.println("de novo: " + p.mudar(a)
            + ", versão " + p.versao);
        try {
            p.mudar(Status.ESTORNADO);
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
CRIADO → AUTORIZADO: true
de novo: false, versão 1
AUTORIZADO → ESTORNADO ilegal
```

```notes
8 = "Sem default: um estado novo no enum vira erro de compilação aqui."
23 = "Em produção, quem garante isso é o banco, com o UPDATE condicional."
24 = "É isto que torna o webhook duplicado inofensivo."
```

```kotlin name=pagamento.kt
enum class Status {
    CRIADO, AUTORIZADO, CAPTURADO, FALHOU, ESTORNADO;

    fun proximos(): Set<Status> = when (this) {
        CRIADO -> setOf(AUTORIZADO, FALHOU)
        AUTORIZADO -> setOf(CAPTURADO, FALHOU)
        CAPTURADO -> setOf(ESTORNADO)
        FALHOU, ESTORNADO -> emptySet()
    }
}

class Pagamento {
    var status = Status.CRIADO
        private set
    var versao = 0
        private set

    @Synchronized
    fun mudar(novo: Status): Boolean {
        if (status == novo) return false
        check(novo in status.proximos()) {
            "$status → $novo ilegal"
        }
        status = novo
        versao++
        return true
    }
}

fun main() {
    val p = Pagamento()
    val a = Status.AUTORIZADO
    println("CRIADO → AUTORIZADO: ${p.mudar(a)}")
    println("de novo: ${p.mudar(a)}, versão ${p.versao}")
    try {
        p.mudar(Status.ESTORNADO)
    } catch (e: IllegalStateException) {
        println(e.message)
    }
}
```

```output
CRIADO → AUTORIZADO: true
de novo: false, versão 1
AUTORIZADO → ESTORNADO ilegal
```

```notes
4 = "Sem `else`: um estado novo no enum vira erro de compilação aqui."
18 = "Em produção, quem garante isso é o banco, com o UPDATE condicional."
20 = "É isto que torna o webhook duplicado inofensivo."
```

```python name=pagamento.py
import threading
from enum import Enum

Status = Enum("Status", [
    "CRIADO", "AUTORIZADO", "CAPTURADO",
    "FALHOU", "ESTORNADO"])

PROXIMOS = {
    Status.CRIADO: {Status.AUTORIZADO, Status.FALHOU},
    Status.AUTORIZADO: {Status.CAPTURADO, Status.FALHOU},
    Status.CAPTURADO: {Status.ESTORNADO},
    Status.FALHOU: set(),
    Status.ESTORNADO: set(),
}


class Pagamento:
    def __init__(self):
        self.status = Status.CRIADO
        self.versao = 0
        self.trava = threading.Lock()

    def mudar(self, novo):
        with self.trava:
            if self.status == novo:
                return False
            if novo not in PROXIMOS[self.status]:
                raise ValueError(f"{self.status.name} → "
                                 f"{novo.name} ilegal")
            self.status = novo
            self.versao += 1
            return True


p = Pagamento()
a = Status.AUTORIZADO
print(f"CRIADO → AUTORIZADO: {p.mudar(a)}")
print(f"de novo: {p.mudar(a)}, versão {p.versao}")
try:
    p.mudar(Status.ESTORNADO)
except ValueError as erro:
    print(erro)
```

```output
CRIADO → AUTORIZADO: True
de novo: False, versão 1
AUTORIZADO → ESTORNADO ilegal
```

```notes
8 = "Estado fora do mapa dá KeyError: teste todos."
24 = "Em produção, o banco garante: UPDATE condicional."
26 = "É isto que torna o webhook duplicado inofensivo."
```

```go name=pagamento.go
package main

import (
	"fmt"
	"slices"
	"sync"
)

var proximos = map[string][]string{
	"CRIADO":     {"AUTORIZADO", "FALHOU"},
	"AUTORIZADO": {"CAPTURADO", "FALHOU"},
	"CAPTURADO":  {"ESTORNADO"},
}

type Pagamento struct {
	mu     sync.Mutex
	status string
	versao int
}

func (p *Pagamento) mudar(novo string) (bool, error) {
	p.mu.Lock()
	defer p.mu.Unlock()
	if p.status == novo {
		return false, nil
	}
	if !slices.Contains(proximos[p.status], novo) {
		return false, fmt.Errorf("%s → %s ilegal", p.status, novo)
	}
	p.status = novo
	p.versao++
	return true, nil
}

func main() {
	p := &Pagamento{status: "CRIADO"}
	ok, _ := p.mudar("AUTORIZADO")
	fmt.Println("CRIADO → AUTORIZADO:", ok)
	ok, _ = p.mudar("AUTORIZADO")
	fmt.Printf("de novo: %t, versão %d\n", ok, p.versao)
	_, err := p.mudar("ESTORNADO")
	fmt.Println(err)
}
```

```output
CRIADO → AUTORIZADO: true
de novo: false, versão 1
AUTORIZADO → ESTORNADO ilegal
```

```notes
9 = "Nada sai de FALHOU ou ESTORNADO. O Go não acusa um estado fora deste mapa."
22 = "Em produção, quem garante é o banco, com o UPDATE condicional."
25 = "Isso torna o webhook duplicado inofensivo."
```

```typescript name=pagamento.ts
type Status = "CRIADO" | "AUTORIZADO" | "CAPTURADO"
  | "FALHOU" | "ESTORNADO";

const PROXIMOS: Record<Status, readonly Status[]> = {
  CRIADO: ["AUTORIZADO", "FALHOU"],
  AUTORIZADO: ["CAPTURADO", "FALHOU"],
  CAPTURADO: ["ESTORNADO"],
  FALHOU: [],
  ESTORNADO: [],
};

class Pagamento {
  status: Status = "CRIADO";
  versao = 0;

  mudar(novo: Status): boolean {
    if (this.status === novo) return false;
    if (!PROXIMOS[this.status].includes(novo))
      throw new Error(
        `${this.status} → ${novo} ilegal`);
    this.status = novo;
    this.versao++;
    return true;
  }
}

const p = new Pagamento();
console.log("CRIADO → AUTORIZADO: "
  + p.mudar("AUTORIZADO"));
console.log("de novo: " + p.mudar("AUTORIZADO")
  + ", versão " + p.versao);
try {
  p.mudar("ESTORNADO");
} catch (e) {
  if (e instanceof Error) console.log(e.message);
}
```

```output
CRIADO → AUTORIZADO: true
de novo: false, versão 1
AUTORIZADO → ESTORNADO ilegal
```

```notes
4 = "`Record<Status, ...>`: estado sem linha não compila."
16 = "Em produção, o UPDATE condicional garante isso."
17 = "É isto que torna o webhook duplicado inofensivo."
```

```csharp name=Pagamento.cs
using System.Diagnostics;

var p = new Pagamento();
var a = Status.Autorizado;
Console.WriteLine($"Criado -> Autorizado: {p.Mudar(a)}");
Console.WriteLine($"de novo: {p.Mudar(a)}, versao {p.Versao}");
try
{
    p.Mudar(Status.Estornado);
}
catch (InvalidOperationException e)
{
    Console.WriteLine(e.Message);
}

enum Status { Criado, Autorizado, Capturado, Falhou, Estornado }

class Pagamento
{
    private readonly Lock _trava = new();
    public Status Status { get; private set; } = Status.Criado;
    public int Versao { get; private set; }

    static Status[] Proximos(Status de) => de switch
    {
        Status.Criado => [Status.Autorizado, Status.Falhou],
        Status.Autorizado => [Status.Capturado, Status.Falhou],
        Status.Capturado => [Status.Estornado],
        Status.Falhou or Status.Estornado => [],
        _ => throw new UnreachableException(),
    };

    public bool Mudar(Status novo)
    {
        lock (_trava)
        {
            if (Status == novo)
                return false;
            if (!Proximos(Status).Contains(novo))
                throw new InvalidOperationException(
                    $"{Status} -> {novo} ilegal");
            Status = novo;
            Versao++;
            return true;
        }
    }
}
```

```output
Criado -> Autorizado: True
de novo: False, versao 1
Autorizado -> Estornado ilegal
```

```notes
30 = "Um enum aceita qualquer int, daí o braço `_`."
37 = "É isto que torna o webhook duplicado inofensivo."
```

## incidente-webhook.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- Cobrança dupla: estorno as duplicadas, ponho alerta e comparo chave, origem e horário das duas.
- Para não voltar: teste concorrente com queda simulada, reconciliação diária e métrica de replays e 409.
- O exactly-once do Kafka vale só dentro do Kafka: o efeito no banco pede inbox na mesma transação.

## incidente-cobranca-dupla.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Impedir que volte, e o limite do exactly-once
- Três camadas: **teste** que repete a requisição em paralelo e simula a queda, **reconciliação** diária e **métricas** de replay e 409.
- Uma tabela de **histórico**: de, para, quando e por qual evento. Ela responde a disputa.
- O exactly-once do Kafka vale **dentro do Kafka**: ler, escrever e confirmar o offset.
- Quem grava no banco pode cair depois do efeito e antes do commit do offset, e a mensagem volta. Guarde o id na tabela **inbox**, na mesma transação do efeito.
```

```notes
5 = "Outbox e inbox em detalhe: mestre Entrega garantida, no Arquipélago."
```
