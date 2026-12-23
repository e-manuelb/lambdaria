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
desc = "No Dockerfile, pom e dependências antes do código, para mudar uma classe não baixar de novo as dependências."

[techniques.entrypoint-exec]
name = "ENTRYPOINT em forma exec"
desc = "Com [\"java\", ...] a JVM é o PID 1 e recebe o SIGTERM; na forma shell, o sh não repassa o sinal."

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
docker run --rm -m 1g --cpus=2 eclipse-temurin:21-jre \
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
4 = "200 ms de CPU a cada 100 ms: 2 CPUs. É a cota que a JVM vai ler no cap. 3."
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
- Por isso pom.xml e dependências vão antes do código, e o jar em camadas do Spring Boot manda ~12 kB em vez de 21 MB.
- Multi-stage entrega só a JRE; o que entra numa camada, inclusive ENV e ARG, fica no histórico da imagem.

## ideia.md

```md
# O que muda pouco embaixo
Cada instrução vira uma **camada**, compartilhada no disco, no registry e na rede. O cache é em cadeia.
Ordem: `pom.xml` e dependências, depois `src`.
O Spring Boot separa o jar em `dependencies`, `spring-boot-loader`, `snapshot-dependencies` e `application` (`java -Djarmode=tools -jar app.jar extract --layers`).
**Multi-stage:** compila com Maven e JDK (Java Development Kit, Kit de Desenvolvimento Java) num estágio e entrega só a **JRE** (Java Runtime Environment, Ambiente de Execução Java).
Quem baixa a imagem lê também os metadados: `ENV` e `ARG` aparecem no `docker history`. Segredo entra só ao rodar o contêiner.
```

```notes
4 = "O antigo -Djarmode=layertools está depreciado."
```

```panel
kind = "bars"
title = "O que vai no push depois de mudar uma classe"
caption = "Medido com docker history, Spring Boot 3.5 com starter-web. Num serviço com JPA e Kafka a de dependências cresce; a de aplicação continua pequena."
unit = "kB"
items = [
  { label = "Jar gordo", value = 20980.0, color = "erro", text = "20,98 MB" },
  { label = "Camada application", value = 12.3, color = "ok", text = "12,3 kB" },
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

# Descartável e sem estado

- Doze fatores é uma app em muitas cópias, ligadas e desligadas a qualquer hora. Em Java quebram III, VI, IX e XI.
- Config e segredo vêm do ambiente, sessão vai para um serviço de apoio, log sai em stdout.
- ENTRYPOINT na forma exec faz a JVM ser o PID 1 e receber o SIGTERM; na forma shell, o sh engole o sinal.
- O Deployment mantém N pods descartáveis; o Service dá um nome estável aos prontos.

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
5 = "server.shutdown=graceful é padrão desde o Boot 3.4; spring.lifecycle.timeout-per-shutdown-phase dá o prazo."
```

```panel
kind = "table"
title = "Os quatro que mais quebram"
caption = "Os outros oito estão na página; o V é do mestre de CI/CD."
header = ["Fator", "Quebra assim", "Em Spring Boot"]
rows = [
  ["III", "application-prod.properties no jar", "`SPRING_DATASOURCE_URL` ou `${DB_URL}`"],
  ["VI", "carrinho na HttpSession", "Spring Session com Redis"],
  ["IX", "deploy derruba requisições", "graceful + ENTRYPOINT exec"],
  ["XI", "/var/log/app.log", "`logging.structured.format.console=ecs`: **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript) em stdout, Boot 3.4+"],
]
```

## Dockerfile

{{quiz:c4-trap-1}}

## incidente-email.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Request de CPU vira peso; limit vira cota. Desde o JDK 19 a JVM lê só a cota: sem limit, ela vê todos os núcleos do nó.
- Imagem endurecida: usuário numérico, distroless, raiz só leitura com /tmp gravável, sem capabilities.
- Sem shell, planejo a depuração antes: Actuator interno, JFR contínuo e kubectl debug.
- Para subir mais rápido, do barato ao caro: CDS, cache AOT, CRaC e native image.

## incidente-cpu.log

{{quiz:c5-incident-1}}

## endurecer.md

```md
# Imagem dura, depuração planejada
- `USER` numérico ou distroless `nonroot` (o `runAsNonRoot` só confere número).
- **Distroless:** sem shell nem gerenciador de pacotes, some a maior parte dos alertas de **CVE** (Common Vulnerabilities and Exposures, Vulnerabilidades e Exposições Comuns).
- `readOnlyRootFilesystem` + `emptyDir` em `/tmp`. `drop ALL` capabilities. `RUN --mount=type=secret`.
- Sem shell: threaddump/heapdump do Actuator em porta de gestão interna, **JFR** (Java Flight Recorder, Gravador de Voo do Java) contínuo, `kubectl debug --target` com imagem de JDK e `jcmd`.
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
]
```

```panel
kind = "list"
title = "Nós arm64"
items = [
  "Imagem multiarquitetura: um índice com uma variante por plataforma, na mesma tag. Cada nó baixa a sua.",
  "O bytecode Java é o mesmo. Quebra a biblioteca nativa dentro de uma dependência (codec de compressão, TLS nativo) sem build aarch64, e só quando a classe tenta carregá-la.",
]
```
