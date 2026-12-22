+++
title = "Funções e extensões"
npc = "Mestre Ambrósio Gancho"
hello = [
  "Entre. Uma boa função é pequena, tem um nome claro e diz do que precisa.",
  "Hoje a gente escreve funções e depois pendura funções novas em tipos que não são nossos.",
]
after = "Muito bem. Dê nome aos argumentos parecidos e lembre quem decide qual extensão roda."

[techniques.named-arguments-for-clarity]
name = "Argumentos nomeados para dar clareza"
desc = "Quando dois parâmetros têm o mesmo tipo, nomeie-os na chamada: `mover(de = 3, para = 8)`. Um par trocado de valores posicionais compila e faz a coisa errada."

[techniques.default-arguments-over-overloads]
name = "Argumentos padrão em vez de sobrecargas"
desc = "Dê a um parâmetro opcional um valor padrão em uma só função, em vez de escrever uma cópia da função para cada quantidade de argumentos."

[techniques.extensions-resolved-statically]
name = "Extensões são resolvidas estaticamente"
desc = "Uma extensão é escolhida pelo tipo declarado do receptor, e um membro de mesma assinatura sempre vence. Não espere que uma extensão sobrescreva nada."
+++

# Funções

- O `fun` declara uma função: um nome, parâmetros com tipo e um tipo de retorno.
- O corpo em bloco precisa de `return`. O corpo de uma expressão se escreve com `=`.
- Uma função que não devolve nada útil devolve `Unit`.

## ideia.md

```md
# Funções
- `fun nome(param: Tipo): Resultado { ... }` declara uma função. Todo parâmetro tem tipo.
- O corpo em bloco devolve com `return`. O tipo de retorno é obrigatório, a menos que seja `Unit`.
- O corpo de uma expressão é `= expressão`. O compilador infere o tipo de retorno a partir dela.
- Uma função sem tipo de retorno devolve `Unit`, um valor que quer dizer "nada útil".
- Um parâmetro é só de leitura dentro da função: você não pode atribuir a ele.
- O programa começa em `fun main`, e uma chamada é `nome(argumentos)`.
- Veja a documentação do Kotlin, "Functions".
```

```notes
3 = "Sem tipo escrito, o corpo em bloco devolve `Unit`, e um `return` com valor deixa de compilar."
5 = "`Unit` é um valor de verdade: dá para guardar, passar e imprimir."
```

```panel
kind = "table"
title = "Dois corpos, uma função"
header = ["Corpo", "Escrito como", "Tipo de retorno"]
rows = [
  ["bloco", "`{ return a + b }`", "escrito depois dos parâmetros"],
  ["expressão", "`= a + b`", "inferido"],
]
```

## funcoes.kt

```kotlin
fun dano(base: Int, bonus: Int): Int {
    return base + bonus
}

fun dobro(n: Int) = n * 2

fun anunciar(quem: String) {
    println("$quem entra na arena")
}

fun main() {
    anunciar("Ada")
    println(dano(7, 3))
    println(dobro(21))
    val resultado = anunciar("Bia")
    println(resultado)
}
```

```output
Ada entra na arena
10
42
Bia entra na arena
kotlin.Unit
```

```notes
1 = "Corpo em bloco: o tipo de retorno `Int` vem depois dos parâmetros."
5 = "Uma expressão: o tipo `Int` é inferido, então não se escreve."
7 = "Sem tipo de retorno, esta função devolve `Unit`."
15 = "A chamada de uma função `Unit` ainda dá um valor."
16 = "Esse valor sai impresso como `kotlin.Unit`."
```

## erro_unit.kt

```kotlin
fun soma(a: Int, b: Int) {
    return a + b
}

fun main() {
    println(soma(2, 3))
}
```

```output
erro_unit.kt:2:12: error: return type mismatch: expected 'Unit', actual 'Int'.
    return a + b
           ^^^^^
```

```notes
1 = "Sem `: Int` aqui, então a função devolve `Unit`."
2 = "O compilador aponta o valor devolvido e nomeia os dois tipos."
```

# Argumentos padrão e nomeados

- Um parâmetro com `= valor` é opcional: a chamada pode omiti-lo.
- Uma chamada pode nomear seus argumentos, em qualquer ordem.
- O `vararg` recebe qualquer quantidade de valores, e o `*` espalha um array nele.

## ideia.md

```md
# Argumentos padrão e nomeados
- Um parâmetro com `= valor` é opcional: a chamada pode omiti-lo.
- Os argumentos vão por posição ou por nome: `nome = valor`. Os nomeados podem vir em qualquer ordem.
- Nomeie os argumentos quando vários parâmetros têm o mesmo tipo: dois `Int` podem ser trocados sem nenhum erro.
- Um valor padrão substitui uma pilha de sobrecargas: escreva uma função, não três.
- O `vararg` deixa um parâmetro receber qualquer quantidade de valores. Dentro da função ele é um array.
- O operador de espalhamento `*` passa um array existente como os varargs.
- Veja a documentação do Kotlin, "Functions".
```

```notes
3 = "Posicionais primeiro, nomeados depois: o hábito seguro."
7 = "Os valores `10, 20` e depois `30` viram uma lista só de varargs."
```

## argumentos.kt

```kotlin
fun descrever(nome: String, nivel: Int = 1, titulo: String = "novato"): String =
    "$nome, nivel $nivel, $titulo"

fun main() {
    println(descrever("Ada"))
    println(descrever("Bia", 5))
    println(descrever("Caio", titulo = "veterano"))
    println(descrever(titulo = "guia", nome = "Davi", nivel = 9))
}
```

```output
Ada, nivel 1, novato
Bia, nivel 5, novato
Caio, nivel 1, veterano
Davi, nivel 9, guia
```

```notes
1 = "`nivel` e `titulo` têm padrão, então a chamada pode pulá-los."
7 = "Argumentos nomeados pulam o padrão do meio sem contar posições."
```

## troca.kt

```kotlin
fun mover(de: Int, para: Int, qtd: Int) = "moveu $qtd de $de para $para"

fun main() {
    println(mover(3, 8, 5))
    println(mover(8, 3, 5))
    println(mover(de = 3, para = 8, qtd = 5))
}
```

```output
moveu 5 de 3 para 8
moveu 5 de 8 para 3
moveu 5 de 3 para 8
```

```notes
5 = "Trocado por engano: os mesmos três `Int`, nenhum erro, outro sentido."
6 = "Com nomes, a chamada lê como uma frase, e uma troca fica à vista."
```

## lista_variavel.kt

```kotlin
fun somar(rotulo: String, vararg pontos: Int): String {
    var soma = 0
    for (p in pontos) soma += p
    return "$rotulo: ${pontos.size} pontos, soma $soma"
}

fun main() {
    println(somar("vazio"))
    println(somar("corrida", 3, 4, 5))
    val salvos = intArrayOf(10, 20)
    println(somar("salvos", *salvos, 30))
}
```

```output
vazio: 0 pontos, soma 0
corrida: 3 pontos, soma 12
salvos: 3 pontos, soma 60
```

```notes
1 = "`pontos` é um `IntArray` dentro da função."
8 = "Zero valores é permitido: o array fica vazio."
11 = "O `*salvos` espalha o array, e o `30` vem depois dele."
```

## incidente-troca.log

{{quiz:c2-incident-1}}

# Funções de topo e locais

- Uma função pode ficar num arquivo, fora de qualquer classe.
- Uma função pode viver dentro de outra, e ela enxerga as variáveis de fora.
- O `infix` deixa uma função de um parâmetro ser chamada como `a nome b`.

## ideia.md

```md
# Funções de topo e locais
- Uma função pode ficar direto num arquivo, fora de qualquer classe. A maioria dos auxiliares em Kotlin é assim.
- As funções de topo de um arquivo viram uma classe com o nome do arquivo: `locais.kt` dá `LocaisKt`.
- O `private` numa função de topo a esconde dos outros arquivos.
- Uma função pode ser declarada dentro de outra. Ela só é visível ali.
- Uma função local pode ler e mudar o `var` de fora: ela captura a variável, não uma cópia.
- O `infix` deixa uma função de um parâmetro ser chamada como `a nome b`. Ela precisa ser membro ou extensão.
- Use `infix` para pares legíveis, como `1 shl 4`. Não use para ações que mudam coisas.
- Veja a documentação do Kotlin, "Functions".
```

```notes
3 = "É o nome de classe que você encontra nos stack traces."
6 = "O `var` de fora muda de verdade, como mostra o próximo exemplo."
7 = "O `Int.` na frente do nome faz uma extensão, assunto do próximo capítulo."
```

## locais.kt

```kotlin
fun contagem(de: Int): String {
    var registro = ""
    fun passo(n: Int) {
        registro += "$n "
    }
    for (i in de downTo 1) passo(i)
    return registro.trim()
}

fun main() {
    println(contagem(3))
}
```

```output
3 2 1
```

```notes
3 = "Uma função declarada dentro de `contagem`. Nada de fora consegue chamá-la."
4 = "Ela muda o `registro`, uma variável da função de fora."
6 = "O `downTo` conta para trás: 3, 2, 1."
```

## infixa.kt

```kotlin
infix fun Int.maisPorcento(pct: Int): Int = this + this * pct / 100

fun main() {
    println(200 maisPorcento 15)
    println(200.maisPorcento(15))
    println(1 shl 4)
    val par = "espada" to 3
    println(par)
}
```

```output
230
230
16
(espada, 3)
```

```notes
1 = "`infix`, um parâmetro e um receptor `Int`. Dentro, `this` é o valor da esquerda."
4 = "A chamada infixa e a chamada normal querem dizer o mesmo."
6 = "`shl` e `to` são funções infixas da biblioteca padrão."
```

## incidente-soma.log

{{quiz:c3-incident-1}}

# Funções e propriedades de extensão

- `fun Tipo.nome()` acrescenta uma função a um tipo que não é seu.
- Uma extensão é resolvida na compilação, pelo tipo declarado.
- Um membro de mesma assinatura sempre vence a extensão.

## ideia.md

```md
# Funções e propriedades de extensão
- `fun Tipo.nome()` acrescenta uma função a um tipo que não é seu. Dentro dela, `this` é o receptor.
- `val Tipo.nome: T get() = ...` acrescenta uma propriedade. Ela não tem armazenamento, então pede um getter.
- A chamada parece a de um membro: `"corre".gritar()`.
- A extensão é escolhida pelo tipo declarado do receptor, na compilação, não pelo objeto em tempo de execução.
- Um membro de mesmo nome e parâmetros sempre vence. A extensão nunca é chamada.
- O compilador só avisa de uma extensão encoberta, então o build continua passando.
- Uma extensão só enxerga as partes públicas do seu tipo.
- Veja a documentação do Kotlin, "Extensions".
```

```notes
5 = "Uma variável declarada como `Any` chama a extensão de `Any`, mesmo guardando uma `String`."
6 = "O encobrimento é silencioso na execução: o comportamento antigo fica e o código novo é morto."
8 = "Ela não faz parte do tipo, então não alcança membros `private`."
```

```panel
kind = "table"
title = "Membro ou extensão"
header = ["Pergunta", "Membro", "Extensão"]
rows = [
  ["Escolhido em", "tempo de execução", "tempo de compilação"],
  ["Pode sobrescrever", "sim, se `open`", "não"],
  ["Vence num choque de nomes", "sempre", "nunca"],
]
```

## extensoes.kt

```kotlin
fun String.gritar(): String = this.uppercase() + "!"

val String.ultimo: Char
    get() = this[length - 1]

fun main() {
    println("corre".gritar())
    println("moeda".ultimo)
}
```

```output
CORRE!
a
```

```notes
1 = "`String.` é o tipo do receptor, e `this` é a string em que a chamada é feita."
3 = "Uma propriedade só com getter: é calculada a cada leitura."
```

## estatica.kt

```kotlin
fun Any.tipo() = "qualquer"
fun String.tipo() = "texto"

class Lesma {
    fun som() = "blub"
}

fun Lesma.som() = "grr"

fun main() {
    val a: Any = "oi"
    val s: String = "oi"
    println(a.tipo())
    println(s.tipo())
    println(Lesma().som())
}
```

```output
qualquer
texto
blub
```

```notes
13 = "O mesmo texto, declarado como `Any`: roda a extensão de `Any`."
14 = "Declarado como `String`: agora roda a extensão de `String`."
15 = "A `Lesma` tem seu próprio `som`, então a extensão `som` nunca é chamada."
```

## armadilha-membro.kt

{{quiz:c4-trap-1}}

# Extra: onde as extensões moram

- Uma extensão é uma função de topo, num arquivo e num pacote.
- Outro pacote precisa importá-la pelo nome.
- Uma extensão de outro tipo de receptor não se aplica.

## ideia.md

```md
# Extra: onde as extensões moram
- Uma extensão é uma função de topo, então mora num arquivo e num pacote como qualquer outra.
- Outro pacote precisa importá-la pelo nome: `import arena.texto.gritar`. Sem o import, ela não existe ali.
- O `import ... as nome` renomeia na importação. Resolve duas extensões com o mesmo nome.
- Uma extensão `private` só é visível no seu arquivo. Use para auxiliares.
- Agrupe as extensões por receptor num arquivo com o nome do tipo, como `StringExt.kt`.
- Uma extensão de outro tipo de receptor não se aplica: o compilador aponta um receptor de tipo incompatível.
- Não crie uma extensão para uma chamada só. Uma função local basta.
- Veja a documentação do Kotlin, "Extensions".
```

```notes
3 = "As extensões da própria biblioteca padrão funcionam assim, a maioria com importações padrão."
6 = "Um nome como `StringExt.kt` diz a quem lê onde procurar."
```

## importacoes.kt

```kotlin
import kotlin.math.max as maior

fun String.gritar(): String = uppercase() + "!"

private fun String.sussurrar(): String = lowercase() + "..."

fun main() {
    println("alerta".gritar())
    println("ALERTA".sussurrar())
    println(maior(4, 9))
}
```

```output
ALERTA!
alerta...
9
```

```notes
1 = "`maior` é outro nome para `kotlin.math.max`, só neste arquivo."
5 = "Visível só neste arquivo."
```

## receptor_errado.kt

```kotlin
fun String.gritar(): String = uppercase() + "!"

fun main() {
    println("alerta".gritar())
    println(42.gritar())
}
```

```output
receptor_errado.kt:5:16: error: candidate 'fun String.gritar(): String' is inapplicable because of a receiver type mismatch. Actual receiver type is 'Int'.
    println(42.gritar())
               ^^^^^^
```

```notes
5 = "O `gritar` existe, mas só para `String`, então o compilador o recusa para um `Int`."
```

## incidente-pacote.log

{{quiz:c5-incident-1}}
