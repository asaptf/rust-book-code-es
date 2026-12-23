//! `process::exit` no llama a `Drop`, y el búfer no llega a escribirse.
//!
//! Para ejecutarlo: `cargo run -p multiplex --example exit_buffer -- <archivo> [exit]`.

use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::process::{self, ExitCode};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("uso: exit_buffer <archivo> [exit]");
        return ExitCode::FAILURE;
    };
    let exit_early = args.next().as_deref() == Some("exit");

    let file = match File::create(&path) {
        Ok(file) => file,
        Err(err) => {
            eprintln!("no se pudo crear {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    let mut out = BufWriter::new(file);
    for row in 1..=5 {
        if let Err(err) = writeln!(out, "fila {row}: vendida") {
            eprintln!("error de escritura: {err}");
            return ExitCode::FAILURE;
        }
    }

    if exit_early {
        process::exit(0); // no se llamará al Drop de `out`
    }
    ExitCode::SUCCESS // `out` saldrá de su ámbito y escribirá lo que queda en el búfer
}
