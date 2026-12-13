+++
title = "WebAssembly e tamanho do binário"
npc = "Mestre Anselmo Enxuto"
hello = [
  "Bem-vindo à Sala de Poda. O que vai para o navegador viaja por uma estrada estreita, e cada byte que deixamos é um byte que o jogador espera.",
  "Hoje você aprende a dizer para qual máquina compila, a manter o navegador a um braço de distância, a dar ao build um perfil feito para o tamanho e a medir o que sobrou antes de cortar qualquer coisa.",
]
after = "Carga podada. O alvo foi nomeado, o navegador ficou atrás de uma camada fina, e cada corte foi medido antes de ser mantido."

[techniques.build-for-the-wasm-target]
name = "Nomeie o alvo e filtre por ele"
desc = "Compile o código do navegador com `--target wasm32-unknown-unknown` e deixe o código que precisa de sistema operacional fora desse build com `#[cfg(target_arch = \"wasm32\")]`."

[techniques.thin-browser-layer]
name = "Mantenha o navegador atrás de uma camada fina"
desc = "Ponha as chamadas ao `web-sys` em poucos módulos pequenos, atrás de uma trait, para que as regras compartilhadas nunca dependam do navegador e rodem no `cargo test` comum."

[techniques.size-profile-for-wasm]
name = "Dê ao build wasm um perfil de tamanho"
desc = "Um perfil próprio que herda o `release` e define `opt-level = \"z\"`, `lto` e `codegen-units = 1`, sem informação de debug, para o download ficar tão pequeno quanto o build consegue."

[techniques.measure-the-gzip-size]
name = "Meça o tamanho com gzip e só depois ache o que é grande"
desc = "Compare o tamanho em `gzip -9`, que é o que o jogador baixa, e agrupe os maiores itens por crate antes de cortar qualquer coisa."
+++

# Alvos e `wasm32-unknown-unknown`

- Um triple de alvo nomeia a CPU, o fornecedor e o sistema para os quais um build é feito.
- `wasm32-unknown-unknown` é uma máquina de 32 bits sem sistema operacional: a do navegador.
- `cfg(target_arch = "wasm32")` põe código dentro ou fora de um build, conforme o alvo.

## ideia.md

````md
# Alvos e `wasm32-unknown-unknown`
- `cargo build` gera código para a máquina em que você está, o host. `--target <triple>` pede outra. Um triple se lê cpu-fornecedor-sistema, como em `x86_64-unknown-linux-gnu`, e às vezes uma quarta parte nomeia a ABI. O primeiro exemplo divide três.
- `wasm32-unknown-unknown` é WebAssembly: ponteiros de 32 bits, então um módulo endereça no máximo 4 GiB, e nenhum sistema. A `std` ainda compila, mas tudo o que precisa de sistema operacional (arquivos, threads, sockets, o relógio) é um substituto que falha ou dá pânico. As funções do próprio navegador entram pelo wasm-bindgen, no próximo capítulo.
- Instale o alvo uma vez e passe-o ao comando do cargo. A saída vai para `target/wasm32-unknown-unknown/`. Estes comandos não são rodados aqui:

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo clippy --target wasm32-unknown-unknown
```

- Um só código pode servir a duas máquinas: `#[cfg(target_arch = "wasm32")]` põe um item dentro ou fora do build. `target_os` é o sistema, `unknown` neste alvo, então nunca lê `wasm32`. `feature = "nome"` testa uma feature do cargo, que alguém liga. O segundo exemplo tem um nome com dois corpos, e a execução nativa fica com o segundo.
- Veja no Lambdaria: o `rust-toolchain.toml` lista o alvo wasm, o CI analisa o cliente com `cargo clippy -p lambdaria-client --target wasm32-unknown-unknown`, e `window_width` em `crates/client/src/ui/dock/map.rs` tem um corpo para o navegador e outro que devolve `None` para os testes no host.
- Veja o Rust Book, cap. 14.
````

## partes_do_triple.rs

```rust
fn descrever(triple: &str) {
    let partes: Vec<&str> = triple.split('-').collect();
    let bits = if partes[0] == "wasm32" { 32 } else { 64 };
    let sistema = if partes[2] == "unknown" { "nenhum" } else { partes[2] };
    println!("{triple}: cpu {}, ponteiros de {bits} bits, sistema {sistema}", partes[0]);
}

fn main() {
    descrever("x86_64-unknown-linux-gnu");
    descrever("aarch64-apple-darwin");
    descrever("wasm32-unknown-unknown");
}
```

```output
x86_64-unknown-linux-gnu: cpu x86_64, ponteiros de 64 bits, sistema linux
aarch64-apple-darwin: cpu aarch64, ponteiros de 64 bits, sistema darwin
wasm32-unknown-unknown: cpu wasm32, ponteiros de 32 bits, sistema nenhum
```

```notes
2 = "O triple se divide nos hifens: cpu, fornecedor, sistema."
3 = "A única máquina de 32 bits das três."
4 = "`unknown` no lugar do sistema quer dizer que não há nenhum."
```

## porta_de_alvo.rs

```rust
#[cfg(target_arch = "wasm32")]
fn anfitriao() -> &'static str {
    "o navegador"
}

#[cfg(not(target_arch = "wasm32"))]
fn anfitriao() -> &'static str {
    "um processo nativo"
}

fn main() {
    println!("rodando em {}", anfitriao());
    println!("largura do ponteiro aqui: {} bits", usize::BITS);
    println!("um espaço de endereços de 32 bits: {} GiB", (1u64 << 32) >> 30);
}
```

```output
rodando em um processo nativo
largura do ponteiro aqui: 64 bits
um espaço de endereços de 32 bits: 4 GiB
```

```notes
1 = "Compilada só quando o alvo é wasm."
6 = "O build nativo fica com este corpo."
13 = "64 aqui; compilada para wasm32, a mesma linha imprimiria 32."
14 = "Ponteiros de 32 bits chegam a 2^32 bytes, não mais."
```

# wasm-bindgen, web-sys e Leptos

- O WebAssembly só passa números; o wasm-bindgen escreve a cola para texto, closures e objetos do JS.
- O `web-sys` é a face em Rust das APIs do navegador, uma feature do cargo para cada API.
- As chamadas ao navegador ficam numa camada fina atrás de uma trait, e as regras acima dela rodam no `cargo test`.

## ideia.md

````md
# wasm-bindgen, web-sys e Leptos
- Uma função WebAssembly recebe e devolve números. O wasm-bindgen gera cola dos dois lados, e assim o Rust chama o JavaScript e o JavaScript chama o Rust com texto, closures e objetos. Essa cola é código no seu download.
- Atravessar tem preço. Um número vai como ele mesmo. Um `&str` é copiado para dentro ou para fora da memória do módulo, e convertido entre o UTF-8 do Rust e o UTF-16 do JavaScript. O primeiro exemplo conta os dois lados.
- O `web-sys` guarda ligações geradas para as APIs da Web: `Window`, `Storage`, `WebSocket`. Cada API fica atrás de uma feature do cargo própria, desligada por padrão, e você só paga pelas que lista:

```toml
web-sys = { version = "0.3", features = ["Storage", "Window"] }
```

- O Leptos trabalha acima de tudo isso. Você escreve `view!` e signals, e ele alcança a página pelo mesmo `web-sys`.
- Mantenha as chamadas ao navegador em poucos módulos pequenos, atrás de uma trait. As regras acima delas rodam então num mapa em memória no `cargo test`, e só um tipo pequeno precisa de um navegador. O segundo exemplo é essa costura.
- Veja no Lambdaria: a ADR 008 pede uma camada fina. `crates/client/src/storage.rs` tem a trait `Store`, com `Browser` sobre `web_sys::Storage` no jogo e um mapa nos testes. O passo "Shared crate purity" do `.github/workflows/ci.yml` falha se o `lambdaria-shared` depender do `web-sys`.
- Veja o Rust Book, cap. 14.
````

## travessia_de_texto.rs

```rust
fn main() {
    let nivel: u32 = 7;
    println!("um u32 atravessa como um número de {} bytes", size_of_val(&nivel));

    let palavra = "ação";
    println!("texto: {palavra}");
    println!("no módulo (UTF-8): {} bytes", palavra.len());
    println!("na string do JS (UTF-16): {} unidades", palavra.encode_utf16().count());
    println!("uma cópia é feita no caminho, nos dois sentidos");
}
```

```output
um u32 atravessa como um número de 4 bytes
texto: ação
no módulo (UTF-8): 6 bytes
na string do JS (UTF-16): 4 unidades
uma cópia é feita no caminho, nos dois sentidos
```

```notes
3 = "Um número atravessa como ele mesmo."
7 = "Texto do Rust é UTF-8."
8 = "Texto do JavaScript conta unidades UTF-16."
```

## costura_do_store.rs

```rust
use std::collections::BTreeMap;

trait Store {
    fn ler(&self, chave: &str) -> Option<String>;
    fn gravar(&mut self, chave: &str, valor: &str);
}

struct Memoria(BTreeMap<String, String>);

impl Store for Memoria {
    fn ler(&self, chave: &str) -> Option<String> {
        self.0.get(chave).cloned()
    }

    fn gravar(&mut self, chave: &str, valor: &str) {
        self.0.insert(chave.to_string(), valor.to_string());
    }
}

fn contar_visita(store: &mut impl Store) -> u32 {
    let vistas = store.ler("visitas").and_then(|texto| texto.parse().ok()).unwrap_or(0);
    store.gravar("visitas", &(vistas + 1).to_string());
    vistas + 1
}

fn main() {
    let mut store = Memoria(BTreeMap::new());
    for _ in 0..3 {
        println!("visita {}", contar_visita(&mut store));
    }
    println!("guardado: {:?}", store.ler("visitas"));
}
```

```output
visita 1
visita 2
visita 3
guardado: Some("3")
```

```notes
3 = "A costura: tudo o que as regras pedem ao navegador."
8 = "Um mapa em memória. No navegador, um tipo sobre `web_sys::Storage` toma o lugar."
20 = "A regra serve para qualquer `Store`, então roda no `cargo test`."
```

# Perfis de tamanho

- O navegador paga por cada byte que baixa, então o build wasm ganha um perfil de tamanho próprio.
- `opt-level = "z"`, `lto`, `codegen-units = 1`, `panic = "abort"` e `strip` trocam tempo de build ou velocidade por tamanho.
- A informação de debug fica fora do que é entregue, e cada ajuste é medido antes de ser mantido.

## ideia.md

````md
# Perfis de tamanho
- O navegador baixa o módulo antes da primeira tela, então o tamanho conta mais que o último pedaço de velocidade. Dê ao cliente um perfil próprio e escolha cada linha:
- `opt-level = "z"` otimiza para o tamanho. `"s"` também, e guarda mais velocidade.
- `lto = true` otimiza entre todos os crates de uma vez e descarta o código que nada alcança. `codegen-units = 1` deixa o otimizador ver o crate inteiro, ao preço de um build mais lento.
- `panic = "abort"` descarta o código que desenrola a pilha. Em `wasm32-unknown-unknown` o pânico já aborta, então a linha não acrescenta nada ali.
- `strip` tira símbolos e seções de debug do arquivo. `debug` acrescenta informação de debug, que o navegador nunca lê: deixe desligado num perfil que vai para a entrega.
- O primeiro exemplo monta o perfil como o `inherits` faz: copie o `release` e mude duas linhas. No segundo, uma tabela `package."*"` alcança as dependências, não os membros do workspace. Um membro que ninguém nomeia, como o `lambdaria-shared`, fica com o valor do próprio perfil.
- Veja no Lambdaria: `[profile.wasm-release]` no `Cargo.toml` da raiz herda o `release` e define `lto` e `codegen-units = 1`, com `"z"` para o crate do cliente e, pelo `"*"`, para as dependências. O `crates/client/index.html` entrega o perfil ao Trunk.
- Veja o Rust Book, cap. 14.
````

## fusao_de_perfil.rs

```rust
#[derive(Clone, Copy)]
struct Perfil {
    opt_level: &'static str,
    lto: bool,
    codegen_units: u32,
    debug: bool,
}

fn mostrar(nome: &str, p: Perfil) {
    println!("{nome}: opt-level {}, lto {}, codegen-units {}, debug {}", p.opt_level, p.lto, p.codegen_units, p.debug);
}

fn main() {
    let release = Perfil { opt_level: "3", lto: false, codegen_units: 16, debug: false };
    let wasm_release = Perfil { lto: true, codegen_units: 1, ..release };
    let menor = Perfil { opt_level: "z", ..wasm_release };
    mostrar("release", release);
    mostrar("wasm-release", wasm_release);
    mostrar("wasm-release, crate do cliente", menor);
}
```

```output
release: opt-level 3, lto false, codegen-units 16, debug false
wasm-release: opt-level 3, lto true, codegen-units 1, debug false
wasm-release, crate do cliente: opt-level z, lto true, codegen-units 1, debug false
```

```notes
15 = "`inherits = \"release\"` mais as duas linhas que mudam."
16 = "Uma tabela `package` muda mais uma linha."
```

## escolha_de_override.rs

```rust
struct Crate {
    nome: &'static str,
    membro: bool,
}

fn opt_level(c: &Crate, nomeados: &[(&str, &'static str)], estrela: &'static str, base: &'static str) -> &'static str {
    if let Some((_, nivel)) = nomeados.iter().find(|(nome, _)| *nome == c.nome) {
        return nivel;
    }
    if !c.membro { estrela } else { base }
}

fn main() {
    let crates = [
        Crate { nome: "lambdaria-client", membro: true },
        Crate { nome: "lambdaria-shared", membro: true },
        Crate { nome: "leptos", membro: false },
        Crate { nome: "serde", membro: false },
    ];
    let nomeados = [("lambdaria-client", "z")];
    for c in &crates {
        println!("{}: opt-level {}", c.nome, opt_level(c, &nomeados, "z", "3"));
    }
}
```

```output
lambdaria-client: opt-level z
lambdaria-shared: opt-level 3
leptos: opt-level z
serde: opt-level z
```

```notes
7 = "A tabela com o nome do crate vence primeiro."
10 = "`\"*\"` alcança dependências, não membros."
```

## armadilha.toml

{{quiz:c3-trap-1}}

# Medindo o tamanho com gzip e achando o que é grande

- Servidores enviam o `.wasm` comprimido, então o jogador baixa o tamanho em gzip, que o CI imprime a cada execução.
- Para reduzir o número, ache primeiro quem tem os bytes: agrupe-os por crate.

## ideia.md

````md
# Medindo o tamanho com gzip e achando o que é grande
- Um tamanho cru pode enganar. Texto repetido encolhe a quase nada no gzip, e bytes densos encolhem pouco. O primeiro exemplo comprime dois buffers do mesmo tamanho.
- O passo do CI lê exatamente isso. À mão (não rodado aqui):

```bash
trunk build --release
gzip -9c dist/*.wasm | wc -c
```

- Um número sozinho não diz onde cortar. Uma ferramenta de tamanho como o `twiggy top` lista os maiores itens de um `.wasm`, e o `twiggy monos` lista código genérico copiado muitas vezes. Agrupe os itens por crate e uma função grande muitas vezes vira uma dependência inteira.
- Um orçamento é um limite que o time escolhe e com o qual o CI compara.
- Veja no Lambdaria: o passo "Report .wasm size" do `.github/workflows/ci.yml`.
- Veja o Rust Book, cap. 14.
````

## distancia_do_gzip.rs

```rust
use std::process::Command;

fn tamanho_gzip(dados: &[u8]) -> usize {
    let caminho = std::env::temp_dir().join("distancia_do_gzip.bin");
    std::fs::write(&caminho, dados).unwrap();
    Command::new("gzip").arg("-9c").arg(&caminho).output().unwrap().stdout.len()
}

fn main() {
    let nomes = "core::fmt::write\n".repeat(600).into_bytes();
    let ruido: Vec<u8> = (0..9600u32).map(|n| (n.wrapping_mul(2654435761) >> 24) as u8).collect();
    for (rotulo, dados) in [("nomes", &nomes), ("ruído", &ruido)] {
        println!("{rotulo}: {} bytes crus, gzip -9 abaixo de um décimo: {}", dados.len(), tamanho_gzip(dados) * 10 < dados.len());
    }
}
```

```output
nomes: 10200 bytes crus, gzip -9 abaixo de um décimo: true
ruído: 9600 bytes crus, gzip -9 abaixo de um décimo: false
```

```notes
9 = "Nomes repetidos, como numa tabela de símbolos."
10 = "Bytes sem padrão."
```

## maiores_por_crate.rs

```rust
use std::collections::BTreeMap;

const SIMBOLOS: [(&str, u32); 4] = [
    ("lambdaria_client::scene::draw", 52_400),
    ("leptos::view::mount", 41_200),
    ("serde_json::de::parse", 33_800),
    ("leptos::reactive::run", 30_100),
];

fn main() {
    let mut por_crate: BTreeMap<&str, u32> = BTreeMap::new();
    for (simbolo, bytes) in SIMBOLOS {
        *por_crate.entry(simbolo.split("::").next().unwrap()).or_default() += bytes;
    }
    for (nome, bytes) in por_crate {
        println!("{nome:<16} {bytes:>7} bytes");
    }
}
```

```output
lambdaria_client   52400 bytes
leptos             71300 bytes
serde_json         33800 bytes
```

```notes
13 = "O crate é o texto antes do primeiro `::`."
```

## incidente-ci.log

{{quiz:c4-incident-1}}

# Extra: tempos de compilação

- Todo ajuste de tamanho tem preço em tempo de build: LTO e uma unidade de codegen deixam o build mais lento.
- O Cargo recompila um crate quando ele ou um crate abaixo dele muda, então o grafo de crates define o custo.
- Pergunte com o comando mais barato que responde, e compile o perfil de tamanho só para a pergunta de tamanho.

## ideia.md

````md
# Extra: tempos de compilação
- `lto` e `codegen-units = 1` são o motivo de o `wasm-release` compilar devagar: uma unidade significa que o otimizador trabalha em todo o código sem paralelismo. O primeiro exemplo é um modelo. As funções são distribuídas em unidades, e uma chamada que cruza a fronteira de uma unidade não pode ser inlinada sem LTO. Mais unidades dão mais dessas chamadas, e elas compilam em paralelo.
- O Cargo recompila um crate quando seu código, ou um crate de que ele depende, muda. O segundo exemplo percorre os crates do Lambdaria: editar o `lambdaria-shared` recompila os quatro, e editar o cliente recompila só ele mesmo. Um crate que muitos usam deve ficar pequeno e estável.
- Faça a pergunta mais barata. O `cargo check` para antes da geração de código e acha erros de tipo. O `cargo test` roda os testes no host. Só uma pergunta de tamanho precisa do perfil de tamanho, que roda no CI e não a cada salvamento. O `cargo build --timings` escreve um relatório de quais crates tomam o tempo.
- Veja no Lambdaria: a lista `members` do `Cargo.toml` da raiz e os caminhos `lambdaria-` em cada `crates/*/Cargo.toml` dão o grafo do segundo exemplo.
- Veja o Rust Book, cap. 14.
````

## divisao_em_unidades.rs

```rust
fn main() {
    // Sete chamadas entre seis funções, numeradas de 0 a 5: (origem, destino).
    let chamadas = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (4, 5), (2, 5)];
    for unidades in [1, 2, 3] {
        let cruzam = chamadas.iter().filter(|(de, para)| de % unidades != para % unidades).count();
        println!("{unidades} unidade(s): {cruzam} de {} chamadas cruzam a fronteira", chamadas.len());
    }
}
```

```output
1 unidade(s): 0 de 7 chamadas cruzam a fronteira
2 unidade(s): 5 de 7 chamadas cruzam a fronteira
3 unidade(s): 6 de 7 chamadas cruzam a fronteira
```

```notes
3 = "Sete chamadas entre seis funções: (origem, destino)."
5 = "Uma chamada entre duas unidades não pode ser inlinada sem LTO."
```

## conjunto_recompilado.rs

```rust
const USOS: [(&str, &str); 4] = [
    ("client", "shared"),
    ("content", "shared"),
    ("server", "shared"),
    ("server", "content"),
];

fn recompilados(mudou: &'static str) -> Vec<&'static str> {
    let mut conjunto = vec![mudou];
    loop {
        let antes = conjunto.len();
        for (usuario, usado) in USOS {
            if conjunto.contains(&usado) && !conjunto.contains(&usuario) {
                conjunto.push(usuario);
            }
        }
        if conjunto.len() == antes {
            break;
        }
    }
    conjunto.sort();
    conjunto
}

fn main() {
    for mudou in ["shared", "content", "client", "server"] {
        println!("edite {mudou}: recompila {}", recompilados(mudou).join(", "));
    }
}
```

```output
edite shared: recompila client, content, server, shared
edite content: recompila content, server
edite client: recompila client
edite server: recompila server
```

```notes
1 = "Quem usa quem, entre os crates do Lambdaria."
13 = "Quem usa um crate recompilado é recompilado também."
21 = "Ordenado, para a saída ser igual a cada execução."
```
