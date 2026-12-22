# Cargo by port

Goes with the island **Collections, Iterators & Generics**.

The dock keeps a list of crates as pairs `(port, crate)`, two strings, in
the order they arrived. Write `cargo_by_port(arrivals)` that returns a
dictionary: each key is a port, and its value is the list of the crates for
that port, in the order they arrived.

- A crate name that shows up twice is listed twice.
- Only ports that appear in the list become keys; an empty list gives `{}`.
- Do not change the list you receive.
