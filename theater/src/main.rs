//! theater: vende unos cuantos asientos e imprime el informe de la sala.

use theater::{Hall, Money};

fn main() {
    let mut hall = Hall::new("Sala 2", 3, 6, Money::rubles(450));
    for (row, seat) in [(2, 3), (2, 4), (2, 4), (4, 1), (3, 6)] {
        match hall.sell(row, seat) {
            Ok(price) => println!("fila {row}, asiento {seat}: {price}"),
            Err(error) => println!("fila {row}, asiento {seat}: {error}"),
        }
    }
    println!("{}", hall.summary());
}
