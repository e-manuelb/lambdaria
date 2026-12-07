+++
title = "Posse e movimentos"
npc = "Mestre Caio Chaveiro"
hello = [
  "Entre, e cuidado com as chaves. Todo valor em Rust tem exatamente um dono da chave, e o compilador conta as chaves.",
  "Hoje você aprende quem guarda o quê, o que acontece quando uma chave troca de mãos e quando a porta se tranca sozinha.",
]
after = "Bom. Um dono por valor, e você nunca mais precisa caçar um vazamento."

[techniques.moved-means-gone]
name = "Movido é perdido"
desc = "Depois de um movimento, o nome antigo não guarda mais nada. Use o novo dono, pegue o valor de volta da função que o devolve, ou clone de propósito quando precisar de dois."

[techniques.borrow-instead-of-clone]
name = "Emprestar em vez de clonar"
desc = "Quando o código só precisa ler, passe uma referência (`&str`, `&String`) e mantenha o dono. Um clone aloca e copia os dados a cada vez, então não cabe num laço quente."

[techniques.copy-only-for-plain-data]
name = "`Copy` só para dados simples"
desc = "Deixe um tipo ser `Copy` só quando o valor inteiro são uns poucos bytes simples, como números e pontos. Um tipo que é dono de dados no heap é movido ou clonado, nunca copiado em silêncio."
+++

# Pilha e heap, String e &str

- A pilha guarda valores de tamanho fixo, como números. O heap guarda dados que podem crescer, como texto.
- Uma `String` é dona do seu texto no heap. Um `&str` só olha para um texto que é de outro.
- Todo valor tem um dono, e o valor é liberado quando o dono sai de escopo.

## ideia.md

```md
# Pilha e heap, String e &str
- A pilha guarda valores de tamanho fixo, como números, `bool` e `char`. É rápida, e os valores de uma função somem quando ela retorna.
- O heap guarda dados que podem crescer, como texto. Um valor ali é alcançado por um ponteiro, e alguém precisa liberá-lo.
- Uma `String` é um valor pequeno na pilha (ponteiro, tamanho, capacidade) que aponta para o texto no heap. Ela é dona desse texto.
- Um `&str` é uma visão emprestada: um ponteiro e um tamanho para um texto que mora em outro lugar, como um literal ou uma `String`. Não é dono de nada.
- Uma regra libera o heap para você: todo valor tem exatamente um dono, e quando o dono sai de escopo, o valor é liberado.
- Para um parâmetro que só lê texto, prefira `&str`: ele aceita um literal e um `&String` do mesmo jeito.
- Veja no Lambdaria: `folder_name`, chamada pelo `load_tree` em `crates/content/src/lesson.rs`, recebe o caminho emprestado de uma pasta e devolve o nome da pasta como uma `String` dona, com `into_owned()`. O `load_tree` também guarda `root.to_path_buf()`, uma cópia dona do caminho, na árvore que devolve.
- Veja o Rust Book, cap. 4.
```

```notes
5 = "Nenhum coletor de lixo trabalha por trás: o escopo do dono decide quando o heap é liberado."
```

```panel
kind = "table"
title = "Onde cada valor mora"
header = ["Valor", "Na pilha", "Em outro lugar"]
rows = [
  ["`u32`", "o próprio número", "nada"],
  ["`String`", "ponteiro, tamanho, capacidade", "o texto, no heap"],
  ["`&str`", "ponteiro e tamanho", "o texto, que é de outro dono"],
]
```

## pilha_e_heap.rs

```rust
// O numero vive na pilha. O texto de uma String vive no heap.
fn main() {
    let nivel: u32 = 7;
    let mut nome = String::from("lia");
    nome.push_str("-coruja");
    println!("{nivel} {nome}");
    println!("{} {}", nome.len(), nome.capacity() >= nome.len());
    let copia = nivel;
    println!("{nivel} {copia}");
}
```

```output
7 lia-coruja
10 true
7 7
```

```notes
4 = "`String::from` aloca o texto no heap, e `nome` é dona dele."
5 = "O texto cresce, então o bloco do heap pode crescer: só uma `String` faz isso."
7 = "A capacidade é quantos bytes cabem antes do próximo crescimento."
```

## tipos_de_texto.rs

```rust
fn gritar(texto: &str) -> String {
    texto.to_uppercase()
}

fn main() {
    let dono = String::from("lia");
    let literal = "mia";
    println!("{}", gritar(&dono));
    println!("{}", gritar(literal));
    println!("{}", gritar(&dono[1..]));
    println!("{dono}");
}
```

```output
LIA
MIA
IA
lia
```

```notes
8 = "`&dono` empresta a `String` para a chamada, e `dono` continua sendo o dono."
```

# Movimentos

- `let b = a;` com uma `String` move o valor: `b` é o dono, e `a` se foi.
- Passar uma `String` a uma função também move, e a função a libera no fim dela.
- Usar um nome depois que o valor se moveu é erro de compilação.

## ideia.md

```md
# Movimentos
- Atribuir uma `String` a outra variável não copia o texto. A posse se move, e a variável antiga não pode mais ser usada.
- Se dois nomes fossem donos do texto, os dois o liberariam: os movimentos mantêm um dono por valor.
- Passar um valor a uma função o move para o parâmetro, e o texto é liberado quando a função termina.
- Uma função pode devolver a posse retornando o valor: `let nome = gritar(nome);`.
- Usar um nome movido é o erro E0382. A mensagem mostra onde o valor se moveu e onde você o usou.
- Duas saídas: deixar a função emprestar (o próximo mestre), ou `clone` do valor de propósito quando precisar de dois.
- Veja o Rust Book, cap. 4.
```

```notes
5 = "Leia a mensagem inteira: ela nomeia a variável, o movimento e o uso posterior."
```

## mover_para_funcao.rs

```rust
fn consumir(texto: String) -> usize {
    println!("consumir recebeu {texto}");
    texto.len()
}

fn main() {
    let primeiro = String::from("lia");
    let segundo = primeiro;
    println!("segundo e {segundo}");
    let tamanho = consumir(segundo);
    println!("tamanho {tamanho}");
}
```

```output
segundo e lia
consumir recebeu lia
tamanho 3
```

```notes
8 = "O movimento: `primeiro` não pode ser usado daqui em diante."
10 = "O valor se move para o parâmetro."
```

## depois_de_mover.rs

```rust
fn consumir(texto: String) -> usize {
    texto.len()
}

fn main() {
    let nome = String::from("lia");
    let tamanho = consumir(nome);
    println!("{nome} tem {tamanho} letras");
}
```

```output
error[E0382]: borrow of moved value: `nome`
 --> depois_de_mover.rs:8:16
  |
6 |     let nome = String::from("lia");
  |         ---- move occurs because `nome` has type `String`, which does not implement the `Copy` trait
7 |     let tamanho = consumir(nome);
  |                            ---- value moved here
8 |     println!("{nome} tem {tamanho} letras");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `consumir` to borrow instead if owning the value isn't necessary
 --> depois_de_mover.rs:1:20
  |
1 | fn consumir(texto: String) -> usize {
  |    --------        ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
7 |     let tamanho = consumir(nome.clone());
  |                                ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `depois_de_mover` (bin "depois_de_mover") due to 1 previous error
```

```notes
8 = "`nome` não guarda nada aqui, então o compilador recusa a linha."
```

## incidente-uso-apos-mover.log

{{quiz:c2-incident-1}}

# Copy e Clone

- Dados simples, como números e structs pequenos de números, são `Copy`: a atribuição duplica os bytes e os dois nomes continuam válidos.
- Uma `String` não é `Copy`. O `.clone()` faz uma segunda cópia de verdade, de propósito.
- Um clone aloca e copia cada byte, então o custo cresce com os dados.

## ideia.md

```md
# Copy e Clone
- Um tipo `Copy` é duplicado com uma cópia de bytes a cada atribuição ou chamada, e o nome antigo continua válido. Números, `bool` e `char` são `Copy`.
- Um tipo só é `Copy` se todas as suas partes forem, então um tipo com dados no heap, como uma `String`, nunca é.
- `#[derive(Clone, Copy)]` pede ao compilador que escreva os dois para um struct de campos simples.
- `Clone` é a cópia explícita: `.clone()` cria um valor independente, com os próprios dados no heap.
- Um clone custa o tamanho dos dados: clonar 1.000 bytes cinco vezes copia 5.000 bytes.
- Clone para manter dois donos. Se o código só lê, passe uma referência e não clone nada. Dentro de um laço, o clone se repete a cada volta.
- Veja o Rust Book, cap. 4.
```

```notes
3 = "Sem `Copy`, o struct se moveria na atribuição, como uma `String`."
5 = "O custo está no clone, e dá para ver no código."
```

## copy_e_clone.rs

```rust
#[derive(Clone, Copy)]
struct Ponto {
    x: i32,
    y: i32,
}

fn main() {
    let a = Ponto { x: 1, y: 2 };
    let b = a;
    println!("{} {} {} {}", a.x, a.y, b.x, b.y);
    let nome = String::from("lia");
    let mut gemeo = nome.clone();
    gemeo.push('!');
    println!("{nome} {gemeo}");
}
```

```output
1 2 1 2
lia lia!
```

```notes
9 = "A atribuição copia dois números, e `a` continua válido."
12 = "O `clone` fez uma `String` independente: o gêmeo muda, `nome` não."
```

## custo_do_clone.rs

```rust
fn main() {
    let bloco = "x".repeat(1000);
    let mut copiado = 0;
    for _ in 0..5 {
        let propria = bloco.clone();
        copiado += propria.len();
    }
    println!("bytes copiados: {copiado}");
    println!("bytes no bloco: {}", bloco.len());
}
```

```output
bytes copiados: 5000
bytes no bloco: 1000
```

```notes
8 = "Cinco voltas copiaram 5.000 bytes, e o original nunca mudou."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-memoria.log

{{quiz:c3-incident-1}}

# Drop e RAII

- Quando um dono sai de escopo, Rust chama `drop` no valor e libera o que ele possui.
- Os valores são liberados na ordem inversa da criação, e um valor movido é liberado só pelo novo dono.
- RAII: um arquivo, um lock ou uma conexão é devolvido por um `Drop` no fim do escopo.

## ideia.md

```md
# Drop e RAII
- O compilador insere o drop na chave que fecha o escopo do dono. Você nunca chama um destrutor à mão.
- Você pode rodar código nesse momento implementando `Drop` com um método `drop(&mut self)`.
- Com vários locais no mesmo escopo, o último criado é o primeiro liberado.
- Um valor movido é liberado uma vez, pelo novo dono: depois de uma chamada, isso é o fim da função chamada.
- `drop(valor)` encerra um valor antes da hora: move o valor para dentro do `drop`, que termina ali mesmo.
- RAII: o dono de um arquivo, de um lock ou de uma conexão a devolve no seu `Drop`, então uma porta fechada nunca é esquecida.
- Um guarda mantido até o fim de uma função longa deixa o recurso ocupado: encerre-o antes com `drop`, ou ponha-o num bloco interno.
- Veja o Rust Book, cap. 4.
```

```notes
3 = "Como uma pilha de pratos: o último colocado é o primeiro retirado."
```

## ordem_do_drop.rs

```rust
struct Etiqueta {
    nome: String,
}

impl Drop for Etiqueta {
    fn drop(&mut self) {
        println!("drop {}", self.nome);
    }
}

fn main() {
    let _a = Etiqueta { nome: String::from("a") };
    let _b = Etiqueta { nome: String::from("b") };
    {
        let _interna = Etiqueta { nome: String::from("interna") };
        println!("dentro do bloco");
    }
    let cedo = Etiqueta { nome: String::from("cedo") };
    drop(cedo);
    println!("fim do main");
}
```

```output
dentro do bloco
drop interna
drop cedo
fim do main
drop b
drop a
```

```notes
17 = "`_interna` é liberada na chave que fecha o bloco."
21 = "`_b` e `_a` são liberadas agora, nesta ordem."
```

## escopo_raii.rs

```rust
struct Conexao {
    id: u32,
}

impl Drop for Conexao {
    fn drop(&mut self) {
        println!("fechar conexao {}", self.id);
    }
}

fn executar_consulta(conn: Conexao) {
    println!("consulta na {}", conn.id);
}

fn main() {
    let conn = Conexao { id: 1 };
    executar_consulta(conn);
    println!("de volta ao main");
    let _guardada = Conexao { id: 2 };
    println!("main termina");
}
```

```output
consulta na 1
fechar conexao 1
de volta ao main
main termina
fechar conexao 2
```

```notes
13 = "O fim de `executar_consulta` fecha a conexão 1, antes de o `main` seguir."
```

## incidente-conexao.log

{{quiz:c4-incident-1}}

# Extra: posse em funções, structs e Vec

- Um struct é dono dos campos, e um `Vec` é dono dos elementos: liberar o struct libera todos eles.
- Pôr uma `String` num `Vec` a move para dentro. Um `for` sobre um `Vec` move os elementos para fora e consome o `Vec`.
- Uma função pode receber um struct por valor e devolvê-lo, para passar a posse de volta.

## ideia.md

```md
# Posse em funções, structs e Vec
- Um struct é dono dos campos, e um `Vec<String>` é dono das strings. Quando o dono é liberado, tudo o que está dentro é liberado junto.
- `itens.push(item)` move `item` para dentro do `Vec`: dali em diante o `Vec` é o dono.
- `for item in itens` chama `into_iter()`, que move cada elemento para fora e consome o `Vec`. Depois do laço, `itens` se foi.
- Uma função que recebe `mut jogador: Jogador` e retorna `jogador` não empresta nada: ela recebe a posse e a devolve, então quem chama escreve `let jogador = adicionar_item(jogador, item);`.
- Dá para mover um campo para fora de um struct, como `let nome = jogador.nome;`. Os outros campos continuam usáveis, mas o struct inteiro não, a menos que o tipo tenha um `Drop`, que proíbe isso.
- Quando um laço só precisa ler os elementos, passe uma referência ao `Vec`: é o próximo mestre.
- Veja no Lambdaria: `ContentTree` em `crates/content/src/lesson.rs` é dona do caminho `root` e das trilhas, então liberar a árvore libera tudo.
- Veja o Rust Book, cap. 4.
```

```notes
2 = "A posse vai para o `Vec`, então a variável empurrada não pode ser usada depois do push."
3 = "O erro diz que o `into_iter` pegou o `Vec` por valor: o texto de ajuda aponta para ele."
5 = "Um movimento parcial: só esse campo se foi."
```

## partes_donas.rs

```rust
struct Jogador {
    nome: String,
    itens: Vec<String>,
}

fn adicionar_item(mut jogador: Jogador, item: String) -> Jogador {
    jogador.itens.push(item);
    jogador
}

fn main() {
    let jogador = Jogador { nome: String::from("lia"), itens: Vec::new() };
    let jogador = adicionar_item(jogador, String::from("lampada"));
    let jogador = adicionar_item(jogador, String::from("chave"));
    let nome = jogador.nome;
    println!("{nome} leva {}", jogador.itens.len());
    for item in jogador.itens {
        println!("- {item}");
    }
}
```

```output
lia leva 2
- lampada
- chave
```

```notes
6 = "O jogador entra, cresce e sai de novo."
13 = "O valor devolvido é o novo dono. O `jogador` sombreado é o mesmo jogador."
15 = "Um movimento parcial: `nome` saiu do struct."
16 = "`jogador.itens` ainda é usável."
17 = "O laço move cada item para fora do `Vec`."
```

## movido_pelo_laco.rs

```rust
fn main() {
    let itens = vec![String::from("lampada"), String::from("chave")];
    for item in itens {
        println!("{item}");
    }
    println!("{}", itens.len());
}
```

```output
error[E0382]: borrow of moved value: `itens`
 --> movido_pelo_laco.rs:6:20
  |
2 |     let itens = vec![String::from("lampada"), String::from("chave")];
  |         ----- move occurs because `itens` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     for item in itens {
  |                 ----- `itens` moved due to this implicit call to `.into_iter()`
...
6 |     println!("{}", itens.len());
  |                    ^^^^^ value borrowed here after move
  |
note: the `for` loop is desugared into a call to `std::iter::IntoIterator::into_iter`, which takes ownership of the receiver `self`, which moves `itens`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/collect.rs:312:17
help: consider iterating over a slice of the `Vec<String>`'s content to avoid moving into the `for` loop
  |
3 |     for item in &itens {
  |                 +

For more information about this error, try `rustc --explain E0382`.
error: could not compile `movido_pelo_laco` (bin "movido_pelo_laco") due to 1 previous error
```

```notes
3 = "O `for` consome `itens`."
6 = "`itens` foi movido pelo laço: ele se foi."
```
