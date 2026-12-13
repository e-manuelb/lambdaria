+++
title = "Módulos e imports"
npc = "Mestra Nora Caminho"
hello = [
  "Bem-vindo à sala dos mapas. Cada arquivo de um projeto é um lugar, e um import é a estrada entre dois lugares.",
  "Aprenda quais estradas o Python percorre, e em que ordem, antes que uma delas leve você a um lugar aonde nunca quis ir.",
]
after = "Bem caminhado. Proteja o que um arquivo faz sozinho, dê nomes cuidadosos aos seus arquivos e deixe seus imports onde todos possam vê-los."

[techniques.guard-script-code-with-main]
name = "Proteger o código de script com __main__"
desc = "Ponha o que o arquivo faz quando é executado, e só então, sob `if __name__ == \"__main__\":`. Quem importa o arquivo recebe as definições e nada mais roda."

[techniques.never-name-a-file-like-a-stdlib-module]
name = "Nunca nomear um arquivo como um módulo da stdlib"
desc = "A pasta do script vem primeiro no `sys.path`, então um `random.py` ou `json.py` local esconde o padrão. Dê aos seus arquivos nomes que a biblioteca padrão não usa."

[techniques.imports-at-the-top-run-once]
name = "Imports no topo, executados uma vez"
desc = "O código de um módulo roda no primeiro import e fica em cache no `sys.modules`. Escreva os imports no topo do arquivo, para toda dependência ficar à vista e o custo ser pago uma vez, na partida."
+++

# Um arquivo é um módulo

- Todo arquivo `.py` é um módulo, e o nome dele sem `.py` é o que você importa.
- O primeiro `import` executa o arquivo e o guarda em cache no `sys.modules`.
- Os imports seguintes acham o cache e não executam nada.

## ideia.md

```md
# Um arquivo é um módulo
- Todo arquivo `.py` é um módulo. O nome dele, sem `.py`, é o nome que você importa.
- `import tesouro` executa o arquivo na primeira vez e depois liga o nome `tesouro` ao objeto módulo.
- `from tesouro import OURO` carrega o mesmo módulo e liga só o nome `OURO`.
- O Python guarda cada módulo carregado no dicionário `sys.modules`. Um segundo import o acha ali e não executa nada.
- `import math as m` só dá outro nome ao módulo.
- Escreva os imports no topo do arquivo, para quem lê ver todas as dependências de uma vez.
- Veja a documentação do Python, "Modules".
```

```notes
3 = "O arquivo inteiro roda, de cima para baixo, antes de o nome ser ligado."
5 = "O cache é indexado pelo nome do módulo."
7 = "Topo do arquivo: um olhar mostra do que o arquivo precisa."
```

```panel
kind = "flow"
title = "O que `import tesouro` faz"
steps = [
  "`tesouro` está em `sys.modules`? Se sim, usa esse",
  "Procura `tesouro.py` no caminho de busca",
  "Executa o arquivo e guarda o módulo em `sys.modules`",
  "Liga o nome `tesouro`",
]
```

## import_uma_vez.py

```python
import importlib
import sys
from pathlib import Path

fonte = 'print("tesouro: carregando")\nOURO = 50\n'
Path(__file__).with_name("tesouro.py").write_text(fonte)
importlib.invalidate_caches()

import tesouro
import tesouro
from tesouro import OURO

print(OURO)
print("tesouro" in sys.modules)
print(sys.modules["tesouro"] is tesouro)
```

```output
tesouro: carregando
50
True
True
```

```notes
5 = "A demo escreve o próprio módulo, para o exemplo ficar em um só arquivo."
9 = "Primeiro import: o arquivo roda e imprime. Estes imports vêm tarde só por causa da linha 6."
10 = "Segundo import: achado em `sys.modules`, nada roda."
11 = "Mesmo módulo em cache, e nenhuma linha nova impressa."
14 = "O módulo está no cache com o seu nome."
```

## formas_import.py

```python
import math
import statistics as stats
from math import floor

print(math.sqrt(49))
print(stats.mean([2, 4, 9]))
print(floor(7.9))
print(floor is math.floor)
print(math.__name__, stats.__name__)
```

```output
7.0
5
7
True
math statistics
```

```notes
2 = "`stats` é um segundo nome para o mesmo módulo."
3 = "Liga `floor` direto: sem o prefixo `math.`."
8 = "As duas grafias chegam ao mesmo objeto função."
9 = "O apelido renomeia a variável, não o módulo."
```

# De onde vêm os imports

- O Python procura o módulo nas pastas do `sys.path`, em ordem.
- A pasta do script em execução vem primeiro.
- Um arquivo local com nome de módulo padrão o esconde.

## ideia.md

```md
# De onde vêm os imports
- `sys.path` é uma lista de pastas. `import nome` usa a primeira pasta que tem `nome.py` (ou um pacote chamado `nome`).
- Ao rodar `python3 app.py`, a pasta de `app.py` é posta no começo da lista, antes da biblioteca padrão.
- Por isso um arquivo seu chamado `random.py`, `json.py` ou `email.py` vence o módulo padrão de mesmo nome.
- O erro parece estranho: o módulo padrão não sumiu, você importou o seu próprio arquivo sem querer.
- Renomeie o arquivo. As versões mais novas até sugerem isso na mensagem de erro.
- `importlib.util.find_spec("nome")` mostra onde um nome seria achado, sem executá-lo.
- Veja a documentação do Python, "The import system".
```

```notes
3 = "A primeira pasta vence, e a pasta do script é a primeira."
4 = "Qualquer arquivo dessa pasta conta, em qualquer programa que rode ali."
6 = "Renomear é a correção. Não mexa no `sys.path` para contornar."
```

```panel
kind = "table"
title = "Nomes de arquivo seguros e inseguros"
header = ["Nome do arquivo", "Veredito"]
rows = [
  ["`random.py`, `json.py`, `email.py`", "escondem o módulo padrão de mesmo nome"],
  ["`rolador_dados.py`, `loot_json.py`", "nomes que a biblioteca padrão não usa"],
  ["`test.py`", "também é nome de pacote padrão, então evite"],
]
```

## caminho_busca.py

```python
import importlib.util
import sys
from pathlib import Path

aqui = Path(__file__).resolve().parent
print(Path(sys.path[0]).resolve() == aqui)
spec = importlib.util.find_spec("json")
print(Path(spec.origin).parent.name)
print(spec.origin.startswith(str(aqui)))
print(importlib.util.find_spec("modulo_inexistente"))
```

```output
True
json
False
None
```

```notes
6 = "A pasta do script é a primeira entrada."
7 = "`find_spec` percorre a mesma lista sem executar nada."
10 = "Um nome que ninguém fornece dá `None`."
```

## random.py

```python
import random

print(random.randint(1, 6))
```

```output
Traceback (most recent call last):
  File "random.py", line 1, in <module>
    import random
  File "random.py", line 3, in <module>
    print(random.randint(1, 6))
          ^^^^^^^^^^^^^^
AttributeError: module 'random' has no attribute 'randint' (consider renaming 'random.py' since it has the same name as the standard library module named 'random' and prevents importing that standard library module)
```

```notes
1 = "Este arquivo é o próprio `random`, então ele importa a si mesmo, não o módulo padrão."
3 = "O nosso `random` não tem `randint`, porque ainda está rodando a linha 3."
```

## armadilha-nome-da-stdlib.py

{{quiz:c2-trap-1}}

# A guarda main

- `__name__` vale `"__main__"` no arquivo que você roda, e o nome do módulo quando ele é importado.
- `if __name__ == "__main__":` roda código só no primeiro caso.
- `python3 -m` executa um módulo pelo nome.

## ideia.md

```md
# A guarda main
- O Python define `__name__` em todo módulo. No arquivo que você executa, é o texto `"__main__"`. Num arquivo importado, é o nome do módulo.
- Um script que faz trabalho no nível de cima faz esse trabalho a cada import.
- Ponha o trabalho sob `if __name__ == "__main__":`. Importar o arquivo passa a dar as funções e nada mais.
- As definições (`def`, `class`, constantes) podem ficar no nível de cima, fora da guarda.
- `python3 -m nome` executa o módulo `nome` achado no caminho de busca, com `__name__` valendo `"__main__"`. Para um pacote, executa `nome/__main__.py`.
- Veja a documentação do Python, "__main__ — Top-level code environment".
```

```notes
2 = "O mesmo arquivo tem dois valores possíveis, conforme a forma de partida."
3 = "Uma ferramenta que importa seu arquivo para ler as funções também rodaria esse trabalho."
6 = "`-m` também põe a pasta atual no caminho de busca, não a pasta do arquivo."
```

## guarda.py

```python
def dobro(n):
    return n * 2


print("nome:", __name__)

if __name__ == "__main__":
    print(dobro(21))
```

```output
nome: __main__
42
```

```notes
5 = "Roda sempre, então mostra o `__name__`."
7 = "Só roda quando este arquivo é o programa."
```

## reuso.py

```python
import runpy


def dobro(n):
    return n * 2


print("nome:", __name__)

if __name__ == "__main__":
    print(dobro(21))
    copia = runpy.run_path(__file__, run_name="como_biblioteca")
    print(copia["dobro"](5))
```

```output
nome: __main__
42
nome: como_biblioteca
10
```

```notes
12 = "Roda o mesmo arquivo de novo sob outro nome, como um import faria."
13 = "A segunda execução imprimiu só `nome:`, porque a guarda ficou fechada. Ela devolve seus nomes num dict."
```

## executar_modulo.sh

```bash
python3 guarda.py
python3 -m guarda
python3 -m http.server 8000
```

```notes
2 = "O mesmo arquivo pelo nome do módulo. O `__name__` também é `__main__` aqui."
3 = "Um módulo padrão feito para ser executado com `-m`."
```

## armadilha-sem-guarda.py

{{quiz:c3-trap-1}}

## incidente-import-roda.log

{{quiz:c3-incident-1}}

# Pacotes e ciclos

- Uma pasta com `__init__.py` é um pacote, e os módulos dela são `pacote.modulo`.
- `from .nome import x` é um import relativo dentro de um pacote.
- Dois módulos que se importam podem falhar no meio.

## ideia.md

```md
# Pacotes e ciclos
- Um pacote é uma pasta de módulos, em geral com um `__init__.py` que roda em `import pacote`.
- Dentro de um pacote, `from .itens import Espada` é um import relativo: `.` quer dizer "este pacote".
- `__all__` é uma lista de nomes. `from pacote import *` liga só esses. Sem ela, liga todo nome público.
- Prefira imports explícitos ao `import *`.
- Se `a` importa `b` e `b` importa `a`, um dos dois é lido pela metade, e um nome de que ele precisa pode não existir ainda.
- Corrija um ciclo movendo a parte comum para um terceiro módulo, ou importando dentro da função que precisa.
- Veja a documentação do Python, "Modules" (a seção sobre pacotes).
```

```notes
3 = "Imports relativos só funcionam dentro de um pacote."
4 = "Sem `__all__`, todo nome que não começa com `_` é exportado."
6 = "O Python lê o primeiro módulo até a linha do import, e para ali."
```


## pacotes.py

```python
import json
import json.decoder

print(json.__package__, json.decoder.__package__)
print(hasattr(json, "__path__"))
print(hasattr(json.decoder, "__path__"))
print(sorted(json.__all__))
```

```output
json json
True
False
['JSONDecodeError', 'JSONDecoder', 'JSONEncoder', 'dump', 'dumps', 'load', 'loads']
```

```notes
2 = "Importar um submódulo também carrega o pacote dele primeiro."
5 = "Só um pacote tem `__path__`: é uma pasta de módulos."
7 = "`import *` em `json` ligaria exatamente estes nomes."
```

## pacote.txt

```text
# esquema ilustrativo, nao executado
jogo/
    __init__.py
    itens.py
    combate.py
    __main__.py

# jogo/__init__.py
from .itens import Espada, Pocao
__all__ = ["Espada", "Pocao"]

# jogo/combate.py
from .itens import Espada
from jogo.itens import Pocao

# em outro lugar
from jogo import *
```

```notes
2 = "A pasta `jogo` é o pacote."
9 = "Roda em `import jogo`, e reexporta dois nomes."
13 = "Relativo: um módulo irmão."
14 = "Absoluto: o mesmo módulo, pelo caminho completo."
17 = "Liga só os dois nomes de `__all__`."
```

## incidente-ciclo.log

{{quiz:c4-incident-1}}

# Extra: imports preguiçosos e a partida

- O Python 3.15 traz `lazy import nome`, que carrega o módulo no primeiro uso.
- A partida paga todo import de nível de cima.
- `-X importtime` mostra o custo de cada import.

## ideia.md

```md
# Imports preguiçosos e a partida
- Um import normal de nível de cima roda na partida. Um programa que importa muitos módulos pesados parte devagar, mesmo que uma execução use poucos deles.
- O Python 3.15 traz `lazy import json` (PEP 810). O nome é ligado na hora, mas o módulo só carrega no primeiro uso.
- Até esse primeiro uso, o módulo não está em `sys.modules`.
- O import preguiçoso serve a uma ferramenta de linha de comando com comandos raros. Não é motivo para espalhar imports pelo código.
- Para achar os lentos, rode `python3 -X importtime arquivo.py` e leia quais imports demoram mais.
- Veja a PEP 810, "Explicit lazy imports".
```

```notes
3 = "A sintaxe é nova no 3.15. Versões antigas dão `SyntaxError`."
6 = "Leia o relatório primeiro: otimize só os imports que custam."
```

## import_preguicoso.py

```python
import sys

lazy import json

print("json" in sys.modules)
print(json.dumps({"a": 1}))
print("json" in sys.modules)
```

```output
False
{"a": 1}
True
```

```notes
3 = "Liga `json` agora, sem carregar nada ainda."
5 = "Ainda não carregado."
6 = "Primeiro uso: o módulo carrega aqui."
```

## tempo_de_import.sh

```bash
python3 -X importtime app.py 2> imports.txt
sort -t'|' -k2 -n imports.txt | tail -5
```

```notes
1 = "O relatório vai para o stderr, então é salvo em um arquivo."
2 = "Ordenado por microssegundos acumulados: as últimas linhas são as mais caras."
```

## incidente-partida-lenta.log

{{quiz:c5-incident-1}}
