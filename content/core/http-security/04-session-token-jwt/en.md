+++
title = "Session, token and JWT"
npc = "Sealer Teobaldo"
hello = [
  "Royal Sealer, at your service. Show me your safe-conduct.",
  "Anyone can read what's written on it. Forge my seal? No one.",
]
after = "A good seal can't be canceled. That's why mine is valid only until the change of the guard."

[techniques.fixed-algorithm]
name = "Fixed algorithm on the server"
desc = "The verifier uses the algorithm from its configuration, never the header's alg: none and algorithm swaps die there."

[techniques.short-access-token]
name = "Short access, revocable refresh"
desc = "The user's access JWT expires in 5 to 15 minutes, and the refresh token stays on the server: block the account, revoke the refresh and the session drops."

[techniques.shared-session]
name = "Session in a common place"
desc = "With several replicas, the session goes to a store they all read (Spring Session with Redis), not into one replica's memory."
+++

# Where the proof of login lives

- After login, either the server keeps the state and gives me an id (session), or it gives me a signed token that carries the state (JWT).
- An in-memory session breaks with replicas: each heap only knows the logins born in it. The fix is Spring Session with Redis.
- The question that decides: where does the state live, and how much does revoking cost.

## ideia.md

```md
# Where the proof of login lives
- **Basic** sends user and password on every **HTTP** (Hypertext Transfer Protocol) request. Base64 hides nothing.
- **Session**: a random id in the cookie. The state stays on the server.
- **Opaque token**: a random bearer that the server looks up.
- **JWT** (JSON Web Token): the state goes inside the token, signed.
**Where does the state live, and how much does revoking cost?**
```

```notes
2 = "Basic survives between internal systems, always over **HTTPS** (HTTP Secure), in an **API** (Application Programming Interface)."
3 = "Authentication is who you are. Authorization is what you can do."
```

```panel
kind = "table"
title = "The four schemes"
header = ["Scheme", "Where the state lives", "Revoking"]
rows = [
  ["Basic", "nowhere: the password goes every time", "change the password"],
  ["Session", "on the server (memory, Redis)", "instantly: delete the record"],
  ["Opaque token", "on the server, looked up on every use", "instantly: delete the record"],
  ["JWT", "inside the token", "only at `exp`, with no extra state"],
]
```

## SessionOnThreeInstances.java

```java
import java.util.*;

public class SessionOnThreeInstances {
    record Inst(String name, Map<String, String> mem) {}

    interface Strategy {
        String login(Inst i, String user);
        Optional<String> whoIs(Inst i, String cred);
        void logout(Inst i, String cred);
    }

    // in memory: only the login's replica knows it
    static class InMemory implements Strategy {
        public String login(Inst i, String u) {
            i.mem().put("JSESSIONID=s1", u);
            return "JSESSIONID=s1";
        }
        public Optional<String> whoIs(Inst i, String c) {
            return Optional.ofNullable(i.mem().get(c));
        }
        public void logout(Inst i, String c) {
            i.mem().remove(c);
        }
    }

    // what Spring Session with Redis does
    static class Shared implements Strategy {
        final Map<String, String> redis = new HashMap<>();
        public String login(Inst i, String u) {
            redis.put("SESSION=r1", u);
            return "SESSION=r1";
        }
        public Optional<String> whoIs(Inst i, String c) {
            return Optional.ofNullable(redis.get(c));
        }
        public void logout(Inst i, String c) {
            redis.remove(c);
        }
    }

    // token: nobody stores anything, everyone has the key
    static class SignedToken implements Strategy {
        static String seal(String u) {
            return Integer.toHexString(
                (u + "key").hashCode());
        }
        public String login(Inst i, String u) {
            return u + "." + seal(u);
        }
        public Optional<String> whoIs(Inst i, String c) {
            String[] p = c.split("\\.");
            return p[1].equals(seal(p[0]))
                ? Optional.of(p[0]) : Optional.empty();
        }
        public void logout(Inst i, String c) { }
    }

    static void run(String title, Strategy s) {
        var pool = List.of(
            new Inst("A", new HashMap<>()),
            new Inst("B", new HashMap<>()),
            new Inst("C", new HashMap<>()));
        String order = "ABCBA"; // the load balancer
        System.out.println("== " + title);
        String c = s.login(pool.get(0), "ana");
        System.out.println("login  A  " + c);
        for (int k = 1; k < 5; k++) {
            var i = pool.get(order.charAt(k) - 'A');
            if (k == 3) {
                s.logout(i, c);
                System.out.println("logout " + i.name());
                continue;
            }
            String r = s.whoIs(i, c)
                .map(u -> "200 " + u).orElse("401");
            System.out.println("GET    "
                + i.name() + "  " + r);
        }
    }

    public static void main(String[] args) {
        run("memory", new InMemory());
        run("Redis", new Shared());
        run("token", new SignedToken());
    }
}
```

```output
== memory
login  A  JSESSIONID=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.abc1e40b
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
4 = "It's Tomcat's default HttpSession: it lives in the replica's heap. Restart the replica and the session vanishes with it."
45 = "hashCode in place of a signature just to keep it short; ch. 2 signs for real."
55 = "Nothing to delete: ch. 3 solves that."
```

```python name=session_instances.py
from dataclasses import dataclass, field
from hashlib import sha256


@dataclass
class Inst:
    name: str
    mem: dict[str, str] = field(default_factory=dict)


# in memory: only the login's replica knows it
class InMemory:
    def login(self, i: Inst, u: str) -> str:
        i.mem["session=s1"] = u
        return "session=s1"

    def who_is(self, i: Inst, c: str) -> str | None:
        return i.mem.get(c)

    def logout(self, i: Inst, c: str) -> None:
        i.mem.pop(c, None)


# one store for all replicas, like Redis
class Shared:
    def __init__(self) -> None:
        self.redis: dict[str, str] = {}

    def login(self, i: Inst, u: str) -> str:
        self.redis["session=r1"] = u
        return "session=r1"

    def who_is(self, i: Inst, c: str) -> str | None:
        return self.redis.get(c)

    def logout(self, i: Inst, c: str) -> None:
        self.redis.pop(c, None)


# token: nobody stores anything, all have the key
class SignedToken:
    def seal(self, u: str) -> str:
        data = (u + "key").encode()
        return sha256(data).hexdigest()[:8]

    def login(self, i: Inst, u: str) -> str:
        return f"{u}.{self.seal(u)}"

    def who_is(self, i: Inst, c: str) -> str | None:
        u, _, s = c.partition(".")
        return u if s == self.seal(u) else None

    def logout(self, i: Inst, c: str) -> None:
        pass


def run(title: str, s) -> None:
    pool = {n: Inst(n) for n in "ABC"}
    order = "ABCBA"  # the load balancer
    print("==", title)
    c = s.login(pool["A"], "ana")
    print("login  A ", c)
    for k in range(1, 5):
        i = pool[order[k]]
        if k == 3:
            s.logout(i, c)
            print("logout", i.name)
            continue
        u = s.who_is(i, c)
        r = f"200 {u}" if u else "401"
        print("GET   ", i.name, "", r)


run("memory", InMemory())
run("Redis", Shared())
run("token", SignedToken())
```

```output
== memory
login  A  session=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  session=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.1fda8e3e
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
14 = "A dict in this process is the usual start: it lives in the replica's memory. Restart the replica and the session vanishes with it."
44 = "A truncated SHA-256 in place of a signature just to fit; ch. 2 signs for real. hash() of a str would change with each process."
54 = "Nothing to delete: ch. 3 solves that."
```

```go name=session_instances.go
package main

import (
	"fmt"
	"hash/fnv"
	"strings"
)

type Inst struct {
	name string
	mem  map[string]string
}

type Strategy interface {
	login(i Inst, user string) string
	whoIs(i Inst, cred string) (string, bool)
	logout(i Inst, cred string)
}

// in memory: only the login's replica knows it
type InMemory struct{}

func (InMemory) login(i Inst, u string) string {
	i.mem["SESSION=s1"] = u
	return "SESSION=s1"
}
func (InMemory) whoIs(i Inst, c string) (string, bool) {
	u, ok := i.mem[c]
	return u, ok
}
func (InMemory) logout(i Inst, c string) {
	delete(i.mem, c)
}

// one store for all replicas, like Redis
type Shared struct{ redis map[string]string }

func (s Shared) login(i Inst, u string) string {
	s.redis["SESSION=r1"] = u
	return "SESSION=r1"
}
func (s Shared) whoIs(i Inst, c string) (string, bool) {
	u, ok := s.redis[c]
	return u, ok
}
func (s Shared) logout(i Inst, c string) {
	delete(s.redis, c)
}

// token: nobody stores anything, everyone has the key
type SignedToken struct{}

func seal(u string) string {
	h := fnv.New32a()
	h.Write([]byte(u + "key"))
	return fmt.Sprintf("%x", h.Sum32())
}
func (SignedToken) login(i Inst, u string) string {
	return u + "." + seal(u)
}
func (SignedToken) whoIs(i Inst, c string) (string, bool) {
	u, s, _ := strings.Cut(c, ".")
	return u, s == seal(u)
}
func (SignedToken) logout(Inst, string) {}

func run(title string, s Strategy) {
	pool := []Inst{
		{"A", map[string]string{}},
		{"B", map[string]string{}},
		{"C", map[string]string{}},
	}
	order := "ABCBA" // the load balancer
	fmt.Println("==", title)
	c := s.login(pool[0], "ana")
	fmt.Println("login  A ", c)
	for k := 1; k < 5; k++ {
		i := pool[order[k]-'A']
		if k == 3 {
			s.logout(i, c)
			fmt.Println("logout", i.name)
			continue
		}
		r := "401"
		if u, ok := s.whoIs(i, c); ok {
			r = "200 " + u
		}
		fmt.Println("GET   ", i.name, "", r)
	}
}

func main() {
	run("memory", InMemory{})
	run("Redis", Shared{map[string]string{}})
	run("token", SignedToken{})
}
```

```output
== memory
login  A  SESSION=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.5c52352c
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
21 = "A map in this process is the usual start: it lives in the replica's memory. Restart the replica and the session vanishes with it."
54 = "An FNV hash in place of a signature just to keep it short; ch. 2 signs for real."
65 = "Nothing to delete: ch. 3 solves that."
```

```typescript name=session-on-three-instances.ts
import { createHmac, timingSafeEqual }
  from "node:crypto";

type Inst = { name: string; mem: Map<string, string> };
type Strategy = {
  login(i: Inst, user: string): string;
  whoIs(i: Inst, cred: string): string | undefined;
  logout(i: Inst, cred: string): void;
};

// in memory: only the login replica knows it
const inMemory: Strategy = {
  login(i, user) {
    i.mem.set("sid=s1", user);
    return "sid=s1";
  },
  whoIs: (i, cred) => i.mem.get(cred),
  logout: (i, cred) => void i.mem.delete(cred),
};

// what a session store in Redis does
const redis = new Map<string, string>();
const shared: Strategy = {
  login(_i, user) {
    redis.set("sid=r1", user);
    return "sid=r1";
  },
  whoIs: (_i, cred) => redis.get(cred),
  logout: (_i, cred) => void redis.delete(cred),
};

// token: nobody stores it, everyone has the key
const sign = (user: string) =>
  createHmac("sha256", "key")
    .update(user).digest("base64url");
const signedToken: Strategy = {
  login: (_i, user) => `${user}.${sign(user)}`,
  whoIs(_i, cred) {
    const [user = "", mac = ""] = cred.split(".");
    const got = Buffer.from(mac);
    const want = Buffer.from(sign(user));
    return got.length === want.length
      && timingSafeEqual(got, want) ? user : undefined;
  },
  logout() {},
};

function run(title: string, s: Strategy): void {
  const pool = ["A", "B", "C"].map((name): Inst =>
    ({ name, mem: new Map() }));
  const order = [0, 1, 2, 1, 0]; // the balancer
  console.log(`== ${title}`);
  const cred = s.login(pool[0]!, "ana");
  console.log(`login  A  ${cred.slice(0, 12)}`); // cut
  for (let k = 1; k < 5; k++) {
    const i = pool[order[k]!]!;
    if (k === 3) {
      s.logout(i, cred);
      console.log(`logout ${i.name}`);
      continue;
    }
    const user = s.whoIs(i, cred);
    console.log(`GET    ${i.name}  `
      + (user ? `200 ${user}` : "401"));
  }
}

run("memory", inMemory);
run("Redis", shared);
run("token", signedToken);
```

```output
== memory
login  A  sid=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  sid=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.-NQdfDp0
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
11 = "A session kept in process memory lives on that replica only. Restart it and the session is gone."
34 = "An HMAC with a toy key, only to fit; ch. 2 builds the real JWT."
45 = "Nothing to delete: ch. 3 solves this."
```

```kotlin name=session_instances.kt
class Inst(val name: String) {
    val mem = mutableMapOf<String, String>()
}

interface Strategy {
    fun login(i: Inst, user: String): String
    fun whoIs(i: Inst, cred: String): String?
    fun logout(i: Inst, cred: String) {}
}

// in memory: only the login's replica knows it
class InMemory : Strategy {
    override fun login(i: Inst, user: String) =
        "SESSION=s1".also { i.mem[it] = user }

    override fun whoIs(i: Inst, cred: String) =
        i.mem[cred]

    override fun logout(i: Inst, cred: String) {
        i.mem -= cred
    }
}

// a store outside the replicas, like Redis
class Shared : Strategy {
    private val redis = mutableMapOf<String, String>()

    override fun login(i: Inst, user: String) =
        "SESSION=r1".also { redis[it] = user }

    override fun whoIs(i: Inst, cred: String) =
        redis[cred]

    override fun logout(i: Inst, cred: String) {
        redis -= cred
    }
}

// token: nobody stores anything, everyone has the key
class SignedToken : Strategy {
    private fun seal(u: String) =
        (u + "key").hashCode().toUInt().toString(16)

    override fun login(i: Inst, user: String) =
        "$user.${seal(user)}"

    override fun whoIs(i: Inst, cred: String): String? {
        val (u, s) = cred.split('.')
        return u.takeIf { s == seal(u) }
    }
}

fun run(title: String, s: Strategy) {
    val pool = listOf("A", "B", "C").map(::Inst)
    val order = "ABCBA" // the load balancer
    println("== $title")
    val c = s.login(pool[0], "ana")
    println("login  A  $c")
    for (k in 1..4) {
        val i = pool[order[k] - 'A']
        if (k == 3) {
            s.logout(i, c)
            println("logout ${i.name}")
            continue
        }
        val r = s.whoIs(i, c)?.let { "200 $it" } ?: "401"
        println("GET    ${i.name}  $r")
    }
}

fun main() {
    run("memory", InMemory())
    run("Redis", Shared())
    run("token", SignedToken())
}
```

```output
== memory
login  A  SESSION=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.abc1e40b
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
2 = "Like Ktor's `SessionStorageMemory`: it lives in the replica's heap. Restart the replica and the session vanishes with it."
40 = "There is nothing to delete at logout: ch. 3 solves that."
42 = "hashCode in place of a signature just to keep it short; ch. 2 signs for real."
```

```ruby name=session_instances.rb
require "digest"

class Inst
  attr_reader :name, :mem

  def initialize(name)
    @name = name
    @mem = {} # this process's heap
  end
end

# in memory: only the login's replica knows it
class InMemory
  def login(inst, user)
    inst.mem["SESSION=s1"] = user
    "SESSION=s1"
  end

  def who_is(inst, cred) = inst.mem[cred]

  def logout(inst, cred) = inst.mem.delete(cred)
end

# a store outside the replicas, like Redis
class Shared
  def initialize = @redis = {}

  def login(_inst, user)
    @redis["SESSION=r1"] = user
    "SESSION=r1"
  end

  def who_is(_inst, cred) = @redis[cred]

  def logout(_inst, cred) = @redis.delete(cred)
end

# token: nobody stores anything, everyone has the key
class SignedToken
  def login(_inst, user)
    "#{user}.#{seal(user)}"
  end

  def who_is(_inst, cred)
    user, received = cred.split(".")
    user if received == seal(user)
  end

  def logout(_inst, _cred) = nil

  private

  def seal(user)
    Digest::SHA256.hexdigest("#{user}key")[0, 8]
  end
end

def serve(inst, strategy, cred)
  user = strategy.who_is(inst, cred)
  puts "GET    #{inst.name}  #{user ? "200 #{user}" : "401"}"
end

def run(title, strategy)
  pool = %w[A B C].map { Inst.new(it) }
  puts "== #{title}"
  cred = strategy.login(pool[0], "ana")
  puts "login  A  #{cred}"
  # the load balancer: B, C, B, A
  pool.values_at(1, 2).each { serve(it, strategy, cred) }
  strategy.logout(pool[1], cred)
  puts "logout B"
  serve(pool[0], strategy, cred)
end

run("memory", InMemory.new)
run("Redis", Shared.new)
run("token", SignedToken.new)
```

```output
== memory
login  A  SESSION=s1
GET    B  401
GET    C  401
logout B
GET    A  200 ana
== Redis
login  A  SESSION=r1
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  401
== token
login  A  ana.1fda8e3e
GET    B  200 ana
GET    C  200 ana
logout B
GET    A  200 ana
```

```notes
8 = "Like Rails' `:memory_store`: it lives in one process's heap, and each Puma worker has its own. Restart the process and the session vanishes with it."
49 = "There is nothing to delete at logout: ch. 3 solves that."
54 = "A truncated SHA-256 in place of a signature just to keep it short; ch. 2 signs for real."
```

## incidente-escalar.log

{{quiz:c1-incident-1}}

# Read by everyone, forged by no one

- The JWT is header.payload.signature; header and payload are base64url: anyone can read them, nothing sensitive goes there.
- The signature covers header and payload: change one byte and it doesn't match.
- The server fixes the algorithm and checks the signature before the claims.
- HS256 signs and verifies with the same key; in RS256, only the issuer signs.

## ideia.md

```md
# Read by everyone, forged by no one
- The JWT has three pieces separated by dots: `header.payload.signature`.
- Header and payload are **base64url**: an encoding, not encryption.
- The signature is an **HMAC** (Hash-based Message Authentication Code): the **SHA** (Secure Hash Algorithm) hash of the content, mixed with the key.
- Validation order: algorithm from the configuration, signature, `exp` and `nbf`, `iss`, `aud`.
- In **HS256** (HMAC with SHA-256), the key has 256 random bits. Without it, the service fails at startup.
```

```notes
2 = "Registered claims: `sub` (who), `iat` (issued), `exp` (expires), `jti` (token id, used in ch. 3)."
3 = "Need to hide it? **JWE** (JSON Web Encryption) encrypts, but it's rare: keep sensitive data out of the token."
6 = "With one valid token, keys are tested outside the API, with no requests: a short or sample key falls to a dictionary."
```

```panel
kind = "flow"
title = "What the server checks, in order"
steps = [
  "format",
  "alg",
  "signature",
  "exp and nbf",
  "iss",
  "aud",
]
```

## Jwt.java

```java
import static java.nio.charset.StandardCharsets.UTF_8;

import java.security.MessageDigest;
import java.util.Base64;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

public class Jwt {
    static final byte[] KEY = // 256 bits
        "example-secret-with-32-bytes-ok!"
            .getBytes(UTF_8);
    static final Base64.Encoder B64 =
        Base64.getUrlEncoder().withoutPadding();

    static String b64(String json) {
        return B64.encodeToString(json.getBytes(UTF_8));
    }

    static String hmac(String data)
            throws Exception {
        Mac mac = Mac.getInstance("HmacSHA256");
        mac.init(new SecretKeySpec(KEY, "HmacSHA256"));
        return B64.encodeToString(
            mac.doFinal(data.getBytes(UTF_8)));
    }

    static boolean verify(String jwt)
            throws Exception {
        int i = jwt.lastIndexOf('.');
        String expected = hmac(jwt.substring(0, i));
        return MessageDigest.isEqual(
            expected.getBytes(UTF_8),
            jwt.substring(i + 1).getBytes(UTF_8));
    }

    public static void main(String[] args)
            throws Exception {
        String h = b64("{\"alg\":\"HS256\"}");
        String p = b64("{\"sub\":\"ana\","
            + "\"role\":\"customer\"}");
        String jwt = h + "." + p + "."
            + hmac(h + "." + p);
        for (String part : jwt.split("\\."))
            System.out.println(part);
        System.out.println("original: "
            + verify(jwt));

        String admin = b64("{\"sub\":\"ana\","
            + "\"role\":\"admin\"}");
        System.out.println("became admin: "
            + verify(jwt.replace(p, admin)));
    }
}
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJyb2xlIjoiY3VzdG9tZXIifQ
WcJA6ukJkpf1UfLujSktCVdP-KLzIXw4l3k4VLUw4xA
original: true
became admin: false
```

```notes
30 = "Verifying is redoing the signature with the same key: whoever verifies can sign. In **RS256** (RSA with SHA-256), the private key signs and the public one verifies."
31 = "Compares in constant time: it doesn't leak how many bytes matched."
51 = "The attacker swaps the payload and keeps the old signature: they don't have the key."
```

```python name=jwt_hs256.py
import hashlib
import hmac
from base64 import urlsafe_b64encode

KEY = b"example-secret-with-32-bytes-ok!"  # 256 bits


def b64(data: bytes) -> str:
    return urlsafe_b64encode(data).decode().rstrip("=")


def sign(data: str) -> str:
    mac = hmac.new(KEY, data.encode(),
                   hashlib.sha256)
    return b64(mac.digest())


def verify(jwt: str) -> bool:
    data, _, signature = jwt.rpartition(".")
    expected = sign(data)
    return hmac.compare_digest(expected, signature)


h = b64(b'{"alg":"HS256"}')
p = b64(b'{"sub":"ana","role":"customer"}')
jwt = f"{h}.{p}.{sign(f'{h}.{p}')}"
for part in jwt.split("."):
    print(part)
print("original:", verify(jwt))

admin = b64(b'{"sub":"ana","role":"admin"}')
print("became admin:", verify(jwt.replace(p, admin)))
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJyb2xlIjoiY3VzdG9tZXIifQ
WcJA6ukJkpf1UfLujSktCVdP-KLzIXw4l3k4VLUw4xA
original: True
became admin: False
```

```notes
20 = "Verifying is redoing the signature with the same key: whoever verifies can sign. In **RS256** (RSA with SHA-256), the private key signs and the public one verifies."
21 = "Compares in constant time: it doesn't leak how many bytes matched."
31 = "The attacker swaps the payload and keeps the old signature: they don't have the key."
```

```go name=jwt.go
package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"fmt"
	"strings"
)

var key = []byte( // 256 bits
	"example-secret-with-32-bytes-ok!")

var b64 = base64.RawURLEncoding

func enc(json string) string {
	return b64.EncodeToString([]byte(json))
}

func sign(data string) string {
	mac := hmac.New(sha256.New, key)
	mac.Write([]byte(data))
	return b64.EncodeToString(mac.Sum(nil))
}

func verify(jwt string) bool {
	i := strings.LastIndexByte(jwt, '.')
	expected := sign(jwt[:i])
	return hmac.Equal(
		[]byte(expected),
		[]byte(jwt[i+1:]))
}

func main() {
	h := enc(`{"alg":"HS256"}`)
	p := enc(`{"sub":"ana","role":"customer"}`)
	jwt := h + "." + p + "." + sign(h+"."+p)
	for _, part := range strings.Split(jwt, ".") {
		fmt.Println(part)
	}
	fmt.Println("original:", verify(jwt))

	admin := enc(`{"sub":"ana","role":"admin"}`)
	forged := strings.Replace(jwt, p, admin, 1)
	fmt.Println("became admin:", verify(forged))
}
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJyb2xlIjoiY3VzdG9tZXIifQ
WcJA6ukJkpf1UfLujSktCVdP-KLzIXw4l3k4VLUw4xA
original: true
became admin: false
```

```notes
26 = "Verifying is redoing the signature with the same key: whoever verifies can sign. In **RS256** (RSA with SHA-256), the private key signs and the public one verifies."
29 = "Compares in constant time: it doesn't leak how many bytes matched."
44 = "The attacker swaps the payload and keeps the old signature: they don't have the key."
```

```typescript name=jwt.ts
import { createHmac, timingSafeEqual }
  from "node:crypto";

// 256 bits
const KEY = "example-secret-with-32-bytes-ok!";

const b64 = (json: object): string =>
  Buffer.from(JSON.stringify(json))
    .toString("base64url");

const hmac = (data: string): string =>
  createHmac("sha256", KEY).update(data)
    .digest("base64url");

function verify(jwt: string): boolean {
  const i = jwt.lastIndexOf(".");
  const want = Buffer.from(hmac(jwt.slice(0, i)));
  const got = Buffer.from(jwt.slice(i + 1));
  return want.length === got.length
    && timingSafeEqual(want, got);
}

const h = b64({ alg: "HS256" });
const p = b64({ sub: "ana", role: "customer" });
const jwt = `${h}.${p}.${hmac(`${h}.${p}`)}`;
for (const part of jwt.split("."))
  console.log(part);
console.log(`original: ${verify(jwt)}`);

const admin = b64({ sub: "ana", role: "admin" });
console.log(`became admin: `
  + `${verify(jwt.replace(p, admin))}`);
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJyb2xlIjoiY3VzdG9tZXIifQ
WcJA6ukJkpf1UfLujSktCVdP-KLzIXw4l3k4VLUw4xA
original: true
became admin: false
```

```notes
17 = "Verifying is redoing the signature with the same key: whoever verifies can sign. In **RS256** (RSA with SHA-256), the private key signs and the public key verifies."
20 = "Compares in constant time: it does not leak how many bytes matched."
30 = "The attacker swaps the payload and keeps the old signature: they don't have the key."
```

```kotlin name=jwt.kt
import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import kotlin.io.encoding.Base64

val KEY = // 256 bits
    "example-secret-with-32-bytes-ok!"
        .encodeToByteArray()
val B64 = Base64.UrlSafe
    .withPadding(Base64.PaddingOption.ABSENT)

fun b64(json: String) =
    B64.encode(json.encodeToByteArray())

fun hmac(data: String): String {
    val mac = Mac.getInstance("HmacSHA256")
    mac.init(SecretKeySpec(KEY, "HmacSHA256"))
    return B64.encode(
        mac.doFinal(data.encodeToByteArray()))
}

fun verify(jwt: String): Boolean {
    val expected = hmac(jwt.substringBeforeLast('.'))
    return MessageDigest.isEqual(
        expected.encodeToByteArray(),
        jwt.substringAfterLast('.').encodeToByteArray(),
    )
}

fun main() {
    val h = b64("""{"alg":"HS256"}""")
    val p = b64("""{"sub":"ana","role":"customer"}""")
    val jwt = "$h.$p.${hmac("$h.$p")}"
    jwt.split('.').forEach(::println)
    println("original: ${verify(jwt)}")

    val admin = b64("""{"sub":"ana","role":"admin"}""")
    println("became admin: " +
        verify(jwt.replace(p, admin)))
}
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJyb2xlIjoiY3VzdG9tZXIifQ
WcJA6ukJkpf1UfLujSktCVdP-KLzIXw4l3k4VLUw4xA
original: true
became admin: false
```

```notes
22 = "Verifying is redoing the signature with the same key: whoever verifies can sign. In **RS256** (RSA with SHA-256), the private key signs and the public one verifies."
24 = "Compares in constant time: it doesn't leak how many bytes matched."
39 = "The attacker swaps the payload and keeps the old signature: they don't have the key."
```

```ruby name=jwt.rb
require "openssl"

KEY = "example-secret-with-32-bytes-ok!".freeze # 256 bits

def b64(bytes)
  [bytes].pack("m0").tr("+/", "-_").delete("=")
end

def hmac(data)
  b64(OpenSSL::HMAC.digest("SHA256", KEY, data))
end

def verify?(jwt)
  data, _, signature = jwt.rpartition(".")
  OpenSSL.secure_compare(hmac(data), signature)
end

h = b64('{"alg":"HS256"}')
pl = b64('{"sub":"ana","role":"customer"}')
jwt = "#{h}.#{pl}.#{hmac("#{h}.#{pl}")}"
puts jwt.split(".")
puts "original: #{verify?(jwt)}"

admin = b64('{"sub":"ana","role":"admin"}')
puts "became admin: #{verify?(jwt.sub(pl, admin))}"
```

```output
eyJhbGciOiJIUzI1NiJ9
eyJzdWIiOiJhbmEiLCJyb2xlIjoiY3VzdG9tZXIifQ
WcJA6ukJkpf1UfLujSktCVdP-KLzIXw4l3k4VLUw4xA
original: true
became admin: false
```

```notes
13 = "Verifying is redoing the signature with the same key: whoever verifies can sign. In **RS256** (RSA with SHA-256), the private key signs and the public one verifies."
15 = "Compares in constant time: it doesn't leak how many bytes matched."
25 = "The attacker swaps the payload and keeps the old signature: they don't have the key."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-homolog.log

{{quiz:c2-incident-1}}

# Revoking the ticket nobody kept

- Logging out of a stateless JWT revokes nothing: the copy is valid until exp. That's why the access token lasts 5 to 15 minutes.
- The refresh token, long-lived, is opaque, stays on the server only as a hash, and is the revocable part.
- With rotation, an old refresh that reappears is a copy, and the whole family falls.
- Revoking before exp brings state back: a deny list by jti or a version per user.

## incidente-pix.log

{{quiz:c3-incident-1}}

## ideia.md

```md
# Short access, a refresh you can revoke
- **Access token**: the 5-to-15-minute JWT that reaches the API.
- **Refresh token**: long-lived, only good for asking for a new access token.
- The refresh is **opaque** (256 random bits), and the database stores only the hash.
- **Rotation**: each use returns a new refresh and marks the old one as used. All belong to the same **family**.
- An old refresh that reappears is a copy: **the whole family falls.**
```

```notes
2 = "A claim is a snapshot from issuance: a role removed now stays valid until exp. A data rule (owner of account 43) is checked in the database."
5 = "Two tabs renewing together look like reuse: many systems briefly accept the previous refresh."
```

```panel
kind = "table"
title = "How to revoke a JWT"
header = ["Way", "Cost"]
rows = [
  ["Short expiration", "no state, but blocking takes until exp"],
  ["Deny list by `jti`", "one lookup per request; **TTL** (Time To Live) = what's left until exp"],
  ["Version per user", "one lookup per request; bump the version and all old tokens fall"],
  ["Rotate the key", "logs everyone out"],
]
```

## RefreshRotation.java

```java
import java.security.*;
import java.util.*;

public class RefreshRotation {
    record Reg(String family, boolean used) {}
    static Map<String, Reg> db = new HashMap<>();
    static Set<String> revoked = new HashSet<>();

    static String sha256(String s) throws Exception {
        var d = MessageDigest.getInstance("SHA-256")
            .digest(s.getBytes());
        return HexFormat.of().formatHex(d);
    }

    static String issue(String fam) throws Exception {
        var b = new byte[32]; // 256 random bits
        new SecureRandom().nextBytes(b);
        String refresh =
            HexFormat.of().formatHex(b);
        db.put(sha256(refresh),
            new Reg(fam, false));
        return refresh;
    }

    static String renew(String refresh)
            throws Exception {
        String hash = sha256(refresh);
        Reg r = db.get(hash);
        if (revoked.contains(r.family())) {
            System.out.println(
                "denied: session revoked");
            return null;
        }
        if (r.used()) {
            revoked.add(r.family());
            System.out.println(
                "reuse: family revoked");
            return null;
        }
        db.put(hash,
            new Reg(r.family(), true));
        System.out.println("renewed: new refresh");
        return issue(r.family());
    }

    public static void main(String[] a)
            throws Exception {
        String r1 = issue("family-1");
        System.out.println("login: issues r1");
        String r2 = renew(r1); // the user
        renew(r1); // attacker, with the copy
        renew(r2); // the user, again
    }
}
```

```output
login: issues r1
renewed: new refresh
reuse: family revoked
denied: session revoked
```

```notes
20 = "If the database leaks, refresh tokens don't: only the hash is stored, like a password."
40 = "In the database it's UPDATE ... SET used = true WHERE hash = ? AND used = false: with two simultaneous requests, only one wins."
```

```python name=refresh_rotation.py
import secrets
from dataclasses import dataclass
from hashlib import sha256


@dataclass
class Reg:
    family: str
    used: bool = False


bank: dict[str, Reg] = {}
revoked: set[str] = set()


def hash_of(s: str) -> str:
    return sha256(s.encode()).hexdigest()


def issue(fam: str) -> str:
    refresh = secrets.token_hex(32)  # 256 bits
    bank[hash_of(refresh)] = Reg(fam)
    return refresh


def renew(refresh: str) -> str | None:
    r = bank[hash_of(refresh)]
    if r.family in revoked:
        print("denied: session revoked")
        return None
    if r.used:
        revoked.add(r.family)
        print("reuse: family revoked")
        return None
    r.used = True
    print("renewed: new refresh")
    return issue(r.family)


r1 = issue("family-1")
print("login: issues r1")
r2 = renew(r1)  # the user
renew(r1)  # attacker, with the copy
renew(r2)  # the user, again
```

```output
login: issues r1
renewed: new refresh
reuse: family revoked
denied: session revoked
```

```notes
22 = "If the database leaks, refresh tokens don't: only the hash is stored, like a password."
35 = "In the database it's UPDATE ... SET used = true WHERE hash = ? AND used = false: with two simultaneous requests, only one wins."
```

```go name=refresh_rotation.go
package main

import (
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
)

type Reg struct {
	family string
	used   bool
}

var db = map[string]Reg{}
var revoked = map[string]bool{}

func hashOf(s string) string {
	return fmt.Sprintf("%x", sha256.Sum256([]byte(s)))
}

func issue(fam string) string {
	b := make([]byte, 32) // 256 random bits
	rand.Read(b)
	refresh := hex.EncodeToString(b)
	db[hashOf(refresh)] = Reg{fam, false}
	return refresh
}

func renew(refresh string) string {
	hash := hashOf(refresh)
	r := db[hash]
	if revoked[r.family] {
		fmt.Println("denied: session revoked")
		return ""
	}
	if r.used {
		revoked[r.family] = true
		fmt.Println("reuse: family revoked")
		return ""
	}
	db[hash] = Reg{r.family, true}
	fmt.Println("renewed: new refresh")
	return issue(r.family)
}

func main() {
	r1 := issue("family-1")
	fmt.Println("login: issues r1")
	r2 := renew(r1) // the user
	renew(r1)       // attacker, with the copy
	renew(r2)       // the user, again
}
```

```output
login: issues r1
renewed: new refresh
reuse: family revoked
denied: session revoked
```

```notes
26 = "If the database leaks, refresh tokens don't: only the hash is stored, like a password."
42 = "In the database it's UPDATE ... SET used = true WHERE hash = ? AND used = false: with two simultaneous requests, only one wins."
```

```typescript name=refresh-rotation.ts
import { createHash, randomBytes } from "node:crypto";

type Rec = { family: string; used: boolean };
const db = new Map<string, Rec>();
const revoked = new Set<string>();

const sha256 = (s: string): string =>
  createHash("sha256").update(s).digest("hex");

function issue(family: string): string {
  // 256 random bits
  const refresh = randomBytes(32).toString("hex");
  db.set(sha256(refresh), { family, used: false });
  return refresh;
}

function renew(refresh: string): string {
  const hash = sha256(refresh);
  const r = db.get(hash)!;
  if (revoked.has(r.family)) {
    console.log("denied: session revoked");
    return "";
  }
  if (r.used) {
    revoked.add(r.family);
    console.log("reuse: family revoked");
    return "";
  }
  db.set(hash, { ...r, used: true });
  console.log("renewed: new refresh");
  return issue(r.family);
}

const r1 = issue("family-1");
console.log("login: issues r1");
const r2 = renew(r1); // the user
renew(r1); // the attacker, with the copy
renew(r2); // the user, again
```

```output
login: issues r1
renewed: new refresh
reuse: family revoked
denied: session revoked
```

```notes
13 = "If the database leaks, refresh tokens don't: only the hash is stored, like a password."
29 = "In a database it is UPDATE ... SET used = true WHERE hash = ? AND used = false: with two requests at once, only one gets it."
```

```kotlin name=refresh_rotation.kt
import java.security.MessageDigest
import java.security.SecureRandom

data class Reg(val family: String, val used: Boolean)

val db = mutableMapOf<String, Reg>()
val revoked = mutableSetOf<String>()

fun sha256(s: String) =
    MessageDigest.getInstance("SHA-256")
        .digest(s.encodeToByteArray()).toHexString()

fun issue(family: String): String {
    val bytes = ByteArray(32) // 256 random bits
    SecureRandom().nextBytes(bytes)
    val refresh = bytes.toHexString()
    db[sha256(refresh)] = Reg(family, false)
    return refresh
}

fun renew(refresh: String): String? {
    val hash = sha256(refresh)
    val r = db.getValue(hash)
    if (r.family in revoked) {
        println("denied: session revoked")
        return null
    }
    if (r.used) {
        revoked += r.family
        println("reuse: family revoked")
        return null
    }
    db[hash] = r.copy(used = true)
    println("renewed: new refresh")
    return issue(r.family)
}

fun main() {
    val r1 = issue("family-1")
    println("login: issues r1")
    val r2 = checkNotNull(renew(r1)) // the user
    renew(r1) // attacker, with the copy
    renew(r2) // the user, again
}
```

```output
login: issues r1
renewed: new refresh
reuse: family revoked
denied: session revoked
```

```notes
17 = "If the database leaks, refresh tokens don't: only the hash is stored, like a password."
33 = "In the database it's UPDATE ... SET used = true WHERE hash = ? AND used = false: with two simultaneous requests, only one wins."
```

```ruby name=refresh_rotation.rb
require "digest"
require "securerandom"

Reg = Data.define(:family, :used)

class Vault
  def initialize
    @db = {}
    @revoked = Set.new
  end

  def issue(family)
    refresh = SecureRandom.hex(32) # 256 bits
    @db[sha256(refresh)] = Reg.new(family, false)
    refresh
  end

  def renew(refresh)
    hash = sha256(refresh)
    reg = @db.fetch(hash)
    return puts "denied: session revoked" if @revoked.include?(reg.family)
    return revoke(reg.family) if reg.used

    @db[hash] = reg.with(used: true)
    puts "renewed: new refresh"
    issue(reg.family)
  end

  private

  def sha256(text) = Digest::SHA256.hexdigest(text)

  def revoke(family)
    @revoked << family
    puts "reuse: family revoked"
  end
end

vault = Vault.new
r1 = vault.issue("family-1")
puts "login: issues r1"
r2 = vault.renew(r1) # the user
vault.renew(r1) # attacker, with the copy
vault.renew(r2) # the user, again
```

```output
login: issues r1
renewed: new refresh
reuse: family revoked
denied: session revoked
```

```notes
14 = "If the database leaks, refresh tokens don't: only the hash is stored, like a password."
24 = "In the database it's UPDATE ... SET used = true WHERE hash = ? AND used = false: with two simultaneous requests, only one wins."
```

# Cookie, header and the browser

- The browser sends the cookie by itself, which is why the cookie brings CSRF. It doesn't invent the Authorization header.
- The session cookie goes out with HttpOnly, Secure and SameSite=Lax.
- csrf(c -> c.disable()) only on an API that authenticates by Bearer and is STATELESS.
- A token in localStorage is read by any script on the page: in the browser, I prefer a BFF with an HttpOnly cookie.

## ideia.md

```md
# The browser sends the cookie by itself
- A cookie is automatic: another site fires the request carrying your session. That's **CSRF** (Cross-Site Request Forgery).
- The Bearer in `Authorization` doesn't go by itself: the code chooses to send it.
- Token in `localStorage` + **XSS** (Cross-Site Scripting) = token taken away.
- The **SPA** (Single-Page Application) talks to a **BFF** (Backend for Frontend): it keeps the tokens and hands the browser only an HttpOnly cookie.
```

```notes
2 = "SameSite looks at the site, not the origin: app.example.com and blog.example.com are the same site, and Lax lets GET navigation through."
4 = "XSS with HttpOnly still acts as the user while the page is open, but doesn't take the credential away."
```

```panel
kind = "table"
title = "Session cookie attributes"
header = ["Attribute", "What it does"]
rows = [
  ["`HttpOnly`", "hides the cookie from JavaScript: XSS can't read it"],
  ["`Secure`", "only sends over HTTPS"],
  ["`SameSite=Lax`", "doesn't go on a request from another site, except GET navigation; cuts most CSRF"],
  ["`SameSite=Strict`", "never goes from another site: whoever arrives by an external link shows up logged out"],
  ["`SameSite=None`", "always goes and requires Secure; only for an iframe or single sign-on"],
]
```

## incidente-xss.text

{{quiz:c4-incident-1}}

## SecurityConfig.java

{{quiz:c4-trap-1}}

# Going deeper: what the interviewer digs into

- Key rotation: publish, wait longer than the cache, sign with the new one and retire the old one only after the last exp.
- Everything in the header belongs to the attacker until the signature: alg, kid, jku and x5u stay bound to the configuration.
- Revoking and throwing an exception in a @Transactional undoes the revocation on rollback.
- Boot's session timeout is idle, not absolute; maximumSessions with replicas needs a shared registry.

## incidente-rotacao.log

{{quiz:c5-incident-1}}

## header-atacante.md

```md
# The header belongs to the attacker
- Until the signature is checked, everything in the header is attacker input.
- `alg`: swap RS256 for HS256 and use the public key as the HMAC secret. That's algorithm confusion.
- `kid` used to build a path or **SQL** (Structured Query Language) has led to path traversal and SQL injection.
- `jku` and `x5u` point to the **URL** (Uniform Resource Locator) with the attacker's key.
- Rule: the algorithm and the key source come from the configuration (**RFC** (Request for Comments) 8725). NimbusJwtDecoder already does this.
```

```notes
6 = "Private key leaked? Removing it from the JWKS doesn't revoke: each service trusts its cached copy until it expires. A cache of minutes and a way to force a refresh."
```

```panel
kind = "table"
title = "What the attacker changes in the header"
header = ["Field", "Attack", "Defense"]
rows = [
  ["`alg`", "none, or RS256 turned into HS256 with the public key", "algorithm fixed in the configuration"],
  ["`kid`", "a file path or SQL built from the value", "resolve only inside your own key set"],
  ["`jku`, `x5u`", "URL with the attacker's key", "ignore, or an allow list of URLs"],
]
```

## RenewRefresh.java

{{quiz:c5-trap-1}}
