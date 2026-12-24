+++
title = "Comportamento indefinido"
npc = "Mestra Ísis Névoa"
hello = [
  "Na névoa, o mapa não promete nada. Quem pisa fora dele não pode reclamar do chão.",
  "Vamos acender as lanternas antes de andar.",
]
after = "A névoa continua lá; agora você sabe onde ela começa."

[techniques.c-overflow-checked-size-computations]
name = "Tamanhos calculados com checagem de estouro"
desc = "Antes de alocar ou indexar, calcule o tamanho com `ckd_mul` ou compare sem somar, e recuse o que não couber."

[techniques.c-run-tests-under-asan-and-ubsan]
name = "Rode os testes com ASan e UBSan"
desc = "Os sanitizers transformam o erro silencioso em relatório, mas só no código que os testes executam."

[techniques.c-nullptr-after-free]
name = "`nullptr` depois do `free` quando o ponteiro continua vivo"
desc = "Um ponteiro de longa vida não deve guardar o endereço de um bloco morto."

+++

# Três jeitos de não definir

- Definido pela implementação: documentado.
- Não especificado: uma entre várias opções.
- Indefinido: sem garantia alguma.

## ideia.md

```md
# Três jeitos de não definir
- Definido pela implementação: cada compilador e plataforma escolhe e documenta, como o `char` com ou sem sinal.
- Não especificado: há algumas opções válidas e não se promete qual, como a ordem de avaliação dos argumentos de uma chamada.
- Indefinido (UB): o padrão não exige nada; o programa inteiro perde as garantias.
- Só o primeiro pode ser consultado num manual e usado com segurança.
- Veja o C23, "Terms and definitions", e o SEI CERT C, `MSC15-C`.
```

## escolhas.c

```c
#include <limits.h>
#include <stdio.h>

int main(void) {
    printf("char com sinal: %d\n", CHAR_MIN < 0);
    printf("-8 >> 1 = %d\n", -8 >> 1);
    printf("int: %zu bytes\n", sizeof(int));
    return 0;
}
```

```output
char com sinal: 1
-8 >> 1 = -4
int: 4 bytes
```

```notes
6 = "Valores desta máquina e deste compilador, documentados por eles."
```

# O compilador conta com você

- O otimizador assume que não há UB.
- Um teste pode sumir.
- O sanitizer mostra a causa.

## ideia.md

```md
# O compilador conta com você
- Ao otimizar, o compilador pode supor que o programa nunca faz UB e simplificar a partir disso.
- Como estourar um `int` é UB, `x + 1 > x` pode virar simplesmente `true`.
- O mesmo código pode se comportar de um jeito sem otimização e de outro com `-O2`.
- Rodar com os sanitizers mostra a operação que o padrão não define.
- Uma leitura de `volatile` impede o compilador de descobrir o valor antes da execução.
```

## otimizado.c

```c
#include <limits.h>
#include <stdio.h>

static bool ha_espaco(int usado) { return usado + 1 > usado; }

int main(void) {
    volatile int fonte = INT_MAX;
    printf("%d\n", ha_espaco(fonte));
    return 0;
}
```

```output
1
```

```notes
4 = "Com `-O2` sai 1, mesmo no maior `int`."
```

## vigiado.c

```c
#include <limits.h>
#include <stdio.h>

static bool ha_espaco(int usado) { return usado + 1 > usado; }

int main(void) {
    volatile int fonte = INT_MAX;
    printf("%d\n", ha_espaco(fonte));
    return 0;
}
```

```output
vigiado.c:4:49: runtime error: signed integer overflow: 2147483647 + 1 cannot be represented in type 'int'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior vigiado.c:4:49
```

```notes
4 = "O mesmo programa, agora com o sanitizer apontando a soma."
```

## armadilha_copia.c

{{quiz:c2-trap-1}}

## incidente_versao.log

{{quiz:c2-incident-1}}

# Sem valor e com o tipo errado

- Ler uma local sem valor é erro.
- `-Wall` acha muitos casos.
- Releia bytes com `memcpy`.

## ideia.md

```md
# Sem valor e com o tipo errado
- Uma variável local ou um bloco de `malloc` começa sem valor definido; lê-lo antes de escrever é um defeito.
- Quando o caminho sem escrita é visível, o clang avisa.
- Strict aliasing: um objeto só pode ser acessado pelo seu próprio tipo (ou por um tipo de caractere). Converter o ponteiro para outro tipo e ler é UB.
- Para ver os bytes de um valor como outro tipo, copie com `memcpy`.
```

## aviso_valor.c

```c
static int bonus(int nivel) {
    int extra;
    if (nivel > 10) {
        extra = 5;
    }
    return extra;
}

int main(void) { return bonus(20) - 5; }
```

```output
aviso_valor.c:3:9: warning: variable 'extra' is used uninitialized whenever 'if' condition is false [-Wsometimes-uninitialized]
    3 |     if (nivel > 10) {
      |         ^~~~~~~~~~
aviso_valor.c:6:12: note: uninitialized use occurs here
    6 |     return extra;
      |            ^~~~~
aviso_valor.c:3:5: note: remove the 'if' if its condition is always true
    3 |     if (nivel > 10) {
      |     ^~~~~~~~~~~~~~~
aviso_valor.c:2:14: note: initialize the variable 'extra' to silence this warning
    2 |     int extra;
      |              ^
      |               = 0
1 warning generated.
```

```notes
3 = "Com `nivel` 10 ou menos, `extra` nunca recebe valor."
```

## padrao_bits.c

```c
#include <stdint.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    float preco = 1.5f;
    uint32_t bits = 0;
    memcpy(&bits, &preco, sizeof bits);
    printf("%08x\n", bits);
    return 0;
}
```

```output
3fc00000
```

```notes
8 = "A cópia byte a byte é permitida para qualquer tipo."
```

# Ordem e endereços mortos

- Modificar e usar sem ordem é UB.
- Há aviso para os casos visíveis.
- Ponteiro liberado vira `nullptr`.

## ideia.md

```md
# Ordem e endereços mortos
- Modificar uma variável e usá-la na mesma expressão sem ordem definida entre os dois é UB: `seats[turn] = turn++`.
- O clang avisa com `-Wunsequenced`. Separe em duas instruções.
- O MemorySanitizer é outra ferramenta do clang, voltada a leituras de memória não inicializada, que o ASan não relata.
- Depois de `free`, um ponteiro que continua vivo, como um campo ou uma global, recebe `nullptr`: o teste seguinte funciona e um segundo `free` não faz nada.
```

## aviso_ordem.c

```c
int main(void) {
    int vez = 0;
    int lugares[4] = {0};
    lugares[vez] = vez++;
    return lugares[0];
}
```

```output
aviso_ordem.c:4:23: warning: unsequenced modification and access to 'vez' [-Wunsequenced]
    4 |     lugares[vez] = vez++;
      |             ~~~       ^
1 warning generated.
```

```notes
4 = "Qual valor de `vez` escolhe a posição? O padrão não diz."
```

## sessao.c

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char* ficha = nullptr;

static void encerrar(void) {
    free(ficha);
    ficha = nullptr;
}

int main(void) {
    ficha = strdup("ana-42");
    encerrar();
    encerrar();
    printf("aberta: %d\n", ficha != nullptr);
    return 0;
}
```

```output
aberta: 0
```

```notes
9 = "A global deixa de apontar para o bloco morto."
```

## incidente_sessao.log

{{quiz:c4-incident-1}}

# Por que existe, e a rede

- UB deixa o compilador ir rápido.
- Sanitizers só veem o que roda.
- Produção pode ter defesas extras.

## ideia.md

```md
# Por que existe, e a rede
- O UB existe para que o C rode em máquinas muito diferentes e o compilador otimize sem checar cada operação.
- ASan e UBSan conferem a execução: o que os testes não executam não é conferido.
- Compilações endurecidas acrescentam defesas em produção, como `-D_FORTIFY_SOURCE=3` e `-fstack-protector-strong`.
- Essas defesas reduzem o estrago; não corrigem o defeito.
```

## deslocamento.c

```c
#include <stdio.h>

static int marcador(int bit) { return 1 << bit; }

int main(void) {
    printf("%d\n", marcador(3));
    printf("%d\n", marcador(40));
    return 0;
}
```

```output
8
deslocamento.c:3:41: runtime error: shift exponent 40 is too large for 32-bit type 'int'
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior deslocamento.c:3:41
```

```notes
3 = "Só a chamada com 40 passa do limite, e só ela gera relatório."
```

## incidente_aviso.log

{{quiz:c5-incident-1}}
