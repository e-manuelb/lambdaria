+++
title = "Sistema de notificações"
npc = "Engenheira Odília Antena"
hello = [
  "Desta torre saem push, e-mail e SMS para a cidade inteira.",
  "Carta registrada não espera atrás do caminhão de panfletos.",
]
after = "Agora a mensagem chega uma vez, a tempo, e só para quem quer."

[techniques.topic-per-priority]
name = "Tópico por prioridade"
desc = "Em cada canal, transacional e marketing em tópicos e workers separados: a campanha não atrasa o código de verificação."

[techniques.collapse-id]
name = "Collapse-id no aparelho"
desc = "Toda tentativa da mesma notificação leva o mesmo apns-collapse-id (no Android, a mesma tag), e o aparelho mostra uma só."

[techniques.delete-dead-tokens]
name = "Só apagar token morto"
desc = "Apague o token de push só em 404 UNREGISTERED (FCM) ou 410 (APNs); 429 e 5xx se retentam com backoff."
+++

# O código não espera a campanha

- Quem gera o evento só publica e recebe 202. O serviço de notificações cuida de preferências, template, canais e retentativas.
- O pico define o desenho, não a média: a fila fica no centro.
- Cada canal tem a sua fila, com tópicos transacional e marketing separados, porque dentro de um tópico não existe prioridade.

## ideia.md

```md
# O pedido publica, a torre envia
Quem gera o evento só publica e recebe 202. Preferências, template, canais e retentativas ficam no serviço de notificações.
- Uma fila por **canal**. Dentro dele, um tópico transacional e outro de marketing, cada um com seus workers.
- Dentro de um tópico não existe prioridade: o **OTP** (One-Time Password, Senha de Uso Único) espera atrás de tudo que entrou antes.
- A cota do provedor é contratada: mais workers não a aumentam. O **SMS** (Short Message Service, Serviço de Mensagens Curtas) é o mais limitado.
- O pico define o desenho, não a média.
```

```notes
2 = "O pedido não espera o provedor: se o FCM (Firebase Cloud Messaging, Mensagens na Nuvem do Firebase) fica lento ou cai, só a notificação atrasa."
6 = "50 milhões por dia dão ~600/s. Uma campanha de 10 milhões em 10 minutos dá ~16.700/s: quase 30 vezes."
```

```panel
kind = "flow"
title = "O caminho de uma notificação"
caption = "As preferências (muita leitura, pouca escrita) vêm de um cache com TTL (Time To Live, Tempo de Vida) de minutos: o opt-out da LGPD (Lei Geral de Proteção de Dados) precisa valer rápido."
steps = [
  "Evento",
  "Notificações",
  "Tópico",
  "Workers",
  "Provedor",
]
```

## Prioridade.java

```java
import java.util.List;

public class Prioridade {
    record Lote(String tipo, long qtd) {}
    static final long ENVIOS_POR_SEG = 3_333;

    // segundos ate o worker chegar no OTP
    static long esperaDoOtp(List<Lote> fila) {
        long antes = 0;
        for (Lote l : fila) {
            if (l.tipo().equals("otp")) break;
            antes += l.qtd();
        }
        return antes / ENVIOS_POR_SEG;
    }

    public static void main(String[] args) {
        var unico = List.of(
            new Lote("campanha", 8_000_000),
            new Lote("otp", 1));
        long s = esperaDoOtp(unico);
        System.out.println("um topico so: OTP espera "
            + s + " s (" + s / 60 + " min)");

        var transac = List.of(new Lote("otp", 1));
        System.out.println("topico proprio: espera "
            + esperaDoOtp(transac) + " s");
        System.out.println("e a campanha segue no"
            + " topico dela");
    }
}
```

```output
um topico so: OTP espera 2400 s (40 min)
topico proprio: espera 0 s
e a campanha segue no topico dela
```

```notes
5 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```python name=prioridade.py
from itertools import takewhile

ENVIOS_POR_SEG = 3_333


# segundos até o worker chegar no OTP
def espera_do_otp(fila: list[tuple[str, int]]) -> int:
    antes = takewhile(lambda lote: lote[0] != "otp", fila)
    return sum(qtd for _, qtd in antes) // ENVIOS_POR_SEG


s = espera_do_otp([("campanha", 8_000_000), ("otp", 1)])
print(f"um tópico só: OTP espera {s} s ({s // 60} min)")

print(f"tópico próprio: espera {espera_do_otp([('otp', 1)])} s")
print("e a campanha segue no tópico dela")
```

```output
um tópico só: OTP espera 2400 s (40 min)
tópico próprio: espera 0 s
e a campanha segue no tópico dela
```

```notes
3 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```kotlin name=prioridade.kt
data class Lote(val tipo: String, val qtd: Long)

const val ENVIOS_POR_SEG = 3_333L

// segundos até o worker chegar no OTP
fun esperaDoOtp(fila: List<Lote>): Long {
    val antes = fila.takeWhile { it.tipo != "otp" }
        .sumOf { it.qtd }
    return antes / ENVIOS_POR_SEG
}

fun main() {
    val unico = listOf(
        Lote("campanha", 8_000_000),
        Lote("otp", 1),
    )
    val s = esperaDoOtp(unico)
    println("um tópico só: OTP espera $s s (${s / 60} min)")

    val transac = listOf(Lote("otp", 1))
    println("tópico próprio: espera ${esperaDoOtp(transac)} s")
    println("e a campanha segue no tópico dela")
}
```

```output
um tópico só: OTP espera 2400 s (40 min)
tópico próprio: espera 0 s
e a campanha segue no tópico dela
```

```notes
3 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```go name=prioridade.go
package main

import "fmt"

type lote struct {
	tipo string
	qtd  int
}

const enviosPorSeg = 3_333

// segundos até o worker chegar no OTP
func esperaDoOTP(fila []lote) int {
	antes := 0
	for _, l := range fila {
		if l.tipo == "otp" {
			break
		}
		antes += l.qtd
	}
	return antes / enviosPorSeg
}

func main() {
	unico := []lote{
		{"campanha", 8_000_000},
		{"otp", 1},
	}
	s := esperaDoOTP(unico)
	fmt.Printf("um tópico só: OTP espera %d s (%d min)\n",
		s, s/60)

	transac := []lote{{"otp", 1}}
	fmt.Printf("tópico próprio: espera %d s\n",
		esperaDoOTP(transac))
	fmt.Println("e a campanha segue no tópico dela")
}
```

```output
um tópico só: OTP espera 2400 s (40 min)
tópico próprio: espera 0 s
e a campanha segue no tópico dela
```

```notes
10 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```typescript name=prioridade.ts
type Lote = { tipo: "campanha" | "otp"; qtd: number };
const ENVIOS_POR_SEG = 3_333;

// segundos até o worker chegar no OTP
function esperaDoOtp(fila: readonly Lote[]) {
  const otp = fila.findIndex((lote) => lote.tipo === "otp");
  const antes = fila.slice(0, otp).reduce((soma, l) => soma + l.qtd, 0);
  return Math.floor(antes / ENVIOS_POR_SEG);
}

const s = esperaDoOtp([
  { tipo: "campanha", qtd: 8_000_000 },
  { tipo: "otp", qtd: 1 },
]);
console.log(`um tópico só: OTP espera ${s} s (${Math.floor(s / 60)} min)`);

console.log(`tópico próprio: espera ${esperaDoOtp([{ tipo: "otp", qtd: 1 }])} s`);
console.log("e a campanha segue no tópico dela");
```

```output
um tópico só: OTP espera 2400 s (40 min)
tópico próprio: espera 0 s
e a campanha segue no tópico dela
```

```notes
2 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```ruby name=prioridade.rb
Lote = Data.define(:tipo, :qtd)
ENVIOS_POR_SEG = 3_333

# segundos até o worker chegar no OTP
def espera_do_otp(fila)
  antes = fila.take_while { it.tipo != :otp }
  antes.sum(&:qtd) / ENVIOS_POR_SEG
end

campanha = Lote.new(tipo: :campanha, qtd: 8_000_000)
otp = Lote.new(tipo: :otp, qtd: 1)
s = espera_do_otp([campanha, otp])
puts "um tópico só: OTP espera #{s} s (#{s / 60} min)"

puts "tópico próprio: espera #{espera_do_otp([otp])} s"
puts "e a campanha segue no tópico dela"
```

```output
um tópico só: OTP espera 2400 s (40 min)
tópico próprio: espera 0 s
e a campanha segue no tópico dela
```

```notes
2 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```csharp name=prioridade.cs
const int EnviosPorSeg = 3_333;

var s = EsperaDoOtp([new("campanha", 8_000_000), new("otp", 1)]);
Console.WriteLine($"um tópico só: OTP espera {s} s ({s / 60} min)");

Console.WriteLine($"tópico próprio: espera {EsperaDoOtp([new("otp", 1)])} s");
Console.WriteLine("e a campanha segue no tópico dela");

// segundos até o worker chegar no OTP
static long EsperaDoOtp(IEnumerable<Lote> fila) =>
    fila.TakeWhile(l => l.Tipo != "otp").Sum(l => l.Qtd) / EnviosPorSeg;

record Lote(string Tipo, long Qtd);
```

```output
um tópico só: OTP espera 2400 s (40 min)
tópico próprio: espera 0 s
e a campanha segue no tópico dela
```

```notes
1 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```php name=prioridade.php
<?php

declare(strict_types=1);

const ENVIOS_POR_SEG = 3_333;

// segundos até o worker chegar no OTP
/** @param list<array{string, int}> $fila */
function esperaDoOtp(array $fila): int
{
    $antes = 0;
    foreach ($fila as [$tipo, $qtd]) {
        if ($tipo === 'otp') {
            break;
        }
        $antes += $qtd;
    }
    return intdiv($antes, ENVIOS_POR_SEG);
}

$s = esperaDoOtp([['campanha', 8_000_000], ['otp', 1]]);
echo "um tópico só: OTP espera $s s (", intdiv($s, 60), " min)\n";

echo 'tópico próprio: espera ', esperaDoOtp([['otp', 1]]), " s\n";
echo "e a campanha segue no tópico dela\n";
```

```output
um tópico só: OTP espera 2400 s (40 min)
tópico próprio: espera 0 s
e a campanha segue no tópico dela
```

```notes
5 = "3 a 4 workers. Mais workers não passam da cota do provedor."
```

```panel
kind = "bars"
title = "Espera do OTP"
unit = "s"
items = [
  { label = "um tópico só", value = 2400.0, color = "erro", text = "2400 s" },
  { label = "tópico próprio", value = 0.0, color = "ok", text = "0 s" },
]
```

## incidente-preferencias.log

{{quiz:c1-incident-1}}

# Pelo menos uma vez, mostrada uma vez

- Timeout no provedor é falha ambígua: pelo menos uma vez, com deduplicação no ponto que reconhece a repetição.
- Dois pontos: no worker, a chave única (notification_id, channel); no aparelho, o collapse-id ou a tag.
- O claim é SENDING com prazo, e SENT só depois do 200.

## ideia.md

```md
# Falha ambígua
Timeout no provedor: o push pode ter chegado ou não.
- **No máximo uma vez**: não reenvia. Pode perder.
- **Pelo menos uma vez**: reenvia. Pode duplicar.
- "Exatamente uma vez" não existe nesse trecho. Deduplica quem consegue reconhecer a repetição.
- O Kafka reentrega o que não teve o offset confirmado: deploy no meio do lote, rebalanceamento.
- No aparelho, o **collapse-id** ou a **tag** mostram uma só.
```

```notes
7 = "APNs (Apple Push Notification service, Serviço de Notificações Push da Apple): apns-collapse-id. No Android é a tag; o collapse_key só age em aparelho offline."
```

```panel
kind = "table"
title = "Onde a cópia é barrada"
header = ["Ponto", "O que causa a cópia", "O que barra"]
rows = [
  ["worker", "reentrega do Kafka", "chave única + SENDING com prazo"],
  ["aparelho", "retentativa após timeout", "collapse-id ou tag"],
]
```

## incidente-deploy.log

{{quiz:c2-incident-1}}

## Claim.java

```java
public class Claim {
    enum R { CLAIMED, IN_FLIGHT, ALREADY_SENT }
    enum S { PENDING, SENDING, SENT }

    static S status = S.PENDING;
    static long leaseAte;

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < agora)
    static R claim(long agora) {
        if (status == S.SENT) return R.ALREADY_SENT;
        if (status == S.SENDING && leaseAte >= agora)
            return R.IN_FLIGHT;
        status = S.SENDING;
        leaseAte = agora + 120; // 2 minutos
        return R.CLAIMED;
    }

    static void ver(String quem, long t) {
        System.out.println("t=" + t + " " + quem
            + ": " + claim(t));
    }

    public static void main(String[] args) {
        ver("worker A", 0); // A morre
        ver("reentrega", 30);
        ver("worker B", 121);
        status = S.SENT; // SENT só depois do 200
        ver("reentrega", 200);
    }
}
```

```output
t=0 worker A: CLAIMED
t=30 reentrega: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 reentrega: ALREADY_SENT
```

```notes
9 = "O UPDATE condicional é atômico no banco: só um worker vence."
28 = "SENT só depois do 200 do provedor."
```

```python name=claim.py
from enum import Enum

R = Enum("R", "CLAIMED IN_FLIGHT ALREADY_SENT")
S = Enum("S", "PENDING SENDING SENT")


class Entrega:
    def __init__(self) -> None:
        self.status = S.PENDING
        self.lease_ate = 0

    # UPDATE ... WHERE PENDING
    #   OR (SENDING AND lease_until < agora)
    def claim(self, agora: int) -> R:
        if self.status is S.SENT:
            return R.ALREADY_SENT
        if self.status is S.SENDING and self.lease_ate >= agora:
            return R.IN_FLIGHT
        self.status = S.SENDING
        self.lease_ate = agora + 120  # 2 minutos
        return R.CLAIMED


entrega = Entrega()


def ver(quem: str, t: int) -> None:
    print(f"t={t} {quem}: {entrega.claim(t).name}")


ver("worker A", 0)  # A morre
ver("reentrega", 30)
ver("worker B", 121)
entrega.status = S.SENT  # SENT só depois do 200
ver("reentrega", 200)
```

```output
t=0 worker A: CLAIMED
t=30 reentrega: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 reentrega: ALREADY_SENT
```

```notes
19 = "O UPDATE condicional é atômico no banco: só um worker vence."
34 = "SENT só depois do 200 do provedor."
```

```kotlin name=claim.kt
enum class R { CLAIMED, IN_FLIGHT, ALREADY_SENT }
enum class S { PENDING, SENDING, SENT }

class Entrega {
    var status = S.PENDING
    private var leaseAte = 0L

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < agora)
    fun claim(agora: Long): R = when {
        status == S.SENT -> R.ALREADY_SENT
        status == S.SENDING && leaseAte >= agora -> R.IN_FLIGHT
        else -> {
            status = S.SENDING
            leaseAte = agora + 120 // 2 minutos
            R.CLAIMED
        }
    }
}

fun main() {
    val entrega = Entrega()
    fun ver(quem: String, t: Long) =
        println("t=$t $quem: ${entrega.claim(t)}")

    ver("worker A", 0) // A morre
    ver("reentrega", 30)
    ver("worker B", 121)
    entrega.status = S.SENT // SENT só depois do 200
    ver("reentrega", 200)
}
```

```output
t=0 worker A: CLAIMED
t=30 reentrega: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 reentrega: ALREADY_SENT
```

```notes
14 = "O UPDATE condicional é atômico no banco: só um worker vence."
29 = "SENT só depois do 200 do provedor."
```

```go name=claim.go
package main

import "fmt"

type status string

const (
	pendente = status("PENDING")
	enviando = status("SENDING")
	enviado  = status("SENT")
)

var (
	atual    = pendente
	leaseAte int
)

// UPDATE ... WHERE PENDING
//
//	OR (SENDING AND lease_until < agora)
func claim(agora int) string {
	if atual == enviado {
		return "ALREADY_SENT"
	}
	if atual == enviando && leaseAte >= agora {
		return "IN_FLIGHT"
	}
	atual = enviando
	leaseAte = agora + 120 // 2 minutos
	return "CLAIMED"
}

func ver(quem string, t int) {
	fmt.Printf("t=%d %s: %s\n", t, quem, claim(t))
}

func main() {
	ver("worker A", 0) // A morre
	ver("reentrega", 30)
	ver("worker B", 121)
	atual = enviado // SENT só depois do 200
	ver("reentrega", 200)
}
```

```output
t=0 worker A: CLAIMED
t=30 reentrega: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 reentrega: ALREADY_SENT
```

```notes
20 = "O UPDATE condicional é atômico no banco: só um worker vence."
41 = "SENT só depois do 200 do provedor."
```

```typescript name=claim.ts
type Status = "PENDING" | "SENDING" | "SENT";

const entrega = { status: "PENDING" as Status, leaseAte: 0 };

// UPDATE ... WHERE PENDING
//   OR (SENDING AND lease_until < agora)
function claim(agora: number) {
  if (entrega.status === "SENT") return "ALREADY_SENT";
  if (entrega.status === "SENDING" && entrega.leaseAte >= agora) {
    return "IN_FLIGHT";
  }
  entrega.status = "SENDING";
  entrega.leaseAte = agora + 120; // 2 minutos
  return "CLAIMED";
}

const ver = (quem: string, t: number) => console.log(`t=${t} ${quem}: ${claim(t)}`);

ver("worker A", 0); // A morre
ver("reentrega", 30);
ver("worker B", 121);
entrega.status = "SENT"; // SENT só depois do 200
ver("reentrega", 200);
```

```output
t=0 worker A: CLAIMED
t=30 reentrega: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 reentrega: ALREADY_SENT
```

```notes
6 = "O UPDATE condicional é atômico no banco: só um worker vence."
22 = "SENT só depois do 200 do provedor."
```

```ruby name=claim.rb
class Entrega
  def initialize
    @status = :pendente
    @lease_ate = nil
  end

  # UPDATE ... WHERE PENDING
  #   OR (SENDING AND lease_until < agora)
  def claim(agora)
    return :ALREADY_SENT if @status == :enviada
    return :IN_FLIGHT if ocupada?(agora)

    @status = :enviando
    @lease_ate = agora + 120 # 2 minutos
    :CLAIMED
  end

  def enviada!
    @status = :enviada
  end

  private

  def ocupada?(agora)
    @status == :enviando && @lease_ate >= agora
  end
end

entrega = Entrega.new
ver = ->(quem, t) { puts "t=#{t} #{quem}: #{entrega.claim(t)}" }
ver.call("worker A", 0) # A morre
ver.call("reentrega", 30)
ver.call("worker B", 121)
entrega.enviada! # SENT só depois do 200
ver.call("reentrega", 200)
```

```output
t=0 worker A: CLAIMED
t=30 reentrega: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 reentrega: ALREADY_SENT
```

```notes
13 = "O UPDATE condicional é atômico no banco: só um worker vence."
34 = "SENT só depois do 200 do provedor."
```

```csharp name=claim.cs
var entrega = new Entrega();
Ver("worker A", 0); // A morre
Ver("reentrega", 30);
Ver("worker B", 121);
entrega.MarcarEnviada(); // SENT só depois do 200
Ver("reentrega", 200);

void Ver(string quem, long t) =>
    Console.WriteLine($"t={t} {quem}: {entrega.Reservar(t)}");

enum Resultado { Reservada, EmAndamento, JaEnviada }

enum Estado { Pendente, Enviando, Enviada }

sealed class Entrega
{
    private Estado _estado = Estado.Pendente;
    private long _leaseAte;

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < agora)
    public Resultado Reservar(long agora)
    {
        if (_estado is Estado.Enviada)
        {
            return Resultado.JaEnviada;
        }
        if (_estado is Estado.Enviando && _leaseAte >= agora)
        {
            return Resultado.EmAndamento;
        }
        (_estado, _leaseAte) = (Estado.Enviando, agora + 120); // 2 minutos
        return Resultado.Reservada;
    }

    public void MarcarEnviada() => _estado = Estado.Enviada;
}
```

```output
t=0 worker A: Reservada
t=30 reentrega: EmAndamento
t=121 worker B: Reservada
t=200 reentrega: JaEnviada
```

```notes
32 = "O UPDATE condicional é atômico no banco: só um worker vence."
5 = "SENT só depois do 200 do provedor."
```

```php name=claim.php
<?php

declare(strict_types=1);

enum Resultado
{
    case CLAIMED;
    case IN_FLIGHT;
    case ALREADY_SENT;
}

enum Status
{
    case PENDING;
    case SENDING;
    case SENT;
}

final class Entrega
{
    private Status $status = Status::PENDING;
    private int $leaseAte = 0;

    // UPDATE ... WHERE PENDING
    //   OR (SENDING AND lease_until < agora)
    public function claim(int $agora): Resultado
    {
        if ($this->status === Status::SENT) {
            return Resultado::ALREADY_SENT;
        }
        if ($this->status === Status::SENDING && $this->leaseAte >= $agora) {
            return Resultado::IN_FLIGHT;
        }
        $this->status = Status::SENDING;
        $this->leaseAte = $agora + 120; // 2 minutos
        return Resultado::CLAIMED;
    }

    public function marcarEnviada(): void
    {
        $this->status = Status::SENT;
    }
}

function ver(Entrega $entrega, string $quem, int $t): void
{
    echo "t=$t $quem: {$entrega->claim($t)->name}\n";
}

$entrega = new Entrega();
ver($entrega, 'worker A', 0); // A morre
ver($entrega, 'reentrega', 30);
ver($entrega, 'worker B', 121);
$entrega->marcarEnviada(); // SENT só depois do 200
ver($entrega, 'reentrega', 200);
```

```output
t=0 worker A: CLAIMED
t=30 reentrega: IN_FLIGHT
t=121 worker B: CLAIMED
t=200 reentrega: ALREADY_SENT
```

```notes
26 = "O UPDATE condicional é atômico no banco: só um worker vence."
54 = "SENT só depois do 200 do provedor."
```

```panel
kind = "text"
title = "O UPDATE do claim"
lines = [
  "`UPDATE delivery SET status = 'SENDING', lease_until = now() + interval '2 minutes' WHERE notification_id = ? AND channel = 'PUSH' AND (status = 'PENDING' OR (status = 'SENDING' AND lease_until < now()))`",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Falhar sem travar a fila

- Retentar na própria partição trava quem vem atrás: tópicos de retry liberam a partição.
- Esgotadas as tentativas, a mensagem vai para a DLQ, e o replay descarta o que perdeu o sentido.
- Erro permanente apaga o token (404 no FCM, 410 no APNs); 429 e 5xx retentam e nunca apagam.

## Retentativa.java

```java
import java.util.List;

public class Retentativa {
    record Msg(String id, int falhas) {}
    record Fim(boolean enviada, int t) {}

    // até 5 tentativas; espera 1, 2, 4 e 8 s
    static Fim tentar(Msg m, int t) {
        for (int i = 0; i < 5; i++) {
            if (i >= m.falhas())
                return new Fim(true, t);
            if (i < 4) t += 1 << i;
        }
        return new Fim(false, t);
    }

    public static void main(String[] args) {
        var fila = List.of(new Msg("email-A", 3),
            new Msg("otp-B", 0), new Msg("otp-C", 0));

        System.out.println("-- retenta na partição");
        int t = 0;
        for (var m : fila) {
            t = tentar(m, t).t(); // a partição espera
            System.out.println(m.id() + " sai em t=" + t);
        }
        System.out.println("-- tópicos de retry");
        for (var m : fila) {
            int s = tentar(m, 0).t(); // cada uma no seu
            System.out.println(m.id() + " sai em t=" + s);
        }
        var d = tentar(new Msg("email-D", 9), 0);
        System.out.println("email-D esgota: "
            + (d.enviada() ? "enviada" : "DLT")
            + " em t=" + d.t());
    }
}
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
12 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```python name=retentativa.py
from typing import NamedTuple


class Msg(NamedTuple):
    id: str
    falhas: int


# até 5 tentativas; espera 1, 2, 4 e 8 s
def tentar(m: Msg, t: int = 0) -> tuple[bool, int]:
    for i in range(5):
        if i >= m.falhas:
            return True, t
        if i < 4:
            t += 1 << i
    return False, t


fila = [Msg("email-A", 3), Msg("otp-B", 0), Msg("otp-C", 0)]

print("-- retenta na partição")
t = 0
for m in fila:
    _, t = tentar(m, t)  # a partição espera
    print(f"{m.id} sai em t={t}")
print("-- tópicos de retry")
for m in fila:  # cada uma no seu
    print(f"{m.id} sai em t={tentar(m)[1]}")
enviada, t = tentar(Msg("email-D", 9))
destino = "enviada" if enviada else "DLT"
print(f"email-D esgota: {destino} em t={t}")
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
15 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```kotlin name=retentativa.kt
data class Msg(val id: String, val falhas: Int)
data class Fim(val enviada: Boolean, val t: Int)

// até 5 tentativas; espera 1, 2, 4 e 8 s
fun tentar(m: Msg, inicio: Int = 0): Fim {
    var t = inicio
    for (i in 0..<5) {
        if (i >= m.falhas) return Fim(true, t)
        if (i < 4) t += 1 shl i
    }
    return Fim(false, t)
}

fun main() {
    val fila = listOf(Msg("email-A", 3), Msg("otp-B", 0), Msg("otp-C", 0))

    println("-- retenta na partição")
    var t = 0
    for (m in fila) {
        t = tentar(m, t).t // a partição espera
        println("${m.id} sai em t=$t")
    }
    println("-- tópicos de retry")
    for (m in fila) // cada uma no seu
        println("${m.id} sai em t=${tentar(m).t}")
    val d = tentar(Msg("email-D", 9))
    val destino = if (d.enviada) "enviada" else "DLT"
    println("email-D esgota: $destino em t=${d.t}")
}
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
9 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```go name=retentativa.go
package main

import "fmt"

type msg struct {
	id     string
	falhas int
}

// até 5 tentativas; espera 1, 2, 4 e 8 s
func tentar(m msg, t int) (bool, int) {
	for i := range 5 {
		if i >= m.falhas {
			return true, t
		}
		if i < 4 {
			t += 1 << i
		}
	}
	return false, t
}

func main() {
	fila := []msg{{"email-A", 3},
		{"otp-B", 0}, {"otp-C", 0}}

	fmt.Println("-- retenta na partição")
	t := 0
	for _, m := range fila {
		_, t = tentar(m, t) // a partição espera
		fmt.Printf("%s sai em t=%d\n", m.id, t)
	}
	fmt.Println("-- tópicos de retry")
	for _, m := range fila {
		_, s := tentar(m, 0) // cada uma no seu
		fmt.Printf("%s sai em t=%d\n", m.id, s)
	}
	ok, fim := tentar(msg{"email-D", 9}, 0)
	destino := "DLT"
	if ok {
		destino = "enviada"
	}
	fmt.Printf("email-D esgota: %s em t=%d\n",
		destino, fim)
}
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
17 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```typescript name=retentativa.ts
type Msg = { id: string; falhas: number };

// até 5 tentativas; espera 1, 2, 4 e 8 s
function tentar({ falhas }: Msg, t = 0) {
  for (let i = 0; i < 5; i++) {
    if (i >= falhas) return { enviada: true, t };
    if (i < 4) t += 1 << i;
  }
  return { enviada: false, t };
}

const fila: Msg[] = [
  { id: "email-A", falhas: 3 },
  { id: "otp-B", falhas: 0 },
  { id: "otp-C", falhas: 0 },
];

console.log("-- retenta na partição");
let t = 0;
for (const m of fila) {
  t = tentar(m, t).t; // a partição espera
  console.log(`${m.id} sai em t=${t}`);
}
console.log("-- tópicos de retry");
for (const m of fila) { // cada uma no seu
  console.log(`${m.id} sai em t=${tentar(m).t}`);
}
const d = tentar({ id: "email-D", falhas: 9 });
console.log(`email-D esgota: ${d.enviada ? "enviada" : "DLT"} em t=${d.t}`);
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
7 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```ruby name=retentativa.rb
Msg = Data.define(:id, :falhas)
Fim = Data.define(:enviada, :t)

# até 5 tentativas; espera 1, 2, 4 e 8 s
def tentar(msg, inicio)
  t = inicio
  5.times do |i|
    return Fim.new(enviada: true, t:) if i >= msg.falhas

    t += 2**i if i < 4
  end
  Fim.new(enviada: false, t:)
end

fila = [["email-A", 3], ["otp-B", 0], ["otp-C", 0]]
       .map { |id, falhas| Msg.new(id:, falhas:) }

puts "-- retenta na partição"
relogio = 0
fila.each do |msg|
  relogio = tentar(msg, relogio).t # a partição espera
  puts "#{msg.id} sai em t=#{relogio}"
end
puts "-- tópicos de retry"
fila.each do |msg|
  t = tentar(msg, 0).t # cada uma no seu
  puts "#{msg.id} sai em t=#{t}"
end
fim = tentar(Msg.new(id: "email-D", falhas: 9), 0)
destino = fim.enviada ? "enviada" : "DLT"
puts "email-D esgota: #{destino} em t=#{fim.t}"
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
10 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```csharp name=retentativa.cs
Msg[] fila = [new("email-A", 3), new("otp-B", 0), new("otp-C", 0)];
Console.WriteLine("-- retenta na partição");
var t = 0;
foreach (var m in fila)
{
    t = Tentar(m, t).Tempo; // a partição espera
    Console.WriteLine($"{m.Id} sai em t={t}");
}
Console.WriteLine("-- tópicos de retry");
foreach (var m in fila) // cada uma no seu
{
    Console.WriteLine($"{m.Id} sai em t={Tentar(m).Tempo}");
}
var (enviada, fim) = Tentar(new("email-D", 9));
var destino = enviada ? "enviada" : "DLT";
Console.WriteLine($"email-D esgota: {destino} em t={fim}");

// até 5 tentativas; espera 1, 2, 4 e 8 s
static (bool Enviada, int Tempo) Tentar(Msg m, int tempo = 0)
{
    for (var i = 0; i < 5; i++)
    {
        if (i >= m.Falhas)
        {
            return (true, tempo);
        }
        if (i < 4)
        {
            tempo += 1 << i;
        }
    }
    return (false, tempo);
}

record Msg(string Id, int Falhas);
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
23 = "O envio simulado dá certo quando `i` chega a `Falhas`; antes, falha como um envio real por `HttpClient`, com `StatusCode` na exceção (`NotFound` 404, `Gone` 410)."
29 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```php name=retentativa.php
<?php

declare(strict_types=1);

final readonly class Msg
{
    public function __construct(public string $id, public int $falhas) {}
}

// até 5 tentativas; espera 1, 2, 4 e 8 s
/** @return array{bool, int} */
function tentar(Msg $m, int $t = 0): array
{
    for ($i = 0; $i < 5; $i++) {
        if ($i >= $m->falhas) {
            return [true, $t];
        }
        if ($i < 4) {
            $t += 1 << $i;
        }
    }
    return [false, $t];
}

$fila = [new Msg('email-A', 3), new Msg('otp-B', 0), new Msg('otp-C', 0)];

echo "-- retenta na partição\n";
$t = 0;
foreach ($fila as $m) {
    [, $t] = tentar($m, $t); // a partição espera
    echo "{$m->id} sai em t=$t\n";
}
echo "-- tópicos de retry\n";
foreach ($fila as $m) { // cada uma no seu
    echo "{$m->id} sai em t=", tentar($m)[1], "\n";
}
[$enviada, $t] = tentar(new Msg('email-D', 9));
$destino = $enviada ? 'enviada' : 'DLT';
echo "email-D esgota: $destino em t=$t\n";
```

```output
-- retenta na partição
email-A sai em t=7
otp-B sai em t=7
otp-C sai em t=7
-- tópicos de retry
email-A sai em t=7
otp-B sai em t=0
otp-C sai em t=0
email-D esgota: DLT em t=15
```

```notes
19 = "Em produção soma jitter, como na Cidadela, para os workers não voltarem juntos."
```

```panel
kind = "text"
track = "java"
title = "No Spring Kafka"
lines = [
  "`@RetryableTopic(attempts = \"5\", backoff = @Backoff(delay = 1000, multiplier = 2, maxDelay = 60000, random = true))`",
  "Esgotou: o tópico com sufixo `-dlt`.",
]
```

## incidente-particao.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# DLQ, token morto, provedor fora
- Esgotadas as tentativas, a mensagem vai para a **DLQ** (Dead Letter Queue, Fila de Mensagens Mortas): sai do caminho sem se perder.
- Reprocessar a DLQ não é às cegas: descarte o que perdeu o sentido, como um OTP de uma hora atrás.
- Erro permanente apaga o token. Erro transitório retenta e nunca apaga.
- Provedor fora: o circuit breaker para de insistir e o OTP desvia para um segundo provedor.
```

```panel
kind = "table"
title = "O que o provedor responde"
caption = "No logout, apague a linha do aparelho."
header = ["Resposta", "Significa", "Ação"]
rows = [
  ["FCM 404 UNREGISTERED", "registro não existe mais", "apagar o token"],
  ["FCM 400 INVALID_ARGUMENT", "token ou payload inválido", "apagar só se o payload estiver certo"],
  ["APNs 410", "token deixou de valer", "apagar o token"],
  ["429 ou 5xx", "cota ou instabilidade", "retentar com backoff"],
]
```

# Mais fundo: a campanha de 10 milhões

- A campanha é um registro e um job paginado, com checkpoint por página e chave única que transforma o replay em no-op.
- Cota escassa se divide por prioridade, não por ordem de chegada. Regra de produto também cria pico.
- Alerto no lag do transacional em segundos, e toda campanha tem kill switch.

## Campanha.java

```java
import java.util.*;

public class Campanha {
    static final int TOTAL = 100, PAGINA = 10;
    static Set<String> unicas = new HashSet<>();
    static int repetidas;

    // chave única: campanha + usuário + canal
    static void publicar(int usuario) {
        if (!unicas.add("c7:" + usuario + ":push"))
            repetidas++; // vira no-op
    }

    // roda páginas de ini; cai no usuário "cai"
    static int rodar(int ini, int cai) {
        int checkpoint = ini;
        for (int p = ini; p < TOTAL; p += PAGINA) {
            for (int u = p; u < p + PAGINA; u++) {
                if (u == cai) return checkpoint;
                publicar(u);
            }
            checkpoint = p + PAGINA; // a cada página
        }
        return checkpoint;
    }

    static void caso(String nome, boolean doZero) {
        unicas.clear();
        repetidas = 0;
        int cp = rodar(0, 65);
        rodar(doZero ? 0 : cp, -1);
        int n = unicas.size();
        System.out.println(nome + ": repetidas="
            + repetidas + " recebidas=" + n
            + " puladas=" + (TOTAL - n));
    }

    public static void main(String[] args) {
        caso("do checkpoint", false);
        caso("do zero", true);
    }
}
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
10 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
22 = "Na mesma transação das entregas, ou logo depois de publicar."
```

```python name=campanha.py
TOTAL = 100
PAGINA = 10


class Disparo:
    def __init__(self) -> None:
        self.unicas: set[str] = set()
        self.repetidas = 0

    # chave única: campanha + usuário + canal
    def publicar(self, usuario: int) -> None:
        chave = f"c7:{usuario}:push"
        if chave in self.unicas:
            self.repetidas += 1  # vira no-op
        self.unicas.add(chave)

    # roda páginas de ini; cai no usuário "cai"
    def rodar(self, ini: int, cai: int = -1) -> int:
        checkpoint = ini
        for p in range(ini, TOTAL, PAGINA):
            for u in range(p, p + PAGINA):
                if u == cai:
                    return checkpoint
                self.publicar(u)
            checkpoint = p + PAGINA  # a cada página
        return checkpoint


def caso(nome: str, do_zero: bool) -> None:
    disparo = Disparo()
    cp = disparo.rodar(0, cai=65)
    disparo.rodar(0 if do_zero else cp)
    n = len(disparo.unicas)
    print(f"{nome}: repetidas={disparo.repetidas} "
          f"recebidas={n} puladas={TOTAL - n}")


caso("do checkpoint", do_zero=False)
caso("do zero", do_zero=True)
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
13 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
25 = "Na mesma transação das entregas, ou logo depois de publicar."
```

```kotlin name=campanha.kt
const val TOTAL = 100
const val PAGINA = 10

class Disparo {
    val unicas = mutableSetOf<String>()
    var repetidas = 0

    // chave única: campanha + usuário + canal
    fun publicar(usuario: Int) {
        if (!unicas.add("c7:$usuario:push"))
            repetidas++ // vira no-op
    }

    // roda páginas de ini; cai no usuário "cai"
    fun rodar(ini: Int, cai: Int = -1): Int {
        var checkpoint = ini
        for (p in ini until TOTAL step PAGINA) {
            for (u in p until p + PAGINA) {
                if (u == cai) return checkpoint
                publicar(u)
            }
            checkpoint = p + PAGINA // a cada página
        }
        return checkpoint
    }
}

fun caso(nome: String, doZero: Boolean) {
    val d = Disparo()
    val cp = d.rodar(0, cai = 65)
    d.rodar(if (doZero) 0 else cp)
    val n = d.unicas.size
    println("$nome: repetidas=${d.repetidas} " +
        "recebidas=$n puladas=${TOTAL - n}")
}

fun main() {
    caso("do checkpoint", doZero = false)
    caso("do zero", doZero = true)
}
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
10 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
22 = "Na mesma transação das entregas, ou logo depois de publicar."
```

```go name=campanha.go
package main

import "fmt"

const (
	total  = 100
	pagina = 10
)

var (
	unicas    = map[string]bool{}
	repetidas int
)

// chave única: campanha + usuário + canal
func publicar(usuario int) {
	chave := fmt.Sprintf("c7:%d:push", usuario)
	if unicas[chave] {
		repetidas++ // vira no-op
	}
	unicas[chave] = true
}

// roda páginas de ini; cai no usuário "cai"
func rodar(ini, cai int) int {
	checkpoint := ini
	for p := ini; p < total; p += pagina {
		for u := p; u < p+pagina; u++ {
			if u == cai {
				return checkpoint
			}
			publicar(u)
		}
		checkpoint = p + pagina // a cada página
	}
	return checkpoint
}

func caso(nome string, doZero bool) {
	clear(unicas)
	repetidas = 0
	cp := rodar(0, 65)
	if doZero {
		cp = 0
	}
	rodar(cp, -1)
	n := len(unicas)
	fmt.Printf("%s: repetidas=%d recebidas=%d puladas=%d\n",
		nome, repetidas, n, total-n)
}

func main() {
	caso("do checkpoint", false)
	caso("do zero", true)
}
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
18 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
34 = "Na mesma transação das entregas, ou logo depois de publicar."
```

```typescript name=campanha.ts
const TOTAL = 100;
const PAGINA = 10;

function disparo() {
  const unicas = new Set<string>();
  let repetidas = 0;

  // chave única: campanha + usuário + canal
  function publicar(usuario: number) {
    const chave = `c7:${usuario}:push`;
    if (unicas.has(chave)) repetidas++; // vira no-op
    unicas.add(chave);
  }

  // roda páginas de inicio; cai no usuário "cai"
  function rodar(inicio: number, cai = -1) {
    let checkpoint = inicio;
    for (let p = inicio; p < TOTAL; p += PAGINA) {
      for (let u = p; u < p + PAGINA; u++) {
        if (u === cai) return checkpoint;
        publicar(u);
      }
      checkpoint = p + PAGINA; // a cada página
    }
    return checkpoint;
  }

  return { rodar, saldo: () => ({ repetidas, recebidas: unicas.size }) };
}

function caso(nome: string, doZero: boolean) {
  const { rodar, saldo } = disparo();
  const checkpoint = rodar(0, 65);
  rodar(doZero ? 0 : checkpoint);
  const { repetidas, recebidas } = saldo();
  console.log(`${nome}: repetidas=${repetidas} recebidas=${recebidas} ` +
    `puladas=${TOTAL - recebidas}`);
}

caso("do checkpoint", false);
caso("do zero", true);
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
11 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
23 = "Na mesma transação das entregas, ou logo depois de publicar."
```

```ruby name=campanha.rb
TOTAL = 100
PAGINA = 10

class Campanha
  attr_reader :repetidas, :unicas

  def initialize
    @unicas = Set.new
    @repetidas = 0
  end

  # chave única: campanha + usuário + canal
  def publicar(usuario)
    return if unicas.add?("c7:#{usuario}:push")

    @repetidas += 1 # vira no-op
  end

  # roda páginas de inicio; cai no usuário "cai"
  def rodar(inicio, cai: nil)
    checkpoint = inicio
    inicio.step(TOTAL - 1, PAGINA) do |pagina|
      (pagina...(pagina + PAGINA)).each do |usuario|
        return checkpoint if usuario == cai

        publicar(usuario)
      end
      checkpoint = pagina + PAGINA # a cada página
    end
    checkpoint
  end
end

def caso(nome, do_zero:)
  campanha = Campanha.new
  checkpoint = campanha.rodar(0, cai: 65)
  campanha.rodar(do_zero ? 0 : checkpoint)
  n = campanha.unicas.size
  puts "#{nome}: repetidas=#{campanha.repetidas} " \
       "recebidas=#{n} puladas=#{TOTAL - n}"
end

caso("do checkpoint", do_zero: false)
caso("do zero", do_zero: true)
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
14 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
28 = "Na mesma transação das entregas, ou logo depois de publicar."
```

```csharp name=campanha.cs
Caso("do checkpoint", doZero: false);
Caso("do zero", doZero: true);

static void Caso(string nome, bool doZero)
{
    var campanha = new Campanha();
    var checkpoint = campanha.Rodar(0, cai: 65);
    campanha.Rodar(doZero ? 0 : checkpoint);
    var n = campanha.Recebidas;
    Console.WriteLine($"{nome}: repetidas={campanha.Repetidas} "
        + $"recebidas={n} puladas={Campanha.Total - n}");
}

sealed class Campanha
{
    public const int Total = 100;
    private const int Pagina = 10;

    private readonly HashSet<string> _unicas = [];

    public int Repetidas { get; private set; }
    public int Recebidas => _unicas.Count;

    // chave única: campanha + usuário + canal
    private void Publicar(int usuario)
    {
        if (!_unicas.Add($"c7:{usuario}:push"))
        {
            Repetidas++; // vira no-op
        }
    }

    // roda páginas de inicio; cai no usuário "cai"
    public int Rodar(int inicio, int cai = -1)
    {
        var checkpoint = inicio;
        for (var p = inicio; p < Total; p += Pagina)
        {
            for (var u = p; u < p + Pagina; u++)
            {
                if (u == cai)
                {
                    return checkpoint;
                }
                Publicar(u);
            }
            checkpoint = p + Pagina; // a cada página
        }
        return checkpoint;
    }
}
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
27 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
47 = "Na mesma transação das entregas, ou logo depois de publicar."
```

```php name=campanha.php
<?php

declare(strict_types=1);

const TOTAL = 100;
const PAGINA = 10;

final class Campanha
{
    /** @var array<string, true> */
    private array $unicas = [];
    private int $repetidas = 0;

    // chave única: campanha + usuário + canal
    private function publicar(int $usuario): void
    {
        $chave = "c7:$usuario:push";
        if (isset($this->unicas[$chave])) {
            $this->repetidas++; // vira no-op
        }
        $this->unicas[$chave] = true;
    }

    // roda páginas do início; cai no usuário "caiEm"
    public function rodar(int $inicio, int $caiEm = -1): int
    {
        $checkpoint = $inicio;
        for ($p = $inicio; $p < TOTAL; $p += PAGINA) {
            for ($u = $p; $u < $p + PAGINA; $u++) {
                if ($u === $caiEm) {
                    return $checkpoint;
                }
                $this->publicar($u);
            }
            $checkpoint = $p + PAGINA; // a cada página
        }
        return $checkpoint;
    }

    public function repetidas(): int
    {
        return $this->repetidas;
    }

    public function recebidas(): int
    {
        return count($this->unicas);
    }
}

function caso(string $nome, bool $doZero): void
{
    $campanha = new Campanha();
    $checkpoint = $campanha->rodar(0, caiEm: 65);
    $campanha->rodar($doZero ? 0 : $checkpoint);
    $n = $campanha->recebidas();
    echo "$nome: repetidas=", $campanha->repetidas(),
        " recebidas=$n puladas=", TOTAL - $n, "\n";
}

caso('do checkpoint', doZero: false);
caso('do zero', doZero: true);
```

```output
do checkpoint: repetidas=5 recebidas=100 puladas=0
do zero: repetidas=65 recebidas=100 puladas=0
```

```notes
18 = "Na vida real é uma restrição de unicidade no banco. Sem ela, cada repetida seria um push duplicado."
35 = "Na mesma transação das entregas, ou logo depois de publicar."
```

## incidente-8h.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Cota, kill switch, alerta
- Cota de 200/s contra demanda de 500: balde reservado para o OTP. O marketing consome o que sobra. Push antes, SMS de reserva.
- **Kill switch**: uma flag de pausa entre páginas, e os workers descartam a campanha pausada.
- Tempo para drenar = lag ÷ taxa de consumo.
- Alerto no lag do transacional em segundos, não em número de mensagens.
- Tópico do **FCM** (Firebase Cloud Messaging, Mensagens na Nuvem do Firebase): os aparelhos se inscrevem e uma chamada faz o próprio FCM entregar a todos, sem passar pelo meu serviço. Serve para broadcast de verdade.
```

```notes
2 = "É o baldeDeFichas do rate limiter, sem reexplicar o algoritmo."
5 = "SLI (Service Level Indicator, Indicador de Nível de Serviço): evento até o aceite do provedor. SLO (Service Level Objective, Objetivo de Nível de Serviço): p99 abaixo de 5 s."
```

```panel
kind = "table"
title = "O que vigiar"
header = ["Sinal", "Por quê"]
rows = [
  ["lag do transacional, em segundos", "o código chega a tempo?"],
  ["erros por código", "é o provedor ou somos nós?"],
  ["crescimento da DLQ", "falha que não se resolve sozinha"],
  ["opt-out depois da campanha", "o público gostou?"],
]
```
