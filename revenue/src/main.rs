//! revenue: la recaudación del día, descuentos, horario e iteradores perezosos.

use revenue::{Sale, Showtimes, clock, discount, film_revenue};

fn sale(film: &str, seats: u32, price: u32) -> Sale {
    Sale { film: film.to_string(), seats, price }
}

fn main() {
    let sales = vec![
        sale("Stalker", 2, 40_000),
        sale("Solaris", 1, 40_000),
        sale("Stalker", 3, 34_000),
        sale("El espejo", 4, 20_000),
    ];

    let total: u64 = sales.iter().map(Sale::amount).sum();
    println!("recaudación del día: {} ₽", total / 100);
    println!("de ellos, Stalker: {} ₽", film_revenue(&sales, "Stalker") / 100);

    let student = discount(15);
    println!("entrada de estudiante: {} ₽", student(40_000) / 100);

    let mut seats_sold = 0;
    sales.iter().for_each(|s| seats_sold += s.seats);
    println!("asientos vendidos: {seats_sold}");

    let times: Vec<String> = Showtimes::new(10 * 60, 22 * 60, 135).map(clock).collect();
    println!("sesiones: {}", times.join(" "));

    println!("\nevaluación perezosa:");
    let first_evening = Showtimes::new(10 * 60, 22 * 60, 135)
        .inspect(|t| println!("  compruebo {}", clock(*t)))
        .find(|&t| t >= 18 * 60);
    if let Some(t) = first_evening {
        println!("primera sesión de noche: {}", clock(t));
    }
}
