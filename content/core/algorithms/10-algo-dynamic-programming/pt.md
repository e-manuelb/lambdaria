+++
title = "Programação dinâmica"
npc = "Mestra Tábula"
hello = [
  "Shh. Neste andar da torre ninguém faz a mesma conta duas vezes.",
  "Cada resposta pequena vira uma linha no meu caderno. Venha ver a mochila.",
]
after = "Anotou? Então nunca mais refaça. O próximo andar espera."

[techniques.dp-table]
name = "Tabela de subproblemas"
desc = "Anota a melhor resposta de cada problema menor numa tabela e monta a grande a partir delas."

[techniques.single-row-backwards]
name = "Uma linha, de trás pra frente"
desc = "Mochila com um array de W + 1 posições, percorrendo a capacidade da maior para a menor."

[techniques.backtrack-path]
name = "Caminho de volta na tabela"
desc = "Da última célula para cima: se difere da de cima, o item entrou; desconte o peso e suba."
+++

# A pergunta de cada célula

- O guloso fica em R$ 3.000, a força bruta dobra a cada item e a tabela acha R$ 3.500 em n × W células.
- Programação dinâmica pede subestrutura ótima e subproblemas que se repetem.
- Cada célula é max(A, B): a de cima, ou o item mais o melhor da sobra na linha de cima.
- Para qualquer tabela respondo: o que a célula guarda, a escolha, a borda, a ordem e onde fica a resposta.

## ideia.md

```md
# A pergunta de cada célula
- **Força bruta** testa as 8 combinações e acha R$ 3.500. Com 32 itens, são 4 bilhões.
- **Guloso** pega o mais caro, o rádio, e para em R$ 3.000.
- **Tabela** resolve antes as mochilas de 1, 2 e 3 kg e acha R$ 3.500.
- **Subestrutura ótima** (optimal substructure): a melhor resposta grande usa as melhores pequenas.
- **Subproblemas sobrepostos** (overlapping subproblems): as mesmas perguntas pequenas se repetem.
**Célula = max(A, B)**. A: a de cima, sem o item. B: o item + o melhor da sobra, lido na linha de cima.
```

```notes
3 = "Violão + notebook = 4 kg e R$ 3.500: o mais caro primeiro deixa o espaço errado."
6 = "O merge sort parte em metades que nunca se repetem: divisão e conquista, sem caderno."
```

```panel
kind = "table"
title = "Três jeitos"
caption = "Com 3 itens e 4 kg, a tabela tem 12 células; a força bruta testa 8 combinações, e cada item a mais dobra."
header = ["Jeito", "Tempo", "Resultado"]
rows = [
  ["Força bruta", "O(2ⁿ)", "perfeito"],
  ["Guloso", "O(n log n)", "pode errar"],
  ["Tabela", "O(n × W)", "perfeito"],
]
```

## Mochila.java

```java
public class Mochila {
    public static void main(String[] args) {
        String[] nome =
            {"Violão", "Rádio", "Notebook"};
        int[] peso = {1, 4, 3};
        int[] valor = {1500, 3000, 2000};
        int W = 4, n = nome.length;
        // linha 0 e coluna 0 ficam com zero
        int[][] t = new int[n + 1][W + 1];
        for (int i = 1; i <= n; i++) {
            int p = peso[i - 1];
            for (int w = 1; w <= W; w++) {
                int a = t[i - 1][w]; // (A) sem o item
                if (p > w) { t[i][w] = a; continue; }
                // (B) item + melhor da sobra
                int b = valor[i - 1] + t[i - 1][w - p];
                t[i][w] = Math.max(a, b);
            }
            System.out.printf("%-9s", nome[i - 1]);
            for (int w = 1; w <= W; w++)
                System.out.printf("%6d", t[i][w]);
            System.out.println();
        }
        // caminho de volta: mudou? o item entrou
        int w = W;
        for (int i = n; i >= 1; i--) {
            if (t[i][w] != t[i - 1][w]) {
                System.out.println(
                    "leva " + nome[i - 1]);
                w -= peso[i - 1];
            }
        }
        System.out.println("total: R$ " + t[n][W]);
    }
}
```

```output
Violão     1500  1500  1500  1500
Rádio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violão
total: R$ 3500
```

```notes
13 = "Sem este item: o melhor que as linhas de cima já acharam neste espaço."
16 = "A sobra é lida em i - 1: a linha de cima ainda não usou este item."
27 = "Mudou em relação à de cima? Então o item entrou: desconte o peso e suba."
```

```rust name=mochila.rs
fn main() {
    let nome = ["Violao", "Radio", "Notebook"];
    let peso = [1usize, 4, 3];
    let valor = [1500u32, 3000, 2000];
    let cap = 4;
    let n = nome.len();
    // linha 0 e coluna 0 ficam com zero
    let mut t = vec![vec![0u32; cap + 1]; n + 1];
    for i in 1..=n {
        let p = peso[i - 1];
        for w in 1..=cap {
            let a = t[i - 1][w]; // (A) sem o item
            if p > w {
                t[i][w] = a;
                continue;
            }
            // (B) item + melhor da sobra
            let b = valor[i - 1] + t[i - 1][w - p];
            t[i][w] = a.max(b);
        }
        print!("{:<9}", nome[i - 1]);
        for w in 1..=cap {
            print!("{:6}", t[i][w]);
        }
        println!();
    }
    // caminho de volta: mudou? o item entrou
    let mut w = cap;
    for i in (1..=n).rev() {
        if t[i][w] != t[i - 1][w] {
            println!("leva {}", nome[i - 1]);
            w -= peso[i - 1];
        }
    }
    println!("total: R$ {}", t[n][cap]);
}
```

```output
Violao     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violao
total: R$ 3500
```

```notes
12 = "Sem este item: o melhor que as linhas de cima já acharam neste espaço."
18 = "A sobra é lida em i - 1: a linha de cima ainda não usou este item."
30 = "Mudou em relação à de cima? Então o item entrou: desconte o peso e suba."
```

```python name=mochila.py
nomes = ["Violão", "Rádio", "Notebook"]
pesos = [1, 4, 3]
valores = [1500, 3000, 2000]
capacidade = 4

# linha 0 e coluna 0 ficam com zero
tabela = [[0] * (capacidade + 1)]
for nome, peso, valor in zip(nomes, pesos, valores):
    acima = tabela[-1]
    linha = acima.copy()  # (A) sem o item
    for w in range(peso, capacidade + 1):
        # (B) item + melhor da sobra
        linha[w] = max(acima[w], valor + acima[w - peso])
    tabela.append(linha)
    print(f"{nome:<9}" + "".join(f"{celula:6}" for celula in linha[1:]))

# caminho de volta: mudou? o item entrou
w = capacidade
for i in range(len(nomes), 0, -1):
    if tabela[i][w] != tabela[i - 1][w]:
        print("leva", nomes[i - 1])
        w -= pesos[i - 1]
print(f"total: R$ {tabela[-1][capacidade]}")
```

```output
Violão     1500  1500  1500  1500
Rádio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violão
total: R$ 3500
```

```notes
10 = "Sem este item: o melhor que as linhas de cima já acharam neste espaço."
13 = "A sobra é lida em `acima`: a linha de cima ainda não usou este item."
20 = "Mudou em relação à de cima? Então o item entrou: desconte o peso e suba."
```

```go name=mochila.go
package main

import "fmt"

func main() {
	nome := []string{"Violao", "Radio", "Notebook"}
	peso := []int{1, 4, 3}
	valor := []int{1500, 3000, 2000}
	capacidade, n := 4, len(nome)
	// linha 0 e coluna 0 ficam com zero
	t := make([][]int, n+1)
	for i := range t {
		t[i] = make([]int, capacidade+1)
	}
	for i := 1; i <= n; i++ {
		p := peso[i-1]
		for w := 1; w <= capacidade; w++ {
			a := t[i-1][w] // (A) sem o item
			if p > w {
				t[i][w] = a
				continue
			}
			// (B) item + melhor da sobra
			b := valor[i-1] + t[i-1][w-p]
			t[i][w] = max(a, b)
		}
		fmt.Printf("%-9s", nome[i-1])
		for w := 1; w <= capacidade; w++ {
			fmt.Printf("%6d", t[i][w])
		}
		fmt.Println()
	}
	// caminho de volta: mudou? o item entrou
	w := capacidade
	for i := n; i >= 1; i-- {
		if t[i][w] != t[i-1][w] {
			fmt.Println("leva", nome[i-1])
			w -= peso[i-1]
		}
	}
	fmt.Println("total: R$", t[n][capacidade])
}
```

```output
Violao     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violao
total: R$ 3500
```

```notes
18 = "Sem este item: o melhor que as linhas de cima já acharam neste espaço."
24 = "A sobra é lida em i - 1: a linha de cima ainda não usou este item."
36 = "Mudou em relação à de cima? Então o item entrou: desconte o peso e suba."
```

```typescript name=mochila.ts
type Item = { nome: string; kg: number; valor: number };

const itens: Item[] = [
  { nome: "Violão", kg: 1, valor: 1500 },
  { nome: "Rádio", kg: 4, valor: 3000 },
  { nome: "Notebook", kg: 3, valor: 2000 },
];
const capacidade = 4;

// linha 0 e coluna 0 ficam com zero
const tabela = [new Array<number>(capacidade + 1).fill(0)];
for (const { nome, kg, valor } of itens) {
  const acima = tabela[tabela.length - 1];
  const linha = acima.map((semItem, w) => {
    if (kg > w) return semItem; // (A) sem o item
    // (B) item + melhor da sobra
    return Math.max(semItem, valor + acima[w - kg]);
  });
  tabela.push(linha);
  const celulas = linha.slice(1).map((celula) => String(celula).padStart(6));
  console.log(nome.padEnd(9) + celulas.join(""));
}

// caminho de volta: mudou? o item entrou
let w = capacidade;
for (let i = itens.length; i > 0; i--) {
  if (tabela[i][w] !== tabela[i - 1][w]) {
    console.log("leva", itens[i - 1].nome);
    w -= itens[i - 1].kg;
  }
}
console.log(`total: R$ ${tabela[itens.length][capacidade]}`);
```

```output
Violão     1500  1500  1500  1500
Rádio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violão
total: R$ 3500
```

```notes
1 = "Só tipos: apagados antes de rodar."
15 = "Sem o item: a linha de cima."
17 = "`acima` ainda não usou este item."
27 = "Mudou? O item entrou."
```

```kotlin name=mochila.kt
fun main() {
    val nome = listOf("Violão", "Rádio", "Notebook")
    val peso = intArrayOf(1, 4, 3)
    val valor = intArrayOf(1500, 3000, 2000)
    val cap = 4
    val n = nome.size
    // linha 0 e coluna 0 ficam com zero
    val t = Array(n + 1) { IntArray(cap + 1) }
    for (i in 1..n) {
        val p = peso[i - 1]
        for (w in 1..cap) {
            val a = t[i - 1][w] // (A) sem o item
            if (p > w) {
                t[i][w] = a
                continue
            }
            // (B) item + melhor da sobra
            val b = valor[i - 1] + t[i - 1][w - p]
            t[i][w] = maxOf(a, b)
        }
        val celulas = t[i].drop(1).joinToString("") { "%6d".format(it) }
        println(nome[i - 1].padEnd(9) + celulas)
    }
    // caminho de volta: mudou? o item entrou
    var w = cap
    for (i in n downTo 1) {
        if (t[i][w] != t[i - 1][w]) {
            println("leva ${nome[i - 1]}")
            w -= peso[i - 1]
        }
    }
    println("total: R$ ${t[n][cap]}")
}
```

```output
Violão     1500  1500  1500  1500
Rádio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violão
total: R$ 3500
```

```notes
12 = "Sem este item: o melhor que as linhas de cima já acharam neste espaço."
18 = "A sobra é lida em i - 1: a linha de cima ainda não usou este item."
27 = "Mudou em relação à de cima? Então o item entrou: desconte o peso e suba."
```

```ruby name=mochila.rb
nomes = %w[Violão Rádio Notebook]
pesos = [1, 4, 3]
valores = [1500, 3000, 2000]
capacidade = 4

# linha 0 e coluna 0 ficam com zero
tabela = [Array.new(capacidade + 1, 0)]
nomes.zip(pesos, valores) do |nome, peso, valor|
  acima = tabela.last
  linha = acima.dup # (A) sem o item
  (peso..capacidade).each do |w|
    # (B) item + melhor da sobra
    linha[w] = [acima[w], valor + acima[w - peso]].max
  end
  tabela << linha
  puts format("%-9s", nome) + linha.drop(1).map { format("%6d", it) }.join
end

# caminho de volta: mudou? o item entrou
w = capacidade
nomes.size.downto(1) do |i|
  next if tabela[i][w] == tabela[i - 1][w]

  puts "leva #{nomes[i - 1]}"
  w -= pesos[i - 1]
end
puts "total: R$ #{tabela.last[capacidade]}"
```

```output
Violão     1500  1500  1500  1500
Rádio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violão
total: R$ 3500
```

```notes
10 = "Sem este item: a linha nova começa como cópia da de cima, o melhor que já se achou em cada espaço."
13 = "A sobra é lida em `acima`: a linha de cima ainda não usou este item."
22 = "Mudou em relação à de cima? Então o item entrou: desconte o peso e suba."
```

```cpp name=mochila.cpp
#include <algorithm>
#include <print>
#include <string>
#include <vector>

int main() {
    const std::vector<std::string> nome = {"Violao", "Radio", "Notebook"};
    const std::vector<int> peso = {1, 4, 3};
    const std::vector<int> valor = {1500, 3000, 2000};
    const int W = 4, n = static_cast<int>(nome.size());
    // linha 0 e coluna 0 ficam zero
    std::vector<std::vector<int>> t(n + 1, std::vector<int>(W + 1, 0));
    for (int i = 1; i <= n; ++i) {
        const int p = peso[i - 1];
        for (int w = 1; w <= W; ++w) {
            int a = t[i - 1][w]; // (A) sem o item
            if (p > w) {
                t[i][w] = a;
                continue;
            }
            // (B) item + melhor do que sobra
            int b = valor[i - 1] + t[i - 1][w - p];
            t[i][w] = std::max(a, b);
        }
        std::print("{:<9}", nome[i - 1]);
        for (int w = 1; w <= W; ++w) {
            std::print("{:6}", t[i][w]);
        }
        std::println("");
    }
    // volta: mudou? o item entrou
    int w = W;
    for (int i = n; i >= 1; --i) {
        if (t[i][w] != t[i - 1][w]) {
            std::println("leva {}", nome[i - 1]);
            w -= peso[i - 1];
        }
    }
    std::println("total: R$ {}", t[n][W]);
}
```

```output
Violao     1500  1500  1500  1500
Radio      1500  1500  1500  3000
Notebook   1500  1500  2000  3500
leva Notebook
leva Violao
total: R$ 3500
```

```notes
16 = "Sem este item: o melhor que as linhas de cima já acharam neste espaço."
22 = "A sobra é lida em i - 1: a linha de cima ainda não usou este item."
34 = "Mudou em relação à de cima? Então o item entrou: desconte o peso e suba."
```

```panel
kind = "table"
title = "A receita aplicada à mochila"
caption = "As cinco perguntas montam qualquer tabela nova."
header = ["Pergunta", "Na mochila"]
rows = [
  ["O que a célula guarda?", "o melhor valor com os i primeiros itens em w kg"],
  ["Qual é a escolha?", "pular o item ou levá-lo"],
  ["Qual é a borda?", "linha 0 e coluna 0 valem 0"],
  ["Em que ordem preencho?", "linha por linha, de cima para baixo"],
  ["Onde está a resposta?", "`t[n][W]`"],
]
```

# Duas palavras, três regras

- Duas palavras viram uma tabela (m + 1) × (n + 1), O(m × n), e letra igual pega a diagonal.
- Letra diferente: subsequência copia o maior vizinho, substring zera, edição paga 1 + o menor dos três.
- A resposta é o canto, menos na substring, que é o maior número da tabela.
- git diff é subsequência; corretor e busca fuzzy são distância de edição.

## ideia.md

```md
# Duas palavras, três regras
- fish × fosh: o maior pedaço colado em comum é "sh", 2 letras. É a **substring**.
- f-s-h na mesma ordem, pulando letras, dá 3. É a **subsequência**.
- **Distância de edição** (Levenshtein): quantas inserções, remoções ou trocas levam A até B.
Linhas são as letras de A, colunas as de B: (m + 1) × (n + 1) células, O(m × n).
```

```notes
4 = "As três operações viram as três vizinhas: diagonal troca, de cima apaga a letra de A, da esquerda insere a de B."
```

```panel
kind = "table"
title = "Três regras, uma tabela"
header = ["Problema", "Letra igual", "Letra diferente", "Borda", "Resposta"]
rows = [
  ["subsequência", "diagonal + 1", "maior entre cima e esquerda", "0", "canto"],
  ["substring", "diagonal + 1", "0", "0", "maior número da tabela"],
  ["edição", "diagonal", "1 + menor das três vizinhas", "0, 1, 2, 3…", "canto"],
]
```

## Palavras.java

```java
public class Palavras {
    static void comparar(String a, String b) {
        int m = a.length(), n = b.length();
        int[][] seq = new int[m + 1][n + 1];
        int[][] sub = new int[m + 1][n + 1];
        int[][] ed = new int[m + 1][n + 1];
        for (int i = 0; i <= m; i++) ed[i][0] = i;
        for (int j = 0; j <= n; j++) ed[0][j] = j;
        int maior = 0;
        for (int i = 1; i <= m; i++)
        for (int j = 1; j <= n; j++) {
            char x = a.charAt(i - 1);
            char y = b.charAt(j - 1);
            int diag = ed[i - 1][j - 1];
            int cima = ed[i - 1][j];
            int esq = ed[i][j - 1];
            if (x == y) {
                seq[i][j] = seq[i - 1][j - 1] + 1;
                sub[i][j] = sub[i - 1][j - 1] + 1;
                ed[i][j] = diag;
            } else {
                seq[i][j] = Math.max(
                    seq[i - 1][j], seq[i][j - 1]);
                sub[i][j] = 0;
                ed[i][j] = 1 + Math.min(diag,
                    Math.min(cima, esq));
            }
            maior = Math.max(maior, sub[i][j]);
        }
        System.out.println(a + " × " + b
            + "  subseq=" + seq[m][n]
            + " substring=" + maior
            + " edicao=" + ed[m][n]);
    }

    public static void main(String[] args) {
        comparar("fosh", "fish");
        comparar("fosh", "fort");
        comparar("hish", "fish");
    }
}
```

```output
fosh × fish  subseq=3 substring=2 edicao=1
fosh × fort  subseq=2 substring=2 edicao=2
hish × fish  subseq=3 substring=3 edicao=1
```

```notes
7 = "Transformar \"fos\", o começo de fosh, na palavra vazia custa 3 remoções."
22 = "Subsequência: não ganha letra, mas não perde o que já tinha."
24 = "Substring: o pedaço colado foi interrompido."
25 = "Edição: paga 1 e fica com a operação mais barata."
```

```rust name=palavras.rs
fn comparar(sa: &str, sb: &str) {
    let a: Vec<char> = sa.chars().collect();
    let b: Vec<char> = sb.chars().collect();
    let (m, n) = (a.len(), b.len());
    let mut seq = vec![vec![0; n + 1]; m + 1];
    let mut sub = vec![vec![0; n + 1]; m + 1];
    let mut ed = vec![vec![0; n + 1]; m + 1];
    for i in 0..=m {
        ed[i][0] = i;
    }
    for j in 0..=n {
        ed[0][j] = j;
    }
    let mut maior = 0;
    for i in 1..=m {
        for j in 1..=n {
            let diag = ed[i - 1][j - 1];
            let cima = ed[i - 1][j];
            let esq = ed[i][j - 1];
            if a[i - 1] == b[j - 1] {
                seq[i][j] = seq[i - 1][j - 1] + 1;
                sub[i][j] = sub[i - 1][j - 1] + 1;
                ed[i][j] = diag;
            } else {
                seq[i][j] = seq[i - 1][j].max(seq[i][j - 1]);
                sub[i][j] = 0;
                ed[i][j] = 1 + diag.min(cima).min(esq);
            }
            maior = maior.max(sub[i][j]);
        }
    }
    println!(
        "{sa} x {sb}  subseq={} substring={maior} edicao={}",
        seq[m][n], ed[m][n]
    );
}

fn main() {
    comparar("fosh", "fish");
    comparar("fosh", "fort");
    comparar("hish", "fish");
}
```

```output
fosh x fish  subseq=3 substring=2 edicao=1
fosh x fort  subseq=2 substring=2 edicao=2
hish x fish  subseq=3 substring=3 edicao=1
```

```notes
9 = "Transformar \"fos\", o começo de fosh, na palavra vazia custa 3 remoções."
25 = "Subsequência: não ganha letra, mas não perde o que já tinha."
26 = "Substring: o pedaço colado foi interrompido."
27 = "Edição: paga 1 e fica com a operação mais barata."
```

```python name=palavras.py
from itertools import product


def comparar(a, b):
    m, n = len(a), len(b)
    seq = [[0] * (n + 1) for _ in range(m + 1)]
    sub = [[0] * (n + 1) for _ in range(m + 1)]
    # a distância de edição começa com o custo de esvaziar cada prefixo
    ed = [[i + j if 0 in (i, j) else 0 for j in range(n + 1)]
          for i in range(m + 1)]
    for i, j in product(range(1, m + 1), range(1, n + 1)):
        if a[i - 1] == b[j - 1]:
            seq[i][j] = seq[i - 1][j - 1] + 1
            sub[i][j] = sub[i - 1][j - 1] + 1
            ed[i][j] = ed[i - 1][j - 1]
        else:
            seq[i][j] = max(seq[i - 1][j], seq[i][j - 1])
            sub[i][j] = 0
            ed[i][j] = 1 + min(ed[i - 1][j - 1], ed[i - 1][j], ed[i][j - 1])
    maior = max(map(max, sub))
    print(f"{a} x {b}  subseq={seq[m][n]} substring={maior} edição={ed[m][n]}")


for par in [("fosh", "fish"), ("fosh", "fort"), ("hish", "fish")]:
    comparar(*par)
```

```output
fosh x fish  subseq=3 substring=2 edição=1
fosh x fort  subseq=2 substring=2 edição=2
hish x fish  subseq=3 substring=3 edição=1
```

```notes
17 = "Subsequência: não ganha letra, mas não perde o que já tinha."
18 = "Substring: o pedaço colado foi interrompido."
19 = "Edição: paga 1 e fica com a operação mais barata."
```

```go name=palavras.go
package main

import "fmt"

func tabela(m, n int) [][]int {
	t := make([][]int, m+1)
	for i := range t {
		t[i] = make([]int, n+1)
	}
	return t
}

func comparar(sa, sb string) {
	a, b := []rune(sa), []rune(sb)
	m, n := len(a), len(b)
	seq, sub, ed := tabela(m, n), tabela(m, n), tabela(m, n)
	for i := 0; i <= m; i++ {
		ed[i][0] = i
	}
	for j := 0; j <= n; j++ {
		ed[0][j] = j
	}
	maior := 0
	for i := 1; i <= m; i++ {
		for j := 1; j <= n; j++ {
			diag := ed[i-1][j-1]
			cima := ed[i-1][j]
			esq := ed[i][j-1]
			if a[i-1] == b[j-1] {
				seq[i][j] = seq[i-1][j-1] + 1
				sub[i][j] = sub[i-1][j-1] + 1
				ed[i][j] = diag
			} else {
				seq[i][j] = max(seq[i-1][j], seq[i][j-1])
				sub[i][j] = 0
				ed[i][j] = 1 + min(diag, cima, esq)
			}
			maior = max(maior, sub[i][j])
		}
	}
	fmt.Printf("%s x %s  subseq=%d substring=%d edicao=%d\n",
		sa, sb, seq[m][n], maior, ed[m][n])
}

func main() {
	comparar("fosh", "fish")
	comparar("fosh", "fort")
	comparar("hish", "fish")
}
```

```output
fosh x fish  subseq=3 substring=2 edicao=1
fosh x fort  subseq=2 substring=2 edicao=2
hish x fish  subseq=3 substring=3 edicao=1
```

```notes
18 = "Transformar \"fos\", o começo de fosh, na palavra vazia custa 3 remoções."
34 = "Subsequência: não ganha letra, mas não perde o que já tinha."
35 = "Substring: o pedaço colado foi interrompido."
36 = "Edição: paga 1 e fica com a operação mais barata."
```

```typescript name=palavras.ts
const grade = (linhas: number, colunas: number): number[][] =>
  Array.from({ length: linhas }, () => new Array<number>(colunas).fill(0));

function comparar(a: string, b: string): void {
  const [m, n] = [a.length, b.length];
  const seq = grade(m + 1, n + 1);
  const sub = grade(m + 1, n + 1);
  const ed = grade(m + 1, n + 1);
  for (let i = 0; i <= m; i++) ed[i][0] = i;
  for (let j = 0; j <= n; j++) ed[0][j] = j;

  let maior = 0;
  for (let i = 1; i <= m; i++) {
    for (let j = 1; j <= n; j++) {
      const diag = ed[i - 1][j - 1];
      if (a[i - 1] === b[j - 1]) {
        seq[i][j] = seq[i - 1][j - 1] + 1;
        sub[i][j] = sub[i - 1][j - 1] + 1;
        ed[i][j] = diag;
      } else {
        seq[i][j] = Math.max(seq[i - 1][j], seq[i][j - 1]);
        sub[i][j] = 0;
        ed[i][j] = 1 + Math.min(diag, ed[i - 1][j], ed[i][j - 1]);
      }
      maior = Math.max(maior, sub[i][j]);
    }
  }
  console.log(`${a} × ${b}  subseq=${seq[m][n]}` +
    ` substring=${maior} edicao=${ed[m][n]}`);
}

comparar("fosh", "fish");
comparar("fosh", "fort");
comparar("hish", "fish");
```

```output
fosh × fish  subseq=3 substring=2 edicao=1
fosh × fort  subseq=2 substring=2 edicao=2
hish × fish  subseq=3 substring=3 edicao=1
```

```notes
9 = "Esvaziar um prefixo: i remoções."
21 = "A subsequência guarda o melhor."
22 = "A substring zera."
23 = "A edição paga 1."
```

```kotlin name=palavras.kt
fun comparar(a: String, b: String) {
    val m = a.length
    val n = b.length
    val seq = Array(m + 1) { IntArray(n + 1) }
    val sub = Array(m + 1) { IntArray(n + 1) }
    // a edição começa com o custo de esvaziar cada prefixo
    val ed = Array(m + 1) { i ->
        IntArray(n + 1) { j -> if (i == 0 || j == 0) i + j else 0 }
    }
    var maior = 0
    for (i in 1..m) {
        for (j in 1..n) {
            val diag = ed[i - 1][j - 1]
            val cima = ed[i - 1][j]
            val esq = ed[i][j - 1]
            if (a[i - 1] == b[j - 1]) {
                seq[i][j] = seq[i - 1][j - 1] + 1
                sub[i][j] = sub[i - 1][j - 1] + 1
                ed[i][j] = diag
            } else {
                seq[i][j] = maxOf(seq[i - 1][j], seq[i][j - 1])
                sub[i][j] = 0
                ed[i][j] = 1 + minOf(diag, cima, esq)
            }
            maior = maxOf(maior, sub[i][j])
        }
    }
    println("$a × $b  subseq=${seq[m][n]}" +
        " substring=$maior edição=${ed[m][n]}")
}

fun main() {
    comparar("fosh", "fish")
    comparar("fosh", "fort")
    comparar("hish", "fish")
}
```

```output
fosh × fish  subseq=3 substring=2 edição=1
fosh × fort  subseq=2 substring=2 edição=2
hish × fish  subseq=3 substring=3 edição=1
```

```notes
8 = "Transformar \"fos\", o começo de fosh, na palavra vazia custa 3 remoções."
21 = "Subsequência: não ganha letra, mas não perde o que já tinha."
22 = "Substring: o pedaço colado foi interrompido."
23 = "Edição: paga 1 e fica com a operação mais barata."
```

```ruby name=palavras.rb
# tabela de prefixos com as bordas já preenchidas
def bordas(linhas, colunas, custo)
  Array.new(linhas + 1) do |i|
    Array.new(colunas + 1) { |j| i.zero? || j.zero? ? (i + j) * custo : 0 }
  end
end

# diagonal e, à parte, as vizinhas de cima e da esquerda
def redor(tabela, lin, col)
  [tabela[lin - 1][col - 1], [tabela[lin - 1][col], tabela[lin][col - 1]]]
end

# percorre os pares de prefixos; a regra da célula vem no bloco
def preencher(primeira, segunda, custo)
  tabela = bordas(primeira.size, segunda.size, custo)
  primeira.each_char.with_index(1) do |x, i|
    segunda.each_char.with_index(1) do |y, j|
      tabela[i][j] = yield(x == y, *redor(tabela, i, j))
    end
  end
  tabela
end

def subsequencia(primeira, segunda)
  tabela = preencher(primeira, segunda, 0) do |igual, diag, vizinhos|
    igual ? diag + 1 : vizinhos.max
  end
  tabela.last.last
end

def substring(primeira, segunda)
  tabela = preencher(primeira, segunda, 0) do |igual, diag, _|
    igual ? diag + 1 : 0
  end
  tabela.map(&:max).max
end

def edicao(primeira, segunda)
  tabela = preencher(primeira, segunda, 1) do |igual, diag, vizinhos|
    igual ? diag : 1 + [diag, *vizinhos].min
  end
  tabela.last.last
end

[%w[fosh fish], %w[fosh fort], %w[hish fish]].each do |um, outro|
  puts "#{um} x #{outro}  subseq=#{subsequencia(um, outro)} " \
       "substring=#{substring(um, outro)} edição=#{edicao(um, outro)}"
end
```

```output
fosh x fish  subseq=3 substring=2 edição=1
fosh x fort  subseq=2 substring=2 edição=2
hish x fish  subseq=3 substring=3 edição=1
```

```notes
4 = "Transformar \"fos\" na palavra vazia custa 3 remoções."
26 = "Subsequência: não perde o que já tinha."
33 = "Substring: o pedaço colado foi interrompido."
40 = "Edição: paga 1 e fica com a operação mais barata."
```

```cpp name=palavras.cpp
#include <algorithm>
#include <cstddef>
#include <print>
#include <string>
#include <vector>

void comparar(const std::string& a, const std::string& b) {
    const std::size_t m = a.size(), n = b.size();
    std::vector<std::vector<int>> seq(m + 1, std::vector<int>(n + 1, 0));
    auto sub = seq;
    auto ed = seq;
    for (std::size_t i = 0; i <= m; ++i)
        ed[i][0] = static_cast<int>(i);
    for (std::size_t j = 0; j <= n; ++j)
        ed[0][j] = static_cast<int>(j);
    int maior = 0;
    for (std::size_t i = 1; i <= m; ++i) {
        for (std::size_t j = 1; j <= n; ++j) {
            const int diag = ed[i - 1][j - 1];
            const int cima = ed[i - 1][j];
            const int esq = ed[i][j - 1];
            if (a[i - 1] == b[j - 1]) {
                seq[i][j] = seq[i - 1][j - 1] + 1;
                sub[i][j] = sub[i - 1][j - 1] + 1;
                ed[i][j] = diag;
            } else {
                seq[i][j] = std::max(seq[i - 1][j], seq[i][j - 1]);
                sub[i][j] = 0;
                ed[i][j] = 1 + std::min({diag, cima, esq});
            }
            maior = std::max(maior, sub[i][j]);
        }
    }
    std::println("{} x {}  subseq={} substring={} edicao={}", a, b, seq[m][n], maior, ed[m][n]);
}

int main() {
    comparar("fosh", "fish");
    comparar("fosh", "fort");
    comparar("hish", "fish");
}
```

```output
fosh x fish  subseq=3 substring=2 edicao=1
fosh x fort  subseq=2 substring=2 edicao=2
hish x fish  subseq=3 substring=3 edicao=1
```

```notes
13 = "Transformar \"fos\", o começo de fosh, na palavra vazia custa 3 remoções."
27 = "Subsequência: não ganha letra, mas não perde o que já tinha."
28 = "Substring: o pedaço colado foi interrompido."
29 = "Edição: paga 1 e fica com a operação mais barata."
```

```panel
kind = "list"
title = "No backend"
items = [
  "`git diff` é a subsequência comum entre linhas. O Git usa o algoritmo de Myers, a mesma ideia mais eficiente.",
  "\"Você quis dizer\" e a busca fuzzy são distância de edição.",
]
```

## incidente-sugestao.txt

{{quiz:c2-incident-1}}

# Uma linha só, de cima ou de baixo

- Cada linha só lê a de cima: um array de W + 1, de trás para frente, dá memória O(W).
- Da frente para trás a sobra já tem o item atual, e ele entra de novo.
- Para saber quais itens entraram, guardo a tabela inteira e volto da última célula.
- Top-down calcula só o que alcança mas usa pilha; bottom-up não tem pilha e deixa jogar linhas fora.

## ideia.md

```md
# Uma linha só, de cima ou de baixo
- Cada linha só lê a de cima: **um array de W + 1**, reescrito a cada item. Memória O(W).
- Percorra w **da maior capacidade para a menor**, para a sobra ainda ser da linha de cima.
- O preço: sem as linhas de cima, **não há caminho de volta**.
- **Top-down**: a recursão natural, com um `Map` que anota cada resposta (memoização).
- **Bottom-up**: laços da menor célula para a maior, como no `Mochila.java`.
- No Spring, `@Cacheable` anota respostas de um serviço. Só é seguro se a resposta depende **apenas dos argumentos**.
```

```notes
5 = "É o fib anotado da Mestra da recursão, agora com dois índices: a chave do Map é (i, w)."
```

```panel
kind = "table"
title = "Top-down ou bottom-up"
caption = "Mesmo Big O. Em entrevista: explico top-down, depois converto."
header = ["", "Top-down", "Bottom-up"]
rows = [
  ["Calcula", "só os estados alcançados", "a tabela toda"],
  ["Pilha", "um nível por item: pode dar `StackOverflowError`", "nenhuma"],
  ["Memória", "o Map dos estados", "pode descartar linhas"],
  ["Quando", "muitos estados inalcançáveis", "tabela densa ou recursão funda"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## MochilaMemo.java

```java
import java.util.*;

public class MochilaMemo {
    static int[] peso = {1000, 4000, 3000}; // g
    static int[] valor = {1500, 3000, 2000};
    static Map<String, Integer> memo =
        new HashMap<>();

    // melhor valor com os i primeiros itens em w
    static int melhor(int i, int w) {
        if (i == 0 || w == 0) return 0; // borda
        String chave = i + "," + w;
        Integer anotado = memo.get(chave);
        if (anotado != null) return anotado;
        int p = peso[i - 1];
        int r = melhor(i - 1, w);         // (A)
        if (p <= w) r = Math.max(r,
            valor[i - 1] + melhor(i - 1, w - p));
        memo.put(chave, r);
        return r;
    }

    public static void main(String[] args) {
        int W = 4000, n = peso.length;
        System.out.println("melhor: R$ "
            + melhor(n, W));
        System.out.println("estados calculados: "
            + memo.size());
        System.out.println(String.format(
            Locale.of("pt", "BR"),
            "células da tabela: %,d",
            (n + 1) * (W + 1)));
    }
}
```

```output
melhor: R$ 3500
estados calculados: 5
células da tabela: 16.004
```

```notes
4 = "A mesma mochila, em gramas: a tabela teria 4.001 colunas por linha."
14 = "Anotado? Devolve sem recalcular."
16 = "Cada item é um nível de pilha: com dezenas de milhares de itens, StackOverflowError."
```

```rust name=mochila_memo.rs
use std::collections::HashMap;

const PESO: [usize; 3] = [1000, 4000, 3000]; // g
const VALOR: [u32; 3] = [1500, 3000, 2000];

// melhor valor com os i primeiros itens em w
fn melhor(i: usize, w: usize, memo: &mut HashMap<(usize, usize), u32>) -> u32 {
    if i == 0 || w == 0 {
        return 0; // borda
    }
    if let Some(&anotado) = memo.get(&(i, w)) {
        return anotado;
    }
    let p = PESO[i - 1];
    let mut r = melhor(i - 1, w, memo); // (A)
    if p <= w {
        r = r.max(VALOR[i - 1] + melhor(i - 1, w - p, memo));
    }
    memo.insert((i, w), r);
    r
}

fn main() {
    let cap = 4000;
    let n = PESO.len();
    let mut memo = HashMap::new();
    println!("melhor: R$ {}", melhor(n, cap, &mut memo));
    println!("estados calculados: {}", memo.len());
    println!("celulas da tabela: {}", (n + 1) * (cap + 1));
}
```

```output
melhor: R$ 3500
estados calculados: 5
celulas da tabela: 16004
```

```notes
3 = "A mesma mochila, em gramas: a tabela teria 4001 colunas por linha."
11 = "Anotado? Devolve sem recalcular."
15 = "Cada item é um nível de pilha: com itens demais, a pilha estoura."
```

```python name=mochila_memo.py
from functools import cache

PESOS = (1000, 4000, 3000)  # g
VALORES = (1500, 3000, 2000)


# melhor valor com os i primeiros itens em w
@cache
def melhor(i, w):
    if i == 0 or w == 0:
        return 0  # borda
    peso = PESOS[i - 1]
    resultado = melhor(i - 1, w)  # (A)
    if peso <= w:
        resultado = max(resultado, VALORES[i - 1] + melhor(i - 1, w - peso))
    return resultado


capacidade = 4000
print(f"melhor: R$ {melhor(len(PESOS), capacidade)}")
# chamadas no cache, bordas inclusas (i == 0 ou w == 0)
estados = melhor.cache_info().currsize
print(f"chamadas no cache: {estados}")
print(f"células da tabela: {(len(PESOS) + 1) * (capacidade + 1):,}".replace(",", "."))
```

```output
melhor: R$ 3500
chamadas no cache: 10
células da tabela: 16.004
```

```notes
3 = "A mesma mochila, em gramas: a tabela teria 4.001 colunas por linha."
8 = "O `@cache` anota cada resposta, com os argumentos como chave: na repetição, devolve sem recalcular."
15 = "Cada item é um nível de pilha: com perto de mil itens, o Python lança `RecursionError`."
```

```go name=mochila_memo.go
package main

import "fmt"

var (
	pesos   = []int{1000, 4000, 3000} // g
	valores = []int{1500, 3000, 2000}
)

type estado struct{ i, w int }

// melhor valor com os i primeiros itens em w
func melhor(i, w int, anotado map[estado]int) int {
	if i == 0 || w == 0 {
		return 0 // borda
	}
	k := estado{i, w}
	if v, ok := anotado[k]; ok {
		return v
	}
	p := pesos[i-1]
	r := melhor(i-1, w, anotado) // (A)
	if p <= w {
		r = max(r, valores[i-1]+melhor(i-1, w-p, anotado))
	}
	anotado[k] = r
	return r
}

func main() {
	capacidade, n := 4000, len(pesos)
	anotado := map[estado]int{}
	fmt.Println("melhor: R$", melhor(n, capacidade, anotado))
	fmt.Println("estados calculados:", len(anotado))
	fmt.Println("celulas da tabela:", (n+1)*(capacidade+1))
}
```

```output
melhor: R$ 3500
estados calculados: 5
celulas da tabela: 16004
```

```notes
6 = "A mesma mochila, em gramas: a tabela teria 4.001 colunas por linha."
18 = "Anotado? Devolve sem recalcular."
22 = "Cada item é um nível de pilha: a pilha da goroutine cresce conforme precisa, até 1 GB por padrão em 64 bits."
```

```typescript name=mochila-memo.ts
const PESOS = [1000, 4000, 3000]; // g
const VALORES = [1500, 3000, 2000];
const memo = new Map<string, number>();

// melhor valor com os i primeiros itens em w
function melhor(i: number, w: number): number {
  if (i === 0 || w === 0) return 0; // borda
  const chave = `${i},${w}`; // texto: dois arrays iguais são duas chaves
  const anotado = memo.get(chave);
  if (anotado !== undefined) return anotado;
  const peso = PESOS[i - 1];
  let r = melhor(i - 1, w); // (A)
  if (peso <= w) {
    r = Math.max(r, VALORES[i - 1] + melhor(i - 1, w - peso));
  }
  memo.set(chave, r);
  return r;
}

const capacidade = 4000;
console.log(`melhor: R$ ${melhor(PESOS.length, capacidade)}`);
console.log(`estados calculados: ${memo.size}`);
const celulas = (PESOS.length + 1) * (capacidade + 1);
console.log(`células da tabela: ${celulas.toLocaleString("pt-BR")}`);
```

```output
melhor: R$ 3500
estados calculados: 5
células da tabela: 16.004
```

```notes
1 = "Em gramas: 4.001 colunas por linha."
10 = "Um 0 guardado também vale."
12 = "Um nível de pilha por item: milhares causam `RangeError`."
```

```kotlin name=mochila_memo.kt
import java.util.Locale

val pesos = intArrayOf(1000, 4000, 3000) // g
val valores = intArrayOf(1500, 3000, 2000)
val memo = mutableMapOf<Pair<Int, Int>, Int>()

// melhor valor com os i primeiros itens em w
fun melhor(i: Int, w: Int): Int {
    if (i == 0 || w == 0) return 0 // borda
    return memo.getOrPut(i to w) {
        val peso = pesos[i - 1]
        val sem = melhor(i - 1, w) // (A)
        if (peso > w) sem
        else maxOf(sem, valores[i - 1] + melhor(i - 1, w - peso))
    }
}

fun main() {
    val cap = 4000
    val n = pesos.size
    println("melhor: R$ ${melhor(n, cap)}")
    println("estados calculados: ${memo.size}")
    val celulas = (n + 1) * (cap + 1)
    println("células da tabela: %,d".format(Locale.of("pt", "BR"), celulas))
}
```

```output
melhor: R$ 3500
estados calculados: 5
células da tabela: 16.004
```

```notes
3 = "A mesma mochila, em gramas: a tabela teria 4.001 colunas por linha."
10 = "Anotado? O `getOrPut` devolve; senão, roda o bloco e guarda o resultado. Uma chave Pair é comparada por valor."
12 = "Cada item é um nível de pilha: com dezenas de milhares de itens, StackOverflowError."
```

```ruby name=mochila_memo.rb
PESOS = [1000, 4000, 3000].freeze # g
VALORES = [1500, 3000, 2000].freeze

# melhor valor com os i primeiros itens em w;
# o bloco só roda quando a chave ainda não existe
melhor = Hash.new do |memo, (i, w)|
  next memo[[i, w]] = 0 if i.zero? || w.zero? # borda

  peso = PESOS[i - 1]
  resultado = memo[[i - 1, w]] # (A)
  if peso <= w
    com_item = VALORES[i - 1] + memo[[i - 1, w - peso]]
    resultado = [resultado, com_item].max
  end
  memo[[i, w]] = resultado
end

capacidade = 4000
puts "melhor: R$ #{melhor[[PESOS.size, capacidade]]}"
# chaves no memo, bordas inclusas (i == 0 ou w == 0)
puts "chaves no memo: #{melhor.size}"
celulas = (PESOS.size + 1) * (capacidade + 1)
puts "células da tabela: #{celulas.to_s.reverse.scan(/\d{1,3}/).join(".").reverse}"
```

```output
melhor: R$ 3500
chaves no memo: 10
células da tabela: 16.004
```

```notes
1 = "A mesma mochila, em gramas: a tabela teria 4.001 colunas por linha."
6 = "O bloco do `Hash.new` só roda quando a chave falta. A chave `[i, w]` é um array, comparado pelo conteúdo."
10 = "Cada item é um nível de pilha: com dezenas de milhares de itens, SystemStackError."
```

```cpp name=mochila_memo.cpp
#include <algorithm>
#include <map>
#include <print>
#include <string>
#include <utility>
#include <vector>

const std::vector<int> peso = {1000, 4000, 3000}; // g
const std::vector<int> valor = {1500, 3000, 2000};
std::map<std::pair<int, int>, int> memo;

// melhor valor com os i primeiros itens em w
int melhor(int i, int w) {
    if (i == 0 || w == 0)
        return 0; // borda
    const std::pair chave{i, w};
    if (auto salvo = memo.find(chave); salvo != memo.end()) {
        return salvo->second;
    }
    const int p = peso[i - 1];
    int r = melhor(i - 1, w); // (A)
    if (p <= w)
        r = std::max(r, valor[i - 1] + melhor(i - 1, w - p));
    memo[chave] = r;
    return r;
}

// separador de milhar, posto na mao
std::string agrupado(long long v) {
    std::string s = std::to_string(v);
    for (int pos = static_cast<int>(s.size()) - 3; pos > 0; pos -= 3) {
        s.insert(pos, 1, '.');
    }
    return s;
}

int main() {
    const int W = 4000, n = static_cast<int>(peso.size());
    std::println("melhor: R$ {}", melhor(n, W));
    std::println("estados calculados: {}", memo.size());
    std::println("celulas da tabela: {}", agrupado((n + 1) * (W + 1)));
}
```

```output
melhor: R$ 3500
estados calculados: 5
celulas da tabela: 16.004
```

```notes
8 = "A mesma mochila, em gramas: a tabela teria 4.001 colunas por linha."
17 = "Anotado? Devolve sem recalcular."
21 = "Cada item é um nível de recursão: com itens demais, a pilha estoura."
```

# Quando a tabela não cabe

- Escolher o que cabe num orçamento ou numa janela de tempo é mochila: o limite vira coluna.
- O(n × W) depende do valor de W, não do tamanho da entrada: é pseudo-polinomial.
- Orçamento em centavos vira 800 GB e OutOfMemoryError; uso unidade mais grossa, a tabela pelo valor ou um solver.

## ideia.md

```md
# Quando a tabela não cabe
- Campanhas num orçamento, jobs numa janela de manutenção: é a **mochila com outro nome**.
- A tabela tem n × W células, e W é o **valor** da capacidade, não quantos itens há.
- Por isso O(n × W) é **pseudo-polinomial** (pseudo-polynomial).
- Saídas: unidade mais grossa, aceitando arredondar; tabela pelo valor; ou um solver de otimização.
```

```notes
4 = "Mais um dígito em W multiplica a tabela por 10; mais um item só soma uma linha."
```

```panel
kind = "table"
title = "A mesma mochila em três unidades"
caption = "200 campanhas, 4 bytes por célula (8 dobra). A linha única do cap. 3 divide por 200, mas perde a lista."
header = ["Unidade", "Colunas por linha", "Memória da tabela"]
rows = [
  ["centavos", "1.000.000.001", "≈ 804 GB"],
  ["reais", "10.000.001", "≈ 8 GB"],
  ["milhares de reais", "10.001", "≈ 8 MB"],
]
```

## incidente-orcamento.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Com valores pequenos e pesos enormes, a coluna vira o valor e a célula guarda o menor peso.
- Se um item muda o custo de outro, os subproblemas deixam de ser independentes e a tabela erra.
- Fracionária se resolve com guloso por valor/kg; a 0/1, não.

## MochilaPorValor.java

```java
import java.util.*;

public class MochilaPorValor {
    public static void main(String[] args) {
        // pesos em mg, valores em centenas de R$
        int[] peso =
            {1_000_000, 4_000_000, 3_000_000};
        int[] valor = {15, 30, 20};
        long W = 4_000_000;
        int soma = Arrays.stream(valor).sum();
        // minPeso[v]: menor peso que soma valor v
        long[] minPeso = new long[soma + 1];
        Arrays.fill(minPeso, Long.MAX_VALUE);
        minPeso[0] = 0;
        for (int i = 0; i < peso.length; i++)
            for (int v = soma; v >= valor[i]; v--) {
                long s = minPeso[v - valor[i]];
                if (s == Long.MAX_VALUE) continue;
                minPeso[v] = Math.min(minPeso[v],
                    s + peso[i]);
            }
        int melhor = 0;
        for (int v = 0; v <= soma; v++)
            if (minPeso[v] <= W) melhor = v;
        System.out.println(String.format(
            Locale.of("pt", "BR"),
            "colunas: %,d em vez de %,d",
            soma + 1, W + 1));
        System.out.println("melhor: R$ "
            + melhor * 100);
    }
}
```

```output
colunas: 66 em vez de 4.000.001
melhor: R$ 3500
```

```notes
14 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
16 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
24 = "A resposta: o maior v com minPeso[v] <= W."
```

```rust name=mochila_por_valor.rs
fn main() {
    // pesos em mg, valores em centenas de R$
    let peso: [u64; 3] = [1_000_000, 4_000_000, 3_000_000];
    let valor: [usize; 3] = [15, 30, 20];
    let cap: u64 = 4_000_000;
    let soma: usize = valor.iter().sum();
    // min_peso[v]: menor peso que soma valor v
    let mut min_peso = vec![u64::MAX; soma + 1];
    min_peso[0] = 0;
    for i in 0..peso.len() {
        for v in (valor[i]..=soma).rev() {
            let s = min_peso[v - valor[i]];
            if s == u64::MAX {
                continue;
            }
            min_peso[v] = min_peso[v].min(s + peso[i]);
        }
    }
    let mut melhor = 0;
    for v in 0..=soma {
        if min_peso[v] <= cap {
            melhor = v;
        }
    }
    println!("colunas: {} em vez de {}", soma + 1, cap + 1);
    println!("melhor: R$ {}", melhor * 100);
}
```

```output
colunas: 66 em vez de 4000001
melhor: R$ 3500
```

```notes
9 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
11 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
21 = "A resposta: o maior v com min_peso[v] <= cap."
```

```python name=mochila_por_valor.py
from math import inf

# pesos em mg, valores em centenas de R$
pesos = [1_000_000, 4_000_000, 3_000_000]
valores = [15, 30, 20]
capacidade = 4_000_000
soma = sum(valores)

# min_peso[v]: menor peso que soma valor v
min_peso = [0] + [inf] * soma
for peso, valor in zip(pesos, valores):
    for v in range(soma, valor - 1, -1):
        min_peso[v] = min(min_peso[v], min_peso[v - valor] + peso)

melhor = max(v for v, p in enumerate(min_peso) if p <= capacidade)
print(f"colunas: {soma + 1} em vez de {capacidade + 1:,}".replace(",", "."))
print(f"melhor: R$ {melhor * 100}")
```

```output
colunas: 66 em vez de 4.000.001
melhor: R$ 3500
```

```notes
10 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
12 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
15 = "A resposta: o maior v com min_peso[v] <= capacidade."
```

```go name=mochila_por_valor.go
package main

import (
	"fmt"
	"math"
)

func main() {
	// pesos em mg, valores em centenas de R$
	pesos := []int{1_000_000, 4_000_000, 3_000_000}
	valores := []int{15, 30, 20}
	capacidade := 4_000_000
	soma := 0
	for _, valor := range valores {
		soma += valor
	}
	// minPeso[v]: menor peso que soma valor v
	minPeso := make([]int, soma+1)
	for v := 1; v <= soma; v++ {
		minPeso[v] = math.MaxInt
	}
	for i, peso := range pesos {
		for v := soma; v >= valores[i]; v-- {
			s := minPeso[v-valores[i]]
			if s == math.MaxInt {
				continue
			}
			minPeso[v] = min(minPeso[v], s+peso)
		}
	}
	melhor := 0
	for v, p := range minPeso {
		if p <= capacidade {
			melhor = v
		}
	}
	fmt.Printf("colunas: %d em vez de %d\n", soma+1, capacidade+1)
	fmt.Println("melhor: R$", melhor*100)
}
```

```output
colunas: 66 em vez de 4000001
melhor: R$ 3500
```

```notes
20 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
23 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
33 = "A resposta: o maior v com minPeso[v] <= capacidade."
```

```typescript name=mochila-por-valor.ts
// pesos em mg, valores em centenas de R$
const pesos = [1_000_000, 4_000_000, 3_000_000];
const valores = [15, 30, 20];
const capacidade = 4_000_000;
const total = valores.reduce((soma, valor) => soma + valor, 0);

// minPeso[v]: menor peso que soma valor v
const minPeso = new Array<number>(total + 1).fill(Infinity);
minPeso[0] = 0;
valores.forEach((valor, item) => {
  for (let v = total; v >= valor; v--) {
    const levando = minPeso[v - valor] + pesos[item];
    minPeso[v] = Math.min(minPeso[v], levando);
  }
});

const melhor = minPeso.findLastIndex((peso) => peso <= capacidade);
const formatar = (n: number) => n.toLocaleString("pt-BR");
console.log(`colunas: ${formatar(total + 1)} em vez de ${formatar(capacidade + 1)}`);
console.log(`melhor: R$ ${melhor * 100}`);
```

```output
colunas: 66 em vez de 4.000.001
melhor: R$ 3500
```

```notes
9 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
11 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
17 = "A resposta: o maior v com minPeso[v] <= capacidade."
```

```kotlin name=mochila_por_valor.kt
import java.util.Locale

fun main() {
    // pesos em mg, valores em centenas de R$
    val pesos = intArrayOf(1_000_000, 4_000_000, 3_000_000)
    val valores = intArrayOf(15, 30, 20)
    val cap = 4_000_000L
    val soma = valores.sum()
    // minPeso[v]: menor peso que soma valor v
    val minPeso = LongArray(soma + 1) { Long.MAX_VALUE }
    minPeso[0] = 0
    for ((i, valor) in valores.withIndex())
        for (v in soma downTo valor) {
            val s = minPeso[v - valor]
            if (s == Long.MAX_VALUE) continue
            minPeso[v] = minOf(minPeso[v], s + pesos[i])
        }
    val melhor = minPeso.indexOfLast { it <= cap }
    println("colunas: %,d em vez de %,d".format(Locale.of("pt", "BR"), soma + 1, cap + 1))
    println("melhor: R$ ${melhor * 100}")
}
```

```output
colunas: 66 em vez de 4.000.001
melhor: R$ 3500
```

```notes
11 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
13 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
18 = "A resposta: o maior v com minPeso[v] <= cap."
```

```ruby name=mochila_por_valor.rb
# pesos em mg, valores em centenas de R$
pesos = [1_000_000, 4_000_000, 3_000_000]
valores = [15, 30, 20]
capacidade = 4_000_000
soma = valores.sum

# min_peso[v]: menor peso que soma valor v
min_peso = [0] + Array.new(soma, Float::INFINITY)
pesos.zip(valores) do |peso, valor|
  soma.downto(valor) do |v|
    min_peso[v] = [min_peso[v], min_peso[v - valor] + peso].min
  end
end

melhor = min_peso.rindex { it <= capacidade }
colunas = (capacidade + 1).to_s.reverse.scan(/\d{1,3}/).join(".").reverse
puts "colunas: #{soma + 1} em vez de #{colunas}"
puts "melhor: R$ #{melhor * 100}"
```

```output
colunas: 66 em vez de 4.000.001
melhor: R$ 3500
```

```notes
8 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
10 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
15 = "A resposta: o maior v com `min_peso[v]` <= capacidade."
```

```cpp name=mochila_por_valor.cpp
#include <algorithm>
#include <limits>
#include <numeric>
#include <print>
#include <string>
#include <vector>

// separador de milhar, posto na mao
std::string agrupado(long long v) {
    std::string s = std::to_string(v);
    for (int pos = static_cast<int>(s.size()) - 3; pos > 0; pos -= 3) {
        s.insert(pos, 1, '.');
    }
    return s;
}

int main() {
    // pesos em mg, valores em centenas de R$
    const std::vector<int> peso = {1'000'000, 4'000'000, 3'000'000};
    const std::vector<int> valor = {15, 30, 20};
    const long long W = 4'000'000;
    const int soma = std::accumulate(valor.begin(), valor.end(), 0);
    // peso_min[v]: menor peso que soma o valor v
    constexpr long long nenhum = std::numeric_limits<long long>::max();
    std::vector<long long> peso_min(soma + 1, nenhum);
    peso_min[0] = 0;
    for (std::size_t i = 0; i < peso.size(); ++i) {
        for (int v = soma; v >= valor[i]; --v) {
            const long long s = peso_min[v - valor[i]];
            if (s == nenhum)
                continue;
            peso_min[v] = std::min(peso_min[v], s + peso[i]);
        }
    }
    int melhor = 0;
    for (int v = 0; v <= soma; ++v) {
        if (peso_min[v] <= W)
            melhor = v;
    }
    std::println("colunas: {} em vez de {}", agrupado(soma + 1), agrupado(W + 1));
    std::println("melhor: R$ {}", melhor * 100);
}
```

```output
colunas: 66 em vez de 4.000.001
melhor: R$ 3500
```

```notes
26 = "Peso mínimo para atingir valor 0 é 0; o resto começa inalcançável."
28 = "De trás para frente, como a linha única do cap. 3: cada item entra uma vez."
37 = "A resposta: o maior v com peso_min[v] <= W."
```

## ideia.md

```md
# Quando a tabela erra, e quando nem precisa
- **Itens dependentes**: a Torre Eiffel deixa o Louvre mais barato, de 1,5 dia para 1. A tabela erra.
- Cada célula confia que o valor de um item não muda com os outros. Aí é solver, não tabela.
- **Mochila fracionária** (dá para levar pedaço, como grãos): o guloso por valor/kg é ótimo.
- **Busca fuzzy** não roda a tabela de edição contra cada palavra: o Elasticsearch (Lucene) usa autômatos de Levenshtein.
- Lá, fuzziness vai até 2 edições. AUTO: 0 até 2 letras, 1 de 3 a 5, 2 acima. Transposição conta 1.
```

```notes
4 = "Na 0/1 não: o item vai inteiro, e a melhor razão primeiro pode deixar capacidade que outra combinação preencheria."
```

```panel
kind = "table"
title = "Qual ferramenta"
header = ["Situação", "Ferramenta"]
rows = [
  ["pesos inteiros moderados", "tabela por peso"],
  ["valores pequenos, pesos enormes", "tabela por valor"],
  ["itens fracionários", "guloso por valor/kg"],
  ["itens dependentes ou várias restrições", "solver"],
  ["\"você quis dizer\" num catálogo grande", "fuzzy do índice, não um laço de Levenshtein"],
]
```
