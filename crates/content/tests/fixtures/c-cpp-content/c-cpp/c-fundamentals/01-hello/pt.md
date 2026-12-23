+++
title = "Hello"
npc = "Mestre Rita"
hello = ["Vamos compilar."]
after = "Agora roda."
+++

# Exemplos

- Cada arquivo é um exemplo.

## hello.c

```c
#include <stdio.h>

int main(void) { printf("Hello from C\n"); }
```

```output
Hello from C
```

## vector.cpp

```cpp
#include <print>
#include <vector>

int main() {
    std::vector<int> scores{7, 9, 10};
    for (int score : scores) {
        std::println("score {}", score);
    }
    std::println("{} scores", scores.size());
}
```

```output
score 7
score 9
score 10
3 scores
```
