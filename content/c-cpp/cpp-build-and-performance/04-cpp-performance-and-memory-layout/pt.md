+++
title = "Desempenho e disposição na memória"
npc = "Mestra Teodora Gaveta"
hello = [
  "Eu reconheço uma gaveta mal arrumada pelo barulho. A memória é igual.",
  "Antes de deixar qualquer coisa mais rápida, me mostre o que você contou.",
]
after = "Cada coisa no lugar, e nada carregado duas vezes. Agora vá medir."

[techniques.cpp-order-fields-to-avoid-padding]
name = "Ordenar os campos para evitar preenchimento"
desc = "Declare primeiro os membros de maior alinhamento, para os buracos entre eles diminuírem."

[techniques.cpp-count-allocations-in-hot-paths]
name = "Contar alocações nos caminhos quentes"
desc = "Conte quantas vezes uma operação frequente pede memória e tire os pedidos desnecessários."

[techniques.cpp-contiguous-containers-first]
name = "Contêineres contíguos primeiro"
desc = "Comece por um contêiner que guarda os elementos num bloco só, e troque apenas por uma razão medida."
+++

# Tamanho, alinhamento e preenchimento

- Todo tipo tem um alinhamento.
- Buracos cobrem a diferença.
- A ordem muda o tamanho.

## ideia.md

```md
# Tamanho, alinhamento e preenchimento
- Todo tipo tem um tamanho e um alinhamento: o endereço dele é múltiplo do alinhamento.
- Os membros ficam na ordem da declaração. O compilador deixa bytes sem uso, o preenchimento, para manter cada um alinhado.
- O tamanho de uma struct é múltiplo do seu maior alinhamento, então pode haver preenchimento no fim.
- No Linux x86-64, `bool` ocupa 1 byte, `int` 4, `double` e ponteiros 8.
- `offsetof(Tipo, membro)` diz onde um membro começa.
- Veja o cppreference, "Object".
```

```panel
kind = "table"
title = "Frouxa, no Linux x86-64"
header = ["Bytes", "O que há ali"]
rows = [
  ["0", "aberta"],
  ["1 a 7", "preenchimento"],
  ["8 a 15", "preco"],
  ["16", "vip"],
  ["17 a 23", "preenchimento"],
]
```

## disposicao.cpp

```cpp
#include <cstddef>
#include <print>

struct Frouxa {
    bool aberta;
    double preco;
    bool vip;
};

struct Justa {
    double preco;
    bool aberta;
    bool vip;
};

int main() {
    std::println("{} {}", sizeof(Frouxa), offsetof(Frouxa, preco));
    std::println("{} {}", sizeof(Justa), offsetof(Justa, aberta));
    return 0;
}
```

```output
24 8
16 8
```

```notes
5 = "Três membros, 10 bytes de dados."
11 = "Os mesmos membros, o maior alinhamento primeiro."
```

## incidente_memoria.log

{{quiz:c1-incident-1}}

# Contêineres e alocações

- Cada nó é uma alocação.
- Um bloco guarda vários elementos.
- Dá para contar.

## ideia.md

```md
# Contêineres e alocações
- O `std::vector` guarda os elementos num único bloco de memória.
- `std::list`, `std::set` e `std::map` guardam cada elemento num nó próprio, alocado à parte.
- Pedir memória custa tempo, e os nós podem ficar longe uns dos outros.
- Um programa pode substituir o `operator new` global, e assim contar os pedidos.
- Comece pelo `std::vector`; mude quando uma medida mandar.
- Veja as C++ Core Guidelines, "Per.19".
```

## conta_alocacoes.cpp

```cpp
#include <cstdlib>
#include <list>
#include <new>
#include <print>
#include <vector>

static int alocacoes = 0;

void* operator new(std::size_t tamanho) {
    ++alocacoes;
    if (void* memoria = std::malloc(tamanho)) {
        return memoria;
    }
    throw std::bad_alloc{};
}

void operator delete(void* memoria) noexcept { std::free(memoria); }
void operator delete(void* memoria, std::size_t) noexcept { std::free(memoria); }

int main() {
    std::vector<int> fila;
    fila.reserve(100);
    for (int i = 0; i < 100; ++i)
        fila.push_back(i);
    std::println("vector: {}", alocacoes);

    alocacoes = 0;
    std::list<int> corrente;
    for (int i = 0; i < 100; ++i)
        corrente.push_back(i);
    std::println("list: {}", alocacoes);
    return 0;
}
```

```output
vector: 1
list: 100
```

```notes
10 = "Todo `new` do programa passa por aqui."
22 = "Um pedido só, antes do laço."
```

## incidente_requisicoes.log

{{quiz:c2-incident-1}}

# O que o otimizador muda

- Depuração e release diferem.
- Alguns pedidos somem.
- Trabalho sem uso some.

## ideia.md

```md
# O que o otimizador muda
- Em `-O0` o código faz o que você escreveu, passo a passo. Em `-O2` ele só precisa manter o que se pode observar.
- O compilador pode remover um `new` cuja memória ninguém usa; o Clang 23 faz isso aqui.
- A libc++ guarda uma `std::string` de até 22 caracteres dentro do objeto no x86-64: sem alocação.
- `-Rpass=inline` faz o Clang listar as chamadas que ele colocou inline.
- Veja o cppreference, "The as-if rule".
```

## elisao.cpp

```cpp
#include <cstdlib>
#include <new>
#include <print>

static int alocacoes = 0;

void* operator new(std::size_t tamanho) {
    ++alocacoes;
    if (void* memoria = std::malloc(tamanho)) {
        return memoria;
    }
    throw std::bad_alloc{};
}

void operator delete(void* memoria) noexcept { std::free(memoria); }
void operator delete(void* memoria, std::size_t) noexcept { std::free(memoria); }

int main() {
    for (int i = 0; i < 100; ++i) {
        int* rascunho = new int{i};
        delete rascunho;
    }
    std::println("{}", alocacoes);
    return 0;
}
```

```output
100
```

```notes
20 = "Compilado com o comando padrão, sem otimização."
```

## elisao_release.cpp

```cpp
#include <cstdlib>
#include <new>
#include <print>

static int alocacoes = 0;

void* operator new(std::size_t tamanho) {
    ++alocacoes;
    if (void* memoria = std::malloc(tamanho)) {
        return memoria;
    }
    throw std::bad_alloc{};
}

void operator delete(void* memoria) noexcept { std::free(memoria); }
void operator delete(void* memoria, std::size_t) noexcept { std::free(memoria); }

int main() {
    for (int i = 0; i < 100; ++i) {
        int* rascunho = new int{i};
        delete rascunho;
    }
    std::println("{}", alocacoes);
    return 0;
}
```

```output
0
```

```notes
20 = "O mesmo código, compilado com `-O2`."
```

## rpass.log

```text
$ cat taxa.cpp
static int preco_com_taxa(int centavos) { return centavos + 50; }

int main() { return preco_com_taxa(100) == 150 ? 0 : 1; }
$ clang++ -std=c++23 -O2 -Rpass=inline -c taxa.cpp
taxa.cpp:3:21: remark: '_ZL14preco_com_taxai' inlined into 'main' with (cost=-15035, threshold=337) at callsite main:0:21; [-Rpass=inline]
    3 | int main() { return preco_com_taxa(100) == 150 ? 0 : 1; }
      |                     ^
```

```notes
6 = "O Clang informa que a chamada a `preco_com_taxa` da linha 3 virou inline dentro de `main`."
```

## incidente_medida.log

{{quiz:c3-incident-1}}

# Linhas de cache

- A memória anda em linhas.
- Vizinhos chegam juntos.
- Quem escreve pode colidir.

## ideia.md

```md
# Linhas de cache
- O processador move a memória entre a RAM e os caches em blocos chamados linhas de cache: 64 bytes no x86-64.
- Dado lido junto sai mais barato quando fica junto; o processador nunca busca um byte sozinho.
- Duas threads escrevendo em variáveis diferentes da mesma linha atrapalham uma à outra: falso compartilhamento.
- `alignas(64)` faz um objeto começar numa linha nova, ao preço de mais memória.
- Veja o cppreference, "alignas".
- Compare com Rust: a lição `rust-zero-cost-and-memory-layout`.
```

## linhas_de_cache.cpp

```cpp
#include <print>

struct Juntos {
    long acertos;
    long erros;
};

struct Separados {
    alignas(64) long acertos;
    alignas(64) long erros;
};

int main() {
    std::println("{} {}", sizeof(Juntos), sizeof(Separados));
    std::println("{}", alignof(Separados));
    return 0;
}
```

```output
16 128
64
```

```notes
9 = "Cada contador ganha uma linha só dele."
```

## sensor.cpp

{{quiz:c4-trap-1}}

# Extra: como medir

- O tempo depende da máquina.
- Contagens se repetem.
- Um profiler mostra onde.

## ideia.md

```md
# Extra: como medir
- O mesmo programa leva tempos diferentes em máquinas diferentes e até em duas execuções: as lições nunca imprimem tempos.
- A contagem de chamadas ou de comparações é a mesma em toda execução.
- `perf record` amostra qual função está rodando; `perf report` mostra onde as amostras caíram.
- Compile com `-g` para o `perf` ligar as amostras às linhas do código.
- Mude uma coisa e meça de novo.
- Veja o wiki do perf, "Linux kernel profiling with `perf`".
```

## perf.sh

```bash
clang++ -std=c++23 -stdlib=libc++ -O2 -g -fno-omit-frame-pointer -o app app.cpp
perf record -g ./app
perf report
```

```notes
1 = "Mantém os ponteiros de quadro que o `perf` segue para achar quem chamou."
2 = "Amostra o programa enquanto roda; `-g` guarda quem chamou quem."
```

## conta_chamadas.cpp

```cpp
#include <print>
#include <string_view>

static int chamadas = 0;

static std::size_t tamanho_de(std::string_view palavra) {
    ++chamadas;
    return palavra.size();
}

int main() {
    const std::string_view palavra = "broas";
    for (std::size_t i = 0; i < tamanho_de(palavra); ++i) {
    }
    std::println("na condição: {}", chamadas);

    chamadas = 0;
    const std::size_t tamanho = tamanho_de(palavra);
    for (std::size_t i = 0; i < tamanho; ++i) {
    }
    std::println("antes do laço: {}", chamadas);
    return 0;
}
```

```output
na condição: 6
antes do laço: 1
```

```notes
13 = "A condição é avaliada antes de cada volta, e mais uma vez para sair."
18 = "Perguntado uma vez e guardado."
```
