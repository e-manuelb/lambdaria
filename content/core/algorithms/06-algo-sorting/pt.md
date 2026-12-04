+++
title = "Ordenação: seleção, quicksort e merge sort"
npc = "Arquivista Ordália"
hello = [
  "Dez mil grimórios passam por este andar, e saem todos em ordem.",
  "Eu só comparo dois por vez. O segredo é como escolho a dupla.",
]
after = "Sorteie o pivô, aprendiz. Estante já arrumada não perdoa."

[techniques.random-pivot]
name = "Pivô sorteado"
desc = "Sorteie o pivô do quicksort: com o primeiro item, uma lista já ordenada vira o pior caso, O(n²)."

[techniques.stable-sort]
name = "Ordenação estável"
desc = "Com sort estável, empates mantêm a ordem anterior: ordene pelo critério secundário e depois pelo principal."

[techniques.external-merge-sort]
name = "Merge sort externo"
desc = "Dados maiores que a memória: ordene pedaços, grave corridas no disco e intercale com um min-heap."
+++

# Contar comparações

- O computador ordena só comparando dois itens e trocando de lugar; contar comparações mede o trabalho.
- A seleção sempre faz n(n-1)/2 comparações, em ordem ou não: dobrou a lista, o trabalho fica 4 vezes maior.
- n log n é outra escala: com 1.000 itens, uns 500 mil comparações contra uns 10 mil.
- Quem só compara não fica abaixo de n log n no pior caso, porque são n! ordens possíveis. Counting e radix sort escapam usando o valor da chave.

## ideia.md

```md
# Contar comparações
- O computador só **compara** dois itens e **troca** de lugar. Contar comparações mede o trabalho.
- **Seleção**: acha o menor do que sobrou e põe na frente. Repete.
- São cerca de **n × n** olhadas: dobrou a lista, o trabalho fica **4×** maior. É O(n²).
- **n log n** é outra escala. O log conta quantas metades cabem: 1.000 → 500 → 250… ≈ 10.
- Com 1.000 itens: uns 500 mil comparações contra uns 10 mil.
```

```notes
3 = "Com 6 cartas são sempre 5 + 4 + 3 + 2 + 1 = 15 comparações."
5 = "Cada comparação é sim ou não e corta no máximo metade das n! ordens possíveis. Por isso log₂(n!) ≈ n log n é o piso de quem só compara."
```

```panel
kind = "table"
title = "Comparações, de perto"
caption = "Counting sort é O(n + k) para inteiros num intervalo pequeno, como idades de 0 a 120: conta quantos há de cada valor, sem comparar."
header = ["n", "seleção (n²/2)", "n log n"]
rows = [
  ["1.000", "~500 mil", "~10 mil"],
  ["2.000", "~2 milhões", "~22 mil"],
  ["1.000.000", "~500 bilhões", "~20 milhões"],
]
```

## Selecao.java

```java
public class Selecao {
    static long comparacoes;

    static void selecao(int[] a) {
        for (int i = 0; i < a.length - 1; i++) {
            int menor = i;
            for (int j = i + 1; j < a.length; j++) {
                comparacoes++;
                if (a[j] < a[menor]) menor = j;
            }
            int t = a[i];
            a[i] = a[menor];
            a[menor] = t;
        }
    }

    static long contar(int n) {
        int[] a = new int[n];
        for (int i = 0; i < n; i++) a[i] = i;
        comparacoes = 0;
        selecao(a); // lista JÁ em ordem
        return comparacoes;
    }

    public static void main(String[] args) {
        long mil = contar(1000), dois = contar(2000);
        System.out.println("n = 1000: " + mil);
        System.out.println("n = 2000: " + dois);
        System.out.println("dobrou n, trabalho x"
            + Math.round((double) dois / mil));
    }
}
```

```output
n = 1000: 499500
n = 2000: 1999000
dobrou n, trabalho x4
```

```notes
7 = "Roda inteiro mesmo se a lista já estiver em ordem: a seleção não percebe."
```

# O pivô decide

- Quicksort: escolho um pivô, separo menores e maiores e repito em cada lado até sobrar grupo de 0 ou 1 item.
- Pivô no meio divide em metades: log n rodadas de até n comparações, O(n log n).
- Pivô sempre no extremo, como o primeiro numa lista já ordenada, tira um item por rodada: ~n²/2 comparações e a pilha do tamanho da lista.
- Sorteio o pivô para nenhuma entrada comum cair no pior caso; em produção, uso Arrays.sort, não um quicksort feito à mão.

## ideia.md

```md
# O pivô decide
- **Quicksort**: alunos por altura. Escolho um **pivô**; os mais baixos vão para a esquerda, os mais altos para a direita.
- Repito em cada grupo até sobrar 0 ou 1 aluno: o **caso-base**.
- Pivô no meio: 100 → 50 → 25 → 13 → 7 → 4 → 2 → 1. São 7 rodadas, ~700 comparações: **O(n log n)**.
- Pivô = primeiro numa fila **já ordenada**: ninguém vai para a esquerda. 100 rodadas, ~5.000 comparações: **O(n²)**.
- Cada rodada é uma chamada esperando na **pilha**: 100 rodadas, pilha de 100.
```

```notes
5 = "Repetidos também atrapalham: os iguais ao pivô caem do mesmo lado. O `Arrays.sort` do Java tira os pivôs de uma amostra de cinco e não afunda com lista ordenada."
```

```panel
kind = "table"
title = "n = 100, lista já ordenada"
caption = "Com a lista embaralhada, os dois ficam perto."
header = ["Pivô", "Comparações", "Pilha máx."]
rows = [
  ["primeiro", "4.950", "100"],
  ["sorteado", "659", "13"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## PivoSorteado.java

```java
import java.util.Random;

public class PivoSorteado {
    static long comparacoes;
    static int pilhaMax;
    static Random sorteio = new Random(42);

    static void quick(int[] a, int ini, int fim,
                      boolean sortear, int nivel) {
        pilhaMax = Math.max(pilhaMax, nivel);
        if (ini >= fim) return;
        if (sortear) troca(a, ini,
            ini + sorteio.nextInt(fim - ini + 1));
        int pivo = a[ini], i = ini;
        for (int j = ini + 1; j <= fim; j++) {
            comparacoes++;
            if (a[j] < pivo) troca(a, ++i, j);
        }
        troca(a, ini, i);
        quick(a, ini, i - 1, sortear, nivel + 1);
        quick(a, i + 1, fim, sortear, nivel + 1);
    }

    static void troca(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
    }

    static String rodar(boolean sortear) {
        int[] a = new int[100];
        for (int i = 0; i < 100; i++) a[i] = i;
        comparacoes = 0;
        pilhaMax = 0;
        quick(a, 0, 99, sortear, 1); // JÁ ordenada
        return comparacoes + " comparações, pilha "
            + pilhaMax;
    }

    public static void main(String[] args) {
        System.out.println("100 itens já em ordem");
        System.out.println("pivô = primeiro: "
            + rodar(false));
        System.out.println("pivô sorteado:   "
            + rodar(true));
    }
}
```

```output
100 itens já em ordem
pivô = primeiro: 4950 comparações, pilha 100
pivô sorteado:   659 comparações, pilha 13
```

```notes
10 = "Cada chamada dentro de outra soma um nível. Com o pivô ruim, são 100 chamadas esperando ao mesmo tempo."
12 = "Leva o sorteado para o começo; o resto do código não muda."
```

## incidente-pilha.log

{{quiz:c2-incident-1}}

# Intercalar e o custo fixo

- Merge sort: divido ao meio até sobrar 1 item e junto duas metades ordenadas pegando sempre o menor dos topos.
- São log n níveis de junção, cada um passando por n itens: O(n log n) em qualquer entrada, com uma mesa extra do tamanho da lista.
- No empate, pego da esquerda, e a ordenação fica estável.
- Com o mesmo Big O, decide o custo de cada passo: o quicksort não copia e costuma ganhar; o merge sort ganha em garantia, estabilidade, lista ligada e dados fora da memória.

## ideia.md

```md
# Intercalar e o custo fixo
- **Merge sort**: pilha de provas. Divido ao meio até sobrar 1 prova em cada monte.
- **Intercalar**: olho o topo de dois montes ordenados e pego sempre o menor.
- São **log n** níveis de junção, cada um passando por n itens: **O(n log n) sempre**.
- Precisa de uma **mesa extra** do tamanho da lista: O(n) de memória.
- No empate, pego da esquerda: a ordenação fica **estável**.
- Mesmo Big O? Decide o **custo fixo** de cada passo. O quicksort não copia para a mesa e lê vizinhos: costuma ganhar.
```

```notes
7 = "Duas pessoas leem a mesma lista; uma espera 1 s antes de cada nome. Mesmo número de passos, tempos diferentes."
```

```panel
kind = "table"
title = "Os 4 eixos que o entrevistador quer"
caption = "A inserção é quase O(n) em lista quase em ordem: por isso ela vive dentro dos sorts profissionais."
header = ["", "Média", "Pior caso", "Memória extra", "Estável"]
rows = [
  ["quicksort sorteado", "n log n", "n², quase impossível", "só a pilha", "não"],
  ["merge sort", "n log n", "n log n", "O(n)", "sim"],
  ["seleção", "n²", "n²", "nenhuma", "não"],
  ["inserção", "n²", "n²", "nenhuma", "sim"],
]
```

## MergeSort.java

```java
import java.util.*;

public class MergeSort {
    static long escritas;

    static void mergeSort(int[] a, int[] mesa,
                          int ini, int fim) {
        if (fim <= ini) return; // 1 item
        int meio = (ini + fim) / 2;
        mergeSort(a, mesa, ini, meio);
        mergeSort(a, mesa, meio + 1, fim);
        intercala(a, mesa, ini, meio, fim);
    }

    static void intercala(int[] a, int[] mesa,
                          int ini, int meio, int fim) {
        for (int k = ini; k <= fim; k++) {
            mesa[k] = a[k]; // copia para a mesa
            escritas++;
        }
        int i = ini, j = meio + 1;
        for (int k = ini; k <= fim; k++) {
            escritas++;
            if (i > meio) a[k] = mesa[j++];
            else if (j > fim) a[k] = mesa[i++];
            else if (mesa[j] < mesa[i])
                a[k] = mesa[j++];
            else a[k] = mesa[i++]; // empate: esquerda
        }
    }

    static Random sorteio = new Random(42);

    static void quick(int[] a, int ini, int fim) {
        if (ini >= fim) return;
        troca(a, ini,
            ini + sorteio.nextInt(fim - ini + 1));
        int pivo = a[ini], i = ini;
        for (int j = ini + 1; j <= fim; j++)
            if (a[j] < pivo) troca(a, ++i, j);
        troca(a, ini, i);
        quick(a, ini, i - 1);
        quick(a, i + 1, fim);
    }

    static void troca(int[] a, int x, int y) {
        int t = a[x]; a[x] = a[y]; a[y] = t;
        escritas += 2;
    }

    public static void main(String[] args) {
        int[] oito = {38, 27, 43, 3, 9, 82, 10, 3};
        mergeSort(oito, new int[8], 0, 7);
        System.out.println(Arrays.toString(oito));

        int[] m = new int[2000];
        for (int i = 0; i < m.length; i++) m[i] = i;
        var r = new Random(7);
        for (int i = m.length - 1; i > 0; i--)
            troca(m, i, r.nextInt(i + 1));
        int[] q = m.clone();

        escritas = 0;
        mergeSort(m, new int[m.length], 0, 1999);
        System.out.println("merge sort: " + escritas
            + " escritas");
        escritas = 0;
        quick(q, 0, 1999);
        System.out.println("quicksort:  " + escritas
            + " escritas");
    }
}
```

```output
[3, 3, 9, 10, 27, 38, 43, 82]
merge sort: 43904 escritas
quicksort:  28672 escritas
```

```notes
18 = "Cada nível copia n itens para a mesa e de volta: é aqui que mora o custo fixo."
28 = "É isso que faz o merge sort estável: no empate, o da esquerda, que veio antes, sai primeiro."
```

```panel
kind = "bars"
title = "Escritas na mesma lista de 2.000 embaralhada"
caption = "Uma troca conta 2 escritas. O merge sort copia e devolve cada item em cada um dos ~11 níveis, em qualquer entrada."
items = [
  { label = "merge sort", value = 43904.0, color = "erro", text = "43.904" },
  { label = "quicksort sorteado", value = 28672.0, color = "ok", text = "28.672" },
]
```

# Ordenar no backend Java

- Arrays.sort(int[]) usa quicksort de dois pivôs, instável. Tanto faz: int iguais não se distinguem.
- List.sort, Collections.sort e Arrays.sort(Object[]) usam o TimSort: merge sort estável.
- Com sort estável, ordeno pelo secundário e depois pelo principal, ou uso thenComparing.
- ORDER BY sem desempate único: a paginação repete ou pula itens. Ponho o id no fim.
- Sort maior que o work_mem vai para o disco; com LIMIT, o PostgreSQL usa top-N heapsort.

## ideia.md

```md
# Dois algoritmos no mesmo Arrays.sort
- **Primitivos** (`int[]`, `long[]`): quicksort de dois pivôs. Rápido, no lugar, **instável**.
- **Objetos**: **TimSort**, merge sort **estável**, perto de O(n) em lista quase ordenada.
- **Estável**: e-mails por remetente, depois por data. No mesmo dia, seguem por remetente.
- Duas passadas: critério **secundário** antes, **principal** depois.
```

```notes
2 = "Tanto faz: ninguém sabe se dois 7 trocaram de lugar."
```

```panel
kind = "table"
title = "Qual sort roda"
header = ["Chamada", "Algoritmo", "Estável?"]
rows = [
  ["`Arrays.sort(int[])`", "quicksort de dois pivôs", "não"],
  ["`Arrays.sort(Object[])`", "TimSort", "sim"],
  ["`List.sort`, `Collections.sort`", "TimSort", "sim"],
]
```

## Pedidos.java

```java
import java.util.*;

public class Pedidos {
    record Pedido(String cliente, int dia) {}

    public static void main(String[] args) {
        var pedidos = new ArrayList<>(List.of(
            new Pedido("Bia", 12),
            new Pedido("Ana", 9),
            new Pedido("Bia", 3),
            new Pedido("Ana", 15),
            new Pedido("Caio", 1)));

        pedidos.sort(Comparator
            .comparing(Pedido::cliente)
            .thenComparingInt(Pedido::dia));

        for (var p : pedidos)
            System.out.println(p.cliente()
                + " dia " + p.dia());
    }
}
```

```output
Ana dia 9
Ana dia 15
Bia dia 3
Bia dia 12
Caio dia 1
```

```notes
14 = "`List.sort` é TimSort: estável."
16 = "Desempate explícito, sem depender de estabilidade. No banco, ORDER BY sem desempate devolve os empatados em ordem qualquer, que muda entre consultas."
```

## incidente-paginacao.log

{{quiz:c4-incident-1}}

## incidente-explain.log

{{quiz:c4-incident-2}}

# Mais fundo: o que o entrevistador cava

- Sorts de verdade escolhem o pivô por amostra, como a mediana de três; o introsort troca para heapsort quando a pilha passa de um limite proporcional a log n.
- Regra de pivô fixa e conhecida é alavanca de ataque: quem controla a entrada monta o caso quadrático e queima CPU.
- 100 GB com 8 GB de memória: ordeno pedaços, gravo corridas e intercalo k corridas com um min-heap, O(N log k) de CPU, mas o disco domina.
- Em várias máquinas, cada uma ordena a sua parte, os dados são redistribuídos por faixa de chave e cada uma intercala a sua: é o shuffle do MapReduce e do Spark.

## pivos.md

```md
# Como os sorts de verdade escolhem o pivô
- **Mediana de três**: olha o primeiro, o do meio e o último e usa o do meio. Numa lista ordenada, dá o meio exato.
- Sorteio e mediana não garantem nada: azar ou entrada montada ainda descem fundo.
- **Introsort**: quicksort que vigia a pilha. Passou de um limite proporcional a log n, troca para **heapsort** naquela parte.
- O `Arrays.sort` de primitivos escolhe dois pivôs entre cinco amostras e também cai para heapsort.
- Pivô fixo e conhecido é alavanca: o atacante monta a entrada quadrática e queima **CPU** (Central Processing Unit, Unidade Central de Processamento). É negação de serviço.
- O quicksort ganha por **localidade de cache**.
- O merge sort ganha em **lista ligada** e em dados que não cabem na memória.
```

```notes
4 = "Heapsort monta um heap e tira um item por vez: sempre O(n log n), mas com custo fixo maior que o quicksort."
7 = "O processador traz a memória em blocos; quem lê vizinhos aproveita o bloco inteiro."
8 = "Sem posição numerada, não dá para pular ao meio nem trocar por índice. Intercalar é só religar ponteiros."
```

## MergeK.java

```java
import java.util.*;

public class MergeK {
    record Topo(int valor, int corrida) {}

    public static void main(String[] args) {
        int[][] corridas = {     // já no disco
            {3, 17, 40}, {1, 8, 22, 50},
            {5, 9}, {2, 30, 31}};
        int[] prox = new int[corridas.length];
        var heap = new PriorityQueue<Topo>(
            Comparator.comparingInt(Topo::valor));
        for (int c = 0; c < corridas.length; c++) {
            heap.offer(new Topo(corridas[c][0], c));
            prox[c] = 1;
        }

        var saida = new ArrayList<Integer>();
        while (!heap.isEmpty()) {
            Topo t = heap.poll();
            saida.add(t.valor());
            int c = t.corrida();
            if (prox[c] < corridas[c].length)
                heap.offer(new Topo(
                    corridas[c][prox[c]++], c));
        }
        System.out.println(saida);
        System.out.println(saida.size()
            + " itens passaram pelo heap de "
            + corridas.length);
    }
}
```

```output
[1, 2, 3, 5, 8, 9, 17, 22, 30, 31, 40, 50]
12 itens passaram pelo heap de 4
```

```notes
11 = "O heap tem só k itens: cada passagem custa log k, não log N."
20 = "Tira o menor; abaixo, repõe o próximo da mesma corrida."
```

```panel
kind = "list"
title = "Ordenar 100 GB com 8 GB de memória"
items = [
  "Fase 1: lê pedaços que cabem, ordena e grava cada um. É uma **corrida**.",
  "Fase 2: intercala as k corridas com um min-heap: O(N log k) de CPU.",
  "O disco domina: tudo é lido e gravado de novo.",
  "Buffer para cada corrida: uma passada. Corridas demais: várias, cada uma relendo tudo.",
  "Várias máquinas: cada uma ordena a sua parte, redistribui por faixa de chave e intercala a sua faixa.",
]
```
