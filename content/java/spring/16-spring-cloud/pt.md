+++
title = "Spring Cloud"
npc = "Moleiro Evaristo Cata-Vento"
hello = [
  "Meu cata-vento diz de onde sopra o vento. Mas o vale ganhou uma torre nova.",
  "Ela já sabe onde está cada moinho. Duas torres só confundem os carroceiros.",
]
after = "Guarde o que a torre não faz, e aposente o resto. O vento agradece."

[techniques.cluster-service]
name = "Service no lugar do Eureka"
desc = "No Kubernetes, chame o nome DNS do Service: o kube-proxy só manda para pods prontos, sem lista velha no cliente."

[techniques.records-do-not-refresh]
name = "Record não recarrega"
desc = "@ConfigurationProperties com binding por construtor, como record, não é religado no refresh; use uma classe com setters, ou @Value num bean @RefreshScope."

[techniques.boot-release-train]
name = "Train casado com o Boot"
desc = "Escolha o release train do Spring Cloud pela versão do Boot (Boot 4.1: 2025.1.x a partir do 2025.1.2) e importe o BOM."
+++

# Quem sabe onde está o serviço

- No Eureka, cada cliente guarda a lista. No Kubernetes, só resolve o nome do Service e o nó encaminha.
- Instância que morre por OOM: de 150 a 335 s no Eureka, uns 2 s no Service.
- Dentro do cluster, o Eureka duplica a descoberta. Só vale com serviços fora dele ou legado em migração.

## ideia.md

```md
# Nome lógico × nome de verdade
- Eureka: `http://pagamentos` é um nome que só o Spring entende. O RestClient de um builder `@LoadBalanced` troca o nome pelo **IP** (Internet Protocol, Protocolo de Internet) de uma instância, em round robin.
- Kubernetes: `http://pagamentos:8080` é **DNS** (Domain Name System, Sistema de Nomes de Domínio) de verdade, com um RestClient comum.
- A lista mora em cada cliente, renovada por três caches. No Service, não mora em ninguém: as regras estão no nó.
Lista telefônica impressa × número único da central.
Se a instância morre por **OOM** (Out Of Memory, Falta de Memória), o Eureka demora minutos para esquecê-la. O Service, uns 2 s.
```

```notes
4 = "Heartbeat de 30 s e lease de 90 s. O kube-proxy só usa os pods marcados como prontos."
```

```panel
kind = "table"
title = "Quem faz o quê"
header = ["Peça", "O que faz", "No Kubernetes"]
rows = [
  ["Gateway", "porta de entrada", "Gateway API ou Ingress"],
  ["Config + Bus", "configuração central", "ConfigMap e Secret"],
  ["Eureka, Consul", "registro de instâncias", "Service, EndpointSlice, DNS"],
  ["LoadBalancer", "escolhe a instância", "kube-proxy ou mesh"],
]
```

## QuemAindaChama.java

```java
public class QuemAindaChama {
    // padrões do Eureka e do LoadBalancer (s)
    static final int HEARTBEAT = 30, LEASE = 90;
    static final int REMOCAO = 60;
    static final int CACHES = 30 + 30 + 35;
    // readiness probe padrão do Kubernetes (s)
    static final int PERIODO = 10, FALHAS = 3;
    static final int TIMEOUT = 1;
    static final int PROPAGA = 2; // ilustrativo

    static void linha(String caso, int a, int b) {
        System.out.printf("  %-15s %3d a %3d s%n",
            caso, a, b);
    }

    public static void main(String[] args) {
        System.out.println("Eureka + LoadBalancer:");
        linha("desliga direito", 0, CACHES);
        linha("morre (OOM)", 2 * LEASE - HEARTBEAT,
              2 * LEASE + REMOCAO + CACHES);
        System.out.println("  travada         "
            + "segue UP: heartbeat não para");
        System.out.println("Kubernetes Service:");
        linha("morre (OOM)", 0, PROPAGA);
        int m = TIMEOUT + (FALHAS - 1) * PERIODO;
        linha("travada", m, m + PERIODO + PROPAGA);
    }
}
```

```output
Eureka + LoadBalancer:
  desliga direito   0 a  95 s
  morre (OOM)     150 a 335 s
  travada         segue UP: heartbeat não para
Kubernetes Service:
  morre (OOM)       0 a   2 s
  travada          21 a  33 s
```

```notes
5 = "Cache do servidor (30 s), busca do cliente (30 s) e LoadBalancer (35 s): 95 s mostrando quem já saiu."
19 = "O lease vence 2 × 90 s depois do último heartbeat. A remoção só roda a cada 60 s."
```

```panel
kind = "flow"
title = "Uma chamada no Eureka"
steps = [
  "Pedidos chama `http://pagamentos`",
  "O LoadBalancer olha a lista em cache",
  "O DiscoveryClient tem a cópia do registro",
  "Round robin escolhe `pagamentos-2`",
  "A conexão vai direto ao IP, sem proxy",
]
```

## incidente-deploy.log

{{quiz:c1-incident-1}}

# Vivo não é saudável

- O heartbeat sai de outra thread: instância travada segue UP no Eureka. A readiness probe a tira em 21 a 33 s.
- Até lá, o timeout e o circuit breaker do cliente limitam o estrago. Só o aplicativo sabe o que é idempotente.
- O kube-proxy escolhe o pod por conexão. Com HTTP/2 e gRPC, poucas conexões longas concentram a carga.

## incidente-travada.log

{{quiz:c2-incident-1}}

## ideia.md

```md
# O que a infraestrutura faz, e o que fica no app
- A readiness probe bate no servidor **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto) e tira o pod em 21 a 33 s.
- Timeout, retry com critério e circuit breaker ficam no aplicativo: só ele sabe o que é idempotente e qual é o plano B.
- O kube-proxy escolhe o pod por **conexão**. O LoadBalancer do cliente e o mesh escolhem por **requisição**.
- Com keep-alive, HTTP/2 ou **gRPC** (gRPC Remote Procedure Calls, Chamadas de Procedimento Remoto do gRPC), as próximas chamadas vão ao mesmo pod.
```

```notes
3 = "No Spring: `circuitBreakerFactory.create(\"pagamentos\").run(chamada, erro -> planoB)`. Os estados do breaker estão na Usina."
```

```panel
kind = "flow"
title = "Uma chamada no Kubernetes"
steps = [
  "Pedidos chama `http://pagamentos:8080`",
  "O DNS do cluster resolve o Service",
  "A conexão sai para o ClusterIP",
  "O kube-proxy troca o destino por um pod pronto",
  "O pacote chega a `pagamentos-2`",
]
```

## PorConexao.java

```java
import java.util.Arrays;
import java.util.Random;

public class PorConexao {
    static final int PODS = 6, CLIENTES = 3;
    static final int CHAMADAS = 300; // por cliente

    static int[] porConexao(Random sorteio) {
        var pod = new int[PODS];
        for (int c = 0; c < CLIENTES; c++) {
            // o kube-proxy decide aqui, uma vez
            int escolhido = sorteio.nextInt(PODS);
            pod[escolhido] += CHAMADAS;
        }
        return pod;
    }

    static int[] porRequisicao() {
        var pod = new int[PODS];
        for (int i = 0; i < CLIENTES * CHAMADAS; i++)
            pod[i % PODS]++;
        return pod;
    }

    public static void main(String[] args) {
        System.out.println("por conexão:    " + Arrays
            .toString(porConexao(new Random(3))));
        System.out.println("por requisição: " + Arrays
            .toString(porRequisicao()));
    }
}
```

```output
por conexão:    [300, 0, 600, 0, 0, 0]
por requisição: [150, 150, 150, 150, 150, 150]
```

```notes
12 = "Cada cliente sorteia um pod uma vez, ao abrir a conexão. As 300 chamadas dele vão todas para lá."
26 = "Dois clientes caíram no 3º pod: 600 chamadas nele, 300 no 1º e nenhuma em quatro. É o gRPC com um pod sobrecarregado."
```

# Configuração que muda sem reiniciar

- O cliente lê a configuração na subida. Mudar no Git não muda nada: o refresh recarrega o Environment e recria os beans @RefreshScope.
- Record com @ConfigurationProperties não é religado, e @RefreshScope no bean que o recebe não adianta.
- No Kubernetes, ConfigMap e Secret com rollout é mais previsível. Config Server vale com histórico em Git compartilhado.

## ideia.md

```md
# Ler na subida, refrescar depois
- O **Config Server** (`@EnableConfigServer`) serve o Git por aplicação e perfil.
- O cliente lê na subida: `spring.config.import=optional:configserver:...`. Sem `optional:`, não sobe com o servidor fora.
- Mudar no Git não muda nada. `POST /actuator/refresh` recarrega o Environment, religa os `@ConfigurationProperties` mutáveis e descarta os beans `@RefreshScope`.
- O **Bus** leva isso a todas as instâncias por RabbitMQ ou Kafka: `/actuator/busrefresh`.
- No Kubernetes, o comum é **ConfigMap** e Secret. Valor novo pede um **rollout**: os pods sobem de novo já com ele, mais previsível que refresh a quente. O Config Server vale pelo histórico em Git, compartilhado com quem roda fora do cluster.
Mural de avisos: ninguém relê sozinho. Alguém avisa uma sala, ou toca o alto-falante.
```

```notes
4 = "`@RefreshScope` é um proxy preguiçoso: o objeto real é jogado fora e montado de novo na próxima chamada. O HikariDataSource nunca é recarregado."
```

```panel
kind = "flow"
title = "Do commit ao bean novo"
steps = [
  "Commit no Git",
  "`POST /actuator/busrefresh`",
  "Evento no RabbitMQ ou Kafka",
  "Refresh em cada instância",
  "Bean recriado no próximo uso",
]
```

## RefreshScope.java

```java
import java.math.BigDecimal;
import java.util.*;
import java.util.function.Supplier;

public class RefreshScope {
    record Limite(BigDecimal maximo) {}
    static Map<String, String> env = new HashMap<>();

    static BigDecimal lido() {
        return new BigDecimal(env.get("loja.limite"));
    }

    // @RefreshScope: guarda a receita, não o objeto
    static class Escopo<T> {
        final Supplier<T> receita;
        T alvo;
        Escopo(Supplier<T> receita) {
            this.receita = receita;
        }
        T get() {
            if (alvo == null) alvo = receita.get();
            return alvo;
        }
        void refresh() { alvo = null; }
    }

    public static void main(String[] args) {
        env.put("loja.limite", "1000");
        var singleton = new Limite(lido()); // na subida
        var comum = singleton;
        var comValue = new Escopo<>(() -> lido());
        var comRecord = new Escopo<>(() -> singleton);
        System.out.println("antes: " + comum.maximo()
            + " / " + comValue.get()
            + " / " + comRecord.get().maximo());

        env.put("loja.limite", "5000");
        comValue.refresh();
        comRecord.refresh();
        System.out.println("depois: " + comum.maximo()
            + " / " + comValue.get()
            + " / " + comRecord.get().maximo());
    }
}
```

```output
antes: 1000 / 1000 / 1000
depois: 1000 / 5000 / 1000
```

```notes
6 = "Record é imutável: o `@ConfigurationProperties` o liga pelo construtor, uma vez. O refresh só religa classes com setters."
24 = "Descarta o alvo, não recria na hora. Quem monta de novo é a próxima chamada."
31 = "O `@Value`: relê o Environment toda vez que o escopo monta o bean."
32 = "Recriado, mas com o mesmo record singleton montado na subida. Por isso segue 1000."
```

## armadilha.java

{{quiz:c3-trap-1}}

# A porta de entrada e o trem de versões

- Uma rota tem id, uri, predicados e filtros. WebFlux roda em Netty; WebMVC, em Tomcat ou Jetty, com filtros bloqueantes.
- Roteamento, TLS e limite simples cabem num controlador da Gateway API. O Gateway compensa com lógica do domínio.
- O train do Spring Cloud se escolhe pelo Boot, via BOM. Train trocado estoura na subida, não na compilação.

## ideia.md

```md
# Rota, sabor e trem
- A rota tem **predicados** (a requisição é desta rota?) e **filtros** (o que muda no caminho). `lb://` passa pelo LoadBalancer.
- **WebFlux**: Netty, reativo. **WebMVC**: Tomcat ou Jetty, filtros comuns, combina com threads virtuais.
- As rotas ficam em `spring.cloud.gateway.server.webflux.routes` ou `webmvc.routes`.
- Caminho, **TLS** (Transport Layer Security, Segurança da Camada de Transporte) e limite simples: controlador da Gateway API. Lógica do domínio, como token relay num **BFF** (Backend for Frontend, Backend para o Frontend): Gateway.
- O **BOM** (Bill of Materials, Lista de Materiais) do train fixa versões testadas juntas. Boot 4.1 usa o 2025.1.x, a partir do 2025.1.2.
```

```notes
4 = "No 5.0 as chaves antigas saíram até dos metadados: a rota é ignorada em silêncio. Corrija os avisos ainda no 2025.0."
5 = "O Ingress NGINX teve a manutenção encerrada em março de 2026. Projeto novo vai de Gateway API."
```

```panel
kind = "table"
title = "Anatomia da rota"
header = ["Peça", "Exemplo"]
rows = [
  ["uri", "`lb://pagamentos`"],
  ["predicados", "`Path=/api/pagamentos/**`"],
  ["filtros", "`StripPrefix=1`, `CircuitBreaker=pagamentos`"],
]
```

## incidente-subida.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- O lease vence 2 × 90 s depois do último heartbeat. Com a remoção e os caches, o pior caso passa de 5 minutos.
- Abaixo de 85% das renovações esperadas, o Eureka para de remover: supõe partição de rede. Numa queda de zona, as mortas ficam na lista.
- Feature flag que o produto vira não é config: o refresh relê tudo e não libera aos poucos. Para isso existe um serviço de flags.

## incidente-zona.log

{{quiz:c5-incident-1}}

## flags.md

```md
# Flag no Git não é feature flag
- O `spring-cloud-config-monitor` expõe `/monitor` para o webhook do Git. Com o Bus, o refresh chega às aplicações afetadas.
- É grosso: relê o Environment inteiro, recria todos os `@RefreshScope`, e cada virada passa por commit e revisão.
- Não há liberação gradual, como 10% dos usuários.
- Unleash, LaunchDarkly ou OpenFeature avaliam a flag por requisição.
```

```panel
kind = "list"
title = "Spring Cloud Kubernetes como ponte"
items = [
  "`spring.config.import=kubernetes:` lê ConfigMaps e Secrets pela API.",
  "Modo `POD`: o cliente escolhe o pod, por requisição. Modo `SERVICE`: devolve a escolha ao kube-proxy.",
  "A conta de serviço precisa de permissão de leitura.",
]
```

```panel
kind = "table"
title = "Gateway: WebFlux ou WebMVC"
caption = "Os dois são mantidos e leem rotas de propriedades: muda só o prefixo."
header = ["", "Server WebFlux", "Server WebMVC"]
rows = [
  ["Base", "Netty, reativo; o original", "Tomcat ou Jetty, servlet"],
  ["Filtros", "reativos", "bloqueantes, com threads virtuais"],
  ["Limite de taxa", "RequestRateLimiter com Redis", "Bucket4j"],
]
```
