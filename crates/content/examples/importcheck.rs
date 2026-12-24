use std::path::Path;
use lambdaria_content::bundle;
use lambdaria_content::cross::QuizOnly;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match bundle::build(Path::new(&a[1]), Some(Path::new(&a[2])), None, QuizOnly::Skip) {
        Ok(b) => println!("IMPORT OK skipped={}", b.skipped.len()),
        Err(e) => { for x in &e { println!("ERR {x}"); } println!("IMPORT FAIL {} errors", e.len()); }
    }
}
