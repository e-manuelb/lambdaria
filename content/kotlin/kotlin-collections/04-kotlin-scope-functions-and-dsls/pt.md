+++
title = "Funções de escopo e DSLs"
npc = "Mestre Távio Bloco"
hello = [
  "Bem-vindo. Um bloco de código pode rodar com um objeto ao lado, e cinco funções pequenas decidem como esse objeto é visto e o que volta.",
  "Vamos aprender a escolher a certa, depois montar uma árvore com blocos dentro de blocos e ver como uma anotação impede uma chamada de cair no pai errado.",
]
after = "Bom. Configure com `apply`, observe com `also`, proteja os nulos com `?.let` e marque todo construtor."

[techniques.apply-to-configure-also-to-observe]
name = "`apply` para configurar, `also` para observar"
desc = "Use `apply` para preparar um objeto novo e ficar com ele, e `also` para olhar um objeto no caminho, como uma linha de log ou uma cópia numa lista. Os dois devolvem o objeto, então a cadeia continua."

[techniques.let-with-safe-call-for-nullables]
name = "`let` com `?.` para valores anuláveis"
desc = "Escreva `valor?.let { ... }` para rodar um bloco só quando o valor não é `null`. Dentro, `it` é o valor não nulo, e um `null` pula o bloco sem checagem escrita à mão."

[techniques.dslmarker-stops-scope-leaks]
name = "`@DslMarker` impede vazamento de escopo"
desc = "Num construtor aninhado, uma chamada que o bloco interno não tem pode alcançar o receptor externo e cair no pai errado. Marque toda classe construtora com uma anotação `@DslMarker` e o compilador recusa essa chamada."
+++

# Cinco funções de escopo

- Uma função de escopo roda um bloco sobre um objeto.
- Duas perguntas escolhem uma: como o bloco vê o objeto, e o que a chamada devolve?
- `apply` configura, `also` observa, e `valor?.let` protege um `null`.

## ideia.md

```md
# Cinco funções de escopo
- Uma função de escopo roda um bloco sobre um objeto. Duas perguntas escolhem a certa.
- Como o bloco vê o objeto: como `this` (`run`, `with`, `apply`) ou como `it` (`let`, `also`)?
- O que a chamada devolve: o resultado do bloco (`let`, `run`, `with`) ou o próprio objeto (`apply`, `also`)?
- `apply` configura: defina as propriedades e fique com o objeto. `also` observa: registre-o ou guarde-o em algum lugar, e a cadeia segue.
- `with(obj) { ... }` é um `run` com o objeto como argumento. Fica bom quando um objeto é usado muitas vezes.
- `valor?.let { ... }` roda o bloco só quando `valor` não é `null`. Dentro, `it` é o valor não nulo.
- Quando o valor é `null`, o `?.let` inteiro vale `null` e o bloco é pulado.
- Veja a documentação do Kotlin, "Scope functions".
```

```notes
4 = "`apply` e `also` devolvem o objeto. As outras devolvem o resultado do bloco."
8 = "Um receptor `null` significa que o bloco nunca roda."
```

```panel
kind = "table"
title = "As cinco funções de escopo"
header = ["Função", "Vê o objeto como", "Devolve"]
rows = [
  ["`let`", "`it`", "o resultado do bloco"],
  ["`run`, `with`", "`this`", "o resultado do bloco"],
  ["`apply`", "`this`", "o objeto"],
  ["`also`", "`it`", "o objeto"],
]
```

## escopos.kt

```kotlin
class Lanterna(var oleo: Int = 0, var cor: String = "branca")

fun main() {
    val lanterna = Lanterna().apply {
        oleo = 40
        cor = "ambar"
    }
    val vistas = mutableListOf<String>()
    val mesma = lanterna.also { vistas.add("acesa ${it.cor}") }
    println(vistas)
    println(mesma === lanterna)
    val rotulo = with(lanterna) { "lanterna $cor, oleo $oleo" }
    println(rotulo)
    val resta = lanterna.run { oleo - 15 }
    println(resta)
}
```

```output
[acesa ambar]
true
lanterna ambar, oleo 40
25
```

```notes
4 = "`apply` prepara o objeto novo e o devolve."
9 = "`also` vê o objeto como `it` e devolve o mesmo objeto."
12 = "`with` devolve a última expressão do bloco, aqui uma `String`."
14 = "`run` também devolve a última expressão, aqui um `Int`."
```

## anulaveis.kt

```kotlin
fun acharNota(id: Int): String? = if (id == 1) "ala 7" else null

fun main() {
    for (id in listOf(1, 2)) {
        acharNota(id)?.let { println("nota $id: $it") }
    }
    val mostrada = acharNota(2)?.let { "[$it]" } ?: "nenhuma"
    println(mostrada)
    val tamanho = acharNota(1)?.let { it.length }
    println(tamanho)
}
```

```output
nota 1: ala 7
nenhuma
5
```

```notes
5 = "Para o id 2 a nota é `null`, então o bloco é pulado."
7 = "`?.let` dá `null` quando o valor é `null`, e `?:` escolhe um padrão."
9 = "Com um valor, `?.let` dá o resultado do bloco."
```

## incidente-alerta.log

{{quiz:c1-incident-1}}

# Lambdas com receptor

- Uma lambda com receptor tem um tipo como `Mochila.() -> Unit`.
- Dentro dela, `this` é o receptor e seus membros dispensam prefixo.
- Blocos aninhados têm vários `this`: um nome solto vai para o mais interno.

## ideia.md

```md
# Lambdas com receptor
- Uma lambda com receptor tem um tipo como `Mochila.() -> Unit`: uma função que você chama sobre uma `Mochila`.
- Dentro da lambda, `this` é essa `Mochila`, então você escreve `guardar("corda")` sem `mochila.` na frente.
- `apply`, `run` e `with` recebem esse tipo de lambda. `let` e `also` recebem um `(T) -> R` comum e dão `it`.
- Uma função que recebe uma `Mochila.() -> Unit` pode criar o objeto, chamar o bloco nele e devolvê-lo.
- O tipo vale para valores também: `val grito: String.() -> String` se chama `"pare".grito()`.
- Blocos aninhados têm vários `this`. Um nome solto vai para o mais interno que o tem.
- Para alcançar um externo, dê um rótulo à lambda, `apply sala@{ ... }`, e escreva `this@sala`.
- Veja a documentação do Kotlin, "Scope functions".
```

```notes
2 = "O bloco roda como se fosse um método da `Mochila`."
7 = "Num bloco aninhado, `nome` significa o `this` mais interno."
8 = "Um rótulo dá ao receptor externo um nome que você alcança."
```

## receptor.kt

```kotlin
class Mochila {
    val itens = mutableListOf<String>()

    fun guardar(nome: String) {
        itens.add(nome)
    }
}

fun mochila(montar: Mochila.() -> Unit): Mochila {
    val resultado = Mochila()
    resultado.montar()
    return resultado
}

val grito: String.() -> String = { uppercase() + "!" }

fun main() {
    val bolsa = mochila {
        guardar("corda")
        guardar("tocha")
    }
    println(bolsa.itens)
    println("pare".grito())
    println(grito("vai"))
}
```

```output
[corda, tocha]
PARE!
VAI!
```

```notes
9 = "O parâmetro é uma função que você chama sobre uma `Mochila`."
11 = "O bloco roda sobre `resultado`, como um método rodaria."
15 = "Um valor também pode ter um tipo com receptor."
19 = "`guardar` dispensa `mochila.`: o `this` do bloco é uma `Mochila`."
24 = "Uma função com receptor também o recebe como primeiro argumento."
```

## aninhado.kt

```kotlin
class Guarda(var nome: String)

class Sala(var nome: String) {
    var guarda = Guarda("nenhum")
}

fun main() {
    val sala = Sala("cofre").apply sala@{
        guarda = Guarda("Brann").apply {
            nome = "$nome guarda ${this@sala.nome}"
        }
        nome = nome.uppercase()
    }
    println(sala.nome)
    println(sala.guarda.nome)
}
```

```output
COFRE
Brann guarda cofre
```

```notes
8 = "O rótulo `sala@` dá nome ao receptor externo."
10 = "O `nome` atribuído e o `$nome` são do guarda. `this@sala.nome` é o da sala."
12 = "Aqui fora, `nome` é o da sala de novo."
```

## armadilha-aninhado.kt

{{quiz:c2-trap-1}}

# Um construtor com tipos seguros

- Um construtor recebe um bloco com receptor, cria um objeto, roda o bloco e o devolve.
- Uma função por nível faz o aninhamento do código casar com o dos dados.
- O compilador confere cada chamada, e a biblioteca padrão também tem construtores pequenos.

## ideia.md

```md
# Um construtor com tipos seguros
- Um construtor é uma função que recebe um bloco com receptor, cria um objeto, roda o bloco nele e o devolve.
- Cada nível da árvore tem sua função: `cardapio { }` monta um `Cardapio`, e dentro dele `secao("Sopas") { }` monta uma `Secao`.
- `Cardapio().apply(montar)` faz os três passos numa linha.
- O aninhamento do código é o aninhamento dos dados, e o compilador confere toda chamada: `prato` existe só numa `Secao`.
- A biblioteca tem construtores pequenos próprios: `buildString { append("a") }` e `buildList { add(1) }`.
- Veja a documentação do Kotlin, "Type-safe builders".
```

```notes
4 = "Criar, rodar o bloco, devolver: tudo numa chamada."
5 = "Uma chamada que o receptor não tem é erro antes de o programa rodar."
```

## cardapio.kt

```kotlin
class Prato(val nome: String, val preco: Int)

class Secao(val titulo: String) {
    val pratos = mutableListOf<Prato>()

    fun prato(nome: String, preco: Int) {
        pratos.add(Prato(nome, preco))
    }
}

class Cardapio {
    val secoes = mutableListOf<Secao>()

    fun secao(titulo: String, montar: Secao.() -> Unit) {
        secoes.add(Secao(titulo).apply(montar))
    }

    fun montarTexto(): String = buildString {
        for (s in secoes) {
            appendLine(s.titulo)
            for (p in s.pratos) appendLine("  ${p.nome} ${p.preco}")
        }
    }
}

fun cardapio(montar: Cardapio.() -> Unit): Cardapio = Cardapio().apply(montar)

fun main() {
    val taverna = cardapio {
        secao("Sopas") {
            prato("alho", 4)
            prato("feijao", 3)
        }
        secao("Assados") {
            prato("javali", 9)
        }
    }
    print(taverna.montarTexto())
}
```

```output
Sopas
  alho 4
  feijao 3
Assados
  javali 9
```

```notes
14 = "`secao` recebe um bloco cujo receptor é uma `Secao`."
15 = "`apply(montar)` cria, preenche e guarda a seção."
26 = "O construtor de topo faz o mesmo para o `Cardapio`."
31 = "`prato` é membro de `Secao`, então só funciona neste bloco."
```

## construtores.kt

```kotlin
fun main() {
    val quadrados = buildList {
        for (n in 1..4) add(n * n)
    }
    val linha = buildString {
        append("quadrados:")
        for (q in quadrados) append(" ").append(q)
    }
    println(linha)
}
```

```output
quadrados: 1 4 9 16
```

```notes
2 = "`buildList` roda o bloco sobre uma lista que cresce e a devolve."
5 = "`buildString` faz o mesmo com um construtor de texto."
```

# DslMarker e o vazamento

- Dentro de um bloco aninhado, uma chamada que o receptor interno não tem pode alcançar o externo.
- Ela compila e cai no pai errado.
- `@DslMarker` faz o compilador recusar essa chamada.

## ideia.md

```md
# DslMarker e o vazamento
- Um bloco aninhado tem dois receptores: o interno e o externo. Uma chamada que o interno não tem vai para o externo.
- Esse é o vazamento: `item("lente")` dentro de `caixa { }` compila, porque a `Prateleira` em volta tem um `item`.
- A lente cai no pai errado, e nada avisa.
- `@DslMarker` marca uma anotação. Ponha essa anotação em toda classe construtora da DSL.
- Dois receptores com a mesma marca não podem ser implícitos ao mesmo tempo: nomes soltos alcançam só o mais interno.
- O receptor externo continua disponível quando você o pede por rótulo: `this@prateleira.item("lente")`.
- Veja a documentação do Kotlin, "Type-safe builders".
```

```notes
2 = "Um receptor externo responde a qualquer chamada que o interno não tem."
5 = "A marca é uma anotação comum, marcada com `@DslMarker`."
7 = "Se você quer o pai externo, o rótulo diz isso."
```

## vazamento.kt

```kotlin
class Caixa(val rotulo: String) {
    val etiquetas = mutableListOf<String>()

    fun etiqueta(texto: String) {
        etiquetas.add(texto)
    }
}

class Prateleira(val titulo: String) {
    val itens = mutableListOf<String>()
    val caixas = mutableListOf<Caixa>()

    fun item(nome: String) {
        itens.add(nome)
    }

    fun caixa(rotulo: String, montar: Caixa.() -> Unit) {
        caixas.add(Caixa(rotulo).apply(montar))
    }
}

fun prateleira(titulo: String, montar: Prateleira.() -> Unit): Prateleira = Prateleira(titulo).apply(montar)

fun main() {
    val ferramentas = prateleira("ferramentas") {
        item("serra")
        caixa("fragil") {
            etiqueta("vidro")
            item("lente")
        }
    }
    println(ferramentas.itens)
    for (c in ferramentas.caixas) println("${c.rotulo}: ${c.etiquetas}")
}
```

```output
[serra, lente]
fragil: [vidro]
```

```notes
29 = "`Caixa` não tem `item`, então a chamada vai para a prateleira em volta."
32 = "A lente está na prateleira, não na caixa."
33 = "A caixa guarda só a etiqueta."
```

## recusado.kt

```kotlin
@DslMarker
annotation class LojaDsl

@LojaDsl
class Caixa(val rotulo: String) {
    val etiquetas = mutableListOf<String>()

    fun etiqueta(texto: String) {
        etiquetas.add(texto)
    }
}

@LojaDsl
class Prateleira(val titulo: String) {
    val itens = mutableListOf<String>()
    val caixas = mutableListOf<Caixa>()

    fun item(nome: String) {
        itens.add(nome)
    }

    fun caixa(rotulo: String, montar: Caixa.() -> Unit) {
        caixas.add(Caixa(rotulo).apply(montar))
    }
}

fun prateleira(titulo: String, montar: Prateleira.() -> Unit): Prateleira = Prateleira(titulo).apply(montar)

fun main() {
    val ferramentas = prateleira("ferramentas") {
        item("serra")
        caixa("fragil") {
            etiqueta("vidro")
            item("lente")
        }
    }
    println(ferramentas.itens)
}
```

```output
recusado.kt:34:13: error: 'fun item(nome: String): Unit' cannot be called in this context with an implicit receiver. Use an explicit receiver if necessary.
            item("lente")
            ^^^^
```

```notes
1 = "A anotação de marca desta DSL."
5 = "Toda classe construtora leva a marca."
34 = "A chamada que vazava agora é recusada."
```

## incidente-vazamento.log

{{quiz:c4-incident-1}}

# Extra: convenções de operador

- Alguns nomes de função são operadores: `plus` é `+`, `get` é `[ ]`, `invoke` é `( )`.
- Eles fazem seu tipo ler como um tipo nativo.
- Enganam quando o operador não significa o que o símbolo sugere.

## ideia.md

```md
# Convenções de operador
- Uma função marcada `operator` com um nome fixo dá um símbolo ao seu tipo: `plus` para `+`, `get` para `x[i]`, `invoke` para `x(...)`.
- `a + b` é `a.plus(b)`. `bolsa["prata"]` é `bolsa.get("prata")`. `raio("orco")` é `raio.invoke("orco")`.
- Use um operador quando o símbolo significa o mesmo que na aritmética ou na indexação. `Moedas + Moedas` é um bom caso.
- Um operador que faz outra coisa engana o leitor: um `+` que grava um arquivo esconde o trabalho.
- `+=` é a armadilha. Numa `var` com uma lista só de leitura, ele monta uma lista nova e reatribui a variável.
- Numa `val` com uma lista mutável, ele chama `plusAssign` e muda a lista no lugar.
- Numa `val` com uma lista só de leitura, ele não compila: não há variável para reatribuir.
- Veja a documentação do Kotlin, "Operator overloading".
```

```notes
3 = "Cada símbolo é só uma chamada a uma função de nome fixo."
6 = "Uma lista nova: outros nomes da lista antiga não veem a mudança."
7 = "A mesma lista: todo nome dela vê a mudança."
```

## operadores.kt

```kotlin
data class Moedas(val ouro: Int, val prata: Int) {
    operator fun plus(outra: Moedas) = Moedas(ouro + outra.ouro, prata + outra.prata)

    operator fun get(tipo: String): Int = when (tipo) {
        "ouro" -> ouro
        "prata" -> prata
        else -> 0
    }
}

class Feitico(val nome: String) {
    operator fun invoke(alvo: String) = "$nome atinge $alvo"
}

fun main() {
    val bolsa = Moedas(1, 5) + Moedas(2, 7)
    println(bolsa)
    println(bolsa["prata"])
    val raio = Feitico("raio")
    println(raio("orco"))
}
```

```output
Moedas(ouro=3, prata=12)
12
raio atinge orco
```

```notes
2 = "`+` chama esta função."
4 = "`bolsa[\"prata\"]` chama esta função."
12 = "`raio(\"orco\")` chama esta função."
```

## mais_igual.kt

```kotlin
fun main() {
    var nomes = listOf("Ana")
    val apelido = nomes
    nomes += "Bo"
    println(nomes)
    println(apelido)
    val tropa = mutableListOf("Cy")
    val vista = tropa
    tropa += "Di"
    println(vista)
}
```

```output
[Ana, Bo]
[Ana]
[Cy, Di]
```

```notes
4 = "Uma lista nova é montada e `nomes` passa a apontar para ela."
9 = "A lista mutável muda no lugar, então `vista` enxerga `Di`."
```

## incidente-avisos.log

{{quiz:c5-incident-1}}
