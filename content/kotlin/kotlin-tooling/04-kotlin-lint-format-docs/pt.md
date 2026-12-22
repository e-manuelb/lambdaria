+++
title = "Lint, formato e documentação"
npc = "Mestra Lívia Prumo"
hello = [
  "Seja bem-vindo, viajante. Uma build que ninguém ousa ler é uma build que mente: eu mantenho o livro-caixa em ordem, e qualquer marca nova nele salta aos olhos.",
  "Vou lhe ensinar a fazer os avisos do compilador valerem, a deixar uma ferramenta discutir espaços e a escrever notas que um estranho consiga ler.",
]
after = "Muito bem. Seus avisos agora param a esteira, seu formatador faz o trabalho chato e suas portas públicas têm placa."

[techniques.warnings-as-errors-in-ci]
name = "Avisos como erros na CI"
desc = "Compile com `-Werror` na CI para que a contagem de avisos fique em zero e um aviso novo derrube a build na hora, em vez de se perder num log comprido."

[techniques.formatter-in-ci-not-in-review]
name = "Formatador na CI, não na revisão"
desc = "Deixe o ktlint conferir o estilo na CI e corrigi-lo com o formatador. A revisão é para o desenho e a intenção, não para espaços e nomes."

[techniques.kdoc-on-the-public-api]
name = "KDoc na API pública"
desc = "Documente o que outros códigos chamam com KDoc: `@param`, `@return`, `@throws`. O Dokka monta as páginas a partir dele, e o interior privado só precisa de nota quando o porquê não é óbvio."
+++

# Avisos e -Werror

- Um aviso não para a build, então é fácil ignorá-lo.
- O `-Werror` transforma todo aviso numa falha.
- Com zero avisos como regra, um novo é a única coisa na tela.

## ideia.md

````md
# Avisos e -Werror
- O compilador relata dois tipos de diagnóstico. `error:` para a build. `warning:` deixa a build terminar.
- Um aviso é uma descoberta real: um cast não verificado, um `?.` num valor que nunca é nulo, uma checagem que é sempre verdadeira, uma chamada obsoleta.
- Nem toda dica é do compilador. Este compilador de linha de comando não dá aviso nenhum para uma variável não usada: esse achado é da IDE e dos linters.
- O `-Werror` transforma todo aviso numa falha: a build imprime `error: warnings found and -Werror specified`, lista os avisos e para.
- Sem ele, os avisos se acumulam até ninguém ler o log, e um novo se esconde entre os velhos. Com ele, a contagem é zero, então qualquer aviso é notícia.
- Corrija o aviso em vez de silenciá-lo. Se o código está certo e o compilador não tem como saber, diga isso de forma estreita (capítulo 5).
- No Gradle, a mesma chave é uma opção do compilador. Este arquivo de build não é rodado aqui:

```kotlin
kotlin {
    compilerOptions {
        allWarningsAsErrors.set(true)
    }
}
```

- Compare com o Rust do Lambdaria: o `.github/workflows/ci.yml` roda `cargo clippy --all-targets -- -D warnings`, e o `-D warnings` faz o papel do `-Werror`.
- Veja a documentação do Kotlin, "Compiler options in the Kotlin Gradle plugin".
````

```notes
5 = "Zero é uma regra que qualquer um confere. Dez é um número a que todos se acostumam."
```

## avisos.kt

```kotlin
fun primeiraNota(bruto: Any): Int {
    val notas = bruto as List<Int>
    return notas.first()
}

fun grita(texto: String): String = texto.uppercase()

fun arruma(nome: String): String {
    val alto = grita(nome)?.trim()
    return alto ?: "nada"
}

fun ehTexto(nome: String): Boolean = nome is String

fun main() {
    println(primeiraNota(listOf(7, 9)))
    println(arruma(" ana "))
    println(ehTexto("ana"))
}
```

```output
error: warnings found and -Werror specified
avisos.kt:2:23: warning: unchecked cast of 'Any' to 'List<Int>'.
    val notas = bruto as List<Int>
                      ^^^^^^^^^^^^
avisos.kt:9:27: warning: unnecessary safe call on a receiver of non-null type 'String'.
    val alto = grita(nome)?.trim()
                          ^^
avisos.kt:13:38: warning: check for instance is always 'true'.
fun ehTexto(nome: String): Boolean = nome is String
                                     ^^^^^^^^^^^^^^
```

```notes
2 = "Um cast de `Any` para `List<Int>`: o compilador não consegue checar o tipo dos elementos."
9 = "`grita` nunca devolve nulo, então o `?.` é inútil."
13 = "`nome` já é um `String`, então a checagem é sempre verdadeira."
```

## limpo.kt

```kotlin
fun primeiraNota(bruto: List<Int>): Int = bruto.first()

fun grita(texto: String): String = texto.uppercase()

fun arruma(nome: String): String = grita(nome).trim()

fun main() {
    println(primeiraNota(listOf(7, 9)))
    println(arruma(" ana "))
}
```

```output
7
ANA
```

```notes
1 = "O parâmetro tem o tipo verdadeiro, então não precisa de cast."
5 = "Uma chamada simples, sem nada de que o compilador avisar."
```

# Convenções, ktlint e detekt

- As convenções de código definem nomes, espaços e layout.
- O ktlint confere o estilo e pode reescrever os arquivos. O detekt procura sinais de código ruim.
- O compilador não confere nenhum dos dois, então uma máquina precisa conferir.

## ideia.md

````md
# Convenções, ktlint e detekt
- As convenções de código do Kotlin definem as escolhas pequenas. Tipos são `PascalCase`, funções e propriedades são `camelCase`, constantes são `UPPER_SNAKE_CASE`. A indentação é de quatro espaços, e os imports são listados um a um, sem curinga.
- O compilador não confere nada disso. Os dois exemplos imprimem o mesmo texto, um no estilo convencional e outro num estilo bagunçado.
- O ktlint é um verificador de estilo e formatador. Ele relata o que difere das convenções, e o formatador dele reescreve a maior parte por você.
- O detekt é um analisador estático. Ele procura sinais de código ruim, como uma função longa, um número mágico ou um `catch` vazio, e cada regra pode ser ajustada ou desligada.
- Nenhuma das duas ferramentas está fixada nos exemplos deste curso, então o que segue não é rodado aqui. Estas tarefas do Gradle são nomeadas pelos plugins, e os nomes mudam com o plugin:

```bash
./gradlew ktlintCheck
./gradlew ktlintFormat
./gradlew detekt
```

- Uma linha de relatório tem um lugar, uma regra e uma mensagem. O layout muda por ferramenta e por versão, então este esboço só mostra as partes:

```text
<arquivo>:<linha>:<coluna> <id da regra>: <mensagem>
```

- Rode a conferência na CI, e o formatador na sua máquina. Um achado de estilo derruba a build antes de um revisor abrir o diff.
- A revisão é para o desenho e a intenção. Discutir um espaço num comentário a desperdiça.
- Veja a documentação do Kotlin, "Coding conventions".
````

```notes
2 = "O compilador aceita os dois estilos, então só uma ferramenta distingue um do outro."
14 = "Rodada na CI, a conferência é a mesma para todos."
```

## estilo.kt

```kotlin
const val TAMANHO_MAXIMO = 4

data class Heroi(val nome: String, val nivel: Int)

class Grupo {
    private val membros = mutableListOf<Heroi>()

    fun entra(heroi: Heroi): Boolean {
        if (membros.size >= TAMANHO_MAXIMO) return false
        membros += heroi
        return true
    }

    fun descreve(): String = "grupo de ${membros.size} (maximo $TAMANHO_MAXIMO)"
}

fun main() {
    val grupo = Grupo()
    grupo.entra(Heroi("Ana", nivel = 3))
    grupo.entra(Heroi("Bia", nivel = 5))
    println(grupo.descreve())
}
```

```output
grupo de 2 (maximo 4)
```

```notes
1 = "Uma constante em `UPPER_SNAKE_CASE`."
3 = "Um tipo em `PascalCase`, uma propriedade em `camelCase`."
```

## bagunca.kt

```kotlin
import java.util.*
const val tamanhoMaximo=4
data class heroi(val Nome:String,val Nivel:Int)
class lista_grupo{
  private val Membros=ArrayList<heroi>()
  fun Entra(h:heroi):Boolean{
    if(Membros.size>=tamanhoMaximo)return false
    Membros.add(h)
    return true
  }
  fun Descreve():String="grupo de ${Membros.size} (maximo $tamanhoMaximo)"
}
fun main(){
    val g=lista_grupo()
    g.Entra(heroi("Ana",3))
    g.Entra(heroi("Bia",5))
    println(g.Descreve())
}
```

```output
grupo de 2 (maximo 4)
```

```notes
1 = "Um import com curinga, que as convenções evitam."
3 = "Um tipo em `camelCase`, e propriedades em `PascalCase`."
4 = "Sem espaço antes da chave, e um tipo com nome de função."
```

## incidente-fechamento.log

{{quiz:c2-incident-1}}

# KDoc e Dokka

- KDoc é o comentário `/** ... */` antes de uma declaração.
- Tags como `@param`, `@return` e `@throws` dizem a quem chama o que precisa saber.
- O Dokka monta páginas de documentação a partir dele.

## ideia.md

````md
# KDoc e Dokka
- KDoc é um comentário que começa com `/**` e fica logo antes de uma declaração. O primeiro parágrafo é o resumo. Seguem as tags de bloco: `@param nome`, `@return`, `@throws Tipo`, `@property nome` para uma propriedade do construtor, e `@see`.
- `[nome]` dentro de um KDoc cria um link para outra declaração. A IDE e o Dokka conferem o link. Uma palavra solta não é conferida.
- Diga o que quem chama precisa: o que cada argumento significa e sua unidade, o que volta, e quando lança. Não repita a assinatura nem reconte as linhas.
- Documente a API pública, as portas que outros módulos e outras pessoas usam. Um auxiliar privado só precisa de nota quando o porquê não é óbvio.
- Para o compilador, um KDoc é um comentário, então o exemplo imprime o mesmo com ou sem ele. As ferramentas é que o leem.
- O Dokka transforma KDoc em páginas HTML. Ele não está fixado aqui, então este comando é mostrado e não rodado. O nome da tarefa depende da versão do plugin:

```bash
./gradlew dokkaHtml
```

- Um linter pode exigir isso: o detekt tem regras como `UndocumentedPublicFunction`, que ficam desligadas até você ligá-las.
- Veja a documentação do Kotlin, "Document Kotlin code: KDoc" e "Introduction to Dokka".
````

```notes
2 = "Os colchetes fazem um link que uma ferramenta pode seguir e conferir."
4 = "A API pública é aquilo de que o resto do código depende."
```

## documentada.kt

```kotlin
/**
 * Um preco em centavos, guardado como numero inteiro para evitar arredondamento.
 *
 * @property centavos o valor em centavos, nunca negativo
 */
data class Preco(val centavos: Int) {
    init {
        require(centavos >= 0) { "centavos nao pode ser negativo: $centavos" }
    }
}

/**
 * Aplica um desconto a [preco].
 *
 * @param preco o preco original
 * @param percentual o desconto, de 0 a 100
 * @return o preco com desconto, arredondado para baixo em centavos inteiros
 * @throws IllegalArgumentException se [percentual] estiver fora de 0..100
 */
fun desconto(preco: Preco, percentual: Int): Preco {
    require(percentual in 0..100) { "percentual fora da faixa: $percentual" }
    return Preco(preco.centavos * (100 - percentual) / 100)
}

fun main() {
    println(desconto(Preco(2599), 10))
    try {
        desconto(Preco(100), 120)
    } catch (e: IllegalArgumentException) {
        println("recusado: ${e.message}")
    }
}
```

```output
Preco(centavos=2339)
recusado: percentual fora da faixa: 120
```

```notes
4 = "`@property` documenta uma propriedade do construtor."
13 = "Um link para o parametro, escrito entre colchetes."
16 = "`@return` diz o que volta, com o arredondamento."
17 = "`@throws` nomeia a falha que quem chama pode ver."
20 = "O codigo faz o que a tag promete: recusa um valor fora da faixa."
```

# CI: formato, lint, teste, build

- Uma esteira roda as mesmas conferências em todo pull request.
- As baratas vêm primeiro, então um erro falha rápido.

## ideia.md

````md
# CI: formato, lint, teste, build
- Uma esteira é uma lista de passos que uma máquina roda em cada pull request.
- A ordem usual é formato, lint, testes, build, com os passos baratos primeiro.
- Cada passo é um comando que uma pessoa também pode rodar localmente.
- O `-Werror` não é um passo à parte: ele está nas opções do compilador da build. Aqui o `ktlintCheck` e o `detekt` leem o texto, então o `test` é o primeiro passo que compila, e onde um aviso novo derruba a build.
- Este workflow é um esboço e não é rodado aqui:

```yaml
steps:
  - uses: actions/checkout@<versao fixada>
  - run: ./gradlew ktlintCheck
  - run: ./gradlew detekt
  - run: ./gradlew test
  - run: ./gradlew build
```

- Compare com o Rust do Lambdaria: o job `ci` do `.github/workflows/ci.yml` roda `cargo fmt --check`, depois `cargo clippy --all-targets -- -D warnings`, depois `cargo test --workspace` contra um contêiner PostgreSQL, e por fim a build de release do cliente. Formatador, `-D warnings` e testes correspondem a `ktlintCheck`, `-Werror` e `test`.
````

```notes
4 = "A opção do compilador mora no arquivo de build, e age onde o código é compilado."
```

## incidente-aviso-novo.log

{{quiz:c4-incident-1}}

# Extra: @Suppress e @OptIn

- `@Suppress` silencia um aviso nomeado no que ele anota.
- Escopo pequeno e um motivo: senão ele esconde também o próximo aviso.
- `@OptIn` é a promessa de que você sabe que uma API é marcada como arriscada.

## ideia.md

````md
# Extra: @Suppress e @OptIn
- `@Suppress("NOME")` silencia o aviso com esse id na declaração ou expressão que ele anota. `UNCHECKED_CAST` é o id do aviso do cast do capítulo 1.
- Ponha na menor coisa que carrega o aviso, e escreva o motivo num comentário: por que este cast é seguro. O primeiro exemplo silencia uma variável local e ainda compila com `-Werror`.
- Um `@Suppress` numa classe ou num arquivo, ou com uma lista longa de ids, também esconde os avisos que alguém acrescentar ali depois. A ferramenta não distingue o que você quis do novo.
- Nunca use para deixar a build verde. Se você não consegue escrever por que o código é seguro, corrija o código.
- Uma API pode ser marcada com uma anotação que ela mesma é marcada com `@RequiresOptIn`. Quem chama sem ter feito o opt-in não compila quando o nível é `ERROR`, que é o padrão, e só recebe um aviso no nível `WARNING`.
- `@OptIn(Marcador::class)` em quem chama diz: eu conheço o risco. Ponha na menor função, não no arquivo todo.
- O segundo exemplo faz o opt-in e roda. O terceiro esquece, e a compilação falha.
- Veja a documentação do Kotlin, "Opt-in requirements".
````

```notes
3 = "Um escopo largo esconde também os avisos futuros."
5 = "O nível padrão faz do opt-in que falta um erro."
```

## suprime.kt

```kotlin
fun primeiraNota(bruto: Any): Int {
    // A tabela de notas so e preenchida com uma List<Int>, e um teste cobre isso.
    @Suppress("UNCHECKED_CAST")
    val notas = bruto as List<Int>
    return notas.first()
}

fun main() {
    println(primeiraNota(listOf(7, 9)))
}
```

```output
7
```

```notes
2 = "O motivo vem primeiro, para o leitor poder julgar."
3 = "Um id, numa declaracao."
```

## opt_in.kt

```kotlin
@RequiresOptIn(message = "A API de teste pode mudar sem aviso.")
annotation class ApiDeTeste

@ApiDeTeste
fun sortear(semente: Int): Int = semente * 7 % 10

@OptIn(ApiDeTeste::class)
fun main() {
    println(sortear(3))
}
```

```output
1
```

```notes
1 = "Uma anotacao marcadora: quem usa uma API marcada precisa fazer o opt-in."
4 = "Esta funcao carrega o marcador."
7 = "Quem chama faz o opt-in, e o codigo compila."
```

## opt_in_falta.kt

```kotlin
@RequiresOptIn(message = "A API de teste pode mudar sem aviso.")
annotation class ApiDeTeste

@ApiDeTeste
fun sortear(semente: Int): Int = semente * 7 % 10

fun main() {
    println(sortear(3))
}
```

```output
opt_in_falta.kt:8:13: error: a API de teste pode mudar sem aviso.
    println(sortear(3))
            ^^^^^^^
```

```notes
8 = "Sem o opt-in, o uso de uma funcao marcada e um erro."
```

## armadilha-suprime.kt

{{quiz:c5-trap-1}}

## incidente-frete.log

{{quiz:c5-incident-1}}
