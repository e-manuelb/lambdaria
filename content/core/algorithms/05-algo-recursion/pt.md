+++
title = "Recursão e a pilha de chamada"
npc = "Mago Eco"
hello = [
  "Eco... eco... Nesta escada em espiral, cada degrau chama o de baixo.",
  "Mas todo eco termina em algum lugar. Quem esquece isso, a torre derruba.",
]
after = "Lembre: diga quando parar e chegue mais perto a cada chamada. O resto é eco."

[techniques.base-case]
name = "Caso-base e problema menor"
desc = "Toda recursão precisa de quando parar e de uma chamada que chega mais perto disso."

[techniques.explicit-stack]
name = "Pilha explícita no heap"
desc = "Recursão funda demais vira loop com uma pilha sua, que mora no heap (em Java, ArrayDeque)."

[techniques.memoized-fib]
name = "Anotar as respostas"
desc = "Fibonacci simples refaz contas, cerca de 1,6ⁿ chamadas; anotar cada fib(k) deixa O(n)."
+++

# Quando parar e o que encolhe

- Toda recursão tem caso-base, que responde direto, e caso recursivo, que chama a si mesma com uma entrada menor. Se a entrada não encolhe, nunca chega ao caso-base.
- Cada chamada empilha um frame na pilha da thread: parâmetros, variáveis locais e endereço de retorno. Só o topo trabalha; os de baixo esperam pausados.
- Quando o topo retorna, o frame dele sai e quem chamou continua da linha onde parou. Por isso as respostas descem a pilha.

## ideia.md

```md
# Uma versão menor do mesmo problema
- **Caso-base**: a entrada é tão simples que a resposta sai direto, sem chamar ninguém.
- **Caso recursivo**: a função chama a si mesma com uma entrada **menor**, mais perto do caso-base.
- Cada chamada ganha um **frame** na pilha da thread: parâmetros, variáveis locais e endereço de retorno.
- **Só o topo trabalha.** Os frames de baixo esperam, pausados.
```

```notes
4 = "O endereço de retorno é a linha exata de quem chamou onde a execução continua."
```

```panel
kind = "flow"
title = "fat(3) na pilha"
caption = "A ida empilha, a volta multiplica."
steps = [
  "push fat(3)",
  "push fat(2)",
  "push fat(1)",
  "pop fat(1) = 1",
  "pop fat(2) = 2 × 1",
  "pop fat(3) = 3 × 2 = 6",
]
```

## Pilha.java

```java
public class Pilha {
    static int fat(int x, String recuo) {
        System.out.println(recuo + "push fat("
            + x + ")");
        int r = (x == 1) ? 1
            : x * fat(x - 1, recuo + "  ");
        System.out.println(recuo + "pop  fat(" + x
            + ") = " + r);
        return r;
    }

    public static void main(String[] args) {
        fat(3, "");
    }
}
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
5 = "Caso-base: responde sem chamar ninguém."
6 = "fat(3) pausa aqui: o `x *` só roda quando fat(2) voltar."
```

```rust name=pilha.rs
fn fat(x: u32, recuo: &str) -> u32 {
    println!("{recuo}push fat({x})");
    let r = if x == 1 {
        1
    } else {
        x * fat(x - 1, &format!("{recuo}  "))
    };
    println!("{recuo}pop  fat({x}) = {r}");
    r
}

fn main() {
    fat(3, "");
}
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
4 = "Caso-base: responde sem chamar ninguém."
6 = "fat(3) pausa aqui: o `x *` só roda quando fat(2) voltar."
```

```python name=pilha.py
def fat(x, recuo):
    print(f"{recuo}push fat({x})")
    r = 1 if x == 1 else x * fat(x - 1, recuo + "  ")
    print(f"{recuo}pop  fat({x}) = {r}")
    return r


fat(3, "")
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
3 = "Caso-base e recursão na mesma linha: fat(3) pausa aqui, e o `x *` só roda quando fat(2) retorna."
```

```go name=pilha.go
package main

import "fmt"

func fat(x int, recuo string) int {
	fmt.Printf("%spush fat(%d)\n", recuo, x)
	r := 1
	if x > 1 {
		r = x * fat(x-1, recuo+"  ")
	}
	fmt.Printf("%spop  fat(%d) = %d\n", recuo, x, r)
	return r
}

func main() {
	fat(3, "")
}
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
8 = "Caso-base: em 1 o `if` é pulado e ninguém mais é chamado."
9 = "fat(3) pausa aqui: o `x *` só roda quando fat(2) voltar."
```

```typescript name=pilha.ts
function fat(x: number, recuo: string): number {
  console.log(`${recuo}push fat(${x})`);
  const r = x === 1
    ? 1
    : x * fat(x - 1, `${recuo}  `);
  console.log(`${recuo}pop  fat(${x}) = ${r}`);
  return r;
}

fat(3, "");
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
4 = "Caso-base: responde sem chamar ninguém."
5 = "fat(3) pausa aqui: o `x *` só roda quando fat(2) voltar."
```

```kotlin name=pilha.kt
fun fat(x: Int, recuo: String): Int {
    println("${recuo}push fat($x)")
    val r = if (x == 1) 1
    else x * fat(x - 1, "$recuo  ")
    println("${recuo}pop  fat($x) = $r")
    return r
}

fun main() {
    fat(3, "")
}
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
3 = "Caso-base: responde sem chamar ninguém."
4 = "fat(3) pausa aqui: o `x *` só roda quando fat(2) voltar."
```

```php name=pilha.php
<?php

declare(strict_types=1);

function fat(int $x, string $recuo): int
{
    echo "{$recuo}push fat($x)\n";
    $r = $x === 1 ? 1
        : $x * fat($x - 1, "$recuo  ");
    echo "{$recuo}pop  fat($x) = $r\n";
    return $r;
}

fat(3, "");
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
8 = "Caso-base: responde sem chamar ninguém."
9 = "fat(3) pausa aqui: o `$x *` só roda quando fat(2) voltar."
```

```cpp name=pilha.cpp
#include <print>
#include <string>

int fat(int x, const std::string& recuo) {
    std::println("{}push fat({})", recuo, x);
    int r = (x == 1) ? 1 : x * fat(x - 1, recuo + "  ");
    std::println("{}pop  fat({}) = {}", recuo, x, r);
    return r;
}

int main() { fat(3, ""); }
```

```output
push fat(3)
  push fat(2)
    push fat(1)
    pop  fat(1) = 1
  pop  fat(2) = 2
pop  fat(3) = 6
```

```notes
5 = "Imprime na entrada e na saída de cada chamada."
6 = "`x == 1` é o caso-base: a única chamada que não chama de novo."
```

## armadilha.java

{{quiz:c1-trap-1}}

# A pilha tem fundo

- A pilha de cada thread tem tamanho fixo (-Xss, em geral 1 MB). Frames demais dão StackOverflowError, um Error, não uma Exception.
- O Java não elimina chamada de cauda. Recursão só com profundidade pequena e limitada; lista longa ou árvore degenerada pede loop.
- Recursão é uma pilha que a JVM cuida. Com ArrayDeque, eu cuido dela, no heap, muito maior.
- Trace com o mesmo ciclo é recursão sem caso-base. No Spring: Jackson serializando entidade bidirecional; devolva DTO.

## ideia.md

```md
# A pilha tem fundo
- Cada thread tem a sua pilha, de tamanho fixo: `-Xss`, em geral 1 MB no Linux 64 bits.
- Encheu: **StackOverflowError**. É um `Error`, não uma `Exception`.
- Um loop infinito não enche a pilha: usa sempre o mesmo frame.
- A JVM (Java Virtual Machine, Máquina Virtual Java) não elimina chamada de cauda: cada nível é um frame.
- O **stack trace** é a pilha impressa, com o topo primeiro.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com `ArrayDeque`"],
  ["JSON (JavaScript Object Notation, Notação de Objetos JavaScript) aninhado de terceiro", "sem limite", "loop"],
]
```

## incidente-json.log

{{quiz:c2-incident-1}}

## SomaAninhada.java

```java
import java.util.*;

public class SomaAninhada {
    static long recursiva(List<?> lista) {
        long total = 0;
        for (Object e : lista) {
            if (e instanceof Integer n) total += n;
            else total += recursiva((List<?>) e);
        }
        return total;
    }

    static long explicita(List<?> raiz) {
        var pendentes = new ArrayDeque<Object>();
        pendentes.push(raiz);
        long total = 0;
        while (!pendentes.isEmpty()) {
            Object e = pendentes.pop();
            if (e instanceof Integer n) total += n;
            else ((List<?>) e)
                .forEach(pendentes::push);
        }
        return total;
    }

    public static void main(String[] args) {
        // [1, [1, [1, ...]]] com 100.000 níveis
        List<Object> raiz = new ArrayList<>();
        List<Object> atual = raiz;
        for (int i = 0; i < 100_000; i++) {
            var filha = new ArrayList<Object>();
            atual.add(1);
            atual.add(filha);
            atual = filha;
        }
        try {
            System.out.println("recursiva: "
                + recursiva(raiz));
        } catch (StackOverflowError e) {
            System.out.println(
                "recursiva: StackOverflowError");
        }
        System.out.println("pilha explícita: "
            + explicita(raiz));
    }
}
```

```output
recursiva: StackOverflowError
pilha explícita: 100000
```

```notes
18 = "O mesmo papel do pop da pilha de chamada, só que no heap."
27 = "Não imprima a lista: o toString do ArrayList também é recursivo."
39 = "Só para a demonstração: em produção não se captura Error."
```

# Uma pilha que aborta {track=rust}

- A pilha de cada thread tem tamanho fixo: 2 MiB com `std::thread::spawn`, ajustável com `Builder::stack_size`. Frames demais abortam o processo inteiro com `stack overflow`: não é panic, e o `catch_unwind` não pega.
- O Rust não promete eliminar chamada de cauda: um build de debug guarda todos os frames. Recursão só com profundidade pequena e limitada; senão, loop.
- Com um `Vec`, eu cuido da pilha, no heap, muito maior. Soltar uma cadeia longa de `Box` também é recursivo.

## ideia.md

```md
# A pilha tem fundo
- Cada thread tem a sua pilha, de tamanho fixo: 2 MiB com `std::thread::spawn`.
- Encheu: o processo **aborta** com `stack overflow`. Não é panic: `catch_unwind` não vê.
- O Rust não promete eliminar chamada de cauda: cada nível pode ser um frame.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com um `Vec`"],
  ["dados aninhados de terceiro", "sem limite", "loop"],
]
```

## incidente-drop.log

{{quiz:c2-incident-2}}

## soma_aninhada.rs

```rust
enum Aninhado {
    Num(i64),
    Lista(Vec<Aninhado>),
}

fn recursiva(e: &Aninhado, fundo: usize) -> Option<i64> {
    if fundo > 1_000 {
        return None;
    }
    match e {
        Aninhado::Num(n) => Some(*n),
        Aninhado::Lista(itens) => itens.iter().map(|i| recursiva(i, fundo + 1)).sum(),
    }
}

fn explicita(raiz: Aninhado) -> i64 {
    let mut pendentes = vec![raiz];
    let mut total = 0;
    while let Some(e) = pendentes.pop() {
        match e {
            Aninhado::Num(n) => total += n,
            Aninhado::Lista(itens) => pendentes.extend(itens),
        }
    }
    total
}

fn main() {
    // [1, [1, [1, ...]]] com 100.000 niveis
    let mut raiz = Aninhado::Lista(vec![Aninhado::Num(1)]);
    for _ in 1..100_000 {
        raiz = Aninhado::Lista(vec![Aninhado::Num(1), raiz]);
    }
    match recursiva(&raiz, 0) {
        Some(total) => println!("recursiva: {total}"),
        None => println!("recursiva: fundo demais"),
    }
    println!("pilha explicita: {}", explicita(raiz));
}
```

```output
recursiva: fundo demais
pilha explicita: 100000
```

```notes
7 = "Sem limite, uma entrada funda aborta o processo: não há erro para capturar."
19 = "O mesmo papel do pop da pilha de chamada, só que no heap."
22 = "Os itens saem: não sobra nada fundo para soltar."
```

# A pilha tem limite {track=python}

- O CPython limita a profundidade da recursão: 1.000 chamadas abertas por padrão (`sys.getrecursionlimit()`). Passou disso, vem `RecursionError`, uma exceção comum: dá para capturar, e o processo segue.
- O CPython não elimina chamada de cauda. Use recursão só com profundidade pequena e limitada; lista longa ou árvore degenerada pedem loop.
- Com uma `list` como pilha, quem cuida dela sou eu, no heap, que é bem maior.

## ideia.md

```md
# A pilha tem limite
- O CPython conta as chamadas abertas. O teto padrão é **1.000**.
- Passou do teto: **RecursionError**, filha de `RuntimeError`. Os frames se desfazem e o programa pode continuar.
- `sys.setrecursionlimit(n)` muda o teto, para o interpretador todo.
- O CPython não elimina chamada de cauda: cada nível é um frame.
- O **traceback** é a pilha impressa, com a chamada mais antiga primeiro.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com uma `list`"],
  ["dados aninhados de terceiro", "sem limite", "loop"],
]
```

## incidente-respostas.log

{{quiz:c2-incident-3}}

## soma_aninhada.py

```python
import sys


def recursiva(item):
    total = 0
    for i in item:
        total += i if isinstance(i, int) else recursiva(i)
    return total


def explicita(raiz):
    pendentes, total = [raiz], 0
    while pendentes:
        item = pendentes.pop()
        if isinstance(item, int):
            total += item
        else:
            pendentes.extend(item)
    return total


# [1, [1, [1, ...]]] com 100.000 níveis
raiz = [1]
for _ in range(99_999):
    raiz = [1, raiz]
print(f"limite: {sys.getrecursionlimit()}")
try:
    print(f"recursiva: {recursiva(raiz)}")
except RecursionError as erro:
    print(f"recursiva: {type(erro).__name__}")
print(f"pilha explícita: {explicita(raiz)}")
```

```output
limite: 1000
recursiva: RecursionError
pilha explícita: 100000
```

```notes
7 = "Sem um caso que pare antes do teto, uma entrada funda vira `RecursionError`."
14 = "Mesmo papel do pop da pilha de chamada, só que no heap."
29 = "Só para a demo: capturar não conserta a recursão funda."
```

# Uma pilha que cresce {track=go}

- A pilha da goroutine cresce, mas só até um teto.
- Profundidade vinda de dados de fora pede limite, ou loop com slice.
- Trace repetindo um ciclo: recursão sem caso-base.

## ideia.md

```md
# A pilha tem teto
- Cada goroutine tem a sua pilha: começa com poucos KB e **cresce** quando precisa.
- O limite é **1 GB** por padrão em 64 bits (`debug.SetMaxStack` muda).
- Passou: **`fatal error: stack overflow`**. Não é panic: o `recover` não vê.
- O Go não elimina chamada de cauda: cada nível guarda um frame.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com um slice"],
  ["dados aninhados de terceiro", "sem limite", "loop ou limite"],
]
```

## incidente-categoria.log

{{quiz:c2-incident-4}}

## soma_aninhada.go

```go
package main

import (
	"fmt"
	"runtime/debug"
)

func recursiva(lista []any) int {
	total := 0
	for _, e := range lista {
		switch v := e.(type) {
		case int:
			total += v
		case []any:
			total += recursiva(v)
		}
	}
	return total
}

func explicita(raiz []any) int {
	pendentes := []any{raiz}
	total := 0
	for len(pendentes) > 0 {
		e := pendentes[len(pendentes)-1]
		pendentes = pendentes[:len(pendentes)-1]
		switch v := e.(type) {
		case int:
			total += v
		case []any:
			pendentes = append(pendentes, v...)
		}
	}
	return total
}

func main() {
	// SetMaxStack devolve o limite anterior: leio e ponho de volta
	limite := debug.SetMaxStack(1 << 30)
	debug.SetMaxStack(limite)
	fmt.Println("limite da pilha em bytes:", limite)

	// [1, [1, [1, ...]]] com 100.000 niveis
	raiz := []any{1}
	for range 99_999 {
		raiz = []any{1, raiz}
	}
	fmt.Println("recursiva:", recursiva(raiz))
	fmt.Println("pilha explicita:", explicita(raiz))
}
```

```output
limite da pilha em bytes: 1000000000
recursiva: 100000
pilha explicita: 100000
```

```notes
15 = "100.000 níveis: a pilha da goroutine só cresce, e nada falha."
26 = "O mesmo papel do pop da pilha de chamada, só que no heap."
39 = "1 GB, o padrão."
```

# A pilha acaba {track=js-ts}

- Frames demais lançam `RangeError`, que dá para capturar.
- Recursão só com profundidade pequena e limitada; senão, loop.
- Com um array como pilha, uso o heap, que é maior.

## ideia.md

```md
# A pilha acaba
- Cada thread JavaScript tem uma pilha, de tamanho limitado (`--stack-size`).
- Passou: **RangeError**. Frames maiores, menos níveis.
- O V8 não elimina chamada de cauda: cada nível é um frame.
- Uma função `async` roda na mesma pilha que qualquer outra até a primeira espera.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com um array"],
  ["dados aninhados de terceiro", "sem limite", "loop"],
]
```

## incidente-emails.log

{{quiz:c2-incident-5}}

## soma-aninhada.ts

```typescript
type Aninhado = number | Aninhado[];

function recursiva(item: Aninhado): number {
  if (typeof item === "number") return item;
  return item.reduce<number>((soma, filho) => soma + recursiva(filho), 0);
}

function explicita(raiz: Aninhado): number {
  const pendentes: Aninhado[] = [raiz];
  let total = 0;
  while (pendentes.length > 0) {
    const item = pendentes.pop()!;
    if (typeof item === "number") total += item;
    else for (const filho of item) pendentes.push(filho);
  }
  return total;
}

// [1, [1, [1, ...]]] com 100.000 niveis
let raiz: Aninhado = [1];
for (let i = 1; i < 100_000; i++) raiz = [1, raiz];

try {
  console.log("recursiva:", recursiva(raiz));
} catch (erro) {
  const { name, message } = erro as Error;
  console.log(`recursiva: ${name}: ${message}`);
}
console.log("pilha explicita:", explicita(raiz));
```

```output
recursiva: RangeError: Maximum call stack size exceeded
pilha explicita: 100000
```

```notes
5 = "Entrada funda acaba em `RangeError`."
12 = "O pop da pilha, no heap."
25 = "Só demonstração: capturar não conserta."
```

# Uma pilha com teto {track=kotlin}

- Kotlin na JVM usa a pilha da thread, de tamanho fixo (-Xss). Quadros demais dão StackOverflowError, um Error, não uma Exception.
- Uma função comum não vira loop, mesmo quando a chamada recursiva é a última coisa; isso pede `tailrec`. Uso recursão só com profundidade pequena e limitada; lista longa ou árvore degenerada pedem loop.
- Com `ArrayDeque`, eu mesmo cuido da pilha, no heap, que é bem maior.

## ideia.md

```md
# A pilha tem teto
- Cada thread da JVM tem sua pilha, de tamanho fixo: quem define é o `-Xss`.
- Encheu: **StackOverflowError**. É um `Error`, não uma `Exception`.
- Loop infinito não enche a pilha: ele usa sempre o mesmo quadro.
- Sem `tailrec`, cada chamada recursiva é um quadro novo.
- O **stack trace** é a pilha impressa, do topo para baixo.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com `ArrayDeque`"],
  ["JSON (JavaScript Object Notation) aninhado de terceiros", "sem limite", "loop"],
]
```

## incidente-cadastro.log

{{quiz:c2-incident-6}}

## soma_aninhada.kt

```kotlin
fun recursiva(lista: List<*>): Long {
    var total = 0L
    for (e in lista) {
        if (e is Int) total += e
        else total += recursiva(e as List<*>)
    }
    return total
}

fun explicita(raiz: List<*>): Long {
    val pendentes = ArrayDeque<Any?>()
    pendentes.addLast(raiz)
    var total = 0L
    while (pendentes.isNotEmpty()) {
        val e = pendentes.removeLast()
        if (e is Int) total += e
        else pendentes.addAll(e as List<*>)
    }
    return total
}

fun main() {
    // [1, [1, [1, ...]]] com 100.000 niveis
    val raiz = mutableListOf<Any>()
    var atual = raiz
    repeat(100_000) {
        val filho = mutableListOf<Any>()
        atual.add(1)
        atual.add(filho)
        atual = filho
    }
    try {
        println("recursiva: ${recursiva(raiz)}")
    } catch (e: StackOverflowError) {
        println("recursiva: StackOverflowError")
    }
    println("pilha explicita: ${explicita(raiz)}")
}
```

```output
recursiva: StackOverflowError
pilha explicita: 100000
```

```notes
15 = "O mesmo papel do pop da pilha de chamada, só que no heap."
24 = "Não imprima a lista: o toString dela também é recursivo."
34 = "Só para a demonstração: em produção não se captura Error."
```

# Uma pilha que vai até a memória acabar {track=php}

- Chamadas diretas de PHP para PHP não têm profundidade fixa: o teto é o `memory_limit`, e bater nele é fatal.
- Chamadas pelo motor (`__toString`, `array_map`) param no `zend.max_allowed_stack_size` (8.3): Error.
- Sem eliminação de cauda: recursão só com profundidade limitada; senão, loop com um array como pilha.

## ideia.md

```md
# O teto é a memória
- Cada chamada direta tira um quadro do `memory_limit`.
- Encheu: **Allowed memory size exhausted**. O `catch` não vê.
- Mesmo uma chamada na última posição abre um quadro novo.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com um array"],
  ["JSON (JavaScript Object Notation) aninhado de terceiros", "sem limite", "loop"],
]
```

## incidente-importacao.log

{{quiz:c2-incident-7}}

## soma_aninhada.php

```php
<?php

declare(strict_types=1);

/** @param array<mixed> $lista */
function recursiva(array $lista): int
{
    $total = 0;
    foreach ($lista as $e) {
        $total += is_int($e) ? $e : recursiva($e);
    }
    return $total;
}

/** @param array<mixed> $raiz */
function explicita(array $raiz): int
{
    $pendentes = [$raiz];
    $total = 0;
    while ($pendentes !== []) {
        $e = array_pop($pendentes);
        if (is_int($e)) {
            $total += $e;
        } else {
            array_push($pendentes, ...$e);
        }
    }
    return $total;
}

// [1, [1, [1, ...]]] com 100.000 niveis
$raiz = [1];
for ($i = 1; $i < 100_000; $i++) {
    $raiz = [1, $raiz];
}

echo "recursiva: ", recursiva($raiz), "\n";
echo "pilha explicita: ", explicita($raiz), "\n";
json_encode($raiz);
echo "json_encode: ", json_last_error_msg(), "\n";
```

```output
recursiva: 100000
pilha explicita: 100000
json_encode: Maximum stack depth exceeded
```

```notes
10 = "100.000 níveis cabem em 128 MB."
21 = "O pop da pilha de chamada, num array seu."
39 = "O `json_encode` para em 512 níveis por padrão."
```

# Uma pilha sem erro para capturar {track=c-cpp}

- A pilha de cada thread tem tamanho fixo: no Linux, a thread principal costuma ter 8 MiB (`ulimit -s`). Passou disso, na prática o processo morre com segmentation fault: não é uma exceção, e o `catch (...)` nunca vê.
- C++ não promete eliminar chamada de cauda: um build otimizado pode fazer, um build de debug mantém os frames. Recursão só com profundidade pequena e limitada; senão, um loop.
- Com um `std::vector`, eu mesmo cuido da pilha, no heap, muito maior. Destruir uma estrutura aninhada também é recursivo.

## ideia.md

```md
# A pilha tem fundo
- Cada thread tem a sua pilha, de tamanho fixo: em geral 8 MiB na thread principal do Linux.
- Encheu: **segmentation fault**. Não há exceção para capturar.
- C++ não promete eliminar chamada de cauda: cada nível pode ser um frame.
- No `gdb`, o `bt` imprime a pilha, com o topo primeiro.
```

```panel
kind = "table"
title = "Recursão ou loop?"
header = ["Entrada", "Profundidade", "Escolha"]
rows = [
  ["árvore balanceada", "log n", "recursão"],
  ["lista ou árvore degenerada", "n", "loop com `std::vector`"],
  ["dados aninhados de terceiros", "sem limite", "loop"],
]
```

## incidente-indexacao.log

{{quiz:c2-incident-8}}

## soma_aninhada.cpp

```cpp
#include <optional>
#include <print>
#include <utility>
#include <vector>

struct Aninhado {
    bool eh_lista = false;
    long long numero = 0;
    std::vector<Aninhado> itens{};
};

std::optional<long long> recursiva(const Aninhado& e, int nivel) {
    if (nivel > 1'000) {
        return std::nullopt;
    }
    if (!e.eh_lista) {
        return e.numero;
    }
    long long total = 0;
    for (const Aninhado& item : e.itens) {
        auto total_item = recursiva(item, nivel + 1);
        if (!total_item) {
            return std::nullopt;
        }
        total += *total_item;
    }
    return total;
}

long long pilha_explicita(Aninhado raiz) {
    std::vector<Aninhado> pendentes;
    pendentes.push_back(std::move(raiz));
    long long total = 0;
    while (!pendentes.empty()) {
        Aninhado e = std::move(pendentes.back());
        pendentes.pop_back();
        if (!e.eh_lista) {
            total += e.numero;
        }
        for (Aninhado& item : e.itens) {
            pendentes.push_back(std::move(item));
        }
    }
    return total;
}

int main() {
    // [1, [1, [1, ...]]] com 100.000 niveis
    Aninhado raiz{.eh_lista = true};
    raiz.itens.push_back({.numero = 1});
    for (int i = 1; i < 100'000; ++i) {
        Aninhado nivel{.eh_lista = true};
        nivel.itens.push_back({.numero = 1});
        nivel.itens.push_back(std::move(raiz));
        raiz = std::move(nivel);
    }
    if (auto total = recursiva(raiz, 0)) {
        std::println("recursiva: {}", *total);
    } else {
        std::println("recursiva: fundo demais");
    }
    std::println("pilha explicita: {}", pilha_explicita(std::move(raiz)));
}
```

```output
recursiva: fundo demais
pilha explicita: 100000
```

```notes
13 = "Um limite de profundidade responde \"fundo demais\" antes de a pilha acabar."
35 = "O mesmo papel do pop da pilha de chamadas, só que no heap."
41 = "Os itens saem movidos: não sobra nada fundo para destruir."
```

# Fibonacci: o custo é tempo, não pilha

- fib(n) = fib(n-1) + fib(n-2) chama duas vezes por chamada e refaz as mesmas contas: tempo exponencial, perto de O(2ⁿ).
- A pilha do Fibonacci nunca passa de n frames. O problema é o tempo, não a memória.
- Memoização cura sem sair da recursão: anoto cada fib(k) num array ou HashMap na 1ª vez e leio nas próximas. O tempo cai para O(n).

## ideia.md

```md
# Duas chamadas por chamada
- **fib(n) = fib(n-1) + fib(n-2)**, com fib(0) = 0 e fib(1) = 1.
- Cada chamada dispara mais duas, e ninguém anota nada.
- fib(5) calcula fib(3) duas vezes e fib(2) três vezes.
- **A pilha cresce até n; as chamadas explodem.**
```

```panel
kind = "bars"
title = "Chamadas para calcular fib(n)"
caption = "Cada 10 a mais multiplica a simples por ~123. A memoização soma 20."
items = [
  { label = "simples, n = 10", value = 177.0, color = "erro", text = "177" },
  { label = "simples, n = 20", value = 21891.0, color = "erro", text = "21.891" },
  { label = "simples, n = 30", value = 2692537.0, color = "erro", text = "2.692.537" },
  { label = "memo, n = 10", value = 19.0, color = "ok", text = "19" },
  { label = "memo, n = 20", value = 39.0, color = "ok", text = "39" },
  { label = "memo, n = 30", value = 59.0, color = "ok", text = "59" },
]
```

## Fibonacci.java

```java
import java.util.HashMap;

public class Fibonacci {
    static long chamadas = 0;

    static long fib(int n) {
        chamadas++;
        if (n < 2) return n;      // caso-base
        return fib(n - 1) + fib(n - 2);
    }

    static long fibComLoop(int n) {
        long a = 0, b = 1;
        for (int volta = 0; volta < n; volta++) {
            long proximo = a + b;
            a = b;
            b = proximo;
        }
        return a;
    }

    static HashMap<Integer, Long> caderno =
        new HashMap<>();

    static long fibMemo(int n) {
        chamadas++;
        if (n < 2) return n;
        if (caderno.containsKey(n)) {
            return caderno.get(n);
        }
        long resposta =
            fibMemo(n - 1) + fibMemo(n - 2);
        caderno.put(n, resposta);
        return resposta;
    }

    public static void main(String[] args) {
        System.out.println(
            " n | resposta | simples | memo | loop");
        for (int n : new int[] {10, 20, 30}) {
            chamadas = 0;
            long r = fib(n);
            long simples = chamadas;
            chamadas = 0;
            caderno.clear();
            fibMemo(n);
            System.out.printf(
                "%2d | %8d | %7d | %4d | %d%n",
                n, r, simples, chamadas, n);
        }
        System.out.println("fibComLoop(90) = "
            + fibComLoop(90));
    }
}
```

```output
 n | resposta | simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibComLoop(90) = 2880067194370816120
```

```notes
6 = "`long`: fib(47) já não cabe no int."
9 = "Duas chamadas: a árvore dobra a cada nível."
28 = "Já calculei? Só leio: cada fib(k) é calculado uma vez."
```

```rust name=fibonacci.rs
use std::collections::HashMap;

fn fib(n: u32, chamadas: &mut u64) -> u64 {
    *chamadas += 1;
    if n < 2 {
        return n as u64; // caso-base
    }
    fib(n - 1, chamadas) + fib(n - 2, chamadas)
}

fn fib_com_loop(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        (a, b) = (b, a + b);
    }
    a
}

fn fib_memo(n: u32, caderno: &mut HashMap<u32, u64>, chamadas: &mut u64) -> u64 {
    *chamadas += 1;
    if n < 2 {
        return n as u64;
    }
    if let Some(&conhecido) = caderno.get(&n) {
        return conhecido;
    }
    let resposta = fib_memo(n - 1, caderno, chamadas) + fib_memo(n - 2, caderno, chamadas);
    caderno.insert(n, resposta);
    resposta
}

fn main() {
    println!(" n | resposta | simples | memo | loop");
    for n in [10, 20, 30] {
        let mut simples = 0;
        let r = fib(n, &mut simples);
        let mut memo = 0;
        fib_memo(n, &mut HashMap::new(), &mut memo);
        println!("{n:2} | {r:8} | {simples:7} | {memo:4} | {n}");
    }
    println!("fib_com_loop(90) = {}", fib_com_loop(90));
}
```

```output
 n | resposta | simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fib_com_loop(90) = 2880067194370816120
```

```notes
3 = "`u64`: fib(48) já não cabe num u32."
8 = "Duas chamadas: a árvore dobra a cada nível."
24 = "Já calculei? Só leio: cada fib(k) é calculado uma vez."
```

```python name=fibonacci.py
def fib(n, chamadas):
    chamadas[0] += 1
    if n < 2:
        return n  # caso-base
    return fib(n - 1, chamadas) + fib(n - 2, chamadas)


def fib_com_loop(n):
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
    return a


def fib_memo(n, caderno, chamadas):
    chamadas[0] += 1
    if n < 2:
        return n
    if n in caderno:
        return caderno[n]
    resposta = fib_memo(n - 1, caderno, chamadas) + fib_memo(n - 2, caderno, chamadas)
    caderno[n] = resposta
    return resposta


print(" n | resposta | simples | memo | loop")
for n in (10, 20, 30):
    simples, memo = [0], [0]
    resultado = fib(n, simples)
    fib_memo(n, {}, memo)
    print(f"{n:2} | {resultado:8} | {simples[0]:7} | {memo[0]:4} | {n}")
print(f"fib_com_loop(90) = {fib_com_loop(90)}")
```

```output
 n | resposta | simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fib_com_loop(90) = 2880067194370816120
```

```notes
5 = "Duas chamadas: a árvore dobra a cada nível."
11 = "O `int` não tem teto: o resultado continua exato."
20 = "Já calculou? Só lê. Em código real, `functools.cache` mantém esse dicionário para você."
```

```go name=fibonacci.go
package main

import "fmt"

var chamadas int

func fib(n int) int {
	chamadas++
	if n < 2 {
		return n // caso-base
	}
	return fib(n-1) + fib(n-2)
}

func fibComLoop(n int) int {
	a, b := 0, 1
	for range n {
		a, b = b, a+b
	}
	return a
}

var caderno = map[int]int{}

func fibMemo(n int) int {
	chamadas++
	if n < 2 {
		return n
	}
	if conhecido, ok := caderno[n]; ok {
		return conhecido
	}
	resposta := fibMemo(n-1) + fibMemo(n-2)
	caderno[n] = resposta
	return resposta
}

func main() {
	fmt.Println(" n | resposta | simples | memo | loop")
	for _, n := range []int{10, 20, 30} {
		chamadas = 0
		r := fib(n)
		simples := chamadas
		chamadas = 0
		clear(caderno)
		fibMemo(n)
		fmt.Printf("%2d | %8d | %7d | %4d | %d\n", n, r, simples, chamadas, n)
	}
	fmt.Println("fibComLoop(90) =", fibComLoop(90))
}
```

```output
 n | resposta | simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibComLoop(90) = 2880067194370816120
```

```notes
7 = "`int` tem 64 bits aqui; em 32 bits, fib(47) não caberia."
12 = "Duas chamadas: a árvore dobra a cada nível."
30 = "Já calculei? Só leio: cada fib(k) é calculado uma vez."
```

```typescript name=fibonacci.ts
let chamadas = 0;

function fib(n: number): number {
  chamadas++;
  if (n < 2) return n; // caso-base
  return fib(n - 1) + fib(n - 2);
}

function fibComLoop(n: number): bigint {
  let [a, b] = [0n, 1n];
  for (let i = 0; i < n; i++) [a, b] = [b, a + b];
  return a;
}

function fibComMemo(n: number, caderno = new Map<number, number>()): number {
  chamadas++;
  if (n < 2) return n;
  const conhecido = caderno.get(n);
  if (conhecido !== undefined) return conhecido;
  const resposta = fibComMemo(n - 1, caderno) + fibComMemo(n - 2, caderno);
  caderno.set(n, resposta);
  return resposta;
}

console.log(" n |   resposta |  simples | memo | loop");
const coluna = (valor: number, largura: number) =>
  String(valor).padStart(largura);
for (const n of [10, 20, 30]) {
  chamadas = 0;
  const resultado = fib(n);
  const simples = chamadas;
  chamadas = 0;
  fibComMemo(n);
  console.log(
    [
      coluna(n, 2), coluna(resultado, 8),
      coluna(simples, 7), coluna(chamadas, 4), n,
    ].join(" | "),
  );
}
console.log(`fibComLoop(90) = ${fibComLoop(90)}`);
```

```output
 n |   resposta |  simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibComLoop(90) = 2880067194370816120
```

```notes
9 = "`bigint`: fib(90) já não cabe exato num `number`."
6 = "Duas chamadas: a árvore dobra a cada nível."
19 = "Já calculei? Só leio: cada fib(k) é calculado uma vez."
```

```kotlin name=fibonacci.kt
var chamadas = 0L

fun fib(n: Int): Long {
    chamadas++
    if (n < 2) return n.toLong() // caso-base
    return fib(n - 1) + fib(n - 2)
}

fun fibComLoop(n: Int): Long {
    var a = 0L
    var b = 1L
    repeat(n) {
        val proximo = a + b
        a = b
        b = proximo
    }
    return a
}

val caderno = HashMap<Int, Long>()

fun fibMemo(n: Int): Long {
    chamadas++
    if (n < 2) return n.toLong()
    caderno[n]?.let { return it }
    val resposta = fibMemo(n - 1) + fibMemo(n - 2)
    caderno[n] = resposta
    return resposta
}

fun main() {
    println(" n | resposta | simples | memo | loop")
    for (n in listOf(10, 20, 30)) {
        chamadas = 0
        val r = fib(n)
        val simples = chamadas
        chamadas = 0
        caderno.clear()
        fibMemo(n)
        println("%2d | %8d | %7d | %4d | %d".format(n, r, simples, chamadas, n))
    }
    println("fibComLoop(90) = ${fibComLoop(90)}")
}
```

```output
 n | resposta | simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibComLoop(90) = 2880067194370816120
```

```notes
3 = "`Long`: fib(47) já não cabe num `Int`."
6 = "Duas chamadas: a árvore dobra a cada nível."
25 = "Já calculou? O `?.let` devolve: cada fib(k) é calculado uma vez."
```

```php name=fibonacci.php
<?php

declare(strict_types=1);

function fib(int $n, int &$chamadas): int
{
    $chamadas++;
    if ($n < 2) {
        return $n; // caso-base
    }
    return fib($n - 1, $chamadas) + fib($n - 2, $chamadas);
}

function fibComLoop(int $n): int
{
    [$a, $b] = [0, 1];
    for ($i = 0; $i < $n; $i++) {
        [$a, $b] = [$b, $a + $b];
    }
    return $a;
}

/** @param array<int, int> $caderno */
function fibMemo(int $n, array &$caderno, int &$chamadas): int
{
    $chamadas++;
    if ($n < 2) {
        return $n;
    }
    if (isset($caderno[$n])) {
        return $caderno[$n];
    }
    $resposta = fibMemo($n - 1, $caderno, $chamadas)
        + fibMemo($n - 2, $caderno, $chamadas);
    $caderno[$n] = $resposta;
    return $resposta;
}

echo " n | resposta | simples | memo | loop\n";
foreach ([10, 20, 30] as $n) {
    $simples = 0;
    $resultado = fib($n, $simples);
    $memo = 0;
    $caderno = [];
    fibMemo($n, $caderno, $memo);
    printf("%2d | %8d | %7d | %4d | %d\n", $n, $resultado, $simples, $memo, $n);
}
echo "fibComLoop(90) = ", fibComLoop(90), "\n";
```

```output
 n | resposta | simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fibComLoop(90) = 2880067194370816120
```

```notes
5 = "`&$chamadas`: passado por referência, então toda chamada soma no mesmo contador."
11 = "Duas chamadas: a árvore dobra a cada nível."
18 = "O `int` tem 64 bits num PHP de 64 bits: depois de fib(92) a soma vira `float`."
30 = "Já calculei? Só leio: cada fib(k) é calculado uma vez."
```

```cpp name=fibonacci.cpp
#include <print>
#include <unordered_map>

long long chamadas = 0;

long long fib(int n) {
    ++chamadas;
    if (n < 2) {
        return n; // caso-base
    }
    return fib(n - 1) + fib(n - 2);
}

long long fib_com_loop(int n) {
    long long a = 0;
    long long b = 1;
    for (int volta = 0; volta < n; ++volta) {
        long long proximo = a + b;
        a = b;
        b = proximo;
    }
    return a;
}

std::unordered_map<int, long long> caderno;

long long fib_memo(int n) {
    ++chamadas;
    if (n < 2) {
        return n;
    }
    if (auto it = caderno.find(n); it != caderno.end()) {
        return it->second;
    }
    long long resposta = fib_memo(n - 1) + fib_memo(n - 2);
    caderno[n] = resposta;
    return resposta;
}

int main() {
    std::println(" n | resposta | simples | memo | loop");
    for (int n : {10, 20, 30}) {
        chamadas = 0;
        long long resultado = fib(n);
        long long simples = chamadas;
        chamadas = 0;
        caderno.clear();
        fib_memo(n);
        std::println("{:2} | {:8} | {:7} | {:4} | {}", n, resultado, simples, chamadas, n);
    }
    std::println("fib_com_loop(90) = {}", fib_com_loop(90));
}
```

```output
 n | resposta | simples | memo | loop
10 |       55 |     177 |   19 | 10
20 |     6765 |   21891 |   39 | 20
30 |   832040 | 2692537 |   59 | 30
fib_com_loop(90) = 2880067194370816120
```

```notes
4 = "`chamadas` conta quantas vezes se entra numa função."
6 = "`long long`: o fib(47) já não cabe em 32 bits."
32 = "Já calculado? O `find` pega no `caderno` e devolve."
```

# Mais fundo: o que o entrevistador cava

- O Fibonacci ingênuo faz 2·fib(n+1) − 1 chamadas, perto de 1,6ⁿ, a razão áurea: fib(50) passa de 40 bilhões.
- A escada da programação dinâmica: recursiva simples, memoização (top-down), tabela (bottom-up) e duas variáveis, com O(1) de memória e sem pilha.
- Chamada de cauda é quando chamar a si mesma é a última coisa que a função faz. A JVM não a elimina; Kotlin com `tailrec` e Scala com `@tailrec` viram loop no compilador.
- Recursão mútua também estoura: @Data ou @ToString do Lombok em entidade bidirecional dão StackOverflowError fora do Jackson.

## ideia.md

```md
# A conta exata e a cauda
- São **2·fib(n+1) − 1** chamadas: crescem como o próprio Fibonacci, ~1,618 por degrau, a razão áurea.
- 1,618¹⁰ ≈ 123: é o salto de 21.891 para 2.692.537 chamadas.
- **Chamada de cauda**: chamar a si mesma é a última coisa que a função faz.
- `return x * fat(x - 1)` não é de cauda: o `x *` roda depois. A de cauda leva um acumulador: `fat(x - 1, acc * x)`.
```

```notes
4 = "A JVM não elimina, para manter o stack trace completo. Kotlin e Scala reescrevem como loop no compilador."
```

```panel
kind = "table"
title = "A escada da programação dinâmica"
caption = "O fibComLoop do cap. 3 já é o último degrau."
header = ["Versão", "Tempo", "Memória"]
rows = [
  ["recursiva simples", "≈ 1,6ⁿ", "pilha O(n)"],
  ["memoização (top-down)", "O(n)", "O(n): cache e pilha"],
  ["tabela (bottom-up)", "O(n)", "O(n), sem pilha"],
  ["duas variáveis", "O(n)", "O(1)"],
]
```

## incidente-lombok.log

{{quiz:c4-incident-1}}
