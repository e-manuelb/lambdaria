+++
title = "Views e tempos de vida"
npc = "Mestre Elias Luneta"
hello = [
  "Pela luneta se vê a torre. Ela continua lá? A luneta não sabe.",
  "Quem só olha precisa saber até quando há o que olhar.",
]
after = "Agora você desconfia de todo endereço que dura mais que o dono."

[techniques.cpp-views-for-parameters-not-storage]
name = "Views só como parâmetro"
desc = "Use `string_view` e `span` para ler durante a chamada; para guardar, copie para um tipo dono."

[techniques.cpp-capture-by-value-when-outliving]
name = "Capturar por valor o que vai além"
desc = "Se a lambda sobrevive ao escopo, capture por valor o que ela usa."

[techniques.cpp-never-return-a-reference-to-a-local]
name = "Nunca devolver referência a local"
desc = "Devolva locais por valor, nunca por referência, ponteiro ou view."

+++

# string_view e span

- Olham sem possuir.
- Ótimos como parâmetro.
- Não copiam dados.

## ideia.md

```md
# string_view e span
- `std::string_view` é um endereço e um tamanho sobre caracteres que pertencem a outro.
- `std::span<T>` faz o mesmo para uma sequência contígua, como um array ou um `std::vector`.
- Como parâmetros, aceitam várias origens sem copiar.
- Eles não mantêm os dados vivos: o dono precisa durar mais que a view.
- Use `std::span<const T>` quando a função só lê.
- Veja C++ Core Guidelines, `SL.str.2` e `R.14`.
- Compare com Rust: o borrow checker verifica os tempos de vida na compilação.
```

## medias.cpp

```cpp
#include <print>
#include <span>
#include <string>
#include <string_view>
#include <vector>

static int vogais(std::string_view texto) {
    int total = 0;
    for (char letra : texto) {
        if (std::string_view("aeiou").contains(letra)) {
            total++;
        }
    }
    return total;
}

static int soma(std::span<const int> numeros) {
    int total = 0;
    for (int numero : numeros) {
        total += numero;
    }
    return total;
}

int main() {
    std::string cidade = "aveiro";
    std::vector<int> notas{7, 8, 9};
    int fixas[2] = {1, 2};
    std::println("{} {}", vogais(cidade), vogais("porto"));
    std::println("{} {}", soma(notas), soma(fixas));
    return 0;
}
```

```output
4 2
24 3
```

```notes
8 = "Aceita `std::string`, literal e outra view, sem copiar os caracteres."
18 = "`span` é a mesma ideia para uma sequência contígua."
```

## incidente_auditoria.log

{{quiz:c1-incident-1}}

# View de um temporário

- Temporário morre cedo.
- A view fica pendente.
- O ASan aponta.

## ideia.md

```md
# View de um temporário
- Um temporário é destruído no fim da expressão completa em que nasceu, a não ser que seja ligado direto a uma `const T&` ou `T&&`, o que estende seu tempo de vida.
- Uma view dele, guardada numa variável, fica apontando para memória liberada.
- O compilador avisa em alguns casos, não em todos: quando a view atravessa uma função, pode passar calado.
- O AddressSanitizer acusa a leitura em execução como `heap-use-after-free` quando o texto estava no heap.
- Guarde uma `std::string` quando o texto precisa durar.
```

## pasta.cpp

```cpp
#include <print>
#include <string>
#include <string_view>

static std::string caminho_de(const std::string& arquivo) {
    return "documentos-compartilhados-da-equipe/" + arquivo;
}

static std::string_view pasta_de(std::string_view caminho) {
    return caminho.substr(0, caminho.find('/'));
}

int main() {
    std::string_view pasta = pasta_de(caminho_de("ata.txt"));
    std::println("{}", pasta);
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: heap-use-after-free on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 35 at 0x0 thread T0
    ...
    #24 0x0 in void std::__1::println[abi:nqe230108]<std::__1::basic_string_view<char, std::__1::char_traits<char>>&>(std::__1::basic_format_string<char, std::__1::type_identity<std::__1::basic_string_view<char, std::__1::char_traits<char>>&>::type>, std::__1::basic_string_view<char, std::__1::char_traits<char>>&) $LLVM/bin/../include/c++/v1/print:353:3
    #25 0x0 in main pasta.cpp:15:5
    ...

0x0 is located 0 bytes inside of 48-byte region [0x0,0x0)
freed by thread T0 here:
    #0 0x0 in operator delete(void*, unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:187:3
    #1 0x0 in main pasta.cpp:14:30
    ...

previously allocated by thread T0 here:
    #0 0x0 in operator new(unsigned long) /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_new_delete.cpp:109:35
    ...

SUMMARY: AddressSanitizer: heap-use-after-free pasta.cpp:15:5 in main
```

```notes
14 = "A `std::string` temporária morre no fim desta linha."
```

## armadilha_leitor.cpp

{{quiz:c2-trap-1}}

# Referência a uma local

- A local morre ao sair.
- Não a devolva por `&`.
- Devolva o valor.

## ideia.md

```md
# Referência a uma local
- Uma variável local é destruída quando a função termina.
- Devolver uma referência, um ponteiro ou uma view dela deixa quem chamou sem objeto.
- O Clang avisa com `-Wreturn-stack-address`.
- Devolva por valor: a elisão e o movimento, do mestre anterior, tornam isso barato.
- Veja C++ Core Guidelines, `F.43`.
```

## etiqueta.cpp

```cpp
#include <print>
#include <string>

static const std::string& etiqueta(int numero) {
    std::string texto = "caixa " + std::to_string(numero);
    return texto;
}

int main() {
    std::println("{}", etiqueta(3));
    return 0;
}
```

```output
etiqueta.cpp:6:12: warning: reference to stack memory associated with local variable 'texto' returned [-Wreturn-stack-address]
    6 |     return texto;
      |            ^~~~~
1 warning generated.
```

## incidente_placar.log

{{quiz:c3-incident-1}}

# Capturas que sobrevivem

- `[&]` não copia.
- `[x]` copia o valor.
- Quem sai do escopo copia.

## ideia.md

```md
# Capturas que sobrevivem
- Uma lambda captura variáveis por referência, `[&x]`, ou por valor, `[x]`.
- Por referência, ela depende da variável original continuar viva.
- Se a lambda é guardada, devolvida ou executada depois, capture por valor.
- A cópia é feita quando a lambda é criada; mudanças posteriores na variável não entram.
- Veja C++ Core Guidelines, `F.53`.
```

## alarme.cpp

```cpp
#include <functional>
#include <print>

static std::function<int()> agendar() {
    int minutos = 15;
    std::function<int()> aviso = [&minutos] { return minutos; };
    return aviso;
}

int main() {
    auto aviso = agendar();
    std::println("{}", aviso());
    return 0;
}
```

```output
=================================================================
==N==ERROR: AddressSanitizer: stack-use-after-return on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in agendar()::$_0::operator()() const alarme.cpp:6:54
    ...
    #7 0x0 in main alarme.cpp:12:24
    ...

Address 0x0 is located in stack of thread T0 at offset 32 in frame
    #0 0x0 in agendar() alarme.cpp:4

  This frame has 1 object(s):
    [32, 36) 'minutos' (line 5) <== Memory access at offset 32 is inside this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-use-after-return alarme.cpp:6:54 in agendar()::$_0::operator()() const
```

```notes
6 = "A lambda guarda só o endereço da variável local."
```

## alarme_copia.cpp

```cpp
#include <functional>
#include <print>

static std::function<int()> agendar() {
    int minutos = 15;
    std::function<int()> aviso = [minutos] { return minutos; };
    minutos = 30;
    return aviso;
}

int main() {
    auto aviso = agendar();
    std::println("{}", aviso());
    return 0;
}
```

```output
15
```

```notes
6 = "A lambda leva a própria cópia, feita neste momento."
```

## incidente_agendador.log

{{quiz:c4-incident-1}}

# clang::lifetimebound

- Anota o parâmetro.
- O compilador avisa mais.
- Não cobre tudo.

## ideia.md

```md
# clang::lifetimebound
- `[[clang::lifetimebound]]` num parâmetro diz que o resultado pode apontar para o argumento.
- Com isso, o Clang avisa quando o resultado é guardado a partir de um temporário.
- É uma anotação do Clang, não do padrão.
- Ela ajuda a achar erros, mas não muda o tempo de vida de nada.
```

## dica.cpp

```cpp
#include <print>
#include <string>

static const std::string& primeiro(const std::string& a [[clang::lifetimebound]]) { return a; }

int main() {
    const std::string& nome = primeiro(std::string("lista de chamada"));
    std::println("{}", nome);
    return 0;
}
```

```output
dica.cpp:7:40: warning: temporary bound to local reference 'nome' will be destroyed at the end of the full-expression [-Wdangling]
    7 |     const std::string& nome = primeiro(std::string("lista de chamada"));
      |                                        ^~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
1 warning generated.
```
