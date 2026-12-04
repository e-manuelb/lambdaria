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
desc = "MessageDigest.isEqual percorre todos os bytes e não vaza onde a comparação parou."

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

```panel
kind = "list"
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
