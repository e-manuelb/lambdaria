+++
title = "Clientes HTTP no Spring"
npc = "Carroceiro Jerônimo"
hello = [
  "Levo a colheita de carroça até as fazendas vizinhas.",
  "Aprendi cedo: nunca espero no portão de ninguém para sempre.",
  "Nem na fila da balança, que só tem cinco pratos.",
]
after = "Agora você sabe quanto esperar no portão, na conversa e na fila. Boa estrada."

[techniques.pool-wait-timeout]
name = "Espera curta pelo pool"
desc = "Limite quanto a thread espera por uma conexão livre (o Apache espera até 3 min por uma das 5 por destino) e dimensione o pool pela vazão."

[techniques.uri-template]
name = "Variável no template da URI"
desc = "No RestClient, passe o valor a uri(\"/cotacoes/{cep}\", cep) em vez de concatenar: o cliente expande e codifica a variável e guarda o template, que de quebra mantém a métrica por endpoint."

[techniques.upgrade-migrator]
name = "Migrator no upgrade"
desc = "No salto para o Boot 4, rode com o spring-boot-properties-migrator: propriedade renomeada deixa de ser lida em silêncio."
+++

# Qual cliente, e de onde ele nasce

- Código novo síncrono usa RestClient; RestTemplate funciona no Framework 7.0, com deprecação no 7.1 e remoção no 8.0.
- WebClient só vale em aplicação reativa ou com streaming, e uma API com muitos endpoints pede uma interface @HttpExchange.
- O cliente nasce do RestClient.Builder injetado pelo Boot, e a variável vai no template da URI, nunca concatenada.

## ideia.md

```md
# Quatro telefones, um padrão
- Todos falam **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto). Muda a API (Application Programming Interface, Interface de Programação de Aplicações) em cima.
- **RestTemplate**: o telefone fixo. Funciona, e o aviso de recolher já saiu.
- **RestClient**: o celular novo. Síncrono e fluente, é o padrão.
- **WebClient**: a central de mensagens. Reativo.
- **@HttpExchange**: a agenda de discagem rápida. Você descreve a API numa interface.
```

```notes
3 = "Deprecação no 7.1, remoção no 8.0. `RestClient.builder(restTemplate)` reaproveita a configuração."
6 = "Boot 3: cada interface virava bean à mão, com `HttpServiceProxyFactory`. No Framework 7, `@ImportHttpServices(group = \"estoque\", types = EstoqueClient.class)` registra o grupo."
```

```panel
kind = "table"
title = "Quando usar"
header = ["Cliente", "Quando"]
rows = [
  ["RestTemplate", "código existente: troque para RestClient"],
  ["RestClient", "padrão em MVC (Model-View-Controller, Modelo-Visão-Controlador), com ou sem threads virtuais"],
  ["WebClient", "WebFlux ou streaming. Em MVC, com `.block()`, não ganha nada"],
  ["`@HttpExchange`", "muitos endpoints da mesma API"],
  ["Feign", "só correções desde o Spring Cloud 2022.0: migre aos poucos"],
]
```

## TemplateDaUri.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import org.springframework.web.client.RestClient;

public class TemplateDaUri {
    static volatile String query;

    static void chamar(RestClient c, String uri,
                       Object... vars) {
        c.get().uri(uri, vars).retrieve()
            .toBodilessEntity();
        int n = query.split("&").length;
        System.out.println(query + " (" + n
            + (n == 1 ? " parâmetro)"
                      : " parâmetros)"));
    }

    public static void main(String[] a) throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            query = t.getRequestURI().getRawQuery();
            t.sendResponseHeaders(204, -1);
            t.close();
        });
        srv.start();
        var frete = RestClient.create("http://127.0.0.1:"
            + srv.getAddress().getPort());
        String nome = "Ana & Filhos";

        System.out.print("template:    ");
        chamar(frete, "/cidades?nome={n}", nome);
        System.out.print("concatenado: ");
        chamar(frete, "/cidades?nome=" + nome);
        srv.stop(0);
    }
}
```

```output
template:    nome=Ana%20%26%20Filhos (1 parâmetro)
concatenado: nome=Ana%20&%20Filhos (2 parâmetros)
```

```notes
27 = "Serve num teste solto. Num app Boot, injete o `RestClient.Builder`: traz timeouts, métrica e o cabeçalho `traceparent`, que liga o trace ao próximo serviço. O `create()` pula isso."
32 = "O RestClient codifica o valor: o `&` do dado fica `%26`, um parâmetro só. De quebra, a métrica ganha a tag `uri=/cidades`."
34 = "Concatenado, o `&` do dado separa parâmetros, e um `/` mudaria a rota. A tag da métrica vira `uri=none`."
```

## incidente-trace.log

{{quiz:c1-incident-1}}

# Três esperas, e a terceira é o pool

- Todo cliente limita três esperas: conectar, ler e pegar uma conexão do pool. Muita gente esquece a terceira.
- O Apache HttpClient 5 tem pool de 5 por destino e espera até 3 minutos, e o read timeout muda de sentido conforme a biblioteca.
- No Boot 4 o prefixo é spring.http.clients.*; sem o migrator, o antigo some com os timeouts sem erro.

## ideia.md

```md
# Conectar, ler, esperar o pool
- **Conectar** e **ler** o Porto já ensinou. A terceira, o **connection request timeout**, é a espera na fila do **pool** por uma conexão livre.
- O **Apache HttpClient 5** tem pool de 5 conexões por destino. Quem não acha livre espera até 3 minutos, e o Boot não muda isso.
- O **read timeout** muda de sentido: no Apache é o silêncio entre pacotes; na fábrica do JDK do Spring, o prazo da troca inteira.
- O Boot 4 escolhe a biblioteca pelo classpath: Apache, Jetty, Reactor Netty, JDK (Java Development Kit, Kit de Desenvolvimento Java) e HttpURLConnection. Sem propriedades, não define timeout.
- Prefixo do Boot 4: `spring.http.clients.*`. O antigo `spring.http.client.*` não é mais lido.
```

```notes
3 = "O HttpClient do JDK não limita conexões: não há fila, mas nada segura a rajada contra a dependência."
5 = "Pôr `httpclient5` no projeto por outro motivo troca o cliente em silêncio. Para forçar: `spring.http.clients.imperative.factory`."
```

```panel
kind = "table"
title = "Duas bibliotecas"
header = ["", "Leitura", "Pool"]
rows = [
  ["Apache HttpClient 5", "silêncio entre pacotes", "5 por destino, 25 no total; espera de até 3 min"],
  ["HttpClient do JDK", "no Spring, prazo da troca inteira", "sem limite de conexões"],
]
```

## incidente-pool.log

{{quiz:c2-incident-1}}

## TimeoutDeLeitura.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.*;
import java.net.http.*;
import java.time.Duration;
import java.util.concurrent.*;

public class TimeoutDeLeitura {
    static URI uri;

    static void rodar(String nome, Callable<byte[]> c) {
        long t0 = System.nanoTime();
        String r;
        try {
            r = "recebeu " + c.call().length + " bytes";
        }
        catch (Exception e) { r = "desistiu"; }
        long dt = System.nanoTime() - t0;
        System.out.println(nome + ": " + r + " em "
            + Math.round(dt / 1e8) / 10.0 + " s");
    }

    public static void main(String[] a)
            throws Exception {
        // cabeçalho na hora, corpo a conta-gotas: 3 s
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            t.sendResponseHeaders(200, 10);
            try (var o = t.getResponseBody()) {
                for (int i = 0; i < 10; i++) {
                    Thread.sleep(300);
                    o.write('x');
                    o.flush();
                }
            } catch (Exception e) { }
        });
        srv.setExecutor(Executors.newCachedThreadPool());
        srv.start();
        uri = URI.create("http://127.0.0.1:"
            + srv.getAddress().getPort() + "/");
        var jdk = HttpClient.newHttpClient();
        var req = HttpRequest.newBuilder(uri).build();
        var corpo =
            HttpResponse.BodyHandlers.ofByteArray();

        rodar("silêncio entre pacotes, 1 s", () -> {
            var c = (HttpURLConnection)
                uri.toURL().openConnection();
            c.setReadTimeout(1000);
            try (var in = c.getInputStream()) {
                return in.readAllBytes();
            }
        });
        rodar("HttpRequest.timeout, 1 s", () -> jdk.send(
            HttpRequest.newBuilder(uri)
                .timeout(Duration.ofSeconds(1)).build(),
            corpo).body());
        rodar("prazo total, 1 s", () -> {
            var f = jdk.sendAsync(req, corpo);
            try {
                return f.get(1, TimeUnit.SECONDS).body();
            } finally { f.cancel(true); }
        });
        System.exit(0);
    }
}
```

```output
silêncio entre pacotes, 1 s: recebeu 10 bytes em 3.1 s
HttpRequest.timeout, 1 s: recebeu 10 bytes em 3.1 s
prazo total, 1 s: desistiu em 1.0 s
```

```notes
49 = "É o que o Apache chama de read timeout: o silêncio entre pacotes. O corpo a conta-gotas nunca estoura."
56 = "Só vale até o cabeçalho chegar. O corpo vem depois."
61 = "É o que a fábrica do JDK do Spring faz com o read timeout: um prazo para a troca inteira."
```

# Erro, repetição e o POST ambíguo

- Com retrieve(), 4xx vira HttpClientErrorException, 5xx vira HttpServerErrorException, e falha de rede vira ResourceAccessException.
- ResourceAccessException junta dois casos opostos: recusa ou connect timeout (o pedido nem saiu) e read timeout (resultado desconhecido). Decido pela causa.
- POST só repete com Idempotency-Key reenviada; o @Retryable fica na consulta, nunca na classe inteira do cliente de pagamento.

## ideia.md

```md
# O que a exceção diz, e o que ela esconde
- 4xx vira `HttpClientErrorException`, e 5xx vira `HttpServerErrorException`. As duas guardam status e corpo.
- Falha de I/O (Input/Output, Entrada e Saída), timeout incluído, vira `ResourceAccessException`.
- Ela junta dois casos opostos: **recusa ou connect timeout**, o pedido nem saiu; **read timeout**, o pedido chegou e o resultado é desconhecido.
- Decida pela **causa**, não pela exceção de fora.
- O `@Retryable` do Framework 7 repete o método quando ele lança uma exceção de `includes`. Posto na classe, vale para todos os métodos dela.
```

```notes
2 = "O `onStatus` transforma um status em exceção do domínio. O 404 de CEP (Código de Endereçamento Postal) sem cobertura é regra de negócio, não falha."
```

```panel
kind = "table"
title = "Repetir?"
caption = "GET, PUT e DELETE são idempotentes. POST só com `Idempotency-Key`, gerada uma vez por pedido e reenviada em toda tentativa."
header = ["O que aconteceu", "Repetir?"]
rows = [
  ["conexão recusada, connect timeout", "sim: o pedido não saiu, até em POST"],
  ["read timeout", "só se idempotente ou com chave"],
  ["503 ou 429", "sim, com backoff e `Retry-After`"],
  ["500, 502, 504", "só se idempotente"],
  ["400, 401, 403, 404, 409, 422", "não: falha igual"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## CobrancaDupla.java

```java
import com.sun.net.httpserver.HttpServer;
import java.net.*;
import java.net.http.*;
import java.net.http.HttpRequest.BodyPublishers;
import java.net.http.HttpResponse.BodyHandlers;
import java.time.Duration;
import java.util.*;
import java.util.concurrent.*;

public class CobrancaDupla {
    static int cobrancas = 0;
    static Set<String> chaves =
        ConcurrentHashMap.newKeySet();

    static void cobrar(URI uri, String chave)
            throws Exception {
        var http = HttpClient.newHttpClient();
        for (int t = 1; t <= 2; t++) { // repete 1 vez
            var b = HttpRequest.newBuilder(uri)
                .timeout(Duration.ofSeconds(1))
                .POST(BodyPublishers.noBody());
            if (chave != null)
                b.header("Idempotency-Key", chave);
            try {
                http.send(b.build(),
                    BodyHandlers.discarding());
                return;
            } catch (HttpTimeoutException e) { }
        }
    }

    public static void main(String[] a)
            throws Exception {
        var srv = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        srv.createContext("/", t -> {
            String k = t.getRequestHeaders()
                .getFirst("Idempotency-Key");
            if (k == null || chaves.add(k))
                cobrancas++;
            try { Thread.sleep(1500); } // lento
            catch (InterruptedException e) { }
            t.sendResponseHeaders(200, -1);
            t.close();
        });
        srv.setExecutor(Executors.newCachedThreadPool());
        srv.start();
        var uri = URI.create("http://127.0.0.1:"
            + srv.getAddress().getPort() + "/cobrancas");

        cobrar(uri, null);
        System.out.println("sem chave: cobranças: "
            + cobrancas);
        cobrancas = 0;
        cobrar(uri, "pedido-42");
        System.out.println("com chave: cobranças: "
            + cobrancas);

        srv.stop(0);
        try { cobrar(uri, null); }
        catch (ConnectException e) {
            System.out.println("servidor fora: "
                + e.getClass().getSimpleName());
        }
        System.exit(0);
    }
}
```

```output
sem chave: cobranças: 2
com chave: cobranças: 1
servidor fora: ConnectException
```

```notes
28 = "O pedido chegou ao provedor: só a resposta não voltou a tempo."
39 = "A chave é do provedor, não do cliente. Sem suporte a ela, não repita: concilie por consulta ou webhook."
```

# Mais fundo: o que o entrevistador cava

- Threads virtuais mudam o lugar da fila, mas não tiram a espera: os timeouts seguem obrigatórios, e o @ConcurrencyLimit dá um teto por dependência.
- Timeout protege as minhas threads; o circuit breaker protege a minha latência e a dependência. O pool se dimensiona pela lei de Little.
- Timeout se prova contra um servidor falso de verdade, não contra mock.

## incidente-virtuais.log

{{quiz:c4-incident-1}}

## ideia.md

```md
# Timeout, breaker e o tamanho do pool
- **Timeout** protege as minhas threads. **Circuit breaker** protege a minha latência e a dependência.
- **Lei de Little**: conexões ocupadas = chamadas por segundo × latência. 100/s × 50 ms = 5. Com folga para o p99: 20 a 30.
- O pool também é o bulkhead da dependência. Alerta: conexões pendentes acima de zero, de forma sustentada.
- Prove timeout contra um servidor falso de verdade (WireMock, MockWebServer): ele abre socket, atrasa, derruba e devolve 503.
- Mockito e `MockRestServiceServer` nunca abrem socket: servem para mapear requisição e resposta.
```

```notes
2 = "O breaker conta as falhas. Passado o limite, ele abre: nem tenta chamar e devolve erro ou fallback na hora."
3 = "A lei de Little e os estados do breaker (aberto, meio-aberto) já foram ensinados na Usina."
```

```panel
kind = "bars"
title = "Chamadas ao frete, de 15 s a 40 s de lentidão"
unit = "chamadas"
items = [
  { label = "só read timeout", value = 250.0, color = "erro" },
  { label = "com breaker", value = 12.0, color = "ok" },
]
```

```panel
kind = "bars"
title = "Checkout médio"
unit = "ms"
items = [
  { label = "só read timeout", value = 1000.0, color = "erro", text = "1000 ms" },
  { label = "com breaker", value = 48.0, color = "ok", text = "48 ms" },
]
```

## FreteTimeoutTest.java

{{quiz:c4-trap-1}}
