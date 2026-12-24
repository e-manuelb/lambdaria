+++
title = "Do arquivo-fonte ao programa"
npc = "Mestre Bento Alicerce"
hello = [
  "Bem-vindo à obra. Aqui nada fica de pé sem antes passar pelo compilador.",
  "Vamos levantar o primeiro programa e aprender a ler o que o compilador responde.",
]
after = "Boa fundação. Quando o compilador reclamar, comece pela primeira reclamação."

[techniques.c-fix-first-diagnostic-first]
name = "Leia o primeiro diagnóstico primeiro"
desc = "Corrija a primeira mensagem do compilador e compile de novo: as seguintes muitas vezes nascem da mesma causa."

[techniques.c-errors-to-stderr-nonzero-exit]
name = "Erros no stderr, com código de saída diferente de zero"
desc = "Uma falha escreve em `stderr` e termina com código diferente de zero. Assim quem chamou o programa fica sabendo."

[techniques.c-warnings-on-and-fixed]
name = "Compile com `-Wall -Wextra` e corrija todo aviso"
desc = "Ligue os avisos desde o primeiro dia e não deixe nenhum acumular: um aviso ignorado esconde o próximo."
+++

# Um programa em C

- A execução começa em `int main(void)`.
- `#include <stdio.h>` traz a declaração de `printf`.
- O valor de `return` em `main` é o código de saída.

## ideia.md

```md
# Um programa em C
- `#include <stdio.h>` declara as funções de entrada e saída, como `printf`.
- A execução começa em `int main(void)`. O `void` diz que ela não recebe parâmetros.
- `printf` escreve um texto. Cada `%d` é trocado pelo próximo argumento inteiro.
- `printf` não pula linha sozinho: quem pula é o `\n`.
- `return` em `main` encerra o programa. O número vira o código de saída, e 0 quer dizer sucesso.
- Chegar ao `}` final de `main` sem `return` equivale a `return 0;`.
- Veja o cppreference, "Main function" e "printf, fprintf".
- Veja no Lambdaria: não há código C. Compare `crates/server/src/main.rs`, o ponto de entrada em Rust.
```

```notes
2 = "Sem o `include`, o compilador não conhece `printf` e recusa a chamada."
6 = "O shell e os scripts leem esse número para decidir se continuam."
```

## primeiro.c

```c
#include <stdio.h>

int main(void) {
    printf("Bem-vindo, Lambdaria!\n");
    printf("2 + 3 = %d\n", 2 + 3);
    return 0;
}
```

```output
Bem-vindo, Lambdaria!
2 + 3 = 5
```

```notes
3 = "Todo programa tem exatamente uma função `main`."
5 = "O primeiro argumento é o texto com `%d`; o segundo é o valor que entra no lugar."
```

## fim_do_main.c

```c
#include <stdio.h>

int main(void) {
    printf("portao ");
    printf("aberto\n");
    return 0;
    printf("portao fechado\n");
}
```

```output
portao aberto
```

```notes
5 = "Os dois textos saem na mesma linha, porque só o segundo tem `\n`."
7 = "Nunca executa: o programa já terminou no `return`."
```

# O comando padrão

- A trilha compila e roda com um só comando.
- Os avisos e os sanitizers ficam sempre ligados.
- `&&` só roda o programa se a compilação der certo.

## ideia.md

```md
# O comando padrão
- O comando é `clang -std=c23 -Wall -Wextra -g -fsanitize=address,undefined -o app divisao.c && ./app`.
- `clang` é o compilador, e `-std=c23` escolhe a versão da linguagem.
- `-Wall -Wextra` liga um conjunto grande de avisos. Apesar do nome, não são todos.
- `-g` guarda no programa os nomes de arquivo e as linhas, para os relatórios.
- `-fsanitize=address,undefined` insere checagens de erros de memória, que encerram o programa, e de comportamento indefinido (undefined behavior, UB), que é relatado e pode seguir. Estas lições rodam com `UBSAN_OPTIONS=halt_on_error=1`, que para no primeiro relatório.
- `-o app` dá o nome do executável, e `./app` o roda.
- `&&` só executa o lado direito se o esquerdo terminar com código 0.
- Veja o manual do usuário do Clang, "Clang Compiler User's Manual".
```

```notes
4 = "Sem avisos ligados, o compilador aceita calado muita coisa suspeita."
6 = "As checagens deixam o programa mais lento, e servem para achar erros durante o desenvolvimento."
```

```panel
kind = "table"
title = "O comando, parte por parte"
header = ["Parte", "Para quê"]
rows = [
  ["`-std=c23`", "versão da linguagem"],
  ["`-Wall -Wextra`", "avisos"],
  ["`-g`", "arquivo e linha nos relatórios"],
  ["`-fsanitize=address,undefined`", "checagens na execução"],
  ["`-o app`", "nome do executável"],
]
```

## divisao.c

```c
#include <stdio.h>

int main(void) {
    int moedas = 100;
    int jogadores = 0;
    printf("dividindo %d moedas\n", moedas);
    printf("cada um leva %d\n", moedas / jogadores);
    return 0;
}
```

```output
dividindo 100 moedas
divisao.c:7:40: runtime error: division by zero
SUMMARY: UndefinedBehaviorSanitizer: undefined-behavior divisao.c:7:40
```

```notes
7 = "Dividir um inteiro por zero é UB. O sanitizer aponta a linha e a coluna, e o `halt_on_error=1` para o programa ali."
```

# O compilador ensina

- Um diagnóstico diz o arquivo, a linha, a coluna e o motivo.
- Um `error` impede o executável; um `warning`, não.
- Comece sempre pelo primeiro.

## ideia.md

```md
# O compilador ensina
- O formato é `arquivo:linha:coluna: error: motivo`, seguido do trecho e de um `^` no ponto exato.
- Leia o primeiro diagnóstico primeiro: um só deslize pode gerar vários outros abaixo dele.
- Um nome que não foi declarado dá `use of undeclared identifier`.
- Em C23, chamar uma função sem declaração antes é erro.
- Um `warning` deixa o programa ser gerado, mas quase sempre aponta um engano real. Corrija todos.
- Veja o manual do usuário do Clang, "Clang Compiler User's Manual".
```

```notes
2 = "Muitas vezes a causa está um pouco antes do ponto marcado, como no fim da linha anterior."
6 = "Se você deixa um aviso ficar, logo não percebe o próximo que aparece."
```

## falta_ponto_e_virgula.c

```c
int main(void) {
    int vida = 10
    return vida;
}
```

```output
falta_ponto_e_virgula.c:2:18: error: expected ';' at end of declaration
    2 |     int vida = 10
      |                  ^
      |                  ;
1 error generated.
```

```notes
2 = "Falta o `;`. O `^` aparece logo depois do `10`."
```

## sobra.c

```c
int main(void) {
    int vida = 10;
    int bonus = 5;
    return vida - 10;
}
```

```output
sobra.c:3:9: warning: unused variable 'bonus' [-Wunused-variable]
    3 |     int bonus = 5;
      |         ^~~~~
1 warning generated.
```

```notes
3 = "Declarado e nunca usado: o programa é gerado, e o aviso mostra a sobra."
```

## armadilha_condicao.c

{{quiz:c3-trap-1}}

## incidente_include.log

{{quiz:c3-incident-1}}

# Saídas e códigos de saída

- Resultado vai para `stdout`; erro vai para `stderr`.
- Falhou: termine com um código diferente de zero.
- `exit` encerra o programa de qualquer função.

## ideia.md

```md
# Saídas e códigos de saída
- `printf` escreve em `stdout`. `fprintf(stderr, ...)` escreve em `stderr`, o canal de erros e logs.
- Redirecionar `stdout` para um arquivo não leva o `stderr` junto.
- `return 1;` em `main` avisa que algo falhou. `<stdlib.h>` define `EXIT_FAILURE` e `EXIT_SUCCESS`.
- `exit(codigo)`, de `<stdlib.h>`, encerra na hora, de qualquer função: o resto dela e de quem a chamou não roda.
- Antes de sair, `exit` ainda descarrega o texto pendente de `stdout`.
- Veja o cppreference, "printf, fprintf".
- Veja no Lambdaria: compare `cargo clippy -- -D warnings` em `.github/workflows/ci.yml`, onde um aviso de Rust reprova o CI.
```

```notes
3 = "Um `|` ou um `>` leva só o `stdout`."
5 = "Use `exit` com parcimônia: quem chamou a função não tem chance de reagir."
```

## falha.c

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    printf("abrindo o cofre\n");
    fprintf(stderr, "erro: chave ausente\n");
    return EXIT_FAILURE;
}
```

```output
abrindo o cofre
exit status 1
```

```notes
6 = "Vai para `stderr`, por isso não aparece na saída acima, que é o `stdout`."
7 = "Nesta trilha, `EXIT_FAILURE` vale 1, e a última linha mostra o código."
```

## sair.c

```c
#include <stdio.h>
#include <stdlib.h>

static void conferir_nivel(int nivel) {
    if (nivel < 1) {
        exit(2);
    }
    printf("nivel %d aceito\n", nivel);
}

int main(void) {
    conferir_nivel(4);
    conferir_nivel(0);
    printf("fim\n");
    return 0;
}
```

```output
nivel 4 aceito
exit status 2
```

```notes
6 = "O programa acaba aqui. `main` nunca chega a escrever `fim`."
```

## armadilha_saida.c

{{quiz:c4-trap-1}}

## incidente_cron.log

{{quiz:c4-incident-1}}

# Extra: as etapas da construção

- Um comando só esconde quatro etapas.
- Cada etapa pode falhar por um motivo próprio.

## ideia.md

```md
# As etapas da construção
- Pré-processamento: cuida das linhas que começam com `#`, e o `include` vira o texto do header.
- Compilação: transforma esse texto em assembly, e é aqui que saem os erros de sintaxe e de tipo.
- Montagem: transforma o assembly em um arquivo objeto, com código de máquina.
- Ligação: o linker junta os objetos e as bibliotecas e resolve cada função usada.
- `-E` para após o pré-processador, `-S` para no assembly e `-c` para no objeto.
- Um programa de vários arquivos compila cada `.c` separado e liga os objetos no fim.
- Veja o manual do usuário do Clang, "Clang Compiler User's Manual".
```

```notes
5 = "Uma função declarada, mas sem definição em nenhum objeto, passa pela compilação e falha aqui."
```

```panel
kind = "table"
title = "Do texto ao executável"
header = ["Etapa", "Entrada", "Saída"]
rows = [
  ["pré-processamento", "`.c` e headers", "texto C expandido"],
  ["compilação", "texto expandido", "`.s`"],
  ["montagem", "`.s`", "`.o`"],
  ["ligação", "`.o` e bibliotecas", "executável"],
]
```

## etapas.sh

```bash
clang -std=c23 -E mapa.c -o mapa.i
clang -std=c23 -S mapa.c -o mapa.s
clang -std=c23 -c mapa.c -o mapa.o
clang mapa.o -o app
```

```notes
1 = "Abra o `.i` para ver o texto que o compilador de fato lê."
4 = "Aqui só o linker trabalha."
```

## incidente_link.log

{{quiz:c5-incident-1}}
