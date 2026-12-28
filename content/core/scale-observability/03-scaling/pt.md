+++
title = "Escalar: vertical, horizontal e sem estado"
npc = "Despachante Conceição Carga"
hello = [
  "Pico das sete da noite. Todo mundo grita: liga mais turbina!",
  "Mas se a linha de transmissão é uma só, turbina nova só esquenta.",
]
after = "Antes de ligar mais uma turbina, confira quanto a linha aguenta."

[techniques.littles-law]
name = "Lei de Little"
desc = "Em uso ao mesmo tempo = taxa de chegada × tempo de cada uma; a vazão de uma instância se dimensiona por essa conta."

[techniques.pods-times-pool]
name = "Pods vezes pool"
desc = "A soma das instâncias × pool precisa caber no max_connections menos as reservadas; o teto do autoscaling vem do banco."

[techniques.amdahl-ceiling]
name = "Teto de Amdahl"
desc = "Com uma fração serial s, o ganho máximo é 1/s, por mais máquinas que se ponha; encolha o que todas disputam."
+++

# Onde a fila se forma

- Vertical é máquina maior: sem mexer no código, mas com teto e ponto único de falha. Horizontal são cópias iguais, e exige instância sem estado.
- Lei de Little: em uso = chegada × tempo. 800 req/s × 50 ms = 40 conexões.
- A instância entrega o menor entre CPU e pool. Mais cópias só ajudam se multiplicam a camada saturada.

## ideia.md

```md
# Mais máquinas, o mesmo gargalo
- Lanchonete: quatro chapeiros não adiantam com **um caixa só**. Olhe onde a fila se forma.
- **Vertical**: máquina maior, com mais **CPU** (Central Processing Unit, Unidade Central de Processamento) e memória. Não muda código.
- **Horizontal**: cópias iguais atrás de um balanceador. Banco, cache e fila recebem a soma de todas.
- **Lei de Little**: em uso = chegada × tempo. 800 req/s × 50 ms = 40 conexões.
- Ordem prática: aplicação na horizontal; banco na vertical, depois índice, cache e réplica. Sharding por último.
```

```notes
5 = "Cada conexão é reaproveitada 20 vezes por segundo: por isso a conta multiplica, não divide."
```

```panel
kind = "table"
title = "Vertical ou horizontal"
header = ["", "Vertical", "Horizontal"]
rows = [
  ["Custo", "cresce mais rápido que a capacidade", "linear"],
  ["Teto", "existe uma máquina maior que todas", "sem teto prático"],
  ["Falha", "ponto único", "tolera a queda de uma"],
  ["Exige", "nada", "instância sem estado"],
]
```

## Little.java

```java
import java.util.Locale;

public class Little {
    public static void main(String[] args) {
        var br = Locale.of("pt", "BR");
        double lambda = 800; // req/s
        double w = 0.050;    // s com a conexão
        System.out.printf(br, "conexões em uso: %.0f%n",
            lambda * w);

        int nucleos = 2;
        double cpuPorReq = 0.020; // 20 ms de CPU
        int pool = 10;
        double cpu = nucleos / cpuPorReq;
        double conexoes = pool / w;
        System.out.printf(br,
            "CPU da instância: %.0f req/s%n", cpu);
        System.out.printf(br,
            "pool da instância: %.0f req/s%n", conexoes);
        System.out.printf(br,
            "a instância entrega: %.0f req/s"
            + " (limite: %s)%n",
            Math.min(cpu, conexoes),
            cpu < conexoes ? "CPU" : "pool");
    }
}
```

```output
conexões em uso: 40
CPU da instância: 100 req/s
pool da instância: 200 req/s
a instância entrega: 100 req/s (limite: CPU)
```

```notes
9 = "L = λ × W: itens em andamento = taxa de chegada × tempo de cada um."
15 = "L ÷ W: um pool de 10 a 50 ms aguenta no máximo 200 req/s. A instância entrega o menor número."
```

```python name=little.py
chegada = 800  # req/s
posse = 0.050  # s segurando a conexão
print(f"conexões em uso: {chegada * posse:.0f}")

nucleos = 2  # um processo worker por núcleo
cpu_por_req = 0.020  # 20 ms de CPU
pool = 10  # conexões da instância inteira
cpu = nucleos / cpu_por_req
conexoes = pool / posse
limite = "CPU" if cpu < conexoes else "pool"
print(f"CPU da instância: {cpu:.0f} req/s")
print(f"pool da instância: {conexoes:.0f} req/s")
print(
    f"a instância entrega: {min(cpu, conexoes):.0f} req/s"
    f" (limite: {limite})"
)
```

```output
conexões em uso: 40
CPU da instância: 100 req/s
pool da instância: 200 req/s
a instância entrega: 100 req/s (limite: CPU)
```

```notes
3 = "L = λ × W: itens em andamento = taxa de chegada × tempo de cada um."
9 = "L ÷ W: um pool de 10 com 50 ms atende no máximo 200 req/s. A instância entrega o menor número."
```

```go name=little.go
package main

import "fmt"

func main() {
	lambda := 800.0 // req/s
	w := 0.050      // s com a conexão
	fmt.Printf("conexões em uso: %.0f\n", lambda*w)

	nucleos := 2.0
	cpuPorReq := 0.020 // 20 ms de CPU
	pool := 10.0
	cpu := nucleos / cpuPorReq
	conexoes := pool / w
	limite := "pool"
	if cpu < conexoes {
		limite = "CPU"
	}
	fmt.Printf("CPU da instância: %.0f req/s\n", cpu)
	fmt.Printf("pool da instância: %.0f req/s\n", conexoes)
	fmt.Printf("a instância entrega: %.0f req/s (limite: %s)\n",
		min(cpu, conexoes), limite)
}
```

```output
conexões em uso: 40
CPU da instância: 100 req/s
pool da instância: 200 req/s
a instância entrega: 100 req/s (limite: CPU)
```

```notes
8 = "L = λ × W: itens em andamento = taxa de chegada × tempo de cada um."
14 = "L ÷ W: um pool de 10 com 50 ms atende no máximo 200 req/s. A instância entrega o menor número."
```

```typescript name=little.ts
const lambda = 800; // req/s
const w = 0.050; // s com a conexão
console.log(`conexões em uso: ${(lambda * w).toFixed(0)}`);

const nucleos = 2;
const cpuPorReq = 0.020; // 20 ms de CPU
const pool = 10;
const cpu = nucleos / cpuPorReq;
const conexoes = pool / w;
console.log(`CPU da instância: ${cpu.toFixed(0)} req/s`);
console.log(`pool da instância: ${conexoes.toFixed(0)} req/s`);
const limite = cpu < conexoes ? "CPU" : "pool";
console.log(
  `a instância entrega: ${Math.min(cpu, conexoes).toFixed(0)} req/s (limite: ${limite})`,
);
```

```output
conexões em uso: 40
CPU da instância: 100 req/s
pool da instância: 200 req/s
a instância entrega: 100 req/s (limite: CPU)
```

```notes
3 = "L = λ × W: itens em andamento = taxa de chegada × tempo de cada um."
9 = "L ÷ W: um pool de 10 com 50 ms atende no máximo 200 req/s. A instância entrega o menor número."
```

```kotlin name=little.kt
import java.util.Locale

fun main() {
    val br = Locale.of("pt", "BR")
    val lambda = 800.0 // req/s
    val w = 0.050      // s com a conexão
    println("conexões em uso: %.0f".format(br, lambda * w))

    val nucleos = 2
    val cpuPorReq = 0.020 // 20 ms de CPU
    val pool = 10
    val cpu = nucleos / cpuPorReq
    val conexoes = pool / w
    println("CPU da instância: %.0f req/s".format(br, cpu))
    println("pool da instância: %.0f req/s".format(br, conexoes))
    val limite = if (cpu < conexoes) "CPU" else "pool"
    println("a instância entrega: %.0f req/s (limite: %s)"
        .format(br, minOf(cpu, conexoes), limite))
}
```

```output
conexões em uso: 40
CPU da instância: 100 req/s
pool da instância: 200 req/s
a instância entrega: 100 req/s (limite: CPU)
```

```notes
7 = "L = λ × W: itens em andamento = taxa de chegada × tempo de cada um."
13 = "L ÷ W: um pool de 10 com 50 ms atende no máximo 200 req/s. A instância entrega o menor número."
```

```cpp name=little.cpp
#include <algorithm>
#include <print>

int main() {
    double chegada = 800; // req/s
    double tempo = 0.050; // s segurando a conexao
    std::println("conexoes em uso: {:.0f}", chegada * tempo);

    int nucleos = 2;
    double cpu_por_req = 0.020; // 20 ms de CPU
    int pool = 10;
    double cpu = nucleos / cpu_por_req;
    double conexoes = pool / tempo;
    std::println("CPU da instancia: {:.0f} req/s", cpu);
    std::println("pool da instancia: {:.0f} req/s", conexoes);
    std::println("a instancia entrega: {:.0f} req/s (limite: {})", std::min(cpu, conexoes),
                 cpu < conexoes ? "CPU" : "pool");
}
```

```output
conexoes em uso: 40
CPU da instancia: 100 req/s
pool da instancia: 200 req/s
a instancia entrega: 100 req/s (limite: CPU)
```

```notes
7 = "L = λ × W: itens em andamento = taxa de chegada × tempo de cada um."
13 = "L ÷ W: um pool de 10 a 50 ms atende no máximo 200 req/s. A instância entrega o menor número."
```

```ruby name=little.rb
taxa = 800 # req/s
tempo = 0.050 # s com a conexão
puts "conexões em uso: #{(taxa * tempo).round}"

workers = 2 # processos do Puma, um por núcleo
cpu_por_req = 0.020 # 20 ms de CPU
pool = 10 # 2 workers x 5 conexões
cpu = workers / cpu_por_req
conexoes = pool / tempo
puts "CPU da instância: #{cpu.round} req/s"
puts "pool da instância: #{conexoes.round} req/s"
limite = cpu < conexoes ? "CPU" : "pool"
entrega = [cpu, conexoes].min.round
puts "a instância entrega: #{entrega} req/s (limite: #{limite})"
```

```output
conexões em uso: 40
CPU da instância: 100 req/s
pool da instância: 200 req/s
a instância entrega: 100 req/s (limite: CPU)
```

```notes
3 = "L = λ × W: itens em andamento = taxa de chegada × tempo de cada um."
9 = "L ÷ W: um pool de 10 a 50 ms aguenta no máximo 200 req/s. A instância entrega o menor número."
```

## incidente-black-friday.log

{{quiz:c1-incident-1}}

# A soma das conexões

- O pool é por instância e não sabe das outras: N instâncias × pool chegam todas ao mesmo banco.
- Do max_connections 100 do PostgreSQL, 3 são do superusuário: sobram 97. 10 × 10 já não cabem.
- Teto: (maxReplicas + pods extras do rolling update) × pool + Flyway e jobs ≤ 97. Ele sai do banco, não do cluster.
- Para caber mais: pool menor ou PgBouncer.

## ideia.md

```md
# O pool é por instância; o banco é um só
- Cada instância abre o **seu** pool no mesmo banco. Ninguém divide nada sozinho.
- `max_connections` padrão 100 no PostgreSQL, 3 do superusuário: sobram **97**.
- 10 instâncias × pool 10 = 100: da 11ª em diante a instância sobe sem conexão.
- O **HPA** (Horizontal Pod Autoscaler, Escalonador Horizontal de Pods) tem teto que sai do banco.
- Para caber mais pods: pool menor em cada um, ou um **PgBouncer** na frente, que reaproveita poucas conexões reais do banco para muitos clientes.
```

```notes
4 = "Subir o max_connections a 1000 custa memória e troca de contexto: cada conexão no PostgreSQL é um processo."
```

```panel
kind = "text"
title = "A conta no YAML"
caption = "O teto vem do banco, não do cluster."
lines = [
  "`hikari.maximum-pool-size: 5` (o padrão é 10)",
  "`hikari.connection-timeout: 2000` (o padrão é 30000)",
  "`maxReplicas: 14`: (14 + 4 do maxSurge) × 5 = 90 ≤ 97 - folga",
]
```

## PodsNoBanco.java

```java
public class PodsNoBanco {
    static void testar(int n, int pool) {
        int livres = 100 - 3; // 3 são do superusuário
        int pedidas = n * pool;
        int faltam = Math.max(0, pedidas - livres);
        System.out.println(n + " inst. x pool " + pool
            + " pedem " + pedidas + ", faltam " + faltam);
    }

    public static void main(String[] args) {
        for (int n : new int[] {8, 10, 12})
            testar(n, 10); // HikariCP padrão
        testar(12, 5);     // pool menor
    }
}
```

```output
8 inst. x pool 10 pedem 80, faltam 0
10 inst. x pool 10 pedem 100, faltam 3
12 inst. x pool 10 pedem 120, faltam 23
12 inst. x pool 5 pedem 60, faltam 0
```

```notes
3 = "A 10ª instância fica com 7 das 10 conexões do pool (faltam 3); da 11ª em diante, sem nenhuma conexão."
```

```python name=pods_no_banco.py
def testar(processos: int, por_processo: int) -> None:
    livres = 100 - 3  # 3 são do superusuário
    pedidas = processos * por_processo
    faltam = max(0, pedidas - livres)
    print(
        f"{processos} processos x {por_processo} pedem "
        f"{pedidas}, faltam {faltam}"
    )


# SQLAlchemy: pool_size=5 + max_overflow=10
for n in (6, 7, 10):
    testar(n, 5 + 10)
testar(10, 5 + 0)  # max_overflow=0
```

```output
6 processos x 15 pedem 90, faltam 0
7 processos x 15 pedem 105, faltam 8
10 processos x 15 pedem 150, faltam 53
10 processos x 5 pedem 50, faltam 0
```

```notes
12 = "Padrão: pool_size 5 mais max_overflow 10, por processo."
13 = "O 7º processo já não cabe: 105 contra 97."
```

```go name=pods_no_banco.go
package main

import "fmt"

func testar(n, pool int) {
	livres := 100 - 3 // 3 são do superusuário
	pedidas := n * pool
	faltam := max(0, pedidas-livres)
	fmt.Printf("%d inst. x pool %d pedem %d, faltam %d\n",
		n, pool, pedidas, faltam)
}

// pgxpool sem pool_max_conns: o maior entre 4 e as CPUs
func poolPadrao(cpus int) int {
	return max(4, cpus)
}

func main() {
	for _, cpus := range []int{2, 8, 16} {
		testar(12, poolPadrao(cpus))
	}
	testar(12, 5) // pool_max_conns=5
}
```

```output
12 inst. x pool 4 pedem 48, faltam 0
12 inst. x pool 8 pedem 96, faltam 0
12 inst. x pool 16 pedem 192, faltam 95
12 inst. x pool 5 pedem 60, faltam 0
```

```notes
15 = "O pool padrão do pgxpool cresce com o nó. database/sql: SetMaxOpenConns e SetMaxIdleConns são limites diferentes."
20 = "O mesmo deploy cabe ou não conforme o nó."
```

```typescript name=pods-no-banco.ts
const LIVRES = 100 - 3; // 3 são do superusuário

function testar(n: number, max = 10): void { // 10: padrão do pg
  const pedidas = n * max;
  const faltam = Math.max(0, pedidas - LIVRES);
  console.log(`${n} inst. x pool ${max} pedem ${pedidas}, faltam ${faltam}`);
}

for (const n of [8, 10, 12]) testar(n);
testar(12, 5); // pool menor: new Pool({ max: 5 })
```

```output
8 inst. x pool 10 pedem 80, faltam 0
10 inst. x pool 10 pedem 100, faltam 3
12 inst. x pool 10 pedem 120, faltam 23
12 inst. x pool 5 pedem 60, faltam 0
```

```notes
3 = "O pool do pg usa max 10 quando ninguém define."
9 = "A 10ª instância fica com 7 das 10 conexões do pool (faltam 3); da 11ª em diante, sem nenhuma conexão."
```

```kotlin name=podsNoBanco.kt
fun testar(n: Int, pool: Int) {
    val livres = 100 - 3 // 3 são do superusuário
    val pedidas = n * pool
    val faltam = (pedidas - livres).coerceAtLeast(0)
    println("$n inst. x pool $pool pedem $pedidas, faltam $faltam")
}

fun main() {
    for (n in listOf(8, 10, 12))
        testar(n, pool = 10) // HikariCP padrão
    testar(12, pool = 5)     // pool menor
}
```

```output
8 inst. x pool 10 pedem 80, faltam 0
10 inst. x pool 10 pedem 100, faltam 3
12 inst. x pool 10 pedem 120, faltam 23
12 inst. x pool 5 pedem 60, faltam 0
```

```notes
9 = "A 10ª instância fica com 7 das 10 conexões do pool (faltam 3); da 11ª em diante, sem nenhuma conexão."
```

```cpp name=pods_no_banco.cpp
#include <algorithm>
#include <print>

void testar(int n, int pool) {
    int livres = 100 - 3; // 3 sao do superusuario
    int pedidas = n * pool;
    int faltam = std::max(0, pedidas - livres);
    std::println("{} inst. x pool {} pedem {}, faltam {}", n, pool, pedidas, faltam);
}

int main() {
    // libpq nao tem pool: o tamanho e o que seu servidor abre
    for (int n : {8, 10, 12}) {
        testar(n, 10);
    }
    testar(12, 5); // pool menor
}
```

```output
8 inst. x pool 10 pedem 80, faltam 0
10 inst. x pool 10 pedem 100, faltam 3
12 inst. x pool 10 pedem 120, faltam 23
12 inst. x pool 5 pedem 60, faltam 0
```

```notes
7 = "A 10ª instância ganha 7 das 10 conexões do pool (faltam 3); da 11ª em diante, nenhuma."
```

```ruby name=pods_no_banco.rb
LIVRES = 100 - 3 # 3 são do superusuário

def testar(pods, workers, pool)
  pedidas = pods * workers * pool
  faltam = [0, pedidas - LIVRES].max
  puts "#{pods} pods x #{workers} worker#{"s" if workers > 1} x pool #{pool} " \
       "pedem #{pedidas}, faltam #{faltam}"
end

[8, 10, 12].each { testar(it, 2, 5) } # pool 5: o padrão
testar(12, 1, 5) # um worker por pod
```

```output
8 pods x 2 workers x pool 5 pedem 80, faltam 0
10 pods x 2 workers x pool 5 pedem 100, faltam 3
12 pods x 2 workers x pool 5 pedem 120, faltam 23
12 pods x 1 worker x pool 5 pedem 60, faltam 0
```

```notes
4 = "No Puma, cada worker é um processo com pool próprio: a conta multiplica pods, workers e max_connections."
11 = "Com um worker por pod, os mesmos 12 pods cabem."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-rollout.log

{{quiz:c2-incident-1}}

# Qualquer instância atende

- Sem estado: a instância não guarda entre requisições nada que outra precise. O estado mora fora.
- A HttpSession do Tomcat fica na memória. Sticky session só escolhe o destino e esconde o problema até a instância cair.
- Estado escondido derruba mais: cache local, arquivo em disco, @Scheduled, rate limit e contador em memória.
- Com Spring Session, só o que passa por setAttribute vai ao Redis.

## ideia.md

```md
# Qualquer instância atende qualquer pedido
- Garçom com bloquinho: a mesa fica presa a ele. Comanda no quadro da cozinha: qualquer garçom atende.
- **Sem estado**: a instância não guarda entre pedidos nada que outra precise.
- O estado mora fora: banco, Redis, armazenamento de objetos ou um token no cliente.
- **Sticky session** só escolhe o destino: **esconde, não resolve**.
```

```notes
4 = "No Spring, o Spring Session leva a HttpSession para o Redis. No save-mode padrão (on-set-attribute), só o que passa por setAttribute é gravado lá."
```

```panel
kind = "table"
title = "Estado escondido"
header = ["Estado", "Com N instâncias", "Onde colocar"]
rows = [
  ["cache local", "cada instância tem a sua versão", "TTL (Time To Live, Tempo de Vida) curto ou Redis"],
  ["arquivo em disco", "upload na app-2, download na app-3: 404", "S3 (Simple Storage Service, Serviço Simples de Armazenamento)"],
  ["@Scheduled", "o job roda em todas ao mesmo tempo", "lock distribuído (ShedLock)"],
  ["rate limit em memória", "100 por minuto vira 100 por instância", "contador no Redis"],
  ["contador em memória", "dois pedidos com o mesmo número", "sequência do banco ou UUID (Universally Unique Identifier, Identificador Único Universal)"],
]
```

## Carrinho.java

```java
import java.util.*;

public class Carrinho {
    static String[] app = {"app-1", "app-2", "app-3"};
    static boolean[] noAr = {true, true, true};
    static List<Map<String, List<String>>> local =
        List.of(new HashMap<>(), new HashMap<>(),
                new HashMap<>());
    static Map<String, List<String>> redis =
        new HashMap<>();
    static int proxima = 0, fixa = -1;

    // modo: 0 = memória, 1 = sticky, 2 = Redis
    static int escolher(int modo) {
        if (modo == 1 && fixa >= 0 && noAr[fixa])
            return fixa; // só escolhe o destino
        int i;
        do {
            i = proxima;
            proxima = (proxima + 1) % 3;
        } while (!noAr[i]);
        if (modo == 1) fixa = i;
        return i;
    }

    static void adicionar(int modo, String item) {
        int i = escolher(modo);
        var onde = modo == 2 ? redis : local.get(i);
        var c = onde.computeIfAbsent("SESSION=8f3a",
            k -> new ArrayList<>());
        c.add(item);
        System.out.println("POST " + item + " -> "
            + app[i] + "  carrinho: " + c);
    }

    public static void main(String[] args) {
        String[] nomes = {"em memória, round robin",
            "em memória, sticky session",
            "externa (Redis), round robin"};
        for (int modo = 0; modo < 3; modo++) {
            local.forEach(Map::clear);
            redis.clear();
            noAr = new boolean[] {true, true, true};
            proxima = 0; fixa = -1;
            System.out.println("== sessão "
                + nomes[modo]);
            adicionar(modo, "café");
            adicionar(modo, "filtro");
            adicionar(modo, "caneca");
            noAr[0] = false;
            System.out.println("   app-1 caiu");
            adicionar(modo, "moedor");
        }
    }
}
```

```output
== sessão em memória, round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [filtro]
POST caneca -> app-3  carrinho: [caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [filtro, moedor]
== sessão em memória, sticky session
POST café -> app-1  carrinho: [café]
POST filtro -> app-1  carrinho: [café, filtro]
POST caneca -> app-1  carrinho: [café, filtro, caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [moedor]
== sessão externa (Redis), round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [café, filtro]
POST caneca -> app-3  carrinho: [café, filtro, caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [café, filtro, caneca, moedor]
```

```notes
16 = "Sticky só escolhe o destino, não copia a sessão."
28 = "No modo Redis todas leem o mesmo lugar: o carrinho sobrevive à queda."
```

```python name=carrinho.py
APPS = ["app-1", "app-2", "app-3"]
SESSION = "SESSION=8f3a"


class Frota:
    def __init__(self, modo: str):
        self.modo = modo  # "memory", "sticky" ou "redis"
        self.up = [True, True, True]
        self.local: list[dict] = [{}, {}, {}]
        self.redis: dict = {}
        self.proxima = 0
        self.presa = None

    def escolher(self) -> int:
        if self.presa is not None and self.up[self.presa]:
            return self.presa  # só escolhe o destino
        while True:
            i, self.proxima = self.proxima, (self.proxima + 1) % 3
            if self.up[i]:
                break
        if self.modo == "sticky":
            self.presa = i
        return i

    def somar(self, item: str) -> None:
        i = self.escolher()
        store = self.redis if self.modo == "redis" else self.local[i]
        store[SESSION] = store.get(SESSION, ()) + (item,)
        print(f"POST {item} -> {APPS[i]}  carrinho: {list(store[SESSION])}")


for modo, title in (
    ("memory", "em memória, round robin"),
    ("sticky", "em memória, sticky session"),
    ("redis", "externa (Redis), round robin"),
):
    frota = Frota(modo)
    print(f"== sessão {title}")
    for item in ("café", "filtro", "caneca"):
        frota.somar(item)
    frota.up[0] = False
    print("   app-1 caiu")
    frota.somar("moedor")
```

```output
== sessão em memória, round robin
POST café -> app-1  carrinho: ['café']
POST filtro -> app-2  carrinho: ['filtro']
POST caneca -> app-3  carrinho: ['caneca']
   app-1 caiu
POST moedor -> app-2  carrinho: ['filtro', 'moedor']
== sessão em memória, sticky session
POST café -> app-1  carrinho: ['café']
POST filtro -> app-1  carrinho: ['café', 'filtro']
POST caneca -> app-1  carrinho: ['café', 'filtro', 'caneca']
   app-1 caiu
POST moedor -> app-2  carrinho: ['moedor']
== sessão externa (Redis), round robin
POST café -> app-1  carrinho: ['café']
POST filtro -> app-2  carrinho: ['café', 'filtro']
POST caneca -> app-3  carrinho: ['café', 'filtro', 'caneca']
   app-1 caiu
POST moedor -> app-2  carrinho: ['café', 'filtro', 'caneca', 'moedor']
```

```notes
16 = "Sticky só escolhe o destino, não copia a sessão."
27 = "No modo Redis todas leem o mesmo lugar: o carrinho sobrevive à queda."
```

```go name=carrinho.go
package main

import "fmt"

type frota struct {
	modo    string // "memoria", "sticky" ou "redis"
	noAr    [3]bool
	local   [3][]string // um carrinho por instância
	redis   []string    // um carrinho para todas
	proxima int
	fixa    int
}

func (f *frota) escolher() int {
	if f.fixa >= 0 && f.noAr[f.fixa] {
		return f.fixa // só escolhe o destino
	}
	for {
		i := f.proxima
		f.proxima = (f.proxima + 1) % 3
		if f.noAr[i] {
			if f.modo == "sticky" {
				f.fixa = i
			}
			return i
		}
	}
}

func (f *frota) adicionar(item string) {
	i := f.escolher()
	onde := &f.local[i]
	if f.modo == "redis" {
		onde = &f.redis
	}
	*onde = append(*onde, item)
	fmt.Printf("POST %s -> app-%d  carrinho: %v\n", item, i+1, *onde)
}

func main() {
	modos := [][2]string{
		{"memoria", "em memória, round robin"},
		{"sticky", "em memória, sticky session"},
		{"redis", "externa (Redis), round robin"},
	}
	for _, m := range modos {
		f := &frota{modo: m[0], noAr: [3]bool{true, true, true}, fixa: -1}
		fmt.Println("== sessão", m[1])
		for _, item := range []string{"café", "filtro", "caneca"} {
			f.adicionar(item)
		}
		f.noAr[0] = false
		fmt.Println("   app-1 caiu")
		f.adicionar("moedor")
	}
}
```

```output
== sessão em memória, round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [filtro]
POST caneca -> app-3  carrinho: [caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [filtro moedor]
== sessão em memória, sticky session
POST café -> app-1  carrinho: [café]
POST filtro -> app-1  carrinho: [café filtro]
POST caneca -> app-1  carrinho: [café filtro caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [moedor]
== sessão externa (Redis), round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [café filtro]
POST caneca -> app-3  carrinho: [café filtro caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [café filtro caneca moedor]
```

```notes
16 = "Sticky só escolhe o destino, não copia a sessão."
34 = "No modo Redis todas leem o mesmo lugar: o carrinho sobrevive à queda."
```

```typescript name=carrinho.ts
type Carrinhos = Map<string, string[]>;

const app = ["app-1", "app-2", "app-3"];
const local: Carrinhos[] = app.map(() => new Map());
const redis: Carrinhos = new Map();
let noAr = [true, true, true];
let proxima = 0;
let fixa = -1;

// modo: 0 = memória, 1 = sticky, 2 = Redis
function escolher(modo: number): number {
  if (modo === 1 && fixa >= 0 && noAr[fixa]) return fixa; // só o destino
  let i: number;
  do {
    i = proxima;
    proxima = (proxima + 1) % 3;
  } while (!noAr[i]);
  if (modo === 1) fixa = i;
  return i;
}

function adicionar(modo: number, item: string): void {
  const i = escolher(modo);
  const onde = modo === 2 ? redis : local[i]!;
  const carrinho = onde.get("SESSION=8f3a") ?? [];
  carrinho.push(item);
  onde.set("SESSION=8f3a", carrinho);
  console.log(`POST ${item} -> ${app[i]}  carrinho: [${carrinho.join(", ")}]`);
}

const nomes = [
  "em memória, round robin",
  "em memória, sticky session",
  "externa (Redis), round robin",
];
for (const [modo, nome] of nomes.entries()) {
  for (const carrinhos of [...local, redis]) carrinhos.clear();
  noAr = [true, true, true];
  proxima = 0;
  fixa = -1;
  console.log(`== sessão ${nome}`);
  adicionar(modo, "café");
  adicionar(modo, "filtro");
  adicionar(modo, "caneca");
  noAr[0] = false;
  console.log("   app-1 caiu");
  adicionar(modo, "moedor");
}
```

```output
== sessão em memória, round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [filtro]
POST caneca -> app-3  carrinho: [caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [filtro, moedor]
== sessão em memória, sticky session
POST café -> app-1  carrinho: [café]
POST filtro -> app-1  carrinho: [café, filtro]
POST caneca -> app-1  carrinho: [café, filtro, caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [moedor]
== sessão externa (Redis), round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [café, filtro]
POST caneca -> app-3  carrinho: [café, filtro, caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [café, filtro, caneca, moedor]
```

```notes
12 = "Sticky só escolhe o destino, não copia a sessão."
24 = "No modo Redis todas leem o mesmo lugar: o carrinho sobrevive à queda."
```

```kotlin name=carrinho.kt
val apps = listOf("app-1", "app-2", "app-3")
val noAr = MutableList(3) { true }
val local = List(3) { mutableMapOf<String, MutableList<String>>() }
val redis = mutableMapOf<String, MutableList<String>>()
var proxima = 0
var fixa: Int? = null

enum class Modo { MEMORIA, STICKY, REDIS }

fun escolher(modo: Modo): Int {
    // só escolhe o destino
    fixa?.takeIf { modo == Modo.STICKY && noAr[it] }
        ?.let { return it }
    var i: Int
    do {
        i = proxima
        proxima = (proxima + 1) % 3
    } while (!noAr[i])
    if (modo == Modo.STICKY) fixa = i
    return i
}

fun adicionar(modo: Modo, item: String) {
    val i = escolher(modo)
    val onde = if (modo == Modo.REDIS) redis else local[i]
    val c = onde.getOrPut("SESSION=8f3a") { mutableListOf() }
    c += item
    println("POST $item -> ${apps[i]}  carrinho: $c")
}

fun main() {
    val nomes = listOf("em memória, round robin",
        "em memória, sticky session",
        "externa (Redis), round robin")
    for (modo in Modo.entries) {
        local.forEach { it.clear() }
        redis.clear()
        noAr.fill(true)
        proxima = 0
        fixa = null
        println("== sessão ${nomes[modo.ordinal]}")
        adicionar(modo, "café")
        adicionar(modo, "filtro")
        adicionar(modo, "caneca")
        noAr[0] = false
        println("   app-1 caiu")
        adicionar(modo, "moedor")
    }
}
```

```output
== sessão em memória, round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [filtro]
POST caneca -> app-3  carrinho: [caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [filtro, moedor]
== sessão em memória, sticky session
POST café -> app-1  carrinho: [café]
POST filtro -> app-1  carrinho: [café, filtro]
POST caneca -> app-1  carrinho: [café, filtro, caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [moedor]
== sessão externa (Redis), round robin
POST café -> app-1  carrinho: [café]
POST filtro -> app-2  carrinho: [café, filtro]
POST caneca -> app-3  carrinho: [café, filtro, caneca]
   app-1 caiu
POST moedor -> app-2  carrinho: [café, filtro, caneca, moedor]
```

```notes
13 = "Sticky só escolhe o destino, não copia a sessão."
25 = "No modo Redis todas leem o mesmo lugar: o carrinho sobrevive à queda."
```

```cpp name=carrinho.cpp
#include <array>
#include <cstddef>
#include <optional>
#include <print>
#include <string>
#include <vector>

struct Grupo {
    std::string modo; // "memoria", "sticky" ou "redis"
    std::array<bool, 3> ativa{true, true, true};
    std::array<std::vector<std::string>, 3> local{}; // um carrinho por instancia
    std::vector<std::string> redis{};                // um carrinho para todas
    std::size_t proxima = 0;
    std::optional<std::size_t> fixada{};

    std::size_t escolher() {
        if (fixada && ativa[*fixada]) {
            return *fixada; // so escolhe o destino
        }
        while (true) {
            std::size_t i = proxima;
            proxima = (proxima + 1) % 3;
            if (ativa[i]) {
                if (modo == "sticky") {
                    fixada = i;
                }
                return i;
            }
        }
    }

    void adicionar(const std::string& item) {
        std::size_t i = escolher();
        auto& carrinho = modo == "redis" ? redis : local[i];
        carrinho.push_back(item);
        std::println("POST {} -> app-{}  carrinho: {}", item, i + 1, carrinho);
    }
};

int main() {
    const std::array<std::array<std::string, 2>, 3> modos{{
        {"memoria", "em memoria, round robin"},
        {"sticky", "em memoria, sticky session"},
        {"redis", "externa (Redis), round robin"},
    }};
    for (const auto& [modo, titulo] : modos) {
        Grupo grupo{.modo = modo};
        std::println("== sessao {}", titulo);
        for (const auto& item : {"cafe", "filtro", "caneca"}) {
            grupo.adicionar(item);
        }
        grupo.ativa[0] = false;
        std::println("   app-1 caiu");
        grupo.adicionar("moedor");
    }
}
```

```output
== sessao em memoria, round robin
POST cafe -> app-1  carrinho: ["cafe"]
POST filtro -> app-2  carrinho: ["filtro"]
POST caneca -> app-3  carrinho: ["caneca"]
   app-1 caiu
POST moedor -> app-2  carrinho: ["filtro", "moedor"]
== sessao em memoria, sticky session
POST cafe -> app-1  carrinho: ["cafe"]
POST filtro -> app-1  carrinho: ["cafe", "filtro"]
POST caneca -> app-1  carrinho: ["cafe", "filtro", "caneca"]
   app-1 caiu
POST moedor -> app-2  carrinho: ["moedor"]
== sessao externa (Redis), round robin
POST cafe -> app-1  carrinho: ["cafe"]
POST filtro -> app-2  carrinho: ["cafe", "filtro"]
POST caneca -> app-3  carrinho: ["cafe", "filtro", "caneca"]
   app-1 caiu
POST moedor -> app-2  carrinho: ["cafe", "filtro", "caneca", "moedor"]
```

```notes
18 = "O sticky só escolhe o destino, não copia a sessão."
34 = "No modo Redis todas leem do mesmo lugar: o carrinho sobrevive à queda."
```

```ruby name=carrinho.rb
class Balanceador
  APPS = %w[app-1 app-2 app-3].freeze

  def initialize(modo)
    @modo = modo # :memoria, :sticky ou :redis
    @local = Array.new(3) { {} }
    @redis = {}
    @no_ar = [true, true, true]
    @proxima = 0
    @fixa = nil
  end

  def adicionar(item)
    i = escolher
    onde = @modo == :redis ? @redis : @local[i]
    carrinho = onde["sessao:8f3a"] ||= []
    carrinho << item
    puts "POST #{item} -> #{APPS[i]}  carrinho: #{carrinho.join(", ")}"
  end

  def derrubar(indice)
    @no_ar[indice] = false
    puts "   #{APPS[indice]} caiu"
  end

  private

  def escolher
    # sticky só escolhe o destino
    return @fixa if @modo == :sticky && @fixa && @no_ar[@fixa]

    i = @proxima
    i = (i + 1) % 3 until @no_ar[i]
    @proxima = (i + 1) % 3
    @fixa = i if @modo == :sticky
    i
  end
end

{ memoria: "em memória, round robin",
  sticky: "em memória, sticky session",
  redis: "externa (Redis), round robin" }.each do |modo, nome|
  puts "== sessão #{nome}"
  balanceador = Balanceador.new(modo)
  %w[café filtro caneca].each { balanceador.adicionar(it) }
  balanceador.derrubar(0)
  balanceador.adicionar("moedor")
end
```

```output
== sessão em memória, round robin
POST café -> app-1  carrinho: café
POST filtro -> app-2  carrinho: filtro
POST caneca -> app-3  carrinho: caneca
   app-1 caiu
POST moedor -> app-2  carrinho: filtro, moedor
== sessão em memória, sticky session
POST café -> app-1  carrinho: café
POST filtro -> app-1  carrinho: café, filtro
POST caneca -> app-1  carrinho: café, filtro, caneca
   app-1 caiu
POST moedor -> app-2  carrinho: moedor
== sessão externa (Redis), round robin
POST café -> app-1  carrinho: café
POST filtro -> app-2  carrinho: café, filtro
POST caneca -> app-3  carrinho: café, filtro, caneca
   app-1 caiu
POST moedor -> app-2  carrinho: café, filtro, caneca, moedor
```

```notes
30 = "Sticky só escolhe o destino, não copia a sessão."
15 = "No modo Redis todas leem o mesmo lugar: o carrinho sobrevive à queda."
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-upload.log

{{quiz:c3-incident-1}}

# A parte que não escala

- Amdahl: com fração paralela p, o ganho é 1 / ((1 - p) + p / N). O teto é 1 / (1 - p): 5% serial nunca passa de 20x.
- A parte serial é o que todas as instâncias disputam: uma linha quente, um lock global, um único primário de escrita.
- Para escalar mais, encolho a parte serial: particiono, enfileiro, leio de réplica e de cache.

## ideia.md

```md
# O elevador único
- Mudança com 10 amigos: carregar caixas fica 10x mais rápido. Mas só há um elevador.
- **Lei de Amdahl**: com fração paralela p, o ganho com N máquinas é 1 / ((1 - p) + p / N).
- Com N infinito, o teto é 1 / (1 - p): **5% serial nunca passa de 20x**.
- A parte serial é o que todas disputam: uma linha quente, um lock global, um único primário de escrita, um único consumidor de fila.
- Para escalar mais, **encolha a parte serial**.
```

```notes
3 = "A Lei Universal de Escalabilidade, de Gunther, soma o custo de coordenar: a curva pode descer."
```

```panel
kind = "bars"
title = "Ganho com 95% paralelo"
caption = "Teto: 20x."
unit = "x"
items = [
  { label = "N=2", value = 1.9, color = "ok", text = "1,90x" },
  { label = "N=4", value = 3.48, color = "ok", text = "3,48x" },
  { label = "N=8", value = 5.93, color = "ok", text = "5,93x" },
  { label = "N=16", value = 9.14, color = "acento", text = "9,14x" },
  { label = "N=64", value = 15.42, color = "acento", text = "15,42x" },
  { label = "N=1024", value = 19.64, color = "erro", text = "19,64x" },
]
```

## Amdahl.java

```java
import java.util.Locale;

public class Amdahl {
    public static void main(String[] args) {
        var br = Locale.of("pt", "BR");
        double p = 0.95; // 95% paraleliza, 5% é serial
        for (int n : new int[] {16, 1024})
            System.out.printf(br, "N=%d: %.2fx%n", n,
                1 / ((1 - p) + p / n));
        System.out.printf(br, "teto: %.0fx%n",
            1 / (1 - p));
    }
}
```

```output
N=16: 9,14x
N=1024: 19,64x
teto: 20x
```

```notes
10 = "64 vezes mais máquinas que 16 rendem só o dobro: a parte serial manda."
```

```python name=amdahl.py
p = 0.95  # 95% paraleliza, 5% é serial
for n in (16, 1024):
    ganho = 1 / ((1 - p) + p / n)
    print(f"N={n}: {ganho:.2f}x")
print(f"teto: {1 / (1 - p):.0f}x")
```

```output
N=16: 9.14x
N=1024: 19.64x
teto: 20x
```

```notes
2 = "64 vezes mais máquinas que 16 rendem só o dobro: a parte serial manda."
```

```go name=amdahl.go
package main

import "fmt"

func main() {
	p := 0.95 // 95% paraleliza, 5% é serial
	for _, n := range []float64{16, 1024} {
		ganho := 1 / ((1 - p) + p/n)
		fmt.Printf("N=%.0f: %.2fx\n", n, ganho)
	}
	fmt.Printf("teto: %.0fx\n", 1/(1-p))
}
```

```output
N=16: 9.14x
N=1024: 19.64x
teto: 20x
```

```notes
8 = "64 vezes mais máquinas que 16 rendem só o dobro: a parte serial manda."
```

```typescript name=amdahl.ts
const p = 0.95; // 95% paraleliza, 5% é serial

for (const n of [16, 1024]) {
  const ganho = 1 / ((1 - p) + p / n);
  console.log(`N=${n}: ${ganho.toFixed(2)}x`);
}
console.log(`teto: ${(1 / (1 - p)).toFixed(0)}x`);
```

```output
N=16: 9.14x
N=1024: 19.64x
teto: 20x
```

```notes
3 = "64 vezes mais máquinas que 16 rendem só o dobro: a parte serial manda."
```

```kotlin name=amdahl.kt
import java.util.Locale

fun main() {
    val br = Locale.of("pt", "BR")
    val p = 0.95 // 95% paraleliza, 5% é serial
    for (n in listOf(16, 1024))
        println("N=%d: %.2fx".format(br, n, 1 / ((1 - p) + p / n)))
    println("teto: %.0fx".format(br, 1 / (1 - p)))
}
```

```output
N=16: 9,14x
N=1024: 19,64x
teto: 20x
```

```notes
6 = "64 vezes mais máquinas que 16 rendem só o dobro: a parte serial manda."
```

```cpp name=amdahl.cpp
#include <print>

int main() {
    double p = 0.95; // 95% paraleliza, 5% e serial
    for (int n : {16, 1024}) {
        double ganho = 1 / ((1 - p) + p / n);
        std::println("N={}: {:.2f}x", n, ganho);
    }
    std::println("teto: {:.0f}x", 1 / (1 - p));
}
```

```output
N=16: 9.14x
N=1024: 19.64x
teto: 20x
```

```notes
6 = "64 vezes mais máquinas que 16 rendem só o dobro: a parte serial manda."
```

```ruby name=amdahl.rb
p = 0.95 # 95% paraleliza, 5% é serial

[16, 1024].each do |n|
  ganho = 1 / ((1 - p) + (p / n))
  puts "N=#{n}: #{format("%.2f", ganho).tr(".", ",")}x"
end
puts "teto: #{(1 / (1 - p)).round}x"
```

```output
N=16: 9,14x
N=1024: 19,64x
teto: 20x
```

```notes
3 = "64 vezes mais máquinas que 16 rendem só o dobro: a parte serial manda."
```

## incidente-linha-quente.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- O HPA decide em segundos, mas o pod novo só ajuda depois de um minuto ou mais: folga ou uma métrica que sobe antes da CPU.
- Flapping se para no behavior: janela de estabilização e policies no scale-down.
- Consumidor Kafka escala pelo lag; maxReplicas acima das partições cria consumidores parados.
- PgBouncer em modo transaction quebra o prepared statement nomeado do PgJDBC.

## sinais.md

```md
# Os sinais do autoscaling
- O pod novo ajuda só depois de agendar, baixar a imagem, subir a **JVM** (Java Virtual Machine, Máquina Virtual Java), passar no readiness e aquecer o **JIT** (Just-In-Time, Bem na Hora): um minuto ou mais. Nesse tempo, os antigos seguram sozinhos: por isso se deixa folga, com `minReplicas` maior ou alvo de CPU mais baixo.
- **Flapping**: tira pod, põe pod. A janela de estabilização do `scaleDown` (300 s) e as policies seguram. O scale-up segue rápido.
- Consumidor Kafka escala pelo **lag**, não pela CPU, com o **KEDA** (Kubernetes Event-driven Autoscaling, Escalonamento do Kubernetes por Eventos).
- `maxReplicas` acima do número de partições cria consumidores parados.
```

```notes
2 = "A CPU da subida entra na média e pede mais pods. O JEP (JDK Enhancement Proposal, Proposta de Melhoria do JDK) 483, no Java 24, encurta a subida."
```

```panel
kind = "text"
title = "O behavior do HPA"
caption = "Sobe na hora, desce devagar."
lines = [
  "`scaleDown.stabilizationWindowSeconds: 300`",
  "`scaleDown.policies: 1 pod por 60 s`",
  "`scaleUp.stabilizationWindowSeconds: 0`",
]
```

## incidente-hpa.log

{{quiz:c5-incident-1}}

## incidente-pgbouncer.log

{{quiz:c5-incident-2}}
