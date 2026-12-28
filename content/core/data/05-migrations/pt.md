+++
title = "Migrations"
npc = "Frei Anselmo Lacre"
hello = [
  "Psiu. Aqui embaixo, cada ata tem número e lacre.",
  "Quem rasga uma ata velha para reescrever acorda a catacumba inteira.",
]
after = "Ata lacrada não se mexe. Errou? Escreva a próxima."

[techniques.immutable-migration]
name = "Migration aplicada é imutável"
desc = "Script que já rodou não se edita: o checksum acusa, e a correção vira uma versão nova."

[techniques.lock-timeout]
name = "lock_timeout na migration"
desc = "O DDL desiste do lock em poucos segundos, a fila atrás dele anda e o deploy tenta de novo."

[techniques.concurrent-index]
name = "Índice CONCURRENTLY"
desc = "CREATE INDEX CONCURRENTLY constrói o índice sem travar INSERT e UPDATE, fora de transação."
+++

# Ata lacrada: o esquema também é código

- Migration é um script versionado da versão N para a N+1; o Flyway roda só os que faltam, em ordem numérica, e anota.
- Migration aplicada é imutável: o checksum acusa qualquer edição, e a correção é sempre uma versão nova.
- Em produção quem muda o esquema é o Flyway; o Hibernate só valida, porque o update não tem histórico nem revisão.

## ideia.md

```md
# Ata lacrada: o esquema também é código
- O **DDL** (Data Definition Language, Linguagem de Definição de Dados) é o SQL (Structured Query Language, Linguagem de Consulta Estruturada) que muda tabelas.
- **Migration**: script que leva o banco da versão N para a N+1. No Flyway: `V<versão>__<descrição>.sql`.
- Na subida, o Flyway compara a pasta com a `flyway_schema_history`, roda o que falta **em ordem numérica** e anota.
- O histórico guarda um **checksum** do texto inteiro, comentários inclusive.
- **Migration aplicada é imutável.** Errou? Escreva a próxima versão.
- Em produção, quem muda o esquema é o Flyway. O Hibernate só confere: `ddl-auto: validate`.
```

```notes
5 = "O checksum ignora só o fim de linha: salvar no Windows não dá alarme falso."
7 = "O Spring Boot roda o Flyway antes do EntityManagerFactory: o Hibernate valida o esquema já migrado."
```

```panel
kind = "table"
title = "Quem mantém o esquema"
caption = "Rollback em produção: migration nova para frente."
header = ["Ferramenta", "Como descreve a mudança", "Cuidado"]
rows = [
  ["Flyway", "SQL numerado: o DDL exato", "rollback é você que escreve"],
  ["Liquibase", "changeSets, rollback declarado, vários bancos", "esconde o DDL e o lock"],
  ["`ddl-auto=update`", "compara entidades e altera na subida", "sem histórico, nunca remove nem renomeia"],
]
```

```panel
kind = "text"
track = "java"
title = "application.yml"
lines = [
  "`spring.jpa.hibernate.ddl-auto: validate`",
  "JPA (Jakarta Persistence API, API de Persistência Jakarta): o padrão que o Hibernate implementa.",
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`bin/rails db:migrate` aplica o que falta em `schema_migrations`.",
]
```

## Migrations.java

```java
import java.util.TreeMap;
import java.util.zip.CRC32;

public class Migrations {
    static int checksum(String sql) {
        CRC32 crc = new CRC32();
        crc.update(sql.getBytes());
        return (int) crc.getValue();
    }

    public static void main(String[] args) {
        // pasta: versão -> SQL, em ordem numérica
        var pasta = new TreeMap<Integer, String>();
        pasta.put(10, "create index ix on t(c);");
        pasta.put(9, "alter table t add c int;");
        pasta.put(1, "create table t(id int);");
        // histórico no banco: versão -> checksum
        var hist = new TreeMap<Integer, Integer>();
        for (var m : pasta.entrySet()) {
            hist.put(m.getKey(), checksum(m.getValue()));
            System.out.println("aplicou V" + m.getKey());
        }
        // alguém "corrige" a V1, que já rodou
        pasta.put(1, "create table t(id bigint);");
        for (var m : pasta.entrySet()) {
            int banco = hist.get(m.getKey());
            if (banco != checksum(m.getValue()))
                System.out.println("RECUSADO: V"
                    + m.getKey() + " mudou depois"
                    + " de aplicada");
        }
        System.out.println("correção: um V11 novo");
    }
}
```

```output
aplicou V1
aplicou V9
aplicou V10
RECUSADO: V1 mudou depois de aplicada
correção: um V11 novo
```

```notes
6 = "CRC32 (Cyclic Redundancy Check, 32 bits; Verificação de Redundância Cíclica de 32 bits): muda com qualquer byte."
13 = "Como texto, \"V10\" viria antes de \"V9\" (compara \"1\" com \"9\"). Por isso a ferramenta extrai o número do nome."
28 = "No Flyway real: `Migration checksum mismatch for migration version 1`."
```

```kotlin name=migracoes.kt
import java.util.zip.CRC32

fun checksum(sql: String): Long =
    CRC32().apply { update(sql.toByteArray()) }.value

fun main() {
    // pasta: versão -> SQL, em ordem numérica
    val pasta = sortedMapOf(
        10 to "create index ix on t(c);",
        9 to "alter table t add c int;",
        1 to "create table t(id int);",
    )
    // histórico no banco: versão -> checksum
    val historico = pasta.mapValues { (versao, sql) ->
        println("aplicou V$versao")
        checksum(sql)
    }
    // alguém "corrige" a V1, que já rodou
    pasta[1] = "create table t(id bigint);"
    pasta
        .filter { (v, sql) -> historico[v] != checksum(sql) }
        .forEach { (v, _) ->
            println("RECUSADO: V$v mudou" +
                " depois de aplicada")
        }
    println("correção: um V11 novo")
}
```

```output
aplicou V1
aplicou V9
aplicou V10
RECUSADO: V1 mudou depois de aplicada
correção: um V11 novo
```

```notes
4 = "CRC32 (Cyclic Redundancy Check, 32 bits; Verificação de Redundância Cíclica de 32 bits): muda com qualquer byte."
8 = "Chave Int: como texto, \"V10\" viria antes de \"V9\"."
14 = "Em vez do SchemaUtils.create, um script por mudança."
23 = "No Flyway real: `Migration checksum mismatch for migration version 1`."
```

```python name=migracoes.py
# revisão -> (revisão anterior, SQL); a ordem não importa
pasta = {
    "9f1c": ("b7e2", "create index ix on t(c)"),
    "4a0d": (None, "create table t(id int)"),
    "b7e2": ("4a0d", "alter table t add c int"),
}

def pendentes(atual):
    # cadeia linear: cada revisão tem uma só seguinte
    seguinte = {ant: rev for rev, (ant, _) in pasta.items()}
    while atual in seguinte:
        atual = seguinte[atual]
        yield atual

def upgrade(atual):
    for rev in pendentes(atual):
        print(f"aplicou {rev}: {pasta[rev][1]}")
        atual = rev
    print("alembic_version:", atual)
    return atual

print("== banco vazio")
banco = upgrade(None)
print("== deploy seguinte, com uma revisão nova")
pasta["c3a8"] = ("9f1c", "alter table t add d text")
banco = upgrade(banco)
```

```output
== banco vazio
aplicou 4a0d: create table t(id int)
aplicou b7e2: alter table t add c int
aplicou 9f1c: create index ix on t(c)
alembic_version: 9f1c
== deploy seguinte, com uma revisão nova
aplicou c3a8: alter table t add d text
alembic_version: c3a8
```

```notes
3 = "A ordem vem de `down_revision`, não do nome do arquivo."
10 = "Com dois heads, `upgrade head` recusa."
19 = "O Alembic guarda só o id da revisão atual, sem checksum."
```

```typescript name=migracoes.ts
import { crc32 } from "node:zlib";

// pasta: versão -> SQL; a ordem de inserção não importa
const pasta = new Map<number, string>([
  [10, "create index ix on t(c);"],
  [9, "alter table t add c int;"],
  [1, "create table t(id int);"],
]);
// em ordem de versão, como números
const versoes = () =>
  [...pasta.keys()].sort((a, b) => a - b);

// histórico no banco: versão -> checksum
const hist = new Map<number, number>();
for (const v of versoes()) {
  hist.set(v, crc32(pasta.get(v)!));
  console.log(`aplicou V${v}`);
}
// alguém "corrige" a V1, que já rodou
pasta.set(1, "create table t(id bigint);");
for (const v of versoes()) {
  if (hist.get(v) !== crc32(pasta.get(v)!))
    console.log(`RECUSADO: V${v} mudou depois`
      + " de aplicada");
}
console.log("correção: um V11 novo");
```

```output
aplicou V1
aplicou V9
aplicou V10
RECUSADO: V1 mudou depois de aplicada
correção: um V11 novo
```

```notes
11 = "Sem comparador, `sort()` dá 1, 10, 9."
16 = "CRC32: todo byte trocado aparece."
23 = "Flyway: `Migration checksum mismatch`."
```

```go name=migracoes.go
package main

import (
	"fmt"
	"hash/crc32"
	"maps"
	"slices"
)

func checksum(sql string) uint32 {
	return crc32.ChecksumIEEE([]byte(sql))
}

func main() {
	// pasta: versão -> SQL; map não tem ordem
	pasta := map[int]string{
		10: "create index ix on t(c);",
		9:  "alter table t add c int;",
		1:  "create table t(id int);",
	}
	// histórico no banco: versão -> checksum
	hist := map[int]uint32{}
	for _, v := range slices.Sorted(maps.Keys(pasta)) {
		hist[v] = checksum(pasta[v])
		fmt.Printf("aplicou V%d\n", v)
	}
	// alguém "corrige" a V1, que já rodou
	pasta[1] = "create table t(id bigint);"
	for _, v := range slices.Sorted(maps.Keys(pasta)) {
		if hist[v] != checksum(pasta[v]) {
			fmt.Printf("RECUSADO: V%d"+
				" mudou depois de aplicada\n", v)
		}
	}
	fmt.Println("correção: um V11 novo")
}
```

```output
aplicou V1
aplicou V9
aplicou V10
RECUSADO: V1 mudou depois de aplicada
correção: um V11 novo
```

```notes
1 = "O pgx só envia o SQL que eu escrevo: tabela muda por migration, um passo do deploy como `goose up`."
11 = "CRC32 (Cyclic Redundancy Check, 32 bits): muda com qualquer byte."
23 = "Map não tem ordem: as versões são ordenadas como int."
31 = "goose e golang-migrate não guardam checksum: a edição passa."
```

```php name=migracoes.php
<?php

declare(strict_types=1);

// pasta: versão => SQL
$pasta = [
    10 => "create index ix on t(c);",
    9 => "alter table t add c int;",
    1 => "create table t(id int);",
];
ksort($pasta); // ordem numérica das versões

// histórico no banco: versão => checksum
$historico = [];
foreach ($pasta as $versao => $sql) {
    $historico[$versao] = crc32($sql);
    echo "aplicou V", $versao, "\n";
}

// alguém "corrige" a V1, que já rodou
$pasta[1] = "create table t(id bigint);";
foreach ($pasta as $versao => $sql) {
    if ($historico[$versao] !== crc32($sql)) {
        echo "RECUSADO: V", $versao,
            " mudou depois de aplicada\n";
    }
}
echo "correção: uma V11 nova\n";
```

```output
aplicou V1
aplicou V9
aplicou V10
RECUSADO: V1 mudou depois de aplicada
correção: uma V11 nova
```

```notes
11 = "Chaves inteiras ordenam como números: 9 vem antes de 10. Como texto, \"V10\" viria antes de \"V9\"."
16 = "`crc32()` dá um checksum de 32 bits: mudar um único byte do arquivo muda o valor."
20 = "O Laravel não guarda checksum da migration: a edição passa despercebida."
```

```ruby name=migracoes.rb
require "zlib"

# pasta: versão -> SQL; a ordem de inserção não importa
pasta = {
  10 => "create index ix on t(c);",
  9 => "alter table t add c int;",
  1 => "create table t(id int);"
}
# histórico no banco: versão -> checksum
historico = pasta.sort.to_h do |versao, sql|
  puts "aplicou V#{versao}"
  [versao, Zlib.crc32(sql)]
end
# alguém "corrige" a V1, que já rodou
pasta[1] = "create table t(id bigint);"
pasta.sort.each do |versao, sql|
  next if historico[versao] == Zlib.crc32(sql)

  puts "RECUSADO: V#{versao} mudou depois de aplicada"
end
puts "correção: um V11 novo"
```

```output
aplicou V1
aplicou V9
aplicou V10
RECUSADO: V1 mudou depois de aplicada
correção: um V11 novo
```

```notes
10 = "`sort` ordena números: 9 antes de 10. Como texto, \"V10\" viria antes."
17 = "O Active Record não faz essa conferência."
```

## incidente-typo.log

{{quiz:c1-incident-1}}

# A fila atrás do ALTER

- SELECT e escritas convivem; quase todo ALTER TABLE pede ACCESS EXCLUSIVE, que conflita com tudo.
- Um pedido espera quem tem o lock e quem está na fila à frente: atrás de uma transação longa, um ALTER de milissegundos para a API inteira.
- Contra a espera: lock_timeout de poucos segundos em toda migration e deploy com retry.

## ideia.md

```md
# A fila atrás do ALTER
- Todo comando pega lock de tabela. **SELECT**: ACCESS SHARE. **INSERT, UPDATE, DELETE**: ROW EXCLUSIVE. Eles convivem.
- Quase todo **ALTER TABLE** pede **ACCESS EXCLUSIVE**, que conflita com tudo, inclusive com SELECT.
- **A regra da fila**: o pedido espera quem tem o lock **e** quem está na fila à frente com modo conflitante.
- Atrás de uma transação longa, o ALTER espera, e cada pedido da API (Application Programming Interface, Interface de Programação de Aplicações) para atrás dele.
- Dois custos: a **espera** pelo lock (quem usa a tabela) e a **duração** do comando (o que ele faz).
- Contra a espera: `SET lock_timeout = '3s'` em toda migration, via `spring.flyway.init-sqls`, e deploy com retry.
```

```notes
4 = "O PostgreSQL não cancela o relatório sozinho; só um timeout tira alguém da fila."
```

```panel
kind = "flow"
title = "Quem espera quem"
caption = "Pool de 10 conexões, o padrão do HikariCP: acaba em segundos."
steps = [
  "relatório",
  "ALTER",
  "SELECT, INSERT, SELECT",
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "No Rails não há `init-sqls`: o limite vai na própria migration, com `execute`.",
]
```

## FilaDeLocks.java

```java
import java.util.*;

public class FilaDeLocks {
    enum Modo { ACCESS_SHARE, ROW_EXCLUSIVE,
        SHARE_UPDATE_EXCLUSIVE, SHARE,
        ACCESS_EXCLUSIVE }

    // com quem cada modo conflita (doc. do Postgres)
    static Set<Modo> conflitos(Modo m) {
        return switch (m) {
            case ACCESS_SHARE ->
                EnumSet.of(Modo.ACCESS_EXCLUSIVE);
            case ROW_EXCLUSIVE -> EnumSet.of(
                Modo.SHARE, Modo.ACCESS_EXCLUSIVE);
            case SHARE_UPDATE_EXCLUSIVE -> EnumSet.of(
                Modo.SHARE_UPDATE_EXCLUSIVE,
                Modo.SHARE, Modo.ACCESS_EXCLUSIVE);
            case SHARE -> EnumSet.of(
                Modo.ROW_EXCLUSIVE,
                Modo.SHARE_UPDATE_EXCLUSIVE,
                Modo.ACCESS_EXCLUSIVE);
            case ACCESS_EXCLUSIVE ->
                EnumSet.allOf(Modo.class);
        };
    }

    record Pedido(String quem, Modo modo) {}
    static List<Pedido> tem = new ArrayList<>();
    static List<Pedido> fila = new ArrayList<>();

    // devolve quem bloqueia, ou null se roda
    static String bloqueio(Pedido p) {
        var c = conflitos(p.modo());
        for (var t : tem)
            if (c.contains(t.modo())) return t.quem();
        for (var f : fila)
            if (c.contains(f.modo()))
                return f.quem() + ", na fila";
        return null;
    }

    static void chegam(List<Pedido> pedidos) {
        for (var p : pedidos) {
            String b = bloqueio(p);
            (b == null ? tem : fila).add(p);
            System.out.printf("%-9s %-16s %s%n",
                p.quem(), p.modo(),
                b == null ? "roda" : "espera " + b);
        }
        System.out.println("esperando: "
            + fila.size() + " de 5");
    }

    public static void main(String[] a) {
        System.out.println("== ADD COLUMN");
        chegam(List.of(
            new Pedido("relatório", Modo.ACCESS_SHARE),
            new Pedido("flyway", Modo.ACCESS_EXCLUSIVE),
            new Pedido("api-1", Modo.ACCESS_SHARE),
            new Pedido("api-2", Modo.ROW_EXCLUSIVE),
            new Pedido("api-3", Modo.ACCESS_SHARE)));

        System.out.println("== 3 s depois: lock_timeout");
        var flyway = fila.remove(0);
        System.out.println(flyway.quem() + "    canceling"
            + " statement due to lock timeout");
        var resto = List.copyOf(fila);
        fila.clear();
        chegam(resto);
    }
}
```

```output
== ADD COLUMN
relatório ACCESS_SHARE     roda
flyway    ACCESS_EXCLUSIVE espera relatório
api-1     ACCESS_SHARE     espera flyway, na fila
api-2     ROW_EXCLUSIVE    espera flyway, na fila
api-3     ACCESS_SHARE     espera flyway, na fila
esperando: 4 de 5
== 3 s depois: lock_timeout
flyway    canceling statement due to lock timeout
api-1     ACCESS_SHARE     roda
api-2     ROW_EXCLUSIVE    roda
api-3     ACCESS_SHARE     roda
esperando: 0 de 5
```

```notes
36 = "O SELECT não conflita com o relatório, mas conflita com o ACCESS EXCLUSIVE que pediu antes."
65 = "A migration falhou, a API não."
```

```kotlin name=fila_de_locks.kt
enum class Modo {
    ACCESS_SHARE, ROW_EXCLUSIVE,
    SHARE_UPDATE_EXCLUSIVE, SHARE, ACCESS_EXCLUSIVE;

    // com quem cada modo conflita (doc. do Postgres)
    val conflitos: Set<Modo>
        get() = when (this) {
            ACCESS_SHARE -> setOf(ACCESS_EXCLUSIVE)
            ROW_EXCLUSIVE -> setOf(SHARE, ACCESS_EXCLUSIVE)
            SHARE_UPDATE_EXCLUSIVE -> setOf(
                SHARE_UPDATE_EXCLUSIVE,
                SHARE, ACCESS_EXCLUSIVE)
            SHARE -> setOf(ROW_EXCLUSIVE,
                SHARE_UPDATE_EXCLUSIVE, ACCESS_EXCLUSIVE)
            ACCESS_EXCLUSIVE -> entries.toSet()
        }
}

data class Pedido(val quem: String, val modo: Modo)
val tem = mutableListOf<Pedido>()
val fila = mutableListOf<Pedido>()

// devolve quem bloqueia, ou null se roda
fun bloqueio(p: Pedido): String? {
    val c = p.modo.conflitos
    return tem.firstOrNull { it.modo in c }?.quem
        ?: fila.firstOrNull { it.modo in c }
            ?.let { "${it.quem}, na fila" }
}

fun chegam(pedidos: List<Pedido>) {
    for (p in pedidos) {
        val b = bloqueio(p)
        (if (b == null) tem else fila).add(p)
        val situacao = b?.let { "espera $it" } ?: "roda"
        println("${p.quem.padEnd(9)} " +
            "${p.modo.name.padEnd(16)} $situacao")
    }
    println("esperando: ${fila.size} de 5")
}

fun main() {
    println("== ADD COLUMN")
    chegam(listOf(
        Pedido("relatório", Modo.ACCESS_SHARE),
        Pedido("flyway", Modo.ACCESS_EXCLUSIVE),
        Pedido("api-1", Modo.ACCESS_SHARE),
        Pedido("api-2", Modo.ROW_EXCLUSIVE),
        Pedido("api-3", Modo.ACCESS_SHARE)))

    println("== 3 s depois: lock_timeout")
    val flyway = fila.removeFirst()
    println("${flyway.quem}    canceling" +
        " statement due to lock timeout")
    val resto = fila.toList()
    fila.clear()
    chegam(resto)
}
```

```output
== ADD COLUMN
relatório ACCESS_SHARE     roda
flyway    ACCESS_EXCLUSIVE espera relatório
api-1     ACCESS_SHARE     espera flyway, na fila
api-2     ROW_EXCLUSIVE    espera flyway, na fila
api-3     ACCESS_SHARE     espera flyway, na fila
esperando: 4 de 5
== 3 s depois: lock_timeout
flyway    canceling statement due to lock timeout
api-1     ACCESS_SHARE     roda
api-2     ROW_EXCLUSIVE    roda
api-3     ACCESS_SHARE     roda
esperando: 0 de 5
```

```notes
27 = "O SELECT não conflita com o relatório, mas conflita com o ACCESS EXCLUSIVE que pediu antes."
55 = "A migration falhou, a API não."
```

```python name=fila_de_locks.py
from enum import Enum, auto

class Modo(Enum):
    ACCESS_SHARE = auto()
    ROW_EXCLUSIVE = auto()
    SHARE_UPDATE_EXCLUSIVE = auto()
    SHARE = auto()
    ACCESS_EXCLUSIVE = auto()

# com quem cada modo conflita (doc. do Postgres)
CONFLITOS = {
    Modo.ACCESS_SHARE: {Modo.ACCESS_EXCLUSIVE},
    Modo.ROW_EXCLUSIVE: {
        Modo.SHARE, Modo.ACCESS_EXCLUSIVE},
    Modo.SHARE_UPDATE_EXCLUSIVE: {
        Modo.SHARE_UPDATE_EXCLUSIVE,
        Modo.SHARE, Modo.ACCESS_EXCLUSIVE},
    Modo.SHARE: {
        Modo.ROW_EXCLUSIVE,
        Modo.SHARE_UPDATE_EXCLUSIVE,
        Modo.ACCESS_EXCLUSIVE},
    Modo.ACCESS_EXCLUSIVE: set(Modo),
}

tem, fila = [], []

# devolve quem bloqueia, ou None se roda
def bloqueio(modo):
    for quem, outro in tem:
        if outro in CONFLITOS[modo]:
            return quem
    for quem, outro in fila:
        if outro in CONFLITOS[modo]:
            return quem + ", na fila"
    return None

def chegam(pedidos):
    for quem, modo in pedidos:
        b = bloqueio(modo)
        (tem if b is None else fila).append((quem, modo))
        estado = "roda" if b is None else "espera " + b
        print(f"{quem:<9} {modo.name:<16} {estado}")
    print(f"esperando: {len(fila)} de 5")

print("== ADD COLUMN")
chegam([("relatório", Modo.ACCESS_SHARE),
        ("alembic", Modo.ACCESS_EXCLUSIVE),
        ("api-1", Modo.ACCESS_SHARE),
        ("api-2", Modo.ROW_EXCLUSIVE),
        ("api-3", Modo.ACCESS_SHARE)])

print("== 3 s depois: lock_timeout")
quem, _ = fila.pop(0)
print(quem + "   canceling statement due to lock timeout")
resto = fila[:]
fila.clear()
chegam(resto)
```

```output
== ADD COLUMN
relatório ACCESS_SHARE     roda
alembic   ACCESS_EXCLUSIVE espera relatório
api-1     ACCESS_SHARE     espera alembic, na fila
api-2     ROW_EXCLUSIVE    espera alembic, na fila
api-3     ACCESS_SHARE     espera alembic, na fila
esperando: 4 de 5
== 3 s depois: lock_timeout
alembic   canceling statement due to lock timeout
api-1     ACCESS_SHARE     roda
api-2     ROW_EXCLUSIVE    roda
api-3     ACCESS_SHARE     roda
esperando: 0 de 5
```

```notes
48 = "O SELECT não conflita com o relatório, mas conflita com o ACCESS EXCLUSIVE que pediu antes."
53 = "A migration falhou, a API não."
47 = "Por padrão, um `upgrade head` no PostgreSQL é uma transação só."
```

```typescript name=fila-de-locks.ts
const MODOS = ["ACCESS_SHARE", "ROW_EXCLUSIVE",
  "SHARE_UPDATE_EXCLUSIVE", "SHARE",
  "ACCESS_EXCLUSIVE"] as const;
type Modo = typeof MODOS[number];

// com quem cada modo conflita (doc. do Postgres)
const CONFLITOS: Record<Modo, readonly Modo[]> = {
  ACCESS_SHARE: ["ACCESS_EXCLUSIVE"],
  ROW_EXCLUSIVE: ["SHARE", "ACCESS_EXCLUSIVE"],
  SHARE_UPDATE_EXCLUSIVE: [
    "SHARE_UPDATE_EXCLUSIVE",
    "SHARE", "ACCESS_EXCLUSIVE"],
  SHARE: ["ROW_EXCLUSIVE",
    "SHARE_UPDATE_EXCLUSIVE", "ACCESS_EXCLUSIVE"],
  ACCESS_EXCLUSIVE: MODOS,
};

type Pedido = { quem: string; modo: Modo };
const tem: Pedido[] = [];
let fila: Pedido[] = [];

// devolve quem bloqueia, ou null se roda
function bloqueio(modo: Modo): string | null {
  const c = CONFLITOS[modo];
  for (const t of tem)
    if (c.includes(t.modo)) return t.quem;
  for (const f of fila)
    if (c.includes(f.modo))
      return `${f.quem}, na fila`;
  return null;
}

function chegam(pedidos: Pedido[]) {
  for (const p of pedidos) {
    const b = bloqueio(p.modo);
    (b === null ? tem : fila).push(p);
    const estado = b === null ? "roda" : `espera ${b}`;
    console.log(
      `${p.quem.padEnd(9)} ${p.modo.padEnd(16)} ${estado}`);
  }
  console.log(`esperando: ${fila.length} de 5`);
}

console.log("== ADD COLUMN");
chegam([
  { quem: "relatório", modo: "ACCESS_SHARE" },
  { quem: "migration", modo: "ACCESS_EXCLUSIVE" },
  { quem: "api-1", modo: "ACCESS_SHARE" },
  { quem: "api-2", modo: "ROW_EXCLUSIVE" },
  { quem: "api-3", modo: "ACCESS_SHARE" },
]);

console.log("== 3 s depois: lock_timeout");
const migracao = fila.shift()!;
console.log(`${migracao.quem}    canceling`
  + " statement due to lock timeout");
const resto = fila;
fila = [];
chegam(resto);
```

```output
== ADD COLUMN
relatório ACCESS_SHARE     roda
migration ACCESS_EXCLUSIVE espera relatório
api-1     ACCESS_SHARE     espera migration, na fila
api-2     ROW_EXCLUSIVE    espera migration, na fila
api-3     ACCESS_SHARE     espera migration, na fila
esperando: 4 de 5
== 3 s depois: lock_timeout
migration    canceling statement due to lock timeout
api-1     ACCESS_SHARE     roda
api-2     ROW_EXCLUSIVE    roda
api-3     ACCESS_SHARE     roda
esperando: 0 de 5
```

```notes
27 = "O SELECT entra na fila atrás do ALTER."
55 = "A migration falhou, a API não."
```

```go name=fila_de_locks.go
package main

import (
	"fmt"
	"slices"
)

type Modo int

const (
	accessShare Modo = iota
	rowExclusive
	shareUpdateExclusive
	share
	accessExclusive
)

var nomes = [...]string{"ACCESS_SHARE",
	"ROW_EXCLUSIVE", "SHARE_UPDATE_EXCLUSIVE",
	"SHARE", "ACCESS_EXCLUSIVE"}

// com quem cada modo conflita (doc. do Postgres)
var conflitos = map[Modo][]Modo{
	accessShare:  {accessExclusive},
	rowExclusive: {share, accessExclusive},
	shareUpdateExclusive: {shareUpdateExclusive,
		share, accessExclusive},
	share: {rowExclusive, shareUpdateExclusive,
		accessExclusive},
	accessExclusive: {accessShare, rowExclusive,
		shareUpdateExclusive, share, accessExclusive},
}

type Pedido struct {
	quem string
	modo Modo
}

var tem, fila []Pedido

// devolve quem bloqueia, ou "" se roda
func bloqueio(p Pedido) string {
	c := conflitos[p.modo]
	for _, t := range tem {
		if slices.Contains(c, t.modo) {
			return t.quem
		}
	}
	for _, f := range fila {
		if slices.Contains(c, f.modo) {
			return f.quem + ", na fila"
		}
	}
	return ""
}

func chegam(pedidos []Pedido) {
	for _, p := range pedidos {
		estado := "roda"
		if b := bloqueio(p); b == "" {
			tem = append(tem, p)
		} else {
			fila = append(fila, p)
			estado = "espera " + b
		}
		fmt.Printf("%-9s %-16s %s\n",
			p.quem, nomes[p.modo], estado)
	}
	fmt.Printf("esperando: %d de 5\n", len(fila))
}

func main() {
	fmt.Println("== ADD COLUMN")
	chegam([]Pedido{
		{"relatório", accessShare},
		{"migrate", accessExclusive},
		{"api-1", accessShare},
		{"api-2", rowExclusive},
		{"api-3", accessShare},
	})

	fmt.Println("== 3 s depois: lock_timeout")
	migracao := fila[0]
	fmt.Println(migracao.quem + "   canceling" +
		" statement due to lock timeout")
	resto := slices.Clone(fila[1:])
	fila = nil
	chegam(resto)
}
```

```output
== ADD COLUMN
relatório ACCESS_SHARE     roda
migrate   ACCESS_EXCLUSIVE espera relatório
api-1     ACCESS_SHARE     espera migrate, na fila
api-2     ROW_EXCLUSIVE    espera migrate, na fila
api-3     ACCESS_SHARE     espera migrate, na fila
esperando: 4 de 5
== 3 s depois: lock_timeout
migrate   canceling statement due to lock timeout
api-1     ACCESS_SHARE     roda
api-2     ROW_EXCLUSIVE    roda
api-3     ACCESS_SHARE     roda
esperando: 0 de 5
```

```notes
49 = "O SELECT não conflita com o relatório, mas conflita com o ACCESS EXCLUSIVE que pediu antes."
84 = "A migration falhou, a API não."
```

```php name=fila_de_locks.php
<?php

declare(strict_types=1);

enum Modo
{
    case ACCESS_SHARE;
    case ROW_EXCLUSIVE;
    case SHARE_UPDATE_EXCLUSIVE;
    case SHARE;
    case ACCESS_EXCLUSIVE;

    // com quem cada modo conflita (doc. do Postgres)
    /** @return list<Modo> */
    public function conflitos(): array
    {
        return match ($this) {
            self::ACCESS_SHARE => [self::ACCESS_EXCLUSIVE],
            self::ROW_EXCLUSIVE => [
                self::SHARE, self::ACCESS_EXCLUSIVE],
            self::SHARE_UPDATE_EXCLUSIVE => [
                self::SHARE_UPDATE_EXCLUSIVE,
                self::SHARE, self::ACCESS_EXCLUSIVE],
            self::SHARE => [self::ROW_EXCLUSIVE,
                self::SHARE_UPDATE_EXCLUSIVE,
                self::ACCESS_EXCLUSIVE],
            self::ACCESS_EXCLUSIVE => self::cases(),
        };
    }
}

final class Tabela
{
    /** @var array<string, Modo> */
    private array $ativos = [];
    /** @var array<string, Modo> */
    public array $fila = [];

    // quem bloqueia este modo, ou null se roda
    private function bloqueio(Modo $modo): ?string
    {
        $conflitos = $modo->conflitos();
        foreach ($this->ativos as $quem => $ativo) {
            if (in_array($ativo, $conflitos, true)) {
                return $quem;
            }
        }
        foreach ($this->fila as $quem => $naFila) {
            if (in_array($naFila, $conflitos, true)) {
                return "$quem, na fila";
            }
        }
        return null;
    }

    /** @param array<string, Modo> $pedidos */
    public function chegar(array $pedidos): void
    {
        foreach ($pedidos as $quem => $modo) {
            $bloqueio = $this->bloqueio($modo);
            if ($bloqueio === null) {
                $this->ativos[$quem] = $modo;
            } else {
                $this->fila[$quem] = $modo;
            }
            printf("%-9s %-16s %s\n", $quem, $modo->name,
                $bloqueio ? "espera $bloqueio" : "roda");
        }
        echo "esperando: ", count($this->fila), " de 5\n";
    }
}

$tabela = new Tabela();
echo "== ADD COLUMN\n";
$tabela->chegar([
    "relatório" => Modo::ACCESS_SHARE,
    "flyway" => Modo::ACCESS_EXCLUSIVE,
    "api-1" => Modo::ACCESS_SHARE,
    "api-2" => Modo::ROW_EXCLUSIVE,
    "api-3" => Modo::ACCESS_SHARE,
]);

echo "== 3 s depois: lock_timeout\n";
unset($tabela->fila["flyway"]);
echo "flyway    canceling statement due to lock timeout\n";
$resto = $tabela->fila;
$tabela->fila = [];
$tabela->chegar($resto);
```

```output
== ADD COLUMN
relatório ACCESS_SHARE     roda
flyway    ACCESS_EXCLUSIVE espera relatório
api-1     ACCESS_SHARE     espera flyway, na fila
api-2     ROW_EXCLUSIVE    espera flyway, na fila
api-3     ACCESS_SHARE     espera flyway, na fila
esperando: 4 de 5
== 3 s depois: lock_timeout
flyway    canceling statement due to lock timeout
api-1     ACCESS_SHARE     roda
api-2     ROW_EXCLUSIVE    roda
api-3     ACCESS_SHARE     roda
esperando: 0 de 5
```

```notes
48 = "O SELECT não conflita com o relatório, mas conflita com o ACCESS EXCLUSIVE pedido antes dele."
84 = "A migration falhou, a API não."
```

```ruby name=fila_de_locks.rb
# com quem cada modo conflita (doc. do Postgres)
CONFLITOS = {
  access_share: %i[access_exclusive],
  row_exclusive: %i[share access_exclusive],
  share_update_exclusive: %i[share_update_exclusive share access_exclusive],
  share: %i[row_exclusive share_update_exclusive access_exclusive],
  access_exclusive: %i[access_share row_exclusive share_update_exclusive share access_exclusive]
}.freeze

Pedido = Data.define(:quem, :modo)

class Tabela
  attr_reader :fila

  def initialize
    @tem = []
    @fila = []
  end

  def chegam(pedidos)
    pedidos.each do |pedido|
      bloqueio = bloqueio_de(pedido.modo)
      (bloqueio ? @fila : @tem) << pedido
      estado = bloqueio ? "espera #{bloqueio}" : "roda"
      puts "#{pedido.quem.ljust(9)} #{pedido.modo.upcase.to_s.ljust(16)} #{estado}"
    end
    puts "esperando: #{@fila.size} de 5"
  end

  private

  # devolve quem bloqueia, ou nil se roda
  def bloqueio_de(modo)
    conflitos = CONFLITOS.fetch(modo)
    dono = @tem.find { conflitos.include?(it.modo) }
    return dono.quem if dono

    na_frente = @fila.find { conflitos.include?(it.modo) }
    "#{na_frente.quem}, na fila" if na_frente
  end
end

tabela = Tabela.new
puts "== ADD COLUMN"
pedidos = [
  Pedido.new("relatório", :access_share),
  Pedido.new("migração", :access_exclusive),
  Pedido.new("api-1", :access_share),
  Pedido.new("api-2", :row_exclusive),
  Pedido.new("api-3", :access_share)
]
tabela.chegam(pedidos)

puts "== 3 s depois: lock_timeout"
migracao = tabela.fila.shift
puts "#{migracao.quem.ljust(9)} canceling statement due to lock timeout"
resto = tabela.fila.slice!(0..)
tabela.chegam(resto)
```

```output
== ADD COLUMN
relatório ACCESS_SHARE     roda
migração  ACCESS_EXCLUSIVE espera relatório
api-1     ACCESS_SHARE     espera migração, na fila
api-2     ROW_EXCLUSIVE    espera migração, na fila
api-3     ACCESS_SHARE     espera migração, na fila
esperando: 4 de 5
== 3 s depois: lock_timeout
migração  canceling statement due to lock timeout
api-1     ACCESS_SHARE     roda
api-2     ROW_EXCLUSIVE    roda
api-3     ACCESS_SHARE     roda
esperando: 0 de 5
```

```notes
23 = "O SELECT espera o ACCESS EXCLUSIVE pedido antes."
56 = "Só a migration falhou."
```

## incidente-pg-locks.log

{{quiz:c2-incident-1}}

# O DDL que não trava

- Contra a duração, escolho a forma: ADD COLUMN sem default volátil, DROP e RENAME só mexem no catálogo; troca de tipo e default volátil reescrevem a tabela segurando o lock.
- CREATE INDEX comum pega SHARE e trava as escritas no build inteiro; o CONCURRENTLY não trava ninguém, mas não roda em transação e vai numa migration só dele.
- NOT NULL em tabela grande: CHECK NOT VALID, VALIDATE, e só então SET NOT NULL, que não varre.

## ideia.md

```md
# O DDL que não trava
- Lock forte é aceitável **se dura milissegundos**. O que pesa é o comando varrer ou reescrever a tabela segurando o lock.
- **Só catálogo**: ADD COLUMN sem default volátil (PostgreSQL 11+), DROP COLUMN, RENAME.
- **Reescreve ou varre**: ALTER COLUMN TYPE, default volátil, SET NOT NULL direto.
- **Índice**: `CREATE INDEX CONCURRENTLY`, sozinho numa migration, porque não roda dentro de transação.
- **NOT NULL**: `CHECK (col IS NOT NULL) NOT VALID` é instantâneo; `VALIDATE` varre sem bloquear leitura nem escrita; `SET NOT NULL` aproveita o CHECK.
```

```notes
5 = "O Flyway roda cada migration numa transação: ALTER seguido de CREATE INDEX no mesmo arquivo segura o ACCESS EXCLUSIVE até o índice acabar."
6 = "Num milhão de linhas, o SET NOT NULL levou 59 ms varrendo e 0,7 ms com o CHECK validado antes (PostgreSQL 16)."
```

```panel
kind = "table"
title = "Lock e custo de cada DDL"
header = ["Comando", "Lock", "Bloqueia", "Reescreve ou varre?"]
rows = [
  ["ADD COLUMN sem default", "ACCESS EXCLUSIVE", "tudo, por um instante", "não: só catálogo"],
  ["ADD COLUMN DEFAULT clock_timestamp()", "ACCESS EXCLUSIVE", "tudo", "reescreve"],
  ["ALTER COLUMN TYPE", "ACCESS EXCLUSIVE", "tudo", "reescreve"],
  ["SET NOT NULL", "ACCESS EXCLUSIVE", "tudo", "varre, sem CHECK válido"],
  ["CREATE INDEX", "SHARE", "INSERT, UPDATE, DELETE", "varre o build inteiro"],
  ["CREATE INDEX CONCURRENTLY", "SHARE UPDATE EXCLUSIVE", "só outro DDL", "varre duas vezes"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "Cada migration roda numa transação; `algorithm: :concurrently` pede `disable_ddl_transaction!`.",
  "Há `validate: false` e `validate_foreign_key`.",
]
```

## armadilha.sql

{{quiz:c3-trap-1}}

## incidente-tipo.log

{{quiz:c3-incident-1}}

# Expand/contract: duas versões, um banco

- No rolling update e no rollback, duas versões do código usam o mesmo banco: toda migration serve à atual e à anterior.
- Mudança que quebra vira releases: expand, grava nas duas, backfill, lê a nova e, depois, contract.
- O backfill vai fora da migration, em lotes curtos e retomáveis.

## ideia.md

```md
# Expand/contract: duas versões, um banco
- No rolling update, nova e antiga atendem juntas; o rollback traz a antiga ao banco da nova.
- Então **toda migration serve a duas versões**: a que roda e a anterior.
- Mudança que quebra (renomear, remover, trocar tipo) vira várias releases.
- **Expand**: coluna nova, nula. Código grava nas duas. Backfill. Leituras passam para a nova.
- **Contract**: drop numa release posterior, quando nenhuma versão no ar nem alvo de rollback usa o velho.
- **Backfill fora da migration**: lotes por faixa da PK (Primary Key, Chave Primária), pausa, retomável por `IS NULL`.
- Um UPDATE único segura locks de linha e gera WAL (Write-Ahead Log, Log de Escrita Antecipada) de uma vez: réplicas atrasam.
- Preço: 4 ou 5 deploys. Ganho: rollback seguro em cada passo.
```

```notes
4 = "Trocar tipo também: coluna nova, em vez do ALTER COLUMN TYPE do V33."
5 = "Alternativa: um trigger no banco copia de uma coluna para a outra."
```

```panel
kind = "flow"
title = "Os passos"
steps = [
  "expand: coluna nula",
  "v2 grava nas duas",
  "backfill",
  "v3 lê a nova",
  "contract: drop",
]
```

```panel
kind = "text"
title = "Um lote do backfill (keyset)"
lines = [
  "`UPDATE pedido SET valor_centavos = (valor * 100)::bigint`",
  "`WHERE id > :ultimo AND id <= :ultimo + 5000`",
  "`AND valor_centavos IS NULL;`",
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`remove_column` com o tipo tem rollback, mas a coluna volta vazia.",
]
```

## incidente-rename.log

{{quiz:c4-incident-1}}

## ExpandContract.java

```java
import java.util.List;
import java.util.Set;

public class ExpandContract {
    record Versao(String nome, List<String> usa,
                  List<String> grava) {}
    static final String V = "valor";
    static final String C = "valor_centavos";
    // v2 lê valor, v3 lê valor_centavos
    static final Versao
        v1 = new Versao("v1", List.of(V), List.of(V)),
        v2 = new Versao("v2",
            List.of(V, C), List.of(V, C)),
        v3 = new Versao("v3",
            List.of(V, C), List.of(V, C)),
        v4 = new Versao("v4", List.of(C), List.of(C));

    // null se a versão funciona com o esquema
    static String erro(Versao v, Set<String> cols,
                       Set<String> notNull) {
        for (var c : v.usa())
            if (!cols.contains(c)) return "falta " + c;
        for (var c : notNull)
            if (!v.grava().contains(c))
                return "INSERT sem " + c;
        return null;
    }

    static void passo(String nome, Set<String> cols,
            Set<String> notNull, Versao... noAr) {
        var s = new StringBuilder(
            "%-15s".formatted(nome));
        for (var v : noAr) {
            String e = erro(v, cols, notNull);
            s.append(" " + v.nome()).append(
                e == null ? " ok" : " QUEBRA: " + e);
        }
        System.out.println(s);
    }

    public static void main(String[] a) {
        var vc = Set.of(V, C);
        System.out.println("== uma migration só");
        passo("V20 converte", Set.of(C), Set.of(C),
            v1, v4);
        System.out.println("== expand/contract");
        passo("V20 expand", vc, Set.of(V), v1, v2);
        passo("V21 not null", vc, vc, v2, v3);
        passo("V22 valor nulo", vc, Set.of(C), v3, v4);
        passo("V23 contract", Set.of(C), Set.of(C), v4);
    }
}
```

```output
== uma migration só
V20 converte    v1 QUEBRA: falta valor v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 valor nulo  v3 ok v4 ok
V23 contract    v4 ok
```

```notes
23 = "NOT NULL que a versão não grava quebra o INSERT: por isso o V22 vem antes da v4."
44 = "A v1 roda nos pods antigos e é o alvo do rollback."
50 = "A v3 ainda grava valor: o contract espera ela sair do rollback."
```

```kotlin name=expand_contract.kt
const val V = "valor"
const val C = "valor_centavos"

data class Versao(
    val nome: String,
    val usa: Set<String>,
    val grava: Set<String> = usa,
)

// v2 lê valor, v3 lê valor_centavos
val v1 = Versao("v1", setOf(V))
val v2 = Versao("v2", setOf(V, C))
val v3 = Versao("v3", setOf(V, C))
val v4 = Versao("v4", setOf(C))

// null se a versão funciona com o esquema
fun erro(v: Versao, cols: Set<String>,
         notNull: Set<String>): String? {
    val falta = v.usa.firstOrNull { it !in cols }
    val sem = notNull.firstOrNull { it !in v.grava }
    return falta?.let { "falta $it" }
        ?: sem?.let { "INSERT sem $it" }
}

fun passo(nome: String, cols: Set<String>,
          notNull: Set<String>, vararg noAr: Versao) {
    val estados = noAr.joinToString(" ") { v ->
        val e = erro(v, cols, notNull)
        "${v.nome} ${e?.let { "QUEBRA: $it" } ?: "ok"}"
    }
    println("${nome.padEnd(15)} $estados")
}

fun main() {
    val vc = setOf(V, C)
    println("== uma migration só")
    passo("V20 converte", setOf(C), setOf(C), v1, v4)
    println("== expand/contract")
    passo("V20 expand", vc, setOf(V), v1, v2)
    passo("V21 not null", vc, vc, v2, v3)
    passo("V22 valor nulo", vc, setOf(C), v3, v4)
    passo("V23 contract", setOf(C), setOf(C), v4)
}
```

```output
== uma migration só
V20 converte    v1 QUEBRA: falta valor v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 valor nulo  v3 ok v4 ok
V23 contract    v4 ok
```

```notes
11 = "A v1 roda nos pods antigos e é o alvo do rollback."
20 = "NOT NULL que a versão não grava quebra o INSERT: por isso o V22 vem antes da v4."
41 = "A v3 ainda grava valor: o contract espera ela sair do rollback."
```

```python name=expand_contract.py
from dataclasses import dataclass

@dataclass(frozen=True)
class Versao:
    nome: str
    usa: tuple[str, ...]
    grava: tuple[str, ...]

V, C = "valor", "valor_centavos"
# v2 lê valor, v3 lê valor_centavos
v1 = Versao("v1", (V,), (V,))
v2 = Versao("v2", (V, C), (V, C))
v3 = Versao("v3", (V, C), (V, C))
v4 = Versao("v4", (C,), (C,))

# None se a versão funciona com o esquema
def erro(v, cols, not_null):
    for c in v.usa:
        if c not in cols:
            return "falta " + c
    for c in sorted(not_null):
        if c not in v.grava:
            return "INSERT sem " + c
    return None

def passo(nome, cols, not_null, *no_ar):
    partes = [f"{nome:<15}"]
    for v in no_ar:
        e = erro(v, cols, not_null)
        partes.append(
            f"{v.nome} {'ok' if e is None else 'QUEBRA: ' + e}")
    print(" ".join(partes))

vc = {V, C}
print("== uma migration só")
passo("V20 converte", {C}, {C}, v1, v4)
print("== expand/contract")
passo("V20 expand", vc, {V}, v1, v2)
passo("V21 not null", vc, vc, v2, v3)
passo("V22 valor nulo", vc, {C}, v3, v4)
passo("V23 contract", {C}, {C}, v4)
```

```output
== uma migration só
V20 converte    v1 QUEBRA: falta valor v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 valor nulo  v3 ok v4 ok
V23 contract    v4 ok
```

```notes
21 = "NOT NULL que a versão não grava quebra o INSERT: por isso o V22 vem antes da v4."
11 = "A v1 roda nos pods antigos e é o alvo do rollback."
13 = "A v3 ainda grava valor: o contract espera ela sair do rollback."
```

```typescript name=expand-contract.ts
type Versao = {
  nome: string;
  usa: string[];
  grava: string[];
};

const V = "valor", C = "valor_centavos";
// v2 lê valor, v3 lê valor_centavos
const versao = (nome: string, ...cols: string[]) =>
  ({ nome, usa: cols, grava: cols });
const v1 = versao("v1", V), v2 = versao("v2", V, C),
  v3 = versao("v3", V, C), v4 = versao("v4", C);

// null se a versão funciona com o esquema
function erro(v: Versao, cols: Set<string>,
    notNull: Set<string>): string | null {
  for (const c of v.usa)
    if (!cols.has(c)) return `falta ${c}`;
  for (const c of notNull)
    if (!v.grava.includes(c))
      return `INSERT sem ${c}`;
  return null;
}

function passo(nome: string, cols: Set<string>,
    notNull: Set<string>, ...noAr: Versao[]) {
  let s = nome.padEnd(15);
  for (const v of noAr) {
    const e = erro(v, cols, notNull);
    s += ` ${v.nome}`
      + (e === null ? " ok" : ` QUEBRA: ${e}`);
  }
  console.log(s);
}

const vc = new Set([V, C]);
const so = (c: string) => new Set([c]);
console.log("== uma migration só");
passo("V20 converte", so(C), so(C), v1, v4);
console.log("== expand/contract");
passo("V20 expand", vc, so(V), v1, v2);
passo("V21 not null", vc, vc, v2, v3);
passo("V22 valor nulo", vc, so(C), v3, v4);
passo("V23 contract", so(C), so(C), v4);
```

```output
== uma migration só
V20 converte    v1 QUEBRA: falta valor v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 valor nulo  v3 ok v4 ok
V23 contract    v4 ok
```

```notes
19 = "NOT NULL sem gravar quebra INSERT: V22 antes da v4."
11 = "v1: pods antigos, alvo do rollback."
12 = "A v3 ainda grava valor."
```

```go name=expand_contract.go
package main

import (
	"fmt"
	"slices"
)

type Versao struct {
	nome       string
	usa, grava []string
}

const V, C = "valor", "valor_centavos"

// v2 lê valor, v3 lê valor_centavos
var (
	v1 = Versao{"v1", []string{V}, []string{V}}
	v2 = Versao{"v2", []string{V, C}, []string{V, C}}
	v3 = Versao{"v3", []string{V, C}, []string{V, C}}
	v4 = Versao{"v4", []string{C}, []string{C}}
)

// "" se a versão funciona com o esquema
func erro(v Versao, cols, notNull []string) string {
	for _, c := range v.usa {
		if !slices.Contains(cols, c) {
			return "falta " + c
		}
	}
	for _, c := range notNull {
		if !slices.Contains(v.grava, c) {
			return "INSERT sem " + c
		}
	}
	return ""
}

func passo(nome string, cols, notNull []string,
	noAr ...Versao) {
	fmt.Printf("%-15s", nome)
	for _, v := range noAr {
		estado := "ok"
		if e := erro(v, cols, notNull); e != "" {
			estado = "QUEBRA: " + e
		}
		fmt.Print(" ", v.nome, " ", estado)
	}
	fmt.Println()
}

func main() {
	vc, v, c := []string{V, C}, []string{V}, []string{C}
	fmt.Println("== uma migration só")
	passo("V20 converte", c, c, v1, v4)
	fmt.Println("== expand/contract")
	passo("V20 expand", vc, v, v1, v2)
	passo("V21 not null", vc, vc, v2, v3)
	passo("V22 valor nulo", vc, c, v3, v4)
	passo("V23 contract", c, c, v4)
}
```

```output
== uma migration só
V20 converte    v1 QUEBRA: falta valor v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 valor nulo  v3 ok v4 ok
V23 contract    v4 ok
```

```notes
30 = "NOT NULL que a versão não grava quebra o INSERT: por isso o V22 vem antes da v4."
17 = "A v1 roda nos pods antigos: alvo do rollback."
19 = "A v3 ainda grava valor: o contract espera."
```

```php name=expandir_contrair.php
<?php

declare(strict_types=1);

const ANTIGA = "valor";
const COLUNA_NOVA = "valor_centavos";

final readonly class Versao
{
    /**
     * @param list<string> $usa
     * @param list<string> $grava
     */
    public function __construct(public string $nome,
        public array $usa, public array $grava) {}

    // null se a versão funciona com o esquema
    /**
     * @param list<string> $colunas
     * @param list<string> $notNull
     */
    public function erro(array $colunas, array $notNull): ?string
    {
        $faltando = array_diff($this->usa, $colunas);
        if ($faltando !== []) {
            return "falta " . array_first($faltando);
        }
        $semValor = array_diff($notNull, $this->grava);
        return $semValor !== []
            ? "INSERT sem " . array_first($semValor) : null;
    }
}

/**
 * @param list<string> $colunas
 * @param list<string> $notNull
 */
function passo(string $nome, array $colunas, array $notNull,
    Versao ...$vivas): void
{
    $linha = str_pad($nome, 15);
    foreach ($vivas as $versao) {
        $erro = $versao->erro($colunas, $notNull);
        $linha .= " {$versao->nome} "
            . ($erro === null ? "ok" : "QUEBRA: $erro");
    }
    echo $linha, "\n";
}

// v2 lê valor, v3 lê valor_centavos
$v1 = new Versao("v1", [ANTIGA], [ANTIGA]);
$v2 = new Versao("v2", [ANTIGA, COLUNA_NOVA], [ANTIGA, COLUNA_NOVA]);
$v3 = new Versao("v3", [ANTIGA, COLUNA_NOVA], [ANTIGA, COLUNA_NOVA]);
$v4 = new Versao("v4", [COLUNA_NOVA], [COLUNA_NOVA]);

$ambas = [ANTIGA, COLUNA_NOVA];
echo "== uma migration só\n";
passo("V20 converte", [COLUNA_NOVA], [COLUNA_NOVA], $v1, $v4);
echo "== expand/contract\n";
passo("V20 expand", $ambas, [ANTIGA], $v1, $v2);
passo("V21 not null", $ambas, $ambas, $v2, $v3);
passo("V22 valor nulo", $ambas, [COLUNA_NOVA], $v3, $v4);
passo("V23 contract", [COLUNA_NOVA], [COLUNA_NOVA], $v4);
```

```output
== uma migration só
V20 converte    v1 QUEBRA: falta valor v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 valor nulo  v3 ok v4 ok
V23 contract    v4 ok
```

```notes
26 = "`array_first()` (PHP 8.5) devolve o primeiro valor."
28 = "Coluna NOT NULL que a versão não grava quebra o INSERT: V22 vem antes da v4."
```

```ruby name=expandir_contrair.rb
Versao = Data.define(:nome, :usa, :grava) do
  def self.de(nome, *colunas) = new(nome:, usa: colunas, grava: colunas)

  # nil se a versão funciona com o esquema
  def erro(cols, not_null)
    falta = (usa - cols).first
    return "falta #{falta}" if falta

    sem = (not_null - grava).first
    "INSERT sem #{sem}" if sem
  end
end

V = "valor".freeze
C = "valor_centavos".freeze
# v2 lê valor, v3 lê valor_centavos
v1 = Versao.de("v1", V)
v2 = Versao.de("v2", V, C)
v3 = Versao.de("v3", V, C)
v4 = Versao.de("v4", C)

def passo(nome, cols, not_null, *no_ar)
  estados = no_ar.map do |v|
    erro = v.erro(cols, not_null)
    "#{v.nome} #{erro ? "QUEBRA: #{erro}" : "ok"}"
  end
  puts "#{nome.ljust(15)} #{estados.join(" ")}"
end

vc = [V, C]
puts "== uma migration só"
passo("V20 converte", [C], [C], v1, v4)
puts "== expand/contract"
passo("V20 expand", vc, [V], v1, v2)
passo("V21 not null", vc, vc, v2, v3)
passo("V22 valor nulo", vc, [C], v3, v4)
passo("V23 contract", [C], [C], v4)
```

```output
== uma migration só
V20 converte    v1 QUEBRA: falta valor v4 ok
== expand/contract
V20 expand      v1 ok v2 ok
V21 not null    v2 ok v3 ok
V22 valor nulo  v3 ok v4 ok
V23 contract    v4 ok
```

```notes
10 = "NOT NULL que a versão não grava quebra o INSERT."
17 = "v1: pods antigos e alvo do rollback."
19 = "v3 ainda grava valor."
```

# Mais fundo: o que o entrevistador cava

- CONCURRENTLY que falha deixa o índice INVALID, e o IF NOT EXISTS esconde: o script refeito faz DROP INDEX CONCURRENTLY IF EXISTS antes.
- lock_timeout limita a espera e statement_timeout a duração; o script do índice usa statement_timeout = 0.
- Migration lenta na subida morre pelo probe: times maiores migram num Job. O advisory lock transacional do Flyway trava o CONCURRENTLY.
- Branches paralelas: check no CI, versão por data e hora e renumerar antes do merge; outOfOrder em produção, não.

## incidente-indice-invalido.log

{{quiz:c5-incident-1}}

## ideia.md

```md
# A migration fora da subida
- Cinco pods sobem juntos: o **advisory lock** do Flyway deixa um migrar; os outros esperam e acham tudo feito.
- Migration lenta na subida segura o pod até o probe matá-lo no meio.
- Times maiores migram num **Job** do Kubernetes ou num passo do pipeline, com `spring.flyway.enabled=false` na aplicação.
- Dois timeouts: `lock_timeout` limita a **espera**, `statement_timeout` limita a **duração**.
- Um índice grande pode levar uma hora: um `statement_timeout` global o mataria no meio e deixaria outro INVALID.
```

```notes
6 = "Só no script do índice: `SET statement_timeout = 0`, mantendo o `lock_timeout`."
```

```panel
kind = "table"
title = "Branches paralelas"
caption = "O que funciona: check no CI (Continuous Integration, Integração Contínua), versão por data e hora (`V20261103_1412__…`), que deixa colisão rara, e renumerar antes do merge."
header = ["Caso", "O que o Flyway faz"]
rows = [
  ["duas V31", "recusa versão duplicada e falha na subida"],
  ["V31 entra depois da V32 aplicada", "não aplica; validate falha: Detected resolved migration not applied to database"],
  ["`outOfOrder=true`", "aplica, e produção roda uma ordem que nenhum ambiente testou"],
]
```

```panel
kind = "text"
track = "ruby"
title = "Rails"
lines = [
  "`db:migrate` roda toda versão que falta em `schema_migrations`, mesmo mais antiga que a última aplicada.",
]
```

## incidente-concurrently-preso.log

{{quiz:c5-incident-2}}
