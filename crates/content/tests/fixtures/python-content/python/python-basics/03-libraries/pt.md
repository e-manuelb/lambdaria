+++
title = "Bibliotecas"
npc = "Mestra Pythonia"
hello = ["Agora com bibliotecas fixadas."]
after = "Agora você usa bibliotecas."
+++

# Bibliotecas

- Cada exemplo recebe só as bibliotecas que declara.

## api.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()


@app.get("/itens/{item_id}")
def ler_item(item_id: int) -> dict[str, int | str]:
    return {"id": item_id, "nome": "espada"}


cliente = TestClient(app)
resposta = cliente.get("/itens/7")
print(resposta.status_code)
print(resposta.json())
print(cliente.get("/itens/sete").status_code)
```

```output
200
{'id': 7, 'nome': 'espada'}
422
```

## grade.py

```python
import numpy as np

grade = np.arange(6).reshape(2, 3)
print(grade)
print(grade.sum(axis=0))
```

```output
[[0 1 2]
 [3 4 5]]
[3 5 7]
```
