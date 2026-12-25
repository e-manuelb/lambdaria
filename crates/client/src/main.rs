//! The page's program, which Trunk compiles to WebAssembly. All of it is in
//! `lib.rs`.

// Book ch. 7 (packages and crates): one package may hold a library and any
// number of programs, and each program calls the library like any other crate.
fn main() {
    lambdaria_client::open_game();
}
