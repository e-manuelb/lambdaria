+++
title = "Testes unitários com pytest"
npc = "Mestre Tobias Farol"
hello = [
  "Luz vermelha, algo quebrou. Luz verde, talvez nada tenha sido testado. Eu ensino a distinguir as duas.",
  "Você vai escrever testes com um `assert` comum, ler o relatório até o fim, esperar exceções do jeito certo e parar de comparar floats com `==`.",
]
after = "Boa leitura. Um comportamento por teste, um nome que diz o que se espera, e quando ficar vermelho, leia a diferença antes de mexer no código."

[techniques.plain-assert-read-the-diff]
name = "Assert simples, depois leia a diferença"
desc = "Escreva `assert a == b` sem mensagem nem método especial. O pytest reescreve a linha e mostra os dois valores e onde diferem; leia isso antes de abrir o depurador."

[techniques.raises-with-match]
name = "pytest.raises com match"
desc = "Espere a exceção com `with pytest.raises(Tipo, match=...)`, com uma única chamada dentro do bloco, para que o teste não passe por um erro que você não esperava."

[techniques.approx-for-floats]
name = "approx para floats"
desc = "Compare números de ponto flutuante com `pytest.approx`, que aceita a pequena diferença do arredondamento. Com dinheiro, prefira inteiros em centavos ou `Decimal`."
+++

# Seu primeiro teste

- O pytest acha arquivos `test_*.py` e funções `test_*`.
- Um teste é uma função com `assert`; se nada levanta, passa.
- `-q` imprime um relatório curto.

## ideia.md

```md
# Seu primeiro teste
- Um teste é uma função cujo nome começa com `test_`, num arquivo que começa com `test_`. O pytest acha os dois sozinho.
- O corpo chama o código e usa `assert`. Se nada levanta exceção, o teste passa; qualquer exceção, inclusive `AssertionError`, o faz falhar.
- `python3 -m pytest -q` roda e resume: um ponto por teste que passou, `F` por falha, e a contagem no fim.
- Uma função sem o prefixo, como `check_total` ou `assert_total`, não é coletada: ela nunca roda, e nada avisa.
- Instale o pytest no ambiente do projeto, num grupo de desenvolvimento.
- Veja a documentação do pytest, "Get Started" e "Good Integration Practices".

No Lambdaria, o mesmo papel é dos testes em `crates/content/tests/`, escritos com a ferramenta de testes do Rust.
```

```notes
2 = "Dois prefixos: no arquivo e na função."
4 = "O relatório curto."
5 = "Silêncio não é sucesso."
```

## test_preco.py

```python
def com_desconto(preco: int, percentual: int) -> int:
    return preco - preco * percentual // 100


def test_desconto_de_dez_por_cento():
    assert com_desconto(200, 10) == 180


def test_sem_desconto():
    assert com_desconto(200, 0) == 200
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
5 = "O nome diz o que se espera."
6 = "Um `assert` comum basta."
```

## rodar_testes.sh

```bash
python3 -m pytest -q
python3 -m pytest -q test_preco.py
python3 -m pytest -q test_preco.py::test_sem_desconto
python3 -m pytest -q -k desconto
```

```notes
3 = "Só um teste, pelo nome."
4 = "Os testes cujo nome contém o texto."
```

## armadilha_assert_tupla.py

{{quiz:c1-trap-1}}

## incidente_teste_sumido.log

{{quiz:c1-incident-1}}

# Ler a diferença

- O pytest reescreve o `assert` para mostrar os valores.
- Numa lista, ele aponta o índice que difere.
- Leia a primeira linha `E` e a diferença antes de mudar o código.

## ideia.md

```md
# Ler a diferença
- Ao importar um arquivo de teste, o pytest reescreve cada `assert` para guardar os valores intermediários. Sem isso, o Python diria só `AssertionError`.
- As linhas com `>` mostram o código que falhou; as com `E`, o que o pytest viu.
- Em listas, ele diz o primeiro índice diferente; em dicionários, as chaves e os valores que mudam. `-v` mostra mais.
- `sorted(lista)` devolve do menor ao maior; `reverse=True` inverte a ordem.
- Uma ordem errada também é uma diferença: `[3, 1]` não é `[1, 3]`.
- Não escreva mensagem só para repetir os valores: o relatório já os tem. Mensagem serve para explicar o porquê.
- Veja a documentação do pytest, "How to write and report assertions in tests".
```

```notes
2 = "A reescrita acontece só nos arquivos de teste."
3 = "Onde falhou e o que havia."
6 = "Listas comparam posição a posição."
```

## test_estoque.py

```python
def estoque_apos_venda(estoque: dict[str, int], item: str) -> dict[str, int]:
    novo = dict(estoque)
    novo[item] = novo[item] - 2
    return novo


def test_vender_uma_pocao():
    antes = {"pocao": 5, "mapa": 2}
    assert estoque_apos_venda(antes, "pocao") == {"pocao": 4, "mapa": 2}
```

```output
F                                                                        [100%]
=================================== FAILURES ===================================
____________________________ test_vender_uma_pocao _____________________________

    def test_vender_uma_pocao():
        antes = {"pocao": 5, "mapa": 2}
>       assert estoque_apos_venda(antes, "pocao") == {"pocao": 4, "mapa": 2}
E       AssertionError: assert {'pocao': 3, 'mapa': 2} == {'pocao': 4, 'mapa': 2}
E         
E         Omitting 1 identical items, use -vv to show
E         Differing items:
E         {'pocao': 3} != {'pocao': 4}
E         Use -v to get more diff

test_estoque.py:9: AssertionError
=========================== short test summary info ============================
FAILED test_estoque.py::test_vender_uma_pocao - AssertionError: assert {'poca...
1 failed in 0.01s
```

```notes
3 = "O defeito plantado: deveria tirar um."
9 = "Compara o dicionário inteiro."
```

## test_fila.py

```python
def chamar_proximo(fila: list[str]) -> list[str]:
    return fila[1:]


def test_quem_fica():
    assert chamar_proximo(["Ana", "Bia", "Caio"]) == ["Bia", "Davi"]
```

```output
F                                                                        [100%]
=================================== FAILURES ===================================
________________________________ test_quem_fica ________________________________

    def test_quem_fica():
>       assert chamar_proximo(["Ana", "Bia", "Caio"]) == ["Bia", "Davi"]
E       AssertionError: assert ['Bia', 'Caio'] == ['Bia', 'Davi']
E         
E         At index 1 diff: 'Caio' != 'Davi'
E         Use -v to get more diff

test_fila.py:6: AssertionError
=========================== short test summary info ============================
FAILED test_fila.py::test_quem_fica - AssertionError: assert ['Bia', 'Caio'] ...
1 failed in 0.01s
```

```notes
6 = "O teste espera um nome que não está na fila."
```

# Exceções e floats

- `pytest.raises` espera uma exceção; `match` confere a mensagem.
- Deixe só uma chamada dentro do bloco `with`.
- Compare floats com `pytest.approx`.

## ideia.md

```md
# Exceções e floats
- `with pytest.raises(ValueError):` passa se o bloco levantar `ValueError`, e falha se nada for levantado.
- `match="..."` é uma expressão regular procurada em qualquer ponto da mensagem. Parênteses e pontos têm sentido especial: use `re.escape` para texto literal.
- Ponha no bloco uma única chamada. Linhas depois da que levanta nunca rodam.
- Um `try` com `except Exception` no teste engole o próprio `AssertionError`, e o teste passa sempre.
- `0.1 + 0.2 == 0.3` é falso em binário. `pytest.approx(0.3)` aceita uma tolerância relativa pequena; `abs=` define uma absoluta.
- `math.isclose` também compara com tolerância, mas `approx` funciona dentro do `==` e mostra um bom relatório.
- Veja a documentação do pytest, "How to write and report assertions in tests".
```

```notes
2 = "Sem exceção, o teste falha."
3 = "É busca, não igualdade."
4 = "O resto do bloco nunca roda."
5 = "O teste que não pode falhar."
```

## test_saque.py

```python
import re

import pytest


def sacar(saldo: int, valor: int) -> int:
    if valor > saldo:
        raise ValueError(f"saldo insuficiente (faltam {valor - saldo})")
    return saldo - valor


def test_saque_acima_do_saldo():
    with pytest.raises(ValueError, match="insuficiente"):
        sacar(100, 130)


def test_mensagem_exata_do_saque():
    with pytest.raises(ValueError, match=re.escape("(faltam 30)")):
        sacar(100, 130)
```

```output
..                                                                       [100%]
2 passed in 0.00s
```

```notes
13 = "Basta um pedaço da mensagem."
18 = "Os parênteses viram texto literal."
```

## test_media.py

```python
import pytest


def media(notas: list[float]) -> float:
    return sum(notas) / len(notas)


def test_media_com_approx():
    assert media([0.1, 0.2, 0.3]) == pytest.approx(0.2)


def test_media_com_igualdade():
    assert media([0.1, 0.2, 0.3]) == 0.2
```

```output
.F                                                                       [100%]
=================================== FAILURES ===================================
___________________________ test_media_com_igualdade ___________________________

    def test_media_com_igualdade():
>       assert media([0.1, 0.2, 0.3]) == 0.2
E       assert 0.19999999999999998 == 0.2
E        +  where 0.19999999999999998 = media([0.1, 0.2, 0.3])

test_media.py:13: AssertionError
=========================== short test summary info ============================
FAILED test_media.py::test_media_com_igualdade - assert 0.19999999999999998 =...
1 failed, 1 passed in 0.01s
```

```notes
9 = "Passa: a diferença é só arredondamento."
13 = "Falha, e o relatório mostra o motivo."
```

## armadilha_bloco_raises.py

{{quiz:c3-trap-1}}

## incidente_teste_verde.log

{{quiz:c3-incident-1}}

# Um comportamento por teste

- Cada teste cobre um comportamento, e o nome diz qual.
- Organize em preparar, agir e conferir.
- Uma falha então aponta direto para o defeito.

## ideia.md

```md
# Um comportamento por teste
- Um teste para no primeiro `assert` que falha. O que vinha depois fica sem resposta.
- Um comportamento por teste faz cada falha ter um nome: `test_carrinho_vazio_custa_zero`.
- Organize o corpo em três partes: preparar os dados, agir chamando o código e conferir o resultado.
- `append` muda a lista só na linha em que roda.
- A ação vem antes do `assert`: se o resultado for lido antes da mudança, o teste confere o estado antigo.
- `-v` lista cada teste com `PASSED` ou `FAILED`, o que serve como documentação do comportamento.
- Teste o que o código faz para quem o usa, não os passos internos.
```

```notes
2 = "Uma falha esconde as seguintes."
4 = "Arrange, act, assert."
6 = "A ordem decide o que se confere."
```

## test_carrinho.py

```python
def total(itens: list[int], cupom: int = 0) -> int:
    return max(sum(itens) - cupom, 0)


def test_carrinho_vazio_custa_zero():
    assert total([]) == 0


def test_cupom_reduz_o_total():
    itens = [30, 20]
    resultado = total(itens, cupom=10)
    assert resultado == 40


def test_cupom_nao_deixa_total_negativo():
    assert total([5], cupom=10) == 0
```

```output
============================= test session starts ==============================
platform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0
rootdir: work
collecting ... collected 3 items

test_carrinho.py::test_carrinho_vazio_custa_zero PASSED                  [ 33%]
test_carrinho.py::test_cupom_reduz_o_total PASSED                        [ 66%]
test_carrinho.py::test_cupom_nao_deixa_total_negativo PASSED             [100%]

============================== 3 passed in 0.01s ===============================
```

```notes
10 = "Preparar."
11 = "Agir."
12 = "Conferir."
```

## incidente_teste_gigante.log

{{quiz:c4-incident-1}}

# Extra: unittest e doctest

- `unittest` vem na biblioteca padrão, com classes e métodos `assert...`.
- `doctest` executa exemplos escritos em docstrings.
- O pytest também roda testes `unittest`.

## ideia.md

```md
# unittest e doctest
- `unittest` já vem instalado: crie uma classe que herda de `unittest.TestCase`, com métodos `test_...` e checagens como `assertEqual`.
- `setUp` roda antes de cada método, para preparar o estado.
- `doctest` procura em docstrings trechos que começam com `>>>`, executa-os e compara a saída com o texto. Serve para manter exemplos de documentação verdadeiros.
- `doctest` é frágil para valores longos ou que mudam: use-o em exemplos curtos.
- O pytest roda as classes `unittest` sem mudança; com `--doctest-modules`, roda também os doctests.
- Num projeto sem dependências, `python3 -m unittest` basta.
- Veja a documentação do Python, "unittest" e "doctest".
```

```notes
2 = "Classe e métodos, não funções soltas."
4 = "O exemplo é o teste."
7 = "Nada a instalar."
```

## exemplo_doctest.py

```python
import doctest


def dobro(n: int) -> int:
    """
    >>> dobro(4)
    8
    >>> dobro(-1)
    -2
    """
    return n * 2


resultado = doctest.testmod()
print(resultado.attempted, "exemplos,", resultado.failed, "falhas")
```

```output
2 exemplos, 0 falhas
```

```notes
6 = "Exemplo e saída esperada."
14 = "Roda os exemplos deste módulo."
```

## exemplo_unittest.py

```python
import unittest


class PilhaTest(unittest.TestCase):
    def setUp(self) -> None:
        self.pilha: list[int] = []

    def test_vazia(self) -> None:
        self.assertEqual(self.pilha, [])

    def test_empilhar(self) -> None:
        self.pilha.append(1)
        self.assertEqual(len(self.pilha), 2)


suite = unittest.TestLoader().loadTestsFromTestCase(PilhaTest)
resultado = unittest.TestResult()
suite.run(resultado)
print("rodados:", resultado.testsRun, "falhas:", len(resultado.failures))
```

```output
rodados: 2 falhas: 1
```

```notes
5 = "Estado novo para cada método."
13 = "Um defeito proposital: o tamanho é 1."
```
