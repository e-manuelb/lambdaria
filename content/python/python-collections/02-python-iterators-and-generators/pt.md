+++
title = "Iteradores e geradores"
npc = "Mestre Rui Correnteza"
hello = [
  "Bem-vindo ao cais. Aqui a água passa uma vez só, e quem não pega o balde na hora fica olhando o leito seco.",
  "Hoje você aprende a pedir itens um a um, a deixar uma função pausar no meio e a não ler duas vezes uma corrente que só passa uma.",
]
after = "Boa pescaria. Puxe os itens sob demanda, ordene antes de agrupar vizinhos e lembre: iterador esgotado só entrega silêncio."

[techniques.generators-for-streams]
name = "Geradores para fluxos"
desc = "Para um fluxo grande ou sem fim, como as linhas de um arquivo, use um gerador ou uma expressão geradora e deixe quem consome puxar um item por vez, em vez de montar uma lista inteira na memória."

[techniques.an-iterator-runs-once]
name = "Um iterador roda uma vez"
desc = "`zip`, `map`, `filter` e geradores se esgotam na primeira leitura, e a segunda vem vazia, sem erro. Para ler duas vezes, guarde com `list(...)` ou crie um iterador novo."

[techniques.sort-before-groupby]
name = "Ordene antes de `groupby`"
desc = "`groupby` só junta itens vizinhos de mesma chave. Ordene os dados pela mesma chave antes, senão a mesma chave vira vários grupos."
+++

# Iterável e iterador

- Um iterável é o que um `for` percorre. Um iterador entrega um item por `next`.
- `iter` pede o iterador, e `StopIteration` avisa que acabou.
- Um `for` faz exatamente isso por baixo.

## ideia.md

```md
# Iterável e iterador
- Um iterável é qualquer coisa que um `for` percorre: lista, tupla, dict, texto, `range`.
- `iter(x)` pede ao iterável um iterador. O iterador lembra onde parou e entrega um item a cada `next`.
- Quando os itens acabam, `next` levanta `StopIteration`. É assim que um iterador diz que terminou.
- `next(it, padrao)` devolve o padrão no lugar de levantar `StopIteration`.
- Um `for` chama `iter` uma vez, chama `next` até o `StopIteration` e o captura sem avisar.
- Um iterador devolve a si mesmo em `iter(it)`. Uma lista devolve um iterador novo a cada `iter`, por isso você a percorre quantas vezes quiser.
- Um arquivo aberto é um iterador de linhas.
- `next` direto numa lista levanta `TypeError`: peça um iterador com `iter` primeiro.
- Veja a documentação do Python, "Functional Programming HOWTO", na parte sobre iteradores.
```

```notes
3 = "Cada `next` pede um item, e nada além disso é calculado."
4 = "`StopIteration` é o aviso de fim, não uma falha."
7 = "Esta diferença explica por que uma lista pode ser percorrida de novo e um iterador não."
```

```panel
kind = "table"
title = "Iterável ou iterador"
header = ["Coisa", "`iter(x)`", "`next(x)`"]
rows = [
  ["lista, tupla, `range`", "iterador novo", "`TypeError`"],
  ["iterador, gerador, arquivo", "ele mesmo", "próximo item"],
]
```

## iterar_a_mao.py

```python
rota = ["cais", "ponte", "farol"]
andador = iter(rota)
print(next(andador))
print(next(andador))
print(next(andador))
print(iter(andador) is andador, iter(rota) is rota)
print(next(andador))
```

```output
cais
ponte
farol
True False
Traceback (most recent call last):
  File "iterar_a_mao.py", line 7, in <module>
    print(next(andador))
          ~~~~^^^^^^^^^
StopIteration
```

```notes
2 = "`iter` pede à lista um iterador, que lembra onde parou."
3 = "Cada `next` entrega o item seguinte."
6 = "Um iterador devolve a si mesmo em `iter`. Uma lista devolve um iterador novo a cada vez."
7 = "Acabaram os itens: `next` levanta `StopIteration`."
```

## o_que_o_for_faz.py

```python
rota = ["cais", "ponte", "farol"]
print(hasattr(rota, "__next__"), hasattr(iter(rota), "__next__"))
andador = iter(rota)
while True:
    try:
        parada = next(andador)
    except StopIteration:
        break
    print("visita", parada)
print(len(list(rota)), len(list(rota)))
```

```output
False True
visita cais
visita ponte
visita farol
3 3
```

```notes
2 = "A lista é iterável, mas não tem `__next__`. O iterador tem."
4 = "Este laço é o que um `for` faz por baixo."
7 = "`StopIteration` é o sinal de fim, e o `for` o captura em silêncio."
10 = "Cada `list(rota)` pega um iterador novo, então a lista dá as mesmas 3 paradas outra vez."
```

# Funções geradoras e yield

- Uma função com `yield` devolve um gerador quando chamada. Nada do corpo roda ainda.
- Cada `next` roda até o próximo `yield` e congela a função ali.
- Um gerador entrega um item de cada vez, então serve para fluxos grandes.

## ideia.md

```md
# Funções geradoras e yield
- Uma função com `yield` no corpo é uma função geradora. Chamá-la não roda o corpo: devolve um gerador.
- Cada `next` roda o corpo até o próximo `yield`, entrega o valor e congela a função ali, com as variáveis locais.
- Quando o corpo termina, o gerador levanta `StopIteration` e o `for` para.
- Um gerador é um iterador: serve para `for`, `list`, `sum` e `next`.
- Só o item atual precisa caber na memória, e um gerador pode até não ter fim.
- `arquivo.readlines()` monta a lista com todas as linhas de uma vez. `for linha in arquivo` lê uma por vez.
- `return` encerra a função e não entrega item. Para entregar um item, use `yield`.
- Veja PEP 255, "Simple Generators".
```

```notes
2 = "Chamar a função não executa nada do corpo."
3 = "O estado fica guardado entre um item e o seguinte."
7 = "Ler com `readlines` custa a memória do arquivo inteiro, e `for linha in arquivo` custa uma linha."
```

## preguicoso.py

```python
def lanternas(quantas):
    print("acendimento comeca")
    for numero in range(1, quantas + 1):
        print("acendendo", numero)
        yield numero
    print("acendimento termina")


gerador = lanternas(2)
print("gerador criado")
print(next(gerador))
print(next(gerador))
print(list(gerador))
```

```output
gerador criado
acendimento comeca
acendendo 1
1
acendendo 2
2
acendimento termina
[]
```

```notes
1 = "O `yield` no corpo faz disto uma função geradora."
5 = "`yield` entrega o valor e congela a função neste ponto."
9 = "Chamar `lanternas` só cria o gerador. O corpo ainda não rodou."
13 = "`list` esvazia o que sobrou: o resto do corpo roda e o gerador termina."
```

## acumulado.py

```python
def acumulado(valores):
    total = 0
    for valor in valores:
        total += valor
        yield total


print(list(acumulado([3, 1, 4])))
print(type(acumulado([])).__name__)
```

```output
[3, 4, 8]
generator
```

```notes
4 = "`total` guarda o valor entre um `yield` e o seguinte: o estado fica no gerador pausado."
9 = "O tipo é `generator`, um iterador."
```

## incidente_memoria.log

{{quiz:c2-incident-1}}

# Geradores em cadeia e itertools

- Uma expressão geradora é um gerador sem `def`.
- Estágios em cadeia puxam um item de cada vez.
- `groupby` só junta vizinhos.

## ideia.md

```md
# Geradores em cadeia e itertools
- Uma expressão geradora, `(f(x) for x in dados if cond)`, é um gerador sem `def`. Nada roda até alguém puxar.
- Em cadeia, cada estágio puxa do anterior, um item por vez. Quem faz tudo andar é o consumidor final, como `sum` ou um `for`.
- `yield from outro` entrega cada item de outro iterável, sem um laço manual.
- `itertools` guarda peças preguiçosas: `islice` corta, `chain` junta, `batched` agrupa em tuplas de tamanho fixo (3.12 ou mais novo) e `groupby` agrupa vizinhos de mesma chave.
- `groupby` só junta itens vizinhos. Com chaves espalhadas, a mesma chave vira vários grupos: ordene pela chave antes.
- Cada grupo do `groupby` divide o fluxo com o laço. Use o grupo, por exemplo com `list(grupo)`, antes de o laço avançar.
- No Rust do Lambdaria, `unique_ids` e a checagem de slots em `crates/content/src/check.rs` encadeiam `flat_map`, `filter_map` e `map` com a mesma preguiça.
- Veja a documentação do Python, "itertools", PEP 289 e PEP 380.
```

```notes
6 = "Esta linha é a causa do bug mais comum com `groupby`."
8 = "No Rust também, a cadeia só anda quando o laço puxa."
```

## encadeado.py

```python
linhas = ["ok 12", "erro 7", "ok 30", "ok 5", "erro 9"]
boas = (linha for linha in linhas if linha.startswith("ok"))
tamanhos = (int(linha.split()[1]) for linha in boas)
print(sum(tamanhos))


def percorrer(*grupos):
    for grupo in grupos:
        yield from grupo


print(list(percorrer([1, 2], [3], "ab")))
```

```output
47
[1, 2, 3, 'a', 'b']
```

```notes
2 = "Parênteses fazem uma expressão geradora. Nada foi lido ainda."
9 = "`yield from` entrega cada item do outro iterável."
```

## ferramentas.py

```python
from itertools import batched, chain, count, groupby, islice

print(list(islice(count(10, 5), 4)))
print(list(chain("ab", [1, 2])))
print(list(batched(range(7), 3)))
barcos = ["b-rubro", "a-azul", "b-verde", "a-ouro"]
print([(k, len(list(g))) for k, g in groupby(barcos, key=lambda b: b[0])])
print([(k, len(list(g))) for k, g in groupby(sorted(barcos), key=lambda b: b[0])])
```

```output
[10, 15, 20, 25]
['a', 'b', 1, 2]
[(0, 1, 2), (3, 4, 5), (6,)]
[('b', 1), ('a', 1), ('b', 1), ('a', 1)]
[('a', 2), ('b', 2)]
```

```notes
5 = "`batched` agrupa em tuplas de até 3. A última pode ser menor."
7 = "Sem ordenar, chaves iguais separadas viram grupos separados."
8 = "Ordenado antes, cada chave forma um bloco só."
```

## incidente_grupos.log

{{quiz:c3-incident-1}}

# Um iterador roda uma vez

- Um iterador não volta ao início: esgotado, só entrega vazio.
- `zip`, `map` e geradores se esgotam na primeira leitura, sem erro.
- Para ler duas vezes, guarde com `list` ou crie um iterador novo.

## ideia.md

```md
# Um iterador roda uma vez
- Um iterador não volta ao início. Depois de entregar tudo, está esgotado.
- `zip`, `map`, `filter`, `enumerate` e geradores são iteradores de uma passada só.
- Ler um esgotado não dá erro: o `for` não roda, `list` dá `[]` e `sum` dá 0. O bug é silencioso.
- Lista, tupla, dict, set e `range` são iteráveis que dão um iterador novo a cada `for`, então servem para várias passadas.
- Se precisa de duas passadas, guarde com `list(...)` ou devolva um gerador novo a cada uso.
- Uma função que lê um parâmetro duas vezes aceita uma lista, mas falha em silêncio com um gerador. Converta com `list` no começo ou leia uma vez só.
- No Rust do Lambdaria, `unique_ids`, em `crates/content/src/check.rs`, chama `.clone()` em `islands` antes de usá-lo duas vezes, porque um iterador consumido não pode ser usado de novo. No Python o segundo uso passa sem avisar.
- Veja a documentação do Python, "Functional Programming HOWTO".
```

```notes
4 = "O erro nunca aparece: só o resultado vazio."
7 = "O mesmo código passa no teste com lista e falha em produção com gerador."
8 = "O compilador do Rust recusa o segundo uso, e o Python deixa passar."
```

## uma_vez.py

```python
paradas = zip("abc", [1, 2, 3])
print(list(paradas))
print(list(paradas))
dobrados = map(abs, [-1, -2, -3])
print(sum(dobrados), sum(dobrados))
lampioes = (n * 2 for n in range(3))
print(sum(lampioes), sum(lampioes))
```

```output
[('a', 1), ('b', 2), ('c', 3)]
[]
6 0
6 0
```

```notes
3 = "A segunda leitura vem vazia: o `zip` já foi consumido."
5 = "O segundo `sum` dá 0, porque `map` também roda uma vez."
7 = "Igual para uma expressão geradora."
```

## fresco.py

```python
def pares(limite):
    return (n for n in range(limite) if n % 2 == 0)


print(sum(pares(7)), max(pares(7)))
guardados = list(pares(7))
print(sum(guardados), max(guardados), len(guardados))
```

```output
12 6
12 6 4
```

```notes
2 = "Devolva um gerador novo a cada chamada."
5 = "Cada chamada de `pares` cria um gerador novo, então as duas leem tudo."
```

## armadilha_duas_vezes.py

{{quiz:c4-trap-1}}

## incidente_segunda_passada.log

{{quiz:c4-incident-1}}

# Extra: send e os ancestrais das corrotinas

- `x = yield valor` entrega o valor e recebe o que vier de `send`.
- O primeiro `next` prepara o gerador antes do primeiro `send`.
- Geradores que recebem valores abriram caminho para o `async`/`await`.

## ideia.md

```md
# Extra: send e os ancestrais das corrotinas
- `yield` também é uma expressão: em `x = yield valor`, o gerador entrega `valor` e, ao retomar, `x` recebe o que veio de `gerador.send(...)`.
- O primeiro `next(gerador)` roda até o primeiro `yield`. Antes dele, `send` com algo diferente de `None` levanta `TypeError`.
- `gerador.close()` encerra o gerador.
- `return valor` termina o gerador, e o valor vai no atributo `value` do `StopIteration`. O `for` o ignora, e `yield from` o captura.
- Um `StopIteration` levantado dentro do corpo de um gerador vira `RuntimeError` (PEP 479). Trate o caso vazio, por exemplo com `next(it, None)`.
- Geradores que recebem valores foram as primeiras corrotinas do Python, e o `async`/`await` parte dessa ideia.
- Veja PEP 342, "Coroutines via Enhanced Generators", e PEP 380.
```

```notes
2 = "O valor que entra por `send` aparece no lugar do `yield`."
5 = "`return` num gerador não é um item: vai dentro do `StopIteration`."
6 = "Sem o padrão em `next`, o caso vazio vira `RuntimeError` aqui dentro."
```

## media.py

```python
def mediador():
    total = 0
    contagem = 0
    media = None
    while True:
        valor = yield media
        total += valor
        contagem += 1
        media = total / contagem


gerador = mediador()
print(next(gerador))
print(gerador.send(10))
print(gerador.send(20))
gerador.close()
```

```output
None
10.0
15.0
```

```notes
6 = "`yield` é uma expressão: o valor de `send` chega aqui."
13 = "O primeiro `next` roda até o primeiro `yield` e entrega `None`."
14 = "`send(10)` retoma com `valor = 10`, e o próximo `yield` devolve a média nova."
16 = "`close` encerra o gerador."
```

## primeiro_envio.py

```python
def saudador():
    nome = yield
    print("ola", nome)


gerador = saudador()
gerador.send("Ada")
```

```output
Traceback (most recent call last):
  File "primeiro_envio.py", line 7, in <module>
    gerador.send("Ada")
    ~~~~~~~~~~~~^^^^^^^
TypeError: can't send non-None value to a just-started generator
```

```notes
2 = "Este `yield` espera um valor."
7 = "Ainda não há `yield` esperando, então `send` com um valor falha."
```

## incidente_cabecalho.log

{{quiz:c5-incident-1}}
