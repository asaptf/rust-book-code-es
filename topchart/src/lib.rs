//! El ranking de taquilla: qué películas han recaudado más dinero en un día.
//!
//! El registro de ventas es texto, una línea por entrada vendida: `hora;película;precio`,
//! como `18:20;Dune;450`. Se omiten las líneas que no tienen exactamente tres campos o que
//! llevan un título vacío o un precio que no es un número: escriben varias taquillas, y una
//! línea rota no debe tumbar el informe. El título se compara sin espacios en los extremos.

use std::collections::HashMap;

/// Las `n` primeras películas por recaudación, de mayor a menor; a igual recaudación, por
/// título en el orden de las cadenas de Rust (`str::cmp`). La recaudación se suma con
/// saturación: nunca pasa de `u64::MAX`.
///
/// ```
/// let log = "18:20;Dune;450\n18:25;Hit;300\n18:30; Dune ;450\nbasura\n";
/// assert_eq!(topchart::top_films(log, 5), [("Dune".to_string(), 900), ("Hit".to_string(), 300)]);
/// ```
pub fn top_films(log: &str, n: usize) -> Vec<(String, u64)> {
    // Las claves son slices del registro: mientras contamos, no copiamos ninguna cadena.
    let mut totals: HashMap<&str, u64> = HashMap::new();
    for line in log.lines() {
        let mut fields = line.split(';');
        let (Some(_), Some(film), Some(price), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let film = film.trim();
        if film.is_empty() {
            continue;
        }
        let Ok(price) = price.trim().parse::<u64>() else {
            continue;
        };
        let total = totals.entry(film).or_insert(0);
        *total = total.saturating_add(price);
    }
    let mut top: Vec<(String, u64)> =
        totals.into_iter().map(|(film, total)| (film.to_string(), total)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(n);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(log: &str, n: usize) -> Vec<(String, u64)> {
        top_films(log, n)
    }

    #[test]
    fn sums_by_film_and_sorts_by_revenue_then_name() {
        let log = "10:00;Hermano;300\n10:05;Dune;450\n10:10;Avatar;450\n10:15;Hermano;300\n";
        assert_eq!(
            top(log, 10),
            [("Hermano".into(), 600), ("Avatar".into(), 450), ("Dune".into(), 450)]
        );
        assert_eq!(top(log, 1), [("Hermano".into(), 600)]);
        assert_eq!(top(log, 0), []);
    }

    #[test]
    fn skips_broken_lines() {
        let log =
            "10:00;Dune\n10:00;Dune;300;sobra\n10:00; ;300\n10:00;Dune;cien\n\n10:00;Dune;-5\n";
        assert_eq!(top(log, 10), []);
    }

    #[test]
    fn trims_names_and_prices_and_saturates() {
        let log = format!("1; Hermano ; 300 \r\n2;Hermano;{}\n", u64::MAX);
        assert_eq!(top(&log, 10), [("Hermano".into(), u64::MAX)]);
    }

    /// `trim` quita cualquier espacio de Unicode, no solo los de ASCII. Este test apareció
    /// cuando la cobertura ya era del 100% (capítulo 27).
    #[test]
    fn trims_unicode_spaces_too() {
        assert_eq!(top("1;\u{a0}Dune\u{2003};300\n2;Dune;300\n", 10), [("Dune".into(), 600)]);
    }
}
