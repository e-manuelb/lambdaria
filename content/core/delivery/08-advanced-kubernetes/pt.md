+++
title = "Kubernetes além do básico"
npc = "Dona Grua"
hello = [
  "Troco contêiner com o navio atracado, sem parar o cais.",
  "Só solto o velho quando o novo está firme no gancho.",
]
after = "Novo firme primeiro, velho sai devagar. E ninguém apaga a luz com gente no convés."

[techniques.readiness-rollout]
name = "Readiness no rollout"
desc = "Com readiness probe, o pod só entra no Service e conta como disponível quando a aplicação subiu, e o antigo só sai depois."

[techniques.cpu-request]
name = "HPA mede pelo request"
desc = "A utilização de CPU do HPA é o uso dividido pelo request; sem requests.cpu, o HPA não age."

[techniques.prestop-sleep]
name = "preStop antes do SIGTERM"
desc = "Um preStop sleep de alguns segundos deixa o pod sair dos endpoints antes de a aplicação parar de aceitar conexões."
+++

# Trocar a versão sem derrubar ninguém

- O rolling update vive entre maxSurge (pods a mais, arredonda para cima) e maxUnavailable (pods a menos, para baixo).
- Pronto é quem passou na readiness: sem ela, o pod entra no Service com o Spring ainda subindo.
- A liveness reinicia e olha só o processo, nunca o banco. A startup segura as duas enquanto a JVM sobe.

## ideia.md

```md
# Trocar sem derrubar
- No **rolling update**, o Deployment sobe pods novos e tira os velhos dentro de dois números.
- **maxSurge**: quantos pods a mais. Arredonda para cima.
- **maxUnavailable**: quantos a menos. Arredonda para baixo.
- "Pronto" é quem passou na **readiness**. Só pod pronto conta como disponível. Sem readiness probe, basta o contêiner iniciar.
- A **liveness** reinicia o travado. A **startup** segura as duas enquanto a **JVM** (Java Virtual Machine, Máquina Virtual Java) sobe.
```

```notes
2 = "O Kubernetes não volta sozinho para a versão anterior: o `kubectl rollout undo` é você ou o pipeline quem roda."
5 = "O Spring Boot liga sozinho os grupos liveness e readiness quando detecta que roda no Kubernetes."
```

```ruby name=ideia.md
# Trocar sem derrubar
- No **rolling update**, o Deployment sobe pods novos e tira os velhos dentro de dois números.
- **maxSurge**: quantos pods a mais. Arredonda para cima.
- **maxUnavailable**: quantos a menos. Arredonda para baixo.
- "Pronto" é quem passou na **readiness**. Só pod pronto conta como disponível. Sem readiness probe, basta o contêiner iniciar.
- A **liveness** reinicia o travado. A **startup** segura as duas enquanto o Rails sobe.
```

```notes
2 = "O Kubernetes não volta sozinho para a versão anterior: o `kubectl rollout undo` é você ou o pipeline quem roda."
5 = "O Rails traz a rota de saúde `/up`. Aponte cada probe para uma rota que responda à pergunta daquela probe."
```

```panel
kind = "table"
title = "As três probes"
header = ["Probe", "Pergunta", "Se falhar", "No Spring Boot"]
rows = [
  ["startup", "Já subiu?", "reinicia, após o limite de tentativas", "caminho da liveness, com mais paciência"],
  ["readiness", "Pode receber tráfego?", "sai do Service, sem reiniciar", "`/actuator/health/readiness`"],
  ["liveness", "Está travado?", "reinicia o contêiner", "`/actuator/health/liveness`, sem checar o banco"],
]
```

## Rollout.java

```java
public class Rollout {
    // maxSurge arredonda para cima;
    // maxUnavailable arredonda para baixo
    static void limites(int replicas,
                        int surgePct, int indispPct) {
        int surge = (int) Math.ceil(
            replicas * surgePct / 100.0);
        int indisp = (int) Math.floor(
            replicas * indispPct / 100.0);
        System.out.printf(
            "%2d réplicas (%d%%/%d%%): até %2d pods,"
            + " no mínimo %2d prontos%n",
            replicas, surgePct, indispPct,
            replicas + surge, replicas - indisp);
    }

    public static void main(String[] args) {
        limites(4, 25, 25);  // o padrão
        limites(10, 25, 25); // 2,5 vira 3 e 2
        limites(3, 25, 25);  // 0,75 vira 1 e 0
        limites(4, 50, 0);   // nunca abaixo de 4
    }
}
```

```output
 4 réplicas (25%/25%): até  5 pods, no mínimo  3 prontos
10 réplicas (25%/25%): até 13 pods, no mínimo  8 prontos
 3 réplicas (25%/25%): até  4 pods, no mínimo  3 prontos
 4 réplicas (50%/0%): até  6 pods, no mínimo  4 prontos
```

```notes
20 = "0,75 vira 1 de surge e 0 de indisponível: com 3 réplicas, o padrão nunca baixa de 3 prontos."
21 = "maxUnavailable 0 custa pods extras, mas nunca perde capacidade."
```

```python name=rollout.py
import math


def limites(replicas: int,
            surge_pct: int, indisp_pct: int) -> None:
    surge = math.ceil(replicas * surge_pct / 100)
    indisp = math.floor(replicas * indisp_pct / 100)
    print(f"{replicas:2d} réplicas "
          f"({surge_pct}%/{indisp_pct}%): "
          f"até {replicas + surge:2d} pods, "
          f"no mínimo {replicas - indisp:2d} prontos")


limites(4, 25, 25)  # o padrão
limites(10, 25, 25)  # 2,5 vira 3 e 2
limites(3, 25, 25)  # 0,75 vira 1 e 0
limites(4, 50, 0)  # nunca abaixo de 4
```

```output
 4 réplicas (25%/25%): até  5 pods, no mínimo  3 prontos
10 réplicas (25%/25%): até 13 pods, no mínimo  8 prontos
 3 réplicas (25%/25%): até  4 pods, no mínimo  3 prontos
 4 réplicas (50%/0%): até  6 pods, no mínimo  4 prontos
```

```notes
16 = "0,75 vira 1 de surge e 0 de indisponível: com 3 réplicas, o padrão nunca baixa de 3 prontos."
17 = "maxUnavailable 0 custa pods extras, mas nunca perde capacidade."
```

```go name=rollout.go
package main

import (
	"fmt"
	"math"
)

// maxSurge arredonda para cima;
// maxUnavailable arredonda para baixo
func limites(replicas, surgePct, indispPct int) {
	surge := int(math.Ceil(
		float64(replicas*surgePct) / 100))
	indisp := int(math.Floor(
		float64(replicas*indispPct) / 100))
	fmt.Printf(
		"%2d réplicas (%d%%/%d%%): até %2d pods,"+
			" no mínimo %2d prontos\n",
		replicas, surgePct, indispPct,
		replicas+surge, replicas-indisp)
}

func main() {
	limites(4, 25, 25)  // o padrão
	limites(10, 25, 25) // 2,5 vira 3 e 2
	limites(3, 25, 25)  // 0,75 vira 1 e 0
	limites(4, 50, 0)   // nunca abaixo de 4
}
```

```output
 4 réplicas (25%/25%): até  5 pods, no mínimo  3 prontos
10 réplicas (25%/25%): até 13 pods, no mínimo  8 prontos
 3 réplicas (25%/25%): até  4 pods, no mínimo  3 prontos
 4 réplicas (50%/0%): até  6 pods, no mínimo  4 prontos
```

```notes
25 = "0,75 vira 1 de surge e 0 de indisponível: com 3 réplicas, o padrão nunca baixa de 3 prontos."
26 = "maxUnavailable 0 custa pods extras, mas nunca perde capacidade."
```

```typescript name=rollout.ts
// maxSurge arredonda para cima;
// maxUnavailable arredonda para baixo
function limites(replicas: number,
                 surgePct: number, indispPct: number): void {
  const surge = Math.ceil(replicas * surgePct / 100);
  const indisp = Math.floor(replicas * indispPct / 100);
  console.log(`${String(replicas).padStart(2)} réplicas ` +
    `(${surgePct}%/${indispPct}%): ` +
    `até ${String(replicas + surge).padStart(2)} pods, ` +
    `no mínimo ${String(replicas - indisp).padStart(2)} ` +
    "prontos");
}

limites(4, 25, 25); // o padrão
limites(10, 25, 25); // 2,5 vira 3 e 2
limites(3, 25, 25); // 0,75 vira 1 e 0
limites(4, 50, 0); // nunca abaixo de 4
```

```output
 4 réplicas (25%/25%): até  5 pods, no mínimo  3 prontos
10 réplicas (25%/25%): até 13 pods, no mínimo  8 prontos
 3 réplicas (25%/25%): até  4 pods, no mínimo  3 prontos
 4 réplicas (50%/0%): até  6 pods, no mínimo  4 prontos
```

```notes
16 = "Com 3 réplicas, 0,75 arredonda para 1 pod a mais e para 0 indisponíveis: o padrão mantém os 3 prontos."
17 = "maxUnavailable 0 paga com pods a mais e nunca abre mão de capacidade."
```

```kotlin name=rollout.kt
import kotlin.math.ceil
import kotlin.math.floor

// maxSurge arredonda para cima;
// maxUnavailable arredonda para baixo
fun limites(replicas: Int, surgePct: Int, indispPct: Int) {
    val surge = ceil(replicas * surgePct / 100.0).toInt()
    val indisp = floor(replicas * indispPct / 100.0).toInt()
    println(("%2d réplicas (%d%%/%d%%): até %2d pods," +
        " no mínimo %2d prontos").format(
        replicas, surgePct, indispPct,
        replicas + surge, replicas - indisp))
}

fun main() {
    limites(4, 25, 25)  // o padrão
    limites(10, 25, 25) // 2,5 vira 3 e 2
    limites(3, 25, 25)  // 0,75 vira 1 e 0
    limites(4, 50, 0)   // nunca abaixo de 4
}
```

```output
 4 réplicas (25%/25%): até  5 pods, no mínimo  3 prontos
10 réplicas (25%/25%): até 13 pods, no mínimo  8 prontos
 3 réplicas (25%/25%): até  4 pods, no mínimo  3 prontos
 4 réplicas (50%/0%): até  6 pods, no mínimo  4 prontos
```

```notes
18 = "0,75 vira 1 de surge e 0 de indisponível: com 3 réplicas, o padrão nunca baixa de 3 prontos."
19 = "maxUnavailable 0 custa pods extras, mas nunca perde capacidade."
```

```ruby name=rollout.rb
# maxSurge arredonda para cima;
# maxUnavailable arredonda para baixo
def limites(replicas, surge_pct, indisp_pct)
  surge = (replicas * surge_pct).fdiv(100).ceil
  indisp = (replicas * indisp_pct).fdiv(100).floor
  printf("%2d réplicas (%d%%/%d%%): até %2d pods, " \
         "no mínimo %2d prontos\n",
         replicas, surge_pct, indisp_pct,
         replicas + surge, replicas - indisp)
end

limites(4, 25, 25)  # o padrão
limites(10, 25, 25) # 2,5 vira 3 e 2
limites(3, 25, 25)  # 0,75 vira 1 e 0
limites(4, 50, 0)   # nunca abaixo de 4
```

```output
 4 réplicas (25%/25%): até  5 pods, no mínimo  3 prontos
10 réplicas (25%/25%): até 13 pods, no mínimo  8 prontos
 3 réplicas (25%/25%): até  4 pods, no mínimo  3 prontos
 4 réplicas (50%/0%): até  6 pods, no mínimo  4 prontos
```

```notes
14 = "0,75 vira 1 de surge e 0 de indisponível: com 3 réplicas, o padrão nunca baixa de 3 prontos."
15 = "maxUnavailable 0 custa pods extras, mas nunca perde capacidade."
```

```csharp name=Rollout.cs
Limites(4, 25, 25);  // o padrão
Limites(10, 25, 25); // 2,5 vira 3 e 2
Limites(3, 25, 25);  // 0,75 vira 1 e 0
Limites(4, 50, 0);   // nunca abaixo de 4

// maxSurge arredonda para cima;
// maxUnavailable arredonda para baixo
static void Limites(int replicas, int pctExtra, int pctFora)
{
    var extra = (int)Math.Ceiling(replicas * pctExtra / 100.0);
    var fora = (int)Math.Floor(replicas * pctFora / 100.0);
    Console.WriteLine(
        $"{replicas,2} réplicas ({pctExtra}%/{pctFora}%): "
        + $"até {replicas + extra,2} pods, "
        + $"no mínimo {replicas - fora,2} prontos");
}
```

```output
 4 réplicas (25%/25%): até  5 pods, no mínimo  3 prontos
10 réplicas (25%/25%): até 13 pods, no mínimo  8 prontos
 3 réplicas (25%/25%): até  4 pods, no mínimo  3 prontos
 4 réplicas (50%/0%): até  6 pods, no mínimo  4 prontos
```

```notes
3 = "0,75 vira 1 de surge e 0 de indisponível: com 3 réplicas, o padrão nunca baixa de 3 prontos."
4 = "maxUnavailable 0 custa pods extras, mas nunca perde capacidade."
```

```cpp name=rollout.cpp
#include <cmath>
#include <print>

// maxSurge arredonda para cima;
// maxUnavailable arredonda para baixo
void limites(int replicas, int excesso_pct, int indisponiveis_pct) {
    int extra = static_cast<int>(std::ceil(replicas * excesso_pct / 100.0));
    int fora = static_cast<int>(std::floor(replicas * indisponiveis_pct / 100.0));
    std::print("{:2} replicas ({}%/{}%): ", replicas, excesso_pct, indisponiveis_pct);
    std::println("ate {:2} pods, no minimo {:2} prontos", replicas + extra, replicas - fora);
}

int main() {
    limites(4, 25, 25);  // o padrao
    limites(10, 25, 25); // 2,5 vira 3 e 2
    limites(3, 25, 25);  // 0,75 vira 1 e 0
    limites(4, 50, 0);   // nunca abaixo de 4
}
```

```output
 4 replicas (25%/25%): ate  5 pods, no minimo  3 prontos
10 replicas (25%/25%): ate 13 pods, no minimo  8 prontos
 3 replicas (25%/25%): ate  4 pods, no minimo  3 prontos
 4 replicas (50%/0%): ate  6 pods, no minimo  4 prontos
```

```notes
16 = "0,75 vira 1 de surge e 0 de indisponível: com 3 réplicas, o padrão nunca baixa de 3 prontos."
17 = "maxUnavailable 0 custa pods extras, mas nunca perde capacidade."
```

## incidente-liveness.log

{{quiz:c1-incident-1}}

# Desligar sem perder requisição

- Ao sair, o pod deixa os endpoints e recebe SIGTERM ao mesmo tempo. Se a aplicação fecha antes de os proxies saberem, as requisições viram 502.
- Ordem segura: preStop sleep de uns 5 s, depois shutdown gracioso, tudo dentro do terminationGracePeriodSeconds. O que sobra leva SIGKILL.
- Zero downtime também pede schema compatível, porque as duas versões atendem juntas no rollout.

## ideia.md

```md
# A ordem certa do desligamento
- Ao sair, o pod deixa os **endpoints** do Service e recebe **SIGTERM** (Signal Terminate, Sinal de Término), ao mesmo tempo. Os proxies demoram a saber.
- Um **preStop** com sleep de 5 s segura o SIGTERM nesse intervalo.
- Depois, com `server.shutdown=graceful`, o Spring recusa pedidos novos e termina os em andamento.
- Tudo cabe no **terminationGracePeriodSeconds** (30 s). O que sobrar leva **SIGKILL** (signal kill, sinal de matar).
- As duas versões convivem no rollout: o schema do banco precisa ser compatível.
```

```notes
2 = "O SIGTERM só chega à JVM se o ENTRYPOINT do contêiner estiver em forma exec. Veja Contêineres e 12 fatores."
3 = "A ação nativa `sleep` é beta e ligada desde o Kubernetes 1.30, e estável no 1.34."
```

```ruby name=ideia.md
# A ordem certa do desligamento
- Ao sair, o pod deixa os **endpoints** do Service e recebe **SIGTERM** (Signal Terminate, Sinal de Término), ao mesmo tempo. Os proxies demoram a saber.
- Um **preStop** com sleep de 5 s segura o SIGTERM nesse intervalo.
- Depois, no SIGTERM, o **Puma** para de aceitar conexões e termina os pedidos em andamento. O `force_shutdown_after` limita essa espera.
- Tudo cabe no **terminationGracePeriodSeconds** (30 s). O que sobrar leva **SIGKILL** (signal kill, sinal de matar).
- As duas versões convivem no rollout: o schema do banco precisa ser compatível.
```

```notes
2 = "O SIGTERM só chega ao Puma se o ENTRYPOINT do contêiner estiver em forma exec. Veja Contêineres e 12 fatores."
3 = "A ação nativa `sleep` é beta e ligada desde o Kubernetes 1.30, e estável no 1.34."
```

```panel
kind = "flow"
title = "A linha do tempo"
caption = "Fechar a loja: vira a placa, atende quem já está dentro, apaga a luz."
steps = [
  "t = 0",
  "0 a 5 s",
  "5 s",
  "30 s",
]
```

## incidente-502.log

{{quiz:c2-incident-1}}

## pedidos.yaml

```yaml
# trecho do Deployment: o pod
spec:
  terminationGracePeriodSeconds: 30
  containers:
    - name: pedidos
      lifecycle:
        preStop:
          sleep:
            seconds: 5
---
# application.yml: o Spring Boot
server:
  shutdown: graceful   # padrão desde o Boot 3.4
spring:
  lifecycle:
    timeout-per-shutdown-phase: 20s
```

```notes
1 = "YAML (YAML Ain't Markup Language, YAML não é uma Linguagem de Marcação) é o formato dos manifestos do Kubernetes."
16 = "5 s de preStop + 20 s de shutdown cabem nos 30 s do pod."
```

```python name=servidor.py
# pod: grace 30 s, preStop sleep 5 s
import uvicorn

uvicorn.run("pedidos:app", host="0.0.0.0", port=8000,
            timeout_graceful_shutdown=20)
```

```notes
4 = "No SIGTERM, o Uvicorn para de aceitar e termina o que está em curso."
5 = "5 + 20 s cabem nos 30 s."
```

```typescript name=servidor.ts
// pod: grace 30 s, preStop sleep 5 s
import Fastify from "fastify";

const app = Fastify();
await app.listen({ host: "0.0.0.0", port: 8000 });

process.once("SIGTERM", () => {
  // um prazo de 20 s para o que está em curso
  setTimeout(() => process.exit(1), 20_000).unref();
  void app.close();
});
```

```notes
9 = "Os 5 s de preStop mais este prazo de 20 s cabem nos 30 s."
10 = "app.close() para de aceitar conexões novas e espera as requisições em curso."
```

```ruby name=puma.rb
# pod: grace 30 s, preStop sleep 5 s
port 8000
workers 2
threads 5, 5
force_shutdown_after 20
worker_shutdown_timeout 22
```

```notes
5 = "No SIGTERM, o Puma para de aceitar e termina o que está em curso, por até 20 s."
6 = "Os 5 s de preStop mais 22 s de desligamento dos workers cabem nos 30 s."
```

```csharp name=Servidor.cs
#:sdk Microsoft.NET.Sdk.Web
// pod: grace 30 s, preStop sleep 5 s
var builder = WebApplication.CreateBuilder(args);
builder.Services.Configure<HostOptions>(opcoes =>
    opcoes.ShutdownTimeout = TimeSpan.FromSeconds(20));

var app = builder.Build();
app.MapGet("/pedidos", () => "ok");
app.Run("http://0.0.0.0:8000");
```

```notes
5 = "5 s de preStop mais 20 s de `ShutdownTimeout` (30 s por padrão) cabem nos 30 s."
9 = "No SIGTERM, o host para de aceitar e espera as requisições em curso."
```

# Requests, limits e a cota da CPU

- O scheduler escolhe o nó pelos requests; o limit só age quando o uso passa dele.
- CPU acima do limit vira throttling, e a latência sobe. Memória acima vira OOMKilled 137.
- Em Spring, meço sob carga: memória com request igual ao limit, CPU com request realista e limit alto ou nenhum.

## ideia.md

```md
# Request reserva, limit corta
- O scheduler escolhe o nó pelos **requests**. O **limit** só age quando o uso passa dele.
- A **CPU** (Central Processing Unit, Unidade Central de Processamento) é compressível: o limit vira uma cota a cada 100 ms. Acabou, a thread espera. É o **throttling**.
- A **memória** não é: passou do limit, o kernel mata o processo, o **OOMKilled** (OOM, Out Of Memory, Sem Memória), exit 137.
- A JVM sofre mais: o **GC** (Garbage Collector, Coletor de Lixo) e o **JIT** (Just-In-Time, Bem na Hora) gastam a cota em várias threads.
- Em Spring: memória com request igual ao limit; CPU com request realista e limit alto ou nenhum.
```

```notes
2 = "QoS (Quality of Service, Qualidade de Serviço): requests iguais aos limits dão Guaranteed, o último a ser despejado."
6 = "O heap sai do MaxRAMPercentage, com folga para o que fica fora dele. Veja Contêineres e 12 fatores."
```

```ruby name=ideia.md
# Request reserva, limit corta
- O scheduler escolhe o nó pelos **requests**. O **limit** só age quando o uso passa dele.
- A **CPU** (Central Processing Unit, Unidade Central de Processamento) é compressível: o limit vira uma cota a cada 100 ms. Acabou, a thread espera. É o **throttling**.
- A **memória** não é: passou do limit, o kernel mata o processo, o **OOMKilled** (OOM, Out Of Memory, Sem Memória), exit 137.
- Em Ruby, as threads de um processo se revezam no **GVL** (Global VM Lock, Trava Global da VM). Os **workers** do Puma, um processo cada, gastam juntos a cota do pod.
- Em Rails: memória com request igual ao limit; CPU com request realista e limit alto ou nenhum.
```

```notes
2 = "QoS (Quality of Service, Qualidade de Serviço): requests iguais aos limits dão Guaranteed, o último a ser despejado."
6 = "Desde o Rails 7.2, o YJIT vem ligado, e o código que ele compila também ocupa memória. Veja Contêineres e 12 fatores."
```

```panel
kind = "table"
title = "Passou do limit"
header = ["", "CPU", "Memória"]
rows = [
  ["o que acontece", "a thread espera o próximo período", "o kernel mata o processo"],
  ["como aparece", "latência sobe, sem erro", "reinício, sem log da JVM"],
  ["como descobrir", "métricas de throttling", "`kubectl describe pod`: OOMKilled, Exit Code: 137"],
]
```

## CotaDeCpu.java

```java
import java.util.Locale;

public class CotaDeCpu {
    static final int PERIODO = 100; // ms

    // relógio de um trabalho de cpuMs em n threads
    static double relogio(double cpuMs, int n,
                          double limit) {
        double cota = limit * PERIODO;
        double resta = cpuMs, t = 0;
        while (true) {
            double usa = Math.min(cota, resta);
            resta -= usa;
            if (resta <= 1e-9) return t + usa / n;
            t += PERIODO; // cota acabou: espera
        }
    }

    static void caso(String nome, double cpuMs,
                     int n, double limit) {
        System.out.printf(Locale.ROOT,
            "%-18s %4.0f ms -> %4.0f ms (limit %.1f)%n",
            nome, cpuMs / n, relogio(cpuMs, n, limit),
            limit);
    }

    public static void main(String[] args) {
        caso("requisição 120 ms", 120, 1, 0.5);
        caso("GC 200 ms, 4 thr.", 200, 4, 1.0);
        caso("subida 8 s, 1 CPU", 8000, 4, 1.0);
        caso("subida 8 s, 4 CPU", 8000, 4, 4.0);
    }
}
```

```output
requisição 120 ms   120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
subida 8 s, 1 CPU  2000 ms -> 7925 ms (limit 1.0)
subida 8 s, 4 CPU  2000 ms -> 2000 ms (limit 4.0)
```

```notes
15 = "Cota acabou: a thread fica parada até o próximo período. É isso que é throttling."
29 = "4 threads gastam a cota de 1 CPU em 25 ms de relógio e esperam 75."
```

```python name=cota_de_cpu.py
PERIODO = 100  # ms


def relogio(cpu_ms: float, n: int,
            limit: float) -> float:
    cota = limit * PERIODO
    resta, t = cpu_ms, 0.0
    while resta > cota + 1e-9:
        resta -= cota
        t += PERIODO  # cota acabou: espera
    return t + resta / n


for nome, cpu_ms, n, limit in [
    ("requisição 120 ms", 120, 1, 0.5),
    ("NumPy 200 ms, 4thr", 200, 4, 1.0),
    ("import 4 s, 1 thr.", 4000, 1, 0.5),
    ("import 4 s, 1 thr.", 4000, 1, 1.0),
]:
    print(f"{nome:<18} {cpu_ms / n:4.0f} ms -> "
          f"{relogio(cpu_ms, n, limit):4.0f} ms (limit {limit})")
```

```output
requisição 120 ms   120 ms ->  220 ms (limit 0.5)
NumPy 200 ms, 4thr   50 ms ->  125 ms (limit 1.0)
import 4 s, 1 thr. 4000 ms -> 7950 ms (limit 0.5)
import 4 s, 1 thr. 4000 ms -> 4000 ms (limit 1.0)
```

```notes
10 = "A thread fica parada até o próximo período: throttling."
16 = "4 threads nativas gastam a cota em 25 ms e esperam 75."
17 = "Uma thread só sofre throttling com limit abaixo de 1 CPU."
```

```go name=cota_de_cpu.go
package main

import "fmt"

const periodo = 100.0 // ms

// relogio de um trabalho de cpuMs em n threads
func relogio(cpuMs float64, n int, limit float64) float64 {
	cota := limit * periodo
	resta, t := cpuMs, 0.0
	for {
		usa := min(cota, resta)
		resta -= usa
		if resta <= 1e-9 {
			return t + usa/float64(n)
		}
		t += periodo // cota acabou: espera
	}
}

func caso(nome string, cpuMs float64, n int, limit float64) {
	fmt.Printf("%-18s %4.0f ms -> %4.0f ms (limit %.1f)\n",
		nome, cpuMs/float64(n), relogio(cpuMs, n, limit),
		limit)
}

func main() {
	caso("requisição 120 ms", 120, 1, 0.5)
	caso("200 ms, 4 threads", 200, 4, 1.0)
	caso("relat. 8 s, 1 CPU", 8000, 4, 1.0)
	caso("relat. 8 s, 4 CPU", 8000, 4, 4.0)
}
```

```output
requisição 120 ms   120 ms ->  220 ms (limit 0.5)
200 ms, 4 threads    50 ms ->  125 ms (limit 1.0)
relat. 8 s, 1 CPU  2000 ms -> 7925 ms (limit 1.0)
relat. 8 s, 4 CPU  2000 ms -> 2000 ms (limit 4.0)
```

```notes
17 = "Cota acabou: a thread fica parada até o próximo período. É isso que é throttling."
29 = "4 threads gastam a cota de 1 CPU em 25 ms e esperam 75. Go 1.25+ baixa o `GOMAXPROCS` padrão, nunca abaixo de 2."
```

```typescript name=cota-de-cpu.ts
const PERIODO = 100; // ms

// tempo de relógio de um trabalho de cpuMs em n threads
function relogio(cpuMs: number, n: number,
                 limit: number): number {
  const cota = limit * PERIODO;
  let resta = cpuMs;
  let t = 0;
  while (resta > cota + 1e-9) {
    resta -= cota;
    t += PERIODO; // cota acabou: espera
  }
  return t + resta / n;
}

const casos: [string, number, number, number][] = [
  ["requisição 120 ms", 120, 1, 0.5],
  ["scrypt 200 ms, 4th", 200, 4, 1.0],
  ["subida 3 s, 1 th.", 3000, 1, 0.5],
  ["subida 3 s, 1 th.", 3000, 1, 1.0],
];
for (const [nome, cpuMs, n, limit] of casos) {
  const livre = (cpuMs / n).toFixed(0).padStart(4);
  const real = relogio(cpuMs, n, limit).toFixed(0).padStart(4);
  console.log(`${nome.padEnd(18)} ${livre} ms -> ` +
    `${real} ms (limit ${limit.toFixed(1)})`);
}
```

```output
requisição 120 ms   120 ms ->  220 ms (limit 0.5)
scrypt 200 ms, 4th   50 ms ->  125 ms (limit 1.0)
subida 3 s, 1 th.  3000 ms -> 5950 ms (limit 0.5)
subida 3 s, 1 th.  3000 ms -> 3000 ms (limit 1.0)
```

```notes
11 = "Cota gasta, a thread espera o próximo período: é o throttling."
18 = "4 threads do pool da libuv gastam a cota em 25 ms e depois esperam 75."
19 = "Trabalho numa única thread só sofre throttling quando o limit fica abaixo de 1 CPU."
```

```kotlin name=cota.kt
import java.util.Locale

const val PERIODO = 100 // ms

// relógio de um trabalho de cpuMs em n threads
fun relogio(cpuMs: Double, n: Int, limit: Double): Double {
    val cota = limit * PERIODO
    var resta = cpuMs
    var t = 0.0
    while (true) {
        val usa = minOf(cota, resta)
        resta -= usa
        if (resta <= 1e-9) return t + usa / n
        t += PERIODO // cota acabou: espera
    }
}

fun caso(nome: String, cpuMs: Int, n: Int, limit: Double) {
    val texto = "%-18s %4d ms -> %4.0f ms (limit %.1f)"
    println(texto.format(Locale.ROOT, nome, cpuMs / n,
        relogio(cpuMs.toDouble(), n, limit), limit))
}

fun main() {
    caso("requisição 120 ms", 120, 1, 0.5)
    caso("GC 200 ms, 4 thr.", 200, 4, 1.0)
    caso("subida 8 s, 1 CPU", 8000, 4, 1.0)
    caso("subida 8 s, 4 CPU", 8000, 4, 4.0)
}
```

```output
requisição 120 ms   120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
subida 8 s, 1 CPU  2000 ms -> 7925 ms (limit 1.0)
subida 8 s, 4 CPU  2000 ms -> 2000 ms (limit 4.0)
```

```notes
14 = "Cota acabou: a thread fica parada até o próximo período. É isso que é throttling."
26 = "4 threads gastam a cota de 1 CPU em 25 ms de relógio e esperam 75."
```

```ruby name=cota_de_cpu.rb
PERIODO = 100 # ms

# relógio de um trabalho de cpu_ms em n processos
def relogio(cpu_ms, processos, limit)
  cota = limit * PERIODO
  resta = cpu_ms.to_f
  espera = 0.0
  while resta > cota + 1e-9
    resta -= cota
    espera += PERIODO # cota acabou: espera
  end
  espera + (resta / processos)
end

def rodar(nome, cpu_ms, processos, limit)
  puts format("%<nome>-18s %<livre>4.0f ms -> %<real>4.0f ms " \
              "(limit %<limit>.1f)",
              nome: nome, livre: cpu_ms.fdiv(processos),
              real: relogio(cpu_ms, processos, limit), limit: limit)
end

rodar("requisição 120 ms", 120, 1, 0.5)
rodar("200 ms, 4 workers", 200, 4, 1.0)
rodar("boot 4 s, 1 thread", 4000, 1, 0.5)
rodar("boot 4 s, 1 thread", 4000, 1, 1.0)
```

```output
requisição 120 ms   120 ms ->  220 ms (limit 0.5)
200 ms, 4 workers    50 ms ->  125 ms (limit 1.0)
boot 4 s, 1 thread 4000 ms -> 7950 ms (limit 0.5)
boot 4 s, 1 thread 4000 ms -> 4000 ms (limit 1.0)
```

```notes
10 = "Cota acabou: o processo fica parado até o próximo período. É isso que é throttling."
23 = "4 workers gastam a cota de 1 CPU em 25 ms de relógio e esperam 75."
```

```csharp name=CotaDeCpu.cs
using System.Globalization;

const int Periodo = 100; // ms

Rodar("requisição 120 ms", 120, 1, 0.5);
Rodar("GC 200 ms, 4 thr.", 200, 4, 1.0);
Rodar("subida 8 s, 1 CPU", 8000, 4, 1.0);
Rodar("subida 8 s, 4 CPU", 8000, 4, 4.0);

// relógio de um trabalho de cpuMs em n threads
static double Relogio(double cpuMs, int n, double limite)
{
    var cota = limite * Periodo;
    double resto = cpuMs, t = 0;
    while (true)
    {
        var uso = Math.Min(cota, resto);
        resto -= uso;
        if (resto <= 1e-9) return t + uso / n;
        t += Periodo; // a cota acabou: espera
    }
}

static void Rodar(string nome, double cpuMs, int n, double limite)
{
    var relogio = Relogio(cpuMs, n, limite);
    Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
        $"{nome,-18} {cpuMs / n,4:F0} ms -> {relogio,4:F0} ms "
        + $"(limit {limite:F1})"));
}
```

```output
requisição 120 ms   120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
subida 8 s, 1 CPU  2000 ms -> 7925 ms (limit 1.0)
subida 8 s, 4 CPU  2000 ms -> 2000 ms (limit 4.0)
```

```notes
6 = "4 threads gastam a cota de 1 CPU em 25 ms de relógio e esperam 75."
20 = "Cota acabou: a thread fica parada até o próximo período. É isso que é throttling."
```

```cpp name=cota_de_cpu.cpp
#include <algorithm>
#include <print>
#include <string_view>

constexpr double periodo = 100; // ms

// relogio de um trabalho de cpu_ms em n threads
double tempo_total(double ms_cpu, int n, double limite) {
    double cota = limite * periodo;
    double resta = ms_cpu;
    double t = 0;
    while (true) {
        double usado = std::min(cota, resta);
        resta -= usado;
        if (resta <= 1e-9) {
            return t + usado / n;
        }
        t += periodo; // cota acabou: espera
    }
}

void cenario(std::string_view nome, double ms_cpu, int n, double limite) {
    std::println("{:<18} {:4.0f} ms -> {:4.0f} ms (limit {:.1f})", nome, ms_cpu / n,
                 tempo_total(ms_cpu, n, limite), limite);
}

int main() {
    cenario("requisicao 120 ms", 120, 1, 0.5);
    cenario("GC 200 ms, 4 thr.", 200, 4, 1.0);
    cenario("subida 8 s, 1 CPU", 8000, 4, 1.0);
    cenario("subida 8 s, 4 CPU", 8000, 4, 4.0);
}
```

```output
requisicao 120 ms   120 ms ->  220 ms (limit 0.5)
GC 200 ms, 4 thr.    50 ms ->  125 ms (limit 1.0)
subida 8 s, 1 CPU  2000 ms -> 7925 ms (limit 1.0)
subida 8 s, 4 CPU  2000 ms -> 2000 ms (limit 4.0)
```

```notes
18 = "Cota acabou: a thread fica parada até o próximo período. É isso que é throttling."
29 = "4 threads gastam a cota de 1 CPU em 25 ms de relógio e esperam 75."
```

## incidente-crashloop.log

{{quiz:c3-incident-1}}

# O HPA é uma regra de três

- réplicas = ceil(atuais × métrica / alvo), sem mexer se a razão fica a menos de 10% de 1.
- A CPU é medida sobre o request, não sobre o limit. Sem request, o HPA não age por CPU.
- Pods ainda não prontos contam como 0% na subida, e a descida espera uma janela de 5 minutos.

## ideia.md

```md
# O HPA é uma regra de três
- O **HPA** (Horizontal Pod Autoscaler, Autoescalador Horizontal de Pods) olha a métrica a cada 15 s.
- **réplicas = ceil(atuais × métrica / alvo)**. A menos de 10% de 1, não mexe.
- A CPU é medida sobre o **request**, não sobre o limit. Sem request, o HPA não age por CPU.
- Na subida, pod ainda não pronto conta como 0%: não escala duas vezes pela mesma carga.
- Na descida, espera 5 min e usa a maior recomendação. Tudo entre `minReplicas` e `maxReplicas`.
```

```notes
4 = "Quando o HPA \"não escala\", olhe o request, o `kubectl describe hpa` e o maxReplicas antes de mexer no alvo."
```

```panel
kind = "flow"
title = "A conta de um caso"
caption = "Caixa do supermercado: o caixa que acabou de abrir ainda não atendeu ninguém."
steps = [
  "uso",
  "razão",
  "réplicas",
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## HpaCalculo.java

```java
import java.util.Locale;

public class HpaCalculo {
    static final double TOLERANCIA = 0.1;

    // uso e request: milicores por pod
    static void calcular(int prontos, int subindo,
                         int uso, int request) {
        int alvo = 70, max = 10;
        int atuais = prontos + subindo;
        double util = 100.0 * uso / request;
        double razao = util / alvo;
        if (razao > 1 && subindo > 0)
            razao = util * prontos / atuais / alvo;
        int n = Math.abs(razao - 1) <= TOLERANCIA
            ? atuais : (int) Math.ceil(atuais * razao);
        System.out.printf(Locale.ROOT,
            "%d+%d pods a %3.0f%%: pede %2d, fica %2d%n",
            prontos, subindo, util, n,
            Math.min(n, max));
    }

    public static void main(String[] args) {
        calcular(3, 0, 700, 500);
        calcular(4, 0, 370, 250);
        calcular(3, 3, 700, 500);
        calcular(5, 0, 1500, 500);
    }
}
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
13 = "Os pods novos ainda não recebem tráfego: contá-los como 0% evita escalar duas vezes."
15 = "Sem os 10%, o ruído da métrica faria pods subirem e descerem o tempo todo."
```

```python name=hpa_calculo.py
import math

TOLERANCIA = 0.1


# uso e request: milicores por pod
def calcular(prontos: int, subindo: int,
             uso: int, request: int) -> None:
    alvo, maximo = 70, 10
    atuais = prontos + subindo
    util = 100 * uso / request
    razao = util / alvo
    if razao > 1 and subindo > 0:
        razao = util * prontos / atuais / alvo
    if abs(razao - 1) <= TOLERANCIA:
        n = atuais
    else:
        n = math.ceil(atuais * razao)
    print(f"{prontos}+{subindo} pods a {util:3.0f}%: "
          f"pede {n:2d}, fica {min(n, maximo):2d}")


calcular(3, 0, 700, 500)
calcular(4, 0, 370, 250)
calcular(3, 3, 700, 500)
calcular(5, 0, 1500, 500)
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
13 = "Os pods novos ainda não recebem tráfego: contá-los como 0% evita escalar duas vezes."
15 = "Sem os 10%, o ruído da métrica faria pods subirem e descerem o tempo todo."
```

```go name=hpa_calculo.go
package main

import (
	"fmt"
	"math"
)

const tolerancia = 0.1

// uso e request: milicores por pod
func calcular(prontos, subindo, uso, request int) {
	const alvo, maxPods = 70, 10
	atuais := prontos + subindo
	util := 100 * float64(uso) / float64(request)
	razao := util / alvo
	if razao > 1 && subindo > 0 {
		razao = util * float64(prontos) / float64(atuais) / alvo
	}
	n := atuais
	if math.Abs(razao-1) > tolerancia {
		n = int(math.Ceil(float64(atuais) * razao))
	}
	fmt.Printf("%d+%d pods a %3.0f%%: pede %2d, fica %2d\n",
		prontos, subindo, util, n, min(n, maxPods))
}

func main() {
	calcular(3, 0, 700, 500)
	calcular(4, 0, 370, 250)
	calcular(3, 3, 700, 500)
	calcular(5, 0, 1500, 500)
}
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
16 = "Os pods novos ainda não recebem tráfego: contá-los como 0% evita escalar duas vezes."
20 = "Sem os 10%, o ruído da métrica faria pods subirem e descerem o tempo todo."
```

```typescript name=hpa-calculo.ts
const TOLERANCIA = 0.1;

// uso e request: milicores por pod
function calcular(prontos: number, subindo: number,
                  uso: number, request: number): void {
  const alvo = 70;
  const maximo = 10;
  const atuais = prontos + subindo;
  const util = 100 * uso / request;
  let razao = util / alvo;
  if (razao > 1 && subindo > 0) {
    razao = util * prontos / atuais / alvo;
  }
  const n = Math.abs(razao - 1) <= TOLERANCIA
    ? atuais : Math.ceil(atuais * razao);
  console.log(`${prontos}+${subindo} pods a ` +
    `${util.toFixed(0).padStart(3)}%: ` +
    `pede ${String(n).padStart(2)}, ` +
    `fica ${String(Math.min(n, maximo)).padStart(2)}`);
}

calcular(3, 0, 700, 500);
calcular(4, 0, 370, 250);
calcular(3, 3, 700, 500);
calcular(5, 0, 1500, 500);
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
12 = "Pods que ainda estão subindo não recebem tráfego: contam como 0% e o HPA não escala duas vezes."
14 = "A tolerância de 10% impede que o ruído da métrica fique criando e removendo pods."
```

```kotlin name=hpa.kt
import java.util.Locale
import kotlin.math.abs
import kotlin.math.ceil

const val TOLERANCIA = 0.1
const val ALVO = 70
const val MAXIMO = 10

// uso e request: milicores por pod
fun calcular(prontos: Int, subindo: Int, uso: Int, request: Int) {
    val atuais = prontos + subindo
    val util = 100.0 * uso / request
    var razao = util / ALVO
    if (razao > 1 && subindo > 0)
        razao = util * prontos / atuais / ALVO
    val n = if (abs(razao - 1) <= TOLERANCIA) atuais
            else ceil(atuais * razao).toInt()
    println("%d+%d pods a %3.0f%%: pede %2d, fica %2d".format(
        Locale.ROOT, prontos, subindo, util, n, minOf(n, MAXIMO)))
}

fun main() {
    calcular(3, 0, 700, 500)
    calcular(4, 0, 370, 250)
    calcular(3, 3, 700, 500)
    calcular(5, 0, 1500, 500)
}
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
15 = "Os pods novos ainda não recebem tráfego: contá-los como 0% evita escalar duas vezes."
16 = "Sem os 10%, o ruído da métrica faria pods subirem e descerem o tempo todo."
```

```ruby name=hpa_calculo.rb
TOLERANCIA = 0.1
ALVO = 70
MAXIMO = 10

# uso e request: milicores por pod
def calcular(prontos, subindo, uso, request)
  atuais = prontos + subindo
  util = 100.0 * uso / request
  razao = util / ALVO
  razao = util * prontos / atuais / ALVO if razao > 1 && subindo.positive?
  pedido = (razao - 1).abs <= TOLERANCIA ? atuais : (atuais * razao).ceil
  puts format("%<prontos>d+%<subindo>d pods a %<util>3.0f%%: " \
              "pede %<pedido>2d, fica %<fica>2d",
              prontos: prontos, subindo: subindo, util: util,
              pedido: pedido, fica: [pedido, MAXIMO].min)
end

calcular(3, 0, 700, 500)
calcular(4, 0, 370, 250)
calcular(3, 3, 700, 500)
calcular(5, 0, 1500, 500)
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
10 = "Os pods novos ainda não recebem tráfego: contá-los como 0% evita escalar duas vezes."
11 = "Sem os 10%, o ruído da métrica faria pods subirem e descerem o tempo todo."
```

```csharp name=HpaCalculo.cs
const double Tolerancia = 0.1;

Calcular(3, 0, 700, 500);
Calcular(4, 0, 370, 250);
Calcular(3, 3, 700, 500);
Calcular(5, 0, 1500, 500);

// uso e pedido: millicores por pod
static void Calcular(int prontos, int subindo,
                     int uso, int pedido)
{
    const int Alvo = 70, Maximo = 10;
    var atuais = prontos + subindo;
    var utilizacao = 100.0 * uso / pedido;
    var razao = utilizacao / Alvo;
    if (razao > 1 && subindo > 0)
        razao = utilizacao * prontos / atuais / Alvo;
    var desejado = Math.Abs(razao - 1) <= Tolerancia
        ? atuais : (int)Math.Ceiling(atuais * razao);
    Console.WriteLine(
        $"{prontos}+{subindo} pods a {Math.Round(utilizacao),3}%: "
        + $"pede {desejado,2}, fica {Math.Min(desejado, Maximo),2}");
}
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
17 = "Os pods novos ainda não recebem tráfego: contá-los como 0% evita escalar duas vezes."
18 = "Sem os 10%, o ruído da métrica faria pods subirem e descerem o tempo todo."
```

```cpp name=hpa_calculo.cpp
#include <algorithm>
#include <cmath>
#include <print>

constexpr double tolerancia = 0.1;

// uso e request: milicores por pod
void calcular(int prontos, int subindo, int uso, int request) {
    int alvo = 70;
    int maximo_pods = 10;
    int atual = prontos + subindo;
    double utilizacao = 100.0 * uso / request;
    double razao = utilizacao / alvo;
    if (razao > 1 && subindo > 0) {
        razao = utilizacao * prontos / atual / alvo;
    }
    int desejado = atual;
    if (std::abs(razao - 1) > tolerancia) {
        desejado = static_cast<int>(std::ceil(atual * razao));
    }
    std::print("{}+{} pods a {:3.0f}%: ", prontos, subindo, utilizacao);
    std::println("pede {:2}, fica {:2}", desejado, std::min(desejado, maximo_pods));
}

int main() {
    calcular(3, 0, 700, 500);
    calcular(4, 0, 370, 250);
    calcular(3, 3, 700, 500);
    calcular(5, 0, 1500, 500);
}
```

```output
3+0 pods a 140%: pede  6, fica  6
4+0 pods a 148%: pede  9, fica  9
3+3 pods a 140%: pede  6, fica  6
5+0 pods a 300%: pede 22, fica 10
```

```notes
15 = "Os pods novos ainda não recebem tráfego: contá-los como 0% evita escalar duas vezes."
18 = "Sem os 10%, o ruído da métrica faria pods subirem e descerem o tempo todo."
```

# Mais fundo: o que o entrevistador cava

- O PDB só vale para despejo voluntário pela Eviction API. Com minAvailable igual às réplicas, o upgrade de nós trava.
- Variável de ambiente é lida uma vez; arquivo novo não muda o pool do Hikari. Rotação segura: duas credenciais e rolling restart.
- Serviço preso em I/O escala por métrica por pod ou pelo lag com KEDA, nunca pela latência.

## incidente-drain.log

{{quiz:c5-incident-1}}

## config-viva.md

```md
# Configuração e segredo no pod
- **Variável de ambiente**: lida uma vez, quando o contêiner inicia. Só reiniciando.
- **Volume montado**: atualiza depois de um tempo, menos com `subPath`.
- O Spring Boot lê a pasta com `spring.config.import=configtree:/etc/config/`.
- Arquivo novo não muda a JVM: o DataSource e o pool do Hikari nasceram com a senha antiga.
- Rotação segura: duas credenciais válidas, rolling restart e só depois revogar a antiga.
- Secret é só base64: cofre externo ou criptografia em repouso.
```

```notes
6 = "Uma anotação com o checksum do Secret no pod muda o template, e o template mudado dispara o rollout."
```

```ruby name=config-viva.md
# Configuração e segredo no pod
- **Variável de ambiente**: lida uma vez, quando o contêiner inicia. Só reiniciando.
- **Volume montado**: atualiza depois de um tempo, menos com `subPath`.
- O Rails pode ler um arquivo montado no `config/database.yml`, com ERB, enquanto sobe.
- Arquivo novo não muda a aplicação em execução: o pool do Active Record nasceu com a senha antiga.
- Rotação segura: duas credenciais válidas, rolling restart e só depois revogar a antiga.
- Secret é só base64: cofre externo ou criptografia em repouso.
```

```notes
6 = "Uma anotação com o checksum do Secret no pod muda o template, e o template mudado dispara o rollout."
```

```panel
kind = "list"
title = "O HPA além da CPU"
items = [
  "Métrica **Pods**: uma por pod, como requisições por segundo, com alvo AverageValue. Chega pela custom metrics API, via um adaptador como o Prometheus Adapter.",
  "Métrica **External**: algo de fora, como o lag de uma fila, em geral via KEDA.",
  "Latência é alvo ruim: mais pods não a reduzem na proporção, e se o gargalo é o banco, o HPA escala à toa.",
]
```
