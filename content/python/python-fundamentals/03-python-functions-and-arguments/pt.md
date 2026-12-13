+++
title = "Funções e argumentos"
npc = "Mestra Olívia Argumento"
hello = [
  "Sente-se. Uma função é uma promessa: entram estes valores, sai aquele valor.",
  "Hoje a gente aprende o que uma chamada pode deixar de fora, o que ela precisa nomear e o que uma função enxerga.",
]
after = "Muito bem. Construa a lista nova por dentro, dê nome aos argumentos parecidos e devolva resultados com return."

[techniques.none-default-build-inside]
name = "None como padrão, construir por dentro"
desc = "O valor padrão é criado uma só vez, quando o `def` roda. Use `None` como padrão e crie a lista ou o dict dentro da função, para que nenhuma chamada herde os dados de outra."

[techniques.keyword-only-for-clarity]
name = "Argumentos somente por nome para dar clareza"
desc = "Ponha um `*` sozinho antes dos parâmetros parecidos, como em `def mover(*, origem, destino)`. A chamada precisa nomeá-los, então um par trocado não passa batido."

[techniques.return-values-not-globals]
name = "Devolver valores, não globais"
desc = "Passe o que a função precisa como argumento e devolva o resultado com `return`. Uma função que altera nomes do módulo é difícil de testar e de seguir."
+++

# Funções, return e None

- `def` começa uma função, e `return` devolve um valor.
- Uma função sem `return` devolve `None`.
- A docstring é a primeira linha do corpo, entre aspas triplas.

## ideia.md

```md
# Funções, return e None
- `def nome(parametros):` começa uma função. O bloco indentado logo abaixo é o corpo.
- `return valor` devolve um valor e encerra a chamada na hora.
- Uma função que chega ao fim sem `return` devolve `None`, o único valor do seu tipo.
- `print` mostra texto na tela. `return` entrega um valor a quem chamou. Uma função que só imprime devolve `None`.
- Fazer conta com `None` falha com `TypeError`, muitas vezes longe do erro de verdade.
- Um texto entre aspas triplas na primeira linha do corpo é a docstring. Ela fica guardada em `__doc__`.
- Veja a documentação do Python, "More Control Flow Tools", e a PEP 257, Docstring Conventions.
```

```notes
2 = "O corpo é tudo o que está indentado sob a linha do `def`."
5 = "Imprimir não é devolver: quem chamou não recebe nada útil."
7 = "Docstrings são escritas para o próximo leitor, e as ferramentas também as leem."
```

## dano.py

```python
def dano(base, bonus):
    """Devolve o dano de um golpe."""
    return base + bonus


def anunciar(heroi):
    print(f"{heroi} entra na arena")


print(dano(7, 3))
resultado = anunciar("Ada")
print(resultado)
print(dano.__doc__)
```

```output
10
Ada entra na arena
None
Devolve o dano de um golpe.
```

```notes
2 = "A docstring: o primeiro comando do corpo é um texto simples."
3 = "`return` encerra a chamada e devolve a soma."
7 = "`anunciar` imprime, mas não devolve nada."
12 = "`resultado` guarda `None`, o que uma chamada sem `return` devolve."
```

## sem_retorno.py

```python
def curar(vida, pocao):
    vida + pocao


vida = curar(10, 5)
print(vida + 1)
```

```output
Traceback (most recent call last):
  File "sem_retorno.py", line 6, in <module>
    print(vida + 1)
          ~~~~~^~~
TypeError: unsupported operand type(s) for +: 'NoneType' and 'int'
```

```notes
2 = "A soma é calculada e jogada fora: não há `return`."
5 = "`curar` devolve `None`, e `vida` passa a guardá-lo."
6 = "A falha aparece aqui, uma linha depois do erro de verdade."
```

## incidente_sem_retorno.log

{{quiz:c1-incident-1}}

# Padrões são criados uma vez

- O valor padrão é criado uma só vez, quando o `def` roda.
- Um padrão mutável é compartilhado por toda chamada que o omite.
- A saída: `None` como padrão e construir o valor por dentro.

## ideia.md

```md
# Padrões são criados uma vez
- `def f(x, y=3):` torna `y` opcional: a chamada pode omiti-lo.
- O padrão é calculado uma só vez, quando a linha do `def` roda, e não a cada chamada.
- Toda chamada que omite o parâmetro recebe o mesmo objeto.
- Com um padrão mutável (lista, dict, conjunto), a mudança feita numa chamada continua lá na seguinte.
- A saída: `None` como padrão e criar o valor novo por dentro, sob `if bolsa is None:`.
- Teste `is None`, não `if not bolsa`: uma lista vazia passada de propósito seria trocada.
- Veja a documentação do Python, "More Control Flow Tools", sobre valores padrão de argumentos.
```

```notes
3 = "O valor foi criado antes de qualquer chamada."
6 = "Crie o valor no corpo, e cada chamada constrói o seu."
7 = "Uma lista vazia passada pelo chamador é falsa, então `not bolsa` a descartaria."
```

## padrao_unico.py

```python
def pegar(item, bolsa=[]):
    bolsa.append(item)
    return bolsa


primeira = pegar("espada")
segunda = pegar("escudo")
print(primeira)
print(segunda)
print(primeira is segunda)
print(pegar.__defaults__)
```

```output
['espada', 'escudo']
['espada', 'escudo']
True
(['espada', 'escudo'],)
```

```notes
1 = "O `[]` é criado uma vez, quando esta linha roda."
7 = "A segunda chamada omite `bolsa`, então reaproveita a mesma lista."
10 = "Os dois nomes apontam para uma só lista, que é também o padrão guardado."
```

## padrao_none.py

```python
def pegar(item, bolsa=None):
    if bolsa is None:
        bolsa = []
    bolsa.append(item)
    return bolsa


primeira = pegar("espada")
segunda = pegar("escudo")
minha = pegar("mapa", ["corda"])
print(primeira)
print(segunda)
print(minha)
print(pegar.__defaults__)
```

```output
['espada']
['escudo']
['corda', 'mapa']
(None,)
```

```notes
3 = "Uma lista nova é criada por dentro, a cada chamada que precisa de uma."
14 = "O padrão guardado é `None`: nada se acumula."
```

## armadilha_padrao.py

{{quiz:c2-trap-1}}

## incidente_carrinho.log

{{quiz:c2-incident-1}}

# *args, **kwargs e somente por nome

- `*args` e `**kwargs` recolhem argumentos extras.
- Um `*` sozinho torna o que vem depois somente por nome.
- Uma `/` torna o que vem antes somente por posição.

## ideia.md

```md
# *args, **kwargs e somente por nome
- `*dados` recolhe os argumentos posicionais extras numa tupla.
- `**marcas` recolhe os argumentos nomeados extras num dict.
- Um `*` sozinho nos parâmetros encerra os posicionais: o que vem depois só pode ser dado por nome.
- Uma `/` faz o contrário: o que vem antes dela só pode ser dado por posição.
- Parâmetros somente por nome deixam a chamada legível e impedem que dois valores do mesmo tipo sejam trocados.
- Numa chamada, `*itens` espalha uma sequência em argumentos posicionais, e `**opcoes` espalha um dict em nomeados.
- Veja a documentação do Python, "More Control Flow Tools", a PEP 3102 e a PEP 570.
```

```notes
4 = "Use para opções que o leitor deve ver pelo nome na chamada."
5 = "Somente posicional deixa o nome do parâmetro livre para mudar depois."
7 = "A estrela numa chamada e a estrela num `def` são movimentos opostos."
```

## estrelas.py

```python
def registrar_golpe(alvo, /, *dados, critico=False, **marcas):
    total = sum(dados)
    if critico:
        total *= 2
    print(alvo, total, marcas)


registrar_golpe("orc", 3, 4)
registrar_golpe("troll", 5, 6, critico=True, zona="cabeca", clima="chuva")
dados = [1, 2, 3]
extras = {"zona": "perna"}
registrar_golpe("diabrete", *dados, **extras)
```

```output
orc 7 {}
troll 22 {'zona': 'cabeca', 'clima': 'chuva'}
diabrete 6 {'zona': 'perna'}
```

```notes
1 = "`alvo` é somente posicional, `dados` é uma tupla, `critico` é somente por nome e `marcas` é um dict."
9 = "`critico=True` vai para o parâmetro somente por nome, e os outros nomes caem em `marcas`."
12 = "`*dados` espalha a lista, e `**extras` espalha o dict."
```

## so_nome.py

```python
def mover(*, origem, destino, quantidade):
    return f"moveu {quantidade} de {origem} para {destino}"


print(mover(origem=3, destino=8, quantidade=5))
print(mover(3, 8, 5))
```

```output
moveu 5 de 3 para 8
Traceback (most recent call last):
  File "so_nome.py", line 6, in <module>
    print(mover(3, 8, 5))
          ~~~~~^^^^^^^^^
TypeError: mover() takes 0 positional arguments but 3 were given
```

```notes
1 = "O `*` sozinho torna os três parâmetros somente por nome."
5 = "Com nomes, a chamada se lê como uma frase."
6 = "Valores posicionais são recusados, então uma troca não passa em silêncio."
```

## incidente_troca.log

{{quiz:c3-incident-1}}

# Escopo: local e global

- Um nome atribuído na função é local ao corpo inteiro.
- Um nome só lido é procurado fora.
- `global` deixa a função reatribuir um nome do módulo. Evite.

## ideia.md

```md
# Escopo: local e global
- Um nome atribuído dentro de uma função é local a ela, no corpo inteiro.
- Um nome apenas lido é procurado fora: primeiro no módulo, depois nos nomes embutidos.
- Ler um nome que é atribuído mais adiante no mesmo corpo dá `UnboundLocalError`.
- `global nome` faz a atribuição mudar o nome do módulo, em vez de criar um local.
- Prefira argumentos na entrada e `return` na saída. Função que mexe em globais é difícil de testar e de seguir.
- Closures e `nonlocal` ficam para uma ilha mais adiante.
- Veja a documentação do Python, "Execution model".
```

```notes
2 = "O Python decide isso ao compilar a função, e não quando a linha roda."
5 = "Sem essa linha, `ouro = 0` criaria um nome local novo."
6 = "Passe o valor e devolva o resultado, e nenhum `global` é preciso."
```

## escopos.py

```python
ouro = 10


def gastar(custo):
    sobra = ouro - custo
    return sobra


def zerar():
    global ouro
    ouro = 0


print(gastar(3))
print(ouro)
zerar()
print(ouro)
```

```output
7
10
0
```

```notes
5 = "`ouro` só é lido aqui, então é achado no módulo."
6 = "`sobra` é local: não existe fora de `gastar`."
10 = "O `global` é o que permite a `zerar` mudar o nome do módulo."
```

## sem_valor.py

```python
ouro = 10


def gastar(custo):
    ouro = ouro - custo
    return ouro


print(gastar(3))
```

```output
Traceback (most recent call last):
  File "sem_valor.py", line 9, in <module>
    print(gastar(3))
          ~~~~~~^^^
  File "sem_valor.py", line 5, in gastar
    ouro = ouro - custo
           ^^^^
UnboundLocalError: cannot access local variable 'ouro' where it is not associated with a value
```

```notes
5 = "A atribuição torna `ouro` local, então o lado direito lê um local ainda vazio."
```

## incidente_escopo.log

{{quiz:c4-incident-1}}

# Extra: funções são objetos

- Uma função é um valor: guarde, passe, devolva.
- `callable` diz se um valor pode ser chamado.
- `functools.partial` preenche alguns argumentos antecipadamente.

## ideia.md

```md
# Funções são objetos
- Uma função é um valor, como um número: ponha numa variável, numa lista ou num dict.
- `ataque` sem parênteses é a função. `ataque(10)` a chama.
- Um dict de funções pode trocar uma sequência de `if` e `elif` na hora de escolher uma ação.
- `callable(x)` diz se `x` pode ser chamado, e `f.__name__` é o nome de uma função.
- `functools.partial(f, a)` cria uma função nova com alguns argumentos já preenchidos.
- `from functools import partial` traz um nome de um módulo. Os módulos têm um mestre só deles.
- Veja a documentação do Python, "functools".
```

```notes
3 = "Sem parênteses, sem chamada: o nome só se refere à função."
6 = "A função nova guarda os valores preenchidos e espera o resto."
```

## primeira_classe.py

```python
def corte(poder):
    return poder * 2


def pancada(poder):
    return poder + 5


ataques = {"corte": corte, "pancada": pancada}
for nome in ataques:
    print(nome, ataques[nome](10))
print(corte.__name__)
print(callable(corte))
```

```output
corte 20
pancada 15
corte
True
```

```notes
9 = "O dict guarda as próprias funções, e não os resultados."
11 = "`ataques[nome]` é uma função, e `(10)` a chama."
```

## usa_parcial.py

```python
from functools import partial


def golpe(poder, alvo, bonus):
    return f"{alvo} sofre {poder + bonus}"


golpe_orc = partial(golpe, 10, "orc")
print(golpe_orc(2))
print(golpe_orc(bonus=5))
print(golpe_orc.args)
```

```output
orc sofre 12
orc sofre 15
(10, 'orc')
```

```notes
8 = "`poder` e `alvo` estão preenchidos. `bonus` continua aberto."
10 = "O parâmetro aberto pode ser dado por nome."
11 = "Os argumentos guardados ficam no objeto, numa tupla."
```
