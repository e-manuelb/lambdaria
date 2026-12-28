+++
title = "Contêineres e 12 fatores"
npc = "Mestra Amarra"
hello = [
  "Cada contêiner tem a sua porta e o seu lacre, mas o navio é um só.",
  "Empilha direito: o pesado e parado embaixo, o que muda em cima.",
]
after = "Nada fica guardado dentro do contêiner. O que importa vem de fora."

[techniques.layer-order]
name = "O que muda pouco embaixo"
desc = "No Dockerfile, o manifesto (pom.xml, pyproject.toml e uv.lock) e as dependências antes do código, para mudar o código não baixar tudo de novo."

[techniques.entrypoint-exec]
name = "ENTRYPOINT em forma exec"
desc = "Com [\"java\", ...] ou [\"uvicorn\", ...] o processo da app é o PID 1 e recebe o SIGTERM; na forma shell, o sh não repassa o sinal."

[techniques.config-in-environment]
name = "Config e segredo de fora"
desc = "URL e senha chegam por variável no runtime, nunca por ENV no Dockerfile."
+++

# Um processo com cercas

- Contêiner é um processo do Linux que divide o kernel do host, não uma máquina virtual.
- Namespaces isolam o que ele vê; cgroups limitam quanto ele usa. Estourou a memória, o kernel mata.
- A imagem é só leitura e compartilhada; cada contêiner tem a própria camada gravável, que some com ele.

## ideia.md

```md
# Um processo com cercas
Contêiner é um **processo comum** que divide o kernel do host.
- **Namespaces** isolam: ele vê só os próprios processos, rede, arquivos e hostname. A app é o **PID** (Process Identifier, Identificador de Processo) 1 na própria árvore.
- **cgroups** limitam: memória e **CPU** (Central Processing Unit, Unidade Central de Processamento).
No limite de memória, o kernel recupera o cache de arquivos e, sem mais nada, mata o processo: **OOMKilled** (**OOM**, Out Of Memory, Sem Memória).
A imagem é só leitura. Cada contêiner ganha a própria camada gravável, que some com ele.
```

```notes
3 = "Os nomes: PID, network, mount, hostname e user. O pod do Kubernetes são contêineres dividindo o de rede, por isso o mesmo IP."
```

```panel
kind = "table"
title = "Máquina virtual × contêiner"
header = ["", "Máquina virtual", "Contêiner"]
rows = [
  ["Isola", "um sistema inteiro, com kernel próprio", "um processo, com visão própria"],
  ["Sobe em", "segundos a minutos", "milissegundos a segundos, como processo"],
  ["Fronteira de segurança", "forte: hypervisor", "mais fina: kernel compartilhado"],
  ["Limite de memória", "a máquina vê só o que recebeu", "cgroup: passou, o kernel mata"],
]
```

## cgroup.sh

```bash
# Transcrição: precisa do Docker, que o sandbox do CI não tem
docker run --rm -m 1g --cpus=2 debian:stable-slim \
  sh -c 'cat /sys/fs/cgroup/memory.max;
  cat /sys/fs/cgroup/cpu.max;
  echo PID do shell: $$'
```

```output
1073741824
200000 100000
PID do shell: 1
```

```notes
4 = "200 ms de CPU a cada 100 ms: 2 CPUs. É a cota que a JVM lê e o `os.cpu_count()` do Python ignora (cap. 3)."
5 = "Namespace de PID: o primeiro processo do contêiner é o 1. Guarde isso para o cap. 4."
```

```panel
kind = "text"
lines = [
  "`-m 1g` e `--cpus=2` viram arquivos do kernel: 1 GiB em `memory.max`.",
]
```

# Camadas e cache de build

- Cada instrução vira uma camada; a primeira que muda invalida todas as de cima.
- Por isso manifesto e dependências vão antes do código: mudar o código manda só alguns kB, não dezenas de MB.
- Multi-stage entrega só o que roda (a JRE; em Python, a imagem slim com o venv); o que entra numa camada, inclusive ENV e ARG, fica no histórico da imagem.

## ideia.md

```md
# O que muda pouco embaixo
Cada instrução vira uma **camada**, compartilhada no disco, no registry e na rede. O cache é em cadeia.
Ordem: `pom.xml` (ou `pyproject.toml` e `uv.lock`) e dependências, depois `src`.
O Spring Boot separa o jar em `dependencies`, `spring-boot-loader`, `snapshot-dependencies` e `application` (`java -Djarmode=tools -jar app.jar extract --layers`).
Em Python, `uv sync --no-install-project` numa camada antes do código dá o mesmo efeito.
**Multi-stage:** compila com Maven e JDK (Java Development Kit, Kit de Desenvolvimento Java) num estágio e entrega só a **JRE** (Java Runtime Environment, Ambiente de Execução Java). Em Python, instala com o uv num estágio e copia o venv para a imagem slim.
Quem baixa a imagem lê também os metadados: `ENV` e `ARG` aparecem no `docker history`. Segredo entra só ao rodar o contêiner.
```

```notes
4 = "O antigo -Djarmode=layertools está depreciado."
```

```panel
kind = "bars"
title = "O que vai no push depois de mudar uma classe"
caption = "Medido com docker history: Spring Boot 3.5 com starter-web; FastAPI 0.168 com uvicorn em python:3.15-slim, venv feito pelo uv. Com mais bibliotecas, a de dependências cresce."
unit = "kB"
items = [
  { label = "Jar gordo", value = 20980.0, color = "erro", text = "20,98 MB" },
  { label = "Camada application", value = 12.3, color = "ok", text = "12,3 kB" },
  { label = "Dependências FastAPI", value = 12000.0, color = "erro", text = "12,0 MB" },
  { label = "Código FastAPI", value = 16.4, color = "ok", text = "16,4 kB" },
]
```

## Camadas.java

```java
import java.util.*;

public class Camadas {
    // instrução do Dockerfile e o que ela lê
    record Passo(String texto, String le) {}

    static void build(String nome, List<Passo> df,
            String mudou) {
        int refeitas = 0;
        var sb = new StringBuilder();
        boolean cache = true;
        for (Passo p : df) {
            // perdeu o cache: as de cima refazem
            cache = cache && !p.le().contains(mudou);
            if (!cache) refeitas++;
            sb.append(cache ? "  CACHE " : "  REFAZ ")
              .append(p.texto()).append('\n');
        }
        System.out.println(nome + ", mudou " + mudou
            + ": " + refeitas + " de " + df.size());
        System.out.print(sb);
    }

    public static void main(String[] a) {
        var tudoJunto = List.of(
            new Passo("FROM maven:3.9", "base"),
            new Passo("COPY . .", "pom src"),
            new Passo("RUN mvn package", ""));
        var camadas = List.of(
            new Passo("FROM temurin:21-jre", "base"),
            new Passo("COPY dependencies/", "pom"),
            new Passo("COPY spring-boot-loader/", ""),
            new Passo("COPY snapshot-deps/", ""),
            new Passo("COPY application/", "src"));
        build("COPY . . primeiro", tudoJunto, "src");
        build("camadas do Boot", camadas, "src");
        build("camadas do Boot", camadas, "pom");
    }
}
```

```output
COPY . . primeiro, mudou src: 2 de 3
  CACHE FROM maven:3.9
  REFAZ COPY . .
  REFAZ RUN mvn package
camadas do Boot, mudou src: 1 de 5
  CACHE FROM temurin:21-jre
  CACHE COPY dependencies/
  CACHE COPY spring-boot-loader/
  CACHE COPY snapshot-deps/
  REFAZ COPY application/
camadas do Boot, mudou pom: 4 de 5
  CACHE FROM temurin:21-jre
  REFAZ COPY dependencies/
  REFAZ COPY spring-boot-loader/
  REFAZ COPY snapshot-deps/
  REFAZ COPY application/
```

```notes
14 = "Perdeu o cache uma vez, perdeu para todas as de cima, mesmo as de conteúdo igual."
28 = "RUN não olha arquivos: só o texto do comando e a camada de baixo."
```

```kotlin name=camadas.kt
// instrução do Dockerfile e o que ela lê
data class Passo(val texto: String, val le: String)

fun build(nome: String, df: List<Passo>, mudou: String) {
    var refeitas = 0
    var cache = true
    val saida = buildString {
        for (p in df) {
            // perdeu o cache: as de cima refazem
            cache = cache && mudou !in p.le
            if (!cache) refeitas++
            append(if (cache) "  CACHE " else "  REFAZ ")
            appendLine(p.texto)
        }
    }
    println("$nome, mudou $mudou: $refeitas de ${df.size}")
    print(saida)
}

fun main() {
    val tudoJunto = listOf(
        Passo("FROM maven:3.9", "base"),
        Passo("COPY . .", "pom src"),
        Passo("RUN mvn package", ""))
    val camadas = listOf(
        Passo("FROM temurin:21-jre", "base"),
        Passo("COPY dependencies/", "pom"),
        Passo("COPY spring-boot-loader/", ""),
        Passo("COPY snapshot-deps/", ""),
        Passo("COPY application/", "src"))
    build("COPY . . primeiro", tudoJunto, "src")
    build("camadas do Boot", camadas, "src")
    build("camadas do Boot", camadas, "pom")
}
```

```output
COPY . . primeiro, mudou src: 2 de 3
  CACHE FROM maven:3.9
  REFAZ COPY . .
  REFAZ RUN mvn package
camadas do Boot, mudou src: 1 de 5
  CACHE FROM temurin:21-jre
  CACHE COPY dependencies/
  CACHE COPY spring-boot-loader/
  CACHE COPY snapshot-deps/
  REFAZ COPY application/
camadas do Boot, mudou pom: 4 de 5
  CACHE FROM temurin:21-jre
  REFAZ COPY dependencies/
  REFAZ COPY spring-boot-loader/
  REFAZ COPY snapshot-deps/
  REFAZ COPY application/
```

```notes
10 = "Perdeu o cache uma vez, perdeu para todas as de cima, mesmo as de conteúdo igual."
24 = "RUN não olha arquivos: só o texto do comando e a camada de baixo."
```

```python name=camadas.py
# cada passo: instrução do Dockerfile e o que ela lê
def build(nome: str, dockerfile: list, mudou: str) -> None:
    linhas = []
    cache = True
    for texto, le in dockerfile:
        # perdeu o cache: as de cima refazem
        cache = cache and mudou not in le
        linhas.append(("  CACHE " if cache else "  REFAZ ") + texto)
    refeitas = sum("REFAZ" in linha for linha in linhas)
    print(f"{nome}, mudou {mudou}: "
          f"{refeitas} de {len(dockerfile)}")
    print("\n".join(linhas))


tudo_junto = [
    ("FROM python:3.15-slim", "base"),
    ("COPY . .", "lock src"),
    ("RUN uv sync", ""),
]
camadas = [
    ("FROM python:3.15-slim", "base"),
    ("COPY pyproject.toml uv.lock ./", "lock"),
    ("RUN uv sync --no-install-project", ""),
    ("COPY src/ src/", "src"),
]
build("COPY . . primeiro", tudo_junto, "src")
build("dependências antes", camadas, "src")
build("dependências antes", camadas, "lock")
```

```output
COPY . . primeiro, mudou src: 2 de 3
  CACHE FROM python:3.15-slim
  REFAZ COPY . .
  REFAZ RUN uv sync
dependências antes, mudou src: 1 de 4
  CACHE FROM python:3.15-slim
  CACHE COPY pyproject.toml uv.lock ./
  CACHE RUN uv sync --no-install-project
  REFAZ COPY src/ src/
dependências antes, mudou lock: 3 de 4
  CACHE FROM python:3.15-slim
  REFAZ COPY pyproject.toml uv.lock ./
  REFAZ RUN uv sync --no-install-project
  REFAZ COPY src/ src/
```

```notes
7 = "Perdeu o cache uma vez, perdeu para todas as de cima, mesmo as de conteúdo igual."
23 = "RUN não olha arquivos: só o texto do comando e a camada de baixo."
```

```go name=camadas.go
package main

import (
	"fmt"
	"strings"
)

// instrução do Dockerfile e o que ela lê
type Passo struct{ texto, le string }

func build(nome string, df []Passo, mudou string) {
	refeitas := 0
	var saida strings.Builder
	cache := true
	for _, p := range df {
		// perdeu o cache: as de cima refazem
		cache = cache && !strings.Contains(p.le, mudou)
		marca := "  CACHE "
		if !cache {
			refeitas++
			marca = "  REFAZ "
		}
		saida.WriteString(marca + p.texto + "\n")
	}
	fmt.Printf("%s, mudou %s: %d de %d\n",
		nome, mudou, refeitas, len(df))
	fmt.Print(saida.String())
}

func main() {
	tudoJunto := []Passo{
		{"FROM golang:1.27", "base"},
		{"COPY . .", "gomod src"},
		{"RUN go build -o /app .", ""},
	}
	camadas := []Passo{
		{"FROM golang:1.27", "base"},
		{"COPY go.mod go.sum ./", "gomod"},
		{"RUN go mod download", ""},
		{"COPY . .", "gomod src"},
		{"RUN go build -o /app .", ""},
	}
	build("COPY . . primeiro", tudoJunto, "src")
	build("módulos antes", camadas, "src")
	build("módulos antes", camadas, "gomod")
}
```

```output
COPY . . primeiro, mudou src: 2 de 3
  CACHE FROM golang:1.27
  REFAZ COPY . .
  REFAZ RUN go build -o /app .
módulos antes, mudou src: 2 de 5
  CACHE FROM golang:1.27
  CACHE COPY go.mod go.sum ./
  CACHE RUN go mod download
  REFAZ COPY . .
  REFAZ RUN go build -o /app .
módulos antes, mudou gomod: 4 de 5
  CACHE FROM golang:1.27
  REFAZ COPY go.mod go.sum ./
  REFAZ RUN go mod download
  REFAZ COPY . .
  REFAZ RUN go build -o /app .
```

```notes
17 = "Perdeu o cache uma vez, perdeu para todas as de cima, mesmo as de conteúdo igual."
39 = "RUN não olha arquivos: só o comando e o que vem antes dele."
41 = "No multi-stage, só o binário segue para a imagem final; com `CGO_ENABLED=0` ele é estático e roda até em `scratch`."
```

```typescript name=camadas.ts
// instrução do Dockerfile e o que ela lê
type Passo = { texto: string; le: string };

function build(nome: string, passos: Passo[], mudou: string): void {
  let cache = true;
  let refeitas = 0;
  const linhas = passos.map(({ texto, le }) => {
    // perdeu o cache: as de cima refazem
    cache &&= !le.includes(mudou);
    if (!cache) refeitas++;
    return `  ${cache ? "CACHE" : "REFAZ"} ${texto}`;
  });
  console.log(`${nome}, mudou ${mudou}: ` +
    `${refeitas} de ${passos.length}`);
  console.log(linhas.join("\n"));
}

const passo = (texto: string, le: string): Passo => ({ texto, le });

const tudoJunto = [
  passo("FROM node:26-slim", "base"),
  passo("COPY . .", "lock src"),
  passo("RUN npm ci && npm run build", ""),
];
const depsAntes = [
  passo("FROM node:26-slim", "base"),
  passo("COPY package*.json ./", "lock"),
  passo("RUN npm ci", ""),
  passo("COPY . .", "lock src"),
  passo("RUN npm run build", ""),
];
build("COPY . . primeiro", tudoJunto, "src");
build("dependências antes", depsAntes, "src");
build("dependências antes", depsAntes, "lock");
```

```output
COPY . . primeiro, mudou src: 2 de 3
  CACHE FROM node:26-slim
  REFAZ COPY . .
  REFAZ RUN npm ci && npm run build
dependências antes, mudou src: 2 de 5
  CACHE FROM node:26-slim
  CACHE COPY package*.json ./
  CACHE RUN npm ci
  REFAZ COPY . .
  REFAZ RUN npm run build
dependências antes, mudou lock: 4 de 5
  CACHE FROM node:26-slim
  REFAZ COPY package*.json ./
  REFAZ RUN npm ci
  REFAZ COPY . .
  REFAZ RUN npm run build
```

```notes
9 = "Perdeu o cache uma vez, perdeu para tudo que está acima, mesmo em camadas de conteúdo idêntico."
28 = "O RUN não olha arquivos: só o texto do comando e a camada de baixo."
```

```cpp name=camadas.cpp
#include <print>
#include <string>
#include <vector>

// instrucao do Dockerfile e o que ela le
struct Passo {
    std::string texto, le;
};

void build(const std::string& nome, const std::vector<Passo>& df, const std::string& mudou) {
    int refeitas = 0;
    std::string linhas;
    bool cache = true;
    for (const auto& p : df) {
        // perdeu o cache: as de cima refazem
        cache = cache && !p.le.contains(mudou);
        if (!cache)
            refeitas++;
        linhas += (cache ? "  CACHE " : "  REFAZ  ") + p.texto + "\n";
    }
    std::println("{}, mudou {}: {} de {}", nome, mudou, refeitas, df.size());
    std::print("{}", linhas);
}

int main() {
    std::vector<Passo> tudo_junto{{"FROM cpp-build:1", "base"},
                                  {"COPY . .", "vcpkg.json src"},
                                  {"RUN vcpkg install && cmake --build b", ""}};
    std::vector<Passo> camadas{{"FROM cpp-build:1", "base"},
                               {"COPY vcpkg.json .", "vcpkg.json"},
                               {"RUN vcpkg install", ""},
                               {"COPY CMakeLists.txt src/ .", "src"},
                               {"RUN cmake --build b", ""}};
    build("COPY . . primeiro", tudo_junto, "src");
    build("deps primeiro", camadas, "src");
    build("deps primeiro", camadas, "vcpkg.json");
}
```

```output
COPY . . primeiro, mudou src: 2 de 3
  CACHE FROM cpp-build:1
  REFAZ  COPY . .
  REFAZ  RUN vcpkg install && cmake --build b
deps primeiro, mudou src: 2 de 5
  CACHE FROM cpp-build:1
  CACHE COPY vcpkg.json .
  CACHE RUN vcpkg install
  REFAZ  COPY CMakeLists.txt src/ .
  REFAZ  RUN cmake --build b
deps primeiro, mudou vcpkg.json: 4 de 5
  CACHE FROM cpp-build:1
  REFAZ  COPY vcpkg.json .
  REFAZ  RUN vcpkg install
  REFAZ  COPY CMakeLists.txt src/ .
  REFAZ  RUN cmake --build b
```

```notes
16 = "Perdeu o cache uma vez, perdeu para todas as de cima, mesmo as de conteúdo igual."
31 = "O RUN não olha arquivos: só o texto do próprio comando, os ARG/ENV em escopo e a camada de baixo."
```

## Dockerfile

{{quiz:c2-trap-1}}

# A JVM dentro do limite

- Desde o JDK 10 a JVM lê o limite do cgroup, e o heap máximo padrão é 25% dele.
- Metaspace, pilhas, code cache e buffers diretos ficam fora do heap e contam no mesmo limite: começo com 50 a 75% e deixo folga.
- OutOfMemoryError é a JVM desistindo; OOMKilled, exit 137, é o kernel com SIGKILL, sem linha no log.
- Abaixo de ~1,8 GB ou de 2 CPUs a JVM escolhe o Serial GC (até o JDK 26): confiro com -Xlog:gc.

## ideia.md

```md
# Pergunte quanto cabe no quarto
A **JVM** (Java Virtual Machine, Máquina Virtual Java) escolhe heap e threads de **GC** (Garbage Collector, Coletor de Lixo) pelo que vê.
Antes do JDK 10 ela via o host: 1 GiB de contêiner num host de 64 GiB ganhava 16 GiB de heap.
Hoje o padrão é **25% do limite** (`MaxRAMPercentage`).
O que fica **fora do heap** também conta no limite.
O padrão desperdiça; 90% estoura no pico.
```

```notes
2 = "Abaixo de 2 CPUs ou ~1,8 GB ela usa o Serial GC: uma thread, tudo parado. O G1 se pede com -XX:+UseG1GC."
4 = "Em contêiner bem pequeno vale o MinRAMPercentage, 50%: 256 MiB dão 126 MiB de heap."
5 = "Meça com -XX:NativeMemoryTracking=summary e jcmd <pid> VM.native_memory."
```

```panel
kind = "table"
title = "Medido no Temurin 21, docker run -m 1g --cpus=2"
caption = "Passe a opção sem mexer no ENTRYPOINT: env JAVA_TOOL_OPTIONS=-XX:MaxRAMPercentage=75 no Deployment."
header = ["O que", "Resultado"]
rows = [
  ["CPUs vistas", "2"],
  ["Memória vista", "1024 MiB"],
  ["Heap máximo, padrão", "247 MiB (25% → 256 MiB)"],
  ["Com MaxRAMPercentage=75", "768 MiB"],
]
```

## Cabe.java

```java
public class Cabe {
    static final int LIMITE = 1024; // MiB
    static final int FORA = 200;    // fora do heap

    static String veredito(int soma) {
        int dif = LIMITE - soma;
        if (dif < 0)
            return "passa do limite: OOMKilled";
        if (dif > 256) return "cabe, mas " + dif
            + " MiB pagos sem uso";
        return "cabe, sobram " + dif + " MiB";
    }

    public static void main(String[] args) {
        for (int pct : new int[] {25, 75, 90}) {
            int heap = LIMITE * pct / 100;
            int soma = heap + FORA;
            System.out.println(pct + "%: heap " + heap
                + " + fora " + FORA + " = " + soma);
            System.out.println("    " + veredito(soma));
        }
    }
}
```

```output
25%: heap 256 + fora 200 = 456
    cabe, mas 568 MiB pagos sem uso
75%: heap 768 + fora 200 = 968
    cabe, sobram 56 MiB
90%: heap 921 + fora 200 = 1121
    passa do limite: OOMKilled
```

```notes
8 = "Só aparece no pico, quando o heap cresce até o máximo."
17 = "O GC só limpa o heap; ele não sabe que o resto conta para o mesmo limite."
```

## incidente-oom.log

{{quiz:c3-incident-1}}

# O CPython dentro do limite {track=python}

- O CPython não tem heap máximo: a memória cresce conforme os objetos, até o kernel matar o processo no limite do cgroup.
- os.cpu_count() e os.process_cpu_count() não leem a cota de CPU: com --cpus=2 ainda mostram os núcleos do nó.
- Cada worker do uvicorn é um processo com memória própria: defino o número pelo limite e pelo tamanho medido de um worker.
- MemoryError é o Python sem conseguir memória; OOMKilled, exit 137, é o kernel com SIGKILL, sem traceback.

## ideia.md

```md
# Pergunte quanto cabe no quarto
O **CPython** (o interpretador Python padrão) não tem um teto como o heap máximo da JVM.
Ele não se ajusta ao cgroup: quem limita é o kernel.
`os.cpu_count()` vê o host; `os.process_cpu_count()` (3.13+) vê a afinidade de CPU, não a cota.
Workers multiplicam a memória: cada um importa a app de novo.
A conta: (limite − folga) ÷ um worker no pico.
```

```notes
4 = "`-X cpu_count=2` ou `PYTHON_CPU_COUNT=2` trocam o que as duas funções informam."
5 = "O uvicorn lê `--workers` ou `WEB_CONCURRENCY`; sem eles, 1 worker."
6 = "Meça um worker sob carga: o pico de RSS (Resident Set Size, memória residente) é o VmHWM em /proc/<pid>/status."
```

```panel
kind = "table"
title = "Medido no CPython 3.15, host de 14 núcleos"
caption = "Conte workers pela cota, não pelo que o Python informa: env WEB_CONCURRENCY no Deployment."
header = ["O que", "Resultado"]
rows = [
  ["`os.cpu_count()` com `--cpus=2`", "14"],
  ["`os.process_cpu_count()` com `--cpus=2`", "14"],
  ["Com `PYTHON_CPU_COUNT=2`", "2"],
  ["Alocar 300 MiB com `-m 100m`", "exit 137, sem MemoryError"],
]
```

## cabe.py

```python
LIMITE = 1024  # MiB
WORKER = 180  # MiB, um worker medido no pico


def veredito(total: int) -> str:
    dif = LIMITE - total
    if dif < 0:
        return "passa do limite: OOMKilled"
    if dif > 256:
        return f"cabe, mas {dif} MiB pagos sem uso"
    return f"cabe, sobram {dif} MiB"


# 29 = 2 x 14 núcleos + 1, contado pelo nó
for workers in (2, 5, 29):
    total = workers * WORKER
    print(f"{workers} workers x {WORKER} = {total}")
    print(f"    {veredito(total)}")
```

```output
2 workers x 180 = 360
    cabe, mas 664 MiB pagos sem uso
5 workers x 180 = 900
    cabe, sobram 124 MiB
29 workers x 180 = 5220
    passa do limite: OOMKilled
```

```notes
2 = "Um valor de exemplo: meça o seu no pico, com a app importada e sob carga."
15 = "A fórmula comum 2 × núcleos + 1, com o `os.cpu_count()` de um nó de 14 núcleos, pede 29."
```

## incidente-oom.log

{{quiz:c3-incident-2}}

# O Go dentro do limite {track=go}

- O Go não tem heap máximo: com GOGC=100 o heap chega a cerca do dobro da memória viva antes da coleta.
- GOMEMLIMIT é um teto suave: o runtime não o tira do cgroup, e ele não solta memória viva.
- Com go 1.25 ou mais no go.mod, o GOMAXPROCS segue a cota de CPU; o NumCPU não.
- OOMKilled, exit 137, é o kernel com SIGKILL: sem panic nem stack.

## ideia.md

```md
# Pergunte quanto cabe no quarto
O Go não tem um teto como o heap máximo da JVM.
O **GC** (Garbage Collector, Coletor de Lixo) roda quando o heap cresce: com o padrão `GOGC=100`, o alvo é cerca do dobro do que está vivo.
`GOMEMLIMIT` (ex.: `900MiB`) faz o GC rodar antes de passar do valor. É um alvo, não uma barreira.
Ele conta a memória do runtime, não o binário nem o que código C aloca: deixe folga.
O `GOMAXPROCS` é quantas threads rodam código Go ao mesmo tempo. Com `go 1.25` ou mais no `go.mod`, o padrão segue a cota: arredonda para cima, mínimo 2 num nó com 2 núcleos ou mais.
```

```notes
3 = "`GOGC` é quanto o heap pode crescer, em %, antes da próxima coleta: menor gasta mais CPU em GC."
4 = "O runtime não lê o limite de memória do cgroup: sem `GOMEMLIMIT`, não há teto."
6 = "O `runtime.NumCPU()` conta os núcleos que o processo pode usar, sem olhar a cota."
```

```panel
kind = "table"
title = "Medido no Go 1.27, host de 14 núcleos"
caption = "Defina `GOMEMLIMIT` no Deployment, abaixo do limite do contêiner."
header = ["O que", "Resultado"]
rows = [
  ["`runtime.NumCPU()` com `--cpus=2`", "14"],
  ["`GOMAXPROCS` com `--cpus=2`", "2"],
  ["`GOMAXPROCS` com `--cpus=0.5`", "2"],
  ["300 MiB vivos, `-m 100m`, `GOMEMLIMIT=80MiB`", "exit 137"],
]
```

## cabe.go

```go
package main

import "fmt"

const limite = 1024 // MiB, do contêiner

// modelo simplificado: com GOGC=100 o heap vai a cerca
// do dobro do vivo antes da próxima coleta
func pico(vivo, gomemlimit int) int {
	alvo := 2 * vivo
	if gomemlimit > 0 { // 0 = sem GOMEMLIMIT
		alvo = min(alvo, gomemlimit)
	}
	return max(alvo, vivo) // o que está vivo não sai
}

func main() {
	for _, c := range []struct{ vivo, gomemlimit int }{
		{300, 0}, {700, 0}, {700, 920}, {1100, 920},
	} {
		p := pico(c.vivo, c.gomemlimit)
		fmt.Printf("vivo %d, GOMEMLIMIT %d: pico %d\n",
			c.vivo, c.gomemlimit, p)
		if p > limite {
			fmt.Println("    passa do limite: OOMKilled")
		} else {
			fmt.Printf("    cabe, sobram %d MiB\n", limite-p)
		}
	}
}
```

```output
vivo 300, GOMEMLIMIT 0: pico 600
    cabe, sobram 424 MiB
vivo 700, GOMEMLIMIT 0: pico 1400
    passa do limite: OOMKilled
vivo 700, GOMEMLIMIT 920: pico 920
    cabe, sobram 104 MiB
vivo 1100, GOMEMLIMIT 920: pico 1100
    passa do limite: OOMKilled
```

```notes
10 = "Com `GOGC=100`, o GC deixa o heap chegar a perto do dobro do que está vivo."
14 = "O `GOMEMLIMIT` não solta o que o programa ainda usa."
```

## incidente-oom.log

{{quiz:c3-incident-3}}

# O Node dentro do limite {track=js-ts}

- O teto padrão do heap no V8 é cerca de metade do limite do cgroup de 1 a 4 GiB. Com 256 MiB ele é de 262 MiB: acima do próprio limite.
- Buffers e memória nativa ficam fora do heap e contam no limite: deixo folga.
- os.cpus() lista os núcleos do nó; os.availableParallelism() segue a cota de CPU.
- "JavaScript heap out of memory" é o V8 desistindo; OOMKilled, exit 137, é o kernel com SIGKILL, sem stack trace.

## ideia.md

```md
# Pergunte quanto cabe no quarto
O **V8** (o motor JavaScript dentro do Node) escolhe o teto do heap pela memória que enxerga.
Num contêiner, isso é o limite do cgroup, não a memória do host.
`--max-old-space-size`, em MiB, define à mão o teto da geração velha.
Cada processo tem o próprio heap: 4 processos multiplicam a conta.
A conta: (heap + fora) × processos ≤ limite.
```

```notes
4 = "Passe sem mexer no ENTRYPOINT: env NODE_OPTIONS=--max-old-space-size=768 no Deployment."
5 = "Um processo filho criado por fork escolhe o próprio teto pelo mesmo limite: com -m 1g, pai e filho tiveram 536 MiB."
```

```panel
kind = "table"
title = "Medido no Node 26.15.0, docker run"
header = ["O que", "Resultado"]
rows = [
  ["Teto padrão do heap, `-m 256m`", "262 MiB"],
  ["Teto padrão do heap, `-m 1g`", "536 MiB"],
  ["`os.cpus().length` com `--cpus=2`", "14"],
  ["`os.availableParallelism()` com `--cpus=2`", "2"],
  ["Alocar 300 MiB em Buffers, `-m 100m`, sem swap", "exit 137, sem erro do JavaScript"],
]
```

## cabe.ts

```typescript
const LIMITE = 1024; // MiB
const FORA = 200; // Buffers, código e pilhas, por processo

function veredito(soma: number): string {
  const dif = LIMITE - soma;
  if (dif < 0) return "passa do limite: OOMKilled";
  if (dif > 256) return `cabe, mas ${dif} MiB pagos sem uso`;
  return `cabe, sobram ${dif} MiB`;
}

// processos e o --max-old-space-size de cada um
const planos: [number, number][] = [
  [1, 512], [1, 768], [1, 920], [4, 512],
];
for (const [processos, heap] of planos) {
  const soma = processos * (heap + FORA);
  console.log(`${processos} x (${heap} + ${FORA}) = ${soma}`);
  console.log(`    ${veredito(soma)}`);
}
```

```output
1 x (512 + 200) = 712
    cabe, mas 312 MiB pagos sem uso
1 x (768 + 200) = 968
    cabe, sobram 56 MiB
1 x (920 + 200) = 1120
    passa do limite: OOMKilled
4 x (512 + 200) = 2848
    passa do limite: OOMKilled
```

```notes
2 = "Um valor de exemplo: meça o seu sob carga, no pico."
13 = "Tetos de heap que se poderiam configurar. O último plano repete o primeiro em 4 processos."
16 = "Cada processo traz o próprio heap e a própria parte fora dele."
```

## incidente-oom.log

{{quiz:c3-incident-4}}

# A JVM dentro do limite {track=kotlin}

- Desde o JDK 10 a JVM lê o limite do cgroup, e o heap máximo padrão é 25% dele.
- Metaspace, pilhas, code cache e buffers diretos ficam fora do heap e contam no mesmo limite: começo com 50 a 75% e deixo folga.
- OutOfMemoryError é a JVM desistindo; OOMKilled, exit 137, é o kernel com SIGKILL, sem linha no log.
- Abaixo de ~1,8 GB ou de 2 CPUs a JVM escolhe o Serial GC (até o JDK 26): confiro com -Xlog:gc.
- `Dispatchers.Default`, das corrotinas, tem tantas threads quantas CPUs a JVM vê, no mínimo 2.

## ideia.md

```md
# Pergunte quanto cabe no quarto
Kotlin no backend roda na **JVM** (Java Virtual Machine, Máquina Virtual Java), que escolhe heap e threads de **GC** (Garbage Collector, Coletor de Lixo) pelo que vê.
Antes do JDK 10 ela via o host: 1 GiB de contêiner num host de 64 GiB ganhava 16 GiB de heap.
Hoje o padrão é **25% do limite** (`MaxRAMPercentage`).
O que fica **fora do heap** também conta no limite.
`Runtime.getRuntime()` mostra o que a JVM vê: `availableProcessors()`, `maxMemory()`, `totalMemory()` e `freeMemory()`.
O padrão desperdiça; 90% estoura no pico.
```

```notes
2 = "Abaixo de 2 CPUs ou ~1,8 GB ela usa o Serial GC: uma thread, tudo parado. O G1 se pede com -XX:+UseG1GC."
4 = "Em contêiner bem pequeno vale o MinRAMPercentage, 50%: 256 MiB dão 126 MiB de heap."
5 = "Meça com -XX:NativeMemoryTracking=summary e jcmd <pid> VM.native_memory."
```

```panel
kind = "table"
title = "Medido no Temurin 21, docker run -m 1g --cpus=2"
caption = "Passe a opção sem mexer no ENTRYPOINT: env JAVA_TOOL_OPTIONS=-XX:MaxRAMPercentage=75 no Deployment."
header = ["O que", "Resultado"]
rows = [
  ["CPUs vistas", "2"],
  ["Memória vista", "1024 MiB"],
  ["Heap máximo, padrão", "247 MiB (25% → 256 MiB)"],
  ["Com MaxRAMPercentage=75", "768 MiB"],
]
```

## cabe.kt

```kotlin
const val LIMITE = 1024 // MiB
const val FORA = 200 // fora do heap

fun veredito(soma: Int): String {
    val dif = LIMITE - soma
    return when {
        dif < 0 -> "passa do limite: OOMKilled"
        dif > 256 -> "cabe, mas $dif MiB pagos sem uso"
        else -> "cabe, sobram $dif MiB"
    }
}

fun main() {
    for (pct in listOf(25, 75, 90)) {
        val heap = LIMITE * pct / 100
        val soma = heap + FORA
        println("$pct%: heap $heap + fora $FORA = $soma")
        println("    ${veredito(soma)}")
    }
}
```

```output
25%: heap 256 + fora 200 = 456
    cabe, mas 568 MiB pagos sem uso
75%: heap 768 + fora 200 = 968
    cabe, sobram 56 MiB
90%: heap 921 + fora 200 = 1121
    passa do limite: OOMKilled
```

```notes
7 = "Só aparece no pico, quando o heap cresce até o máximo."
16 = "O GC só limpa o heap; ele não sabe que o resto conta para o mesmo limite."
```

## incidente-oom.log

{{quiz:c3-incident-5}}

# O C++ dentro do limite {track=c-cpp}

- Passou do limite, o kernel mata o processo (saída 137): não vem exceção e nenhum destrutor roda.
- `std::thread::hardware_concurrency()` conta os núcleos da máquina, não a cota do pod: dimensiono pools por configuração ou pelo `cpu.max`.
- Memória conta quando é escrita: `reserve` sozinho ocupa endereços, não RAM.
- `clear()` esvazia o vector, mas mantém a capacidade.

## ideia.md

```md
# Pergunte quanto cabe no quarto
- O limite é do cgroup: `memory.max` e `cpu.max` em `/sys/fs/cgroup`.
- Não há coletor de lixo: o que o código não libera fica.
- Cada thread custa uma pilha, mais os próprios buffers.
- Tamanho do pool: cota ÷ período, arredondado para cima.
- O código carregado e o cache de arquivo também contam.
```

```panel
kind = "table"
title = "Medido com --cpus=2 --memory=1g"
header = ["O que o programa olhou", "Valor"]
rows = [
  ["`hardware_concurrency()`", "14, os núcleos da máquina"],
  ["`cpu.max`", "`200000 100000`"],
  ["RSS antes e depois de `reserve` de 256 MiB", "6 e 6 MiB"],
  ["RSS depois de escrever os 256 MiB", "262 MiB"],
]
```

## cabe.cpp

```cpp
#include <print>
#include <sstream>
#include <string>

const int LIMITE = 1024;   // MiB
const int BASE = 200;      // o processo parado
const int POR_WORKER = 16; // pilha + buffer

// cpu.max: "cota periodo"
int cpus(const std::string& cpu_max) {
    std::istringstream in(cpu_max);
    int cota = 0, periodo = 0;
    in >> cota >> periodo;
    return (cota + periodo - 1) / periodo;
}

void conta(int workers) {
    int soma = BASE + workers * POR_WORKER;
    int sobra = LIMITE - soma;
    std::println("{} workers: {} + {} x {} = {} MiB", workers, BASE, workers, POR_WORKER, soma);
    if (sobra < 0)
        std::println("    passa do limite: OOMKilled");
    else
        std::println("    cabe, sobram {} MiB", sobra);
}

int main() {
    conta(64); // um por nucleo da maquina
    conta(cpus("200000 100000"));
}
```

```output
64 workers: 200 + 64 x 16 = 1224 MiB
    passa do limite: OOMKilled
2 workers: 200 + 2 x 16 = 232 MiB
    cabe, sobram 792 MiB
```

```notes
14 = "`200000 100000` são 2 CPUs: 200 ms de CPU a cada período de 100 ms."
28 = "Numa máquina de 64 núcleos, é o número que `hardware_concurrency()` daria, qualquer que seja a cota do pod."
```

## incidente-oom.log

{{quiz:c3-incident-6}}

# Descartável e sem estado

- Doze fatores é uma app em muitas cópias, ligadas e desligadas a qualquer hora. Em Java ou Python, quebram III, VI, IX e XI.
- Config e segredo vêm do ambiente, sessão vai para um serviço de apoio, log sai em stdout.
- ENTRYPOINT na forma exec faz a app ser o PID 1 e receber o SIGTERM; na forma shell, o sh engole o sinal.
- O Deployment mantém N pods descartáveis; o Service, um nome estável aos prontos.

## ideia.md

```md
# Carro de locadora, não carro pessoal
Heroku, 2011: muitas cópias, sem máquina de estimação.
- **III** config no ambiente. **VI** sem estado.
- **XI** log é fluxo em stdout.
- **IX** descartável: sobe rápido e, no **SIGTERM** (Signal Terminate, Sinal de Término), termina o que está em andamento.
- O SIGTERM vai para o PID 1. No `ENTRYPOINT` em forma shell (sem colchetes), o PID 1 é o `/bin/sh`, que não repassa o sinal.
No Kubernetes, o **Deployment** mantém N pods e o **Service** dá nome estável (`http://pedidos:8080`), só para pods prontos.
```

```notes
5 = "Boot 3.4+ já usa server.shutdown=graceful; prazo: spring.lifecycle.timeout-per-shutdown-phase. No uvicorn, --timeout-graceful-shutdown."
```

```panel
kind = "table"
title = "Os quatro que mais quebram"
caption = "O V é do mestre de CI/CD."
header = ["Fator", "Quebra assim", "Em Spring Boot / Python"]
rows = [
  ["III", "application-prod.properties no jar; `.env` na imagem", "`SPRING_DATASOURCE_URL` ou `${DB_URL}`; `os.environ[\"DATABASE_URL\"]`"],
  ["VI", "carrinho na HttpSession ou num dict", "Spring Session com Redis"],
  ["IX", "deploy derruba requisições", "graceful + ENTRYPOINT exec"],
  ["XI", "/var/log/app.log", "`logging.structured.format.console=ecs`: **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) em stdout, Boot 3.4+; `logging`: formatter JSON em `StreamHandler(sys.stdout)`"],
]
```

## Dockerfile

{{quiz:c4-trap-1}}

## incidente-email.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Request de CPU vira peso; limit vira cota. Desde o JDK 19 a JVM lê só a cota: sem limit, vê todos os núcleos do nó. O os.cpu_count() do CPython não lê nenhum dos dois.
- Imagem endurecida: usuário numérico, distroless, raiz só leitura com /tmp gravável, sem capabilities.
- Sem shell, planejo a depuração antes: kubectl debug e, em Java, Actuator interno e JFR contínuo.
- Para subir mais rápido: em Java, CDS, cache AOT, CRaC e native image; em Python, .pyc no build e lazy import.

## incidente-cpu.log

{{quiz:c5-incident-1}}

## endurecer.md

```md
# Imagem dura, depuração planejada
- `USER` numérico ou distroless `nonroot` (o `runAsNonRoot` só confere número).
- **Distroless:** sem shell nem gerenciador de pacotes, some a maior parte dos alertas de **CVE** (Common Vulnerabilities and Exposures, Vulnerabilidades e Exposições Comuns).
- `readOnlyRootFilesystem` + `emptyDir` em `/tmp`. `drop ALL` capabilities. `RUN --mount=type=secret`.
- Sem shell: threaddump/heapdump do Actuator em porta de gestão interna, **JFR** (Java Flight Recorder, Gravador de Voo do Java) contínuo, `kubectl debug --target` com imagem de JDK e `jcmd`.
- Em Python: `kubectl debug --target` com o mesmo Python e `SYS_PTRACE`, e `python -m profiling.sampling dump <pid>` (3.15).
- Em Python, extensões em C podem criar as próprias threads.
```

```panel
kind = "table"
title = "Subir mais rápido"
header = ["Opção", "Custo"]
rows = [
  ["**CDS** (Class Data Sharing, Compartilhamento de Dados de Classes), treino com `-Dspring.context.exit=onRefresh`", "um passo no build"],
  ["Cache **AOT** (Ahead-Of-Time, Antes da Hora): JEP 483 no JDK 24, `-XX:AOTCacheOutput` no 25", "mesma JVM e classpath em produção"],
  ["**CRaC** (Coordinated Restore at Checkpoint, Restauração Coordenada no Ponto de Controle)", "JDK com CRaC em Linux; segredos do ambiente vão para o snapshot"],
  ["GraalVM native image", "reflexão com dicas, build longo"],
  ["Python: `.pyc` no build (`uv sync --compile-bytecode`)", "imagem maior"],
  ["Python 3.15: `lazy import`", "erro de import só aparece no primeiro uso"],
  ["Python: checkpoint com **CRIU** (Checkpoint/Restore In Userspace, Checkpoint e Restauração no Espaço do Usuário)", "só Linux, com privilégios extras"],
]
```

```panel
kind = "list"
title = "Nós arm64"
items = [
  "Imagem multiarquitetura: um índice com uma variante por plataforma, na mesma tag. Cada nó baixa a sua.",
  "O bytecode Java é o mesmo. Quebra a biblioteca nativa dentro de uma dependência (codec de compressão, TLS nativo) sem build aarch64, e só quando a classe tenta carregá-la.",
  "Um pacote com código nativo e sem wheel aarch64 é compilado no build da imagem, e falha se ela não tiver compilador.",
]
```
