+++
title = "Sistema de pagamentos"
npc = "Calculista Graciete Viga"
hello = [
  "Capacete na cabeça. Este prédio é o do dinheiro.",
  "Aqui a carga é pouca. O que derruba é uma viga mal apoiada no PSP.",
]
after = "Calculou a cota do PSP? Então pode subir a laje."

[techniques.psp-outside-transaction]
name = "PSP fora da transação"
desc = "Trava a chave numa transação curta, chama o PSP sem transação aberta e grava o resultado em outra: com o PSP lento, o pool não esgota."

[techniques.psp-quota-for-auth]
name = "Cota do PSP só para a autorização"
desc = "No pico, a cota do PSP fica para a autorização, que tem cliente na tela; repasses, estornos e consultas saem da requisição e correm no ritmo da média."

[techniques.webhook-inbox]
name = "Webhook: grava e responde"
desc = "O endpoint verifica, grava o evento na inbox e responde 2xx na hora; workers processam no seu ritmo."
+++

# Correção antes de vazão

- Dez milhões por dia são ~580 pagamentos/s no pico: o desafio é nunca cobrar duas vezes, não a vazão.
- O teto vem de fora: a cota do PSP é por conta e não sobe com mais máquinas.
- Só a autorização fica síncrona; repasse, estorno e consulta de status vão por fila.

## ideia.md

```md
# Pagamentos: o problema é correção
- 10 milhões por dia dão ~116/s. No pico de 5x, ~580/s. O Postgres aguenta.
- Pagamento em 3 s é aceitável. Cobrança duplicada ou registro perdido, não.
- O teto vem de fora: a cota do **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento) é por conta.
- O PSP guarda o cartão e te dá um token. Isso tira você da maior parte do **PCI DSS** (Payment Card Industry Data Security Standard, Padrão de Segurança de Dados da Indústria de Cartões).
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) satura antes: 200 threads ÷ 0,5 s = 400/s por instância.
```

```notes
2 = "São 30 milhões de lançamentos por dia no ledger, guardados por anos por exigência fiscal."
6 = "É a lei de Little da Usina: threads ÷ tempo de espera."
```

```typescript name=ideia.md
# Pagamentos: o problema é correção
- 10 milhões por dia dão ~116/s. No pico de 5x, ~580/s. O Postgres aguenta.
- Pagamento em 3 s é aceitável. Cobrança duplicada ou registro perdido, não.
- O teto vem de fora: a cota do **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento) é por conta.
- O PSP guarda o cartão e te dá um token. Isso tira você da maior parte do **PCI DSS** (Payment Card Industry Data Security Standard, Padrão de Segurança de Dados da Indústria de Cartões).
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) satura antes: 200 conexões ao PSP ÷ 0,5 s = 400/s por instância.
```

```notes
2 = "São 30 milhões de lançamentos por dia no ledger, guardados por anos por exigência fiscal."
6 = "É a lei de Little da Usina: chamadas em andamento ÷ tempo de espera. O Node não tem thread por requisição: aqui o teto são as conexões."
```

```go name=ideia.md
# Pagamentos: o problema é correção
- 10 milhões por dia dão ~116/s. No pico de 5x, ~580/s. O Postgres aguenta.
- Pagamento em 3 s é aceitável. Cobrança duplicada ou registro perdido, não.
- O teto vem de fora: a cota do **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento) é por conta.
- O PSP guarda o cartão e te dá um token. Isso tira você da maior parte do **PCI DSS** (Payment Card Industry Data Security Standard, Padrão de Segurança de Dados da Indústria de Cartões).
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) satura antes: 200 chamadas ao PSP em voo ÷ 0,5 s = 400/s por instância.
```

```notes
2 = "São 30 milhões de lançamentos por dia no ledger, guardados por anos por exigência fiscal."
6 = "É a lei de Little da Usina: chamadas em voo ÷ tempo de espera. Em Go, o `Transport.MaxConnsPerHost` pode limitar as conexões com o PSP."
```

```ruby name=ideia.md
# Pagamentos: o problema é correção
- 10 milhões por dia dão ~116/s. No pico de 5x, ~580/s. O Postgres aguenta.
- Pagamento em 3 s é aceitável. Cobrança duplicada ou registro perdido, não.
- O teto vem de fora: a cota do **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento) é por conta.
- O PSP guarda o cartão e te dá um token. Isso tira você da maior parte do **PCI DSS** (Payment Card Industry Data Security Standard, Padrão de Segurança de Dados da Indústria de Cartões).
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) satura antes: 200 threads do Puma ÷ 0,5 s = 400/s por instância.
```

```notes
2 = "São 30 milhões de lançamentos por dia no ledger, guardados por anos por exigência fiscal."
6 = "Lei de Little, da Usina: threads ÷ tempo de espera. No Puma, são processos × threads: esperando o PSP, a thread solta a GVL, mas continua ocupada."
```

```csharp name=ideia.md
# Pagamentos: o problema é correção
- 10 milhões por dia dão ~116/s. No pico de 5x, ~580/s. O Postgres aguenta.
- Pagamento em 3 s é aceitável. Cobrança duplicada ou registro perdido, não.
- O teto vem de fora: a cota do **PSP** (Payment Service Provider, Provedor de Serviços de Pagamento) é por conta.
- O PSP guarda o cartão e te dá um token. Isso tira você da maior parte do **PCI DSS** (Payment Card Industry Data Security Standard, Padrão de Segurança de Dados da Indústria de Cartões).
- A **API** (Application Programming Interface, Interface de Programação de Aplicações) satura antes: 200 chamadas ao PSP em voo ÷ 0,5 s = 400/s por instância.
```

```notes
2 = "São 30 milhões de lançamentos por dia no ledger, guardados por anos por exigência fiscal."
6 = "Lei de Little, da Usina: chamadas em voo ÷ espera. O `await` não segura thread, e o `HttpClient` só limita conexões por servidor com `MaxConnectionsPerServer`."
```

```panel
kind = "table"
title = "Precisa x pode ceder"
header = ["Precisa", "Pode ceder"]
rows = [
  ["Nunca cobrar duas vezes", "Latência de segundos"],
  ["Nunca perder registro", "Resposta na hora em repasse e estorno"],
  ["Auditoria completa", "Vazão: é pouca"],
]
```

## CapacidadePsp.java

```java
public class CapacidadePsp {
    // premissas da pagina (ilustrativas)
    static final double THREADS = 200;
    static final double ESPERA = 0.5; // s no PSP
    static final double COTA = 1_000; // req/s
    static final double OUTRAS = 0.5; // por pag.
    static final double PICO = 5;

    static void p(String nome, double v) {
        System.out.printf("%-28s %4.0f pag/s%n", nome, v);
    }

    public static void main(String[] args) {
        double media = 10_000_000 / 86_400.0;
        double pico = media * PICO;
        p("media", media);
        p("pico", pico);
        // lei de Little: threads / espera
        p("API, por instancia", THREADS / ESPERA);
        // calculado: cota / chamadas ao PSP
        // por pagamento no pico
        double sinc = COTA / (1 + OUTRAS);
        double fila = COTA / (1 + OUTRAS / PICO);
        p("teto pelo PSP, tudo sincrono", sinc);
        p("teto pelo PSP, resto na fila", fila);
        // 8 escritas por pagamento, 10 mil/s
        p("banco", 10_000 / 8.0);
        System.out.printf("folga sobre o pico: "
            + "sincrono %d%%, com fila %d%%%n",
            Math.round((sinc / pico - 1) * 100),
            Math.round((fila / pico - 1) * 100));
    }
}
```

```output
media                         116 pag/s
pico                          579 pag/s
API, por instancia            400 pag/s
teto pelo PSP, tudo sincrono  667 pag/s
teto pelo PSP, resto na fila  909 pag/s
banco                        1250 pag/s
folga sobre o pico: sincrono 15%, com fila 57%
```

```notes
22 = "No pico, cada pagamento gasta 1 autorização + 0,5 outra chamada: 1.000 ÷ 1,5."
23 = "Com fila, as outras chamadas andam no ritmo da média: ~0,1 por pagamento no pico, 1.000 ÷ 1,1."
```

```python name=capacidade_psp.py
# premissas da página (ilustrativas)
THREADS = 200
ESPERA = 0.5  # s no PSP
COTA = 1_000  # req/s
OUTRAS = 0.5  # por pag.
PICO = 5


def p(nome: str, v: float) -> None:
    print(f"{nome:<28} {v:4.0f} pag/s")


media = 10_000_000 / 86_400
pico = media * PICO
p("média", media)
p("pico", pico)
# lei de Little: threads / espera
p("API, por instância", THREADS / ESPERA)
# calculado: cota / chamadas ao PSP
# por pagamento no pico
sinc = COTA / (1 + OUTRAS)
fila = COTA / (1 + OUTRAS / PICO)
p("teto pelo PSP, tudo síncrono", sinc)
p("teto pelo PSP, resto na fila", fila)
# 8 escritas por pagamento, 10 mil/s
p("banco", 10_000 / 8)
print(f"folga sobre o pico: "
      f"síncrono {sinc / pico - 1:.0%}, "
      f"com fila {fila / pico - 1:.0%}")
```

```output
média                         116 pag/s
pico                          579 pag/s
API, por instância            400 pag/s
teto pelo PSP, tudo síncrono  667 pag/s
teto pelo PSP, resto na fila  909 pag/s
banco                        1250 pag/s
folga sobre o pico: síncrono 15%, com fila 57%
```

```notes
21 = "No pico, cada pagamento gasta 1 autorização + 0,5 outra chamada: 1.000 ÷ 1,5."
22 = "Com fila, as outras chamadas andam no ritmo da média: ~0,1 por pagamento no pico, 1.000 ÷ 1,1."
```

```typescript name=capacidade-psp.ts
// premissas da página (ilustrativas)
const CONNECTIONS = 200; // para o PSP, por instância
const ESPERA = 0.5; // s no PSP
const COTA = 1_000; // req/s
const OUTRAS = 0.5; // por pag.
const PICO = 5;

const mostra = (nome: string, v: number): void => {
  const value = v.toFixed(0).padStart(4);
  console.log(`${nome.padEnd(28)} ${value} pag/s`);
};

const media = 10_000_000 / 86_400;
const pico = media * PICO;
mostra("média", media);
mostra("pico", pico);
// lei de Little: em voo / espera
mostra("API, por instância", CONNECTIONS / ESPERA);
// calculado: cota / chamadas ao PSP
// por pagamento no pico
const sinc = COTA / (1 + OUTRAS);
const fila = COTA / (1 + OUTRAS / PICO);
mostra("teto pelo PSP, tudo síncrono", sinc);
mostra("teto pelo PSP, resto na fila", fila);
// 8 escritas por pagamento, 10 mil/s
mostra("banco", 10_000 / 8);

const folga = (teto: number): string =>
  `${Math.round((teto / pico - 1) * 100)}%`;
console.log(
  `folga sobre o pico: síncrono ${folga(sinc)}, ` +
    `com fila ${folga(fila)}`,
);
```

```output
média                         116 pag/s
pico                          579 pag/s
API, por instância            400 pag/s
teto pelo PSP, tudo síncrono  667 pag/s
teto pelo PSP, resto na fila  909 pag/s
banco                        1250 pag/s
folga sobre o pico: síncrono 15%, com fila 57%
```

```notes
21 = "No pico, cada pagamento gasta 1 autorização + 0,5 outra chamada: 1.000 ÷ 1,5."
22 = "Com fila, as outras chamadas andam no ritmo da média: ~0,1 por pagamento no pico, 1.000 ÷ 1,1."
```

```kotlin name=capacidadePsp.kt
import java.util.Locale
import kotlin.math.roundToInt

// premissas da página (ilustrativas)
const val THREADS = 200.0
const val ESPERA = 0.5 // s no PSP
const val COTA = 1_000.0 // req/s
const val OUTRAS = 0.5 // por pag.
const val PICO = 5

fun linha(nome: String, v: Double) =
    println("%-28s %4.0f pag/s".format(Locale.US, nome, v))

fun main() {
    val media = 10_000_000 / 86_400.0
    val pico = media * PICO
    linha("média", media)
    linha("pico", pico)
    // lei de Little: threads / espera
    linha("API, por instância", THREADS / ESPERA)
    // cota / chamadas ao PSP por pagamento no pico
    val sinc = COTA / (1 + OUTRAS)
    val fila = COTA / (1 + OUTRAS / PICO)
    linha("teto pelo PSP, tudo síncrono", sinc)
    linha("teto pelo PSP, resto na fila", fila)
    // 8 escritas por pagamento, 10 mil/s
    linha("banco", 10_000 / 8.0)
    fun folga(teto: Double) =
        ((teto / pico - 1) * 100).roundToInt()
    println("folga sobre o pico: síncrono " +
        "${folga(sinc)}%, com fila ${folga(fila)}%")
}
```

```output
média                         116 pag/s
pico                          579 pag/s
API, por instância            400 pag/s
teto pelo PSP, tudo síncrono  667 pag/s
teto pelo PSP, resto na fila  909 pag/s
banco                        1250 pag/s
folga sobre o pico: síncrono 15%, com fila 57%
```

```notes
22 = "No pico, cada pagamento gasta 1 autorização + 0,5 outra chamada: 1.000 ÷ 1,5."
23 = "Com fila, as outras chamadas andam no ritmo da média: ~0,1 por pagamento no pico, 1.000 ÷ 1,1."
```

```go name=capacidade_psp.go
package main

import "fmt"

// premissas da página (ilustrativas)
const (
	emVoo     = 200.0 // chamadas ao PSP
	espera    = 0.5   // s no PSP
	cota      = 1_000.0
	outras    = 0.5 // por pag.
	fatorPico = 5.0
)

func p(nome string, v float64) {
	fmt.Printf("%-28s %4.0f pag/s\n", nome, v)
}

func main() {
	media := 10_000_000 / 86_400.0
	pico := media * fatorPico
	p("media", media)
	p("pico", pico)
	// lei de Little: em voo / espera
	p("API, por instancia", emVoo/espera)
	// calculado: cota / chamadas ao PSP
	// por pagamento no pico
	sinc := cota / (1 + outras)
	fila := cota / (1 + outras/fatorPico)
	p("teto pelo PSP, tudo sincrono", sinc)
	p("teto pelo PSP, resto na fila", fila)
	// 8 escritas por pagamento, 10 mil/s
	p("banco", 10_000/8.0)
	fmt.Printf("folga sobre o pico: "+
		"sincrono %.0f%%, com fila %.0f%%\n",
		(sinc/pico-1)*100,
		(fila/pico-1)*100)
}
```

```output
media                         116 pag/s
pico                          579 pag/s
API, por instancia            400 pag/s
teto pelo PSP, tudo sincrono  667 pag/s
teto pelo PSP, resto na fila  909 pag/s
banco                        1250 pag/s
folga sobre o pico: sincrono 15%, com fila 57%
```

```notes
27 = "No pico, cada pagamento gasta 1 autorização + 0,5 outra chamada: 1.000 ÷ 1,5."
28 = "Com fila, as outras chamadas andam no ritmo da média: ~0,1 por pagamento no pico, 1.000 ÷ 1,1."
```

```ruby name=capacidade_psp.rb
# premissas da página (ilustrativas)
THREADS = 200
ESPERA = 0.5 # s no PSP
COTA = 1_000 # req/s
OUTRAS = 0.5 # por pag.
PICO = 5

def mostra(nome, taxa)
  linha = "%<nome>-28s %<taxa>4.0f pag/s"
  puts format(linha, nome:, taxa:)
end

media = 10_000_000 / 86_400.0
pico = media * PICO
mostra("media", media)
mostra("pico", pico)
# lei de Little: threads / espera
mostra("API, por instancia", THREADS / ESPERA)
# conta: cota / chamadas ao PSP
# por pagamento no pico
sincrono = COTA / (1 + OUTRAS)
com_fila = COTA / (1 + (OUTRAS / PICO))
mostra("teto PSP, tudo sincrono", sincrono)
mostra("teto PSP, resto em fila", com_fila)
# 8 escritas por pagamento, 10 mil/s
mostra("banco", 10_000 / 8.0)
folga = ->(teto) { (((teto / pico) - 1) * 100).round }
puts "folga sobre o pico: " \
     "sincrono #{folga.call(sincrono)}%, " \
     "com fila #{folga.call(com_fila)}%"
```

```output
media                         116 pag/s
pico                          579 pag/s
API, por instancia            400 pag/s
teto PSP, tudo sincrono       667 pag/s
teto PSP, resto em fila       909 pag/s
banco                        1250 pag/s
folga sobre o pico: sincrono 15%, com fila 57%
```

```notes
21 = "No pico, cada pagamento gasta 1 autorização + 0,5 outra chamada: 1.000 ÷ 1,5."
22 = "Com fila, as outras chamadas andam no ritmo da média: ~0,1 por pagamento no pico, 1.000 ÷ 1,1."
```

```csharp name=capacidade_psp.cs
// premissas da página (ilustrativas)
const double EmVoo = 200;   // chamadas ao PSP
const double Espera = 0.5;  // s no PSP
const double Cota = 1_000;  // req/s
const double Outras = 0.5;  // por pag.
const double Pico = 5;

void P(string nome, double v) =>
    Console.WriteLine($"{nome,-28} {v,4:F0} pag/s");

var media = 10_000_000 / 86_400.0;
var pico = media * Pico;
P("média", media);
P("pico", pico);
// lei de Little: chamadas em voo / espera
P("API, por instância", EmVoo / Espera);
// calculado: cota / chamadas ao PSP
// por pagamento no pico
var sinc = Cota / (1 + Outras);
var fila = Cota / (1 + Outras / Pico);
P("teto pelo PSP, tudo síncrono", sinc);
P("teto pelo PSP, resto na fila", fila);
// 8 escritas por pagamento, 10 mil/s
P("banco", 10_000 / 8.0);
var folgaSinc = Math.Round((sinc / pico - 1) * 100);
var folgaFila = Math.Round((fila / pico - 1) * 100);
Console.WriteLine($"folga sobre o pico: síncrono {folgaSinc}%, "
    + $"com fila {folgaFila}%");
```

```output
média                         116 pag/s
pico                          579 pag/s
API, por instância            400 pag/s
teto pelo PSP, tudo síncrono  667 pag/s
teto pelo PSP, resto na fila  909 pag/s
banco                        1250 pag/s
folga sobre o pico: síncrono 15%, com fila 57%
```

```notes
19 = "No pico, cada pagamento gasta 1 autorização + 0,5 outra chamada: 1.000 ÷ 1,5."
20 = "Com fila, as outras chamadas andam no ritmo da média: ~0,1 por pagamento no pico, 1.000 ÷ 1,1."
```

```panel
kind = "bars"
title = "Quem limita, em pagamentos/s"
caption = "Tudo síncrono deixa só 15% de folga sobre o pico. Com fila, 57%."
unit = "pag/s"
items = [
  { label = "média", value = 116.0, color = "ok", text = "116" },
  { label = "pico", value = 579.0, color = "acento", text = "579" },
  { label = "teto síncrono", value = 667.0, color = "erro", text = "667" },
  { label = "teto com fila", value = 909.0, color = "tipo", text = "909" },
]
```

## incidente-blackfriday.log

{{quiz:c1-incident-1}}

# A chave atravessa a fronteira

- Uma chave por intenção de pagamento, travada pelo INSERT na chave primária (merchant_id, key), nunca por SELECT antes.
- Repetição concluída devolve a resposta guardada, em andamento dá 409, corpo diferente dá 422.
- O serviço manda ao PSP outra chave, estável: o id interno do pagamento.

## ideia.md

```md
# A chave atravessa a fronteira
- Repetição vem de três lugares: o cliente após timeout, o duplo clique e **o próprio serviço** chamando o PSP.
- Uma chave por **intenção** de pagamento, não por toque. Vale por lojista: chave primária `(merchant_id, key)`.
- A trava é o `INSERT` sob a chave primária. Nunca um `SELECT` antes.
- Ao PSP vai outra chave: o `paymentId`, criado na mesma transação que trava a do cliente.
```

```notes
5 = "A chave do cliente expira em ~24 h e pode voltar. O id do pagamento é seu e nunca muda."
```

```panel
kind = "table"
title = "Os desfechos de uma repetição"
header = ["Chegou", "Resposta"]
rows = [
  ["mesma chave e corpo, concluída", "`201` com a resposta guardada"],
  ["mesma chave, ainda em andamento", "`409 Conflict`"],
  ["mesma chave, corpo diferente", "`422`"],
  ["cartão recusado", "`402`, guardado com a chave"],
  ["timeout no PSP", "`202 PENDING`"],
]
```

## incidente-retry.log

{{quiz:c2-incident-1}}

## ChaveNoPsp.java

```java
import java.util.*;

public class ChaveNoPsp {
    static final Map<String, String> psp =
        new HashMap<>();
    static int cobrancas;

    // PSP que honra a chave: repetiu, devolve a cobranca
    static String cobrar(String chave) {
        if (chave == null) return "ch_" + ++cobrancas;
        return psp.computeIfAbsent(chave,
            k -> "ch_" + ++cobrancas);
    }

    static void cenario(String nome, String chave) {
        cobrancas = 0;
        psp.clear();
        cobrar(chave);                // timeout
        String retry = cobrar(chave); // serviço repete
        System.out.println(nome + ": cobrancas "
            + cobrancas + ", retry " + retry);
    }

    record Chave(String corpo, boolean pronta) {}
    static final Map<String, Chave> chaves =
        new HashMap<>();

    static String receber(String k, String corpo) {
        var antes = chaves.putIfAbsent(k,
            new Chave(corpo, false));
        if (antes == null) return "cobra";
        if (!antes.corpo().equals(corpo)) return "422";
        return antes.pronta() ? "201 guardado" : "409";
    }

    public static void main(String[] a) {
        cenario("sem chave", null);
        cenario("com paymentId", "pay_81");
        System.out.println(receber("k1", "100"));
        System.out.println(receber("k1", "100"));
        chaves.put("k1", new Chave("100", true));
        System.out.println(receber("k1", "100"));
        System.out.println(receber("k1", "999"));
    }
}
```

```output
sem chave: cobrancas 2, retry ch_2
com paymentId: cobrancas 1, retry ch_1
cobra
409
201 guardado
422
```

```notes
29 = "No banco, é `INSERT ... ON CONFLICT DO NOTHING`: zero linhas inseridas significa que perdeu a corrida."
32 = "O corpo diferente é checado antes do estado: a mesma chave com outro pedido é erro do cliente."
```

```python name=chave_no_psp.py
from typing import NamedTuple

psp: dict[str, str] = {}
cobrancas = 0


def nova_cobranca() -> str:
    global cobrancas
    cobrancas += 1
    return f"ch_{cobrancas}"


# PSP que honra a chave: repetiu, devolve a cobrança
def cobrar(chave: str | None) -> str:
    if chave is None:
        return nova_cobranca()
    if chave not in psp:
        psp[chave] = nova_cobranca()
    return psp[chave]


def cenario(nome: str, chave: str | None) -> None:
    global cobrancas
    cobrancas = 0
    psp.clear()
    cobrar(chave)  # timeout
    retry = cobrar(chave)  # o serviço repete
    print(f"{nome}: cobranças {cobrancas}, retry {retry}")


class Chave(NamedTuple):
    corpo: str
    pronta: bool


chaves: dict[str, Chave] = {}


def receber(k: str, corpo: str) -> str:
    nova = Chave(corpo, False)
    antes = chaves.setdefault(k, nova)
    if antes is nova:
        return "cobra"
    if antes.corpo != corpo:
        return "422"
    return "201 guardado" if antes.pronta else "409"


cenario("sem chave", None)
cenario("com paymentId", "pay_81")
print(receber("k1", "100"))
print(receber("k1", "100"))
chaves["k1"] = Chave("100", True)
print(receber("k1", "100"))
print(receber("k1", "999"))
```

```output
sem chave: cobranças 2, retry ch_2
com paymentId: cobranças 1, retry ch_1
cobra
409
201 guardado
422
```

```notes
41 = "No banco, é `INSERT ... ON CONFLICT DO NOTHING`: zero linhas inseridas significa que perdeu a corrida."
44 = "O corpo diferente é checado antes do estado: a mesma chave com outro pedido é erro do cliente."
```

```typescript name=chave-no-psp.ts
const psp = new Map<string, string>();
let cobrancas = 0;
const novaCobranca = (): string => `ch_${++cobrancas}`;

// PSP que honra a chave: repetiu, devolve a cobrança
function cobrar(chave?: string): string {
  if (chave === undefined) return novaCobranca();
  return psp.getOrInsertComputed(chave, novaCobranca);
}

function cenario(nome: string, chave?: string): void {
  cobrancas = 0;
  psp.clear();
  cobrar(chave); // timeout
  const retry = cobrar(chave); // o serviço repete
  console.log(
    `${nome}: cobranças ${cobrancas}, retry ${retry}`,
  );
}

type Chave = { corpo: string; pronta: boolean };
const chaves = new Map<string, Chave>();

function receber(k: string, corpo: string): string {
  const antes = chaves.get(k);
  if (!antes) {
    chaves.set(k, { corpo, pronta: false });
    return "cobra";
  }
  if (antes.corpo !== corpo) return "422";
  return antes.pronta ? "201 guardado" : "409";
}

cenario("sem chave");
cenario("com paymentId", "pay_81");
console.log(receber("k1", "100"));
console.log(receber("k1", "100"));
chaves.set("k1", { corpo: "100", pronta: true });
console.log(receber("k1", "100"));
console.log(receber("k1", "999"));
```

```output
sem chave: cobranças 2, retry ch_2
com paymentId: cobranças 1, retry ch_1
cobra
409
201 guardado
422
```

```notes
25 = "Sem `await` entre o `get` e o `set`: nada roda no meio neste processo. No banco, é `INSERT ... ON CONFLICT DO NOTHING`."
30 = "O corpo diferente é checado antes do estado: a mesma chave com outro pedido é erro do cliente."
```

```kotlin name=chaveNoPsp.kt
val psp = mutableMapOf<String, String>()
var cobrancas = 0

fun novaCobranca() = "ch_${++cobrancas}"

// PSP que honra a chave: repetiu, devolve a cobrança
fun cobrar(chave: String?): String =
    if (chave == null) novaCobranca()
    else psp.getOrPut(chave) { novaCobranca() }

fun cenario(nome: String, chave: String?) {
    cobrancas = 0
    psp.clear()
    cobrar(chave) // timeout
    val retry = cobrar(chave) // serviço repete
    println("$nome: cobranças $cobrancas, retry $retry")
}

data class Chave(val corpo: String, val pronta: Boolean = false)

val chaves = mutableMapOf<String, Chave>()

fun receber(k: String, corpo: String): String {
    val antes = chaves.putIfAbsent(k, Chave(corpo))
        ?: return "cobra"
    return when {
        antes.corpo != corpo -> "422"
        antes.pronta -> "201 guardado"
        else -> "409"
    }
}

fun main() {
    cenario("sem chave", null)
    cenario("com paymentId", "pay_81")
    println(receber("k1", "100"))
    println(receber("k1", "100"))
    chaves["k1"] = Chave("100", pronta = true)
    println(receber("k1", "100"))
    println(receber("k1", "999"))
}
```

```output
sem chave: cobranças 2, retry ch_2
com paymentId: cobranças 1, retry ch_1
cobra
409
201 guardado
422
```

```notes
24 = "No banco, é `INSERT ... ON CONFLICT DO NOTHING`: zero linhas inseridas significa que perdeu a corrida."
27 = "O corpo diferente é checado antes do estado: a mesma chave com outro pedido é erro do cliente."
```

```go name=chave_no_psp.go
package main

import (
	"fmt"
	"sync"
)

var (
	psp       = map[string]string{}
	cobrancas int
)

func novaCobranca() string {
	cobrancas++
	return fmt.Sprintf("ch_%d", cobrancas)
}

// PSP que honra a chave: repetiu, devolve a cobrança
func cobrar(chave string) string {
	if chave == "" {
		return novaCobranca()
	}
	if _, ok := psp[chave]; !ok {
		psp[chave] = novaCobranca()
	}
	return psp[chave]
}

func cenario(nome, chave string) {
	cobrancas = 0
	clear(psp)
	cobrar(chave)          // timeout
	retry := cobrar(chave) // serviço repete
	fmt.Printf("%s: cobrancas %d, retry %s\n",
		nome, cobrancas, retry)
}

type registro struct {
	conteudo string
	pronta   bool
}

var (
	mu     sync.Mutex
	chaves = map[string]registro{}
)

func receber(k, conteudo string) string {
	mu.Lock()
	defer mu.Unlock()
	antes, visto := chaves[k]
	if !visto {
		chaves[k] = registro{conteudo: conteudo}
		return "cobra"
	}
	if antes.conteudo != conteudo {
		return "422"
	}
	if antes.pronta {
		return "201 guardado"
	}
	return "409"
}

func main() {
	cenario("sem chave", "")
	cenario("com paymentId", "pay_81")
	fmt.Println(receber("k1", "100"))
	fmt.Println(receber("k1", "100"))
	chaves["k1"] = registro{"100", true}
	fmt.Println(receber("k1", "100"))
	fmt.Println(receber("k1", "999"))
}
```

```output
sem chave: cobrancas 2, retry ch_2
com paymentId: cobrancas 1, retry ch_1
cobra
409
201 guardado
422
```

```notes
51 = "O mutex faz da consulta e da escrita um passo só. No banco, o `INSERT ... ON CONFLICT DO NOTHING` faz isso: a chave primária escolhe o vencedor."
56 = "O corpo diferente é checado antes do estado: a mesma chave com outro pedido é erro do cliente."
```

```ruby name=chave_no_psp.rb
require "concurrent"

# PSP que honra a chave: repetiu, devolve a cobranca
class Psp
  attr_reader :cobrancas

  def initialize
    @por_chave = Concurrent::Map.new
    @cobrancas = 0
  end

  def cobrar(chave)
    return nova_cobranca if chave.nil?

    @por_chave.compute_if_absent(chave) { nova_cobranca }
  end

  private

  def nova_cobranca = "ch_#{@cobrancas += 1}"
end

def cenario(nome, chave)
  psp = Psp.new
  psp.cobrar(chave) # timeout
  repetida = psp.cobrar(chave) # o servico repete
  puts "#{nome}: cobrancas #{psp.cobrancas}, " \
       "retry #{repetida}"
end

Chave = Data.define(:corpo, :pronta)
CHAVES = Concurrent::Map.new

def receber(chave, corpo)
  nova = Chave.new(corpo:, pronta: false)
  antes = CHAVES.put_if_absent(chave, nova)
  return "cobra" if antes.nil?
  return "422" if antes.corpo != corpo

  antes.pronta ? "201 guardado" : "409"
end

cenario("sem chave", nil)
cenario("com payment_id", "pay_81")
puts receber("k1", "100")
puts receber("k1", "100")
CHAVES["k1"] = Chave.new(corpo: "100", pronta: true)
puts receber("k1", "100")
puts receber("k1", "999")
```

```output
sem chave: cobrancas 2, retry ch_2
com payment_id: cobrancas 1, retry ch_1
cobra
409
201 guardado
422
```

```notes
36 = "`put_if_absent` devolve nil para quem inseriu. No banco, é `INSERT ... ON CONFLICT DO NOTHING`: zero linhas significa que perdeu a corrida."
38 = "O corpo diferente é checado antes do estado: a mesma chave com outro pedido é erro do cliente."
```

```csharp name=chave_no_psp.cs
using System.Collections.Concurrent;

var psp = new Dictionary<string, string>();
var cobrancas = 0;

// PSP que honra a chave: repetiu, devolve a cobrança
string Cobrar(string? chave)
{
    if (chave is null) return "ch_" + ++cobrancas;
    if (!psp.TryGetValue(chave, out var cobranca))
        psp[chave] = cobranca = "ch_" + ++cobrancas;
    return cobranca;
}

void Cenario(string nome, string? chave)
{
    cobrancas = 0;
    psp.Clear();
    Cobrar(chave);             // timeout
    var retry = Cobrar(chave); // serviço repete
    Console.WriteLine($"{nome}: cobranças {cobrancas}, "
        + $"retry {retry}");
}

var chaves = new ConcurrentDictionary<string, Chave>();

string Receber(string k, string corpo)
{
    if (chaves.TryAdd(k, new Chave(corpo, false)))
        return "cobra";
    var antes = chaves[k];
    if (antes.Corpo != corpo) return "422";
    return antes.Pronta ? "201 guardado" : "409";
}

Cenario("sem chave", null);
Cenario("com paymentId", "pay_81");
Console.WriteLine(Receber("k1", "100"));
Console.WriteLine(Receber("k1", "100"));
chaves["k1"] = new Chave("100", true);
Console.WriteLine(Receber("k1", "100"));
Console.WriteLine(Receber("k1", "999"));

record Chave(string Corpo, bool Pronta);
```

```output
sem chave: cobranças 2, retry ch_2
com paymentId: cobranças 1, retry ch_1
cobra
409
201 guardado
422
```

```notes
29 = "`TryAdd` devolve false para quem chegou depois. No banco, quem faz isso é a chave primária: com EF Core, o `SaveChangesAsync` lança `DbUpdateException`."
32 = "O corpo diferente é checado antes do estado: a mesma chave com outro pedido é erro do cliente."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Três passos, e o timeout que não diz nada

- Transação curta trava a chave, o PSP é chamado sem transação, outra transação curta grava pagamento, ledger, outbox e resposta.
- Recusa é resultado (402 guardado); falha antes de sair libera a chave; o resto é desconhecido: PENDING e 202.
- Timeout nunca vira FAILED por suposição, senão o cliente paga de novo.

## ideia.md

```md
# Três passos, e o PSP no meio
1. Transação curta: trava a chave e cria o pagamento `CREATED`.
2. Chama o PSP, sem transação aberta.
3. Transação curta: grava pagamento, ledger, outbox e resposta juntos.
O cliente **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) do PSP decide o desfecho pela exceção.
Dentro da transação, o PSP lento prende conexões do pool. E o rollback não desfaz a cobrança.
```

```notes
2 = "O pagamento nasce antes da chamada: se o serviço cair, a recuperação acha o paymentId e sabe qual chave repetir."
```

```go name=ideia.md
# Três passos, e o PSP no meio
1. Transação curta: trava a chave e cria o pagamento `CREATED`.
2. Chama o PSP, sem transação aberta.
3. Transação curta: grava pagamento, ledger, outbox e resposta juntos.
O cliente **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) do PSP decide o desfecho pelo erro devolvido.
Dentro da transação, o PSP lento prende conexões do pool. E o rollback não desfaz a cobrança.
```

```notes
2 = "O pagamento nasce antes da chamada: se o serviço cair, a recuperação acha o paymentId e sabe qual chave repetir."
```

```csharp name=ideia.md
# Três passos, e o PSP no meio
1. Transação curta: trava a chave e cria o pagamento `CREATED`.
2. Chama o PSP, sem transação aberta.
3. Transação curta: grava pagamento, ledger, outbox e resposta juntos.
O cliente **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) do PSP decide pela exceção: passou do `HttpClient.Timeout`, vem `TaskCanceledException`.
No EF Core, do `BeginTransactionAsync` ao `CommitAsync` a conexão fica presa, até com PSP lento. Rollback não desfaz cobrança.
```

```notes
2 = "O pagamento nasce antes da chamada: se o serviço cair, a recuperação acha o paymentId e sabe qual chave repetir."
```

```panel
kind = "flow"
title = "Quem segura a conexão do banco"
steps = [
  "tx curta",
  "PSP, sem tx",
  "tx curta",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Desfecho.java

```java
public class Desfecho {
    sealed interface ResultadoPsp {}
    record Aprovado() implements ResultadoPsp {}
    record Recusado() implements ResultadoPsp {}
    record NaoEnviado() implements ResultadoPsp {}
    record Desconhecido() implements ResultadoPsp {}

    // status do pagamento, HTTP, estado da chave
    static String tratar(ResultadoPsp r) {
        return switch (r) {
            case Aprovado a ->
                "CAPTURED 201 COMPLETED";
            case Recusado x ->
                "FAILED 402 COMPLETED";
            case NaoEnviado n ->
                "CANCELED erro, chave apagada";
            case Desconhecido d ->
                "PENDING 202 IN_PROGRESS";
        };
    }

    public static void main(String[] args) {
        var todos = new ResultadoPsp[] {
            new Aprovado(), new Recusado(),
            new NaoEnviado(), new Desconhecido()};
        for (var r : todos)
            System.out.printf("%-12s %s%n",
                r.getClass().getSimpleName(), tratar(r));
    }
}
```

```output
Aprovado     CAPTURED 201 COMPLETED
Recusado     FAILED 402 COMPLETED
NaoEnviado   CANCELED erro, chave apagada
Desconhecido PENDING 202 IN_PROGRESS
```

```notes
15 = "Nada saiu: liberar a chave deixa o cliente tentar de novo."
17 = "Quem decide é o PSP: retry com a mesma chave, webhook ou conciliação."
```

```python name=desfecho.py
class Aprovado: pass
class Recusado: pass
class NaoEnviado: pass
class Desconhecido: pass


ResultadoPsp = Aprovado | Recusado | NaoEnviado | Desconhecido


# status do pagamento, HTTP, estado da chave
def tratar(r: ResultadoPsp) -> str:
    match r:
        case Aprovado():
            return "CAPTURED 201 COMPLETED"
        case Recusado():
            return "FAILED 402 COMPLETED"
        case NaoEnviado():
            return "CANCELED erro, chave apagada"
        case Desconhecido():
            return "PENDING 202 IN_PROGRESS"


for r in (Aprovado(), Recusado(), NaoEnviado(),
          Desconhecido()):
    print(f"{type(r).__name__:<12} {tratar(r)}")
```

```output
Aprovado     CAPTURED 201 COMPLETED
Recusado     FAILED 402 COMPLETED
NaoEnviado   CANCELED erro, chave apagada
Desconhecido PENDING 202 IN_PROGRESS
```

```notes
17 = "Nada saiu: liberar a chave deixa o cliente tentar de novo."
19 = "Quem decide é o PSP: retry com a mesma chave, webhook ou conciliação."
```

```typescript name=desfecho.ts
type ResultadoPsp =
  | { kind: "Aprovado" }
  | { kind: "Recusado" }
  | { kind: "NaoEnviado" }
  | { kind: "Desconhecido" };

// status do pagamento, HTTP, estado da chave
function tratar(r: ResultadoPsp): string {
  switch (r.kind) {
    case "Aprovado":
      return "CAPTURED 201 COMPLETED";
    case "Recusado":
      return "FAILED 402 COMPLETED";
    case "NaoEnviado":
      return "CANCELED erro, chave apagada";
    case "Desconhecido":
      return "PENDING 202 IN_PROGRESS";
  }
}

const todos: ResultadoPsp[] = [
  { kind: "Aprovado" },
  { kind: "Recusado" },
  { kind: "NaoEnviado" },
  { kind: "Desconhecido" },
];
for (const r of todos) {
  console.log(`${r.kind.padEnd(12)} ${tratar(r)}`);
}
```

```output
Aprovado     CAPTURED 201 COMPLETED
Recusado     FAILED 402 COMPLETED
NaoEnviado   CANCELED erro, chave apagada
Desconhecido PENDING 202 IN_PROGRESS
```

```notes
15 = "Nada saiu: liberar a chave deixa o cliente tentar de novo."
17 = "Quem decide é o PSP: retry com a mesma chave, webhook ou conciliação."
```

```kotlin name=desfecho.kt
sealed interface ResultadoPsp
data object Aprovado : ResultadoPsp
data object Recusado : ResultadoPsp
data object NaoEnviado : ResultadoPsp
data object Desconhecido : ResultadoPsp

// status do pagamento, HTTP, estado da chave
fun tratar(r: ResultadoPsp): String = when (r) {
    Aprovado -> "CAPTURED 201 COMPLETED"
    Recusado -> "FAILED 402 COMPLETED"
    NaoEnviado -> "CANCELED erro, chave apagada"
    Desconhecido -> "PENDING 202 IN_PROGRESS"
}

fun main() {
    val todos = listOf(
        Aprovado, Recusado, NaoEnviado, Desconhecido)
    for (r in todos)
        println("%-12s %s".format(r, tratar(r)))
}
```

```output
Aprovado     CAPTURED 201 COMPLETED
Recusado     FAILED 402 COMPLETED
NaoEnviado   CANCELED erro, chave apagada
Desconhecido PENDING 202 IN_PROGRESS
```

```notes
11 = "Nada saiu: liberar a chave deixa o cliente tentar de novo."
12 = "Quem decide é o PSP: retry com a mesma chave, webhook ou conciliação."
```

```go name=desfecho.go
package main

import "fmt"

type resultado string

const (
	aprovado     resultado = "Aprovado"
	recusado     resultado = "Recusado"
	naoEnviado   resultado = "NaoEnviado"
	desconhecido resultado = "Desconhecido"
)

// status do pagamento, HTTP, estado da chave
func tratar(r resultado) string {
	switch r {
	case aprovado:
		return "CAPTURED 201 COMPLETED"
	case recusado:
		return "FAILED 402 COMPLETED"
	case naoEnviado:
		return "CANCELED erro, chave apagada"
	default: // desconhecido, e o que for novo
		return "PENDING 202 IN_PROGRESS"
	}
}

func main() {
	todos := []resultado{
		aprovado, recusado, naoEnviado, desconhecido}
	for _, r := range todos {
		fmt.Printf("%-12s %s\n", r, tratar(r))
	}
}
```

```output
Aprovado     CAPTURED 201 COMPLETED
Recusado     FAILED 402 COMPLETED
NaoEnviado   CANCELED erro, chave apagada
Desconhecido PENDING 202 IN_PROGRESS
```

```notes
21 = "Nada saiu: liberar a chave deixa o cliente tentar de novo."
23 = "Quem decide é o PSP: retry com a mesma chave, webhook ou conciliação."
```

```ruby name=desfecho.rb
Aprovado = Data.define
Recusado = Data.define
NaoEnviado = Data.define
Desconhecido = Data.define

# status do pagamento, HTTP, estado da chave
def tratar(resultado)
  case resultado
  in Aprovado then "CAPTURED 201 COMPLETED"
  in Recusado then "FAILED 402 COMPLETED"
  in NaoEnviado then "CANCELED erro, chave apagada"
  in Desconhecido then "PENDING 202 IN_PROGRESS"
  end
end

tipos = [Aprovado, Recusado, NaoEnviado, Desconhecido]
tipos.each do |tipo|
  puts "#{tipo.name.ljust(12)} #{tratar(tipo.new)}"
end
```

```output
Aprovado     CAPTURED 201 COMPLETED
Recusado     FAILED 402 COMPLETED
NaoEnviado   CANCELED erro, chave apagada
Desconhecido PENDING 202 IN_PROGRESS
```

```notes
11 = "Nada saiu: liberar a chave deixa o cliente tentar de novo."
12 = "Quem decide é o PSP: retry com a mesma chave, webhook ou conciliação."
```

```csharp name=desfecho.cs
// status do pagamento, HTTP, estado da chave
string Tratar(ResultadoPsp r) => r switch
{
    Aprovado => "CAPTURED 201 COMPLETED",
    Recusado => "FAILED 402 COMPLETED",
    NaoEnviado => "CANCELED erro, chave apagada",
    Desconhecido => "PENDING 202 IN_PROGRESS",
    _ => throw new InvalidOperationException(),
};

ResultadoPsp[] todos =
    [new Aprovado(), new Recusado(),
     new NaoEnviado(), new Desconhecido()];
foreach (var r in todos)
    Console.WriteLine(
        $"{r.GetType().Name,-12} {Tratar(r)}");

abstract record ResultadoPsp;
record Aprovado : ResultadoPsp;
record Recusado : ResultadoPsp;
record NaoEnviado : ResultadoPsp;
record Desconhecido : ResultadoPsp;
```

```output
Aprovado     CAPTURED 201 COMPLETED
Recusado     FAILED 402 COMPLETED
NaoEnviado   CANCELED erro, chave apagada
Desconhecido PENDING 202 IN_PROGRESS
```

```notes
6 = "Nada saiu: liberar a chave deixa o cliente tentar de novo."
7 = "Quem decide é o PSP: retry com a mesma chave, webhook ou conciliação."
```

```panel
kind = "table"
title = "A exceção diz o desfecho"
caption = "É a tabela de exceções por camada do Porto, agora com o dinheiro em jogo."
header = ["Falha no cliente HTTP", "Desfecho"]
rows = [
  ["não conectou", "não enviado: libera a chave"],
  ["timeout de leitura", "desconhecido: PENDING"],
  ["resposta 402 do PSP", "recusado: FAILED"],
]
```

## incidente-pool.log

{{quiz:c3-incident-1}}

# A verdade chega depois

- Se o serviço cai depois do PSP cobrar e antes do commit, um job retoma a chave presa repetindo a mesma chamada com a mesma chave.
- A conciliação diária é a última rede: "cobrado no PSP, ausente no ledger".
- O webhook é a verdade final: o endpoint grava na inbox e responde 2xx; toda transição é condicional.

## ideia.md

```md
# O PSP não participa da sua transação
- **2PC** (two-phase commit, confirmação em duas fases) com o PSP é sinal fraco: ele não entra na sua transação.
- Rede 1: job que retoma chaves presas e repete a **mesma** chamada com a **mesma** chave.
- Rede 2: a conciliação diária. O webhook confirma o resto pela inbox.
- Toda transição é condicional: `UPDATE ... SET status = :novo WHERE id = :id AND status = :esperado`.
```

```notes
3 = "Se o pedido não deve mais seguir, reembolsa: void só existe antes da captura."
```

```panel
kind = "flow"
title = "Como a verdade chega"
steps = [
  "PENDING / IN_PROGRESS",
  "job de recuperação",
  "webhook pela inbox",
  "conciliação no dia seguinte",
]
```

## incidente-conciliacao.log

{{quiz:c4-incident-1}}

## Recuperacao.java

```java
import java.util.*;
import java.util.concurrent.atomic.*;

public class Recuperacao {
    static final Map<String, String> psp =
        new HashMap<>();
    static int cobrancas = 3; // ch_1 a ch_3 existem
    static final AtomicReference<String> status =
        new AtomicReference<>("PENDING");

    static String cobrar(String chave) {
        return psp.computeIfAbsent(chave,
            k -> "ch_" + ++cobrancas);
    }

    // UPDATE payment SET status = :novo
    //   WHERE id = :id AND status = :esperado
    static int transicao(String esperado, String novo) {
        return status.compareAndSet(esperado, novo)
            ? 1 : 0;
    }

    public static void main(String[] a) {
        psp.put("pay_3", "ch_3"); // cobrou e caiu
        // job: mesma chamada, mesma chave
        String ch = cobrar("pay_3");
        transicao("PENDING", "CAPTURED");
        System.out.println("recuperado: pay_3 -> " + ch
            + " (sem cobranca nova)");
        // webhook atrasado: AUTHORIZED
        int linhas = transicao("PENDING", "AUTHORIZED");
        System.out.println("webhook AUTHORIZED: " + linhas
            + " linhas, status segue " + status.get());
    }
}
```

```output
recuperado: pay_3 -> ch_3 (sem cobranca nova)
webhook AUTHORIZED: 0 linhas, status segue CAPTURED
```

```notes
26 = "Devolve ch_3, não ch_4: o PSP reconhece a chave e entrega a cobrança já feita."
31 = "Zero linhas: o status já não é PENDING. O evento atrasado é ignorado e não desfaz o CAPTURED."
```

```python name=recuperacao.py
psp: dict[str, str] = {}
cobrancas = 3  # ch_1 a ch_3 existem
status = "PENDING"


def cobrar(chave: str) -> str:
    global cobrancas
    if chave not in psp:
        cobrancas += 1
        psp[chave] = f"ch_{cobrancas}"
    return psp[chave]


# UPDATE payment SET status = :novo
#   WHERE id = :id AND status = :esperado
def transicao(esperado: str, novo: str) -> int:
    global status
    if status != esperado:
        return 0
    status = novo
    return 1


psp["pay_3"] = "ch_3"  # cobrou e caiu
# job: mesma chamada, mesma chave
ch = cobrar("pay_3")
transicao("PENDING", "CAPTURED")
print(f"recuperado: pay_3 -> {ch} (sem cobrança nova)")
# webhook atrasado: AUTHORIZED
linhas = transicao("PENDING", "AUTHORIZED")
print(f"webhook AUTHORIZED: {linhas} linhas, "
      f"status segue {status}")
```

```output
recuperado: pay_3 -> ch_3 (sem cobrança nova)
webhook AUTHORIZED: 0 linhas, status segue CAPTURED
```

```notes
26 = "Devolve ch_3, não ch_4: o PSP reconhece a chave e entrega a cobrança já feita."
30 = "Zero linhas: o status já não é PENDING. O evento atrasado é ignorado e não desfaz o CAPTURED."
```

```typescript name=recuperacao.ts
const psp = new Map<string, string>();
let cobrancas = 3; // ch_1 a ch_3 existem

const cobrar = (chave: string): string =>
  psp.getOrInsertComputed(chave, () => `ch_${++cobrancas}`);

type Status = "PENDING" | "AUTHORIZED" | "CAPTURED";
const pagamento: { status: Status } = { status: "PENDING" };

// UPDATE payment SET status = :novo
//   WHERE id = :id AND status = :esperado
function transicao(esperado: Status, novo: Status): number {
  if (pagamento.status !== esperado) return 0;
  pagamento.status = novo;
  return 1;
}

psp.set("pay_3", "ch_3"); // cobrou e caiu
// job: mesma chamada, mesma chave
const ch = cobrar("pay_3");
transicao("PENDING", "CAPTURED");
console.log(`recuperado: pay_3 -> ${ch} (sem cobrança nova)`);
// webhook atrasado: AUTHORIZED
const linhas = transicao("PENDING", "AUTHORIZED");
console.log(
  `webhook AUTHORIZED: ${linhas} linhas, ` +
    `status segue ${pagamento.status}`,
);
```

```output
recuperado: pay_3 -> ch_3 (sem cobrança nova)
webhook AUTHORIZED: 0 linhas, status segue CAPTURED
```

```notes
20 = "Devolve ch_3, não ch_4: o PSP reconhece a chave e entrega a cobrança já feita."
24 = "Zero linhas: o status já não é PENDING. O evento atrasado é ignorado e não desfaz o CAPTURED."
```

```kotlin name=recuperacao.kt
import java.util.concurrent.atomic.AtomicReference

val psp = mutableMapOf<String, String>()
var cobrancas = 3 // ch_1 a ch_3 existem
val status = AtomicReference("PENDING")

fun cobrar(chave: String): String =
    psp.getOrPut(chave) { "ch_${++cobrancas}" }

// UPDATE payment SET status = :novo
//   WHERE id = :id AND status = :esperado
fun transicao(esperado: String, novo: String): Int =
    if (status.compareAndSet(esperado, novo)) 1 else 0

fun main() {
    psp["pay_3"] = "ch_3" // cobrou e caiu
    // job: mesma chamada, mesma chave
    val ch = cobrar("pay_3")
    transicao("PENDING", "CAPTURED")
    println("recuperado: pay_3 -> $ch (sem cobrança nova)")
    // webhook atrasado: AUTHORIZED
    val linhas = transicao("PENDING", "AUTHORIZED")
    println("webhook AUTHORIZED: $linhas linhas, " +
        "status segue ${status.get()}")
}
```

```output
recuperado: pay_3 -> ch_3 (sem cobrança nova)
webhook AUTHORIZED: 0 linhas, status segue CAPTURED
```

```notes
18 = "Devolve ch_3, não ch_4: o PSP reconhece a chave e entrega a cobrança já feita."
22 = "Zero linhas: o status já não é PENDING. O evento atrasado é ignorado e não desfaz o CAPTURED."
```

```go name=recuperacao.go
package main

import (
	"fmt"
	"sync/atomic"
)

var (
	psp       = map[string]string{}
	cobrancas = 3 // ch_1 a ch_3 existem
	status    atomic.Value
)

func cobrar(chave string) string {
	if _, ok := psp[chave]; !ok {
		cobrancas++
		psp[chave] = fmt.Sprintf("ch_%d", cobrancas)
	}
	return psp[chave]
}

// UPDATE payment SET status = :novo
//
//	WHERE id = :id AND status = :esperado
func transicao(esperado, novo string) int {
	if status.CompareAndSwap(esperado, novo) {
		return 1
	}
	return 0
}

func main() {
	status.Store("PENDING")
	psp["pay_3"] = "ch_3" // cobrou e caiu
	// job: mesma chamada, mesma chave
	ch := cobrar("pay_3")
	transicao("PENDING", "CAPTURED")
	fmt.Printf("recuperado: pay_3 -> %s"+
		" (sem cobranca nova)\n", ch)
	// webhook atrasado: AUTHORIZED
	linhas := transicao("PENDING", "AUTHORIZED")
	fmt.Printf("webhook AUTHORIZED: %d linhas, "+
		"status segue %v\n", linhas, status.Load())
}
```

```output
recuperado: pay_3 -> ch_3 (sem cobranca nova)
webhook AUTHORIZED: 0 linhas, status segue CAPTURED
```

```notes
36 = "Devolve ch_3, não ch_4: o PSP reconhece a chave e entrega a cobrança já feita."
41 = "Zero linhas: o status já não é PENDING. O evento atrasado é ignorado e não desfaz o CAPTURED."
```

```ruby name=recuperacao.rb
require "concurrent"

psp = Concurrent::Map.new
cobrancas = 3 # ch_1 a ch_3 existem
status = Concurrent::AtomicReference.new(:PENDING)

cobrar = lambda do |chave|
  psp.compute_if_absent(chave) { "ch_#{cobrancas += 1}" }
end

# UPDATE payments SET status = :novo
#   WHERE id = :id AND status = :esperado
transicao = lambda do |esperado, novo|
  status.compare_and_set(esperado, novo) ? 1 : 0
end

psp["pay_3"] = "ch_3" # cobrou e caiu
# job: mesma chamada, mesma chave
id = cobrar.call("pay_3")
transicao.call(:PENDING, :CAPTURED)
puts "recuperado: pay_3 -> #{id} (sem cobranca nova)"
# webhook atrasado: AUTHORIZED
linhas = transicao.call(:PENDING, :AUTHORIZED)
puts "webhook AUTHORIZED: #{linhas} linhas, " \
     "status segue #{status.get}"
```

```output
recuperado: pay_3 -> ch_3 (sem cobranca nova)
webhook AUTHORIZED: 0 linhas, status segue CAPTURED
```

```notes
19 = "Devolve ch_3, não ch_4: o PSP reconhece a chave e entrega a cobrança já feita."
23 = "Zero linhas: o status já não é PENDING. O evento atrasado é ignorado e não desfaz o CAPTURED."
```

```csharp name=recuperacao.cs
using System.Collections.Concurrent;

var psp = new Dictionary<string, string>();
var cobrancas = 3; // ch_1 a ch_3 existem
var status = new ConcurrentDictionary<string, string>();
status["pay_3"] = "PENDING";

string Cobrar(string chave)
{
    if (!psp.TryGetValue(chave, out var cobranca))
        psp[chave] = cobranca = "ch_" + ++cobrancas;
    return cobranca;
}

// UPDATE payment SET status = :novo
//   WHERE id = :id AND status = :esperado
int Transicao(string esperado, string novo) =>
    status.TryUpdate("pay_3", novo, esperado) ? 1 : 0;

psp["pay_3"] = "ch_3"; // cobrou e caiu
// job: mesma chamada, mesma chave
var ch = Cobrar("pay_3");
Transicao("PENDING", "CAPTURED");
Console.WriteLine($"recuperado: pay_3 -> {ch} "
    + "(sem cobrança nova)");
// webhook atrasado: AUTHORIZED
var linhas = Transicao("PENDING", "AUTHORIZED");
Console.WriteLine($"webhook AUTHORIZED: {linhas} linhas, "
    + $"status segue {status["pay_3"]}");
```

```output
recuperado: pay_3 -> ch_3 (sem cobrança nova)
webhook AUTHORIZED: 0 linhas, status segue CAPTURED
```

```notes
22 = "Devolve ch_3, não ch_4: o PSP reconhece a chave e entrega a cobrança já feita."
27 = "Zero linhas: o status já não é PENDING. O evento atrasado é ignorado e não desfaz o CAPTURED."
```

# O ledger não trava sozinho

- Somar os lançamentos e inserir o débito se cabe é write skew; nem REPEATABLE READ no PostgreSQL impede.
- A trava é um saldo materializado por conta, atualizado na mesma transação: UPDATE condicional, FOR UPDATE ou SERIALIZABLE com retry.
- O ledger é a verdade e a auditoria; a linha travada é o que serializa os débitos.

## ideia.md

```md
# Ledger é história, saldo materializado é trava
- O ledger guarda a história e a auditoria. Não impede débito concorrente.
- O saldo materializado, na mesma transação, serializa os débitos.
- Estorno parcial segue o molde: a soma dos refunds não passa do capturado.
```

```notes
2 = "Duas compras somam o saldo, cada uma no seu snapshot, e inserem linhas diferentes: nada conflita, nem em REPEATABLE READ. É o write skew."
4 = "Dois refunds parciais simultâneos leem a mesma soma e os dois cabem: o mesmo bug, em outra tabela."
```

```panel
kind = "table"
title = "Três travas"
header = ["Trava", "Quando"]
rows = [
  ["`UPDATE ... WHERE saldo >= :v`", "padrão: zero linhas = insuficiente"],
  ["`SELECT ... FOR UPDATE`", "a regra precisa ler antes"],
  ["`SERIALIZABLE` + retry", "o banco aborta uma; erro 40001"],
]
```

## incidente-carteira.log

{{quiz:c5-incident-1}}

# Mais fundo: o que o entrevistador cava

- Um pagamento por pedido é regra de negócio: intenção criada no servidor e índice único parcial em order_id.
- A conciliação real casa item a item numa janela de dias, em três vias: ledger, relatório do PSP e extrato do banco.
- Webhook assinado: HMAC (Hash-based Message Authentication Code, Código de Autenticação de Mensagem com Hash) sobre os bytes crus, comparação em tempo constante e timestamp com tolerância.

## incidente-dia1.log

{{quiz:c6-incident-1}}

## indice-parcial.sql

```sql
create unique index uq_payment_order_ativo
  on payment (order_id)
  where status in ('CREATED', 'REQUIRES_ACTION',
                   'PENDING', 'AUTHORIZED',
                   'CAPTURED', 'SETTLED', 'PAID');
```

```notes
3 = "FAILED, CANCELED e EXPIRED ficam de fora: dá para tentar de novo."
```

```panel
kind = "list"
title = "Idempotência não cobre isso"
items = [
  "Duas abas geram duas chaves: a chave é por requisição.",
  "A intenção de pagamento nasce no servidor, uma por pedido.",
  "Pix pago duas vezes: o segundo é estornado automaticamente.",
]
```

## particionar.md

```md
# Ledger particionado por conta
- Cada transação do lojista fica atômica num shard.
- O que cruza shards passa por uma conta de compensação (**clearing**), liquidada de forma assíncrona.
- A conciliação confere que as clearings somam zero.
```

```panel
kind = "flow"
title = "Taxa da plataforma"
steps = [
  "lançamento no shard do lojista, contra a clearing",
  "processo assíncrono",
  "shard da plataforma",
  "conciliação: clearings somam 0",
]
```

```panel
kind = "list"
title = "Assinatura do webhook"
items = [
  "O PSP manda um **HMAC** (Hash-based Message Authentication Code, Código de Autenticação de Mensagem baseado em Hash) do timestamp mais o corpo, byte a byte.",
  "Desserializar e reserializar o JSON muda espaços e ordem dos campos: o cálculo vai sobre os bytes crus recebidos, antes de qualquer parse.",
]
```
