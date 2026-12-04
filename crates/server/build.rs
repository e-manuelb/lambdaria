//! Build script: tells Cargo to rebuild the server when a migration file
//! changes. `sqlx::migrate!` reads `migrations/` while compiling, but Cargo
//! only watches Rust sources by itself, so without this line a new
//! migration would be missing from the binary until another source changed.

fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
