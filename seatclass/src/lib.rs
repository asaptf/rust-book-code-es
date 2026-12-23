//! Categorías de los asientos de una sala y sus precios.
//!
//! De este crate dependen la taquilla, la web y la aplicación del teléfono: todo lo que se
//! ve desde fuera es API pública y solo cambia según las reglas de SemVer.

use std::fmt;
use std::str::FromStr;

/// Categoría del asiento.
///
/// Desde 0.4.0 el enum es `#[non_exhaustive]`: la próxima categoría no romperá el código de
/// quienes usan el crate, pero sus `match` necesitan una rama `_`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SeatKind {
    /// Asiento normal.
    Standard,
    /// Asiento más cómodo.
    Vip,
    /// Plaza para espectadores en silla de ruedas.
    Wheelchair,
    /// Sofá para dos. Una letra en el plano, el precio de dos asientos normales.
    Sofa,
}

/// Precio en kopeks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Price(pub u64);

impl fmt::Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// Tarifa de la sesión: el precio de un asiento normal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tariff {
    /// Precio de un asiento normal.
    pub standard: Price,
}

impl Tariff {
    /// Precio de un asiento de esta categoría según la tarifa.
    ///
    /// ```
    /// use seatclass::{Price, SeatKind, Tariff};
    /// let t = Tariff { standard: Price(40000) };
    /// assert_eq!(t.price(SeatKind::Vip), Price(60000));
    /// ```
    pub fn price(&self, kind: SeatKind) -> Price {
        match kind {
            SeatKind::Standard | SeatKind::Wheelchair => self.standard,
            SeatKind::Vip => Price(self.standard.0 * 3 / 2),
            SeatKind::Sofa => Price(self.standard.0 * 2),
        }
    }
}

/// Error al interpretar una categoría.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownKind(pub char);

impl fmt::Display for UnknownKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "categoría de asiento desconocida: {:?}", self.0)
    }
}

impl std::error::Error for UnknownKind {}

impl FromStr for SeatKind {
    type Err = UnknownKind;

    /// Letra del plano de la sala: `S` normal, `V` VIP, `W` silla de ruedas, `D` sofá.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "S" => Ok(SeatKind::Standard),
            "V" => Ok(SeatKind::Vip),
            "W" => Ok(SeatKind::Wheelchair),
            "D" => Ok(SeatKind::Sofa),
            other => Err(UnknownKind(other.chars().next().unwrap_or(' '))),
        }
    }
}

/// Cuántos asientos de cada categoría hay en una fila escrita con letras: `"SSVVSS"`.
pub fn count(row: &str) -> Result<Counts, UnknownKind> {
    let mut counts = Counts::default();
    for c in row.chars() {
        match c.to_string().parse()? {
            SeatKind::Standard => counts.standard += 1,
            SeatKind::Vip => counts.vip += 1,
            SeatKind::Wheelchair => counts.wheelchair += 1,
            SeatKind::Sofa => counts.sofa += 1,
        }
    }
    Ok(counts)
}

/// Número de asientos por categoría.
///
/// Desde 0.4.0 el struct es `#[non_exhaustive]`: desde fuera no se crea con un literal,
/// ni con `..Counts::default()`; solo se puede recibir hecho y leer o cambiar sus campos. A
/// cambio, un campo nuevo ya no rompe el código ajeno.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Counts {
    /// Normales.
    pub standard: u32,
    /// VIP.
    pub vip: u32,
    /// Para silla de ruedas.
    pub wheelchair: u32,
    /// Sofás: cada uno cuenta una vez, aunque en él se sienten dos espectadores.
    pub sofa: u32,
}
