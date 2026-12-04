+++
title = "Pilha monotônica e intervalos"
npc = "Haruki, Guardião dos Tatames"
hello = [
  "Toda manhã eu distribuo as aulas pelos tatames do dojo.",
  "Uma aula acaba às 10 e outra começa às 10? Mesmo tatame, sem briga.",
]
after = "Ordene pelo início e olhe quem vaga primeiro. A agenda se arruma sozinha."

[techniques.waiting-stack]
name = "Pilha de quem espera"
desc = "Pilha monotônica de índices: quem chega maior responde e tira da pilha todos os menores do topo."

[techniques.merge-by-start]
name = "Ordenar pelo início e mesclar"
desc = "Ordene os intervalos pelo início e estenda o bloco com o maior dos fins enquanto houver sobreposição."

[techniques.end-time-heap]
name = "Heap de fins das salas"
desc = "Heap de mínimo com o fim de cada sala ocupada: se o topo é ≤ início, a sala vagou; o tamanho final é o número de salas."
+++

# Quem espera resposta

- A pilha guarda os índices de quem ainda espera um maior à direita, em valores decrescentes do fundo ao topo.
- Quem chega maior desempilha os menores do topo e é a resposta deles. Depois entra e passa a esperar.
- Cada índice entra uma vez e sai no máximo uma: O(n) mesmo com while dentro do for.

## ideia.md

```md
# Quem espera resposta
- Uma fila de pessoas olhando para a frente: quem chega mais alto é a resposta de todos os menores que ainda esperavam.
- A pilha guarda os **índices** de quem espera, com valores decrescentes do fundo ao topo.
- Chegou um maior? Desempilhe os menores do topo, enquanto o `while` valer. Depois ele entra e passa a esperar.
- Quem sobra no fim não tem resposta (-1 ou 0).
- No enunciado: "próximo maior", "quantos dias até", "span".
```

```notes
4 = "Um while pode tirar vários de uma vez, mas cada índice só sai uma vez na vida."
```

```panel
kind = "table"
title = "Passo a passo para [2, 1, 5, 3, 4, 7, 1]"
caption = "O 5 e o 7 derrubam dois de uma vez. Mesmo assim, cada índice sai uma vez só."
header = ["Lido", "Pilha depois (índices)", "Saiu, com resposta"]
rows = [
  ["2", "[0]", "-"],
  ["1", "[0, 1]", "-"],
  ["5", "[2]", "índices 1 e 0: resposta 5"],
  ["3", "[2, 3]", "-"],
  ["4", "[2, 4]", "índice 3: resposta 4"],
  ["7", "[5]", "índices 4 e 2: resposta 7"],
  ["1", "[5, 6]", "-"],
  ["fim", "-", "índices 5 e 6: sem resposta"],
]
```

## Temperaturas.java

```java
import java.util.*;

public class Temperaturas {
    static int ops = 0; // pushes + pops

    // dias até esquentar: a pilha guarda quem espera
    static int[] esperar(int[] t) {
        int[] resp = new int[t.length];
        Deque<Integer> pilha = new ArrayDeque<>();
        for (int i = 0; i < t.length; i++) {
            while (!pilha.isEmpty()
                    && t[pilha.peek()] < t[i]) {
                int j = pilha.pop();
                resp[j] = i - j;
                ops++;
            }
            pilha.push(i);
            ops++;
        }
        return resp;
    }

    public static void main(String[] args) {
        int[] t = {73, 74, 75, 71, 69, 72, 76, 73};
        System.out.println(Arrays.toString(esperar(t)));
        System.out.println("operações de pilha: " + ops
            + " (n = " + t.length
            + ", máx. 2n = " + 2 * t.length + ")");
    }
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
operações de pilha: 14 (n = 8, máx. 2n = 16)
```

```notes
9 = "Stack é sincronizada e legada; o Javadoc recomenda ArrayDeque, que não aceita null."
14 = "Por isso a pilha guarda índice: a resposta é uma distância."
```

```panel
kind = "list"
title = "A conta"
items = [
  "Cada um dos n índices entra uma vez (push) e sai no máximo uma (pop).",
  "Total: no máximo **2n** operações, **O(n)** amortizado.",
  "Memória O(n) no pior caso: num array decrescente ninguém sai e a pilha fica inteira.",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# Até onde a barra se estende

- Próximo menor pede pilha crescente: a barra do topo sai quando chega uma menor ou igual.
- No pop já se sabem os dois limites: direito = i, esquerdo = o novo topo (ou -1). Área = altura x (i - esquerda - 1).
- Uma barra de altura 0 no fim esvazia a pilha. São n pushes, n pops e n áreas: O(n).

## ideia.md

```md
# Até onde a barra se estende
- Procura maior: pilha decrescente. Procura menor (histograma): pilha **crescente**.
- A barra do topo sai quando chega uma menor ou igual. Nesse instante já se sabem os dois limites.
- Direito = `i`. Esquerdo = o novo topo depois do pop, ou -1 se a pilha esvaziou.
- **Área = altura x (i - esquerda - 1).**
- Uma barra de altura 0 no fim (`i == n`) esvazia a pilha sem código duplicado.
```

```panel
kind = "flow"
title = "Histograma [2, 1, 5, 6, 2, 3]: chega o índice 4 (altura 2)"
steps = [
  "Pilha antes: [1, 2, 3], alturas 1, 5, 6",
  "Sai o 6 (índice 3)",
  "Sai o 5 (índice 2)",
  "Altura 1 não é maior que 2: o índice 4 entra. Pilha [1, 4]",
]
```

## Histograma.java

```java
import java.util.*;

public class Histograma {
    static int largestRectangleArea(int[] h) {
        Deque<Integer> pilha = new ArrayDeque<>();
        int melhor = 0;
        for (int i = 0; i <= h.length; i++) {
            // i == n vale altura 0: esvazia a pilha
            int atual = i == h.length ? 0 : h[i];
            while (!pilha.isEmpty()
                    && h[pilha.peek()] >= atual) {
                int altura = h[pilha.pop()];
                int esquerda =
                    pilha.isEmpty() ? -1 : pilha.peek();
                melhor = Math.max(melhor,
                    altura * (i - esquerda - 1));
            }
            pilha.push(i);
        }
        return melhor;
    }

    public static void main(String[] args) {
        System.out.println(largestRectangleArea(
            new int[] {2, 1, 5, 6, 2, 3}));
        System.out.println(largestRectangleArea(
            new int[] {2, 4}));
        System.out.println(largestRectangleArea(
            new int[] {3, 3, 3}));
    }
}
```

```output
10
4
9
```

```notes
9 = "i == n vale altura 0: derruba todo mundo que sobrou."
13 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Ordenar pelo início e mesclar

- Ordenado pelo início, um intervalo só pode sobrepor o último bloco da saída.
- Sobrepõe se atual.inicio <= ultimo.fim, e o fim vira o max dos dois: ordenar pelo início não ordena os fins.
- Custo O(n log n) pela ordenação. Uso comparingInt (a subtração estoura), ordeno uma cópia e pergunto se encostar junta.

## ideia.md

```md
# Ordenar pelo início e mesclar
- A agenda impressa em ordem de início: só o último bloco da saída pode sobrepor o atual.
- Sobrepõe se `atual.inicio <= ultimo.fim`.
- Então o fim vira `max(ultimo.fim, atual.fim)`.
- [1, 10] seguido de [2, 3] continua [1, 10].
- Custo: a ordenação, O(n log n), mais O(n) de saída.
```

```notes
4 = "Ordenar pelo início não ordena os fins."
```

```panel
kind = "table"
title = "O enunciado diz / Pense em"
header = ["O enunciado diz", "Pense em"]
rows = [
  ["\"Junte os intervalos\"", "ordenar pelo início"],
  ["\"Insira um intervalo\"", "ordenar pelo início"],
  ["\"Quantos ao mesmo tempo\", \"salas\", \"carros no pico\"", "heap de fins ou +1/-1 (cap. 4)"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## Manutencao.java

```java
import java.util.*;

public class Manutencao {
    // faixas [inicio, fim]
    static int[][] merge(int[][] intervals) {
        int[][] a = intervals.clone();
        Arrays.sort(a,
            Comparator.comparingInt(x -> x[0]));
        List<int[]> out = new ArrayList<>();
        for (int[] iv : a) {
            int[] ult =
                out.isEmpty() ? null : out.getLast();
            if (ult != null && iv[0] <= ult[1])
                ult[1] = Math.max(ult[1], iv[1]);
            else
                out.add(new int[] {iv[0], iv[1]});
        }
        return out.toArray(new int[0][]);
    }

    public static void main(String[] args) {
        int[][] in = {{8, 10}, {1, 3}, {2, 6}, {15, 18},
                      {17, 20}};
        System.out.println(
            Arrays.deepToString(merge(in)));
        System.out.println("encostados "
            + Arrays.deepToString(
                merge(new int[][] {{1, 4}, {4, 5}})));
        System.out.println("contido "
            + Arrays.deepToString(
                merge(new int[][] {{1, 10}, {2, 3}})));
        System.out.println("entrada: "
            + Arrays.deepToString(in));
    }
}
```

```output
[[1, 6], [8, 10], [15, 20]]
encostados [[1, 5]]
contido [[1, 10]]
entrada: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
6 = "Arrays.sort reordena o array de quem chamou. Ordene uma cópia."
8 = "comparingInt compara sem subtrair. O atalho a[0] - b[0] passa do limite do int com valores grandes de sinais opostos."
13 = "<= junta os que se encostam; com < eles ficam separados: é decisão do negócio, pergunte."
```

```panel
kind = "text"
title = "Onde isso aparece"
lines = [
  "Um painel de status mostra \"indisponível de 02:00 a 04:30\" em vez de cinco linhas de manutenção.",
]
```

```panel
kind = "list"
title = "Em produção"
items = [
  "`ORDER BY inicio` no banco já entrega ordenado: o merge vira uma passada só.",
]
```

# Quantas salas ao mesmo tempo

- "Quantos ao mesmo tempo" é o pico de sobreposição: ordeno por início e guardo num min-heap o fim de cada sala ocupada.
- Se o menor fim é <= o início da reunião, a sala vagou (poll). Sempre offer do fim atual. O tamanho do heap é a resposta: O(n log n).
- O heap só responde "qual é o menor fim?": dois arrays ordenados ou eventos +1/-1 servem igual.
- Em produção, checar e depois gravar corre entre pedidos: a regra mora no banco.

## ideia.md

```md
# Quantas salas ao mesmo tempo
- A recepcionista só pergunta: "alguma sala já vagou?"
- Heap com o fim de cada sala ocupada. O topo é a que vaga primeiro.
- Topo <= início da reunião? Vagou: reaproveita. Senão, o heap cresce.
- Convenção [início, fim): quem termina às 10 libera a sala para quem começa às 10.
- Sem heap: inícios e fins em dois arrays ordenados, dois ponteiros.
```

```panel
kind = "flow"
title = "Heap para [[0, 30], [5, 10], [15, 20], [10, 15]]"
steps = [
  "{30}",
  "{10, 30}",
  "{15, 30}",
  "{20, 30}",
  "Tamanho final: 2 salas",
]
```

## Tatames.java

```java
import java.util.*;

public class Tatames {
    // heap com o fim de cada aula em curso
    static int tatames(int[][] aulas) {
        int[][] a = aulas.clone();
        Arrays.sort(a,
            Comparator.comparingInt(x -> x[0]));
        var fins = new PriorityQueue<Integer>();
        for (int[] x : a) {
            if (!fins.isEmpty() && fins.peek() <= x[0])
                fins.poll(); // o que vaga primeiro vagou
            fins.offer(x[1]);
        }
        return fins.size();
    }

    // sem heap: inícios e fins em arrays ordenados
    static int minRoomsDoisArrays(int[][] iv) {
        int n = iv.length;
        int[] ini = new int[n], fim = new int[n];
        for (int i = 0; i < n; i++) {
            ini[i] = iv[i][0];
            fim[i] = iv[i][1];
        }
        Arrays.sort(ini);
        Arrays.sort(fim);
        int salas = 0, j = 0;
        for (int s : ini) {
            if (s >= fim[j]) j++;
            else salas++;
        }
        return salas;
    }

    public static void main(String[] args) {
        int[][] aulas = {{0, 30}, {5, 10}, {15, 20},
                         {10, 15}};
        System.out.println("tatames: " + tatames(aulas));
        int[][] encostadas = {{1, 5}, {5, 9}};
        System.out.println("encostadas: "
            + tatames(encostadas));
        System.out.println("dois arrays: "
            + minRoomsDoisArrays(aulas));
    }
}
```

```output
tatames: 2
encostadas: 1
dois arrays: 2
```

```notes
11 = "A sala que vaga primeiro já vagou: reaproveita."
30 = "Não importa qual reunião terminou em fim[j], só que alguma terminou."
```

## incidente-reserva.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Circular: 2n voltas com i % n, e só a 1ª empilha. Com <= no while, um igual também responde.
- Em fluxo, cada item da pilha leva (preço, span). Para devolver qual sala, dois heaps.
- Reservas o dia todo: TreeMap por sala com floorEntry e ceilingEntry. Só o banco impede a corrida.

## Span.java

```java
import java.util.*;

public class Span {
    static int[] nextGreaterCircular(int[] nums) {
        int n = nums.length;
        int[] resp = new int[n];
        Arrays.fill(resp, -1);
        Deque<Integer> pilha = new ArrayDeque<>();
        for (int i = 0; i < 2 * n; i++) {
            int v = nums[i % n];
            while (!pilha.isEmpty()
                    && nums[pilha.peek()] < v)
                resp[pilha.pop()] = v;
            if (i < n) pilha.push(i);
        }
        return resp;
    }

    static class StockSpanner {
        private final Deque<int[]> pilha =
            new ArrayDeque<>(); // {preço, span}

        int next(int preco) {
            int span = 1;
            while (!pilha.isEmpty()
                    && pilha.peek()[0] <= preco)
                span += pilha.pop()[1];
            pilha.push(new int[] {preco, span});
            return span;
        }
    }

    public static void main(String[] args) {
        var s = new StockSpanner();
        var sb = new StringBuilder("spans:");
        int[] precos = {100, 80, 60, 70, 60, 75, 85};
        for (int p : precos)
            sb.append(' ').append(s.next(p));
        System.out.println(sb);
        System.out.println("circular: " + Arrays.toString(
            nextGreaterCircular(new int[] {1, 2, 1})));
    }
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
14 = "Só a 1ª volta empilha: cada índice continua entrando uma vez."
26 = "Aqui é <= de propósito: o span conta dias menores OU IGUAIS."
27 = "Os dias que ele cobria também são cobertos pelo novo."
```

## ideia.md

```md
# O que vem depois do problema base
- **Circular:** `i` de 0 a 2n - 1 com `i % n`. Só a 1ª volta empilha; a 2ª só desempilha quem achou um maior no começo do array.
- **< ou <=:** a única linha que decide os repetidos.
- **Fluxo:** a pilha guarda (preço, span). Quem sai soma o span ao novo.
- **Qual sala:** dois heaps, livres por número e ocupadas por (fim, número).
- **Reservas:** TreeMap por sala, vizinhos em O(log n).
```

```panel
kind = "table"
title = "Ele pergunta / Você responde em uma frase"
header = ["Ele pergunta", "Você responde"]
rows = [
  ["Dá para fazer sem heap?", "Inícios e fins em dois arrays ordenados e dois ponteiros."],
  ["Qual sala cada reunião recebe?", "Dois heaps: livres por número, ocupadas por (fim, número)."],
  ["E num sistema de reservas?", "TreeMap por sala, floorEntry e ceilingEntry, e a regra no banco."],
  ["E o merge em fluxo?", "TreeMap por início, floorKey e ceilingKey, juntando só os vizinhos afetados."],
]
```

## Agenda.java

```java
import java.util.*;

public class Agenda {
    // uma sala: início -> fim, em minutos
    static boolean reservar(
            TreeMap<Integer, Integer> sala,
            int s, int e) {
        var antes = sala.floorEntry(s);
        if (antes != null && antes.getValue() > s)
            return false;
        var depois = sala.ceilingEntry(s);
        if (depois != null && depois.getKey() < e)
            return false;
        sala.put(s, e);
        return true;
    }

    static String hm(int m) {
        return m % 60 == 0 ? "" + m / 60
            : m / 60 + ":" + m % 60;
    }

    public static void main(String[] args) {
        var sala = new TreeMap<Integer, Integer>();
        int[][] pedidos = {{600, 660}, {630, 690},
                           {660, 720}};
        for (int[] p : pedidos)
            System.out.println(
                (reservar(sala, p[0], p[1])
                    ? "reservou " : "conflito ")
                + hm(p[0]) + "-" + hm(p[1]));
    }
}
```

```output
reservou 10-11
conflito 10:30-11:30
reservou 11-12
```

```panel
kind = "text"
title = "A regra no banco, em SQL (Structured Query Language, Linguagem de Consulta Estruturada)"
caption = "O TreeMap acha o conflito em O(log n); só o banco o impede com dois pods ao mesmo tempo. O GiST (Generalized Search Tree, Árvore de Busca Generalizada) é o índice que entende sobreposição."
lines = [
  "`CREATE EXTENSION IF NOT EXISTS btree_gist;`",
  "`CREATE TABLE reserva (`",
  "`  id bigserial PRIMARY KEY,`",
  "`  sala_id int NOT NULL,`",
  "`  periodo tstzrange NOT NULL,`",
  "`  EXCLUDE USING gist (sala_id WITH =, periodo WITH &&)`",
  "`);`",
]
```
