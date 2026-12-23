//! El repertorio de un cine: sesiones en las salas, sin solapamientos.
//!
//! Entre dos sesiones de una misma sala hace falta limpieza, [`CLEANING`] minutos.
//! HTTP vive en el módulo [`api`]; el resto de la biblioteca no sabe nada de él.

pub mod api;

use std::collections::BTreeMap;
use std::fmt;

/// Minutos para limpiar la sala entre sesiones.
pub const CLEANING: u32 = 15;

/// Número de sesión; lo asigna [`Repertoire::add`].
pub type SessionId = u64;

/// Una sesión que alguien quiere programar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSession {
    /// Inicio, `AAAA-MM-DD HH:MM`.
    pub start: String,
    pub film: String,
    pub hall: u32,
    pub minutes: u32,
}

/// Una sesión programada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: SessionId,
    pub start: String,
    pub film: String,
    pub hall: u32,
    pub minutes: u32,
}

/// Por qué no se ha programado la sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddError {
    /// El inicio no tiene la forma `AAAA-MM-DD HH:MM` o esa fecha no existe.
    BadStart,
    /// El título de la película está vacío.
    NoFilm,
    /// La sala o la duración son cero, o la duración pasa de un día.
    BadNumber,
    /// Se solapa con la sesión `with` de la misma sala (contando la limpieza).
    Overlap { with: SessionId },
}

impl fmt::Display for AddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddError::BadStart => write!(f, "el inicio debe tener la forma 2026-12-19 19:30"),
            AddError::NoFilm => write!(f, "falta la película"),
            AddError::BadNumber => {
                write!(f, "sala y duración deben ser positivas, y la sesión, de un día como mucho")
            }
            AddError::Overlap { with } => write!(f, "sala ocupada: se solapa con la sesión {with}"),
        }
    }
}

impl std::error::Error for AddError {}

/// El horario de sesiones.
#[derive(Debug, Default)]
pub struct Repertoire {
    sessions: BTreeMap<SessionId, (Session, u64)>,
    next_id: SessionId,
}

impl Repertoire {
    pub fn new() -> Self {
        Self::default()
    }

    /// Programa la sesión si la sala está libre, con la limpieza de antes y de después.
    pub fn add(&mut self, new: NewSession) -> Result<Session, AddError> {
        let begin = minutes_since_epoch(&new.start).ok_or(AddError::BadStart)?;
        if new.film.trim().is_empty() {
            return Err(AddError::NoFilm);
        }
        if new.hall == 0 || new.minutes == 0 || new.minutes > 24 * 60 {
            return Err(AddError::BadNumber);
        }
        let end = begin + u64::from(new.minutes);
        let clash = self.sessions.values().find(|(s, b)| {
            s.hall == new.hall
                && begin < b + u64::from(s.minutes) + u64::from(CLEANING)
                && *b < end + u64::from(CLEANING)
        });
        if let Some((s, _)) = clash {
            return Err(AddError::Overlap { with: s.id });
        }
        self.next_id += 1;
        let session = Session {
            id: self.next_id,
            start: new.start,
            film: new.film.trim().to_string(),
            hall: new.hall,
            minutes: new.minutes,
        };
        self.sessions.insert(session.id, (session.clone(), begin));
        Ok(session)
    }

    pub fn get(&self, id: SessionId) -> Option<&Session> {
        self.sessions.get(&id).map(|(s, _)| s)
    }

    /// Retira la sesión; `None` si no existe.
    pub fn remove(&mut self, id: SessionId) -> Option<Session> {
        self.sessions.remove(&id).map(|(s, _)| s)
    }

    /// Todas las sesiones, por orden de inicio.
    pub fn sessions(&self) -> Vec<&Session> {
        let mut all: Vec<&(Session, u64)> = self.sessions.values().collect();
        all.sort_by_key(|(s, b)| (*b, s.id));
        all.into_iter().map(|(s, _)| s).collect()
    }
}

/// Minutos desde 1970-01-01 00:00 para `AAAA-MM-DD HH:MM`; `None` si la cadena no es así.
fn minutes_since_epoch(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    let pattern = b"dddd-dd-dd dd:dd";
    if b.len() != pattern.len()
        || !b
            .iter()
            .zip(pattern)
            .all(|(c, &p)| if p == b'd' { c.is_ascii_digit() } else { *c == p })
    {
        return None;
    }
    let num =
        |r: std::ops::Range<usize>| b[r].iter().fold(0u32, |n, c| n * 10 + u32::from(c - b'0'));
    let (year, month, day, hour, minute) =
        (num(0..4), num(5..7), num(8..10), num(11..13), num(14..16));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if year < 1970 || day == 0 || day > days_in_month || hour > 23 || minute > 59 {
        return None;
    }
    // Días desde 1970-01-01, según la fórmula del calendario gregoriano.
    let (y, m) = if month <= 2 { (year - 1, month + 9) } else { (year, month - 3) };
    let era = y / 400;
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = u64::from(era) * 146_097 + u64::from(doe) - 719_468;
    Some(days * 24 * 60 + u64::from(hour) * 60 + u64::from(minute))
}
