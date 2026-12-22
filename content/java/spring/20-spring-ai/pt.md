+++
title = "Spring AI: chat, recuperação e ferramentas"
npc = "Dona Aurora Tinteiro"
hello = [
  "Uma carta sai da minha mesa exatamente como eu escrevi.",
  "Mas antes de partir ela passa pelas mãos de cada balconista, um depois do outro. Quem carimba primeiro vê o que o último nunca vai ver.",
]
after = "Saiba quem mexe na carta, e em que ordem. O resto é tinta."

[[further_reading]]
title = "Spring AI in Action"
author = "Craig Walls"

[techniques.advisor-order]
name = "Ordem dos advisors"
desc = "Advisors rodam pelo getOrder, o menor primeiro na ida: ponha o que mascara ou reescreve dados antes do que registra, seja qual for a ordem de registro."

[techniques.spring-ai-threshold]
name = "Limiar de similaridade"
desc = "topK só limita a quantidade: defina um similarityThreshold e trate o resultado vazio como um caso próprio."

[techniques.filter-in-query]
name = "Filtro na busca"
desc = "O filtro de metadados vai no pedido de busca: filtrar a lista depois do topK pode jogar fora todos os resultados."

[techniques.tool-error-as-text]
name = "Erro da ferramenta como texto"
desc = "Uma RuntimeException da ferramenta volta ao modelo como texto: capture e devolva uma mensagem curta escrita por você, sem detalhes internos."

[techniques.assert-the-prompt]
name = "Confira o prompt"
desc = "Com um modelo falso roteirizado, confira o prompt e as chamadas que o seu código fez, e não a resposta que você roteirizou."
+++

# A carta e os balconistas: o chat client

- Uma chamada do `ChatClient` monta um `Prompt`, passa por uma cadeia de advisors e só então chega ao `ChatModel`.
- Cada advisor tem uma ordem: o menor roda primeiro na ida e por último na volta. A ordem de registro não conta.
- Ponho o que esconde ou reescreve dados antes do que os registra.

## ideia.md

```md
# Uma carta e seus balconistas
- O `ChatClient` monta um `Prompt` (mensagem de sistema, mensagem do usuário, opções) e o manda por uma cadeia de **advisors**. O último elo chama o `ChatModel`.
- Um advisor, como `BaseAdvisor`, tem `before` (muda o pedido na ida) e `after` (muda a resposta na volta).
- `getOrder()` define a sequência: o menor primeiro na ida, e o inverso na volta. A ordem dos `defaultAdvisors` não é a sequência.
- `defaultSystem` e `defaultAdvisors` valem para toda chamada. Um `system(...)` numa chamada substitui o padrão nessa chamada.
- Nos testes entra um `ChatModel` falso: sem rede, e a mesma resposta sempre.
- Todos os exemplos aqui rodam no Spring AI 2.0.3.
```

```notes
4 = "`Advisor` estende o `Ordered` do Spring, então vale a mesma regra."
```

```panel
kind = "flow"
title = "Na ida e na volta"
steps = [
  "O ChatClient monta o Prompt",
  "Advisors, o menor order primeiro",
  "O ChatModel responde",
  "Advisors de novo, o maior order primeiro",
  "A resposta volta ao seu código",
]
```

## OrdemDosAdvisors.java

```java
import java.util.*;
import org.springframework.ai.chat.client.*;
import org.springframework.ai.chat.client.advisor.api.*;
import org.springframework.ai.chat.messages.*;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.Prompt;

public class OrdemDosAdvisors {
    static final List<String> rastro = new ArrayList<>();

    // modelo falso: sem rede, sempre a mesma resposta
    static class ModeloFalso implements ChatModel {
        public ChatResponse call(Prompt p) {
            rastro.add("modelo");
            return new ChatResponse(List.of(
                new Generation(new AssistantMessage("ok"))));
        }
    }

    static abstract class Etapa implements BaseAdvisor {
        final String nome;
        final int ordem;
        Etapa(String nome, int ordem) {
            this.nome = nome;
            this.ordem = ordem;
        }
        public int getOrder() { return ordem; }
        public String getName() { return nome; }
        public ChatClientResponse after(ChatClientResponse r,
                AdvisorChain chain) {
            rastro.add(nome + " sai");
            return r;
        }
    }

    static class Mascarar extends Etapa {
        Mascarar(int ordem) { super("máscara", ordem); }
        public ChatClientRequest before(ChatClientRequest r,
                AdvisorChain chain) {
            rastro.add("máscara entra");
            String texto = r.prompt().getUserMessage().getText()
                .replaceAll("\\d{4}-\\d{4}", "****-****");
            return r.mutate().prompt(r.prompt()
                .augmentUserMessage(m -> new UserMessage(texto)))
                .build();
        }
    }

    static class Auditar extends Etapa {
        Auditar(int ordem) { super("auditoria", ordem); }
        public ChatClientRequest before(ChatClientRequest r,
                AdvisorChain chain) {
            rastro.add("auditoria entra");
            System.out.println("log de auditoria: "
                + r.prompt().getUserMessage().getText());
            return r;
        }
    }

    static void rodar(Etapa mascara, Etapa auditoria) {
        rastro.clear();
        var cliente = ChatClient.builder(new ModeloFalso())
            .defaultAdvisors(auditoria, mascara).build();
        cliente.prompt().user("Pagar com o cartão 1234-5678")
            .call().content();
        System.out.println(rastro);
    }

    public static void main(String[] args) {
        rodar(new Mascarar(0), new Auditar(10));
        rodar(new Mascarar(20), new Auditar(10));
    }
}
```

```output
log de auditoria: Pagar com o cartão ****-****
[máscara entra, auditoria entra, modelo, auditoria sai, máscara sai]
log de auditoria: Pagar com o cartão 1234-5678
[auditoria entra, máscara entra, modelo, máscara sai, auditoria sai]
```

```notes
27 = "A sequência mora aqui, não no registro."
54 = "O que a auditoria vê depende de onde ela está."
63 = "Registrados na ordem oposta de propósito."
```

## incidente-cartao-no-log.log

{{quiz:c1-incident-1}}

# A biblioteca: recuperação e o vector store

- Um `VectorStore` transforma a pergunta em vetor e devolve os documentos mais próximos, cada um com uma nota.
- `topK` limita quantos voltam, não o quanto são bons. O `similarityThreshold` corta o resto, e lista vazia é resposta normal.
- Um filtro de metadados vai na própria busca, não depois do `topK`.

## ideia.md

```md
# Mais perto não é relevante
- Um `VectorStore` transforma a pergunta em vetor com um `EmbeddingModel` e devolve os `Document`s mais próximos, cada um com um `score`. O `SimpleVectorStore` fica em memória.
- `topK` limita a quantidade, não a qualidade. Três documentos fora do assunto ainda são os três mais próximos.
- `similarityThreshold` descarta o que pontua abaixo dele. Nada passou: lista vazia.
- `filterExpression` (`tenant == 'globex'`) vai dentro do `SearchRequest`, então o `topK` conta só o que passou no filtro.
- `RetrievalAugmentationAdvisor` recupera e põe os trechos no prompt. Nada recuperado: ele manda o modelo dizer que não sabe.
- Documentos e perguntas vêm do mesmo `EmbeddingModel`. Trocou o modelo, gere de novo os vetores do store.
```

```notes
2 = "Stores de verdade ficam atrás da mesma interface `VectorStore`."
```

```panel
kind = "table"
title = "Qual botão faz o quê"
header = [
  "Botão",
  "Controla",
  "Sem ele",
]
rows = [
  ["`topK`", "quantos resultados voltam", "mais contexto que o necessário"],
  ["`similarityThreshold`", "quão perto é perto o bastante", "resultados fora do assunto"],
  ["`filterExpression`", "quem pode ser resultado", "texto de outro cliente na resposta"],
]
```

## Recuperacao.java

```java
import java.util.*;
import org.springframework.ai.chat.client.ChatClient;
import org.springframework.ai.chat.messages.AssistantMessage;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.Prompt;
import org.springframework.ai.document.Document;
import org.springframework.ai.embedding.*;
import org.springframework.ai.rag.advisor.RetrievalAugmentationAdvisor;
import org.springframework.ai.rag.retrieval.search.VectorStoreDocumentRetriever;
import org.springframework.ai.vectorstore.*;
import org.springframework.core.task.SyncTaskExecutor;

public class Recuperacao {
    static final List<String> PALAVRAS =
        List.of("reembolso", "frete", "garantia", "nota");

    // embeddings falsos: uma posição por palavra, mais uma constante
    static class EmbeddingPalavras implements EmbeddingModel {
        float[] vetor(String texto) {
            var v = new float[PALAVRAS.size() + 1];
            for (int i = 0; i < PALAVRAS.size(); i++)
                if (texto.toLowerCase().contains(PALAVRAS.get(i))) v[i] = 1f;
            v[PALAVRAS.size()] = 0.1f;
            return v;
        }
        public EmbeddingResponse call(EmbeddingRequest r) {
            var out = new ArrayList<Embedding>();
            for (String s : r.getInstructions())
                out.add(new Embedding(vetor(s), out.size()));
            return new EmbeddingResponse(out);
        }
        public float[] embed(Document d) { return vetor(d.getText()); }
    }

    static class ModeloEco implements ChatModel {
        Prompt ultimo;
        public ChatResponse call(Prompt p) {
            ultimo = p;
            return new ChatResponse(List.of(
                new Generation(new AssistantMessage("ok"))));
        }
    }

    static void mostrar(String rotulo, List<Document> docs) {
        System.out.println(rotulo + ": " + docs.stream()
            .map(d -> d.getId() + "@" + String.format(Locale.ROOT,
                "%.2f", d.getScore())).toList());
    }

    static SearchRequest.Builder pedir(String texto, int k) {
        return SearchRequest.builder().query(texto).topK(k);
    }

    public static void main(String[] args) {
        var base = SimpleVectorStore.builder(new EmbeddingPalavras()).build();
        base.add(List.of(
            new Document("r1", "Reembolso em até 30 dias.",
                Map.of("cliente", "acme")),
            new Document("f1", "O frete leva 5 dias.",
                Map.of("cliente", "acme")),
            new Document("r2", "O reembolso vai com a nota.",
                Map.of("cliente", "globex"))));

        mostrar("reembolso", base.similaritySearch(
            pedir("reembolso", 3).build()));
        mostrar("poema", base.similaritySearch(
            pedir("um poema sobre o mar", 3).build()));
        mostrar("poema, limiar", base.similaritySearch(
            pedir("um poema sobre o mar", 3)
                .similarityThreshold(0.5).build()));

        var topo = base.similaritySearch(pedir("reembolso", 1).build());
        System.out.println("filtro depois do topK: " + topo.stream()
            .filter(d -> "globex".equals(d.getMetadata().get("cliente")))
            .map(Document::getId).toList());
        mostrar("filtro na busca", base.similaritySearch(
            pedir("reembolso", 1).filterExpression("cliente == 'globex'")
                .build()));

        var modelo = new ModeloEco();
        var buscador = VectorStoreDocumentRetriever.builder()
            .vectorStore(base).topK(2).similarityThreshold(0.5).build();
        var rag = RetrievalAugmentationAdvisor.builder()
            .documentRetriever(buscador)
            .taskExecutor(new SyncTaskExecutor()).build();
        var cliente = ChatClient.builder(modelo)
            .defaultAdvisors(rag).build();
        var achou = cliente.prompt().user("reembolso")
            .call().chatClientResponse();
        System.out.println("contexto: " + ((List<?>) achou.context()
            .get(RetrievalAugmentationAdvisor.DOCUMENT_CONTEXT))
            .stream().map(d -> ((Document) d).getId()).toList());
        cliente.prompt().user("um poema sobre o mar").call().content();
        System.out.println("sem resultado, modelo avisado: "
            + modelo.ultimo.getUserMessage().getText().contains("outside your knowledge base"));
    }
}
```

```output
reembolso: [r1@1.00, r2@0.71, f1@0.01]
poema: [f1@0.10, r1@0.10, r2@0.07]
poema, limiar: []
filtro depois do topK: []
filtro na busca: [r2@0.71]
contexto: [r1, r2]
sem resultado, modelo avisado: true
```

```notes
66 = "Nada aqui é sobre o mar, e três documentos ainda voltam."
73 = "O topK(1) guardou o documento do outro cliente, e o filtro o jogou fora."
85 = "Um executor síncrono, para a JVM da demo poder sair."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-resposta-incompleta.log

{{quiz:c2-incident-1}}

# A oficina: ferramentas que o modelo pode pedir

- Uma ferramenta é um nome, uma descrição e um esquema JSON dos parâmetros. O modelo pede e o seu código executa.
- O `ToolCallingAdvisor` roda o laço: o resultado volta como `ToolResponseMessage` e o modelo responde de novo.
- Uma `RuntimeException` da ferramenta volta ao modelo como texto, com detalhes internos.
- `returnDirect` pula a segunda chamada ao modelo.

## ideia.md

```md
# O modelo pede, o seu código executa
- Uma ferramenta é um nome, uma descrição e um esquema **JSON** (JavaScript Object Notation) dos parâmetros. O modelo nunca a executa: ele responde com um pedido, e a sua **JVM** (Java Virtual Machine) chama o código.
- O `ToolCallingAdvisor` fecha o laço: pedido, ferramenta, `ToolResponseMessage`, e o modelo responde de novo.
- `@ToolParam(description = ...)` num parâmetro diz ao modelo o que enviar.
- Uma `RuntimeException` da ferramenta não derruba nada: a mensagem volta como resultado. Exceções verificadas e `Error`s chegam ao chamador. A mensagem de uma `NullPointerException` traz nomes de classe e de método.
- Por isso a ferramenta captura e devolve uma mensagem que eu escrevi, curta e sem detalhes internos.
- `returnDirect` encerra o laço na ferramenta: o resultado é a resposta, sem segunda chamada.
```

```notes
5 = "O modelo pode repetir esse texto ao usuário."
```

```panel
kind = "table"
title = "O que o modelo recebe de volta"
header = [
  "Caso",
  "Resultado que o modelo lê",
]
rows = [
  ["a ferramenta retorna", "o valor de retorno como texto JSON"],
  ["a ferramenta lança `RuntimeException`", "a mensagem da exceção"],
  ["a ferramenta captura", "a mensagem que você escreveu"],
  ["`returnDirect`", "nada: o resultado é a resposta"],
]
```

## LacoDeFerramenta.java

```java
import java.util.*;
import java.util.function.Function;
import org.springframework.ai.chat.client.ChatClient;
import org.springframework.ai.chat.client.advisor.ToolCallingAdvisor;
import org.springframework.ai.chat.messages.*;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.*;
import org.springframework.ai.model.tool.ToolCallingChatOptions;
import org.springframework.ai.tool.annotation.ToolParam;
import org.springframework.ai.tool.function.FunctionToolCallback;
import org.springframework.ai.tool.metadata.ToolMetadata;

public class LacoDeFerramenta {
    record ConsultaStatus(
        @ToolParam(description = "o id do pedido") String pedidoId) {}

    static String situacao(ConsultaStatus r) {
        if (r.pedidoId().equals("A-9"))
            throw new IllegalStateException("serviço de pedidos fora do ar");
        return "ENVIADO";
    }

    static String protegida(ConsultaStatus r) {
        if (r.pedidoId() == null)
            return "erro: pedidoId é obrigatório";
        try {
            return situacao(r);
        } catch (IllegalStateException e) {
            return "erro: pedidos indisponíveis, tente depois";
        }
    }

    // modelo falso: pede a ferramenta uma vez e mostra o que voltou
    static class ModeloQuePede implements ChatModel {
        final String argumentos;
        ModeloQuePede(String argumentos) { this.argumentos = argumentos; }
        public ChatOptions getOptions() {
            return ToolCallingChatOptions.builder().build();
        }
        public ChatResponse call(Prompt p) {
            var ultima = p.getInstructions()
                .get(p.getInstructions().size() - 1);
            if (ultima instanceof ToolResponseMessage volta) {
                System.out.println("  modelo viu: "
                    + volta.getResponses().get(0).responseData());
                return new ChatResponse(List.of(
                    new Generation(new AssistantMessage("pronto"))));
            }
            var pedido = new AssistantMessage.ToolCall(
                "c1", "function", "situacao", argumentos);
            return new ChatResponse(List.of(new Generation(
                AssistantMessage.builder().content("")
                    .toolCalls(List.of(pedido)).build())));
        }
    }

    static void rodar(String rotulo, Function<ConsultaStatus, String> corpo,
            String argumentos, boolean direto) {
        System.out.println(rotulo);
        var ferramenta = FunctionToolCallback.builder("situacao", corpo)
            .description("Consulta a situação de um pedido")
            .toolMetadata(ToolMetadata.builder()
                .returnDirect(direto).build())
            .inputType(ConsultaStatus.class).build();
        var resposta = ChatClient.builder(new ModeloQuePede(argumentos))
            .defaultAdvisors(ToolCallingAdvisor.builder().build()).build()
            .prompt().user("cadê o meu pedido?").tools(ferramenta)
            .call().content();
        System.out.println("  resposta: " + resposta);
    }

    public static void main(String[] args) {
        var ok = "{\"pedidoId\":\"B-1\"}";
        var fora = "{\"pedidoId\":\"A-9\"}";
        var errado = "{\"id\":\"B-1\"}";
        rodar("crua, ok", LacoDeFerramenta::situacao, ok, false);
        rodar("crua, serviço fora", LacoDeFerramenta::situacao, fora, false);
        rodar("crua, argumento errado", LacoDeFerramenta::situacao, errado, false);
        rodar("protegida, serviço fora", LacoDeFerramenta::protegida, fora, false);
        rodar("protegida, argumento errado", LacoDeFerramenta::protegida, errado, false);
        rodar("direta, ok", LacoDeFerramenta::situacao, ok, true);
    }
}
```

```output
crua, ok
  modelo viu: "ENVIADO"
  resposta: pronto
crua, serviço fora
  modelo viu: serviço de pedidos fora do ar
  resposta: pronto
crua, argumento errado
  modelo viu: Cannot invoke "String.equals(Object)" because the return value of "LacoDeFerramenta$ConsultaStatus.pedidoId()" is null
  resposta: pronto
protegida, serviço fora
  modelo viu: "erro: pedidos indisponíveis, tente depois"
  resposta: pronto
protegida, argumento errado
  modelo viu: "erro: pedidoId é obrigatório"
  resposta: pronto
direta, ok
  resposta: "ENVIADO"
```

```notes
23 = "A mesma ferramenta, com as falhas decididas por você."
62 = "`returnDirect` mora nos metadados da ferramenta."
81 = "Sem linha `modelo viu`: o modelo não foi chamado de novo."
```

## incidente-ferramenta-vaza.log

{{quiz:c3-incident-1}}

# O campo de provas: testar sem modelo

- Um `ChatModel` falso que responde seguindo um roteiro e guarda cada `Prompt` deixa o teste rápido e igual toda vez.
- Ele prova o seu código: o prompt que ele monta, como lê respostas, o que faz com uma ruim.
- Conte as chamadas: um retry ou um laço aparece como prompts a mais.

## ideia.md

```md
# O roteiro e o registro
- Um `ChatModel` falso faz duas coisas: responde seguindo um roteiro e guarda cada `Prompt` que recebeu.
- Confira o prompt (mensagem de sistema, texto do usuário, opções) e o número de chamadas. Foi isso que o seu código decidiu.
- Roteirize também as respostas ruins: texto que não é JSON, resposta vazia. O fallback é um caminho próprio.
- Um teste que confere só a resposta roteirizada confere só o roteiro.
- Se o modelo de verdade responde bem é trabalho de um conjunto de avaliação, rodado à parte e não a cada commit.
```

```notes
5 = "A resposta é a única coisa do teste que você mesmo escreveu."
```

```panel
kind = "table"
title = "O que um teste roteirizado pode dizer"
header = [
  "Pergunta",
  "Responde?",
]
rows = [
  ["Meu código monta o prompt certo?", "sim"],
  ["Ele sobrevive a uma resposta ruim?", "sim"],
  ["O modelo de verdade está certo?", "não"],
]
```

## ModeloRoteirizado.java

```java
import java.util.*;
import org.springframework.ai.chat.client.*;
import org.springframework.ai.chat.client.advisor.api.*;
import org.springframework.ai.chat.messages.*;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.Prompt;

public class ModeloRoteirizado {
    record Resumo(String titulo, int estrelas) {}

    // modelo roteirizado: responde em ordem e guarda cada prompt
    static class Roteirizado implements ChatModel {
        final Deque<String> respostas;
        final List<Prompt> prompts = new ArrayList<>();
        Roteirizado(String... respostas) {
            this.respostas = new ArrayDeque<>(List.of(respostas));
        }
        public ChatResponse call(Prompt p) {
            prompts.add(p);
            if (respostas.isEmpty())
                throw new IllegalStateException("chamada sem roteiro");
            return new ChatResponse(List.of(
                new Generation(new AssistantMessage(respostas.poll()))));
        }
    }

    // o código testado: um serviço de resumo
    static class Avaliacoes {
        final ChatClient cliente;
        Avaliacoes(ChatModel modelo) {
            cliente = ChatClient.builder(modelo)
                .defaultSystem("Resuma em uma frase.").build();
        }
        Resumo resumir(String texto) {
            try {
                return cliente.prompt()
                    .user(u -> u.text("Avaliação: {a}").param("a", texto))
                    .call().entity(Resumo.class);
            } catch (RuntimeException e) {
                return new Resumo("indisponível", 0);
            }
        }
    }

    static void conferir(String nome, boolean ok) {
        System.out.println((ok ? "OK " : "FALHOU ") + nome);
    }

    public static void main(String[] args) {
        var modelo = new Roteirizado("{\"titulo\":\"Bom\",\"estrelas\":4}");
        var resultado = new Avaliacoes(modelo).resumir("Adorei");
        var prompt = modelo.prompts.get(0);
        conferir("mensagem de sistema", prompt.getSystemMessage().getText()
            .equals("Resuma em uma frase."));
        conferir("texto do usuário tem a avaliação",
            prompt.getUserMessage().getText().startsWith("Avaliação: Adorei"));
        conferir("resposta lida", resultado.equals(new Resumo("Bom", 4)));

        var quebrado = new Roteirizado("isto não é json");
        var reserva = new Avaliacoes(quebrado).resumir("Mais ou menos");
        conferir("resposta ruim cai no fallback", reserva.estrelas() == 0);

        conferir("uma chamada por resumo", quebrado.prompts.size() == 1);
    }
}
```

```output
OK mensagem de sistema
OK texto do usuário tem a avaliação
OK resposta lida
OK resposta ruim cai no fallback
OK uma chamada por resumo
```

```notes
20 = "Uma chamada a mais dá erro na hora, em vez de inventar uma resposta."
39 = "O fallback em que o teste abaixo entra."
63 = "Um retry apareceria aqui."
```

## armadilha-teste.java

{{quiz:c4-trap-1}}

# Mais fundo: o que o client acrescenta por você

- `entity(...)` acrescenta o esquema JSON e instruções à sua mensagem do usuário: uma linha sua virou 21 linhas.
- Um método `@Tool` pega os nomes dos parâmetros da classe compilada: sem `-parameters`, `arg0`.

## schemas.md

```md
# O que o client acrescenta por você
- `entity(Class)` acrescenta instruções de formato e o esquema **JSON** (JavaScript Object Notation) do tipo à mensagem do usuário. Uma linha minha virou 21 linhas, e toda chamada paga por elas em tokens.
- Um método `@Tool` pega os nomes dos parâmetros da classe compilada. Compilado sem `-parameters`, o esquema diz `arg0`, e a descrição é tudo o que o modelo tem.
- O parent Maven e o plugin Gradle do Spring Boot ligam o `-parameters`. Um launcher de código-fonte ou um build feito à mão não. Os componentes de um record mantêm os nomes nos dois casos, mas um record passado como parâmetro de método continua sendo `arg0` sem `-parameters`.
- Olho o esquema que a minha ferramenta realmente envia antes de confiar nele.
```

```notes
2 = "As instruções de formato vêm primeiro, depois o esquema."
```

## Esquemas.java

```java
import java.util.*;
import org.springframework.ai.chat.client.ChatClient;
import org.springframework.ai.chat.messages.AssistantMessage;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.Prompt;
import org.springframework.ai.tool.annotation.*;
import org.springframework.ai.tool.method.MethodToolCallbackProvider;

public class Esquemas {
    record Roteiro(String cidade, int dias) {}

    static class Pedidos {
        @Tool(description = "Consulta um pedido")
        String situacao(@ToolParam(description = "o id do pedido") String pedidoId) {
            return "ENVIADO";
        }
    }

    static class Espiao implements ChatModel {
        Prompt ultimo;
        public ChatResponse call(Prompt p) {
            ultimo = p;
            return new ChatResponse(List.of(new Generation(
                new AssistantMessage("{\"cidade\":\"Porto\",\"dias\":2}"))));
        }
    }

    public static void main(String[] args) {
        var espiao = new Espiao();
        var roteiro = ChatClient.create(espiao).prompt()
            .user("Planeje uma viagem curta").call().entity(Roteiro.class);
        var texto = espiao.ultimo.getUserMessage().getText();
        System.out.println(roteiro);
        System.out.println("linhas que escrevi: 1, linhas enviadas: "
            + texto.lines().count());
        System.out.println("esquema enviado: " + texto.contains("\"dias\""));

        var ferramentas = MethodToolCallbackProvider.builder()
            .toolObjects(new Pedidos()).build().getToolCallbacks();
        var esquema = ferramentas[0].getToolDefinition().inputSchema();
        var nome = esquema.replaceAll(
            "(?s).*\"properties\" : \\{\\s*\"([^\"]+)\".*", "$1");
        System.out.println("nome do parâmetro da ferramenta: " + nome);
    }
}
```

```output
Roteiro[cidade=Porto, dias=2]
linhas que escrevi: 1, linhas enviadas: 21
esquema enviado: true
nome do parâmetro da ferramenta: arg0
```

```notes
34 = "A única linha que escrevi contra o que foi enviado."
41 = "Lê o nome do primeiro parâmetro no esquema."
```

## incidente-arg0.log

{{quiz:c5-incident-1}}
