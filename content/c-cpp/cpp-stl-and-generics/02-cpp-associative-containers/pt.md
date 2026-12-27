+++
title = "Mapas, conjuntos e hashing"
npc = "Mestre Gil Fichário"
hello = [
  "Quem arquiva por nome acha depressa. Quem arquiva sem querer também acha: fichas em branco.",
  "Diga-me o que precisa: ordem, velocidade ou as duas coisas.",
]
after = "Agora cada gaveta tem um motivo, e nenhuma se abre sozinha."

[techniques.cpp-ordered-map-when-order-matters]
name = "`std::map` quando a ordem importa"
desc = "Se a saída ou a busca depende da ordem das chaves, use `std::map` ou `std::set`."

[techniques.cpp-sort-before-printing-unordered]
name = "Ordene antes de imprimir"
desc = "A ordem de um contêiner sem ordenação não é contrato: copie e ordene antes de mostrar."

[techniques.cpp-look-up-without-inserting]
name = "Procure sem inserir"
desc = "Para consultar, use `find` ou `contains`; para inserir só se faltar, `try_emplace`."

+++

# std::map e std::set

- Chaves em ordem.
- Busca logarítmica.
- Nós estáveis.

## ideia.md

```md
# std::map e std::set
- `std::map<K, V>` mantém pares ordenados pela chave; `std::set<K>` mantém chaves únicas em ordem.
- Buscar, inserir e remover custam tempo logarítmico.
- A ordem permite perguntas por faixa: `lower_bound(k)` devolve o primeiro elemento com chave não menor que `k`.
- Inserir não invalida iteradores nem referências para os outros elementos.
- Há versões sem ordem, `std::unordered_map` e `std::unordered_set`, vistas adiante.
- Compare com `BTreeMap` e `HashMap` em `crates/server/src/rooms.rs`.
- Veja o cppreference, "std::map".
```

## agenda_do_auditorio.cpp

```cpp
#include <map>
#include <print>
#include <set>
#include <string>

int main() {
    std::map<int, std::string> agenda{{14, "ensaio"}, {9, "aula"}, {19, "show"}};
    for (const auto& [hora, evento] : agenda) {
        std::println("{}h {}", hora, evento);
    }
    auto proximo = agenda.lower_bound(10);
    std::println("depois das 10: {}", proximo->second);

    std::set<std::string> salas{"norte", "sul", "norte"};
    std::println("salas: {}", salas.size());
    return 0;
}
```

```output
9h aula
14h ensaio
19h show
depois das 10: ensaio
salas: 2
```

```notes
11 = "Primeiro horário maior ou igual a 10."
```

## incidente_leiloes.log

{{quiz:c1-incident-1}}

# std::unordered_map

- Busca por hash.
- Sem ordem prometida.
- Chave própria pede hash.

## ideia.md

```md
# std::unordered_map
- `std::unordered_map` espalha as chaves em baldes por um hash; em média, a busca custa tempo constante.
- A ordem de percurso não é especificada e pode mudar entre versões da biblioteca ou depois de um rehash.
- Para uma chave própria, forneça um tipo de hash com `operator()` e um `operator==`.
- Chaves iguais precisam ter o mesmo hash.
- Um rehash invalida iteradores, mas não referências aos elementos.
- Veja o cppreference, "std::unordered_map".
```

## cadeiras.cpp

```cpp
#include <algorithm>
#include <print>
#include <unordered_map>
#include <utility>
#include <vector>

struct Cadeira {
    int fila;
    int numero;
    bool operator==(const Cadeira&) const = default;
};

struct HashDeCadeira {
    std::size_t operator()(const Cadeira& c) const {
        return static_cast<std::size_t>(c.fila) * 1000 + static_cast<std::size_t>(c.numero);
    }
};

int main() {
    std::unordered_map<Cadeira, int, HashDeCadeira> preco;
    preco[{2, 7}] = 40;
    preco[{1, 3}] = 60;
    std::vector<std::pair<int, int>> linhas;
    for (const auto& [cadeira, valor] : preco) {
        linhas.emplace_back(cadeira.fila, valor);
    }
    std::ranges::sort(linhas);
    for (const auto& [fila, valor] : linhas) {
        std::println("{} {}", fila, valor);
    }
    return 0;
}
```

```output
1 60
2 40
```

```notes
27 = "Ordene antes de imprimir: o mapa não promete ordem."
```

## incidente_exportacao.log

{{quiz:c2-incident-1}}

# Procurar sem inserir

- `[]` pode inserir.
- `find` só procura.
- `try_emplace` não sobrescreve.

## ideia.md

```md
# Procurar sem inserir
- `m[k]` devolve o valor da chave; se ela não existe, insere um valor inicializado por padrão.
- `find(k)` devolve um iterador, igual a `end()` quando não há a chave.
- `contains(k)` responde sim ou não.
- `try_emplace(k, args...)` só constrói o valor se a chave faltar, e diz se inseriu.
- `[]` não existe em um mapa `const`.
```

## pontos_de_fidelidade.cpp

```cpp
#include <map>
#include <print>
#include <string>

int main() {
    std::map<std::string, int> pontos{{"bia", 12}};
    std::println("{}", pontos.contains("leo"));
    auto [onde, novo] = pontos.try_emplace("bia", 99);
    std::println("{} {}", novo, onde->second);
    if (auto it = pontos.find("bia"); it != pontos.end()) {
        std::println("saldo {}", it->second);
    }
    std::println("contas: {}", pontos.size());
    return 0;
}
```

```output
false
false 12
saldo 12
contas: 1
```

```notes
8 = "A chave já existe: nada é alterado."
```

## armadilha_catalogo.cpp

{{quiz:c3-trap-1}}

## incidente_memoria.log

{{quiz:c3-incident-1}}

# std::flat_map

- Ordenado e contíguo.
- Ótimo para ler.
- Inserir desloca.

## ideia.md

```md
# std::flat_map
- `std::flat_map` (C++23, `<flat_map>`) oferece a interface de um mapa ordenado sobre sequências contíguas: uma de chaves e uma de valores.
- A busca é binária, com boa localidade de memória.
- Inserir ou remover no meio desloca elementos: custo linear.
- Como num vetor, inserir pode invalidar iteradores e referências.
- Combina com tabelas montadas uma vez e lidas muitas.
- Veja o cppreference, "std::flat_map".
```

## tarifas.cpp

```cpp
#include <flat_map>
#include <print>

int main() {
    std::flat_map<int, int> tarifa{{30, 9}, {10, 4}, {20, 6}};
    tarifa.insert({15, 5});
    for (const auto& [km, valor] : tarifa) {
        std::println("{} {}", km, valor);
    }
    std::println("{}", tarifa.keys().front());
    return 0;
}
```

```output
10 4
15 5
20 6
30 9
10
```

# Busca heterogênea e colisões

- Buscar sem criar string.
- Comparador transparente.
- Hash pode ser atacado.

## ideia.md

```md
# Busca heterogênea e colisões
- Em um `std::map<std::string, V>` comum, `find` com uma `std::string_view` não compila: a chave teria de virar `std::string`.
- Com o comparador `std::less<>`, o mapa aceita comparar direto com outros tipos.
- Em um `unordered_map`, o mesmo pede hash e igualdade transparentes.
- Quem escolhe as chaves pode forçar muitas colisões num hash previsível, e cada busca passa a percorrer um balde enorme.
- Defesas: hash com semente secreta, limite de chaves por pedido ou um mapa ordenado.
```

## idiomas.cpp

```cpp
#include <functional>
#include <map>
#include <print>
#include <string>
#include <string_view>

int main() {
    std::map<std::string, std::string, std::less<>> saudacao{{"pt", "olá"}, {"en", "hello"}};
    std::string_view cabecalho = "en;q=0.9";
    auto it = saudacao.find(cabecalho.substr(0, 2));
    std::println("{}", it->second);
    return 0;
}
```

```output
hello
```

```notes
10 = "`std::less<>` permite procurar com uma view."
```

## incidente_formulario.log

{{quiz:c5-incident-1}}
