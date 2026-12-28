+++
title = "Testes unitários"
npc = "Mestra Iolanda Coador"
hello = [
  "A farinha passa pela minha peneira antes de virar pão. O código passa por um teste.",
  "Sente aqui. Vamos descobrir o que a sua peneira deixa passar.",
]
after = "Agora é uma peneira fina. Use todo dia, ou vira só um aro na parede."

[techniques.cpp-test-every-fixed-bug]
name = "Um teste para cada bug corrigido"
desc = "Antes de fechar um bug, escreva um teste que falha com o código antigo e passa com a correção."

[techniques.cpp-seam-for-clock-and-network]
name = "Uma costura no lugar do relógio ou da rede de verdade"
desc = "Faça o código receber a hora ou o serviço de fora, para o teste decidir o que eles respondem."
+++

# Casos de teste

- Um teste chama e compara.
- `CHECK(x)` passa quando `x` é true. Senão, registra uma falha e segue para a próxima linha.
- `WARN` só avisa: o caso de teste continua passando.
- Bug corrigido ganha teste.

## ideia.md

```md
# Casos de teste
- `TEST_CASE("nome") { ... }` é um bloco de verificações com nome.
- `DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN` faz o doctest escrever o `main` por você.
- `CHECK` registra a falha e segue para a próxima linha.
- `REQUIRE` registra e sai do caso de teste: use quando as próximas linhas não fazem sentido sem ele.
- Um bug corrigido pode voltar. Um teste que falha com o código antigo avisa quando isso acontece.
- Veja a documentação do doctest, "Assertion macros".
```

## teste_preco.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

static int preco_ingresso(int idade) { return idade < 12 ? 5 : 10; }

TEST_CASE("crianca paga meia") {
    CHECK(preco_ingresso(11) == 5);
    CHECK(preco_ingresso(12) == 10);
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 2 | 2 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
8 = "Os dois lados do limite são verificados."
```

## teste_verificacoes.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <print>

TEST_CASE("os dois tipos de verificacao") {
    const int caixas = 3;
    CHECK(caixas == 4);
    std::println("continua depois do CHECK");
    REQUIRE(caixas == 5);
    std::println("continua depois do REQUIRE");
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
teste_verificacoes.cpp:5:
TEST CASE:  os dois tipos de verificacao

teste_verificacoes.cpp:7: ERROR: CHECK( caixas == 4 ) is NOT correct!
  values: CHECK( 3 == 4 )

continua depois do CHECK
teste_verificacoes.cpp:9: FATAL ERROR: REQUIRE( caixas == 5 ) is NOT correct!
  values: REQUIRE( 3 == 5 )

===============================================================================
[doctest] test cases: 1 | 0 passed | 1 failed | 0 skipped
[doctest] assertions: 2 | 0 passed | 2 failed |
[doctest] Status: FAILURE!
```

```notes
7 = "Falha, e o caso de teste segue."
9 = "Falha, e nada depois dele roda neste caso de teste."
```

## incidente_cupom.log

{{quiz:c1-incident-1}}

# Subcasos e tabelas

- Subcasos dividem o preparo.
- Uma tabela guarda muitas entradas.
- Diga qual linha falhou.

## ideia.md

```md
# Subcasos e tabelas
- Um `SUBCASE` é um ramo dentro de um caso de teste.
- O doctest roda o caso de teste de novo, do começo, para cada subcaso: cada um parte de um preparo novo.
- `MESSAGE(x)` imprime um valor de dentro de um teste.
- Um teste em tabela guarda entradas e valores esperados em linhas e confere tudo num laço.
- `CAPTURE(x)` junta o valor de `x` à mensagem de falha.
- Veja a documentação do doctest, "Test cases".
```

## teste_subcasos.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <print>

TEST_CASE("conta") {
    std::println("abre com 100");
    int saldo = 100;
    SUBCASE("deposito") {
        saldo += 50;
        CHECK(saldo == 150);
    }
    SUBCASE("saque") {
        saldo -= 30;
        CHECK(saldo == 70);
    }
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
abre com 100
abre com 100
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 2 | 2 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
6 = "Aparece duas vezes: uma para cada subcaso."
```

## teste_tabela.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

static int multa(int dias) { return dias > 3 ? dias * 2 : 0; }

TEST_CASE("tabela de multas") {
    struct Linha {
        int dias;
        int multa;
    };
    const Linha linhas[] = {{0, 0}, {3, 6}, {10, 20}};
    for (const Linha& linha : linhas) {
        CAPTURE(linha.dias);
        CHECK(multa(linha.dias) == linha.multa);
    }
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
teste_tabela.cpp:6:
TEST CASE:  tabela de multas

teste_tabela.cpp:14: ERROR: CHECK( multa(linha.dias) == linha.multa ) is NOT correct!
  values: CHECK( 0 == 6 )
  logged: linha.dias := 3

===============================================================================
[doctest] test cases: 1 | 0 passed | 1 failed | 0 skipped
[doctest] assertions: 3 | 2 passed | 1 failed |
[doctest] Status: FAILURE!
```

```notes
4 = "A tabela diz que 3 dias já pagam; este código começa no dia 4."
13 = "Põe a linha que falhou na mensagem."
```

# Costuras e dublês

- A hora real não se escolhe.
- A costura deixa o teste escolher.
- O dublê responde o que mandam.

## ideia.md

```md
# Costuras e dublês
- Um teste precisa dar o mesmo resultado em toda execução.
- O relógio, a rede e os números aleatórios mudam de uma execução para outra.
- Uma costura é um ponto onde quem chama pode pôr outra coisa: um parâmetro, ou uma interface pequena.
- Um dublê (fake) é uma implementação minúscula cujas respostas o teste define.
- O relógio ou o serviço de verdade só entra no código de produção.
- Compare o relógio injetável em `crates/server/src/clock.rs`.
```

## teste_horario.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"

// A hora chega como argumento; quem chama le o relogio de verdade.
static int pedagio_centavos(int hora) { return hora < 6 || hora >= 22 ? 300 : 500; }

TEST_CASE("pedagio noturno comeca as 22h") {
    CHECK(pedagio_centavos(21) == 500);
    CHECK(pedagio_centavos(22) == 300);
    CHECK(pedagio_centavos(5) == 300);
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 3 | 3 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
5 = "A função nunca pergunta que horas são."
```

## teste_cambio.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <optional>

struct FonteDeCambio {
    virtual ~FonteDeCambio() = default;
    virtual std::optional<int> centavos_por_dolar() const = 0;
};

struct CambioFalso : FonteDeCambio {
    std::optional<int> resposta;
    std::optional<int> centavos_por_dolar() const override { return resposta; }
};

static int em_centavos(int dolares, const FonteDeCambio& fonte) {
    return dolares * fonte.centavos_por_dolar().value_or(0);
}

TEST_CASE("conversao com uma fonte de cambio falsa") {
    CambioFalso cambio;
    cambio.resposta = 525;
    CHECK(em_centavos(2, cambio) == 1050);
    cambio.resposta = std::nullopt;
    CHECK(em_centavos(2, cambio) == 0);
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 2 | 2 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
10 = "Ocupa o lugar de um serviço na rede."
24 = "O caminho de falha é tão fácil de testar quanto o de sucesso."
```

## armadilha_cupom.cpp

{{quiz:c3-trap-1}}

## incidente_instavel.log

{{quiz:c3-incident-1}}

# Testes e sanitizers

- Verde não quer dizer seguro.
- Sanitizers vigiam cada acesso.
- Rode os testes com eles.

## ideia.md

```md
# Testes e sanitizers
- Um teste que passa diz só que cada verificação se confirmou.
- Um acesso errado à memória que não muda um valor verificado passa sem ser visto.
- O AddressSanitizer para a execução no acesso ruim; o UndefinedBehaviorSanitizer aponta operações como estouro de inteiro com sinal.
- Gere os testes com `-fsanitize=address,undefined` e rode-os na CI.
- Veja a documentação do Clang, "AddressSanitizer".
```

## teste_copia.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <cstring>
#include <string_view>

static char* copia_de(const char* nome) {
    char* copia = new char[std::strlen(nome)];
    std::strcpy(copia, nome);
    return copia;
}

TEST_CASE("a copia tem o mesmo texto") {
    char* copia = copia_de("rosa");
    CHECK(std::string_view(copia) == "rosa");
    delete[] copia;
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 0 skipped
[doctest] assertions: 1 | 1 passed | 0 failed |
[doctest] Status: SUCCESS!
```

```notes
7 = "Sem lugar para a marca de fim. Gerado com `-O2`, o teste ainda passa."
```

## teste_copia_asan.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT_WITH_MAIN
#include "doctest.h"
#include <cstring>
#include <string_view>

static char* copia_de(const char* nome) {
    char* copia = new char[std::strlen(nome)];
    std::strcpy(copia, nome);
    return copia;
}

TEST_CASE("a copia tem o mesmo texto") {
    char* copia = copia_de("rosa");
    CHECK(std::string_view(copia) == "rosa");
    delete[] copia;
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
=================================================================
==N==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
WRITE of size 5 at 0x0 thread T0
    #0 0x0 in strcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:642:5
    #1 0x0 in copia_de(char const*) teste_copia_asan.cpp:8:5
    #2 0x0 in DOCTEST_ANON_FUNC_12() teste_copia_asan.cpp:13:19
    ...

0x0 is located 0 bytes after 4-byte region [0x0,0x0)
allocated by thread T0 here:
    #0 0x0 in operator new[](unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:111:37
    #1 0x0 in copia_de(char const*) teste_copia_asan.cpp:7:19
    #2 0x0 in DOCTEST_ANON_FUNC_12() teste_copia_asan.cpp:13:19
    ...

SUMMARY: AddressSanitizer: heap-buffer-overflow teste_copia_asan.cpp:8:5 in copia_de(char const*)
```

```notes
8 = "Mesmo teste, gerado com sanitizers: a escrita além do fim é apontada."
```

## incidente_importacao.log

{{quiz:c4-incident-1}}

# Extra: CTest e CI

- O processo informa o resultado.
- O CTest roda os programas de teste.
- A CI roda o CTest.

## ideia.md

```md
# Extra: CTest e CI
- Um programa doctest retorna 0 quando tudo passou, e outro código quando algo falhou.
- `add_test` registra um comando; o CTest roda cada um e julga pelo modo como o processo termina.
- Um job de CI constrói o projeto e roda `ctest --output-on-failure` a cada push.
- Com o seu próprio `main`, um `doctest::Context` escolhe quais casos de teste rodam.
- Veja o manual do CMake, "ctest(1)".
```

## testes.cmake

```text
enable_testing()
add_executable(testes testes.cpp)
add_test(NAME unidade COMMAND testes)
# no job de CI, depois do build
# ctest --output-on-failure
```

```notes
3 = "O nome é o que o CTest mostra; o comando é o programa."
```

## teste_filtro.cpp

```cpp
#define DOCTEST_CONFIG_IMPLEMENT
#include "doctest.h"
#include <print>

TEST_CASE("unidade: um mais um") { CHECK(1 + 1 == 2); }

TEST_CASE("lento: catalogo inteiro") { CHECK(1000 * 1000 == 1000000); }

int main() {
    doctest::Context contexto;
    contexto.setOption("test-case", "unidade*");
    const int resultado = contexto.run();
    std::println("codigo de saida {}", resultado);
    return resultado;
}
```

```output
[doctest] doctest version is "2.5.3"
[doctest] run with "--help" for options
===============================================================================
[doctest] test cases: 1 | 1 passed | 0 failed | 1 skipped
[doctest] assertions: 1 | 1 passed | 0 failed |
[doctest] Status: SUCCESS!
codigo de saida 0
```

```notes
11 = "Só rodam os casos cujo nome começa com `unidade`."
```
