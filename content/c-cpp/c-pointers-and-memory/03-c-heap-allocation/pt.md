+++
title = "O heap: malloc e free"
npc = "Mestre Bento Celeiro"
hello = [
  "No celeiro, quem pega um saco devolve o saco. Uma vez só.",
  "Vamos aprender a pedir, usar e devolver.",
]
after = "Celeiro em ordem. Para cada pedido, saiba quem devolve."

[techniques.c-check-every-allocation]
name = "Cheque toda alocação"
desc = "Compare o ponteiro com `nullptr` antes do primeiro uso e tenha um caminho de erro."

[techniques.c-realloc-into-a-temporary]
name = "`realloc` numa temporária"
desc = "Guarde o retorno em outra variável: se falhar, o bloco antigo continua seu."

[techniques.c-one-owner-frees-once]
name = "Um dono libera, uma vez"
desc = "Cada bloco tem um responsável, escrito no contrato da função; os outros só o usam emprestado."

+++

# Pedir e devolver

- `malloc` e `calloc` reservam; `free` devolve.
- Ambos podem falhar.
- `malloc` não zera.

## ideia.md

```md
# Pedir e devolver
- Um bloco do heap vive até alguém chamar `free`, não até a função acabar.
- `malloc(n)` reserva `n` bytes de conteúdo indeterminado; `calloc(qtd, tam)` reserva e zera.
- As duas devolvem `nullptr` quando não conseguem. Teste antes de usar.
- Escreva `malloc(qtd * sizeof *p)`: o tamanho segue o tipo do ponteiro.
- Veja o cppreference, "malloc".
```

## blocos.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t quantos = 4;
    int* quadrados = malloc(quantos * sizeof *quadrados);
    int* acertos = calloc(quantos, sizeof *acertos);
    if (quadrados == nullptr || acertos == nullptr) {
        free(quadrados);
        free(acertos);
        return 1;
    }
    for (size_t i = 0; i < quantos; i++) {
        quadrados[i] = (int)(i * i);
    }
    for (size_t i = 0; i < quantos; i++) {
        printf("%d/%d ", quadrados[i], acertos[i]);
    }
    printf("\n");
    free(quadrados);
    free(acertos);
    return 0;
}
```

```output
0/0 1/0 4/0 9/0
```

```notes
10 = "`free(nullptr)` não faz nada, então o caminho de erro pode liberar os dois."
```

# Quem é o dono

- O contrato diz quem libera.
- Quem só usa não libera.
- Endereço de local morre com a função.

## ideia.md

```md
# Quem é o dono
- Toda alocação tem um dono: quem deve chamar `free`, exatamente uma vez.
- Uma função que devolve um bloco novo diz isso no comentário do contrato: "quem chama libera".
- Quem recebe um ponteiro só para ler pega emprestado: não libera e não guarda para depois sem avisar.
- Variáveis locais deixam de existir no `return`; devolver o endereço de uma delas entrega um ponteiro morto.
- A mesma ideia no Rust é o `Drop`: o dono libera sozinho.
```

## grito.c

```c
#include <ctype.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Devolve uma cópia em maiúsculas; quem chama libera.
static char* gritar(const char* palavra) {
    size_t len = strlen(palavra);
    char* copia = malloc(len + 1);
    if (copia == nullptr) {
        return nullptr;
    }
    for (size_t i = 0; i <= len; i++) {
        copia[i] = (char)toupper((unsigned char)palavra[i]);
    }
    return copia;
}

int main(void) {
    char* alto = gritar("porto");
    if (alto == nullptr) {
        return 1;
    }
    puts(alto);
    free(alto);
    return 0;
}
```

```output
PORTO
```

```notes
13 = "`<=` copia também o terminador."
```

## incidente_relatorio.log

{{quiz:c2-incident-1}}

# Depois do `free`

- O bloco liberado não é mais seu.
- Liberar duas vezes é erro.
- O ASan aponta os dois.

## ideia.md

```md
# Depois do `free`
- Depois de `free(p)`, o valor de `p` ainda é o endereço antigo, mas ler ou escrever ali é use-after-free.
- Chamar `free` de novo no mesmo bloco é double free.
- Os dois são comportamento indefinido; o alocador pode já ter entregue o bloco a outra parte do programa.
- O ASan relata `heap-use-after-free` e `double-free`, com a pilha do erro.
- Veja o SEI CERT C, `MEM30-C`.
```

## usado_depois.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int* vidas = malloc(sizeof *vidas);
    if (vidas == nullptr) {
        return 1;
    }
    *vidas = 3;
    free(vidas);
    printf("liberado\n");
    printf("%d\n", *vidas);
    return 0;
}
```

```output
liberado
=================================================================
==N==ERROR: AddressSanitizer: heap-use-after-free on address 0x0 at pc 0x0 bp 0x0 sp 0x0
READ of size 4 at 0x0 thread T0
    #0 0x0 in main usado_depois.c:12:20
    ...

0x0 is located 0 bytes inside of 4-byte region [0x0,0x0)
freed by thread T0 here:
    #0 0x0 in free /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:51:3
    #1 0x0 in main usado_depois.c:10:5
    ...

previously allocated by thread T0 here:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in main usado_depois.c:5:18
    ...

SUMMARY: AddressSanitizer: heap-use-after-free usado_depois.c:12:20 in main
```

```notes
12 = "O endereço é o mesmo; o direito de usá-lo acabou."
```

## incidente_carga.log

{{quiz:c3-incident-1}}

# Vazamentos e crescimento

- Bloco sem dono vaza.
- `realloc` pode falhar.
- Cheque a multiplicação.

## ideia.md

```md
# Vazamentos e crescimento
- Um bloco que ninguém mais alcança e que não foi liberado é um vazamento; o LeakSanitizer o lista quando o programa termina.
- `realloc(p, n)` pode mover o bloco. Se falhar, devolve `nullptr` e o bloco antigo continua válido.
- Por isso o retorno vai para uma variável temporária, e só depois do teste substitui o ponteiro.
- `qtd * tam` pode dar a volta e pedir um bloco pequeno demais; `calloc` confere o produto, e `ckd_mul` faz isso para `realloc`.
- Veja a documentação do Clang, "LeakSanitizer", e o SEI CERT C, `MEM31-C`.
```

## esquecido.c

```c
#include <stdio.h>
#include <stdlib.h>

static void saudar(void) {
    char* buf = malloc(64);
    if (buf == nullptr) {
        return;
    }
    snprintf(buf, 64, "ola");
    puts(buf);
}

int main(void) {
    saudar();
    return 0;
}
```

```output
ola

=================================================================
==N==ERROR: LeakSanitizer: detected memory leaks

Direct leak of 64 byte(s) in 1 object(s) allocated from:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in saudar esquecido.c:5:17
    #2 0x0 in main esquecido.c:14:5
    ...

SUMMARY: AddressSanitizer: 64 byte(s) leaked in 1 allocation(s).
```

```notes
11 = "A função acaba e o único ponteiro para o bloco some com ela."
```

## crescer.c

```c
#include <stdckdint.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    size_t cap = 2;
    size_t len = 0;
    int* v = malloc(cap * sizeof *v);
    if (v == nullptr) {
        return 1;
    }
    for (int valor = 1; valor <= 5; valor++) {
        if (len == cap) {
            size_t bytes;
            int* maior = nullptr;
            if (!ckd_mul(&bytes, cap * 2, sizeof *v)) {
                maior = realloc(v, bytes);
            }
            if (maior == nullptr) {
                free(v);
                return 1;
            }
            v = maior;
            cap *= 2;
        }
        v[len++] = valor;
    }
    printf("len %zu, cap %zu, ultimo %d\n", len, cap, v[len - 1]);
    free(v);
    return 0;
}
```

```output
len 5, cap 8, ultimo 5
```

```notes
23 = "Só agora o ponteiro antigo é substituído."
```

## armadilha_diario.c

{{quiz:c4-trap-1}}

## incidente_servico.log

{{quiz:c4-incident-1}}

# Por baixo do `malloc`

- O alocador pega memória do kernel em lotes.
- O bloco pode ser maior que o pedido.
- `MALLOC_PERTURB_` suja a memória de propósito.

## ideia.md

```md
# Por baixo do `malloc`
- `malloc` é uma biblioteca: ela pede regiões ao kernel com `brk` ou `mmap` e as reparte em blocos.
- `free` devolve o bloco ao alocador, que costuma guardá-lo para o próximo pedido em vez de devolvê-lo ao sistema.
- O glibc arredonda pedidos para cima. A sobra, que `malloc_usable_size` mostra, não é sua: use o que pediu.
- A variável `MALLOC_PERTURB_` faz o glibc preencher blocos entregues e liberados com um padrão, o que expõe leituras de memória velha.
- Com o ASan quem aloca é ele, por isso este exemplo roda só com otimização.
```

## folga.c

```c
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    char* um = malloc(1);
    char* quarenta = malloc(40);
    if (um == nullptr || quarenta == nullptr) {
        return 1;
    }
    printf("1 -> %zu\n", malloc_usable_size(um));
    printf("40 -> %zu\n", malloc_usable_size(quarenta));
    free(um);
    free(quarenta);
    return 0;
}
```

```output
1 -> 24
40 -> 40
```

```notes
11 = "Um pedido de 1 byte ainda ocupa um bloco mínimo."
```
