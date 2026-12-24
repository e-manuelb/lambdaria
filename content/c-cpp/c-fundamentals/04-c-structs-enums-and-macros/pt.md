+++
title = "Structs, enums e macros"
npc = "Mestre Otto Molde"
hello = [
  "Toda peça que sai da minha forja sai de um molde. Escolha bem o molde.",
  "Vamos agrupar dados, dar nome às escolhas e vigiar o texto que o pré-processador reescreve.",
]
after = "Bem fundido. Deixe o compilador conferir o molde por você."

[techniques.c-designated-initializers]
name = "Nomear os campos que você inicializa"
desc = "`{.nome = valor}` continua certo quando entram campos ou a ordem muda; o que ficar de fora vale zero."

[techniques.c-switch-on-enum-without-default]
name = "Sem `default` num `switch` de `enum`"
desc = "Com todos os casos escritos, o `-Wswitch` aponta o switch quando o `enum` ganha um valor."

[techniques.c-static-inline-over-macros]
name = "Uma função `static inline` no lugar de macro com parâmetros"
desc = "A função avalia cada argumento uma vez e respeita a precedência; a macro só cola texto."
+++

# Structs

- Um `struct` agrupa campos.
- Um `struct` é copiado como qualquer valor.
- Um ponteiro alcança o original.

## ideia.md

```md
# Structs
- `struct Sala { int largura; int altura; };` declara um tipo, e `.` lê um campo.
- Um inicializador designado nomeia os campos: `{.largura = 4}`. Os campos não citados começam em zero.
- Atribuir um `struct` ou passá-lo a uma função copia todos os campos.
- Para alterar o original, passe o endereço com `&`; dentro da função, `->` alcança um campo pelo ponteiro.
- Veja a norma C23, "Structure and union specifiers".
```

```notes
3 = "Um inicializador sem nomes depende da ordem dos campos."
```

## sala.c

```c
#include <stdio.h>

struct Sala {
    int largura;
    int altura;
    int tochas;
};

static void alargar(struct Sala sala) { sala.largura += 1; }

static void acender(struct Sala* sala) { sala->tochas += 1; }

int main(void) {
    struct Sala saguao = {.largura = 4, .altura = 3};
    alargar(saguao);
    acender(&saguao);
    printf("%d %d %d\n", saguao.largura, saguao.altura, saguao.tochas);
    return 0;
}
```

```output
4 3 1
```

```notes
9 = "Altera uma cópia."
11 = "Altera o struct de quem chamou."
```

## incidente_tempo.log

{{quiz:c1-incident-1}}

# Enums e uniões

- Um `enum` nomeia um conjunto de valores.
- O `-Wswitch` aponta um caso que falta.
- Uma etiqueta diz qual membro da union vale.

## ideia.md

```md
# Enums e uniões
- `enum Porta { ABERTA, FECHADA };` nomeia constantes inteiras, contando de 0.
- No C23 dá para fixar o tipo de base, como em `enum Porta : uint8_t`, e o `enum` fica desse tamanho.
- O `-Wall` inclui `-Wswitch`: um `switch` sobre um `enum`, sem `default`, avisa de um valor que ele não lista.
- Uma `union` guarda os membros na mesma memória, então só um tem valor por vez.
- Uma union etiquetada é um `struct` com um `enum` que diz qual membro foi escrito; leia só esse.
- Veja a norma C23, "Enumeration specifiers".
```

```notes
4 = "Um caso `default` recebe todo valor que você não escreveu."
```

## porta.c

```c
#include <stdint.h>
#include <stdio.h>

enum Porta : uint8_t { PORTA_ABERTA, PORTA_FECHADA };

static const char* nome_porta(enum Porta porta) {
    switch (porta) {
    case PORTA_ABERTA:
        return "aberta";
    case PORTA_FECHADA:
        return "fechada";
    }
    return "?";
}

int main(void) {
    printf("%s %zu\n", nome_porta(PORTA_FECHADA), sizeof(enum Porta));
    return 0;
}
```

```output
fechada 1
```

```notes
4 = "Um byte em vez dos quatro de sempre."
```

## caso_faltando.c

```c
enum Ferramenta { FERRAMENTA_PICARETA, FERRAMENTA_CORDA, FERRAMENTA_LAMPIAO };

static int peso(enum Ferramenta ferramenta) {
    switch (ferramenta) {
    case FERRAMENTA_PICARETA:
        return 5;
    case FERRAMENTA_CORDA:
        return 2;
    }
    return 0;
}

int main(void) { return peso(FERRAMENTA_PICARETA) - 5; }
```

```output
caso_faltando.c:4:13: warning: enumeration value 'FERRAMENTA_LAMPIAO' not handled in switch [-Wswitch]
    4 |     switch (ferramenta) {
      |             ^~~~~~~~~~
caso_faltando.c:4:13: note: add missing switch cases
    4 |     switch (ferramenta) {
      |             ^
    5 |     case FERRAMENTA_PICARETA:
    6 |         return 5;
    7 |     case FERRAMENTA_CORDA:
    8 |         return 2;
    9 |     }
1 warning generated.
```

```notes
4 = "O aviso diz qual valor está sem caso."
```

## evento.c

```c
#include <stdio.h>

enum Tipo { TIPO_GOLPE, TIPO_SAQUE };

struct Evento {
    enum Tipo tipo;
    union {
        int dano;
        const char* achado;
    };
};

static void mostrar(struct Evento evento) {
    switch (evento.tipo) {
    case TIPO_GOLPE:
        printf("golpe de %d\n", evento.dano);
        break;
    case TIPO_SAQUE:
        printf("achou %s\n", evento.achado);
        break;
    }
}

int main(void) {
    mostrar((struct Evento){.tipo = TIPO_GOLPE, .dano = 7});
    mostrar((struct Evento){.tipo = TIPO_SAQUE, .achado = "uma chave"});
    return 0;
}
```

```output
golpe de 7
achou uma chave
```

```notes
7 = "Sem nome: os membros são alcançados direto pelo struct."
```

## incidente_status.log

{{quiz:c2-incident-1}}

# Macros

- Uma macro cola texto antes de compilar.
- Parênteses protegem a expressão.
- Uma função avalia uma vez.

## ideia.md

```md
# Macros
- `#define TAM 8` troca o nome pelo texto, antes de o compilador ver o código.
- Uma macro com parâmetros, como `#define NOME(x) ...`, cola o texto do argumento, não o valor.
- A precedência vale no resultado colado: ponha parênteses em cada parâmetro e no corpo todo.
- Um argumento que aparece duas vezes no corpo é avaliado duas vezes, efeitos colaterais inclusos.
- Funções `static inline` têm tipos, avaliam cada argumento uma vez e em geral são tão rápidas quanto.
- Veja a norma C23, "Macro replacement".
```

```notes
2 = "A macro não sabe nada de tipos nem de valores."
```

## dobro.c

```c
#include <stdio.h>

#define DOBRO(x) x + x
#define DOBRO_SEGURO(x) ((x) + (x))

int main(void) {
    printf("%d %d\n", 10 * DOBRO(3), 10 * DOBRO_SEGURO(3));
    return 0;
}
```

```output
33 60
```

```notes
3 = "`10 * DOBRO(3)` vira `10 * 3 + 3`."
```

## dados.c

```c
#include <stdio.h>

#define QUADRADO(x) ((x) * (x))

static inline int quadrado(int x) { return x * x; }

static int jogadas = 0;

static int jogar(void) {
    jogadas += 1;
    return 4;
}

int main(void) {
    int a = QUADRADO(jogar());
    printf("%d depois de %d jogadas\n", a, jogadas);
    int b = quadrado(jogar());
    printf("%d depois de %d jogadas\n", b, jogadas);
    return 0;
}
```

```output
16 depois de 2 jogadas
16 depois de 3 jogadas
```

```notes
15 = "A chamada é colada duas vezes, então roda duas vezes."
```

## armadilha_ladrilhos.c

{{quiz:c3-trap-1}}

## incidente_dano.log

{{quiz:c3-incident-1}}

# Conferindo o formato

- `typedef` dá outro nome a um tipo.
- `static_assert` confere na compilação.
- O compilador pode deixar espaços.

## ideia.md

```md
# Conferindo o formato
- `typedef` cria um nome novo para um tipo, não um tipo novo.
- `static_assert(condicao, "mensagem")` para a compilação quando a condição é falsa.
- O compilador deixa lacunas (padding) para cada campo cair no seu alinhamento, então um `struct` pode ser maior que a soma dos campos.
- `offsetof(Tipo, campo)`, de `<stddef.h>`, diz onde o campo começa, em bytes.
- Veja a norma C23, "Static assertions". A ilha 8 vai fundo no formato em memória.
```

```notes
2 = "Não custa nada com o programa rodando."
```

## formato.c

```c
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t nivel;
    uint32_t ouro;
    uint8_t vidas;
} Jogo;

static_assert(sizeof(Jogo) == 12, "o formato do jogo mudou");

int main(void) {
    printf("tamanho %zu\n", sizeof(Jogo));
    printf("posicoes %zu %zu %zu\n", offsetof(Jogo, nivel), offsetof(Jogo, ouro),
           offsetof(Jogo, vidas));
    return 0;
}
```

```output
tamanho 12
posicoes 0 4 8
```

```notes
11 = "Protege um formato do qual outro código depende."
```

# Extra: X-macros

- Uma lista, várias expansões.
- Use macros com parcimônia.

## ideia.md

```md
# Extra: X-macros
- Uma lista escrita como `#define LISTA X(A) X(B)` pode ser expandida de várias formas.
- Defina `X` logo antes de usar a lista e faça `#undef` logo depois.
- Numa macro, `#nome` transforma o texto do argumento em string.
- A lista é a fonte única: um `enum` e a tabela de nomes não se desencontram.
- Deixe isso para tabelas assim; na maior parte do código uma função ou um vetor é mais claro.
```

```notes
2 = "O `#undef` deixa a próxima expansão definir `X` de novo."
```

## cores.c

```c
#include <stdio.h>

#define CORES X(VERMELHO) X(VERDE) X(AZUL)

#define X(nome) nome,
enum Cor { CORES };
#undef X

#define X(nome) #nome,
static const char* nomes_cores[] = {CORES};
#undef X

int main(void) {
    printf("%d %s\n", VERDE, nomes_cores[VERDE]);
    return 0;
}
```

```output
1 VERDE
```

```notes
3 = "O único lugar onde se acrescenta uma cor."
```
