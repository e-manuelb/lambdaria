+++
title = "Genéricos e traits"
npc = "Mestre Silvano Contrato"
hello = [
  "Bem-vindo ao Salão dos Contratos. Aqui uma função diz o que precisa, um tipo diz o que sabe fazer, e o compilador confere se os dois combinam antes de qualquer coisa rodar.",
  "Hoje você escreve código uma vez para vários tipos, define uma trait, limita um tipo às traits que ele precisa ter e deixa o derive escrever a parte chata.",
]
after = "Assinado e selado. Você sabe pedir só o que usa, e por que o compilador recusa o que não combina."

[techniques.bound-only-what-you-use]
name = "Limite só o que você usa"
desc = "Escreva em `T` exatamente as traits que o corpo precisa, e nada além. Cada restrição a mais recusa chamadores que funcionariam. Quando a lista cresce, passe-a para uma cláusula `where`."

[techniques.derive-the-obvious-traits]
name = "Derive as traits óbvias"
desc = "Ponha `#[derive(Debug, Clone, PartialEq)]` num tipo novo, e acrescente `Eq`, `Hash`, `Ord` ou `Default` quando algo precisar. Derive `Eq` e `Hash` juntos, para que valores iguais tenham o mesmo hash."

[techniques.impl-trait-in-argument-position]
name = "`impl Trait` na posição de argumento"
desc = "Para um parâmetro que só precisa de uma trait, escreva `item: &impl Display` e dispense o parâmetro de tipo nomeado. Troque por `<T: Trait>` quando dois parâmetros precisam ter o mesmo tipo ou quando o chamador precisa nomeá-lo."
+++

# Funções e structs genéricos

- Um parâmetro de tipo como `T` representa um tipo escolhido a cada uso.
- Funções, structs, enums e blocos `impl` podem ser genéricos.
- O compilador gera uma cópia por tipo, então genéricos não custam nada em tempo de execução.

## ideia.md

```md
# Funções e structs genéricos
- Um item genérico tem um parâmetro de tipo entre `<` e `>`: `fn ultimo_de<T>(...)`, `struct Par<T>`. Quem chama escolhe `T`.
- O mesmo `T` em dois lugares é o mesmo tipo. Para tipos que podem diferir, use dois parâmetros: `<A, B>`.
- Funções, structs, enums e blocos `impl` podem ser genéricos. Um bloco de métodos começa com `impl<T>`, que apresenta o `T`.
- O compilador infere `T` pelos argumentos. Quando nada o diz, nomeie-o com o turbofish: `.collect::<Vec<i32>>()`.
- `Par<i32>` e `Par<&str>` são tipos diferentes, então um mesmo array não guarda os dois.
- O compilador gera uma cópia do código para cada tipo concreto em uso (monomorfização), então genéricos não custam nada em tempo de execução.
- Um `T` solto pode ser qualquer coisa, então o corpo só consegue mover o valor. O capítulo 3 pede mais.
- Veja o Rust Book, cap. 10.1.
```

## par_de_botas.rs

```rust
struct Par<T> {
    primeiro: T,
    segundo: T,
}

impl<T> Par<T> {
    fn novo(primeiro: T, segundo: T) -> Par<T> {
        Par { primeiro, segundo }
    }

    fn trocar(self) -> Par<T> {
        Par { primeiro: self.segundo, segundo: self.primeiro }
    }
}

fn main() {
    let botas = Par::novo("esquerda", "direita");
    let trocado = botas.trocar();
    println!("{} {}", trocado.primeiro, trocado.segundo);
    let pesos = Par::novo(12, 30);
    println!("{} {}", pesos.primeiro, pesos.segundo);
}
```

```output
direita esquerda
12 30
```

```notes
1 = "`T` é um parâmetro de tipo: os dois campos têm um mesmo tipo, qualquer que seja o escolhido por quem chama."
6 = "`impl<T>` apresenta o `T` para os métodos."
17 = "`T` é `&str`, inferido pelos argumentos."
20 = "Aqui `T` é `i32`: um tipo diferente de `Par<&str>`."
```

## ultimo_de.rs

```rust
fn ultimo_de<T>(itens: &[T]) -> Option<&T> {
    itens.last()
}

fn inverter<A, B>(a: A, b: B) -> (B, A) {
    (b, a)
}

enum Vaga<T> {
    Vazia,
    Cheia(T),
}

fn main() {
    let ferramentas = ["serra", "plaina", "formao"];
    println!("{:?}", ultimo_de(&ferramentas));
    let nenhum: [u32; 0] = [];
    println!("{:?}", ultimo_de(&nenhum));
    println!("{:?}", inverter(1, "um"));
    let vagas = [Vaga::Cheia(2.5), Vaga::Vazia, Vaga::Cheia(7.0)];
    for vaga in vagas {
        match vaga {
            Vaga::Vazia => println!("vazia"),
            Vaga::Cheia(valor) => println!("cheia {valor}"),
        }
    }
    let dobrados = [1, 2, 3].iter().map(|n| n * 2).collect::<Vec<i32>>();
    println!("{dobrados:?}");
}
```

```output
Some("formao")
None
("um", 1)
cheia 2.5
vazia
cheia 7
[2, 4, 6]
```

```notes
1 = "`T` é `&str` na primeira chamada e `u32` na segunda."
5 = "Dois parâmetros: `a` e `b` podem diferir."
9 = "Enums também podem ser genéricos, como `Option<T>`."
27 = "O turbofish nomeia o tipo que `collect` monta, já que nada mais diz."
```

## incidente-porta-estoura.log

{{quiz:c1-incident-1}}

# Definir e implementar traits

- Uma trait nomeia métodos que um tipo pode implementar.
- `impl Trait for Tipo` os fornece, e um método com corpo na trait é um padrão.
- Um método de trait exige a trait no escopo.

## ideia.md

```md
# Definir e implementar traits
- Uma `trait` lista assinaturas de métodos: comportamento que tipos podem compartilhar. `impl Descrever for Coruja` diz que `Coruja` o fornece.
- Um método com corpo na trait é um padrão: os tipos o recebem de graça e podem sobrescrevê-lo. Um método só com assinatura é obrigatório, e esquecê-lo é o erro E0046.
- Um método padrão pode chamar os obrigatórios por `self`.
- Métodos de trait recebem `&self`, `&mut self` ou `self`, como qualquer método, e um tipo pode implementar várias traits.
- Para chamar um método de trait, a trait precisa estar no escopo: traga-a com `use`, ou chame de dentro do próprio módulo. Ter o tipo não basta.
- O capítulo 3 usa traits para dizer o que um tipo genérico sabe fazer. Veja o Rust Book, cap. 10.2.
```

## cantos_de_aves.rs

```rust
trait Descrever {
    fn nome(&self) -> String;

    fn apresentar(&self) -> String {
        format!("Eu sou {}", self.nome())
    }
}

struct Coruja;

struct Raposa {
    apelido: String,
}

impl Descrever for Coruja {
    fn nome(&self) -> String {
        String::from("uma coruja")
    }
}

impl Descrever for Raposa {
    fn nome(&self) -> String {
        self.apelido.clone()
    }

    fn apresentar(&self) -> String {
        format!("Me chame de {}", self.apelido)
    }
}

fn main() {
    let raposa = Raposa { apelido: String::from("Tico") };
    println!("{}", Coruja.apresentar());
    println!("{}", raposa.apresentar());
    println!("{}", raposa.nome());
}
```

```output
Eu sou uma coruja
Me chame de Tico
Tico
```

```notes
2 = "Obrigatório: a trait dá só a assinatura."
4 = "Padrão: tem corpo e chama `nome` por `self`."
15 = "`Coruja` escreve só `nome` e recebe `apresentar` de graça."
26 = "`Raposa` sobrescreve o padrão."
```

## trait_fora_de_escopo.rs

```rust
mod som {
    pub trait Tocar {
        fn tocar(&self) -> String;
    }

    pub struct Sino;

    impl Tocar for Sino {
        fn tocar(&self) -> String {
            String::from("dim")
        }
    }
}

fn main() {
    let sino = som::Sino;
    println!("{}", sino.tocar());
}
```

```output
error[E0599]: no method named `tocar` found for struct `Sino` in the current scope
  --> trait_fora_de_escopo.rs:17:25
   |
 3 |         fn tocar(&self) -> String;
   |            ----- the method is available for `Sino` here
...
 6 |     pub struct Sino;
   |     --------------- method `tocar` not found for this struct
...
17 |     println!("{}", sino.tocar());
   |                         ^^^^^ method not found in `Sino`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Tocar` which provides `tocar` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::som::Tocar;
   |

For more information about this error, try `rustc --explain E0599`.
error: could not compile `trait_fora_de_escopo` (bin "trait_fora_de_escopo") due to 1 previous error
```

```notes
17 = "`main` não trouxe a trait para o escopo, então o método não é achado. `use crate::som::Tocar;` resolve."
```

## incidente-metodo-faltando.log

{{quiz:c2-incident-1}}

# Restrições, `where` e `impl Trait`

- Uma restrição como `T: Display` limita um tipo genérico aos tipos que têm a trait.
- `+` junta restrições, e `where` as move para depois da assinatura.
- `impl Trait` nomeia um tipo pelas traits, num argumento ou num tipo de retorno.

## ideia.md

```md
# Restrições, `where` e `impl Trait`
- Uma restrição (bound) diz o que `T` precisa saber fazer: `fn rotulo<T: Display>(valor: T)`. No corpo, `T` só usa o que suas restrições dão. Chame com um tipo sem a trait e a compilação falha.
- Junte restrições com `+`: `T: PartialOrd + Copy`. Limite só o que o corpo usa, porque cada restrição a mais recusa mais chamadores.
- Uma cláusula `where` põe as restrições depois da assinatura. Fica mais legível quando elas são muitas.
- `impl Trait` num argumento, como em `item: &impl Display`, é um atalho para um parâmetro sem nome com essa restrição.
- `impl Trait` no tipo de retorno esconde o tipo concreto: `-> impl Iterator<Item = u32>` promete um iterador e nada mais. A função ainda precisa devolver um único tipo.
- Veja no Lambdaria: `encode<T: Serialize>` e `decode<T: DeserializeOwned>` em `crates/shared/src/protocol.rs` aceitam qualquer mensagem que o serde sabe tratar, e um auxiliar de teste ali usa `where T: Serialize + DeserializeOwned + PartialEq + fmt::Debug`.
- Veja o Rust Book, cap. 10.2.
```

## item_mais_pesado.rs

```rust
use std::fmt::Display;

fn mais_pesado<T: PartialOrd + Copy>(itens: &[T]) -> T {
    let mut melhor = itens[0];
    for &item in itens {
        if item > melhor {
            melhor = item;
        }
    }
    melhor
}

fn rotulo<T>(valor: T, unidade: &str) -> String
where
    T: Display,
{
    format!("{valor} {unidade}")
}

fn mostrar(item: &impl Display) {
    println!("[{item}]");
}

fn pares(limite: u32) -> impl Iterator<Item = u32> {
    (0..limite).filter(|n| n % 2 == 0)
}

fn main() {
    println!("{}", mais_pesado(&[3.5, 9.25, 1.0]));
    println!("{}", mais_pesado(&['q', 'z', 'a']));
    println!("{}", rotulo(70, "kg"));
    mostrar(&"ancora");
    let lista: Vec<u32> = pares(9).collect();
    println!("{lista:?}");
}
```

```output
9.25
z
70 kg
[ancora]
[0, 2, 4, 6, 8]
```

```notes
3 = "Duas restrições juntas com `+`: `PartialOrd` para o `>`, e `Copy` para copiar `itens[0]` para fora da fatia."
13 = "O mesmo tipo de restrição, `T: Display`, movido para uma cláusula `where`."
20 = "`&impl Display` aceita qualquer tipo que implemente `Display`, sem dar nome a `T`."
24 = "O tipo de retorno esconde o tipo do iterador: quem chama só sabe que ele produz `u32`."
29 = "Aqui `T` é um float e na linha seguinte é um `char`: uma função, dois tipos."
```

## display_faltando.rs

```rust
fn faixa<T>(valor: T) -> String {
    format!("== {} ==", valor)
}

fn main() {
    println!("{}", faixa(7));
}
```

```output
error[E0277]: `T` doesn't implement `std::fmt::Display`
 --> display_faltando.rs:2:25
  |
2 |     format!("== {} ==", valor)
  |                 --      ^^^^^ `T` cannot be formatted with the default formatter
  |                 |
  |                 required by this formatting parameter
  |
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider restricting type parameter `T` with trait `Display`
  |
1 | fn faixa<T: std::fmt::Display>(valor: T) -> String {
  |           +++++++++++++++++++

For more information about this error, try `rustc --explain E0277`.
error: could not compile `display_faltando` (bin "display_faltando") due to 1 previous error
```

```notes
2 = "`{}` exige `Display`, mas `T` não promete nada, então a compilação para. O erro sugere acrescentar a restrição a `T`."
```

# `derive` e a regra do órfão

- `#[derive(...)]` faz o compilador escrever impls de traits padrão para você.
- Um `Ord` derivado compara os campos em ordem, e `Eq` e `Hash` precisam concordar.
- A regra do órfão: um `impl` precisa de uma trait ou de um tipo do seu crate.

## ideia.md

```md
# `derive` e a regra do órfão
- `#[derive(Debug, Clone, PartialEq, Eq, Hash, Ord, Default)]` faz o compilador escrever esses impls. Todo campo precisa implementar a trait também.
- `Debug` imprime com `{:?}`, `Clone` dá o `.clone()`, `PartialEq` dá o `==`, e `Default` monta um valor com os padrões.
- `Eq` não tem métodos: promete que a igualdade é total. Um float não é `Eq`, porque NaN é diferente de si mesmo.
- Um `Ord` derivado (junto com `PartialOrd`) compara os campos na ordem em que você os declara. O primeiro campo decide, e o seguinte só desempata.
- `Hash` e `Eq` andam juntos numa chave de `HashMap`. Dois valores `==` precisam ter o mesmo hash. Impls derivados concordam; se escrever um à mão, escreva os dois.
- A regra do órfão: só se implementa uma trait para um tipo se a trait ou o tipo for do seu crate. Um `Display` para `Vec<u8>` a quebra. Embrulhe o vetor num struct seu (um newtype) e implemente a trait nele.
- Veja o Rust Book, cap. 10.2 e 20.2.
```

## distintivo_derives.rs

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Distintivo {
    nivel: u8,
    titulo: String,
}

fn main() {
    let escoteiro = Distintivo { nivel: 2, titulo: String::from("escoteiro") };
    let copia = escoteiro.clone();
    println!("{:?}", escoteiro);
    println!("{}", escoteiro == copia);
    println!("{:?}", Distintivo::default());
    let baixo = Distintivo { nivel: 1, titulo: String::from("zeloso") };
    println!("{}", baixo < escoteiro);
    let mut contagens = HashMap::new();
    contagens.insert(escoteiro, 3);
    println!("{:?}", contagens.get(&copia));
}
```

```output
Distintivo { nivel: 2, titulo: "escoteiro" }
true
Distintivo { nivel: 0, titulo: "" }
true
Some(3)
```

```notes
3 = "Um só `derive` escreve oito impls. Cada um exige que todo campo tenha a trait também."
14 = "`Default` dá 0 e uma `String` vazia."
16 = "`Ord` compara `nivel` primeiro: 1 é menor que 2, então os títulos nem são comparados."
19 = "Uma chave de `HashMap` exige `Eq` e `Hash`. A cópia é `==` ao original, então o `get` a acha."
```

## display_orfao.rs

```rust
use std::fmt;

impl fmt::Display for Vec<u8> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} bytes", self.len())
    }
}

fn main() {
    println!("{}", vec![1u8, 2, 3]);
}
```

```output
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> display_orfao.rs:3:1
  |
3 | impl fmt::Display for Vec<u8> {
  | ^^^^^^^^^^^^^^^^^^^^^^-------
  |                       |
  |                       `Vec` is not defined in the current crate
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead

For more information about this error, try `rustc --explain E0117`.
error: could not compile `display_orfao` (bin "display_orfao") due to 1 previous error
```

```notes
3 = "Nem `Display` nem `Vec` são definidos neste crate, então o `impl` é recusado."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: tipos associados e blanket impls

- Um tipo associado, `type Item;`, é um tipo que cada `impl` escolhe uma vez.
- Uma restrição pode nomeá-lo (`F::Item`) ou fixá-lo (`Iterator<Item = u32>`).
- Um blanket impl dá uma trait a todo tipo com uma restrição, e os impls não podem se sobrepor.

## ideia.md

```md
# Extra: tipos associados e blanket impls
- Uma trait pode declarar um tipo associado: `type Item;`. Cada `impl` o define uma vez, como `type Item = u32;`, e os métodos escrevem `Self::Item`.
- Por que não uma trait genérica, `Fonte<T>`? Um tipo poderia implementar `Fonte<u32>` e `Fonte<String>`, e quem chama teria de dizer qual. Um tipo associado permite uma escolha por tipo, então ninguém precisa escolher.
- Uma restrição pode usá-lo: com `F: Fonte`, o tipo é `F::Item`. Também pode fixá-lo: `Iterator<Item = u32>`. Fora da trait, um `Item` solto não existe.
- Um blanket impl implementa uma trait para todo tipo que cumpre uma restrição: `impl<T: Display> Gritar for T`. A biblioteca padrão tem alguns, como `ToString` para todo tipo `Display`.
- Blanket impls não podem se sobrepor a outros impls. Se `T: Display` já cobre `u8`, um `impl Gritar for u8` à parte falha com E0119, mesmo que você o queira como caso especial.
- A regra do órfão continua valendo. Um blanket impl de uma trait sua é permitido, porque a trait é sua.
- Veja o Rust Book, cap. 20.2.
```

## itens_da_fonte.rs

```rust
trait Fonte {
    type Item;

    fn proximo_item(&mut self) -> Option<Self::Item>;
}

struct Contagem(u32);

struct Palavras(Vec<String>);

impl Fonte for Contagem {
    type Item = u32;

    fn proximo_item(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0 + 1)
    }
}

impl Fonte for Palavras {
    type Item = String;

    fn proximo_item(&mut self) -> Option<String> {
        self.0.pop()
    }
}

fn esvaziar<F: Fonte>(fonte: &mut F) -> Vec<F::Item> {
    let mut todos = Vec::new();
    while let Some(item) = fonte.proximo_item() {
        todos.push(item);
    }
    todos
}

fn main() {
    println!("{:?}", esvaziar(&mut Contagem(3)));
    let palavras = vec![String::from("boi"), String::from("alce")];
    println!("{:?}", esvaziar(&mut Palavras(palavras)));
}
```

```output
[3, 2, 1]
["alce", "boi"]
```

```notes
2 = "A trait declara um tipo associado, e cada impl o escolhe."
12 = "Em `Contagem`, `Item` é `u32`."
24 = "Em `Palavras`, `Item` é `String`."
31 = "`F::Item` é o tipo de item de qualquer fonte que `F` seja: `Vec<u32>` aqui, `Vec<String>` abaixo."
```

## grito_para_todos.rs

```rust
use std::fmt::Display;

trait Gritar {
    fn gritar(&self) -> String;
}

impl<T: Display> Gritar for T {
    fn gritar(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
    }
}

fn main() {
    println!("{}", "ola".gritar());
    println!("{}", 42.gritar());
    println!("{}", 'x'.gritar());
}
```

```output
OLA!
42!
X!
```

```notes
7 = "Um blanket impl: todo tipo que implementa `Display` recebe `gritar`, sem um impl por tipo."
9 = "`to_string` vem de outro blanket impl, o de todo tipo `Display`."
14 = "Um `&str`, um inteiro e um `char` recebem o método."
```

## incidente-impls-em-conflito.log

{{quiz:c5-incident-1}}
