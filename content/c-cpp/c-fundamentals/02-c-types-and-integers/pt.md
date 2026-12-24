+++
title = "Tipos, inteiros e conversões"
npc = "Mestra Odete Medida"
hello = [
  "Aqui se pesa e se mede. Um número só vale dentro do recipiente que o guarda.",
  "Vamos ver o que cabe em cada tipo, o que transborda e o que muda no caminho.",
]
after = "Boa medida. Antes de somar, pergunte se o resultado cabe."

[techniques.c-fixed-width-types-on-the-wire]
name = "Tipos de largura fixa para tamanhos no protocolo"
desc = "O que sai do processo, por rede ou arquivo, usa `uint32_t`, `int64_t` e semelhantes: o tamanho não muda de máquina para máquina."

[techniques.c-checked-arithmetic-ckd]
name = "Aritmética checada com `ckd_add` e `ckd_mul`"
desc = "Ao calcular um tamanho ou um total vindo de fora, use `<stdckdint.h>` e teste o retorno antes de usar o resultado."

[techniques.c-never-compare-signed-with-unsigned]
name = "Nunca compare com sinal e sem sinal"
desc = "Converta só depois de conferir o sinal, ou mantenha os dois lados com o mesmo tipo: o `-Wsign-compare` aponta esses casos."
+++

# Tipos e tamanhos

- O tamanho de `int` e `long` depende da plataforma.
- Aqui vale x86-64 Linux (LP64).
- `<stdint.h>` dá larguras fixas.

## ideia.md

```md
# Tipos e tamanhos
- Em x86-64 Linux (LP64): `char` tem 1 byte, `int` 4, `long` 8, `size_t` 8 e `double` 8.
- `sizeof` dá o tamanho em bytes, com o tipo `size_t`; imprima com `%zu`.
- `<stdint.h>` define `int32_t`, `uint32_t`, `uint8_t`, `int64_t` e outros, de largura exata.
- `unsigned`, sozinho ou antes de um tipo, quer dizer sem sinal: só valores de zero para cima.
- Para imprimir esses tipos, `<inttypes.h>` traz macros como `PRId64` e `PRIu32`, que entram entre os pedaços do texto.
- Use largura fixa no que é gravado em arquivo ou enviado pela rede.
- Veja o cppreference, "Fixed width integer types".
```

```notes
2 = "Em outros sistemas `long` pode ter 4 bytes, por isso não vale supor."
```

## tamanhos.c

```c
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    printf("char %zu, int %zu, long %zu\n", sizeof(char), sizeof(int), sizeof(long));
    printf("size_t %zu, double %zu\n", sizeof(size_t), sizeof(double));
    int64_t moedas = 5000000000;
    printf("moedas: %" PRId64 "\n", moedas);
    return 0;
}
```

```output
char 1, int 4, long 8
size_t 8, double 8
moedas: 5000000000
```

```notes
7 = "Cinco bilhões não cabem em 32 bits."
```

# Estouro de inteiros

- Estouro com sinal é UB.
- Sem sinal dá a volta, por definição.
- O sanitizer mostra onde estourou.

## ideia.md

```md
# Estouro de inteiros
- Passar do limite de um inteiro com sinal é UB: o compilador pode assumir que isso nunca acontece.
- Com `-fsanitize=undefined`, a execução imprime um `runtime error` que mostra linha e coluna. Com `UBSAN_OPTIONS=halt_on_error=1`, como nestas execuções, ela para ali.
- Inteiros sem sinal fazem a conta módulo 2 elevado à largura: depois do máximo vem 0, e antes do 0 vem o máximo.
- `<limits.h>` traz `INT_MAX`, `INT_MIN` e `UINT_MAX`.
- Sem sinal serve para bits e tamanhos. Não serve como promessa de "nunca negativo".
- Veja o SEI CERT C, INT30-C e INT32-C, e a documentação do Clang, "UndefinedBehaviorSanitizer".
```

```notes
3 = "O sanitizer só pega o que realmente executa."
```

## estouro.c

```c
#include <limits.h>
#include <stdio.h>

int main(void) {
    int pontos = INT_MAX;
    printf("somando um\n");
    pontos += 1;
    printf("%d\n", pontos);
    return 0;
}
```

```output
somando um
estouro.c:7:12: runtime error: signed integer overflow: 2147483647 + 1 cannot be represented in type 'int'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior estouro.c:7:12
```

```notes
7 = "Com `halt_on_error=1`, o programa para aqui: a última linha nunca sai."
```

## volta.c

```c
#include <limits.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    unsigned fichas = UINT_MAX;
    fichas += 1;
    uint8_t nivel = 250;
    nivel += 10;
    printf("%u %d\n", fichas, nivel);
    return 0;
}
```

```output
0 4
```

```notes
9 = "260 não cabe em 8 bits: a conversão guarda o resto, 4. Não é UB."
```

## incidente_saldo.log

{{quiz:c2-incident-1}}

# Promoções e conversões

- Tipos pequenos viram `int` antes da conta.
- Misturar com e sem sinal converte o lado com sinal.
- Divisão inteira corta para zero.

## ideia.md

```md
# Promoções e conversões
- `char`, `short`, `uint8_t` e afins são promovidos a `int` antes de qualquer conta (integer promotions).
- Quando um operando é `int` e o outro `unsigned int`, o `int` é convertido para `unsigned int` (usual arithmetic conversions).
- Um negativo convertido assim vira um número enorme.
- `/` entre inteiros corta a parte fracionária, rumo a zero. O `%` fica com o sinal do primeiro operando.
- `-Wsign-compare`, que o `-Wextra` liga, avisa sobre comparação entre com e sem sinal.
- Veja o padrão C23, "Usual arithmetic conversions".
- Veja no Lambdaria: a conta de tiles em `crates/shared/src/path.rs` usa `checked_add_signed` e devolve `None` quando não cabe.
```

```notes
3 = "A conversão não avisa nada em tempo de execução: o valor só muda."
```

## mistura.c

```c
#include <stdio.h>

int main(void) {
    int saldo = -1;
    unsigned limite = 1;
    printf("saldo menor que limite? %d\n", saldo < limite);
    printf("17 / 5 = %d, resto %d\n", 17 / 5, 17 % 5);
    return 0;
}
```

```output
saldo menor que limite? 0
17 / 5 = 3, resto 2
```

```notes
6 = "`-1` virou `unsigned` antes de comparar. O 0 quer dizer falso."
```

## aviso_sinal.c

```c
static int cabe(int pedido, unsigned vagas) {
    bool sim = pedido < vagas;
    return sim;
}

int main(void) {
    int resposta = cabe(2, 4);
    return resposta - 1;
}
```

```output
aviso_sinal.c:2:23: warning: comparison of integers of different signs: 'int' and 'unsigned int' [-Wsign-compare]
    2 |     bool sim = pedido < vagas;
      |                ~~~~~~ ^ ~~~~~
1 warning generated.
```

```notes
2 = "O aviso aponta a comparação e os dois tipos. Corrija antes de confiar no resultado."
```

## incidente_contagem.log

{{quiz:c3-incident-1}}

# Ajudas do C23

- `bool`, `true`, `false` e `nullptr` fazem parte da linguagem.
- `constexpr` e separadores de dígitos.
- `<stdckdint.h>` checa o estouro.

## ideia.md

```md
# Ajudas do C23
- Em C23, `bool`, `true`, `false` e `nullptr` são palavras da linguagem, sem `#include`.
- `constexpr int LUGARES = 8;` cria uma constante de compilação, que vale onde se exige um valor fixo.
- O apóstrofo separa dígitos: `1'000'000` é um milhão.
- `<stdckdint.h>` traz `ckd_add`, `ckd_sub` e `ckd_mul`. O primeiro argumento é o endereço do resultado.
- Elas devolvem `true` quando o resultado não coube; nesse caso, o valor guardado é o truncado.
- Veja o cppreference, "ckd_add".
```

```notes
6 = "Teste o retorno: o resultado sozinho não conta se estourou."
```

## novidades.c

```c
#include <stdio.h>

int main(void) {
    constexpr int LUGARES = 8;
    bool cheio = LUGARES > 4;
    int* dono = nullptr;
    int orcamento = 1'500'000;
    printf("%d %d %d %d\n", LUGARES, cheio, dono == nullptr, orcamento);
    return 0;
}
```

```output
8 1 1 1500000
```

```notes
6 = "`nullptr` é um ponteiro que não aponta para nada."
```

## checado.c

```c
#include <stdckdint.h>
#include <stdint.h>
#include <stdio.h>

int main(void) {
    int32_t cofre = 2'000'000'000;
    int32_t total = 0;
    if (ckd_add(&total, cofre, cofre)) {
        printf("nao coube\n");
    } else {
        printf("total %d\n", total);
    }
    return 0;
}
```

```output
nao coube
```

```notes
8 = "A soma passa de `INT32_MAX`, e a função avisa em vez de causar UB."
```

## armadilha_tamanho.c

{{quiz:c4-trap-1}}

# Extra: ponto flutuante

- `double` guarda frações em base 2.
- Muitos decimais não têm forma exata.
- Dinheiro vai em inteiro.

## ideia.md

```md
# Extra: ponto flutuante
- `double` e `float` guardam números em base 2, e valores como 0,1 ficam aproximados.
- Somas acumulam esses erros. Compare com uma tolerância, usando `fabs` de `<math.h>`, e não com `==`.
- Dinheiro se guarda como inteiro, por exemplo em centavos. Nunca em `double`.
- `-ffast-math` deixa o compilador reordenar contas de ponto flutuante: mais rápido, e o resultado pode mudar.
- Veja o padrão C23, "Integer types", para os limites dos inteiros que guardam os centavos.
```

```notes
4 = "Uma contagem de centavos soma exatamente."
```

## reais.c

```c
#include <stdio.h>

int main(void) {
    double soma = 0.1 + 0.2;
    printf("%.17f %d\n", soma, soma == 0.3);
    long centavos = 10 + 20;
    printf("%ld centavos\n", centavos);
    return 0;
}
```

```output
0.30000000000000004 0
30 centavos
```

```notes
5 = "O último número é 0: a soma não é igual a 0,3."
```

## incidente_fatura.log

{{quiz:c5-incident-1}}
