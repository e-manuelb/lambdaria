+++
title = "Trait objects e conversões"
npc = "Mestre Gaspar Tomada"
hello = [
  "Bem-vindo ao Salão das Tomadas. Aqui cada plugue só encaixa numa tomada se falar a mesma trait, e o compilador confere o encaixe antes de ligar qualquer coisa.",
  "Hoje você trata valores pela trait que eles oferecem, escolhe entre um tipo fixo e uma consulta a tabela, descobre quais traits não podem ser usadas assim e converte entre tipos sem surpresas.",
]
after = "Energia ligada, sem faíscas. Você sabe quando esconder um tipo atrás de uma trait, quando mantê-lo, e como convertê-lo com honestidade."

[techniques.generics-first-dyn-for-mixed-lists]
name = "Genéricos primeiro, `dyn` para listas mistas"
desc = "Comece com `<T: Trait>` ou `impl Trait`: o compilador escolhe o código na compilação. Use `Box<dyn Trait>` quando uma lista precisa guardar tipos diferentes, ou quando o tipo só se sabe na execução."

[techniques.keep-dyn-traits-small]
name = "Mantenha pequena a trait `dyn`"
desc = "Uma trait feita para `dyn` deve ter métodos `&self`, sem parâmetros de tipo e sem `Self` no resultado. Deixe os outros atrás de `where Self: Sized`, para ficarem fora da tabela."

[techniques.implement-from-and-get-into]
name = "Implemente `From`, ganhe `Into`"
desc = "Escreva `impl From<A> for B` e o `.into()` vem de graça; nunca escreva `Into` à mão. Use `TryFrom` quando a conversão pode falhar, e aceite `impl AsRef<str>` ou `impl Into<String>` nos parâmetros."
+++

# `dyn Trait`, `Box<dyn Trait>` e `&dyn Trait`

- `dyn Trait` é qualquer tipo que implementa a trait, conhecido na execução.
- Seu tamanho é desconhecido, então fica atrás de um ponteiro: `&dyn`, `Box<dyn>`.
- Um só `Vec<Box<dyn Trait>>` guarda tipos diferentes.

## ideia.md

```md
# `dyn Trait`, `Box<dyn Trait>` e `&dyn Trait`
- `dyn Tomada` significa: algum tipo que implementa `Tomada`, decidido na execução. O tamanho é desconhecido, então ele fica atrás de um ponteiro: `&dyn Tomada`, `Box<dyn Tomada>` (dono, no heap) ou `Rc<dyn Tomada>`.
- Um `Vec<T>` genérico guarda um só tipo. Um `Vec<Box<dyn Tomada>>` guarda uma lâmpada e uma chaleira juntas, porque cada item é só uma caixa que oferece `Tomada`.
- Um ponteiro para `dyn` é um ponteiro gordo: leva o endereço dos dados e o de uma tabela com os métodos da trait (a vtable). Cada chamada procura o método nessa tabela.
- Um `Box<Chaleira>` vira `Box<dyn Tomada>` onde o tipo de destino é conhecido: `let b: Box<dyn Tomada> = Box::new(Chaleira { .. })`.
- Por `dyn Tomada` você alcança só os métodos da trait. Campos e outros métodos do tipo concreto ficam fora de alcance.
- Veja o Rust Book, cap. 18.2.
```

## tomadas.rs

```rust
trait Tomada {
    fn nome(&self) -> String;
    fn volts(&self) -> u32;
}

struct Lampada;

struct Chaleira {
    watts: u32,
}

impl Tomada for Lampada {
    fn nome(&self) -> String {
        String::from("lampada")
    }

    fn volts(&self) -> u32 {
        12
    }
}

impl Tomada for Chaleira {
    fn nome(&self) -> String {
        format!("chaleira {}W", self.watts)
    }

    fn volts(&self) -> u32 {
        230
    }
}

fn rotulo(item: &dyn Tomada) -> String {
    format!("{} a {}V", item.nome(), item.volts())
}

fn por_codigo(codigo: &str) -> Box<dyn Tomada> {
    match codigo {
        "c" => Box::new(Chaleira { watts: 2000 }),
        _ => Box::new(Lampada),
    }
}

fn main() {
    let painel: Vec<Box<dyn Tomada>> = vec![Box::new(Lampada), Box::new(Chaleira { watts: 1500 })];
    for item in &painel {
        println!("{}", rotulo(item.as_ref()));
    }
    println!("{}", rotulo(&Lampada));
    println!("{}", rotulo(por_codigo("c").as_ref()));
}
```

```output
lampada a 12V
chaleira 1500W a 230V
lampada a 12V
chaleira 2000W a 230V
```

```notes
32 = "`&dyn Tomada` empresta qualquer tipo que implementa `Tomada`, e a chamada é resolvida na execução."
36 = "`Box<dyn Tomada>` é dono de um desses valores no heap: cada ramo pode montar um tipo diferente."
44 = "Um só `Vec` guarda uma lâmpada e uma chaleira: tipos diferentes, uma trait."
```

## lista_sem_tamanho.rs

```rust
trait Tomada {
    fn volts(&self) -> u32;
}

struct Lampada;

impl Tomada for Lampada {
    fn volts(&self) -> u32 {
        12
    }
}

fn mostrar(item: dyn Tomada) -> u32 {
    item.volts()
}

fn main() {
    println!("{}", Lampada.volts());
}
```

```output
error[E0277]: the size for values of type `(dyn Tomada + 'static)` cannot be known at compilation time
  --> lista_sem_tamanho.rs:13:18
   |
13 | fn mostrar(item: dyn Tomada) -> u32 {
   |                  ^^^^^^^^^^ doesn't have a size known at compile-time
   |
   = help: the trait `Sized` is not implemented for `(dyn Tomada + 'static)`
help: you can use `impl Trait` as the argument type
   |
13 - fn mostrar(item: dyn Tomada) -> u32 {
13 + fn mostrar(item: impl Tomada) -> u32 {
   |
help: function arguments must have a statically known size, borrowed types always have a known size
   |
13 | fn mostrar(item: &dyn Tomada) -> u32 {
   |                  +

For more information about this error, try `rustc --explain E0277`.
error: could not compile `lista_sem_tamanho` (bin "lista_sem_tamanho") due to 1 previous error
```

```notes
13 = "Um `dyn Tomada` solto não tem tamanho conhecido, então não pode ser parâmetro nem item de `Vec`: ponha-o atrás de um ponteiro, `&dyn Tomada` ou `Box<dyn Tomada>`."
```

## incidente-metodo-nao-encontrado.log

{{quiz:c1-incident-1}}

# Despacho estático vs dinâmico

- Uma chamada genérica é resolvida na compilação: uma cópia do código por tipo.
- Uma chamada `dyn` é resolvida na execução, por uma tabela.
- Escolha pela necessidade: um só tipo, ou uma lista mista.

## ideia.md

```md
# Despacho estático vs dinâmico
- Com `<T: Tomada>` o compilador escreve uma cópia da função para cada tipo usado (monomorfização). A chamada é direta e pode ser inlinada. É o despacho estático.
- Com `&dyn Tomada` há uma só cópia do código, e cada chamada de método passa pela vtable. É o despacho dinâmico: um custo pequeno por chamada, e sem inlining por ali.
- `impl Tomada` num argumento é estático, como um genérico. `-> impl Tomada` esconde um único tipo concreto: todos os ramos devem devolver esse mesmo tipo.
- Para escolher o tipo na execução, devolva `Box<dyn Tomada>`: os ramos podem montar tipos diferentes.
- Comece genérico. Troque por `dyn` quando uma lista precisa guardar tipos mistos, quando o tipo é escolhido na execução, ou quando uma só cópia do código importa mais que a velocidade. Meça antes de culpar o `dyn`.
- Veja o Rust Book, cap. 18.2 e 10.1.
```

## dois_caminhos.rs

```rust
trait Tomada {
    fn volts(&self) -> u32;
}

struct Lampada;

struct Chaleira;

impl Tomada for Lampada {
    fn volts(&self) -> u32 {
        12
    }
}

impl Tomada for Chaleira {
    fn volts(&self) -> u32 {
        230
    }
}

fn soma_estatica<T: Tomada>(itens: &[T]) -> u32 {
    itens.iter().map(|p| p.volts()).sum()
}

fn soma_dinamica(itens: &[Box<dyn Tomada>]) -> u32 {
    itens.iter().map(|p| p.volts()).sum()
}

fn main() {
    let lampadas = [Lampada, Lampada, Lampada];
    println!("{}", soma_estatica(&lampadas));
    let mistas: Vec<Box<dyn Tomada>> = vec![Box::new(Lampada), Box::new(Chaleira)];
    println!("{}", soma_dinamica(&mistas));
    let fina = std::mem::size_of::<&Lampada>();
    let larga = std::mem::size_of::<&dyn Tomada>();
    println!("{}", larga == 2 * fina);
}
```

```output
36
242
true
```

```notes
21 = "Genérica: o compilador escreve uma cópia por tipo, e cada chamada é direta."
25 = "`dyn`: uma só cópia do código; cada chamada a `volts` passa por uma tabela."
30 = "Todos os itens têm o mesmo tipo, então a versão genérica serve."
32 = "Dois tipos numa lista: só a versão `dyn` serve."
35 = "Um ponteiro para `dyn` é duas vezes maior: um ponteiro de dados e um da tabela."
```

## dois_tipos.rs

```rust
trait Tomada {
    fn volts(&self) -> u32;
}

struct Lampada;

struct Chaleira;

impl Tomada for Lampada {
    fn volts(&self) -> u32 {
        12
    }
}

impl Tomada for Chaleira {
    fn volts(&self) -> u32 {
        230
    }
}

fn escolher(grande: bool) -> impl Tomada {
    if grande { Chaleira } else { Lampada }
}

fn main() {
    println!("{}", escolher(true).volts());
}
```

```output
error[E0308]: `if` and `else` have incompatible types
  --> dois_tipos.rs:22:35
   |
22 |     if grande { Chaleira } else { Lampada }
   |                 --------          ^^^^^^^ expected `Chaleira`, found `Lampada`
   |                 |
   |                 expected because of this
   |
help: you could change the return type to be a boxed trait object
   |
21 - fn escolher(grande: bool) -> impl Tomada {
21 + fn escolher(grande: bool) -> Box<dyn Tomada> {
   |
help: if you change the return type to expect trait objects, box the returned expressions
   |
22 |     if grande { Box::new(Chaleira) } else { Box::new(Lampada) }
   |                 +++++++++        +          +++++++++       +

For more information about this error, try `rustc --explain E0308`.
error: could not compile `dois_tipos` (bin "dois_tipos") due to 1 previous error
```

```notes
22 = "`impl Tomada` esconde um só tipo, então os dois ramos devem devolver o mesmo. Para escolher na execução, devolva `Box<dyn Tomada>`."
```

# Compatibilidade com dyn

- Nem toda trait pode ser usada como `dyn`: ela precisa caber numa vtable.
- Um método que devolve `Self` ou tem parâmetros de tipo a impede.
- `where Self: Sized` deixa esse método fora da tabela.

## ideia.md

```md
# Compatibilidade com dyn
- Uma trait é compatível com `dyn` só se uma vtable puder ser montada para ela. Senão, o compilador recusa `dyn Trait` com o erro E0038: "the trait is not dyn compatible".
- O que a impede: um método que devolve `Self` (quem usa um `dyn` não sabe esse tipo), um método com parâmetro de tipo próprio, `async fn`, um método sem receptor `self`, ou uma supertrait `Sized`. `Clone` é o caso clássico.
- Um método que você precisa mas não cabe na tabela pode levar `where Self: Sized`. Ele continua chamável no tipo concreto e some do `dyn`.
- O erro aponta o método: remova-o, marque-o ou mova-o para outra trait.
- Veja no Lambdaria: `IdentityProvider`, em `crates/server/src/auth/provider.rs`, tem um `async fn exchange`, então não é compatível com `dyn`; `sign_in<P: IdentityProvider>`, em `crates/server/src/auth/mod.rs`, é genérico.
- Veja o Rust Book, cap. 18.2.
```

## compativel.rs

```rust
use std::fmt::Display;

trait Carimbo {
    fn rotulo(&self) -> String;

    fn gemeo(&self) -> Self
    where
        Self: Sized;

    fn marcado<T: Display>(&self, marca: T) -> String
    where
        Self: Sized,
    {
        format!("{}#{}", self.rotulo(), marca)
    }
}

struct Lacre(u32);

impl Carimbo for Lacre {
    fn rotulo(&self) -> String {
        format!("lacre {}", self.0)
    }

    fn gemeo(&self) -> Lacre {
        Lacre(self.0)
    }
}

fn main() {
    let carimbos: Vec<Box<dyn Carimbo>> = vec![Box::new(Lacre(1)), Box::new(Lacre(2))];
    for carimbo in &carimbos {
        println!("{}", carimbo.rotulo());
    }
    let lacre = Lacre(7);
    println!("{}", lacre.gemeo().marcado(3));
}
```

```output
lacre 1
lacre 2
lacre 7#3
```

```notes
6 = "Um método que devolve `Self` quebraria o `dyn`, mas `where Self: Sized` o deixa fora da tabela: vale para `Lacre`, não existe em `dyn Carimbo`."
31 = "A trait continua usável como `dyn`: só `rotulo` está na tabela."
36 = "No tipo concreto, os métodos excluídos funcionam normalmente."
```

## incompativel.rs

```rust
trait Carimbo {
    fn rotulo(&self) -> String;

    fn gemeo(&self) -> Self;
}

struct Lacre(u32);

impl Carimbo for Lacre {
    fn rotulo(&self) -> String {
        format!("lacre {}", self.0)
    }

    fn gemeo(&self) -> Lacre {
        Lacre(self.0)
    }
}

fn main() {
    let carimbo: Box<dyn Carimbo> = Box::new(Lacre(1));
    println!("{}", carimbo.rotulo());
}
```

```output
error[E0038]: the trait `Carimbo` is not dyn compatible
  --> incompativel.rs:20:26
   |
20 |     let carimbo: Box<dyn Carimbo> = Box::new(Lacre(1));
   |                          ^^^^^^^ `Carimbo` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> incompativel.rs:4:24
   |
 1 | trait Carimbo {
   |       ------- this trait is not dyn compatible...
...
 4 |     fn gemeo(&self) -> Self;
   |                        ^^^^ ...because method `gemeo` references the `Self` type in its return type
   = help: consider moving `gemeo` to another trait
   = help: only type `Lacre` implements `Carimbo`; consider using it directly instead.

For more information about this error, try `rustc --explain E0038`.
error: could not compile `incompativel` (bin "incompativel") due to 1 previous error
```

```notes
4 = "`gemeo` devolve `Self`, um tipo que `dyn Carimbo` esconde: não é compatível com `dyn`."
```

## incidente-nao-compativel.log

{{quiz:c3-incident-1}}

# `From`/`Into`, `TryFrom` e `AsRef`

- `From` converte sem falhar, e o `Into` vem de graça.
- `TryFrom` converte quando pode falhar e devolve um `Result`.
- `AsRef` e `Into` num parâmetro ampliam o que o chamador pode passar.

## ideia.md

```md
# `From`/`Into`, `TryFrom` e `AsRef`
- `impl From<A> for B` diz como transformar um `A` num `B`, sem falha. O `.into()` então funciona de graça: um impl genérico dá `Into` a todo `From`. Escreva `From`, nunca `Into`.
- `TryFrom<A>` serve à conversão que pode falhar. Tem `type Error`, e `try_from` devolve um `Result`; o `try_into()` vem de graça. Estreitar um inteiro é um caso: `u8::try_from(300)` dá `Err`.
- Conversões que ampliam têm `From`: `u64::from(7u32)`. O compilador recusa `.into()` onde dados poderiam se perder.
- `AsRef<str>` num parâmetro aceita `&str`, `String` e `&String` sem cópia. `Into<String>` aceita qualquer um e monta uma `String` própria, para quando a função guarda o texto.
- O operador `?` também usa `From` para converter um erro no tipo de erro da função.
- Veja o Rust Book, cap. 10.2 e 9.2.
```

## converter.rs

```rust
struct Celsius(f64);

struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Fahrenheit {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

struct Percentual(u8);

impl TryFrom<i32> for Percentual {
    type Error = String;

    fn try_from(n: i32) -> Result<Percentual, String> {
        if (0..=100).contains(&n) {
            Ok(Percentual(n as u8))
        } else {
            Err(format!("{n} nao e um percentual"))
        }
    }
}

fn gritar(texto: impl AsRef<str>) -> String {
    texto.as_ref().to_uppercase()
}

fn saudar(nome: impl Into<String>) -> String {
    let mut completo: String = nome.into();
    completo.push('!');
    completo
}

fn main() {
    let quente: Fahrenheit = Celsius(100.0).into();
    println!("{}", quente.0);
    println!("{}", u64::from(7u32));
    println!("{:?} {:?}", u8::try_from(200i32), u8::try_from(300i32));
    match Percentual::try_from(140) {
        Ok(p) => println!("ok {}", p.0),
        Err(e) => println!("{e}"),
    }
    let boa: Result<Percentual, String> = 55.try_into();
    println!("{:?}", boa.map(|p| p.0));
    println!("{} {}", gritar("kiwi"), gritar(String::from("figo")));
    println!("{} {}", saudar("ana"), saudar(String::from("bo")));
}
```

```output
212
7
Ok(200) Err(TryFromIntError(PosOverflow))
140 nao e um percentual
Ok(55)
KIWI FIGO
ana! bo!
```

```notes
5 = "Escreva `From`: o `.into()` vem de graça, então nunca escreva `Into` à mão."
13 = "`TryFrom` serve a conversão que pode falhar, e `Error` diz como."
25 = "`AsRef<str>` aceita `&str`, `String` e `&String` do mesmo jeito, sem cópia."
29 = "`Into<String>` aceita os dois tipos de texto e monta uma `String` própria."
39 = "Uma conversão que estreita é falível: `300` não cabe num `u8`."
```

## estreitando.rs

```rust
fn main() {
    let grande: i32 = 300;
    let pequeno: u8 = grande.into();
    println!("{pequeno}");
}
```

```output
error[E0277]: the trait bound `u8: From<i32>` is not satisfied
 --> estreitando.rs:3:30
  |
3 |     let pequeno: u8 = grande.into();
  |                              ^^^^ the trait `From<i32>` is not implemented for `u8`
  |
help: `u8` implements trait `From<T>`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/num.rs:119:8
  |
  = note: `From<bool>`
 ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/convert/num.rs:140:0
  |
  = note: in this macro invocation
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ascii/ascii_char.rs:1168:12
  |
  = note: `From<std::ascii::Char>`
 ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ascii/ascii_char.rs:1178:0
  |
  = note: in this macro invocation
  = note: required for `i32` to implement `Into<u8>`
  = note: this error originates in the macro `impl_from_bool` which comes from the expansion of the macro `into_int_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

For more information about this error, try `rustc --explain E0277`.
error: could not compile `estreitando` (bin "estreitando") due to 1 previous error
```

```notes
3 = "Não existe `From<i32>` para `u8`, pois poderia perder dados. `u8::try_from(grande)` é o jeito honesto."
```

## incidente-lugares-errados.log

{{quiz:c4-incident-1}}

# Extra: `Display` vs `Debug`, traits de operadores e `Deref` como herança

- `Display` é para pessoas, `Debug` para programadores.
- Operadores como `+`, `+=` e `[]` são métodos de trait.
- `Deref` é para tipos tipo ponteiro, não para herança.

## ideia.md

```md
# Extra: `Display` vs `Debug`, traits de operadores e `Deref` como herança
- `Display` (`{}`) é o texto para o usuário: você o escreve à mão. `Debug` (`{:?}`, e `{:#?}` para formatar bonito) é para o programador: costuma ser derivado. `Display` também dá `to_string()`.
- Operadores são traits em `std::ops`: `Add` para `+`, `AddAssign` para `+=`, `Neg` para `-x`, `Index` para `[]`. Cada uma tem um tipo `Output` quando o resultado não é a entrada. `PartialEq` e `PartialOrd` dão `==` e `<`.
- `Deref` é para ponteiros inteligentes como `Box` e `Rc`: permite que `*p` e `&Invólucro` alcancem o valor de dentro (deref coercion).
- Usar `Deref` para imitar herança (`impl Deref for Oficial { type Target = Socio }`) faz `oficial.ola()` funcionar, mas nada é herdado. `Oficial` não implementa `Saudar`, um método em `Oficial` não é uma sobrescrita, e uma função que recebe `&Socio` ainda chama a versão de `Socio`. Use composição e escreva os métodos, ou uma trait.
- Veja o Rust Book, cap. 20.2 e 15.2.
```

## mostrar_e_somar.rs

```rust
use std::fmt;
use std::ops::{Add, AddAssign, Index, Neg};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Moeda {
    centavos: i64,
}

impl fmt::Display for Moeda {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sinal = if self.centavos < 0 { "-" } else { "" };
        write!(f, "{sinal}{}.{:02}", self.centavos.abs() / 100, self.centavos.abs() % 100)
    }
}

impl Add for Moeda {
    type Output = Moeda;

    fn add(self, outra: Moeda) -> Moeda {
        Moeda { centavos: self.centavos + outra.centavos }
    }
}

impl AddAssign for Moeda {
    fn add_assign(&mut self, outra: Moeda) {
        self.centavos += outra.centavos;
    }
}

impl Neg for Moeda {
    type Output = Moeda;

    fn neg(self) -> Moeda {
        Moeda { centavos: -self.centavos }
    }
}

struct Carteira(Vec<Moeda>);

impl Index<usize> for Carteira {
    type Output = Moeda;

    fn index(&self, posicao: usize) -> &Moeda {
        &self.0[posicao]
    }
}

fn main() {
    let a = Moeda { centavos: 1250 };
    let b = Moeda { centavos: 399 };
    println!("{}", a + b);
    println!("{:?}", a);
    let mut c = a;
    c += b;
    println!("{c} {}", c == a + b);
    println!("{}", -b);
    let carteira = Carteira(vec![a, b]);
    println!("{}", carteira[1]);
    println!("{a:#?}");
}
```

```output
16.49
Moeda { centavos: 1250 }
16.49 true
-3.99
3.99
Moeda {
    centavos: 1250,
}
```

```notes
9 = "`Display` é para pessoas e sempre escrito à mão; `Debug`, na linha 4, é para programadores e pode ser derivado."
16 = "`a + b` chama `Add::add`: um operador é um método de trait."
24 = "`+=` tem a própria trait, `AddAssign`."
58 = "`carteira[1]` chama `Index::index`."
```

## heranca.rs

```rust
use std::ops::Deref;

trait Saudar {
    fn ola(&self) -> String;
}

struct Socio {
    nome: String,
}

impl Saudar for Socio {
    fn ola(&self) -> String {
        format!("oi, {}", self.nome)
    }
}

struct Oficial {
    socio: Socio,
    posto: u8,
}

impl Deref for Oficial {
    type Target = Socio;

    fn deref(&self) -> &Socio {
        &self.socio
    }
}

fn acolher<T: Saudar>(quem: &T) -> String {
    quem.ola()
}

fn main() {
    let chefe = Oficial { socio: Socio { nome: String::from("Ines") }, posto: 2 };
    println!("{} {}", chefe.posto, chefe.ola());
    println!("{}", acolher(&chefe));
}
```

```output
error[E0277]: the trait bound `Oficial: Saudar` is not satisfied
  --> heranca.rs:37:28
   |
37 |     println!("{}", acolher(&chefe));
   |                    ------- ^^^^^^ unsatisfied trait bound
   |                    |
   |                    required by a bound introduced by this call
   |
help: the trait `Saudar` is not implemented for `Oficial`
  --> heranca.rs:17:1
   |
17 | struct Oficial {
   | ^^^^^^^^^^^^^^
help: the trait `Saudar` is implemented for `Socio`
  --> heranca.rs:11:1
   |
11 | impl Saudar for Socio {
   | ^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `acolher`
  --> heranca.rs:30:15
   |
30 | fn acolher<T: Saudar>(quem: &T) -> String {
   |               ^^^^^^ required by this bound in `acolher`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `heranca` (bin "heranca") due to 1 previous error
```

```notes
22 = "`Deref` faz `chefe.ola()` funcionar, e parece herança. Não é."
37 = "`Oficial` não é `Saudar`: a trait não é herdada, então o limite falha."
```

## armadilha.rs

{{quiz:c5-trap-1}}
