+++
title = "Dados com NumPy"
npc = "Calculista Dario Matriz"
hello = [
  "Somar um milhão de números num laço em Python é carregar tijolo um a um.",
  "O NumPy leva o carrinho cheio. Só confira o `dtype` antes de encher.",
]
after = "Uma operação sobre o array inteiro, o tipo certo, e desconfie de toda fatia que você escreve."

[techniques.vectorize-instead-of-looping]
name = "Vetorize em vez de fazer laço"
desc = "Aplique a operação ao array inteiro; o laço roda em C, não no interpretador."

[techniques.watch-the-dtype]
name = "Vigie o `dtype`"
desc = "Inteiros de tamanho fixo dão a volta sem erro e `float` arredonda. Confira o tipo antes de somar."

[techniques.slices-are-views]
name = "Fatia é visão"
desc = "Uma fatia de array usa a mesma memória. Escrever nela muda o original; use `.copy()` para separar."
+++

# Arrays, tipo e forma

- Um `ndarray` guarda itens de um só tipo, o `dtype`.
- `shape` diz o tamanho de cada eixo.

## ideia.md

```md
# Arrays, tipo e forma
- O NumPy é uma biblioteca de arrays. Instale com `pip install numpy` ou `uv add numpy` e importe como `np`.
- Uma lista guarda referências para objetos quaisquer. Um `ndarray` guarda os valores lado a lado, todos do mesmo `dtype`, como `int64` ou `float64`.
- `shape` é uma tupla com o tamanho de cada eixo. Numa matriz, `(linhas, colunas)`. `ndim` é o número de eixos e `size`, o de itens.
- Se os valores misturam inteiros e decimais, o NumPy escolhe um tipo que comporta todos.
- O acesso usa uma vírgula entre os eixos: `notas[1, 2]`. Um índice só devolve a linha. Fora da forma, `IndexError`.
- Veja a documentação do NumPy, "NumPy: the absolute basics for beginners" e "Data types".
```

```notes
3 = "Um só tipo."
4 = "Uma tupla por eixo."
```

## forma.py

```python
import numpy as np

notas = np.array([[7, 8, 9], [5, 6, 10]])
print(notas.shape, notas.ndim, notas.size)
print(notas.dtype, notas.nbytes)
print(notas[1, 2], notas[0])

precos = np.array([1.5, 2])
print(precos, precos.dtype)
```

```output
(2, 3) 2 6
int64 48
10 [7 8 9]
[1.5 2. ] float64
```

```notes
4 = "Seis itens em duas linhas."
5 = "8 bytes por item."
8 = "O 2 vira `2.`."
```

# Operações vetorizadas

- A operação vale para o array inteiro, sem laço em Python.
- Broadcasting combina formas compatíveis.

## ideia.md

```md
# Operações vetorizadas
- `precos * 1.5` multiplica cada item. O laço existe, mas roda dentro do NumPy, em C, sem voltar ao interpretador a cada item.
- Isso é vetorizar. Chamar uma função Python para cada elemento faz o contrário: paga o interpretador a cada volta.
- `sum`, `mean` e `max` também são vetorizadas. `axis=0` percorre as linhas e devolve um valor por coluna; `axis=1`, um por linha.
- Broadcasting: as formas são comparadas do último eixo para o primeiro. Os tamanhos precisam ser iguais, ou um deles ser 1 ou ausente. Senão, `ValueError`.
- `a *= 2` escreve no mesmo array. `a = a * 2` cria outro, e o antigo só some quando ninguém mais o usa: por um instante há dois.
- Veja a documentação do NumPy, "Broadcasting".
```

```notes
5 = "Formas do fim para o começo."
6 = "Duas cópias vivas."
```

## vetor.py

```python
import numpy as np

precos = np.array([10.0, 20.0, 30.0])
print(precos * 1.5)

tabela = np.array([[1, 2, 3], [4, 5, 6]])
print(tabela + np.array([10, 20, 30]))
print(tabela.sum(axis=0), tabela.sum(axis=1))
```

```output
[15. 30. 45.]
[[11 22 33]
 [14 25 36]]
[5 7 9] [ 6 15]
```

```notes
4 = "Três multiplicações, uma linha."
7 = "O vetor vale para cada linha."
```

## chamadas.py

```python
import numpy as np

chamadas = 0


def dobro(x):
    global chamadas
    chamadas += 1
    return x * 2


valores = np.arange(1000)
lento = [dobro(v) for v in valores]
print(chamadas)

chamadas = 0
rapido = dobro(valores)
print(chamadas, rapido[:3])
```

```output
1000
1 [0 2 4]
```

```notes
13 = "Mil chamadas em Python."
17 = "Uma chamada para o array todo."
```

## incidente_memoria_dobrada.log

{{quiz:c2-incident-1}}

# Tipos de tamanho fixo

- Um `int32` dá a volta sem avisar.
- `float` arredonda; compare com tolerância.

## ideia.md

```md
# Tipos de tamanho fixo
- O `int` do Python cresce o quanto precisar. Os inteiros do NumPy têm tamanho fixo: um `int8` vai só até 127 e um `int32`, até 2147483647.
- Passando disso, a conta entre arrays dá a volta para o negativo, sem exceção.
- A soma de um array `int32` usa um acumulador maior por padrão. Se você pede `dtype=np.int32`, ela também dá a volta.
- `float64` e `float32` arredondam. `float32` tem cerca de 7 dígitos: acima de 16 milhões, somar 1 pode não mudar nada.
- Compare decimais com `np.isclose`. Para dinheiro, use inteiros em centavos num tipo largo, como `int64`.
- Veja a documentação do NumPy, "Data types".
```

```notes
3 = "Sem erro."
5 = "Poucos dígitos."
```

## estouro.py

```python
import numpy as np

centavos = np.array([2_000_000_000, 2_000_000_000], dtype=np.int32)
print(centavos + centavos)
print(centavos.sum())
print(centavos.sum(dtype=np.int32))
print(2_000_000_000 + 2_000_000_000)
```

```output
[-294967296 -294967296]
4000000000
-294967296
4000000000
```

```notes
4 = "Deu a volta."
5 = "Acumulador maior."
7 = "O `int` do Python não estoura."
```

## decimais.py

```python
import numpy as np

partes = np.array([0.1, 0.2, 0.3])
print(partes.sum(), partes.sum() == 0.6)
print(np.isclose(partes.sum(), 0.6))

grande = np.float32(16_777_216)
print(grande + np.float32(1) == grande)
```

```output
0.6000000000000001 False
True
True
```

```notes
4 = "Quase 0.6."
8 = "O 1 se perde."
```

## armadilha_total.py

{{quiz:c3-trap-1}}

## incidente_total_negativo.log

{{quiz:c3-incident-1}}

# Visões e cópias

- Fatia básica compartilha a memória.
- Índice por lista ou máscara faz cópia.

## ideia.md

```md
# Visões e cópias
- Numa lista, `itens[:2]` cria outra lista. Num array, a fatia é uma visão: os mesmos dados, vistos por outro ângulo.
- Escrever na visão muda o original. Isso poupa memória e é rápido, mas surpreende.
- Indexar com uma lista de posições, `a[[0, 1]]`, ou com uma máscara, `a[a > 25]`, devolve uma cópia. Já `.view()` e, quando dá, `.ravel()` devolvem visões.
- `np.shares_memory(a, b)` responde se dois arrays usam a mesma memória. `.copy()` separa de vez.
- Uma função que recebe um array e escreve numa fatia altera o dado de quem a chamou.
- Veja a documentação do NumPy, "Copies and views".
```

```notes
3 = "Fatia não copia."
4 = "Estes copiam."
```

## visoes.py

```python
import numpy as np

estoque = np.array([10, 20, 30, 40])
inicio = estoque[:2]
inicio[0] = 99
print(estoque, np.shares_memory(estoque, inicio))

escolhidos = estoque[[0, 1]]
escolhidos[0] = 0
print(estoque[0])

altos = estoque[estoque > 25]
print(np.shares_memory(estoque, altos))
```

```output
[99 20 30 40] True
99
False
```

```notes
5 = "Muda o original."
8 = "Cópia: o original fica."
```

## no_lugar.py

```python
import numpy as np

a = np.ones(3)
antes = a
a *= 2
print(antes is a, antes)

a = a * 2
print(antes is a, antes, a)
```

```output
True [2. 2. 2.]
False [2. 2. 2.] [4. 4. 4.]
```

```notes
5 = "Mesmo array."
8 = "Array novo."
```

## armadilha_centrar.py

{{quiz:c4-trap-1}}

## incidente_relatorio_mudado.log

{{quiz:c4-incident-1}}

# Mais fundo: tabelas e memória contígua

- pandas, Polars e Arrow tratam tabelas de colunas.
- Memória contígua e laços em C explicam a velocidade.

## ideia.md

```md
# Mais fundo: tabelas e memória contígua
- Um array guarda os bytes em sequência. Os `strides` dizem quantos bytes pular para andar um passo em cada eixo.
- `a.T`, a transposta, só troca os passos: não move dados.
- Dados juntos aproveitam o cache do processador, e o laço em C não cria um objeto Python por item.
- pandas trabalha com tabelas de colunas nomeadas; Polars faz o mesmo com um motor próprio em Rust; Arrow define um formato de colunas que várias ferramentas compartilham.
- A ideia comum: descreva a operação sobre a coluna inteira e deixe o código nativo percorrê-la.
- Veja a documentação do NumPy, "What is NumPy?".
```

```notes
2 = "Bytes por passo."
3 = "Só troca os passos."
```

## passos.py

```python
import numpy as np

a = np.arange(6, dtype=np.int64).reshape(2, 3)
print(a.strides, a.T.strides)
print(np.shares_memory(a, a.T))
```

```output
(24, 8) (8, 24)
True
```

```notes
4 = "Mesmos números, ordem trocada."
```
