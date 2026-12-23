//! cinema: sienta a un grupo en la sala y dibuja el plano.
//!
//! Uso: `cinema <cuántas personas>`.

use std::env;
use std::process;

use cinema::{COLS, Hall, ROWS, seat_group, total_price};

const USAGE: &str = "uso: cinema <cuántas personas>";

/// Imprime cómo se usa y termina el programa. El control ya no vuelve,
/// por eso el tipo del resultado es `!`.
fn usage() -> ! {
    eprintln!("{USAGE}");
    process::exit(2);
}

/// La sala al empezar la sesión: parte de las entradas ya está vendida.
fn sold_so_far() -> Hall {
    let mut hall = [[false; COLS]; ROWS];
    for (row, col) in [(0, 3), (1, 1), (1, 2), (2, 3), (2, 4), (3, 0), (3, 7), (4, 5)] {
        hall[row][col] = true;
    }
    hall
}

/// Plano de la sala: `x` es vendido antes, `*` son nuestros asientos, `.` es libre.
fn render(before: Hall, after: Hall) -> String {
    let mut out = String::from("   pantalla\n");
    for row in 0..ROWS {
        out.push_str(&format!("{} ", row + 1));
        for col in 0..COLS {
            let mark = if before[row][col] {
                'x'
            } else if after[row][col] {
                '*'
            } else {
                '.'
            };
            out.push(mark);
        }
        out.push('\n');
    }
    out
}

fn main() {
    let Some(arg) = env::args().nth(1) else { usage() };
    let n: usize = match arg.parse() {
        Ok(n) if n > 0 => n,
        _ => usage(),
    };

    let hall = sold_so_far();
    let Some((after, blocks)) = seat_group(hall, n) else {
        eprintln!("no hay asientos suficientes para {n} personas");
        process::exit(1);
    };

    print!("{}", render(hall, after));
    for (row, start, size) in &blocks {
        println!("fila {}, asientos {}–{}", row + 1, start + 1, start + size);
    }
    if let Some(total) = total_price(&blocks) {
        println!("total {} ₽ {:02} kopeks", total / 100, total % 100);
    }
}
