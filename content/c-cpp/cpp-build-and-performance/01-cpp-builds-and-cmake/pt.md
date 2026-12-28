+++
title = "Build, ligação e CMake"
npc = "Mestre Benício Argamassa"
hello = [
  "Cada tijolo aqui foi assado sozinho. Alguém ainda precisa juntar todos numa parede.",
  "Venha ver o que a argamassa faz, e o que ela deixa passar sem dizer nada.",
]
after = "A parede está de pé. Agora você sabe qual tijolo culpar quando ela não estiver."

[techniques.cpp-one-definition-per-symbol]
name = "Uma definição por símbolo"
desc = "Uma função ou variável é definida exatamente uma vez no programa, ou marcada `inline` quando a definição precisa ficar num header."

[techniques.cpp-targets-not-global-flags]
name = "Alvos e `target_link_libraries`, não flags globais"
desc = "Coloque caminhos de inclusão, flags e dependências no alvo que precisa deles, para nada mais herdar por acidente."

[techniques.cpp-pin-dependency-versions]
name = "Fixar a versão das dependências"
desc = "Nomeie cada dependência por algo que não se mova, e atualize num commit só para isso."

[techniques.cpp-harden-release-builds]
name = "Flags de proteção no build de release"
desc = "Gere o release com as funções de biblioteca fortificadas, protetor de pilha e executável independente de posição."
+++

# Unidades e linker

- Cada arquivo é compilado sozinho.
- O linker junta as peças.
- Promessa precisa de corpo.

## ideia.md

```md
# Unidades e linker
- Um arquivo `.cpp` com os headers colados dentro é uma unidade de tradução. O compilador transforma cada uma num arquivo objeto.
- Uma declaração diz que um nome existe. Uma definição dá a ele um corpo ou memória.
- O linker casa cada nome que um objeto usa com o objeto que o define.
- Em C++ o símbolo carrega os tipos dos parâmetros, então duas sobrecargas são dois símbolos.
- `undefined reference` quer dizer que um nome foi usado e ninguém o definiu.
- Veja no cppreference, "Definitions and ODR".
```

```panel
kind = "flow"
title = "Dos fontes ao programa"
steps = [["`main.cpp` vira `main.o`", "`preco.cpp` vira `preco.o`"], "linker", "programa"]
```

## sobrecargas.cpp

```cpp
#include <print>

int tarifa(int paradas) { return paradas * 4; }

double tarifa(double km) { return km * 1.5; }

int main() {
    std::println("{}", tarifa(3));
    std::println("{}", tarifa(3.0));
    return 0;
}
```

```output
12
4.5
```

```notes
5 = "Mesmo nome, outro tipo de parâmetro: outra função para o linker."
```

## metodo_sem_corpo.cpp

```cpp
struct Taximetro {
    int km = 0;
    int preco() const;
};

int main() {
    const Taximetro taximetro{4};
    return taximetro.preco();
}
```

```output
/usr/bin/ld: /tmp/metodo_sem_corpo-36ba83.o: in function `main':
metodo_sem_corpo.cpp:(.text+0x1b): undefined reference to `Taximetro::preco() const'
clang++: error: linker command failed with exit code 1 (use -v to see invocation)
```

```notes
3 = "Declarado aqui, definido em lugar nenhum. O compilador acredita; o linker não pode."
```

# Bibliotecas e ODR

- Biblioteca é código compilado.
- Estática é copiada; dinâmica, carregada.
- Um programa, uma definição.

## ideia.md

```md
# Bibliotecas e ODR
- Uma biblioteca estática (`.a`) é um saco de arquivos objeto. O linker copia para o executável o que precisa.
- Uma biblioteca compartilhada (`.so`) fica fora e é carregada quando o programa começa; muitos programas usam a mesma cópia.
- Os objetos que entram numa biblioteca compartilhada precisam ser compilados como código independente de posição (`-fPIC`).
- A regra de uma definição (ODR): uma função ou variável que não é `inline` é definida uma vez no programa inteiro.
- Uma classe, uma função `inline` ou um template pode ser definido em várias unidades, desde que as definições sejam iguais.
- Entre unidades, quebrar a ODR não exige diagnóstico: o programa é mal formado e nada garante o que ele faz.
- `#pragma once` evita colar um header duas vezes numa unidade.
- Veja no cppreference, "Definitions and ODR".
```

## bibliotecas.sh

```bash
# biblioteca estatica: um arquivo de objetos
clang++ -c preco.cpp -o preco.o
ar rcs libpreco.a preco.o
clang++ main.o libpreco.a -o loja
# bibliotecas compartilhadas que o programa carrega ao comecar
ldd ./loja
```

```notes
3 = "`ar` junta objetos num arquivo de biblioteca."
6 = "`ldd` lista as bibliotecas compartilhadas de que o programa precisa."
```

## definicao_dupla.cpp

```cpp
struct Preco {
    int centavos = 0;
};

struct Preco {
    int centavos = 0;
    int imposto = 0;
};

int main() { return 0; }
```

```output
definicao_dupla.cpp:5:8: error: redefinition of 'Preco'
    5 | struct Preco {
      |        ^
definicao_dupla.cpp:1:8: note: previous definition is here
    1 | struct Preco {
      |        ^
1 error generated.
```

```notes
5 = "Dentro de uma unidade o compilador vê as duas. Entre duas unidades, ninguém é obrigado."
```

## armadilha_cabecalho.cpp

{{quiz:c2-trap-1}}

## incidente_totais.log

{{quiz:c2-incident-1}}

# Alvos no CMake

- Um alvo é algo que se constrói.
- Ajustes pertencem aos alvos.
- Ferramentas leem os comandos.

## ideia.md

```md
# Alvos no CMake
- `add_library` e `add_executable` declaram alvos.
- `target_link_libraries(app PRIVATE preco)` diz que `app` usa `preco`.
- Ajustes `PUBLIC` valem para o alvo e para quem liga com ele; `PRIVATE` ficam no alvo; `INTERFACE` valem só para quem usa.
- `add_compile_options` age sobre os alvos criados depois dele, naquela pasta e abaixo.
- `-Werror` transforma todo aviso do compilador em erro.
- Com geradores Makefile ou Ninja, `-DCMAKE_EXPORT_COMPILE_COMMANDS=ON` grava o `compile_commands.json`.
- Veja o manual do CMake "cmake-buildsystem(7)". Compare o workspace no `Cargo.toml` da raiz do Lambdaria.
```

## CMakeLists.txt

```text
cmake_minimum_required(VERSION 3.28)
project(loja CXX)

add_library(preco preco.cpp)
target_include_directories(preco PUBLIC include)

add_executable(loja main.cpp)
target_link_libraries(loja PRIVATE preco)
target_compile_options(loja PRIVATE -Wall -Wextra)
```

```notes
5 = "Quem liga com `preco` também recebe essa pasta de inclusão."
9 = "Uma opção de aviso só para o nosso alvo."
```

## cabecalho_ausente.cpp

```cpp
#include "preco/preco.h"

int main() { return preco_de(2); }
```

```output
cabecalho_ausente.cpp:1:10: fatal error: 'preco/preco.h' file not found
    1 | #include "preco/preco.h"
      |          ^~~~~~~~~~~~~~~
1 error generated.
```

```notes
1 = "Nenhuma pasta de inclusão foi dada para ele: é o papel de `target_include_directories`."
```

# Dependências

- Código dos outros tem versões.
- Um nome pode se mover.
- Atualize de propósito.

## ideia.md

```md
# Dependências
- O `FetchContent` baixa uma dependência quando o CMake configura, e a constrói junto com o projeto.
- vcpkg e Conan são gerenciadores de pacotes; cada um lê um arquivo com o que o projeto precisa.
- Uma versão fixada nomeia um conteúdo exato: o hash completo de um commit, ou a URL de um arquivo com o `URL_HASH`.
- Um branch se move a cada push, e até uma tag pode ser movida.
- Uma atualização é um commit só dela, construído e testado.
- Veja o manual do CMake, "FetchContent".
```

## dependencias.cmake

```text
include(FetchContent)
FetchContent_Declare(
  dinheiro
  URL https://example.invalid/dinheiro-2.1.0.tar.gz
  URL_HASH SHA256=${DINHEIRO_SHA256}
)
FetchContent_MakeAvailable(dinheiro)
```

```notes
5 = "O SHA-256 do arquivo exato que se quer."
```

## guarda_de_versao.cpp

```cpp
// Num projeto real, este numero vem do header da propria biblioteca.
#define DINHEIRO_MAJOR 1

static_assert(DINHEIRO_MAJOR == 2, "este servico precisa de dinheiro 2.x");

int main() { return 0; }
```

```output
guarda_de_versao.cpp:4:15: error: static assertion failed due to requirement '1 == 2': este servico precisa de dinheiro 2.x
    4 | static_assert(DINHEIRO_MAJOR == 2, "este servico precisa de dinheiro 2.x");
      |               ^~~~~~~~~~~~~~~~~~~
guarda_de_versao.cpp:2:24: note: expanded from macro 'DINHEIRO_MAJOR'
    2 | #define DINHEIRO_MAJOR 1
      |                        ^
1 error generated.
```

```notes
4 = "Para o build cedo quando a versão principal está errada."
```

## incidente_build.log

{{quiz:c4-incident-1}}

# Extra: proteções

- O release pode se defender.
- Flags limitam o estrago.
- O bug continua lá.

## ideia.md

```md
# Extra: proteções
- `-D_FORTIFY_SOURCE=3` faz a glibc conferir chamadas como `strcpy` e `memcpy` quando o compilador sabe o tamanho do destino. Precisa de um build otimizado.
- `-fstack-protector-strong` põe um valor de guarda nos quadros de pilha arriscados e o confere antes de a função retornar.
- `-fPIE -pie` gera um executável que pode ser carregado num endereço aleatório.
- Elas impedem ou atrapalham um ataque; não consertam o código. Para achar o bug, use os sanitizers.
- Veja o "Compiler User's Manual" do Clang.
```

## cracha.cpp

```cpp
#include <cstdio>
#include <cstring>

static void imprimir_cracha(const char* nome) {
    char rotulo[8];
    std::strcpy(rotulo, nome);
    std::puts(rotulo);
}

int main(int argc, char** argv) {
    imprimir_cracha(argc > 1 ? argv[1] : "maria-clara");
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: stack-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
WRITE of size 12 at 0x0 thread T0
    #0 0x0 in strcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:642:5
    #1 0x0 in imprimir_cracha(char const*) cracha.cpp:6:5
    #2 0x0 in main cracha.cpp:11:5
    ...

Address 0x0 is located in stack of thread T0 at offset 40 in frame
    #0 0x0 in imprimir_cracha(char const*) cracha.cpp:4

  This frame has 1 object(s):
    [32, 40) 'rotulo' (line 5) <== Memory access at offset 40 overflows this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-buffer-overflow cracha.cpp:6:5 in imprimir_cracha(char const*)
```

```notes
5 = "`rotulo` tem lugar para 7 caracteres e a marca de fim."
```

## cracha_release.cpp

```cpp
#include <cstdio>
#include <cstring>

static void imprimir_cracha(const char* nome) {
    char rotulo[8];
    std::strcpy(rotulo, nome);
    std::puts(rotulo);
}

int main(int argc, char** argv) {
    imprimir_cracha(argc > 1 ? argv[1] : "maria-clara");
    return 0;
}
```

```output
*** buffer overflow detected ***: terminated
Aborted
```

```notes
6 = "Mesmo código, gerado com `-O2 -D_FORTIFY_SOURCE=3`: a cópia é conferida e o processo para."
```

## incidente_release.log

{{quiz:c5-incident-1}}
