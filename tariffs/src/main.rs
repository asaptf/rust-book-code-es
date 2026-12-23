//! tariffs: tres recibos, de entradas, de la cafetería y de combos.

use tariffs::{Combo, Money, Snack, Ticket, most_expensive, receipt};

fn main() {
    let tickets = [Ticket::Adult, Ticket::Student, Ticket::Child];
    println!("{}\n", receipt(&tickets));

    let snacks: Vec<Snack> = [("palomitas", "260"), ("limonada", "149.90"), ("nueces", "99,5")]
        .into_iter()
        .map(|(name, price)| match price.parse::<Money>() {
            Ok(price) => Snack { name: name.to_string(), price },
            Err(error) => Snack { name: format!("{name} ({error})"), price: Money::default() },
        })
        .collect();
    println!("{}\n", receipt(&snacks));
    if let Some(top) = most_expensive(&snacks) {
        println!("lo más caro: {}\n", top.name);
    }

    let combos = [
        Combo { first: Ticket::Adult, second: snacks[0].clone() },
        Combo { first: Ticket::Child, second: snacks[1].clone() },
    ];
    println!("{}", receipt(&combos));
}
