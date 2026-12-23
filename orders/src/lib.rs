//! Pedidos de entradas desde un archivo de texto. Capítulo 12: los errores como valores.
//!
//! La línea de un pedido es "fila asiento entrada", por ejemplo `3 5 estudiante`. En el
//! archivo, filas y asientos se cuentan desde uno, como en la entrada; dentro, desde cero.

use std::fmt;
use std::num::ParseIntError;

use thiserror::Error;

/// Dinero en kopeks, como en los capítulos 10–11.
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
    /// Completa.
    Adult,
    /// De estudiante, 15% de descuento.
    Student,
    /// Infantil, 50% de descuento.
    Child,
}

impl Ticket {
    /// El descuento en porcentaje.
    pub fn discount(self) -> u8 {
        match self {
            Ticket::Adult => 0,
            Ticket::Student => 15,
            Ticket::Child => 50,
        }
    }
}

/// Un pedido: la fila y el asiento (desde cero) y el tipo de entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub row: usize,
    pub seat: usize,
    pub ticket: Ticket,
}

/// Lo que puede estar mal en la línea de un pedido.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("se esperaba \"fila asiento entrada\", palabras: {0}")]
    WordCount(usize),
    #[error("\"{text}\" no es un número")]
    NotANumber { text: String, source: ParseIntError },
    #[error("las filas y los asientos se cuentan desde 1")]
    Zero,
    #[error("entrada desconocida \"{0}\"")]
    UnknownTicket(String),
}

/// Por qué no se ha podido vender un asiento.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SellError {
    #[error("no existe el asiento {seat} en la fila {row}")]
    NoSuchSeat { row: usize, seat: usize },
    #[error("el asiento {seat} de la fila {row} ya está vendido")]
    AlreadySold { row: usize, seat: usize },
}

/// Cualquier error al procesar un pedido.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OrderError {
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Sell(#[from] SellError),
}

/// Un error con el número de línea del archivo.
#[derive(Debug, PartialEq, Eq)]
pub struct LineError {
    pub line: usize,
    pub error: OrderError,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "línea {}: {}", self.line, self.error)
    }
}

/// Interpreta la línea de un pedido.
pub fn parse_order(line: &str) -> Result<Order, ParseError> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [row, seat, ticket] = words[..] else {
        return Err(ParseError::WordCount(words.len()));
    };
    Ok(Order { row: number(row)?, seat: number(seat)?, ticket: parse_ticket(ticket)? })
}

/// Convierte un número contado desde uno en un índice contado desde cero.
fn number(text: &str) -> Result<usize, ParseError> {
    let n: usize =
        text.parse().map_err(|source| ParseError::NotANumber { text: text.to_string(), source })?;
    n.checked_sub(1).ok_or(ParseError::Zero)
}

fn parse_ticket(word: &str) -> Result<Ticket, ParseError> {
    match word {
        "adulto" => Ok(Ticket::Adult),
        "estudiante" => Ok(Ticket::Student),
        "infantil" => Ok(Ticket::Child),
        other => Err(ParseError::UnknownTicket(other.to_string())),
    }
}

/// Una sala con el precio base de la entrada.
#[derive(Debug, Clone)]
pub struct Hall {
    seats: Vec<Vec<bool>>,
    base: Money,
}

impl Hall {
    /// Una sala vacía de `rows` filas con `cols` asientos cada una.
    pub fn new(rows: usize, cols: usize, base: Money) -> Hall {
        Hall { seats: vec![vec![false; cols]; rows], base }
    }

    /// Vende el asiento del pedido y devuelve el precio.
    pub fn sell(&mut self, order: Order) -> Result<Money, SellError> {
        let human = (order.row + 1, order.seat + 1);
        let seat = self
            .seats
            .get_mut(order.row)
            .and_then(|row| row.get_mut(order.seat))
            .ok_or(SellError::NoSuchSeat { row: human.0, seat: human.1 })?;
        if *seat {
            return Err(SellError::AlreadySold { row: human.0, seat: human.1 });
        }
        *seat = true;
        Ok(self.base.percent_off(order.ticket.discount()))
    }
}

/// El resultado de procesar el archivo: qué se ha vendido, qué no y cuánto se ha recaudado.
#[derive(Debug, Default)]
pub struct Report {
    pub sold: Vec<(Order, Money)>,
    pub errors: Vec<LineError>,
}

impl Report {
    /// La recaudación de las entradas vendidas.
    pub fn revenue(&self) -> Money {
        self.sold.iter().fold(Money::ZERO, |total, (_, paid)| total.plus(*paid))
    }
}

/// Procesa todas las líneas. Se salta las vacías y las que empiezan por `#`.
/// Un error en una línea no detiene las demás.
pub fn process(hall: &mut Hall, text: &str) -> Report {
    let mut report = Report::default();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match handle(hall, line) {
            Ok(sale) => report.sold.push(sale),
            Err(error) => report.errors.push(LineError { line: i + 1, error }),
        }
    }
    report
}

fn handle(hall: &mut Hall, line: &str) -> Result<(Order, Money), OrderError> {
    let order = parse_order(line)?;
    let paid = hall.sell(order)?;
    Ok((order, paid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_good_line() {
        let order = parse_order("3 5 estudiante").unwrap();
        assert_eq!(order, Order { row: 2, seat: 4, ticket: Ticket::Student });
    }

    #[test]
    fn reports_what_is_wrong() {
        assert_eq!(parse_order("3 5"), Err(ParseError::WordCount(2)));
        assert_eq!(parse_order("0 1 adulto"), Err(ParseError::Zero));
        assert_eq!(
            parse_order("3 5 jubilado"),
            Err(ParseError::UnknownTicket("jubilado".to_string()))
        );
        let err = parse_order("3 x infantil").unwrap_err();
        assert_eq!(err.to_string(), "\"x\" no es un número");
    }

    #[test]
    fn bad_lines_do_not_stop_the_rest() {
        let mut hall = Hall::new(2, 2, Money::rubles(400));
        let report = process(&mut hall, "1 1 adulto\n1 1 infantil\n\n9 9 adulto\n2 2 infantil\n");
        assert_eq!(report.sold.len(), 2);
        assert_eq!(report.revenue(), Money::rubles(600));
        let messages: Vec<String> = report.errors.iter().map(|e| e.to_string()).collect();
        assert_eq!(
            messages,
            [
                "línea 2: el asiento 1 de la fila 1 ya está vendido",
                "línea 4: no existe el asiento 9 en la fila 9",
            ]
        );
    }
}
