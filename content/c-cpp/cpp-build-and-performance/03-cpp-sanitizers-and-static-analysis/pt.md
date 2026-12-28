+++
title = "Sanitizers e análise estática"
npc = "Mestre Raimundo Lente"
hello = [
  "Todo mundo diz que o pão saiu bom. Eu corto e olho por dentro.",
  "Programa nenhum está limpo até alguém olhar. Hoje a gente olha de quatro jeitos.",
]
after = "Deixe a lupa à mão. O que você não conferiu, você só torceu."

[techniques.cpp-sanitizer-builds-in-ci]
name = "Builds com sanitizer no CI"
desc = "Compile os testes com sanitizers na pipeline e rode-os lá, para um acesso ruim barrar o merge."

[techniques.cpp-valgrind-when-sanitizers-cannot-run]
name = "Valgrind quando os sanitizers não podem rodar"
desc = "Quando não dá para recompilar o código com instrumentação, rode o programa pronto no Memcheck."

[techniques.cpp-curated-clang-tidy-checks]
name = "clang-tidy com uma lista escolhida"
desc = "Escolha as verificações que o time vai tratar e faça os achados delas derrubarem o build."
+++

# A matriz de sanitizers

- O sanitizer entra na compilação.
- Cada um vigia uma família de erros.
- Alguns não dividem o mesmo build.

## ideia.md

```md
# A matriz de sanitizers
- Sanitizer é uma verificação que o compilador coloca dentro do programa. Só relata o código que de fato roda.
- AddressSanitizer (ASan): acessos ruins à memória. UndefinedBehaviorSanitizer (UBSan): muitas operações indefinidas.
- ThreadSanitizer (TSan): corridas de dados. MemorySanitizer (MSan): uso de memória não inicializada.
- No Clang, ASan e UBSan dividem um build. TSan e MSan não se combinam com ASan nem entre si.
- O MSan exige todo o código instrumentado, inclusive a biblioteca do C++.
- Veja a documentação do Clang, "AddressSanitizer" e "ThreadSanitizer".
```

```panel
kind = "table"
title = "O que combina com o quê"
header = ["Sanitizer", "Flag", "Com ASan?"]
rows = [
  ["UndefinedBehaviorSanitizer", "-fsanitize=undefined", "sim"],
  ["ThreadSanitizer", "-fsanitize=thread", "não"],
  ["MemorySanitizer", "-fsanitize=memory", "não"],
]
```

## recado_vencido.cpp

```cpp
int main() {
    const int* recado = nullptr;
    {
        int hoje = 12;
        recado = &hoje;
    }
    return *recado;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: stack-use-after-scope on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in main recado_vencido.cpp:7:12
    ...

Address 0x0 is located in stack of thread T0 at offset 32 in frame
    #0 0x0 in main recado_vencido.cpp:1

  This frame has 1 object(s):
    [32, 36) 'hoje' (line 4) <== Memory access at offset 32 is inside this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-use-after-scope recado_vencido.cpp:7:12 in main
```

```notes
7 = "O bloco da variável fechou; o endereço viveu mais que ela."
```

## sinal_invalido.cpp

```cpp
#include <cstring>
#include <print>

int main() {
    const unsigned char do_arquivo = 2;
    bool pago = false;
    std::memcpy(&pago, &do_arquivo, 1);
    if (pago) {
        std::println("pago");
    }
    return 0;
}
```

```output
sinal_invalido.cpp:8:9: runtime error: load of value 2, which is not a valid value for type 'bool'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior sinal_invalido.cpp:8:9 
```

```notes
8 = "Um `bool` guarda 0 ou 1; o byte copiado aqui é 2."
```

# Valgrind

- O Memcheck dispensa recompilar.
- Ele vigia o programa pronto.
- É lento.

## ideia.md

```md
# Valgrind
- O Valgrind roda um binário comum num processador simulado. A ferramenta padrão é o Memcheck.
- O Memcheck relata acessos inválidos, uso de valores não inicializados e vazamentos.
- Compile com `-g` para ter números de linha.
- O programa fica muitas vezes mais lento, então use uma entrada pequena.
- Não o rode num binário já compilado com ASan.
- Veja a documentação do Valgrind, "Memcheck".
```

## novo_assento.cpp

```cpp
#include <print>

struct Assento {
    int fileira = 0;
    int preco;
};

int main() {
    Assento* assento = new Assento;
    if (assento->preco > 100) {
        std::println("caro");
    } else {
        std::println("barato");
    }
    delete assento;
    return 0;
}
```

```output
==N== Conditional jump or move depends on uninitialised value(s)
==N==    at 0x0: main (novo_assento.cpp:10)
==N== 
barato
==N== 
==N== HEAP SUMMARY:
==N==     in use at exit: 0 bytes in 0 blocks
==N==   total heap usage: 2 allocs, 2 frees, 4,104 bytes allocated
==N== 
==N== All heap blocks were freed -- no leaks are possible
==N== 
==N== Use --track-origins=yes to see where uninitialised values come from
==N== For lists of detected and suppressed errors, rerun with: -s
==N== ERROR SUMMARY: 1 errors from 1 contexts (suppressed: 0 from 0)
```

```notes
10 = "Ninguém definiu `preco`. ASan e UBSan rodam este programa sem dizer nada."
```

## incidente_codec.log

{{quiz:c2-incident-1}}

# clang-tidy e -Werror

- O clang-tidy lê o código-fonte.
- Você escolhe as verificações.
- Aviso que derruba o build é corrigido.

## ideia.md

```md
# clang-tidy e -Werror
- O clang-tidy analisa o código sem rodar, com as mesmas flags de compilação do build.
- `--checks=-*,nome` parte do zero e liga o que você nomear. Um arquivo `.clang-tidy` guarda a lista.
- `--warnings-as-errors=<verificações>` transforma os achados delas em erros.
- `-Werror` faz isso com os avisos do compilador.
- Uma lista curta que o time trata vale mais que tudo ligado.
- Compare com `.github/workflows/ci.yml`, onde o clippy roda com `-D warnings`.
- Veja a documentação do clang-tidy, "Clang-Tidy".
```

## media.cpp

```cpp
double media(int total, int quantos) {
    const double resultado = total / quantos;
    return resultado;
}

int main() { return media(7, 2) > 3.0 ? 0 : 1; }
```

```output
1 warning generated.
media.cpp:2:30: warning: result of integer division used in a floating point context; possible loss of precision [bugprone-integer-division]
    2 |     const double resultado = total / quantos;
      |                              ^
```

```notes
2 = "Sete por dois dá 3 aqui, e só depois vira `double`."
```

## atribuicao_no_if.cpp

```cpp
int main() {
    int situacao = 0;
    if (situacao = 3) {
        return situacao;
    }
    return 0;
}
```

```output
atribuicao_no_if.cpp:3:18: error: using the result of an assignment as a condition without parentheses [-Werror,-Wparentheses]
    3 |     if (situacao = 3) {
      |         ~~~~~~~~~^~~
atribuicao_no_if.cpp:3:18: note: place parentheses around the assignment to silence this warning
    3 |     if (situacao = 3) {
      |                  ^  
      |         (           )
atribuicao_no_if.cpp:3:18: note: use '==' to turn this assignment into an equality comparison
    3 |     if (situacao = 3) {
      |                  ^
      |                  ==
1 error generated.
```

```notes
3 = "Por padrão é só um aviso; com `-Werror` não há programa."
```

## incidente_ignorado.log

{{quiz:c3-incident-1}}

# Fuzzing com libFuzzer

- O fuzzer inventa entradas.
- Ele aprende com o código alcançado.
- Um achado vira teste.

## ideia.md

```md
# Fuzzing com libFuzzer
- O libFuzzer chama a sua função `LLVMFuzzerTestOneInput` sem parar, com bytes novos.
- Ele guarda as entradas que alcançam código novo e as modifica mais.
- Compile com `-fsanitize=fuzzer,address`: o fuzzer fornece o `main`, o ASan percebe os acessos ruins.
- Ele para numa queda ou num relato de sanitizer e salva a entrada em um arquivo.
- Rode o binário com esse arquivo para repetir a falha.
- Veja a documentação do LLVM, "libFuzzer".
```

## fuzz_iniciais.cpp

```text
#include <cstddef>
#include <cstdint>
#include <string>
#include <string_view>

// Do programa que está sendo testado.
std::string iniciais(std::string_view nome);

extern "C" int LLVMFuzzerTestOneInput(const std::uint8_t* dados, std::size_t tamanho) {
    iniciais({reinterpret_cast<const char*>(dados), tamanho});
    return 0;
}
```

```notes
9 = "O fuzzer chama isto uma vez por entrada. A ligação usa `iniciais`, de `iniciais.cpp`, compilado sem aquele `main`."
```

## iniciais.cpp

```cpp
#include <print>
#include <string>
#include <string_view>

std::string iniciais(std::string_view nome) {
    std::string resultado{nome.substr(0, 1)};
    for (std::size_t i = 0; i < nome.size(); ++i) {
        if (nome[i] == ' ') {
            resultado += nome[i + 1];
        }
    }
    return resultado;
}

int main() {
    // A entrada que o fuzzer salvou: um nome que termina em espaço.
    const char* salva = new char[4]{'a', 'n', 'a', ' '};
    std::println("{}", iniciais({salva, 4}));
    delete[] salva;
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: heap-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 1 at 0x0 thread T0
    #0 0x0 in iniciais(std::__1::basic_string_view<char, std::__1::char_traits<char>>) iniciais.cpp:9:26
    #1 0x0 in main iniciais.cpp:18:24
    ...

0x0 is located 0 bytes after 4-byte region [0x0,0x0)
allocated by thread T0 here:
    #0 0x0 in operator new[](unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:111:37
    #1 0x0 in main iniciais.cpp:17:25
    ...

SUMMARY: AddressSanitizer: heap-buffer-overflow iniciais.cpp:9:26 in iniciais(std::__1::basic_string_view<char, std::__1::char_traits<char>>)
```

```notes
9 = "Depois do último espaço não há próxima letra."
```

## incidente_fuzz.log

{{quiz:c4-incident-1}}

# Extra: uma matriz no CI

- Um job só não faz tudo.
- Cada job tem suas flags.
- Todo job roda os testes.

## ideia.md

```md
# Extra: uma matriz no CI
- Uma matriz roda os mesmos passos uma vez para cada conjunto de opções.
- Um par comum: build de depuração com ASan e UBSan, e build de release com endurecimento.
- Código protegido por macros muda de job para job: cada um verifica só o que as suas flags compilam.
- O TSan, se o programa tem threads, é mais uma entrada.
- Um job que falha precisa barrar o merge.
- Veja a documentação do GitHub Actions, "Running variations of jobs in a workflow".
```

## ci.yml

```yaml
jobs:
  testes:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        flags:
          - "-g -fsanitize=address,undefined -fno-sanitize-recover=all"
          - "-O2 -D_GLIBCXX_ASSERTIONS"
    steps:
      - uses: actions/checkout@v4
      - run: cmake -S . -B build -DCMAKE_CXX_FLAGS="${{ matrix.flags }}"
      - run: cmake --build build
      - run: ctest --test-dir build --output-on-failure
```

```notes
7 = "O primeiro job procura uso ruim de memória."
8 = "O segundo compila otimizado, com as asserções da biblioteca ligadas."
```

## qual_build.cpp

```cpp
#include <print>

int main() {
#if __has_feature(address_sanitizer)
    std::println("ASAN: sim");
#else
    std::println("ASAN: não");
#endif
#ifdef __OPTIMIZE__
    std::println("OTIMIZADO: sim");
#else
    std::println("OTIMIZADO: não");
#endif
    return 0;
}
```

```output
ASAN: sim
OTIMIZADO: não
```

```notes
4 = "O jeito do Clang de perguntar se há ASan neste build."
9 = "Definida quando o compilador otimiza."
```

## esteira.sh

{{quiz:c1-trap-1}}
