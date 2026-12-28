+++
title = "OAuth 2 e OpenID Connect"
npc = "Chanceler Aurélia"
hello = [
  "Então quer agir em nome de outra pessoa? Ela vem a mim, não a você.",
  "Eu confiro quem ela é e lavro um salvo-conduto que só abre o que ela permitiu.",
]
after = "Salvo-conduto tem destinatário. Portão que aceita o de outro castelo não é portão."

[techniques.pkce]
name = "PKCE com S256"
desc = "O challenge é o SHA-256 do verifier; o code interceptado não vale sem o verifier, que só aparece na troca."

[techniques.check-aud]
name = "Conferir o aud"
desc = "A API só aceita token cujo aud é ela mesma; assinatura válida diz quem emitiu, não para quem."

[techniques.client-credentials]
name = "Client credentials no job"
desc = "Serviço sem usuário se autentica como ele mesmo, com escopos mínimos, e nunca com a senha de uma pessoa."
+++

# Delegar sem entregar a senha

- O usuário digita a senha só no servidor de autorização; o app recebe um code de uso único e o troca por tokens numa chamada direta.
- Front channel é o redirect pelo navegador, onde tudo vaza. Back channel é o POST /token: só por ele passam o code_verifier e o client_secret.
- No PKCE o app manda só o challenge, o hash do verifier. Um code interceptado não vale sem o verifier.
- O secret prova qual app troca o code, não qual sessão começou o fluxo. O PKCE amarra o code à sessão e barra a injeção de code.

## ideia.md

```md
# Delegar sem entregar a senha
Quatro papéis: **usuário**, **cliente** (o app), **servidor de autorização** e **resource server** (a API).
A senha é digitada **só no servidor de autorização**. O app nunca a vê.
**Front channel**: redirect pelo navegador, visível. **Back channel**: POST /token direto, de servidor para servidor.
O app recebe um **code** curto e de uso único e o troca por tokens no back channel.
**PKCE** (Proof Key for Code Exchange, Chave de Prova para Troca de Código): o app guarda o **verifier** e manda só o **challenge** = BASE64URL(SHA-256(verifier)).
```

```notes
4 = "state: valor aleatório da sessão que volta no callback; é a proteção CSRF (Cross-Site Request Forgery, Falsificação de Requisição entre Sites) do redirect."
5 = "O verifier nasce a cada login; o client_secret é igual em todos e só prova qual app troca o code."
6 = "Só S256: o método plain põe o próprio verifier na URL."
```

```panel
kind = "flow"
title = "O fluxo authorization code com PKCE"
caption = "Só o último salto não passa pelo navegador: é ali que o verifier aparece."
steps = [
  "App: gera verifier, challenge e state",
  "Navegador → GET /authorize",
  "Usuário faz login e consente no servidor de autorização",
  "Redirect → /callback",
  "App → POST /token",
  "access_token, id_token, refresh_token",
]
```

## Pkce.java

```java
import static java.nio.charset.StandardCharsets.US_ASCII;

import java.security.MessageDigest;
import java.util.*;

public class Pkce {
    static String s256(String verifier)
            throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(verifier.getBytes(US_ASCII));
        return Base64.getUrlEncoder()
            .withoutPadding().encodeToString(h);
    }

    // o servidor guarda o challenge de cada code
    static Map<String, String> codes =
        new HashMap<>();

    static String trocar(String code, String ver)
            throws Exception {
        String ch = codes.remove(code); // uso único
        if (ch == null) return "400 code já usado";
        if (ver == null || !s256(ver).equals(ch))
            return "400 invalid_grant";
        return "200 tokens";
    }

    public static void main(String[] args)
            throws Exception {
        // verifier do apêndice B da RFC 7636
        String v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r"
            + "_wW1gFWFOEjXk";
        String ch = s256(v);
        System.out.println("challenge: " + ch);
        codes.put("c1", ch);
        System.out.println("atacante: "
            + trocar("c1", null));
        codes.put("c2", ch);
        System.out.println("legítimo: "
            + trocar("c2", v));
        System.out.println("replay:   "
            + trocar("c2", v));
    }
}
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
atacante: 400 invalid_grant
legítimo: 200 tokens
replay:   400 code já usado
```

```notes
21 = "Uso único: o code some na 1ª troca, certa ou errada."
36 = "O code chegou pelo redirect; o verifier nunca passou por lá."
```

```python name=pkce.py
from base64 import urlsafe_b64encode
from hashlib import sha256


def s256(verificador: str) -> str:
    h = sha256(verificador.encode("ascii")).digest()
    return urlsafe_b64encode(h).decode().rstrip("=")


# o servidor guarda o challenge de cada code
codigos: dict[str, str] = {}


def trocar(codigo: str, ver: str | None) -> str:
    ch = codigos.pop(codigo, None)  # uso único
    if ch is None:
        return "400 code já usado"
    if ver is None or s256(ver) != ch:
        return "400 invalid_grant"
    return "200 tokens"


# verifier da RFC 7636, apêndice B
v = ("dBjftJeZ4CVP-mB92K27uhbUJU1p1r"
     "_wW1gFWFOEjXk")
ch = s256(v)
print("challenge:", ch)
codigos["c1"] = ch
print("atacante:", trocar("c1", None))
codigos["c2"] = ch
print("legítimo:", trocar("c2", v))
print("replay:  ", trocar("c2", v))
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
atacante: 400 invalid_grant
legítimo: 200 tokens
replay:   400 code já usado
```

```notes
15 = "Uso único: o code some na 1ª troca, certa ou errada."
28 = "O code chegou pelo redirect; o verifier nunca passou por lá."
```

```go name=pkce.go
package main

import (
	"crypto/sha256"
	"encoding/base64"
	"fmt"
)

func s256(verificador string) string {
	h := sha256.Sum256([]byte(verificador))
	return base64.RawURLEncoding.EncodeToString(h[:])
}

// o servidor guarda o challenge de cada code
var codigos = map[string]string{}

func trocar(codigo, ver string) string {
	ch, ok := codigos[codigo]
	delete(codigos, codigo) // uso único
	if !ok {
		return "400 code já usado"
	}
	if ver == "" || s256(ver) != ch {
		return "400 invalid_grant"
	}
	return "200 tokens"
}

func main() {
	// verifier da RFC 7636, apêndice B
	v := "dBjftJeZ4CVP-mB92K27uhbUJU1p1r" +
		"_wW1gFWFOEjXk"
	ch := s256(v)
	fmt.Println("challenge: " + ch)
	codigos["c1"] = ch
	fmt.Println("atacante: " + trocar("c1", ""))
	codigos["c2"] = ch
	fmt.Println("legítimo: " + trocar("c2", v))
	fmt.Println("replay:   " + trocar("c2", v))
}
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
atacante: 400 invalid_grant
legítimo: 200 tokens
replay:   400 code já usado
```

```notes
19 = "Uso único: o code some na 1ª troca, certa ou errada."
38 = "O code chegou pelo redirect; o verifier nunca passou por lá."
```

```typescript name=pkce.ts
import { createHash } from "node:crypto";

const s256 = (verifier: string): string =>
  createHash("sha256")
    .update(verifier, "ascii")
    .digest("base64url");

// o servidor guarda o challenge de cada code
const codes = new Map<string, string>();

function trocar(code: string,
    verifier?: string): string {
  const challenge = codes.get(code);
  codes.delete(code); // uso único
  if (challenge === undefined)
    return "400 code já usado";
  if (!verifier || s256(verifier) !== challenge)
    return "400 invalid_grant";
  return "200 tokens";
}

// verifier do apêndice B da RFC 7636
const v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r"
  + "_wW1gFWFOEjXk";
const ch = s256(v);
console.log(`challenge: ${ch}`);
codes.set("c1", ch);
console.log(`atacante: ${trocar("c1")}`);
codes.set("c2", ch);
console.log(`legítimo: ${trocar("c2", v)}`);
console.log(`replay:   ${trocar("c2", v)}`);
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
atacante: 400 invalid_grant
legítimo: 200 tokens
replay:   400 code já usado
```

```notes
14 = "Uso único: o code some na 1ª troca, certa ou errada."
30 = "O code chegou pelo redirect; o verifier nunca passou por lá."
```

```kotlin name=pkce.kt
import java.security.MessageDigest
import kotlin.io.encoding.Base64

val B64URL = Base64.UrlSafe
    .withPadding(Base64.PaddingOption.ABSENT)

fun s256(verifier: String): String {
    val h = MessageDigest.getInstance("SHA-256")
        .digest(verifier.toByteArray(Charsets.US_ASCII))
    return B64URL.encode(h)
}

// o servidor guarda o challenge de cada code
val codes = mutableMapOf<String, String>()

fun trocar(code: String, ver: String?): String {
    val ch = codes.remove(code) // uso único
        ?: return "400 code já usado"
    if (ver == null || s256(ver) != ch)
        return "400 invalid_grant"
    return "200 tokens"
}

fun main() {
    // verifier do apêndice B da RFC 7636
    val v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r" +
        "_wW1gFWFOEjXk"
    val ch = s256(v)
    println("challenge: $ch")
    codes["c1"] = ch
    println("atacante: ${trocar("c1", null)}")
    codes["c2"] = ch
    println("legítimo: ${trocar("c2", v)}")
    println("replay:   ${trocar("c2", v)}")
}
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
atacante: 400 invalid_grant
legítimo: 200 tokens
replay:   400 code já usado
```

```notes
17 = "Uso único: o code some na 1ª troca, certa ou errada."
31 = "O code chegou pelo redirect; o verifier nunca passou por lá."
```

```ruby name=pkce.rb
require "digest"

def s256(verificador)
  Digest::SHA256.base64digest(verificador)
                .tr("+/", "-_").delete("=")
end

# o servidor guarda o challenge de cada code
def trocar(codigos, codigo, verificador)
  desafio = codigos.delete(codigo) # uso único
  return "400 code já usado" unless desafio
  return "400 invalid_grant" unless verificador && s256(verificador) == desafio

  "200 tokens"
end

# verifier do apêndice B da RFC 7636
v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r" \
    "_wW1gFWFOEjXk"
desafio = s256(v)
puts "challenge: #{desafio}"
codigos = { "c1" => desafio, "c2" => desafio }
puts "atacante: #{trocar(codigos, "c1", nil)}"
puts "legítimo: #{trocar(codigos, "c2", v)}"
puts "replay:   #{trocar(codigos, "c2", v)}"
```

```output
challenge: E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM
atacante: 400 invalid_grant
legítimo: 200 tokens
replay:   400 code já usado
```

```notes
12 = "Uso único: o code some na 1ª troca, certa ou errada."
23 = "O code chegou pelo redirect; o verifier nunca passou por lá."
```

```panel
kind = "table"
title = "O que viaja por onde"
header = ["Valor", "Canal", "Se vazar"]
rows = [
  ["`code`", "front (URL)", "inútil sem o verifier"],
  ["`code_challenge`", "front", "hash de mão única, não revela o verifier"],
  ["`code_verifier`", "back (POST /token)", "nunca está na URL"],
  ["`client_secret`", "back", "só o cliente confidencial tem"],
]
```

# O token certo para o lugar certo

- O OAuth 2 autoriza e não diz quem é o usuário. O OIDC soma o id_token, que diz ao app quem logou. A API nunca aceita id_token.
- No Spring, o decoder com issuer-uri confere assinatura, iss e exp. A aud eu acrescento, ou a API aceita token de qualquer app do provedor.

## ideia.md

```md
# Quem fez login e para quem é o token
OAuth sozinho entrega **acesso**, não **identidade**.
**OIDC**: o scope `openid` traz o **id_token**, um **JWT** (JSON Web Token, Token Web em JSON) assinado, com `aud` = client_id.
O id_token traz também o **nonce** do login.
O **access token** é da API; o cliente o trata como opaco. **A API nunca aceita id_token.**
O **discovery**, em `/.well-known/openid-configuration`, dá o /token e o `jwks_uri`.
```

```notes
4 = "O app gera, guarda na sessão e manda no /authorize; o provedor o copia no id_token. Outro login traz outro nonce."
6 = "JWKS (JSON Web Key Set, Conjunto de Chaves Web JSON): as chaves públicas do provedor, cada uma com um kid."
```

```panel
kind = "table"
title = "Dois tokens, dois destinos"
caption = "Ficha do check-in e cartão do quarto: a ficha diz quem você é, mas não abre porta."
header = ["", "id_token", "access_token"]
rows = [
  ["Para quem", "o app (cliente)", "a API"],
  ["`aud`", "loja-web (client_id)", "api-pedidos"],
  ["Responde", "quem fez login", "o que pode fazer"],
  ["Quem valida", "o app, no login", "o resource server, a cada pedido"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-jwks.log

{{quiz:c2-incident-1}}

# Escolher o fluxo e levar a produção

- Com usuário, code com PKCE. Sem usuário, client credentials, com escopos mínimos e token reaproveitado.
- O implicit caiu porque o token voltava na URL; o password é proibido porque o app vê a senha. Para SPA, um BFF.
- A redirect URI é comparada por igualdade exata. Atrás do balanceador, a aplicação precisa ler os X-Forwarded-*.

## ideia.md

```md
# Qual fluxo, e quando
Com usuário: **authorization code + PKCE**, em backend web, SPA (Single-Page Application, Aplicação de Página Única) ou mobile.
Sem usuário: **client credentials**, o serviço se autentica como ele mesmo.
TV e linha de comando: device authorization, o usuário aprova em outro aparelho.
**Implicit** aposentado: token na URL vaza por histórico, Referer e logs. **Password** é proibido.
SPA: **BFF** (Backend For Frontend, Backend para o Front), um backend do próprio front que guarda os tokens. O navegador fica só com o cookie de sessão.
```

```notes
3 = "O OAuth2AuthorizedClientManager guarda o token e o renova perto do exp: não peça um por chamada."
5 = "Existia porque, em 2012, o JavaScript não chamava o /token de outro domínio. CORS e Web Crypto mudaram isso."
```

```panel
kind = "table"
title = "Qual grant, segundo o BCP"
header = ["Grant", "Quando", "RFC 9700"]
rows = [
  ["code + PKCE", "usuário presente", "recomendado"],
  ["client credentials", "serviço, sem usuário", "ok"],
  ["refresh token", "renovar sem novo login", "ok, com rotação ou preso ao remetente"],
  ["implicit", "token direto na URL", "SHOULD NOT"],
  ["password", "app recebe a senha", "MUST NOT"],
]
```

## application.yml

```yaml
spring:
  security:
    oauth2:
      client:
        registration:
          empresa:
            client-id: loja-web
            client-secret: ${OAUTH_CLIENT_SECRET}
            authorization-grant-type: authorization_code
            scope: openid, profile, email, pedidos:ler
        provider:
          empresa:
            issuer-uri: https://login.exemplo.com/realms/loja
# Cliente público usa PKCE sozinho.
# Confidencial: withPkce() no resolver.
```

```notes
8 = "Cliente confidencial: o segredo vem do ambiente, nunca do repositório."
10 = "Sem openid não vem id_token: é só OAuth."
13 = "O discovery acha /authorize, /token e jwks_uri sozinho."
15 = "PKCE é automático só para cliente público. Para o confidencial, ligue com OAuth2AuthorizationRequestCustomizers.withPkce()."
```

## incidente-redirect.log

{{quiz:c3-incident-1}}

# Mais fundo: o que o entrevistador cava

- O OAuth 2.1 ainda é rascunho. O que já é RFC é o BCP (RFC 9700): PKCE em todo code, sem implicit nem password, redirect URI exata e bearer fora da query string.
- Bearer é dinheiro vivo. Para o token roubado não servir, prendo o token ao remetente: mTLS entre servidores, DPoP em SPA e mobile.
- Repassar o mesmo token entre serviços exige uma aud comum, e o token roubado de um vale em todos. Token Exchange dá a cada destino um token próprio.
- Para SSO com SAML de cliente B2B, ponho um broker que fala SAML com o IdP do cliente e OIDC com os meus serviços.

## regras.md

```md
# O que o BCP fixou e como prender o token
**OAuth 2.1** é um rascunho do IETF (Internet Engineering Task Force, Força-Tarefa de Engenharia da Internet) que reúne o OAuth 2.0 (RFC 6749 e 6750), o PKCE e as regras da RFC 9700 (jan/2025).
As regras: PKCE em todo code, sem implicit nem password, bearer fora da query string.
A **redirect URI** é comparada por igualdade exata.
**Bearer é dinheiro vivo**: quem tem o token, usa. **mTLS** (TLS mútuo, RFC 8705): o `cnf` do token guarda o hash do certificado do cliente.
**DPoP** (Demonstrating Proof of Possession, Demonstração de Posse da Chave, RFC 9449): prova JWT assinada a cada pedido, cobrindo método, URL, horário e hash do token.
**FAPI** (Financial-grade API, API de Nível Financeiro) é perfil, não protocolo: o Open Finance Brasil roda sobre o FAPI 1.0 Advanced. O FAPI 2.0 exige PAR, PKCE S256 e tokens presos ao remetente.
```

```notes
4 = "Com coringa, um open redirect no seu domínio entrega o code ao atacante. Única folga: a porta do loopback em app nativo (RFC 8252)."
7 = "PAR (Pushed Authorization Requests, Pedidos de Autorização Enviados, RFC 9126): os parâmetros vão pelo back channel, e o navegador leva só um request_uri."
```

```panel
kind = "table"
title = "mTLS ou DPoP"
header = ["", "mTLS", "DPoP"]
rows = [
  ["Camada", "transporte (TLS)", "aplicação (JWT por pedido)"],
  ["Combina com", "serviço a serviço", "SPA e mobile"],
  ["Ponto fraco", "balanceador que termina o TLS: o certificado vira cabeçalho frágil", "uma assinatura por pedido e proteção contra replay da prova"],
]
```

```panel
kind = "list"
title = "SSO corporativo"
items = [
  "Cliente B2B quer **SSO** (Single Sign-On, Login Único) com o **IdP** (Identity Provider, Provedor de Identidade) dele, por **SAML** (Security Assertion Markup Language, Linguagem de Marcação de Asserções de Segurança).",
  "Um broker, como Keycloak ou Okta, fala SAML com o IdP do cliente e OIDC com as suas aplicações.",
]
```

## incidente-relay.log

{{quiz:c4-incident-1}}
