//! Tipos de entrada y estados de los asientos de una fila. Capítulo 11: enums y `match`.

use std::fmt;

/// Dinero en kopeks, como en el capítulo 10.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(u64);

impl Money {
    /// Cero rublos.
    pub const ZERO: Money = Money(0);

    /// Una cantidad entera de rublos.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// La suma de dos cantidades.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// El precio con un descuento del `percent` por ciento; los kopeks, hacia abajo.
    pub fn percent_off(self, percent: u8) -> Money {
        let keep = 100 - u64::from(percent.min(100));
        Money(self.0 * keep / 100)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// El tipo de entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ticket {
    /// Entrada completa.
    Adult,
    /// De estudiante, con carné de estudiante.
    Student,
    /// Infantil: gratis para menores de 6 años; desde los 6, a mitad de precio.
    Child { age: u8 },
    /// De invitación, gratis.
    Invitation,
}

impl Ticket {
    /// El descuento en porcentaje.
    pub fn discount(self) -> u8 {
        match self {
            Ticket::Adult => 0,
            Ticket::Student => 15,
            Ticket::Child { age } if age < 6 => 100,
            Ticket::Child { .. } => 50,
            Ticket::Invitation => 100,
        }
    }

    /// Si hay que enseñar un documento al entrar.
    pub fn needs_document(self) -> bool {
        match self {
            Ticket::Student | Ticket::Child { .. } => true,
            Ticket::Adult | Ticket::Invitation => false,
        }
    }

    /// El nombre para el recibo.
    pub fn label(self) -> &'static str {
        match self {
            Ticket::Adult => "de adulto",
            Ticket::Student => "de estudiante",
            Ticket::Child { .. } => "infantil",
            Ticket::Invitation => "de invitación",
        }
    }
}

/// El estado de un asiento. Cada estado tiene solo los datos que le corresponden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seat {
    /// Libre.
    Free,
    /// Reservado a un nombre.
    Reserved { name: String },
    /// Vendido: qué entrada y cuánto se pagó.
    Sold { ticket: Ticket, paid: Money },
}

/// Una fila de asientos.
#[derive(Debug, Clone)]
pub struct Row {
    seats: Vec<Seat>,
}

impl Row {
    /// Una fila de `len` asientos libres.
    pub fn new(len: usize) -> Row {
        Row { seats: vec![Seat::Free; len] }
    }

    /// El asiento con ese número, si existe.
    pub fn seat(&self, i: usize) -> Option<&Seat> {
        self.seats.get(i)
    }

    /// Reserva un asiento libre. `false` si el asiento no existe o no está libre.
    pub fn reserve(&mut self, i: usize, name: &str) -> bool {
        match self.seats.get_mut(i) {
            Some(seat @ Seat::Free) => {
                *seat = Seat::Reserved { name: name.to_string() };
                true
            }
            _ => false,
        }
    }

    /// Vende un asiento libre o reservado. Devuelve el precio.
    pub fn sell(&mut self, i: usize, ticket: Ticket, base: Money) -> Option<Money> {
        let seat = self.seats.get_mut(i)?;
        if let Seat::Sold { .. } = seat {
            return None;
        }
        let paid = base.percent_off(ticket.discount());
        *seat = Seat::Sold { ticket, paid };
        Some(paid)
    }

    /// Cancela una reserva o una venta. El resultado es el dinero que hay que devolver:
    /// `Some(Money::ZERO)` si era una reserva, `None` si no hay nada que cancelar.
    pub fn cancel(&mut self, i: usize) -> Option<Money> {
        let seat = self.seats.get_mut(i)?;
        let refund = match seat {
            Seat::Free => return None,
            Seat::Reserved { .. } => Money::ZERO,
            Seat::Sold { paid, .. } => *paid,
        };
        *seat = Seat::Free;
        Some(refund)
    }

    /// La recaudación de la fila.
    pub fn revenue(&self) -> Money {
        let mut total = Money::ZERO;
        for seat in &self.seats {
            if let Seat::Sold { paid, .. } = seat {
                total = total.plus(*paid);
            }
        }
        total
    }

    /// La fila en una cadena: `.` es libre, `r` es reservado, `x` es vendido.
    pub fn render(&self) -> String {
        self.seats
            .iter()
            .map(|seat| match seat {
                Seat::Free => '.',
                Seat::Reserved { .. } => 'r',
                Seat::Sold { .. } => 'x',
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discounts() {
        assert_eq!(Ticket::Adult.discount(), 0);
        assert_eq!(Ticket::Child { age: 5 }.discount(), 100);
        assert_eq!(Ticket::Child { age: 6 }.discount(), 50);
        assert!(Ticket::Student.needs_document());
        assert!(!Ticket::Invitation.needs_document());
    }

    #[test]
    fn reserved_seat_can_be_sold_but_not_reserved_again() {
        let mut row = Row::new(3);
        assert!(row.reserve(1, "Ivanov"));
        assert!(!row.reserve(1, "Petrov"));
        let base = Money::rubles(400);
        assert_eq!(row.sell(1, Ticket::Student, base), Some(Money::rubles(340)));
        assert_eq!(row.sell(1, Ticket::Adult, base), None);
        assert_eq!(row.render(), ".x.");
    }

    #[test]
    fn cancel_refunds_what_was_paid() {
        let mut row = Row::new(2);
        row.sell(0, Ticket::Child { age: 8 }, Money::rubles(400));
        row.reserve(1, "Sidorova");
        assert_eq!(row.revenue(), Money::rubles(200));
        assert_eq!(row.cancel(0), Some(Money::rubles(200)));
        assert_eq!(row.cancel(1), Some(Money::ZERO));
        assert_eq!(row.cancel(1), None);
        assert_eq!(row.cancel(9), None);
        assert_eq!(row.revenue(), Money::ZERO);
    }
}
