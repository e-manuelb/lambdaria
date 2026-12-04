+++
title = "Proxy reverso e balanceamento"
npc = "Mestre Berço"
hello = [
  "Três berços, um navio atrás do outro. Quem decide onde atraca sou eu.",
  "E o berço três tem guindaste velho. Mandar navio para lá só porque é a vez dele é pedir fila.",
]
after = "Olhe a fila antes de mandar. Rodízio cego afunda o cais."

[techniques.fewer-connections]
name = "Menos conexões"
desc = "Manda o pedido para a instância com menos requisições em andamento, e a lenta não acumula fila."

[techniques.trusted-proxy-forwarded]
name = "X-Forwarded do proxy confiável"
desc = "O proxy manda IP e esquema em X-Forwarded-*, e o Spring só confia neles vindos dos seus proxies."

[techniques.liveness-without-db]
name = "Liveness sem banco"
desc = "Liveness só pergunta se o processo travou; dependência externa vai, se for, no readiness."
+++

# Duas metades: o proxy conta, o Spring confia

- O Nginx termina o TLS e repassa ao Spring em HTTP puro, na rede interna.
- Para o Tomcat, quem conectou foi o Nginx, em http. IP do cliente, https e domínio só chegam em X-Forwarded-*.
- São duas metades: o Nginx manda os cabeçalhos e o Spring confia neles. Só uma das duas não muda nada.
- O 1º IP do X-Forwarded-For quem escreve é o cliente. Confio só em internal-proxies.

## ideia.md

```md
# O porteiro e as duas metades
- O **Nginx** fica na frente, como **proxy reverso**: termina o **TLS** (Transport Layer Security, Segurança da Camada de Transporte) e repassa ao Spring.
- Para o Tomcat, quem conectou foi o Nginx (10.0.0.5), em `http`.
- O **IP** (Internet Protocol, Protocolo de Internet) do cliente, o `https` e o domínio só chegam em `X-Forwarded-For`, `-Proto` e `-Host`.
- Metade 1: o Nginx manda (`proxy_set_header ... $scheme`).
- Metade 2: o Spring confia (`server.forward-headers-strategy=native`).
```

```notes
2 = "Proxy reverso trabalha para o servidor. O comum (forward) trabalha para o cliente."
4 = "O `$proxy_add_x_forwarded_for` só acrescenta ao **final** da lista o IP de quem conectou. O começo vem do cliente, que pode mandar o cabeçalho já preenchido."
6 = "Fora das nuvens que o Boot detecta, o padrão é NONE. A versão padronizada é o `Forwarded`, da RFC (Request for Comments, Pedido de Comentários) 7239."
```

```panel
kind = "table"
title = "O que o Spring vê"
header = ["Pergunta", "Sem as duas metades", "Com as duas"]
rows = [
  ["`getRemoteAddr()`", "10.0.0.5", "200.150.10.7"],
  ["`getScheme()`", "http", "https"],
  ["link montado pelo Spring", "http://10.0.1.11:8080/...", "https://api.loja.com.br/..."],
]
```

```panel
kind = "list"
title = "Em quem confiar"
items = [
  "O RemoteIpValve do Tomcat só aceita X-Forwarded-* de conexões vindas de IPs em `internal-proxies`. Liste só os seus proxies.",
  "Ele lê o X-Forwarded-For da direita para a esquerda e para no primeiro IP que não é de confiança.",
]
```

## incidente-login.log

{{quiz:c1-incident-1}}

## armadilha.java

{{quiz:c1-trap-1}}

# 502, 504, 499: quem escreveu o erro

- 500 é do Spring. 502 e 504 são escritos pelo proxy, e o motivo está no error.log do Nginx.
- 502: não veio resposta válida. 504: esperei e desisti. 499 só existe no log: o cliente desistiu.
- O timeout do proxy não cancela nada no Spring. Os prazos decrescem de fora para dentro.

## ideia.md

```md
# Quem escreveu o código
- **500** vem do Spring: o stack trace está no log dele.
- **502** e **504** vêm do proxy. O motivo está no `error.log`.
- 502: não veio resposta válida. 504: o proxy esperou e desistiu.
- O timeout do proxy não cancela nada: a thread e a conexão do banco seguem presas.
- Prazos decrescem de fora para dentro: cliente, proxy, app, banco.
- Trabalho longo demais vira **job assíncrono**: responde **202** (Accepted, Aceito) e o cliente consulta o status.
```

```notes
4 = "O padrão de cada timeout do Nginx é 60 s. O `proxy_read_timeout` conta entre duas leituras, não o total."
```

```panel
kind = "table"
title = "O error.log diz o motivo"
header = ["Mensagem", "Código", "Olhe"]
rows = [
  ["`Connection refused`", "502, na hora", "processo, deploy, OOM (Out Of Memory, Sem Memória)"],
  ["`prematurely closed connection`", "502", "crash ou kill no meio"],
  ["`timed out ... while reading response header`", "504", "endpoint ou dependência lenta"],
  ["`timed out ... while connecting`", "504", "máquina ou pod sumiu"],
  ["499 no access.log, error.log vazio", "499", "o cliente desistiu"],
]
```

## MiniProxy.java

```java
import com.sun.net.httpserver.*;
import java.io.IOException;
import java.net.*;
import java.net.http.*;
import java.time.Duration;
import java.net.http.HttpResponse.BodyHandlers;

public class MiniProxy {
    static HttpClient http = HttpClient.newHttpClient();

    static HttpServer servir(HttpHandler h)
            throws IOException {
        var s = HttpServer.create(
            new InetSocketAddress("127.0.0.1", 0), 0);
        s.createContext("/", h);
        s.start();
        return s;
    }

    static void resp(HttpExchange ex, int st, String c)
            throws IOException {
        byte[] b = c.getBytes();
        ex.sendResponseHeaders(st, b.length);
        ex.getResponseBody().write(b);
        ex.close();
    }

    static HttpResponse<String> enviar(HttpRequest q)
            throws Exception {
        return http.send(q, BodyHandlers.ofString());
    }

    static URI url(HttpServer s, String caminho) {
        return URI.create("http://127.0.0.1:"
            + s.getAddress().getPort() + caminho);
    }

    public static void main(String[] a) throws Exception {
        var app = servir(ex -> {
            var p = ex.getRequestURI().toString();
            var h = ex.getRequestHeaders();
            var ip = h.getFirst("X-Forwarded-For");
            var pr = h.getFirst("X-Forwarded-Proto");
            if (p.equals("/lento")) dormir(3000);
            resp(ex, 200,
                "app viu IP=" + ip + " proto=" + pr);
        });
        var proxy = servir(ex -> {
            var p = ex.getRequestURI().toString();
            var req = HttpRequest.newBuilder(url(app, p))
                .timeout(Duration.ofSeconds(1))
                .header("X-Forwarded-For", "200.150.10.7")
                .header("X-Forwarded-Proto", "https")
                .build();
            try {
                var r = enviar(req);
                resp(ex, r.statusCode(), r.body());
            } catch (HttpTimeoutException e) {
                resp(ex, 504, "Gateway Timeout");
            } catch (Exception e) {
                resp(ex, 502, "Bad Gateway: "
                    + e.getClass().getSimpleName());
            }
        });
        chamar(proxy, "/pedidos");
        chamar(proxy, "/lento");
        app.stop(0); // deploy, OOM, crash
        chamar(proxy, "/pedidos");
        proxy.stop(0);
    }

    static void chamar(HttpServer s, String c)
            throws Exception {
        var q = HttpRequest.newBuilder(url(s, c)).build();
        var r = enviar(q);
        System.out.println(c + " → "
            + r.statusCode() + " | " + r.body());
    }

    static void dormir(long ms) {
        try { Thread.sleep(ms); } catch (Exception e) {}
    }
}
```

```output
/pedidos → 200 | app viu IP=200.150.10.7 proto=https
/lento → 504 | Gateway Timeout
/pedidos → 502 | Bad Gateway: ConnectException
```

```notes
51 = "Papel do proxy_read_timeout: 1 s sem resposta e desiste."
58 = "Esperou e desistiu: 504. A app segue dormindo os 3 s."
60 = "Recusou ou caiu: 502."
67 = "Deploy, OOM, crash: ninguém escuta, e o refused vira 502."
```

## incidente-relatorio.log

{{quiz:c2-incident-1}}

# Rodízio cego ou olhar a fila

- L4 escolhe a instância quando a conexão abre e só copia bytes. L7 lê cada requisição, e por isso decifra o TLS.
- Round robin não olha a carga: a instância lenta recebe a mesma fatia e a fila cresce. Least connections manda para quem tem menos em andamento.
- A média engana: olho o p99 (o tempo que 99% das requisições não passam) por instância.
- max_fails tira instância que falha, não a lenta.

## ideia.md

```md
# O fiscal de caixa
- O fiscal manda cada cliente ao próximo caixa, em rodízio. Se o caixa 3 é lento, a fila dele cresce.
- **L4** (Layer 4, Camada 4) escolhe a instância quando a conexão **TCP** (Transmission Control Protocol, Protocolo de Controle de Transmissão) abre e só copia bytes.
- **L7** (Layer 7, Camada 7) lê cada requisição: rota por caminho, retry, 502 e 504. Por isso decifra o TLS.
- **Round robin**: rodízio. **Least connections**: quem tem menos em andamento. **Hash**: o mesmo cliente na mesma instância.
- `max_fails=3`: 3 erros ou timeouts em 10 s tiram a instância da roda por 10 s. Resposta lenta dentro do prazo não é falha.
```

```notes
5 = "Hash prende o cliente: bom para cache local, ruim para equilíbrio. \"Em andamento\" é atendendo mais a fila."
```

```panel
kind = "bars"
title = "p99 da app-3, 5x mais lenta, carga 70%"
caption = "Capacidade da app-3: 16 req/s. Um terço do tráfego: 41 req/s."
unit = "ms"
items = [
  { label = "round robin", value = 97642.0, color = "erro", text = "97.642 ms" },
  { label = "least connections", value = 1243.0, color = "ok", text = "1.243 ms" },
]
```

## Balanceador.java

```java
import java.util.*;

public class Balanceador {
    // ticks para atender: a app-3 é 5x mais lenta
    static final int[] DURACAO = {1, 1, 5};

    public static void main(String[] args) {
        rodar("round robin   ", false);
        rodar("menos conexões", true);
    }

    static void rodar(String nome, boolean menos) {
        int[] livreEm = new int[3], qtd = new int[3];
        int[] pior = new int[3];
        List<List<Integer>> fins = List.of(
            new ArrayList<>(), new ArrayList<>(),
            new ArrayList<>());
        for (int t = 0; t < 60; t++) { // 1 pedido/tick
            int alvo = t % 3;          // a vez de cada um
            if (menos) for (int i = 0; i < 3; i++)
                if (ativas(fins.get(i), t)
                    < ativas(fins.get(alvo), t)) alvo = i;
            int fim = Math.max(t, livreEm[alvo])
                + DURACAO[alvo];
            livreEm[alvo] = fim;
            fins.get(alvo).add(fim);
            qtd[alvo]++;
            pior[alvo] = Math.max(pior[alvo], fim - t);
        }
        System.out.println(nome + "  pedidos "
            + Arrays.toString(qtd) + "  pior espera "
            + Arrays.toString(pior) + " ticks");
    }

    static long ativas(List<Integer> fins, int t) {
        return fins.stream().filter(f -> f > t).count();
    }
}
```

```output
round robin     pedidos [20, 20, 20]  pior espera [1, 1, 43] ticks
menos conexões  pedidos [30, 20, 10]  pior espera [1, 1, 5] ticks
```

```notes
19 = "Round robin: a vez de cada um, sem olhar a carga."
20 = "Least connections: troca para quem tem menos pedidos em andamento."
28 = "A pior espera da app-3 explode no rodízio: por isso se olha o p99, não a média."
```

## upstream.conf

{{quiz:c3-trap-1}}

# Sair da roda sem derrubar ninguém

- O balanceador percebe a saída de dois jeitos: passivo (erros no tráfego real) ou ativo (chama um endpoint).
- Readiness: "posso receber tráfego?". Liveness: "estou travado, me reinicie?". Liveness nunca depende do banco.
- Deploy sem erro: sair da roda, drenar o que está em andamento, só então parar.

## ideia.md

```md
# Sair, drenar, parar
- **Passivo**: o balanceador conta falhas do tráfego real (`max_fails`). **Ativo**: chama um endpoint (no Nginx, só na versão comercial).
- **Readiness**: "posso receber tráfego?". **Liveness**: "estou travado, me reinicie?".
- Liveness nunca depende do banco: uma queda reinicia todos os pods juntos.
- Deploy: sair da roda, drenar o que está em andamento, parar.
```

```notes
3 = "O Spring Boot já monta o liveness sem indicadores externos. As probes ligam sozinhas no Kubernetes."
```

```panel
kind = "flow"
title = "A ordem do deploy"
steps = [
  "readiness falha / preStop sleep 10",
  "balanceador tira da roda",
  "SIGTERM (sinal de término): graceful termina o que está em curso",
  "processo para",
]
```

```panel
kind = "list"
title = "O essencial do YAML (YAML Não É Linguagem de Marcação)"
caption = "A corrida exata entre endpoints e SIGTERM está em Kubernetes além do básico."
items = [
  "`server.shutdown: graceful` (padrão desde o Boot 3.4)",
  "`spring.lifecycle.timeout-per-shutdown-phase: 20s`",
  "`readinessProbe` em `/actuator/health/readiness`",
  "`livenessProbe` em `/actuator/health/liveness`",
  "`terminationGracePeriodSeconds: 40`",
]
```

## incidente-deploy.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- L4 não escreve X-Forwarded-For: o IP do cliente volta pelo PROXY protocol, ligado nos dois lados.
- gRPC sobre HTTP/2 num L4 prende cada cliente a um pod. Hash consistente move só os vizinhos quando N muda.
- Retries multiplicam entre camadas: 3 × 3 × 3 = 27.

## incidente-grpc.log

{{quiz:c5-incident-1}}

## ip-e-tls.md

```md
# O IP e o TLS com um L4 na frente
- L4 não escreve `X-Forwarded-For`. O IP volta pelo **PROXY protocol**: um cabeçalho no início da conexão.
- **Passthrough** lê só o **SNI** (Server Name Indication, Indicação do Nome do Servidor) e perde tudo de L7.
- **Recriptografar** mantém o L7, mas `proxy_ssl_verify` e `proxy_ssl_server_name` vêm desligados.
```

```notes
2 = "v1 é texto: `PROXY TCP4 200.150.10.7 10.0.0.5 51234 443`. Ligar só no Nginx derruba até o health check."
4 = "Sem os dois, o Nginx aceita qualquer certificado. Para mTLS (mutual TLS, TLS mútuo), use `proxy_ssl_certificate`."
```

```panel
kind = "table"
title = "TLS até a aplicação"
header = ["Modelo", "O que se perde"]
rows = [
  ["Passthrough", "rota por caminho, rate limit por URL, log da requisição"],
  ["Recriptografar", "nada de L7, mas exige verificar o certificado"],
]
```

## HashAnel.java

```java
import java.util.*;

public class HashAnel {
    static long hash(String s) {
        long h = 0xcbf29ce484222325L; // FNV-1a
        for (char c : s.toCharArray()) {
            h ^= c;
            h *= 0x100000001b3L;
        }
        h ^= h >>> 33; // mistura os bits
        h *= 0xff51afd7ed558ccdL;
        return h ^ (h >>> 33);
    }

    static TreeMap<Long, Integer> montar(int n) {
        var anel = new TreeMap<Long, Integer>();
        for (int s = 0; s < n; s++)
            for (int v = 0; v < 100; v++) // virtuais
                anel.put(hash("srv" + s + "#" + v), s);
        return anel;
    }

    static int dono(TreeMap<Long, Integer> a, String k) {
        var e = a.ceilingEntry(hash(k));
        if (e == null) e = a.firstEntry(); // fecha o anel
        return e.getValue();
    }

    public static void main(String[] args) {
        var com3 = montar(3);
        var com4 = montar(4);
        int simples = 0, consistente = 0;
        for (int i = 0; i < 10_000; i++) {
            String k = "tenant-" + i;
            if (Math.floorMod(hash(k), 3)
                != Math.floorMod(hash(k), 4)) simples++;
            if (dono(com3, k) != dono(com4, k))
                consistente++;
        }
        System.out.println("hash % N: " + simples / 100
            + "% das chaves mudaram");
        System.out.println("anel: " + consistente / 100
            + "% mudaram");
    }
}
```

```output
hash % N: 74% das chaves mudaram
anel: 24% mudaram
```

```notes
18 = "Esse anel é o ketama do `hash $tenant consistent` do Nginx. O Maglev, do Envoy, espalha mais uniforme."
35 = "Com `hash % N`, passar de 3 para 4 servidores remapeia quase tudo: o deploy zera os caches."
37 = "No anel, só os vizinhos do novo servidor mudam. Um tenant gigante ainda sobrecarrega a instância dele: bounded load transborda."
```

```panel
kind = "list"
title = "Afinidade e retry"
items = [
  "**Sticky session**: um cookie diz a instância. Serve para sessão guardada na memória, custa equilíbrio e perde a sessão se a instância morre.",
  "Retry em várias camadas multiplica: cliente, Nginx e serviço com 3 tentativas cada viram até 27 chamadas, justo com o sistema fraco.",
  "Espera exponencial com variação aleatória (**backoff com jitter**) evita que as tentativas cheguem todas juntas.",
]
```
