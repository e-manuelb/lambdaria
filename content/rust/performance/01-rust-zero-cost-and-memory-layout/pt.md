+++
title = "Abstrações de custo zero e layout de memória"
npc = "Mestre Ambrósio Arrimo"
hello = [
  "Bem-vindo ao Cais do Arrimo. Aqui nada embarca no palpite: eu meço cada caixote, conto cada vão entre dois barris, e o meu livro de tálias lembra de cada viagem que zarpou meio vazia porque alguém embalou ar.",
  "Hoje você aprende quanto um genérico custa de verdade, que tamanho os seus tipos têm e por quê, onde o Rust esconde uma marca de graça e como impedir que um `Vec` se mude de casa várias vezes.",
]
after = "Bem arrimado. Você sabe quanto cada tipo pesa e quanto custa cada chamada, e nenhum buffer seu vai ser mandado mudar duas vezes."

[techniques.static-dispatch-on-the-hot-path]
name = "Use genéricos no caminho quente"
desc = "Um genérico `T: Trait` é compilado uma vez por tipo, então cada chamada é direta e pode virar inline. Num caminho quente cujo tipo é conhecido onde você escreve, prefira-o. Deixe `dyn Trait` para a coleção que precisa misturar tipos, onde a chamada pela vtable é o preço."

[techniques.box-the-rare-large-variant]
name = "Ponha num `Box` a variante grande e rara"
desc = "Todo valor de um enum tem o tamanho da sua maior variante. Quando uma variante é grande e rara, ponha os dados dela num `Box`: o enum encolhe para o tamanho de um ponteiro, e os dados grandes só existem quando essa variante existe."

[techniques.order-repr-c-fields-by-size]
name = "Ordene os campos de `repr(C)` do maior ao menor"
desc = "`#[repr(C)]` mantém os campos na ordem escrita, então um campo pequeno antes de um grande custa preenchimento. Ordene do maior alinhamento ao menor, ou deixe o layout padrão, que o compilador reordena por você, a menos que o C exija a ordem."

[techniques.lean-on-niches]
name = "Use nichos, não marcas"
desc = "Uma referência, um `Box` ou um inteiro `NonZero` tem um valor que nunca guarda, então o `Option` dele não precisa de byte extra. Para dizer \"nada aqui\", use `Option<&T>`, `Option<Box<T>>` ou `Option<NonZeroU32>` em vez de uma sentinela como 0 ou de um campo `bool` à parte."

[techniques.reserve-capacity-up-front]
name = "Reserve a capacidade de antemão"
desc = "Quando você sabe, ou consegue estimar, quantos itens um `Vec` vai guardar, crie-o com `Vec::with_capacity(n)`. Ele toma um bloco só de uma vez, enquanto crescer por `push` aloca, copia e libera de novo a cada duplicação."

[techniques.reuse-buffers-with-clear]
name = "Reaproveite buffers com `clear`"
desc = "Um buffer que é enchido de novo a cada rodada de um laço deve ser criado uma vez, fora dele. O `clear()` descarta os elementos e mantém o bloco, então a rodada seguinte faz `push` sem pedir nada ao alocador, em vez de montar um `Vec` novo a cada vez."

[techniques.keep-the-generic-shell-thin]
name = "Mantenha fina a casca genérica"
desc = "Uma função genérica é construída de novo para cada tipo, então um corpo longo custa tempo de compilação e tamanho de binário uma vez por tipo. Converta na borda (`as_ref()`, `into()`) e passe o trabalho de verdade a uma função comum, compilada uma só vez."
+++

# Genéricos e `dyn`: quem paga pela chamada

- Uma função genérica é compilada uma vez para cada tipo com que é usada: isso é a monomorfização.
- A chamada a uma cópia é direta e pode virar inline; a chamada por `dyn` passa por uma tabela de métodos.
- Use um genérico quando o tipo é conhecido onde você escreve o código, e `dyn` quando uma coleção precisa misturar tipos.

## ideia.md

```md
# Genéricos e `dyn`: quem paga pela chamada
- Uma função genérica é compilada uma vez para cada tipo concreto com que é usada. Isso é a monomorfização: o compilador escreve uma cópia para `Saca` e outra para `Barril`.
- A chamada a uma cópia é direta, então o otimizador pode fazê-la inline. A abstração não custa nada na execução, só tamanho de código: mais tipos, mais cópias.
- Um `dyn Carga` esconde o tipo. Uma referência a ele é um ponteiro gordo: o endereço do valor e o endereço de uma tabela de métodos, a vtable. Cada chamada lê a tabela, então não pode virar inline.
- Use um genérico quando o tipo é conhecido onde você escreve o código, sobretudo num caminho quente. Use `dyn` quando uma coleção precisa guardar tipos diferentes. Os tamanhos aqui valem para uma máquina de 64 bits.
- Veja no Lambdaria: o `search` em `crates/shared/src/path.rs` recebe a estimativa como `impl Fn(TilePos) -> Option<usize>`. O `find_path` e o `crates/shared/src/walk.rs` passam closures diferentes, então existem duas cópias do `search`.
- Veja o Rust Book, cap. 10 (genéricos) e cap. 18 (objetos de trait).
```

## estatico_ou_dyn.rs

```rust
use std::mem::size_of;

trait Carga {
    fn peso(&self) -> u32;
}

struct Saca(u32);
struct Barril(u32);

impl Carga for Saca {
    fn peso(&self) -> u32 {
        self.0
    }
}

impl Carga for Barril {
    fn peso(&self) -> u32 {
        self.0 * 2
    }
}

fn total_generico<T: Carga>(itens: &[T]) -> u32 {
    itens.iter().map(|item| item.peso()).sum()
}

fn total_dyn(itens: &[Box<dyn Carga>]) -> u32 {
    itens.iter().map(|item| item.peso()).sum()
}

fn main() {
    let sacas = [Saca(10), Saca(20), Saca(5)];
    let barris = [Barril(7), Barril(8)];
    println!("sacas: {}", total_generico(&sacas));
    println!("barris: {}", total_generico(&barris));

    let misto: Vec<Box<dyn Carga>> = vec![Box::new(Saca(10)), Box::new(Barril(7))];
    println!("misto: {}", total_dyn(&misto));

    println!("&Saca tem {} bytes", size_of::<&Saca>());
    println!("&dyn Carga tem {} bytes", size_of::<&dyn Carga>());
}
```

```output
sacas: 35
barris: 30
misto: 24
&Saca tem 8 bytes
&dyn Carga tem 16 bytes
```

```notes
22 = "Uma cópia para `Saca`, outra para `Barril`: cada chamada é direta."
26 = "Uma cópia para qualquer `Carga`: cada chamada passa pela vtable."
36 = "Só o `dyn` deixa uma lista guardar os dois tipos."
40 = "Um ponteiro gordo: endereço mais vtable, 16 bytes."
```

## uma_copia_por_tipo.rs

```rust
use std::any::type_name;
use std::mem::size_of;

fn descreve<T>(_valor: &T) {
    println!("{}: {} bytes", type_name::<T>(), size_of::<T>());
}

fn main() {
    descreve(&7u8);
    descreve(&7u64);
    descreve(&(1u8, 2u32));
    descreve(&"âncora");
}
```

```output
u8: 1 bytes
u64: 8 bytes
(u8, u32): 8 bytes
&str: 16 bytes
```

```notes
4 = "O `T` é preenchido uma vez por tipo usado."
12 = "A quarta chamada faz a quarta cópia."
```

## incidente-mixagem.log

{{quiz:c1-incident-1}}

# Tamanho, alinhamento e preenchimento

- `size_of` dá os bytes de um tipo e `align_of` o múltiplo que o seu endereço deve ter.
- O preenchimento tapa os vãos entre campos; o `repr(C)` fixa a ordem, o layout padrão reordena para desperdiçar menos.
- Um enum tem o tamanho da sua maior variante, então uma variante grande engorda todo valor.

## ideia.md

```md
# Tamanho, alinhamento e preenchimento
- `size_of::<T>()` é o número de bytes que um `T` ocupa, e `align_of::<T>()` o seu alinhamento: o endereço de um `T` precisa ser múltiplo dele.
- Um tamanho é múltiplo do alinhamento, então os elementos de um array continuam alinhados. Os vãos entre campos são preenchimento, bytes que não carregam nada: `Misto` guarda 5 bytes de dados e ocupa 8.
- O layout padrão deixa o Rust reordenar os campos para desperdiçar menos. O `#[repr(C)]` mantém a ordem escrita, como o C, o que o FFI exige e pode custar preenchimento: ponha os maiores campos primeiro. O `offset_of!` mostra onde cada campo está.
- Um enum é tão grande quanto a sua maior variante mais uma etiqueta, e todo valor paga isso, até um `Tique`. Ponha os dados de uma variante grande e rara num `Box` e o enum encolhe para um ponteiro.
- Veja no Lambdaria: o `Cost` em `crates/shared/src/path.rs` tem três campos `usize`: sem preenchimento, 24 bytes.
- Veja o Rust Book, cap. 20.3 (tipos avançados, incluindo tipos de tamanho desconhecido).
```

## tamanhos.rs

```rust
use std::mem::{align_of, size_of};

#[allow(dead_code)]
struct Ponto {
    x: u16,
    y: u16,
}

#[allow(dead_code)]
struct Misto {
    marca: u8,
    contagem: u32,
}

fn mostra<T>(nome: &str) {
    println!("{nome}: tamanho {}, alinhamento {}", size_of::<T>(), align_of::<T>());
}

fn main() {
    mostra::<u8>("u8");
    mostra::<u32>("u32");
    mostra::<u64>("u64");
    mostra::<Ponto>("Ponto");
    mostra::<Misto>("Misto");
    mostra::<[u16; 5]>("[u16; 5]");
}
```

```output
u8: tamanho 1, alinhamento 1
u32: tamanho 4, alinhamento 4
u64: tamanho 8, alinhamento 8
Ponto: tamanho 4, alinhamento 2
Misto: tamanho 8, alinhamento 4
[u16; 5]: tamanho 10, alinhamento 2
```

```notes
23 = "Dois `u16`: tamanho 4, alinhamento 2."
24 = "5 bytes de dados, mas o alinhamento 4 faz o tamanho ser 8."
```

## ordem_dos_campos.rs

```rust
use std::mem::{offset_of, size_of};

#[allow(dead_code)]
struct Livre {
    a: u8,
    b: u32,
    c: u8,
    d: u16,
}

#[allow(dead_code)]
#[repr(C)]
struct Fixa {
    a: u8,
    b: u32,
    c: u8,
    d: u16,
}

fn main() {
    println!("os campos somam {} bytes", 1 + 4 + 1 + 2);
    println!("Livre: {} bytes", size_of::<Livre>());
    println!("Fixa: {} bytes", size_of::<Fixa>());
    println!("deslocamentos de Fixa: a={} b={} c={} d={}",
        offset_of!(Fixa, a),
        offset_of!(Fixa, b),
        offset_of!(Fixa, c),
        offset_of!(Fixa, d));
}
```

```output
os campos somam 8 bytes
Livre: 8 bytes
Fixa: 12 bytes
deslocamentos de Fixa: a=0 b=4 c=8 d=10
```

```notes
12 = "O `repr(C)` mantém a ordem escrita."
22 = "Reordenada pelo compilador: sem preenchimento."
23 = "1 + 3 de preenchimento + 4 + 1 + 1 de preenchimento + 2 = 12."
```

## tamanho_do_enum.rs

```rust
use std::mem::size_of;

#[allow(dead_code)]
enum Evento {
    Tique,
    Tecla(char),
    Redimensiona { largura: u32, altura: u32 },
    Cola([u64; 6]),
}

#[allow(dead_code)]
enum EventoMagro {
    Tique,
    Tecla(char),
    Redimensiona { largura: u32, altura: u32 },
    Cola(Box<[u64; 6]>),
}

fn main() {
    println!("Evento: {} bytes", size_of::<Evento>());
    println!("EventoMagro: {} bytes", size_of::<EventoMagro>());
    println!("100 eventos: {} bytes", size_of::<[Evento; 100]>());
    println!("100 eventos magros: {} bytes", size_of::<[EventoMagro; 100]>());
}
```

```output
Evento: 56 bytes
EventoMagro: 16 bytes
100 eventos: 5600 bytes
100 eventos magros: 1600 bytes
```

```notes
8 = "A maior variante dá o tamanho: 48 + etiqueta, arredondado para 56."
16 = "Um `Box` é um ponteiro: o enum encolhe para 16."
22 = "Cem eventos pagam isso cem vezes."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Nichos: a marca de graça

- Um nicho é um padrão de bits que um tipo nunca guarda, como uma referência nula ou um `bool` valendo 2.
- O `Option` guarda o seu `None` num nicho quando há um, então `Option<&T>` e `Option<Box<T>>` não custam byte extra.
- Um tipo sem valor sobrando, como `u32`, faz o `Option` acrescentar uma etiqueta, arredondada ao alinhamento.

## ideia.md

```md
# Nichos: a marca de graça
- Alguns padrões de bits nunca são um valor válido de um tipo: uma referência ou um `Box` nunca é nulo, um `bool` só vale 0 ou 1, um `NonZeroU32` nunca é 0. Cada padrão sobrando é um nicho.
- O `Option<T>` precisa de um lugar para escrever "nada". Quando o `T` tem um nicho, o `None` vai para lá: o endereço nulo em `Option<&T>` e `Option<Box<T>>`, e a opção não custa byte.
- Um tipo sem valor sobrando, como `u32`, faz o `Option` acrescentar uma etiqueta, arredondada pelo alinhamento: `Option<u32>` tem 8 bytes, `Option<NonZeroU32>` tem 4.
- Os nichos se aninham: `Option<Option<bool>>` cabe num byte. A linguagem promete o caso do endereço nulo para referências, `Box` e os tipos `NonZero`; no `bool` vale hoje, sem promessa.
- Para dizer "nada aqui", prefira esses tipos a uma sentinela como 0 ou a um `bool` à parte.
- Veja no Lambdaria: o `State` em `crates/shared/src/path.rs` guarda `heading: Option<Dir>`. O `Dir` tem oito variantes num byte: sobra valor para o `None`.
```

## nichos.rs

```rust
use std::mem::size_of;
use std::num::NonZeroU32;

fn main() {
    println!("&u32: {}", size_of::<&u32>());
    println!("Option<&u32>: {}", size_of::<Option<&u32>>());
    println!("Box<u32>: {}", size_of::<Box<u32>>());
    println!("Option<Box<u32>>: {}", size_of::<Option<Box<u32>>>());
    println!("u32: {}", size_of::<u32>());
    println!("Option<u32>: {}", size_of::<Option<u32>>());
    println!("NonZeroU32: {}", size_of::<NonZeroU32>());
    println!("Option<NonZeroU32>: {}", size_of::<Option<NonZeroU32>>());
    println!("bool: {}", size_of::<bool>());
    println!("Option<bool>: {}", size_of::<Option<bool>>());
    println!("Option<Option<bool>>: {}", size_of::<Option<Option<bool>>>());
}
```

```output
&u32: 8
Option<&u32>: 8
Box<u32>: 8
Option<Box<u32>>: 8
u32: 4
Option<u32>: 8
NonZeroU32: 4
Option<NonZeroU32>: 4
bool: 1
Option<bool>: 1
Option<Option<bool>>: 1
```

```notes
6 = "O `None` é o endereço nulo: nenhum byte extra."
10 = "Sem valor sobrando: uma etiqueta é acrescentada, arredondada para 8."
12 = "Nunca é 0, então o `None` usa o 0: 4 bytes."
15 = "O `bool` tem 254 padrões sobrando: cabem dois níveis."
```

## estado_com_direcao.rs

```rust
use std::mem::size_of;

#[allow(dead_code)]
enum Dir {
    Cima,
    Esquerda,
    Direita,
    Baixo,
    CimaEsquerda,
    CimaDireita,
    BaixoEsquerda,
    BaixoDireita,
}

#[allow(dead_code)]
struct Casa {
    x: u16,
    y: u16,
}

#[allow(dead_code)]
struct Estado {
    em: Casa,
    direcao: Option<Dir>,
}

#[allow(dead_code)]
struct Custo {
    comprimento: usize,
    curvas: usize,
    retas_cedo: usize,
}

fn main() {
    println!("Dir: {}", size_of::<Dir>());
    println!("Option<Dir>: {}", size_of::<Option<Dir>>());
    println!("Estado: {}", size_of::<Estado>());
    println!("Option<Estado>: {}", size_of::<Option<Estado>>());
    println!("Custo: {}", size_of::<Custo>());
    println!("Option<Custo>: {}", size_of::<Option<Custo>>());
}
```

```output
Dir: 1
Option<Dir>: 1
Estado: 6
Option<Estado>: 6
Custo: 24
Option<Custo>: 32
```

```notes
24 = "Oito variantes em um byte: o `None` ocupa um valor sobrando."
40 = "Inteiros comuns não têm valor sobrando: uma palavra inteira é acrescentada."
```

# Alocações: o crescimento do `Vec` e o `with_capacity`

- Um `Vec` guarda os itens num bloco do heap; `capacity()` diz quantos cabem.
- Um `push` com o bloco cheio aloca um bloco maior, copia tudo e libera o antigo.
- O `with_capacity` toma o bloco de uma vez, e o `clear` o mantém.

## ideia.md

```md
# Alocações: o crescimento do `Vec` e o `with_capacity`
- Um `Vec` é um ponteiro, um comprimento e uma capacidade. Os itens ficam num bloco do heap, e `capacity()` é quantos cabem antes de ele encher.
- Quando o `push` encontra o bloco cheio, o `Vec` pede um maior, copia os itens e libera o antigo: uma realocação. O crescimento é geométrico, então empurrar é barato na média, mas cada passo é uma alocação mais uma cópia. Os passos (aqui 4, 8, 16, 32) não são uma promessa.
- Se você sabe quantos itens virão, diga: `Vec::with_capacity(n)` toma um bloco com lugar para pelo menos `n`, e nada cresce. O `collect` faz o mesmo quando o iterador informa o comprimento.
- Um buffer enchido a cada rodada de um laço pode ser reaproveitado. O `clear()` descarta os itens mas mantém o bloco; o `shrink_to_fit` o devolve.
- Veja no Lambdaria: no `search`, em `crates/shared/src/path.rs`, `cost` e `came_from` são criados com `vec![None; states]`: um bloco cada, dimensionado uma vez e nunca ampliado durante a busca.
```

## crescimento_do_vec.rs

```rust
fn main() {
    let mut lista: Vec<u32> = Vec::new();
    println!("início: len {}, capacity {}", lista.len(), lista.capacity());
    let mut vista = lista.capacity();
    for n in 1..=20 {
        lista.push(n);
        if lista.capacity() != vista {
            vista = lista.capacity();
            println!("len {:2}: a capacity agora é {}", lista.len(), vista);
        }
    }
}
```

```output
início: len 0, capacity 0
len  1: a capacity agora é 4
len  5: a capacity agora é 8
len  9: a capacity agora é 16
len 17: a capacity agora é 32
```

```notes
9 = "Só os `push` que mudaram a capacity imprimem: uma duplicação a cada vez."
```

## com_capacidade.rs

```rust
fn enche(mut lista: Vec<u32>, quantos: u32) -> (usize, usize) {
    let mut vista = lista.capacity();
    let mut crescimentos = 0;
    for n in 0..quantos {
        lista.push(n);
        if lista.capacity() != vista {
            vista = lista.capacity();
            crescimentos += 1;
        }
    }
    (crescimentos, lista.capacity())
}

fn main() {
    let (crescimentos, capacidade) = enche(Vec::new(), 100);
    println!("Vec::new(): {crescimentos} crescimentos, capacity {capacidade}");

    let (crescimentos, capacidade) = enche(Vec::with_capacity(100), 100);
    println!("with_capacity(100): {crescimentos} crescimentos, capacity {capacidade}");

    let coletado: Vec<u32> = (0..100).collect();
    println!("collect: capacity {}", coletado.capacity());
}
```

```output
Vec::new(): 6 crescimentos, capacity 128
with_capacity(100): 0 crescimentos, capacity 100
collect: capacity 100
```

```notes
18 = "Um bloco para 100 itens, tomado de uma vez."
```

## reaproveita_buffer.rs

```rust
fn main() {
    let mut balde: Vec<u32> = Vec::with_capacity(8);
    let primeiro = balde.as_ptr();

    for rodada in 1..=3 {
        for n in 0..8 {
            balde.push(n * rodada);
        }
        println!("rodada {rodada}: len {}, capacity {}", balde.len(), balde.capacity());
        balde.clear();
        println!("limpo: len {}, capacity {}", balde.len(), balde.capacity());
    }
    println!("o mesmo bloco o tempo todo: {}", balde.as_ptr() == primeiro);

    balde.shrink_to_fit();
    println!("depois de shrink_to_fit: capacity {}", balde.capacity());
}
```

```output
rodada 1: len 8, capacity 8
limpo: len 0, capacity 8
rodada 2: len 8, capacity 8
limpo: len 0, capacity 8
rodada 3: len 8, capacity 8
limpo: len 0, capacity 8
o mesmo bloco o tempo todo: true
depois de shrink_to_fit: capacity 0
```

```notes
10 = "O `clear` esvazia o `Vec` mas mantém o bloco."
13 = "O mesmo bloco nas três rodadas (o endereço nunca é impresso)."
15 = "Vazio, então o bloco inteiro é devolvido."
```

## incidente-realocacao.log

{{quiz:c4-incident-1}}

# Extra: inline e o custo dos genéricos na compilação

- O inline cola o corpo de uma função no chamador, e o otimizador passa a enxergar através da chamada.
- Os atributos `inline` são dicas: nunca mudam o que o programa imprime.
- Cada cópia de um genérico custa tempo de compilação e tamanho de binário, então mantenha fina a casca genérica.

## ideia.md

```md
# Extra: inline e o custo dos genéricos na compilação
- Inline é o compilador colar o corpo de uma função no lugar que a chama. Ele elimina a chamada e, sobretudo, deixa o otimizador enxergar através da fronteira, então uma função minúscula pode derreter. O compilador decide sozinho na maioria dos casos, e em geral acerta.
- Os atributos são dicas. `#[inline]` oferece uma função, `#[inline(always)]` insiste, `#[inline(never)]` proíbe. Eles nunca mudam o que o programa imprime, como mostra o primeiro exemplo: o mesmo total sob qualquer dica.
- O `#[inline]` importa sobretudo para uma função pequena e não genérica de uma biblioteca, chamada de outro crate: sem ele o compilador de quem chama não enxerga o corpo. Uma função genérica é sempre visível a quem chama, já que ele constrói a cópia. Não espalhe `inline(always)` sem medir: forçar uma função grande em todo lugar incha o código e pode deixá-lo mais lento.
- Os genéricos também custam na compilação. Cada cópia é código que o compilador precisa traduzir e otimizar, então um corpo genérico longo usado com muitos tipos deixa a compilação lenta e o binário maior.
- A saída é uma casca fina. A função genérica só converte na borda, aqui com `as_ref()`, e chama uma função comum que guarda o trabalho de verdade, compilada uma vez. O segundo exemplo imprime uma linha por cópia da casca, e a função interna continua sendo uma só.
- Para ver para onde vai o tempo de compilação, `cargo build --timings` escreve um relatório HTML com o tempo de cada crate.
- Veja no Lambdaria: o `search` em `crates/shared/src/path.rs` é longo e genérico, com dois chamadores, então existem duas cópias de uma função grande. É um preço pago de propósito, pela velocidade da busca quente.
```

## dicas_de_inline.rs

```rust
#[inline(always)]
fn quadrado(n: u32) -> u32 {
    n * n
}

#[inline(never)]
fn cubo(n: u32) -> u32 {
    n * n * n
}

#[inline]
fn metade(n: u32) -> u32 {
    n / 2
}

fn main() {
    let mut total = 0;
    for n in 1..=10 {
        total += quadrado(n) + cubo(n) + metade(n);
    }
    println!("total: {total}");
}
```

```output
total: 3435
```

```notes
1 = "Insiste que `quadrado` seja colado nos seus chamadores."
6 = "O `cubo` continua sempre uma chamada de verdade."
11 = "A `metade` só é oferecida; o compilador escolhe."
21 = "O mesmo total sob qualquer dica: o inline muda a velocidade, nunca o resultado."
```

## casca_fina.rs

```rust
use std::any::type_name;

fn grita_interna(texto: &str) -> String {
    format!("{}!", texto.trim().to_uppercase())
}

fn grita<T: AsRef<str>>(texto: T) -> String {
    println!("casca para {}", type_name::<T>());
    grita_interna(texto.as_ref())
}

fn main() {
    println!("{}", grita("ôoh do navio"));
    println!("{}", grita(String::from(" terra à vista ")));
    println!("{}", grita(Box::<str>::from("levantar âncora")));
}
```

```output
casca para &str
ÔOH DO NAVIO!
casca para alloc::string::String
TERRA À VISTA!
casca para alloc::boxed::Box<str>
LEVANTAR ÂNCORA!
```

```notes
3 = "O trabalho de verdade, não genérico: compilado uma vez."
7 = "A casca: uma cópia minúscula para cada `T`."
9 = "Converte para `&str` na borda e chama a função comum."
8 = "Uma linha por cópia: três tipos, três cascas."
```

## incidente-tamanho.log

{{quiz:c5-incident-1}}
