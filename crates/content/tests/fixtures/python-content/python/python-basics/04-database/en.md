+++
title = "Database"
npc = "Master Pythonia"
hello = ["Now with a database."]
after = "Now you store data."
+++

# Database

- Each example with a database gets a fresh one.

## bank.py

```python
import os

from sqlalchemy import create_engine, text

engine = create_engine(os.environ["DATABASE_URL"])
with engine.begin() as connection:
    connection.execute(text("CREATE TABLE items (name TEXT, price INT)"))
    connection.execute(
        text("INSERT INTO items VALUES (:name, :price)"),
        [{"name": "sword", "price": 120}, {"name": "shield", "price": 80}],
    )
    for name, price in connection.execute(text("SELECT name, price FROM items ORDER BY price")):
        print(name, price)
```

```output
shield 80
sword 120
```
