+++
title = "Transporte e desempenho"
npc = "Mestra Dora Maré"
hello = [
  "A maré não quer saber da largura do canal, novato. Barco que sai devagar chega devagar.",
  "Antes de comprar um cais maior, conte quantas vezes o barco precisa atravessar e quanto ele leva a cada travessia.",
]
after = "Canal largo, barco lento, viagem longa: diga qual dos três está te custando antes de pagar por qualquer um."

[techniques.fit-first-flight]
name = "Caber na primeira rajada"
desc = "Uma conexão nova começa com uma janela pequena, de uns 14 KB. Mantenha a primeira resposta e o handshake dentro dela, comprima e reaproveite conexões quentes."

[techniques.h3-with-tcp-fallback]
name = "HTTP/3 ao lado do HTTP/2"
desc = "Ofereça HTTP/3 onde o UDP passa e mantenha o HTTP/2 sobre TCP no ar para os clientes que não o alcançam."

[techniques.resume-tls-sessions]
name = "Retomar sessões TLS"
desc = "Tickets de sessão deixam quem volta pular o certificado e a matemática pesada. Todas as instâncias dividem a chave dos tickets, trocada em intervalos fixos, e a cadeia enviada é curta."

[techniques.window-fits-the-pipe]
name = "A janela cabe no cano"
desc = "A vazão é no máximo janela / RTT. Num caminho longo e rápido, deixe a janela chegar ao produto banda-atraso, ou divida a transferência em conexões paralelas."

[[further_reading]]
title = "High Performance Browser Networking"
author = "Ilya Grigorik"
+++

# A primeira rajada

- O TCP começa pequeno e dobra a janela a cada ida e volta: slow start.
- A primeira rajada tem uns 10 segmentos, perto de 14 KB. Uma resposta que cabe nela leva uma ida e volta.
- Menos bytes e uma conexão quente ajudam uma transferência curta. Um link mais rápido não.

## ideia.md

```md
# A primeira rajada
O **TCP** não sabe quanto o caminho aguenta, então uma conexão nova começa pequena.
A **janela de congestionamento** é quanto dado pode estar em trânsito, ainda sem confirmação.
**Slow start**: a janela começa com uns 10 segmentos e dobra a cada ida e volta, enquanto nada se perde.
Um **segmento** carrega uns 1.460 bytes, então a **primeira rajada** tem uns 14 KB.
Uma resposta que cabe na primeira rajada chega em uma ida e volta. Cada dobra depois disso custa mais uma.
Por isso **comprima** a resposta e tire o que não precisa: menos bytes podem valer uma ida e volta a menos.
Uma **conexão quente** guarda a janela que cresceu, então o pool também poupa o slow start.
Um pacote perdido faz o TCP encolher a janela: ele lê perda como congestionamento.
```

```notes
4 = "Dez segmentos é o padrão comum dos sistemas atuais. O valor pode ser configurado."
8 = "Uma conexão que ficou parada um tempo pode voltar a uma janela pequena."
```

## InicioLento.java

```java
public class InicioLento {
    static final int MSS = 1460;
    static final int JANELA_INICIAL = 10;
    static final int JANELA_QUENTE = 64;
    static final int RTT_MS = 50;
    static final int RTTS_DE_ABERTURA = 2;

    static int rodadas(int bytes, int janela) {
        int rodadas = 0;
        long enviado = 0;
        while (enviado < bytes) {
            enviado += (long) janela * MSS;
            janela *= 2;
            rodadas++;
        }
        return rodadas;
    }

    public static void main(String[] args) {
        int[] tamanhos = {8_000, 14_000, 15_000, 60_000, 200_000};
        System.out.println("bytes   conexao nova      conexao quente");
        for (int bytes : tamanhos) {
            int fria = rodadas(bytes, JANELA_INICIAL);
            int quente = rodadas(bytes, JANELA_QUENTE);
            System.out.printf("%-7d %d RTT, %3d ms      %d RTT, %3d ms%n",
                bytes, fria, (RTTS_DE_ABERTURA + fria) * RTT_MS,
                quente, quente * RTT_MS);
        }
    }
}
```

```output
bytes   conexao nova      conexao quente
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
3 = "A primeira rajada: 10 segmentos de 1.460 bytes, uns 14.600 bytes."
6 = "Handshake do TCP mais o do TLS 1.3: duas idas e voltas antes do pedido."
13 = "Slow start: a janela dobra a cada ida e volta. O modelo não tem perda nem limite do receptor."
```

```python name=inicio_lento.py
MSS = 1460
JANELA_INICIAL = 10
JANELA_QUENTE = 64
RTT_MS = 50
RTTS_DE_ABERTURA = 2


def rodadas(tamanho: int, janela: int) -> int:
    total = 0
    enviado = 0
    while enviado < tamanho:
        enviado += janela * MSS
        janela *= 2
        total += 1
    return total


print("bytes   conexao nova      conexao quente")
for tamanho in (8_000, 14_000, 15_000, 60_000, 200_000):
    fria = rodadas(tamanho, JANELA_INICIAL)
    quente = rodadas(tamanho, JANELA_QUENTE)
    print(f"{tamanho:<7} {fria} RTT, {(RTTS_DE_ABERTURA + fria) * RTT_MS:3} ms"
          f"      {quente} RTT, {quente * RTT_MS:3} ms")
```

```output
bytes   conexao nova      conexao quente
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
2 = "A primeira rajada: 10 segmentos de 1.460 bytes, uns 14.600 bytes."
5 = "Handshake do TCP mais o do TLS 1.3: duas idas e voltas antes do pedido."
13 = "Slow start: a janela dobra a cada ida e volta. O modelo não tem perda nem limite do receptor."
```

```go name=inicio_lento.go
package main

import "fmt"

const (
	mss           = 1460
	janelaInicial = 10
	janelaQuente  = 64
	rttMs         = 50
	rttsAbertura  = 2
)

func rodadas(tamanho, janela int) int {
	n := 0
	for enviado := 0; enviado < tamanho; janela *= 2 {
		enviado += janela * mss
		n++
	}
	return n
}

func main() {
	fmt.Println("bytes   conexão nova      conexão quente")
	for _, tamanho := range []int{8_000, 14_000, 15_000, 60_000, 200_000} {
		fria := rodadas(tamanho, janelaInicial)
		quente := rodadas(tamanho, janelaQuente)
		fmt.Printf("%-7d %d RTT, %3d ms      %d RTT, %3d ms\n",
			tamanho, fria, (rttsAbertura+fria)*rttMs,
			quente, quente*rttMs)
	}
}
```

```output
bytes   conexão nova      conexão quente
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
7 = "A primeira rajada: 10 segmentos de 1.460 bytes, uns 14.600 bytes."
10 = "Handshake do TCP mais o do TLS 1.3: duas idas e voltas antes do pedido."
15 = "Slow start: a janela dobra a cada ida e volta. O modelo não tem perda nem limite do receptor."
```

```typescript name=inicio_lento.ts
const MSS = 1460;
const JANELA_INICIAL = 10;
const JANELA_QUENTE = 64;
const RTT_MS = 50;
const RTTS_DE_ABERTURA = 2;

function rodadas(tamanho: number, janela: number): number {
  let total = 0;
  for (let enviado = 0; enviado < tamanho; janela *= 2) {
    enviado += janela * MSS;
    total++;
  }
  return total;
}

console.log("bytes   conexão nova      conexão quente");
for (const tamanho of [8_000, 14_000, 15_000, 60_000, 200_000]) {
  const fria = rodadas(tamanho, JANELA_INICIAL);
  const quente = rodadas(tamanho, JANELA_QUENTE);
  const abertura = String((RTTS_DE_ABERTURA + fria) * RTT_MS).padStart(3);
  const reuso = String(quente * RTT_MS).padStart(3);
  console.log(`${String(tamanho).padEnd(7)} ${fria} RTT, ${abertura} ms` +
    `      ${quente} RTT, ${reuso} ms`);
}
```

```output
bytes   conexão nova      conexão quente
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
2 = "A primeira rajada: 10 segmentos de 1.460 bytes, uns 14.600 bytes."
5 = "Handshake do TCP mais o do TLS 1.3: duas idas e voltas antes do pedido."
9 = "Slow start: a janela dobra a cada ida e volta. O modelo não tem perda nem limite do receptor."
```

```kotlin name=inicio_lento.kt
import java.util.Locale

const val MSS = 1460
const val JANELA_INICIAL = 10
const val JANELA_QUENTE = 64
const val RTT_MS = 50
const val RTTS_DE_ABERTURA = 2

fun rodadas(tamanho: Int, janela: Int): Int =
    generateSequence(janela.toLong()) { it * 2 }
        .runningFold(0L) { enviado, segmentos -> enviado + segmentos * MSS }
        .indexOfFirst { it >= tamanho }

fun main() {
    println("bytes   conexão nova      conexão quente")
    for (tamanho in listOf(8_000, 14_000, 15_000, 60_000, 200_000)) {
        val fria = rodadas(tamanho, JANELA_INICIAL)
        val quente = rodadas(tamanho, JANELA_QUENTE)
        println(
            "%-7d %d RTT, %3d ms      %d RTT, %3d ms".format(
                Locale.ROOT, tamanho, fria, (RTTS_DE_ABERTURA + fria) * RTT_MS,
                quente, quente * RTT_MS,
            )
        )
    }
}
```

```output
bytes   conexão nova      conexão quente
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
4 = "A primeira rajada: 10 segmentos de 1.460 bytes, uns 14.600 bytes."
7 = "Handshake do TCP mais o do TLS 1.3: duas idas e voltas antes do pedido."
10 = "Slow start: a janela dobra a cada ida e volta. O modelo não tem perda nem limite do receptor."
```

```php name=inicio_lento.php
<?php

declare(strict_types=1);

const MSS = 1460;
const JANELA_INICIAL = 10;
const JANELA_QUENTE = 64;
const RTT_MS = 50;
const RTTS_DE_ABERTURA = 2;

function rodadas(int $bytes, int $janela): int
{
    $rodadas = 0;
    $enviado = 0;
    while ($enviado < $bytes) {
        $enviado += $janela * MSS;
        $janela *= 2;
        $rodadas++;
    }
    return $rodadas;
}

echo "bytes   conexão nova      conexão quente\n";
foreach ([8_000, 14_000, 15_000, 60_000, 200_000] as $bytes) {
    $fria = rodadas($bytes, JANELA_INICIAL);
    $quente = rodadas($bytes, JANELA_QUENTE);
    printf("%-7d %d RTT, %3d ms      %d RTT, %3d ms\n",
        $bytes, $fria, (RTTS_DE_ABERTURA + $fria) * RTT_MS,
        $quente, $quente * RTT_MS);
}
```

```output
bytes   conexão nova      conexão quente
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
6 = "A primeira rajada: 10 segmentos de 1.460 bytes, uns 14.600 bytes."
9 = "Handshake do TCP mais o do TLS 1.3: duas idas e voltas antes do pedido."
17 = "Slow start: a janela dobra a cada ida e volta. O modelo não tem perda nem limite do receptor."
```

```ruby name=inicio_lento.rb
MSS = 1460
JANELA_INICIAL = 10
JANELA_QUENTE = 64
RTT_MS = 50
RTTS_DE_ABERTURA = 2

def rodadas(bytes, janela)
  enviado = 0
  (1..).find do
    enviado += janela * MSS
    janela *= 2
    enviado >= bytes
  end
end

puts "bytes   conexao nova      conexao quente"
[8_000, 14_000, 15_000, 60_000, 200_000].each do |bytes|
  fria = rodadas(bytes, JANELA_INICIAL)
  quente = rodadas(bytes, JANELA_QUENTE)
  puts format("%<bytes>-7d %<fria>d RTT, %<fria_ms>3d ms      " \
              "%<quente>d RTT, %<quente_ms>3d ms",
              bytes:, fria:, fria_ms: (RTTS_DE_ABERTURA + fria) * RTT_MS,
              quente:, quente_ms: quente * RTT_MS)
end
```

```output
bytes   conexao nova      conexao quente
8000    1 RTT, 150 ms      1 RTT,  50 ms
14000   1 RTT, 150 ms      1 RTT,  50 ms
15000   2 RTT, 200 ms      1 RTT,  50 ms
60000   3 RTT, 250 ms      1 RTT,  50 ms
200000  4 RTT, 300 ms      2 RTT, 100 ms
```

```notes
2 = "A primeira rajada: 10 segmentos de 1.460 bytes, uns 14.600 bytes."
5 = "Handshake do TCP mais o do TLS 1.3: duas idas e voltas antes do pedido."
11 = "Slow start: a janela dobra a cada ida e volta. O modelo não tem perda nem limite do receptor."
```

## incidente-relatorio.log

{{quiz:c1-incident-1}}

# Uma fila, uma parada

- Head-of-line blocking: um item atrasado segura tudo o que vem atrás.
- O HTTP/2 põe muitos streams numa conexão TCP, e o TCP entrega em ordem: um pacote perdido para todos os streams.
- O QUIC ordena cada stream por conta própria: uma perda para só aquele stream.

## ideia.md

```md
# Uma fila, uma parada
**Head-of-line blocking**: um item que chega atrasado segura tudo o que está na fila atrás dele.
**HTTP/1.1**: uma resposta de cada vez numa conexão. Uma lenta bloqueia as outras, por isso os navegadores abrem várias conexões.
**HTTP/2**: muitos **streams** dividem uma conexão, e as respostas se intercalam.
Mas o **TCP** entrega os bytes à aplicação **em ordem**. Depois de um pacote perdido, tudo o que vem atrás espera o reenvio, em todos os streams.
O **QUIC**, o transporte sob o HTTP/3, ordena cada stream por conta própria: uma perda para só aquele stream.
Uma parada custa pelo menos **um RTT**: o tempo de notar a perda e receber o reenvio.
Num caminho limpo a diferença é invisível. Com perdas, ela aparece nas requisições mais lentas.
```

```notes
5 = "O TCP enxerga um fluxo de bytes só, sem saber onde termina um stream do HTTP/2."
```

## CabecaDeFila.java

```java
import java.util.*;

public class CabecaDeFila {
    static final int IDA_MS = 25;
    static final int RTT_MS = 50;

    record Pacote(char fluxo, int enviadoEm, boolean perdido) {
        int chegada() {
            return enviadoEm + IDA_MS + (perdido ? RTT_MS : 0);
        }
    }

    public static void main(String[] args) {
        List<Pacote> fio = new ArrayList<>();
        int enviadoEm = 0;
        for (int seq = 1; seq <= 4; seq++) {
            for (char fluxo : new char[]{'A', 'B', 'C'}) {
                boolean perdido = fluxo == 'B' && seq == 2;
                fio.add(new Pacote(fluxo, enviadoEm++, perdido));
            }
        }
        Map<Character, Integer> umaFila = new TreeMap<>();
        Map<Character, Integer> porFluxo = new TreeMap<>();
        Map<Character, Integer> ultimoDoFluxo = new HashMap<>();
        int corrente = 0;
        for (Pacote p : fio) {
            corrente = Math.max(corrente, p.chegada());
            umaFila.put(p.fluxo(), corrente);
            int antes = ultimoDoFluxo.getOrDefault(p.fluxo(), 0);
            int pronto = Math.max(antes, p.chegada());
            ultimoDoFluxo.put(p.fluxo(), pronto);
            porFluxo.put(p.fluxo(), pronto);
        }
        System.out.println("fluxo   uma fila  fila por fluxo");
        for (char f : umaFila.keySet())
            System.out.printf("%c       %4d ms    %4d ms%n",
                f, umaFila.get(f), porFluxo.get(f));
    }
}
```

```output
fluxo   uma fila  fila por fluxo
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
18 = "Só o segundo pacote do stream B se perde. Ele chega um RTT atrasado."
27 = "Uma fila: nada é entregue antes de tudo o que foi enviado antes ter chegado."
30 = "Uma fila por stream: espera só os pacotes anteriores deste stream."
```

```python name=cabeca_de_fila.py
from dataclasses import dataclass

IDA_MS = 25
RTT_MS = 50


@dataclass(frozen=True)
class Pacote:
    fluxo: str
    enviado_em: int
    perdido: bool

    @property
    def chegada(self) -> int:
        reenvio = RTT_MS if self.perdido else 0
        return self.enviado_em + IDA_MS + reenvio


fio: list[Pacote] = []
for seq in range(1, 5):
    for fluxo in "ABC":
        perdido = fluxo == "B" and seq == 2
        fio.append(Pacote(fluxo, len(fio), perdido))

uma_fila: dict[str, int] = {}
por_fluxo: dict[str, int] = {}
corrente = 0
for p in fio:
    corrente = max(corrente, p.chegada)
    uma_fila[p.fluxo] = corrente
    por_fluxo[p.fluxo] = max(por_fluxo.get(p.fluxo, 0), p.chegada)

print("fluxo   uma fila  fila por fluxo")
for f in sorted(uma_fila):
    print(f"{f}       {uma_fila[f]:4} ms    {por_fluxo[f]:4} ms")
```

```output
fluxo   uma fila  fila por fluxo
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
22 = "Só o segundo pacote do stream B se perde. Ele chega um RTT atrasado."
29 = "Uma fila: nada é entregue antes de tudo o que foi enviado antes ter chegado."
31 = "Uma fila por stream: espera só os pacotes anteriores deste stream."
```

```go name=cabeca_de_fila.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

const (
	idaMs = 25
	rttMs = 50
)

type pacote struct {
	fluxo     rune
	enviadoEm int
	perdido   bool
}

func (p pacote) chegada() int {
	if p.perdido {
		return p.enviadoEm + idaMs + rttMs
	}
	return p.enviadoEm + idaMs
}

func main() {
	var fio []pacote
	for seq := 1; seq <= 4; seq++ {
		for _, fluxo := range "ABC" {
			perdido := fluxo == 'B' && seq == 2
			fio = append(fio, pacote{fluxo, len(fio), perdido})
		}
	}
	umaFila := map[rune]int{}
	porFluxo := map[rune]int{}
	corrente := 0
	for _, p := range fio {
		corrente = max(corrente, p.chegada())
		umaFila[p.fluxo] = corrente
		porFluxo[p.fluxo] = max(porFluxo[p.fluxo], p.chegada())
	}
	fmt.Println("fluxo   uma fila  fila por fluxo")
	for _, f := range slices.Sorted(maps.Keys(umaFila)) {
		fmt.Printf("%c       %4d ms    %4d ms\n",
			f, umaFila[f], porFluxo[f])
	}
}
```

```output
fluxo   uma fila  fila por fluxo
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
31 = "Só o segundo pacote do stream B se perde. Ele chega um RTT atrasado."
39 = "Uma fila: nada é entregue antes de tudo o que foi enviado antes ter chegado."
41 = "Uma fila por stream: espera só os pacotes anteriores deste stream."
```

```typescript name=cabeca_de_fila.ts
const IDA_MS = 25;
const RTT_MS = 50;

interface Pacote {
  fluxo: string;
  enviadoEm: number;
  perdido: boolean;
}

function chegada(p: Pacote): number {
  return p.enviadoEm + IDA_MS + (p.perdido ? RTT_MS : 0);
}

const fio: Pacote[] = [];
for (let seq = 1; seq <= 4; seq++) {
  for (const fluxo of "ABC") {
    const perdido = fluxo === "B" && seq === 2;
    fio.push({ fluxo, enviadoEm: fio.length, perdido });
  }
}

const umaFila = new Map<string, number>();
const porFluxo = new Map<string, number>();
let corrente = 0;
for (const p of fio) {
  corrente = Math.max(corrente, chegada(p));
  umaFila.set(p.fluxo, corrente);
  const antes = porFluxo.get(p.fluxo) ?? 0;
  porFluxo.set(p.fluxo, Math.max(antes, chegada(p)));
}

console.log("fluxo   uma fila  fila por fluxo");
for (const s of [...umaFila.keys()].sort()) {
  const naFila = String(umaFila.get(s)).padStart(4);
  const separada = String(porFluxo.get(s)).padStart(4);
  console.log(`${s}       ${naFila} ms    ${separada} ms`);
}
```

```output
fluxo   uma fila  fila por fluxo
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
17 = "Só o segundo pacote do stream B se perde. Ele chega um RTT atrasado."
26 = "Uma fila: nada é entregue antes de tudo o que foi enviado antes ter chegado."
29 = "Uma fila por stream: espera só os pacotes anteriores deste stream."
```

```kotlin name=cabeca_de_fila.kt
import java.util.Locale

const val IDA_MS = 25
const val RTT_MS = 50

data class Pacote(val fluxo: Char, val enviadoEm: Int, val perdido: Boolean) {
    val chegada get() = enviadoEm + IDA_MS + if (perdido) RTT_MS else 0
}

fun main() {
    val fio = (1..4)
        .flatMap { seq -> "ABC".map { it to seq } }
        .mapIndexed { enviadoEm, (fluxo, seq) ->
            Pacote(fluxo, enviadoEm, perdido = fluxo == 'B' && seq == 2)
        }
    val umaFila = mutableMapOf<Char, Int>()
    var corrente = 0
    for (p in fio) {
        corrente = maxOf(corrente, p.chegada)
        umaFila[p.fluxo] = corrente
    }
    val porFluxo = fio.groupBy { it.fluxo }
        .mapValues { (_, pacotes) -> pacotes.maxOf { it.chegada } }
    println("fluxo   uma fila  fila por fluxo")
    for ((fluxo, ms) in umaFila) {
        println(
            "%c       %4d ms    %4d ms".format(
                Locale.ROOT, fluxo, ms, porFluxo[fluxo],
            )
        )
    }
}
```

```output
fluxo   uma fila  fila por fluxo
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
14 = "Só o segundo pacote do stream B se perde. Ele chega um RTT atrasado."
19 = "Uma fila: nada é entregue antes de tudo o que foi enviado antes ter chegado."
22 = "Uma fila por stream: espera só os pacotes anteriores deste stream."
```

```php name=cabeca_de_fila.php
<?php

declare(strict_types=1);

const IDA_MS = 25;
const RTT_MS = 50;

$fio = [];
$enviadoEm = 0;
for ($seq = 1; $seq <= 4; $seq++) {
    foreach (["A", "B", "C"] as $fluxo) {
        $perdido = $fluxo === "B" && $seq === 2;
        $chegada = $enviadoEm++ + IDA_MS + ($perdido ? RTT_MS : 0);
        $fio[] = [$fluxo, $chegada];
    }
}
$umaFila = $porFluxo = ["A" => 0, "B" => 0, "C" => 0];
$corrente = 0;
foreach ($fio as [$fluxo, $chegada]) {
    $corrente = max($corrente, $chegada);
    $umaFila[$fluxo] = $corrente;
    $porFluxo[$fluxo] = max($porFluxo[$fluxo] ?? 0, $chegada);
}
echo "fluxo   uma fila  fila por fluxo\n";
foreach ($umaFila as $fluxo => $ms) {
    printf("%s       %4d ms    %4d ms\n", $fluxo, $ms, $porFluxo[$fluxo]);
}
```

```output
fluxo   uma fila  fila por fluxo
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
12 = "Só o segundo pacote do stream B se perde. Ele chega um RTT atrasado."
20 = "Uma fila: nada é entregue antes de tudo o que foi enviado antes ter chegado."
22 = "Uma fila por stream: espera só os pacotes anteriores deste stream."
```

```ruby name=cabeca_de_fila.rb
IDA_MS = 25
RTT_MS = 50

Pacote = Data.define(:fluxo, :enviado_em, :perdido) do
  def chegada = enviado_em + IDA_MS + (perdido ? RTT_MS : 0)
end

envios = (1..4).to_a.product(%w[A B C])
fio = envios.map.with_index do |(seq, fluxo), i|
  Pacote.new(fluxo:, enviado_em: i, perdido: fluxo == "B" && seq == 2)
end

uma_fila = {}
por_fluxo = Hash.new(0)
corrente = 0
fio.each do |p|
  corrente = [corrente, p.chegada].max
  uma_fila[p.fluxo] = corrente
  por_fluxo[p.fluxo] = [por_fluxo[p.fluxo], p.chegada].max
end

puts "fluxo   uma fila  fila por fluxo"
uma_fila.each do |fluxo, ms|
  puts format("%<fluxo>s       %<uma>4d ms    %<cada>4d ms",
              fluxo:, uma: ms, cada: por_fluxo[fluxo])
end
```

```output
fluxo   uma fila  fila por fluxo
A         79 ms      34 ms
B         79 ms      79 ms
C         79 ms      36 ms
```

```notes
10 = "Só o segundo pacote do stream B se perde. Ele chega um RTT atrasado."
17 = "Uma fila: nada é entregue antes de tudo o que foi enviado antes ter chegado."
19 = "Uma fila por stream: espera só os pacotes anteriores deste stream."
```

## incidente-celular.log

{{quiz:c2-incident-1}}

# HTTP/2, HTTP/3 e o plano B

- O HTTP/2 usa uma conexão por origem e comprime os cabeçalhos repetidos.
- O HTTP/3 roda sobre o QUIC, em UDP: um handshake em vez de dois, e um id de conexão que sobrevive à troca de endereço.
- O UDP pode ser bloqueado, então o HTTP/2 sobre TCP fica como plano B.

## ideia.md

```md
# HTTP/2, HTTP/3 e o plano B
O **HTTP/2** mantém uma conexão por origem e manda muitas requisições nela, como streams.
**Compressão de cabeçalhos**: cabeçalhos repetidos em toda requisição, como cookies, viajam como referências curtas.
O **HTTP/3** roda sobre o **QUIC**, que é construído em cima do UDP.
O QUIC junta os handshakes do transporte e do TLS 1.3 em **um só**: uma conexão nova fica pronta em 1 RTT, contra 2 do TCP mais TLS.
Uma conexão QUIC tem um **id de conexão**, então um celular que passa do Wi-Fi para o 4G mantém a conexão.
Algumas redes bloqueiam ou limitam o UDP, então um cliente que não alcança o HTTP/3 precisa usar HTTP/2 sobre TCP.
Mantenha **os dois**: HTTP/3 onde funciona, HTTP/2 sobre TCP como **plano B** (fallback).
```

```notes
3 = "O HTTP/2 chama isso de HPACK. O HTTP/3 usa uma variante chamada QPACK."
5 = "O TLS 1.3 faz parte do QUIC, não é uma camada posta por cima."
```

## incidente-udp.log

{{quiz:c3-incident-1}}

# O preço do TLS

- Um handshake completo custa idas e voltas e CPU: 1 RTT no TLS 1.3, 2 no TLS 1.2.
- Um ticket de sessão deixa quem volta pular o certificado. As instâncias atrás de um balanceador dividem a chave dos tickets.
- A cadeia de certificados viaja na primeira rajada: sobras custam bytes e podem custar uma ida e volta.

## ideia.md

```md
# O preço do TLS
Um **handshake TLS** completo custa idas e voltas e CPU: 1 RTT no TLS 1.3, 2 no TLS 1.2.
O servidor manda sua **cadeia de certificados**: o certificado dele mais os **intermediários**, mas não a raiz, que os clientes já têm.
Esses bytes enchem a primeira rajada. Uma cadeia grande ou com sobras esgota a janela e pode custar mais uma ida e volta.
**Retomada de sessão**: depois de um handshake, o servidor entrega um **ticket de sessão**, um bilhete lacrado com os segredos da sessão.
Quem volta o devolve e pula a checagem do certificado e a matemática de chave pública.
No TLS 1.2 isso poupa uma ida e volta. No TLS 1.3 poupa bytes e CPU, e o handshake ainda leva 1 RTT.
O ticket é lacrado com uma **chave de tickets**. As instâncias atrás de um balanceador precisam **dividi-la**, ou o ticket de uma não serve na outra.
Troque a chave de tickets em intervalos fixos: uma chave de semanas, se roubada, abre sessões antigas gravadas.
```

```notes
7 = "O 0-RTT, de Como a internet funciona, vai além e aceita replay."
9 = "Uma chave longeva roubada enfraquece o forward secrecy."
```

```panel
kind = "table"
title = "O que a retomada poupa"
header = ["Versão", "Handshake completo", "Retomado"]
rows = [
  ["TLS 1.2", "2 RTT", "1 RTT"],
  ["TLS 1.3", "1 RTT", "1 RTT, menos bytes, menos CPU"],
]
```

## armadilha.sh

{{quiz:c4-trap-1}}

## incidente-cadeia.log

{{quiz:c4-incident-1}}

# Latência, banda e a janela

- Banda é quanto passa por segundo. Latência é quanto leva uma viagem.
- O remetente não pode ter mais de uma janela de dados sem confirmação em trânsito, então a vazão é no máximo janela / RTT.
- Para encher um caminho longo e rápido, a janela precisa chegar ao produto banda-atraso.

## ideia.md

```md
# Latência, banda e a janela
**Banda**: quantos bits por segundo o link carrega. **Latência**: quanto leva uma viagem.
Uma transferência curta é limitada pela latência. Uma grande é limitada pela banda, se a janela deixar.
O remetente não pode ter mais dados sem confirmação em trânsito do que a **janela**. Então a vazão é no máximo **janela / RTT**.
O **produto banda-atraso** é banda × RTT: os bytes que precisam estar em trânsito para manter o link cheio.
Se a janela for menor que isso, o link fica meio vazio, por mais rápido que seja.
Correções: deixar a janela crescer, com buffers maiores, ou dividir a transferência em **conexões paralelas**, cada uma com a sua janela.
Conexões paralelas custam memória e competem entre si pelo mesmo caminho.
```

```notes
5 = "Um link de 100 Mbit/s com 40 ms de RTT: 12,5 MB/s × 0,04 s = 500 KB em trânsito."
```

```panel
kind = "table"
title = "Curta ou em massa"
header = ["Transferência", "Limitada por", "O que ajuda"]
rows = [
  ["Uma chamada de API de 5 KB", "latência", "menos idas e voltas"],
  ["Uma cópia de 2 GB entre regiões", "a janela", "janela maior, conexões paralelas"],
]
```

## Janela.java

```java
import java.util.Locale;

public class Janela {
    static final long JANELA_BYTES = 65_536;
    static final long ENLACE_MBIT = 1_000;

    public static void main(String[] args) {
        int[] rtts = {1, 20, 80, 150};
        System.out.println("rtt     janela precisa   vazao");
        for (int rtt : rtts) {
            double precisa = ENLACE_MBIT * 1e6 / 8 * rtt / 1000;
            double limite = JANELA_BYTES * 8.0 / (rtt / 1000.0) / 1e6;
            System.out.printf(Locale.ROOT, "%3d ms  %8.0f KB     %6.1f Mbit/s%n",
                rtt, precisa / 1024, Math.min(ENLACE_MBIT, limite));
        }
    }
}
```

```output
rtt     janela precisa   vazao
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
4 = "Ilustrativo: uma janela fixa de 64 KB."
12 = "Janela / RTT: o teto de uma conexão, seja qual for o link."
```

```python name=janela.py
JANELA_BYTES = 65_536
ENLACE_MBIT = 1_000

print("rtt     janela precisa   vazao")
for rtt in (1, 20, 80, 150):
    precisa = ENLACE_MBIT * 1e6 / 8 * rtt / 1000
    limite = JANELA_BYTES * 8 / (rtt / 1000) / 1e6
    print(f"{rtt:3} ms  {precisa / 1024:8.0f} KB     "
          f"{min(ENLACE_MBIT, limite):6.1f} Mbit/s")
```

```output
rtt     janela precisa   vazao
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
1 = "Ilustrativo: uma janela fixa de 64 KB."
7 = "Janela / RTT: o teto de uma conexão, seja qual for o link."
```

```go name=janela.go
package main

import "fmt"

const (
	janelaBytes = 65_536
	enlaceMbit  = 1_000.0
)

func main() {
	fmt.Println("rtt     janela precisa   vazão")
	for _, rtt := range []int{1, 20, 80, 150} {
		segundos := float64(rtt) / 1000
		precisa := enlaceMbit * 1e6 / 8 * segundos
		limite := janelaBytes * 8 / segundos / 1e6
		fmt.Printf("%3d ms  %8.0f KB     %6.1f Mbit/s\n",
			rtt, precisa/1024, min(enlaceMbit, limite))
	}
}
```

```output
rtt     janela precisa   vazão
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
6 = "Ilustrativo: uma janela fixa de 64 KB."
15 = "Janela / RTT: o teto de uma conexão, seja qual for o link."
```

```typescript name=janela.ts
const JANELA_BYTES = 65_536;
const ENLACE_MBIT = 1_000;

console.log("rtt     janela precisa   vazão");
for (const rtt of [1, 20, 80, 150]) {
  const precisa = (ENLACE_MBIT * 1e6 / 8) * rtt / 1000;
  const limite = JANELA_BYTES * 8 / (rtt / 1000) / 1e6;
  const kb = (precisa / 1024).toFixed(0).padStart(8);
  const vazao = Math.min(ENLACE_MBIT, limite).toFixed(1).padStart(6);
  const ms = String(rtt).padStart(3);
  console.log(`${ms} ms  ${kb} KB     ${vazao} Mbit/s`);
}
```

```output
rtt     janela precisa   vazão
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
1 = "Ilustrativo: uma janela fixa de 64 KB."
7 = "Janela / RTT: o teto de uma conexão, seja qual for o link."
```

```kotlin name=janela.kt
import java.util.Locale

const val JANELA_BYTES = 65_536
const val ENLACE_MBIT = 1_000.0

fun main() {
    println("rtt     janela precisa   vazão")
    for (rtt in listOf(1, 20, 80, 150)) {
        val segundos = rtt / 1000.0
        val precisa = ENLACE_MBIT * 1e6 / 8 * segundos
        val limite = JANELA_BYTES * 8 / segundos / 1e6
        println(
            "%3d ms  %8.0f KB     %6.1f Mbit/s".format(
                Locale.ROOT, rtt, precisa / 1024, minOf(ENLACE_MBIT, limite),
            )
        )
    }
}
```

```output
rtt     janela precisa   vazão
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
3 = "Ilustrativo: uma janela fixa de 64 KB."
11 = "Janela / RTT: o teto de uma conexão, seja qual for o link."
```

```php name=janela.php
<?php

declare(strict_types=1);

const JANELA_BYTES = 65_536;
const ENLACE_MBIT = 1_000;

echo "rtt     janela precisa   vazão\n";
foreach ([1, 20, 80, 150] as $rtt) {
    $precisa = ENLACE_MBIT * 1e6 / 8 * $rtt / 1000;
    $limite = JANELA_BYTES * 8 / ($rtt / 1000) / 1e6;
    printf("%3d ms  %8.0f KB     %6.1f Mbit/s\n",
        $rtt, $precisa / 1024, min(ENLACE_MBIT, $limite));
}
```

```output
rtt     janela precisa   vazão
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
5 = "Ilustrativo: uma janela fixa de 64 KB."
11 = "Janela / RTT: o teto de uma conexão, seja qual for o link."
```

```ruby name=janela.rb
JANELA_BYTES = 65_536
ENLACE_MBIT = 1_000

puts "rtt     janela precisa   vazao"
[1, 20, 80, 150].each do |rtt|
  precisa = ENLACE_MBIT * 1e6 / 8 * rtt / 1000
  limite = JANELA_BYTES * 8 / (rtt / 1000.0) / 1e6
  puts format("%<rtt>3d ms  %<kb>8.0f KB     %<mbit>6.1f Mbit/s",
              rtt:, kb: precisa / 1024, mbit: [ENLACE_MBIT, limite].min)
end
```

```output
rtt     janela precisa   vazao
  1 ms       122 KB      524.3 Mbit/s
 20 ms      2441 KB       26.2 Mbit/s
 80 ms      9766 KB        6.6 Mbit/s
150 ms     18311 KB        3.5 Mbit/s
```

```notes
1 = "Ilustrativo: uma janela fixa de 64 KB."
7 = "Janela / RTT: o teto de uma conexão, seja qual for o link."
```

## incidente-replicacao.log

{{quiz:c5-incident-1}}
