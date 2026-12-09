+++
title = "Vec, String e HashMap"
npc = "Mestra Dália Almoxarife"
hello = [
  "Cuidado com as prateleiras, elas guardam mais do que parecem. Uma lista que cresce, um texto que se conta em bytes e um livro-caixa que acha tudo pela etiqueta.",
  "Hoje você aprende como um Vec abre espaço, por que uma String não entrega a terceira letra pelo número e como um HashMap faz a contagem sem olhar duas vezes.",
]
after = "Guardado, contado e achado. Você sabe qual caixa guarda o quê, e por que a ordem das etiquetas não é uma promessa."

[techniques.reserve-the-capacity]
name = "Reserve a capacidade"
desc = "Quando você sabe mais ou menos quantos itens vêm, comece com `Vec::with_capacity(n)`. O bloco é alocado uma vez, em vez de ser movido toda vez que enche."

[techniques.strings-are-bytes]
name = "Strings são bytes, não chars"
desc = "Uma `String` é UTF-8: `len()` conta bytes, e uma fatia precisa começar e terminar numa fronteira de char. Percorra o texto com `chars()` ou `char_indices()`, e corte com `get(a..b)` quando as posições não são certas."

[techniques.entry-not-get-then-insert]
name = "`entry` em vez de consultar e inserir"
desc = "Para somar a uma contagem ou preencher uma chave que falta, chame `entry(chave)` e termine com `or_insert`, `or_default` ou `and_modify`. Uma consulta só, e nenhum `insert` que troca um valor por engano."
+++

# `Vec<T>`: uma lista que cresce

- Um `Vec<T>` guarda muitos valores de um tipo num bloco de memória no heap, e é dono deles.
- `len()` conta os itens; `capacity()` conta o espaço antes de o bloco precisar crescer.
- `v[i]` entra em pânico com um índice ruim, e `v.get(i)` devolve um `Option`.

## ideia.md

```md
# `Vec<T>`: uma lista que cresce
- Um `Vec<T>` guarda muitos valores de um tipo, um depois do outro, num bloco de memória no heap. Ele é dono deles: quando o `Vec` é liberado, os itens também são.
- `Vec::new()` faz uma lista vazia que ainda não alocou nada. `push` acrescenta no fim. `pop` tira do fim e devolve um `Option`, porque a lista pode estar vazia.
- `len()` é quantos itens há. `capacity()` é quantos cabem antes de o bloco precisar crescer.
- Um push num bloco cheio faz o `Vec` alocar um bloco maior e mover todos os itens. `Vec::with_capacity(n)` reserva espaço para `n` itens de uma vez, então `n` pushes nunca os movem.
- `v[i]` entra em pânico quando `i` está fora da faixa. `v.get(i)` devolve um `Option<&T>`: `None` para um item que não existe, e nenhuma queda.
- Use `v[i]` quando o índice com certeza é válido, e `get` quando ele vem de fora.
- Veja o Rust Book, cap. 8.1.
```

## estoque_da_prateleira.rs

```rust
fn main() {
    let mut prateleira: Vec<u32> = Vec::new();
    println!("{} {}", prateleira.len(), prateleira.capacity());
    for id_caixa in [7, 3, 9, 4] {
        prateleira.push(id_caixa);
    }
    println!("{:?} {}", prateleira, prateleira.len());
    let mut folgada = Vec::with_capacity(8);
    let antes = folgada.capacity();
    for id_caixa in 1..=8 {
        folgada.push(id_caixa);
    }
    println!("{} {}", folgada.capacity() == antes, antes >= 8);
    println!("{:?}", folgada.pop());
}
```

```output
0 0
[7, 3, 9, 4] 4
true true
Some(8)
```

```notes
3 = "Um `Vec` novo ainda não tem espaço: tamanho 0, capacidade 0."
5 = "`push` acrescenta cada id no fim."
8 = "`with_capacity(8)` reserva espaço para 8 itens antes."
13 = "O primeiro `true`: após 8 pushes a capacidade é a mesma, então o bloco nunca se moveu. O segundo: era de pelo menos 8."
14 = "`pop` devolve o último item dentro de um `Option`."
```

## busca_segura.rs

```rust
fn main() {
    let posicoes = vec![10, 20, 30];
    println!("{:?}", posicoes.get(1));
    println!("{:?}", posicoes.get(5));
    let terceira = posicoes.get(2).copied().unwrap_or(0);
    println!("{terceira}");
    let casa = 5;
    println!("{}", posicoes[casa]);
}
```

```output
Some(20)
None
30

thread 'main' panicked at busca_segura.rs:8:28:
index out of bounds: the len is 3 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
3 = "`get(1)` acha o segundo item e o embrulha em `Some`."
4 = "`get(5)` não acha nada: `None`, e o programa segue."
5 = "`copied` faz um `Option<i32>` do `Option<&i32>`, e `unwrap_or(0)` dá um padrão."
8 = "Índice 5 numa lista de três: o programa entra em pânico aqui."
```

## incidente-indice-fora.log

{{quiz:c1-incident-1}}

# `String` é feita de bytes UTF-8

- Uma `String` é dona de um texto guardado em bytes UTF-8, e `&str` é uma visão emprestada deles.
- `len()` conta bytes, e `chars()` percorre caracteres.
- Uma fatia precisa começar e terminar numa fronteira de char, ou o programa entra em pânico.

## ideia.md

```md
# `String` é feita de bytes UTF-8
- Uma `String` é dona de um texto, guardado em bytes UTF-8. Um `&str` é uma visão emprestada de bytes assim.
- O UTF-8 usa 1 byte para as letras ASCII e de 2 a 4 bytes para as outras: o `é` ocupa 2. Então `len()` conta bytes, não letras.
- `s.chars()` percorre os caracteres, e `s.chars().count()` os conta. `s.char_indices()` dá cada char com a posição em bytes onde ele começa.
- Não existe `s[0]`. Um número não consegue dizer "byte" e "char" ao mesmo tempo, e achar o enésimo char exige ler desde o começo. O compilador recusa com o erro E0277.
- Uma fatia `&s[a..b]` usa posições em bytes, e as duas precisam cair em fronteiras de char. Corte no meio de um char e o programa entra em pânico: "byte index 4 is not a char boundary".
- `s.get(a..b)` devolve `None` para um corte ruim, e `s.is_char_boundary(i)` pergunta antes.
- Para ficar com os n primeiros caracteres, não fatie: `s.chars().take(n).collect::<String>()`.
- Texto também é Unicode: uma letra com acento pode ser um char ou dois. O Rust para no char.
- Veja o Rust Book, cap. 8.2.
```

## bytes_e_letras.rs

```rust
fn main() {
    let palavra = "café";
    println!("{} {}", palavra.len(), palavra.chars().count());
    for (posicao, letra) in palavra.char_indices() {
        println!("{posicao} {letra}");
    }
    println!("{:?}", palavra.get(0..3));
    println!("{:?}", palavra.get(0..4));
    println!("{}", palavra.is_char_boundary(4));
}
```

```output
5 4
0 c
1 a
2 f
3 é
Some("caf")
None
false
```

```notes
3 = "`café` tem 5 bytes, porque o `é` ocupa dois, mas só 4 chars."
4 = "`char_indices` dá cada char e a posição em bytes onde ele começa."
7 = "Os bytes de 0 a 3 terminam logo antes do `é`: um corte válido."
8 = "O byte 4 é o meio do `é`. `get` devolve `None`, onde `&palavra[0..4]` entraria em pânico."
9 = "Uma fronteira é uma posição onde um char começa, ou onde o texto termina."
```

## letras_por_posicao.rs

```rust
fn main() {
    let palavra = String::from("café");
    println!("{:?}", palavra.chars().nth(3));
    println!("{:?}", palavra.bytes().nth(3));
    println!("{:?}", palavra.chars().last());
    println!("{}", palavra.to_uppercase());
    let duas: String = palavra.chars().take(2).collect();
    println!("{duas}");
}
```

```output
Some('é')
Some(195)
Some('é')
CAFÉ
ca
```

```notes
3 = "`chars().nth(3)` conta caracteres desde o começo: o quarto é o `é`."
4 = "`bytes().nth(3)` é o quarto byte, 195: o primeiro dos dois bytes do `é`."
7 = "`take(2)` fica com dois chars e `collect` monta uma `String` nova: sem fatia, sem pânico."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# `HashMap<K, V>`: achar pela chave

- Um `HashMap<K, V>` acha um valor pela chave, por maior que seja o mapa.
- `insert` troca o valor de uma chave que já existe, e `get` devolve um `Option`.
- `entry` consulta a chave uma vez só, e preenche apenas se ela faltar.

## ideia.md

```md
# `HashMap<K, V>`: achar pela chave
- Um `HashMap<K, V>` guarda pares, e uma chave leva ao seu valor rápido, por mais pares que haja. As chaves precisam implementar `Eq` e `Hash`.
- `insert(chave, valor)` acrescenta um par. Se a chave já estava lá, troca o valor e devolve o antigo dentro de um `Some`, sem avisar.
- `get(&chave)` devolve um `Option<&V>`. `mapa[&chave]` entra em pânico se a chave não existe.
- O mapa é dono das chaves e dos valores: uma chave `String` entra por movimento, então clone antes se ainda precisar dela.
- `entry(chave)` acha a posição uma vez. `or_insert(v)` dá um `&mut V` e põe `v` ali se a chave é nova. `or_default()` parte do valor padrão, e `and_modify(f)` muda um valor antigo.
- Consultar e depois inserir são duas consultas, e um `insert` no ramo errado zera um valor. Para contar: `*mapa.entry(palavra).or_insert(0) += 1`.
- Veja o Rust Book, cap. 8.3.
```

## contagem_de_palavras.rs

```rust
use std::collections::HashMap;

fn main() {
    let texto = "tinta pena tinta mapa pena tinta";
    let mut contagem: HashMap<&str, u32> = HashMap::new();
    for palavra in texto.split_whitespace() {
        *contagem.entry(palavra).or_insert(0) += 1;
    }
    let mut pares: Vec<_> = contagem.iter().collect();
    pares.sort();
    println!("{pares:?}");
    println!("{:?} {:?}", contagem.get("tinta"), contagem.get("pluma"));
    println!("{:?}", contagem.insert("mapa", 10));
}
```

```output
[("mapa", 1), ("pena", 2), ("tinta", 3)]
Some(3) None
Some(1)
```

```notes
5 = "Um mapa de cada palavra para uma contagem. As chaves são `&str` emprestadas de `texto`."
7 = "`entry` consulta a palavra uma vez, e `or_insert(0)` começa uma palavra nova em 0."
9 = "`iter()` percorre os pares sem ordem prometida, então eles são reunidos..."
10 = "...e ordenados: a saída é a mesma em toda execução."
12 = "`get` devolve um `Option<&u32>`: `Some(3)`, ou `None` para uma palavra que nunca entrou."
13 = "`insert` numa chave que já existe troca o valor e devolve o antigo."
```

## chave_movida.rs

```rust
use std::collections::HashMap;

fn main() {
    let mut donos: HashMap<String, u32> = HashMap::new();
    let nome = String::from("lia");
    donos.insert(nome, 1);
    println!("{nome}");
}
```

```output
error[E0382]: borrow of moved value: `nome`
 --> chave_movida.rs:7:16
  |
5 |     let nome = String::from("lia");
  |         ---- move occurs because `nome` has type `String`, which does not implement the `Copy` trait
6 |     donos.insert(nome, 1);
  |                  ---- value moved here
7 |     println!("{nome}");
  |                ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
6 |     donos.insert(nome.clone(), 1);
  |                      ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `chave_movida` (bin "chave_movida") due to 1 previous error
```

```notes
6 = "`insert` recebe a chave `String` por valor: ela se move para dentro do mapa."
7 = "`nome` não tem mais valor, então a compilação para."
```

## incidente-contagem-zerada.log

{{quiz:c3-incident-1}}

# Conjuntos, mapas ordenados e a ordem de um `HashMap`

- Um `HashMap` ou um `HashSet` não promete ordem, e ela pode mudar entre execuções.
- `BTreeMap` e `BTreeSet` mantêm as chaves ordenadas.
- Um conjunto guarda cada valor uma vez, e `insert` diz se era novo.

## ideia.md

```md
# Conjuntos, mapas ordenados e a ordem de um `HashMap`
- Um `HashMap` ou um `HashSet` não promete ordem de iteração. Ela depende de uma semente aleatória escolhida quando o programa começa, então a execução seguinte pode mostrar os mesmos pares em outra ordem.
- Para uma saída estável, reúna as chaves e ordene, ou use uma coleção ordenada.
- `BTreeMap<K, V>` e `BTreeSet<T>` mantêm as chaves ordenadas, então exigem `Ord`. A iteração sai em ordem, e `first_key_value` vem junto.
- Um conjunto guarda cada valor uma vez. `insert` devolve `true` se o valor era novo, `false` se não. `union`, `intersection` e `difference` devolvem iteradores sobre o resultado.
- Veja em Lambdaria: `Progress`, em `crates/shared/src/progress.rs`, guarda os capítulos num `BTreeMap<MasterId, ChapterProgress>` e os chefes num `BTreeSet<BossId>`, então as entradas saem sempre na mesma ordem.
- Veja o Rust Book, cap. 8.3.
```

## livro_ordenado.rs

```rust
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let mut livro = BTreeMap::new();
    for (item, qtd) in [("corda", 4), ("lampada", 2), ("bigorna", 1), ("lampada", 5)] {
        livro.insert(item, qtd);
    }
    println!("{livro:?}");
    println!("{:?}", livro.first_key_value());
    let antigo = BTreeSet::from(["corda", "lampada", "bigorna"]);
    let novo = BTreeSet::from(["lampada", "corrente", "bigorna"]);
    println!("{:?}", antigo.intersection(&novo).collect::<Vec<_>>());
    println!("{:?}", novo.difference(&antigo).collect::<Vec<_>>());
}
```

```output
{"bigorna": 1, "corda": 4, "lampada": 5}
Some(("bigorna", 1))
["bigorna", "lampada"]
["corrente"]
```

```notes
6 = "`lampada` aparece duas vezes: o segundo `insert` troca 2 por 5."
8 = "Um `BTreeMap` mostra as chaves ordenadas, seja qual for a ordem dos inserts."
9 = "`first_key_value` dá a menor chave e o seu valor."
12 = "`intersection`: os itens que estão nos dois conjuntos, em ordem."
13 = "`difference`: os itens de `novo` que não estão em `antigo`."
```

## ordem_do_hash.rs

```rust
use std::collections::{HashMap, HashSet};

fn main() {
    let primeiro = HashMap::from([("a", 1), ("b", 2), ("c", 3)]);
    let segundo = HashMap::from([("c", 3), ("a", 1), ("b", 2)]);
    println!("{}", primeiro == segundo);
    let mut chaves: Vec<_> = primeiro.keys().copied().collect();
    chaves.sort();
    println!("{chaves:?}");
    let mut vistos = HashSet::new();
    println!("{} {}", vistos.insert("corda"), vistos.insert("corda"));
    println!("{}", vistos.len());
}
```

```output
true
["a", "b", "c"]
true false
1
```

```notes
6 = "Os mesmos pares, montados em outra ordem: os mapas são iguais."
7 = "As chaves saem sem ordem prometida..."
8 = "...então são ordenadas antes de serem mostradas."
11 = "`insert` num conjunto devolve `true` na primeira vez e `false` quando o valor já estava lá."
```

## incidente-ordem-muda.log

{{quiz:c4-incident-1}}

# Mais fundo: `VecDeque` e escolher uma coleção

- `VecDeque<T>` é uma fila que é rápida nas duas pontas.
- Cada coleção responde a uma pergunta diferente.
- Comece com um `Vec`, e troque quando tiver um motivo.

## ideia.md

```md
# Mais fundo: `VecDeque` e escolher uma coleção
- Um `Vec` é rápido no fim e lento no começo: `remove(0)` desloca todos os outros itens uma casa.
- `VecDeque<T>` é um anel que cresce: `push_back`, `pop_front`, `push_front` e `pop_back` levam todos o mesmo tempo curto. É a fila de sempre, o primeiro a entrar é o primeiro a sair.
- Um `VecDeque` pode ser indexado como um `Vec` (`fila[0]`) e percorrido em ordem. Os itens podem ficar em dois pedaços na memória, então não há uma fatia do todo até você chamar `make_contiguous`.
- Qual coleção usar depende da pergunta que você mais faz:
  - itens na ordem em que chegaram, crescendo no fim: `Vec`;
  - uma fila para esperar: `VecDeque`;
  - o valor de uma etiqueta: `HashMap`;
  - o mesmo, com as etiquetas em ordem, ou uma faixa de etiquetas: `BTreeMap`;
  - "já vi isto antes?": `HashSet`, ou `BTreeSet` para saída ordenada.
- Comece com um `Vec`. Numa lista curta, percorrer com `contains` costuma ser tão rápido quanto um hash, e ainda guarda a ordem.
- Troque quando a pergunta mudar: muitas consultas por chave, uma fila que perde a cabeça, uma saída que precisa sair ordenada.
- Veja o Rust Book, cap. 8.
```

```panel
kind = "table"
title = "Qual coleção"
header = ["Você precisa de", "Use"]
rows = [
  ["a ordem de chegada", "`Vec`"],
  ["uma fila para esperar", "`VecDeque`"],
  ["um valor pela chave", "`HashMap`"],
  ["chaves em ordem, ou uma faixa", "`BTreeMap`"],
  ["cada valor uma vez", "`HashSet`, `BTreeSet`"],
]
```

## fila_de_pedidos.rs

```rust
use std::collections::VecDeque;

fn main() {
    let mut fila = VecDeque::new();
    fila.push_back("pregos");
    fila.push_back("corda");
    fila.push_front("lampada urgente");
    println!("{fila:?}");
    while let Some(pedido) = fila.pop_front() {
        println!("atendendo {pedido}");
        if pedido == "pregos" {
            fila.push_back("pregos de novo");
        }
    }
    println!("{}", fila.len());
}
```

```output
["lampada urgente", "pregos", "corda"]
atendendo lampada urgente
atendendo pregos
atendendo corda
atendendo pregos de novo
0
```

```notes
5 = "`push_back` entra no fim da fila."
7 = "`push_front` fura a fila: a frente custa tão pouco quanto o fim."
9 = "`pop_front` tira o primeiro da fila, ou dá `None` quando ela está vazia, e isso encerra o laço."
12 = "Um pedido novo pode entrar enquanto o laço roda: ele vai para o fim."
```

## escolha_de_colecao.rs

```rust
use std::collections::BTreeSet;

fn main() {
    let chegadas = ["corda", "lampada", "corda", "corrente", "lampada", "corda"];
    let mut como_vec = Vec::new();
    for item in chegadas {
        if !como_vec.contains(&item) {
            como_vec.push(item);
        }
    }
    let como_conjunto: BTreeSet<_> = chegadas.into_iter().collect();
    println!("{como_vec:?}");
    println!("{como_conjunto:?}");
    println!("{}", como_vec.len() == como_conjunto.len());
}
```

```output
["corda", "lampada", "corrente"]
{"corda", "corrente", "lampada"}
true
```

```notes
7 = "`contains` num `Vec` lê item por item. Para uma lista curta, isso basta."
11 = "`collect` num `BTreeSet` descarta as repetidas e ordena o que sobra."
12 = "O `Vec` guarda a ordem de chegada."
13 = "O conjunto mostra os mesmos itens ordenados: outra ordem, a mesma contagem."
```
