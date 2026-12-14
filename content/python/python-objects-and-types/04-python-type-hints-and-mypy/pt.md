+++
title = "Dicas de tipo e mypy"
npc = "Mestre Tomás Etiqueta"
hello = [
  "Bem-vindo à loja de etiquetas. Toda caixa aqui leva uma etiqueta dizendo o que há dentro, e sou eu quem confere as etiquetas.",
  "Hoje você aprende o que uma dica do Python promete, quem a lê e como fazer um verificador pegar a caixa errada antes de ela sair.",
]
after = "Bem etiquetado. Rode o verificador a cada mudança, trate o caso vazio antes de abrir a caixa e dê aos ids parecidos uma etiqueta própria."

[techniques.check-hints-with-mypy-strict]
name = "Conferir as dicas com `mypy --strict`"
desc = "O Python nunca confere uma dica, então rode `python3 -m mypy --strict` a cada mudança e no CI. Ele aponta a chamada ou o retorno que quebra uma dica, e a função que não tem nenhuma."

[techniques.narrow-optional-before-use]
name = "Estreitar `X | None` antes de usar"
desc = "Um valor tipado `int | None` pode ser nada. Descarte o `None` com `if x is None: return ...` antes de usá-lo, e o verificador trata o resto como o tipo simples."

[techniques.newtype-for-look-alike-ids]
name = "`NewType` para ids parecidos"
desc = "Dois ids que são `int` se trocam com facilidade. Envolva cada um com `NewType(\"HeroiId\", int)` para o mypy recusar um id do tipo errado. Não custa nada na execução."
+++

# Dicas não são impostas

- Uma dica é uma anotação, como `n: int` ou `-> int`.
- O Python a guarda e nunca a confere.
- Ferramentas como o mypy leem as dicas sem executar o código.

## ideia.md

```md
# Dicas não são impostas
- Uma dica é uma anotação: `n: int` num parâmetro, `-> int` depois dos parênteses, `nome: str = "x"` numa variável.
- O Python guarda as anotações e não as confere. Uma chamada com o tipo errado simplesmente roda.
- A dica é um dado: fica em `__annotations__`, onde ferramentas e bibliotecas podem lê-la.
- Uma anotação de variável sem valor, como `contagem: int`, não cria nenhum nome.
- As dicas servem a quem lê e a verificadores como o mypy, que leem o código sem executá-lo.
- Dados de fora (JSON, formulários) podem quebrar uma dica a qualquer momento. A dica diz o que você espera e não prova nada.
- Veja a PEP 484, "Type Hints", e a documentação do Python, "typing".
```

```notes
3 = "Nenhum erro: o Python guarda a dica e segue em frente."
6 = "Só o verificador olha a dica, nunca o interpretador."
7 = "Para confiar em dados de fora, confira-os onde eles entram no programa."
```

```panel
kind = "table"
title = "Quem lê uma dica"
header = ["Leitor", "O que faz"]
rows = [
  ["Python na execução", "guarda em `__annotations__`, nunca confere"],
  ["mypy", "lê o código, não executa nada, aponta divergências"],
  ["Você e seu editor", "leem como documentação"],
]
```

## dicas_ignoradas.py

```python
def dobro(n: int) -> int:
    return n * 2


print(dobro(21))
print(dobro("ab"))
print(dobro.__annotations__)
```

```output
42
abab
{'n': <class 'int'>, 'return': <class 'int'>}
```

```notes
1 = "Duas dicas: uma no parâmetro, outra no resultado."
6 = "Entra uma `str` e a chamada roda do mesmo jeito."
7 = "As dicas ficam guardadas como dado num dict comum."
```

## variaveis.py

```python
contagem: int
print("contagem" in globals())
contagem: int = "muitos"
print(contagem)
```

```output
False
muitos
```

```notes
1 = "Só uma anotação: nenhum nome é criado."
3 = "A dica diz `int`, o Python liga o texto."
```

## incidente_json.log

{{quiz:c1-incident-1}}

# mypy --strict

- O mypy lê o código e as dicas e aponta o que não combina.
- `--strict` também exige dicas em toda função.
- Um erro dá o código de saída 1, e o CI pode parar o build.

## ideia.md

```md
# mypy --strict
- O mypy é um verificador de tipos. Ele lê seu código e suas dicas, não executa nada e aponta chamadas e retornos que não combinam.
- Rode com `python3 -m mypy --strict arquivo.py`, depois de adicionar o mypy ao projeto com `uv` ou `pip`.
- Cada mensagem traz o arquivo, a linha, o problema e um código entre colchetes, como `[arg-type]`.
- `--strict` liga o grupo rigoroso de verificações: toda função precisa de dicas, e código tipado não pode chamar função sem tipos.
- Sem dicas o mypy não tem o que comparar, então comece pelas assinaturas das suas funções.
- O código de saída 0 significa sucesso e qualquer erro dá 1, então um job de CI que roda o mypy reprova o build diante de um erro.
- Veja a documentação do mypy, "Getting started".
```

```notes
4 = "O código entre colchetes nomeia a verificação, o que ajuda a buscar na documentação."
5 = "O modo estrito é o que faz as dicas valerem a pena."
7 = "É isso que transforma as dicas em uma barreira."
```

## pedagio_erro.py

```python
def pedagio(distancia: int) -> str:
    return distancia * 3


print(pedagio("longe"))
```

```output
pedagio_erro.py:2: error: Incompatible return value type (got "int", expected "str")  [return-value]
pedagio_erro.py:5: error: Argument 1 to "pedagio" has incompatible type "str"; expected "int"  [arg-type]
Found 2 errors in 1 file (checked 1 source file)
```

```notes
2 = "Volta um `int` onde a dica diz `str`."
5 = "Entra uma `str` onde a dica diz `int`."
```

## sem_tipos.py

```python
def total(precos, taxa):
    return sum(precos) * (1 + taxa)


print(total([10, 20], 0.5))
```

```output
sem_tipos.py:1: error: Function is missing a type annotation  [no-untyped-def]
sem_tipos.py:5: error: Call to untyped function "total" in typed context  [no-untyped-call]
Found 2 errors in 1 file (checked 1 source file)
```

```notes
1 = "Nenhuma dica: o modo estrito pede por elas."
5 = "O código do módulo conta como tipado, então não pode chamar esta função."
```

## instalar_mypy.sh

```bash
uv add --dev mypy
uv run mypy --strict app.py
python3 -m mypy --strict app.py
```

```notes
1 = "Adiciona o mypy às ferramentas de desenvolvimento do projeto."
2 = "Roda dentro do ambiente do projeto."
3 = "A mesma verificação, com um interpretador que tem o mypy instalado."
```

# X | None e estreitamento

- `int | None` significa um `int` ou nada.
- O mypy recusa usá-lo como `int` até o `None` ser descartado.

## ideia.md

```md
# X | None e estreitamento
- `int | None` significa "um `int` ou `None`" (PEP 604). `dict.get`, `re.search` e `os.environ.get` devolvem um tipo assim.
- O mypy não deixa usá-lo como `int` enquanto pode ser `None`. Descartar o `None` antes é estreitar.
- Depois de `if x is None: return ...`, o resto da função enxerga `x` como o tipo simples.
- `isinstance(x, int)` estreita uma união para um membro dentro do `if`, e para o restante no `else`.
- `TypeIs[int]` (Python 3.13) deixa a sua própria função de conferência estreitar nos dois ramos.
- `reveal_type(x)` imprime o que o mypy acredita naquela linha.
- Veja a documentação do mypy, "Type narrowing".
- No Rust do Lambdaria, `may_enter` em `crates/shared/src/world.rs` devolve um `Result<(), Barred>`: nada no sucesso, um motivo na falha. O compilador obriga quem chama a olhar. O mypy confere `X | None` do mesmo jeito, mas só quando você o roda.
```

```notes
6 = "Seu próprio predicado pode estreitar, nos dois ramos."
9 = "Compare com o código Rust citado aqui: o compilador obriga quem chama a tratar o motivo."
```

## estreitar.py

```python
from typing import reveal_type


def achar_tocha(mochila: dict[str, int], nome: str) -> int | None:
    return mochila.get(nome)


def contar_tochas(mochila: dict[str, int]) -> int:
    quantidade = achar_tocha(mochila, "tocha")
    reveal_type(quantidade)
    if quantidade is None:
        return 0
    reveal_type(quantidade)
    return quantidade
```

```output
estreitar.py:10: note: Revealed type is "int | None"
estreitar.py:13: note: Revealed type is "int"
Success: no issues found in 1 source file
```

```notes
10 = "Antes da conferência: `int | None`."
13 = "Depois da conferência: `int` simples."
```

## tipo_is.py

```python
from typing import TypeIs, reveal_type


def eh_ouro(valor: int | str) -> TypeIs[int]:
    return isinstance(valor, int)


def mostrar(valor: int | str) -> str:
    if eh_ouro(valor):
        reveal_type(valor)
        return f"{valor + 1} moedas"
    reveal_type(valor)
    return valor.upper()
```

```output
tipo_is.py:10: note: Revealed type is "int"
tipo_is.py:12: note: Revealed type is "str"
Success: no issues found in 1 source file
```

```notes
4 = "`TypeIs[int]`: verdadeiro significa `int`, falso significa não `int`."
10 = "Ramo verdadeiro: `int`."
12 = "Ramo falso: o que sobra da união, `str`."
```

## armadilha_sem_estreitar.py

{{quiz:c3-trap-1}}

## incidente_nonetype.log

{{quiz:c3-incident-1}}

# Literal, Final e NewType

- `Literal` permite só valores exatos.
- `Final` proíbe religar um nome.
- `NewType` dá tipos distintos a ids parecidos.

## ideia.md

```md
# Literal, Final e NewType
- `Literal["andar", "correr"]` permite só esses valores exatos. O mypy rejeita qualquer outro texto.
- `Final` marca um nome que não deve ser religado. O Python ainda deixa você religar, e só o verificador reclama.
- `NewType("HeroiId", int)` cria um tipo que o mypy trata como diferente de `int`. Na execução, `HeroiId(7)` é só `7`.
- Um `match` sobre um `Literal` que termina em `case _: assert_never(x)` faz o mypy apontar todo valor que nenhum caso trata.
- Some um valor ao `Literal` e cada `match` que o esqueceu reprova na verificação.
- Veja a documentação do Python, "typing".
```

```notes
3 = "Regra só do verificador: a execução não impede."
4 = "Sem custo na execução: não há objeto embrulhado."
```

## identificadores.py

```python
from typing import Final, NewType

HeroiId = NewType("HeroiId", int)
MissaoId = NewType("MissaoId", int)

MAX_GRUPO: Final = 4


def entrar_missao(heroi: HeroiId, missao: MissaoId) -> str:
    return f"heroi {heroi} entrou na missao {missao}"


heroi = HeroiId(7)
missao = MissaoId(31)
print(entrar_missao(heroi, missao))
print(entrar_missao(missao, heroi))
MAX_GRUPO = 5
```

```output
identificadores.py:16: error: Argument 1 to "entrar_missao" has incompatible type "MissaoId"; expected "HeroiId"  [arg-type]
identificadores.py:16: error: Argument 2 to "entrar_missao" has incompatible type "HeroiId"; expected "MissaoId"  [arg-type]
identificadores.py:17: error: Cannot assign to final name "MAX_GRUPO"  [misc]
Found 3 errors in 1 file (checked 1 source file)
```

```notes
3 = "Tipos distintos para o verificador, `int` simples na execução."
16 = "Os ids estão trocados. Por dentro os dois são `int`, e o mypy ainda os distingue."
17 = "O Python aceitaria. O mypy não."
```

## exaustivo.py

```python
from typing import Literal, assert_never

Acao = Literal["andar", "correr", "descansar"]


def custo(acao: Acao) -> int:
    match acao:
        case "andar":
            return 1
        case "correr":
            return 3
        case _:
            assert_never(acao)


print(custo("andar"))
print(custo("pular"))
```

```output
exaustivo.py:13: error: Argument 1 to "assert_never" has incompatible type "Literal['descansar']"; expected "Never"  [arg-type]
exaustivo.py:17: error: Argument 1 to "custo" has incompatible type "Literal['pular']"; expected "Literal['andar', 'correr', 'descansar']"  [arg-type]
Found 2 errors in 1 file (checked 1 source file)
```

```notes
3 = "Só estes três textos são válidos."
12 = "Só é alcançado por um valor que nenhum caso acima trata."
13 = "O mypy nomeia o valor que sobrou: `descansar` não tem caso."
17 = "`pular` não está no `Literal`."
```

## incidente_ids.log

{{quiz:c4-incident-1}}

# Extra: anotações preguiçosas e Any

- Desde o Python 3.14, as anotações são avaliadas de forma preguiçosa.
- `annotationlib` as lê em vários formatos.
- `Any` desliga o verificador para um valor.

## ideia.md

```md
# Anotações preguiçosas e Any
- Antes do Python 3.14, uma dica era avaliada quando a função era definida, então uma classe definida mais abaixo exigia aspas.
- Desde o 3.14 (PEP 649 e PEP 749) uma dica é avaliada na primeira leitura, então as aspas não são mais necessárias.
- `annotationlib.get_annotations(obj, format=...)` lê as dicas. `Format.STRING` devolve o texto e não falha por um nome ausente.
- `Any` desliga a verificação para um valor: qualquer coisa entra e qualquer coisa sai. Isso é tipagem gradual, em que código tipado e não tipado convivem.
- Um valor do tipo `Any` pode ser atribuído a um `int` sem reclamação, então a mentira aparece na execução.
- `json.loads` devolve `Any`. Confira os dados de fora na borda e passe valores tipados para dentro.
- Veja "Annotations Best Practices" na documentação do Python.
```

```notes
3 = "Aspas em volta de uma dica agora são só questão de estilo."
4 = "`STRING` é o formato seguro quando um nome pode ainda não existir."
5 = "Use `Any` como último recurso e mantenha-o pequeno."
7 = "Converta ou valide ali, para o resto do código poder confiar nas dicas."
```

## anotacoes_preguicosas.py

```python
import annotationlib


def escolher(item: Tesouro) -> Tesouro:
    return item


print(annotationlib.get_annotations(escolher, format=annotationlib.Format.STRING))
try:
    print(escolher.__annotations__)
except NameError as erro:
    print("NameError:", erro)


class Tesouro:
    pass


print(escolher.__annotations__)
```

```output
{'item': 'Tesouro', 'return': 'Tesouro'}
NameError: name 'Tesouro' is not defined
{'item': <class '__main__.Tesouro'>, 'return': <class '__main__.Tesouro'>}
```

```notes
4 = "`Tesouro` ainda não existe, e o `def` roda do mesmo jeito."
8 = "O texto das dicas, sem avaliar nada."
10 = "Ler os objetos de verdade falha enquanto o nome não existe."
19 = "A mesma leitura funciona depois que a classe existe."
```

## gradual.py

```python
import json
from typing import Any


def carregar(texto: str) -> Any:
    return json.loads(texto)


nivel: int = carregar('{"nivel": "9"}')["nivel"]
print(nivel + 1)
```

```output
Success: no issues found in 1 source file
```

```notes
5 = "`Any`: o mypy para de conferir o que sai desta função."
9 = "O valor é o texto `9`, mas a linha é aceita como `int`."
10 = "Rodando com `python3`, esta linha levanta um `TypeError`. O mypy nunca viu o problema."
```

## incidente_any.log

{{quiz:c5-incident-1}}
