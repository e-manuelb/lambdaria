+++
title = "Custo das coleções Java"
npc = "Almoxarife Custódia"
hello = [
  "No topo da torre fica o almoxarifado: o preço de cada estante e de cada gaveta.",
  "Antes de guardar um tomo, pergunte quanto custa achá-lo de novo.",
]
after = "Big O é o preço na etiqueta. O cache da máquina é o pedágio que ela não mostra."

[techniques.treemap-ceiling]
name = "Teto no TreeMap"
desc = "Para \"o próximo a partir de x\", um TreeMap com ceilingEntry responde em O(log n), sem varrer as chaves."

[techniques.poll-in-order]
name = "Só o poll sai em ordem"
desc = "PriorityQueue garante só o topo: for-each, toString e streams mostram a ordem do heap; poll em sequência devolve do menor ao maior."

[techniques.remove-by-value]
name = "Remover pelo valor"
desc = "Numa List<Integer>, remove(1) tira o índice 1; para tirar o valor 1, remove(Integer.valueOf(1))."
+++

# Escolher pela operação que se repete

- Escolho a coleção pela operação que mais repito: ArrayList por índice, ArrayDeque nas pontas, HashMap e HashSet por chave, PriorityQueue para o menor, TreeMap para vizinhos em ordem.
- O(1) amortizado: o ArrayList cresce 50% quando enche; essa inserção custa O(n), mas a média segue O(1).
- HashMap.get é O(1) em média. Com hash ruim, as chaves caem na mesma gaveta; desde o Java 8, a gaveta com 8 ou mais vira árvore: pior caso O(log n).
- Fila não é ArrayList nem LinkedList: é ArrayDeque, um array circular, O(1) nas duas pontas.

## ideia.md

```md
# Escolha pela operação que repete
- **ArrayList**: acesso por índice e `add` no fim.
- **ArrayDeque**: fila e pilha, entra e sai pelas pontas.
- **HashMap / HashSet**: busca por chave, "já vi este?".
- **PriorityQueue**: o menor primeiro.
- **TreeMap**: chaves em ordem e "o próximo depois de X".
Pergunte qual operação roda mil vezes. Ela escolhe a coleção.
```

```notes
2 = "O `add` é O(1) **amortizado**: quando enche, o array cresce 50% e copia tudo. Uma inserção cara, muitas baratas."
3 = "Array circular: cabeça e cauda dão a volta no fim do array. Nada se desloca, nem há um nó por item como na LinkedList, espalhado pelo heap."
```

```panel
kind = "table"
title = "Onde é rápido, onde engana"
header = ["Coleção", "Rápido", "Engana"]
rows = [
  ["ArrayList", "`get(i)` O(1)", "`add(0)`, `remove(0)`, `contains` O(n)"],
  ["ArrayDeque", "pontas O(1)", "meio O(n)"],
  ["HashMap", "`get` O(1) médio", "`containsValue` O(n)"],
  ["PriorityQueue", "`peek` O(1), `poll` O(log n)", "`remove(o)` O(n)"],
  ["TreeMap", "`get`, `ceilingKey` O(log n)", "nada é O(1)"],
]
```

## Contagem.java

```java
import java.util.*;

public class Contagem {
    static long passos; // equals + compareTo

    record Id(long v, boolean ruim)
            implements Comparable<Id> {
        public int hashCode() {
            return ruim ? 42 : Long.hashCode(v);
        }
        public boolean equals(Object o) {
            passos++;
            return o instanceof Id i && i.v == v;
        }
        public int compareTo(Id o) {
            passos++;
            return Long.compare(v, o.v);
        }
    }

    static long achar(Collection<Id> c, Id x) {
        passos = 0;
        c.contains(x);
        return passos;
    }

    public static void main(String[] a) {
        for (int n : new int[] {1_000, 4_000}) {
            var lista = new ArrayList<Id>();
            var bom = new HashSet<Id>();
            var ruim = new HashSet<Id>();
            for (long i = 0; i < n; i++) {
                lista.add(new Id(i, false));
                bom.add(new Id(i, false));
                ruim.add(new Id(i, true));
            }
            var x = new Id(n - 1, false);
            var y = new Id(n - 1, true);
            System.out.println("n=" + n
                + " lista=" + achar(lista, x)
                + " set=" + achar(bom, x)
                + " set ruim=" + achar(ruim, y));
        }
    }
}
```

```output
n=1000 lista=1000 set=1 set ruim=33
n=4000 lista=4000 set=1 set ruim=41
```

```notes
4 = "Big O conta passos, não tempo. Sem cronômetro, a saída é a mesma em qualquer máquina."
9 = "Com 42 fixo, todas caem na mesma gaveta. Sem a árvore do Java 8, achar a última custaria n comparações."
40 = "O `contains` da lista compara um por um até achar: o último custa n. Com 4x itens, 4x passos."
```

## incidente-fila.log

{{quiz:c1-incident-1}}

# Ordem tem preço

- HashMap não promete ordem; LinkedHashMap lembra a ordem de inserção; TreeMap mantém as chaves ordenadas e paga O(log n) por operação.
- O TreeMap responde vizinhança em O(log n): floor, lower, ceiling e higher. Num HashMap, seria varrer todas as chaves.
- PriorityQueue é um heap: só garante o menor no topo. Em ordem, só com poll em sequência.
- O TreeMap usa o Comparator como igualdade: dois itens que comparam 0 viram um só.

## ideia.md

```md
# Cada ordem tem um preço
- **Nenhuma**: `HashMap`, `HashSet`. O(1) médio.
- **De inserção**: `LinkedHashMap`, `LinkedHashSet`. Tira duplicata e mantém a ordem.
- **Ordenada**: `TreeMap`, `TreeSet`. O(log n) e navegação.
- **Prioridade**: `PriorityQueue`. Só o topo está em ordem.
```

```notes
2 = "`Map.of` também não promete ordem de iteração."
3 = "Com `accessOrder = true`, o LinkedHashMap vira o cache LRU (Least Recently Used, Menos Usado Recentemente) do mestre das tabelas hash."
4 = "TreeMap e TreeSet decidem \"igual\" pelo comparador: se ele devolve 0, é a mesma chave, diga o `equals` o que disser."
```

```panel
kind = "table"
title = "Navegar no TreeMap"
caption = "Todos devolvem null se não houver. O ConcurrentSkipListMap tem os mesmos métodos, para várias threads."
header = ["Método", "Devolve a"]
rows = [
  ["`floorKey(x)`", "maior chave ≤ x"],
  ["`lowerKey(x)`", "maior chave < x"],
  ["`ceilingKey(x)`", "menor chave ≥ x"],
  ["`higherKey(x)`", "menor chave > x"],
]
```

## Agenda.java

```java
import java.util.*;

public class Agenda {
    public static void main(String[] a) {
        // TreeMap: vizinhos em ordem, O(log n)
        var agenda = new TreeMap<Integer, String>();
        agenda.put(9, "backup");
        agenda.put(13, "relatório");
        agenda.put(18, "limpeza");
        System.out.println("depois das 10: "
            + agenda.ceilingEntry(10));
        System.out.println("antes das 10: "
            + agenda.floorEntry(10));
        System.out.println("depois das 13: "
            + agenda.higherEntry(13));

        // PriorityQueue: iterar não é ordenar
        var pq = new PriorityQueue<Integer>(
            List.of(5, 1, 4, 2, 3));
        System.out.println("for-each: " + pq);
        var ordem = new ArrayList<Integer>();
        while (!pq.isEmpty()) ordem.add(pq.poll());
        System.out.println("poll: " + ordem);
    }
}
```

```output
depois das 10: 13=relatório
antes das 10: 9=backup
depois das 13: 18=limpeza
for-each: [1, 2, 4, 5, 3]
poll: [1, 2, 3, 4, 5]
```

```notes
15 = "O 13 existe, mas `higher` quer estritamente maior. `ceilingEntry(13)` devolveria o próprio 13."
20 = "O heap só garante pai ≤ filhos; irmãos ficam em qualquer ordem. O `toString` mostra o array do heap."
```

## armadilha.java

{{quiz:c2-trap-1}}

# A API que morde

- Numa List<Integer>, remove(1) tira o índice 1; para tirar o valor, remove(Integer.valueOf(1)).
- List.of, List.copyOf e stream().toList() são imutáveis, e Arrays.asList tem tamanho fixo: add neles lança UnsupportedOperationException.
- Remover dentro do for-each lança ConcurrentModificationException; uso removeIf ou Iterator.remove.
- new HashMap<>(n) ainda redimensiona: n é capacidade e o limite é 75% dela. Para n itens, HashMap.newHashMap(n), do Java 19.

## ideia.md

```md
# Cinco mordidas da API (Application Programming Interface, Interface de Programação de Aplicações)
- `remove(1)` numa `List<Integer>` tira o **índice** 1, não o valor.
- `List.of`, `List.copyOf` e `toList()` são **imutáveis**: `add` lança exceção.
- Remover no **for-each** lança `ConcurrentModificationException`: use `removeIf`.
- `new HashMap<>(1000)` redimensiona antes dos 1.000 itens: o limite é 75% da capacidade.
- **Chave mutável**: mudou um campo do `hashCode` depois do `put`, a entrada some.
```

```notes
6 = "Ela fica na gaveta do hash antigo, e o `get` procura na nova. Chave é record ou objeto imutável."
```

```panel
kind = "table"
title = "Dá para fazer add?"
header = ["Lista", "add?"]
rows = [
  ["`List.of`, `List.copyOf`", "não"],
  ["`stream().toList()`", "não (Java 16)"],
  ["`Collectors.toList()`", "sim na prática, sem promessa"],
  ["`Arrays.asList`", "`set` sim, `add` não"],
  ["`Collections.unmodifiableList`", "não, mas é visão: mudar a original aparece nela"],
]
```

## Mordidas.java

```java
import java.util.*;
import java.util.stream.*;

public class Mordidas {
    public static void main(String[] a) {
        // remove(int) tira o índice
        var ids = new ArrayList<>(List.of(1, 2, 3));
        ids.remove(1);
        System.out.println("remove(1): " + ids);
        // remove(Object) tira o valor
        ids = new ArrayList<>(List.of(1, 2, 3));
        ids.remove(Integer.valueOf(1));
        System.out.println("remove(valueOf(1)): "
            + ids);

        var visao = Arrays.asList(1, 2, 3);
        visao.set(0, 9);
        try { visao.add(4); }
        catch (UnsupportedOperationException e) {
            System.out.println("asList: set ok "
                + visao + ", add não");
        }
        var nomes = Stream.of("ana", "bia")
            .toList();
        try { nomes.add("caio"); }
        catch (UnsupportedOperationException e) {
            System.out.println("toList: add não");
        }

        var nums = new ArrayList<>(List.of(1, 2, 3));
        try {
            for (Integer n : nums)
                if (n == 1) nums.remove(n);
        } catch (ConcurrentModificationException e) {
            System.out.println("for-each: "
                + e.getClass().getSimpleName());
        }
        nums.removeIf(n -> n == 2);
        System.out.println("removeIf: " + nums);
    }
}
```

```output
remove(1): [1, 3]
remove(valueOf(1)): [2, 3]
asList: set ok [9, 2, 3], add não
toList: add não
for-each: ConcurrentModificationException
removeIf: [3]
```

```notes
24 = "`Collectors.toList()` devolve ArrayList na prática; `Stream.toList()` é imutável."
33 = "O 1 saiu, mas o iterador percebe a mudança no próximo passo e lança a exceção."
```

## incidente-tolist.log

{{quiz:c3-incident-1}}

# Coleção dividida entre threads

- Bean do Spring é singleton: uma coleção num campo é dividida por todas as threads de requisição.
- HashMap, ArrayList, ArrayDeque e LinkedHashMap corrompem sem aviso. Troco por ConcurrentHashMap, CopyOnWriteArrayList (lida muito, mudada pouco) ou fila bloqueante com limite.
- Crio sob demanda com computeIfAbsent, numa chamada atômica, e travo o menor pedaço: por usuário, não o serviço inteiro.
- Antes de escolher, faço a conta de memória: usuários × itens × bytes por item.

## ideia.md

```md
# Compartilhou? Troque a coleção
- Bean singleton: o campo é **um só** para todas as threads.
- Várias threads? **Troque a coleção**, não ponha `synchronized` em tudo.
- `ConcurrentHashMap` recusa `null` na chave e no valor.
- `Collections.synchronizedList` protege cada chamada; para iterar, `synchronized (lista)` à mão.
```

```notes
2 = "HashMap, ArrayList e TreeMap não têm proteção: escritas ao mesmo tempo corrompem a estrutura sem aviso, e uma thread pode ficar presa girando nela."
4 = "Migrou um HashMap que fazia `put(k, null)`? Agora é NPE (NullPointerException, Exceção de Ponteiro Nulo)."
```

```panel
kind = "table"
title = "Compartilhado? Troque por"
caption = "LinkedBlockingQueue sem capacidade aceita até Integer.MAX_VALUE: a fila cresce até estourar a memória."
header = ["Hoje", "Troque por"]
rows = [
  ["`HashMap`", "`ConcurrentHashMap`"],
  ["lista de listeners", "`CopyOnWriteArrayList`"],
  ["fila entre produtor e consumidor", "`ArrayBlockingQueue`: o limite segura o produtor"],
  ["`TreeMap`", "`ConcurrentSkipListMap`"],
  ["cache com limite e expiração", "Caffeine"],
]
```

## incidente-hashmap.log

{{quiz:c4-incident-1}}

## EventosRecentes.java

```java
import java.util.*;
import java.util.concurrent.*;

public class EventosRecentes {
    record Evento(long usuario, int n) {}

    static final Map<Long, ArrayDeque<Evento>>
        porUsuario = new ConcurrentHashMap<>();

    static void registrar(long id, Evento e) {
        var d = porUsuario.computeIfAbsent(
            id, k -> new ArrayDeque<>());
        synchronized (d) { // lock por usuário
            d.addFirst(e);
            if (d.size() > 1_000) d.pollLast();
        }
    }

    public static void main(String[] a) {
        try (var ex = Executors
                .newVirtualThreadPerTaskExecutor()) {
            for (int i = 0; i < 10_000; i++) {
                long u = i % 3;
                int n = i;
                ex.submit(() ->
                    registrar(u, new Evento(u, n)));
            }
        } // o close espera todas as tarefas
        porUsuario.forEach((u, d) ->
            System.out.println("usuário " + u
                + ": " + d.size()));
        System.out.println("deques: "
            + porUsuario.size());
    }
}
```

```output
usuário 0: 1000
usuário 1: 1000
usuário 2: 1000
deques: 3
```

```notes
11 = "Atômico: duas threads não criam dois deques para o mesmo usuário."
13 = "A disputa fica entre requisições do mesmo usuário, não do serviço inteiro."
```

# Mais fundo: Big O contra a máquina

- Big O conta passos, não o preço de cada acesso: o ArrayList anda em memória contígua e a CPU busca adiantado; a LinkedList salta de nó em nó.
- Com o mesmo O(1), um HashSet grande fica mais lento que um pequeno: sai do cache. Medição séria é com JMH, não nanoTime num laço.
- Boxing custa: 50 milhões de int num int[] são ~200 MB; num List<Integer>, várias vezes mais e milhões de objetos para o GC.
- A árvore da gaveta só corta em O(log n) se a chave for Comparable, como String.

## ideia.md

```md
# O(1) não quer dizer tempo fixo
- A CPU lê a memória em **linhas de cache** de 64 bytes.
- Viu acesso em sequência? Busca as próximas antes (**prefetch**).
- **ArrayList**: array contíguo, o próximo já está no cache.
- **LinkedList**: cada nó em outro lugar; cada salto, uma falta de cache.
- **HashSet** que cresce: os mesmos passos, mas a tabela sai do cache.
- **Boxing**: o `int[]` guarda o valor, 4 bytes lado a lado. A `List<Integer>` guarda uma referência para um objeto `Integer`, com cabeçalho.
```

```notes
5 = "Uma falta de cache custa centenas de vezes um acerto."
6 = "Meça com JMH (Java Microbenchmark Harness, Arcabouço de Microbenchmark Java): aquece o JIT (Just-In-Time, Bem na Hora) e impede que ele apague código morto."
```

```panel
kind = "bars"
title = "Tempo por consulta, 20 mil e 80 mil itens"
caption = "Medido pelo programa da página, sem JMH. Os números mudam a cada execução; a forma não."
unit = "ns"
items = [
  { label = "ArrayList.get 20 mil", value = 32.0, color = "ok", text = "32,0 ns" },
  { label = "ArrayList.get 80 mil", value = 36.9, color = "ok", text = "36,9 ns" },
  { label = "HashSet 20 mil", value = 33.1, color = "acento", text = "33,1 ns" },
  { label = "HashSet 80 mil", value = 120.0, color = "acento", text = "120,0 ns" },
  { label = "TreeSet 20 mil", value = 197.0, color = "erro", text = "197,0 ns" },
  { label = "TreeSet 80 mil", value = 469.3, color = "erro", text = "469,3 ns" },
]
```

## incidente-benchmark.log

{{quiz:c5-incident-1}}

## Colisao.java

```java
import java.util.*;

public class Colisao {
    static long comps; // vezes que equals rodou

    // as duas com o mesmo hashCode: uma gaveta
    record Solta(int v) {
        public int hashCode() { return 7; }
        public boolean equals(Object o) {
            comps++;
            return o instanceof Solta s
                && s.v == v;
        }
    }

    record Ordenavel(int v)
            implements Comparable<Ordenavel> {
        public int hashCode() { return 7; }
        public boolean equals(Object o) {
            comps++;
            return o instanceof Ordenavel s
                && s.v == v;
        }
        public int compareTo(Ordenavel o) {
            return Integer.compare(v, o.v);
        }
    }

    public static void main(String[] a) {
        int n = 4_096;
        var solta = new HashSet<Solta>();
        var ord = new HashSet<Ordenavel>();
        for (int i = 0; i < n; i++) {
            solta.add(new Solta(i));
            ord.add(new Ordenavel(i));
        }
        comps = 0;
        solta.contains(new Solta(n - 1));
        System.out.println("sem compareTo: "
            + comps + " equals");
        comps = 0;
        ord.contains(new Ordenavel(n - 1));
        System.out.println("com compareTo: "
            + comps + " equals");
    }
}
```

```output
sem compareTo: 1298 equals
com compareTo: 23 equals
```

```notes
24 = "Por isso o Java 8 fez a árvore: String é Comparable, e colisões fabricadas em parâmetros de requisição custam O(log n)."
38 = "Sem compareTo, a árvore não sabe para que lado ir e procura nos dois."
```

```panel
kind = "list"
title = "Quando nem o HashMap é o melhor"
items = [
  "`EnumMap`, `EnumSet`: array e bits pela ordem do enum.",
  "`BitSet`: um bit por id possível, para ids densos.",
  "fastutil, Eclipse Collections: mapas de primitivos, sem boxing.",
]
```
