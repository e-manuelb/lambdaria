+++
title = "Ponteiros e arrays"
npc = "Mestre Ciro Seta"
hello = [
  "Um ponteiro é uma seta: diz onde a coisa está, não o que ela é.",
  "Venha seguir as setas, e conte as casas antes de pisar.",
]
after = "Boa caminhada. Quem leva um ponteiro leva também o tamanho."

[techniques.c-pass-a-length-with-every-pointer]
name = "Passe o comprimento junto de cada ponteiro"
desc = "Um ponteiro não diz quantos elementos existem: a função recebe também a contagem e respeita esse limite."

[techniques.c-const-for-read-only-data]
name = "`const` no que a função só lê"
desc = "Declare o parâmetro como ponteiro para `const`: o contrato fica na assinatura e o compilador o cobra."

[techniques.c-check-nullptr-at-the-boundary]
name = "Cheque `nullptr` na entrada"
desc = "A função que recebe ponteiros de fora testa antes de usar e devolve um erro claro."

+++

# Endereços e ponteiros

- `&` dá o endereço de uma variável.
- `*` lê ou escreve através do ponteiro.
- Assim uma função muda o valor de quem chamou.

## ideia.md

```md
# Endereços e ponteiros
- `int hp = 10;` guarda um valor em algum lugar da memória; `&hp` é o endereço desse lugar.
- `int* p = &hp;` guarda o endereço. O tipo `int*` se lê: ponteiro para `int`.
- `*p` é o objeto apontado: serve para ler e para escrever.
- C passa argumentos por cópia. Para mudar uma variável de quem chamou, a função recebe o endereço dela.
- Veja o padrão C23, "Pointer declarators".
```

## troca.c

```c
#include <stdio.h>

static void troca(int* a, int* b) {
    int guardado = *a;
    *a = *b;
    *b = guardado;
}

int main(void) {
    int esquerda = 3;
    int direita = 8;
    troca(&esquerda, &direita);
    printf("%d %d\n", esquerda, direita);
    return 0;
}
```

```output
8 3
```

```notes
12 = "A função recebe os dois endereços, por isso a troca aparece aqui."
```

# Arrays e decaimento

- Um array vira ponteiro na maioria das expressões.
- Como parâmetro, o tamanho se perde.
- Passe o comprimento junto.

## ideia.md

```md
# Arrays e decaimento
- `int v[5];` reserva cinco `int` seguidos. Onde `v` é declarado, `sizeof v` dá os bytes do array inteiro.
- Na maioria das expressões `v` vira um ponteiro para o primeiro elemento: é o decaimento.
- Um parâmetro escrito `int v[]` ou `int v[5]` é, de fato, um `int*`; ali `sizeof v` mede o ponteiro (8 bytes em x86-64).
- `sizeof v / sizeof v[0]` conta elementos só onde o array ainda é um array.
- O contrato comum em C é um par: ponteiro e comprimento, este em `size_t`.
- A mesma ideia no Rust é a fatia, que já leva o comprimento.
```

## medir.c

```c
#include <stddef.h>
#include <stdio.h>

static int soma(const int* valores, size_t quantos) {
    int total = 0;
    for (size_t i = 0; i < quantos; i++) {
        total += valores[i];
    }
    return total;
}

int main(void) {
    int pontos[5] = {4, 8, 15, 16, 23};
    size_t quantos = sizeof pontos / sizeof pontos[0];
    printf("bytes %zu, itens %zu\n", sizeof pontos, quantos);
    printf("soma %d\n", soma(pontos, quantos));
    return 0;
}
```

```output
bytes 20, itens 5
soma 66
```

```notes
14 = "Aqui o array ainda é um array: a conta vale."
```

## decaiu.c

```c
#include <stdio.h>

static void informar(int assentos[6]) { printf("%zu\n", sizeof(assentos)); }

int main(void) {
    int assentos[6] = {0};
    informar(assentos);
    return 0;
}
```

```output
decaiu.c:3:63: warning: sizeof on array function parameter will return size of 'int *' instead of 'int[6]' [-Wsizeof-array-argument]
    3 | static void informar(int assentos[6]) { printf("%zu\n", sizeof(assentos)); }
      |                                                               ^
decaiu.c:3:26: note: declared here
    3 | static void informar(int assentos[6]) { printf("%zu\n", sizeof(assentos)); }
      |                          ^
1 warning generated.
```

```notes
3 = "O `6` entre colchetes não é conferido nem guardado."
```

## incidente_estoque.log

{{quiz:c2-incident-1}}

# Aritmética de ponteiros e limites

- `p + i` anda `i` elementos.
- A posição logo após o fim só serve de marca.
- C não confere limites; o ASan sim.

## ideia.md

```md
# Aritmética de ponteiros e limites
- `p + i` aponta `i` elementos adiante, não `i` bytes. `v[i]` é o mesmo que `*(v + i)`.
- Subtrair dois ponteiros do mesmo array dá a distância em elementos; imprima com `%td`.
- É válido formar e comparar o ponteiro para logo depois do último elemento. Ler ou escrever nele não é.
- Fora dos limites o comportamento é indefinido, e sem ferramenta o programa pode até parecer certo.
- O AddressSanitizer para na hora e relata `stack-buffer-overflow`, com o tipo de acesso e o tamanho.
- Veja o SEI CERT C, `ARR30-C`, e a documentação do Clang, "AddressSanitizer".
```

## andar.c

```c
#include <stdio.h>

int main(void) {
    int andares[4] = {10, 20, 30, 40};
    const int* p = andares;
    const int* fim = andares + 4;
    printf("terceiro %d\n", *(p + 2));
    while (p < fim) {
        printf("%d ", *p);
        p++;
    }
    printf("\ndistancia %td\n", fim - andares);
    return 0;
}
```

```output
terceiro 30
10 20 30 40
distancia 4
```

```notes
6 = "Um depois do último: serve para parar, nunca para ler."
```

## fora.c

```c
#include <stdio.h>

int main(void) {
    int temperaturas[3] = {21, 23, 19};
    int posicao = 3;
    printf("lendo\n");
    printf("%d\n", temperaturas[posicao]);
    return 0;
}
```

```output
lendo
fora.c:7:20: runtime error: index 3 out of bounds for type 'int[3]'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior fora.c:7:20
```

```notes
7 = "Os índices válidos vão de 0 a 2."
```

## armadilha_voltas.c

{{quiz:c3-trap-1}}

## incidente_leitor.log

{{quiz:c3-incident-1}}

# `const` e `nullptr`

- `const int*` não deixa escrever no alvo.
- `nullptr` quer dizer: não aponta para nada.
- Teste na entrada da função.

## ideia.md

```md
# `const` e `nullptr`
- `const int* p` não permite escrever através de `p`; o ponteiro em si pode mudar de alvo.
- `int* const p` é o contrário: o ponteiro não muda de alvo, mas o alvo pode ser escrito.
- Parâmetro que só é lido se declara como ponteiro para `const`.
- `nullptr` é o valor de um ponteiro sem alvo. Desreferenciá-lo é comportamento indefinido.
- Uma função que aceita ponteiros de fora testa cada um antes de usar e avisa a falha pelo retorno.
```

## entrada.c

```c
#include <stddef.h>
#include <stdio.h>

static bool media(const int* v, size_t n, int* saida) {
    if (v == nullptr || saida == nullptr || n == 0) {
        return false;
    }
    int total = 0;
    for (size_t i = 0; i < n; i++) {
        total += v[i];
    }
    *saida = total / (int)n;
    return true;
}

int main(void) {
    int notas[3] = {4, 6, 8};
    int m = 0;
    bool ok = media(notas, 3, &m);
    printf("%d %d\n", ok, m);
    printf("%d\n", media(nullptr, 0, &m));
    return 0;
}
```

```output
1 6
0
```

```notes
5 = "Três entradas que não dão para usar, testadas antes de tudo."
```

## incidente_busca.log

{{quiz:c4-incident-1}}

# Ponteiro para ponteiro

- `argv` é um array de ponteiros.
- `argv[argc]` é `nullptr`.
- Para mudar um ponteiro, passe o endereço dele.

## ideia.md

```md
# Ponteiro para ponteiro
- Um array de strings é um array de ponteiros para `char`.
- `main` pode receber `int argc` e `char* argv[]`. `argv[0]` é o nome do programa, e `argc` o conta.
- Depois do último argumento vem um `nullptr`: `argv[argc]`.
- Um parâmetro `T**` recebe o endereço de um `T*`, e por ele a função troca o ponteiro de quem chamou.
```

## argumentos.c

```c
#include <stdio.h>

int main(int argc, char* argv[]) {
    printf("argc %d, fim nulo: %d\n", argc, argv[argc] == nullptr);
    const char* menu[] = {"iniciar", "carregar", "sair", nullptr};
    for (const char** item = menu; *item != nullptr; item++) {
        printf("%s\n", *item);
    }
    return 0;
}
```

```output
argc 1, fim nulo: 1
iniciar
carregar
sair
```

```notes
6 = "`item` é um ponteiro para o ponteiro da vez."
```
