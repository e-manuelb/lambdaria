+++
title = "SQLAlchemy e Postgres"
npc = "Mestre Anselmo Registro"
hello = [
  "Sente-se. O arquivo atrás de mim guarda cada jogador, cada compra e cada pontuação. Uma consulta descuidada e a estante inteira vai ao chão.",
  "Hoje você conversa com um Postgres de verdade pelo Python: parâmetros que não viram comandos, transações que mantêm as contas em dia e consultas que não se multiplicam pelas suas costas.",
]
after = "Bem arquivado. Vincule cada valor, mantenha cada caso de uso numa transação e carregue as linhas relacionadas em poucas consultas, não numa por linha."

[techniques.bind-never-format-sql]
name = "Vincule valores, nunca formate SQL"
desc = "Escreva `text(\"... where nome = :nome\")` e passe os valores num dict. O driver os envia separados do comando. Montar o texto com uma f-string deixa a entrada reescrever a sua consulta."

[techniques.one-transaction-per-use-case]
name = "Uma transação por caso de uso"
desc = "Faça todas as escritas de uma ação dentro de um único `with engine.begin()`. Se um passo falha, tudo volta atrás. Transações separadas deixam metade da ação gravada."

[techniques.selectinload-against-n-plus-one]
name = "`selectinload` contra o N+1"
desc = "Um laço que toca numa relação roda uma consulta por linha. Acrescente `.options(selectinload(Guilda.membros))` e as linhas relacionadas chegam numa consulta a mais, então a conta fica em dois."

+++

# Engine, conexões e parâmetros vinculados

- `create_engine` abre um pool de conexões com o Postgres.
- `text()` guarda um comando SQL com marcadores `:nome`.
- Os valores vão num dict, nunca dentro do texto SQL.

## ideia.md

```md
# Engine, conexões e parâmetros vinculados
- `engine = create_engine(url)` ainda não conecta. Ele guarda um pool de conexões que são abertas quando preciso.
- `with engine.begin() as conn:` dá uma conexão dentro de uma transação que confirma quando o bloco termina. `engine.connect()` serve para ler.
- `conn.execute(text("select ... where nome = :nome"), {"nome": valor})` roda um comando. O `:nome` é um marcador, e o dict fornece o valor.
- Com um marcador, o driver envia o comando e os valores separados, então o valor é sempre só um dado. Uma lista de dicts roda o comando uma vez por dict.
- `.all()` devolve as linhas, `.scalar_one()` devolve o único valor da única linha, e uma linha tem atributos: `linha.nome`.
- Nunca monte o comando com uma f-string ou com `+`. Veja a documentação do SQLAlchemy, "Working with Engines and Connections".
```

```notes
2 = "Ainda sem conexão: ela abre na primeira necessidade."
3 = "Begin quer dizer uma transação que confirma no fim."
4 = "O marcador e o dict viajam separados."
5 = "O valor não consegue mudar o formato do comando."
6 = "Uma linha dá as colunas como atributos."
```

## conexao.py

```python
import os

from sqlalchemy import create_engine, text

engine = create_engine(os.environ["DATABASE_URL"])

with engine.begin() as conn:
    conn.execute(text("create table jogadores (id serial primary key, nome text not null, pontos int not null)"))
    conn.execute(
        text("insert into jogadores (nome, pontos) values (:nome, :pontos)"),
        [{"nome": "ana", "pontos": 90}, {"nome": "bruno", "pontos": 75}],
    )

with engine.connect() as conn:
    total = conn.execute(text("select count(*) from jogadores")).scalar_one()
    linhas = conn.execute(text("select nome, pontos from jogadores order by pontos desc")).all()
print(total)
for linha in linhas:
    print(linha.nome, linha.pontos)
print(linhas[0])
```

```output
2
ana 90
bruno 75
('ana', 90)
```

```notes
5 = "A URL vem do ambiente, não do código."
7 = "Uma transação que confirma quando o bloco termina."
10 = "Dois marcadores, preenchidos pelos dicts."
11 = "Uma lista de dicts: um insert por dict."
14 = "Ler não precisa de commit."
15 = "Um valor de uma linha."
19 = "Uma linha tem atributos com nome."
20 = "Uma linha também aparece como tupla."
```

## vinculo.py

```python
import os

from sqlalchemy import create_engine, text

engine = create_engine(os.environ["DATABASE_URL"])
with engine.begin() as conn:
    conn.execute(text("create table herois (nome text)"))
    conn.execute(text("insert into herois values ('ana'), ('bruno')"))


def achar_formatado(conn, nome):
    sql = f"select nome from herois where nome = '{nome}' order by nome"
    return conn.execute(text(sql)).all()


def achar_vinculado(conn, nome):
    sql = "select nome from herois where nome = :nome order by nome"
    return conn.execute(text(sql), {"nome": nome}).all()


ataque = "zed' or '1'='1"
with engine.connect() as conn:
    print(achar_formatado(conn, "ana"))
    print(achar_formatado(conn, ataque))
    print(achar_vinculado(conn, ataque))
```

```output
[('ana',)]
[('ana',), ('bruno',)]
[]
```

```notes
12 = "O valor é colado no texto do comando."
17 = "O comando tem um marcador, e nenhum valor."
18 = "O valor vai à parte do texto."
21 = "Uma entrada que fecha a aspa e acrescenta uma condição."
23 = "A entrada honesta se comporta."
24 = "A entrada forjada reescreveu a consulta e devolveu todas as linhas."
25 = "Vinculado, o mesmo texto é só um nome que ninguém tem."
```

## armadilha_formato_sql.py

{{quiz:c1-trap-1}}

# Tabelas e select

- `Table` descreve uma tabela em Python.
- `select()` monta uma consulta por partes.
- Os valores nela continuam como parâmetros vinculados.

## ideia.md

```md
# Tabelas e select
- `Table("membros", metadata, Column(...), ...)` descreve uma tabela, e `metadata.create_all(engine)` cria as que faltam.
- `insert(membros)` com uma lista de dicts adiciona linhas, e `select(membros.c.nome)` lê colunas. O atributo `.c` guarda as colunas.
- `.where(membros.c.nivel >= 10)`, `.order_by(...)` e `.limit(n)` acrescentam cláusulas. Cada chamada devolve uma nova instrução, então dá para montar a consulta em etapas.
- Um valor em `.where` vira um parâmetro vinculado, então `str(instrucao)` mostra `:nivel_1` e não o número.
- `.join(...)`, `.group_by(...)` e `func.count(...)` cobrem os joins e os totais do SQL que você conhece das lições relacionais.
- Veja a documentação do SQLAlchemy, "SQL Expression Language Tutorial".
```

```notes
2 = "A tabela em Python espelha a tabela no Postgres."
3 = "A coleção `.c` é como você nomeia colunas."
4 = "Uma consulta é montada peça por peça."
5 = "A instrução guarda o valor à parte, como parâmetro."
```

## tabelas.py

```python
import os

from sqlalchemy import Column, ForeignKey, Integer, MetaData, String, Table, create_engine, insert, select

metadata = MetaData()
guildas = Table(
    "guildas",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("nome", String, nullable=False),
)
membros = Table(
    "membros",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("guilda_id", ForeignKey("guildas.id"), nullable=False),
    Column("nome", String, nullable=False),
    Column("nivel", Integer, nullable=False),
)

engine = create_engine(os.environ["DATABASE_URL"])
metadata.create_all(engine)
with engine.begin() as conn:
    conn.execute(insert(guildas), [{"id": 1, "nome": "Corujas"}, {"id": 2, "nome": "Raposas"}])
    conn.execute(
        insert(membros),
        [
            {"guilda_id": 1, "nome": "ana", "nivel": 12},
            {"guilda_id": 1, "nome": "bruno", "nivel": 4},
            {"guilda_id": 2, "nome": "carla", "nivel": 30},
        ],
    )

instrucao = select(membros.c.nome, membros.c.nivel).where(membros.c.nivel >= 10).order_by(membros.c.nivel.desc())
with engine.connect() as conn:
    print(conn.execute(instrucao).all())
print(str(instrucao))
```

```output
[('carla', 30), ('ana', 12)]
SELECT membros.nome, membros.nivel 
FROM membros 
WHERE membros.nivel >= :nivel_1 ORDER BY membros.nivel DESC
```

```notes
5 = "Todas as tabelas ficam num só `MetaData`."
6 = "Uma `Table` por tabela."
16 = "A chave estrangeira faz parte da descrição."
22 = "Cria só as tabelas que ainda não existem."
26 = "As linhas entram como lista de dicts."
34 = "As colunas se alcançam por `.c`."
37 = "O texto da consulta, com o valor guardado à parte."
```

## juncoes.py

```python
import os

from sqlalchemy import Column, ForeignKey, Integer, MetaData, String, Table, create_engine, func, insert, select

metadata = MetaData()
guildas = Table("guildas", metadata, Column("id", Integer, primary_key=True), Column("nome", String))
membros = Table(
    "membros",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("guilda_id", ForeignKey("guildas.id")),
    Column("nivel", Integer),
)

engine = create_engine(os.environ["DATABASE_URL"])
metadata.create_all(engine)
with engine.begin() as conn:
    conn.execute(insert(guildas), [{"id": 1, "nome": "Corujas"}, {"id": 2, "nome": "Raposas"}, {"id": 3, "nome": "Morcegos"}])
    conn.execute(
        insert(membros),
        [{"guilda_id": 1, "nivel": 12}, {"guilda_id": 1, "nivel": 4}, {"guilda_id": 2, "nivel": 30}],
    )

instrucao = (
    select(guildas.c.nome, func.count(membros.c.id).label("tamanho"), func.max(membros.c.nivel).label("topo"))
    .join(membros, membros.c.guilda_id == guildas.c.id, isouter=True)
    .group_by(guildas.c.nome)
    .order_by(guildas.c.nome)
)
with engine.connect() as conn:
    for linha in conn.execute(instrucao):
        print(linha.nome, linha.tamanho, linha.topo)
```

```output
Corujas 2 12
Morcegos 0 None
Raposas 1 30
```

```notes
24 = "Cada guilda recebe uma linha, com totais."
25 = "Uma contagem e um máximo, com nomes para as colunas do resultado."
26 = "Um left join mantém a guilda que não tem membros."
27 = "Agrupando pelo nome da guilda."
32 = "Morcegos não tem membros: zero, e nenhum máximo."
```

# Transações e casos de uso

- Uma transação confirma todas as suas escritas ou nenhuma.
- Sair de um bloco `with engine.begin()` com um erro desfaz tudo.
- Um caso de uso pertence a uma transação só.

## ideia.md

```md
# Transações e casos de uso
- Uma transação agrupa instruções: todas valem, ou nenhuma vale. O bloco `with engine.begin() as conn:` confirma quando termina normalmente e desfaz quando uma exceção sai dele.
- Um caso de uso é uma ação do usuário, como uma compra. As escritas dele pertencem a uma transação, para que o banco nunca mostre metade dele.
- Se você abre uma transação por instrução, uma falha na segunda deixa a primeira gravada: uma compra sem o estoque baixado.
- Uma restrição como `check (estoque >= 0)` é a última linha de defesa. O banco recusa a escrita, o SQLAlchemy levanta um `SQLAlchemyError`, e a transação é desfeita.
- Veja a documentação do SQLAlchemy, "Working with Transactions", e a lição sobre transações ACID.
```

```notes
2 = "O fim normal confirma, uma exceção desfaz."
3 = "A unidade é o caso de uso, não a instrução."
4 = "Duas transações pequenas podem deixar meia compra."
5 = "Uma restrição transforma dado ruim em erro."
```

## desfazer.py

```python
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import SQLAlchemyError

engine = create_engine(os.environ["DATABASE_URL"])
with engine.begin() as conn:
    conn.execute(text("create table contas (nome text primary key, moedas int not null check (moedas >= 0))"))
    conn.execute(text("insert into contas values ('ana', 50), ('bruno', 10)"))


def transferir(origem, destino, valor):
    with engine.begin() as conn:
        conn.execute(text("update contas set moedas = moedas + :v where nome = :n"), {"v": valor, "n": destino})
        conn.execute(text("update contas set moedas = moedas - :v where nome = :n"), {"v": valor, "n": origem})


def mostrar():
    with engine.connect() as conn:
        return conn.execute(text("select nome, moedas from contas order by nome")).all()


transferir("ana", "bruno", 20)
print(mostrar())
try:
    transferir("bruno", "ana", 100)
except SQLAlchemyError:
    print("recusado")
print(mostrar())
```

```output
[('ana', 30), ('bruno', 30)]
recusado
[('ana', 30), ('bruno', 30)]
```

```notes
8 = "A tabela recusa moedas negativas."
13 = "As duas atualizações dividem uma transação."
14 = "O destino é creditado primeiro."
15 = "A origem é debitada depois, e pode falhar."
24 = "Uma transferência que funciona é confirmada."
27 = "A falha é um erro levantado pelo banco."
29 = "O crédito da primeira atualização também foi desfeito."
```

## caso_de_uso.py

```python
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import SQLAlchemyError

engine = create_engine(os.environ["DATABASE_URL"])
with engine.begin() as conn:
    conn.execute(text("create table estoque (item text primary key, qtd int not null check (qtd >= 0))"))
    conn.execute(text("create table compras (item text, comprador text)"))
    conn.execute(text("insert into estoque values ('pocao', 0)"))


def comprar_dividido(item, comprador):
    with engine.begin() as conn:
        conn.execute(text("insert into compras values (:i, :c)"), {"i": item, "c": comprador})
    with engine.begin() as conn:
        conn.execute(text("update estoque set qtd = qtd - 1 where item = :i"), {"i": item})


def comprar_inteiro(item, comprador):
    with engine.begin() as conn:
        conn.execute(text("insert into compras values (:i, :c)"), {"i": item, "c": comprador})
        conn.execute(text("update estoque set qtd = qtd - 1 where item = :i"), {"i": item})


def compradores():
    with engine.connect() as conn:
        return conn.execute(text("select comprador from compras order by comprador")).scalars().all()


for caso, comprador in ((comprar_dividido, "ana"), (comprar_inteiro, "bruno")):
    try:
        caso("pocao", comprador)
    except SQLAlchemyError:
        print(caso.__name__, "falhou, compradores:", compradores())
```

```output
comprar_dividido falhou, compradores: ['ana']
comprar_inteiro falhou, compradores: ['ana']
```

```notes
13 = "Duas transações para uma ação."
15 = "A compra é confirmada aqui."
17 = "A baixa de estoque falha depois, numa segunda transação."
21 = "Uma transação guarda as duas escritas."
28 = "Lendo o que ficou na tabela."
35 = "As duas falharam, mas a versão dividida manteve a compra."
```

## incidente_compra_pela_metade.log

{{quiz:c3-incident-1}}

# ORM, relações e N+1

- Uma classe mapeada é uma tabela vista como objetos Python.
- Tocar numa relação dentro de um laço roda uma consulta por objeto.
- `selectinload` traz as linhas relacionadas numa consulta a mais.

## ideia.md

```md
# ORM, relações e N+1
- Uma classe que estende `DeclarativeBase` com anotações `Mapped[int]` é uma classe mapeada. `Session(engine)` carrega e salva os objetos dela, e `session.commit()` os grava.
- `relationship()` liga duas classes. `guilda.membros` parece uma lista comum, e é lida do banco na primeira vez que você a toca.
- Isso é o carregamento preguiçoso. Num laço sobre 100 guildas, `guilda.membros` roda 100 consultas depois da primeira, que carregou as guildas: N+1.
- `select(Guilda).options(selectinload(Guilda.membros))` carrega todos os membros das guildas carregadas em mais uma consulta. A conta é 2, não importa quantas guildas existam.
- Dá para contar as instruções com o evento do engine `before_cursor_execute`. Um teste que confere a contagem pega o N+1 antes da produção.
- Veja a documentação do SQLAlchemy, "ORM Quick Start" e "Relationship Loading Techniques", e a lição sobre consultas N+1.
```

```notes
2 = "A sessão é a unidade que carrega e salva objetos."
3 = "Uma relação é lida no primeiro acesso."
4 = "Uma consulta para as guildas, depois uma por guilda."
5 = "Uma única consulta a mais para todos os membros."
6 = "Um contador num teste deixa o custo visível."
```

## orm_modelos.py

```python
import os

from sqlalchemy import ForeignKey, create_engine, select
from sqlalchemy.orm import DeclarativeBase, Mapped, Session, mapped_column, relationship


class Base(DeclarativeBase):
    pass


class Guilda(Base):
    __tablename__ = "guildas"
    id: Mapped[int] = mapped_column(primary_key=True)
    nome: Mapped[str]
    membros: Mapped[list["Membro"]] = relationship(back_populates="guilda", order_by="Membro.nome")


class Membro(Base):
    __tablename__ = "membros"
    id: Mapped[int] = mapped_column(primary_key=True)
    nome: Mapped[str]
    guilda_id: Mapped[int] = mapped_column(ForeignKey("guildas.id"))
    guilda: Mapped[Guilda] = relationship(back_populates="membros")


engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as sessao:
    sessao.add(Guilda(nome="Corujas", membros=[Membro(nome="bruno"), Membro(nome="ana")]))
    sessao.commit()
    guilda = sessao.scalars(select(Guilda).where(Guilda.nome == "Corujas")).one()
    print(guilda.nome, [membro.nome for membro in guilda.membros])
    print(guilda.membros[0].guilda.nome)
```

```output
Corujas ['ana', 'bruno']
Corujas
```

```notes
13 = "Uma anotação simples é uma coluna."
15 = "A lista de membros, ligada ao outro lado."
23 = "O membro aponta de volta para a sua guilda."
29 = "Adicionar a guilda também adiciona os membros dela."
30 = "O commit grava tudo."
31 = "Uma consulta pelo nome da guilda."
32 = "Os membros são lidos na primeira vez que são tocados."
```

## um_mais_n.py

```python
import os

from sqlalchemy import ForeignKey, create_engine, event, select
from sqlalchemy.orm import DeclarativeBase, Mapped, Session, mapped_column, relationship, selectinload


class Base(DeclarativeBase):
    pass


class Guilda(Base):
    __tablename__ = "guildas"
    id: Mapped[int] = mapped_column(primary_key=True)
    nome: Mapped[str]
    membros: Mapped[list["Membro"]] = relationship()


class Membro(Base):
    __tablename__ = "membros"
    id: Mapped[int] = mapped_column(primary_key=True)
    nome: Mapped[str]
    guilda_id: Mapped[int] = mapped_column(ForeignKey("guildas.id"))


engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as sessao:
    for nome_guilda in ("corujas", "raposas", "morcegos"):
        sessao.add(Guilda(nome=nome_guilda, membros=[Membro(nome=f"{nome_guilda}-{n}") for n in range(2)]))
    sessao.commit()

instrucoes: list[str] = []


@event.listens_for(engine, "before_cursor_execute")
def contar_instrucao(conn, cursor, statement, parameters, context, executemany):
    instrucoes.append(statement)


def contar_membros(*opcoes):
    instrucoes.clear()
    with Session(engine) as sessao:
        guildas = sessao.scalars(select(Guilda).options(*opcoes)).all()
        total = sum(len(guilda.membros) for guilda in guildas)
    return total, len(instrucoes)


print(contar_membros())
print(contar_membros(selectinload(Guilda.membros)))
```

```output
(6, 4)
(6, 2)
```

```notes
15 = "Sem opção de carga: o padrão é preguiçoso."
35 = "Toda instrução enviada ao Postgres é registrada."
44 = "Tocar em `guilda.membros` para cada guilda."
48 = "Seis membros, uma consulta para as guildas mais uma por guilda."
49 = "Os mesmos seis membros, duas consultas."
```

## incidente_cem_e_uma_consultas.log

{{quiz:c4-incident-1}}

# Extra: o pool de conexões

- O engine mantém um pool de conexões abertas.
- Uma conexão é emprestada durante o bloco `with` e devolvida no fim dele.
- Quando o pool está vazio, quem chama espera e depois falha.

## ideia.md

```md
# Extra: o pool de conexões
- Abrir uma conexão com o Postgres é lento, então o engine mantém algumas abertas e as empresta. `pool_size` é quantas ele mantém, `max_overflow` quantas a mais ele pode abrir num pico.
- Uma conexão é emprestada quando você entra em `engine.connect()` ou `engine.begin()` e devolvida quando o bloco termina. Um bloco que fica aberto durante uma chamada lenta segura a conexão o tempo todo.
- Quando todas as conexões estão emprestadas, o próximo a chamar espera até `pool_timeout` segundos e depois recebe um `TimeoutError`.
- A correção para um pool esgotado normalmente não é um pool maior: faça o trabalho lento, como uma chamada HTTP, fora do bloco `with`, para que a conexão volte mais cedo.
- Veja a documentação do SQLAlchemy, "Connection Pooling".
```

```notes
2 = "Um pool pequeno, e um limite para os picos."
3 = "Emprestada no começo do bloco, devolvida no fim."
4 = "A espera tem limite, e depois vem um erro."
5 = "Liberte a conexão antes da chamada lenta."
```

## pool.py

```python
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import TimeoutError as PoolTimeout

engine = create_engine(os.environ["DATABASE_URL"], pool_size=1, max_overflow=0, pool_timeout=0.5)

with engine.connect() as primeira:
    print(primeira.execute(text("select 1")).scalar_one())
    print("emprestadas:", engine.pool.checkedout())
    try:
        with engine.connect() as segunda:
            print("nunca chega")
    except PoolTimeout as erro:
        print(type(erro).__name__)
        print(str(erro).split(" (Background")[0])
print("emprestadas:", engine.pool.checkedout())
with engine.connect() as de_novo:
    print(de_novo.execute(text("select 2")).scalar_one())
```

```output
1
emprestadas: 1
TimeoutError
QueuePool limit of size 1 overflow 0 reached, connection timed out, timeout 0.50
emprestadas: 0
2
```

```notes
6 = "Uma conexão no pool, e nenhuma extra."
8 = "O primeiro bloco segura a única conexão."
10 = "Uma conexão está emprestada."
12 = "Um segundo chamador precisa esperar por ela."
14 = "Depois de 0,5 segundo, a espera acaba em erro."
17 = "O primeiro bloco terminou: a conexão voltou."
```

## pool_libera.py

```python
import os

from sqlalchemy import create_engine, text

engine = create_engine(os.environ["DATABASE_URL"], pool_size=1, max_overflow=0, pool_timeout=0.5)


def chamada_lenta() -> int:
    return engine.pool.checkedout()


def segura_conexao() -> int:
    with engine.connect() as conn:
        emprestadas = chamada_lenta()
        conn.execute(text("select 1"))
    return emprestadas


def libera_conexao() -> int:
    emprestadas = chamada_lenta()
    with engine.connect() as conn:
        conn.execute(text("select 1"))
    return emprestadas


print("emprestadas na chamada lenta:", segura_conexao())
print("emprestadas na chamada lenta:", libera_conexao())
```

```output
emprestadas na chamada lenta: 1
emprestadas na chamada lenta: 0
```

```notes
14 = "A chamada lenta roda enquanto a conexão está presa."
20 = "A chamada lenta roda primeiro, sem conexão presa."
21 = "O bloco é curto: só a consulta."
26 = "Presa: uma conexão emprestada."
27 = "Liberada: nenhuma."
```

## incidente_fila_de_conexoes.log

{{quiz:c5-incident-1}}
