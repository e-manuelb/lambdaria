+++
title = "Exceções e segurança"
npc = "Mestra Lia Rede"
hello = [
  "Algumas falhas saltam. É bom saber onde elas caem.",
  "Na queda, tudo o que é seu ainda precisa ser guardado.",
]
after = "Você caiu, e o chão ficou limpo. Assim é um pouso seguro."

[techniques.cpp-catch-by-const-reference]
name = "Capture por referência `const`"
desc = "Escreva os tratadores como `catch (const T&)`, para o tratador ver o próprio objeto que foi lançado."

[techniques.cpp-destructors-never-throw]
name = "Destrutores nunca lançam"
desc = "Trate dentro do destrutor o que puder falhar ali; ofereça um membro como `close()` a quem quiser saber."

[techniques.cpp-build-then-swap]
name = "Monte à parte e troque"
desc = "Faça em dados novos cada passo que pode lançar, e altere o objeto só com passos que não lançam."

+++

# Lançar e capturar

- `throw` salta para um tratador.
- Um `catch` compatível recebe.
- As locais são destruídas no caminho.

## ideia.md

```md
# Lançar e capturar
- `throw` lança um objeto, em geral de um dos tipos de exceção padrão, como `std::invalid_argument`.
- `try { ... } catch (const T& nome) { ... }` trata o que for lançado dentro do bloco, direto ou nas funções chamadas.
- No caminho até o tratador a pilha se desenrola: cada local dos escopos abandonados é destruída.
- O resto do bloco `try` é pulado, e depois do tratador o programa segue abaixo dele.
- `throw;` dentro de um tratador repassa a mesma exceção a um tratador de fora.
- Se não houver tratador, `std::terminate` encerra o programa, e os destrutores podem não rodar.
```

## desenrolar.cpp

```cpp
#include <print>
#include <stdexcept>

struct Lampada {
    const char* nome;
    ~Lampada() { std::println("apaga: {}", nome); }
};

static int dividir(int total, int pessoas) {
    Lampada sala{"sala"};
    if (pessoas == 0) {
        throw std::invalid_argument("ninguém para dividir");
    }
    return total / pessoas;
}

int main() {
    try {
        Lampada porta{"porta"};
        std::println("{}", dividir(10, 2));
        std::println("{}", dividir(10, 0));
        std::println("não chega aqui");
    } catch (const std::invalid_argument& erro) {
        std::println("capturado: {}", erro.what());
    }
    std::println("segue rodando");
    return 0;
}
```

```output
apaga: sala
5
apaga: sala
apaga: porta
capturado: ninguém para dividir
segue rodando
```

```notes
23 = "A esta altura as duas lâmpadas já se apagaram."
```

# A família de exceções

- `std::exception` é a base.
- `what()` dá a mensagem.
- Os tratadores são testados em ordem.

## ideia.md

```md
# A família de exceções
- Os tipos padrão derivam de `std::exception`, e `what()` devolve a mensagem.
- `<stdexcept>` tem `std::runtime_error`, com `std::overflow_error` abaixo dele, e `std::logic_error`, com `std::invalid_argument` e `std::out_of_range` abaixo dele.
- O seu tipo deriva de um deles e entrega a mensagem ao construtor da base.
- Os tratadores são testados na ordem escrita, e o primeiro que servir vence.
- Um tratador de um tipo base também serve para todo tipo derivado dele.
- Veja C++ Core Guidelines, `E.15`.
```

## estoque.cpp

```cpp
#include <print>
#include <stdexcept>

class SemEstoque : public std::runtime_error {
  public:
    explicit SemEstoque(int faltam) : std::runtime_error("sem estoque"), faltam_(faltam) {}
    int faltam() const { return faltam_; }

  private:
    int faltam_;
};

static void pedir(int quantos) {
    try {
        if (quantos <= 0) {
            throw std::invalid_argument("quantidade inválida");
        }
        if (quantos > 3) {
            throw SemEstoque(quantos - 3);
        }
        std::println("enviados {}", quantos);
    } catch (const SemEstoque& erro) {
        std::println("{}: faltam {}", erro.what(), erro.faltam());
    } catch (const std::exception& erro) {
        std::println("recusado: {}", erro.what());
    }
}

int main() {
    pedir(2);
    pedir(5);
    pedir(0);
    return 0;
}
```

```output
enviados 2
sem estoque: faltam 2
recusado: quantidade inválida
```

```notes
22 = "O tratador específico vem primeiro."
```

## armadilha_bilhete.cpp

{{quiz:c2-trap-1}}

## incidente_pagamentos.log

{{quiz:c2-incident-1}}

# noexcept

- `noexcept` é uma promessa.
- Quebrá-la encerra o programa.
- Destrutores a fazem por padrão.

## ideia.md

```md
# noexcept
- `noexcept` depois da lista de parâmetros promete que nenhuma exceção sai da função.
- Se alguma tentar sair, `std::terminate` é chamado: um `catch` mais de fora nunca é alcançado.
- A expressão `noexcept(f())` é `true` quando a declaração faz essa promessa; ela não roda `f` nem lê o corpo.
- Um destrutor é `noexcept`, a menos que seja declarado de outro jeito.
- `catch (...)` serve para qualquer exceção.
```

## promessa.cpp

```cpp
#include <cstdio>
#include <cstdlib>
#include <exception>
#include <print>
#include <stdexcept>

static void escrever() { throw std::runtime_error("disco sumiu"); }
static void salvar() noexcept { escrever(); }

static void ultimas_palavras() {
    std::println("terminate chamado");
    std::fflush(stdout);
    std::_Exit(0);
}

int main() {
    std::set_terminate(ultimas_palavras);
    try {
        salvar();
    } catch (const std::exception&) {
        std::println("capturado");
    }
    return 0;
}
```

```output
terminate chamado
```

```notes
19 = "O tratador está ali, e nunca recebe a exceção."
```

## incidente_relatorio.log

{{quiz:c3-incident-1}}

# Segurança de exceções

- Básica: nada vaza.
- Forte: tudo ou nada.
- Sem lançar: não falha.

## ideia.md

```md
# Segurança de exceções
- A garantia básica: depois de uma falha nada vaza e o objeto segue utilizável, mas pode ter mudado.
- A garantia forte: a operação acontece por inteiro ou deixa tudo como estava.
- A garantia de não lançar: a operação nunca lança, como o `swap` de dois vetores com o alocador padrão.
- Um caminho para a garantia forte: monte o estado novo numa local e faça o `swap` como último passo.
- Veja C++ Core Guidelines, `E.12`.
```

## lista_nomes.cpp

```cpp
#include <print>
#include <stdexcept>
#include <string>
#include <vector>

class Turma {
  public:
    void incluir(const std::vector<std::string>& outros) {
        std::vector<std::string> proxima = nomes_;
        for (const std::string& nome : outros) {
            if (nome.empty()) {
                throw std::invalid_argument("nome vazio");
            }
            proxima.push_back(nome);
        }
        nomes_.swap(proxima);
    }
    std::size_t tamanho() const { return nomes_.size(); }

  private:
    std::vector<std::string> nomes_;
};

int main() {
    Turma turma;
    turma.incluir({"ana", "bia"});
    try {
        turma.incluir({"caio", ""});
    } catch (const std::invalid_argument& erro) {
        std::println("recusado: {}", erro.what());
    }
    std::println("{} nomes", turma.tamanho());
    return 0;
}
```

```output
recusado: nome vazio
2 nomes
```

```notes
16 = "Só se chega aqui quando todos os nomes foram aceitos."
```

## incidente_troca.log

{{quiz:c4-incident-1}}

# Sem exceções

- Alguns projetos as desligam.
- `throw` deixa de compilar.
- A falha vira valor de retorno.

## ideia.md

```md
# Sem exceções
- `-fno-exceptions` desliga as exceções; `throw`, `try` e `catch` no seu código passam a ser erro de compilação.
- Alguns projetos compilam assim, por tamanho ou por regra, e avisam cada falha por valores de retorno.
- As ferramentas usuais no Linux desenrolam a pilha com tabelas: um `try` em que nada é lançado quase não custa tempo de execução, as tabelas aumentam o binário, e um `throw` de verdade é muito mais lento que um `return`.
- Um construtor não devolve valor, então esse código costuma usar uma função fábrica que devolve sucesso ou falha.
- Exceções são para falhas raras; uma falha que faz parte do trabalho normal cabe num valor de retorno, assunto do próximo mestre.
```

## sem_lancar.cpp

```cpp
#include <stdexcept>

static int metade(int valor) {
    if (valor % 2 != 0) {
        throw std::invalid_argument("ímpar");
    }
    return valor / 2;
}

int main() { return metade(4) == 2 ? 0 : 1; }
```

```output
sem_lancar.cpp:5:9: error: cannot use 'throw' with exceptions disabled
    5 |         throw std::invalid_argument("ímpar");
      |         ^
1 error generated.
```
