//! multiplex: vende entradas a un grupo tras otro y muestra la sala.

use multiplex::{empty_hall, free_seats, render, seat_group};

fn main() {
    let mut hall = empty_hall(5, 8);

    for n in [4, 6, 11, 30, 2] {
        hall = match seat_group(hall, n) {
            Ok((after, blocks)) => {
                println!("{n:>2} personas: {blocks:?}");
                after
            }
            Err(back) => {
                println!("{n:>2} personas: no hay asientos");
                back
            }
        };
    }

    print!("{}", render(&hall));
    println!("libres: {}", free_seats(&hall));
}
