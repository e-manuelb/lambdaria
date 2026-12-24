+++
title = "Códigos de erro e limpeza"
npc = "Mestra Rute Faxina"
hello = [
  "Na oficina, ninguém sai sem guardar as ferramentas, mesmo quando o serviço dá errado.",
  "Primeiro lemos o que falhou. Depois arrumamos.",
]
after = "Bancada limpa. Agora toda saída de uma função passa pela vassoura."

[techniques.c-save-errno-first]
name = "Guarde o `errno` primeiro"
desc = "Depois que uma chamada avisa que falhou, copie `errno` para uma local antes de chamar qualquer outra coisa."

[techniques.c-check-fclose-on-writes]
name = "Confira o `fclose` depois de gravar"
desc = "Um arquivo gravado só está pronto quando `fclose` devolve 0: os últimos bytes podem falhar ao sair do buffer ali."

[techniques.c-release-through-one-exit]
name = "Libere por uma saída só"
desc = "Salte para rótulos no fim da função que liberam os recursos na ordem contrária à da aquisição."

+++

# Códigos de retorno

- O retorno diz se deu certo.
- O resultado vai por um ponteiro.
- Quem chama confere sempre.

## ideia.md

```md
# Códigos de retorno
- C não tem exceções: uma função que pode falhar diz isso no valor de retorno.
- Quando o retorno fica com o status, o resultado sai por um parâmetro ponteiro, o "parâmetro de saída".
- Escreva nele só no sucesso, depois de todas as checagens.
- Um `enum` dá um nome a cada falha, e quem chama pode reagir a cada uma.
- Veja o SEI CERT C, `ERR33-C`.
```

## ler_porta.c

```c
#include <stdio.h>
#include <stdlib.h>

enum erro_porta { PORTA_OK, PORTA_NAO_NUMERICA, PORTA_FORA_DA_FAIXA };

static enum erro_porta ler_porta(const char* texto, int* porta) {
    char* fim = nullptr;
    long valor = strtol(texto, &fim, 10);
    if (fim == texto || *fim != '\0') {
        return PORTA_NAO_NUMERICA;
    }
    if (valor < 1 || valor > 65535) {
        return PORTA_FORA_DA_FAIXA;
    }
    *porta = (int)valor;
    return PORTA_OK;
}

int main(void) {
    const char* entradas[] = {"8080", "80x", "70000"};
    for (int i = 0; i < 3; i++) {
        int porta = 0;
        enum erro_porta erro = ler_porta(entradas[i], &porta);
        printf("%s: erro %d, porta %d\n", entradas[i], erro, porta);
    }
    return 0;
}
```

```output
8080: erro 0, porta 8080
80x: erro 1, porta 0
70000: erro 2, porta 0
```

```notes
15 = "A única escrita em `porta`, alcançada depois das duas checagens."
```

# errno e mensagens

- `errno` guarda o motivo de algumas falhas.
- `strerror` vira texto.
- Leia na hora.

## ideia.md

```md
# errno e mensagens
- Muitas chamadas da biblioteca e do sistema avisam a falha no retorno e deixam o motivo em `errno`.
- `errno` só significa algo logo depois de uma falha dessas. Uma chamada que dá certo não é obrigada a zerá-lo.
- Qualquer chamada seguinte pode mudá-lo, até um `printf` que deu certo: copie para uma local primeiro.
- `strerror(codigo)` dá o texto; `perror("open")` escreve seu texto mais essa mensagem em `stderr`.
- `strtol` responde a um número grande demais com um valor limite e põe `ERANGE` em `errno`.
- Uma leitura curta nem sempre é falha: `feof` e `ferror` separam o fim do stream de um erro.
- Veja o cppreference, "errno".
```

## abrir_ausente.c

```c
#include <errno.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    FILE* config = fopen("ausente.conf", "r");
    if (config == nullptr) {
        int causa = errno;
        puts("falha ao abrir");
        printf("%s (ENOENT: %d)\n", strerror(causa), causa == ENOENT);
        return 0;
    }
    fclose(config);
    return 0;
}
```

```output
falha ao abrir
No such file or directory (ENOENT: 1)
```

```notes
8 = "Guardado antes do `puts`, que também é uma chamada de biblioteca."
```

## incidente_cotacoes.log

{{quiz:c2-incident-1}}

# Arquivos e fclose

- A escrita vai antes para um buffer.
- `fclose` envia o que sobrou.
- Por isso `fclose` pode falhar.

## ideia.md

```md
# Arquivos e fclose
- `fopen` devolve `nullptr` na falha; cada stream que você abre pede um `fclose`.
- `fwrite` devolve quantos itens aceitou, e `fputs` devolve `EOF` na falha.
- O stream guarda os dados num buffer: uma escrita aceita pode estar só na memória.
- `fclose` descarrega o buffer, por isso é nele que um disco cheio costuma aparecer. Aí devolve `EOF`, e o stream já se foi mesmo assim.
- No Linux, `/dev/full` se comporta como um disco sem espaço.
- Veja o cppreference, "fclose".
```

## gravar_total.c

```c
#include <errno.h>
#include <stdio.h>
#include <string.h>

static bool gravar_total(const char* caminho) {
    FILE* saida = fopen(caminho, "w");
    if (saida == nullptr) {
        return false;
    }
    int escrito = fputs("total=42\n", saida);
    printf("fputs aceitou: %d\n", escrito != EOF);
    if (fclose(saida) != 0) {
        printf("fclose falhou: %s\n", strerror(errno));
        return false;
    }
    return escrito != EOF;
}

int main(void) {
    printf("salvo: %d\n", gravar_total("/dev/full"));
    printf("salvo: %d\n", gravar_total("total.txt"));
    return 0;
}
```

```output
fputs aceitou: 1
fclose falhou: No space left on device
salvo: 0
fputs aceitou: 1
salvo: 1
```

```notes
12 = "Na primeira vez, só esta linha descobre que nada foi guardado."
```

## incidente_exportacao.log

{{quiz:c3-incident-1}}

# goto cleanup

- Um rótulo por recurso.
- Libere na ordem inversa.
- Uma saída só.

## ideia.md

```md
# goto cleanup
- Uma função com vários recursos tem vários jeitos de falhar, e cada um deve liberar o que já foi pego.
- Ponha as liberações no fim, sob rótulos, na ordem contrária à da aquisição.
- Uma falha salta para o rótulo que combina com o que ela já tem; o sucesso passa por todos.
- Um `return` antecipado no meio pula os rótulos: o que foi pego fica pego. O LeakSanitizer relata a memória perdida.
- `free(nullptr)` não faz nada, mas `fclose(nullptr)` não é permitido.
```

## contar_bytes.c

```c
#include <stdio.h>
#include <stdlib.h>

static bool contar_bytes(const char* caminho) {
    bool certo = false;
    char* buffer = malloc(64);
    if (buffer == nullptr) {
        goto fim;
    }
    FILE* entrada = fopen(caminho, "r");
    if (entrada == nullptr) {
        goto libera_buffer;
    }
    size_t lidos = fread(buffer, 1, 64, entrada);
    if (ferror(entrada)) {
        goto fecha_entrada;
    }
    printf("leu %zu bytes\n", lidos);
    certo = true;
fecha_entrada:
    puts("fecha arquivo");
    fclose(entrada);
libera_buffer:
    puts("libera buffer");
    free(buffer);
fim:
    return certo;
}

int main(void) {
    FILE* semente = fopen("nota.txt", "w");
    if (semente == nullptr) {
        return 1;
    }
    fputs("oak\n", semente);
    if (fclose(semente) != 0) {
        return 1;
    }
    printf("certo: %d\n", contar_bytes("nota.txt"));
    printf("certo: %d\n", contar_bytes("sumido.txt"));
    return 0;
}
```

```output
leu 4 bytes
fecha arquivo
libera buffer
certo: 1
libera buffer
certo: 0
```

```notes
12 = "O arquivo não abriu, então o salto cai depois do `fclose`."
```

## linha_perdida.c

```c
#include <stdio.h>
#include <stdlib.h>

static bool saudar(const char* nome) {
    char* linha = malloc(64);
    if (linha == nullptr) {
        return false;
    }
    if (nome[0] == '\0') {
        return false;
    }
    snprintf(linha, 64, "oi, %s", nome);
    puts(linha);
    free(linha);
    return true;
}

int main(void) {
    saudar("ana");
    saudar("");
    return 0;
}
```

```output
oi, ana

=================================================================
==N==ERROR: LeakSanitizer: detected memory leaks

Direct leak of 64 byte(s) in 1 object(s) allocated from:
    #0 0x0 in malloc /home/runner/work/llvm-project/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:109:3
    #1 0x0 in saudar linha_perdida.c:5:19
    #2 0x0 in main linha_perdida.c:20:5
    ...

SUMMARY: AddressSanitizer: 64 byte(s) leaked in 1 allocation(s).
```

```notes
10 = "Esta saída esquece `linha`."
```

## armadilha_lote.c

{{quiz:c4-trap-1}}

## incidente_descritores.log

{{quiz:c4-incident-1}}

# Onde o padrão para

- Cada usuário repete os passos.
- O compilador não confere nenhum.
- C++ liga a liberação ao objeto.

## ideia.md

```md
# Onde o padrão para
- `goto cleanup` funciona, mas cada função que usa um recurso escreve a liberação de novo.
- Um `return` antecipado novo, meses depois, vaza em silêncio: C não liga um `abrir` ao seu `fechar`.
- `exit` encerra o programa de dentro da função: nenhuma linha abaixo dele roda.
- C++ deixa o tipo dizer como se libera, e roda esse código sozinho. É o próximo mestre.
```

## diario.c

```c
#include <stdio.h>

struct diario {
    int linhas;
};

static void diario_abrir(struct diario* reg) {
    reg->linhas = 0;
    puts("abre");
}

static void diario_fechar(const struct diario* reg) { printf("fecha, linhas: %d\n", reg->linhas); }

static bool registrar_venda(int valor) {
    struct diario registro;
    diario_abrir(&registro);
    bool certo = false;
    if (valor <= 0) {
        goto fim;
    }
    registro.linhas++;
    certo = true;
fim:
    diario_fechar(&registro);
    return certo;
}

static bool registrar_estorno(int valor) {
    struct diario registro;
    diario_abrir(&registro);
    bool certo = false;
    if (valor >= 0) {
        goto fim;
    }
    registro.linhas++;
    certo = true;
fim:
    diario_fechar(&registro);
    return certo;
}

int main(void) {
    registrar_venda(30);
    registrar_estorno(30);
    return 0;
}
```

```output
abre
fecha, linhas: 1
abre
fecha, linhas: 0
```

```notes
24 = "Escrito aqui, e de novo na função seguinte."
```
