+++
title = "Data classes, igualdade e boxing"
npc = "Mestre Teodoro Valor"
hello = [
  "Bem-vindo à sala das balanças. Aqui perguntamos o que é um valor, e quando dois deles são o mesmo.",
  "Algumas coisas valem pelo conteúdo. Outras valem só pelo nome. Aprenda a distinguir.",
]
after = "Bem pesado. Compare pelo conteúdo, marque seus ids com tipos próprios, e as balanças não vão mentir para você."

[techniques.data-class-for-values]
name = "Data class para valores"
desc = "Declare como `data class` a classe que só carrega valores, para `equals`, `hashCode`, `toString` e `copy` seguirem as propriedades. Mantenha essas propriedades `val`."

[techniques.equals-for-content]
name = "== para conteúdo, === para identidade"
desc = "Use `==` para perguntar se dois valores são iguais. Deixe `===` para a rara pergunta de se dois nomes guardam o mesmo objeto, e nunca o use em números ou ids."

[techniques.value-class-ids]
name = "Value classes para ids"
desc = "Embrulhe o id numa `@JvmInline value class`, para a função que pede um `JogadorId` recusar um `ObjetoId` na compilação, sem objeto extra na execução."
+++

# Data classes

- `data` antes de uma classe pede ao compilador que escreva `equals`, `hashCode`, `toString` e `copy`.
- Eles seguem as propriedades do construtor primário.
- A desestruturação lê essas propriedades em ordem.

## ideia.md

```md
# Data classes
- Escreva `data` antes de uma classe com construtor primário, e o compilador monta membros a partir das propriedades.
- `toString` mostra o nome e cada propriedade: `Saque(nome=Rubi, ouro=50)`.
- `equals` e `hashCode` comparam as propriedades, então dois objetos com os mesmos valores são iguais.
- `copy` cria um objeto novo e muda só as propriedades que você nomear. O original fica como estava.
- A desestruturação, `val (nome, ouro) = saque`, lê as propriedades na ordem do construtor, não pelo nome.
- Uma propriedade declarada no corpo da classe não participa de nada disso.
- Veja a documentação do Kotlin, "Data classes".
```

```notes
6 = "A ordem é a do construtor. Troque os nomes e os valores trocam também."
7 = "Só o construtor primário conta para `equals`, `hashCode`, `copy` e `toString`."
```

## saque.kt

```kotlin
data class Saque(val nome: String, val ouro: Int)

fun main() {
    val a = Saque("Rubi", 50)
    val b = Saque("Rubi", 50)
    println(a)
    println(a == b)
    println(a.hashCode() == b.hashCode())
    val maior = a.copy(ouro = 80)
    println(maior)
    val (nome, ouro) = maior
    println("$nome vale $ouro")
}
```

```output
Saque(nome=Rubi, ouro=50)
true
true
Saque(nome=Rubi, ouro=80)
Rubi vale 80
```

```notes
1 = "Uma palavra, `data`, e os quatro membros seguem as duas propriedades."
8 = "Objetos iguais também precisam ter o mesmo código de hash."
9 = "Um objeto novo: `a` continua com seus 50."
11 = "A desestruturação pega `nome` primeiro e `ouro` depois."
```

## incidente-carrinho.log

{{quiz:c1-incident-1}}

# Igualdade

- `==` pergunta se o conteúdo é igual, e `===` se é o mesmo objeto.
- Uma classe comum herda um `equals` que é identidade.
- Sobrescreva `equals` e `hashCode` juntos, ou use `data`.

## ideia.md

```md
# Igualdade
- `a == b` chama `a.equals(b)`, e é seguro quando `a` é `null`. Pergunta: mesmo conteúdo?
- `a === b` pergunta: o mesmo objeto na memória? Não pode ser sobrescrito.
- Uma classe comum herda `equals` de `Any`, e esse é identidade. Dois objetos `Simples(1)` são diferentes.
- Uma classe pode sobrescrever `equals` e `hashCode` juntos. Objetos iguais devem dar o mesmo código de hash.
- Uma data class escreve os dois para você.
- Use `==` para ids, nomes e quantias. Pergunte `===` só quando a dúvida for mesmo sobre um objeto.
- Compare com o Rust do Lambdaria: `MasterId` em `crates/shared/src/content.rs` deriva `PartialEq`, então a igualdade ali também é por conteúdo.
- Veja a documentação do Kotlin, "Equality".
```

```notes
4 = "Sem sobrescrita, o `equals` herdado só diz se é o mesmo objeto."
5 = "Objetos iguais com hash diferente quebram toda coleção baseada em hash."
```

## igualdade.kt

```kotlin
class Simples(val codigo: Int)

class SobMedida(val codigo: Int) {
    override fun equals(other: Any?): Boolean = other is SobMedida && other.codigo == codigo
    override fun hashCode(): Int = codigo
}

data class Marca(val codigo: Int)

fun main() {
    println(Simples(1) == Simples(1))
    println(SobMedida(1) == SobMedida(1))
    println(Marca(1) == Marca(1))
    val primeira = Marca(1)
    val mesma = primeira
    println(primeira === mesma)
    println(Marca(1) === Marca(1))
}
```

```output
false
true
true
true
false
```

```notes
1 = "Sem `equals`: dois `Simples(1)` nunca são iguais."
4 = "Primeiro `other is SobMedida`, depois o conteúdo. É o que `data` escreve para você."
5 = "Sempre sobrescreva junto com `equals`."
11 = "Objetos diferentes, mesma identidade herdada: false."
16 = "O mesmo objeto sob dois nomes: true."
17 = "Conteúdo igual, mas dois objetos: false."
```

## incidente-ids.log

{{quiz:c2-incident-1}}

# Boxing

- Um `Int` não nulo é primitivo quando dá. Um `Int?` é um objeto embrulhado.
- `===` em números embrulhados compara as caixas, então use `==`.
- `IntArray` guarda primitivos. `Array<Int>` guarda uma caixa por posição.

## ideia.md

```md
# Boxing
- Um `Int` não nulo é um `int` simples da JVM quando dá. Um `Int?` precisa de lugar para o `null`, então é um objeto `Integer` embrulhado.
- Embrulhar aloca. Duas caixas com 1000 dentro são dois objetos.
- `==` em dois `Int?` compara os números. `===` compara as caixas, e dá `false` para valores grandes.
- A JVM guarda em cache as caixas dos números pequenos, de -128 a 127. É detalhe da plataforma, não regra para usar.
- `IntArray` é um `int[]`: os valores ficam lado a lado. `Array<Int>` é um `Integer[]`: um objeto por posição.
- Escolha `IntArray` para muitos números, e `Array<Int>` só quando uma API pedir.
- Nunca compare números com `===`.
- Veja a documentação do Kotlin, "Equality" e "Arrays".
```

```notes
2 = "Todo `Int?` que guarda um número paga o custo de uma caixa."
5 = "Por isso `===` em números pequenos pode dar `true` e em grandes `false`. Não dependa disso."
```

## caixas.kt

```kotlin
fun grande(): Int? = 1000
fun pequeno(): Int? = 7

fun main() {
    val a = grande()
    val b = grande()
    println(a == b)
    println(a === b)
    println(pequeno() === pequeno())
    val plano = intArrayOf(1, 2, 3)
    val caixas = arrayOf(1, 2, 3)
    println(plano.javaClass.simpleName)
    println(caixas.javaClass.simpleName)
}
```

```output
true
false
true
int[]
Integer[]
```

```notes
1 = "O tipo de retorno `Int?` obriga uma caixa a cada chamada."
7 = "Conteúdo: os dois são 1000."
8 = "Duas caixas fora do cache pequeno: não são o mesmo objeto."
9 = "7 está dentro do cache, então as duas chamadas dividem uma caixa."
12 = "Um `int[]`, sem caixas."
13 = "Um `Integer[]`, uma caixa por posição."
```

## incidente-memoria.log

{{quiz:c3-incident-1}}

# Value classes

- `@JvmInline value class` embrulha um valor num tipo próprio.
- Na execução, costuma ser só o valor embrulhado.
- Dois embrulhos do mesmo tipo por baixo continuam sendo tipos diferentes.

## ideia.md

```md
# Value classes
- Uma `value class` tem exatamente um `val` no construtor primário. Na JVM, escreva `@JvmInline` antes dela.
- Para o compilador é um tipo novo: um `JogadorId` não é um `Int` nem um `ObjetoId`.
- Na execução costuma ser só o `Int` embrulhado, sem objeto extra. Usada como `JogadorId?` ou como `Any`, ela é embrulhada de novo.
- Seus `equals`, `hashCode` e `toString` seguem o valor embrulhado, como numa data class.
- Ela não pode ser estendida, e não pode guardar outro estado no corpo.
- Use para ids: uma função que pede um `JogadorId` recusa um `ObjetoId` antes de o programa rodar.
- Compare com o Rust do Lambdaria: `MasterId` e `BossId` em `crates/shared/src/content.rs` são newtypes, então um id de chefe não entra onde se espera um id de mestre.
- Veja a documentação do Kotlin, "Inline value classes".
```

```notes
4 = "Sem alocação no caso comum. A segurança é paga na compilação."
7 = "Dois parâmetros `Int` simples aceitariam qualquer id, em qualquer ordem."
```

## ids.kt

```kotlin
@JvmInline
value class JogadorId(val bruto: Int)

@JvmInline
value class ObjetoId(val bruto: Int)

fun descrever(dono: JogadorId, objeto: ObjetoId) = "jogador ${dono.bruto} tem o objeto ${objeto.bruto}"

fun main() {
    val dono = JogadorId(7)
    val objeto = ObjetoId(7)
    println(descrever(dono, objeto))
    println(dono == JogadorId(7))
    println(dono)
}
```

```output
jogador 7 tem o objeto 7
true
JogadorId(bruto=7)
```

```notes
1 = "A anotação pede a forma sem caixa na JVM."
7 = "Os parâmetros têm dois tipos distintos, mesmo que os dois embrulhem um `Int`."
13 = "`==` compara os valores embrulhados."
14 = "`toString` mostra a classe e sua propriedade."
```

## ids_trocados.kt

```kotlin
@JvmInline
value class JogadorId(val bruto: Int)

@JvmInline
value class ObjetoId(val bruto: Int)

fun descrever(dono: JogadorId, objeto: ObjetoId) = "jogador ${dono.bruto} tem o objeto ${objeto.bruto}"

fun main() {
    println(descrever(ObjetoId(7), JogadorId(7)))
}
```

```output
ids_trocados.kt:10:23: error: argument type mismatch: actual type is 'ObjetoId', but 'JogadorId' was expected.
    println(descrever(ObjetoId(7), JogadorId(7)))
                      ^^^^^^^^^^^
ids_trocados.kt:10:36: error: argument type mismatch: actual type is 'JogadorId', but 'ObjetoId' was expected.
    println(descrever(ObjetoId(7), JogadorId(7)))
                                   ^^^^^^^^^^^^
```

```notes
10 = "Os argumentos estão na ordem errada, e o compilador recusa."
```

# Extra: um var como chave

- Um conjunto de hash guarda cada elemento pelo seu `hashCode`.
- Uma data class tira o hash das propriedades, até de um `var`.
- Mude a propriedade depois de adicionar, e o conjunto procura no lugar errado.

## ideia.md

```md
# Um var como chave
- Um `HashSet` e um `HashMap` guardam o elemento numa posição escolhida pelo seu `hashCode`.
- Numa data class, o `hashCode` vem das propriedades do construtor. Um `var` entre elas pode mudar.
- Mude o objeto depois de adicioná-lo, e o código de hash muda enquanto ele fica na posição antiga.
- `contains` passa a olhar a posição nova, não acha nada e diz `false`. O objeto continua no conjunto, e `size` ainda o conta.
- Correções: declare as propriedades `val` e use `copy` para mudar uma, ou nunca mude um objeto que é chave.
- Veja a documentação do Kotlin, "Data classes".
```

```notes
4 = "A posição foi escolhida uma vez, no `add`. Nada move o objeto depois."
6 = "Uma chave imutável não se perde assim."
```

## chave_mutavel.kt

```kotlin
data class Celula(var x: Int, var y: Int)

fun main() {
    val vistas = HashSet<Celula>()
    val celula = Celula(1, 2)
    vistas.add(celula)
    println(vistas.contains(celula))
    celula.x = 5
    println(vistas.contains(celula))
    println(vistas.size)
    println(vistas.any { it == celula })
}
```

```output
true
false
1
true
```

```notes
1 = "As duas propriedades são `var`, e as duas entram no `hashCode`."
9 = "O conjunto olha a posição do hash novo e não acha nada."
11 = "Uma varredura com `==` ainda acha: o objeto nunca saiu."
```

## armadilha-chave.kt

{{quiz:c5-trap-1}}
