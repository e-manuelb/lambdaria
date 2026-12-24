+++
title = "Classes e RAII"
npc = "Mestre Caio Chaveiro"
hello = [
  "Esta casa tranca as próprias portas. Quem abre uma não precisa lembrar.",
  "Vamos ensinar um objeto a arrumar a própria bagunça.",
]
after = "Todas as portas fecharam na saída, e ninguém precisou pedir."

[techniques.cpp-release-in-the-destructor]
name = "Libere no destrutor"
desc = "Pegue no construtor e libere no destrutor, para que toda saída do escopo libere."

[techniques.cpp-delete-copies-of-owners]
name = "Apague as cópias de donos"
desc = "Uma classe dona de um recurso apaga o construtor de cópia e a atribuição de cópia, e é passada por referência."

[techniques.cpp-unique-ptr-with-deleter]
name = "`unique_ptr` com deleter"
desc = "Guarde um handle de C num `std::unique_ptr` e diga num tipo deleter qual função o fecha."

+++

# De C para C++

- A mesma máquina, ferramentas novas.
- `std::println` formata com `{}`.
- `std::string` é dona do texto.

## ideia.md

```md
# De C para C++
- Um programa C++ se compila com `clang++ -std=c++23 -stdlib=libc++`; ponteiros, inteiros e heap funcionam como em C.
- `std::println` vem de `<print>` e preenche cada `{}` com o próximo argumento, conferindo os tipos na compilação.
- `std::string` é dona dos caracteres: cresce, é copiada com `=` e libera a memória sozinha.
- `std::to_string` transforma um número em texto, e `+` junta strings.
- Veja o cppreference, "std::println".
```

## cracha.cpp

```cpp
#include <print>
#include <string>

int main() {
    std::string nome = "Ada";
    std::string cracha = nome + " #" + std::to_string(7);
    nome += " L.";
    std::println("{} tem {} caracteres", cracha, cracha.size());
    std::println("nome agora: {}", nome);
    return 0;
}
```

```output
Ada #7 tem 6 caracteres
nome agora: Ada L.
```

```notes
7 = "`cracha` guarda os próprios caracteres, então não muda aqui."
```

# Construtores e destrutores

- A classe junta dados e funções.
- O construtor roda no nascimento.
- O destrutor roda no fim.

## ideia.md

```md
# Construtores e destrutores
- Uma `class` guarda membros de dados e funções membro; o que vem depois de `private:` não se alcança de fora.
- O construtor tem o nome da classe e roda quando o objeto é criado; `~Nome()` é o destrutor.
- Um objeto local é destruído quando o escopo que o declarou termina, no `}` ou num `return`.
- Vários objetos de um mesmo escopo são destruídos na ordem contrária à da construção.
- Locais `static` são diferentes: vivem até o programa acabar.
```

## etapas.cpp

```cpp
#include <print>

class Etapa {
  public:
    Etapa(const char* rotulo) : rotulo_(rotulo) { std::println("abre {}", rotulo_); }
    ~Etapa() { std::println("fecha {}", rotulo_); }

  private:
    const char* rotulo_;
};

static void visitar(bool sair_cedo) {
    Etapa portao("portao");
    Etapa lampada("lampada");
    if (sair_cedo) {
        return;
    }
    std::println("dentro");
}

int main() {
    visitar(false);
    std::println("--");
    visitar(true);
    return 0;
}
```

```output
abre portao
abre lampada
dentro
fecha lampada
fecha portao
--
abre portao
abre lampada
fecha lampada
fecha portao
```

```notes
16 = "Sair aqui ainda roda os dois destrutores, `lampada` primeiro."
```

## incidente_desligamento.log

{{quiz:c2-incident-1}}

# RAII

- O objeto guarda o recurso.
- Destruí-lo libera.
- Uma cópia liberaria duas vezes.

## ideia.md

```md
# RAII
- RAII (resource acquisition is initialization): o construtor pega o recurso, o destrutor o devolve.
- Não há `goto cleanup`: a liberação roda em toda saída do escopo.
- Uma cópia simples de um objeto assim copia o handle, e dois destrutores liberariam a mesma coisa.
- `Arquivo(const Arquivo&) = delete;` e o mesmo para `operator=` transformam esse erro em erro de compilação.
- Para emprestar o objeto a uma função, passe uma referência, `Arquivo&`.
- Veja C++ Core Guidelines, `R.1`.
```

## arquivo.cpp

```cpp
#include <cstdio>
#include <print>

class Arquivo {
  public:
    Arquivo(const char* caminho) : handle_(std::fopen(caminho, "r")) {}
    ~Arquivo() {
        if (handle_ != nullptr) {
            std::fclose(handle_);
            std::println("fechado");
        }
    }
    Arquivo(const Arquivo&) = delete;
    Arquivo& operator=(const Arquivo&) = delete;

    bool aberto() const { return handle_ != nullptr; }
    bool ler_linha(char* destino, int n) { return std::fgets(destino, n, handle_) != nullptr; }

  private:
    std::FILE* handle_;
};

static bool preparar() {
    std::FILE* saida = std::fopen("notas.txt", "w");
    if (saida == nullptr) {
        return false;
    }
    bool gravado = std::fputs("oak\n", saida) != EOF;
    return std::fclose(saida) == 0 && gravado;
}

static bool mostrar() {
    Arquivo entrada("notas.txt");
    if (!entrada.aberto()) {
        return false;
    }
    char linha[16];
    if (!entrada.ler_linha(linha, sizeof linha)) {
        return false;
    }
    std::print("{}", linha);
    return true;
}

int main() {
    if (!preparar()) {
        return 1;
    }
    bool mostrado = mostrar();
    std::println("mostrado: {}", mostrado);
    return 0;
}
```

```output
oak
fechado
mostrado: true
```

```notes
33 = "Nenhum `fclose` à vista em `mostrar`: sair dela roda o destrutor."
```

## copiar_arquivo.cpp

```cpp
#include <cstdio>

class Arquivo {
  public:
    Arquivo(const char* caminho) : handle_(std::fopen(caminho, "r")) {}
    ~Arquivo() {
        if (handle_ != nullptr) {
            std::fclose(handle_);
        }
    }
    Arquivo(const Arquivo&) = delete;
    Arquivo& operator=(const Arquivo&) = delete;

  private:
    std::FILE* handle_;
};

int main() {
    Arquivo primeiro("notas.txt");
    Arquivo segundo = primeiro;
    return 0;
}
```

```output
copiar_arquivo.cpp:20:13: error: call to deleted constructor of 'Arquivo'
   20 |     Arquivo segundo = primeiro;
      |             ^         ~~~~~~~~
copiar_arquivo.cpp:11:5: note: 'Arquivo' has been explicitly marked deleted here
   11 |     Arquivo(const Arquivo&) = delete;
      |     ^
1 error generated.
```

```notes
20 = "O compilador recusa o segundo dono."
```

## incidente_pool.log

{{quiz:c3-incident-1}}

## armadilha_etiqueta.cpp

{{quiz:c3-trap-1}}

# `unique_ptr` para handles de C

- Um dono pronto.
- O deleter diz como fechar.
- Aí os membros não pedem destrutor.

## ideia.md

```md
# `unique_ptr` para handles de C
- `std::unique_ptr<T, Deleter>` é dono de um ponteiro e chama o deleter uma vez, ao ser destruído ou reatribuído.
- Um deleter é algo que se pode chamar com um `T*`: em geral um tipo com `operator()(T*)`, ou um tipo ponteiro para função como `decltype(&fn)`. Ele não é chamado para um ponteiro nulo.
- `reset()` chama o deleter na hora e deixa o dono vazio.
- `get()` empresta o ponteiro cru e mantém a posse; `release()` entrega a posse.
- Uma classe feita só de membros que se limpam sozinhos não precisa de destrutor: a "regra do zero".
- Um `unique_ptr` não pode ser copiado, então o compilador não gera cópia para uma classe com um membro `unique_ptr`.
- Veja o cppreference, "std::unique_ptr".
```

## diario_de_bordo.cpp

```cpp
#include <cstdio>
#include <memory>
#include <print>
#include <string>

struct FecharArquivo {
    void operator()(std::FILE* arquivo) const {
        std::println("fechando");
        std::fclose(arquivo);
    }
};

using ArquivoUnico = std::unique_ptr<std::FILE, FecharArquivo>;

struct Diario {
    std::string dono;
    ArquivoUnico arquivo;
};

int main() {
    Diario diario{"bia", ArquivoUnico(std::fopen("diario.txt", "w"))};
    if (!diario.arquivo) {
        return 1;
    }
    std::fputs("primeira linha\n", diario.arquivo.get());
    std::println("{} escreveu uma linha", diario.dono);
    return 0;
}
```

```output
bia escreveu uma linha
fechando
```

```notes
9 = "Um deleter não avisa se o `fclose` falhar: para dados que precisam ser salvos, feche e confira à mão."
25 = "`get()` empresta o handle para a função de C."
```

## incidente_envio.log

{{quiz:c4-incident-1}}

# explicit e listas de inicialização

- Construtor de um argumento converte.
- `explicit` proíbe isso.
- Os membros nascem em ordem.

## ideia.md

```md
# explicit e listas de inicialização
- Um construtor com um parâmetro também serve de conversão: um número pode virar seu tipo sem você ver.
- `explicit` só permite a forma escrita, como `Porta(8080)`.
- A lista depois de `:` constrói cada membro direto; membros `const` não podem receber atribuição no corpo do construtor, e referências não podem ser ligadas ali: o valor vem dessa lista ou de um inicializador na declaração.
- Os membros são construídos na ordem em que a classe os declara, seja qual for a ordem da lista.
- Veja C++ Core Guidelines, `C.46`.
```

## explicito.cpp

```cpp
#include <print>

class Porta {
  public:
    explicit Porta(int numero) : numero_(numero) {}
    int numero() const { return numero_; }

  private:
    const int numero_;
};

static void ouvir(Porta porta) { std::println("ouvindo na {}", porta.numero()); }

int main() {
    ouvir(8080);
    return 0;
}
```

```output
explicito.cpp:15:5: error: no matching function for call to 'ouvir'
   15 |     ouvir(8080);
      |     ^~~~~
explicito.cpp:12:13: note: candidate function not viable: no known conversion from 'int' to 'Porta' for 1st argument
   12 | static void ouvir(Porta porta) { std::println("ouvindo na {}", porta.numero()); }
      |             ^     ~~~~~~~~~~~
1 error generated.
```

```notes
15 = "Um `int` não vira uma `Porta` sem você pedir."
```
