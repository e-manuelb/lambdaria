+++
title = "Java: tipos e estruturas"
npc = "Tomás, o Bibliotecário dos Tipos"
hello = [
  "Toda ideia tem prateleira aqui, com etiqueta e tudo.",
  "Me diga o problema que eu digo a classe: fila mora no ArrayDeque, tabela hash no HashMap.",
]
after = "Esqueceu um tipo? Volte à minha prateleira. Eu não empresto ==, só equals."

[techniques.string-equals]
name = "Texto com equals"
desc = "O == pergunta se é o mesmo objeto; equals compara o conteúdo da String."

[techniques.arraydeque-queue]
name = "Fila com ArrayDeque"
desc = "addLast põe no fim e pollFirst tira da frente; push e pop mexem só no topo, como pilha."

[techniques.list-of-integer]
name = "Integer na coleção"
desc = "Coleções só guardam objetos: List<Integer>, nunca List<int>; o Java embrulha o int sozinho."

[track_titles]
rust = "Rust para algoritmos"
+++

# Cada ideia tem uma classe

- O algoritmo dá a ideia e o Java dá a classe: tabela hash é HashMap, conjunto é HashSet, fila e pilha são ArrayDeque, menor primeiro é PriorityQueue.
- Na dúvida, ArrayList, HashMap e ArrayDeque. LinkedList, Stack e Hashtable existem por motivo histórico.
- Declaro a interface à esquerda e a classe à direita: troco a implementação mudando uma palavra, e o service devolve List.
- Coleção só guarda objeto: List<Integer>, nunca List<int>. O Java embrulha e desembrulha o int sozinho.
- Fila é addLast + pollFirst; pilha é push + pop, e o push põe na frente. Não misturo os dois na mesma estrutura.

## ideia.md

```md
# Cada ideia tem uma classe
- O algoritmo dá a ideia; o Java já traz a classe pronta.
- **Na dúvida:** `ArrayList`, `HashMap` e `ArrayDeque`. `LinkedList`, `Stack` e `Hashtable` são históricas.
- **Interface à esquerda:** `List<Pedido> x = new ArrayList<>();`. Trocar a classe é mudar uma palavra.
- O service devolve `List`, não `ArrayList`: quem chama não depende da implementação.
- `<Integer>` é a etiqueta da caixa. Coleção só guarda objeto: `List<Integer>`, nunca `List<int>`.
```

```notes
3 = "A documentação da `Stack` recomenda `ArrayDeque` no lugar dela."
```

```panel
kind = "table"
title = "Ideia → Java"
header = ["Ideia", "Classe"]
rows = [
  ["array", "`int[]`"],
  ["array que cresce", "`ArrayList`"],
  ["tabela hash", "`HashMap`"],
  ["conjunto", "`HashSet`"],
  ["fila", "`ArrayDeque`: `addLast` / `pollFirst`"],
  ["pilha", "`ArrayDeque`: `push` / `pop`"],
  ["fila de prioridade", "`PriorityQueue`: sai o menor"],
  ["grafo", "`Map<String, List<String>>`"],
]
```

## Tipos.java

```java
import java.util.*;

public class Tipos {
    public static void main(String[] args) {
        // fila: entra no fim, sai da frente
        Deque<String> fila = new ArrayDeque<>();
        fila.addLast("Alice");
        fila.addLast("Bob");
        System.out.println("fila sai: "
            + fila.pollFirst());

        // pilha: push e pop na mesma ponta
        Deque<String> pilha = new ArrayDeque<>();
        pilha.push("prato 1");
        pilha.push("prato 2");
        System.out.println("pilha sai: "
            + pilha.pop());

        // tabela hash: nome -> preço
        Map<String, Double> precos = new HashMap<>();
        precos.put("maçã", 0.67);
        System.out.println("ovo: "
            + precos.getOrDefault("ovo", 0.0));

        // coleção guarda objeto: Integer
        List<Integer> notas = new ArrayList<>();
        notas.add(42);
        int primeiro = notas.get(0);
        System.out.println("nota: " + primeiro);
    }
}
```

```output
fila sai: Alice
pilha sai: prato 2
ovo: 0.0
nota: 42
```

```notes
15 = "`push` põe na frente, igual a `addFirst`."
23 = "Chave ausente: devolve o padrão em vez de null."
27 = "Autoboxing: o `int` vira `Integer` sozinho."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Cada ideia tem um tipo {track=rust}

- O algoritmo dá a ideia e o Rust dá o tipo: tabela hash é HashMap, conjunto é HashSet, array que cresce é Vec, fila é VecDeque, menor primeiro é BinaryHeap com Reverse.
- Na dúvida, Vec, HashMap e VecDeque. LinkedList existe, mas quase nada precisa dela.
- Um int é guardado como está: um Vec<i32> guarda os próprios números, sem caixa e sem embrulho.
- Fila é push_back + pop_front; pilha é push + pop num Vec. Não uso um Vec como fila.
- A chave de um HashMap ou HashSet precisa ser Hash + Eq, e um BinaryHeap precisa de Ord: um f64 não é nenhum dos três.

## ideia.md

```md
# Cada ideia tem um tipo
- O algoritmo dá a ideia; a `std` já traz o tipo pronto.
- **Na dúvida:** `Vec`, `HashMap` e `VecDeque`. `LinkedList` existe, mas quase nada precisa dela.
- **Slice na assinatura:** `fn total(xs: &[i32])` aceita um `Vec` ou um array: quem chama não depende do contêiner.
- Um `i32` entra no `Vec<i32>` como está: sem caixa, sem embrulho, sem `null`.
- `BinaryHeap` tira o **maior**. Para o menor, empurre `Reverse(n)`.
- Chaves de `HashMap` e `HashSet` pedem `Hash` + `Eq`; `BinaryHeap` pede `Ord`. Um `f64` não tem nenhum deles: `NaN != NaN`.
```

```notes
3 = "`LinkedList` é uma lista duplamente encadeada; os cursores que inserem no meio dela ainda são instáveis."
```

```panel
kind = "table"
title = "Ideia → Rust"
header = ["Ideia", "Tipo"]
rows = [
  ["array", "`[i32; 3]`"],
  ["array que cresce", "`Vec`"],
  ["tabela hash", "`HashMap`"],
  ["conjunto", "`HashSet`"],
  ["fila", "`VecDeque`: `push_back` / `pop_front`"],
  ["pilha", "`Vec`: `push` / `pop`"],
  ["fila de prioridade", "`BinaryHeap` + `Reverse`: sai o menor"],
  ["grafo", "`HashMap<String, Vec<String>>`"],
]
```

## tipos.rs

```rust
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

fn main() {
    // fila: entra no fim, sai da frente
    let mut fila = VecDeque::new();
    fila.push_back("Alice");
    fila.push_back("Bob");
    println!("fila sai: {:?}", fila.pop_front());

    // pilha: push e pop na mesma ponta de um Vec
    let mut pilha = Vec::new();
    pilha.push("prato 1");
    pilha.push("prato 2");
    println!("pilha sai: {:?}", pilha.pop());

    // menor primeiro: Reverse vira o max-heap do avesso
    let mut heap = BinaryHeap::new();
    for n in [5, 1, 3] {
        heap.push(Reverse(n));
    }
    println!("menor: {:?}", heap.pop().map(|r| r.0));

    // tabela hash: nome -> preco
    let mut precos: HashMap<&str, f64> = HashMap::new();
    precos.insert("maca", 0.67);
    println!("ovo: {}", precos.get("ovo").copied().unwrap_or(0.0));

    // um int e guardado como esta: sem caixa, sem embrulho
    let mut notas: Vec<i32> = Vec::new();
    notas.push(42);
    let primeiro = notas[0];
    println!("nota: {primeiro}");
}
```

```output
fila sai: Some("Alice")
pilha sai: Some("prato 2")
menor: Some(1)
ovo: 0
nota: 42
```

```notes
13 = "`push` põe no fim e `pop` tira do fim: o último a entrar é o primeiro a sair."
20 = "`Reverse` inverte a ordem: o maior `Reverse` guarda o menor `n`."
27 = "Chave ausente é `None`, nunca null; aqui vira um padrão."
31 = "O próprio `i32` entra: sem autoboxing, sem `Integer`."
```

## armadilha.rs

{{quiz:c1-trap-2}}

# Mesmo objeto ou mesmo valor

- Num objeto, == pergunta "é o mesmo objeto?" e equals pergunta "tem o mesmo valor?". Só num primitivo o == compara valor.
- Uma String que vem de fora (request, Scanner, banco) é um objeto novo: == dá false com o mesmo texto.
- Integer e Long têm cache de -128 a 127: o == passa com id 42 no teste e quebra com 128 em produção. Uso equals ou Objects.equals.
- Um record ganha equals e hashCode por valor e serve de chave. Uma class sem eles entra duplicada no HashSet.

## ideia.md

```md
# Mesmo objeto ou mesmo valor
- Num objeto, `==` pergunta **"é o mesmo objeto?"**. `equals` pergunta **"tem o mesmo valor?"**.
- Só num primitivo (`int`, `long`) o `==` compara valor.
- String que vem de fora (request, Scanner, banco) é objeto novo: `==` dá false com o mesmo texto.
- `Integer` e `Long` têm cache de -128 a 127: o `==` passa no teste e quebra com id 128.
- `record` ganha `equals` e `hashCode` por valor: serve de chave em `HashMap` e `HashSet`.
```

```notes
4 = "Literais iguais podem dar true por acaso, e isso esconde o bug nos testes."
5 = "Cache do `Integer.valueOf`; o autoboxing passa por ele. Fora da faixa, cada valor vira um objeto novo."
```

```panel
kind = "table"
title = "O que o == compara"
caption = "`Objects.equals(a, b)` também aceita null."
header = ["Tipo", "==", "Use"]
rows = [
  ["`int`, `long`", "valor", "`==`"],
  ["`String`", "objeto", "`equals`"],
  ["`Integer`, `Long`", "objeto (cache até 127)", "`equals` ou `Objects.equals`"],
  ["`record`", "objeto", "`equals` vem pronto"],
  ["class sem `equals`", "objeto", "só identidade"],
]
```

## Igualdade.java

```java
import java.util.*;

public class Igualdade {
    record Item(String sku) {}

    static class ItemVelho {
        String sku;
        ItemVelho(String sku) { this.sku = sku; }
    }

    public static void main(String[] args) {
        Integer a = 127, b = 127;
        System.out.println("127 == 127: " + (a == b));
        Integer c = 128, d = 128;
        System.out.println("128 == 128: " + (c == d));
        System.out.println("equals: " + c.equals(d));
        Long id = 128L, dono = 128L;
        System.out.println("Objects.equals: "
            + Objects.equals(id, dono));

        Set<Item> novos = new HashSet<>();
        novos.add(new Item("A1"));
        novos.add(new Item("A1"));
        System.out.println("record: " + novos.size());

        Set<ItemVelho> velhos = new HashSet<>();
        velhos.add(new ItemVelho("A1"));
        velhos.add(new ItemVelho("A1"));
        System.out.println("class: " + velhos.size());
    }
}
```

```output
127 == 127: true
128 == 128: false
equals: true
Objects.equals: true
record: 1
class: 2
```

```notes
15 = "Dois objetos: o cache só vai até 127."
26 = "Sem `equals` e `hashCode`, o `HashSet` compara endereço."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-dono.log

{{quiz:c2-incident-1}}

# Mesmo valor ou mesma identidade {track=rust}

- Em Rust, == é igualdade de valor: ele chama PartialEq. Identidade é outra pergunta: std::ptr::eq ou Rc::ptr_eq.
- Uma String e um &str com o mesmo texto são iguais. Não há cache de Integer: 128 == 128 é sempre true.
- derive(PartialEq, Eq, Hash) deixa uma struct comparável por valor e usável como chave. Sem Hash, o HashSet não compila.
- Um f64 só tem PartialEq: NaN != NaN, sem Eq nem Hash.

## ideia.md

```md
# Mesmo valor ou mesma identidade
- `==` chama `PartialEq` e compara **valores**: `String` com `String`, `String` com `&str`, `i32` com `i32`.
- **Identidade** é outra pergunta: `std::ptr::eq(&a, &b)` ou `Rc::ptr_eq`.
- Sem cache de `Integer`: `128 == 128` é sempre `true`.
- `#[derive(PartialEq, Eq, Hash)]` dá a uma struct igualdade por valor e a torna chave. Sem `Hash`, o compilador recusa o `HashSet`.
- `f64` é só `PartialEq`: `NaN != NaN`, então nada de `Eq` nem de `Hash`. E `0.0 == -0.0`, embora o `to_bits` deles difira.
```

```notes
6 = "Uma chave vinda de um `f64` passa por centavos inteiros."
```

```panel
kind = "table"
title = "O que o == compara"
header = ["Tipo", "==", "Identidade"]
rows = [
  ["`i32`, `u64`", "valor", "nenhuma"],
  ["`String`, `&str`", "conteúdo", "`ptr::eq`"],
  ["`Rc<T>`", "o valor de dentro", "`Rc::ptr_eq`"],
  ["struct com `derive(PartialEq)`", "campo a campo", "`ptr::eq`"],
  ["`f64`", "valor, `NaN` nunca é igual", "nenhuma"],
]
```

## igualdade.rs

```rust
use std::collections::HashSet;
use std::rc::Rc;

#[derive(PartialEq, Eq, Hash)]
struct Item {
    sku: String,
}

fn main() {
    let a = String::from("Maggie");
    let b = String::from("Maggie");
    println!("String == String: {}", a == b);
    println!("String == &str: {}", a == "Maggie");
    println!("mesmo endereco: {}", std::ptr::eq(&a, &b));

    let (c, d) = (128, 128);
    println!("128 == 128: {}", c == d);

    let x = Rc::new(Item { sku: "A1".to_string() });
    let y = Rc::clone(&x);
    let z = Rc::new(Item { sku: "A1".to_string() });
    println!("x == z: {}", x == z);
    println!("ptr_eq x, y: {}", Rc::ptr_eq(&x, &y));
    println!("ptr_eq x, z: {}", Rc::ptr_eq(&x, &z));

    let mut itens = HashSet::new();
    itens.insert(Item { sku: "A1".to_string() });
    itens.insert(Item { sku: "A1".to_string() });
    println!("conjunto: {}", itens.len());

    let nan = f64::NAN;
    println!("NaN == NaN: {}", nan == nan);
    println!("0.0 == -0.0: {}", 0.0 == -0.0);
}
```

```output
String == String: true
String == &str: true
mesmo endereco: false
128 == 128: true
x == z: true
ptr_eq x, y: true
ptr_eq x, z: false
conjunto: 1
NaN == NaN: false
0.0 == -0.0: true
```

```notes
14 = "Dois endereços no heap: iguais no valor, diferentes na identidade."
22 = "`Rc` compara o valor de dentro: `Item` tem `PartialEq`."
33 = "Iguais pelo `==`, mas com bits diferentes: um hash sobre os bits quebraria."
```

## armadilha.rs

{{quiz:c2-trap-2}}

## incidente-dono.log

{{quiz:c2-incident-2}}

# O que o compilador deixa passar

- map.get de uma chave ausente devolve null, e desembrulhar null num int dá NullPointerException. Uso getOrDefault.
- Um int vai até ~2,1 bilhões e dá a volta sem aviso. Soma e contagem em long, e Math.addExact falha em vez de mentir.
- 7 / 2 entre ints dá 3, e o double erra 0.1 + 0.2. Dinheiro é long de centavos ou BigDecimal.
- List.of e stream().toList() são imutáveis; para mexer, copio com new ArrayList<>(...).
- Remover dentro do for-each lança ConcurrentModificationException. O jeito seguro é removeIf.

## ideia.md

```md
# O que o compilador deixa passar
- `map.get` sem a chave devolve null; num `int`, vira NullPointerException. Vale para campo `Integer` de DTO (Data Transfer Object, Objeto de Transferência de Dados).
- `int` vai até 2.147.483.647 e dá a volta sem aviso: em centavos, uns R$ 21 milhões.
- `7 / 2` entre ints dá 3, e o `double` erra `0.1 + 0.2`. Dinheiro é `long` de centavos ou `BigDecimal`.
- `List.of(...)` e `stream().toList()` são imutáveis: o `add` lança UnsupportedOperationException.
- Remover dentro do for-each lança ConcurrentModificationException.
```

```notes
4 = "`0.1 + 0.2` dá 0.30000000000000004: o `double` guarda em base 2."
```

```panel
kind = "table"
title = "Erro em produção → causa → conserto"
header = ["Erro", "Causa", "Conserto"]
rows = [
  ["NullPointerException", "null desembrulhado", "`getOrDefault`"],
  ["total negativo", "`int` estourou", "`long` / `Math.addExact`"],
  ["UnsupportedOperationException", "lista imutável", "`new ArrayList<>(...)`"],
  ["ConcurrentModificationException", "remove no for-each", "`removeIf`"],
]
```

## Estouro.java

```java
public class Estouro {
    public static void main(String[] args) {
        int venda = 1_100_000_000; // centavos
        int total = venda + venda;
        System.out.println("int:  " + total);
        long certo = (long) venda + venda;
        System.out.println("long: " + certo);
        try {
            Math.addExact(venda, venda);
        } catch (ArithmeticException e) {
            System.out.println("addExact: "
                + e.getClass().getSimpleName()
                + ": " + e.getMessage());
        }
        System.out.println("7 / 2   = " + 7 / 2);
        System.out.println("7 / 2.0 = " + 7 / 2.0);
        System.out.println("0.1 + 0.2 = "
            + (0.1 + 0.2));
    }
}
```

```output
int:  -2094967296
long: 2200000000
addExact: ArithmeticException: integer overflow
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
```

```notes
4 = "Passou de 2.147.483.647, volta pelo negativo."
6 = "O cast vem antes da soma: a conta inteira roda em `long`."
9 = "Explode na hora em vez de gravar um número errado."
```

## armadilha.java

{{quiz:c3-trap-1}}

## incidente-relatorio.log

{{quiz:c3-incident-1}}

# O que o compilador barra e o que deixa passar {track=rust}

- HashMap::get devolve Option<&V>: não existe null, e unwrap num None dá panic.
- Um i32 vai até ~2,1 bilhões. Passou disso, o build debug dá panic e o build release dá a volta sem avisar. Somas vão em i64.
- 7 / 2 entre ints dá 3, e o f64 erra 0.1 + 0.2. Dinheiro é um número de centavos.
- Um binding é imutável, a não ser que seja let mut.
- Remover dentro de um for sobre o mesmo Vec não compila: o laço segura um empréstimo. O caminho é retain.

## ideia.md

```md
# O que o compilador barra e o que deixa passar
- `map.get` devolve `Option<&V>`: sem `null`. Você ainda escolhe o que a chave ausente significa. `unwrap` num `None` dá panic.
- `i32` vai até 2.147.483.647. Passou disso, o **debug** dá panic e o **release** dá a volta: em centavos, uns R$ 21 milhões.
- De propósito: `checked_add` (`None`), `saturating_add` (para no máximo), `wrapping_add` (dá a volta).
- `7 / 2` entre ints dá 3, e o `f64` erra `0.1 + 0.2`. Dinheiro é inteiro de centavos.
- `let` sem `mut` é imutável: `push` nele não compila.
- Remover num `for` sobre o mesmo `Vec` não compila: o laço segura um empréstimo. Use `retain`.
```

```notes
3 = "O build debug (`cargo run`) confere o estouro; o build `--release` não."
```

```panel
kind = "table"
title = "Erro → causa → correção"
header = ["Erro", "Causa", "Correção"]
rows = [
  ["`unwrap()` num `None`", "chave ausente com unwrap", "`get` + `unwrap_or`"],
  ["attempt to add with overflow", "`i32` estourou no debug", "`i64` / `checked_add`"],
  ["E0502", "remover dentro do `for`", "`retain`"],
]
```

## estouro.rs

```rust
use std::collections::HashMap;
use std::hint::black_box;
use std::panic::catch_unwind;

fn main() {
    let venda: i32 = black_box(1_100_000_000); // centavos
    println!("wrapping_add:   {}", venda.wrapping_add(venda));
    println!("saturating_add: {}", venda.saturating_add(venda));
    println!("checked_add:    {:?}", venda.checked_add(venda));
    println!("i64:            {}", i64::from(venda) + i64::from(venda));
    let simples = catch_unwind(|| venda + venda);
    println!("venda + venda da panic (debug): {}", simples.is_err());

    let mut estoque = HashMap::new();
    estoque.insert("A1", 5);
    println!("Z9: {:?}", estoque.get("Z9"));
    println!("Z9 ou 0: {}", estoque.get("Z9").copied().unwrap_or(0));

    println!("7 / 2   = {}", 7 / 2);
    println!("7 / 2.0 = {}", f64::from(7) / 2.0);
    println!("0.1 + 0.2 = {}", 0.1 + 0.2);

    let mut pedidos = vec![("A", true), ("B", false), ("C", true)];
    pedidos.retain(|p| !p.1);
    println!("ficaram: {:?}", pedidos);
}
```

```output
wrapping_add:   -2094967296
saturating_add: 2147483647
checked_add:    None
i64:            2200000000
venda + venda da panic (debug): true
Z9: None
Z9 ou 0: 0
7 / 2   = 3
7 / 2.0 = 3.5
0.1 + 0.2 = 0.30000000000000004
ficaram: [("B", false)]
```

```notes
7 = "Passou de 2.147.483.647, dá a volta pelos negativos, agora de propósito."
11 = "No debug, `venda + venda` dá panic; o `catch_unwind` captura e o programa segue."
20 = "`7 / 2.0` não compila com um int: antes, `f64::from`."
```

## armadilha.rs

{{quiz:c3-trap-2}}

## incidente-relatorio.log

{{quiz:c3-incident-2}}

# Mais fundo: o que o entrevistador cava

- A LinkedList só ganha inserindo ou removendo pelo ListIterator já parado na posição; chegar à posição i custa O(n).
- Mesmo aí costuma perder: nós espalhados saem do cache da CPU, e cada item é um objeto a mais para o coletor de lixo.
- O add do ArrayList é O(1) amortizado: o array cresce ~1,5× e as cópias ficam raras. Fila e pilha: ArrayDeque.
- TreeMap e TreeSet são árvore rubro-negra: floorKey, ceilingKey, headMap e subMap respondem faixa em O(log n). O HashMap só faz busca exata.

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, a `LinkedList` insere no meio em O(1). Mas chegar à posição i custa O(n).
- Ela só ganha inserindo pelo `ListIterator` que já está parado ali.
- Mesmo assim costuma perder: cada nó é um salto na memória, fora do cache da CPU (Central Processing Unit, Unidade Central de Processamento).
- E cada item é um objeto a mais para o GC (Garbage Collector, Coletor de Lixo) recolher.
- O `add` do `ArrayList` é O(1) amortizado: o array cresce ~1,5× e as cópias ficam raras.
```

```notes
4 = "O nome técnico é pointer chasing: seguir ponteiro por ponteiro, cada um num lugar da memória."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila ou pilha, `ArrayDeque`: O(1) nas pontas, com a mesma memória contígua."
header = ["", "ArrayList", "LinkedList"]
rows = [
  ["memória", "contígua", "nós espalhados"],
  ["por item", "1 referência no array", "1 nó com valor, próximo e anterior"],
  ["ler o próximo", "já veio no cache", "salto na memória"],
]
```

## armadilha.java

{{quiz:c4-trap-1}}

## Faixas.java

```java
import java.util.*;

public class Faixas {
    public static void main(String[] args) {
        // peso mínimo (kg) -> preço do frete
        NavigableMap<Integer, Double> frete =
            new TreeMap<>();
        frete.put(0, 10.0);
        frete.put(5, 18.0);
        frete.put(10, 25.0);

        int faixa = frete.floorKey(7);
        System.out.println("7 kg: faixa " + faixa
            + ", R$ " + frete.get(faixa));
        System.out.println("próxima: "
            + frete.ceilingKey(7));
        System.out.println("antes de 10: "
            + frete.headMap(10));
        System.out.println("de 0 a 10: "
            + frete.subMap(0, 10));
    }
}
```

```output
7 kg: faixa 5, R$ 18.0
próxima: 10
antes de 10: {0=10.0, 5=18.0}
de 0 a 10: {0=10.0, 5=18.0}
```

```notes
12 = "A maior chave ≤ 7: a faixa que vale para 7 kg."
20 = "Inclui o início e exclui o fim."
```

```panel
kind = "table"
title = "Perguntas de faixa, O(log n)"
caption = "O `TreeMap` é uma árvore rubro-negra, sempre ordenada. O `HashMap` só responde a chave exata."
header = ["Método", "Pergunta"]
rows = [
  ["`floorKey(x)`", "a maior chave ≤ x"],
  ["`ceilingKey(x)`", "a menor chave ≥ x"],
  ["`headMap(x)`", "tudo antes de x"],
  ["`subMap(a, b)`", "de a (incluso) até b (excluso)"],
]
```

# Mais fundo: Vec, VecDeque e o mapa ordenado {track=rust}

- Uma LinkedList raramente é a resposta: não tem índice, chegar ao item i custa O(n) e os nós ficam espalhados na memória. A fila é VecDeque; a lista é Vec.
- Vec::push é O(1) amortizado: quando a capacidade acaba, ela cresce geometricamente (aqui, dobra) e as cópias ficam raras.
- BTreeMap é um mapa ordenado: range responde "a maior chave até x" em O(log n). HashMap só faz busca exata.
- binary_search funciona num slice ordenado e devolve Ok(índice) ou Err(o lugar onde entraria).
- Mover um Vec entrega três palavras; clone copia cada item.

## ideia.md

```md
# Onde a tabela de Big O mente
- Pela tabela, a lista encadeada insere no meio em O(1). Mas chegar à posição i custa O(n).
- A `LinkedList` da `std` nem oferece isso: os cursores que inserem no meio ainda são instáveis.
- Além disso, cada nó é um salto na memória, fora do cache da CPU (Central Processing Unit).
- `Vec::push` é O(1) amortizado: a capacidade dobra e as cópias ficam raras. `Vec::insert(0, x)` desloca todos os itens: para fila, `VecDeque`.
- Mover um `Vec` entrega ponteiro, capacidade e tamanho. `clone` copia cada item.
```

```notes
4 = "O nome técnico é pointer chasing: seguir ponteiro atrás de ponteiro, cada um num lugar diferente da memória."
5 = "A capacidade dobrar é o comportamento desta toolchain, não uma promessa: veja o exemplo."
```

```panel
kind = "table"
title = "O que a tabela de Big O não mostra"
caption = "Para fila, `VecDeque`: O(1) nas duas pontas, com memória contígua."
header = ["", "Vec", "VecDeque", "LinkedList"]
rows = [
  ["memória", "contígua", "anel contíguo", "nós espalhados"],
  ["item i", "O(1)", "O(1)", "sem índice: percorre O(n)"],
  ["push na frente", "O(n)", "O(1) amortizado", "O(1)"],
]
```

## armadilha.rs

{{quiz:c4-trap-2}}

## faixas.rs

```rust
use std::collections::BTreeMap;

fn main() {
    // peso minimo (kg) -> preco do frete
    let mut frete = BTreeMap::new();
    frete.insert(0, 10.0);
    frete.insert(5, 18.0);
    frete.insert(10, 25.0);

    let (faixa, preco) = frete.range(..=7).next_back().unwrap();
    println!("7 kg: faixa {faixa}, R$ {preco}");
    println!("proxima: {:?}", frete.range(7..).next().map(|e| e.0));
    println!("antes de 10: {:?}", frete.range(..10));
    println!("0 a 10: {:?}", frete.range(0..10));

    // push e O(1) amortizado: a capacidade da saltos, nao anda aos poucos
    let mut v = Vec::new();
    let mut saltos = Vec::new();
    for i in 0..40 {
        v.push(i);
        if saltos.last() != Some(&v.capacity()) {
            saltos.push(v.capacity());
        }
    }
    println!("saltos de capacidade: {saltos:?}");
}
```

```output
7 kg: faixa 5, R$ 18
proxima: Some(10)
antes de 10: [(0, 10.0), (5, 18.0)]
0 a 10: [(0, 10.0), (5, 18.0)]
saltos de capacidade: [4, 8, 16, 32, 64]
```

```notes
10 = "A maior chave até 7: a faixa que vale para 7 kg."
14 = "Inclui o começo e exclui o fim."
25 = "Poucos saltos em 40 pushes: cada um copia tudo, e os pushes depois dele saem de graça."
```

```panel
kind = "table"
title = "Perguntas de faixa, O(log n)"
caption = "`BTreeMap` é sempre ordenado. `HashMap` só responde a chave exata."
header = ["Chamada", "Pergunta"]
rows = [
  ["`range(..=x).next_back()`", "a maior chave ≤ x"],
  ["`range(x..).next()`", "a menor chave ≥ x"],
  ["`range(..x)`", "tudo antes de x"],
  ["`range(a..b)`", "de a (inclusive) até b (exclusive)"],
]
```
