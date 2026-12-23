//! Entradas de cine: lectura de líneas de la taquilla, precios, rutas de los recibos.

use std::path::{Path, PathBuf};

/// Una entrada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    /// La película.
    pub film: String,
    /// La fila, desde 1.
    pub row: u32,
    /// El asiento, desde 1.
    pub seat: u32,
    /// El precio en kopeks.
    pub price: u64,
}

/// Precio en kopeks → cadena para el recibo.
///
/// ```
/// assert_eq!(ticketfmt::format_price(45050), "450,50 ₽");
/// assert_eq!(ticketfmt::format_price(700), "7,00 ₽");
/// ```
pub fn format_price(kopecks: u64) -> String {
    format!("{},{:02} ₽", kopecks / 100, kopecks % 100)
}

/// Lee una línea de la taquilla, "película;fila;asiento;precio". `None`: línea dañada.
pub fn parse_line(line: &str) -> Option<Ticket> {
    let mut fields = line.split(';').map(str::trim);
    let film = fields.next()?.to_string();
    let row = fields.next()?.parse().ok()?;
    let seat = fields.next()?.parse().ok()?;
    let price = fields.next()?.parse().ok()?;
    // Se admite un campo vacío tras el último `;`: a veces la taquilla lo pone al final.
    // Encadenar `if let … && …` es más cómodo, pero es de Rust 1.88 y rust-version es 1.85.
    if fields.next().is_some_and(|extra| !extra.is_empty()) {
        return None;
    }
    if film.is_empty() || row == 0 || seat == 0 {
        return None;
    }
    Some(Ticket { film, row, seat, price })
}

/// La línea de la entrada para imprimir.
pub fn render(ticket: &Ticket) -> String {
    format!(
        "{} · fila {} asiento {} · {}",
        ticket.film,
        ticket.row,
        ticket.seat,
        format_price(ticket.price)
    )
}

/// Nombre del archivo del recibo según el número de venta. Windows prohíbe los dos puntos
/// en esos nombres, así que allí un número como `2026-12-19:17` se escribe con guion.
///
/// La rama de Windows se elige con `cfg!(windows)` y no con `#[cfg(windows)]`: así las dos
/// ramas se compilan y se prueban en cualquier sistema (capítulo 45).
fn receipt_file_name(sale_id: &str, windows: bool) -> String {
    if windows { format!("{}.txt", sale_id.replace(':', "-")) } else { format!("{sale_id}.txt") }
}

/// Ruta del archivo del recibo: la carpeta y el número de venta.
pub fn receipt_path(dir: &Path, sale_id: &str) -> PathBuf {
    dir.join(receipt_file_name(sale_id, cfg!(windows)))
}

/// Exportación a CSV para contabilidad.
#[cfg(feature = "csv")]
pub mod csv {
    use super::Ticket;

    /// Línea CSV: película entre comillas, las internas dobles; precio en rublos con punto.
    pub fn to_csv(ticket: &Ticket) -> String {
        format!(
            "\"{}\",{},{},{}.{:02}",
            ticket.film.replace('"', "\"\""),
            ticket.row,
            ticket.seat,
            ticket.price / 100,
            ticket.price % 100
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn quotes_are_doubled() {
            let t = Ticket { film: "Ella dijo \"no\"".into(), row: 3, seat: 7, price: 45050 };
            assert_eq!(to_csv(&t), "\"Ella dijo \"\"no\"\"\",3,7,450.50");
        }

        #[test]
        fn whole_rubles() {
            let t = Ticket { film: "Stalker".into(), row: 1, seat: 1, price: 700 };
            assert_eq!(to_csv(&t), "\"Stalker\",1,1,7.00");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_file_name_for_both_systems() {
        assert_eq!(receipt_file_name("2026-12-19:17", true), "2026-12-19-17.txt");
        assert_eq!(receipt_file_name("2026-12-19:17", false), "2026-12-19:17.txt");
    }

    #[test]
    fn receipt_path_keeps_directory() {
        let path = receipt_path(Path::new("receipts"), "2026-12-19:17");
        assert!(path.starts_with("receipts"));
        assert!(path.to_string_lossy().ends_with(".txt"));
    }
}
