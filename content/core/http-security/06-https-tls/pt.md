+++
title = "HTTPS e TLS"
npc = "Mestre Ferrabrás"
hello = [
  "Torre do Cadeado. Cuidado com a bigorna.",
  "Todo cadeado meu sai com carta de ofício. Quem confere sobe a linhagem até a guilda.",
]
after = "Linhagem completa, nome certo na carta, prazo em dia. Esse cadeado fecha."

[techniques.full-chain]
name = "Mandar a cadeia inteira"
desc = "O servidor envia folha e intermediárias; nem todo cliente busca a que falta (o Java não busca e falha com PKIX)."

[techniques.dedicated-truststore]
name = "Truststore dedicado"
desc = "A CA interna ou do parceiro é aceita só para aquele uso, nunca aceitando qualquer certificado (em Java, um truststore dedicado, nunca um TrustManager que aceita tudo)."

[techniques.acme-renewal]
name = "Renovação automática por ACME"
desc = "O certificado TLS do servidor, de validade curta, se renova sozinho por ACME (cert-manager), com alerta que confere de fora o certificado servido: ninguém esquece a data."
+++

# Combinar o segredo em público e provar quem é

- Os dados vão numa cifra simétrica AEAD: rápida, e acusa um bit alterado.
- A chave nasce de um ECDHE efêmero: quem escuta não chega a ela, nem com a chave do certificado roubada depois.
- O servidor prova quem é assinando a conversa com a chave do certificado.
- No TLS 1.3, tudo depois do ServerHello vai cifrado, em 1 RTT.

## ideia.md

```md
# Combinar o segredo em público e provar quem é
**HTTPS** (HTTP Secure, HTTP Seguro) é HTTP dentro do **TLS** (Transport Layer Security, Segurança da Camada de Transporte):
- Os dados vão numa cifra **simétrica AEAD** (Authenticated Encryption with Associated Data, Cifra Autenticada com Dados Associados), como **AES-GCM** (Advanced Encryption Standard em Galois/Counter Mode, Padrão Avançado de Criptografia em Modo Galois/Contador): rápida, e acusa um bit alterado.
- A chave nasce do **ECDHE** (Elliptic Curve Diffie-Hellman Ephemeral, Diffie-Hellman Efêmero em Curva Elíptica): quem escuta vê só valores públicos e não chega ao segredo.
- O servidor **assina** a conversa com a chave privada do certificado, emitido por uma **CA** (Certificate Authority, Autoridade Certificadora). O impostor não tem essa chave.
- Chave nova por conexão, depois descartada: roubar a do certificado amanhã não abre o tráfego de hoje. É o **sigilo futuro**.
- O TLS 1.3 faz tudo em 1 **RTT** (Round-Trip Time, Tempo de Ida e Volta). O 1.2 pedia 2, mandava o certificado em claro e aceitava **RSA estático**, sem sigilo futuro.
```

```notes
4 = "Como tintas: cada um mistura sua cor secreta na base pública, troca a mistura e chega à mesma cor. Desmisturar não dá."
7 = "\"O cliente cifra a chave com a pública do servidor\" é o RSA (Rivest-Shamir-Adleman, os criadores) estático do 1.2."
```

```panel
kind = "flow"
title = "Handshake do TLS 1.3"
caption = "Depois do ServerHello, tudo vai cifrado, até o certificado."
steps = [
  "ClientHello",
  "ServerHello",
  "{Certificate, CertificateVerify, Finished}",
  "Finished do cliente + o pedido",
]
```

## Aperto.java

```java
import java.security.*;
import java.util.Arrays;
import javax.crypto.KeyAgreement;

public class Aperto {
    public static void main(String[] a)
            throws Exception {
        // ECDHE: um par novo para cada lado
        KeyPair cli = par("X25519");
        KeyPair srv = par("X25519");
        byte[] sc = acordo(cli, srv.getPublic());
        byte[] ss = acordo(srv, cli.getPublic());
        System.out.println("segredos iguais? "
            + Arrays.equals(sc, ss)
            + " (" + sc.length + " bytes)");

        // o par fixo do certificado só assina
        KeyPair cert = par("Ed25519");
        byte[] conversa =
            "ClientHello|ServerHello|...".getBytes();
        var s = Signature.getInstance("Ed25519");
        s.initSign(cert.getPrivate());
        s.update(conversa);
        byte[] ass = s.sign();

        KeyPair impostor = par("Ed25519");
        System.out.println("certificado: "
            + confere(cert, conversa, ass));
        System.out.println("impostor:    "
            + confere(impostor, conversa, ass));
    }

    static KeyPair par(String alg) throws Exception {
        return KeyPairGenerator.getInstance(alg)
            .generateKeyPair();
    }

    static byte[] acordo(KeyPair meu, PublicKey dele)
            throws Exception {
        var ka = KeyAgreement.getInstance("X25519");
        ka.init(meu.getPrivate());
        ka.doPhase(dele, true);
        return ka.generateSecret();
    }

    static boolean confere(KeyPair p, byte[] dados,
            byte[] ass) throws Exception {
        var v = Signature.getInstance("Ed25519");
        v.initVerify(p.getPublic());
        v.update(dados);
        return v.verify(ass);
    }
}
```

```output
segredos iguais? true (32 bytes)
certificado: true
impostor:    false
```

```notes
9 = "Par novo por conexão = efêmero."
11 = "Daqui sai a chave AES-GCM. Um bit trocado e o decifrar lança `AEADBadTagException`."
24 = "Isto é o CertificateVerify: prova a posse da chave privada."
```

```python name=aperto.py
import secrets
from hashlib import sha256

# conta de brinquedo à mão: o TLS de verdade é do ssl
P, G = 2**521 - 1, 3


def par() -> tuple[int, int]:
    privado = secrets.randbelow(P - 2) + 1
    return privado, pow(G, privado, P)


def acordo(meu: int, dele: int) -> bytes:
    return pow(dele, meu, P).to_bytes(66)


# RSA de livro-texto, sem padding: nunca assim a sério
def chaves(p: int, q: int):
    n, e = p * q, 65537
    d = pow(e, -1, (p - 1) * (q - 1))
    return (n, e), (n, d)


def resumo(dados: bytes) -> int:
    return int.from_bytes(sha256(dados).digest())


def assinar(privado, dados: bytes) -> int:
    n, d = privado
    return pow(resumo(dados), d, n)


def conferir(publica, dados: bytes, ass: int) -> bool:
    n, e = publica
    return pow(ass, e, n) == resumo(dados)


# a ideia do ECDHE com DH puro: um par novo por lado
cli, cli_publica = par()
srv, srv_publica = par()
sc = acordo(cli, srv_publica)
ss = acordo(srv, cli_publica)
print(f"segredos iguais? {sc == ss} ({len(sc)} bytes)")

# o par fixo do certificado só assina
cert_publica, cert_privada = chaves(2**521 - 1, 2**607 - 1)
conversa = b"ClientHello|ServerHello|..."
ass = assinar(cert_privada, conversa)

impostor_publica, _ = chaves(2**607 - 1, 2**1279 - 1)
print("certificado:", conferir(cert_publica, conversa, ass))
print("impostor:   ", conferir(impostor_publica, conversa, ass))
```

```output
segredos iguais? True (66 bytes)
certificado: True
impostor:    False
```

```notes
8 = "Par efêmero. O TLS costuma usar X25519, que aqui só existe dentro do `ssl`."
41 = "Daqui sai a chave AES-GCM. No código real, o `ssl` faz tudo."
48 = "Isto é o CertificateVerify: prova a posse da chave privada."
```

```go name=aperto.go
package main

import (
	"bytes"
	"crypto/ecdh"
	"crypto/ed25519"
	"crypto/rand"
	"fmt"
	"log"
)

func par() *ecdh.PrivateKey {
	k, err := ecdh.X25519().GenerateKey(rand.Reader)
	if err != nil {
		log.Fatal(err)
	}
	return k
}

func acordo(meu *ecdh.PrivateKey,
	dele *ecdh.PublicKey) []byte {
	s, err := meu.ECDH(dele)
	if err != nil {
		log.Fatal(err)
	}
	return s
}

func main() {
	// ECDHE: um par novo para cada lado
	cli, srv := par(), par()
	sc := acordo(cli, srv.PublicKey())
	ss := acordo(srv, cli.PublicKey())
	fmt.Printf("segredos iguais? %t (%d bytes)\n",
		bytes.Equal(sc, ss), len(sc))

	// o par fixo do certificado só assina
	certPub, certKey, err := ed25519.GenerateKey(rand.Reader)
	if err != nil {
		log.Fatal(err)
	}
	conversa := []byte("ClientHello|ServerHello|...")
	ass := ed25519.Sign(certKey, conversa)

	impostorPub, _, err := ed25519.GenerateKey(rand.Reader)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("certificado:",
		ed25519.Verify(certPub, conversa, ass))
	fmt.Println("impostor:   ",
		ed25519.Verify(impostorPub, conversa, ass))
}
```

```output
segredos iguais? true (32 bytes)
certificado: true
impostor:    false
```

```notes
31 = "Par novo por conexão = efêmero."
32 = "Daqui sai a chave AES-GCM. Um bit trocado e o decifrar devolve erro."
43 = "Isto é o CertificateVerify: prova a posse da chave privada."
```

```typescript name=aperto.ts
import {
  diffieHellman, generateKeyPairSync, sign, verify,
} from "node:crypto";
import type { KeyObject } from "node:crypto";

const par = () => generateKeyPairSync("x25519");

const acordo = (meu: KeyObject, dele: KeyObject): Buffer =>
  diffieHellman({ privateKey: meu, publicKey: dele });

// ECDHE: um par novo para cada lado
const cli = par();
const srv = par();
const sc = acordo(cli.privateKey, srv.publicKey);
const ss = acordo(srv.privateKey, cli.publicKey);
console.log(`segredos iguais? ${sc.equals(ss)}`
  + ` (${sc.length} bytes)`);

// o par fixo do certificado só assina
const cert = generateKeyPairSync("ed25519");
const conversa = Buffer.from("ClientHello|ServerHello|...");
const ass = sign(null, conversa, cert.privateKey);

const impostor = generateKeyPairSync("ed25519");
console.log("certificado:",
  verify(null, conversa, cert.publicKey, ass));
console.log("impostor:   ",
  verify(null, conversa, impostor.publicKey, ass));
```

```output
segredos iguais? true (32 bytes)
certificado: true
impostor:    false
```

```notes
12 = "Par novo por conexão = efêmero."
14 = "Daqui sai a chave AES-GCM. Um bit trocado e o decifrar lança erro."
22 = "Isto é o CertificateVerify: prova a posse da chave privada."
```

```kotlin name=aperto.kt
import java.security.*
import javax.crypto.KeyAgreement

fun par(alg: String): KeyPair =
    KeyPairGenerator.getInstance(alg).generateKeyPair()

fun acordo(meu: KeyPair, dele: PublicKey): ByteArray =
    KeyAgreement.getInstance("X25519").run {
        init(meu.private)
        doPhase(dele, true)
        generateSecret()
    }

fun confere(
    p: KeyPair, dados: ByteArray, ass: ByteArray,
): Boolean =
    Signature.getInstance("Ed25519").run {
        initVerify(p.public)
        update(dados)
        verify(ass)
    }

fun main() {
    // ECDHE: um par novo para cada lado
    val cli = par("X25519")
    val srv = par("X25519")
    val sc = acordo(cli, srv.public)
    val ss = acordo(srv, cli.public)
    println("segredos iguais? ${sc.contentEquals(ss)}" +
        " (${sc.size} bytes)")

    // o par fixo do certificado só assina
    val cert = par("Ed25519")
    val conversa =
        "ClientHello|ServerHello|...".toByteArray()
    val ass = Signature.getInstance("Ed25519").run {
        initSign(cert.private)
        update(conversa)
        sign()
    }

    val impostor = par("Ed25519")
    println("certificado: ${confere(cert, conversa, ass)}")
    println("impostor:    " +
        confere(impostor, conversa, ass))
}
```

```output
segredos iguais? true (32 bytes)
certificado: true
impostor:    false
```

```notes
25 = "Par novo por conexão = efêmero."
27 = "Daqui sai a chave AES-GCM. Um bit trocado e o decifrar lança `AEADBadTagException`."
37 = "Isto é o CertificateVerify: prova a posse da chave privada."
```

## incidente-mitm.log

{{quiz:c1-incident-1}}

# A cadeia até a raiz e o PKIX

- O certificado liga uma chave pública a nomes (SAN) por um prazo; o servidor manda folha e intermediárias, e a raiz mora no truststore.
- O cliente confere a cadeia até a raiz (PKIX), a validade e o host no SAN; a exceção diz qual falhou.
- O Java não busca a intermediária que falta, alguns navegadores buscam: daí o "no navegador funciona".

## ideia.md

```md
# Um diploma com cadeia até quem você conhece
O certificado X.509 liga uma chave **pública** a nomes, no **SAN** (Subject Alternative Name, Nome Alternativo do Titular), por um prazo, e vem assinado por uma CA.
Como um diploma: a universidade assina, o MEC credencia a universidade, e o empregador só conhece o MEC.
Raiz → intermediária → folha. O servidor manda a folha e as intermediárias; a raiz já mora no **truststore** do cliente.
O cliente confere três coisas: a cadeia chega a uma raiz confiável, o **PKIX** (Public-Key Infrastructure X.509, Infraestrutura de Chaves Públicas X.509); nada venceu; e o host pedido está no SAN.
O Java só usa o que o servidor mandou e o truststore do **JDK** (Java Development Kit, Kit de Desenvolvimento Java). Ele não busca a intermediária que falta pelo AIA (Authority Information Access, Acesso à Informação da Autoridade); alguns navegadores buscam.
```

```notes
6 = "`-Dcom.sun.security.enableAIAcaIssuers=true` faz a JVM baixar URLs ditadas pelo servidor remoto. Não é a correção."
```

```panel
kind = "table"
title = "A exceção diz a conferência"
header = ["Mensagem", "O que falhou", "Correção"]
rows = [
  ["`PKIX path building failed`", "a cadeia não chega a uma raiz: falta a intermediária ou a CA é desconhecida", "cadeia completa no servidor; CA interna num truststore da aplicação"],
  ["`validity check failed`, `CertificateExpiredException`", "um certificado venceu", "o servidor renova"],
  ["`No subject alternative names matching IP address`", "nome ou IP fora do SAN", "chamar pelo nome do SAN"],
]
```

## Linhagem.java

```java
import java.util.*;

public class Linhagem {
    record Cert(String nome, String emissor,
                List<String> san, int venceDia) {}

    // o guarda só conhece a raiz (truststore)
    static Set<String> truststore = Set.of("Raiz R4");

    static String validar(List<Cert> enviada,
                          String host, int hoje) {
        String emissor = enviada.get(0).emissor();
        for (Cert c : enviada.subList(1, enviada.size()))
            if (c.nome().equals(emissor))
                emissor = c.emissor();
        if (!truststore.contains(emissor))
            return "PKIX: não chega a uma raiz";
        for (Cert c : enviada)
            if (hoje > c.venceDia())
                return "vencido: " + c.nome();
        if (!enviada.get(0).san().contains(host))
            return "nome fora do SAN: " + host;
        return "ok, cadeia até " + emissor;
    }

    public static void main(String[] a) {
        String h = "api.loja.com.br";
        Cert folha = new Cert(h, "WE1", List.of(h), 200);
        Cert inter = new Cert("WE1", "Raiz R4",
            List.of(), 900);
        var tudo = List.of(folha, inter);
        System.out.println("completa: "
            + validar(tudo, h, 100));
        System.out.println("só folha: "
            + validar(List.of(folha), h, 100));
        System.out.println("pelo IP:  "
            + validar(tudo, "10.0.3.17", 100));
        System.out.println("dia 201:  "
            + validar(tudo, h, 201));
    }
}
```

```output
completa: ok, cadeia até Raiz R4
só folha: PKIX: não chega a uma raiz
pelo IP:  nome fora do SAN: 10.0.3.17
dia 201:  vencido: api.loja.com.br
```

```notes
13 = "É isso que o PKIX faz: monta o caminho, de emissor em emissor, até uma raiz do truststore."
21 = "O Java só confere o nome se o `endpointIdentificationAlgorithm` for \"HTTPS\". Num `SSLSocket` puro, quem liga é você."
```

```python name=linhagem.py
from dataclasses import dataclass


@dataclass(frozen=True)
class Cert:
    nome: str
    emissor: str
    san: tuple[str, ...]
    vence_dia: int


# o guarda só conhece a raiz (truststore)
TRUSTSTORE = {"Raiz R4"}


def validar(enviada: list[Cert], host: str, hoje: int) -> str:
    emissor = enviada[0].emissor
    for c in enviada[1:]:
        if c.nome == emissor:
            emissor = c.emissor
    if emissor not in TRUSTSTORE:
        return "PKIX: não chega a uma raiz"
    for c in enviada:
        if hoje > c.vence_dia:
            return f"vencido: {c.nome}"
    if host not in enviada[0].san:
        return f"nome fora do SAN: {host}"
    return f"ok, cadeia até {emissor}"


h = "api.loja.com.br"
folha = Cert(h, "WE1", (h,), 200)
inter = Cert("WE1", "Raiz R4", (), 900)
tudo = [folha, inter]
print("completa:", validar(tudo, h, 100))
print("só folha:", validar([folha], h, 100))
print("pelo IP: ", validar(tudo, "10.0.3.17", 100))
print("dia 201: ", validar(tudo, h, 201))
```

```output
completa: ok, cadeia até Raiz R4
só folha: PKIX: não chega a uma raiz
pelo IP:  nome fora do SAN: 10.0.3.17
dia 201:  vencido: api.loja.com.br
```

```notes
18 = "O PKIX sobe de emissor em emissor até uma raiz."
26 = "O `ssl.create_default_context()` confere o nome contra o `server_hostname`."
```

```go name=linhagem.go
package main

import (
	"fmt"
	"slices"
)

type Cert struct {
	nome, emissor string
	san           []string
	venceDia      int
}

// o guarda só conhece a raiz (truststore)
var truststore = map[string]bool{"Raiz R4": true}

func validar(enviada []Cert, host string, hoje int) string {
	emissor := enviada[0].emissor
	for _, c := range enviada[1:] {
		if c.nome == emissor {
			emissor = c.emissor
		}
	}
	if !truststore[emissor] {
		return "PKIX: não chega a uma raiz"
	}
	for _, c := range enviada {
		if hoje > c.venceDia {
			return "vencido: " + c.nome
		}
	}
	if !slices.Contains(enviada[0].san, host) {
		return "nome fora do SAN: " + host
	}
	return "ok, cadeia até " + emissor
}

func main() {
	h := "api.loja.com.br"
	folha := Cert{h, "WE1", []string{h}, 200}
	inter := Cert{"WE1", "Raiz R4", nil, 900}
	tudo := []Cert{folha, inter}
	fmt.Println("completa:",
		validar(tudo, h, 100))
	fmt.Println("só folha:",
		validar([]Cert{folha}, h, 100))
	fmt.Println("pelo IP: ",
		validar(tudo, "10.0.3.17", 100))
	fmt.Println("dia 201: ",
		validar(tudo, h, 201))
}
```

```output
completa: ok, cadeia até Raiz R4
só folha: PKIX: não chega a uma raiz
pelo IP:  nome fora do SAN: 10.0.3.17
dia 201:  vencido: api.loja.com.br
```

```notes
18 = "O Verify do crypto/x509 faz isso: monta o caminho, de emissor em emissor, até uma raiz do truststore."
32 = "No Go, o crypto/tls confere o nome contra o ServerName, que o cliente tira do endereço que disca."
```

```typescript name=linhagem.ts
type Cert = {
  nome: string;
  emissor: string;
  san: string[];
  venceDia: number;
};

// o guarda só conhece a raiz (truststore)
const truststore = new Set(["Raiz R4"]);

function validar(enviada: Cert[],
    host: string, hoje: number): string {
  let { emissor } = enviada[0];
  for (const c of enviada.slice(1))
    if (c.nome === emissor) emissor = c.emissor;
  if (!truststore.has(emissor))
    return "PKIX: não chega a uma raiz";
  for (const c of enviada)
    if (hoje > c.venceDia) return `vencido: ${c.nome}`;
  if (!enviada[0].san.includes(host))
    return `nome fora do SAN: ${host}`;
  return `ok, cadeia até ${emissor}`;
}

const h = "api.loja.com.br";
const folha: Cert = {
  nome: h, emissor: "WE1", san: [h], venceDia: 200,
};
const inter: Cert = {
  nome: "WE1", emissor: "Raiz R4", san: [], venceDia: 900,
};
const tudo = [folha, inter];
console.log("completa:", validar(tudo, h, 100));
console.log("só folha:", validar([folha], h, 100));
console.log("pelo IP: ", validar(tudo, "10.0.3.17", 100));
console.log("dia 201: ", validar(tudo, h, 201));
```

```output
completa: ok, cadeia até Raiz R4
só folha: PKIX: não chega a uma raiz
pelo IP:  nome fora do SAN: 10.0.3.17
dia 201:  vencido: api.loja.com.br
```

```notes
14 = "É isso que o PKIX faz: monta o caminho, de emissor em emissor, até uma raiz do truststore."
20 = "O cliente TLS do Node confere o nome por padrão: não há o que ligar."
```

```kotlin name=linhagem.kt
data class Cert(
    val nome: String,
    val emissor: String,
    val san: List<String>,
    val venceDia: Int,
)

// o guarda só conhece a raiz (truststore)
val truststore = setOf("Raiz R4")

fun validar(
    enviada: List<Cert>, host: String, hoje: Int,
): String {
    val folha = enviada.first()
    val emissor = enviada.drop(1)
        .fold(folha.emissor) { atual, c ->
            if (c.nome == atual) c.emissor else atual
        }
    val vencido = enviada.firstOrNull { hoje > it.venceDia }
    return when {
        emissor !in truststore ->
            "PKIX: não chega a uma raiz"
        vencido != null -> "vencido: ${vencido.nome}"
        host !in folha.san -> "nome fora do SAN: $host"
        else -> "ok, cadeia até $emissor"
    }
}

fun main() {
    val h = "api.loja.com.br"
    val folha = Cert(h, "WE1", listOf(h), 200)
    val inter = Cert("WE1", "Raiz R4", emptyList(), 900)
    val tudo = listOf(folha, inter)
    println("completa: " + validar(tudo, h, 100))
    println("só folha: " + validar(listOf(folha), h, 100))
    println("pelo IP:  " +
        validar(tudo, "10.0.3.17", 100))
    println("dia 201:  " + validar(tudo, h, 201))
}
```

```output
completa: ok, cadeia até Raiz R4
só folha: PKIX: não chega a uma raiz
pelo IP:  nome fora do SAN: 10.0.3.17
dia 201:  vencido: api.loja.com.br
```

```notes
12 = "No Ktor, a cadeia enviada vem do `KeyStore` dado ao `sslConnector`."
16 = "O PKIX faz essa subida: monta o caminho, de emissor em emissor, até uma raiz do truststore."
24 = "Na JVM, o `TrustManagerFactory` faz essa conferência a partir de um `KeyStore`. Num `SSLSocket` puro, o nome só é conferido se você ligar o `endpointIdentificationAlgorithm` \"HTTPS\"."
```

## incidente-parceiro.log

{{quiz:c2-incident-1}}

# Keystore, truststore e mTLS

- Keystore é a minha identidade (chave privada e certificado); truststore é em quem confio (só certificados).
- No mTLS, os dois lados apresentam certificado e provam a chave privada: serve entre serviços e em integração regulada, com emissão e rotação automáticas.
- No servidor com client-auth: need, a CA dos clientes vai no truststore dele.
- TrustManager que aceita tudo abre a porta para impostor: a correção é um truststore dedicado.

## ideia.md

```md
# A carteira e a lista da portaria
Na portaria, cada um mostra o documento da própria carteira (o **keystore**), e o porteiro confere na lista do que aceita (o **truststore**).
- **Keystore**: a minha identidade, a chave privada e o meu certificado. Formato padrão: PKCS12 (Public-Key Cryptography Standards #12, Padrões de Criptografia de Chave Pública nº 12).
- **Truststore**: em quem eu confio, só certificados, sem chave. O padrão da JVM (Java Virtual Machine, Máquina Virtual Java) é o `cacerts`.
- **mTLS** (mutual TLS, TLS mútuo): o servidor pede o certificado do cliente (CertificateRequest), e o cliente prova a posse da chave privada.
- Serve entre serviços, numa malha ou numa integração regulada, como o Open Finance. Os dois lados se autenticam sem senha.
- O custo é o ciclo de vida: emitir, renovar e trocar certificados tem de ser automático.
```

```panel
kind = "table"
title = "O que cada lado guarda no mTLS"
caption = "O keystore prova quem eu sou; o truststore diz quem eu aceito."
header = ["", "Keystore", "Truststore"]
rows = [
  ["Servidor", "chave e certificado do servidor", "a CA que emitiu os certificados dos clientes"],
  ["Cliente", "chave e certificado do cliente", "a CA que emitiu o certificado do servidor"],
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
        pagamentos:
          keystore:
            location: file:/etc/certs/pagamentos.p12
            password: ${KEYSTORE_PASSWORD}
            type: PKCS12
          truststore:
            location: file:/etc/certs/ca-interna.p12
            password: ${TRUSTSTORE_PASSWORD}
            type: PKCS12
server:
  port: 8443
  ssl:
    bundle: pagamentos
    client-auth: need
```

```notes
5 = "O mesmo bundle serve do lado cliente, com `RestTemplateBuilder.sslBundle` (Boot 3.4+)."
10 = "Aqui mora a CA interna que emitiu os certificados dos clientes."
18 = "`need` recusa no handshake quem vem sem certificado; `want` deixa passar."
```

```panel
kind = "list"
title = "Onde terminar o TLS"
items = [
  "No balanceador, que passa HTTP puro ao pod: simples, mas sem cifra até o serviço.",
  "TLS de novo do balanceador até o pod.",
  "Malha com mTLS entre sidecars: cifra e dá identidade para regras de \"quem chama quem\".",
]
```

# Certificado vence: tire o humano da renovação

- A validade pública cai até 47 dias em 2029 (SC-081): emissão e renovação automáticas por ACME, a ~2/3 do prazo.
- O alerta abre uma conexão TLS e olha o certificado servido: pega o arquivo renovado e não recarregado.
- No Spring Boot 3.2+, bundle PEM com reload-on-update e file: troca o certificado sem reiniciar.
- Certificado curto é a resposta à revogação: a chave roubada vale só até vencer.

## ideia.md

```md
# O prazo encurta: automatize
- A validade máxima pública cai: 200 dias desde 15/03/2026, 100 em 2027 e 47 em 2029 (votação SC-081 do CA/Browser Forum).
- Emita e renove por **ACME** (Automatic Certificate Management Environment, Ambiente de Gerenciamento Automático de Certificados): cert-manager no Kubernetes ou cliente ACME no balanceador, a ~2/3 da validade.
- O alerta abre uma conexão TLS de verdade e olha o certificado **servido**, não uma planilha.
- Revogação, na prática, é o prazo curto: a chave roubada só vale até o certificado vencer.
```

```notes
4 = "Assim ele pega o certificado renovado no disco que o servidor nunca recarregou."
5 = "OCSP (Online Certificate Status Protocol, Protocolo de Status Online do Certificado): o cliente pergunta à CA na hora. Quase ninguém faz, e o Let's Encrypt o desligou em 2025."
```

```panel
kind = "bars"
title = "Validade máxima pública"
caption = "Com 47 dias, renova-se quase todo mês: processo manual não sobrevive."
unit = "dias"
items = [
  { label = "antes", value = 398.0, color = "num" },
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
6 = "O cert-manager troca o Secret, mas alguém precisa recarregar: é esta linha. Boot 3.2+, no Tomcat e no Netty."
8 = "Só `file:` é vigiado; classpath e base64, não. Aqui, o Secret montado pelo cert-manager."
```

# Mais fundo: o que o entrevistador cava

- A retomada deriva as chaves de uma PSK do session ticket: em psk_dhe_ke há ECDHE novo e sigilo futuro, em psk_ke não.
- A STEK cifra os tickets: se vazar, abre as sessões psk_ke e todo 0-RTT. Gire com frequência, só em memória.
- O 0-RTT aceita replay: ticket de uso único ou cache de ClientHello, e 425 Too Early para o que não é idempotente.
- Pinning da folha vira queda a cada renovação; prefira um truststore dedicado com a CA do parceiro.
- Troca de CA em 3 fases: as duas raízes em todos, depois as folhas, depois retirar a antiga.

## incidente-rotacao.log

{{quiz:c5-incident-1}}

## retomada.md

```md
# Retomada, STEK e 0-RTT
- Na retomada, o cliente devolve o **session ticket**, e as chaves saem de uma **PSK** (Pre-Shared Key, Chave Pré-Compartilhada), sem refazer o certificado.
- O modo é negociado: **psk_dhe_ke** roda um ECDHE novo e mantém o sigilo futuro; **psk_ke** não.
- O ticket sem estado vai cifrado pela **STEK** (Session Ticket Encryption Key, Chave de Cifra dos Tickets): se vazar, abre as sessões psk_ke e todo 0-RTT. Gire com frequência, só em memória.
- O 0-RTT aceita **replay**. O servidor se defende com ticket de uso único ou cache de ClientHello numa janela curta.
- Com o TLS na borda, ela repassa `Early-Data: 1`, e a origem responde **425 Too Early** ao que não é idempotente.
```

```notes
5 = "O replay básico já está no extra do Porto; aqui é como o servidor se defende."
```

```panel
kind = "table"
title = "Os modos da PSK"
header = ["Modo", "De onde saem as chaves", "Sigilo futuro"]
rows = [
  ["`psk_ke`", "só da PSK", "não: quem obtém a PSK decifra"],
  ["`psk_dhe_ke`", "da PSK + um ECDHE novo", "sim"],
]
```

```panel
kind = "list"
track = "java"
title = "Cliente Java endurecido"
items = [
  "TLS 1.0 e 1.1 estão em `jdk.tls.disabledAlgorithms` desde o JDK 16 e os updates de 2021: confira que ninguém tirou.",
  "Explícito: `jdk.tls.client.protocols=TLSv1.3,TLSv1.2` no cliente e `server.ssl.enabled-protocols` no Spring Boot.",
  "Prove: `openssl s_client -tls1_1` deve falhar.",
]
```
