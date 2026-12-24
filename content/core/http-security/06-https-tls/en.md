+++
title = "HTTPS and TLS"
npc = "Master Ferrabrás"
hello = [
  "Padlock Tower. Mind the anvil.",
  "Every padlock of mine leaves with a guild letter. Whoever checks it climbs the lineage up to the guild.",
]
after = "Full lineage, right name on the letter, date still good. That padlock closes."

[techniques.full-chain]
name = "Send the full chain"
desc = "The server sends the leaf and the intermediates; not every client fetches a missing one (Java doesn't, and fails with PKIX)."

[techniques.dedicated-truststore]
name = "Dedicated truststore"
desc = "The internal or partner CA is trusted for that use alone, never by accepting any certificate (in Java, a dedicated truststore, never a TrustManager that accepts everything)."

[techniques.acme-renewal]
name = "Automatic renewal with ACME"
desc = "The server's short-lived TLS certificate renews itself through ACME (cert-manager), with an alert that checks the certificate served from outside: nobody forgets the date."
+++

# Agree on the secret in public and prove who you are

- The data goes in a symmetric AEAD cipher: fast, and it flags a flipped bit.
- The key is born from an ephemeral ECDHE: an eavesdropper can't reach it, even with the certificate's key stolen later.
- The server proves who it is by signing the conversation with the certificate's key.
- In TLS 1.3, everything after the ServerHello goes encrypted, in 1 RTT.

## ideia.md

```md
# Agree on the secret in public and prove who you are
**HTTPS** (HTTP Secure) is HTTP inside **TLS** (Transport Layer Security):
- The data goes in a **symmetric AEAD** (Authenticated Encryption with Associated Data) cipher, like **AES-GCM** (Advanced Encryption Standard in Galois/Counter Mode): fast, and it flags a flipped bit.
- The key is born from **ECDHE** (Elliptic Curve Diffie-Hellman Ephemeral): an eavesdropper sees only public values and can't reach the secret.
- The server **signs** the conversation with the private key of the certificate, issued by a **CA** (Certificate Authority). The impostor doesn't have that key.
- A new key per connection, then discarded: stealing the certificate's key tomorrow doesn't open today's traffic. That's **forward secrecy**.
- TLS 1.3 does it all in 1 **RTT** (Round-Trip Time). 1.2 needed 2, sent the certificate in the clear and accepted **static RSA**, with no forward secrecy.
```

```notes
4 = "Like paints: each mixes their secret color into the public base, swaps the mix and ends up with the same color. Unmixing is impossible."
7 = "\"The client encrypts the key with the server's public key\" is 1.2's static RSA (Rivest-Shamir-Adleman, the creators)."
```

```panel
kind = "flow"
title = "TLS 1.3 handshake"
caption = "After the ServerHello, everything goes encrypted, even the certificate."
steps = [
  "ClientHello",
  "ServerHello",
  "{Certificate, CertificateVerify, Finished}",
  "Client Finished + the request",
]
```

## Handshake.java

```java
import java.security.*;
import java.util.Arrays;
import javax.crypto.KeyAgreement;

public class Handshake {
    public static void main(String[] a)
            throws Exception {
        // ECDHE: a fresh pair for each side
        KeyPair cli = pair("X25519");
        KeyPair srv = pair("X25519");
        byte[] sc = agree(cli, srv.getPublic());
        byte[] ss = agree(srv, cli.getPublic());
        System.out.println("same secrets? "
            + Arrays.equals(sc, ss)
            + " (" + sc.length + " bytes)");

        // the certificate's fixed pair only signs
        KeyPair cert = pair("Ed25519");
        byte[] transcript =
            "ClientHello|ServerHello|...".getBytes();
        var s = Signature.getInstance("Ed25519");
        s.initSign(cert.getPrivate());
        s.update(transcript);
        byte[] sig = s.sign();

        KeyPair impostor = pair("Ed25519");
        System.out.println("certificate: "
            + verify(cert, transcript, sig));
        System.out.println("impostor:    "
            + verify(impostor, transcript, sig));
    }

    static KeyPair pair(String alg) throws Exception {
        return KeyPairGenerator.getInstance(alg)
            .generateKeyPair();
    }

    static byte[] agree(KeyPair mine, PublicKey theirs)
            throws Exception {
        var ka = KeyAgreement.getInstance("X25519");
        ka.init(mine.getPrivate());
        ka.doPhase(theirs, true);
        return ka.generateSecret();
    }

    static boolean verify(KeyPair p, byte[] data,
            byte[] sig) throws Exception {
        var v = Signature.getInstance("Ed25519");
        v.initVerify(p.getPublic());
        v.update(data);
        return v.verify(sig);
    }
}
```

```output
same secrets? true (32 bytes)
certificate: true
impostor:    false
```

```notes
9 = "Fresh pair per connection = ephemeral."
11 = "The AES-GCM key comes from here. One flipped bit and decrypting throws `AEADBadTagException`."
24 = "This is the CertificateVerify: it proves possession of the private key."
```

```python name=handshake.py
import secrets
from hashlib import sha256

# toy math by hand: real TLS code is in the ssl module
P, G = 2**521 - 1, 3


def pair() -> tuple[int, int]:
    private = secrets.randbelow(P - 2) + 1
    return private, pow(G, private, P)


def agree(mine: int, theirs: int) -> bytes:
    return pow(theirs, mine, P).to_bytes(66)


# textbook RSA, no padding: never like this for real
def keys(p: int, q: int):
    n, e = p * q, 65537
    d = pow(e, -1, (p - 1) * (q - 1))
    return (n, e), (n, d)


def digest(data: bytes) -> int:
    return int.from_bytes(sha256(data).digest())


def sign(private, data: bytes) -> int:
    n, d = private
    return pow(digest(data), d, n)


def valid(public, data: bytes, sig: int) -> bool:
    n, e = public
    return pow(sig, e, n) == digest(data)


# the ECDHE idea with plain DH: a fresh pair per side
cli, cli_public = pair()
srv, srv_public = pair()
sc = agree(cli, srv_public)
ss = agree(srv, cli_public)
print(f"same secrets? {sc == ss} ({len(sc)} bytes)")

# the certificate's fixed pair only signs
cert_public, cert_private = keys(2**521 - 1, 2**607 - 1)
transcript = b"ClientHello|ServerHello|..."
sig = sign(cert_private, transcript)

impostor_public, _ = keys(2**607 - 1, 2**1279 - 1)
print("certificate:", valid(cert_public, transcript, sig))
print("impostor:   ", valid(impostor_public, transcript, sig))
```

```output
same secrets? True (66 bytes)
certificate: True
impostor:    False
```

```notes
8 = "Fresh pair per connection = ephemeral. This is DH over numbers; TLS usually uses X25519, which the standard library only offers inside `ssl`."
41 = "The AES-GCM key is derived from this secret. `ssl` does all of it: in real code you don't write this."
48 = "This is the CertificateVerify: it proves possession of the private key."
```

```go name=handshake.go
package main

import (
	"bytes"
	"crypto/ecdh"
	"crypto/ed25519"
	"crypto/rand"
	"fmt"
	"log"
)

func pair() *ecdh.PrivateKey {
	k, err := ecdh.X25519().GenerateKey(rand.Reader)
	if err != nil {
		log.Fatal(err)
	}
	return k
}

func agree(mine *ecdh.PrivateKey,
	theirs *ecdh.PublicKey) []byte {
	s, err := mine.ECDH(theirs)
	if err != nil {
		log.Fatal(err)
	}
	return s
}

func main() {
	// ECDHE: a fresh pair for each side
	cli, srv := pair(), pair()
	sc := agree(cli, srv.PublicKey())
	ss := agree(srv, cli.PublicKey())
	fmt.Printf("same secrets? %t (%d bytes)\n",
		bytes.Equal(sc, ss), len(sc))

	// the certificate's fixed pair only signs
	certPub, certKey, err := ed25519.GenerateKey(rand.Reader)
	if err != nil {
		log.Fatal(err)
	}
	transcript := []byte("ClientHello|ServerHello|...")
	sig := ed25519.Sign(certKey, transcript)

	impostorPub, _, err := ed25519.GenerateKey(rand.Reader)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("certificate:",
		ed25519.Verify(certPub, transcript, sig))
	fmt.Println("impostor:   ",
		ed25519.Verify(impostorPub, transcript, sig))
}
```

```output
same secrets? true (32 bytes)
certificate: true
impostor:    false
```

```notes
31 = "Fresh pair per connection = ephemeral."
32 = "The AES-GCM key comes from here. One flipped bit and decrypting returns an error."
43 = "This is the CertificateVerify: it proves possession of the private key."
```

```typescript name=handshake.ts
import {
  diffieHellman, generateKeyPairSync, sign, verify,
} from "node:crypto";
import type { KeyObject } from "node:crypto";

const pair = () => generateKeyPairSync("x25519");

const agree = (mine: KeyObject, theirs: KeyObject): Buffer =>
  diffieHellman({ privateKey: mine, publicKey: theirs });

// ECDHE: a fresh pair for each side
const cli = pair();
const srv = pair();
const sc = agree(cli.privateKey, srv.publicKey);
const ss = agree(srv.privateKey, cli.publicKey);
console.log(`same secrets? ${sc.equals(ss)}`
  + ` (${sc.length} bytes)`);

// the certificate's fixed pair only signs
const cert = generateKeyPairSync("ed25519");
const transcript = Buffer.from("ClientHello|ServerHello|...");
const sig = sign(null, transcript, cert.privateKey);

const impostor = generateKeyPairSync("ed25519");
console.log("certificate:",
  verify(null, transcript, cert.publicKey, sig));
console.log("impostor:   ",
  verify(null, transcript, impostor.publicKey, sig));
```

```output
same secrets? true (32 bytes)
certificate: true
impostor:    false
```

```notes
12 = "A new pair per connection = ephemeral."
14 = "The AES-GCM key comes from here. Flip one bit and decryption throws."
22 = "This is the CertificateVerify: it proves possession of the private key."
```

```kotlin name=handshake.kt
import java.security.*
import javax.crypto.KeyAgreement

fun pair(alg: String): KeyPair =
    KeyPairGenerator.getInstance(alg).generateKeyPair()

fun agree(mine: KeyPair, theirs: PublicKey): ByteArray =
    KeyAgreement.getInstance("X25519").run {
        init(mine.private)
        doPhase(theirs, true)
        generateSecret()
    }

fun verify(
    p: KeyPair, data: ByteArray, sig: ByteArray,
): Boolean =
    Signature.getInstance("Ed25519").run {
        initVerify(p.public)
        update(data)
        verify(sig)
    }

fun main() {
    // ECDHE: a fresh pair for each side
    val cli = pair("X25519")
    val srv = pair("X25519")
    val sc = agree(cli, srv.public)
    val ss = agree(srv, cli.public)
    println("same secrets? ${sc.contentEquals(ss)}" +
        " (${sc.size} bytes)")

    // the certificate's fixed pair only signs
    val cert = pair("Ed25519")
    val transcript =
        "ClientHello|ServerHello|...".toByteArray()
    val sig = Signature.getInstance("Ed25519").run {
        initSign(cert.private)
        update(transcript)
        sign()
    }

    val impostor = pair("Ed25519")
    println("certificate: ${verify(cert, transcript, sig)}")
    println("impostor:    " +
        verify(impostor, transcript, sig))
}
```

```output
same secrets? true (32 bytes)
certificate: true
impostor:    false
```

```notes
25 = "Fresh pair per connection = ephemeral."
27 = "The AES-GCM key comes from here. One flipped bit and decrypting throws `AEADBadTagException`."
37 = "This is the CertificateVerify: it proves possession of the private key."
```

## incidente-mitm.log

{{quiz:c1-incident-1}}

# The chain up to the root and PKIX

- The certificate binds a public key to names (SAN) for a period; the server sends the leaf and intermediates, and the root lives in the truststore.
- The client checks the chain up to the root (PKIX), the validity and the host in the SAN; the exception says which one failed.
- Java doesn't fetch the missing intermediate, some browsers do: hence "it works in the browser".

## ideia.md

```md
# A diploma with a chain up to someone you know
The X.509 certificate binds a **public** key to names, in the **SAN** (Subject Alternative Name), for a period, and comes signed by a CA.
Like a diploma: the university signs, the Ministry of Education accredits the university, and the employer only knows the Ministry.
Root → intermediate → leaf. The server sends the leaf and the intermediates; the root already lives in the client's **truststore**.
The client checks three things: the chain reaches a trusted root, the **PKIX** (Public-Key Infrastructure X.509); nothing has expired; and the requested host is in the SAN.
Java uses only what the server sent and the **JDK**'s (Java Development Kit) truststore. It doesn't fetch the missing intermediate through the AIA (Authority Information Access); some browsers do.
```

```notes
6 = "`-Dcom.sun.security.enableAIAcaIssuers=true` makes the JVM download URLs dictated by the remote server. It's not the fix."
```

```panel
kind = "table"
title = "The exception names the check"
header = ["Message", "What failed", "Fix"]
rows = [
  ["`PKIX path building failed`", "the chain doesn't reach a root: the intermediate is missing or the CA is unknown", "full chain on the server; internal CA in an application truststore"],
  ["`validity check failed`, `CertificateExpiredException`", "a certificate expired", "the server renews"],
  ["`No subject alternative names matching IP address`", "name or IP outside the SAN", "call by the name in the SAN"],
]
```

## Lineage.java

```java
import java.util.*;

public class Lineage {
    record Cert(String name, String issuer,
                List<String> san, int expiresDay) {}

    // the guard only knows the root (truststore)
    static Set<String> truststore = Set.of("Root R4");

    static String validate(List<Cert> sent,
                           String host, int today) {
        String issuer = sent.get(0).issuer();
        for (Cert c : sent.subList(1, sent.size()))
            if (c.name().equals(issuer))
                issuer = c.issuer();
        if (!truststore.contains(issuer))
            return "PKIX: doesn't reach a root";
        for (Cert c : sent)
            if (today > c.expiresDay())
                return "expired: " + c.name();
        if (!sent.get(0).san().contains(host))
            return "name not in SAN: " + host;
        return "ok, chain up to " + issuer;
    }

    public static void main(String[] a) {
        String h = "api.shop.example.com";
        Cert leaf = new Cert(h, "WE1", List.of(h), 200);
        Cert inter = new Cert("WE1", "Root R4",
            List.of(), 900);
        var all = List.of(leaf, inter);
        System.out.println("complete:  "
            + validate(all, h, 100));
        System.out.println("leaf only: "
            + validate(List.of(leaf), h, 100));
        System.out.println("by IP:     "
            + validate(all, "10.0.3.17", 100));
        System.out.println("day 201:   "
            + validate(all, h, 201));
    }
}
```

```output
complete:  ok, chain up to Root R4
leaf only: PKIX: doesn't reach a root
by IP:     name not in SAN: 10.0.3.17
day 201:   expired: api.shop.example.com
```

```notes
13 = "That's what PKIX does: it builds the path, issuer by issuer, up to a root in the truststore."
21 = "Java checks the name only if `endpointIdentificationAlgorithm` is \"HTTPS\". On a bare `SSLSocket`, you turn it on."
```

```python name=lineage.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Cert:
    name: str
    issuer: str
    san: tuple[str, ...]
    expires_day: int


# the guard only knows the root (truststore)
TRUSTSTORE = {"Root R4"}


def validate(sent: list[Cert], host: str, today: int) -> str:
    issuer = sent[0].issuer
    for c in sent[1:]:
        if c.name == issuer:
            issuer = c.issuer
    if issuer not in TRUSTSTORE:
        return "PKIX: doesn't reach a root"
    for c in sent:
        if today > c.expires_day:
            return f"expired: {c.name}"
    if host not in sent[0].san:
        return f"name not in SAN: {host}"
    return f"ok, chain up to {issuer}"


h = "api.shop.example.com"
leaf = Cert(h, "WE1", (h,), 200)
inter = Cert("WE1", "Root R4", (), 900)
both = [leaf, inter]
print("complete: ", validate(both, h, 100))
print("leaf only:", validate([leaf], h, 100))
print("by IP:    ", validate(both, "10.0.3.17", 100))
print("day 201:  ", validate(both, h, 201))
```

```output
complete:  ok, chain up to Root R4
leaf only: PKIX: doesn't reach a root
by IP:     name not in SAN: 10.0.3.17
day 201:   expired: api.shop.example.com
```

```notes
18 = "That's what PKIX does: it builds the path, issuer by issuer, up to a root in the truststore."
26 = "`ssl.create_default_context()` checks the name against `server_hostname`."
```

```go name=lineage.go
package main

import (
	"fmt"
	"slices"
)

type Cert struct {
	name, issuer string
	san          []string
	expiresDay   int
}

// the guard only knows the root (truststore)
var truststore = map[string]bool{"Root R4": true}

func validate(sent []Cert, host string, today int) string {
	issuer := sent[0].issuer
	for _, c := range sent[1:] {
		if c.name == issuer {
			issuer = c.issuer
		}
	}
	if !truststore[issuer] {
		return "PKIX: doesn't reach a root"
	}
	for _, c := range sent {
		if today > c.expiresDay {
			return "expired: " + c.name
		}
	}
	if !slices.Contains(sent[0].san, host) {
		return "name not in SAN: " + host
	}
	return "ok, chain up to " + issuer
}

func main() {
	h := "api.shop.example.com"
	leaf := Cert{h, "WE1", []string{h}, 200}
	inter := Cert{"WE1", "Root R4", nil, 900}
	all := []Cert{leaf, inter}
	fmt.Println("complete: ",
		validate(all, h, 100))
	fmt.Println("leaf only:",
		validate([]Cert{leaf}, h, 100))
	fmt.Println("by IP:    ",
		validate(all, "10.0.3.17", 100))
	fmt.Println("day 201:  ",
		validate(all, h, 201))
}
```

```output
complete:  ok, chain up to Root R4
leaf only: PKIX: doesn't reach a root
by IP:     name not in SAN: 10.0.3.17
day 201:   expired: api.shop.example.com
```

```notes
18 = "Verify in crypto/x509 does this: it builds the path, issuer by issuer, up to a root in the truststore."
32 = "In Go, crypto/tls checks the name against ServerName, which the client takes from the address it dials."
```

```typescript name=lineage.ts
type Cert = {
  name: string;
  issuer: string;
  san: string[];
  expiresDay: number;
};

// the guard only knows the root (truststore)
const truststore = new Set(["Root R4"]);

function validate(sent: Cert[],
    host: string, today: number): string {
  let { issuer } = sent[0];
  for (const c of sent.slice(1))
    if (c.name === issuer) issuer = c.issuer;
  if (!truststore.has(issuer))
    return "PKIX: doesn't reach a root";
  for (const c of sent)
    if (today > c.expiresDay) return `expired: ${c.name}`;
  if (!sent[0].san.includes(host))
    return `name not in SAN: ${host}`;
  return `ok, chain up to ${issuer}`;
}

const h = "api.shop.example.com";
const leaf: Cert = {
  name: h, issuer: "WE1", san: [h], expiresDay: 200,
};
const inter: Cert = {
  name: "WE1", issuer: "Root R4", san: [], expiresDay: 900,
};
const all = [leaf, inter];
console.log("complete: ", validate(all, h, 100));
console.log("leaf only:", validate([leaf], h, 100));
console.log("by IP:    ", validate(all, "10.0.3.17", 100));
console.log("day 201:  ", validate(all, h, 201));
```

```output
complete:  ok, chain up to Root R4
leaf only: PKIX: doesn't reach a root
by IP:     name not in SAN: 10.0.3.17
day 201:   expired: api.shop.example.com
```

```notes
14 = "This is what PKIX does: it builds the path, issuer by issuer, up to a truststore root."
20 = "Node's TLS client checks the name by default: there is nothing to turn on."
```

```kotlin name=lineage.kt
data class Cert(
    val name: String,
    val issuer: String,
    val san: List<String>,
    val expiresDay: Int,
)

// the guard only knows the root (truststore)
val truststore = setOf("Root R4")

fun validate(
    sent: List<Cert>, host: String, today: Int,
): String {
    val leaf = sent.first()
    val issuer = sent.drop(1)
        .fold(leaf.issuer) { current, c ->
            if (c.name == current) c.issuer else current
        }
    val expired = sent.firstOrNull { today > it.expiresDay }
    return when {
        issuer !in truststore ->
            "PKIX: doesn't reach a root"
        expired != null -> "expired: ${expired.name}"
        host !in leaf.san -> "name not in SAN: $host"
        else -> "ok, chain up to $issuer"
    }
}

fun main() {
    val h = "api.shop.example.com"
    val leaf = Cert(h, "WE1", listOf(h), 200)
    val inter = Cert("WE1", "Root R4", emptyList(), 900)
    val all = listOf(leaf, inter)
    println("complete:  " + validate(all, h, 100))
    println("leaf only: " + validate(listOf(leaf), h, 100))
    println("by IP:     " +
        validate(all, "10.0.3.17", 100))
    println("day 201:   " + validate(all, h, 201))
}
```

```output
complete:  ok, chain up to Root R4
leaf only: PKIX: doesn't reach a root
by IP:     name not in SAN: 10.0.3.17
day 201:   expired: api.shop.example.com
```

```notes
12 = "In Ktor, the chain sent comes from the `KeyStore` given to `sslConnector`."
16 = "PKIX does this climb: it builds the path, issuer by issuer, up to a root in the truststore."
24 = "On the JVM, `TrustManagerFactory` does this check from a `KeyStore`. On a bare `SSLSocket`, the name is checked only if you turn on `endpointIdentificationAlgorithm` \"HTTPS\"."
```

## incidente-parceiro.log

{{quiz:c2-incident-1}}

# Keystore, truststore and mTLS

- The keystore is my identity (private key and certificate); the truststore is who I trust (certificates only).
- In mTLS, both sides present a certificate and prove the private key: it fits between services and in regulated integration, with automatic issuance and rotation.
- On the server with client-auth: need, the clients' CA goes in its truststore.
- A TrustManager that accepts everything opens the door to an impostor: the fix is a dedicated truststore.

## ideia.md

```md
# The wallet and the doorman's list
At the door, each person shows the ID from their own wallet (the **keystore**), and the doorman checks it against the list of what he accepts (the **truststore**).
- **Keystore**: my identity, the private key and my certificate. Default format: PKCS12 (Public-Key Cryptography Standards #12).
- **Truststore**: who I trust, certificates only, no key. The JVM (Java Virtual Machine) default is `cacerts`.
- **mTLS** (mutual TLS): the server asks for the client's certificate (CertificateRequest), and the client proves possession of the private key.
- It fits between services, in a mesh or in a regulated integration, like Open Finance. Both sides authenticate without a password.
- The cost is the lifecycle: issuing, renewing and swapping certificates must be automatic.
```

```panel
kind = "table"
title = "What each side keeps in mTLS"
caption = "The keystore proves who I am; the truststore says who I accept."
header = ["", "Keystore", "Truststore"]
rows = [
  ["Server", "the server's key and certificate", "the CA that issued the clients' certificates"],
  ["Client", "the client's key and certificate", "the CA that issued the server's certificate"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## application.yml

```yaml
spring:
  ssl:
    bundle:
      jks:
        payments:
          keystore:
            location: file:/etc/certs/payments.p12
            password: ${KEYSTORE_PASSWORD}
            type: PKCS12
          truststore:
            location: file:/etc/certs/internal-ca.p12
            password: ${TRUSTSTORE_PASSWORD}
            type: PKCS12
server:
  port: 8443
  ssl:
    bundle: payments
    client-auth: need
```

```notes
5 = "The same bundle serves the client side, with `RestTemplateBuilder.sslBundle` (Boot 3.4+)."
10 = "The internal CA that issued the clients' certificates lives here."
18 = "`need` refuses at the handshake whoever comes without a certificate; `want` lets them through."
```

```panel
kind = "list"
title = "Where to terminate TLS"
items = [
  "At the load balancer, which passes plain HTTP to the pod: simple, but no encryption up to the service.",
  "TLS again from the load balancer to the pod.",
  "A mesh with mTLS between sidecars: encrypts and gives identity for \"who calls whom\" rules.",
]
```

# Certificates expire: take the human out of renewal

- Public validity falls to 47 days in 2029 (SC-081): automatic issuance and renewal through ACME, at ~2/3 of the lifetime.
- The alert opens a TLS connection and looks at the certificate served: it catches the file that was renewed and not reloaded.
- In Spring Boot 3.2+, a PEM bundle with reload-on-update and file: swaps the certificate without a restart.
- A short certificate is the answer to revocation: the stolen key is good only until it expires.

## ideia.md

```md
# The lifetime gets shorter: automate
- The maximum public validity falls: 200 days since March 15, 2026, 100 in 2027 and 47 in 2029 (CA/Browser Forum's SC-081 vote).
- Issue and renew through **ACME** (Automatic Certificate Management Environment): cert-manager on Kubernetes or an ACME client on the load balancer, at ~2/3 of the validity.
- The alert opens a real TLS connection and looks at the certificate **served**, not a spreadsheet.
- Revocation, in practice, is the short lifetime: the stolen key is good only until the certificate expires.
```

```notes
4 = "That way it catches the renewed certificate on disk that the server never reloaded."
5 = "OCSP (Online Certificate Status Protocol): the client asks the CA on the spot. Almost nobody does, and Let's Encrypt turned it off in 2025."
```

```panel
kind = "bars"
title = "Maximum public validity"
caption = "At 47 days, you renew almost every month: a manual process doesn't survive."
unit = "days"
items = [
  { label = "before", value = 398.0, color = "num" },
  { label = "2026", value = 200.0, color = "tipo" },
  { label = "2027", value = 100.0, color = "fn" },
  { label = "2029", value = 47.0, color = "erro" },
]
```

## incidente-domingo.log

{{quiz:c4-incident-1}}

## application.yml

```yaml
spring:
  ssl:
    bundle:
      pem:
        api:
          reload-on-update: true
          keystore:
            certificate: file:/etc/tls/tls.crt
            private-key: file:/etc/tls/tls.key
server:
  ssl:
    bundle: api
```

```notes
6 = "cert-manager swaps the Secret, but someone has to reload: that's this line. Boot 3.2+, on Tomcat and Netty."
8 = "Only `file:` is watched; classpath and base64 aren't. Here, the Secret mounted by cert-manager."
```

# Going deeper: what the interviewer digs into

- Resumption derives the keys from a PSK in the session ticket: in psk_dhe_ke there's a fresh ECDHE and forward secrecy, in psk_ke there isn't.
- The STEK encrypts the tickets: if it leaks, it opens psk_ke sessions and all 0-RTT. Rotate often, in memory only.
- 0-RTT accepts replay: single-use tickets or a ClientHello cache, and 425 Too Early for anything not idempotent.
- Pinning the leaf becomes an outage at every renewal; prefer a dedicated truststore with the partner's CA.
- Swapping a CA takes 3 phases: both roots everywhere, then the leaves, then retire the old one.

## incidente-rotacao.log

{{quiz:c5-incident-1}}

## retomada.md

```md
# Resumption, STEK and 0-RTT
- On resumption, the client sends back the **session ticket**, and the keys come from a **PSK** (Pre-Shared Key), without redoing the certificate.
- The mode is negotiated: **psk_dhe_ke** runs a fresh ECDHE and keeps forward secrecy; **psk_ke** doesn't.
- The stateless ticket is encrypted by the **STEK** (Session Ticket Encryption Key): if it leaks, it opens psk_ke sessions and all 0-RTT. Rotate often, in memory only.
- 0-RTT accepts **replay**. The server defends with single-use tickets or a ClientHello cache over a short window.
- With TLS at the edge, it forwards `Early-Data: 1`, and the origin answers **425 Too Early** to anything not idempotent.
```

```notes
5 = "The basic replay is already in the Harbor's extra; here it's how the server defends."
```

```panel
kind = "table"
title = "The PSK modes"
header = ["Mode", "Where the keys come from", "Forward secrecy"]
rows = [
  ["`psk_ke`", "the PSK only", "no: whoever gets the PSK decrypts"],
  ["`psk_dhe_ke`", "the PSK + a fresh ECDHE", "yes"],
]
```

```panel
kind = "list"
track = "java"
title = "Hardened Java client"
items = [
  "TLS 1.0 and 1.1 have been in `jdk.tls.disabledAlgorithms` since JDK 16 and the 2021 updates: check that nobody removed them.",
  "Explicit: `jdk.tls.client.protocols=TLSv1.3,TLSv1.2` on the client and `server.ssl.enabled-protocols` in Spring Boot.",
  "Prove it: `openssl s_client -tls1_1` must fail.",
]
```
