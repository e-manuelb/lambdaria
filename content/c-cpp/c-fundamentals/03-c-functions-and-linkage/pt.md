+++
title = "Funções, headers e ligação"
npc = "Mestra Lia Passagem"
hello = [
  "Toda ponte aqui tem duas pontas: quem chama e quem responde.",
  "Vamos ver o que passa entre elas, e quais nomes os outros arquivos podem enxergar.",
]
after = "Boa travessia. Mostre aos vizinhos só o que eles precisam."

[techniques.c-unsigned-only-for-bits-and-sizes]
name = "Sem sinal só para bits e tamanhos"
desc = "Uma quantidade que entra em conta, ou que pode receber um negativo, tem sinal: `unsigned` transforma -1 num número enorme sem avisar."

[techniques.c-declare-once-in-a-header]
name = "Declarar uma vez, num header que os dois lados incluem"
desc = "Não copie uma declaração à mão: o arquivo que define e os que chamam incluem o mesmo `.h`, e o compilador consegue conferir."

[techniques.c-static-for-file-private]
name = "`static` no que só este arquivo usa"
desc = "Uma função auxiliar ou variável privada de um `.c` leva `static`, e nenhum outro arquivo a vê nem colide com ela."
+++

# Funções e argumentos

- Uma função é declarada antes do uso.
- Os argumentos passam por valor.
- Cada argumento é convertido para o tipo do parâmetro.

## ideia.md

```md
# Funções e argumentos
- Um protótipo, como `int dobro(int n);`, dá o nome, os tipos dos parâmetros e o tipo do retorno, antes da primeira chamada.
- `void` como tipo de retorno quer dizer que nada volta.
- O parâmetro é uma cópia: alterá-lo não altera a variável de quem chamou. Para devolver um resultado, use `return`.
- O valor passado é convertido para o tipo do parâmetro, muitas vezes em silêncio: um `double` perde a fração, e um negativo num `unsigned` vira um número enorme.
- Por isso, use um tipo com sinal para quantidades e deixe `unsigned` para máscaras de bits e tamanhos.
- Veja o cppreference, "Function declarators".
```

```notes
4 = "`-Wall -Wextra` não avisa de toda conversão."
```

## por_valor.c

```c
#include <stdio.h>

static int dobrado(int moedas);

int main(void) {
    int bolsa = 25;
    int maior = dobrado(bolsa);
    printf("bolsa %d, resultado %d\n", bolsa, maior);
    return 0;
}

static int dobrado(int moedas) {
    moedas = moedas * 2;
    return moedas;
}
```

```output
bolsa 25, resultado 50
```

```notes
3 = "O protótipo deixa a `main` chamar uma função definida mais abaixo."
13 = "Altera só a cópia."
```

## conversao.c

```c
#include <stdio.h>

static void mostrar_andar(int andar) { printf("andar %d\n", andar); }

static void mostrar_mascara(unsigned mascara) { printf("porta aberta: %u\n", mascara & 1u); }

int main(void) {
    double altura = 3.9;
    mostrar_andar(altura);
    mostrar_mascara(5u);
    return 0;
}
```

```output
andar 3
porta aberta: 1
```

```notes
9 = "3.9 vira 3 na entrada."
5 = "Máscara de bits é um uso natural de `unsigned`."
```

# Headers

- Um `.h` guarda declarações.
- Um `.c` guarda definições.
- A guarda de inclusão evita uma segunda cópia.

## ideia.md

```md
# Headers
- Uma declaração diz que um nome existe; uma definição o cria. Um nome tem uma definição no programa inteiro.
- O `.h` leva os protótipos; o `.c` correspondente define as funções e inclui o próprio header.
- `#include "arquivo.h"` cola o texto de um arquivo seu; `<...>` é para headers do sistema.
- Uma guarda de inclusão (`#ifndef`, `#define`, `#endif`) ou `#pragma once` deixa vazia uma segunda colagem do mesmo header.
- O compilador vê um `.c` por vez: só conhece o que aquele arquivo e os headers dele dizem.
- Veja a norma C23, "Linkages of identifiers".
```

```notes
4 = "`#pragma once` não está na norma, mas os compiladores comuns aceitam."
```

## ingresso.h

```c
#ifndef INGRESSO_H
#define INGRESSO_H

int preco_ingresso(int idade);

#endif
```

```notes
1 = "Se o nome já foi definido, tudo até o `#endif` é pulado."
```

## ingresso.c

```c
#include "ingresso.h"

int preco_ingresso(int idade) { return idade < 12 ? 5 : 10; }
```

```notes
1 = "Incluir o próprio header deixa o compilador comparar os dois."
```

## armadilha_prototipo.c

{{quiz:c2-trap-1}}

# Ligação

- `static` guarda o nome dentro do arquivo.
- `extern` aponta para uma definição de fora.
- O linker junta os nomes.

## ideia.md

```md
# Ligação
- Por padrão, uma função e uma variável global têm ligação externa: qualquer `.c` do programa pode usá-las.
- Com `static` na frente, o nome pertence só àquele arquivo.
- `extern int total;` declara uma variável definida em algum arquivo; não reserva espaço.
- Um nome declarado que nenhum objeto define dá `undefined reference` na ligação. Duas definições do mesmo nome dão `multiple definition`.
- Veja o cppreference, "Storage-class specifiers".
- Veja no Lambdaria: compare o `pub` e os módulos em `crates/shared/src/lib.rs`, onde nada é público sem dizer.
```

```notes
3 = "Sem `static`, uma função auxiliar fica visível ao programa todo."
```

## visitas.c

```c
#include <stdio.h>

static int visitas = 0;

static void entrar(void) { visitas += 1; }

int main(void) {
    entrar();
    entrar();
    printf("visitas: %d\n", visitas);
    return 0;
}
```

```output
visitas: 2
```

```notes
3 = "Só este arquivo alcança `visitas`."
```

## sem_definicao.c

```c
int imposto_de(int preco);

int main(void) { return imposto_de(100); }
```

```output
/usr/bin/ld: sem_definicao.o: in function `main':
sem_definicao.c:(.text+0x15): undefined reference to `imposto_de'
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

```notes
1 = "O compilador aceita a promessa; o linker pergunta quem a cumpre."
```

## incidente_config.log

{{quiz:c3-incident-1}}

## incidente_auxiliar.log

{{quiz:c3-incident-2}}

# Locais `static` e a pilha

- Uma local `static` dura a execução toda.
- Cada chamada ganha um quadro novo.
- A recursão precisa de uma parada.

## ideia.md

```md
# Locais `static` e a pilha
- Uma variável local comum nasce na chamada e morre no retorno.
- Uma local `static` é inicializada uma vez só e guarda o valor de uma chamada para a outra.
- Cada chamada ocupa um quadro na pilha, com os parâmetros e as locais.
- Uma função pode chamar a si mesma (recursão). Todo caminho precisa chegar a um caso que retorna sem chamar de novo.
- A pilha é limitada: uma recursão funda demais derruba o programa.
- Veja a norma C23, "Function calls".
```

```notes
3 = "O escopo continua sendo a função: fora dela, o nome não existe."
```

## serie.c

```c
#include <stdio.h>

static int proxima_serie(void) {
    static int serie = 500;
    serie += 1;
    return serie;
}

int main(void) {
    printf("%d\n", proxima_serie());
    printf("%d\n", proxima_serie());
    return 0;
}
```

```output
501
502
```

```notes
4 = "Acontece uma vez, não a cada chamada."
```

## fatorial.c

```c
#include <stdio.h>

static long fatorial(int n) {
    if (n <= 1) {
        return 1;
    }
    return n * fatorial(n - 1);
}

int main(void) {
    printf("%ld\n", fatorial(5));
    return 0;
}
```

```output
120
```

```notes
4 = "O caso que para a recursão."
```

## incidente_total.log

{{quiz:c4-incident-1}}

# Extra: sem namespaces

- C tem um só conjunto de nomes externos.
- Um prefixo faz o serviço.

## ideia.md

```md
# Extra: sem namespaces
- C não tem namespaces: todos os nomes externos do programa dividem um conjunto só, bibliotecas inclusas.
- A convenção é um prefixo do módulo, como `pedido_total` e `pedido_somar`.
- Um nome privado do arquivo dispensa prefixo, mas um curto e claro ainda ajuda.
- Veja no Lambdaria: compare os módulos de `crates/shared/src/lib.rs`, que separam nomes iguais em Rust.
```

```notes
2 = "O prefixo também diz ao leitor onde procurar."
```

## pedido.c

```c
#include <stdio.h>

static int pedido_total(int itens) { return itens * 7; }

static int carrinho_total(int itens) { return itens * 7 + 3; }

int main(void) {
    printf("%d %d\n", pedido_total(2), carrinho_total(2));
    return 0;
}
```

```output
14 17
```

```notes
3 = "O prefixo diz de qual módulo é cada total."
```
