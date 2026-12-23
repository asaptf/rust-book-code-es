//! La misma familia sin punteros compartidos: los datos son suyos, la tarjeta es un número.

/// El número de una tarjeta dentro de la familia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardId(usize);

/// Una familia: una cuenta, la lista de titulares y cuántas veces se usó cada tarjeta.
#[derive(Debug, Default)]
pub struct Family {
    pub points: u64,
    holders: Vec<String>,
    uses: Vec<u32>,
}

impl Family {
    pub fn new(points: u64) -> Family {
        Family { points, ..Family::default() }
    }

    /// Emite una tarjeta y devuelve su número.
    pub fn issue(&mut self, holder: &str) -> CardId {
        self.holders.push(holder.to_string());
        self.uses.push(0);
        CardId(self.holders.len() - 1)
    }

    /// Gasta puntos con una tarjeta. `false` si no hay puntos suficientes.
    pub fn spend(&mut self, card: CardId, points: u64) -> bool {
        if self.points < points {
            return false;
        }
        self.points -= points;
        self.uses[card.0] += 1;
        true
    }

    pub fn holder(&self, card: CardId) -> &str {
        &self.holders[card.0]
    }

    pub fn uses(&self, card: CardId) -> u32 {
        self.uses[card.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_spends_from_one_account() {
        let mut family = Family::new(1_000);
        let anna = family.issue("Anna");
        let boris = family.issue("Boris");
        assert!(family.spend(anna, 300));
        assert!(!family.spend(boris, 800));
        assert_eq!(family.points, 700);
        assert_eq!((family.uses(anna), family.holder(boris)), (1, "Boris"));
    }
}
