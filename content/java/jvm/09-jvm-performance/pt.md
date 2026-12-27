+++
title = "Performance da JVM"
npc = "Engenheira Dalva Manômetro"
hello = [
  "Caldeira chiando? Ninguém aqui mexe em válvula no chute.",
  "Primeiro eu leio o manômetro. Depois acho o cano entupido. Só então aperto a porca.",
]
after = "Mede, prova, muda uma coisa e mede de novo. A caldeira agradece."

[techniques.measure-first]
name = "Medir antes de mexer"
desc = "RED nos sintomas, USE nos recursos; CPU baixa com latência alta é espera, e pede thread dump."

[techniques.flame-graph]
name = "Caixa larga no flame graph"
desc = "A largura é a fração das amostras com o método na pilha; a caixa mais larga é o suspeito."

[techniques.max-ram-percentage]
name = "Heap pelo MaxRAMPercentage"
desc = "No contêiner o heap padrão é 25% do limite; use 50 a 75% e deixe folga para a memória fora do heap."
+++

# Medir antes de mexer

- RED mostra o sintoma por endpoint e o horário do deploy. USE acha o recurso no limite: CPU, heap, pool do Tomcat, pool do Hikari.
- Latência alta com CPU baixa é fila: as threads esperam, não calculam. Pede thread dump e métricas dos pools, não profiler de CPU.
- Cada sintoma tem a ferramenta que prova. Mudo uma coisa por vez e meço com a mesma carga.

## ideia.md

```md
# Mede, prova, muda uma coisa
- O alerta diz "acima do **SLO** (Service Level Objective, Objetivo de Nível de Serviço)". Antes de mexer na **JVM** (Java Virtual Machine, Máquina Virtual Java), meça.
- Médico mede antes de receitar. Remédio sem exame esconde a doença.
- **RED** (Rate, Errors, Duration: taxa, erros e duração em p50 e p99), por endpoint, mostra o sintoma.
- **USE** (Utilization, Saturation, Errors: utilização, saturação e erros) acha o recurso no limite: **CPU** (Central Processing Unit, Unidade Central de Processamento), heap, pools.
- Latência = espera na fila + trabalho. Em Java o gargalo raramente é a CPU.
- Só então escolho a ferramenta que prova.
```

```notes
5 = "Hikari com conexões pendentes e Tomcat com todas as threads ocupadas são saturação, mesmo com CPU a 20%."
```

```panel
kind = "table"
title = "Sintoma, evidência, ferramenta"
header = ["Sintoma", "Evidência", "Ferramenta"]
rows = [
  ["CPU alta", "CPU do processo", "profiler, flame graph"],
  ["Picos periódicos", "pausas no log do coletor", "`-Xlog:gc*`"],
  ["Memória não volta", "piso do heap subindo", "histogramas, heap dump"],
  ["CPU baixa, latência alta", "threads esperando", "thread dump, métricas dos pools"],
  ["Pod reinicia com 137", "memória do processo acima do limite", "heap máximo, **NMT** (Native Memory Tracking, Rastreamento de Memória Nativa)"],
]
```

## Fila.java

```java
import java.lang.management.ManagementFactory;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicLong;

public class Fila {
    public static void main(String[] args)
            throws Exception {
        var mx = ManagementFactory.getThreadMXBean();
        var pool = Executors.newFixedThreadPool(2);
        var cpu = new AtomicLong();
        long chegada = System.nanoTime();
        List<Future<Long>> fs = new ArrayList<>();

        for (int i = 0; i < 8; i++) {
            fs.add(pool.submit(() -> {
                long c0 = mx.getCurrentThreadCpuTime();
                Thread.sleep(500); // o banco
                cpu.addAndGet(
                    mx.getCurrentThreadCpuTime() - c0);
                long ms = (System.nanoTime() - chegada)
                    / 1_000_000;
                return Math.round(ms / 500.0) * 500;
            }));
        }
        var lat = new ArrayList<Long>();
        for (var f : fs) lat.add(f.get());
        pool.shutdown();
        Collections.sort(lat);

        System.out.println("latência (ms): " + lat);
        System.out.println("CPU das workers: ~"
            + Math.round(cpu.get() / 1e7) * 10 + " ms");
    }
}
```

```output
latência (ms): [500, 500, 1000, 1000, 1500, 1500, 2000, 2000]
CPU das workers: ~0 ms
```

```notes
10 = "É o pool do Hikari ou do Tomcat em miniatura."
17 = "Tempo de CPU conta só o que a thread calculou. Esperar não gasta CPU."
```

```panel
kind = "text"
title = "A mensagem"
lines = [
  "A latência quadruplicou e a CPU nem se mexeu: o tempo foi fila.",
]
```

## incidente-p99.log

{{quiz:c1-incident-1}}

# Onde a CPU vai: flame graph

- O profiler de amostragem fotografa a pilha várias vezes por segundo. O JFR vem na JVM e liga em produção.
- No flame graph, a caixa é um método, a largura é a fração das amostras, quem chama fica embaixo, e o eixo x não é tempo.
- Procuro o platô largo e desço até o meu método. Profiler de CPU só vê quem calcula: para espera, wall-clock.
- Em produção deixo o JFR gravando e faço `JFR.dump` quando o alerta toca.

## ideia.md

```md
# Fotos do escritório
- O profiler tira várias fotos da pilha por segundo e soma. Se 40% das fotos mostram a fila da impressora, a impressora é o problema.
- O **JFR** (JDK Flight Recorder, Gravador de Voo do JDK) vem na JVM e foi feito para ligar em produção.
- No flame graph, a caixa é um método, e a largura é a fração das amostras.
- O eixo x não é tempo. Quem chama fica embaixo.
- Procure o platô largo e desça. A lista de hot methods mostra só o topo da pilha.
- O profiler de CPU só fotografa quem está calculando. Para ver quem espera (banco, lock), o modo é o **wall-clock**, que fotografa as threads paradas também.
```

```notes
5 = "Ler da esquerda para a direita como linha do tempo é o erro clássico de entrevista."
```

```panel
kind = "bars"
title = "Amostras reais do laboratório (747)"
caption = "Largura = fração das amostras. A ordem horizontal não é tempo."
unit = "amostras"
items = [
  { label = "ServicoLento.atender", value = 728.0, color = "acento" },
  { label = "Pattern.compile", value = 381.0, color = "erro", text = "381 (51%)" },
  { label = "Matcher.find", value = 323.0, color = "fn", text = "323 (43%)" },
  { label = "Long.parseLong", value = 19.0, color = "ok" },
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-blackfriday.log

{{quiz:c2-incident-1}}

# Memória que não volta

- O sinal é o piso do heap subindo. Heap quase todo vivo vira espiral de GC: o serviço fica lento muito antes do OutOfMemoryError.
- Dois histogramas com intervalo mostram o que cresce. O heap dump mostra quem segura: tamanho retido e caminho até a raiz.
- A mensagem do OutOfMemoryError diz a área. Aumentar o heap num vazamento só adia a queda.

## ideia.md

```md
# O armazém que só enche
- O **GC** (Garbage Collector, Coletor de Lixo) libera cada vez menos: o **piso** do heap, o uso logo depois da coleta, sobe.
- Heap quase todo vivo vira **espiral**: coletas seguidas que liberam quase nada. Lento muito antes do **OOM** (Out Of Memory, Sem Memória).
- Dois histogramas, com intervalo, mostram o que cresce. Grande numa foto só não prova nada.
- O heap dump mostra quem segura: tamanho retido e caminho até a raiz.
- A mensagem do OutOfMemoryError diz a área que acabou, e nem toda é o heap: `Metaspace` são as classes, `unable to create native thread` vem do sistema operacional.
- Em produção, deixe `-XX:+HeapDumpOnOutOfMemoryError` ligado, num volume com espaço.
```

```notes
3 = "Se o piso sobe por vazamento, subir o heap só adia a espiral."
5 = "O mestre do GC explica por que um static segura tudo. Aqui é provar quem segura."
```

```panel
kind = "bars"
title = "Old gen em uso, a cada segundo (saída real)"
caption = "Num serviço saudável oscila. Aqui só sobe."
unit = "MB"
items = [
  { label = "0 s", value = 1.2, color = "ok", text = "1,2" },
  { label = "1 s", value = 24.9, color = "num", text = "24,9" },
  { label = "2 s", value = 71.7, color = "num", text = "71,7" },
  { label = "3 s", value = 141.5, color = "erro", text = "141,5" },
  { label = "4 s", value = 182.1, color = "erro", text = "182,1" },
]
```

## incidente-gc.log

{{quiz:c3-incident-1}}

## incidente-histograma.log

{{quiz:c3-incident-2}}

# A JVM dentro do contêiner

- A JVM lê o limite do contêiner e usa só 25% como heap máximo. Configuro `MaxRAMPercentage` entre 50 e 75, deixando folga para o que fica fora do heap.
- OutOfMemoryError é dentro da JVM, com stack trace. OOMKilled é o kernel matando o processo, código 137, sem nada no log. Aumentar o heap piora o segundo.
- Com menos de 2 CPUs ou 1792 MB, a JVM 21 escolhe Serial. Declaro o coletor e confiro com `PrintFlagsFinal`.

## ideia.md

```md
# O quarto alugado
- Por padrão, a JVM usa só 25% do limite do contêiner como heap máximo: num pod de 2 GB, 512 MB.
- A mobília é o heap. Ponha `MaxRAMPercentage` entre 50 e 75 e deixe chão para você passar.
- Fora do heap: metaspace, stacks das threads, code cache do **JIT** (Just-In-Time, Bem na Hora), estruturas do GC e buffers diretos do **NIO** (New I/O, Nova Entrada e Saída) e do Netty.
- Passou do limite: o kernel mata o processo com **SIGKILL** (Signal Kill, Sinal de Encerramento Forçado), o código 137, sem nada no log.
- Menos de 2 CPUs ou 1792 MB: a JVM 21 escolhe o Serial, não o **G1** (Garbage-First, Lixo Primeiro).
- A memória fora do heap se mede com o NMT, não no chute.
```

```notes
4 = "300 threads do Tomcat com ~1 MB de stack cada já são ~300 MB fora do heap."
```

```panel
kind = "table"
title = "OutOfMemoryError e OOMKilled"
header = ["", "OutOfMemoryError", "OOMKilled"]
rows = [
  ["Quem mata", "a JVM", "o kernel"],
  ["No log", "stack trace e dump", "nada"],
  ["Causa típica", "heap cheio de vivos", "processo acima do limite"],
  ["Correção", "achar quem segura", "`MaxRAMPercentage` e NMT"],
]
```

## Caldeira.java

```java
public class Caldeira {
    // JVM 21 no contêiner (regra vale até o JDK 26)
    static String coletor(int cpus, int mb) {
        return cpus >= 2 && mb >= 1792
            ? "G1" : "Serial";
    }

    static void pod(int cpus, int mb, int pct) {
        int heap = mb * pct / 100;  // MaxRAMPercentage
        System.out.printf(
            "%d CPU %d MB %d%%: heap %d, resto %d, %s%n",
            cpus, mb, pct, heap, mb - heap,
            coletor(cpus, mb));
    }

    public static void main(String[] args) {
        pod(1, 1024, 25);
        pod(2, 2048, 25);
        pod(1, 2048, 25);
        pod(2, 2048, 70);
    }
}
```

```output
1 CPU 1024 MB 25%: heap 256, resto 768, Serial
2 CPU 2048 MB 25%: heap 512, resto 1536, G1
1 CPU 2048 MB 25%: heap 512, resto 1536, Serial
2 CPU 2048 MB 70%: heap 1433, resto 615, G1
```

```notes
4 = "Regra do JDK 9 ao 26. A JEP (JDK Enhancement Proposal, Proposta de Melhoria do JDK) 523 deixou o G1 padrão no JDK 27."
19 = "Memória sobrando não salva: 1 CPU já derruba para Serial."
```

## incidente-oomkilled.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- O limite de CPU no Kubernetes é cota por janela de 100 ms, não velocidade. Muitas threads gastam a cota cedo, e a JVM congela: CPU média boa, p99 com picos.
- Percentis não se agregam: some os baldes do histograma. Teste de modelo fechado sofre coordinated omission.
- O fan-out amplia a cauda: 10 chamadas pegam o pior 1% de alguém em ~10% das páginas.
- Nem toda parada é GC: safepoints explicam "GC de 5 ms, travada de 300 ms".

## incidente-throttling.log

{{quiz:c5-incident-1}}

## medir-latencia.md

```md
# Medir latência sem se enganar
- Modelo **fechado**: cada usuário espera a resposta. Quando o servidor trava, a ferramenta também para: é a **coordinated omission**, e o p99 sai lindo.
- Modelo **aberto**: taxa fixa de chegada, como usuário real.
- Percentis não se somam: some os baldes do histograma e aplique `histogram_quantile`.
- Nem toda parada é GC: para certas operações a JVM leva todas as threads a um **safepoint**. Uma thread num laço longo atrasa a chegada, e essa espera não entra na pausa do GC.
- Fan-out: 10 chamadas em paralelo pegam o pior 1% de alguém em 1 − 0,99^10, cerca de 10% das páginas.
```

```notes
3 = "wrk2 com `-R`, ou o `constant-arrival-rate` do k6."
4 = "Percentil calculado no cliente (`publishPercentiles`) não agrega."
```
