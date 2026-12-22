+++
title = "Testes de unidade com kotlin.test"
npc = "Mestra Lívia Asserta"
hello = [
  "Entre, viajante. Código que ninguém prova só parece certo, e aqui a gente confere cada coisa antes de confiar nela.",
  "Vou lhe ensinar a escrever um teste que quebra quando deve, a ler o relatório quando ele quebra e a não deixar um teste mentir por você.",
]
after = "Muito bem. Seus testes agora cobram o que prometem, têm um assunto só e falam claro quando falham."

[techniques.assertfailswith-instead-of-try-fail]
name = "Use `assertFailsWith` no lugar de `try` e `fail`"
desc = "Para provar que uma chamada lança, `assertFailsWith<Tipo> { ... }` falha se nada for lançado ou se o tipo for outro. Um `try` com `catch` largo e um `fail` pode passar sem provar nada."

[techniques.one-behavior-per-test]
name = "Um comportamento por teste"
desc = "Cada teste prova uma coisa, com um nome que a diz e as etapas preparar, agir e conferir. Num teste que junta várias, a primeira conferência que falha esconde as outras."
+++

# Seu primeiro teste

- Um teste é uma função marcada com `@Test` que confere um resultado.
- `assertEquals(esperado, obtido)` compara os dois e falha se forem diferentes.
- O relatório do console mostra cada teste como passou ou falhou.

## ideia.md

```md
# Seu primeiro teste
- Um teste de unidade roda um pedaço pequeno do código e confere o resultado. Se a conferência falha, o teste falha, e o programa de teste termina com código de saída 1.
- A biblioteca `kotlin.test` traz `@Test`, que marca a função de teste, e as conferências: `assertEquals(esperado, obtido)`, `assertTrue(condicao)` e outras. Por baixo, ela usa o JUnit 5 para achar e rodar os testes.
- Ponha o valor esperado primeiro e o obtido depois: no relatório, o aviso de falha diz `expected` e `but was`, nessa ordem.
- Cada `@Test` roda numa instância nova da classe, e a ordem entre os testes não é garantida. Um teste não pode depender de outro.
- O relatório do console desenha uma árvore: um `✔` ao lado de cada teste que passou e um `✘` ao lado do que falhou, e depois contagens do que foi achado, rodado e bem-sucedido.
- Os testes rodam aqui pelo lançador de console do JUnit, e o programa de teste sai com 0 quando todos passam.
- Veja a documentação do Kotlin, "Test code using JUnit in JVM".
```

```notes
2 = "O `@Test` e o `assertEquals` vêm de `kotlin.test`."
3 = "A ordem importa para ler a falha: esperado primeiro."
4 = "Cada teste tem sua própria instância da classe."
```

## CofreTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

fun pesoTotal(pesos: List<Int>): Int = pesos.sum()

class CofreTest {
    @Test
    fun somaOsPesos() {
        assertEquals(12, pesoTotal(listOf(5, 4, 3)))
    }

    @Test
    fun cofreVazioPesaZero() {
        assertEquals(0, pesoTotal(emptyList()))
    }

    @Test
    fun pesoDeUmItemEPositivo() {
        assertTrue(pesoTotal(listOf(8)) > 0)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ CofreTest ✔
│     ├─ cofreVazioPesaZero() ✔
│     ├─ pesoDeUmItemEPositivo() ✔
│     └─ somaOsPesos() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         3 tests successful      ]
[         0 tests failed          ]
```

```notes
7 = "A classe de teste agrupa os testes do cofre."
8 = "`@Test` marca a função como um teste."
10 = "Esperado primeiro, obtido depois."
20 = "`assertTrue` confere uma condição."
```

## armadilha-sem-assercao.kt

{{quiz:c1-trap-1}}

## incidente-estorno.log

{{quiz:c1-incident-1}}

# assertFailsWith e assertNotNull

- `assertFailsWith<Tipo> { ... }` prova que o bloco lança.
- `assertNotNull(valor)` falha se o valor é `null`.
- Um `try` com `fail` e um `catch` largo pode passar sem provar nada.

## ideia.md

```md
# assertFailsWith e assertNotNull
- `assertFailsWith<IllegalArgumentException> { ... }` roda o bloco e falha se ele não lançar, ou se lançar outro tipo, como `IllegalStateException`. Quando passa, devolve a exceção, e você confere a mensagem.
- O jeito manual é um `try` com `fail("devia lançar")` no fim. O `fail` lança um `AssertionError`, e um `catch (e: Throwable)` o pega: o teste passa sem provar nada.
- `assertNotNull(valor)` falha se o valor é `null`. Depois dela, o compilador sabe que a variável não é nula, e você a usa sem `?.` nem `!!`.
- Veja a documentação do Kotlin, "Test code using JUnit in JVM".
```

```notes
2 = "Falha se nada for lançado, e devolve a exceção quando lança."
3 = "O `fail` lança um `AssertionError`, que um `Throwable` pega."
4 = "Depois dela, a variável é tratada como não nula."
```

## LimiteTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertNotNull

fun dividirPeso(peso: Int, partes: Int): Int {
    require(partes > 0) { "partes deve ser positivo" }
    return peso / partes
}

fun pesoDe(item: String, tabela: Map<String, Int>): Int? = tabela[item]

class LimiteTest {
    private val tabela = mapOf("espada" to 7, "escudo" to 9)

    @Test
    fun recusaZeroPartes() {
        val erro = assertFailsWith<IllegalArgumentException> { dividirPeso(10, 0) }
        assertEquals("partes deve ser positivo", erro.message)
    }

    @Test
    fun achaOPesoDaEspada() {
        val peso = pesoDe("espada", tabela)
        assertNotNull(peso)
        assertEquals(14, peso * 2)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ LimiteTest ✔
│     ├─ achaOPesoDaEspada() ✔
│     └─ recusaZeroPartes() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         0 tests failed          ]
```

```notes
18 = "A exceção devolvida deixa conferir a mensagem."
24 = "Depois do `assertNotNull`, `peso` é um `Int`, sem `?` nem `!!`."
```

## TentaFalhaTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertFailsWith
import kotlin.test.fail

fun dividirPeso(peso: Int, partes: Int): Int = peso / partes.coerceAtLeast(1)

class TentaFalhaTest {
    @Test
    fun comTryEFail() {
        try {
            dividirPeso(10, 0)
            fail("devia recusar zero partes")
        } catch (e: Throwable) {
        }
    }

    @Test
    fun comAssertFailsWith() {
        assertFailsWith<IllegalArgumentException> { dividirPeso(10, 0) }
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ TentaFalhaTest ✔
│     ├─ comAssertFailsWith() ✘ Expected an exception of class java.lang.IllegalArgumentException to be thrown, but was completed successfully with the result: <10>.
│     └─ comTryEFail() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:TentaFalhaTest:comAssertFailsWith()
    MethodSource [className = 'TentaFalhaTest', methodName = 'comAssertFailsWith', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: Expected an exception of class java.lang.IllegalArgumentException to be thrown, but was completed successfully with the result: <10>.
       org.junit.jupiter.api.AssertionUtils.fail(AssertionUtils.java:38)
       org.junit.jupiter.api.Assertions.fail(Assertions.java:138)
       kotlin.test.junit5.JUnit5Asserter.fail(JUnitSupport.kt:56)
       kotlin.test.AssertionsKt__AssertionsImplKt.checkResultIsFailure(AssertionsImpl.kt:20)
       kotlin.test.AssertionsKt.checkResultIsFailure(Unknown Source)
       TentaFalhaTest.comAssertFailsWith(TentaFalhaTest.kt:19)
       java.base/java.lang.reflect.Method.invoke(Method.java:565)
       java.base/java.util.ArrayList.forEach(ArrayList.java:1604)
       java.base/java.util.ArrayList.forEach(ArrayList.java:1604)

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         2 tests found           ]
[         0 tests skipped         ]
[         2 tests started         ]
[         0 tests aborted         ]
[         1 tests successful      ]
[         1 tests failed          ]
```

```notes
5 = "Esta versão de `dividirPeso` não recusa mais zero partes."
11 = "O `fail` lança um `AssertionError`."
12 = "O `catch` largo o engole, e o teste fica verde."
19 = "`assertFailsWith` vê que nada foi lançado e falha."
```

## incidente-capturado.log

{{quiz:c2-incident-1}}

# Nomes, etapas e um assunto por teste

- Um nome entre crases diz em frase o que o teste prova.
- Prepare, aja e confira, nessa ordem e separados.
- Um teste prova um comportamento: se o nome precisa de "e", são dois testes.

## ideia.md

```md
# Nomes, etapas e um assunto por teste
- O Kotlin aceita um nome de função com espaços, escrito entre crases, como nos exemplos abaixo. O relatório mostra o nome inteiro, e uma falha já diz o que quebrou sem abrir o código.
- Arrange, act, assert (preparar, agir, conferir): primeiro monte os dados, depois chame o que está sendo testado uma vez, por fim confira. Uma linha em branco entre as etapas já deixa isso à vista.
- Um teste, um comportamento. Num teste que confere três coisas, a primeira conferência que falha interrompe o teste, e as outras duas não rodam: o relatório mostra um problema e esconde os demais.
- Se o nome só se escreve com "e" ou "depois", divida o teste em dois.
- Com testes pequenos, o relatório lista cada falha separada, e a falha aponta o comportamento exato.
- Os nomes com crases valem só no código do teste, e a JVM os aceita sem espaços proibidos como `.` e `;`.
- Veja a documentação do Kotlin, "Test code using JUnit in JVM".
```

```notes
2 = "O nome entre crases vira a frase do relatório."
3 = "Três etapas: preparar, agir, conferir."
4 = "A primeira conferência que falha esconde as outras."
```

## PedidoTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

class Pedido {
    private val itens = mutableListOf<Pair<String, Int>>()

    fun adicionar(nome: String, preco: Int) {
        itens.add(nome to preco)
    }

    fun total(): Int = itens.sumOf { it.second }

    fun quantidade(): Int = itens.size
}

class PedidoTest {
    @Test
    fun `pedido novo comeca vazio`() {
        val pedido = Pedido()

        val quantidade = pedido.quantidade()

        assertEquals(0, quantidade)
    }

    @Test
    fun `total soma os precos dos itens`() {
        val pedido = Pedido()
        pedido.adicionar("corda", 3)
        pedido.adicionar("lampiao", 9)

        val total = pedido.total()

        assertEquals(12, total)
    }

    @Test
    fun `item repetido conta duas vezes`() {
        val pedido = Pedido()
        pedido.adicionar("tocha", 2)
        pedido.adicionar("tocha", 2)

        val quantidade = pedido.quantidade()

        assertEquals(2, quantidade)
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ PedidoTest ✔
│     ├─ pedido novo comeca vazio() ✔
│     ├─ total soma os precos dos itens() ✔
│     └─ item repetido conta duas vezes() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         3 tests successful      ]
[         0 tests failed          ]
```

```notes
18 = "O nome entre crases diz o que o teste prova."
19 = "Preparar: monta os dados."
21 = "Agir: chama o que está sendo testado, uma vez."
23 = "Conferir: uma conferência para um comportamento."
```

## JuntaTudoTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

class Pedido {
    private val itens = mutableListOf<Pair<String, Int>>()

    fun adicionar(nome: String, preco: Int) {
        itens.add(nome to preco)
    }

    fun total(): Int = itens.sumOf { it.second }

    fun quantidade(): Int = itens.size
}

class JuntaTudoTest {
    @Test
    fun `pedido funciona`() {
        val pedido = Pedido()
        assertEquals(0, pedido.quantidade())
        pedido.adicionar("corda", 3)
        assertEquals(2, pedido.quantidade())
        assertEquals(30, pedido.total())
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ JuntaTudoTest ✔
│     └─ pedido funciona() ✘ expected: <2> but was: <1>
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:JuntaTudoTest:pedido funciona()
    MethodSource [className = 'JuntaTudoTest', methodName = 'pedido funciona', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: expected: <2> but was: <1>
       org.junit.jupiter.api.AssertionFailureBuilder.build(AssertionFailureBuilder.java:151)
       org.junit.jupiter.api.AssertionFailureBuilder.buildAndThrow(AssertionFailureBuilder.java:132)
       org.junit.jupiter.api.AssertEquals.failNotEqual(AssertEquals.java:197)
       org.junit.jupiter.api.AssertEquals.assertEquals(AssertEquals.java:182)
       org.junit.jupiter.api.Assertions.assertEquals(Assertions.java:1156)
       kotlin.test.junit5.JUnit5Asserter.assertEquals(JUnitSupport.kt:32)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals(Assertions.kt:83)
       kotlin.test.AssertionsKt.assertEquals(Unknown Source)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals$default(Assertions.kt:82)
       kotlin.test.AssertionsKt.assertEquals$default(Unknown Source)
       [...]

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         1 tests found           ]
[         0 tests skipped         ]
[         1 tests started         ]
[         0 tests aborted         ]
[         0 tests successful      ]
[         1 tests failed          ]
```

```notes
18 = "Um teste só cobre três comportamentos."
22 = "Esta conferência falha e interrompe o teste."
23 = "Esta também falharia, mas nunca chega a rodar."
```

# Lendo um teste que falha

- Um teste que falha mostra `✘`, o que se esperava e o que veio.
- O relatório aponta a classe e o método, e depois vêm as linhas da pilha.
- O fim do relatório conta os testes, e o código de saída é 1.

## ideia.md

```md
# Lendo um teste que falha
- Comece pela árvore: o `✘` fica ao lado do teste que falhou, e o texto na mesma linha já diz `expected: <12> but was: <11>`.
- A mensagem que você passa à conferência, como `"custo do nivel 3"`, vem antes do esperado e do obtido: ela diz de qual caso se trata.
- Depois, a seção `Failures` repete o teste com a classe e o método, e a pilha. As primeiras linhas da pilha são da biblioteca de teste; procure a linha do seu arquivo, como `FalhaTest.kt:14`, para achar a conferência que falhou. O `[...]` marca linhas cortadas.
- No fim, as contagens separam testes achados, iniciados, bem-sucedidos e que falharam. Um teste que falhou e um que sequer rodou aparecem em linhas diferentes.
- O programa de teste sai com código 1 quando algum teste falha, e é isso que faz uma etapa de CI ficar vermelha.
- Ao consertar, mude o código e não o teste: o teste que falha costuma estar certo.
- Veja a documentação do Kotlin, "Test code using JUnit in JVM".
```

```notes
2 = "`expected` e `but was` mostram os dois valores."
3 = "A mensagem passada à conferência diz de que caso se trata."
4 = "A linha do seu arquivo na pilha aponta a conferência."
5 = "As contagens do fim somam o que foi achado e o que falhou."
```

## FalhaTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

fun custoDoReparo(nivel: Int): Int = nivel * nivel + 2

class FalhaTest {
    @Test
    fun nivelUmCusta3() {
        assertEquals(3, custoDoReparo(1))
    }

    @Test
    fun nivelTresCusta12() {
        assertEquals(12, custoDoReparo(3), "custo do nivel 3")
    }

    @Test
    fun nivelZeroCusta2() {
        assertEquals(2, custoDoReparo(0))
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ FalhaTest ✔
│     ├─ nivelTresCusta12() ✘ custo do nivel 3 ==> expected: <12> but was: <11>
│     ├─ nivelUmCusta3() ✔
│     └─ nivelZeroCusta2() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:FalhaTest:nivelTresCusta12()
    MethodSource [className = 'FalhaTest', methodName = 'nivelTresCusta12', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: custo do nivel 3 ==> expected: <12> but was: <11>
       org.junit.jupiter.api.AssertionFailureBuilder.build(AssertionFailureBuilder.java:151)
       org.junit.jupiter.api.AssertionFailureBuilder.buildAndThrow(AssertionFailureBuilder.java:132)
       org.junit.jupiter.api.AssertEquals.failNotEqual(AssertEquals.java:197)
       org.junit.jupiter.api.AssertEquals.assertEquals(AssertEquals.java:182)
       org.junit.jupiter.api.Assertions.assertEquals(Assertions.java:1156)
       kotlin.test.junit5.JUnit5Asserter.assertEquals(JUnitSupport.kt:32)
       kotlin.test.AssertionsKt__AssertionsKt.assertEquals(Assertions.kt:83)
       kotlin.test.AssertionsKt.assertEquals(Unknown Source)
       FalhaTest.nivelTresCusta12(FalhaTest.kt:14)
       java.base/java.lang.reflect.Method.invoke(Method.java:565)
       [...]

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         2 tests successful      ]
[         1 tests failed          ]
```

```notes
13 = "A mensagem diz qual caso falhou, e o resultado real é 11."
```

# Extra: preparação, fixtures e testes com parâmetros

- `@BeforeTest` roda antes de cada teste e monta o ponto de partida.
- Uma função que monta os dados de teste é uma fixture.
- Vários casos parecidos pedem um teste com parâmetros, ou um laço com mensagem.

## ideia.md

````md
# Extra: preparação, fixtures e testes com parâmetros
- `@BeforeTest` marca uma função que roda antes de cada teste, e `@AfterTest` uma que roda depois. Use a primeira para montar o ponto de partida; a segunda, só para soltar o que foi aberto.
- Como cada teste tem uma instância nova da classe, o que o `@BeforeTest` monta chega novo a cada teste, e nenhum teste vê o que o outro mexeu.
- Uma fixture é um dado ou objeto pronto que vários testes usam. A forma mais simples é uma função, como `mochilaComTocha()` no exemplo, que devolve um objeto novo a cada chamada.
- No Gradle, os arquivos que mais de um módulo de teste usa ficam num conjunto próprio. Os comandos a seguir não rodam aqui:

```text
// build.gradle.kts do módulo que oferece as fixtures
plugins {
    `java-test-fixtures`
}
// uso em outro módulo: testImplementation(testFixtures(project(":nucleo")))
```

- Um teste com parâmetros roda o mesmo teste para vários casos, e o relatório lista cada caso. Na JVM isso é `@ParameterizedTest` do JUnit, da biblioteca `junit-jupiter-params`. Ela não está entre as bibliotecas fixadas aqui, então o trecho a seguir não roda:

```text
@ParameterizedTest
@ValueSource(ints = [1, 2, 3])
fun nivelCustaMaisQueZero(nivel: Int) {
    assertTrue(custoDoReparo(nivel) > 0)
}
```

- Sem a biblioteca, um laço no teste com mensagem em cada conferência cobre vários casos, mas o primeiro que falha para o laço, e o relatório mostra um teste só.
- Compare com o Rust do Lambdaria: `crates/content/tests/it/` tem um arquivo por assunto (`lessons.rs`, `quiz.rs`, `run.rs`), `common/mod.rs` com ajudantes (`copy_dir`, `fresh_dir`) e `../fixtures/`: cada teste copia a fixture para uma pasta nova, altera a cópia e confere os erros exatos.
- Veja a documentação do Kotlin, "Test code using JUnit in JVM".
````

```notes
2 = "`@BeforeTest` roda antes de cada teste."
4 = "Uma fixture é um objeto de teste pronto, aqui uma função."
12 = "A configuração do Gradle é mostrada e não roda."
```

## PreparoTest.kt

```kotlin
import kotlin.test.BeforeTest
import kotlin.test.Test
import kotlin.test.assertEquals

class Mochila {
    val itens = mutableListOf<String>()

    fun guardar(item: String) {
        itens.add(item)
    }
}

fun mochilaComTocha(): Mochila = Mochila().also { it.guardar("tocha") }

class PreparoTest {
    private lateinit var mochila: Mochila

    @BeforeTest
    fun preparar() {
        mochila = mochilaComTocha()
    }

    @Test
    fun comecaComATocha() {
        assertEquals(listOf("tocha"), mochila.itens)
    }

    @Test
    fun guardarAcrescentaUm() {
        mochila.guardar("corda")
        assertEquals(listOf("tocha", "corda"), mochila.itens)
    }

    @Test
    fun guardarCadaItemAcrescentaUm() {
        for ((indice, item) in listOf("corda", "pocao", "mapa").withIndex()) {
            mochila.guardar(item)
            assertEquals(indice + 2, mochila.itens.size, "depois de guardar $item")
        }
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ PreparoTest ✔
│     ├─ guardarCadaItemAcrescentaUm() ✔
│     ├─ guardarAcrescentaUm() ✔
│     └─ comecaComATocha() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Test run finished after 0 ms
[         4 containers found      ]
[         0 containers skipped    ]
[         4 containers started    ]
[         0 containers aborted    ]
[         4 containers successful ]
[         0 containers failed     ]
[         3 tests found           ]
[         0 tests skipped         ]
[         3 tests started         ]
[         0 tests aborted         ]
[         3 tests successful      ]
[         0 tests failed          ]
```

```notes
11 = "A fixture devolve uma mochila nova a cada chamada."
17 = "Roda antes de cada teste e deixa a mochila nova."
23 = "O primeiro teste vê só a tocha, sem a mexida de outro."
```

## incidente-cupom.log

{{quiz:c5-incident-1}}
