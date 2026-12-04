+++
title = "Arrays e listas encadeadas"
npc = "Mestre Gaveteiro"
hello = [
  "Cada gaveta deste andar tem um número. Eu sei onde está cada uma.",
  "Uns guardam tudo lado a lado. Outros espalham e deixam setas. Os dois têm preço.",
]
after = "Ler é com o array. Inserir sem empurrar ninguém é com as setas. Escolha bem."

[techniques.adjacent-slots]
name = "Gavetas vizinhas"
desc = "Array lê qualquer posição em O(1), mas inserir no começo empurra todos os itens: O(n)."

[techniques.follow-pointers]
name = "Percorrer pela seta"
desc = "Na lista encadeada, ir à posição i custa i saltos; percorra seguindo a seta, sem ler por índice."

[techniques.tortoise-and-hare]
name = "Tartaruga e lebre"
desc = "Um ponteiro anda 1 nó, o outro anda 2: acha o meio e detecta ciclo sem memória extra."
+++

# Lado a lado ou com setas

- No array, o item i fica em base + i × tamanho do item: uma conta só, por isso ler qualquer posição é O(1).
- Na lista encadeada cada nó só conhece o próximo: chegar à posição i custa i saltos, O(n).
- Pôr no começo: o array empurra todos, O(n); a lista muda uma seta, O(1). Mas só com o nó na mão.
- A pesquisa binária precisa pular direto para o meio, então só funciona bem em array.

## ideia.md

```md
# Lado a lado ou com setas
- **Array**: itens em gavetas vizinhas, todos do mesmo tamanho.
- O item i fica em `endereço = base + i × tamanho`: uma conta, **O(1)** para ler qualquer posição.
- **Lista encadeada**: cada **nó** guarda o item e uma seta, o endereço do próximo.
- Para chegar à posição i, sigo i setas: **O(n)**.
- Pôr no começo: o array empurra todos, O(n). A lista muda uma seta, O(1).
```

```notes
3 = "Todos os itens têm o mesmo tamanho; por isso o array tem um tipo só."
5 = "Em Java, a lista encadeada é a `LinkedList`: cada `get(i)` sai de uma ponta e segue as setas até i."
6 = "O(1) para inserir só vale com o nó na mão; achar o lugar ainda custa os saltos."
```

```panel
kind = "table"
title = "Quanto custa cada tarefa"
caption = "No meio, a lista também é O(n): paga para chegar."
header = ["Tarefa", "Array", "Lista"]
rows = [
  ["ler a posição i", "O(1)", "O(n)"],
  ["inserir no começo", "O(n)", "O(1)"],
  ["inserir no meio", "O(n)", "O(n)"],
  ["inserir no fim", "O(1) se há lugar", "O(1) com ponteiro de fim"],
  ["pesquisa binária", "O(log n)", "não serve"],
]
```

## Gavetas.java

```java
public class Gavetas {
    static class No {
        String item; No proximo;
        No(String item, No proximo) {
            this.item = item; this.proximo = proximo;
        }
    }

    public static void main(String[] args) {
        // array: inserir no início empurra todos
        String[] arr = {"café", "pão", "ovos", null};
        int empurroes = 0;
        for (int i = 2; i >= 0; i--) {
            arr[i + 1] = arr[i];
            empurroes++;
        }
        arr[0] = "leite";
        System.out.println("array: " + empurroes
            + " empurrões, arr[2] = " + arr[2]);

        // lista: inserir no início muda 1 seta
        No inicio = new No("café",
            new No("pão", new No("ovos", null)));
        inicio = new No("leite", inicio);

        // ler a posição 2: seguir as setas
        No atual = inicio;
        int saltos = 0;
        for (int i = 0; i < 2; i++) {
            atual = atual.proximo;
            saltos++;
        }
        System.out.println("lista: 1 seta, "
            + saltos + " saltos até " + atual.item);
    }
}
```

```output
array: 3 empurrões, arr[2] = pão
lista: 1 seta, 2 saltos até pão
```

```notes
13 = "De trás para frente, senão um item apaga o vizinho."
24 = "O novo aponta para o antigo primeiro: ninguém sai do lugar."
```

## armadilha.java

{{quiz:c1-trap-1}}

# O ArrayList por dentro

- ArrayList cheio cresce ~1,5 vez e copia tudo; por ser geométrico, o add no fim é O(1) amortizado.
- Crescer de 10 em 10 daria O(n) por add; sabendo o tamanho, new ArrayList<>(n) evita as cópias.
- remove(0) num ArrayList empurra todos: fila nele vira O(n²). Fila e pilha em Java é ArrayDeque, O(1) nas duas pontas.
- No dia a dia, ArrayList ou ArrayDeque: com Big O empatado, o array ganha no cache.

## ideia.md

```md
# O ArrayList por dentro
- Um **array** e dois números: tamanho (itens) e capacidade (gavetas).
- Cheio? Array **~1,5×** maior e cópia de tudo: O(n), cada vez mais raro.
- Diluído entre os adds: **O(1) amortizado**.
- Sabe quantos itens vêm? `new ArrayList<>(n)` e nenhuma cópia.
- `add(0, x)` e `remove(0)` empurram todos: fila em ArrayList vira O(n²).
- **ArrayDeque**: mesa redonda. Cabeça e cauda andam, ninguém levanta. O(1) nas duas pontas.
```

```notes
7 = "A CPU (Central Processing Unit, Unidade Central de Processamento) traz 64 bytes de cada vez: o array aproveita o bloco inteiro, a lista salta de endereço a cada nó."
```

```panel
kind = "flow"
title = "ArrayDeque: o array que dá a volta"
caption = "Ninguém é empurrado: só os dois índices andam."
steps = [
  "`addLast(x)`",
  "`pollFirst()`",
  "passou da ponta do array",
  "cheio",
]
```

## Crescimento.java

```java
import java.util.Locale;

public class Crescimento {
    static final int N = 1_000_000;

    // quantas cópias até caber N itens
    static long copias(int cap, boolean geometrico) {
        long copias = 0;
        while (cap < N) {
            copias += cap; // cheio: copia tudo
            cap = geometrico
                ? cap + (cap >> 1)
                : cap + 10;
        }
        return copias;
    }

    public static void main(String[] args) {
        var br = Locale.of("pt", "BR");
        long g = copias(10, true);
        System.out.println(String.format(br,
            "geométrico: %,d cópias (%.1f por add)",
            g, (double) g / N));
        long d = copias(10, false);
        System.out.println(String.format(br,
            "de 10 em 10: %,d cópias (%,d por add)",
            d, d / N));
        System.out.println("pré-dimensionado: "
            + copias(N, true) + " cópias");
    }
}
```

```output
geométrico: 2.430.972 cópias (2,4 por add)
de 10 em 10: 49.999.500.000 cópias (49.999 por add)
pré-dimensionado: 0 cópias
```

```notes
12 = "A regra do JDK (Java Development Kit, Kit de Desenvolvimento Java): soma metade da capacidade. Cresce 50%."
13 = "Cada cópia é maior que a anterior: a soma vira n²/20."
```

```panel
kind = "table"
title = "1.000.000 de adds no fim"
caption = "Geométrico: poucas vezes n. Aritmético: n²/20."
header = ["Crescimento", "Cópias", "Por add"]
rows = [
  ["1,5× (o do JDK)", "~2,4 milhões", "2,4"],
  ["de 10 em 10", "~50 bilhões", "~50 mil"],
  ["`new ArrayList<>(1_000_000)`", "0", "0"],
]
```

## incidente-fila.log

{{quiz:c2-incident-1}}

# Mexer nas setas

- Inverter uma lista é uma passada com três referências: guardo o seguinte, viro a seta para o anterior e avanço os dois. O(n) de tempo, O(1) de memória.
- Dois ponteiros, um anda 1 nó e o outro 2: quando o rápido chega ao fim, o lento está no meio.
- Com ciclo, o rápido alcança o lento (Floyd); sem ciclo, chega a null. O(1) de memória, contra O(n) de um HashSet de visitados.
- A lista encadeada vence quando já tenho o nó na mão, como no LinkedHashMap.

## ideia.md

```md
# Mexer nas setas
- **Inverter**: cada seta passa a apontar para trás. Nenhum nó novo.
- Três papéis: `anterior`, `atual` e `seguinte`. Guardo o seguinte, viro a seta, ando os dois.
- **Lento e rápido**: um anda 1 nó, o outro 2. Rápido no fim, lento no meio.
- Com **ciclo**, o rápido alcança o lento: Floyd, tartaruga e lebre. Sem ciclo, acha null.
- A ingênua: um HashSet de visitados, O(n) de memória.
- A lista encadeada vence quando o nó já está na mão: o **LinkedHashMap**.
```

```notes
3 = "Sem o seguinte, ao virar a seta você perde o caminho para o resto."
7 = "O LinkedHashMap liga as entradas numa lista dupla: um cache LRU (Least Recently Used, Menos Recentemente Usado) move a lida para o fim em O(1)."
```

```panel
kind = "flow"
title = "Inverter café → pão → ovos"
steps = [
  "café → pão → ovos → ∅",
  "∅ ← café   pão → ovos",
  "∅ ← café ← pão   ovos",
  "∅ ← café ← pão ← ovos",
]
```

## Setas.java

```java
public class Setas {
    static class No {
        String item; No proximo;
        No(String item, No proximo) {
            this.item = item; this.proximo = proximo;
        }
    }

    static No inverter(No inicio) {
        No anterior = null, atual = inicio;
        while (atual != null) {
            No seguinte = atual.proximo;
            atual.proximo = anterior;
            anterior = atual;
            atual = seguinte;
        }
        return anterior;
    }

    static No meio(No inicio) {
        No lenta = inicio, rapida = inicio;
        while (rapida != null
                && rapida.proximo != null) {
            lenta = lenta.proximo;
            rapida = rapida.proximo.proximo;
        }
        return lenta;
    }

    static boolean temCiclo(No inicio) {
        No lenta = inicio, rapida = inicio;
        while (rapida != null
                && rapida.proximo != null) {
            lenta = lenta.proximo;
            rapida = rapida.proximo.proximo;
            if (lenta == rapida) return true;
        }
        return false;
    }

    static String mostrar(No n) {
        String s = "";
        while (n != null) {
            s += n.item + " → ";
            n = n.proximo;
        }
        return s + "∅";
    }

    public static void main(String[] args) {
        No ini = new No("café", new No("pão",
            new No("ovos", new No("leite",
                new No("suco", null)))));
        ini = inverter(ini);
        System.out.println(mostrar(ini));
        System.out.println("meio: " + meio(ini).item);
        System.out.println("ciclo? " + temCiclo(ini));

        No ultimo = ini;
        while (ultimo.proximo != null)
            ultimo = ultimo.proximo;
        ultimo.proximo = ini.proximo; // café → leite
        System.out.println("ciclo? " + temCiclo(ini));
    }
}
```

```output
suco → leite → ovos → pão → café → ∅
meio: ovos
ciclo? false
ciclo? true
```

```notes
17 = "O antigo último é o novo início."
25 = "Anda dois: ganha um nó por passo."
32 = "Sem ciclo, o rápido acha null primeiro."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mais fundo: o preço de cada passo e onde o ciclo começa

- Inserir no meio é O(n) nas duas: o ArrayList copia em bloco com System.arraycopy; a LinkedList anda nó a nó, com um cache miss por salto.
- Por item, o ArrayList guarda uma referência de ~4 bytes; a LinkedList, um nó de ~24 bytes, um objeto a mais para o GC.
- Depois do encontro de Floyd, volto um ponteiro ao início e ando os dois de 1 em 1: eles se encontram no começo do ciclo.

## ideia.md

```md
# O preço de cada passo
- Big O conta passos, não o preço de cada passo.
- Inserir no meio é O(n) nas duas listas.
- O ArrayList empurra com `System.arraycopy`: cópia em bloco, que a CPU faz muito rápido.
- A LinkedList anda nó a nó, e cada salto pode ser um **cache miss**: ir buscar na memória principal.
- Na JVM (Java Virtual Machine, Máquina Virtual Java), o ArrayList guarda uma referência por item; a LinkedList, um objeto nó inteiro.
- Mais objetos, mais trabalho para o GC (Garbage Collector, Coletor de Lixo).
```

```notes
6 = "Referência de 4 bytes vale com compressed oops, o padrão em heaps até ~32 GB."
```

```panel
kind = "table"
title = "Por item guardado"
caption = "O item em si (um Long, uma String) custa o mesmo nas duas."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memória", "~4 B (referência)", "~24 B (nó: cabeçalho, item, próximo, anterior)"],
  ["a mais", "folga de capacidade", "1 objeto por item para o GC"],
  ["inserir no meio", "O(n), cópia em bloco", "O(n), um salto por nó"],
]
```

## incidente-heap.log

{{quiz:c4-incident-1}}

## ciclo.md

```md
# Onde o ciclo começa
- `a`: do início ao começo do ciclo. `b`: do começo ao encontro. `c`: do encontro de volta ao começo.
- No encontro, o lento andou `a + b`; o rápido, o dobro: `2(a + b)`.
- A diferença, `a + b`, são voltas inteiras: `a + b = k(b + c)`, logo `a = c + (k − 1)` voltas.
- Volto um ponteiro ao início e ando os dois de 1 em 1: após `a` passos, os dois estão no começo do ciclo.
```

```notes
5 = "Quem ficou no encontro anda c e mais voltas inteiras: chega ao mesmo nó que quem saiu do início."
```

```panel
kind = "flow"
title = "Os três trechos"
steps = [
  "início",
  "a passos",
  "b passos",
  "c passos",
]
```
