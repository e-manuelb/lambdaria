+++
title = "Tipos anuláveis"
npc = "Mestra Odalys Vazio"
hello = [
  "Bem-vindo. A maioria dos programas cai por uma coisa só: um valor que não estava lá.",
  "Em Kotlin o tipo pode avisar isso de antemão. Vamos aprender a ler o aviso e a responder a ele.",
]
after = "Bom. Quando o tipo diz que o valor pode faltar, nada mais vai te pegar de surpresa."

[techniques.make-the-type-say-absent]
name = "Faça o tipo dizer \"pode faltar\""
desc = "Se um valor pode faltar, declare-o `T?`. O compilador passa a recusar todo uso que esquece esse caso, e um `T` simples pode ser levado a sério."

[techniques.elvis-for-the-default]
name = "Elvis para o valor padrão"
desc = "Use `?:` para dar a um valor ausente um padrão, um `return` ou um erro no ponto onde ele é lido, e encadeie `?.` para um null parar a cadeia inteira."

[techniques.double-bang-only-where-null-is-a-bug]
name = "`!!` só onde null é bug"
desc = "`!!` transforma um null numa `NullPointerException`. Guarde-o para onde null significa programa quebrado, e use `?:` ou `checkNotNull` com mensagem nos outros lugares."

[techniques.lateinit-for-injected-fields-only]
name = "`lateinit` só para campos injetados"
desc = "`lateinit` é para uma propriedade que outra parte preenche antes do primeiro uso. Para trabalho que pode esperar, use `by lazy`, e use `?.let` para rodar código só quando o valor existe."
+++

# String e String?

- `String` sempre guarda texto. `String?` guarda texto ou `null`.
- O compilador recusa ler por um `String?` até você tratar o `null`.
- `if (x != null)` deixa `x` seguro dentro do ramo.

## ideia.md

```md
# String e String?
- `String` sempre guarda texto. `String?` guarda texto ou `null`, e o `?` faz parte do tipo.
- `null` não cabe num `String` simples: `val nome: String = null` não compila.
- Num `String?`, `.length` não compila. O compilador pede que você trate o `null` antes.
- `if (alcunha != null)` faz de `alcunha` um `String` simples dentro do ramo.
- `apelido == null` e `alcunha != null` são testes seguros. Nunca lançam erro.
- Imprimir um `null` mostra a palavra `null`. É um valor, não um erro.
- Veja a documentação do Kotlin, "Null safety".
```

```notes
2 = "O `?` faz do tipo outro tipo."
3 = "Um `null` não tem `String` para oferecer."
5 = "Depois do teste, o compilador sabe que o valor está lá."
```

## presenca.kt

```kotlin
fun main() {
    val nome: String = "Mira"
    val apelido: String? = null
    val alcunha: String? = "Rook"
    println(nome.length)
    println(apelido)
    if (alcunha != null) {
        println(alcunha.length)
    }
    println(apelido == null)
}
```

```output
4
null
4
true
```

```notes
2 = "Um `String` simples: seguro de usar direto."
3 = "Um `String?` pode guardar `null`, e aqui guarda."
5 = "`nome.length` não precisa de teste."
6 = "Imprimir um null mostra `null`."
7 = "O teste faz de `alcunha` um `String` dentro do bloco."
```

## desreferencia.kt

```kotlin
fun main() {
    val apelido: String? = null
    println(apelido.length)
}
```

```output
desreferencia.kt:3:20: error: unsafe call on receiver of nullable type 'String?'. Consider using a safe call '?.' or non-null asserted call '!!.'.
    println(apelido.length)
                   ^
```

```notes
3 = "Um `String?` não tem `.length` até o `null` ser tratado."
```

# Chamadas seguras e Elvis

- `?.` chama um membro só quando o receptor não é `null`, e dá `null` no outro caso.
- Uma cadeia de `?.` dá `null` assim que um elo é `null`.
- `?:` fornece um valor para o caso `null`.

## ideia.md

```md
# Chamadas seguras e Elvis
- `apelido?.length` é o tamanho quando `apelido` tem texto, e `null` quando não tem. O tipo dele é `Int?`.
- Uma cadeia como `guilda?.lider?.mascote?.nome` para no primeiro `null`. O resto é pulado, não executado.
- `valor ?: padrao` é `valor` quando ele não é nulo, e `padrao` quando é.
- Ponha o Elvis no fim da cadeia para receber um tipo simples: `guilda?.lider?.nome ?: "ninguem"` é um `String`.
- O lado direito pode sair da função: `?: return` ou `?: error("...")`.
- O lado direito só roda quando é preciso.
- Veja a documentação do Kotlin, "Null safety".
```

```notes
2 = "Um elo pulado não é erro. É um `null` que segue adiante."
5 = "O resultado é `String`, não `String?`: o padrão fecha a lacuna."
6 = "Útil para um valor ausente que deve encerrar a função."
```

## encadeamento.kt

```kotlin
class Mascote(val nome: String)
class Jogador(val nome: String, val mascote: Mascote?)
class Guilda(val lider: Jogador?)

fun nomeDoMascote(guilda: Guilda?): String = guilda?.lider?.mascote?.nome ?: "sem mascote"

fun main() {
    val completa = Guilda(Jogador("Mira", Mascote("Musgo")))
    val semMascote = Guilda(Jogador("Rook", null))
    val vazia = Guilda(null)
    println(nomeDoMascote(completa))
    println(nomeDoMascote(semMascote))
    println(nomeDoMascote(vazia))
    println(nomeDoMascote(null))
    val bruto = semMascote.lider?.mascote?.nome
    println(bruto)
    val tamanho = vazia.lider?.nome?.length ?: 0
    println(tamanho)
}
```

```output
Musgo
sem mascote
sem mascote
sem mascote
null
0
```

```notes
5 = "Uma expressão: uma cadeia que pode parar cedo, e um padrão no fim."
11 = "A guilda tem líder e mascote."
12 = "O líder não tem mascote: a cadeia para ali."
13 = "A guilda não tem líder: para um elo antes."
14 = "Uma guilda `null` para no primeiro elo."
15 = "Sem o Elvis, o resultado é um `String?`, e mostra `null`."
17 = "Um padrão numérico para um resultado numérico."
```

## incidente-aviso.log

{{quiz:c2-incident-1}}

# O duplo ponto de exclamação

- `!!` diz "isto não é null, confie em mim", e lança erro se for.
- O erro é uma `NullPointerException` com stack trace.

## ideia.md

```md
# O duplo ponto de exclamação
- `valor!!` é o valor quando ele não é nulo. Quando é nulo, lança uma `NullPointerException`.
- O compilador para de checar ali. Você assumiu o risco.
- Ler um mapa, `precos["pergaminho"]`, dá `Int?`: a chave pode faltar. Pôr `!!` ali transforma uma chave ausente num crash.
- O trace nomeia a linha do `!!`, não a chave ausente.
- Onde null é bug, falhe com mensagem: `checkNotNull(x) { "..." }` ou `x ?: error("...")` lançam uma `IllegalStateException`.
- Onde null é normal, dê um padrão com `?:`.
- Veja a documentação do Kotlin, "Null safety".
```

```notes
4 = "O `!!` esconde a pergunta: e se a chave não estiver lá?"
5 = "Um trace sem mensagem dificulta achar a causa."
6 = "Uma mensagem explícita transforma a falha numa pista."
```

## explosao.kt

```kotlin
fun main() {
    val precos = mapOf("pocao" to 5, "elixir" to 12)
    println(precos["pocao"]!! + 1)
    val ausente = precos["pergaminho"]!!
    println(ausente)
}
```

```output
6
Exception in thread "main" java.lang.NullPointerException
	at ExplosaoKt.main(explosao.kt:4)
	at ExplosaoKt.main(explosao.kt)
```

```notes
3 = "A chave existe, então o `!!` passa."
4 = "A chave não existe: o `!!` lança aqui."
5 = "Nunca é alcançada."
```

## escolha.kt

```kotlin
val precos = mapOf("pocao" to 5, "elixir" to 12)

fun precoDe(item: String): Int =
    checkNotNull(precos[item]) { "sem preco para $item" }

fun precoOuZero(item: String): Int = precos[item] ?: 0

fun main() {
    println(precoDe("elixir"))
    println(precoOuZero("pergaminho"))
    try {
        precoDe("pergaminho")
    } catch (e: IllegalStateException) {
        println("pego: ${e.message}")
    }
}
```

```output
12
0
pego: sem preco para pergaminho
```

```notes
4 = "Uma falha que diz o que faltou."
6 = "Aqui um preço ausente é normal, então ganha um padrão."
14 = "A mensagem diz ao leitor o que consertar."
```

## incidente-npe.log

{{quiz:c3-incident-1}}

## armadilha-mapa.kt

{{quiz:c3-trap-1}}

# lateinit, lazy e let

- `?.let { ... }` roda um bloco só quando o valor não é nulo.
- `lateinit var` é uma propriedade não nula preenchida depois da construção.
- `by lazy` calcula um valor no primeiro uso e o guarda.

## ideia.md

```md
# lateinit, lazy e let
- `nota?.let { ... }` roda o bloco só quando `nota` não é nula, e lá dentro ela é um valor simples.
- `lateinit var atual: Missao` é uma propriedade não nula que ainda não tem valor. Outra parte do programa deve preenchê-la antes de lê-la.
- Ler um `lateinit` cedo demais lança uma `UninitializedPropertyAccessException` que nomeia a propriedade.
- `::atual.isInitialized` testa se ela foi preenchida, dentro da classe.
- `lateinit` vale só para um `var`, e nunca para `Int` ou os outros tipos primitivos.
- `val registro by lazy { ... }` roda o bloco na primeira vez que `registro` é lido, e reaproveita o resultado.
- Prefira isso a um `var x: T? = null` que todo leitor precisa checar.
- Veja a documentação do Kotlin, "Properties" e "Delegated properties".
```

```notes
2 = "Dentro do bloco, `it` não é nulo."
4 = "A exceção nomeia a propriedade: uma pista melhor que um null solto."
7 = "Um `val`, calculado uma vez, sob demanda."
```

## escopo.kt

```kotlin
class Missao(val titulo: String)

class Rastreador {
    lateinit var atual: Missao
    val registro: List<String> by lazy {
        println("carregando registro")
        listOf("musgo", "brasa")
    }

    fun iniciar(titulo: String) {
        atual = Missao(titulo)
    }

    fun iniciou(): Boolean = ::atual.isInitialized
}

fun main() {
    val rastreador = Rastreador()
    println(rastreador.iniciou())
    rastreador.iniciar("achar a chave")
    println(rastreador.atual.titulo)
    val nota: String? = "descanso"
    nota?.let { println("nota: ${it.uppercase()}") }
    val nenhuma: String? = null
    nenhuma?.let { println("nunca impresso") }
    println("antes do registro")
    println(rastreador.registro)
    println(rastreador.registro.size)
}
```

```output
false
achar a chave
nota: DESCANSO
antes do registro
carregando registro
[musgo, brasa]
2
```

```notes
4 = "Ainda sem valor, e o tipo continua não nulo."
5 = "O bloco ainda não rodou: a primeira leitura vai rodá-lo."
14 = "Pergunta se `atual` foi preenchida."
20 = "Preenchida antes de qualquer leitura."
23 = "Roda, porque `nota` tem texto."
25 = "Pulado, porque `nenhuma` é null."
27 = "A primeira leitura roda o bloco e imprime a linha dele."
28 = "A segunda leitura reaproveita a lista guardada."
```

## lateinit_falha.kt

```kotlin
class Sessao {
    lateinit var token: String
}

fun main() {
    val sessao = Sessao()
    println("aberta")
    println(sessao.token)
}
```

```output
aberta
Exception in thread "main" kotlin.UninitializedPropertyAccessException: lateinit property token has not been initialized
	at Sessao.getToken(lateinit_falha.kt:2)
	at Lateinit_falhaKt.main(lateinit_falha.kt:8)
	at Lateinit_falhaKt.main(lateinit_falha.kt)
```

```notes
8 = "Lido antes de qualquer atribuição: lança, e nomeia `token`."
```

## incidente-lateinit.log

{{quiz:c4-incident-1}}

# Extra: por onde o null ainda entra

- Um valor vindo de Java tem um tipo de plataforma: Kotlin não sabe se é nulo.
- Você escolhe o tipo que dá a ele.
- Uma propriedade lida durante a construção, antes da sua linha rodar, também é `null`.

## ideia.md

```md
# Por onde o null ainda entra
- Um método Java devolve um tipo de plataforma, escrito `String!`. Kotlin não sabe se pode ser nulo, e confia em você.
- `val casa: String? = System.getProperty("x")` é a escolha cuidadosa: o compilador passa a exigir que você trate o `null`.
- `val casa: String = System.getProperty("x")` checa na hora, e lança se o valor for nulo, nomeando a chamada.
- Uma propriedade lida antes do seu inicializador rodar guarda `null`, mesmo com tipo não nulo.
- Uma chamada de um inicializador a um membro que lê uma propriedade posterior mostra isso.
- Reflexão e alguns desserializadores também preenchem campos por fora do sistema de tipos.
- Declare o tipo anulável na fronteira, e mantenha o interior não nulo.
- Veja a documentação do Kotlin, "Calling Java from Kotlin".
```

```notes
3 = "O tipo anulável é uma resposta honesta para um valor de que você não pode garantir."
4 = "A falha vem na fronteira, com a chamada nomeada."
5 = "A ordem de declaração é a ordem de inicialização."
```

## plataforma.kt

```kotlin
fun main() {
    val bruto = System.getProperty("lambdaria.casa")
    println(bruto)
    println(bruto?.length)
    val seguro: String? = System.getProperty("lambdaria.casa")
    println(seguro ?: "indefinido")
    val estrito: String = System.getProperty("lambdaria.casa")
    println(estrito.length)
}
```

```output
null
null
indefinido
Exception in thread "main" java.lang.NullPointerException: getProperty(...) must not be null
	at PlataformaKt.main(plataforma.kt:7)
	at PlataformaKt.main(plataforma.kt)
```

```notes
2 = "O tipo é `String!`: Kotlin deixa você usar dos dois jeitos."
5 = "Uma anotação anulável faz o compilador guardar o valor."
7 = "Uma anotação não nula checa aqui mesmo, e falha aqui."
```

## ordem_init.kt

```kotlin
class Caixa {
    init {
        println("espacos: ${contar()}")
    }
    val itens = listOf("corda", "lampiao")

    private fun contar(): Int = itens.size
}

fun main() {
    Caixa()
}
```

```output
Exception in thread "main" java.lang.NullPointerException: Cannot invoke "java.util.List.size()" because "this.itens" is null
	at Caixa.contar(ordem_init.kt:7)
	at Caixa.<init>(ordem_init.kt:3)
	at Ordem_initKt.main(ordem_init.kt:11)
	at Ordem_initKt.main(ordem_init.kt)
```

```notes
3 = "Roda primeiro, antes de `itens` ter valor."
5 = "Tarde demais para a chamada de cima."
7 = "Lê `itens` enquanto ele ainda é `null`."
```
