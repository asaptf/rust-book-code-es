//! Etiquetas de bucles: la misma búsqueda que `find_block`, pero por fuerza bruta.
//!
//! Para ejecutarlo: `cargo run -p cinema --example labels`.

use cinema::{COLS, Hall, ROWS, find_block, row_order};

/// Recorremos todos los asientos iniciales y desde cada uno comprobamos `n` asientos.
/// Si hay uno ocupado, dejamos ese inicio y pasamos al siguiente.
fn find_with_continue(hall: Hall, n: usize) -> Option<(usize, usize)> {
    if n == 0 || n > COLS {
        return None;
    }
    for row in row_order(ROWS) {
        'start: for start in 0..=COLS - n {
            for taken in hall[row].into_iter().skip(start).take(n) {
                if taken {
                    continue 'start;
                }
            }
            return Some((row, start));
        }
    }
    None
}

/// Lo mismo sin una función aparte: un bloque con etiqueta es una expresión,
/// y `break 'search valor` sale de todos los bucles a la vez.
fn main() {
    let mut hall = [[false; COLS]; ROWS];
    hall[2][3] = true;
    let n = 4;

    let found = 'search: {
        if n == 0 || n > COLS {
            break 'search None;
        }
        for row in row_order(ROWS) {
            'start: for start in 0..=COLS - n {
                for taken in hall[row].into_iter().skip(start).take(n) {
                    if taken {
                        continue 'start;
                    }
                }
                break 'search Some((row, start));
            }
        }
        None
    };

    println!("bloque 'search:   {found:?}");
    println!("continue 'start:  {:?}", find_with_continue(hall, n));
    println!("find_block:       {:?}", find_block(hall, n));
}
