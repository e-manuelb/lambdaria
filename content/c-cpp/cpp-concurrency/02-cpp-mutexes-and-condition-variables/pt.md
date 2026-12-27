+++
title = "Mutexes e condition variables"
npc = "Mestre Otávio Cadeado"
hello = [
  "Uma chave, um cofre, um de cada vez. Quem leva duas chaves precisa combinar a ordem.",
  "E quem espera na porta que pergunte, ao acordar, se o que esperava chegou mesmo.",
]
after = "Cada chave abre um dado, e ninguém dorme esperando um aviso que já passou."

[techniques.cpp-mutex-guards-data-not-code]
name = "O mutex protege dados"
desc = "Diga quais dados cada mutex protege e trave em toda leitura e escrita deles."

[techniques.cpp-scoped-lock-for-several-mutexes]
name = "`scoped_lock` para vários mutexes"
desc = "Trave dois ou mais mutexes juntos com um só `std::scoped_lock`."

[techniques.cpp-one-global-lock-order]
name = "Uma ordem global de locks"
desc = "Quando travar em passos, siga sempre a mesma ordem em todo o programa."

[techniques.cpp-wait-with-a-predicate]
name = "Esperar com predicado"
desc = "Dê ao `wait` uma condição sobre o estado, para cobrir acordadas à toa."

[techniques.cpp-notify-after-changing-state]
name = "Avisar depois de mudar"
desc = "Mude o estado com o mutex travado e só então chame `notify_one` ou `notify_all`."

+++

# std::mutex e lock_guard

- Um dono por vez.
- `lock_guard` destrava sozinho.
- O mutex vive junto do dado.

## ideia.md

```md
# std::mutex
- Só uma thread por vez segura um `std::mutex`; as outras esperam no `lock()`.
- `std::lock_guard` trava ao nascer e destrava ao ser destruído, mesmo com exceção.
- A proteção só existe se todos que tocam o dado travarem o mesmo mutex.
- Guarde o mutex ao lado do dado que ele protege, na mesma classe.
- No Lambdaria, um `Mutex` protege o mapa de praças em `crates/server/src/rooms.rs`; em Rust o mutex embrulha o próprio dado.
- `std::mutex` não é recursivo: travar de novo na mesma thread é comportamento indefinido.
- Veja o cppreference, "std::mutex".
```

## bilheteria.cpp

```cpp
#include <mutex>
#include <print>
#include <thread>
#include <vector>

class Bilheteria {
  public:
    void vender() {
        std::lock_guard trava(mutex_);
        ++vendidos_;
    }
    int vendidos() {
        std::lock_guard trava(mutex_);
        return vendidos_;
    }

  private:
    std::mutex mutex_;
    int vendidos_ = 0;
};

int main() {
    Bilheteria caixa;
    {
        std::vector<std::jthread> filas;
        for (int fila = 0; fila < 4; ++fila) {
            filas.emplace_back([&caixa] {
                for (int i = 0; i < 1000; ++i) {
                    caixa.vender();
                }
            });
        }
    }
    std::println("{}", caixa.vendidos());
    return 0;
}
```

```output
4000
```

```notes
9 = "A trava vale até o fim do bloco."
13 = "A leitura também trava o mesmo mutex."
```

## incidente_cupons.log

{{quiz:c1-incident-1}}

# Dois mutexes

- Ordens opostas podem travar tudo.
- `scoped_lock` trava juntos.
- O TSan vê a inversão.

## ideia.md

```md
# Deadlock
- Deadlock: cada thread segura um mutex e espera o que a outra segura.
- Basta um ciclo nas ordens de travamento para o risco existir.
- `std::scoped_lock trava(a, b)` trava vários mutexes sem deadlock entre si.
- Se os locks são feitos em passos, adote uma ordem única para todo o programa.
- O ThreadSanitizer relata `lock-order-inversion` mesmo quando a execução não travou.
- Veja o cppreference, "std::scoped_lock", e as C++ Core Guidelines, `CP.20` e `CP.21`.
```

## inversao.cpp

```cpp
#include <mutex>
#include <thread>

std::mutex cofre;
std::mutex livro;

int main() {
    std::thread deposito([] {
        std::lock_guard primeiro(cofre);
        std::lock_guard segundo(livro);
    });
    deposito.join();
    std::thread auditoria([] {
        std::lock_guard primeiro(livro);
        std::lock_guard segundo(cofre);
    });
    auditoria.join();
    return 0;
}
```

```output
==================
WARNING: ThreadSanitizer: lock-order-inversion (potential deadlock) (pid=N)
  Cycle in lock order graph: M0 (0x0) => M1 (0x0) => M0

  Mutex M1 acquired here while holding mutex M0 in thread T1:
    ...
    #1 std::__1::mutex::lock() <null> (libc++.so.1+0x0)
    #2 main::$_0::operator()() const inversao.cpp:10:25 (app+0x0)
    ...

    HINT: use TSAN_OPTIONS=second_deadlock_stack=1 to get more informative warning message

  Mutex M0 acquired here while holding mutex M1 in thread T2:
    ...
    #1 std::__1::mutex::lock() <null> (libc++.so.1+0x0)
    #2 main::$_1::operator()() const inversao.cpp:15:25 (app+0x0)
    ...

  Thread T1 (tid=N, finished) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_0, 0>(main::$_0&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main inversao.cpp:8:17 (app+0x0)

  Thread T2 (tid=N, running) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_1, 0>(main::$_1&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main inversao.cpp:13:17 (app+0x0)

SUMMARY: ThreadSanitizer: lock-order-inversion (potential deadlock) ($LLVM/lib/x86_64-unknown-linux-gnu/libc++.so.1+0x0) in std::__1::mutex::lock()
==================
ThreadSanitizer: reported 1 warnings
```

```notes
12 = "Uma thread de cada vez: não trava, mas a ordem invertida fica registrada."
```

## transferencia.cpp

```cpp
#include <mutex>
#include <print>
#include <thread>

struct Conta {
    std::mutex mutex{};
    int saldo = 0;
};

void transferir(Conta& de, Conta& para, int valor) {
    std::scoped_lock trava(de.mutex, para.mutex);
    de.saldo -= valor;
    para.saldo += valor;
}

int main() {
    Conta ana{.saldo = 100};
    Conta bento{.saldo = 100};
    {
        std::jthread a([&] { transferir(ana, bento, 30); });
        std::jthread b([&] { transferir(bento, ana, 10); });
    }
    std::println("{} {}", ana.saldo, bento.saldo);
    return 0;
}
```

```output
80 120
```

```notes
11 = "Os dois mutexes travam juntos, na ordem que for segura."
```

## incidente_congelado.log

{{quiz:c2-incident-1}}

# Condition variables

- Esperar sem girar.
- O predicado manda.
- Mude e depois avise.

## ideia.md

```md
# std::condition_variable
- `cv.wait(trava)` solta o mutex, dorme e trava de novo ao acordar; a trava é um `std::unique_lock`.
- A thread pode acordar sem ninguém ter avisado (acordada à toa).
- `cv.wait(trava, pred)` equivale a `while (!pred()) cv.wait(trava);`.
- Um aviso não fica guardado: se ninguém está dormindo, ele se perde.
- Mude o estado com o mutex travado e depois chame `notify_one` ou `notify_all`.
- Veja o cppreference, "std::condition_variable", e as Core Guidelines, `CP.42`.
```

## cozinha.cpp

```cpp
#include <condition_variable>
#include <mutex>
#include <print>
#include <thread>

std::mutex porta;
std::condition_variable sino;
bool prato_pronto = false;

int main() {
    std::jthread garcom([] {
        std::unique_lock trava(porta);
        sino.wait(trava, [] { return prato_pronto; });
        std::println("garçom leva o prato");
    });
    {
        std::lock_guard trava(porta);
        prato_pronto = true;
    }
    sino.notify_one();
    return 0;
}
```

```output
garçom leva o prato
```

```notes
13 = "Funciona se o aviso vier antes: o predicado é testado antes de dormir."
```

## armadilha_balcao.cpp

{{quiz:c3-trap-1}}

# Fila limitada

- Capacidade fixa.
- Duas condições, dois avisos.
- O produtor rápido espera.

## ideia.md

```md
# Fila limitada
- Uma fila limitada tem lugar para N itens.
- `push` espera haver espaço; `pop` espera haver item.
- Cada condição tem a sua variável, para cada aviso acordar quem interessa.
- `notify_one` acorda uma thread; `notify_all` acorda todas as que esperam.
- O limite freia um produtor mais rápido que o consumidor.
- É o papel que um canal limitado cumpre em Rust.
```

## esteira.cpp

```cpp
#include <condition_variable>
#include <cstddef>
#include <mutex>
#include <print>
#include <queue>
#include <thread>

class Esteira {
  public:
    explicit Esteira(std::size_t lugares) : lugares_(lugares) {}

    void por(int caixa) {
        std::unique_lock trava(mutex_);
        tem_espaco_.wait(trava, [this] { return fila_.size() < lugares_; });
        fila_.push(caixa);
        tem_item_.notify_one();
    }

    int tirar() {
        std::unique_lock trava(mutex_);
        tem_item_.wait(trava, [this] { return !fila_.empty(); });
        int caixa = fila_.front();
        fila_.pop();
        tem_espaco_.notify_one();
        return caixa;
    }

  private:
    std::size_t lugares_;
    std::queue<int> fila_;
    std::mutex mutex_;
    std::condition_variable tem_espaco_;
    std::condition_variable tem_item_;
};

int main() {
    Esteira esteira(2);
    std::jthread produtor([&esteira] {
        for (int caixa = 1; caixa <= 5; ++caixa) {
            esteira.por(caixa);
        }
    });
    int soma = 0;
    for (int i = 0; i < 5; ++i) {
        soma += esteira.tirar();
    }
    std::println("soma: {}", soma);
    return 0;
}
```

```output
soma: 15
```

```notes
15 = "O produtor dorme aqui quando a esteira está cheia."
```

## incidente_aviso.log

{{quiz:c4-incident-1}}

# shared_mutex

- Muitos leitores juntos.
- Um escritor sozinho.
- Para dado muito lido.

## ideia.md

```md
# std::shared_mutex
- `std::shared_mutex` permite muitos leitores juntos ou um único escritor.
- Leitores usam `std::shared_lock`; o escritor usa `std::unique_lock`.
- Sob `shared_lock`, só se lê: escrever ali é uma data race.
- Custa mais que um mutex comum e só compensa com muita leitura e pouca escrita.
```

## cardapio.cpp

```cpp
#include <mutex>
#include <print>
#include <shared_mutex>
#include <thread>

class Cardapio {
  public:
    int preco() const {
        std::shared_lock trava(mutex_);
        return preco_;
    }
    void reajustar(int novo) {
        std::unique_lock trava(mutex_);
        preco_ = novo;
    }

  private:
    mutable std::shared_mutex mutex_;
    int preco_ = 18;
};

int main() {
    Cardapio cardapio;
    cardapio.reajustar(21);
    int a = 0;
    int b = 0;
    {
        std::jthread um([&] { a = cardapio.preco(); });
        std::jthread dois([&] { b = cardapio.preco(); });
    }
    std::println("{} {}", a, b);
    return 0;
}
```

```output
21 21
```

```notes
18 = "`mutable` deixa um método `const` travar o mutex."
```
