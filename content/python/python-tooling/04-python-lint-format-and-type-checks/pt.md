+++
title = "Lint, formatação e tipos no CI"
npc = "Mestre Bento Capricho"
hello = [
  "Olhe esta oficina: cada ferramenta tem o seu prego, e ninguém discute onde fica o prego. É assim que um código deveria parecer.",
  "Hoje você aprende a deixar o Ruff achar os erros bobos, a deixar ele decidir o layout, a deixar o mypy ler seus tipos e a fazer uma máquina dizer não antes que uma pessoa precise.",
]
after = "Impecável. Ruff guardando o pipeline no lugar de um revisor cansado, tipos estritos desde o primeiro dia e todo aviso calado dizendo qual regra calou."

[techniques.ruff-in-ci-not-in-review]
name = "Lint e formatação no CI, não na revisão"
desc = "Rode `ruff check` e `ruff format --check` no pipeline. A máquina recusa layout ruim e código sem uso, e a revisão gasta o tempo com o desenho."

[techniques.strict-mypy-from-day-one]
name = "Strict desde o primeiro dia"
desc = "Ligue `mypy --strict` quando o projeto começa. Em código antigo, adote módulo por módulo, e nunca deixe um módulo novo entrar sem ele."

[techniques.noqa-names-its-rule]
name = "Regra calada tem nome"
desc = "Cale uma regra em uma linha, como `# noqa: F401`, e diga o motivo. Um `# noqa` ou `# type: ignore` genérico esconde também os problemas que você ainda não viu."

+++

# Ruff, o linter

- Um linter lê o código sem rodar.
- Cada achado tem um código de regra.
- Cale uma regra só, e diga o motivo.

## ideia.md

```md
# Ruff, o linter
- Um linter procura erros sem rodar o programa: imports sem uso, variáveis sem uso, nomes que nunca foram definidos.
- `ruff check` mostra cada achado com o código da regra, o lugar e muitas vezes uma correção sugerida. O código de saída é 1 quando há achado, e um script pode parar.
- `F401` é um import sem uso e `F841` uma variável local sem uso.
- `--fix` aplica as correções seguras. Algumas são marcadas como inseguras, porque podem mudar o comportamento.
- `# noqa: F401` cala essa regra nessa linha. Escreva o motivo depois.
- Veja a documentação do Ruff, "The Ruff Linter".
```

```notes
2 = "Nada é executado."
3 = "O código diz o que procurar."
4 = "Dois códigos que você vai ver muito."
5 = "Leia uma correção insegura antes de aplicar."
6 = "Estreito e explicado, nunca genérico."
```

## limpar.py

```python
import os
import sys


def total(pontos: list[int]) -> int:
    bonus = 10
    return sum(pontos)


print(total([3, 4]), sys.argv[1:])
```

```output
F401 [*] `os` imported but unused
 --> limpar.py:1:8
  |
1 | import os
  |        ^^
2 | import sys
  |
help: Remove unused import: `os`
  |
  - import os
1 | import sys
  |

F841 Local variable `bonus` is assigned to but never used
 --> limpar.py:6:5
  |
5 | def total(pontos: list[int]) -> int:
6 |     bonus = 10
  |     ^^^^^
7 |     return sum(pontos)
  |
help: Remove assignment to unused variable `bonus`
  |
5 | def total(pontos: list[int]) -> int:
  -     bonus = 10
6 |     return sum(pontos)
  |
note: This is an unsafe fix and may change runtime behavior

Found 2 errors.
[*] 1 fixable with `--fix` (1 unsafe fix available with `--fix --unsafe-fixes`).
```

```notes
1 = "Nada usa `os`."
6 = "`bonus` é escrito e nunca lido."
```

## silenciar.py

```python
import json  # noqa: F401  (reexportado para plugins)
import sys


def total(pontos: list[int]) -> int:
    return sum(pontos)


print(total([3, 4]), sys.argv[1:])
```

```output
All checks passed!
```

```notes
1 = "Uma regra, uma linha, um motivo."
```

# Formatação

- Um formatador só reescreve o layout.
- `--diff` mostra o que mudaria.
- Um estilo só acaba com as discussões.

## ideia.md

```md
# Formatação
- `ruff format` reescreve espaços, aspas e quebras de linha. Ele não muda o que o código faz.
- `ruff format --diff` não altera arquivo: ele mostra a mudança que faria. O código de saída é 1 quando há mudança.
- `ruff format --check` relata os arquivos que mudariam e não grava nada. É isso que um pipeline roda.
- A PEP 8 é o guia de estilo do Python. Um formatador a aplica igual para todos, e a revisão para de discutir vírgulas.
- Ao adotar em código antigo, formate tudo de uma vez, num commit só.
- Veja a documentação do Ruff, "The Ruff Formatter", e a PEP 8, "Style Guide for Python Code".
```

```notes
2 = "Só o layout."
3 = "Primeiro veja, depois grave."
4 = "Não grava nada, só dá o veredito."
5 = "Quem decide é a ferramenta."
6 = "Um diff grande é mais fácil de pular no histórico."
```

## bagunca.py

```python
def saudar( nome:str,alto:bool=False )->str:
    texto = 'oi, ' + nome
    if alto: return texto.upper( )
    return texto
```

```output
--- bagunca.py
+++ bagunca.py
@@ -1,4 +1,5 @@
-def saudar( nome:str,alto:bool=False )->str:
-    texto = 'oi, ' + nome
-    if alto: return texto.upper( )
+def saudar(nome: str, alto: bool = False) -> str:
+    texto = "oi, " + nome
+    if alto:
+        return texto.upper()
     return texto

1 file would be reformatted
```

```notes
1 = "Espaços em lugares estranhos."
2 = "Aspas simples viram aspas duplas."
3 = "O corpo do `if` vai para a sua própria linha."
```

## arrumado.py

```python
def saudar(nome: str, alto: bool = False) -> str:
    texto = "oi, " + nome
    if alto:
        return texto.upper()
    return texto
```

```output
1 file already formatted
```

```notes
1 = "Já no estilo do formatador, então só sobra o veredito."
```

# mypy no pipeline

- `--strict` pede todas as anotações.
- `X | None` precisa ser conferido antes do uso.
- Código antigo ganha tipos um módulo por vez.

## ideia.md

```md
# mypy no pipeline
- `python3 -m mypy --strict arquivo.py` lê as anotações e aponta erros de tipo sem rodar o código.
- `--strict` também recusa funções sem anotação e chamadas para funções sem tipos.
- A configuração fica no `pyproject.toml`: em `[tool.mypy]`, `strict = true` liga para todo mundo.
- Para adotar em código antigo, mantenha strict nos módulos novos e liste os velhos numa entrada `[[tool.mypy.overrides]]` com regras mais frouxas. Vá encolhendo a lista.
- `# type: ignore[union-attr]` cala um código de erro. Sem o código, cala tudo naquela linha.
- Veja a documentação do mypy, "The mypy command line" e "Using mypy with an existing codebase".
```

```notes
2 = "Uma conferência antes de qualquer execução."
3 = "Strict não deixa canto sem tipo."
4 = "Um arquivo, uma verdade para o time todo."
5 = "A lista de exceções só diminui."
6 = "Sempre dê o nome do código."
```

## estrito.py

```python
def achar_heroi(nome: str) -> str | None:
    herois = {"ana": "Ana, a Valente"}
    return herois.get(nome)


def gritar(nome):
    return achar_heroi(nome).upper()


print(gritar("ana"))
```

```output
estrito.py:6: error: Function is missing a type annotation  [no-untyped-def]
estrito.py:7: error: Item "None" of "str | None" has no attribute "upper"  [union-attr]
estrito.py:10: error: Call to untyped function "gritar" in typed context  [no-untyped-call]
Found 3 errors in 1 file (checked 1 source file)
```

```notes
1 = "A dica diz que o herói pode faltar."
6 = "Sem anotações: o strict recusa."
7 = "`None` não tem `upper`."
```

## aos_poucos.py

```python
def achar_heroi(nome: str) -> str | None:
    herois = {"ana": "Ana, a Valente"}
    return herois.get(nome)


def gritar(nome: str) -> str:
    titulo = achar_heroi(nome)
    if titulo is None:
        return "DESCONHECIDO"
    return titulo.upper()


print(gritar("ana"), gritar("bo"))
```

```output
Success: no issues found in 1 source file
```

```notes
6 = "Anotada, então é conferida."
8 = "Depois deste teste, o mypy sabe que `titulo` é texto."
```

## armadilha_ignorar.py

{{quiz:c3-trap-1}}

## incidente_nulo.log

{{quiz:c3-incident-1}}

# O pipeline

- O CI roda todas as conferências a cada mudança.
- As rápidas vêm primeiro.
- Fixe as versões das ferramentas.

## ideia.md

```md
# O pipeline
- Um pipeline (CI) roda os mesmos comandos numa máquina limpa a cada mudança. Um passo que falha bloqueia o merge.
- Uma boa ordem é lint, formatação, tipos e testes: as respostas mais baratas primeiro.
- A conferência não pode editar arquivos: use `ruff format --check`, nunca um `ruff format` puro.
- Fixe as ferramentas, por exemplo num lockfile. Um linter sem versão fixa pode ganhar regras da noite para o dia e deixar um build verde vermelho.
- O Lambdaria faz o mesmo com o Rust dele em `.github/workflows/ci.yml`: confere a formatação, roda o lint com avisos proibidos e depois os testes.
```

```notes
2 = "Quem diz não é a máquina."
3 = "O mais barato primeiro."
4 = "Uma conferência relata, não conserta."
5 = "Atualização se faz de propósito, numa mudança própria."
```

## ci.yml

```yaml
name: ci
on: [pull_request]
jobs:
  checks:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: astral-sh/setup-uv@v7
      - run: uv sync --locked
      - run: uv run ruff check .
      - run: uv run ruff format --check .
      - run: uv run mypy .
      - run: uv run pytest -q
```

```notes
9 = "Instala exatamente o que o lockfile diz."
10 = "Primeiro o lint."
11 = "Confere, nunca reescreve."
13 = "Os testes ficam por último."
```

## incidente_versao.log

{{quiz:c4-incident-1}}

# Extra: docstrings e avisos

- Uma docstring descreve a função.
- Um aviso é uma falha educada.
- `-W error` faz o aviso gritar.

## ideia.md

```md
# Extra: docstrings e avisos
- Um texto escrito como primeiro comando de uma função é a docstring dela. Ele fica disponível na execução, em `__doc__`.
- A PEP 257 pede um resumo de uma linha, uma linha em branco e depois os detalhes.
- `inspect.getdoc` devolve a docstring com a indentação limpa.
- Um `DeprecationWarning` diz que algo vai parar de funcionar. É fácil perder entre outras linhas.
- `python3 -W error` transforma avisos em exceções, e testes e scripts falham enquanto consertar ainda é barato. O pytest tem a mesma chave.
- Veja a PEP 257, "Docstring Conventions".
```

```notes
2 = "Não é comentário: o programa consegue ler."
3 = "Resumo primeiro."
4 = "A indentação sai sozinha."
5 = "Aviso antecipado de uma mudança que quebra."
6 = "Falhe agora, não depois da atualização."
```

## documentar.py

```python
import inspect


def limitar(valor: int, teto: int) -> int:
    """Devolve valor, nunca acima do teto.

    O proprio teto e permitido.
    """
    return min(valor, teto)


print(inspect.getdoc(limitar))
print((limitar.__doc__ or "").splitlines()[0])
```

```output
Devolve valor, nunca acima do teto.

O proprio teto e permitido.
Devolve valor, nunca acima do teto.
```

```notes
5 = "Resumo de uma linha."
7 = "Detalhes depois de uma linha em branco."
12 = "Sem a indentação."
13 = "A primeira linha é o resumo."
```

## avisos.py

```python
import warnings


def total_antigo(pontos: list[int]) -> int:
    warnings.warn("use sum()", DeprecationWarning, stacklevel=2)
    return sum(pontos)


print(total_antigo([1, 2]))
```

```output
Traceback (most recent call last):
  File "avisos.py", line 9, in <module>
    print(total_antigo([1, 2]))
          ~~~~~~~~~~~~^^^^^^^^
  File "avisos.py", line 5, in total_antigo
    warnings.warn("use sum()", DeprecationWarning, stacklevel=2)
    ~~~~~~~~~~~~~^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
DeprecationWarning: use sum()
```

```notes
5 = "`stacklevel=2` aponta para quem chamou."
9 = "Com `-W error` esta linha levanta."
```

## incidente_aviso.log

{{quiz:c5-incident-1}}
