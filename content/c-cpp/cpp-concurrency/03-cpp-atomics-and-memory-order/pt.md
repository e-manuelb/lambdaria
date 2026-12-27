+++
title = "Atômicos e modelo de memória"
npc = "Mestra Iara Centelha"
hello = [
  "Uma faísca passa inteira ou não passa. Um valor atômico também.",
  "Mas a faísca só ilumina o que você ordenou antes dela.",
]
after = "Agora você sabe o que um atômico garante, e também o que ele não promete."

[techniques.cpp-atomic-for-shared-counters]
name = "`std::atomic` em contadores"
desc = "Para um contador ou sinalizador compartilhado, use `std::atomic` em vez de um tipo comum."

[techniques.cpp-publish-with-release-and-acquire]
name = "Publicar com release e acquire"
desc = "Escreva o dado, faça `store` com release e leia o sinalizador com acquire antes do dado."

[techniques.cpp-read-modify-write-in-one-step]
name = "Ler e gravar numa só operação"
desc = "Use `fetch_add` ou um laço de `compare_exchange_weak`, nunca `load` seguido de `store`."

+++

# std::atomic e fetch_add

- Operação indivisível.
- Sem lock para um contador.
- `fetch_add` devolve o anterior.

## ideia.md

```md
# std::atomic
- Operações em `std::atomic<T>` são indivisíveis e não formam data race.
- `fetch_add(n)` soma e devolve o valor anterior; `++` e `+=` também são indivisíveis.
- `load()` lê e `store(v)` grava; cada um é indivisível sozinho.
- Duas operações indivisíveis seguidas não viram uma só.
- Veja o cppreference, "std::atomic".
- É o par de `AtomicUsize` do Rust; o `next_id` em `crates/server/src/rooms.rs` é um atômico.
```

## catraca.cpp

```cpp
#include <atomic>
#include <print>
#include <thread>
#include <vector>

int main() {
    std::atomic<int> entradas{0};
    {
        std::vector<std::jthread> catracas;
        for (int c = 0; c < 4; ++c) {
            catracas.emplace_back([&entradas] {
                for (int i = 0; i < 10000; ++i) {
                    entradas.fetch_add(1);
                }
            });
        }
    }
    std::println("{}", entradas.load());
    return 0;
}
```

```output
40000
```

```notes
13 = "Quatro threads, sem mutex, e o total sai exato."
```

# compare_exchange

- Troca só se nada mudou.
- Falhou? `expected` é atualizado.
- Sempre num laço.

## ideia.md

```md
# Comparar e trocar
- `x.compare_exchange_weak(esperado, novo)` grava `novo` só se `x` ainda vale `esperado`.
- Se falhar, grava em `esperado` o valor atual, e você tenta de novo.
- A versão `weak` pode falhar sem motivo, por isso mora num laço.
- A versão `strong` não falha à toa e serve para uma tentativa única.
```

## recorde.cpp

```cpp
#include <atomic>
#include <print>
#include <thread>
#include <vector>

void registrar(std::atomic<int>& recorde, int pontos) {
    int atual = recorde.load();
    while (pontos > atual && !recorde.compare_exchange_weak(atual, pontos)) {
    }
}

int main() {
    std::atomic<int> recorde{0};
    {
        std::vector<std::jthread> partidas;
        for (int pontos : {41, 77, 12, 63}) {
            partidas.emplace_back([&recorde, pontos] { registrar(recorde, pontos); });
        }
    }
    std::println("{}", recorde.load());
    return 0;
}
```

```output
77
```

```notes
8 = "Se outra thread subiu o recorde, `atual` é renovado e a condição é testada de novo."
```

## incidente_fila.log

{{quiz:c2-incident-1}}

# Release e acquire

- Publicar um dado.
- Release grava, acquire lê.
- `seq_cst` é o padrão.

## ideia.md

```md
# Ordem de memória
- Sem argumento, as operações usam `memory_order_seq_cst`: uma ordem única que todas as threads veem.
- `store(v, std::memory_order_release)` publica tudo o que a thread escreveu antes dele.
- Um `load(std::memory_order_acquire)` que lê esse valor passa a ver essas escritas.
- O par vale só para o que veio antes do `store`; o que vem depois não está coberto.
- `wait(antigo)` dorme enquanto o valor for `antigo`; `notify_one` acorda quem dorme.
- Veja o cppreference, "std::memory_order".
```

## cardapio_do_dia.cpp

```cpp
#include <atomic>
#include <print>
#include <string>
#include <thread>

std::string prato;
std::atomic<bool> pronto{false};

int main() {
    std::jthread leitor([] {
        pronto.wait(false, std::memory_order_acquire);
        std::println("hoje: {}", prato);
    });
    prato = "moqueca";
    pronto.store(true, std::memory_order_release);
    pronto.notify_one();
    return 0;
}
```

```output
hoje: moqueca
```

```notes
14 = "Primeiro o dado."
15 = "Depois o sinal, com release."
```

## armadilha_tabela.cpp

{{quiz:c3-trap-1}}

## incidente_config.log

{{quiz:c3-incident-1}}

# relaxed e false sharing

- Só o contador importa.
- relaxed não ordena o resto.
- Vizinhos disputam a linha.

## ideia.md

```md
# relaxed
- `memory_order_relaxed` mantém a operação indivisível, mas não ordena outras leituras e escritas.
- Serve para estatísticas cujo valor não libera acesso a nenhum outro dado.
- Atômicos vizinhos na mesma linha de cache disputam essa linha entre núcleos: isso é false sharing.
- O resultado continua certo, só a velocidade sofre; `alignas(64)` separa os dados em linhas diferentes.
```

## estatisticas.cpp

```cpp
#include <atomic>
#include <print>
#include <thread>
#include <vector>

struct alignas(64) Gaveta {
    std::atomic<long> visitas{0};
};

int main() {
    std::vector<Gaveta> gavetas(2);
    {
        std::jthread a([&] { gavetas[0].visitas.fetch_add(3, std::memory_order_relaxed); });
        std::jthread b([&] { gavetas[1].visitas.fetch_add(4, std::memory_order_relaxed); });
    }
    std::println("{}", gavetas[0].visitas.load() + gavetas[1].visitas.load());
    std::println("{}", alignof(Gaveta));
    return 0;
}
```

```output
7
64
```

```notes
6 = "Cada gaveta começa numa linha de cache de 64 bytes (x86-64)."
16 = "O join já ordenou tudo: aqui a soma é exata."
```

## incidente_metricas.log

{{quiz:c4-incident-1}}

# Lock-free com cautela

- Difícil de acertar.
- Pouco ganho sem medição.
- Comece pelo mutex.

## ideia.md

```md
# Antes de tirar o lock
- Atômicos protegem um valor por operação; um invariante entre dois valores precisa de outra coisa.
- `is_always_lock_free` diz se o tipo dispensa lock interno nesta plataforma.
- Uma estrutura sem lock precisa resolver ordem, reuso de memória e testes difíceis.
- Meça antes: um mutex pouco disputado costuma bastar (Core Guidelines `CP.100`).
```

## tamanhos.cpp

```cpp
#include <atomic>
#include <print>

struct Ficha {
    long campos[8];
};

int main() {
    std::println("int: {}", std::atomic<int>::is_always_lock_free);
    std::println("Ficha: {}", std::atomic<Ficha>::is_always_lock_free);
    return 0;
}
```

```output
int: true
Ficha: false
```

```notes
10 = "Com 64 bytes, a biblioteca usaria um lock por dentro."
```
