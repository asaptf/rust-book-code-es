//! Horario de sesiones desde un archivo de texto.
//!
//! El formato: una línea es una sesión, con los campos separados por `;`:
//! `2026-12-19 19:30;Dune;1;155` son el inicio, la película, la sala y los minutos.
//! Las líneas vacías y las que empiezan por `#` se saltan.

use std::fmt;

/// Sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Inicio en la forma `AAAA-MM-DD HH:MM`; estas cadenas se ordenan como fechas.
    pub start: String,
    pub film: String,
    pub hall: u32,
    pub minutes: u32,
}

impl Session {
    /// Fecha de la sesión, `AAAA-MM-DD`.
    pub fn date(&self) -> &str {
        self.start.split(' ').next().unwrap_or("")
    }
}

/// Qué tiene de malo una línea del archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// Los campos no son cuatro.
    Fields(usize),
    /// El inicio no tiene la forma `AAAA-MM-DD HH:MM`.
    Start,
    /// La sala o la duración no es un número positivo.
    Number(String),
}

/// Error al interpretar el archivo, con el número de línea (desde uno).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub kind: ErrorKind,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "línea {}: ", self.line)?;
        match &self.kind {
            ErrorKind::Fields(n) => write!(f, "se esperaban 4 campos separados por `;`, hay {n}"),
            ErrorKind::Start => write!(f, "el inicio debe tener la forma 2026-12-19 19:30"),
            ErrorKind::Number(s) => write!(f, "`{s}` no es un número positivo"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Interpreta un archivo de horario.
pub fn parse_schedule(text: &str) -> Result<Vec<Session>, ParseError> {
    let mut sessions = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let error = |kind| ParseError { line: i + 1, kind };
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        let [start, film, hall, minutes] = fields[..] else {
            return Err(error(ErrorKind::Fields(fields.len())));
        };
        if !looks_like_start(start) {
            return Err(error(ErrorKind::Start));
        }
        let number = |s: &str| match s.parse::<u32>() {
            Ok(n) if n > 0 => Ok(n),
            _ => Err(error(ErrorKind::Number(s.to_string()))),
        };
        sessions.push(Session {
            start: start.to_string(),
            film: film.to_string(),
            hall: number(hall)?,
            minutes: number(minutes)?,
        });
    }
    Ok(sessions)
}

fn looks_like_start(s: &str) -> bool {
    let pattern = b"dddd-dd-dd dd:dd";
    s.len() == pattern.len()
        && s.bytes().zip(pattern).all(|(b, &p)| if p == b'd' { b.is_ascii_digit() } else { b == p })
}
