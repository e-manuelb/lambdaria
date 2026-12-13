+++
title = "Libraries"
npc = "Master Pythonia"
hello = ["Now with pinned libraries."]
after = "Now you use libraries."
+++

# Libraries

- Each example gets only the libraries it declares.

## api.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient

app = FastAPI()


@app.get("/items/{item_id}")
def read_item(item_id: int) -> dict[str, int | str]:
    return {"id": item_id, "name": "sword"}


client = TestClient(app)
response = client.get("/items/7")
print(response.status_code)
print(response.json())
print(client.get("/items/seven").status_code)
```

```output
200
{'id': 7, 'name': 'sword'}
422
```

## grid.py

```python
import numpy as np

grid = np.arange(6).reshape(2, 3)
print(grid)
print(grid.sum(axis=0))
```

```output
[[0 1 2]
 [3 4 5]]
[3 5 7]
```
