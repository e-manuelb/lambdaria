+++
title = "Semântica de movimento"
npc = "Mestre Jonas Frete"
hello = [
  "Carrego coisas de um lado a outro há anos. O segredo é nunca carregar duas vezes.",
  "E quem entregou a caixa não pergunta o que tem dentro.",
]
after = "Agora você sabe quem leva o conteúdo, quando, e o que sobra para trás."

[techniques.cpp-return-by-value-and-trust-elision]
name = "Devolver por valor e confiar na elisão"
desc = "Retorne locais e temporários pelo nome ou pelo construtor, sem `std::move`."

[techniques.cpp-do-not-read-a-moved-from-object]
name = "Não ler o que foi movido"
desc = "Depois de mover um objeto, só o destrua ou atribua um valor novo."

[techniques.cpp-make-moves-noexcept]
name = "Movimentos `noexcept`"
desc = "Marque as operações de movimento como `noexcept`, para os contêineres moverem em vez de copiar."

+++

# Referências rvalue e movimento

- `T&&` liga a temporários.
- Mover leva os recursos.
- Copiar duplica.

## ideia.md

```md
# Referências rvalue e movimento
- Uma expressão lvalue tem um lugar que você ainda vai usar, como uma variável; um rvalue é um valor prestes a sumir, como um temporário.
- `T&&` é uma referência rvalue. O construtor `T(T&&)` e a atribuição `T& operator=(T&&)` podem tomar os recursos da origem em vez de duplicá-los.
- `std::string` e `std::vector` já têm movimento: trocam o dono do bloco de memória, sem copiar os elementos.
- Se a classe declara destrutor ou cópia própria, o compilador não gera o movimento, e um "mover" copia sem avisar.
- Veja C++ Core Guidelines, `C.66`.
- Compare com Rust: lá os movimentos são verificados, e o compilador recusa uma leitura posterior da variável movida.
```

## caixas.cpp

```cpp
#include <print>
#include <string>
#include <utility>

class Caixa {
  public:
    explicit Caixa(const std::string& rotulo) : rotulo_(rotulo) {}
    Caixa(const Caixa& outra) : rotulo_(outra.rotulo_) { std::println("copiou"); }
    Caixa(Caixa&& outra) noexcept : rotulo_(std::move(outra.rotulo_)) { std::println("moveu"); }
    const std::string& rotulo() const { return rotulo_; }

  private:
    std::string rotulo_;
};

int main() {
    Caixa primeira("livros");
    Caixa segunda = primeira;
    Caixa terceira = std::move(primeira);
    std::println("{} {}", segunda.rotulo(), terceira.rotulo());
    return 0;
}
```

```output
copiou
moveu
livros livros
```

```notes
19 = "`primeira` continua sendo usada depois: copia."
20 = "`std::move` permite escolher o construtor de movimento."
```

## incidente_quadros.log

{{quiz:c1-incident-1}}

# std::move é um cast

- `std::move` só converte.
- Quem move é o construtor.
- O movido ainda existe.

## ideia.md

```md
# std::move é um cast
- `std::move(x)` não move nada: converte `x` para rvalue, o que permite escolher o movimento.
- Quem de fato leva o conteúdo é o construtor ou a atribuição de movimento que recebe esse rvalue.
- Um objeto da biblioteca padrão que foi movido fica válido, mas com valor não especificado. Destrua-o ou dê um valor novo; não conte com o conteúdo.
- Um `const T` não pode ser movido: `std::move` dele acaba em cópia.
```

## conversao.cpp

```cpp
#include <print>
#include <string>
#include <utility>

int main() {
    std::string nome = "relatorio.pdf";
    std::string&& apelido = std::move(nome);
    std::println("depois do cast: {}", nome);

    std::string levado = std::move(apelido);
    nome = "proximo.pdf";
    std::println("{} {}", levado, nome);
    return 0;
}
```

```output
depois do cast: relatorio.pdf
relatorio.pdf proximo.pdf
```

```notes
7 = "Só o tipo da expressão muda: nada foi movido."
10 = "Agora um construtor de movimento roda e leva o conteúdo."
```

# Uso depois do movimento

- Compila e roda.
- O valor não é garantido.
- `clang-tidy` aponta.

## ideia.md

```md
# Uso depois do movimento
- Ler um objeto depois de movê-lo compila sem avisos do compilador, mas o que se lê não é garantido pela linguagem.
- O erro mais comum: mover para um contêiner ou para outra função e continuar usando a variável.
- O `clang-tidy`, com a verificação `bugprone-use-after-move`, encontra o uso sem executar o programa.
- Atribuir um valor novo torna a variável utilizável outra vez.
```

## fila.cpp

```cpp
#include <print>
#include <string>
#include <utility>
#include <vector>

int main() {
    std::vector<std::string> fila;
    std::string recado = "portao 4 mudou para o portao 9";
    fila.push_back(std::move(recado));
    std::println("{} caracteres enfileirados", recado.size());
    return 0;
}
```

```output
1 warning generated.
fila.cpp:10:48: warning: 'recado' used after it was moved [bugprone-use-after-move]
   10 |     std::println("{} caracteres enfileirados", recado.size());
      |                                                ^
fila.cpp:9:10: note: move occurred here
    9 |     fila.push_back(std::move(recado));
      |          ^
```

## incidente_token.log

{{quiz:c3-incident-1}}

# Elisão e noexcept

- Retorne por valor.
- Não use `std::move` no retorno.
- Movimento `noexcept`.

## ideia.md

```md
# Elisão e noexcept
- `return T(...);` constrói o resultado direto no destino: não há cópia nem movimento. Para uma variável local devolvida pelo nome, o compilador pode eliminar o movimento; se não eliminar, move.
- `return std::move(local);` impede essa elisão e não traz ganho.
- Ao crescer, um `std::vector` leva os elementos para um bloco novo. Ele só os move se o construtor de movimento for `noexcept` (ou se não houver cópia); do contrário, copia, para poder desfazer se algo lançar.
- Marque como `noexcept` as operações de movimento que não lançam.
```

## elisao.cpp

```cpp
#include <print>
#include <string>

struct Bilhete {
    std::string destino;
    Bilhete(const std::string& d) : destino(d) { std::println("construiu"); }
    Bilhete(const Bilhete& outro) : destino(outro.destino) { std::println("copiou"); }
    Bilhete(Bilhete&& outro) noexcept : destino(outro.destino) { std::println("moveu"); }
};

static Bilhete emitir() { return Bilhete("porto"); }

int main() {
    Bilhete bilhete = emitir();
    std::println("{}", bilhete.destino);
    return 0;
}
```

```output
construiu
porto
```

```notes
11 = "O objeto é construído direto na variável de quem chamou."
```

## crescimento.cpp

```cpp
#include <print>
#include <vector>

struct Comum {
    static inline int copias = 0;
    Comum() = default;
    Comum(const Comum&) { copias++; }
    Comum(Comum&&) {}
};

struct Firme {
    static inline int copias = 0;
    Firme() = default;
    Firme(const Firme&) { copias++; }
    Firme(Firme&&) noexcept {}
};

int main() {
    std::vector<Comum> comuns;
    std::vector<Firme> firmes;
    comuns.reserve(2);
    firmes.reserve(2);
    for (int i = 0; i < 3; i++) {
        comuns.emplace_back();
        firmes.emplace_back();
    }
    std::println("comum: {} copias", Comum::copias);
    std::println("firme: {} copias", Firme::copias);
    return 0;
}
```

```output
comum: 2 copias
firme: 0 copias
```

```notes
8 = "Sem `noexcept`: o vetor prefere copiar ao realocar."
```

## armadilha_rotulos.cpp

{{quiz:c4-trap-1}}

## incidente_telemetria.log

{{quiz:c4-incident-1}}

# Repasse com std::forward

- `T&&` de template repassa.
- `std::forward` preserva.
- Use uma vez só.

## ideia.md

```md
# Repasse com std::forward
- Num template, um parâmetro `T&&` com `T` deduzido é uma referência de repasse: aceita lvalues e rvalues.
- Dentro da função, o parâmetro tem nome, então é um lvalue.
- `std::forward<T>(valor)` o devolve como rvalue só se quem chamou passou um rvalue.
- Use `std::move` quando você sabe que terminou com o objeto; `std::forward` quando quem decide é quem chamou.
```

## repasse.cpp

```cpp
#include <print>
#include <string>
#include <utility>

static void guardar(const std::string&) { std::println("entrou copiando"); }
static void guardar(std::string&&) { std::println("entrou movendo"); }

template <typename T> static void repassar(T&& valor) { guardar(std::forward<T>(valor)); }

int main() {
    std::string titulo = "mapa";
    repassar(titulo);
    repassar(std::string("carta"));
    return 0;
}
```

```output
entrou copiando
entrou movendo
```

```notes
8 = "`std::forward` devolve a categoria que o argumento tinha."
```
