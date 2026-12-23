//! La sala: las filas, la venta de asientos y la recaudación.

mod row;

use std::fmt;

use crate::money::Money;
use crate::report;
use row::Row;

/// Por qué no se vendió el asiento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SellError {
    /// En la sala no hay tal asiento.
    NoSuchSeat { row: usize, seat: usize },
    /// El asiento ya está vendido.
    AlreadySold { row: usize, seat: usize },
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::NoSuchSeat { row, seat } => write!(f, "no existe el asiento {row}-{seat}"),
            SellError::AlreadySold { row, seat } => {
                write!(f, "el asiento {row}-{seat} ya está vendido")
            }
        }
    }
}

impl std::error::Error for SellError {}

/// Una sala con un único precio de entrada.
///
/// Invariante: `sold` siempre es igual al número de asientos ocupados en todas las
/// filas. Por eso los campos son privados y solo cambian a través de `sell`.
#[derive(Debug, Clone)]
pub struct Hall {
    name: String,
    rows: Vec<Row>,
    price: Money,
    sold: usize,
}

impl Hall {
    /// Una sala vacía de `rows` filas con `seats` asientos cada una.
    pub fn new(name: &str, rows: usize, seats: usize, price: Money) -> Hall {
        Hall {
            name: name.to_string(),
            rows: (0..rows).map(|_| Row::new(seats)).collect(),
            price,
            sold: 0,
        }
    }

    /// Vende un asiento; la fila y el asiento se cuentan desde uno.
    pub fn sell(&mut self, row: usize, seat: usize) -> Result<Money, SellError> {
        let taken = row
            .checked_sub(1)
            .and_then(|r| self.rows.get_mut(r))
            .and_then(|r| r.take(seat))
            .ok_or(SellError::NoSuchSeat { row, seat })?;
        if !taken {
            return Err(SellError::AlreadySold { row, seat });
        }
        self.sold += 1;
        Ok(self.price)
    }

    /// Cuántos asientos se han vendido.
    pub fn sold(&self) -> usize {
        self.sold
    }

    /// La recaudación de la sala.
    pub fn revenue(&self) -> Money {
        self.price.times(self.sold)
    }

    /// Cuántos asientos libres hay en cada fila, por orden de filas.
    pub fn free_by_row(&self) -> Vec<usize> {
        self.rows.iter().map(Row::free).collect()
    }

    /// La línea para el informe de la taquilla.
    pub fn summary(&self) -> String {
        report::line(&self.name, self.sold, self.revenue())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_sold_seats() {
        let mut hall = Hall::new("Sala 1", 2, 3, Money::rubles(400));
        assert_eq!(hall.sell(1, 2), Ok(Money::rubles(400)));
        assert_eq!(hall.sell(1, 2), Err(SellError::AlreadySold { row: 1, seat: 2 }));
        assert_eq!(hall.sell(3, 1), Err(SellError::NoSuchSeat { row: 3, seat: 1 }));
        assert_eq!(hall.sold(), 1);
        assert_eq!(hall.free_by_row(), [2, 3]);
        assert_eq!(hall.summary(), "Sala 1: vendidos 1, recaudación 400,00 ₽");
    }
}
