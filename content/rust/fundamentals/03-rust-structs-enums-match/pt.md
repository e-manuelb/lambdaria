+++
title = "Structs, enums e match"
npc = "Mestre Orestes Molde"
hello = [
  "Entre. Antes de escrever uma linha, pergunte que forma o dado tem.",
  "Um struct junta o que anda junto, um enum separa o que não pode se misturar, e o match obriga você a olhar cada caso.",
]
after = "Bom. Dê ao dado a forma certa, e metade dos bugs nem consegue ser escrita."

[techniques.one-variant-per-state]
name = "Uma variante por estado"
desc = "Modele os estados de uma coisa como as variantes de um `enum`, cada uma com só os dados que aquele estado tem. Um estado impossível deixa de ter como ser escrito."

[techniques.match-without-catch-all]
name = "`match` sem coringa"
desc = "Num `enum`, liste cada variante em vez de fechar com `_`. Quando uma variante nova entra, o compilador aponta cada `match` que precisa decidir o que fazer com ela."

[techniques.newtype-for-look-alike-values]
name = "Newtype para valores parecidos"
desc = "Dois números com papéis diferentes, como o id de uma sala e o de um jogador, ganham um tipo cada um. O compilador recusa a troca de um pelo outro."
+++

# Structs e métodos

- Um `struct` agrupa campos com nome, e um bloco `impl` guarda as funções dele.
- Uma função sem `self`, como `Mochila::nova`, cria o valor já válido.
- `&self` só lê. `&mut self` pode alterar o valor.

## ideia.md

```md
# Structs e métodos
- Um `struct` agrupa campos com nome: `struct Mochila { itens: u32, capacidade: u32 }`.
- Para criar um valor, dê todos os campos. Se a variável tem o nome do campo, `capacidade` basta.
- Um bloco `impl Mochila { ... }` guarda as funções do tipo.
- Uma função sem `self`, como `Mochila::nova`, se chama com `::`. Por convenção ela devolve um valor já válido.
- Um método recebe `self` primeiro. Com `&self` ele só lê, e com `&mut self` ele pode alterar os campos.
- Chamar um método `&mut self` exige uma variável declarada com `let mut`.
- `#[derive(Debug)]` deixa o `{:?}` mostrar o struct inteiro.
- Veja o Rust Book, cap. 5.
```

```notes
4 = "Não há construtor especial. `nova` é só uma função com esse nome por costume."
5 = "A forma do primeiro parâmetro diz se o método lê ou altera."
```

## mochila.rs

```rust
#[derive(Debug)]
struct Mochila {
    itens: u32,
    capacidade: u32,
}

impl Mochila {
    fn nova(capacidade: u32) -> Mochila {
        Mochila { itens: 0, capacidade }
    }

    fn guardar(&mut self, quantos: u32) -> bool {
        if self.itens + quantos > self.capacidade {
            return false;
        }
        self.itens += quantos;
        true
    }

    fn livre(&self) -> u32 {
        self.capacidade - self.itens
    }
}

fn main() {
    let mut mochila = Mochila::nova(10);
    let coube = mochila.guardar(7);
    let sobrou = mochila.guardar(5);
    println!("{coube} {sobrou} {}", mochila.livre());
    println!("{mochila:?}");
}
```

```output
true false 3
Mochila { itens: 7, capacidade: 10 }
```

```notes
9 = "Atalho de campo: `capacidade` vale `capacidade: capacidade`."
12 = "`&mut self`: este método altera `itens`."
14 = "Uma mochila que não comporta o pedido fica como estava."
20 = "`&self`: só lê."
26 = "A variável é `mut` porque `guardar` altera a mochila."
```

# Enums e Option

- Um `enum` é um tipo com um conjunto fixo de variantes, e um valor é exatamente uma delas.
- Cada variante pode carregar dados, e cada uma carrega os seus.
- Rust não tem `null`. Um valor que pode faltar é um `Option<T>`: `Some(valor)` ou `None`.

## ideia.md

```md
# Enums e Option
- Um `enum` lista as variantes possíveis, e um valor é uma só delas.
- Uma variante pode ser vazia (`Parar`), levar um valor (`Girar(i32)`) ou levar campos com nome (`Andar { passos: u32 }`).
- Cada variante se escreve com o nome do tipo: `Comando::Parar`.
- Rust não tem `null`. O que pode faltar tem o tipo `Option<T>`: `Some(valor)` ou `None`.
- Um `Option<usize>` não é um `usize`. Para usar o número, trate primeiro o `None`, com `match` (adiante), `if let` ou `unwrap_or`.
- O `unwrap_or(padrao)` troca o `None` por um padrão. O `unwrap()` entra em pânico no `None`.
- Veja no Lambdaria: `Track`, em `crates/shared/src/content.rs`, é um enum de trilhas. `ClientMsg`, em `crates/shared/src/protocol.rs`, tem uma variante por mensagem, cada uma com os seus dados.
- Veja o Rust Book, cap. 6.
```

```notes
3 = "O nome do tipo vem antes do `::`, e a variante depois."
6 = "Prefira tratar o `None`. O `unwrap` troca um erro que se vê por um pânico que se descobre tarde."
```

## comandos.rs

```rust
#[derive(Debug)]
enum Comando {
    Parar,
    Girar(i32),
    Andar { passos: u32 },
}

fn posicao(lista: [u32; 4], alvo: u32) -> Option<usize> {
    for i in 0..4 {
        if lista[i] == alvo {
            return Some(i);
        }
    }
    None
}

fn main() {
    let a = Comando::Parar;
    let b = Comando::Girar(-90);
    let c = Comando::Andar { passos: 3 };
    println!("{a:?} {b:?} {c:?}");
    let achou = posicao([5, 8, 13, 21], 13);
    let nada = posicao([5, 8, 13, 21], 4);
    println!("{achou:?} {nada:?}");
    println!("{}", achou.unwrap_or(99) + nada.unwrap_or(99));
}
```

```output
Parar Girar(-90) Andar { passos: 3 }
Some(2) None
101
```

```notes
4 = "Uma variante com um valor, sem nome de campo."
5 = "Uma variante com um campo com nome."
8 = "O `Option<usize>` avisa a quem chama que pode não haver resposta."
11 = "`Some` carrega o índice achado."
14 = "Sem achar nada, o laço termina e a função devolve `None`."
25 = "O `unwrap_or` dá 2 para o `Some(2)` e 99 para o `None`."
```

## sem_option.rs

```rust
fn posicao(lista: [u32; 4], alvo: u32) -> Option<usize> {
    for i in 0..4 {
        if lista[i] == alvo {
            return Some(i);
        }
    }
    None
}

fn main() {
    let achou = posicao([5, 8, 13, 21], 13);
    println!("{}", achou + 1);
}
```

```output
error[E0369]: cannot add `{integer}` to `Option<usize>`
  --> sem_option.rs:12:26
   |
12 |     println!("{}", achou + 1);
   |                    ----- ^ - {integer}
   |                    |
   |                    Option<usize>
   |
note: `Option<usize>` does not implement `Add<{integer}>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:598:0
   |
   = note: `Option<usize>` is defined in another crate

For more information about this error, try `rustc --explain E0369`.
error: could not compile `sem_option` (bin "sem_option") due to 1 previous error
```

```notes
12 = "Não dá para somar um `Option` a um número. O compilador pede o tratamento do `None`."
```

## incidente-sem-valor.log

{{quiz:c2-incident-1}}

# match

- O `match` compara um valor com cada padrão, de cima para baixo, e roda o primeiro braço que serve.
- Ele é exaustivo: todo valor possível precisa de um braço.
- `_` casa qualquer coisa. Num enum, ele esconde as variantes que vierem depois.

## ideia.md

```md
# match
- `match valor { padrao => resultado, ... }` testa os braços de cima para baixo e roda o primeiro que casa.
- O `match` é exaustivo: se falta um valor possível, o programa não compila.
- Um padrão pode ligar dados a nomes: `Item::Espada { dano }` dá o `dano` ao braço.
- Um guarda, como `Item::Pocao(cura) if cura >= 50`, é uma condição extra. Se ela falha, o `match` segue para o braço seguinte.
- `1..=4` casa uma faixa, e `_` casa tudo o que sobrou.
- Para números, o `_` é o jeito, porque não dá para listar todos.
- Para um enum, liste cada variante. Um `_` deixa uma variante nova cair no braço antigo sem nenhum aviso.
- Veja o Rust Book, cap. 6 e 19.
```

```notes
5 = "A faixa `1..=4` inclui o 4, como num `for`."
8 = "Sem o `_`, o compilador diria qual variante nova ficou sem braço. Com ele, ninguém diz."
```

## corresponder.rs

```rust
enum Item {
    Pocao(u32),
    Espada { dano: u32 },
    Chave,
}

fn preco(item: Item) -> u32 {
    match item {
        Item::Pocao(cura) if cura >= 50 => 40,
        Item::Pocao(cura) => cura / 2,
        Item::Espada { dano } => dano * 3,
        Item::Chave => 10,
    }
}

fn bonus(nivel: u32) -> u32 {
    match nivel {
        0 => 0,
        1..=4 => 5,
        _ => 10,
    }
}

fn main() {
    println!("{}", preco(Item::Pocao(80)));
    println!("{}", preco(Item::Pocao(20)));
    println!("{}", preco(Item::Espada { dano: 7 }));
    println!("{}", preco(Item::Chave));
    println!("{} {} {}", bonus(0), bonus(3), bonus(12));
}
```

```output
40
10
21
10
0 5 10
```

```notes
9 = "O guarda: este braço só serve para poções de 50 ou mais."
10 = "Se o guarda falhou, a poção cai neste braço."
11 = "O `dano` do padrão vira um nome no braço."
19 = "Uma faixa de valores."
20 = "Para números, o `_` fecha o `match`."
```

## esquecido.rs

```rust
enum Item {
    Pocao(u32),
    Espada { dano: u32 },
    Chave,
}

fn preco(item: Item) -> u32 {
    match item {
        Item::Pocao(cura) => cura / 2,
        Item::Espada { dano } => dano * 3,
    }
}

fn main() {
    println!("{}", preco(Item::Chave));
}
```

```output
error[E0004]: non-exhaustive patterns: `Item::Chave` not covered
  --> esquecido.rs:8:11
   |
 8 |     match item {
   |           ^^^^ pattern `Item::Chave` not covered
   |
note: `Item` defined here
  --> esquecido.rs:1:6
   |
 1 | enum Item {
   |      ^^^^
...
 4 |     Chave,
   |     ----- not covered
   = note: the matched value is of type `Item`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
10 ~         Item::Espada { dano } => dano * 3,
11 ~         Item::Chave => todo!(),
   |

For more information about this error, try `rustc --explain E0004`.
error: could not compile `esquecido` (bin "esquecido") due to 1 previous error
```

```notes
8 = "Falta o braço da `Chave`. O compilador nomeia a variante que ficou de fora."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-curinga.log

{{quiz:c3-incident-1}}

# if let, let else e matches!

- `if let` age num padrão só e ignora o resto.
- `let ... else` liga o valor e sai da função quando o padrão não casa.
- `matches!` responde com um `bool` se o valor casa com um padrão.

## ideia.md

```md
# if let, let else e matches!
- `if let Some(x) = valor { ... }` roda o bloco só quando o padrão casa. É um `match` de um braço.
- Um `else` é opcional e cobre todo o resto.
- `let Some(x) = valor else { return ...; };` deixa o `x` pronto para o resto da função.
- O bloco do `else` precisa sair: com `return`, `break`, `continue` ou `panic!`.
- O `let else` mantém o caminho feliz sem aninhar `if` dentro de `if`.
- `matches!(valor, padrao)` dá um `bool`. Aceita faixas, `|` e um guarda: `matches!(n, 6..=10)`.
- Esses atalhos não conferem se você cobriu tudo. Se cada variante pede uma decisão, use o `match`.
- Veja o Rust Book, cap. 6 e 19.
```

```notes
3 = "Se o padrão não casa, o `else` roda."
6 = "Bom para uma pergunta de sim ou não, como se o estado é um dos dois."
```

## atalhos.rs

```rust
enum Estado {
    Parado,
    Andando(u32),
    Caido,
}

fn primeiro_par(lista: [u32; 4]) -> Option<u32> {
    for n in lista {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn dobro_do_par(lista: [u32; 4]) -> u32 {
    let Some(par) = primeiro_par(lista) else {
        return 0;
    };
    par * 2
}

fn main() {
    if let Some(par) = primeiro_par([3, 7, 10, 12]) {
        println!("par: {par}");
    } else {
        println!("sem par");
    }
    println!("{} {}", dobro_do_par([3, 7, 10, 12]), dobro_do_par([1, 3, 5, 7]));
    let estado = Estado::Andando(5);
    println!("{}", matches!(estado, Estado::Andando(p) if p > 2));
    println!("{}", matches!(Estado::Parado, Estado::Parado | Estado::Caido));
    println!("{}", matches!(7, 6..=10));
}
```

```output
par: 10
20 0
true
true
true
```

```notes
17 = "Sem par, o `else` roda e sai da função com 0."
20 = "Daqui em diante, `par` é um `u32` comum."
24 = "Só o caso `Some` interessa, então o `if let` basta."
31 = "O guarda confere o número dentro da variante."
32 = "O `|` junta dois padrões."
```

# Extra: newtypes e estados impossíveis

- Um newtype é um struct de tupla com um campo. É outro tipo, de custo zero.
- Dois ids com tipos diferentes não se trocam por engano.
- Um enum com uma variante por estado não deixa escrever um estado que não existe.

## ideia.md

```md
# Newtypes e estados impossíveis
- `struct IdSala(u32);` é um newtype: por dentro é um `u32`, por fora é um tipo próprio. Leia o número com `.0`.
- O compilador recusa um `IdJogador` onde se espera um `IdSala`. Dois `u32` soltos não recusariam nada.
- O custo em tempo de execução é zero: o newtype tem o mesmo tamanho do número.
- Com o campo privado e uma função `new` que valida, o tipo também proíbe valores inválidos.
- Um struct com `pago: bool` e `enviado: bool` admite `pago = false` com `enviado = true`, um estado que não existe.
- Um enum, com uma variante por estado e os dados só daquele estado, não tem como escrever o estado impossível.
- Veja no Lambdaria: `PlayerId(pub u32)`, em `crates/shared/src/protocol.rs`, e `MasterId`, em `crates/shared/src/content.rs`, são newtypes. Veja o Rust Book, cap. 5 e 19.
```

```notes
5 = "Com dois `bool`, quatro combinações cabem no tipo, e só três existem de verdade."
6 = "O que o compilador não deixa escrever, nenhum teste precisa cobrir."
```

## ids.rs

```rust
#[derive(Debug, Clone, Copy)]
struct IdSala(u32);

#[derive(Debug, Clone, Copy)]
struct IdJogador(u32);

fn convite(sala: IdSala, jogador: IdJogador) -> u32 {
    sala.0 * 1000 + jogador.0
}

fn main() {
    let sala = IdSala(7);
    let jogador = IdJogador(42);
    println!("{sala:?} {jogador:?}");
    println!("{}", convite(sala, jogador));
}
```

```output
IdSala(7) IdJogador(42)
7042
```

```notes
2 = "Um struct de tupla com um campo: o newtype."
8 = "O `.0` lê o número de dentro."
```

## ids_trocados.rs

```rust
#[derive(Debug, Clone, Copy)]
struct IdSala(u32);

#[derive(Debug, Clone, Copy)]
struct IdJogador(u32);

fn convite(sala: IdSala, jogador: IdJogador) -> u32 {
    sala.0 * 1000 + jogador.0
}

fn main() {
    let sala = IdSala(7);
    let jogador = IdJogador(42);
    println!("{sala:?} {jogador:?}");
    println!("{}", convite(jogador, sala));
}
```

```output
error[E0308]: arguments to this function are incorrect
  --> ids_trocados.rs:15:20
   |
15 |     println!("{}", convite(jogador, sala));
   |                    ^^^^^^^ -------  ---- expected `IdJogador`, found `IdSala`
   |                            |
   |                            expected `IdSala`, found `IdJogador`
   |
note: function defined here
  --> ids_trocados.rs:7:4
   |
 7 | fn convite(sala: IdSala, jogador: IdJogador) -> u32 {
   |    ^^^^^^^
help: swap these arguments
   |
15 -     println!("{}", convite(jogador, sala));
15 +     println!("{}", convite(sala, jogador));
   |

For more information about this error, try `rustc --explain E0308`.
error: could not compile `ids_trocados` (bin "ids_trocados") due to 1 previous error
```

```notes
15 = "Os argumentos trocados não compilam. Com `u32` soltos, compilariam."
```

## pedido.rs

```rust
#[derive(Debug)]
enum Pedido {
    Aberto,
    Pago { valor: u32 },
    Enviado { valor: u32, codigo: u32 },
}

fn enviar(pedido: Pedido, codigo: u32) -> Pedido {
    match pedido {
        Pedido::Pago { valor } => Pedido::Enviado { valor, codigo },
        Pedido::Aberto => Pedido::Aberto,
        Pedido::Enviado { valor, codigo: antigo } => Pedido::Enviado { valor, codigo: antigo },
    }
}

fn main() {
    let pago = Pedido::Pago { valor: 80 };
    let aberto = Pedido::Aberto;
    println!("{:?}", enviar(pago, 555));
    println!("{:?}", enviar(aberto, 556));
}
```

```output
Enviado { valor: 80, codigo: 555 }
Aberto
```

```notes
5 = "O código de envio só existe nesta variante. Um pedido aberto não tem onde guardá-lo."
11 = "Um pedido aberto não é enviado: continua aberto."
```

## incidente-estado.log

{{quiz:c5-incident-1}}
