+++
title = "Expected e códigos de erro"
npc = "Mestre Nuno Talvez"
hello = [
  "Nem toda falha pede um salto. Algumas cabem na própria resposta.",
  "Leia a resposta antes de usar.",
]
after = "Você abriu cada caixa antes de usar o que havia dentro. Mantenha o hábito."

[techniques.cpp-check-before-reading]
name = "Confira antes de ler"
desc = "Teste um `optional` ou um `expected` antes do `*`, ou use um membro que confere por você."

[techniques.cpp-expected-for-handled-failures]
name = "`std::expected` para falhas tratadas"
desc = "Devolva o valor ou um erro que diga o motivo, quando quem chama precisa decidir o que fazer."

[techniques.cpp-nodiscard-on-results]
name = "`[[nodiscard]]` nos resultados"
desc = "Marque um resultado que precisa ser lido, para o compilador avisar quem o descartar."

+++

# Talvez um valor

- `optional` tem um valor ou nada.
- Teste antes de ler.
- `value_or` dá um substituto.

## ideia.md

```md
# Talvez um valor
- `std::optional<T>`, de `<optional>`, guarda um `T` ou nada; devolva `std::nullopt` para nada.
- `if (achado)` ou `achado.has_value()` pergunta se há valor.
- `*achado` lê sem perguntar: num `optional` vazio isso é comportamento indefinido.
- `value()` pergunta antes e lança `std::bad_optional_access` quando vazio.
- `value_or(x)` devolve o valor, ou `x` quando vazio.
- Veja cppreference, "std::optional".
```

## apelido.cpp

```cpp
#include <optional>
#include <print>
#include <string>

static std::optional<std::string> apelido(const std::string& usuario) {
    if (usuario == "bruno") {
        return "bru";
    }
    return std::nullopt;
}

int main() {
    std::optional<std::string> achado = apelido("bruno");
    if (achado) {
        std::println("oi, {}", *achado);
    }
    std::println("oi, {}", apelido("lia").value_or("estranho"));
    return 0;
}
```

```output
oi, bru
oi, estranho
```

```notes
15 = "Lido só depois do teste."
```

## armadilha_assentos.cpp

{{quiz:c1-trap-1}}

## incidente_loja.log

{{quiz:c1-incident-1}}

# Um valor ou um motivo

- `expected` tem um valor ou um erro.
- O erro diz o motivo.
- Quem chama testa e decide.

## ideia.md

```md
# Um valor ou um motivo
- `std::expected<T, E>`, de `<expected>` (C++23), guarda um `T` ou um erro `E`.
- Devolva o próprio valor no sucesso, e `std::unexpected(erro)` na falha.
- `if (resultado)` pergunta qual dos dois há; `*resultado` é o valor e `resultado.error()` o erro.
- `resultado.value()` sobre um erro lança `std::bad_expected_access`.
- Um `enum class` como `E` deixa quem chama tratar cada causa do seu jeito.
- Veja cppreference, "std::expected".
```

## saque.cpp

```cpp
#include <expected>
#include <print>

enum class Recusa { nao_positivo, sem_saldo };

static std::expected<int, Recusa> sacar(int saldo, int valor) {
    if (valor <= 0) {
        return std::unexpected(Recusa::nao_positivo);
    }
    if (valor > saldo) {
        return std::unexpected(Recusa::sem_saldo);
    }
    return saldo - valor;
}

int main() {
    for (int valor : {30, 500, 0}) {
        std::expected<int, Recusa> resto = sacar(100, valor);
        if (resto) {
            std::println("resta {}", *resto);
        } else if (resto.error() == Recusa::sem_saldo) {
            std::println("sem saldo para {}", valor);
        } else {
            std::println("valor inválido {}", valor);
        }
    }
    return 0;
}
```

```output
resta 70
sem saldo para 500
valor inválido 0
```

```notes
20 = "Quem chama escolhe uma ação para cada causa."
```

## incidente_sms.log

{{quiz:c2-incident-1}}

# Encadear passos

- `and_then` roda o próximo passo.
- `transform` muda o valor.
- `or_else` trata o erro.

## ideia.md

```md
# Encadear passos
- `and_then(f)` chama `f` com o valor; `f` devolve outro `expected`.
- `transform(f)` chama `f` com o valor; `f` devolve um valor comum, que é embrulhado.
- `or_else(f)` chama `f` com o erro; `f` devolve um `expected`, então pode recuperar.
- Quando o lado que um passo quer não está lá, o passo é pulado e o resultado passa adiante.
- `std::optional` tem os mesmos três, com `or_else` sem argumento.
```

## corrente.cpp

```cpp
#include <expected>
#include <print>
#include <string>

using Texto = std::expected<std::string, std::string>;

static Texto nao_vazio(const std::string& nome) {
    if (nome.empty()) {
        return std::unexpected("nome em branco");
    }
    return nome;
}

int main() {
    for (const std::string& nome : {std::string("rosa"), std::string()}) {
        Texto selo = nao_vazio(nome)
                         .transform([](const std::string& n) { return "[" + n + "]"; })
                         .or_else([](const std::string& m) -> Texto { return "[? " + m + "]"; });
        std::println("{}", *selo);
    }
    return 0;
}
```

```output
[rosa]
[? nome em branco]
```

```notes
18 = "Roda só para o nome em branco."
```

# Códigos de erro e nodiscard

- `std::errc` nomeia erros do sistema.
- `error_code` carrega um.
- `[[nodiscard]]` pede leitura.

## ideia.md

```md
# Códigos de erro e nodiscard
- `std::errc`, de `<system_error>`, nomeia os números de erro conhecidos, como `std::errc::no_such_file_or_directory`.
- Um `std::error_code` guarda um número e a sua categoria; é `false` quando não há erro, e `message()` dá o texto.
- Muitas funções de `std::filesystem` aceitam um `std::error_code&` e o preenchem em vez de lançar.
- `std::from_chars`, de `<charconv>`, devolve `ec`, igual a `std::errc{}` no sucesso, e `ptr`, onde parou. Depois de pelo menos um dígito, ele para no primeiro caractere que não serve, e isso não é erro; sem nenhum dígito, `ec` é `std::errc::invalid_argument`.
- `[[nodiscard]]` antes de uma declaração faz o compilador avisar quando o resultado é descartado.
```

## conferir_arquivo.cpp

```cpp
#include <cstdint>
#include <filesystem>
#include <print>
#include <system_error>

[[nodiscard]] static std::error_code tamanho(const char* caminho, std::uintmax_t& bytes) {
    std::error_code falha;
    bytes = std::filesystem::file_size(caminho, falha);
    return falha;
}

int main() {
    std::uintmax_t bytes = 0;
    std::error_code falha = tamanho("ausente.dat", bytes);
    if (falha) {
        std::println("{}", falha.message());
        std::println("{}", falha == std::errc::no_such_file_or_directory);
    }
    return 0;
}
```

```output
No such file or directory
true
```

## incidente_limites.log

{{quiz:c4-incident-1}}

# Escolher por camada

- Exceções podem ficar dentro.
- A fronteira responde com `expected`.
- APIs de C usam códigos.

## ideia.md

```md
# Escolher por camada
- Uma divisão comum: exceções dentro de um módulo, `std::expected` na fronteira dele, códigos de erro onde código C chama ou é chamado.
- Uma exceção não pode atravessar para código C: uma função chamada pelo C captura tudo e devolve um código.
- `std::stoi`, de `<string>`, lê o número do começo do texto e ignora o resto; lança `std::invalid_argument` quando o texto não começa com um número, e `std::out_of_range` quando o número não cabe num `int`.
- Escolha um caminho por fronteira e escreva-o na assinatura.
```

## fronteira.cpp

```cpp
#include <expected>
#include <print>
#include <stdexcept>
#include <string>

static std::expected<int, std::string> ler_idade(const std::string& texto) {
    try {
        return std::stoi(texto);
    } catch (const std::exception&) {
        return std::unexpected("não é uma idade: " + texto);
    }
}

int main() {
    for (const char* texto : {"41", "velho"}) {
        std::expected<int, std::string> idade = ler_idade(texto);
        if (idade) {
            std::println("{}", *idade);
        } else {
            std::println("{}", idade.error());
        }
    }
    return 0;
}
```

```output
41
não é uma idade: velho
```

```notes
9 = "Tudo o que o `stoi` lançar para aqui."
```
