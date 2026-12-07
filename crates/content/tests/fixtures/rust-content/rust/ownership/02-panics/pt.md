+++
title = "Pânico"
npc = "Mestre Pânico"
hello = ["Um índice fora do vetor para o programa."]
after = "Agora você sabe ler um pânico."
+++

# Índice fora do vetor

- Indexar além do fim de um `Vec` causa um pânico.

## index.rs

```rust
fn main() {
    let numeros = vec![10, 20, 30];
    let indice: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    println!("lendo o indice {indice}");
    let valor = numeros[indice];
    println!("valor = {valor}");
}
```

```output
lendo o indice 7

thread 'main' (37832362) panicked at src/main.rs:5:24:
index out of bounds: the len is 3 but the index is 7
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
