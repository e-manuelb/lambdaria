+++
title = "JSON e entrada não confiável"
npc = "Mestra Iara Crivo"
hello = [
  "Tudo o que chega à minha peneira foi escrito por um estranho.",
  "Uns são distraídos. Outros são espertos. Trato todos do mesmo jeito.",
]
after = "Ler, conferir e só então confiar: nessa ordem, e um nunca substitui o outro."

[techniques.cpp-validate-after-parsing]
name = "Validar depois de ler"
desc = "Um texto que é lido sem erro ainda pode estar errado: confira presença, tipo e faixa antes de usar o valor."

[techniques.cpp-check-a-length-field]
name = "Conferir um campo de tamanho antes de confiar"
desc = "Compare o tamanho declarado com os bytes que você tem e com um máximo, antes de ler ou reservar memória."

[techniques.cpp-answer-400-to-bad-json]
name = "JSON ruim recebe 400"
desc = "Capture o erro de leitura, ou peça que não haja exceção, e diga ao cliente que o erro está no pedido dele."

+++

# Ler e escrever JSON

- `parse` transforma texto em árvore.
- `at` lê um campo.
- `dump` devolve o texto.

## ideia.md

```md
# Ler e escrever JSON
- nlohmann/json é um único cabeçalho, `json.hpp`, e o tipo é `nlohmann::json`. Esta ilha usa a versão 3.12.
- `json::parse(texto)` monta um valor que pode ser objeto, lista, texto, número, booleano ou nulo (`null`).
- `at("codigo")` lê um campo e lança exceção se ele não existe; `value("nota", "nenhuma")` dá um padrão no lugar.
- `contains("codigo")` pergunta se um campo existe.
- `get<T>()` converte um valor para um tipo de C++.
- `dump()` serializa; as chaves de um objeto saem em ordem alfabética.
- Veja no Lambdaria: compare os tipos com serde em `crates/shared/src/protocol.rs`.
- Veja a documentação do nlohmann/json, "Parsing and exceptions" e "Arbitrary types conversions".
```

## ler_encomenda.cpp

```cpp
#include "json.hpp"
#include <print>
#include <string>

using json = nlohmann::json;

int main() {
    const std::string texto = R"({"codigo":"A7","peso":3,"marcas":["vidro","urgente"]})";
    json encomenda = json::parse(texto);

    const std::string codigo = encomenda.at("codigo").get<std::string>();
    const int peso = encomenda.at("peso").get<int>();
    const std::string nota = encomenda.value("nota", "nenhuma");
    std::println("{} pesa {} kg, nota: {}", codigo, peso, nota);

    for (const auto& marca : encomenda.at("marcas")) {
        std::println("marca {}", marca.get<std::string>());
    }

    encomenda["paga"] = true;
    encomenda.erase("marcas");
    std::println("{}", encomenda.dump());
    return 0;
}
```

```output
A7 pesa 3 kg, nota: nenhuma
marca vidro
marca urgente
{"codigo":"A7","paga":true,"peso":3}
```

# Quando o texto está errado

- A leitura pode falhar.
- Corpo ruim é culpa do cliente.
- Erros têm um id.

## ideia.md

```md
# Quando o texto está errado
- Por padrão, `parse` lança `json::parse_error`, com um `id` e o `byte` em que parou.
- `parse(texto, nullptr, false)` não lança exceção: devolve um valor para o qual `is_discarded()` é verdadeiro.
- `json::accept(texto)` só responde se o texto é um JSON válido.
- Um tipo errado lança `type_error`, e uma chave ausente lida com `at` lança `out_of_range`.
- Num servidor, um corpo que não é lido recebe 400, em vez de virar um 500.
```

## tres_formas.cpp

```cpp
#include "json.hpp"
#include <print>
#include <string>

using json = nlohmann::json;

void tentar_ler(const std::string& texto) {
    try {
        const json dados = json::parse(texto);
        std::println("lido: {}", dados.dump());
    } catch (const json::parse_error& erro) {
        std::println("parse_error {} no byte {}", erro.id, erro.byte);
    }
}

int main() {
    const std::string quebrado = R"({"vagas": 2,})";
    tentar_ler(R"({"vagas": 2})");
    tentar_ler(quebrado);

    const json calado = json::parse(quebrado, nullptr, false);
    std::println("descartado: {}", calado.is_discarded());
    std::println("accept: {}", json::accept(quebrado));

    const json dados = json::parse(R"({"vagas": "duas"})");
    try {
        std::println("{}", dados.at("vagas").get<int>());
    } catch (const json::type_error& erro) {
        std::println("type_error {}", erro.id);
    }
    try {
        std::println("{}", dados.at("fila").get<int>());
    } catch (const json::out_of_range& erro) {
        std::println("out_of_range {}", erro.id);
    }
    return 0;
}
```

```output
lido: {"vagas":2}
parse_error 101 no byte 13
descartado: true
accept: false
type_error 302
out_of_range 403
```

## incidente_erros.log

{{quiz:c2-incident-1}}

# Tipos e validação

- `from_json` preenche sua struct.
- Lido não é o mesmo que válido.
- Confira antes de usar.

## ideia.md

```md
# Tipos e validação
- Defina `from_json` e `to_json` ao lado da sua struct, e a biblioteca converte com `get<Transferencia>()` ou atribuição.
- Uma conversão confere pouco: um número com fração vira `int` cortando a fração, e um inteiro grande demais para `int` perde os bits mais altos. Um número de ponto flutuante fora da faixa de `int` é comportamento indefinido.
- Depois de ler, confira se cada campo existe, tem o tipo certo e está na faixa permitida.
- `contains`, `is_null`, `is_string`, `is_number` e `is_number_integer` respondem a essas perguntas sem lançar exceção.
- `operator[]` numa chave ausente cria um nulo num valor que você pode alterar; num valor `const` é um erro que `at` teria avisado.
```

## transferencia_tipada.cpp

```cpp
#include "json.hpp"
#include <print>
#include <string>

using json = nlohmann::json;

struct Transferencia {
    std::string para;
    int centavos;
};

void from_json(const json& dados, Transferencia& transferencia) {
    dados.at("para").get_to(transferencia.para);
    dados.at("centavos").get_to(transferencia.centavos);
}

void to_json(json& dados, const Transferencia& transferencia) {
    dados = json{{"para", transferencia.para}, {"centavos", transferencia.centavos}};
}

bool e_valida(const json& dados) {
    if (!dados.is_object() || !dados.contains("para") || !dados.contains("centavos")) {
        return false;
    }
    if (!dados.at("para").is_string() || !dados.at("centavos").is_number_integer()) {
        return false;
    }
    const auto centavos = dados.at("centavos").get<long long>();
    return centavos > 0 && centavos <= 1'000'000;
}

int main() {
    const char* amostras[] = {
        R"({"para":"ana","centavos":250})",
        R"({"para":"ana","centavos":2.9})",
        R"({"para":"ana","centavos":-500})",
    };
    for (const char* texto : amostras) {
        const json dados = json::parse(texto);
        const Transferencia transferencia = dados.get<Transferencia>();
        const json volta = transferencia;
        std::println("convertida {} valida {}", volta.dump(), e_valida(dados));
    }
    return 0;
}
```

```output
convertida {"centavos":250,"para":"ana"} valida true
convertida {"centavos":2,"para":"ana"} valida false
convertida {"centavos":-500,"para":"ana"} valida false
```

## armadilha_cobranca.cpp

{{quiz:c3-trap-1}}

# Mensagens binárias

- Um cabeçalho diz o tamanho.
- O cabeçalho pode mentir.
- Confira e depois copie.

## ideia.md

```md
# Mensagens binárias
- Um formato comum põe o tamanho primeiro e o corpo depois. Aqui, dois bytes, o mais alto primeiro.
- O tamanho vem do outro lado: pode ser maior do que o que chegou, ou enorme de propósito.
- Antes de copiar, confira se o cabeçalho está completo, se o tamanho cabe nos bytes que você tem e se está abaixo do seu máximo.
- Escreva a conferência como `tamanho > total - 2`, depois de `total >= 2`: uma soma como `2 + tamanho` pode estourar.
- A regra INT04-C do SEI CERT C diz o mesmo: limite inteiros que vêm de fora.
```

## quadro_sem_conferir.cpp

```cpp
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <print>
#include <string>
#include <vector>

std::string ler_quadro(const std::vector<unsigned char>& quadro) {
    const std::size_t tamanho = (std::size_t{quadro[0]} << 8) | quadro[1];
    std::string corpo(tamanho, '\0');
    std::memcpy(corpo.data(), quadro.data() + 2, tamanho);
    return corpo;
}

int main() {
    const std::vector<unsigned char> honesto{0, 2, 'o', 'k'};
    std::println("{}", ler_quadro(honesto));
    std::fflush(stdout);
    const std::vector<unsigned char> mentiroso{0, 90, 'o', 'k'};
    std::println("{}", ler_quadro(mentiroso));
    return 0;
}
```

```output
ok
=================================================================
==N==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 90 at 0x0 thread T0
    #0 0x0 in __asan_memcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors_memintrinsics.cpp:65:3
    #1 0x0 in ler_quadro(std::__1::vector<unsigned char, std::__1::allocator<unsigned char>> const&) quadro_sem_conferir.cpp:11:5
    #2 0x0 in main quadro_sem_conferir.cpp:20:24
    ...

0x0 is located 0 bytes after 4-byte region [0x0,0x0)
allocated by thread T0 here:
    ...
    #8 0x0 in std::__1::vector<unsigned char, std::__1::allocator<unsigned char>>::vector[abi:nqe230108](std::initializer_list<unsigned char>) $LLVM/bin/../include/c++/v1/__vector/vector.h:276:5
    #9 0x0 in main quadro_sem_conferir.cpp:19:38
    ...

SUMMARY: AddressSanitizer: heap-buffer-overflow quadro_sem_conferir.cpp:11:5 in ler_quadro(std::__1::vector<unsigned char, std::__1::allocator<unsigned char>> const&)
```

## quadro_conferido.cpp

```cpp
#include <cstddef>
#include <optional>
#include <print>
#include <string>
#include <vector>

constexpr std::size_t corpo_maximo = 4096;

std::optional<std::string> ler_quadro(const std::vector<unsigned char>& quadro) {
    if (quadro.size() < 2) {
        return std::nullopt;
    }
    const std::size_t tamanho = (std::size_t{quadro[0]} << 8) | quadro[1];
    if (tamanho > corpo_maximo || tamanho > quadro.size() - 2) {
        return std::nullopt;
    }
    const auto inicio = quadro.begin() + 2;
    return std::string(inicio, inicio + static_cast<std::ptrdiff_t>(tamanho));
}

int main() {
    const std::vector<std::vector<unsigned char>> quadros{
        {0, 2, 'o', 'k'}, {0, 90, 'o', 'k'}, {255, 255}, {0}};
    for (const auto& quadro : quadros) {
        const auto corpo = ler_quadro(quadro);
        std::println("{} bytes: {}", quadro.size(), corpo ? *corpo : "recusado");
    }
    return 0;
}
```

```output
4 bytes: ok
4 bytes: recusado
2 bytes: recusado
1 bytes: recusado
```

```notes
7 = "Um máximo nosso, diga o que disser o cabeçalho."
```

## incidente_quadro.log

{{quiz:c4-incident-1}}

# Limites de tamanho e de nível

- Texto pequeno, árvore funda.
- Recuse antes de ler.
- Um callback vê o nível.

## ideia.md

```md
# Limites de tamanho e de nível
- Um texto curto pode descrever milhares de listas aninhadas, e cada valor lido ocupa memória.
- Recuse um corpo pelo tamanho antes de ler.
- `parse` aceita um callback que recebe o nível atual a cada passo; lançar uma exceção nele interrompe o trabalho.
- Nunca reserve memória a partir de um número que o cliente declarou: use o que de fato chegou.
```

## limite_de_nivel.cpp

```cpp
#include "json.hpp"
#include <cstddef>
#include <print>
#include <stdexcept>
#include <string>

using json = nlohmann::json;

constexpr std::size_t maximo_de_bytes = 1024;
constexpr int nivel_maximo = 8;

const char* conferir(const std::string& texto) {
    if (texto.size() > maximo_de_bytes) {
        return "grande demais";
    }
    const auto guarda = [](int nivel, json::parse_event_t, json&) {
        if (nivel > nivel_maximo) {
            throw std::length_error("fundo demais");
        }
        return true;
    };
    try {
        return json::parse(texto, guarda, false).is_discarded() ? "nao e JSON" : "aceito";
    } catch (const std::length_error&) {
        return "fundo demais";
    }
}

int main() {
    const std::string aninhado = std::string(40, '[') + std::string(40, ']');
    const std::string enorme = '"' + std::string(5000, 'x') + '"';
    for (const std::string& texto : {std::string("[[1]]"), aninhado, enorme, std::string("[1")}) {
        std::println("{} bytes: {}", texto.size(), conferir(texto));
    }
    return 0;
}
```

```output
5 bytes: aceito
80 bytes: fundo demais
5002 bytes: grande demais
2 bytes: nao e JSON
```

## incidente_reserva.log

{{quiz:c5-incident-1}}
