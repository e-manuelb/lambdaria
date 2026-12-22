+++
title = "Iteradores e closures"
npc = "Mestra Dalva Esteira"
hello = [
  "Bem-vindo ao Salão da Esteira. Aqui nada se move até alguém puxar a correia, e cada item passa por todas as estações antes de o próximo começar.",
  "Hoje você escreve funções pequenas na hora, percorre uma coleção item a item, encadeia adaptadores e deixa o collect dobrar o resultado no formato que você quer.",
]
after = "Correia parada, prateleiras cheias. Você sabe que uma cadeia não faz nada até alguém puxá-la, e o que pedir no fim."

[techniques.give-every-chain-a-consumer]
name = "Dê um consumidor a toda cadeia"
desc = "Termine uma cadeia de iterador com um consumidor, como `collect`, `sum`, `count` ou um laço `for`. Adaptadores como `map` e `filter` só descrevem o trabalho, então uma cadeia sem consumidor não executa nada, e o compilador avisa."

[techniques.collect-into-result-to-keep-errors]
name = "Colete em `Result` para não perder erros"
desc = "Quando cada passo pode falhar, colete em `Result<Vec<_>, _>`: você recebe todos os valores ou o primeiro erro. Não descarte falhas com `filter_map(|r| r.ok())`, a menos que perdê-las seja o objetivo."

[techniques.move-when-the-closure-outlives]
name = "`move` quando a closure vive mais que o escopo"
desc = "Uma closure devolvida, guardada ou enviada a uma thread não pode emprestar locais que vão sumir. Escreva `move` para que ela seja dona do que usa. Num parâmetro, peça o limite mais folgado que serve: `FnOnce`, depois `FnMut`, depois `Fn`."
+++

# Closures e capturas

- Uma closure é uma função pequena escrita na hora, `|x| x + 1`.
- Ela pode usar variáveis do escopo ao redor: ela as captura.
- `Fn`, `FnMut` e `FnOnce` dizem como ela as usa.

## ideia.md

```md
# Closures e capturas
- Uma closure é uma função sem nome: `|preco| preco + taxa`.
- Ela pode usar variáveis do escopo ao redor, e captura cada uma do jeito mais leve que funciona: empréstimo compartilhado para ler, mutável para alterar, move para consumir.
- `move` antes das barras move todas as capturas para dentro. Uma closure devolvida, guardada ou enviada a uma thread precisa dele: os locais emprestados já teriam sumido.
- `Fn` só lê o que capturou, então roda quantas vezes quiser. `FnMut` pode alterar, e ainda roda várias vezes. `FnOnce` consome algo, então roda uma vez.
- A closure que não consome nada também é `FnMut`; a que não altera nada também é `Fn`. Peça o limite mais folgado: `impl FnOnce` aceita mais closures, `impl Fn` menos.
- Veja no Lambdaria: `run`, em `crates/content/src/run/mod.rs`, recebe `on_result: impl FnMut(&Example, &Verdict)` e a chama depois de cada exemplo.
- Veja o Rust Book, cap. 13.1.
```

## taxa_da_feira.rs

```rust
fn aplicar_duas_vezes(valor: i32, passo: impl Fn(i32) -> i32) -> i32 {
    passo(passo(valor))
}

fn repetir(vezes: u32, mut acao: impl FnMut()) {
    for _ in 0..vezes {
        acao();
    }
}

fn encerrar(acao: impl FnOnce() -> String) -> String {
    acao()
}

fn somador(extra: i32) -> impl Fn(i32) -> i32 {
    move |n| n + extra
}

fn main() {
    let taxa = 3;
    println!("{}", aplicar_duas_vezes(10, |preco| preco + taxa));
    let mut vendido = 0;
    repetir(4, || vendido += 5);
    println!("{vendido}");
    let senha = String::from("barraca 12");
    println!("{}", encerrar(move || senha + " fechada"));
    let soma_taxa = somador(7);
    println!("{} {}", soma_taxa(1), soma_taxa(2));
}
```

```output
16
20
barraca 12 fechada
8 9
```

```notes
1 = "`Fn` só lê, então `passo` pode ser chamada duas vezes."
5 = "`FnMut` pode alterar o que capturou, então o parâmetro é `mut`."
11 = "`FnOnce` roda uma vez: pode consumir o que capturou."
16 = "`move` entrega `extra` à closure, que vive mais que esta função."
```

## chamada_dupla.rs

```rust
fn main() {
    let aviso = String::from("esgotado");
    let anunciar = move || aviso;
    println!("{}", anunciar());
    println!("{}", anunciar());
}
```

```output
error[E0382]: use of moved value: `anunciar`
 --> chamada_dupla.rs:5:20
  |
4 |     println!("{}", anunciar());
  |                    ---------- `anunciar` moved due to this call
5 |     println!("{}", anunciar());
  |                    ^^^^^^^^ value used here after move
  |
note: closure cannot be invoked more than once because it moves the variable `aviso` out of its environment
 --> chamada_dupla.rs:3:28
  |
3 |     let anunciar = move || aviso;
  |                            ^^^^^
note: this value implements `FnOnce`, which causes it to be moved when called
 --> chamada_dupla.rs:4:20
  |
4 |     println!("{}", anunciar());
  |                    ^^^^^^^^

For more information about this error, try `rustc --explain E0382`.
error: could not compile `chamada_dupla` (bin "chamada_dupla") due to 1 previous error
```

```notes
3 = "Devolver `aviso` o tira de dentro, então esta closure é só `FnOnce`."
5 = "Uma segunda chamada precisa de um `aviso` que já saiu."
```

## incidente-closure-emprestada.log

{{quiz:c1-incident-1}}

# A trait `Iterator` e a preguiça

- Um iterador entrega um item a cada chamada de `next`, e depois `None`.
- `iter`, `iter_mut` e `into_iter` emprestam, alteram ou consomem uma coleção.
- Adaptadores são preguiçosos: nada roda até um consumidor puxar.

## ideia.md

```md
# A trait `Iterator` e a preguiça
- Um iterador é qualquer tipo com `next(&mut self) -> Option<Self::Item>`: `Some(item)` enquanto houver itens, depois `None`. Um laço `for` chama `next` até receber `None`.
- Uma coleção dá três iteradores: `iter()` entrega `&T`, `iter_mut()` entrega `&mut T`, e `into_iter()` entrega `T` e consome a coleção.
- Iteradores se esgotam. Depois que `next` disse `None`, peça outro à coleção.
- Adaptadores como `map` e `filter` são preguiçosos: constroem um novo iterador que guarda a closure, e não fazem trabalho nenhum.
- O trabalho começa quando um consumidor, como `collect`, `sum` ou `for`, puxa itens. Cada item atravessa a cadeia inteira antes de o próximo começar, então `take(2)` pode parar a cadeia cedo, até num intervalo sem fim como `1..`.
- Uma cadeia que ninguém consome não faz nada, e o compilador avisa. Um `map` com efeito colateral, como imprimir, não é um laço: para isso use `for` ou `for_each`.
- Veja o Rust Book, cap. 13.2.
```

## lampioes.rs

```rust
fn main() {
    let lampioes = vec!["vermelho", "verde", "azul"];
    let mut guia = lampioes.iter();
    println!("{:?}", guia.next());
    println!("{:?}", guia.next());
    println!("{:?}", guia.next());
    println!("{:?}", guia.next());

    let mut forca = vec![1, 2, 3];
    for nivel in forca.iter_mut() {
        *nivel *= 10;
    }
    println!("{forca:?}");
    let total: i32 = forca.into_iter().sum();
    println!("{total}");
}
```

```output
Some("vermelho")
Some("verde")
Some("azul")
None
[10, 20, 30]
60
```

```notes
3 = "`iter()` empresta os itens. `guia` é `mut` porque cada `next` o avança."
7 = "Passado o último item, `next` devolve `None`."
10 = "`iter_mut` entrega `&mut i32`, então `*nivel` altera o item no lugar."
14 = "`into_iter` consome `forca`: ela não pode ser usada depois desta linha."
```

## ordem_preguicosa.rs

```rust
fn main() {
    let numeros = [3, 5, 6, 8, 9];
    let cadeia = numeros
        .iter()
        .map(|n| {
            println!("map {n}");
            n * 2
        })
        .filter(|n| {
            println!("filter {n}");
            n % 3 != 0
        });
    println!("montada");
    let primeiros: Vec<i32> = cadeia.take(2).collect();
    println!("{primeiros:?}");
    let quadrados: Vec<u64> = (1..).map(|n| n * n).take(4).collect();
    println!("{quadrados:?}");
}
```

```output
montada
map 3
filter 6
map 5
filter 10
map 6
filter 12
map 8
filter 16
[10, 16]
[1, 4, 9, 16]
```

```notes
13 = "Nada rodou ainda: montar a cadeia só descreve o trabalho."
14 = "O `collect` puxa. Cada item passa por `map` e `filter` antes de o próximo começar, e `take(2)` para em dois resultados, então o 9 nunca é lido."
16 = "`1..` nunca acaba, mas `take(4)` fecha a cadeia: nada roda além do que é puxado."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Adaptadores e consumidores

- Um adaptador transforma um iterador em outro, sem pressa: `map`, `filter`, `zip`.
- Um consumidor roda a cadeia e devolve um resultado: `sum`, `count`, `fold`, `find`.
- Alguns consumidores param na primeira resposta.

## ideia.md

```md
# Adaptadores e consumidores
- Um adaptador recebe um iterador e devolve outro, de forma preguiçosa: `map`, `filter`, `enumerate`, `zip`, `skip`, `take`, `rev`, `chain`, `flat_map`.
- Um consumidor puxa os itens e encerra a cadeia: `sum`, `count`, `max`, `fold`, `collect`, `for_each`.
- `iter()` entrega referências, então uma closure pode ver `&&i32` no `filter` e `&i32` no `map`. Um padrão como `|&&n|` desembrulha, e `.copied()` antes troca os itens por valores simples.
- `fold(inicio, |acc, item| ...)` é o consumidor geral: `sum` e `count` são casos particulares dele.
- `any`, `all`, `find` e `position` param no primeiro item que decide a resposta, então nunca leem o resto.
- `sum` e `product` precisam saber o tipo do resultado: escreva `let total: i32 = ...` ou `.sum::<i32>()`. Sem isso, a compilação falha com "type annotations needed".
- Veja no Lambdaria: `unique_ids`, em `crates/content/src/check.rs`, encadeia `flat_map` sobre trilhas e ilhas e depois `map` em pares `(id, caminho)` que `duplicates` consome.
- Veja o Rust Book, cap. 13.2.
```

## adaptadores.rs

```rust
fn main() {
    let estoque = [("macas", 12), ("peras", 0), ("ameixas", 9), ("figos", 4)];

    let disponiveis: Vec<&str> = estoque
        .iter()
        .filter(|(_, qtd)| *qtd > 0)
        .map(|(nome, _)| *nome)
        .collect();
    println!("{disponiveis:?}");

    for (posicao, (nome, _)) in estoque.iter().enumerate().skip(1).take(2) {
        println!("{posicao}: {nome}");
    }

    let nomes = ["cha", "geleia", "centeio"];
    let precos = [3, 8, 5];
    let rotulos: Vec<String> = nomes
        .iter()
        .zip(precos.iter())
        .map(|(n, p)| format!("{n}={p}"))
        .collect();
    println!("{rotulos:?}");

    let de_tras: Vec<i32> = precos.iter().rev().copied().collect();
    println!("{de_tras:?}");
    let juntos: Vec<i32> = precos.iter().copied().chain([100, 200]).collect();
    println!("{juntos:?}");
    let letras: Vec<char> = nomes.iter().flat_map(|w| w.chars().take(2)).collect();
    println!("{letras:?}");
}
```

```output
["macas", "ameixas", "figos"]
1: peras
2: ameixas
["cha=3", "geleia=8", "centeio=5"]
[5, 8, 3]
[3, 8, 5, 100, 200]
['c', 'h', 'g', 'e', 'c', 'e']
```

```notes
6 = "O `filter` vê `&&(&str, i32)`: o padrão chega em `qtd` pelas duas referências."
11 = "`enumerate` põe a posição em cada item; `skip` e `take` recortam uma janela."
19 = "`zip` percorre dois iteradores juntos e para no mais curto."
24 = "`rev` percorre do fim, e `copied` troca `&i32` por `i32`."
26 = "`chain` junta uma segunda sequência depois da primeira."
28 = "`flat_map` cria um iterador a partir de cada item e os achata em um só."
```

## consumidores.rs

```rust
fn main() {
    let vendas = [14, 3, 22, 9, 22, 5];
    let total: i32 = vendas.iter().sum();
    let grandes = vendas.iter().filter(|&&v| v >= 10).count();
    let melhor = vendas.iter().max();
    let primeira_grande = vendas.iter().position(|&v| v > 20);
    let algum_zero = vendas.iter().any(|&v| v == 0);
    let todas_abertas = vendas.iter().all(|&v| v > 0);
    let primeira_impar = vendas.iter().find(|&&v| v % 2 == 1);
    let dobrado = vendas.iter().fold(0, |acc, v| acc + v * 2);
    println!("{total} {grandes} {melhor:?} {primeira_grande:?}");
    println!("{algum_zero} {todas_abertas} {primeira_impar:?} {dobrado}");

    let mut olhadas = 0;
    let primeira_pequena = vendas
        .iter()
        .inspect(|_| olhadas += 1)
        .position(|&v| v < 5);
    println!("{primeira_pequena:?} depois de {olhadas} olhadas");
}
```

```output
75 3 Some(22) Some(2)
false true Some(3) 150
Some(1) depois de 2 olhadas
```

```notes
3 = "`sum` precisa do tipo do resultado: aqui a anotação em `total` o dá."
10 = "`fold` leva um acumulador pelos itens: o consumidor geral."
17 = "`inspect` olha cada item que passa, sem alterá-lo."
18 = "`position` para no primeiro que serve, então só dois itens são vistos."
```

## soma_sem_tipo.rs

```rust
fn main() {
    let vendas = [14, 3, 22];
    let total = vendas.iter().sum();
    println!("{}", total);
}
```

```output
error[E0283]: type annotations needed
 --> soma_sem_tipo.rs:3:9
  |
3 |     let total = vendas.iter().sum();
  |         ^^^^^                 --- type must be known at this point
  |
  = note: the type must implement `Sum<&i32>`
  = help: the following types implement trait `Sum<A>`:
            `Duration` implements `Sum<&'a Duration>`
            `Duration` implements `Sum`
            `Option<T>` implements `Sum<Option<U>>`
            `Result<T, E>` implements `Sum<Result<U, E>>`
            `Saturating<u128>` implements `Sum<&'a Saturating<u128>>`
            `Saturating<u128>` implements `Sum`
            `Saturating<u16>` implements `Sum<&'a Saturating<u16>>`
            `Saturating<u16>` implements `Sum`
          and 88 others
note: required by a bound in `std::iter::Iterator::sum`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:3675:4
help: consider giving `total` an explicit type
  |
3 |     let total: /* Type */ = vendas.iter().sum();
  |              ++++++++++++

For more information about this error, try `rustc --explain E0283`.
error: could not compile `soma_sem_tipo` (bin "soma_sem_tipo") due to 1 previous error
```

```notes
3 = "Nada diz que tipo o `sum` deve montar, então o compilador pergunta. `let total: i32` resolve."
```

## incidente-pares-trocados.log

{{quiz:c3-incident-1}}

# `collect` em `Vec`, `HashMap`, `String` e `Result`

- `collect` monta uma coleção com os itens, e o tipo de destino decide qual.
- Pares viram um `HashMap`, e chars ou strings viram uma `String`.
- Um iterador de `Result` coleta num só `Result` que guarda o primeiro erro.

## ideia.md

```md
# `collect` em `Vec`, `HashMap`, `String` e `Result`
- `collect()` monta uma coleção a partir de um iterador, e o tipo que você pede escolhe qual: `let v: Vec<_> = ...` ou `collect::<Vec<_>>()`. Sem tipo, a compilação falha com E0282.
- Itens `(chave, valor)` viram um `HashMap`; uma chave repetida depois sobrescreve a anterior. `char`s, `&str`s e `String`s viram uma `String`.
- Um iterador de `Result<T, E>` coleta em `Result<Vec<T>, E>`: `Ok` com todos os valores, ou o primeiro `Err`, e a leitura para ali. `Option<Vec<T>>` funciona igual.
- `partition` divide um iterador em duas coleções com um teste, então você guarda os itens bons e os ruins.
- Descartar erros com `filter_map(|r| r.ok())` ou `flatten()` em `Result`s não mostra erro nenhum: a execução termina com menos itens e ninguém percebe. Colete em `Result` ou use `partition`, e decida o que fazer com as falhas.
- Veja o Rust Book, cap. 13.2.
```

## coletar_para.rs

```rust
use std::collections::HashMap;

fn main() {
    let palavras = ["kiwi", "uva", "lima"];
    let tamanhos: Vec<usize> = palavras.iter().map(|p| p.len()).collect();
    println!("{tamanhos:?}");
    let por_palavra: HashMap<&str, usize> = palavras.iter().map(|p| (*p, p.len())).collect();
    println!("{}", por_palavra["lima"]);
    let iniciais: String = palavras.iter().filter_map(|p| p.chars().next()).collect();
    println!("{iniciais}");
    let gritado: String = palavras.iter().map(|p| p.to_uppercase()).collect();
    println!("{gritado}");

    let boas: Result<Vec<u32>, _> = ["7", "12", "30"].iter().map(|t| t.parse::<u32>()).collect();
    println!("{boas:?}");
    let ruins: Result<Vec<u32>, _> = ["7", "x", "30", "y"].iter().map(|t| t.parse::<u32>()).collect();
    println!("{ruins:?}");
    let primeiras: Option<Vec<char>> = ["a", "", "c"].iter().map(|t| t.chars().next()).collect();
    println!("{primeiras:?}");

    let (pares, impares): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| n % 2 == 0);
    println!("{pares:?} {impares:?}");
}
```

```output
[4, 3, 4]
4
kul
KIWIUVALIMA
Ok([7, 12, 30])
Err(ParseIntError { kind: InvalidDigit })
None
[2, 4, 6] [1, 3, 5]
```

```notes
5 = "A anotação na variável diz ao `collect` para montar um `Vec`."
7 = "Pares `(chave, valor)` viram um `HashMap`."
9 = "`char`s viram uma `String`."
14 = "`Result<Vec<u32>, _>`: `Ok` com todos os números, pois todos converteram."
16 = "Um item ruim dá o primeiro `Err`, e o `collect` para ali: o `y` nem é convertido."
18 = "`Option<Vec<char>>` funciona igual: o texto vazio dá `None` para o conjunto."
21 = "`partition` enche duas coleções: os itens que passam no teste e os que não passam."
```

## coletar_sem_tipo.rs

```rust
fn main() {
    let palavras = "rubro verde anil".split(' ');
    let donas = palavras.map(String::from).collect();
    println!("{}", donas.len());
}
```

```output
error[E0282]: type annotations needed
 --> coletar_sem_tipo.rs:3:9
  |
3 |     let donas = palavras.map(String::from).collect();
  |         ^^^^^
4 |     println!("{}", donas.len());
  |                    ----- type must be known at this point
  |
help: consider giving `donas` an explicit type
  |
3 |     let donas: Vec<_> = palavras.map(String::from).collect();
  |              ++++++++

For more information about this error, try `rustc --explain E0282`.
error: could not compile `coletar_sem_tipo` (bin "coletar_sem_tipo") due to 1 previous error
```

```notes
3 = "`collect` monta várias coleções, e nada aqui escolhe uma. `let donas: Vec<String>` escolheria."
```

## incidente-erros-engolidos.log

{{quiz:c4-incident-1}}

# Extra: implementando `Iterator` e iteradores vs laços

- Escreva `next` e seu tipo é um `Iterator`, com todos os adaptadores incluídos.
- Um laço `for` é `into_iter` mais `next`, repetido.
- Cadeias e laços compilam para o mesmo tipo de código: escolha pela clareza.

## ideia.md

```md
# Extra: implementando `Iterator` e iteradores vs laços
- Para criar seu próprio iterador, escreva uma struct que guarda o estado, defina `type Item` e escreva `next`. Devolva `None` para terminar.
- É só isso: `map`, `filter`, `take`, `sum` e o resto são métodos padrão construídos sobre `next`, então seu tipo os ganha de graça.
- `for x in coisa` chama `coisa.into_iter()` e depois `next` até `None`. Qualquer tipo que implementa `IntoIterator` pode ficar num laço `for`.
- Uma cadeia e um laço que fazem o mesmo serviço costumam compilar para o mesmo código de máquina, então iteradores não custam a mais. A escolha é de leitura: a cadeia diz por onde os dados passam; o laço diz como, passo a passo.
- Use uma cadeia para filtrar, transformar e coletar. Use um laço quando o corpo sai cedo ou atualiza mais de uma variável.
- Veja o Rust Book, cap. 13.4.
```

## potencias.rs

```rust
struct Potencias {
    atual: Option<u64>,
    base: u64,
}

impl Potencias {
    fn de(base: u64) -> Potencias {
        Potencias { atual: Some(1), base }
    }
}

impl Iterator for Potencias {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let agora = self.atual?;
        self.atual = agora.checked_mul(self.base);
        Some(agora)
    }
}

fn main() {
    let todas: Vec<u64> = Potencias::de(10_000).collect();
    println!("{todas:?}");
    println!("{}", Potencias::de(10_000).count());
    let espacadas: Vec<u64> = Potencias::de(2).skip(60).step_by(2).collect();
    println!("{espacadas:?}");
    let pequenas: u64 = Potencias::de(3).take_while(|&p| p < 100).map(|p| p + 1).sum();
    println!("{pequenas}");
}
```

```output
[1, 10000, 100000000, 1000000000000, 10000000000000000]
5
[1152921504606846976, 4611686018427387904]
126
```

```notes
1 = "O estado do percurso mora na struct."
12 = "Implementar `Iterator` é definir `Item` e escrever `next`."
16 = "`?` num `Option` devolve `None` cedo: quando `atual` é `None`, o percurso acabou."
17 = "`checked_mul` dá `None` no estouro, o que encerra a sequência depois de 10^16."
23 = "`collect`, `count`, `skip`, `step_by`, `take_while` e `sum` não estão escritos aqui: vêm com `Iterator`."
```

## laco_ou_cadeia.rs

```rust
fn em_cadeia(precos: &[u32]) -> u32 {
    precos.iter().filter(|&&p| p % 2 == 0).map(|&p| p * p).sum()
}

fn em_laco(precos: &[u32]) -> u32 {
    let mut total = 0;
    for &p in precos {
        if p % 2 == 0 {
            total += p * p;
        }
    }
    total
}

fn na_mao(precos: &[u32]) -> u32 {
    let mut guia = precos.iter();
    let mut total = 0;
    while let Some(&p) = guia.next() {
        if p % 2 == 0 {
            total += p * p;
        }
    }
    total
}

fn dentro_do_orcamento(precos: &[u32], orcamento: u32) -> (usize, u32) {
    let mut comprados = 0;
    let mut gasto = 0;
    for &p in precos {
        if gasto + p > orcamento {
            break;
        }
        gasto += p;
        comprados += 1;
    }
    (comprados, gasto)
}

fn main() {
    let precos = [4, 7, 10, 3, 6];
    println!("{} {} {}", em_cadeia(&precos), em_laco(&precos), na_mao(&precos));
    println!("{:?}", dentro_do_orcamento(&precos, 22));
}
```

```output
152 152 152
(3, 21)
```

```notes
2 = "Uma cadeia: filtra os pares, eleva ao quadrado e soma."
7 = "O mesmo serviço como laço `for`, com uma variável para atualizar."
18 = "O que o `for` faz por baixo: pede um iterador e chama `next` até `None`."
29 = "Duas variáveis e um `break` antecipado: aqui o laço lê melhor que uma cadeia."
```
