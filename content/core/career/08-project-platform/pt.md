+++
title = "Projeto: contêiner, Kubernetes e CI/CD"
npc = "Amara Nwosu"
hello = [
  "Sala dos servidores. Cuidado com os cabos, e com os padrões.",
  "Os padrões escolhem o seu heap, o seu GC e as suas réplicas. A menos que você mesmo escolha.",
]
after = "Cada flag posta de propósito é uma resposta que você sabe defender."

[techniques.ask-for-g1]
name = "Pedir o G1"
desc = "Abaixo de 2 CPUs ou de 1.792 MB a JVM escolhe o Serial; num pod pequeno, ponha -XX:+UseG1GC de propósito."

[techniques.hpa-owns-replicas]
name = "HPA é dono das réplicas"
desc = "Com HPA, tire o replicas do Deployment; senão cada kubectl apply volta o número de pods."

[techniques.pin-actions-by-sha]
name = "Action fixada por SHA"
desc = "O uses: aponta para o SHA completo do commit, com a versão num comentário; uma tag pode ser movida, um SHA não."
+++

# A JVM dentro do pod

- Imagem final: só o JRE e o jar em camadas, rodando com UID numérico.
- Sem flag: heap = 25% do limite (247 MB em 1 GB). MaxRAMPercentage=75 dá 742 MB.
- Abaixo de 2 CPUs ou 1.792 MB a JVM escolhe o Serial: peça o G1 e fixe o ActiveProcessorCount.
- O kernel mata pelo contêiner inteiro, não pelo heap: -Xmx fixo perto do limite dá OOMKilled.

## ideia.md

```md
# A JVM dentro do pod
Build em estágios: a imagem final leva só o **JRE** (Java Runtime Environment, Ambiente de Execução Java) e o jar em camadas.
Roda com **UID** (User ID, Identificador de Usuário) numérico: `USER 10001`, não root.
Sem flags, a **JVM** (Java Virtual Machine, Máquina Virtual Java) dá ao heap 25% do limite do contêiner.
Use `-XX:MaxRAMPercentage=75`, nunca um `-Xmx` fixo: perto do limite ele causa OOMKilled (Out Of Memory killed, morto por falta de memória) com heap sobrando.
Abaixo de 2 **CPUs** (Central Processing Units, Unidades Centrais de Processamento) ou 1.792 MB a JVM escolhe o Serial: peça `-XX:+UseG1GC`.
Sem limite de CPU a JVM enxerga o nó todo: fixe `-XX:ActiveProcessorCount=2`.
```

```notes
2 = "Mudança de casa: a betoneira fica. As dependências vão no fundo do caminhão: mudam menos."
3 = "O `runAsNonRoot` só confere UID numérico. Com nome, o Kubernetes não consegue verificar."
4 = "Fora do contêiner seriam 25% da RAM da máquina."
```

```panel
kind = "table"
title = "Medido num contêiner, JDK (Java Development Kit, Kit de Desenvolvimento Java) 25.0.4"
caption = "Copy e MarkSweepCompact são os nomes do coletor Serial."
header = ["Limite", "Flags", "CPUs", "Heap máx.", "Coletor"]
rows = [
  ["1 GB, 0,5 CPU", "nenhuma", "1", "247 MB", "Serial"],
  ["1 GB, 0,5 CPU", "MaxRAMPercentage=75", "1", "742 MB", "Serial"],
  ["1 GB, 0,5 CPU", "75 + ActiveProcessorCount=2", "2", "742 MB", "Serial"],
  ["2 GB, 2 CPUs", "MaxRAMPercentage=75", "2", "1.536 MB", "G1"],
  ["1 GB, 0,5 CPU", "75 + ActiveProcessorCount=2 + UseG1GC", "2", "768 MB", "G1"],
]
```

## Ergonomics.java

```java
public class Ergonomics {
    // server-class: 2+ CPUs and 1792+ MB, else Serial
    static String gc(int cpus, int mb, boolean g1) {
        if (g1) return "G1 (asked for)";
        boolean server = cpus >= 2 && mb >= 1792;
        return server ? "G1" : "Serial";
    }

    static void pod(String flags, int cpus, int mb,
                    boolean g1) {
        System.out.printf("%-17s %d CPU %4d MB -> %s%n",
            flags, cpus, mb, gc(cpus, mb, g1));
    }

    public static void main(String[] args) {
        pod("(none)", 1, 1024, false);
        pod("ProcessorCount=2", 2, 1024, false);
        pod("(none), 2G pod", 2, 2048, false);
        pod("+UseG1GC", 2, 1024, true);
    }
}
```

```output
(none)            1 CPU 1024 MB -> Serial
ProcessorCount=2  2 CPU 1024 MB -> Serial
(none), 2G pod    2 CPU 2048 MB -> G1
+UseG1GC          2 CPU 1024 MB -> G1 (asked for)
```

```notes
5 = "É o limiar que a JVM usa para se considerar máquina servidor."
21 = "Ver 2 CPUs não basta: a memória segue abaixo do limiar."
```

## incidente-oom.log

{{quiz:c1-incident-1}}

# Python dentro do pod {track=python}

- Imagem final: o runtime do Python e o ambiente virtual já instalado, rodando com UID numérico.
- O GIL deixa uma thread por vez executar Python em cada processo: para usar mais CPU, rode mais de um processo.
- Cada worker é um processo com memória própria: a conta do limite soma todos.
- os.cpu_count e os.process_cpu_count não enxergam a cota de CPU do contêiner: diga o número de workers.

## ideia.md

```md
# Python dentro do pod
Build em estágios: a imagem final leva o Python e o **venv** (virtual environment, ambiente virtual) com as dependências, sem compilador nem cache do pip.
Roda com **UID** (User ID, Identificador de Usuário) numérico: `USER 10001`, não root.
O **GIL** (Global Interpreter Lock, Trava Global do Interpretador) limita cada processo a uma thread executando Python por vez: a escala de CPU vem de processos (workers).
A cota de CPU do pod não aparece em `os.cpu_count()` nem em `os.process_cpu_count()`: defina `--workers` (ou `WEB_CONCURRENCY`, que o uvicorn lê) e, se o código conta CPUs, `PYTHON_CPU_COUNT`.
Cada worker carrega a aplicação inteira: some a memória de todos antes de escolher o limite.
Com `PYTHONUNBUFFERED=1` o log sai na hora, mesmo quando a saída é um pipe.
```

```notes
2 = "Mudança de casa: a betoneira fica. O compilador fica no estágio de build."
3 = "O `runAsNonRoot` só confere UID numérico. Com nome, o Kubernetes não consegue verificar."
5 = "O `PYTHON_CPU_COUNT` existe desde o CPython 3.13. Sem limite e sem ele, o Python vê as CPUs do nó."
```

## workers.py

```python
LIMITE_MB = 768
BASE_MB = 40     # valores de exemplo
WORKER_MB = 130  # aplicação carregada em um worker


def memoria(workers: int) -> int:
    return BASE_MB + workers * WORKER_MB


for workers in (1, 2, 4, 8):
    total = memoria(workers)
    estado = "cabe" if total <= LIMITE_MB else "não cabe"
    print(f"{workers} workers: {total} MB, {estado}")

maximo = (LIMITE_MB - BASE_MB) // WORKER_MB
print(f"máximo de workers: {maximo}")
```

```output
1 workers: 170 MB, cabe
2 workers: 300 MB, cabe
4 workers: 560 MB, cabe
8 workers: 1080 MB, não cabe
máximo de workers: 5
```

```notes
3 = "Meça o RSS (Resident Set Size, memória residente) de um worker real, sob carga."
7 = "Memória cresce em linha reta com os workers."
```

## incidente-oom.log

{{quiz:c1-incident-2}}

# Liveness reinicia, readiness tira do tráfego

- Liveness pergunta "este processo quebrou sem conserto?": falhou, o kubelet reinicia o contêiner. Readiness pergunta "devo receber tráfego agora?": falhou, o pod sai do Service e continua rodando.
- A liveness nunca olha o banco nem outro sistema externo: com o banco fora, todos os pods reiniciariam juntos e voltariam abrindo conexões ao mesmo tempo.
- A startup probe dá tempo para a aplicação subir antes de a liveness começar a contar.
- Pôr o banco na readiness é escolha de ADR: com ele, o cliente vê recusa na borda; sem ele, o erro sobe e o circuit breaker trata.

## ideia.md

```md
# Três probes, três efeitos
**Liveness** reinicia o contêiner. **Readiness** tira o pod do Service. **Startup** espera a subida.
A liveness só olha o estado interno, nunca o banco.
No Spring Boot: `/actuator/health/liveness` e `/actuator/health/readiness`, expostos por **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto).
O banco na readiness é escolha de um **ADR** (Architecture Decision Record, Registro de Decisão de Arquitetura).
```

```notes
3 = "Condomínio: o porteiro (Service, readiness) barra visita na porta quebrada; o zelador (kubelet, liveness) conserta. Elevador quebrado não é motivo para arrombar todos os apartamentos."
4 = "O `/actuator/health` sem sufixo agrega todos os indicadores, inclusive o do banco."
```

```python name=ideia.md
# Três probes, três efeitos
**Liveness** reinicia o contêiner. **Readiness** tira o pod do Service. **Startup** espera a subida.
A liveness só olha o estado interno, nunca o PostgreSQL.
No FastAPI quem escreve `/health/live` e `/health/ready` é você: duas rotas, duas perguntas.
Uma chamada que bloqueia dentro de um handler `async def` trava o laço de eventos, e até a probe fica na fila.
O banco na readiness é escolha de um **ADR** (Architecture Decision Record, Registro de Decisão de Arquitetura).
```

```notes
3 = "Condomínio: porteiro (Service, readiness) barra visitas à porta quebrada; zelador (kubelet, liveness) a conserta."
5 = "Driver bloqueante pede `def`: o FastAPI usa um pool de threads."
```

```panel
kind = "table"
title = "Três probes"
header = ["Probe", "Pergunta", "Se falhar", "Caminho no Spring"]
rows = [
  ["Liveness", "Quebrou sem conserto?", "Reinicia o contêiner", "/actuator/health/liveness"],
  ["Readiness", "Devo receber tráfego agora?", "Sai do Service, segue rodando", "/actuator/health/readiness"],
  ["Startup", "Já terminou de subir?", "Reinicia após 24 x 5 s", "/actuator/health/liveness"],
]
```

## Probes.java

```java
public class Probes {
    static final int PERIOD = 10, LIMIT = 3, POOL = 10;
    static final int DOWN = 40; // DB out from 0 to 40 s

    // second when liveness kills the pod, or -1
    static int killedAt(boolean looksAtDb) {
        int fails = 0;
        for (int t = PERIOD; t <= DOWN; t += PERIOD) {
            boolean ok = !looksAtDb || t >= DOWN;
            fails = ok ? 0 : fails + 1;
            if (fails == LIMIT) return t;
        }
        return -1;
    }

    public static void main(String[] args) {
        System.out.println("A: liveness checks the DB");
        int k = killedAt(true);
        for (int p = 1; p <= 3; p++)
            System.out.println("pod-" + p
                + " restarted at " + k + " s");
        System.out.println("at " + (k + 1)
            + " s: 3 pods x " + POOL + " conns = "
            + 3 * POOL + " at once");
        System.out.println("B: liveness internal,"
            + " readiness checks the DB");
        int n = killedAt(false) < 0 ? 0 : 3;
        System.out.println("restarts: " + n);
        System.out.println("out of Service "
            + PERIOD + " s to " + DOWN + " s");
    }
}
```

```output
A: liveness checks the DB
pod-1 restarted at 30 s
pod-2 restarted at 30 s
pod-3 restarted at 30 s
at 31 s: 3 pods x 10 conns = 30 at once
B: liveness internal, readiness checks the DB
restarts: 0
out of Service 10 s to 40 s
```

```notes
11 = "Período x limite = 30 s até reiniciar."
24 = "São essas 30 conexões que derrubam o primário recém-promovido."
```

```python name=sondas.py
PERIODO, LIMITE, POOL = 10, 3, 10
FORA = 40  # banco fora de 0 a 40 s


# segundo em que a liveness mata o pod, ou -1
def morto_em(olha_o_banco: bool) -> int:
    falhas = 0
    for t in range(PERIODO, FORA + 1, PERIODO):
        ok = not olha_o_banco or t >= FORA
        falhas = 0 if ok else falhas + 1
        if falhas == LIMITE:
            return t
    return -1


print("A: a liveness consulta o banco")
k = morto_em(True)
for p in (1, 2, 3):
    print(f"pod-{p} reiniciado em {k} s")
print(f"em {k + 1} s: 3 pods x {POOL} conexões = {3 * POOL} juntas")
print("B: liveness interna, readiness consulta o banco")
reinicios = 0 if morto_em(False) < 0 else 3
print(f"reinícios: {reinicios}")
print(f"fora do Service de {PERIODO} s a {FORA} s")
```

```output
A: a liveness consulta o banco
pod-1 reiniciado em 30 s
pod-2 reiniciado em 30 s
pod-3 reiniciado em 30 s
em 31 s: 3 pods x 10 conexões = 30 juntas
B: liveness interna, readiness consulta o banco
reinícios: 0
fora do Service de 10 s a 40 s
```

```notes
8 = "Período x limite = 30 s até reiniciar."
21 = "São essas 30 conexões que derrubam o primário recém-promovido."
```

```panel
kind = "text"
title = "Modelo simplificado"
lines = [
  "O manifesto tem outros números (liveness a cada 10 s, readiness a cada 5 s). Aqui só o efeito importa.",
]
```

```panel
kind = "table"
track = "python"
title = "Três probes no FastAPI"
header = ["Probe", "Rota"]
rows = [
  ["Liveness", "/health/live"],
  ["Readiness", "/health/ready"],
  ["Startup", "/health/live"],
]
```

## incidente-liveness.log

{{quiz:c2-incident-1}}

# Desligar sem perder requisição

- O pod sai dos endpoints ao mesmo tempo em que o desligamento começa; o preStop de 10 s segura o SIGTERM até o tráfego parar de chegar.
- O SIGTERM inicia o desligamento gracioso do Spring, que termina as requisições em andamento com um timeout por fase: web, listeners Kafka, relay.
- O terminationGracePeriodSeconds conta desde o início do preStop e precisa cobrir preStop mais todas as fases; senão chega o SIGKILL no meio.
- O ENTRYPOINT na forma exec faz a aplicação ser o PID 1 e receber o SIGTERM; na forma shell, o sh engole o sinal.
- Rolling update com maxUnavailable 0, provado com k6 rodando durante um rollout restart: zero erros.

## ideia.md

```md
# Desligar em ordem
Rolling update com `maxUnavailable: 0`: a capacidade nunca cai.
Sair dos endpoints é assíncrono: o `preStop` dorme 10 s para o tráfego parar antes.
Depois o **SIGTERM** (signal terminate, sinal de término): o Spring drena por fase, `timeout-per-shutdown-phase` de 20 s (padrão 30).
O grace period conta desde o início do preStop: 60 s no manifesto (padrão 30). Passou, vem o **SIGKILL** (signal kill, sinal de morte imediata).
O `ENTRYPOINT ["java", ...]` na forma exec faz o java ser o **PID** (Process ID, Identificador de Processo) 1 e receber o sinal.
```

```notes
4 = "Vale POR FASE: some os piores casos de todas."
```

```python name=ideia.md
# Desligar em ordem
Rolling update com `maxUnavailable: 0`: a capacidade nunca cai.
Sair dos endpoints é assíncrono: o `preStop` dorme 10 s para o tráfego parar antes.
Depois o **SIGTERM** (signal terminate, sinal de término): o uvicorn para de aceitar conexões, espera as requisições em andamento e roda o fim do `lifespan`, onde o relay e o consumidor param.
`--timeout-graceful-shutdown 20` limita a espera; por padrão não há limite.
O grace period conta desde o início do preStop: 60 s no manifesto (padrão 30). Passou, vem o **SIGKILL** (signal kill, sinal de morte imediata).
`CMD ["uvicorn", ...]` na forma exec faz o uvicorn ser o **PID** (Process ID, Identificador de Processo) 1 e receber o sinal.
```

```notes
4 = "A espera das requisições e o fim do lifespan vêm um depois do outro: some os dois."
7 = "Vale para quem é PID 1: o processo que recebe o sinal precisa ser o servidor, ou repassá-lo."
```

```panel
kind = "flow"
track = "java"
title = "Do kubectl rollout ao SIGKILL"
steps = [
  "Pod marcado Terminating",
  ["Sai dos endpoints", "em paralelo, leva alguns s"],
  ["preStop 10 s", "tráfego para de chegar"],
  ["SIGTERM", "Spring para de aceitar conexões"],
  ["Fases do Spring", "web, Kafka, relay"],
  ["SIGKILL", "só se passar do grace period"],
]
```

```panel
kind = "flow"
track = "python"
title = "Do kubectl rollout ao SIGKILL"
steps = [
  "Pod marcado Terminating",
  ["Sai dos endpoints", "em paralelo, leva alguns s"],
  ["preStop 10 s", "tráfego para de chegar"],
  ["SIGTERM", "uvicorn para de aceitar conexões"],
  ["Fim do lifespan", "consumidor e relay"],
  ["SIGKILL", "só se passar do grace period"],
]
```

## Desligamento.java

```java
public class Desligamento {
    static void run(String name, int pre, int ep,
                    int req, int tps, int other,
                    int grace) {
        int sigterm = Math.min(pre, grace);
        int drained = sigterm + Math.min(req, tps);
        int end = drained + other;
        System.out.print(name + ": ");
        if (ep > sigterm)
            System.out.println("refused between "
                + sigterm + " s and " + ep + " s");
        else if (end > grace)
            System.out.println("SIGKILL at " + grace
                + " s, shutdown needed " + end + " s");
        else
            System.out.println("SIGTERM " + sigterm
                + " s, done " + end + " s, "
                + (grace - end) + " s to spare");
    }

    public static void main(String[] args) {
        run("manifest", 10, 3, 2, 20, 3, 60);
        run("preStop 0", 0, 3, 2, 20, 3, 60);
        run("req 15, other 25", 10, 3, 15, 20, 25, 45);
    }
}
```

```output
manifest: SIGTERM 10 s, done 15 s, 45 s to spare
preStop 0: refused between 0 s and 3 s
req 15, other 25: SIGKILL at 45 s, shutdown needed 50 s
```

```notes
5 = "O grace conta desde o início, inclusive o preStop."
9 = "Valor ilustrativo: no seu cluster, meça com k6."
```

```python name=desligamento.py
def rodar(nome, pre, ep, req, tps, outros, grace):
    sigterm = min(pre, grace)
    drenado = sigterm + min(req, tps)
    fim = drenado + outros
    print(f"{nome}: ", end="")
    if ep > sigterm:
        print(f"recusadas entre {sigterm} s e {ep} s")
    elif fim > grace:
        print(f"SIGKILL em {grace} s, o fim precisava de {fim} s")
    else:
        print(f"SIGTERM {sigterm} s, fim {fim} s, "
              f"sobram {grace - fim} s")


rodar("manifesto", 10, 3, 2, 20, 3, 60)
rodar("preStop 0", 0, 3, 2, 20, 3, 60)
rodar("req 15, outros 25", 10, 3, 15, 20, 25, 45)
```

```output
manifesto: SIGTERM 10 s, fim 15 s, sobram 45 s
preStop 0: recusadas entre 0 s e 3 s
req 15, outros 25: SIGKILL em 45 s, o fim precisava de 50 s
```

```notes
2 = "O grace conta desde o início, inclusive o preStop."
15 = "Valores ilustrativos: no seu cluster, meça com k6."
```

## armadilha.dockerfile

{{quiz:c3-trap-1}}

# Quem manda no número: HPA, tag e pipeline

- Com HPA, o Deployment não tem replicas: o HPA é o dono, e escala pelo percentual do request de CPU; sem request, ele não age.
- Memória com limite igual ao request; CPU com request e sem limite, para a aplicação não sofrer throttling na subida.
- O CI testa todo PR; só o merge na main publica a imagem com a tag sha-<commit>, nunca latest, então o rollback é a tag anterior.
- O token começa com permissions: {} e cada job pede só o que usa: só o job da imagem tem packages: write.
- As actions são fixadas pelo SHA completo, com o Dependabot propondo o novo; uma tag pode ser movida, um SHA não.

## ideia.md

```md
# Nada muda sem você decidir
O **HPA** (Horizontal Pod Autoscaler, Escalonador Horizontal de Pods) é dono das réplicas, não o Deployment.
A utilização é % do request de CPU: 500m a 70% são 350m.
Memória: limite = request. CPU: request, sem limite.
O **CI** (Continuous Integration, Integração Contínua) testa cada **PR** (Pull Request, Pedido de Integração); só a main publica `sha-<commit>`.
`permissions: {}` no topo; `packages: write` só no job da imagem.
Fixe as actions pelo **SHA** (Secure Hash Algorithm, Algoritmo de Hash Seguro) completo e use o Dependabot. Nada de `pull_request_target` com código de fork.
```

```notes
5 = "Com latest o rollout não percebe a imagem nova e o rollback não tem para onde voltar."
7 = "Fábrica: cada lote tem número, cada ferramenta tem lacre. A tag é etiqueta que se descola; o SHA é o lacre."
```

```panel
kind = "table"
title = "Job | dispara em | permissões"
header = ["Job", "Dispara em", "Permissões"]
rows = [
  ["testes", "PR e main", "contents: read"],
  ["manifestos", "PR e main", "contents: read"],
  ["imagem", "só push na main", "contents: read + packages: write"],
]
```

## armadilha.yaml

{{quiz:c4-trap-1}}

## incidente-action.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- CPU é comprimível: faltou, fica lenta (throttling do CFS). Memória não: passou do limite, OOMKilled. Por isso só a memória tem limite.
- OOMKilled com heap folgado: comparo o working set do contêiner com o heap e acho a parte que cresceu (no Java, com o NMT); corrijo baixando o teto do heap (MaxRAMPercentage) ou subindo o limite.
- Um operador é um controller com CRDs: conhecimento de operação em código. No projeto ficam no cluster para aprender estado no Kubernetes; numa empresa pequena eu usaria o serviço gerenciado, e isso está no ADR.
- No failover do PostgreSQL as conexões do pool quebram e algumas requisições falham, nenhum pod reinicia, e o outbox garante que nenhum evento se perde.

## recursos.md

```md
# Comprimível e não comprimível
CPU é comprimível; memória não. Por isso a memória tem limite e a CPU não.
O **CFS** (Completely Fair Scheduler, Escalonador Completamente Justo) corta a CPU em janelas curtas: um runtime com JIT, como a JVM, sofre na subida (**JIT**, Just-In-Time, compilador na hora, e carga de classes) e no GC (Garbage Collector, Coletor de Lixo).
O request de CPU ainda garante fatia, escolhe o nó e é a base do HPA.
Exceção: cluster multi-time com cota rígida.
```

```panel
kind = "table"
title = "CPU x Memória"
header = ["", "Quando falta", "Neste projeto"]
rows = [
  ["CPU", "Fica lenta (throttling)", "Request, sem limite"],
  ["Memória", "OOMKilled", "Limite = request"],
]
```

## incidente-throttling.log

{{quiz:c5-incident-1}}

## memoria-fora-do-heap.md

```md
# Memória fora do heap
Compare o working set do contêiner (`container_memory_working_set_bytes`) com o heap.
No Java, o **NMT** (Native Memory Tracking, Rastreamento de Memória Nativa) detalha: Heap, Class, Thread, Code, GC, Other.
```

```python name=ideia.md
# Memória fora do heap
Compare o working set do contêiner (`container_memory_working_set_bytes`) com o que o `tracemalloc` mostra.
O `tracemalloc` conta o que passa pelo alocador do Python.
```

```panel
kind = "list"
track = "java"
title = "Comandos (Java)"
items = [
  "`-XX:NativeMemoryTracking=summary`",
  "`jcmd 1 VM.native_memory summary`",
  "Use uma imagem de depuração: o JRE não traz o jcmd.",
]
```

```panel
kind = "list"
track = "python"
title = "Comandos (Python)"
items = [
  "`PYTHONTRACEMALLOC=1` liga o rastreio desde o início.",
  "`tracemalloc.take_snapshot().statistics(\"lineno\")` lista as linhas que mais alocam.",
]
```

## incidente-failover.log

{{quiz:c5-incident-2}}
