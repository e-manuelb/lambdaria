+++
title = "Rate limiter"
npc = "Fiscal Marlene Catraca"
hello = [
  "Fiscal de catraca não julga ninguém. Só conta, e conta rápido.",
  "Quem passa da cota espera do lado de fora. O prédio fica de pé.",
]
after = "Balde cheio, placar único e, se o placar some, a catraca abre."

[techniques.token-bucket]
name = "Balde de fichas"
desc = "Token bucket: capacidade C e reabastecimento r; aceita rajada até C, garante a média r e guarda só fichas e instante."

[techniques.shared-atomic-counter]
name = "Placar único e atômico"
desc = "A cota de todas as instâncias mora num placar só, no Redis, e não em memória por pod; conta e decide num passo (INCR com TTL no mesmo MULTI ou script Lua)."

[techniques.fail-open]
name = "Fail-open no limitador"
desc = "Redis fora ou lento: timeout curto e deixa passar, com métrica e alerta; fail-closed só em login e envio de SMS."
+++

# Janela ou balde: como contar a cota

- A janela fixa zera na virada do minuto, e passa até o dobro do limite em poucos segundos.
- O token bucket guarda fichas e o instante da última conta: aceita rajada até C e garante a média r, sem nenhuma thread por fora.
- Token bucket na maioria das APIs; o log é exato e caro; o contador ponderado é a aproximação barata.

## ideia.md

```md
# Quatro jeitos de contar
A catraca do brinquedo só conta, e conta rápido. Como as fichas de toalha da academia: ou renovam à meia-noite, ou o pote enche devagar.
- **Janela fixa**: um contador zerado na virada do minuto.
- **Janela deslizante com log**: guarda cada requisição aceita. Exata.
- **Janela deslizante com contador**: dois contadores e uma média ponderada. Aproximada: a Cloudflare mediu 0,003% de erro.
- **Token bucket** (balde de fichas): capacidade C, reabastece r por segundo. Aceita rajada até C e garante a média r.
```

```notes
3 = "O defeito está na virada: 10 aos 59 s e mais 10 aos 61 s dão 20."
6 = "Num minuto qualquer passam até C + r×60. \"Nunca N em qualquer minuto\" é contrato do log."
```

```panel
kind = "table"
title = "O que cada um guarda"
caption = "10 milhões de chaves com balde cabem em 1 a 2 GB. O log, a 100 por minuto, guarda até 100 entradas por chave: duas ordens de grandeza a mais."
header = ["Algoritmo", "Guarda por chave", "Onde erra"]
rows = [
  ["janela fixa", "1 contador", "2× na virada"],
  ["log", "1 entrada por aceita", "em lugar nenhum"],
  ["contador", "2 inteiros", "aproximado"],
  ["balde", "2 valores", "rajada até C"],
]
```

## Limitadores.java

```java
public class Limitadores {
    static final int LIMITE = 10; // por minuto

    // janela fixa: o contador zera na virada
    static long janela = -1; static int cont;
    static boolean fixa(long t) {
        if (t / 60_000 != janela) {
            janela = t / 60_000; cont = 0;
        }
        if (cont >= LIMITE) return false;
        cont++;
        return true;
    }

    // balde de 10 fichas, +1 ficha a cada 6 s
    static double fichas = LIMITE; static long ult;
    static boolean balde(long t) {
        fichas = Math.min(LIMITE,
            fichas + (t - ult) / 6_000.0);
        ult = t;
        if (fichas < 1) return false;
        fichas--;
        return true;
    }

    public static void main(String[] args) {
        // 10 pedidos em t=59s e 10 em t=61s
        int f = 0, b = 0;
        for (int i = 0; i < 20; i++) {
            long t = i < 10 ? 59_000 : 61_000;
            if (fixa(t)) f++;
            if (balde(t)) b++;
        }
        System.out.println("virada do minuto: fixa="
            + f + " balde=" + b + " de 20");
    }
}
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
18 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
19 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

```python name=limitadores.py
LIMITE = 10  # por minuto


# janela fixa: o contador zera na virada
class JanelaFixa:
    def __init__(self) -> None:
        self.janela = -1
        self.cont = 0

    def permitir(self, t: int) -> bool:
        if t // 60_000 != self.janela:
            self.janela = t // 60_000
            self.cont = 0
        if self.cont >= LIMITE:
            return False
        self.cont += 1
        return True


# balde de 10 fichas, +1 ficha a cada 6 s
class Balde:
    def __init__(self) -> None:
        self.fichas = float(LIMITE)
        self.ult = 0

    def permitir(self, t: int) -> bool:
        self.fichas = min(
            LIMITE, self.fichas + (t - self.ult) / 6_000)
        self.ult = t
        if self.fichas < 1:
            return False
        self.fichas -= 1
        return True


# 10 pedidos em t=59s e 10 em t=61s
chegadas = [59_000] * 10 + [61_000] * 10
janela, pote = JanelaFixa(), Balde()
fixa = sum(janela.permitir(t) for t in chegadas)
balde = sum(pote.permitir(t) for t in chegadas)
print(f"virada do minuto: fixa={fixa} balde={balde} de 20")
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
28 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
29 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

```kotlin name=limitadores.kt
const val LIMITE = 10 // por minuto

// janela fixa: o contador zera na virada
class JanelaFixa {
    private var janela = -1L
    private var cont = 0

    fun permitir(t: Long): Boolean {
        if (t / 60_000 != janela) {
            janela = t / 60_000
            cont = 0
        }
        if (cont >= LIMITE) return false
        cont++
        return true
    }
}

// balde de 10 fichas, +1 ficha a cada 6 s
class Balde {
    private var fichas = LIMITE.toDouble()
    private var ult = 0L

    fun permitir(t: Long): Boolean {
        fichas = (fichas + (t - ult) / 6_000.0)
            .coerceAtMost(LIMITE.toDouble())
        ult = t
        if (fichas < 1) return false
        fichas--
        return true
    }
}

fun main() {
    // 10 pedidos em t=59s e 10 em t=61s
    val chegadas = List(10) { 59_000L } + List(10) { 61_000L }
    val fixa = chegadas.count(JanelaFixa()::permitir)
    val balde = chegadas.count(Balde()::permitir)
    println("virada do minuto: fixa=$fixa " +
        "balde=$balde de 20")
}
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
26 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
27 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

```go name=limitadores.go
package main

import "fmt"

const limite = 10 // por minuto

// janela fixa: o contador zera na virada
var (
	janela = -1
	cont   int
)

func fixa(t int) bool {
	if t/60_000 != janela {
		janela, cont = t/60_000, 0
	}
	if cont >= limite {
		return false
	}
	cont++
	return true
}

// balde de 10 fichas, +1 ficha a cada 6 s
var (
	fichas = float64(limite)
	ult    int
)

func balde(t int) bool {
	fichas = min(limite,
		fichas+float64(t-ult)/6_000)
	ult = t
	if fichas < 1 {
		return false
	}
	fichas--
	return true
}

func main() {
	// 10 pedidos em t=59s e 10 em t=61s
	f, b := 0, 0
	for i := range 20 {
		t := 61_000
		if i < 10 {
			t = 59_000
		}
		if fixa(t) {
			f++
		}
		if balde(t) {
			b++
		}
	}
	fmt.Printf("virada do minuto: fixa=%d balde=%d de 20\n",
		f, b)
}
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
31 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
32 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

```typescript name=limitadores.ts
const LIMITE = 10; // por minuto

// janela fixa: o contador zera na virada
function janelaFixa() {
  let janela = -1;
  let cont = 0;
  return (t: number) => {
    const atual = Math.floor(t / 60_000);
    if (atual !== janela) [janela, cont] = [atual, 0];
    if (cont >= LIMITE) return false;
    cont++;
    return true;
  };
}

// balde de 10 fichas, +1 ficha a cada 6 s
function balde() {
  let fichas = LIMITE;
  let ult = 0;
  return (t: number) => {
    fichas = Math.min(
      LIMITE,
      fichas + (t - ult) / 6_000,
    );
    ult = t;
    if (fichas < 1) return false;
    fichas--;
    return true;
  };
}

// 10 pedidos em t=59s e 10 em t=61s
const chegadas = [
  ...Array<number>(10).fill(59_000),
  ...Array<number>(10).fill(61_000),
];
const fixa = chegadas.filter(janelaFixa()).length;
const deBalde = chegadas.filter(balde()).length;
console.log(`virada do minuto: fixa=${fixa} balde=${deBalde} de 20`);
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
21 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
23 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

```ruby name=limitadores.rb
LIMITE = 10 # por minuto

# janela fixa: o contador zera na virada
class JanelaFixa
  def initialize
    @janela = nil
    @cont = 0
  end

  def aceita?(agora)
    janela = agora / 60_000
    @cont = 0 if janela != @janela
    @janela = janela
    return false if @cont >= LIMITE

    @cont += 1
    true
  end
end

# balde de 10 fichas, +1 ficha a cada 6 s
class Balde
  def initialize
    @fichas = LIMITE
    @ultimo = 0
  end

  def aceita?(agora)
    novas = (agora - @ultimo) / 6_000.0
    @fichas = [LIMITE, @fichas + novas].min
    @ultimo = agora
    return false if @fichas < 1

    @fichas -= 1
    true
  end
end

# 10 pedidos em t=59s e 10 em t=61s
pedidos = ([59_000] * 10) + ([61_000] * 10)
fixa = JanelaFixa.new
balde = Balde.new
f = pedidos.count { fixa.aceita?(it) }
b = pedidos.count { balde.aceita?(it) }
puts "virada do minuto: fixa=#{f} balde=#{b} de 20"
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
30 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
29 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

```csharp name=limitadores.cs
// 10 requisições em t=59s e 10 em t=61s
List<TimeSpan> chegadas = [
    .. Enumerable.Repeat(TimeSpan.FromSeconds(59), 10),
    .. Enumerable.Repeat(TimeSpan.FromSeconds(61), 10),
];
var janela = new JanelaFixa(limite: 10);
var balde = new BaldeDeFichas(capacidade: 10);
var naJanela = chegadas.Count(janela.Permitir);
var noBalde = chegadas.Count(balde.Permitir);
Console.WriteLine(
    $"virada do minuto: fixa={naJanela} balde={noBalde} de 20");

// janela fixa: o contador zera na virada
sealed class JanelaFixa(int limite)
{
    private long _janela = -1;
    private int _contagem;

    public bool Permitir(TimeSpan agora)
    {
        var atual = (long)agora.TotalMinutes;
        if (atual != _janela)
        {
            (_janela, _contagem) = (atual, 0);
        }
        if (_contagem >= limite)
        {
            return false;
        }
        _contagem++;
        return true;
    }
}

// balde de 10 fichas, +1 ficha a cada 6 s
sealed class BaldeDeFichas(int capacidade)
{
    private double _fichas = capacidade;
    private TimeSpan _ultima;

    public bool Permitir(TimeSpan agora)
    {
        _fichas = Math.Min(
            capacidade, _fichas + (agora - _ultima).TotalSeconds / 6);
        _ultima = agora;
        if (_fichas < 1)
        {
            return false;
        }
        _fichas--;
        return true;
    }
}
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
43 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
44 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

```php name=limitadores.php
<?php

declare(strict_types=1);

const LIMITE = 10; // por minuto

// janela fixa: o contador zera na virada
final class JanelaFixa
{
    private int $janela = -1;
    private int $cont = 0;

    public function permitir(int $t): bool
    {
        if (intdiv($t, 60_000) !== $this->janela) {
            $this->janela = intdiv($t, 60_000);
            $this->cont = 0;
        }
        if ($this->cont >= LIMITE) {
            return false;
        }
        $this->cont++;
        return true;
    }
}

// balde de 10 fichas, +1 ficha a cada 6 s
final class Balde
{
    private float $fichas = LIMITE;
    private int $ultimo = 0;

    public function permitir(int $t): bool
    {
        $this->fichas = min(
            LIMITE,
            $this->fichas + ($t - $this->ultimo) / 6_000,
        );
        $this->ultimo = $t;
        if ($this->fichas < 1) {
            return false;
        }
        $this->fichas--;
        return true;
    }
}

// 10 pedidos em t=59s e 10 em t=61s
$chegadas = [...array_fill(0, 10, 59_000), ...array_fill(0, 10, 61_000)];
$janela = new JanelaFixa();
$balde = new Balde();
$f = count(array_filter($chegadas, $janela->permitir(...)));
$b = count(array_filter($chegadas, $balde->permitir(...)));
echo "virada do minuto: fixa=$f balde=$b de 20\n";
```

```output
virada do minuto: fixa=20 balde=10 de 20
```

```notes
35 = "O teto é a capacidade: sem ele, uma hora parado vira milhares de fichas."
37 = "Reabastece pelo tempo que passou, calculado na chegada: nenhum agendador enche o balde."
```

# Um placar para todas as instâncias

- Com N pods contando em memória, a cota vira N × limite. Um limitador dentro do processo é por instância.
- A cota por cliente mora no Redis, e ler, decidir e gravar são um passo atômico: script Lua ou INCR com EXPIRE no mesmo MULTI.
- INCR e EXPIRE soltos deixam a chave sem TTL se o pod cai entre os dois.

## ideia.md

```md
# Um placar só
Quatro portarias, limite de 1.000: cada uma conta a sua e entram 4.000. Precisam de um placar único.
- Dividir a cota por N não resolve: o balanceador não espalha igual, e o N muda.
- A corrida: **GET**, decide, **SET**. Duas requisições leem o mesmo número.
- O passo atômico: **script Lua** (o Redis não intercala comandos), ou `INCR` e `EXPIRE` no mesmo `MULTI`.
- Ou criar a chave com prazo: `SET chave 0 EX 60 NX`, e só então `INCR`.
```

```notes
5 = "Use o `TIME` do próprio Redis, não o relógio de cada gateway."
6 = "No Redis, chave sem TTL não expira nunca. INCR e EXPIRE soltos são duas idas: o pod que cai entre elas deixa a chave sem prazo."
```

```panel
kind = "flow"
title = "O balde dentro do Redis (Lua)"
caption = "O mesmo balde do cap. 1, agora no Redis, numa ida só."
steps = [
  "HMGET",
  "Reabastece",
  "Decide",
  "HSET + PEXPIRE",
  "Responde",
]
```

## PodsContando.java

```java
import io.github.resilience4j.ratelimiter.*;
import java.time.Duration;

public class PodsContando {
    static RateLimiter novo(String nome) {
        var cfg = RateLimiterConfig.custom()
            .limitForPeriod(100)
            .limitRefreshPeriod(Duration.ofMinutes(1))
            .timeoutDuration(Duration.ZERO)
            .build();
        return RateLimiter.of(nome, cfg);
    }

    public static void main(String[] args) {
        // 12 pods, cada um com o seu limitador
        var pods = new RateLimiter[12];
        for (int i = 0; i < 12; i++)
            pods[i] = novo("pod-" + i);
        int porPod = 0;
        for (int i = 0; i < 1_500; i++) {
            var pod = pods[i % 12]; // rodízio
            if (pod.acquirePermission()) porPod++;
        }
        System.out.println("um por pod: "
            + porPod + " aceitas");

        // um placar só, que toda chamada consulta
        var unico = novo("placar");
        int placar = 0;
        for (int i = 0; i < 1_500; i++)
            if (unico.acquirePermission()) placar++;
        System.out.println("placar único: "
            + placar + " aceitas");
    }
}
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
21 = "Cada pod só conhece as suas chamadas: 12 contadores independentes."
28 = "Aqui o compartilhado é um objeto na mesma JVM (Java Virtual Machine, Máquina Virtual Java). Entre pods, esse papel é do Redis."
```

```python name=pods_contando.py
from time import monotonic


# limitador em memória: vive dentro de um processo
class Limitador:
    def __init__(self, limite: int, periodo: float) -> None:
        self.limite, self.periodo = limite, periodo
        self.inicio, self.usados = monotonic(), 0

    def aceita(self) -> bool:
        agora = monotonic()
        if agora - self.inicio >= self.periodo:
            self.inicio, self.usados = agora, 0
        if self.usados >= self.limite:
            return False
        self.usados += 1
        return True


# 12 pods, cada um com o seu limitador
pods = [Limitador(100, 60) for _ in range(12)]
por_pod = sum(
    pods[i % 12].aceita()  # rodízio
    for i in range(1_500))
print(f"um por pod: {por_pod} aceitas")

# um placar só, que toda chamada consulta
unico = Limitador(100, 60)
placar = sum(unico.aceita() for _ in range(1_500))
print(f"placar único: {placar} aceitas")
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
21 = "Cada pod só conhece as suas chamadas: 12 contadores independentes."
28 = "Aqui o compartilhado é um objeto no mesmo processo. Entre pods, esse papel é do Redis."
```

```kotlin name=pods_contando.kt
import io.ktor.server.plugins.ratelimit.RateLimiter
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.runBlocking

// o limitador em memória do plugin RateLimit do Ktor
fun novo() =
    RateLimiter.default(limit = 100, refillPeriod = 1.minutes)

suspend fun RateLimiter.aceita() =
    tryConsume() is RateLimiter.State.Available

fun main() = runBlocking {
    // 12 pods, cada um com o seu limitador
    val pods = List(12) { novo() }
    var porPod = 0
    repeat(1_500) { i ->
        if (pods[i % 12].aceita()) porPod++ // rodízio
    }
    println("um por pod: $porPod aceitas")

    // um placar só, que toda chamada consulta
    val unico = novo()
    var placar = 0
    repeat(1_500) {
        if (unico.aceita()) placar++
    }
    println("placar único: $placar aceitas")
}
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
14 = "Cada pod só conhece as suas chamadas: 12 contadores independentes. O plugin do Ktor, como está aqui, também conta por instância."
22 = "Aqui o compartilhado é um objeto na mesma JVM (Java Virtual Machine, Máquina Virtual Java). Entre pods, esse papel é do Redis."
```

```go name=pods_contando.go
package main

import (
	"fmt"
	"sync"
	"time"
)

// até 100 aceitas por minuto
type limitador struct {
	mu     sync.Mutex
	inicio time.Time
	usadas int
}

func (l *limitador) permitir(agora time.Time) bool {
	l.mu.Lock()
	defer l.mu.Unlock()
	if agora.Sub(l.inicio) >= time.Minute {
		l.inicio, l.usadas = agora, 0
	}
	if l.usadas >= 100 {
		return false
	}
	l.usadas++
	return true
}

func main() {
	agora := time.Now()
	// 12 pods, cada um com o seu limitador
	var pods [12]limitador
	porPod := 0
	for i := range 1_500 {
		pod := &pods[i%12] // rodízio
		if pod.permitir(agora) {
			porPod++
		}
	}
	fmt.Println("um por pod:", porPod, "aceitas")

	// um placar só, que toda chamada consulta
	var unico limitador
	placar := 0
	for range 1_500 {
		if unico.permitir(agora) {
			placar++
		}
	}
	fmt.Println("placar único:", placar, "aceitas")
}
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
35 = "Cada pod só conhece as suas chamadas: 12 contadores independentes."
43 = "Aqui o compartilhado é um objeto no mesmo processo. Entre pods, esse papel é do Redis."
```

```typescript name=pods-contando.ts
import fastify from "fastify";
import rateLimit from "@fastify/rate-limit";

// uma app cujo limite é contado na própria memória
async function novo() {
  const app = fastify();
  await app.register(rateLimit, { max: 100, timeWindow: "1 minute" });
  app.get("/", () => "ok");
  return app;
}

type App = Awaited<ReturnType<typeof novo>>;
const aceita = async (app: App) => (await app.inject("/")).statusCode === 200;

// 12 pods, cada um com o seu limitador
const pods = await Promise.all(Array.from({ length: 12 }, novo));
let porPod = 0;
for (let i = 0; i < 1_500; i++) {
  if (await aceita(pods[i % 12])) porPod++; // rodízio
}
console.log(`um por pod: ${porPod} aceitas`);

// um placar só, que toda chamada consulta
const unico = await novo();
let placar = 0;
for (let i = 0; i < 1_500; i++) {
  if (await aceita(unico)) placar++;
}
console.log(`placar único: ${placar} aceitas`);
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
19 = "Cada pod só conhece as próprias chamadas: 12 contadores independentes. O plugin do Fastify, com o armazenamento padrão, conta por instância."
24 = "Aqui o compartilhado é um objeto no mesmo processo. Entre pods, esse papel é do Redis."
```

```ruby name=pods_contando.rb
# 100 chamadas por janela de um minuto
class Limitador
  def initialize(limite)
    @limite = limite
    @usadas = 0
  end

  def aceita?
    return false if @usadas >= @limite

    @usadas += 1
    true
  end
end

# 12 pods, cada um com o seu limitador
pods = Array.new(12) do
  Limitador.new(100)
end
por_pod = (0...1_500).count do |i|
  pods[i % 12].aceita? # rodízio
end
puts "um por pod: #{por_pod} aceitas"

# um placar só, que toda chamada consulta
placar = Limitador.new(100)
unico = (0...1_500).count { placar.aceita? }
puts "placar único: #{unico} aceitas"
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
18 = "Cada pod só conhece as suas chamadas: 12 contadores independentes."
26 = "Aqui o compartilhado é um objeto no mesmo processo Ruby. Entre pods, esse papel é do Redis."
```

```csharp name=pods_contando.cs
#:sdk Microsoft.NET.Sdk.Web
using System.Threading.RateLimiting;

// 12 pods, cada um com o próprio limitador
var pods = Enumerable.Range(0, 12).Select(_ => Criar()).ToArray();
var porPod = 0;
for (var i = 0; i < 1_500; i++)
{
    if (Aceita(pods[i % pods.Length])) // round robin
    {
        porPod++;
    }
}
Console.WriteLine($"um por pod: {porPod} aceitas");

// um único placar que todas as chamadas consultam
using var unico = Criar();
var placar = 0;
for (var i = 0; i < 1_500; i++)
{
    if (Aceita(unico))
    {
        placar++;
    }
}
Console.WriteLine($"placar único: {placar} aceitas");

// o limitador do framework: conta dentro deste processo
static FixedWindowRateLimiter Criar() => new(new()
{
    PermitLimit = 100,
    Window = TimeSpan.FromMinutes(1),
});

static bool Aceita(RateLimiter limitador)
{
    using var concessao = limitador.AttemptAcquire();
    return concessao.IsAcquired;
}
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
5 = "Cada pod só conhece as suas chamadas: 12 contadores independentes. O middleware de rate limiting do ASP.NET Core usa esses limitadores em memória, então também conta por instância."
17 = "Aqui o compartilhado é um objeto no mesmo processo. Entre pods, esse papel é do Redis."
```

```php name=pods_contando.php
<?php

declare(strict_types=1);

// limitador em memória: vive dentro de um processo
final class Limitador
{
    private int $janela = 0;
    private int $usados = 0;

    public function __construct(
        private readonly int $limite,
        private readonly int $periodo,
    ) {}

    public function aceita(int $segundo): bool
    {
        $atual = intdiv($segundo, $this->periodo);
        if ($atual !== $this->janela) {
            $this->janela = $atual;
            $this->usados = 0;
        }
        if ($this->usados >= $this->limite) {
            return false;
        }
        $this->usados++;
        return true;
    }
}

// 12 pods, cada um com o seu limitador
$pods = [];
for ($i = 0; $i < 12; $i++) {
    $pods[] = new Limitador(100, 60);
}
$porPod = 0;
for ($i = 0; $i < 1_500; $i++) {
    if ($pods[$i % 12]->aceita(0)) { // rodízio
        $porPod++;
    }
}
echo "um por pod: $porPod aceitas\n";

// um placar só, que toda chamada consulta
$unico = new Limitador(100, 60);
$placar = 0;
for ($i = 0; $i < 1_500; $i++) {
    if ($unico->aceita(0)) {
        $placar++;
    }
}
echo "placar único: $placar aceitas\n";
```

```output
um por pod: 1200 aceitas
placar único: 100 aceitas
```

```notes
34 = "Cada pod só conhece as suas chamadas: 12 contadores independentes. No PHP-FPM, um objeto PHP vive só até o fim do pedido."
45 = "Aqui o compartilhado é um objeto no mesmo processo. Entre pods, esse papel é do Redis."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Quando o placar falha, e quem é o cliente

- O limitador não pode derrubar a API: timeout curto e fail-open, com métrica e alerta. Fail-closed só em login e envio de SMS.
- Passou da cota é 429 com Retry-After; 503 é "estou cheio".
- A chave do balde é o cliente autenticado, e o IP é só proteção grosseira na borda.

## incidente-redis.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# A borda em Spring
O limite mora no gateway ou num filtro do serviço. No cliente não adianta: ele é quem abusa.
- Passou da cota: **429** com `Retry-After`, mais `X-RateLimit-Limit`, `Remaining` e `Reset`.
- A chave é o **principal autenticado**. Sem login, o IP real.
- O plano do cliente define C e r.
```

```notes
3 = "X-RateLimit-* é convenção: a IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) só tem um rascunho."
4 = "No X-Forwarded-For, `maxTrustedIndex(1)` confia só no nosso salto. `trustAll` pega o primeiro IP, que o cliente forja."
```

```python name=ideia.md
# A borda em FastAPI
O limite mora no gateway ou num middleware do serviço. No cliente não adianta: ele é quem abusa.
- Passou da cota: **429** com `Retry-After`, mais `X-RateLimit-Limit`, `Remaining` e `Reset`.
- A chave é o **principal autenticado**. Sem login, o IP real.
- O plano do cliente define C e r.
```

```notes
3 = "X-RateLimit-* é convenção: a IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) só tem um rascunho."
4 = "`--forwarded-allow-ips` do uvicorn lista os proxies confiáveis: lê o X-Forwarded-For da direita até o primeiro IP fora da lista. Com `*`, pega o primeiro, forjável."
```

```go name=ideia.md
# A borda em Go
O limite mora no gateway ou num middleware do serviço. No cliente não adianta: ele é quem abusa.
- Passou da cota: **429** com `Retry-After`, mais `X-RateLimit-Limit`, `Remaining` e `Reset`.
- A chave é o **principal autenticado**. Sem login, o IP real.
- O plano do cliente define C e r.
```

```notes
3 = "X-RateLimit-* é convenção: a IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) só tem um rascunho."
4 = "O r.RemoteAddr é quem abriu a conexão: atrás de um proxy, é o proxy. No X-Forwarded-For, leia da direita, pulando só os seus saltos; o resto o cliente forja."
```

```typescript name=ideia.md
# A borda em Node
O limite mora no gateway ou num middleware do serviço. No cliente não adianta: ele é quem abusa.
- Passou da cota: **429** com `Retry-After`, mais `X-RateLimit-Limit`, `Remaining` e `Reset`.
- A chave é o **principal autenticado**. Sem login, o IP real.
- O plano do cliente define C e r.
```

```notes
3 = "X-RateLimit-* é convenção: a IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) só tem um rascunho."
4 = "O `trustProxy` do Fastify lista os seus proxies: request.ip é o primeiro endereço fora da lista, da direita do X-Forwarded-For. Com `true`, pega o primeiro, forjável."
```

```ruby name=ideia.md
# A borda em Rails
O limite mora no gateway ou num middleware do serviço. No cliente não adianta: ele é quem abusa.
- Passou da cota: **429** com `Retry-After`, mais `X-RateLimit-Limit`, `Remaining` e `Reset`.
- A chave é o **principal autenticado**. Sem login, o IP real.
- O plano do cliente define C e r.
```

```notes
3 = "X-RateLimit-* é convenção: a IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) só tem um rascunho."
4 = "`request.remote_ip` lê o X-Forwarded-For da direita até o primeiro IP não confiável. Por padrão, confia em redes privadas e localhost; `trusted_proxies` substitui essa lista."
```

```csharp name=ideia.md
# A borda no ASP.NET Core
O limite mora no gateway ou num middleware do serviço. No cliente não adianta: ele é quem abusa.
- Passou da cota: **429** com `Retry-After`, mais `X-RateLimit-Limit`, `Remaining` e `Reset`.
- A chave é o **principal autenticado**. Sem login, o IP real (`Connection.RemoteIpAddress`).
- O plano do cliente define C e r.
```

```notes
3 = "X-RateLimit-* é convenção: a IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) só tem um rascunho. O ASP.NET Core, por padrão, responde 503 sem Retry-After."
4 = "O `UseForwardedHeaders` lê o X-Forwarded-For da direita, um salto por padrão, só vindo de `KnownProxies` ou `KnownIPNetworks`. Limpe as duas listas e todo chamador é aceito."
```

```php name=ideia.md
# A borda no PHP
O limite mora no gateway ou num middleware do serviço. No cliente não adianta: ele é quem abusa.
- Passou da cota: **429** com `Retry-After`, mais `X-RateLimit-Limit`, `Remaining` e `Reset`.
- A chave é o **principal autenticado**. Sem login, o IP real (`$_SERVER['REMOTE_ADDR']`).
- O plano do cliente define C e r.
```
```notes
3 = "X-RateLimit-* é convenção: a IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) só tem um rascunho."
4 = "Atrás de um proxy, REMOTE_ADDR é o endereço do proxy: o módulo realip do nginx o reescreve, confiando só nos endereços de `set_real_ip_from`."
```

```panel
kind = "table"
track = "java"
title = "RequestRateLimiter (Spring Cloud Gateway)"
caption = "Os mesmos C e r do cap. 1, com o script Lua do cap. 2 por baixo."
header = ["Parâmetro", "Significa"]
rows = [
  ["`replenishRate`", "r: fichas por segundo"],
  ["`burstCapacity`", "C: o tamanho da rajada"],
  ["`requestedTokens`", "fichas por requisição: busca cara custa mais"],
  ["`key-resolver`", "de quem é o balde"],
]
```

# Mais fundo: o que o entrevistador cava

- Taxa não limita trabalho em andamento: taxa × tempo = requisições em voo. Somo um limite de concorrência por cliente.
- Cota por cliente não protege a frota: load shedding por prioridade, com 503.
- O limitador tem gargalos: hot key e várias regiões. A exatidão não vale a latência.

## incidente-relatorio.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Vagas em voo e frota cheia
- Vagas no Redis: `ZREMRANGEBYSCORE` limpa as órfãs, `ZCARD` conta, `ZADD` entra, `ZREM` sai. Num script Lua.
- **Load shedding** (Stripe): uma fatia reservada ao tráfego crítico. Sob saturação, descarta primeiro teste, depois leitura, depois escrita.
- Conto recusas por motivo (cota, concorrência, shedding) e vigio o **goodput** e a latência do crítico contra o **SLO** (Service Level Objective, Objetivo de Nível de Serviço).
```

```notes
2 = "Recurso emprestado tem prazo, como os leases da Metrópole: a vaga de um pod morto expira sozinha."
```

```panel
kind = "list"
title = "Chave em camadas no login"
items = [
  "IPv6 pelo prefixo /64, não pelo endereço inteiro.",
  "Falhas por username, contra credential stuffing.",
  "Um limite global no endpoint.",
]
```

```panel
kind = "list"
title = "Os gargalos do próprio limitador"
items = [
  "**Hot key**: no Redis Cluster cada chave mora num único shard. Um cliente enorme põe toda a carga do balde dele num nó só.",
  "**Várias regiões**: um contador global faz cada requisição cruzar regiões, dezenas de ms a mais. Um contador por região aceita passar do limite por instantes.",
  "**Recusar custa**: cada recusada ainda é recebida, autenticada e consultada no Redis. Volume acima da capacidade se barra antes, na borda.",
]
```
