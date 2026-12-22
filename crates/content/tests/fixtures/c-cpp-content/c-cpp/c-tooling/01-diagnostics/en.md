+++
title = "Diagnostics"
npc = "Master Rita"
hello = ["Let us compile."]
after = "Now it runs."
+++

# Examples

- Each file is one example.

## undeclared.c

```c
int main(void) { return total; }
```

```output
TODO
```

## link.c

```c
int price_of(int item);

int main(void) { return price_of(1); }
```

```output
TODO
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
TODO
```
