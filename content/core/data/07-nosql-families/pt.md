+++
title = "Famílias NoSQL"
npc = "Agrimensora Nívea Trilha"
hello = [
  "Túnel bom é cavado para onde o povo mais anda.",
  "Primeiro me diga quais perguntas você faz. Depois eu desenho o mapa.",
]
after = "Embuta o que anda junto. O que cresce sem fim ganha túnel próprio."

[techniques.embed-bounded]
name = "Embutir só o limitado"
desc = "Embuta o que é lido junto e tem tamanho limitado; o que cresce sem fim vai para outra coleção."

[techniques.atomic-document-op]
name = "Um documento, uma operação"
desc = "No MongoDB, $push e $inc no mesmo documento são atômicos, sem transação multi-documento."

[techniques.write-majority]
name = "Write concern majority"
desc = "A escrita só é confirmada quando a maioria do replica set a tem, e sobrevive à troca de primário."
+++

# A pergunta escolhe o banco

- O relacional junta na hora da consulta; o NoSQL guarda já no formato da pergunta mais feita.
- Cada família faz uma pergunta voar: chave-valor pela chave, documento pelo agregado, colunar larga pela chave de partição.
- Começo pelos padrões de acesso, não pelo schema. PostgreSQL segue padrão no núcleo, e o jsonb cobre a parte flexível.
- Pergunta nova em colunar larga é tabela nova, alimentada na escrita, nunca ALLOW FILTERING.

## ideia.md

```md
# Modele pela pergunta, não pela moda
- O relacional, de **SQL** (Structured Query Language, Linguagem de Consulta Estruturada), junta na hora da consulta.
- O **NoSQL** (Not only SQL, Não Só SQL) guarda no formato da pergunta mais feita: a resposta é montada **na escrita**.
- **Chave-valor** acha pela chave. **Documento** traz o agregado inteiro em **JSON** (JavaScript Object Notation, Notação de Objetos JavaScript).
- **Colunar larga** só responde rápido com a chave de partição.
- O preço: perder JOIN, transação entre registros, consulta livre e, às vezes, consistência forte.
- O **PostgreSQL** segue como padrão do núcleo transacional.
```

```notes
4 = "`$lookup` em toda tela é sinal de que o modelo foi desenhado como tabelas."
7 = "`jsonb` com índice GIN (Generalized Inverted Index, Índice Invertido Generalizado) cobre a parte flexível sem sair do banco."
```

```panel
kind = "table"
title = "Cada família, uma pergunta"
caption = "Grafo e série temporal: saiba reconhecer. O dia a dia em Java é documento e chave-valor."
header = ["Família", "Voa", "Dói"]
rows = [
  ["Chave-valor (Redis)", "\"sessão 8f3a?\"", "busca fora da chave"],
  ["Documento (MongoDB)", "\"o pedido 981 inteiro\"", "relatório entre coleções"],
  ["Colunar larga (Cassandra)", "\"sensor 12 hoje\", milhões de escritas/s", "filtro fora da chave"],
  ["Grafo (Neo4j)", "\"contas a 3 transferências desta\"", "somar milhões de registros"],
  ["Série temporal (InfluxDB)", "\"latência por minuto\"", "mudar ponto antigo"],
]
```

## incidente-filtering.log

{{quiz:c1-incident-1}}

# Embutir ou referenciar

- Em documento a ordem inverte: listo as perguntas e a frequência delas, e desenho para a mais frequente ler um documento só.
- Embuto o que é lido junto, pertence ao pai e tem tamanho limitado, como os itens do pedido.
- Referencio o que é compartilhado, muda sozinho ou cresce sem limite, como o cadastro do cliente ou as avaliações.
- Copiar um resumo é certo quando ele é fato congelado, como o preço pago, ou quase nunca muda.
- Array sem limite fica lento muito antes do teto de 16 MiB: cada nova entrada regrava o documento inteiro.

## ideia.md

```md
# Embutir ou referenciar
- No relacional, normalizo e penso nas consultas depois. Em documento, a ordem **inverte**: primeiro as perguntas e quantas vezes rodam.
- É a pasta do cliente: grampear a nota ou anotar "ver nota 4471".
- **Embuta** o que é lido junto, é do pai e tem tamanho limitado: os itens do pedido.
- **Referencie** o que é compartilhado, muda sozinho ou cresce sem limite: outra coleção, com o id do pai.
- **Copie um resumo** se ele quase nunca muda ou deve ficar congelado: o preço pago é fato histórico, não referência ao preço atual.
```

```notes
6 = "O e-mail copiado em cada pedido custou 4 escritas, e entre a 1ª e a 4ª alguém lê o velho. O pedido precisava do e-mail atual?"
```

```panel
kind = "table"
title = "Mesmo pedido, três modelos"
caption = "Referência em documento é o relacional sem a ajuda do banco: a aplicação faz o JOIN."
header = ["Padrão", "Embutido", "Referências", "Tabelas (SQL)"]
rows = [
  ["Tela do pedido 981", "1 lido, 1 ida", "8 lidos, 4 idas", "8 lidos, 1 ida (JOIN)"],
  ["Ana trocou de e-mail", "4 escritos", "1 escrito", "1 escrito"],
  ["Adicionar item", "1 documento, atômico", "2 registros, transação", "2 registros, transação"],
]
```

## armadilha.java

{{quiz:c2-trap-1}}

## Avaliacoes.java

```java
public class Avaliacoes {
    public static void main(String[] args) {
        long kb = 1024, mb = kb * kb;
        long porAval = 200;  // bytes (suposição)
        long doc = 500;      // produto sem avaliações
        long embutido = 0, separado = 0;
        for (int n = 1; n <= 20_000; n++) {
            doc += porAval;
            embutido += doc;       // regrava tudo
            separado += porAval;   // 1 doc novo
            if (n == 1_000 || n == 20_000) {
                System.out.println(n + " avaliações:");
                System.out.println("  documento: "
                    + doc / kb + " KB");
                System.out.println("  embutido gravou "
                    + embutido / mb + " MB");
                System.out.println("  separado gravou "
                    + separado / kb + " KB");
            }
        }
        long teto = 16 * mb;   // 16 MiB por documento
        System.out.println("teto: "
            + (teto - 500) / porAval + " avaliações");
        System.out.println("a tela mostra 5 e lê "
            + doc / kb + " KB");
    }
}
```

```output
1000 avaliações:
  documento: 195 KB
  embutido gravou 95 MB
  separado gravou 195 KB
20000 avaliações:
  documento: 3906 KB
  embutido gravou 38158 MB
  separado gravou 3906 KB
teto: 83883 avaliações
a tela mostra 5 e lê 3906 KB
```

```notes
9 = "Cada `$push` regrava o documento inteiro: o custo de uma avaliação nova cresce com o tamanho do produto."
21 = "16 MiB é o limite do BSON (Binary JSON, JSON Binário), o formato do documento. A lentidão chega muito antes."
24 = "A saída: coleção `avaliacoes` com `produtoId` indexado, mais um resumo no produto."
```

```kotlin name=avaliacoes.kt
const val KB = 1024L
const val MB = KB * KB

fun main() {
    val porAval = 200L   // bytes (suposição)
    var doc = 500L       // produto sem avaliações
    var embutido = 0L
    var separado = 0L
    for (n in 1..20_000) {
        doc += porAval
        embutido += doc        // regrava tudo
        separado += porAval    // 1 doc novo
        if (n == 1_000 || n == 20_000) {
            println("$n avaliações:")
            println("  documento: ${doc / KB} KB")
            println("  embutido gravou ${embutido / MB} MB")
            println("  separado gravou ${separado / KB} KB")
        }
    }
    val teto = 16 * MB   // 16 MiB por documento
    val max = (teto - 500) / porAval
    println("teto: $max avaliações")
    println("a tela mostra 5 e lê ${doc / KB} KB")
}
```

```output
1000 avaliações:
  documento: 195 KB
  embutido gravou 95 MB
  separado gravou 195 KB
20000 avaliações:
  documento: 3906 KB
  embutido gravou 38158 MB
  separado gravou 3906 KB
teto: 83883 avaliações
a tela mostra 5 e lê 3906 KB
```

```notes
11 = "Cada `$push` regrava o documento inteiro: o custo de uma avaliação nova cresce com o tamanho do produto."
20 = "16 MiB é o limite do BSON (Binary JSON, JSON Binário), o formato do documento. A lentidão chega muito antes."
23 = "A saída: coleção `avaliacoes` com `produtoId` indexado, mais um resumo no produto."
```

```python name=avaliacoes.py
KB = 1024
MB = KB * KB
POR_AVALIACAO = 200  # bytes (premissa)
BASE = 500        # produto sem avaliações

def relatar(n: int, doc: int,
           embutido: int, separado: int) -> None:
    print(f"{n} avaliações:")
    print(f"  documento: {doc // KB} KB")
    print(f"  embutindo gravou {embutido // MB} MB")
    print(f"  separando gravou {separado // KB} KB")

doc = BASE
embutido = separado = 0
for n in range(1, 20_001):
    doc += POR_AVALIACAO
    embutido += doc          # regrava tudo
    separado += POR_AVALIACAO   # 1 doc novo
    if n in (1_000, 20_000):
        relatar(n, doc, embutido, separado)

teto = 16 * MB  # 16 MiB por documento
print(f"teto: {(teto - BASE) // POR_AVALIACAO} avaliações")
print(f"a tela mostra 5 e lê {doc // KB} KB")
```

```output
1000 avaliações:
  documento: 195 KB
  embutindo gravou 95 MB
  separando gravou 195 KB
20000 avaliações:
  documento: 3906 KB
  embutindo gravou 38158 MB
  separando gravou 3906 KB
teto: 83883 avaliações
a tela mostra 5 e lê 3906 KB
```

```notes
17 = "Cada `$push` regrava o documento inteiro: o custo de uma avaliação nova cresce com o tamanho do produto."
22 = "16 MiB é o limite do BSON (Binary JSON), o formato do documento. A lentidão vem muito antes."
23 = "A saída: coleção `avaliacoes` com `produtoId` indexado, mais um resumo no produto."
```

```typescript name=avaliacoes.ts
const kb = 1024, mb = kb * kb;
const porAval = 200;  // bytes (suposição)
let doc = 500;        // produto sem avaliações
let embutido = 0, separado = 0;
const inteiro = (bytes: number, unidade: number) =>
  Math.floor(bytes / unidade);

for (let n = 1; n <= 20_000; n++) {
  doc += porAval;
  embutido += doc;       // regrava tudo
  separado += porAval;   // 1 doc novo
  if (n === 1_000 || n === 20_000) {
    console.log(`${n} avaliações:`);
    console.log(`  documento: ${inteiro(doc, kb)} KB`);
    console.log(
      `  embutido gravou ${inteiro(embutido, mb)} MB`);
    console.log(
      `  separado gravou ${inteiro(separado, kb)} KB`);
  }
}
const teto = 16 * mb; // 16 MiB por documento
console.log(
  `teto: ${inteiro(teto - 500, porAval)} avaliações`);
console.log(
  `a tela mostra 5 e lê ${inteiro(doc, kb)} KB`);
```

```output
1000 avaliações:
  documento: 195 KB
  embutido gravou 95 MB
  separado gravou 195 KB
20000 avaliações:
  documento: 3906 KB
  embutido gravou 38158 MB
  separado gravou 3906 KB
teto: 83883 avaliações
a tela mostra 5 e lê 3906 KB
```

```notes
10 = "Cada `$push` regrava o documento inteiro: o custo de uma avaliação nova cresce com o tamanho do produto."
21 = "16 MiB é o limite do BSON (Binary JSON, JSON Binário), o formato do documento. A lentidão chega muito antes."
25 = "A saída: coleção `avaliacoes` com `produtoId` indexado, mais um resumo no produto."
```

```go name=avaliacoes.go
package main

import "fmt"

const (
	KB           = 1024
	MB           = KB * KB
	porAvaliacao = 200 // bytes (suposição)
	base         = 500 // produto sem avaliações
)

func main() {
	doc, embutido, separado := base, 0, 0
	for n := 1; n <= 20_000; n++ {
		doc += porAvaliacao
		embutido += doc          // reescreve tudo
		separado += porAvaliacao // 1 doc novo
		if n == 1_000 || n == 20_000 {
			fmt.Printf("%d avaliações:\n", n)
			fmt.Printf("  documento: %d KB\n", doc/KB)
			fmt.Printf("  embutido gravou %d MB\n",
				embutido/MB)
			fmt.Printf("  separado gravou %d KB\n",
				separado/KB)
		}
	}
	const teto = 16 * MB // 16 MiB por documento
	fmt.Printf("teto: %d avaliações\n",
		(teto-base)/porAvaliacao)
	fmt.Printf("a tela mostra 5 e lê %d KB\n",
		doc/KB)
}
```

```output
1000 avaliações:
  documento: 195 KB
  embutido gravou 95 MB
  separado gravou 195 KB
20000 avaliações:
  documento: 3906 KB
  embutido gravou 38158 MB
  separado gravou 3906 KB
teto: 83883 avaliações
a tela mostra 5 e lê 3906 KB
```

```notes
15 = "Cada `$push` reescreve o documento inteiro: o custo da avaliação nova cresce com o tamanho do produto."
27 = "16 MiB é o limite do BSON (Binary JSON), o formato do documento. A lentidão vem muito antes."
30 = "A saída: coleção `avaliacoes` com `produtoId` indexado, e um resumo no produto."
```

```ruby name=avaliacoes.rb
KB = 1024
MB = KB * KB
POR_AVALIACAO = 200 # bytes (suposição)
BASE = 500 # produto sem avaliações

def relatar(count, doc, embutido, separado)
  puts "#{count} avaliações:"
  puts "  documento: #{doc / KB} KB"
  puts "  embutido gravou #{embutido / MB} MB"
  puts "  separado gravou #{separado / KB} KB"
end

doc = BASE
embutido = separado = 0
(1..20_000).each do |n|
  doc += POR_AVALIACAO
  embutido += doc # regrava tudo
  separado += POR_AVALIACAO # 1 doc novo
  relatar(n, doc, embutido, separado) if [1_000, 20_000].include?(n)
end

teto = 16 * MB # 16 MiB por documento
puts "teto: #{(teto - BASE) / POR_AVALIACAO} avaliações"
puts "a tela mostra 5 e lê #{doc / KB} KB"
```

```output
1000 avaliações:
  documento: 195 KB
  embutido gravou 95 MB
  separado gravou 195 KB
20000 avaliações:
  documento: 3906 KB
  embutido gravou 38158 MB
  separado gravou 3906 KB
teto: 83883 avaliações
a tela mostra 5 e lê 3906 KB
```

```notes
17 = "Cada `$push` regrava o documento inteiro: o custo de uma avaliação nova cresce com o tamanho do produto."
22 = "16 MiB é o limite do BSON (Binary JSON, JSON Binário), o formato do documento. A lentidão chega muito antes."
24 = "A saída: coleção `avaliacoes` com `produtoId` indexado, mais um resumo no produto."
```

# Um documento, uma operação

- Uma operação num documento só é atômica: $push e $inc na mesma updateOne vão juntos, sem transação.
- Ler, mudar em Java e salvar o documento inteiro perde a escrita do vizinho: mando $push e $inc ao banco, ou uso @Version.
- Entre documentos, transação multi-documento custa mais: embuto o que muda junto.
- Índice composto pela regra ESR, conferido no explain: IXSCAN com chaves examinadas perto das devolvidas.
- No Spring Data MongoDB, @CompoundIndex não cria índice desde a 3.0: o índice vai numa migração.

## ideia.md

```md
# Um documento, uma operação
- Uma operação num documento só é **atômica**, mesmo mexendo em vários campos.
- Ler, mudar em Java e dar `save()` no documento inteiro **sobrescreve** quem gravou no meio.
- Entre documentos, **transação multi-documento**: existe desde a 4.0 em replica set, e custa mais.
- Índice composto pela regra **ESR** (Equality, Sort, Range: Igualdade, Ordenação, Intervalo).
- No `explain`, **COLLSCAN** lê a coleção toda; **IXSCAN** vai pelo índice.
```

```notes
4 = "Em cluster sharded, só desde a 4.2. Modelar para mudar um documento só sai mais barato."
5 = "`@CompoundIndex` só declara: desde o Spring Data 3.0, `auto-index-creation` vem desligado."
6 = "Compare chaves examinadas (totalKeysExamined) com devolvidos (nReturned): perto de 1 para 1 é bom."
```

```ruby name=ideia.md
# Um documento, uma operação
- Uma operação num documento só é **atômica**, mesmo mexendo em vários campos.
- Mudar um array em Ruby e dar `save` manda `$set` com o **array inteiro**: **sobrescreve** quem gravou no meio.
- Entre documentos, **transação multi-documento**: existe desde a 4.0 em replica set, e custa mais.
- Índice composto pela regra **ESR** (Equality, Sort, Range: Igualdade, Ordenação, Intervalo).
- No `explain`, **COLLSCAN** lê a coleção toda; **IXSCAN** vai pelo índice.
```

```notes
3 = "No Mongoid, `push` e `inc` soltos são dois updates; dentro de `atomically`, saem num só."
4 = "Em cluster sharded, só desde a 4.2. Mudar um documento só é mais barato."
5 = "No Mongoid, `index` só declara: quem cria é `rake db:mongoid:create_indexes`, no deploy."
6 = "totalKeysExamined perto de nReturned é bom."
```

```panel
kind = "table"
title = "ESR: pedidos da Ana, mais novos primeiro"
caption = "Igualdade (cliente) primeiro, ordenação (data) depois: o índice já entrega em ordem, sem ordenar em memória."
header = ["Índice", "Plano (mongosh)", "Examinados"]
rows = [
  ["nenhum", "`SORT <- COLLSCAN`", "4"],
  ["`{ 'cliente.id': 1, criadoEm: -1 }`", "`FETCH <- IXSCAN`", "3"],
]
```

## armadilha.java

{{quiz:c3-trap-1}}

## ItemPerdido.java

```java
import java.util.*;

public class ItemPerdido {
    record Pedido(List<String> itens, long total) {
        Pedido com(String item, long v) {
            var l = new ArrayList<>(itens);
            l.add(item);
            return new Pedido(l, total + v);
        }
    }

    static Pedido banco; // o documento 981

    public static void main(String[] a) {
        long caneca = 4500; // centavos
        // dois cliques em "Adicionar caneca"
        banco = novo();
        var r1 = banco; // findById do 1º clique
        var r2 = banco; // findById do 2º clique
        banco = r1.com("CAN-01", caneca); // save
        banco = r2.com("CAN-01", caneca); // save
        mostrar("save inteiro", banco);

        banco = novo();
        pushInc("CAN-01", caneca);
        pushInc("CAN-01", caneca);
        mostrar("push+inc no banco", banco);
    }

    // updateOne com $push e $inc: o servidor
    // aplica a mudança na versão atual
    static synchronized void pushInc(
            String item, long v) {
        banco = banco.com(item, v);
    }

    static Pedido novo() {
        return new Pedido(List.of(
            "CAF-500 x2", "FIL-103", "CAN-01"), 11730);
    }

    static void mostrar(String s, Pedido p) {
        System.out.println(s + ": "
            + p.itens().size() + " itens, R$ "
            + p.total() / 100 + ","
            + p.total() % 100);
    }
}
```

```output
save inteiro: 4 itens, R$ 162,30
push+inc no banco: 5 itens, R$ 207,30
```

```notes
21 = "É o `findById` + `save` da armadilha: o 2º save grava a cópia lida antes do 1º. Esperado: 5 itens."
32 = "O MongoDB garante isso por documento, sem você escrever lock."
```

```kotlin name=item_perdido.kt
data class Pedido(
    val itens: List<String>, val total: Long,
) {
    fun com(item: String, v: Long) =
        Pedido(itens + item, total + v)
}

fun novo() = Pedido(
    listOf("CAF-500 x2", "FIL-103", "CAN-01"), 11730)

var banco = novo() // o documento 981

// updateOne com $push e $inc: o servidor
// aplica a mudança na versão atual
@Synchronized
fun pushInc(item: String, v: Long) {
    banco = banco.com(item, v)
}

fun mostrar(s: String, p: Pedido) {
    println("$s: ${p.itens.size} itens, " +
        "R$ ${p.total / 100},${p.total % 100}")
}

fun main() {
    val caneca = 4500L // centavos
    // dois cliques em "Adicionar caneca"
    val r1 = banco // leitura do 1º clique
    val r2 = banco // leitura do 2º clique
    banco = r1.com("CAN-01", caneca) // regrava
    banco = r2.com("CAN-01", caneca) // regrava
    mostrar("save inteiro", banco)

    banco = novo()
    pushInc("CAN-01", caneca)
    pushInc("CAN-01", caneca)
    mostrar("push+inc no banco", banco)
}
```

```output
save inteiro: 4 itens, R$ 162,30
push+inc no banco: 5 itens, R$ 207,30
```

```notes
15 = "O MongoDB garante isso por documento, sem você escrever lock."
31 = "É o ler e regravar da armadilha: a 2ª gravação usa a cópia lida antes da 1ª. Esperado: 5 itens."
```

```python name=item_perdido.py
from dataclasses import dataclass

@dataclass(frozen=True)
class Pedido:
    itens: tuple[str, ...]
    total: int  # centavos

    def com(
        self, item: str, valor: int
    ) -> "Pedido":
        return Pedido((*self.itens, item), self.total + valor)

def novo() -> Pedido:
    return Pedido(("CAF-500 x2", "FLT-103", "CAN-01"), 11730)

banco = novo()  # documento 981

# updateOne: $push + $inc
def push_inc(item: str, valor: int) -> None:
    global banco
    banco = banco.com(item, valor)

def mostra(como: str) -> None:
    reais, centavos = divmod(banco.total, 100)
    print(f"{como}: {len(banco.itens)} itens, "
          f"R$ {reais}.{centavos:02}")

CANECA = 4500  # centavos
# dois cliques em "Adicionar caneca"
r1 = banco  # 1º clique
r2 = banco  # 2º clique
banco = r1.com("CAN-01", CANECA)  # replace_one
banco = r2.com("CAN-01", CANECA)  # replace_one
mostra("save inteiro")

banco = novo()
push_inc("CAN-01", CANECA)
push_inc("CAN-01", CANECA)
mostra("push+inc no banco")
```

```output
save inteiro: 4 itens, R$ 162.30
push+inc no banco: 5 itens, R$ 207.30
```

```notes
33 = "A armadilha: o 2º grava a cópia antiga. Esperado: 5 itens."
20 = "Garantido por documento, sem lock."
```

```typescript name=item-perdido.ts
type Pedido = { itens: string[]; total: number };

const com = (p: Pedido, item: string, v: number): Pedido =>
  ({ itens: [...p.itens, item], total: p.total + v });

const novo = (): Pedido => ({
  itens: ["CAF-500 x2", "FIL-103", "CAN-01"],
  total: 11730,
});

let banco = novo(); // o documento 981

// updateOne com $push e $inc: o servidor
// aplica a mudança na versão atual
function pushInc(item: string, v: number) {
  banco = com(banco, item, v);
}

function mostrar(s: string, p: Pedido) {
  const centavos = String(p.total % 100).padStart(2, "0");
  console.log(`${s}: ${p.itens.length} itens, R$ `
    + `${Math.floor(p.total / 100)},${centavos}`);
}

const caneca = 4500; // centavos
// dois cliques em "Adicionar caneca"
const r1 = banco; // findById do 1º clique
const r2 = banco; // findById do 2º clique
banco = com(r1, "CAN-01", caneca); // save
banco = com(r2, "CAN-01", caneca); // save
mostrar("save inteiro", banco);

banco = novo();
pushInc("CAN-01", caneca);
pushInc("CAN-01", caneca);
mostrar("push+inc no banco", banco);
```

```output
save inteiro: 4 itens, R$ 162,30
push+inc no banco: 5 itens, R$ 207,30
```

```notes
30 = "A armadilha de novo: o 2º save grava cópia velha."
16 = "Por documento, sem lock seu."
```

```go name=item_perdido.go
package main

import (
	"fmt"
	"slices"
)

type Pedido struct {
	itens []string
	total int64 // centavos
}

func (p Pedido) com(item string, valor int64) Pedido {
	itens := append(slices.Clone(p.itens), item)
	return Pedido{itens, p.total + valor}
}

var banco Pedido // documento 981

// updateOne com $push e $inc: o servidor
// aplica a mudança sobre a versão atual
func pushInc(item string, valor int64) {
	banco = banco.com(item, valor)
}

func inicial() Pedido {
	return Pedido{[]string{
		"CAF-500 x2", "FIL-103", "CAN-01"}, 11730}
}

func mostrar(rotulo string) {
	fmt.Printf("%s: %d itens, R$ %d,%02d\n", rotulo,
		len(banco.itens), banco.total/100, banco.total%100)
}

func main() {
	const caneca int64 = 4500 // centavos
	// dois cliques em "Adicionar caneca"
	banco = inicial()
	r1 := banco                      // FindOne do 1º clique
	r2 := banco                      // FindOne do 2º clique
	banco = r1.com("CAN-01", caneca) // ReplaceOne
	banco = r2.com("CAN-01", caneca) // ReplaceOne
	mostrar("save inteiro")

	banco = inicial()
	pushInc("CAN-01", caneca)
	pushInc("CAN-01", caneca)
	mostrar("push+inc no banco")
}
```

```output
save inteiro: 4 itens, R$ 162,30
push+inc no banco: 5 itens, R$ 207,30
```

```notes
22 = "Um só `UpdateOne` leva as duas mudanças: o item e o total não se separam."
43 = "`FindOne` + `ReplaceOne`: o 2º grava cópia velha. Esperado: 5 itens."
```

```ruby name=item_perdido.rb
Pedido = Data.define(:itens, :total) do
  def com_item(item, preco)
    Pedido.new(itens: [*itens, item], total: total + preco)
  end
end

LOCK = Mutex.new

def novo
  Pedido.new(
    itens: ["CAF-500 x2", "FIL-103", "CAN-01"], total: 11_730
  )
end

def mostrar(rotulo, pedido)
  total = pedido.total
  puts "#{rotulo}: #{pedido.itens.size} itens, " \
       "R$ #{total / 100},#{total % 100}"
end

preco = 4500 # centavos
# dois cliques em "Adicionar caneca"
db = {}
db[981] = novo
r1 = db[981] # find do 1º clique
r2 = db[981] # find do 2º clique
db[981] = r1.com_item("CAN-01", preco) # save
db[981] = r2.com_item("CAN-01", preco) # save
mostrar("save inteiro", db[981])

db[981] = novo
# updateOne com $push e $inc: o servidor
# aplica a mudança na versão atual
2.times do
  LOCK.synchronize { db[981] = db[981].com_item("CAN-01", preco) }
end
mostrar("push+inc no banco", db[981])
```

```output
save inteiro: 4 itens, R$ 162,30
push+inc no banco: 5 itens, R$ 207,30
```

```notes
28 = "É o `find` + `save` da armadilha: o 2º save grava a cópia lida antes do 1º. Esperado: 5 itens."
35 = "Aqui o `Mutex` faz o papel do servidor. O MongoDB garante isso por documento: seu código não pega lock."
```

## incidente-indice.log

{{quiz:c3-incident-1}}

# A escrita confirmada que sumiu

- Num replica set, o primário grava no oplog e os secundários copiam depois; o write concern diz quando o cliente recebe OK.
- Com w: 1, o OK sai só do primário. Se ele cai antes de replicar, o eleito não tem a escrita, e o antigo a desfaz no rollback ao voltar.
- Com w: majority, o OK espera a maioria. Ninguém vota em candidato com oplog atrasado, então o eleito tem a escrita.
- Majority é o padrão desde o MongoDB 5.0, menos com árbitro. Deixo explícito na conexão, com retryWrites e escrita idempotente.

## ideia.md

```md
# A escrita confirmada que sumiu
- Num **replica set**, o primário grava no **oplog** (log de operações), e os secundários o copiam depois.
- O **write concern** diz quando o cliente recebe OK. Com `w: 1`, basta o primário.
- Com `w: "majority"`, o OK espera a maioria: 2 de 3 nós.
- Na eleição, ninguém vota em candidato com oplog atrasado: o eleito tem o que a maioria tem.
- É o padrão desde o 5.0, menos com árbitro, no **PSA** (Primary-Secondary-Arbiter, primário, secundário e árbitro).
```

```notes
3 = "Escrever com `w: 1` \"para ganhar desempenho\" troca alguns milissegundos por pedidos que podem sumir."
```

## WriteConcernReplicaSet.java

```java
import java.util.*;

public class WriteConcernReplicaSet {
    record No(String nome, List<String> oplog) {
        public String toString() {
            return nome + oplog;
        }
    }

    public static void main(String[] args) {
        cenario(false);
        cenario(true);
    }

    static void cenario(boolean majority) {
        System.out.println(majority
            ? "== w: majority" : "== w: 1");
        No a = no("A"), b = no("B"), c = no("C");
        a.oplog().add("990"); // grava no primário
        if (majority) b.oplog().add("990");
        System.out.println("1. OK ao cliente: "
            + List.of(a, b, c));
        // 2. A cai antes de replicar mais
        // 3. eleição entre B e C
        No eleito = b.oplog().size()
            >= c.oplog().size() ? b : c;
        System.out.println("3. eleito: " + eleito);
        // 4. o pedido 991 entra no novo primário
        eleito.oplog().add("991");
        // 5. A volta e compara com o primário
        var desfeito = new ArrayList<>(a.oplog());
        desfeito.removeAll(eleito.oplog());
        System.out.println("5. rollback em A: "
            + (desfeito.isEmpty() ? "nada" : desfeito));
        System.out.println("6. pedido 990 existe? "
            + eleito.oplog().contains("990"));
    }

    static No no(String nome) {
        return new No(nome,
            new ArrayList<>(List.of("980")));
    }
}
```

```output
== w: 1
1. OK ao cliente: [A[980, 990], B[980], C[980]]
3. eleito: B[980]
5. rollback em A: [990]
6. pedido 990 existe? false
== w: majority
1. OK ao cliente: [A[980, 990], B[980, 990], C[980]]
3. eleito: B[980, 990]
5. rollback em A: nada
6. pedido 990 existe? true
```

```notes
20 = "Com majority, o OK espera B copiar: 2 de 3 nós têm o 990."
25 = "Na vida real, quem tem o oplog mais novo vence porque os outros recusam o voto a quem está atrás."
33 = "O MongoDB guarda o desfeito num arquivo .bson à parte. Ninguém avisa o cliente."
```

```kotlin name=write_concern_replica_set.kt
data class No(val nome: String) {
    val oplog = mutableListOf("980")
    override fun toString() = "$nome$oplog"
}

fun cenario(majority: Boolean) {
    println(if (majority) "== w: majority" else "== w: 1")
    val (a, b, c) = listOf(No("A"), No("B"), No("C"))
    a.oplog += "990" // grava no primário
    if (majority) b.oplog += "990"
    println("1. OK ao cliente: ${listOf(a, b, c)}")
    // 2. A cai antes de replicar mais
    // 3. eleição entre B e C
    val eleito = if (b.oplog.size >= c.oplog.size) b else c
    println("3. eleito: $eleito")
    // 4. o pedido 991 entra no novo primário
    eleito.oplog += "991"
    // 5. A volta e compara com o primário
    val desfeito = a.oplog - eleito.oplog.toSet()
    println("5. rollback em A: " +
        desfeito.ifEmpty { "nada" })
    val existe = "990" in eleito.oplog
    println("6. pedido 990 existe? $existe")
}

fun main() {
    cenario(majority = false)
    cenario(majority = true)
}
```

```output
== w: 1
1. OK ao cliente: [A[980, 990], B[980], C[980]]
3. eleito: B[980]
5. rollback em A: [990]
6. pedido 990 existe? false
== w: majority
1. OK ao cliente: [A[980, 990], B[980, 990], C[980]]
3. eleito: B[980, 990]
5. rollback em A: nada
6. pedido 990 existe? true
```

```notes
10 = "Com majority, o OK espera B copiar: 2 de 3 nós têm o 990."
14 = "Na vida real, quem tem o oplog mais novo vence porque os outros recusam o voto a quem está atrás."
19 = "O MongoDB guarda o desfeito num arquivo .bson à parte. Ninguém avisa o cliente."
```

```python name=write_concern_replica_set.py
from dataclasses import dataclass, field

@dataclass
class No:
    nome: str
    oplog: list[int] = field(default_factory=lambda: [980])

    def __repr__(self) -> str:
        return f"{self.nome}{self.oplog}"

def cenario(majority: bool) -> None:
    print("== w: majority" if majority else "== w: 1")
    a, b, c = No("A"), No("B"), No("C")
    a.oplog.append(990)  # escreve no primário
    if majority:
        b.oplog.append(990)
    print(f"1. OK ao cliente: {[a, b, c]}")
    # 2. A cai antes de replicar mais
    # 3. eleição entre B e C
    eleito = max(b, c, key=lambda no: len(no.oplog))
    print(f"3. eleito: {eleito}")
    # 4. pedido 991 entra no novo primário
    eleito.oplog.append(991)
    # 5. A volta e compara com o primário
    desfeito = [
        op for op in a.oplog if op not in eleito.oplog
    ]
    print("5. rollback em A:",
          desfeito or "nada")
    print("6. pedido 990 existe?",
          990 in eleito.oplog)

cenario(majority=False)
cenario(majority=True)
```

```output
== w: 1
1. OK ao cliente: [A[980, 990], B[980], C[980]]
3. eleito: B[980]
5. rollback em A: [990]
6. pedido 990 existe? False
== w: majority
1. OK ao cliente: [A[980, 990], B[980, 990], C[980]]
3. eleito: B[980, 990]
5. rollback em A: nada
6. pedido 990 existe? True
```

```notes
16 = "Com majority, o OK espera B copiar: 2 de 3 nós têm o 990."
20 = "Na vida real, vence quem tem o oplog mais novo porque os outros recusam voto a quem está atrás."
25 = "O MongoDB guarda o desfeito num arquivo .bson separado. Ninguém avisa o cliente."
```

```typescript name=write-concern-replica-set.ts
type No = { nome: string; oplog: string[] };

const no = (nome: string): No =>
  ({ nome, oplog: ["980"] });
const mostra = (...ns: No[]) =>
  "[" + ns.map(n => `${n.nome}[${n.oplog.join(", ")}]`)
    .join(", ") + "]";

function cenario(majority: boolean) {
  console.log(majority ? "== w: majority" : "== w: 1");
  const a = no("A"), b = no("B"), c = no("C");
  a.oplog.push("990"); // grava no primário
  if (majority) b.oplog.push("990");
  console.log(`1. OK ao cliente: ${mostra(a, b, c)}`);
  // 2. A cai antes de replicar mais
  // 3. eleição entre B e C
  const eleito =
    b.oplog.length >= c.oplog.length ? b : c;
  console.log(`3. eleito: ${eleito.nome}`
    + `[${eleito.oplog.join(", ")}]`);
  // 4. o pedido 991 entra no novo primário
  eleito.oplog.push("991");
  // 5. A volta e compara com o primário
  const desfeito = a.oplog.filter(
    id => !eleito.oplog.includes(id));
  console.log("5. rollback em A: "
    + (desfeito.length === 0
      ? "nada" : `[${desfeito.join(", ")}]`));
  console.log("6. pedido 990 existe? "
    + eleito.oplog.includes("990"));
}

cenario(false);
cenario(true);
```

```output
== w: 1
1. OK ao cliente: [A[980, 990], B[980], C[980]]
3. eleito: B[980]
5. rollback em A: [990]
6. pedido 990 existe? false
== w: majority
1. OK ao cliente: [A[980, 990], B[980, 990], C[980]]
3. eleito: B[980, 990]
5. rollback em A: nada
6. pedido 990 existe? true
```

```notes
13 = "Majority: o OK espera o B."
18 = "Os nós recusam voto a quem está atrás."
26 = "O desfeito vai para um arquivo .bson."
```

```go name=write_concern_replica_set.go
package main

import (
	"fmt"
	"slices"
)

type No struct {
	nome  string
	oplog []int
}

func (n *No) String() string {
	return fmt.Sprintf("%s%v", n.nome, n.oplog)
}

func cenario(majority bool) {
	if majority {
		fmt.Println("== w: majority")
	} else {
		fmt.Println("== w: 1")
	}
	a, b, c := no("A"), no("B"), no("C")
	a.oplog = append(a.oplog, 990) // no primário
	if majority {
		b.oplog = append(b.oplog, 990)
	}
	fmt.Println("1. OK ao cliente:", []*No{a, b, c})
	// 2. A cai antes de replicar mais
	// 3. eleição entre B e C
	eleito := b
	if len(c.oplog) > len(b.oplog) {
		eleito = c
	}
	fmt.Println("3. eleito:", eleito)
	// 4. o pedido 991 entra no novo primário
	eleito.oplog = append(eleito.oplog, 991)
	// 5. A volta e compara com o primário
	var desfeito []int
	for _, op := range a.oplog {
		if !slices.Contains(eleito.oplog, op) {
			desfeito = append(desfeito, op)
		}
	}
	if len(desfeito) == 0 {
		fmt.Println("5. rollback em A:", "nada")
	} else {
		fmt.Println("5. rollback em A:", desfeito)
	}
	fmt.Println("6. pedido 990 existe?",
		slices.Contains(eleito.oplog, 990))
}

func no(nome string) *No {
	return &No{nome, []int{980}}
}

func main() {
	cenario(false)
	cenario(true)
}
```

```output
== w: 1
1. OK ao cliente: [A[980 990] B[980] C[980]]
3. eleito: B[980]
5. rollback em A: [990]
6. pedido 990 existe? false
== w: majority
1. OK ao cliente: [A[980 990] B[980 990] C[980]]
3. eleito: B[980 990]
5. rollback em A: nada
6. pedido 990 existe? true
```

```notes
26 = "Com majority, o OK espera B copiar: 2 de 3 nós têm o 990."
32 = "Na vida real, quem tem o oplog mais novo vence porque os outros recusam o voto a quem está atrás."
46 = "O MongoDB guarda o desfeito num arquivo .bson à parte. Ninguém avisa o cliente."
```

```ruby name=write_concern_replica_set.rb
No = Data.define(:nome, :oplog) do
  def to_s = "#{nome}[#{oplog.join(", ")}]"
end

def no(nome) = No.new(nome: nome, oplog: ["980"])

def gravar(primeiro, segundo, majority)
  primeiro.oplog << "990" # grava no primário
  segundo.oplog << "990" if majority
end

# 2. A cai antes de replicar mais
# 3. eleição entre B e C
def eleger(primeiro, segundo)
  primeiro.oplog.size >= segundo.oplog.size ? primeiro : segundo
end

def desfazer(old, eleito)
  desfeito = old.oplog - eleito.oplog
  desfeito.empty? ? "nada" : "[#{desfeito.join(", ")}]"
end

def cenario(majority)
  puts(majority ? "== w: majority" : "== w: 1")
  a, b, c = %w[A B C].map { no(it) }
  gravar(a, b, majority)
  puts "1. OK ao cliente: [#{[a, b, c].join(", ")}]"
  eleito = eleger(b, c)
  puts "3. eleito: #{eleito}"
  # 4. o pedido 991 entra no novo primário
  eleito.oplog << "991"
  # 5. A volta e compara com o primário
  puts "5. rollback em A: #{desfazer(a, eleito)}"
  puts "6. pedido 990 existe? #{eleito.oplog.include?("990")}"
end

cenario(false)
cenario(true)
```

```output
== w: 1
1. OK ao cliente: [A[980, 990], B[980], C[980]]
3. eleito: B[980]
5. rollback em A: [990]
6. pedido 990 existe? false
== w: majority
1. OK ao cliente: [A[980, 990], B[980, 990], C[980]]
3. eleito: B[980, 990]
5. rollback em A: nada
6. pedido 990 existe? true
```

```notes
9 = "Com majority, o OK espera B copiar: 2 de 3 nós têm o 990."
14 = "Na vida real, quem tem o oplog mais novo vence porque os outros recusam o voto a quem está atrás."
19 = "O MongoDB guarda o desfeito num arquivo .bson à parte. Ninguém avisa o cliente."
```

```panel
kind = "flow"
title = "Com w: 1"
steps = [
  "A grava 990 e confirma",
  "A cai",
  "B é eleito",
  "pedido 991 segue em B",
  "A volta",
]
```

## incidente-rollback.log

{{quiz:c4-incident-1}}

# Mais fundo: o que o entrevistador cava

- O Cassandra é LSM: a escrita vai ao commit log e à memtable, e nada é alterado no disco; a leitura e a compaction pagam a conta.
- Apagar é escrever um tombstone. Fila no Cassandra faz a leitura atravessar milhares deles: aviso com 1.000, consulta abortada com 100.000.
- O tombstone vive gc_grace_seconds (10 dias) para a réplica fora do ar não ressuscitar o dado; o repair roda dentro desse prazo.
- Partição grande não se divide: ponho um balde na chave (cliente + mês, ou hash % N) e faço fan-out na leitura.
- Escrever com majority e ler do secundário pode trazer o velho, porque o read concern padrão é local. No DynamoDB, o GSI só tem leitura eventual.

## lsm.md

```md
# Por que escrever no Cassandra é barato
- Um banco com **B-tree** (PostgreSQL) acha a página no disco e a reescreve no lugar.
- O Cassandra é **LSM** (Log-Structured Merge, Mesclagem Estruturada em Log): nunca altera o disco.
- A escrita vai ao fim do **commit log** e a uma tabela ordenada em memória, a **memtable**.
- Cheia, a memtable vira uma **SSTable** (Sorted String Table, Tabela de Strings Ordenadas), imutável.
- A **compaction** junta SSTables e fica com a versão mais nova de cada linha.
```

```notes
5 = "Ler pode exigir várias SSTables. O bloom filter de cada uma diz \"com certeza não está\" ou \"talvez esteja\", e evita abrir a maioria."
6 = "Write amplification: a compaction reescreve o mesmo dado várias vezes no disco."
```

```panel
kind = "table"
title = "B-tree x LSM"
header = ["", "B-tree", "LSM"]
rows = [
  ["Escrita", "atualiza a página (aleatória)", "commit log + memtable (sequencial)"],
  ["Leitura", "um caminho na árvore", "memtable + várias SSTables"],
  ["Apagar", "remove a entrada", "grava um tombstone"],
]
```

## Fila.java

```java
import java.util.*;

public class Fila {
    static final String MORTO = "tombstone";

    public static void main(String[] a) {
        for (int n : new int[] {500, 50_000, 150_000})
            ler(n);
    }

    // n jobs inseridos, processados e apagados;
    // 1 job novo espera na cabeça da fila
    static void ler(int n) {
        var particao =
            new TreeMap<Integer, String>();
        for (int id = 0; id < n; id++) {
            particao.put(id, "job"); // INSERT
            particao.put(id, MORTO); // DELETE
        }
        particao.put(n, "job");
        int mortos = 0;
        for (var v : particao.values()) {
            if (v != MORTO) break;
            if (++mortos > 100_000) {
                System.out.println(n
                    + ": ERROR consulta abortada");
                return;
            }
        }
        System.out.println(n + ": "
            + (mortos > 1_000 ? "WARN " : "ok ")
            + "1 vivo, " + mortos + " tombstones");
    }
}
```

```output
500: ok 1 vivo, 500 tombstones
50000: WARN 1 vivo, 50000 tombstones
150000: ERROR consulta abortada
```

```notes
18 = "O DELETE não tira a linha: grava um marcador. Só a compaction o descarta."
24 = "Os padrões do Cassandra: tombstone_warn_threshold 1.000 (só avisa) e tombstone_failure_threshold 100.000 (aborta)."
```

```kotlin name=fila.kt
const val MORTO = "tombstone"

// n jobs inseridos, processados e apagados;
// 1 job novo espera na cabeça da fila
fun ler(n: Int) {
    val particao = sortedMapOf<Int, String>()
    for (id in 0..<n) {
        particao[id] = "job" // INSERT
        particao[id] = MORTO // DELETE
    }
    particao[n] = "job"
    var mortos = 0
    for (v in particao.values) {
        if (v != MORTO) break
        if (++mortos > 100_000) {
            println("$n: ERROR consulta abortada")
            return
        }
    }
    val nivel = if (mortos > 1_000) "WARN" else "ok"
    println("$n: $nivel 1 vivo, $mortos tombstones")
}

fun main() {
    listOf(500, 50_000, 150_000).forEach(::ler)
}
```

```output
500: ok 1 vivo, 500 tombstones
50000: WARN 1 vivo, 50000 tombstones
150000: ERROR consulta abortada
```

```notes
9 = "O DELETE não tira a linha: grava um marcador. Só a compaction o descarta."
15 = "Os padrões do Cassandra: tombstone_warn_threshold 1.000 (só avisa) e tombstone_failure_threshold 100.000 (aborta)."
```

```python name=fila.py
TOMBSTONE = object()

# n jobs inseridos, processados e apagados;
# 1 job novo espera no começo da fila
def ler(n: int) -> None:
    particao: dict[int, object] = {}
    for job_id in range(n):
        particao[job_id] = "job"       # INSERT
        particao[job_id] = TOMBSTONE   # DELETE
    particao[n] = "job"
    mortos = 0
    for _, valor in sorted(particao.items()):
        if valor is not TOMBSTONE:
            break
        mortos += 1
        if mortos > 100_000:
            print(f"{n}: ERROR consulta abortada")
            return
    nivel = "WARN " if mortos > 1_000 else "ok "
    print(f"{n}: {nivel}1 viva, {mortos} tombstones")

for n in (500, 50_000, 150_000):
    ler(n)
```

```output
500: ok 1 viva, 500 tombstones
50000: WARN 1 viva, 50000 tombstones
150000: ERROR consulta abortada
```

```notes
9 = "O DELETE não remove a linha: grava um marcador. Só a compaction o descarta."
16 = "Padrões do Cassandra: tombstone_warn_threshold 1.000 (só avisa) e tombstone_failure_threshold 100.000 (aborta)."
```

```typescript name=fila.ts
const MORTO = "tombstone";

// n jobs inseridos, processados e apagados;
// 1 job novo espera na cabeça da fila
function ler(n: number) {
  const particao = new Map<number, string>();
  for (let id = 0; id < n; id++) {
    particao.set(id, "job"); // INSERT
    particao.set(id, MORTO); // DELETE
  }
  particao.set(n, "job");
  let mortos = 0;
  for (const v of particao.values()) {
    if (v !== MORTO) break;
    if (++mortos > 100_000) {
      console.log(`${n}: ERROR consulta abortada`);
      return;
    }
  }
  console.log(`${n}: ${mortos > 1_000 ? "WARN " : "ok "}`
    + `1 vivo, ${mortos} tombstones`);
}

for (const n of [500, 50_000, 150_000]) ler(n);
```

```output
500: ok 1 vivo, 500 tombstones
50000: WARN 1 vivo, 50000 tombstones
150000: ERROR consulta abortada
```

```notes
9 = "O DELETE não tira a linha: grava um marcador. Só a compaction o descarta."
15 = "Os padrões do Cassandra: tombstone_warn_threshold 1.000 (só avisa) e tombstone_failure_threshold 100.000 (aborta)."
```

```go name=fila.go
package main

import (
	"fmt"
	"maps"
	"slices"
)

type Estado int

const (
	Job Estado = iota
	Tombstone
)

// n jobs inseridos, processados e apagados;
// 1 job novo espera na cabeça da fila
func ler(n int) {
	particao := map[int]Estado{}
	for id := range n {
		particao[id] = Job       // INSERT
		particao[id] = Tombstone // DELETE
	}
	particao[n] = Job
	mortos := 0
	for _, id := range slices.Sorted(maps.Keys(particao)) {
		if particao[id] != Tombstone {
			break
		}
		mortos++
		if mortos > 100_000 {
			fmt.Printf("%d: ERROR consulta abortada\n", n)
			return
		}
	}
	nivel := "ok "
	if mortos > 1_000 {
		nivel = "WARN "
	}
	fmt.Printf("%d: %s1 vivo, %d tombstones\n",
		n, nivel, mortos)
}

func main() {
	for _, n := range []int{500, 50_000, 150_000} {
		ler(n)
	}
}
```

```output
500: ok 1 vivo, 500 tombstones
50000: WARN 1 vivo, 50000 tombstones
150000: ERROR consulta abortada
```

```notes
22 = "O DELETE não tira a linha: grava um marcador. Só a compaction o descarta."
31 = "Os padrões do Cassandra: tombstone_warn_threshold 1.000 (só avisa) e tombstone_failure_threshold 100.000 (aborta)."
```

```ruby name=fila.rb
MORTO = :tombstone

# n jobs inseridos, processados e apagados;
# 1 job novo espera na cabeça da fila
def encher(jobs)
  # o Hash mantém a ordem de inserção dos ids
  particao = {}
  jobs.times do |id|
    particao[id] = "job" # INSERT
    particao[id] = MORTO # DELETE
  end
  particao[jobs] = "job"
  particao
end

def varrer(particao)
  mortos = 0
  particao.each_value do |valor|
    break unless valor == MORTO

    mortos += 1
    break if mortos > 100_000
  end
  mortos
end

def ler(jobs)
  mortos = varrer(encher(jobs))
  return puts("#{jobs}: ERROR consulta abortada") if mortos > 100_000

  nivel = mortos > 1_000 ? "WARN" : "ok"
  puts "#{jobs}: #{nivel} 1 vivo, #{mortos} tombstones"
end

[500, 50_000, 150_000].each { ler(it) }
```

```output
500: ok 1 vivo, 500 tombstones
50000: WARN 1 vivo, 50000 tombstones
150000: ERROR consulta abortada
```

```notes
10 = "O DELETE não tira a linha: grava um marcador. Só a compaction o descarta."
22 = "Os padrões do Cassandra: tombstone_warn_threshold 1.000 (só avisa) e tombstone_failure_threshold 100.000 (aborta)."
```

## incidente-zumbi.log

{{quiz:c5-incident-1}}

## consistencia.md

```md
# Ler logo depois de escrever
- No MongoDB, o **read preference** escolhe o nó; o **read concern** escolhe o que se vê: `local` ou `majority`.
- Sessão causal com read e write concern majority: o secundário espera alcançar a sua escrita.
- No DynamoDB, a tabela aceita **ConsistentRead**, ao dobro do custo de leitura. O **GSI** (Global Secondary Index, Índice Secundário Global) é atualizado de forma assíncrona e o recusa.
```
