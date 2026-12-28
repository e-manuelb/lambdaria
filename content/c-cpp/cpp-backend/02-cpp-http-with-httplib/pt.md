+++
title = "HTTP com cpp-httplib"
npc = "Mestra Dalva Balcão"
hello = [
  "Todo pedido é alguém encostado no meu balcão.",
  "Ouço todos, mas ninguém descarrega uma carroça inteira em cima dele.",
]
after = "O balcão tem tamanho, relógio e uma resposta para cada tipo de pedido."

[techniques.cpp-limit-the-request-body]
name = "Limitar o corpo do pedido"
desc = "Chame `set_payload_max_length` com o que o serviço precisa de verdade, para o servidor recusar o resto."

[techniques.cpp-set-server-timeouts]
name = "Tempos limite no servidor HTTP"
desc = "Defina os limites de leitura, escrita e keep-alive, para um cliente lento devolver a thread."

[techniques.cpp-check-the-response-status]
name = "Conferir o status, não só a resposta"
desc = "Um resultado do cliente que traz resposta ainda pode trazer um erro: leia `status` antes de confiar."

+++

# Rotas e respostas

- Um handler por método e caminho.
- O servidor roda na sua thread.
- A resposta tem um status.

## ideia.md

```md
# Rotas e respostas
- cpp-httplib é um só cabeçalho: `httplib::Server` e `httplib::Client`. Esta ilha usa a versão 0.72.
- `server.Get`, `server.Post` e `server.Delete` registram um handler para um método e um caminho. Ele preenche `status` e o corpo.
- `bind_to_any_port` escolhe uma porta livre e a devolve; `listen_after_bind` bloqueia até o `stop`.
- O cliente devolve um resultado: falso quando nenhuma resposta chegou, senão `->status` e `->body`.
- 2xx é sucesso, 4xx erro do cliente, 5xx erro do servidor.
- Veja no Lambdaria: compare as rotas Axum em `crates/server/src/content/routes.rs`.
- Veja o README do cpp-httplib, as seções de servidor e cliente, e a MDN, "HTTP response status codes".
```

## duas_rotas.cpp

```cpp
#include "httplib.h"
#include <print>
#include <string>
#include <thread>

int main() {
    httplib::Server servidor;
    servidor.Get("/saude", [](const httplib::Request&, httplib::Response& resposta) {
        resposta.set_content("ok", "text/plain");
    });
    servidor.Post("/notas", [](const httplib::Request& pedido, httplib::Response& resposta) {
        resposta.status = 201;
        resposta.set_content("guardado " + pedido.body, "text/plain");
    });
    const int porta = servidor.bind_to_any_port("127.0.0.1");
    std::jthread servindo([&servidor] { servidor.listen_after_bind(); });
    servidor.wait_until_ready();

    httplib::Client cliente("127.0.0.1", porta);
    if (auto resposta = cliente.Get("/saude")) {
        std::println("{} {}", resposta->status, resposta->body);
    }
    if (auto resposta = cliente.Post("/notas", "leite", "text/plain")) {
        std::println("{} {}", resposta->status, resposta->body);
    }
    if (auto resposta = cliente.Get("/sumido")) {
        std::println("{}", resposta->status);
    }
    servidor.stop();
    return 0;
}
```

```output
200 ok
201 guardado leite
404
```

```notes
17 = "Volta quando a thread do servidor já está aceitando."
```

# Caminhos, consultas e erros

- `:nome` captura um trecho.
- Parâmetros de consulta são opcionais.
- Entrada ruim recebe 4xx.

## ideia.md

```md
# Caminhos, consultas e erros
- Em `/guias/:id`, `:id` pega um segmento do caminho, e `path_params` o guarda como texto.
- Depois de `?` vêm os parâmetros de consulta: `has_param` e `get_param_value` os leem.
- Tudo que vem do cliente é texto e pode estar errado. Interprete, e responda 400 quando não der, 404 quando a coisa não existe.
- Texto vira número com `std::from_chars`, que devolve um erro, ou `std::stoi`, que lança exceção.
- As rotas são testadas na ordem em que você as registrou: a primeira que casa vence.
- Uma exceção que sai de um handler vira 500, que culpa o servidor por um erro do cliente.
```

## busca_de_encomenda.cpp

```cpp
#include "httplib.h"
#include <charconv>
#include <print>
#include <string>
#include <thread>

bool ler_numero(const std::string& texto, int& numero) {
    const char* fim = texto.data() + texto.size();
    const auto [parou, erro] = std::from_chars(texto.data(), fim, numero);
    return erro == std::errc{} && parou == fim;
}

int main() {
    httplib::Server servidor;
    servidor.Get("/guias/:id", [](const httplib::Request& pedido, httplib::Response& resposta) {
        int id = 0;
        if (!ler_numero(pedido.path_params.at("id"), id)) {
            resposta.status = 400;
            resposta.set_content("o id deve ser um numero", "text/plain");
            return;
        }
        if (id != 7) {
            resposta.status = 404;
            resposta.set_content("guia inexistente", "text/plain");
            return;
        }
        const std::string un = pedido.has_param("un") ? pedido.get_param_value("un") : "kg";
        resposta.set_content("guia 7: 3 " + un, "text/plain");
    });
    const int porta = servidor.bind_to_any_port("127.0.0.1");
    std::jthread servindo([&servidor] { servidor.listen_after_bind(); });
    servidor.wait_until_ready();

    httplib::Client cliente("127.0.0.1", porta);
    for (const std::string rota : {"/guias/7", "/guias/7?un=lb", "/guias/9", "/guias/7x"}) {
        if (auto resposta = cliente.Get(rota)) {
            std::println("{} {} {}", rota, resposta->status, resposta->body);
        }
    }
    servidor.stop();
    return 0;
}
```

```output
/guias/7 200 guia 7: 3 kg
/guias/7?un=lb 200 guia 7: 3 lb
/guias/9 404 guia inexistente
/guias/7x 400 o id deve ser um numero
```

```notes
17 = "O id é conferido antes de ser usado."
```

## incidente_perfil.log

{{quiz:c2-incident-1}}

# Limites e relógios

- O corpo tem um tamanho máximo.
- Leitura e escrita têm prazo.
- Grande demais é 413.

## ideia.md

```md
# Limites e relógios
- O servidor guarda o corpo inteiro na memória antes de o seu handler rodar.
- Nesta versão, o limite padrão é de 100 MB por pedido. Defina o seu com `set_payload_max_length`; um corpo maior recebe 413.
- `set_read_timeout` e `set_write_timeout` limitam cada leitura e escrita da conexão; `set_keep_alive_timeout` limita a espera até um pedido começar na conexão, inclusive o primeiro.
- O cliente tem os próprios limites, e também precisa deles.
- Um resultado verdadeiro só diz que uma resposta chegou.
```

## limites_de_envio.cpp

```cpp
#include "httplib.h"
#include <chrono>
#include <print>
#include <string>
#include <thread>

int main() {
    using namespace std::chrono_literals;
    httplib::Server servidor;
    servidor.set_payload_max_length(16);
    servidor.set_read_timeout(3s);
    servidor.set_write_timeout(3s);
    int atendidos = 0;
    servidor.Post("/envio",
                  [&atendidos](const httplib::Request& pedido, httplib::Response& resposta) {
                      ++atendidos;
                      resposta.set_content(std::to_string(pedido.body.size()), "text/plain");
                  });
    const int porta = servidor.bind_to_any_port("127.0.0.1");
    std::jthread servindo([&servidor] { servidor.listen_after_bind(); });
    servidor.wait_until_ready();

    httplib::Client cliente("127.0.0.1", porta);
    cliente.set_read_timeout(3s);
    for (const int tamanho : {8, 4000}) {
        const std::string corpo(tamanho, 'a');
        if (auto resposta = cliente.Post("/envio", corpo, "text/plain")) {
            std::println("{} bytes: {}", tamanho, resposta->status);
        } else {
            std::println("{} bytes: {}", tamanho, httplib::to_string(resposta.error()));
        }
    }
    servidor.stop();
    servindo.join();
    std::println("atendidos: {}", atendidos);
    return 0;
}
```

```output
8 bytes: 200
4000 bytes: 413
atendidos: 1
```

```notes
30 = "Sem resposta nenhuma: `error()` diz o que houve."
```

## armadilha_recibos.cpp

{{quiz:c3-trap-1}}

## incidente_memoria.log

{{quiz:c3-incident-1}}

# Middleware

- Roda antes de toda rota.
- Pode parar um pedido.
- Um lugar para ids e logs.

## ideia.md

```md
# Middleware
- `set_pre_routing_handler` roda antes de o servidor procurar uma rota: um só lugar para logs, ids de pedido e checagens de identidade.
- Ele devolve `HandlerResponse::Unhandled` para o roteamento seguir, ou `Handled` para dizer que o pedido já foi respondido.
- Um id de pedido no cabeçalho e no log deixa você achar um pedido entre milhares.
- Registre em `stderr`, e nunca grave tokens ou senhas no log.
```

## ids_dos_pedidos.cpp

```cpp
#include "httplib.h"
#include <atomic>
#include <print>
#include <string>
#include <thread>

int main() {
    httplib::Server servidor;
    std::atomic<int> proximo_id = 0;
    servidor.set_pre_routing_handler(
        [&proximo_id](const httplib::Request& pedido, httplib::Response& resposta) {
            const std::string id = "req-" + std::to_string(++proximo_id);
            resposta.set_header("X-Request-Id", id);
            std::println(stderr, "{} {} {}", id, pedido.method, pedido.path);
            if (pedido.path.starts_with("/gestao") && !pedido.has_header("Authorization")) {
                resposta.status = 401;
                return httplib::Server::HandlerResponse::Handled;
            }
            return httplib::Server::HandlerResponse::Unhandled;
        });
    servidor.Get("/gestao/relatorio", [](const httplib::Request&, httplib::Response& resposta) {
        resposta.set_content("numeros secretos", "text/plain");
    });
    const int porta = servidor.bind_to_any_port("127.0.0.1");
    std::jthread servindo([&servidor] { servidor.listen_after_bind(); });
    servidor.wait_until_ready();

    httplib::Client cliente("127.0.0.1", porta);
    const httplib::Headers equipe = {{"Authorization", "Bearer teste"}};
    for (const bool com_token : {false, true}) {
        auto resposta = cliente.Get("/gestao/relatorio", com_token ? equipe : httplib::Headers{});
        if (resposta) {
            std::println("{} {} [{}]", resposta->get_header_value("X-Request-Id"), resposta->status,
                         resposta->body);
        }
    }
    servidor.stop();
    return 0;
}
```

```output
req-1 401 []
req-2 200 [numeros secretos]
```

```notes
17 = "A rota nunca é alcançada."
```

# O pool de threads

- Cada conexão ocupa uma thread.
- O pool tem um máximo.
- Clientes parados o seguram.

## ideia.md

```md
# O pool de threads
- O servidor entrega cada conexão a um pool de threads, e a mantém lá enquanto espera aquele cliente.
- `new_task_queue` define o pool: `ThreadPool(n, max)` começa com `n` threads e cresce até `max`.
- Quando todas as threads estão ocupadas, conexões novas esperam numa fila.
- Handlers rodam ao mesmo tempo, então dado compartilhado precisa de um mutex ou um atomic.
- Para muitas conexões que quase só esperam, um framework sobre um laço de eventos serve melhor que uma thread por conexão.
```

## poucas_threads.cpp

```cpp
#include "httplib.h"
#include <chrono>
#include <print>
#include <thread>
#include <vector>

int main() {
    using namespace std::chrono_literals;
    httplib::Server servidor;
    servidor.new_task_queue = [] { return new httplib::ThreadPool(2, 2); };
    servidor.Get("/lento", [](const httplib::Request&, httplib::Response& resposta) {
        std::this_thread::sleep_for(50ms);
        resposta.set_content("pronto", "text/plain");
    });
    const int porta = servidor.bind_to_any_port("127.0.0.1");
    std::jthread servindo([&servidor] { servidor.listen_after_bind(); });
    servidor.wait_until_ready();

    std::vector<int> codigos(6);
    {
        std::vector<std::jthread> chamadores;
        for (int i = 0; i < 6; ++i) {
            chamadores.emplace_back([porta, &codigo = codigos[i]] {
                httplib::Client cliente("127.0.0.1", porta);
                cliente.set_keep_alive(false);
                if (auto resposta = cliente.Get("/lento")) {
                    codigo = resposta->status;
                }
            });
        }
    }
    for (const int codigo : codigos) {
        std::print("{} ", codigo);
    }
    std::println("");
    servidor.stop();
    return 0;
}
```

```output
200 200 200 200 200 200 
```

```notes
10 = "Exatamente duas threads, para mostrar a fila."
```

## incidente_pool.log

{{quiz:c5-incident-1}}
