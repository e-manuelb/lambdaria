+++
title = "GDPR and personal data"
npc = "Notary Leocádia"
hello = [
  "Quiet, please. In the Archive I keep the records of every citizen.",
  "Every scroll has a reason and a deadline. Deadline passed, the name comes off it.",
]
after = "Name swapped for a mark, deadline met, key burned. The Archive stays in order."

[techniques.hmac-pseudonym]
name = "HMAC pseudonym in the log"
desc = "Logs and events carry the id or the email's HMAC, computed with a secret key and no token vault, never the data itself; still personal, but it doesn't spread."

[techniques.crypto-shredding]
name = "Burn the data subject's key"
desc = "Encrypt per data subject whatever you can't edit, like a backup; destroying the key erases every copy."

[techniques.anonymize-expired]
name = "Anonymize what expired"
desc = "A job enforces the retention period: it anonymizes the customer and keeps only what the law requires."
+++

# Does it lead to a person?

- Personal data leads to a person, directly or indirectly: even IP, cookie and the internal id.
- A plain email hash is reversed with a list; the HMAC secret holder can get back. Pseudonymized is still personal.
- The data controller decides and answers; the processor acts for it, under contract. Selling to the EU means being subject.

## ideia.md

```md
# Does it lead to a person?
- **Personal data** leads to a person, directly or indirectly: name, email, CPF (Brazil's taxpayer ID), IP, cookie and the internal id linked to the name.
- **Pseudonymized** is still personal: the plain hash (SHA, Secure Hash Algorithm) of an email is reversed with a list of emails. The HMAC (Hash-based Message Authentication Code) comes back for whoever has the secret, and the data controller has it.
- Only truly **anonymized** data leaves the GDPR (General Data Protection Regulation).
- **Sensitive** (art. 9): health, biometrics to identify, religion. Not "dangerous if leaked": a card is personal, not sensitive.
- The **data controller** decides why and how, and answers for it. The **processor** acts for it (cloud, email or log SaaS) and needs a contract (art. 28).
- A Brazilian company selling to people in the EU (European Union) is subject. Brazil's LGPD (General Data Protection Law) follows nearly the same ideas.
```

```notes
3 = "Recital 26: what counts is what is reasonable for reaching the person. Email or secret holders have the means."
4 = "A small aggregate re-identifies: sales per neighborhood with 1 customer point to them."
```

```panel
kind = "table"
title = "Classify the registration"
caption = "Biometrics is only sensitive when processed to identify."
header = ["Field", "Class"]
rows = [
  ["name", "personal"],
  ["IP", "personal"],
  ["internal id (linked to the name)", "personal"],
  ["email hash", "personal (pseudonym)"],
  ["dietary restriction", "sensitive (hints at health or religion)"],
  ["selfie with face recognition", "sensitive (biometrics)"],
  ["the same selfie as a profile photo", "personal"],
  ["last 4 digits of the card", "personal"],
  ["sales per neighborhood", "not personal, if the group is large"],
]
```

## Pseudonym.java

```java
import java.security.MessageDigest;
import java.util.*;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;

public class Pseudonym {
    static String sha256(String email) throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256")
            .digest(email.getBytes());
        return HexFormat.of().formatHex(h, 0, 5);
    }

    // same email, same token; without the secret,
    // you can't get back to the email. Still personal.
    static String pseudonym(String email, String s)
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
        var known = List.of("bia@example.com",
            "ana@example.com", "caio@example.com");
        String vault = "secret-in-vault";

        String h = sha256("ana@example.com");
        for (String e : known)
            if (sha256(e).equals(h))
                System.out.println(
                    "sha256: re-identified " + e);

        String t = pseudonym("ana@example.com", vault);
        String found = "none";
        for (String e : known)
            if (pseudonym(e, "guess").equals(t))
                found = e;
        System.out.println(
            "hmac without secret: " + found);
        boolean same = t.equals(
            pseudonym("ANA@example.com", vault));
        System.out.println("hmac: " + t
            + (same ? " (same token)" : ""));
    }
}
```

```output
sha256: re-identified ana@example.com
hmac without secret: none
hmac: usr_aa94d3de92 (same token)
```

```notes
8 = "Without a secret, anyone with a list of emails recomputes each hash and finds the person."
17 = "HMAC reduces the risk, it doesn't take you out of the GDPR: the data controller has the secret and links the token to the data subject."
41 = "Without the secret, no email on the list matches. ANA@ and ana@ give the same token."
```

## armadilha.java

{{quiz:c1-trap-1}}

# Reason, minimum and deadline

- Every processing needs a legal basis; consent is just one, and withdrawing it has to work.
- Minimization: I collect, show and log only what is needed. The log carries the id.
- The GDPR sets no deadlines: each personal column has a documented basis and deadline, and a job that deletes or anonymizes what expired.

## ideia.md

```md
# Reason, minimum and deadline
- Every processing needs one of the **6 legal bases** (art. 6). Consent is just one, and whoever consented can withdraw: the system honors it.
- **Minimization**: collect, show and log only what is needed. The log carries the id; the support screen, the masked CPF.
- **Storage limitation**: the GDPR sets no deadlines. The purpose and other laws, like tax law, set them.
- Each personal column has a documented basis and deadline, and a job that deletes or anonymizes what expired.
- Anonymize the customer and keep the order: the accounting continues, the person leaves.
```

```notes
2 = "Legitimate interest, like anti-fraud with IP, requires a written balancing test."
3 = "A record's `toString()` prints every field: logging the whole object carries the CPF and email along."
```

```panel
kind = "table"
title = "Legal basis and a delivery example"
caption = "Vital interests and public interest are missing: they hardly appear in a private backend."
header = ["Basis", "Example"]
rows = [
  ["Consent", "newsletter and push, as easy to withdraw as it was to give"],
  ["Contract", "address to deliver the order"],
  ["Legal obligation", "invoice, for the deadline set by the tax law"],
  ["Legitimate interest", "anti-fraud with IP, with a balancing test"],
]
```

## Retention.java

```java
import java.time.LocalDate;
import java.util.*;

public class Retention {
    record Order(int id, int customerId, int amount,
                 String address, String phone,
                 LocalDate delivery) {}
    record Customer(int id, String email,
                    LocalDate lastAccess) {}

    public static void main(String[] a) {
        LocalDate today = LocalDate.of(2026, 11, 12);
        var orders = new ArrayList<>(List.of(
            new Order(1, 41, 80, "A Street, 10",
                "1199-0001", LocalDate.of(2026, 11, 1)),
            new Order(2, 42, 55, "B Street, 20",
                "1199-0002", LocalDate.of(2024, 3, 9))));
        var customers = new ArrayList<>(List.of(
            new Customer(41, "ana@example.com",
                LocalDate.of(2026, 10, 1)),
            new Customer(42, "bia@example.com",
                LocalDate.of(2024, 3, 9))));

        int addresses = 0, accounts = 0;
        for (int i = 0; i < orders.size(); i++) {
            Order p = orders.get(i);
            if (p.address() != null && p.delivery()
                    .isBefore(today.minusDays(90))) {
                orders.set(i, new Order(p.id(),
                    p.customerId(), p.amount(),
                    null, null, p.delivery()));
                addresses++;
            }
        }
        for (int i = 0; i < customers.size(); i++) {
            Customer c = customers.get(i);
            if (c.lastAccess()
                    .isBefore(today.minusYears(2))) {
                customers.set(i, new Customer(c.id(),
                    "anon-" + c.id() + "@invalid",
                    c.lastAccess()));
                accounts++;
            }
        }
        System.out.println("retention: " + addresses
            + " address, " + accounts + " account");
        System.out.println("order 2 stays: R$ "
            + orders.get(1).amount() + ", "
            + customers.get(1).email());
    }
}
```

```output
retention: 1 address, 1 account
order 2 stays: R$ 55, anon-42@invalid
```

```notes
28 = "The deadline comes from the retention policy, not from the dev's taste: 90 days after delivery."
38 = "A customer inactive for 2 years becomes anon-42@invalid. The order and the amount stay for accounting."
```

```panel
kind = "list"
title = "In Spring Boot"
items = [
  "`@Scheduled(cron = \"0 0 3 * * *\")` on a method of a `@Component`, and `@EnableScheduling` on a `@Configuration`.",
  "Inside `@Transactional`, the policy's SQL (Structured Query Language): `UPDATE orders SET delivery_address = NULL ...`.",
  "The inventory lives in the database: `COMMENT ON COLUMN customers.email IS 'personal; basis: contract; retention: 2 years'`.",
]
```

## armadilha.java

{{quiz:c2-trap-1}}

# Erase everywhere

- The data subject asks for access, erasure and portability; the answer comes within 1 month.
- The hard part is "everywhere": inventory where the data lives, then delete or anonymize, except what the law requires.
- A backup can't be edited: I reapply the erasures, or destroy the data subject's key.

## ideia.md

```md
# Erasing is finding every copy
- The data subject asks for **access** (a copy), **erasure** and **portability**. The answer comes within 1 month, extendable.
- The hard part is **everywhere**. Start with an inventory of where the data lives.
- Art. 17(3) exception: only what the law requires stays, like the invoice. Never `DELETE` the customer with `ON DELETE CASCADE`.
- Three techniques: **don't spread it** (events and logs carry the id), **pseudonymize** what needs a stable id, **encrypt per data subject** what can't be edited.
- **Crypto-shredding**: destroying the data subject's key leaves every copy unreadable. The key lives in a KMS (Key Management Service), apart from the backup.
```

```notes
4 = "The cascade would take orders and invoices along, which the law requires keeping."
```

```panel
kind = "table"
title = "Where the data lives and how to erase it"
header = ["Where", "How"]
rows = [
  ["Database", "delete or anonymize, except what the law requires"],
  ["Logs", "don't log email or CPF"],
  ["Kafka", "event with the id only; tombstone on the key"],
  ["Cache and search", "event for an erased data subject"],
  ["Backups", "crypto-shredding, or reapply the erasures on restore"],
  ["Processors", "pass the request on; the contract covers it"],
]
```

```panel
kind = "flow"
title = "One request, many destinations"
steps = [
  "Erasure request",
  "DataSubjectErased event",
  "Cache",
  "Search",
  "Warehouse",
  "Processors",
]
```

## incidente-restore.log

{{quiz:c3-incident-1}}

## KeyErasure.java

```java
import java.security.SecureRandom;
import java.util.*;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

public class KeyErasure {
    // one key per data subject; in production, in the KMS,
    // away from the database and the backups
    static final Map<String, SecretKey> keys =
        new HashMap<>();
    static final SecureRandom RANDOM =
        new SecureRandom();

    record Encrypted(byte[] iv, byte[] data) {}

    static Encrypted encrypt(String id, String text)
            throws Exception {
        SecretKey k = keys.computeIfAbsent(id,
            x -> newKey());
        byte[] iv = new byte[12];
        RANDOM.nextBytes(iv); // fresh IV for each encryption
        Cipher c = Cipher.getInstance(
            "AES/GCM/NoPadding");
        c.init(Cipher.ENCRYPT_MODE, k,
            new GCMParameterSpec(128, iv));
        return new Encrypted(iv,
            c.doFinal(text.getBytes()));
    }

    static String decrypt(String id, Encrypted x)
            throws Exception {
        SecretKey k = keys.get(id);
        if (k == null) return "(unreadable: no key)";
        Cipher c = Cipher.getInstance(
            "AES/GCM/NoPadding");
        c.init(Cipher.DECRYPT_MODE, k,
            new GCMParameterSpec(128, x.iv()));
        return new String(c.doFinal(x.data()));
    }

    static SecretKey newKey() {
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
        Encrypted db = encrypt("customer-42",
            "Ana Souza, 123.456.789-09");
        Encrypted backup = new Encrypted(
            db.iv().clone(), db.data().clone());
        System.out.println("before, backup: "
            + decrypt("customer-42", backup));
        keys.remove("customer-42");
        System.out.println("after, database: "
            + decrypt("customer-42", db));
        System.out.println("after, backup: "
            + decrypt("customer-42", backup));
        System.out.println("bytes in backup: "
            + backup.data().length);
    }
}
```

```output
before, backup: Ana Souza, 123.456.789-09
after, database: (unreadable: no key)
after, backup: (unreadable: no key)
bytes in backup: 41
```

```notes
11 = "The data subject's key stays in the KMS, apart from the database and backups."
23 = "Fresh IV for each encryption: AES (Advanced Encryption Standard) with GCM (Galois/Counter Mode) requires it."
61 = "It removes the key, leaving the backup alone. The copies become meaningless bytes."
```

# It leaked: the clock and the border

- A leak with risk: notify the authority within 72 h of awareness, weekends included.
- Every leak is documented, even if not notified. The processor tells the data controller at once.
- Data leaving the EU needs adequacy or standard clauses; best design: EU data in an EU region.

## ideia.md

```md
# The clock and the border
- A leak that risks people: notify the **authority** without delay and, if possible, within **72 h straight** of awareness (art. 33). High risk: tell the data subjects too (art. 34).
- The **processor** tells the data controller without delay. **Every** leak is documented, even if not notified.
- Data leaving the EU needs a mechanism: an adequacy decision (the US through the DPF (Data Privacy Framework); Brazil since 2026) or SCC (Standard Contractual Clauses).
- In the design: EU data in an EU region, and processors listed with country and safeguard. The best transfer is none.
```

```notes
4 = "No transfer mechanism: up to 20 million euros or 4%. Late breach notice: up to 10 million or 2%."
```

```panel
kind = "table"
title = "GDPR and LGPD"
header = ["", "GDPR", "LGPD"]
rows = [
  ["Incident notice", "72 h straight", "ANPD (Brazil's data protection authority): 3 business days"],
  ["Maximum fine", "20 million euros or 4% of global revenue", "2% of revenue in Brazil, up to R$ 50 million per infraction"],
]
```

## incidente-bucket.log

{{quiz:c4-incident-1}}

## Deadline.java

```java
import java.time.*;
import java.util.*;

public class Deadline {
    static ZonedDateTime businessDays(ZonedDateTime t,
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
        var awareness = ZonedDateTime.of(2026, 11, 13,
            22, 0, 0, 0, ZoneId.of("Europe/Lisbon"));
        System.out.println("GDPR 72 h: "
            + awareness.plusHours(72).toLocalDateTime());
        System.out.println("ANPD 3 business days: "
            + businessDays(awareness, 3).toLocalDateTime());

        // external IP and data subject of each GET in the bucket
        var log = List.of("203.0.113.9 cust-7",
            "10.0.0.5 cust-7", "203.0.113.9 cust-9",
            "198.51.100.2 cust-7", "198.51.100.2 cust-12");
        var subjects = new TreeSet<String>();
        for (String l : log) {
            String[] p = l.split(" ");
            if (!p[0].startsWith("10."))
                subjects.add(p[1]);
        }
        System.out.println("exposed data subjects: "
            + subjects.size() + " " + subjects);
    }
}
```

```output
GDPR 72 h: 2026-11-16T22:00
ANPD 3 business days: 2026-11-18T22:00
exposed data subjects: 3 [cust-12, cust-7, cust-9]
```

```notes
20 = "When possible: if late, you notify with the reasons for the delay."
35 = "This count decides whether the risk is high and whether the data subjects are notified too."
```

# Going deeper: what the interviewer digs into

- A solely automated decision with a significant effect needs a basis and safeguards; an analyst's rubber stamp doesn't count.
- Generating the score can already be the decision (SCHUFA): I have to explain the factors.
- Remote access from outside the EU is a transfer; the DPF may fall, and SCC in the contract is plan B.

## incidente-score.txt

{{quiz:c5-incident-1}}

## transferencias.md

```md
# Transferring is more than a contract
- Logs with email going to a SaaS in the US have **two layers**: a processor contract, with a list of sub-processors, and a transfer mechanism (DPF or SCC).
- The DPF may fall: the Privacy Shield fell in Schrems II (2020), and the DPF was upheld in 2025, with an appeal. **SCC in the contract is the cheap plan B.**
- An EU region doesn't settle it if support accesses from outside: **remote access is a transfer**.
- The DPIA comes before launching a high-risk processing; every processing goes into the records of processing activities (art. 30). Both depend on flows and fields that only engineering knows.
```

```notes
5 = "The COMMENT ON COLUMN from chapter 2 is the raw material for the records."
```

```panel
kind = "table"
title = "Layer and what is needed"
header = ["Layer", "I need"]
rows = [
  ["Contract (art. 28)", "list of sub-processors and the right to object"],
  ["Transfer", "DPF, if certified; otherwise SCC"],
  ["What goes out", "remove or pseudonymize the email first"],
]
```

## incidente-plantao.log

{{quiz:c5-incident-2}}
