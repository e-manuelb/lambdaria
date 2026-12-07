+++
title = "Cents"
npc = "Treasurer Rita"
hello = ["Let's count money in cents."]
after = "Now no cent gets lost."

[techniques.count-cents]
name = "Count cents"
desc = "Keep amounts as whole numbers of cents."
+++

# Adding in cents

- Whole-number sums lose no cents.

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
3 = "A sum of integers."
```

```rust name=total.rs
fn main() {
    let total = 150 + 275;
    println!("{total}");
}
```

```output
425
```

```notes
2 = "A sum of integers."
```

## Change.java

{{quiz:c1-trap}}

## incident-drift.log

{{quiz:c1-incident}}

# Cents in Java

- In Java, the amount lives in a `long`.

## idea.md

```md
Keep cents in a long.
```

## Cents.java

{{quiz:c2-trap}}

# Cents in Rust {track=rust}

- In Rust, the amount lives in an `i64`.

## idea.md

```md
Keep cents in an i64.
```

## cents.rs

```rust
fn main() {
    let cents: i64 = 425;
    println!("{cents}");
}
```

```output
425
```

## cents.rs

{{quiz:c2-rust-trap}}

# Extra: rounding

- Round only when you show the amount.

## idea.md

```md
Round only at the end.
```
