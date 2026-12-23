//! refunds: cuánto se devuelve por una entrada según lo que falte para la sesión.

use refunds::{Ticket, refund};

fn main() {
    let tickets = [
        ("normal", Ticket { price: 45_000, promo: false }),
        ("de promoción", Ticket { price: 30_001, promo: true }),
    ];
    let moments = [
        ("dos días antes", 2 * 24 * 60),
        ("cinco horas antes", 5 * 60),
        ("una hora antes", 60),
        ("tras el inicio", -10),
    ];
    for (kind, ticket) in &tickets {
        println!("entrada {kind}, {}.{:02} ₽:", ticket.price / 100, ticket.price % 100);
        for (label, minutes) in moments {
            let back = refund(ticket, minutes);
            println!("  {label:<17} → {}.{:02} ₽", back / 100, back % 100);
        }
    }
}
