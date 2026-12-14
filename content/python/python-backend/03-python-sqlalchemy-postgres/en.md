+++
title = "SQLAlchemy and Postgres"
npc = "Master Anselm Ledgerwood"
hello = [
  "Sit. The archive behind me holds every player, every purchase and every score. One careless query and the whole shelf is on the floor.",
  "Today you talk to a real Postgres from Python: parameters that cannot be turned into commands, transactions that keep the books balanced, and queries that do not multiply behind your back.",
]
after = "Well filed. Bind every value, keep each use case in one transaction, and load related rows in a few queries instead of one per row."

[techniques.bind-never-format-sql]
name = "Bind values, never format SQL"
desc = "Write `text(\"... where name = :name\")` and pass the values as a dict. The driver sends them apart from the command. Building the text with an f-string lets the input rewrite your query."

[techniques.one-transaction-per-use-case]
name = "One transaction per use case"
desc = "Do all the writes of one action inside a single `with engine.begin()`. If any step fails, everything rolls back. Separate transactions leave half of the action saved."

[techniques.selectinload-against-n-plus-one]
name = "`selectinload` against N+1"
desc = "A loop that touches a relationship runs one query per row. Add `.options(selectinload(Guild.members))` and the related rows arrive in one extra query, so the count stays at two."

+++

# Engine, connections and bound parameters

- `create_engine` opens a pool of connections to Postgres.
- `text()` holds a SQL command with `:name` placeholders.
- Values go in a dict, never inside the SQL text.

## ideia.md

```md
# Engine, connections and bound parameters
- `engine = create_engine(url)` does not connect yet. It holds a pool of connections that are opened when needed.
- `with engine.begin() as conn:` gives a connection inside a transaction that commits when the block ends. `engine.connect()` is for reading.
- `conn.execute(text("select ... where name = :name"), {"name": value})` runs a command. The `:name` is a placeholder, and the dict supplies the value.
- With a placeholder, the driver sends the command and the values separately, so the value is only ever data. A list of dicts runs the command once per dict.
- `.all()` returns the rows, `.scalar_one()` returns the one value of the one row, and a row has attributes: `row.name`.
- Never build the command with an f-string or `+`. See the SQLAlchemy docs, "Working with Engines and Connections".
```

```notes
2 = "No connection yet: it opens when it is first needed."
3 = "Begin means a transaction that commits at the end."
4 = "The placeholder and the dict travel apart."
5 = "The value cannot change the shape of the command."
6 = "A row gives its columns as attributes."
```

## connect.py

```python
import os

from sqlalchemy import create_engine, text

engine = create_engine(os.environ["DATABASE_URL"])

with engine.begin() as conn:
    conn.execute(text("create table players (id serial primary key, name text not null, score int not null)"))
    conn.execute(
        text("insert into players (name, score) values (:name, :score)"),
        [{"name": "ana", "score": 90}, {"name": "bruno", "score": 75}],
    )

with engine.connect() as conn:
    total = conn.execute(text("select count(*) from players")).scalar_one()
    rows = conn.execute(text("select name, score from players order by score desc")).all()
print(total)
for row in rows:
    print(row.name, row.score)
print(rows[0])
```

```output
2
ana 90
bruno 75
('ana', 90)
```

```notes
5 = "The URL comes from the environment, not from the code."
7 = "A transaction that commits when the block ends."
10 = "Two placeholders, filled by the dicts."
11 = "A list of dicts: one insert per dict."
14 = "Reading needs no commit."
15 = "One value out of one row."
19 = "A row has named attributes."
20 = "A row also prints as a tuple."
```

## bind.py

```python
import os

from sqlalchemy import create_engine, text

engine = create_engine(os.environ["DATABASE_URL"])
with engine.begin() as conn:
    conn.execute(text("create table heroes (name text)"))
    conn.execute(text("insert into heroes values ('ana'), ('bruno')"))


def find_formatted(conn, name):
    sql = f"select name from heroes where name = '{name}' order by name"
    return conn.execute(text(sql)).all()


def find_bound(conn, name):
    sql = "select name from heroes where name = :name order by name"
    return conn.execute(text(sql), {"name": name}).all()


attack = "zed' or '1'='1"
with engine.connect() as conn:
    print(find_formatted(conn, "ana"))
    print(find_formatted(conn, attack))
    print(find_bound(conn, attack))
```

```output
[('ana',)]
[('ana',), ('bruno',)]
[]
```

```notes
12 = "The value is pasted into the command text."
17 = "The command has a placeholder, and no value."
18 = "The value goes in apart from the text."
21 = "An input that closes the quote and adds a condition."
23 = "The honest input behaves."
24 = "The crafted input rewrote the query and returned every row."
25 = "Bound, the same text is only a name nobody has."
```

## sql_format_trap.py

{{quiz:c1-trap-1}}

# Tables and select

- `Table` describes a table in Python.
- `select()` builds a query from parts.
- The values in it stay as bound parameters.

## ideia.md

```md
# Tables and select
- `Table("members", metadata, Column(...), ...)` describes a table, and `metadata.create_all(engine)` creates the ones that are missing.
- `insert(members)` with a list of dicts adds rows, and `select(members.c.name)` reads columns. The `.c` attribute holds the columns.
- `.where(members.c.level >= 10)`, `.order_by(...)` and `.limit(n)` add clauses. Each call returns a new statement, so you can build a query in steps.
- A value in `.where` is turned into a bound parameter, so `str(statement)` shows `:level_1` and not the number.
- `.join(...)`, `.group_by(...)` and `func.count(...)` cover the joins and totals of the SQL you know from the relational lessons.
- See the SQLAlchemy docs, "SQL Expression Language Tutorial".
```

```notes
2 = "The table in Python mirrors the table in Postgres."
3 = "The `.c` collection is how you name columns."
4 = "A query is built piece by piece."
5 = "The statement keeps the value apart as a parameter."
```

## tables.py

```python
import os

from sqlalchemy import Column, ForeignKey, Integer, MetaData, String, Table, create_engine, insert, select

metadata = MetaData()
guilds = Table(
    "guilds",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("name", String, nullable=False),
)
members = Table(
    "members",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("guild_id", ForeignKey("guilds.id"), nullable=False),
    Column("name", String, nullable=False),
    Column("level", Integer, nullable=False),
)

engine = create_engine(os.environ["DATABASE_URL"])
metadata.create_all(engine)
with engine.begin() as conn:
    conn.execute(insert(guilds), [{"id": 1, "name": "Owls"}, {"id": 2, "name": "Foxes"}])
    conn.execute(
        insert(members),
        [
            {"guild_id": 1, "name": "ana", "level": 12},
            {"guild_id": 1, "name": "bruno", "level": 4},
            {"guild_id": 2, "name": "carla", "level": 30},
        ],
    )

statement = select(members.c.name, members.c.level).where(members.c.level >= 10).order_by(members.c.level.desc())
with engine.connect() as conn:
    print(conn.execute(statement).all())
print(str(statement))
```

```output
[('carla', 30), ('ana', 12)]
SELECT members.name, members.level 
FROM members 
WHERE members.level >= :level_1 ORDER BY members.level DESC
```

```notes
5 = "All tables are kept in one `MetaData`."
6 = "One `Table` per table."
16 = "The foreign key is part of the description."
22 = "Creates only the tables that do not exist yet."
26 = "Rows go in as a list of dicts."
34 = "Columns are reached through `.c`."
37 = "The text of the query, with the value kept apart."
```

## joins.py

```python
import os

from sqlalchemy import Column, ForeignKey, Integer, MetaData, String, Table, create_engine, func, insert, select

metadata = MetaData()
guilds = Table("guilds", metadata, Column("id", Integer, primary_key=True), Column("name", String))
members = Table(
    "members",
    metadata,
    Column("id", Integer, primary_key=True),
    Column("guild_id", ForeignKey("guilds.id")),
    Column("level", Integer),
)

engine = create_engine(os.environ["DATABASE_URL"])
metadata.create_all(engine)
with engine.begin() as conn:
    conn.execute(insert(guilds), [{"id": 1, "name": "Owls"}, {"id": 2, "name": "Foxes"}, {"id": 3, "name": "Bats"}])
    conn.execute(
        insert(members),
        [{"guild_id": 1, "level": 12}, {"guild_id": 1, "level": 4}, {"guild_id": 2, "level": 30}],
    )

statement = (
    select(guilds.c.name, func.count(members.c.id).label("size"), func.max(members.c.level).label("top"))
    .join(members, members.c.guild_id == guilds.c.id, isouter=True)
    .group_by(guilds.c.name)
    .order_by(guilds.c.name)
)
with engine.connect() as conn:
    for row in conn.execute(statement):
        print(row.name, row.size, row.top)
```

```output
Bats 0 None
Foxes 1 30
Owls 2 12
```

```notes
24 = "Each guild gets one row, with totals."
25 = "A count and a maximum, with names for the result columns."
26 = "A left join keeps the guild that has no members."
27 = "Grouping by the guild name."
32 = "Bats has no members: zero, and no maximum."
```

# Transactions and use cases

- A transaction commits all its writes or none.
- Leaving a `with engine.begin()` block with an error rolls back.
- One use case belongs in one transaction.

## ideia.md

```md
# Transactions and use cases
- A transaction groups statements: they all take effect, or none does. The block `with engine.begin() as conn:` commits when it ends normally and rolls back when an exception leaves it.
- A use case is one action of the user, such as a purchase. Its writes belong in one transaction, so the database never shows half of it.
- If you open a transaction for each statement, a failure in the second one leaves the first one saved: a purchase with no stock taken.
- A constraint such as `check (stock >= 0)` is the last line of defence. The database refuses the write, SQLAlchemy raises a `SQLAlchemyError`, and the transaction rolls back.
- See the SQLAlchemy docs, "Working with Transactions", and the lesson on ACID transactions.
```

```notes
2 = "Normal end commits, an exception rolls back."
3 = "The unit is the use case, not the statement."
4 = "Two small transactions can leave half a purchase."
5 = "A constraint turns bad data into an error."
```

## rollback.py

```python
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import SQLAlchemyError

engine = create_engine(os.environ["DATABASE_URL"])
with engine.begin() as conn:
    conn.execute(text("create table accounts (name text primary key, coins int not null check (coins >= 0))"))
    conn.execute(text("insert into accounts values ('ana', 50), ('bruno', 10)"))


def transfer(source, target, amount):
    with engine.begin() as conn:
        conn.execute(text("update accounts set coins = coins + :a where name = :n"), {"a": amount, "n": target})
        conn.execute(text("update accounts set coins = coins - :a where name = :n"), {"a": amount, "n": source})


def show():
    with engine.connect() as conn:
        return conn.execute(text("select name, coins from accounts order by name")).all()


transfer("ana", "bruno", 20)
print(show())
try:
    transfer("bruno", "ana", 100)
except SQLAlchemyError:
    print("refused")
print(show())
```

```output
[('ana', 30), ('bruno', 30)]
refused
[('ana', 30), ('bruno', 30)]
```

```notes
8 = "The table refuses negative coins."
13 = "Both updates share one transaction."
14 = "The target is credited first."
15 = "The source is debited second, and may fail."
24 = "A transfer that works is committed."
27 = "The failure is an error raised from the database."
29 = "The credit of the first update was undone as well."
```

## use_case.py

```python
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import SQLAlchemyError

engine = create_engine(os.environ["DATABASE_URL"])
with engine.begin() as conn:
    conn.execute(text("create table stock (item text primary key, qty int not null check (qty >= 0))"))
    conn.execute(text("create table purchases (item text, buyer text)"))
    conn.execute(text("insert into stock values ('potion', 0)"))


def buy_split(item, buyer):
    with engine.begin() as conn:
        conn.execute(text("insert into purchases values (:i, :b)"), {"i": item, "b": buyer})
    with engine.begin() as conn:
        conn.execute(text("update stock set qty = qty - 1 where item = :i"), {"i": item})


def buy_whole(item, buyer):
    with engine.begin() as conn:
        conn.execute(text("insert into purchases values (:i, :b)"), {"i": item, "b": buyer})
        conn.execute(text("update stock set qty = qty - 1 where item = :i"), {"i": item})


def buyers():
    with engine.connect() as conn:
        return conn.execute(text("select buyer from purchases order by buyer")).scalars().all()


for use_case, buyer in ((buy_split, "ana"), (buy_whole, "bruno")):
    try:
        use_case("potion", buyer)
    except SQLAlchemyError:
        print(use_case.__name__, "failed, buyers:", buyers())
```

```output
buy_split failed, buyers: ['ana']
buy_whole failed, buyers: ['ana']
```

```notes
13 = "Two transactions for one action."
15 = "The purchase is committed here."
17 = "The stock update fails afterwards, in a second transaction."
21 = "One transaction holds both writes."
28 = "Reading what stayed in the table."
35 = "Both failed, but the split version kept its purchase."
```

## half_purchase_incident.log

{{quiz:c3-incident-1}}

# ORM, relationships and N+1

- A mapped class is a table seen as Python objects.
- Touching a relationship in a loop runs one query per object.
- `selectinload` brings the related rows in one extra query.

## ideia.md

```md
# ORM, relationships and N+1
- A class that extends `DeclarativeBase` with `Mapped[int]` annotations is a mapped class. `Session(engine)` loads and saves its objects, and `session.commit()` writes them.
- `relationship()` links two classes. `guild.members` looks like a plain list, and it is read from the database the first time you touch it.
- That is lazy loading. In a loop over 100 guilds, `guild.members` runs 100 queries after the first one that loaded the guilds: N+1.
- `select(Guild).options(selectinload(Guild.members))` loads all the members of the loaded guilds in one more query. The count is 2, however many guilds there are.
- You can count the statements with the engine event `before_cursor_execute`. A test that asserts the count catches N+1 before production.
- See the SQLAlchemy docs, "ORM Quick Start" and "Relationship Loading Techniques", and the lesson on N+1 queries.
```

```notes
2 = "The session is the unit that loads and saves objects."
3 = "A relationship is read on first access."
4 = "One query for the guilds, then one per guild."
5 = "A single extra query for all the members."
6 = "A counter in a test makes the cost visible."
```

## orm_models.py

```python
import os

from sqlalchemy import ForeignKey, create_engine, select
from sqlalchemy.orm import DeclarativeBase, Mapped, Session, mapped_column, relationship


class Base(DeclarativeBase):
    pass


class Guild(Base):
    __tablename__ = "guilds"
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
    members: Mapped[list["Member"]] = relationship(back_populates="guild", order_by="Member.name")


class Member(Base):
    __tablename__ = "members"
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
    guild_id: Mapped[int] = mapped_column(ForeignKey("guilds.id"))
    guild: Mapped[Guild] = relationship(back_populates="members")


engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session:
    session.add(Guild(name="Owls", members=[Member(name="bruno"), Member(name="ana")]))
    session.commit()
    guild = session.scalars(select(Guild).where(Guild.name == "Owls")).one()
    print(guild.name, [member.name for member in guild.members])
    print(guild.members[0].guild.name)
```

```output
Owls ['ana', 'bruno']
Owls
```

```notes
13 = "A plain annotation is a column."
15 = "The list of members, linked to the other side."
23 = "The member points back to its guild."
29 = "Adding the guild also adds its members."
30 = "The commit writes everything."
31 = "A query by the name of the guild."
32 = "The members are read the first time they are touched."
```

## n_plus_one.py

```python
import os

from sqlalchemy import ForeignKey, create_engine, event, select
from sqlalchemy.orm import DeclarativeBase, Mapped, Session, mapped_column, relationship, selectinload


class Base(DeclarativeBase):
    pass


class Guild(Base):
    __tablename__ = "guilds"
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
    members: Mapped[list["Member"]] = relationship()


class Member(Base):
    __tablename__ = "members"
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
    guild_id: Mapped[int] = mapped_column(ForeignKey("guilds.id"))


engine = create_engine(os.environ["DATABASE_URL"])
Base.metadata.create_all(engine)
with Session(engine) as session:
    for guild_name in ("owls", "foxes", "bats"):
        session.add(Guild(name=guild_name, members=[Member(name=f"{guild_name}-{n}") for n in range(2)]))
    session.commit()

statements: list[str] = []


@event.listens_for(engine, "before_cursor_execute")
def count_statement(conn, cursor, statement, parameters, context, executemany):
    statements.append(statement)


def count_members(*options):
    statements.clear()
    with Session(engine) as session:
        guilds = session.scalars(select(Guild).options(*options)).all()
        total = sum(len(guild.members) for guild in guilds)
    return total, len(statements)


print(count_members())
print(count_members(selectinload(Guild.members)))
```

```output
(6, 4)
(6, 2)
```

```notes
15 = "No loading option: the default is lazy."
35 = "Every statement sent to Postgres is recorded."
44 = "Touching `guild.members` for each guild."
48 = "Six members, one query for the guilds plus one per guild."
49 = "Same six members, two queries."
```

## hundred_one_queries_incident.log

{{quiz:c4-incident-1}}

# Extra: the connection pool

- The engine keeps a pool of open connections.
- A connection is lent for the `with` block and returned at its end.
- When the pool is empty, a caller waits and then fails.

## ideia.md

```md
# Extra: the connection pool
- Opening a Postgres connection is slow, so the engine keeps a few open and lends them. `pool_size` is how many it keeps, `max_overflow` how many extra it may open at a peak.
- A connection is lent when you enter `engine.connect()` or `engine.begin()` and given back when the block ends. A block that stays open for a slow call holds its connection the whole time.
- When all connections are lent, the next caller waits up to `pool_timeout` seconds and then gets a `TimeoutError`.
- The fix for a starved pool is usually not a bigger pool: do slow work, such as an HTTP call, outside the `with` block, so the connection comes back sooner.
- See the SQLAlchemy docs, "Connection Pooling".
```

```notes
2 = "A small pool, and a limit for peaks."
3 = "Lent at the start of the block, returned at its end."
4 = "Waiting has a limit, and then an error."
5 = "Free the connection before the slow call."
```

## pool.py

```python
import os

from sqlalchemy import create_engine, text
from sqlalchemy.exc import TimeoutError as PoolTimeout

engine = create_engine(os.environ["DATABASE_URL"], pool_size=1, max_overflow=0, pool_timeout=0.5)

with engine.connect() as first:
    print(first.execute(text("select 1")).scalar_one())
    print("lent:", engine.pool.checkedout())
    try:
        with engine.connect() as second:
            print("never reached")
    except PoolTimeout as error:
        print(type(error).__name__)
        print(str(error).split(" (Background")[0])
print("lent:", engine.pool.checkedout())
with engine.connect() as again:
    print(again.execute(text("select 2")).scalar_one())
```

```output
1
lent: 1
TimeoutError
QueuePool limit of size 1 overflow 0 reached, connection timed out, timeout 0.50
lent: 0
2
```

```notes
6 = "One connection in the pool, and no extras."
8 = "The first block holds the only connection."
10 = "One connection is lent."
12 = "A second caller has to wait for it."
14 = "After 0.5 seconds, the wait ends in an error."
17 = "The first block ended: the connection is back."
```

## pool_release.py

```python
import os

from sqlalchemy import create_engine, text

engine = create_engine(os.environ["DATABASE_URL"], pool_size=1, max_overflow=0, pool_timeout=0.5)


def slow_call() -> int:
    return engine.pool.checkedout()


def holds_connection() -> int:
    with engine.connect() as conn:
        lent = slow_call()
        conn.execute(text("select 1"))
    return lent


def releases_connection() -> int:
    lent = slow_call()
    with engine.connect() as conn:
        conn.execute(text("select 1"))
    return lent


print("lent during the slow call:", holds_connection())
print("lent during the slow call:", releases_connection())
```

```output
lent during the slow call: 1
lent during the slow call: 0
```

```notes
14 = "The slow call runs while the connection is held."
20 = "The slow call runs first, with no connection held."
21 = "The block is short: just the query."
26 = "Held: one connection lent."
27 = "Released: none."
```

## connection_queue_incident.log

{{quiz:c5-incident-1}}
