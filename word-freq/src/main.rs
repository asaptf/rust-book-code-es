//! word-freq: imprime las palabras más frecuentes de un archivo de texto.
//!
//! Uso: `word-freq <archivo> [cantidad]`, 10 palabras por defecto.

use std::env;
use std::fs;
use std::process::ExitCode;

use word_freq::{count_words, top_words};

const USAGE: &str = "uso: word-freq <archivo> [cantidad]";

fn main() -> ExitCode {
    let mut args = env::args().skip(1);

    let Some(path) = args.next() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };

    let n = match args.next() {
        None => 10,
        Some(arg) => match arg.parse::<usize>() {
            Ok(n) => n,
            Err(_) => {
                eprintln!("'{arg}' no es un número\n{USAGE}");
                return ExitCode::FAILURE;
            }
        },
    };

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("no se pudo leer {path}: {err}");
            return ExitCode::FAILURE;
        }
    };

    let counts = count_words(&text);
    for (word, count) in top_words(&counts, n) {
        println!("{count:>6}  {word}");
    }
    ExitCode::SUCCESS
}
