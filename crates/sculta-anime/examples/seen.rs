//! What `picture.py face` asks of the engine, from the command line: `seen < seen.json`.

use std::io::Read;

fn main() {
    let mut text = String::new();
    std::io::stdin().read_to_string(&mut text).expect("text");
    match sculta_anime::seen::face(&text) {
        Ok(said) => println!("{said}"),
        Err(e) => {
            eprintln!("ERR {e}");
            std::process::exit(1);
        }
    }
}
