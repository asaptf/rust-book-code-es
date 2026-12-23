//! Precios de las entradas y de la cafetería del cine.
//!
//! Todo lo que tiene precio implementa el trait [`Priced`]. Las funciones del recibo son
//! genéricas: les da igual recibir una entrada, unas palomitas o un combo.

use std::fmt;
use std::iter::Sum;
use std::ops::Add;
use std::str::FromStr;

/// Dinero en kopeks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(u64);

impl Money {
    /// Un número entero de rublos.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// El precio con un descuento del `percent` por ciento, redondeado al kopek inferior.
    pub fn percent_off(self, percent: u8) -> Money {
        let keep = 100 - u64::from(percent.min(100));
        Money(self.0 * keep / 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::default(), Add::add)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// Por qué la cadena no se convirtió en un precio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseMoneyError {
    /// Cadena vacía o caracteres de más.
    Malformed(String),
    /// Más de dos cifras después de la coma.
    TooPrecise(String),
    /// El importe no cabe en un `u64` de kopeks.
    TooLarge(String),
}

impl fmt::Display for ParseMoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseMoneyError::Malformed(s) => write!(f, "\"{s}\" no es un importe"),
            ParseMoneyError::TooPrecise(s) => write!(f, "\"{s}\" tiene más de dos decimales"),
            ParseMoneyError::TooLarge(s) => write!(f, "\"{s}\" es un importe excesivo"),
        }
    }
}

impl std::error::Error for ParseMoneyError {}

impl FromStr for Money {
    type Err = ParseMoneyError;

    /// Lee "350", "350.5", "350,50". Solo cifras, sin signo.
    fn from_str(text: &str) -> Result<Money, ParseMoneyError> {
        let malformed = || ParseMoneyError::Malformed(text.to_string());
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        let (whole, frac) = match text.split_once(['.', ',']) {
            Some((whole, frac)) if digits(frac) => (whole, frac),
            Some(_) => return Err(malformed()),
            None => (text, ""),
        };
        if !digits(whole) {
            return Err(malformed());
        }
        if frac.len() > 2 {
            return Err(ParseMoneyError::TooPrecise(text.to_string()));
        }
        let too_large = || ParseMoneyError::TooLarge(text.to_string());
        let rubles: u64 = whole.parse().map_err(|_| too_large())?;
        // Un "5" después de la coma son 50 kopeks, no 5.
        let kopecks: u64 = format!("{frac:0<2}").parse().map_err(|_| malformed())?;
        rubles
            .checked_mul(100)
            .and_then(|k| k.checked_add(kopecks))
            .map(Money)
            .ok_or_else(too_large)
    }
}

/// Todo lo que se vende en la taquilla.
pub trait Priced {
    /// El precio de una unidad.
    fn price(&self) -> Money;

    /// El nombre para el recibo.
    fn label(&self) -> String;

    /// La línea del recibo. Implementación por defecto; los tipos pueden redefinirla.
    fn line(&self) -> String {
        format!("{:<30}{:>12}", self.label(), self.price().to_string())
    }
}

/// El tipo de entrada, con un precio base de 400 ₽.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ticket {
    Adult,
    Student,
    Child,
}

impl Priced for Ticket {
    fn price(&self) -> Money {
        let base = Money::rubles(400);
        match self {
            Ticket::Adult => base,
            Ticket::Student => base.percent_off(15),
            Ticket::Child => base.percent_off(50),
        }
    }

    fn label(&self) -> String {
        let name = match self {
            Ticket::Adult => "de adulto",
            Ticket::Student => "de estudiante",
            Ticket::Child => "infantil",
        };
        format!("entrada {name}")
    }
}

/// Un producto de la cafetería.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snack {
    pub name: String,
    pub price: Money,
}

impl Priced for Snack {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        self.name.clone()
    }
}

/// Un combo de dos artículos con un 10% de descuento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Combo<A, B> {
    pub first: A,
    pub second: B,
}

impl<A: Priced, B: Priced> Priced for Combo<A, B> {
    fn price(&self) -> Money {
        (self.first.price() + self.second.price()).percent_off(10)
    }

    fn label(&self) -> String {
        format!("{} + {}", self.first.label(), self.second.label())
    }
}

/// La suma de todos los artículos.
pub fn total<T: Priced>(items: &[T]) -> Money {
    items.iter().map(Priced::price).sum()
}

/// El artículo más caro.
pub fn most_expensive<T>(items: &[T]) -> Option<&T>
where
    T: Priced,
{
    items.iter().max_by_key(|item| item.price())
}

/// El recibo: una línea por artículo y el total.
pub fn receipt(items: &[impl Priced]) -> String {
    let mut text = String::new();
    for item in items {
        text.push_str(&item.line());
        text.push('\n');
    }
    text.push_str(&format!("{:<30}{:>12}", "total", total(items).to_string()));
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_parses_without_floats() {
        assert_eq!("19.99".parse(), Ok(Money(1999)));
        assert_eq!("350,5".parse(), Ok(Money(35050)));
        assert_eq!("400".parse(), Ok(Money::rubles(400)));
        assert!(matches!("1.999".parse::<Money>(), Err(ParseMoneyError::TooPrecise(_))));
        for bad in ["", "-1", "1.", ".5", "12a", "1 000"] {
            assert!(matches!(bad.parse::<Money>(), Err(ParseMoneyError::Malformed(_))), "{bad}");
        }
        assert!(matches!("184467440737095517".parse::<Money>(), Err(ParseMoneyError::TooLarge(_))));
    }

    #[test]
    fn generic_functions_work_for_any_priced_type() {
        let tickets = [Ticket::Adult, Ticket::Child, Ticket::Student];
        assert_eq!(total(&tickets), Money::rubles(940));
        assert_eq!(most_expensive(&tickets), Some(&Ticket::Adult));
        let combo = Combo {
            first: Ticket::Student,
            second: Snack { name: "palomitas".to_string(), price: Money::rubles(260) },
        };
        assert_eq!(combo.price(), Money::rubles(540));
        assert_eq!(total::<Snack>(&[]), Money::default());
    }
}
