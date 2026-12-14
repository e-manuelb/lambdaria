+++
title = "Modelando erros"
npc = "Mestre Percival Contratempo"
hello = [
  "Entre, cuidado com o chão. Cada mancha nele é um erro que alguém nunca batizou.",
  "Hoje você aprende a dar à sua falha uma família própria, a distinguir uma promessa quebrada de um simples bug, a relatar várias falhas de uma vez e a escrevê-las no log de um jeito que ainda dê para ler às três da manhã.",
]
after = "Bem modelado. Dê a cada falha um nome e uma família, relate todas e não só a primeira, e nunca deixe um segredo viajar dentro de uma mensagem."

[techniques.domain-exception-hierarchy]
name = "Uma hierarquia de exceções de domínio"
desc = "Derive todo erro do seu programa de uma classe base sua, com uma subclasse para cada tipo de falha. Quem chama pode capturar um caso só, ou a família inteira pela classe base."

[techniques.except-star-for-groups]
name = "`except*` para grupos de falhas"
desc = "Quando várias tarefas falham juntas, embrulhe os erros num `ExceptionGroup`. Cada cláusula `except*` trata os erros do seu tipo, e o que nenhuma cláusula pega segue subindo."

[techniques.logger-exception-keeps-traceback]
name = "`logger.exception` guarda o traceback"
desc = "Dentro de um bloco `except`, chame `logger.exception(...)`. O log recebe a mensagem e o traceback completo, enquanto `str(erro)` sozinho guarda só um texto curto, sem o tipo nem o lugar."

[techniques.no-secrets-in-error-messages]
name = "Sem segredos em mensagens de erro"
desc = "Mensagens vão parar em logs, chamados e telas. Cite o usuário ou o host, nunca a senha, o token nem uma string de conexão que carregue uma."

+++

# Uma hierarquia de exceções de domínio

- Um erro de domínio quebra uma regra do seu programa.
- Uma classe base sua, uma subclasse para cada tipo de falha.
- Capturar a base captura a família inteira.

## ideia.md

```md
# Uma hierarquia de exceções de domínio
- Um erro de domínio é uma falha das regras do seu próprio programa, como um cais cheio. Dê a ele uma classe com o nome do problema.
- Comece com uma classe base, `class ErroDoPorto(Exception)`, e derive dela cada erro específico.
- `except NavioDesconhecido` captura essa classe e as suas subclasses. `except ErroDoPorto` captura todo erro do porto.
- O Python testa as cláusulas `except` de cima para baixo e roda a primeira que combina. Ponha a subclasse antes da base, ou ela nunca roda.
- Dados extras vão em atributos definidos no `__init__`, como `erro.nome`, para quem chama ler sem interpretar texto.
- Uma classe também pode herdar de um tipo embutido, como em `class TonelagemInvalida(ErroDoPorto, ValueError)`. O código escrito para `ValueError` continua a capturá-la.
- Veja a documentação do Python, "Built-in Exceptions".
```

```notes
3 = "Uma classe base: a raiz da família."
5 = "A ordem das cláusulas decide qual delas roda."
6 = "O atributo viaja junto com o erro."
7 = "Dois pais: um erro do porto e um `ValueError`."
```

## porto.py

```python
class ErroDoPorto(Exception):
    pass


class NavioDesconhecido(ErroDoPorto):
    def __init__(self, nome: str) -> None:
        super().__init__(f"nenhum navio chamado {nome!r}")
        self.nome = nome


class CaisCheio(ErroDoPorto):
    pass


LIVRES = {"gaivota": 1, "pardal": 0}


def atracar(navio: str) -> str:
    if navio not in LIVRES:
        raise NavioDesconhecido(navio)
    if LIVRES[navio] == 0:
        raise CaisCheio(f"{navio} precisa esperar")
    return f"{navio} atracou"


for navio in ["gaivota", "pardal", "falcao"]:
    try:
        print(atracar(navio))
    except NavioDesconhecido as erro:
        print("desconhecido:", erro.nome)
    except ErroDoPorto as erro:
        print("porto:", type(erro).__name__, erro)
print(CaisCheio.__base__.__name__, issubclass(CaisCheio, Exception))
```

```output
gaivota atracou
porto: CaisCheio pardal precisa esperar
desconhecido: falcao
ErroDoPorto True
```

```notes
1 = "A classe base do porto."
5 = "Uma subclasse que também guarda o nome do navio."
8 = "O atributo que quem chama pode ler."
20 = "Um erro de domínio: a regra do próprio porto."
29 = "A cláusula específica vem primeiro."
31 = "A classe base pega qualquer outro erro do porto."
```

## tonelagem.py

```python
class ErroDoPorto(Exception):
    pass


class TonelagemInvalida(ErroDoPorto, ValueError):
    pass


def carregar(tons: int) -> int:
    if tons <= 0:
        raise TonelagemInvalida(f"a tonelagem deve ser positiva, veio {tons}")
    return tons


for tipo in (ValueError, ErroDoPorto, KeyError):
    try:
        carregar(0)
    except tipo as erro:
        print(tipo.__name__, "pegou", type(erro).__name__)
    except Exception:
        print(tipo.__name__, "nao pegou")
print([c.__name__ for c in TonelagemInvalida.__mro__])
```

```output
ValueError pegou TonelagemInvalida
ErroDoPorto pegou TonelagemInvalida
KeyError nao pegou
['TonelagemInvalida', 'ErroDoPorto', 'ValueError', 'Exception', 'BaseException', 'object']
```

```notes
5 = "Dois pais numa classe só."
15 = "Cada volta do laço captura por uma classe diferente."
20 = "`KeyError` não é um dos pais, então não pega."
22 = "A classe e seus pais, do mais próximo ao mais distante."
```

## incidente_ordem.log

{{quiz:c1-incident-1}}

# Erros de domínio e bugs

- Um erro de domínio é uma falha esperada. Um bug é um erro no código.
- Lance uma exceção quando quem chama precisa reagir. Devolva `None` ou um resultado para um "nada" normal.
- Nunca esconda um bug atrás de um valor de retorno.

## ideia.md

```md
# Erros de domínio e bugs
- Um erro de domínio é algo que o programa espera que possa acontecer: entrada ruim, um registro que não existe. Um bug é um erro no código: um typo, um tipo errado, um `None` usado como número.
- Lance uma exceção quando quem chama não pode seguir em frente e precisa reagir, como um navio que não existe.
- Devolva `None` quando "não há nada" é uma resposta normal, como faz `dict.get`. O tipo avisa: `int | None`.
- Devolva um pequeno objeto de resultado quando quem chama precisa do motivo. Uma dataclass congelada para o sucesso, outra para a falha, lidas com `match`.
- Nunca sinalize uma falha com um valor que parece dado, como `-1` ou uma string vazia.
- Não capture um bug para escondê-lo. Um `TypeError` do seu próprio código deve chegar a um traceback, não virar um `return None` silencioso.
- Veja a documentação do Python, "Errors and Exceptions".
```

```notes
3 = "Uma exceção interrompe. Quem chama tem que lidar com ela."
4 = "O tipo de retorno faz parte do contrato."
5 = "O motivo viaja junto com a falha."
6 = "Um número sentinela entra nas somas."
```

## cupom.py

```python
CUPONS = {"PRIMAVERA": 10}


def achar_cupom(codigo: str) -> int | None:
    return CUPONS.get(codigo)


def total(preco: int, codigo: str) -> int:
    return preco - achar_cupom(codigo)


print(total(50, "PRIMAVERA"))
print(total(50, "INVERNO"))
```

```output
40
Traceback (most recent call last):
  File "cupom.py", line 13, in <module>
    print(total(50, "INVERNO"))
          ~~~~~^^^^^^^^^^^^^^^
  File "cupom.py", line 9, in total
    return preco - achar_cupom(codigo)
           ~~~~~~^~~~~~~~~~~~~~~~~~~~~
TypeError: unsupported operand type(s) for -: 'int' and 'NoneType'
```

```notes
4 = "O tipo avisa que `None` é possível."
5 = "`get` devolve `None` para um código que não existe."
9 = "Quem chama esqueceu o caso `None`: um bug."
13 = "O erro aparece aqui, longe da causa."
```

## idade.py

```python
from dataclasses import dataclass


@dataclass(frozen=True)
class Ok:
    valor: int


@dataclass(frozen=True)
class Falhou:
    motivo: str


def ler_idade(texto: str) -> Ok | Falhou:
    if not texto.isdigit():
        return Falhou(f"{texto!r} nao e um numero")
    return Ok(int(texto))


for texto in ["42", "4x", ""]:
    match ler_idade(texto):
        case Ok(valor=idade):
            print("idade", idade)
        case Falhou(motivo=porque):
            print("pulou:", porque)
```

```output
idade 42
pulou: '4x' nao e um numero
pulou: '' nao e um numero
```

```notes
5 = "Uma dataclass congelada para o sucesso."
10 = "Outra para a falha, com o motivo."
14 = "O tipo de retorno nomeia os dois resultados."
21 = "O `match` lê o que voltou."
```

## armadilha_sentinela.py

{{quiz:c2-trap-1}}

# ExceptionGroup, except* e add_note

- Um `ExceptionGroup` guarda vários erros de uma vez.
- Cada cláusula `except*` pega os erros do seu tipo.
- `add_note` anexa uma linha a um erro.

## ideia.md

```md
# ExceptionGroup, except* e add_note
- `ExceptionGroup("mensagem", [erro1, erro2])` embrulha vários erros num só. Use quando muitas tarefas falham juntas e cada falha importa.
- `grupo.exceptions` é a tupla dos erros de dentro.
- `except* ValueError` pega os `ValueError` de um grupo. Toda cláusula `except*` que combina com algo roda, não só a primeira.
- Um erro que nenhuma cláusula pega fica num grupo novo, lançado de novo depois das cláusulas.
- `except*` e um `except` comum não podem se misturar num mesmo `try`: é um `SyntaxError`.
- `erro.add_note("texto")` anexa uma linha a um erro. O traceback a imprime embaixo da mensagem.
- Veja a documentação do Python, "Built-in Exceptions", a PEP 654, Exception Groups and except*, e a PEP 678, Enriching Exceptions with Notes.
```

```notes
3 = "Os erros de dentro são uma tupla comum."
4 = "Cada cláusula vê só os seus erros."
5 = "Ninguém o pega, então ele segue subindo."
7 = "A nota acompanha o erro até o traceback."
```

## lote.py

```python
def enviar(nome: str) -> None:
    if nome.endswith(".tmp"):
        raise ValueError(f"{nome}: arquivo temporario")
    if nome.startswith("x"):
        raise PermissionError(f"{nome}: negado")


falhas = []
for nome in ["a.txt", "b.tmp", "xis.txt", "c.tmp"]:
    try:
        enviar(nome)
    except Exception as erro:
        falhas.append(erro)

try:
    raise ExceptionGroup("lote de envio", falhas)
except* ValueError as grupo:
    print("invalidos:", [str(e) for e in grupo.exceptions])
except* PermissionError as grupo:
    print("negados:", len(grupo.exceptions))
```

```output
invalidos: ['b.tmp: arquivo temporario', 'c.tmp: arquivo temporario']
negados: 1
```

```notes
8 = "Junte os erros em vez de parar no primeiro."
16 = "Um grupo com todos eles."
17 = "Pega os dois `ValueError` juntos."
19 = "Pega o `PermissionError`. As duas cláusulas rodaram."
```

## notas.py

```python
def ler(linha: str) -> int:
    try:
        return int(linha)
    except ValueError as erro:
        erro.add_note(f"ao ler {linha!r}")
        raise


erros = []
for linha in ["7", "x", "9y"]:
    try:
        ler(linha)
    except ValueError as erro:
        erros.append(erro)

raise ExceptionGroup("configuracao", erros)
```

```output
  + Exception Group Traceback (most recent call last):
  |   File "notas.py", line 16, in <module>
  |     raise ExceptionGroup("configuracao", erros)
  | ExceptionGroup: configuracao (2 sub-exceptions)
  +-+---------------- 1 ----------------
    | Traceback (most recent call last):
    |   File "notas.py", line 12, in <module>
    |     ler(linha)
    |     ~~~^^^^^^^
    |   File "notas.py", line 3, in ler
    |     return int(linha)
    | ValueError: invalid literal for int() with base 10: 'x'
    | ao ler 'x'
    +---------------- 2 ----------------
    | Traceback (most recent call last):
    |   File "notas.py", line 12, in <module>
    |     ler(linha)
    |     ~~~^^^^^^^
    |   File "notas.py", line 3, in ler
    |     return int(linha)
    | ValueError: invalid literal for int() with base 10: '9y'
    | ao ler '9y'
    +------------------------------------
```

```notes
5 = "A nota registra qual entrada estava sendo lida."
6 = "Um `raise` sozinho mantém o mesmo erro."
16 = "Ninguém captura o grupo: todo erro é impresso, cada um com a sua nota."
```

## incidente_grupo.log

{{quiz:c3-incident-1}}

# Registrando exceções no log

- `logger.exception` registra a mensagem e o traceback.
- Chame-o dentro de um bloco `except`.
- Uma mensagem nunca pode carregar um segredo.

## ideia.md

```md
# Registrando exceções no log
- Um logger escreve registros: `log.info`, `log.warning`, `log.error`. Um registro abaixo do nível configurado é descartado.
- `log.exception("texto")` é `log.error` mais o traceback do erro que está sendo tratado. Chame-o dentro de um bloco `except`.
- Fora de um bloco `except` não há nada a anexar, e o log mostra `NoneType: None`.
- `log.error("falhou: %s", erro)` guarda só o texto do erro. O tipo e o lugar se perdem.
- Passe os valores como argumentos com `%s`, não numa f-string. O texto só é montado se o registro for mantido.
- Uma mensagem viaja para logs, chamados e telas. Nunca ponha nela uma senha, um token ou uma string de conexão. Cite o usuário ou o host.
- Veja a documentação do Python, "logging", e "Logging HOWTO".
```

```notes
3 = "Mesmo nível de `error`, com o traceback anexado."
4 = "`NoneType: None` quer dizer: nenhum erro estava sendo tratado."
5 = "O texto de um `KeyError` é só a chave que faltou."
7 = "O log é lido por muita gente e guardado por muito tempo."
```

## relatorio.py

```python
import logging
import sys

logging.basicConfig(stream=sys.stdout, format="%(levelname)s %(message)s")
log = logging.getLogger("forja")


def fundir(minerio: str) -> int:
    raise ValueError(f"minerio ruim {minerio!r}")


try:
    fundir("estanho")
except ValueError as erro:
    log.error("fundicao falhou: %s", erro)

try:
    fundir("estanho")
except ValueError:
    log.exception("fundicao falhou")
sys.exit(1)
```

```output
ERROR fundicao falhou: minerio ruim 'estanho'
ERROR fundicao falhou
Traceback (most recent call last):
  File "relatorio.py", line 18, in <module>
    fundir("estanho")
    ~~~~~~^^^^^^^^^^^
  File "relatorio.py", line 9, in fundir
    raise ValueError(f"minerio ruim {minerio!r}")
ValueError: minerio ruim 'estanho'
```

```notes
4 = "O log vai para a saída padrão, com um formato próprio."
15 = "Só o texto: sem tipo, sem linha."
20 = "O traceback, com a linha que lançou o erro."
21 = "O programa termina com status 1, como um job que falhou."
```

## niveis.py

```python
import logging
import sys

logging.basicConfig(
    stream=sys.stdout,
    format="%(levelname)s:%(name)s:%(message)s",
    level=logging.WARNING,
)
log = logging.getLogger("forja.fornalha")

log.info("aquecendo")
log.warning("pouco carvao: %d%%", 12)
log.exception("nada foi capturado")
print(log.parent.name, log.isEnabledFor(logging.INFO))
```

```output
WARNING:forja.fornalha:pouco carvao: 12%
ERROR:forja.fornalha:nada foi capturado
NoneType: None
root False
```

```notes
7 = "Registros abaixo de `WARNING` são descartados."
11 = "Descartado: `INFO` está abaixo do nível."
12 = "O `%d` pega o valor do argumento."
13 = "Nenhum erro está sendo tratado aqui."
```

## armadilha_senha.py

{{quiz:c4-trap-1}}

## incidente_texto.log

{{quiz:c4-incident-1}}

# Extra: avisos e erros coletados

- `warnings.warn` anuncia uma descontinuação, e o programa segue.
- Colete todos os problemas de uma entrada e relate-os juntos.

## ideia.md

```md
# Extra: avisos e erros coletados
- `warnings.warn(msg, DeprecationWarning, stacklevel=2)` avisa quem chama que uma função vai sair. Com `stacklevel=2` o aviso aponta a linha de quem chamou.
- Um aviso não é um erro: o programa segue. Rodar com `python3 -W error` transforma avisos em exceções, o que serve para testes.
- Código que confere uma entrada não deve parar no primeiro problema. Ponha cada problema numa lista e relate todos juntos.
- Devolva a lista, ou lance uma só vez no fim um `ExceptionGroup` com os problemas.
- Compare: a ferramenta de conteúdo em Rust do Lambdaria enche um `Vec<ContentError>` em `load_tree` (`crates/content/src/lesson.rs`, `crates/content/src/error.rs`) e relata todos os problemas da árvore numa execução só.
- Veja a documentação do Python, "warnings".
```

```notes
2 = "A linha de quem chamou é a que precisa mudar."
4 = "A pessoa corrige tudo de uma vez."
```

## antigo.py

```python
import warnings


def soma_antiga(itens: list[int]) -> int:
    warnings.warn("soma_antiga esta obsoleta, use sum", DeprecationWarning, stacklevel=2)
    return sum(itens)


with warnings.catch_warnings(record=True) as capturados:
    warnings.simplefilter("always")
    print(soma_antiga([1, 2, 3]))
aviso = capturados[0]
print(aviso.category.__name__, aviso.message, aviso.lineno)
```

```output
6
DeprecationWarning soma_antiga esta obsoleta, use sum 11
```

```notes
5 = "Um `DeprecationWarning`, atribuído a quem chamou."
9 = "Grava os avisos em vez de imprimi-los."
10 = "Sem `always`, um aviso repetido aparece uma vez só."
11 = "A chamada está na linha 11: o aviso culpa esta linha, não a função."
```

## formulario.py

```python
def conferir(ficha: dict[str, str]) -> list[str]:
    problemas = []
    if not ficha.get("nome"):
        problemas.append("o nome esta vazio")
    if not ficha.get("idade", "").isdigit():
        problemas.append("a idade nao e um numero")
    if "@" not in ficha.get("email", ""):
        problemas.append("o email nao tem @")
    return problemas


for ficha in [{"nome": "Ana", "idade": "31", "email": "a@x.org"}, {"idade": "x"}]:
    problemas = conferir(ficha)
    print(len(problemas), problemas)
```

```output
0 []
3 ['o nome esta vazio', 'a idade nao e um numero', 'o email nao tem @']
```

```notes
2 = "Uma lista para todos os problemas."
9 = "Todos os problemas voltam juntos."
```

## incidente_formulario.log

{{quiz:c5-incident-1}}
