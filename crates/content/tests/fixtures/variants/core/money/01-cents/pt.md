+++
title = "Centavos"
npc = "Tesoureira Rita"
hello = ["Vamos contar dinheiro em centavos."]
after = "Agora nenhum centavo se perde."

[techniques.count-cents]
name = "Contar centavos"
desc = "Guardar valores como inteiros de centavos."
+++

# Somar em centavos

- Somas inteiras não perdem centavos.

## Total.java

```java
public class Total {
    public static void main(String[] args) {
        System.out.println(150 + 275);
    }
}
```

```output
425
```

```notes
3 = "Soma de inteiros."
```

```rust name=soma.rs
fn main() {
    let total = 150 + 275;
    println!("{total}");
}
```

```output
425
```

```notes
2 = "Soma de inteiros."
```

## Troco.java

{{quiz:c1-trap}}

## incidente-atraso.log

{{quiz:c1-incident}}

# Centavos em Java

- Em Java, o valor fica num `long`.

## ideia.md

```md
Guarde centavos num long.
```

## Cents.java

{{quiz:c2-trap}}

# Centavos em Rust {track=rust}

- Em Rust, o valor fica num `i64`.

## ideia.md

```md
Guarde centavos num i64.
```

## centavos.rs

```rust
fn main() {
    let centavos: i64 = 425;
    println!("{centavos}");
}
```

```output
425
```

## centavos.rs

{{quiz:c2-rust-trap}}

# Extra: arredondar

- Arredonde só na hora de mostrar.

## ideia.md

```md
Arredonde só no fim.
```
