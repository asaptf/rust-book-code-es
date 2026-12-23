//! box-office: dos salas, venta de entradas y traslado de una sesión a otra sala.

use box_office::{emptiest, empty_hall, render, seat_group, transfer};

fn main() {
    let mut halls = vec![empty_hall(4, 6), empty_hall(5, 8)];

    for n in [3, 5, 2] {
        if let Some(blocks) = seat_group(&mut halls[0], n) {
            println!("sala 1, {n} personas: {blocks:?}");
        }
    }
    print!("{}", render(&halls[0]));

    if let Some(hall) = emptiest(&halls) {
        println!("la sala con más asientos libres tiene {} filas", hall.len());
    }

    println!("la sala 1 se cierra, pasamos a los espectadores a la sala 2");
    match transfer(&mut halls, 0, 1) {
        Some(blocks) => println!("asientos nuevos: {blocks:?}"),
        None => println!("en la sala 2 no hay asientos suficientes"),
    }
    print!("{}", render(&halls[1]));
}
