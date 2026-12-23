//! Dos préstamos de RefCell a la vez: compila y entra en panic al ejecutarse.

use loyalty::shared::{Account, Card};

fn main() {
    let account = Account::open(1_000);
    let anna = Card::issue(&account, "Anna");
    let reading = account.borrow();
    println!("titulares: {:?}", reading.holders());
    anna.spend(100);
    println!("saldo: {}", reading.points);
}
