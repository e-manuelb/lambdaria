+++
title = "Spring Modulith"
npc = "Horteloa Filomena Canteiro"
hello = [
  "No inverno a horta dorme, e é quando eu conserto as cercas.",
  "Cada canteiro tem o seu portão. Quem pula a cerca do vizinho pisa nas mudas.",
]
after = "Canteiro cercado na geada é canteiro fácil de mudar na primavera."

[techniques.front-door-only]
name = "Só pela porta da frente"
desc = "De fora do módulo, use só o pacote base ou uma @NamedInterface; o verify() acusa quem usa um subpacote interno, mesmo com classe public."

[techniques.event-between-modules]
name = "Evento no lugar da chamada"
desc = "O módulo publica um evento de domínio e não sabe quem escuta: a seta do grafo inverte e o ciclo entre módulos some."

[techniques.publication-registry]
name = "Registro de publicação"
desc = "Resolve o que o AFTER_COMMIT perde quando o processo cai: o Modulith grava uma linha por listener na transação do pedido, e a que ficou pendente é reenviada."
+++

# Pacote com porta da frente

- Módulo é cada subpacote direto do pacote da aplicação. O pacote base é a API, e todo subpacote é interno, mesmo com classe public.
- Quem protege é o verify() num teste do CI: sem tipo interno de outro módulo, sem ciclo, só os alvos de allowedDependencies.
- Injetar, devolver o tipo ou escutar o evento também cria seta no grafo.

## ideia.md

```md
# Pacote com porta da frente
- **Módulo**: cada subpacote direto do pacote da `@SpringBootApplication`.
- O pacote base é a **API** (Application Programming Interface, Interface de Programação de Aplicações). Todo subpacote é interno, mesmo com classe `public`.
- O Java sozinho não protege. O `ApplicationModules.verify()`, num teste do **CI** (Continuous Integration, Integração Contínua), quebra o build.
- Três regras: nenhum tipo interno de outro módulo, nenhum ciclo, só os alvos de `allowedDependencies`.
- Dependência não é só chamada: injetar, receber ou devolver o tipo e escutar o evento também contam.
- `@NamedInterface` abre uma porta lateral oficial, como `estoque :: reserva`.
```

```notes
3 = "`public` é para o próprio módulo usar. Quem diz quem mais pode é o Modulith."
```

```panel
kind = "table"
title = "Quem é quem"
header = ["Pacote", "Papel"]
rows = [
  ["`com.loja.pedidos`", "API do módulo"],
  ["`pedidos.internal`", "interno"],
  ["`estoque.reserva` com `@NamedInterface`", "porta lateral"],
  ["`com.loja.util`", "vira módulo também"],
]
```

## VerificaModulos.java

```java
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;

public class VerificaModulos {
    // aplicação em com.loja; sem @NamedInterface
    record Uso(String de, String para) {}

    static String[] partes(String classe) {
        return classe.replace("com.loja.", "")
            .split("\\.");
    }

    public static void main(String[] args) {
        List<Uso> usos = List.of(
            new Uso("pedidos.PedidoService",
                "pagamentos.PagamentoApi"),
            new Uso("pedidos.PedidoService",
                "estoque.internal.ItemRepo"),
            new Uso("estoque.internal.Baixa",
                "pedidos.PedidoService"));

        Set<String> setas = new LinkedHashSet<>();
        for (Uso u : usos) {
            String de = partes(u.de())[0];
            String[] alvo = partes(u.para());
            setas.add(de + " -> " + alvo[0]);
            if (alvo.length > 2) // subpacote
                System.out.println("violação: " + de
                    + " usa interno " + u.para());
            if (setas.contains(alvo[0] + " -> " + de))
                System.out.println("ciclo: " + de
                    + " <-> " + alvo[0]);
        }
        System.out.println("setas: " + setas);
    }
}
```

```output
violação: pedidos usa interno estoque.internal.ItemRepo
ciclo: estoque <-> pedidos
setas: [pedidos -> pagamentos, pedidos -> estoque, estoque -> pedidos]
```

```notes
28 = "Subpacote é interno, não importa o modificador."
31 = "Ciclo: nenhum dos dois pode ser testado ou extraído sozinho."
```

## incidente-ci.log

{{quiz:c1-incident-1}}

# Evento no lugar da chamada

- Chamar estoque e e-mail direto amarra o pedido a todo mundo. Com publishEvent, a seta inverte: o estoque depende do tipo do evento.
- @ApplicationModuleListener roda depois do commit, em outra thread, numa transação própria (REQUIRES_NEW).
- Listener transacional só recebe evento publicado dentro de uma transação. Fora dela, o evento some sem erro.

## ideia.md

```md
# Avisar em vez de chamar
- Chamar `estoque.baixar()` e `email.confirmar()` faz pedidos conhecer todo mundo e põe o e-mail na transação: se ele falha, fechar o pedido falha.
- Com `publishEvent(new PedidoFechado(...))`, pedidos não sabe quem escuta. A seta inverte: estoque depende do tipo do evento.
- `@ApplicationModuleListener` é `@Async` + `@Transactional(REQUIRES_NEW)` + `@TransactionalEventListener`. De dentro para fora: depois do commit, em outra thread, na própria transação.
- Se o listener falha, o pedido continua fechado.
- O listener transacional espera o commit de quem publicou. Publicado sem transação aberta, não há commit a esperar: o evento é descartado, sem erro nenhum.
```

```notes
3 = "Pedidos só conhece o tipo PedidoFechado. Quem escuta é problema do estoque."
4 = "No AFTER_COMMIT a transação de quem publicou já terminou. Desde o Framework 6.1, com REQUIRED o Spring nem sobe. Por isso o Modulith usa REQUIRES_NEW."
```

```panel
kind = "flow"
title = "Fechar um pedido"
steps = [
  "`fechar()` abre a transação",
  "`publishEvent`",
  "`COMMIT`",
  "Listener em outra thread",
  "O e-mail falha",
]
```

```panel
kind = "table"
title = "Preciso de..."
header = ["Preciso de", "Faço"]
rows = [
  ["dado do pedido", "levo no evento"],
  ["resposta na hora", "`@NamedInterface`"],
  ["os dois o tempo todo", "é um módulo só"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-lote.log

{{quiz:c2-incident-1}}

# O livro de protocolo do evento

- O registro grava, na transação do pedido, uma linha por listener. Ela só conclui depois do sucesso: é um outbox embutido.
- A garantia é pelo menos uma vez. Nada se perde, mas nada reenvia sozinho, e o reenvio pode repetir: o listener é idempotente.
- Republicar na subida com várias réplicas duplica entregas. A tabela cresce para sempre sem completion-mode.

## ideia.md

```md
# O livro de protocolo
- O registro de publicação de eventos grava, na mesma transação do pedido, uma linha em `event_publication` por listener transacional.
- A linha só é concluída depois que o listener tem sucesso. Se o processo cai ou o listener falha, ela fica incompleta.
- A garantia é **at-least-once** (pelo menos uma vez): o reenvio pode repetir um listener que já fez parte do trabalho. O listener é idempotente.
- Nada reenvia sozinho: o reenvio sai de um job agendado.
- Concluída, a linha fica na tabela, só com `completion_date` preenchida. O `completion-mode` (`delete` ou `archive`) é o que a tira dali.
```

```notes
1 = "Lembra o outbox do Arquipélago: aqui o Modulith grava e reenvia por você, sem relay próprio."
3 = "No Boot 3 (Modulith 1.4) não há coluna status: incompleta é `completion_date` nula."
5 = "Há também o `republish-outstanding-events-on-restart`: cada instância, ao subir, reenvia as incompletas, sem saber o que as outras ainda processam."
```

```panel
kind = "table"
title = "Colunas que importam"
header = ["Coluna", "Guarda"]
rows = [
  ["`listener_id`", "qual listener deve receber"],
  ["`serialized_event`", "o evento"],
  ["`completion_date`", "quando concluiu"],
  ["`status`", "PUBLISHED, PROCESSING, COMPLETED, FAILED, RESUBMITTED"],
  ["`completion_attempts`", "quantas vezes tentou"],
]
```

## Registro.java

```java
import java.util.*;

public class Registro {
    static class Linha {
        final String pedido, listener;
        String status = "PUBLISHED";
        int tentativas;
        Linha(String pedido, String listener) {
            this.pedido = pedido;
            this.listener = listener;
        }
    }

    static List<Linha> tabela = new ArrayList<>();
    static boolean emailFora = true;

    static void executa(Linha l) {
        l.tentativas++;
        try {
            if (l.listener.equals("email") && emailFora)
                throw new IllegalStateException("SMTP");
            l.status = "COMPLETED";
        } catch (RuntimeException e) {
            l.status = "FAILED"; // a linha fica
        }
    }

    static void fechar(String pedido, boolean cai) {
        // mesma transação: pedido e linhas, ou nada
        var linhas = List.of(
            new Linha(pedido, "estoque"),
            new Linha(pedido, "email"));
        tabela.addAll(linhas);
        System.out.println("COMMIT " + pedido);
        if (cai) {
            System.out.println("processo caiu");
            return;
        }
        linhas.forEach(Registro::executa);
    }

    static void mostra() {
        for (var l : tabela)
            System.out.printf("%s %-7s %-9s tent=%d%n",
                l.pedido, l.listener, l.status,
                l.tentativas);
    }

    public static void main(String[] args) {
        fechar("P-2", false); // o e-mail falha
        fechar("P-3", true); // cai após o commit
        mostra();
        System.out.println("-- SMTP volta, reenvio --");
        emailFora = false;
        for (var l : tabela) {
            if (l.status.equals("COMPLETED")) continue;
            executa(l);
        }
        mostra();
    }
}
```

```output
COMMIT P-2
COMMIT P-3
processo caiu
P-2 estoque COMPLETED tent=1
P-2 email   FAILED    tent=1
P-3 estoque PUBLISHED tent=0
P-3 email   PUBLISHED tent=0
-- SMTP volta, reenvio --
P-2 estoque COMPLETED tent=1
P-2 email   COMPLETED tent=2
P-3 estoque COMPLETED tent=1
P-3 email   COMPLETED tent=1
```

```notes
24 = "A linha fica. Ninguém tenta de novo até o job."
33 = "Mesma transação: ou ficam o pedido e as linhas, ou nada."
```

## incidente-deploy.log

{{quiz:c3-incident-1}}

# Provar a fronteira e saber quando extrair

- Microsserviço compra deploy independente de times e cobra rede, falha parcial e consistência eventual. Com um ou dois times, comece modular.
- @ApplicationModuleTest sobe só o módulo. Muitos @MockitoBean são sinal de acoplamento: troque por evento.
- Extrair é mecânico se o módulo já é isolado. Dados são a parte difícil. Ciclo no verify() é sinal para não extrair.

## ideia.md

```md
# Começar modular
- Microsserviço compra deploy independente. Cobra rede, falha parcial, consistência eventual e operação por serviço.
- Com um ou dois times e o domínio mudando, comece com monólito modular.
- A melhor régua de fronteira é o contexto delimitado do **DDD** (Domain-Driven Design, Design Orientado a Domínio). Ela só aparece depois de meses de produto.
- Fronteira errada aqui é mover um pacote. Entre serviços, é migrar dados.
- `@ApplicationModuleTest` testa um módulo. O modo padrão, `STANDALONE`, sobe só ele; `DIRECT_DEPENDENCIES` e `ALL_DEPENDENCIES` sobem os vizinhos.
- Bean de outro módulo vira `@MockitoBean`. Muitos mocks são sinal de acoplamento: troque a chamada por evento.
```

```panel
kind = "flow"
title = "Extrair um módulo"
caption = "A migração de dados é a parte que você planeja à parte."
steps = [
  "Isolar: verify() verde, tabelas próprias",
  "Externalizar os eventos que ele consome",
  "Trocar a `@NamedInterface` por um cliente **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto)",
  "Rodar os dois e cortar",
]
```

```panel
kind = "table"
title = "Sinais"
header = ["Sinal", "O que fazer"]
rows = [
  ["dois times brigam pelo release", "candidato a extração"],
  ["um módulo escala 10 vezes", "meça antes: talvez réplica de leitura ou cache"],
  ["ciclo no verify()", "não extraia"],
]
```

## incidente-teste.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Adotar em monólito antigo: detectViolations() com baseline versionada, e o CI falha só na violação nova.
- @Externalized manda o evento ao Kafka. É at-least-once até o broker, e o consumidor deduplica pelo id do evento.
- Publique um contrato versionado, não o record interno. Linha presa em PROCESSING só vira FAILED com staleness.

## incidente-kafka.log

{{quiz:c5-incident-1}}

## adocao.md

```md
# Adotar em monólito antigo
- `detectViolations()` no lugar de `verify()`, com uma baseline versionada. O CI falha só na violação nova: o número só desce.
- Módulo sem forma começa como `Type.OPEN` e fecha um a um. Nunca para calar ciclo.
- `detection-strategy=explicitly-annotated` quando `util` e `config` não são módulos.
- `staleness.processing` marca FAILED o que ficou preso em PROCESSING.
```

```notes
1 = "Desligar o teste até arrumar é desligar para sempre."
```
