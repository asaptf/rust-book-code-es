//! seating: sienta a varios grupos en una sala pequeña y dibuja el plano.

use seating::{Hall, Seat, allocate};

fn main() {
    let mut hall = Hall::new(5, 10);
    for size in [4, 2, 3, 6, 8] {
        match allocate(&hall, size) {
            Some(block) => {
                let first = block[0];
                let last = block[block.len() - 1];
                println!(
                    "grupo de {size}: fila {}, asientos {}–{}",
                    first.row, first.number, last.number
                );
                for seat in block {
                    hall.take(seat);
                }
            }
            None => println!("grupo de {size}: no hay asientos"),
        }
    }
    println!();
    for row in 1..=hall.rows() {
        let line: String = (1..=hall.seats_per_row())
            .map(|number| if hall.is_free(Seat { row, number }) { '·' } else { '■' })
            .collect();
        println!("fila {row}  {line}");
    }
}
