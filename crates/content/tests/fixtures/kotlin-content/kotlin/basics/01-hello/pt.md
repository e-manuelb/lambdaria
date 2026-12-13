+++
title = "Olá, Kotlin"
npc = "Mestra Kotlina"
hello = ["Vamos compilar o primeiro programa."]
after = "Agora você compila e roda Kotlin."
+++

# Primeiros programas

- Um arquivo `.kt` com `fun main` vira um programa.

## ola.kt

```kotlin
fun main() {
    val nome = "Kotlin"
    val ano = 2016
    println("Olá, $nome!")
    println("Estável desde $ano, há ${2026 - ano} anos.")
}
```

```output
Olá, Kotlin!
Estável desde 2016, há 10 anos.
```

## estoque.kt

```kotlin
fun retirar(estoque: Int, quantidade: Int): Int {
    check(quantidade <= estoque) { "só restam $estoque, pediram $quantidade" }
    return estoque - quantidade
}

fun main() {
    var estoque = 5
    estoque = retirar(estoque, 3)
    println("estoque = $estoque")
    estoque = retirar(estoque, 4)
    println("estoque = $estoque")
}
```

```output
estoque = 2
Exception in thread "main" java.lang.IllegalStateException: só restam 2, pediram 4
	at EstoqueKt.retirar(estoque.kt:2)
	at EstoqueKt.main(estoque.kt:10)
	at EstoqueKt.main(estoque.kt)
```

## preco.kt

```kotlin
fun main() {
    val preco = 10
    preco = 12
    val cupom: String? = null
    println(cupom.length)
}
```

```output
preco.kt:3:5: error: 'val' cannot be reassigned.
    preco = 12
    ^^^^^
preco.kt:5:18: error: unsafe call on receiver of nullable type 'String?'. Consider using a safe call '?.' or non-null asserted call '!!.'.
    println(cupom.length)
                 ^
```
