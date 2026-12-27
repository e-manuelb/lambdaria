+++
title = "Contêineres sequenciais e invalidação"
npc = "Mestra Amélia Prateleira"
hello = [
  "Cada coisa na sua prateleira. O problema começa quando a prateleira inteira muda de lugar.",
  "Antes de guardar um endereço, pergunte quem ainda pode mexer na estante.",
]
after = "Agora você sabe quando um endereço ainda vale e quando só parece valer."

[techniques.cpp-reserve-when-size-is-known]
name = "Reserve quando souber o tamanho"
desc = "Chame `reserve` antes de encher um `std::vector` cujo tamanho você já conhece."

[techniques.cpp-never-hold-an-iterator-across-growth]
name = "Não guarde iterador através de crescimento"
desc = "Depois de um `push_back`, `insert` ou `erase`, pegue de novo o iterador, o ponteiro ou a referência."

[techniques.cpp-erase-if-instead-of-erase-loop]
name = "`std::erase_if` no lugar do laço"
desc = "Para remover por uma condição, use `std::erase_if` em vez de `erase` dentro de um laço."

[techniques.cpp-harden-libcxx-in-test-builds]
name = "libc++ endurecida nos testes"
desc = "Ligue o modo de endurecimento da libc++ em builds de depuração e de teste."

+++

# std::vector: tamanho e capacidade

- Elementos contíguos.
- Capacidade é a folga.
- `reserve` evita mudanças.

## ideia.md

```md
# std::vector: tamanho e capacidade
- `std::vector` guarda os elementos em um bloco contíguo da heap.
- `size()` é quantos elementos existem; `capacity()` é quantos cabem no bloco atual.
- Quando não cabe mais, o vetor pede um bloco maior, leva os elementos e libera o antigo. O fator de crescimento não é fixado pelo padrão.
- `shrink_to_fit()` pede para o vetor devolver a folga; o padrão não obriga a atender.
- `reserve(n)` garante capacidade para pelo menos `n` elementos sem mudar o tamanho.
- `resize(n)` é diferente: muda o tamanho e cria elementos.
- Veja o cppreference, "std::vector".
```

## poltronas.cpp

```cpp
#include <print>
#include <vector>

int main() {
    std::vector<int> poltronas;
    poltronas.reserve(4);
    std::println("tamanho: {}", poltronas.size());

    std::size_t prometida = poltronas.capacity();
    for (int i = 1; i <= 4; i++) {
        poltronas.push_back(i * 10);
    }
    std::println("mesmo bloco: {}", poltronas.capacity() == prometida);

    poltronas.push_back(50);
    std::println("tamanho: {}", poltronas.size());
    std::println("cresceu: {}", poltronas.capacity() > prometida);
    return 0;
}
```

```output
tamanho: 0
mesmo bloco: true
tamanho: 5
cresceu: true
```

```notes
6 = "Reserva espaço; o tamanho continua zero."
```

## incidente_partida.log

{{quiz:c1-incident-1}}

# Invalidação

- Crescer move tudo.
- Endereços antigos morrem.
- Pegue-os de novo.

## ideia.md

```md
# Invalidação
- Iteradores, ponteiros e referências para elementos apontam para dentro do bloco do vetor.
- Se um `push_back` ou `insert` realocar, todos eles deixam de valer.
- Sem realocação, `insert` e `erase` ainda invalidam o que está do ponto alterado em diante.
- Um índice continua sendo um número: é possível guardá-lo e indexar de novo depois.
- O AddressSanitizer acusa a leitura no bloco antigo como `heap-use-after-free`.
- Em Rust a mesma ideia nem compila: veja o capítulo extra de `rust-borrowing`.
- Veja o cppreference, "Iterator invalidation".
```

## lista_de_musicas.cpp

```cpp
#include <print>
#include <string>
#include <vector>

int main() {
    std::vector<std::string> musicas{"abertura da primeira noite de festa", "refrao"};
    for (auto it = musicas.begin(); it != musicas.end(); ++it) {
        if (it->starts_with("abertura")) {
            musicas.push_back("bis: abertura");
        }
    }
    std::println("{}", musicas.size());
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: heap-use-after-free on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 1 at 0x0 thread T0
    ...
    #4 0x0 in std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>::starts_with[abi:nqe230108](char const*) const $LLVM/bin/../include/c++/v1/string:2010:12
    #5 0x0 in main lista_de_musicas.cpp:8:17
    ...

0x0 is located 24 bytes inside of 48-byte region [0x0,0x0)
freed by thread T0 here:
    ...
    #9 0x0 in std::__1::vector<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>, std::__1::allocator<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>>>::push_back[abi:nqe230108](std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>&&) $LLVM/bin/../include/c++/v1/__vector/vector.h:466:90
    #10 0x0 in main lista_de_musicas.cpp:9:21
    ...

previously allocated by thread T0 here:
    ...
    #8 0x0 in std::__1::vector<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>, std::__1::allocator<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>>>::vector[abi:nqe230108](std::initializer_list<std::__1::basic_string<char, std::__1::char_traits<char>, std::__1::allocator<char>>>) $LLVM/bin/../include/c++/v1/__vector/vector.h:276:5
    #9 0x0 in main lista_de_musicas.cpp:6:30
    ...

SUMMARY: AddressSanitizer: heap-use-after-free lista_de_musicas.cpp:8:17 in main
```

```notes
9 = "Se o vetor realocar aqui, `it` e `end()` anteriores já não valem."
```

## armadilha_matricula.cpp

{{quiz:c2-trap-1}}

## incidente_etiqueta.log

{{quiz:c2-incident-1}}

# at, [] e libc++ endurecida

- `[]` não confere.
- `at` lança exceção.
- O endurecimento interrompe.

## ideia.md

```md
# at, [] e libc++ endurecida
- `v[i]` não confere o índice: fora dos limites é comportamento indefinido.
- `v.at(i)` confere e lança `std::out_of_range`.
- A libc++ tem modos de endurecimento, escolhidos com a macro `_LIBCPP_HARDENING_MODE`.
- No modo `FAST`, um `[]` fora dos limites interrompe o programa em vez de ler o que houver ali.
- Use o modo `FAST` ou `DEBUG` nos builds de depuração e de teste.
- Veja a documentação da libc++, "Hardening Modes".
```

## com_at.cpp

```cpp
#include <print>
#include <stdexcept>
#include <vector>

int main() {
    std::vector<int> andares{2, 4, 6};
    try {
        std::println("{}", andares.at(3));
    } catch (const std::out_of_range&) {
        std::println("andar inexistente");
    }
    return 0;
}
```

```output
andar inexistente
```

## endurecido.cpp

```cpp
#include <print>
#include <vector>

int main() {
    std::vector<int> andares{2, 4, 6};
    std::size_t pedido = andares.size();
    std::println("lendo {}", pedido);
    std::println("{}", andares[pedido]);
    return 0;
}
```

```output
lendo 3
Illegal instruction
```

```notes
8 = "O índice é igual ao tamanho: um além do último."
```

## incidente_relatorio.log

{{quiz:c3-incident-1}}

# array, deque, string e erase_if

- Cada um no seu uso.
- Regras diferentes de invalidação.
- `erase_if` remove de uma vez.

## ideia.md

```md
# array, deque, string e erase_if
- `std::array<T, N>` tem tamanho fixo e não aloca na heap: nada o faz mudar de lugar.
- `std::deque` insere barato nas duas pontas. Inserir numa ponta invalida os iteradores, mas não as referências aos elementos.
- `std::string` é um contêiner de caracteres: modificá-la pode invalidar o que aponta para dentro dela.
- `std::remove_if` só empurra para a frente os que ficam, sem encolher o contêiner.
- Cada `erase` no meio de um vetor desloca o resto; dentro de um laço, o custo cresce com o quadrado do tamanho.
- `std::erase_if(c, condicao)` percorre uma vez e devolve quantos saíram.
```

## fila_de_pedidos.cpp

```cpp
#include <array>
#include <deque>
#include <print>
#include <string>
#include <vector>

int main() {
    std::array<int, 3> caixas{1, 2, 3};
    std::deque<std::string> fila{"Davi"};
    std::string& primeiro = fila.front();
    fila.push_front("Vera");
    fila.push_back("Noel");
    std::println("{} {} {}", caixas.size(), fila.front(), primeiro);

    std::vector<int> notas{3, 9, 4, 8, 2};
    auto saidos = std::erase_if(notas, [](int nota) { return nota < 5; });
    std::println("{} {}", saidos, notas.size());
    return 0;
}
```

```output
3 Vera Davi
3 2
```

```notes
12 = "A referência segue no mesmo elemento, mesmo com a inserção na frente."
```

## incidente_limpeza.log

{{quiz:c4-incident-1}}

# std::vector<bool>

- Um bit por valor.
- `[]` devolve um proxy.
- Código genérico tropeça nele.

## ideia.md

```md
# std::vector<bool>
- `std::vector<bool>` é uma especialização que guarda cada valor em um bit.
- Como não há `bool` endereçável, `v[i]` de um vetor não constante devolve um objeto proxy.
- Por isso ele foge das regras dos outros contêineres e surpreende em código genérico.
- Quando precisar de elementos de verdade, `std::vector<char>` é uma saída.
```

## lampadas.cpp

```cpp
#include <print>
#include <vector>

int main() {
    std::vector<bool> lampadas{true, false, true};
    bool copia = lampadas[1];
    lampadas.flip();
    std::println("{} {} {}", copia, bool(lampadas[0]), bool(lampadas[1]));
    return 0;
}
```

```output
false false true
```

```notes
6 = "Converter para `bool` copia o valor do bit."
```
