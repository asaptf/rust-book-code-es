//! Lista de precios de un cine: importar precios de texto sin `f64` ni pérdidas calladas.

use std::fmt;

/// El precio de una película.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Price {
    /// Título de la película, sin espacios alrededor.
    pub film: String,
    /// Precio en kopeks.
    pub kopecks: u64,
}

/// Qué falla en una línea de la lista de precios.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineError {
    /// No hay `;` o hay más de uno.
    Shape,
    /// El título de la película está vacío.
    NoFilm,
    /// El precio no tiene la forma "rublos[,kopeks]".
    BadPrice,
    /// El precio en kopeks no cabe en `u64`.
    TooBig,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Shape => "se esperaba una línea 'película;precio'",
            Self::NoFilm => "el título de la película está vacío",
            Self::BadPrice => "el precio debe tener la forma 350, 350,5 o 350,50",
            Self::TooBig => "el precio es demasiado grande",
        })
    }
}

/// Error en una línea, con su número (se cuenta desde uno).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportError {
    pub line: usize,
    pub error: LineError,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "línea {}: {}", self.line, self.error)
    }
}

impl std::error::Error for ImportError {}

/// Convierte un precio en rublos a kopeks, solo con enteros.
///
/// Los rublos son solo cifras; los kopeks, una o dos cifras después de `,` o `.`.
///
/// ```
/// use pricelist::{LineError, parse_kopecks};
///
/// assert_eq!(parse_kopecks("350,50"), Ok(35_050));
/// assert_eq!(parse_kopecks("0.29"), Ok(29));
/// assert_eq!(parse_kopecks("350,555"), Err(LineError::BadPrice));
/// ```
pub fn parse_kopecks(text: &str) -> Result<u64, LineError> {
    let (rubles, cents) = match text.split_once([',', '.']) {
        Some((rubles, cents)) => (rubles, cents),
        None => (text, "00"),
    };
    let all_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(rubles) || !all_digits(cents) || cents.len() > 2 {
        return Err(LineError::BadPrice);
    }
    // "350,5" son 350 rublos y 50 kopeks, no 5.
    let cents = if cents.len() == 1 { format!("{cents}0") } else { cents.to_string() };
    let rubles: u64 = rubles.parse().map_err(|_| LineError::TooBig)?;
    let cents: u64 = cents.parse().map_err(|_| LineError::BadPrice)?;
    rubles.checked_mul(100).and_then(|k| k.checked_add(cents)).ok_or(LineError::TooBig)
}

fn parse_line(line: &str) -> Result<Price, LineError> {
    let (film, price) = line.split_once(';').ok_or(LineError::Shape)?;
    if price.contains(';') {
        return Err(LineError::Shape);
    }
    let film = film.trim();
    if film.is_empty() {
        return Err(LineError::NoFilm);
    }
    Ok(Price { film: film.to_string(), kopecks: parse_kopecks(price.trim())? })
}

/// Importa una lista de precios a partir de líneas "película;precio".
///
/// Las líneas vacías se saltan. Si hay alguna línea mala, devuelve los errores de todas
/// las malas, no solo el de la primera: la lista se corrige de una sola pasada.
///
/// ```
/// use pricelist::{ImportError, LineError, import};
///
/// let prices = import("Dune;350,50\n\nHermano;300").unwrap();
/// assert_eq!(prices.len(), 2);
///
/// let errors = import("Dune;350,50\nHermano\nDibujos;-5").unwrap_err();
/// assert_eq!(errors, [
///     ImportError { line: 2, error: LineError::Shape },
///     ImportError { line: 3, error: LineError::BadPrice },
/// ]);
/// ```
pub fn import(text: &str) -> Result<Vec<Price>, Vec<ImportError>> {
    let mut prices = Vec::new();
    let mut errors = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(price) => prices.push(price),
            Err(error) => errors.push(ImportError { line: index + 1, error }),
        }
    }
    if errors.is_empty() { Ok(prices) } else { Err(errors) }
}

/// Cuánto cuesta comprar una entrada para cada película de la lista.
///
/// `None` si la suma no cabe en `u64`.
pub fn total(prices: &[Price]) -> Option<u64> {
    prices.iter().try_fold(0_u64, |sum, p| sum.checked_add(p.kopecks))
}
