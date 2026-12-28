+++
title = "Projeto: carga, resiliência e a história"
npc = "Ruth Abernathy"
hello = [
  "Quinto andar. Nesta sala o seu projeto vira uma história.",
  "Eu vou perguntar \"how did you measure that?\". Tenha a resposta pronta.",
]
after = "Números medidos, uma coisa que quebrou, uma mudança que você fez. Até a próxima fase."

[techniques.open-model-load]
name = "Carga em modelo aberto"
desc = "O constant-arrival-rate do k6 mantém a taxa quando o sistema fica lento; VUs fixos com sleep mandam menos e escondem o problema."

[techniques.one-change-per-run]
name = "Uma mudança por rodada"
desc = "Entre medições mude uma coisa só, mantenha a taxa e a máquina, anote e repita."

[techniques.name-lab-shortcuts]
name = "Dizer os atalhos do lab"
desc = "Separe desenho de atalho: outbox e probes ficam; um broker vira três, com fator 3 e min.insync.replicas 2."
+++

# Um teste de carga honesto

- O modelo aberto (constant-arrival-rate) mantém a taxa quando o sistema fica lento; VUs fixos mandam menos justo aí.
- Média e mediana escondem a cauda. Threshold de p99 e de erro faz o k6 sair com 99: um portão de CI.
- dropped_iterations acima de 0 anula a rodada: falhou o gerador, não o serviço.
- Capacidade: a taxa em que o p99 passa do alvo. Uma mudança por rodada, mesma taxa e máquina.

## ideia.md

```md
# Meça com honestidade
**Modelo aberto**: o `constant-arrival-rate` do k6 segue mandando quando o sistema fica lento. **Fechado**: **VUs** (Virtual Users, Usuários Virtuais) fixos esperam cada resposta, e a carga cai.
Julgue pelo **p99**, não pela média: a média esconde a cauda.
Os **thresholds** de p99 e de erro fazem o k6 sair com **99**: o portão de **CI** (Continuous Integration, Integração Contínua).
`dropped_iterations` acima de 0: o gerador ficou sem VUs. Descarte a rodada.
**Capacidade** = suba a taxa até o p99 passar do alvo.
```

```notes
2 = "O nome do erro do modelo fechado é coordinated omission: o gerador espera o sistema e deixa de medir a espera."
3 = "Uma tela que faz 50 chamadas cai no p99 de alguma em 1 − 0,99^50 ≈ 39% das vezes: a cauda vira a regra."
6 = "Mude uma variável por rodada, na mesma taxa e máquina; mudou duas, não dá para saber qual ajudou."
```

```panel
kind = "bars"
title = "Saída real do k6 2.3.0, servidor falso"
caption = "2 em cada 100 levaram 600 ms; só o p99 viu."
unit = "ms"
items = [
  { label = "p50", value = 6.29, color = "ok", text = "6,29 ms" },
  { label = "p95", value = 8.25, color = "ok", text = "8,25 ms" },
  { label = "p99", value = 601.33, color = "erro", text = "601,33 ms" },
]
```

## OpenVsClosed.java

```java
import java.util.Locale;

public class OpenVsClosed {
    public static void main(String[] args) {
        int vus = 100;        // closed: fixed VUs
        double sleep = 1.0;   // seconds between requests
        int rate = 100;       // open: arrivals per second
        for (double lat : new double[] {0.005, 0.5, 2.0}) {
            // a VU waits for its answer, then sleeps
            double closed = vus / (lat + sleep);
            System.out.printf(Locale.ROOT,
                "latency %4.0f ms: closed %5.1f/s,"
                    + " open %d/s%n",
                lat * 1000, closed, rate);
        }
        System.out.println("slower system, less load:"
            + " the closed test looks fine");
    }
}
```

```output
latency    5 ms: closed  99.5/s, open 100/s
latency  500 ms: closed  66.7/s, open 100/s
latency 2000 ms: closed  33.3/s, open 100/s
slower system, less load: the closed test looks fine
```

```notes
10 = "O ciclo é latência + sleep: o VU só envia de novo depois da resposta e da pausa."
```

```kotlin name=abertoVsFechado.kt
import java.util.Locale

fun main() {
    val vus = 100     // fechado: VUs fixos
    val pausa = 1.0   // segundos entre requisicoes
    val chegada = 100 // aberto: chegadas por segundo
    for (latencia in listOf(0.005, 0.5, 2.0)) {
        // o VU espera a resposta e depois pausa
        val fechado = vus / (latencia + pausa)
        println("latencia %4.0f ms: fechado %5.1f/s, aberto %d/s"
            .format(Locale.ROOT, latencia * 1000, fechado, chegada))
    }
    println("sistema mais lento, menos carga:" +
        " o teste fechado parece bom")
}
```

```output
latencia    5 ms: fechado  99.5/s, aberto 100/s
latencia  500 ms: fechado  66.7/s, aberto 100/s
latencia 2000 ms: fechado  33.3/s, aberto 100/s
sistema mais lento, menos carga: o teste fechado parece bom
```

```notes
9 = "O ciclo é latência + pausa: o VU só começa a próxima requisição depois das duas."
```

```go name=aberto_x_fechado.go
package main

import "fmt"

func main() {
	vus := 100     // fechado: VUs fixos
	pausa := 1.0   // segundos entre requisições
	chegada := 100 // aberto: chegadas por segundo
	for _, lat := range []float64{0.005, 0.5, 2.0} {
		// o VU espera a resposta e depois pausa
		fechado := float64(vus) / (lat + pausa)
		fmt.Printf("latência %4.0f ms: fechado %5.1f/s,"+
			" aberto %d/s\n", lat*1000, fechado, chegada)
	}
	fmt.Println("sistema mais lento, menos carga:" +
		" o teste fechado parece bom")
}
```

```output
latência    5 ms: fechado  99.5/s, aberto 100/s
latência  500 ms: fechado  66.7/s, aberto 100/s
latência 2000 ms: fechado  33.3/s, aberto 100/s
sistema mais lento, menos carga: o teste fechado parece bom
```

```notes
11 = "O ciclo é latência + pausa: o VU só começa a próxima requisição depois das duas."
```

```python name=aberto_x_fechado.py
vus = 100    # fechado: VUs fixos
pausa = 1.0  # segundos entre pedidos
taxa = 100   # aberto: chegadas por segundo

for latencia in (0.005, 0.5, 2.0):
    # um VU espera a resposta e depois dorme
    fechado = vus / (latencia + pausa)
    print(f"latência {latencia * 1000:4.0f} ms: "
          f"fechado {fechado:5.1f}/s, aberto {taxa}/s")

print("sistema mais lento, menos carga: o teste fechado parece bem")
```

```output
latência    5 ms: fechado  99.5/s, aberto 100/s
latência  500 ms: fechado  66.7/s, aberto 100/s
latência 2000 ms: fechado  33.3/s, aberto 100/s
sistema mais lento, menos carga: o teste fechado parece bem
```

```notes
7 = "O ciclo de um VU é a resposta e depois a pausa."
```

```typescript name=aberto-fechado.ts
const vus = 100; // fechado: VUs fixos
const pausa = 1.0; // segundos entre requisições
const chegada = 100; // aberto: chegadas por segundo

for (const lat of [0.005, 0.5, 2.0]) {
  // o VU espera a resposta e depois pausa
  const fechado = vus / (lat + pausa);
  console.log(
    `latência ${(lat * 1000).toFixed(0).padStart(4)} ms:`,
    `fechado ${fechado.toFixed(1).padStart(5)}/s,`,
    `aberto ${chegada}/s`);
}
console.log("sistema mais lento, menos carga:",
  "o teste fechado parece bom");
```

```output
latência    5 ms: fechado  99.5/s, aberto 100/s
latência  500 ms: fechado  66.7/s, aberto 100/s
latência 2000 ms: fechado  33.3/s, aberto 100/s
sistema mais lento, menos carga: o teste fechado parece bom
```

```notes
7 = "O ciclo é latência + pausa: o VU só começa a próxima requisição depois das duas."
```

```csharp name=AbertoVsFechado.cs
using System.Globalization;

var vus = 100;       // fechado: VUs fixos
var pausa = 1.0;     // segundos entre requisições
var chegada = 100;   // aberto: chegadas por segundo

foreach (var latencia in new[] { 0.005, 0.5, 2.0 })
{
    // o VU espera a resposta e depois pausa
    var fechado = vus / (latencia + pausa);
    Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
        $"latencia {latencia * 1000,4:F0} ms: fechado {fechado,5:F1}/s, aberto {chegada}/s"));
}

Console.WriteLine("sistema mais lento, menos carga: o teste fechado parece bom");
```

```output
latencia    5 ms: fechado  99.5/s, aberto 100/s
latencia  500 ms: fechado  66.7/s, aberto 100/s
latencia 2000 ms: fechado  33.3/s, aberto 100/s
sistema mais lento, menos carga: o teste fechado parece bom
```

```notes
10 = "O ciclo é latência + pausa: o VU só envia de novo depois da resposta e da pausa."
```

## incidente-k6.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# A conta do pool: lei de Little vezes pods

- Conexões ocupadas = taxa × tempo segurando (Little): 200 req/s × 20 ms = 4.
- Pool × maxReplicas do HPA, mais outros clientes, precisa caber no max_connections, senão o PostgreSQL recusa todos ("too many clients already").
- Mais pods dividem a carga: pool por pod não cresce. Pool esgotado? Encurte o tempo com a conexão primeiro.
- No limite: pool menor, maxReplicas menor ou PgBouncer.

## ideia.md

```md
# Little para o pool, soma entre pods
**Little**: conexões ocupadas = taxa × tempo com a conexão.
Cada pod abre o próprio pool: o banco vê **pool × pods**, até o máximo do **HPA** (Horizontal Pod Autoscaler, Escalonador Horizontal de Pods).
Mais pods dividem a carga: nada de pool maior por pod.
Tempo longo com a conexão esgota o pool: conserte por aí primeiro.
```

```notes
2 = "Little dá a média; picos curtos pedem folga, por isso alertar acima de ~50% de uso do pool."
```

```typescript name=ideia.md
# Little para o pool, soma entre pods
**Little**: conexões ocupadas = taxa × tempo com a conexão.
Cada processo Node abre o próprio `pg.Pool`, com `max` 10 por padrão: o banco vê **max × processos × pods**, até o máximo do **HPA** (Horizontal Pod Autoscaler, Escalonador Horizontal de Pods).
Sem `connectionTimeoutMillis`, uma query espera uma conexão livre pelo tempo que for.
Mais pods dividem a carga: nada de pool maior por processo.
Tempo longo com a conexão esgota o pool: conserte por aí primeiro.
```

```notes
2 = "Little dá a média; picos curtos pedem folga, por isso alertar acima de ~50% de uso do pool."
```

```csharp name=ideia.md
# Little para o pool, soma entre pods
**Little**: conexões ocupadas = taxa × tempo com a conexão.
Cada pod abre o próprio pool: o banco vê **pool × pods**, até o máximo do **HPA** (Horizontal Pod Autoscaler, Escalonador Horizontal de Pods).
Sem conexão livre, o Npgsql faz o chamador esperar e depois lança uma exceção.
Mais pods dividem a carga: nada de pool maior por pod.
Tempo longo com a conexão esgota o pool: conserte por aí primeiro.
```

```notes
2 = "Little dá a média; picos curtos pedem folga, por isso alertar acima de ~50% de uso do pool."
```

```panel
kind = "table"
title = "Padrões que você herda"
header = ["Peça", "Padrão"]
rows = [
  ["HikariCP (Java)", "`maximumPoolSize` 10, `connectionTimeout` 30 s"],
  ["PostgreSQL", "`max_connections` 100 (confira com `SHOW max_connections`)"],
]
```

```panel
kind = "table"
track = "go"
title = "Padrões de pool em Go"
caption = "NumCPU conta as CPUs do nó, não o limite de CPU."
header = ["Peça", "Padrão"]
rows = [
  ["pgxpool", "`MaxConns` é o maior entre 4 e NumCPU; o `Acquire` espera até o context acabar"],
  ["database/sql", "sem limite de conexões abertas até `SetMaxOpenConns`"],
]
```

```panel
kind = "table"
track = "csharp"
title = "Padrões de pool em .NET"
header = ["Peça", "Padrão"]
rows = [
  ["Npgsql", "`Maximum Pool Size` 100"],
  ["Espera por uma conexão livre", "`Timeout` 15 s"],
]
```

## PoolMath.java

```java
public class PoolMath {
    static final int OTHERS = 15, MAX_CONN = 100;

    static void run(String name, double ms, int hpaMax) {
        int rps = 200, pool = 10, pods = 2;
        double busy = rps * ms / 1000;      // Little
        int peak = hpaMax * pool + OTHERS; // sum
        System.out.printf("%s busy %2.0f of %d (%3.0f%%),"
            + " peak %3d/%d %s%n", name, busy,
            pods * pool, 100 * busy / (pods * pool),
            peak, MAX_CONN,
            peak <= MAX_CONN ? "OK" : "OVER");
    }

    public static void main(String[] args) {
        run("A  20 ms, HPA 4: ", 20, 4);
        run("B  20 ms, HPA 12:", 20, 12);
        run("C 150 ms, HPA 4: ", 150, 4);
    }
}
```

```output
A  20 ms, HPA 4:  busy  4 of 20 ( 20%), peak  55/100 OK
B  20 ms, HPA 12: busy  4 of 20 ( 20%), peak 135/100 OVER
C 150 ms, HPA 4:  busy 30 of 20 (150%), peak  55/100 OK
```

```notes
7 = "Cada pod abre o pool inteiro: 12 pods × 10 + 15 outros = 135 > 100."
18 = "Com 150 ms segurando a conexão: 30 ocupadas contra 20 do pool, e o Hikari enfileira. Uma chamada HTTP dentro da transação faz isso (cap. 3)."
```

```kotlin name=contaDoPool.kt
const val OUTROS = 15
const val MAX_CONEX = 100

fun relatar(nome: String, ms: Int, hpaMax: Int) {
    val rps = 200
    val pool = 10
    val pods = 2
    val ocupadas = rps * ms / 1000        // Little
    val pico = hpaMax * pool + OUTROS     // soma
    val uso = 100 * ocupadas / (pods * pool)
    val estado = if (pico <= MAX_CONEX) "OK" else "ESTOURA"
    println("$nome ocupa ${"%2d".format(ocupadas)} de ${pods * pool} " +
        "(${"%3d".format(uso)}%), " +
        "pico ${"%3d".format(pico)}/$MAX_CONEX $estado")
}

fun main() {
    relatar("A  20 ms, HPA 4: ", ms = 20, hpaMax = 4)
    relatar("B  20 ms, HPA 12:", ms = 20, hpaMax = 12)
    relatar("C 150 ms, HPA 4: ", ms = 150, hpaMax = 4)
}
```

```output
A  20 ms, HPA 4:  ocupa  4 de 20 ( 20%), pico  55/100 OK
B  20 ms, HPA 12: ocupa  4 de 20 ( 20%), pico 135/100 ESTOURA
C 150 ms, HPA 4:  ocupa 30 de 20 (150%), pico  55/100 OK
```

```notes
9 = "Cada pod abre o pool inteiro: 12 pods × 10 + 15 outros = 135 > 100."
20 = "Com 150 ms segurando a conexão são 30 ocupadas para 20 no pool, e as requisições fazem fila no Hikari. Chamada HTTP dentro da transação faz isso (cap. 3)."
```

```go name=conta_do_pool.go
package main

import "fmt"

const outros, maxConex = 15, 100

func rodar(nome string, ms float64, hpaMax int) {
	rps, pool, pods := 200.0, 10, 2
	ocupadas := rps * ms / 1000  // Little
	pico := hpaMax*pool + outros // soma
	estado := "OK"
	if pico > maxConex {
		estado = "ESTOURA"
	}
	fmt.Printf("%s ocupa %2.0f de %d (%3.0f%%),"+
		" pico %3d/%d %s\n", nome, ocupadas, pods*pool,
		100*ocupadas/float64(pods*pool), pico, maxConex, estado)
}

func main() {
	rodar("A  20 ms, HPA 4: ", 20, 4)
	rodar("B  20 ms, HPA 12:", 20, 12)
	rodar("C 150 ms, HPA 4: ", 150, 4)
}
```

```output
A  20 ms, HPA 4:  ocupa  4 de 20 ( 20%), pico  55/100 OK
B  20 ms, HPA 12: ocupa  4 de 20 ( 20%), pico 135/100 ESTOURA
C 150 ms, HPA 4:  ocupa 30 de 20 (150%), pico  55/100 OK
```

```notes
10 = "Cada pod pode abrir o pool inteiro: 12 pods × 10 + 15 de outros = 135 > 100."
23 = "Com 150 ms segurando a conexão são 30 ocupadas para 20 no pool, e as requisições esperam no Acquire. Chamada HTTP dentro da transação faz isso (cap. 3)."
```

```python name=conta_do_pool.py
OUTROS, MAX_CONN = 15, 100


def rodar(nome: str, ms: int, hpa_max: int) -> None:
    rps, pool, pods = 200, 10, 2
    ocupadas = rps * ms / 1000      # Little
    pico = hpa_max * pool + OUTROS  # soma
    uso = 100 * ocupadas / (pods * pool)
    estado = "OK" if pico <= MAX_CONN else "ESTOURA"
    print(f"{nome} ocupadas {ocupadas:2.0f} de {pods * pool} "
          f"({uso:3.0f}%), pico {pico:3d}/{MAX_CONN} {estado}")


rodar("A  20 ms, HPA 4: ", 20, 4)
rodar("B  20 ms, HPA 12:", 20, 12)
rodar("C 150 ms, HPA 4: ", 150, 4)


# Padrões do SQLAlchemy:
# - pool_size: 5
# - max_overflow: 10
# - pool_timeout: 30 s
```

```output
A  20 ms, HPA 4:  ocupadas  4 de 20 ( 20%), pico  55/100 OK
B  20 ms, HPA 12: ocupadas  4 de 20 ( 20%), pico 135/100 ESTOURA
C 150 ms, HPA 4:  ocupadas 30 de 20 (150%), pico  55/100 OK
```

```notes
7 = "Cada pod abre o pool inteiro: 12 pods × 10 + 15 outros = 135 > 100."
16 = "Com 150 ms segurando a conexão: 30 ocupadas contra 20 do pool, e os pedidos fazem fila. Uma chamada HTTP dentro da transação faz isso (cap. 3)."
```

```typescript name=conta-pool.ts
const OUTROS = 15;
const MAX_CONEX = 100;

function rodar(nome: string, ms: number, hpaMax: number): void {
  const rps = 200;
  const max = 10; // pg.Pool por processo
  const pods = 2;
  const ocupadas = (rps * ms) / 1000; // Little
  const pico = hpaMax * max + OUTROS; // soma
  const estado = pico > MAX_CONEX ? "ESTOURA" : "OK";
  const fatia = (100 * ocupadas) / (pods * max);
  console.log(
    `${nome} ocupa ${String(ocupadas).padStart(2)}`,
    `de ${pods * max}`,
    `(${fatia.toFixed(0).padStart(3)}%),`,
    `pico ${String(pico).padStart(3)}/${MAX_CONEX} ${estado}`);
}

rodar("A  20 ms, HPA 4: ", 20, 4);
rodar("B  20 ms, HPA 12:", 20, 12);
rodar("C 150 ms, HPA 4: ", 150, 4);
```

```output
A  20 ms, HPA 4:  ocupa  4 de 20 ( 20%), pico  55/100 OK
B  20 ms, HPA 12: ocupa  4 de 20 ( 20%), pico 135/100 ESTOURA
C 150 ms, HPA 4:  ocupa 30 de 20 (150%), pico  55/100 OK
```

```notes
9 = "Cada pod pode abrir o pool inteiro: 12 pods × 10 + 15 de outros = 135 > 100."
21 = "Com 150 ms segurando a conexão são 30 ocupadas para 20 no pool, e as queries fazem fila no `pg.Pool`. Chamada HTTP dentro da transação faz isso (cap. 3)."
```

```csharp name=ContaDoPool.cs
const int Outros = 15;
const int MaxConexoes = 100;

Rodar("A  20 ms, HPA 4: ", ms: 20, hpaMax: 4);
Rodar("B  20 ms, HPA 12:", ms: 20, hpaMax: 12);
Rodar("C 150 ms, HPA 4: ", ms: 150, hpaMax: 4);

static void Rodar(string nome, int ms, int hpaMax)
{
    const int Rps = 200, Pool = 10, Pods = 2;
    var ocupadas = Rps * ms / 1000;        // Little
    var pico = hpaMax * Pool + Outros;     // soma
    var uso = 100 * ocupadas / (Pods * Pool);
    var estado = pico <= MaxConexoes ? "OK" : "ESTOURA";
    Console.WriteLine($"{nome} ocupa {ocupadas,2} de {Pods * Pool} " +
        $"({uso,3}%), pico {pico,3}/{MaxConexoes} {estado}");
}
```

```output
A  20 ms, HPA 4:  ocupa  4 de 20 ( 20%), pico  55/100 OK
B  20 ms, HPA 12: ocupa  4 de 20 ( 20%), pico 135/100 ESTOURA
C 150 ms, HPA 4:  ocupa 30 de 20 (150%), pico  55/100 OK
```

```notes
12 = "Cada pod pode abrir o pool inteiro: 12 pods × 10 + 15 outros = 135 > 100."
6 = "Com 150 ms segurando a conexão: 30 ocupadas contra 20 do pool, e as requisições esperam uma livre. Uma chamada HTTP dentro da transação faz isso (cap. 3)."
```

## incidente-campanha.log

{{quiz:c2-incident-1}}

# Quando o provedor fica lento

- Chamada externa dentro da transação segura uma conexão: um PSP lento esgota o pool de todos os endpoints.
- 3 tentativas de 1 s passam de 3 s, acima de um p99 de 500 ms: tire o PSP do POST (outbox + consumidor, alerta no lag).
- Retry só para timeout e 5xx, com a SUA chave de idempotência (o id da cobrança), backoff e jitter.
- Retry multiplica a carga; com falhas demais, o circuit breaker abre e responde na hora.

## incidente-checkout.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Um PSP lento, passo a passo
**PSP** (Payment Service Provider, Provedor de Serviços de Pagamento): a conta do orçamento vem primeiro. Retries no caminho síncrono estouram o p99.
Tire do caminho síncrono: outbox mais consumidor, e alerte no consumer lag.
Repita só o transitório (timeout, 5xx), com a chave de idempotência no PSP, backoff e jitter. Timeouts: veja o capítulo de prazos do porto.
**Circuit breaker**: abre por falhas e por lentidão, sem contar 4xx.
```

```notes
4 = "No RestTemplate do Spring: timeout → ResourceAccessException, 5xx → HttpServerErrorException, 4xx → HttpClientErrorException."
5 = "Se precisar ser síncrono: uma tentativa curta e quase nenhum retry."
```

```kotlin name=ideia.md
# Um PSP lento, passo a passo
**PSP** (Payment Service Provider, Provedor de Serviços de Pagamento): a conta do orçamento vem primeiro. Retries no caminho síncrono estouram o p99.
Tire do caminho síncrono: outbox mais consumidor, e alerte no consumer lag.
Repita só o transitório (timeout, 5xx), com a chave de idempotência no PSP, backoff e jitter. Timeouts: veja o capítulo de prazos do porto.
**Circuit breaker**: abre por falhas (um timeout conta), sem contar 4xx.
```

```notes
4 = "Cliente Ktor: `HttpTimeout` define o prazo; um 4xx ou 5xx só lança com `expectSuccess = true`."
5 = "O `HttpRequestRetry` repete o que as regras dele pegarem, até `maxRetries` tentativas extras."
```

```go name=ideia.go
// Um PSP lento, passo a passo
package main

// PSP (Payment Service Provider, Provedor de Serviços
// de Pagamento): a conta do orçamento vem primeiro.
// Retries no caminho síncrono estouram o p99.
// Tire do caminho síncrono: outbox mais consumidor,
// e alerte no consumer lag.
// Repita só o transitório (timeout, 5xx), com a chave
// de idempotência no PSP, backoff e jitter. Timeouts:
// veja o capítulo de prazos do porto.
// Circuit breaker: abre por falhas (um timeout
// conta), sem contar 4xx.
```

```notes
8 = "Se precisar ser síncrono: uma tentativa curta e quase nenhum retry."
9 = "O http.Client do Go devolve erro nil em 4xx e 5xx: olhe resp.StatusCode. Timeout, sim, volta como erro."
```

```python name=ideia.md
# Um PSP lento, passo a passo
**PSP** (Payment Service Provider, Provedor de Serviços de Pagamento): a conta do orçamento vem primeiro. Retries no caminho síncrono estouram o p99.
Tire do caminho síncrono: outbox mais consumidor, e alerte no consumer lag.
Repita só o transitório (timeout, 5xx), com a chave de idempotência no PSP, backoff e jitter. Timeouts: veja o capítulo de prazos do porto.
**Circuit breaker**: abre por falhas (um timeout conta), sem contar 4xx.
```

```notes
4 = "No httpx: `TimeoutException` cobre os timeouts; `raise_for_status()` levanta `HTTPStatusError`, e o status diz se é 4xx ou 5xx."
5 = "Se precisar ser síncrono: uma tentativa curta e quase nenhum retry. O breaker vem de uma biblioteca ou de poucas linhas suas."
```

```typescript name=ideia.md
# Um PSP lento, passo a passo
**PSP** (Payment Service Provider, Provedor de Serviços de Pagamento): a conta do orçamento vem primeiro. Retries no caminho síncrono estouram o p99.
Tire do caminho síncrono: outbox mais consumidor, e alerte no consumer lag.
Repita só o transitório (timeout, 5xx), com a chave de idempotência no PSP, backoff e jitter. Timeouts: veja o capítulo de prazos do porto.
**Circuit breaker**: abre por falhas (um timeout conta), sem contar 4xx.
```

```notes
4 = "Com `fetch`, ponha o prazo com `AbortSignal.timeout(ms)`. Um 4xx ou 5xx não rejeita a promise: confira `res.status`."
5 = "Se precisar ser síncrono: uma tentativa curta e quase nenhum retry."
```

```csharp name=ideia.md
# Um PSP lento, passo a passo
**PSP** (Payment Service Provider, Provedor de Serviços de Pagamento): a conta do orçamento vem primeiro. Retry no caminho síncrono estoura o p99.
Tire do caminho síncrono: outbox mais consumidor, e alerte no consumer lag.
Repita só o transitório (timeout, 5xx), com chave de idempotência no PSP, backoff e jitter. Timeouts: veja o capítulo de prazos do porto.
**Circuit breaker**: abre por falhas (timeout do Polly conta), não por 422.
```

```notes
2 = "O `HttpClient` não lança em 4xx ou 5xx: olhe o `StatusCode`. Passado o `HttpClient.Timeout`, 100 s por padrão, a chamada lança `TaskCanceledException`."
3 = "Síncrono, se preciso: uma tentativa curta, quase sem retry. O standard resilience handler repete até POST: sem chave, desligue."
```

```panel
kind = "bars"
title = "Pior caso no caminho síncrono"
caption = "3,6 s contra um alvo de p99 de 500 ms."
unit = "ms"
stacked = true
items = [
  { label = "tentativa 1", value = 1000.0, color = "erro", text = "1 s" },
  { label = "espera", value = 200.0, color = "tipo", text = "200 ms" },
  { label = "tentativa 2", value = 1000.0, color = "erro", text = "1 s" },
  { label = "espera", value = 400.0, color = "tipo", text = "400 ms" },
  { label = "tentativa 3", value = 1000.0, color = "erro", text = "1 s" },
]
```

## PspResilient.java

```java
import io.github.resilience4j.circuitbreaker.*;
import io.github.resilience4j.retry.*;
import java.time.Duration;
import java.util.concurrent.TimeoutException;

public class PspResilient {
    static int calls = 0, refused = 0;

    static String psp() throws TimeoutException {
        calls++;                  // always times out
        throw new TimeoutException("PSP timeout");
    }

    static Retry retry() {
        return Retry.of("psp", RetryConfig.custom()
            .maxAttempts(3)
            .waitDuration(Duration.ofMillis(10))
            .retryExceptions(TimeoutException.class)
            .build());
    }

    public static void main(String[] args) {
        var retry = retry();
        for (int i = 0; i < 20; i++) {
            try { retry.executeCheckedSupplier(
                PspResilient::psp); }
            catch (Throwable e) { }
        }
        System.out.println("retry only: PSP got " + calls
            + " calls for 20 orders");

        calls = 0;
        var cb = CircuitBreaker.of("psp",
            CircuitBreakerConfig.custom()
                .slidingWindowType(CircuitBreakerConfig
                    .SlidingWindowType.COUNT_BASED)
                .slidingWindowSize(10)
                .minimumNumberOfCalls(10)
                .failureRateThreshold(50)
                .waitDurationInOpenState(
                    Duration.ofSeconds(10))
                .build());
        var guarded = CircuitBreaker
            .decorateCheckedSupplier(
                cb, PspResilient::psp);
        // retry outside: each attempt hits the circuit
        var both = Retry.decorateCheckedSupplier(
            retry(), guarded);
        for (int i = 0; i < 20; i++) {
            try { both.get(); }
            catch (CallNotPermittedException e) {
                refused++;
            }
            catch (Throwable e) { }
        }
        System.out.println("retry + circuit: PSP got "
            + calls + " calls, " + refused
            + " orders refused instantly, "
            + cb.getState());
    }
}
```

```output
retry only: PSP got 60 calls for 20 orders
retry + circuit: PSP got 10 calls, 17 orders refused instantly, OPEN
```

```notes
18 = "Só o transitório. Circuito aberto (CallNotPermittedException) não é repetido. Em produção, ligue o jitter; o demo não liga para a saída ser determinística."
47 = "Retry por fora: cada tentativa conta na janela do circuito."
59 = "OPEN responde em microssegundos: o PSP respira."
```

```kotlin name=pspResiliente.kt
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

class TempoEsgotado : Exception("timeout no PSP")
class CircuitoAberto : Exception("circuito aberto")

class Psp {
    var chamadas = 0
        private set

    fun cobrar(): Nothing {
        chamadas++           // sempre estoura o tempo
        throw TempoEsgotado()
    }
}

// 3 tentativas, so para o transitorio
suspend fun <T> comRetry(bloco: () -> T): T {
    repeat(2) {
        try {
            return bloco()
        } catch (e: TempoEsgotado) {
            delay(10)
        }
    }
    return bloco()
}

// janela de 10, 50% de falhas; sem estado half-open
class Circuito {
    private val janela = ArrayDeque<Boolean>()
    var aberto = false
        private set

    fun <T> chamar(bloco: () -> T): T {
        if (aberto) throw CircuitoAberto()
        var falhou = true
        try {
            return bloco().also { falhou = false }
        } finally {
            janela.addLast(falhou)
            if (janela.size > 10) janela.removeFirst()
            aberto = janela.size == 10 && janela.count { it } >= 5
        }
    }
}

fun main() = runBlocking {
    val sozinho = Psp()
    repeat(20) {
        try {
            comRetry { sozinho.cobrar() }
        } catch (e: TempoEsgotado) {
        }
    }
    println("so retry: PSP levou ${sozinho.chamadas}" +
        " chamadas em 20 pedidos")

    val psp = Psp()
    val circuito = Circuito()
    var recusados = 0
    // retry por fora: cada tentativa passa pelo circuito
    repeat(20) {
        try {
            comRetry { circuito.chamar { psp.cobrar() } }
        } catch (e: CircuitoAberto) {
            recusados++
        } catch (e: TempoEsgotado) {
        }
    }
    val estado = if (circuito.aberto) "OPEN" else "CLOSED"
    println("retry + circuito: PSP levou ${psp.chamadas} chamadas, " +
        "$recusados pedidos recusados na hora, $estado")
}
```

```output
so retry: PSP levou 60 chamadas em 20 pedidos
retry + circuito: PSP levou 10 chamadas, 17 pedidos recusados na hora, OPEN
```

```notes
18 = "Só o transitório. `CircuitoAberto` é outro tipo, então não repete. Em produção, ponha jitter; o demo omite para ficar determinístico."
62 = "Retry por fora: cada tentativa conta na janela do circuito."
71 = "OPEN responde sem chamar: o PSP respira."
```

```go name=psp_resiliente.go
package main

import (
	"context"
	"errors"
	"fmt"
	"time"
)

var errAberto = errors.New("circuito aberto")
var chamadas, recusados int

func psp() error {
	chamadas++ // sempre estoura o tempo
	return context.DeadlineExceeded
}

// 3 tentativas, só para o passageiro
func retentar(op func() error) (err error) {
	for tentativa := range 3 {
		if tentativa > 0 {
			time.Sleep(10 * time.Millisecond)
		}
		err = op()
		if !errors.Is(err, context.DeadlineExceeded) {
			break
		}
	}
	return err
}

// janela de 10, 50% de falhas; uma goroutine só
type disjuntor struct {
	janela    []bool
	abertoAte time.Time
}

func (d *disjuntor) aberto() bool {
	return time.Now().Before(d.abertoAte)
}

func (d *disjuntor) chamar(op func() error) error {
	if d.aberto() {
		return errAberto
	}
	err := op()
	d.janela = append(d.janela, err != nil)
	d.janela = d.janela[max(0, len(d.janela)-10):]
	falhas := 0
	for _, f := range d.janela {
		if f {
			falhas++
		}
	}
	if len(d.janela) == 10 && falhas >= 5 {
		d.abertoAte = time.Now().Add(10 * time.Second)
	}
	return err
}

func main() {
	for range 20 {
		retentar(psp)
	}
	fmt.Printf("só retry: o PSP levou %d chamadas"+
		" em 20 pedidos\n", chamadas)

	chamadas = 0
	var cb disjuntor
	// retry por fora: cada tentativa bate no circuito
	for range 20 {
		err := retentar(func() error { return cb.chamar(psp) })
		if errors.Is(err, errAberto) {
			recusados++
		}
	}
	estado := "CLOSED"
	if cb.aberto() {
		estado = "OPEN"
	}
	fmt.Printf("retry + circuito: PSP levou %d chamadas, "+
		"%d pedidos recusados na hora, %s\n",
		chamadas, recusados, estado)
}
```

```output
só retry: o PSP levou 60 chamadas em 20 pedidos
retry + circuito: PSP levou 10 chamadas, 17 pedidos recusados na hora, OPEN
```

```notes
25 = "Só o passageiro. Circuito aberto é outro erro, então não há retry. Em produção, some jitter; o exemplo omite para ser determinístico."
33 = "Um esboço à mão: sem estado half-open e sem lock."
44 = "OPEN responde sem chamar: o PSP ganha tempo para respirar."
72 = "Retry por fora: cada tentativa conta na janela do circuito."
```

```python name=psp_resiliente.py
import time
from collections import deque

chamadas = 0


class CircuitoAberto(Exception):
    pass


def psp() -> None:
    global chamadas
    chamadas += 1  # sempre estoura o tempo
    raise TimeoutError("timeout no PSP")


class Circuito:
    def __init__(self) -> None:
        self.janela: deque[bool] = deque(maxlen=10)
        self.aberto = False  # sem meio-aberto neste modelo

    def chamar(self, funcao) -> None:
        if self.aberto:
            raise CircuitoAberto()
        try:
            funcao()
        except TimeoutError:
            self.registrar(True)
            raise
        self.registrar(False)

    def registrar(self, falhou: bool) -> None:
        self.janela.append(falhou)
        cheia = len(self.janela) == self.janela.maxlen
        if cheia and sum(self.janela) * 2 >= len(self.janela):
            self.aberto = True


def com_retry(funcao) -> None:
    for tentativa in (1, 2, 3):
        try:
            return funcao()
        except TimeoutError:  # só o transitório
            if tentativa == 3:
                raise
            time.sleep(0.01)


for _ in range(20):
    try:
        com_retry(psp)
    except TimeoutError:
        pass
print(f"só retry: o PSP levou {chamadas} chamadas para 20 pedidos")

chamadas = 0
recusados = 0
circuito = Circuito()
for _ in range(20):
    try:
        com_retry(lambda: circuito.chamar(psp))
    except CircuitoAberto:
        recusados += 1
    except TimeoutError:
        pass
print(f"retry + circuito: o PSP levou {chamadas} chamadas, "
      f"{recusados} pedidos recusados na hora, "
      f"aberto={circuito.aberto}")
```

```output
só retry: o PSP levou 60 chamadas para 20 pedidos
retry + circuito: o PSP levou 10 chamadas, 17 pedidos recusados na hora, aberto=True
```

```notes
43 = "Só o transitório. `CircuitoAberto` não é um `TimeoutError`, então não é repetido. Em produção, ligue o jitter."
61 = "Retry por fora: cada tentativa conta na janela do circuito."
```

```typescript name=psp-resiliente.ts
import { setTimeout as esperar } from "node:timers/promises";

class TempoEsgotado extends Error {}
class Aberto extends Error {}
type Chamada = () => Promise<void>;

let chamadas = 0;
let recusados = 0;
const psp: Chamada = async () => {
  chamadas++; // sempre estoura o tempo
  throw new TempoEsgotado();
};

// 3 tentativas, só para o passageiro
async function retentar(op: Chamada): Promise<void> {
  for (let vez = 1; ; vez++) {
    try {
      return await op();
    } catch (err) {
      if (!(err instanceof TempoEsgotado) || vez === 3) {
        throw err;
      }
      await esperar(10);
    }
  }
}

// janela de 10, 50% de falhas; uma chamada por vez
const janela: boolean[] = [];
let abertoAte = 0;
const estaAberto = () => Date.now() < abertoAte;

async function protegida(op: Chamada): Promise<void> {
  if (estaAberto()) throw new Aberto();
  let falhou = true;
  try {
    await op();
    falhou = false;
  } finally {
    janela.push(falhou);
    if (janela.length > 10) janela.shift();
    const falhas = janela.filter(Boolean).length;
    if (janela.length === 10 && falhas >= 5) {
      abertoAte = Date.now() + 10_000;
    }
  }
}

for (let i = 0; i < 20; i++) {
  await retentar(psp).catch(() => {});
}
console.log(`só retry: o PSP levou ${chamadas} chamadas`,
  "em 20 pedidos");

chamadas = 0;
// retry por fora: cada tentativa bate no circuito
for (let i = 0; i < 20; i++) {
  await retentar(() => protegida(psp)).catch((err) => {
    if (err instanceof Aberto) recusados++;
  });
}
console.log(`retry + circuito: PSP levou ${chamadas} chamadas,`,
  `${recusados} pedidos recusados na hora,`,
  estaAberto() ? "OPEN" : "CLOSED");
```

```output
só retry: o PSP levou 60 chamadas em 20 pedidos
retry + circuito: PSP levou 10 chamadas, 17 pedidos recusados na hora, OPEN
```

```notes
20 = "Só o passageiro. Circuito aberto é outro erro, então não há retry. Em produção, some jitter; o exemplo omite para ser determinístico."
29 = "Um esboço à mão: sem estado half-open."
34 = "OPEN responde sem chamar: o PSP ganha tempo para respirar."
58 = "Retry por fora: cada tentativa conta na janela do circuito."
```

```csharp name=PspResiliente.cs
#:package Microsoft.Extensions.Http.Resilience
using Polly;
using Polly.CircuitBreaker;
using Polly.Retry;

var chamadas = 0;

ValueTask Psp(CancellationToken token)
{
    chamadas++;                  // sempre estoura o tempo
    throw new TimeoutException("PSP timeout");
}

// 3 tentativas, só para o transitório
var retry = new RetryStrategyOptions
{
    MaxRetryAttempts = 2,
    Delay = TimeSpan.FromMilliseconds(10),
    ShouldHandle = new PredicateBuilder().Handle<TimeoutException>(),
};

var sozinho = new ResiliencePipelineBuilder().AddRetry(retry).Build();
for (var i = 0; i < 20; i++)
{
    try { await sozinho.ExecuteAsync(Psp); }
    catch (TimeoutException) { }
}
Console.WriteLine($"so retry: PSP levou {chamadas} chamadas em 20 pedidos");

chamadas = 0;
var recusados = 0;
var estado = new CircuitBreakerStateProvider();
// retry por fora: cada tentativa passa pelo circuito
var ambos = new ResiliencePipelineBuilder()
    .AddRetry(retry)
    .AddCircuitBreaker(new CircuitBreakerStrategyOptions
    {
        FailureRatio = 0.5,
        MinimumThroughput = 10,
        SamplingDuration = TimeSpan.FromMinutes(5),
        BreakDuration = TimeSpan.FromSeconds(30),
        ShouldHandle = new PredicateBuilder().Handle<TimeoutException>(),
        StateProvider = estado,
    })
    .Build();
for (var i = 0; i < 20; i++)
{
    try { await ambos.ExecuteAsync(Psp); }
    catch (BrokenCircuitException) { recusados++; }
    catch (TimeoutException) { }
}
Console.WriteLine($"retry + circuito: PSP levou {chamadas} chamadas, " +
    $"{recusados} pedidos recusados na hora, {estado.CircuitState.ToString().ToUpperInvariant()}");
```

```output
so retry: PSP levou 60 chamadas em 20 pedidos
retry + circuito: PSP levou 10 chamadas, 17 pedidos recusados na hora, OPEN
```

```notes
19 = "Só o transitório. Circuito aberto (`BrokenCircuitException`) não é repetido. Em produção, ligue o `UseJitter`."
35 = "Retry primeiro, ou seja, por fora: cada tentativa passa pelo circuito."
```

# Um pod morre sob carga

- No delete, o SIGTERM e a saída dos endpoints do Service começam juntos: app que fecha na hora leva connection refused.
- Correção: preStop com sleep e depois shutdown gracioso; o terminationGracePeriodSeconds cobre os dois, senão o SIGKILL corta no meio.
- Prove: tipo de erro (refused/reset ou 5xx), horário colado ao delete, log do shutdown. Uma mudança, mesma taxa, repita.
- Morte forçada derruba o que está em andamento de qualquer jeito: retry idempotente é a base, o shutdown é otimização.

## ideia.md

```md
# A corrida do desligamento
No delete, o **SIGTERM** (Signal Terminate, Sinal de Término) e a atualização dos endpoints começam juntos: o pod pode fechar antes de o tráfego parar.
O `preStop` com um `sleep` de alguns segundos: o pod segue atendendo enquanto sai dos endpoints.
O `terminationGracePeriodSeconds` precisa cobrir o sleep mais o desligamento do Spring, ou o **SIGKILL** (Signal Kill, Sinal de Encerramento) corta.
Primeiro a evidência (tipo de erro, horário, log), depois uma mudança, repetida.
```

```notes
3 = "Imagem distroless não tem o binário `sleep`. O Kubernetes 1.30+ tem `lifecycle.preStop.sleep` nativo; confira a sua versão."
```

```kotlin name=ideia.md
# A corrida do desligamento
No delete, **SIGTERM** e a atualização dos endpoints começam juntos: o pod pode fechar antes de o tráfego parar.
`preStop` com um `sleep` de poucos segundos: o pod atende enquanto sai dos endpoints.
Ktor 3.6 no Netty: o `stop()` fecha as conexões na hora, mesmo com prazo longo. O handler continua rodando; o cliente fica sem resposta.
Desligue o hook do próprio Ktor (system property `io.ktor.server.engine.ShutdownHook=false`); no seu, espere zerar os pedidos e só então `stop()`.
Pare seus laços com `cancelAndJoin` e dê limite a toda espera: depois do grace period vem o **SIGKILL** (Signal Kill).
Evidência primeiro (tipo de erro, tempo, log); depois uma mudança, repetida.
```

```notes
3 = "Distroless não tem `sleep`. O Kubernetes 1.30+ tem o `lifecycle.preStop.sleep` nativo; confira sua versão."
5 = "Conte os pedidos com um `AtomicInteger` em volta de cada chamada."
```

```go name=ideia.go
// A corrida do desligamento
package main

// No delete, SIGTERM (Signal Terminate, Sinal de
// Término) e a saída dos endpoints começam
// juntos: o pod pode fechar cedo demais.
// O preStop com um sleep de alguns segundos: o pod segue
// atendendo enquanto sai dos endpoints.
// O terminationGracePeriodSeconds precisa cobrir o sleep
// mais o Server.Shutdown e o resto, ou o SIGKILL (Signal
// Kill, Sinal de Encerramento) corta.
// Antes a evidência (erro, hora, log);
// depois uma mudança, repetida.
// Ordem: delete; preStop de 5 s; endpoints;
// SIGTERM e Shutdown; SIGKILL só depois
// do grace period.
```

```notes
7 = "Distroless não tem `sleep`; use o `lifecycle.preStop.sleep` (Kubernetes 1.30+); confira a sua versão."
```

```python name=ideia.md
# A corrida do desligamento
No delete, o **SIGTERM** (Signal Terminate, Sinal de Término) e a atualização dos endpoints começam juntos: o pod pode fechar antes de o tráfego parar.
O `preStop` com um `sleep` de alguns segundos: o pod segue atendendo enquanto sai dos endpoints.
O `terminationGracePeriodSeconds` precisa cobrir o sleep mais o desligamento do uvicorn (`--timeout-graceful-shutdown`) e o fim do `lifespan`, ou o **SIGKILL** (Signal Kill, Sinal de Encerramento) corta.
Primeiro a evidência (tipo de erro, horário, log), depois uma mudança, repetida.
delete pod:
1. delete pod
2. preStop: sleep 5 s (continua atendendo)
3. endpoints atualizados (o kube-proxy para de mandar)
4. SIGTERM (o uvicorn termina o que está em andamento)
5. SIGKILL (só se passar do grace period)
Fechar a loja: tira a placa, espera quem está na porta, depois tranca.
```

```notes
3 = "Imagem distroless não tem o binário `sleep`. O Kubernetes 1.30+ tem `lifecycle.preStop.sleep` nativo; confira a sua versão."
```

```typescript name=ideia.md
# A corrida do desligamento
No delete, o **SIGTERM** (Signal Terminate, Sinal de Término) e a atualização dos endpoints começam juntos: o pod pode fechar antes de o tráfego parar.
O `preStop` com um `sleep` de alguns segundos: o pod segue atendendo enquanto sai dos endpoints.
O `terminationGracePeriodSeconds` precisa cobrir o sleep mais o `app.close()` e o resto do seu desligamento, ou o **SIGKILL** (Signal Kill, Sinal de Encerramento) corta.
Primeiro a evidência (tipo de erro, horário, log), depois uma mudança, repetida.
```

```notes
3 = "Imagem distroless não tem o binário `sleep`. O Kubernetes 1.30+ tem `lifecycle.preStop.sleep` nativo; confira a sua versão."
```

```csharp name=ideia.md
# A corrida do desligamento
No delete, **SIGTERM** (Signal Terminate, Sinal de Término) e a atualização dos endpoints começam juntos: o pod pode fechar antes de o tráfego parar.
`preStop` com um `sleep` de alguns segundos: o pod segue atendendo enquanto sai dos endpoints.
No SIGTERM, o Kestrel para de aceitar conexões e espera as requisições em voo, até o `HostOptions.ShutdownTimeout`, 30 s por padrão.
`terminationGracePeriodSeconds` tem que cobrir o sleep mais esse desligamento, senão o **SIGKILL** (Signal Kill, Sinal de Encerramento) corta.
Primeiro a evidência (tipo de erro, tempo, log), depois uma mudança, repetida.
```

```notes
3 = "Imagens distroless não têm o binário `sleep`. O Kubernetes 1.30+ tem o `lifecycle.preStop.sleep` nativo; confira a sua versão."
```

```panel
kind = "flow"
track = "java"
title = "delete pod"
caption = "Fechar a loja: tira a placa, espera quem está na porta, depois tranca."
steps = [
  "delete pod",
  ["preStop: sleep 5 s", "continua atendendo"],
  ["endpoints atualizados", "o kube-proxy para de mandar"],
  ["SIGTERM", "o Spring termina o que está em andamento"],
  ["SIGKILL", "só se passar do grace period"],
]
```

```panel
kind = "flow"
track = "csharp"
title = "delete pod"
caption = "Fechar a loja: tire a placa, espere quem está na porta e só então tranque."
steps = [
  "delete pod",
  ["preStop: sleep 5 s", "segue atendendo"],
  ["endpoints atualizados", "o kube-proxy para de mandar"],
  ["SIGTERM", "o Kestrel termina o que está em voo"],
  ["SIGKILL", "só depois do prazo"],
]
```

## incidente-delete.log

{{quiz:c4-incident-1}}

## InFlight.java

```java
public class InFlight {
    static void deadline(int preStop, int drain,
                         int grace) {
        boolean ok = preStop + drain <= grace;
        System.out.println("preStop " + preStop
            + " + drain " + drain + " vs grace " + grace
            + ": " + (ok ? "OK" : "SIGKILL mid-flight"));
    }

    public static void main(String[] args) {
        double rps = 100, latencyS = 0.05;
        int pods = 2;
        // Little again: requests in flight on one pod
        double inFlight = rps * latencyS / pods;
        System.out.println("in flight on the dead pod: "
            + inFlight + " -> ~2 to 3 errors");
        deadline(5, 20, 30);
        deadline(10, 30, 30);
    }
}
```

```output
in flight on the dead pod: 2.5 -> ~2 to 3 errors
preStop 5 + drain 20 vs grace 30: OK
preStop 10 + drain 30 vs grace 30: SIGKILL mid-flight
```

```notes
14 = "Antes de consertar, explique o número que o k6 contou."
```

```kotlin name=emVoo.kt
fun prazo(preStop: Int, drenagem: Int, grace: Int) {
    val cabe = preStop + drenagem <= grace
    val veredito = if (cabe) "OK" else "SIGKILL no meio"
    println("preStop $preStop + drenagem $drenagem " +
        "vs grace $grace: $veredito")
}

fun main() {
    val rps = 100.0
    val latencia = 0.05
    val pods = 2
    // Little de novo: pedidos em voo num pod
    val emVoo = rps * latencia / pods
    println("em voo no pod morto: $emVoo -> ~2 a 3 erros")
    prazo(preStop = 5, drenagem = 20, grace = 30)
    prazo(preStop = 10, drenagem = 30, grace = 30)
}
```

```output
em voo no pod morto: 2.5 -> ~2 a 3 erros
preStop 5 + drenagem 20 vs grace 30: OK
preStop 10 + drenagem 30 vs grace 30: SIGKILL no meio
```

```notes
13 = "Explique o número do k6 antes de corrigir."
```

```go name=em_voo.go
package main

import "fmt"

func prazo(preStop, dreno, graca int) {
	estado := "OK"
	if preStop+dreno > graca {
		estado = "SIGKILL no meio"
	}
	fmt.Printf("preStop %d + dreno %d vs graça %d: %s\n",
		preStop, dreno, graca, estado)
}

func main() {
	rps, latencia := 100.0, 0.05
	pods := 2.0
	// Little de novo: requisições em voo num pod
	emVoo := rps * latencia / pods
	fmt.Println("em voo no pod morto:",
		emVoo, "-> ~2 a 3 erros")
	prazo(5, 20, 30)
	prazo(10, 30, 30)
}
```

```output
em voo no pod morto: 2.5 -> ~2 a 3 erros
preStop 5 + dreno 20 vs graça 30: OK
preStop 10 + dreno 30 vs graça 30: SIGKILL no meio
```

```notes
18 = "Antes de corrigir, explique o número que o k6 contou."
```

```python name=em_voo.py
def prazo(pre_stop: int, drenagem: int, grace: int) -> None:
    ok = pre_stop + drenagem <= grace
    estado = "OK" if ok else "SIGKILL no meio"
    print(f"preStop {pre_stop} + drain {drenagem} "
          f"vs grace {grace}: {estado}")


rps, latencia_s, pods = 100, 0.05, 2
# Little de novo: pedidos em voo em um pod
em_voo = rps * latencia_s / pods
print(f"em voo no pod morto: {em_voo} -> ~2 a 3 erros")
prazo(5, 20, 30)
prazo(10, 30, 30)
```

```output
em voo no pod morto: 2.5 -> ~2 a 3 erros
preStop 5 + drain 20 vs grace 30: OK
preStop 10 + drain 30 vs grace 30: SIGKILL no meio
```

```notes
10 = "Antes de consertar, explique o número que o k6 contou."
```

```typescript name=em-voo.ts
function prazo(preStop: number, dreno: number,
  graca: number): void {
  const estado = preStop + dreno > graca
    ? "SIGKILL no meio"
    : "OK";
  console.log(`preStop ${preStop} + dreno ${dreno}`,
    `vs graça ${graca}: ${estado}`);
}

const rps = 100;
const latencia = 0.05;
const pods = 2;
// Little de novo: requisições em voo num pod
const emVoo = (rps * latencia) / pods;
console.log("em voo no pod morto:",
  emVoo, "-> ~2 a 3 erros");
prazo(5, 20, 30);
prazo(10, 30, 30);
```

```output
em voo no pod morto: 2.5 -> ~2 a 3 erros
preStop 5 + dreno 20 vs graça 30: OK
preStop 10 + dreno 30 vs graça 30: SIGKILL no meio
```

```notes
14 = "Antes de corrigir, explique o número que o k6 contou."
```

```csharp name=EmVoo.cs
using System.Globalization;

var rps = 100.0;
var latencia = 0.05;
var pods = 2;
// Little de novo: requisições em voo num pod
var emVoo = rps * latencia / pods;
Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
    $"em voo no pod morto: {emVoo} -> ~2 a 3 erros"));

Prazo(preStop: 5, drenagem: 20, carencia: 30);
Prazo(preStop: 10, drenagem: 30, carencia: 30);

static void Prazo(int preStop, int drenagem, int carencia)
{
    var estado = preStop + drenagem <= carencia ? "OK" : "SIGKILL no meio";
    Console.WriteLine($"preStop {preStop} + drenagem {drenagem} vs prazo {carencia}: {estado}");
}
```

```output
em voo no pod morto: 2.5 -> ~2 a 3 erros
preStop 5 + drenagem 20 vs prazo 30: OK
preStop 10 + drenagem 30 vs prazo 30: SIGKILL no meio
```

```notes
7 = "Antes de consertar, explique o número que o k6 contou."
```

# A história de dois minutos

- Diga que é projeto pessoal ("I built this to close a gap"), nunca produção.
- Result: números medidos com o como, o que quebrou, o que mudou. Nunca diga número que não mediu.
- O desenho fica (outbox, idempotência, probes); o atalho sai (1 broker vira 3 com min.insync.replicas 2).
- ADR sem consequência ruim = decisão não pensada.

## ideia.md

```md
# O esqueleto STAR do projeto
**S**: um pequeno sistema de cobrança, feito para fechar lacunas. **STAR** (Situation, Task, Action, Result: Situação, Tarefa, Ação, Resultado).
**T**: três propriedades: sem cobrança dupla, sem notificação perdida, deploy sem derrubar pedidos.
**A**: uma frase de arquitetura: dois serviços Spring Boot, Kafka com outbox e inbox, num Kubernetes local.
**R**: "[N] req/s, p99 [X] ms with two pods; killing a pod gave [Y] errors of [Z]; after [change], [new number]."
```

```notes
5 = "Os colchetes vêm do seu docs/diario.md, não deste exemplo."
```

```kotlin name=ideia.md
# Esqueleto STAR do projeto
**S**: um pequeno sistema de cobranças para fechar minhas lacunas. **STAR** (Situation, Task, Action, Result).
**T**: três propriedades: sem cobrança dupla, sem notificação perdida, deploy sem derrubar pedidos.
**A**: uma frase de arquitetura: dois serviços Ktor em Kotlin, Kafka, outbox, inbox, Kubernetes local.
**R**: "[N] req/s, p99 [X] ms com dois pods; matar um pod dava [Y] erros de [Z]; depois de [mudança], [novo número]."
```

```notes
5 = "Colchetes: números do seu docs/diario.md, não deste exemplo."
```

```go name=ideia.go
// O esqueleto STAR do projeto
package main

/* S: um pequeno sistema de cobrança para
fechar minhas lacunas. STAR (Situation,
Task, Action, Result).
T: três propriedades: sem cobrança dupla,
sem notificação perdida, deploy sem perdas.
A: em uma frase:
dois serviços Go, Kafka
com outbox e inbox, num Kubernetes local.
R: "[N] req/s, p99 [X] ms with two pods; killing a
pod gave [Y] errors of [Z]; after [change],
[new number]." */
```

```notes
12 = "Números do seu docs/diario.md."
```

```python name=ideia.md
# STAR do projeto
**S**: um sistema de cobrança para fechar lacunas. **STAR** (Situation, Task, Action, Result: Situação, Tarefa, Ação, Resultado).
**T**: três propriedades: sem cobrança dupla, sem notificação perdida, deploy sem quedas.
**A**: uma frase de arquitetura: dois serviços FastAPI, Kafka com outbox e inbox, num Kubernetes local.
**R**: "[N] req/s, p99 [X] ms with two pods; killing a pod gave [Y] errors of [Z]; after [change], [new number]."
```

```notes
5 = "Colchetes: do seu docs/diario.md, não daqui."
```

```typescript name=ideia.md
# O esqueleto STAR do projeto
**S**: um sistema de cobrança para fechar lacunas. **STAR** (Situation, Task, Action, Result).
**T**: três propriedades: sem cobrança dupla, sem notificação perdida, deploy sem derrubar pedidos.
**A**: uma frase de arquitetura: dois serviços Fastify, Kafka com outbox e inbox, num Kubernetes local.
**R**: "[N] req/s, p99 [X] ms with two pods; killing a pod gave [Y] errors of [Z]; after [change], [new number]."
```

```notes
5 = "Colchetes: do seu docs/diario.md, não daqui."
```

```csharp name=ideia.md
# O esqueleto STAR do projeto
**S**: um sistema pequeno de cobranças para fechar lacunas. **STAR** (Situation, Task, Action, Result).
**T**: três propriedades: sem cobrança dupla, sem notificação perdida, deploy sem derrubar pedidos.
**A**: uma frase de arquitetura: dois serviços ASP.NET Core, Kafka com outbox e inbox, Kubernetes local.
**R**: "[N] req/s, p99 [X] ms com dois pods; matar um pod deu [Y] erros de [Z]; depois de [mudança], [número novo]."
```

```notes
5 = "Colchetes: do seu docs/diario.md, não deste exemplo."
```

```panel
kind = "table"
title = "O que cada letra carrega"
header = ["Letra", "Tempo", "Leva"]
rows = [
  ["Situation", "15 s", "o domínio e as lacunas"],
  ["Task", "15 s", "as três propriedades"],
  ["Action", "~60 s", "o desenho, em frases curtas"],
  ["Result", "30 s", "números, e o que quebrou"],
]
```

## incidente-entrevista.txt

{{quiz:c5-incident-1}}

## atalhos.md

```md
# Atalho de laboratório ou desenho?
Cada decisão vai num **ADR** (Architecture Decision Record, Registro de Decisão de Arquitetura): título com número e verbo, contexto, decisão, alternativas, consequências (+ e −).
O ADR 002 da outbox tem uma consequência ruim: "at-least-once: every consumer must be idempotent".
```

```panel
kind = "table"
title = "Laboratório × produção"
header = ["Laboratório", "Produção", "Por quê"]
rows = [
  ["Kafka e Postgres por operador", "gerenciado", "outro cuida de upgrade e failover"],
  ["1 broker", "3, RF 3, min.insync.replicas 2, acks=all", "perder um broker não perde dado"],
  ["1 Postgres", "réplicas, backup testado por restore", "backup nunca restaurado é torcida"],
  ["100% dos traces", "tail-based sampling", "guarda os lentos e os com erro"],
  ["alerta por limite", "**SLO** (Service Level Objective, Objetivo de Nível de Serviço) com burn rate", "alerta no que o usuário sente"],
]
```

# Mais fundo: o que o entrevistador cava

- O retry budget limita os retries a uma fração das chamadas (ex.: no máximo 10% a mais): quando quase tudo falha, quase nada é repetido.
- Com as anotações do Resilience4j no mesmo método, o Retry fica por fora do CircuitBreaker (confira a ordem na doc da sua versão). Com o circuito aberto, decida o que o POST faz: 503 com Retry-After, ou aceitar e registrar depois pela outbox.
- O próprio teste mente se o gerador mente: port-forward fala com um pod só, k6 e cluster na mesma CPU pioram os números, e o k6 espera 60 s por padrão, bem mais que o seu prazo.

## incidente-port-forward.log

{{quiz:c6-incident-1}}

## ideia.md

```md
# O que o aprofundamento acrescenta
**Retry budget**: retries limitados a uma fração das chamadas.
A ordem dos decoradores decide o que o circuito conta: com Retry por fora, cada tentativa conta na janela.
Circuito aberto, duas respostas para o POST (tabela).
O k6 tem timeout padrão de 60 s e divide a máquina com o cluster: pode distorcer o resultado.
```

```csharp name=ideia.md
# O que o aprofundamento acrescenta
**Retry budget**: retries limitados a uma fração das chamadas.
A ordem das estratégias decide o que o circuito conta: num pipeline do Polly, a primeira adicionada é a de fora, então, com o retry adicionado primeiro, cada tentativa conta na janela.
`MaxRetryAttempts` conta só as repetições: 2 quer dizer 3 tentativas.
Circuito aberto, duas respostas para o POST (tabela).
O k6 tem timeout de 60 s por padrão e divide a máquina com o cluster: pode distorcer o resultado.
```

```notes
3 = "O `AddStandardResilienceHandler` já põe o retry dele por fora do circuit breaker."
```

```panel
kind = "table"
title = "Circuito aberto: duas respostas"
header = ["Resposta", "Troca"]
rows = [
  ["503 + Retry-After", "simples, o cliente refaz"],
  ["aceitar + outbox", "o cliente não vê o PSP, mas a cobrança fica pendente e precisa de estado"],
]
```
