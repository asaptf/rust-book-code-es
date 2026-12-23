//! showtime: una sesión, la venta de entradas con descuento y la recaudación.

use showtime::{Hall, Money, Show};

fn main() {
    let Some(mut show) = Show::builder("Stalker")
        .time("19:30")
        .hall(Hall::new("Sala 2", 5, 8))
        .price(Money::rubles(350))
        .build()
    else {
        eprintln!("la sesión no se ha montado: hacen falta sala y precio");
        return;
    };
    println!("{}", show.summary());

    for (row, col, percent, who) in
        [(2, 3, 0, "adulto"), (2, 4, 15, "estudiante"), (2, 4, 0, "adulto")]
    {
        match show.sell(row, col, percent) {
            Some(paid) => println!("fila {}, asiento {}: {who}, {paid}", row + 1, col + 1),
            None => println!("fila {}, asiento {}: ocupado", row + 1, col + 1),
        }
    }
    println!("{} asientos libres, recaudación {}", show.hall().free_seats(), show.revenue());
}
