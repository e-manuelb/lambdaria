+++
title = "Do kotlinc a um programa rodando"
npc = "Mestra Violeta Compilada"
hello = [
  "Bem-vindo à oficina lilás. Aqui um programa é um arquivo e um comando.",
  "Vamos compilar, rodar e aprender a ler o que o compilador diz.",
]
after = "Bom. Quando o compilador reclamar, comece pelo topo. Quase sempre ele está certo."

[techniques.read-the-first-diagnostic]
name = "Ler o primeiro diagnóstico primeiro"
desc = "Corrija o primeiro erro que o compilador mostra e compile de novo: os seguintes costumam ser consequência da mesma causa. Trate um warning como um erro que ainda não aconteceu."

[techniques.val-by-default]
name = "val por padrão, var quando precisa mudar"
desc = "Declare com `val` e passe a `var` só para o valor que muda de verdade. Assim o compilador recusa toda reatribuição por descuido."

[techniques.templates-not-concatenation]
name = "Templates em vez de concatenação"
desc = "Escreva `\"Olá, $nome\"` e `${expr}` em vez de colar strings com `+`. Mande os erros para o `System.err`, não para o stdout."
+++

# Um primeiro programa

- Um programa Kotlin começa no `fun main`.
- O `println` imprime uma linha de texto.
- O `kotlinc` compila para um jar, e o `java -jar` o executa.

## ideia.md

```md
# Um primeiro programa
- Um programa começa no `fun main`, que pode receber `args: Array<String>`.
- O `println` imprime uma linha, e o `print` imprime sem a quebra de linha.
- `kotlinc principal.kt -include-runtime -d principal.jar` compila o arquivo num jar.
- `java -jar principal.jar` executa o jar.
- As funções de nível superior de `principal.kt` viram métodos estáticos de uma classe chamada `PrincipalKt`.
- Uma linha não precisa de `;` no fim.
- Veja no Lambdaria: ele não tem código Kotlin. Compare com o primeiro programa do próprio Lambdaria, o `main` do servidor em `crates/server/src/main.rs`. Veja a documentação do Kotlin, "Basic syntax".
```

```notes
4 = "O `-include-runtime` coloca a biblioteca do Kotlin dentro do jar. O capítulo extra mostra por que isso importa."
6 = "O nome vem do arquivo: `principal.kt` dá `PrincipalKt`, a classe que o `java` inicia."
```

## principal.kt

```kotlin
fun main(args: Array<String>) {
    println("Olá, Lambdaria!")
    println(2 + 3)
    println(args.size)
}
```

```output
Olá, Lambdaria!
5
0
```

```notes
1 = "`args` guarda os argumentos da linha de comando. Ele é opcional: `fun main()` também inicia um programa."
3 = "Uma conta é uma expressão, e o `println` imprime o valor dela."
4 = "Nenhum argumento foi passado, então o tamanho é 0."
```

# Valores

- `val` recebe valor uma vez. `var` pode mudar.
- O compilador infere o tipo, e você pode escrevê-lo.
- `const val` é uma constante conhecida na compilação.

## ideia.md

```md
# Valores
- `val` declara um nome que recebe valor uma vez. `var` declara um que pode mudar.
- Comece com `val`. Passe a `var` só quando o valor muda de verdade.
- O compilador infere o tipo: `val pontos = 10` é um `Int`.
- Você pode escrever o tipo: `val pontos: Int = 10`. Ele é obrigatório quando não há valor inicial.
- `val` fixa o nome, não o objeto por trás dele: um objeto mutável ainda pode mudar por dentro.
- `const val` é uma constante conhecida na compilação. Vai em `MAIUSCULAS`, no nível superior ou num `object`.
- Veja a documentação do Kotlin, "Basic syntax".
```

```notes
2 = "Um `val` diz ao leitor que o nome nunca aponta para outro lugar."
5 = "Sem valor inicial, o compilador não tem de onde inferir."
7 = "Só números, `Boolean`, `Char` e `String` podem ser `const`."
```

```panel
kind = "table"
title = "val, var ou const val"
header = ["Palavra", "Reatribuir?", "Valor conhecido quando"]
rows = [
  ["`val`", "não", "o programa roda"],
  ["`var`", "sim", "o programa roda"],
  ["`const val`", "não", "o programa compila"],
]
```

## valores.kt

```kotlin
const val MAX_VIDAS = 3

fun main() {
    val nome = "Ada"
    var vidas = MAX_VIDAS
    vidas -= 1
    val pontos: Int = 10
    val metade = pontos / 2.0
    println(nome)
    println(vidas)
    println(metade)
}
```

```output
Ada
2
5.0
```

```notes
1 = "O tipo `Int` é inferido. O nome vai em maiúsculas, por convenção."
5 = "Um `var`, porque a linha seguinte o altera."
7 = "O tipo está escrito. O compilador inferiria o mesmo `Int`."
8 = "Um `Int` dividido por um `Double` dá um `Double`, então `metade` vale 5.0."
```

## armadilha.kt

{{quiz:c2-trap-1}}

# Lendo o compilador

- Um diagnóstico tem um lugar, `error:` ou `warning:`, e uma mensagem.
- Leia o primeiro diagnóstico primeiro e compile de novo.
- Um warning não interrompe a compilação.

## ideia.md

```md
# Lendo o compilador
- Um diagnóstico lê-se `arquivo:linha:coluna: error: mensagem`, depois a linha de código e um acento circunflexo sob o ponto.
- `error:` interrompe a compilação. `warning:` não interrompe, mas muitas vezes aponta um erro de verdade.
- Leia o primeiro diagnóstico primeiro. Corrija e compile de novo: os seguintes podem ser consequência da mesma causa.
- Uma declaração com o nome errado pode quebrar todas as linhas que usam o nome.
- Um exemplo que não deve compilar aparece só com o `kotlinc`: sem jar, só os diagnósticos.
- O `-Werror` transforma todo warning numa falha.
- Veja a documentação do Kotlin, "Kotlin command-line compiler".
```

```notes
4 = "Muitos erros têm uma raiz só. Depois da primeira correção, a lista costuma ficar menor ou vazia."
6 = "Nenhum jar é escrito. O que você lê é o que o compilador disse."
```

## sem_var.kt

```kotlin
fun main() {
    val vidas = 3
    vidas = vidas - 1
    println(vidas)
}
```

```output
sem_var.kt:3:5: error: 'val' cannot be reassigned.
    vidas = vidas - 1
    ^^^^^
```

```notes
3 = "O acento aponta a atribuição. A mensagem diz a causa: um `val` não pode ser reatribuído."
```

## dois_erros.kt

```kotlin
fun main() {
    val vidaa = 10
    val bonus = 2
    println(vida)
    val total = vida + bonus
}
```

```output
dois_erros.kt:4:13: error: unresolved reference 'vida'.
    println(vida)
            ^^^^
dois_erros.kt:5:17: error: unresolved reference 'vida'.
    val total = vida + bonus
                ^^^^
```

```notes
2 = "A causa raiz: o nome está escrito `vidaa` aqui e `vida` abaixo."
4 = "O primeiro erro. Tudo o que vem depois é consequência do mesmo deslize."
5 = "O segundo erro, com a mesma causa."
```

## aviso.kt

```kotlin
fun main() {
    val letra = 'a'
    println(letra.toInt())
}
```

```output
error: warnings found and -Werror specified
aviso.kt:3:19: warning: 'fun toInt(): Int' is deprecated. Conversion of Char to Number is deprecated. Use Char.code property instead.
    println(letra.toInt())
                  ^^^^^
```

```notes
3 = "Um warning sobre uma função obsoleta. Sozinho não interromperia a compilação; o `-Werror` a faz falhar."
```

## incidente-erros.log

{{quiz:c3-incident-1}}

# Templates de string

- `$nome` e `${expr}` põem valores dentro de uma string.
- Uma string crua entre `"""` ocupa várias linhas.
- Os erros vão para o `System.err`, não para o stdout.

## ideia.md

```md
# Templates de string
- `$nome` insere uma variável, e `${expr}` insere qualquer expressão.
- `"$nome.length"` insere `nome` e depois o texto simples `.length`. Use `${nome.length}`.
- `\$` escreve um cifrão literal.
- Uma string crua entre `"""` mantém as quebras de linha e dispensa escapes.
- `trimIndent()` tira a indentação comum às linhas de uma string crua.
- O `println` escreve no stdout. O `System.err.println` escreve no stderr, o canal dos erros.
- Redirecionar o stdout para um arquivo não captura o stderr.
- Veja a documentação do Kotlin, "Strings".
```

```notes
3 = "O template termina no primeiro caractere que não pode fazer parte de um nome. O ponto o encerra."
6 = "Sem ele, os espaços usados para indentar o código fariam parte do texto."
8 = "Um pipe ou um redirecionamento leva o stdout. O stderr ainda chega ao terminal."
```

```panel
kind = "table"
title = "Qual template"
header = ["Escrito", "Insere"]
rows = [
  ["`$nome`", "a variável"],
  ["`${nome.length}`", "o valor da expressão"],
  ["`\\$nome`", "o texto `$nome`"],
]
```

## textos.kt

```kotlin
fun main() {
    val nome = "Ada"
    val itens = listOf("mapa", "chave")
    println("Olá, $nome!")
    println("$nome carrega ${itens.size} itens")
    println("preço: \$5, tamanho: ${nome.length}")
    val ficha = """
        Nome: $nome
        Itens: ${itens.joinToString(", ")}
    """.trimIndent()
    println(ficha)
    System.err.println("aviso: pouca luz")
}
```

```output
Olá, Ada!
Ada carrega 2 itens
preço: $5, tamanho: 3
Nome: Ada
Itens: mapa, chave
```

```notes
5 = "`${itens.size}` é uma expressão, então precisa das chaves."
6 = "`\\$` é um cifrão literal."
7 = "Uma string crua. Cada linha está indentada no código, mas não no texto."
10 = "O `trimIndent` tira os 8 espaços que as linhas têm em comum."
12 = "Isto vai para o stderr, então não aparece na saída acima."
```

## armadilha-modelo.kt

{{quiz:c4-trap-1}}

## incidente-stdout.log

{{quiz:c4-incident-1}}

# Extra: o que o jar guarda

- Um arquivo `.kt` vira uma classe com o nome do arquivo.
- Um jar é um zip de arquivos `.class` mais um manifesto.
- O `-include-runtime` põe a biblioteca do Kotlin no jar.

## ideia.md

```md
# O que o jar guarda
- `ola.kt` vira a classe `OlaKt`. Cada função de nível superior vira um método estático dela.
- Um jar é um zip de arquivos `.class` e de um `META-INF/MANIFEST.MF` que nomeia a `Main-Class`.
- O `-include-runtime` também copia a biblioteca padrão do Kotlin para dentro do jar.
- Sem ele o jar é pequeno, mas não roda sozinho: o `java` falha na primeira classe do Kotlin de que precisa.
- A falha é um `NoClassDefFoundError`, e aparece ao iniciar, não ao compilar.
- O `javap -c -p` imprime uma classe compilada, para ver o que o compilador escreveu.
- Um stack trace nomeia a classe e o arquivo e a linha do Kotlin: `QuedaKt.main(queda.kt:3)`.
- Veja a documentação do Kotlin, "Kotlin command-line compiler".
```

```notes
3 = "O `kotlinc` também pode escrever a `Main-Class` do manifesto por você, quando encontra um `main`."
4 = "Um jar para outros programas usarem deixaria a biblioteca de fora e dependeria dela."
7 = "O `-p` inclui os membros privados. Sem ele, a listagem mostra só os públicos."
```

```panel
kind = "flow"
title = "Do arquivo ao processo"
steps = ["`ola.kt`", "`kotlinc`", "`OlaKt.class` num jar", "`java -jar`", "a JVM inicia `OlaKt.main`"]
```

## ola.kt

```kotlin
fun main() {
    println("Olá")
}
```

```output
Compiled from "ola.kt"
public final class OlaKt {
  public static final void main();
    Code:
         0: ldc           #8                  // String Olá
         2: getstatic     #14                 // Field java/lang/System.out:Ljava/io/PrintStream;
         5: swap
         6: invokevirtual #20                 // Method java/io/PrintStream.println:(Ljava/lang/Object;)V
         9: return

  public static void main(java.lang.String[]);
    Code:
         0: invokestatic  #23                 // Method main:()V
         3: return
}
```

```notes
1 = "Esta única função vira dois métodos, como a listagem mostra."
2 = "A chamada ao `println` vira uma chamada ao `System.out.println`, como a listagem mostra."
```

## queda.kt

```kotlin
fun main() {
    println("início")
    error("sem vidas")
}
```

```output
início
Exception in thread "main" java.lang.IllegalStateException: sem vidas
	at QuedaKt.main(queda.kt:3)
	at QuedaKt.main(queda.kt)
```

```notes
3 = "O `error` lança uma `IllegalStateException` com esta mensagem."
```

## incidente-runtime.log

{{quiz:c5-incident-1}}
