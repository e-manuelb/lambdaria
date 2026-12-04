+++
title = "Coleções e generics"
npc = "Seu Benedito Peneira"
hello = [
  "Cada lote de café cai num cesto certo da peneira. Sempre a mesma conta.",
  "Se a conta mente, o lote vai pro cesto errado e eu nunca mais acho.",
]
after = "Mesma etiqueta, mesmo cesto. E etiqueta não se troca com o grão lá dentro."

[techniques.equals-and-hashcode]
name = "equals e hashCode juntos"
desc = "Iguais pelo equals precisam ter o mesmo hashCode, ou o HashSet guarda os dois em baldes diferentes."

[techniques.stable-hash]
name = "Hash que não muda"
desc = "O hashCode não pode mudar com o objeto dentro do Set; em entidade, use chave natural imutável, não o id gerado."

[techniques.remove-if]
name = "Remover com removeIf"
desc = "Remover pela lista dentro do for-each dá ConcurrentModificationException; use removeIf ou iterator.remove()."
+++

# Escolha pela operação

- Escolho a coleção pela operação que mais roda: índice, ponta, busca por chave ou ordem.
- ArrayList é o padrão. Fila e pilha são ArrayDeque. LinkedList e Stack não.
- contains numa List é O(n). Num HashSet é O(1) na média: num loop, a diferença entre minutos e segundos.

## ideia.md

```md
# Escolha pela operação
- Pergunte o que mais roda: por índice? pelas pontas? existe? em ordem?
- Por índice: **ArrayList**, o padrão. Cheio, cresce e copia tudo.
- Pelas pontas, fila ou pilha: **ArrayDeque**. A `Stack` é legada.
- Existe? Por chave? **HashSet** e **HashMap**.
- Em ordem? **TreeSet** e **TreeMap**.
```

```notes
3 = "Cheio, cresce 50% e copia tudo (10, 15, 22, 33..., medido no JDK (Java Development Kit, Kit de Desenvolvimento Java) 21): por isso é amortizado."
4 = "É um array circular: o `poll` só anda o head."
```

```panel
kind = "table"
title = "Big O"
caption = "A LinkedList perde no Big O e no cache do processador: um objeto Node por elemento. Só ganha ao inserir ou remover no meio com um iterator já parado ali, o que é raro."
header = ["Estrutura", "Índice", "Pontas", "Buscar valor"]
rows = [
  ["`ArrayList`", "O(1)", "fim O(1) amortizado, início O(n)", "O(n)"],
  ["`ArrayDeque`", "-", "O(1) nas duas", "O(n)"],
  ["`LinkedList`", "O(n)", "O(1) nas duas", "O(n)"],
  ["`HashSet` e `HashMap`", "-", "-", "O(1) na média"],
  ["`TreeSet` e `TreeMap`", "-", "O(log n)", "O(log n)"],
]
```

## Conciliacao.java

```java
import java.util.*;

public class Conciliacao {
    static long chamadas;

    record Id(long v) {
        public boolean equals(Object o) {
            chamadas++;
            return o instanceof Id i && v == i.v;
        }
    }

    public static void main(String[] a) {
        var lista = new ArrayList<Id>();
        for (long i = 0; i < 10_000; i++)
            lista.add(new Id(i));
        var conjunto = new HashSet<>(lista);

        chamadas = 0;
        for (long i = 0; i < 10_000; i++)
            lista.contains(new Id(i));
        System.out.println("List.contains: "
            + chamadas + " equals");

        chamadas = 0;
        for (long i = 0; i < 10_000; i++)
            conjunto.contains(new Id(i));
        System.out.println("HashSet.contains: "
            + chamadas + " equals");
    }
}
```

```output
List.contains: 50005000 equals
HashSet.contains: 10000 equals
```

```notes
17 = "A mudança é de uma linha: `new HashSet<>(lista)`."
21 = "É o incidente da página: 100 mil × 100 mil dá até 10 bilhões de comparações. O job caiu de minutos para segundos."
```

## incidente-fila.log

{{quiz:c1-incident-1}}

# O balde e a etiqueta

- HashSet e HashMap escolhem o balde pelo hashCode e só dentro dele comparam com equals: por isso o get é O(1) na média.
- Iguais pelo equals precisam ter o mesmo hashCode. Sem isso, o Set guarda duplicata e o contains erra.
- O hashCode não pode mudar com o objeto dentro do Set. Em entidade, uso chave natural imutável, ou equals pelo id não nulo e hashCode constante por classe.

## ideia.md

```md
# A peneira e os cestos
- O `HashSet` guarda em baldes, e o balde vem do `hashCode()`.
- Dentro do balde, confere o hash e só então chama `equals`.
- Iguais no `equals` precisam ter o mesmo `hashCode`. Sem isso, o Set guarda duplicata.
- Se o hash muda com o objeto lá dentro, ele se perde no balde velho.
```

```notes
2 = "Passou de 75% de ocupação (load factor 0,75), a tabela dobra e redistribui: com 16 baldes, a 13ª entrada já dobra para 32."
```

```panel
kind = "flow"
title = "Como o HashSet acha o elemento"
caption = "É a conta do laboratório: \"123.456.789-09\".hashCode() = 931481075, balde 6."
steps = [
  "hashCode()",
  "balde",
  "mesmo hash?",
  "equals()",
]
```

## Peneira.java

```java
import java.util.HashSet;
import java.util.Set;

public class Peneira {
    static class SoEquals {
        final String lote;
        SoEquals(String lote) { this.lote = lote; }
        public boolean equals(Object o) {
            return o instanceof SoEquals s
                && lote.equals(s.lote);
        }
    }
    static class Lote {
        final String codigo;
        Lote(String codigo) { this.codigo = codigo; }
        public boolean equals(Object o) {
            return o instanceof Lote l
                && codigo.equals(l.codigo);
        }
        public int hashCode() {
            return codigo.hashCode();
        }
    }

    public static void main(String[] args) {
        Set<SoEquals> a = new HashSet<>();
        a.add(new SoEquals("L-07"));
        a.add(new SoEquals("L-07"));
        System.out.println("só equals: size " + a.size());

        Set<Lote> b = new HashSet<>();
        b.add(new Lote("L-07"));
        b.add(new Lote("L-07"));
        System.out.println("equals + hashCode: size "
            + b.size() + ", contains "
            + b.contains(new Lote("L-07")));
    }
}
```

```output
só equals: size 2
equals + hashCode: size 1, contains true
```

```notes
5 = "O hash de Object é por identidade: cada new cai num balde, e o equals nunca é chamado."
13 = "Um `record Lote(String codigo)` gera os dois, iguais, de graça."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-lombok.log

{{quiz:c2-incident-1}}

# Quem decide igual, e quem pode mexer

- O for-each anda com um Iterator: mudar a lista por fora dele dá ConcurrentModificationException. Removo com removeIf.
- TreeSet e TreeMap não chamam equals: compare igual a 0 é duplicado. Desempato por um campo único.
- List.of e Stream.toList() são imutáveis. Se o chamador vai alterar, devolvo new ArrayList<>(...).

## ideia.md

```md
# Cada coleção tem seu juiz de igual
- O for-each usa um `Iterator`. Mudou a lista por fora dele: **fail-fast**, na volta seguinte.
- Cada coleção decide "é o mesmo elemento?" do seu jeito.
- `List.of`, `Stream.toList()` e `Arrays.asList` recusam crescer.
```

```panel
kind = "table"
title = "Quem decide se é o mesmo elemento"
caption = "Se os juízes discordam, o mesmo objeto é duplicado num Set e não no outro."
header = ["Coleção", "Decide por"]
rows = [
  ["`List.contains`", "`equals`"],
  ["`HashSet` e `HashMap`", "`hashCode` e `equals`"],
  ["`TreeSet` e `TreeMap`", "`compareTo` ou `Comparator`"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Igualdade.java

```java
import java.math.*;
import java.util.*;

public class Igualdade {
    static void mostrar(String rotulo,
                        List<BigDecimal> xs) {
        System.out.println(rotulo + ": HashSet "
            + new HashSet<>(xs).size() + ", TreeSet "
            + new TreeSet<>(xs).size());
    }

    public static void main(String[] a) {
        var xs = List.of(new BigDecimal("1.0"),
                         new BigDecimal("1.00"));
        mostrar("cru", xs);
        mostrar("normalizado", xs.stream()
            .map(v -> v.setScale(2,
                RoundingMode.HALF_EVEN))
            .toList());
    }
}
```

```output
cru: HashSet 2, TreeSet 1
normalizado: HashSet 1, TreeSet 1
```

```notes
7 = "O equals compara valor e escala. O TreeSet só pergunta ao compareTo."
17 = "Normalize na fronteira: o `numeric(19,2)` do banco volta com escala 2, e o código pode criar com escala 1."
```

## incidente-tolist.log

{{quiz:c3-incident-1}}

# Generics: o tipo some no bytecode

- Generics checam o tipo na compilação e somem no bytecode: em execução, List<String> e List<Integer> são a mesma classe.
- Por isso não há new T(), array genérico nem instanceof List<String> num Object. Raw type desliga a checagem.
- Generics são invariantes. PECS: ? extends para o parâmetro que produz, ? super para o que consome.

## ideia.md

```md
# O tipo some no bytecode
- Generics checam o tipo na **compilação**. No bytecode ele some: é a **type erasure**.
- Em execução, `List<String>` e `List<Integer>` são a mesma classe.
- Por isso não há `new T()`, array genérico, nem `instanceof List<String>` num `Object`.
- Generics são **invariantes**: `List<Integer>` não é `List<Number>`.
- **PECS** (Producer Extends, Consumer Super): `? extends` quando eu leio, `? super` quando eu escrevo.
- Quem precisa do tipo em execução o grava numa subclasse anônima: `ParameterizedTypeReference` no Spring.
```

```notes
4 = "Desde o Java 16 compila se o tipo estático já garante o argumento, como em `Collection<String> c`."
```

```panel
kind = "table"
title = "O que a erasure proíbe, e por quê"
header = ["Código", "Por quê"]
rows = [
  ["`new T()`", "T não existe em execução"],
  ["`new List<String>[10]`", "o array checa o tipo de cada elemento em execução"],
  ["`processar(List<String>)` e `processar(List<Integer>)`", "viram a mesma assinatura"],
]
```

## Erasure.java

```java
import java.util.*;

public class Erasure {
    static double somar(List<? extends Number> ns) {
        double total = 0;
        for (Number n : ns) total += n.doubleValue();
        return total;
    }

    static void preencher(List<? super Integer> d) {
        d.add(1);
        d.add(2);
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    public static void main(String[] args) {
        var textos = new ArrayList<String>();
        var numeros = new ArrayList<Integer>();
        System.out.println("mesma classe em execução? "
            + (textos.getClass() == numeros.getClass()));

        List cru = textos;
        cru.add(42);
        try {
            String s = textos.get(0);
            System.out.println(s);
        } catch (ClassCastException e) {
            System.out.println(
                "raw type: erro so na leitura");
        }

        System.out.println("PECS: somar(List<Integer>) = "
            + somar(List.of(1, 2, 3))
            + ", somar(List<Double>) = "
            + somar(List.of(1.5, 2.5)));
        List<Number> destino = new ArrayList<>();
        preencher(destino);
        System.out.println(
            "PECS: preencher(List<Number>) = " + destino);
    }
}
```

```output
mesma classe em execução? true
raw type: erro so na leitura
PECS: somar(List<Integer>) = 6.0, somar(List<Double>) = 4.0
PECS: preencher(List<Number>) = [1, 2]
```

```notes
4 = "Não dá add numa `List<? extends Number>`: pode ser de Integer ou de Double, e o compilador não sabe."
23 = "Compila com warning. O erro só aparece no get, num cast que o compilador inseriu."
```

## incidente-tipo-apagado.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- O HashMap mistura os bits altos nos baixos. Balde com mais de 8 entradas, em tabela de 64 ou mais, vira árvore: o pior caso cai para O(log n).
- O ConcurrentHashMap do Java 8 não tem segmentos: CAS em balde vazio, synchronized no 1º nó, leitura sem lock. Recusa null.
- O computeIfAbsent roda a carga com o balde travado: carga curta e sem mexer no mesmo mapa.
- LRU no JDK é LinkedHashMap com accessOrder true e removeEldestEntry. Não é seguro entre threads.

## hashmap.md

```md
# HashMap por dentro
- O balde vem de `h ^ (h >>> 16)` cortado pelo tamanho da tabela: a máscara só olha os bits baixos.
- Passou de 75% de ocupação, a tabela dobra.
- Balde com mais de 8 entradas, em tabela de 64 ou mais, vira **árvore**: o pior caso cai de O(n) para O(log n).
```

```notes
4 = "Chaves escolhidas para colidir (hash flooding) são o motivo do treeify."
```

```panel
kind = "bars"
title = "Tamanho da tabela conforme entram chaves"
caption = "13 = 16 × 0,75."
unit = "baldes"
items = [
  { label = "1 chave", value = 16.0, color = "ok", text = "16" },
  { label = "13 chaves", value = 32.0, color = "num", text = "32" },
  { label = "25 chaves", value = 64.0, color = "erro", text = "64" },
]
```

## incidente-recursive-update.log

{{quiz:c5-incident-1}}

## Lru.java

```java
import java.util.*;

public class Lru {
    static class Cache<K, V> extends LinkedHashMap<K, V> {
        private final int capacidade;

        Cache(int capacidade, boolean acesso) {
            super(16, 0.75f, acesso);
            this.capacidade = capacidade;
        }

        @Override
        protected boolean removeEldestEntry(
                Map.Entry<K, V> maisAntiga) {
            return size() > capacidade;
        }
    }

    static void rodar(boolean acesso) {
        var c = new Cache<String, Integer>(2, acesso);
        c.put("a", 1);
        c.put("b", 2);
        c.get("a");
        c.put("c", 3);
        System.out.println(c.keySet()
            + " proxima a sair: "
            + c.firstEntry().getKey());
    }

    public static void main(String[] args) {
        rodar(true);
        rodar(false);
    }
}
```

```output
[a, c] proxima a sair: a
[b, c] proxima a sair: b
```

```notes
4 = "LRU (Least Recently Used, Menos Usado Recentemente): sai quem ficou mais tempo sem uso."
8 = "O 3º argumento é o accessOrder. Com false, vira FIFO (First In, First Out, Primeiro a Entrar, Primeiro a Sair) por inserção."
27 = "Java 21, JEP (JDK Enhancement Proposal, Proposta de Melhoria do JDK) 431: `SequencedMap`. `list.getFirst()` e `reversed()` vêm junto."
```

```panel
kind = "list"
title = "Entre threads"
items = [
  "Em accessOrder, até o `get` religa a lista: é modificação estrutural.",
  "`synchronizedMap` acerta, mas serializa a leitura.",
  "Caffeine: concorrente, com limite, política Window TinyLFU, e liga no `@Cacheable`.",
]
```
