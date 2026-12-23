//! Resumen de las ventas de un día en la taquilla (capítulo 41).
//!
//! El registro es texto, una línea por venta: `película;sesión;asiento;precio;clave`.

use std::collections::{HashMap, HashSet};

/// Totales de una película.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilmStat {
    pub film: String,
    pub tickets: u32,
    /// Recaudación en kopeks.
    pub revenue: i64,
}

/// Resumen del día.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// De mayor a menor recaudación; si empatan, por número de entradas y luego por nombre.
    pub films: Vec<FilmStat>,
    /// Cuántas líneas se han saltado porque su clave ya estaba contada.
    pub duplicates: u32,
    /// Números de las líneas defectuosas, empezando por uno.
    pub bad_lines: Vec<usize>,
}

/// Calcula el resumen de un registro de ventas.
///
/// Las líneas vacías se saltan. Una línea es defectuosa si no tiene cinco campos, la sesión
/// o el asiento no son números, el precio no es un entero no negativo de kopeks o falta la
/// película o la clave. Los espacios de los extremos de cada campo se quitan. Si la clave
/// ya apareció en una línea correcta, la línea es un duplicado: solo cuenta la primera.
pub fn summarize(log: &str) -> Report {
    let mut films: Vec<FilmStat> = Vec::new();
    // Película → índice en `films`; claves y nombres son slices de `log`, sin copias.
    let mut film_index: HashMap<&str, usize> = HashMap::new();
    let mut seen_keys: HashSet<&str> = HashSet::new();
    let mut report = Report::default();

    for (i, line) in log.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some(sale) = parse_line(line) else {
            report.bad_lines.push(i + 1);
            continue;
        };
        if !seen_keys.insert(sale.key) {
            report.duplicates += 1;
            continue;
        }
        let idx = *film_index.entry(sale.film).or_insert_with(|| {
            films.push(FilmStat { film: sale.film.to_string(), tickets: 0, revenue: 0 });
            films.len() - 1
        });
        films[idx].tickets += 1;
        films[idx].revenue += sale.price;
    }

    films.sort_unstable_by(|a, b| {
        b.revenue.cmp(&a.revenue).then(b.tickets.cmp(&a.tickets)).then_with(|| a.film.cmp(&b.film))
    });
    report.films = films;
    report
}

/// Una línea correcta del registro; los campos son slices de la línea original.
struct Sale<'a> {
    film: &'a str,
    price: i64,
    key: &'a str,
}

fn parse_line(line: &str) -> Option<Sale<'_>> {
    let mut fields = line.split(';').map(str::trim);
    let film = fields.next()?;
    let session = fields.next()?;
    let seat = fields.next()?;
    let price = fields.next()?;
    let key = fields.next()?;
    if fields.next().is_some() || film.is_empty() || key.is_empty() {
        return None;
    }
    session.parse::<u32>().ok()?;
    seat.parse::<u32>().ok()?;
    let price = price.parse::<i64>().ok().filter(|p| *p >= 0)?;
    Some(Sale { film, price, key })
}
