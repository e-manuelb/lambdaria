+++
title = "Testes unitários e de integração"
npc = "Mestra Gertrudes Prova"
hello = [
  "Bem-vindo ao Campo de Provas. Nada sai do porto antes de ser pesado, contado e posto à prova, e o meu livro-caixa lembra de cada caixote que fugiu do teste e do que isso custou.",
  "Hoje você aprende a escrever testes que conferem de verdade, a pô-los ao lado do código ou numa pasta só deles, a esperar um panic pelo motivo certo e a ignorar só o que de fato precisa de um serviço.",
]
after = "Bem provado. Todo teste afirma algo, toda falha diz a sua causa, e nada ficou ignorado sem motivo."

[techniques.every-test-asserts]
name = "Todo teste afirma algo"
desc = "Um teste passa quando não dá panic, então um teste sem `assert!` ou `assert_eq!` não prova nada. Termine cada teste com uma afirmação sobre o resultado, não só com a chamada ao código."

[techniques.test-the-public-api-from-tests]
name = "Teste a API pública em `tests/`"
desc = "Um arquivo em `tests/` é um crate à parte e só enxerga os itens `pub`, como quem usa a biblioteca. Confira a promessa ali, e deixe os ajudantes comuns em `tests/common/mod.rs`, que o Cargo não roda como arquivo de teste."

[techniques.should-panic-with-expected]
name = "Dê um texto `expected` ao `should_panic`"
desc = "Um `#[should_panic]` puro passa com qualquer panic, até com o de um bug em outro ponto. Com `expected = \"...\"` o teste só passa se a mensagem do panic contiver esse texto."

[techniques.ignore-what-needs-a-service]
name = "Ignore só o que precisa de um serviço"
desc = "`#[ignore = \"motivo\"]` pula um teste que precisa de algo que a execução comum não tem, como um banco de dados. Diga o porquê e rode os ignorados de propósito com `cargo test -- --ignored`, para que não apodreçam."

[techniques.doc-tests-stay-true]
name = "Mantenha os doc tests verdadeiros"
desc = "Um bloco de código num comentário `///` de uma biblioteca é compilado e rodado pelo `cargo test`, então o exemplo da documentação não se afasta do código. Marque um bloco com `no_run` ou `ignore` só com um motivo."
+++

# Testes, asserts e `cargo test`

- Uma função marcada com `#[test]` é um teste, e o `cargo test` roda cada um.
- Um teste passa quando retorna e falha quando dá panic.
- `assert!`, `assert_eq!` e `assert_ne!` é que fazem um teste conferir algo.

## ideia.md

```md
# Testes, asserts e `cargo test`
- Uma função marcada com `#[test]` é um teste. O `cargo test` compila o código em modo de teste, roda cada teste e imprime uma linha para cada um, `ok` ou `FAILED`. Por padrão ele roda os testes em paralelo.
- Um teste passa quando retorna e falha quando dá panic. Então um teste vale o que valem as suas afirmações: `assert!` confere uma condição, e `assert_eq!` e `assert_ne!` comparam dois valores e imprimem os dois quando a conferência falha.
- Cada um aceita uma mensagem depois dos valores, escrita como no `format!`. Acrescente uma quando os valores sozinhos não dizem o que deu errado, como faz o segundo exemplo.
- Em `assert_eq!(left, right)` o relatório chama o primeiro valor de `left` e o segundo de `right`. Use a mesma ordem em todos os testes, valor encontrado primeiro e esperado depois, para os relatórios se lerem sempre igual.
- A última linha resume: passaram, falharam, ignorados. As falhas são impressas de novo sob `failures:`. O código de saída é 0 quando tudo está verde e 101 quando um teste falhou, e é isso que um passo de CI lê.
- Um teste que só chama o código e não afirma nada passa sempre que o código não dá panic. A armadilha mostra um.
- Veja no Lambdaria: cada arquivo de `crates/content/tests/it/` é um conjunto de funções `#[test]`, e cada uma é uma linha no relatório do `cargo test`.
- Veja o Rust Book, cap. 11 (escrevendo testes).
```

## primeiros_testes.rs

```rust
fn total_quilos(sacas: &[u32]) -> u32 {
    sacas.iter().sum()
}

fn e_pesada(quilos: u32) -> bool {
    quilos >= 50
}

fn main() {
    println!("{} kg, pesada: {}", total_quilos(&[20, 30]), e_pesada(50));
}

#[test]
fn soma_as_sacas() {
    assert_eq!(total_quilos(&[20, 30, 5]), 55);
}

#[test]
fn lista_vazia_nao_pesa() {
    assert_eq!(total_quilos(&[]), 0);
}

#[test]
fn cinquenta_quilos_e_pesada() {
    assert!(e_pesada(50));
    assert!(!e_pesada(49));
}
```

```output
running 3 tests
test cinquenta_quilos_e_pesada ... ok
test lista_vazia_nao_pesa ... ok
test soma_as_sacas ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
13 = "`#[test]` marca a função como teste. Um panic dentro dela é falha."
15 = "`assert_eq!` compara os dois valores e imprime os dois se forem diferentes."
25 = "`assert!` confere uma condição. O `!` antes da chamada confere que ela é falsa."
```

## assert_falha.rs

```rust
fn taxa_de_carga(quilos: u32) -> u32 {
    quilos * 3 + 10
}

fn main() {
    println!("{}", taxa_de_carga(20));
}

#[test]
fn taxa_da_carga_pequena() {
    assert_eq!(taxa_de_carga(20), 75);
}

#[test]
fn taxa_da_carga_zero() {
    assert_eq!(taxa_de_carga(0), 10);
}

#[test]
fn carga_grande_paga_mais() {
    assert!(taxa_de_carga(100) > 310, "a taxa foi {}", taxa_de_carga(100));
}
```

```output
running 3 tests
test carga_grande_paga_mais ... FAILED
test taxa_da_carga_pequena ... FAILED
test taxa_da_carga_zero ... ok

failures:

---- carga_grande_paga_mais stdout ----

thread 'carga_grande_paga_mais' panicked at assert_falha.rs:21:5:
a taxa foi 310
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- taxa_da_carga_pequena stdout ----

thread 'taxa_da_carga_pequena' panicked at assert_falha.rs:11:5:
assertion `left == right` failed
  left: 70
 right: 75


failures:
    carga_grande_paga_mais
    taxa_da_carga_pequena

test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
11 = "A função dá 70, não 75: este teste falha, e o relatório mostra os dois valores."
21 = "O texto depois da condição é impresso quando a conferência falha."
```

## armadilha.rs

{{quiz:c1-trap-1}}

# Testes ao lado do código

- Um `mod testes` marcado com `#[cfg(test)]` fica no mesmo arquivo e só é compilado pelo `cargo test`.
- `use super::*` deixa o módulo enxergar os itens do pai, os privados também.
- Assim um teste unitário confere uma função privada direto.

## ideia.md

```md
# Testes ao lado do código
- O lugar de costume de um teste unitário é o fim do arquivo que ele testa, num `mod tests` marcado com `#[cfg(test)]`. Esse atributo compila o módulo só no `cargo test`, então o programa final não leva código de teste.
- Um módulo filho enxerga os itens privados do pai. Com `use super::*`, o teste chama funções privadas e lê campos privados sem nenhum `pub`, e por isso um teste unitário confere um detalhe sem alargar a visibilidade.
- O módulo de testes é um módulo comum: pode ter funções de apoio, que não são testes porque não têm `#[test]`.
- Um teste unitário confere uma peça isolada. É rápido e falha perto da causa. O preço é que ele conhece o interior, então uma refatoração pode obrigar você a reescrevê-lo.
- Não torne algo `pub` só para testá-lo. Se o detalhe importa a quem chama, ele pertence à API pública. Se não importa, o teste ao lado do código o alcança do jeito que está.
- Veja no Lambdaria: `crates/content/src/view.rs` tem um módulo `#[cfg(test)]` perto do fim, o mesmo padrão do primeiro exemplo.
- Veja o Rust Book, cap. 11 (organização dos testes).
```

## ajudante_privado.rs

```rust
fn arredonda_para_dez(quilos: u32) -> u32 {
    quilos.div_ceil(10) * 10
}

pub fn rotulo(quilos: u32) -> String {
    format!("{} kg", arredonda_para_dez(quilos))
}

fn main() {
    println!("{}", rotulo(42));
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn arredonda_para_cima() {
        assert_eq!(arredonda_para_dez(41), 50);
    }

    #[test]
    fn mantem_dezenas_exatas() {
        assert_eq!(arredonda_para_dez(40), 40);
    }

    #[test]
    fn rotulo_usa_o_valor_arredondado() {
        assert_eq!(rotulo(41), "50 kg");
    }
}
```

```output
running 3 tests
test testes::arredonda_para_cima ... ok
test testes::mantem_dezenas_exatas ... ok
test testes::rotulo_usa_o_valor_arredondado ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
13 = "O módulo só existe nas compilações de teste."
15 = "`use super::*` traz os itens do pai, os privados também."
19 = "O teste chama uma função privada direto."
```

## campos_privados.rs

```rust
struct Saca {
    quilos: u32,
    molhada: bool,
}

impl Saca {
    fn nova(quilos: u32) -> Saca {
        Saca { quilos, molhada: false }
    }

    fn molhar(&mut self) {
        self.molhada = true;
        self.quilos += self.quilos / 10;
    }
}

fn main() {
    let mut saca = Saca::nova(40);
    saca.molhar();
    println!("{} kg, molhada: {}", saca.quilos, saca.molhada);
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn molhar_soma_um_decimo() {
        let mut saca = Saca::nova(40);
        saca.molhar();
        assert_eq!(saca.quilos, 44);
    }

    #[test]
    fn saca_nova_esta_seca() {
        assert!(!Saca::nova(10).molhada);
    }
}
```

```output
running 2 tests
test testes::molhar_soma_um_decimo ... ok
test testes::saca_nova_esta_seca ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
2 = "Os campos não têm `pub`: só este módulo e os filhos dele podem lê-los."
31 = "O teste lê `saca.quilos` direto. Um módulo filho enxerga os itens privados do pai."
```

## incidente-release.log

{{quiz:c2-incident-1}}

# `tests/`, a API pública e os ajudantes

- Um arquivo `.rs` em `tests/` é um crate à parte que usa a sua biblioteca por fora.
- Ele só enxerga os itens `pub`, então testa a promessa, não os detalhes.
- Os ajudantes comuns ficam em `tests/common/mod.rs`.

## ideia.md

````md
# `tests/`, a API pública e os ajudantes
- O Cargo compila cada arquivo `.rs` posto direto em `tests/` como um crate separado, que depende da sua biblioteca como um usuário de fora. Ele só alcança os itens `pub`: é um teste da promessa, e continua valendo enquanto você reescreve o interior.
- Um crate que só tem `src/main.rs` não pode ser importado, então nada em `tests/` conseguiria usá-lo. O caminho de costume é um `src/lib.rs` com a lógica e um `main.rs` fino que a chama.
- Um arquivo em `tests/common/mod.rs` não é compilado como arquivo de teste, porque o Cargo só pega os arquivos direto em `tests/`. Um arquivo de teste acrescenta `mod common;` e chama `common::...`. Um `tests/common.rs` apareceria no relatório como arquivo de teste com 0 testes.
- Este é o layout:

```text
porto/
  Cargo.toml
  src/
    lib.rs
  tests/
    common/
      mod.rs
    arredonda.rs
    rotulos.rs
```

- O executor destas lições compila um binário por exemplo, então uma pasta `tests/` não pode ser rodada aqui, e você não vê saída para ela. O primeiro exemplo abaixo roda um módulo de apoio dividido por dois módulos de teste, e o segundo mostra onde a fronteira do `pub` barra quem chama.
- Veja no Lambdaria: `crates/content/tests/it/` tem um arquivo por área (`run.rs`, `quiz.rs`, `lessons.rs`) e uma pasta `common`; o `main.rs` dali declara todos com `mod`, então o Cargo compila um só crate de teste.
- Veja o Rust Book, cap. 11 (testes de integração).
````

## apoio_comum.rs

```rust
fn mais_pesado(romaneio: &[(&'static str, u32)]) -> Option<&'static str> {
    romaneio.iter().max_by_key(|linha| linha.1).map(|linha| linha.0)
}

fn total(romaneio: &[(&'static str, u32)]) -> u32 {
    romaneio.iter().map(|linha| linha.1).sum()
}

fn main() {
    let romaneio = [("sal", 40), ("corda", 5)];
    println!("{:?} de {} kg", mais_pesado(&romaneio), total(&romaneio));
}

#[cfg(test)]
mod apoio {
    pub fn romaneio_de_exemplo() -> Vec<(&'static str, u32)> {
        vec![("sal", 40), ("farinha", 25), ("corda", 5)]
    }
}

#[cfg(test)]
mod busca {
    use super::{apoio, mais_pesado};

    #[test]
    fn acha_o_mais_pesado() {
        assert_eq!(mais_pesado(&apoio::romaneio_de_exemplo()), Some("sal"));
    }
}

#[cfg(test)]
mod soma {
    use super::{apoio, total};

    #[test]
    fn soma_cada_linha() {
        assert_eq!(total(&apoio::romaneio_de_exemplo()), 70);
    }
}
```

```output
running 2 tests
test busca::acha_o_mais_pesado ... ok
test soma::soma_cada_linha ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
14 = "Este módulo de apoio só existe nas compilações de teste."
16 = "`pub`, para que os módulos irmãos possam chamá-lo."
27 = "Os dois módulos de teste montam o mesmo exemplo por um só ajudante."
```

## so_o_publico.rs

```rust
mod livro {
    pub fn registra(quilos: u32) -> u32 {
        confere(quilos);
        quilos
    }

    fn confere(quilos: u32) {
        assert!(quilos > 0, "entrada vazia");
    }
}

fn main() {
    println!("{}", livro::registra(5));
    livro::confere(0);
}
```

```output
error[E0603]: function `confere` is private
  --> so_o_publico.rs:14:12
   |
14 |     livro::confere(0);
   |            ^^^^^^^ private function
   |
note: the function `confere` is defined here
  --> so_o_publico.rs:7:5
   |
 7 |     fn confere(quilos: u32) {
   |     ^^^^^^^^^^^^^^^^^^^^^^^

For more information about this error, try `rustc --explain E0603`.
error: could not compile `so_o_publico` (bin "so_o_publico") due to 1 previous error
```

```notes
2 = "`pub`: o código de fora de `livro` pode chamar `registra`."
7 = "Sem `pub`: `confere` é um detalhe deste módulo."
14 = "`main` fica fora de `livro`, então esta chamada é recusada. Um arquivo em `tests/` está na mesma posição."
```

# `should_panic`, `Result` e `#[ignore]`

- `#[should_panic(expected = "...")]` só passa quando a mensagem do panic tem esse texto.
- Um teste pode devolver `Result`, e o `?` funciona dentro dele.
- `#[ignore]` pula um teste, e o relatório o conta.

## ideia.md

```md
# `should_panic`, `Result` e `#[ignore]`
- `#[should_panic]` passa quando o código dá panic. Puro, aceita qualquer panic, até o de um bug em outra linha. Com `expected = "texto"` a mensagem precisa conter esse texto, ou o teste falha, como mostra o primeiro exemplo.
- Um teste pode devolver `Result<(), E>` quando `E` implementa `Debug`: `Ok(())` passa, `Err(e)` falha. Assim o `?` funciona num teste, mas não junto com `should_panic`.
- `#[ignore]` tira o teste da execução comum, e o relatório o conta como `ignored`. `#[ignore = "motivo"]` imprime o motivo. Serve para quem precisa de um serviço.
- Ignorado quer dizer não rodado. `cargo test -- --ignored` roda só eles. Um CI que nunca pede por eles nunca os roda.
- Veja no Lambdaria: os testes `#[ignore]` de `crates/content/tests/it/run.rs` rodam no workflow de conteúdo com `--ignored`.
- Veja o Rust Book, cap. 11 (controlando os testes).
```

## panico_esperado.rs

```rust
fn divide_carga(quilos: u32, carros: u32) -> u32 {
    assert!(carros > 0, "nao da para dividir entre zero carros");
    quilos / carros
}

fn main() {
    println!("{}", divide_carga(90, 3));
}

#[test]
fn divide_por_igual() {
    assert_eq!(divide_carga(90, 3), 30);
}

#[test]
#[should_panic(expected = "zero carros")]
fn recusa_zero_carros() {
    divide_carga(90, 0);
}

#[test]
#[should_panic(expected = "negativo")]
fn motivo_errado_e_pego() {
    divide_carga(90, 0);
}
```

```output
running 3 tests
test divide_por_igual ... ok
test motivo_errado_e_pego - should panic ... FAILED
test recusa_zero_carros - should panic ... ok

failures:

---- motivo_errado_e_pego stdout ----

thread 'motivo_errado_e_pego' panicked at panico_esperado.rs:2:5:
nao da para dividir entre zero carros
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
note: panic did not contain expected string
      panic message: "nao da para dividir entre zero carros"
 expected substring: "negativo"

failures:
    motivo_errado_e_pego

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
16 = "A mensagem do panic precisa conter este texto."
22 = "O panic é sobre carros, não sobre este texto, então o teste falha."
```

## testes_ignorados.rs

```rust
fn planeja_rota(paradas: u32) -> u32 {
    paradas * 2
}

fn main() {
    println!("{}", planeja_rota(3));
}

#[test]
fn planeja_rota_curta() {
    assert_eq!(planeja_rota(3), 6);
}

#[test]
#[ignore = "precisa do servico real do porto"]
fn reserva_atracadouro_online() {
    panic!("o servico nao responde");
}

#[test]
#[ignore]
fn planeja_a_temporada_toda() {
    assert_eq!(planeja_rota(1000), 2000);
}
```

```output
running 3 tests
test planeja_a_temporada_toda ... ignored
test planeja_rota_curta ... ok
test reserva_atracadouro_online ... ignored, precisa do servico real do porto

test result: ok. 1 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
15 = "`ignore` com motivo: o motivo é impresso no relatório."
```

## incidente-ignorados.log

{{quiz:c4-incident-1}}

# Extra: nomes de testes, filtros e doc tests

- `cargo test texto` roda só os testes cujo caminho contém `texto`.
- Um teste que passa esconde a saída, e um que falha a mostra.
- Numa biblioteca, os exemplos nos comentários `///` também são testes.

## ideia.md

````md
# Extra: nomes de testes, filtros e doc tests
- O nome de um teste é o seu caminho completo, como `pesos::testes::tara_tira_dois`. `cargo test tara` roda todo teste cujo caminho contém `tara`, e `cargo test pesos::` roda um módulo. `-- --exact` pede o caminho inteiro, e `-- --list` só lista os testes.
- O Cargo também escolhe o alvo: `--lib`, `--bin nome`, `--test arquivo` para um arquivo de `tests/`, e `--doc`.
- Os testes de um binário rodam em threads paralelas, então não podem dividir um arquivo, um global ou uma porta. Para um de cada vez, passe `-- --test-threads=1`, que o executor destas lições também usa para manter a ordem fixa.
- A saída de um teste que passa é capturada e escondida. Um teste que falha imprime o que escreveu acima da sua falha. Para ver tudo, passe `-- --nocapture`.
- Numa biblioteca, um bloco de código num comentário `///` é um doc test: o `cargo test` compila cada um como um programinha que usa o crate por fora, e o roda. O relatório tem uma seção `Doc-tests` própria. Uma linha que começa com `# ` é compilada mas fica escondida na documentação renderizada. Um bloco marcado `no_run` só é compilado, e `ignore` é pulado, então dê um motivo a cada um no texto em volta.
- Só crates de biblioteca têm doc tests. Um crate binário não tem, então os exemplos aqui mostram o bloco como texto:

```rust
/// Arredonda um peso para a próxima dezena de quilos.
///
/// ```
/// use porto::arredonda_para_dez;
/// assert_eq!(arredonda_para_dez(41), 50);
/// ```
pub fn arredonda_para_dez(quilos: u32) -> u32 {
    quilos.div_ceil(10) * 10
}
```

- Veja no Lambdaria: a opção `--ignored` está na nota no topo de `crates/content/tests/it/run.rs`, e é por ela que o workflow de conteúdo alcança esses testes.
- Veja o Rust Book, cap. 11 (controlando como os testes rodam), e o cap. 14 para os comentários de documentação.
````

## nomes_de_testes.rs

```rust
mod pesos {
    pub fn tara(quilos: u32) -> u32 {
        quilos.saturating_sub(2)
    }

    #[cfg(test)]
    mod testes {
        #[test]
        fn tara_tira_dois() {
            assert_eq!(super::tara(10), 8);
        }

        #[test]
        fn tara_para_no_zero() {
            assert_eq!(super::tara(1), 0);
        }
    }
}

mod etiquetas {
    pub fn marca(nome: &str) -> String {
        nome.to_uppercase()
    }

    #[cfg(test)]
    mod testes {
        #[test]
        fn marca_e_maiuscula() {
            assert_eq!(super::marca("sal"), "SAL");
        }
    }
}

fn main() {
    println!("{} {}", etiquetas::marca("sal"), pesos::tara(10));
}
```

```output
running 3 tests
test etiquetas::testes::marca_e_maiuscula ... ok
test pesos::testes::tara_para_no_zero ... ok
test pesos::testes::tara_tira_dois ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
7 = "O caminho de cada teste começa pelo módulo: `pesos::testes::...`."
26 = "Outro módulo com seus próprios `testes`: outro caminho."
```

## saida_capturada.rs

```rust
fn caixas_necessarias(itens: u32) -> u32 {
    itens.div_ceil(12)
}

fn main() {
    println!("{}", caixas_necessarias(30));
}

#[test]
fn passa_quieto() {
    println!("contando 30 itens");
    assert_eq!(caixas_necessarias(30), 3);
}

#[test]
fn falha_barulhenta() {
    println!("contando 25 itens");
    assert_eq!(caixas_necessarias(25), 2);
}
```

```output
running 2 tests
test falha_barulhenta ... FAILED
test passa_quieto ... ok

failures:

---- falha_barulhenta stdout ----
contando 25 itens

thread 'falha_barulhenta' panicked at saida_capturada.rs:18:5:
assertion `left == right` failed
  left: 3
 right: 2
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    falha_barulhenta

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
11 = "A saída de um teste que passa é capturada e nunca aparece."
17 = "A saída de um teste que falha é impressa junto com a falha."
```

## incidente-crachas.log

{{quiz:c5-incident-1}}
