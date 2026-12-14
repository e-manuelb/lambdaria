+++
title = "Exceções e tracebacks"
npc = "Mestre Vesper Redeiro"
hello = [
  "Cuidado com as redes. Na minha casa as coisas caem de propósito, e cair nunca é o problema. O problema é pegar na altura errada.",
  "Hoje você aprende a levantar um erro, ler o traceback dele, pegá-lo na altura certa e encadear um erro no outro sem perder a história.",
]
after = "Bem pego. Capture o erro mais estreito que puder, nunca escreva um except sem tipo, deixe o caminho de sucesso no else e diga from quando embrulhar um erro."

[techniques.catch-the-narrowest-exception]
name = "Capture a exceção mais estreita"
desc = "Nomeie o tipo exato que você espera, em volta da única linha que pode levantá-lo. Um `except` largo ou um corpo de `try` longo esconde bugs que nada têm a ver com o erro que você previu."

[techniques.never-an-untyped-except]
name = "Nunca um `except` sem tipo"
desc = "Um `except:` puro também captura `KeyboardInterrupt` e `SystemExit`, e então Ctrl-C e `sys.exit` deixam de funcionar. Nomeie um tipo, e deixe `Exception` para o topo de um programa."

[techniques.else-for-the-success-path]
name = "`else` para o caminho de sucesso"
desc = "Proteja só a linha arriscada no `try`. Ponha no `else` o que depende do sucesso dela, para que um erro ali não seja capturado por um tratamento escrito para a outra linha."

[techniques.raise-from-keeps-the-cause]
name = "`raise ... from` guarda a causa"
desc = "Ao embrulhar um erro em outro, escreva `raise Novo(...) from erro`, e o traceback mostra os dois. Use `from None` só quando o original não acrescenta nada."
+++

# raise e o traceback

- `raise` constrói uma exceção e interrompe a função.
- Uma exceção sem tratamento imprime um traceback e sai com o código 1.
- `sys.exit(n)` levanta `SystemExit`, e `n` é o código de saída.

## ideia.md

```md
# raise e o traceback
- Uma exceção é um objeto. `raise ValueError("texto")` constrói uma e interrompe a função atual na hora.
- O Python procura um tratamento em cada chamador, em ordem. Sem nenhum, o programa termina.
- Uma exceção sem tratamento imprime um traceback no stderr e termina o programa com o código de saída 1.
- Um traceback lista as chamadas da mais antiga à mais nova. A última linha traz o tipo e a mensagem da exceção: leia-a primeiro.
- `sys.exit(3)` levanta `SystemExit`. Sem tratamento, termina o programa em silêncio com esse código.
- Código 0 significa sucesso. Qualquer outro avisa ao shell que a execução falhou.
- Compare: a linha de comando em Rust do Lambdaria devolve um `ExitCode` do `main` em `crates/content/src/main.rs`, e o shell o lê do mesmo jeito.
- Veja a documentação do Python, "Errors and Exceptions", no tutorial.
```

```notes
3 = "Sem tratamento em nenhum chamador, o programa para."
4 = "stderr é um fluxo à parte do stdout que o `print` usa."
5 = "Comece por baixo e suba para ver quem chamou quem."
7 = "Um agendador vê só esse número, não as suas mensagens."
```

## estoque.py

```python
def conferir_qtd(qtd):
    if qtd < 0:
        raise ValueError(f"quantidade nao pode ser negativa: {qtd}")
    return qtd


def repor(prateleira, qtd):
    prateleira["pocoes"] += conferir_qtd(qtd)


prateleira = {"pocoes": 4}
repor(prateleira, 3)
print(prateleira)
repor(prateleira, -2)
print("nunca impresso")
```

```output
{'pocoes': 7}
Traceback (most recent call last):
  File "estoque.py", line 14, in <module>
    repor(prateleira, -2)
    ~~~~~^^^^^^^^^^^^^^^^
  File "estoque.py", line 8, in repor
    prateleira["pocoes"] += conferir_qtd(qtd)
                            ~~~~~~~~~~~~^^^^^
  File "estoque.py", line 3, in conferir_qtd
    raise ValueError(f"quantidade nao pode ser negativa: {qtd}")
ValueError: quantidade nao pode ser negativa: -2
```

```notes
3 = "`raise` interrompe `conferir_qtd` aqui: o `return` é pulado."
8 = "`repor` não tem tratamento, então o erro segue para quem a chamou."
14 = "A chamada falha e o programa termina."
15 = "Nunca roda: o programa terminou na linha 14."
```

## codigo_saida.py

```python
import subprocess
import sys


def rodar(codigo):
    return subprocess.run([sys.executable, "-c", codigo], capture_output=True, text=True)


falha = rodar("raise ValueError('estouro')")
print(falha.returncode, falha.stderr.splitlines()[-1])
saida = rodar("import sys; sys.exit(3)")
print(saida.returncode, repr(saida.stderr))
bom = rodar("print('tudo certo')")
print(bom.returncode, bom.stdout.strip())
```

```output
1 ValueError: estouro
3 ''
0 tudo certo
```

```notes
6 = "Roda um Python filho e captura a saída e o código de saída."
9 = "Um `ValueError` sem tratamento no filho: código 1, traceback no stderr."
10 = "A última linha de um traceback é o tipo e a mensagem da exceção."
11 = "`sys.exit(3)` levanta `SystemExit`: código 3 e nada no stderr."
```

## incidente_status.log

{{quiz:c1-incident-1}}

# try, except, else e finally

- `except` nomeia o tipo que trata.
- `else` guarda o caminho de sucesso.
- `finally` roda em todos os caminhos.

## ideia.md

```md
# try, except, else e finally
- `try:` roda um bloco. Se ele levanta uma exceção, o Python testa as cláusulas `except` de cima para baixo e roda a primeira que combina.
- `except ValueError as erro:` combina com esse tipo e as subclasses, e `erro` guarda a exceção. `except (KeyError, IndexError):` combina com qualquer um.
- Uma exceção que nenhuma cláusula pega segue para quem chamou. Capture só o que você sabe tratar.
- Mantenha o corpo do `try` curto: a única linha que pode levantar o erro que você espera.
- `else:` roda só quando o `try` não levantou nada. Ponha o caminho de sucesso ali, para que um erro nele não seja pego pelo tratamento da linha de cima.
- `finally:` roda em todos os caminhos: sucesso, erro capturado, erro sem tratamento, até um `return`. Use-o para a limpeza.
- Veja a documentação do Python, "Errors and Exceptions", "Handling Exceptions".
```

```notes
3 = "As cláusulas são testadas em ordem, e a primeira que combina vence."
5 = "Um `try` largo esconde erros que nada têm a ver com o plano."
6 = "O caminho de sucesso fica fora da linha protegida."
7 = "Até o `return` de um `try` espera por ele."
```

## ler_qtd.py

```python
def ler_qtd(texto):
    try:
        qtd = int(texto)
    except ValueError as erro:
        print(f"  numero ruim {texto!r}: {erro}")
        return None
    else:
        print(f"  lido {qtd}")
        return qtd
    finally:
        print(f"  conferido {texto!r}")


for texto in ["12", "doze", ""]:
    print(texto or "(vazio)")
    ler_qtd(texto)
```

```output
12
  lido 12
  conferido '12'
doze
  numero ruim 'doze': invalid literal for int() with base 10: 'doze'
  conferido 'doze'
(vazio)
  numero ruim '': invalid literal for int() with base 10: ''
  conferido ''
```

```notes
3 = "A única linha que pode levantar o erro que esperamos."
4 = "Roda só para um `ValueError`, e `erro` o guarda."
7 = "Roda só quando o corpo do `try` não levantou nada."
10 = "Roda em todos os caminhos, até depois de um `return`."
```

## estreito.py

```python
def ler_vida(linha):
    partes = linha.split("=")
    try:
        valor = int(partes[1])
    except IndexError:
        return "valor ausente"
    except ValueError:
        return "nao e numero"
    return valor


for linha in ["vida=30", "vida", "vida=x"]:
    print(linha, "->", ler_vida(linha))

try:
    ler_vida(None)
except AttributeError as erro:
    print("nao tratado la dentro:", type(erro).__name__, erro)
```

```output
vida=30 -> 30
vida -> valor ausente
vida=x -> nao e numero
nao tratado la dentro: AttributeError 'NoneType' object has no attribute 'split'
```

```notes
2 = "Fora do `try`: nada abaixo esconde uma `linha` ruim."
4 = "Duas falhas aqui, então duas cláusulas."
5 = "`partes[1]` não existe: `IndexError`."
7 = "O texto não é um número: `ValueError`."
16 = "`None` não tem `split`: um `AttributeError`, que nenhuma cláusula pega."
```

## incidente_padrao.log

{{quiz:c2-incident-1}}

# A hierarquia e o except puro

- `BaseException` é a raiz, e `Exception` guarda os erros que um programa trata.
- `KeyboardInterrupt` e `SystemExit` ficam fora de `Exception`.
- Um `except:` puro faz um programa impossível de parar.

## ideia.md

```md
# A hierarquia e o except puro
- Toda exceção herda de `BaseException`. Quase todos os erros que um programa pode tratar herdam de `Exception`, sua subclasse.
- `KeyboardInterrupt` (Ctrl-C) e `SystemExit` herdam só de `BaseException`, então `except Exception` deixa as duas passarem.
- `except ValueError` também captura as suas subclasses. `KeyError` é um `LookupError`, então `except LookupError` a captura.
- Um `except:` puro captura tudo, Ctrl-C e `sys.exit` inclusive. O programa não pode mais ser parado de fora.
- `except: pass` é pior: o erro some sem registro.
- Seu próprio tipo de erro é uma subclasse: `class ErroDeConfig(Exception): pass`. Levante-o como qualquer outro.
- Capture `BaseException` só no topo de um programa que limpa e chama um `raise` puro, que relevanta a exceção em tratamento.
- `Cls.__mro__` lista uma classe e os seus pais, do mais próximo ao mais distante.
- Veja a documentação do Python, "Built-in Exceptions", a hierarquia de exceções.
```

```notes
3 = "Isso mantém Ctrl-C e `sys.exit` funcionando."
5 = "Sem tipo, sem filtro. Nomeie um."
6 = "O silêncio é o pior resultado: um bug passa por sucesso."
8 = "Primeiro a limpeza, depois a exceção segue."
```

## hierarquia.py

```python
class ErroDeConfig(Exception):
    pass


for cls in (KeyError, ErroDeConfig, KeyboardInterrupt, SystemExit):
    print(" > ".join(c.__name__ for c in cls.__mro__))
print(issubclass(KeyboardInterrupt, Exception))
print(issubclass(ErroDeConfig, Exception))
```

```output
KeyError > LookupError > Exception > BaseException > object
ErroDeConfig > Exception > BaseException > object
KeyboardInterrupt > BaseException > object
SystemExit > BaseException > object
False
True
```

```notes
5 = "`__mro__` é a cadeia de pais."
7 = "`KeyboardInterrupt` fica fora de `Exception`."
```

## pelado.py

```python
def parar_saida():
    raise SystemExit(2)


def parar_ctrl_c():
    raise KeyboardInterrupt


def rodar_puro(tarefa):
    try:
        tarefa()
    except:
        return "engolido"
    return "terminou"


def rodar_exception(tarefa):
    try:
        tarefa()
    except Exception:
        return "tratado"
    return "terminou"


for tarefa in (parar_saida, parar_ctrl_c):
    print(tarefa.__name__, rodar_puro(tarefa))
    try:
        print(tarefa.__name__, rodar_exception(tarefa))
    except BaseException as erro:
        print(tarefa.__name__, "escapou:", type(erro).__name__)
```

```output
parar_saida engolido
parar_saida escapou: SystemExit
parar_ctrl_c engolido
parar_ctrl_c escapou: KeyboardInterrupt
```

```notes
2 = "`SystemExit` é o que `sys.exit(2)` levanta."
12 = "Sem tipo: esta cláusula pega tudo, até as duas paradas acima."
20 = "`Exception` não combina com `SystemExit` nem com `KeyboardInterrupt`."
29 = "Elas escapam de `rodar_exception`, e só uma cláusula `BaseException` as vê."
```

## armadilha_pelado.py

{{quiz:c3-trap-1}}

## incidente_ctrl_c.log

{{quiz:c3-incident-1}}

# Encadeamento: raise from

- `raise Novo(...) from erro` guarda o original como causa.
- Sem `from`, o Python ainda o liga, como contexto.
- `from None` esconde o original.

## ideia.md

```md
# Encadeamento: raise from
- `raise NovoErro("...") from erro` embrulha um erro de baixo nível em um que serve a quem chamou, e guarda o original em `__cause__`.
- O traceback mostra os dois erros, ligados por "The above exception was the direct cause of the following exception".
- Um `raise` dentro de um bloco `except` sem `from` ainda guarda o erro antigo, em `__context__`. A mensagem então diz "During handling of the above exception, another exception occurred", como se fosse um acidente.
- `raise ... from None` esconde o erro antigo do traceback. Use só quando o original não acrescenta nada.
- Um `raise` puro dentro de um bloco `except` relevanta a mesma exceção, sem mudar nada.
- Veja a documentação do Python, "Errors and Exceptions", "Exception Chaining", e a PEP 3134.
```

```notes
2 = "Quem chama recebe um erro com as suas palavras e não perde nada."
4 = "Existem duas mensagens. O `from` diz qual das duas você quer."
5 = "`__suppress_context__` vira verdadeiro, e o traceback pula o erro antigo."
```

## encadear.py

```python
class ErroDeConfig(Exception):
    pass


def ler_porta(config):
    try:
        return int(config["porta"])
    except KeyError as erro:
        raise ErroDeConfig("porta nao configurada") from erro


print(ler_porta({"porta": "8080"}))
ler_porta({})
```

```output
8080
Traceback (most recent call last):
  File "encadear.py", line 7, in ler_porta
    return int(config["porta"])
               ~~~~~~^^^^^^^^^
KeyError: 'porta'

The above exception was the direct cause of the following exception:

Traceback (most recent call last):
  File "encadear.py", line 13, in <module>
    ler_porta({})
    ~~~~~~~~~^^^^
  File "encadear.py", line 9, in ler_porta
    raise ErroDeConfig("porta nao configurada") from erro
ErroDeConfig: porta nao configurada
```

```notes
7 = "Uma chave ausente levanta `KeyError`."
8 = "`as erro` guarda o original numa variável."
9 = "`from erro` o liga como causa, e o traceback mostra os dois erros."
13 = "O `KeyError` imprime primeiro, depois o erro que ele causou."
```

## implicito.py

```python
def implicito():
    try:
        {}["a"]
    except KeyError:
        raise RuntimeError("plano B falhou")


def explicito():
    try:
        {}["a"]
    except KeyError as erro:
        raise RuntimeError("plano B falhou") from erro


def escondido():
    try:
        {}["a"]
    except KeyError:
        raise RuntimeError("plano B falhou") from None


for fn in (implicito, explicito, escondido):
    try:
        fn()
    except RuntimeError as erro:
        print(fn.__name__, type(erro.__cause__).__name__, type(erro.__context__).__name__, erro.__suppress_context__)
```

```output
implicito NoneType KeyError False
explicito KeyError KeyError True
escondido NoneType KeyError True
```

```notes
5 = "Sem `from`: o `KeyError` ainda é guardado, em `__context__`."
12 = "`from erro` define também o `__cause__`."
19 = "`from None` põe `__cause__` em `None` e `__suppress_context__` em verdadeiro."
26 = "Causa, contexto e se o traceback esconde o contexto."
```

## incidente_causa.log

{{quiz:c4-incident-1}}

# Extra: EAFP, LBYL e finally

- EAFP tenta e trata a falha. LBYL confere antes.
- O Python prefere EAFP.
- `return` dentro de `finally` engole uma exceção.

## ideia.md

```md
# Extra: EAFP, LBYL e finally
- LBYL, "look before you leap" (olhe antes de pular), confere primeiro: `if texto.isdigit(): int(texto)`.
- EAFP, "easier to ask forgiveness than permission" (é mais fácil pedir perdão que permissão), tenta e trata a falha: `try: int(texto)`.
- O Python prefere EAFP. Uma conferência pode discordar da operação, e em código compartilhado o estado pode mudar entre a conferência e o uso.
- LBYL serve para conferências baratas que não têm como discordar, como `if itens:`.
- Um `return`, `break` ou `continue` dentro de `finally` joga fora uma exceção em andamento. O erro simplesmente some.
- Desde o Python 3.14 (PEP 765) o compilador avisa com um `SyntaxWarning`. Trate o aviso como um bug.
- Veja a documentação do Python, "Glossary" (EAFP, LBYL), e a PEP 765.
```

```notes
3 = "A tentativa é a conferência e o uso num passo só."
6 = "O `finally` roda enquanto a exceção espera, então o `return` dele vence."
```

## eafp.py

```python
def lbyl(texto):
    if texto.isdigit():
        return int(texto)
    return None


def eafp(texto):
    try:
        return int(texto)
    except ValueError:
        return None


for texto in ["42", "-5"]:
    print(repr(texto), lbyl(texto), eafp(texto))
try:
    lbyl("\u00b2")
except ValueError as erro:
    print("lbyl quebrou:", erro)
```

```output
'42' 42 42
'-5' None -5
lbyl quebrou: invalid literal for int() with base 10: '²'
```

```notes
2 = "A conferência segue uma regra e o `int` segue outra."
15 = "A conferência recusa `-5`, que o `int` aceita."
17 = "`isdigit` é verdadeiro para o dois sobrescrito, e o `int` o rejeita."
```

## retorno_finally.py

```python
import warnings

fonte = '''
def carregar():
    try:
        raise OSError("disco sumiu")
    finally:
        return "padrao"
'''

with warnings.catch_warnings(record=True) as capturados:
    warnings.simplefilter("always")
    codigo = compile(fonte, "<carregar>", "exec")
print([w.category.__name__ for w in capturados])
print(capturados[0].message)

espaco = {}
exec(codigo, espaco)
print(espaco["carregar"]())
```

```output
['SyntaxWarning']
'return' in a 'finally' block
padrao
```

```notes
8 = "`return` no `finally` roda com o `OSError` em andamento, e o cancela."
13 = "Compilar o código-fonte é o que levanta o aviso. O exemplo o coleta para imprimir."
19 = "Nenhum erro: `carregar()` devolve o padrão, e o `OSError` sumiu."
```
