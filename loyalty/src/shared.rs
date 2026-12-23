//! Tarjetas que comparten una cuenta: `Rc<RefCell<…>>` y `Weak`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// La cuenta de puntos que comparte la familia.
#[derive(Debug, Default)]
pub struct Account {
    pub points: u64,
    /// Las tarjetas. `Weak`, para que cuenta y tarjetas no se retengan una a otra sin fin.
    cards: Vec<Weak<Card>>,
}

impl Account {
    /// Una cuenta nueva, ya en su envoltorio compartido.
    pub fn open(points: u64) -> Rc<RefCell<Account>> {
        Rc::new(RefCell::new(Account { points, cards: Vec::new() }))
    }

    /// Titulares de las tarjetas que todavía existen.
    pub fn holders(&self) -> Vec<String> {
        self.cards.iter().filter_map(Weak::upgrade).map(|card| card.holder.clone()).collect()
    }
}

/// La tarjeta de un familiar. Es dueña del nombre y comparte la cuenta con otras tarjetas.
#[derive(Debug)]
pub struct Card {
    pub holder: String,
    account: Rc<RefCell<Account>>,
    uses: Cell<u32>,
}

impl Card {
    /// Emite una tarjeta y la registra en la cuenta.
    pub fn issue(account: &Rc<RefCell<Account>>, holder: &str) -> Rc<Card> {
        let card = Rc::new(Card {
            holder: holder.to_string(),
            account: Rc::clone(account),
            uses: Cell::new(0),
        });
        account.borrow_mut().cards.push(Rc::downgrade(&card));
        card
    }

    /// Gasta puntos de la cuenta compartida. `false` si no hay puntos suficientes.
    pub fn spend(&self, points: u64) -> bool {
        let mut account = self.account.borrow_mut();
        if account.points < points {
            return false;
        }
        account.points -= points;
        self.uses.set(self.uses.get() + 1);
        true
    }

    /// El saldo de la cuenta compartida.
    pub fn balance(&self) -> u64 {
        self.account.borrow().points
    }

    /// Cuántas veces se gastaron puntos con la tarjeta.
    pub fn uses(&self) -> u32 {
        self.uses.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_share_one_account() {
        let account = Account::open(1_000);
        let anna = Card::issue(&account, "Anna");
        let boris = Card::issue(&account, "Boris");
        assert!(anna.spend(300));
        assert!(!boris.spend(800));
        assert!(boris.spend(700));
        assert_eq!(anna.balance(), 0);
        assert_eq!((anna.uses(), boris.uses()), (1, 1));
        drop(boris);
        assert_eq!(account.borrow().holders(), ["Anna"]);
        assert_eq!(Rc::strong_count(&account), 2);
    }
}
