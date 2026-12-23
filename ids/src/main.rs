//! ids: identificadores declarados con una macro.

use ids::{FilmId, HallId, TicketId, max_number, max_of};

fn main() {
    let film = FilmId::new(7);
    let hall = HallId::new(2);
    let ticket = TicketId::new(1_204);
    println!("película {film}, sala {hall}, entrada {ticket}");
    println!("número de película: {}", film.number());

    let sold = [12, 40, 7];
    println!("máximo vendido (función): {:?}", max_number(&sold));
    println!("máximo vendido (macro): {}", max_of!(sold[0], sold[1], sold[2]));
}
