+++
title = "Bibliotecas"
npc = "Mestra Kotlina"
hello = ["Agora com bibliotecas fixadas."]
after = "Agora você usa bibliotecas."
+++

# Bibliotecas

- Cada exemplo recebe só as bibliotecas que declara.

## tarefas.kt

```kotlin
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking

suspend fun buscar(nome: String, millis: Long): Int {
    delay(millis)
    return nome.length
}

fun main() = runBlocking {
    val primeira = async { buscar("inventory", 200) }
    val segunda = async { buscar("prices", 100) }
    println("total = ${primeira.await() + segunda.await()}")
}
```

```output
total = 15
```

## CalculadoraTest.kt

```kotlin
import kotlin.test.Test
import kotlin.test.assertEquals

fun somar(a: Int, b: Int) = a + b

class CalculadoraTest {
    @Test
    fun somaDoisNumeros() {
        assertEquals(5, somar(2, 3))
    }

    @Test
    fun somaNegativos() {
        assertEquals(-1, somar(-2, -3))
    }
}
```

```output
╷
├─ JUnit Jupiter ✔
│  └─ CalculadoraTest ✔
│     ├─ somaNegativos() ✘ expected: <-1> but was: <-5>
│     └─ somaDoisNumeros() ✔
├─ JUnit Vintage ✔
└─ JUnit Platform Suite ✔

Failures (1):
  JUnit Jupiter:CalculadoraTest:somaNegativos()
    MethodSource [className = 'CalculadoraTest', methodName = 'somaNegativos', methodParameterTypes = '']
    => org.opentest4j.AssertionFailedError: expected: <-1> but was: <-5>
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

Test run finished after 87 ms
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

## dobro.kt

```kotlin
fun dobro(n: Int): Int = n * 2

fun main() {
    println(dobro(21))
}
```

```output
Compiled from "dobro.kt"
public final class DobroKt {
  public static final int dobro(int);
    Code:
         0: iload_0
         1: iconst_2
         2: imul
         3: ireturn

  public static final void main();
    Code:
         0: bipush        21
         2: invokestatic  #12                 // Method dobro:(I)I
         5: istore_0
         6: getstatic     #18                 // Field java/lang/System.out:Ljava/io/PrintStream;
         9: iload_0
        10: invokevirtual #24                 // Method java/io/PrintStream.println:(I)V
        13: return

  public static void main(java.lang.String[]);
    Code:
         0: invokestatic  #27                 // Method main:()V
         3: return
}
```

## json.kt

```kotlin
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class Item(val nome: String, val preco: Int)

fun main() {
    val texto = Json.encodeToString(Item("espada", 120))
    println(texto)
    println(Json.decodeFromString<Item>(texto))
}
```

```output
{"nome":"espada","preco":120}
Item(nome=espada, preco=120)
```
