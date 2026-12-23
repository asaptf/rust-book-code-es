//! El formato de las líneas del informe. Solo hace falta dentro del crate.

use crate::money::Money;

/// "Sala 1: vendidos 3, recaudación 1200,00 ₽".
pub(crate) fn line(hall: &str, sold: usize, revenue: Money) -> String {
    format!("{hall}: vendidos {sold}, recaudación {revenue}")
}
