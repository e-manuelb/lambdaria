+++
title = "Módulos e crates"
npc = "Mestra Lia Estante"
hello = [
  "Bem-vindo à estante. Um projeto é uma prateleira, e cada prateleira tem etiqueta e porta.",
  "Hoje você aprende onde o código mora, quem pode entrar e o que se entrega a quem está de fora.",
]
after = "Bom. Mostre só o que os outros precisam, e o resto da prateleira você arruma como quiser."

[techniques.private-fields-with-a-constructor]
name = "Campos privados com construtor"
desc = "Deixe os campos de um struct privados e crie o valor por uma função que confere as regras. O código de fora não quebra o que só as funções do próprio struct conseguem mudar."

[techniques.narrowest-visibility]
name = "A visibilidade mais estreita"
desc = "Comece privado e abra só até onde precisa: `pub(super)` para o módulo pai, `pub(crate)` para o crate, `pub` só para o que outros crates devem chamar. Abrir um item é uma promessa."

[techniques.reexport-with-pub-use]
name = "Reexportar com `pub use`"
desc = "Mantenha o layout interno privado e exponha os itens úteis num caminho curto com `pub use`. Os arquivos podem mudar de lugar depois, e os caminhos de quem chama continuam os mesmos."
+++

# Pacotes e crates

- Um pacote é o que o `cargo new` cria: um `Cargo.toml` e o código que ele descreve.
- Um crate é o que o compilador constrói, binário ou biblioteca.
- `src/main.rs` é a raiz do crate binário, e `src/lib.rs` é a raiz do crate de biblioteca.

## ideia.md

```md
# Pacotes e crates
- Um pacote é um `Cargo.toml` mais o código que ele descreve. Um crate é uma unidade que o compilador constrói.
- Um crate binário tem um `fn main`. Um crate de biblioteca não tem: outros crates o chamam.
- `src/main.rs` é a raiz do binário do pacote. `src/lib.rs` é a raiz da biblioteca dele.
- Um pacote tem no máximo uma biblioteca e quantos binários quiser: um por arquivo em `src/bin/`.
- O nome do crate é o nome do pacote com cada `-` trocado por `_`.
- Um binário pode usar a biblioteca do próprio pacote por esse nome, como qualquer outra dependência.
- Veja no Lambdaria: `crates/server` tem um `lib.rs` e um `main.rs`, e o `main.rs` importa `lambdaria_server`. O `Cargo.toml` da raiz junta três pacotes do jogo num workspace (ADR 001), e `crates/shared/src/lib.rs` é a biblioteca de que os dois lados dependem.
- Veja o Rust Book, cap. 7 e 14.
```

```notes
3 = "O nome do arquivo decide o papel. Esses padrões dispensam uma entrada `[[bin]]`."
5 = "No `Cargo.toml` o pacote é `lambdaria-shared`. No código, o crate é `lambdaria_shared`."
6 = "Dividir o pacote num `main.rs` fino e numa biblioteca deixa a lógica testável e reaproveitável."
```

```panel
kind = "table"
title = "Onde cada crate começa"
header = ["Arquivo", "Crate que ele cria"]
rows = [
  ["`src/main.rs`", "o binário do pacote"],
  ["`src/lib.rs`", "a biblioteca do pacote"],
  ["`src/bin/ferramenta.rs`", "mais um binário, chamado `ferramenta`"],
]
```

## papeis_crate.rs

```rust
// src/bin/papeis_crate.rs: raiz de um crate binario, por ter um main
fn main() {
    println!("crate: {}", module_path!());
    println!("binario: {}", env!("CARGO_BIN_NAME"));
}
```

```output
crate: papeis_crate
binario: papeis_crate
```

```notes
3 = "`module_path!()` dá o caminho do módulo atual. Na raiz, é o nome do crate."
4 = "O Cargo define `CARGO_BIN_NAME` ao construir um binário, e o `env!` lê essa variável na compilação."
```

# Módulos, arquivos e caminhos

- `mod nome { ... }` cria um módulo dentro do arquivo. `mod nome;` o carrega de outro arquivo.
- Um caminho nomeia um item: `crate::` parte da raiz, `super::` vai ao pai.
- Um módulo é um nome, então um arquivo que ninguém declara com `mod` nunca é compilado.

## ideia.md

```md
# Módulos, arquivos e caminhos
- `mod loja { ... }` declara um módulo no mesmo arquivo. `mod loja;` o carrega de `loja.rs` ou `loja/mod.rs`.
- A árvore de módulos parte da raiz do crate, e cada `mod` é um galho. Um arquivo que ninguém declara não faz parte da árvore.
- Um caminho absoluto começa com `crate::`. Um caminho relativo parte do módulo atual.
- `super::` sobe um módulo, como o `..` num caminho de pastas, e `self::` é o módulo atual.
- Sem caminho nem `use`, um nome de outro módulo não está no escopo.
- Veja no Lambdaria: `crates/shared/src/lib.rs` lista um `pub mod` por arquivo de `src/`, como `chat` e `lang`. Veja o Rust Book, cap. 7.
```

```notes
2 = "Esquecer a linha `mod` é um clássico: o arquivo está lá, mas o compilador nunca o lê."
3 = "Caminhos absolutos sobrevivem a mover quem chama para outro módulo. Os relativos sobrevivem a mover os dois."
```

```panel
kind = "table"
title = "Onde o `mod` procura o código"
header = ["Declaração", "Arquivo"]
rows = [
  ["`mod loja;` em `src/lib.rs`", "`src/loja.rs` ou `src/loja/mod.rs`"],
  ["`mod carrinho;` em `src/loja.rs`", "`src/loja/carrinho.rs`"],
]
```

## caminhos.rs

```rust
// Um crate de verdade poria cada mod num arquivo; um arquivo so mantem isto rodavel.
mod loja {
    pub fn preco(unidades: u32) -> u32 {
        unidades * preco_unitario()
    }

    fn preco_unitario() -> u32 {
        8
    }

    pub mod carrinho {
        pub fn total(unidades: u32) -> u32 {
            super::preco(unidades) + crate::taxa()
        }
    }
}

fn taxa() -> u32 {
    3
}

fn main() {
    println!("{}", loja::preco(4));
    println!("{}", loja::carrinho::total(4));
    println!("{}", crate::loja::carrinho::total(1));
}
```

```output
32
35
11
```

```notes
5 = "Uma chamada pelo nome curto: `preco_unitario` mora no mesmo módulo."
12 = "`super::preco` sobe de `carrinho` para `loja`. `crate::taxa` parte da raiz."
23 = "Caminho relativo, a partir da raiz onde o `main` está."
25 = "A mesma função com um caminho absoluto."
```

## sem_caminho.rs

```rust
mod loja {
    pub fn preco(unidades: u32) -> u32 {
        unidades * 8
    }
}

fn main() {
    println!("{}", preco(4));
}
```

```output
error[E0425]: cannot find function `preco` in this scope
 --> sem_caminho.rs:8:20
  |
8 |     println!("{}", preco(4));
  |                    ^^^^^ not found in this scope
  |
help: consider importing this function
  |
1 + use crate::loja::preco;
  |

For more information about this error, try `rustc --explain E0425`.
error: could not compile `sem_caminho` (bin "sem_caminho") due to 1 previous error
```

```notes
8 = "`preco` mora em `loja`, e o `main` não está lá. O compilador até sugere a linha `use`."
```

## incidente-mod-faltando.log

{{quiz:c2-incident-1}}

# Privacidade

- Tudo é privado por padrão: visível no próprio módulo e nos módulos dentro dele.
- `pub` abre um item, e `pub(crate)` o abre só ao crate.
- Os campos têm privacidade própria, à parte do struct.

## ideia.md

```md
# Privacidade
- Um item sem palavra-chave é privado: o módulo dele e os módulos dentro dele podem usá-lo, e mais ninguém.
- `pub` o deixa visível a quem alcança o caminho. `pub(crate)` para no crate, e `pub(super)` no módulo pai.
- Um `pub struct` não torna os campos públicos: cada campo tem o seu próprio `pub`.
- Um struct com campo privado só pode ser criado por funções do próprio módulo, como `nova`.
- Assim uma regra continua verdadeira: um `saldo` que só o `sacar` mexe segue o que o `sacar` permite.
- Um campo `pub` promete que qualquer valor do tipo serve, em todas as versões seguintes. Fechá-lo quebra quem usa, então comece privado.
- Veja o Rust Book, cap. 7.
```

```notes
4 = "Fora do módulo, um literal do struct falha: ele nomearia o campo privado."
5 = "A regra mora num só lugar."
```

## campos_privados.rs

```rust
mod banco {
    pub struct Conta {
        pub dono: String,
        saldo: u32,
    }

    impl Conta {
        pub fn nova(dono: &str, abertura: u32) -> Conta {
            Conta { dono: dono.to_string(), saldo: abertura }
        }

        pub fn sacar(&mut self, valor: u32) -> bool {
            if valor > self.saldo {
                return false;
            }
            self.saldo -= valor;
            true
        }

        pub fn saldo(&self) -> u32 {
            self.saldo
        }
    }
}

fn main() {
    let mut conta = banco::Conta::nova("Lia", 50);
    println!("{} {}", conta.sacar(30), conta.sacar(30));
    println!("{} tem {}", conta.dono, conta.saldo());
}
```

```output
true false
Lia tem 20
```

```notes
4 = "Sem `pub`: fora de `banco`, ninguém lê nem escreve o campo."
13 = "`sacar` é o único lugar onde o saldo diminui, e ele confere antes."
22 = "Um getter deixa os outros lerem o valor, não alterá-lo."
28 = "30 deixa 20, e um segundo 30 é recusado."
```

## campo_alheio.rs

```rust
mod banco {
    pub struct Conta {
        pub dono: String,
        saldo: u32,
    }

    impl Conta {
        pub fn nova(dono: &str) -> Conta {
            Conta { dono: dono.to_string(), saldo: 0 }
        }
    }
}

fn main() {
    let mut conta = banco::Conta::nova("Lia");
    conta.saldo = 1000;
    println!("{}", conta.dono);
}
```

```output
error[E0616]: field `saldo` of struct `Conta` is private
  --> campo_alheio.rs:16:11
   |
16 |     conta.saldo = 1000;
   |           ^^^^^ private field

For more information about this error, try `rustc --explain E0616`.
error: could not compile `campo_alheio` (bin "campo_alheio") due to 1 previous error
```

```notes
16 = "A escrita pularia o `sacar` e a sua regra, então o compilador a recusa."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-privado.log

{{quiz:c3-incident-1}}

# use, as e pub use

- `use` traz um caminho para o escopo, e você escreve o nome curto.
- `as` dá outro nome ao item importado, para evitar um choque.
- `pub use` reexporta: o item passa a ser alcançável no caminho do `use`.

## ideia.md

```md
# use, as e pub use
- `use crate::loja::carrinho::total;` deixa você escrever `total(2)` no lugar do caminho longo.
- Importe o módulo para funções (`use crate::loja;`, depois `loja::preco()`), e o próprio item para tipos.
- `use std::{fmt, io};` importa dois nomes de uma vez. `use std::fmt::{self, Display};` leva o módulo e um item.
- `as` renomeia: `use std::io::Result as IoResult;` impede que dois tipos `Result` se choquem.
- `use` é privado por padrão. `pub use` também torna o item alcançável nesse novo caminho.
- Um `pub use` deixa o layout privado e expõe o caminho curto: os arquivos mudam, quem chama fica.
- Veja no Lambdaria: `pub use lang::Lang;` em `crates/shared/src/lib.rs` faz de `lambdaria_shared::Lang` um caminho curto para o mesmo tipo de `lambdaria_shared::lang::Lang`.
- Veja o Rust Book, cap. 7.
```

```notes
2 = "Funções são chamadas pelo módulo, e quem lê vê de onde cada uma vem."
4 = "O nome novo existe só neste arquivo."
6 = "Os caminhos de uma biblioteca fazem parte da interface dela, e os arquivos por trás deles não."
```

## reexportar.rs

```rust
mod motor {
    mod regras {
        pub struct Placar(pub u32);

        pub fn bonus(placar: &Placar) -> u32 {
            placar.0 / 10
        }
    }

    pub use self::regras::{Placar, bonus};
}

use motor::{Placar, bonus};

fn main() {
    let placar = Placar(85);
    println!("{}", bonus(&placar));
    println!("{}", motor::bonus(&motor::Placar(40)));
}
```

```output
8
4
```

```notes
2 = "`regras` é privado: o layout dentro de `motor` não faz parte da interface dele."
11 = "O reexport: `motor::Placar` e `motor::bonus` existem, e `motor::regras` fica escondido."
14 = "O `use` traz os nomes curtos para o `main`."
19 = "Um caminho sem `use` também funciona."
```

## apelidos.rs

```rust
use std::fmt::Result as ResultadoFmt;
use std::fmt::{self, Display};
use std::io::Result as ResultadoIo;

struct Nivel(u32);

impl Display for Nivel {
    fn fmt(&self, f: &mut fmt::Formatter) -> ResultadoFmt {
        write!(f, "nivel {}", self.0)
    }
}

fn ler(texto: &str) -> ResultadoIo<Nivel> {
    match texto.trim().parse::<u32>() {
        Ok(n) => Ok(Nivel(n)),
        Err(_) => Err(std::io::Error::other("nao e numero")),
    }
}

fn main() {
    println!("{}", ler(" 7 ").unwrap());
    println!("{}", ler("x").is_err());
}
```

```output
nivel 7
true
```

```notes
1 = "Dois tipos `Result` diferentes moram em `fmt` e em `io`. O `as` dá um nome a cada um."
9 = "O mesmo tipo de `fmt::Result`, com o nome novo."
14 = "`ResultadoIo<Nivel>` é o `Result` de `io`, com `io::Error` como erro."
```

# Extra: dependências, semver e docs.rs

- Uma dependência é uma linha no `Cargo.toml`: `serde_json = "1"`. O `cargo add` a escreve para você.
- A versão é uma exigência, e o Cargo escolhe uma versão que a satisfaz.
- Leia a API de um crate no docs.rs, e a sua própria com `cargo doc --open`.

## ideia.md

```md
# Dependências, semver e docs.rs
- Uma linha `serde_json = "1"` em `[dependencies]` traz o crate do crates.io. O `cargo add serde_json` a escreve.
- Uma versão tem três números, major.minor.patch. Um major novo pode quebrar quem chama, e os outros dois não devem.
- `"1.2.3"` é uma exigência com circunflexo: qualquer versão de 1.2.3 até, mas sem incluir, 2.0.0.
- Antes da 1.0, o número minor faz o papel do major: `"0.3.1"` aceita 0.3.x e para antes da 0.4.0.
- `"~1.2.3"` fica dentro da 1.2.x. `"=1.2.3"` permite só essa versão.
- O `Cargo.lock` guarda a versão exata que o Cargo escolheu. Faça commit dele numa aplicação, e todo build usa as mesmas versões.
- O docs.rs publica a documentação da API de cada versão. O `cargo doc --open` gera a sua.
- Veja no Lambdaria: `[workspace.dependencies]` no `Cargo.toml` da raiz guarda uma exigência por crate para os três. Veja o Rust Book, cap. 14.
```

```notes
4 = "Antes da 1.0, o autor pode quebrar qualquer coisa numa versão minor, então a exigência é mais estreita."
6 = "Sem o arquivo de lock, um build novo poderia pegar uma versão mais nova que a de ontem."
```

```panel
kind = "table"
title = "O que uma exigência aceita"
header = ["Exigência", "Aceita"]
rows = [
  ["`\"1.2.3\"`", "de 1.2.3 até antes da 2.0.0"],
  ["`\"0.3.1\"`", "de 0.3.1 até antes da 0.4.0"],
  ["`\"~1.2.3\"`", "de 1.2.3 até antes da 1.3.0"],
  ["`\"=1.2.3\"`", "só a 1.2.3"],
]
```

## dependencia.rs

```rust
// Cargo.toml: serde_json = "1"
use serde_json::{Value, json};

fn main() {
    let jogador = json!({ "nome": "Lia", "nivel": 3, "tags": ["rust", "cargo"] });
    println!("{jogador}");
    let nivel = jogador["nivel"].as_u64().unwrap_or(0);
    println!("{}", nivel + 1);
    let ausente: &Value = &jogador["guilda"];
    println!("{}", ausente.is_null());
}
```

```output
{"nivel":3,"nome":"Lia","tags":["rust","cargo"]}
4
true
```

```notes
1 = "A linha que traz o crate. O exemplo roda com a versão exata fixada para as lições."
6 = "A macro `json!` monta um valor a partir de um texto parecido com JSON."
8 = "`as_u64` dá um `Option`, porque o campo pode não ser um número."
10 = "Indexar uma chave que não existe dá `null`, não um pânico."
```

## regra_caret.rs

```rust
// Uma regra de circunflexo simplificada, da versao 1.0.0 em diante: mesmo major e nao mais antiga.
fn aceita(exigida: (u32, u32, u32), achada: (u32, u32, u32)) -> bool {
    achada.0 == exigida.0 && achada >= exigida
}

fn main() {
    let exigida = (1, 2, 3);
    println!("{}", aceita(exigida, (1, 2, 3)));
    println!("{}", aceita(exigida, (1, 9, 0)));
    println!("{}", aceita(exigida, (1, 2, 0)));
    println!("{}", aceita(exigida, (2, 0, 0)));
}
```

```output
true
true
false
false
```

```notes
3 = "Tuplas comparam da esquerda, então `achada >= exigida` é a ordem das versões."
9 = "A 1.2.0 é mais antiga que a 1.2.3, então é recusada."
10 = "Um major novo é recusado: pode quebrar quem chama."
```

## incidente-versao.log

{{quiz:c5-incident-1}}
