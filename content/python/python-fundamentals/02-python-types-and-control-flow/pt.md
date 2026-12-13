+++
title = "Números, strings e controle de fluxo"
npc = "Mestra Dalva Arredonda"
hello = [
  "Entre. Em Python você escreve um número tão grande quanto quiser, e ele não avisa quando as suas contas saem erradas em silêncio.",
  "Vamos olhar os números, as strings e as voltas que um programa dá, e as armadilhas que moram em cada uma.",
]
after = "Muito bem. Um programa é tão honesto quanto os seus números, então escolha o tipo certo para cada um."

[techniques.decimal-for-money]
name = "`Decimal` para dinheiro, nunca `float`"
desc = "Um `float` não guarda a maioria das frações decimais com exatidão, e as somas escorregam um centavo. Crie o `Decimal` a partir de uma string e guarde o dinheiro nele."

[techniques.is-none-for-missing]
name = "`is None` para \"ausente\", não truthiness"
desc = "`if not x` vale para `0`, `\"\"` e `[]` além de `None`. Teste a ausência com `is None` e deixe passar o zero de verdade."

[techniques.floor-division-and-modulo]
name = "`//` e `%` arredondam para baixo"
desc = "`//` arredonda para baixo, em direção a menos infinito, e `%` acompanha, então `-7 // 2` é -4 e `-1 % 10` é 9. Confira um índice negativo antes de usá-lo."

[techniques.match-for-data-shape]
name = "`match` para o formato dos dados"
desc = "`match` testa o formato de um valor, como uma lista de dois itens ou um `int`, e liga nomes no mesmo passo. Termine com `case _` para o resto."
+++

# Números

- Um `int` nunca estoura: ele cresce até onde a memória deixar.
- `/` sempre dá um `float`, e um `float` é uma fração binária, então `0.1 + 0.2` não é `0.3`.

## ideia.md

```md
# Números
- Um `int` não tem tamanho fixo. `2 ** 100` é exato e nada dá a volta: o número só ocupa mais memória.
- `/` sempre dá um `float`, até em `6 / 3`, que é `2.0`. `//` divide e dá um número inteiro.
- Um `float` é um número IEEE 754 de 64 bits, uma fração binária. `0.1` é guardado como a mais próxima, um fio acima de um décimo.
- Então `0.1 + 0.2 == 0.3` é `False`. Compare com `math.isclose`, nunca com `==`.
- `round(x)` manda o empate para o vizinho par: `round(0.5)` é 0 e `round(2.5)` é 2.
- `round(2.675, 2)` é 2.67, não 2.68, porque o valor guardado fica um fio abaixo de 2.675.
- Veja a documentação do Python, "Floating-Point Arithmetic: Issues and Limitations".
```

```notes
2 = "Sem estouro: o Python faz o número crescer."
5 = "O erro está no valor guardado, não na soma."
```

## inteiros_grandes.py

```python
grande = 2 ** 100
print(grande)
print(grande + 1 - grande)
print(type(grande).__name__)
print(7 / 2)
print(type(7 / 2).__name__)
print(7 // 2)
```

```output
1267650600228229401496703205376
1
int
3.5
float
3
```

```notes
1 = "Cem bits de largura, sem largura fixa e sem volta."
2 = "Somar um e tirar de volta devolve exatamente 1."
5 = "`/` é a divisão verdadeira: um `float`, mesmo quando a conta fecha."
7 = "`//` dá o número inteiro."
```

## limites_float.py

```python
import math

print(0.1 + 0.2)
print(0.1 + 0.2 == 0.3)
print(f"{0.1:.20f}")
print(math.isclose(0.1 + 0.2, 0.3))
print(round(0.5), round(1.5), round(2.5))
print(round(2.675, 2))
```

```output
0.30000000000000004
False
0.10000000000000000555
True
0 2 2
2.67
```

```notes
3 = "A soma fica um fio acima de 0.3."
5 = "Vinte dígitos mostram o que está guardado de verdade para 0.1."
6 = "`isclose` aceita uma diferença minúscula."
8 = "O 2.675 guardado está logo abaixo do empate, então arredonda para baixo."
```

## incidente-soma.log

{{quiz:c1-incident-1}}

# Divisão pelo piso e valores exatos

- `//` arredonda para baixo e `%` é o resto, então um negativo vai para o piso.
- `Decimal` criado de uma string guarda dinheiro com exatidão.

## ideia.md

```md
# Divisão pelo piso e valores exatos
- `//` arredonda para baixo, em direção a menos infinito, e `%` é o resto, então `a == (a // b) * b + a % b` sempre vale.
- `-7 // 2` é -4, não -3, e `-7 % 2` é 1. Com divisor negativo, `%` toma o sinal dele.
- `divmod(a, b)` dá os dois de uma vez. Para `-1 // 10` e `-1 % 10` saem -1 e 9: um índice abaixo de zero vira uma página que não existe.
- O hábito de linguagens que truncam em direção a zero engana aqui. Em Python, vale o piso.
- Dinheiro nunca é `float`. Crie um `Decimal` de uma string: `Decimal("0.10")`. `Decimal(0.1)` copia o erro do float.
- `Decimal` soma com exatidão, e `quantize(Decimal("0.01"))` arredonda para centavos.
- `Fraction(1, 3)` é uma razão exata, sem casas decimais.
- Veja a documentação do Python, "decimal" e "fractions".
```

```notes
3 = "Piso, não truncamento: -4 e resto 1."
4 = "É aqui que um índice negativo dá errado."
6 = "A string guarda os dígitos exatos. Um `float` já vinha arredondado."
7 = "As somas ficam exatas. `quantize` escolhe o número de casas."
```

## divisao_piso.py

```python
print(7 // 2, 7 % 2)
print(-7 // 2, -7 % 2)
print(7 // -2, 7 % -2)
print(divmod(-7, 2))
tamanho_pagina = 10
print(-1 // tamanho_pagina, -1 % tamanho_pagina)
```

```output
3 1
-4 1
-4 -1
(-4, 1)
-1 9
```

```notes
2 = "Vai para o piso -4 e sobra 1."
3 = "Divisor negativo dá resto negativo."
4 = "Quociente e resto numa só chamada."
6 = "Abaixo de zero: página -1, posição 9."
```

## dinheiro.py

```python
from decimal import Decimal
from fractions import Fraction

total = 0.0
exato = Decimal("0")
for _ in range(10):
    total += 0.1
    exato += Decimal("0.10")
print(total)
print(exato)
print(Decimal(0.1))
print(Decimal("2.675").quantize(Decimal("0.01")))
print(Fraction(1, 3) + Fraction(1, 6))
```

```output
0.9999999999999999
1.00
0.1000000000000000055511151231257827021181583404541015625
2.68
1/2
```

```notes
4 = "Um total em `float`."
5 = "Um total em `Decimal`, criado de uma string."
9 = "Dez vezes 0.1 não dá 1.0 em `float`."
10 = "O `Decimal` é exatamente 1.00."
11 = "Um `float` copiado para um `Decimal` leva o erro inteiro."
```

## incidente-pagina.log

{{quiz:c2-incident-1}}

## armadilha-decimal.py

{{quiz:c2-trap-1}}

# str, bool e None

- Uma `str` tem índice a partir de 0, aceita fatias e não muda.
- Todo valor é verdadeiro ou falso num `if`.
- `None` quer dizer "nada aqui", e `is None` pergunta por ele.

## ideia.md

```md
# str, bool e None
- Uma `str` tem índice a partir de 0. `palavra[-1]` é o último caractere e `palavra[2:5]` uma fatia: do 2 até o 5, sem incluí-lo.
- Uma `str` é imutável. `palavra[0] = "l"` levanta um `TypeError`, e `upper()` devolve uma string nova.
- `bool` tem `True` e `False`. Todo valor tem um valor de verdade: `0`, `0.0`, `""`, `[]` e `None` são falsos, a maioria dos outros é verdadeira, e `"0"` é verdadeiro.
- `None` é o valor de "nada aqui". Só existe um, então pergunte com `is None`.
- `if not estoque:` vale para `0` e para `None` do mesmo jeito, então não separa "zero" de "ausente".
- Use `is None` quando a ausência é a pergunta, e a truthiness simples só quando todo valor vazio significa o mesmo.
- `==` pode ser redefinido por uma classe. `is` pergunta se é o mesmo objeto, e para `None` é isso que você quer.
- Veja a documentação do Python, "Built-in Types".
```

```notes
3 = "Uma string é um valor que você não edita no lugar."
6 = "O teste que mistura zero com ausente."
7 = "Diga o que você quer: ausente, ou apenas vazio."
```

```panel
kind = "table"
title = "Valores de verdade"
header = ["Valor", "Num `if`"]
rows = [
  ["`0`, `0.0`", "falso"],
  ["`\"\"`, `[]`", "falso"],
  ["`None`", "falso"],
  ["`\"0\"`, `[0]`", "verdadeiro"],
]
```

## texto_basico.py

```python
palavra = "Lambdaria"
print(palavra[0], palavra[-1], palavra[2:5])
print(palavra.upper(), palavra)
try:
    palavra[0] = "l"
except TypeError as erro:
    print(erro)
print(bool(0), bool(""), bool([]), bool("0"), bool(None))
```

```output
L a mbd
LAMBDARIA Lambdaria
'str' object does not support item assignment
False False False True False
```

```notes
2 = "Índice 0, índice -1 e a fatia de 2 a 4."
3 = "`upper()` faz uma string nova. A original continua."
5 = "Trocar um caractere no lugar é recusado."
8 = "Só `\"0\"` é verdadeiro: é texto, não um zero."
```

## ausente.py

```python
def descrever(estoque):
    if not estoque:
        return "desconhecido"
    return f"{estoque} em estoque"


def descrever_exato(estoque):
    if estoque is None:
        return "desconhecido"
    return f"{estoque} em estoque"


print(descrever(0))
print(descrever_exato(0))
print(descrever_exato(None))
print(None == 0, None is None)
```

```output
desconhecido
0 em estoque
desconhecido
False True
```

```notes
2 = "Vale para `0` também."
8 = "Só `None` entra neste ramo."
13 = "Um estoque zero é dado como desconhecido."
14 = "Exato: zero continua zero."
16 = "`None` não é `0`, e `is` encontra o único `None`."
```

## incidente-desconto.log

{{quiz:c3-incident-1}}

## armadilha-quantidade.py

{{quiz:c3-trap-1}}

# Controle de fluxo e match

- `if` e `elif` escolhem um ramo, `for` e `while` repetem.
- O `else` de um laço roda quando não houve `break`.
- `match` testa o formato de um valor.

## ideia.md

```md
# Controle de fluxo e match
- `if`, `elif` e `else` escolhem um ramo. Um bloco são as linhas indentadas depois dos dois pontos.
- `for n in range(3)` percorre 0, 1 e 2: o fim fica de fora. `while` repete enquanto a condição valer.
- `break` sai do laço. O `else` de um laço só roda quando ele terminou sem um `break`.
- `match` compara um valor com padrões, de cima para baixo, e roda o primeiro que serve.
- Um padrão literal casa com um valor igual. Um padrão de sequência como `["ir", direcao]` casa com uma lista de dois itens e liga o segundo.
- `*itens` junta o resto, `int(codigo)` confere o tipo e liga o valor, e `_` casa com qualquer coisa.
- Uma `str` nunca é tomada por um padrão de sequência, então `"ir"` não casa com `["i", "r"]`.
- Veja a documentação do Python, "More Control Flow Tools", e a PEP 636, o tutorial de pattern matching.
```

```notes
3 = "`range` para antes do fim."
4 = "O `else` pertence ao laço, não a um `if`."
5 = "A ordem dos casos é a ordem dos testes."
7 = "Um padrão de classe: confere o tipo e liga num passo só."
```

## fluxo.py

```python
def nota(pontos):
    if pontos >= 90:
        return "ouro"
    elif pontos >= 50:
        return "prata"
    return "bronze"


for passo in range(3):
    print(passo, end=" ")
print()
tentativas = 0
while tentativas < 10:
    tentativas += 1
    if tentativas * tentativas > 20:
        break
print("parou em", tentativas)
for numero in [4, 6, 8]:
    if numero % 2:
        print("achou impar")
        break
else:
    print("todos pares")
print(nota(95), nota(50), nota(10))
```

```output
0 1 2 
parou em 5
todos pares
ouro prata bronze
```

```notes
4 = "O `elif` só é testado se o primeiro teste falhou."
9 = "0, 1, 2: três passos."
13 = "Um `while` com condição de parada."
16 = "Sai do laço na hora."
22 = "Não houve `break`, então o `else` roda."
```

## formas.py

```python
def ler(comando):
    match comando:
        case "sair":
            return "tchau"
        case ["ir", direcao]:
            return f"andar {direcao}"
        case ["pegar", *itens]:
            return f"pegar {len(itens)}"
        case int(codigo):
            return f"codigo {codigo}"
        case _:
            return "desconhecido"


for item in ["sair", ["ir", "norte"], ["pegar", "chave", "mapa"], 7, 3.5]:
    print(ler(item))
```

```output
tchau
andar norte
pegar 2
codigo 7
desconhecido
```

```notes
5 = "Dois itens, o primeiro igual a \"ir\"."
7 = "`*itens` pega qualquer quantidade de itens depois do primeiro."
9 = "Casa com um `int` e o liga a `codigo`."
11 = "`_` é o caso para todo o resto."
```

## incidente-pagina-final.log

{{quiz:c4-incident-1}}

# Extra: o que custa um int sem limite

- Um `int` maior ocupa mais memória e leva mais tempo.
- `str()` de um `int` enorme tem um limite de dígitos.
- O limite protege um serviço de um número hostil.

## ideia.md

```md
# O que custa um int sem limite
- Um `int` é guardado em pedaços, então um número maior ocupa mais memória. Num build de 64 bits, `sys.getsizeof` diz 28 bytes para `1` e 160 para `2 ** 1000`.
- A conta com números enormes também é mais lenta: multiplicar dois números de n dígitos leva mais de n passos.
- Sem estouro não é sem limite: o crescimento pode comer memória ou tempo com uma entrada que ninguém conferiu.
- Transformar um `int` em texto, ou texto em `int`, tem um teto. Acima de 4300 dígitos, `str()` e `int()` levantam um `ValueError`.
- O teto protege um serviço de um pedido com um número de um milhão de dígitos. `sys.get_int_max_str_digits()` o lê.
- `sys.set_int_max_str_digits` o aumenta, o que só é seguro para números em que você confia.
- Veja a documentação do Python, "Built-in Types", sobre o limite de tamanho na conversão de inteiros e strings.
```

```notes
2 = "O custo cresce com o tamanho do número."
5 = "O limite é no texto, não no `int`."
7 = "Aumente só para entrada confiável."
```

## custo_int.py

```python
import sys

print(sys.getsizeof(1))
print(sys.getsizeof(2 ** 100))
print(sys.getsizeof(2 ** 1000))
total = 1
for fator in range(1, 26):
    total *= fator
print(total)
```

```output
28
40
160
15511210043330985984000000
```

```notes
3 = "Um `int` pequeno: 28 bytes."
5 = "Mil bits: 160 bytes."
8 = "O produto de 1 a 25 passa de 64 bits e continua exato."
```

## limite_int.py

```python
import sys

grande = 10 ** 5000
print(sys.get_int_max_str_digits())
try:
    print(len(str(grande)))
except ValueError as erro:
    print(erro)
print(grande.bit_length())
```

```output
4300
Exceeds the limit (4300 digits) for integer string conversion; use sys.set_int_max_str_digits() to increase the limit
16610
```

```notes
4 = "O teto padrão."
6 = "5000 dígitos passam do teto."
8 = "O erro diz o que mudar."
9 = "O `int` em si está bem: 16610 bits."
```
