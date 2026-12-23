//! Informe de ventas de un cine: exportar a JSON e interpretar la fecha de una sesión.
//!
//! Las dos tareas las resuelven crates (`serde_json`, `chrono`, `jiff`, `time`), pero
//! aquí están escritas con la biblioteca estándar. El formato JSON que necesitamos es
//! uno y fijo, y la fecha es una sola cadena sin zonas horarias. Son unas cien líneas
//! de código propio frente a catorce crates ajenos, ocho sitios donde se ejecuta
//! código ajeno al compilar y un crate que RustSec ha marcado como
//! abandonado.

use std::fmt::Write as _;

/// Ventas de una película en un día.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub film: String,
    pub seats: u32,
    pub revenue_kopecks: u64,
}

/// Recaudación del día, en kopeks.
pub fn total(sales: &[Sale]) -> u64 {
    sales.iter().map(|s| s.revenue_kopecks).sum()
}

/// Exporta las ventas a JSON para contabilidad: un array de objetos con los campos
/// `film`, `seats`, `revenue_kopecks`, sin espacios entre los elementos.
///
/// ```
/// use salesreport::{Sale, to_json};
///
/// let dune = Sale { film: "Dune".to_string(), seats: 120, revenue_kopecks: 4_500_000 };
/// assert_eq!(to_json(&[dune]), r#"[{"film":"Dune","seats":120,"revenue_kopecks":4500000}]"#);
/// ```
pub fn to_json(sales: &[Sale]) -> String {
    let mut json = String::from("[");
    for (i, sale) in sales.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        json.push_str(r#"{"film":"#);
        push_json_string(&mut json, &sale.film);
        // Escribir en un `String` no devuelve errores: aquí no puede haber un `fmt::Error`.
        let _ =
            write!(json, r#","seats":{},"revenue_kopecks":{}}}"#, sale.seats, sale.revenue_kopecks);
    }
    json.push(']');
    json
}

/// Cadena JSON entre comillas. Solo es obligatorio escapar las comillas, la barra
/// invertida y los caracteres de control U+0000–U+001F (RFC 8259, sección 7);
/// el resto de Unicode se puede escribir tal cual.
fn push_json_string(json: &mut String, text: &str) {
    json.push('"');
    for ch in text.chars() {
        match ch {
            '"' => json.push_str(r#"\""#),
            '\\' => json.push_str(r"\\"),
            '\n' => json.push_str(r"\n"),
            '\r' => json.push_str(r"\r"),
            '\t' => json.push_str(r"\t"),
            '\u{0}'..='\u{1f}' => {
                let _ = write!(json, r"\u{:04x}", u32::from(ch));
            }
            _ => json.push(ch),
        }
    }
    json.push('"');
}

/// Fecha y hora de una sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// Por qué no se pudo interpretar la fecha de la sesión.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhenError {
    /// La cadena no tiene la forma `AAAA-MM-DD HH:MM`.
    Format,
    /// El formato es correcto, pero esa fecha o esa hora no existen.
    OutOfRange,
}

/// Interpreta la fecha de una sesión, como `2026-12-19 19:30`: esa longitud exacta,
/// dígitos ASCII y un año de 0001 a 9999 del calendario gregoriano.
///
/// ```
/// use salesreport::{WhenError, parse_when};
///
/// assert!(parse_when("2028-02-29 19:30").is_ok());
/// assert_eq!(parse_when("2026-02-29 19:30"), Err(WhenError::OutOfRange));
/// assert_eq!(parse_when("2026-2-9 19:30"), Err(WhenError::Format));
/// ```
pub fn parse_when(text: &str) -> Result<When, WhenError> {
    const PATTERN: &[u8; 16] = b"dddd-dd-dd dd:dd";
    let bytes = text.as_bytes();
    let shape_ok = bytes.len() == PATTERN.len()
        && bytes.iter().zip(PATTERN).all(|(&b, &p)| match p {
            b'd' => b.is_ascii_digit(),
            _ => b == p,
        });
    if !shape_ok {
        return Err(WhenError::Format);
    }
    // La forma está comprobada: desde aquí solo hay dígitos ASCII en sitios conocidos.
    // El número lo formamos a mano y no con `str::parse`, que aceptaría también `+12`.
    let number = |from: usize, to: usize| {
        bytes[from..to].iter().fold(0u16, |n, &b| n * 10 + u16::from(b - b'0'))
    };
    let year = number(0, 4);
    let [month, day, hour, minute] = [number(5, 7), number(8, 10), number(11, 13), number(14, 16)]
        .map(|n| {
            // Dos dígitos son 99 como mucho: siempre caben en un `u8`.
            u8::try_from(n).unwrap_or(u8::MAX)
        });
    let in_range =
        year >= 1 && (1..=days_in_month(year, month)).contains(&day) && hour <= 23 && minute <= 59;
    if !in_range {
        return Err(WhenError::OutOfRange);
    }
    Ok(When { year, month, day, hour, minute })
}

/// Días del mes; 0 si el mes no existe.
fn days_in_month(year: u16, month: u8) -> u8 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}
