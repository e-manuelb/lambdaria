+++
title = "Centavos"
npc = "Tesoureira Rita"
hello = ["Vamos contar dinheiro em centavos."]
after = "Agora nenhum centavo se perde."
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

```cpp name=total.cpp
#include <print>

int main() { std::println("{}", 150 + 275); }
```

```output
425
```
