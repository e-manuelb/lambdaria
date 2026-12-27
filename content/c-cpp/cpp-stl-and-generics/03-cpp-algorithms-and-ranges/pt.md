+++
title = "Algoritmos e ranges"
npc = "Mestra Sara Peneira"
hello = [
  "Não escreva o laço que a biblioteca já escreveu. Diga o que quer, e a peneira faz o resto.",
  "Só cuidado: uma regra de ordem torta entorta tudo o que passa por ela.",
]
after = "Agora seus laços têm nome, e suas ordens fazem sentido."

[techniques.cpp-range-algorithm-instead-of-raw-loop]
name = "Algoritmo no lugar do laço"
desc = "Use o algoritmo da biblioteca que já diz o que você quer fazer."

[techniques.cpp-comparator-must-be-strict-weak-order]
name = "Comparador em ordem estrita fraca"
desc = "Um comparador deve responder `false` para um elemento contra ele mesmo e ser coerente."

[techniques.cpp-materialize-a-view-read-twice]
name = "Materialize o que vai reler"
desc = "Se um resultado caro será lido mais de uma vez, guarde-o em um contêiner."

+++

# Os algoritmos clássicos

- Pares de iteradores.
- Um nome para cada intenção.
- Predicados são lambdas.

## ideia.md

```md
# Os algoritmos clássicos
- `<algorithm>` traz funções que recebem um intervalo como par de iteradores: `first` e `last`, com `last` de fora.
- `std::sort` ordena, `std::find_if` acha o primeiro que passa no predicado, `std::count_if` conta os que passam.
- `std::find_if` devolve `last` quando nada passa: confira antes de ler.
- `std::max_element` e `std::min_element` devolvem um iterador para o maior e para o menor.
- `rbegin()` e `rend()` dão iteradores que percorrem o contêiner de trás para frente.
- `std::accumulate` está em `<numeric>`, e o tipo do valor inicial é o tipo da conta.
- Veja o cppreference, "Algorithms library".
```

## encomendas.cpp

```cpp
#include <algorithm>
#include <numeric>
#include <print>
#include <vector>

int main() {
    std::vector<int> pesos{12, 3, 25, 8};
    std::sort(pesos.begin(), pesos.end());
    auto grande = std::find_if(pesos.begin(), pesos.end(), [](int p) { return p > 10; });
    if (grande != pesos.end()) {
        std::println("{}", *grande);
    }
    auto quantos = std::count_if(pesos.begin(), pesos.end(), [](int p) { return p % 2 == 0; });
    std::println("{}", quantos);
    std::println("{}", std::accumulate(pesos.begin(), pesos.end(), 0));
    return 0;
}
```

```output
12
2
48
```

```notes
9 = "`find_if` devolve um iterador, não um valor."
```

## incidente_recibos.log

{{quiz:c1-incident-1}}

# std::ranges e projeções

- O contêiner inteiro.
- Projeção escolhe o campo.
- Menos para errar.

## ideia.md

```md
# std::ranges e projeções
- As versões em `std::ranges` recebem o contêiner direto, sem `begin` e `end`.
- Uma projeção é aplicada a cada elemento antes da comparação: um ponteiro para membro, como `&Atleta::tempo`, basta.
- `{}` no lugar do comparador usa a ordem padrão, `std::ranges::less`.
- Veja o cppreference, "Constrained algorithms".
```

## corrida.cpp

```cpp
#include <algorithm>
#include <print>
#include <string>
#include <vector>

struct Atleta {
    std::string nome;
    int tempo;
};

int main() {
    std::vector<Atleta> prova{{"Sol", 61}, {"Edu", 58}, {"Gal", 64}};
    std::ranges::sort(prova, std::ranges::greater{}, &Atleta::tempo);
    std::println("{}", prova.front().nome);
    auto achado = std::ranges::find(prova, 58, &Atleta::tempo);
    if (achado != prova.end()) {
        std::println("{}", achado->nome);
    }
    return 0;
}
```

```output
Gal
Edu
```

```notes
13 = "Ordem decrescente pelo tempo."
```

# Views preguiçosas

- Nada é calculado cedo.
- Encadeie com `|`.
- `ranges::to` materializa.

## ideia.md

```md
# Views preguiçosas
- `std::views::filter`, `transform` e `take` montam uma view sobre outro intervalo, sem copiar os elementos.
- A view é preguiçosa: o trabalho acontece quando alguém a percorre, um elemento de cada vez.
- Nada é guardado: cada vez que um elemento é lido, a transformação roda de novo.
- `std::ranges::to<std::vector>()` (C++23) copia o resultado para um contêiner.
- Compare com as cadeias de iteradores de `rust-iterators-closures`.
- Veja o cppreference, "Ranges library".
```

## ordem_das_contas.cpp

```cpp
#include <print>
#include <ranges>
#include <vector>

int main() {
    std::vector<int> lidos{1, 2, 3, 4};
    auto par = [](int n) {
        std::println("testa {}", n);
        return n % 2 == 0;
    };
    auto dobra = [](int n) { return n * 2; };
    auto pares = lidos | std::views::filter(par) | std::views::transform(dobra);
    std::println("pronto");
    for (int n : pares) {
        std::println("saiu {}", n);
    }
    return 0;
}
```

```output
pronto
testa 1
testa 2
saiu 4
testa 3
testa 4
saiu 8
```

```notes
12 = "Só monta a view."
```

## incidente_faturas.log

{{quiz:c3-incident-1}}

# Comparadores

- `comp(a, a)` é falso.
- A ordem é coerente.
- Romper é indefinido.

## ideia.md

```md
# Comparadores
- `sort` exige uma ordem estrita fraca: `comp(a, a)` é falso; se `comp(a, b)` é verdadeiro, `comp(b, a)` é falso; e a relação é transitiva.
- "Não vem antes em nenhum dos sentidos" significa equivalente, e a equivalência também precisa ser transitiva.
- `std::partial_sort` ordena só o começo do intervalo, até um iterador do meio.
- Um comparador que rompe isso torna o comportamento de `sort` indefinido: ele pode sair errado ou ler fora do vetor.
- O modo `DEBUG` de endurecimento da libc++ confere parte dessas regras durante a ordenação.
- Entre equivalentes, `sort` não promete a ordem de chegada; `stable_sort` promete.
- Veja o cppreference, "Compare (named requirement)".
```

## por_terminacao.cpp

```cpp
#include <algorithm>
#include <print>
#include <vector>

int main() {
    std::vector<int> senhas{21, 34, 52, 13, 45};
    std::sort(senhas.begin(), senhas.end(), [](int a, int b) { return a % 10 != b % 10; });
    for (int senha : senhas) {
        std::println("{}", senha);
    }
    return 0;
}
```

```output
comp_ref_type.h:47: libc++ Hardening assertion !__comp_(__l, __r) failed: Comparator does not induce a strict weak ordering
Aborted
```

```notes
7 = "Responde verdadeiro nos dois sentidos: não é uma ordem."
```

## armadilha_entregas.cpp

{{quiz:c4-trap-1}}

## incidente_ofertas.log

{{quiz:c4-incident-1}}

# Ranges temporários

- View de variável só a referencia.
- Temporários morrem.
- `dangling` avisa na compilação.

## ideia.md

```md
# Ranges temporários
- Um algoritmo de `std::ranges` que recebe um contêiner temporário e devolveria um iterador devolve `std::ranges::dangling`.
- `dangling` não pode ser desreferenciado, então o erro aparece na compilação.
- Essa proteção vale para os iteradores devolvidos pelos algoritmos; uma view sobre um contêiner local ainda depende de ele continuar vivo.
```

## menor_preco.cpp

```cpp
#include <algorithm>
#include <print>
#include <vector>

static std::vector<int> precos() { return {31, 17, 26}; }

int main() {
    auto menor = std::ranges::min_element(precos());
    std::println("{}", *menor);
    return 0;
}
```

```output
menor_preco.cpp:9:24: error: indirection requires pointer operand ('borrowed_iterator_t<std::vector<int, std::allocator<int>>>' (aka 'dangling') invalid)
    9 |     std::println("{}", *menor);
      |                        ^~~~~~
1 error generated.
```

```notes
9 = "O erro está aqui: não há iterador para ler."
```
