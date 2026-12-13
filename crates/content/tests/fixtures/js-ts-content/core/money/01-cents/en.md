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

```typescript name=total.ts
const total: number = 150 + 275;
console.log(total);
```

```output
425
```
