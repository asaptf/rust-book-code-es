//! till: un recibo mixto con dos entradas, productos de cafetería y un cupón.

use till::{Coupon, Money, Receipt, Snack, Ticket};

fn main() {
    let mut receipt = Receipt::default();
    receipt
        .add(Ticket { film: "Stalker".to_string(), price: Money::rubles(400) })
        .add(Ticket { film: "Stalker".to_string(), price: Money::rubles(340) })
        .add(Snack { name: "palomitas".to_string(), price: Money::rubles(260) })
        .add(Snack { name: "limonada".to_string(), price: Money::rubles(150) })
        .add(Coupon { code: "CINE100".to_string(), discount: Money::rubles(100) });
    println!("{}", receipt.render());
}
