//! El recibo mixto de la taquilla: entradas, cafetería y cupones en una sola lista.

use std::fmt;

/// Dinero en kopeks; puede ser negativo (el descuento de un cupón).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money(i64);

impl Money {
    /// Un número entero de rublos.
    pub fn rubles(rubles: i32) -> Money {
        Money(i64::from(rubles) * 100)
    }

    /// La suma de dos importes.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        write!(f, "{sign}{},{:02} ₽", abs / 100, abs % 100)
    }
}

/// Un artículo del recibo.
pub trait Item {
    /// El precio del artículo; en un cupón es negativo.
    fn price(&self) -> Money;

    /// El nombre que se imprime en el recibo.
    fn label(&self) -> String;
}

/// Una entrada para una sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub film: String,
    pub price: Money,
}

impl Item for Ticket {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        format!("entrada \"{}\"", self.film)
    }
}

/// Un producto de la cafetería.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snack {
    pub name: String,
    pub price: Money,
}

impl Item for Snack {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        self.name.clone()
    }
}

/// Un cupón de descuento fijo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coupon {
    pub code: String,
    pub discount: Money,
}

impl Item for Coupon {
    fn price(&self) -> Money {
        Money(-self.discount.0)
    }

    fn label(&self) -> String {
        format!("cupón {}", self.code)
    }
}

/// Un recibo con artículos de distintos tipos.
#[derive(Default)]
pub struct Receipt {
    items: Vec<Box<dyn Item>>,
}

impl Receipt {
    /// Añade un artículo de cualquier tipo que implemente [`Item`].
    pub fn add(&mut self, item: impl Item + 'static) -> &mut Receipt {
        self.items.push(Box::new(item));
        self
    }

    /// El total del recibo.
    pub fn total(&self) -> Money {
        self.items.iter().fold(Money::default(), |sum, item| sum.plus(item.price()))
    }

    /// El recibo completo: una línea por artículo y el total.
    pub fn render(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{:<24}{:>12}\n", item.label(), item.price().to_string()));
        }
        text.push_str(&format!("{:<24}{:>12}", "total", self.total().to_string()));
        text
    }
}

/// El mismo artículo, pero como enum: el conjunto de variantes es cerrado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Ticket(Ticket),
    Snack(Snack),
    Coupon(Coupon),
}

impl Item for Line {
    fn price(&self) -> Money {
        match self {
            Line::Ticket(t) => t.price(),
            Line::Snack(s) => s.price(),
            Line::Coupon(c) => c.price(),
        }
    }

    fn label(&self) -> String {
        match self {
            Line::Ticket(t) => t.label(),
            Line::Snack(s) => s.label(),
            Line::Coupon(c) => c.label(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn popcorn() -> Snack {
        Snack { name: "palomitas".to_string(), price: Money::rubles(260) }
    }

    #[test]
    fn mixed_receipt_sums_all_items() {
        let mut receipt = Receipt::default();
        receipt
            .add(Ticket { film: "Stalker".to_string(), price: Money::rubles(400) })
            .add(popcorn())
            .add(Coupon { code: "CINE100".to_string(), discount: Money::rubles(100) });
        assert_eq!(receipt.total(), Money::rubles(560));
    }

    #[test]
    fn enum_and_trait_object_agree() {
        let lines = [
            Line::Snack(popcorn()),
            Line::Coupon(Coupon { code: "A".to_string(), discount: Money::rubles(60) }),
        ];
        let mut receipt = Receipt::default();
        for line in lines.clone() {
            receipt.add(line);
        }
        let by_enum = lines.iter().fold(Money::default(), |sum, l| sum.plus(l.price()));
        assert_eq!(receipt.total(), by_enum);
        assert_eq!(format!("{}", Money::rubles(-60)), "-60,00 ₽");
    }
}
