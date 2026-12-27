+++
title = "Ponteiros inteligentes"
npc = "Mestra Irene Posse"
hello = [
  "Toda coisa aqui tem dono. Às vezes um, às vezes vários. Nunca nenhum.",
  "Antes de guardar um endereço, pergunte quem vai apagar a luz.",
]
after = "Agora você lê uma assinatura e sabe quem é dono e quem só está de passagem."

[techniques.cpp-unique-ownership-by-default]
name = "`unique_ptr` por padrão"
desc = "Comece com um dono só; use `shared_ptr` apenas quando a posse for de fato compartilhada."

[techniques.cpp-weak-ptr-for-back-links]
name = "`weak_ptr` no caminho de volta"
desc = "Em vínculos de ida e volta, deixe o retorno como `weak_ptr`, para não fechar um ciclo."

[techniques.cpp-raw-pointers-never-own]
name = "Ponteiro cru nunca é dono"
desc = "Use ponteiros crus e referências só para observar, e nunca chame `delete` neles."

+++

# Posse única

- Um dono só.
- `make_unique` cria.
- Mover passa a posse.

## ideia.md

```md
# Posse única
- `std::unique_ptr<T>` é o dono único de um objeto: quando o ponteiro é destruído, o objeto também é.
- `std::make_unique<T>(...)` cria o objeto sem `new` solto.
- Ele não pode ser copiado; a posse passa com `std::move`, e a origem fica vazia. `release()` abre mão da posse sem destruir e devolve o ponteiro.
- A assinatura diz a intenção: `unique_ptr<T>` por valor recebe a posse; `T&` ou `T*` só usa.
- Veja C++ Core Guidelines, `R.20` e `R.32`.
- Compare com Rust: `Box`, `Rc` e `Weak` têm papéis parecidos.
```

## ingresso.cpp

```cpp
#include <memory>
#include <print>
#include <string>
#include <utility>

struct Ingresso {
    std::string lugar;
};

static void carimbar(const Ingresso& ingresso) { std::println("conferido {}", ingresso.lugar); }
static void resgatar(std::unique_ptr<Ingresso> ingresso) {
    std::println("resgatado {}", ingresso->lugar);
}

int main() {
    auto ingresso = std::make_unique<Ingresso>("A7");
    carimbar(*ingresso);
    resgatar(std::move(ingresso));
    std::println("ainda comigo: {}", ingresso != nullptr);
    return 0;
}
```

```output
conferido A7
resgatado A7
ainda comigo: false
```

```notes
11 = "Só olha o ingresso: não recebe a posse."
12 = "Receber `unique_ptr` por valor é tomar a posse."
```

# Posse compartilhada

- Vários donos.
- Contagem de referências.
- O último libera.

## ideia.md

```md
# Posse compartilhada
- `std::shared_ptr<T>` permite vários donos do mesmo objeto.
- Os donos dividem um bloco de controle com a contagem; `use_count` mostra quantos são.
- Copiar soma um dono; destruir ou `reset` subtrai. Quando chega a zero, o objeto é destruído.
- `std::make_shared<T>(...)` costuma alocar objeto e bloco de controle de uma vez.
- Crie o segundo dono copiando um `shared_ptr`, nunca a partir do ponteiro cru.
```

## faixa.cpp

```cpp
#include <memory>
#include <print>
#include <string>

struct Faixa {
    std::string nome;
    ~Faixa() { std::println("liberou {}", nome); }
};

int main() {
    {
        auto primeira = std::make_shared<Faixa>("mare");
        std::println("{}", primeira.use_count());
        {
            std::shared_ptr<Faixa> segunda = primeira;
            std::println("{}", primeira.use_count());
        }
        std::println("{}", primeira.use_count());
    }
    std::println("fim");
    return 0;
}
```

```output
1
2
1
liberou mare
fim
```

```notes
16 = "Copiar um `shared_ptr` soma um dono; o objeto continua um só."
```

## incidente_sessoes.log

{{quiz:c2-incident-1}}

# Ciclos e weak_ptr

- Ciclo não é liberado.
- `weak_ptr` não conta.
- `lock` para usar.

## ideia.md

```md
# Ciclos e weak_ptr
- Se dois objetos se seguram com `shared_ptr`, a contagem de nenhum chega a zero: a memória vaza.
- O LeakSanitizer, ligado junto com o AddressSanitizer no Linux, relata o vazamento na saída do programa.
- `std::weak_ptr<T>` observa sem ser dono: não aumenta a contagem.
- Para usar o objeto, `lock()` devolve um `shared_ptr`, vazio se o objeto já morreu.
- Escolha um lado do vínculo para ser dono; o caminho de volta é `weak_ptr`.
```

## equipe.cpp

```cpp
#include <memory>
#include <print>
#include <string>

struct Equipe;

struct Jogadora {
    std::string nome;
    std::shared_ptr<Equipe> equipe;
};

struct Equipe {
    std::shared_ptr<Jogadora> capita;
};

int main() {
    auto lia = std::make_shared<Jogadora>("lia");
    auto azul = std::make_shared<Equipe>();
    azul->capita = lia;
    lia->equipe = azul;
    std::println("{} {}", lia.use_count(), azul.use_count());
    return 0;
}
```

```output
2 2

=================================================================
==N==ERROR: LeakSanitizer: detected memory leaks

Indirect leak of 64 byte(s) in 1 object(s) allocated from:
    ...
    #7 0x0 in std::__1::shared_ptr<Jogadora> std::__1::make_shared[abi:nqe230108]<Jogadora, char const (&) [4], 0>(char const (&) [4]) $LLVM/bin/../include/c++/v1/__memory/shared_ptr.h:668:10
    #8 0x0 in main equipe.cpp:17:16
    ...

Indirect leak of 40 byte(s) in 1 object(s) allocated from:
    ...
    #7 0x0 in std::__1::shared_ptr<Equipe> std::__1::make_shared[abi:nqe230108]<Equipe, 0>() $LLVM/bin/../include/c++/v1/__memory/shared_ptr.h:668:10
    #8 0x0 in main equipe.cpp:18:17
    ...

SUMMARY: AddressSanitizer: 104 byte(s) leaked in 2 allocation(s).
```

```notes
20 = "Aqui o ciclo se fecha: cada um segura o outro."
```

## observador.cpp

```cpp
#include <memory>
#include <print>
#include <string>

struct Sensor {
    std::string nome;
};

int main() {
    std::weak_ptr<Sensor> vigia;
    {
        auto sensor = std::make_shared<Sensor>("porta");
        vigia = sensor;
        if (std::shared_ptr<Sensor> vivo = vigia.lock()) {
            std::println("{} donos {}", vivo->nome, vivo.use_count());
        }
    }
    std::println("sumiu: {}", vigia.expired());
    return 0;
}
```

```output
porta donos 2
sumiu: true
```

```notes
15 = "`lock` devolve um `shared_ptr`, vazio se o objeto já morreu."
```

## incidente_sala.log

{{quiz:c3-incident-1}}

## armadilha_central.cpp

{{quiz:c3-trap-1}}

# Ponteiro cru não é dono

- Cru só observa.
- Não use `delete` nele.
- O dono precisa viver.

## ideia.md

```md
# Ponteiro cru não é dono
- Um ponteiro cru ou uma referência serve para usar um objeto sem possuí-lo.
- Quem recebe um ponteiro cru não chama `delete`: isso é trabalho do dono.
- `get()` empresta o endereço de um `unique_ptr` ou `shared_ptr` sem mudar a posse.
- O ponteiro emprestado só vale enquanto o dono mantém o objeto vivo.
- Veja C++ Core Guidelines, `R.3`.
```

## acervo.cpp

```cpp
#include <memory>
#include <print>
#include <string>
#include <vector>

struct Livro {
    std::string titulo;
    bool emprestado = false;
};

static Livro* achar(const std::vector<std::unique_ptr<Livro>>& acervo, const std::string& titulo) {
    for (const auto& livro : acervo) {
        if (livro->titulo == titulo) {
            return livro.get();
        }
    }
    return nullptr;
}

int main() {
    std::vector<std::unique_ptr<Livro>> acervo;
    acervo.push_back(std::make_unique<Livro>("atlas"));
    if (Livro* livro = achar(acervo, "atlas")) {
        livro->emprestado = true;
    }
    std::println("{} {}", acervo[0]->titulo, acervo[0]->emprestado);
    return 0;
}
```

```output
atlas true
```

```notes
15 = "`get` empresta o endereço: o vetor continua o único dono."
```

## incidente_tela.log

{{quiz:c4-incident-1}}

# shared_from_this e custo

- Peça um dono a si mesmo.
- Só se já houver dono.
- Compartilhar custa.

## ideia.md

```md
# shared_from_this e custo
- Uma classe que herda de `std::enable_shared_from_this<T>` pode obter um `shared_ptr` de si mesma com `shared_from_this()`.
- O objeto precisa já pertencer a um `shared_ptr`; senão a chamada lança `std::bad_weak_ptr`.
- `std::shared_ptr<T>(this)` criaria um segundo bloco de controle e liberaria o objeto duas vezes.
- `shared_ptr` custa mais que `unique_ptr`: há o bloco de controle, e a contagem é atualizada de forma atômica a cada cópia.
```

## cronometro.cpp

```cpp
#include <memory>
#include <print>

struct Cronometro : std::enable_shared_from_this<Cronometro> {
    std::shared_ptr<Cronometro> eu() { return shared_from_this(); }
};

int main() {
    auto cronometro = std::make_shared<Cronometro>();
    auto outro = cronometro->eu();
    std::println("{} {}", cronometro.use_count(), cronometro == outro);
    return 0;
}
```

```output
2 true
```

```notes
5 = "Devolve um dono que compartilha o mesmo bloco de controle."
```
