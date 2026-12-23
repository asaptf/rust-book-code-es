//! bookings: la cartelera del día, las reservas y la lista de espera.

use bookings::{Bookings, Schedule, Seat, Time};

fn main() {
    let mut day = Schedule::default();
    day.add(Time::at(21, 45), "Solaris");
    day.add(Time::at(12, 0), "El espejo");
    day.add(Time::at(19, 30), "Stalker");
    day.add(Time::at(16, 15), "Andrei Rublev");

    let now = Time::at(17, 0);
    println!("a partir de las {now}:");
    for (time, title) in day.from(now) {
        println!("  {time} \"{title}\"");
    }

    let mut hall = Bookings::default();
    let requests = [
        ("Anna", Seat { row: 5, number: 7 }),
        ("Anna", Seat { row: 5, number: 8 }),
        ("Boris", Seat { row: 5, number: 8 }),
        ("Vera", Seat { row: 2, number: 1 }),
    ];
    for (name, seat) in requests {
        if let Err(error) = hall.book(name, seat) {
            println!("{name}: {error}, pasa a la lista de espera");
            hall.wait(name);
        }
    }
    for (name, seat) in hall.cancel("Anna") {
        println!("Anna cancela, el asiento {seat} es para {name}");
    }
    for (name, count) in hall.report() {
        println!("{name}: {count} asiento(s)");
    }
}
