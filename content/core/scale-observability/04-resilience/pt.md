+++
title = "Resiliência"
npc = "Odete Disjuntor"
hello = [
  "Cuidado com esse painel, que ele morde.",
  "Turbina engasgou? Eu desarmo antes que a usina inteira apague.",
]
after = "Desarmar a tempo não é covardia. É o que deixa a luz acesa no resto."

[techniques.open-circuit-breaker]
name = "Abrir o circuit breaker"
desc = "Dependência falhando acima do limite: o breaker abre, corta as chamadas a ela e vai ao fallback; depois testa no meio-aberto."

[techniques.retry-in-one-layer]
name = "Retry numa camada só"
desc = "Só uma camada tenta de novo, poucas vezes, só em falha passageira e operação idempotente (timeout não diz se a cobrança aconteceu): 3 camadas com 3 tentativas viram 27 chamadas."

[techniques.bounded-queue]
name = "Fila limitada e 503"
desc = "Excesso de chegada na entrada: a fila com teto devolve 503 ao que passa da capacidade, em vez de virar espera e memória."
+++

# Lento derruba mais que fora do ar

- Lento é pior que fora do ar: threads presas = chegadas/s × espera, e o pool é de todas as rotas.
- Defesas em ordem: timeout, bulkhead, circuit breaker e fallback.
- O timeout vem do p99 medido e cabe no prazo de quem me chama. O bulkhead é um semáforo: a 11ª chamada é recusada na hora.

## ideia.md

```md
# Lento derruba mais que fora do ar
- Fora do ar falha na hora. **Lento** prende a thread e a conexão até o fim da espera.
- O pool de threads é de todas as rotas. Esgotou, até o catálogo, que nem usa o antifraude, para: **falha em cascata**.
- **Threads presas = chegadas/s × espera.**
- Defesas, nesta ordem: **timeout**, **bulkhead** (limite de chamadas simultâneas por dependência), **circuit breaker** (disjuntor), **fallback** (plano B).
- O valor do timeout sai da latência medida, não de um número redondo.
```

```notes
4 = "10 checkouts/s × 8 s = 80 das 200 threads do Tomcat. Com timeout de 1 s, 10."
6 = "Connect, read e o RestClient como @Bean você viu com o Seu Bento (porto). Aqui a pergunta é quanto: read um pouco acima do p99, connect curto."
```

```typescript name=ideia.md
# Lento derruba mais que fora do ar
- Fora do ar falha na hora. **Lento** deixa a requisição aberta, segurando memória e conexões.
- O Node não tem uma thread por requisição: em threads presas, leia **chamadas em andamento**.
- Quando o pool compartilhado ou a memória acabam, até o catálogo para: **falha em cascata**.
- **Chamadas em andamento = chegadas/s × espera.**
- Defesas, nesta ordem: **timeout**, **bulkhead** (teto de chamadas simultâneas por dependência), **circuit breaker**, **fallback** (plano B).
- O timeout vem da latência medida.
```

```notes
5 = "10 checkouts/s × 8 s = 80 chamadas esperando. Com timeout de 1 s, 10."
7 = "O `fetch` espera minutos por padrão: passe `signal: AbortSignal.timeout(ms)`, com `ms` um pouco acima do p99."
```

```panel
kind = "bars"
title = "Threads presas, de 200"
caption = "10 checkouts/s e o antifraude respondendo em 8 s."
unit = "threads"
items = [
  { label = "sem timeout", value = 80.0, color = "erro", text = "80" },
  { label = "timeout 1 s", value = 10.0, color = "acento", text = "10" },
  { label = "timeout 1 s + bulkhead 10", value = 10.0, color = "ok", text = "10, no teto" },
]
```

## Bulkhead.java

```java
import java.util.concurrent.*;

public class Bulkhead {
    static final Semaphore vagas = new Semaphore(2);
    static final CountDownLatch preso =
        new CountDownLatch(1);

    static String antifraude(int n) throws Exception {
        if (!vagas.tryAcquire())
            return n + ": recusado, fallback";
        try {
            preso.await(); // antifraude lento
            return n + ": ok";
        } finally {
            vagas.release();
        }
    }

    public static void main(String[] a) throws Exception {
        var ex = Executors.newCachedThreadPool();
        var f1 = ex.submit(() -> antifraude(1));
        var f2 = ex.submit(() -> antifraude(2));
        while (vagas.availablePermits() > 0)
            Thread.sleep(5); // 1 e 2 ocupam as vagas
        System.out.println(antifraude(3));
        System.out.println(antifraude(4));
        System.out.println("catalogo: atendido");
        preso.countDown();
        System.out.println(f1.get());
        System.out.println(f2.get());
        ex.shutdown();
    }
}
```

```output
3: recusado, fallback
4: recusado, fallback
catalogo: atendido
1: ok
2: ok
```

```notes
9 = "tryAcquire() não espera: é o maxWaitDuration: 0 do Resilience4j. A 3ª já é recusada."
15 = "O release vai no finally, ou uma exceção vaza a vaga para sempre."
```

```kotlin name=bulkhead.kt
import kotlinx.coroutines.*
import kotlinx.coroutines.sync.Semaphore

val vagas = Semaphore(2)
val antifraudeResponde = CompletableDeferred<Unit>()

suspend fun antifraude(pedido: Int): String {
    if (!vagas.tryAcquire()) return "$pedido: recusado, fallback"
    try {
        antifraudeResponde.await() // antifraude lento
        return "$pedido: ok"
    } finally {
        vagas.release()
    }
}

fun main() = runBlocking {
    val presas = (1..2).map { n ->
        // UNDISPATCHED: roda já, e 1 e 2 ocupam as vagas
        async(start = CoroutineStart.UNDISPATCHED) { antifraude(n) }
    }
    println(antifraude(3))
    println(antifraude(4))
    println("catálogo: atendido")
    antifraudeResponde.complete(Unit)
    presas.awaitAll().forEach(::println)
}
```

```output
3: recusado, fallback
4: recusado, fallback
catálogo: atendido
1: ok
2: ok
```

```notes
8 = "tryAcquire() não espera: sem vaga, devolve false e a 3ª chamada já é recusada."
13 = "O release vai no finally, ou uma exceção vaza a vaga para sempre."
```

```python name=bulkhead.py
import threading
from concurrent.futures import ThreadPoolExecutor

vagas = threading.BoundedSemaphore(2)
os_dois_dentro = threading.Barrier(3)
antifraude_responde = threading.Event()


def antifraude(pedido: int) -> str:
    if not vagas.acquire(blocking=False):
        return f"{pedido}: recusado, fallback"
    try:
        os_dois_dentro.wait()
        antifraude_responde.wait()  # antifraude lento
        return f"{pedido}: ok"
    finally:
        vagas.release()


with ThreadPoolExecutor() as operarios:
    presas = [operarios.submit(antifraude, n) for n in (1, 2)]
    os_dois_dentro.wait()  # 1 e 2 ocupam as vagas
    print(antifraude(3))
    print(antifraude(4))
    print("catálogo: atendido")
    antifraude_responde.set()
    for chamada in presas:
        print(chamada.result())
```

```output
3: recusado, fallback
4: recusado, fallback
catálogo: atendido
1: ok
2: ok
```

```notes
10 = "blocking=False não espera: sem vaga livre, devolve False na hora e a chamada já é recusada."
17 = "O release vai no finally, ou uma exceção vaza a vaga para sempre."
```

```go name=bulkhead.go
package main

import (
	"fmt"
	"sync"
)

var (
	vagas  = make(chan struct{}, 2)
	dentro sync.WaitGroup
	solta  = make(chan struct{})
)

func antifraude(n int) string {
	select {
	case vagas <- struct{}{}:
	default:
		return fmt.Sprintf("%d: recusado, fallback", n)
	}
	defer func() { <-vagas }()
	dentro.Done()
	<-solta // antifraude lento
	return fmt.Sprintf("%d: ok", n)
}

func main() {
	var presas sync.WaitGroup
	respostas := make([]string, 2)
	dentro.Add(2)
	for i := range respostas {
		presas.Go(func() { respostas[i] = antifraude(i + 1) })
	}
	dentro.Wait() // 1 e 2 ocupam as vagas
	fmt.Println(antifraude(3))
	fmt.Println(antifraude(4))
	fmt.Println("catálogo: atendido")
	close(solta)
	presas.Wait()
	for _, resposta := range respostas {
		fmt.Println(resposta)
	}
}
```

```output
3: recusado, fallback
4: recusado, fallback
catálogo: atendido
1: ok
2: ok
```

```notes
16 = "Com as duas vagas ocupadas, o `select` cai no `default`: a 3ª chamada é recusada."
20 = "Liberada num `defer`, ou um retorno antecipado vaza a vaga."
```

```typescript name=bulkhead.ts
const antifraudeResponde = Promise.withResolvers<void>();
let livres = 2;

async function antifraude(pedido: number): Promise<string> {
  if (livres === 0) return `${pedido}: recusado, fallback`;
  livres--;
  try {
    await antifraudeResponde.promise; // antifraude lento
    return `${pedido}: ok`;
  } finally {
    livres++;
  }
}

const presos = [antifraude(1), antifraude(2)]; // ficam as vagas
console.log(await antifraude(3));
console.log(await antifraude(4));
console.log("catalogo: atendido");
antifraudeResponde.resolve();
for (const resposta of await Promise.all(presos)) console.log(resposta);
```

```output
3: recusado, fallback
4: recusado, fallback
catalogo: atendido
1: ok
2: ok
```

```notes
5 = "Sem vaga, a chamada é recusada na hora. Não há `await` entre este teste e pegar a vaga, então nenhuma outra chamada entra no meio."
10 = "A liberação fica no `finally`, senão uma exceção vaza a vaga para sempre."
```

```panel
kind = "list"
track = "java"
title = "O mesmo no Resilience4j (application.yml)"
items = [
  "`maxConcurrentCalls: 10`: no máximo 10 chamadas ao antifraude ao mesmo tempo.",
  "`maxWaitDuration: 0`: a 11ª é recusada na hora e vai ao fallback.",
]
```

## incidente-timeout.log

{{quiz:c1-incident-1}}

# Desarmar o circuito

- O breaker tem 3 estados: fechado conta, aberto rejeita na hora, meio-aberto testa com poucas chamadas.
- Ele mede a taxa de falhas numa janela e só decide depois de um mínimo de chamadas. Os padrões servem para tráfego alto: ajusto à dependência.
- Fallback é decisão de negócio: antifraude aceita e revisa depois, débito no PSP falha rápido.

## ideia.md

```md
# O disjuntor da usina
- Como o de casa: desarma no curto, antes de queimar a fiação.
- **Fechado** passa e conta. **Aberto** rejeita na hora e vai ao fallback. **Meio-aberto** deixa passar poucas chamadas de teste.
- Não conta falhas seguidas: mede a **taxa de falhas** nas últimas N chamadas (janela deslizante) e só decide com um mínimo de chamadas.
- Chamada **lenta** também conta: pega a dependência que degrada sem dar erro.
- **Fallback é regra de negócio**: o antifraude aceita e revisa depois. Débito no PSP (Payment Service Provider, Provedor de Serviços de Pagamento) não tem plano B honesto.
```

```notes
4 = "Padrão: janela 100 e mínimo 100. Numa dependência de 12 chamadas por minuto, são mais de 8 min até decidir."
```

```panel
kind = "flow"
title = "Os estados"
steps = [
  "FECHADO",
  "ABERTO",
  "MEIO-ABERTO",
  "FECHADO ou ABERTO",
]
```

```panel
kind = "table"
track = "java"
title = "Resilience4j: padrão × exemplo"
caption = "Os padrões pensam em tráfego alto."
header = ["Parâmetro", "Padrão", "Aqui"]
rows = [
  ["`slidingWindowSize`", "100", "10"],
  ["`minimumNumberOfCalls`", "100", "10"],
  ["`failureRateThreshold`", "50%", "50%"],
  ["`slowCallDurationThreshold`", "60 s", "800 ms"],
  ["`waitDurationInOpenState`", "60 s", "5 s"],
  ["`permittedNumberOfCallsInHalfOpenState`", "10", "3"],
]
```

## Disjuntor.java

```java
import java.util.*;

public class Disjuntor {
    enum Estado { FECHADO, ABERTO, MEIO_ABERTO }
    static Estado estado = Estado.FECHADO;
    static final Deque<Boolean> janela =
        new ArrayDeque<>();
    static final int JANELA = 4, TESTES = 2;
    static final double TAXA = 0.5;
    static final long ESPERA = 5_000; // ms aberto
    static long abriuEm = 0;

    static String chamar(long t, boolean turbinaOk) {
        if (estado == Estado.ABERTO) {
            if (t - abriuEm < ESPERA)
                return "fallback, nem chamou";
            estado = Estado.MEIO_ABERTO; // testes
            janela.clear();
        }
        janela.addLast(turbinaOk);
        int n = estado == Estado.MEIO_ABERTO
            ? TESTES : JANELA;
        if (janela.size() > n) janela.removeFirst();
        if (janela.size() == n) {
            long ruins = janela.stream()
                .filter(ok -> !ok).count();
            if (ruins >= TAXA * n) {
                estado = Estado.ABERTO;
                abriuEm = t;
            } else if (estado == Estado.MEIO_ABERTO) {
                estado = Estado.FECHADO;
            }
            if (estado != Estado.MEIO_ABERTO)
                janela.clear();
        }
        return turbinaOk ? "ok" : "falhou (timeout)";
    }

    public static void main(String[] args) {
        // ok nos 2 primeiros segundos, cai, volta no 11
        for (long t = 0; t <= 16_000; t += 1_000) {
            boolean ok = t < 2_000 || t >= 11_000;
            String r = chamar(t, ok);
            System.out.printf("t=%2ds %-20s %s%n",
                t / 1000, r, estado);
        }
    }
}
```

```output
t= 0s ok                   FECHADO
t= 1s ok                   FECHADO
t= 2s falhou (timeout)     FECHADO
t= 3s falhou (timeout)     ABERTO
t= 4s fallback, nem chamou ABERTO
t= 5s fallback, nem chamou ABERTO
t= 6s fallback, nem chamou ABERTO
t= 7s fallback, nem chamou ABERTO
t= 8s falhou (timeout)     MEIO_ABERTO
t= 9s falhou (timeout)     ABERTO
t=10s fallback, nem chamou ABERTO
t=11s fallback, nem chamou ABERTO
t=12s fallback, nem chamou ABERTO
t=13s fallback, nem chamou ABERTO
t=14s ok                   MEIO_ABERTO
t=15s ok                   FECHADO
t=16s ok                   FECHADO
```

```notes
16 = "No Resilience4j, isto é uma CallNotPermittedException."
27 = "Não é \"falhas seguidas\": 2 de 4 já abre. Foi o que houve no 3º segundo."
```

```kotlin name=disjuntor.kt
enum class Estado { FECHADO, ABERTO, MEIO_ABERTO }

class Disjuntor {
    private val janela = ArrayDeque<Boolean>()
    private var abriuEm = 0
    var estado = Estado.FECHADO
        private set

    fun chamar(t: Int, turbinaOk: Boolean): String {
        if (estado == Estado.ABERTO) {
            if (t - abriuEm < ESPERA) return "fallback, nem chamou"
            estado = Estado.MEIO_ABERTO // testes
        }
        janela.addLast(turbinaOk)
        val testando = estado == Estado.MEIO_ABERTO
        val tamanho = if (testando) TESTES else JANELA
        if (janela.size == tamanho) {
            if (janela.count { !it } >= TAXA * tamanho) {
                estado = Estado.ABERTO
                abriuEm = t
            } else {
                estado = Estado.FECHADO
            }
            janela.clear()
        }
        return if (turbinaOk) "ok" else "falhou (timeout)"
    }

    private companion object {
        const val JANELA = 4
        const val TESTES = 2
        const val TAXA = 0.5
        const val ESPERA = 5 // segundos aberto
    }
}

fun main() {
    val disjuntor = Disjuntor()
    // ok nos 2 primeiros segundos, cai, volta no 11
    for (t in 0..16) {
        val r = disjuntor.chamar(t, t < 2 || t >= 11)
        println("t=%2ds %-20s %s".format(t, r, disjuntor.estado))
    }
}
```

```output
t= 0s ok                   FECHADO
t= 1s ok                   FECHADO
t= 2s falhou (timeout)     FECHADO
t= 3s falhou (timeout)     ABERTO
t= 4s fallback, nem chamou ABERTO
t= 5s fallback, nem chamou ABERTO
t= 6s fallback, nem chamou ABERTO
t= 7s fallback, nem chamou ABERTO
t= 8s falhou (timeout)     MEIO_ABERTO
t= 9s falhou (timeout)     ABERTO
t=10s fallback, nem chamou ABERTO
t=11s fallback, nem chamou ABERTO
t=12s fallback, nem chamou ABERTO
t=13s fallback, nem chamou ABERTO
t=14s ok                   MEIO_ABERTO
t=15s ok                   FECHADO
t=16s ok                   FECHADO
```

```notes
11 = "Com o circuito aberto, a resposta sai sem tocar na turbina. No Resilience4j, isto é uma CallNotPermittedException."
18 = "Não é \"falhas seguidas\": 2 de 4 já abre. Foi o que houve no 3º segundo."
```

```python name=disjuntor.py
from collections import deque
from enum import StrEnum


class Estado(StrEnum):
    FECHADO = "FECHADO"
    ABERTO = "ABERTO"
    MEIO_ABERTO = "MEIO_ABERTO"


class Disjuntor:
    JANELA, TESTES = 4, 2
    TAXA = 0.5
    ESPERA = 5  # segundos aberto

    def __init__(self) -> None:
        self.estado = Estado.FECHADO
        self.janela: deque[bool] = deque()
        self.abriu_em = 0

    def chamar(self, t: int, turbina_ok: bool) -> str:
        if self.estado is Estado.ABERTO:
            if t - self.abriu_em < self.ESPERA:
                return "fallback, nem chamou"
            self.estado = Estado.MEIO_ABERTO  # testes
        self.janela.append(turbina_ok)
        testando = self.estado is Estado.MEIO_ABERTO
        tamanho = self.TESTES if testando else self.JANELA
        if len(self.janela) == tamanho:
            if self.janela.count(False) >= self.TAXA * tamanho:
                self.estado, self.abriu_em = Estado.ABERTO, t
            else:
                self.estado = Estado.FECHADO
            self.janela.clear()
        return "ok" if turbina_ok else "falhou (timeout)"


disjuntor = Disjuntor()
# ok nos 2 primeiros segundos, cai, volta no 11
for t in range(17):
    resultado = disjuntor.chamar(t, t < 2 or t >= 11)
    print(f"t={t:2}s {resultado:<20} {disjuntor.estado}")
```

```output
t= 0s ok                   FECHADO
t= 1s ok                   FECHADO
t= 2s falhou (timeout)     FECHADO
t= 3s falhou (timeout)     ABERTO
t= 4s fallback, nem chamou ABERTO
t= 5s fallback, nem chamou ABERTO
t= 6s fallback, nem chamou ABERTO
t= 7s fallback, nem chamou ABERTO
t= 8s falhou (timeout)     MEIO_ABERTO
t= 9s falhou (timeout)     ABERTO
t=10s fallback, nem chamou ABERTO
t=11s fallback, nem chamou ABERTO
t=12s fallback, nem chamou ABERTO
t=13s fallback, nem chamou ABERTO
t=14s ok                   MEIO_ABERTO
t=15s ok                   FECHADO
t=16s ok                   FECHADO
```

```notes
24 = "Com o circuito aberto, a resposta sai sem tocar na turbina. No Java, o Resilience4j levanta CallNotPermittedException aqui."
30 = "Não é \"falhas seguidas\": 2 de 4 já abre. Foi o que houve no 3º segundo."
```

```go name=disjuntor.go
package main

import "fmt"

type Estado string

const (
	Fechado    Estado = "FECHADO"
	Aberto     Estado = "ABERTO"
	MeioAberto Estado = "MEIO_ABERTO"
)

const (
	tamanhoJanela, testes = 4, 2
	taxa                  = 0.5
	espera                = 5 // segundos aberto
)

type Disjuntor struct {
	estado  Estado
	falhas  []bool
	abriuEm int
}

func (d *Disjuntor) Chamar(t int, turbinaOk bool) string {
	if d.estado == Aberto {
		if t-d.abriuEm < espera {
			return "fallback, nem chamou"
		}
		d.estado = MeioAberto // testes
	}
	d.falhas = append(d.falhas, !turbinaOk)
	tamanho := tamanhoJanela
	if d.estado == MeioAberto {
		tamanho = testes
	}
	if len(d.falhas) == tamanho {
		ruins := 0
		for _, falhou := range d.falhas {
			if falhou {
				ruins++
			}
		}
		if float64(ruins) >= taxa*float64(tamanho) {
			d.estado, d.abriuEm = Aberto, t
		} else {
			d.estado = Fechado
		}
		d.falhas = nil
	}
	if turbinaOk {
		return "ok"
	}
	return "falhou (timeout)"
}

func main() {
	disjuntor := &Disjuntor{estado: Fechado}
	// ok nos 2 primeiros segundos, cai, volta no 11
	for t := range 17 {
		resultado := disjuntor.Chamar(t, t < 2 || t >= 11)
		fmt.Printf("t=%2ds %-20s %s\n", t, resultado, disjuntor.estado)
	}
}
```

```output
t= 0s ok                   FECHADO
t= 1s ok                   FECHADO
t= 2s falhou (timeout)     FECHADO
t= 3s falhou (timeout)     ABERTO
t= 4s fallback, nem chamou ABERTO
t= 5s fallback, nem chamou ABERTO
t= 6s fallback, nem chamou ABERTO
t= 7s fallback, nem chamou ABERTO
t= 8s falhou (timeout)     MEIO_ABERTO
t= 9s falhou (timeout)     ABERTO
t=10s fallback, nem chamou ABERTO
t=11s fallback, nem chamou ABERTO
t=12s fallback, nem chamou ABERTO
t=13s fallback, nem chamou ABERTO
t=14s ok                   MEIO_ABERTO
t=15s ok                   FECHADO
t=16s ok                   FECHADO
```

```notes
28 = "A turbina nem é chamada: quem pediu recebe o fallback na hora. No Resilience4j, isto é uma `CallNotPermittedException`."
44 = "Não é \"falhas seguidas\": 2 de 4 já abre. Foi o que houve no 3º segundo."
```

```typescript name=disjuntor.ts
type Estado = "CLOSED" | "OPEN" | "HALF_OPEN";

const JANELA = 4;
const TESTES = 2;
const TAXA = 0.5;
const ESPERA = 5; // segundos aberto

class Disjuntor {
  estado: Estado = "CLOSED";
  private recentes: boolean[] = [];
  private abriuEm = 0;

  chamar(t: number, turbinaOk: boolean): string {
    if (this.estado === "OPEN") {
      if (t - this.abriuEm < ESPERA) return "fallback, sem chamar";
      this.estado = "HALF_OPEN"; // testes
    }
    this.recentes.push(turbinaOk);
    const tamanho = this.estado === "HALF_OPEN" ? TESTES : JANELA;
    if (this.recentes.length === tamanho) {
      const ruins = this.recentes.filter((ok) => !ok).length;
      if (ruins >= TAXA * tamanho) {
        this.estado = "OPEN";
        this.abriuEm = t;
      } else {
        this.estado = "CLOSED";
      }
      this.recentes = [];
    }
    return turbinaOk ? "ok" : "falhou (timeout)";
  }
}

const disjuntor = new Disjuntor();
// ok nos 2 primeiros segundos, cai, volta no 11
for (let t = 0; t <= 16; t++) {
  const resultado = disjuntor.chamar(t, t < 2 || t >= 11);
  const segundo = String(t).padStart(2);
  console.log(`t=${segundo}s ${resultado.padEnd(20)} ${disjuntor.estado}`);
}
```

```output
t= 0s ok                   CLOSED
t= 1s ok                   CLOSED
t= 2s falhou (timeout)     CLOSED
t= 3s falhou (timeout)     OPEN
t= 4s fallback, sem chamar OPEN
t= 5s fallback, sem chamar OPEN
t= 6s fallback, sem chamar OPEN
t= 7s fallback, sem chamar OPEN
t= 8s falhou (timeout)     HALF_OPEN
t= 9s falhou (timeout)     OPEN
t=10s fallback, sem chamar OPEN
t=11s fallback, sem chamar OPEN
t=12s fallback, sem chamar OPEN
t=13s fallback, sem chamar OPEN
t=14s ok                   HALF_OPEN
t=15s ok                   CLOSED
t=16s ok                   CLOSED
```

```notes
15 = "A turbina nem é chamada: quem chamou recebe o fallback na hora. No Resilience4j, isso é uma `CallNotPermittedException`."
22 = "Não é \"falhas seguidas\": 2 de 4 já abre. Foi o que aconteceu no 3º segundo."
```

## incidente-breaker.log

{{quiz:c2-incident-1}}

# Tentar de novo sem afogar

- Timeout é falha ambígua: retry só em operação idempotente, ou com chave de idempotência.
- Só em falha passageira e rápida, numa camada só e com poucas tentativas. Contra lentidão, retry piora.
- Espera crescente e sorteada (backoff com jitter) espalha as ondas. No Resilience4j, Retry fica por fora do CircuitBreaker.

## ideia.md

```md
# Retry sem afogar
- Timeout é **falha ambígua**: não diz se cobrou do outro lado. Só repita o que for **idempotente** (repetir dá o mesmo resultado) ou tiver chave de idempotência.
- Só em falha passageira e rápida. Não em 400. Contra lentidão, segura a thread 3 vezes mais e triplica a carga de quem já está mal.
- **Uma camada só**: app, gateway e serviço com 3 tentativas cada viram 27 chamadas.
- **Backoff exponencial com jitter** (espera crescente e sorteada) tira os clientes das ondas. E um orçamento: no máximo 10% das chamadas são tentativas extras.
```

```notes
5 = "A fórmula do full jitter você treinou na Cidadela. Aqui é onde ele mora na config."
```

```typescript name=ideia.md
# Retry sem afogar
- Timeout é **falha ambígua**: não diz se o outro lado cobrou. Só repita o que é **idempotente** (repetir dá o mesmo resultado) ou que leva chave de idempotência.
- Só em falha transitória e rápida. Num 400, não. Contra lentidão, deixa a requisição aberta 3 vezes mais e triplica a carga em quem já sofre.
- **Uma camada só**: app, gateway e serviço com 3 tentativas cada viram 27 chamadas.
- **Backoff exponencial com jitter** (espera crescente e sorteada) tira os clientes das ondas. E um orçamento: no máximo 10% das chamadas são tentativas extras.
```

```notes
5 = "O `fetch` não tenta de novo sozinho: o laço e a espera são código seu, ou de uma biblioteca."
```

```panel
kind = "table"
track = "java"
title = "O bloco retry do application.yml"
caption = "Ordem dos aspectos: Retry por fora, CircuitBreaker por dentro."
header = ["Chave", "Valor", "O que faz"]
rows = [
  ["`maxAttempts`", "3", "no total, contando a 1ª"],
  ["`waitDuration`", "200ms", "espera base"],
  ["`enableExponentialBackoff`", "true", "200, 300, 450 ms... (multiplicador padrão 1,5)"],
  ["`enableRandomizedWait`", "true", "jitter parcial: ±50%"],
  ["`ignoreExceptions`", "`CallNotPermittedException`", "circuito aberto não melhora tentando"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-volta.log

{{quiz:c3-incident-1}}

# Mais trabalho do que dá conta

- Quando chega mais do que sai, o excesso vai para algum lugar: fila sem limite vira memória e latência.
- Fila limitada recusa na hora (503 ou 429): descarte de carga. Backpressure faz o produtor desacelerar.
- Em Java, Executors.newFixedThreadPool usa fila sem limite. Com o ThreadPoolExecutor dele eu escolho a fila e a política de rejeição.

## ideia.md

```md
# Padaria das senhas
- Chega mais do que se processa: o excesso vai para algum lugar.
- Fila **sem limite**: vira memória e latência. Todos levam timeout, até quem chegou primeiro.
- Fila **limitada**: recusa o excesso na hora (503, ou 429 por cliente). É o **descarte de carga** (load shedding).
- **Backpressure**: o consumidor faz o produtor desacelerar, e o excesso espera num lugar feito para isso.
- O que não é urgente sai do pico (**load shifting**): relatório e e-mail de madrugada.
```

```notes
5 = "Rate limiting é o servidor recusando. Backpressure é o consumidor freando o produtor."
```

```panel
kind = "table"
title = "Aos 20 s de pico"
caption = "150/s chegando, 100/s saindo. A diferença de 50/s vai para algum lugar."
header = ["Modo", "Na fila", "Espera", "Recusados"]
rows = [
  ["sem limite", "1000", "10,0 s", "0"],
  ["limitada", "190", "1,9 s", "810"],
  ["backpressure", "190", "1,9 s", "0 (810 esperam no produtor)"],
]
```

## Senhas.java

```java
import java.util.concurrent.*;

public class Senhas {
    static final CountDownLatch solta =
        new CountDownLatch(1);

    static void tarefa(int n, boolean espera) {
        try {
            if (espera) solta.await();
        } catch (InterruptedException e) { }
        System.out.println("tarefa " + n + " rodou em "
            + Thread.currentThread().getName());
    }

    public static void main(String[] a) throws Exception {
        var fila = new ArrayBlockingQueue<Integer>(3);
        for (int i = 1; i <= 5; i++)
            System.out.println("pedido " + i + ": "
                + (fila.offer(i) ? "aceito"
                                 : "recusado, 503"));

        var pool = new ThreadPoolExecutor(1, 1, 0,
            TimeUnit.SECONDS, new ArrayBlockingQueue<>(1),
            new ThreadPoolExecutor.CallerRunsPolicy());
        for (int i = 1; i <= 3; i++) {
            int n = i;
            pool.execute(() -> tarefa(n, n == 1));
        }
        solta.countDown();
        pool.shutdown();
        pool.awaitTermination(2, TimeUnit.SECONDS);
    }
}
```

```output
pedido 1: aceito
pedido 2: aceito
pedido 3: aceito
pedido 4: recusado, 503
pedido 5: recusado, 503
tarefa 3 rodou em main
tarefa 1 rodou em pool-1-thread-1
tarefa 2 rodou em pool-1-thread-1
```

```notes
19 = "offer() devolve false na hora, sem esperar: é o descarte."
22 = "O Executors.newFixedThreadPool põe uma LinkedBlockingQueue sem tamanho, que nunca enche. Aqui você escolhe a fila e a política de rejeição."
24 = "Quem enviou executa a tarefa: backpressure sem perder tarefa."
```

```kotlin name=senhas.kt
import java.util.concurrent.*

val solta = CountDownLatch(1)

fun tarefa(n: Int, espera: Boolean = false) {
    if (espera) solta.await()
    println("tarefa $n rodou em ${Thread.currentThread().name}")
}

fun main() {
    val fila = ArrayBlockingQueue<Int>(3)
    for (pedido in 1..5) {
        val aceito = fila.offer(pedido)
        val resposta = if (aceito) "aceito" else "recusado, 503"
        println("pedido $pedido: $resposta")
    }

    val pool = ThreadPoolExecutor(
        1, 1, 0, TimeUnit.SECONDS,
        ArrayBlockingQueue(1),
        ThreadPoolExecutor.CallerRunsPolicy(),
    )
    for (n in 1..3) {
        pool.execute { tarefa(n, espera = n == 1) }
    }
    solta.countDown()
    pool.shutdown()
    pool.awaitTermination(2, TimeUnit.SECONDS)
}
```

```output
pedido 1: aceito
pedido 2: aceito
pedido 3: aceito
pedido 4: recusado, 503
pedido 5: recusado, 503
tarefa 3 rodou em main
tarefa 1 rodou em pool-1-thread-1
tarefa 2 rodou em pool-1-thread-1
```

```notes
13 = "offer() devolve false na hora, sem esperar: é o descarte."
20 = "O Executors.newFixedThreadPool põe uma LinkedBlockingQueue sem tamanho, que nunca enche. Aqui você escolhe a fila e a política de rejeição."
21 = "Quem enviou executa a tarefa: backpressure sem perder tarefa."
```

```python name=senhas.py
import queue
import threading
from concurrent.futures import ThreadPoolExecutor

fila: queue.Queue[int] = queue.Queue(maxsize=3)
for pedido in range(1, 6):
    try:
        fila.put_nowait(pedido)
        print(f"pedido {pedido}: aceito")
    except queue.Full:
        print(f"pedido {pedido}: recusado, 503")

solta = threading.Event()
lugares = threading.BoundedSemaphore(2)  # 1 rodando + 1 esperando


def tarefa(n: int, espera: bool = False) -> None:
    if espera:
        solta.wait()
    nome = threading.current_thread().name
    print(f"tarefa {n} rodou em {nome}")


with ThreadPoolExecutor(1, thread_name_prefix="pool") as pool:

    def enviar(n: int, espera: bool = False) -> None:
        if not lugares.acquire(blocking=False):
            tarefa(n, espera)  # sem lugar: quem enviou executa
            return
        futuro = pool.submit(tarefa, n, espera)
        futuro.add_done_callback(lambda _: lugares.release())

    enviar(1, espera=True)
    enviar(2)
    enviar(3)
    solta.set()
```

```output
pedido 1: aceito
pedido 2: aceito
pedido 3: aceito
pedido 4: recusado, 503
pedido 5: recusado, 503
tarefa 3 rodou em MainThread
tarefa 1 rodou em pool_0
tarefa 2 rodou em pool_0
```

```notes
8 = "put_nowait() não espera: com a fila cheia, levanta queue.Full na hora (a asyncio.Queue levanta asyncio.QueueFull). É o descarte."
14 = "O construtor do ThreadPoolExecutor não aceita limite de fila nem política de rejeição: aqui o semáforo é o limite."
28 = "Quem enviou executa a tarefa: backpressure sem perder tarefa."
```

```go name=senhas.go
package main

import (
	"fmt"
	"sync"
)

func main() {
	fila := make(chan int, 3)
	for pedido := 1; pedido <= 5; pedido++ {
		select {
		case fila <- pedido:
			fmt.Printf("pedido %d: aceito\n", pedido)
		default:
			fmt.Printf("pedido %d: recusado, 503\n", pedido)
		}
	}

	ocupado, solta := make(chan struct{}), make(chan struct{})
	tarefas := make(chan int, 1) // 1 esperando
	var operario sync.WaitGroup
	operario.Go(func() {
		for n := range tarefas {
			if n == 1 {
				close(ocupado)
				<-solta
			}
			fmt.Printf("tarefa %d rodou no operário\n", n)
		}
	})
	enviar := func(n int) {
		select {
		case tarefas <- n:
		default: // sem lugar: quem enviou executa
			fmt.Printf("tarefa %d rodou em quem enviou\n", n)
		}
	}
	enviar(1)
	<-ocupado // o operário pegou a tarefa 1
	enviar(2)
	enviar(3)
	close(solta)
	close(tarefas)
	operario.Wait()
}
```

```output
pedido 1: aceito
pedido 2: aceito
pedido 3: aceito
pedido 4: recusado, 503
pedido 5: recusado, 503
tarefa 3 rodou em quem enviou
tarefa 1 rodou no operário
tarefa 2 rodou no operário
```

```notes
15 = "Com o buffer cheio o envio bloquearia, então o `select` cai no `default`: o pedido é recusado na hora. É o descarte."
20 = "Um canal tem capacidade fixa: nunca cresce, então você escolhe o tamanho e o que acontece quando ele está cheio."
35 = "Quem enviou executa a tarefa: backpressure sem perder tarefa."
```

```typescript name=senhas.ts
const fila: number[] = [];
for (let pedido = 1; pedido <= 5; pedido++) {
  if (fila.length < 3) {
    fila.push(pedido);
    console.log(`pedido ${pedido}: aceito`);
  } else {
    console.log(`pedido ${pedido}: recusado, 503`);
  }
}

const liberar = Promise.withResolvers<void>();
let executor: Promise<void> = Promise.resolve(); // uma por vez
let lugares = 2; // 1 rodando + 1 esperando

async function tarefa(n: number, onde: string): Promise<void> {
  if (n === 1) await liberar.promise;
  console.log(`tarefa ${n} rodou no ${onde}`);
}

async function enviar(n: number): Promise<void> {
  if (lugares === 0) return tarefa(n, "chamador"); // sem lugar
  lugares--;
  executor = executor
    .then(() => tarefa(n, "executor"))
    .then(() => void lugares++);
}

await enviar(1);
await enviar(2);
await enviar(3);
liberar.resolve();
await executor;
```

```output
pedido 1: aceito
pedido 2: aceito
pedido 3: aceito
pedido 4: recusado, 503
pedido 5: recusado, 503
tarefa 3 rodou no chamador
tarefa 1 rodou no executor
tarefa 2 rodou no executor
```

```notes
3 = "Um array não tem limite: sem este teste, o `push` nunca recusa. Recusar na hora é o descarte."
21 = "Sem lugar: o próprio produtor faz a tarefa e só segue quando ela termina. Backpressure sem perder tarefa."
```

## incidente-fila.log

{{quiz:c4-incident-1}}

# A sobrecarga que se alimenta

- Falha metaestável: o gatilho sumiu e o sistema continua no chão, porque a própria reação mantém a carga.
- Carga que a gente mesmo cria: thundering herd, cache stampede, repetições, threads presas, camada grande chamando uma pequena, resultados sem limite.
- Falhe rápido antes de gastar trabalho e ponha um governador na automação que pode destruir.

## ideia.md

```md
# O gatilho foi embora, o engarrafamento ficou
A avenida reabre, mas todo motorista buzina e dá meia-volta ao mesmo tempo: continua parada.
- **Ciclo que se sustenta**: timeout gera repetição, repetição gera mais timeout, e o trabalho feito vai para o lixo.
- **Thundering herd**: todo mundo acorda no mesmo instante (reconexão, tarefa da meia-noite). Espalhe.
- **Capacidades desbalanceadas**: 300 threads na frente de 20 atrás.
- **Governador**: limite de velocidade na automação, para um bug não remover metade da frota em um minuto.
- Sair costuma exigir **cortar carga** abaixo do normal até a fila esvaziar.
```

```panel
kind = "table"
title = "Respostas úteis por segundo"
header = ["Repetições", "Segundo 3", "Segundo 12"]
rows = [
  ["5", "0", "0: não se recupera"],
  ["0", "0", "80: recuperado"],
]
```

## Metaestavel.java

```java
import java.util.*;

public class Metaestavel {
    static void rodar(int maxTentativas) {
        // um {nasceu, tentativa} por pedido na fila
        var fila = new ArrayDeque<int[]>();
        var relatorio = new StringBuilder();
        for (int s = 1; s <= 12; s++) {
            int capacidade = s == 3 ? 0 : 100; // soluço
            for (int i = 0; i < 80; i++)
                fila.add(new int[] {s, 0});
            int uteis = 0;
            var repetidos = new ArrayList<int[]>();
            while (capacidade-- > 0 && !fila.isEmpty()) {
                int[] r = fila.poll();
                if (s - r[0] < 1) uteis++;
                else if (r[1] < maxTentativas) // desistiu
                    repetidos.add(new int[] {s, r[1] + 1});
            }
            fila.addAll(repetidos);
            relatorio.append(uteis).append(' ');
        }
        System.out.println("repetições " + maxTentativas
            + ": " + relatorio.toString().trim());
    }

    public static void main(String[] args) {
        rodar(5);
        rodar(0);
    }
}
```

```output
repetições 5: 80 80 0 20 0 0 0 0 0 0 0 0
repetições 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
9 = "Um soluço: no segundo 3 nada é atendido."
16 = "Resposta a pedido de um segundo anterior é desperdício: o cliente já foi embora."
```

```kotlin name=metaestavel.kt
data class Pedido(val envio: Int, val tentativa: Int)

fun rodar(maxTentativas: Int) {
    val fila = ArrayDeque<Pedido>()
    val uteis = mutableListOf<Int>()
    for (segundo in 1..12) {
        repeat(80) { fila.add(Pedido(segundo, 0)) }
        val capacidade = if (segundo == 3) 0 else 100 // soluço
        val atendidos = List(minOf(capacidade, fila.size)) {
            fila.removeFirst()
        }
        uteis += atendidos.count { it.envio == segundo }
        atendidos
            // desistiu e tenta de novo
            .filter { it.envio < segundo }
            .filter { it.tentativa < maxTentativas }
            .forEach { fila.add(Pedido(segundo, it.tentativa + 1)) }
    }
    println("repetições $maxTentativas: ${uteis.joinToString(" ")}")
}

fun main() {
    rodar(5)
    rodar(0)
}
```

```output
repetições 5: 80 80 0 20 0 0 0 0 0 0 0 0
repetições 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
8 = "Um soluço: no segundo 3 nada é atendido."
15 = "Resposta a pedido de um segundo anterior é desperdício: o cliente já foi embora."
```

```python name=metaestavel.py
from collections import deque


def rodar(max_tentativas: int) -> None:
    # (segundo do envio, tentativa) de cada pedido na fila
    fila: deque[tuple[int, int]] = deque()
    uteis = []
    for segundo in range(1, 13):
        fila.extend((segundo, 0) for _ in range(80))
        capacidade = 0 if segundo == 3 else 100  # soluço
        atendidos = [fila.popleft()
                     for _ in range(min(capacidade, len(fila)))]
        uteis.append(sum(envio == segundo for envio, _ in atendidos))
        fila.extend(
            (segundo, tentativa + 1)  # desistiu e tenta de novo
            for envio, tentativa in atendidos
            if envio < segundo and tentativa < max_tentativas)
    print(f"repetições {max_tentativas}:", *uteis)


rodar(5)
rodar(0)
```

```output
repetições 5: 80 80 0 20 0 0 0 0 0 0 0 0
repetições 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
10 = "Um soluço: no segundo 3 nada é atendido."
13 = "Resposta a pedido de um segundo anterior é desperdício: o cliente já foi embora."
```

```go name=metaestavel.go
package main

import "fmt"

type pedido struct{ envio, tentativa int }

func rodar(maxTentativas int) {
	var fila []pedido
	fmt.Printf("repetições %d:", maxTentativas)
	for segundo := 1; segundo <= 12; segundo++ {
		for range 80 {
			fila = append(fila, pedido{envio: segundo})
		}
		capacidade := 100
		if segundo == 3 {
			capacidade = 0 // soluço
		}
		n := min(capacidade, len(fila))
		atendidos := fila[:n]
		fila = fila[n:]
		uteis := 0
		for _, p := range atendidos {
			switch {
			case p.envio == segundo:
				uteis++
			case p.tentativa < maxTentativas: // desistiu, tenta de novo
				fila = append(fila,
					pedido{segundo, p.tentativa + 1})
			}
		}
		fmt.Printf(" %d", uteis)
	}
	fmt.Println()
}

func main() {
	rodar(5)
	rodar(0)
}
```

```output
repetições 5: 80 80 0 20 0 0 0 0 0 0 0 0
repetições 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
16 = "Um soluço: no segundo 3 nada é atendido."
24 = "Resposta a pedido de um segundo anterior é desperdício: o cliente já foi embora (em Go, o `context.WithTimeout` dele venceu)."
```

```typescript name=metaestavel.ts
type Espera = { enviado: number; tentativa: number };

function rodar(repeticoes: number): void {
  const esperando: Espera[] = [];
  const uteis: number[] = [];
  for (let segundo = 1; segundo <= 12; segundo++) {
    for (let i = 0; i < 80; i++) {
      esperando.push({ enviado: segundo, tentativa: 0 });
    }
    const capacidade = segundo === 3 ? 0 : 100; // um soluço
    const atendidos = esperando.splice(0, capacidade);
    uteis.push(atendidos.filter((r) => r.enviado === segundo).length);
    for (const { enviado, tentativa } of atendidos) {
      if (enviado < segundo && tentativa < repeticoes) { // desistiu
        esperando.push({ enviado: segundo, tentativa: tentativa + 1 });
      }
    }
  }
  console.log(`repetições ${repeticoes}: ${uteis.join(" ")}`);
}

rodar(5);
rodar(0);
```

```output
repetições 5: 80 80 0 20 0 0 0 0 0 0 0 0
repetições 0: 80 80 0 20 40 60 80 80 80 80 80 80
```

```notes
10 = "Um soluço: no segundo 3 nada é atendido."
14 = "Resposta a um pedido mais velho que este segundo é desperdício: quem chamou já foi embora."
```

# Mais fundo: o que o entrevistador cava

- Virtual threads tiram o teto de 200 threads, não o problema: o limite passa para o Hikari, a memória e a dependência. Uso SemaphoreBulkhead.
- O deadline é propagado: cada salto repassa o que resta e usa o menor entre o seu timeout e o restante.
- Readiness não checa dependência compartilhada. Limite adaptativo (AIMD) segue a latência, e o descarte por prioridade protege o checkout.

## incidente-virtual.log

{{quiz:c5-incident-1}}

## cadeia.md

```md
# Prazo, probe e limite
- **Deadline propagado**: A tem 2 s e gastou 300 ms, então B recebe 1,7 s. B gasta 1 s, e C recebe 0,7 s.
- Em HTTP é um cabeçalho que você propaga. Servidor sobrecarregado responde 503 com **Retry-After**.
- **Readiness** não checa dependência que todos os pods compartilham: o banco cai, o Service fica sem endpoints, e quem chama não vê o fallback.
- Rate limit fixo erra quando a capacidade muda. O limite **adaptativo** segue a latência: **AIMD** (Additive Increase, Multiplicative Decrease, aumento aditivo e redução multiplicativa).
- Descarte por prioridade: corta prefetch e lote primeiro, e o checkout segue.
```

```notes
4 = "A armadilha da liveness com /actuator/health completo você viu no Estaleiro."
5 = "É a regra do controle de congestionamento do TCP."
```

```typescript name=cadeia.md
# Prazo, probe e limite
- **Deadline propagado**: A tem 2 s e gastou 300 ms, então B recebe 1,7 s. B gasta 1 s, e C recebe 0,7 s.
- No HTTP é um cabeçalho que você propaga. Servidor sobrecarregado responde 503 com **Retry-After**.
- **Readiness** não checa dependência que todos os pods compartilham: o banco cai, o Service fica sem endpoint e quem chama nem vê o fallback.
- Rate limit fixo erra quando a capacidade muda. O **adaptativo** acompanha a latência: **AIMD** (Additive Increase, Multiplicative Decrease).
- No Node, uma chamada esperando não segura thread: o que acaba primeiro é o pool do banco, a memória ou o que a dependência aceita.
- Priority shedding: corta prefetch e lote primeiro, e o checkout segue.
```

```notes
5 = "É a regra do controle de congestionamento do TCP."
```

```panel
kind = "table"
title = "As três probes do Kubernetes"
header = ["Probe", "Pergunta", "Se falhar"]
rows = [
  ["liveness", "reiniciar resolve?", "o kubelet reinicia o pod"],
  ["readiness", "pode receber tráfego?", "sai dos endpoints, sem reiniciar"],
  ["startupProbe", "já terminou de subir?", "liveness e readiness esperam"],
]
```
