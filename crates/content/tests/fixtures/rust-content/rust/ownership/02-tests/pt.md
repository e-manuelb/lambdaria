+++
title = "Testes"
npc = "Mestre Teste"
hello = ["Um teste roda o seu código por você."]
after = "Agora você sabe ler um relatório de testes."
+++

# Testes e lints

- `cargo test` roda as funções marcadas com `#[test]`.

## sums.rs

```rust
fn soma(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", soma(2, 3));
}

#[cfg(test)]
mod testes {
    use super::soma;

    #[test]
    fn soma_dois_numeros() {
        assert_eq!(soma(2, 3), 5);
    }

    #[test]
    fn soma_com_zero() {
        assert_eq!(soma(7, 0), 7);
    }
}
```

```output
running 2 tests
test testes::soma_com_zero ... ok
test testes::soma_dois_numeros ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## lint.rs

```rust
fn main() {
    let numeros = [1, 2, 3];
    let vazio = numeros.len() == 0;
    println!("vazio = {vazio}");
}
```

```output
warning: length comparison to zero
 --> lint.rs:3:17
  |
3 |     let vazio = numeros.len() == 0;
  |                 ^^^^^^^^^^^^^^^^^^ help: using `is_empty` is clearer and more explicit: `numeros.is_empty()`
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#len_zero
  = note: `#[warn(clippy::len_zero)]` on by default

warning: `lint` (bin "lint") generated 1 warning (run `cargo clippy --fix --bin "lint" -p lint -- ` to apply 1 suggestion)
```
