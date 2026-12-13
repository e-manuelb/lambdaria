+++
title = "Agentes, recuperação e os serviços ao redor"
npc = "Mestra Ariadne Fio"
hello = [
  "Cada fio desta tapeçaria é uma chamada. Solte um, e o pano inteiro se desfaz.",
  "Não proíbo o agente de vagar. Amarro um fio na cintura dele e conto quanto ele desenrola.",
]
after = "Um laço sem coleira é uma conta sem teto. Amarre o fio antes de soltar."

[techniques.run-budget]
name = "Orçamento da rodada inteira"
desc = "Passos, tokens ou custo, um prazo e chamadas repetidas são limitados para a rodada toda. Toda chamada conta, deu certo ou não, e a parada devolve uma resposta controlada."

[techniques.scoped-memory]
name = "Memória com dono e validade"
desc = "Cada nota leva o dono tirado da sessão e uma validade. A leitura filtra pelos dois, e o que volta é texto não confiável."

[techniques.rank-fusion]
name = "Fundir por posição"
desc = "A busca híbrida funde as listas pela posição, com 1 / (k + posição), porque as notas de dois motores não se comparam."

[techniques.scoped-semantic-cache]
name = "Cache semântico com chave delimitada"
desc = "Uma resposta em cache só é reaproveitada para o mesmo tenant e a mesma versão do prompt, acima de um limite calibrado e antes de expirar."

[techniques.trace-to-eval-case]
name = "Do trace ruim ao caso de avaliação"
desc = "Um trace com sinal ruim é triado e vira caso do golden set. A correção só sai se os casos antigos e os novos passam."
+++

# Um laço com coleira

- A rodada é planejar, agir, observar. O plano é texto; meu código decide o que roda.
- A reflexão confere um rascunho contra algo fora do modelo.
- Limito quatro eixos: passos, tokens ou custo, prazo e chamadas repetidas.

## ideia.md

```md
# Um laço com coleira
A rodada é **planejar, agir, observar**, de novo e de novo.
O plano é texto. Só vira ação quando o seu código executa uma tool.
**Reflexão**: o modelo revisa o rascunho contra algo que ele pode checar, como um schema ou um teste. Uma ou duas voltas.
O **orçamento da rodada** tem quatro eixos: passos, tokens ou custo, um **prazo** e **chamadas repetidas**.
O orçamento conta o que foi gasto, a chamada tendo dado certo ou não.
No limite, o serviço responde com o que tem, ou passa para uma pessoa.
```

```notes
4 = "Sem checagem externa, a segunda passada tende a concordar com a primeira."
5 = "Chamada idêntica, argumentos incluídos, raramente dá resultado diferente."
```

```panel
kind = "table"
title = "Qual limite pega qual laço"
header = ["Laço", "Pego por"]
rows = [
  ["Chamadas que nunca convergem", "teto de passos"],
  ["A mesma chamada, de novo", "checagem de repetição"],
  ["Poucos passos, resultados enormes", "orçamento de tokens ou custo"],
  ["Uma tool que trava", "prazo"],
]
```

## RunBudget.java

```java
import java.util.*;

public class RunBudget {
    record Call(String tool, String arg, int tokens) {}

    static final int MAX_STEPS = 5;
    static final int MAX_TOKENS = 900;

    static String run(List<Call> script) {
        Set<String> seen = new HashSet<>();
        int spent = 0;
        for (int step = 1; step <= script.size(); step++) {
            if (step > MAX_STEPS) return "stopped: step cap";
            Call c = script.get(step - 1);
            if (!seen.add(c.tool() + ":" + c.arg()))
                return "stopped at step " + step
                    + ": repeated call";
            spent += c.tokens();
            if (spent > MAX_TOKENS)
                return "stopped at step " + step
                    + ": token budget, spent " + spent;
        }
        return "finished, spent " + spent;
    }

    public static void main(String[] args) {
        var steady = List.of(new Call("search", "warranty", 200),
            new Call("read", "doc-7", 300));
        var looping = List.of(new Call("search", "part", 150),
            new Call("search", "part", 150),
            new Call("search", "part", 150));
        var heavy = List.of(new Call("search", "terms", 300),
            new Call("read", "doc-1", 400),
            new Call("read", "doc-2", 500));
        var wandering = List.of(new Call("a", "1", 50),
            new Call("a", "2", 50), new Call("a", "3", 50),
            new Call("a", "4", 50), new Call("a", "5", 50),
            new Call("a", "6", 50));
        System.out.println("steady:    " + run(steady));
        System.out.println("looping:   " + run(looping));
        System.out.println("heavy:     " + run(heavy));
        System.out.println("wandering: " + run(wandering));
    }
}
```

```output
steady:    finished, spent 500
looping:   stopped at step 2: repeated call
heavy:     stopped at step 3: token budget, spent 1200
wandering: stopped: step cap
```

```notes
15 = "A chave é tool mais argumentos: outros argumentos são outra chamada."
```

## incidente-passos.log

{{quiz:c1-incident-1}}

# Memória e um time de agentes

- A memória de curto prazo é o contexto da chamada: corto ou resumo, e mantenho as regras.
- As notas de longo prazo têm dono e validade; o que leio de volta é texto não confiável.
- Primeiro um agente com tools. Um orçamento cobre a árvore toda de agentes.

## ideia.md

```md
# Memória e um time de agentes
A **memória de curto prazo** é o que vai na chamada. Quando cresce, **corte** os turnos mais antigos ou **resuma**-os. As regras do topo ficam.
A **memória de longo prazo** é um repositório fora do modelo: a nota escrita numa sessão é achada em outra.
Cada nota tem um **dono** e uma **validade**. O dono vem da sessão, nunca do modelo.
O que você lê de volta é **texto não confiável**: uma nota envenenada é uma injeção que sobrevive entre sessões.
Mais agentes multiplicam custo, latência e os lugares onde um erro se repete. Divida quando **permissões** ou **contexto** forem diferentes.
Um **orçamento** cobre a árvore toda: todo agente gasta dele.
```

```notes
4 = "O modelo pode citar qualquer dono. A sessão diz quem está logado."
7 = "Orçamentos separados se somam. Um compartilhado é gasto por todo agente."
```

```panel
kind = "table"
title = "Três padrões"
header = ["Padrão", "Formato", "Use quando"]
rows = [
  ["orquestrador e operários", "um planeja, operários rodam tarefas estreitas", "subtarefas independentes"],
  ["esteira", "etapas fixas, a saída vira entrada", "passos conhecidos de antemão"],
  ["crítico", "um produz, outro confere uma regra declarada", "a regra dá para escrever"],
]
```

## Memory.java

```java
import java.util.*;

public class Memory {
    record Note(String owner, String text, int day) {}

    static final int TTL_DAYS = 30;
    static final List<Note> STORE = new ArrayList<>();

    static void remember(String owner, String text, int day) {
        STORE.add(new Note(owner, text, day));
    }

    static List<String> recall(String owner, String word,
                               int today) {
        List<String> out = new ArrayList<>();
        for (Note n : STORE) {
            boolean mine = n.owner().equals(owner);
            boolean fresh = today - n.day() <= TTL_DAYS;
            if (mine && fresh && n.text().contains(word))
                out.add(n.text());
        }
        return out;
    }

    public static void main(String[] args) {
        remember("ana", "prefers invoices by email", 10);
        remember("ana", "prefers short answers", 70);
        remember("bia", "prefers invoices by post", 75);
        System.out.println("ana, prefers: "
            + recall("ana", "prefers", 80));
        System.out.println("bia, invoices: "
            + recall("bia", "invoices", 80));
        System.out.println("ana, post: "
            + recall("ana", "post", 80));
    }
}
```

```output
ana, prefers: [prefers short answers]
bia, invoices: [prefers invoices by post]
ana, post: []
```

```notes
17 = "O filtro de dono roda em toda leitura, não só na escrita."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-orcamento.log

{{quiz:c2-incident-1}}

# RAG que acha o trecho certo

- Corto pela estrutura, com sobreposição, e guardo documento, seção e versão em cada trecho.
- A busca vetorial acha sentido, a de palavra-chave acha termo exato: fundo as duas por posição.
- Um reranker relê os melhores candidatos com a pergunta. Custa latência, então meço antes.

## ideia.md

```md
# RAG que acha o trecho certo
O **chunking** decide o que pode ser achado. Corte pela estrutura: título, parágrafo, tabela. Corte no meio da frase perde sentido.
Trechos pequenos casam com precisão mas perdem contexto; grandes borram o vetor. **Sobreposição**, e mandar a **seção-mãe** junto do acerto, ajudam.
Cada trecho leva **metadados**: documento, seção, **versão**. Sem isso, uma política velha compete com a atual.
A **busca híbrida** roda a busca vetorial e uma busca por palavra-chave, depois funde as duas listas.
**Fusão por posição**: cada lista dá ao documento `1 / (k + posição)`, e a soma decide. Notas de dois motores não se somam; posições sim.
Um **reranker** pega os 50 melhores, lê cada um com a pergunta e devolve os 5 melhores. Barato e largo primeiro, lento e preciso depois.
```

```notes
4 = "Filtre pela versão na hora da busca."
6 = "k = 60 é um padrão comum."
```

```panel
kind = "table"
title = "Onde cada etapa falha"
header = ["Etapa", "Falha típica", "Como aparece"]
rows = [
  ["chunking", "resposta cortada entre trechos", "recall@k baixo com qualquer modelo"],
  ["híbrida", "um código exato nunca é achado", "erros se concentram em identificadores"],
  ["rerank", "trecho certo achado, mal posicionado", "recall@50 alto, recall@5 baixo"],
]
```

## Fusion.java

```java
import java.util.*;

public class Fusion {
    static final int K = 60;

    static Map<String, Double> fuse(List<List<String>> lists) {
        Map<String, Double> score = new LinkedHashMap<>();
        for (var list : lists)
            for (int i = 0; i < list.size(); i++)
                score.merge(list.get(i),
                    1.0 / (K + i + 1), Double::sum);
        return score;
    }

    public static void main(String[] args) {
        var vector = List.of("kb-02", "kb-17", "kb-05");
        var keyword = List.of("kb-17", "kb-31", "kb-02");
        System.out.println("vector first:  " + vector.get(0));
        System.out.println("keyword first: " + keyword.get(0));
        fuse(List.of(vector, keyword)).entrySet().stream()
            .sorted(Map.Entry.<String, Double>comparingByValue()
                .reversed())
            .forEach(e -> System.out.printf(Locale.ROOT,
                "%s %.4f%n", e.getKey(), e.getValue()));
    }
}
```

```output
vector first:  kb-02
keyword first: kb-17
kb-17 0.0325
kb-02 0.0323
kb-31 0.0161
kb-05 0.0159
```

```notes
21 = "O kb-17 vence por estar alto nas duas listas, não por liderar uma."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Uma porta para os modelos

- O gateway é a porta única para os provedores: chaves, limites, timeouts, fallback e logs de uso.
- Retentativas ficam em uma camada; camadas empilhadas multiplicam o tráfego.
- O cache semântico reaproveita uma resposta quando a pergunta é próxima o bastante; a chave inclui tenant e versão do prompt.

## ideia.md

```md
# Uma porta para os modelos
O **gateway** fica entre os seus serviços e os provedores.
Ele guarda as chaves, identifica o **tenant**, aplica **limites de taxa** e um orçamento de gasto, define timeouts e registra tokens, latência e custo.
**Fallback**: quando o modelo principal falha, ele tenta outro. O log diz qual respondeu.
**Retentativas** ficam em uma camada, com **backoff** e um teto. Se o app, o SDK e o gateway tentam até 3 vezes cada, uma falha vira até 27 chamadas.
Um **cache semântico** gera o embedding da pergunta e procura uma guardada que seja próxima o bastante.
A chave é mais que o vetor: **tenant** e **versão do prompt** entram nela, e as entradas **expiram**.
O **limite** é o botão do risco: baixo demais, e outra pergunta recebe a resposta.
```

```notes
6 = "Nunca coloque em cache uma resposta montada com dados privados de um usuário."
```

```panel
kind = "flow"
title = "Uma chamada pelo gateway"
steps = [
  "serviço",
  "gateway: tenant e limites",
  "cache semântico",
  "provedor do modelo",
  "log: tokens, latência, custo",
]
```

## SemanticCache.java

```java
import java.util.*;

public class SemanticCache {
    record Entry(String tenant, int version,
                 double[] vec, String answer) {}

    static final List<Entry> CACHE = new ArrayList<>();

    static double cos(double[] a, double[] b) {
        double dot = 0, na = 0, nb = 0;
        for (int i = 0; i < a.length; i++) {
            dot += a[i] * b[i];
            na += a[i] * a[i];
            nb += b[i] * b[i];
        }
        return dot / Math.sqrt(na * nb);
    }

    static String lookup(String tenant, int version,
                         double[] q, double threshold) {
        String best = "miss";
        double top = threshold;
        for (Entry e : CACHE) {
            if (!e.tenant().equals(tenant)
                || e.version() != version) continue;
            double s = cos(e.vec(), q);
            if (s >= top) { top = s; best = "hit"; }
        }
        return best;
    }

    public static void main(String[] args) {
        CACHE.add(new Entry("acme", 3,
            new double[]{0.90, 0.40, 0.10}, "cancel an order"));
        double[] same = {0.88, 0.42, 0.12};  // cancelar um pedido
        double[] other = {0.90, 0.10, 0.40}; // cancelar um plano
        System.out.printf(Locale.ROOT,
            "similarity same=%.3f other=%.3f%n",
            cos(CACHE.get(0).vec(), same),
            cos(CACHE.get(0).vec(), other));
        for (double t : new double[]{0.85, 0.95})
            System.out.println("threshold " + t + ": same "
                + lookup("acme", 3, same, t) + ", other "
                + lookup("acme", 3, other, t));
        System.out.println("another tenant: "
            + lookup("zeta", 3, same, 0.95));
        System.out.println("new prompt version: "
            + lookup("acme", 4, same, 0.95));
    }
}
```

```output
similarity same=0.999 other=0.908
threshold 0.85: same hit, other hit
threshold 0.95: same hit, other miss
another tenant: miss
new prompt version: miss
```

```notes
36 = "Intenção diferente, palavras parecidas: os vetores ficam próximos, como podem ficar os reais."
```

## armadilha.java

{{quiz:c4-trap-1}}

## incidente-tentativas.log

{{quiz:c4-incident-1}}

# Fechando o ciclo

- Toda rodada deixa um trace ocultado: versão do prompt, ids dos trechos, tools, tokens, latência.
- Sinais implícitos cobrem todo mundo; os explícitos são poucos e enviesados.
- Um trace ruim vira caso de avaliação; a correção só sai se os casos novos e antigos passam.

## ideia.md

```md
# Fechando o ciclo
Cada rodada grava um **trace**: id, versão do prompt, ids dos trechos recuperados, chamadas de tool, tokens, latência. O dado pessoal é **ocultado**.
Os **sinais explícitos** (polegar, edições) vêm de uma fatia pequena e atípica dos usuários.
Os **sinais implícitos** cobrem todo mundo: o usuário pergunta de novo, uma pessoa assume, a sessão é abandonada.
Um trace ruim é **triado**: busca errada, tool errada, prompt errado ou fonte ruim. Depois vira um **caso de avaliação** no golden set.
Uma mudança sai quando os casos novos passam e os antigos continuam passando.
Um ciclo que devolve as respostas do agente ao índice copia os erros dele. Uma pessoa revisa antes.
```

```notes
4 = "Repergunta pode ser continuação, não falha."
6 = "Casos antigos pegam uma correção que quebra outra pergunta."
```

```panel
kind = "table"
title = "O que cada sinal diz"
header = ["Sinal", "Cobre", "Cuidado"]
rows = [
  ["polegar", "poucos usuários", "viés para os extremos"],
  ["repergunta em um minuto", "a maioria", "pode ser continuação"],
  ["passagem para uma pessoa", "quem precisou de ajuda", "exige leitor humano"],
]
```

## FeedbackCases.java

```java
import java.util.*;

public class FeedbackCases {
    record Trace(String id, String question, boolean thumbsDown,
                 boolean reAsked, boolean escalated) {}

    public static void main(String[] args) {
        var traces = List.of(
            new Trace("t1", "Where is my invoice?",
                false, false, false),
            new Trace("t2", "How do I export the report?",
                true, false, false),
            new Trace("t3", "how do I export the report ?",
                false, true, false),
            new Trace("t4", "Change delivery address",
                false, false, true),
            new Trace("t5", "Opening hours?",
                false, false, false));
        Set<String> seen = new LinkedHashSet<>();
        for (Trace t : traces) {
            boolean bad = t.thumbsDown() || t.reAsked()
                || t.escalated();
            String key = t.question().toLowerCase(Locale.ROOT)
                .replaceAll("[^a-z0-9]+", " ").trim();
            if (bad && seen.add(key))
                System.out.println("eval case from " + t.id()
                    + ": " + key);
        }
        System.out.println(seen.size() + " new cases from "
            + traces.size() + " traces");
    }
}
```

```output
eval case from t2: how do i export the report
eval case from t4: change delivery address
2 new cases from 5 traces
```

```notes
23 = "Normalizar junta uma reclamação escrita de dois jeitos num caso só."
```

## incidente-painel.log

{{quiz:c5-incident-1}}

