+++
title = "Hash de senhas"
npc = "Tesoureiro Otávio"
hello = [
  "Bem-vindo ao Cofre. Aqui não guardo a senha de ninguém.",
  "Guardo só o molde. Quem chega, eu moldo de novo e confiro dente por dente.",
]
after = "Conferido até o último dente, molde novo no lugar do velho, pepper trancado. O cofre dorme tranquilo."

[techniques.constant-time-compare]
name = "Comparar em tempo constante"
desc = "A comparação em tempo constante percorre todos os bytes e não vaza onde parou (em Java, MessageDigest.isEqual)."

[techniques.rehash-on-login]
name = "Rehash no login"
desc = "Hash fraco ou antigo se refaz no próximo login certo, a única hora em que a senha existe em claro."

[techniques.pepper-in-vault]
name = "Pepper no cofre"
desc = "O pepper, secreto e igual para todos, fica num cofre ou KMS, nunca no banco que pode vazar."
+++

# Hash não volta, salt não é segredo

- Codificar só muda o formato, cifrar volta com a chave e hash não volta. Senha é hash porque a chave vaza junto com o banco.
- O atacante não inverte o hash, ele chuta: calcula o hash de cada palpite e compara.
- Salt: aleatório, um por usuário, na mesma linha, não é segredo. Pepper: secreto, único, fora do banco.

## ideia.md

```md
# Hash não volta, salt não é segredo
Senha vai no moedor de carne: vira outra coisa e não desmonta.
- **Codificar** (base64) só muda o formato. **Cifrar** com **AES** (Advanced Encryption Standard, Padrão Avançado de Criptografia) volta com a chave. **Hash** não volta.
- Senha cifrada some junto com a chave, que costuma vazar com o banco. Por isso senha é hash.
- O atacante não inverte o hash, ele **chuta**: calcula o hash de cada palpite e compara.
- Vale até para o **SHA** (Secure Hash Algorithm, Algoritmo de Hash Seguro) 256 e para o **MD5** (Message-Digest Algorithm 5, Algoritmo de Resumo de Mensagem 5), que é quebrado.
- **Salt**: aleatório, um por usuário, na linha do hash. Mata a tabela pré-calculada e esconde quem repete senha.
- **Pepper**: o contrário. Secreto, igual para todos, fora do banco, no cofre ou no **KMS** (Key Management Service, Serviço de Gerenciamento de Chaves). Só ajuda se o banco vaza e ele não.
```

```notes
5 = "Pré-imagem e colisão não tratam de adivinhação: senha tem pouca entropia."
7 = "Fica na mesma linha do banco; 16 bytes de SecureRandom."
```

```panel
kind = "table"
title = "Três coisas que se confundem"
header = ["Operação", "Volta?", "Com o quê", "Serve para senha?"]
rows = [
  ["base64", "sim", "nada, qualquer um decodifica", "não"],
  ["AES", "sim", "a chave", "não: a chave vaza com o banco"],
  ["hash", "não", "só chutando", "sim, se for lento"],
]
```

## SaltContraTabela.java

```java
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;

public class SaltContraTabela {
    static String sha(String s) throws Exception {
        var d = MessageDigest.getInstance("SHA-256")
            .digest(s.getBytes(StandardCharsets.UTF_8));
        return HexFormat.of().formatHex(d);
    }

    static void mostra(String u, String extra, String h,
            Map<String, String> tabela) {
        String achou = tabela.get(h);
        System.out.println(u + " " + extra
            + h.substring(0, 10) + "… "
            + (achou != null
                ? "QUEBRADA: " + achou : "ok"));
    }

    public static void main(String[] args)
            throws Exception {
        // o atacante calcula antes, uma vez só
        var comuns = List.of("123456", "123456789",
            "senha", "qwerty", "password", "111111",
            "brasil", "abc123");
        Map<String, String> tabela = new HashMap<>();
        for (String s : comuns) tabela.put(sha(s), s);
        System.out.println("tabela: " + tabela.size()
            + " hashes pré-calculados");

        var usuarios =
            new LinkedHashMap<String, String>();
        usuarios.put("ana", "123456");
        usuarios.put("bruno", "brasil");
        usuarios.put("carla", "123456");
        usuarios.put("diego", "T3rra-Vermelha!42");

        System.out.println("\n-- sem salt --");
        for (var u : usuarios.entrySet())
            mostra(u.getKey(), "",
                sha(u.getValue()), tabela);

        System.out.println("\n-- com salt --");
        // fixos p/ repetir; em produção: SecureRandom
        var salts = Map.of("ana", "9f2c71e0",
            "bruno", "4ab8d311", "carla", "e07d5c92",
            "diego", "13c6f0a4");
        for (var u : usuarios.entrySet()) {
            String salt = salts.get(u.getKey());
            mostra(u.getKey(), salt + " ",
                sha(salt + u.getValue()), tabela);
        }
    }
}
```

```output
tabela: 8 hashes pré-calculados

-- sem salt --
ana 8d969eef6e… QUEBRADA: 123456
bruno b08b0a5c88… QUEBRADA: brasil
carla 8d969eef6e… QUEBRADA: 123456
diego 83eaeb0a78… ok

-- com salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 dbf0db7000… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
41 = "Ana e carla saem com o mesmo hash: quem olha a base já sabe que as duas usam a mesma senha."
52 = "O salt não deixa o SHA-256 lento: a tabela morre, o chute por usuário continua bilionário."
```

```python name=salt_contra_tabela.py
from hashlib import sha256


def sha(s: str) -> str:
    return sha256(s.encode("utf-8")).hexdigest()


def mostra(usuario: str, extra: str, h: str, tabela: dict):
    achou = tabela.get(h)
    resultado = f"QUEBRADA: {achou}" if achou else "ok"
    print(f"{usuario} {extra}{h[:10]}… {resultado}")


# o atacante calcula antes, uma vez só
comuns = ["123456", "123456789", "senha", "qwerty",
          "password", "111111", "brasil", "abc123"]
tabela = {sha(s): s for s in comuns}
print(f"tabela: {len(tabela)} hashes pré-calculados")

usuarios = {"ana": "123456", "bruno": "brasil",
         "carla": "123456", "diego": "T3rra-Vermelha!42"}

print("\n-- sem salt --")
for usuario, senha in usuarios.items():
    mostra(usuario, "", sha(senha), tabela)

print("\n-- com salt --")
# fixos p/ repetir; em produção: secrets
salts = {"ana": "9f2c71e0", "bruno": "4ab8d311",
         "carla": "e07d5c92", "diego": "13c6f0a4"}
for usuario, senha in usuarios.items():
    salt = salts[usuario]
    mostra(usuario, f"{salt} ", sha(salt + senha), tabela)
```

```output
tabela: 8 hashes pré-calculados

-- sem salt --
ana 8d969eef6e… QUEBRADA: 123456
bruno b08b0a5c88… QUEBRADA: brasil
carla 8d969eef6e… QUEBRADA: 123456
diego 83eaeb0a78… ok

-- com salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 dbf0db7000… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
25 = "Ana e Carla têm o mesmo hash: quem lê a tabela sabe que usam a mesma senha."
33 = "O salt não deixa o SHA-256 lento: a tabela morre, mas chutar por usuário continua na casa dos bilhões."
```

```go name=salt_contra_tabela.go
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
)

func sha(s string) string {
	d := sha256.Sum256([]byte(s))
	return hex.EncodeToString(d[:])
}

func mostra(u, extra, h string, tabela map[string]string) {
	res := "ok"
	if achou, ok := tabela[h]; ok {
		res = "QUEBRADA: " + achou
	}
	fmt.Println(u + " " + extra + h[:10] + "… " + res)
}

func main() {
	// o atacante calcula antes, uma vez só
	comuns := []string{"123456", "123456789",
		"senha", "qwerty", "password", "111111",
		"brasil", "abc123"}
	tabela := map[string]string{}
	for _, s := range comuns {
		tabela[sha(s)] = s
	}
	fmt.Println("tabela:", len(tabela), "hashes pré-calculados")

	usuarios := []struct{ nome, senha string }{
		{"ana", "123456"},
		{"bruno", "brasil"},
		{"carla", "123456"},
		{"diego", "T3rra-Vermelha!42"},
	}

	fmt.Println("\n-- sem salt --")
	for _, u := range usuarios {
		mostra(u.nome, "", sha(u.senha), tabela)
	}

	fmt.Println("\n-- com salt --")
	// fixos p/ repetir; em produção: crypto/rand
	salts := map[string]string{"ana": "9f2c71e0",
		"bruno": "4ab8d311", "carla": "e07d5c92",
		"diego": "13c6f0a4"}
	for _, u := range usuarios {
		salt := salts[u.nome]
		mostra(u.nome, salt+" ",
			sha(salt+u.senha), tabela)
	}
}
```

```output
tabela: 8 hashes pré-calculados

-- sem salt --
ana 8d969eef6e… QUEBRADA: 123456
bruno b08b0a5c88… QUEBRADA: brasil
carla 8d969eef6e… QUEBRADA: 123456
diego 83eaeb0a78… ok

-- com salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 dbf0db7000… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
42 = "Ana e carla saem com o mesmo hash: quem olha a base já sabe que as duas usam a mesma senha."
53 = "O salt não deixa o SHA-256 lento: a tabela morre, o chute por usuário continua bilionário."
```

```typescript name=salt-contra-tabela.ts
import { createHash } from "node:crypto";

const sha = (s: string): string =>
  createHash("sha256").update(s).digest("hex");

function mostra(u: string, extra: string, h: string,
    tabela: Map<string, string>): void {
  const achou = tabela.get(h);
  const res = achou ? `QUEBRADA: ${achou}` : "ok";
  console.log(`${u} ${extra}${h.slice(0, 10)}… ${res}`);
}

// o atacante calcula antes, uma vez só
const comuns = ["123456", "123456789", "senha", "qwerty",
  "password", "111111", "brasil", "abc123"];
const tabela = new Map(comuns.map((s) => [sha(s), s]));
console.log("tabela:", tabela.size, "hashes pré-calculados");

const usuarios = [
  { nome: "ana", senha: "123456" },
  { nome: "bruno", senha: "brasil" },
  { nome: "carla", senha: "123456" },
  { nome: "diego", senha: "T3rra-Vermelha!42" },
];

console.log("\n-- sem salt --");
for (const u of usuarios)
  mostra(u.nome, "", sha(u.senha), tabela);

console.log("\n-- com salt --");
// fixos p/ repetir; em produção: randomBytes
const salts: Record<string, string> = {
  ana: "9f2c71e0", bruno: "4ab8d311",
  carla: "e07d5c92", diego: "13c6f0a4",
};
for (const u of usuarios) {
  const salt = salts[u.nome];
  mostra(u.nome, `${salt} `, sha(salt + u.senha), tabela);
}
```

```output
tabela: 8 hashes pré-calculados

-- sem salt --
ana 8d969eef6e… QUEBRADA: 123456
bruno b08b0a5c88… QUEBRADA: brasil
carla 8d969eef6e… QUEBRADA: 123456
diego 83eaeb0a78… ok

-- com salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 dbf0db7000… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
28 = "Ana e carla saem com o mesmo hash: quem olha a base já sabe que as duas usam a mesma senha."
38 = "O salt não deixa o SHA-256 lento: a tabela morre, o chute por usuário continua bilionário."
```

```kotlin name=salt_contra_tabela.kt
import java.security.MessageDigest

fun sha(s: String): String =
    MessageDigest.getInstance("SHA-256")
        .digest(s.toByteArray())
        .toHexString()

fun mostra(
    u: String, extra: String, h: String,
    tabela: Map<String, String>,
) {
    val achou = tabela[h]
        ?.let { "QUEBRADA: $it" } ?: "ok"
    println("$u $extra${h.take(10)}… $achou")
}

fun main() {
    // o atacante calcula antes, uma vez só
    val comuns = listOf(
        "123456", "123456789", "senha", "qwerty",
        "password", "111111", "brasil", "abc123",
    )
    val tabela = comuns.associateBy(::sha)
    println("tabela: ${tabela.size} hashes pré-calculados")

    val usuarios = mapOf(
        "ana" to "123456", "bruno" to "brasil",
        "carla" to "123456", "diego" to "T3rra-Vermelha!42",
    )

    println("\n-- sem salt --")
    for ((u, s) in usuarios) mostra(u, "", sha(s), tabela)

    println("\n-- com salt --")
    // fixos p/ repetir; em produção: SecureRandom
    val salts = mapOf(
        "ana" to "9f2c71e0", "bruno" to "4ab8d311",
        "carla" to "e07d5c92", "diego" to "13c6f0a4",
    )
    for ((u, s) in usuarios) {
        val salt = salts.getValue(u)
        mostra(u, "$salt ", sha(salt + s), tabela)
    }
}
```

```output
tabela: 8 hashes pré-calculados

-- sem salt --
ana 8d969eef6e… QUEBRADA: 123456
bruno b08b0a5c88… QUEBRADA: brasil
carla 8d969eef6e… QUEBRADA: 123456
diego 83eaeb0a78… ok

-- com salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 dbf0db7000… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
14 = "Ana e carla saem com o mesmo hash: quem olha a base já sabe que as duas usam a mesma senha."
42 = "O salt não deixa o SHA-256 lento: a tabela morre, o chute por usuário continua bilionário."
```

## incidente-code-review.txt

{{quiz:c1-incident-1}}

# Lento de propósito, mas não demais

- O login paga o custo uma vez, o atacante paga em cada palpite. Argon2id e scrypt também exigem memória, contra a GPU.
- Escolha: Argon2id com 19 MiB, t=2, p=1; bcrypt com custo 10 ou mais no legado; PBKDF2 com 600.000 iterações se exigirem FIPS.
- Mais lento não é sempre melhor: o custo sai de benchmark e o endpoint precisa de rate limit.

## ideia.md

```md
# Lento de propósito, mas não demais
Cofre com fechadura de tempo: o dono espera pouco, o ladrão espera a cada tentativa.
- O login paga de dezenas a poucas centenas de ms, uma vez; o atacante, a cada palpite. O endpoint se protege com **rate limit** (limite de tentativas).
- O custo é ajustável. No bcrypt, cada ponto dobra o tempo: custo 10 para 12 é 4x.
- **Memory-hard** (Argon2id, scrypt): cada palpite pede memória, e a **GPU** (Graphics Processing Unit, Unidade de Processamento Gráfico) tem pouca por núcleo. Vale também para o **ASIC** (Application-Specific Integrated Circuit, Circuito Integrado de Aplicação Específica).
- Mínimo da **OWASP** (Open Worldwide Application Security Project, Projeto Aberto Mundial de Segurança de Aplicações): Argon2id com 19 MiB, t=2 iterações, p=1 de paralelismo.
- Legado: bcrypt com custo 10 ou mais. Se exigem **FIPS** (Federal Information Processing Standards, Padrões Federais de Processamento de Informação): PBKDF2 com 600.000 iterações.
- O valor guardado leva algoritmo, parâmetros e salt: dá para subir o custo depois.
```

```panel
kind = "table"
title = "Uma RTX 4090 contra a lista rockyou (14,3 mi) de UM usuário"
caption = "Números do hashcat 6.2.6. Medido na página com o Spring num M4 Pro: bcrypt 10 ≈ 54 ms, 12 ≈ 240 ms, Argon2id 19 MiB ≈ 21 ms."
header = ["Algoritmo", "palpites/s", "tempo"]
rows = [
  ["MD5", "164 GH/s", "≈ 0,09 ms"],
  ["SHA-256", "22 GH/s", "≈ 0,7 ms"],
  ["PBKDF2 600k", "≈ 14,8 kH/s", "≈ 16 min"],
  ["bcrypt 12", "≈ 1,4 kH/s", "≈ 2,8 h"],
]
```

## Pbkdf2NaMao.java

```java
import javax.crypto.SecretKeyFactory;
import javax.crypto.spec.PBEKeySpec;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.Base64;

public class Pbkdf2NaMao {
    static final int ITER = 600_000; // OWASP
    static final SecureRandom RANDOM =
        new SecureRandom();

    // algoritmo, iterações, salt e hash juntos
    static String gerar(char[] senha) throws Exception {
        byte[] salt = new byte[16];
        RANDOM.nextBytes(salt);
        byte[] hash = pbkdf2(senha, salt, ITER);
        var b64 = Base64.getEncoder().withoutPadding();
        return "pbkdf2-sha256$" + ITER + "$"
            + b64.encodeToString(salt) + "$"
            + b64.encodeToString(hash);
    }

    static boolean conferir(char[] senha, String g)
            throws Exception {
        String[] p = g.split("\\$");
        int iter = Integer.parseInt(p[1]);
        var b64 = Base64.getDecoder();
        byte[] salt = b64.decode(p[2]);
        byte[] esperado = b64.decode(p[3]);
        byte[] calc = pbkdf2(senha, salt, iter);
        return MessageDigest.isEqual(esperado, calc);
    }

    static byte[] pbkdf2(char[] s, byte[] salt, int it)
            throws Exception {
        var spec = new PBEKeySpec(s, salt, it, 256);
        return SecretKeyFactory
            .getInstance("PBKDF2WithHmacSHA256")
            .generateSecret(spec).getEncoded();
    }

    public static void main(String[] args)
            throws Exception {
        char[] senha = "Pix#2026".toCharArray();
        String g1 = gerar(senha), g2 = gerar(senha);
        System.out.println(g1.substring(0, 21));
        System.out.println("mesma senha, valores iguais? "
            + g1.equals(g2));
        System.out.println("confere a certa? "
            + conferir(senha, g1));
        System.out.println("confere pix#2026? "
            + conferir("pix#2026".toCharArray(), g1));
    }
}
```

```output
pbkdf2-sha256$600000$
mesma senha, valores iguais? false
confere a certa? true
confere pix#2026? false
```

```notes
18 = "Dá para subir as iterações sem quebrar os hashes antigos."
31 = "Percorre todos os bytes sempre: o tempo não revela onde parou."
```

```python name=pbkdf2_na_mao.py
import hashlib
import hmac
import secrets
from base64 import b64decode, b64encode

ITER = 600_000  # OWASP


def derivar(senha: str, salt: bytes, n: int) -> bytes:
    return hashlib.pbkdf2_hmac(
        "sha256", senha.encode(), salt, n)


def b64(dados: bytes) -> str:
    return b64encode(dados).decode().rstrip("=")


def unb64(texto: str) -> bytes:
    return b64decode(texto + "=" * (-len(texto) % 4))


# algoritmo, iterações, salt e hash juntos
def gerar(senha: str) -> str:
    salt = secrets.token_bytes(16)
    h = derivar(senha, salt, ITER)
    return f"pbkdf2-sha256${ITER}${b64(salt)}${b64(h)}"


def conferir(senha: str, guardado: str) -> bool:
    _, n, salt, esperado = guardado.split("$")
    calculado = derivar(senha, unb64(salt), int(n))
    return hmac.compare_digest(unb64(esperado), calculado)


senha = "Pix#2026"
g1, g2 = gerar(senha), gerar(senha)
print(g1[:21])
print("mesma senha, valores iguais?", g1 == g2)
print("confere a certa?", conferir(senha, g1))
print("confere pix#2026?", conferir("pix#2026", g1))
```

```output
pbkdf2-sha256$600000$
mesma senha, valores iguais? False
confere a certa? True
confere pix#2026? False
```

```notes
30 = "Iterações vêm do valor guardado: o `ITER` pode subir."
32 = "O `compare_digest` não para no primeiro byte diferente."
```

```go name=pbkdf2_na_mao.go
package main

import (
	"crypto/pbkdf2"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/base64"
	"fmt"
	"strconv"
	"strings"
)

const iter = 600_000 // OWASP

// algoritmo, iterações, salt e hash juntos
func gerar(senha string) string {
	salt := make([]byte, 16)
	rand.Read(salt)
	hash := derive(senha, salt, iter)
	b64 := base64.RawStdEncoding
	return fmt.Sprintf("pbkdf2-sha256$%d$%s$%s", iter,
		b64.EncodeToString(salt), b64.EncodeToString(hash))
}

func conferir(senha, g string) bool {
	p := strings.Split(g, "$")
	n, _ := strconv.Atoi(p[1])
	b64 := base64.RawStdEncoding
	salt, _ := b64.DecodeString(p[2])
	esperado, _ := b64.DecodeString(p[3])
	calc := derive(senha, salt, n)
	return subtle.ConstantTimeCompare(esperado, calc) == 1
}

func derive(s string, salt []byte, n int) []byte {
	k, err := pbkdf2.Key(sha256.New, s, salt, n, 32)
	if err != nil {
		panic(err)
	}
	return k
}

func main() {
	senha := "Pix#2026"
	g1, g2 := gerar(senha), gerar(senha)
	fmt.Println(g1[:21])
	fmt.Println("mesma senha, valores iguais?", g1 == g2)
	fmt.Println("confere a certa?", conferir(senha, g1))
	fmt.Println("confere pix#2026?", conferir("pix#2026", g1))
}
```

```output
pbkdf2-sha256$600000$
mesma senha, valores iguais? false
confere a certa? true
confere pix#2026? false
```

```notes
22 = "Dá para subir as iterações sem quebrar os hashes antigos."
33 = "O tempo depende do tamanho, não de onde os bytes diferem."
```

```typescript name=pbkdf2-na-mao.ts
import {
  pbkdf2Sync, randomBytes, timingSafeEqual,
} from "node:crypto";

const iter = 600_000; // OWASP

const derivar = (s: string, salt: Buffer, n: number): Buffer =>
  pbkdf2Sync(s, salt, n, 32, "sha256");

// algoritmo, iterações, salt e hash juntos
function gerar(senha: string): string {
  const salt = randomBytes(16);
  const hash = derivar(senha, salt, iter);
  return ["pbkdf2-sha256", iter, salt.toString("base64"),
    hash.toString("base64")].join("$");
}

function conferir(senha: string, g: string): boolean {
  const [, n, salt, hash] = g.split("$");
  const esperado = Buffer.from(hash, "base64");
  const calc = derivar(senha,
    Buffer.from(salt, "base64"), Number(n));
  return timingSafeEqual(esperado, calc);
}

const senha = "Pix#2026";
const g1 = gerar(senha);
const g2 = gerar(senha);
console.log(g1.slice(0, 21));
console.log("mesma senha, valores iguais?", g1 === g2);
console.log("confere a certa?", conferir(senha, g1));
console.log("confere pix#2026?", conferir("pix#2026", g1));
```

```output
pbkdf2-sha256$600000$
mesma senha, valores iguais? false
confere a certa? true
confere pix#2026? false
```

```notes
14 = "Dá para subir as iterações sem quebrar os hashes antigos."
23 = "O tempo não revela onde os bytes diferem; tamanhos diferentes lançam erro."
```

```kotlin name=pbkdf2_na_mao.kt
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec
import kotlin.io.encoding.Base64

const val ITER = 600_000 // OWASP
val sorteio = SecureRandom()

// algoritmo, iterações, salt e hash juntos
fun gerar(senha: CharArray): String {
    val salt = ByteArray(16).also(sorteio::nextBytes)
    val hash = pbkdf2(senha, salt, ITER)
    return listOf(
        "pbkdf2-sha256", ITER,
        Base64.encode(salt), Base64.encode(hash),
    ).joinToString("$")
}

fun conferir(senha: CharArray, g: String): Boolean {
    val (_, iter, salt, esperado) = g.split('$')
    val calc = pbkdf2(
        senha, Base64.decode(salt), iter.toInt())
    return MessageDigest.isEqual(
        Base64.decode(esperado), calc)
}

fun pbkdf2(s: CharArray, salt: ByteArray, it: Int): ByteArray =
    SecretKeyFactory
        .getInstance("PBKDF2WithHmacSHA256")
        .generateSecret(PBEKeySpec(s, salt, it, 256))
        .encoded

fun main() {
    val senha = "Pix#2026".toCharArray()
    val g1 = gerar(senha)
    val g2 = gerar(senha)
    println(g1.take(21))
    println("mesma senha, valores iguais? ${g1 == g2}")
    println("confere a certa? ${conferir(senha, g1)}")
    println("confere pix#2026? " +
        conferir("pix#2026".toCharArray(), g1))
}
```

```output
pbkdf2-sha256$600000$
mesma senha, valores iguais? false
confere a certa? true
confere pix#2026? false
```

```notes
15 = "Dá para subir as iterações sem quebrar os hashes antigos."
24 = "Percorre todos os bytes sempre: o tempo não revela onde parou."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-login.log

{{quiz:c2-incident-1}}

# Trocar o hash sem saber a senha

- O DelegatingPasswordEncoder grava o id na frente e confere pelo prefixo: algoritmos diferentes convivem.
- Hash não vira outro hash. A senha só existe em claro no login certo, e ali o upgradeEncoding decide se refaz.
- Para o MD5 legado: embrulhar já, trocar no login, expirar quem não voltar.
- Entrevista em um fôlego: hash lento com salt, Argon2id e parâmetros, parâmetros guardados junto, tempo constante, rehash no login.

## ideia.md

```md
# Trocar o hash sem saber a senha
- Quem guarda a senha é um **PasswordEncoder**. O **DelegatingPasswordEncoder** grava o id na frente: `{argon2}`, `{bcrypt}`.
- Ele confere pelo prefixo: algoritmos diferentes convivem na mesma coluna.
- Eu monto o Argon2 com parâmetros explícitos. O `defaultsForSpringSecurity_v5_8()` tem 16 MiB, abaixo dos 19 da OWASP.
- Hash não vira outro hash: sem a senha em claro, não há o que refazer. Não existe script que rehasheia a base.
- **Só no login** a senha existe em claro. Ali o `upgradeEncoding` diz se o hash é mais fraco que o atual.
- MD5 legado: embrulhar já, `argon2(md5(senha))`. Trocar pelo hash direto no próximo login. Depois de um prazo, expirar quem não voltou.
```

```panel
kind = "flow"
title = "Login com rehash"
caption = "Quem não loga continua no hash antigo, que segue conferindo."
steps = [
  "matches",
  "upgradeEncoding(hash)?",
  "encode(senha digitada)",
  "UserDetailsPasswordService.updatePassword",
  "próximo login",
]
```

## Cofre.java

```java
import java.security.MessageDigest;
import java.util.HexFormat;
import javax.crypto.SecretKeyFactory;
import javax.crypto.spec.PBEKeySpec;

public class Cofre {
    static final int ATUAL = 600_000;
    // sal fixo só para a saída repetir; em produção
    // são 16 bytes de SecureRandom por usuário
    static final byte[] SAL = "sal-da-ana-2026!"
        .getBytes();
    static int iterGuardada = 310_000;
    static byte[] hashGuardado;

    static byte[] pbkdf2(String s, int iter)
            throws Exception {
        var spec = new PBEKeySpec(s.toCharArray(),
            SAL, iter, 256);
        return SecretKeyFactory
            .getInstance("PBKDF2WithHmacSHA256")
            .generateSecret(spec).getEncoded();
    }

    static String login(String senha)
            throws Exception {
        byte[] h = pbkdf2(senha, iterGuardada);
        // percorre tudo: não vaza onde parou
        if (!MessageDigest.isEqual(h, hashGuardado))
            return "recusada";
        if (iterGuardada < ATUAL) {
            // só aqui a senha existe em claro
            hashGuardado = pbkdf2(senha, ATUAL);
            iterGuardada = ATUAL;
            return "aceita, rehash para " + ATUAL;
        }
        return "aceita, hash já atual";
    }

    static String guardado() {
        return iterGuardada + "$" + HexFormat.of()
            .formatHex(hashGuardado, 0, 6) + "…";
    }

    public static void main(String[] a)
            throws Exception {
        hashGuardado = pbkdf2("Pix#2026", 310_000);
        System.out.println("antes:  " + guardado());
        for (String s : new String[] {
                "pix#2026", "Pix#2026", "Pix#2026"})
            System.out.println(s + " → " + login(s));
        System.out.println("depois: " + guardado());
    }
}
```

```output
antes:  310000$7119b5cc74f3…
pix#2026 → recusada
Pix#2026 → aceita, rehash para 600000
Pix#2026 → aceita, hash já atual
depois: 600000$fbf557c1c368…
```

```notes
30 = "Isto é o upgradeEncoding do Spring."
32 = "Só aqui a senha existe em claro."
```

```python name=cofre.py
import hashlib
import hmac

ATUAL = 600_000
# sal fixo só para a saída repetir; em produção
# são 16 bytes aleatórios (secrets) por usuário
SAL = b"sal-da-ana-2026!"


def derivar(senha: str, n: int) -> bytes:
    return hashlib.pbkdf2_hmac(
        "sha256", senha.encode(), SAL, n)


ana = {"iter": 310_000, "hash": derivar("Pix#2026", 310_000)}


def entrar(senha: str) -> str:
    h = derivar(senha, ana["iter"])
    # tempo constante: não vaza onde parou
    if not hmac.compare_digest(h, ana["hash"]):
        return "recusada"
    if ana["iter"] < ATUAL:
        # só aqui a senha existe em claro
        ana["hash"] = derivar(senha, ATUAL)
        ana["iter"] = ATUAL
        return f"aceita, rehash para {ATUAL}"
    return "aceita, hash já atual"


def guardado() -> str:
    return f"{ana['iter']}${ana['hash'][:6].hex()}…"


print("antes: ", guardado())
for tentativa in ["pix#2026", "Pix#2026", "Pix#2026"]:
    print(tentativa, "→", entrar(tentativa))
print("depois:", guardado())
```

```output
antes:  310000$7119b5cc74f3…
pix#2026 → recusada
Pix#2026 → aceita, rehash para 600000
Pix#2026 → aceita, hash já atual
depois: 600000$fbf557c1c368…
```

```notes
23 = "É o trabalho do upgradeEncoding do Spring, escrito à mão."
25 = "Só aqui a senha existe em claro."
```

```go name=cofre.go
package main

import (
	"crypto/pbkdf2"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"fmt"
)

const atual = 600_000

// sal fixo só para a saída repetir; em produção
// são 16 bytes de crypto/rand por usuário
var sal = []byte("sal-da-ana-2026!")

var (
	iterGuardada = 310_000
	hashGuardado []byte
)

func derive(s string, n int) []byte {
	k, err := pbkdf2.Key(sha256.New, s, sal, n, 32)
	if err != nil {
		panic(err)
	}
	return k
}

func login(senha string) string {
	h := derive(senha, iterGuardada)
	// percorre tudo: não vaza onde parou
	if subtle.ConstantTimeCompare(h, hashGuardado) != 1 {
		return "recusada"
	}
	if iterGuardada < atual {
		// só aqui a senha existe em claro
		hashGuardado = derive(senha, atual)
		iterGuardada = atual
		return fmt.Sprint("aceita, rehash para ", atual)
	}
	return "aceita, hash já atual"
}

func guardado() string {
	return fmt.Sprintf("%d$%s…", iterGuardada,
		hex.EncodeToString(hashGuardado[:6]))
}

func main() {
	hashGuardado = derive("Pix#2026", 310_000)
	fmt.Println("antes: ", guardado())
	for _, s := range []string{"pix#2026", "Pix#2026", "Pix#2026"} {
		fmt.Println(s, "→", login(s))
	}
	fmt.Println("depois:", guardado())
}
```

```output
antes:  310000$7119b5cc74f3…
pix#2026 → recusada
Pix#2026 → aceita, rehash para 600000
Pix#2026 → aceita, hash já atual
depois: 600000$fbf557c1c368…
```

```notes
36 = "É o papel do upgradeEncoding do Spring, escrito à mão."
38 = "Só aqui a senha existe em claro."
```

```typescript name=cofre.ts
import { pbkdf2Sync, timingSafeEqual } from "node:crypto";

const atual = 600_000;

// sal fixo só para a saída repetir; em produção
// são 16 bytes de randomBytes por usuário
const sal = Buffer.from("sal-da-ana-2026!");

const derivar = (s: string, n: number): Buffer =>
  pbkdf2Sync(s, sal, n, 32, "sha256");

let iterGuardada = 310_000;
let hashGuardado = derivar("Pix#2026", iterGuardada);

function login(senha: string): string {
  const h = derivar(senha, iterGuardada);
  // percorre tudo: não vaza onde parou
  if (!timingSafeEqual(h, hashGuardado))
    return "recusada";
  if (iterGuardada < atual) {
    // só aqui a senha existe em claro
    hashGuardado = derivar(senha, atual);
    iterGuardada = atual;
    return `aceita, rehash para ${atual}`;
  }
  return "aceita, hash já atual";
}

const guardado = (): string =>
  `${iterGuardada}$${hashGuardado.toString("hex", 0, 6)}…`;

console.log("antes: ", guardado());
for (const s of ["pix#2026", "Pix#2026", "Pix#2026"])
  console.log(s, "→", login(s));
console.log("depois:", guardado());
```

```output
antes:  310000$7119b5cc74f3…
pix#2026 → recusada
Pix#2026 → aceita, rehash para 600000
Pix#2026 → aceita, hash já atual
depois: 600000$fbf557c1c368…
```

```notes
20 = "É o papel do upgradeEncoding do Spring, escrito à mão."
21 = "Só aqui a senha existe em claro."
```

```kotlin name=cofre.kt
import java.security.MessageDigest
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec

const val ATUAL = 600_000

// sal fixo só para a saída repetir; em produção
// são 16 bytes de SecureRandom por usuário
val SAL = "sal-da-ana-2026!".toByteArray()

fun pbkdf2(s: String, iter: Int): ByteArray =
    SecretKeyFactory
        .getInstance("PBKDF2WithHmacSHA256")
        .generateSecret(
            PBEKeySpec(s.toCharArray(), SAL, iter, 256))
        .encoded

class Cofre(senha: String, private var iter: Int) {
    private var hash = pbkdf2(senha, iter)

    fun login(senha: String): String {
        val h = pbkdf2(senha, iter)
        // percorre tudo: não vaza onde parou
        if (!MessageDigest.isEqual(h, hash))
            return "recusada"
        if (iter < ATUAL) {
            // só aqui a senha existe em claro
            hash = pbkdf2(senha, ATUAL)
            iter = ATUAL
            return "aceita, rehash para $ATUAL"
        }
        return "aceita, hash já atual"
    }

    fun guardado() =
        "$iter$${hash.toHexString(0, 6)}…"
}

fun main() {
    val cofre = Cofre("Pix#2026", 310_000)
    println("antes:  ${cofre.guardado()}")
    for (s in listOf("pix#2026", "Pix#2026", "Pix#2026"))
        println("$s → ${cofre.login(s)}")
    println("depois: ${cofre.guardado()}")
}
```

```output
antes:  310000$7119b5cc74f3…
pix#2026 → recusada
Pix#2026 → aceita, rehash para 600000
Pix#2026 → aceita, hash já atual
depois: 600000$fbf557c1c368…
```

```notes
26 = "Isto é o `upgradeEncoding` do Spring."
28 = "Só aqui a senha existe em claro."
```

## SenhaConfig.java

```java
import org.springframework.security.crypto.argon2.*;
import org.springframework.security.crypto.bcrypt.*;
import org.springframework.security.crypto.password.*;
import java.util.Map;

public class SenhaConfig {
    public static void main(String[] args) {
        var bcrypt = new BCryptPasswordEncoder(12);
        var enc = new DelegatingPasswordEncoder(
            "argon2", Map.<String, PasswordEncoder>of(
                "argon2", new Argon2PasswordEncoder(
                    16, 32, 1, 19 * 1024, 2),
                "bcrypt", bcrypt));

        String novo = enc.encode("Pix#2026");
        System.out.println(novo.substring(0, 39));

        String velho = "{bcrypt}"
            + bcrypt.encode("Pix#2026");
        System.out.println("matches {bcrypt}: "
            + enc.matches("Pix#2026", velho));
        System.out.println("upgradeEncoding: "
            + enc.upgradeEncoding(velho));
    }
}
```

```output
{argon2}$argon2id$v=19$m=19456,t=2,p=1$
matches {bcrypt}: true
upgradeEncoding: true
```

```notes
11 = "Explícito: o defaultsForSpringSecurity_v5_8 dá 16 MiB."
13 = "É por ele que o hash velho segue conferindo."
```

```python name=senha_config.py
import hashlib
import hmac
import secrets


def pbkdf2(senha: str, salt: bytes, custo: int) -> bytes:
    return hashlib.pbkdf2_hmac(
        "sha256", senha.encode(), salt, custo)


def scrypt(senha: str, salt: bytes, custo: int) -> bytes:
    return hashlib.scrypt(
        senha.encode(), salt=salt, n=custo, r=8, p=1,
        maxmem=2**28, dklen=32)


# id: (função, custo em vigor hoje)
CODIFICADORES = {
    "pbkdf2-sha256": (pbkdf2, 310_000),
    "scrypt": (scrypt, 2**17),
}
ATUAL = "scrypt"


# {id}custo$salt$hash
def codificar(tipo: str, senha: str) -> str:
    derivar, custo = CODIFICADORES[tipo]
    salt = secrets.token_bytes(16)
    h = derivar(senha, salt, custo)
    return f"{{{tipo}}}{custo}${salt.hex()}${h.hex()}"


def separar(guardado: str) -> tuple[str, int, bytes, bytes]:
    tipo, resto = guardado.removeprefix("{").split("}", 1)
    custo, salt, h = resto.split("$")
    return tipo, int(custo), bytes.fromhex(salt), bytes.fromhex(h)


def confere(senha: str, guardado: str) -> bool:
    tipo, custo, salt, esperado = separar(guardado)
    derivar, _ = CODIFICADORES[tipo]
    return hmac.compare_digest(
        derivar(senha, salt, custo), esperado)


def desatualizado(guardado: str) -> bool:
    tipo, custo, _, _ = separar(guardado)
    return tipo != ATUAL or custo < CODIFICADORES[tipo][1]


novo = codificar(ATUAL, "Pix#2026")
print(novo[:len("{scrypt}131072$")])

velho = codificar("pbkdf2-sha256", "Pix#2026")
print("confere {pbkdf2-sha256}:", confere("Pix#2026", velho))
print("desatualizado:", desatualizado(velho))
```

```output
{scrypt}131072$
confere {pbkdf2-sha256}: True
desatualizado: True
```

```notes
11 = "O `hashlib` não tem Argon2id nem bcrypt (vêm do `PasswordHasher`, do `argon2-cffi`, e do pacote `bcrypt`). Tem o scrypt, que também cobra memória."
14 = "N=2^17 com r=8 pede 128 MiB; o limite padrão é 32 MiB e, sem este argumento, a chamada falha."
48 = "Algoritmo antigo ou custo menor: o hash velho ainda confere e é refeito no próximo login."
```

```go name=senha_config.go
package main

import (
	"crypto/pbkdf2"
	"crypto/rand"
	"crypto/sha256"
	"crypto/sha512"
	"crypto/subtle"
	"encoding/hex"
	"fmt"
	"hash"
	"strconv"
	"strings"
)

type encoder struct {
	hash func() hash.Hash
	iter int
}

var encoders = map[string]encoder{
	"pbkdf2-sha256": {sha256.New, 310_000},
	"pbkdf2-sha512": {sha512.New, 220_000},
}

const atual = "pbkdf2-sha512"

func derive(e encoder, senha string, salt []byte, n int) []byte {
	k, err := pbkdf2.Key(e.hash, senha, salt, n, 32)
	if err != nil {
		panic(err)
	}
	return k
}

// {id}iterações$salt$hash
func encode(id, senha string) string {
	e, salt := encoders[id], make([]byte, 16)
	rand.Read(salt)
	h := derive(e, senha, salt, e.iter)
	return fmt.Sprintf("{%s}%d$%x$%x", id, e.iter, salt, h)
}

func split(guardado string) (id string, p []string) {
	id, resto, _ := strings.Cut(strings.TrimPrefix(guardado, "{"), "}")
	return id, strings.Split(resto, "$")
}

func matches(senha, guardado string) bool {
	id, p := split(guardado)
	n, _ := strconv.Atoi(p[0])
	salt, _ := hex.DecodeString(p[1])
	esperado, _ := hex.DecodeString(p[2])
	calc := derive(encoders[id], senha, salt, n)
	return subtle.ConstantTimeCompare(esperado, calc) == 1
}

func upgradeEncoding(guardado string) bool {
	id, p := split(guardado)
	n, _ := strconv.Atoi(p[0])
	return id != atual || n < encoders[id].iter
}

func main() {
	novo := encode(atual, "Pix#2026")
	fmt.Println(novo[:len("{pbkdf2-sha512}220000$")])

	velho := encode("pbkdf2-sha256", "Pix#2026")
	fmt.Println("matches {pbkdf2-sha256}:",
		matches("Pix#2026", velho))
	fmt.Println("upgradeEncoding:", upgradeEncoding(velho))
}
```

```output
{pbkdf2-sha512}220000$
matches {pbkdf2-sha256}: true
upgradeEncoding: true
```

```notes
21 = "A biblioteca padrão do Go não tem Argon2id nem bcrypt (ficam em golang.org/x/crypto). O prefixo funciona igual com PBKDF2."
61 = "Algoritmo antigo ou menos iterações: o hash velho ainda confere e é refeito no próximo login."
```

```typescript name=senha-config.ts
import {
  argon2Sync, randomBytes, scryptSync, timingSafeEqual,
} from "node:crypto";

type Kdf = (senha: string, salt: Buffer) => Buffer;

const encoders: Record<string, { kdf: Kdf; params: string }> = {
  scrypt: {
    kdf: (s, salt) => scryptSync(s, salt, 32),
    params: "n=16384,r=8,p=1",
  },
  argon2: {
    kdf: (s, salt) => argon2Sync("argon2id", {
      message: s, nonce: salt, tagLength: 32,
      memory: 19456, passes: 2, parallelism: 1,
    }),
    params: "$argon2id$v=19$m=19456,t=2,p=1",
  },
};

const atual = "argon2";

// {id}parâmetros$salt$hash
function codificar(id: string, senha: string): string {
  const { kdf, params } = encoders[id];
  const salt = randomBytes(16);
  const hash = kdf(senha, salt);
  return `{${id}}${params}$${salt.toString("base64")}`
    + `$${hash.toString("base64")}`;
}

function confere(senha: string, guardado: string): boolean {
  const id = guardado.slice(1, guardado.indexOf("}"));
  const [salt, hash] = guardado.split("$").slice(-2);
  const calc = encoders[id].kdf(senha,
    Buffer.from(salt, "base64"));
  return timingSafeEqual(Buffer.from(hash, "base64"), calc);
}

const precisaRefazer = (guardado: string): boolean =>
  !guardado.startsWith(`{${atual}}${encoders[atual].params}$`);

const novo = codificar(atual, "Pix#2026");
console.log(novo.split("$").slice(0, 4).join("$") + "$");

const velho = codificar("scrypt", "Pix#2026");
console.log("confere {scrypt}:", confere("Pix#2026", velho));
console.log("precisa refazer:", precisaRefazer(velho));
```

```output
{argon2}$argon2id$v=19$m=19456,t=2,p=1$
confere {scrypt}: true
precisa refazer: true
```

```notes
12 = "O `node:crypto` do Node 26 traz Argon2id e scrypt, mas não bcrypt."
40 = "Algoritmo ou parâmetros antigos: o hash velho ainda confere e é refeito no próximo login."
```

```kotlin name=senha_config.kt
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec

data class Encoder(val algoritmo: String, val iter: Int)

val encoders = mapOf(
    "pbkdf2-sha256" to Encoder("PBKDF2WithHmacSHA256", 310_000),
    "pbkdf2-sha512" to Encoder("PBKDF2WithHmacSHA512", 220_000),
)

const val ATUAL = "pbkdf2-sha512"

fun derivar(
    e: Encoder, senha: String, salt: ByteArray, n: Int,
): ByteArray =
    SecretKeyFactory.getInstance(e.algoritmo)
        .generateSecret(
            PBEKeySpec(senha.toCharArray(), salt, n, 256))
        .encoded

// {id}iterações$salt$hash
fun encode(id: String, senha: String): String {
    val e = encoders.getValue(id)
    val salt = ByteArray(16).also(SecureRandom()::nextBytes)
    val h = derivar(e, senha, salt, e.iter)
    return "{$id}${e.iter}$" +
        "${salt.toHexString()}$${h.toHexString()}"
}

fun matches(senha: String, guardado: String): Boolean {
    val id = guardado.substringAfter('{').substringBefore('}')
    val (n, salt, esperado) =
        guardado.substringAfter('}').split('$')
    val calc = derivar(
        encoders.getValue(id), senha,
        salt.hexToByteArray(), n.toInt(),
    )
    return MessageDigest.isEqual(
        esperado.hexToByteArray(), calc)
}

fun upgradeEncoding(guardado: String): Boolean {
    val id = guardado.substringAfter('{').substringBefore('}')
    val n = guardado.substringAfter('}')
        .substringBefore('$').toInt()
    return id != ATUAL || n < encoders.getValue(id).iter
}

fun main() {
    val novo = encode(ATUAL, "Pix#2026")
    println(novo.take("{pbkdf2-sha512}220000$".length))

    val velho = encode("pbkdf2-sha256", "Pix#2026")
    println("matches {pbkdf2-sha256}: " +
        matches("Pix#2026", velho))
    println("upgradeEncoding: ${upgradeEncoding(velho)}")
}
```

```output
{pbkdf2-sha512}220000$
matches {pbkdf2-sha256}: true
upgradeEncoding: true
```

```notes
8 = "O JDK não traz Argon2id nem bcrypt (vêm de biblioteca, como a `spring-security-crypto`). O prefixo funciona igual com PBKDF2."
48 = "Algoritmo antigo ou menos iterações: o hash velho ainda confere e é refeito no próximo login."
```

```panel
kind = "list"
track = "java"
title = "O bean que grava o hash novo"
caption = "O DaoAuthenticationProvider chama este serviço depois do upgradeEncoding."
items = [
  "`@Bean UserDetailsPasswordService atualiza(Repo repo) {`",
  "`return (u, novo) -> { repo.atualizarHash(u.getUsername(), novo);`",
  "`return User.withUserDetails(u).password(novo).build(); }; }`",
]
```

## incidente-migracao.txt

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- O bcrypt lê só 72 bytes, e acento ocupa 2 bytes em UTF-8. O Spring novo lança exceção: valido em bytes ou migro para Argon2id.
- Pepper com bcrypt: HMAC e base64. Para trocar, versão do pepper junto do hash e rehash no login.
- Hash forte não para credential stuffing: rate limit, senha vazada, MFA.

## Bcrypt72.java

```java
import java.nio.charset.StandardCharsets;
import org.springframework.security.crypto.bcrypt.*;

public class Bcrypt72 {
    public static void main(String[] args) {
        String frase = "ação, paixão, coração, "
            + "emoção, açúcar, não, são, já, até é só";
        int bytes = frase.getBytes(
            StandardCharsets.UTF_8).length;
        System.out.println(frase.length()
            + " caracteres, " + bytes + " bytes");
        try {
            new BCryptPasswordEncoder().encode(frase);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
61 caracteres, 76 bytes
password cannot be more than 72 bytes
```

```notes
8 = "O limite é em bytes, em UTF (Unicode Transformation Format, Formato de Transformação Unicode) 8: \"ç\" ocupa 2."
14 = "Antes do CVE (Common Vulnerabilities and Exposures, Vulnerabilidades e Exposições Comuns) 2025-22228, o resto era ignorado em silêncio."
```

```python name=bcrypt72.py
LIMITE = 72  # bytes que o bcrypt lê


def conferir_tamanho(senha: str) -> None:
    if len(senha.encode("utf-8")) > LIMITE:
        raise ValueError(
            f"senha passa de {LIMITE} bytes: recusada")


frase = ("ação, paixão, coração, "
          "emoção, açúcar, não, são, já, até é só")
tamanho = len(frase.encode("utf-8"))
print(f"{len(frase)} caracteres, {tamanho} bytes")
try:
    conferir_tamanho(frase)
except ValueError as e:
    print(e)
```

```output
61 caracteres, 76 bytes
senha passa de 72 bytes: recusada
```

```notes
12 = "O limite é em bytes, em UTF-8 (Unicode Transformation Format): \"ç\" ocupa 2."
15 = "O pacote `bcrypt` lança `ValueError` sozinho desde o 5.0; antes, ignorava o resto em silêncio."
```

```go name=bcrypt72.go
package main

import (
	"fmt"
	"unicode/utf8"
)

const limite = 72 // bytes que o bcrypt lê

func conferirTamanho(senha string) error {
	if len(senha) > limite {
		return fmt.Errorf(
			"senha passa de %d bytes: recusada", limite)
	}
	return nil
}

func main() {
	frase := "ação, paixão, coração, " +
		"emoção, açúcar, não, são, já, até é só"
	fmt.Printf("%d caracteres, %d bytes\n",
		utf8.RuneCountInString(frase), len(frase))
	if err := conferirTamanho(frase); err != nil {
		fmt.Println(err)
	}
}
```

```output
61 caracteres, 76 bytes
senha passa de 72 bytes: recusada
```

```notes
11 = "O limite é em bytes, em UTF (Unicode Transformation Format, Formato de Transformação Unicode) 8. Em Go, `len` de uma string conta bytes: \"ç\" ocupa 2."
23 = "A conferência aqui é minha: a biblioteca padrão do Go não tem bcrypt, então confiro o tamanho antes de a senha chegar a qualquer hash."
```

```typescript name=bcrypt72.ts
const LIMITE = 72; // bytes que o bcrypt lê

function conferirTamanho(senha: string): void {
  if (Buffer.byteLength(senha, "utf8") > LIMITE) {
    throw new RangeError(
      `senha passa de ${LIMITE} bytes: recusada`);
  }
}

const frase = "ação, paixão, coração, "
  + "emoção, açúcar, não, são, já, até é só";
const tamanho = Buffer.byteLength(frase, "utf8");
console.log(`${frase.length} caracteres, ${tamanho} bytes`);
try {
  conferirTamanho(frase);
} catch (e) {
  console.log((e as Error).message);
}
```

```output
61 caracteres, 76 bytes
senha passa de 72 bytes: recusada
```

```notes
4 = "O limite é em bytes, em UTF (Unicode Transformation Format, Formato de Transformação Unicode) 8. `Buffer.byteLength` conta bytes, e \"ç\" ocupa 2; `length` conta unidades UTF-16."
15 = "A conferência aqui é minha: o `node:crypto` não tem bcrypt, então confiro o tamanho antes de a senha chegar a qualquer hash."
```

```kotlin name=bcrypt72.kt
const val LIMITE = 72 // bytes que o bcrypt lê

fun conferirTamanho(senha: String) =
    require(senha.encodeToByteArray().size <= LIMITE) {
        "senha passa de $LIMITE bytes: recusada"
    }

fun main() {
    val frase = "ação, paixão, coração, " +
        "emoção, açúcar, não, são, já, até é só"
    val bytes = frase.encodeToByteArray().size
    println("${frase.length} caracteres, $bytes bytes")
    try {
        conferirTamanho(frase)
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
61 caracteres, 76 bytes
senha passa de 72 bytes: recusada
```

```notes
4 = "O limite é em bytes, em UTF (Unicode Transformation Format, Formato de Transformação Unicode) 8: \"ç\" ocupa 2."
14 = "A conferência aqui é minha. O `BCryptPasswordEncoder` do Spring lança `IllegalArgumentException` acima de 72 bytes desde a 6.3.8 e a 6.4.4."
```

```panel
kind = "list"
title = "O que fazer"
items = [
  "Desde o Spring Security 6.3.8 e 6.4.4, o encode lança IllegalArgumentException acima de 72 bytes.",
  "Valido o tamanho em bytes, com mensagem clara, ou migro para Argon2id, que não tem esse limite.",
]
```

## pepper.md

```md
# Pepper: onde mora e como trocar
- Mora fora do banco: cofre ou KMS. Melhor: um **HSM** (Hardware Security Module, Módulo de Segurança de Hardware) que calcula o **HMAC** (Hash-based Message Authentication Code, Código de Autenticação de Mensagem Baseado em Hash) lá dentro.
- Com bcrypt: HMAC-SHA256(pepper, senha) e depois base64. Os bytes crus podem ter um zero que corta a senha; os 44 caracteres cabem nos 72.
- Para trocar: grave a versão do pepper ao lado de cada hash e rehasheie no login.
- Sem a versão gravada, a única saída é resetar todo mundo.
```

```notes
3 = "Concatenar e-mail + senha antes do bcrypt: e-mail longo come os 72 bytes e qualquer senha passa."
```

```panel
kind = "table"
title = "Salt x pepper"
header = ["", "Salt", "Pepper"]
rows = [
  ["Segredo?", "não", "sim"],
  ["Um por", "usuário", "sistema todo"],
  ["Onde fica", "na linha do hash", "cofre, KMS ou HSM"],
  ["Troca", "a cada rehash", "versão gravada + rehash no login"],
]
```

## incidente-stuffing.log

{{quiz:c4-incident-1}}
