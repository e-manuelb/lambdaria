+++
title = "Cents"
npc = "Treasurer Rita"
hello = ["Let's count money in cents."]
after = "Now no cent gets lost."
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

```kotlin name=total.kt
fun main() {
    val total = 150 + 275
    println(total)
}
```

```output
425
```
