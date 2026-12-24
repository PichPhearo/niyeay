//! Type Romanized Khmer words and see the suggestions.
//!
//! ```text
//! cargo run --release -p niyeay-transliteration --example try_it -- DICTIONARY
//! ```

use std::{
    env,
    error::Error,
    io::{self, BufRead, Write},
    path::Path,
    sync::Arc,
};

use niyeay_dictionary::Dictionary;
use niyeay_transliteration::Engine;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = env::args().nth(1).unwrap_or("data/dictionary".to_owned());
    let engine = Arc::new(Engine::new(&Dictionary::load(Path::new(&folder))?));
    println!("Type one word and press Enter. An empty line quits.");
    let mut lines = io::stdin().lock().lines();
    loop {
        print!("> ");
        io::stdout().flush()?;
        let line = lines.next().transpose()?.unwrap_or_default();
        if line.trim().is_empty() {
            return Ok(());
        }
        for (number, candidate) in engine.convert(line.trim(), 5).iter().enumerate() {
            println!("  {}. {}", number + 1, candidate.text);
        }
    }
}
