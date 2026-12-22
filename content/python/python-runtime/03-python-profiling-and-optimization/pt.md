+++
title = "Medir antes de otimizar"
npc = "Cronometrista Olga Ampulheta"
hello = [
  "Todo mundo sabe onde o programa é lento. Quase todo mundo erra.",
  "Hoje você aprende a perguntar ao perfil, a ler a contagem de chamadas e a ganhar de verdade com a estrutura certa.",
]
after = "Meça, mude uma coisa, meça de novo. Se o número não mudou, desfaça."

[techniques.profile-before-optimizing]
name = "Perfil antes de otimizar"
desc = "Rode o perfil com uma carga realista e ataque o que domina as chamadas ou o tempo, não o que parece feio."

[techniques.sets-for-membership]
name = "`set` para pertencimento"
desc = "Para testar muitas vezes se algo está numa coleção, use `set` ou `dict` em vez de percorrer uma lista."

[techniques.join-instead-of-plus-equals]
name = "`join` no lugar de `+=`"
desc = "Para montar um texto longo, junte os pedaços numa lista e use `\"\".join` uma vez."
+++

# Primeiro, o perfil

- `cProfile` conta chamadas e mede o tempo de cada função.
- Ordenar por `ncalls` mostra o que roda muitas vezes.

## ideia.md

```md
# Primeiro, o perfil
- Antes de reescrever qualquer coisa, rode o perfil: `python3 -m cProfile -s ncalls programa.py`.
- As colunas são `ncalls` (chamadas), `tottime` (tempo na própria função), `cumtime` (tempo com o que ela chama) e o local da função.
- `-s ncalls` ordena por chamadas; `-s cumtime` mostra os ramos mais caros.
- Os tempos mudam a cada rodada e máquina; as contagens de chamadas são estáveis para a mesma entrada. Por isso as aulas zeram os tempos.
- Uma função chamada muito mais vezes do que você esperava costuma ser um laço dentro de outro.
- Meça com dados do tamanho real. Uma entrada minúscula esconde o problema.
- Veja a documentação do Python, "profile".
```

```notes
3 = "Os dois tempos."
5 = "O que repete."
```

## placar.py

```python
def normalizar(nome):
    return nome.strip().lower()


def mesmo(a, b):
    return normalizar(a) == normalizar(b)


def contar(vitorias, jogadores):
    return sum(
        1 for v in vitorias for j in jogadores if mesmo(v, j)
    )


vitorias = ["Ana ", "bia", "ANA"] * 20
print(contar(vitorias, ["ana", "bia", "caio", "duda"]))
```

```output
60
         1747 function calls in 0.000 seconds

   Ordered by: call count

   ncalls  tottime  percall  cumtime  percall filename:lineno(function)
      480    0.000    0.000    0.000    0.000 {method 'lower' of 'str' objects}
      480    0.000    0.000    0.000    0.000 {method 'strip' of 'str' objects}
      480    0.000    0.000    0.000    0.000 placar.py:1(normalizar)
      240    0.000    0.000    0.000    0.000 placar.py:5(mesmo)
       61    0.000    0.000    0.000    0.000 placar.py:10(<genexpr>)
        1    0.000    0.000    0.000    0.000 {built-in method builtins.exec}
        1    0.000    0.000    0.000    0.000 {built-in method builtins.print}
        1    0.000    0.000    0.000    0.000 {built-in method builtins.sum}
        1    0.000    0.000    0.000    0.000 {method 'disable' of '_lsprof.Profiler' objects}
        1    0.000    0.000    0.000    0.000 placar.py:9(contar)
        1    0.000    0.000    0.000    0.000 placar.py:1(<module>)
```

```notes
6 = "Normaliza os dois a cada par."
11 = "Laço dentro de laço."
```

## incidente_otimizacao_errada.log

{{quiz:c1-incident-1}}

# O pacote profiling e a amostragem

- Python 3.15 reúne os perfis no pacote `profiling` (PEP 799).
- A amostragem olha a pilha de tempos em tempos.

## ideia.md

```md
# O pacote profiling e a amostragem
- `profiling.tracing` registra cada chamada e é exato nas contagens, mas custa caro. `cProfile` continua sendo o mesmo perfilador.
- `profiling.sampling` é estatístico: de fora, olha a pilha do processo várias vezes por segundo e conta onde ele estava. Quase não atrasa o programa.
- `python3 -m profiling.sampling run script.py` roda e amostra; `attach PID` olha um processo que já roda. Pode pedir permissões de administrador.
- Em `nsamples`, o primeiro número é a função executando e o segundo, ela em qualquer ponto da pilha.
- A saída abaixo é de uma rodada, sem o cabeçalho e sem as linhas do `runpy`. Os números mudam a cada vez.
- Use amostragem em produção e rastreio quando precisar de contagens.
- Veja a documentação do Python, "profiling", e a PEP 799.
```

```notes
3 = "Olha de fora."
6 = "Um retrato, não um valor fixo."
```

## girar.py

```python
def quadrado(n):
    return n * n


def somar(quantos):
    total = 0
    for i in range(quantos):
        total += quadrado(i)
    return total


print(somar(30_000_000))
```

```notes
8 = "A linha mais quente da amostra."
```

## amostragem.txt

```text
Profile Stats:
       nsamples   sample%  tottime (ms)    cumul%   cumtime (s)  filename:lineno(function)
       824/1039      72.1       824.000      90.9         1.039  girar.py:8(somar)
        185/185      16.2       185.000      16.2         0.185  girar.py:2(quadrado)
        102/104       8.9       102.000       9.1         0.104  girar.py:7(somar)
          32/32       2.8        32.000       2.8         0.032  girar.py:1(quadrado)
```

## contar_chamadas.py

```python
import cProfile
import profiling.tracing
import pstats


def quadrado(n):
    return n * n


def somar(quantos):
    return sum(quadrado(i) for i in range(quantos))


perfil = profiling.tracing.Profile()
perfil.runcall(somar, 50)
for (_, _, nome), dados in pstats.Stats(perfil).stats.items():
    if nome in ("quadrado", "somar"):
        print(nome, dados[1])
print(cProfile.Profile is profiling.tracing.Profile)
```

```output
somar 1
quadrado 50
True
```

```notes
15 = "Perfila só esta chamada."
19 = "Mesma classe."
```

# Ganhos de complexidade

- `in` numa lista percorre; num `set`, calcula o hash.
- Um `join` copia cada pedaço uma vez.

## ideia.md

```md
# Ganhos de complexidade
- `x in lista` compara item por item até achar: no pior caso, `n` comparações. Dentro de um laço, isso vira quadrático.
- Um `set` calcula o hash de `x` e olha quase direto o lugar: custo médio constante. Os itens precisam ter hash.
- Criar o `set` custa uma passada. Para uma única busca, não compensa.
- Texto é imutável. Cada `+=` pode criar um texto novo, copiando o que já havia. O CPython às vezes aproveita o espaço, mas não conte com isso.
- `"".join(pedacos)` calcula o tamanho total e copia cada pedaço uma vez.
- Trocar a estrutura de dados vale mais que afinar o laço.
- Veja a documentação do Python, "Time complexity" e "str.join".
```

```notes
2 = "Percorre a lista."
3 = "Vai quase direto."
```

## comparacoes.py

```python
class Selo:
    comparacoes = 0

    def __init__(self, n):
        self.n = n

    def __hash__(self):
        return self.n

    def __eq__(self, other):
        Selo.comparacoes += 1
        return self.n == other.n


lista = [Selo(i) for i in range(1000)]
conjunto = set(lista)
alvos = [Selo(i) for i in range(990, 1000)]

for colecao in (lista, conjunto):
    Selo.comparacoes = 0
    achados = sum(a in colecao for a in alvos)
    print(type(colecao).__name__, achados, Selo.comparacoes)
```

```output
list 10 9955
set 10 10
```

```notes
11 = "Conta cada comparação."
16 = "Uma passada para montar."
21 = "A lista percorre tudo até achar."
```

## montar_texto.py

```python
partes = ["ouro;"] * 1000

texto, copiados = "", 0
for p in partes:
    copiados += len(texto)
    texto += p

unido = "".join(partes)
print(texto == unido)
print("pior caso com +=:", copiados + len(texto))
print("com join:", len(unido))
```

```output
True
pior caso com +=: 2502500
com join: 5000
```

```notes
5 = "Modelo do pior caso: copiar tudo."
8 = "Uma única alocação final."
```

## armadilha_estoque_lento.py

{{quiz:c3-trap-1}}

## incidente_endpoint_quadratico.log

{{quiz:c3-incident-1}}

# timeit e cache

- `timeit` repete o trecho e evita medir uma vez só.
- `functools.cache` troca tempo por memória.

## ideia.md

```md
# timeit e cache
- `timeit.timeit(funcao, number=N)` chama a função `N` vezes e devolve o tempo total. `repeat` faz várias rodadas; fique com a menor, a menos perturbada.
- Passe a função, sem parênteses. Com parênteses, ela roda antes e o resultado é que vai para o `timeit`.
- Se o que chega não é função nem texto, o `timeit` levanta `ValueError`.
- Uma rodada só, com o processo frio, mede importação e aquecimento junto.
- As aulas não imprimem tempos: eles não se repetem. Imprimem contagens.
- `functools.cache` guarda o resultado de cada argumento. Os argumentos precisam ter hash, e a memória cresce sem limite; `lru_cache(maxsize=...)` limita.
- Só cacheie funções puras: a resposta depende só dos argumentos.
- Veja a documentação do Python, "timeit" e "functools".
```

```notes
3 = "A função, não o resultado."
7 = "Memória sem limite."
```

## repetir.py

```python
import timeit

chamadas = 0


def passo():
    global chamadas
    chamadas += 1


tempos = timeit.repeat(passo, number=100, repeat=5)
print(len(tempos), chamadas)
```

```output
5 500
```

```notes
11 = "Passa a função, sem chamar."
```

## guardar_resultado.py

```python
from functools import cache


@cache
def caminhos(n):
    if n < 2:
        return 1
    return caminhos(n - 1) + caminhos(n - 2)


print(caminhos(30))
info = caminhos.cache_info()
print(info.misses, info.hits)
```

```output
1346269
31 28
```

```notes
4 = "Guarda cada argumento."
13 = "31 cálculos em vez de mais de um milhão de chamadas."
```

## armadilha_cache.py

{{quiz:c4-trap-1}}

## incidente_benchmark_frio.log

{{quiz:c4-incident-1}}

# Mais fundo: extensões nativas

- Trechos quentes podem ir para C ou Rust.
- Antes, esgote algoritmo e bibliotecas prontas.

## ideia.md

```md
# Mais fundo: extensões nativas
- Um módulo de extensão é código compilado, em C ou C++, importado como um módulo comum. Muitas partes da biblioteca padrão são assim.
- Em Rust, o PyO3 liga funções Rust ao Python, e o `maturin` gera o wheel. Cada plataforma e versão precisa do seu.
- A passagem entre Python e nativo custa. Compensa quando cada chamada faz muito trabalho, não num laço de chamadas minúsculas.
- O preço é a manutenção: compilação, testes em cada plataforma e erros que derrubam o processo.
- No Linux, o `perf` pode mostrar as funções Python na pilha nativa, com `python3 -X perf`.
- Ordem sensata: perfil, algoritmo, biblioteca pronta, e só então código nativo.
- Veja a documentação do Python, "Python support for the perf map compatible profilers".
```

```notes
3 = "Um wheel por alvo."
```

## modulos_nativos.py

```python
import math
import sys

print("math" in sys.builtin_module_names)
print(type(math.sqrt).__name__)
print(type(len).__name__)
```

```output
True
builtin_function_or_method
builtin_function_or_method
```

```notes
4 = "Compilado dentro do interpretador."
```
