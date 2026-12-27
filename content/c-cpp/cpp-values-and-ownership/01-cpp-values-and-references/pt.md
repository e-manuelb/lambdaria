+++
title = "Valores e referências"
npc = "Mestra Clara Carbono"
hello = [
  "Aqui cada coisa tem o original. E, se você não cuidar, uma porção de cópias.",
  "Antes de mexer, saiba em qual delas está a sua mão.",
]
after = "Agora você sabe quando há um objeto só e quando há dois. Isso já evita metade das surpresas."

[techniques.cpp-const-reference-for-large-inputs]
name = "`const&` para entradas grandes"
desc = "Receba por `const&` o que é grande e só será lido, para não copiar a cada chamada."

[techniques.cpp-delete-copies-that-must-not-exist]
name = "Proibir a cópia que não deve existir"
desc = "Declare `= delete` o construtor de cópia e a atribuição de um tipo do qual só pode existir um."

[techniques.cpp-pass-polymorphic-by-reference]
name = "Polimórficos por referência"
desc = "Passe e guarde objetos polimórficos por referência ou ponteiro, para não fatiá-los."

+++

# Valores e referências

- Atribuir copia o valor.
- `T&` é outro nome.
- `const T&` só lê.

## ideia.md

```md
# Valores e referências
- Iniciar ou atribuir um objeto a partir de outro copia o valor: ficam dois objetos independentes, inclusive `std::string` e `std::vector`.
- `T& r = x;` faz de `r` outro nome de `x`. A referência nasce ligada a um objeto e não passa a apontar para outro.
- Um parâmetro `const T&` lê o objeto de quem chamou sem copiar e não pode alterá-lo.
- Passe valores pequenos, como `int` e `double`, por valor; o que é grande e só será lido, por `const&`.
- Veja C++ Core Guidelines, `F.16`.
- Compare com Rust: lá, atribuir uma `String` a move, e a cópia é escrita como `clone()`.
```

## copias.cpp

```cpp
#include <print>
#include <vector>

static void somar_bonus(std::vector<int>& notas) {
    for (int& nota : notas) {
        nota += 5;
    }
}

static int total(const std::vector<int>& notas) {
    int soma = 0;
    for (int nota : notas) {
        soma += nota;
    }
    return soma;
}

int main() {
    std::vector<int> primeira{10, 20};
    std::vector<int> segunda = primeira;
    somar_bonus(segunda);
    std::println("primeira {} segunda {}", total(primeira), total(segunda));
    return 0;
}
```

```output
primeira 30 segunda 40
```

```notes
20 = "`segunda` é outro vetor, com elementos próprios."
```

## armadilha_precos.cpp

{{quiz:c1-trap-1}}

## incidente_envio.log

{{quiz:c1-incident-1}}

# Referência ou ponteiro

- Referência sempre tem alvo.
- Ponteiro pode ser `nullptr`.
- Use-o para "talvez nenhum".

## ideia.md

```md
# Referência ou ponteiro
- Uma referência sempre se refere a um objeto; um ponteiro pode ser `nullptr` e pode passar a apontar para outro.
- Atribuir a uma referência copia o valor para o objeto a que ela está ligada.
- Para "talvez não exista", devolva ou receba um ponteiro e confira antes de usar.
- Quando o objeto precisa existir, prefira a referência: não há caso vazio para tratar.
- Um ponteiro obtido com `&` não é dono do objeto e não o libera.
```

## mesas.cpp

```cpp
#include <print>
#include <string>
#include <vector>

struct Convidado {
    std::string nome;
    int mesa;
};

static Convidado* procurar(std::vector<Convidado>& lista, const std::string& nome) {
    for (Convidado& convidado : lista) {
        if (convidado.nome == nome) {
            return &convidado;
        }
    }
    return nullptr;
}

int main() {
    std::vector<Convidado> lista{{"rui", 2}, {"ana", 5}};
    if (Convidado* achado = procurar(lista, "ana")) {
        achado->mesa = 7;
    }
    std::println("{}", lista[1].mesa);
    std::println("{}", procurar(lista, "leo") == nullptr);
    return 0;
}
```

```output
7
true
```

```notes
21 = "Um ponteiro pode voltar vazio; o `if` confere antes de usar."
```

# Cópia e regra dos três

- Construtor de cópia cria.
- Atribuição substitui.
- `= delete` proíbe.

## ideia.md

```md
# Cópia e regra dos três
- O construtor de cópia, `T(const T&)`, cria um objeto a partir de outro; a atribuição, `T& operator=(const T&)`, troca o valor de um que já existe.
- Se você não escrever, o compilador copia membro a membro.
- Regra dos três: se a classe precisa de destrutor, construtor de cópia ou atribuição próprios, quase sempre precisa dos três. Com as operações de mover, do próximo mestre, são cinco.
- Declarar um destrutor ou uma cópia também impede o compilador de gerar o mover.
- `= default` pede a versão gerada; `= delete` proíbe o uso, mesmo de um tipo sem recurso algum.
- Veja C++ Core Guidelines, `C.21`.
```

## lista_musicas.cpp

```cpp
#include <print>
#include <string>

class Selecao {
  public:
    explicit Selecao(const std::string& titulo) : titulo_(titulo) {}
    Selecao(const Selecao& outra) : titulo_(outra.titulo_ + " (copia)") {
        std::println("construtor de copia");
    }
    Selecao& operator=(const Selecao& outra) {
        std::println("atribuicao por copia");
        titulo_ = outra.titulo_;
        return *this;
    }
    const std::string& titulo() const { return titulo_; }

  private:
    std::string titulo_;
};

int main() {
    Selecao estrada("estrada");
    Selecao noite = estrada;
    Selecao treino("treino");
    treino = estrada;
    std::println("{} / {}", noite.titulo(), treino.titulo());
    return 0;
}
```

```output
construtor de copia
atribuicao por copia
estrada (copia) / estrada
```

```notes
23 = "Objeto novo: roda o construtor de cópia."
25 = "`treino` já existe: roda a atribuição."
```

## placar.cpp

```cpp
#include <print>

class Placar {
  public:
    Placar() = default;
    Placar(const Placar&) = delete;
    Placar& operator=(const Placar&) = delete;

    void marcar() { gols_++; }
    int gols() const { return gols_; }

  private:
    int gols_ = 0;
};

static void anunciar(Placar placar) { std::println("{} gols", placar.gols()); }

int main() {
    Placar final;
    final.marcar();
    anunciar(final);
    return 0;
}
```

```output
placar.cpp:21:14: error: call to deleted constructor of 'Placar'
   21 |     anunciar(final);
      |              ^~~~~
placar.cpp:6:5: note: 'Placar' has been explicitly marked deleted here
    6 |     Placar(const Placar&) = delete;
      |     ^
placar.cpp:16:29: note: passing argument to parameter 'placar' here
   16 | static void anunciar(Placar placar) { std::println("{} gols", placar.gols()); }
      |                             ^
1 error generated.
```

```notes
5 = "`= default` pede a versão que o compilador escreveria."
21 = "Passar por valor pediria uma cópia."
```

## incidente_notas.log

{{quiz:c3-incident-1}}

# Fatiamento de objetos

- `virtual` escolhe em execução.
- Base por valor corta.
- Passe por referência.

## ideia.md

```md
# Fatiamento de objetos
- Uma função `virtual` chamada por uma referência ou um ponteiro da base executa a versão do tipo real do objeto.
- Iniciar ou passar um objeto da base a partir de um derivado copia só a parte base. É o fatiamento (object slicing).
- Um `std::vector<Base>` guarda objetos da base, então também fatia.
- Passe tipos polimórficos por referência ou ponteiro, e dê à base um destrutor `virtual`.
```

## veiculos.cpp

```cpp
#include <print>

class Veiculo {
  public:
    virtual ~Veiculo() = default;
    virtual const char* tipo() const { return "veiculo"; }
};

class Bicicleta : public Veiculo {
  public:
    const char* tipo() const override { return "bicicleta"; }
};

static void por_valor(Veiculo veiculo) { std::println("por valor: {}", veiculo.tipo()); }
static void por_referencia(const Veiculo& veiculo) {
    std::println("por referencia: {}", veiculo.tipo());
}

int main() {
    Bicicleta bike;
    por_valor(bike);
    por_referencia(bike);
    return 0;
}
```

```output
por valor: veiculo
por referencia: bicicleta
```

```notes
14 = "O parâmetro é um veículo comum, feito só da parte base."
```

## incidente_frete.log

{{quiz:c4-incident-1}}

# const e mutable

- Marque quem só lê.
- `const&` só chama `const`.
- `mutable` é exceção.

## ideia.md

```md
# const e mutable
- Uma função membro marcada `const` depois dos parâmetros promete não alterar os membros.
- Por uma `const T&`, só essas funções podem ser chamadas.
- Um membro `mutable` pode mudar mesmo dentro de uma função `const`: serve para contabilidade interna, como um contador ou um cache.
- Marque como `const` toda função membro que só lê.
```

## medidor.cpp

```cpp
#include <print>

class Medidor {
  public:
    void somar(int valor) { total_ += valor; }
    int total() const {
        leituras_++;
        return total_;
    }
    int leituras() const { return leituras_; }

  private:
    int total_ = 0;
    mutable int leituras_ = 0;
};

int main() {
    Medidor medidor;
    medidor.somar(4);
    const Medidor& visor = medidor;
    std::println("{} {}", visor.total(), visor.total());
    std::println("{} leituras", visor.leituras());
    return 0;
}
```

```output
4 4
2 leituras
```

```notes
14 = "Muda dentro de função `const` porque é `mutable`."
```
