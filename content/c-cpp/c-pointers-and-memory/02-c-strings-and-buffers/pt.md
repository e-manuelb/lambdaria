+++
title = "Strings e buffers"
npc = "Mestra Lia Cordel"
hello = [
  "Uma string em C é um cordão com um nó no fim. Sem o nó, ninguém sabe onde parar.",
  "Vamos medir o cordão antes de enrolar no carretel.",
]
after = "Bem amarrado. Antes de copiar, pergunte se cabe."

[techniques.c-snprintf-and-check-truncation]
name = "`snprintf` e cheque o corte"
desc = "Monte texto com o tamanho do buffer e compare o retorno com esse tamanho antes de usar o resultado."

[techniques.c-never-a-user-string-as-format]
name = "Nunca uma string do usuário como formato"
desc = "O formato é sempre um literal seu; o que vem de fora entra como argumento de `%s`."

[techniques.c-memmove-for-overlapping-regions]
name = "`memmove` quando as regiões podem se sobrepor"
desc = "Deslocar dados dentro do mesmo buffer pede `memmove`; `memcpy` só vale para áreas separadas."

+++

# O que é uma string

- É um array de `char` terminado em `'\0'`.
- `strlen` anda até esse byte.
- O terminador ocupa lugar.

## ideia.md

```md
# O que é uma string
- Uma string é uma sequência de `char` com um byte zero, `'\0'`, marcando o fim.
- O literal `"ping"` ocupa 5 bytes: quatro letras e o terminador.
- `strlen` conta os bytes antes do `'\0'`, andando um por um. Chamá-la em cada volta de um laço repete essa caminhada.
- `sizeof` de um array de `char` mede o array, inclusive o que sobra depois do terminador.
- A mesma ideia no Rust é o `String`, que guarda o comprimento em vez de um terminador.
```

## medida.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char palavra[] = "torre";
    printf("%zu %zu\n", strlen(palavra), sizeof palavra);
    palavra[2] = '\0';
    printf("%s %zu\n", palavra, strlen(palavra));
    return 0;
}
```

```output
5 6
to 2
```

```notes
7 = "Um zero no meio encurta a string, não o array."
```

# Estouro de buffer

- `strcpy` não sabe o tamanho do destino.
- `strncpy` pode deixar sem terminador.
- O ASan mostra o estouro.

## ideia.md

```md
# Estouro de buffer
- `strcpy(dst, src)` copia até o `'\0'` de `src`, caiba ou não em `dst`.
- `strcat` procura o fim de `dst` e continua dali, com o mesmo risco.
- `strncpy` limita os bytes, mas não escreve o `'\0'` quando a origem não cabe: o resultado não é uma string.
- O destino precisa de `strlen(src) + 1` bytes.
- Veja o SEI CERT C, `STR31-C`.
```

## apertado.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char sigla[4];
    const char* nome = "dragao";
    printf("copiando\n");
    strcpy(sigla, nome);
    printf("%s\n", sigla);
    return 0;
}
```

```output
copiando
=================================================================
==N==ERROR: AddressSanitizer: stack-buffer-overflow on address 0x0 at pc 0x0 bp 0x0 sp 0x0
WRITE of size 7 at 0x0 thread T0
    #0 0x0 in strcpy /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:642:5
    #1 0x0 in main apertado.c:8:5
    ...

Address 0x0 is located in stack of thread T0 at offset 36 in frame
    #0 0x0 in main apertado.c:4

  This frame has 1 object(s):
    [32, 36) 'sigla' (line 5) <== Memory access at offset 36 overflows this variable
HINT: this may be a false positive if your program uses some custom stack unwind mechanism, swapcontext or vfork
      (longjmp and C++ exceptions *are* supported)
SUMMARY: AddressSanitizer: stack-buffer-overflow apertado.c:8:5 in main
```

```notes
8 = "Sete bytes num espaço de quatro."
```

## sem_fim.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char sigla[4];
    strncpy(sigla, "dragao", sizeof sigla);
    bool terminada = memchr(sigla, '\0', sizeof sigla) != nullptr;
    printf("tem fim: %d\n", terminada);
    return 0;
}
```

```output
tem fim: 0
```

```notes
7 = "`memchr` procura o zero só dentro dos quatro bytes."
```

## armadilha_usuario.c

{{quiz:c2-trap-1}}

## incidente_cabecalho.log

{{quiz:c2-incident-1}}

# `snprintf` e o corte

- Recebe o tamanho do destino.
- Devolve quanto o texto inteiro pediria.
- Compare antes de confiar.

## ideia.md

```md
# `snprintf` e o corte
- `snprintf(dst, n, ...)` escreve no máximo `n - 1` caracteres e sempre fecha com `'\0'` quando `n` é maior que zero.
- O retorno é o comprimento que o texto completo teria, sem contar o terminador; é negativo em caso de erro.
- Houve corte quando o retorno é maior ou igual a `n`.
- Texto cortado é outro texto: um caminho ou um comando pela metade aponta para outra coisa.
- Veja o cppreference, "snprintf".
```

## rotulo.c

```c
#include <stdio.h>

int main(void) {
    char rotulo[10];
    int preciso = snprintf(rotulo, sizeof rotulo, "%s-%d", "server", 12345);
    bool cortou = preciso >= (int)sizeof rotulo;
    printf("%s pedia=%d cortou=%d\n", rotulo, preciso, cortou);
    return 0;
}
```

```output
server-12 pedia=12 cortou=1
```

```notes
5 = "Doze caracteres pedidos, nove guardados."
```

## incidente_limpeza.log

{{quiz:c3-incident-1}}

# Cópias, tamanhos e formatos

- `memmove` aceita sobreposição.
- Tamanho vindo de fora se confere.
- O formato é sempre um literal.

## ideia.md

```md
# Cópias, tamanhos e formatos
- `memcpy(dst, src, n)` exige áreas que não se sobrepõem; se houver sobreposição, o comportamento é indefinido.
- `memmove` faz a mesma cópia e funciona também quando as áreas se cruzam.
- Um comprimento lido da entrada é conferido contra o destino antes de qualquer cópia.
- `printf(texto)` usa `texto` como formato: cada `%` dentro dele vira uma ordem, e `%p` ou `%s` leem o que não foi passado.
- Escreva `printf("%s", texto)`. O aviso `-Wformat-security` aponta o erro.
- Veja o SEI CERT C, `FIO30-C`, e o cppreference, "memmove".
```

## deslocar.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    char fila[] = "abcdef";
    memmove(fila + 2, fila, 4);
    printf("%s\n", fila);
    return 0;
}
```

```output
ababcd
```

```notes
6 = "Origem e destino se cruzam em dois bytes."
```

## aviso_formato.c

```c
#include <stdio.h>

static void registrar(const char* mensagem) { printf(mensagem); }

int main(void) {
    registrar("pronto\n");
    return 0;
}
```

```output
aviso_formato.c:3:54: warning: format string is not a string literal (potentially insecure) [-Wformat-security]
    3 | static void registrar(const char* mensagem) { printf(mensagem); }
      |                                                      ^~~~~~~~
aviso_formato.c:3:54: note: treat the string as an argument to avoid this
    3 | static void registrar(const char* mensagem) { printf(mensagem); }
      |                                                      ^
      |                                                      "%s",
1 warning generated.
```

```notes
3 = "Funciona com este texto, e é um convite para o próximo."
```

## incidente_apelido.log

{{quiz:c4-incident-1}}

# Bytes e letras

- `char` é um byte, não uma letra.
- Em UTF-8, uma letra pode ter vários.
- Cortar por byte pode partir uma letra.

## ideia.md

```md
# Bytes e letras
- Em UTF-8, um caractere ASCII ocupa 1 byte; os outros ocupam de 2 a 4.
- `strlen` devolve bytes, não letras.
- Os bytes de continuação começam com os bits `10`; contar os demais conta os pontos de código.
- Em C o código pode escrever esses bytes com `\xNN`, o que mantém o arquivo em ASCII.
```

## letras.c

```c
#include <stdio.h>
#include <string.h>

int main(void) {
    const char* nome = "Jo\xc3\xa3o";
    int letras = 0;
    for (const char* p = nome; *p != '\0'; p++) {
        if ((*p & 0xC0) != 0x80) {
            letras++;
        }
    }
    printf("%zu bytes, %d letras\n", strlen(nome), letras);
    return 0;
}
```

```output
5 bytes, 4 letras
```

```notes
8 = "Só conta o byte que começa um caractere."
```
