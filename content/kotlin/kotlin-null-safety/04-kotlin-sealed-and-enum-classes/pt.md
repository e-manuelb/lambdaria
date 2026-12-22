+++
title = "Classes sealed e enum"
npc = "Mestra Orsolya Cais"
hello = [
  "Bem-vindo ao galpão de triagem. Cada encomenda tem sua faixa, e encomenda sem faixa é problema.",
  "Um bom tipo lista todos os casos que pode ser, e faz o compilador contá-los por você.",
]
after = "Bom. Quando a lista de casos é fechada, um caso novo não passa despercebido."

[techniques.sealed-over-status-strings]
name = "Sealed em vez de texto de status"
desc = "Modele os estados de uma coisa como um tipo sealed cujos casos carregam os próprios dados. Um texto mais campos anuláveis deixa o código escrever estados que não podem existir."

[techniques.when-without-else]
name = "when sem else sobre tipos sealed"
desc = "Deixe o `else` fora de um `when` sobre um tipo sealed ou um enum. Assim o compilador recusa o código quando surge um caso novo, em vez de mandá-lo para um padrão."

[techniques.enums-carry-data]
name = "Enums que carregam dados"
desc = "Para um conjunto fixo de constantes, dê ao enum propriedades e funções, e leia tudo por `entries`. Não mantenha uma tabela paralela de nomes e números."
+++

# Classes enum

- Uma classe enum é um conjunto fixo de constantes, e cada uma pode carregar propriedades.
- `entries` lista as constantes na ordem em que foram declaradas.
- Um enum pode ter funções, e `valueOf` acha uma constante pelo nome.

## ideia.md

```md
# Classes enum
- `enum class Envio { PADRAO, EXPRESSO }` declara um conjunto fixo de constantes. Nenhum outro valor do tipo existe.
- Cada constante pode carregar dados: os parâmetros do construtor vêm depois do nome, `EXPRESSO("expresso", 2)`.
- Um enum pode ter funções. Um `;` encerra a lista de constantes quando há membros depois.
- `entries` é a lista de todas as constantes, na ordem escrita. Ela substitui o antigo `values()`.
- Toda constante tem um `name` e um `ordinal`, a posição dela. `valueOf("EXPRESSO")` acha uma pelo nome, e lança erro se nenhuma bater.
- Ponha os dados no enum, não numa tabela ao lado: uma constante nova traz os próprios dados.
- Veja a documentação do Kotlin, "Enum classes".
```

```notes
3 = "Cada constante chama o construtor, então dado e constante ficam juntos."
5 = "`entries` é uma lista, então `filter` e `map` funcionam nela."
```

## envio.kt

```kotlin
enum class Envio(val rotulo: String, val dias: Int, val taxa: Int) {
    PADRAO("padrão", 5, 0),
    EXPRESSO("expresso", 2, 15),
    NOTURNO("noturno", 1, 30);

    fun eMaisRapidoQue(outro: Envio) = dias < outro.dias
}

fun main() {
    for (opcao in Envio.entries) {
        println("${opcao.name}: ${opcao.rotulo}, ${opcao.dias} dias, taxa ${opcao.taxa}")
    }
    val escolhido = Envio.valueOf("EXPRESSO")
    println("${escolhido.ordinal} ${escolhido.eMaisRapidoQue(Envio.PADRAO)}")
    println(Envio.entries.filter { it.taxa < 20 })
}
```

```output
PADRAO: padrão, 5 dias, taxa 0
EXPRESSO: expresso, 2 dias, taxa 15
NOTURNO: noturno, 1 dias, taxa 30
1 true
[PADRAO, EXPRESSO]
```

```notes
1 = "O cabeçalho lista os dados que toda constante carrega."
4 = "O `;` fecha as constantes, e os membros vêm depois."
10 = "`entries` entrega as constantes na ordem escrita."
13 = "`valueOf` acha uma constante pelo nome."
14 = "`ordinal` é a posição, contada a partir de 0."
15 = "O `toString` padrão de uma constante é o `name` dela."
```

## incidente-frete.log

{{quiz:c1-incident-1}}

# Classes e interfaces sealed

- Um tipo sealed lista todos os subtipos diretos, e eles ficam no mesmo pacote e módulo.
- Cada caso pode carregar os próprios dados.
- Os casos são classes, data classes ou objetos.

## ideia.md

```md
# Classes e interfaces sealed
- `sealed interface Pagamento` declara um tipo que só o módulo que o declara pode estender. Todos os subtipos diretos são conhecidos na compilação.
- Cada subtipo é uma classe própria, então cada caso carrega dados diferentes. Um `data object` é um caso sem dados.
- Um enum tem uma instância por constante. Um tipo sealed tem quantas instâncias de cada caso forem precisas.
- Uma `sealed class` pode guardar estado e um construtor para os subtipos. Uma `sealed interface` não pode, e deixa um subtipo implementar várias.
- Um tipo sealed não pode ser construído, e um subtipo fora do pacote e do módulo dele é recusado.
- Veja a documentação do Kotlin, "Sealed classes and interfaces".
```

```notes
3 = "Cada caso tem sua forma: `Cartao` tem um número, `Dinheiro` não tem nada."
4 = "Podem existir muitos `Cartao`, um por pagamento."
```

```panel
kind = "table"
title = "Enum ou sealed"
header = ["Pergunta", "Enum", "Sealed"]
rows = [
  ["Instâncias por caso", "exatamente uma", "quantas forem precisas"],
  ["Dados por caso", "os mesmos campos para todos", "campos diferentes por caso"],
  ["Casos conhecidos pelo compilador", "sim", "sim"],
]
```

## pagamento.kt

```kotlin
sealed interface Pagamento

data class Cartao(val final4: String) : Pagamento
data class Vale(val codigo: String, val valor: Int) : Pagamento
data object Dinheiro : Pagamento

fun main() {
    val pagamentos: List<Pagamento> = listOf(Cartao("4242"), Vale("PRIMAVERA", 20), Dinheiro)
    for (pagamento in pagamentos) println(pagamento)
}
```

```output
Cartao(final4=4242)
Vale(codigo=PRIMAVERA, valor=20)
Dinheiro
```

```notes
1 = "`sealed` fecha a lista: só este módulo pode somar um subtipo."
3 = "Um caso com o número de um cartão."
4 = "Um caso com dados diferentes."
5 = "Um caso que é um único objeto, sem dados."
8 = "Os três são `Pagamento`, então cabem numa lista só."
```

# when exaustivo

- Um `when` usado como expressão precisa cobrir todos os casos.
- Sobre um tipo sealed ou um enum, cobrir todos os casos dispensa o `else`.
- Deixar um caso de fora é erro de compilação.

## ideia.md

```md
# when exaustivo
- Um `when` que devolve um valor precisa cobrir todos os casos possíveis, ou não compila.
- Sobre um tipo sealed ou um enum, o compilador conhece os casos. Cobrir cada um basta, sem `else`.
- Dentro do ramo `is Cartao ->`, o valor sofre smart cast para `Cartao`, então `pagamento.final4` é permitido.
- Um `data object` é casado pelo nome, sem `is`.
- Some um caso ao tipo sealed, e cada `when` desses deixa de compilar até tratar o caso novo.
- Esse erro é uma lista dos lugares a atualizar. Um `else` o desligaria.
- Compare com o Rust do Lambdaria: `ClientMsg` e `ServerMsg` em `crates/shared/src/protocol.rs` são enums, então o conjunto de mensagens é fechado e cada `match` sobre eles precisa tratar todas.
- Veja a documentação do Kotlin, "Control flow", sobre o `when`.
```

```notes
4 = "O smart cast dá acesso aos campos daquele caso."
5 = "Um caso objeto é comparado por identidade, sem `is`."
```

## recibo.kt

```kotlin
sealed interface Pagamento
data class Cartao(val final4: String) : Pagamento
data class Vale(val codigo: String, val valor: Int) : Pagamento
data object Dinheiro : Pagamento

fun descrever(pagamento: Pagamento): String = when (pagamento) {
    is Cartao -> "cartão final ${pagamento.final4}"
    is Vale -> "vale ${pagamento.codigo} de ${pagamento.valor}"
    Dinheiro -> "dinheiro"
}

fun main() {
    println(descrever(Cartao("4242")))
    println(descrever(Vale("PRIMAVERA", 20)))
    println(descrever(Dinheiro))
}
```

```output
cartão final 4242
vale PRIMAVERA de 20
dinheiro
```

```notes
6 = "Um `when` como corpo: ele dá o valor da função."
7 = "`pagamento` é um `Cartao` aqui, então `final4` fica visível."
9 = "O último caso. Sem `else`: os três casos são todos eles."
```

## when_faltando.kt

```kotlin
sealed interface Pagamento
data class Cartao(val final4: String) : Pagamento
data class Vale(val codigo: String) : Pagamento
data object Dinheiro : Pagamento

fun descrever(pagamento: Pagamento): String = when (pagamento) {
    is Cartao -> "cartão"
    Dinheiro -> "dinheiro"
}

fun main() {
    println(descrever(Dinheiro))
}
```

```output
when_faltando.kt:6:47: error: 'when' expression must be exhaustive. Add the 'is Vale' branch or an 'else' branch.
fun descrever(pagamento: Pagamento): String = when (pagamento) {
                                              ^^^^
```

```notes
6 = "Um `when` como expressão sobre um tipo sealed, com um caso de fora."
```

## armadilha-else.kt

{{quiz:c3-trap-1}}

# Modelando estados

- Um texto de status mais campos anuláveis pode guardar combinações sem sentido.
- Um tipo sealed dá a cada estado os próprios campos.
- Uma transição é uma função de um estado para um estado.

## ideia.md

```md
# Modelando estados
- Primeira tentativa comum: `status: String`, `recibo: String?`, `rastreio: String?`. Nada impede `status = "enviado"` sem recibo.
- Com um tipo sealed, cada estado carrega o que precisa: `Pago` tem um recibo, e `Enviado` tem um recibo e um código de rastreio.
- Um estado sem recibo não pode ser escrito como `Enviado`, porque o construtor pede um.
- Uma transição é uma função: recebe um estado e devolve o próximo.
- Um evento que não cabe no estado atual devolve o mesmo estado, ou outro caso, como mandam as regras.
- Cada transição é um `when` exaustivo, então um estado novo obriga toda transição a decidir o que fazer com ele.
- Veja a documentação do Kotlin, "Sealed classes and interfaces".
```

```notes
2 = "O tipo permite combinações sem sentido."
3 = "A forma de `Enviado` exige os dois campos."
7 = "Todos os casos do estado são decididos num lugar só."
```

```panel
kind = "flow"
title = "Estados do pedido"
steps = [
  "Criado",
  "Pago(recibo)",
  "Enviado(recibo, rastreio)",
]
```

## estado_pedido.kt

```kotlin
sealed interface EstadoPedido
data object Criado : EstadoPedido
data class Pago(val recibo: String) : EstadoPedido
data class Enviado(val recibo: String, val rastreio: String) : EstadoPedido
data object Cancelado : EstadoPedido

fun pagar(estado: EstadoPedido, recibo: String): EstadoPedido = when (estado) {
    Criado -> Pago(recibo)
    is Pago, is Enviado, Cancelado -> estado
}

fun enviar(estado: EstadoPedido, rastreio: String): EstadoPedido = when (estado) {
    is Pago -> Enviado(estado.recibo, rastreio)
    Criado, is Enviado, Cancelado -> estado
}

fun main() {
    var pedido: EstadoPedido = Criado
    pedido = enviar(pedido, "T-1")
    println(pedido)
    pedido = pagar(pedido, "R-7")
    pedido = enviar(pedido, "T-1")
    println(pedido)
}
```

```output
Criado
Enviado(recibo=R-7, rastreio=T-1)
```

```notes
4 = "Nenhum `Enviado` existe sem recibo."
7 = "Uma transição: de um estado para o próximo."
9 = "Todos os outros estados ficam como estão."
13 = "Só um pedido pago pode ser enviado, e ele guarda o recibo."
19 = "Enviar antes de pagar não muda nada."
```

## incidente-pedido.log

{{quiz:c4-incident-1}}

# Extra: sealed, enum ou aberto

- Enum para constantes de mesma forma, sealed para casos com dados diferentes.
- Uma hierarquia aberta deixa qualquer código somar subtipos, então nenhum `when` pode ser exaustivo.
- Um `else` num `when` esconde todo caso somado depois.

## ideia.md

```md
# Sealed, enum ou aberto
- Mesmos campos em todo caso e uma instância cada: use uma `enum class`.
- Dados diferentes por caso, e a lista é sua para controlar: use um tipo `sealed`.
- Outros módulos precisam somar os próprios tipos: use uma classe `open` ou uma interface, e abra mão do `when` exaustivo.
- Um `when` sobre um tipo aberto precisa de `else`, porque o compilador não pode saber os casos.
- Um `else` sobre um tipo sealed ou um enum é uma escolha de parar de ser avisado sobre casos novos.
- Um caso novo cai então no ramo padrão, e o código roda sem erro e sem aviso.
- Prefira nomear cada caso. Escreva `else` só quando um padrão é a regra de verdade.
- Veja a documentação do Kotlin, "Sealed classes and interfaces".
```

```notes
6 = "Um `else` aqui é permitido, e esse é o problema."
7 = "O caso novo herda calado o comportamento do padrão."
```

```panel
kind = "table"
title = "Escolhendo a hierarquia"
header = ["Necessidade", "Use"]
rows = [
  ["Constantes fixas, mesmos campos", "`enum class`"],
  ["Casos fechados, dados diferentes", "tipo `sealed`"],
  ["Casos somados por outros módulos", "classe `open` ou interface"],
]
```

## else_esconde.kt

```kotlin
sealed interface Pagamento
data class Cartao(val final4: String) : Pagamento
data object Dinheiro : Pagamento
data class Vale(val codigo: String) : Pagamento

fun taxa(pagamento: Pagamento): Int = when (pagamento) {
    is Cartao -> 3
    Dinheiro -> 0
    else -> 0
}

fun main() {
    println("${taxa(Cartao("4242"))} ${taxa(Dinheiro)} ${taxa(Vale("PRIMAVERA"))}")
}
```

```output
3 0 0
```

```notes
4 = "O caso mais novo, somado depois de `taxa` ser escrita."
9 = "O `else` leva o `Vale`, e o compilador fica quieto."
13 = "Um vale não paga taxa, e nada disse isso de propósito."
```

## incidente-papel.log

{{quiz:c5-incident-1}}
