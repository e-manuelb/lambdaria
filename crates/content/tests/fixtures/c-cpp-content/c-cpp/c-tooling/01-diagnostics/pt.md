+++
title = "Diagnostics"
npc = "Mestre Rita"
hello = ["Vamos compilar."]
after = "Agora roda."
+++

# Exemplos

- Cada arquivo é um exemplo.

## undeclared.c

```c
int main(void) { return total; }
```

```output
undeclared.c:1:25: error: use of undeclared identifier 'total'
    1 | int main(void) { return total; }
      |                         ^~~~~
1 error generated.
```

## link.c

```c
int price_of(int item);

int main(void) { return price_of(1); }
```

```output
/usr/bin/ld: link.o: in function `main':
link.c:(.text+0x0): undefined reference to `price_of'
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

## moved.cpp

```cpp
#include <string>
#include <utility>

int main() {
    std::string name = "Rita";
    std::string owner = std::move(name);
    return static_cast<int>(name.size() + owner.size());
}
```

```output
1 warning generated.
moved.cpp:7:29: warning: 'name' used after it was moved [bugprone-use-after-move]
    7 |     return static_cast<int>(name.size() + owner.size());
      |                             ^
moved.cpp:6:25: note: move occurred here
    6 |     std::string owner = std::move(name);
      |                         ^
```
