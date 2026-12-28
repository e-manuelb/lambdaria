+++
title = "Git por dentro"
npc = "Dona Quilha"
hello = [
  "Todo casco que sai daqui leva um número gravado a fogo.",
  "Mudou um rebite, muda o número. E o número do casco anterior entra na conta.",
]
after = "Etiqueta se mexe à vontade. Casco gravado, ninguém regrava."

[techniques.force-with-lease]
name = "Force-with-lease, nunca force"
desc = "Se precisar forçar um push, use --force-with-lease: ele recusa se o remoto tem commits que você não viu."

[techniques.revert-on-main]
name = "Revert no que é público"
desc = "Para desfazer um commit que já está em main, git revert cria o commit inverso; reset fica para o que ninguém baixou."

[techniques.reflog-rescue]
name = "Resgate pelo reflog"
desc = "Commit \"perdido\" com reset --hard ou branch -D continua no repositório e volta pelo reflog do HEAD, até a coleta de lixo."
+++

# Fotos com nome de hash

- Commit é uma foto do projeto inteiro: tree, pai, autor e mensagem. O diff é calculado na hora.
- O nome de todo objeto é o SHA-1 do conteúdo: conteúdo igual, mesmo blob; um byte a mais, outro nome.
- O hash do pai entra no commit. Mudar um commit antigo muda todos os seguintes: reescrever é criar commits novos.
- Cada clone tem o banco inteiro, então commit, log e diff funcionam sem rede.

## ideia.md

```md
# Um commit é uma foto com nome de hash
- **Blob**: o conteúdo de um arquivo, sem nome.
- **Tree**: uma pasta, com nomes apontando para blobs ou trees.
- **Commit**: a tree da raiz + o pai + autor, data e mensagem.
- O nome de cada objeto é o **SHA-1** (Secure Hash Algorithm 1, Algoritmo de Hash Seguro 1) do próprio conteúdo.
- Cada **clone** tem o banco inteiro: commit, log e diff funcionam sem rede.
```

```notes
6 = "O GitHub é só o clone que o time tratou como oficial. Por isso o reflog é local e um segredo enviado já vazou."
```

```panel
kind = "table"
title = "Os três objetos do exemplo a seguir"
caption = "`git hash-object README.md` dá o mesmo `6306f476`."
header = ["Objeto", "Guarda", "Hash real"]
rows = [
  ["blob", "`Cobrança via Pix`", "`6306f476`"],
  ["tree", "`README.md` aponta para o blob", "`b5c4609b`"],
  ["commit", "tree + autor + mensagem", "`ff58d21c`"],
]
```

## ObjetosDoGit.java

```java
import java.io.ByteArrayOutputStream;
import java.security.MessageDigest;
import java.util.HexFormat;

public class ObjetosDoGit {
    // nome = SHA-1 de "tipo tamanho\0conteudo"
    static byte[] sha1(String tipo, byte[] c)
            throws Exception {
        var b = new ByteArrayOutputStream();
        b.write((tipo + " " + c.length + "\0")
            .getBytes());
        b.write(c);
        return MessageDigest.getInstance("SHA-1")
            .digest(b.toByteArray());
    }

    static String hex(byte[] b) {
        return HexFormat.of().formatHex(b);
    }

    static String commit(String tree, String pai,
            String msg) throws Exception {
        var quem = "Ana Souza <ana@exemplo.com.br>"
            + " 1700000000 -0300";
        var t = "tree " + tree + "\n"
            + (pai == null ? ""
                : "parent " + pai + "\n")
            + "author " + quem + "\n"
            + "committer " + quem + "\n"
            + "\n" + msg + "\n";
        return hex(sha1("commit", t.getBytes()));
    }

    public static void main(String[] a)
            throws Exception {
        var blob = sha1("blob",
            "Cobrança via Pix\n".getBytes());
        var t = new ByteArrayOutputStream();
        t.write("100644 README.md\0".getBytes());
        t.write(blob); // hash em binário, não hex
        var tree = hex(sha1("tree", t.toByteArray()));
        var raiz = commit(tree, null, "Primeiro commit");
        System.out.println("blob   " + hex(blob));
        System.out.println("tree   " + tree);
        System.out.println("commit " + raiz);

        var outra = commit(tree, null, "Primeiro!");
        var c = commit(tree, raiz, "C");
        var c2 = commit(tree, outra, "C");
        System.out.println("C  " + c);
        System.out.println("C' " + c2);
        System.out.println("C igual a C'? "
            + c.equals(c2));
    }
}
```

```output
blob   6306f476d441c232a5a9866b76b1da96a1f58abc
tree   b5c4609b6569dc672b0099d5a1ce7da18ccfa160
commit ff58d21c913bf6fc4bb6b80bb0a56fe08aa8dc67
C  5ff9f5ac00f2f15182da1e22a46479476a1e3658
C' cdf1c44480c2bf0fdb9a2d0c73c4e5ccd96817b2
C igual a C'? false
```

```notes
6 = "É isso que `git hash-object` calcula: o tipo, o tamanho, um byte zero e o conteúdo."
27 = "Aqui nasce a cascata: o hash do pai é texto dentro do commit. Pai novo, hash novo."
40 = "Na tree o hash entra em binário, 20 bytes, não em hexadecimal."
52 = "Mesma tree, mesma mensagem, pais diferentes: commits diferentes. É o que o rebase faz."
```

```kotlin name=objetos_do_git.kt
import java.security.MessageDigest

// nome = SHA-1 de "tipo tamanho\u0000conteudo"
fun sha1(tipo: String, c: ByteArray): ByteArray {
    val cabecalho = "$tipo ${c.size}\u0000"
    return MessageDigest.getInstance("SHA-1")
        .digest(cabecalho.toByteArray() + c)
}

fun commit(tree: String, pai: String?,
        msg: String): String {
    val quem = "Ana Souza <ana@exemplo.com.br>" +
        " 1700000000 -0300"
    val t = buildString {
        append("tree $tree\n")
        if (pai != null) append("parent $pai\n")
        append("author $quem\n")
        append("committer $quem\n")
        append("\n$msg\n")
    }
    return sha1("commit", t.toByteArray()).toHexString()
}

fun main() {
    val blob = sha1("blob",
        "Cobrança via Pix\n".toByteArray())
    val entrada = "100644 README.md\u0000".toByteArray() +
        blob // hash em binário, não hex
    val tree = sha1("tree", entrada).toHexString()
    val raiz = commit(tree, null, "Primeiro commit")
    println("blob   ${blob.toHexString()}")
    println("tree   $tree")
    println("commit $raiz")

    val outra = commit(tree, null, "Primeiro!")
    val c = commit(tree, raiz, "C")
    val c2 = commit(tree, outra, "C")
    println("C  $c")
    println("C' $c2")
    println("C igual a C'? ${c == c2}")
}
```

```output
blob   6306f476d441c232a5a9866b76b1da96a1f58abc
tree   b5c4609b6569dc672b0099d5a1ce7da18ccfa160
commit ff58d21c913bf6fc4bb6b80bb0a56fe08aa8dc67
C  5ff9f5ac00f2f15182da1e22a46479476a1e3658
C' cdf1c44480c2bf0fdb9a2d0c73c4e5ccd96817b2
C igual a C'? false
```

```notes
5 = "É isso que `git hash-object` calcula: o tipo, o tamanho, um byte zero e o conteúdo."
16 = "Aqui nasce a cascata: o hash do pai é texto dentro do commit. Pai novo, hash novo."
28 = "Na tree o hash entra em binário, 20 bytes, não em hexadecimal."
35 = "Mesma tree, mesma mensagem, pais diferentes: commits diferentes. É o que o rebase faz."
```

```python name=objetos_do_git.py
from hashlib import sha1


def nome_de(tipo: str, corpo: bytes) -> str:
    # nome = SHA-1 de "tipo tamanho\0conteúdo"
    cabecalho = f"{tipo} {len(corpo)}\0".encode()
    return sha1(cabecalho + corpo).hexdigest()


def commit(tree: str, pai: str | None, msg: str) -> str:
    quem = "Ana Souza <ana@exemplo.com.br> 1700000000 -0300"
    pais = f"parent {pai}\n" if pai else ""
    texto = (f"tree {tree}\n{pais}"
             f"author {quem}\ncommitter {quem}\n"
             f"\n{msg}\n")
    return nome_de("commit", texto.encode())


blob = nome_de("blob", "Cobrança via Pix\n".encode())
# na tree: os 20 bytes crus do blob, não o texto hex
entrada = b"100644 README.md\0" + bytes.fromhex(blob)
tree = nome_de("tree", entrada)
raiz = commit(tree, None, "Primeiro commit")
print("blob  ", blob)
print("tree  ", tree)
print("commit", raiz)

outra = commit(tree, None, "Primeiro!")
c = commit(tree, raiz, "C")
c2 = commit(tree, outra, "C")
print("C ", c)
print("C'", c2)
print("C igual a C'?", c == c2)
```

```output
blob   6306f476d441c232a5a9866b76b1da96a1f58abc
tree   b5c4609b6569dc672b0099d5a1ce7da18ccfa160
commit ff58d21c913bf6fc4bb6b80bb0a56fe08aa8dc67
C  5ff9f5ac00f2f15182da1e22a46479476a1e3658
C' cdf1c44480c2bf0fdb9a2d0c73c4e5ccd96817b2
C igual a C'? False
```

```notes
6 = "É isso que `git hash-object` calcula: o tipo, o tamanho, um byte zero e o conteúdo."
12 = "Aqui nasce a cascata: o hash do pai é texto dentro do commit. Pai novo, hash novo."
21 = "Na tree o hash entra em binário, 20 bytes, não em hexadecimal."
30 = "Mesma tree, mesma mensagem, pais diferentes: commits diferentes. É o que o rebase faz."
```

```go name=objetos_do_git.go
package main

import (
	"crypto/sha1"
	"fmt"
)

// nome = SHA-1 de "tipo tamanho\0conteúdo"
func nomeDoObjeto(tipo string, corpo []byte) [sha1.Size]byte {
	cabecalho := fmt.Sprintf("%s %d\x00", tipo, len(corpo))
	return sha1.Sum(append([]byte(cabecalho), corpo...))
}

func commit(tree, pai, msg string) string {
	quem := "Ana Souza <ana@exemplo.com.br> 1700000000 -0300"
	texto := "tree " + tree + "\n"
	if pai != "" {
		texto += "parent " + pai + "\n"
	}
	texto += "author " + quem + "\ncommitter " + quem +
		"\n\n" + msg + "\n"
	return fmt.Sprintf("%x", nomeDoObjeto("commit", []byte(texto)))
}

func main() {
	blob := nomeDoObjeto("blob", []byte("Cobrança via Pix\n"))
	// na tree: os 20 bytes binários, não em hexadecimal
	entrada := append([]byte("100644 README.md\x00"), blob[:]...)
	tree := fmt.Sprintf("%x", nomeDoObjeto("tree", entrada))
	raiz := commit(tree, "", "Primeiro commit")
	fmt.Printf("blob   %x\n", blob)
	fmt.Println("tree  ", tree)
	fmt.Println("commit", raiz)

	outra := commit(tree, "", "Primeiro!")
	c := commit(tree, raiz, "C")
	c2 := commit(tree, outra, "C")
	fmt.Println("C ", c)
	fmt.Println("C'", c2)
	fmt.Println("C igual a C'?", c == c2)
}
```

```output
blob   6306f476d441c232a5a9866b76b1da96a1f58abc
tree   b5c4609b6569dc672b0099d5a1ce7da18ccfa160
commit ff58d21c913bf6fc4bb6b80bb0a56fe08aa8dc67
C  5ff9f5ac00f2f15182da1e22a46479476a1e3658
C' cdf1c44480c2bf0fdb9a2d0c73c4e5ccd96817b2
C igual a C'? false
```

```notes
10 = "É isso que `git hash-object` calcula: o tipo, o tamanho, um byte zero e o conteúdo."
18 = "Aqui nasce a cascata: o hash do pai é texto dentro do commit. Pai novo, hash novo."
28 = "Na tree o hash entra em binário, 20 bytes, não em hexadecimal."
37 = "Mesma tree, mesma mensagem, pais diferentes: commits diferentes. É o que o rebase faz."
```

```typescript name=objetos-do-git.ts
import { createHash } from "node:crypto";

// nome = SHA-1 de "tipo tamanho\0conteudo"
function nomeDe(tipo: string, corpo: Buffer): Buffer {
  const cabecalho = Buffer.from(`${tipo} ${corpo.length}\0`);
  return createHash("sha1").update(cabecalho).update(corpo).digest();
}

function commit(tree: string, pai: string | null, msg: string) {
  const quem = "Ana Souza <ana@exemplo.com.br> 1700000000 -0300";
  const acima = pai ? `parent ${pai}\n` : "";
  const texto = `tree ${tree}\n${acima}`
    + `author ${quem}\ncommitter ${quem}\n`
    + `\n${msg}\n`;
  return nomeDe("commit", Buffer.from(texto)).toString("hex");
}

const blob = nomeDe("blob", Buffer.from("Cobrança via Pix\n"));
// na tree: os 20 bytes crus do blob, não texto hex
const entrada = Buffer.concat([Buffer.from("100644 README.md\0"), blob]);
const tree = nomeDe("tree", entrada).toString("hex");
const raiz = commit(tree, null, "Primeiro commit");
console.log("blob  ", blob.toString("hex"));
console.log("tree  ", tree);
console.log("commit", raiz);

const outra = commit(tree, null, "Primeiro!");
const c = commit(tree, raiz, "C");
const c2 = commit(tree, outra, "C");
console.log("C ", c);
console.log("C'", c2);
console.log("C igual a C'?", c === c2);
```

```output
blob   6306f476d441c232a5a9866b76b1da96a1f58abc
tree   b5c4609b6569dc672b0099d5a1ce7da18ccfa160
commit ff58d21c913bf6fc4bb6b80bb0a56fe08aa8dc67
C  5ff9f5ac00f2f15182da1e22a46479476a1e3658
C' cdf1c44480c2bf0fdb9a2d0c73c4e5ccd96817b2
C igual a C'? false
```

```notes
3 = "É isso que `git hash-object` calcula: o tipo, o tamanho, um byte zero e o conteúdo."
11 = "Aqui nasce a cascata: o hash do pai é texto dentro do commit. Pai novo, hash novo."
19 = "Na tree o hash entra em binário, 20 bytes, não em hexadecimal."
29 = "Mesma tree, mesma mensagem, pais diferentes: commits diferentes. É o que o rebase faz."
```

```cpp name=objetos_do_git.cpp
#include <array>
#include <bit>
#include <cstdint>
#include <format>
#include <print>
#include <string>

using Hash = std::array<std::uint8_t, 20>;

// SHA-1 feito a mao: a std nao tem
Hash sha1(std::string m) {
    std::array<std::uint32_t, 5> h{0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0};
    std::uint64_t bits = m.size() * 8;
    m += '\x80';
    while (m.size() % 64 != 56)
        m += '\0';
    for (int s = 56; s >= 0; s -= 8)
        m += static_cast<char>(bits >> s);
    for (std::size_t p = 0; p < m.size(); p += 64) {
        std::uint32_t w[80]{};
        for (int i = 0; i < 64; i++)
            w[i / 4] = w[i / 4] << 8 | static_cast<std::uint8_t>(m[p + i]);
        for (int i = 16; i < 80; i++)
            w[i] = std::rotl(w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16], 1);
        auto [a, b, c, d, e] = h;
        for (int i = 0; i < 80; i++) {
            std::uint32_t f = i < 20   ? ((b & c) | (~b & d)) + 0x5A827999
                              : i < 40 ? (b ^ c ^ d) + 0x6ED9EBA1
                              : i < 60 ? ((b & c) | (b & d) | (c & d)) + 0x8F1BBCDC
                                       : (b ^ c ^ d) + 0xCA62C1D6;
            std::uint32_t t = std::rotl(a, 5) + f + e + w[i];
            e = d, d = c, c = std::rotl(b, 30), b = a, a = t;
        }
        h = {h[0] + a, h[1] + b, h[2] + c, h[3] + d, h[4] + e};
    }
    Hash out{};
    for (int i = 0; i < 20; i++)
        out[i] = static_cast<std::uint8_t>(h[i / 4] >> (24 - 8 * (i % 4)));
    return out;
}

// nome = SHA-1 de "tipo tamanho\0conteudo"
Hash object(const std::string& tipo, const std::string& c) {
    return sha1(std::format("{} {}", tipo, c.size()) + '\0' + c);
}

std::string hex(const Hash& h) {
    std::string s;
    for (int b : h)
        s += std::format("{:02x}", b);
    return s;
}

std::string commit(const std::string& tree, const std::string& pai, const std::string& msg) {
    std::string quem = "Ana Souza <ana@exemplo.com.br> 1700000000 -0300";
    std::string t = "tree " + tree + "\n";
    if (!pai.empty())
        t += "parent " + pai + "\n";
    t += "author " + quem + "\n";
    t += "committer " + quem + "\n";
    t += "\n" + msg + "\n";
    return hex(object("commit", t));
}

int main() {
    Hash blob = object("blob", "Cobran\u00e7a via Pix\n");
    std::string t = "100644 README.md";
    t += '\0';
    t.append(blob.begin(), blob.end()); // hash em binario, nao hex
    std::string tree = hex(object("tree", t));
    std::string raiz = commit(tree, "", "Primeiro commit");
    std::println("blob   {}", hex(blob));
    std::println("tree   {}", tree);
    std::println("commit {}", raiz);

    std::string outra = commit(tree, "", "Primeiro!");
    std::string c = commit(tree, raiz, "C");
    std::string c2 = commit(tree, outra, "C");
    std::println("C  {}", c);
    std::println("C' {}", c2);
    std::println("C igual a C'? {}", c == c2);
}
```

```output
blob   6306f476d441c232a5a9866b76b1da96a1f58abc
tree   b5c4609b6569dc672b0099d5a1ce7da18ccfa160
commit ff58d21c913bf6fc4bb6b80bb0a56fe08aa8dc67
C  5ff9f5ac00f2f15182da1e22a46479476a1e3658
C' cdf1c44480c2bf0fdb9a2d0c73c4e5ccd96817b2
C igual a C'? false
```

```notes
44 = "É isso que `git hash-object` calcula: o tipo, o tamanho, um byte zero e o conteúdo."
58 = "Aqui nasce a cascata: o hash do pai é texto dentro do commit. Pai novo, hash novo."
69 = "Na tree o hash entra em binário, 20 bytes, não em hexadecimal."
78 = "Mesma tree, mesma mensagem, pais diferentes: commits diferentes. É o que o rebase faz."
```

```panel
kind = "list"
title = "Confira no terminal"
caption = "Com o mesmo autor e data, o Git 2.49 dá exatamente estes hashes."
items = [
  "`git hash-object README.md` (o blob)",
  "`git write-tree` (a tree)",
  "`git cat-file -p HEAD` (o texto do commit)",
]
```

# Etiquetas, merge e rebase

- Branch é só uma etiqueta: um arquivo com o hash de um commit. O HEAD diz em qual estou.
- Merge cria um commit com dois pais. Se a main não andou, é fast-forward: só a etiqueta avança.
- Rebase copia meus commits sobre outra base: C vira C', hash novo.
- Rebase só no que ninguém baixou. Se for forçar, --force-with-lease.

## ideia.md

```md
# Branch é etiqueta; rebase é cópia
- **Branch**: um arquivo de 41 bytes em `.git/refs/heads` com o hash de um commit.
- **HEAD** diz onde estou: `ref: refs/heads/feature/pix`. Commit novo move essa etiqueta.
- **Merge**: commit com dois pais. Se a main não andou, é **fast-forward**: só a etiqueta avança.
- **Rebase**: reaplica meus commits sobre outra base. Pai novo, hash novo.
- `push --force` troca a etiqueta do remoto pela sua sem olhar o que há lá. `--force-with-lease` recusa se o remoto tem commits que você não viu.
```

```panel
kind = "table"
title = "O que cada comando muda no .git"
caption = "Hashes reais, em Git 2.49. Os commits nunca são editados: só as etiquetas mudam."
header = ["Comando", "O que muda"]
rows = [
  ["`git switch main`", "só o `.git/HEAD`"],
  ["`git merge feature/pix`", "main passa a `eb7ee7c`, commit de dois pais"],
  ["`git rebase main`", "feature/pix passa a `46cbb77`; os C e D originais só no reflog"],
  ["`git merge --ff-only feature/pix`", "main passa a `46cbb77`, sem commit novo"],
]
```

## historico.sh

```bash
# Transcrição: precisa de um repositório Git com este histórico
# A, B na main; C, D em feature/pix; E na main
git merge feature/pix
git log --graph --oneline --all
# estratégia 2, a partir do mesmo ponto
git switch feature/pix
git rebase main
git switch main
git merge --ff-only feature/pix
git log --graph --oneline
```

```output
*   eb7ee7c Merge branch 'feature/pix'
|\
| * e520e41 D: webhook Pix
| * 68648b4 C: gera QR Pix
* | 513bda4 E: corrige boleto
|/
* e266add B: valida CPF
* eaa3ea0 A: cria cobranca

* 46cbb77 D: webhook Pix
* 11aeb64 C: gera QR Pix
* 513bda4 E: corrige boleto
* e266add B: valida CPF
* eaa3ea0 A: cria cobranca
```

```notes
7 = "O C, 68648b4, virou 11aeb64: mesmo diff, pai novo, hash novo. Os originais ficam só no reflog."
9 = "Nenhum commit novo: main só avança a etiqueta até o 46cbb77."
```

## incidente-release.log

{{quiz:c2-incident-1}}

## armadilha.sh

{{quiz:c2-trap-1}}

# Desfazer sem quebrar o time

- No que o time já baixou, desfaço com git revert: um commit novo, o push normal passa. Reset é para commits só meus.
- Revert de merge pede -m 1. Para trazer a branch de novo, primeiro reverto o revert.
- Commit "apagado" só perdeu a etiqueta: o reflog acha o hash, até o gc podar.
- Segredo enviado já vazou: primeiro revogo e troco, depois limpo o histórico.

## ideia.md

```md
# Público: commit novo. Local: mover a etiqueta
- **revert**: commit com a mudança inversa. O histórico só cresce.
- **reset**: move a etiqueta para trás. Só para commits que só eu tenho.
- Revert de merge: `-m 1`, o pai 1 é a main. Os commits da branch seguem no histórico: reverta o revert antes de mergear de novo.
- O **reflog** é o diário do HEAD. Até o **gc** (garbage collection, coleta de lixo) podar, o commit "apagado" está lá.
```

```notes
5 = "Entradas vivem 90 dias por padrão, 30 para commits que nenhuma branch alcança. Não vai para o remoto."
```

```panel
kind = "table"
title = "Situação e comando"
header = ["Situação", "Comando"]
rows = [
  ["commit ruim na main baixada", "`git revert <hash>`"],
  ["meus 2 últimos commits locais", "`git reset HEAD~2`"],
  ["merge ruim na main", "`git revert -m 1 <merge>`"],
  ["perdi commit com reset --hard", "`git reflog` + `git branch resgate <hash>`"],
]
```

## resgate.sh

```bash
# Transcrição: os hashes dependem do autor e da hora de cada commit
# main tem A, B, C e D (D: webhook Pix)
git reset --hard HEAD~1
git log --oneline
git reflog
git branch resgate 80b419b
git log --oneline resgate
```

```output
HEAD is now at a0a6add C: gera QR Pix
a0a6add C: gera QR Pix
58b5d4d B: valida CPF
cff7e29 A: cria cobranca
a0a6add HEAD@{0}: reset: moving to HEAD~1
80b419b HEAD@{1}: commit: D: webhook Pix
a0a6add HEAD@{2}: commit: C: gera QR Pix
58b5d4d HEAD@{3}: commit: B: valida CPF
cff7e29 HEAD@{4}: commit (initial): A: cria cobranca
80b419b D: webhook Pix
a0a6add C: gera QR Pix
58b5d4d B: valida CPF
cff7e29 A: cria cobranca
```

```notes
5 = "O objeto nunca saiu do banco: só a etiqueta andou. O reflog guarda o hash de antes."
```

## incidente-reset.log

{{quiz:c3-incident-1}}

# Integrar cedo, em pedaços pequenos

- Para deploy contínuo, trunk-based: branch de horas, PR pequeno, merge na main todo dia, feature flag para o que não está pronto.
- Branch longa acumula conflito. Integrar cedo deixa conflito e bug pequenos.
- O Git só vê conflito de texto, não de significado. Quem pega o resto é a CI obrigatória.

## ideia.md

```md
# Integre cedo, em pedaços pequenos
- **Trunk-based**: branch de horas ou poucos dias, PR pequeno, merge na main todo dia. Uma **feature flag** esconde o que não está pronto.
- Branch longa vira PR que ninguém revisa de verdade.
- **GitFlow** só se paga com várias versões no ar ao mesmo tempo.
- A **branch protegida** exige check verde e aprovação: a **CI** (Continuous Integration, Integração Contínua) pega o que o Git não vê.
```

```panel
kind = "table"
title = "Fluxo e quando usar"
header = ["Fluxo", "Quando usar"]
rows = [
  ["Trunk-based", "serviço web com deploy contínuo: o padrão de backend"],
  ["GitHub Flow", "trunk-based com PR obrigatório; times pequenos e médios"],
  ["GitFlow", "várias versões em uso: app instalado, biblioteca"],
]
```

## incidente-flyway.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- O merge é de três vias: compara a base com cada lado. Mudança de um lado só entra sozinha; diferente nos dois é conflito.
- Merge, squash e rebase deixam a main diferente. Depois do squash, o colega usa git rebase --onto.
- Bisect acha o commit que quebrou em log2(N) passos; cherry-pick -x leva a correção à release.

## TresVias.java

```java
public class TresVias {
    static String[] chave =
        {"port", "pool", "log", "retry", "timeout"};
    static String[] base =
        {"8080", "10", "INFO", "3", "3s"};
    static String[] nos =
        {"8080", "20", "INFO", "5", "5s"};
    static String[] eles =
        {"8080", "10", "DEBUG", "5", "8s"};

    static String mescla(String b, String n,
            String e) {
        if (n.equals(e))
            return n + (n.equals(b)
                ? " (ninguém mexeu)"
                : " (os dois, igual)");
        if (n.equals(b)) return e + " (só eles)";
        if (e.equals(b)) return n + " (só nós)";
        return "CONFLITO";
    }

    public static void main(String[] a) {
        for (int i = 0; i < chave.length; i++)
            System.out.println(chave[i] + "="
                + mescla(base[i], nos[i], eles[i]));
    }
}
```

```output
port=8080 (ninguém mexeu)
pool=20 (só nós)
log=DEBUG (só eles)
retry=5 (os dois, igual)
timeout=CONFLITO
```

```notes
17 = "Sem a base, não dá para saber quem mudou: só a comparação com ela separa \"só nós\" de \"só eles\"."
```

```kotlin name=tres_vias.kt
val chaves = listOf("port", "pool", "log", "retry", "timeout")
val base = listOf("8080", "10", "INFO", "3", "3s")
val nos = listOf("8080", "20", "INFO", "5", "5s")
val eles = listOf("8080", "10", "DEBUG", "5", "8s")

fun mescla(b: String, n: String, e: String): String = when {
    n == e && n == b -> "$n (ninguém mexeu)"
    n == e -> "$n (os dois, igual)"
    n == b -> "$e (só eles)"
    e == b -> "$n (só nós)"
    else -> "CONFLITO"
}

fun main() {
    for ((i, chave) in chaves.withIndex())
        println("$chave=" + mescla(base[i], nos[i], eles[i]))
}
```

```output
port=8080 (ninguém mexeu)
pool=20 (só nós)
log=DEBUG (só eles)
retry=5 (os dois, igual)
timeout=CONFLITO
```

```notes
6 = "Sem a base, não dá para saber quem mudou: só a comparação com ela separa \"só nós\" de \"só eles\"."
```

```python name=tres_vias.py
base = {"port": "8080", "pool": "10", "log": "INFO",
        "retry": "3", "timeout": "3s"}
nos = base | {"pool": "20", "retry": "5", "timeout": "5s"}
eles = base | {"log": "DEBUG", "retry": "5", "timeout": "8s"}


def mescla(antes: str, meu: str, outro: str) -> str:
    if meu == outro:
        igual = "ninguém mexeu" if meu == antes else "os dois, igual"
        return f"{meu} ({igual})"
    if meu == antes:
        return f"{outro} (só eles)"
    if outro == antes:
        return f"{meu} (só nós)"
    return "CONFLITO"


for chave, antes in base.items():
    print(f"{chave}={mescla(antes, nos[chave], eles[chave])}")
```

```output
port=8080 (ninguém mexeu)
pool=20 (só nós)
log=DEBUG (só eles)
retry=5 (os dois, igual)
timeout=CONFLITO
```

```notes
11 = "Sem a base não dá para saber quem mudou: só comparar com ela separa \"só nós\" de \"só eles\"."
```

```go name=tres_vias.go
package main

import "fmt"

var (
	chaves = []string{"port", "pool", "log", "retry", "timeout"}
	base   = []string{"8080", "10", "INFO", "3", "3s"}
	nosso  = []string{"8080", "20", "INFO", "5", "5s"}
	deles  = []string{"8080", "10", "DEBUG", "5", "8s"}
)

func mescla(b, n, d string) string {
	switch {
	case n == d && n == b:
		return n + " (ninguém mexeu)"
	case n == d:
		return n + " (os dois, igual)"
	case n == b:
		return d + " (só eles)"
	case d == b:
		return n + " (só nós)"
	}
	return "CONFLITO"
}

func main() {
	for i, k := range chaves {
		fmt.Println(k + "=" + mescla(base[i], nosso[i], deles[i]))
	}
}
```

```output
port=8080 (ninguém mexeu)
pool=20 (só nós)
log=DEBUG (só eles)
retry=5 (os dois, igual)
timeout=CONFLITO
```

```notes
18 = "Sem a base, não dá para saber quem mudou: só a comparação com ela separa \"só nós\" de \"só eles\"."
```

```typescript name=tres-vias.ts
type Config = Record<string, string>;

const base: Config = {
  port: "8080", pool: "10", log: "INFO", retry: "3", timeout: "3s",
};
const nos: Config = { ...base, pool: "20", retry: "5", timeout: "5s" };
const eles: Config = { ...base, log: "DEBUG", retry: "5", timeout: "8s" };

function mescla(antes: string, meu: string, outro: string): string {
  if (meu === outro) {
    const igual = meu === antes ? "ninguém mexeu" : "os dois, igual";
    return `${meu} (${igual})`;
  }
  if (meu === antes) return `${outro} (só eles)`;
  if (outro === antes) return `${meu} (só nós)`;
  return "CONFLITO";
}

for (const [chave, antes] of Object.entries(base)) {
  console.log(`${chave}=${mescla(antes, nos[chave]!, eles[chave]!)}`);
}
```

```output
port=8080 (ninguém mexeu)
pool=20 (só nós)
log=DEBUG (só eles)
retry=5 (os dois, igual)
timeout=CONFLITO
```

```notes
14 = "Sem a base não dá para saber quem mudou: só comparar com ela separa \"só nós\" de \"só eles\"."
```

```cpp name=tres_vias.cpp
#include <print>
#include <string>

const std::string chave[] = {"port", "pool", "log", "retry", "timeout"};
const std::string base[] = {"8080", "10", "INFO", "3", "3s"};
const std::string nos[] = {"8080", "20", "INFO", "5", "5s"};
const std::string eles[] = {"8080", "10", "DEBUG", "5", "8s"};

std::string mescla(const std::string& b, const std::string& n, const std::string& e) {
    if (n == e)
        return n + (n == b ? " (ninguem mexeu)" : " (os dois, igual)");
    if (n == b)
        return e + " (so eles)";
    if (e == b)
        return n + " (so nos)";
    return "CONFLITO";
}

int main() {
    for (int i = 0; i < 5; i++)
        std::println("{}={}", chave[i], mescla(base[i], nos[i], eles[i]));
}
```

```output
port=8080 (ninguem mexeu)
pool=20 (so nos)
log=DEBUG (so eles)
retry=5 (os dois, igual)
timeout=CONFLITO
```

```notes
14 = "Sem a base, não dá para saber quem mudou: só a comparação com ela separa \"só nós\" de \"só eles\"."
```

```panel
kind = "text"
title = "Por que um lado só nunca conflita"
lines = [
  "Se só um lado difere da base, o outro não mexeu: o Git aceita a mudança sem perguntar. Só conflita quando os dois diferem da base e entre si. A estratégia padrão desde o Git 2.34 é a `ort`.",
]
```

## incidente-squash.log

{{quiz:c5-incident-1}}

## bisect.sh

```bash
# Transcrição: precisa do histórico do projeto e do seu test.sh
git bisect start
git bisect bad HEAD
git bisect good v2.3.0
git bisect run ./test.sh
git bisect reset
```

```output
Bisecting: 5 revisions left to test after this (roughly 3 steps)
running './test.sh'
Bisecting: 2 revisions left to test after this (roughly 2 steps)
running './test.sh'
Bisecting: 0 revisions left to test after this (roughly 1 step)
running './test.sh'
Bisecting: 0 revisions left to test after this (roughly 0 steps)
running './test.sh'
2399821dbd431a2620004fa9c4b923656ce118a3 is the first bad commit
bisect found first bad commit
```

```notes
2 = "Busca binária no histórico: o Git testa o meio e metade dos candidatos cai a cada passo. São cerca de log₂(N) passos."
5 = "0 é bom, 1 a 127 é ruim e 125 pula um commit que nem compila."
```

```panel
kind = "text"
title = "Levar uma correção para outra branch"
lines = [
  "`git cherry-pick <hash>` aplica a mesma mudança como commit novo, com outro pai e outro hash. O `-x` acrescenta \"cherry picked from commit ...\" e deixa o backport rastreável.",
]
```
