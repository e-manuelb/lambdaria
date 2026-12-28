+++
title = "Regulação de pagamentos na UE"
npc = "Inês"
hello = [
  "Na Europa, código de pagamento tem regra de lei.",
  "Não é burocracia: cada regra muda o seu sistema. Vem ver.",
]
after = "Classifique cedo: quem classifica tarde perde o prazo do regulador."

[techniques.card-token]
name = "Token no lugar do cartão"
desc = "O backend guarda só o token; tela e log mostram no máximo 6 primeiros e 4 últimos dígitos."

[techniques.dora-notification]
name = "Notificação DORA"
desc = "Incidente maior: avisar o supervisor em até 4 h da classificação, no máximo 24 h depois de saber dele."

[techniques.exit-plan]
name = "Plano de saída"
desc = "Fornecedor de TIC com estratégia de saída e continuidade testada, para trocar a rota."
+++

# O cartão que você não vê

- Quanto menos o backend toca no cartão, menor o escopo PCI: o PAN vai direto ao provedor e eu guardo só o token.
- O CVV nunca é guardado depois da autorização, nem criptografado. Tela e log mostram no máximo os 6 primeiros e os 4 últimos dígitos.
- O vazamento mais comum vem do log: um objeto impresso com todos os campos ou o log do corpo da requisição.

## ideia.md

```md
# O cartão que você não vê
- **PCI DSS** (Payment Card Industry Data Security Standard, Padrão de Segurança de Dados do Setor de Cartões) vale para quem guarda, processa ou transmite cartão. Menos contato, menos escopo de auditoria.
- Como a portaria: ela guarda as chaves, você fica só com o número do armário. O armário é o **token**.
- O cartão é digitado num **campo hospedado** do provedor (iframe ou **SDK**, Software Development Kit, Kit de Desenvolvimento de Software). O **PAN** (Primary Account Number, Número Principal da Conta) vai direto a ele.
- O **CVV** (Card Verification Value, Valor de Verificação do Cartão) nunca é guardado depois da autorização, nem criptografado.
- Na tela e no log: no máximo os 6 primeiros e os 4 últimos dígitos.
```

```notes
2 = "Todo sistema conectado ao cartão também entra no escopo. O servidor de logs é um deles."
```

```panel
kind = "flow"
title = "O caminho do cartão"
caption = "O PAN nunca passa pelo seu servidor."
steps = [
  "navegador",
  "campo hospedado do provedor",
  "token",
  "seu backend",
  "provedor cobra pelo token",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## Cobranca.java

```java
public class Cobranca {
    static String mascarar(String pan) {
        int n = pan.length();
        return pan.substring(0, 6)
            + "*".repeat(n - 10) + pan.substring(n - 4);
    }

    record Vaza(String pan, long centavos) {}

    record Limpa(String pan, long centavos) {
        @Override
        public String toString() {
            return "Limpa[pan=" + mascarar(pan)
                + ", centavos=" + centavos + "]";
        }
    }

    public static void main(String[] args) {
        var pan = "4111111111111111";
        System.out.println(new Vaza(pan, 4_990));
        System.out.println(new Limpa(pan, 4_990));
    }
}
```

```output
Vaza[pan=4111111111111111, centavos=4990]
Limpa[pan=411111******1111, centavos=4990]
```

```notes
8 = "Record e @Data do Lombok geram um toString com todos os campos. Basta logar o objeto para vazar o PAN."
12 = "Sobrescreva o toString de todo DTO (Data Transfer Object, Objeto de Transferência de Dados) com dado sensível."
```

```kotlin name=cobranca.kt
fun mascarar(pan: String): String =
    pan.take(6) + "*".repeat(pan.length - 10) +
        pan.takeLast(4)

data class Vaza(val pan: String, val centavos: Long)

data class Limpa(val pan: String, val centavos: Long) {
    override fun toString() =
        "Limpa(pan=${mascarar(pan)}, centavos=$centavos)"
}

fun main() {
    val pan = "4111111111111111"
    println(Vaza(pan, 4_990))
    println(Limpa(pan, 4_990))
}
```

```output
Vaza(pan=4111111111111111, centavos=4990)
Limpa(pan=411111******1111, centavos=4990)
```

```notes
5 = "Uma data class gera um toString com toda propriedade do construtor primário. Basta logar o objeto para vazar o PAN."
8 = "Sobrescreva o toString de todo DTO (Data Transfer Object, Objeto de Transferência de Dados) com dado sensível."
```

```python name=cobranca.py
from dataclasses import dataclass


def mascarar(pan):
    meio = "*" * (len(pan) - 10)
    return pan[:6] + meio + pan[-4:]


@dataclass
class Vaza:
    pan: str
    centavos: int


@dataclass
class Limpa:
    pan: str
    centavos: int

    def __repr__(self):
        return (f"Limpa(pan={mascarar(self.pan)}, "
                f"centavos={self.centavos})")


pan = "4111111111111111"
print(Vaza(pan, 4_990))
print(Limpa(pan, 4_990))
```

```output
Vaza(pan='4111111111111111', centavos=4990)
Limpa(pan=411111******1111, centavos=4990)
```

```notes
9 = "O `@dataclass` gera um `__repr__` com todos os campos. Basta logar o objeto para vazar o PAN."
20 = "Escreva o `__repr__` de todo DTO (Data Transfer Object, Objeto de Transferência de Dados) com dado sensível, ou tire o campo dele com `field(repr=False)`."
```

```go name=cobranca.go
package main

import (
	"fmt"
	"strings"
)

func mascarar(pan string) string {
	n := len(pan)
	return pan[:6] +
		strings.Repeat("*", n-10) + pan[n-4:]
}

type Vaza struct {
	Pan      string
	Centavos int64
}

type Limpa struct {
	Pan      string
	Centavos int64
}

func (c Limpa) String() string {
	return fmt.Sprintf("Limpa[pan=%s, centavos=%d]",
		mascarar(c.Pan), c.Centavos)
}

func main() {
	pan := "4111111111111111"
	fmt.Println(Vaza{pan, 4_990})
	fmt.Println(Limpa{pan, 4_990})
}
```

```output
{4111111111111111 4990}
Limpa[pan=411111******1111, centavos=4990]
```

```notes
14 = "Println mostra todos os campos de uma struct sem método String. Basta logar o valor para vazar o PAN."
24 = "Dê um String a todo tipo com dado sensível. O %#v e o encoding/json não passam por ele."
```

```typescript name=cobranca.ts
import { inspect } from "node:util";

const mascarar = (pan: string) => pan.slice(0, 6)
  + "*".repeat(pan.length - 10) + pan.slice(-4);

type Vaza = { pan: string; centavos: number };

class Limpa {
  pan: string;
  centavos: number;
  constructor(pan: string, centavos: number) {
    this.pan = pan;
    this.centavos = centavos;
  }
  toJSON() {
    const pan = mascarar(this.pan);
    return { pan, centavos: this.centavos };
  }
  [inspect.custom]() {
    return this.toJSON();
  }
}

const pan = "4111111111111111";
const vaza: Vaza = { pan, centavos: 4_990 };
const limpa = new Limpa(pan, 4_990);
console.log(vaza);
console.log(limpa);
console.log(JSON.stringify(limpa));
```

```output
{ pan: '4111111111111111', centavos: 4990 }
{ pan: '411111******1111', centavos: 4990 }
{"pan":"411111******1111","centavos":4990}
```

```notes
6 = "`console.log` e `JSON.stringify` mostram todos os campos. Logar o objeto basta para vazar o PAN."
15 = "Cubra os dois caminhos em todo DTO (Data Transfer Object) sensível: `toJSON` para o JSON e `inspect.custom` para o console."
```

```csharp name=Cobranca.cs
var pan = "4111111111111111";
Console.WriteLine(new Vaza(pan, 4_990));
Console.WriteLine(new Limpa(pan, 4_990));

record Vaza(string Pan, long Centavos);

record Limpa(string Pan, long Centavos)
{
    static string Mascarar(string pan) => pan[..6]
        + new string('*', pan.Length - 10) + pan[^4..];

    public override string ToString() =>
        $"Limpa {{ Pan = {Mascarar(Pan)}, Centavos = {Centavos} }}";
}
```

```output
Vaza { Pan = 4111111111111111, Centavos = 4990 }
Limpa { Pan = 411111******1111, Centavos = 4990 }
```

```notes
5 = "Um record gera um ToString com as propriedades públicas. Logar o objeto já basta para vazar o PAN."
12 = "Sobrescreva o ToString de todo DTO (Data Transfer Object, Objeto de Transferência de Dados) com dado sensível."
```

```panel
kind = "list"
title = "Onde o cartão escapa"
items = [
  "O log da requisição. No Spring, `CommonsRequestLoggingFilter` com `includePayload` grava o corpo inteiro.",
  "A mensagem de uma exceção.",
  "O trace e o span.",
  "O dump de uma fila.",
]
```

```panel
kind = "list"
track = "csharp"
title = "No ASP.NET Core"
items = [
  "O HTTP logging com `HttpLoggingFields.RequestBody` (ou `All`) grava o corpo. O padrão deixa de fora.",
]
```

# Autenticação forte no checkout

- A SCA pede dois fatores de categorias diferentes, com dynamic linking ao valor e ao recebedor. No cartão online, é o 3-D Secure 2.
- Isenção é um pedido, e o emissor decide. Soft decline é o emissor pedindo SCA: refaço a cobrança com 3-D Secure, não mostro recusa.
- Na assinatura, só a 1ª cobrança tem SCA. As seguintes, iniciadas pelo comerciante, ficam fora.

## ideia.md

```md
# Autenticação forte no checkout
- A **PSD2** (Payment Services Directive 2, Segunda Diretiva de Serviços de Pagamento) exige **SCA** (Strong Customer Authentication, Autenticação Forte do Cliente) quando o cliente inicia o pagamento.
- Dois fatores de categorias diferentes: o que **sei**, o que **tenho**, o que **sou**.
- **Dynamic linking**: o código vale só para aquele valor e aquele recebedor.
- No cartão online, a SCA é o **3-D Secure 2**. A **isenção** (baixo valor, análise de risco) é um pedido: o emissor decide.
- **Soft decline** não é recusa: é o emissor pedindo SCA. Refaça a cobrança com 3-D Secure.
- Na assinatura, a 1ª cobrança tem SCA e cria o **mandato**. As seguintes, iniciadas pelo comerciante (**MIT**, Merchant-Initiated Transaction, Transação Iniciada pelo Comerciante), ficam fora.
```

```notes
5 = "Os limites (€ 30, faixas da análise de risco) variam e mudam. Para o código, vale que o emissor sempre pode exigir SCA."
```

```panel
kind = "table"
title = "Precisa de SCA?"
header = ["Situação", "SCA"]
rows = [
  ["compra do cliente", "sim"],
  ["isenção pedida", "o emissor decide"],
  ["1ª cobrança da assinatura", "sim, cria o mandato"],
  ["mensalidade seguinte", "fora do escopo"],
]
```

## Checkout.java

```java
import java.util.List;

public class Checkout {
    sealed interface Resultado
        permits Aprovada, SoftDecline, Recusada {}
    record Aprovada(String id) implements Resultado {}
    record SoftDecline(String codigo)
        implements Resultado {}
    record Recusada(String motivo)
        implements Resultado {}

    static String tratar(Resultado r) {
        return switch (r) {
            case Aprovada a -> "confirma " + a.id();
            case SoftDecline s ->
                "desafio 3DS e cobra de novo";
            case Recusada x -> "mostra: " + x.motivo();
        };
    }

    public static void main(String[] args) {
        List<Resultado> casos = List.of(
            new Aprovada("ch_1"),
            new SoftDecline("authentication_required"),
            new Recusada("saldo insuficiente"));
        for (Resultado r : casos)
            System.out.println(tratar(r));
    }
}
```

```output
confirma ch_1
desafio 3DS e cobra de novo
mostra: saldo insuficiente
```

```notes
7 = "O soft decline volta com código próprio, como authentication_required, separado de saldo e de suspeita."
13 = "Sealed com switch: o compilador obriga a tratar o soft decline."
```

```kotlin name=checkout.kt
sealed interface Resultado
data class Aprovada(val id: String) : Resultado
data class SoftDecline(val codigo: String) : Resultado
data class Recusada(val motivo: String) : Resultado

fun tratar(r: Resultado): String = when (r) {
    is Aprovada -> "confirma ${r.id}"
    is SoftDecline -> "desafio 3DS e cobra de novo"
    is Recusada -> "mostra: ${r.motivo}"
}

fun main() {
    val casos = listOf(
        Aprovada("ch_1"),
        SoftDecline("authentication_required"),
        Recusada("saldo insuficiente"))
    for (r in casos)
        println(tratar(r))
}
```

```output
confirma ch_1
desafio 3DS e cobra de novo
mostra: saldo insuficiente
```

```notes
3 = "O soft decline volta com código próprio, como authentication_required, separado de saldo e de suspeita."
6 = "Sealed com `when`: o compilador obriga a tratar o soft decline."
```

```python name=checkout.py
from dataclasses import dataclass
from typing import assert_never


@dataclass
class Aprovada:
    id: str


@dataclass
class SoftDecline:
    codigo: str


@dataclass
class Recusada:
    motivo: str


Resultado = Aprovada | SoftDecline | Recusada


def tratar(r: Resultado) -> str:
    match r:
        case Aprovada(id=cobranca):
            return f"confirma {cobranca}"
        case SoftDecline():
            return "desafio 3DS e cobra de novo"
        case Recusada(motivo=motivo):
            return f"mostra: {motivo}"
        case _:
            assert_never(r)


casos = [
    Aprovada("ch_1"),
    SoftDecline("authentication_required"),
    Recusada("saldo insuficiente"),
]
for r in casos:
    print(tratar(r))
```

```output
confirma ch_1
desafio 3DS e cobra de novo
mostra: saldo insuficiente
```

```notes
11 = "O soft decline volta com código próprio, como authentication_required, separado de saldo e de suspeita."
32 = "`match` não cobra o caso esquecido; `assert_never` faz o mypy cobrar."
```

```go name=checkout.go
package main

import "fmt"

type Resultado interface{ ehResultado() }

type Aprovada struct{ ID string }
type SoftDecline struct{ Codigo string }
type Recusada struct{ Motivo string }

func (Aprovada) ehResultado()    {}
func (SoftDecline) ehResultado() {}
func (Recusada) ehResultado()    {}

func tratar(r Resultado) string {
	switch x := r.(type) {
	case Aprovada:
		return "confirma " + x.ID
	case SoftDecline:
		return "desafio 3DS e cobra de novo"
	case Recusada:
		return "mostra: " + x.Motivo
	default:
		panic(fmt.Sprintf("resultado sem tratamento %T", x))
	}
}

func main() {
	casos := []Resultado{
		Aprovada{"ch_1"},
		SoftDecline{"authentication_required"},
		Recusada{"saldo insuficiente"},
	}
	for _, r := range casos {
		fmt.Println(tratar(r))
	}
}
```

```output
confirma ch_1
desafio 3DS e cobra de novo
mostra: saldo insuficiente
```

```notes
8 = "O soft decline tem código próprio, authentication_required: não é saldo nem suspeita."
23 = "Go não exige que o type switch cubra todos os tipos: o default denuncia o esquecido."
```

```typescript name=checkout.ts
type Resultado =
  | { tipo: "aprovada"; id: string }
  | { tipo: "soft-decline"; codigo: string }
  | { tipo: "recusada"; motivo: string };

function tratar(r: Resultado): string {
  switch (r.tipo) {
    case "aprovada":
      return "confirma " + r.id;
    case "soft-decline":
      return "desafio 3DS e cobra de novo";
    case "recusada":
      return "mostra: " + r.motivo;
    default: {
      const nunca: never = r;
      throw new Error("sem caso: " + nunca);
    }
  }
}

const casos: Resultado[] = [
  { tipo: "aprovada", id: "ch_1" },
  { tipo: "soft-decline",
    codigo: "authentication_required" },
  { tipo: "recusada", motivo: "saldo insuficiente" },
];
for (const r of casos) console.log(tratar(r));
```

```output
confirma ch_1
desafio 3DS e cobra de novo
mostra: saldo insuficiente
```

```notes
3 = "O soft decline vem com código próprio, como authentication_required, separado de saldo e de suspeita."
15 = "Com `never`, um resultado novo sem `case` não compila: o compilador obriga a tratar."
```

```csharp name=Checkout.cs
Resultado[] casos =
[
    new Aprovado("ch_1"),
    new SoftDecline("authentication_required"),
    new Recusado("saldo insuficiente"),
];
foreach (var r in casos)
    Console.WriteLine(Tratar(r));

static string Tratar(Resultado r) => r switch
{
    Aprovado a => "confirma " + a.Id,
    SoftDecline => "desafio 3DS e cobra de novo",
    Recusado x => "mostra: " + x.Motivo,
};

record Aprovado(string Id);
record SoftDecline(string Codigo);
record Recusado(string Motivo);

union Resultado(Aprovado, SoftDecline, Recusado);
```

```output
confirma ch_1
desafio 3DS e cobra de novo
mostra: saldo insuficiente
```

```notes
4 = "O soft decline volta com um código próprio, como authentication_required, separado de saldo e de suspeita."
10 = "Union com switch dispensa o braço `_`: se faltar um caso, o compilador avisa."
```

## incidente-conversao.log

{{quiz:c2-incident-1}}

# Dinheiro que sai em 10 segundos

- No SEPA Instant, o banco credita ou rejeita em até 10 s, 24 horas por dia: sem lote noturno nem janela, e com deploy sem parada.
- Antes de enviar, a VoP confere nome e IBAN. Timeout curto, sem cache, e o resultado fica gravado com o pagamento.
- O EndToEndId do ISO 20022 atravessa todas as mensagens e é a chave da reconciliação.

## ideia.md

```md
# Dinheiro que sai em 10 segundos
- **SEPA Instant** (Single Euro Payments Area, Área Única de Pagamentos em Euro): o banco do recebedor credita ou rejeita em até **10 s**, **24/7**.
- Acabam o lote noturno e a janela de manutenção. O deploy é sem parada.
- Saldo e fraude viram checagens síncronas, em centenas de ms. Idempotência e reconciliação pesam mais: o dinheiro sai de verdade.
- Antes de enviar, a **VoP** (Verification of Payee, Verificação do Beneficiário) confere o nome com o **IBAN** (International Bank Account Number, Número Internacional de Conta Bancária): bate, bate em parte, não bate ou indisponível.
- **ISO 20022** é o formulário padrão das mensagens. O **EndToEndId** atravessa todas.
```

```notes
5 = "IBAN válido só quer dizer que foi bem digitado: não prova que a conta existe nem que o nome bate."
```

```panel
kind = "table"
title = "Famílias do ISO 20022"
caption = "O EndToEndId é o mesmo do pain ao camt."
header = ["Família", "Exemplo", "Para quê"]
rows = [
  ["`pain`", "`pain.001`", "ordem do cliente ao banco"],
  ["`pacs`", "`pacs.008`, `pacs.002`", "transferência e status entre bancos"],
  ["`camt`", "`camt.053`, `camt.054`", "extrato e aviso, para reconciliar"],
]
```

## Vop.java

```java
import java.util.concurrent.*;

public class Vop {
    enum Resultado {
        BATE, PARCIAL, NAO_BATE, INDISPONIVEL
    }

    record Pagamento(String e2e, Resultado vop) {}

    static Resultado consultar(long msDoBanco) {
        return CompletableFuture.supplyAsync(() -> {
                dormir(msDoBanco);
                return Resultado.BATE;
            })
            .orTimeout(800, TimeUnit.MILLISECONDS)
            .exceptionally(e -> Resultado.INDISPONIVEL)
            .join();
    }

    static void dormir(long ms) {
        try { Thread.sleep(ms); }
        catch (InterruptedException e) { }
    }

    public static void main(String[] args) {
        long t0 = System.currentTimeMillis();
        var a = new Pagamento("E2E-1", consultar(50));
        var b = new Pagamento("E2E-2", consultar(3_000));
        long gasto = System.currentTimeMillis() - t0;
        System.out.println(a.e2e() + " vop=" + a.vop());
        System.out.println(b.e2e() + " vop=" + b.vop());
        var rapido = gasto < 1_200;
        System.out.println("menos de 1,2 s: " + rapido);
    }
}
```

```output
E2E-1 vop=BATE
E2E-2 vop=INDISPONIVEL
menos de 1,2 s: true
```

```notes
8 = "O vop gravado no record é a prova do que o cliente viu."
15 = "Timeout curto: a VoP gasta o orçamento do usuário, não o dos 10 s."
16 = "Indisponível é resultado, não erro. Sem cache: o titular muda, e um resultado velho é pior que nenhum."
```

```kotlin name=vop.kt
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.time.measureTime

enum class Resultado {
    BATE, PARCIAL, NAO_BATE, INDISPONIVEL
}

data class Pagamento(val e2e: String, val vop: Resultado)

suspend fun consultar(msDoBanco: Long): Resultado =
    withTimeoutOrNull(800) {
        delay(msDoBanco)
        Resultado.BATE
    } ?: Resultado.INDISPONIVEL

fun main() = runBlocking {
    val pagamentos: List<Pagamento>
    val gasto = measureTime {
        pagamentos = listOf(
            Pagamento("E2E-1", consultar(50)),
            Pagamento("E2E-2", consultar(3_000)))
    }
    for (p in pagamentos)
        println("${p.e2e} vop=${p.vop}")
    val rapido = gasto.inWholeMilliseconds < 1_200
    println("menos de 1,2 s: $rapido")
}
```

```output
E2E-1 vop=BATE
E2E-2 vop=INDISPONIVEL
menos de 1,2 s: true
```

```notes
10 = "O vop gravado no objeto é a prova do que o cliente viu."
13 = "Timeout curto: a VoP gasta o orçamento do usuário, não o dos 10 s."
16 = "Indisponível é resultado, não erro. Sem cache: o titular muda, e um resultado velho é pior que nenhum."
```

```python name=vop.py
import asyncio
import time
from dataclasses import dataclass
from enum import Enum

Resultado = Enum(
    "Resultado", "BATE PARCIAL NAO_BATE INDISPONIVEL")


@dataclass(frozen=True)
class Pagamento:
    e2e: str
    vop: Resultado


async def consultar(ms_do_banco):
    try:
        async with asyncio.timeout(0.8):
            await asyncio.sleep(ms_do_banco / 1000)
            return Resultado.BATE
    except TimeoutError:
        return Resultado.INDISPONIVEL


async def main():
    t0 = time.monotonic()
    a = Pagamento("E2E-1", await consultar(50))
    b = Pagamento("E2E-2", await consultar(3_000))
    gasto = time.monotonic() - t0
    for p in (a, b):
        print(f"{p.e2e} vop={p.vop.name}")
    rapido = gasto < 1.2
    print(f"menos de 1,2 s: {rapido}")


asyncio.run(main())
```

```output
E2E-1 vop=BATE
E2E-2 vop=INDISPONIVEL
menos de 1,2 s: True
```

```notes
11 = "O vop gravado no objeto é a prova do que o cliente viu."
18 = "Timeout curto: a VoP gasta o orçamento do usuário, não o dos 10 s."
22 = "Indisponível é resultado, não erro. Sem cache: o titular muda, e um resultado velho é pior que nenhum."
```

```go name=vop.go
package main

import (
	"context"
	"fmt"
	"time"
)

type Resultado string

const (
	Bate         Resultado = "BATE"
	Parcial      Resultado = "PARCIAL"
	NaoBate      Resultado = "NAO_BATE"
	Indisponivel Resultado = "INDISPONIVEL"
)

type Pagamento struct {
	E2E string
	VoP Resultado
}

func consultar(banco time.Duration) Resultado {
	ctx, cancel := context.WithTimeout(
		context.Background(), 800*time.Millisecond)
	defer cancel()
	resposta := make(chan Resultado, 1)
	go func() {
		time.Sleep(banco)
		resposta <- Bate
	}()
	select {
	case r := <-resposta:
		return r
	case <-ctx.Done():
		return Indisponivel
	}
}

func main() {
	inicio := time.Now()
	a := Pagamento{"E2E-1", consultar(50 * time.Millisecond)}
	b := Pagamento{"E2E-2", consultar(3 * time.Second)}
	gasto := time.Since(inicio)
	fmt.Println(a.E2E, "vop="+string(a.VoP))
	fmt.Println(b.E2E, "vop="+string(b.VoP))
	rapido := gasto < 1200*time.Millisecond
	fmt.Println("menos de 1,2 s:", rapido)
}
```

```output
E2E-1 vop=BATE
E2E-2 vop=INDISPONIVEL
menos de 1,2 s: true
```

```notes
20 = "O vop gravado na struct é a prova do que o cliente viu."
24 = "Timeout curto: a VoP gasta o orçamento do usuário, não o dos 10 s."
36 = "Indisponível é resultado, não erro. Sem cache: o titular muda, e um resultado velho é pior que nenhum."
```

```typescript name=vop.ts
import { setTimeout as dormir }
  from "node:timers/promises";

type Resultado =
  | "BATE" | "PARCIAL" | "NAO_BATE" | "INDISPONIVEL";

type Pagamento = { e2e: string; vop: Resultado };

async function consultar(
    msDoBanco: number): Promise<Resultado> {
  const signal = AbortSignal.timeout(800);
  try {
    await dormir(msDoBanco, undefined, { signal });
    return "BATE";
  } catch {
    return "INDISPONIVEL";
  }
}

const t0 = performance.now();
const a: Pagamento =
  { e2e: "E2E-1", vop: await consultar(50) };
const b: Pagamento =
  { e2e: "E2E-2", vop: await consultar(3_000) };
const gasto = performance.now() - t0;
console.log(a.e2e + " vop=" + a.vop);
console.log(b.e2e + " vop=" + b.vop);
console.log("menos de 1,2 s: " + (gasto < 1_200));
```

```output
E2E-1 vop=BATE
E2E-2 vop=INDISPONIVEL
menos de 1,2 s: true
```

```notes
7 = "O vop gravado no registro é prova do que o cliente viu."
11 = "Timeout curto: o VoP gasta o orçamento do usuário, não o de 10 s."
16 = "Indisponível é resultado, não erro. Sem cache: o titular muda, e resultado velho é pior que nenhum."
```

```csharp name=Vop.cs
var a = new Pagamento("E2E-1", await Conferir(10));
var b = new Pagamento("E2E-2", await Conferir(30_000));
Console.WriteLine($"{a.E2E} vop={a.Vop}");
Console.WriteLine($"{b.E2E} vop={b.Vop}");

static async Task<Resultado> Conferir(int bancoMs)
{
    using var limite = new CancellationTokenSource(800);
    try
    {
        await Task.Delay(bancoMs, limite.Token);
        return Resultado.Bate;
    }
    catch (OperationCanceledException)
    {
        return Resultado.Indisponivel;
    }
}

enum Resultado { Bate, Parcial, NaoBate, Indisponivel }

record Pagamento(string E2E, Resultado Vop);
```

```output
E2E-1 vop=Bate
E2E-2 vop=Indisponivel
```

```notes
1 = "O vop gravado no registro é a prova do que o cliente viu."
8 = "Timeout curto: a VoP gasta o orçamento do usuário, não o dos 10 s."
16 = "Indisponível é resultado, não erro. Sem cache: o titular muda, e um resultado velho é pior que nenhum."
```

## incidente-madrugada.log

{{quiz:c3-incident-1}}

# Incidente com relógio regulatório

- Notificação inicial da DORA: 4 h depois de classificar e no máximo 24 h depois de detectar, o que vencer primeiro.
- Primeira hora: declaro, nomeio um incident commander, mitigo antes de investigar e classifico em paralelo.
- Terceirizar não terceiriza a responsabilidade: a queda da nuvem continua sendo risco meu.

## ideia.md

```md
# O relógio da DORA
- **DORA** (Digital Operational Resilience Act, Lei de Resiliência Operacional Digital) vale para bancos e instituições de pagamento. Incidente de **TIC** (Tecnologia da Informação e Comunicação) maior vai ao supervisor, com prazo.
- Inicial: **4 h** depois de classificar, no máximo **24 h** depois de detectar. Vale o que vencer **primeiro**.
- Intermediário: até **72 h** da inicial. Final: até **1 mês** do último intermediário.
- Primeira hora: declare, nomeie um incident commander, mitigue antes de investigar e classifique em paralelo.
- Terceirizar não terceiriza a responsabilidade: a nuvem que cai é risco seu. Peça registro, contrato com saída e continuidade testada.
```

```notes
5 = "Os critérios de classificação ficam escritos antes, no runbook, com quem decide e quem notifica."
```

```panel
kind = "flow"
title = "Os prazos"
steps = [
  "detectado",
  "classificado como maior",
  "inicial",
  "intermediário",
  "final",
]
```

## Regulacao.java

```java
import java.time.*;
import java.time.format.DateTimeFormatter;

public class Regulacao {
    // DORA: 4 h da classificação, até 24 h da detecção
    static ZonedDateTime prazoInicial(
            ZonedDateTime detectado,
            ZonedDateTime classificado) {
        var porClassificacao = classificado.plusHours(4);
        var porDeteccao = detectado.plusHours(24);
        return porClassificacao.isBefore(porDeteccao)
            ? porClassificacao : porDeteccao;
    }

    public static void main(String[] args) {
        var lisboa = ZoneId.of("Europe/Lisbon");
        var f = DateTimeFormatter
            .ofPattern("dd/MM HH:mm");
        var det = ZonedDateTime.of(
            2026, 10, 29, 2, 10, 0, 0, lisboa);
        System.out.println("detectado " + det.format(f));
        for (int horas : new int[] {2, 21}) {
            var cls = det.plusHours(horas);
            var fim = prazoInicial(det, cls);
            System.out.println("classificado "
                + cls.format(f) + " -> avisar até "
                + fim.format(f));
        }
    }
}
```

```output
detectado 29/10 02:10
classificado 29/10 04:10 -> avisar até 29/10 08:10
classificado 29/10 23:10 -> avisar até 30/10 02:10
```

```notes
6 = "ZonedDateTime conta horas reais. Com LocalDateTime, uma troca de horário no meio do incidente erra o prazo em 1 h."
```

```kotlin name=regulacao.kt
import java.time.ZoneId
import java.time.ZonedDateTime
import java.time.format.DateTimeFormatter

// DORA: 4 h da classificação, até 24 h da detecção
fun prazoInicial(
    detectado: ZonedDateTime,
    classificado: ZonedDateTime,
): ZonedDateTime = minOf(
    classificado.plusHours(4),
    detectado.plusHours(24))

fun main() {
    val lisboa = ZoneId.of("Europe/Lisbon")
    val f = DateTimeFormatter.ofPattern("dd/MM HH:mm")
    val det = ZonedDateTime.of(
        2026, 10, 29, 2, 10, 0, 0, lisboa)
    println("detectado ${det.format(f)}")
    for (horas in listOf(2L, 21L)) {
        val cls = det.plusHours(horas)
        val fim = prazoInicial(det, cls)
        println("classificado ${cls.format(f)} " +
            "-> avisar até ${fim.format(f)}")
    }
}
```

```output
detectado 29/10 02:10
classificado 29/10 04:10 -> avisar até 29/10 08:10
classificado 29/10 23:10 -> avisar até 30/10 02:10
```

```notes
7 = "ZonedDateTime conta horas reais. Com LocalDateTime, uma troca de horário no meio do incidente erra o prazo em 1 h."
```

```python name=regulacao.py
from datetime import UTC, datetime, timedelta
from zoneinfo import ZoneInfo

LISBOA = ZoneInfo("Europe/Lisbon")


# DORA: 4 h da classificação, até 24 h da detecção
def prazo_inicial(detectado, classificado):
    return min(classificado + timedelta(hours=4),
               detectado + timedelta(hours=24))


def mostrar(momento):
    return f"{momento.astimezone(LISBOA):%d/%m %H:%M}"


det = datetime(2026, 10, 29, 2, 10, tzinfo=LISBOA)
det = det.astimezone(UTC)
print("detectado", mostrar(det))
for horas in (2, 21):
    cls = det + timedelta(hours=horas)
    fim = prazo_inicial(det, cls)
    print(f"classificado {mostrar(cls)} "
          f"-> avisar até {mostrar(fim)}")
```

```output
detectado 29/10 02:10
classificado 29/10 04:10 -> avisar até 29/10 08:10
classificado 29/10 23:10 -> avisar até 30/10 02:10
```

```notes
18 = "Somar horas num datetime com `ZoneInfo` anda no relógio de parede, e numa troca de horário o prazo erra em 1 h. Conto em UTC e converto só para mostrar."
```

```go name=regulacao.go
package main

import (
	"fmt"
	"time"
	_ "time/tzdata"
)

// DORA: 4 h da classificação, até 24 h da detecção
func prazoInicial(detectado, classificado time.Time) time.Time {
	porClassificacao := classificado.Add(4 * time.Hour)
	porDeteccao := detectado.Add(24 * time.Hour)
	if porClassificacao.Before(porDeteccao) {
		return porClassificacao
	}
	return porDeteccao
}

func main() {
	lisboa, err := time.LoadLocation("Europe/Lisbon")
	if err != nil {
		panic(err)
	}
	const f = "02/01 15:04"
	det := time.Date(2026, 10, 29, 2, 10, 0, 0, lisboa)
	fmt.Println("detectado", det.Format(f))
	for _, horas := range []time.Duration{2, 21} {
		cls := det.Add(horas * time.Hour)
		fim := prazoInicial(det, cls)
		fmt.Println("classificado",
			cls.Format(f), "-> avisar até",
			fim.Format(f))
	}
}
```

```output
detectado 29/10 02:10
classificado 29/10 04:10 -> avisar até 29/10 08:10
classificado 29/10 23:10 -> avisar até 30/10 02:10
```

```notes
6 = "O time/tzdata embute a base de fusos no binário, para contêineres que vêm sem ela."
12 = "time.Time marca um instante, e Add soma horas reais. Já AddDate soma dias de calendário, que podem ter 23 h ou 25 h."
```

```typescript name=regulacao.ts
const HORA = 3_600_000; // ms

// DORA: 4 h da classificação, até 24 h da detecção
function prazoInicial(
    detectado: Date, classificado: Date) {
  return new Date(Math.min(
    classificado.getTime() + 4 * HORA,
    detectado.getTime() + 24 * HORA));
}

const f = new Intl.DateTimeFormat("en-GB", {
  timeZone: "Europe/Lisbon",
  day: "2-digit", month: "2-digit",
  hour: "2-digit", minute: "2-digit",
});

function texto(d: Date) {
  const p = Object.fromEntries(
    f.formatToParts(d).map((x) => [x.type, x.value]));
  return `${p["day"]}/${p["month"]} `
    + `${p["hour"]}:${p["minute"]}`;
}

// 29/10 em Lisboa: horário de inverno, UTC+0
const det = new Date("2026-10-29T02:10:00+00:00");
console.log("detectado " + texto(det));
for (const horas of [2, 21]) {
  const cls = new Date(det.getTime() + horas * HORA);
  console.log("classificado " + texto(cls)
    + " -> avisar até "
    + texto(prazoInicial(det, cls)));
}
```

```output
detectado 29/10 02:10
classificado 29/10 04:10 -> avisar até 29/10 08:10
classificado 29/10 23:10 -> avisar até 30/10 02:10
```

```notes
6 = "A soma é sobre o instante, em horas reais. Somar no relógio local erra 1 h quando o horário muda."
```

```csharp name=Regulacao.cs
using System.Globalization;

var lisboa = TimeZoneInfo.FindSystemTimeZoneById("Europe/Lisbon");
var local = new DateTime(2026, 10, 29, 2, 10, 0);
var det = new DateTimeOffset(local, lisboa.GetUtcOffset(local));

Console.WriteLine($"detectado {Mostrar(det)}");
foreach (var horas in new[] { 2, 21 })
{
    var cls = det.AddHours(horas);
    var fim = PrazoInicial(det, cls);
    Console.WriteLine(
        $"classificado {Mostrar(cls)} -> avisar ate {Mostrar(fim)}");
}

// DORA: 4 h da classificacao, no maximo 24 h da deteccao
static DateTimeOffset PrazoInicial(
    DateTimeOffset detectado, DateTimeOffset classificado)
{
    var porClassificacao = classificado.AddHours(4);
    var porDeteccao = detectado.AddHours(24);
    return porClassificacao < porDeteccao
        ? porClassificacao : porDeteccao;
}

string Mostrar(DateTimeOffset momento) =>
    TimeZoneInfo.ConvertTime(momento, lisboa)
        .ToString("dd/MM HH:mm", CultureInfo.InvariantCulture);
```

```output
detectado 29/10 02:10
classificado 29/10 04:10 -> avisar ate 29/10 08:10
classificado 29/10 23:10 -> avisar ate 30/10 02:10
```

```notes
5 = "DateTimeOffset marca um instante, e o AddHours conta horas reais. Com DateTime local, uma mudança de horário no meio do incidente erra o prazo em 1 h."
```

## incidente-nuvem.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Com a PSD3 e o PSR, o prestador responde pela fraude de personificação: controle técnico passa a ter peso financeiro.
- ISO 20022 no código: valido contra o XSD e converto para o domínio na fronteira, sem perder o EndToEndId.
- Campo hospedado não zera o escopo PCI: a página que carrega o campo ainda pede controle de scripts.

## ticket-golpe.txt

{{quiz:c5-incident-1}}

## Iso20022.java

```java
import java.io.StringReader;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.SchemaFactory;
import javax.xml.xpath.XPathFactory;
import org.xml.sax.InputSource;

public class Iso20022 {
    static final String XSD = """
        <schema xmlns="http://www.w3.org/2001/XMLSchema">
          <element name="pacs"><complexType><sequence>
            <element name="EndToEndId" type="string"/>
            <element name="Amt" type="decimal"/>
            <element name="CdtrIBAN" type="string"/>
          </sequence></complexType></element>
        </schema>""";

    record Recebida(
        String e2e, String valor, String iban) {}

    static Recebida ler(String xml) throws Exception {
        var sf = SchemaFactory.newInstance(
            XMLConstants.W3C_XML_SCHEMA_NS_URI);
        var schema = sf.newSchema(src(XSD));
        schema.newValidator().validate(src(xml));
        var in = new InputSource(new StringReader(xml));
        var doc = DocumentBuilderFactory.newInstance()
            .newDocumentBuilder().parse(in);
        var xp = XPathFactory.newInstance().newXPath();
        return new Recebida(
            xp.evaluate("/pacs/EndToEndId", doc),
            xp.evaluate("/pacs/Amt", doc),
            xp.evaluate("/pacs/CdtrIBAN", doc));
    }

    static StreamSource src(String s) {
        return new StreamSource(new StringReader(s));
    }

    public static void main(String[] args)
            throws Exception {
        var ok = "<pacs><EndToEndId>E2E-9</EndToEndId>"
            + "<Amt>8000.00</Amt>"
            + "<CdtrIBAN>PT50000201231234567890154"
            + "</CdtrIBAN></pacs>";
        var sem = "<pacs><Amt>8000.00</Amt></pacs>";
        System.out.println(ler(ok));
        try {
            ler(sem);
        } catch (org.xml.sax.SAXException e) {
            var msg = e.getMessage().split(":")[0];
            System.out.println("rejeitada: " + msg);
        }
    }
}
```

```output
Recebida[e2e=E2E-9, valor=8000.00, iban=PT50000201231234567890154]
rejeitada: cvc-complex-type.2.4.a
```

```notes
10 = "Em produção, classes geradas do XSD (XML Schema Definition, Definição de Esquema XML) oficial, com JAXB (Jakarta XML Binding) ou Prowide."
31 = "O tipo gerado não sai da fronteira: o resto do serviço vê o seu record."
```

```kotlin name=iso20022.kt
import java.io.StringReader
import javax.xml.XMLConstants
import javax.xml.parsers.DocumentBuilderFactory
import javax.xml.transform.stream.StreamSource
import javax.xml.validation.SchemaFactory
import javax.xml.xpath.XPathFactory
import org.xml.sax.InputSource
import org.xml.sax.SAXException

val XSD = """
    <schema xmlns="http://www.w3.org/2001/XMLSchema">
      <element name="pacs"><complexType><sequence>
        <element name="EndToEndId" type="string"/>
        <element name="Amt" type="decimal"/>
        <element name="CdtrIBAN" type="string"/>
      </sequence></complexType></element>
    </schema>""".trimIndent()

data class Recebida(
    val e2e: String, val valor: String, val iban: String)

fun src(s: String) = StreamSource(StringReader(s))

fun ler(xml: String): Recebida {
    val sf = SchemaFactory.newInstance(
        XMLConstants.W3C_XML_SCHEMA_NS_URI)
    val schema = sf.newSchema(src(XSD))
    schema.newValidator().validate(src(xml))
    val doc = DocumentBuilderFactory.newInstance()
        .newDocumentBuilder()
        .parse(InputSource(StringReader(xml)))
    val xp = XPathFactory.newInstance().newXPath()
    return Recebida(
        xp.evaluate("/pacs/EndToEndId", doc),
        xp.evaluate("/pacs/Amt", doc),
        xp.evaluate("/pacs/CdtrIBAN", doc))
}

fun main() {
    val ok = "<pacs><EndToEndId>E2E-9</EndToEndId>" +
        "<Amt>8000.00</Amt>" +
        "<CdtrIBAN>PT50000201231234567890154" +
        "</CdtrIBAN></pacs>"
    val sem = "<pacs><Amt>8000.00</Amt></pacs>"
    println(ler(ok))
    try {
        ler(sem)
    } catch (e: SAXException) {
        val msg = e.message?.substringBefore(":")
        println("rejeitada: $msg")
    }
}
```

```output
Recebida(e2e=E2E-9, valor=8000.00, iban=PT50000201231234567890154)
rejeitada: cvc-complex-type.2.4.a
```

```notes
10 = "Em produção, classes geradas do XSD (XML Schema Definition, Definição de Esquema XML) oficial, com JAXB (Jakarta XML Binding) ou Prowide."
33 = "O tipo gerado não sai da fronteira: o resto do serviço vê a sua data class."
```

```python name=iso20022.py
import xml.etree.ElementTree as ET
from dataclasses import dataclass

CAMPOS = ["EndToEndId", "Amt", "CdtrIBAN"]


@dataclass(frozen=True)
class Recebida:
    e2e: str
    valor: str
    iban: str


def ler(xml):
    raiz = ET.fromstring(xml)
    nomes = [filho.tag for filho in raiz]
    if raiz.tag != "pacs" or nomes != CAMPOS:
        raise ValueError(f"campos errados: {nomes}")
    return Recebida(*(filho.text for filho in raiz))


ok = ("<pacs><EndToEndId>E2E-9</EndToEndId>"
      "<Amt>8000.00</Amt>"
      "<CdtrIBAN>PT50000201231234567890154"
      "</CdtrIBAN></pacs>")
sem = "<pacs><Amt>8000.00</Amt></pacs>"
print(ler(ok))
try:
    ler(sem)
except ValueError as e:
    print("rejeitada:", e)
```

```output
Recebida(e2e='E2E-9', valor='8000.00', iban='PT50000201231234567890154')
rejeitada: campos errados: ['Amt']
```

```notes
17 = "A biblioteca padrão não valida XSD (XML Schema Definition, Definição de Esquema XML): só confiro nomes e ordem. Em produção, valide com `xmlschema` ou `lxml`."
19 = "Só a dataclass sai da fronteira: o resto do serviço não vê XML."
```

```go name=iso20022.go
package main

import (
	"encoding/xml"
	"fmt"
)

type Recebida struct {
	E2E   string `xml:"EndToEndId"`
	Valor string `xml:"Amt"`
	IBAN  string `xml:"CdtrIBAN"`
}

func ler(doc string) (Recebida, error) {
	var mensagem struct {
		XMLName xml.Name `xml:"pacs"`
		Recebida
	}
	err := xml.Unmarshal([]byte(doc), &mensagem)
	if err != nil {
		return Recebida{}, err
	}
	obrigatorios := []struct{ tag, valor string }{
		{"EndToEndId", mensagem.E2E},
		{"Amt", mensagem.Valor},
		{"CdtrIBAN", mensagem.IBAN},
	}
	for _, f := range obrigatorios {
		if f.valor == "" {
			return Recebida{}, fmt.Errorf("falta %s", f.tag)
		}
	}
	return mensagem.Recebida, nil
}

func main() {
	ok := "<pacs><EndToEndId>E2E-9</EndToEndId>" +
		"<Amt>8000.00</Amt>" +
		"<CdtrIBAN>PT50000201231234567890154" +
		"</CdtrIBAN></pacs>"
	sem := "<pacs><Amt>8000.00</Amt></pacs>"
	for _, doc := range []string{ok, sem} {
		r, err := ler(doc)
		if err != nil {
			fmt.Println("rejeitada:", err)
			continue
		}
		fmt.Printf("%+v\n", r)
	}
}
```

```output
{E2E:E2E-9 Valor:8000.00 IBAN:PT50000201231234567890154}
rejeitada: falta EndToEndId
```

```notes
14 = "A biblioteca padrão não valida XSD: o encoding/xml só mapeia. Aqui se confere apenas a presença; tipo e formato pedem outras checagens."
33 = "O formato XML não sai da fronteira: o resto do serviço vê a sua struct."
```

```typescript name=iso20022.ts
// só para esta forma fixa; XML real pede parser + XSD
const FORMA = new RegExp(
  "^<pacs><EndToEndId>([^<&]+)</EndToEndId>"
  + "<Amt>(\\d+\\.\\d{2})</Amt>"
  + "<CdtrIBAN>([A-Z0-9]+)</CdtrIBAN></pacs>$");

type Recebida =
  { e2e: string; valor: string; iban: string };

function ler(xml: string): Recebida {
  const m = FORMA.exec(xml);
  if (!m) throw new Error("fora do formato");
  return { e2e: m[1]!, valor: m[2]!, iban: m[3]! };
}

const ok = "<pacs><EndToEndId>E2E-9</EndToEndId>"
  + "<Amt>8000.00</Amt>"
  + "<CdtrIBAN>PT50000201231234567890154"
  + "</CdtrIBAN></pacs>";
const sem = "<pacs><Amt>8000.00</Amt></pacs>";
const r = ler(ok);
console.log(`${r.e2e} | ${r.valor} | ${r.iban}`);
try {
  ler(sem);
} catch (e) {
  if (e instanceof Error)
    console.log("rejeitada: " + e.message);
}
```

```output
E2E-9 | 8000.00 | PT50000201231234567890154
rejeitada: fora do formato
```

```notes
2 = "Em produção, um parser de XML com o XSD (XML Schema Definition) oficial, ou tipos gerados dele."
13 = "O formato do banco não passa da borda: o resto do serviço vê o seu tipo."
```

```csharp name=Iso20022.cs
using System.Globalization;
using System.Xml;
using System.Xml.Linq;
using System.Xml.Schema;

CultureInfo.CurrentCulture = CultureInfo.InvariantCulture;
const string Xsd = """
    <schema xmlns="http://www.w3.org/2001/XMLSchema">
      <element name="pacs"><complexType><sequence>
        <element name="EndToEndId" type="string"/>
        <element name="Amt" type="decimal"/>
        <element name="CdtrIBAN" type="string"/>
      </sequence></complexType></element>
    </schema>
    """;
var esquemas = new XmlSchemaSet();
esquemas.Add(null, XmlReader.Create(new StringReader(Xsd)));

var ok = "<pacs><EndToEndId>E2E-9</EndToEndId>"
    + "<Amt>8000.00</Amt>"
    + "<CdtrIBAN>PT50000201231234567890154"
    + "</CdtrIBAN></pacs>";
var incompleto = "<pacs><Amt>8000.00</Amt></pacs>";
Console.WriteLine(Ler(ok));
try
{
    Ler(incompleto);
}
catch (XmlSchemaValidationException e)
{
    Console.WriteLine($"rejeitada: {e.Message.Split('.')[0]}");
}

Recebida Ler(string xml)
{
    var doc = XDocument.Parse(xml);
    doc.Validate(esquemas, null); // sem handler: lanca
    var raiz = doc.Root!;
    return new Recebida(
        (string)raiz.Element("EndToEndId")!,
        (decimal)raiz.Element("Amt")!,
        (string)raiz.Element("CdtrIBAN")!);
}

record Recebida(string E2E, decimal Valor, string Iban);
```

```output
Recebida { E2E = E2E-9, Valor = 8000.00, Iban = PT50000201231234567890154 }
rejeitada: The element 'pacs' has invalid child element 'Amt'
```

```notes
37 = "Em produção, classes geradas do XSD (XML Schema Definition) oficial substituem a leitura escrita à mão."
39 = "Os tipos do XML não saem da fronteira: o resto do serviço vê o seu record."
```

## pci-v4.md

```md
# O escopo PCI não zera
- Com campos hospedados, você cai no **SAQ A** (Self-Assessment Questionnaire A, Questionário de Autoavaliação A), o mais leve. Mas o escopo nunca zera.
- A página que carrega o campo pode ser adulterada por script (skimming): a integridade dos scripts dela continua obrigatória.
```

```panel
kind = "list"
title = "O que puxa o escopo de volta"
items = [
  "Um proxy que lê o corpo da requisição.",
  "Log no gateway.",
  "PAN numa fila.",
]
```
