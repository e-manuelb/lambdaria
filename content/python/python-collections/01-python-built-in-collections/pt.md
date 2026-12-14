+++
title = "Coleções embutidas"
npc = "Mestre Ivo Balde"
hello = [
  "Bem-vindo ao almoxarifado. Cada pilha aqui tem a prateleira certa, e escolher a errada cobra caro depois.",
  "Hoje você aprende listas, dicts e sets, como montá-los numa linha só e qual pegar para cada serviço.",
]
after = "Bem ordenado. Escolha a estrutura pela pergunta que você faz, nunca confie na ordem de um set e nunca mude uma coleção enquanto percorre ela."

[techniques.sorted-returns-sort-mutates]
name = "`sorted` devolve, `sort` muda"
desc = "`sorted(itens)` deixa a lista quieta e devolve uma nova ordenada. `itens.sort()` reordena a própria lista e devolve `None`, então nunca escreva `ranking = itens.sort()`."

[techniques.dict-get-for-optional-keys]
name = "`dict.get` para chaves opcionais"
desc = "Quando uma chave pode faltar, `d.get(chave, padrao)` dá um valor padrão em vez de levantar `KeyError`. Use `d[chave]` só quando faltar a chave é mesmo um bug."

[techniques.counter-and-defaultdict-over-manual-counting]
name = "`Counter` e `defaultdict` no lugar da contagem manual"
desc = "Não escreva à mão a dança do `if chave in d`. `Counter(itens)` conta, e `defaultdict(list)` cria o grupo que falta no primeiro uso."

[techniques.never-trust-set-order]
name = "Nunca confie na ordem de um set"
desc = "Um set de strings é percorrido numa ordem diferente de uma execução para outra. Quando a ordem importa, imprima `sorted(s)`, ou guarde a ordem de inserção com `dict.fromkeys(itens)`."

[techniques.never-mutate-while-iterating]
name = "Nunca mude enquanto percorre"
desc = "Adicionar ou remover itens de uma coleção dentro de um `for` sobre ela pula itens ou levanta um erro. Percorra uma cópia, ou monte uma coleção nova com uma comprehension."
+++

# Listas, fatias e ordenação

- Uma lista guarda os itens em ordem.
- `append` adiciona um item, `extend` adiciona vários.
- `sorted` devolve uma lista nova, `sort` muda a própria lista.

## ideia.md

```md
# Listas, fatias e ordenação
- Uma lista guarda os itens em ordem, e a posição conta a partir de 0. Uma posição negativa conta a partir do fim.
- `itens[a:b]` é uma fatia: uma lista nova com as posições de `a` até `b`, sem incluir `b`. `itens[::2]` pega um item sim, um não.
- `append(x)` adiciona `x` como um item. `extend(xs)` adiciona cada item de `xs`.
- `sorted(itens)` devolve uma lista nova. `itens.sort()` reordena a própria lista e devolve `None`.
- `key=` dá o nome de uma função que transforma um item no valor a comparar, como em `key=len`. `reverse=True` inverte a ordem.
- A ordenação é estável: itens que comparam como iguais mantêm a ordem antiga.
- Não adicione nem remova itens de uma lista enquanto um `for` a percorre. O capítulo 4 explica.
- Veja a documentação do Python, "Data Structures" e "Sorting Techniques".
```

```notes
5 = "Efeitos opostos: uma devolve uma lista nova, a outra nada."
6 = "A chave roda uma vez por item, e os resultados decidem a ordem."
7 = "A estabilidade permite ordenar por uma chave e depois por outra."
```

## fatias.py

```python
mochila = ["corda", "mapa", "tocha", "chave", "moeda"]
print(mochila[1:3])
print(mochila[-2:])
print(mochila[::2])
extras = ["gema", "anel"]
mochila.append(extras)
print(len(mochila))
mochila = mochila[:5]
mochila.extend(extras)
print(len(mochila), mochila[-1])
```

```output
['mapa', 'tocha']
['chave', 'moeda']
['corda', 'tocha', 'moeda']
6
7 anel
```

```notes
2 = "O fim da fatia fica de fora, então isto pega as posições 1 e 2."
6 = "`append` adiciona a lista inteira como um item, então o tamanho cresce 1."
9 = "`extend` adiciona cada item de `extras` separado, então o tamanho cresce 2."
```

## ordenar.py

```python
palavras = ["pera", "Figo", "amora", "kiwi"]
print(sorted(palavras))
print(sorted(palavras, key=str.lower))
print(sorted(palavras, key=len, reverse=True))
print(palavras)
resposta = palavras.sort()
print(resposta)
print(palavras)
```

```output
['Figo', 'amora', 'kiwi', 'pera']
['amora', 'Figo', 'kiwi', 'pera']
['amora', 'pera', 'Figo', 'kiwi']
['pera', 'Figo', 'amora', 'kiwi']
None
['Figo', 'amora', 'kiwi', 'pera']
```

```notes
2 = "`sorted` devolve uma lista nova, e `palavras` fica como estava."
3 = "Maiúsculas vêm antes das minúsculas, a menos que a chave use minúsculas."
4 = "`pera`, `Figo` e `kiwi` têm o mesmo tamanho, então mantêm a ordem antiga."
6 = "`sort` reordena `palavras` e devolve `None`."
```

## incidente_sort_none.log

{{quiz:c1-incident-1}}

# Dicts e contagem

- Um dict guarda a ordem de inserção.
- `get` e `setdefault` tratam uma chave que falta.
- `Counter` e `defaultdict` substituem a contagem escrita à mão.

## ideia.md

```md
# Dicts e contagem
- Um dict liga chaves a valores e, desde o Python 3.7, guarda a ordem de inserção. Percorrê-lo a segue.
- `d[chave]` levanta `KeyError` quando a chave falta. `d.get(chave)` dá `None` no lugar, e `d.get(chave, padrao)` dá o seu padrão.
- `d.setdefault(chave, valor)` devolve o valor guardado, e antes guarda `valor` se a chave faltava.
- `defaultdict(list)` cria o valor que falta chamando `list`, então `d[chave].append(x)` não precisa de teste. Até só ler uma chave que falta a guarda.
- `Counter(itens)` conta quantas vezes cada item aparece. Um item ausente conta 0, e `most_common(n)` lista os primeiros.
- Não adicione nem remova chaves de um dict enquanto o percorre: o Python para com um `RuntimeError`.
- Veja a documentação do Python, "Built-in Types" (mapping types) e "collections".
```

```notes
3 = "Escolha pelo sentido: `get` quando faltar é normal, `d[chave]` quando faltar é um bug."
5 = "Um grupo aparece na primeira vez que é usado, sem nenhum `if` no seu código."
6 = "Um `Counter` é um dict de contagens, então substitui um laço que soma um."
```

## dict_basico.py

```python
estoque = {"corda": 3, "mapa": 1}
estoque["tocha"] = 5
estoque["mapa"] = 2
print(list(estoque))
print(estoque.get("chave"))
print(estoque.get("chave", 0))
prateleiras = {}
prateleiras.setdefault("ferramentas", []).append("serra")
prateleiras.setdefault("ferramentas", []).append("machado")
print(prateleiras)
print(estoque["chave"])
```

```output
['corda', 'mapa', 'tocha']
None
0
{'ferramentas': ['serra', 'machado']}
Traceback (most recent call last):
  File "dict_basico.py", line 11, in <module>
    print(estoque["chave"])
          ~~~~~~~^^^^^^^^^
KeyError: 'chave'
```

```notes
4 = "As chaves saem na ordem em que entraram. Mudar `mapa` não o moveu."
6 = "Um padrão esconde a falta, o que só é certo quando faz sentido."
9 = "A lista já existe, então `setdefault` a devolve e `machado` entra."
11 = "Aqui faltar a chave é um erro, e o traceback a nomeia."
```

## contagem.py

```python
from collections import Counter, defaultdict

palavras = "vermelho azul vermelho verde azul vermelho".split()
contagem = Counter(palavras)
print(contagem.most_common(2))
print(contagem["preto"])
grupos = defaultdict(list)
for palavra in palavras:
    grupos[len(palavra)].append(palavra)
print(dict(grupos))
grupos[9]
print(9 in grupos)
```

```output
[('vermelho', 3), ('azul', 2)]
0
{8: ['vermelho', 'vermelho', 'vermelho'], 4: ['azul', 'azul'], 5: ['verde']}
True
```

```notes
6 = "Uma palavra que nunca apareceu conta 0, e nenhum erro é levantado."
9 = "A primeira palavra de cada tamanho não acha lista, e o `defaultdict` cria uma."
11 = "Só ler uma chave que falta guarda uma lista vazia embaixo dela."
```

## incidente_chave_ausente.log

{{quiz:c2-incident-1}}

# Sets e frozenset

- Um set guarda cada valor uma vez.
- A busca é rápida, mas a ordem não é sua.
- Um `frozenset` não muda, então pode ser chave.

## ideia.md

```md
# Sets e frozenset
- Um set guarda cada valor uma vez e não tem posições. `{1, 2}` cria um, e `set()` um vazio, porque `{}` é um dict vazio.
- `x in s` é rápido por maior que o set seja: calcula o hash de `x` e vai direto ao lugar. Uma lista confere os itens um por um.
- `&` fica com o que está nos dois sets, `|` junta, e `-` fica com o que está só no da esquerda.
- Os itens precisam ser hashable: uma lista não entra num set, mas uma tupla de números ou textos entra.
- Um `frozenset` não muda, então também é hashable: pode ser chave de dict.
- O Python sorteia o hash de todo `str` e `bytes` de novo a cada início, então um set de strings é percorrido numa ordem diferente a cada execução.
- Nunca confie na ordem de um set: imprima `sorted(s)`, ou use `dict.fromkeys(itens)` para itens únicos na ordem de inserção.
- Veja a documentação do Python, "Built-in Types" (set types).
```

```notes
3 = "Um set responde no mesmo tempo para 10 itens ou 10 milhões."
7 = "Por isso a lição nunca imprime um set cru."
8 = "Ordene para ter ordem fixa. Use `dict.fromkeys` para a ordem da primeira aparição."
```

## conjuntos.py

```python
vistos = {"ana", "bo"}
vistos.add("ana")
vistos.add("cy")
print(len(vistos), "bo" in vistos)
esquerda = {"x", "y", "z"}
direita = {"y", "z", "w"}
print(sorted(esquerda & direita), sorted(esquerda | direita), sorted(esquerda - direita))
rota = frozenset({"a", "b"})
custo = {rota: 7}
print(custo[frozenset({"b", "a"})])
```

```output
3 True
['y', 'z'] ['w', 'x', 'y', 'z'] ['x']
7
```

```notes
2 = "Adicionar um valor que já está lá não muda nada."
7 = "Todo resultado passa por `sorted`, então a impressão tem ordem fixa."
8 = "Um frozenset pode ser chave: nunca muda por baixo do dict."
10 = "Sets iguais acham a mesma chave, em qualquer ordem escrita."
```

## sem_repetir.py

```python
etiquetas = ["b", "a", "b", "c", "a"]
print(sorted(set(etiquetas)))
print(list(dict.fromkeys(etiquetas)))
print(len(set(etiquetas)) == len(etiquetas))
```

```output
['a', 'b', 'c']
['b', 'a', 'c']
False
```

```notes
2 = "`set` descarta as repetidas, e `sorted` dá ao resultado uma ordem fixa."
3 = "As chaves de um dict são únicas e guardam a ordem de inserção."
```

## incidente_ordem_relatorio.log

{{quiz:c3-incident-1}}

# Comprehensions

- Uma comprehension monta uma lista, um dict ou um set numa expressão só.
- Monte uma coleção nova em vez de remover itens enquanto percorre.
- O Python 3.15 deixa a comprehension desempacotar com `*` e `**`.

## ideia.md

```md
# Comprehensions
- `[f(x) for x in xs if teste]` monta uma lista. `{k: v for ...}` monta um dict, e `{x for ...}` monta um set.
- Uma comprehension monta uma coleção nova e deixa a origem quieta. Lê melhor que um laço com `append` e `if`.
- Nunca mude enquanto percorre: `remove` dentro de um `for` desloca os itens seguintes para a esquerda, e o laço pula o item depois de cada remoção. Monte uma lista nova, ou percorra uma cópia.
- O Python 3.15 traz o desempacotamento em comprehensions (PEP 798): `[*linha for linha in linhas]` junta as linhas numa lista só, e `{**d for d in dicts}` junta dicts.
- Antes do 3.15, a mesma lista plana pedia dois laços: `[x for linha in linhas for x in linha]`.
- Num dict juntado, uma chave posterior vence uma anterior.
- Veja a PEP 798, "Unpacking in Comprehensions", e a documentação do Python, "Data Structures" (list comprehensions).
```

```notes
4 = "Um laço que remove da própria lista lê itens que se mexeram."
5 = "`*linha` adiciona cada item de `linha`; `linha` sozinha adicionaria a lista."
7 = "Os dicts são juntados da esquerda para a direita, então o último vence."
```

## compreensoes.py

```python
precos = {"corda": 5, "mapa": 12, "tocha": 3}
baratos = [nome for nome, custo in precos.items() if custo < 10]
dobro = {nome: custo * 2 for nome, custo in precos.items()}
tamanhos = {len(nome) for nome in precos}
print(baratos)
print(dobro)
print(sorted(tamanhos))
```

```output
['corda', 'tocha']
{'corda': 10, 'mapa': 24, 'tocha': 6}
[4, 5]
```

```notes
2 = "O `if` no fim fica só com os nomes que passam no teste."
3 = "A mesma forma com `chave: valor` monta um dict."
4 = "Chaves em volta de um valor só montam um set."
```

## remover_no_laco.py

```python
numeros = [2, 4, 6, 7, 8]
for n in numeros:
    if n % 2 == 0:
        numeros.remove(n)
print(numeros)
numeros = [2, 4, 6, 7, 8]
print([n for n in numeros if n % 2 != 0])
print(numeros)
```

```output
[4, 7]
[7]
[2, 4, 6, 7, 8]
```

```notes
4 = "Remover um item move o próximo para o lugar que o laço acabou de deixar, e esse é pulado."
7 = "A comprehension guarda os números ímpares numa lista nova."
8 = "A lista de origem não foi tocada."
```

## desempacotar.py

```python
linhas = [[1, 2], [3], [4, 5]]
print([x for linha in linhas for x in linha])
print([*linha for linha in linhas])
padroes = [{"vida": 10}, {"mana": 4}, {"vida": 12}]
print({**p for p in padroes})
print(sorted({*linha for linha in linhas}))
```

```output
[1, 2, 3, 4, 5]
[1, 2, 3, 4, 5]
{'vida': 12, 'mana': 4}
[1, 2, 3, 4, 5]
```

```notes
2 = "O jeito antigo: dois laços numa comprehension."
3 = "O jeito do 3.15: `*linha` desempacota cada linha no resultado."
5 = "`vida` é 12, porque vence o último dict com essa chave."
```

## armadilha_remover.py

{{quiz:c4-trap-1}}

# Extra: deque, heapq, bisect e como escolher

- `deque` é uma fila com pontas rápidas.
- `heapq` dá o menor item em seguida.
- `bisect` busca numa lista que já está ordenada.

## ideia.md

```md
# Extra: deque, heapq, bisect e como escolher
- `collections.deque` é uma fila com `append` e `popleft` rápidos. `deque(maxlen=n)` descarta o item mais antigo quando um novo não cabe.
- `list.pop(0)` desloca todos os itens, então uma lista comum é uma fila lenta.
- `heapq` mantém uma lista como heap: `heappush` adiciona um item, e `heappop` remove o menor. `nsmallest(n, itens)` dá os n menores.
- `bisect` acha uma posição numa lista que já está ordenada. `bisect_left` e `bisect_right` diferem nos itens iguais, e `insort` insere e mantém a ordem.
- Numa lista que não está ordenada, `bisect` ainda responde, mas a resposta não significa nada.
- Em Rust, `BTreeMap` e `BTreeSet` em `crates/shared/src/progress.rs` mantêm as chaves ordenadas, então o progresso salvo sempre as lista numa ordem fixa. Um dict do Python guarda a ordem de inserção, e um set não promete nenhuma.
- Escolha pela pergunta que você faz: a tabela tem a prateleira de cada uma.
- Veja a documentação do Python, "collections", "heapq" e "bisect".
```

```notes
3 = "Tirar da frente de uma lista move todos os itens que vêm depois."
5 = "Uma lista pode ter itens iguais, então há dois lugares a nomear: antes deles e depois deles."
6 = "O `bisect` nunca confere se a lista está ordenada: ele confia em você."
7 = "Uma comparação com o Rust do Lambdaria, não código Python: lá, a ordem é escolhida de propósito."
```

```panel
kind = "table"
title = "Qual estrutura?"
header = ["Sua pergunta", "Pegue"]
rows = [
  ["O item numa posição, em ordem", "`list`"],
  ["O valor de uma chave", "`dict`"],
  ["Está lá? Ou: sem repetidos", "`set`"],
  ["Pôr e tirar pelas duas pontas", "`deque`"],
  ["Sempre o menor em seguida", "`heapq`"],
  ["Onde cabe numa lista ordenada", "`bisect`"],
]
```

## filas.py

```python
import heapq
from collections import deque

recentes = deque(maxlen=3)
for n in range(1, 6):
    recentes.append(n)
recentes.appendleft(0)
print(list(recentes))
tarefas = []
for tarefa in [(3, "varrer"), (1, "publicar"), (2, "testar")]:
    heapq.heappush(tarefas, tarefa)
print(heapq.heappop(tarefas))
print(heapq.nsmallest(2, [9, 4, 7, 1]))
```

```output
[0, 3, 4]
(1, 'publicar')
[1, 4]
```

```notes
4 = "Cabem no máximo três itens, então os mais antigos caem pela esquerda."
7 = "O deque está cheio, então adicionar à esquerda empurra para fora o item da extrema direita."
12 = "Tuplas comparam pelo primeiro número, então a menor prioridade sai primeiro."
```

## busca.py

```python
import bisect

niveis = [10, 20, 40, 80]
print(bisect.bisect_left(niveis, 40), bisect.bisect_right(niveis, 40))
bisect.insort(niveis, 30)
print(niveis)
```

```output
2 3
[10, 20, 30, 40, 80]
```

```notes
4 = "O 40 está na lista: left dá o lugar antes dele, right dá o lugar depois."
5 = "O `insort` achou o lugar do 30 e manteve a lista ordenada."
```

## incidente_bisect.log

{{quiz:c5-incident-1}}
