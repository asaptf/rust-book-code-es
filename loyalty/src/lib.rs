//! Puntos del cine: promociones y una cuenta familiar con tarjetas, hecha de dos maneras.

pub mod owned;
pub mod shared;

/// Promoción sobre un precio en kopeks. `Both` aplica dos promociones seguidas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Promo {
    Percent(u64),
    Off(u64),
    Both(Box<Promo>, Box<Promo>),
}

impl Promo {
    /// El precio después de la promoción, nunca por debajo de cero.
    pub fn apply(&self, price: u64) -> u64 {
        match self {
            Promo::Percent(p) => price - price * (*p).min(100) / 100,
            Promo::Off(off) => price.saturating_sub(*off),
            Promo::Both(first, second) => second.apply(first.apply(price)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_promo_applies_in_order() {
        let promo = Promo::Both(Box::new(Promo::Percent(10)), Box::new(Promo::Off(5_000)));
        assert_eq!(promo.apply(40_000), 31_000);
        assert_eq!(Promo::Off(50_000).apply(40_000), 0);
    }
}
