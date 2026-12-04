+++
title = "Pesquisa binária e notação Big O"
npc = "Bissecta, a Maga do Meio"
hello = [
  "Pense num número de 1 a 100. Eu acerto em 7 feitiços, no máximo.",
  "Meu segredo? Corto o pergaminho ao meio. Mas só se ele estiver em ordem.",
]
after = "Lista dobrou? Eu só preciso de mais um feitiço. Agora é a sua vez."

[techniques.cut-in-half]
name = "Cortar ao meio"
desc = "Em lista ordenada com acesso direto ao meio, cada chute descarta metade: O(log n)."

[techniques.midpoint-without-overflow]
name = "Meio sem estouro"
desc = "Use lo + (hi - lo) / 2: lo + hi passa de 2,1 bilhões, dá a volta e vira negativo."

[techniques.real-n]
name = "Qual é o n real"
desc = "Antes de reescrever um O(n²), pergunte o maior n realista: 50 itens dão só 2.500 operações."
+++

# Cortar ao meio, e o que isso exige

- Cada chute corta o que sobrou ao meio: a lista dobra, eu pago só +1 chute; um bilhão cabe em 30.
- Só funciona com a lista ordenada pelo mesmo critério da busca e com acesso direto ao meio, como num array.
- Fora de ordem, o binarySearch do Java não reclama: devolve lixo em silêncio.

## ideia.md

```md
# Sempre o meio
Número de 1 a 100: chute 50. "Muito baixo" apaga metade de uma vez.
Cada chute corta o que sobrou ao meio: uns log₂ n chutes, **O(log n)**. A lista dobra, +1 chute.
Conta de cabeça: 2¹⁰ ≈ mil, 2²⁰ ≈ um milhão, 2³⁰ ≈ um bilhão.
Exigência 1: lista **ordenada pelo mesmo critério** da busca.
Exigência 2: **acesso direto ao meio** em O(1). Array e ArrayList sim; LinkedList não.
```

```notes
6 = "Cada nó só conhece o próximo: até o meio são n/2 saltos antes do 1º chute."
```

```panel
kind = "table"
title = "Pior caso, em chutes"
caption = "Mil vezes mais itens, só uns 10 chutes a mais."
header = ["n", "um por um", "binária"]
rows = [
  ["100", "100", "7"],
  ["1 milhão", "1.000.000", "20"],
  ["1 bilhão", "1.000.000.000", "30"],
]
```

## Binaria.java

```java
public class Binaria {
    static int buscar(int[] lista, int alvo) {
        int baixo = 0, alto = lista.length - 1;
        int chutes = 0;
        while (baixo <= alto) {
            int meio = baixo + (alto - baixo) / 2;
            chutes++;
            if (lista[meio] == alvo) {
                System.out.println(chutes + " chutes");
                return meio;
            }
            if (lista[meio] > alvo) alto = meio - 1;
            else baixo = meio + 1;
        }
        return -1;
    }

    static int[] de1Ate(int n) {
        int[] lista = new int[n];
        for (int i = 0; i < n; i++) lista[i] = i + 1;
        return lista;
    }

    public static void main(String[] args) {
        System.out.print("63 em 1..100: ");
        buscar(de1Ate(100), 63);

        // pior caso: buscar o último
        for (int n : new int[] {100, 200, 1_000_000}) {
            System.out.print("último de " + n + ": ");
            buscar(de1Ate(n), n);
        }
    }
}
```

```output
63 em 1..100: 6 chutes
último de 100: 7 chutes
último de 200: 8 chutes
último de 1000000: 20 chutes
```

```notes
5 = "Enquanto sobrar alguém para olhar."
6 = "Por que não (baixo + alto) / 2? Cap. 3."
12 = "O meio já foi olhado: corta com ±1."
```

## incidente-busca-cliente.log

{{quiz:c1-incident-1}}

# Big O é crescimento, e qual é o n?

- Big O diz como o trabalho cresce com n no pior caso, não quanto tempo leva.
- Antes de reescrever um O(n²), pergunto qual o maior n realista e meço.
- Ordenar para buscar só se paga com muitas buscas, umas log n; para chave exata, uso um Map.

## ideia.md

```md
# O trabalho cresce como?
Contamos **passos**, não segundos: o relógio depende da máquina, os passos dependem do método.
Big O é o **pior caso**: a garantia "nunca pior que isso".
- **O(1)**: `a[i]` num array.
- **O(log n)**: `Arrays.binarySearch`.
- **O(n)**: um laço sobre a lista.
- **O(n log n)**: `Arrays.sort`, os bons sorts.
- **O(n²)**: laço dentro de laço.
- **O(n!)**: testar todas as ordens.
Antes de otimizar: **qual é o maior n realista?**
```

```notes
8 = "n dobra, o trabalho quadruplica."
9 = "Roteirizar 20 entregas por força bruta passa de 10¹⁸ rotas: logística usa heurística (algo-gulosos)."
```

```panel
kind = "table"
title = "O erro do Bob, a 1 ms por passo"
caption = "Com 100 itens parecia 15× mais rápida. A distância cresce com n."
header = ["n", "um por um", "binária"]
rows = [
  ["100", "100 ms", "7 ms"],
  ["1 bilhão", "11 dias", "30 ms"],
]
```

## OrdenarCompensa.java

```java
import java.util.Locale;

public class OrdenarCompensa {
    static final Locale BR = Locale.of("pt", "BR");

    public static void main(String[] args) {
        long n = 1_000_000;
        double log = Math.log(n) / Math.log(2);
        for (long k : new long[] {1, 20, 1000}) {
            long linear = k * n;
            long ordenar = Math.round(
                n * log + k * log);
            String ganha = linear < ordenar
                ? "linear" : "ordenar";
            System.out.println(String.format(BR,
                "k=%d: %,d x %,d, ganha %s",
                k, linear, ordenar, ganha));
        }
    }
}
```

```output
k=1: 1.000.000 x 19.931.589, ganha linear
k=20: 20.000.000 x 19.931.967, ganha ordenar
k=1000: 1.000.000.000 x 19.951.500, ganha ordenar
```

```notes
10 = "k buscas lineares: k · n."
12 = "Arrays.sort, O(n log n), mais k buscas binárias de log n."
```

```panel
kind = "list"
title = "E se a busca é por chave exata?"
caption = "Com k = 20, quase empate: a virada fica perto de log₂ n ≈ 20."
items = [
  "`HashSet` ou `HashMap`: O(1) em média, sem ordenar. Ordem só se paga para faixa, vizinho, menor ou maior.",
]
```

## incidente-conciliacao.log

{{quiz:c2-incident-1}}

# Escrever sem bug e ler o que o JDK devolve

- Cada linha sai do invariante: se o alvo existe, está entre lo e hi, então laço com <= e cortes com ±1.
- O meio é lo + (hi - lo) / 2: lo + hi estoura o int, e o bug ficou anos no JDK.
- Para a primeira ocorrência, ao achar eu guardo e continuo à esquerda; o binarySearch do JDK devolve qualquer uma, e negativo diz onde inserir.

## ideia.md

```md
# O invariante escreve o código
Invariante: **se o alvo existe, está em [lo, hi]**.
Começa com `lo = 0` e `hi = n - 1`: a lista inteira.
`while (lo <= hi)`: o intervalo ainda não está vazio.
Cortes `mid + 1` e `mid - 1`: a[mid] já foi olhado, e o intervalo sempre encolhe.
Meio: `lo + (hi - lo) / 2`. Somar `lo + hi` num array enorme passa do maior `int` (~2,1 bilhões) e vira negativo.
Laço acabou: o alvo não existe, devolve -1. Errar o ±1 vira laço infinito ou item pulado.
```

```notes
4 = "Com lo == hi ainda sobra um item para olhar."
```

```panel
kind = "flow"
title = "A busca no quadro"
steps = [
  "lo = 0, hi = n - 1",
  "enquanto lo <= hi",
  "mid = lo + (hi - lo) / 2",
  "a[mid] == alvo",
  "a[mid] < alvo",
  "a[mid] > alvo",
  "laço acabou",
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## PrimeiraOcorrencia.java

```java
import java.util.Arrays;

public class PrimeiraOcorrencia {
    static int primeira(int[] a, int alvo) {
        int lo = 0, hi = a.length - 1;
        int candidato = -1;
        while (lo <= hi) {
            int mid = lo + (hi - lo) / 2;
            if (a[mid] == alvo) {
                candidato = mid;
                hi = mid - 1;
            } else if (a[mid] < alvo) lo = mid + 1;
            else hi = mid - 1;
        }
        return candidato;
    }

    public static void main(String[] args) {
        int[] a = {10, 20, 20, 20, 30};
        System.out.println("JDK, 20: "
            + Arrays.binarySearch(a, 20));
        System.out.println("primeira, 20: "
            + primeira(a, 20));
        System.out.println("JDK, 25: "
            + Arrays.binarySearch(a, 25));
    }
}
```

```output
JDK, 20: 2
primeira, 20: 1
JDK, 25: -5
```

```notes
10 = "Achou: guarda e continua à esquerda."
21 = "Com duplicados, o JDK devolve uma ocorrência qualquer."
25 = "-(4) - 1: o 25 entraria na posição 4."
```

```panel
kind = "text"
title = "O retorno do binarySearch"
lines = [
  "Achou: índice ≥ 0. Não achou: **-(ponto de inserção) - 1**, onde inserir para manter a ordem.",
  "Variante **lower bound**, com intervalo [lo, hi) meio aberto: a 1ª posição cujo valor não é menor que o alvo, sem candidato.",
]
```

# Mais fundo: do índice do banco ao problema sem atalho

- O B-tree divide por centenas a cada nível, por isso um bilhão de linhas cabe em 3 ou 4 leituras de página.
- O planejador troca o índice por seq scan quando a consulta traz boa parte da tabela: leitura aleatória custa mais que sequencial.
- Problema O(n!) não se resolve com hardware: troco por heurística.

## ideia.md

```md
# Do meio ao B-tree
A binária divide por 2. O índice **B-tree** divide pelo **fan-out**: cada nó é uma página com centenas de chaves.
Fan-out 500: um nível cobre 500 chaves, dois 250 mil, três 125 milhões, quatro passam de 60 bilhões.
Os níveis de cima são poucos e muito usados: ficam em memória.
Mas cada linha achada pelo índice é uma leitura de página num lugar qualquer do disco. Ler a tabela inteira em ordem (**seq scan**) custa bem menos por página.
```

```panel
kind = "bars"
title = "Leituras para achar 1 entre 1 bilhão"
caption = "Mesma ideia, outro fator de divisão. Detalhes no módulo de índices."
items = [
  { label = "binária", value = 30.0, color = "num" },
  { label = "B-tree (fan-out 500)", value = 4.0, color = "ok" },
]
```

## incidente-plano.log

{{quiz:c4-incident-1}}
