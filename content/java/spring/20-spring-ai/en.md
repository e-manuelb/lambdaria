+++
title = "Spring AI: chat, retrieval and tools"
npc = "Ms. Aurora Tinteiro"
hello = [
  "A letter leaves my desk exactly as I wrote it.",
  "But before it goes out, it passes through every clerk's hands, one after another. Whoever stamps first sees what the last one never will.",
]
after = "Know who handles the letter, and in what order. The rest is ink."

[[further_reading]]
title = "Spring AI in Action"
author = "Craig Walls"

[techniques.advisor-order]
name = "Advisor order"
desc = "Advisors run by getOrder, lowest first on the way in: put what masks or rewrites data before what logs it, whatever the registration order."

[techniques.spring-ai-threshold]
name = "Similarity threshold"
desc = "topK only caps the count: set a similarityThreshold, and treat an empty result as a case of its own."

[techniques.filter-in-query]
name = "Filter in the search"
desc = "A metadata filter belongs in the search request: filtering the list after topK can throw away every hit."

[techniques.tool-error-as-text]
name = "Tool error as text"
desc = "A RuntimeException a tool throws goes back to the model as text: catch it and return a short message you wrote, with no internals."

[techniques.assert-the-prompt]
name = "Assert the prompt"
desc = "With a scripted fake model, assert on the prompt and on the calls your code made, not on the reply you scripted."
+++

# The letter and its clerks: the chat client

- A `ChatClient` call builds a `Prompt`, passes it through a chain of advisors and only then reaches the `ChatModel`.
- Each advisor has an order: the lowest runs first on the way in and last on the way out. The registration order does not count.
- I put what hides or rewrites data before what records it.

## ideia.md

```md
# A letter and its clerks
- `ChatClient` builds a `Prompt` (system message, user message, options) and sends it through a chain of **advisors**. The last link calls the `ChatModel`.
- An advisor, as a `BaseAdvisor`, has `before` (changes the request going in) and `after` (changes the response coming out).
- `getOrder()` sets the sequence: lowest first going in, and the reverse coming out. The order of `defaultAdvisors` is not the sequence.
- `defaultSystem` and `defaultAdvisors` apply to every call. A `system(...)` on one call replaces the default for that call.
- Tests swap in a fake `ChatModel`: no network, and the same answer every time.
- Every example here runs on Spring AI 2.0.3.
```

```notes
4 = "`Advisor` extends Spring's `Ordered`, so the same rule applies."
```

```panel
kind = "flow"
title = "Going in and coming out"
steps = [
  "ChatClient builds the Prompt",
  "Advisors, lowest order first",
  "ChatModel answers",
  "Advisors again, highest order first",
  "The reply returns to your code",
]
```

## AdvisorOrder.java

```java
import java.util.*;
import org.springframework.ai.chat.client.*;
import org.springframework.ai.chat.client.advisor.api.*;
import org.springframework.ai.chat.messages.*;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.Prompt;

public class AdvisorOrder {
    static final List<String> trace = new ArrayList<>();

    // fake model: no network, always the same answer
    static class FakeModel implements ChatModel {
        public ChatResponse call(Prompt p) {
            trace.add("model");
            return new ChatResponse(List.of(
                new Generation(new AssistantMessage("ok"))));
        }
    }

    static abstract class Step implements BaseAdvisor {
        final String name;
        final int order;
        Step(String name, int order) {
            this.name = name;
            this.order = order;
        }
        public int getOrder() { return order; }
        public String getName() { return name; }
        public ChatClientResponse after(ChatClientResponse r,
                AdvisorChain chain) {
            trace.add(name + " out");
            return r;
        }
    }

    static class Redact extends Step {
        Redact(int order) { super("redact", order); }
        public ChatClientRequest before(ChatClientRequest r,
                AdvisorChain chain) {
            trace.add("redact in");
            String text = r.prompt().getUserMessage().getText()
                .replaceAll("\\d{4}-\\d{4}", "****-****");
            return r.mutate().prompt(r.prompt()
                .augmentUserMessage(m -> new UserMessage(text)))
                .build();
        }
    }

    static class Audit extends Step {
        Audit(int order) { super("audit", order); }
        public ChatClientRequest before(ChatClientRequest r,
                AdvisorChain chain) {
            trace.add("audit in");
            System.out.println("audit log: "
                + r.prompt().getUserMessage().getText());
            return r;
        }
    }

    static void run(Step redact, Step audit) {
        trace.clear();
        var client = ChatClient.builder(new FakeModel())
            .defaultAdvisors(audit, redact).build();
        client.prompt().user("Pay with card 1234-5678")
            .call().content();
        System.out.println(trace);
    }

    public static void main(String[] args) {
        run(new Redact(0), new Audit(10));
        run(new Redact(20), new Audit(10));
    }
}
```

```output
audit log: Pay with card ****-****
[redact in, audit in, model, audit out, redact out]
audit log: Pay with card 1234-5678
[audit in, redact in, model, redact out, audit out]
```

```notes
27 = "The sequence lives here, not in the registration."
54 = "What the audit sees depends on where it stands."
63 = "Registered in the opposite order on purpose."
```

## incidente-cartao-no-log.log

{{quiz:c1-incident-1}}

# The library: retrieval and the vector store

- A `VectorStore` embeds the question and returns the closest documents, each with a score.
- `topK` caps how many come back, not how good they are. A `similarityThreshold` cuts the rest, and an empty list is a normal answer.
- A metadata filter goes into the search itself, not after `topK`.

## ideia.md

```md
# Closest is not relevant
- A `VectorStore` turns the question into a vector with an `EmbeddingModel` and returns the closest `Document`s, each with a `score`. `SimpleVectorStore` keeps them in memory.
- `topK` caps the count, not the quality. Three off-topic documents are still the closest three.
- `similarityThreshold` drops what scores below it. No match: an empty list.
- `filterExpression` (`tenant == 'globex'`) goes inside the `SearchRequest`, so `topK` counts only what passed the filter.
- `RetrievalAugmentationAdvisor` retrieves and puts the chunks in the prompt. Nothing retrieved: it tells the model to say it cannot answer.
- Documents and questions come from the same `EmbeddingModel`. Change it and the store is embedded again.
```

```notes
2 = "Real stores sit behind the same `VectorStore` interface."
```

```panel
kind = "table"
title = "Which knob does what"
header = [
  "Knob",
  "Controls",
  "Without it",
]
rows = [
  ["`topK`", "how many hits come back", "more context than needed"],
  ["`similarityThreshold`", "how close is close enough", "off-topic hits"],
  ["`filterExpression`", "who may be a hit", "another tenant's text in the answer"],
]
```

## Retrieval.java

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

public class Retrieval {
    static final List<String> WORDS =
        List.of("refund", "shipping", "warranty", "invoice");

    // fake embeddings: one slot per word, plus a small constant
    static class WordEmbedding implements EmbeddingModel {
        float[] vec(String text) {
            var v = new float[WORDS.size() + 1];
            for (int i = 0; i < WORDS.size(); i++)
                if (text.toLowerCase().contains(WORDS.get(i))) v[i] = 1f;
            v[WORDS.size()] = 0.1f;
            return v;
        }
        public EmbeddingResponse call(EmbeddingRequest r) {
            var out = new ArrayList<Embedding>();
            for (String s : r.getInstructions())
                out.add(new Embedding(vec(s), out.size()));
            return new EmbeddingResponse(out);
        }
        public float[] embed(Document d) { return vec(d.getText()); }
    }

    static class EchoModel implements ChatModel {
        Prompt last;
        public ChatResponse call(Prompt p) {
            last = p;
            return new ChatResponse(List.of(
                new Generation(new AssistantMessage("ok"))));
        }
    }

    static void show(String label, List<Document> docs) {
        System.out.println(label + ": " + docs.stream()
            .map(d -> d.getId() + "@" + String.format(Locale.ROOT,
                "%.2f", d.getScore())).toList());
    }

    static SearchRequest.Builder ask(String text, int k) {
        return SearchRequest.builder().query(text).topK(k);
    }

    public static void main(String[] args) {
        var store = SimpleVectorStore.builder(new WordEmbedding()).build();
        store.add(List.of(
            new Document("r1", "Refund within 30 days.",
                Map.of("tenant", "acme")),
            new Document("s1", "Shipping takes 5 days.",
                Map.of("tenant", "acme")),
            new Document("r2", "Refund goes with the invoice.",
                Map.of("tenant", "globex"))));

        show("refund", store.similaritySearch(
            ask("refund", 3).build()));
        show("poem", store.similaritySearch(
            ask("a poem about the sea", 3).build()));
        show("poem, threshold", store.similaritySearch(
            ask("a poem about the sea", 3)
                .similarityThreshold(0.5).build()));

        var top = store.similaritySearch(ask("refund", 1).build());
        System.out.println("filter after topK: " + top.stream()
            .filter(d -> "globex".equals(d.getMetadata().get("tenant")))
            .map(Document::getId).toList());
        show("filter in the query", store.similaritySearch(
            ask("refund", 1).filterExpression("tenant == 'globex'")
                .build()));

        var model = new EchoModel();
        var retriever = VectorStoreDocumentRetriever.builder()
            .vectorStore(store).topK(2).similarityThreshold(0.5).build();
        var rag = RetrievalAugmentationAdvisor.builder()
            .documentRetriever(retriever)
            .taskExecutor(new SyncTaskExecutor()).build();
        var client = ChatClient.builder(model)
            .defaultAdvisors(rag).build();
        var found = client.prompt().user("refund")
            .call().chatClientResponse();
        System.out.println("context: " + ((List<?>) found.context()
            .get(RetrievalAugmentationAdvisor.DOCUMENT_CONTEXT))
            .stream().map(d -> ((Document) d).getId()).toList());
        client.prompt().user("a poem about the sea").call().content();
        System.out.println("no hits, model told it has no answer: "
            + model.last.getUserMessage().getText().contains("outside your knowledge base"));
    }
}
```

```output
refund: [r1@1.00, r2@0.71, s1@0.01]
poem: [s1@0.10, r1@0.10, r2@0.07]
poem, threshold: []
filter after topK: []
filter in the query: [r2@0.71]
context: [r1, r2]
no hits, model told it has no answer: true
```

```notes
66 = "Nothing here is about the sea, and three documents still come back."
73 = "topK(1) kept the other tenant's document, and the filter threw it away."
85 = "A synchronous executor, so the demo JVM can exit."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-resposta-incompleta.log

{{quiz:c2-incident-1}}

# The workshop: tools the model can ask for

- A tool is a name, a description and a JSON schema of its parameters. The model asks for it and your code runs it.
- `ToolCallingAdvisor` runs the loop: the result goes back as a `ToolResponseMessage` and the model answers again.
- A `RuntimeException` a tool throws goes back to the model as text, internals included.
- `returnDirect` skips the second model call.

## ideia.md

```md
# The model asks, your code runs
- A tool is a name, a description and a **JSON** (JavaScript Object Notation) schema of its parameters. The model never runs it: it answers with a request, and your **JVM** (Java Virtual Machine) calls the code.
- `ToolCallingAdvisor` closes the loop: request, tool, `ToolResponseMessage`, and the model answers again.
- `@ToolParam(description = ...)` on a parameter tells the model what to send.
- A tool that throws a `RuntimeException` is not a crash: the message goes back as the result. Checked exceptions and `Error`s reach the `ChatClient` caller. A `NullPointerException` message carries class and method names.
- So the tool catches and returns a message you wrote, short and with no internals.
- `returnDirect` ends the loop at the tool: its result is the reply, with no second model call.
```

```notes
5 = "The model may repeat that text to the user."
```

```panel
kind = "table"
title = "What the model gets back"
header = [
  "Case",
  "Result the model reads",
]
rows = [
  ["tool returns", "the return value as JSON text"],
  ["tool throws a `RuntimeException`", "the exception message"],
  ["tool catches", "the message you wrote"],
  ["`returnDirect`", "nothing: the result is the reply"],
]
```

## ToolLoop.java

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

public class ToolLoop {
    record StatusRequest(
        @ToolParam(description = "the order id") String orderId) {}

    static String status(StatusRequest r) {
        if (r.orderId().equals("A-9"))
            throw new IllegalStateException("order service down");
        return "SHIPPED";
    }

    static String guarded(StatusRequest r) {
        if (r.orderId() == null)
            return "error: orderId is required";
        try {
            return status(r);
        } catch (IllegalStateException e) {
            return "error: orders unavailable, try again later";
        }
    }

    // fake model: asks for the tool once, then shows what it got back
    static class AskingModel implements ChatModel {
        final String arguments;
        AskingModel(String arguments) { this.arguments = arguments; }
        public ChatOptions getOptions() {
            return ToolCallingChatOptions.builder().build();
        }
        public ChatResponse call(Prompt p) {
            var last = p.getInstructions()
                .get(p.getInstructions().size() - 1);
            if (last instanceof ToolResponseMessage back) {
                System.out.println("  model saw: "
                    + back.getResponses().get(0).responseData());
                return new ChatResponse(List.of(
                    new Generation(new AssistantMessage("done"))));
            }
            var call = new AssistantMessage.ToolCall(
                "c1", "function", "status", arguments);
            return new ChatResponse(List.of(new Generation(
                AssistantMessage.builder().content("")
                    .toolCalls(List.of(call)).build())));
        }
    }

    static void run(String label, Function<StatusRequest, String> body,
            String arguments, boolean direct) {
        System.out.println(label);
        var tool = FunctionToolCallback.builder("status", body)
            .description("Looks up the status of one order")
            .toolMetadata(ToolMetadata.builder()
                .returnDirect(direct).build())
            .inputType(StatusRequest.class).build();
        var reply = ChatClient.builder(new AskingModel(arguments))
            .defaultAdvisors(ToolCallingAdvisor.builder().build()).build()
            .prompt().user("where is my order?").tools(tool)
            .call().content();
        System.out.println("  reply: " + reply);
    }

    public static void main(String[] args) {
        var ok = "{\"orderId\":\"B-1\"}";
        var down = "{\"orderId\":\"A-9\"}";
        var wrong = "{\"id\":\"B-1\"}";
        run("raw, ok", ToolLoop::status, ok, false);
        run("raw, service down", ToolLoop::status, down, false);
        run("raw, wrong argument", ToolLoop::status, wrong, false);
        run("guarded, service down", ToolLoop::guarded, down, false);
        run("guarded, wrong argument", ToolLoop::guarded, wrong, false);
        run("direct, ok", ToolLoop::status, ok, true);
    }
}
```

```output
raw, ok
  model saw: "SHIPPED"
  reply: done
raw, service down
  model saw: order service down
  reply: done
raw, wrong argument
  model saw: Cannot invoke "String.equals(Object)" because the return value of "ToolLoop$StatusRequest.orderId()" is null
  reply: done
guarded, service down
  model saw: "error: orders unavailable, try again later"
  reply: done
guarded, wrong argument
  model saw: "error: orderId is required"
  reply: done
direct, ok
  reply: "SHIPPED"
```

```notes
23 = "Same tool, with the failures decided by you."
62 = "`returnDirect` lives in the tool's metadata."
81 = "No `model saw` line: the model was not called again."
```

## incidente-ferramenta-vaza.log

{{quiz:c3-incident-1}}

# The proving ground: testing without a model

- A fake `ChatModel` that replies from a script and keeps each `Prompt` makes the test fast and the same every time.
- It proves your code: the prompt it builds, how it reads replies, what it does with a bad one.
- Count the calls: a retry or a loop shows up as extra prompts.

## ideia.md

```md
# The script and the record
- A fake `ChatModel` does two things: it replies from a script and keeps every `Prompt` it received.
- Assert on the prompt (system message, user text, options) and on the number of calls. Those are what your code decided.
- Script the bad replies too: text that is not JSON, an empty answer. The fallback is a path of its own.
- A test that checks only the scripted reply checks only the script.
- Whether the real model answers well is a job for an eval set, run apart and not on every commit.
```

```notes
5 = "The reply is the one thing in the test that you wrote yourself."
```

```panel
kind = "table"
title = "What a scripted test can say"
header = [
  "Question",
  "Can it answer?",
]
rows = [
  ["Does my code build the right prompt?", "yes"],
  ["Does it survive a bad reply?", "yes"],
  ["Is the real model correct?", "no"],
]
```

## ScriptedModel.java

```java
import java.util.*;
import org.springframework.ai.chat.client.*;
import org.springframework.ai.chat.client.advisor.api.*;
import org.springframework.ai.chat.messages.*;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.Prompt;

public class ScriptedModel {
    record Summary(String title, int stars) {}

    // scripted model: replies in order and keeps every prompt
    static class Scripted implements ChatModel {
        final Deque<String> replies;
        final List<Prompt> prompts = new ArrayList<>();
        Scripted(String... replies) {
            this.replies = new ArrayDeque<>(List.of(replies));
        }
        public ChatResponse call(Prompt p) {
            prompts.add(p);
            if (replies.isEmpty())
                throw new IllegalStateException("unscripted call");
            return new ChatResponse(List.of(
                new Generation(new AssistantMessage(replies.poll()))));
        }
    }

    // the code under test: a summary service
    static class Reviews {
        final ChatClient client;
        Reviews(ChatModel model) {
            client = ChatClient.builder(model)
                .defaultSystem("Summarize in one sentence.").build();
        }
        Summary summarize(String text) {
            try {
                return client.prompt()
                    .user(u -> u.text("Review: {r}").param("r", text))
                    .call().entity(Summary.class);
            } catch (RuntimeException e) {
                return new Summary("unavailable", 0);
            }
        }
    }

    static void check(String name, boolean ok) {
        System.out.println((ok ? "PASS " : "FAIL ") + name);
    }

    public static void main(String[] args) {
        var model = new Scripted("{\"title\":\"Good\",\"stars\":4}");
        var result = new Reviews(model).summarize("Loved it");
        var prompt = model.prompts.get(0);
        check("system message", prompt.getSystemMessage().getText()
            .equals("Summarize in one sentence."));
        check("user text has the review",
            prompt.getUserMessage().getText().startsWith("Review: Loved it"));
        check("reply parsed", result.equals(new Summary("Good", 4)));

        var broken = new Scripted("not json at all");
        var fallback = new Reviews(broken).summarize("Meh");
        check("bad reply falls back", fallback.stars() == 0);

        check("one call per summary", broken.prompts.size() == 1);
    }
}
```

```output
PASS system message
PASS user text has the review
PASS reply parsed
PASS bad reply falls back
PASS one call per summary
```

```notes
20 = "An extra call fails loudly instead of inventing a reply."
39 = "The fallback the test below walks into."
63 = "A retry would show up here."
```

## armadilha-teste.java

{{quiz:c4-trap-1}}

# Deeper: what the client adds for you

- `entity(...)` appends the JSON schema and instructions to your user message: one line of yours became 21.
- A `@Tool` method gets its parameter names from the compiled class: without `-parameters`, `arg0`.

## schemas.md

```md
# What the client adds for you
- `entity(Class)` adds format instructions and the **JSON** schema of the type to the user message. One line of mine became 21, and every call pays for them in tokens.
- A `@Tool` method takes its parameter names from the compiled class. Compiled without `-parameters`, the schema says `arg0`, and the description is all the model has.
- Spring Boot's Maven parent and Gradle plugin turn `-parameters` on. A source launcher or a hand-made build does not. A record's components keep their names either way, but a record passed as a method parameter is still `arg0` without `-parameters`.
- I look at the schema my tool really sends before I trust it.
```

```notes
2 = "Format instructions come first, then the schema."
```

## Schemas.java

```java
import java.util.*;
import org.springframework.ai.chat.client.ChatClient;
import org.springframework.ai.chat.messages.AssistantMessage;
import org.springframework.ai.chat.model.*;
import org.springframework.ai.chat.prompt.Prompt;
import org.springframework.ai.tool.annotation.*;
import org.springframework.ai.tool.method.MethodToolCallbackProvider;

public class Schemas {
    record Trip(String city, int days) {}

    static class Orders {
        @Tool(description = "Looks up one order")
        String status(@ToolParam(description = "the order id") String orderId) {
            return "SHIPPED";
        }
    }

    static class Spy implements ChatModel {
        Prompt last;
        public ChatResponse call(Prompt p) {
            last = p;
            return new ChatResponse(List.of(new Generation(
                new AssistantMessage("{\"city\":\"Porto\",\"days\":2}"))));
        }
    }

    public static void main(String[] args) {
        var spy = new Spy();
        var trip = ChatClient.create(spy).prompt()
            .user("Plan a short trip").call().entity(Trip.class);
        var text = spy.last.getUserMessage().getText();
        System.out.println(trip);
        System.out.println("lines I wrote: 1, lines sent: "
            + text.lines().count());
        System.out.println("schema sent: " + text.contains("\"days\""));

        var tools = MethodToolCallbackProvider.builder()
            .toolObjects(new Orders()).build().getToolCallbacks();
        var schema = tools[0].getToolDefinition().inputSchema();
        var name = schema.replaceAll(
            "(?s).*\"properties\" : \\{\\s*\"([^\"]+)\".*", "$1");
        System.out.println("tool parameter name: " + name);
    }
}
```

```output
Trip[city=Porto, days=2]
lines I wrote: 1, lines sent: 21
schema sent: true
tool parameter name: arg0
```

```notes
34 = "The one line I wrote against what was sent."
41 = "Reads the first parameter name out of the schema."
```

## incidente-arg0.log

{{quiz:c5-incident-1}}
