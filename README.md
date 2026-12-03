# Lambdaria

Lambdaria is an open-source browser RPG for learning programming: a pixel-art
world where masters teach lessons and players study together, chat and face
each other in quiz duels. It is written in Rust from end to end: the server, the shared game
rules and the client, which runs in the browser as WebAssembly.

**Status:** pre-alpha. Nothing is playable yet; this is the project skeleton.

## Layout

| Path | What it is |
|---|---|
| `crates/shared` | `lambdaria-shared`: protocol, rules and path finding used by both sides |
| `crates/server` | `lambdaria-server`: the game server (the source of truth for results) |
| `crates/client` | `lambdaria-client`: the browser client |
| `content/` | Lessons, as data files |
| `docs/` | Design spec and plans |

## Running locally

You need [rustup](https://rustup.rs). The pinned toolchain in
`rust-toolchain.toml` installs itself, with the `wasm32-unknown-unknown`
target, the first time you run `cargo`.

```sh
cargo test --workspace          # run all tests
cargo run -p lambdaria-server   # start the server
```

The client is built with [Trunk](https://trunkrs.dev) once it has a UI:

```sh
cargo install trunk
cd crates/client && trunk serve
```

Before opening a pull request, make sure these pass:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

## License

- Code: dual-licensed under either [MIT](LICENSE-MIT) or
  [Apache-2.0](LICENSE-APACHE), at your option.
- Lessons in `content/`: [CC BY-SA 4.0](content/LICENSE).

Unless you state otherwise, any contribution you intentionally submit for
inclusion in this project, as defined in the Apache-2.0 license, is
dual-licensed as above, without any additional terms or conditions.
