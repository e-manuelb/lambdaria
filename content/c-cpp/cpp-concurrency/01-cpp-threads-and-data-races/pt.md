+++
title = "Threads e data races"
npc = "Mestra Nara Fuso"
hello = [
  "Toda roda desta tecelagem gira sozinha. O trabalho é saber quando cada uma para.",
  "Quem solta um fio sem segurar a ponta volta para desfazer nó.",
]
after = "Agora cada fio tem dono, e nunca dois mexem no mesmo ponto sem acordo."

[techniques.cpp-jthread-so-no-thread-is-forgotten]
name = "`jthread` para não esquecer thread"
desc = "Prefira `std::jthread`: o destrutor faz o join, também em retornos antecipados e exceções."

[techniques.cpp-run-tests-under-thread-sanitizer]
name = "Testes com ThreadSanitizer"
desc = "Compile os testes com `-fsanitize=thread` para que a data race apareça como relatório."

[techniques.cpp-share-data-read-only]
name = "Compartilhar só leitura"
desc = "Entre threads, dados compartilhados só de leitura; cada thread escreve no próprio lugar."

+++

# std::thread e join

- Cada thread roda uma função.
- `join` espera o fim.
- Sem join nem detach, o programa morre.

## ideia.md

```md
# std::thread
- `std::thread t(f, args...)` começa a executar `f` em outra thread.
- `t.join()` bloqueia até a função terminar.
- `t.joinable()` diz se o objeto ainda é dono de uma thread sem join nem detach.
- Destruir um `std::thread` ainda joinable chama `std::terminate`.
- Veja o cppreference, "std::thread".
```

## fornos.cpp

```cpp
#include <functional>
#include <print>
#include <thread>

void assar(int paes, int& assados) {
    for (int i = 0; i < paes; ++i) {
        ++assados;
    }
}

int main() {
    int primeiro = 0;
    int segundo = 0;
    std::thread a(assar, 300, std::ref(primeiro));
    std::thread b(assar, 200, std::ref(segundo));
    a.join();
    b.join();
    std::println("{} {}", primeiro, segundo);
    return 0;
}
```

```output
300 200
```

```notes
14 = "Os argumentos são copiados; `std::ref` passa uma referência."
```

## sem_join.cpp

```cpp
#include <cstdlib>
#include <exception>
#include <print>
#include <thread>

void ao_terminar() {
    std::println("terminate chamado");
    std::_Exit(3);
}

int main() {
    std::set_terminate(ao_terminar);
    {
        std::thread ajudante([] {});
    }
    std::println("nunca aparece");
    return 0;
}
```

```output
terminate chamado
exit status 3
```

```notes
15 = "O bloco acaba com a thread ainda joinable, mesmo que a função já tenha voltado."
```

# std::jthread

- O destrutor faz o join.
- `detach` solta a thread.
- A ordem de declaração importa.

## ideia.md

```md
# std::jthread
- `std::jthread` (C++20) faz `join` no destrutor, também quando o bloco sai por exceção.
- Os objetos locais são destruídos na ordem inversa da declaração.
- `detach()` separa a thread do objeto: ninguém mais espera por ela.
- Uma thread separada continua usando o que capturou, mesmo depois que o dono some.
- Veja o cppreference, "std::jthread".
```

## remessas.cpp

```cpp
#include <print>
#include <thread>
#include <vector>

int main() {
    std::vector<int> pesos(3, 0);
    {
        std::vector<std::jthread> equipe;
        for (int i = 0; i < 3; ++i) {
            equipe.emplace_back([&pesos, i] { pesos[i] = (i + 1) * 10; });
        }
    }
    for (int peso : pesos) {
        std::println("{}", peso);
    }
    return 0;
}
```

```output
10
20
30
```

```notes
6 = "O vetor tem o tamanho final antes de qualquer thread começar."
12 = "Aqui os três destrutores já fizeram o join."
```

## armadilha_relatorio.cpp

{{quiz:c2-trap-1}}

## incidente_desligamento.log

{{quiz:c2-incident-1}}

# Data race

- Duas threads, um dado, uma escrita.
- É comportamento indefinido.
- O ThreadSanitizer aponta as linhas.

## ideia.md

```md
# Data race
- Há uma data race quando duas threads acessam o mesmo objeto, ao menos uma escreve, os acessos não são ambos atômicos e nada os ordena.
- É comportamento indefinido: o resultado pode parecer certo por anos.
- Criar uma thread e fazer o join ordenam a memória: o que veio antes fica visível.
- Uma pausa com `sleep_for` não ordena nada entre threads.
- `-fsanitize=thread` observa a execução e relata os dois acessos.
- Veja o cppreference, "Memory model", e a documentação do Clang, "ThreadSanitizer".
```

## vendas.cpp

```cpp
#include <chrono>
#include <print>
#include <thread>

int vendidos = 0;

int main() {
    std::thread site([] { vendidos = vendidos + 1; });
    std::thread balcao([] {
        std::this_thread::sleep_for(std::chrono::milliseconds(200));
        vendidos = vendidos + 1;
    });
    site.join();
    balcao.join();
    std::println("{}", vendidos);
    return 0;
}
```

```output
==================
WARNING: ThreadSanitizer: data race (pid=N)
  Write of size 4 at 0x0 by thread T2:
    #0 main::$_1::operator()() const vendas.cpp:11:18 (app+0x0)
    ...

  Previous write of size 4 at 0x0 by thread T1:
    #0 main::$_0::operator()() const vendas.cpp:8:36 (app+0x0)
    ...

  As if synchronized via sleep:
    ...
    #1 std::__1::this_thread::sleep_for(std::__1::chrono::duration<long long, std::__1::ratio<1l, 1000000000l>> const&) <null> (libc++.so.1+0x0)
    #2 main::$_1::operator()() const vendas.cpp:10:9 (app+0x0)
    ...

  Location is global 'vendidos' of size 4 at 0x0 (app+0x0)

  Thread T2 (tid=N, running) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_1, 0>(main::$_1&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main vendas.cpp:9:17 (app+0x0)

  Thread T1 (tid=N, finished) created by main thread at:
    ...
    #2 std::__1::thread::thread[abi:nqe230108]<main::$_0, 0>(main::$_0&&) $LLVM/bin/../include/c++/v1/__thread/thread.h:227:16 (app+0x0)
    #3 main vendas.cpp:8:17 (app+0x0)

SUMMARY: ThreadSanitizer: data race vendas.cpp:11:18 in main::$_1::operator()() const
==================
ThreadSanitizer: reported 1 warnings
```

```notes
10 = "A pausa só fixa quem aparece como segundo no relatório; a race continua."
```

## incidente_contagem.log

{{quiz:c3-incident-1}}

# Compartilhar com segurança

- Leitura compartilhada é segura.
- Cada thread escreve no próprio lugar.
- Some tudo depois do join.

## ideia.md

```md
# Sem disputa
- Várias threads podem ler o mesmo objeto, desde que ninguém o altere enquanto isso.
- Marcar como `const` o que as threads só leem registra a intenção do código.
- Objetos distintos, como dois elementos de um vetor (mas não de um `vector<bool>`), podem ser escritos por threads diferentes.
- Junte os resultados depois do join e imprima numa ordem fixa.
- No Rust, o compilador recusa boa parte desses compartilhamentos (`Send` e `Sync`); em C++ a conferência é sua.
```

## orcamento.cpp

```cpp
#include <cstddef>
#include <print>
#include <thread>
#include <vector>

int somar(const std::vector<int>& precos, std::size_t de, std::size_t ate) {
    int total = 0;
    for (std::size_t i = de; i < ate; ++i) {
        total += precos[i];
    }
    return total;
}

int main() {
    const std::vector<int> precos{12, 7, 30, 1};
    int esquerda = 0;
    int direita = 0;
    {
        std::jthread a([&] { esquerda = somar(precos, 0, 2); });
        std::jthread b([&] { direita = somar(precos, 2, 4); });
    }
    std::println("{} + {} = {}", esquerda, direita, esquerda + direita);
    return 0;
}
```

```output
19 + 31 = 50
```

```notes
19 = "Cada thread escreve só na sua variável."
```

## incidente_fatias.log

{{quiz:c4-incident-1}}

# A camada de baixo

- C11 tem `<threads.h>`.
- POSIX tem pthreads.
- Em C, o join é manual.

## ideia.md

```md
# Threads em C
- `thrd_create` recebe a função e um `void*` com o argumento; a função devolve `int`.
- `thrd_join(t, &codigo)` espera e pode entregar o `int` devolvido.
- `thrd_detach(t)` abre mão de esperar.
- Não há destrutor: esquecer o join fica por sua conta.
- No Linux, `std::thread` é construído sobre pthreads.
```

## mesa.c

```c
#include <stdio.h>
#include <threads.h>

static int servir(void* arg) {
    int* pratos = arg;
    *pratos += 1;
    return 0;
}

int main(void) {
    int pratos = 7;
    thrd_t ajudante;
    if (thrd_create(&ajudante, servir, &pratos) != thrd_success) {
        return 1;
    }
    thrd_join(ajudante, nullptr);
    printf("%d\n", pratos);
    return 0;
}
```

```output
8
```

```notes
16 = "Só depois do join é seguro ler `pratos`."
```
