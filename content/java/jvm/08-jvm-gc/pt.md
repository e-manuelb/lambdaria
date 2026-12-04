+++
title = "JVM e garbage collector"
npc = "Seu Tonho Rastelo"
hello = [
  "Todo fim de tarde eu passo o rastelo no terreiro.",
  "Saio do portão e da tulha, sigo as trilhas. Grão que eu não alcanço vai pro fogo da caldeira.",
]
after = "Não importa quem aponta pra quem. Importa se dá pra chegar vindo de uma raiz."

[techniques.bounded-cache]
name = "Cache com limite e expiração"
desc = "Mapa num campo static sem remoção segue alcançável a partir de uma raiz e vaza; use maximumSize e expireAfterWrite."

[techniques.zgc-latency]
name = "ZGC para p99 apertado"
desc = "Pausas do G1 acima do SLO pedem ZGC geracional, com pausas abaixo de 1 ms, validado no log de GC."

[techniques.no-finalize]
name = "Fechar sem esperar o GC"
desc = "O coletor não tem prazo; recurso externo fecha com try-with-resources, nunca no finalize()."
+++

# Vivo é o que dá para alcançar

- A JVM não conta referências: marca o que alcança a partir das raízes (stack e static). O resto é lixo, inclusive ciclos.
- Vazamento é objeto sem uso, mas alcançável: Map static sem remoção, listener, ThreadLocal em thread de pool.
- O sinal é o piso do heap subindo dia a dia, não o pico. O próximo passo é o heap dump.
- O GC cuida de memória, não de recurso: conexão fecha com try-with-resources.

## ideia.md

```md
# O rastelo só alcança o que tem trilha
- As **raízes** são o portão e a tulha: variáveis locais das threads vivas e campos `static`.
- A **JVM** (Java Virtual Machine, Máquina Virtual Java) segue as trilhas e marca o que alcança.
- Grão sem trilha vai pro fogo, mesmo amontoado com outros: o ciclo é coletado.
- **Vazamento** é grão preso numa trilha que ninguém usa: segue alcançável.
- O **GC** (Garbage Collector, Coletor de Lixo) cuida de memória. Conexão e arquivo fecham com `try`.
```

```notes
2 = "Internos da JVM e código nativo também são raízes; no dia a dia, stack e static."
4 = "Python conta referências e precisa de um detector de ciclos à parte. A JVM não."
5 = "Subir o heap só adia. Quem acha o grão preso é o heap dump (`jcmd <pid> GC.heap_dump`)."
```

```panel
kind = "table"
title = "Rastrear contra contar"
header = ["", "Rastrear (JVM)", "Contar"]
rows = [
  ["Ciclo coletado?", "sim", "não"],
  ["Custo", "proporcional aos vivos", "a cada atribuição"],
]
```

## Faxina.java

```java
import java.util.*;

public class Faxina {
    // quem aponta para quem no heap
    static Map<String, List<String>> heap =
        new LinkedHashMap<>();

    static void marcar(String o, Set<String> vivos) {
        if (!vivos.add(o)) return;  // já marcado
        for (String f : heap.get(o)) marcar(f, vivos);
    }

    public static void main(String[] args) {
        heap.put("pedido", List.of("cliente"));
        heap.put("cliente", List.of());
        heap.put("sessao", List.of("carrinho"));
        heap.put("carrinho", List.of("sessao"));
        heap.put("CACHE", List.of("cotacao"));
        heap.put("cotacao", List.of());
        // raízes: variável local e campo static
        var raizes = List.of("pedido", "CACHE");
        Set<String> vivos = new HashSet<>();
        for (String r : raizes) marcar(r, vivos);
        for (String o : heap.keySet())
            System.out.println(o + (vivos.contains(o)
                ? ": vivo" : ": lixo"));
    }
}
```

```output
pedido: vivo
cliente: vivo
sessao: lixo
carrinho: lixo
CACHE: vivo
cotacao: vivo
```

```notes
9 = "Já marcado: para aqui. É isso que impede o ciclo de virar laço infinito."
21 = "Tire \"CACHE\" daqui e cotacao vira lixo: é o `CACHE.clear()` da página."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-piso.log

{{quiz:c1-incident-1}}

# Quase tudo morre jovem

- A maioria dos objetos morre jovem (DTO, JSON, Strings de uma requisição), então o heap separa a geração jovem (Eden e dois Survivors) da velha (Old).
- A coleta jovem copia só os vivos para o Survivor e dá o Eden por vazio: o custo segue os vivos, não o lixo.
- Quem sobrevive a várias coletas (até 15) vai para a Old. Survivor cheio promove antes da hora, e esse lixo só sai numa coleta que inclua a Old.
- A duração da pausa segue os vivos; a frequência segue a taxa de alocação.

## ideia.md

```md
# O grão do dia e a tulha
- A maior parte dos objetos morre jovem: DTO, JSON, Strings de uma requisição.
- O heap separa a geração **jovem** (Eden e dois Survivors) da **velha** (Old).
- A coleta jovem copia só os vivos para o Survivor, soma 1 na idade e dá o Eden por vazio.
- Idade 15 ou Survivor cheio: promoção para a Old.
- A pausa segue os **vivos**. A frequência segue a **taxa de alocação**.
```

```notes
4 = "A coleta jovem só olha Eden e Survivors. O que já está na Old só sai numa coleta que inclua a Old, mais cara."
5 = "15 é o máximo, e a JVM o baixa sozinha quando o Survivor passa de 50%: no log real ela foi a 1."
6 = "1 GB/s alocado com Eden de 2 GB: uma pausa jovem a cada ~2 s."
```

```panel
kind = "flow"
title = "A vida de um objeto"
steps = [
  "new",
  "Eden",
  "coleta jovem",
  "Survivor",
  "idade 15 ou Survivor cheio",
  "Old",
]
```

## Geracoes.java

```java
import java.util.*;

public class Geracoes {
    record Obj(String tipo, int idade) {}

    static void rodar(int limite) {
        List<Obj> surv = new ArrayList<>();
        int oldCache = 0, oldSessao = 0, copiados = 0;
        for (int coleta = 1; coleta <= 20; coleta++) {
            // a sessão da coleta anterior já morreu
            surv.removeIf(o -> o.tipo().equals("sessao"));
            // vivos no Eden: 2 sessões e 1 cache
            surv.add(new Obj("sessao", 0));
            surv.add(new Obj("sessao", 0));
            surv.add(new Obj("cache", 0));
            // coleta jovem: copia os vivos, idade + 1
            copiados = surv.size();
            List<Obj> prox = new ArrayList<>();
            for (Obj o : surv) {
                int id = o.idade() + 1;
                boolean cache = o.tipo().equals("cache");
                if (id < limite)
                    prox.add(new Obj(o.tipo(), id));
                else if (cache) oldCache++;
                else oldSessao++;
            }
            surv = prox;
        }
        System.out.printf("limite %2d: copia %2d/coleta%n"
            + "  Old: %d cache, %d sessões%n",
            limite, copiados, oldCache, oldSessao);
    }

    public static void main(String[] args) {
        rodar(15);
        rodar(1);
    }
}
```

```output
limite 15: copia 17/coleta
  Old: 6 cache, 0 sessões
limite  1: copia  3/coleta
  Old: 20 cache, 40 sessões
```

```notes
22 = "Com 1, quem sobrevive a uma coleta já vai para a Old, mesmo que morra na seguinte."
```

## incidente-log-real.log

{{quiz:c2-incident-1}}

# Pausas e a escolha do coletor

- Toda coleta tem trechos stop-the-world, em que nenhuma requisição anda. Os coletores diferem em quanto trabalho fazem com tudo parado.
- O G1 é o padrão: regiões, marcação da Old em paralelo, coletas mistas, meta de 200 ms. Full GC é o plano falhando.
- O ZGC move objetos com a aplicação rodando: pausa abaixo de 1 ms, paga com CPU e folga de memória.
- Começo no G1 e só troco medindo: `-Xlog:gc*` e p99 sob carga, antes e depois.

## ideia.md

```md
# Varrer com o portão fechado ou aberto
- **Stop-the-world**: a aplicação para, e nenhuma requisição anda.
- O **G1** (Garbage-First, Lixo Primeiro) é o padrão: heap em regiões, marca a Old em paralelo e limpa nas coletas mistas. **Full GC** é o plano falhando.
- O **ZGC** (Z Garbage Collector, Coletor de Lixo Z) varre com o portão aberto: pausa abaixo de 1 ms, paga com **CPU** (Central Processing Unit, Unidade Central de Processamento) e folga de memória.
- No **JDK** (Java Development Kit, Kit de Desenvolvimento Java) 21, `-XX:+UseZGC -XX:+ZGenerational`. Do 23 em diante, só `-XX:+UseZGC`.
- Regra: comece no G1 e troque com medição. O que decide é o **SLO** (Service Level Objective, Objetivo de Nível de Serviço) do p99.
```

```notes
3 = "Abaixo de 2 CPUs ou 1792 MB, até o JDK 26 a JVM escolhe o Serial: a Dalva mostra isso no contêiner."
```

```panel
kind = "table"
title = "Quatro coletores"
header = ["Coletor", "Como liga", "Pausas", "Quando"]
rows = [
  ["G1", "padrão", "meta de 200 ms", "quase todo serviço"],
  ["ZGC", "`-XX:+UseZGC`", "abaixo de 1 ms", "p99 apertado"],
  ["Parallel", "`-XX:+UseParallelGC`", "longas", "batch"],
  ["Serial", "`-XX:+UseSerialGC`", "uma thread", "contêiner de 1 CPU"],
]
```

## Regioes.java

```java
public class Regioes {
    // regra do G1: heap / 2048, potência de 2, 1 a 32 MB
    static long regiaoMB(long heapMB) {
        long r = Math.max(heapMB / 2048, 1);
        return Math.min(Long.highestOneBit(r), 32);
    }

    static String tipo(double objMB, long regiaoMB) {
        boolean h = objMB >= regiaoMB / 2.0;
        return h ? "humongous" : "normal";
    }

    public static void main(String[] args) {
        long[] heaps = {512, 2048, 4096, 16384};
        for (long heap : heaps) {
            long r = regiaoMB(heap);
            System.out.println(heap + " MB: região " + r
                + " MB, 1 MB " + tipo(1, r)
                + ", 20 MB " + tipo(20, r));
        }
    }
}
```

```output
512 MB: região 1 MB, 1 MB humongous, 20 MB humongous
2048 MB: região 1 MB, 1 MB humongous, 20 MB humongous
4096 MB: região 2 MB, 1 MB humongous, 20 MB humongous
16384 MB: região 8 MB, 1 MB normal, 20 MB humongous
```

```notes
9 = "Humongous nasce direto na Old: só sai em coleta que inclua a Old, e precisa de regiões vizinhas livres."
```

## incidente-18h.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- O G1 põe uma write barrier em cada gravação de referência, para manter os remembered sets e a coleta jovem não varrer a Old.
- Evacuation Failure seguida de Pause Full é falta de espaço livre, não de meta de pausa: confiro o piso do heap e dou folga.
- O ZGC move com a aplicação rodando graças a colored pointers e load barriers: pausas curtas, não zero.
- Alocar é barato, mas a taxa pesa. Soft é limpa quando falta memória, weak na próxima coleta, phantom é a base do Cleaner.

## incidente-evacuacao.log

{{quiz:c4-incident-1}}

## barreiras.md

```md
# O custo que não aparece na pausa
- **G1**: cada gravação de referência paga uma write barrier, que alimenta os remembered sets.
- A marcação da Old começa pela ocupação (IHOP adaptativo) e termina em até 8 coletas mistas.
- **ZGC**: bits de cor no ponteiro de 64 bits e uma load barrier que conserta o endereço na leitura. Custa CPU, folga e os compressed oops.
- Alocar é barato: a **TLAB** (Thread-Local Allocation Buffer, Buffer de Alocação Local da Thread) é o pedaço do Eden de cada thread, e alocar só avança um ponteiro.
```

```notes
5 = "Quem aloca: async-profiler `-e alloc` ou o evento de alocação do JFR (JDK Flight Recorder, Gravador de Voo do JDK). Suspeitos: boxing, ObjectMapper por requisição."
```

```panel
kind = "table"
title = "Referências especiais"
header = ["Tipo", "Quando o GC limpa", "Uso típico"]
rows = [
  ["`SoftReference`", "só quando a memória aperta, e aí muitas de uma vez, antes do OutOfMemoryError", "cache, com ressalvas"],
  ["`WeakReference`", "na 1ª coleta que só a alcança", "`WeakHashMap`, metadados"],
  ["`PhantomReference`", "`get()` é sempre null; entra numa fila depois", "base do `Cleaner`"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}
