+++
title = "Empréstimos e fatias"
npc = "Mestra Lúcia Vista"
hello = [
  "Bem-vindo. Não leve a lanterna, tome-a emprestada: pode olhar para ela o tempo que quiser, e eu fico com ela.",
  "Hoje você aprende quem pode ler, quem pode escrever e por quanto tempo, e como emprestar um pedaço de algo em vez do todo.",
]
after = "Bem emprestado. Agora seus olhos e suas mãos estão na ordem certa."

[techniques.many-readers-or-one-writer]
name = "Muitos leitores ou um escritor"
desc = "Um valor pode ter qualquer número de referências compartilhadas, ou exatamente uma `&mut`, nunca as duas ao mesmo tempo. Decida quem lê e quem escreve antes de distribuir referências."

[techniques.slices-not-indexes]
name = "Fatias, não índices"
desc = "Guarde um `&str` ou um `&[T]` do pedaço de que precisa, não os números que o localizam. Uma fatia é um empréstimo, então o compilador impede que os dados mudem por baixo dela."

[techniques.shorten-the-borrow]
name = "Encurtar o empréstimo"
desc = "Um empréstimo dura até o último uso. Use a referência cedo, copie o valor pequeno para fora ou pegue a referência de novo depois da mudança, e o dono fica livre mais cedo."
+++

# Referências compartilhadas

- `&valor` empresta um valor para leitura. O dono o mantém e o empréstimo termina depois do último uso.
- Qualquer número de referências compartilhadas ao mesmo valor pode existir ao mesmo tempo.
- `*r` alcança o valor por trás de uma referência, e as chamadas de método fazem isso por você.

## ideia.md

```md
# Referências compartilhadas
- `&valor` cria uma referência compartilhada: um ponteiro para um valor que é de outro dono. Criar uma é chamado de emprestar.
- Uma função com um parâmetro `&T` pode ler o valor mas não alterá-lo, e nunca o libera: quem libera é o dono.
- Passar `&valor` deixa o dono intacto, o que resolve o uso após o movimento do último mestre sem um clone.
- Muitas referências compartilhadas a um valor podem viver ao mesmo tempo, porque ninguém o está alterando.
- Uma referência é só um endereço, então passá-la adiante copia o endereço e nunca os dados.
- `*r` segue a referência até o valor. As chamadas de método e o `println!` a seguem por você.
- O compilador garante que uma referência nunca sobrevive ao seu dono, então uma referência nunca fica pendurada.
- Veja no Lambdaria: `find_path` e `is_valid_step` em `crates/shared/src/path.rs` recebem `map: &Map`, então muitas caminhadas leem um mapa sem copiá-lo.
- Veja o Rust Book, cap. 4.2.
```

```notes
3 = "Uma referência compartilhada é uma porta só de leitura: olhe, mas não toque."
```

## emprestimo_para_ler.rs

```rust
fn total_de_letras(nomes: &Vec<String>) -> usize {
    nomes.iter().map(|nome| nome.len()).sum()
}

fn main() {
    let nomes = vec![String::from("lia"), String::from("mia")];
    let primeira = &nomes;
    let segunda = &nomes;
    println!("{} {}", total_de_letras(primeira), total_de_letras(segunda));
    println!("{}", nomes.len());
    println!("{}", primeira.len() == segunda.len());
}
```

```output
6 6
2
true
```

```notes
1 = "`&Vec<String>` é um empréstimo: a função lê a lista e não é dona de nada."
7 = "`&nomes` empresta o `Vec`, e `nomes` continua sendo o dono."
8 = "Qualquer número de referências compartilhadas pode viver ao mesmo tempo."
10 = "O dono fica totalmente usável enquanto só é emprestado para leitura."
```

## referencia_a_numero.rs

```rust
fn dobrar(valor: &i32) -> i32 {
    *valor * 2
}

fn main() {
    let nivel = 21;
    let r = &nivel;
    println!("{} {}", dobrar(r), *r);
    println!("{}", *r == nivel);
    let texto = String::from("lia");
    let texto_ref = &texto;
    println!("{} {}", texto_ref.len(), texto_ref.to_uppercase());
}
```

```output
42 21
true
3 LIA
```

```notes
2 = "`*valor` segue a referência até o número que está por trás."
12 = "As chamadas de método seguem a referência sozinhas: sem precisar de `*`."
```

# `&mut`: muitos leitores ou um escritor

- `&mut valor` empresta um valor para alteração, e o dono precisa ser `mut`.
- A cada instante um valor tem muitas referências compartilhadas ou exatamente uma `&mut`, nunca as duas.
- O compilador confere a regra antes de o programa rodar.

## ideia.md

```md
# `&mut`: muitos leitores ou um escritor
- `&mut valor` empresta um valor para alteração. O dono precisa ser declarado `mut`, e o parâmetro tem o tipo `&mut T`.
- Enquanto uma `&mut` está viva, nada mais pode tocar no valor: nem outra `&mut`, nem uma `&`.
- Enquanto qualquer `&` está viva, ninguém pode alterar o valor, nem o dono.
- Em uma linha: muitos leitores ou um escritor. O compilador confere isso antes de o programa rodar.
- Por quê: um leitor que vê o valor mudar sob seus pés lê dados quebrados, e dois escritores podem desfazer o trabalho um do outro.
- Um método que recebe `&mut self` é um escritor durante a chamada inteira: chamá-lo enquanto você segura uma referência para dentro do mesmo valor é um erro (E0502 ou E0499).
- O erro mostra os dois empréstimos: o primeiro, e o segundo que bate com ele.
- Veja o Rust Book, cap. 4.2.
```

```panel
kind = "table"
title = "O que é permitido ao mesmo tempo"
header = ["Enquanto esta está viva", "Outros leitores", "Um escritor"]
rows = [
  ["uma referência `&`", "sim, qualquer número", "não"],
  ["uma referência `&mut`", "não", "não, ela é a única"],
]
```

## um_escritor.rs

```rust
fn dar_bonus(pontos: &mut Vec<u32>, bonus: u32) {
    for ponto in pontos.iter_mut() {
        *ponto += bonus;
    }
}

fn main() {
    let mut pontos = vec![10, 20];
    let a = &pontos;
    let b = &pontos;
    println!("{} {}", a.len(), b[0]);
    dar_bonus(&mut pontos, 5);
    println!("{pontos:?}");
}
```

```output
2 10
[15, 25]
```

```notes
3 = "`*ponto` é o número por trás da `&mut`: a escrita passa por ela."
9 = "Dois leitores ao mesmo tempo é permitido."
12 = "Os leitores não são mais usados, então o escritor pode entrar."
```

## dois_escritores.rs

```rust
fn main() {
    let mut pontos = vec![10, 20];
    let primeiro = &mut pontos;
    let segundo = &mut pontos;
    primeiro.push(30);
    segundo.push(40);
    println!("{pontos:?}");
}
```

```output
error[E0499]: cannot borrow `pontos` as mutable more than once at a time
 --> dois_escritores.rs:4:19
  |
3 |     let primeiro = &mut pontos;
  |                    ----------- first mutable borrow occurs here
4 |     let segundo = &mut pontos;
  |                   ^^^^^^^^^^^ second mutable borrow occurs here
5 |     primeiro.push(30);
  |     -------- first borrow later used here

For more information about this error, try `rustc --explain E0499`.
error: could not compile `dois_escritores` (bin "dois_escritores") due to 1 previous error
```

```notes
3 = "O primeiro escritor."
4 = "Um segundo escritor enquanto o primeiro ainda é usado: recusado."
```

## incidente-leitor-e-escritor.log

{{quiz:c2-incident-1}}

# Onde um empréstimo termina

- Um empréstimo dura da sua criação até o último uso, não até a chave de fechamento.
- Depois desse último uso o dono fica livre de novo.
- Uma referência usada depois mantém o empréstimo vivo e bloqueia a mudança.

## ideia.md

```md
# Onde um empréstimo termina
- Um empréstimo termina depois do último uso, não no fim do escopo. O compilador segue cada uso pelo código (tempos de vida não lexicais).
- Então `let maior = &estoque[2];`, um `println!`, e depois `estoque.push(13)` compila: `maior` nunca mais é usado.
- Leia o erro de baixo para cima: ele nomeia o uso posterior que mantém o empréstimo vivo.
- Para encurtar um empréstimo, use a referência mais cedo, copie o valor pequeno para fora (`let n = *r;`) ou pegue a referência de novo depois da mudança.
- Um push pode mover os dados de uma coleção, então uma referência para dentro dela não pode viver através de um push.
- Veja o Rust Book, cap. 4.2.
```

```notes
2 = "O empréstimo termina no `println!`, então o `push` depois dele é permitido."
```

## emprestimo_termina.rs

```rust
fn main() {
    let mut estoque = vec![3, 5, 8];
    let total: i32 = estoque.iter().sum();
    let maior = &estoque[2];
    println!("maior {maior} de {total}");
    estoque.push(13);
    println!("{estoque:?}");
}
```

```output
maior 8 de 16
[3, 5, 8, 13]
```

```notes
4 = "Aqui começa um empréstimo compartilhado de um elemento."
5 = "Seu último uso: o empréstimo termina depois desta linha."
6 = "O escritor é bem-vindo: não sobrou nenhum leitor."
```

## emprestimo_ainda_vivo.rs

```rust
fn main() {
    let mut titulo = String::from("lia");
    let vista = &titulo;
    titulo.push_str("-coruja");
    println!("{vista} {titulo}");
}
```

```output
error[E0502]: cannot borrow `titulo` as mutable because it is also borrowed as immutable
 --> emprestimo_ainda_vivo.rs:4:5
  |
3 |     let vista = &titulo;
  |                 ------- immutable borrow occurs here
4 |     titulo.push_str("-coruja");
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{vista} {titulo}");
  |                ----- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `emprestimo_ainda_vivo` (bin "emprestimo_ainda_vivo") due to 1 previous error
```

```notes
4 = "A mudança vem enquanto `vista` ainda está viva."
5 = "Este uso posterior de `vista` é o que mantém o empréstimo aberto."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-atribuicao.log

{{quiz:c3-incident-1}}

# Fatias

- `&str` e `&[T]` emprestam uma parte de uma `String`, de um array ou de um `Vec`: um ponteiro e um tamanho.
- Uma fatia é um empréstimo comum, então o dono não pode mudar enquanto ela vive.
- Prefira `&str` e `&[T]` nos parâmetros.

## ideia.md

```md
# Fatias
- `&texto[0..4]` é um `&str`, e `&valores[1..3]` é um `&[T]`: uma visão de parte dos dados, feita de um ponteiro e um tamanho.
- Uma fatia é um empréstimo, então tudo dos últimos capítulos vale: o dono não pode mudar enquanto a fatia vive.
- Um índice guardado numa variável não tem essa proteção. Se os dados mudam, o número fica e passa a estar errado em silêncio. Uma fatia não envelhece, porque o compilador impede a mudança.
- Nos parâmetros, escreva `&str` em vez de `&String`, e `&[T]` em vez de `&Vec<T>`. Um `&String`, um literal ou um array servem.
- `[a..b]` entra em pânico quando o intervalo está fora dos limites. `get(a..b)` devolve `None` no lugar.
- Veja no Lambdaria: `walk_ms`, `steps_walked` e `tile_after` em `crates/shared/src/path.rs` recebem `path: &[TilePos]`, então um `Vec`, um array ou parte de um caminho servem.
- Veja o Rust Book, cap. 4.3.
```

```notes
3 = "Um índice guardado é só um número: nada avisa a ele que o texto mudou."
```

## primeira_palavra.rs

```rust
fn primeira_palavra(texto: &str) -> &str {
    match texto.find(' ') {
        Some(fim) => &texto[..fim],
        None => texto,
    }
}

fn main() {
    let linha = String::from("abra o portao");
    let palavra = primeira_palavra(&linha);
    println!("{palavra}");
    let meio = &linha[7..13];
    println!("{meio} {}", meio.len());
    println!("{}", primeira_palavra("lampada"));
}
```

```output
abra
portao 6
lampada
```

```notes
1 = "O resultado é uma fatia da entrada: ele toma emprestado de `texto`."
10 = "`primeira_palavra` toma `linha` emprestada, e seu resultado `&str` mantém o empréstimo aberto."
12 = "`[7..13]` conta bytes, e estas são todas letras de um byte só."
14 = "Um literal já é um `&str`, então serve."
```

## fatia_de_vec.rs

```rust
fn somar(valores: &[i32]) -> i32 {
    valores.iter().sum()
}

fn main() {
    let pontos = vec![4, 8, 15, 16, 23, 42];
    println!("{} {}", somar(&pontos), somar(&pontos[1..3]));
    println!("{:?}", pontos.get(4..9));
    println!("{:?}", pontos.get(4..6));
    let fixo = [1, 2, 3];
    println!("{}", somar(&fixo));
}
```

```output
108 23
None
Some([23, 42])
6
```

```notes
1 = "`&[i32]` aceita um `Vec`, um array ou uma parte de qualquer um."
7 = "`&pontos` é o `Vec` inteiro como fatia, e `&pontos[1..3]` são dois elementos."
8 = "`get` confere o intervalo e devolve `None` em vez de entrar em pânico."
```

## incidente-indices.log

{{quiz:c4-incident-1}}

# Extra: invalidação de iterador e split_at_mut

- Percorrer uma coleção a empresta, então alterá-la dentro do laço não compila.
- Duas `&mut` para a mesma fatia ao mesmo tempo pedem `split_at_mut`, que entrega duas metades que não se sobrepõem.

## ideia.md

```md
# Invalidação de iterador e split_at_mut
- `for item in &fila` segura um empréstimo compartilhado de `fila` durante o laço inteiro. Dar push dentro do laço pede `&mut`, então não compila.
- Em Java a mesma ideia falha em tempo de execução com `ConcurrentModificationException`, e em C++ pode ler memória liberada. Rust impede antes de o programa existir.
- Saídas: juntar o que adicionar num segundo `Vec` e dar `extend` depois do laço, percorrer pelos índices, ou usar `retain` para remover mantendo.
- `&mut valores[0]` e `&mut valores[3]` ao mesmo tempo não compilam: o compilador não tem como saber que os dois índices são diferentes.
- `split_at_mut(meio)` corta uma fatia em duas metades `&mut` que não se sobrepõem, e a conferência é feita uma vez, dentro da função.
- Muitas ferramentas da biblioteca padrão seguem esse padrão: uma assinatura segura que faz a regra do empréstimo valer, mesmo onde o corpo não pode ser provado pelo compilador.
- Veja o Rust Book, cap. 4.2.
```

```notes
2 = "O laço e o push querem o mesmo `Vec`: um é leitor, o outro é escritor."
```

## duas_metades.rs

```rust
fn main() {
    let mut vagas = [1, 2, 3, 4, 5, 6];
    let (esquerda, direita) = vagas.split_at_mut(3);
    esquerda[0] = direita[0] * 10;
    direita[2] += esquerda[1];
    println!("{esquerda:?} {direita:?}");
    println!("{vagas:?}");
}
```

```output
[40, 2, 3] [4, 5, 8]
[40, 2, 3, 4, 5, 8]
```

```notes
3 = "Duas fatias `&mut` que não se sobrepõem: a divisão é conferida uma vez."
4 = "Escrever numa metade lendo a outra é permitido."
7 = "Depois do último uso das metades, `vagas` volta a ser inteiro."
```

## push_no_laco.rs

```rust
fn main() {
    let mut fila = vec![1, 2, 3];
    for item in &fila {
        if *item == 2 {
            fila.push(*item * 10);
        }
    }
    println!("{fila:?}");
}
```

```output
error[E0502]: cannot borrow `fila` as mutable because it is also borrowed as immutable
 --> push_no_laco.rs:5:13
  |
3 |       for item in &fila {
  |       -           -----
  |       |           |
  |       |           immutable borrow occurs here
  |  _____|           immutable borrow later used here
  | |
4 | |         if *item == 2 {
5 | |             fila.push(*item * 10);
  | |             ^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
6 | |         }
7 | |     }
  | |_____- this for loop borrows `fila` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection

For more information about this error, try `rustc --explain E0502`.
error: could not compile `push_no_laco` (bin "push_no_laco") due to 1 previous error
```

```notes
3 = "O laço toma `fila` emprestada durante a execução inteira."
5 = "O push precisa de `&mut fila` no meio desse laço."
```
