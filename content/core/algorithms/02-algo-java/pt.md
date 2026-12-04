+++
title = "Java: tipos e estruturas do livro"
npc = "Tomás, o Bibliotecário dos Tipos"
hello = [
  "Toda ideia do livro tem prateleira aqui, com etiqueta e tudo.",
  "Me diga o problema que eu digo a classe: fila mora no ArrayDeque, tabela hash no HashMap.",
]
after = "Esqueceu um tipo? Volte à minha prateleira. Eu não empresto ==, só equals."

[techniques.string-equals]
name = "Texto com equals"
desc = "O == pergunta se é o mesmo objeto; equals compara o conteúdo da String."

[techniques.arraydeque-queue]
name = "Fila com ArrayDeque"
desc = "addLast põe no fim e pollFirst tira da frente; push e pop mexem só no topo, como pilha."

[techniques.list-of-integer]
name = "Integer na coleção"
desc = "Coleções só guardam objetos: List<Integer>, nunca List<int>; o Java embrulha o int sozinho."
+++

# Cada ideia do livro tem uma classe

- O livro dá a ideia e o Java dá a classe: tabela hash é HashMap, conjunto é HashSet, fila e pilha são ArrayDeque, menor primeiro é PriorityQueue.
- Na dúvida, ArrayList, HashMap e ArrayDeque. LinkedList, Stack e Hashtable existem por motivo histórico.
- Declaro a interface à esquerda e a classe à direita: troco a implementação mudando uma palavra, e o service devolve List.
- Coleção só guarda objeto: List<Integer>, nunca List<int>. O Java embrulha e desembrulha o int sozinho.
- Fila é addLast + pollFirst; pilha é push + pop, e o push põe na frente. Não misturo os dois na mesma estrutura.

## ideia.md

```md
# Cada ideia do livro tem uma classe
- O livro dá a ideia; o Java já traz a classe pronta.
- **Na dúvida:** `ArrayList`, `HashMap` e `ArrayDeque`. `LinkedList`, `Stack` e `Hashtable` são históricas.
- **Interface à esquerda:** `List<Pedido> x = new ArrayList<>();`. Trocar a classe é mudar uma palavra.
- O service devolve `List`, não `ArrayList`: quem chama não depende da implementação.
- `<Integer>` é a etiqueta da caixa. Coleção só guarda objeto: `List<Integer>`, nunca `List<int>`.
```

```notes
3 = "A documentação da `Stack` recomenda `ArrayDeque` no lugar dela."
```

```panel
kind = "table"
title = "Livro → Java"
header = ["Ideia do livro", "Classe"]
rows = [
  ["array", "`int[]`"],
  ["array que cresce", "`ArrayList`"],
  ["tabela hash", "`HashMap`"],
  ["conjunto", "`HashSet`"],
  ["fila", "`ArrayDeque`: `addLast` / `pollFirst`"],
  ["pilha", "`ArrayDeque`: `push` / `pop`"],
  ["fila de prioridade", "`PriorityQueue`: sai o menor"],
  ["grafo", "`Map<String, List<String>>`"],
]
```

## Tipos.java

```java
import java.util.*;

public class Tipos {
    public static void main(String[] args) {
        // fila: entra no fim, sai da frente
        Deque<String> fila = new ArrayDeque<>();
        fila.addLast("Alice");
        fila.addLast("Bob");
        System.out.println("fila sai: "
            + fila.pollFirst());

        // pilha: push e pop na mesma ponta
        Deque<String> pilha = new ArrayDeque<>();
        pilha.push("prato 1");
        pilha.push("prato 2");
        System.out.println("pilha sai: "
            + pilha.pop());

        // tabela hash: nome -> preço
        Map<String, Double> precos = new HashMap<>();
        precos.put("maçã", 0.67);
        System.out.println("ovo: "
            + precos.getOrDefault("ovo", 0.0));

        // coleção guarda objeto: Integer
        List<Integer> notas = new ArrayList<>();
        notas.add(42);
        int primeiro = notas.get(0);
        System.out.println("nota: " + primeiro);
    }
}
```

```output
fila sai: Alice
pilha sai: prato 2
ovo: 0.0
nota: 42
```

```notes
15 = "`push` põe na frente, igual a `addFirst`."
23 = "Chave ausente: devolve o padrão em vez de null."
27 = "Autoboxing: o `int` vira `Integer` sozinho."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Mesmo objeto ou mesmo valor

- Num objeto, == pergunta "é o mesmo objeto?" e equals pergunta "tem o mesmo valor?". Só num primitivo o == compara valor.
- Uma String que vem de fora (request, Scanner, banco) é um objeto novo: == dá false com o mesmo texto.
- Integer e Long têm cache de -128 a 127: o == passa com id 42 no teste e quebra com 128 em produção. Uso equals ou Objects.equals.
- Um record ganha equals e hashCode por valor e serve de chave. Uma class sem eles entra duplicada no HashSet.

## ideia.md

```md
# Mesmo objeto ou mesmo valor
- Num objeto, `==` pergunta **"é o mesmo objeto?"**. `equals` pergunta **"tem o mesmo valor?"**.
- Só num primitivo (`int`, `long`) o `==` compara valor.
- String que vem de fora (request, Scanner, banco) é objeto novo: `==` dá false com o mesmo texto.
- `Integer` e `Long` têm cache de -128 a 127: o `==` passa no teste e quebra com id 128.
- `record` ganha `equals` e `hashCode` por valor: serve de chave em `HashMap` e `HashSet`.
```

```notes
4 = "Literais iguais podem dar true por acaso, e isso esconde o bug nos testes."
5 = "Cache do `Integer.valueOf`; o autoboxing passa por ele. Fora da faixa, cada valor vira um objeto novo."
```

```panel
kind = "table"
title = "O que o == compara"
caption = "`Objects.equals(a, b)` também aceita null."
header = ["Tipo", "==", "Use"]
rows = [
  ["`int`, `long`", "valor", "`==`"],
  ["`String`", "objeto", "`equals`"],
  ["`Integer`, `Long`", "objeto (cache até 127)", "`equals` ou `Objects.equals`"],
  ["`record`", "objeto", "`equals` vem pronto"],
  ["class sem `equals`", "objeto", "só identidade"],
]
```

## Igualdade.java

```java
import java.util.*;

public class Igualdade {
    record Item(String sku) {}

    static class ItemVelho {
        String sku;
        ItemVelho(String sku) { this.sku = sku; }
    }

    public static void main(String[] args) {
        Integer a = 127, b = 127;
        System.out.println("127 == 127: " + (a == b));
        Integer c = 128, d = 128;
        System.out.println("128 == 128: " + (c == d));
        System.out.println("equals: " + c.equals(d));
        Long id = 128L, dono = 128L;
        System.out.println("Objects.equals: "
            + Objects.equals(id, dono));

        Set<Item> novos = new HashSet<>();
        novos.add(new Item("A1"));
        novos.add(new Item("A1"));
        System.out.println("record: " + novos.size());

        Set<ItemVelho> velhos = new HashSet<>();
        velhos.add(new ItemVelho("A1"));
        velhos.add(new ItemVelho("A1"));
        System.out.println("class: " + velhos.size());
    }
}
```

```output
127 == 127: true
128 == 128: false
equals: true
Objects.equals: true
record: 1
class: 2
```

```notes
15 = "Dois objetos: o cache só vai até 127."
26 = "Sem `equals` e `hashCode`, o `HashSet` compara endereço."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-dono.log

{{quiz:c2-incident-1}}

# O que o compilador deixa passar

- map.get de uma chave ausente devolve null, e desembrulhar null num int dá NullPointerException. Uso getOrDefault.
- Um int vai até ~2,1 bilhões e dá a volta sem aviso. Soma e contagem em long, e Math.addExact falha em vez de mentir.
- 7 / 2 entre ints dá 3, e o double erra 0.1 + 0.2. Dinheiro é long de centavos ou BigDecimal.
- List.of e stream().toList() são imutáveis; para mexer, copio com new ArrayList<>(...).
- Remover dentro do for-each lança ConcurrentModificationException. O jeito seguro é removeIf.

## ideia.md

```md
# O que o compilador deixa passar
- `map.get` sem a chave devolve null; num `int`, vira NullPointerException. Vale para campo `Integer` de DTO (Data Transfer Object, Objeto de Transferência de Dados).
- `int` vai até 2.147.483.647 e dá a volta sem aviso: em centavos, uns R$ 21 milhões.
- `7 / 2` entre ints dá 3, e o `double` erra `0.1 + 0.2`. Dinheiro é `long` de centavos ou `BigDecimal`.
- `List.of(...)` e `stream().toList()` são imutáveis: o `add` lança UnsupportedOperationException.
- Remover dentro do for-each lança ConcurrentModificationException.
```

```notes
4 = "`0.1 + 0.2` dá 0.30000000000000004: o `double` guarda em base 2."
```

```panel
kind = "table"
title = "Erro em produção → causa → conserto"
header = ["Erro", "Causa", "Conserto"]
rows = [
  ["NullPointerException", "null desembrulhado", "`getOrDefault`"],
  ["total negativo", "`int` estourou", "`long` / `Math.addExact`"],
  ["UnsupportedOperationException", "lista imutável", "`new ArrayList<>(...)`"],
  ["ConcurrentModificationException", "remove no for-each", "`removeIf`"],
]
```

## Estouro.java

```java
public class Estouro {
    public static void main(String[] args) {
        int venda = 1_100_000_000; // centavos
        int total = venda + venda;
        System.out.println("int:  " + total);
        long certo = (long) venda + venda;
        System.out.println("long: " + certo);
        try {
            Math.addExact(venda, venda);
        } catch (ArithmeticException e) {
            System.out.println("addExact: "
                + e.getClass().getSimpleName()
                + ": " + e.getMessage());
        }
        System.out.println("7 / 2   = " + 7 / 2);
        System.out.println("7 / 2.0 = " + 7 / 2.0);
        System.out.println("0.1 + 0.2 = "
            + (0.1 + 0.2));
    }
}
```

```output
int:  -2094967296
long: 2200000000
addExact: ArithmeticException: integer overflow
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
```

```notes
4 = "Passou de 2.147.483.647, volta pelo negativo."
6 = "O cast vem antes da soma: a conta inteira roda em `long`."
9 = "Explode na hora em vez de gravar um número errado."
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-relatorio.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- A LinkedList só ganha inserindo ou removendo pelo ListIterator já parado na posição; chegar à posição i custa O(n).
- Mesmo aí costuma perder: nós espalhados saem do cache da CPU, e cada item é um objeto a mais para o coletor de lixo.
- O add do ArrayList é O(1) amortizado: o array cresce ~1,5× e as cópias ficam raras. Fila e pilha: ArrayDeque.
- TreeMap e TreeSet são árvore rubro-negra: floorKey, ceilingKey, headMap e subMap respondem faixa em O(log n). O HashMap só faz busca exata.

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, a `LinkedList` insere no meio em O(1). Mas chegar à posição i custa O(n).
- Ela só ganha inserindo pelo `ListIterator` que já está parado ali.
- Mesmo assim costuma perder: cada nó é um salto na memória, fora do cache da CPU (Central Processing Unit, Unidade Central de Processamento).
- E cada item é um objeto a mais para o GC (Garbage Collector, Coletor de Lixo) recolher.
- O `add` do `ArrayList` é O(1) amortizado: o array cresce ~1,5× e as cópias ficam raras.
```

```notes
4 = "O nome técnico é pointer chasing: seguir ponteiro por ponteiro, cada um num lugar da memória."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila ou pilha, `ArrayDeque`: O(1) nas pontas, com a mesma memória contígua."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memória", "contígua", "nós espalhados"],
  ["por item", "1 referência no array", "1 nó com valor, próximo e anterior"],
  ["ler o próximo", "já veio no cache", "salto na memória"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Faixas.java

```java
import java.util.*;

public class Faixas {
    public static void main(String[] args) {
        // peso mínimo (kg) -> preço do frete
        NavigableMap<Integer, Double> frete =
            new TreeMap<>();
        frete.put(0, 10.0);
        frete.put(5, 18.0);
        frete.put(10, 25.0);

        int faixa = frete.floorKey(7);
        System.out.println("7 kg: faixa " + faixa
            + ", R$ " + frete.get(faixa));
        System.out.println("próxima: "
            + frete.ceilingKey(7));
        System.out.println("antes de 10: "
            + frete.headMap(10));
        System.out.println("de 0 a 10: "
            + frete.subMap(0, 10));
    }
}
```

```output
7 kg: faixa 5, R$ 18.0
próxima: 10
antes de 10: {0=10.0, 5=18.0}
de 0 a 10: {0=10.0, 5=18.0}
```

```notes
12 = "A maior chave ≤ 7: a faixa que vale para 7 kg."
20 = "Inclui o início e exclui o fim."
```

```panel
kind = "table"
title = "Perguntas de faixa, O(log n)"
caption = "O `TreeMap` é uma árvore rubro-negra, sempre ordenada. O `HashMap` só responde a chave exata."
header = ["Método", "Pergunta"]
rows = [
  ["`floorKey(x)`", "a maior chave ≤ x"],
  ["`ceilingKey(x)`", "a menor chave ≥ x"],
  ["`headMap(x)`", "tudo antes de x"],
  ["`subMap(a, b)`", "de a (incluso) até b (excluso)"],
]
```
