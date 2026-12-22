+++
title = "Fastify routes and schemas"
npc = "Master Delfina Rotas"
hello = [
  "Welcome to the counter. Here every request has a form, and what does not fit it never gets past the door.",
  "Today you declare what goes into each route and what comes out, and test it all without opening a port.",
]
after = "All checked. Declare the input, declare the output and prove the routes with `inject`."

[techniques.validate-with-a-route-schema]
name = "Validate with a route schema"
desc = "Declare body, params and query as JSON Schema on the route itself. Fastify refuses with 400 before your handler runs."

[techniques.filter-output-with-a-response-schema]
name = "A response schema filters extra fields"
desc = "Only the fields declared in `response` leave the server. A password hash the database returned stays behind."

[techniques.test-routes-with-inject]
name = "Test routes with `inject()`"
desc = "`app.inject()` makes a request inside the process, with no port or network. The test is fast and never fights over ports."
+++

# A Fastify app

- Each route has a method, a path and a handler.
- The returned value becomes the response.
- `inject` tests without opening a port.

## idea.md

```md
# A Fastify app
- `const app = Fastify()` creates the app. `app.get`, `app.post` and `app.route({ method, url, handler })` register routes.
- `/crates/:id` declares a parameter, read in `req.params`. The query is in `req.query`.
- Return an object and Fastify sends it as JSON, with status 200. `reply.code(201)` changes the status.
- `app.inject({ method, url, payload })` makes the request inside the process and returns the response.
- To really listen, `await app.listen({ port, host })`. `app.ready()` only loads the plugins.
- See the Fastify docs, "Routes" and "Testing".
- Compare with the Axum extractors and rejections in `crates/server/src/content/routes.rs`.
```

```notes
3 = "The parameter arrives as text."
5 = "No port, no network."
```

## first_route.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
app.get<{ Params: { id: string } }>("/crates/:id", async (req) => {
  return { id: req.params.id, weight: 12 };
});
app.post("/crates", async (_req, reply) => {
  reply.code(201);
  return { created: true };
});
const one = await app.inject({ url: "/crates/7" });
console.log(one.statusCode, one.body);
const fresh = await app.inject({ method: "POST", url: "/crates" });
console.log(fresh.statusCode, fresh.json());
```

```output
200 {"id":"7","weight":12}
201 { created: true }
```

```notes
4 = "The generic is a type only: gone before it runs."
8 = "`reply.code` changes the status."
11 = "`inject` returns status and body."
```

# Validating the input

- The route schema describes the input.
- Input outside it becomes 400.
- The handler only sees checked data.

## idea.md

```md
# Validating the input
- `schema: { params, querystring, body }` uses JSON Schema.
- `required` lists what cannot be missing, and `type`, `minimum`, `maximum` and `maxLength` bound each value.
- On a mismatch, Fastify answers 400 with `error` and `message`, without calling the handler.
- By default it converts text to the asked type: `"3"` becomes `3` when the schema says `integer`.
- With `additionalProperties: false`, extra fields are removed by default, with no error.
- See the Fastify docs, "Validation and Serialization".
```

```notes
4 = "The 400 leaves before the handler."
6 = "Removing is not refusing."
```

## validate.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
const body = {
  type: "object",
  required: ["name", "count"],
  additionalProperties: false,
  properties: {
    name: { type: "string", minLength: 1 },
    count: { type: "integer", minimum: 1 },
  },
};
app.post("/orders", { schema: { body } }, async (req) => req.body);

for (const payload of [
  { name: "flour", count: "3", coupon: "x" },
  { name: "flour", count: 0 },
  { count: 1 },
]) {
  const r = await app.inject({ method: "POST", url: "/orders", payload });
  console.log(r.statusCode, r.json().message ?? r.body);
}
```

```output
200 {"name":"flour","count":3}
400 body/count must be >= 1
400 body must have required property 'name'
```

```notes
6 = "Required fields."
7 = "Fields off the list are dropped."
13 = "The handler runs only if the body passes."
```

## incident_field.log

{{quiz:c2-incident-1}}

# What leaves the server

- `response` declares the output shape.
- Undeclared fields are dropped.
- Serialization gets faster.

## idea.md

```md
# What leaves the server
- `schema: { response: { 200: ... } }` describes the response for each status.
- Fastify builds the JSON from the schema, so only declared properties go out.
- A `required` field missing from the object becomes a 500, not an incomplete response.
- With no schema, the whole object is serialized, what you did not mean to show included, such as a `password` hash.
- A `2xx` in place of the number covers every success status.
- See the Fastify docs, "Validation and Serialization".
```

```notes
3 = "The list is an allow list."
5 = "With no schema, whatever is there leaks."
```

## output.ts

```typescript
import Fastify from "fastify";

const app = Fastify();
const card = { nickname: "Bia", points: 40, remark: "internal only" };
const response = {
  200: {
    type: "object",
    required: ["nickname"],
    properties: { nickname: { type: "string" }, points: { type: "integer" } },
  },
};
app.get("/card", { schema: { response } }, async () => card);
app.get("/broken", { schema: { response } }, async () => ({ points: 1 }));

for (const url of ["/card", "/broken"]) {
  const r = await app.inject({ url });
  console.log(r.statusCode, r.body);
}
```

```output
200 {"nickname":"Bia","points":40}
500 {"statusCode":500,"error":"Internal Server Error","message":"\"nickname\" is required!"}
```

```notes
9 = "`remark` is not here, so it never leaves."
13 = "A required one is missing: 500."
```

## trap_profile.ts

{{quiz:c3-trap-1}}

## incident_gone.log

{{quiz:c3-incident-1}}

# Plugins, hooks and errors

- A plugin isolates routes and hooks.
- Hooks run at points of the cycle.
- One error handler answers for all.

## idea.md

```md
# Plugins, hooks and errors
- `app.register(plugin, { prefix })` creates a child context: its hooks and decorations do not apply outside.
- `onRequest` runs before the body is read, good for authentication. `preHandler` runs after validation.
- A hook that answers with `return reply.code(401).send(...)` ends the cycle there.
- `app.setErrorHandler` receives what routes and hooks throw. `error.statusCode` says if the client is at fault.
- On 500, log the error and return a generic text.
- The default Fastify handler sends the error message to the client, even on 500.
- See the Fastify docs, "Plugins", "Hooks" and "Errors".
```

```notes
2 = "The child does not leak into the parent."
5 = "One place for errors."
7 = "Mind the default."
```

## hooks.ts

```typescript
import Fastify, { type FastifyError } from "fastify";

const app = Fastify();
app.setErrorHandler((error: FastifyError, _req, reply) => {
  const status = error.statusCode ?? 500;
  if (status >= 500) console.log("log:", error.message);
  return reply.code(status).send({ error: status >= 500 ? "internal error" : error.message });
});
app.register(async (vault) => {
  vault.addHook("onRequest", async (req, reply) => {
    if (req.headers.key !== "open") return reply.code(401).send({ error: "no key" });
  });
  vault.get("/gold", async () => ({ bars: 2 }));
  vault.get("/fail", async () => { throw new Error("disk full"); });
});
app.get("/square", async () => ({ open: true }));

for (const [url, key] of [["/square", ""], ["/gold", ""], ["/gold", "open"], ["/fail", "open"]]) {
  const r = await app.inject({ url, headers: { key } });
  console.log(url, r.statusCode, r.body);
}
```

```output
/square 200 {"open":true}
/gold 401 {"error":"no key"}
/gold 200 {"bars":2}
log: disk full
/fail 500 {"error":"internal error"}
```

```notes
4 = "One place for errors."
10 = "The hook applies only inside the plugin."
16 = "Outside the plugin, no key needed."
```

## incident_handler.log

{{quiz:c4-incident-1}}

# Extra: types on routes

- The route generic types `req`.
- A type validates nothing at run time.
- Zod can check beyond JSON Schema.

## idea.md

```md
# Extra: types on routes
- `app.post<{ Body: Load }>` lets `tsc` know `req.body`. The type is gone before it runs.
- The schema is what checks at run time. Keep the two in agreement.
- Zod builds the validator and the type from one place, handy outside routes, as with environment variables.
- On routes, JSON Schema is Fastify's own path, and it serializes too.
- See the Fastify docs, "TypeScript".
```

```notes
2 = "The type exists only for the compiler."
3 = "Check and type together."
```

## typed.ts

```typescript
import Fastify from "fastify";

type Load = { volumes: number[] };
const app = Fastify();
app.post<{ Body: Load }>("/load", async (req) => {
  return { total: req.body.volumes.reduce((a, b) => a + b, 0) };
});
const r = await app.inject({
  method: "POST",
  url: "/load",
  payload: { volumes: ["4", "5"] },
});
console.log(r.statusCode, r.body);
```

```output
200 {"total":"045"}
```

```notes
3 = "A type only."
6 = "With no schema, strings are added as strings."
```
