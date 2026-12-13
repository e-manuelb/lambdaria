+++
title = "Classes, propriedades e objetos"
npc = "Mestra Valéria Forma"
hello = [
  "Bem-vindo à oficina de moldes. Aqui damos forma ao que o programa vai guardar.",
  "Uma boa classe decide quem pode lê-la, quem pode mudá-la e quem pode estendê-la.",
]
after = "Bom. Feche toda porta de que você não precisa, e as que sobrarem serão fáceis de vigiar."

[techniques.keep-state-behind-accessors]
name = "Estado atrás de acessores"
desc = "Faça a propriedade `private set`, ou dê a ela um setter próprio, para a classe conferir toda mudança. Um `var` público deixa qualquer código quebrar as regras."

[techniques.final-by-default]
name = "Final por padrão"
desc = "Deixe a classe e seus membros finais. Escreva `open` só onde uma subclasse deve mudar o comportamento, e prefira uma interface para um contrato compartilhado."

[techniques.no-open-calls-in-init]
name = "Sem chamada open no init"
desc = "Não chame um membro `open` de um construtor ou de um bloco `init`: a sobrescrita da subclasse roda antes de a subclasse ser inicializada."
+++

# Classes e construtores

- Um construtor primário fica no cabeçalho da classe, e os parâmetros `val` ou `var` viram propriedades.
- Os blocos `init` rodam toda vez que um objeto é construído.
- O construtor é chamado como uma função, sem `new`.

## ideia.md

```md
# Classes e construtores
- O cabeçalho da classe pode ter o construtor primário: `class Jogador(val nome: String)`.
- Um `val` ou `var` antes do parâmetro o torna uma propriedade. Sem nenhum dos dois, é só um parâmetro.
- As propriedades são públicas por padrão, e um `val` não tem setter.
- Um parâmetro pode ter valor padrão, e a chamada pode nomear os argumentos.
- Inicializadores de propriedade e blocos `init` rodam na ordem em que foram escritos, a cada objeto construído.
- Você chama o construtor como uma função: `Jogador("Ada")`.
- Veja a documentação do Kotlin, "Classes".
```

```notes
5 = "Um valor padrão deixa a chamada omitir o argumento."
6 = "Inicializadores e blocos `init` seguem uma só ordem: de cima para baixo."
```

```panel
kind = "table"
title = "No que o parâmetro do construtor se torna"
header = ["Escrito como", "Vira"]
rows = [
  ["`nome: String`", "só um parâmetro, visível no `init` e nos inicializadores"],
  ["`val nome: String`", "uma propriedade somente leitura"],
  ["`var vida: Int`", "uma propriedade de leitura e escrita"],
]
```

## jogador.kt

```kotlin
class Jogador(val nome: String, var vida: Int = 10) {
    val sigla = nome.uppercase()

    init {
        println("novo jogador: $nome com $vida de vida")
    }

    fun golpear(dano: Int) {
        vida -= dano
    }
}

fun main() {
    val ada = Jogador("Ada")
    ada.golpear(4)
    println("${ada.sigla} tem ${ada.vida} de vida")
    val beto = Jogador(vida = 3, nome = "Beto")
    println(beto.nome + " " + beto.vida)
}
```

```output
novo jogador: Ada com 10 de vida
ADA tem 6 de vida
novo jogador: Beto com 3 de vida
Beto 3
```

```notes
1 = "`val` e `var` no cabeçalho criam propriedades. `vida` tem valor padrão, então a chamada pode omiti-la."
2 = "Um inicializador de propriedade roda no construtor e pode usar os parâmetros."
4 = "O bloco `init` roda quando o objeto é construído, depois do inicializador acima dele."
17 = "Argumentos nomeados podem vir em qualquer ordem."
```

# Acessores e private set

- Uma propriedade é um valor guardado mais um getter, e o `var` tem também um setter.
- Dentro de um setter próprio, `field` é o valor guardado.
- O `private set` deixa a leitura pública e a escrita só dentro da classe.

## ideia.md

```md
# Acessores e private set
- Uma propriedade tem getter, e um `var` tem setter também. Os padrões leem e escrevem o valor guardado.
- Um `set` próprio pode conferir ou corrigir o novo valor. Dentro dele, `field` é o valor guardado.
- Escrever `vida = valor` dentro do setter de `vida` chama o setter de novo, sem parar. Escreva `field = valor`.
- Uma propriedade só com `get` não guarda nada: é calculada a cada leitura.
- O `private set` deixa a propriedade legível por todos e gravável só pela classe.
- Um `var` público sem conferência deixa qualquer código quebrar as regras da classe.
- Veja a documentação do Kotlin, "Properties".
```

```notes
3 = "Um setter é uma função, então é o lugar de impor uma regra."
4 = "Atribuir à própria propriedade aqui recursaria."
6 = "A leitura continua pública; só a escrita fica fechada."
```

## heroi.kt

```kotlin
class Heroi(val nome: String) {
    var vida: Int = 10
        set(valor) {
            field = valor.coerceIn(0, 100)
        }

    var golpes = 0
        private set

    val vivo: Boolean
        get() = vida > 0

    fun golpear(dano: Int) {
        golpes += 1
        vida -= dano
    }
}

fun main() {
    val heroi = Heroi("Ada")
    heroi.golpear(4)
    heroi.golpear(50)
    println("vida=${heroi.vida} golpes=${heroi.golpes} vivo=${heroi.vivo}")
    heroi.vida = 500
    println("vida=${heroi.vida}")
}
```

```output
vida=0 golpes=2 vivo=false
vida=100
```

```notes
3 = "Toda escrita em `vida` passa por ele, até de dentro da classe."
4 = "`field` é o valor guardado. O `coerceIn` o prende dentro da faixa."
8 = "Qualquer um lê `golpes`, mas só o `Heroi` escreve."
11 = "Sem valor guardado: `vivo` é calculado a cada leitura."
24 = "O setter prende o 500 em 100."
```

## heroi_setter.kt

```kotlin
class Heroi {
    var golpes = 0
        private set
}

fun main() {
    val heroi = Heroi()
    heroi.golpes = 5
    println(heroi.golpes)
}
```

```output
heroi_setter.kt:8:11: error: cannot access 'golpes': it is private in 'Heroi'.
    heroi.golpes = 5
          ^^^^^^
```

```notes
8 = "Rejeitado: o setter é privado, e aqui é fora da classe."
```

## armadilha-publica.kt

{{quiz:c2-trap-1}}

## incidente-hp.log

{{quiz:c2-incident-1}}

# Final por padrão

- Uma classe e cada um dos seus membros são finais, a menos que levem `open`.
- O `override` substitui um membro `open` ou abstrato.
- Uma classe `abstract` não pode ser construída, e uma `interface` pode trazer corpos padrão.

## ideia.md

```md
# Final por padrão
- Uma classe é final: ninguém herda dela, a menos que seja `open`. Cada membro segue a mesma regra.
- O `override` marca um membro que substitui um herdado, e o compilador o exige.
- Um membro que sobrescreve continua aberto à subclasse seguinte, a menos que você escreva `final override`.
- Uma classe `abstract` deixa membros sem corpo para as subclasses, e ela mesma não pode ser construída.
- Uma `interface` declara membros e pode dar corpos padrão a eles. Uma classe estende uma classe e pode implementar várias interfaces.
- Todo membro `open` é uma promessa às subclasses. Abra de propósito.
- Veja a documentação do Kotlin, "Classes" e "Interfaces".
```

```notes
4 = "Então uma sobrescrita pode ser sobrescrita de novo. O `final override` a fecha."
6 = "Interfaces não guardam estado, e por isso uma classe pode implementar várias."
```

```panel
kind = "table"
title = "Três jeitos de compartilhar comportamento"
header = ["Tipo", "Pode ser construída", "Por classe"]
rows = [
  ["`open class`", "sim", "estende uma"],
  ["`abstract class`", "não", "estende uma"],
  ["`interface`", "não", "implementa várias"],
]
```

## inimigo_final.kt

```kotlin
class Inimigo(val nome: String)

class Chefe(nome: String) : Inimigo(nome)

fun main() {
    println(Chefe("Orc").nome)
}
```

```output
inimigo_final.kt:3:29: error: this type is final, so it cannot be extended.
class Chefe(nome: String) : Inimigo(nome)
                            ^^^^^^^
```

```notes
1 = "Sem `open`, então `Inimigo` é final."
3 = "O compilador rejeita a subclasse aqui."
```

## inimigos.kt

```kotlin
interface Nomeado {
    val rotulo: String
    fun descrever() = "Eu sou $rotulo"
}

abstract class Inimigo(val nome: String) : Nomeado {
    abstract fun atacar(): Int
    open fun provocar() = "$nome rosna"
    override val rotulo: String get() = "inimigo $nome"
}

class Orc(nome: String) : Inimigo(nome) {
    override fun atacar() = 7
    override fun provocar() = super.provocar() + " alto"
}

class Gosma(nome: String) : Inimigo(nome) {
    override fun atacar() = 2
}

fun main() {
    val inimigos = listOf(Orc("Grok"), Gosma("Blob"))
    for (i in inimigos) {
        println("${i.descrever()}: ${i.atacar()} / ${i.provocar()}")
    }
}
```

```output
Eu sou inimigo Grok: 7 / Grok rosna alto
Eu sou inimigo Blob: 2 / Blob rosna
```

```notes
3 = "Um corpo padrão numa interface."
7 = "Sem corpo: toda subclasse precisa implementar."
8 = "O `open` permite sobrescrever. Sem ele, o `provocar` seria final."
14 = "O `super` chama a versão do pai."
24 = "O `descrever` vem da interface. Cada objeto responde `atacar` e `provocar` com a sua sobrescrita."
```

## armadilha-override.kt

{{quiz:c3-trap-1}}

# Objetos e visibilidade

- O `object` declara uma instância só. O `companion object` guarda o que pertence à classe.
- Um construtor privado mais uma fábrica controla como os objetos nascem.
- `private`, `protected`, `internal` e `public` decidem quem enxerga um membro.

## ideia.md

```md
# Objetos e visibilidade
- `object Relogio { ... }` declara uma classe e a sua única instância. Ela é criada no primeiro uso.
- Um `companion object` guarda o que pertence à classe, chamado como `Nivel.de(1)`. Uma propriedade ali existe uma vez, não uma por instância.
- Um `private constructor` com uma fábrica no companion deixa a classe validar antes de construir.
- `public` é o padrão. `private` é a classe (ou o arquivo, no nível de topo). `protected` inclui as subclasses. `internal` é o módulo inteiro.
- Compare com o Rust do Lambdaria: o `MasterId` em `crates/shared/src/content.rs` mantém o campo privado e oferece o `new`, que confere o id. Um construtor privado e uma fábrica fazem o mesmo papel aqui.
- Veja a documentação do Kotlin, "Object declarations and expressions" e "Visibility modifiers".
```

```notes
3 = "O companion é compartilhado por todo `Nivel`, então o estado dele não é por objeto."
5 = "O módulo é uma unidade de compilação, como um subprojeto do Gradle."
```

```panel
kind = "table"
title = "Quem enxerga"
header = ["Modificador", "Visível para"]
rows = [
  ["`public`", "todos, o padrão"],
  ["`internal`", "o mesmo módulo"],
  ["`protected`", "a classe e suas subclasses"],
  ["`private`", "a classe, ou o arquivo no nível de topo"],
]
```

## nivel.kt

```kotlin
class Nivel private constructor(val numero: Int, val nome: String) {
    companion object {
        const val MAXIMO = 3
        private var criados = 0

        fun de(numero: Int): Nivel {
            require(numero in 1..MAXIMO) { "nível $numero fora da faixa" }
            criados += 1
            return Nivel(numero, "N$numero")
        }

        fun contagem() = criados
    }
}

object Relogio {
    var tiques = 0
    fun tique() = ++tiques
}

fun main() {
    val a = Nivel.de(1)
    val b = Nivel.de(3)
    Relogio.tique()
    Relogio.tique()
    println("${a.nome} ${b.nome} criados=${Nivel.contagem()} tiques=${Relogio.tiques}")
    try {
        Nivel.de(9)
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
N1 N3 criados=2 tiques=2
nível 9 fora da faixa
```

```notes
1 = "O construtor é privado: só a classe e o companion podem chamá-lo."
3 = "Um `const val` é uma constante de compilação."
4 = "O `criados` existe uma vez, no companion, e não em cada `Nivel`."
7 = "O `require` lança `IllegalArgumentException` quando a condição é falsa."
16 = "Uma instância, criada no primeiro uso."
```

## nivel_privado.kt

```kotlin
class Nivel private constructor(val numero: Int)

fun main() {
    val nivel = Nivel(1)
    println(nivel.numero)
}
```

```output
nivel_privado.kt:4:17: error: cannot access 'constructor(numero: Int): Nivel': it is private in 'Nivel'.
    val nivel = Nivel(1)
                ^^^^^
```

```notes
4 = "Um construtor privado não pode ser chamado de fora da classe."
```

## incidente-ids.log

{{quiz:c4-incident-1}}

# Extra: ordem de inicialização

- Construir um objeto roda o pai primeiro e depois o filho, cada um de cima para baixo.
- Um pai que chama um membro `open` no `init` roda a sobrescrita do filho cedo demais.

## ideia.md

```md
# Ordem de inicialização
- Construir um objeto roda primeiro o construtor, os inicializadores e os blocos `init` do pai. Depois rodam os do filho, cada um na ordem escrita.
- Se o `init` do pai chama um membro `open`, a sobrescrita do filho roda enquanto as propriedades do filho ainda não foram definidas.
- Essas propriedades têm o valor inicial: `null` para referência, `0` para número, `false` para booleano. Uma `String` que o tipo diz nunca ser nula pode ser vista como `null`.
- O compilador não impede, porque o código é legal.
- Correções: não chamar membro `open` no `init`; tornar o membro final; ou expor uma função que quem chama roda depois de o objeto estar pronto.
- Veja a documentação do Kotlin, "Classes".
```

```notes
4 = "Até uma propriedade que não pode ser nula no tipo pode ser nula por um instante aqui."
6 = "Um membro final seria seguro de chamar, porque nenhuma subclasse o muda."
```

```panel
kind = "flow"
title = "Ordem da construção"
steps = [
  "Filho(...) é chamado",
  "Propriedades e blocos init do Base",
  "Propriedades e blocos init do filho",
  "o objeto está pronto",
]
```

## ordem_init.kt

```kotlin
open class Base {
    init {
        println("init do Base: ${descrever()}")
    }

    open fun descrever() = "base"
}

class Filho : Base() {
    private val rotulo = "filho"
    private var contador = 5

    init {
        println("init do Filho: ${descrever()}")
    }

    override fun descrever() = "$rotulo/$contador"
}

fun main() {
    Filho()
}
```

```output
init do Base: null/0
init do Filho: filho/5
```

```notes
3 = "Roda primeiro, e chama o `descrever` do filho."
10 = "Ainda não definido quando o `Base` roda."
17 = "Lê `rotulo` e `contador`: `null` e `0` enquanto o `Base` ainda constrói."
```

## incidente-meio-pronto.log

{{quiz:c5-incident-1}}
