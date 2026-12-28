+++
title = "Local-first e sincronização"
npc = "Copista Baltazar Rascunho"
hello = [
  "Escrevo primeiro no meu caderno. O livrão pode esperar o mensageiro.",
  "O difícil não é escrever. É quando dois de nós escreveram ao mesmo tempo.",
]
after = "Guarde a cópia, envie as mudanças e combine como elas se juntam antes de se encontrarem."

[techniques.write-local-first]
name = "Escrever primeiro no aparelho"
desc = "Salve a mudança no aparelho e na tela, e deixe a sincronização de fundo enviá-la."

[techniques.resend-without-doubling]
name = "Reenviar sem duplicar"
desc = "Dê um id a cada mudança, para poder enviá-la de novo e aplicá-la uma vez."

[techniques.merge-in-any-order]
name = "Juntar em qualquer ordem"
desc = "Escolha uma junção que dê o mesmo resultado em qualquer ordem e quantas vezes rodar."

[techniques.let-the-server-decide]
name = "O servidor decide"
desc = "Mantenha no servidor as regras que abrangem todas as cópias, como limites e permissões."
+++

# O aparelho tem a própria cópia

- **Local-first**: o app lê e escreve num banco no aparelho, e um **motor de sincronização** leva as mudanças ao servidor.
- A tela responde sem esperar a rede e funciona offline.
- O preço: várias cópias que podem divergir por um tempo.

## ideia.md

```md
# Primeiro o seu caderno
- Um cache de leitura ajuda a ler. A cópia local-first também **aceita escritas**, até offline.
- A tela lê do banco local, como SQLite ou IndexedDB, e por isso não espera ida e volta na rede.
- O **motor de sincronização** roda à parte da tela: envia as mudanças locais e busca as dos outros.
- Compensa mais onde se edita muito e o sinal é ruim.
- O servidor não some: ele guarda, compartilha e confere. Só deixa de estar no caminho de cada clique.
```

```notes
3 = "O que o usuário vê é a cópia local, então bug de sync parece o app mudando de ideia."
```

```panel
kind = "flow"
title = "Uma mudança, passo a passo"
steps = [
  "salvar no aparelho",
  "mostrar",
  "guardar como pendente",
  "enviar quando houver rede",
  "limpar quando o servidor confirmar",
]
```

## CaixaDeSaida.java

```java
import java.util.*;

public class CaixaDeSaida {
    public static void main(String[] args) {
        var tela = new ArrayList<String>();
        var pendentes = new ArrayDeque<String>();
        var servidor = new ArrayList<String>();
        for (var item : List.of("leite", "ovos")) {
            tela.add(item);
            pendentes.add(item);
        }
        System.out.println("offline: tela=" + tela + " servidor=" + servidor);
        // a rede voltou
        while (!pendentes.isEmpty()) {
            servidor.add(pendentes.peek());
            pendentes.remove();
        }
        System.out.println("online:  tela=" + tela + " servidor=" + servidor);
    }
}
```

```output
offline: tela=[leite, ovos] servidor=[]
online:  tela=[leite, ovos] servidor=[leite, ovos]
```

```notes
10 = "A mudança aparece na hora e espera o envio."
16 = "Esqueça a mudança só depois que o servidor a recebeu."
```

```kotlin name=caixa_de_saida.kt
fun main() {
    val tela = mutableListOf<String>()
    val pendentes = ArrayDeque<String>()
    val servidor = mutableListOf<String>()
    for (item in listOf("leite", "ovos")) {
        tela.add(item)
        pendentes.add(item)
    }
    println("offline: tela=$tela servidor=$servidor")
    // a rede voltou
    while (pendentes.isNotEmpty()) {
        servidor.add(pendentes.first())
        pendentes.removeFirst()
    }
    println("online:  tela=$tela servidor=$servidor")
}
```

```output
offline: tela=[leite, ovos] servidor=[]
online:  tela=[leite, ovos] servidor=[leite, ovos]
```

```notes
7 = "A mudança aparece na hora e espera o envio."
13 = "Esqueça a mudança só depois que o servidor a recebeu."
```

```go name=caixa_de_saida.go
package main

import "fmt"

func main() {
	var tela, pendentes, servidor []string
	for _, item := range []string{"leite", "ovos"} {
		tela = append(tela, item)
		pendentes = append(pendentes, item)
	}
	fmt.Printf("offline: tela=%v servidor=%v\n", tela, servidor)
	// a rede voltou
	for len(pendentes) > 0 {
		servidor = append(servidor, pendentes[0])
		pendentes = pendentes[1:]
	}
	fmt.Printf("online:  tela=%v servidor=%v\n", tela, servidor)
}
```

```output
offline: tela=[leite ovos] servidor=[]
online:  tela=[leite ovos] servidor=[leite ovos]
```

```notes
9 = "A mudança aparece na hora e espera o envio."
15 = "Esqueça a mudança só depois que o servidor a recebeu."
```

```typescript name=caixa-de-saida.ts
const tela: string[] = [];
const pendentes: string[] = [];
const servidor: string[] = [];
const mostrar = (lista: string[]): string => `[${lista.join(", ")}]`;

for (const item of ["leite", "ovos"]) {
  tela.push(item);
  pendentes.push(item);
}
console.log(`offline: tela=${mostrar(tela)} servidor=${mostrar(servidor)}`);
// a rede voltou
while (pendentes.length > 0) {
  servidor.push(pendentes[0]!);
  pendentes.shift();
}
console.log(`online:  tela=${mostrar(tela)} servidor=${mostrar(servidor)}`);
```

```output
offline: tela=[leite, ovos] servidor=[]
online:  tela=[leite, ovos] servidor=[leite, ovos]
```

```notes
7 = "A mudança aparece na hora e espera o envio."
14 = "Esqueça a mudança só depois que o servidor a recebeu."
```

```python name=caixa_de_saida.py
from collections import deque

tela, servidor = [], []
pendentes = deque()
for item in ["leite", "ovos"]:
    tela.append(item)
    pendentes.append(item)
print(f"offline: tela={tela} servidor={servidor}")
# a rede voltou
while pendentes:
    servidor.append(pendentes[0])
    pendentes.popleft()
print(f"online:  tela={tela} servidor={servidor}")
```

```output
offline: tela=['leite', 'ovos'] servidor=[]
online:  tela=['leite', 'ovos'] servidor=['leite', 'ovos']
```

```notes
6 = "A mudança aparece na hora e espera o envio."
12 = "Esqueça a mudança só depois que o servidor a recebeu."
```

```ruby name=caixa_de_saida.rb
tela = []
pendentes = []
servidor = []
%w[leite ovos].each do |item|
  tela << item
  pendentes << item
end
puts "offline: tela=#{tela} servidor=#{servidor}"
# a rede voltou
while (item = pendentes.first)
  servidor << item
  pendentes.shift
end
puts "online:  tela=#{tela} servidor=#{servidor}"
```

```output
offline: tela=["leite", "ovos"] servidor=[]
online:  tela=["leite", "ovos"] servidor=["leite", "ovos"]
```

```notes
6 = "A mudança aparece na hora e espera o envio."
12 = "Esqueça a mudança só depois que o servidor a recebeu."
```

## incidente-tela-parada.log

{{quiz:c1-incident-1}}

# Enviar as mudanças com segurança

- Cada mudança tem um **id criado no aparelho**, então reenviar não repete o efeito.
- O servidor numera as mudanças, e o aparelho pede o que veio depois do seu **cursor**.
- Depois de buscar, as pendentes são aplicadas de novo por cima: **rebase**.

## ideia.md

```md
# Enviar, buscar, aplicar de novo
- A rede pode cair a qualquer momento, até depois de o servidor receber a mudança. Por isso o aparelho reenvia.
- O servidor guarda os ids já aplicados e não aplica o mesmo duas vezes.
- Envie **o que foi feito**, como "soma 2", e não só o valor final, para que as mudanças das duas pessoas contem.
- Mostre a mudança antes de o servidor confirmar (atualização **otimista**).
- Depois de um pull, parta do estado do servidor e aplique por cima as mudanças ainda pendentes.
```

```notes
4 = "Um valor final esconde a intenção: dois aparelhos que põem 7 ficam com uma mudança só."
```

```panel
kind = "table"
title = "Dois jeitos de enviar"
header = ["Envia", "Dois aparelhos somam 1 a 5"]
rows = [
  ["O valor novo (6)", "termina em 6"],
  ["A operação (+1)", "termina em 7"],
]
```

## Reaplicar.java

```java
import java.util.*;

public class Reaplicar {
    record Soma(String id, int valor) {}

    static int tela(int confirmado, List<Soma> pendentes) {
        for (var op : pendentes) confirmado += op.valor();
        return confirmado;
    }

    public static void main(String[] args) {
        var pendentes = new ArrayList<Soma>();
        pendentes.add(new Soma("p1", 2));
        pendentes.add(new Soma("p2", 1));
        System.out.println("antes do pull:  " + tela(5, pendentes));
        // pull: 5 + 4 de outro aparelho + p1, já aplicada
        var confirmadas = Set.of("p1");
        pendentes.removeIf(op -> confirmadas.contains(op.id()));
        System.out.println("depois do pull: " + tela(11, pendentes));
    }
}
```

```output
antes do pull:  8
depois do pull: 12
```

```notes
7 = "A tela é o valor confirmado mais o que ainda está pendente."
18 = "O que o servidor já tem sai da lista de pendentes."
```

```kotlin name=reaplicar.kt
data class Soma(val id: String, val valor: Int)

fun tela(confirmado: Int, pendentes: List<Soma>): Int =
    confirmado + pendentes.sumOf { it.valor }

fun main() {
    val pendentes = mutableListOf(Soma("p1", 2), Soma("p2", 1))
    println("antes do pull:  ${tela(5, pendentes)}")
    // pull: 5 + 4 de outro aparelho + p1, já aplicada
    val confirmadas = setOf("p1")
    pendentes.removeAll { it.id in confirmadas }
    println("depois do pull: ${tela(11, pendentes)}")
}
```

```output
antes do pull:  8
depois do pull: 12
```

```notes
4 = "A tela é o valor confirmado mais o que ainda está pendente."
11 = "O que o servidor já tem sai da lista de pendentes."
```

```go name=reaplicar.go
package main

import (
	"fmt"
	"slices"
)

type Soma struct {
	ID    string
	Valor int
}

func tela(confirmado int, pendentes []Soma) int {
	for _, op := range pendentes {
		confirmado += op.Valor
	}
	return confirmado
}

func main() {
	pendentes := []Soma{{"p1", 2}, {"p2", 1}}
	fmt.Println("antes do pull: ", tela(5, pendentes))
	// pull: 5 + 4 de outro aparelho + p1, já aplicada
	confirmadas := map[string]bool{"p1": true}
	pendentes = slices.DeleteFunc(pendentes, func(op Soma) bool {
		return confirmadas[op.ID]
	})
	fmt.Println("depois do pull:", tela(11, pendentes))
}
```

```output
antes do pull:  8
depois do pull: 12
```

```notes
15 = "A tela é o valor confirmado mais o que ainda está pendente."
25 = "O que o servidor já tem sai da lista de pendentes."
```

```typescript name=reaplicar.ts
type Soma = { id: string; valor: number };

function tela(confirmado: number, pendentes: Soma[]): number {
  for (const op of pendentes) confirmado += op.valor;
  return confirmado;
}

let pendentes: Soma[] = [];
pendentes.push({ id: "p1", valor: 2 });
pendentes.push({ id: "p2", valor: 1 });
console.log(`antes do pull:  ${tela(5, pendentes)}`);
// pull: 5 + 4 de outro aparelho + p1, já aplicada
const confirmadas = new Set(["p1"]);
pendentes = pendentes.filter((op) => !confirmadas.has(op.id));
console.log(`depois do pull: ${tela(11, pendentes)}`);
```

```output
antes do pull:  8
depois do pull: 12
```

```notes
4 = "A tela é o valor confirmado mais o que ainda está pendente."
14 = "O que o servidor já tem sai da lista de pendentes."
```

```python name=reaplicar.py
from dataclasses import dataclass

@dataclass(frozen=True)
class Soma:
    id: str
    valor: int

def tela(confirmado, pendentes):
    return confirmado + sum(op.valor for op in pendentes)

pendentes = [Soma("p1", 2), Soma("p2", 1)]
print(f"antes do pull:  {tela(5, pendentes)}")
# pull: 5 + 4 de outro aparelho + p1, já aplicada
confirmadas = {"p1"}
pendentes = [op for op in pendentes if op.id not in confirmadas]
print(f"depois do pull: {tela(11, pendentes)}")
```

```output
antes do pull:  8
depois do pull: 12
```

```notes
9 = "A tela é o valor confirmado mais o que ainda está pendente."
15 = "O que o servidor já tem sai da lista de pendentes."
```

```ruby name=reaplicar.rb
Soma = Data.define(:id, :valor)

def tela(confirmado, pendentes)
  confirmado + pendentes.sum(&:valor)
end

pendentes = [Soma.new(id: "p1", valor: 2), Soma.new(id: "p2", valor: 1)]
puts "antes do pull:  #{tela(5, pendentes)}"
# pull: 5 + 4 de outro aparelho + p1, já aplicada
confirmadas = Set["p1"]
pendentes.reject! { confirmadas.include?(it.id) }
puts "depois do pull: #{tela(11, pendentes)}"
```

```output
antes do pull:  8
depois do pull: 12
```

```notes
4 = "Tela = confirmado mais pendente."
11 = "O que o servidor já tem sai da lista de pendentes."
```

## incidente-buraco.log

{{quiz:c2-incident-1}}

# Quando duas cópias mudaram a mesma coisa

- Decidir pela hora (**last write wins**) é simples e pode perder uma edição, como visto em Consistência e consenso.
- Juntar campo a campo mantém as edições que mexem em campos diferentes.
- Um **CRDT** é feito para réplicas que receberam as mesmas mudanças ficarem iguais.

## ideia.md

```md
# Juntar sem perguntar quem veio antes
- Uma boa junção dá o mesmo resultado em qualquer ordem, e rodar de novo não muda nada.
- Um **contador que só cresce**: cada réplica conta as próprias somas, e a junção fica com o maior número de cada réplica.
- Um tipo comum de **conjunto com remoção** marca cada inclusão com uma etiqueta própria, e a remoção tira as etiquetas que viu.
- Alguns editores de texto colaborativos usam CRDTs de sequência, que dão a cada caractere uma posição estável; outros usam Operational Transformation.
- Um item removido costuma deixar uma **tumba** (tombstone), uma marca de que saiu, para cópias antigas não o trazerem de volta.
```

```notes
2 = "Ordem e repetição não importam quando a junção é comutativa, associativa e idempotente."
```

```panel
kind = "table"
title = "Escolher a regra de conflito"
header = ["Regra", "Serve para", "Perde"]
rows = [
  ["Last write wins", "um status, um ajuste", "a outra edição"],
  ["Campo a campo", "formulários, registros", "edições no mesmo campo"],
  ["CRDT", "contadores, conjuntos, texto", "regras entre itens"],
]
```

## Contador.java

```java
import java.util.*;

public class Contador {
    static Map<String, Integer> juntar(Map<String, Integer> a,
                                       Map<String, Integer> b) {
        var saida = new TreeMap<>(a);
        b.forEach((replica, n) -> saida.merge(replica, n, Math::max));
        return saida;
    }

    static int total(Map<String, Integer> contador) {
        return contador.values().stream().mapToInt(n -> n).sum();
    }

    public static void main(String[] args) {
        var celular = Map.of("celular", 3);
        var notebook = Map.of("notebook", 2);
        var uma = juntar(celular, notebook);
        System.out.println(uma + " = " + total(uma));
        var outra = juntar(uma, celular);
        System.out.println(outra + " = " + total(outra));
        System.out.println(juntar(notebook, celular).equals(uma));
    }
}
```

```output
{celular=3, notebook=2} = 5
{celular=3, notebook=2} = 5
true
```

```notes
7 = "Cada réplica só aumenta o próprio número, então o maior é o mais novo."
20 = "Juntar o que já foi juntado não muda nada."
```

```kotlin name=contador.kt
fun juntar(a: Map<String, Int>, b: Map<String, Int>): Map<String, Int> {
    val saida = a.toSortedMap()
    for ((replica, n) in b) saida.merge(replica, n, ::maxOf)
    return saida
}

fun total(contador: Map<String, Int>) = contador.values.sum()

fun main() {
    val celular = mapOf("celular" to 3)
    val notebook = mapOf("notebook" to 2)
    val uma = juntar(celular, notebook)
    println("$uma = ${total(uma)}")
    val outra = juntar(uma, celular)
    println("$outra = ${total(outra)}")
    println(juntar(notebook, celular) == uma)
}
```

```output
{celular=3, notebook=2} = 5
{celular=3, notebook=2} = 5
true
```

```notes
3 = "Cada réplica só aumenta o próprio número, então o maior é o mais novo."
14 = "Juntar o que já foi juntado não muda nada."
```

```go name=contador.go
package main

import (
	"fmt"
	"maps"
)

func juntar(a, b map[string]int) map[string]int {
	saida := maps.Clone(a)
	for replica, n := range b {
		saida[replica] = max(saida[replica], n)
	}
	return saida
}

func total(contador map[string]int) int {
	soma := 0
	for _, n := range contador {
		soma += n
	}
	return soma
}

func main() {
	celular := map[string]int{"celular": 3}
	notebook := map[string]int{"notebook": 2}
	uma := juntar(celular, notebook)
	fmt.Println(uma, "=", total(uma))
	outra := juntar(uma, celular)
	fmt.Println(outra, "=", total(outra))
	fmt.Println(maps.Equal(juntar(notebook, celular), uma))
}
```

```output
map[celular:3 notebook:2] = 5
map[celular:3 notebook:2] = 5
true
```

```notes
11 = "Cada réplica só aumenta o próprio número, então o maior é o mais novo."
29 = "Juntar o que já foi juntado não muda nada."
```

```typescript name=contador.ts
type Contador = Map<string, number>;

function juntar(a: Contador, b: Contador): Contador {
  const saida = new Map(a);
  for (const [replica, n] of b) {
    saida.set(replica, Math.max(saida.get(replica) ?? 0, n));
  }
  return saida;
}

function total(contador: Contador): number {
  return [...contador.values()].reduce((soma, n) => soma + n, 0);
}

function mostrar(contador: Contador): string {
  const partes = [...contador].sort().map(([replica, n]) => `${replica}=${n}`);
  return `{${partes.join(", ")}}`;
}

const celular: Contador = new Map([["celular", 3]]);
const notebook: Contador = new Map([["notebook", 2]]);
const uma = juntar(celular, notebook);
console.log(`${mostrar(uma)} = ${total(uma)}`);
const outra = juntar(uma, celular);
console.log(`${mostrar(outra)} = ${total(outra)}`);
console.log(mostrar(juntar(notebook, celular)) === mostrar(uma));
```

```output
{celular=3, notebook=2} = 5
{celular=3, notebook=2} = 5
true
```

```notes
6 = "Cada réplica só aumenta o próprio número, então o maior é o mais novo."
24 = "Juntar o que já foi juntado não muda nada."
```

```python name=contador.py
def juntar(a, b):
    saida = dict(a)
    for replica, n in b.items():
        saida[replica] = max(saida.get(replica, 0), n)
    return saida

def mostrar(contador):
    partes = ", ".join(f"{r}={n}" for r, n in sorted(contador.items()))
    return f"{{{partes}}} = {sum(contador.values())}"

celular = {"celular": 3}
notebook = {"notebook": 2}
uma = juntar(celular, notebook)
print(mostrar(uma))
print(mostrar(juntar(uma, celular)))
print(juntar(notebook, celular) == uma)
```

```output
{celular=3, notebook=2} = 5
{celular=3, notebook=2} = 5
True
```

```notes
4 = "Cada réplica só aumenta o próprio número, então o maior é o mais novo."
15 = "Juntar o que já foi juntado não muda nada."
```

```ruby name=contador.rb
def juntar(este, outro)
  este.merge(outro) { |_replica, x, y| [x, y].max }
end

def mostrar(contador)
  partes = contador.sort.map { |replica, n| "#{replica}=#{n}" }
  "{#{partes.join(", ")}} = #{contador.values.sum}"
end

celular = { "celular" => 3 }
notebook = { "notebook" => 2 }
uma = juntar(celular, notebook)
puts mostrar(uma)
puts mostrar(juntar(uma, celular))
puts juntar(notebook, celular) == uma
```

```output
{celular=3, notebook=2} = 5
{celular=3, notebook=2} = 5
true
```

```notes
2 = "Cada réplica só aumenta o próprio número, então o maior é o mais novo."
14 = "Juntar o que já foi juntado não muda nada."
```

## armadilha.java

{{quiz:c3-trap-1}}

# O que o servidor ainda precisa decidir

- Uma regra que precisa enxergar tudo, como a última vaga livre, não se decide no aparelho.
- O servidor confere quem pode mudar o quê, a cada envio.
- Aparelhos podem ficar desatualizados por muito tempo e guardar dados antigos.

## ideia.md

```md
# Limites da cópia local
- Dois aparelhos offline podem pegar a última vaga. Aceite como **pendente** e deixe o servidor confirmar.
- O aparelho não é confiável: o servidor confere a permissão de cada mudança, não só no login.
- Envie a cada aparelho apenas os dados que o usuário pode ver.
- Versões antigas do app podem continuar enviando formatos antigos por meses.
- Tumbas e o log de mudanças não podem crescer para sempre, então decida por quanto tempo ficam.
```

```panel
kind = "list"
title = "Pergunte antes de ir local-first"
items = [
  "Duas pessoas podem mudar isto ao mesmo tempo? O que deve acontecer?",
  "Quais regras precisam enxergar todas as cópias?",
  "Por quanto tempo um aparelho pode ficar offline?",
]
```

## incidente-prazo.log

{{quiz:c4-incident-1}}
