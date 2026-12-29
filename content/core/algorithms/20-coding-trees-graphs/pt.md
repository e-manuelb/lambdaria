+++
title = "Árvores e grafos"
npc = "Kenji do Bonsai"
hello = [
  "Cada galho deste bonsai respeita o tronco, não só o galho de cima.",
  "E cada kata do quadro só vem depois dos katas que ele exige.",
]
after = "Faixa herdada na árvore, grau zero no grafo. Poda feita."

[techniques.inherited-range]
name = "Faixa herdada na BST"
desc = "Valide a BST passando (mín, máx) para baixo: a esquerda herda o nó como teto, a direita como piso."

[techniques.kahn-zero-in-degree]
name = "Kahn pelo grau zero"
desc = "Fila com quem tem grau de entrada 0; se a ordem final não tem todos os vértices, há ciclo."

[techniques.skip-stale-entry]
name = "Pular entrada velha"
desc = "No Dijkstra com fila de prioridade, reinsira ao melhorar e ignore quem sai do heap com distância maior que dist[u]."
+++

# Árvore: resolva os filhos, combine no nó

- A DFS resolve a esquerda, a direita e combina no nó: altura = 1 + max(esq, dir), O(n) e pilha O(h).
- Na BST cada nó respeita todos os ancestrais: passo a faixa (mín, máx) para baixo, com limites inalcançáveis.
- Na BFS por níveis, leio o tamanho da fila uma vez no começo da volta: é o tamanho do nível.
- Árvore degenerada deixa a recursão muito funda: uso pilha explícita ou BFS (no Java, não -Xss).

## ideia.md

```md
# Resolva os filhos, combine no nó
Organograma: a folha de pagamento sobe de baixo para cima. É a **DFS** (Depth-First Search, Busca em Profundidade).
Chamar nível por nível é a **BFS** (Breadth-First Search, Busca em Largura).
DFS em árvore: resolve a esquerda, resolve a direita, combina no nó. Custa O(n) de tempo e O(h) de pilha.
Numa **BST** (Binary Search Tree, Árvore Binária de Busca), cada nó respeita todos os ancestrais, não só o pai.
A validação desce com uma faixa (mín, máx): a esquerda herda o nó como teto.
```

```notes
4 = "Diâmetro é a mesma recursão: guarde esq + dir num máximo global."
```

```panel
kind = "table"
title = "O enunciado diz → pense em"
header = ["O enunciado diz", "Pense em", "Custo"]
rows = [
  ["\"Profundidade\", \"diâmetro\", \"é balanceada?\"", "DFS pós-ordem: resolve os filhos, combina", "O(n), pilha O(h)"],
  ["\"Nível por nível\", \"visão da direita\"", "BFS com o tamanho da fila por nível", "O(n)"],
  ["\"BST\", \"valide\", \"k-ésimo menor\"", "Em ordem; faixa (mín, máx) para validar", "O(h) a O(n)"],
  ["\"Ancestral comum mais baixo\"", "DFS: cada filho avisa se achou p ou q", "O(n)"],
]
```

## Arvore.java

```java
import java.util.*;

public class Arvore {
    record No(int val, No esq, No dir) {}

    static No f(int v) { return new No(v, null, null); }

    static int maxDepth(No r) {
        if (r == null) return 0;
        return 1 + Math.max(maxDepth(r.esq()),
                            maxDepth(r.dir()));
    }

    static List<List<Integer>> levelOrder(No raiz) {
        List<List<Integer>> out = new ArrayList<>();
        Deque<No> fila = new ArrayDeque<>();
        if (raiz != null) fila.add(raiz);
        while (!fila.isEmpty()) {
            List<Integer> nivel = new ArrayList<>();
            for (int n = fila.size(); n > 0; n--) {
                No x = fila.poll();
                nivel.add(x.val());
                if (x.esq() != null) fila.add(x.esq());
                if (x.dir() != null) fila.add(x.dir());
            }
            out.add(nivel);
        }
        return out;
    }

    static boolean valida(No r, long min, long max) {
        if (r == null) return true;
        if (r.val() <= min || r.val() >= max)
            return false;
        return valida(r.esq(), min, r.val())
            && valida(r.dir(), r.val(), max);
    }

    public static void main(String[] args) {
        No t = new No(3,
            new No(5, f(6), new No(2, f(7), f(4))),
            new No(1, f(0), f(8)));
        System.out.println(levelOrder(t));
        System.out.println("altura: " + maxDepth(t));
        No bst = new No(5, new No(3, null, f(6)), null);
        boolean ok = valida(bst,
            Long.MIN_VALUE, Long.MAX_VALUE);
        System.out.println("BST valida: " + ok);
    }
}
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
altura: 4
BST valida: false
```

```notes
10 = "Cada chamada ocupa a pilha da thread, que é fixa. Árvore em cadeia estoura; o -Xss só adia. Pilha explícita (ArrayDeque) põe a fronteira no heap."
20 = "Lido uma vez: esse número é o tamanho do nível. Dentro do laço a fila muda."
35 = "A esquerda herda o nó como teto: tudo abaixo precisa ser menor que ele."
```

```rust name=arvore.rs
use std::collections::VecDeque;

type Elo = Option<Box<No>>;

struct No {
    val: i32,
    esq: Elo,
    dir: Elo,
}

fn no(val: i32, esq: Elo, dir: Elo) -> Elo {
    Some(Box::new(No { val, esq, dir }))
}

fn folha(v: i32) -> Elo {
    no(v, None, None)
}

fn altura(r: &Elo) -> usize {
    match r {
        None => 0,
        Some(n) => 1 + altura(&n.esq).max(altura(&n.dir)),
    }
}

fn por_nivel(raiz: &Elo) -> Vec<Vec<i32>> {
    let mut saida = Vec::new();
    let mut fila: VecDeque<&No> = VecDeque::new();
    if let Some(r) = raiz {
        fila.push_back(r);
    }
    while !fila.is_empty() {
        let mut nivel = Vec::new();
        for _ in 0..fila.len() {
            let x = fila.pop_front().unwrap();
            nivel.push(x.val);
            if let Some(l) = &x.esq {
                fila.push_back(l);
            }
            if let Some(r) = &x.dir {
                fila.push_back(r);
            }
        }
        saida.push(nivel);
    }
    saida
}

fn valida(r: &Elo, min: i64, max: i64) -> bool {
    let Some(n) = r else { return true };
    let v = n.val as i64;
    if v <= min || v >= max {
        return false;
    }
    valida(&n.esq, min, v) && valida(&n.dir, v, max)
}

fn main() {
    let t = no(
        3,
        no(5, folha(6), no(2, folha(7), folha(4))),
        no(1, folha(0), folha(8)),
    );
    println!("{:?}", por_nivel(&t));
    println!("altura: {}", altura(&t));
    let bst = no(5, no(3, None, folha(6)), None);
    let ok = valida(&bst, i64::MIN, i64::MAX);
    println!("BST valida: {ok}");
}
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
altura: 4
BST valida: false
```

```notes
22 = "Cada chamada ocupa a pilha da thread, que é fixa. Árvore em cadeia estoura. Pilha explícita (`Vec`) põe a fronteira no heap."
34 = "Lido uma vez: `fila.len()` é avaliado antes do laço, então é o tamanho do nível."
55 = "A esquerda herda o nó como teto: tudo abaixo precisa ser menor que ele."
```

```python name=arvore.py
from collections import deque


class No:
    def __init__(self, val, esq=None, dir=None):
        self.val, self.esq, self.dir = val, esq, dir


def altura(r):
    if r is None:
        return 0
    return 1 + max(altura(r.esq), altura(r.dir))


def por_nivel(raiz):
    saida = []
    fila = deque([raiz] if raiz else [])
    while fila:
        nivel = []
        for _ in range(len(fila)):
            x = fila.popleft()
            nivel.append(x.val)
            if x.esq:
                fila.append(x.esq)
            if x.dir:
                fila.append(x.dir)
        saida.append(nivel)
    return saida


def valida(r, minimo=float("-inf"), maximo=float("inf")):
    if r is None:
        return True
    if not minimo < r.val < maximo:
        return False
    return valida(r.esq, minimo, r.val) and valida(r.dir, r.val, maximo)


t = No(3,
       No(5, No(6), No(2, No(7), No(4))),
       No(1, No(0), No(8)))
print(por_nivel(t))
print(f"altura: {altura(t)}")
bst = No(5, No(3, None, No(6)))
print(f"BST valida: {valida(bst)}")
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
altura: 4
BST valida: False
```

```notes
9 = "O CPython para em 1.000 chamadas aninhadas por padrão: percorrer uma árvore em cadeia mais funda que isso levanta `RecursionError`. Uma pilha explícita (uma lista) guarda a fronteira no heap."
20 = "Leia uma vez: `range(len(fila))` é montado antes de o laço começar, então é o tamanho do nível."
36 = "A esquerda herda o nó como teto: tudo abaixo precisa ser menor."
```

```typescript name=arvore.ts
type Arvore = { valor: number; esq?: Arvore; dir?: Arvore };

const no = (valor: number, esq?: Arvore, dir?: Arvore): Arvore => ({ valor, esq, dir });

function altura(a?: Arvore): number {
  if (!a) return 0;
  return 1 + Math.max(altura(a.esq), altura(a.dir));
}

function porNivel(raiz: Arvore): number[][] {
  const fila = [raiz];
  const niveis: number[][] = [];
  let inicio = 0;
  while (inicio < fila.length) {
    const nivel: number[] = [];
    for (let faltam = fila.length - inicio; faltam > 0; faltam--) {
      const a = fila[inicio++];
      nivel.push(a.valor);
      if (a.esq) fila.push(a.esq);
      if (a.dir) fila.push(a.dir);
    }
    niveis.push(nivel);
  }
  return niveis;
}

function ehBst(a?: Arvore, min = -Infinity, max = Infinity): boolean {
  if (!a) return true;
  if (a.valor <= min || a.valor >= max) return false;
  return ehBst(a.esq, min, a.valor) && ehBst(a.dir, a.valor, max);
}

const arvore = no(3,
  no(5, no(6), no(2, no(7), no(4))),
  no(1, no(0), no(8)));
console.log(JSON.stringify(porNivel(arvore)));
console.log(`altura: ${altura(arvore)}`);
console.log(`BST valida: ${ehBst(no(5, no(3, undefined, no(6))))}`);
```

```output
[[3],[5,1],[6,2,0,8],[7,4]]
altura: 4
BST valida: false
```

```notes
7 = "Cada chamada usa a pilha de chamadas, que é limitada. Uma corrente funda o bastante lança `RangeError`. Uma pilha explícita (um array) deixa a fronteira no heap."
16 = "Lido uma vez, antes de o laço começar: é o tamanho do nível. O índice de início também evita o `shift()`, que move os itens que sobram."
30 = "A esquerda herda o nó como teto: tudo abaixo dela tem de ser menor."
```

```go name=arvore.go
package main

import (
	"fmt"
	"math"
)

type No struct {
	val      int
	esq, dir *No
}

func folha(v int) *No {
	return &No{val: v}
}

func altura(r *No) int {
	if r == nil {
		return 0
	}
	return 1 + max(altura(r.esq),
		altura(r.dir))
}

func porNivel(raiz *No) [][]int {
	var saida [][]int
	var fila []*No
	if raiz != nil {
		fila = append(fila, raiz)
	}
	for len(fila) > 0 {
		var nivel []int
		for range len(fila) {
			x := fila[0]
			fila = fila[1:]
			nivel = append(nivel, x.val)
			if x.esq != nil {
				fila = append(fila, x.esq)
			}
			if x.dir != nil {
				fila = append(fila, x.dir)
			}
		}
		saida = append(saida, nivel)
	}
	return saida
}

func valida(r *No, min, max int) bool {
	if r == nil {
		return true
	}
	if r.val <= min || r.val >= max {
		return false
	}
	return valida(r.esq, min, r.val) &&
		valida(r.dir, r.val, max)
}

func main() {
	t := &No{3,
		&No{5, folha(6), &No{2, folha(7), folha(4)}},
		&No{1, folha(0), folha(8)}}
	fmt.Println(porNivel(t))
	fmt.Println("altura:", altura(t))
	bst := &No{5, &No{3, nil, folha(6)}, nil}
	ok := valida(bst, math.MinInt, math.MaxInt)
	fmt.Println("BST valida:", ok)
}
```

```output
[[3] [5 1] [6 2 0 8] [7 4]]
altura: 4
BST valida: false
```

```notes
17 = "A pilha cresce até 1 GB (64 bits); depois o programa morre, sem `recover`."
33 = "`len(fila)`: lido só uma vez."
56 = "A esquerda herda o nó como teto."
```

```kotlin name=arvore.kt
data class No(
    val v: Int, val esq: No? = null, val dir: No? = null,
)

fun altura(r: No?): Int =
    if (r == null) 0
    else 1 + maxOf(altura(r.esq), altura(r.dir))

fun porNivel(raiz: No?): List<List<Int>> {
    val out = mutableListOf<List<Int>>()
    val fila = ArrayDeque<No>()
    raiz?.let { fila.add(it) }
    while (fila.isNotEmpty()) {
        out.add(List(fila.size) {
            val x = fila.removeFirst()
            x.esq?.let { fila.add(it) }
            x.dir?.let { fila.add(it) }
            x.v
        })
    }
    return out
}

fun valida(r: No?, min: Long, max: Long): Boolean {
    if (r == null) return true
    if (r.v <= min || r.v >= max) return false
    return valida(r.esq, min, r.v.toLong()) &&
        valida(r.dir, r.v.toLong(), max)
}

fun main() {
    val t = No(3,
        No(5, No(6), No(2, No(7), No(4))),
        No(1, No(0), No(8)))
    println(porNivel(t))
    println("altura: ${altura(t)}")
    val bst = No(5, No(3, dir = No(6)))
    val ok = valida(bst, Long.MIN_VALUE, Long.MAX_VALUE)
    println("BST válida: $ok")
}
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
altura: 4
BST válida: false
```

```notes
7 = "Árvore em cadeia estoura a pilha da thread; o -Xss só adia."
14 = "Lido uma vez: o tamanho do nível."
27 = "A esquerda herda o nó como teto: tudo abaixo precisa ser menor que ele."
```

```ruby name=arvore.rb
No = Data.define(:val, :esq, :dir) do
  def initialize(val:, esq: nil, dir: nil) = super
end

def folha(val) = No.new(val)

def altura(nodo)
  return 0 unless nodo

  1 + [altura(nodo.esq), altura(nodo.dir)].max
end

def por_nivel(raiz)
  saida = []
  fila = [raiz].compact
  until fila.empty?
    saida << Array.new(fila.size) do
      x = fila.shift
      fila.push(*[x.esq, x.dir].compact)
      x.val
    end
  end
  saida
end

def valida?(nodo, min = -Float::INFINITY, max = Float::INFINITY)
  return true unless nodo
  return false unless nodo.val > min && nodo.val < max

  valida?(nodo.esq, min, nodo.val) &&
    valida?(nodo.dir, nodo.val, max)
end

t = No.new(
  3,
  No.new(5, folha(6), No.new(2, folha(7), folha(4))),
  No.new(1, folha(0), folha(8))
)
p por_nivel(t)
puts "altura: #{altura(t)}"
bst = No.new(5, No.new(3, nil, folha(6)), nil)
puts "BST válida: #{valida?(bst)}"
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
altura: 4
BST válida: false
```

```notes
8 = "Cada chamada usa um quadro de pilha: uma árvore em corrente pode estourar (SystemStackError). Uma pilha num Array evita isso."
17 = "Lido uma vez só: esse número é o tamanho do nível. Dentro do bloco a fila muda."
30 = "À esquerda, o nó vira teto: abaixo, tudo é menor."
```

```csharp name=Arvore.cs
var t = new No(3,
    new No(5, F(6), new No(2, F(7), F(4))),
    new No(1, F(0), F(8)));
var niveis = LevelOrder(t)
    .Select(n => $"[{string.Join(", ", n)}]");
Console.WriteLine($"[{string.Join(", ", niveis)}]");
Console.WriteLine($"altura: {MaxDepth(t)}");
var bst = new No(5, new No(3, null, F(6)), null);
var ok = Valida(bst, long.MinValue, long.MaxValue);
Console.WriteLine($"BST valida: {ok}");

static No F(int v) => new(v, null, null);

static int MaxDepth(No? r)
{
    if (r is null) return 0;
    return 1 + Math.Max(MaxDepth(r.Esq),
        MaxDepth(r.Dir));
}

static List<List<int>> LevelOrder(No? raiz)
{
    var saida = new List<List<int>>();
    var fila = new Queue<No>();
    if (raiz is not null) fila.Enqueue(raiz);
    while (fila.Count > 0)
    {
        var nivel = new List<int>();
        for (var n = fila.Count; n > 0; n--)
        {
            var x = fila.Dequeue();
            nivel.Add(x.Val);
            if (x.Esq is not null) fila.Enqueue(x.Esq);
            if (x.Dir is not null) fila.Enqueue(x.Dir);
        }
        saida.Add(nivel);
    }
    return saida;
}

static bool Valida(No? r, long min, long max)
{
    if (r is null) return true;
    if (r.Val <= min || r.Val >= max) return false;
    return Valida(r.Esq, min, r.Val)
        && Valida(r.Dir, r.Val, max);
}

record No(int Val, No? Esq, No? Dir);
```

```output
[[3], [5, 1], [6, 2, 0, 8], [7, 4]]
altura: 4
BST valida: False
```

```notes
17 = "Árvore em corrente pode estourar a pilha de chamadas. Stack<T> guarda os pendentes no heap."
29 = "Lido uma vez: é o tamanho do nível."
45 = "À esquerda, o nó vira o teto."
```

## armadilha.java

{{quiz:c1-trap-1}}

## incidente-categorias.log

{{quiz:c1-incident-1}}

# Menor caminho: a onda e o heap

- Sem pesos, a BFS dá o menor caminho: visita por camadas de distância, então a 1ª chegada é a mais curta. A DFS pode chegar antes por um caminho longo.
- Marco visitado ao enfileirar, não ao tirar. Grade é grafo implícito: vizinhos saem de um vetor de direções.
- Com pesos não negativos troco a fila por um heap: Dijkstra. Em vez de diminuir a prioridade no lugar, reinsiro e pulo a entrada velha.
- Com peso negativo o Dijkstra erra, porque um nó fechado nunca é revisto: uso Bellman-Ford, O(V · E).

## ideia.md

```md
# A onda e o heap
Pedra no lago: a onda anda em anéis. A BFS visita por camadas de distância, então a 1ª chegada é a mais curta.
Grade é grafo implícito: os vizinhos saem de um vetor de direções, com limites checados antes.
**Marque ao enfileirar**, não ao tirar: senão a mesma célula entra várias vezes.
Pesos ≥ 0: troque a fila por um heap. É o Dijkstra.
Não diminua prioridade no lugar: reinsira e pule a entrada velha (`d > dist[u]`).
```

```notes
2 = "Multi-origem (laranjas apodrecendo): ponha todas as fontes na fila antes de começar."
3 = "Quer o caminho, não só a distância? Guarde o pai de cada célula."
5 = "Por que ≥ 0: o nó que sai do heap fica fechado, porque somar pesos ≥ 0 nunca barateia um caminho. O Dijkstra não volta a ele."
```

```panel
kind = "table"
title = "Pesos → algoritmo"
header = ["Pesos", "Algoritmo", "Custo"]
rows = [
  ["todos iguais", "BFS", "O(V + E)"],
  ["≥ 0", "Dijkstra", "O((V + E) log V)"],
  ["negativos", "Bellman-Ford", "O(V · E)"],
]
```

## Grade.java

```java
import java.util.*;

public class Grade {
    static int adds;

    static int passos(char[][] g, boolean cedo) {
        int L = g.length, C = g[0].length;
        int[][] dist = new int[L][C];
        for (int[] r : dist) Arrays.fill(r, -1);
        Deque<int[]> fila = new ArrayDeque<>();
        fila.add(new int[] {0, 0, 0});
        adds = 1;
        if (cedo) dist[0][0] = 0;
        int[][] dirs = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};
        while (!fila.isEmpty()) {
            int[] c = fila.poll();
            if (!cedo) {
                if (dist[c[0]][c[1]] >= 0) continue;
                dist[c[0]][c[1]] = c[2];
            }
            if (c[0] == L - 1 && c[1] == C - 1)
                return c[2];
            for (int[] d : dirs) {
                int l = c[0] + d[0], k = c[1] + d[1];
                if (l < 0 || l >= L || k < 0 || k >= C
                    || g[l][k] == '#' || dist[l][k] >= 0)
                    continue;
                if (cedo) dist[l][k] = c[2] + 1;
                fila.add(new int[] {l, k, c[2] + 1});
                adds++;
            }
        }
        return -1;
    }

    static char[][] aberta(int n) {
        char[][] g = new char[n][n];
        for (char[] r : g) Arrays.fill(r, '.');
        return g;
    }

    public static void main(String[] args) {
        String[] m = {"..#.", ".##.", "....", "#.#."};
        char[][] p = new char[4][];
        for (int i = 0; i < 4; i++)
            p[i] = m[i].toCharArray();
        System.out.println("4x4: " + passos(p, true));
        for (boolean cedo : List.of(true, false)) {
            int d = passos(aberta(30), cedo);
            System.out.println((cedo ? "ao enfileirar"
                : "ao tirar") + ": dist " + d
                + ", add " + adds);
        }
    }
}
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao tirar: dist 58, add 1741
```

```notes
28 = "Marca aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica quase metade."
```

```rust name=grade.rs
use std::collections::VecDeque;

fn passos(g: &[Vec<u8>], cedo: bool) -> (i32, usize) {
    let (lins, cols) = (g.len(), g[0].len());
    let mut dist = vec![vec![-1; cols]; lins];
    let mut fila = VecDeque::new();
    fila.push_back((0usize, 0usize, 0));
    let mut adds = 1;
    if cedo {
        dist[0][0] = 0;
    }
    while let Some((r0, c0, d0)) = fila.pop_front() {
        if !cedo {
            if dist[r0][c0] >= 0 {
                continue;
            }
            dist[r0][c0] = d0;
        }
        if r0 == lins - 1 && c0 == cols - 1 {
            return (d0, adds);
        }
        for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (r, c) = (r0 as isize + dr, c0 as isize + dc);
            if r < 0 || r >= lins as isize || c < 0 || c >= cols as isize {
                continue;
            }
            let (r, c) = (r as usize, c as usize);
            if g[r][c] == b'#' || dist[r][c] >= 0 {
                continue;
            }
            if cedo {
                dist[r][c] = d0 + 1;
            }
            fila.push_back((r, c, d0 + 1));
            adds += 1;
        }
    }
    (-1, adds)
}

fn aberta(n: usize) -> Vec<Vec<u8>> {
    vec![vec![b'.'; n]; n]
}

fn main() {
    let m = ["..#.", ".##.", "....", "#.#."];
    let p: Vec<Vec<u8>> = m.iter().map(|s| s.bytes().collect()).collect();
    println!("4x4: {}", passos(&p, true).0);
    for cedo in [true, false] {
        let (d, adds) = passos(&aberta(30), cedo);
        let quando = if cedo { "ao enfileirar" } else { "ao tirar" };
        println!("{quando}: dist {d}, add {adds}");
    }
}
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao tirar: dist 58, add 1741
```

```notes
32 = "Marca aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica quase metade."
```

```python name=grade.py
from collections import deque


def passos(g, cedo):
    linhas, colunas = len(g), len(g[0])
    dist = [[-1] * colunas for _ in range(linhas)]
    fila = deque([(0, 0, 0)])
    adds = 1
    if cedo:
        dist[0][0] = 0
    while fila:
        r0, c0, d0 = fila.popleft()
        if not cedo:
            if dist[r0][c0] >= 0:
                continue
            dist[r0][c0] = d0
        if (r0, c0) == (linhas - 1, colunas - 1):
            return d0, adds
        for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            r, c = r0 + dr, c0 + dc
            if not (0 <= r < linhas and 0 <= c < colunas):
                continue
            if g[r][c] == "#" or dist[r][c] >= 0:
                continue
            if cedo:
                dist[r][c] = d0 + 1
            fila.append((r, c, d0 + 1))
            adds += 1
    return -1, adds


def aberta(n):
    return ["." * n] * n


pequena = ["..#.", ".##.", "....", "#.#."]
print(f"4x4: {passos(pequena, True)[0]}")
for cedo in (True, False):
    d, adds = passos(aberta(30), cedo)
    quando = "ao enfileirar" if cedo else "ao desenfileirar"
    print(f"{quando}: dist {d}, add {adds}")
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao desenfileirar: dist 58, add 1741
```

```notes
21 = "Teste as duas pontas: em Python um índice negativo não falha, ele lê do outro lado da lista."
26 = "Marque aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica quase com a metade do tamanho."
```

```typescript name=grade.ts
type Visita = [linha: number, coluna: number, dist: number];

const direcoes = [[1, 0], [-1, 0], [0, 1], [0, -1]];

function passos(grade: string[], cedo: boolean): { dist: number; adds: number } {
  const linhas = grade.length;
  const colunas = grade[0].length;
  const dist = grade.map(() => new Array<number>(colunas).fill(-1));
  const fila: Visita[] = [[0, 0, 0]];
  if (cedo) dist[0][0] = 0;
  for (const [linha, coluna, d] of fila) {
    if (!cedo) {
      if (dist[linha][coluna] >= 0) continue;
      dist[linha][coluna] = d;
    }
    if (linha === linhas - 1 && coluna === colunas - 1) return { dist: d, adds: fila.length };
    for (const [dl, dc] of direcoes) {
      const l = linha + dl;
      const c = coluna + dc;
      if (l < 0 || l >= linhas || c < 0 || c >= colunas) continue;
      if (grade[l][c] === "#" || dist[l][c] >= 0) continue;
      if (cedo) dist[l][c] = d + 1;
      fila.push([l, c, d + 1]);
    }
  }
  return { dist: -1, adds: fila.length };
}

const aberta = (n: number) => new Array<string>(n).fill(".".repeat(n));

console.log(`4x4: ${passos(["..#.", ".##.", "....", "#.#."], true).dist}`);
for (const cedo of [true, false]) {
  const { dist, adds } = passos(aberta(30), cedo);
  const quando = cedo ? "ao enfileirar" : "ao desenfileirar";
  console.log(`${quando}: dist ${dist}, add ${adds}`);
}
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao desenfileirar: dist 58, add 1741
```

```notes
11 = "O `for...of` também visita o que entra durante o laço, então o array serve de fila, sem `shift()`."
22 = "Marque aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica quase na metade."
```

```go name=grade.go
package main

import (
	"bytes"
	"fmt"
)

type visita struct{ r, c, d int }

func passos(g [][]byte, cedo bool) (int, int) {
	lins, cols := len(g), len(g[0])
	dist := make([][]int, lins)
	for i := range dist {
		dist[i] = make([]int, cols)
		for j := range dist[i] {
			dist[i][j] = -1
		}
	}
	fila := []visita{{0, 0, 0}}
	adds := 1
	if cedo {
		dist[0][0] = 0
	}
	dirs := [][2]int{{1, 0}, {-1, 0}, {0, 1}, {0, -1}}
	for len(fila) > 0 {
		v := fila[0]
		fila = fila[1:]
		if !cedo {
			if dist[v.r][v.c] >= 0 {
				continue
			}
			dist[v.r][v.c] = v.d
		}
		if v.r == lins-1 && v.c == cols-1 {
			return v.d, adds
		}
		for _, d := range dirs {
			r, c := v.r+d[0], v.c+d[1]
			if r < 0 || r >= lins || c < 0 || c >= cols ||
				g[r][c] == '#' || dist[r][c] >= 0 {
				continue
			}
			if cedo {
				dist[r][c] = v.d + 1
			}
			fila = append(fila, visita{r, c, v.d + 1})
			adds++
		}
	}
	return -1, adds
}

func aberta(n int) [][]byte {
	g := make([][]byte, n)
	for i := range g {
		g[i] = bytes.Repeat([]byte("."), n)
	}
	return g
}

func main() {
	var p [][]byte
	for _, linha := range []string{"..#.", ".##.", "....", "#.#."} {
		p = append(p, []byte(linha))
	}
	d, _ := passos(p, true)
	fmt.Println("4x4:", d)
	for _, cedo := range []bool{true, false} {
		d, adds := passos(aberta(30), cedo)
		quando := "ao tirar"
		if cedo {
			quando = "ao enfileirar"
		}
		fmt.Printf("%s: dist %d, add %d\n", quando, d, adds)
	}
}
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao tirar: dist 58, add 1741
```

```notes
44 = "Marque aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica quase pela metade."
```

```kotlin name=grade.kt
var adds = 0

data class Celula(val r: Int, val c: Int, val d: Int)

fun passos(g: List<String>, cedo: Boolean): Int {
    val linhas = g.size
    val colunas = g[0].length
    val dist = Array(linhas) { IntArray(colunas) { -1 } }
    val fila = ArrayDeque<Celula>()
    fila.add(Celula(0, 0, 0))
    adds = 1
    if (cedo) dist[0][0] = 0
    val dirs = listOf(1 to 0, -1 to 0, 0 to 1, 0 to -1)
    while (fila.isNotEmpty()) {
        val (r, c, d) = fila.removeFirst()
        if (!cedo) {
            if (dist[r][c] >= 0) continue
            dist[r][c] = d
        }
        if (r == linhas - 1 && c == colunas - 1) return d
        for ((dr, dc) in dirs) {
            val y = r + dr
            val x = c + dc
            if (y !in 0 until linhas || x !in 0 until colunas ||
                g[y][x] == '#' || dist[y][x] >= 0) continue
            if (cedo) dist[y][x] = d + 1
            fila.add(Celula(y, x, d + 1))
            adds++
        }
    }
    return -1
}

fun aberta(n: Int) = List(n) { ".".repeat(n) }

fun main() {
    val pequena = listOf("..#.", ".##.", "....", "#.#.")
    println("4x4: ${passos(pequena, true)}")
    for (cedo in listOf(true, false)) {
        val d = passos(aberta(30), cedo)
        val nome = if (cedo) "ao enfileirar" else "ao desenfileirar"
        println("$nome: dist $d, add $adds")
    }
}
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao desenfileirar: dist 58, add 1741
```

```notes
26 = "Marca aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica quase metade."
```

```ruby name=grade.rb
DIRECOES = [[1, 0], [-1, 0], [0, 1], [0, -1]].freeze

def vizinhos(grade, lin, col)
  casas = DIRECOES.map { |baixo, direita| [lin + baixo, col + direita] }
  casas.select do |y, x|
    y.between?(0, grade.size - 1) && x.between?(0, grade[0].size - 1) && grade[y][x] != "#"
  end
end

def entram(casas, vistos, cedo)
  return casas.select { vistos.add?(it) } if cedo

  casas.reject { vistos.include?(it) }
end

def meta(grade) = [grade.size - 1, grade[0].size - 1]

def passos(grade, cedo)
  vistos = Set.new(cedo ? [[0, 0]] : [])
  fila = [[0, 0, 0]] # sem shift: o each visita o que entra depois
  fila.each do |lin, col, dist|
    next unless cedo || vistos.add?([lin, col])
    return [dist, fila.size] if [lin, col] == meta(grade)

    novas = entram(vizinhos(grade, lin, col), vistos, cedo)
    fila.concat(novas.map { [*it, dist + 1] })
  end
  [-1, fila.size]
end

pequena = ["..#.", ".##.", "....", "#.#."]
puts "4x4: #{passos(pequena, true).first}"
[true, false].each do |cedo|
  d, adds = passos(Array.new(30, "." * 30), cedo)
  nome = cedo ? "ao enfileirar" : "ao desenfileirar"
  puts "#{nome}: dist #{d}, add #{adds}"
end
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao desenfileirar: dist 58, add 1741
```

```notes
11 = "Marque aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica quase com metade do tamanho."
20 = "A fila só cresce: o each visita também o que o concat acrescenta. No fim, o tamanho é o número de entradas."
```

```csharp name=Grade.cs
string[] m = ["..#.", ".##.", "....", "#.#."];
char[][] p = [.. m.Select(l => l.ToCharArray())];
Console.WriteLine($"4x4: {Passos(p, true).Dist}");
foreach (var cedo in new[] { true, false })
{
    var (d, adds) = Passos(Aberta(30), cedo);
    var quando = cedo
        ? "ao enfileirar"
        : "ao tirar";
    Console.WriteLine($"{quando}: dist {d}, add {adds}");
}

static char[][] Aberta(int n) =>
    [.. Enumerable.Range(0, n)
        .Select(_ => new string('.', n).ToCharArray())];

static (int Dist, int Adds) Passos(char[][] g, bool cedo)
{
    int L = g.Length, C = g[0].Length;
    var dist = new int[L, C];
    for (var i = 0; i < L; i++)
        for (var j = 0; j < C; j++)
            dist[i, j] = -1;
    var fila = new Queue<(int L, int C, int D)>();
    fila.Enqueue((0, 0, 0));
    var adds = 1;
    if (cedo) dist[0, 0] = 0;
    (int, int)[] dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    while (fila.Count > 0)
    {
        var (r, c, d) = fila.Dequeue();
        if (!cedo)
        {
            if (dist[r, c] >= 0) continue;
            dist[r, c] = d;
        }
        if (r == L - 1 && c == C - 1) return (d, adds);
        foreach (var (dr, dc) in dirs)
        {
            int l = r + dr, k = c + dc;
            if (l < 0 || l >= L || k < 0 || k >= C
                || g[l][k] == '#' || dist[l, k] >= 0)
                continue;
            if (cedo) dist[l, k] = d + 1;
            fila.Enqueue((l, k, d + 1));
            adds++;
        }
    }
    return (-1, adds);
}
```

```output
4x4: 6
ao enfileirar: dist 58, add 900
ao tirar: dist 58, add 1741
```

```notes
44 = "Marque aqui, ao enfileirar: a célula não entra de novo. A resposta é a mesma, mas a fila fica com quase metade do tamanho."
```

## Rede.java

```java
import java.util.*;

public class Rede {
    // t[i] = {de, para, peso}
    static int tempo(int[][] t, int n, int k) {
        List<List<int[]>> adj = new ArrayList<>();
        for (int i = 0; i <= n; i++)
            adj.add(new ArrayList<>());
        for (int[] e : t)
            adj.get(e[0]).add(new int[] {e[1], e[2]});
        int[] dist = new int[n + 1];
        Arrays.fill(dist, Integer.MAX_VALUE);
        dist[k] = 0;
        PriorityQueue<int[]> pq = new PriorityQueue<>(
            Comparator.comparingInt(x -> x[1]));
        pq.add(new int[] {k, 0});
        while (!pq.isEmpty()) {
            int[] cur = pq.poll();
            int u = cur[0];
            if (cur[1] > dist[u]) {
                System.out.println("pulou (" + u + ", "
                    + cur[1] + "): dist[" + u + "] ja e "
                    + dist[u]);
                continue;
            }
            for (int[] e : adj.get(u)) {
                int nd = dist[u] + e[1];
                if (nd < dist[e[0]]) {
                    dist[e[0]] = nd;
                    pq.add(new int[] {e[0], nd});
                }
            }
        }
        int max = 0;
        for (int i = 1; i <= n; i++) {
            if (dist[i] == Integer.MAX_VALUE) return -1;
            max = Math.max(max, dist[i]);
        }
        return max;
    }

    public static void main(String[] args) {
        int[][] rede = {{1, 2, 7}, {1, 3, 2}, {3, 2, 1}};
        System.out.println("tempo ate todos: "
            + tempo(rede, 3, 1));
    }
}
```

```output
pulou (2, 7): dist[2] ja e 3
tempo ate todos: 3
```

```notes
24 = "Tirar a velha da fila com remove(Object) é O(n): não use. Pular é O(1)."
```

```rust name=rede.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// t[i] = (from, to, peso)
fn tempo(t: &[(usize, usize, i32)], n: usize, k: usize) -> i32 {
    let mut adj = vec![Vec::new(); n + 1];
    for &(a, b, w) in t {
        adj[a].push((b, w));
    }
    let mut dist = vec![i32::MAX; n + 1];
    dist[k] = 0;
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0, k)));
    while let Some(Reverse((d, u))) = pq.pop() {
        if d > dist[u] {
            println!("pulou ({u}, {d}): dist[{u}] ja e {}", dist[u]);
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = dist[u] + w;
            if nd < dist[v] {
                dist[v] = nd;
                pq.push(Reverse((nd, v)));
            }
        }
    }
    let mut max = 0;
    for i in 1..=n {
        if dist[i] == i32::MAX {
            return -1;
        }
        max = max.max(dist[i]);
    }
    max
}

fn main() {
    let rede = [(1, 2, 7), (1, 3, 2), (3, 2, 1)];
    println!("tempo ate todos: {}", tempo(&rede, 3, 1));
}
```

```output
pulou (2, 7): dist[2] ja e 3
tempo ate todos: 3
```

```notes
15 = "Tirar a velha do heap com `retain` é O(n): não use. Pular é O(1)."
```

```python name=rede.py
import heapq


# t[i] = (de, para, peso)
def tempo(t, n, k):
    adj = [[] for _ in range(n + 1)]
    for a, b, w in t:
        adj[a].append((b, w))
    dist = [float("inf")] * (n + 1)
    dist[k] = 0
    pq = [(0, k)]
    while pq:
        d, u = heapq.heappop(pq)
        if d > dist[u]:
            print(f"pulou ({u}, {d}): dist[{u}] ja e {dist[u]}")
            continue
        for v, w in adj[u]:
            nd = dist[u] + w
            if nd < dist[v]:
                dist[v] = nd
                heapq.heappush(pq, (nd, v))
    longe = max(dist[1:])
    return -1 if longe == float("inf") else longe


rede = [(1, 2, 7), (1, 3, 2), (3, 2, 1)]
print(f"tempo ate todos: {tempo(rede, 3, 1)}")
```

```output
pulou (2, 7): dist[2] ja e 3
tempo ate todos: 3
```

```notes
14 = "O `heapq` não tem decrease-key: pule a entrada velha quando ela sair."
21 = "Distância primeiro na tupla: o `heapq` compara tuplas a partir do primeiro elemento."
```

```typescript name=rede.ts
class HeapMin {
  readonly itens: [dist: number, no: number][] = [];

  push(dist: number, no: number): void {
    let i = this.itens.length;
    while (i > 0) {
      const pai = (i - 1) >> 1;
      if (this.itens[pai][0] <= dist) break;
      this.itens[i] = this.itens[pai];
      i = pai;
    }
    this.itens[i] = [dist, no];
  }

  pop(): [dist: number, no: number] {
    const topo = this.itens[0];
    const ultimo = this.itens.pop()!;
    let i = 0;
    while (2 * i + 1 < this.itens.length) {
      let filho = 2 * i + 1;
      if (this.itens[filho + 1]?.[0] < this.itens[filho][0]) filho++;
      if (this.itens[filho][0] >= ultimo[0]) break;
      this.itens[i] = this.itens[filho];
      i = filho;
    }
    if (this.itens.length > 0) this.itens[i] = ultimo;
    return topo;
  }
}

// cada aresta é [de, para, peso]
function tempoAteTodos(arestas: number[][], n: number, origem: number): number {
  const adj = Array.from({ length: n + 1 }, (): [number, number][] => []);
  for (const [de, para, peso] of arestas) adj[de].push([para, peso]);
  const dist = new Array<number>(n + 1).fill(Infinity);
  dist[origem] = 0;
  const heap = new HeapMin();
  heap.push(0, origem);
  while (heap.itens.length > 0) {
    const [d, u] = heap.pop();
    if (d > dist[u]) {
      console.log(`pulou (${u}, ${d}): dist[${u}] ja e ${dist[u]}`);
      continue;
    }
    for (const [v, peso] of adj[u]) {
      const nd = dist[u] + peso;
      if (nd < dist[v]) {
        dist[v] = nd;
        heap.push(nd, v);
      }
    }
  }
  const longe = Math.max(...dist.slice(1));
  return longe === Infinity ? -1 : longe;
}

console.log(`tempo ate todos: ${tempoAteTodos([[1, 2, 7], [1, 3, 2], [3, 2, 1]], 3, 1)}`);
```

```output
pulou (2, 7): dist[2] ja e 3
tempo ate todos: 3
```

```notes
1 = "O JavaScript não traz heap pronto: basta um array em que o pai nunca é maior que os filhos."
41 = "Achar a entrada velha para removê-la seria varrer o heap, O(n). Pular na saída é O(1)."
```

```go name=rede.go
package main

import (
	"container/heap"
	"fmt"
	"math"
	"slices"
)

type item struct{ no, dist int }

type filaMin []item

func (h filaMin) Len() int           { return len(h) }
func (h filaMin) Less(i, j int) bool { return h[i].dist < h[j].dist }
func (h filaMin) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *filaMin) Push(x any)        { *h = append(*h, x.(item)) }
func (h *filaMin) Pop() any {
	ultimo := (*h)[len(*h)-1]
	*h = (*h)[:len(*h)-1]
	return ultimo
}

// t[i] = {de, para, peso}
func tempo(t [][3]int, n, k int) int {
	adj := make([][]item, n+1)
	for _, e := range t {
		adj[e[0]] = append(adj[e[0]], item{e[1], e[2]})
	}
	dist := slices.Repeat([]int{math.MaxInt}, n+1)
	dist[k] = 0
	pq := &filaMin{{k, 0}}
	for pq.Len() > 0 {
		cur := heap.Pop(pq).(item)
		u := cur.no
		if cur.dist > dist[u] {
			fmt.Printf("pulou (%d, %d): dist[%d] ja e %d\n",
				u, cur.dist, u, dist[u])
			continue
		}
		for _, e := range adj[u] {
			nd := dist[u] + e.dist
			if nd < dist[e.no] {
				dist[e.no] = nd
				heap.Push(pq, item{e.no, nd})
			}
		}
	}
	far := slices.Max(dist[1:])
	if far == math.MaxInt {
		return -1
	}
	return far
}

func main() {
	rede := [][3]int{{1, 2, 7}, {1, 3, 2}, {3, 2, 1}}
	fmt.Println("tempo ate todos:", tempo(rede, 3, 1))
}
```

```output
pulou (2, 7): dist[2] ja e 3
tempo ate todos: 3
```

```notes
36 = "Achar a entrada velha para removê-la é O(n); pular é O(1). `heap.Fix` reordena uma entrada alterada, mas só se você guardar o índice dela."
```

```kotlin name=rede.kt
import java.util.PriorityQueue

// t: origem, destino, peso
fun tempo(t: List<Triple<Int, Int, Int>>, n: Int, k: Int): Int {
    val adj = List(n + 1) { mutableListOf<Pair<Int, Int>>() }
    for ((de, para, w) in t) adj[de].add(para to w)
    val dist = IntArray(n + 1) { Int.MAX_VALUE }
    dist[k] = 0
    // pares de nó e distância, a menor distância primeiro
    val pq = PriorityQueue<Pair<Int, Int>>(compareBy { it.second })
    pq.add(k to 0)
    while (pq.isNotEmpty()) {
        val (u, d) = pq.poll()
        if (d > dist[u]) {
            println("ignorado ($u, $d): " +
                "dist[$u] já é ${dist[u]}")
            continue
        }
        for ((v, w) in adj[u]) {
            val nd = dist[u] + w
            if (nd < dist[v]) {
                dist[v] = nd
                pq.add(v to nd)
            }
        }
    }
    val max = dist.drop(1).max()
    return if (max == Int.MAX_VALUE) -1 else max
}

fun main() {
    val rede = listOf(
        Triple(1, 2, 7), Triple(1, 3, 2), Triple(3, 2, 1))
    println("tempo para chegar a todos: ${tempo(rede, 3, 1)}")
}
```

```output
ignorado (2, 7): dist[2] já é 3
tempo para chegar a todos: 3
```

```notes
14 = "Tirar a velha da fila com remove(elemento) é O(n): não use. Pular é O(1)."
```

```ruby name=rede.rb
class HeapMinimo
  def initialize(&criterio)
    @criterio = criterio
    @itens = []
  end

  def size = @itens.size
  def peek = @itens.first

  def push(elemento)
    @itens << elemento
    subir(size - 1)
    self
  end

  def pop
    return if @itens.empty?

    trocar(0, size - 1)
    topo = @itens.pop
    descer(0)
    topo
  end

  private

  def subir(pos)
    pai = (pos - 1) / 2
    return unless pos.positive? && menor?(pos, pai)

    trocar(pos, pai)
    subir(pai)
  end

  def descer(pos)
    filho = [(2 * pos) + 1, (2 * pos) + 2].select { it < size }
                                          .min_by { @criterio.call(@itens[it]) }
    return unless filho && menor?(filho, pos)

    trocar(pos, filho)
    descer(filho)
  end

  def menor?(este, outro)
    @criterio.call(@itens[este]) < @criterio.call(@itens[outro])
  end

  def trocar(este, outro)
    @itens[este], @itens[outro] = @itens[outro], @itens[este]
  end
end

# arestas: [origem, destino, peso]
def vizinhanca(arestas)
  adj = Hash.new { |hash, chave| hash[chave] = [] }
  arestas.each { |de, para, peso| adj[de] << [para, peso] }
  adj
end

def relaxar(saidas, atual, dist, heap)
  saidas.each do |para, peso|
    melhor = dist[atual] + peso
    next unless melhor < dist[para]

    dist[para] = melhor
    heap.push([para, melhor])
  end
end

def ignorar(atual, custo, conhecido)
  puts "ignorado (#{atual}, #{custo}): dist[#{atual}] já é #{conhecido}"
end

def mais_longe(dist)
  max = dist.drop(1).max
  max.infinite? ? -1 : max
end

def tempo(arestas, nos, origem)
  adj = vizinhanca(arestas)
  dist = Array.new(nos + 1, Float::INFINITY)
  dist[origem] = 0
  heap = HeapMinimo.new(&:last).push([origem, 0]) # [nó, distância]
  while (atual, custo = heap.pop)
    next ignorar(atual, custo, dist[atual]) if custo > dist[atual]

    relaxar(adj[atual], atual, dist, heap)
  end
  mais_longe(dist)
end

rede = [[1, 2, 7], [1, 3, 2], [3, 2, 1]]
puts "tempo para chegar a todos: #{tempo(rede, 3, 1)}"
```

```output
ignorado (2, 7): dist[2] já é 3
tempo para chegar a todos: 3
```

```notes
66 = "Uma distância melhor entra como entrada nova. Ruby não traz um heap pronto, por isso a classe acima é nossa."
85 = "A entrada vencida fica na fila: pular na saída custa uma comparação."
```

```csharp name=Rede.cs
int[][] rede = [[1, 2, 7], [1, 3, 2], [3, 2, 1]];
Console.WriteLine("tempo ate todos: "
    + Tempo(rede, 3, 1));

// t[i] = {de, para, peso}
static int Tempo(int[][] t, int n, int k)
{
    var adj = new List<(int V, int W)>[n + 1];
    for (var i = 0; i <= n; i++)
        adj[i] = [];
    foreach (var e in t)
        adj[e[0]].Add((e[1], e[2]));
    var dist = new int[n + 1];
    Array.Fill(dist, int.MaxValue);
    dist[k] = 0;
    var pq = new PriorityQueue<int, int>();
    pq.Enqueue(k, 0);
    while (pq.TryDequeue(out var u, out var d))
    {
        if (d > dist[u])
        {
            Console.WriteLine($"pulou ({u}, {d}): "
                + $"dist[{u}] ja e {dist[u]}");
            continue;
        }
        foreach (var (v, w) in adj[u])
        {
            var nd = dist[u] + w;
            if (nd < dist[v])
            {
                dist[v] = nd;
                pq.Enqueue(v, nd);
            }
        }
    }
    var max = 0;
    for (var i = 1; i <= n; i++)
    {
        if (dist[i] == int.MaxValue) return -1;
        max = Math.Max(max, dist[i]);
    }
    return max;
}
```

```output
pulou (2, 7): dist[2] ja e 3
tempo ate todos: 3
```

```notes
20 = "Tirar a entrada velha com Remove é uma busca O(n): não faça. Pular é O(1)."
```

# Dependências: grau zero e ciclo

- Kahn põe na fila quem tem grau de entrada 0; cada saída baixa o grau dos vizinhos, e quem chega a 0 entra. O(V + E).
- Se saem menos que V vértices, sobrou um ciclo e não existe ordem. Grafo desconexo não impede.
- Leio a direção antes de codar: [a, b] em "pré-requisitos" é b antes de a, aresta b → a.
- Ciclo entre módulos (no Java, também entre beans do Spring) é o mesmo problema. A correção é quebrar o ciclo, não esconder.

## ideia.md

```md
# Grau zero primeiro
Montar um computador: a placa-mãe vem antes do processador. Dependência é aresta; quem não depende de ninguém sai primeiro.
Kahn: **grau de entrada** é quantas dependências faltam. Fila com grau 0; cada saída baixa o grau dos vizinhos; quem chega a 0 entra.
Sobrou vértice fora da ordem? Há um ciclo, e não existe ordem.
Leia a direção antes de codar: `[a, b]` em "pré-requisitos" é b antes de a, aresta b → a.
O mesmo problema: ciclo entre módulos quebra o build. No Java, o Maven o recusa, e desde o Boot 2.6 o Spring não sobe com ciclo entre beans.
```

```notes
4 = "Alternativa: DFS com três cores (branco, cinza, preto). No Java, o Spring faz assim: o bean \"em criação\" é o nó cinza visto de novo."
6 = "No Java, a flag do Spring libera a referência circular e o @Lazy injeta um proxy: os dois só adiam a criação. As arestas continuam lá."
```

## Katas.java

```java
import java.util.*;

public class Katas {
    // pre[i] = {a, b}: para treinar a, precisa de b
    static List<Integer> ordem(int n, int[][] pre) {
        List<List<Integer>> adj = new ArrayList<>();
        for (int i = 0; i < n; i++)
            adj.add(new ArrayList<>());
        int[] grau = new int[n];
        for (int[] p : pre) {
            adj.get(p[1]).add(p[0]);
            grau[p[0]]++;
        }
        Deque<Integer> fila = new ArrayDeque<>();
        for (int i = 0; i < n; i++)
            if (grau[i] == 0) fila.add(i);
        List<Integer> out = new ArrayList<>();
        while (!fila.isEmpty()) {
            int u = fila.poll();
            out.add(u);
            for (int v : adj.get(u))
                if (--grau[v] == 0) fila.add(v);
        }
        return out; // menos que n: existe ciclo
    }

    public static void main(String[] args) {
        int[][] katas = {{1, 0}, {2, 0}, {3, 1}, {3, 2}};
        System.out.println("ordem: " + ordem(4, katas));
        int[][] ciclo = {{1, 0}, {2, 1}, {1, 2}, {3, 0}};
        List<Integer> o = ordem(4, ciclo);
        System.out.println("com ciclo: " + o + ", "
            + o.size() + " de 4");
    }
}
```

```output
ordem: [0, 1, 2, 3]
com ciclo: [0, 3], 2 de 4
```

```notes
11 = "Aresta b → a: b vem antes. Trocar p[0] e p[1] inverte a ordem toda."
24 = "Menos que n elementos: sobrou um ciclo."
```

```rust name=katas.rs
use std::collections::VecDeque;

// pre[i] = (a, b): para treinar a, precisa de b
fn ordem(n: usize, pre: &[(usize, usize)]) -> Vec<usize> {
    let mut adj = vec![Vec::new(); n];
    let mut grau = vec![0; n];
    for &(a, b) in pre {
        adj[b].push(a);
        grau[a] += 1;
    }
    let mut fila: VecDeque<usize> = (0..n).filter(|&i| grau[i] == 0).collect();
    let mut saida = Vec::new();
    while let Some(u) = fila.pop_front() {
        saida.push(u);
        for &v in &adj[u] {
            grau[v] -= 1;
            if grau[v] == 0 {
                fila.push_back(v);
            }
        }
    }
    saida // menos que n: ha um ciclo
}

fn main() {
    let katas = [(1, 0), (2, 0), (3, 1), (3, 2)];
    println!("ordem: {:?}", ordem(4, &katas));
    let ciclo = [(1, 0), (2, 1), (1, 2), (3, 0)];
    let o = ordem(4, &ciclo);
    println!("com ciclo: {:?}, {} de 4", o, o.len());
}
```

```output
ordem: [0, 1, 2, 3]
com ciclo: [0, 3], 2 de 4
```

```notes
8 = "Aresta b → a: b vem antes. Trocar `a` e `b` inverte a ordem toda."
22 = "Menos que n elementos: sobrou um ciclo."
```

```python name=katas.py
from collections import deque


# pre[i] = (a, b): para treinar a, precisa de b
def ordem(n, pre):
    adj = [[] for _ in range(n)]
    grau = [0] * n
    for a, b in pre:
        adj[b].append(a)
        grau[a] += 1
    fila = deque(i for i in range(n) if grau[i] == 0)
    saida = []
    while fila:
        u = fila.popleft()
        saida.append(u)
        for v in adj[u]:
            grau[v] -= 1
            if grau[v] == 0:
                fila.append(v)
    return saida  # menos que n: existe ciclo


katas = [(1, 0), (2, 0), (3, 1), (3, 2)]
print(f"ordem: {ordem(4, katas)}")
ciclo = [(1, 0), (2, 1), (1, 2), (3, 0)]
o = ordem(4, ciclo)
print(f"com ciclo: {o}, {len(o)} de 4")
```

```output
ordem: [0, 1, 2, 3]
com ciclo: [0, 3], 2 de 4
```

```notes
9 = "Aresta b → a: b vem antes. Trocar `a` por `b` inverte a ordem inteira."
20 = "Menos que n elementos: sobrou um ciclo. `graphlib.TopologicalSorter` levanta `CycleError`."
```

```typescript name=katas.ts
// cada par é [kata, exigido]: para treinar um kata, precisa do outro
function ordenar(n: number, pares: number[][]): number[] {
  const libera = Array.from({ length: n }, (): number[] => []);
  const faltam = new Array<number>(n).fill(0);
  for (const [kata, exigido] of pares) {
    libera[exigido].push(kata);
    faltam[kata]++;
  }
  const fila = [...faltam.keys()].filter((i) => faltam[i] === 0);
  for (const feito of fila) {
    for (const prox of libera[feito]) {
      if (--faltam[prox] === 0) fila.push(prox);
    }
  }
  return fila; // menos que n: há um ciclo
}

console.log(`ordem: ${JSON.stringify(ordenar(4, [[1, 0], [2, 0], [3, 1], [3, 2]]))}`);
const travada = ordenar(4, [[1, 0], [2, 1], [1, 2], [3, 0]]);
console.log(`com ciclo: ${JSON.stringify(travada)}, ${travada.length} de 4`);
```

```output
ordem: [0,1,2,3]
com ciclo: [0,3], 2 de 4
```

```notes
6 = "Aresta exigido → kata: o exigido vem antes. Trocar os dois nomes inverte a ordem inteira."
10 = "O laço também alcança o que entra enquanto ele roda: no fim, a fila é a ordem."
15 = "Menos de n elementos: sobrou um ciclo."
```

```go name=katas.go
package main

import "fmt"

// pre[i] = {a, b}: para treinar a, precisa de b
func ordem(n int, pre [][2]int) []int {
	adj := make([][]int, n)
	grau := make([]int, n)
	for _, p := range pre {
		adj[p[1]] = append(adj[p[1]], p[0])
		grau[p[0]]++
	}
	var fila, saida []int
	for i := range n {
		if grau[i] == 0 {
			fila = append(fila, i)
		}
	}
	for len(fila) > 0 {
		u := fila[0]
		fila = fila[1:]
		saida = append(saida, u)
		for _, v := range adj[u] {
			grau[v]--
			if grau[v] == 0 {
				fila = append(fila, v)
			}
		}
	}
	return saida // menos que n: ha um ciclo
}

func main() {
	katas := [][2]int{{1, 0}, {2, 0}, {3, 1}, {3, 2}}
	fmt.Println("ordem:", ordem(4, katas))
	ciclo := [][2]int{{1, 0}, {2, 1}, {1, 2}, {3, 0}}
	o := ordem(4, ciclo)
	fmt.Printf("com ciclo: %v, %d de 4\n", o, len(o))
}
```

```output
ordem: [0 1 2 3]
com ciclo: [0 3], 2 de 4
```

```notes
10 = "Aresta b → a: b vem antes. Trocar `p[0]` e `p[1]` inverte a ordem toda."
30 = "Menos que n elementos: sobrou ciclo."
```

```kotlin name=katas.kt
// pre: (a, b) quer dizer que, para treinar a, precisa de b
fun ordem(n: Int, pre: List<Pair<Int, Int>>): List<Int> {
    val adj = List(n) { mutableListOf<Int>() }
    val grau = IntArray(n)
    for ((a, b) in pre) {
        adj[b].add(a)
        grau[a]++
    }
    val fila = ArrayDeque((0 until n).filter { grau[it] == 0 })
    val out = mutableListOf<Int>()
    while (fila.isNotEmpty()) {
        val u = fila.removeFirst()
        out.add(u)
        for (v in adj[u])
            if (--grau[v] == 0) fila.add(v)
    }
    return out // menos que n: há um ciclo
}

fun main() {
    val katas = listOf(1 to 0, 2 to 0, 3 to 1, 3 to 2)
    println("ordem: ${ordem(4, katas)}")
    val ciclo = listOf(1 to 0, 2 to 1, 1 to 2, 3 to 0)
    val o = ordem(4, ciclo)
    println("com ciclo: $o, ${o.size} de 4")
}
```

```output
ordem: [0, 1, 2, 3]
com ciclo: [0, 3], 2 de 4
```

```notes
6 = "Aresta b → a: b vem antes."
```

```ruby name=katas.rb
# pre: [kata, antes] quer dizer que, para treinar kata, precisa de antes
def grafo(total, pre)
  adj = Array.new(total) { [] }
  grau = Array.new(total, 0)
  pre.each do |kata, antes|
    adj[antes] << kata
    grau[kata] += 1
  end
  [adj, grau]
end

def ordem(total, pre)
  adj, grau = grafo(total, pre)
  fila = (0...total).select { grau[it].zero? }
  fila.each do |feito|
    adj[feito].each do |solto|
      grau[solto] -= 1
      fila << solto if grau[solto].zero?
    end
  end
  fila # menos que total: há um ciclo
end

katas = [[1, 0], [2, 0], [3, 1], [3, 2]]
puts "ordem: #{ordem(4, katas)}"
o = ordem(4, [[1, 0], [2, 1], [1, 2], [3, 0]])
puts "com ciclo: #{o}, #{o.size} de 4"
```

```output
ordem: [0, 1, 2, 3]
com ciclo: [0, 3], 2 de 4
```

```notes
6 = "Aresta antes → kata: o que é preciso vem primeiro. Trocar os dois inverte a ordem toda."
21 = "Menos elementos que o total: sobrou um ciclo."
```

```csharp name=Katas.cs
int[][] katas = [[1, 0], [2, 0], [3, 1], [3, 2]];
Console.WriteLine($"ordem: [{string.Join(", ",
    Ordem(4, katas))}]");
int[][] ciclo = [[1, 0], [2, 1], [1, 2], [3, 0]];
var o = Ordem(4, ciclo);
Console.WriteLine($"com ciclo: [{string.Join(", ", o)}], "
    + $"{o.Count} de 4");

// pre[i] = {a, b}: para treinar a, precisa de b
static List<int> Ordem(int n, int[][] pre)
{
    var adj = new List<int>[n];
    for (var i = 0; i < n; i++)
        adj[i] = [];
    var grau = new int[n];
    foreach (var p in pre)
    {
        adj[p[1]].Add(p[0]);
        grau[p[0]]++;
    }
    var fila = new Queue<int>();
    for (var i = 0; i < n; i++)
        if (grau[i] == 0) fila.Enqueue(i);
    var saida = new List<int>();
    while (fila.TryDequeue(out var u))
    {
        saida.Add(u);
        foreach (var v in adj[u])
            if (--grau[v] == 0) fila.Enqueue(v);
    }
    return saida; // menos que n: existe ciclo
}
```

```output
ordem: [0, 1, 2, 3]
com ciclo: [0, 3], 2 de 4
```

```notes
18 = "Aresta b → a: b vem antes. Trocar p[0] e p[1] inverte a ordem toda."
31 = "Menos de n elementos: sobrou um ciclo."
```

## incidente-ciclo.log

{{quiz:c3-incident-1}}

# Grupos que se juntam: union-find

- Union-find guarda um pai por elemento; a raiz representa o grupo. find sobe até a raiz; union liga uma raiz na outra.
- Compressão de caminho e união por tamanho, juntas, dão O(α(n)) amortizado. Cada uma sozinha dá O(log n).
- union que acha a mesma raiz devolve false: num grafo, essa aresta fecha um ciclo.
- Com o grafo inteiro dado, BFS ou DFS por componente basta. Union-find ganha quando as ligações chegam aos poucos.

## ideia.md

```md
# Turmas com representante
Cada elemento guarda um pai; a **raiz** é o representante da turma. `find` sobe até a raiz; `union` liga uma raiz na outra.
Duas otimizações: **compressão de caminho** (o `find` achata) e **união por tamanho** (a menor pendura na maior).
Juntas dão O(α(n)) amortizado: menor que 5 para qualquer n real. Cada uma sozinha dá só O(log n).
`union` que acha a mesma raiz devolve `false`: num grafo, essa aresta fecha um ciclo.
Em produção, unificar cadastros duplicados por CPF (Cadastro de Pessoas Físicas), e-mail ou telefone é transitivo. É o Accounts Merge do LeetCode.
```

```panel
kind = "table"
title = "BFS por componente × union-find"
header = ["Situação", "Escolha"]
rows = [
  ["Grafo dado de uma vez", "BFS ou DFS por componente: O(V + E), mais simples"],
  ["Ligações chegando aos poucos", "union-find: quase constante por ligação"],
  ["Contar grupos", "+1 por elemento novo, −1 por união efetiva"],
]
```

## Cadastros.java

```java
import java.util.*;

public class Cadastros {
    static class UnionFind {
        final int[] pai, tam;
        int grupos;

        UnionFind(int n) {
            pai = new int[n];
            tam = new int[n];
            grupos = n;
            for (int i = 0; i < n; i++) {
                pai[i] = i;
                tam[i] = 1;
            }
        }

        int find(int x) {
            while (pai[x] != x) {
                pai[x] = pai[pai[x]];
                x = pai[x];
            }
            return x;
        }

        boolean union(int a, int b) {
            int ra = find(a), rb = find(b);
            if (ra == rb) return false;
            if (tam[ra] < tam[rb]) {
                int t = ra; ra = rb; rb = t;
            }
            pai[rb] = ra;
            tam[ra] += tam[rb];
            grupos--;
            return true;
        }
    }

    record Par(int a, int b, String por) {}

    public static void main(String[] args) {
        var uf = new UnionFind(6);
        var pares = List.of(
            new Par(0, 1, "CPF"),
            new Par(1, 2, "e-mail"),
            new Par(3, 4, "telefone"),
            new Par(4, 5, "CPF"),
            new Par(5, 3, "e-mail"));
        for (Par p : pares) {
            if (uf.union(p.a(), p.b()))
                System.out.println(p.a() + " e " + p.b()
                    + " (" + p.por() + "): " + uf.grupos
                    + " grupos");
            else
                System.out.println("par (" + p.a() + ", "
                    + p.b() + "): ja eram iguais");
        }
        var g = new LinkedHashMap<Integer,
            List<Integer>>();
        for (int i = 0; i < 6; i++)
            g.computeIfAbsent(uf.find(i),
                r -> new ArrayList<>()).add(i);
        System.out.println(g.values());
    }
}
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (e-mail): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): ja eram iguais
[[0, 1, 2], [3, 4, 5]]
```

```notes
20 = "Compressão: cada passo pula um nível, e o caminho fica mais curto para a próxima vez."
30 = "A menor pendura na maior: a árvore cresce devagar e o find segue curto."
```

```rust name=cadastros.rs
struct UnionFind {
    pai: Vec<usize>,
    tam: Vec<usize>,
    grupos: usize,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        UnionFind { pai: (0..n).collect(), tam: vec![1; n], grupos: n }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.pai[x] != x {
            self.pai[x] = self.pai[self.pai[x]];
            x = self.pai[x];
        }
        x
    }

    fn unir(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb {
            return false;
        }
        if self.tam[ra] < self.tam[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.pai[rb] = ra;
        self.tam[ra] += self.tam[rb];
        self.grupos -= 1;
        true
    }
}

fn main() {
    let mut uf = UnionFind::new(6);
    let pares = [
        (0, 1, "CPF"),
        (1, 2, "e-mail"),
        (3, 4, "telefone"),
        (4, 5, "CPF"),
        (5, 3, "e-mail"),
    ];
    for (a, b, por) in pares {
        if uf.unir(a, b) {
            println!("{a} e {b} ({por}): {} grupos", uf.grupos);
        } else {
            println!("par ({a}, {b}): ja eram iguais");
        }
    }
    let mut g: Vec<(usize, Vec<usize>)> = Vec::new();
    for i in 0..6 {
        let raiz = uf.find(i);
        match g.iter_mut().find(|(r, _)| *r == raiz) {
            Some((_, membros)) => membros.push(i),
            None => g.push((raiz, vec![i])),
        }
    }
    let valores: Vec<&Vec<usize>> = g.iter().map(|(_, m)| m).collect();
    println!("{:?}", valores);
}
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (e-mail): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): ja eram iguais
[[0, 1, 2], [3, 4, 5]]
```

```notes
14 = "Compressão: cada passo pula um nível, e o caminho fica mais curto para a próxima vez."
25 = "A menor pendura na maior: a árvore cresce devagar e o `find` segue curto."
```

```python name=cadastros.py
class UnionFind:
    def __init__(self, n):
        self.pai = list(range(n))
        self.tamanho = [1] * n
        self.grupos = n

    def find(self, x):
        while self.pai[x] != x:
            self.pai[x] = self.pai[self.pai[x]]
            x = self.pai[x]
        return x

    def unir(self, a, b):
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        if self.tamanho[ra] < self.tamanho[rb]:
            ra, rb = rb, ra
        self.pai[rb] = ra
        self.tamanho[ra] += self.tamanho[rb]
        self.grupos -= 1
        return True


uf = UnionFind(6)
pares = [(0, 1, "CPF"), (1, 2, "email"), (3, 4, "telefone"),
         (4, 5, "CPF"), (5, 3, "email")]
for a, b, por in pares:
    if uf.unir(a, b):
        print(f"{a} e {b} ({por}): {uf.grupos} grupos")
    else:
        print(f"par ({a}, {b}): ja eram iguais")
g = {}
for i in range(6):
    g.setdefault(uf.find(i), []).append(i)
print(list(g.values()))
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (email): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): ja eram iguais
[[0, 1, 2], [3, 4, 5]]
```

```notes
9 = "Compressão: cada passo pula um nível, e o caminho fica mais curto para a próxima vez."
19 = "A menor pendura na maior: a árvore cresce devagar e o `find` continua curto."
```

```typescript name=cadastros.ts
class Turmas {
  readonly pai: number[];
  readonly tamanho: number[];
  grupos: number;

  constructor(n: number) {
    this.pai = Array.from({ length: n }, (_, i) => i);
    this.tamanho = new Array<number>(n).fill(1);
    this.grupos = n;
  }

  raiz(x: number): number {
    while (this.pai[x] !== x) {
      this.pai[x] = this.pai[this.pai[x]];
      x = this.pai[x];
    }
    return x;
  }

  unir(a: number, b: number): boolean {
    let maior = this.raiz(a);
    let menor = this.raiz(b);
    if (maior === menor) return false;
    if (this.tamanho[maior] < this.tamanho[menor]) [maior, menor] = [menor, maior];
    this.pai[menor] = maior;
    this.tamanho[maior] += this.tamanho[menor];
    this.grupos--;
    return true;
  }
}

const cadastros = new Turmas(6);
const pares: [number, number, string][] = [
  [0, 1, "CPF"], [1, 2, "email"], [3, 4, "telefone"], [4, 5, "CPF"], [5, 3, "email"],
];
for (const [a, b, por] of pares) {
  console.log(cadastros.unir(a, b)
    ? `${a} e ${b} (${por}): ${cadastros.grupos} grupos`
    : `par (${a}, ${b}): ja eram iguais`);
}
const porRaiz = Map.groupBy([0, 1, 2, 3, 4, 5], (i) => cadastros.raiz(i));
console.log(JSON.stringify([...porRaiz.values()]));
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (email): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): ja eram iguais
[[0,1,2],[3,4,5]]
```

```notes
14 = "Compressão: cada passo pula um nível, e o caminho fica mais curto na próxima vez."
25 = "A menor pendura na maior: a árvore cresce devagar e `raiz` continua curta."
```

```go name=cadastros.go
package main

import "fmt"

type unionFind struct {
	pai, tam []int
	grupos   int
}

func novoUnionFind(n int) *unionFind {
	uf := &unionFind{make([]int, n), make([]int, n), n}
	for i := range n {
		uf.pai[i] = i
		uf.tam[i] = 1
	}
	return uf
}

func (uf *unionFind) find(x int) int {
	for uf.pai[x] != x {
		uf.pai[x] = uf.pai[uf.pai[x]]
		x = uf.pai[x]
	}
	return x
}

func (uf *unionFind) unir(a, b int) bool {
	ra, rb := uf.find(a), uf.find(b)
	if ra == rb {
		return false
	}
	if uf.tam[ra] < uf.tam[rb] {
		ra, rb = rb, ra
	}
	uf.pai[rb] = ra
	uf.tam[ra] += uf.tam[rb]
	uf.grupos--
	return true
}

type par struct {
	a, b int
	por  string
}

func main() {
	uf := novoUnionFind(6)
	pares := []par{{0, 1, "CPF"}, {1, 2, "e-mail"}, {3, 4, "telefone"},
		{4, 5, "CPF"}, {5, 3, "e-mail"}}
	for _, p := range pares {
		if uf.unir(p.a, p.b) {
			fmt.Printf("%d e %d (%s): %d grupos\n",
				p.a, p.b, p.por, uf.grupos)
		} else {
			fmt.Printf("par (%d, %d): ja eram iguais\n", p.a, p.b)
		}
	}
	indice := map[int]int{}
	var grupos [][]int
	for i := range 6 {
		raiz := uf.find(i)
		at, visto := indice[raiz]
		if !visto {
			at = len(grupos)
			indice[raiz] = at
			grupos = append(grupos, nil)
		}
		grupos[at] = append(grupos[at], i)
	}
	fmt.Println(grupos)
}
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (e-mail): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): ja eram iguais
[[0 1 2] [3 4 5]]
```

```notes
21 = "Compressão: cada passo pula um nível, e o caminho encurta para a próxima."
35 = "O menor pendura no maior: a árvore cresce devagar e o `find` fica curto."
```

```kotlin name=cadastros.kt
class UnionFind(n: Int) {
    private val pai = IntArray(n) { it }
    private val tam = IntArray(n) { 1 }
    var grupos = n
        private set

    fun find(start: Int): Int {
        var x = start
        while (pai[x] != x) {
            pai[x] = pai[pai[x]]
            x = pai[x]
        }
        return x
    }

    fun union(a: Int, b: Int): Boolean {
        var ra = find(a)
        var rb = find(b)
        if (ra == rb) return false
        if (tam[ra] < tam[rb]) ra = rb.also { rb = ra }
        pai[rb] = ra
        tam[ra] += tam[rb]
        grupos--
        return true
    }
}

fun main() {
    val uf = UnionFind(6)
    val pares = listOf(
        Triple(0, 1, "CPF"),
        Triple(1, 2, "e-mail"),
        Triple(3, 4, "telefone"),
        Triple(4, 5, "CPF"),
        Triple(5, 3, "e-mail"),
    )
    for ((a, b, por) in pares) {
        if (uf.union(a, b))
            println("$a e $b ($por): ${uf.grupos} grupos")
        else
            println("par ($a, $b): já era o mesmo")
    }
    println((0 until 6).groupBy { uf.find(it) }.values)
}
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (e-mail): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): já era o mesmo
[[0, 1, 2], [3, 4, 5]]
```

```notes
10 = "Compressão: cada passo pula um nível, e o caminho fica mais curto para a próxima vez."
20 = "A menor pendura na maior: a árvore cresce devagar e o find segue curto. also troca as duas sem variável temporária."
```

```ruby name=cadastros.rb
class UnionFind
  attr_reader :grupos

  def initialize(total)
    @pai = Array.new(total) { it }
    @size = Array.new(total, 1)
    @grupos = total
  end

  def find(elemento)
    while @pai[elemento] != elemento
      @pai[elemento] = @pai[@pai[elemento]]
      elemento = @pai[elemento]
    end
    elemento
  end

  # nil quando já estavam juntos
  def unir(este, outro)
    ra = find(este)
    rb = find(outro)
    return if ra == rb

    ra, rb = rb, ra if @size[ra] < @size[rb]
    @pai[rb] = ra
    @size[ra] += @size[rb]
    @grupos -= 1
  end
end

uf = UnionFind.new(6)
pares = [
  [0, 1, "CPF"], [1, 2, "e-mail"], [3, 4, "telefone"],
  [4, 5, "CPF"], [5, 3, "e-mail"]
]
pares.each do |a, b, por|
  if uf.unir(a, b)
    puts "#{a} e #{b} (#{por}): #{uf.grupos} grupos"
  else
    puts "par (#{a}, #{b}): já era o mesmo"
  end
end
p (0...6).group_by { uf.find(it) }.values
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (e-mail): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): já era o mesmo
[[0, 1, 2], [3, 4, 5]]
```

```notes
12 = "Compressão: cada passo pula um nível, e o caminho fica mais curto na próxima vez."
25 = "O menor é pendurado no maior: a árvore cresce devagar e o find fica curto."
```

```csharp name=Cadastros.cs
var uf = new UnionFind(6);
Par[] pares =
[
    new(0, 1, "CPF"),
    new(1, 2, "e-mail"),
    new(3, 4, "telefone"),
    new(4, 5, "CPF"),
    new(5, 3, "e-mail"),
];
foreach (var (a, b, por) in pares)
{
    if (uf.Union(a, b))
        Console.WriteLine($"{a} e {b} ({por}): "
            + $"{uf.Grupos} grupos");
    else
        Console.WriteLine($"par ({a}, {b}): ja eram iguais");
}
var g = Enumerable.Range(0, 6)
    .GroupBy(uf.Find)
    .Select(x => $"[{string.Join(", ", x)}]");
Console.WriteLine($"[{string.Join(", ", g)}]");

record Par(int A, int B, string Por);

class UnionFind
{
    private readonly int[] pai, tam;
    public int Grupos { get; private set; }

    public UnionFind(int n)
    {
        pai = [.. Enumerable.Range(0, n)];
        tam = new int[n];
        Array.Fill(tam, 1);
        Grupos = n;
    }

    public int Find(int x)
    {
        while (pai[x] != x)
        {
            pai[x] = pai[pai[x]];
            x = pai[x];
        }
        return x;
    }

    public bool Union(int a, int b)
    {
        int ra = Find(a), rb = Find(b);
        if (ra == rb) return false;
        if (tam[ra] < tam[rb])
            (ra, rb) = (rb, ra);
        pai[rb] = ra;
        tam[ra] += tam[rb];
        Grupos--;
        return true;
    }
}
```

```output
0 e 1 (CPF): 5 grupos
1 e 2 (e-mail): 4 grupos
3 e 4 (telefone): 3 grupos
4 e 5 (CPF): 2 grupos
par (5, 3): ja eram iguais
[[0, 1, 2], [3, 4, 5]]
```

```notes
42 = "Compressão: cada passo pula um nível, e o caminho fica mais curto para a próxima."
53 = "O menor pendura no maior: a árvore cresce devagar e o find fica curto."
```

## armadilha.java

{{quiz:c4-trap-1}}

# Mais fundo: o que o entrevistador cava

- "No máximo k paradas" quebra o Dijkstra por custo: uso Bellman-Ford com k + 1 rodadas, cada uma lendo uma cópia da anterior. O(k · E).
- Com reinserção o heap guarda até E entradas: O(E log E) = O(E log V). Pesos só 0 ou 1: 0-1 BFS com deque, O(V + E).
- Grade grande demais: conto ilhas por bloco e costuro as bordas com union-find. Total = soma local − uniões efetivas.
- Trie é O(L) por palavra. Com 10 milhões de palavras, radix tree, FST ou o completion do motor de busca.

## Voos.java

```java
import java.util.*;

public class Voos {
    static int preco(int n, int[][] voos, int src,
                     int dst, int k, boolean copiar) {
        int[] dist = new int[n];
        Arrays.fill(dist, Integer.MAX_VALUE);
        dist[src] = 0;
        for (int r = 0; r <= k; r++) {
            int[] ant = copiar ? dist.clone() : dist;
            for (int[] f : voos)
                if (ant[f[0]] != Integer.MAX_VALUE
                    && ant[f[0]] + f[2] < dist[f[1]])
                    dist[f[1]] = ant[f[0]] + f[2];
        }
        return dist[dst] == Integer.MAX_VALUE
            ? -1 : dist[dst];
    }

    public static void main(String[] args) {
        int[][] v = {{0, 1, 1}, {1, 2, 1},
            {2, 3, 1}, {0, 3, 10}};
        System.out.println("com copia, 1 parada: "
            + preco(4, v, 0, 3, 1, true));
        System.out.println("sem copia, 1 parada: "
            + preco(4, v, 0, 3, 1, false));
        System.out.println("sem limite (Dijkstra): "
            + preco(4, v, 0, 3, 4, true));
    }
}
```

```output
com copia, 1 parada: 10
sem copia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
10 = "Sem a cópia, a mesma rodada usa duas arestas: o voo com 1 parada vira um caminho com 3 voos."
```

```rust name=voos.rs
fn preco(n: usize, voos: &[[i32; 3]], src: usize, dst: usize, k: usize, copia: bool) -> i32 {
    let mut dist = vec![i32::MAX; n];
    dist[src] = 0;
    for _ in 0..=k {
        let prev = copia.then(|| dist.clone());
        for &[a, b, w] in voos {
            let (a, b) = (a as usize, b as usize);
            let de = prev.as_ref().map_or(dist[a], |p| p[a]);
            if de != i32::MAX && de + w < dist[b] {
                dist[b] = de + w;
            }
        }
    }
    if dist[dst] == i32::MAX { -1 } else { dist[dst] }
}

fn main() {
    let v = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]];
    println!("com copia, 1 parada: {}", preco(4, &v, 0, 3, 1, true));
    println!("sem copia, 1 parada: {}", preco(4, &v, 0, 3, 1, false));
    println!("sem limite (Dijkstra): {}", preco(4, &v, 0, 3, 4, true));
}
```

```output
com copia, 1 parada: 10
sem copia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
8 = "Sem a cópia, a mesma rodada usa duas arestas: o voo com 1 parada vira um caminho com 3 voos."
```

```python name=voos.py
def preco(n, voos, src, dst, k, copia):
    dist = [float("inf")] * n
    dist[src] = 0
    for _ in range(k + 1):
        ant = dist[:] if copia else dist
        for a, b, w in voos:
            if ant[a] + w < dist[b]:
                dist[b] = ant[a] + w
    return -1 if dist[dst] == float("inf") else dist[dst]


v = [(0, 1, 1), (1, 2, 1), (2, 3, 1), (0, 3, 10)]
print(f"com copia, 1 parada: {preco(4, v, 0, 3, 1, True)}")
print(f"sem copia, 1 parada: {preco(4, v, 0, 3, 1, False)}")
print(f"sem limite (Dijkstra): {preco(4, v, 0, 3, 4, True)}")
```

```output
com copia, 1 parada: 10
sem copia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
5 = "`dist[:]` faz uma cópia. Sem ela, `ant` é um segundo nome para a mesma lista, então uma rodada usa duas arestas: a busca de 1 parada usa 3 voos."
```

```typescript name=voos.ts
type Voo = [de: number, para: number, preco: number];

function maisBarato(n: number, voos: Voo[], origem: number, destino: number,
  paradas: number, copiar: boolean): number {
  const melhor = new Array<number>(n).fill(Infinity);
  melhor[origem] = 0;
  for (let volta = 0; volta <= paradas; volta++) {
    const anterior = copiar ? [...melhor] : melhor;
    for (const [de, para, preco] of voos) {
      melhor[para] = Math.min(melhor[para], anterior[de] + preco);
    }
  }
  return melhor[destino] === Infinity ? -1 : melhor[destino];
}

const voos: Voo[] = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]];
console.log(`com copia, 1 parada: ${maisBarato(4, voos, 0, 3, 1, true)}`);
console.log(`sem copia, 1 parada: ${maisBarato(4, voos, 0, 3, 1, false)}`);
console.log(`sem limite (Dijkstra): ${maisBarato(4, voos, 0, 3, 4, true)}`);
```

```output
com copia, 1 parada: 10
sem copia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
8 = "`[...melhor]` faz uma cópia. Sem ela, a mesma volta usa duas arestas: a busca de 1 parada pega 3 voos."
```

```go name=voos.go
package main

import (
	"fmt"
	"math"
	"slices"
)

func preco(voos [][3]int, n, src, dst, k int, copia bool) int {
	dist := slices.Repeat([]int{math.MaxInt}, n)
	dist[src] = 0
	for range k + 1 {
		ant := dist
		if copia {
			ant = slices.Clone(dist)
		}
		for _, f := range voos {
			if ant[f[0]] != math.MaxInt && ant[f[0]]+f[2] < dist[f[1]] {
				dist[f[1]] = ant[f[0]] + f[2]
			}
		}
	}
	if dist[dst] == math.MaxInt {
		return -1
	}
	return dist[dst]
}

func main() {
	v := [][3]int{{0, 1, 1}, {1, 2, 1}, {2, 3, 1}, {0, 3, 10}}
	fmt.Println("com copia, 1 parada:", preco(v, 4, 0, 3, 1, true))
	fmt.Println("sem copia, 1 parada:", preco(v, 4, 0, 3, 1, false))
	fmt.Println("sem limite (Dijkstra):", preco(v, 4, 0, 3, 4, true))
}
```

```output
com copia, 1 parada: 10
sem copia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
15 = "`slices.Clone` faz uma cópia. Sem ela, `ant` e `dist` dividem o mesmo array, e uma rodada usa duas arestas: a busca com 1 parada faz 3 voos."
```

```kotlin name=voos.kt
data class Voo(val de: Int, val para: Int, val valor: Int)

fun preco(
    n: Int, voos: List<Voo>, origem: Int, destino: Int,
    k: Int, copiar: Boolean,
): Int {
    val dist = IntArray(n) { Int.MAX_VALUE }
    dist[origem] = 0
    repeat(k + 1) {
        val ant = if (copiar) dist.copyOf() else dist
        for ((de, para, valor) in voos)
            if (ant[de] != Int.MAX_VALUE &&
                ant[de] + valor < dist[para])
                dist[para] = ant[de] + valor
    }
    return if (dist[destino] == Int.MAX_VALUE) -1 else dist[destino]
}

fun main() {
    val v = listOf(Voo(0, 1, 1), Voo(1, 2, 1),
        Voo(2, 3, 1), Voo(0, 3, 10))
    println("com cópia, 1 parada: " +
        preco(4, v, 0, 3, 1, true))
    println("sem cópia, 1 parada: " +
        preco(4, v, 0, 3, 1, false))
    println("sem limite (Dijkstra): " +
        preco(4, v, 0, 3, 4, true))
}
```

```output
com cópia, 1 parada: 10
sem cópia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
10 = "Sem a cópia, a mesma rodada usa duas arestas: o voo com 1 parada vira um caminho com 3 voos."
```

```ruby name=voos.rb
Voo = Data.define(:de, :para, :valor)

def relaxar(voos, dist, copiar)
  ant = copiar ? dist.dup : dist
  voos.each do |f|
    dist[f.para] = [dist[f.para], ant[f.de] + f.valor].min
  end
end

def preco(voos, src, dst, paradas, copiar:)
  dist = Hash.new(Float::INFINITY)
  dist[src] = 0
  (paradas + 1).times { relaxar(voos, dist, copiar) }
  dist[dst].infinite? ? -1 : dist[dst]
end

v = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]].map { Voo.new(*it) }
puts "com cópia, 1 parada: #{preco(v, 0, 3, 1, copiar: true)}"
puts "sem cópia, 1 parada: #{preco(v, 0, 3, 1, copiar: false)}"
puts "sem limite (Dijkstra): #{preco(v, 0, 3, 4, copiar: true)}"
```

```output
com cópia, 1 parada: 10
sem cópia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
4 = "Sem a cópia, a mesma rodada usa duas arestas: o voo com 1 parada vira um caminho de 3 voos."
```

```csharp name=Voos.cs
int[][] v = [[0, 1, 1], [1, 2, 1], [2, 3, 1], [0, 3, 10]];
Console.WriteLine("com copia, 1 parada: "
    + Preco(4, v, 0, 3, 1, true));
Console.WriteLine("sem copia, 1 parada: "
    + Preco(4, v, 0, 3, 1, false));
Console.WriteLine("sem limite (Dijkstra): "
    + Preco(4, v, 0, 3, 4, true));

static int Preco(int n, int[][] voos, int src,
    int dst, int k, bool copiar)
{
    var dist = new int[n];
    Array.Fill(dist, int.MaxValue);
    dist[src] = 0;
    for (var r = 0; r <= k; r++)
    {
        var ant = copiar ? [.. dist] : dist;
        foreach (var f in voos)
            if (ant[f[0]] != int.MaxValue
                && ant[f[0]] + f[2] < dist[f[1]])
                dist[f[1]] = ant[f[0]] + f[2];
    }
    return dist[dst] == int.MaxValue ? -1 : dist[dst];
}
```

```output
com copia, 1 parada: 10
sem copia, 1 parada: 3
sem limite (Dijkstra): 3
```

```notes
17 = "Sem a cópia, a mesma rodada usa duas arestas: o voo com 1 parada vira um caminho com 3 voos."
```

```panel
kind = "list"
title = "O que mais cavam no caminho mínimo"
items = [
  "Reinserção: cada relaxamento que melhora põe uma entrada nova no heap, então ele chega a E entradas. Como E ≤ V², log E ≤ 2 log V. E no Java, `remove(Object)` na `PriorityQueue` varre a fila: O(n).",
  "Pesos só 0 ou 1: a **0-1 BFS** troca o heap por um deque (no Java, `ArrayDeque`). Vizinho por aresta 0 tem a mesma distância de quem sai, e entra pela frente; por aresta 1, entra por trás. O deque segue ordenado: O(V + E).",
]
```

## incidente-ilhas.txt

{{quiz:c5-incident-1}}

## trie.md

```md
# Da trie ao autocompletar
Trie: um nó por letra e uma marca de fim. Inserir e buscar custam O(L) para uma palavra de L letras.
Array de 26 filhos: rápido, mas só a-z. Um map (no Java, `HashMap`) de filhos: qualquer alfabeto, mais memória por nó.
Top 3 por prefixo: DFS com min-heap de 3, ou lista pré-computada em cada nó (escrita mais cara, leitura O(L)).
Muitas palavras: radix tree, ou FST (Finite State Transducer, Transdutor de Estados Finitos) como o do Lucene, ou o motor de busca.
```

```panel
kind = "flow"
title = "O drill da trie"
steps = [
  "trie: insert, search, startsWith (208)",
  "top 3 por prefixo",
  "não cabe no heap",
]
```
