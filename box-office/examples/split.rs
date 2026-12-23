//! Dos referencias mutables a salas distintas de un mismo array.
//!
//! Para ejecutarlo: `cargo run -p box-office --example split`.

use box_office::{empty_hall, render, seat_group};

fn main() {
    let mut halls = [empty_hall(2, 4), empty_hall(2, 6)];

    // split_at_mut(1) divide las salas en dos slices que no se solapan:
    // [0..1) y [1..2). Que no se solapan lo garantiza el propio método,
    // y el compilador se fía de su firma.
    let (left, right) = halls.split_at_mut(1);
    let small = &mut left[0];
    let big = &mut right[0];

    seat_group(small, 3);
    seat_group(big, 5);

    for (i, hall) in halls.iter().enumerate() {
        print!("sala {}\n{}", i + 1, render(hall));
    }
}
