+++
title = "Hash rolante: Rabin-Karp e blocos por conteúdo"
npc = "Escriba Rolando"
hello = [
  "Procuro frases em pergaminhos de mil metros. Não releio cada trecho.",
  "Carrego um número da janela e só leio de verdade quando ele bate.",
]
after = "Número igual é suspeita, não prova. Sempre confira o pergaminho."

[techniques.rolling-window]
name = "Janela que rola"
desc = "Atualiza o hash da janela em O(1): tira quem saiu, multiplica pela base, soma quem entrou, sem deixar o resto negativo."

[techniques.check-collision]
name = "Conferir quando o hash bate"
desc = "Hash igual não prova texto igual: compare os caracteres antes de registrar o achado."

[techniques.content-defined-chunking]
name = "Corte por conteúdo"
desc = "Corta blocos onde o hash rolante termina em zeros: inserir bytes no começo só muda os blocos perto da inserção."
+++

# O hash polinomial que o Java já usa

- Um hash polinomial lê o texto como um número na base B. O String.hashCode usa base 31, h = 31 * h + c, com overflow de int, e fica em cache na String.
- A fórmula é pública, então colisão se fabrica: "Aa" e "BB" dão 2112, e toda emenda deles também. Foi o HashDoS; desde o JDK 8, gaveta lotada vira árvore, O(log n).
- Hash igual é suspeita, não prova. Com 32 bits, a chance de colisão passa de 50% perto de 77 mil chaves: hashCode não serve de identidade.

## ideia.md

```md
# O hash que o Java já usa
"472" = 4·100 + 7·10 + 2: um **hash polinomial** de base 10. Cada caractere é um dígito.
O `String.hashCode` usa base 31: `h = 31 * h + c` para cada caractere, com overflow de `int`.
A String calcula uma vez e guarda no campo `hash`: chave String no HashMap sai barata.
A fórmula é pública, então **colisão se fabrica**: "Aa" e "BB" dão 2112, e toda emenda deles também.
Foi o **HashDoS** de 2011, negação de serviço (Denial of Service): parâmetros de formulário feitos para cair na mesma gaveta.
Desde o JDK (Java Development Kit, Kit de Desenvolvimento Java) 8, gaveta lotada do HashMap vira **árvore**: pior caso O(log n), não O(n).
```

```notes
3 = "31 é ímpar e primo, e a JVM (Java Virtual Machine, Máquina Virtual Java) troca `31 * h` por `(h << 5) - h`."
7 = "A árvore só vale porque String é Comparable: as chaves que colidem ainda podem ser ordenadas."
```

```panel
kind = "table"
title = "A conta do 2112"
caption = "Baixar o 1º caractere em 1 tira 31; subir o 2º em 31 devolve."
header = ["String", "Conta", "Hash"]
rows = [
  ["\"Aa\"", "65·31 + 97", "2112"],
  ["\"BB\"", "66·31 + 66", "2112"],
]
```

## PolinomioJava.java

```java
import java.util.*;

public class PolinomioJava {
    static int hashComoJava(String s) {
        int h = 0;
        for (int i = 0; i < s.length(); i++)
            h = 31 * h + s.charAt(i);
        return h;
    }

    public static void main(String[] a) {
        System.out.println("Aa à mão: "
            + hashComoJava("Aa")
            + ", hashCode: " + "Aa".hashCode());
        System.out.println("BB: " + "BB".hashCode());
        for (var s : List.of("AaAa", "AaBB",
                "BBAa", "BBBB"))
            System.out.println(s + ": " + s.hashCode());

        // 10 pedaços, cada um Aa ou BB: 2^10 strings
        var hashes = new HashSet<Integer>();
        for (int bits = 0; bits < 1 << 10; bits++) {
            var sb = new StringBuilder();
            for (int k = 0; k < 10; k++)
                sb.append((bits >> k & 1) == 0
                    ? "Aa" : "BB");
            hashes.add(sb.toString().hashCode());
        }
        System.out.println("1024 strings, "
            + hashes.size() + " hash");
    }
}
```

```output
Aa à mão: 2112, hashCode: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
```

```notes
22 = "É a matéria-prima do HashDoS: mil chaves na mesma gaveta."
```

## incidente-dedup.log

{{quiz:c1-incident-1}}

# O hash que o Rust oferece {track=rust}

- O Rust não tem String.hashCode: Hash entrega bytes a um Hasher, e o padrão tem semente sorteada e algoritmo não especificado.
- À mão, h = 31 * h + c pede wrapping_mul: um * puro dá panic em build de debug.
- Fórmula conhecida permite fabricar colisão; hash igual é suspeita, não prova.

## ideia.md

```md
# O hash que o Rust oferece
"472" = 4·100 + 7·10 + 2: um **hash polinomial** de base 10. Cada caractere é um dígito.
O Rust não tem `String::hashCode`. Um tipo que implementa `Hash` entrega seus bytes a um `Hasher`. Como chave, precisa de `#[derive(PartialEq, Eq, Hash)]`.
O padrão tem **semente sorteada** e algoritmo **não especificado**: nunca guarde o número dele.
À mão, base 31: `h.wrapping_mul(31).wrapping_add(c)`. Um `*` puro dá **panic** no overflow em build de debug.
Fórmula pública quer dizer **colisão se fabrica**: "Aa" e "BB" dão 2112.
Foi o **HashDoS** de 2011. Uma semente secreta torna a gaveta imprevisível.
```

```notes
3 = "`derive(Hash)` calcula o hash dos campos em ordem; `Eq` diz que a igualdade é total, o que um `f64` não tem."
7 = "Hoje o `HashMap` usa SipHash com chave aleatória; a documentação avisa que isso pode mudar."
```

## hash_polinomial.rs

```rust
use std::collections::HashSet;
use std::hash::{BuildHasher, RandomState};

fn hash_como_java(s: &str) -> u32 {
    let mut h: u32 = 0;
    for c in s.chars() {
        h = h.wrapping_mul(31).wrapping_add(c as u32);
    }
    h
}

fn main() {
    println!("Aa na mao: {}", hash_como_java("Aa"));
    println!("BB: {}", hash_como_java("BB"));
    for s in ["AaAa", "AaBB", "BBAa", "BBBB"] {
        println!("{s}: {}", hash_como_java(s));
    }

    // 10 pedacos, cada um Aa ou BB: 2^10 strings
    let mut hashes = HashSet::new();
    for bits in 0..1u32 << 10 {
        let mut s = String::new();
        for k in 0..10 {
            s.push_str(if bits >> k & 1 == 0 { "Aa" } else { "BB" });
        }
        hashes.insert(hash_como_java(&s));
    }
    println!("1024 strings, {} hash", hashes.len());

    // o hasher da std tem semente sorteada a cada mapa
    let (a, b) = (RandomState::new(), RandomState::new());
    println!("mesma semente, Aa e BB: {}", a.hash_one("Aa") == a.hash_one("BB"));
    println!("duas sementes, mesmo Aa: {}", a.hash_one("Aa") == b.hash_one("Aa"));
}
```

```output
Aa na mao: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
mesma semente, Aa e BB: false
duas sementes, mesmo Aa: false
```

```notes
7 = "`wrapping_mul` dá a volta como o `int` do Java; um `*` puro aqui daria panic em build de debug."
33 = "Outra semente, outro número: o atacante não prevê a gaveta."
```

## incidente-dedup.log

{{quiz:c1-incident-2}}

# O hash que o Python oferece {track=python}

- O hash() de uma str é aleatorizado por processo: cada execução sorteia a sua semente, então o número não serve para guardar nem para compartilhar.
- À mão, h = 31 * h + c: o int do Python nunca dá overflow, então sem máscara ou módulo ele só cresce, e cada passo fica mais lento.
- Fórmula conhecida permite fabricar colisão; hash igual é suspeita, não prova.

## ideia.md

```md
# O hash que o Python oferece
"472" = 4·100 + 7·10 + 2: um **hash polinomial** de base 10. Cada caractere é um dígito.
O `hash("Aa")` é **aleatorizado**: a semente muda a cada processo. `PYTHONHASHSEED` fixa a semente.
Chave de dict ou set precisa de `__hash__` e `__eq__` que concordem. Uma `list` não tem hash.
À mão, base 31: `(31 * h + ord(c)) & 0xFFFFFFFF` guarda 32 bits. Sem a máscara, o `int` **cresce sem limite**.
Fórmula pública quer dizer **colisão se fabrica**: "Aa" e "BB" dão 2112.
Foi o **HashDoS** de 2011. Uma semente secreta torna a gaveta imprevisível.
```

```notes
3 = "Para `str` e `bytes`, o CPython usa SipHash com essa semente como chave. Um `int` pequeno e não negativo tem como hash o próprio valor, sem semente."
5 = "A conta com um `int` enorme custa tempo proporcional ao tamanho dele."
```

## hash_polinomial.py

```python
import os
import subprocess
import sys


def hash_na_mao(s):
    h = 0
    for c in s:
        h = (31 * h + ord(c)) & 0xFFFFFFFF
    return h


print("Aa à mão:", hash_na_mao("Aa"))
print("BB:", hash_na_mao("BB"))
for s in ["AaAa", "AaBB", "BBAa", "BBBB"]:
    print(f"{s}: {hash_na_mao(s)}")

# 10 pedaços, cada um Aa ou BB: 2^10 strings
textos = [""]
for _ in range(10):
    textos = [t + p for t in textos for p in ("Aa", "BB")]
hashes = {hash_na_mao(t) for t in textos}
print(f"{len(textos)} strings, {len(hashes)} hash")

# sem máscara: o int não dá a volta, só cresce
h = 0
for c in "abracadabra" * 100:
    h = 31 * h + ord(c)
print("bits sem máscara:", h.bit_length())


# o hash() embutido de uma str, em outros processos
def hash_embutido(semente):
    env = {**os.environ, "PYTHONHASHSEED": semente}
    codigo = "print(hash('Aa'))"
    cmd = [sys.executable, "-c", codigo]
    return subprocess.check_output(cmd, env=env)


print("mesma semente:", hash_embutido("1") == hash_embutido("1"))
print("outra semente:", hash_embutido("1") == hash_embutido("2"))
```

```output
Aa à mão: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
bits sem máscara: 5452
mesma semente: True
outra semente: False
```

```notes
9 = "A máscara guarda os 32 bits de baixo, como faria o overflow num inteiro de largura fixa."
28 = "Um `int` de milhares de bits: cada passo novo multiplica o número inteiro."
41 = "Outra semente, outro número: o atacante não prevê a gaveta."
```

## incidente-dedup.log

{{quiz:c1-incident-3}}

# O hash que o Go oferece {track=go}

- String no Go não tem hashCode: o map faz o hash das chaves com uma semente sorteada, e o hash/maphash também usa semente.
- Na mão, h = 31*h + c num inteiro sem sinal: passou do limite, ele dá a volta, sem panic.
- Fórmula conhecida deixa qualquer um fabricar colisões; hash igual é suspeita, não prova.

## ideia.md

```md
# O hash que o Go oferece
"472" = 4·100 + 7·10 + 2: um **hash polinomial** de base 10. Cada caractere é um dígito.
String no Go não tem `hashCode`. O `map` faz o hash das chaves com uma **semente sorteada** e nunca mostra o número.
O `hash/maphash` dá um número, também **com semente**: outra semente, outro número.
Na mão, base 31: `h = 31*h + uint32(s[i])`. A conta sem sinal **dá a volta**: sem erro.
Fórmula pública significa que **colisões podem ser fabricadas**: "Aa" e "BB" dão 2112.
Isso foi o **HashDoS** de 2011. Uma semente secreta torna a gaveta imprevisível.
```

```notes
3 = "Um struct com todos os campos comparáveis já serve de chave de map: não há método para escrever."
5 = "Dar a volta vale para valores calculados em execução: uma constante que estoura não compila."
```

## hash_polinomial.go

```go
package main

import (
	"fmt"
	"hash/maphash"
	"math"
)

func hashBase31(s string) uint32 {
	var h uint32
	for i := range len(s) {
		h = 31*h + uint32(s[i])
	}
	return h
}

func main() {
	fmt.Println("Aa na mao:", hashBase31("Aa"))
	fmt.Println("BB:", hashBase31("BB"))
	for _, s := range []string{"AaAa", "AaBB", "BBAa", "BBBB"} {
		fmt.Printf("%s: %d\n", s, hashBase31(s))
	}

	// 10 pedacos, cada um Aa ou BB: 2^10 strings
	hashes := map[uint32]bool{}
	for bits := range 1 << 10 {
		s := ""
		for k := range 10 {
			s += []string{"Aa", "BB"}[bits>>k&1]
		}
		hashes[hashBase31(s)] = true
	}
	fmt.Println("1024 strings,", len(hashes), "hash")

	// um inteiro sem sinal da a volta, sem erro
	topo := uint64(math.MaxUint64)
	fmt.Println("topo + 1:", topo+1)

	// hash/maphash: o numero depende de uma semente sorteada
	a, b := maphash.MakeSeed(), maphash.MakeSeed()
	fmt.Println("mesma semente, Aa x BB:",
		maphash.String(a, "Aa") == maphash.String(a, "BB"))
	fmt.Println("duas sementes, mesmo Aa:",
		maphash.String(a, "Aa") == maphash.String(b, "Aa"))
}
```

```output
Aa na mao: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
topo + 1: 0
mesma semente, Aa x BB: false
duas sementes, mesmo Aa: false
```

```notes
12 = "O `uint32` guarda os 32 bits de baixo: os mesmos bits de uma soma de 32 bits que estourou."
37 = "O maior `uint64` mais um é 0: conta módulo 2⁶⁴, definida pela linguagem."
44 = "Outra semente, outro número: o atacante não prevê a gaveta."
```

## incidente-dedup.log

{{quiz:c1-incident-4}}

# O hash que o JavaScript oferece {track=js-ts}

- String em JavaScript não tem hashCode: Map e Set comparam pelo conteúdo e nunca mostram um hash.
- Na mão, h = 31 * h + c num number pede | 0: depois de 2⁵³, um number perde dígitos baixos sem avisar.
- Fórmula conhecida deixa qualquer um fabricar colisões; hash igual é suspeita, não prova.

## ideia.md

```md
# O hash que o JavaScript oferece
"472" = 4·100 + 7·10 + 2: um **hash polinomial** de base 10. Cada caractere é um dígito.
String em JavaScript não tem `hashCode`. `Map` e `Set` comparam strings pelo conteúdo e nunca mostram um hash.
Na mão, base 31: `(31 * h + s.charCodeAt(i)) | 0` guarda 32 bits, como o `int` do Java.
Sem o `| 0`, o `number` passa de **2⁵³** e **perde dígitos baixos**, sem erro.
Fórmula pública significa que **colisões podem ser fabricadas**: "Aa" e "BB" dão 2112.
Isso foi o **HashDoS** de 2011. Para guardar um resumo, use `createHash` (**SHA-256**).
```

```notes
4 = "`| 0` corta para um inteiro de 32 bits com sinal."
```

## hash_polinomial.ts

```typescript
import { createHash } from "node:crypto";

function hashComoJava(s: string): number {
  let h = 0;
  for (let i = 0; i < s.length; i++) {
    h = (31 * h + s.charCodeAt(i)) | 0;
  }
  return h;
}

console.log("Aa na mao:", hashComoJava("Aa"));
console.log("BB:", hashComoJava("BB"));
for (const s of ["AaAa", "AaBB", "BBAa", "BBBB"]) {
  console.log(`${s}: ${hashComoJava(s)}`);
}

// 10 pedacos, cada um Aa ou BB: 2^10 strings
let textos = [""];
for (let k = 0; k < 10; k++) {
  textos = textos.flatMap((t) => [t + "Aa", t + "BB"]);
}
const hashes = new Set(textos.map((t) => hashComoJava(t)));
console.log(`${textos.length} strings, ${hashes.size} hash`);

// depois de 2^53, um number nao guarda todo inteiro
console.log("2**53 + 1:", 2 ** 53 + 1);

// SHA-256 nao tem semente: todo processo tem o mesmo resumo
const resumo = createHash("sha256").update("Aa").digest("hex");
console.log("SHA-256 de Aa:", resumo.slice(0, 16));
```

```output
Aa na mao: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
2**53 + 1: 9007199254740992
SHA-256 de Aa: 81acaafba961bb83
```

```notes
6 = "Cada passo volta a 32 bits."
26 = "A conta exata termina em 993."
29 = "Sem semente: mesmo resumo em todo processo."
```

## incidente-dedup.log

{{quiz:c1-incident-5}}

# O hash que o Kotlin herda do Java {track=kotlin}

- Na JVM, a String do Kotlin é a String do Java: hashCode() é o polinômio de base 31, num Int que dá a volta sem erro.
- Na mão, h = 31 * h + c.code: um Char só entra na conta pelo seu código.
- Fórmula conhecida deixa qualquer um fabricar colisões; hash igual é suspeita, não prova.

## ideia.md

```md
# O hash que o Kotlin herda do Java
"472" = 4·100 + 7·10 + 2: um **hash polinomial** de base 10. Cada caractere é um dígito.
Na **JVM** (Java Virtual Machine), a `String` do Kotlin é a do Java: `hashCode()` usa base 31.
Na mão: `fold(0) { h, c -> 31 * h + c.code }`, um passo por caractere.
Depois de 2³¹, o `Int` **dá a volta sem erro**, e o resultado pode ser negativo.
Fórmula pública significa que **colisões podem ser fabricadas**: "Aa" e "BB" dão 2112.
Isso foi o **HashDoS** de 2011. Para identificar conteúdo, use `MessageDigest` (**SHA-256**, Secure Hash Algorithm).
```

```notes
4 = "`fold` leva o hash de um caractere ao próximo; `c.code` é o número do `Char`."
```

## hash_polinomial.kt

```kotlin
import java.security.MessageDigest

fun hashNaMao(s: String): Int =
    s.fold(0) { h, c -> 31 * h + c.code }

fun main() {
    println("Aa na mão: ${hashNaMao("Aa")}")
    println("BB: ${"BB".hashCode()}")
    for (s in listOf("AaAa", "AaBB", "BBAa", "BBBB")) {
        println("$s: ${s.hashCode()}")
    }

    // 10 pedaços, cada um Aa ou BB: 2^10 strings
    var textos = listOf("")
    repeat(10) {
        textos = textos.flatMap { listOf(it + "Aa", it + "BB") }
    }
    val hashes = textos.map { it.hashCode() }.toSet()
    println("${textos.size} strings, ${hashes.size} hash")

    // depois de 2^31 - 1, um Int dá a volta
    var grande = Int.MAX_VALUE
    grande += 1
    println("MAX_VALUE + 1: $grande")

    val resumo = MessageDigest.getInstance("SHA-256")
        .digest("Aa".toByteArray())
    println("SHA-256: ${resumo.size} bytes, hashCode: ${Int.SIZE_BYTES}")
}
```

```output
Aa na mão: 2112
BB: 2112
AaAa: 2031744
AaBB: 2031744
BBAa: 2031744
BBBB: 2031744
1024 strings, 1 hash
MAX_VALUE + 1: -2147483648
SHA-256: 32 bytes, hashCode: 4
```

```notes
4 = "31 vezes o valor anterior, mais o caractere."
23 = "Sem exceção: o valor pula para o `Int` mais negativo."
```

## incidente-dedup.log

{{quiz:c1-incident-6}}

# Rabin-Karp: a janela que rola

- Rolar a janela custa três contas, O(1): tira quem sai vezes B^(m−1), multiplica por B, soma quem entra, tudo módulo um primo M.
- Quando os hashes batem, comparo os caracteres. Esperado O(n + m); com muitas colisões, O(n·m).
- M abaixo de 2³¹ mantém os produtos em inteiros de 64 bits, e o resto depois da subtração nunca pode ficar negativo.
- Para um padrão só, uso a busca da biblioteca padrão. Rabin-Karp compensa com muitos padrões do mesmo tamanho ou para achar trechos repetidos.

## ideia.md

```md
# A janela que rola
Procurar 728 numa fita de dígitos: em vez de reler a janela a cada casa, mantenho o **número da janela**.
Rolar custa três contas, **O(1)**: tira quem sai × B^(m−1), multiplica por B, soma quem entra.
Tudo **módulo um primo M** abaixo de 2³¹: os produtos cabem em inteiros de 64 bits.
Hash bateu? **Confere** os caracteres: pode ser colisão.
Esperado **O(n + m)**. Com muitas colisões, volta a **O(n·m)**.
```

```notes
4 = "Primo espalha os valores. Abaixo de 2³¹, dois valores menores que M multiplicados cabem num inteiro de 64 bits."
```

```panel
kind = "flow"
title = "Base 10, janela 472 → 728"
caption = "Sem reler a janela."
steps = [
  "472",
  "72",
  "720",
  "728",
]
```

```panel
kind = "table"
title = "Quando usar o quê"
caption = "Rabin-Karp: muitos padrões do mesmo tamanho, ou trechos repetidos."
header = ["Caso", "Use"]
rows = [
  ["um padrão", "a busca padrão (`indexOf`, `find`): otimizada, sem colisão"],
  ["pior caso garantido", "KMP (Knuth-Morris-Pratt)"],
  ["muitos padrões de tamanhos variados", "Aho-Corasick"],
]
```

## RabinKarp.java

```java
public class RabinKarp {
    static final long B = 31, M = 13; // M pequeno

    public static void main(String[] a) {
        String txt = "abracadabra", pad = "abra";
        int m = pad.length();
        long bm = 1; // B^(m-1) mod M
        for (int i = 1; i < m; i++) bm = bm * B % M;
        long hp = 0, hj = 0;
        for (int i = 0; i < m; i++) {
            hp = (hp * B + pad.charAt(i)) % M;
            hj = (hj * B + txt.charAt(i)) % M;
        }
        for (int i = 0; ; i++) {
            if (hp == hj) {
                boolean ok = txt.regionMatches(
                    i, pad, 0, m);
                System.out.println("pos " + i + " "
                    + txt.substring(i, i + m) + ": "
                    + (ok ? "achou" : "colisão"));
            }
            if (i + m >= txt.length()) break;
            long sai = txt.charAt(i) * bm % M;
            hj = Math.floorMod(hj - sai, M);
            hj = (hj * B + txt.charAt(i + m)) % M;
        }
    }
}
```

```output
pos 0 abra: achou
pos 1 brac: colisão
pos 7 abra: achou
```

```notes
2 = "As contas são em `long`: com M abaixo de 2³¹, os produtos não estouram."
7 = "B^(m−1) é calculado uma vez: é o peso do caractere que sai."
15 = "Com M = 13 sobra colisão; com 1.000.000.007 quase nunca, mas a conferência fica."
16 = "`regionMatches` compara no lugar, sem criar substring."
24 = "O `%` do Java mantém o sinal: hj − sai pode dar negativo. `floorMod` devolve sempre de 0 a M − 1."
```

```rust name=rabin_karp.rs
fn main() {
    const B: u64 = 31;
    const M: u64 = 13; // M pequeno
    let txt = "abracadabra".as_bytes();
    let pad = "abra".as_bytes();
    let m = pad.len();
    let mut bm = 1; // B^(m-1) mod M
    for _ in 1..m {
        bm = bm * B % M;
    }
    let (mut hp, mut hj) = (0, 0);
    for i in 0..m {
        hp = (hp * B + pad[i] as u64) % M;
        hj = (hj * B + txt[i] as u64) % M;
    }
    for i in 0.. {
        if hp == hj {
            let janela = &txt[i..i + m];
            let ok = janela == pad;
            println!(
                "pos {i} {}: {}",
                String::from_utf8_lossy(janela),
                if ok { "achou" } else { "colisao" }
            );
        }
        if i + m >= txt.len() {
            break;
        }
        let sai = txt[i] as u64 * bm % M;
        hj = (hj + M - sai) % M;
        hj = (hj * B + txt[i + m] as u64) % M;
    }
}
```

```output
pos 0 abra: achou
pos 1 brac: colisao
pos 7 abra: achou
```

```notes
3 = "Com M = 13 sobra colisão; com 1.000.000.007 quase nunca, mas a conferência fica."
7 = "B^(m−1) é calculado uma vez: é o peso do caractere que sai."
30 = "`u64` não tem negativos: `hj - sai` daria panic em build de debug. Somar `M` antes mantém o resultado de 0 a M − 1."
```

```python name=rabin_karp.py
B, M = 31, 13  # M pequeno

txt, pad = "abracadabra", "abra"
m = len(pad)
bm = pow(B, m - 1, M)  # B^(m-1) mod M
hp = hj = 0
for i in range(m):
    hp = (hp * B + ord(pad[i])) % M
    hj = (hj * B + ord(txt[i])) % M

for i in range(len(txt) - m + 1):
    if hp == hj:
        janela = txt[i:i + m]
        ok = janela == pad
        veredito = "achou" if ok else "colisão"
        print(f"pos {i} {janela}: {veredito}")
    if i + m < len(txt):
        sai = ord(txt[i]) * bm
        hj = ((hj - sai) * B + ord(txt[i + m])) % M
```

```output
pos 0 abra: achou
pos 1 brac: colisão
pos 7 abra: achou
```

```notes
5 = "`pow(B, m - 1, M)` tira o resto no caminho, então o número continua pequeno."
19 = "O `%` do Python com `M` positivo nunca dá negativo: não precisa de correção depois da subtração."
```

```go name=rabin_karp.go
package main

import "fmt"

func main() {
	const B, M uint64 = 31, 13 // M pequeno
	txt, pad := "abracadabra", "abra"
	m := len(pad)
	bm := uint64(1) // B^(m-1) mod M
	for range m - 1 {
		bm = bm * B % M
	}
	var hp, hw uint64
	for i := range m {
		hp = (hp*B + uint64(pad[i])) % M
		hw = (hw*B + uint64(txt[i])) % M
	}
	for i := 0; ; i++ {
		if hp == hw {
			trecho := txt[i : i+m]
			veredito := "colisao"
			if trecho == pad {
				veredito = "achou"
			}
			fmt.Printf("pos %d %s: %s\n", i, trecho, veredito)
		}
		if i+m >= len(txt) {
			break
		}
		sai := uint64(txt[i]) * bm % M
		hw = (hw + M - sai) % M
		hw = (hw*B + uint64(txt[i+m])) % M
	}
}
```

```output
pos 0 abra: achou
pos 1 brac: colisao
pos 7 abra: achou
```

```notes
6 = "Com M = 13 há muitas colisões; com 1.000.000.007 quase nunca, mas a conferência fica."
9 = "B^(m−1) é calculado uma vez: é o peso do caractere que sai."
31 = "O caractere que sai é retirado aqui: a janela o perde sem refazer o hash do resto."
```

```typescript name=rabin_karp.ts
const B = 31, M = 13; // M pequeno
const txt = "abracadabra", pad = "abra";
const m = pad.length;
let bm = 1; // B^(m-1) mod M
for (let i = 1; i < m; i++) bm = (bm * B) % M;

let hp = 0, hj = 0;
for (let i = 0; i < m; i++) {
  hp = (hp * B + pad.charCodeAt(i)) % M;
  hj = (hj * B + txt.charCodeAt(i)) % M;
}

for (let i = 0; ; i++) {
  if (hp === hj) {
    const janela = txt.slice(i, i + m);
    const veredito = janela === pad ? "achou" : "colisao";
    console.log(`pos ${i} ${janela}: ${veredito}`);
  }
  if (i + m >= txt.length) break;
  const sai = (txt.charCodeAt(i) * bm) % M;
  hj = (hj - sai + M) % M;
  hj = (hj * B + txt.charCodeAt(i + m)) % M;
}
```

```output
pos 0 abra: achou
pos 1 brac: colisao
pos 7 abra: achou
```

```notes
1 = "Um M pequeno força colisões."
4 = "Peso do caractere que sai."
21 = "O `%` mantém o sinal: some `M` antes."
22 = "Um `number` é exato até 2⁵³: aqui um fator é só B."
```

```kotlin name=rabin_karp.kt
const val B = 31L
const val M = 13L // M pequeno

fun main() {
    val txt = "abracadabra"
    val pad = "abra"
    val m = pad.length
    var bm = 1L // B^(m-1) mod M
    repeat(m - 1) { bm = bm * B % M }
    var hp = 0L
    var hj = 0L
    for (i in 0 until m) {
        hp = (hp * B + pad[i].code) % M
        hj = (hj * B + txt[i].code) % M
    }
    for (i in 0..txt.length - m) {
        if (hp == hj) {
            val janela = txt.substring(i, i + m)
            val veredito = if (janela == pad) "achou" else "colisão"
            println("pos $i $janela: $veredito")
        }
        if (i + m < txt.length) {
            val sai = txt[i].code * bm % M
            hj = (hj - sai).mod(M)
            hj = (hj * B + txt[i + m].code) % M
        }
    }
}
```

```output
pos 0 abra: achou
pos 1 brac: colisão
pos 7 abra: achou
```

```notes
2 = "Um M pequeno força colisões."
9 = "Peso do caractere que sai, calculado uma vez."
19 = "Hash igual só levanta suspeita: o texto é conferido antes de valer."
24 = "`%` mantém o sinal, então `mod` traz o resultado de volta para 0 a M − 1."
```

## armadilha.java

{{quiz:c2-trap-1}}

# Blocos por conteúdo: dois hashes, dois papéis

- Com blocos de tamanho fixo, inserir alguns bytes no começo desloca todos os cortes e nada se reaproveita.
- No corte por conteúdo, uma janela pequena rola e corta onde os últimos k bits do hash são zero: blocos de ~2^k bytes, e os cortes voltam aos mesmos lugares.
- O hash rolante só decide onde cortar. Quem identifica o bloco é o SHA-256: o arquivo vira lista de hashes e só bloco novo sobe.

## ideia.md

```md
# Cortar pelo conteúdo
Livro em blocos de 10 páginas: uma página nova no começo desloca todos os cortes. Nada se reaproveita.
Cortando no fim de cada capítulo, só o 1º bloco muda.
**Chunking por conteúdo**: uma janela de ~48 bytes rola e corta onde os últimos k bits do hash são zero. Blocos de ~2^k bytes.
Cada bloco é chaveado pelo **SHA-256** (Secure Hash Algorithm, Algoritmo de Hash Seguro) num **armazenamento endereçado por conteúdo**.
O arquivo vira uma lista de hashes, e só bloco novo sobe.
restic e Borg deduplicam versões assim. O rsync acha com um checksum rolante o que o destino já tem.
```

```panel
kind = "table"
title = "Dois hashes, dois papéis"
header = ["Papel", "Hash", "Precisa de"]
rows = [
  ["decidir onde cortar", "rolante", "O(1) por byte"],
  ["identificar o bloco", "SHA-256", "resistência a colisão"],
]
```

## Blocos.java

```java
import java.util.*;

public class Blocos {
    static final long B = 256, M = 1_000_000_007L;

    static List<String> porConteudo(String s,
            int w, int bits) {
        var blocos = new ArrayList<String>();
        long bw = 1; // B^(w-1) mod M
        for (int i = 1; i < w; i++) bw = bw * B % M;
        long mascara = (1L << bits) - 1, h = 0;
        int ini = 0;
        for (int i = 0; i < s.length(); i++) {
            if (i >= w) h = Math.floorMod(
                h - s.charAt(i - w) * bw % M, M);
            h = (h * B + s.charAt(i)) % M;
            if (i + 1 - ini >= w
                    && (h & mascara) == 0) {
                blocos.add(s.substring(ini, i + 1));
                ini = i + 1;
            }
        }
        if (ini < s.length())
            blocos.add(s.substring(ini));
        return blocos;
    }

    static List<String> fixos(String s, int tam) {
        var b = new ArrayList<String>();
        for (int i = 0; i < s.length(); i += tam)
            b.add(s.substring(i,
                Math.min(s.length(), i + tam)));
        return b;
    }

    static String reuso(List<String> v1,
            List<String> v2) {
        var antes = new HashSet<>(v1);
        long r = v2.stream()
            .filter(antes::contains).count();
        return String.format(Locale.of("pt", "BR"),
            "%d de %d (%.1f%%)", r, v2.size(),
            100.0 * r / v2.size());
    }

    public static void main(String[] a) {
        String[] p = {"pedido", "cliente",
            "pagamento", "status", "valor",
            "entrega", "nota", "boleto", "pix",
            "cartao"};
        var r = new Random(9);
        var doc = new StringBuilder();
        for (int i = 0; i < 4_000; i++)
            doc.append(p[r.nextInt(p.length)])
                .append(' ');
        String v1 = doc.toString();
        String v2 = "CABEÇALHO NOVO " + v1;
        System.out.println("fixos de 64:  " + reuso(
            fixos(v1, 64), fixos(v2, 64)));
        System.out.println("por conteúdo: " + reuso(
            porConteudo(v1, 16, 6),
            porConteudo(v2, 16, 6)));
    }
}
```

```output
fixos de 64:  0 de 430 (0,0%)
por conteúdo: 349 de 350 (99,7%)
```

```notes
17 = "Ainda não tem janela cheia desde o último corte: não corta."
18 = "6 bits zero: chance de 1 em 64 em cada posição."
```

```rust name=blocos.rs
use std::collections::HashSet;

const B: u64 = 256;
const M: u64 = 1_000_000_007;

fn por_conteudo(s: &[u8], w: usize, bits: u32) -> Vec<&[u8]> {
    let mut blocos = Vec::new();
    let mut bw = 1; // B^(w-1) mod M
    for _ in 1..w {
        bw = bw * B % M;
    }
    let mascara = (1u64 << bits) - 1;
    let (mut h, mut ini) = (0u64, 0);
    for i in 0..s.len() {
        if i >= w {
            h = (h + M - s[i - w] as u64 * bw % M) % M;
        }
        h = (h * B + s[i] as u64) % M;
        if i + 1 - ini >= w
            && h & mascara == 0
        {
            blocos.push(&s[ini..=i]);
            ini = i + 1;
        }
    }
    if ini < s.len() {
        blocos.push(&s[ini..]);
    }
    blocos
}

fn reuso(v1: &[&[u8]], v2: &[&[u8]]) -> String {
    let antes: HashSet<_> = v1.iter().collect();
    let r = v2.iter().filter(|c| antes.contains(c)).count();
    let pct = 100.0 * r as f64 / v2.len() as f64;
    format!("{r} de {} ({:.1}%)", v2.len(), pct).replace('.', ",")
}

fn main() {
    let p = ["pedido", "cliente", "pagamento", "status", "valor",
        "entrega", "nota", "vale", "transferencia", "cartao"];
    let mut estado: u64 = 9;
    let mut doc = String::new();
    for _ in 0..3_500 {
        estado = estado
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        doc.push_str(p[(estado >> 33) as usize % p.len()]);
        doc.push(' ');
    }
    let v1 = doc.as_bytes();
    let v2_texto = format!("CABECALHO NOVO {doc}");
    let v2 = v2_texto.as_bytes();
    let f1: Vec<&[u8]> = v1.chunks(64).collect();
    let f2: Vec<&[u8]> = v2.chunks(64).collect();
    println!("fixos de 64:  {}", reuso(&f1, &f2));
    println!("por conteudo: {}", reuso(&por_conteudo(v1, 16, 6), &por_conteudo(v2, 16, 6)));
}
```

```output
fixos de 64:  0 de 417 (0,0%)
por conteudo: 376 de 377 (99,7%)
```

```notes
19 = "Ainda não tem janela cheia desde o último corte: não corta."
20 = "6 bits zero: chance de 1 em 64 em cada posição."
46 = "A `std` não tem números aleatórios: um LCG pequeno com `wrapping_mul` dá o mesmo texto a cada execução."
```

```python name=blocos.py
import random

B, M = 256, 1_000_000_007


def por_conteudo(s, w, bits):
    blocos = []
    bw = pow(B, w - 1, M)  # B^(w-1) mod M
    mascara = (1 << bits) - 1
    h = ini = 0
    for i, c in enumerate(s):
        if i >= w:
            h -= ord(s[i - w]) * bw
        h = (h * B + ord(c)) % M
        if i + 1 - ini >= w and h & mascara == 0:
            blocos.append(s[ini:i + 1])
            ini = i + 1
    if ini < len(s):
        blocos.append(s[ini:])
    return blocos


def fixos(s, tam):
    return [s[i:i + tam] for i in range(0, len(s), tam)]


def reuso(v1, v2):
    antes = set(v1)
    r = sum(bloco in antes for bloco in v2)
    pct = f"{r / len(v2):.1%}".replace(".", ",")
    return f"{r} de {len(v2)} ({pct})"


palavras = ["pedido", "cliente", "pagamento", "status", "valor",
            "entrega", "nota", "boleto", "pix", "cartao"]
rng = random.Random(9)
v1 = "".join(rng.choice(palavras) + " " for _ in range(4_000))
v2 = "CABEÇALHO NOVO " + v1
print("fixos de 64: ", reuso(fixos(v1, 64), fixos(v2, 64)))
print("por conteúdo:", reuso(por_conteudo(v1, 16, 6),
                             por_conteudo(v2, 16, 6)))
```

```output
fixos de 64:  0 de 432 (0,0%)
por conteúdo: 398 de 399 (99,7%)
```

```notes
15 = "Ainda não tem janela cheia desde o último corte: não corta."
36 = "Um `Random` com semente fixa dá o mesmo texto a cada execução."
```

```go name=blocos.go
package main

import (
	"fmt"
	"math/rand/v2"
	"strings"
)

const B, M uint64 = 256, 1_000_000_007

func porConteudo(s string, w, bits int) []string {
	var blocos []string
	bw := uint64(1) // B^(w-1) mod M
	for range w - 1 {
		bw = bw * B % M
	}
	mascara := uint64(1)<<bits - 1
	var h uint64
	inicio := 0
	for i := range len(s) {
		if i >= w {
			h = (h + M - uint64(s[i-w])*bw%M) % M
		}
		h = (h*B + uint64(s[i])) % M
		if i+1-inicio >= w &&
			h&mascara == 0 {
			blocos = append(blocos, s[inicio:i+1])
			inicio = i + 1
		}
	}
	if inicio < len(s) {
		blocos = append(blocos, s[inicio:])
	}
	return blocos
}

func fixos(s string, tam int) []string {
	var c []string
	for i := 0; i < len(s); i += tam {
		c = append(c, s[i:min(len(s), i+tam)])
	}
	return c
}

func reaproveita(v1, v2 []string) string {
	antes := map[string]bool{}
	for _, c := range v1 {
		antes[c] = true
	}
	r := 0
	for _, c := range v2 {
		if antes[c] {
			r++
		}
	}
	pct := 100 * float64(r) / float64(len(v2))
	return fmt.Sprintf("%d de %d (%.1f%%)", r, len(v2), pct)
}

func main() {
	palavras := []string{"pedido", "cliente", "pagamento", "status", "valor",
		"entrega", "nota", "cupom", "pix", "cartao"}
	rng := rand.New(rand.NewPCG(9, 9))
	var doc strings.Builder
	for range 3_500 {
		doc.WriteString(palavras[rng.IntN(len(palavras))])
		doc.WriteByte(' ')
	}
	v1 := doc.String()
	v2 := "CABECALHO NOVO " + v1
	fmt.Println("fixos 64:    ", reaproveita(fixos(v1, 64), fixos(v2, 64)))
	fmt.Println("por conteudo:", reaproveita(
		porConteudo(v1, 16, 6), porConteudo(v2, 16, 6)))
}
```

```output
fixos 64:     0 de 374 (0.0%)
por conteudo: 352 de 353 (99.7%)
```

```notes
25 = "Ainda não há uma janela inteira desde o último corte: sem corte."
26 = "6 bits zerados: chance de 1 em 64 a cada posição."
63 = "Um `PCG` com semente fixa dá o mesmo texto em toda execução."
```


```typescript name=blocos.ts
const B = 256, M = 1_000_000_007;

function porConteudo(s: string, w: number, bits: number): string[] {
  const blocos: string[] = [];
  let bw = 1; // B^(w-1) mod M
  for (let i = 1; i < w; i++) bw = (bw * B) % M;
  const mascara = (1 << bits) - 1;
  let h = 0, inicio = 0;
  for (let i = 0; i < s.length; i++) {
    if (i >= w) {
      h = (h - ((s.charCodeAt(i - w) * bw) % M) + M) % M;
    }
    h = (h * B + s.charCodeAt(i)) % M;
    if (i + 1 - inicio >= w && (h & mascara) === 0) {
      blocos.push(s.slice(inicio, i + 1));
      inicio = i + 1;
    }
  }
  if (inicio < s.length) blocos.push(s.slice(inicio));
  return blocos;
}

function fixos(s: string, tam: number): string[] {
  const blocos: string[] = [];
  for (let i = 0; i < s.length; i += tam) {
    blocos.push(s.slice(i, i + tam));
  }
  return blocos;
}

function reuso(v1: string[], v2: string[]): string {
  const antes = new Set(v1);
  const r = v2.filter((b) => antes.has(b)).length;
  const pct = ((100 * r) / v2.length).toFixed(1).replace(".", ",");
  return `${r} de ${v2.length} (${pct}%)`;
}

const palavras = ["pedido", "cliente", "pagamento", "status", "valor",
  "entrega", "nota", "boleto", "pix", "cartao"];
let semente = 21; // Park-Miller: mesmo texto em toda execucao
let v1 = "";
for (let i = 0; i < 4_000; i++) {
  semente = (semente * 48_271) % 2_147_483_647;
  v1 += palavras[semente % palavras.length] + " ";
}
const v2 = "CABECALHO NOVO " + v1;
console.log("fixos de 64:", reuso(fixos(v1, 64), fixos(v2, 64)));
console.log("por conteudo:",
  reuso(porConteudo(v1, 16, 6), porConteudo(v2, 16, 6)));
```

```output
fixos de 64: 0 de 431 (0,0%)
por conteudo: 348 de 349 (99,7%)
```

```notes
14 = "Sem corte antes de `w` bytes desde o último; depois, 6 bits zero são 1 chance em 64."
40 = "O `Math.random` não aceita semente, então um gerador pequeno dá o mesmo texto em toda execução."
```

```kotlin name=blocos.kt
import java.util.Locale
import java.util.Random

const val B = 256L
const val M = 1_000_000_007L

fun porConteudo(s: String, w: Int, bits: Int): List<String> {
    val blocos = mutableListOf<String>()
    var bw = 1L // B^(w-1) mod M
    repeat(w - 1) { bw = bw * B % M }
    val mascara = (1L shl bits) - 1
    var h = 0L
    var ini = 0
    for (i in s.indices) {
        if (i >= w) h = (h - s[i - w].code * bw % M).mod(M)
        h = (h * B + s[i].code) % M
        if (i + 1 - ini >= w && (h and mascara) == 0L) {
            blocos.add(s.substring(ini, i + 1))
            ini = i + 1
        }
    }
    if (ini < s.length) blocos.add(s.substring(ini))
    return blocos
}

fun reuso(v1: List<String>, v2: List<String>): String {
    val antes = v1.toHashSet()
    val r = v2.count { it in antes }
    val pct = "%.1f".format(Locale.of("pt", "BR"), 100.0 * r / v2.size)
    return "$r de ${v2.size} ($pct%)"
}

fun main() {
    val palavras = listOf("pedido", "cliente",
        "pagamento", "status", "valor", "entrega", "nota",
        "boleto", "pix", "cartao")
    val rng = Random(9)
    val doc = StringBuilder()
    repeat(4_000) { doc.append(palavras[rng.nextInt(palavras.size)]).append(' ') }
    val v1 = doc.toString()
    val v2 = "CABEÇALHO NOVO " + v1
    println("fixos de 64:  " + reuso(v1.chunked(64), v2.chunked(64)))
    println("por conteúdo: " + reuso(porConteudo(v1, 16, 6), porConteudo(v2, 16, 6)))
}
```

```output
fixos de 64:  0 de 430 (0,0%)
por conteúdo: 349 de 350 (99,7%)
```

```notes
17 = "Janela cheia desde o último corte e 6 bits zero (1 em 64): corta."
37 = "`java.util.Random` com semente fixa dá o mesmo texto em toda execução."
```

```panel
kind = "bars"
title = "Blocos reaproveitados na versão 2"
caption = "A versão 2 só ganhou 15 caracteres no começo."
unit = "%"
items = [
  { label = "fixos de 64", value = 0.0, color = "erro", text = "0%" },
  { label = "por conteúdo", value = 99.7, color = "ok", text = "99,7%" },
]
```

## armadilha.java

{{quiz:c3-trap-1}}

# Mais fundo: o que o entrevistador cava

- Com alfabeto pequeno, a janela vira um número exato: DNA em 2 bits por letra, rolar é shift de 2, OR com a nova letra e máscara de 20 bits.
- Se existe substring repetida de tamanho L, existe de todo tamanho menor: busca binária em L com o hash rolante, O(n log n) esperado.
- Conferir garante correção; aleatorizar garante tempo: base sorteada na subida e, se preciso, dois módulos.
- No corte por conteúdo, o mínimo evita blocos minúsculos e o máximo evita um bloco gigante num trecho de um byte repetido.

## ideia.md

```md
# O que o entrevistador cava
**Alfabeto pequeno**: DNA (Deoxyribonucleic Acid, Ácido Desoxirribonucleico) tem 4 letras, A=00, C=01, G=10, T=11. 10 letras cabem em 20 bits.
Isso é **codificação**, não hash: sem colisão, nem precisa conferir.
**Longest Duplicate Substring**: "existe repetida de tamanho L?" sai em O(n) esperado com o rolante.
A resposta é **monotônica**: busca binária em L entre 1 e n−1, **O(n log n)** esperado.
**Adversário** que conhece B e M faz toda janela colidir: volta a O(n·m).
Defesa: **base sorteada** na subida e, se preciso, **hash duplo** com dois módulos.
```

```notes
5 = "Se existe repetida de tamanho L, corte um caractere das duas cópias: ainda são iguais."
7 = "Só trata como igual o que bate nos dois módulos."
```

```panel
kind = "table"
title = "Conferir x aleatorizar"
header = ["Defesa", "Garante"]
rows = [
  ["conferir caractere a caractere", "a resposta certa"],
  ["base aleatória", "o tempo"],
]
```

## Repetidos10.java

```java
import java.util.*;

public class Repetidos10 {
    static List<String> repetidos10(String s) {
        int k = 10, mascara = (1 << (2 * k)) - 1;
        Set<Integer> vistos = new HashSet<>(),
            jaNaResposta = new HashSet<>();
        List<String> resposta = new ArrayList<>();
        int janela = 0;
        for (int i = 0; i < s.length(); i++) {
            int codigo = switch (s.charAt(i)) {
                case 'A' -> 0; case 'C' -> 1;
                case 'G' -> 2; default -> 3;
            };
            janela = ((janela << 2) | codigo)
                & mascara;
            if (i >= k - 1 && !vistos.add(janela)
                    && jaNaResposta.add(janela))
                resposta.add(
                    s.substring(i - k + 1, i + 1));
        }
        return resposta;
    }

    public static void main(String[] a) {
        System.out.println(repetidos10(
            "AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"));
    }
}
```

```output
[AAAAACCCCC, CCCCCAAAAA]
```

```notes
15 = "Empurra a letra mais velha para fora; a máscara corta o que passou de 20 bits."
17 = "add devolve false quando já existia: é a repetição."
```

```rust name=repetidos10.rs
use std::collections::HashSet;

fn repetidos10(s: &str) -> Vec<&str> {
    let k = 10;
    let mascara: u32 = (1 << (2 * k)) - 1;
    let mut vistos = HashSet::new();
    let mut ja_na_resposta = HashSet::new();
    let mut resposta = Vec::new();
    let mut janela: u32 = 0;
    for (i, b) in s.bytes().enumerate() {
        let codigo = match b {
            b'A' => 0,
            b'C' => 1,
            b'G' => 2,
            _ => 3,
        };
        janela = ((janela << 2) | codigo)
            & mascara;
        if i >= k - 1 && !vistos.insert(janela)
            && ja_na_resposta.insert(janela)
        {
            resposta.push(&s[i + 1 - k..=i]);
        }
    }
    resposta
}

fn main() {
    println!("{:?}", repetidos10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"));
}
```

```output
["AAAAACCCCC", "CCCCCAAAAA"]
```

```notes
17 = "Empurra a letra mais velha para fora; a máscara corta o que passou de 20 bits."
19 = "`insert` devolve false quando o valor já estava lá: essa é a repetição."
```

```python name=repetidos10.py
CODIGOS = {"A": 0, "C": 1, "G": 2, "T": 3}


def repetidos10(s):
    k = 10
    mascara = (1 << (2 * k)) - 1
    vistos, ja_na_resposta = set(), set()
    resposta = []
    janela = 0
    for i, letra in enumerate(s):
        janela = ((janela << 2) | CODIGOS[letra]) & mascara
        if i < k - 1:
            continue
        if janela not in vistos:
            vistos.add(janela)
        elif janela not in ja_na_resposta:
            ja_na_resposta.add(janela)
            resposta.append(s[i - k + 1:i + 1])
    return resposta


print(repetidos10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"))
```

```output
['AAAAACCCCC', 'CCCCCAAAAA']
```

```notes
11 = "Empurra a letra mais velha para fora; a máscara corta o que passou de 20 bits. Um `int` do Python guardaria todos."
```

```go name=repetidos10.go
package main

import "fmt"

func repetidos10(s string) []string {
	const k = 10
	const mascara uint32 = 1<<(2*k) - 1
	codigos := map[byte]uint32{'A': 0, 'C': 1, 'G': 2, 'T': 3}
	vistos := map[uint32]bool{}
	naResposta := map[uint32]bool{}
	var resposta []string
	var janela uint32
	for i := range len(s) {
		janela = (janela<<2 | codigos[s[i]]) & mascara
		if i < k-1 {
			continue
		}
		if !vistos[janela] {
			vistos[janela] = true
		} else if !naResposta[janela] {
			naResposta[janela] = true
			resposta = append(resposta, s[i-k+1:i+1])
		}
	}
	return resposta
}

func main() {
	fmt.Println(repetidos10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"))
}
```

```output
[AAAAACCCCC CCCCCAAAAA]
```

```notes
14 = "Empurra a letra mais antiga para fora; a máscara corta o que passou dos 20 bits."
18 = "Uma chave ausente é lida como `false`: não precisa testar antes."
```

```typescript name=repetidos10.ts
const CODIGOS: Record<string, number> = { A: 0, C: 1, G: 2, T: 3 };

function repetidos10(s: string): string[] {
  const k = 10;
  const mascara = (1 << (2 * k)) - 1;
  const vistos = new Set<number>();
  const jaNaResposta = new Set<number>();
  const resposta: string[] = [];
  let janela = 0;
  for (let i = 0; i < s.length; i++) {
    janela = ((janela << 2) | CODIGOS[s[i]]) & mascara;
    if (i < k - 1) continue;
    if (!vistos.has(janela)) {
      vistos.add(janela);
    } else if (!jaNaResposta.has(janela)) {
      jaNaResposta.add(janela);
      resposta.push(s.slice(i - k + 1, i + 1));
    }
  }
  return resposta;
}

console.log(repetidos10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"));
```

```output
[ 'AAAAACCCCC', 'CCCCCAAAAA' ]
```

```notes
11 = "Empurra a letra mais velha para fora; a máscara corta o que passou de 20 bits."
15 = "Já vista e ainda não listada: essa é a repetição."
```

```kotlin name=repetidos10.kt
fun repetidos10(s: String): List<String> {
    val k = 10
    val mascara = (1 shl (2 * k)) - 1
    val vistos = HashSet<Int>()
    val jaNaResposta = HashSet<Int>()
    val resposta = mutableListOf<String>()
    var janela = 0
    for ((i, letra) in s.withIndex()) {
        val codigo = when (letra) {
            'A' -> 0
            'C' -> 1
            'G' -> 2
            else -> 3
        }
        janela = ((janela shl 2) or codigo) and mascara
        if (i >= k - 1 && !vistos.add(janela) && jaNaResposta.add(janela)) {
            resposta.add(s.substring(i - k + 1, i + 1))
        }
    }
    return resposta
}

fun main() {
    println(repetidos10("AAAAACCCCCAAAAACCCCCCAAAAAGGGTTT"))
}
```

```output
[AAAAACCCCC, CCCCCAAAAA]
```

```notes
8 = "`withIndex()` entrega cada caractere com a posição."
15 = "`shl` empurra a letra mais velha para fora; `and` corta o que passou de 20 bits."
16 = "`add` devolve false quando já estava lá: é a repetição."
```

## incidente-backup.log

{{quiz:c4-incident-1}}
