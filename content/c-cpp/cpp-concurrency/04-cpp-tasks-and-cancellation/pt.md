+++
title = "Tarefas, futures e cancelamento"
npc = "Mestre Baltazar Recado"
hello = [
  "Mando o recado e guardo o canhoto: é nele que a resposta volta, boa ou ruim.",
  "E todo mensageiro precisa saber a hora de voltar para casa.",
]
after = "Nenhuma tarefa some sem resposta, e a casa fecha com todos de volta."

[techniques.cpp-bounded-queue-for-backpressure]
name = "Fila limitada para frear"
desc = "Limite a fila de trabalho para que quem produz sinta quando o pool não dá conta."

[techniques.cpp-stop-token-in-every-worker-loop]
name = "`stop_token` em todo laço"
desc = "Todo laço de worker testa o `stop_token` ou espera com ele."

[techniques.cpp-join-every-worker-on-shutdown]
name = "Join em todo worker ao desligar"
desc = "No desligamento, pare de aceitar, avise os workers e espere cada um terminar."

[techniques.cpp-call-get-on-every-future]
name = "Chamar `get` em todo future"
desc = "Guarde o future e chame `get`: é por ele que o erro da tarefa chega."

+++

# std::async e future

- Uma tarefa, um resultado.
- Escolha a política.
- `get` uma vez.

## ideia.md

```md
# std::async
- `std::async(std::launch::async, f)` roda `f` em outra thread e devolve um `std::future`.
- Com `std::launch::deferred`, `f` só roda quando alguém pede o resultado, na própria thread de quem pede.
- Sem política, a biblioteca escolhe uma das duas.
- `get()` espera, devolve o valor e só pode ser chamado uma vez.
- O destrutor do future criado por `std::async` com `launch::async` espera a tarefa terminar.
- Veja o cppreference, "std::async".
- Diferente do `async`/`await` do Rust, aqui não há runtime agendando tarefas: cada `launch::async` usa uma thread.
```

## orcamentos.cpp

```cpp
#include <future>
#include <print>

int cotar(int metros) { return metros * 25; }

int main() {
    auto parede = std::async(std::launch::async, cotar, 4);
    auto depois = std::async(std::launch::deferred, [] {
        std::println("calculando o telhado");
        return 900;
    });
    std::println("antes do get");
    std::println("{}", parede.get());
    std::println("{}", depois.get());
    return 0;
}
```

```output
antes do get
100
calculando o telhado
900
```

```notes
8 = "Nada roda ainda: a tarefa adiada espera o `get`."
```

## armadilha_avisos.cpp

{{quiz:c1-trap-1}}

# promise e exceções

- Uma ponta escreve.
- A outra lê.
- A exceção viaja junto.

## ideia.md

```md
# std::promise
- `std::promise<T>` é a ponta que escreve; `get_future()` entrega a ponta que lê.
- A promise só se move, não se copia.
- `set_value` entrega o valor; `set_exception(std::current_exception())` entrega o erro.
- `get()` relança na thread que pediu a exceção guardada, inclusive a de `std::async`.
- Uma promise destruída sem resposta faz `get()` lançar `std::future_error`.
- Veja o cppreference, "std::promise".
```

## cofre.cpp

```cpp
#include <exception>
#include <future>
#include <print>
#include <stdexcept>
#include <thread>

void abrir(std::promise<int> resposta) {
    try {
        throw std::runtime_error("combinação errada");
    } catch (...) {
        resposta.set_exception(std::current_exception());
    }
}

int main() {
    std::promise<int> pedido;
    auto resultado = pedido.get_future();
    std::jthread chaveiro(abrir, std::move(pedido));
    try {
        std::println("{}", resultado.get());
    } catch (const std::runtime_error& erro) {
        std::println("falhou: {}", erro.what());
    }
    return 0;
}
```

```output
falhou: combinação errada
```

```notes
19 = "A promise se move para a thread; o future fica aqui."
```

## incidente_silencio.log

{{quiz:c2-incident-1}}

# Pool de threads

- Poucos workers, muitas tarefas.
- Fila com limite.
- Fechar antes de esperar.

## ideia.md

```md
# Pool fixo
- Um pool cria N workers uma vez e eles tiram tarefas de uma fila.
- Cada worker roda uma tarefa de cada vez, fora do lock da fila.
- Com fila limitada, quem envia espera quando ela está cheia.
- Para encerrar, marque a fila como fechada, avise todos e faça o join.
```

## oficina.cpp

```cpp
#include <condition_variable>
#include <cstddef>
#include <functional>
#include <mutex>
#include <print>
#include <queue>
#include <thread>
#include <vector>

struct Fila {
    std::mutex mutex;
    std::condition_variable mudou;
    std::queue<int> pecas;
    bool fechada = false;
};

void enviar(Fila& fila, int peca) {
    std::unique_lock trava(fila.mutex);
    fila.mudou.wait(trava, [&fila] { return fila.pecas.size() < 3; });
    fila.pecas.push(peca);
    fila.mudou.notify_all();
}

void trabalhar(Fila& fila, std::vector<int>& prontas) {
    while (true) {
        std::unique_lock trava(fila.mutex);
        fila.mudou.wait(trava, [&fila] { return fila.fechada || !fila.pecas.empty(); });
        if (fila.pecas.empty()) {
            return;
        }
        int peca = fila.pecas.front();
        fila.pecas.pop();
        fila.mudou.notify_all();
        trava.unlock();
        prontas[static_cast<std::size_t>(peca)] = peca * peca;
    }
}

int main() {
    Fila fila;
    std::vector<int> prontas(8, 0);
    {
        std::vector<std::jthread> workers;
        for (int w = 0; w < 3; ++w) {
            workers.emplace_back(trabalhar, std::ref(fila), std::ref(prontas));
        }
        for (int peca = 0; peca < 8; ++peca) {
            enviar(fila, peca);
        }
        std::lock_guard trava(fila.mutex);
        fila.fechada = true;
        fila.mudou.notify_all();
    }
    int soma = 0;
    for (int valor : prontas) {
        soma += valor;
    }
    std::println("{}", soma);
    return 0;
}
```

```output
140
```

```notes
28 = "Fila vazia e fechada: o worker vai embora."
34 = "A tarefa roda sem o lock."
```

## incidente_memoria.log

{{quiz:c3-incident-1}}

# stop_token e desligamento

- Cancelar é pedir.
- O worker precisa olhar.
- Depois, join.

## ideia.md

```md
# Cancelamento cooperativo
- Se a função do `std::jthread` recebe `std::stop_token`, ele é passado automaticamente.
- `request_stop()` só levanta um pedido; a thread não é interrompida.
- O worker consulta `stop_requested()` ou espera com `condition_variable_any::wait(trava, token, pred)`.
- O destrutor do `std::jthread` chama `request_stop()` e depois faz o join.
- Veja o cppreference, "std::stop_token".
```

## vigia.cpp

```cpp
#include <condition_variable>
#include <mutex>
#include <print>
#include <stop_token>
#include <thread>

void vigiar(std::stop_token token) {
    std::mutex mutex;
    std::condition_variable_any sinal;
    std::unique_lock trava(mutex);
    sinal.wait(trava, token, [] { return false; });
    std::println("vigia: indo embora");
}

int main() {
    std::jthread vigia(vigiar);
    vigia.request_stop();
    vigia.join();
    std::println("portão fechado");
    return 0;
}
```

```output
vigia: indo embora
portão fechado
```

```notes
11 = "A espera acaba quando pedem a parada, mesmo com predicado falso."
```

## incidente_desliga.log

{{quiz:c4-incident-1}}

# Corrotinas

- Funções que pausam.
- Úteis para E/S.
- Precisam de quem as retome.

## ideia.md

```md
# Corrotinas em C++20
- Uma corrotina usa `co_await`, `co_yield` ou `co_return` e pode pausar sem bloquear a thread.
- A linguagem dá o mecanismo; o que retoma a corrotina vem de uma biblioteca.
- `co_return` encerra a corrotina e entrega o resultado; `co_yield` entrega um valor e pausa.
- O que ela precisa lembrar entre as pausas fica num quadro próprio, em geral no heap.
- Servidores C++ usam um laço de eventos (como o da Asio) para muitas conexões em poucas threads.
```
