+++
title = "Ambientes, pacotes e locks"
npc = "Mestra Odete Bragança"
hello = [
  "Entre, mas limpe as botas. Cada projeto nesta oficina tem sua própria bancada, e ferramenta de um não vai parar na gaveta do outro.",
  "Hoje você aprende a criar um ambiente, a declarar o que o projeto precisa, a travar versões com hashes e a desconfiar de um nome quase certo.",
]
after = "Bancada limpa. Um ambiente por projeto, versões exatas no que você implanta e um lock com hashes, para que amanhã instale o mesmo que hoje."

[techniques.one-environment-per-project]
name = "Um ambiente por projeto"
desc = "Crie um `.venv` para cada projeto e instale só nele. Os pacotes de um projeto não atualizam nem quebram os de outro, e o Python do sistema fica intacto."

[techniques.lock-with-hashes]
name = "Travar com hashes"
desc = "Faça commit de um lock que registra cada pacote, a versão exata e o SHA-256 dos arquivos. A instalação recusa um arquivo que mudou."

[techniques.exact-versions-for-applications]
name = "Versões exatas em aplicações"
desc = "Uma aplicação implantada instala versões exatas, vindas do lock. Faixas ficam no `pyproject.toml`, e a atualização vira uma mudança revisada, nunca uma surpresa."
+++

# Ambientes virtuais

- Um ambiente virtual é uma pasta com seus próprios pacotes.
- Instalar no Python do sistema mistura projetos e pode quebrar o sistema.
- `sys.prefix` diferente de `sys.base_prefix` indica um ambiente.

## ideia.md

```md
# Ambientes virtuais
- `python3 -m venv .venv` cria um ambiente virtual: uma pasta com um Python e um `site-packages` próprios, onde os pacotes instalados ficam.
- `source .venv/bin/activate` põe o `bin` do ambiente na frente do `PATH`. Ativar é conveniência: chamar `.venv/bin/python3` direto dá o mesmo.
- O `pip` é o instalador de pacotes do Python. Sem ambiente, ele escreve num lugar que todos os projetos dividem.
- Muitos sistemas marcam o Python deles como `externally-managed` (PEP 668). Ali o `pip install` para com um erro, para não quebrar ferramentas do sistema.
- `ensurepip` instala o `pip` num Python que já existe, e `sysconfig` mostra a configuração da instalação; nenhum dos dois cria ambiente.
- O `.venv` é descartável. Não vai para o git: recrie-o a partir do que o projeto declara.
- Veja a documentação do Python, "Virtual Environments and Packages", e a PEP 668.
```

```notes
2 = "Um comando, uma pasta por projeto."
3 = "Ativar só muda o `PATH`."
5 = "O sistema protege o próprio Python."
```

## checar_venv.py

```python
import sys


def em_ambiente_virtual() -> bool:
    return sys.prefix != sys.base_prefix


print("ambiente virtual:", em_ambiente_virtual())
print("versao:", f"{sys.version_info.major}.{sys.version_info.minor}")
```

```output
ambiente virtual: True
versao: 3.15
```

```notes
5 = "Num ambiente, `sys.prefix` é a pasta `.venv`; `base_prefix` é o interpretador de origem."
```

## criar_ambiente.sh

```bash
python3 -m venv .venv
source .venv/bin/activate
python3 -m pip install "pytest==9.2.0"
deactivate
```

```notes
3 = "`python3 -m pip` instala exatamente para aquele interpretador."
4 = "Restaura o `PATH` anterior."
```

## incidente_ambiente_dividido.log

{{quiz:c1-incident-1}}

# O pyproject.toml

- O `pyproject.toml` descreve o projeto num só arquivo (PEP 621).
- O `[build-system]` diz quem empacota; grupos de dependências separam ferramentas de desenvolvimento.
- `requires-python` e `dependencies` são o contrato.

## ideia.md

```md
# pyproject.toml
- A tabela `[project]` (PEP 621) guarda `name`, `version`, `requires-python` e `dependencies`.
- Em `dependencies` vão faixas, como `httpx>=0.29,<0.30`: o mínimo que funciona e um teto antes da próxima versão que pode quebrar.
- `[build-system]` escolhe o backend de build, como `hatchling`, que transforma o código num pacote instalável.
- `[dependency-groups]` (PEP 735) lista o que só o desenvolvimento usa, como testes e lint. Esses grupos não entram nos metadados do pacote publicado.
- `[project.scripts]` cria um comando: `nome = "modulo:funcao"`.
- `uv add httpx` edita o arquivo e o lock juntos; `uv add --dev pytest` usa o grupo `dev`.
- Veja o Python Packaging User Guide, "Writing your pyproject.toml".
```

```notes
2 = "A tabela padrão de metadados."
3 = "Faixas aqui, versões exatas no lock."
5 = "Ferramentas de desenvolvimento não chegam ao usuário."
```

## pyproject.toml

```toml
[project]
name = "loja"
version = "1.2.0"
requires-python = ">=3.15"
dependencies = ["httpx>=0.29,<0.30"]

[project.scripts]
loja = "loja.cli:main"

[dependency-groups]
dev = ["pytest>=9", "ruff>=0.17"]

[build-system]
requires = ["hatchling"]
build-backend = "hatchling.build"
```

```notes
4 = "Os interpretadores que o projeto aceita."
8 = "Instalar cria o comando `loja`, que chama `main`."
11 = "Um grupo, fora do pacote."
15 = "Quem constrói o wheel."
```

## ler_projeto.py

```python
import tomllib

TEXTO = """
[project]
name = "loja"
requires-python = ">=3.15"
dependencies = ["httpx>=0.29,<0.30"]

[dependency-groups]
dev = ["pytest>=9"]
"""

dados = tomllib.loads(TEXTO)
print(dados["project"]["name"])
print(dados["project"]["dependencies"])
print(sorted(dados["dependency-groups"]))
```

```output
loja
['httpx>=0.29,<0.30']
['dev']
```

```notes
1 = "A biblioteca padrão lê TOML."
16 = "Cada chave da tabela é um grupo."
```

# Locks com hashes

- Faixas dizem o que é aceito; o lock diz o que foi escolhido.
- O lock guarda versões exatas e hashes de todos os pacotes, inclusive os indiretos.
- Aplicações implantam o lock.

## ideia.md

```md
# Locks com hashes
- Um lock registra, para cada pacote, inclusive os que vieram de carona, a versão exata e o SHA-256 de cada arquivo.
- `uv lock` gera o `uv.lock`. `uv sync --locked` instala o que ele diz e falha se o lock não bate mais com o `pyproject.toml`.
- O `pylock.toml` (PEP 751) é o formato padrão de lock; `uv export --format pylock.toml` o escreve.
- `pip install --require-hashes -r requirements.txt` exige todo pacote com `==` e hash, inclusive os indiretos. Não é `--require-virtualenv`, que só recusa instalar fora de um ambiente.
- Aplicação implantada usa versões exatas. Biblioteca publica faixas, para não brigar com quem a instala.
- Atualizar é um commit: mude o lock, rode os testes, revise o diff.
- No Lambdaria, o `Cargo.toml` da raiz tem faixas e o `Cargo.lock` trava a escolha (ADR 001); os pins Python ficam em `crates/content/data/python-examples/`.
- Veja a documentação do uv, "Locking and syncing", a do pip, "Secure installs", e a PEP 751.
```

```notes
2 = "Versões e hashes, para todos."
3 = "Um lock velho é erro, não atualização silenciosa."
5 = "Um hash que falta para a instalação."
6 = "Aplicações e bibliotecas diferem."
```

## versoes.py

```python
from importlib.metadata import PackageNotFoundError, version

for nome in ("pytest", "pluggy", "inexistente-pacote"):
    try:
        print(nome, version(nome))
    except PackageNotFoundError:
        print(nome, "nao instalado")
```

```output
pytest 9.2.0
pluggy 1.7.0
inexistente-pacote nao instalado
```

```notes
5 = "Lê a versão instalada de fato neste ambiente."
3 = "`pluggy` veio junto com o `pytest`; o lock também o registra."
```

## comandos_lock.sh

```bash
uv lock
uv sync --locked
uv export --format requirements.txt -o requirements.txt
python3 -m pip install --require-hashes -r requirements.txt
```

```notes
2 = "No CI: falhe se o lock estiver velho."
3 = "Escreve versões fixas com hashes para o pip."
```

## requirements.txt

{{quiz:c3-trap-1}}

## incidente_versao_nova.log

{{quiz:c3-incident-1}}

# Pontos de entrada e scripts

- `python3 -m modulo` executa um módulo pelo nome.
- Um script pode declarar as próprias dependências em comentários (PEP 723).
- `uv run` cria o ambiente do script.

## ideia.md

```md
# Pontos de entrada e scripts
- `python3 -m http.server` executa um módulo achado pelo interpretador. Com `-m`, a ferramenta roda no Python que você escolheu. Não confunda com `-c`, que executa o texto dado, nem com `-W error`, que transforma avisos em erros.
- Um pacote pode ter `__main__.py`, que roda com `python3 -m pacote`.
- Um script de um arquivo pode declarar o que precisa num bloco de comentários entre `# /// script` e `# ///` (PEP 723): `requires-python` e `dependencies`.
- Para o `python3`, o bloco é só comentário. Ferramentas como `uv run` leem o bloco e montam um ambiente para o script.
- `uv add --script relatorio.py httpx` escreve a dependência no bloco.
- Veja a PEP 723, "Inline script metadata".
```

```notes
2 = "`-m` escolhe o interpretador que roda a ferramenta."
5 = "O Python puro o ignora."
```

## relatorio.py

```python
# /// script
# requires-python = ">=3.15"
# dependencies = ["httpx>=0.29,<0.30"]
# ///
import tomllib
from pathlib import Path

linhas = Path(__file__).read_text().splitlines()
inicio = linhas.index("# /// script") + 1
fim = linhas.index("# ///")
bloco = "\n".join(linha.removeprefix("# ") for linha in linhas[inicio:fim])
meta = tomllib.loads(bloco)
print(meta["requires-python"])
print(meta["dependencies"])
```

```output
>=3.15
['httpx>=0.29,<0.30']
```

```notes
1 = "O bloco começa aqui; a ferramenta procura esta linha."
11 = "Sem o `# `, o bloco é TOML puro."
```

## incidente_script_no_cron.log

{{quiz:c4-incident-1}}

## rodar_script.sh

```bash
uv run relatorio.py
uv add --script relatorio.py rich
python3 -m venv --help
```

```notes
1 = "Monta um ambiente a partir do bloco e roda o script."
3 = "Qualquer módulo com linha de comando roda assim."
```

# Extra: wheels e cadeia de suprimentos

- Um wheel é um pacote pronto; um sdist é o código-fonte, que precisa ser construído.
- Construir um sdist executa código.
- Nomes parecidos e arquivos trocados são riscos reais.

## ideia.md

```md
# Wheels e cadeia de suprimentos
- Um wheel (`.whl`) já vem construído: instalar é copiar arquivos. O nome diz para quais Python e plataforma ele serve.
- Um sdist (`.tar.gz`) é o código-fonte. Instalá-lo roda o backend de build, ou seja, código do pacote na sua máquina.
- Typosquatting: alguém publica um nome parecido com um popular, esperando um erro de digitação. Confira o nome antes de adicionar.
- O hash no lock garante que o arquivo é o mesmo que foi travado. Não garante que o pacote é honesto: isso é revisão de quem entra.
- `pip install --only-binary :all:` recusa sdists.
- `--index-url` troca o índice padrão por outro.
- `--extra-index-url` soma um índice ao PyPI, e o `pip` pega a maior versão entre todos. Um estranho pode publicar no PyPI o nome do seu pacote interno (confusão de dependências).
- Veja a documentação do pip, "Secure installs".
```

```notes
3 = "Instalar pode executar código."
5 = "Mesmos bytes, não provado bom."
```

## nome_wheel.py

```python
arquivo = "loja_util-1.4.0-py3-none-any.whl"
nome, versao, python, abi, plataforma = arquivo.removesuffix(".whl").split("-")
print(nome, versao)
print(python, abi, plataforma)
print("serve em qualquer sistema:", plataforma == "any")
```

```output
loja_util 1.4.0
py3 none any
serve em qualquer sistema: True
```

```notes
2 = "Cinco partes: nome, versão, tag de Python, de ABI e de plataforma."
5 = "Python puro: nada compilado."
```

## conferir_hash.py

```python
import hashlib

original = b"conteudo do pacote"
travado = hashlib.sha256(original).hexdigest()

for recebido in (b"conteudo do pacote", b"conteudo do pacote!"):
    confere = hashlib.sha256(recebido).hexdigest() == travado
    print(len(recebido), "ok" if confere else "RECUSADO")
```

```output
18 ok
19 RECUSADO
```

```notes
4 = "O valor que o lock guarda."
7 = "Um byte a mais dá outro hash."
```

## instalar_interno.sh

{{quiz:c5-trap-1}}

## incidente_nome_parecido.log

{{quiz:c5-incident-1}}
