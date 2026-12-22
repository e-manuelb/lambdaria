+++
title = "Padrões de projeto"
npc = "Ourives Galdino"
hello = [
  "Cada joia tem seu molde. Não derreto o anel para fazer um brinco.",
  "Encomenda nova das ilhas? Molde novo. Os antigos ficam quietos na gaveta.",
]
after = "Escolha o molde pelo que mais muda. E nada de buscar ferramenta no meio do serviço."

[techniques.class-per-case]
name = "Uma classe por caso"
desc = "Strategy: cada caso implementa a mesma interface, e caso novo é classe nova, sem editar as que já funcionam."

[techniques.sealed-operations]
name = "Sealed para operações"
desc = "Tipos fixos e operações crescendo: sealed interface com switch de padrões, e o compilador acusa o tipo esquecido."

[techniques.constructor-injection]
name = "Dependência no construtor"
desc = "Nada de getBean() do ApplicationContext ou da BeanFactory no meio do método: a dependência fica na assinatura do construtor, e bean faltando derruba a subida. (Um ObjectProvider injetado no construtor continua valendo.)"
+++

# Uma classe por caso

- Quando o mesmo if por tipo se repete em vários lugares, cada caso vira uma classe da mesma interface.
- No Spring, um @Component a mais entra na List injetada, e o que funciona não é tocado; esquecer um método vira erro de compilação.
- Com um ou dois casos estáveis, fico no if.

## ideia.md

```md
# Uma classe por caso
O `if (meio.equals("PIX"))` começou com 3 ramos. Hoje tem 12, espalhados por 5 services.
Cada meio novo edita todos os lugares: taxa, estorno, conciliação. Esquecer um compila.
O app de mapas tem um calculador por modo. A patinete entra como mais um.
**Strategy**: cada caso é uma classe da mesma interface, e o código só pergunta ao objeto.
Caso novo é classe nova, sem editar o que funciona: o **princípio aberto-fechado**.
No Spring, cada caso é um `@Component`, e o service recebe `List<Interface>` no construtor.
```

```notes
5 = "O Comparator que você passa ao sort é um Strategy de um método só."
6 = "Padrão é ferramenta, não meta: cada interface e fábrica é mais um arquivo para seguir. Só se paga quando o mesmo if já se repete em vários lugares."
```

```panel
kind = "table"
title = "Chegou o Pix parcelado"
caption = "Os 3 lugares: cobrança, estorno e conciliação."
header = ["", "if espalhado", "Strategy"]
rows = [
  ["arquivos existentes editados", "3", "0"],
  ["esqueceu um lugar", "compila; erro na conciliação das 3h", "não compila"],
]
```

## armadilha.java

{{quiz:c1-trap-1}}

## Estrategia.java

```java
import java.util.*;
import java.util.stream.Collectors;

public class Estrategia {
    interface Meio {
        String codigo();
        long taxa(long centavos);
    }
    record Pix() implements Meio {
        public String codigo() { return "PIX"; }
        public long taxa(long v) { return 0; }
    }
    record Boleto() implements Meio {
        public String codigo() { return "BOLETO"; }
        public long taxa(long v) { return 350; }
    }
    record Cartao() implements Meio {
        public String codigo() { return "CARTAO"; }
        public long taxa(long v) {
            return v * 299 / 10_000;   // 2,99%
        }
    }
    // meio novo: uma classe nova, nada mais muda
    record PixParcelado(int n) implements Meio {
        public String codigo() { return "PIX_3X"; }
        public long taxa(long v) {
            return v * 149 / 10_000 * n;   // 1,49%
        }
    }

    // escolhe o meio pelo código
    static class Pagamentos {
        final Map<String, Meio> porCodigo;
        // no Spring: List<Meio> com os @Component
        Pagamentos(List<Meio> meios) {
            porCodigo = meios.stream()
                .collect(Collectors.toMap(
                    Meio::codigo, m -> m,
                    (a, b) -> {
                        throw new IllegalStateException(
                            "código repetido: "
                            + a.codigo());
                    },
                    LinkedHashMap::new));
        }
    }

    public static void main(String[] args) {
        var p = new Pagamentos(List.of(new Pix(),
            new Boleto(), new Cartao(),
            new PixParcelado(3)));
        long pedido = 25_000;   // R$ 250,00
        for (Meio m : p.porCodigo.values()) {
            long t = m.taxa(pedido);
            System.out.printf("%-7s taxa R$ %d,%02d%n",
                m.codigo(), t / 100, t % 100);
        }
        try {
            new Pagamentos(
                List.of(new Pix(), new Pix()));
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
PIX     taxa R$ 0,00
BOLETO  taxa R$ 3,50
CARTAO  taxa R$ 7,47
PIX_3X  taxa R$ 11,16
código repetido: PIX
```

```notes
34 = "O Spring injeta todos os beans que implementam a interface; o meio novo entra só por existir."
39 = "Sem o merge, o toMap já lança IllegalStateException com chave duplicada; o merge só deixa a mensagem clara. Falha na subida, não às 3h."
```

# Escolher pelo eixo que muda

- Strategy facilita acrescentar tipos; switch sobre tipos selados facilita acrescentar operações.
- Escolho pelo eixo que mais muda.
- Sem default, tipo novo em permits quebra a compilação onde falta tratar.

## ideia.md

```md
# Dois eixos: tipos e operações
Strategy barateia **tipo novo**, mas **operação nova** edita todas as classes.
`sealed interface` + switch de padrões (Java 21) faz o inverso: operação nova é um método, num lugar só.
Tipos fixos por regulação e operação nova toda semana (relatório, imposto, exportação)? sealed.
**Escolha pelo eixo que mais muda.**
```

```panel
kind = "table"
title = "Quanto custa cada mudança"
caption = "O if-else comum não tem nenhuma das duas garantias."
header = ["Mudança", "Strategy", "sealed + switch"]
rows = [
  ["tipo novo", "1 classe nova", "todo switch muda (o compilador aponta)"],
  ["operação nova", "toda classe muda", "1 método novo"],
]
```

## Impostos.java

```java
import java.util.List;

public class Impostos {
    sealed interface Pagamento
        permits Pix, Boleto, Cartao {}
    record Pix(long v) implements Pagamento {}
    record Boleto(long v) implements Pagamento {}
    record Cartao(long v) implements Pagamento {}

    // alíquotas ilustrativas, em centavos
    static long imposto(Pagamento p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> b.v() * 2 / 100;
            case Cartao c -> c.v() * 5 / 100;
        };
    }

    // operação nova: um método, nenhum record muda
    static int diasParaCompensar(Pagamento p) {
        return switch (p) {
            case Pix x -> 0;
            case Boleto b -> 2;
            case Cartao c -> 30;
        };
    }

    public static void main(String[] args) {
        List<Pagamento> ps = List.of(new Pix(10_000),
            new Boleto(10_000), new Cartao(10_000));
        for (Pagamento p : ps)
            System.out.printf(
                "%-6s imposto %3d dias %d%n",
                p.getClass().getSimpleName(),
                imposto(p), diasParaCompensar(p));
    }
}
```

```output
Pix    imposto   0 dias 0
Boleto imposto 200 dias 2
Cartao imposto 500 dias 30
```

```notes
12 = "Sem default. Acrescente Debito em permits e o javac acusa: the switch expression does not cover all possible input values."
19 = "Com Strategy, esta operação seria um método novo na interface e em cada uma das classes."
```

```panel
kind = "list"
title = "Experimente"
items = [
  "Apague `case Cartao c -> 30;` e rode: `Impostos.java:21: error: the switch expression does not cover all possible input values`.",
  "Com `default` ou `case Pagamento p`, o tipo novo passa calado.",
]
```

# Montar e receber objetos

- Factory esconde qual classe nasce; cada @Bean é uma.
- Builder para muitos opcionais, com validação no construtor compacto, para o build() nunca devolver lixo.
- Dependência vem no construtor: getBean no meio do método é Service Locator e falha em produção, não na subida.

## ideia.md

```md
# Pedir pronto ou montar por passos
Na pizzaria você pede "uma calabresa" e a cozinha decide como: **factory**.
Na lanchonete de montar, cada passo tem nome, e o que você pula fica no padrão: **builder**.
Factory esconde qual classe nasce: `List.of`, `Duration.ofSeconds`. Tem nome e pode devolver um objeto existente ou um subtipo. Cada `@Bean` é um factory method.
Builder serve a muitos opcionais: `new Cobranca("P-1", 1990, null, null, true)` não diz nada. Você já usa `RestClient.builder()` e `ResponseEntity.status(201).body(...)`.
Com dois ou três campos obrigatórios, construtor ou static factory basta.
Dependência vem no construtor. `getBean` no meio do método é **Service Locator**.
```

```notes
5 = "Effective Java, itens 1 e 2: prefira static factory a construtor; builder quando há muitos parâmetros."
```

## Cobranca.java

```java
import java.time.LocalDate;
import java.util.Objects;

public record Cobranca(String pedido, long valor,
        String meio, LocalDate vencimento) {
    public Cobranca {   // construtor compacto
        Objects.requireNonNull(pedido, "pedido");
        Objects.requireNonNull(meio, "meio");
        if (valor <= 0) throw new
            IllegalArgumentException(
                "valor deve ser positivo");
    }

    public static Builder builder() {
        return new Builder();
    }

    public static final class Builder {
        private String pedido;
        private long valor;
        private String meio = "PIX";
        private LocalDate vencimento;
        public Builder pedido(String p) {
            pedido = p; return this;
        }
        public Builder valor(long v) {
            valor = v; return this;
        }
        public Builder meio(String m) {
            meio = m; return this;
        }
        public Builder vencimento(LocalDate d) {
            vencimento = d; return this;
        }
        public Cobranca build() {
            return new Cobranca(pedido, valor,
                meio, vencimento);
        }
    }

    public static void main(String[] args) {
        System.out.println(Cobranca.builder()
            .pedido("P-1").valor(1990).build());
        try {
            Cobranca.builder().pedido("P-2").build();
        } catch (IllegalArgumentException e) {
            System.out.println("build() recusou: "
                + e.getMessage());
        }
    }
}
```

```output
Cobranca[pedido=P-1, valor=1990, meio=PIX, vencimento=null]
build() recusou: valor deve ser positivo
```

```notes
6 = "Roda em todo new, inclusive o do build(): nenhuma Cobranca nasce inválida."
21 = "Padrão no builder: só muda quem precisa."
```

## incidente-builder.log

{{quiz:c3-incident-1}}

# Embrulhar e avisar

- Decorator acrescenta e empilha, Proxy controla acesso, Adapter troca a interface; os dois primeiros têm a mesma forma.
- Num decorator de retry, a operação precisa ser idempotente, ou cobra duas vezes.
- @EventListener roda dentro da transação; efeito externo vai num @TransactionalEventListener após o commit.

## ideia.md

```md
# Embrulhar sem mexer, avisar sem conhecer
O presente ganha caixa, papel e laço: cada camada acrescenta, e a ordem importa. O adaptador de tomada não acrescenta nada: só encaixa.
- **Decorator**: mesma interface, acrescenta e se empilha: `new BufferedReader(new FileReader(f))`.
- **Proxy**: mesma forma, mas controla o acesso: o Spring põe um na frente do bean `@Transactional`.
- **Adapter**: troca a interface. O SDK (Software Development Kit, Kit de Desenvolvimento de Software) do gateway fica atrás da sua interface `Gateway`.
- **Observer**: quem publica não conhece os ouvintes: `ApplicationEventPublisher` e `@EventListener`.
- **Template Method**: a base fixa o roteiro e você preenche um passo.
```

```notes
4 = "É o objeto que o Spring injeta no lugar do seu bean; só o que entra por ele é interceptado."
6 = "`@EventListener` roda na hora, na mesma thread e dentro da transação de quem publicou. `@TransactionalEventListener` espera a transação: por padrão, só roda depois do commit."
```

```panel
kind = "table"
title = "Onde o Spring e o Java já usam"
header = ["Padrão", "Onde"]
rows = [
  ["Strategy", "Comparator, PasswordEncoder, List de implementações injetada"],
  ["Factory", "BeanFactory, métodos @Bean, List.of"],
  ["Builder", "RestClient.builder(), ResponseEntity, HttpSecurity"],
  ["Decorator / Proxy", "proxies de @Transactional, @Async, @Cacheable; BufferedReader"],
  ["Adapter", "HandlerAdapter; InputStreamReader"],
  ["Observer", "ApplicationEventPublisher, @EventListener"],
  ["Template Method", "OncePerRequestFilter; por callback, JdbcTemplate e TransactionTemplate"],
]
```

## Embrulho.java

```java
import java.util.*;

public class Embrulho {
    interface Gateway {
        String cobrar(String pedido, long centavos);
    }

    // cobra e perde a 1ª resposta no caminho
    static class GatewayInstavel implements Gateway {
        final List<String> efetivas = new ArrayList<>();
        final Map<String, String> porChave =
            new HashMap<>();
        final boolean respeitaChave;
        int chamadas = 0;
        GatewayInstavel(boolean respeitaChave) {
            this.respeitaChave = respeitaChave;
        }
        public String cobrar(String pedido, long c) {
            chamadas++;
            if (respeitaChave
                    && porChave.containsKey(pedido))
                return porChave.get(pedido);
            String id = "CB-" + (efetivas.size() + 1);
            efetivas.add(id + " (" + pedido + ")");
            porChave.put(pedido, id);
            if (chamadas == 1)
                throw new RuntimeException(
                    "timeout lendo a resposta");
            return id;
        }
    }

    record ComLog(Gateway alvo) implements Gateway {
        public String cobrar(String pedido, long c) {
            System.out.println("  log: " + pedido);
            String r = alvo.cobrar(pedido, c);
            System.out.println("  log: ok " + r);
            return r;
        }
    }

    record ComRetry(Gateway alvo, int tentativas)
            implements Gateway {
        public String cobrar(String pedido, long c) {
            for (int i = 1; ; i++) {
                try {
                    return alvo.cobrar(pedido, c);
                } catch (RuntimeException e) {
                    System.out.println(
                        "  retry: " + i + " falhou");
                    if (i == tentativas) throw e;
                }
            }
        }
    }

    static void rodar(String pedido, boolean chave) {
        var gw = new GatewayInstavel(chave);
        Gateway g = new ComLog(new ComRetry(gw, 3));
        g.cobrar(pedido, 19_990);
        System.out.println("cobranças efetivas: "
            + gw.efetivas);
    }

    public static void main(String[] args) {
        System.out.println("== sem chave");
        rodar("P-7", false);
        System.out.println("== com chave");
        rodar("P-8", true);
    }
}
```

```output
== sem chave
  log: P-7
  retry: 1 falhou
  log: ok CB-2
cobranças efetivas: [CB-1 (P-7), CB-2 (P-7)]
== com chave
  log: P-8
  retry: 1 falhou
  log: ok CB-1
cobranças efetivas: [CB-1 (P-8)]
```

```notes
27 = "O gateway cobrou; quem chamou não sabe. Repetir cobra de novo."
59 = "Cada camada tem a mesma interface: dá para empilhar em qualquer ordem, e a ordem muda o que cada uma vê."
```

```panel
kind = "text"
title = "Retry só em operação idempotente"
lines = [
  "Timeout de leitura não diz se a cobrança aconteceu.",
  "Com a chave (o id do pedido), o gateway devolve a mesma resposta em vez de cobrar outra vez.",
]
```

## incidente-email.log

{{quiz:c4-incident-1}}

# O resto da família criacional

- Uma fábrica estática tem nome (of, valueOf); um factory method deixa a subclasse escolher a classe; uma abstract factory devolve uma família que combina.
- Um bean do Spring é um singleton gerenciado; um estático feito à mão é estado global que o teste não troca.
- Um protótipo é copiado; uma cópia rasa ainda compartilha as listas mutáveis.

## ideia.md

```md
# Quem decide o que nasce
- **Fábrica estática** (`Dinheiro.deReais(3)`): um nome claro. Dispense quando o construtor já basta.
- **Factory method**: um `novoLeitor()` abstrato que cada subclasse preenche. Dispense com um só produto.
- **Abstract factory**: uma por provedor de pagamento, devolvendo o cliente *e* o verificador de assinatura, para não misturar. Dispense com um produto só.
- **Singleton**: deixe com o contêiner. Dispense o `getInstance()`.
- **Prototype**: copie um objeto configurado. Dispense se montar é barato.
```

```panel
kind = "table"
title = "Qual é a necessidade"
header = ["Necessidade", "Padrão"]
rows = [
  ["um construtor mais claro", "fábrica estática"],
  ["objetos que combinam", "abstract factory"],
  ["uma cópia para ajustar", "protótipo"],
]
```

## Criacao.java

```java
import java.util.*;

public class Criacao {
    record Dinheiro(long centavos) {
        // fábrica estática: nome e unidade
        static Dinheiro deReais(long reais) {
            return new Dinheiro(reais * 100);
        }
    }

    static class Relatorio {
        final List<String> colunas;

        Relatorio(List<String> colunas) {
            this.colunas = colunas;
        }

        Relatorio copiaRasa() { // protótipo
            return new Relatorio(colunas);
        }

        Relatorio copiaFunda() {
            return new Relatorio(
                new ArrayList<>(colunas));
        }
    }

    public static void main(String[] args) {
        System.out.println(Dinheiro.deReais(3));
        var base = new Relatorio(
            new ArrayList<>(List.of("data")));
        var segura = base.copiaFunda();
        segura.colunas.add("taxa");
        System.out.println("funda: "
            + base.colunas);
        var arriscada = base.copiaRasa();
        arriscada.colunas.add("custo");
        System.out.println("rasa:  "
            + base.colunas);
    }
}
```

```output
Dinheiro[centavos=300]
funda: [data]
rasa:  [data, custo]
```

```notes
19 = "A mesma lista nos dois objetos: a armadilha do protótipo."
```

## armadilha-familia.java

{{quiz:c6-trap-1}}

# Mais fundo: o que o entrevistador cava

- Filtro @Component dentro da cadeia de segurança roda duas vezes.
- No AFTER_COMMIT, gravar exige REQUIRES_NEW, e efeito obrigatório vai para outbox, porque evento em memória some na queda.
- Retry por fora do breaker conta cada tentativa; por dentro, só o resultado.

## incidente-filtro.log

{{quiz:c5-incident-1}}

## limites.md

```md
# Os limites do proxy e do evento
- O proxy tem fronteira física: `this.reservar()` não passa por ele (detalhe no Vale).
- Repository num listener AFTER_COMMIT entra na transação já terminada: não grava nada, sem exceção.
- A correção é `@Transactional(propagation = REQUIRES_NEW)`. Desde o Spring 6.1, outra propagação ali (salvo NOT_SUPPORTED) derruba a subida.
- Evento de aplicação vive em memória: queda entre o commit e o listener o perde. Efeito obrigatório vai para outbox ou para o registro do Modulith.
- Escolher implementação pelo nome sem `getBean`: `Map<String, Interface>` injetado, ou `ObjectProvider` para instância preguiçosa, opcional ou nova.
```

```panel
kind = "flow"
title = "Ordem dos decorators"
caption = "Com o circuito aberto, o retry falha rápido. Retry por dentro: o breaker vê só o resultado final. Seja qual for a ordem, retry só envolve operação idempotente."
steps = [
  "retry por fora",
  "breaker",
  "gateway",
]
```
