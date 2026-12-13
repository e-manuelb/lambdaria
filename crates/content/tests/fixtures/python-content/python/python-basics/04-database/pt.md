+++
title = "Banco de dados"
npc = "Mestra Pythonia"
hello = ["Agora com um banco."]
after = "Agora você guarda dados."
+++

# Banco

- Cada exemplo com banco recebe um banco novo.

## banco.py

```python
import os

from sqlalchemy import create_engine, text

motor = create_engine(os.environ["DATABASE_URL"])
with motor.begin() as conexao:
    conexao.execute(text("CREATE TABLE itens (nome TEXT, preco INT)"))
    conexao.execute(
        text("INSERT INTO itens VALUES (:nome, :preco)"),
        [{"nome": "espada", "preco": 120}, {"nome": "escudo", "preco": 80}],
    )
    for nome, preco in conexao.execute(text("SELECT nome, preco FROM itens ORDER BY preco")):
        print(nome, preco)
```

```output
escudo 80
espada 120
```
