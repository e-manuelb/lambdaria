+++
title = "Cargo: dependências, workspaces e perfis"
npc = "Mestra Rosália Tranca"
hello = [
  "Bem-vindo ao Armazém de Carga. Todo crate que chega é anotado num manifesto, o manifesto é trancado, e o armazém despacha amanhã exatamente a carga que despachou hoje.",
  "Hoje você aprende a dizer quais versões aceita e a guardar as que recebeu, a dividir um armazém entre vários crates, a ligar opções sem tirar nada de ninguém e a escolher como cada build é embalado.",
]
after = "Manifesto trancado. Todo crate foi anotado, toda opção só somou à carga, e o build saiu igual em todas as máquinas."

[techniques.commit-the-lockfile]
name = "Faça commit do lock e compile com `--locked`"
desc = "Uma aplicação faz commit do `Cargo.lock`, para toda máquina compilar as mesmas versões, e o CI compila com `--locked`, para um lock velho parar o build em vez de ser reescrito."

[techniques.inherit-from-the-workspace]
name = "Herde do workspace"
desc = "Diga uma dependência uma vez em `[workspace.dependencies]` e deixe cada membro dizer `workspace = true`. Uma versão, um lock e um `target/` para todos os crates."

[techniques.features-only-add]
name = "Uma feature só soma"
desc = "Features são aditivas: o build leva a união do que cada crate pediu. Uma feature só pode somar código e deve ter o nome do que soma."

[techniques.profile-per-purpose]
name = "Um perfil para cada fim"
desc = "Deixe o `dev` para builds rápidos e o `release` para velocidade, e dê a outro fim, como o tamanho pequeno, um perfil próprio com `inherits`, definido uma vez na raiz do workspace."
+++

# Dependências, requisitos de versão e `Cargo.lock`

- Uma dependência é um nome e um requisito de versão: uma faixa, não uma versão só.
- `^1.4.2` aceita versões novas que mantêm o número mais à esquerda que não é zero.
- O `Cargo.lock` guarda as versões exatas escolhidas, e uma aplicação faz commit dele.

## ideia.md

```md
# Dependências, requisitos de versão e `Cargo.lock`
- Em `[dependencies]`, um crate é um nome e um requisito de versão, não uma versão fixa. `rand = "0.8.2"` é abreviação de `^0.8.2`, o circunflexo: qualquer versão de 0.8.2 em diante que mantenha igual o número mais à esquerda que não é zero.
- Assim, `^1.4.2` aceita 1.9.0 mas não 2.0.0, `^0.3.1` aceita 0.3.8 mas não 0.4.0, e `^0.0.5` aceita só ela mesma. `=1.4.2` fixa uma versão, e `>=1.4, <1.8` diz uma faixa. O primeiro exemplo escreve à mão a regra do circunflexo; é um modelo da regra, não o Cargo.
- Um requisito é uma faixa, então dois builds com um mês de distância podem escolher versões diferentes. O `Cargo.lock` fecha a brecha: o primeiro build anota a versão exata de cada crate da árvore, e os próximos a reaproveitam enquanto ela ainda cabe no requisito. O segundo exemplo imita essa escolha.
- Faça commit do `Cargo.lock` de uma aplicação ou servidor, para toda máquina e todo CI montarem a mesma árvore. Uma biblioteca pode deixá-lo de fora: quem depende dela tem o seu lock.
- `cargo update` reescreve o lock com as versões mais novas que os requisitos permitem, e `cargo update -p serde` move só um crate. A mudança vira um diff revisável.
- Veja no Lambdaria: o `Cargo.lock` na raiz do repositório tem commit, então o servidor do jogo é montado com as versões que o time testou.
- Veja o Rust Book, cap. 14.
```

## regra_do_circunflexo.rs

```rust
fn ler(texto: &str) -> (u64, u64, u64) {
    let mut partes = texto.split('.').map(|n| n.parse::<u64>().unwrap());
    (partes.next().unwrap(), partes.next().unwrap(), partes.next().unwrap())
}

fn circunflexo(requisito: &str, versao: &str) -> bool {
    let (req, ver) = (ler(requisito), ler(versao));
    if ver < req {
        return false;
    }
    match req {
        (0, 0, _) => ver == req,
        (0, menor, _) => ver.0 == 0 && ver.1 == menor,
        (maior, _, _) => ver.0 == maior,
    }
}

fn main() {
    let casos = [
        ("1.4.2", "1.9.0"),
        ("1.4.2", "2.0.0"),
        ("1.4.2", "1.4.1"),
        ("0.3.1", "0.3.8"),
        ("0.3.1", "0.4.0"),
        ("0.0.5", "0.0.6"),
    ];
    for (requisito, versao) in casos {
        println!("^{requisito} aceita {versao}: {}", circunflexo(requisito, versao));
    }
}
```

```output
^1.4.2 aceita 1.9.0: true
^1.4.2 aceita 2.0.0: false
^1.4.2 aceita 1.4.1: false
^0.3.1 aceita 0.3.8: true
^0.3.1 aceita 0.4.0: false
^0.0.5 aceita 0.0.6: false
```

```notes
6 = "A regra escrita à mão: uma versão abaixo do requisito nunca serve."
12 = "`^0.0.x` aceita só ela mesma."
13 = "`^0.x.y` fica na mesma versão menor."
14 = "A partir da 1.0, a versão maior não pode mudar."
```

## escolha_do_lock.rs

```rust
fn ler(texto: &str) -> (u64, u64, u64) {
    let mut partes = texto.split('.').map(|n| n.parse::<u64>().unwrap());
    (partes.next().unwrap(), partes.next().unwrap(), partes.next().unwrap())
}

fn resolver<'a>(requisito: &str, registro: &[&'a str], travada: Option<&'a str>) -> &'a str {
    let piso = ler(requisito);
    let serve = |texto: &str| {
        let versao = ler(texto);
        versao >= piso && versao.0 == piso.0
    };
    if let Some(mantida) = travada.filter(|texto| serve(texto)) {
        return mantida;
    }
    registro.iter().copied().filter(|texto| serve(texto)).max_by_key(|texto| ler(texto)).unwrap()
}

fn main() {
    let mut registro = vec!["1.2.0", "1.2.5", "1.3.0"];
    let primeira = resolver("1.2.0", &registro, None);
    println!("primeira compilação: {primeira}");
    registro.push("1.4.0");
    registro.push("2.0.0");
    println!("depois, sem lock: {}", resolver("1.2.0", &registro, None));
    println!("depois, com lock: {}", resolver("1.2.0", &registro, Some(primeira)));
}
```

```output
primeira compilação: 1.3.0
depois, sem lock: 1.4.0
depois, com lock: 1.3.0
```

```notes
12 = "Uma versão travada que ainda serve é mantida."
15 = "Sem lock, vence a versão mais nova que serve."
22 = "Versões novas aparecem depois do primeiro build."
25 = "O lock mantém a primeira escolha, mesmo com a 1.4.0 no ar."
```

# Workspaces, membros e dependências compartilhadas

- Um workspace agrupa crates membros sob um `Cargo.toml` na raiz.
- Os membros dividem um `Cargo.lock` e uma pasta `target/`.
- `[workspace.dependencies]` diz uma versão uma vez, e o membro adere com `workspace = true`.

## ideia.md

````md
# Workspaces, membros e dependências compartilhadas
- Um workspace é um conjunto de crates, os membros, sob um `Cargo.toml` na raiz. A raiz os lista em `[workspace]` e pode nem ter um `[package]` próprio. Rode `cargo build --workspace` para montar todos e `cargo test -p server` para escolher um.
- Os membros dividem um só `Cargo.lock` e uma só pasta `target/`, então uma dependência é resolvida uma vez e compilada uma vez. O segundo exemplo é um crate único, então mostra só a pasta: o executável de cada membro cai em `target/debug`.
- Se cada membro escreve a sua versão de um crate, o build pode carregar duas cópias. Diga a versão uma vez na raiz e deixe cada membro aderir. O primeiro exemplo modela isso: um membro pede o seu próprio `tokio`, e o build termina com dois.
- Um membro pode somar features por cima: `serde = { workspace = true, features = ["derive"] }`. O mesmo truque vale para os dados do pacote: `[workspace.package]` guarda `version` e `edition`, e o membro diz `edition.workspace = true`.

```toml
# Cargo.toml da raiz
[workspace]
members = ["crates/api", "crates/store"]
resolver = "3"

[workspace.dependencies]
tokio = { version = "1.40", features = ["rt"] }

# crates/api/Cargo.toml
[dependencies]
tokio = { workspace = true }
```

- Veja no Lambdaria: o `Cargo.toml` da raiz lista quatro membros, e `crates/server/Cargo.toml` usa `version.workspace = true` e `edition.workspace = true`.
- Veja o Rust Book, cap. 14.
````

## heranca.rs

```rust
use std::collections::BTreeMap;

enum Pedido {
    Herda,
    Propria(&'static str),
}

fn main() {
    let comum = BTreeMap::from([("serde", "1.0"), ("tokio", "1.40")]);
    let membros = [
        ("servidor", vec![("serde", Pedido::Herda), ("tokio", Pedido::Herda)]),
        ("cliente", vec![("serde", Pedido::Herda), ("tokio", Pedido::Propria("0.2"))]),
    ];
    let mut querido: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (membro, pedidos) in &membros {
        for (nome, pedido) in pedidos {
            let versao = match pedido {
                Pedido::Herda => comum[nome].to_string(),
                Pedido::Propria(propria) => propria.to_string(),
            };
            println!("{membro}: {nome} {versao}");
            let lista = querido.entry(nome).or_default();
            if !lista.contains(&versao) {
                lista.push(versao);
            }
        }
    }
    for (nome, versoes) in &querido {
        println!("{nome}: {} no build", versoes.len());
    }
}
```

```output
servidor: serde 1.0
servidor: tokio 1.40
cliente: serde 1.0
cliente: tokio 0.2
serde: 1 no build
tokio: 2 no build
```

```notes
9 = "A tabela da raiz: uma versão para cada crate."
12 = "Este membro escreveu a sua própria versão do `tokio`."
18 = "Um membro que herda leva a versão da raiz."
29 = "Duas versões do `tokio` vão parar no build."
```

## pasta_comum.rs

```rust
fn main() {
    let exe = std::env::current_exe().unwrap();
    let pasta = exe.parent().unwrap().file_name().unwrap();
    println!("pacote: {}", env!("CARGO_PKG_NAME"));
    println!("compilado em: {}", pasta.to_string_lossy());
}
```

```output
pacote: pasta_comum
compilado em: debug
```

```notes
4 = "O Cargo define esta variável enquanto compila o crate."
3 = "O executável fica em `debug`, dentro do `target/` comum."
```

## incidente-faturas.log

{{quiz:c2-incident-1}}

# Features: aditivas, padrões e dependências opcionais

- Uma feature é uma chave com nome em `[features]`.
- Features são aditivas: o build leva a união de todos os pedidos.
- `default` lista as features ligadas por padrão, e `dep:` liga uma dependência opcional.

## ideia.md

```md
# Features: aditivas, padrões e dependências opcionais
- Uma feature é uma chave com nome em `[features]`. `json = []` não soma dependência, e `tls = ["dep:rustls"]` liga a dependência opcional `rustls`, declarada com `optional = true`. O código a testa com `#[cfg(feature = "tls")]` ou `cfg!(feature = "tls")`.
- `default = ["json"]` lista as features ligadas, a menos que o usuário peça outra coisa. Um crate dependente escolhe com `features = ["tls"]`, e `default-features = false` descarta as padrão.
- Features são aditivas. O Cargo compila um crate uma vez por build e entrega a ele a união de toda feature que alguém do build pediu. O primeiro exemplo modela isso: `ferramenta` não pediu nada, mas enxerga `tls`.
- Por isso uma feature só pode somar código. Se ligá-la tira código, qualquer crate da árvore pode tirá-lo de todos os outros. Dê à feature o nome do que ela soma (`tls`), nunca do que ela tira (`no-tls`).
- O segundo exemplo testa `cfg!(feature = "cores")`. Ninguém a ligou, então ele imprime o ramo desligado.
- Veja no Lambdaria: o `Cargo.toml` da raiz compartilha `serde = { version = "1", features = ["derive"] }` com os membros.
- Veja o Rust Book, cap. 14.
```

## uniao_de_features.rs

```rust
use std::collections::BTreeSet;

fn main() {
    let pedidos = [
        ("servidor", vec!["json"]),
        ("cliente", vec!["json", "tls"]),
        ("ferramenta", vec![]),
    ];
    let mut ligadas: BTreeSet<&str> = BTreeSet::new();
    for (membro, features) in &pedidos {
        println!("{membro} pede {features:?}");
        ligadas.extend(features.iter().copied());
    }
    println!("um build do crate tem: {ligadas:?}");
    for (membro, _) in &pedidos {
        println!("{membro} enxerga tls: {}", ligadas.contains("tls"));
    }
}
```

```output
servidor pede ["json"]
cliente pede ["json", "tls"]
ferramenta pede []
um build do crate tem: {"json", "tls"}
servidor enxerga tls: true
cliente enxerga tls: true
ferramenta enxerga tls: true
```

```notes
4 = "Três crates de um mesmo build, cada um com o seu pedido."
12 = "Todo pedido entra no mesmo conjunto."
16 = "Todos enxergam `tls`, até a `ferramenta`."
```

## porta_de_feature.rs

```rust
fn main() {
    if cfg!(feature = "cores") {
        println!("cores: ligadas");
    } else {
        println!("cores: desligadas");
    }
}
```

```output
cores: desligadas
```

```notes
2 = "Uma expressão verdadeira só quando a feature está ligada."
5 = "Ninguém ligou a feature, então este ramo roda."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# Perfis

- Um perfil é um conjunto de ajustes do compilador: `dev` para `cargo build`, `release` para `--release`.
- O `dev` mantém as verificações e o `release` otimiza, com a verificação de estouro desligada.
- Um perfil seu começa com `inherits` e fica na raiz do workspace.

## ideia.md

````md
# Perfis
- Um perfil é um conjunto de ajustes do compilador. `cargo build` usa o `dev`, e `--release` usa o `release`. Eles diferem no que trocam: o `dev` compila rápido e mantém verificações, e o `release` compila devagar e otimiza.
- Ajustes que você vai encontrar: `opt-level` (0 a 3, ou `"s"` e `"z"` para tamanho), `debug-assertions`, `overflow-checks`, `lto` e `codegen-units`. No `dev`, `debug-assertions` e `overflow-checks` estão ligadas e o `opt-level` é 0; no `release` estão desligadas e o `opt-level` é 3.
- Os dois exemplos rodam o mesmo código, um com `cargo run` e outro com `--release`. Somar 10 a 250 num `u8` é barrado pela verificação de estouro no `dev`, e dá a volta até 4 no `release`. O `black_box` esconde os valores, para o compilador não recusar a linha.
- Um perfil seu parte de outro com `inherits` e é escolhido com `--profile`. Uma tabela com o nome de um pacote muda só aquele crate, e `"*"` pega todas as dependências:

```toml
[profile.small]
inherits = "release"
opt-level = "z"
lto = true
codegen-units = 1

[profile.small.package."*"]
opt-level = "z"
```

- Os perfis são lidos só da raiz do workspace: um `[profile]` num membro é ignorado. Meça antes de manter um ajuste, porque um binário menor pode compilar mais devagar.
- Veja no Lambdaria: `[profile.wasm-release]` no `Cargo.toml` da raiz herda o `release` e soma `lto` e `codegen-units = 1` para o cliente do navegador.
- Veja o Rust Book, cap. 14.
````

## sonda_dev.rs

```rust
use std::hint::black_box;
use std::panic::catch_unwind;

fn main() {
    let exe = std::env::current_exe().unwrap();
    println!("pasta: {}", exe.parent().unwrap().file_name().unwrap().to_string_lossy());
    println!("debug assertions: {}", cfg!(debug_assertions));
    match catch_unwind(|| black_box(250u8) + black_box(10u8)) {
        Ok(soma) => println!("250 + 10 = {soma} (deu a volta)"),
        Err(_) => println!("250 + 10 parou no teste de estouro"),
    }
}
```

```output
pasta: debug
debug assertions: true
250 + 10 parou no teste de estouro
```

```notes
5 = "O caminho do executável em execução diz qual perfil o compilou."
7 = "Verdadeiro no `dev`, falso no `release`."
8 = "O `black_box` impede o compilador de calcular a soma antes da hora."
10 = "No `dev` a verificação de estouro dá pânico, e o `catch_unwind` o captura."
```

## sonda_release.rs

```rust
use std::hint::black_box;
use std::panic::catch_unwind;

fn main() {
    let exe = std::env::current_exe().unwrap();
    println!("pasta: {}", exe.parent().unwrap().file_name().unwrap().to_string_lossy());
    println!("debug assertions: {}", cfg!(debug_assertions));
    match catch_unwind(|| black_box(250u8) + black_box(10u8)) {
        Ok(soma) => println!("250 + 10 = {soma} (deu a volta)"),
        Err(_) => println!("250 + 10 parou no teste de estouro"),
    }
}
```

```output
pasta: release
debug assertions: false
250 + 10 = 4 (deu a volta)
```

```notes
5 = "O mesmo código, rodado com `--release`: outra pasta."
7 = "Agora falso."
9 = "Sem verificação: a soma dá a volta até 4."
```

# Extra: `--locked` no CI, `cargo tree`, MSRV e `rust-toolchain.toml`

- `--locked` falha o build quando o `Cargo.lock` precisa de mudança.
- `cargo tree` mostra quem depende de quem, e `--duplicates` mostra crates em duas versões.
- `rust-version` é o MSRV, e `rust-toolchain.toml` fixa o compilador.

## ideia.md

```md
# Extra: `--locked` no CI, `cargo tree`, MSRV e `rust-toolchain.toml`
- Um build sem `--locked` pode reescrever o `Cargo.lock` sozinho quando o arquivo falta ou está velho, e aí o CI testa uma árvore que ninguém revisou. Com `cargo build --locked` o build para, dizendo que o lock precisa de atualização. Use em todo comando do CI (`cargo test --locked` também). `--frozen` é `--locked` mais sem rede.
- `cargo tree` imprime a árvore de dependências. `cargo tree -i itoa` roda de cabeça para baixo: quem depende de `itoa`. `cargo tree --duplicates` lista os crates que aparecem em duas versões, que é o que o segundo exemplo acha num modelo pequeno de árvore.
- `rust-version = "1.80"` em `[package]` é o MSRV, o compilador mais antigo que o crate suporta. O Cargo se recusa a compilar com um mais velho. Com `resolver = "3"`, o resolvedor prefere versões que cabem no seu `rust-version`, como o primeiro exemplo modela: a versão mais nova pede um compilador que não temos, então a escolha é a anterior.
- `rust-toolchain.toml` é um arquivo lido pelo `rustup`: `channel` diz qual compilador (`"stable"`, ou um exato `"1.88.0"`), e `components` e `targets` somam peças. Quem entra na pasta recebe a mesma toolchain. O `stable` anda a cada release, então um canal exato deixa o CI repetível.
- Veja no Lambdaria: o `rust-toolchain.toml` da raiz escolhe `stable` com o alvo `wasm32-unknown-unknown`, `rustfmt` e `clippy` (ADR 001).
- Veja o Rust Book, cap. 14.
```

## escolha_msrv.rs

```rust
fn main() {
    let nossa = (1, 80);
    let versoes = [("2.3.0", (1, 85)), ("2.2.1", (1, 78)), ("2.1.0", (1, 70))];
    for (versao, exige) in versoes {
        let serve = exige <= nossa;
        println!("{versao} exige {}.{}: {}", exige.0, exige.1, if serve { "serve" } else { "nova demais" });
    }
    let escolhida = versoes.iter().find(|(_, exige)| *exige <= nossa).unwrap();
    println!("com rust-version {}.{} a escolha é {}", nossa.0, nossa.1, escolhida.0);
}
```

```output
2.3.0 exige 1.85: nova demais
2.2.1 exige 1.78: serve
2.1.0 exige 1.70: serve
com rust-version 1.80 a escolha é 2.2.1
```

```notes
2 = "O compilador com que este projeto compila."
3 = "Cada versão diz o compilador mais antigo que suporta."
8 = "Escolhe-se a versão mais nova que cabe."
```

## arvore_repetidos.rs

```rust
use std::collections::BTreeMap;

fn descer(nome: &str, grafo: &BTreeMap<&str, Vec<&str>>, fundo: usize, vistos: &mut Vec<String>) {
    println!("{}{nome}", "  ".repeat(fundo));
    vistos.push(nome.to_string());
    for filho in &grafo[nome] {
        descer(filho, grafo, fundo + 1, vistos);
    }
}

fn main() {
    let grafo = BTreeMap::from([
        ("app", vec!["web", "store"]),
        ("web", vec!["itoa 1.0"]),
        ("store", vec!["itoa 0.4"]),
        ("itoa 1.0", vec![]),
        ("itoa 0.4", vec![]),
    ]);
    let mut vistos = Vec::new();
    descer("app", &grafo, 0, &mut vistos);
    let mut crates: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for entrada in &vistos {
        if let Some((nome, versao)) = entrada.split_once(' ') {
            crates.entry(nome).or_default().push(versao);
        }
    }
    for (nome, versoes) in crates.iter().filter(|(_, v)| v.len() > 1) {
        println!("repetido: {nome} {}", versoes.join(" e "));
    }
}
```

```output
app
  web
    itoa 1.0
  store
    itoa 0.4
repetido: itoa 1.0 e 0.4
```

```notes
3 = "Imprime cada crate recuado sob quem depende dele."
23 = "Agrupa as entradas pelo nome do crate."
27 = "Duas versões de um mesmo crate: um repetido."
```

## incidente-ci.log

{{quiz:c5-incident-1}}

## incidente-pacote.log

{{quiz:c5-incident-2}}
