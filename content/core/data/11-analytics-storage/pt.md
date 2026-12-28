+++
title = "Armazenamento analítico"
npc = "Recenseador Honório Colunata"
hello = [
  "Conto cidades inteiras e nunca abro a mesma casa duas vezes.",
  "Faça uma pergunta a um milhão de linhas e veja como é pouco o que se precisa ler.",
]
after = "Guarde o fato num lugar só. O resto dá para contar de novo."

[techniques.store-by-column]
name = "Guardar por coluna"
desc = "Em relatórios de muitas linhas e poucos campos, guarde cada coluna junta e ordenada, para comprimir."

[techniques.skip-by-layout]
name = "Pular pelo arranjo"
desc = "Particione e ordene os dados como eles são filtrados, para pastas e grupos inteiros não serem lidos."

[techniques.give-data-an-owner]
name = "Dar dono ao dado"
desc = "Cada conjunto de dados tem quem responda pelo sentido, pelo formato e pela qualidade."

[techniques.rebuild-from-the-record]
name = "Reconstruir do registro"
desc = "Trate cópias como derivadas: corrija a origem e troque a fatia, sem remendar a cópia."
+++

# Linhas ou colunas

- O banco da aplicação lê e grava poucas linhas inteiras por vez (**OLTP**, processamento de transações).
- Um relatório lê poucas colunas de milhões de linhas (**OLAP**, processamento analítico).
- Um **banco colunar** guarda cada coluna junta, e o relatório lê só o que pede.

## ideia.md

```md
# Arrume os dados para a pergunta
- Num arranjo por **linha**, os campos de um registro ficam juntos: bom para buscar ou mudar um pedido.
- Num arranjo por **coluna**, os valores de um campo ficam juntos: somar uma coluna pula as outras.
- Valores de uma coluna se parecem, então **comprimem** bem: um dicionário para palavras repetidas, ou "BR, 4 vezes" (run-length).
- Ordenar os dados antes de gravar alonga as sequências.
- O preço: remontar uma linha inteira toca muitos lugares, e mudar uma linha no lugar é caro.
- Como um banco de linhas grava no disco está em Armazenamento (B-tree e LSM), em Algoritmos.
```

```panel
kind = "table"
title = "Dois arranjos"
header = ["", "Linha", "Coluna"]
rows = [
  ["Bom em", "um registro, muitos campos", "muitos registros, poucos campos"],
  ["Atualização", "barata", "cara"],
  ["Uso típico", "a aplicação", "relatórios"],
]
```

## Sequencias.java

```java
import java.util.*;

public class Sequencias {
    static int sequencias(List<String> coluna) {
        int total = 0;
        String anterior = null;
        for (var valor : coluna) {
            if (!valor.equals(anterior)) total++;
            anterior = valor;
        }
        return total;
    }

    public static void main(String[] args) {
        var pais = new ArrayList<>(List.of(
            "BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"));
        System.out.println("como chegou: " + sequencias(pais) + " sequências");
        Collections.sort(pais);
        System.out.println("ordenada:    " + sequencias(pais) + " sequências");
    }
}
```

```output
como chegou: 8 sequências
ordenada:    3 sequências
```

```notes
8 = "Uma sequência nova só começa quando o valor muda."
18 = "Valores iguais ficam lado a lado."
```

```kotlin name=sequencias.kt
fun sequencias(coluna: List<String>): Int {
    var total = 0
    var anterior: String? = null
    for (valor in coluna) {
        if (valor != anterior) total++
        anterior = valor
    }
    return total
}

fun main() {
    val pais = mutableListOf(
        "BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT")
    println("como chegou: ${sequencias(pais)} sequências")
    pais.sort()
    println("ordenada:    ${sequencias(pais)} sequências")
}
```

```output
como chegou: 8 sequências
ordenada:    3 sequências
```

```notes
5 = "Uma sequência nova só começa quando o valor muda."
15 = "Valores iguais ficam lado a lado."
```

```go name=sequencias.go
package main

import (
	"fmt"
	"slices"
)

func contarSequencias(coluna []string) int {
	total := 0
	for i, valor := range coluna {
		if i == 0 || valor != coluna[i-1] {
			total++
		}
	}
	return total
}

func main() {
	pais := []string{"BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"}
	fmt.Printf("como chegou: %d sequências\n", contarSequencias(pais))
	slices.Sort(pais)
	fmt.Printf("ordenada:    %d sequências\n", contarSequencias(pais))
}
```

```output
como chegou: 8 sequências
ordenada:    3 sequências
```

```notes
11 = "Uma sequência nova só começa quando o valor muda."
21 = "Valores iguais ficam lado a lado."
```

```typescript name=sequencias.ts
function contarSequencias(coluna: string[]): number {
  let total = 0;
  let anterior: string | undefined;
  for (const valor of coluna) {
    if (valor !== anterior) total++;
    anterior = valor;
  }
  return total;
}

const pais = ["BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"];
console.log(`como chegou: ${contarSequencias(pais)} sequências`);
pais.sort();
console.log(`ordenada:    ${contarSequencias(pais)} sequências`);
```

```output
como chegou: 8 sequências
ordenada:    3 sequências
```

```notes
5 = "Uma sequência nova só começa quando o valor muda."
13 = "Valores iguais ficam lado a lado."
```

```python name=sequencias.py
from itertools import groupby

def contar_sequencias(coluna):
    # groupby junta apenas vizinhos iguais
    return sum(1 for _ in groupby(coluna))

pais = ["BR", "PT", "DE", "BR", "PT", "DE", "BR", "BR", "PT"]
print(f"como chegou: {contar_sequencias(pais)} sequências")
pais.sort()
print(f"ordenada:    {contar_sequencias(pais)} sequências")
```

```output
como chegou: 8 sequências
ordenada:    3 sequências
```

```notes
5 = "Uma sequência nova só começa quando o valor muda."
9 = "Valores iguais ficam lado a lado."
```

```ruby name=sequencias.rb
def contar_sequencias(coluna)
  # chunk_while junta vizinhos iguais
  coluna.chunk_while { |a, b| a == b }.count
end

pais = %w[BR PT DE BR PT DE BR BR PT]
puts "como chegou: #{contar_sequencias(pais)} sequências"
pais.sort!
puts "ordenada:    #{contar_sequencias(pais)} sequências"
```

```output
como chegou: 8 sequências
ordenada:    3 sequências
```

```notes
3 = "Valor novo, sequência nova."
8 = "Iguais ficam juntos."
```

## incidente-edicoes.log

{{quiz:c1-incident-1}}

# Leia menos dos arquivos

- Arquivos analíticos, como Parquet, são divididos em **row groups**, cada um com estatísticas por coluna.
- Uma consulta pula os grupos e as pastas que não podem ter o que ela quer.
- O jeito de gravar decide quanto dá para pular.

## ideia.md

```md
# Pule antes de ler
- O **particionamento** separa arquivos em pastas por uma coluna, muitas vezes a data: `vendas/dia=2026-03-17/`. Um filtro nessa coluna abre só as pastas dela.
- Cada row group guarda o **mínimo e o máximo** das colunas. Se o valor procurado está fora do intervalo, o grupo não é lido.
- O intervalo só ajuda quando valores parecidos foram gravados juntos.
- Arquivos pequenos demais custam mais para listar e abrir do que para ler; um job que os **compacta** em maiores resolve.
- Uma coluna com milhões de valores é uma chave de partição ruim: cria milhões de pastinhas.
```

## GruposDeLinhas.java

```java
import java.util.*;

public class GruposDeLinhas {
    static void buscar(String rotulo, int[][] grupos, int dia) {
        int abertos = 0;
        for (var grupo : grupos) {
            int menor = Arrays.stream(grupo).min().getAsInt();
            int maior = Arrays.stream(grupo).max().getAsInt();
            if (dia >= menor && dia <= maior) abertos++;
        }
        System.out.println(rotulo + ": abriu " + abertos + " de " + grupos.length);
    }

    public static void main(String[] args) {
        buscar("por dia   ", new int[][] {
            {1, 4, 6, 9}, {11, 14, 17, 19}, {21, 23, 26, 29}}, 17);
        buscar("misturados", new int[][] {
            {1, 14, 26, 9}, {11, 4, 17, 29}, {21, 23, 6, 19}}, 17);
    }
}
```

```output
por dia   : abriu 1 de 3
misturados: abriu 3 de 3
```

```notes
9 = "O intervalo só diz que o valor pode estar lá."
```

```kotlin name=grupos_de_linhas.kt
fun buscar(rotulo: String, grupos: List<IntArray>, dia: Int) {
    var abertos = 0
    for (grupo in grupos) {
        val menor = grupo.min()
        val maior = grupo.max()
        if (dia in menor..maior) abertos++
    }
    println("$rotulo: abriu $abertos de ${grupos.size}")
}

fun main() {
    buscar("por dia   ", listOf(
        intArrayOf(1, 4, 6, 9), intArrayOf(11, 14, 17, 19),
        intArrayOf(21, 23, 26, 29)), 17)
    buscar("misturados", listOf(
        intArrayOf(1, 14, 26, 9), intArrayOf(11, 4, 17, 29),
        intArrayOf(21, 23, 6, 19)), 17)
}
```

```output
por dia   : abriu 1 de 3
misturados: abriu 3 de 3
```

```notes
6 = "O intervalo só diz que o valor pode estar lá."
```

```go name=grupos_de_linhas.go
package main

import (
	"fmt"
	"slices"
)

func buscar(rotulo string, grupos [][]int, dia int) {
	abertos := 0
	for _, grupo := range grupos {
		if dia >= slices.Min(grupo) && dia <= slices.Max(grupo) {
			abertos++
		}
	}
	fmt.Printf("%s: abriu %d de %d\n", rotulo, abertos, len(grupos))
}

func main() {
	buscar("por dia   ", [][]int{{1, 4, 6, 9}, {11, 14, 17, 19}, {21, 23, 26, 29}}, 17)
	buscar("misturados", [][]int{{1, 14, 26, 9}, {11, 4, 17, 29}, {21, 23, 6, 19}}, 17)
}
```

```output
por dia   : abriu 1 de 3
misturados: abriu 3 de 3
```

```notes
11 = "O intervalo só diz que o valor pode estar lá."
```

```typescript name=grupos-de-linhas.ts
function buscar(rotulo: string, grupos: number[][], dia: number): void {
  let abertos = 0;
  for (const grupo of grupos) {
    const menor = Math.min(...grupo);
    const maior = Math.max(...grupo);
    if (dia >= menor && dia <= maior) abertos++;
  }
  console.log(`${rotulo}: abriu ${abertos} de ${grupos.length}`);
}

buscar("por dia   ", [[1, 4, 6, 9], [11, 14, 17, 19], [21, 23, 26, 29]], 17);
buscar("misturados", [[1, 14, 26, 9], [11, 4, 17, 29], [21, 23, 6, 19]], 17);
```

```output
por dia   : abriu 1 de 3
misturados: abriu 3 de 3
```

```notes
6 = "O intervalo só diz que o valor pode estar lá."
```

```python name=grupos_de_linhas.py
def buscar(rotulo, grupos, dia):
    abertos = 0
    for grupo in grupos:
        if min(grupo) <= dia <= max(grupo):
            abertos += 1
    print(f"{rotulo}: abriu {abertos} de {len(grupos)}")

buscar("por dia   ", [[1, 4, 6, 9], [11, 14, 17, 19], [21, 23, 26, 29]], 17)
buscar("misturados", [[1, 14, 26, 9], [11, 4, 17, 29], [21, 23, 6, 19]], 17)
```

```output
por dia   : abriu 1 de 3
misturados: abriu 3 de 3
```

```notes
4 = "O intervalo só diz que o valor pode estar lá."
```

```ruby name=grupos_de_linhas.rb
def buscar(rotulo, grupos, dia)
  abertos = grupos.count do |grupo|
    Range.new(*grupo.minmax).cover?(dia)
  end
  puts "#{rotulo}: abriu #{abertos} de #{grupos.size}"
end

buscar("por dia   ", [[1, 4, 6, 9], [11, 14, 17, 19], [21, 23, 26, 29]], 17)
buscar("misturados", [[1, 14, 26, 9], [11, 4, 17, 29], [21, 23, 6, 19]], 17)
```

```output
por dia   : abriu 1 de 3
misturados: abriu 3 de 3
```

```notes
3 = "O intervalo diz só talvez."
```

## armadilha.java

{{quiz:c2-trap-1}}

## incidente-consulta.log

{{quiz:c2-incident-1}}

# Warehouse, lake e mesh

- Um **data warehouse** recebe dados já moldados e conferidos.
- Um **data lake** guarda arquivos crus de qualquer formato e deixa a leitura para quem vier.
- **Data mesh** trata de quem é o dono do dado, não de onde ele fica.

## ideia.md

```md
# Onde os analistas leem
- **Warehouse**: o schema é conferido **na escrita**. As consultas são confiáveis; um formato novo exige mudar a carga primeiro.
- **Lake**: armazenamento de objetos barato, schema aplicado **na leitura**. Entra qualquer coisa, e um campo mudado pode passar despercebido.
- Um lake sem catálogo e sem dono vira um pântano: ninguém sabe o que um arquivo quer dizer.
- **Lakehouse**: formatos de tabela como Apache Iceberg ou Delta Lake dão transações e schema a arquivos do lake.
- **Data mesh**: cada domínio do negócio publica seus dados como um **produto**, com dono, sobre uma plataforma comum e com regras combinadas entre todos. É um jeito de organizar times.
```

```panel
kind = "table"
title = "Onde o schema é conferido"
header = ["Lugar", "Conferido", "Risco"]
rows = [
  ["Warehouse", "na escrita", "demora a receber o novo"],
  ["Lake", "na leitura", "dado ruim descoberto tarde"],
  ["Lakehouse", "na escrita, sobre arquivos", "mais uma camada a operar"],
]
```

## ArquivosCrus.java

```java
import java.util.*;

public class ArquivosCrus {
    public static void main(String[] args) {
        var arquivos = List.of(
            "pedido=1;total=30", "pedido=2;total=20", "pedido=3;valor=50");
        int soma = 0;
        for (var linha : arquivos)
            for (var par : linha.split(";"))
                if (par.startsWith("total="))
                    soma += Integer.parseInt(par.substring(6));
        System.out.println("pedidos: " + arquivos.size() + ", total: " + soma);
    }
}
```

```output
pedidos: 3, total: 50
```

```notes
6 = "O terceiro arquivo foi gravado com o campo renomeado."
11 = "Nada falha; a soma só fica menor."
```

```kotlin name=arquivos_crus.kt
fun main() {
    val arquivos = listOf(
        "pedido=1;total=30", "pedido=2;total=20", "pedido=3;valor=50")
    var soma = 0
    for (linha in arquivos)
        for (par in linha.split(";"))
            if (par.startsWith("total="))
                soma += par.removePrefix("total=").toInt()
    println("pedidos: ${arquivos.size}, total: $soma")
}
```

```output
pedidos: 3, total: 50
```

```notes
3 = "O terceiro arquivo foi gravado com o campo renomeado."
9 = "Nada falha; a soma só fica menor."
```

```go name=arquivos_crus.go
package main

import (
	"fmt"
	"strconv"
	"strings"
)

func main() {
	arquivos := []string{"pedido=1;total=30", "pedido=2;total=20", "pedido=3;valor=50"}
	soma := 0
	for _, linha := range arquivos {
		for par := range strings.SplitSeq(linha, ";") {
			if texto, ok := strings.CutPrefix(par, "total="); ok {
				valor, err := strconv.Atoi(texto)
				if err != nil {
					panic(err)
				}
				soma += valor
			}
		}
	}
	fmt.Printf("pedidos: %d, total: %d\n", len(arquivos), soma)
}
```

```output
pedidos: 3, total: 50
```

```notes
10 = "O terceiro arquivo foi gravado com o campo renomeado."
14 = "Nada falha; a soma só fica menor."
```

```typescript name=arquivos-crus.ts
const arquivos = ["pedido=1;total=30", "pedido=2;total=20", "pedido=3;valor=50"];
let soma = 0;
for (const linha of arquivos) {
  for (const par of linha.split(";")) {
    if (par.startsWith("total=")) {
      soma += Number(par.slice("total=".length));
    }
  }
}
console.log(`pedidos: ${arquivos.length}, total: ${soma}`);
```

```output
pedidos: 3, total: 50
```

```notes
1 = "O terceiro arquivo foi gravado com o campo renomeado."
6 = "Nada falha; a soma só fica menor."
```

```python name=arquivos_crus.py
arquivos = ["pedido=1;total=30", "pedido=2;total=20", "pedido=3;valor=50"]
soma = 0
for linha in arquivos:
    registro = dict(par.split("=") for par in linha.split(";"))
    soma += int(registro.get("total", 0))
print(f"pedidos: {len(arquivos)}, total: {soma}")
```

```output
pedidos: 3, total: 50
```

```notes
1 = "O terceiro arquivo foi gravado com o campo renomeado."
5 = "Nada falha; a soma só fica menor."
```

```ruby name=arquivos_crus.rb
arquivos = ["pedido=1;total=30", "pedido=2;total=20", "pedido=3;valor=50"]
soma = arquivos.sum do |linha|
  registro = linha.split(";").to_h { it.split("=") }
  registro["total"].to_i
end
puts "pedidos: #{arquivos.size}, total: #{soma}"
```

```output
pedidos: 3, total: 50
```

```notes
1 = "Campo renomeado no terceiro."
4 = "Nada falha; soma menor."
```

## incidente-pastas.log

{{quiz:c3-incident-1}}

# Registro e derivado

- O **sistema de registro** guarda o fato primeiro; o resto é **derivado** dele.
- Dado derivado pode ser jogado fora e construído de novo.
- Um job que troca a sua fatia pode rodar duas vezes sem dano.

## ideia.md

```md
# Um lugar diz o que é verdade
- Para cada fato, dê nome ao **sistema de registro**: o banco de pedidos para pedidos, o ledger para dinheiro.
- Tabelas do warehouse, índices de busca, caches e relatórios são **derivados**. Podem atrasar, e nunca corrigem a origem.
- Como dá para reconstruí-los, guarde a entrada crua e o código que a transforma.
- Um job em lote que falha roda de novo. Se ele **substitui** a fatia que produz (um dia, um mês), a segunda execução dá o mesmo resultado.
- Manter uma cópia derivada atualizada evento a evento está em Logs, CDC e processamento de streams.
```

## Reexecucao.java

```java
import java.util.*;

public class Reexecucao {
    public static void main(String[] args) {
        var registros = List.of(30, 20);
        var anexado = new ArrayList<Integer>();
        var trocado = new ArrayList<Integer>();
        for (int vez = 1; vez <= 2; vez++) {
            anexado.addAll(registros);
            trocado.clear();
            trocado.addAll(registros);
        }
        System.out.println("anexando:  " + anexado);
        System.out.println("trocando:  " + trocado);
    }
}
```

```output
anexando:  [30, 20, 30, 20]
trocando:  [30, 20]
```

```notes
8 = "O mesmo dia é processado duas vezes."
10 = "Trocar é tirar a fatia e gravar de novo."
```

```kotlin name=reexecucao.kt
fun main() {
    val registros = listOf(30, 20)
    val anexado = mutableListOf<Int>()
    val trocado = mutableListOf<Int>()
    repeat(2) {
        anexado.addAll(registros)
        trocado.clear()
        trocado.addAll(registros)
    }
    println("anexando:  $anexado")
    println("trocando:  $trocado")
}
```

```output
anexando:  [30, 20, 30, 20]
trocando:  [30, 20]
```

```notes
5 = "O mesmo dia é processado duas vezes."
7 = "Trocar é tirar a fatia e gravar de novo."
```

```go name=reexecucao.go
package main

import "fmt"

func main() {
	registros := []int{30, 20}
	var anexado, trocado []int
	for vez := 1; vez <= 2; vez++ {
		anexado = append(anexado, registros...)
		trocado = append(trocado[:0], registros...)
	}
	fmt.Println("anexando: ", anexado)
	fmt.Println("trocando: ", trocado)
}
```

```output
anexando:  [30 20 30 20]
trocando:  [30 20]
```

```notes
8 = "O mesmo dia é processado duas vezes."
10 = "Trocar é tirar a fatia e gravar de novo."
```

```typescript name=reexecucao.ts
const registros = [30, 20];
const anexado: number[] = [];
const trocado: number[] = [];
for (let vez = 1; vez <= 2; vez++) {
  anexado.push(...registros);
  trocado.length = 0;
  trocado.push(...registros);
}
console.log(`anexando:  [${anexado.join(", ")}]`);
console.log(`trocando:  [${trocado.join(", ")}]`);
```

```output
anexando:  [30, 20, 30, 20]
trocando:  [30, 20]
```

```notes
4 = "O mesmo dia é processado duas vezes."
6 = "Trocar é tirar a fatia e gravar de novo."
```

```python name=reexecucao.py
registros = [30, 20]
anexado = []
trocado = []
for vez in range(2):
    anexado.extend(registros)
    trocado.clear()
    trocado.extend(registros)
print(f"anexando:  {anexado}")
print(f"trocando:  {trocado}")
```

```output
anexando:  [30, 20, 30, 20]
trocando:  [30, 20]
```

```notes
4 = "O mesmo dia é processado duas vezes."
6 = "Trocar é tirar a fatia e gravar de novo."
```

```ruby name=reexecucao.rb
registros = [30, 20]
anexado = []
trocado = []
2.times do
  anexado.concat(registros)
  trocado.replace(registros)
end
puts "anexando:  #{anexado}"
puts "trocando:  #{trocado}"
```

```output
anexando:  [30, 20, 30, 20]
trocando:  [30, 20]
```

```notes
4 = "Mesmo dia, duas vezes."
6 = "Tirar a fatia, gravar."
```

```panel
kind = "flow"
title = "Do registro ao relatório"
caption = "Os dados andam num sentido só."
steps = [
  "sistema de registro",
  "cópia crua",
  "transformação",
  "tabela derivada",
  "relatório",
]
```

## incidente-correcao.log

{{quiz:c4-incident-1}}
