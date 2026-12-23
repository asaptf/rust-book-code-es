//! El plano de una sala: esquema en texto → mapa de asientos.
//!
//! El esquema tiene una línea por fila: `.` libre, `x` ocupado, espacio en blanco: pasillo.
//! Las filas se numeran desde 1 a partir de la pantalla; los asientos, desde 1 por la
//! izquierda, sin contar los pasillos. Etiqueta de un asiento: "fila-asiento", como `3-7`.
//!
//! El crate funciona sin la biblioteca estándar: solo necesita un heap (`alloc`). Imprimir
//! en la terminal depende de la feature `std`, activada por defecto.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// Una celda del plano.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Asiento libre.
    Free,
    /// Asiento ocupado.
    Taken,
    /// Pasillo.
    Aisle,
}

/// Error al interpretar un plano.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Número de fila desde 1; 0 es un error del plano entero.
    pub row: usize,
    /// Qué falla.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.row == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "fila {}: {}", self.row, self.message)
        }
    }
}

impl core::error::Error for ParseError {}

/// Una sala.
#[derive(Debug, Clone)]
pub struct Layout {
    rows: Vec<Vec<Cell>>,
    // BTreeMap y no HashMap: alloc no tiene HashMap, que necesita la aleatoriedad de std.
    seats: BTreeMap<String, (usize, usize)>,
}

/// Interpreta el plano de una sala. Las líneas vacías del principio y el final no cuentan.
pub fn parse(text: &str) -> Result<Layout, ParseError> {
    let lines: Vec<&str> = text.trim_matches('\n').split('\n').collect();
    if lines.iter().all(|l| l.trim().is_empty()) {
        return Err(ParseError { row: 0, message: "plano vacío".to_string() });
    }
    let mut rows = Vec::new();
    let mut seats = BTreeMap::new();
    for (r, line) in lines.iter().enumerate() {
        let line = line.trim_end_matches('\r');
        let mut cells = Vec::new();
        let mut number = 0;
        for (x, c) in line.chars().enumerate() {
            let cell = match c {
                '.' => Cell::Free,
                'x' => Cell::Taken,
                ' ' => Cell::Aisle,
                other => {
                    return Err(ParseError {
                        row: r + 1,
                        message: format!("carácter desconocido {other:?} en la posición {}", x + 1),
                    });
                }
            };
            if cell != Cell::Aisle {
                number += 1;
                seats.insert(format!("{}-{}", r + 1, number), (r, x));
            }
            cells.push(cell);
        }
        if number == 0 {
            return Err(ParseError { row: r + 1, message: "no hay asientos".to_string() });
        }
        rows.push(cells);
    }
    Ok(Layout { rows, seats })
}

impl Layout {
    /// Número de asientos libres.
    pub fn free_count(&self) -> usize {
        self.rows.iter().flatten().filter(|c| **c == Cell::Free).count()
    }

    /// La celda de un asiento por su etiqueta "fila-asiento".
    pub fn cell(&self, label: &str) -> Option<Cell> {
        let &(r, x) = self.seats.get(label)?;
        Some(self.rows[r][x])
    }

    /// Ocupa un asiento. `Ok(false)` significa que ya estaba ocupado.
    pub fn take(&mut self, label: &str) -> Result<bool, String> {
        let &(r, x) =
            self.seats.get(label).ok_or_else(|| format!("no existe el asiento {label}"))?;
        let was_free = self.rows[r][x] == Cell::Free;
        self.rows[r][x] = Cell::Taken;
        Ok(was_free)
    }

    /// El mejor asiento libre: el más cercano, en línea recta, al punto a mitad del ancho y
    /// dos tercios del fondo. La celda es un cuadrado de lado 1; los pasillos cuentan. Si
    /// empatan, la fila más cercana a la pantalla y luego el asiento más a la izquierda.
    pub fn best_free(&self) -> Option<String> {
        // Contamos en enteros, con las coordenadas por 6: el centro, (w - 1) / 2 y
        // (n - 1) * 2 / 3, pasa a ser entero y las distancias iguales lo son de verdad.
        // En f64 podían diferir en el último bit y ganaba otra fila, no la del contrato.
        // La raíz sobra: no cambia el orden, y sqrt de todos modos no existe en core.
        let width = self.rows.iter().map(Vec::len).max().unwrap_or(0) as i64;
        let cx6 = 3 * (width - 1);
        let cy6 = 4 * (self.rows.len() as i64 - 1);
        let mut best: Option<(i64, String)> = None;
        for (r, row) in self.rows.iter().enumerate() {
            let mut number = 0;
            for (x, cell) in row.iter().enumerate() {
                if *cell == Cell::Aisle {
                    continue;
                }
                number += 1;
                if *cell != Cell::Free {
                    continue;
                }
                let (dx, dy) = (6 * x as i64 - cx6, 6 * r as i64 - cy6);
                let d = dx * dx + dy * dy;
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, format!("{}-{}", r + 1, number)));
                }
            }
        }
        best.map(|(_, label)| label)
    }

    /// El plano de vuelta a texto, una línea por fila.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for row in &self.rows {
            for cell in row {
                out.push(match cell {
                    Cell::Free => '.',
                    Cell::Taken => 'x',
                    Cell::Aisle => ' ',
                });
            }
            out.push('\n');
        }
        out
    }

    /// Imprime el plano con los números de fila, para depurar en la terminal.
    #[cfg(feature = "std")]
    pub fn print(&self) {
        for (r, line) in self.render().lines().enumerate() {
            std::println!("{:>3} |{line}|", r + 1);
        }
    }
}
