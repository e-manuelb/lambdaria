+++
title = "Backtracking"
npc = "Midori do Novelo"
hello = [
  "Este labirinto de biombos tem saída. Leve o novelo.",
  "Cada bifurcação é uma escolha. Bateu na parede? Enrola o fio e volta.",
]
after = "Escolhe, explora, desfaz. E a resposta, você guarda copiada."

[techniques.choose-explore-undo]
name = "Escolher, explorar, desfazer"
desc = "Adiciona o elemento, desce na recursão e remove na volta, reaproveitando a mesma lista no caminho todo."

[techniques.copy-the-answer]
name = "Resposta numa lista nova"
desc = "Ao registrar uma resposta, guarde uma cópia (em Java, new ArrayList<>(atual)): a lista do caminho continua mudando e termina vazia."

[techniques.skip-duplicates-at-level]
name = "Pular igual no mesmo nível"
desc = "Com a entrada ordenada, if (i > ini && a[i] == a[i - 1]) continue evita gerar a mesma resposta duas vezes."
+++

# Escolher, explorar, desfazer

- Backtracking é uma busca em profundidade na árvore de decisões: escolhe, desce e desfaz.
- Defino o estado, as escolhas e quando o estado é resposta.
- Guardo a resposta copiada, e o custo é o tamanho da saída: O(n · 2ⁿ) ou O(n · n!).

## ideia.md

```md
# Escolher, explorar, desfazer
"Liste todas as formas de..." quase sempre é backtracking.
É uma **DFS** (Depth-First Search, Busca em Profundidade) na árvore de decisões: cada nível decide uma coisa, e cada folha é resposta ou beco sem saída.
É o novelo no labirinto: o fio é a lista atual, e enrolar o fio é desfazer (em Java, removeLast()).
Três perguntas definem o problema: qual o **estado**, quais as **escolhas** a partir dele e **quando é resposta**.
O laço escolhe, desce e desfaz. Subconjuntos só olham para a frente (i a partir de ini), por isso não saem {1, 2} e {2, 1}. Permutações marcam os usados (em Java, num boolean[]).
Guarde a resposta copiada (em Java, new ArrayList<>(atual)). Custo: O(n · 2ⁿ) ou O(n · n!), o tamanho da saída manda. A pilha extra é O(n).
```

```notes
4 = "Desfazer é o que deixa uma única lista servir para todo o caminho, sem copiar a cada passo."
```

```panel
kind = "table"
title = "Três problemas, as mesmas 3 perguntas"
header = ["Problema", "Estado", "Escolhas", "É resposta quando"]
rows = [
  ["Subconjuntos", "caminho", "elementos depois do último", "todo nó"],
  ["Permutações", "caminho + `usado[]`", "não usados", "tamanho n"],
  ["Combination sum", "caminho + falta", "candidatos de `i` em diante", "`falta == 0`"],
]
```

## Subconjuntos.java

```java
import java.util.*;

public class Subconjuntos {
    static List<List<Integer>> out;

    static void gerar(int[] a, int ini,
                      Deque<Integer> atual) {
        out.add(new ArrayList<>(atual)); // cópia
        for (int i = ini; i < a.length; i++) {
            atual.addLast(a[i]);     // escolhe
            gerar(a, i + 1, atual);  // explora
            atual.removeLast();      // desfaz
        }
    }

    static List<List<Integer>> sub(int... nums) {
        out = new ArrayList<>();
        gerar(nums, 0, new ArrayDeque<>());
        return out;
    }

    public static void main(String[] args) {
        System.out.println(sub(1, 2, 3));
        System.out.println("n=4: "
            + sub(1, 2, 3, 4).size() + " = 2^4");
    }
}
```

```output
[[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]]
n=4: 16 = 2^4
```

```notes
8 = "Cópia: o caminho continua mudando, e guardar a própria lista deixaria todas iguais."
10 = "Escolhe: o elemento entra no caminho."
11 = "Explora: i + 1 só olha para a frente."
12 = "Desfaz: o caminho volta ao que era, pronto para a próxima escolha."
```

```python name=subconjuntos.py
def subconjuntos(nums):
    saida = []
    caminho = []

    def andar(inicio):
        saida.append(caminho[:])  # cópia
        for i in range(inicio, len(nums)):
            caminho.append(nums[i])  # escolhe
            andar(i + 1)             # explora
            caminho.pop()            # desfaz

    andar(0)
    return saida


print(subconjuntos([1, 2, 3]))
print(f"n=4: {len(subconjuntos([1, 2, 3, 4]))} = 2^4")
```

```output
[[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]]
n=4: 16 = 2^4
```

```notes
6 = "Cópia: o caminho continua mudando, e guardar a própria lista deixaria todas iguais."
8 = "Escolhe: o elemento entra no caminho."
9 = "Explora: i + 1 só olha para a frente."
10 = "Desfaz: o caminho volta ao que era, pronto para a próxima escolha."
```

```typescript name=subconjuntos.ts
function subconjuntos(nums: number[]): number[][] {
  const saida: number[][] = [];
  const caminho: number[] = [];
  function andar(inicio: number): void {
    saida.push([...caminho]); // copia
    for (let i = inicio; i < nums.length; i++) {
      caminho.push(nums[i]); // escolhe
      andar(i + 1);          // explora
      caminho.pop();         // desfaz
    }
  }
  andar(0);
  return saida;
}

console.log(JSON.stringify(subconjuntos([1, 2, 3])));
console.log(`n=4: ${subconjuntos([1, 2, 3, 4]).length} = 2^4`);
```

```output
[[],[1],[1,2],[1,2,3],[1,3],[2],[2,3],[3]]
n=4: 16 = 2^4
```

```notes
1 = "As anotações de tipo servem ao verificador de tipos: o Node as apaga antes de rodar."
5 = "Cópia: o caminho continua mudando, e guardar o próprio array deixaria todos iguais."
7 = "Escolha: o elemento entra no caminho."
8 = "Explora: i + 1 só olha para a frente."
9 = "Desfaz: o caminho volta ao que era, pronto para a próxima escolha."
```

```go name=subconjuntos.go
package main

import (
	"fmt"
	"slices"
)

func subconjuntos(nums []int) [][]int {
	var saida [][]int
	var caminho []int
	var andar func(inicio int)
	andar = func(inicio int) {
		saida = append(saida, slices.Clone(caminho)) // copia
		for i := inicio; i < len(nums); i++ {
			caminho = append(caminho, nums[i]) // escolhe
			andar(i + 1)                       // explora
			caminho = caminho[:len(caminho)-1] // desfaz
		}
	}
	andar(0)
	return saida
}

func main() {
	fmt.Println(subconjuntos([]int{1, 2, 3}))
	fmt.Printf("n=4: %d = 2^4\n", len(subconjuntos([]int{1, 2, 3, 4})))
}
```

```output
[[] [1] [1 2] [1 2 3] [1 3] [2] [2 3] [3]]
n=4: 16 = 2^4
```

```notes
13 = "Cópia: o `append` pode reusar o array do caminho, e guardar o próprio `caminho` deixaria os passos seguintes sobrescrevê-lo."
15 = "Escolhe: o elemento entra no caminho."
16 = "Explora: i + 1 só olha para a frente."
17 = "Desfaz: o caminho volta ao que era, pronto para a próxima escolha."
```

```kotlin name=subconjuntos.kt
fun subconjuntos(nums: IntArray): List<List<Int>> {
    val saida = mutableListOf<List<Int>>()
    val caminho = ArrayDeque<Int>()

    fun andar(inicio: Int) {
        saida.add(caminho.toList()) // copia
        for (i in inicio until nums.size) {
            caminho.addLast(nums[i]) // escolhe
            andar(i + 1)             // explora
            caminho.removeLast()     // desfaz
        }
    }

    andar(0)
    return saida
}

fun main() {
    println(subconjuntos(intArrayOf(1, 2, 3)))
    val n4 = subconjuntos(intArrayOf(1, 2, 3, 4)).size
    println("n=4: $n4 = 2^4")
}
```

```output
[[], [1], [1, 2], [1, 2, 3], [1, 3], [2], [2, 3], [3]]
n=4: 16 = 2^4
```

```notes
6 = "Cópia: `toList()` cria uma lista nova com o que o caminho tem agora."
8 = "Escolhe: o elemento entra no caminho."
9 = "Explora: i + 1 só olha para a frente."
10 = "Desfaz: o caminho volta ao que era, pronto para a próxima escolha."
```

```panel
kind = "flow"
title = "O laço"
steps = [
  "escolhe",
  "explora",
  "desfaz",
]
```

## armadilha.java

{{quiz:c1-trap-1}}

# i, i + 1, pular e cortar

- Chamar com i deixa reusar o candidato. Com i + 1, cada um entra uma vez.
- Com repetidos, ordeno e pulo igual ao anterior no mesmo nível: i > ini.
- Com entrada ordenada, break quando o candidato passa do que falta: corta a subárvore inteira.

## ideia.md

```md
# Três alavancas no mesmo esqueleto
**Reusar:** chamar com i deixa o mesmo candidato valer de novo (combination sum). Com i + 1, cada um entra uma vez.
**Pular igual:** com entrada repetida, ordene e use if (i > ini && a[i] == a[i - 1]) continue. A duplicata nem é gerada.
**Cortar:** com a entrada ordenada, se o candidato passa do que falta, dê break: os seguintes também passam.
Um Set no fim também tira as duplicatas, mas gera tudo e descarta depois.
```

```notes
3 = "No mesmo nível: valores iguais ainda podem aparecer juntos por níveis diferentes, como [1, 2, 2]. O que se evita é começar o mesmo ramo duas vezes."
```

```panel
kind = "table"
title = "Que alavanca cada problema usa"
header = ["Problema (LeetCode)", "Chamada", "Pula iguais", "Break"]
rows = [
  ["Subsets 78", "`i + 1`", "não", "não"],
  ["Subsets II 90", "`i + 1`", "sim", "não"],
  ["Combination Sum 39", "`i`", "não", "sim"],
  ["Combination Sum II 40", "`i + 1`", "sim", "sim"],
  ["Permutations 46", "`usado[]`", "não", "não"],
]
```

## Combinacoes.java

```java
import java.util.*;

public class Combinacoes {
    static int chamadas;
    static boolean reusa, poda = true;
    static List<List<Integer>> out;

    static void gerar(int[] a, int ini, int falta,
                      Deque<Integer> atual) {
        chamadas++;
        if (falta < 0) return;
        if (falta == 0) {
            out.add(new ArrayList<>(atual));
            return;
        }
        for (int i = ini; i < a.length; i++) {
            if (poda && a[i] > falta) break;
            if (!reusa && i > ini && a[i] == a[i - 1])
                continue;
            atual.addLast(a[i]);
            gerar(a, reusa ? i : i + 1,
                  falta - a[i], atual);
            atual.removeLast();
        }
    }

    static List<List<Integer>> soma(int[] nums,
                                    int alvo) {
        int[] a = nums.clone();
        Arrays.sort(a);
        out = new ArrayList<>();
        chamadas = 0;
        gerar(a, 0, alvo, new ArrayDeque<>());
        return out;
    }

    public static void main(String[] args) {
        reusa = true;
        int[] b = {2, 3, 6, 7};
        System.out.println(soma(b, 7));
        reusa = false;
        int[] c = {10, 1, 2, 7, 6, 1, 5};
        System.out.println(soma(c, 8));
        int com = chamadas;
        poda = false;
        soma(c, 8);
        System.out.println("chamadas: " + com
            + " com break, " + chamadas + " sem");
    }
}
```

```output
[[2, 2, 3], [7]]
[[1, 1, 6], [1, 2, 5], [1, 7], [2, 6]]
chamadas: 17 com break, 47 sem
```

```notes
17 = "Ordenado: o resto é ainda maior."
18 = "Só pula igual no mesmo nível: i > ini."
21 = "reusa: i mantém o candidato. Sem reusa: i + 1, cada um entra uma vez."
```

```python name=combinacoes.py
def soma_combinacoes(nums, alvo, repetir, podar=True):
    a = sorted(nums)
    saida, caminho = [], []
    chamadas = 0

    def andar(inicio, resto):
        nonlocal chamadas
        chamadas += 1
        if resto < 0:
            return
        if resto == 0:
            saida.append(caminho.copy())
            return
        for i in range(inicio, len(a)):
            if podar and a[i] > resto:
                break
            if not repetir and i > inicio and a[i] == a[i - 1]:
                continue
            caminho.append(a[i])
            andar(i if repetir else i + 1, resto - a[i])
            caminho.pop()

    andar(0, alvo)
    return saida, chamadas


print(soma_combinacoes([2, 3, 6, 7], 7, repetir=True)[0])
c = [10, 1, 2, 7, 6, 1, 5]
achadas, com_break = soma_combinacoes(c, 8, repetir=False)
print(achadas)
_, sem = soma_combinacoes(c, 8, repetir=False, podar=False)
print(f"chamadas: {com_break} com break, {sem} sem")
```

```output
[[2, 2, 3], [7]]
[[1, 1, 6], [1, 2, 5], [1, 7], [2, 6]]
chamadas: 17 com break, 47 sem
```

```notes
2 = "`sorted` devolve uma lista nova: a entrada de quem chamou fica como estava."
15 = "Ordenado: os próximos são maiores ainda."
17 = "Pula só o igual no mesmo nível: i > inicio."
20 = "repetir: i mantém o candidato. Sem repetir: i + 1, cada um entra uma vez."
```

```typescript name=combinacoes.ts
function somaCombinacoes(nums: number[], alvo: number,
  repetir: boolean, podar = true) {
  const a = nums.toSorted((x, y) => x - y);
  const saida: number[][] = [];
  const caminho: number[] = [];
  let chamadas = 0;
  function andar(inicio: number, resto: number): void {
    chamadas++;
    if (resto < 0) return;
    if (resto === 0) {
      saida.push([...caminho]);
      return;
    }
    for (let i = inicio; i < a.length; i++) {
      if (podar && a[i] > resto) break;
      if (!repetir && i > inicio && a[i] === a[i - 1]) continue;
      caminho.push(a[i]);
      andar(repetir ? i : i + 1, resto - a[i]);
      caminho.pop();
    }
  }
  andar(0, alvo);
  return { saida, chamadas };
}

console.log(JSON.stringify(somaCombinacoes([2, 3, 6, 7], 7, true).saida));
const c = [10, 1, 2, 7, 6, 1, 5];
const comBreak = somaCombinacoes(c, 8, false);
console.log(JSON.stringify(comBreak.saida));
const sem = somaCombinacoes(c, 8, false, false);
console.log(`chamadas: ${comBreak.chamadas} com break, ${sem.chamadas} sem`);
```

```output
[[2,2,3],[7]]
[[1,1,6],[1,2,5],[1,7],[2,6]]
chamadas: 17 com break, 47 sem
```

```notes
3 = "`toSorted` devolve um array novo: a entrada de quem chamou fica como estava."
15 = "Ordenado: o resto é ainda maior."
16 = "Só pula iguais no mesmo nível: i > inicio."
18 = "repetir: i mantém o candidato. Sem repetir: i + 1, cada um entra uma vez."
```

```go name=combinacoes.go
package main

import (
	"fmt"
	"slices"
)

func somaCombinacoes(nums []int, alvo int,
	repetir, podar bool) (saida [][]int, chamadas int) {
	a := slices.Sorted(slices.Values(nums))
	var caminho []int
	var andar func(inicio, resto int)
	andar = func(inicio, resto int) {
		chamadas++
		if resto < 0 {
			return
		}
		if resto == 0 {
			saida = append(saida, slices.Clone(caminho))
			return
		}
		for i := inicio; i < len(a); i++ {
			if podar && a[i] > resto {
				break
			}
			if !repetir && i > inicio && a[i] == a[i-1] {
				continue
			}
			proximo := i + 1
			if repetir {
				proximo = i
			}
			caminho = append(caminho, a[i])
			andar(proximo, resto-a[i])
			caminho = caminho[:len(caminho)-1]
		}
	}
	andar(0, alvo)
	return saida, chamadas
}

func main() {
	achadas, _ := somaCombinacoes([]int{2, 3, 6, 7}, 7, true, true)
	fmt.Println(achadas)
	c := []int{10, 1, 2, 7, 6, 1, 5}
	achadas, comBreak := somaCombinacoes(c, 8, false, true)
	fmt.Println(achadas)
	_, sem := somaCombinacoes(c, 8, false, false)
	fmt.Printf("chamadas: %d com break, %d sem\n",
		comBreak, sem)
}
```

```output
[[2 2 3] [7]]
[[1 1 6] [1 2 5] [1 7] [2 6]]
chamadas: 17 com break, 47 sem
```

```notes
10 = "A entrada fica como estava."
24 = "Ordenado: o resto é ainda maior."
26 = "Só pula igual no mesmo nível: i > inicio."
29 = "repetir: i mantém o candidato."
```

```kotlin name=combinacoes.kt
fun somaCombinacoes(
    nums: IntArray, alvo: Int,
    repetir: Boolean, podar: Boolean = true,
): Pair<List<List<Int>>, Int> {
    val a = nums.sortedArray()
    val saida = mutableListOf<List<Int>>()
    val caminho = ArrayDeque<Int>()
    var chamadas = 0

    fun andar(inicio: Int, resto: Int) {
        chamadas++
        if (resto < 0) return
        if (resto == 0) {
            saida.add(caminho.toList())
            return
        }
        for (i in inicio until a.size) {
            if (podar && a[i] > resto) break
            if (!repetir && i > inicio && a[i] == a[i - 1]) continue
            caminho.addLast(a[i])
            andar(if (repetir) i else i + 1, resto - a[i])
            caminho.removeLast()
        }
    }

    andar(0, alvo)
    return saida to chamadas
}

fun main() {
    val b = intArrayOf(2, 3, 6, 7)
    println(somaCombinacoes(b, 7, repetir = true).first)
    val c = intArrayOf(10, 1, 2, 7, 6, 1, 5)
    val (achadas, com) = somaCombinacoes(c, 8, repetir = false)
    println(achadas)
    val sem = somaCombinacoes(c, 8, repetir = false, podar = false)
    println("chamadas: $com com break, ${sem.second} sem")
}
```

```output
[[2, 2, 3], [7]]
[[1, 1, 6], [1, 2, 5], [1, 7], [2, 6]]
chamadas: 17 com break, 47 sem
```

```notes
5 = "`sortedArray` devolve um array novo: a entrada de quem chamou fica como estava."
18 = "Ordenado: o resto é ainda maior."
19 = "Só pula igual no mesmo nível: i > inicio."
21 = "repetir: i mantém o candidato. Sem repetir: i + 1, cada um entra uma vez."
```

```panel
kind = "text"
title = "Onde o corte aparece"
lines = [
  "A segunda busca visita 17 chamadas com break e 47 sem: a saída é a mesma, a conta não.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Podar antes de descer

- A poda checa a restrição ao escolher: casa atacada, nem desce.
- N-rainhas: n! no pior caso (8! = 40.320 para n = 8), e as diagonais cortam muito mais: 2.057 nós. Sem a restrição de colunas seriam 8⁸ ≈ 16,7 milhões.
- Máscaras de bits dão checagem O(1). Quando a saída é exponencial, limito a entrada ou troco listar por contar.

## Rainhas.java

```java
public class Rainhas {
    static int nos;

    static int colocar(int n, int lin,
                       int cols, int d1, int d2) {
        nos++;
        if (lin == n) return 1;
        int total = 0;
        for (int c = 0; c < n; c++) {
            int col = 1 << c;
            int dg1 = 1 << (lin + c);
            int dg2 = 1 << (lin - c + n - 1);
            if (((cols & col) | (d1 & dg1)
                    | (d2 & dg2)) != 0)
                continue;
            total += colocar(n, lin + 1,
                cols | col, d1 | dg1, d2 | dg2);
        }
        return total;
    }

    public static void main(String[] args) {
        for (int n = 4; n <= 8; n++) {
            nos = 0;
            int r = colocar(n, 0, 0, 0, 0);
            System.out.println("n=" + n + ": " + r
                + " soluções, " + nos + " nós");
        }
    }
}
```

```output
n=4: 2 soluções, 17 nós
n=5: 10 soluções, 54 nós
n=6: 4 soluções, 153 nós
n=7: 40 soluções, 552 nós
n=8: 92 soluções, 2057 nós
```

```notes
11 = "Cada diagonal tem linha + coluna ou linha − coluna constante: esse número é o índice do bit."
13 = "Poda: casa atacada, nem desce."
17 = "Desfazer de graça: o estado vai por valor no parâmetro."
```

```python name=rainhas.py
def colocar(n, linha=0, cols=0, d1=0, d2=0):
    """Devolve (soluções, nós visitados)."""
    if linha == n:
        return 1, 1
    total, nos = 0, 1
    for c in range(n):
        col = 1 << c
        dg1 = 1 << (linha + c)
        dg2 = 1 << (linha - c + n - 1)
        if cols & col or d1 & dg1 or d2 & dg2:
            continue
        achadas, vistos = colocar(n, linha + 1,
                                  cols | col, d1 | dg1, d2 | dg2)
        total += achadas
        nos += vistos
    return total, nos


for n in range(4, 9):
    solucoes, nos = colocar(n)
    print(f"n={n}: {solucoes} soluções, {nos} nós")
```

```output
n=4: 2 soluções, 17 nós
n=5: 10 soluções, 54 nós
n=6: 4 soluções, 153 nós
n=7: 40 soluções, 552 nós
n=8: 92 soluções, 2057 nós
```

```notes
1 = "O estado vai nos parâmetros: quatro inteiros, sem tabuleiro."
8 = "Cada diagonal tem linha + coluna ou linha − coluna constante: esse número é o índice do bit."
11 = "Poda: casa atacada nem desce."
13 = "Desfazer de graça: `|` cria um int novo, e este nível mantém os seus valores."
```

```typescript name=rainhas.ts
// devolve [solucoes, nos visitados]
function colocar(n: number, linha: number, cols: number,
  d1: number, d2: number): [number, number] {
  if (linha === n) return [1, 1];
  let total = 0;
  let nos = 1;
  for (let c = 0; c < n; c++) {
    const col = 1 << c;
    const dg1 = 1 << (linha + c);
    const dg2 = 1 << (linha - c + n - 1);
    if ((cols & col) | (d1 & dg1) | (d2 & dg2)) continue;
    const [achadas, vistos] = colocar(n, linha + 1,
      cols | col, d1 | dg1, d2 | dg2);
    total += achadas;
    nos += vistos;
  }
  return [total, nos];
}

for (let n = 4; n <= 8; n++) {
  const [solucoes, nos] = colocar(n, 0, 0, 0, 0);
  console.log(`n=${n}: ${solucoes} solucoes, ${nos} nos`);
}
```

```output
n=4: 2 solucoes, 17 nos
n=5: 10 solucoes, 54 nos
n=6: 4 solucoes, 153 nos
n=7: 40 solucoes, 552 nos
n=8: 92 solucoes, 2057 nos
```

```notes
2 = "O estado viaja nos parâmetros: só números, sem tabuleiro."
9 = "Cada diagonal tem linha + coluna ou linha − coluna constante: esse número é o índice do bit."
11 = "Poda: casa atacada, nem desce."
13 = "Desfazer sai de graça: `|` produz um número novo, e este nível mantém os seus valores."
```

```go name=rainhas.go
package main

import "fmt"

// devolve solucoes e nos visitados
func colocar(n, linha, cols, d1, d2 int) (int, int) {
	if linha == n {
		return 1, 1
	}
	total, nos := 0, 1
	for c := range n {
		col := 1 << c
		dg1 := 1 << (linha + c)
		dg2 := 1 << (linha - c + n - 1)
		if cols&col|d1&dg1|d2&dg2 != 0 {
			continue
		}
		achadas, vistos := colocar(n, linha+1,
			cols|col, d1|dg1, d2|dg2)
		total += achadas
		nos += vistos
	}
	return total, nos
}

func main() {
	for n := 4; n <= 8; n++ {
		solucoes, nos := colocar(n, 0, 0, 0, 0)
		fmt.Printf("n=%d: %d solucoes, %d nos\n",
			n, solucoes, nos)
	}
}
```

```output
n=4: 2 solucoes, 17 nos
n=5: 10 solucoes, 54 nos
n=6: 4 solucoes, 153 nos
n=7: 40 solucoes, 552 nos
n=8: 92 solucoes, 2057 nos
```

```notes
13 = "Cada diagonal tem linha + coluna ou linha − coluna constante: esse número é o índice do bit."
15 = "Poda: casa atacada, nem desce."
19 = "Desfazer de graça: o estado vai por valor nos parâmetros."
```

```kotlin name=rainhas.kt
// devolve solucoes e nos visitados
fun colocar(
    n: Int, linha: Int = 0,
    cols: Int = 0, d1: Int = 0, d2: Int = 0,
): Pair<Int, Int> {
    if (linha == n) return 1 to 1
    var total = 0
    var nos = 1
    for (c in 0 until n) {
        val col = 1 shl c
        val dg1 = 1 shl (linha + c)
        val dg2 = 1 shl (linha - c + n - 1)
        if (cols and col != 0 || d1 and dg1 != 0 || d2 and dg2 != 0)
            continue
        val (achadas, vistos) = colocar(
            n, linha + 1, cols or col, d1 or dg1, d2 or dg2)
        total += achadas
        nos += vistos
    }
    return total to nos
}

fun main() {
    for (n in 4..8) {
        val (solucoes, nos) = colocar(n)
        println("n=$n: $solucoes solucoes, $nos nos")
    }
}
```

```output
n=4: 2 solucoes, 17 nos
n=5: 10 solucoes, 54 nos
n=6: 4 solucoes, 153 nos
n=7: 40 solucoes, 552 nos
n=8: 92 solucoes, 2057 nos
```

```notes
11 = "Cada diagonal tem linha + coluna ou linha − coluna constante: esse número é o índice do bit."
13 = "Poda: casa atacada, nem desce."
16 = "Nada a desfazer: `or` cria um Int novo."
```

```panel
kind = "table"
title = "Quanto a poda economiza (n = 8)"
header = ["Regra", "Colocações"]
rows = [
  ["qualquer casa", "C(64, 8) ≈ 4,4 bilhões"],
  ["uma por linha", "8⁸ ≈ 16,7 milhões"],
  ["colunas distintas", "8! = 40.320"],
  ["com diagonais", "2.057 nós visitados"],
]
```

## ideia.md

```md
# Podar
**Checar antes de descer:** a restrição vale na hora de escolher, não no fim.
Escala de plantão: um por dia, ninguém dois dias seguidos. Dia sem candidato volta e troca o anterior.
**Escolha mais restrita primeiro** (no sudoku, a casa com menos opções) poda mais cedo.
Se a própria saída é exponencial, nenhuma poda salva: limite a entrada, ou troque listar por contar ou otimizar.
```

```notes
3 = "Escala de verdade, com centenas de variáveis, vai para um resolvedor como o Timefold (antigo OptaPlanner), que soma busca, poda e heurística."
```

## incidente-cupons.log

{{quiz:c3-incident-1}}

# O entrevistador cava: grade, trie e "quantas"

- Palavra na grade: DFS de cada casa, marca, desce nos 4 vizinhos e desmarca.
- Com um dicionário, a trie é a poda: prefixo ausente corta o galho.
- Se só o número importa, troco listar por contar com DP: ways[t], candidatos no laço de fora.

## PalavraNaGrade.java

```java
public class PalavraNaGrade {
    static boolean dfs(char[][] g, int r, int c,
                       String w, int k) {
        if (k == w.length()) return true;
        if (r < 0 || c < 0 || r >= g.length
                || c >= g[0].length
                || g[r][c] != w.charAt(k))
            return false;
        char t = g[r][c];
        g[r][c] = '#';
        boolean ok = dfs(g, r + 1, c, w, k + 1)
            || dfs(g, r - 1, c, w, k + 1)
            || dfs(g, r, c + 1, w, k + 1)
            || dfs(g, r, c - 1, w, k + 1);
        g[r][c] = t;
        return ok;
    }

    static boolean existe(char[][] g, String w) {
        for (int r = 0; r < g.length; r++)
            for (int c = 0; c < g[0].length; c++)
                if (dfs(g, r, c, w, 0)) return true;
        return false;
    }

    public static void main(String[] args) {
        char[][] g = {"ABCE".toCharArray(),
            "SFCS".toCharArray(),
            "ADEE".toCharArray()};
        String[] ws = {"ABCCED", "SEE", "ABCB"};
        for (String w : ws)
            System.out.println(w + "=" + existe(g, w));
    }
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
10 = "Marca: a casa está no caminho. Muda a entrada: se quem chamou espera a grade intacta, use uma cópia."
15 = "Sem desmarcar, a casa usada num galho que falhou ficaria proibida nos seguintes."
```

```python name=palavra_na_grade.py
def existe(grade, palavra):
    linhas, colunas = len(grade), len(grade[0])

    def dfs(l, c, k):
        if k == len(palavra):
            return True
        if not (0 <= l < linhas and 0 <= c < colunas):
            return False
        if grade[l][c] != palavra[k]:
            return False
        letra, grade[l][c] = grade[l][c], "#"
        achou = any(
            dfs(l + dl, c + dc, k + 1)
            for dl, dc in ((1, 0), (-1, 0), (0, 1), (0, -1))
        )
        grade[l][c] = letra
        return achou

    return any(
        dfs(l, c, 0) for l in range(linhas) for c in range(colunas)
    )


grade = [list(linha) for linha in ("ABCE", "SFCS", "ADEE")]
for p in ("ABCCED", "SEE", "ABCB"):
    print(f"{p}={existe(grade, p)}")
```

```output
ABCCED=True
SEE=True
ABCB=False
```

```notes
11 = "Marca: a casa está no caminho. A grade fica alterada durante a busca e é restaurada na volta."
12 = "`any` para no primeiro vizinho que devolve True."
16 = "Sem desmarcar, uma casa usada num ramo que falhou ficaria proibida nos seguintes."
24 = "Uma `str` não pode ser alterada: cada linha vira uma lista de letras."
```

```typescript name=palavra-na-grade.ts
function existe(grade: string[][], palavra: string): boolean {
  const linhas = grade.length;
  const colunas = grade[0].length;

  function dfs(l: number, c: number, k: number): boolean {
    if (k === palavra.length) return true;
    if (l < 0 || c < 0 || l >= linhas || c >= colunas) return false;
    if (grade[l][c] !== palavra[k]) return false;
    const letra = grade[l][c];
    grade[l][c] = "#";
    const achou = [[1, 0], [-1, 0], [0, 1], [0, -1]]
      .some(([dl, dc]) => dfs(l + dl, c + dc, k + 1));
    grade[l][c] = letra;
    return achou;
  }

  return grade.some((linha, l) => linha.some((_, c) => dfs(l, c, 0)));
}

const grade = ["ABCE", "SFCS", "ADEE"].map((linha) => [...linha]);
for (const p of ["ABCCED", "SEE", "ABCB"]) {
  console.log(`${p}=${existe(grade, p)}`);
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
10 = "Marca: a casa está no caminho. A grade fica alterada durante a busca e é restaurada na volta."
12 = "`some` para no primeiro vizinho que devolve true."
13 = "Sem desmarcar, uma casa usada num ramo que falhou ficaria proibida nos seguintes."
20 = "Uma string não pode ser alterada: cada linha é espalhada num array de letras."
```

```go name=palavra_na_grade.go
package main

import "fmt"

func dfs(g [][]byte, l, c int, p string, k int) bool {
	if k == len(p) {
		return true
	}
	if l < 0 || c < 0 || l >= len(g) ||
		c >= len(g[0]) || g[l][c] != p[k] {
		return false
	}
	letra := g[l][c]
	g[l][c] = '#'
	achou := dfs(g, l+1, c, p, k+1) ||
		dfs(g, l-1, c, p, k+1) ||
		dfs(g, l, c+1, p, k+1) ||
		dfs(g, l, c-1, p, k+1)
	g[l][c] = letra
	return achou
}

func existe(g [][]byte, p string) bool {
	for l := range g {
		for c := range g[l] {
			if dfs(g, l, c, p, 0) {
				return true
			}
		}
	}
	return false
}

func main() {
	g := [][]byte{[]byte("ABCE"),
		[]byte("SFCS"),
		[]byte("ADEE")}
	for _, p := range []string{"ABCCED", "SEE", "ABCB"} {
		fmt.Printf("%s=%t\n", p, existe(g, p))
	}
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
14 = "Marca: a casa está no caminho."
19 = "Sem desmarcar, a casa usada num galho que falhou ficaria proibida nos seguintes."
35 = "Uma string é só de leitura: cada linha vira um `[]byte`, um byte por letra ASCII."
```

```kotlin name=palavranagrade.kt
fun existe(grade: Array<CharArray>, palavra: String): Boolean {
    fun dfs(l: Int, c: Int, k: Int): Boolean {
        if (k == palavra.length) return true
        if (l !in grade.indices || c !in grade[0].indices) return false
        if (grade[l][c] != palavra[k]) return false
        val letra = grade[l][c]
        grade[l][c] = '#'
        val achou = dfs(l + 1, c, k + 1) ||
            dfs(l - 1, c, k + 1) ||
            dfs(l, c + 1, k + 1) ||
            dfs(l, c - 1, k + 1)
        grade[l][c] = letra
        return achou
    }

    return grade.indices.any { l ->
        grade[l].indices.any { c -> dfs(l, c, 0) }
    }
}

fun main() {
    val grade = arrayOf("ABCE", "SFCS", "ADEE")
        .map { it.toCharArray() }
        .toTypedArray()
    for (p in listOf("ABCCED", "SEE", "ABCB")) {
        println("$p=${existe(grade, p)}")
    }
}
```

```output
ABCCED=true
SEE=true
ABCB=false
```

```notes
7 = "Marca: a casa está no caminho."
12 = "Sem desmarcar, uma casa usada num ramo que falhou ficaria proibida nos seguintes."
16 = "`any` para no primeiro ponto de partida que dá certo."
```

```panel
kind = "table"
title = "Word Search contra Word Search II"
header = ["Problema", "Ideia central"]
rows = [
  ["Word Search (LeetCode 79)", "DFS de cada casa com a 1ª letra, marca e desmarca. O sentinela `#` poupa a matriz de visitados, O(m · n)."],
  ["Word Search II (LeetCode 212)", "Uma trie com o dicionário: uma DFS por casa descendo na trie junto. Prefixo ausente corta."],
]
```

## ideia.md

```md
# A trie como poda
Cada nó da trie é um prefixo. A DFS desce na grade e na trie juntas.
Prefixo ausente na trie: corta o galho.
Achou a palavra: apague a marca dela, para não repetir.
Remova as folhas esgotadas, e a trie encolhe durante a busca.
```

```panel
kind = "flow"
title = "Trie com \"casa\" e \"casal\""
steps = [
  "casa C",
  "trie c",
  "s",
  "a (fim: registra \"casa\")",
  "l (fim: \"casal\")",
]
```

## Contar.java

```java
public class Contar {
    static int fora(int[] cand, int alvo) {
        int[] ways = new int[alvo + 1];
        ways[0] = 1;
        for (int x : cand)
            for (int t = x; t <= alvo; t++)
                ways[t] += ways[t - x];
        return ways[alvo];
    }

    static int ordens(int[] cand, int alvo) {
        int[] ways = new int[alvo + 1];
        ways[0] = 1;
        for (int t = 1; t <= alvo; t++)
            for (int x : cand)
                if (x <= t) ways[t] += ways[t - x];
        return ways[alvo];
    }

    public static void main(String[] args) {
        int[] c = {2, 3, 6, 7};
        System.out.println(fora(c, 7));
        System.out.println(ordens(c, 7));
    }
}
```

```output
2
4
```

```notes
5 = "Candidatos fora: cada multiconjunto uma vez."
14 = "Totais fora: a ordem passa a contar, então {2, 2, 3} vale 3 vezes."
```

```python name=contar.py
def candidatos_fora(candidatos, alvo):
    formas = [1] + [0] * alvo
    for x in candidatos:
        for t in range(x, alvo + 1):
            formas[t] += formas[t - x]
    return formas[alvo]


def totais_fora(candidatos, alvo):
    formas = [1] + [0] * alvo
    for t in range(1, alvo + 1):
        formas[t] = sum(formas[t - x] for x in candidatos if x <= t)
    return formas[alvo]


c = [2, 3, 6, 7]
print(candidatos_fora(c, 7))
print(totais_fora(c, 7))
```

```output
2
4
```

```notes
3 = "Candidatos por fora: cada multiconjunto uma vez."
11 = "Totais por fora: a ordem passa a contar, e {2, 2, 3} vale 3."
```

```typescript name=contar.ts
function candidatosFora(cand: number[], alvo: number): number {
  const formas = new Array<number>(alvo + 1).fill(0);
  formas[0] = 1;
  for (const x of cand) {
    for (let t = x; t <= alvo; t++) formas[t] += formas[t - x];
  }
  return formas[alvo];
}

function totaisFora(cand: number[], alvo: number): number {
  const formas = new Array<number>(alvo + 1).fill(0);
  formas[0] = 1;
  for (let t = 1; t <= alvo; t++) {
    for (const x of cand) if (x <= t) formas[t] += formas[t - x];
  }
  return formas[alvo];
}

const c = [2, 3, 6, 7];
console.log(candidatosFora(c, 7));
console.log(totaisFora(c, 7));
```

```output
2
4
```

```notes
4 = "Candidatos por fora: cada multiconjunto uma vez."
14 = "Totais por fora: a ordem passa a contar, e {2, 2, 3} vale 3."
```

```go name=contar.go
package main

import "fmt"

func candidatosFora(cand []int, alvo int) int {
	formas := make([]int, alvo+1)
	formas[0] = 1
	for _, x := range cand {
		for t := x; t <= alvo; t++ {
			formas[t] += formas[t-x]
		}
	}
	return formas[alvo]
}

func totaisFora(cand []int, alvo int) int {
	formas := make([]int, alvo+1)
	formas[0] = 1
	for t := 1; t <= alvo; t++ {
		for _, x := range cand {
			if x <= t {
				formas[t] += formas[t-x]
			}
		}
	}
	return formas[alvo]
}

func main() {
	c := []int{2, 3, 6, 7}
	fmt.Println(candidatosFora(c, 7))
	fmt.Println(totaisFora(c, 7))
}
```

```output
2
4
```

```notes
8 = "Candidatos fora: cada multiconjunto uma vez."
19 = "Totais fora: a ordem passa a contar, então {2, 2, 3} vale 3 vezes."
```

```kotlin name=contar.kt
fun candidatosFora(cand: IntArray, alvo: Int): Int {
    val formas = IntArray(alvo + 1)
    formas[0] = 1
    for (x in cand) {
        for (t in x..alvo) formas[t] += formas[t - x]
    }
    return formas[alvo]
}

fun totaisFora(cand: IntArray, alvo: Int): Int {
    val formas = IntArray(alvo + 1)
    formas[0] = 1
    for (t in 1..alvo) {
        for (x in cand) if (x <= t) formas[t] += formas[t - x]
    }
    return formas[alvo]
}

fun main() {
    val c = intArrayOf(2, 3, 6, 7)
    println(candidatosFora(c, 7))
    println(totaisFora(c, 7))
}
```

```output
2
4
```

```notes
4 = "Candidatos por fora: cada multiconjunto uma vez."
13 = "Totais por fora: a ordem passa a contar, e {2, 2, 3} vale 3."
```

```panel
kind = "text"
title = "Ponte"
lines = [
  "A DP é ponte: o mestre heap-busca-dp ensina a tabela.",
]
```
