+++
title = "Lambdas e Streams"
npc = "Dona Celeste Esteira"
hello = [
  "Chegue, menino. Aqui na torrefação ninguém torra saca à toa.",
  "A esteira só anda quando o freguês pede. E para assim que o pedido sai.",
]
after = "Reserva cara a gente só torra se faltar. orElseGet, e não se fala mais nisso."

[techniques.or-else-get]
name = "orElseGet no fallback caro"
desc = "Fallback com custo ou efeito colateral vai numa lambda do orElseGet, que só roda se o Optional vier vazio."

[techniques.lazy-stream]
name = "Stream só anda no terminal"
desc = "Intermediárias só descrevem; a terminal puxa um item por vez e findFirst para a fonte cedo."

[techniques.to-map-merge]
name = "toMap com merge"
desc = "Chave repetida no toMap lança Duplicate key; passe a função de merge ou use groupingBy."
+++

# Função vira valor

- Lambda é o método único de uma interface funcional; `Cliente::nome` é o atalho quando ela só chama um método.
- Predicate testa, Function transforma, Supplier fornece, Consumer consome. `f.andThen(g)` roda f e depois g; `f.compose(g)` roda g antes.
- A lambda captura o valor, não a variável: por isso exige effectively final.

## ideia.md

```md
# Código passado como valor
- Uma **lambda** é a implementação do único método abstrato de uma **interface funcional**.
- `Cliente::nome` é o atalho quando a lambda só chama aquele método.
- Ela roda quando outro método decidir: agora, depois ou nunca.
- O `java.util.function` do **JDK** (Java Development Kit, Kit de Desenvolvimento Java) traz as quatro mais usadas.
- Funções se combinam e também voltam como retorno: `desconto(10)` devolve uma função.
```

```notes
2 = "Métodos default e static não contam. `@FunctionalInterface` é opcional: só faz o compilador recusar um 2º método abstrato."
```

```panel
kind = "table"
title = "As quatro que cobrem quase tudo"
header = ["Interface", "Método", "Quem chama"]
rows = [
  ["`Predicate`", "`test`", "`filter`"],
  ["`Function`", "`apply`", "`map`"],
  ["`Supplier`", "`get`", "`orElseGet`"],
  ["`Consumer`", "`accept`", "`forEach`"],
]
```

## Funcoes.java

```java
import java.util.function.*;

public class Funcoes {
    // devolve uma função: a lambda leva uma cópia
    static UnaryOperator<Integer> desconto(int pct) {
        int fator = 100 - pct;
        return v -> v * fator / 100;
    }

    public static void main(String[] args) {
        Predicate<Integer> acima = v -> v >= 100;
        Function<Integer, String> real = v -> "R$ " + v;
        Supplier<String> agora = () -> "agora";
        Consumer<Object> p = System.out::println;
        BiFunction<Integer, Integer, Integer> soma =
            Integer::sum;
        p.accept(acima.test(150) + " " + real.apply(150));
        p.accept(agora.get() + " " + soma.apply(2, 3));

        Function<Integer, Integer> frete = v -> v + 20;
        Function<Integer, Integer> dobro = v -> v * 2;
        p.accept("andThen: "
            + frete.andThen(dobro).apply(100));
        p.accept("compose: "
            + frete.compose(dobro).apply(100));
        p.accept("10% off: " + desconto(10).apply(200));
    }
}
```

```output
true R$ 150
agora 5
andThen: 240
compose: 220
10% off: 180
```

```notes
7 = "A lambda leva uma cópia de `fator`. O método `desconto` já terminou quando ela roda. Por isso `fator` tem de ser effectively final: nunca reatribuída."
16 = "`Integer::sum` é a lambda `(a, b) -> a + b` com nome."
```

## armadilha.java

{{quiz:c1-trap-1}}

# A esteira só anda no terminal

- As intermediárias (filter, map, sorted) só descrevem; nada roda até uma terminal (findFirst, toList, count, collect) pedir.
- Cada item vai até o fim da esteira antes de o próximo entrar. findFirst e anyMatch param a fonte.
- sorted é barreira; distinct guarda estado, mas segue passando. Stream se consome uma vez, e peek é para depurar, nunca para regra.

## ideia.md

```md
# A esteira só anda quando o freguês pede
- **Fonte**, **intermediárias** (`filter`, `map`, `sorted`) e uma **terminal** (`findFirst`, `toList`, `count`).
- As intermediárias só descrevem. Sem terminal, nada roda.
- Cada saca segue pela esteira até sair ou ser descartada, e só então a próxima entra.
- `findFirst` e `anyMatch` param a fonte: em 1 milhão de pedidos, o pipeline pode tocar só 3.
```

```panel
kind = "flow"
title = "Quem pede, quem para"
steps = [
  "fonte",
  "filter",
  "map",
  "findFirst",
]
```

## LinhaDeMontagem.java

```java
import java.util.Comparator;
import java.util.List;
import java.util.stream.Stream;

public class LinhaDeMontagem {
    record Pedido(String id, int valor) {}

    static final List<Pedido> PEDIDOS = List.of(
        new Pedido("P1", 50), new Pedido("P2", 80),
        new Pedido("P3", 120), new Pedido("P4", 30),
        new Pedido("P5", 200));

    // só descreve: nada roda aqui
    static Stream<String> pipeline(boolean ordenar) {
        var fonte = PEDIDOS.stream().peek(p ->
            System.out.println("  fonte  " + p.id()));
        if (ordenar) fonte = fonte.sorted(Comparator
            .comparingInt(Pedido::valor).reversed());
        return fonte
            .filter(p -> {
                System.out.println("  filter " + p.id());
                return p.valor() >= 100;
            })
            .map(p -> {
                System.out.println("  map    " + p.id());
                return p.id();
            });
    }

    public static void main(String[] args) {
        System.out.println("1. sem terminal:");
        pipeline(false);
        System.out.println("2. findFirst:");
        System.out.println("  = " + pipeline(false)
            .findFirst().orElseThrow());
        System.out.println("3. sorted + findFirst:");
        System.out.println("  = " + pipeline(true)
            .findFirst().orElseThrow());
    }
}
```

```output
1. sem terminal:
2. findFirst:
  fonte  P1
  filter P1
  fonte  P2
  filter P2
  fonte  P3
  filter P3
  map    P3
  = P3
3. sorted + findFirst:
  fonte  P1
  fonte  P2
  fonte  P3
  fonte  P4
  fonte  P5
  filter P5
  map    P5
  = P5
```

```notes
15 = "`peek` só roda quando um item atravessa a esteira. Desde o Java 9, `count()` numa lista sem `filter` só lê o tamanho e não atravessa. Peek é para depurar."
17 = "Barreira: o `sorted` precisa ver todos para soltar o maior. Por isso a fonte esvazia antes do 1º filter."
35 = "P4 e P5 nunca saem da fonte."
```

## incidente-auditoria.log

{{quiz:c2-incident-1}}

# Optional e o fallback que roda sempre

- Optional é retorno de "talvez não exista", como o `findById`. Não vai em campo, parâmetro nem coleção.
- `map` encadeia sem if de null: função que devolve null vira vazio. `flatMap` é para função que já devolve Optional.
- `orElse(x)` avalia x sempre. Fallback com custo ou efeito colateral vai no `orElseGet`.

## ideia.md

```md
# A caixa que pode vir vazia
- **Optional** é o retorno de "talvez não exista". Método que devolve Optional nunca devolve null.
- `map` transforma se houver valor; vazio atravessa sem ninguém fazer nada.
- `get()` sem checar é o **NPE** (NullPointerException, Exceção de Ponteiro Nulo) com outro nome.
- Vazio que é erro: `orElseThrow` com um 404 do **HTTP** (Hypertext Transfer Protocol, Protocolo de Transferência de Hipertexto).
```

```panel
kind = "table"
title = "Como terminar a caixa"
header = ["Final", "Com valor", "Vazio"]
rows = [
  ["`orElse(x)`", "x roda e é descartado", "devolve x"],
  ["`orElseGet(s)`", "s não roda", "chama s"],
  ["`orElseThrow(s)`", "devolve", "lança a sua exceção"],
  ["`get()`", "devolve", "`NoSuchElementException`"],
]
```

## CepDeEntrega.java

```java
import java.util.Map;
import java.util.Optional;

public class CepDeEntrega {
    record Endereco(String cep) {}
    record Cliente(String nome, Endereco endereco) {}

    static final Map<Long, Cliente> CLIENTES = Map.of(
        1L, new Cliente("Ana", new Endereco("01310-100")),
        2L, new Cliente("Bia", null));

    static Optional<Cliente> buscar(long id) {
        return Optional.ofNullable(CLIENTES.get(id));
    }

    static String cepPadrao() {
        System.out.println("  (cepPadrao rodou)");
        return "00000-000";
    }

    public static void main(String[] args) {
        for (long id : new long[] {1, 2, 3}) {
            String cep = buscar(id)
                .map(Cliente::endereco)
                .map(Endereco::cep)
                .orElse("sem CEP");
            System.out.println(id + ": " + cep);
        }
        System.out.println("orElse, cliente 1:");
        buscar(1).map(Cliente::endereco)
            .map(Endereco::cep).orElse(cepPadrao());
        System.out.println("orElseGet, cliente 1:");
        buscar(1).map(Cliente::endereco)
            .map(Endereco::cep)
            .orElseGet(CepDeEntrega::cepPadrao);
        try {
            buscar(3).get();
        } catch (Exception e) {
            System.out.println("get: " + e.getMessage());
        }
    }
}
```

```output
1: 01310-100
2: sem CEP
3: sem CEP
orElse, cliente 1:
  (cepPadrao rodou)
orElseGet, cliente 1:
get: No value present
```

```notes
24 = "Bia não tem endereço: o null vira vazio aqui, e o `map` seguinte só passa adiante. CEP é o Código de Endereçamento Postal."
31 = "`cepPadrao()` já rodou antes de o `orElse` ser chamado."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Agregar sem derrubar o endpoint

- `toMap` sem merge lança Duplicate key quando a chave repete: passe o merge ou use `groupingBy`.
- `mapToLong(...).sum()` não cria um Long por item. O resultado sai do `collect` ou `toList`, nunca de `forEach` que enche lista de fora.
- `parallelStream` usa o commonPool de todos: só para CPU pura. Para I/O, executor próprio ou virtual threads.

## Agregar.java

```java
import java.util.*;
import static java.util.stream.Collectors.*;

public class Agregar {
    record Pedido(long cliente, long centavos) {}

    static void p(Object o) { System.out.println(o); }

    public static void main(String[] args) {
        var pedidos = List.of(new Pedido(7, 10000),
            new Pedido(8, 4000), new Pedido(7, 5000));

        p(pedidos.stream()
            .mapToLong(Pedido::centavos).sum());

        p(pedidos.stream().collect(
            groupingBy(Pedido::cliente, TreeMap::new,
                summingLong(Pedido::centavos))));

        p(pedidos.stream().collect(
            toMap(Pedido::cliente, Pedido::centavos,
                Long::sum, TreeMap::new)));

        p(pedidos.stream().collect(
            partitioningBy(x -> x.centavos() > 20000,
                counting())));

        var ids = pedidos.stream().map(Pedido::cliente)
            .toList();
        try {
            ids.add(1L);
        } catch (UnsupportedOperationException e) {
            p("toList: imutavel");
        }
    }
}
```

```output
19000
{7=15000, 8=4000}
{7=15000, 8=4000}
{false=3, true=0}
toList: imutavel
```

```notes
14 = "Nenhum Long é criado por item."
17 = "`groupingBy` junta todos os itens da mesma chave. Aqui soma os dois pedidos do cliente 7: chave repetida é o caso normal."
22 = "3º argumento do `toMap`: o merge, o que fazer quando a chave repete (aqui, somar). Sem ele, a 2ª chave igual lança IllegalStateException: Duplicate key."
25 = "As duas chaves sempre aparecem, mesmo vazias."
29 = "`Collectors.toList()` devolve ArrayList. Trocar um pelo outro quebra quem faz add depois."
```

## incidente-duplicate-key.log

{{quiz:c4-incident-1}}

## incidente-parallel.log

{{quiz:c4-incident-2}}

# Mais fundo: o que o entrevistador cava

- Checked não passa pelo `map`: `Function.apply` não declara throws. Saídas: embrulhar, interface própria ou resultado por item.
- `@SneakyThrows` engana só o javac: quem chama não pode capturar, e o `@Transactional` faz commit.
- `reduce` exige identidade neutra e função associativa; `collect` usa um container por thread.
- Lotes de 100 viram `Gatherers.windowFixed` só no JDK 24. No 21, fatie a lista.

## incidente-sneaky.log

{{quiz:c5-incident-1}}

## excecoes.md

```md
# Checked dentro da lambda
- `Function.apply` não tem `throws`: o limite é da interface, não do Stream.
- Falha rara de I/O: embrulhe em `UncheckedIOException` num método auxiliar.
- Várias lambdas com throws: interface própria mais um adaptador.
- Falha esperada por item: um record com o valor ou o erro, e separe depois.
- O sneaky throw engana só o javac: a **JVM** (Java Virtual Machine, Máquina Virtual Java) não checa checked.
```

```notes
6 = "Só o javac checa checked; a JVM não sabe o que é isso."
```

```panel
kind = "table"
title = "Situação e saída"
header = ["Situação", "Saída"]
rows = [
  ["Falha rara de I/O", "`UncheckedIOException` num helper"],
  ["Várias lambdas com throws", "Interface própria e adaptador"],
  ["Falha esperada por item", "Record `Lido(path, texto, erro)`"],
]
```

## Reduce.java

```java
import java.util.*;
import java.util.stream.*;

public class Reduce {
    public static void main(String[] args) {
        List<Integer> n = IntStream.rangeClosed(1, 100)
            .boxed().collect(Collectors.toList());

        System.out.println("identidade 0, seq:  "
            + n.stream().reduce(0, Integer::sum));
        System.out.println("identidade 0, par:  "
            + n.parallelStream().reduce(0, Integer::sum));

        int seq = n.stream().reduce(10, Integer::sum);
        int par = n.parallelStream()
            .reduce(10, Integer::sum);
        System.out.println("identidade 10, seq: " + seq);
        System.out.println("10, par maior que seq: "
            + (par > seq));

        var copia = n.parallelStream()
            .collect(Collectors.toList());
        System.out.println("collect par igual: "
            + copia.equals(n));
    }
}
```

```output
identidade 0, seq:  5050
identidade 0, par:  5050
identidade 10, seq: 5060
10, par maior que seq: true
collect par igual: true
```

```notes
16 = "O 10 entra uma vez por pedaço: em paralelo, o resultado depende de quantos pedaços a máquina cortar."
```

```panel
kind = "table"
title = "reduce e collect"
header = ["", "reduce", "collect"]
rows = [
  ["Ideia", "combinação imutável", "redução mutável"],
  ["Peças", "identidade e função associativa", "fornecedor, acumulador, combinador"],
  ["Exemplo", "somar números", "montar lista ou mapa"],
]
```

```panel
kind = "list"
title = "Antes de trocar ou inventar"
items = [
  "O stream custa alguns objetos a mais por pipeline, quase nada perto de uma ida ao banco. Troca por desempenho só depois de medir com **JMH** (Java Microbenchmark Harness) ou profiler.",
  "O stream não tem índice. Lotes de n itens viram `Gatherers.windowFixed(n)`, da JEP (JDK Enhancement Proposal) 485, final só no JDK 24.",
]
```
