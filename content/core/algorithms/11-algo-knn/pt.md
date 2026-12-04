+++
title = "K-vizinhos mais próximos"
npc = "Jardineira Pomona"
hello = [
  "Laranja ou toranja? Na minha estufa, quem decide são as vizinhas.",
  "Mas cuidado com a régua: medir em mm em vez de cm muda tudo.",
]
after = "Normalize antes de medir. As frutas da estufa agradecem."

[techniques.normalize-scale]
name = "Normalizar as características"
desc = "Põe cada característica de 0 a 1 para nenhuma mandar sozinha na distância."

[techniques.max-heap-k]
name = "Heap de máximo dos K"
desc = "Fila de tamanho K com o mais distante no topo: acha os K mais próximos em O(n log K)."

[techniques.no-leakage]
name = "Só dado da hora da previsão"
desc = "Toda característica precisa existir no momento de prever; senão o modelo brilha no teste e falha em produção."
+++

# Pergunte aos vizinhos

- O KNN descreve cada coisa com números, mede a distância e deixa os K mais próximos decidirem.
- Classificar é os vizinhos votarem; regressão é tirar a média deles, como os 218,75 pães da padaria com K = 4.
- K = 1 copia o vizinho esquisito, K grande apaga o detalhe e dá a classe mais comum; K pequeno e ímpar é o ponto de partida.
- Não existe treino: guardar o exemplo é aprender, e todo o custo fica na consulta.

## ideia.md

```md
# Pergunte aos vizinhos
**KNN** (K-Nearest Neighbors, K Vizinhos Mais Próximos): decide sobre algo novo pelos K exemplos mais parecidos.
**Característica** é um número que descreve a coisa: tamanho em cm, vermelhidão de 0 a 10.
**Distância euclidiana** = √(soma das diferenças ao quadrado). Menor é mais parecido.
Os K mais perto **votam** (classificação) ou dão a **média** (regressão).
Não há treino: guardar o exemplo já é aprender.
```

```notes
4 = "A(2,2) e C(5,6): 3 para o lado e 4 para cima. 9 + 16 = 25, raiz 5."
5 = "Com duas classes, K ímpar evita empate."
```

```panel
kind = "table"
title = "Votar ou tirar média"
header = ["Tipo", "Pergunta", "K vizinhos", "Resposta"]
rows = [
  ["Classificação", "fruta (10,4 cm; 5,4)", "4 laranjas × 1 toranja", "laranja"],
  ["Regressão", "hoje: clima 4, fim de semana, sem jogo", "(300 + 150 + 225 + 200) / 4", "218,75 pães"],
]
```

## Vizinhos.java

```java
import java.util.*;

public class Vizinhos {
    record Fruta(double cm, double cor,
                 String tipo) {}

    static Fruta l(double c, double r) {
        return new Fruta(c, r, "laranja");
    }
    static Fruta t(double c, double r) {
        return new Fruta(c, r, "toranja");
    }

    static final List<Fruta> FRUTAS = List.of(
        l(9.7, 4.9), l(9.8, 5.4), l(10.8, 3.5),
        l(6.6, 4.0), l(7.3, 4.7), l(6.3, 3.8),
        l(7.5, 6.0), l(5.6, 5.0), l(6.2, 4.5),
        l(9.1, 2.2), l(7.3, 3.5), l(9.0, 3.4),
        l(9.7, 4.4), l(9.7, 2.6), t(10.2, 8.9),
        t(12.7, 4.8), t(13.4, 5.6), t(13.2, 5.6),
        t(13.5, 8.1), t(12.2, 6.8), t(14.9, 7.7),
        t(12.9, 7.0), t(11.7, 7.3), t(12.8, 6.6),
        t(12.4, 6.3), t(10.3, 6.9), t(12.7, 6.2),
        t(13.9, 7.3), l(12.2, 6.4), t(8.6, 4.6));

    static double dist(Fruta a, Fruta b) {
        double dx = a.cm() - b.cm();
        double dy = a.cor() - b.cor();
        return Math.sqrt(dx * dx + dy * dy);
    }

    static String knn(Fruta q, int k) {
        var ord = new ArrayList<>(FRUTAS);
        ord.sort(Comparator.comparingDouble(
            f -> dist(f, q)));
        int lar = 0;
        for (Fruta f : ord.subList(0, k))
            if (f.tipo().equals("laranja")) lar++;
        int tor = k - lar;
        return (lar > tor ? "laranja" : "toranja")
            + " (" + lar + "x" + tor + ")";
    }

    public static void main(String[] a) {
        var nova = new Fruta(12.0, 6.2, "?");
        for (int k : new int[] {1, 3, 5, 15})
            System.out.println("K=" + k + ": "
                + knn(nova, k));
    }
}
```

```output
K=1: laranja (1x0)
K=3: toranja (1x2)
K=5: toranja (1x4)
K=15: toranja (3x12)
```

```notes
24 = "A laranja perdida (12,2; 6,4), no meio das toranjas. A fruta nova cai colada nela."
34 = "Ordenar tudo é O(n log n). O cap. 3 faz melhor."
46 = "K=1 copiou a laranja perdida: sobreajuste. Com K=15, metade das frutas vota, inclusive as longe."
```

# A régua decide quem é vizinho

- A distância soma as diferenças, então a característica de faixa maior manda: trocar cm por mm muda o vizinho, se eu não normalizar.
- Normalizo com min-max ou padronização; min, max e média saem do treino e são reusados na consulta.
- Euclidiana mede intensidade; cosseno mede só o padrão, por isso é o padrão para embeddings de texto.

## ideia.md

```md
# A régua decide quem é vizinho
A distância **soma** as diferenças de cada característica.
Quem tem a faixa maior **domina** a soma, só porque o número é maior.
**Normalizar** dá peso justo: cada característica na mesma faixa.
Min-max: `(x - min) / (max - min)`, de 0 a 1. Padronização: `(x - média) / desvio`.
```

```notes
2 = "Manhattan soma os módulos, sem raiz. Em geral concorda com a euclidiana e tem o mesmo problema de escala."
4 = "Os min e max saem do histórico e ficam guardados: a consulta usa os mesmos, senão a régua muda a cada pedido."
```

```panel
kind = "table"
title = "Duas frutas que diferem 2 cm e 5 de vermelhidão"
header = ["Tamanho em", "Δ tamanho", "Δ cor", "Quem manda"]
rows = [
  ["cm", "2", "5", "a cor pesa mais"],
  ["mm", "20", "5", "o tamanho manda"],
  ["normalizado", "≈ 0,17", "≈ 0,56", "peso justo"],
]
```

## Escala.java

```java
import java.util.*;
import java.util.function.DoubleUnaryOperator;

public class Escala {
    // {tamanho cm, vermelhidão 0-10, 1 = laranja}
    static final double[][] F = {
        {9.7, 4.9, 1}, {9.8, 5.4, 1}, {10.8, 3.5, 1},
        {6.6, 4.0, 1}, {7.3, 4.7, 1}, {6.3, 3.8, 1},
        {7.5, 6.0, 1}, {5.6, 5.0, 1}, {6.2, 4.5, 1},
        {9.1, 2.2, 1}, {7.3, 3.5, 1}, {9.0, 3.4, 1},
        {9.7, 4.4, 1}, {9.7, 2.6, 1}, {10.2, 8.9, 0},
        {12.7, 4.8, 0}, {13.4, 5.6, 0}, {13.2, 5.6, 0},
        {13.5, 8.1, 0}, {12.2, 6.8, 0}, {14.9, 7.7, 0},
        {12.9, 7.0, 0}, {11.7, 7.3, 0}, {12.8, 6.6, 0},
        {12.4, 6.3, 0}, {10.3, 6.9, 0}, {12.7, 6.2, 0},
        {13.9, 7.3, 0}, {12.2, 6.4, 1}, {8.6, 4.6, 0},
    };

    // fx, fy: transformam cada característica
    static String knn(double[] q, int k,
            DoubleUnaryOperator fx,
            DoubleUnaryOperator fy) {
        double qx = fx.applyAsDouble(q[0]);
        double qy = fy.applyAsDouble(q[1]);
        var ord = new ArrayList<>(List.of(F));
        ord.sort(Comparator.comparingDouble(f ->
            Math.hypot(fx.applyAsDouble(f[0]) - qx,
                       fy.applyAsDouble(f[1]) - qy)));
        int lar = 0;
        for (double[] f : ord.subList(0, k))
            lar += (int) f[2];
        return (lar > k - lar ? "laranja" : "toranja")
            + " (" + lar + "x" + (k - lar) + ")";
    }

    static DoubleUnaryOperator minMax(int i) {
        double min = Double.MAX_VALUE, max = -min;
        for (double[] f : F) {
            min = Math.min(min, f[i]);
            max = Math.max(max, f[i]);
        }
        double lo = min, faixa = max - min;
        return x -> (x - lo) / faixa;
    }

    public static void main(String[] a) {
        double[] fruta = {9.0, 8.0};
        DoubleUnaryOperator igual = x -> x;
        System.out.println("cm:   " + knn(fruta, 5,
            igual, igual));
        System.out.println("mm:   " + knn(fruta, 5,
            x -> x * 10, igual));
        System.out.println("norm: " + knn(fruta, 5,
            minMax(0), minMax(1)));
    }
}
```

```output
cm:   toranja (2x3)
mm:   laranja (4x1)
norm: toranja (1x4)
```

```notes
38 = "Min e max vêm das frutas conhecidas, o histórico. A fruta da consulta passa pela mesma régua."
52 = "Nada mudou na fruta, só a unidade, e a resposta virou."
```

## incidente-similares.log

{{quiz:c2-incident-1}}

## cosseno.md

```md
# Mesmo padrão, intensidade diferente
**Cosseno** = produto escalar / (tamanho × tamanho). 1 = mesmo padrão.
Ignora a intensidade: a Pinky dá notas baixas, mas gosta das mesmas coisas.
É o padrão para **embeddings** de texto: o sentido está na direção do vetor.
```

```panel
kind = "table"
title = "Pinky, vista da Priyanka (K = 5)"
caption = "Pela régua parece longe; pelo padrão, é vizinha."
header = ["Medida", "Valor", "Posição", "Nota prevista"]
rows = [
  ["distância", "2,65", "6ª: fica de fora", "4,20"],
  ["cosseno", "0,986", "4ª: entra", "3,80"],
]
```

# Os K melhores sem ordenar tudo

- Cada consulta mede n distâncias em d dimensões, O(n·d), sem fase de treino: o KNN é um aprendiz preguiçoso.
- Para os K menores, um heap de máximo de tamanho K, com o pior dos melhores no topo: O(n log K) de tempo e O(K) de memória.
- Comparo a distância ao quadrado, porque a raiz não muda a ordem; e o PriorityQueue do Java é de mínimo, então inverto o comparador.

## ideia.md

```md
# Os K melhores sem ordenar tudo
Cada consulta mede todas as distâncias: **O(n·d)**. Não há treino; o custo fica na pergunta.
Ordenar tudo, O(n log n), é desperdício: você só quer os K menores.
**Heap de máximo** de tamanho K: `offer` cada um; passou de K, `poll`.
Compare a **distância ao quadrado**: a raiz não muda a ordem.
```

```notes
2 = "20 mil produtos × 16 características ≈ 320 mil contas: cabe num pedido. Dezenas de milhões de vetores, não."
4 = "Topo = o mais distante entre os escolhidos: é barato descobrir quem sai."
```

```panel
kind = "bars"
title = "n = 1 milhão, K = 5"
caption = "Com K pequeno, log K é quase nada. Quickselect faz O(n) médio se puder reordenar a entrada: fica no extra."
unit = "milhões de comparações"
items = [
  { label = "ordenar tudo (n log₂ n)", value = 20.0, color = "erro", text = "≈ 20" },
  { label = "heap de 5 (n log₂ K)", value = 2.3, color = "ok", text = "≈ 2,3" },
]
```

## VizinhosHeap.java

```java
import java.util.Locale;
import java.util.PriorityQueue;

public class VizinhosHeap {
    record Fruta(double cm, double cor,
                 String tipo) {}

    // a fruta misteriosa: 10,4 cm, vermelhidão 5,4
    static final double X = 10.4, Y = 5.4;

    // distância ao quadrado: sem raiz, mesma ordem
    static double d2(Fruta f) {
        double dx = f.cm() - X, dy = f.cor() - Y;
        return dx * dx + dy * dy;
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.of("pt", "BR"));
        Fruta[] conhecidas = {
            new Fruta(9.8, 5.4, "laranja"),
            new Fruta(12.7, 6.2, "toranja"),
            new Fruta(9.7, 4.9, "laranja"),
            new Fruta(9.7, 4.4, "laranja"),
            new Fruta(10.3, 6.9, "toranja"),
            new Fruta(10.8, 3.5, "laranja"),
        };
        int k = 5;
        // heap de MÁXIMO: o mais longe fica no topo
        var heap = new PriorityQueue<Fruta>(
            (a, b) -> Double.compare(d2(b), d2(a)));
        for (Fruta f : conhecidas) {
            heap.offer(f);
            // passou de k? sai o pior (o topo)
            if (heap.size() > k) heap.poll();
        }
        int laranjas = 0;
        // sai do mais longe para o mais perto
        while (!heap.isEmpty()) {
            Fruta f = heap.poll();
            if (f.tipo().equals("laranja")) laranjas++;
            System.out.printf("%s a %.2f%n",
                f.tipo(), Math.sqrt(d2(f)));
        }
        System.out.println("votos: " + laranjas
            + " laranja x " + (k - laranjas)
            + " toranja");
    }
}
```

```output
laranja a 1,94
toranja a 1,50
laranja a 1,22
laranja a 0,86
laranja a 0,60
votos: 4 laranja x 1 toranja
```

```notes
12 = "Sem Math.sqrt: se a < b, √a < √b. A raiz só entra para imprimir."
30 = "b antes de a: o comparador invertido faz o maior ficar no topo."
38 = "Sai do mais longe para o mais perto: é a ordem do heap de máximo."
```

## armadilha.java

{{quiz:c3-trap-1}}

# Características que mentem

- O algoritmo é sempre o mesmo; acerta ou erra pelas características: ligadas à pergunta, sem favoritismo e na mesma escala.
- Toda característica precisa existir na hora de prever; se não, é vazamento de dados: brilha no teste e falha em produção.
- Cada característica a mais soma ruído em toda distância e, com muitas dimensões, as distâncias se igualam; fico com menos e melhores e confiro em dados separados.

## ideia.md

```md
# Características que mentem
Boa característica **tem a ver com a pergunta**: notas de gêneros, não de fotos de gatos nem só de Toy Story 1, 2 e 3.
Ela precisa **existir na hora de prever**. Se não, é **vazamento de dados**.
Característica irrelevante soma **ruído** em toda distância.
Com muitas dimensões, **as distâncias se igualam**: maldição da dimensionalidade.
```

```notes
3 = "Pergunte de cada uma: eu teria esse valor de manhã, quando decido quantos pães assar?"
```

## incidente-previsao.log

{{quiz:c4-incident-1}}

## Dimensoes.java

```java
import java.util.*;

public class Dimensoes {
    public static void main(String[] a) {
        Locale.setDefault(Locale.of("pt", "BR"));
        for (int d : new int[] {2, 10, 100, 1000})
            System.out.printf("d=%-4d longe/perto"
                + " = %.2f%n", d, razao(d));
    }

    // 1.000 pontos aleatórios e uma consulta
    static double razao(int d) {
        var rnd = new Random(42);
        double[] q = ponto(rnd, d);
        double perto = Double.MAX_VALUE;
        double longe = 0;
        for (int i = 0; i < 1000; i++) {
            double x = dist(q, ponto(rnd, d));
            perto = Math.min(perto, x);
            longe = Math.max(longe, x);
        }
        return longe / perto;
    }

    static double[] ponto(Random rnd, int d) {
        double[] p = new double[d];
        for (int i = 0; i < d; i++)
            p[i] = rnd.nextDouble();
        return p;
    }

    static double dist(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++)
            s += (a[i] - b[i]) * (a[i] - b[i]);
        return Math.sqrt(s);
    }
}
```

```output
d=2    longe/perto = 121,39
d=10   longe/perto = 4,05
d=100  longe/perto = 1,43
d=1000 longe/perto = 1,13
```

```notes
22 = "Perto de 1, o mais próximo e o mais distante quase empatam: vizinho perde o sentido."
```

# Mais fundo: milhões de vetores

- Com dezenas de milhões de vetores, a força bruta O(n·d) estoura a latência; um índice ANN olha só uma fração e troca um pouco de recall por velocidade.
- HNSW é um grafo em camadas descido de forma gulosa, perto de log n e com mais memória; IVF busca só nos clusters mais próximos. ef_search e nprobe regulam a troca.
- Meço recall@k contra a busca exata numa amostra de consultas reais, fora do pico, ajusto até a meta caber na latência e, num RAG, confiro a resposta final.
- Com vetores normalizados, |a − b|² = 2 − 2·cos: euclidiana e cosseno ordenam igual, e vale o que o índice suporta e o modelo recomenda.

## ann.md

```md
# Olhar só uma fração
**HNSW** (Hierarchical Navigable Small World, Mundo Pequeno Navegável Hierárquico): grafo em camadas. Entra pelo topo e desce guloso: rodovia, bairro, rua.
**IVF** (Inverted File Index, Índice de Arquivo Invertido): agrupa em clusters e busca só nos de centro mais próximo.
A troca é **recall × latência**. No HNSW, `ef_search` = quantos candidatos a busca mantém.
**recall@k**: a busca exata numa amostra de consultas reais, fora do pico, é o gabarito.
```

```notes
3 = "No IVF o botão é nprobe: quantos clusters visitar. Mais clusters, mais recall, mais latência."
5 = "Num RAG (Retrieval-Augmented Generation, Geração Aumentada por Recuperação), confira também a resposta final: o modelo pode tolerar uma busca um pouco pior."
```

```panel
kind = "table"
title = "HNSW × IVF"
header = ["", "HNSW", "IVF"]
rows = [
  ["como busca", "desce o grafo, guloso", "centros, depois os clusters escolhidos"],
  ["custo da consulta", "perto de log n", "linear, mas numa fração"],
  ["memória", "mais: guarda as ligações", "menos"],
  ["botão", "`ef_search`", "`nprobe`"],
]
```

## incidente-catalogo.log

{{quiz:c5-incident-1}}

## Unitarios.java

```java
import java.util.Locale;

public class Unitarios {
    // vetor dividido pelo próprio tamanho: |v| = 1
    static double[] unit(double... v) {
        double n = Math.sqrt(dot(v, v));
        for (int i = 0; i < v.length; i++)
            v[i] /= n;
        return v;
    }

    static double dot(double[] a, double[] b) {
        double s = 0;
        for (int i = 0; i < a.length; i++)
            s += a[i] * b[i];
        return s;
    }

    public static void main(String[] a) {
        Locale.setDefault(Locale.of("pt", "BR"));
        double[] q = unit(3, 4, 0);
        double[][] docs = {unit(4, 3, 0),
            unit(0, 1, 1), unit(1, 1, 1)};
        for (int i = 0; i < docs.length; i++) {
            double d2 = 0;
            for (int j = 0; j < q.length; j++) {
                double x = q[j] - docs[i][j];
                d2 += x * x;
            }
            double cos = dot(q, docs[i]);
            System.out.printf(
                "doc%d: |q-d|²=%.4f  2-2cos=%.4f%n",
                i, d2, 2 - 2 * cos);
        }
    }
}
```

```output
doc0: |q-d|²=0,0800  2-2cos=0,0800
doc1: |q-d|²=0,8686  2-2cos=0,8686
doc2: |q-d|²=0,3834  2-2cos=0,3834
```

```notes
33 = "|a|=|b|=1: |a−b|² = |a|² + |b|² − 2a·b = 2 − 2·cos."
```

```panel
kind = "text"
title = "Mesma ordem"
lines = [
  "Pelas duas medidas: doc0, doc2, doc1. Cosseno maior é distância menor, na mesma proporção.",
]
```
