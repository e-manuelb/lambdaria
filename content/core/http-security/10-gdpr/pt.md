+++
title = "GDPR e dados pessoais"
npc = "Notária Leocádia"
hello = [
  "Silêncio, por favor. No Arquivo guardo os registros de cada cidadão.",
  "Cada pergaminho tem motivo e prazo. Venceu o prazo, o nome sai dele.",
]
after = "Nome trocado por sinal, prazo cumprido, chave queimada. O Arquivo fica em ordem."

[techniques.hmac-pseudonym]
name = "Pseudônimo HMAC no log"
desc = "Log e evento levam o id ou o HMAC do e-mail, calculado com uma chave secreta e sem cofre de tokens, nunca o dado; ainda é pessoal, mas não se espalha."

[techniques.crypto-shredding]
name = "Queimar a chave do titular"
desc = "Cifre por titular o que não se edita, como backup; destruir a chave apaga todas as cópias."

[techniques.anonymize-expired]
name = "Anonimizar o que venceu"
desc = "Um job aplica o prazo de retenção: anonimiza o cliente e mantém só o que a lei manda guardar."
+++

# Leva a uma pessoa?

- Dado pessoal é o que leva a uma pessoa, direta ou indiretamente: até IP, cookie e o id interno.
- Hash simples de e-mail se reverte com uma lista; quem tem o segredo do HMAC volta. Pseudonimizado continua pessoal.
- Controlador decide e responde; operador trata em nome dele, com contrato. Quem vende para a UE está sujeito.

## ideia.md

```md
# Leva a uma pessoa?
- **Dado pessoal** leva a uma pessoa, direta ou indiretamente: nome, e-mail, CPF (Cadastro de Pessoas Físicas), IP (Internet Protocol, Protocolo de Internet), cookie e o id interno que o seu banco liga ao nome.
- **Pseudonimizado** continua pessoal: o hash simples (SHA, Secure Hash Algorithm, Algoritmo de Hash Seguro) do e-mail se reverte com uma lista de e-mails. O HMAC (Hash-based Message Authentication Code, Código de Autenticação de Mensagem baseado em Hash) volta para quem tem o segredo, e o controlador tem.
- Só o **anonimizado** de verdade sai do GDPR (General Data Protection Regulation, Regulamento Geral de Proteção de Dados).
- **Sensível** (art. 9) é saúde, biometria para identificar, religião. Não é "perigoso de vazar": cartão é pessoal, não sensível.
- O **controlador** decide por que e como e responde. O **operador** trata em nome dele (nuvem, SaaS (Software as a Service, Software como Serviço) de e-mail ou de logs) e precisa de contrato (art. 28).
- Empresa brasileira que vende para pessoas na UE (União Europeia) está sujeita. A LGPD (Lei Geral de Proteção de Dados) segue quase as mesmas ideias.
```

```notes
3 = "Considerando 26: conta o que é razoável para voltar à pessoa. Quem tem o e-mail ou o segredo tem o meio."
4 = "Agregado pequeno reidentifica: vendas por bairro onde há 1 cliente apontam para ele."
```

```panel
kind = "table"
title = "Classifique o cadastro"
caption = "Biometria só é sensível quando processada para identificar."
header = ["Campo", "Classe"]
rows = [
  ["nome", "pessoal"],
  ["IP", "pessoal"],
  ["id interno (liga ao nome)", "pessoal"],
  ["hash do e-mail", "pessoal (pseudônimo)"],
  ["restrição alimentar", "sensível (indica saúde ou religião)"],
  ["selfie com reconhecimento facial", "sensível (biometria)"],
  ["a mesma selfie como foto de perfil", "pessoal"],
  ["últimos 4 dígitos do cartão", "pessoal"],
  ["vendas por bairro", "não pessoal, se o grupo for grande"],
]
```

## Pseudonimo.java

```java
import java.security.MessageDigest;
import java.util.*;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

public class Pseudonimo {
    static String sha256(String email) throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(email.getBytes());
        return HexFormat.of().formatHex(h, 0, 5);
    }

    // mesmo e-mail, mesmo token; sem o segredo,
    // não se volta ao e-mail. Ainda é pessoal.
    static String pseudonimo(String email, String s)
            throws Exception {
        Mac mac = Mac.getInstance("HmacSHA256");
        mac.init(new SecretKeySpec(s.getBytes(),
            "HmacSHA256"));
        byte[] h = mac.doFinal(
            email.toLowerCase().getBytes());
        return "usr_" + HexFormat.of()
            .formatHex(h, 0, 5);
    }

    public static void main(String[] a)
            throws Exception {
        var conhecidos = List.of("bia@pix.com",
            "ana@pix.com", "caio@pix.com");
        String cofre = "segredo-no-cofre";

        String h = sha256("ana@pix.com");
        for (String e : conhecidos)
            if (sha256(e).equals(h))
                System.out.println(
                    "sha256: reidentificou " + e);

        String t = pseudonimo("ana@pix.com", cofre);
        String achou = "nenhum";
        for (String e : conhecidos)
            if (pseudonimo(e, "palpite").equals(t))
                achou = e;
        System.out.println(
            "hmac sem segredo: " + achou);
        boolean igual = t.equals(
            pseudonimo("ANA@pix.com", cofre));
        System.out.println("hmac: " + t
            + (igual ? " (mesmo token)" : ""));
    }
}
```

```output
sha256: reidentificou ana@pix.com
hmac sem segredo: nenhum
hmac: usr_eb82940084 (mesmo token)
```

```notes
8 = "Sem segredo, qualquer um que tenha uma lista de e-mails recalcula cada hash e acha a pessoa."
17 = "HMAC reduz o risco, não tira do GDPR: o controlador tem o segredo e liga o token ao titular."
41 = "Sem o segredo, nenhum e-mail da lista casa. ANA@ e ana@ dão o mesmo token."
```

```python name=pseudonimo.py
import hmac
from hashlib import sha256


def resumo(email: str) -> str:
    return sha256(email.encode()).hexdigest()[:10]


# mesmo e-mail, mesmo token; sem o segredo,
# não se volta ao e-mail. Ainda é pessoal.
def pseudonimo(email: str, segredo: str) -> str:
    mac = hmac.new(segredo.encode(),
                   email.lower().encode(), sha256)
    return "usr_" + mac.hexdigest()[:10]


conhecidos = ["bia@pix.com", "ana@pix.com",
         "caio@pix.com"]
cofre = "segredo-no-cofre"

h = resumo("ana@pix.com")
for e in conhecidos:
    if resumo(e) == h:
        print("sha256: reidentificou", e)

t = pseudonimo("ana@pix.com", cofre)
achou = next((e for e in conhecidos
              if pseudonimo(e, "palpite") == t), "nenhum")
print("hmac sem segredo:", achou)
igual = t == pseudonimo("ANA@pix.com", cofre)
print("hmac:", t + (" (mesmo token)" if igual else ""))
```

```output
sha256: reidentificou ana@pix.com
hmac sem segredo: nenhum
hmac: usr_eb82940084 (mesmo token)
```

```notes
6 = "Sem segredo, quem tem uma lista de e-mails recalcula cada hash e acha a pessoa."
12 = "O HMAC reduz o risco, não tira você da GDPR: o controlador tem o segredo e liga o token ao titular."
30 = "Sem o segredo, nenhum e-mail da lista bate. ANA@ e ana@ dão o mesmo token."
```

```go name=pseudonimo.go
package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"strings"
)

func sha(email string) string {
	h := sha256.Sum256([]byte(email))
	return hex.EncodeToString(h[:5])
}

// mesmo e-mail, mesmo token; sem o segredo,
// não se volta ao e-mail. Ainda é pessoal.
func pseudonimo(email, s string) string {
	mac := hmac.New(sha256.New, []byte(s))
	mac.Write([]byte(strings.ToLower(email)))
	return "usr_" + hex.EncodeToString(mac.Sum(nil)[:5])
}

func main() {
	conhecidos := []string{"bia@pix.com",
		"ana@pix.com", "caio@pix.com"}
	cofre := "segredo-no-cofre"

	h := sha("ana@pix.com")
	for _, e := range conhecidos {
		if sha(e) == h {
			fmt.Println("sha256: reidentificou", e)
		}
	}

	t := pseudonimo("ana@pix.com", cofre)
	achou := "nenhum"
	for _, e := range conhecidos {
		if pseudonimo(e, "palpite") == t {
			achou = e
		}
	}
	fmt.Println("hmac sem segredo:", achou)
	igual := ""
	if pseudonimo("ANA@pix.com", cofre) == t {
		igual = " (mesmo token)"
	}
	fmt.Println("hmac: " + t + igual)
}
```

```output
sha256: reidentificou ana@pix.com
hmac sem segredo: nenhum
hmac: usr_eb82940084 (mesmo token)
```

```notes
12 = "Sem segredo, qualquer um que tenha uma lista de e-mails recalcula cada hash e acha a pessoa."
19 = "HMAC reduz o risco, não tira do GDPR: o controlador tem o segredo e liga o token ao titular."
45 = "Sem o segredo, nenhum e-mail da lista casa. ANA@ e ana@ dão o mesmo token."
```

```typescript name=pseudonimo.ts
import { createHash, createHmac } from "node:crypto";

const sha = (email: string): string =>
  createHash("sha256").update(email).digest("hex").slice(0, 10);

// mesmo e-mail, mesmo token; sem o segredo,
// não se volta ao e-mail. Ainda é pessoal.
const pseudonimo = (email: string, s: string): string =>
  "usr_" + createHmac("sha256", s)
    .update(email.toLowerCase())
    .digest("hex").slice(0, 10);

const conhecidos = ["bia@pix.com",
  "ana@pix.com", "caio@pix.com"];
const cofre = "segredo-no-cofre";

const h = sha("ana@pix.com");
for (const e of conhecidos)
  if (sha(e) === h) console.log("sha256: reidentificou", e);

const t = pseudonimo("ana@pix.com", cofre);
const achou = conhecidos.find(
  (e) => pseudonimo(e, "palpite") === t) ?? "nenhum";
console.log("hmac sem segredo:", achou);
const igual = pseudonimo("ANA@pix.com", cofre) === t
  ? " (mesmo token)" : "";
console.log("hmac: " + t + igual);
```

```output
sha256: reidentificou ana@pix.com
hmac sem segredo: nenhum
hmac: usr_eb82940084 (mesmo token)
```

```notes
17 = "Sem segredo, qualquer um que tenha uma lista de e-mails recalcula cada hash e acha a pessoa."
21 = "HMAC reduz o risco, não tira do GDPR: o controlador tem o segredo e liga o token ao titular."
22 = "Sem o segredo, nenhum e-mail da lista casa. ANA@ e ana@ dão o mesmo token."
```

```kotlin name=pseudonimo.kt
import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

fun sha256(email: String) = MessageDigest.getInstance("SHA-256")
    .digest(email.toByteArray())
    .toHexString().take(10)

// mesmo e-mail, mesmo token; sem o segredo,
// não se volta ao e-mail. Ainda é pessoal.
fun pseudonimo(email: String, s: String): String {
    val mac = Mac.getInstance("HmacSHA256")
    mac.init(SecretKeySpec(s.toByteArray(), "HmacSHA256"))
    val h = mac.doFinal(email.lowercase().toByteArray())
    return "usr_" + h.toHexString().take(10)
}

fun main() {
    val conhecidos = listOf("bia@pix.com",
        "ana@pix.com", "caio@pix.com")
    val cofre = "segredo-no-cofre"

    val h = sha256("ana@pix.com")
    for (e in conhecidos)
        if (sha256(e) == h) println("sha256: reidentificou $e")

    val t = pseudonimo("ana@pix.com", cofre)
    val achou = conhecidos.find { pseudonimo(it, "palpite") == t }
        ?: "nenhum"
    println("hmac sem segredo: $achou")
    val igual = t == pseudonimo("ANA@pix.com", cofre)
    println("hmac: $t" + if (igual) " (mesmo token)" else "")
}
```

```output
sha256: reidentificou ana@pix.com
hmac sem segredo: nenhum
hmac: usr_eb82940084 (mesmo token)
```

```notes
5 = "Com uma lista de e-mails, recalcula-se o hash."
12 = "Segue dado pessoal: o controlador tem o segredo."
28 = "Sem o segredo, nenhum e-mail da lista casa. ANA@ e ana@ dão o mesmo token."
```

```csharp name=Pseudonimo.cs
using System.Security.Cryptography;
using System.Text;

string[] conhecidos = ["bia@pix.com",
    "ana@pix.com", "caio@pix.com"];
var cofre = "segredo-no-cofre";

var h = Sha("ana@pix.com");
foreach (var e in conhecidos)
    if (Sha(e) == h)
        Console.WriteLine($"sha256: reidentificou {e}");

var t = Pseudonimo("ana@pix.com", cofre);
var achou = conhecidos.FirstOrDefault(
    e => Pseudonimo(e, "palpite") == t) ?? "nenhum";
Console.WriteLine($"hmac sem segredo: {achou}");
var igual = t == Pseudonimo("ANA@pix.com", cofre);
Console.WriteLine($"hmac: {t}"
    + (igual ? " (mesmo token)" : ""));

static string Sha(string email) => Curto(
    SHA256.HashData(Encoding.UTF8.GetBytes(email)));

// mesmo e-mail, mesmo token; sem o segredo,
// não se volta ao e-mail. Ainda é pessoal.
static string Pseudonimo(string email, string segredo) =>
    "usr_" + Curto(HMACSHA256.HashData(
        Encoding.UTF8.GetBytes(segredo),
        Encoding.UTF8.GetBytes(email.ToLowerInvariant())));

static string Curto(byte[] hash) =>
    Convert.ToHexStringLower(hash, 0, 5);
```

```output
sha256: reidentificou ana@pix.com
hmac sem segredo: nenhum
hmac: usr_eb82940084 (mesmo token)
```

```notes
21 = "Com uma lista de e-mails, recalcula-se o hash."
26 = "Segue dado pessoal: o controlador tem o segredo."
14 = "Sem o segredo, nenhum e-mail da lista casa. ANA@ e ana@ dão o mesmo token."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Motivo, mínimo e prazo

- Todo tratamento precisa de uma base legal; consentimento é só uma, e retirá-lo tem de funcionar.
- Minimização: coleto, mostro e logo só o necessário. O log leva o id.
- O GDPR não fixa prazos: cada coluna pessoal tem base e prazo documentados e um job que apaga ou anonimiza o vencido.

## ideia.md

```md
# Motivo, mínimo e prazo
- Todo tratamento precisa de uma das **6 bases legais** (art. 6). Consentimento é só uma, e quem consentiu pode retirar: o sistema respeita.
- **Minimização**: coletar, mostrar e logar só o necessário. O log leva o id; a tela de atendimento, o CPF mascarado.
- **Conservação**: o GDPR não fixa prazos. Fixam a finalidade e outras leis, como a fiscal.
- Cada coluna pessoal tem base e prazo documentados, e um job que apaga ou anonimiza o que venceu.
- Anonimizar o cliente e manter o pedido: a contabilidade continua, a pessoa sai.
```

```notes
2 = "Interesse legítimo, como antifraude com IP, exige um teste de ponderação escrito."
3 = "O `toString()` de um record imprime todos os campos: logar o objeto inteiro leva CPF e e-mail junto."
```

```panel
kind = "table"
title = "Base legal e exemplo no delivery"
caption = "Faltam interesses vitais e interesse público: quase não aparecem em backend privado."
header = ["Base", "Exemplo"]
rows = [
  ["Consentimento", "newsletter e push, retirável tão fácil quanto foi dado"],
  ["Contrato", "endereço para entregar o pedido"],
  ["Obrigação legal", "nota fiscal, pelo prazo da lei fiscal"],
  ["Interesse legítimo", "antifraude com IP, com teste de ponderação"],
]
```

## Retencao.java

```java
import java.time.LocalDate;
import java.util.*;

public class Retencao {
    record Pedido(int id, int clienteId, int valor,
                  String endereco, String telefone,
                  LocalDate entrega) {}
    record Cliente(int id, String email,
                   LocalDate ultimoAcesso) {}

    public static void main(String[] a) {
        LocalDate hoje = LocalDate.of(2026, 11, 12);
        var pedidos = new ArrayList<>(List.of(
            new Pedido(1, 41, 80, "Rua A, 10",
                "1199-0001", LocalDate.of(2026, 11, 1)),
            new Pedido(2, 42, 55, "Rua B, 20",
                "1199-0002", LocalDate.of(2024, 3, 9))));
        var clientes = new ArrayList<>(List.of(
            new Cliente(41, "ana@pix.com",
                LocalDate.of(2026, 10, 1)),
            new Cliente(42, "bia@pix.com",
                LocalDate.of(2024, 3, 9))));

        int enderecos = 0, contas = 0;
        for (int i = 0; i < pedidos.size(); i++) {
            Pedido p = pedidos.get(i);
            if (p.endereco() != null && p.entrega()
                    .isBefore(hoje.minusDays(90))) {
                pedidos.set(i, new Pedido(p.id(),
                    p.clienteId(), p.valor(),
                    null, null, p.entrega()));
                enderecos++;
            }
        }
        for (int i = 0; i < clientes.size(); i++) {
            Cliente c = clientes.get(i);
            if (c.ultimoAcesso()
                    .isBefore(hoje.minusYears(2))) {
                clientes.set(i, new Cliente(c.id(),
                    "anon-" + c.id() + "@invalid",
                    c.ultimoAcesso()));
                contas++;
            }
        }
        System.out.println("retenção: " + enderecos
            + " endereço, " + contas + " conta");
        System.out.println("pedido 2 segue: "
            + pedidos.get(1).valor() + " reais, "
            + clientes.get(1).email());
    }
}
```

```output
retenção: 1 endereço, 1 conta
pedido 2 segue: 55 reais, anon-42@invalid
```

```notes
28 = "O prazo vem da política de retenção, não do gosto do dev: 90 dias depois da entrega."
38 = "Cliente inativo há 2 anos vira anon-42@invalid. O pedido e o valor ficam para a contabilidade."
```

```python name=retencao.py
from dataclasses import dataclass, replace
from datetime import date, timedelta


@dataclass(frozen=True)
class Pedido:
    id: int
    cliente_id: int
    valor: int
    endereco: str | None
    telefone: str | None
    entrega: date


@dataclass(frozen=True)
class Cliente:
    id: int
    email: str
    ultimo_acesso: date


hoje = date(2026, 11, 12)
pedidos = [
    Pedido(1, 41, 80, "Rua A, 10", "1199-0001",
          date(2026, 11, 1)),
    Pedido(2, 42, 55, "Rua B, 20", "1199-0002",
          date(2024, 3, 9)),
]
clientes = [
    Cliente(41, "ana@pix.com", date(2026, 10, 1)),
    Cliente(42, "bia@pix.com", date(2024, 3, 9)),
]

enderecos = contas = 0
for i, o in enumerate(pedidos):
    if o.endereco and o.entrega < hoje - timedelta(days=90):
        pedidos[i] = replace(o, endereco=None, telefone=None)
        enderecos += 1
# um "hoje" em 29/2 pediria uma regra própria
limite = hoje.replace(year=hoje.year - 2)
for i, c in enumerate(clientes):
    if c.ultimo_acesso < limite:
        clientes[i] = replace(c, email=f"anon-{c.id}@invalid")
        contas += 1

print(f"retenção: {enderecos} endereço, {contas} conta")
print(f"pedido 2 segue: {pedidos[1].valor} reais, "
      f"{clientes[1].email}")
```

```output
retenção: 1 endereço, 1 conta
pedido 2 segue: 55 reais, anon-42@invalid
```

```notes
36 = "O prazo vem da política de retenção, não do gosto do dev: 90 dias após a entrega."
43 = "Cliente parado há 2 anos vira anon-42@invalid. O pedido e o valor ficam para a contabilidade."
```

```go name=retencao.go
package main

import (
	"fmt"
	"time"
)

type Pedido struct {
	id, clienteID, valor int
	endereco, telefone   string
	entrega              time.Time
}

type Cliente struct {
	id           int
	email        string
	ultimoAcesso time.Time
}

func dia(a int, m time.Month, d int) time.Time {
	return time.Date(a, m, d, 0, 0, 0, 0, time.UTC)
}

func main() {
	hoje := dia(2026, 11, 12)
	pedidos := []Pedido{
		{1, 41, 80, "Rua A, 10", "1199-0001", dia(2026, 11, 1)},
		{2, 42, 55, "Rua B, 20", "1199-0002", dia(2024, 3, 9)},
	}
	clientes := []Cliente{
		{41, "ana@pix.com", dia(2026, 10, 1)},
		{42, "bia@pix.com", dia(2024, 3, 9)},
	}

	enderecos, contas := 0, 0
	for i := range pedidos {
		p := &pedidos[i]
		if p.endereco != "" &&
			p.entrega.Before(hoje.AddDate(0, 0, -90)) {
			p.endereco, p.telefone = "", ""
			enderecos++
		}
	}
	for i := range clientes {
		c := &clientes[i]
		if c.ultimoAcesso.Before(hoje.AddDate(-2, 0, 0)) {
			c.email = fmt.Sprintf("anon-%d@invalid", c.id)
			contas++
		}
	}
	fmt.Printf("retenção: %d endereço, %d conta\n",
		enderecos, contas)
	fmt.Printf("pedido 2 segue: %d reais, %s\n",
		pedidos[1].valor, clientes[1].email)
}
```

```output
retenção: 1 endereço, 1 conta
pedido 2 segue: 55 reais, anon-42@invalid
```

```notes
39 = "O prazo vem da política de retenção: 90 dias."
47 = "Inativo há 2 anos vira anon-42@invalid; o pedido fica."
```

```typescript name=retencao.ts
type Pedido = {
  id: number; clienteId: number; valor: number;
  endereco: string | null; telefone: string | null;
  entrega: Date;
};
type Cliente = { id: number; email: string; ultimoAcesso: Date };

const hoje = new Date("2026-11-12");
const pedidos: Pedido[] = [
  { id: 1, clienteId: 41, valor: 80, endereco: "Rua A, 10",
    telefone: "1199-0001", entrega: new Date("2026-11-01") },
  { id: 2, clienteId: 42, valor: 55, endereco: "Rua B, 20",
    telefone: "1199-0002", entrega: new Date("2024-03-09") },
];
const clientes: Cliente[] = [
  { id: 41, email: "ana@pix.com",
    ultimoAcesso: new Date("2026-10-01") },
  { id: 42, email: "bia@pix.com",
    ultimoAcesso: new Date("2024-03-09") },
];

const noventaDias = new Date(hoje);
noventaDias.setUTCDate(noventaDias.getUTCDate() - 90);
const doisAnos = new Date(hoje);
doisAnos.setUTCFullYear(doisAnos.getUTCFullYear() - 2);

let enderecos = 0;
let contas = 0;
for (const p of pedidos) {
  if (p.endereco !== null && p.entrega < noventaDias) {
    p.endereco = null;
    p.telefone = null;
    enderecos++;
  }
}
for (const c of clientes) {
  if (c.ultimoAcesso < doisAnos) {
    c.email = `anon-${c.id}@invalid`;
    contas++;
  }
}
console.log(`retenção: ${enderecos} endereço, ${contas} conta`);
console.log(`pedido 2 segue: ${pedidos[1].valor} reais, `
  + clientes[1].email);
```

```output
retenção: 1 endereço, 1 conta
pedido 2 segue: 55 reais, anon-42@invalid
```

```notes
23 = "O prazo vem da política de retenção: 90 dias."
38 = "Inativo há 2 anos vira anon-42@invalid; o pedido fica."
```

```kotlin name=retencao.kt
import java.time.LocalDate

data class Pedido(val id: Int, val clienteId: Int,
    val valor: Int, val endereco: String?,
    val telefone: String?, val entrega: LocalDate)
data class Cliente(val id: Int, val email: String,
    val ultimoAcesso: LocalDate)

fun main() {
    val hoje = LocalDate.of(2026, 11, 12)
    val pedidos = mutableListOf(
        Pedido(1, 41, 80, "Rua A, 10", "1199-0001",
            LocalDate.of(2026, 11, 1)),
        Pedido(2, 42, 55, "Rua B, 20", "1199-0002",
            LocalDate.of(2024, 3, 9)))
    val clientes = mutableListOf(
        Cliente(41, "ana@pix.com",
            LocalDate.of(2026, 10, 1)),
        Cliente(42, "bia@pix.com",
            LocalDate.of(2024, 3, 9)))

    var enderecos = 0
    var contas = 0
    pedidos.replaceAll { p ->
        if (p.endereco != null &&
            p.entrega < hoje.minusDays(90)) {
            enderecos++
            p.copy(endereco = null, telefone = null)
        } else p
    }
    clientes.replaceAll { c ->
        if (c.ultimoAcesso < hoje.minusYears(2)) {
            contas++
            c.copy(email = "anon-${c.id}@invalid")
        } else c
    }
    println("retenção: $enderecos endereço, $contas conta")
    println("pedido 2 segue: ${pedidos[1].valor} reais, " +
        clientes[1].email)
}
```

```output
retenção: 1 endereço, 1 conta
pedido 2 segue: 55 reais, anon-42@invalid
```

```notes
26 = "O prazo vem da política de retenção, não do gosto do dev: 90 dias depois da entrega."
32 = "Cliente inativo há 2 anos vira anon-42@invalid. O pedido e o valor ficam para a contabilidade."
```

```csharp name=Retencao.cs
var hoje = new DateOnly(2026, 11, 12);
List<Pedido> pedidos =
[
    new(1, 41, 80, "Rua A, 10", "1199-0001",
        new DateOnly(2026, 11, 1)),
    new(2, 42, 55, "Rua B, 20", "1199-0002",
        new DateOnly(2024, 3, 9)),
];
List<Cliente> clientes =
[
    new(41, "ana@pix.com", new DateOnly(2026, 10, 1)),
    new(42, "bia@pix.com", new DateOnly(2024, 3, 9)),
];

int enderecos = 0, contas = 0;
for (var i = 0; i < pedidos.Count; i++)
{
    var o = pedidos[i];
    if (o.Endereco is not null
        && o.Entrega < hoje.AddDays(-90))
    {
        pedidos[i] = o with { Endereco = null, Telefone = null };
        enderecos++;
    }
}
for (var i = 0; i < clientes.Count; i++)
{
    var c = clientes[i];
    if (c.UltimoAcesso < hoje.AddYears(-2))
    {
        clientes[i] = c with { Email = $"anon-{c.Id}@invalid" };
        contas++;
    }
}

Console.WriteLine(
    $"retenção: {enderecos} endereço, {contas} conta");
Console.WriteLine($"pedido 2 segue: {pedidos[1].Valor} reais, "
    + clientes[1].Email);

record Pedido(int Id, int ClienteId, int Valor,
    string? Endereco, string? Telefone, DateOnly Entrega);

record Cliente(int Id, string Email, DateOnly UltimoAcesso);
```

```output
retenção: 1 endereço, 1 conta
pedido 2 segue: 55 reais, anon-42@invalid
```

```notes
20 = "O prazo vem da política de retenção, não do gosto do dev: 90 dias depois da entrega."
31 = "Cliente inativo há 2 anos vira anon-42@invalid. O pedido e o valor ficam para a contabilidade."
```

```panel
kind = "list"
title = "No Spring Boot"
items = [
  "`@Scheduled(cron = \"0 0 3 * * *\")` num método de um `@Component`, e `@EnableScheduling` numa `@Configuration`.",
  "Dentro de `@Transactional`, o SQL (Structured Query Language, Linguagem de Consulta Estruturada) da política: `UPDATE pedidos SET endereco_entrega = NULL ...`.",
  "O inventário vive no banco: `COMMENT ON COLUMN clientes.email IS 'pessoal; base: contrato; retenção: 2 anos'`.",
]
```

```panel
kind = "list"
track = "csharp"
title = "No ASP.NET Core"
items = [
  "Um `BackgroundService`, registrado com `AddHostedService`, roda a política a cada tique de um `PeriodicTimer`. Ele abre um escopo por rodada para obter o `DbContext`.",
  "No EF Core (Entity Framework Core), `ExecuteUpdateAsync` escreve a política como um só `UPDATE`, sem carregar as linhas.",
  "`HasComment(\"pessoal; base: contrato; retenção: 2 anos\")` numa coluna leva o inventário ao banco, pela migração.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Apagar em todo lugar

- O titular pede acesso, apagamento e portabilidade; a resposta vem em até 1 mês.
- O difícil é "todo": começo pelo inventário de onde o dado mora e apago ou anonimizo, menos o que a lei obriga a guardar.
- Backup não se edita: reaplico a lista de apagados, ou destruo a chave do titular.

## ideia.md

```md
# Apagar é achar todas as cópias
- O titular pede **acesso** (uma cópia), **apagamento** e **portabilidade**. A resposta vem em até 1 mês, prorrogável.
- O difícil é a palavra **todo**. Comece pelo inventário de onde o dado mora.
- Exceção do art. 17(3): fica só o que a lei obriga, como a nota fiscal. Nunca `DELETE` do cliente com `ON DELETE CASCADE`.
- Três técnicas: **não espalhar** (eventos e logs levam o id), **pseudonimizar** o que precisa de id estável, **cifrar por titular** o que não se edita.
- **Crypto-shredding**: destruir a chave do titular deixa todas as cópias ilegíveis. A chave mora num KMS (Key Management Service, Serviço de Gerenciamento de Chaves), longe do backup.
```

```notes
4 = "O cascade levaria junto pedidos e notas fiscais, que a lei manda guardar."
```

```panel
kind = "table"
title = "Onde o dado mora e como apagar"
header = ["Onde", "Como"]
rows = [
  ["Banco", "apagar ou anonimizar, menos o exigido por lei"],
  ["Logs", "não logar e-mail nem CPF"],
  ["Kafka", "evento só com id; tombstone na chave"],
  ["Cache e busca", "evento de titular apagado"],
  ["Backups", "crypto-shredding, ou reaplicar os apagamentos no restore"],
  ["Operadores", "propagar o pedido; o contrato prevê"],
]
```

```panel
kind = "flow"
title = "Um pedido, vários destinos"
steps = [
  "Pedido de apagamento",
  "Evento TitularApagado",
  "Cache",
  "Busca",
  "Warehouse",
  "Operadores",
]
```

## incidente-restore.log

{{quiz:c3-incident-1}}

## ApagamentoComChave.java

```java
import java.security.SecureRandom;
import java.util.*;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

public class ApagamentoComChave {
    // uma chave por titular; em produção, no KMS,
    // longe do banco e dos backups
    static final Map<String, SecretKey> chaves =
        new HashMap<>();
    static final SecureRandom RANDOM =
        new SecureRandom();

    record Cifrado(byte[] iv, byte[] dados) {}

    static Cifrado cifrar(String id, String texto)
            throws Exception {
        SecretKey k = chaves.computeIfAbsent(id,
            x -> novaChave());
        byte[] iv = new byte[12];
        RANDOM.nextBytes(iv); // IV novo a cada cifra
        Cipher c = Cipher.getInstance(
            "AES/GCM/NoPadding");
        c.init(Cipher.ENCRYPT_MODE, k,
            new GCMParameterSpec(128, iv));
        return new Cifrado(iv,
            c.doFinal(texto.getBytes()));
    }

    static String decifrar(String id, Cifrado x)
            throws Exception {
        SecretKey k = chaves.get(id);
        if (k == null) return "(ilegível: sem chave)";
        Cipher c = Cipher.getInstance(
            "AES/GCM/NoPadding");
        c.init(Cipher.DECRYPT_MODE, k,
            new GCMParameterSpec(128, x.iv()));
        return new String(c.doFinal(x.dados()));
    }

    static SecretKey novaChave() {
        try {
            var g = KeyGenerator.getInstance("AES");
            g.init(256);
            return g.generateKey();
        } catch (Exception e) {
            throw new IllegalStateException(e);
        }
    }

    public static void main(String[] a)
            throws Exception {
        Cifrado banco = cifrar("cliente-42",
            "Ana Souza, 123.456.789-09");
        Cifrado backup = new Cifrado(
            banco.iv().clone(), banco.dados().clone());
        System.out.println("antes, backup: "
            + decifrar("cliente-42", backup));
        chaves.remove("cliente-42");
        System.out.println("depois, banco: "
            + decifrar("cliente-42", banco));
        System.out.println("depois, backup: "
            + decifrar("cliente-42", backup));
        System.out.println("bytes no backup: "
            + backup.dados().length);
    }
}
```

```output
antes, backup: Ana Souza, 123.456.789-09
depois, banco: (ilegível: sem chave)
depois, backup: (ilegível: sem chave)
bytes no backup: 41
```

```notes
11 = "A chave do titular fica no KMS, separada do banco e dos backups."
23 = "IV novo a cada cifra: o AES (Advanced Encryption Standard, Padrão de Criptografia Avançada) com GCM (Galois/Counter Mode, Modo Galois/Contador) exige."
61 = "Remove a chave, não mexe no backup. As cópias viram bytes sem sentido."
```

```python name=apagamento_com_chave.py
import hmac
import secrets
from hashlib import sha256, shake_256

# uma chave por titular; em produção, no KMS,
# longe do banco e dos backups
chaves: dict[str, bytes] = {}


# cifra de brinquedo: a biblioteca padrão não tem AES
def xor(chave: bytes, nonce: bytes, dados: bytes) -> bytes:
    fluxo = shake_256(chave + nonce).digest(len(dados))
    return bytes(a ^ b for a, b in zip(dados, fluxo))


def cifrar(quem: str, texto: str) -> tuple[bytes, bytes]:
    chave = chaves.setdefault(quem, secrets.token_bytes(32))
    nonce = secrets.token_bytes(12)  # novo a cada vez
    corpo = xor(chave, nonce, texto.encode())
    selo = hmac.digest(chave, nonce + corpo, sha256)[:16]
    return nonce, corpo + selo


def decifrar(quem: str, cifrado: tuple[bytes, bytes]) -> str:
    chave = chaves.get(quem)
    if chave is None:
        return "(ilegível: sem chave)"
    nonce, dados = cifrado
    corpo, selo = dados[:-16], dados[-16:]
    esperado = hmac.digest(chave, nonce + corpo, sha256)[:16]
    if not hmac.compare_digest(selo, esperado):
        raise ValueError("os dados foram alterados")
    return xor(chave, nonce, corpo).decode()


banco = cifrar("cliente-42", "Ana Souza, 123.456.789-09")
backup = tuple(banco)
print("antes, backup:", decifrar("cliente-42", backup))
del chaves["cliente-42"]
print("depois, banco:", decifrar("cliente-42", banco))
print("depois, backup:", decifrar("cliente-42", backup))
print("bytes no backup:", len(backup[1]))
```

```output
antes, backup: Ana Souza, 123.456.789-09
depois, banco: (ilegível: sem chave)
depois, backup: (ilegível: sem chave)
bytes no backup: 41
```

```notes
7 = "A chave do titular fica no KMS, longe do banco e dos backups."
11 = "Cifra de brinquedo porque a biblioteca padrão não tem AES. No código de verdade, use o `AESGCM` do pacote `cryptography` e nunca invente cifra."
39 = "Apaga a chave e não toca no backup. As cópias viram bytes sem sentido."
```

```go name=apagamento_com_chave.go
package main

import (
	"bytes"
	"crypto/aes"
	"crypto/cipher"
	"crypto/rand"
	"fmt"
)

// uma chave por titular; em produção, no KMS,
// longe do banco e dos backups
var chaves = map[string][]byte{}

type Cifrado struct{ iv, dados []byte }

func novaCifra(k []byte) cipher.AEAD {
	bloco, err := aes.NewCipher(k)
	if err != nil {
		panic(err)
	}
	gcm, err := cipher.NewGCM(bloco)
	if err != nil {
		panic(err)
	}
	return gcm
}

func cifrar(id, texto string) Cifrado {
	k, ok := chaves[id]
	if !ok {
		k = make([]byte, 32)
		rand.Read(k)
		chaves[id] = k
	}
	iv := make([]byte, 12)
	rand.Read(iv) // IV novo a cada cifra
	return Cifrado{iv, novaCifra(k).Seal(nil, iv, []byte(texto), nil)}
}

func decifrar(id string, x Cifrado) string {
	k, ok := chaves[id]
	if !ok {
		return "(ilegível: sem chave)"
	}
	claro, err := novaCifra(k).Open(nil, x.iv, x.dados, nil)
	if err != nil {
		panic(err)
	}
	return string(claro)
}

func main() {
	banco := cifrar("cliente-42", "Ana Souza, 123.456.789-09")
	backup := Cifrado{bytes.Clone(banco.iv), bytes.Clone(banco.dados)}
	fmt.Println("antes, backup:", decifrar("cliente-42", backup))
	delete(chaves, "cliente-42")
	fmt.Println("depois, banco:", decifrar("cliente-42", banco))
	fmt.Println("depois, backup:", decifrar("cliente-42", backup))
	fmt.Println("bytes no backup:", len(backup.dados))
}
```

```output
antes, backup: Ana Souza, 123.456.789-09
depois, banco: (ilegível: sem chave)
depois, backup: (ilegível: sem chave)
bytes no backup: 41
```

```notes
13 = "A chave do titular fica no KMS, separada do banco e dos backups."
37 = "IV novo a cada cifra: o AES (Advanced Encryption Standard, Padrão de Criptografia Avançada) com GCM (Galois/Counter Mode, Modo Galois/Contador) exige."
57 = "Remove a chave, não mexe no backup. As cópias viram bytes sem sentido."
```

```typescript name=apagamento-com-chave.ts
import {
  createCipheriv, createDecipheriv, randomBytes,
} from "node:crypto";

// uma chave por titular; em produção, no KMS,
// longe do banco e dos backups
const chaves = new Map<string, Buffer>();

type Cifrado = { iv: Buffer; dados: Buffer };

function cifrar(id: string, texto: string): Cifrado {
  let k = chaves.get(id);
  if (!k) chaves.set(id, k = randomBytes(32));
  const iv = randomBytes(12); // IV novo a cada cifra
  const c = createCipheriv("aes-256-gcm", k, iv);
  // o tag de 16 bytes vai no fim dos dados
  const dados = Buffer.concat(
    [c.update(texto), c.final(), c.getAuthTag()]);
  return { iv, dados };
}

function decifrar(id: string, x: Cifrado): string {
  const k = chaves.get(id);
  if (!k) return "(ilegível: sem chave)";
  const d = createDecipheriv("aes-256-gcm", k, x.iv,
    { authTagLength: 16 });
  d.setAuthTag(x.dados.subarray(-16));
  return d.update(x.dados.subarray(0, -16), undefined, "utf8")
    + d.final("utf8");
}

const banco = cifrar("cliente-42", "Ana Souza, 123.456.789-09");
const backup = {
  iv: Buffer.from(banco.iv), dados: Buffer.from(banco.dados),
};
console.log("antes, backup:", decifrar("cliente-42", backup));
chaves.delete("cliente-42");
console.log("depois, banco:", decifrar("cliente-42", banco));
console.log("depois, backup:", decifrar("cliente-42", backup));
console.log("bytes no backup:", backup.dados.length);
```

```output
antes, backup: Ana Souza, 123.456.789-09
depois, banco: (ilegível: sem chave)
depois, backup: (ilegível: sem chave)
bytes no backup: 41
```

```notes
7 = "A chave do titular fica no KMS, separada do banco e dos backups."
14 = "IV novo a cada cifra: o AES (Advanced Encryption Standard, Padrão de Criptografia Avançada) com GCM (Galois/Counter Mode, Modo Galois/Contador) exige."
37 = "Remove a chave, não mexe no backup. As cópias viram bytes sem sentido."
```

```kotlin name=apagamento_com_chave.kt
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

// uma chave por titular; em produção, no KMS,
// longe do banco e dos backups
val chaves = mutableMapOf<String, SecretKey>()
val random = SecureRandom()

class Cifrado(val iv: ByteArray, val dados: ByteArray)

fun novaChave(): SecretKey = KeyGenerator.getInstance("AES")
    .apply { init(256) }
    .generateKey()

fun gcm(mode: Int, k: SecretKey, iv: ByteArray): Cipher {
    val c = Cipher.getInstance("AES/GCM/NoPadding")
    c.init(mode, k, GCMParameterSpec(128, iv))
    return c
}

fun cifrar(id: String, texto: String): Cifrado {
    val k = chaves.getOrPut(id) { novaChave() }
    val iv = ByteArray(12)
    random.nextBytes(iv) // IV novo a cada cifra
    val c = gcm(Cipher.ENCRYPT_MODE, k, iv)
    return Cifrado(iv, c.doFinal(texto.toByteArray()))
}

fun decifrar(id: String, x: Cifrado): String {
    val k = chaves[id] ?: return "(ilegível: sem chave)"
    val c = gcm(Cipher.DECRYPT_MODE, k, x.iv)
    return c.doFinal(x.dados).decodeToString()
}

fun main() {
    val banco = cifrar("cliente-42",
        "Ana Souza, 123.456.789-09")
    val backup = Cifrado(banco.iv.copyOf(), banco.dados.copyOf())
    println("antes, backup: " +
        decifrar("cliente-42", backup))
    chaves.remove("cliente-42")
    println("depois, banco: " +
        decifrar("cliente-42", banco))
    println("depois, backup: " +
        decifrar("cliente-42", backup))
    println("bytes no backup: ${backup.dados.size}")
}
```

```output
antes, backup: Ana Souza, 123.456.789-09
depois, banco: (ilegível: sem chave)
depois, backup: (ilegível: sem chave)
bytes no backup: 41
```

```notes
9 = "A chave do titular fica no KMS, separada do banco e dos backups."
27 = "IV novo a cada cifra: o AES (Advanced Encryption Standard, Padrão de Criptografia Avançada) com GCM (Galois/Counter Mode, Modo Galois/Contador) exige."
44 = "Remove a chave, não mexe no backup. As cópias viram bytes sem sentido."
```

```csharp name=ApagamentoComChave.cs
using System.Security.Cryptography;
using System.Text;

// uma chave por titular; em produção, no KMS,
// longe do banco e dos backups
var chaves = new Dictionary<string, byte[]>();

var banco = Cifrar("cliente-42",
    "Ana Souza, 123.456.789-09");
var backup = banco with
{
    Dados = [.. banco.Dados],
};
Console.WriteLine("antes, backup: "
    + Decifrar("cliente-42", backup));
chaves.Remove("cliente-42");
Console.WriteLine("depois, banco: "
    + Decifrar("cliente-42", banco));
Console.WriteLine("depois, backup: "
    + Decifrar("cliente-42", backup));
Console.WriteLine("bytes no backup: "
    + (backup.Dados.Length + backup.Tag.Length));

Cifrado Cifrar(string id, string texto)
{
    if (!chaves.TryGetValue(id, out var k))
        chaves[id] = k = RandomNumberGenerator.GetBytes(32);
    // nonce novo a cada cifra
    var nonce = RandomNumberGenerator.GetBytes(12);
    var claro = Encoding.UTF8.GetBytes(texto);
    var dados = new byte[claro.Length];
    var tag = new byte[16];
    using var aes = new AesGcm(k, tag.Length);
    aes.Encrypt(nonce, claro, dados, tag);
    return new(nonce, dados, tag);
}

string Decifrar(string id, Cifrado x)
{
    if (!chaves.TryGetValue(id, out var k))
        return "(ilegível: sem chave)";
    var claro = new byte[x.Dados.Length];
    using var aes = new AesGcm(k, x.Tag.Length);
    aes.Decrypt(x.Nonce, x.Dados, x.Tag, claro);
    return Encoding.UTF8.GetString(claro);
}

record Cifrado(byte[] Nonce, byte[] Dados, byte[] Tag);
```

```output
antes, backup: Ana Souza, 123.456.789-09
depois, banco: (ilegível: sem chave)
depois, backup: (ilegível: sem chave)
bytes no backup: 41
```

```notes
6 = "A chave do titular fica no KMS, separada do banco e dos backups."
29 = "Nonce novo a cada cifra: o AES (Advanced Encryption Standard, Padrão de Criptografia Avançada) com GCM (Galois/Counter Mode, Modo Galois/Contador) exige."
16 = "Remove a chave, não mexe no backup. As cópias viram bytes sem sentido."
```

# Vazou: o relógio e a fronteira

- Vazou com risco: aviso à autoridade em até 72 h corridas da ciência, fim de semana incluído.
- Todo vazamento é documentado, até o que não se notifica. O operador avisa o controlador sem demora.
- Dado que sai da UE precisa de adequação ou cláusulas-padrão; o melhor desenho é dados da UE em região da UE.

## ideia.md

```md
# O relógio e a fronteira
- Vazou com risco às pessoas: avise a **autoridade** sem demora e, se possível, em até **72 h corridas** da ciência (art. 33). Risco alto: avise também os titulares (art. 34).
- O **operador** avisa o controlador sem demora. **Todo** vazamento é documentado, até o que não se notifica.
- Dado que sai da UE precisa de mecanismo: decisão de adequação (EUA pelo DPF (Data Privacy Framework, Marco de Privacidade de Dados); Brasil desde 2026) ou SCC (Standard Contractual Clauses, Cláusulas Contratuais-Padrão).
- No desenho: dados da UE em região da UE e lista de operadores com país e garantia. A melhor transferência é a que não acontece.
```

```notes
4 = "Transferir sem mecanismo: até 20 milhões de euros ou 4%. Aviso de violação atrasado: até 10 milhões ou 2%."
```

```panel
kind = "table"
title = "GDPR e LGPD"
header = ["", "GDPR", "LGPD"]
rows = [
  ["Aviso de incidente", "72 h corridas", "ANPD (Autoridade Nacional de Proteção de Dados): 3 dias úteis"],
  ["Multa máxima", "20 milhões de euros ou 4% do faturamento mundial", "2% do faturamento no Brasil, até R$ 50 milhões por infração"],
]
```

## incidente-bucket.log

{{quiz:c4-incident-1}}

## Prazo.java

```java
import java.time.*;
import java.util.*;

public class Prazo {
    static ZonedDateTime diasUteis(ZonedDateTime t,
                                   int n) {
        while (n > 0) {
            t = t.plusDays(1);
            DayOfWeek d = t.getDayOfWeek();
            if (d != DayOfWeek.SATURDAY
                    && d != DayOfWeek.SUNDAY) n--;
        }
        return t;
    }

    public static void main(String[] a) {
        var ciencia = ZonedDateTime.of(2026, 11, 13,
            22, 0, 0, 0, ZoneId.of("Europe/Lisbon"));
        System.out.println("GDPR 72 h: "
            + ciencia.plusHours(72).toLocalDateTime());
        System.out.println("ANPD 3 dias úteis: "
            + diasUteis(ciencia, 3).toLocalDateTime());

        // IP externo e titular de cada GET no bucket
        var log = List.of("203.0.113.9 cli-7",
            "10.0.0.5 cli-7", "203.0.113.9 cli-9",
            "198.51.100.2 cli-7", "198.51.100.2 cli-12");
        var titulares = new TreeSet<String>();
        for (String l : log) {
            String[] p = l.split(" ");
            if (!p[0].startsWith("10."))
                titulares.add(p[1]);
        }
        System.out.println("titulares expostos: "
            + titulares.size() + " " + titulares);
    }
}
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 dias úteis: 2026-11-18T22:00
titulares expostos: 3 [cli-12, cli-7, cli-9]
```

```notes
20 = "Quando possível: se atrasar, notifica com as razões do atraso."
35 = "É essa contagem que decide se o risco é alto e se os titulares também são avisados."
```

```python name=prazo.py
from datetime import UTC, datetime, timedelta
from zoneinfo import ZoneInfo

SABADO = 5


def dias_uteis(t: datetime, n: int) -> datetime:
    while n > 0:
        t += timedelta(days=1)
        if t.weekday() < SABADO:
            n -= 1
    return t


fuso = ZoneInfo("Europe/Lisbon")
ciencia = datetime(2026, 11, 13, 22, 0, tzinfo=fuso)
# 72 horas corridas: soma em UTC, mostra no fuso local
vencimento = ciencia.astimezone(UTC) + timedelta(hours=72)
local = vencimento.astimezone(fuso)
print("GDPR 72 h:", f"{local:%Y-%m-%dT%H:%M}")
anpd = dias_uteis(ciencia, 3)
print("ANPD 3 dias úteis:", f"{anpd:%Y-%m-%dT%H:%M}")

# IP externo e titular de cada GET no bucket
log = ["203.0.113.9 cli-7", "10.0.0.5 cli-7",
       "203.0.113.9 cli-9", "198.51.100.2 cli-7",
       "198.51.100.2 cli-12"]
titulares = sorted({quem for ip, quem in map(str.split, log)
                   if not ip.startswith("10.")})
print("titulares expostos:", len(titulares),
      f"[{', '.join(titulares)}]")
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 dias úteis: 2026-11-18T22:00
titulares expostos: 3 [cli-12, cli-7, cli-9]
```

```notes
18 = "Somar em hora local erra 1 h no horário de verão; em UTC, não."
29 = "Esta contagem decide se o risco é alto e se os titulares também são avisados."
```

```go name=prazo.go
package main

import (
	"fmt"
	"maps"
	"slices"
	"strings"
	"time"
	_ "time/tzdata"
)

func diasUteis(t time.Time, n int) time.Time {
	for n > 0 {
		t = t.AddDate(0, 0, 1)
		d := t.Weekday()
		if d != time.Saturday && d != time.Sunday {
			n--
		}
	}
	return t
}

func main() {
	lisboa, err := time.LoadLocation("Europe/Lisbon")
	if err != nil {
		panic(err)
	}
	ciencia := time.Date(2026, 11, 13, 22, 0, 0, 0, lisboa)
	const formato = "2006-01-02T15:04"
	fmt.Println("GDPR 72 h:",
		ciencia.Add(72*time.Hour).Format(formato))
	fmt.Println("ANPD 3 dias úteis:",
		diasUteis(ciencia, 3).Format(formato))

	// IP externo e titular de cada GET no bucket
	log := []string{"203.0.113.9 cli-7",
		"10.0.0.5 cli-7", "203.0.113.9 cli-9",
		"198.51.100.2 cli-7", "198.51.100.2 cli-12"}
	titulares := map[string]bool{}
	for _, l := range log {
		ip, titular, _ := strings.Cut(l, " ")
		if !strings.HasPrefix(ip, "10.") {
			titulares[titular] = true
		}
	}
	lista := slices.Sorted(maps.Keys(titulares))
	fmt.Printf("titulares expostos: %d [%s]\n",
		len(lista), strings.Join(lista, ", "))
}
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 dias úteis: 2026-11-18T22:00
titulares expostos: 3 [cli-12, cli-7, cli-9]
```

```notes
9 = "Fusos embutidos: o LoadLocation sempre funciona."
30 = "Atrasou? Notifica com os motivos."
47 = "A contagem decide o risco e o aviso aos titulares."
```

```typescript name=prazo.ts
function diasUteis(t: Temporal.ZonedDateTime,
    n: number): Temporal.ZonedDateTime {
  while (n > 0) {
    t = t.add({ days: 1 });
    if (t.dayOfWeek < 6) n--; // 6 é sábado, 7 é domingo
  }
  return t;
}

const hora = (t: Temporal.ZonedDateTime): string =>
  t.toPlainDateTime().toString({ smallestUnit: "minute" });

const ciencia = Temporal.ZonedDateTime.from(
  "2026-11-13T22:00[Europe/Lisbon]");
console.log("GDPR 72 h:", hora(ciencia.add({ hours: 72 })));
console.log("ANPD 3 dias úteis:",
  hora(diasUteis(ciencia, 3)));

// IP externo e titular de cada GET no bucket
const log = ["203.0.113.9 cli-7",
  "10.0.0.5 cli-7", "203.0.113.9 cli-9",
  "198.51.100.2 cli-7", "198.51.100.2 cli-12"];
const titulares = new Set<string>();
for (const l of log) {
  const [ip, titular] = l.split(" ");
  if (!ip.startsWith("10.")) titulares.add(titular);
}
const lista = [...titulares].sort();
console.log(`titulares expostos: ${lista.length}`
  + ` [${lista.join(", ")}]`);
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 dias úteis: 2026-11-18T22:00
titulares expostos: 3 [cli-12, cli-7, cli-9]
```

```notes
14 = "`Temporal` vem no Node 26, sem biblioteca; o fuso vai dentro do texto."
15 = "Atrasou? Notifica com os motivos."
28 = "A contagem decide o risco e o aviso aos titulares."
```

```kotlin name=prazo.kt
import java.time.DayOfWeek
import java.time.ZoneId
import java.time.ZonedDateTime

fun diasUteis(t: ZonedDateTime, n: Int): ZonedDateTime =
    generateSequence(t.plusDays(1)) { it.plusDays(1) }
        .filter {
            it.dayOfWeek != DayOfWeek.SATURDAY &&
                it.dayOfWeek != DayOfWeek.SUNDAY
        }
        .elementAt(n - 1)

fun main() {
    val ciencia = ZonedDateTime.of(2026, 11, 13,
        22, 0, 0, 0, ZoneId.of("Europe/Lisbon"))
    println("GDPR 72 h: " +
        ciencia.plusHours(72).toLocalDateTime())
    println("ANPD 3 dias úteis: " +
        diasUteis(ciencia, 3).toLocalDateTime())

    // IP externo e titular de cada GET no bucket
    val log = listOf("203.0.113.9 cli-7",
        "10.0.0.5 cli-7", "203.0.113.9 cli-9",
        "198.51.100.2 cli-7", "198.51.100.2 cli-12")
    val titulares = log.map { it.split(" ") }
        .filterNot { (ip, _) -> ip.startsWith("10.") }
        .map { (_, titular) -> titular }
        .toSortedSet()
    println("titulares expostos: " +
        "${titulares.size} $titulares")
}
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 dias úteis: 2026-11-18T22:00
titulares expostos: 3 [cli-12, cli-7, cli-9]
```

```notes
17 = "Quando possível: se atrasar, notifica com as razões do atraso."
30 = "É essa contagem que decide se o risco é alto e se os titulares também são avisados."
```

```csharp name=Prazo.cs
using System.Globalization;

var lisboa = TimeZoneInfo.FindSystemTimeZoneById(
    "Europe/Lisbon");
var local = new DateTime(2026, 11, 13, 22, 0, 0);
var ciencia = new DateTimeOffset(
    local, lisboa.GetUtcOffset(local));

var limite = TimeZoneInfo.ConvertTime(
    ciencia.AddHours(72), lisboa);
Console.WriteLine("GDPR 72 h: " + Formatar(limite.DateTime));
Console.WriteLine("ANPD 3 dias úteis: "
    + Formatar(DiasUteis(local, 3)));

// IP externo e titular de cada GET no bucket
string[] log = ["203.0.113.9 cli-7",
    "10.0.0.5 cli-7", "203.0.113.9 cli-9",
    "198.51.100.2 cli-7", "198.51.100.2 cli-12"];
var titulares = new SortedSet<string>(StringComparer.Ordinal);
foreach (var linha in log)
{
    var p = linha.Split(' ');
    if (!p[0].StartsWith("10."))
        titulares.Add(p[1]);
}
Console.WriteLine($"titulares expostos: {titulares.Count} "
    + $"[{string.Join(", ", titulares)}]");

static DateTime DiasUteis(DateTime t, int n)
{
    while (n > 0)
    {
        t = t.AddDays(1);
        if (t.DayOfWeek is not (DayOfWeek.Saturday
            or DayOfWeek.Sunday)) n--;
    }
    return t;
}

static string Formatar(DateTime t) => t.ToString(
    "yyyy-MM-ddTHH:mm", CultureInfo.InvariantCulture);
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 dias úteis: 2026-11-18T22:00
titulares expostos: 3 [cli-12, cli-7, cli-9]
```

```notes
10 = "Quando possível: se atrasar, notifica com as razões do atraso."
24 = "É essa contagem que decide se o risco é alto e se os titulares também são avisados."
```

# Mais fundo: o que o entrevistador cava

- Decisão só automatizada com efeito significativo exige base e salvaguardas; carimbo de analista não vale.
- Gerar o score já pode ser a decisão (SCHUFA): preciso explicar os fatores.
- Acesso remoto de fora da UE é transferência; DPF pode cair, e SCC no contrato é o plano B.

## incidente-score.txt

{{quiz:c5-incident-1}}

## transferencias.md

```md
# Transferir é mais que contrato
- Logs com e-mail para um SaaS nos EUA têm **duas camadas**: contrato de operador, com lista de suboperadores, e mecanismo de transferência (DPF ou SCC).
- O DPF pode cair: o Privacy Shield caiu no Schrems II (2020), e o DPF foi mantido em 2025, com recurso. **SCC no contrato é o plano B barato.**
- Região da UE não resolve se o suporte acessa de fora: **acesso remoto é transferência**.
- O DPIA vem antes de lançar tratamento de alto risco; todo tratamento entra no registro de atividades (art. 30). Os dois dependem de fluxos e campos que só a engenharia sabe.
```

```notes
5 = "O COMMENT ON COLUMN do capítulo 2 é a matéria-prima do registro."
```

```panel
kind = "table"
title = "Camada e o que é preciso"
header = ["Camada", "Preciso de"]
rows = [
  ["Contrato (art. 28)", "lista de suboperadores e direito de se opor"],
  ["Transferência", "DPF, se certificado; senão SCC"],
  ["O que sai", "remover ou pseudonimizar o e-mail antes"],
]
```

## incidente-plantao.log

{{quiz:c5-incident-2}}
