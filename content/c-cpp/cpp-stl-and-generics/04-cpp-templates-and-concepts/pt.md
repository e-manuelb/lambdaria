+++
title = "Templates e conceitos"
npc = "Mestre Duarte Carimbo"
hello = [
  "Um carimbo, muitas peças: você desenha uma vez e o compilador carimba uma para cada tipo.",
  "Mas carimbo sem regra marca qualquer coisa. Vamos dar regras ao seu.",
]
after = "Seus templates agora dizem o que aceitam."

[techniques.cpp-constrain-template-parameters-with-a-concept]
name = "Restrinja o template com um conceito"
desc = "Diga na assinatura que tipos o template aceita."

[techniques.cpp-constexpr-for-tables-known-at-compile-time]
name = "`constexpr` para tabelas fixas"
desc = "Calcule na compilação o que já se sabe na compilação."

[techniques.cpp-templates-for-algorithms-virtual-for-runtime-choice]
name = "Template ou virtual"
desc = "Template quando o tipo é conhecido na compilação; função virtual quando a escolha vem em execução."

+++

# Templates de função e de classe

- Um molde, muitos tipos.
- O compilador deduz o tipo.
- Classes também.

## ideia.md

```md
# Templates de função e de classe
- `template <typename T>` antes de uma função cria um molde: `T` é preenchido em cada uso.
- Numa chamada, o compilador deduz `T` pelos argumentos; dá para dizer o tipo à mão, como em `maior<double>(2, 2.5)`.
- Os dois argumentos de um mesmo `T` precisam deduzir o mesmo tipo.
- Numa classe, `template <typename T> struct Caixa` é usada como `Caixa<int>`.
- Veja o cppreference, "Templates".
```

## etiquetas.cpp

```cpp
#include <print>
#include <string>

template <typename T> T maior(T a, T b) { return a < b ? b : a; }

template <typename T> struct Gaveta {
    T item;
    void mostra() const { std::println("gaveta: {}", item); }
};

int main() {
    std::println("{}", maior(3, 9));
    std::println("{}", maior<double>(2, 2.5));
    Gaveta<std::string>{"selos"}.mostra();
    return 0;
}
```

```output
9
2.5
gaveta: selos
```

```notes
4 = "O mesmo corpo serve a qualquer `T` que tenha `<`."
```

# Instanciação e headers

- Uma cópia por tipo.
- O corpo fica no header.
- Virtual escolhe em execução.

## ideia.md

```md
# Instanciação e headers
- Cada conjunto de argumentos usado gera uma instância: código de verdade, compilado à parte.
- Para instanciar, o compilador precisa do corpo; por isso templates costumam ficar em headers, e cada arquivo que os inclui os compila.
- Muitos tipos e muitos arquivos significam compilação lenta e binário maior.
- Template resolve o tipo na compilação; função `virtual` resolve em execução, o que permite guardar objetos diferentes no mesmo contêiner.
- Veja o cppreference, "Template instantiation".
```

## contador_por_tipo.cpp

```cpp
#include <print>

template <typename T> int proximo() {
    static int n = 0;
    return ++n;
}

int main() {
    std::println("{}", proximo<int>());
    std::println("{}", proximo<int>());
    std::println("{}", proximo<long>());
    return 0;
}
```

```output
1
2
1
```

```notes
4 = "Cada instância tem o seu próprio `static`."
```

## incidente_build.log

{{quiz:c2-incident-1}}

## incidente_plugins.log

{{quiz:c2-incident-2}}

# Conceitos

- A regra vai na assinatura.
- `requires` e a forma abreviada.
- O erro aponta a regra.

## ideia.md

```md
# Conceitos
- Um conceito é um predicado sobre tipos, avaliado na compilação: `std::integral<T>`, `std::floating_point<T>`.
- Ele entra como `template <std::integral T>`, numa cláusula `requires`, ou na forma abreviada `void f(std::integral auto x)`.
- Você pode definir o seu: `concept Nome = requires(T t) { t.area(); };`.
- A biblioteca tem outros, como `std::regular`: copiável, construível vazio e comparável com `==`.
- Com o conceito, o erro diz qual exigência o tipo não cumpre, no lugar da chamada.
- Compare com os trait bounds de `rust-generics-traits`.
- Veja o cppreference, "Constraints and concepts".
```

## areas.cpp

```cpp
#include <concepts>
#include <print>

template <typename T>
concept TemArea = requires(const T& t) {
    { t.area() } -> std::convertible_to<int>;
};

struct Canteiro {
    int lado;
    int area() const { return lado * lado; }
};

static void anunciar(const TemArea auto& coisa) { std::println("{}", coisa.area()); }

int main() {
    anunciar(Canteiro{3});
    return 0;
}
```

```output
9
```

```notes
14 = "Só aceita tipos que satisfazem o conceito."
```

## repetidos.cpp

```cpp
#include <concepts>

struct Cracha {
    int numero;
};

template <typename T> bool repetido(T a, T b) { return a == b; }

template <std::equality_comparable T> bool repetido_exigente(T a, T b) { return a == b; }

int main() {
    repetido(Cracha{7}, Cracha{7});
    repetido_exigente(Cracha{7}, Cracha{7});
    return 0;
}
```

```output
repetidos.cpp:13:5: error: no matching function for call to 'repetido_exigente'
   13 |     repetido_exigente(Cracha{7}, Cracha{7});
      |     ^~~~~~~~~~~~~~~~~
repetidos.cpp:9:44: note: candidate template ignored: constraints not satisfied [with T = Cracha]
    9 | template <std::equality_comparable T> bool repetido_exigente(T a, T b) { return a == b; }
      |                                            ^
repetidos.cpp:9:11: note: because 'Cracha' does not satisfy 'equality_comparable'
    9 | template <std::equality_comparable T> bool repetido_exigente(T a, T b) { return a == b; }
      |           ^
$LLVM/bin/../include/c++/v1/__concepts/equality_comparable.h:39:31: note: because '__weakly_equality_comparable_with<Cracha, Cracha>' evaluated to false
   39 | concept equality_comparable = __weakly_equality_comparable_with<_Tp, _Tp>;
      |                               ^
$LLVM/bin/../include/c++/v1/__concepts/equality_comparable.h:32:13: note: because '__t == __u' would be invalid: invalid operands to binary expression ('const __libcpp_remove_reference_t<Cracha>' (aka 'const Cracha') and 'const __libcpp_remove_reference_t<Cracha>' (aka 'const Cracha'))
   32 |       { __t == __u } -> __boolean_testable;
      |             ^
repetidos.cpp:7:58: error: invalid operands to binary expression ('Cracha' and 'Cracha')
    7 | template <typename T> bool repetido(T a, T b) { return a == b; }
      |                                                        ~ ^  ~
repetidos.cpp:12:5: note: in instantiation of function template specialization 'repetido<Cracha>' requested here
   12 |     repetido(Cracha{7}, Cracha{7});
      |     ^
2 errors generated.
```

```notes
7 = "Sem regra: o erro aparece dentro do corpo."
9 = "Com a regra: o erro é na chamada e nomeia o conceito."
```

## armadilha_nota.cpp

{{quiz:c3-trap-1}}

## incidente_compilacao.log

{{quiz:c3-incident-1}}

# constexpr e consteval

- Conta na compilação.
- `constexpr` pode, `consteval` deve.
- Tabelas prontas.

## ideia.md

```md
# constexpr e consteval
- Uma função `constexpr` pode rodar na compilação ou em execução, conforme o uso.
- Ela roda na compilação quando o resultado é exigido ali: numa variável `constexpr`, num tamanho de `std::array`, num `static_assert`.
- Uma função `consteval` só pode ser chamada com valores conhecidos na compilação.
- Uma tabela `constexpr` já vem pronta no binário, sem custo na partida.
- Veja o cppreference, "constexpr specifier".
```

## tabela_de_quadrados.cpp

```cpp
#include <array>
#include <cstddef>
#include <print>

static constexpr std::array<int, 5> quadrados() {
    std::array<int, 5> tabela{};
    for (std::size_t i = 0; i < tabela.size(); i++) {
        tabela[i] = static_cast<int>(i * i);
    }
    return tabela;
}

int main() {
    constexpr auto pronta = quadrados();
    static_assert(pronta[4] == 16);
    std::println("{}", pronta[3]);
    return 0;
}
```

```output
9
```

```notes
15 = "Conferido na compilação."
```

## incidente_partida.log

{{quiz:c4-incident-1}}

# Templates variádicos

- Qualquer número de argumentos.
- `...` é um pacote.
- Fold junta tudo.

## ideia.md

```md
# Templates variádicos
- `template <typename... Ts>` aceita zero ou mais tipos; o conjunto deles é um pacote.
- Uma expressão fold aplica um operador ao pacote inteiro: `(args + ...)`.
- `sizeof...(args)` diz quantos elementos o pacote tem.
- Um fold com o operador vírgula faz algo para cada argumento, na ordem.
```

## lista_de_presenca.cpp

```cpp
#include <print>

template <typename... Ts> void chamada(const Ts&... nomes) {
    std::println("{} presentes", sizeof...(nomes));
    (std::println("- {}", nomes), ...);
}

int main() {
    chamada("Lia", "Rui", 7);
    return 0;
}
```

```output
3 presentes
- Lia
- Rui
- 7
```

```notes
5 = "Um `println` por argumento, da esquerda para a direita."
```
