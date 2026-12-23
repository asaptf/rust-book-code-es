//! La lista de asientos que el taquillero escribe en una sola cadena: `A1-A4,Б7,Б8`.
//!
//! Un elemento es un asiento (`Б7`) o un rango de asientos de una misma fila (`A1-A4`).
//! La fila es una letra mayúscula, latina o rusa; el número va de 1 a [`MAX_NUMBER`].
//! Se admiten espacios alrededor de los elementos. De una vez se pueden elegir como mucho
//! [`MAX_SEATS`] asientos.

use std::fmt;

/// El número de asiento más alto de una fila.
pub const MAX_NUMBER: u16 = 999;

/// Cuántos asientos se pueden elegir de una vez.
pub const MAX_SEATS: usize = 50;

/// Un asiento de la sala.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub row: char,
    pub number: u16,
}

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.row, self.number)
    }
}

/// Por qué no se ha podido interpretar la lista de asientos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    /// Una cadena vacía o un elemento vacío (`A1,,A2`).
    Empty,
    /// El elemento no parece un asiento: `{0}` es el propio elemento.
    BadSeat(String),
    /// Un rango entre dos filas (`A5-Б2`) o al revés (`A5-A1`).
    BadRange(String),
    /// Más de [`MAX_SEATS`] asientos.
    TooMany,
}

/// Interpreta una lista de asientos.
///
/// ```
/// use seatspec::{Seat, parse};
///
/// let seats = parse("A1-A3, Б7").unwrap();
/// assert_eq!(seats.len(), 4);
/// assert_eq!(seats[3], Seat { row: 'Б', number: 7 });
/// ```
pub fn parse(spec: &str) -> Result<Vec<Seat>, SpecError> {
    let mut seats = Vec::new();
    for item in spec.split(',').map(str::trim) {
        if item.is_empty() {
            return Err(SpecError::Empty);
        }
        let (first, last) = match item.split_once('-') {
            Some((a, b)) => (seat(a.trim())?, seat(b.trim())?),
            None => {
                let s = seat(item)?;
                (s, s)
            }
        };
        if first.row != last.row || first.number > last.number {
            return Err(SpecError::BadRange(item.to_string()));
        }
        // Calculamos el tamaño del rango antes de desplegarlo: "A1-A999" son 999
        // asientos, y no hay por qué reservar memoria para acabar rechazándolos.
        let count = usize::from(last.number - first.number) + 1;
        if seats.len() + count > MAX_SEATS {
            return Err(SpecError::TooMany);
        }
        seats.extend((first.number..=last.number).map(|number| Seat { row: first.row, number }));
    }
    Ok(seats)
}

/// Un asiento: la letra mayúscula de la fila y el número.
fn seat(text: &str) -> Result<Seat, SpecError> {
    let bad = || SpecError::BadSeat(text.to_string());
    let mut chars = text.chars();
    let row = chars.next().ok_or_else(bad)?;
    if !is_row(row) {
        return Err(bad());
    }
    let digits = chars.as_str();
    // `u16::from_str` acepta también `+5`; aquí solo valen los dígitos.
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let number: u16 = digits.parse().map_err(|_| bad())?;
    if !(1..=MAX_NUMBER).contains(&number) {
        return Err(bad());
    }
    Ok(Seat { row, number })
}

fn is_row(c: char) -> bool {
    c.is_ascii_uppercase() || ('А'..='Я').contains(&c) || c == 'Ё'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seats(spec: &str) -> Vec<String> {
        parse(spec).unwrap().iter().map(Seat::to_string).collect()
    }

    #[test]
    fn single_seats_and_ranges() {
        assert_eq!(seats("A1-A3,Б7"), ["A1", "A2", "A3", "Б7"]);
        assert_eq!(seats(" C10 - C11 , Ё1 "), ["C10", "C11", "Ё1"]);
        assert_eq!(seats("A5-A5"), ["A5"]);
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() {
        assert_eq!(parse(""), Err(SpecError::Empty));
        assert_eq!(parse("A1,,A2"), Err(SpecError::Empty));
        assert_eq!(parse("a1"), Err(SpecError::BadSeat("a1".into())));
        assert_eq!(parse("A0"), Err(SpecError::BadSeat("A0".into())));
        assert_eq!(parse("A+5"), Err(SpecError::BadSeat("A+5".into())));
        assert_eq!(parse("A1000"), Err(SpecError::BadSeat("A1000".into())));
        assert_eq!(parse("A5-A1"), Err(SpecError::BadRange("A5-A1".into())));
        assert_eq!(parse("A1-Б2"), Err(SpecError::BadRange("A1-Б2".into())));
    }

    #[test]
    fn the_limit_counts_seats_not_items() {
        assert_eq!(parse("A1-A50").unwrap().len(), MAX_SEATS);
        assert_eq!(parse("A1-A50,Б1"), Err(SpecError::TooMany));
        assert_eq!(parse("A1-A999"), Err(SpecError::TooMany));
    }
}
