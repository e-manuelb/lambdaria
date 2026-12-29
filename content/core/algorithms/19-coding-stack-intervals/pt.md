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

```rust name=temperaturas.rs
// dias ate esquentar: a pilha guarda quem espera
fn esperar_mais_quente(t: &[i32], ops: &mut usize) -> Vec<usize> {
    let mut resposta = vec![0; t.len()];
    let mut pilha: Vec<usize> = Vec::new();
    for i in 0..t.len() {
        while let Some(&j) = pilha.last()
            && t[j] < t[i]
        {
            pilha.pop();
            resposta[j] = i - j;
            *ops += 1;
        }
        pilha.push(i);
        *ops += 1;
    }
    resposta
}

fn main() {
    let t = [73, 74, 75, 71, 69, 72, 76, 73];
    let mut ops = 0; // pushes + pops
    println!("{:?}", esperar_mais_quente(&t, &mut ops));
    println!(
        "operacoes na pilha: {ops} (n = {}, max 2n = {})",
        t.len(),
        2 * t.len()
    );
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
operacoes na pilha: 14 (n = 8, max 2n = 16)
```

```notes
4 = "Um `Vec` é a pilha: `push` e `pop` no fim são O(1)."
10 = "Por isso a pilha guarda o índice: a resposta é uma distância."
```

```python name=temperaturas.py
# dias até esquentar: a pilha guarda quem espera
def esperar(t):
    resp = [0] * len(t)
    pilha = []
    ops = 0  # pushes + pops
    for i, hoje in enumerate(t):
        while pilha and t[pilha[-1]] < hoje:
            j = pilha.pop()
            resp[j] = i - j
            ops += 1
        pilha.append(i)
        ops += 1
    return resp, ops


t = [73, 74, 75, 71, 69, 72, 76, 73]
resp, ops = esperar(t)
print(resp)
print(f"operações de pilha: {ops} (n = {len(t)}, máx. 2n = {2 * len(t)})")
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
operações de pilha: 14 (n = 8, máx. 2n = 16)
```

```notes
4 = "Uma lista é a pilha: `append` e `pop` no fim custam O(1) amortizado."
11 = "Por isso a pilha guarda o índice: a resposta é uma distância."
```

```go name=temperaturas.go
package main

import "fmt"

var ops int // pushes + pops

// dias ate esquentar: a pilha guarda quem espera
func esperarMaisQuente(t []int) []int {
	resposta := make([]int, len(t))
	var pilha []int
	for i, hoje := range t {
		for len(pilha) > 0 && t[pilha[len(pilha)-1]] < hoje {
			j := pilha[len(pilha)-1]
			pilha = pilha[:len(pilha)-1]
			resposta[j] = i - j
			ops++
		}
		pilha = append(pilha, i)
		ops++
	}
	return resposta
}

func main() {
	t := []int{73, 74, 75, 71, 69, 72, 76, 73}
	fmt.Println(esperarMaisQuente(t))
	fmt.Printf("operacoes na pilha: %d (n = %d, max 2n = %d)\n",
		ops, len(t), 2*len(t))
}
```

```output
[1 1 4 2 1 1 0 0]
operacoes na pilha: 14 (n = 8, max 2n = 16)
```

```notes
13 = "Por isso a pilha guarda o índice: a resposta é uma distância."
14 = "Um slice é a pilha: `append` empilha, cortar o fim desempilha."
```

```typescript name=temperaturas.ts
let ops = 0; // pushes + pops

// dias ate esquentar: a pilha guarda quem espera
function esperar(t: number[]): number[] {
  const resp = new Array<number>(t.length).fill(0);
  const pilha: number[] = [];
  for (let i = 0; i < t.length; i++) {
    while (pilha.length > 0 && t[pilha[pilha.length - 1]] < t[i]) {
      const j = pilha.pop()!;
      resp[j] = i - j;
      ops++;
    }
    pilha.push(i);
    ops++;
  }
  return resp;
}

const t = [73, 74, 75, 71, 69, 72, 76, 73];
console.log(JSON.stringify(esperar(t)));
console.log(`operacoes: ${ops} (n = ${t.length}, max 2n = ${2 * t.length})`);
```

```output
[1,1,4,2,1,1,0,0]
operacoes: 14 (n = 8, max 2n = 16)
```

```notes
10 = "Por isso a pilha guarda índice: a resposta é uma distância."
```

```kotlin name=temperaturas.kt
var ops = 0 // pushes + pops

// dias até esquentar: a pilha guarda quem espera
fun esperar(t: IntArray): IntArray {
    val resp = IntArray(t.size)
    val pilha = ArrayDeque<Int>()
    for (i in t.indices) {
        while (pilha.isNotEmpty() && t[pilha.last()] < t[i]) {
            val j = pilha.removeLast()
            resp[j] = i - j
            ops++
        }
        pilha.addLast(i)
        ops++
    }
    return resp
}

fun main() {
    val t = intArrayOf(73, 74, 75, 71, 69, 72, 76, 73)
    println(esperar(t).contentToString())
    println("operações de pilha: $ops" +
        " (n = ${t.size}, máx. 2n = ${2 * t.size})")
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
operações de pilha: 14 (n = 8, máx. 2n = 16)
```

```notes
6 = "ArrayDeque do Kotlin: addLast(), last() e removeLast() mexem na mesma ponta."
13 = "Por isso a pilha guarda índice: a resposta é uma distância."
```

```ruby name=temperaturas.rb
# dias até esquentar: a pilha guarda quem espera
def esperar(temps)
  resp = Array.new(temps.size, 0)
  pilha = []
  temps.each_with_index do |t, i|
    while pilha.any? && temps[pilha.last] < t
      j = pilha.pop
      resp[j] = i - j
    end
    pilha << i
  end
  [resp, (2 * temps.size) - pilha.size]
end

temps = [73, 74, 75, 71, 69, 72, 76, 73]
resp, ops = esperar(temps)
p resp
puts "operações de pilha: #{ops} (n = #{temps.size}, máx. 2n = #{2 * temps.size})"
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
operações de pilha: 14 (n = 8, máx. 2n = 16)
```

```notes
8 = "A pilha guarda o índice: a resposta é uma distância."
10 = "Um Array é a pilha."
12 = "No máximo 2n operações."
```

```csharp name=Temperaturas.cs
int[] t = [73, 74, 75, 71, 69, 72, 76, 73];
var (resp, ops) = Esperar(t);
Console.WriteLine($"[{string.Join(", ", resp)}]");
Console.WriteLine($"operações de pilha: {ops} "
    + $"(n = {t.Length}, máx. 2n = {2 * t.Length})");

// dias até esquentar: a pilha guarda quem espera
static (int[], int) Esperar(int[] t)
{
    var resp = new int[t.Length];
    var pilha = new Stack<int>();
    var ops = 0; // pushes + pops
    for (var i = 0; i < t.Length; i++)
    {
        while (pilha.TryPeek(out var j) && t[j] < t[i])
        {
            pilha.Pop();
            resp[j] = i - j;
            ops++;
        }
        pilha.Push(i);
        ops++;
    }
    return (resp, ops);
}
```

```output
[1, 1, 4, 2, 1, 1, 0, 0]
operações de pilha: 14 (n = 8, máx. 2n = 16)
```

```notes
11 = "Stack<T> é uma pilha sobre um array, sem trava: é a escolha normal para uma thread."
21 = "Por isso a pilha guarda o índice: a resposta é uma distância."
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

```rust name=histograma.rs
fn maior_retangulo(h: &[usize]) -> usize {
    let mut pilha: Vec<usize> = Vec::new();
    let mut melhor = 0;
    for i in 0..=h.len() {
        // i == n conta como altura 0: esvazia a pilha
        let atual = if i == h.len() { 0 } else { h[i] };
        while let Some(&topo) = pilha.last()
            && h[topo] >= atual
        {
            pilha.pop();
            let esq = pilha.last().map_or(-1, |&l| l as isize);
            let largura = (i as isize - esq - 1) as usize;
            melhor = melhor.max(h[topo] * largura);
        }
        pilha.push(i);
    }
    melhor
}

fn main() {
    println!("{}", maior_retangulo(&[2, 1, 5, 6, 2, 3]));
    println!("{}", maior_retangulo(&[2, 4]));
    println!("{}", maior_retangulo(&[3, 3, 3]));
}
```

```output
10
4
9
```

```notes
5 = "i == n conta como altura 0: derruba quem sobrou."
11 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
```

```python name=histograma.py
def maior_retangulo(h):
    pilha = []
    melhor = 0
    # o 0 extra no fim esvazia a pilha
    for i, atual in enumerate([*h, 0]):
        while pilha and h[pilha[-1]] >= atual:
            altura = h[pilha.pop()]
            esquerda = pilha[-1] if pilha else -1
            melhor = max(melhor, altura * (i - esquerda - 1))
        pilha.append(i)
    return melhor


print(maior_retangulo([2, 1, 5, 6, 2, 3]))
print(maior_retangulo([2, 4]))
print(maior_retangulo([3, 3, 3]))
```

```output
10
4
9
```

```notes
5 = "O 0 acrescentado é a sentinela: derruba todo mundo que sobrou."
8 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
```

```go name=histograma.go
package main

import "fmt"

func maiorRetangulo(h []int) int {
	var pilha []int
	melhor := 0
	for i := 0; i <= len(h); i++ {
		// i == n conta como altura 0: esvazia a pilha
		atual := 0
		if i < len(h) {
			atual = h[i]
		}
		for len(pilha) > 0 && h[pilha[len(pilha)-1]] >= atual {
			altura := h[pilha[len(pilha)-1]]
			pilha = pilha[:len(pilha)-1]
			esq := -1
			if len(pilha) > 0 {
				esq = pilha[len(pilha)-1]
			}
			melhor = max(melhor, altura*(i-esq-1))
		}
		pilha = append(pilha, i)
	}
	return melhor
}

func main() {
	fmt.Println(maiorRetangulo([]int{2, 1, 5, 6, 2, 3}))
	fmt.Println(maiorRetangulo([]int{2, 4}))
	fmt.Println(maiorRetangulo([]int{3, 3, 3}))
}
```

```output
10
4
9
```

```notes
9 = "i == n conta como altura 0: derruba quem sobrou."
19 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
```

```typescript name=histograma.ts
function maiorRetangulo(h: number[]): number {
  const pilha: number[] = [];
  let melhor = 0;
  for (let i = 0; i <= h.length; i++) {
    // i == n vale altura 0: esvazia a pilha
    const atual = i === h.length ? 0 : h[i];
    while (pilha.length > 0 && h[pilha[pilha.length - 1]] >= atual) {
      const altura = h[pilha.pop()!];
      const esquerda = pilha.length > 0 ? pilha[pilha.length - 1] : -1;
      melhor = Math.max(melhor, altura * (i - esquerda - 1));
    }
    pilha.push(i);
  }
  return melhor;
}

console.log(maiorRetangulo([2, 1, 5, 6, 2, 3]));
console.log(maiorRetangulo([2, 4]));
console.log(maiorRetangulo([3, 3, 3]));
```

```output
10
4
9
```

```notes
6 = "i == n vale altura 0: derruba todo mundo que sobrou."
9 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
```

```kotlin name=histograma.kt
fun largestRectangleArea(h: IntArray): Int {
    val pilha = ArrayDeque<Int>()
    var melhor = 0
    for (i in 0..h.size) {
        // i == n vale altura 0: esvazia a pilha
        val atual = if (i == h.size) 0 else h[i]
        while (pilha.isNotEmpty() &&
            h[pilha.last()] >= atual) {
            val altura = h[pilha.removeLast()]
            val esquerda = pilha.lastOrNull() ?: -1
            melhor = maxOf(melhor, altura * (i - esquerda - 1))
        }
        pilha.addLast(i)
    }
    return melhor
}

fun main() {
    println(largestRectangleArea(
        intArrayOf(2, 1, 5, 6, 2, 3)))
    println(largestRectangleArea(intArrayOf(2, 4)))
    println(largestRectangleArea(intArrayOf(3, 3, 3)))
}
```

```output
10
4
9
```

```notes
6 = "i == n vale altura 0: derruba todo mundo que sobrou."
10 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
```

```ruby name=histograma.rb
def largura(pilha, pos) = pos - (pilha.last || -1) - 1

def maior_retangulo(alturas)
  pilha = []
  melhor = 0
  [*alturas, 0].each_with_index do |atual, i|
    while pilha.any? && alturas[pilha.last] >= atual
      altura = alturas[pilha.pop]
      melhor = [melhor, altura * largura(pilha, i)].max
    end
    pilha << i
  end
  melhor
end

p maior_retangulo([2, 1, 5, 6, 2, 3])
p maior_retangulo([2, 4])
p maior_retangulo([3, 3, 3])
```

```output
10
4
9
```

```notes
1 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
6 = "Um 0 no fim entra numa cópia das alturas: derruba todos os que sobraram."
```

```csharp name=Histograma.cs
Console.WriteLine(LargestRectangleArea([2, 1, 5, 6, 2, 3]));
Console.WriteLine(LargestRectangleArea([2, 4]));
Console.WriteLine(LargestRectangleArea([3, 3, 3]));

static int LargestRectangleArea(int[] h)
{
    var pilha = new Stack<int>();
    var melhor = 0;
    for (var i = 0; i <= h.Length; i++)
    {
        // i == n vale altura 0: esvazia a pilha
        var atual = i == h.Length ? 0 : h[i];
        while (pilha.Count > 0
            && h[pilha.Peek()] >= atual)
        {
            var altura = h[pilha.Pop()];
            var esquerda =
                pilha.Count == 0 ? -1 : pilha.Peek();
            melhor = Math.Max(melhor,
                altura * (i - esquerda - 1));
        }
        pilha.Push(i);
    }
    return melhor;
}
```

```output
10
4
9
```

```notes
12 = "i == n vale altura 0: derruba todos os que sobraram."
18 = "O novo topo é a primeira barra menor à esquerda: o retângulo começa logo depois dela."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Ordenar pelo início e mesclar

- Ordenado pelo início, um intervalo só pode sobrepor o último bloco da saída.
- Sobrepõe se atual.inicio <= ultimo.fim, e o fim vira o max dos dois: ordenar pelo início não ordena os fins.
- Custo O(n log n) pela ordenação. No Java, uso comparingInt (a subtração de int estoura). Ordeno uma cópia e pergunto se encostar junta.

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

```rust name=manutencao.rs
// faixas [inicio, fim]
fn mesclar(intervalos: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let mut a = intervalos.to_vec();
    a.sort_by_key(|x| x[0]);
    let mut saida: Vec<[i32; 2]> = Vec::new();
    for iv in a {
        match saida.last_mut() {
            Some(ult) if iv[0] <= ult[1] => ult[1] = ult[1].max(iv[1]),
            _ => saida.push(iv),
        }
    }
    saida
}

fn main() {
    let entrada = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]];
    println!("{:?}", mesclar(&entrada));
    println!("encostando {:?}", mesclar(&[[1, 4], [4, 5]]));
    println!("contido {:?}", mesclar(&[[1, 10], [2, 3]]));
    println!("entrada: {:?}", entrada);
}
```

```output
[[1, 6], [8, 10], [15, 20]]
encostando [[1, 5]]
contido [[1, 10]]
entrada: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
3 = "`sort_by_key` exige `&mut`: ordene uma cópia."
4 = "Compara as chaves com `Ord`: não existe `a[0] - b[0]` para estourar."
8 = "<= junta os que encostam; com < ficam separados: é decisão de negócio, pergunte."
```

```python name=manutencao.py
# faixas [inicio, fim]
def mesclar(intervalos):
    saida = []
    for inicio, fim in sorted(intervalos):
        if saida and inicio <= saida[-1][1]:
            saida[-1][1] = max(saida[-1][1], fim)
        else:
            saida.append([inicio, fim])
    return saida


faixas = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
print(mesclar(faixas))
print("encostados", mesclar([[1, 4], [4, 5]]))
print("contido", mesclar([[1, 10], [2, 3]]))
print("entrada:", faixas)
```

```output
[[1, 6], [8, 10], [15, 20]]
encostados [[1, 5]]
contido [[1, 10]]
entrada: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
4 = "O `sorted` devolve uma lista nova, e a ordem de quem chamou fica. Compara os pares sem subtrair."
5 = "<= junta os que se encostam; com < eles ficam separados: é decisão do negócio, pergunte."
```

```go name=manutencao.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

// faixas [inicio, fim]
func mesclar(intervalos [][2]int) [][2]int {
	a := slices.Clone(intervalos)
	slices.SortFunc(a, func(x, y [2]int) int {
		return cmp.Compare(x[0], y[0])
	})
	var saida [][2]int
	for _, iv := range a {
		if n := len(saida); n > 0 && iv[0] <= saida[n-1][1] {
			saida[n-1][1] = max(saida[n-1][1], iv[1])
		} else {
			saida = append(saida, iv)
		}
	}
	return saida
}

func main() {
	entrada := [][2]int{{8, 10}, {1, 3}, {2, 6}, {15, 18}, {17, 20}}
	fmt.Println(mesclar(entrada))
	fmt.Println("encostando", mesclar([][2]int{{1, 4}, {4, 5}}))
	fmt.Println("contido", mesclar([][2]int{{1, 10}, {2, 3}}))
	fmt.Println("entrada:", entrada)
}
```

```output
[[1 6] [8 10] [15 20]]
encostando [[1 5]]
contido [[1 10]]
entrada: [[8 10] [1 3] [2 6] [15 18] [17 20]]
```

```notes
11 = "`slices.SortFunc` ordena no próprio slice e mudaria o de quem chamou. Ordene uma cópia."
13 = "`cmp.Compare` compara sem subtrair, então valores grandes de sinais opostos não dão a volta."
17 = "<= junta os que encostam; com < ficam separados: é decisão de negócio, pergunte."
```

```typescript name=manutencao.ts
type Faixa = [inicio: number, fim: number];

function mesclar(faixas: Faixa[]): Faixa[] {
  const ordem = faixas.toSorted((a, b) => a[0] - b[0]);
  const saida: Faixa[] = [];
  for (const [inicio, fim] of ordem) {
    const ult = saida.at(-1);
    if (ult && inicio <= ult[1]) ult[1] = Math.max(ult[1], fim);
    else saida.push([inicio, fim]);
  }
  return saida;
}

const entrada: Faixa[] = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]];
console.log(JSON.stringify(mesclar(entrada)));
console.log("encostados", JSON.stringify(mesclar([[1, 4], [4, 5]])));
console.log("contido", JSON.stringify(mesclar([[1, 10], [2, 3]])));
console.log("entrada:", JSON.stringify(entrada));
```

```output
[[1,6],[8,10],[15,20]]
encostados [[1,5]]
contido [[1,10]]
entrada: [[8,10],[1,3],[2,6],[15,18],[17,20]]
```

```notes
1 = "Só tipo: a tupla é um array comum quando roda."
4 = "`toSorted` copia e ordena. `number` não estoura na subtração como um int de 32 bits."
8 = "<= junta os que se encostam; com < eles ficam separados: é decisão do negócio, pergunte."
```

```kotlin name=manutencao.kt
// faixas de .first até .second
fun merge(faixas: List<Pair<Int, Int>>): List<Pair<Int, Int>> {
    val out = mutableListOf<Pair<Int, Int>>()
    for (prox in faixas.sortedBy { it.first }) {
        val ult = out.lastOrNull()
        if (ult != null && prox.first <= ult.second)
            out[out.lastIndex] =
                ult.first to maxOf(ult.second, prox.second)
        else
            out.add(prox)
    }
    return out
}

fun mostrar(trechos: List<Pair<Int, Int>>) =
    trechos.map { (s, e) -> "$s-$e" }.toString()

fun main() {
    val entrada = listOf(
        8 to 10, 1 to 3, 2 to 6, 15 to 18, 17 to 20)
    println(mostrar(merge(entrada)))
    println("encostados ${mostrar(merge(listOf(1 to 4, 4 to 5)))}")
    println("contido ${mostrar(merge(listOf(1 to 10, 2 to 3)))}")
    println("entrada: ${mostrar(entrada)}")
}
```

```output
[1-6, 8-10, 15-20]
encostados [1-5]
contido [1-10]
entrada: [8-10, 1-3, 2-6, 15-18, 17-20]
```

```notes
4 = "sortedBy devolve uma cópia ordenada, então a lista de quem chamou mantém a ordem, e compara as chaves sem subtrair."
6 = "<= junta os que se encostam; com < eles ficam separados: é decisão do negócio, pergunte."
```

```ruby name=manutencao.rb
# faixas [início, fim]
def merge(faixas)
  saida = []
  faixas.sort_by(&:first).each do |de, ate|
    bloco = saida.last
    if bloco && de <= bloco[1]
      bloco[1] = [bloco[1], ate].max
    else
      saida << [de, ate]
    end
  end
  saida
end

entrada = [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
p merge(entrada)
puts "encostados #{merge([[1, 4], [4, 5]])}"
puts "contido #{merge([[1, 10], [2, 3]])}"
puts "entrada: #{entrada}"
```

```output
[[1, 6], [8, 10], [15, 20]]
encostados [[1, 5]]
contido [[1, 10]]
entrada: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
4 = "sort_by devolve um array novo: o array de quem chamou fica como estava."
6 = "<= junta os que se encostam; com < eles ficam separados: é decisão de negócio, pergunte."
9 = "Um par novo: mudar o bloco depois não muda a entrada."
```

```csharp name=Manutencao.cs
int[][] entrada = [[8, 10], [1, 3], [2, 6], [15, 18],
    [17, 20]];
Console.WriteLine(Texto(Merge(entrada)));
Console.WriteLine("encostados "
    + Texto(Merge([[1, 4], [4, 5]])));
Console.WriteLine("contido "
    + Texto(Merge([[1, 10], [2, 3]])));
Console.WriteLine("entrada: " + Texto(entrada));

static string Texto(int[][] m) => "["
    + string.Join(", ", m.Select(x => $"[{x[0]}, {x[1]}]"))
    + "]";

// faixas [inicio, fim]
static int[][] Merge(int[][] intervals)
{
    int[][] a = [.. intervals];
    Array.Sort(a, (x, y) => x[0].CompareTo(y[0]));
    var saida = new List<int[]>();
    foreach (var iv in a)
    {
        if (saida.Count > 0 && iv[0] <= saida[^1][1])
            saida[^1][1] = Math.Max(saida[^1][1], iv[1]);
        else
            saida.Add([iv[0], iv[1]]);
    }
    return [.. saida];
}
```

```output
[[1, 6], [8, 10], [15, 20]]
encostados [[1, 5]]
contido [[1, 10]]
entrada: [[8, 10], [1, 3], [2, 6], [15, 18], [17, 20]]
```

```notes
17 = "Array.Sort reordena o array que recebe, que é o de quem chamou. Ordene uma cópia."
18 = "CompareTo compara sem subtrair. O atalho x[0] - y[0] estoura a faixa do int com valores grandes de sinais opostos."
22 = "<= junta os que encostam; com < ficam separados: é decisão de negócio, pergunte."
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
- Se o menor fim é <= o início da reunião, a sala vagou: tire esse fim. Sempre coloque o fim atual. O tamanho do heap é a resposta: O(n log n).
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

```rust name=tatames.rs
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// heap com o fim de cada aula em andamento
fn tatames(aulas: &[[i32; 2]]) -> usize {
    let mut a = aulas.to_vec();
    a.sort_by_key(|x| x[0]);
    let mut fins = BinaryHeap::new();
    for [inicio, fim] in a {
        if let Some(&Reverse(primeiro)) = fins.peek()
            && primeiro <= inicio
        {
            fins.pop(); // quem libera primeiro ja liberou
        }
        fins.push(Reverse(fim));
    }
    fins.len()
}

// sem heap: inicios e fins em arrays ordenados
fn min_salas_dois_arrays(iv: &[[i32; 2]]) -> usize {
    let mut inicios: Vec<i32> = iv.iter().map(|x| x[0]).collect();
    let mut fins: Vec<i32> = iv.iter().map(|x| x[1]).collect();
    inicios.sort();
    fins.sort();
    let (mut salas, mut j) = (0, 0);
    for s in inicios {
        if s >= fins[j] {
            j += 1;
        } else {
            salas += 1;
        }
    }
    salas
}

fn main() {
    let aulas = [[0, 30], [5, 10], [15, 20], [10, 15]];
    println!("tatames: {}", tatames(&aulas));
    println!("encostando: {}", tatames(&[[1, 5], [5, 9]]));
    println!("dois arrays: {}", min_salas_dois_arrays(&aulas));
}
```

```output
tatames: 2
encostando: 1
dois arrays: 2
```

```notes
8 = "`BinaryHeap` é um max-heap: `Reverse` o transforma em min-heap."
13 = "A sala que libera primeiro já liberou: reaproveite."
```

```python name=tatames.py
import heapq


# heap com o fim de cada aula em curso
def tatames(aulas):
    fins = []
    for inicio, fim in sorted(aulas):
        if fins and fins[0] <= inicio:
            heapq.heappop(fins)  # o que vaga primeiro vagou
        heapq.heappush(fins, fim)
    return len(fins)


# sem heap: inícios e fins em listas ordenadas
def min_salas_duas_listas(aulas):
    inicios = sorted(inicio for inicio, _ in aulas)
    fins = sorted(fim for _, fim in aulas)
    salas = j = 0
    for s in inicios:
        if s >= fins[j]:
            j += 1
        else:
            salas += 1
    return salas


aulas = [(0, 30), (5, 10), (15, 20), (10, 15)]
print("tatames:", tatames(aulas))
print("encostadas:", tatames([(1, 5), (5, 9)]))
print("duas listas:", min_salas_duas_listas(aulas))
```

```output
tatames: 2
encostadas: 1
duas listas: 2
```

```notes
1 = "O `heapq` transforma uma lista comum em min-heap: o menor fim fica no índice 0."
9 = "A sala que vaga primeiro já vagou: reaproveite."
```

```go name=tatames.go
package main

import (
	"cmp"
	"container/heap"
	"fmt"
	"slices"
	"sort"
)

type heapDeFins struct{ sort.IntSlice } // Len, Less, Swap

func (h *heapDeFins) Push(x any) {
	h.IntSlice = append(h.IntSlice, x.(int))
}

func (h *heapDeFins) Pop() any {
	n := len(h.IntSlice) - 1
	x := h.IntSlice[n]
	h.IntSlice = h.IntSlice[:n]
	return x
}

// heap com o fim de cada aula em andamento
func tatames(aulas [][2]int) int {
	a := slices.Clone(aulas)
	slices.SortFunc(a, func(x, y [2]int) int {
		return cmp.Compare(x[0], y[0])
	})
	fins := &heapDeFins{}
	for _, x := range a {
		if fins.Len() > 0 && fins.IntSlice[0] <= x[0] {
			heap.Pop(fins) // quem libera primeiro ja liberou
		}
		heap.Push(fins, x[1])
	}
	return fins.Len()
}

// sem heap: inicios e fins em slices ordenados
func minSalasDoisSlices(iv [][2]int) int {
	var inicios, fins []int
	for _, x := range iv {
		inicios = append(inicios, x[0])
		fins = append(fins, x[1])
	}
	slices.Sort(inicios)
	slices.Sort(fins)
	salas, j := 0, 0
	for _, s := range inicios {
		if s >= fins[j] {
			j++
		} else {
			salas++
		}
	}
	return salas
}

func main() {
	aulas := [][2]int{{0, 30}, {5, 10}, {15, 20}, {10, 15}}
	fmt.Println("tatames:", tatames(aulas))
	fmt.Println("encostando:", tatames([][2]int{{1, 5}, {5, 9}}))
	fmt.Println("dois slices:", minSalasDoisSlices(aulas))
}
```

```output
tatames: 2
encostando: 1
dois slices: 2
```

```notes
11 = "`container/heap` pede cinco métodos; no índice 0 fica o menor."
33 = "A sala que libera primeiro já liberou: reaproveite."
51 = "Não importa qual reunião terminou."
```

```typescript name=tatames.ts
// heap de minimo: JavaScript nao tem um pronto
function inserir(h: number[], v: number): void {
  let i = h.push(v) - 1;
  for (let pai = (i - 1) >> 1; i > 0 && h[pai] > v; pai = (i - 1) >> 1) {
    h[i] = h[pai];
    i = pai;
  }
  h[i] = v;
}

function tirarMenor(h: number[]): void {
  const v = h.pop()!;
  if (h.length === 0) return;
  let i = 0;
  for (let f = 1; f < h.length; f = 2 * i + 1) {
    if (f + 1 < h.length && h[f + 1] < h[f]) f++;
    if (h[f] >= v) break;
    h[i] = h[f];
    i = f;
  }
  h[i] = v;
}

type Aula = [inicio: number, fim: number];

function tatames(aulas: Aula[]): number {
  const fins: number[] = [];
  for (const [inicio, fim] of aulas.toSorted((a, b) => a[0] - b[0])) {
    if (fins.length > 0 && fins[0] <= inicio) tirarMenor(fins);
    inserir(fins, fim);
  }
  return fins.length;
}

// sem heap: inicios e fins em arrays ordenados
function doisArrays(aulas: Aula[]): number {
  const inicios = aulas.map((a) => a[0]).sort((a, b) => a - b);
  const fins = aulas.map((a) => a[1]).sort((a, b) => a - b);
  let salas = 0;
  let j = 0;
  for (const s of inicios) {
    if (s >= fins[j]) j++;
    else salas++;
  }
  return salas;
}

const aulas: Aula[] = [[0, 30], [5, 10], [15, 20], [10, 15]];
console.log("tatames:", tatames(aulas));
console.log("encostadas:", tatames([[1, 5], [5, 9]]));
console.log("dois arrays:", doisArrays(aulas));
```

```output
tatames: 2
encostadas: 1
dois arrays: 2
```

```notes
2 = "Sobe o novo valor até o pai não ser maior: o índice 0 fica com o menor."
29 = "A sala que vaga primeiro já vagou: reaproveita."
42 = "Não importa qual reunião terminou em fins[j], só que alguma terminou."
```

```kotlin name=tatames.kt
import java.util.PriorityQueue

// heap com o fim de cada aula em curso
fun tatames(aulas: List<Pair<Int, Int>>): Int {
    val fins = PriorityQueue<Int>()
    for ((ini, fim) in aulas.sortedBy { it.first }) {
        if (fins.isNotEmpty() && fins.peek() <= ini)
            fins.poll() // o que vaga primeiro vagou
        fins.offer(fim)
    }
    return fins.size
}

// sem heap: inícios e fins em listas ordenadas
fun minRoomsDoisArrays(iv: List<Pair<Int, Int>>): Int {
    val inicios = iv.map { it.first }.sorted()
    val finais = iv.map { it.second }.sorted()
    var salas = 0
    var j = 0
    for (s in inicios) {
        if (s >= finais[j]) j++ else salas++
    }
    return salas
}

fun main() {
    val aulas = listOf(0 to 30, 5 to 10, 15 to 20, 10 to 15)
    println("tatames: ${tatames(aulas)}")
    println("encostadas: ${tatames(listOf(1 to 5, 5 to 9))}")
    println("dois arrays: ${minRoomsDoisArrays(aulas)}")
}
```

```output
tatames: 2
encostadas: 1
dois arrays: 2
```

```notes
8 = "A sala que vaga primeiro já vagou: reaproveita."
21 = "Não importa qual reunião terminou em finais[j], só que alguma terminou."
```

```ruby name=tatames.rb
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

# heap com o fim de cada aula em curso
def tatames(aulas)
  fins = HeapMinimo.new { it }
  aulas.sort_by(&:first).each do |de, ate|
    fins.pop if fins.size.positive? && fins.peek <= de
    fins.push(ate)
  end
  fins.size
end

# sem heap: inícios e fins em arrays ordenados
def dois_arrays(aulas)
  inicios, fins = aulas.transpose.map(&:sort)
  salas = j = 0
  inicios.each do |s|
    s >= fins[j] ? j += 1 : salas += 1
  end
  salas
end

aulas = [[0, 30], [5, 10], [15, 20], [10, 15]]
puts "tatames: #{tatames(aulas)}"
puts "encostadas: #{tatames([[1, 5], [5, 9]])}"
puts "dois arrays: #{dois_arrays(aulas)}"
```

```output
tatames: 2
encostadas: 1
dois arrays: 2
```

```notes
57 = "O tatame que libera primeiro já liberou: reaproveite."
68 = "Não importa qual aula terminou em fins[j], só que uma terminou."
```

```csharp name=Tatames.cs
int[][] aulas = [[0, 30], [5, 10], [15, 20],
    [10, 15]];
Console.WriteLine($"tatames: {Tatames(aulas)}");
int[][] encostadas = [[1, 5], [5, 9]];
Console.WriteLine($"encostadas: {Tatames(encostadas)}");
Console.WriteLine($"dois arrays: {MinRoomsDoisArrays(aulas)}");

// heap com o fim de cada aula em curso
static int Tatames(int[][] aulas)
{
    int[][] a = [.. aulas];
    Array.Sort(a, (x, y) => x[0].CompareTo(y[0]));
    var fins = new PriorityQueue<int, int>();
    foreach (var x in a)
    {
        if (fins.Count > 0 && fins.Peek() <= x[0])
            fins.Dequeue();
        fins.Enqueue(x[1], x[1]);
    }
    return fins.Count;
}

// sem heap: inícios e fins em arrays ordenados
static int MinRoomsDoisArrays(int[][] iv)
{
    int[] ini = [.. iv.Select(x => x[0])];
    int[] fim = [.. iv.Select(x => x[1])];
    Array.Sort(ini);
    Array.Sort(fim);
    int salas = 0, j = 0;
    foreach (var s in ini)
    {
        if (s >= fim[j]) j++;
        else salas++;
    }
    return salas;
}
```

```output
tatames: 2
encostadas: 1
dois arrays: 2
```

```notes
17 = "A sala que vaga primeiro já vagou: reaproveite."
33 = "Não importa qual aula acabou em fim[j], só que uma acabou."
```

## incidente-reserva.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- Circular: 2n voltas com i % n, e só a 1ª empilha. Com <= no while, um igual também responde.
- Em fluxo, cada item da pilha leva (preço, span). Para devolver qual sala, dois heaps.
- Reservas o dia todo: um mapa ordenado por sala (no Java, TreeMap). Só o banco impede a corrida.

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

```rust name=span.rs
fn proximo_maior_circular(nums: &[i32]) -> Vec<i32> {
    let n = nums.len();
    let mut resposta = vec![-1; n];
    let mut pilha: Vec<usize> = Vec::new();
    for i in 0..2 * n {
        let v = nums[i % n];
        while let Some(&topo) = pilha.last()
            && nums[topo] < v
        {
            pilha.pop();
            resposta[topo] = v;
        }
        if i < n {
            pilha.push(i);
        }
    }
    resposta
}

struct Vao {
    pilha: Vec<(i32, i32)>, // (preco, vao)
}

impl Vao {
    fn proximo(&mut self, preco: i32) -> i32 {
        let mut vao = 1;
        while let Some(&(p, s)) = self.pilha.last()
            && p <= preco
        {
            vao += s;
            self.pilha.pop();
        }
        self.pilha.push((preco, vao));
        vao
    }
}

fn main() {
    let mut v = Vao { pilha: Vec::new() };
    let mut linha = String::from("vaos:");
    for p in [100, 80, 60, 70, 60, 75, 85] {
        linha += &format!(" {}", v.proximo(p));
    }
    println!("{linha}");
    println!("circular: {:?}", proximo_maior_circular(&[1, 2, 1]));
}
```

```output
vaos: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
13 = "Só a 1ª volta empilha: cada índice ainda entra uma vez."
28 = "Aqui <= é de propósito: o vão conta os dias menores OU IGUAIS."
30 = "Os dias que ele cobria também ficam cobertos pelo novo."
```

```python name=span.py
def proximo_maior_circular(nums):
    n = len(nums)
    resp = [-1] * n
    pilha = []
    for i in range(2 * n):
        v = nums[i % n]
        while pilha and nums[pilha[-1]] < v:
            resp[pilha.pop()] = v
        if i < n:
            pilha.append(i)
    return resp


class Vao:
    def __init__(self):
        self.pilha = []  # (preço, vão)

    def proximo(self, preco):
        vao = 1
        while self.pilha and self.pilha[-1][0] <= preco:
            vao += self.pilha.pop()[1]
        self.pilha.append((preco, vao))
        return vao


v = Vao()
print("vãos:", *[v.proximo(p) for p in [100, 80, 60, 70, 60, 75, 85]])
print("circular:", proximo_maior_circular([1, 2, 1]))
```

```output
vãos: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
9 = "Só a 1ª volta empilha: cada índice continua entrando uma vez."
20 = "Aqui é <= de propósito: o span conta dias menores OU IGUAIS."
21 = "Os dias que ele cobria também são cobertos pelo novo."
```

```go name=span.go
package main

import "fmt"

func proximoMaiorCircular(nums []int) []int {
	n := len(nums)
	resposta := make([]int, n)
	for i := range resposta {
		resposta[i] = -1
	}
	var pilha []int
	for i := range 2 * n {
		v := nums[i%n]
		for len(pilha) > 0 && nums[pilha[len(pilha)-1]] < v {
			resposta[pilha[len(pilha)-1]] = v
			pilha = pilha[:len(pilha)-1]
		}
		if i < n {
			pilha = append(pilha, i)
		}
	}
	return resposta
}

type dia struct{ preco, vao int }

type Vao struct{ pilha []dia }

func (s *Vao) Proximo(preco int) int {
	vao := 1
	for len(s.pilha) > 0 && s.pilha[len(s.pilha)-1].preco <= preco {
		vao += s.pilha[len(s.pilha)-1].vao
		s.pilha = s.pilha[:len(s.pilha)-1]
	}
	s.pilha = append(s.pilha, dia{preco, vao})
	return vao
}

func main() {
	var s Vao
	fmt.Print("vaos:")
	for _, p := range []int{100, 80, 60, 70, 60, 75, 85} {
		fmt.Print(" ", s.Proximo(p))
	}
	fmt.Println()
	fmt.Println("circular:", proximoMaiorCircular([]int{1, 2, 1}))
}
```

```output
vaos: 1 1 1 2 1 4 6
circular: [2 -1 2]
```

```notes
18 = "Só a 1ª volta empilha: cada índice ainda entra uma vez."
31 = "Aqui <= é de propósito: o vão conta os dias menores OU IGUAIS."
32 = "Os dias que ele cobria também ficam cobertos pelo novo."
```

```typescript name=span.ts
function proximoMaiorCircular(nums: number[]): number[] {
  const n = nums.length;
  const resp = new Array<number>(n).fill(-1);
  const pilha: number[] = [];
  for (let i = 0; i < 2 * n; i++) {
    const v = nums[i % n];
    while (pilha.length > 0 && nums[pilha[pilha.length - 1]] < v) {
      resp[pilha.pop()!] = v;
    }
    if (i < n) pilha.push(i);
  }
  return resp;
}

class Span {
  #pilha: { preco: number; dias: number }[] = [];

  proximo(preco: number): number {
    let dias = 1;
    while (this.#pilha.length > 0 && this.#pilha.at(-1)!.preco <= preco) {
      dias += this.#pilha.pop()!.dias;
    }
    this.#pilha.push({ preco, dias });
    return dias;
  }
}

const s = new Span();
const precos = [100, 80, 60, 70, 60, 75, 85];
console.log("spans:", precos.map((p) => s.proximo(p)).join(" "));
console.log("circular:", proximoMaiorCircular([1, 2, 1]));
```

```output
spans: 1 1 1 2 1 4 6
circular: [ 2, -1, 2 ]
```

```notes
10 = "Só a 1ª volta empilha: cada índice continua entrando uma vez."
16 = "`#` é privado de verdade, em execução; o tipo do item é apagado."
20 = "Aqui é <= de propósito: o span conta dias menores OU IGUAIS."
21 = "Os dias que ele cobria também são cobertos pelo novo."
```

```kotlin name=span.kt
fun nextGreaterCircular(nums: IntArray): IntArray {
    val n = nums.size
    val resp = IntArray(n) { -1 }
    val pilha = ArrayDeque<Int>()
    for (i in 0 until 2 * n) {
        val v = nums[i % n]
        while (pilha.isNotEmpty() && nums[pilha.last()] < v)
            resp[pilha.removeLast()] = v
        if (i < n) pilha.addLast(i)
    }
    return resp
}

class StockSpanner {
    // preço com span
    private val pilha = ArrayDeque<Pair<Int, Int>>()

    fun next(preco: Int): Int {
        var span = 1
        while (pilha.isNotEmpty() &&
            pilha.last().first <= preco)
            span += pilha.removeLast().second
        pilha.addLast(preco to span)
        return span
    }
}

fun main() {
    val s = StockSpanner()
    val spans = listOf(100, 80, 60, 70, 60, 75, 85)
        .map { s.next(it) }
    println("spans: ${spans.joinToString(" ")}")
    val volta = nextGreaterCircular(intArrayOf(1, 2, 1))
    println("circular: ${volta.contentToString()}")
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
9 = "Só a 1ª volta empilha: cada índice continua entrando uma vez."
21 = "Aqui é <= de propósito: o span conta dias menores OU IGUAIS."
22 = "Os dias que ele cobria também são cobertos pelo novo."
```

```ruby name=span.rb
def proximo_maior_circular(nums)
  n = nums.size
  resp = Array.new(n, -1)
  pilha = []
  (2 * n).times do |i|
    v = nums[i % n]
    resp[pilha.pop] = v while pilha.any? && nums[pilha.last] < v
    pilha << i if i < n
  end
  resp
end

class CalculaSpan
  def initialize
    @pilha = [] # pares [preço, span]
  end

  def proximo_span(preco)
    span = 1
    span += @pilha.pop[1] while @pilha.any? && @pilha.last[0] <= preco
    @pilha << [preco, span]
    span
  end
end

calculo = CalculaSpan.new
spans = [100, 80, 60, 70, 60, 75, 85].map { calculo.proximo_span(it) }
puts "spans: #{spans.join(" ")}"
puts "circular: #{proximo_maior_circular([1, 2, 1])}"
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
8 = "Só a 1ª volta empilha: cada índice continua entrando uma vez."
20 = "<= de propósito: o span conta dias menores OU IGUAIS. Os dias que a entrada retirada cobria também são cobertos pela nova."
```

```csharp name=Span.cs
var s = new StockSpanner();
int[] precos = [100, 80, 60, 70, 60, 75, 85];
var spans = precos.Select(s.Next).ToArray();
Console.WriteLine("spans: " + string.Join(" ", spans));
Console.WriteLine("circular: ["
    + string.Join(", ", NextGreaterCircular([1, 2, 1])) + "]");

static int[] NextGreaterCircular(int[] nums)
{
    var n = nums.Length;
    var resp = new int[n];
    Array.Fill(resp, -1);
    var pilha = new Stack<int>();
    for (var i = 0; i < 2 * n; i++)
    {
        var v = nums[i % n];
        while (pilha.TryPeek(out var j) && nums[j] < v)
            resp[pilha.Pop()] = v;
        if (i < n) pilha.Push(i);
    }
    return resp;
}

class StockSpanner
{
    private readonly Stack<(int Price, int Span)> pilha = new();

    public int Next(int preco)
    {
        var span = 1;
        while (pilha.TryPeek(out var topo)
            && topo.Price <= preco)
            span += pilha.Pop().Span;
        pilha.Push((preco, span));
        return span;
    }
}
```

```output
spans: 1 1 1 2 1 4 6
circular: [2, -1, 2]
```

```notes
19 = "Só a 1ª passada empilha: cada índice continua entrando uma vez."
32 = "Aqui o <= é de propósito: o span conta dias menores OU IGUAIS."
33 = "Os dias que ele cobria também são cobertos pelo novo."
```

## ideia.md

```md
# O que vem depois do problema base
- **Circular:** `i` de 0 a 2n - 1 com `i % n`. Só a 1ª volta empilha; a 2ª só desempilha quem achou um maior no começo do array.
- **< ou <=:** a única linha que decide os repetidos.
- **Fluxo:** a pilha guarda (preço, span). Quem sai soma o span ao novo.
- **Qual sala:** dois heaps, livres por número e ocupadas por (fim, número).
- **Reservas:** por sala, em ordem de início; vizinhos achados em O(log n).
```

```panel
kind = "table"
title = "Ele pergunta / Você responde em uma frase"
header = ["Ele pergunta", "Você responde"]
rows = [
  ["Dá para fazer sem heap?", "Inícios e fins em dois arrays ordenados e dois ponteiros."],
  ["Qual sala cada reunião recebe?", "Dois heaps: livres por número, ocupadas por (fim, número)."],
  ["E num sistema de reservas?", "Em cada sala, olhe os vizinhos em ordem de início; a regra fica no banco."],
  ["E o merge em fluxo?", "Blocos em ordem de início (no Java, um TreeMap); junte só os vizinhos afetados."],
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

```rust name=agenda.rs
use std::collections::BTreeMap;

// uma sala: inicio -> fim, em minutos
fn reservar(sala: &mut BTreeMap<i32, i32>, i: i32, f: i32) -> bool {
    if let Some((_, &fim)) = sala.range(..=i).next_back()
        && fim > i
    {
        return false;
    }
    if let Some((&inicio, _)) = sala.range(i..).next()
        && inicio < f
    {
        return false;
    }
    sala.insert(i, f);
    true
}

fn hm(m: i32) -> String {
    if m % 60 == 0 {
        format!("{}", m / 60)
    } else {
        format!("{}:{}", m / 60, m % 60)
    }
}

fn main() {
    let mut sala = BTreeMap::new();
    for [i, f] in [[600, 660], [630, 690], [660, 720]] {
        let palavra = if reservar(&mut sala, i, f) { "reservado" } else { "conflito" };
        println!("{palavra} {}-{}", hm(i), hm(f));
    }
}
```

```output
reservado 10-11
conflito 10:30-11:30
reservado 11-12
```

```python name=agenda.py
from bisect import bisect_left


# uma sala: lista de (início, fim) em minutos, em ordem de início
def reservar(sala, i, f):
    pos = bisect_left(sala, (i,))  # primeira reserva que começa em i ou depois
    if pos > 0 and sala[pos - 1][1] > i:
        return False
    if pos < len(sala) and sala[pos][0] < f:
        return False
    sala.insert(pos, (i, f))
    return True


def hm(m):
    h, resto = divmod(m, 60)
    return f"{h}:{resto}" if resto else f"{h}"


sala = []
for i, f in [(600, 660), (630, 690), (660, 720)]:
    palavra = "reservou" if reservar(sala, i, f) else "conflito"
    print(f"{palavra} {hm(i)}-{hm(f)}")
```

```output
reservou 10-11
conflito 10:30-11:30
reservou 11-12
```

```notes
6 = "O `bisect_left` acha onde o novo início entra, por busca binária. Só os dois vizinhos podem colidir."
```

```go name=agenda.go
package main

import (
	"cmp"
	"fmt"
	"slices"
)

type reserva struct{ inicio, fim int } // minutos

// uma sala: reservas em ordem de inicio
func reservar(sala []reserva, inicio, fim int) ([]reserva, bool) {
	i, _ := slices.BinarySearchFunc(sala, inicio,
		func(b reserva, t int) int { return cmp.Compare(b.inicio, t) })
	if i > 0 && sala[i-1].fim > inicio {
		return sala, false
	}
	if i < len(sala) && sala[i].inicio < fim {
		return sala, false
	}
	return slices.Insert(sala, i, reserva{inicio, fim}), true
}

func hm(m int) string {
	if m%60 == 0 {
		return fmt.Sprint(m / 60)
	}
	return fmt.Sprintf("%d:%d", m/60, m%60)
}

func main() {
	var sala []reserva
	for _, p := range [][2]int{{600, 660}, {630, 690}, {660, 720}} {
		var ok bool
		sala, ok = reservar(sala, p[0], p[1])
		palavra := "conflito"
		if ok {
			palavra = "reservado"
		}
		fmt.Printf("%s %s-%s\n", palavra, hm(p[0]), hm(p[1]))
	}
}
```

```output
reservado 10-11
conflito 10:30-11:30
reservado 11-12
```

```notes
13 = "`slices.BinarySearchFunc` acha onde o novo início entra. Só os dois vizinhos podem colidir."
```

```typescript name=agenda.ts
type Reserva = [inicio: number, fim: number]; // em minutos

// uma sala: as reservas ficam em ordem de inicio
function reservar(sala: Reserva[], i: number, f: number): boolean {
  let a = 0;
  let b = sala.length;
  while (a < b) {
    const meio = (a + b) >> 1;
    if (sala[meio][0] < i) a = meio + 1;
    else b = meio;
  }
  if (a > 0 && sala[a - 1][1] > i) return false;
  if (a < sala.length && sala[a][0] < f) return false;
  sala.splice(a, 0, [i, f]);
  return true;
}

function hm(m: number): string {
  const h = Math.floor(m / 60);
  return m % 60 === 0 ? `${h}` : `${h}:${m % 60}`;
}

const sala: Reserva[] = [];
for (const [i, f] of [[600, 660], [630, 690], [660, 720]]) {
  const palavra = reservar(sala, i, f) ? "reservou" : "conflito";
  console.log(`${palavra} ${hm(i)}-${hm(f)}`);
}
```

```output
reservou 10-11
conflito 10:30-11:30
reservou 11-12
```

```notes
7 = "Busca binária: acha a primeira reserva que começa em i ou depois. Só os dois vizinhos podem colidir."
14 = "A busca é O(log n), mas o `splice` desloca o que vem depois: O(n)."
```

```kotlin name=agenda.kt
import java.util.TreeMap

// uma sala: início -> fim, em minutos
fun reservar(sala: TreeMap<Int, Int>, s: Int, e: Int): Boolean {
    val antes = sala.floorEntry(s)
    if (antes != null && antes.value > s) return false
    val depois = sala.ceilingEntry(s)
    if (depois != null && depois.key < e) return false
    sala[s] = e
    return true
}

fun hm(m: Int): String =
    if (m % 60 == 0) "${m / 60}" else "${m / 60}:${m % 60}"

fun main() {
    val sala = TreeMap<Int, Int>()
    for ((s, e) in listOf(
        600 to 660, 630 to 690, 660 to 720,
    )) {
        val palavra =
            if (reservar(sala, s, e)) "reservou" else "conflito"
        println("$palavra ${hm(s)}-${hm(e)}")
    }
}
```

```output
reservou 10-11
conflito 10:30-11:30
reservou 11-12
```

```notes
5 = "floorEntry e ceilingEntry dão os dois vizinhos do novo início. Só eles podem colidir."
```

```ruby name=agenda.rb
# uma sala: pares [início, fim] em ordem de início, em minutos
def reservar?(sala, inicio, fim)
  i = sala.bsearch_index { |ini, _| ini >= inicio } || sala.size
  return false if i.positive? && sala[i - 1][1] > inicio
  return false if i < sala.size && sala[i][0] < fim

  sala.insert(i, [inicio, fim])
  true
end

def hora(minutos)
  h, resto = minutos.divmod(60)
  resto.zero? ? h.to_s : "#{h}:#{resto}"
end

sala = []
[[600, 660], [630, 690], [660, 720]].each do |de, ate|
  palavra = reservar?(sala, de, ate) ? "reservou" : "conflito"
  puts "#{palavra} #{hora(de)}-#{hora(ate)}"
end
```

```output
reservou 10-11
conflito 10:30-11:30
reservou 11-12
```

```notes
3 = "Busca binária pela primeira reserva que começa em inicio ou depois; só ela e a anterior podem conflitar."
7 = "Inserir no meio de um Array desloca o que vem depois: a busca é O(log n), a inserção O(n)."
```

```csharp name=Agenda.cs
var sala = new List<(int Ini, int Fim)>();
int[][] pedidos = [[600, 660], [630, 690], [660, 720]];
foreach (var p in pedidos)
{
    var ok = Reservar(sala, p[0], p[1]);
    Console.WriteLine((ok ? "reservou " : "conflito ")
        + $"{Hm(p[0])}-{Hm(p[1])}");
}

static string Hm(int m) =>
    m % 60 == 0 ? $"{m / 60}" : $"{m / 60}:{m % 60}";

// uma sala: (início, fim) em minutos, ordenados
static bool Reservar(
    List<(int Ini, int Fim)> sala, int s, int e)
{
    var i = sala.BinarySearch((s, e));
    if (i < 0) i = ~i;
    if (i > 0 && sala[i - 1].Fim > s) return false;
    if (i < sala.Count && sala[i].Ini < e)
        return false;
    sala.Insert(i, (s, e));
    return true;
}
```

```output
reservou 10-11
conflito 10:30-11:30
reservou 11-12
```

```notes
17 = "Busca binária na lista ordenada. Se não achar, devolve o complemento (~) da posição de inserção."
19 = "Só os dois vizinhos podem colidir."
22 = "Achar é O(log n), mas List.Insert desloca os itens seguintes: O(n)."
```

```panel
kind = "text"
title = "A regra no banco, em SQL (Structured Query Language, Linguagem de Consulta Estruturada)"
caption = "Uma busca ordenada acha o conflito em O(log n); só o banco o impede com dois pods ao mesmo tempo. O GiST (Generalized Search Tree, Árvore de Busca Generalizada) é o índice que entende sobreposição."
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
