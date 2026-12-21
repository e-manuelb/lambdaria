+++
title = "Validation with Pydantic"
npc = "Master Valeria Checkwell"
hello = [
  "Halt. Every message that crosses this gate claims to be a move, a purchase or a chat line. I do not take its word for it, and neither should your code.",
  "Today you learn to describe each payload as a model, to choose how strict the check is, to tell message kinds apart by a tag, and to keep old clients working when the model grows.",
]
after = "Well checked. One model for every payload, a tag to tell the message kinds apart, defaults for the fields you add, and a refusal for the fields nobody asked for."

[techniques.model-for-every-payload]
name = "A model for every payload"
desc = "Describe each incoming payload as a `BaseModel` and call `model_validate_json`. The code after it sees typed attributes, and bad input becomes a `ValidationError` with every problem listed."

[techniques.tag-field-for-message-unions]
name = "A tag field for message unions"
desc = "When one channel carries several message kinds, give each model a `Literal` tag and use `Field(discriminator=\"type\")`. Pydantic reads the tag first and reports only the errors of that kind."

[techniques.defaults-keep-old-clients-working]
name = "Defaults keep old clients working"
desc = "A field added to a model that clients already use gets a default value. A new required field turns every request from an old client into a validation error."

[techniques.forbid-unknown-fields-on-input]
name = "Forbid unknown fields on input"
desc = "Set `ConfigDict(extra=\"forbid\")` on models that read requests. By default an unknown field is dropped without a word, so a typo in a key looks like a success."

+++

# Models for every payload

- A `BaseModel` class describes the shape of a payload.
- `model_validate_json` parses and checks in one step.
- Bad input gives a `ValidationError` that lists every problem.

## ideia.md

```md
# Models for every payload
- A class that extends `BaseModel` with annotated names is a contract: `x: int` says the field `x` must be an integer.
- `Move.model_validate_json(text)` parses the JSON and checks it. You get a `Move` whose fields are real values, and the rest of the code never sees raw dicts.
- `model_validate(data)` does the same for data that is already a dict.
- On failure Pydantic raises `ValidationError`. It collects every problem, not just the first: `errors()` gives a list with a `type`, a `loc` (the path to the field) and a `msg`.
- Text that is not JSON at all gives the type `json_invalid`.
- See the Pydantic docs, "Models" and "Validation Errors".
```

```notes
2 = "The annotations are the contract."
3 = "Parsing and checking happen together."
5 = "All the problems come back at once, with their place."
6 = "A broken text is reported as invalid JSON."
```

## first_model.py

```python
from pydantic import BaseModel


class Move(BaseModel):
    player: str
    x: int
    y: int


raw = '{"player": "ana", "x": 3, "y": 4}'
move = Move.model_validate_json(raw)
print(move)
print(move.x + move.y)
print(type(move).__name__, move.model_fields_set == {"player", "x", "y"})
```

```output
player='ana' x=3 y=4
7
Move True
```

```notes
4 = "The class is the contract."
6 = "Each annotated name is a field with a type."
11 = "Parses the text and checks it."
13 = "The fields are real integers, ready for arithmetic."
```

## bad_input.py

```python
from pydantic import BaseModel, ValidationError


class Move(BaseModel):
    player: str
    x: int
    y: int


try:
    Move.model_validate_json('{"player": "ana", "x": "left"}')
except ValidationError as error:
    print(error.error_count())
    for item in error.errors():
        print(item["type"], item["loc"], item["msg"])
try:
    Move.model_validate_json('{"player": ')
except ValidationError as error:
    print(error.errors()[0]["type"])
```

```output
2
int_parsing ('x',) Input should be a valid integer, unable to parse string as an integer
missing ('y',) Field required
json_invalid
```

```notes
11 = "Two problems in one message."
13 = "Both are counted."
15 = "Each one says what, where and why."
17 = "Half a JSON text."
19 = "It is a syntax problem, not a field problem."
```

# Fields, validators and strict mode

- `Field` adds bounds and lengths to a field.
- `field_validator` adds your own rule.
- By default Pydantic converts; strict mode refuses.

## ideia.md

```md
# Fields, validators and strict mode
- `name: str = Field(min_length=2, max_length=12)` and `hp: int = Field(ge=0, le=100)` add limits to the type. A broken limit has its own error type, such as `string_too_short`.
- `@field_validator("name")` marks a method that runs after the type check. Raise `ValueError` to refuse the value, or return it, possibly changed.
- By default Pydantic is lax: it converts what it safely can. The text `"42"` becomes 42, `3.0` becomes 3 and `True` becomes 1. A value with a lost fraction, such as `3.5`, is refused.
- `ConfigDict(strict=True)` turns conversion off for the model. A string or a float is refused for an `int` field.
- In strict mode, JSON text still works for what JSON can say: `{"hp": 42}` is accepted.
- See the Pydantic docs, "Fields", "Validators" and "Strict Mode".
```

```notes
2 = "Limits sit next to the type, and each has its own error."
3 = "A validator runs after the type is right."
4 = "Lax mode converts, and may hide a client bug."
5 = "Strict mode refuses instead of converting."
```

## fields.py

```python
from pydantic import BaseModel, Field, ValidationError, field_validator


class Hero(BaseModel):
    name: str = Field(min_length=2, max_length=12)
    hp: int = Field(ge=0, le=100)

    @field_validator("name")
    @classmethod
    def no_spaces(cls, value: str) -> str:
        if " " in value:
            raise ValueError("name must be one word")
        return value


hero = Hero.model_validate({"name": "Lyra", "hp": "42"})
print(hero.hp, type(hero.hp).__name__)
for data in ({"name": "L", "hp": 10}, {"name": "Lyra Moon", "hp": 150}):
    try:
        Hero.model_validate(data)
    except ValidationError as error:
        print([(e["loc"][0], e["type"]) for e in error.errors()])
```

```output
42 int
[('name', 'string_too_short')]
[('name', 'value_error'), ('hp', 'less_than_equal')]
```

```notes
5 = "A length limit on the text."
6 = "A numeric range."
8 = "The rule is attached to the field `name`."
12 = "Refusing the value is a `ValueError`."
17 = "The text `42` was converted to the number 42."
22 = "A custom refusal gets the type `value_error`."
```

## strict.py

```python
from pydantic import BaseModel, ConfigDict, ValidationError


class Lax(BaseModel):
    hp: int


class Strict(BaseModel):
    model_config = ConfigDict(strict=True)
    hp: int


for value in ("42", 3.0, 3.5, True):
    try:
        print(repr(value), "lax ->", repr(Lax(hp=value).hp))
    except ValidationError as error:
        print(repr(value), "lax ->", error.errors()[0]["type"])
for value in ("42", 3.0, 42):
    try:
        print(repr(value), "strict ->", repr(Strict(hp=value).hp))
    except ValidationError as error:
        print(repr(value), "strict ->", error.errors()[0]["type"])
print(Strict.model_validate_json('{"hp": 42}').hp)
```

```output
'42' lax -> 42
3.0 lax -> 3
3.5 lax -> int_from_float
True lax -> 1
'42' strict -> int_type
3.0 strict -> int_type
42 strict -> 42
42
```

```notes
9 = "One line turns conversion off."
15 = "Lax accepts the text, the float and even a boolean."
17 = "Only a float with a fraction is refused."
20 = "Strict accepts only a real integer."
23 = "A JSON number is still accepted in strict mode."
```

## coerce_incident.log

{{quiz:c2-incident-1}}

# Tagged unions

- One channel can carry several message kinds.
- A `Literal` tag field names the kind.
- `Field(discriminator=...)` makes Pydantic read the tag first.

## ideia.md

```md
# Tagged unions
- A socket or a queue often carries several kinds of message. `Join | Chat` is a union: the value must fit one of the models.
- Without help, Pydantic tries each model in turn, and a failure lists the errors of all of them. The report is long and points at the wrong models.
- Give each model a tag: `type: Literal["join"]`. The value is fixed, so it identifies the kind.
- `Annotated[Join | Chat, Field(discriminator="type")]` tells Pydantic to read the tag first and to check only that model.
- An unknown tag gives one clear error, `union_tag_invalid`, with the list of valid tags.
- `TypeAdapter(...)` validates a type that is not a model class, such as a union.
- See the Pydantic docs, "Unions" and "Discriminated Unions".
```

```notes
2 = "Each kind is a model; the value must fit one."
3 = "Without a tag, every model is tried and every one complains."
4 = "The tag is a `Literal`, so it has one allowed value."
5 = "The tag picks the model before anything else is checked."
6 = "One error, and it names the valid tags."
7 = "A union is not a class, so it needs an adapter."
```

## union.py

```python
from typing import Annotated, Literal

from pydantic import BaseModel, Field, TypeAdapter


class Join(BaseModel):
    type: Literal["join"]
    name: str


class Chat(BaseModel):
    type: Literal["chat"]
    text: str


Message = Annotated[Join | Chat, Field(discriminator="type")]
adapter = TypeAdapter(Message)

for raw in ('{"type": "join", "name": "ana"}', '{"type": "chat", "text": "hi"}'):
    message = adapter.validate_json(raw)
    print(type(message).__name__, message)
```

```output
Join type='join' name='ana'
Chat type='chat' text='hi'
```

```notes
7 = "The tag of the join message is fixed."
12 = "The tag of the chat message."
16 = "The union names the field that holds the tag."
17 = "An adapter validates the union."
20 = "The result is already the right class."
```

## tags.py

```python
from typing import Annotated, Literal

from pydantic import BaseModel, Field, TypeAdapter, ValidationError


class Join(BaseModel):
    type: Literal["join"]
    name: str


class Chat(BaseModel):
    type: Literal["chat"]
    text: str


Tagged = TypeAdapter(Annotated[Join | Chat, Field(discriminator="type")])
Untagged = TypeAdapter(Join | Chat)

for label, adapter in (("untagged", Untagged), ("tagged", Tagged)):
    try:
        adapter.validate_json('{"type": "chat"}')
    except ValidationError as error:
        print(label, [(e["type"], e["loc"]) for e in error.errors()])
try:
    Tagged.validate_json('{"type": "dance"}')
except ValidationError as error:
    print(error.errors()[0]["type"], error.errors()[0]["ctx"]["expected_tags"])
```

```output
untagged [('literal_error', ('Join', 'type')), ('missing', ('Join', 'name')), ('missing', ('Chat', 'text'))]
tagged [('missing', ('chat', 'text'))]
union_tag_invalid 'join', 'chat'
```

```notes
17 = "The same union without a tag."
21 = "A chat message that forgot its text."
23 = "Untagged: three errors, two about `Join`. Tagged: one, about `chat`."
25 = "A tag nobody knows."
```

## tag_incident.log

{{quiz:c3-incident-1}}

# Extra fields and old clients

- Unknown fields are dropped by default.
- `extra="forbid"` turns them into errors.
- A new field needs a default, or old clients break.

## ideia.md

```md
# Extra fields and old clients
- By default a key the model does not know is ignored. A client that sends `"titel"` for `"title"` gets a success, and the value is lost.
- `ConfigDict(extra="forbid")` makes an unknown key an `extra_forbidden` error. Use it on models that read requests.
- `model_dump()` turns a model back into a dict, `model_dump(exclude_none=True)` leaves out the `None` values, and `model_dump_json()` gives JSON text.
- A model grows: you add `speed`. Clients that were built before still send the old shape. If `speed` has a default, they keep working.
- If `speed` has no default, every old request fails with `missing`. Give the new field a default first, and make it required only when all clients have moved.
- See the Pydantic docs, "Serialization" and "Configuration".
```

```notes
2 = "Ignore is the default, and it hides typos."
3 = "Forbid reports the unknown key by name."
4 = "Dump is the way out of the model."
5 = "A default is what makes the new field safe."
6 = "A required new field rejects every old client."
```

## extra.py

```python
from pydantic import BaseModel, ConfigDict, ValidationError


class Quiet(BaseModel):
    name: str
    title: str | None = None


class Loud(BaseModel):
    model_config = ConfigDict(extra="forbid")
    name: str
    title: str | None = None


payload = {"name": "Lyra", "titel": "Dragon Slayer"}
print(Quiet.model_validate(payload))
try:
    Loud.model_validate(payload)
except ValidationError as error:
    print(error.errors()[0]["type"], error.errors()[0]["loc"])
hero = Quiet(name="Lyra")
print(hero.model_dump())
print(hero.model_dump(exclude_none=True))
print(hero.model_dump_json())
```

```output
name='Lyra' title=None
extra_forbidden ('titel',)
{'name': 'Lyra', 'title': None}
{'name': 'Lyra'}
{"name":"Lyra","title":null}
```

```notes
6 = "An optional field has a default of `None`."
10 = "Unknown keys are now errors."
15 = "The key has a typo."
16 = "Quiet accepts it and the title is lost."
20 = "The error names the key that nobody asked for."
23 = "Leaves out the `None` values."
```

## defaults.py

```python
from pydantic import BaseModel, ValidationError


class MoveV1(BaseModel):
    player: str
    x: int


class MoveV2(BaseModel):
    player: str
    x: int
    speed: int = 1


class MoveV3(BaseModel):
    player: str
    x: int
    speed: int


old_client = '{"player": "ana", "x": 3}'
print(MoveV2.model_validate_json(old_client))
print(sorted(MoveV2.model_validate_json(old_client).model_fields_set))
try:
    MoveV3.model_validate_json(old_client)
except ValidationError as error:
    print(error.errors()[0]["type"], error.errors()[0]["loc"])
```

```output
player='ana' x=3 speed=1
['player', 'x']
missing ('speed',)
```

```notes
12 = "The new field has a default."
18 = "The new field has no default."
21 = "An old client sends the old shape."
22 = "The default fills the gap."
23 = "Only the fields the client sent are listed."
27 = "Without a default: `missing`."
```

## new_required_trap.py

{{quiz:c4-trap-1}}

## dropped_incident.log

{{quiz:c4-incident-1}}

# Extra: models in FastAPI

- A model as a parameter becomes the request body.
- Invalid bodies answer 422 with the path in `loc`.
- `response_model` filters what leaves.

## ideia.md

```md
# Extra: models in FastAPI
- A route parameter whose type is a model is read from the JSON body: `def add_score(score: NewScore)`. FastAPI validates it with the same Pydantic rules.
- A body that fails answers 422 and the route never runs. The `loc` of each error starts with `body`, followed by the field.
- `Field(ge=0)` and the other limits work the same here, and a body that is not JSON gives `json_invalid`.
- `response_model=PlayerOut` filters what the route sends. Fields that the output model lacks, such as a password, are left out of the response.
- The output model is the contract with the client. The route may return more, and the model decides what leaves.
- See the FastAPI docs, "Request Body" and "Response Model".
```

```notes
2 = "The model hint is what makes it a body."
3 = "Same errors, with `body` in front of the path."
5 = "The response model is a filter on the way out."
6 = "The route may hold more than the client may see."
```

## body.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient
from pydantic import BaseModel, Field


class NewScore(BaseModel):
    player: str
    points: int = Field(ge=0)


app = FastAPI()


@app.post("/scores", status_code=201)
def add_score(score: NewScore) -> dict[str, object]:
    return {"saved": score.player, "points": score.points}


client = TestClient(app)
reply = client.post("/scores", json={"player": "ana", "points": 90})
print(reply.status_code, reply.json())
reply = client.post("/scores", json={"player": "ana", "points": -5})
print(reply.status_code, reply.json()["detail"][0]["loc"], reply.json()["detail"][0]["type"])
reply = client.post("/scores", content="not json", headers={"content-type": "application/json"})
print(reply.status_code, reply.json()["detail"][0]["type"])
```

```output
201 {'saved': 'ana', 'points': 90}
422 ['body', 'points'] greater_than_equal
422 json_invalid
```

```notes
8 = "The same kind of limit as before."
15 = "The model parameter is read from the body."
16 = "The route receives an already checked object."
22 = "A negative score never reaches the route."
24 = "A body that is not JSON is refused too."
```

## response.py

```python
from fastapi import FastAPI
from fastapi.testclient import TestClient
from pydantic import BaseModel


class NewPlayer(BaseModel):
    name: str
    password: str


class PlayerOut(BaseModel):
    id: int
    name: str


app = FastAPI()


@app.post("/players", response_model=PlayerOut)
def create_player(player: NewPlayer) -> dict[str, object]:
    return {"id": 7, "name": player.name, "password": player.password}


client = TestClient(app)
reply = client.post("/players", json={"name": "ana", "password": "hunter2"})
print(reply.status_code, reply.json())
```

```output
200 {'id': 7, 'name': 'ana'}
```

```notes
8 = "The input model has a secret field."
13 = "The output model has no password."
19 = "The output model filters the answer."
21 = "The route does hold the password."
26 = "The password is not in the response."
```
