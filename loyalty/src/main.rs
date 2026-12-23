//! loyalty: una promoción y una cuenta familiar, con Rc<RefCell> y con propiedad normal.

use std::rc::Rc;

use loyalty::Promo;
use loyalty::owned::Family;
use loyalty::shared::{Account, Card};

fn main() {
    let promo = Promo::Both(Box::new(Promo::Percent(10)), Box::new(Promo::Off(5_000)));
    println!("entrada con promoción: {} ₽", promo.apply(40_000) / 100);

    println!("\ncuenta compartida:");
    let account = Account::open(1_000);
    let anna = Card::issue(&account, "Anna");
    let boris = Card::issue(&account, "Boris");
    println!("  dueños de la cuenta: {}", Rc::strong_count(&account));
    anna.spend(300);
    boris.spend(200);
    println!("  saldo: {}, titulares: {:?}", boris.balance(), account.borrow().holders());
    drop(boris);
    println!("  tras perder Boris su tarjeta: {:?}", account.borrow().holders());
    println!("  dueños de la cuenta: {}", Rc::strong_count(&account));

    println!("\nfamilia sin punteros compartidos:");
    let mut family = Family::new(1_000);
    let anna = family.issue("Anna");
    let boris = family.issue("Boris");
    family.spend(anna, 300);
    family.spend(boris, 200);
    println!(
        "  saldo: {}, veces que {} gastó puntos: {}",
        family.points,
        family.holder(anna),
        family.uses(anna)
    );
}
