+++
title = "Mover um valor"
npc = "Mestra Ferris"
hello = ["Todo valor tem um dono."]
after = "Agora você sabe para onde o valor foi."
+++

# Mover

- Atribuir uma `String` move o valor.

## moves.rs

```rust
fn main() {
    let saudacao = String::from("hello");
    let movida = saudacao;
    println!("movida = {movida}");
    println!("len = {}", movida.len());
}
```

```output
movida = hello
len = 5
```

## index.rs

```rust
fn main() {
    let numeros = vec![10, 20, 30];
    let indice = numeros.len() + 4;
    println!("lendo o indice {indice}");
    let valor = numeros[indice];
    println!("valor = {valor}");
}
```

```output
lendo o indice 7

thread 'main' panicked at index.rs:5:24:
index out of bounds: the len is 3 but the index is 7
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

## borrow.rs

```rust
fn main() {
    let texto = String::from("oi");
    let dono = texto;
    println!("{texto} {dono}");
}
```

```output
error[E0382]: borrow of moved value: `texto`
 --> borrow.rs:4:16
  |
2 |     let texto = String::from("oi");
  |         ----- move occurs because `texto` has type `String`, which does not implement the `Copy` trait
3 |     let dono = texto;
  |                ----- value moved here
4 |     println!("{texto} {dono}");
  |                ^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let dono = texto.clone();
  |                     ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `borrow` (bin "borrow") due to 1 previous error
```

## json.rs

```rust
fn main() {
    let valor = serde_json::json!({ "nome": "Ferris", "patas": 10 });
    println!("{valor}");
}
```

```output
{"nome":"Ferris","patas":10}
```
