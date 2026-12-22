+++
title = "Builds Gradle e módulos"
npc = "Mestre Aldo Travado"
hello = [
  "Bem-vindo, viajante. Um build que só funciona na minha máquina é boato, não build. Aqui anotamos cada versão e cada regra, para a próxima pessoa chegar ao mesmo resultado.",
  "Vou lhe ensinar a ler os arquivos de um build Gradle, a manter as versões num só lugar, a dividir o código em módulos com portas que fecham e a congelar o build para que ele não mude debaixo dos seus pés.",
]
after = "Muito bem. Suas versões estão anotadas num só lugar, seus módulos guardam o interior para si e seu build dá o mesmo resultado amanhã."

[techniques.one-version-catalog-for-the-build]
name = "Um catálogo de versões para o build inteiro"
desc = "Versões e coordenadas moram em `gradle/libs.versions.toml`, e os módulos usam acessores como `libs.ktor.server.core`. Uma família de bibliotecas divide um só `version.ref`, então uma edição move todas."

[techniques.internal-for-a-modules-inside]
name = "Use `internal` para o interior do módulo"
desc = "`internal` deixa a declaração visível só dentro do módulo, e `implementation` mantém a dependência fora do classpath dos consumidores. O que não faz parte do contrato fica fora de alcance."

[techniques.commit-the-gradle-wrapper]
name = "Versione o wrapper do Gradle"
desc = "`gradlew`, `gradlew.bat` e a pasta `gradle/wrapper/` vão para o repositório, e todos compilam com a versão do Gradle citada em `gradle-wrapper.properties`. Ninguém instala o Gradle, e atualizar é uma linha revisada."

[techniques.lock-dependency-versions]
name = "Trave as versões das dependências"
desc = "Uma versão dinâmica como `3.6.+` é decidida no dia do build. Fixe as versões e congele a resolução inteira com o `gradle.lockfile`, versionado, para que uma biblioteca não mude sob o mesmo commit."
+++

# Arquivos settings e build

- Um build Gradle é código Kotlin em arquivos: primeiro o `settings.gradle.kts`, depois um `build.gradle.kts` por módulo.
- Uma dependência é uma coordenada, `grupo:nome:versão`, e a versão pode ser fixa ou dinâmica.
- Os arquivos do Gradle e os comandos não rodam nesta lição: aparecem sem saída.

## ideia.md

````md
# Arquivos settings e build
- Um build Gradle é código, em Kotlin. O `settings.gradle.kts` roda primeiro e diz quais módulos existem. Cada módulo tem um `build.gradle.kts` que diz como construí-lo.
- No `settings.gradle.kts`, `rootProject.name` dá nome ao build e `include(":nucleo:dominio")` acrescenta um módulo. Um caminho com dois-pontos é um caminho de pastas: `:nucleo:dominio` mora em `nucleo/dominio`. O segundo exemplo faz esse mapeamento.
- No `build.gradle.kts`, `plugins { }` diz o que o módulo sabe fazer, `repositories { }` de onde baixar e `dependencies { }` do que ele precisa, cada uma sob uma configuração como `implementation` ou `testImplementation`.
- Uma dependência é uma coordenada, `grupo:nome:versão`. A versão é a parte que morde: `1.11.0` é fixa, enquanto `1.+` e `latest.release` são dinâmicas e perguntam ao repositório na hora do build. O primeiro exemplo separa as duas.
- Os arquivos `.kts` e os comandos `gradle` não rodam aqui, já que os exemplos desta lição são programas `kotlinc` simples. Eles aparecem como blocos `text`, sem saída.

```text
// settings.gradle.kts
rootProject.name = "loja"
include(":app", ":nucleo:dominio")
```

```text
// build.gradle.kts do :app
plugins {
    kotlin("jvm") version "2.5.0"
}

repositories {
    mavenCentral()
}

dependencies {
    implementation("io.ktor:ktor-server-core:3.6.2")
    testImplementation(kotlin("test"))
}
```

- Veja a documentação do Kotlin, "Gradle".
````

```notes
2 = "Os arquivos do build são Kotlin, a linguagem que você já conhece."
3 = "Cada dois-pontos do caminho é um nível de pasta."
5 = "Uma versão dinâmica é decidida quando o build roda, não quando foi escrita."
```

## coordenada.kt

```kotlin
data class Coordenada(val grupo: String, val nome: String, val versao: String) {
    val ehDinamica: Boolean
        get() = versao.contains('+') || versao.startsWith("latest.")
}

fun ler(notacao: String): Coordenada {
    val partes = notacao.split(":")
    require(partes.size == 3) { "esperado grupo:nome:versao, veio '$notacao'" }
    return Coordenada(partes[0], partes[1], partes[2])
}

fun main() {
    val notacoes = listOf(
        "org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0",
        "io.ktor:ktor-server-core:3.+",
        "org.slf4j:slf4j-simple:latest.release",
        "org.slf4j:slf4j-api",
    )
    for (notacao in notacoes) {
        try {
            val coordenada = ler(notacao)
            val tipo = if (coordenada.ehDinamica) "dinamica" else "fixa"
            println("${coordenada.nome}: ${coordenada.versao} fica $tipo")
        } catch (e: IllegalArgumentException) {
            println("erro: ${e.message}")
        }
    }
}
```

```output
kotlinx-coroutines-core: 1.11.0 fica fixa
ktor-server-core: 3.+ fica dinamica
slf4j-simple: latest.release fica dinamica
erro: esperado grupo:nome:versao, veio 'org.slf4j:slf4j-api'
```

```notes
3 = "As formas com `+` e `latest.` são as dinâmicas."
8 = "Uma coordenada sem versão é recusada aqui."
```

## incluidos.kt

```kotlin
fun pastaDe(caminho: String): String = caminho.removePrefix(":").replace(':', '/')

fun paiDe(caminho: String): String = caminho.substringBeforeLast(':').ifEmpty { "(raiz)" }

fun main() {
    val incluidos = listOf(":app", ":nucleo", ":nucleo:dominio", ":nucleo:armazem")
    for (caminho in incluidos) {
        println("$caminho -> pasta ${pastaDe(caminho)}, pai ${paiDe(caminho)}")
    }
}
```

```output
:app -> pasta app, pai (raiz)
:nucleo -> pasta nucleo, pai (raiz)
:nucleo:dominio -> pasta nucleo/dominio, pai :nucleo
:nucleo:armazem -> pasta nucleo/armazem, pai :nucleo
```

```notes
1 = "O dois-pontos do começo sai, e os outros viram barras."
```

# Catálogos de versões

- Um catálogo é um arquivo com todas as versões e coordenadas do build.
- O módulo usa uma entrada por um acessor: o alias `ktor-server-core` vira `libs.ktor.server.core`.
- Bibliotecas da mesma família dividem uma entrada de versão, então uma edição move todas.

## ideia.md

````md
# Catálogos de versões
- Um catálogo de versões é um arquivo, `gradle/libs.versions.toml`, que guarda as versões e as coordenadas do build inteiro num só lugar. O Gradle o lê por padrão e todo módulo pode usá-lo.
- `[versions]` dá nome a uma versão uma vez. `[libraries]` lista coordenadas, e `version.ref` aponta para um nome de `[versions]`. `[plugins]` faz o mesmo para plugins.
- O build se refere a uma entrada por um acessor que o Gradle gera: o alias `ktor-server-core` vira `libs.ktor.server.core`, com os hífens trocados por pontos. O primeiro exemplo mostra o mapeamento e a coordenada resolvida.
- Duas bibliotecas de uma família dividem um só `version.ref`, então não se afastam. O segundo exemplo edita uma versão e as duas bibliotecas se movem.
- Um erro de digitação num acessor é erro de build, e a IDE completa os nomes. Uma coordenada escrita como texto em algum `build.gradle.kts` não ganha nada disso.
- O catálogo e os arquivos de build não rodam aqui: são blocos `text`.

```text
# gradle/libs.versions.toml
[versions]
kotlin = "2.5.0"
ktor = "3.6.2"

[libraries]
ktor-server-core = { module = "io.ktor:ktor-server-core", version.ref = "ktor" }
ktor-server-netty = { module = "io.ktor:ktor-server-netty", version.ref = "ktor" }
kotlin-test = { module = "org.jetbrains.kotlin:kotlin-test", version.ref = "kotlin" }

[plugins]
kotlin-jvm = { id = "org.jetbrains.kotlin.jvm", version.ref = "kotlin" }
```

```text
// build.gradle.kts
plugins {
    alias(libs.plugins.kotlin.jvm)
}

dependencies {
    implementation(libs.ktor.server.core)
    implementation(libs.ktor.server.netty)
    testImplementation(libs.kotlin.test)
}
```

- Veja a documentação do Kotlin, "Configure a Gradle project".
````

```notes
3 = "A versão é escrita uma vez, e cada biblioteca aponta para ela."
4 = "O alias vira acessor com pontos."
5 = "Um nome para a família: as versões não se afastam."
```

## catalogo.kt

```kotlin
data class Biblioteca(val grupo: String, val nome: String, val refVersao: String)

fun acessor(alias: String): String = "libs." + alias.replace('-', '.')

fun main() {
    val versoes = mapOf("ktor" to "3.6.2", "corrotinas" to "1.11.0")
    val bibliotecas = mapOf(
        "ktor-server-core" to Biblioteca("io.ktor", "ktor-server-core", "ktor"),
        "ktor-server-netty" to Biblioteca("io.ktor", "ktor-server-netty", "ktor"),
        "corrotinas-core" to Biblioteca("org.jetbrains.kotlinx", "kotlinx-coroutines-core", "corrotinas"),
    )
    for ((alias, biblioteca) in bibliotecas) {
        val versao = versoes.getValue(biblioteca.refVersao)
        println("${acessor(alias)} -> ${biblioteca.grupo}:${biblioteca.nome}:$versao")
    }
}
```

```output
libs.ktor.server.core -> io.ktor:ktor-server-core:3.6.2
libs.ktor.server.netty -> io.ktor:ktor-server-netty:3.6.2
libs.corrotinas.core -> org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0
```

```notes
3 = "Os hífens viram pontos."
13 = "Cada biblioteca procura a versão pelo nome."
```

## subida.kt

```kotlin
data class Biblioteca(val grupo: String, val nome: String, val refVersao: String)

fun montar(versoes: Map<String, String>, bibliotecas: List<Biblioteca>): List<String> =
    bibliotecas.map { "${it.grupo}:${it.nome}:${versoes.getValue(it.refVersao)}" }

fun main() {
    val bibliotecas = listOf(
        Biblioteca("io.ktor", "ktor-server-core", "ktor"),
        Biblioteca("io.ktor", "ktor-server-netty", "ktor"),
    )
    val antes = mapOf("ktor" to "3.6.2")
    val depois = antes + ("ktor" to "3.6.3")
    println("antes:")
    montar(antes, bibliotecas).forEach { println("  $it") }
    println("depois de uma edicao:")
    montar(depois, bibliotecas).forEach { println("  $it") }
}
```

```output
antes:
  io.ktor:ktor-server-core:3.6.2
  io.ktor:ktor-server-netty:3.6.2
depois de uma edicao:
  io.ktor:ktor-server-core:3.6.3
  io.ktor:ktor-server-netty:3.6.3
```

```notes
12 = "Uma edição na entrada do catálogo."
16 = "As duas bibliotecas se moveram."
```

## incidente-deposito.log

{{quiz:c2-incident-1}}

# Módulos, api e internal

- `implementation` guarda a dependência para este módulo, e `api` a repassa aos consumidores.
- `internal` é a mesma ideia no código: visível só dentro do módulo.

## ideia.md

````md
# Módulos, api e internal
- Um build com módulos divide o código em partes que dependem umas das outras: o `:app` usa o `:nucleo`. Num `build.gradle.kts`, `implementation(project(":nucleo"))` deixa o `:nucleo` disponível só para este módulo.
- `api(project(":modelo"))` também entrega o `:modelo` a quem depende deste módulo (a configuração `api` vem com o plugin `java-library`). Prefira `implementation`: o consumidor vê só o que você expõe de propósito. O terceiro exemplo calcula os dois classpaths de um grafo pequeno.
- `internal` é a mesma ideia no código: visível no próprio módulo e em nenhum outro. Um módulo é um conjunto de fontes Kotlin compiladas juntas, no Gradle um source set de um projeto.
- Um arquivo é um módulo só para o `kotlinc`, então o primeiro exemplo importa uma classe `internal` de uma biblioteca fixada, e o compilador a recusa vinda de outro módulo. A mensagem cita o arquivo onde a classe é declarada.
- `private` é mais estreito (a classe ou o arquivo) e `public` é o padrão.
- Compare com o Rust do Lambdaria: o `Cargo.toml` da raiz lista os membros do workspace, como `include` lista módulos, e o `pub(crate)` em `crates/server/src/lib.rs` faz o papel do `internal`.
- O `build.gradle.kts` abaixo não roda aqui.

```text
// build.gradle.kts do :nucleo
plugins {
    `java-library`
    kotlin("jvm")
}

dependencies {
    api(project(":modelo"))
    implementation(project(":armazem"))
}
```

- Veja a documentação do Kotlin, "Configure a Gradle project".
````

```notes
2 = "Só este módulo enxerga o `:nucleo`."
3 = "`api` expõe a dependência aos consumidores."
4 = "Visível no módulo e em nenhum outro."
```

## de_fora.kt

```kotlin
import kotlinx.coroutines.internal.Symbol

fun main() {
    val marca = Symbol("FEITO")
    println(marca)
}
```

```output
de_fora.kt:1:36: error: cannot access 'class Symbol : Any': it is internal in file.
import kotlinx.coroutines.internal.Symbol
                                   ^^^^^^
de_fora.kt:4:17: error: cannot access 'class Symbol : Any': it is internal in file.
    val marca = Symbol("FEITO")
                ^^^^^^
```

```notes
1 = "A classe é `internal` em outro módulo."
4 = "O uso também é recusado."
```

## visibilidade.kt

```kotlin
class Livro {
    private val lancamentos = mutableListOf<Int>()

    internal fun registrar(valor: Int) {
        lancamentos.add(valor)
    }

    fun total(): Int = lancamentos.sum()
}

internal fun auditar(livro: Livro): String = "total auditado ${livro.total()}"

fun main() {
    val livro = Livro()
    livro.registrar(40)
    livro.registrar(2)
    println(auditar(livro))
}
```

```output
total auditado 42
```

```notes
2 = "`private` está aberto só a esta classe."
4 = "`internal` está aberto ao resto deste módulo."
```

## caminho_de_classes.kt

```kotlin
enum class Tipo { API, IMPLEMENTATION }

data class Aresta(val alvo: String, val tipo: Tipo)

val grafo = mapOf(
    "app" to listOf(Aresta("nucleo", Tipo.IMPLEMENTATION)),
    "nucleo" to listOf(Aresta("modelo", Tipo.API), Aresta("armazem", Tipo.IMPLEMENTATION)),
    "modelo" to emptyList(),
    "armazem" to listOf(Aresta("driver", Tipo.API)),
    "driver" to emptyList(),
)

fun expostos(modulo: String): List<String> =
    grafo.getValue(modulo).filter { it.tipo == Tipo.API }.flatMap { listOf(it.alvo) + expostos(it.alvo) }

fun tudo(modulo: String): List<String> =
    grafo.getValue(modulo).flatMap { listOf(it.alvo) + tudo(it.alvo) }

fun classpathDeCompilacao(modulo: String): List<String> =
    grafo.getValue(modulo).flatMap { listOf(it.alvo) + expostos(it.alvo) }

fun main() {
    println("app compila contra: ${classpathDeCompilacao("app")}")
    println("app roda com: ${tudo("app")}")
    println("nucleo compila contra: ${classpathDeCompilacao("nucleo")}")
}
```

```output
app compila contra: [nucleo, modelo]
app roda com: [nucleo, modelo, armazem, driver]
nucleo compila contra: [modelo, armazem, driver]
```

```notes
7 = "`modelo` é exposto com `api`, `armazem` não."
19 = "O classpath de compilação soma só o que cada dependência expõe."
24 = "Na execução, tudo precisa estar lá."
```

## incidente-mapas.log

{{quiz:c3-incident-1}}

# O wrapper e as versões travadas

- O wrapper fixa a versão do Gradle, e um arquivo de trava fixa cada biblioteca, até alguém mudá-los de propósito.
- Uma versão dinâmica é decidida no dia do build.

## ideia.md

````md
# O wrapper e as versões travadas
- O wrapper do Gradle é um script mais um jar pequeno no repositório. O `./gradlew build` baixa a versão do Gradle citada em `gradle/wrapper/gradle-wrapper.properties`. O terceiro exemplo a lê.
- Crie-o uma vez com `gradle wrapper --gradle-version <versão>` e versione o `gradlew`, o `gradlew.bat` e a pasta `gradle/wrapper/` inteira.
- Uma versão dinâmica (`3.6.+`) é decidida pelo repositório no dia do build. O primeiro exemplo a resolve em dois dias.
- Um arquivo de trava congela a resolução inteira. `./gradlew dependencies --write-locks` escreve o `gradle.lockfile`, que você versiona. O segundo exemplo renova uma trava de propósito.
- Compare com o Lambdaria: o `Cargo.lock` da raiz fixa cada crate, e `crates/content/data/kotlin-examples/` tem o `lock.txt`.
- Não roda aqui.

```bash
gradle wrapper --gradle-version <versão>
./gradlew dependencies --write-locks
```

```text
// build.gradle.kts
dependencyLocking {
    lockAllConfigurations()
}
```

- Veja a documentação do Kotlin, "Gradle".
````

```notes
2 = "O script busca o Gradle que o projeto pede."
4 = "O mesmo commit compila diferente depois."
5 = "A trava cobre as bibliotecas das suas bibliotecas."
```

## dinamica.kt

```kotlin
fun partes(versao: String): List<Int> = versao.split(".").map { it.toInt() }

val porNumero = Comparator<String> { a, b ->
    val esquerda = partes(a)
    val direita = partes(b)
    esquerda.indices.map { esquerda[it].compareTo(direita[it]) }.firstOrNull { it != 0 } ?: 0
}

fun resolver(pedida: String, disponiveis: List<String>): String {
    if (!pedida.endsWith(".+")) return pedida
    val prefixo = pedida.removeSuffix("+")
    return disponiveis.filter { it.startsWith(prefixo) }.maxWithOrNull(porNumero)
        ?: error("nada combina com $pedida")
}

fun main() {
    val segunda = listOf("3.5.0", "3.6.1", "3.6.2")
    val sexta = segunda + "3.6.3"
    for (pedida in listOf("3.6.+", "3.6.2")) {
        println("$pedida: segunda ${resolver(pedida, segunda)}, sexta ${resolver(pedida, sexta)}")
    }
}
```

```output
3.6.+: segunda 3.6.2, sexta 3.6.3
3.6.2: segunda 3.6.2, sexta 3.6.2
```

```notes
10 = "Uma versão fixa se resolve nela mesma."
12 = "Um pedido dinâmico leva a combinação mais nova."
18 = "Saiu uma versão nova nesse meio tempo."
```

## travada.kt

```kotlin
fun peso(versao: String): Long = versao.split(".").fold(0L) { total, parte -> total * 1000 + parte.toLong() }

fun resolver(pedida: String, disponiveis: List<String>, trava: Map<String, String>): String {
    trava[pedida]?.let { return it }
    val prefixo = pedida.removeSuffix("+")
    return disponiveis.filter { it.startsWith(prefixo) }.maxBy { peso(it) }
}

fun main() {
    val segunda = listOf("3.6.1", "3.6.2")
    val sexta = segunda + "3.6.3"
    val trava = mapOf("3.6.+" to resolver("3.6.+", segunda, emptyMap()))
    println("trava escrita na segunda: $trava")
    println("sexta, com a trava: ${resolver("3.6.+", sexta, trava)}")
    println("sexta, trava renovada de proposito: ${resolver("3.6.+", sexta, emptyMap())}")
}
```

```output
trava escrita na segunda: {3.6.+=3.6.2}
sexta, com a trava: 3.6.2
sexta, trava renovada de proposito: 3.6.3
```

```notes
4 = "Um pedido travado é respondido primeiro pela trava."
14 = "A versão nova não muda nada."
```

## wrapper.kt

```kotlin
val propriedades = """
    distributionBase=GRADLE_USER_HOME
    distributionUrl=https\://services.gradle.org/distributions/gradle-9.0.0-bin.zip
    zipStoreBase=GRADLE_USER_HOME
""".trimIndent()

fun versaoDoGradle(texto: String): String? {
    val linha = texto.lines().firstOrNull { it.startsWith("distributionUrl=") } ?: return null
    return Regex("gradle-(.+)-bin\\.zip").find(linha)?.groupValues?.get(1)
}

fun main() {
    println("Gradle fixado: ${versaoDoGradle(propriedades)}")
    println("sem arquivo do wrapper: ${versaoDoGradle("distributionBase=GRADLE_USER_HOME")}")
}
```

```output
Gradle fixado: 9.0.0
sem arquivo do wrapper: null
```

```notes
3 = "A versão do Gradle é uma linha deste arquivo."
14 = "Sem arquivo do wrapper, não há versão fixada."
```

## armadilha-dinamica.kt

{{quiz:c4-trap-1}}

## incidente-dinamica.log

{{quiz:c4-incident-1}}

# Extra: o toolchain da JVM e as opções do compilador

- O toolchain nomeia o JDK que compila o módulo, à parte do JDK que roda o Gradle.
- As opções do compilador vão em `compilerOptions`, na extensão Kotlin do `build.gradle.kts`.
- Escreva-as no arquivo de build, para toda máquina compilar do mesmo jeito.

## ideia.md

````md
# Extra: o toolchain da JVM e as opções do compilador
- O toolchain nomeia o JDK que compila o módulo, à parte do JDK que roda o Gradle. `kotlin { jvmToolchain(21) }` pede o JDK 21 para compilar Kotlin e Java e para rodar os testes do módulo.
- O Gradle procura um JDK compatível na máquina. Com o plugin foojay resolver no `settings.gradle.kts` ele também pode baixar um; sem ele, um JDK que falta quebra o build. O exemplo imita a escolha, e não roda o Gradle.
- `jvmTarget` é o nível de bytecode que o compilador escreve. Com um toolchain ele vem dele, então só o defina à mão para mirar uma JVM mais antiga que a que compila.
- As opções do compilador Kotlin ficam em `compilerOptions { }`. `allWarningsAsErrors` transforma todo aviso em erro, e `progressiveMode` liga cedo as próximas regras da linguagem.
- Escreva tudo isso no arquivo de build e o versione: uma configuração que mora numa máquina é um build que difere.
- Não roda aqui: o arquivo de build é um bloco `text`.

```text
// build.gradle.kts
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

kotlin {
    jvmToolchain(21)
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
        allWarningsAsErrors.set(true)
        progressiveMode.set(true)
    }
}
```

- Veja a documentação do Kotlin, "Compiler options in the Kotlin Gradle plugin".
````

```notes
2 = "O JDK que compila vem do arquivo de build, não da máquina."
4 = "O nível de bytecode segue o toolchain, a menos que seja definido."
5 = "Um aviso novo agora quebra o build."
```

## ferramental.kt

```kotlin
data class Jdk(val feature: Int, val fornecedor: String)

fun escolher(pedida: Int, instalados: List<Jdk>): String {
    val achado = instalados.firstOrNull { it.feature == pedida }
    return if (achado != null) "usar ${achado.fornecedor} ${achado.feature}" else "sem JDK $pedida aqui: baixar um"
}

fun main() {
    val instalados = listOf(Jdk(17, "temurin"), Jdk(25, "temurin"))
    for (pedida in listOf(17, 21, 25)) {
        println("toolchain $pedida: ${escolher(pedida, instalados)}")
    }
}
```

```output
toolchain 17: usar temurin 17
toolchain 21: sem JDK 21 aqui: baixar um
toolchain 25: usar temurin 25
```

```notes
4 = "Só uma correspondência exata conta como instalada."
10 = "Um arquivo de build pede, e cada máquina responde."
```

