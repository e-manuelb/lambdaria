+++
title = "Perfil de execução e benchmarks"
npc = "Mestra Querubina Lupa"
hello = [
  "Bem-vindo à Oficina das Lentes. Aqui ninguém diz que uma coisa é lenta, ou rápida, antes de pô-la sob o vidro, e o vidro só é honesto quando olha para o mesmo que o cliente recebe.",
  "Hoje você aprende que build medir, como cronometrar um trecho de código sem deixar o compilador apagá-lo, como achar o que merece a medição, como contar o que não varia e como ler números que nunca concordam.",
]
after = "Bem visto. Meça o build que você entrega, mantenha o trabalho vivo, procure a barra mais larga, conte o que não muda e confie numa faixa, não numa rodada só."

[techniques.measure-in-release]
name = "Meça o build que você entrega"
desc = "Tire todo número de desempenho de `cargo run --release`, nunca de um build dev, que não tem otimizador e roda as checagens de `debug_assert!` que o release deixa de fora."

[techniques.black-box-the-work]
name = "Mantenha o trabalho vivo"
desc = "Passe a entrada do benchmark e o seu resultado por `std::hint::black_box`, para o otimizador não poder nem calcular o trabalho antes nem apagá-lo por não ser usado."

[techniques.profile-the-widest-bar]
name = "Conserte a barra mais larga"
desc = "Rode um profiler de amostragem num build release com tabelas de linhas, e comece onde há mais amostras de tempo próprio, a barra mais larga sem nada em cima, não onde você chuta."

[techniques.count-allocator-calls]
name = "Conte as chamadas ao alocador"
desc = "Registre um `#[global_allocator]` que envolve o `System` e incrementa um contador, leia-o antes e depois da tarefa e afirme um orçamento: uma contagem é igual em toda rodada, um tempo não."

[techniques.compare-medians-not-runs]
name = "Compare faixas, não rodadas únicas"
desc = "Rode cada versão muitas vezes nas mesmas condições, compare as medianas e só afirme uma diferença quando as faixas do mínimo ao máximo não se sobrepõem."
+++

# Builds de debug e de release

- Um build dev compila rápido e mantém checagens; um build release otimiza.
- `debug_assert!` só roda no dev, então um build dev também faz trabalho extra.
- Meça com `--release` e entregue `--release`.

## ideia.md

```md
# Builds de debug e de release
- `cargo run` usa o perfil `dev`: `opt-level = 0`, `debug_assertions` ligado. `cargo run --release` usa `release`: `opt-level = 3`, essas checagens desligadas. Rust sem otimização pode rodar muitas vezes mais devagar, porque iteradores, genéricos e funções pequenas só são de custo zero depois que o otimizador os expandiu.
- A lentidão não vem só do otimizador ausente: as checagens de `debug_assert!` só existem com `debug_assertions` ligado. Nos exemplos, uma verificação lenta dentro de um `debug_assert!` roda depois de cada `push`: 1000 vezes no dev, nenhuma no release.
- Então um número de build dev mede um programa que ninguém entrega. Benchmarks, profiles e produção usam `--release`. Um binário de `target/debug/` num servidor é um incidente clássico: respostas certas, só lentas.
- Para saber qual build você tem, imprima `cfg!(debug_assertions)`, como os exemplos.
- Veja no Lambdaria: o `Cargo.toml` da raiz constrói o servidor com `release` puro e o cliente do navegador com `wasm-release`, que herda `release`.
- Veja o Rust Book, cap. 14.
```

## verificacoes_ocultas.rs

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

static VALIDACOES: AtomicUsize = AtomicUsize::new(0);

fn esta_ordenada_lenta(itens: &[u32]) -> bool {
    VALIDACOES.fetch_add(1, Ordering::Relaxed);
    itens.windows(2).all(|par| par[0] <= par[1])
}

fn main() {
    let mut itens = Vec::new();
    for valor in 0..1000 {
        itens.push(valor);
        debug_assert!(esta_ordenada_lenta(&itens), "a lista perdeu a ordem");
    }
    println!("build de debug: {}", cfg!(debug_assertions));
    println!("itens: {}", itens.len());
    println!("validacoes feitas: {}", VALIDACOES.load(Ordering::Relaxed));
}
```

```output
build de debug: true
itens: 1000
validacoes feitas: 1000
```

```notes
3 = "Um contador de quantas vezes a checagem lenta rodou."
14 = "A checagem inteira, chamada incluída, sai do build release."
```

## verificacoes_ocultas_release.rs

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

static VALIDACOES: AtomicUsize = AtomicUsize::new(0);

fn esta_ordenada_lenta(itens: &[u32]) -> bool {
    VALIDACOES.fetch_add(1, Ordering::Relaxed);
    itens.windows(2).all(|par| par[0] <= par[1])
}

fn main() {
    let mut itens = Vec::new();
    for valor in 0..1000 {
        itens.push(valor);
        debug_assert!(esta_ordenada_lenta(&itens), "a lista perdeu a ordem");
    }
    println!("build de debug: {}", cfg!(debug_assertions));
    println!("itens: {}", itens.len());
    println!("validacoes feitas: {}", VALIDACOES.load(Ordering::Relaxed));
}
```

```output
build de debug: false
itens: 1000
validacoes feitas: 0
```

```notes
14 = "A mesma linha, construída com `--release`: ela some."
```

## incidente-build-debug.log

{{quiz:c1-incident-1}}

# Um micro benchmark com `Instant` e `black_box`

- `Instant::now()` e `elapsed()` cronometram um bloco; guarde várias amostras, não uma.
- O otimizador pode apagar trabalho que ninguém usa, ou calculá-lo antes.
- `black_box` esconde a entrada e o resultado, e uma lição imprime só o que nunca varia.

## ideia.md

```md
# Um micro benchmark com `Instant` e `black_box`
- `Instant::now()` pega um ponto no tempo, e `start.elapsed()` diz há quanto tempo foi: um cronômetro em volta de um bloco. Uma leitura só é ruidosa, então o primeiro exemplo guarda todas as amostras (o capítulo 5 as usa). Ele imprime só o que é igual em qualquer máquina: número de rodadas, soma de conferência e uma comparação, nunca um tempo.
- Num build release, o otimizador pode descartar código cujo resultado ninguém usa, e o cronômetro mede um laço vazio e informa uma velocidade maravilhosa. Ele também pode calcular em tempo de compilação uma chamada com argumentos constantes.
- `std::hint::black_box(x)` devolve `x` sem mudar, mas o compilador precisa tratar o valor como se algo desconhecido o olhasse. Use em volta da entrada, para ela não ser uma constante conhecida, e em volta do resultado, para o trabalho contar como usado. Parecidos não servem: `std::convert::identity` é enxergada através, e `drop` não devolve nada. O segundo exemplo mostra que `black_box` não muda valor algum: `chamadas` confirma que a função rodou.
- A soma de conferência é a soma do que o trabalho produziu: se difere entre duas versões, elas não fazem o mesmo trabalho e os tempos não valem juntos.
- Veja no Lambdaria: um comentário do `Cargo.toml` da raiz lista configurações medidas e deixadas de fora (`strip`, `lto = "fat"`, `opt-level = "s"`), cada uma com o motivo.
```

## microbench.rs

```rust
use std::hint::black_box;
use std::time::{Duration, Instant};

fn passos_collatz(mut n: u64) -> u64 {
    let mut passos = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        passos += 1;
    }
    passos
}

fn trabalho(limite: u64) -> u64 {
    (1..=limite).map(passos_collatz).sum()
}

fn medir(rodadas: usize, limite: u64) -> (u64, Vec<Duration>) {
    let mut soma = 0;
    let mut amostras = Vec::new();
    for _ in 0..rodadas {
        let inicio = Instant::now();
        soma += black_box(trabalho(black_box(limite)));
        amostras.push(inicio.elapsed());
    }
    (soma, amostras)
}

fn main() {
    let (soma, mut amostras) = medir(5, 1000);
    amostras.sort();
    println!("rodadas: {}", amostras.len());
    println!("soma de conferencia: {soma}");
    println!("menor <= maior: {}", amostras[0] <= amostras[4]);
}
```

```output
rodadas: 5
soma de conferencia: 297710
menor <= maior: true
```

```notes
22 = "A entrada e o resultado passam pelo `black_box`."
```

## efeito_black_box.rs

```rust
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

static CHAMADAS: AtomicUsize = AtomicUsize::new(0);

fn soma_ate(n: u64) -> u64 {
    CHAMADAS.fetch_add(1, Ordering::Relaxed);
    (1..=n).sum()
}

fn main() {
    let simples = soma_ate(100);
    let escondido = black_box(soma_ate(black_box(100)));
    println!("simples: {simples}");
    println!("escondido: {escondido}");
    println!("mesmo valor: {}", simples == escondido);
    println!("chamadas: {}", CHAMADAS.load(Ordering::Relaxed));
}
```

```output
simples: 5050
escondido: 5050
mesmo valor: true
chamadas: 2
```

```notes
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Profilers e flame graphs

- Um benchmark cronometra o trecho que você escolheu; um profiler diz qual trecho escolher.
- Ele amostra a pilha de chamadas muitas vezes por segundo, e um flame graph empilha as amostras.
- Olhe o tempo próprio: a barra mais larga sem nada em cima é a primeira suspeita.

## ideia.md

````md
# Profilers e flame graphs
- Um profiler de amostragem pausa o programa muitas vezes por segundo e anota a pilha de chamadas. Uma função em 50% das amostras ocupou metade da execução. Ferramentas: `perf` no Linux, Instruments no macOS e `cargo flamegraph`. O runner não as roda (os números mudam a cada execução), então os exemplos usam contagens.
- O primeiro exemplo conta passos por fase em vez de amostras. O laço aninhado de `pontuar` são 81 de 91 passos: acelerar o leitor mal mexeria no total.
- As ferramentas escrevem amostras como pilhas dobradas: uma linha por pilha distinta, quadros ligados por `;`, depois uma contagem. O tempo próprio de um quadro são as amostras em que ele era o último; o tempo com filhos conta toda amostra com ele na pilha. `resolve` tem 180 com filhos mas 15 próprios: ele mais chama outros. A suspeita é a barra larga sem nada largo em cima, aqui `vizinhos`.
- Um build release precisa de nomes, ou as pilhas saem como endereços soltos:

```toml
[profile.release]
debug = "line-tables-only"
- Perfile uma carga realista: com dez registros, o ponto quente pode estar em outro lugar do que com dez milhões. Conserte a barra mais larga e meça de novo (capítulo 2).

- Perfile uma carga realista: com dez registros, o ponto quente pode estar em outro lugar do que com dez milhões. Conserte a barra mais larga, meça de novo com um benchmark (capítulo 2) e pare quando nenhuma barra se destacar.
````

## passos_por_fase.rs

```rust
fn ler(linhas: &[&str], passos: &mut u32) -> Vec<u32> {
    let mut numeros = Vec::new();
    for linha in linhas {
        for palavra in linha.split(' ') {
            *passos += 1;
            numeros.push(palavra.parse().unwrap());
        }
    }
    numeros
}

fn pontuar(numeros: &[u32], passos: &mut u32) -> u32 {
    let mut total = 0;
    for a in numeros {
        for b in numeros {
            *passos += 1;
            total += a * b % 7;
        }
    }
    total
}

fn desenhar(total: u32, passos: &mut u32) -> String {
    *passos += 1;
    format!("total={total}")
}

fn main() {
    let linhas = ["4 8 15", "16 23 42", "7 9 11"];
    let (mut passos_ler, mut passos_pontuar, mut passos_desenhar) = (0, 0, 0);
    let numeros = ler(&linhas, &mut passos_ler);
    let total = pontuar(&numeros, &mut passos_pontuar);
    let texto = desenhar(total, &mut passos_desenhar);
    let tudo = passos_ler + passos_pontuar + passos_desenhar;
    for (nome, passos) in [("ler", passos_ler), ("pontuar", passos_pontuar), ("desenhar", passos_desenhar)] {
        let fatia = passos * 100 / tudo;
        println!("{nome:<9}{passos:>4} passos {fatia:>3}% {}", "#".repeat((fatia / 5) as usize));
    }
    println!("{texto}");
}
```

```output
ler         9 passos   9% #
pontuar    81 passos  89% #################
desenhar    1 passos   1% 
total=116
```

```notes
```

## pilhas_dobradas.rs

```rust
use std::collections::BTreeMap;

const AMOSTRAS: &str = "\
main;carga;leitura 30
main;carga;arquivo 10
main;resolve;vizinhos 120
main;resolve;heap 45
main;resolve 15
main;desenho 20";

fn main() {
    let mut proprio: BTreeMap<&str, u32> = BTreeMap::new();
    let mut total: BTreeMap<&str, u32> = BTreeMap::new();
    let mut tudo = 0;
    for linha in AMOSTRAS.lines() {
        let (pilha, contagem) = linha.rsplit_once(' ').unwrap();
        let contagem: u32 = contagem.parse().unwrap();
        tudo += contagem;
        let quadros: Vec<&str> = pilha.split(';').collect();
        *proprio.entry(quadros[quadros.len() - 1]).or_default() += contagem;
        for quadro in &quadros {
            *total.entry(quadro).or_default() += contagem;
        }
    }
    let mut linhas: Vec<(&str, u32)> = proprio.iter().map(|(quadro, conta)| (*quadro, *conta)).collect();
    linhas.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (quadro, conta_propria) in linhas.iter().take(3) {
        println!("{quadro:<10} proprio {conta_propria:>3} ({}%)  com filhos {}", conta_propria * 100 / tudo, total[quadro]);
    }
    println!("resolve: proprio {}, com filhos {}", proprio["resolve"], total["resolve"]);
}
```

```output
vizinhos   proprio 120 (50%)  com filhos 120
heap       proprio  45 (18%)  com filhos 45
leitura    proprio  30 (12%)  com filhos 30
resolve: proprio 15, com filhos 180
```

```notes
3 = "Pilhas dobradas: quadros ligados por `;`, depois a contagem de amostras."
```

# Contando alocações com um alocador global

- Uma contagem de chamadas ao alocador é igual em toda rodada; um tempo não é.
- `#[global_allocator]` põe no lugar um alocador que envolve o `System` e conta.
- Leia o contador antes e depois da tarefa e transforme o número num orçamento.

## ideia.md

```md
# Contando alocações com um alocador global
- Um tempo muda com a máquina, mas quantas vezes o código pede memória ao alocador não. Quando a alocação é o custo, contar vence cronometrar: o número é exato, então um teste pode afirmá-lo.
- Um alocador global é um tipo que implementa `GlobalAlloc`, registrado com `#[global_allocator]` num `static`. O nosso repassa tudo ao `System` e soma 1 a um contador atômico em `alloc` e em `realloc`. A trait é `unsafe`, porque um alocador defeituoso quebra todas as alocações do programa.
- Leia o contador antes da tarefa e depois dela: a diferença é o número de chamadas. O primeiro exemplo cresce um `Vec` com 100 pushes e obtém 6 chamadas: a primeira alocação e depois cinco realocações conforme o buffer cresce (4, 8, 16, 32, 64, 128 itens). Com `Vec::with_capacity(100)`, é 1.
- O segundo exemplo monta 50 rótulos. `format!` cria uma `String` nova a cada vez: 50 chamadas. Reusar uma só `String` com `clear` e `write!` custa 0 chamadas novas. A última linha transforma isso num orçamento; num teste, a mesma comparação quebra o build quando alguém põe uma alocação no laço.
- Cuidado: o contador é global, então alocações de outras threads contam. Meça trabalho de uma thread só e tome as leituras em volta da tarefa, não de um `println!`, que pode alocar.
- Veja o Rust Book, cap. 20.
```

## contar_alocacoes.rs

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Contador;

static EVENTOS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Contador {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        EVENTOS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, novo_tamanho: usize) -> *mut u8 {
        EVENTOS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, novo_tamanho) }
    }
}

#[global_allocator]
static ALOCADOR: Contador = Contador;

fn contar<R>(tarefa: impl FnOnce() -> R) -> (R, usize) {
    let antes = EVENTOS.load(Ordering::Relaxed);
    let resultado = tarefa();
    (resultado, EVENTOS.load(Ordering::Relaxed) - antes)
}

fn main() {
    let (crescida, eventos_crescida) = contar(|| {
        let mut lista = Vec::new();
        for n in 0..100u32 {
            lista.push(n);
        }
        lista.len()
    });
    let (medida, eventos_medida) = contar(|| {
        let mut lista = Vec::with_capacity(100);
        for n in 0..100u32 {
            lista.push(n);
        }
        lista.len()
    });
    println!("crescida: {crescida} itens, chamadas ao alocador: {eventos_crescida}");
    println!("medida: {medida} itens, chamadas ao alocador: {eventos_medida}");
}
```

```output
crescida: 100 itens, chamadas ao alocador: 6
medida: 100 itens, chamadas ao alocador: 1
```

```notes
8 = "A trait é unsafe de implementar: um alocador errado quebra o programa inteiro."
22 = "A partir daqui, toda alocação do programa passa pelo `Contador`."
25 = "Leia o contador antes e depois da tarefa: a diferença é a resposta."
```

## orcamento_alocacoes.rs

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Contador;

static EVENTOS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Contador {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        EVENTOS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, novo_tamanho: usize) -> *mut u8 {
        EVENTOS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, novo_tamanho) }
    }
}

#[global_allocator]
static ALOCADOR: Contador = Contador;

fn rotulo_novo(id: u32) -> usize {
    let rotulo = format!("vaga-{id}");
    rotulo.len()
}

fn rotulo_reusado(id: u32, buffer: &mut String) -> usize {
    buffer.clear();
    write!(buffer, "vaga-{id}").unwrap();
    buffer.len()
}

fn main() {
    let antes = EVENTOS.load(Ordering::Relaxed);
    let mut bytes = 0;
    for id in 0..50 {
        bytes += rotulo_novo(id);
    }
    let novas = EVENTOS.load(Ordering::Relaxed) - antes;

    let mut buffer = String::with_capacity(16);
    let antes = EVENTOS.load(Ordering::Relaxed);
    let mut igual = 0;
    for id in 0..50 {
        igual += rotulo_reusado(id, &mut buffer);
    }
    let reusadas = EVENTOS.load(Ordering::Relaxed) - antes;

    println!("bytes: {bytes} e {igual}");
    println!("uma String nova a cada vez: {novas} chamadas ao alocador");
    println!("uma String reusada: {reusadas} chamadas ao alocador");
    println!("dentro do orcamento de 1: {}", reusadas <= 1);
}
```

```output
bytes: 340 e 340
uma String nova a cada vez: 50 chamadas ao alocador
uma String reusada: 0 chamadas ao alocador
dentro do orcamento de 1: true
```

```notes
27 = "Uma `String` nova a cada chamada."
32 = "O mesmo buffer é esvaziado e reusado."
54 = "50 rótulos, 50 chamadas ao alocador."
```

# Extra: ruído e estatística em benchmarks

- Duas rodadas do mesmo código nunca concordam: o ruído só soma tempo.
- Um pico arrasta a média mas não a mediana, e o mínimo é o melhor caso.
- Duas versões só são diferentes quando as faixas delas não se sobrepõem.

## ideia.md

```md
# Extra: ruído e estatística em benchmarks
- Rode o mesmo código duas vezes e os tempos diferem: outros processos, a CPU mudando de velocidade, caches frios, o escalonador. Esse ruído quase sempre soma tempo e quase nunca tira. Então a rodada mais rápida é a mais perto do custo real, a mediana é a rodada típica, e alguns picos lentos são a cauda.
- A média é o número frágil. No primeiro exemplo, as leituras (inventadas, em unidades arbitrárias, não são medições) são iguais, exceto por um pico. O mínimo e a mediana não se mexem, e a média salta de 100 para 154. Informe a mediana, e a faixa ao lado dela.
- O segundo exemplo finge um benchmark ruidoso com uma semente fixa, então imprime o mesmo em qualquer máquina. A versão `nova` custa de verdade 3 a mais do que a `velha`. Com 11 rodadas de cada, as medianas dizem isso (104 contra 107), mas as faixas se sobrepõem: a `nova` também teve um pico. E a primeira rodada de cada diz que a `nova` é mais rápida, porque a `velha` pegou um pico. Uma rodada de cada não prova nada.
- Uma rotina que funciona: construa com `--release`; descarte as primeiras rodadas, que aquecem os caches; use um número ímpar de rodadas, como 11 ou mais; deixe a máquina o mais quieta que puder; mude uma coisa só entre as duas versões; informe a mediana e a faixa do mínimo ao máximo. Se as faixas se sobrepõem, rode mais, ou diga que não viu diferença.
- Conte o que não tem ruído. O número de alocações (capítulo 4) ou um tamanho em bytes sai idêntico toda vez, então uma medição basta. Uma taxa de quadros pede muitas.
- Veja no Lambdaria: os comentários do `Cargo.toml` da raiz dão um tamanho como um número exato ("about 32 KB less gzip") e uma taxa de quadros como um teste repetido: `opt-level = "z"` foi medido com 20 convidados andando, a 360 x 800 @3 e CPU 4x mais lenta, e a taxa de quadros não mudou.
```

## mediana_ou_media.rs

```rust
fn mediana(valores: &[u32]) -> u32 {
    let mut ordenado = valores.to_vec();
    ordenado.sort();
    ordenado[ordenado.len() / 2]
}

fn media(valores: &[u32]) -> u32 {
    valores.iter().sum::<u32>() / valores.len() as u32
}

fn main() {
    // Leituras inventadas, em unidades arbitrarias, nao sao medicoes.
    let calma = [100, 102, 99, 101, 100, 103, 98];
    let com_pico = [100, 102, 99, 480, 100, 103, 98];
    for (nome, leituras) in [("calma", calma), ("com pico", com_pico)] {
        let baixo = leituras.iter().min().unwrap();
        let alto = leituras.iter().max().unwrap();
        println!("{nome}: min {baixo}, mediana {}, media {}, max {alto}", mediana(&leituras), media(&leituras));
    }
}
```

```output
calma: min 98, mediana 100, media 100, max 103
com pico: min 98, mediana 100, media 154, max 480
```

```notes
1 = "O valor do meio das leituras ordenadas."
7 = "A soma dividida pela contagem."
12 = "Leituras inventadas, não medições."
14 = "As mesmas leituras, exceto por um pico de 480."
```

## rodadas_ruidosas.rs

```rust
struct Ruido(u32);

impl Ruido {
    fn proximo(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    // Um benchmark de mentira: um custo base mais um pouco de ruido, e um pico raro.
    fn rodar(&mut self, base: u32) -> u32 {
        let sorteio = self.proximo();
        let pico = if sorteio % 10 == 0 { 40 } else { 0 };
        base + sorteio % 6 + pico
    }
}

fn resumo(rodadas: &mut [u32]) -> (u32, u32, u32) {
    rodadas.sort();
    (rodadas[0], rodadas[rodadas.len() / 2], rodadas[rodadas.len() - 1])
}

fn main() {
    let mut ruido = Ruido(12345);
    let mut velha: Vec<u32> = (0..11).map(|_| ruido.rodar(100)).collect();
    let mut nova: Vec<u32> = (0..11).map(|_| ruido.rodar(103)).collect();
    let (primeira_velha, primeira_nova) = (velha[0], nova[0]);
    let (min_velha, mediana_velha, max_velha) = resumo(&mut velha);
    let (min_nova, mediana_nova, max_nova) = resumo(&mut nova);
    println!("velha: min {min_velha}, mediana {mediana_velha}, max {max_velha}");
    println!("nova: min {min_nova}, mediana {mediana_nova}, max {max_nova}");
    println!("faixas se sobrepoem: {}", min_nova <= max_velha && min_velha <= max_nova);
    println!("primeira rodada de cada: velha {primeira_velha}, nova {primeira_nova}");
}
```

```output
velha: min 100, mediana 104, max 142
nova: min 104, mediana 107, max 143
faixas se sobrepoem: true
primeira rodada de cada: velha 142, nova 104
```

```notes
1 = "Um gerador pseudoaleatório minúsculo, com semente fixa."
12 = "Um custo base, pouco ruído e um pico raro."
19 = "Ordena e pega o mínimo, a mediana e o máximo."
25 = "Mesma semente, mesmos números, em qualquer máquina."
33 = "Faixas que se sobrepõem: nenhuma diferença provada."
34 = "Uma rodada só de cada aponta para o lado errado."
```
