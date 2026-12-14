+++
title = "Nomes e mutabilidade"
npc = "Mestra Nora Apelido"
hello = [
  "Entre. Aqui a gente não pergunta o que um nome guarda, pergunta para onde ele aponta.",
  "Hoje você aprende quando dois nomes são um só objeto, quais objetos podem mudar e como copiar sem arrependimento.",
]
after = "Muito bem. Compare valores com ==, identidade com is, e copie antes de mudar o que é compartilhado."

[techniques.is-for-identity-eq-for-value]
name = "`is` para identidade, `==` para valor"
desc = "Use `==` para perguntar se dois objetos têm valores iguais. Use `is` só para perguntar se dois nomes apontam para um mesmo objeto, como em `x is None`. Nunca use `is` para comparar números ou textos."

[techniques.copy-before-mutating-shared]
name = "Copiar antes de mudar um valor compartilhado"
desc = "Dois nomes para uma lista são uma lista só. Antes de uma função ou de um segundo dono mudá-la, tire uma cópia com uma fatia ou `copy.copy`, ou monte e devolva um valor novo."

[techniques.deepcopy-for-nested-data]
name = "`deepcopy` para dados aninhados"
desc = "Uma cópia rasa cria um recipiente externo novo e mantém os mesmos objetos de dentro. Quando os dados têm listas ou dicts dentro, use `copy.deepcopy` para que a cópia não compartilhe nada."
+++

# Nomes, objetos e identidade

- Todo valor é um objeto, e um nome aponta para ele.
- `==` compara valores. `is` compara identidade.
- Um segundo nome para um objeto não copia nada.

## ideia.md

```md
# Nomes, objetos e identidade
- Todo valor é um objeto: números, textos, listas e funções. Cada um tem um tipo, e `type(x)` mostra qual.
- Um nome não é uma caixa com um valor dentro. É uma etiqueta que aponta para um objeto.
- `b = a` cola uma segunda etiqueta no mesmo objeto. Nada é copiado.
- `==` pergunta se dois objetos têm valores iguais. `is` pergunta se dois nomes apontam para um único e mesmo objeto.
- Teste `None` com `is None`, porque só existe um `None`.
- Atribuir de novo a um nome move a etiqueta para outro objeto. O objeto antigo não é tocado.
- Veja a documentação do Python, "Data model", sobre objetos, valores e tipos.
```

```notes
3 = "Etiqueta não é caixa: o valor mora no objeto, e os nomes só apontam para ele."
5 = "`is` compara identidade, uma pergunta diferente da igualdade."
6 = "`None` é um objeto único, então `is None` é o teste exato."
```

## nomes.py

```python
a = [1, 2, 3]
b = a
c = [1, 2, 3]
print(a == c)
print(a is c)
print(a is b)
print(type(a).__name__, type(len).__name__, type(3).__name__)
```

```output
True
False
True
list builtin_function_or_method int
```

```notes
2 = "`b` é uma segunda etiqueta na mesma lista, não uma cópia."
3 = "Uma lista nova que por acaso guarda valores iguais."
5 = "Valores iguais, mas dois objetos, então `is` diz `False`."
7 = "Listas, funções e números têm um tipo: todos são objetos."
```

## reatribuir.py

```python
heroi = "Ada"
convidado = heroi
heroi = "Bo"
print(convidado)
print(heroi is convidado)
```

```output
Ada
False
```

```notes
3 = "Isto move a etiqueta `heroi` para outro texto. `convidado` continua apontando para `Ada`."
```

# Mutável e imutável

- Números, textos e tuplas não mudam depois de criados.
- Listas, dicts e sets mudam no mesmo lugar.
- `+=` muda uma lista no lugar, mas refaz uma tupla ou um texto.

## ideia.md

```md
# Mutável e imutável
- Um objeto imutável nunca muda depois de criado: números, strings e tuplas.
- Um objeto mutável pode mudar no mesmo lugar: listas, dicts e sets.
- `+=` numa lista estende a mesma lista, então todo outro nome dela vê a mudança.
- `+=` numa tupla, numa string ou num número cria um objeto novo e move o nome para ele.
- Atribuir a um item, como em `t[0] = 1`, falha com `TypeError` numa tupla ou numa string.
- Uma tupla é fixa só no seu próprio nível: uma lista dentro dela ainda pode mudar.
- Veja a documentação do Python, "Data model", sobre a hierarquia de tipos padrão.
```

```notes
4 = "Uma lista muda no lugar, e nenhuma lista nova é criada."
5 = "Uma tupla precisa de um objeto novo a cada mudança, então `+=` não age no lugar."
7 = "Uma tupla fixa quais objetos ela guarda, não o que esses objetos fazem por dentro."
```

## mutavel.py

```python
etiquetas = ["a", "b"]
antes = etiquetas
etiquetas += ["c"]
print(antes, antes is etiquetas)
par = ("a", "b")
velho = par
par += ("c",)
print(velho, velho is par)
nome = "ab"
outro = nome
nome += "c"
print(outro, outro is nome)
```

```output
['a', 'b', 'c'] True
('a', 'b') False
ab False
```

```notes
3 = "Numa lista, `+=` muda o mesmo objeto, então `antes` mostra o item novo."
7 = "Uma tupla não cresce, então `par` passa para uma tupla nova e maior."
8 = "`velho` ainda guarda a tupla curta: outro objeto."
11 = "Igual para texto: `+=` cria uma string nova, então `outro` fica com `ab`."
```

## item_de_tupla.py

```python
tesouro = (1, [2])
tesouro[1].append(3)
print(tesouro)
tesouro[0] = 9
```

```output
(1, [2, 3])
Traceback (most recent call last):
  File "item_de_tupla.py", line 4, in <module>
    tesouro[0] = 9
    ~~~~~~~^^^
TypeError: 'tuple' object does not support item assignment
```

```notes
2 = "A tupla guarda essa lista, e a lista em si ainda pode mudar."
4 = "Uma posição da tupla não pode receber outro objeto."
```

## incidente_posicao.log

{{quiz:c2-incident-1}}

# Apelidos e argumentos

- Dois nomes para uma lista são apelidos: a mudança aparece nos dois.
- Uma chamada atribui cada argumento ao seu parâmetro. Nada é copiado.
- Uma função pode mudar a lista de quem chamou, mas não religar o nome dessa pessoa.

## ideia.md

```md
# Apelidos e argumentos
- Dois nomes para uma lista são apelidos: a mudança feita por um deles aparece nos dois.
- Uma chamada atribui cada argumento ao seu parâmetro, como o `=` faz. Nenhuma cópia é feita.
- Isso se chama passagem por atribuição: o parâmetro é um novo nome para o objeto de quem chamou.
- Um método como `append` muda o objeto, então quem chamou vê a mudança.
- `param = ...` só move o nome local, e quem chamou não vê nada. `param += ...` numa lista muda o próprio objeto.
- Para proteger os dados de quem chamou, copie antes (próximo capítulo) ou devolva um valor novo.
- Em Rust, os mestres do C1 `rust-ownership-moves` e `rust-borrowing` mostram um compilador que recusa dois nomes capazes de escrever no mesmo valor. O Python deixa todo apelido escrever.
- Veja a documentação do Python, "Programming FAQ", sobre como os argumentos são passados.
```

```notes
3 = "Nenhuma cópia é feita quando uma chamada entrega um argumento."
6 = "Duas linhas parecidas se comportam diferente: uma religa, a outra muda o objeto."
8 = "Compare com os mestres de Rust citados aqui: apelidar um valor mutável é erro de compilação lá."
```

## apelidos.py

```python
def juntar_item(mochila, item):
    mochila.append(item)


def renomear(titulo):
    titulo = titulo.upper()


grupo = ["Ada"]
lista = grupo
lista.append("Bo")
print(grupo)
juntar_item(grupo, "mapa")
print(grupo)
rotulo = "chefe"
renomear(rotulo)
print(rotulo)
```

```output
['Ada', 'Bo']
['Ada', 'Bo', 'mapa']
chefe
```

```notes
11 = "`lista` é um apelido, então isto também muda `grupo`."
13 = "Dentro de `juntar_item`, `mochila` é outro nome para `grupo`, então quem chamou vê o item novo."
16 = "`renomear` só move a sua própria etiqueta `titulo`, então `rotulo` fica como estava."
```

## mais_ou_mais_igual.py

```python
def com_mais(sacola):
    sacola = sacola + ["x"]


def com_mais_igual(sacola):
    sacola += ["x"]


itens = []
com_mais(itens)
print(itens)
com_mais_igual(itens)
print(itens)
```

```output
[]
['x']
```

```notes
2 = "`sacola + [...]` cria uma lista nova, e a etiqueta `sacola` passa para ela."
6 = "`sacola += [...]` estende a lista que quem chamou também guarda."
```

## incidente_config.log

{{quiz:c3-incident-1}}

# Cópias

- Uma cópia rasa é uma lista externa nova que compartilha os objetos de dentro.
- `copy.deepcopy` copia também os objetos de dentro.
- `[linha] * n` repete uma referência, não n linhas.

## ideia.md

```md
# Cópias
- `itens[:]`, `list(itens)`, `itens.copy()` e `copy.copy(itens)` fazem uma cópia rasa: uma lista externa nova com os mesmos objetos de dentro.
- `copy.deepcopy(itens)` copia também os objetos de dentro, em qualquer profundidade.
- Uma cópia rasa basta para números ou textos, que não mudam por dentro.
- Com listas ou dicts dentro, a cópia rasa ainda os compartilha, e uma mudança aparece no original.
- `[linha] * 3` repete uma referência três vezes, então `[[0] * 3] * 3` é uma linha só vista três vezes.
- Monte linhas separadas com `[[0] * 3 for _ in range(3)]`, que roda `[0] * 3` uma vez por linha.
```

```notes
3 = "Profunda quer dizer a árvore inteira, não só o primeiro nível."
6 = "A repetição copia a referência, nunca a linha."
7 = "A expressão depois do `for` é calculada de novo para cada linha."
```

## copias.py

```python
import copy

grade = [[1, 2], [3, 4]]
fatiada = grade[:]
rasa = copy.copy(grade)
funda = copy.deepcopy(grade)
grade[0].append(9)
print(fatiada[0])
print(rasa[0])
print(funda[0])
print(fatiada is grade, fatiada[0] is grade[0], funda[0] is grade[0])
```

```output
[1, 2, 9]
[1, 2, 9]
[1, 2]
False True False
```

```notes
4 = "Uma lista externa nova, com as mesmas duas listas de dentro."
6 = "Só esta cópia cria listas de dentro novas."
7 = "A mudança passa por uma lista de dentro que duas cópias compartilham."
11 = "`fatiada` é uma lista nova, mas a primeira linha dela é exatamente o mesmo objeto."
```

## grade.py

```python
errada = [[0] * 3] * 3
errada[0][1] = 7
print(errada)
certa = [[0] * 3 for _ in range(3)]
certa[0][1] = 7
print(certa)
print(errada[0] is errada[2], certa[0] is certa[2])
```

```output
[[0, 7, 0], [0, 7, 0], [0, 7, 0]]
[[0, 7, 0], [0, 0, 0], [0, 0, 0]]
True False
```

```notes
1 = "Uma linha só, listada três vezes."
4 = "Três linhas separadas, cada uma criada pelo seu próprio `[0] * 3`."
7 = "As linhas de `errada` são um objeto, e as de `certa` são três."
```

## armadilha_grade.py

{{quiz:c4-trap-1}}

## incidente_inventario.log

{{quiz:c4-incident-1}}

# Extra: contagem de referências e números pequenos

- O CPython conta as referências a cada objeto.
- `sys.getrefcount` mostra a contagem, mais um da própria chamada.
- `is` em números pode parecer funcionar. É um detalhe, não uma regra.

## ideia.md

```md
# Extra: contagem de referências e números pequenos
- O CPython guarda a contagem de nomes e contêineres que se referem a cada objeto. Em zero, a memória é liberada.
- `sys.getrefcount(x)` mostra a contagem, mais um do argumento da própria chamada. Compare com uma base, não com um número fixo.
- `del nome` remove uma etiqueta, e a contagem cai em um.
- O CPython reaproveita alguns números pequenos, então `is` em dois ints pequenos iguais pode dar `True`. Quais números são compartilhados é um detalhe de implementação, e muda entre versões.
- Nunca use `is` para comparar números ou textos. Guarde o `is` para `None` e para perguntar se dois nomes são um só objeto.
- Veja a documentação do Python, "sys" (getrefcount) e "Data model".
```

```notes
2 = "Em zero ninguém aponta para o objeto, então a memória dele pode ser liberada."
3 = "O argumento da chamada é mais uma referência, então leia uma diferença."
5 = "Um cache de ints pequenos é o motivo de o exemplo abaixo poder dizer `True`."
```

## contagem_refs.py

```python
import sys

dados = []
base = sys.getrefcount(dados)
apelido = dados
print(sys.getrefcount(dados) - base)
del apelido
print(sys.getrefcount(dados) - base)
```

```output
1
0
```

```notes
4 = "A base já conta `dados` e o argumento da chamada."
5 = "Uma etiqueta nova é uma referência a mais."
7 = "O `del` remove a etiqueta, e a contagem volta."
```

## inteiros_pequenos.py

```python
a = int("100")
b = int("100")
print(a is b)
c = int("50000")
d = int("50000")
print(c is d)
print(c == d)
```

```output
True
False
True
```

```notes
3 = "Compartilhado, porque o CPython guarda ints pequenos em cache: não é regra da linguagem."
6 = "O mesmo valor numérico, mas dois objetos."
7 = "`==` é o teste que dá verdadeiro em qualquer lugar."
```

## incidente_ids.log

{{quiz:c5-incident-1}}
