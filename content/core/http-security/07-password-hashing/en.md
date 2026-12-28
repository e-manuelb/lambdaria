+++
title = "Password hashing"
npc = "Treasurer Otávio"
hello = [
  "Welcome to the Vault. Here I keep nobody's password.",
  "I keep only the mold. Whoever arrives, I mold again and check tooth by tooth.",
]
after = "Checked down to the last tooth, new mold in place of the old one, pepper locked away. The vault sleeps easy."

[techniques.constant-time-compare]
name = "Constant-time compare"
desc = "A constant-time comparison walks every byte and does not leak where it stopped (in Java, MessageDigest.isEqual)."

[techniques.rehash-on-login]
name = "Rehash on login"
desc = "A weak or old hash is redone at the next correct login, the only moment the password exists in the clear."

[techniques.pepper-in-vault]
name = "Pepper in the vault"
desc = "The pepper, secret and the same for everyone, lives in a vault or KMS, never in the database that can leak."
+++

# A hash doesn't come back, a salt is no secret

- Encoding only changes the format, encryption comes back with the key, a hash doesn't. Passwords are hashed because the key leaks with the database.
- The attacker doesn't invert the hash, they guess: compute the hash of each guess and compare.
- Salt: random, one per user, in the same row, not a secret. Pepper: secret, single, outside the database.

## ideia.md

```md
# A hash doesn't come back, a salt is no secret
A password goes into the meat grinder: it becomes something else and can't be taken apart.
- **Encoding** (base64) only changes the format. **Encrypting** with **AES** (Advanced Encryption Standard) comes back with the key. A **hash** doesn't come back.
- An encrypted password vanishes along with the key, which tends to leak with the database. So a password is a hash.
- The attacker doesn't invert the hash, they **guess**: compute the hash of each guess and compare.
- Even for **SHA** (Secure Hash Algorithm) 256 and **MD5** (Message-Digest Algorithm 5), which is broken.
- **Salt**: random, one per user, in the hash's row. It kills the precomputed table and hides who repeats a password.
- **Pepper**: the opposite. Secret, the same for everyone, outside the database, in the vault or in the **KMS** (Key Management Service). It only helps if the database leaks and it doesn't.
```

```notes
5 = "Preimage and collision are not about guessing: a password has little entropy."
7 = "It stays in the same database row; 16 bytes of SecureRandom."
```

```panel
kind = "table"
title = "Three things people confuse"
header = ["Operation", "Comes back?", "With what", "Good for passwords?"]
rows = [
  ["base64", "yes", "nothing, anyone decodes it", "no"],
  ["AES", "yes", "the key", "no: the key leaks with the database"],
  ["hash", "no", "only by guessing", "yes, if it is slow"],
]
```

## SaltVsTable.java

```java
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.*;

public class SaltVsTable {
    static String sha(String s) throws Exception {
        var d = MessageDigest.getInstance("SHA-256")
            .digest(s.getBytes(StandardCharsets.UTF_8));
        return HexFormat.of().formatHex(d);
    }

    static void show(String u, String extra, String h,
            Map<String, String> table) {
        String found = table.get(h);
        System.out.println(u + " " + extra
            + h.substring(0, 10) + "… "
            + (found != null
                ? "CRACKED: " + found : "ok"));
    }

    public static void main(String[] args)
            throws Exception {
        // the attacker computes ahead, only once
        var common = List.of("123456", "123456789",
            "secret", "qwerty", "password", "111111",
            "brazil", "abc123");
        Map<String, String> table = new HashMap<>();
        for (String s : common) table.put(sha(s), s);
        System.out.println("table: " + table.size()
            + " precomputed hashes");

        var users =
            new LinkedHashMap<String, String>();
        users.put("ana", "123456");
        users.put("bruno", "brazil");
        users.put("carla", "123456");
        users.put("diego", "T3rra-Vermelha!42");

        System.out.println("\n-- without salt --");
        for (var u : users.entrySet())
            show(u.getKey(), "",
                sha(u.getValue()), table);

        System.out.println("\n-- with salt --");
        // fixed so it repeats; in production: SecureRandom
        var salts = Map.of("ana", "9f2c71e0",
            "bruno", "4ab8d311", "carla", "e07d5c92",
            "diego", "13c6f0a4");
        for (var u : users.entrySet()) {
            String salt = salts.get(u.getKey());
            show(u.getKey(), salt + " ",
                sha(salt + u.getValue()), table);
        }
    }
}
```

```output
table: 8 precomputed hashes

-- without salt --
ana 8d969eef6e… CRACKED: 123456
bruno 5c8f52ca28… CRACKED: brazil
carla 8d969eef6e… CRACKED: 123456
diego 83eaeb0a78… ok

-- with salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 7d00ccfab4… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
41 = "Ana and Carla get the same hash: anyone reading the table knows they share a password."
52 = "Salt doesn't slow SHA-256: the table dies, but guessing per user is still in the billions."
```

```python name=salt_vs_table.py
from hashlib import sha256


def sha(s: str) -> str:
    return sha256(s.encode("utf-8")).hexdigest()


def show(user: str, extra: str, h: str, table: dict):
    found = table.get(h)
    result = f"CRACKED: {found}" if found else "ok"
    print(f"{user} {extra}{h[:10]}… {result}")


# the attacker computes ahead, only once
common = ["123456", "123456789", "secret", "qwerty",
          "password", "111111", "brazil", "abc123"]
table = {sha(s): s for s in common}
print(f"table: {len(table)} precomputed hashes")

users = {"ana": "123456", "bruno": "brazil",
         "carla": "123456", "diego": "T3rra-Vermelha!42"}

print("\n-- without salt --")
for user, password in users.items():
    show(user, "", sha(password), table)

print("\n-- with salt --")
# fixed so it repeats; in production: secrets
salts = {"ana": "9f2c71e0", "bruno": "4ab8d311",
         "carla": "e07d5c92", "diego": "13c6f0a4"}
for user, password in users.items():
    salt = salts[user]
    show(user, f"{salt} ", sha(salt + password), table)
```

```output
table: 8 precomputed hashes

-- without salt --
ana 8d969eef6e… CRACKED: 123456
bruno 5c8f52ca28… CRACKED: brazil
carla 8d969eef6e… CRACKED: 123456
diego 83eaeb0a78… ok

-- with salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 7d00ccfab4… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
25 = "Ana and Carla get the same hash: anyone reading the table knows they share a password."
33 = "Salt doesn't slow SHA-256: the table dies, but guessing per user is still in the billions."
```

```go name=salt_vs_table.go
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

func show(u, extra, h string, table map[string]string) {
	res := "ok"
	if found, ok := table[h]; ok {
		res = "CRACKED: " + found
	}
	fmt.Println(u + " " + extra + h[:10] + "… " + res)
}

func main() {
	// the attacker computes ahead, only once
	common := []string{"123456", "123456789",
		"secret", "qwerty", "password", "111111",
		"brazil", "abc123"}
	table := map[string]string{}
	for _, s := range common {
		table[sha(s)] = s
	}
	fmt.Println("table:", len(table), "precomputed hashes")

	users := []struct{ name, password string }{
		{"ana", "123456"},
		{"bruno", "brazil"},
		{"carla", "123456"},
		{"diego", "T3rra-Vermelha!42"},
	}

	fmt.Println("\n-- without salt --")
	for _, u := range users {
		show(u.name, "", sha(u.password), table)
	}

	fmt.Println("\n-- with salt --")
	// fixed so it repeats; in production: crypto/rand
	salts := map[string]string{"ana": "9f2c71e0",
		"bruno": "4ab8d311", "carla": "e07d5c92",
		"diego": "13c6f0a4"}
	for _, u := range users {
		salt := salts[u.name]
		show(u.name, salt+" ",
			sha(salt+u.password), table)
	}
}
```

```output
table: 8 precomputed hashes

-- without salt --
ana 8d969eef6e… CRACKED: 123456
bruno 5c8f52ca28… CRACKED: brazil
carla 8d969eef6e… CRACKED: 123456
diego 83eaeb0a78… ok

-- with salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 7d00ccfab4… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
42 = "Ana and Carla get the same hash: anyone reading the table knows they share a password."
53 = "Salt doesn't slow SHA-256: the table dies, but guessing per user is still in the billions."
```

```typescript name=salt-vs-table.ts
import { createHash } from "node:crypto";

const sha = (s: string): string =>
  createHash("sha256").update(s).digest("hex");

function show(u: string, extra: string, h: string,
    table: Map<string, string>): void {
  const found = table.get(h);
  const res = found ? `CRACKED: ${found}` : "ok";
  console.log(`${u} ${extra}${h.slice(0, 10)}… ${res}`);
}

// the attacker computes ahead, only once
const common = ["123456", "123456789", "secret", "qwerty",
  "password", "111111", "brazil", "abc123"];
const table = new Map(common.map((s) => [sha(s), s]));
console.log("table:", table.size, "precomputed hashes");

const users = [
  { name: "ana", password: "123456" },
  { name: "bruno", password: "brazil" },
  { name: "carla", password: "123456" },
  { name: "diego", password: "T3rra-Vermelha!42" },
];

console.log("\n-- without salt --");
for (const u of users)
  show(u.name, "", sha(u.password), table);

console.log("\n-- with salt --");
// fixed so it repeats; in production: randomBytes
const salts: Record<string, string> = {
  ana: "9f2c71e0", bruno: "4ab8d311",
  carla: "e07d5c92", diego: "13c6f0a4",
};
for (const u of users) {
  const salt = salts[u.name];
  show(u.name, `${salt} `, sha(salt + u.password), table);
}
```

```output
table: 8 precomputed hashes

-- without salt --
ana 8d969eef6e… CRACKED: 123456
bruno 5c8f52ca28… CRACKED: brazil
carla 8d969eef6e… CRACKED: 123456
diego 83eaeb0a78… ok

-- with salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 7d00ccfab4… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
28 = "Ana and carla get the same hash: whoever reads the database already knows both use the same password."
38 = "Salt doesn't make SHA-256 slow: the table dies, the per-user guess stays in the billions."
```

```kotlin name=salt_vs_table.kt
import java.security.MessageDigest

fun sha(s: String): String =
    MessageDigest.getInstance("SHA-256")
        .digest(s.toByteArray())
        .toHexString()

fun show(
    u: String, extra: String, h: String,
    table: Map<String, String>,
) {
    val found = table[h]
        ?.let { "CRACKED: $it" } ?: "ok"
    println("$u $extra${h.take(10)}… $found")
}

fun main() {
    // the attacker computes ahead, only once
    val common = listOf(
        "123456", "123456789", "secret", "qwerty",
        "password", "111111", "brazil", "abc123",
    )
    val table = common.associateBy(::sha)
    println("table: ${table.size} precomputed hashes")

    val users = mapOf(
        "ana" to "123456", "bruno" to "brazil",
        "carla" to "123456", "diego" to "T3rra-Vermelha!42",
    )

    println("\n-- without salt --")
    for ((u, s) in users) show(u, "", sha(s), table)

    println("\n-- with salt --")
    // fixed so it repeats; in production: SecureRandom
    val salts = mapOf(
        "ana" to "9f2c71e0", "bruno" to "4ab8d311",
        "carla" to "e07d5c92", "diego" to "13c6f0a4",
    )
    for ((u, s) in users) {
        val salt = salts.getValue(u)
        show(u, "$salt ", sha(salt + s), table)
    }
}
```

```output
table: 8 precomputed hashes

-- without salt --
ana 8d969eef6e… CRACKED: 123456
bruno 5c8f52ca28… CRACKED: brazil
carla 8d969eef6e… CRACKED: 123456
diego 83eaeb0a78… ok

-- with salt --
ana 9f2c71e0 487694df81… ok
bruno 4ab8d311 7d00ccfab4… ok
carla e07d5c92 df72ed6118… ok
diego 13c6f0a4 f59b09b53c… ok
```

```notes
14 = "Ana and Carla get the same hash: anyone reading the table knows they share a password."
42 = "Salt doesn't slow SHA-256: the table dies, but guessing per user is still in the billions."
```

## incidente-code-review.txt

{{quiz:c1-incident-1}}

# Slow on purpose, but not too slow

- The login pays the cost once, the attacker pays it on every guess. Argon2id and scrypt also demand memory, against the GPU.
- Choice: Argon2id with 19 MiB, t=2, p=1; bcrypt with cost 10 or more for legacy; PBKDF2 with 600,000 iterations if FIPS is required.
- Slower is not always better: the cost comes from a benchmark and the endpoint needs rate limiting.

## ideia.md

```md
# Slow on purpose, but not too slow
A vault with a time lock: the owner waits a little, the thief waits on every attempt.
- The login pays from tens to a few hundred ms, once; the attacker pays it on every guess. The endpoint protects itself with **rate limit** (a cap on attempts).
- The cost is adjustable. In bcrypt, each point doubles the time: cost 10 to 12 is 4x.
- **Memory-hard** (Argon2id, scrypt): each guess needs memory, and a **GPU** (Graphics Processing Unit) has little per core. It holds for the **ASIC** (Application-Specific Integrated Circuit) too.
- Minimum from **OWASP** (Open Worldwide Application Security Project): Argon2id with 19 MiB, t=2 iterations, p=1 parallelism.
- Legacy: bcrypt with cost 10 or more. If they require **FIPS** (Federal Information Processing Standards): PBKDF2 with 600,000 iterations.
- The stored value carries algorithm, parameters and salt: the cost can be raised later.
```

```panel
kind = "table"
title = "An RTX 4090 against the rockyou list (14.3 M) for ONE user"
caption = "hashcat 6.2.6 numbers. Measured on the page with Spring on an M4 Pro: bcrypt 10 ≈ 54 ms, 12 ≈ 240 ms, Argon2id 19 MiB ≈ 21 ms."
header = ["Algorithm", "guesses/s", "time"]
rows = [
  ["MD5", "164 GH/s", "≈ 0.09 ms"],
  ["SHA-256", "22 GH/s", "≈ 0.7 ms"],
  ["PBKDF2 600k", "≈ 14.8 kH/s", "≈ 16 min"],
  ["bcrypt 12", "≈ 1.4 kH/s", "≈ 2.8 h"],
]
```

## Pbkdf2ByHand.java

```java
import javax.crypto.SecretKeyFactory;
import javax.crypto.spec.PBEKeySpec;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.Base64;

public class Pbkdf2ByHand {
    static final int ITER = 600_000; // OWASP
    static final SecureRandom RANDOM =
        new SecureRandom();

    // algorithm, iterations, salt and hash together
    static String generate(char[] password) throws Exception {
        byte[] salt = new byte[16];
        RANDOM.nextBytes(salt);
        byte[] hash = pbkdf2(password, salt, ITER);
        var b64 = Base64.getEncoder().withoutPadding();
        return "pbkdf2-sha256$" + ITER + "$"
            + b64.encodeToString(salt) + "$"
            + b64.encodeToString(hash);
    }

    static boolean verify(char[] password, String g)
            throws Exception {
        String[] p = g.split("\\$");
        int iter = Integer.parseInt(p[1]);
        var b64 = Base64.getDecoder();
        byte[] salt = b64.decode(p[2]);
        byte[] expected = b64.decode(p[3]);
        byte[] computed = pbkdf2(password, salt, iter);
        return MessageDigest.isEqual(expected, computed);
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
        char[] password = "Pix#2026".toCharArray(); // Pix: Brazil's instant payment system
        String g1 = generate(password), g2 = generate(password);
        System.out.println(g1.substring(0, 21));
        System.out.println("same password, equal values? "
            + g1.equals(g2));
        System.out.println("matches the right one? "
            + verify(password, g1));
        System.out.println("matches pix#2026? "
            + verify("pix#2026".toCharArray(), g1));
    }
}
```

```output
pbkdf2-sha256$600000$
same password, equal values? false
matches the right one? true
matches pix#2026? false
```

```notes
18 = "You can raise the iterations without breaking the old hashes."
31 = "It always walks every byte: the time doesn't reveal where it stopped."
```

```python name=pbkdf2_by_hand.py
import hashlib
import hmac
import secrets
from base64 import b64decode, b64encode

ITER = 600_000  # OWASP


def derive(password: str, salt: bytes, n: int) -> bytes:
    return hashlib.pbkdf2_hmac(
        "sha256", password.encode(), salt, n)


def b64(data: bytes) -> str:
    return b64encode(data).decode().rstrip("=")


def unb64(text: str) -> bytes:
    return b64decode(text + "=" * (-len(text) % 4))


# algorithm, iterations, salt and hash together
def generate(password: str) -> str:
    salt = secrets.token_bytes(16)
    h = derive(password, salt, ITER)
    return f"pbkdf2-sha256${ITER}${b64(salt)}${b64(h)}"


def check(password: str, stored: str) -> bool:
    _, n, salt, expected = stored.split("$")
    computed = derive(password, unb64(salt), int(n))
    return hmac.compare_digest(unb64(expected), computed)


password = "Pix#2026"  # Pix: Brazil's instant payment system
g1, g2 = generate(password), generate(password)
print(g1[:21])
print("same password, equal values?", g1 == g2)
print("matches the right one?", check(password, g1))
print("matches pix#2026?", check("pix#2026", g1))
```

```output
pbkdf2-sha256$600000$
same password, equal values? False
matches the right one? True
matches pix#2026? False
```

```notes
30 = "The iterations come from the stored value: you can raise `ITER` without breaking the old hashes."
32 = "`compare_digest` doesn't stop at the first different byte."
```

```go name=pbkdf2_by_hand.go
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

// algorithm, iterations, salt and hash together
func generate(password string) string {
	salt := make([]byte, 16)
	rand.Read(salt)
	hash := derive(password, salt, iter)
	b64 := base64.RawStdEncoding
	return fmt.Sprintf("pbkdf2-sha256$%d$%s$%s", iter,
		b64.EncodeToString(salt), b64.EncodeToString(hash))
}

func verify(password, g string) bool {
	p := strings.Split(g, "$")
	n, _ := strconv.Atoi(p[1])
	b64 := base64.RawStdEncoding
	salt, _ := b64.DecodeString(p[2])
	expected, _ := b64.DecodeString(p[3])
	calc := derive(password, salt, n)
	return subtle.ConstantTimeCompare(expected, calc) == 1
}

func derive(s string, salt []byte, n int) []byte {
	k, err := pbkdf2.Key(sha256.New, s, salt, n, 32)
	if err != nil {
		panic(err)
	}
	return k
}

func main() {
	password := "Pix#2026" // Pix: Brazil's instant payment system
	g1, g2 := generate(password), generate(password)
	fmt.Println(g1[:21])
	fmt.Println("same password, equal values?", g1 == g2)
	fmt.Println("matches the right one?", verify(password, g1))
	fmt.Println("matches pix#2026?", verify("pix#2026", g1))
}
```

```output
pbkdf2-sha256$600000$
same password, equal values? false
matches the right one? true
matches pix#2026? false
```

```notes
22 = "You can raise the iterations without breaking the old hashes."
33 = "The time depends on the length, not on where the bytes differ."
```

```typescript name=pbkdf2-by-hand.ts
import {
  pbkdf2Sync, randomBytes, timingSafeEqual,
} from "node:crypto";

const iter = 600_000; // OWASP

const derive = (s: string, salt: Buffer, n: number): Buffer =>
  pbkdf2Sync(s, salt, n, 32, "sha256");

// algorithm, iterations, salt and hash together
function generate(password: string): string {
  const salt = randomBytes(16);
  const hash = derive(password, salt, iter);
  return ["pbkdf2-sha256", iter, salt.toString("base64"),
    hash.toString("base64")].join("$");
}

function verify(password: string, g: string): boolean {
  const [, n, salt, hash] = g.split("$");
  const expected = Buffer.from(hash, "base64");
  const calc = derive(password,
    Buffer.from(salt, "base64"), Number(n));
  return timingSafeEqual(expected, calc);
}

const password = "Pix#2026"; // Pix: Brazil's instant payment system
const g1 = generate(password);
const g2 = generate(password);
console.log(g1.slice(0, 21));
console.log("same password, equal values?", g1 === g2);
console.log("matches the right one?", verify(password, g1));
console.log("matches pix#2026?", verify("pix#2026", g1));
```

```output
pbkdf2-sha256$600000$
same password, equal values? false
matches the right one? true
matches pix#2026? false
```

```notes
14 = "You can raise the iterations without breaking the old hashes."
23 = "The time doesn't reveal where the bytes differ; different lengths throw."
```

```kotlin name=pbkdf2_by_hand.kt
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec
import kotlin.io.encoding.Base64

const val ITER = 600_000 // OWASP
val random = SecureRandom()

// algorithm, iterations, salt and hash together
fun generate(password: CharArray): String {
    val salt = ByteArray(16).also(random::nextBytes)
    val hash = pbkdf2(password, salt, ITER)
    return listOf(
        "pbkdf2-sha256", ITER,
        Base64.encode(salt), Base64.encode(hash),
    ).joinToString("$")
}

fun verify(password: CharArray, g: String): Boolean {
    val (_, iter, salt, expected) = g.split('$')
    val computed = pbkdf2(
        password, Base64.decode(salt), iter.toInt())
    return MessageDigest.isEqual(
        Base64.decode(expected), computed)
}

fun pbkdf2(s: CharArray, salt: ByteArray, it: Int): ByteArray =
    SecretKeyFactory
        .getInstance("PBKDF2WithHmacSHA256")
        .generateSecret(PBEKeySpec(s, salt, it, 256))
        .encoded

fun main() {
    val password = "Pix#2026".toCharArray()
    val g1 = generate(password)
    val g2 = generate(password)
    println(g1.take(21))
    println("same password, equal values? ${g1 == g2}")
    println("matches the right one? ${verify(password, g1)}")
    println("matches pix#2026? " +
        verify("pix#2026".toCharArray(), g1))
}
```

```output
pbkdf2-sha256$600000$
same password, equal values? false
matches the right one? true
matches pix#2026? false
```

```notes
15 = "You can raise the iterations without breaking the old hashes."
24 = "It always walks every byte: the time doesn't reveal where it stopped."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-login.log

{{quiz:c2-incident-1}}

# Changing the hash without knowing the password

- DelegatingPasswordEncoder writes the id in front and checks by the prefix: different algorithms live side by side.
- A hash doesn't turn into another hash. The password only exists in the clear at a correct login, and there upgradeEncoding decides whether to redo it.
- For legacy MD5: wrap now, swap at login, expire whoever doesn't come back.
- Interview in one breath: slow hash with salt, Argon2id and its parameters, parameters stored alongside, constant time, rehash on login.

## ideia.md

```md
# Changing the hash without knowing the password
- What stores the password is a **PasswordEncoder**. The **DelegatingPasswordEncoder** writes the id in front: `{argon2}`, `{bcrypt}`.
- It checks by the prefix: different algorithms live side by side in the same column.
- I build the Argon2 with explicit parameters. `defaultsForSpringSecurity_v5_8()` has 16 MiB, below OWASP's 19.
- A hash doesn't turn into another hash: without the password in the clear, there is nothing to redo. There is no script that rehashes the database.
- **Only at login** does the password exist in the clear. There, `upgradeEncoding` says whether the hash is weaker than the current one.
- Legacy MD5: wrap now, `argon2(md5(password))`. Swap for the direct hash at the next login. After a deadline, expire whoever didn't come back.
```

```panel
kind = "flow"
title = "Login with rehash"
caption = "Whoever doesn't log in stays on the old hash, which keeps checking."
steps = [
  "matches",
  "upgradeEncoding(hash)?",
  "encode(typed password)",
  "UserDetailsPasswordService.updatePassword",
  "next login",
]
```

## Vault.java

```java
import java.security.MessageDigest;
import java.util.HexFormat;
import javax.crypto.SecretKeyFactory;
import javax.crypto.spec.PBEKeySpec;

public class Vault {
    static final int CURRENT = 600_000;
    // fixed salt only so the output repeats; in production
    // it is 16 bytes of SecureRandom per user
    static final byte[] SALT = "salt-of-ana-2026"
        .getBytes();
    static int storedIter = 310_000;
    static byte[] storedHash;

    static byte[] pbkdf2(String s, int iter)
            throws Exception {
        var spec = new PBEKeySpec(s.toCharArray(),
            SALT, iter, 256);
        return SecretKeyFactory
            .getInstance("PBKDF2WithHmacSHA256")
            .generateSecret(spec).getEncoded();
    }

    static String login(String password)
            throws Exception {
        byte[] h = pbkdf2(password, storedIter);
        // walks everything: doesn't leak where it stopped
        if (!MessageDigest.isEqual(h, storedHash))
            return "rejected";
        if (storedIter < CURRENT) {
            // only here does the password exist in the clear
            storedHash = pbkdf2(password, CURRENT);
            storedIter = CURRENT;
            return "accepted, rehash to " + CURRENT;
        }
        return "accepted, hash already current";
    }

    static String stored() {
        return storedIter + "$" + HexFormat.of()
            .formatHex(storedHash, 0, 6) + "…";
    }

    public static void main(String[] a)
            throws Exception {
        storedHash = pbkdf2("Pix#2026", 310_000);
        System.out.println("before: " + stored());
        for (String s : new String[] {
                "pix#2026", "Pix#2026", "Pix#2026"})
            System.out.println(s + " → " + login(s));
        System.out.println("after:  " + stored());
    }
}
```

```output
before: 310000$91bcef1b3a8d…
pix#2026 → rejected
Pix#2026 → accepted, rehash to 600000
Pix#2026 → accepted, hash already current
after:  600000$94998fc73e91…
```

```notes
30 = "This is Spring's upgradeEncoding."
32 = "Only here does the password exist in the clear."
```

```python name=vault.py
import hashlib
import hmac

CURRENT = 600_000
# fixed salt only so the output repeats; in production
# it is 16 random bytes (secrets) per user
SALT = b"salt-of-ana-2026"


def derive(password: str, n: int) -> bytes:
    return hashlib.pbkdf2_hmac(
        "sha256", password.encode(), SALT, n)


ana = {"iter": 310_000, "hash": derive("Pix#2026", 310_000)}


def login(password: str) -> str:
    h = derive(password, ana["iter"])
    # constant time: doesn't leak where it stopped
    if not hmac.compare_digest(h, ana["hash"]):
        return "rejected"
    if ana["iter"] < CURRENT:
        # only here does the password exist in the clear
        ana["hash"] = derive(password, CURRENT)
        ana["iter"] = CURRENT
        return f"accepted, rehash to {CURRENT}"
    return "accepted, hash already current"


def stored() -> str:
    return f"{ana['iter']}${ana['hash'][:6].hex()}…"


print("before:", stored())
for attempt in ["pix#2026", "Pix#2026", "Pix#2026"]:
    print(attempt, "→", login(attempt))
print("after: ", stored())
```

```output
before: 310000$91bcef1b3a8d…
pix#2026 → rejected
Pix#2026 → accepted, rehash to 600000
Pix#2026 → accepted, hash already current
after:  600000$94998fc73e91…
```

```notes
23 = "This is the job of Spring's upgradeEncoding, written by hand."
25 = "Only here does the password exist in the clear."
```

```go name=vault.go
package main

import (
	"crypto/pbkdf2"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"fmt"
)

const current = 600_000

// fixed salt only so the output repeats; in production
// it is 16 bytes of crypto/rand per user
var salt = []byte("salt-of-ana-2026")

var (
	storedIter = 310_000
	storedHash []byte
)

func derive(s string, n int) []byte {
	k, err := pbkdf2.Key(sha256.New, s, salt, n, 32)
	if err != nil {
		panic(err)
	}
	return k
}

func login(password string) string {
	h := derive(password, storedIter)
	// walks everything: doesn't leak where it stopped
	if subtle.ConstantTimeCompare(h, storedHash) != 1 {
		return "rejected"
	}
	if storedIter < current {
		// only here does the password exist in the clear
		storedHash = derive(password, current)
		storedIter = current
		return fmt.Sprint("accepted, rehash to ", current)
	}
	return "accepted, hash already current"
}

func stored() string {
	return fmt.Sprintf("%d$%s…", storedIter,
		hex.EncodeToString(storedHash[:6]))
}

func main() {
	storedHash = derive("Pix#2026", 310_000)
	fmt.Println("before:", stored())
	for _, s := range []string{"pix#2026", "Pix#2026", "Pix#2026"} {
		fmt.Println(s, "→", login(s))
	}
	fmt.Println("after: ", stored())
}
```

```output
before: 310000$91bcef1b3a8d…
pix#2026 → rejected
Pix#2026 → accepted, rehash to 600000
Pix#2026 → accepted, hash already current
after:  600000$94998fc73e91…
```

```notes
36 = "This is the job of Spring's upgradeEncoding, written by hand."
38 = "Only here does the password exist in the clear."
```

```typescript name=vault.ts
import { pbkdf2Sync, timingSafeEqual } from "node:crypto";

const current = 600_000;

// fixed salt only so the output repeats; in production
// it is 16 bytes of randomBytes per user
const salt = Buffer.from("salt-of-ana-2026");

const derive = (s: string, n: number): Buffer =>
  pbkdf2Sync(s, salt, n, 32, "sha256");

let storedIter = 310_000;
let storedHash = derive("Pix#2026", storedIter);

function login(password: string): string {
  const h = derive(password, storedIter);
  // walks everything: doesn't leak where it stopped
  if (!timingSafeEqual(h, storedHash))
    return "rejected";
  if (storedIter < current) {
    // only here does the password exist in the clear
    storedHash = derive(password, current);
    storedIter = current;
    return `accepted, rehash to ${current}`;
  }
  return "accepted, hash already current";
}

const stored = (): string =>
  `${storedIter}$${storedHash.toString("hex", 0, 6)}…`;

console.log("before:", stored());
for (const s of ["pix#2026", "Pix#2026", "Pix#2026"])
  console.log(s, "→", login(s));
console.log("after: ", stored());
```

```output
before: 310000$91bcef1b3a8d…
pix#2026 → rejected
Pix#2026 → accepted, rehash to 600000
Pix#2026 → accepted, hash already current
after:  600000$94998fc73e91…
```

```notes
20 = "This is the role of Spring's upgradeEncoding, written by hand."
21 = "Only here does the password exist in the clear."
```

```kotlin name=vault.kt
import java.security.MessageDigest
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec

const val CURRENT = 600_000

// fixed salt only so the output repeats; in production
// it is 16 bytes of SecureRandom per user
val SALT = "salt-of-ana-2026".toByteArray()

fun pbkdf2(s: String, iter: Int): ByteArray =
    SecretKeyFactory
        .getInstance("PBKDF2WithHmacSHA256")
        .generateSecret(
            PBEKeySpec(s.toCharArray(), SALT, iter, 256))
        .encoded

class Vault(password: String, private var iter: Int) {
    private var hash = pbkdf2(password, iter)

    fun login(password: String): String {
        val h = pbkdf2(password, iter)
        // walks everything: doesn't leak where it stopped
        if (!MessageDigest.isEqual(h, hash))
            return "rejected"
        if (iter < CURRENT) {
            // only here does the password exist in the clear
            hash = pbkdf2(password, CURRENT)
            iter = CURRENT
            return "accepted, rehash to $CURRENT"
        }
        return "accepted, hash already current"
    }

    fun stored() =
        "$iter$${hash.toHexString(0, 6)}…"
}

fun main() {
    val vault = Vault("Pix#2026", 310_000)
    println("before: ${vault.stored()}")
    for (s in listOf("pix#2026", "Pix#2026", "Pix#2026"))
        println("$s → ${vault.login(s)}")
    println("after:  ${vault.stored()}")
}
```

```output
before: 310000$91bcef1b3a8d…
pix#2026 → rejected
Pix#2026 → accepted, rehash to 600000
Pix#2026 → accepted, hash already current
after:  600000$94998fc73e91…
```

```notes
26 = "This is Spring's `upgradeEncoding`."
28 = "Only here does the password exist in the clear."
```

## PasswordConfig.java

```java
import org.springframework.security.crypto.argon2.*;
import org.springframework.security.crypto.bcrypt.*;
import org.springframework.security.crypto.password.*;
import java.util.Map;

public class PasswordConfig {
    public static void main(String[] args) {
        var bcrypt = new BCryptPasswordEncoder(12);
        var enc = new DelegatingPasswordEncoder(
            "argon2", Map.<String, PasswordEncoder>of(
                "argon2", new Argon2PasswordEncoder(
                    16, 32, 1, 19 * 1024, 2),
                "bcrypt", bcrypt));

        String fresh = enc.encode("Pix#2026");
        System.out.println(fresh.substring(0, 39));

        String old = "{bcrypt}"
            + bcrypt.encode("Pix#2026");
        System.out.println("matches {bcrypt}: "
            + enc.matches("Pix#2026", old));
        System.out.println("upgradeEncoding: "
            + enc.upgradeEncoding(old));
    }
}
```

```output
{argon2}$argon2id$v=19$m=19456,t=2,p=1$
matches {bcrypt}: true
upgradeEncoding: true
```

```notes
11 = "Explicit: defaultsForSpringSecurity_v5_8 gives 16 MiB."
13 = "That is why the old hash keeps checking."
```

```python name=password_config.py
import hashlib
import hmac
import secrets


def pbkdf2(password: str, salt: bytes, cost: int) -> bytes:
    return hashlib.pbkdf2_hmac(
        "sha256", password.encode(), salt, cost)


def scrypt(password: str, salt: bytes, cost: int) -> bytes:
    return hashlib.scrypt(
        password.encode(), salt=salt, n=cost, r=8, p=1,
        maxmem=2**28, dklen=32)


# id: (function, cost in force today)
ENCODERS = {
    "pbkdf2-sha256": (pbkdf2, 310_000),
    "scrypt": (scrypt, 2**17),
}
CURRENT = "scrypt"


# {id}cost$salt$hash
def encode(kind: str, password: str) -> str:
    derive, cost = ENCODERS[kind]
    salt = secrets.token_bytes(16)
    h = derive(password, salt, cost)
    return f"{{{kind}}}{cost}${salt.hex()}${h.hex()}"


def split(stored: str) -> tuple[str, int, bytes, bytes]:
    kind, rest = stored.removeprefix("{").split("}", 1)
    cost, salt, h = rest.split("$")
    return kind, int(cost), bytes.fromhex(salt), bytes.fromhex(h)


def matches(password: str, stored: str) -> bool:
    kind, cost, salt, expected = split(stored)
    derive, _ = ENCODERS[kind]
    return hmac.compare_digest(
        derive(password, salt, cost), expected)


def outdated(stored: str) -> bool:
    kind, cost, _, _ = split(stored)
    return kind != CURRENT or cost < ENCODERS[kind][1]


fresh = encode(CURRENT, "Pix#2026")
print(fresh[:len("{scrypt}131072$")])

old = encode("pbkdf2-sha256", "Pix#2026")
print("matches {pbkdf2-sha256}:", matches("Pix#2026", old))
print("outdated:", outdated(old))
```

```output
{scrypt}131072$
matches {pbkdf2-sha256}: True
outdated: True
```

```notes
11 = "`hashlib` has no Argon2id or bcrypt (those come from `argon2-cffi`'s `PasswordHasher` and the `bcrypt` package). It does have scrypt, which also costs memory."
14 = "N=2^17 with r=8 takes 128 MiB; the default limit is 32 MiB, and without this argument the call fails."
48 = "Old algorithm or lower cost: the old hash still checks and is redone at the next login."
```

```go name=password_config.go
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

const current = "pbkdf2-sha512"

func derive(e encoder, password string, salt []byte, n int) []byte {
	k, err := pbkdf2.Key(e.hash, password, salt, n, 32)
	if err != nil {
		panic(err)
	}
	return k
}

// {id}iterations$salt$hash
func encode(id, password string) string {
	e, salt := encoders[id], make([]byte, 16)
	rand.Read(salt)
	h := derive(e, password, salt, e.iter)
	return fmt.Sprintf("{%s}%d$%x$%x", id, e.iter, salt, h)
}

func split(stored string) (id string, p []string) {
	id, rest, _ := strings.Cut(strings.TrimPrefix(stored, "{"), "}")
	return id, strings.Split(rest, "$")
}

func matches(password, stored string) bool {
	id, p := split(stored)
	n, _ := strconv.Atoi(p[0])
	salt, _ := hex.DecodeString(p[1])
	expected, _ := hex.DecodeString(p[2])
	calc := derive(encoders[id], password, salt, n)
	return subtle.ConstantTimeCompare(expected, calc) == 1
}

func upgradeEncoding(stored string) bool {
	id, p := split(stored)
	n, _ := strconv.Atoi(p[0])
	return id != current || n < encoders[id].iter
}

func main() {
	fresh := encode(current, "Pix#2026")
	fmt.Println(fresh[:len("{pbkdf2-sha512}220000$")])

	old := encode("pbkdf2-sha256", "Pix#2026")
	fmt.Println("matches {pbkdf2-sha256}:",
		matches("Pix#2026", old))
	fmt.Println("upgradeEncoding:", upgradeEncoding(old))
}
```

```output
{pbkdf2-sha512}220000$
matches {pbkdf2-sha256}: true
upgradeEncoding: true
```

```notes
21 = "Go's standard library has no Argon2id or bcrypt (they live in golang.org/x/crypto). The prefix works the same with PBKDF2."
61 = "Old algorithm or fewer iterations: the old hash still checks and is redone at the next login."
```

```typescript name=password-config.ts
import {
  argon2Sync, randomBytes, scryptSync, timingSafeEqual,
} from "node:crypto";

type Kdf = (password: string, salt: Buffer) => Buffer;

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

const current = "argon2";

// {id}params$salt$hash
function encode(id: string, password: string): string {
  const { kdf, params } = encoders[id];
  const salt = randomBytes(16);
  const hash = kdf(password, salt);
  return `{${id}}${params}$${salt.toString("base64")}`
    + `$${hash.toString("base64")}`;
}

function matches(password: string, stored: string): boolean {
  const id = stored.slice(1, stored.indexOf("}"));
  const [salt, hash] = stored.split("$").slice(-2);
  const computed = encoders[id].kdf(password,
    Buffer.from(salt, "base64"));
  return timingSafeEqual(Buffer.from(hash, "base64"), computed);
}

const needsRehash = (stored: string): boolean =>
  !stored.startsWith(`{${current}}${encoders[current].params}$`);

const fresh = encode(current, "Pix#2026");
console.log(fresh.split("$").slice(0, 4).join("$") + "$");

const old = encode("scrypt", "Pix#2026");
console.log("matches {scrypt}:", matches("Pix#2026", old));
console.log("needs rehash:", needsRehash(old));
```

```output
{argon2}$argon2id$v=19$m=19456,t=2,p=1$
matches {scrypt}: true
needs rehash: true
```

```notes
12 = "Node 26's `node:crypto` ships Argon2id and scrypt, but no bcrypt."
40 = "Old algorithm or parameters: the old hash still matches and is redone at the next login."
```

```kotlin name=password_config.kt
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.PBEKeySpec

data class Encoder(val algorithm: String, val iter: Int)

val encoders = mapOf(
    "pbkdf2-sha256" to Encoder("PBKDF2WithHmacSHA256", 310_000),
    "pbkdf2-sha512" to Encoder("PBKDF2WithHmacSHA512", 220_000),
)

const val CURRENT = "pbkdf2-sha512"

fun derive(
    e: Encoder, password: String, salt: ByteArray, n: Int,
): ByteArray =
    SecretKeyFactory.getInstance(e.algorithm)
        .generateSecret(
            PBEKeySpec(password.toCharArray(), salt, n, 256))
        .encoded

// {id}iterations$salt$hash
fun encode(id: String, password: String): String {
    val e = encoders.getValue(id)
    val salt = ByteArray(16).also(SecureRandom()::nextBytes)
    val h = derive(e, password, salt, e.iter)
    return "{$id}${e.iter}$" +
        "${salt.toHexString()}$${h.toHexString()}"
}

fun matches(password: String, stored: String): Boolean {
    val id = stored.substringAfter('{').substringBefore('}')
    val (n, salt, expected) =
        stored.substringAfter('}').split('$')
    val computed = derive(
        encoders.getValue(id), password,
        salt.hexToByteArray(), n.toInt(),
    )
    return MessageDigest.isEqual(
        expected.hexToByteArray(), computed)
}

fun upgradeEncoding(stored: String): Boolean {
    val id = stored.substringAfter('{').substringBefore('}')
    val n = stored.substringAfter('}')
        .substringBefore('$').toInt()
    return id != CURRENT || n < encoders.getValue(id).iter
}

fun main() {
    val fresh = encode(CURRENT, "Pix#2026")
    println(fresh.take("{pbkdf2-sha512}220000$".length))

    val old = encode("pbkdf2-sha256", "Pix#2026")
    println("matches {pbkdf2-sha256}: " +
        matches("Pix#2026", old))
    println("upgradeEncoding: ${upgradeEncoding(old)}")
}
```

```output
{pbkdf2-sha512}220000$
matches {pbkdf2-sha256}: true
upgradeEncoding: true
```

```notes
8 = "The JDK ships neither Argon2id nor bcrypt (they come from a library such as `spring-security-crypto`). The prefix works the same with PBKDF2."
48 = "Old algorithm or fewer iterations: the old hash still checks and is redone at the next login."
```

```panel
kind = "list"
track = "java"
title = "The bean that writes the new hash"
caption = "DaoAuthenticationProvider calls this service after upgradeEncoding."
items = [
  "`@Bean UserDetailsPasswordService update(Repo repo) {`",
  "`return (u, fresh) -> { repo.updateHash(u.getUsername(), fresh);`",
  "`return User.withUserDetails(u).password(fresh).build(); }; }`",
]
```

## incidente-migracao.txt

{{quiz:c3-incident-1}}

# Going deeper: what the interviewer digs into

- bcrypt reads only 72 bytes, and an accent takes 2 bytes in UTF-8. New Spring throws an exception: I validate in bytes or migrate to Argon2id.
- Pepper with bcrypt: HMAC and base64. To rotate it, the pepper version next to the hash and rehash on login.
- A strong hash doesn't stop credential stuffing: rate limit, leaked passwords, MFA.

## Bcrypt72.java

```java
import java.nio.charset.StandardCharsets;
import org.springframework.security.crypto.bcrypt.*;

public class Bcrypt72 {
    public static void main(String[] args) {
        String phrase = "ação, paixão, coração, "
            + "emoção, açúcar, não, são, já, até é só";
        int bytes = phrase.getBytes(
            StandardCharsets.UTF_8).length;
        System.out.println(phrase.length()
            + " characters, " + bytes + " bytes");
        try {
            new BCryptPasswordEncoder().encode(phrase);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
```

```output
61 characters, 76 bytes
password cannot be more than 72 bytes
```

```notes
8 = "The limit is in bytes, in UTF-8 (Unicode Transformation Format): \"ç\" takes 2."
14 = "Before CVE (Common Vulnerabilities and Exposures) 2025-22228, the rest was silently ignored."
```

```python name=bcrypt72.py
LIMIT = 72  # bytes bcrypt reads


def check_size(password: str) -> None:
    if len(password.encode("utf-8")) > LIMIT:
        raise ValueError(
            f"password is over {LIMIT} bytes: rejected")


phrase = ("ação, paixão, coração, "
          "emoção, açúcar, não, são, já, até é só")
size = len(phrase.encode("utf-8"))
print(f"{len(phrase)} characters, {size} bytes")
try:
    check_size(phrase)
except ValueError as e:
    print(e)
```

```output
61 characters, 76 bytes
password is over 72 bytes: rejected
```

```notes
12 = "The limit is in bytes, in UTF-8 (Unicode Transformation Format): \"ç\" takes 2."
15 = "The `bcrypt` package raises `ValueError` by itself since 5.0; before that it silently ignored the rest."
```

```go name=bcrypt72.go
package main

import (
	"fmt"
	"unicode/utf8"
)

const limit = 72 // bytes bcrypt reads

func checkSize(password string) error {
	if len(password) > limit {
		return fmt.Errorf(
			"password is over %d bytes: rejected", limit)
	}
	return nil
}

func main() {
	phrase := "ação, paixão, coração, " +
		"emoção, açúcar, não, são, já, até é só"
	fmt.Printf("%d characters, %d bytes\n",
		utf8.RuneCountInString(phrase), len(phrase))
	if err := checkSize(phrase); err != nil {
		fmt.Println(err)
	}
}
```

```output
61 characters, 76 bytes
password is over 72 bytes: rejected
```

```notes
11 = "The limit is in bytes, in UTF-8 (Unicode Transformation Format). In Go, `len` of a string counts bytes: \"ç\" takes 2."
23 = "This check is my own: the Go standard library has no bcrypt, so I check the size before the password reaches any hash."
```

```typescript name=bcrypt72.ts
const LIMIT = 72; // bytes bcrypt reads

function checkSize(password: string): void {
  if (Buffer.byteLength(password, "utf8") > LIMIT) {
    throw new RangeError(
      `password is over ${LIMIT} bytes: rejected`);
  }
}

const phrase = "ação, paixão, coração, "
  + "emoção, açúcar, não, são, já, até é só";
const bytes = Buffer.byteLength(phrase, "utf8");
console.log(`${phrase.length} characters, ${bytes} bytes`);
try {
  checkSize(phrase);
} catch (e) {
  console.log((e as Error).message);
}
```

```output
61 characters, 76 bytes
password is over 72 bytes: rejected
```

```notes
4 = "The limit is in bytes, in UTF-8 (Unicode Transformation Format). `Buffer.byteLength` counts bytes, and \"ç\" takes 2; `length` counts UTF-16 units."
15 = "This check is my own: `node:crypto` has no bcrypt, so I check the size before the password reaches any hash."
```

```kotlin name=bcrypt72.kt
const val LIMIT = 72 // bytes bcrypt reads

fun checkSize(password: String) =
    require(password.encodeToByteArray().size <= LIMIT) {
        "password is over $LIMIT bytes: rejected"
    }

fun main() {
    val phrase = "ação, paixão, coração, " +
        "emoção, açúcar, não, são, já, até é só"
    val bytes = phrase.encodeToByteArray().size
    println("${phrase.length} characters, $bytes bytes")
    try {
        checkSize(phrase)
    } catch (e: IllegalArgumentException) {
        println(e.message)
    }
}
```

```output
61 characters, 76 bytes
password is over 72 bytes: rejected
```

```notes
4 = "The limit is in bytes, in UTF-8 (Unicode Transformation Format): \"ç\" takes 2."
14 = "This check is my own. Spring's `BCryptPasswordEncoder` throws `IllegalArgumentException` above 72 bytes since 6.3.8 and 6.4.4."
```

```panel
kind = "list"
title = "What to do"
items = [
  "Since Spring Security 6.3.8 and 6.4.4, encode throws IllegalArgumentException above 72 bytes.",
  "I validate the size in bytes, with a clear message, or migrate to Argon2id, which has no such limit.",
]
```

## pepper.md

```md
# Pepper: where it lives and how to rotate it
- It lives outside the database: vault or KMS. Better: an **HSM** (Hardware Security Module) that computes the **HMAC** (Hash-based Message Authentication Code) inside.
- With bcrypt: HMAC-SHA256(pepper, password) and then base64. Raw bytes can contain a zero that cuts the password short; the 44 characters fit in the 72.
- To rotate: store the pepper version next to each hash and rehash at login.
- Without the stored version, the only way out is to reset everyone.
```

```notes
3 = "Concatenating email + password before bcrypt: a long email eats the 72 bytes and any password passes."
```

```panel
kind = "table"
title = "Salt vs pepper"
header = ["", "Salt", "Pepper"]
rows = [
  ["Secret?", "no", "yes"],
  ["One per", "user", "whole system"],
  ["Where it lives", "in the hash's row", "vault, KMS or HSM"],
  ["Rotation", "at every rehash", "stored version + rehash at login"],
]
```

## incidente-stuffing.log

{{quiz:c4-incident-1}}
