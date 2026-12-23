// El ejemplo del README se comprueba con los tests: `cargo test` lo ejecuta como doctest.
#![doc = include_str!("../README.md")]

/// Un asiento de la sala.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    /// La fila, una letra latina mayúscula.
    pub row: char,
    /// El número del asiento en la fila, a partir de uno.
    pub number: u32,
}

/// Por qué no se pudo interpretar un código de asiento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeatError {
    /// El código no empieza por la letra de la fila.
    NoRow(String),
    /// Tras la letra de la fila no hay un número de asiento igual o mayor que 1.
    BadNumber(String),
}

impl std::fmt::Display for SeatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SeatError::NoRow(code) => write!(f, "el código \"{code}\" no tiene letra de fila"),
            SeatError::BadNumber(code) => write!(f, "el código \"{code}\" tiene mal el número"),
        }
    }
}

impl std::error::Error for SeatError {}

/// Interpreta un código como "A12". La fila también puede ir en minúscula: "a12".
pub fn parse(code: &str) -> Result<Seat, SeatError> {
    let mut chars = code.chars();
    let row = chars
        .next()
        .filter(char::is_ascii_alphabetic)
        .ok_or_else(|| SeatError::NoRow(code.to_string()))?
        .to_ascii_uppercase();
    match chars.as_str().parse::<u32>() {
        Ok(number) if number > 0 => Ok(Seat { row, number }),
        _ => Err(SeatError::BadNumber(code.to_string())),
    }
}

/// Interpreta un rango de asientos de una fila: "A3-A6" son los asientos 3 a 6 de la A.
pub fn parse_range(code: &str) -> Option<Vec<Seat>> {
    let (from, to) = code.split_once('-')?;
    let (from, to) = (parse(from).ok()?, parse(to).ok()?);
    if from.row != to.row || from.number > to.number {
        return None;
    }
    Some((from.number..=to.number).map(|number| Seat { row: from.row, number }).collect())
}
