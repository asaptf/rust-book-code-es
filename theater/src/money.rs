//! Dinero en kopeks.

use std::fmt;

/// Un importe en kopeks. El campo es privado: `Money` solo se crea a través de los
/// métodos, por eso no hay rublos fraccionarios ni importes negativos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money(u64);

impl Money {
    /// Cero rublos.
    pub const ZERO: Money = Money(0);

    /// Un número entero de rublos.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// La suma de dos importes.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// El importe multiplicado por el número de entradas.
    pub fn times(self, count: usize) -> Money {
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        Money(self.0.saturating_mul(count))
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}
