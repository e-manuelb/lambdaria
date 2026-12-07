+++
title = "Mover um valor"
npc = "Mestra Ferris"
hello = ["Todo valor tem um dono."]
after = "Agora você sabe para onde o valor foi."
+++

# Mover

- Atribuir uma `String` move o valor.

## main.rs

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

## digits.rs

```rust
fn main() {
    let mut buffer = itoa::Buffer::new();
    let texto = buffer.format(1_234_567u64);
    println!("{texto} tem {} digitos", texto.len());
}
```

```output
1234567 tem 7 digitos
```
